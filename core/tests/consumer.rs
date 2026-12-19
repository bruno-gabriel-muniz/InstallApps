//! Verifica o contrato público sem depender da implementação.
use installapps_core::contracts::*;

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
