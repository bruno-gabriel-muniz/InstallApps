use super::{error, storage};
use gio::{Cancellable, glib, prelude::*};
use installapps_core::contracts::*;
use nix::{
    fcntl::{Flock, FlockArg},
    libc::{O_NOFOLLOW, O_NONBLOCK},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

mod api;
mod catalog;
mod input;
mod xml;

const CACHE_LIMIT: usize = 32 * 1024 * 1024;
const STEP: Duration = Duration::from_millis(15);
const MAX_ENTRIES: usize = 20_000;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Source {
    remote: UserRemote,
    dir: PathBuf,
}

struct Work<'a> {
    cancel: &'a AtomicBool,
    at: Instant,
}
impl<'a> Work<'a> {
    fn new(cancel: &'a AtomicBool, seconds: u64) -> Self {
        Self {
            cancel,
            at: Instant::now() + Duration::from_secs(seconds),
        }
    }

    fn poll(&self) -> Result<()> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(error(Kind::Cancelled, "Consulta Flatpak cancelada."));
        }
        if Instant::now() >= self.at {
            return Err(error(Kind::Timeout, "Prazo da consulta Flatpak esgotado."));
        }
        Ok(())
    }

    fn with_gio<T>(&self, action: impl FnOnce(&Cancellable) -> Result<T>) -> Result<T> {
        self.poll()?;
        let cancel = Cancellable::new();
        let result = thread::scope(|scope| {
            let (tx, rx) = std::sync::mpsc::channel::<()>();
            let watch = cancel.clone();
            scope.spawn(move || {
                while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(STEP) {
                    if self.poll().is_err() {
                        watch.cancel();
                        break;
                    }
                }
            });
            let value = action(&cancel);
            drop(tx);
            value
        });
        self.poll()?;
        result
    }
}

fn unavailable() -> Failure {
    error(
        Kind::Unavailable,
        "Instalação Flatpak de usuário indisponível.",
    )
}

fn invalid() -> Failure {
    error(
        Kind::Invalid,
        "Metadados Flatpak inválidos ou acima do limite.",
    )
}

fn open_regular(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(O_NONBLOCK | O_NOFOLLOW)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected regular file",
        ));
    }
    Ok(file)
}

fn read_bounded(reader: impl Read, max: usize, work: &Work) -> Result<Vec<u8>> {
    let mut reader = reader.take(max as u64 + 1);
    let mut bytes = Vec::new();
    let mut buffer = [0; 32 * 1024];
    loop {
        work.poll()?;
        let size = reader.read(&mut buffer).map_err(storage)?;
        if size == 0 {
            return Ok(bytes);
        }
        if bytes.len() + size > max {
            return Err(invalid());
        }
        bytes.extend_from_slice(&buffer[..size]);
    }
}

