use super::*;
use serde_json::{Value, json};
use std::collections::VecDeque;

#[derive(Default)]
struct Fake {
    replies: VecDeque<Response>,
    calls: Vec<(String, Option<String>)>,
    cancel_at: Option<usize>,
}
impl Transport for &mut Fake {
    fn get(
        &mut self,
        url: Url,
        _: &str,
        token: Option<&str>,
        budget: &Budget<'_>,
    ) -> Result<Response> {
        self.calls.push((url.into(), token.map(str::to_owned)));
        if self.cancel_at == Some(self.calls.len()) {
            budget.cancel.store(true, Ordering::Release);
        }
        Ok(self
            .replies
            .pop_front()
            .expect("consulta além dos documentos previstos"))
    }
}

fn headers(status: StatusCode, key: header::HeaderName, value: &str) -> Response {
    let mut headers = header::HeaderMap::new();
    headers.insert(key, value.parse().unwrap());
    Response {
        status,
        headers,
        bytes: vec![],
    }
}

fn reply(media: &str, value: Value) -> Response {
    let mut response = headers(StatusCode::OK, header::CONTENT_TYPE, media);
    response.bytes = serde_json::to_vec(&value).unwrap();
    response
}

fn descriptor(response: &Response, media: &str) -> Value {
    json!({
        "digest": response.digest(None).unwrap(),
        "size": response.bytes.len(),
        "mediaType": media
    })
}

fn documents(arch: &str, manifest_type: &str, config_type: &str) -> (Response, Response) {
    let config = reply(
        "application/octet-stream",
        json!({"os":"linux","architecture":arch}),
    );
    let manifest = reply(
        manifest_type,
        json!({
            "schemaVersion": 2, "mediaType": manifest_type,
            "config": descriptor(&config, config_type),
            "layers": [{"digest":format!("sha256:{}", "f".repeat(64)), "size":123,"mediaType":"application/vnd.oci.image.layer.v1.tar+gzip"}]
        }),
    );
    (manifest, config)
}

fn fixture(replies: impl Into<VecDeque<Response>>) -> Fake {
    Fake {
        replies: replies.into(),
        ..Fake::default()
    }
}

fn check(fake: &mut Fake, reference: &str, arch: &str) -> Result<VerifiedImage> {
    verify_with(
        reference,
        arch,
        Budget {
            cancel: &AtomicBool::new(false),
            deadline: Instant::now() + Duration::from_secs(1),
        },
        || Ok(fake),
    )
}

#[test]
fn selector_references_match_s18() {
    let desktop = include_str!("../../../desktop/src/creation.rs");
    let selected = desktop
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("reference: \"")
                .and_then(|s| s.strip_suffix("\","))
        })
        .collect::<Vec<_>>();
    assert_eq!(selected, ALLOWED);
}

#[test]
fn verifies_index_child_and_config_with_scoped_auth_and_no_layer_traffic() {
    let (manifest, config) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
    let mut selected = descriptor(&manifest, OCI_MANIFEST);
    selected["platform"] = json!({"os":"linux","architecture":"amd64"});
    let mut other = selected.clone();
    other["platform"]["architecture"] = json!("arm64");
    let index = reply(
        OCI_INDEX,
        json!({
            "schemaVersion":2, "mediaType": OCI_INDEX, "manifests":[other, selected]
        }),
    );
    let challenge = headers(
        StatusCode::UNAUTHORIZED,
        header::WWW_AUTHENTICATE,
        "Bearer realm=\"https://auth.docker.io/token\",service=\"registry.docker.io\",scope=\"repository:library/ubuntu:pull\"",
    );
    let auth = reply("application/json", json!({"token":"anonymous-test-token"}));
    let redirect = headers(
        StatusCode::TEMPORARY_REDIRECT,
        header::LOCATION,
        "https://production.cloudfront.docker.com/config-doc?signature=test",
    );
    let digest = manifest.digest(None).unwrap();
    let config_digest = config.digest(None).unwrap();
    let mut fake = fixture([challenge, auth, index, manifest, redirect, config]);
    let result = check(&mut fake, ALLOWED[0], "x86_64").unwrap();
    assert_eq!(result.requested, ALLOWED[0]);
    assert_eq!(result.arch, "x86_64");
    assert_eq!(result.pinned, format!("docker.io/library/ubuntu@{digest}"));
    assert_eq!(fake.calls, [
        ("https://registry-1.docker.io/v2/library/ubuntu/manifests/24.04".into(), None),
        ("https://auth.docker.io/token?service=registry.docker.io&scope=repository%3Alibrary%2Fubuntu%3Apull".into(), None),
        ("https://registry-1.docker.io/v2/library/ubuntu/manifests/24.04".into(), Some("anonymous-test-token".into())),
        (format!("https://registry-1.docker.io/v2/library/ubuntu/manifests/{digest}"), Some("anonymous-test-token".into())),
        (format!("https://registry-1.docker.io/v2/library/ubuntu/blobs/{config_digest}"), Some("anonymous-test-token".into())),
        ("https://production.cloudfront.docker.com/config-doc?signature=test".into(), None),
    ]);
    assert!(fake.replies.is_empty());
}

