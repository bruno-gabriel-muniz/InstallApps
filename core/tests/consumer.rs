//! Verifica o contrato público sem depender da implementação.
use installapps_core::contracts::*;
use std::sync::atomic::AtomicBool;

#[test]
fn approved_source_and_consumer() {
    assert_eq!(
        include_str!("../src/contracts.rs"),
        include_str!("approved.txt")
    );
    fn shared<T: Send + Sync + ?Sized>() {}
    shared::<dyn InstallApps>();
    shared::<dyn Store>();
    shared::<dyn Environment>();
    shared::<dyn BoxCreator>();
    shared::<dyn Runner>();
    shared::<dyn VersionControl>();
    shared::<dyn Archive>();
    shared::<dyn AgentClient>();
    let _: fn(&dyn InstallApps, Id) -> Result<Snapshot> = |app, id| app.open(id);
    let _: fn(&dyn Store, Write) -> Result<Snapshot> = |db, w| db.save(w);
}

#[test]
fn approved_discovery_methods() {
    fn catalog(app: &dyn InstallApps, id: Id, cancel: &AtomicBool) -> Result<AppCatalog> {
        app.apps(id, CatalogMode::Local, cancel)
    }
    fn prepare(
        app: &dyn InstallApps,
        id: Id,
        selected: &FlatpakRef,
        cancel: &AtomicBool,
    ) -> Result<Draft> {
        app.prepare_flatpak(id, selected, cancel)
    }
    fn verify(
        app: &dyn InstallApps,
        id: Id,
        selected: &str,
        cancel: &AtomicBool,
    ) -> Result<VerifiedImage> {
        app.verify_image(id, selected, cancel)
    }
    let _ = (catalog, prepare, verify);
}