fn read_file(path: &Path, max: usize, work: &Work) -> Result<Option<Vec<u8>>> {
    match open_regular(path) {
        Ok(file) if file.metadata().map_err(storage)?.len() <= max as u64 => {
            read_bounded(file, max, work).map(Some)
        }
        Ok(_) => Err(invalid()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(storage(e)),
    }
}

fn repo_config(path: &Path, work: &Work) -> Result<glib::KeyFile> {
    let raw = read_file(&path.join("repo/config"), 512 * 1024, work)?.ok_or_else(unavailable)?;
    let text = std::str::from_utf8(&raw).map_err(|_| invalid())?;
    if text.contains('\0') {
        return Err(invalid());
    }
    let config = glib::KeyFile::new();
    config
        .load_from_data(text, glib::KeyFileFlags::NONE)
        .map_err(|_| invalid())?;
    Ok(config)
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && (value.as_bytes()[0].is_ascii_alphanumeric() || value.as_bytes()[0] == b'_')
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        && !value.contains("..")
}

fn fingerprint(
    path: &Path,
    config: &glib::KeyFile,
    name: &str,
    work: &Work,
) -> Result<Option<UserRemote>> {
    if !token(name) || name.ends_with(".flatpak") || name.ends_with(".flatpakref") {
        return Ok(None);
    }
    let group = format!("remote \"{name}\"");
    let Ok(keys) = config.keys(&group) else {
        return Ok(None);
    };
    let get = |key| config.string(&group, key).ok();
    let Some(url) = get("url").and_then(|s| reqwest::Url::parse(&s).ok()) else {
        return Ok(None);
    };
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || config.boolean(&group, "gpg-verify").ok() != Some(true)
        || config.boolean(&group, "xa.oci").unwrap_or(false)
        || keys.iter().any(|k| {
            let key: &str = k.as_str();
            matches!(
                key,
                "gpgkeypath"
                    | "contenturl"
                    | "tls-client-cert-path"
                    | "tls-client-key-path"
                    | "tls-ca-path"
            ) || key.starts_with("xa.authenticator")
                || key.starts_with("verification-")
                || key.starts_with("sign-verify")
                || (key == "tls-permissive" && config.boolean(&group, key).ok() != Some(false))
        })
    {
        return Ok(None);
    }

    let keyring = path.join("repo").join(format!("{name}.trustedkeys.gpg"));
    let Some(keyring) = read_file(&keyring, 1024 * 1024, work)?.filter(|key| !key.is_empty())
    else {
        return Ok(None);
    };
    let mut keys: Vec<_> = keys.iter().map(|key| key.as_str()).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut hash = Sha256::new();
    hash.update(b"installapps-flatpak-user-remote-v1\0");
    let mut field = |value: &[u8]| {
        hash.update((value.len() as u64).to_be_bytes());
        hash.update(value);
    };
    field(name.as_bytes());
    for key in keys {
        // Descriptive keys can be updated by Flatpak during an AppStream refresh.
        if matches!(
            key,
            "xa.title"
                | "xa.comment"
                | "xa.description"
                | "xa.homepage"
                | "xa.icon"
                | "xa.default-branch"
                | "xa.title-is-set"
                | "xa.comment-is-set"
                | "xa.description-is-set"
                | "xa.homepage-is-set"
                | "xa.icon-is-set"
                | "xa.default-branch-is-set"
        ) {
            continue;
        }
        let Some(value) = get(key) else {
            return Ok(None);
        };
        field(key.as_bytes());
        if key == "url" {
            field(url.as_str().as_bytes());
        } else if key == "xa.filter" && !value.is_empty() {
            let filter = Path::new(value.as_str());
            if !filter.is_absolute() {
                return Ok(None);
            }
            let Some(filter) = read_file(filter, 1024 * 1024, work)? else {
                return Ok(None);
            };
            field(&filter);
        } else {
            field(value.as_bytes());
        }
    }
    field(&keyring);
    Ok(Some(UserRemote {
        name: name.to_owned(),
        fingerprint: format!("{:x}", hash.finalize()),
    }))
}

fn cache_lock(path: &Path, work: &Work) -> Result<Flock<File>> {
    fs::create_dir_all(path).map_err(storage)?;
    if !fs::symlink_metadata(path).map_err(storage)?.is_dir() {
        return Err(error(Kind::Storage, "Diretório do cache Flatpak inválido."));
    }
    super::private(path)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(O_NOFOLLOW | O_NONBLOCK)
        .open(path.join("flatpak.lock"))
        .map_err(storage)?;
    if !file.metadata().map_err(storage)?.is_file() {
        return Err(invalid());
    }
    loop {
        work.poll()?;
        match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
            Ok(lock) => return Ok(lock),
            Err((retry, nix::errno::Errno::EAGAIN)) => {
                file = retry;
                thread::sleep(STEP);
            }
            Err((_, e)) => return Err(storage(io::Error::from_raw_os_error(e as i32))),
        }
    }
}

fn native_cli(path_dirs: &str) -> bool {
    path_dirs
        .split(':')
        .find_map(|dir| {
            let path = Path::new(dir).join("flatpak");
            nix::unistd::access(&path, nix::unistd::AccessFlags::X_OK).ok()?;
            let mut signature = [0; 4];
            Some(
                fs::canonicalize(path)
                    .ok()
                    .and_then(|path| open_regular(&path).ok())
                    .is_some_and(|mut f| {
                        f.read_exact(&mut signature).is_ok() && signature == *b"\x7fELF"
                    }),
            )
        })
        .unwrap_or(false)
}

fn empty(state: CatalogState) -> AppCatalog {
    AppCatalog {
        entries: vec![],
        remotes: vec![],
        updated_utc: None,
        state,
    }
}

fn locations() -> Result<(PathBuf, PathBuf)> {
    let base = directories::BaseDirs::new().ok_or_else(unavailable)?;
    Ok((
        base.data_dir().join("flatpak"),
        base.cache_dir().join("installapps"),
    ))
}