#[test]
fn checks_platform_for_single_docker_manifest_and_resolves_tag_each_time() {
    for arch in ["arm64", "amd64"] {
        let (manifest, config) = documents(arch, DOCKER_MANIFEST, DOCKER_CONFIG);
        let expected = manifest.digest(None).unwrap();
        let mut fake = fixture([manifest, config]);
        let res = check(&mut fake, ALLOWED[2], "aarch64");
        if arch == "arm64" {
            assert_eq!(
                res.unwrap().pinned,
                format!("quay.io/toolbx/ubuntu-toolbox@{expected}")
            );
        } else {
            assert_eq!(res.unwrap_err().kind, Kind::Incompatible);
        }
    }

    let mut pinned = vec![];
    for layers in [json!([]), json!([{"size":1}])] {
        let (mut manifest, config) = documents("arm64", OCI_MANIFEST, OCI_CONFIG);
        let mut doc: Value = document(&manifest.bytes).unwrap();
        doc["layers"] = layers;
        manifest.bytes = serde_json::to_vec(&doc).unwrap();
        let mut fake = fixture([manifest, config]);
        pinned.push(check(&mut fake, ALLOWED[2], "aarch64").unwrap().pinned);
    }
    assert_ne!(pinned[0], pinned[1]);
}

#[test]
fn rejects_invalid_descriptors_headers_bytes_and_oversized_documents() {
    for variant in [
        "path",
        "wrong-size",
        "wrong-content",
        "wrong-type",
        "ambiguous",
        "large",
    ] {
        let (manifest, mut config) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
        let mut desc = descriptor(&manifest, OCI_MANIFEST);
        desc["platform"] = json!({"os":"linux","architecture":"amd64"});
        match variant {
            "path" => desc["digest"] = json!("../../tags/list"),
            "wrong-size" => desc["size"] = json!(1),
            "wrong-content" => config.bytes[0] = b'[',
            "wrong-type" => desc["mediaType"] = json!("application/json"),
            _ => (),
        }
        let manifests = if variant == "ambiguous" {
            vec![desc.clone(), desc]
        } else {
            vec![desc]
        };
        let mut index = reply(OCI_INDEX, json!({"schemaVersion":2,"manifests":manifests}));
        if variant == "large" {
            index.bytes.resize(LIMIT + 1, 0);
        }
        let mut fake = fixture([index, manifest, config]);
        let result = check(&mut fake, ALLOWED[0], "x86_64").unwrap_err();
        assert_eq!(
            result.kind,
            if variant == "ambiguous" {
                Kind::Incompatible
            } else {
                Kind::Invalid
            },
            "{variant}"
        );
        let calls = match variant {
            "wrong-size" => 2,
            "wrong-content" => 3,
            _ => 1,
        };
        assert_eq!(fake.calls.len(), calls, "{variant}");
    }
    let (mut manifest, _) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
    let wrong = format!("sha256:{}", "b".repeat(64));
    manifest
        .headers
        .insert("docker-content-digest", wrong.parse().unwrap());
    let mut fake = fixture([manifest]);
    assert_eq!(
        check(&mut fake, ALLOWED[0], "x86_64").unwrap_err().kind,
        Kind::Invalid
    );
    assert_eq!(fake.calls.len(), 1);
}

