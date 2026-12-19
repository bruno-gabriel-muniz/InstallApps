//! Read-only verification of the public image selections in S18.
use super::*;
use reqwest::{Client, StatusCode, Url, header, redirect::Policy};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    future::{Future, poll_fn},
    sync::atomic::{AtomicBool, Ordering},
    task::Poll,
    time::{Duration, Instant},
};

const ALLOWED: &[&str] = &[
    "docker.io/library/ubuntu:24.04",
    "docker.io/library/ubuntu:22.04",
    "quay.io/toolbx/ubuntu-toolbox:24.04",
    "quay.io/toolbx-images/debian-toolbox:13",
    "quay.io/toolbx-images/debian-toolbox:12",
];
const LIMIT: usize = 4 * 1024 * 1024;
const OCI_INDEX: &str = "application/vnd.oci.image.index.v1+json";
const OCI_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
const OCI_CONFIG: &str = "application/vnd.oci.image.config.v1+json";
const DOCKER_INDEX: &str = "application/vnd.docker.distribution.manifest.list.v2+json";
const DOCKER_MANIFEST: &str = "application/vnd.docker.distribution.manifest.v2+json";
const DOCKER_CONFIG: &str = "application/vnd.docker.container.image.v1+json";
const MANIFEST_ACCEPT: &str = "application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.docker.distribution.manifest.v2+json";

fn invalid() -> Failure {
    error(Kind::Invalid, "Documento OCI inválido.")
}
fn incompatible() -> Failure {
    error(
        Kind::Incompatible,
        "Plataforma ausente, incompatível ou ambígua.",
    )
}
fn unavailable() -> Failure {
    error(
        Kind::Unavailable,
        "Registro OCI indisponível. Tente novamente.",
    )
}
fn timeout() -> Failure {
    error(Kind::Timeout, "Prazo da verificação OCI esgotado.")
}

struct Budget<'a> {
    cancel: &'a AtomicBool,
    deadline: Instant,
}
impl Budget<'_> {
    fn check(&self) -> Result<Duration> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(error(Kind::Cancelled, "Verificação OCI cancelada."));
        }
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or_else(timeout)
    }
}

struct Registry {
    manifest_host: &'static str,
    realm: &'static str,
    service: &'static str,
    blob_hosts: &'static [&'static str],
}
impl Registry {
    fn for_host(host: &str) -> Self {
        if host == "docker.io" {
            Self {
                manifest_host: "registry-1.docker.io",
                realm: "https://auth.docker.io/token",
                service: "registry.docker.io",
                // Docker's public blob delivery hosts, including anonymous pulls.
                blob_hosts: &[
                    "production.cloudflare.docker.com",
                    "production.cloudfront.docker.com",
                    "docker-images-prod.6aa30f8b08e16409b46e0173d6de2f56.r2.cloudflarestorage.com",
                ],
            }
        } else {
            Self {
                manifest_host: "quay.io",
                realm: "https://quay.io/v2/auth",
                service: "quay.io",
                blob_hosts: &[
                    "cdn.quay.io",
                    "cdn01.quay.io",
                    "cdn02.quay.io",
                    "cdn03.quay.io",
                    "cdn04.quay.io",
                    "cdn05.quay.io",
                    "cdn06.quay.io",
                ],
            }
        }
    }

    fn token_url(&self, challenge: &str, repository: &str) -> Result<Url> {
        let (scheme, params) = challenge.split_once(' ').ok_or_else(invalid)?;
        if !scheme.eq_ignore_ascii_case("bearer") {
            return Err(invalid());
        }
        let scope = format!("repository:{repository}:pull");
        let (mut realm, mut service, mut supplied_scope) = (None, None, None);
        for field in params.split(',') {
            let (key, value) = field.trim().split_once('=').ok_or_else(invalid)?;
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .ok_or_else(invalid)?;
            let target = match key {
                "realm" if value == self.realm => &mut realm,
                "service" if value == self.service => &mut service,
                "scope" if value == scope => &mut supplied_scope,
                _ => return Err(invalid()),
            };
            if target.replace(value).is_some() {
                return Err(invalid());
            }
        }
        let url = Url::parse(realm.ok_or_else(invalid)?).map_err(|_| invalid())?;
        let service = service.ok_or_else(invalid)?;
        let mut url = url;
        url.query_pairs_mut()
            .append_pair("service", service)
            .append_pair("scope", &scope);
        Ok(url)
    }

