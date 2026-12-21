// Compiled only into the temporary AT-SPI test binary by test-boxes.sh.
use installapps_core::contracts::*;
use std::{fs, path::PathBuf, thread, time::Duration};

fn root() -> PathBuf {
    std::env::var_os("INSTALLAPPS_FIXTURE")
        .expect("test fixture path")
        .into()
}

fn hold(name: &str) {
    let root = root();
    let delay = root.join(format!("{name}-delay"));
    if !delay.exists() {
        return;
    }
    fs::write(root.join(format!("{name}-started")), "").unwrap();
    // Intentionally finish late so the facade and GUI must reject the reply.
    for _ in 0..150 {
        if !delay.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

pub(super) fn apps(mode: CatalogMode) -> Result<AppCatalog> {
    if root().join("catalog-error").exists() {
        return Err(Failure {
            kind: Kind::Invalid,
            message: "Metadados de teste inválidos.".into(),
        });
    }
    if mode == CatalogMode::Refresh {
        fs::write(root().join("catalog-refreshed"), "").unwrap();
        hold("catalog");
    }
    let remote = UserRemote {
        name: "fixture".into(),
        fingerprint: "a".repeat(64),
    };
    if root().join("catalog-empty").exists() {
        return Ok(AppCatalog {
            entries: Vec::new(),
            remotes: vec![remote],
            updated_utc: None,
            state: CatalogState::NoMetadata,
        });
    }
    let app = |name: &str, key: &str, package| AppEntry {
        key: key.into(),
        name: name.into(),
        aliases: vec![],
        summary: "Metadados de teste".into(),
        maintainer: Some("Equipe de teste".into()),
        version: Some("1.0".into()),
        source: "Catálogo de teste".into(),
        related: vec![],
        package,
    };
    let mut player = app("Reprodutor Livre", "player", None);
    player.aliases.push("Áudio".into());
    player.related.push("alternative".into());
    let alternative = app(
        "Editor de Som",
        "alternative",
        Some(FlatpakRef {
            app_id: "org.example.Sound".into(),
            remote: remote.clone(),
            arch: std::env::consts::ARCH.into(),
            branch: "stable".into(),
        }),
    );
    let mut entries = vec![player, alternative];
    entries.extend((1..=42).map(|number| {
        app(
            &format!("Utilitário {number:02}"),
            &format!("org.example.Utility{number:02}"),
            None,
        )
    }));
    Ok(AppCatalog {
        entries,
        remotes: vec![remote],
        updated_utc: Some(1),
        state: if mode == CatalogMode::Refresh {
            CatalogState::Offline
        } else {
            CatalogState::Ready
        },
    })
}

pub(super) fn check(selected: &FlatpakRef) -> Result<()> {
    assert_eq!(selected.app_id, "org.example.Sound");
    assert_eq!(selected.remote.name, "fixture");
    fs::write(root().join("flatpak-checked"), "").unwrap();
    hold("flatpak");
    if root().join("flatpak-error").exists() {
        return Err(Failure {
            kind: Kind::Conflict,
            message: "O remoto Flatpak mudou.".into(),
        });
    }
    Ok(())
}

pub(super) fn verify(reference: &str, arch: &str) -> Result<VerifiedImage> {
    let candidates = [
        "docker.io/library/ubuntu:24.04",
        "docker.io/library/ubuntu:22.04",
        "quay.io/toolbx/ubuntu-toolbox:24.04",
        "quay.io/toolbx-images/debian-toolbox:13",
        "quay.io/toolbx-images/debian-toolbox:12",
    ];
    let position = candidates.iter().position(|r| *r == reference).unwrap();
    hold("oci");
    if root().join("oci-error").exists() {
        return Err(Failure {
            kind: Kind::Unavailable,
            message: "Registro de teste indisponível.".into(),
        });
    }
    let (repo, _) = reference.rsplit_once(':').unwrap();
    Ok(VerifiedImage {
        requested: reference.into(),
        arch: arch.into(),
        pinned: format!("{repo}@sha256:{:064x}", position + 1),
    })
}