#[test]
fn restricts_challenges_redirects_and_selection_before_next_request() {
    for challenge in [
        "Basic realm=\"https://auth.docker.io/token\"",
        "Bearer realm=\"https://evil.example/token\",service=\"registry.docker.io\"",
        "Bearer realm=\"https://auth.docker.io/token?scope=other\",service=\"registry.docker.io\"",
        "Bearer realm=\"https://auth.docker.io/token\",service=\"other\"",
        "Bearer realm=\"https://auth.docker.io/token\",service=\"registry.docker.io\",scope=\"repository:library/ubuntu:pull,push\"",
        "Bearer realm=\"https://auth.docker.io/token\",service=\"registry.docker.io\",scope=\"repository:library/debian:pull\"",
    ] {
        let mut fake = fixture([headers(
            StatusCode::UNAUTHORIZED,
            header::WWW_AUTHENTICATE,
            challenge,
        )]);
        assert_eq!(
            check(&mut fake, ALLOWED[0], "x86_64").unwrap_err().kind,
            Kind::Invalid
        );
        assert_eq!(fake.calls.len(), 1);
    }
    for url in [
        "https://cdn.quay.io/config",
        "https://production.cloudfront.docker.com.evil.example/config",
        "http://production.cloudfront.docker.com/config",
        "https://production.cloudfront.docker.com:1234/config",
        "https://user:secret@production.cloudfront.docker.com/config",
    ] {
        let (manifest, _) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
        let mut fake = fixture([manifest, headers(StatusCode::FOUND, header::LOCATION, url)]);
        assert_eq!(
            check(&mut fake, ALLOWED[0], "x86_64").unwrap_err().kind,
            Kind::Invalid
        );
        assert_eq!(fake.calls.len(), 2);
    }

    let mut fake = Fake::default();
    assert_eq!(
        check(&mut fake, "docker.io/library/ubuntu:latest", "x86_64")
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
    assert_eq!(
        check(&mut fake, ALLOWED[0], "riscv64").unwrap_err().kind,
        Kind::Incompatible
    );
    assert!(fake.calls.is_empty());
}

#[test]
fn rejects_late_or_cancelled_responses() {
    let (manifest, config) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
    let mut fake = fixture([manifest, config]);
    fake.cancel_at = Some(2);
    assert_eq!(
        check(&mut fake, ALLOWED[0], "x86_64").unwrap_err().kind,
        Kind::Cancelled
    );
    let result = verify_with::<&mut Fake>(
        ALLOWED[0],
        "x86_64",
        Budget {
            cancel: &AtomicBool::new(false),
            deadline: Instant::now(),
        },
        || panic!("expired budget"),
    );
    assert_eq!(result.unwrap_err().kind, Kind::Timeout);
}

#[test]
fn http_transfer_enforces_status_encoding_and_stream_limits() {
    use std::io::Write;

    let cancel = AtomicBool::new(false);
    let headers = [
        (
            "200 OK\r\nContent-Length: 2",
            Some(b"[]".as_slice()),
            Ok(b"[]".as_slice()),
        ),
        (
            "200 OK\r\nContent-Length: 4194305",
            None,
            Err(Kind::Invalid),
        ),
        ("200 OK\r\nContent-Encoding: gzip", None, Err(Kind::Invalid)),
        (
            "404 Not Found\r\nContent-Length: 4194305",
            None,
            Ok(b"".as_slice()),
        ),
    ];
    for (header, body, result) in headers {
        let status = if header.starts_with("404") {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::OK
        };
        let response = local_transfer(&cancel, Duration::from_secs(2), |mut socket| {
            write!(socket, "HTTP/1.1 {header}\r\nConnection: close\r\n\r\n").unwrap();
            if let Some(body) = body {
                socket.write_all(body).unwrap();
            }
        });
        if let Err(kind) = result {
            assert_eq!(response.err().unwrap().kind, kind);
        } else {
            let response = response.unwrap();
            assert_eq!(response.status, status);
            assert_eq!(response.bytes, result.unwrap());
        }
    }

    let oversized = local_transfer(&cancel, Duration::from_secs(2), |mut socket| {
        socket
            .write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            )
            .unwrap();
        let block = [0u8; 8192];
        for _ in 0..=LIMIT / block.len() {
            if socket.write_all(b"2000\r\n").is_err()
                || socket.write_all(&block).is_err()
                || socket.write_all(b"\r\n").is_err()
            {
                return;
            }
        }
        let _ = socket.write_all(b"0\r\n\r\n");
    });
    assert_eq!(oversized.err().unwrap().kind, Kind::Invalid);
}

