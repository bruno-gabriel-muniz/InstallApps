use super::*;
use std::process::{Command, Stdio};
pub struct Git(pub PathBuf);
fn git(dir: &Path, args: &[&str], data: &str) -> Result<String> {
    let problem = || {
        error(
            Kind::Storage,
            "Falha no Git local. Confira Git, espaço e permissões. O rascunho pode ser corrigido.",
        )
    };
    let mut child = Command::new("git")
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgSign=false",
            "-c",
            "user.name=InstallApps",
            "-c",
            "user.email=local@installapps.invalid",
            "-c",
            "gc.auto=0",
        ])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| problem())?;
    let written = child.stdin.take().unwrap().write_all(data.as_bytes());
    let o = child.wait_with_output().map_err(|_| problem())?;
    if !o.status.success() || written.is_err() {
        return Err(problem());
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().into())
}
impl VersionControl for Git {
    fn commit(&self, p: Id, s: Id, parent: Option<&str>, d: &Draft) -> Result<String> {
        let path = self.0.join(p.to_string());
        private(&path)?;
        let run = |args: &[&str], data: &str| git(&path, args, data);
        if !path.join("HEAD").exists() {
            run(&["init", "--bare", "--template="], "")?;
        }
        let blob = |data: &str| run(&["hash-object", "-w", "--stdin", "--no-filters"], data);
        let code = blob(&d.bash)?;
        let meta = blob(&json(&(&d.name, &d.description, &d.author, &d.target))?)?;
        let tree = run(
            &["mktree"],
            &format!("100644 blob {code}\tscript.sh\n100644 blob {meta}\tmetadata.json\n"),
        )?;
        let mut args = vec!["commit-tree", &tree];
        if let Some(oid) = parent {
            if ![40, 64].contains(&oid.len()) || !oid.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(error(Kind::Storage, "Pai Git inválido."));
            }
            args.extend(["-p", oid])
        }
        let oid = run(&args, "Save installation script\n")?;
        // O banco fornece o pai. A próxima escrita substitui referências órfãs.
        run(&["update-ref", &format!("refs/scripts/{s}"), &oid], "")?;
        Ok(oid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orphan_does_not_change_parent() {
        let tmp = tempfile::tempdir().unwrap();
        let g = Git(tmp.path().into());
        let p = Id::new_v4();
        let s = Id::new_v4();
        let save = |parent, body: &str| {
            g.commit(
                p,
                s,
                parent,
                &Draft {
                    bash: body.into(),
                    name: "Teste".into(),
                    author: "Local".into(),
                    description: String::new(),
                    target: Target {
                        destination: Destination::Direct,
                        distros: vec![],
                        arches: vec![],
                        requires: vec![],
                    },
                },
            )
            .unwrap()
        };
        let first = save(None, "true");
        let orphan = save(Some(&first), "false");
        let head = save(Some(&first), "printf ok");
        assert_ne!(orphan, head);
        assert_eq!(
            git(
                &tmp.path().join(p.to_string()),
                &["rev-parse", &format!("{head}^")],
                ""
            )
            .unwrap(),
            first
        );
    }
}
