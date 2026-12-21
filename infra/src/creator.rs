//! Criação rootless. Só o efeito autorizado pode adquirir uma imagem.
use super::{
    process::{command, effect, exists, query},
    system::Linux,
    *,
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

fn unavailable() -> Failure {
    error(
        Kind::Unavailable,
        "Confira Podman 5 local rootless e distrobox-create 1.8.1.2 fora de contêiner, sem configuração personalizada.",
    )
}
fn valid(spec: &BoxSpec) -> bool {
    let Some((path, digest)) = spec.image.split_once("@sha256:") else {
        return false;
    };
    let Some((host, repo)) = path.split_once('/') else {
        return false;
    };
    let component = |word: &str| {
        word.starts_with(|c: char| c.is_ascii_alphanumeric())
            && word.ends_with(|c: char| c.is_ascii_alphanumeric())
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    spec.runtime == "podman"
        && spec.name.len() <= 63
        && spec.name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && spec
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        && path.len() <= 255
        && host.contains('.')
        && host.split('.').all(component)
        // OCI permite hífens repetidos, ponto simples e um ou dois sublinhados.
        && repo.split("__").all(|part| part.split(['/', '.', '_']).all(component))
        && digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

impl Linux {
    fn check_creation(&self, spec: &BoxSpec) -> Result<BoxCheck> {
        if !valid(spec) {
            return Err(error(
                Kind::Invalid,
                "Confira nome, runtime e imagem com registro e digest SHA-256.",
            ));
        }
        if (self.nested)()
            || nix::unistd::Uid::effective().is_root()
            || !(self.installed)()
            || std::env::var_os("CONTAINER_HOST").is_some()
            || std::env::var_os("CONTAINER_CONNECTION").is_some()
        {
            return Err(unavailable());
        }
        // distrobox-create carrega estes arquivos como shell, até em --version.
        if self.creator == "distrobox-create" {
            let dirs = directories::BaseDirs::new().ok_or_else(unavailable)?;
            if [
                "/etc",
                "/usr/etc",
                "/usr/share",
                "/usr/local/share",
                "/usr/share/defaults",
            ]
            .iter()
            .map(Path::new)
            .chain([dirs.config_dir()])
            .map(|p| p.join("distrobox/distrobox.conf"))
            .chain([dirs.home_dir().join(".distroboxrc")])
            .any(|p| p.try_exists().unwrap_or(true))
            {
                return Err(unavailable());
            }
        }
        if query(command(&self.creator).arg("--version"), None)?.trim() != "distrobox: 1.8.1.2"
            || !query(
                self.runtime()
                    .args(["version", "--format", "{{.Client.Version}}"]),
                None,
            )?
            .trim()
            .starts_with("5.")
            || query(
                self.runtime()
                    .args(["info", "--format", "{{.Host.Security.Rootless}}"]),
                None,
            )?
            .trim()
                != "true"
        {
            return Err(unavailable());
        }
        if exists(self.runtime().args(["container", "exists", &spec.name]))? {
            return Err(error(
                Kind::Conflict,
                "Já existe um contêiner com esse nome.",
            ));
        }
        let image_present = exists(self.runtime().args(["image", "exists", &spec.image]))?;
        if image_present {
            self.image_id(spec)?;
        }
        let root = query(
            self.runtime()
                .args(["info", "--format", "{{.Store.GraphRoot}}"]),
            None,
        )?;
        let free_bytes = Path::new(root.trim())
            .is_absolute()
            .then(|| nix::sys::statvfs::statvfs(root.trim()).ok())
            .flatten()
            .and_then(|s| s.blocks_available().checked_mul(s.fragment_size()));
        if free_bytes == Some(0) {
            return Err(error(
                Kind::Unavailable,
                "Sem espaço livre no armazenamento do Podman.",
            ));
        }
        let mut warnings =
            vec!["A caixa compartilha sua pasta pessoal e recursos do sistema.".into()];
        if free_bytes.is_none() {
            warnings.push("Espaço livre desconhecido.".into())
        }
        Ok(BoxCheck {
            image_present,
            free_bytes,
            warnings,
        })
    }
    fn image_id(&self, spec: &BoxSpec) -> Result<String> {
        let result = query(
            self.runtime().args([
                "image",
                "inspect",
                "--format",
                "{{.ID}} {{range .RepoDigests}}{{.}} {{end}}",
                &spec.image,
            ]),
            None,
        )?;
        let mut parts = result.split_whitespace();
        let id = parts.next().ok_or_else(unavailable)?;
        if id.len() != 64
            || !id.bytes().all(|c| c.is_ascii_hexdigit())
            || !parts.any(|v| v == spec.image)
        {
            return Err(unavailable());
        }
        Ok(id.into())
    }
    fn verify_created(&self, spec: &BoxSpec, image_id: &str) -> Result<BoxInfo> {
        let b = self
            .boxes()?
            .into_iter()
            .find(|b| b.name == spec.name && !b.running)
            .ok_or_else(unavailable)?;
        let format =
            r#"{{.ID}} {{.Name}} {{.State.Status}} {{index .Config.Labels "manager"}} {{.Image}}"#;
        let result = query(
            self.runtime()
                .args(["container", "inspect", "--format", format, &b.container_id]),
            None,
        )?;
        let words = result.split_whitespace().collect::<Vec<_>>();
        let [id, name, state, "distrobox", image] = words.as_slice() else {
            return Err(unavailable());
        };
        if *id != b.container_id
            || *name != b.name
            || *image != image_id
            || !matches!(*state, "created" | "configured" | "exited" | "stopped")
            || self.image_id(spec)? != image_id
        {
            return Err(unavailable());
        }
        Ok(b)
    }
}

// A fachada revalida imediatamente antes do efeito. Não converter uma
// desaparição entre a revalidação e a criação em permissão para baixar.
#[derive(Default)]
pub(super) struct Creator {
    linux: Linux,
    checked: Mutex<Option<(BoxSpec, BoxCheck)>>,
}
impl BoxCreator for Creator {
    fn verify_image(
        &self,
        reference: &str,
        arch: &str,
        cancel: &AtomicBool,
    ) -> Result<VerifiedImage> {
        super::oci::verify(reference, arch, cancel)
    }
    fn validate(&self, spec: &BoxSpec) -> Result<BoxCheck> {
        let mut checked = self.checked.lock().unwrap();
        *checked = None;
        let check = self.linux.check_creation(spec)?;
        *checked = Some((spec.clone(), check.clone()));
        Ok(check)
    }
    fn create(&self, spec: &BoxSpec, cancel: &AtomicBool) -> Result<BoxInfo> {
        let start = Instant::now();
        let remaining = || {
            Duration::from_secs(900)
                .saturating_sub(start.elapsed())
                .as_secs() as u32
        };
        let runtime = &self.linux;
        let (approved, check) = self
            .checked
            .lock()
            .unwrap()
            .take()
            .ok_or_else(unavailable)?;
        if approved != *spec || cancel.load(Ordering::Acquire) {
            return Err(error(Kind::Cancelled, "Criação cancelada."));
        }
        let now = runtime.check_creation(spec)?;
        if now.image_present != check.image_present || now.warnings != check.warnings {
            return Err(error(
                Kind::Conflict,
                "Condições alteradas. Revise a criação novamente.",
            ));
        }
        let create = || {
            if !check.image_present {
                effect(
                    runtime.runtime().args(["pull", &spec.image]),
                    remaining(),
                    cancel,
                )?;
            }
            let image = runtime.image_id(spec)?;
            effect(
                command(&runtime.creator)
                    .env("DBX_CONTAINER_MANAGER", "podman")
                    .env("DBX_CONTAINER_GENERATE_ENTRY", "0")
                    .env("DBX_NON_INTERACTIVE", "0")
                    .env("DBX_CONTAINER_ALWAYS_PULL", "0")
                    .args([
                        "--name",
                        &spec.name,
                        "--image",
                        &spec.image,
                        "--additional-flags",
                        "--pull=never",
                    ]),
                remaining(),
                cancel,
            )?;
            runtime.verify_created(spec, &image)
        };
        create().map_err(|e: Failure| {
            let found = runtime
                .boxes()
                .is_ok_and(|all| all.iter().any(|b| b.name == spec.name));
            let reason = match e.kind {
                Kind::Cancelled => "Criação cancelada.",
                Kind::Timeout => "Prazo de criação esgotado.",
                _ => "Não foi possível confirmar a criação.",
            };
            let state = if found {
                "Caixa encontrada. Confira seu estado e a imagem."
            } else {
                "Pode haver uma imagem ou caixa parcial. Confira o Podman."
            };
            error(e.kind, &format!("{reason} {state}"))
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    fn fixture() -> (tempfile::TempDir, Creator, BoxSpec) {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("podman");
        // Reuse the read-only fixture to avoid ETXTBSY during concurrent exec.
        std::os::unix::fs::symlink(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/create.sh"),
            &bin,
        )
        .unwrap();
        let linux = Linux {
            binary: bin.display().to_string(),
            creator: bin.display().to_string(),
            installed: || true,
            nested: || false,
        };
        let spec = BoxSpec {
            name: "nova".into(),
            runtime: "podman".into(),
            image: format!("quay.io/example/base@sha256:{:064}", 4),
        };
        (
            dir,
            Creator {
                linux,
                checked: Mutex::default(),
            },
            spec,
        )
    }
    #[test]
    fn refuse_unsupported_or_changed_runtime_before_effect() {
        for marker in ["nested", "rootful", "legacy", "lost"] {
            let (dir, mut creator, spec) = fixture();
            let flag = dir.path().join(marker);
            fs::write(&flag, "").unwrap();
            if marker == "nested" {
                creator.linux.nested = || true;
            }
            if marker == "lost" {
                let local = dir.path().join("local");
                fs::write(&local, "").unwrap();
                assert!(creator.validate(&spec).unwrap().image_present);
                fs::remove_file(local).unwrap();
                assert_eq!(
                    creator
                        .create(&spec, &AtomicBool::new(false))
                        .unwrap_err()
                        .kind,
                    Kind::Conflict
                );
            } else {
                assert_eq!(creator.validate(&spec).unwrap_err().kind, Kind::Unavailable);
            }
            assert!(!dir.path().join("created").exists());
            assert!(!dir.path().join("local").exists());
        }
    }

    #[test]
    fn invalid_oci_repository_never_reaches_runtime() {
        let (dir, creator, spec) = fixture();
        for path in [
            "quay.io/a..b/base",
            "quay.io/a/b___c",
            "quay.io/a/b.-c",
            "quay.io/a/b_-c",
            "quay.io/a/b._c",
            "qu_ay.io/example/base",
            "quay.io/example/base:latest",
        ] {
            let invalid = BoxSpec {
                image: spec.image.replace("quay.io/example/base", path),
                ..spec.clone()
            };
            assert_eq!(creator.validate(&invalid).unwrap_err().kind, Kind::Invalid);
        }
        assert!(!dir.path().join("calls").exists());
        let valid = BoxSpec {
            image: spec.image.replace("example/base", "a.b/c_d__e---f"),
            ..spec
        };
        assert!(!creator.validate(&valid).unwrap().image_present);
    }

    #[test]
    fn creation_checks_are_offline_and_effect_is_pinned() {
        let (dir, linux, spec) = fixture();
        let calls = dir.path().join("calls");
        let mut invalid = spec.clone();
        invalid.name = "bad;echo".into();
        assert!(linux.validate(&invalid).is_err());
        invalid = spec.clone();
        invalid.image = "quay.io/example/base:latest".into();
        assert!(linux.validate(&invalid).is_err());
        assert!(!calls.exists());
        assert!(!linux.validate(&spec).unwrap().image_present);
        assert!(linux.create(&spec, &AtomicBool::new(true)).is_err());
        assert!(!dir.path().join("local").exists());
        assert!(!dir.path().join("created").exists());
        assert!(!linux.validate(&spec).unwrap().image_present);
        let created = linux.create(&spec, &AtomicBool::new(false)).unwrap();
        assert!(!created.running);
        assert_eq!(created.container_id, format!("{:064}", 3));
        assert!(linux.validate(&spec).is_err());
        let log = fs::read_to_string(calls).unwrap();
        assert_eq!(log.matches("pull quay.io").count(), 1);
        assert_eq!(log.matches("--name nova").count(), 1);
        for forbidden in [" exec ", " start ", " rm ", " enter "] {
            assert!(!log.contains(forbidden))
        }
    }
    #[test]
    fn validation_reports_storage_and_requires_the_exact_local_image() {
        let (dir, creator, spec) = fixture();
        fs::write(
            dir.path().join("graph-root"),
            dir.path().as_os_str().as_encoded_bytes(),
        )
        .unwrap();
        fs::write(dir.path().join("local"), "").unwrap();
        let check = creator.validate(&spec).unwrap();
        assert!(check.image_present);
        assert!(check.free_bytes.is_some_and(|bytes| bytes > 0));
        assert!(
            !check
                .warnings
                .iter()
                .any(|warning| warning.contains("desconhecido"))
        );

        fs::write(dir.path().join("untrusted-image"), "").unwrap();
        assert_eq!(creator.validate(&spec).unwrap_err().kind, Kind::Unavailable);
        assert!(!dir.path().join("created").exists());
        let calls = fs::read_to_string(dir.path().join("calls")).unwrap();
        assert!(
            !calls
                .lines()
                .any(|call| call.contains("pull ") || call.contains("--name"))
        );
    }

    #[test]
    fn creation_rejects_conflicts_and_unverified_results() {
        for marker in ["conflict", "wrong", "wrong-image", "fail", "hang"] {
            let (dir, linux, spec) = fixture();
            fs::write(dir.path().join(marker), "").unwrap();
            fs::write(dir.path().join("local"), "").unwrap();
            if marker == "conflict" {
                assert!(linux.validate(&spec).is_err());
                continue;
            }
            assert!(linux.validate(&spec).unwrap().image_present);
            let cancel = AtomicBool::new(false);
            let err = std::thread::scope(|scope| {
                if marker == "hang" {
                    scope.spawn(|| {
                        for _ in 0..200 {
                            if dir.path().join("created").exists() {
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(20))
                        }
                        cancel.store(true, Ordering::Release);
                    });
                }
                linux.create(&spec, &cancel).unwrap_err()
            });
            if marker == "hang" {
                assert_eq!(err.kind, Kind::Cancelled);
            } else if marker == "wrong-image" {
                assert_eq!(err.kind, Kind::Unavailable);
                assert!(err.message.contains("Caixa encontrada"));
            }
            assert!(!err.message.contains("segredo"));
            assert!(dir.path().join("created").exists());
            assert!(
                !fs::read_to_string(dir.path().join("calls"))
                    .unwrap()
                    .contains("pull quay.io")
            );
        }
    }
}