#[test]
fn http_transfer_interruption_stops_an_in_progress_response() {
    use std::io::Write;

    for cancelled in [true, false] {
        let cancel = AtomicBool::new(false);
        let transfer = local_transfer(&cancel, Duration::from_millis(220), |mut socket| {
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[")
                .unwrap();
            if cancelled {
                cancel.store(true, Ordering::Release);
            }
            std::thread::sleep(Duration::from_millis(240));
        });
        let expected = if cancelled {
            Kind::Cancelled
        } else {
            Kind::Timeout
        };
        assert_eq!(transfer.err().unwrap().kind, expected);
    }
    let transfer = local_transfer(&AtomicBool::new(false), Duration::from_secs(2), |_| {});
    assert_eq!(transfer.err().unwrap().kind, Kind::Unavailable);
}

fn local_transfer(
    cancel: &AtomicBool,
    duration: Duration,
    serve: impl FnOnce(std::os::unix::net::UnixStream) + Send,
) -> Result<Response> {
    use std::io::Read;
    use std::os::unix::net::UnixListener;

    let temporary = tempfile::tempdir().unwrap();
    let path = temporary.path().join("oci.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let url = Url::parse("http://localhost/").unwrap();
    let mut https = Https::new().unwrap();
    // The injected Unix-socket client exercises the HTTP response and interruption
    // code. Production constructs its own client with HTTPS enforced.
    https.client = Client::builder()
        .no_proxy()
        .unix_socket(path)
        .redirect(Policy::none())
        .retry(reqwest::retry::never())
        .build()
        .unwrap();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut tail = [0; 4];
            while tail != *b"\r\n\r\n" {
                tail.rotate_left(1);
                socket.read_exact(&mut tail[3..]).unwrap();
            }
            serve(socket);
        });
        https.get(
            url,
            "*/*",
            None,
            &Budget {
                cancel,
                deadline: Instant::now() + duration,
            },
        )
    })
}