    fn blob_redirect(&self, location: &str) -> Result<Url> {
        let url = Url::parse(location).map_err(|_| invalid())?;
        if location.len() > 8192
            || url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port().is_some()
            || url.fragment().is_some()
            || url.path() == "/"
            || !url.host_str().is_some_and(|h| self.blob_hosts.contains(&h))
        {
            return Err(invalid());
        }
        Ok(url)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Descriptor {
    media_type: String,
    digest: String,
    size: usize,
    platform: Option<Platform>,
}
impl Descriptor {
    fn validate(&self, media: impl FnOnce(&str) -> bool) -> Result<()> {
        if !media(&self.media_type)
            || !valid_digest(&self.digest)
            || !(1..=LIMIT).contains(&self.size)
        {
            return Err(invalid());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Platform {
    os: String,
    architecture: String,
    variant: Option<String>,
    #[serde(rename = "os.features")]
    os_features: Option<Vec<String>>,
    features: Option<Vec<String>>,
}
impl Platform {
    fn compatible(&self, arch: &str) -> bool {
        self.os == "linux"
            && self.architecture == arch
            && self.os_features.as_ref().is_none_or(Vec::is_empty)
            && self.features.as_ref().is_none_or(Vec::is_empty)
            && matches!(
                (arch, self.variant.as_deref()),
                (_, None) | ("arm64", Some("v8"))
            )
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    schema_version: u8,
    media_type: Option<String>,
    manifests: Option<Vec<Descriptor>>,
    config: Option<Descriptor>,
    layers: Option<Vec<serde::de::IgnoredAny>>,
}

fn manifest_media(media: &str) -> bool {
    matches!(media, OCI_MANIFEST | DOCKER_MANIFEST)
}
fn valid_digest(digest: &str) -> bool {
    digest.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    })
}
fn document<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    if bytes.is_empty() || bytes.len() > LIMIT {
        return Err(invalid());
    }
    serde_json::from_slice(bytes).map_err(|_| invalid())
}

struct Response {
    status: StatusCode,
    headers: header::HeaderMap,
    bytes: Vec<u8>,
}
impl Response {
    fn header(&self, key: impl header::AsHeaderName) -> Result<Option<&str>> {
        let mut values = self.headers.get_all(key).iter();
        let value = values
            .next()
            .map(|v| v.to_str().map_err(|_| invalid()))
            .transpose()?;
        if values.next().is_some() {
            return Err(invalid());
        }
        Ok(value)
    }
    fn media(&self) -> Result<&str> {
        self.header(header::CONTENT_TYPE)?
            .and_then(|value| value.split(';').next())
            .map(str::trim)
            .ok_or_else(invalid)
    }
    fn digest(&self, expected: Option<&Descriptor>) -> Result<String> {
        let digest = format!("sha256:{:x}", Sha256::digest(&self.bytes));
        if expected.is_some_and(|d| d.digest != digest || d.size != self.bytes.len())
            || self
                .header("docker-content-digest")?
                .is_some_and(|d| d != digest)
        {
            return Err(invalid());
        }
        Ok(digest)
    }
    fn manifest(&self, expected: Option<&Descriptor>) -> Result<(Document, &str, String)> {
        let digest = self.digest(expected)?;
        let media = self.media()?;
        let doc: Document = document(&self.bytes)?;
        if doc.schema_version != 2
            || doc.media_type.as_deref().is_some_and(|m| m != media)
            || expected.is_some_and(|d| d.media_type != media)
        {
            return Err(invalid());
        }
        Ok((doc, media, digest))
    }
}

trait Transport {
    fn get(
        &mut self,
        url: Url,
        accept: &str,
        token: Option<&str>,
        budget: &Budget<'_>,
    ) -> Result<Response>;
}

struct Https {
    runtime: tokio::runtime::Runtime,
    client: Client,
}
impl Https {
    fn new() -> Result<Self> {
        Ok(Self {
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|_| unavailable())?,
            client: Client::builder()
                .https_only(true)
                .no_proxy()
                .redirect(Policy::none())
                .retry(reqwest::retry::never())
                .referer(false)
                .connect_timeout(Duration::from_secs(5))
                .no_gzip()
                .no_brotli()
                .no_deflate()
                .no_zstd()
                .build()
                .map_err(|_| unavailable())?,
        })
    }
}
impl Transport for Https {
    fn get(
        &mut self,
        url: Url,
        accept: &str,
        token: Option<&str>,
        budget: &Budget<'_>,
    ) -> Result<Response> {
        let left = budget.check()?;
        let request = self
            .client
            .get(url)
            .timeout(left)
            .header(header::ACCEPT, accept);
        let request = match token {
            Some(token) => request.bearer_auth(token),
            None => request,
        };
        self.runtime.block_on(async {
            let http = |e: reqwest::Error| {
                if e.is_timeout() {
                    timeout()
                } else {
                    unavailable()
                }
            };
            let transfer = async {
                let mut response = request.send().await.map_err(http)?;
                let status = response.status();
                let headers = response.headers().clone();
                let mut bytes = Vec::new();
                if status == StatusCode::OK {
                    if response.content_length().is_some_and(|n| n > LIMIT as u64) {
                        return Err(invalid());
                    }
                    let encoding = headers.get(header::CONTENT_ENCODING);
                    if encoding.is_some_and(|v| v != "identity") {
                        return Err(invalid());
                    }
                    while let Some(chunk) = response.chunk().await.map_err(http)? {
                        budget.check()?;
                        if chunk.len() > LIMIT - bytes.len() {
                            return Err(invalid());
                        }
                        bytes.extend_from_slice(&chunk);
                    }
                }
                Ok(Response {
                    status,
                    headers,
                    bytes,
                })
            };
            let mut transfer = std::pin::pin!(transfer);
            let mut tick = tokio::time::interval(Duration::from_millis(40));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            poll_fn(|cx| {
                if let Err(e) = budget.check() {
                    return Poll::Ready(Err(e));
                }
                if tick.poll_tick(cx).is_ready() {
                    let _ = tick.poll_tick(cx);
                }
                transfer.as_mut().poll(cx)
            })
            .await
        })
    }
}

struct Download<'a, T> {
    registry: Registry,
    repository: &'a str,
    token: Option<String>,
    transport: T,
    budget: Budget<'a>,
}
impl<T: Transport> Download<'_, T> {
    fn get(&mut self, url: Url, accept: &str, token: Option<&str>) -> Result<Response> {
        self.budget.check()?;
        let response = self.transport.get(url, accept, token, &self.budget);
        self.budget.check()?;
        let response = response?;
        if response.bytes.len() > LIMIT {
            return Err(invalid());
        }
        Ok(response)
    }

