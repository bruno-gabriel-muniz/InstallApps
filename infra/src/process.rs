use super::*;
use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::{
    io::Read,
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

pub(super) const PATH: &str = "/usr/bin:/bin:/usr/local/bin";
pub(super) fn command(bin: &str) -> Command {
    let mut c = Command::new(bin);
    c.env_clear().env("PATH", PATH).env("LANG", "C.UTF-8");
    for k in [
        "HOME",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
        "XDG_DATA_HOME",
        "XDG_STATE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_CACHE_HOME",
        "XAUTHORITY",
    ] {
        if let Some(v) = std::env::var_os(k) {
            c.env(k, v);
        }
    }
    c
}
fn problem() -> Failure {
    error(
        Kind::Process,
        "Falha ao iniciar ou acompanhar o processo. Confira Bash, permissões e destino.",
    )
}

fn signal(child: &Child, s: Signal) {
    let _ = killpg(Pid::from_raw(child.id() as i32), s);
}
fn stop(child: &mut Child) {
    signal(child, Signal::SIGTERM);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        let _ = child.try_wait();
        if killpg(Pid::from_raw(child.id() as i32), None).is_err() {
            break;
        }
        thread::sleep(Duration::from_millis(30))
    }
    signal(child, Signal::SIGKILL);
    let _ = child.wait();
}

/// Drena os dois canais mesmo após truncar o texto visível.
fn drain(mut pipe: impl Read + Send + 'static, tag: &'static str, tx: mpsc::SyncSender<String>) {
    thread::spawn(move || {
        let mut buf = [0u8; 8192];
        let mut escape = 0;
        while let Ok(n) = pipe.read(&mut buf) {
            if n == 0 {
                break;
            }
            let mut clean = String::new();
            for c in String::from_utf8_lossy(&buf[..n]).chars() {
                match (escape, c) {
                    (0, '\x1b') => escape = 1,
                    (1, '[') => escape = 2,
                    (1, ']') => escape = 3,
                    (2, '@'..='~') | (3, '\x07') | (1, _) => escape = 0,
                    (0, c) if !c.is_control() || matches!(c, '\n' | '\t') => clean.push(c),
                    _ => (),
                }
            }
            if !clean.is_empty() && tx.send(format!("{tag}{clean}")).is_err() {
                break;
            }
        }
    });
}
const LIMIT: usize = 256 * 1024;
const MARK: &str = "\n[Saída truncada]\n";
struct Captured {
    status: Status,
    code: Option<i32>,
    log: String,
}

fn supervise(
    cmd: &mut Command,
    input: Option<Vec<u8>>,
    limit: u32,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(String),
    tag: bool,
    mut interrupt: impl FnMut(),
) -> Result<Captured> {
    let mut child = cmd
        .process_group(0)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| problem())?;
    if let Some(data) = input {
        let mut stdin = child.stdin.take().unwrap();
        thread::spawn(move || {
            let _ = stdin.write_all(&data);
        });
    }
    let (tx, rx) = mpsc::sync_channel(16);
    drain(
        child.stdout.take().unwrap(),
        if tag { "[saída] " } else { "" },
        tx.clone(),
    );
    drain(
        child.stderr.take().unwrap(),
        if tag { "[erro] " } else { "" },
        tx,
    );
    let start = Instant::now();
    let mut done = None;
    let mut closed = false;
    let mut status = Status::Running;
    let mut code = None;
    let mut log = String::new();
    let mut truncated = false;
    loop {
        if done.is_none() {
            if let Some(exit) = child.try_wait().map_err(|_| problem())? {
                code = exit.code();
                status = if exit.success() {
                    Status::Succeeded
                } else {
                    Status::Failed
                };
                done = Some(Instant::now());
            } else if cancel.load(Ordering::Acquire)
                || start.elapsed() >= Duration::from_secs(limit.into())
            {
                status = if cancel.load(Ordering::Acquire) {
                    Status::Cancelled
                } else {
                    Status::TimedOut
                };
                interrupt();
                stop(&mut child);
                done = Some(Instant::now());
            }
        }
        if done.is_some_and(|at| closed || at.elapsed() > Duration::from_millis(500)) {
            break;
        }
        if closed {
            thread::sleep(Duration::from_millis(15));
            continue;
        }
        match rx.recv_timeout(Duration::from_millis(15)) {
            Ok(mut line) if !truncated => {
                let room = LIMIT - MARK.len() - log.len();
                if line.len() > room {
                    line.truncate(line.floor_char_boundary(room));
                    line.push_str(MARK);
                    truncated = true;
                }
                log.push_str(&line);
                emit(line)
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => closed = true,
            _ => (),
        }
    }
    Ok(Captured { status, code, log })
}
pub(super) fn query(cmd: &mut Command, data: Option<&str>) -> Result<String> {
    let out = supervise(
        cmd,
        data.map(|s| s.as_bytes().to_vec()),
        5,
        &AtomicBool::new(false),
        &mut |_| {},
        false,
        || {},
    )?;
    if out.status == Status::Succeeded && !out.log.ends_with(MARK) {
        Ok(out.log)
    } else {
        Err(problem())
    }
}

pub(super) fn exists(cmd: &mut Command) -> Result<bool> {
    let out = supervise(
        cmd,
        None,
        5,
        &AtomicBool::new(false),
        &mut |_| {},
        false,
        || {},
    )?;
    match (out.status, out.code) {
        (Status::Succeeded, Some(0)) => Ok(true),
        (Status::Failed, Some(1)) if out.log.is_empty() => Ok(false),
        _ => Err(problem()),
    }
}
pub(super) fn effect(cmd: &mut Command, limit: u32, cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(error(Kind::Cancelled, "Criação cancelada."));
    }
    if limit == 0 {
        return Err(error(Kind::Timeout, "Prazo esgotado."));
    }
    match supervise(cmd, None, limit, cancel, &mut |_| {}, false, || {})?.status {
        Status::Succeeded => Ok(()),
        Status::Cancelled => Err(error(Kind::Cancelled, "Criação cancelada.")),
        Status::TimedOut => Err(error(Kind::Timeout, "Prazo esgotado.")),
        _ => Err(problem()),
    }
}

