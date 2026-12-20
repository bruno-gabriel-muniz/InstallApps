use std::{
    env, fs, io,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::PathBuf,
};

pub(super) const VERSION: &str = env!("CARGO_PKG_VERSION");
pub(super) const FORMAT: &str = env!("IA_FORMAT");
// These describe approved interface revisions independent of the release version.
const CONTRACT: &str = "1.4";
const GUI: &str = "0.4";
pub(super) const REPOSITORY: &str = "https://github.com/bruno-gabriel-muniz/InstallApps";

pub(super) fn build() -> String {
    format!(
        "version={VERSION}\ncommit={}\nsource_sha256={}\nsource_state={}\narchitecture={}\ntarget={}\nprofile={}\nformat={FORMAT}\ncontracts={CONTRACT}\ngui={GUI}\nrepository={REPOSITORY}",
        env!("IA_COMMIT"),
        env!("IA_SOURCE"),
        env!("IA_SOURCE_STATE"),
        env::consts::ARCH,
        env!("IA_TARGET"),
        env!("IA_PROFILE"),
    )
}

pub(super) fn identifier() -> &'static str {
    let commit = env!("IA_COMMIT");
    if commit == "archive" {
        &env!("IA_SOURCE")[..12]
    } else {
        &commit[..12]
    }
}

pub(super) fn executable() -> Option<PathBuf> {
    if FORMAT == "appimage" {
        return env::var_os("INSTALLAPPS_APPIMAGE")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute());
    }
    env::current_exe().ok()
}

fn container() -> bool {
    [
        "/run/.containerenv",
        "/.dockerenv",
        "/run/systemd/container",
    ]
    .into_iter()
    .any(|path| fs::exists(path).unwrap_or(false))
        || env::var_os("container").is_some()
}

pub(super) fn diagnosis(sanitized: bool) -> String {
    let environment = if container() {
        "container"
    } else {
        "host-or-undetected"
    };
    let executable = match executable() {
        Some(_) if sanitized => "[omitido]",
        Some(ref path) => {
            return format!(
                "{}\nenvironment={environment}\nexecutable={:?}\ngtk={}.{}.{}",
                build(),
                path,
                gtk::major_version(),
                gtk::minor_version(),
                gtk::micro_version()
            );
        }
        None => "unavailable",
    };
    format!(
        "{}\nenvironment={environment}\nexecutable={executable}\ngtk={}.{}.{}",
        build(),
        gtk::major_version(),
        gtk::minor_version(),
        gtk::micro_version()
    )
}

pub(super) fn cli() -> bool {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--version" => println!("InstallApps {VERSION}"),
        [flag] if flag == "--build-info" => println!("{}", build()),
        [flag] if flag == "--diagnose" => println!("{}", diagnosis(false)),
        [flag, option] if flag == "--diagnose" && option == "--sanitized" => {
            println!("{}", diagnosis(true));
        }
        _ => return false,
    }
    true
}

// The installer uses the same flock, acquired only for the graphical session.
pub(super) fn session_lock() -> io::Result<Option<fs::File>> {
    let Some(dir) = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) else {
        return Ok(None);
    };
    if !dir.is_absolute() {
        return Ok(None);
    }
    let meta = match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() && meta.mode() & 0o777 == 0o700 => meta,
        _ => return Ok(None),
    };
    let lock = dir.join("installapps.maintenance.lock");
    if let Ok(lock_meta) = fs::symlink_metadata(&lock)
        && (!lock_meta.is_file() || lock_meta.uid() != meta.uid())
    {
        return Err(io::Error::other("bloqueio de manutenção inválido"));
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .mode(0o600)
        .open(lock)?;
    file.try_lock_shared().map_err(io::Error::from)?;
    Ok(Some(file))
}