    fn fetch(&mut self, resource: &str, reference: &str, accept: &str) -> Result<Response> {
        let url = Url::parse(&format!(
            "https://{}/v2/{}/{resource}/{reference}",
            self.registry.manifest_host, self.repository
        ))
        .map_err(|_| invalid())?;
        let token = self.token.clone();
        let mut response = self.get(url.clone(), accept, token.as_deref())?;
        if response.status == StatusCode::UNAUTHORIZED && token.is_none() {
            let challenge = response
                .header(header::WWW_AUTHENTICATE)?
                .ok_or_else(invalid)?;
            let auth = self.registry.token_url(challenge, self.repository)?;
            let auth_response = self.get(auth, "application/json", None)?;
            if auth_response.status != StatusCode::OK
                || auth_response.media()? != "application/json"
            {
                return Err(unavailable());
            }
            #[derive(Deserialize)]
            struct Token {
                token: Option<String>,
                access_token: Option<String>,
            }
            let value: Token = document(&auth_response.bytes)?;
            let token = value
                .token
                .or(value.access_token)
                .filter(|v| {
                    !v.is_empty()
                        && v.len() <= 16384
                        && v.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-._~+/=".contains(&c))
                })
                .ok_or_else(invalid)?;
            response = self.get(url, accept, Some(&token))?;
            self.token = Some(token);
        }
        if matches!(
            response.status,
            StatusCode::FOUND | StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT
        ) && resource == "blobs"
        {
            let location = response.header(header::LOCATION)?.ok_or_else(invalid)?;
            let redirect = self.registry.blob_redirect(location)?;
            response = self.get(redirect, accept, None)?;
        }
        match response.status {
            StatusCode::OK => Ok(response),
            StatusCode::NOT_FOUND => Err(error(
                Kind::Missing,
                "Manifesto ou configuração não encontrado.",
            )),
            _ => Err(unavailable()),
        }
    }