pub struct Bash(pub super::system::Linux);

/// O nome em /proc permite ao Bash abrir a descrição sem expor um caminho
/// gravável. O kernel recusa inclusive gravações feitas pelo próprio usuário.
fn sealed(bytes: &[u8]) -> Result<File> {
    use nix::fcntl::{FcntlArg, SealFlag, fcntl};
    use nix::sys::memfd::{MFdFlags, memfd_create};
    let fd = memfd_create(
        "installapps",
        MFdFlags::MFD_CLOEXEC | MFdFlags::MFD_ALLOW_SEALING,
    )
    .map_err(|_| problem())?;
    let mut file = File::from(fd);
    file.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(storage)?;
    file.write_all(bytes).map_err(storage)?;
    let seals = SealFlag::F_SEAL_WRITE
        | SealFlag::F_SEAL_GROW
        | SealFlag::F_SEAL_SHRINK
        | SealFlag::F_SEAL_SEAL;
    fcntl(&file, FcntlArg::F_ADD_SEALS(seals)).map_err(|_| problem())?;
    Ok(file)
}

impl Runner for Bash {
    fn run(
        &self,
        step: &Step,
        timeout: u32,
        cancel: &AtomicBool,
        output: &mut dyn FnMut(String),
    ) -> Result<Outcome> {
        use std::os::fd::AsRawFd;
        let r = &step.revision;
        if nix::unistd::Uid::effective().is_root() || !step.check.blockers.is_empty() {
            return Err(problem());
        }
        let tmp = tempfile::tempdir().map_err(storage)?;
        let script;
        let token = Id::new_v4().to_string();
        let mut cmd;
        let mut input = None;
        let selected = step.site.selected_box.as_ref();
        let args: &[_] = match step.invocation {
            Invocation::NoArguments => &[],
            Invocation::Install => &["--install"],
            Invocation::Check => &["--check"],
            Invocation::Uninstall => &["--uninstall"],
        };
        if let Some(b) = selected {
            cmd = self.0.inside(b)?;
            cmd.args([
                "bash",
                "--noprofile",
                "--norc",
                "-c",
                include_str!("supervisor.sh"),
                "step",
                &token,
                &timeout.to_string(),
            ]);
            input = Some(r.content.bash.as_bytes().to_vec());
        } else {
            if r.content.target.destination != Destination::Direct {
                return Err(problem());
            }
            script = sealed(r.content.bash.as_bytes())?;
            cmd = command("/bin/bash");
            cmd.current_dir(tmp.path())
                .args(["--noprofile", "--norc"])
                .arg(format!(
                    "/proc/{}/fd/{}",
                    std::process::id(),
                    script.as_raw_fd()
                ));
        }
        cmd.args(args);
        let mut confirmed = true;
        let out = supervise(&mut cmd, input, timeout, cancel, output, true, || {
            if let Some(b) = selected {
                confirmed = self
                    .0
                    .inside(b)
                    .and_then(|mut c| {
                        query(
                            c.args([
                                "bash",
                                "--noprofile",
                                "--norc",
                                "-c",
                                include_str!("interrupt.sh"),
                                "stop",
                                &token,
                            ]),
                            None,
                        )
                    })
                    .is_ok();
            }
        })?;
        if !confirmed {
            return Err(error(
                Kind::Process,
                "Não foi possível confirmar a interrupção interna. Confira a caixa.",
            ));
        }
        Ok(Outcome {
            script: r.script,
            revision: r.id,
            destination: r.content.target.destination,
            operation: step.operation,
            invocation: step.invocation,
            status: out.status,
            code: out.code,
            log: out.log,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(body: &str) -> Command {
        let mut cmd = command("/bin/sh");
        cmd.args(["-c", body]);
        cmd
    }

    #[test]
    fn command_probe_distinguishes_absence_from_failure() {
        assert!(exists(&mut shell("exit 0")).unwrap());
        assert!(!exists(&mut shell("exit 1")).unwrap());
        for body in ["printf failure >&2; exit 1", "exit 2"] {
            assert_eq!(exists(&mut shell(body)).unwrap_err().kind, Kind::Process);
        }

        let root = tempfile::tempdir().unwrap();
        let mut missing = Command::new(root.path().join("missing"));
        assert_eq!(query(&mut missing, None).unwrap_err().kind, Kind::Process);
    }

    #[test]
    fn query_output_removes_terminal_title_and_colour_sequences() {
        let mut cmd = shell(r"printf '\033]0;hidden\007\033[31mvisible\033[0m\r\n'");
        assert_eq!(query(&mut cmd, None).unwrap(), "visible\n");
    }

    #[test]
    fn effect_reports_timeouts_and_cancellation() {
        let stop = AtomicBool::new(false);
        assert_eq!(
            effect(&mut shell("exec sleep 20"), 0, &stop)
                .unwrap_err()
                .kind,
            Kind::Timeout
        );
        stop.store(true, Ordering::Release);
        assert_eq!(
            effect(&mut shell("exec sleep 20"), 1, &stop)
                .unwrap_err()
                .kind,
            Kind::Cancelled
        );
        stop.store(false, Ordering::Release);
        assert_eq!(
            effect(&mut shell("exec sleep 20"), 1, &stop)
                .unwrap_err()
                .kind,
            Kind::Timeout
        );
    }
}
