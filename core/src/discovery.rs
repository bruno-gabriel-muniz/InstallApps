use super::*;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, sync::atomic::Ordering};

fn poll(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(fail(Kind::Cancelled, "Consulta cancelada."));
    }
    Ok(())
}

fn lower_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
}

fn remote_name(name: &str) -> bool {
    validation::simple(name)
        && !name.contains('+')
        && !name.ends_with(".flatpak")
        && !name.ends_with(".flatpakref")
}

fn real_ref(r: &FlatpakRef) -> bool {
    let mut parts = r.app_id.split('.');
    let last = parts.next_back().unwrap_or_default();
    let segment = |s: &str, extra: &[u8]| {
        s.as_bytes()
            .first()
            .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_' || extra.contains(c))
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || extra.contains(&c))
    };
    r.app_id.len() <= 255
        && parts.clone().count() >= 2
        && parts.all(|s| segment(s, b""))
        && segment(last, b"-")
        && remote_name(&r.remote.name)
        && lower_sha(&r.remote.fingerprint)
        && validation::simple(&r.arch)
        && r.arch
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        && validation::simple(&r.branch)
        && !r.branch.contains('+')
        && !r.branch.contains("..")
}

fn display(s: &mut String, max: usize, budget: &mut usize) -> Result<()> {
    *budget = budget.checked_sub(s.len()).ok_or_else(invalid_catalog)?;
    ensure(s.len() <= max, "Campo de metadados muito longo.")?;
    *s = s.chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .filter(|c| !matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| match c {
            '<' => '‹',
            '>' => '›',
            '&' => '＆',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    Ok(())
}

fn opaque(s: &str, budget: &mut usize) -> Result<()> {
    *budget = budget.checked_sub(s.len()).ok_or_else(invalid_catalog)?;
    ensure(
        !s.is_empty() && s.len() <= 1024 && s.trim() == s && !s.chars().any(char::is_control),
        "Identidade de metadados inválida.",
    )
}

fn invalid_catalog() -> Failure {
    fail(
        Kind::Invalid,
        "Catálogo de aplicativos inválido ou maior que o limite.",
    )
}

fn validate_catalog(c: &mut AppCatalog, cancel: &AtomicBool) -> Result<()> {
    let mut budget = 32 * 1024 * 1024;
    ensure(
        c.remotes.len() <= 256 && c.entries.len() <= 100_000,
        invalid_catalog().message,
    )?;
    ensure(
        match c.state {
            CatalogState::NoFlatpak | CatalogState::NoUserRemote => {
                c.entries.is_empty() && c.remotes.is_empty() && c.updated_utc.is_none()
            }
            CatalogState::NoMetadata => c.entries.is_empty() && c.updated_utc.is_none(),
            CatalogState::Ready | CatalogState::Offline => true,
        },
        "Estado inconsistente do catálogo.",
    )?;
    let mut sources = HashMap::new();
    for remote in &c.remotes {
        poll(cancel)?;
        ensure(
            remote_name(&remote.name)
                && lower_sha(&remote.fingerprint)
                && sources.insert(remote.name.as_str(), remote).is_none(),
            "Origem inválida ou ambígua.",
        )?;
    }
    let mut keys = HashSet::new();
    let mut packages = HashSet::new();
    for e in &mut c.entries {
        poll(cancel)?;
        opaque(&e.key, &mut budget)?;
        ensure(keys.insert(e.key.clone()), "Chave repetida.")?;
        ensure(
            e.aliases.len() <= 64 && e.related.len() <= 64,
            "Metadados demais para o aplicativo.",
        )?;
        display(&mut e.source, 1024, &mut budget)?;
        display(&mut e.name, 1024, &mut budget)?;
        display(&mut e.summary, 8192, &mut budget)?;
        ensure(
            !e.source.is_empty() && !e.name.is_empty(),
            "Nome ou origem do aplicativo ausente.",
        )?;
        for text in e
            .aliases
            .iter_mut()
            .chain(&mut e.maintainer)
            .chain(&mut e.version)
        {
            display(text, 1024, &mut budget)?;
        }
        if let Some(r) = &e.package {
            ensure(
                real_ref(r)
                    && sources.get(r.remote.name.as_str()).copied() == Some(&r.remote)
                    && packages.insert((&r.remote.name, &r.app_id, &r.arch, &r.branch)),
                "Pacote sem origem válida ou repetido.",
            )?;
        }
    }
    for e in &c.entries {
        poll(cancel)?;
        ensure(
            validation::unique(e.related.iter()),
            "Relação de aplicativos repetida.",
        )?;
        for related in &e.related {
            opaque(related, &mut budget)?;
            ensure(
                related != &e.key && keys.contains(related),
                "Relação de aplicativos inválida.",
            )?;
        }
    }
    Ok(())
}

fn draft_for(r: &FlatpakRef) -> Result<Draft> {
    ensure(real_ref(r), "Referência Flatpak inválida.")?;
    let reference = format!("app/{}/{}/{}", r.app_id, r.arch, r.branch);
    let record_key = Sha256::digest(reference.as_bytes());
    let d = Draft {
        name: r.app_id.chars().take(80).collect(),
        description: "Flatpak de usuário. A origem foi conferida ao preparar este rascunho. Confira o remoto antes de executar, pois sua configuração pode mudar.".into(),
        bash: format!(
            "#!/usr/bin/env bash\nreadonly remote='{}' ref='{}' arch='{}' fingerprint='{}' record_key='{:x}'\n{}",
            r.remote.name,
            reference,
            r.arch,
            r.remote.fingerprint,
            record_key,
            include_str!("flatpak-script.sh"),
        ),
        target: Target {
            destination: Destination::Direct,
            distros: vec![],
            arches: vec![r.arch.clone()],
            requires: vec!["flatpak".into()],
        },
        author: "InstallApps".into(),
    };
    validation::draft(&d)?;
    Ok(d)
}

impl Service {
    fn query<T>(&self, id: Id, cancel: &AtomicBool, f: impl FnOnce() -> Result<T>) -> Result<T> {
        poll(cancel)?;
        let generation = self.open(id)?.generation;
        poll(cancel)?;
        let value = f();
        poll(cancel)?;
        if self.open(id)?.generation != generation {
            return Err(conflict());
        }
        poll(cancel)?;
        value
    }

    pub(super) fn read_apps(
        &self,
        id: Id,
        mode: CatalogMode,
        cancel: &AtomicBool,
    ) -> Result<AppCatalog> {
        self.query(id, cancel, || {
            let mut c = self.env.apps(mode, cancel)?;
            validate_catalog(&mut c, cancel)?;
            Ok(c)
        })
    }

    pub(super) fn flatpak_draft(
        &self,
        id: Id,
        r: &FlatpakRef,
        cancel: &AtomicBool,
    ) -> Result<Draft> {
        self.query(id, cancel, || {
            ensure(real_ref(r), "Referência inválida.")?;
            let h = self.detect()?;
            if h.container || h.arch != r.arch || !h.managers.iter().any(|m| m == "flatpak") {
                return Err(fail(
                    Kind::Incompatible,
                    "Confira o ambiente direto, a arquitetura e o Flatpak.",
                ));
            }
            poll(cancel)?;
            self.env.check_flatpak(r, cancel)?;
            draft_for(r)
        })
    }

    pub(super) fn verified(
        &self,
        id: Id,
        reference: &str,
        cancel: &AtomicBool,
    ) -> Result<VerifiedImage> {
        self.query(id, cancel, || {
            let (repo, tag) = reference
                .rsplit_once(':')
                .ok_or_else(|| fail(Kind::Invalid, "Falta a tag."))?;
            ensure(
                boxes::valid_repository(repo) && validation::simple(tag) && !tag.contains('+'),
                "Imagem inválida.",
            )?;
            let arch = self.detect()?.arch;
            poll(cancel)?;
            let image = self.box_creator.verify_image(reference, &arch, cancel)?;
            ensure(
                image.requested == reference
                    && image.arch == arch
                    && image
                        .pinned
                        .split_once("@sha256:")
                        .is_some_and(|(p, d)| p == repo && lower_sha(d)),
                "O manifesto recebido diverge da seleção.",
            )?;
            Ok(image)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn package() -> FlatpakRef {
        FlatpakRef {
            remote: UserRemote {
                name: "flathub".into(),
                fingerprint: "a".repeat(64),
            },
            app_id: "org.example.Editor".into(),
            arch: "x86_64".into(),
            branch: "stable".into(),
        }
    }

    #[test]
    fn generated_flatpak_help_needs_no_dependencies() {
        let d = draft_for(&package()).unwrap();
        let output = std::process::Command::new("/bin/bash")
            .env_clear()
            .env("PATH", "/nonexistent")
            .args(["-c", &d.bash, "editor", "--help"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("--uninstall"));
    }

    #[test]
    fn generated_flatpak_lifecycle_preserves_unowned_state() {
        struct TempDir(std::path::PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        let temp = TempDir(std::env::temp_dir().join(format!("installapps-{}", Id::new_v4())));
        std::fs::create_dir(&temp.0).unwrap();
        let script = temp.0.join("generated");
        std::fs::write(&script, draft_for(&package()).unwrap().bash).unwrap();
        let output = std::process::Command::new("/bin/bash")
            .env_clear()
            .current_dir(&temp.0)
            .args(["-c", include_str!("../tests/flatpak-script.sh"), "fixture"])
            .arg(&script)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "exit code {:?}\nstdout: {}\nstderr: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    #[test]
    fn draft_preserves_ref_and_rejects_shell_text() {
        let mut r = package();
        let d = draft_for(&r).unwrap();
        assert!(
            d.bash
                .contains("remote='flathub' ref='app/org.example.Editor/x86_64/stable'")
        );
        assert_eq!(d.target.destination, Destination::Direct);
        for bad in ["-y", "a/b", "a b", "x\n", "x'", "$(id)", "a..b"] {
            r.branch = bad.into();
            assert!(draft_for(&r).is_err());
        }
    }
}