    fn resolve(&mut self, tag: &str, arch: &str) -> Result<String> {
        let top = self.fetch("manifests", tag, MANIFEST_ACCEPT)?;
        let (mut doc, mut media, mut digest) = top.manifest(None)?;
        let child;
        if matches!(media, OCI_INDEX | DOCKER_INDEX) {
            if doc.config.is_some() || doc.layers.is_some() {
                return Err(invalid());
            }
            let manifests = doc.manifests.take().ok_or_else(invalid)?;
            let mut candidates = manifests
                .iter()
                .filter(|d| d.platform.as_ref().is_some_and(|p| p.compatible(arch)));
            let candidate = candidates.next().ok_or_else(incompatible)?;
            if candidates.next().is_some() {
                return Err(incompatible());
            }
            candidate.validate(manifest_media)?;
            child = self.fetch("manifests", &candidate.digest, &candidate.media_type)?;
            (doc, media, digest) = child.manifest(Some(candidate))?;
        }
        if !manifest_media(media) || doc.layers.is_none() || doc.manifests.is_some() {
            return Err(invalid());
        }
        let config = doc.config.ok_or_else(invalid)?;
        let expected_config = if media == OCI_MANIFEST {
            OCI_CONFIG
        } else {
            DOCKER_CONFIG
        };
        config.validate(|media| media == expected_config)?;
        let blob = self.fetch("blobs", &config.digest, &config.media_type)?;
        blob.digest(Some(&config))?;
        let blob_media = blob.media()?;
        if !matches!(blob_media, "application/octet-stream" | "application/json")
            && blob_media != config.media_type
        {
            return Err(invalid());
        }
        let platform: Platform = document(&blob.bytes)?;
        if !platform.compatible(arch) {
            return Err(incompatible());
        }
        self.budget.check()?;
        Ok(digest)
    }
}

fn platform(reference: &str, arch: &str) -> Result<&'static str> {
    if !ALLOWED.contains(&reference) {
        return Err(error(Kind::Invalid, "Imagem fora do seletor."));
    }
    match arch {
        "x86_64" => Ok("amd64"),
        "aarch64" => Ok("arm64"),
        _ => Err(incompatible()),
    }
}

fn verify_with<T: Transport>(
    reference: &str,
    arch: &str,
    budget: Budget<'_>,
    transport: impl FnOnce() -> Result<T>,
) -> Result<VerifiedImage> {
    budget.check()?;
    let mapped = platform(reference, arch)?;
    // All separators are guaranteed by the exact selector allowlist above.
    let (repo, tag) = reference.rsplit_once(':').ok_or_else(invalid)?;
    let (host, repository) = repo.split_once('/').ok_or_else(invalid)?;
    let mut download = Download {
        registry: Registry::for_host(host),
        repository,
        token: None,
        transport: transport()?,
        budget,
    };
    let digest = download.resolve(tag, mapped)?;
    Ok(VerifiedImage {
        requested: reference.into(),
        pinned: format!("{repo}@{digest}"),
        arch: arch.into(),
    })
}

pub(super) fn verify(reference: &str, arch: &str, cancel: &AtomicBool) -> Result<VerifiedImage> {
    verify_with(
        reference,
        arch,
        Budget {
            cancel,
            deadline: Instant::now() + Duration::from_secs(15),
        },
        Https::new,
    )
}

#[cfg(test)]
mod tests;
