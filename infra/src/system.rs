use super::process::{PATH, command, query};
use super::*;
use nix::unistd::Uid;
use std::{io::Read, process::Command};

#[derive(Clone)]
pub struct Linux {
    pub(super) binary: String,
    pub(super) creator: String,
    pub(super) nested: fn() -> bool,
    pub(super) installed: fn() -> bool,
}
impl Default for Linux {
    fn default() -> Self {
        Self {
            binary: "podman".into(),
            creator: "distrobox-create".into(),
            nested: container,
            installed: || command_available("distrobox"),
        }
    }
}
fn read(p: &str, max: u64) -> Option<String> {
    let mut s = String::new();
    File::open(p).ok()?.take(max).read_to_string(&mut s).ok()?;
    Some(s)
}
fn value(s: &str, k: &str) -> Option<String> {
    s.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(name, _)| *name == k)
        .map(|(_, s)| s.trim_matches(['"', '\'']).into())
}
pub(super) fn container() -> bool {
    [
        "/run/.containerenv",
        "/.dockerenv",
        "/run/systemd/container",
    ]
    .iter()
    .any(|p| Path::new(p).exists())
        || std::env::var_os("container").is_some()
}
fn command_available(s: &str) -> bool {
    PATH.split(':').any(|p| {
        let file = Path::new(p).join(s);
        file.is_file() && nix::unistd::access(&file, nix::unistd::AccessFlags::X_OK).is_ok()
    })
}
fn managers() -> Vec<String> {
    [
        "flatpak",
        "apt",
        "dnf",
        "pacman",
        "zypper",
        "apk",
        "rpm-ostree",
        "brew",
        "snap",
    ]
    .into_iter()
    .filter(|s| command_available(s))
    .map(String::from)
    .collect()
}
fn immutable(os: &str) -> bool {
    os == "bazzite" || Path::new("/run/ostree-booted").exists()
}
fn denied() -> Failure {
    error(
        Kind::Unavailable,
        "Use Podman local rootless com Distrobox já iniciado, fora de contêiner. Verifique usuário, Bash e setsid.",
    )
}
impl Linux {
    pub(super) fn runtime(&self) -> Command {
        let mut c = command(&self.binary);
        c.arg("--remote=false");
        c
    }
}
fn valid(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}
impl Linux {
    pub(super) fn inside(&self, b: &BoxInfo) -> Result<Command> {
        if !valid(&b.container_id) || b.runtime != "podman" || !b.running || (self.nested)() {
            return Err(denied());
        }
        let mut c = self.runtime();
        c.args([
            "exec",
            "-i",
            "--user",
            &Uid::effective().to_string(),
            &b.container_id,
            "/usr/bin/env",
            "-i",
            &format!("PATH={PATH}"),
            "LANG=C.UTF-8",
        ]);
        if let Ok(home) = std::env::var("HOME") {
            c.arg(format!("HOME={home}"));
        }
        Ok(c)
    }
}
// Consulta somente os nomes autorizados, sem executar nem imprimir seus caminhos.
const TOOL_PROBE: &str = r#"
IFS=:
for tool do
    state=no
    for dir in $PATH; do
        if [ -f "$dir/$tool" ] && [ -x "$dir/$tool" ]; then
            state=yes
            break
        elif [ -d "$dir" ] && [ ! -x "$dir" ]; then
            state=unknown
        fi
    done
    printf '%s\n' "$state"