#[test]
fn creator_rejects_unlisted_and_precancelled_requests_before_network() {
    let creator = crate::creator::Creator::default();
    let cancel = AtomicBool::new(false);
    assert_eq!(
        creator
            .verify_image("docker.io/library/ubuntu:latest", "x86_64", &cancel)
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
    cancel.store(true, Ordering::Release);
    assert_eq!(
        creator
            .verify_image(ALLOWED[0], "x86_64", &cancel)
            .unwrap_err()
            .kind,
        Kind::Cancelled
    );
}

#[test]
fn manifest_rejects_inconsistent_types_and_ambiguous_digest_headers() {
    for variant in [
        "schema-one",
        "type-mismatch",
        "empty",
        "duplicate-digest",
        "invalid-digest-header",
        "index-with-config",
        "manifest-without-layers",
        "config-type",
    ] {
        let (mut manifest, mut config) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
        let mut doc: Value = document(&manifest.bytes).unwrap();
        match variant {
            "schema-one" => doc["schemaVersion"] = json!(1),
            "type-mismatch" => doc["mediaType"] = json!(DOCKER_MANIFEST),
            "duplicate-digest" => {
                let digest = manifest.digest(None).unwrap();
                for _ in 0..2 {
                    manifest
                        .headers
                        .append("docker-content-digest", digest.parse().unwrap());
                }
            }
            "invalid-digest-header" => {
                manifest.headers.insert(
                    "docker-content-digest",
                    header::HeaderValue::from_bytes(&[0xfe]).unwrap(),
                );
            }
            "index-with-config" => {
                doc["mediaType"] = json!(OCI_INDEX);
                manifest.headers.insert(
                    header::CONTENT_TYPE,
                    header::HeaderValue::from_static(OCI_INDEX),
                );
            }
            "manifest-without-layers" => {
                doc.as_object_mut().unwrap().remove("layers");
            }
            "config-type" => {
                config.headers.insert(
                    header::CONTENT_TYPE,
                    header::HeaderValue::from_static("text/plain"),
                );
            }
            _ => {}
        }
        manifest.bytes = if variant == "empty" {
            vec![]
        } else {
            serde_json::to_vec(&doc).unwrap()
        };
        let mut fake = fixture([manifest, config]);
        assert_eq!(
            check(&mut fake, ALLOWED[0], "x86_64").unwrap_err().kind,
            Kind::Invalid,
            "{variant}"
        );
        assert_eq!(
            fake.calls.len(),
            if variant == "config-type" { 2 } else { 1 }
        );
    }
}

#[test]
fn quay_auth_uses_read_scope_when_challenge_omits_it() {
    let challenge = headers(
        StatusCode::UNAUTHORIZED,
        header::WWW_AUTHENTICATE,
        "Bearer realm=\"https://quay.io/v2/auth\",service=\"quay.io\"",
    );
    let auth = reply("application/json", json!({"access_token":"anonymous"}));
    let (manifest, config) = documents("amd64", OCI_MANIFEST, OCI_CONFIG);
    let redirect = headers(
        StatusCode::FOUND,
        header::LOCATION,
        "https://cdn06.quay.io/profile/config",
    );
    let mut fake = fixture([challenge, auth, manifest, redirect, config]);
    check(&mut fake, ALLOWED[2], "x86_64").unwrap();
    assert_eq!(fake.calls[1], ("https://quay.io/v2/auth?service=quay.io&scope=repository%3Atoolbx%2Fubuntu-toolbox%3Apull".into(), None));
    assert_eq!(fake.calls[2].1.as_deref(), Some("anonymous"));
    assert_eq!(fake.calls[3].1.as_deref(), Some("anonymous"));
    assert_eq!(
        fake.calls[4],
        ("https://cdn06.quay.io/profile/config".into(), None)
    );
}

#[test]
fn distinguishes_absent_manifests_from_unavailable_registry() {
    for (status, kind) in [
        (StatusCode::NOT_FOUND, Kind::Missing),
        (StatusCode::TOO_MANY_REQUESTS, Kind::Unavailable),
        (StatusCode::FOUND, Kind::Unavailable),
    ] {
        let mut fake = fixture([headers(
            status,
            header::LOCATION,
            "https://cdn.quay.io/manifest",
        )]);
        assert_eq!(
            check(&mut fake, ALLOWED[2], "x86_64").unwrap_err().kind,
            kind
        );
        assert_eq!(fake.calls.len(), 1);
    }
    let challenge = headers(
        StatusCode::UNAUTHORIZED,
        header::WWW_AUTHENTICATE,
        "Bearer realm=\"https://quay.io/v2/auth\",service=\"quay.io\"",
    );
    let denied = headers(
        StatusCode::FORBIDDEN,
        header::CONTENT_TYPE,
        "application/json",
    );
    let mut fake = fixture([challenge, denied]);
    assert_eq!(
        check(&mut fake, ALLOWED[2], "x86_64").unwrap_err().kind,
        Kind::Unavailable
    );
    assert_eq!(fake.calls.len(), 2);
}
