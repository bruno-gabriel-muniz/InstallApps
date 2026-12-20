//! The small dynamically loaded part of the supported libflatpak API.
use super::{Source, Work, fingerprint, unavailable};
use crate::{Kind, Result, error};
use gio::{Cancellable, File, glib, prelude::*};
use glib::{ffi::GPtrArray, gobject_ffi::GObject, translate::*};
use nix::libc::{RTLD_LOCAL, RTLD_NODELETE, RTLD_NOW, dlclose, dlopen, dlsym};
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    path::Path,
    ptr::{self, NonNull},
};

struct Library(NonNull<c_void>);
impl Drop for Library {
    fn drop(&mut self) {
        // NODELETE keeps the registered GTypes' code mapped.
        unsafe { dlclose(self.0.as_ptr()) };
    }
}

macro_rules! api {
    ($($name:ident: fn($($arg:ty),*) -> $ret:ty),* $(,)?) => {
        pub(super) struct Api {
            _library: Library,
            $($name: unsafe extern "C" fn($($arg),*) -> $ret,)*
        }
        impl Api {
            pub(super) fn open() -> Option<Self> {
                // Each symbol below has its public libflatpak ABI signature.
                let library = Library(NonNull::new(unsafe {
                    dlopen(c"libflatpak.so.0".as_ptr(), RTLD_LOCAL | RTLD_NOW | RTLD_NODELETE)
                })?);
                $(
                    let address = NonNull::new(unsafe {
                        dlsym(library.0.as_ptr(), concat!("flatpak_", stringify!($name), "\0").as_ptr().cast())
                    })?;
                    let $name = unsafe {
                        std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($arg),*) -> $ret>(address.as_ptr())
                    };
                )*
                Some(Self { _library: library, $($name,)* })
            }
        }
    };
}

type Cancel = *mut gio::ffi::GCancellable;
type Error = *mut *mut glib::ffi::GError;
type Object = *mut GObject;
api! {
    installation_new_for_path: fn(*mut gio::ffi::GFile, c_int, Cancel, Error) -> Object,
    installation_set_no_interaction: fn(Object, c_int) -> (),
    installation_list_remotes: fn(Object, Cancel, Error) -> *mut GPtrArray,
    installation_update_appstream_sync: fn(Object, *const c_char, *const c_char, *mut c_int, Cancel, Error) -> c_int,
    remote_get_name: fn(Object) -> *const c_char,
    remote_get_appstream_dir: fn(Object, *const c_char) -> *mut gio::ffi::GFile,
    remote_get_disabled: fn(Object) -> c_int,
    remote_get_noenumerate: fn(Object) -> c_int,
    remote_get_gpg_verify: fn(Object) -> c_int,
}

struct Remotes(NonNull<GPtrArray>);
impl Drop for Remotes {
    fn drop(&mut self) {
        unsafe { glib::ffi::g_ptr_array_unref(self.0.as_ptr()) };
    }
}

impl Api {
    fn installation(&self, path: &Path, cancel: &Cancellable) -> Result<glib::Object> {
        let file = File::for_path(path);
        // is_user=true, with an explicit installation path and no user interaction.
        let object = unsafe {
            (self.installation_new_for_path)(
                file.to_glib_none().0,
                1,
                cancel.to_glib_none().0,
                ptr::null_mut(),
            )
        };
        let object: glib::Object =
            unsafe { from_glib_full(NonNull::new(object).ok_or_else(unavailable)?.as_ptr()) };
        unsafe { (self.installation_set_no_interaction)(object.as_ptr(), 1) };
        Ok(object)
    }

    pub(super) fn sources(&self, path: &Path, arch: &str, work: &Work) -> Result<Vec<Source>> {
        // Opening a brand new installation can create it. A local query has no reason to.
        if !path.join("repo/config").is_file() {
            return Ok(Vec::new());
        }
        let config = super::repo_config(path, work)?;
        work.with_gio(|cancel| {
            let installation = self.installation(path, cancel)?;
            let raw = unsafe {
                (self.installation_list_remotes)(
                    installation.as_ptr(),
                    cancel.to_glib_none().0,
                    ptr::null_mut(),
                )
            };
            let remotes = Remotes(NonNull::new(raw).ok_or_else(unavailable)?);
            let array = unsafe { remotes.0.as_ref() };
            if array.len > 128 {
                return Err(error(Kind::Invalid, "Muitos remotos Flatpak."));
            }
            let arch = CString::new(arch).map_err(|_| unavailable())?;
            let mut sources = Vec::new();
            for i in 0..array.len as usize {
                work.poll()?;
                let remote: Object = unsafe { (*array.pdata.add(i)).cast() };
                if unsafe {
                    (self.remote_get_disabled)(remote) != 0
                        || (self.remote_get_noenumerate)(remote) != 0
                        || (self.remote_get_gpg_verify)(remote) == 0
                } {
                    continue;
                }
                let raw_name = unsafe { (self.remote_get_name)(remote) };
                if raw_name.is_null() {
                    continue;
                }
                let Ok(name) = unsafe { CStr::from_ptr(raw_name) }.to_str() else {
                    continue;
                };
                let identity = match fingerprint(path, &config, name, work) {
                    Ok(Some(identity)) => identity,
                    Err(err) if matches!(err.kind, Kind::Timeout | Kind::Cancelled) => {
                        return Err(err);
                    }
                    _ => continue,
                };
                let dir = unsafe { (self.remote_get_appstream_dir)(remote, arch.as_ptr()) };
                if !dir.is_null() {
                    let dir: File = unsafe { from_glib_full(dir) };
                    if let Some(dir) = dir
                        .path()
                        .filter(|dir| dir.starts_with(path.join("appstream")))
                    {
                        sources.push(Source {
                            remote: identity,
                            dir,
                        });
                    }
                }
            }
            sources.sort_by(|a, b| a.remote.name.cmp(&b.remote.name));
            if sources
                .windows(2)
                .any(|items| items[0].remote.name == items[1].remote.name)
            {
                return Err(error(Kind::Conflict, "Remoto Flatpak ambíguo."));
            }
            Ok(sources)
        })
    }