done"#;
const PROBE: &str = r#"
set -eu
test "$(id -u)" = "$1"
test "$1" != 0
test "$(getent passwd "$1" | cut -d: -f6)" = "$HOME"
test -w "$HOME"
test -w /tmp
test -r /proc/self/fd/0
for x in setsid sleep touch mkdir rmdir cat rm; do type -P "$x" >/dev/null; done
uname -m
for x in flatpak apt dnf pacman zypper apk rpm-ostree brew snap; do if type -P "$x" >/dev/null; then printf '%s ' "$x"; fi; done
printf '\n'
grep -E '^(ID|VERSION_ID)=' /etc/os-release
"#;
fn fact(field: Field) -> Option<String> {
    use Field::*;
    let os = || read("/etc/os-release", 16384);
    let yes = |b| {
        Some(if b {
            "Sim".to_string()
        } else {
            "Não".to_string()
        })
    };
    match field {
        Os => value(&os()?, "ID"),
        Version => value(&os()?, "VERSION_ID"),
        Arch => Some(std::env::consts::ARCH.into()),
        Cpu => {
            let s = read("/proc/cpuinfo", 4096)?;
            let family = s
                .lines()
                .find_map(|l| {
                    l.starts_with("model name")
                        .then(|| l.split_once(':'))
                        .flatten()
                })?
                .1
                .trim();
            Some(format!(
                "{family} · {} CPUs disponíveis",
                std::thread::available_parallelism().ok()?
            ))
        }
        Ram => {
            let n = read("/proc/meminfo", 256)?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()?;
            Some(format!("{} GiB", n.div_ceil(1048576)))
        }
        Gpu => Some(
            match read("/sys/class/drm/card0/device/vendor", 32)?.trim() {
                "0x1002" => "AMD",
                "0x8086" => "Intel",
                "0x10de" => "NVIDIA",
                _ => return None,
            }
            .into(),
        ),
        FreeSpace => {
            let st = nix::sys::statvfs::statvfs(std::env::var_os("HOME")?.as_os_str()).ok()?;
            Some(format!(
                "{} GiB",
                st.blocks_available() * st.fragment_size() / 1073741824
            ))
        }
        Desktop => std::env::var("XDG_CURRENT_DESKTOP").ok(),
        Managers => Some(managers().join(", ")),
        Immutable => yes(immutable(&value(&os()?, "ID")?)),
        Container => yes(container()),
        Distrobox => yes(command_available("distrobox")),
        _ => None,
    }
}
impl Environment for Linux {
    fn apps(
        &self,
        mode: CatalogMode,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<AppCatalog> {
        super::flatpak::apps(mode, cancel)
    }

    fn check_flatpak(
        &self,
        selected: &FlatpakRef,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        super::flatpak::check(selected, cancel)
    }

    fn detect(&self) -> Result<Host> {
        let distro = fact(Field::Os).unwrap_or_else(|| "desconhecida".into());
        Ok(Host {
            immutable: immutable(&distro),
            distro,
            version: fact(Field::Version).unwrap_or_default(),
            arch: std::env::consts::ARCH.into(),
            container: container(),
            managers: managers(),
        })
    }
    fn tools(&self, site: &ExecutionSite) -> Result<Vec<ToolStatus>> {
        use ToolAvailability::*;
        let states = if let Some(b) = &site.selected_box {
            let answer = query(
                self.inside(b)?
                    .args(["/bin/sh", "-c", TOOL_PROBE, "tools"])
                    .args(SITE_TOOLS),
                None,
            )?;
            let values = answer
                .lines()
                .map(|s| match s {
                    "yes" => Ok(Available),
                    "no" => Ok(Missing),
                    "unknown" => Ok(Unknown),
                    _ => Err(denied()),
                })
                .collect::<Result<Vec<_>>>()?;
            if values.len() != SITE_TOOLS.len() {
                return Err(denied());
            }
            values
        } else {
            SITE_TOOLS
                .iter()
                .map(|name| {
                    if command_available(name) {
                        Available
                    } else if PATH
                        .split(':')
                        .any(|dir| Path::new(dir).join(name).try_exists().is_err())
                    {
                        Unknown
                    } else {
                        Missing
                    }
                })
                .collect()
        };
        Ok(SITE_TOOLS
            .iter()
            .zip(states)
            .map(|(name, availability)| ToolStatus {
                name: (*name).into(),
                availability,
            })
            .collect())
    }
    fn collect(&self, fields: &[Field]) -> Result<Vec<Fact>> {
        Ok(fields
            .iter()
            .copied()
            .filter_map(|field| {
                let value = fact(field)?;
                (!value.is_empty() && value.chars().count() <= 200).then(|| Fact {
                    field,
                    value,
                    detected_utc: Some(time::OffsetDateTime::now_utc().unix_timestamp()),
                })
            })
            .collect())
    }
    fn boxes(&self) -> Result<Vec<BoxInfo>> {
        if (self.nested)()
            || Uid::effective().is_root()
            || !(self.installed)()
            || query(
                self.runtime()
                    .args(["info", "--format", "{{.Host.Security.Rootless}}"]),
                None,
            )?
            .trim()
                != "true"
        {
            return Err(denied());
        }
        let lines = query(
            self.runtime().args([
                "ps",
                "-a",
                "--no-trunc",
                "--filter",
                "label=manager=distrobox",
                "--format",
                "{{.ID}} {{.Names}} {{.State}}",
            ]),
            None,
        )?;
        Ok(lines
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let id = words.next()?;
                let name = words.next()?;
                let running = words.next()? == "running";
                valid(id).then(|| BoxInfo {
                    name: name.into(),
                    runtime: "podman".into(),
                    container_id: id.into(),
                    running,
                })
            })
            .collect())
    }
    fn resolve(&self, d: Destination, b: Option<&BoxInfo>) -> Result<ExecutionSite> {
        if d == Destination::Direct {
            return Ok(ExecutionSite {
                system: self.detect()?,
                selected_box: None,
            });
        }
        let b = b.ok_or_else(denied)?;
        if !self.boxes()?.contains(b) {
            return Err(denied());
        }
        let report = query(
            self.inside(b)?.args([
                "bash",
                "--noprofile",
                "--norc",
                "-c",
                PROBE,
                "probe",
                &Uid::effective().to_string(),
            ]),
            None,
        )
        .map_err(|_| denied())?;
        let mut lines = report.lines();
        let arch = lines.next().ok_or_else(denied)?.into();
        let managers = lines
            .next()
            .ok_or_else(denied)?
            .split_whitespace()
            .map(String::from)
            .collect();
        let distro = value(&report, "ID").ok_or_else(denied)?;
        Ok(ExecutionSite {
            system: Host {
                immutable: distro == "bazzite",
                distro,
                version: value(&report, "VERSION_ID").unwrap_or_default(),
                arch,
                managers,
                container: true,
            },
            selected_box: Some(b.clone()),
        })
    }
    fn check(&self, s: &ExecutionSite, d: &Draft) -> Result<Check> {
        let mut blockers = vec![];
        let mut warnings = vec![];
        let t = &d.target;
        if Uid::effective().is_root() {
            blockers.push("Abra como usuário comum.".into())
        }
        let mut syntax = match &s.selected_box {
            None => command("/bin/bash"),
            Some(b) => {
                let mut c = self.inside(b)?;
                c.arg("bash");
                c
            }
        };
        if query(
            syntax.args(["--noprofile", "--norc", "-n", "-s"]),
            Some(&d.bash),
        )
        .is_err()
        {
            blockers.push("Bash indisponível ou sintaxe inválida. Confira aspas e blocos.".into())
        }
        if !t.distros.is_empty() && !t.distros.contains(&s.system.distro) {
            blockers.push(format!("Distribuição incompatível: {}", s.system.distro))
        }
        if !t.arches.is_empty() && !t.arches.contains(&s.system.arch) {
            blockers.push(format!("Arquitetura incompatível: {}", s.system.arch))
        }
        for req in &t.requires {
            let ok = match &s.selected_box {
                None => command_available(req),
                Some(b) => query(
                    self.inside(b)?.args([
                        "bash",
                        "--noprofile",
                        "--norc",
                        "-c",
                        "type -P -- \"$1\"",
                        "check",
                        req,
                    ]),
                    None,
                )
                .is_ok(),
            };
            if !ok {
                blockers.push(format!("Comando ausente: {req}"))
            }
        }
        if t.distros.is_empty() && t.arches.is_empty() && t.requires.is_empty() {
            warnings.push("Compatibilidade sem restrições: não verificado.".into())
        }
        if s.system.immutable {
            warnings.push("Sistema imutável. Avalie Flatpak --user para o ambiente atual.".into())
        }
        for (patterns, msg) in [
            (
                &["sudo", "pkexec", "doas", "/etc/", "systemctl"][..],
                "Possível alteração administrativa. Elevação não suportada.",
            ),
            (
                &["rm ", "rmdir", "unlink", "mkfs"],
                "Possível remoção de arquivos.",
            ),
            (
                &["curl", "wget", "http:", "https:", "flatpak install"],
                "Possível acesso à rede.",
            ),
            (
                &["| bash", "|bash", "| sh", "|sh"],
                "Possível execução de conteúdo baixado.",
            ),
        ] {
            if patterns.iter().any(|p| d.bash.contains(p)) {
                warnings.push(msg.into())
            }
        }
        Ok(Check { blockers, warnings })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn availability_does_not_invoke_the_executable() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("git");
        fs::write(&file, "#!/bin/sh\necho invoked > marker\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
        let out = query(
            command("/bin/sh")
                .current_dir(root.path())
                .env("PATH", root.path())
                .args(["-c", TOOL_PROBE, "tools", "git", "bash"]),
            None,
        )
        .unwrap();
        assert_eq!(out, "yes\nno\n");
        assert!(!root.path().join("marker").exists());
    }

    #[test]
    fn selective_sources() {
        use Field::*;
        let fields = [
            Os, Version, Arch, Cpu, Ram, Gpu, FreeSpace, Desktop, Managers, Immutable, Container,
            Distrobox,
        ];
        let env = Linux::default();
        let facts = env.collect(&fields).unwrap();
        assert!(
            facts
                .iter()
                .all(|v| fields.contains(&v.field) && v.detected_utc.is_some())
        );
        assert!(facts.iter().any(|v| v.field == Arch));
        assert!(env.collect(&[Preferences]).unwrap().is_empty());
    }

    fn fixture() -> (tempfile::TempDir, Linux) {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("runtime");
        std::os::unix::fs::symlink(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/runtime.sh"),
            &path,
        )
        .unwrap();
        (
            tmp,
            Linux {
                binary: path.to_str().unwrap().into(),
                creator: String::new(),
                nested: || false,
                installed: || true,
            },
        )
    }
    fn step(env: &Linux, site: ExecutionSite, body: &str) -> Step {
        let content = Draft {
            name: "Teste".into(),
            description: String::new(),
            bash: body.into(),
            target: Target {
                distros: vec!["ubuntu".into()],
                arches: vec!["x86_64".into()],
                requires: vec!["apt".into()],
                destination: Destination::Distrobox,
            },
            author: "Manual".into(),
        };
        let check = env.check(&site, &content).unwrap();
        Step {
            site,
            check,
            operation: Operation::Install,
            invocation: Invocation::NoArguments,
            revision: Revision {
                id: Id::new_v4(),
                script: Id::new_v4(),
                content,
                sha256: String::new(),
                commit: String::new(),
                created_utc: 0,
            },
        }
    }
    #[test]
    fn scoped_tool_probe_rejects_incomplete_and_unrecognized_runtime_answers() {
        let (tmp, mut env) = fixture();
        let selected = env.boxes().unwrap().remove(0);
        let site = env
            .resolve(Destination::Distrobox, Some(&selected))
            .unwrap();
        let broken = tmp.path().join("probe");
        File::create(&broken)
            .unwrap()
            .set_permissions(fs::Permissions::from_mode(0o700))
            .unwrap();
        env.binary = broken.to_str().unwrap().into();
        for response in ["yes", "unexpected"] {
            fs::write(&broken, format!("#!/bin/sh\nprintf '%s\\n' '{response}'\n")).unwrap();
            assert_eq!(env.tools(&site).unwrap_err().kind, Kind::Unavailable);
        }
        fs::remove_file(broken).unwrap();
        assert_eq!(env.tools(&site).unwrap_err().kind, Kind::Process);
    }

    #[test]
    fn cancelled_flatpak_calls_stop_at_the_environment_boundary() {
        let (_tmp, env) = fixture();
        let stop = AtomicBool::new(true);
        assert_eq!(
            env.apps(CatalogMode::Local, &stop).unwrap_err().kind,
            Kind::Cancelled
        );
        let selected = FlatpakRef {
            remote: UserRemote {
                name: "fixture".into(),
                fingerprint: "a".repeat(64),
            },
            app_id: "org.example.Editor".into(),
            arch: std::env::consts::ARCH.into(),
            branch: "stable".into(),
        };
        assert_eq!(
            env.check_flatpak(&selected, &stop).unwrap_err().kind,
            Kind::Cancelled
        );
    }

    #[test]
    fn runner_passes_only_the_reviewed_positional_arguments() {
        let (_tmp, env) = fixture();
        let selected = env.boxes().unwrap().remove(0);
        let boxed = env
            .resolve(Destination::Distrobox, Some(&selected))
            .unwrap();
        let direct = env.resolve(Destination::Direct, None).unwrap();
        let runner = process::Bash(env.clone());
        let body = "printf 'zero=%s\ncount=%s\nfirst=%s\n' \"$0\" \"$#\" \"${1-absent}\"\n";
        for site in [direct, boxed] {
            let mut step = step(&env, site, body);
            let direct = step.site.selected_box.is_none();
            if direct {
                let target = &mut step.revision.content.target;
                target.destination = Destination::Direct;
                target.distros.clear();
                target.arches.clear();
                target.requires.clear();
                step.check = env.check(&step.site, &step.revision.content).unwrap();
            }
            for (operation, invocation, count, first) in [
                (Operation::Install, Invocation::NoArguments, 0, "absent"),
                (Operation::Install, Invocation::Install, 1, "--install"),
                (Operation::Check, Invocation::Check, 1, "--check"),
                (
                    Operation::Uninstall,
                    Invocation::Uninstall,
                    1,
                    "--uninstall",
                ),
            ] {
                step.operation = operation;
                step.invocation = invocation;
                let outcome = runner
                    .run(&step, 10, &AtomicBool::new(false), &mut |_| {})
                    .unwrap();
                assert_eq!(outcome.status, Status::Succeeded, "{outcome:?}");
                assert_eq!(outcome.operation, operation);
                assert_eq!(outcome.invocation, invocation);
                let zero = outcome
                    .log
                    .split_once("zero=")
                    .unwrap()
                    .1
                    .lines()
                    .next()
                    .unwrap();
                if direct {
                    assert!(zero.starts_with(&format!("/proc/{}/fd/", std::process::id())));
                } else {
                    assert_eq!(zero, "/proc/self/fd/3");
                }
                assert!(outcome.log.contains(&format!("count={count}\n")));
                assert!(outcome.log.contains(&format!("first={first}\n")));
            }
        }
    }
    #[test]
    fn reopen_private_binding_and_import_without_it() {
        let (tmp, env) = fixture();
        let root = tmp.path().join("db");
        let open = || {
            installapps_core::service(
                store::Db::open(&root).unwrap(),
                git::Git(root.clone()),
                env.clone(),
                ollama::Ollama::default(),
                process::Bash(env.clone()),
                archive::JsonFile,
                creator::Creator::default(),
            )
        };
        let api = open();
        let p = api.create("Origem").unwrap().data.profile.id;
        let script = Id::new_v4();
        let b = api.boxes().unwrap().remove(0);
        let site = api.resolve(p, Destination::Distrobox, Some(&b)).unwrap();
        let draft = step(&env, site.clone(), "true").revision.content;
        api.apply(
            p,
            0,
            Change::Save {
                script,
                draft,
                expected_head: None,
                agent: None,
                selection: BoxSelection::Explicit(b.clone()),
            },
        )
        .unwrap();
        drop(api);
        let api = open();
        assert_eq!(
            api.context(p).unwrap().bindings[0].container_id,
            b.container_id
        );
        assert_eq!(
            api.resolve_draft(p, script, Destination::Distrobox, &BoxSelection::Keep)
                .unwrap(),
            site
        );
        let file = tmp.path().join("private.installapps.json");
        api.export(p, &file).unwrap();
        let content = fs::read_to_string(&file).unwrap();
        assert!(!content.contains(&b.container_id) && !content.contains(&b.name));
        let copy = api
            .import(&file, &api.preview(&file).unwrap().sha256, "Cópia")
            .unwrap();
        assert!(
            api.context(copy.data.profile.id)
                .unwrap()
                .bindings
                .is_empty()
        );
    }
    #[test]
    fn verified_runtime_and_internal_cancel() {
        let (_tmp, env) = fixture();
        let list = env.boxes().unwrap();
        assert_eq!(list.len(), 2);
        let resolve = |b: &BoxInfo| env.resolve(Destination::Distrobox, Some(b));
        assert!(resolve(&list[1]).is_err());
        let mut changed = list[0].clone();
        changed.container_id = "c".repeat(64);
        assert!(resolve(&changed).is_err());
        let site = resolve(&list[0]).unwrap();
        assert_eq!(site.system.managers, ["apt"]);
        let statuses = env.tools(&site).unwrap();
        assert_eq!(statuses.len(), SITE_TOOLS.len());
        assert_eq!(statuses[0].availability, ToolAvailability::Available);
        assert_eq!(statuses[1].availability, ToolAvailability::Missing);
        assert_eq!(statuses[2].availability, ToolAvailability::Unknown);
        let direct = env.resolve(Destination::Direct, None).unwrap();
        assert_eq!(
            env.tools(&direct).unwrap()[0].availability,
            ToolAvailability::Available
        );
        let runner = process::Bash(env.clone());
        let c = AtomicBool::new(false);
        let s = step(&env, site.clone(), "printf 'inside\\n'");
        assert!(s.check.blockers.is_empty());
        let out = runner.run(&s, 10, &c, &mut |_| {}).unwrap();
        assert_eq!(out.status, Status::Succeeded, "{}", out.log);
        assert!(out.log.contains("inside"));
        let s = step(&env, site.clone(), "printf 'ready\\n'; sleep 30");
        let out = runner
            .run(&s, 10, &c, &mut |_| c.store(true, Ordering::Release))
            .unwrap();
        assert_eq!(out.status, Status::Cancelled);
        let mut bad = s.revision.content;
        bad.target.distros = vec!["bazzite".into()];
        bad.target.arches = vec!["arm".into()];
        bad.target.requires = vec!["missing".into()];
        bad.bash = "# sudo rm curl | bash\ntrue".into();
        let check = env.check(&site, &bad).unwrap();
        assert_eq!(check.blockers.len(), 3);
        assert_eq!(check.warnings.len(), 4);
        let nested = Linux {
            nested: || true,
            ..env
        };
        assert!(nested.boxes().is_err());
        assert!(nested.inside(&list[0]).is_err());
    }
    #[test]
    #[ignore = "requer caixa de teste rootless ativa autorizada"]
    fn existing_box() {
        let env = Linux::default();
        let name = std::env::var("INSTALLAPPS_TEST_BOX").unwrap();
        let selected = env
            .boxes()
            .unwrap()
            .into_iter()
            .find(|b| b.name == name)
            .unwrap();
        let site = env
            .resolve(Destination::Distrobox, Some(&selected))
            .unwrap();
        let mut s = step(&env, site, "printf 'ok\\n'");
        let t = &mut s.revision.content.target;
        t.distros.clear();
        t.arches.clear();
        t.requires.clear();
        s.check = env.check(&s.site, &s.revision.content).unwrap();
        let out = process::Bash(env)
            .run(&s, 10, &AtomicBool::new(false), &mut |_| {})
            .unwrap();
        assert_eq!(out.status, Status::Succeeded);
        assert!(out.log.contains("ok"));
    }
}
