use sha2::{Digest, Sha256};
use std::{fs, io, path::Path, process::Command};

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn hash(root: &Path, path: &Path, digest: &mut Sha256) -> io::Result<()> {
    if path.is_dir() {
        let mut entries = fs::read_dir(path)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            hash(root, &entry.path(), digest)?;
        }
    } else {
        let name = path
            .strip_prefix(root)
            .unwrap()
            .as_os_str()
            .as_encoded_bytes();
        let bytes = fs::read(path)?;
        for part in [name, &bytes] {
            digest.update((part.len() as u64).to_le_bytes());
            digest.update(part);
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest).parent().unwrap();
    let commit = git(root, &["rev-parse", "--show-toplevel"])
        .filter(|top| Path::new(top.trim()) == root)
        .and_then(|_| git(root, &["rev-parse", "HEAD"]));
    let state = if commit.is_some() {
        for name in ["HEAD", "index", "packed-refs", "refs"] {
            if let Some(path) = git(
                root,
                &["rev-parse", "--path-format=absolute", "--git-path", name],
            ) {
                let path = Path::new(path.trim());
                if path.exists() {
                    println!("cargo::rerun-if-changed={}", path.display());
                }
            }
        }
        git(
            root,
            &[
                "status",
                "--porcelain",
                "--untracked-files=normal",
                "--",
                "Cargo.toml",
                "Cargo.lock",
                "core",
                "infra",
                "desktop",
                "data",
            ],
        )
        .map(|status| if status.is_empty() { "clean" } else { "dirty" })
        .unwrap_or("unknown")
    } else {
        "unknown"
    };
    let mut digest = Sha256::new();
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "core/Cargo.toml",
        "core/src",
        "infra/Cargo.toml",
        "infra/src",
        "desktop/Cargo.toml",
        "desktop/build.rs",
        "desktop/src",
        "data",
    ] {
        println!(
            "cargo::rerun-if-changed={name}",
            name = root.join(name).display()
        );
        hash(root, &root.join(name), &mut digest)?;
    }
    println!("cargo::rerun-if-env-changed=INSTALLAPPS_BUILD_FORMAT");
    let format = match std::env::var("INSTALLAPPS_BUILD_FORMAT").as_deref() {
        Ok("native") => "native",
        Ok("appimage") => "appimage",
        _ => "cargo",
    };
    for (key, value) in [
        (
            "COMMIT",
            commit
                .as_deref()
                .map(str::trim)
                .unwrap_or("archive")
                .to_owned(),
        ),
        ("SOURCE", format!("{:x}", digest.finalize())),
        ("SOURCE_STATE", state.to_owned()),
        ("FORMAT", format.to_owned()),
        ("PROFILE", std::env::var("PROFILE").unwrap()),
        ("TARGET", std::env::var("TARGET").unwrap()),
    ] {
        println!("cargo::rustc-env=IA_{key}={value}");
    }
    Ok(())
}