pub(super) fn apps(mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog> {
    let work = Work::new(cancel, if mode == CatalogMode::Local { 5 } else { 30 });
    work.poll()?;
    let Some(api) = api::Api::open().filter(|_| native_cli(super::process::PATH)) else {
        return Ok(empty(CatalogState::NoFlatpak));
    };
    let (installation, cache) = locations()?;
    catalog::read(
        &api,
        &installation,
        &cache,
        std::env::consts::ARCH,
        mode,
        &work,
    )
}

pub(super) fn check(selected: &FlatpakRef, cancel: &AtomicBool) -> Result<()> {
    let work = Work::new(cancel, 5);
    work.poll()?;
    if super::system::container()
        || selected.arch != std::env::consts::ARCH
        || !xml::valid_id(&selected.app_id)
        || !token(&selected.branch)
    {
        return Err(error(
            Kind::Incompatible,
            "Confira o ambiente e a referência Flatpak.",
        ));
    }
    let api = api::Api::open()
        .filter(|_| native_cli(super::process::PATH))
        .ok_or_else(unavailable)?;
    let (installation, cache) = locations()?;
    catalog::check(&api, &installation, &cache, selected, &work)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_identity_tracks_trust_and_ignores_display_labels() {
        let temporary = tempfile::tempdir().unwrap();
        let path = temporary.path();
        let repo = path.join("repo");
        fs::create_dir(&repo).unwrap();
        let file = repo.join("config");
        let keyring = repo.join("_origin.trustedkeys.gpg");
        let baseline = "[remote \"_origin\"]\nurl=https://example.invalid/repo/\ngpg-verify=true\n";
        fs::write(&keyring, b"test trusted public key").unwrap();
        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);

        let read = |configuration: &str| {
            fs::write(&file, configuration).unwrap();
            let config = repo_config(path, &work).unwrap();
            fingerprint(path, &config, "_origin", &work).unwrap()
        };
        let original = read(baseline).unwrap();
        assert_eq!(original.fingerprint.len(), 64);
        assert!(
            original
                .fingerprint
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
        assert_eq!(
            read(
                "[remote \"_origin\"]\nxa.title=Label\ngpg-verify=true\nurl=https://EXAMPLE.invalid/repo/\n"
            ),
            Some(original.clone())
        );
        assert_ne!(
            read(&baseline.replace("example", "different")),
            Some(original.clone())
        );

        for extra in [
            "xa.authenticator-name=org.example.Auth",
            "gpgkeypath=/private/key",
            "tls-permissive=true",
            "xa.oci=true",
            "contenturl=https://different.invalid/",
            "tls-client-key-path=/private/key",
            "xa.filter=relative",
        ] {
            assert!(read(&format!("{baseline}{extra}\n")).is_none(), "{extra}");
        }
        for url in [
            "http://example.invalid/",
            "https://user:pass@example.invalid/",
            "https://example.invalid/?credential=value",
            "https://example.invalid/#x",
        ] {
            assert!(
                read(&baseline.replace("https://example.invalid/repo/", url)).is_none(),
                "{url}"
            );
        }
        let filter = path.join("filter");
        fs::write(&filter, "allow app/org.example.*\n").unwrap();
        let with_filter = format!("{baseline}xa.filter={}\n", filter.display());
        let first = read(&with_filter).unwrap();
        fs::write(&filter, "deny app/org.example.*\n").unwrap();
        assert_ne!(read(&with_filter), Some(first));
        fs::remove_file(&filter).unwrap();
        assert_eq!(read(&with_filter), None);
        assert_eq!(read(baseline), Some(original.clone()));
        fs::write(&keyring, b"rotated key").unwrap();
        assert_ne!(read(baseline), Some(original));
        fs::write(&keyring, []).unwrap();
        assert_eq!(read(baseline), None);
    }

    #[test]
    fn repository_configuration_rejects_unreadable_and_invalid_data() {
        let root = tempfile::tempdir().unwrap();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let repo = root.path().join("repo");
        fs::create_dir(&repo).unwrap();
        let config = repo.join("config");
        let load = || repo_config(root.path(), &work);
        assert_eq!(load().unwrap_err().kind, Kind::Unavailable);
        fs::create_dir(&config).unwrap();
        assert_eq!(load().unwrap_err().kind, Kind::Storage);
        fs::remove_dir(&config).unwrap();

        for bytes in [
            b"[repo]\nx=\xff".as_slice(),
            b"[repo]\nx=\0",
            b"invalid-key-file",
        ] {
            fs::write(&config, bytes).unwrap();
            assert_eq!(load().unwrap_err().kind, Kind::Invalid);
        }
        fs::write(
            &config,
            "[remote \"origin\"]\nurl=https://origin.invalid/\ngpg-verify=true\n",
        )
        .unwrap();
        let baseline = load().unwrap();
        for name in ["-invalid", "temporary.flatpak", "unknown"] {
            assert!(
                fingerprint(root.path(), &baseline, name, &work)
                    .unwrap()
                    .is_none()
            );
        }
        fs::write(&config, "[remote \"origin\"]\ngpg-verify=true\n").unwrap();
        assert!(
            fingerprint(root.path(), &load().unwrap(), "origin", &work)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn cli_recognition_reads_the_first_executable_without_running_it() {
        use std::os::unix::fs::PermissionsExt as _;
        let temp = tempfile::tempdir().unwrap();
        let first = temp.path().join("first");
        let second = temp.path().join("second");
        for dir in [&first, &second] {
            fs::create_dir(dir).unwrap();
        }
        let wrapper = first.join("flatpak");
        let elf = second.join("flatpak");
        fs::write(&wrapper, b"#!/bin/sh\nexit 19").unwrap();
        fs::write(&elf, b"\x7fELF").unwrap();
        for file in [&wrapper, &elf] {
            fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let search = format!("{}:{}", first.display(), second.display());
        assert!(!native_cli(&search));
        assert!(native_cli(second.to_str().unwrap()));
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(native_cli(&search));
        fs::remove_file(elf).unwrap();
        assert!(!native_cli(&search));
    }

    #[test]
    fn rejects_links_in_private_cache_and_leaves_their_targets_untouched() {
        use std::os::unix::fs::{PermissionsExt as _, symlink};
        let temp = tempfile::tempdir().unwrap();
        let real = temp.path().join("external");
        let cache = temp.path().join("cache");
        fs::create_dir(&real).unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o755)).unwrap();
        symlink(&real, &cache).unwrap();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        assert_eq!(cache_lock(&cache, &work).err().unwrap().kind, Kind::Storage);
        assert_eq!(real.metadata().unwrap().permissions().mode() & 0o777, 0o755);
        assert!(!real.join("flatpak.lock").exists());
        fs::remove_file(&cache).unwrap();
        fs::create_dir(&cache).unwrap();
        let sentinel = real.join("file");
        fs::write(&sentinel, b"intacto").unwrap();
        symlink(&sentinel, cache.join("flatpak.lock")).unwrap();
        assert_eq!(cache_lock(&cache, &work).err().unwrap().kind, Kind::Storage);
        assert_eq!(fs::read(sentinel).unwrap(), b"intacto");
    }

    #[test]
    fn cancels_a_libflatpak_call_through_its_gio_cancellable() {
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let result = work.with_gio(|cancel| {
            let (sent, received) = std::sync::mpsc::channel();
            let _handler = cancel.connect_cancelled(move |_| {
                sent.send(()).unwrap();
            });
            stop.store(true, Ordering::Release);
            received
                .recv_timeout(std::time::Duration::from_secs(2))
                .unwrap();
            assert!(cancel.is_cancelled());
            Ok(())
        });
        assert_eq!(result.unwrap_err().kind, Kind::Cancelled);
    }

    #[test]
    fn native_prerequisites_are_checked_before_io() {
        let cancel = AtomicBool::new(true);
        assert_eq!(
            apps(CatalogMode::Local, &cancel).unwrap_err().kind,
            Kind::Cancelled
        );
        let mut selection = FlatpakRef {
            remote: UserRemote {
                name: String::new(),
                fingerprint: String::new(),
            },
            app_id: "org.example.Test".into(),
            arch: "invalid".into(),
            branch: "-y".into(),
        };
        assert_eq!(
            check(&selection, &cancel).unwrap_err().kind,
            Kind::Cancelled
        );
        cancel.store(false, Ordering::Release);
        assert_eq!(
            check(&selection, &cancel).unwrap_err().kind,
            Kind::Incompatible
        );
        selection.arch = std::env::consts::ARCH.into();
        assert_eq!(
            check(&selection, &cancel).unwrap_err().kind,
            Kind::Incompatible
        );
    }
}