    pub(super) fn refresh(
        &self,
        path: &Path,
        source: &Source,
        arch: &str,
        work: &Work,
    ) -> Result<()> {
        let name = CString::new(source.remote.name.as_str()).map_err(|_| unavailable())?;
        let arch = CString::new(arch).map_err(|_| unavailable())?;
        work.with_gio(|cancel| {
            let installation = self.installation(path, cancel)?;
            let ok = unsafe {
                (self.installation_update_appstream_sync)(
                    installation.as_ptr(),
                    name.as_ptr(),
                    arch.as_ptr(),
                    ptr::null_mut(),
                    cancel.to_glib_none().0,
                    ptr::null_mut(),
                )
            };
            if ok != 0 {
                Ok(())
            } else {
                Err(error(
                    Kind::Unavailable,
                    "Não foi possível atualizar os metadados Flatpak.",
                ))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flatpak::{catalog, empty};
    use std::{fs, os::unix::fs::symlink, sync::atomic::AtomicBool};

    #[test]
    fn native_user_installation_and_appstream_are_local() {
        let Some(api) = Api::open() else {
            assert!(
                std::env::var_os("INSTALLAPPS_TEST_LIBFLATPAK").is_none(),
                "libflatpak.so.0 required for this test"
            );
            return;
        };
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data/flatpak");
        let dir = temp.path().join("cache/installapps");
        let arch = std::env::consts::ARCH;
        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);
        assert!(api.sources(&path, arch, &work).unwrap().is_empty());
        assert!(!path.exists());

        // libflatpak initializes an isolated repository for this fixture. The
        // .invalid addresses are never contacted by any operation in this test.
        work.with_gio(|cancel| api.installation(&path, cancel))
            .unwrap();
        let repo = path.join("repo");
        let conf = repo.join("config");
        let mut base = fs::read_to_string(&conf).unwrap();
        base.push_str("\n[remote \"origin\"]\nurl=https://origin.invalid/repo/\ngpg-verify=true\n");
        base.push_str("\n[remote \"disabled\"]\nurl=https://disabled.invalid/\ngpg-verify=true\nxa.disable=true\n");
        base.push_str("\n[remote \"hidden\"]\nurl=https://hidden.invalid/\ngpg-verify=true\nxa.noenumerate=true\n");
        base.push_str(
            "\n[remote \"untrusted\"]\nurl=https://untrusted.invalid/\ngpg-verify=false\n",
        );
        base.push_str(
            "\n[remote \"missing-key\"]\nurl=https://missing.invalid/\ngpg-verify=true\n",
        );
        fs::write(&conf, &base).unwrap();
        fs::write(
            repo.join("origin.trustedkeys.gpg"),
            b"fixture identity bytes",
        )
        .unwrap();
        let sources = api.sources(&path, arch, &work).unwrap();
        assert_eq!(sources.len(), 1);
        let source = &sources[0];
        assert_eq!(source.remote.name, "origin");

        let appstream = path.join("appstream/origin").join(arch);
        assert_eq!(source.dir, appstream.join("active"));
        let revision = "a".repeat(64);
        let checkout = appstream.join(&revision);
        fs::create_dir_all(&checkout).unwrap();
        symlink(revision, appstream.join("active")).unwrap();
        fs::write(checkout.join("appstream.xml"), format!(
            "<components><component type='desktop-application'><id>org.example.Native</id><name>Native</name><bundle type='flatpak'>app/org.example.Native/{arch}/stable</bundle></component></components>"
        )).unwrap();
        let catalog =
            catalog::read(&api, &path, &dir, arch, crate::CatalogMode::Local, &work).unwrap();
        let selection = catalog.entries[0].package.as_ref().unwrap();
        catalog::check(&api, &path, &dir, selection, &work).unwrap();

        // A nonexistent source fails locally and exercises libflatpak's refresh
        // error handling without configuration of any network destination.
        let mut absent = source.clone();
        absent.remote.name = "not-configured".into();
        assert_eq!(
            api.refresh(&path, &absent, arch, &work).unwrap_err().kind,
            Kind::Unavailable
        );
        fs::write(&conf, base.replace("origin.invalid", "changed.invalid")).unwrap();
        let updated =
            catalog::read(&api, &path, &dir, arch, crate::CatalogMode::Local, &work).unwrap();
        assert!(updated.entries.is_empty());
        assert_ne!(updated.remotes, catalog.remotes);
        {
            use std::fmt::Write as _;
            let mut many = base;
            for n in 0..129 {
                writeln!(
                    many,
                    "\n[remote \"fixture-{n}\"]\nurl=https://origin.invalid/\ngpg-verify=true"
                )
                .unwrap();
            }
            fs::write(&conf, many).unwrap();
            assert_eq!(
                api.sources(&path, arch, &work).unwrap_err().kind,
                Kind::Invalid
            );
        }
        fs::write(&conf, "[core]\nrepo_version=1\nmode=bare-user-only\n").unwrap();
        assert_eq!(
            catalog::read(&api, &path, &dir, arch, crate::CatalogMode::Local, &work).unwrap(),
            empty(crate::CatalogState::NoUserRemote)
        );
    }
}
