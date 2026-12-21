use super::*;
use nix::{
    fcntl::{OFlag, openat},
    sys::stat::Mode,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

const VERSION: u32 = 1;
const CACHE: &str = "flatpak-v1.json";

pub(super) trait Flatpak {
    fn sources(&self, installation: &Path, arch: &str, work: &Work) -> Result<Vec<Source>>;
    fn refresh(&self, installation: &Path, source: &Source, arch: &str, work: &Work) -> Result<()>;
}

impl Flatpak for api::Api {
    fn sources(&self, installation: &Path, arch: &str, work: &Work) -> Result<Vec<Source>> {
        self.sources(installation, arch, work)
    }

    fn refresh(&self, installation: &Path, source: &Source, arch: &str, work: &Work) -> Result<()> {
        self.refresh(installation, source, arch, work)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Revision {
    commit: String,
    device: u64,
    inode: u64,
    modified: i64,
    nanos: i64,
}

struct Active {
    commit: String,
    checkout: File,
    updated: Option<i64>,
}

struct Candidate {
    file: File,
    generation: Revision,
    compressed: bool,
}

impl Active {
    fn open(&self, compressed: bool) -> Result<Option<Candidate>> {
        let (name, limit) = if compressed {
            ("appstream.xml.gz", input::COMPRESSED_LIMIT)
        } else {
            ("appstream.xml", input::XML_LIMIT)
        };
        let file = match openat(
            &self.checkout,
            name,
            OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK,
            Mode::empty(),
        ) {
            Ok(fd) => File::from(fd),
            Err(nix::errno::Errno::ENOENT) => return Ok(None),
            Err(nix::errno::Errno::ELOOP) => return Err(invalid()),
            Err(e) => return Err(storage(io::Error::from_raw_os_error(e as i32))),
        };
        let metadata = file.metadata().map_err(storage)?;
        if !metadata.is_file() {
            return Err(invalid());
        }
        if metadata.len() > limit as u64 {
            tracing::debug!(
                compressed,
                bytes = metadata.len(),
                limit,
                reason = "file_size",
                "AppStream rejected"
            );
            return Err(invalid());
        }
        Ok(Some(Candidate {
            file,
            generation: Revision {
                commit: self.commit.clone(),
                device: metadata.dev(),
                inode: metadata.ino(),
                modified: metadata.mtime(),
                nanos: metadata.mtime_nsec(),
            },
            compressed,
        }))
    }

    fn inspect<T>(&self, mut read: impl FnMut(Candidate) -> Result<T>) -> Result<Option<T>> {
        let mut failure = None;
        for compressed in [false, true] {
            match self
                .open(compressed)
                .and_then(|candidate| candidate.map(&mut read).transpose())
            {
                Ok(Some(value)) => return Ok(Some(value)),
                Ok(None) => (),
                Err(error) if matches!(error.kind, Kind::Cancelled | Kind::Timeout) => {
                    return Err(error);
                }
                Err(error) => {
                    tracing::debug!(compressed, kind = ?error.kind, "AppStream candidate rejected");
                    failure.get_or_insert(error);
                }
            }
        }
        failure.map_or(Ok(None), Err)
    }
}

fn active(source: &Source) -> Result<Option<Active>> {
    // The Flatpak API returns the local active symlink. Do not follow any XML
    // symlink supplied inside the AppStream checkout.
    let link = if source.dir.ends_with("active") {
        source.dir.clone()
    } else {
        source.dir.join("active")
    };
    let dir = match fs::read_link(&link) {
        Ok(dir) => dir,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => return Err(invalid()),
        Err(e) => return Err(storage(e)),
    };
    let commit = dir
        .to_str()
        .filter(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .ok_or_else(invalid)?;
    let checkout = match OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_DIRECTORY | O_NOFOLLOW | O_NONBLOCK)
        .open(link.with_file_name(commit))
    {
        Ok(checkout) => checkout,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error)
            if matches!(
                error.raw_os_error(),
                Some(nix::libc::ENOTDIR | nix::libc::ELOOP)
            ) =>
        {
            return Err(invalid());
        }
        Err(error) => return Err(storage(error)),
    };
    let updated = fs::symlink_metadata(&link)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(seconds);
    Ok(Some(Active {
        commit: commit.to_owned(),
        checkout,
        updated,
    }))
}

fn seconds(time: SystemTime) -> Option<i64> {
    time.duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs()
        .try_into()
        .ok()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Index {
    name: String,
    fingerprint: String,
    generation: Revision,
    updated: Option<i64>,
    // A tombstone remembers a locally deployed revision whose origin is no
    // longer configured. It cannot supply catalog entries.
    entries: Option<Vec<xml::Entry>>,
}
impl Index {
    fn matches(&self, source: &Source) -> bool {
        self.name == source.remote.name && self.fingerprint == source.remote.fingerprint
    }

    fn stale_origin(&self, source: &Source, active: &Active) -> bool {
        !self.matches(source) && self.generation.commit == active.commit
    }
}

#[derive(Serialize, Deserialize)]
struct Cache {
    version: u32,
    arch: String,
    sources: Vec<Index>,
}
impl Cache {
    fn load(dir: &Path, arch: &str, work: &Work) -> Result<Self> {
        let from_disk = match read_file(&dir.join(CACHE), CACHE_LIMIT, work) {
            Ok(Some(bytes)) => serde_json::from_slice::<Self>(&bytes).ok(),
            Err(err) if matches!(err.kind, Kind::Cancelled | Kind::Timeout) => return Err(err),
            _ => None,
        };
        let mut names = HashSet::new();
        Ok(from_disk
            .filter(|value| {
                value.version == VERSION
                    && value.arch == arch
                    && value.sources.len() <= 256
                    && value.sources.iter().all(|item| {
                        token(&item.name)
                            && names.insert(item.name.clone())
                            && item.fingerprint.len() == 64
                            && item.generation.commit.len() == 64
                            && item
                                .entries
                                .as_ref()
                                .is_none_or(|entries| valid_entries(entries, arch))
                    })
            })
            .unwrap_or_else(|| Self {
                version: VERSION,
                arch: arch.into(),
                sources: Vec::new(),
            }))
    }

    fn save(&self, dir: &Path, work: &Work) -> Result<()> {
        let mut output = tempfile::NamedTempFile::new_in(dir).map_err(storage)?;
        {
            let mut limited = LimitWriter {
                writer: io::BufWriter::new(output.as_file_mut()),
                remaining: CACHE_LIMIT,
                work,
            };
            let serialized = serde_json::to_writer(&mut limited, self);
            work.poll()?;
            serialized.map_err(storage)?;
            limited.flush().map_err(storage)?;
        }
        output.as_file().sync_all().map_err(storage)?;
        work.poll()?;
        output
            .persist(dir.join(CACHE))
            .map_err(|e| storage(e.error))?;
        Ok(())
    }
}

struct LimitWriter<'a, 'w, W> {
    writer: W,
    remaining: usize,
    work: &'a Work<'w>,
}
impl<W: Write> Write for LimitWriter<'_, '_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.work
            .poll()
            .map_err(|_| io::Error::other("AppStream cache write interrupted"))?;
        if bytes.len() > self.remaining {
            tracing::debug!(
                limit = CACHE_LIMIT,
                reason = "index_size",
                "AppStream cache rejected"
            );
            return Err(io::Error::other("catalog size limit"));
        }
        let size = self.writer.write(bytes)?;
        self.remaining -= size;
        Ok(size)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

fn valid_entries(entries: &[xml::Entry], arch: &str) -> bool {
    let mut keys = HashSet::new();
    entries.len() <= MAX_ENTRIES
        && entries.iter().all(|entry| {
            xml::valid_id(&entry.id)
                && !entry.name.is_empty()
                && entry.name.len() <= 800
                && entry.summary.len() <= 2400
                && entry.maintainer.len() <= 800
                && entry.version.len() <= 480
                && entry.aliases.len() <= 32
                && entry.aliases.iter().all(|s| xml::valid_id(s))
                && entry.extends.len() <= 32
                && entry.extends.iter().all(|s| xml::valid_id(s))
                && entry
                    .reference
                    .as_deref()
                    .is_none_or(|s| xml::reference(s, arch).is_some_and(|(id, _)| id == entry.id))
                && keys.insert(entry.reference.as_ref().unwrap_or(&entry.id))
        })
}

fn inspect(
    source: &Source,
    current: Option<&Active>,
    old: Option<&Index>,
    arch: &str,
    refreshed: bool,
    work: &Work,
) -> Result<Option<Index>> {
    let Some(current) = current else {
        return Ok(None);
    };
    if !refreshed && old.is_some_and(|old| old.stale_origin(source, current)) {
        return Ok(None);
    }
    current.inspect(|candidate| {
        let same = old
            .filter(|old| old.matches(source) && old.generation == candidate.generation)
            .and_then(|old| old.entries.as_ref());
        let entries = match same {
            Some(entries) => entries.clone(),
            None => {
                let entries = input::parse(candidate.file, candidate.compressed, arch, work)?;
                if !unchanged(source, &candidate.generation, candidate.compressed)? {
                    return Err(origin_changed());
                }
                entries
            }
        };
        let updated = if refreshed {
            seconds(SystemTime::now())
        } else {
            same.and_then(|_| old.and_then(|old| old.updated))
                .or(current.updated)
        };
        tracing::debug!(
            cache_hit = same.is_some(),
            entries = entries.len(),
            "AppStream index accepted"
        );
        Ok(Index {
            name: source.remote.name.clone(),
            fingerprint: source.remote.fingerprint.clone(),
            generation: candidate.generation,
            updated,
            entries: Some(entries),
        })
    })
}

fn key(remote: &UserRemote, entry: &xml::Entry) -> String {
    let identity = entry.reference.as_deref().unwrap_or(&entry.id);
    format!("flatpak:{}:{}:{identity}", remote.name, remote.fingerprint)
}

fn entries(source: &Source, index: &Index, arch: &str) -> Vec<AppEntry> {
    let Some(items) = &index.entries else {
        return Vec::new();
    };
    let remote = &source.remote;
    let mut by_id = HashMap::<&str, Vec<String>>::new();
    for item in items {
        by_id.entry(&item.id).or_default().push(key(remote, item));
    }
    items
        .iter()
        .map(|item| {
            let item_key = key(remote, item);
            let mut related = item
                .extends
                .iter()
                .filter_map(|id| by_id.get(id.as_str()))
                .flatten()
                .filter(|key| **key != item_key)
                .take(32)
                .cloned()
                .collect::<Vec<_>>();
            related.sort_unstable();
            related.dedup();
            let mut aliases = item.aliases.clone();
            aliases.sort_unstable();
            aliases.dedup();
            let package = item
                .reference
                .as_deref()
                .and_then(|r| xml::reference(r, arch))
                .map(|(id, branch)| FlatpakRef {
                    remote: remote.clone(),
                    app_id: id.into(),
                    arch: arch.into(),
                    branch: branch.into(),
                });
            AppEntry {
                key: item_key,
                name: item.name.clone(),
                aliases,
                summary: item.summary.clone(),
                maintainer: (!item.maintainer.is_empty()).then(|| item.maintainer.clone()),
                version: (!item.version.is_empty()).then(|| item.version.clone()),
                source: remote.name.clone(),
                related,
                package,
            }
        })
        .collect()
}

pub(super) fn read(
    api: &impl Flatpak,
    installation: &Path,
    dir: &Path,
    arch: &str,
    mode: CatalogMode,
    work: &Work,
) -> Result<AppCatalog> {
    // A process-wide and cross-process lock covers collection through publication.
    let _lock = cache_lock(dir, work)?;
    let started = Instant::now();
    let mut cache = Cache::load(dir, arch, work)?;
    let cached_sources = cache
        .sources
        .iter()
        .filter(|source| source.entries.is_some())
        .count();
    let sources = api.sources(installation, arch, work)?;
    let mut state = if sources.is_empty() {
        CatalogState::NoUserRemote
    } else {
        CatalogState::NoMetadata
    };
    let mut refreshed = HashSet::new();
    let mut offline = HashSet::new();
    if mode == CatalogMode::Refresh {
        for source in &sources {
            work.poll()?;
            // Reopen the user installation before any network-enabled operation.
            if api.sources(installation, arch, work)? != sources {
                return Err(error(
                    Kind::Conflict,
                    "Os remotos Flatpak mudaram durante a consulta.",
                ));
            }
            if let Err(failure) = api.refresh(installation, source, arch, work) {
                if failure.kind != Kind::Unavailable {
                    return Err(failure);
                }
                state = CatalogState::Offline;
                offline.insert(&source.remote.name);
            } else {
                refreshed.insert(&source.remote.name);
            }
        }
    }

    let mut previous = cache
        .sources
        .drain(..)
        .map(|index| (index.name.clone(), index))
        .collect::<HashMap<_, _>>();
    let mut result = empty(state);
    let mut oldest: Option<Option<i64>> = None;
    let now = seconds(SystemTime::now());
    let mut stale = false;
    let mut changed = false;
    let mut rejected = None;
    for source in &sources {
        work.poll()?;
        result.remotes.push(source.remote.clone());
        let old = previous.remove(&source.remote.name);
        let inspected = if offline.contains(&source.remote.name)
            && old
                .as_ref()
                .is_some_and(|old| old.matches(source) && old.entries.is_some())
        {
            Ok(None)
        } else {
            active(source).and_then(|current| {
                inspect(
                    source,
                    current.as_ref(),
                    old.as_ref(),
                    arch,
                    refreshed.contains(&source.remote.name),
                    work,
                )
            })
        };
        let remaining = MAX_ENTRIES - result.entries.len();
        let fits = |index: &Index| {
            index
                .entries
                .as_ref()
                .is_none_or(|entries| entries.len() <= remaining)
        };
        let inspected = inspected.and_then(|index| {
            if index.as_ref().is_none_or(fits) {
                Ok(index)
            } else {
                tracing::debug!(reason = "catalog_entry_limit", "AppStream source rejected");
                Err(invalid())
            }
        });
        let current = match inspected {
            Err(err) if matches!(err.kind, Kind::Cancelled | Kind::Timeout) => return Err(err),
            Ok(Some(index)) => {
                changed |= old.as_ref() != Some(&index);
                Some(index)
            }
            missing_or_rejected => {
                if let Err(failure) = missing_or_rejected {
                    tracing::debug!(kind = ?failure.kind, "AppStream source rejected");
                    rejected.get_or_insert(failure);
                }
                old.map(|mut old| {
                    if !old.matches(source) {
                        changed |= old.entries.take().is_some();
                    } else if old.entries.is_some() && fits(&old) {
                        tracing::debug!("Using compatible cached AppStream index");
                    }
                    old
                })
            }
        };
        if let Some(index) = current {
            if index.matches(source) && index.entries.is_some() && fits(&index) {
                stale |= now.zip(index.updated).is_none_or(|(now, updated)| {
                    !(0..=86_400).contains(&now.saturating_sub(updated))
                });
                oldest = Some(match oldest {
                    None => index.updated,
                    Some(date) => date.zip(index.updated).map(|(a, b)| a.min(b)),
                });
                result.entries.extend(entries(source, &index, arch));
            }
            cache.sources.push(index);
        }
    }
    let mut removed = previous.into_values().collect::<Vec<_>>();
    removed.sort_by(|a, b| a.name.cmp(&b.name));
    for mut index in removed.into_iter().take(256 - cache.sources.len()) {
        changed |= index.entries.take().is_some();
        cache.sources.push(index);
    }
    if api.sources(installation, arch, work)? != sources {
        return Err(error(
            Kind::Conflict,
            "Os remotos Flatpak mudaram durante a consulta.",
        ));
    }
    if changed {
        cache.save(dir, work)?;
    }
    if oldest.is_none()
        && let Some(failure) = rejected
    {
        tracing::debug!(kind = ?failure.kind, sources = sources.len(), cached_sources, elapsed_ms = %started.elapsed().as_millis(), "No usable AppStream index");
        return Err(failure);
    }
    result.updated_utc = oldest.flatten();
    if stale {
        tracing::warn!(
            "O catálogo inclui metadados Flatpak com idade desconhecida, futura ou acima de 24 horas."
        );
    }
    if result.state == CatalogState::NoMetadata && oldest.is_some() {
        result.state = CatalogState::Ready;
    }
    result
        .entries
        .sort_by(|a, b| a.name.cmp(&b.name).then(a.key.cmp(&b.key)));
    work.poll()?;
    tracing::debug!(state = ?result.state, sources = sources.len(), cached_sources, entries = result.entries.len(), cache_changed = changed, elapsed_ms = %started.elapsed().as_millis(), "AppStream catalog collection complete");
    Ok(result)
}

pub(super) fn check(
    api: &impl Flatpak,
    installation: &Path,
    dir: &Path,
    selected: &FlatpakRef,
    work: &Work,
) -> Result<()> {
    let sources = api.sources(installation, &selected.arch, work)?;
    let source = sources
        .iter()
        .find(|source| source.remote == selected.remote)
        .ok_or_else(|| {
            error(
                Kind::Conflict,
                "O remoto Flatpak de usuário mudou ou foi removido.",
            )
        })?;
    let current = active(source)?.ok_or_else(missing)?;
    let cache = Cache::load(dir, &selected.arch, work)?;
    if cache
        .sources
        .iter()
        .any(|old| old.name == source.remote.name && old.stale_origin(source, &current))
    {
        return Err(error(
            Kind::Conflict,
            "Atualize os metadados do remoto Flatpak alterado.",
        ));
    }
    let expected = format!(
        "app/{}/{}/{}",
        selected.app_id, selected.arch, selected.branch
    );
    let (generation, compressed) = current
        .inspect(|candidate| {
            let entries = input::parse(candidate.file, candidate.compressed, &selected.arch, work)?;
            Ok((
                entries
                    .iter()
                    .any(|entry| entry.reference.as_deref() == Some(expected.as_str())),
                candidate.generation,
                candidate.compressed,
            ))
        })?
        .filter(|(found, _, _)| *found)
        .map(|(_, generation, compressed)| (generation, compressed))
        .ok_or_else(missing)?;
    let current_sources = api.sources(installation, &selected.arch, work)?;
    if !current_sources.contains(source) || !unchanged(source, &generation, compressed)? {
        return Err(origin_changed());
    }
    work.poll()
}

fn unchanged(source: &Source, generation: &Revision, compressed: bool) -> Result<bool> {
    Ok(match active(source)? {
        Some(after) => after
            .open(compressed)?
            .is_some_and(|candidate| candidate.generation == *generation),
        None => false,
    })
}

fn origin_changed() -> Failure {
    error(Kind::Conflict, "A origem Flatpak mudou durante a leitura.")
}

fn missing() -> Failure {
    error(
        Kind::Missing,
        "Referência ausente nos metadados Flatpak locais.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    const ARCH: &str = "x86_64";
    const MIB: usize = 1024 * 1024;
    const XML: &str = r#"<?xml version="1.0"?>
    <components version="1.0">
      <component type="desktop-application">
        <id>org.example.Editor.desktop</id>
        <name xml:lang="pt">Editor PT</name>
        <name>Editor &amp; &lt;b&gt;Co&lt;/b&gt;</name>
        <summary> Edição &#x20; de texto </summary>
        <developer><name>Example</name></developer>
        <releases><release version="2.0"/></releases>
        <provides><id>org.example.Writer</id></provides>
        <bundle type="flatpak">app/org.example.Editor/x86_64/stable</bundle>
        <bundle type="flatpak">app/org.example.Editor/aarch64/stable</bundle>
      </component>
      <component type="desktop-application">
        <id>org.thirdparty.Extension</id><name>Client</name>
        <extends>org.example.Editor</extends>
        <extends>org.missing.Unknown</extends>
      </component>
    </components>"#;

    fn deploy(dir: &Path, commit: char, xml: &str, compressed: bool) {
        let commit = commit.to_string().repeat(64);
        let checkout = dir.join(&commit);
        fs::create_dir_all(&checkout).unwrap();
        if compressed {
            let output = gio::MemoryOutputStream::new_resizable();
            let gzip = gio::ZlibCompressor::new(gio::ZlibCompressorFormat::Gzip, 6);
            let stream = gio::ConverterOutputStream::new(&output, &gzip);
            stream.write_all(xml.as_bytes(), Cancellable::NONE).unwrap();
            stream.close(Cancellable::NONE).unwrap();
            fs::write(checkout.join("appstream.xml.gz"), output.steal_as_bytes()).unwrap();
        } else {
            fs::write(checkout.join("appstream.xml"), xml).unwrap();
        }
        let link = dir.join("active");
        if link.is_symlink() {
            fs::remove_file(&link).unwrap();
        }
        symlink(commit, link).unwrap();
    }

    type Update = fn(&Fixture, &Source, &Work) -> Result<()>;

    struct Fixture {
        _root: tempfile::TempDir,
        install: PathBuf,
        cache: PathBuf,
        sources: std::cell::RefCell<Vec<Source>>,
        refreshes: std::cell::Cell<usize>,
        update: std::cell::Cell<Option<Update>>,
    }
    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            let install = root.path().join("xdg-data/flatpak");
            let cache = root.path().join("xdg-cache/installapps");
            let source = Source {
                remote: UserRemote {
                    name: "origin".into(),
                    fingerprint: "a".repeat(64),
                },
                dir: install.join("appstream/origin/x86_64"),
            };
            Self {
                _root: root,
                install,
                cache,
                sources: std::cell::RefCell::new(vec![source]),
                refreshes: std::cell::Cell::new(0),
                update: std::cell::Cell::new(None),
            }
        }
        fn dir(&self) -> PathBuf {
            self.sources.borrow()[0].dir.clone()
        }
        fn read(&self, mode: CatalogMode, work: &Work) -> Result<AppCatalog> {
            read(self, &self.install, &self.cache, ARCH, mode, work)
        }
        fn check(&self, selected: &FlatpakRef, work: &Work) -> Result<()> {
            check(self, &self.install, &self.cache, selected, work)
        }
    }
    impl Flatpak for Fixture {
        fn sources(&self, _: &Path, _: &str, _: &Work) -> Result<Vec<Source>> {
            Ok(self.sources.borrow().clone())
        }
        fn refresh(&self, _: &Path, source: &Source, _: &str, work: &Work) -> Result<()> {
            self.refreshes.set(self.refreshes.get() + 1);
            self.update
                .get()
                .map_or(Ok(()), |update| update(self, source, work))
        }
    }

    fn large_xml(mib: usize, name: &str) -> String {
        let mut xml = String::with_capacity(mib * 1024 * 1024 + 4096);
        xml.push_str("<components>");
        // Use short markup events with localized content like the upstream feed.
        let block = format!(
            "<description xml:lang='pt'><p>{}</p></description>",
            "~".repeat(4096)
        );
        while xml.len() < mib * 1024 * 1024 {
            xml.push_str(&block);
        }
        xml.push_str(&format!(
            "<component type='desktop'><id>com.visualstudio.code</id><name>{name}</name>\
            <bundle type='flatpak'>app/com.visualstudio.code/x86_64/stable</bundle></component>\
            <component type='desktop'><id>com.vscodium.codium</id><name>Code OSS</name>\
            <bundle type='flatpak'>app/com.vscodium.codium/x86_64/stable</bundle></component></components>"
        ));
        xml
    }

    #[test]
    fn larger_plain_appstream_is_cached_and_usable_for_exact_preparation() {
        for mib in [31, 52, 64] {
            let fixture = Fixture::new();
            let xml = large_xml(mib, "Visual Studio Code");
            deploy(&fixture.dir(), 'a', &xml, false);
            let stop = AtomicBool::new(false);
            let work = Work::new(&stop, 5);
            let catalog = fixture.read(CatalogMode::Local, &work).unwrap();
            assert_eq!(catalog.state, CatalogState::Ready, "{mib} MiB");
            let [oss, code] = catalog.entries.as_slice() else {
                panic!("expected Code OSS and Visual Studio Code")
            };
            assert_eq!(oss.name, "Code OSS");
            assert_eq!(code.name, "Visual Studio Code");
            let package = code.package.as_ref().unwrap();
            assert_eq!(package.app_id, "com.visualstudio.code");
            fixture.check(package, &work).unwrap();
            assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), catalog);
            assert!(fixture.cache.join(CACHE).is_file());
        }
    }

    #[test]
    fn larger_gzip_appstream_is_published_on_refresh() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 10);
        deploy(&fixture.dir(), 'a', XML, false);
        assert_eq!(
            fixture
                .read(CatalogMode::Local, &work)
                .unwrap()
                .entries
                .len(),
            2
        );
        fixture.update.set(Some(|_, source, _| {
            let xml = large_xml(52, "Visual Studio Code");
            // Include distinct content so the compressed stream spans many
            // buffers, as it does with a real Flatpak checkout.
            let mut state = 0xf9d8_d812u32;
            let mut compressed_fixture = String::with_capacity(xml.len());
            for (i, character) in xml.bytes().enumerate() {
                let byte = if character == b'~' && (180 < i % 4140 && i % 4140 < 1880) {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-"
                        [(state & 63) as usize]
                } else {
                    character
                };
                compressed_fixture.push(char::from(byte));
            }
            deploy(&source.dir, 'b', &compressed_fixture, true);
            let gzip = fs::metadata(source.dir.join("active/appstream.xml.gz")).unwrap();
            assert!((10 * MIB..22 * MIB).contains(&(gzip.len() as usize)));
            Ok(())
        }));
        let catalog = fixture.read(CatalogMode::Refresh, &work).unwrap();
        assert_eq!(catalog.state, CatalogState::Ready);
        assert!(
            catalog
                .entries
                .iter()
                .any(|entry| entry.name == "Visual Studio Code")
        );
        fixture.update.set(Some(|_, _, _| Err(unavailable())));
        let offline = fixture.read(CatalogMode::Refresh, &work).unwrap();
        assert_eq!(offline.state, CatalogState::Offline);
        assert_eq!(offline.entries, catalog.entries);
        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), catalog);
    }

    #[test]
    fn usable_gzip_survives_rejected_plain_appstream_in_same_checkout() {
        let fixture = Fixture::new();
        deploy(
            &fixture.dir(),
            'a',
            &large_xml(52, "Visual Studio Code"),
            true,
        );
        let plain = fixture.dir().join("active/appstream.xml");
        File::create(plain)
            .unwrap()
            .set_len(129 * 1024 * 1024)
            .unwrap();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let catalog = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(catalog.state, CatalogState::Ready);
        assert_eq!(catalog.entries.len(), 2);
    }

    #[test]
    fn rejected_appstream_surfaces_failure_and_preserves_compatible_cache() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 10);
        for compressed in [false, true] {
            deploy(
                &fixture.dir(),
                if compressed { 'b' } else { 'a' },
                if compressed {
                    "<components/>"
                } else {
                    "<components>"
                },
                compressed,
            );
            if compressed {
                let path = fixture.dir().join("active/appstream.xml.gz");
                let mut bytes = fs::read(&path).unwrap();
                let crc = bytes.len() - 8;
                bytes[crc] ^= 1;
                fs::write(path, bytes).unwrap();
            }
            assert_eq!(
                fixture.read(CatalogMode::Local, &work).unwrap_err().kind,
                Kind::Invalid
            );
        }
        deploy(&fixture.dir(), 'c', XML, false);
        let baseline = fixture.read(CatalogMode::Local, &work).unwrap();
        let cache = fs::read(fixture.cache.join(CACHE)).unwrap();
        for (name, limit) in [
            ("appstream.xml", 128 * 1024 * 1024),
            ("appstream.xml.gz", 64 * 1024 * 1024),
        ] {
            deploy(&fixture.dir(), 'd', "<components/>", false);
            let active = fixture.dir().join("active");
            fs::remove_file(active.join("appstream.xml")).unwrap();
            File::create(active.join(name))
                .unwrap()
                .set_len(limit + 1)
                .unwrap();
            assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), baseline);
            assert_eq!(fs::read(fixture.cache.join(CACHE)).unwrap(), cache);
            assert_eq!(
                fixture
                    .check(baseline.entries[1].package.as_ref().unwrap(), &work)
                    .unwrap_err()
                    .kind,
                Kind::Invalid
            );
        }
    }

    #[test]
    fn decoded_limit_rejects_gzip_without_overwriting_cache() {
        let fixture = Fixture::new();
        deploy(&fixture.dir(), 'a', XML, false);
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 10);
        let baseline = fixture.read(CatalogMode::Local, &work).unwrap();
        let stored = fs::read(fixture.cache.join(CACHE)).unwrap();

        let dir = fixture.dir();
        let commit = "b".repeat(64);
        let checkout = dir.join(&commit);
        fs::create_dir(&checkout).unwrap();
        let file = gio::File::for_path(checkout.join("appstream.xml.gz"));
        let output = file
            .create(gio::FileCreateFlags::PRIVATE, Cancellable::NONE)
            .unwrap();
        let gzip = gio::ZlibCompressor::new(gio::ZlibCompressorFormat::Gzip, 1);
        let stream = gio::ConverterOutputStream::new(&output, &gzip);
        let write = |part: &[u8]| {
            let (_, pending) = stream.write_all(part, Cancellable::NONE).unwrap();
            assert!(pending.is_none());
        };
        write(b"<components>");
        let block = format!("<description>{}</description>", "x".repeat(8192));
        for _ in 0..input::XML_LIMIT / block.len() + 1 {
            write(block.as_bytes());
        }
        write(b"</components>");
        stream.close(Cancellable::NONE).unwrap();
        fs::remove_file(dir.join("active")).unwrap();
        symlink(&commit, dir.join("active")).unwrap();

        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), baseline);
        assert_eq!(fs::read(fixture.cache.join(CACHE)).unwrap(), stored);
        let package = baseline.entries[1].package.as_ref().unwrap();
        assert_eq!(
            fixture.check(package, &work).unwrap_err().kind,
            Kind::Invalid
        );
    }

    #[test]
    fn catalog_rejects_an_origin_when_the_combined_entries_exceed_the_limit() {
        use std::fmt::Write as _;

        let fixture = Fixture::new();
        let second = Source {
            remote: UserRemote {
                name: "second".into(),
                fingerprint: "b".repeat(64),
            },
            dir: fixture.install.join("appstream/second/x86_64"),
        };
        deploy(&second.dir, 'b', XML, false);
        fixture.sources.borrow_mut().push(second);
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 10);
        let baseline = fixture.read(CatalogMode::Local, &work).unwrap();
        assert!(!baseline.entries.is_empty());
        assert!(
            baseline
                .entries
                .iter()
                .all(|entry| entry.source == "second")
        );

        let mut xml = String::from("<components>");
        for number in 0..MAX_ENTRIES {
            write!(
                xml,
                "<component type='desktop'><id>org.example.App{number}</id><name>App {number}</name></component>"
            )
            .unwrap();
        }
        xml.push_str("</components>");
        deploy(&fixture.dir(), 'a', &xml, false);

        let capped = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(capped.state, CatalogState::Ready);
        assert_eq!(capped.entries.len(), MAX_ENTRIES);
        assert!(capped.entries.iter().all(|entry| entry.source == "origin"));
        assert_eq!(capped.remotes.len(), 2);
        fixture.sources.borrow_mut().remove(0);
        let restored = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(restored.entries, baseline.entries);
    }

    #[test]
    fn one_origin_rejection_preserves_the_other_origin_through_refresh() {
        let fixture = Fixture::new();
        let second = Source {
            remote: UserRemote {
                name: "second".into(),
                fingerprint: "b".repeat(64),
            },
            dir: fixture.install.join("appstream/second/x86_64"),
        };
        deploy(&fixture.dir(), 'a', "<components>", false);
        deploy(&second.dir, 'a', XML, false);
        fixture.sources.borrow_mut().push(second);
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let local = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(local.state, CatalogState::Ready);
        assert_eq!(local.remotes.len(), 2);
        assert!(local.entries.iter().all(|entry| entry.source == "second"));

        fixture.update.set(Some(|_, source, _| {
            if source.remote.name == "origin" {
                return Err(unavailable());
            }
            deploy(
                &source.dir,
                'b',
                &XML.replace("Client", "Updated Client"),
                false,
            );
            Ok(())
        }));
        let offline = fixture.read(CatalogMode::Refresh, &work).unwrap();
        assert_eq!(offline.state, CatalogState::Offline);
        assert_eq!(fixture.refreshes.get(), 2);
        assert!(
            offline
                .entries
                .iter()
                .any(|entry| entry.name == "Updated Client")
        );
        let reopened = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(reopened.state, CatalogState::Ready);
        assert_eq!(reopened.entries, offline.entries);
    }

    #[test]
    fn local_catalog_and_exact_preparation_ignore_system_remotes_and_reuse_cache() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let system = fixture
            ._root
            .path()
            .join("system-data/flatpak/appstream/origin/x86_64");
        deploy(
            &system,
            'a',
            &XML.replace("Editor &amp;", "System &amp;"),
            false,
        );
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap().state,
            CatalogState::NoMetadata
        );
        deploy(&fixture.dir(), 'b', XML, true);

        let catalog = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(catalog.state, CatalogState::Ready);
        assert_eq!(catalog.entries.len(), 2);
        let [client, editor] = catalog.entries.as_slice() else {
            panic!("expected two identities")
        };
        assert_eq!(client.related, std::slice::from_ref(&editor.key));
        assert!(client.package.is_none());
        assert_eq!(editor.name, "Editor & ‹b›Co‹/b›");
        assert_eq!(editor.summary, "Edição de texto");
        assert_eq!(editor.maintainer.as_deref(), Some("Example"));
        assert_eq!(editor.version.as_deref(), Some("2.0"));
        assert_eq!(editor.aliases, ["org.example.Writer"]);
        let selected = editor.package.as_ref().unwrap();
        fixture.check(selected, &work).unwrap();
        let mut wrong = selected.clone();
        wrong.branch = "beta".into();
        assert_eq!(
            fixture.check(&wrong, &work).unwrap_err().kind,
            Kind::Missing
        );
        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), catalog);
        let file = fixture.cache.join(CACHE);
        assert_eq!(fs::metadata(&fixture.cache).unwrap().mode() & 0o777, 0o700);
        assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o600);
        fs::remove_file(fixture.dir().join("active")).unwrap();
        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), catalog);
        assert_eq!(
            fixture.check(selected, &work).unwrap_err().kind,
            Kind::Missing
        );
        assert_eq!(fixture.refreshes.get(), 0);
    }

    #[test]
    fn failed_refresh_keeps_previous_index_and_invalidates_changed_source() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        let old = fixture.read(CatalogMode::Local, &work).unwrap();
        let package = old.entries[1].package.as_ref().unwrap();
        fixture.update.set(Some(|_, source, _| {
            deploy(&source.dir, 'b', "<components/>", false);
            Err(unavailable())
        }));
        let offline = fixture.read(CatalogMode::Refresh, &work).unwrap();
        assert_eq!(offline.state, CatalogState::Offline);
        assert_eq!(offline.entries, old.entries);
        assert_eq!(offline.updated_utc, old.updated_utc);
        assert_eq!(fixture.refreshes.get(), 1);

        deploy(&fixture.dir(), 'a', XML, false);
        fixture.sources.borrow_mut()[0].remote.fingerprint = "b".repeat(64);
        assert_eq!(
            fixture.check(package, &work).unwrap_err().kind,
            Kind::Conflict
        );
        let changed = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(changed.state, CatalogState::NoMetadata);
        assert!(changed.entries.is_empty());
        let mut changed_ref = package.clone();
        changed_ref.remote = changed.remotes[0].clone();
        assert_eq!(
            fixture.check(&changed_ref, &work).unwrap_err().kind,
            Kind::Conflict
        );
        fixture.update.set(Some(|_, source, _| {
            deploy(&source.dir, 'c', XML, false);
            Ok(())
        }));
        let new = fixture.read(CatalogMode::Refresh, &work).unwrap();
        assert_eq!(new.state, CatalogState::Ready);
        assert_ne!(new.entries[1].key, old.entries[1].key);
        let source = fixture.sources.borrow_mut().pop().unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap().state,
            CatalogState::NoUserRemote
        );
        fixture.sources.borrow_mut().push(source);
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap().state,
            CatalogState::Ready
        );
    }

    #[test]
    fn validates_dates_corruption_and_cache_limits() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        let mut catalog = fixture.read(CatalogMode::Local, &work).unwrap();
        let mut cache = Cache::load(&fixture.cache, ARCH, &work).unwrap();
        cache.sources[0].updated = Some(1);
        cache.save(&fixture.cache, &work).unwrap();
        catalog.updated_utc = Some(1);
        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), catalog);
        let path = fixture.cache.join(CACHE);
        fs::write(&path, b"corrupt json").unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap().entries,
            catalog.entries
        );
        File::create(path)
            .unwrap()
            .set_len(CACHE_LIMIT as u64 + 1)
            .unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap().entries,
            catalog.entries
        );

        deploy(&fixture.dir(), 'b', "<components/>", false);
        let empty = fixture.read(CatalogMode::Local, &work).unwrap();
        assert_eq!(empty.state, CatalogState::Ready);
        assert!(empty.entries.is_empty());
        let mut writer = LimitWriter {
            writer: Vec::new(),
            remaining: 2,
            work: &work,
        };
        assert!(writer.write_all(b"too long").is_err());
        writer.write_all(b"ok").unwrap();
        writer.flush().unwrap();
    }

    #[test]
    fn cancellation_and_concurrent_changes_cannot_publish() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        let baseline = fixture.read(CatalogMode::Local, &work).unwrap();
        let lock = cache_lock(&fixture.cache, &work).unwrap();
        let expired = Work {
            cancel: &stop,
            at: Instant::now() + STEP,
        };
        assert_eq!(
            fixture.read(CatalogMode::Local, &expired).unwrap_err().kind,
            Kind::Timeout
        );
        drop(lock);

        fixture.update.set(Some(|_, source, work| {
            deploy(&source.dir, 'b', "<components/>", false);
            work.cancel.store(true, Ordering::Release);
            Ok(())
        }));
        assert_eq!(
            fixture.read(CatalogMode::Refresh, &work).unwrap_err().kind,
            Kind::Cancelled
        );
        stop.store(false, Ordering::Release);
        let stored = Cache::load(&fixture.cache, ARCH, &work).unwrap();
        assert_eq!(
            stored.sources[0].entries.as_ref().unwrap().len(),
            baseline.entries.len()
        );

        fixture.update.set(Some(|fixture, _, _| {
            fixture.sources.borrow_mut().clear();
            Ok(())
        }));
        assert_eq!(
            fixture.read(CatalogMode::Refresh, &work).unwrap_err().kind,
            Kind::Conflict
        );
    }

    #[test]
    fn rejects_linked_oversized_and_trailing_appstream_files() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let checkout = fixture.dir().join("a".repeat(64));
        deploy(&fixture.dir(), 'a', XML, false);
        let xml = checkout.join("appstream.xml");
        let outside = fixture._root.path().join("sentinel");
        fs::rename(&xml, &outside).unwrap();
        symlink(&outside, &xml).unwrap();
        let rejects = || {
            assert_eq!(
                fixture.read(CatalogMode::Local, &work).unwrap_err().kind,
                Kind::Invalid
            );
            assert!(!fixture.cache.join(CACHE).exists());
        };
        rejects();
        assert_eq!(fs::read_to_string(outside).unwrap(), XML);
        fs::remove_file(&xml).unwrap();
        File::create(&xml)
            .unwrap()
            .set_len(input::XML_LIMIT as u64 + 1)
            .unwrap();
        rejects();
        fs::remove_file(&xml).unwrap();

        let gzip = checkout.join("appstream.xml.gz");
        File::create(&gzip)
            .unwrap()
            .set_len(input::COMPRESSED_LIMIT as u64 + 1)
            .unwrap();
        rejects();
        deploy(&fixture.dir(), 'a', XML, true);
        OpenOptions::new()
            .append(true)
            .open(gzip)
            .unwrap()
            .write_all(b"trailing")
            .unwrap();
        rejects();
    }

    #[test]
    fn missing_checkout_and_rejected_deployment_are_distinct() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let appstream = fixture.dir();
        fs::create_dir_all(&appstream).unwrap();
        let link = appstream.join("active");
        let commit = "a".repeat(64);
        let checkout = appstream.join(&commit);
        symlink(&commit, &link).unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap().state,
            CatalogState::NoMetadata
        );

        let outside = fixture._root.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("appstream.xml"), XML).unwrap();
        symlink(&outside, &checkout).unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap_err().kind,
            Kind::Invalid
        );
        fs::remove_file(&checkout).unwrap();
        fs::create_dir(&checkout).unwrap();

        let candidate = checkout.join("appstream.xml");
        fs::create_dir(&candidate).unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap_err().kind,
            Kind::Invalid
        );
        fs::remove_dir(&candidate).unwrap();
        fs::remove_file(&link).unwrap();
        fs::write(&link, &commit).unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap_err().kind,
            Kind::Invalid
        );
        assert!(!fixture.cache.join(CACHE).exists());
        assert_eq!(
            fs::read_to_string(outside.join("appstream.xml")).unwrap(),
            XML
        );
    }

    #[test]
    fn diagnostics_distinguish_rejected_source_and_reused_index_without_paths() {
        // Isolate the tracing callsites from catalog tests running in parallel.
        const CHILD: &str = "INSTALLAPPS_TEST_CATALOG_LOG_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "flatpak::catalog::tests::diagnostics_distinguish_rejected_source_and_reused_index_without_paths",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stdout)
            );
            return;
        }
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let output = tempfile::NamedTempFile::new().unwrap();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_ansi(false)
            .without_time()
            .with_writer(std::sync::Mutex::new(output.reopen().unwrap()))
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            let private_remote = "private-origin-923";
            fixture.sources.borrow_mut()[0].remote.name = private_remote.into();
            deploy(&fixture.dir(), 'a', XML, false);
            fixture.read(CatalogMode::Local, &work).unwrap();
            let mut cache = Cache::load(&fixture.cache, ARCH, &work).unwrap();
            cache.sources[0].updated = Some(1);
            cache.save(&fixture.cache, &work).unwrap();
            assert_eq!(
                fixture.read(CatalogMode::Local, &work).unwrap().updated_utc,
                Some(1)
            );
            deploy(&fixture.dir(), 'b', "<components/>", false);
            File::options()
                .write(true)
                .open(fixture.dir().join("active/appstream.xml"))
                .unwrap()
                .set_len(input::XML_LIMIT as u64 + 1)
                .unwrap();
            assert_eq!(
                fixture
                    .read(CatalogMode::Local, &work)
                    .unwrap()
                    .entries
                    .len(),
                2
            );
            let events = fs::read_to_string(output.path()).unwrap();
            for expected in [
                "AppStream parse complete",
                "file_size",
                "Using compatible cached AppStream index",
                "idade desconhecida, futura ou acima de 24 horas",
            ] {
                assert!(events.contains(expected), "{events}");
            }
            assert!(!events.contains(private_remote));
            assert!(!events.contains(fixture.dir().to_str().unwrap()));
        });
    }

    #[test]
    fn refresh_stops_before_using_a_changed_remote() {
        struct ChangingRemote<'a> {
            fixture: &'a Fixture,
            first_read: std::cell::Cell<bool>,
        }

        impl Flatpak for ChangingRemote<'_> {
            fn sources(&self, installation: &Path, arch: &str, work: &Work) -> Result<Vec<Source>> {
                let mut sources = self.fixture.sources(installation, arch, work)?;
                if !self.first_read.replace(false) {
                    sources[0].remote.fingerprint = "b".repeat(64);
                }
                Ok(sources)
            }

            fn refresh(&self, _: &Path, _: &Source, _: &str, _: &Work) -> Result<()> {
                panic!("refresh must not contact a changed remote");
            }
        }

        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        let previous = fixture.read(CatalogMode::Local, &work).unwrap();
        let cache = fixture.cache.join(CACHE);
        let original = fs::read(&cache).unwrap();
        let changed = ChangingRemote {
            fixture: &fixture,
            first_read: std::cell::Cell::new(true),
        };
        assert_eq!(
            read(
                &changed,
                &fixture.install,
                &fixture.cache,
                ARCH,
                CatalogMode::Refresh,
                &work
            )
            .unwrap_err()
            .kind,
            Kind::Conflict
        );
        assert_eq!(fs::read(cache).unwrap(), original);
        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), previous);
    }

    #[test]
    fn interrupted_refresh_does_not_publish_a_new_index() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        fixture.read(CatalogMode::Local, &work).unwrap();
        let cache = fixture.cache.join(CACHE);
        let original = fs::read(&cache).unwrap();
        fixture.update.set(Some(|_, source, _| {
            deploy(&source.dir, 'b', "<components/>", false);
            Err(error(Kind::Timeout, "Teste de prazo da atualização."))
        }));
        assert_eq!(
            fixture.read(CatalogMode::Refresh, &work).unwrap_err().kind,
            Kind::Timeout
        );
        assert_eq!(fs::read(cache).unwrap(), original);
    }

    #[test]
    fn cache_publish_failure_preserves_the_target_directory() {
        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        let cache = fixture.cache.join(CACHE);
        fs::create_dir_all(&cache).unwrap();
        let sentinel = cache.join("previous");
        fs::write(&sentinel, "intacto").unwrap();
        assert_eq!(
            fixture.read(CatalogMode::Local, &work).unwrap_err().kind,
            Kind::Storage
        );
        assert_eq!(fs::read_to_string(sentinel).unwrap(), "intacto");
        assert_eq!(fs::read_dir(&fixture.cache).unwrap().count(), 2);
    }

    #[test]
    fn preparation_rechecks_deployment_after_reading_the_reference() {
        struct RemoveAfterRead<'a> {
            fixture: &'a Fixture,
            calls: std::cell::Cell<usize>,
        }

        impl Flatpak for RemoveAfterRead<'_> {
            fn sources(&self, installation: &Path, arch: &str, work: &Work) -> Result<Vec<Source>> {
                if self.calls.replace(self.calls.get() + 1) != 0 {
                    fs::remove_file(self.fixture.dir().join("active")).unwrap();
                }
                self.fixture.sources(installation, arch, work)
            }
            fn refresh(&self, _: &Path, _: &Source, _: &str, _: &Work) -> Result<()> {
                panic!("preparation must use local data");
            }
        }

        let fixture = Fixture::new();
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        deploy(&fixture.dir(), 'a', XML, false);
        let catalog = fixture.read(CatalogMode::Local, &work).unwrap();
        let selected = catalog
            .entries
            .iter()
            .find_map(|entry| entry.package.as_ref())
            .unwrap();
        let race = RemoveAfterRead {
            fixture: &fixture,
            calls: std::cell::Cell::new(0),
        };
        assert_eq!(
            check(&race, &fixture.install, &fixture.cache, selected, &work)
                .unwrap_err()
                .kind,
            Kind::Conflict
        );
        assert_eq!(race.calls.get(), 2);
        assert_eq!(fixture.read(CatalogMode::Local, &work).unwrap(), catalog);
    }

    #[test]
    fn rejects_hostile_appstream_and_option_like_identifiers() {
        let stop = AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        for xml in [
            "<!DOCTYPE components SYSTEM 'file:///etc/passwd'><components/>",
            "<components><component type='desktop'><id>org.example.Editor</id><name>&evil;</name></component></components>",
            "<components><component type='desktop'><id>org.example.Editor</id><name>Editor</name><bundle type='flatpak'>app/org.example.Editor/x86_64/stable</bundle><bundle type='flatpak'>app/org.example.Editor/x86_64/stable</bundle></component></components>",
            "<components><component></components>",
            "<components><component/></components><components/>",
            "<components>",
            "text",
        ] {
            assert_eq!(
                xml::parse(xml.as_bytes(), ARCH, &work).unwrap_err().kind,
                Kind::Invalid,
                "{xml}"
            );
        }
        for reference in [
            "app/-y/x86_64/stable",
            "app/a.b.c/x86_64/--yes",
            "app/a.b.c/x86_64/a..b",
            "app/a.b.c/x86_64/sta ble",
            "app/a.b.c/x86_64/$(id)",
            "runtime/a.b.c/x86_64/stable",
        ] {
            assert!(xml::reference(reference, ARCH).is_none());
        }
        assert!(xml::reference("app/org.example.-Editor/x86_64/stable", ARCH).is_some());
        assert!(read_bounded(&b"01234"[..], 4, &work).is_err());
        let fixture = Fixture::new();
        let dir = fixture.dir();
        fs::create_dir_all(&dir).unwrap();
        symlink("../../etc", dir.join("active")).unwrap();
        assert_eq!(
            active(&fixture.sources.borrow()[0]).err().unwrap().kind,
            Kind::Invalid
        );
    }
}
