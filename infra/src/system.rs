use super::process::{PATH, command, query};
use super::*;
use nix::unistd::Uid;
use std::{io::Read, process::Command};

pub struct Linux;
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
fn container() -> bool {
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
fn runtime() -> Command {
    let mut c = command("podman");
    c.arg("--remote=false");
    c
}
fn valid(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit())
}
pub(super) fn inside(b: &BoxInfo) -> Result<Command> {
    if !valid(&b.container_id) || b.runtime != "podman" || !b.running || container() {
        return Err(denied());
    }
    let mut c = runtime();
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
        if container()
            || Uid::effective().is_root()
            || !command_available("distrobox")
            || query(
                runtime().args(["info", "--format", "{{.Host.Security.Rootless}}"]),
                None,
            )?
            .trim()
                != "true"
        {
            return Err(denied());
        }
        let lines = query(
            runtime().args([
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
            inside(b)?.args([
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
                let mut c = inside(b)?;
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
                    inside(b)?.args([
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
