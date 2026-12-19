// Referência para core/src/discovery.rs. Métodos privados de Service.
use super::*;
use std::sync::atomic::Ordering;

fn poll(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(fail(Kind::Cancelled, "Consulta cancelada."));
    }
    Ok(())
}

fn lower_sha(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
}

fn real_ref(r: &FlatpakRef) -> bool {
    let mut parts = r.app_id.split('.');
    let first = |s: &str| {
        s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    };
    let last = parts.next_back().unwrap_or_default();
    r.app_id.len() <= 255
        && parts.clone().count() >= 2
        && parts.all(first)
        && last.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && last.bytes().all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
        && validation::simple(&r.remote.name)
        && lower_sha(&r.remote.fingerprint)
        && validation::simple(&r.arch)
        && validation::simple(&r.branch)
        && !r.branch.contains("..")
}

fn draft_for(r: &FlatpakRef) -> Result<Draft> {
    ensure(real_ref(r), "Referência Flatpak inválida.")?;
    let d = Draft {
        name: r.app_id.chars().take(80).collect(),
        description: "Flatpak de usuário. A origem foi conferida ao preparar este rascunho. Confira o remoto antes de executar, pois sua configuração pode mudar.".into(),
        bash: format!(
            "#!/usr/bin/env bash\nset -euo pipefail\ncommand -v flatpak >/dev/null\nflatpak install --user --noninteractive '{}' 'app/{}/{}/{}'\n",
            r.remote.name, r.app_id, r.arch, r.branch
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
        let value = f()?;
        poll(cancel)?;
        if self.open(id)?.generation != generation {
            return Err(conflict());
        }
        poll(cancel)?;
        Ok(value)
    }

    pub(super) fn read_apps(&self, id: Id, mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog> {
        self.query(id, cancel, || {
            let c = self.env.apps(mode, cancel)?;
            let mut sources = std::collections::HashMap::new();
            for remote in &c.remotes {
                ensure(validation::simple(&remote.name) && lower_sha(&remote.fingerprint)
                    && sources.insert(remote.name.as_str(), remote).is_none(), "Origem inválida ou ambígua.")?;
            }
            let mut keys = std::collections::HashSet::new();
            for e in &c.entries {
                poll(cancel)?;
                ensure(!e.key.is_empty() && keys.insert(&e.key), "Chave inválida ou repetida.")?;
                if let Some(r) = &e.package {
                    ensure(real_ref(r) && sources.get(r.remote.name.as_str()).copied() == Some(&r.remote),
                        "Pacote sem origem válida.")?;
                }
            }
            Ok(c)
        })
    }

    pub(super) fn flatpak_draft(&self, id: Id, r: &FlatpakRef, cancel: &AtomicBool) -> Result<Draft> {
        self.query(id, cancel, || {
            ensure(real_ref(r), "Referência inválida.")?;
            let h = self.detect()?;
            if h.container || h.arch != r.arch || !h.managers.iter().any(|m| m == "flatpak") {
                return Err(fail(Kind::Incompatible, "Confira o ambiente direto, a arquitetura e o Flatpak."));
            }
            poll(cancel)?;
            self.env.check_flatpak(r, cancel)?;
            draft_for(r)
        })
    }

    pub(super) fn verified(&self, id: Id, reference: &str, cancel: &AtomicBool) -> Result<VerifiedImage> {
        self.query(id, cancel, || {
            let (repo, tag) = reference.rsplit_once(':').ok_or_else(|| fail(Kind::Invalid, "Falta a tag."))?;
            ensure(repo.len() <= 255 && repo.contains('/') && validation::simple(tag)
                && repo.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"./_-".contains(&b)),
                "Imagem inválida.")?;
            let arch = self.detect()?.arch;
            poll(cancel)?;
            let image = self.box_creator.verify_image(reference, &arch, cancel)?;
            ensure(image.requested == reference && image.arch == arch
                && image.pinned.split_once("@sha256:").is_some_and(|(p,d)| p == repo && lower_sha(d)),
                "O manifesto recebido diverge da seleção.")?;
            Ok(image)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_preserves_ref_and_rejects_shell_text() {
        let mut r = FlatpakRef {
            remote: UserRemote {name: "flathub".into(), fingerprint: "a".repeat(64)},
            app_id: "org.example.Editor".into(), arch: "x86_64".into(), branch: "stable".into(),
        };
        let d = draft_for(&r).unwrap();
        assert!(d.bash.contains("'flathub' 'app/org.example.Editor/x86_64/stable'"));
        assert_eq!(d.target.destination, Destination::Direct);
        for bad in ["-y","a/b","a b","x\n","x'","$(id)","a..b"] {
            r.branch = bad.into();
            assert!(draft_for(&r).is_err());
        }
    }
}
