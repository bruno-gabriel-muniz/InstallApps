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

#[test]
fn approved_lifecycle_methods() {
    fn capabilities(
        app: &dyn InstallApps,
        profile: Id,
        script: Id,
        revision: Id,
    ) -> Result<RevisionCapabilities> {
        app.capabilities(profile, script, revision)
    }
    fn declare(
        app: &dyn InstallApps,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
    ) -> Result<Snapshot> {
        app.declare_capabilities(profile, generation, script, declaration)
    }
    fn confirm(
        app: &dyn InstallApps,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
    ) -> Result<Snapshot> {
        app.confirm_capabilities(profile, generation, script, declaration)
    }
    fn operation(app: &dyn InstallApps, profile: Id, request: OperationRequest) -> Result<Plan> {
        app.plan_operation(profile, request)
    }
    fn step_fields(step: &Step, outcome: &Outcome) -> [(Operation, Invocation); 2] {
        [
            (step.operation, step.invocation),
            (outcome.operation, outcome.invocation),
        ]
    }
    let _ = (capabilities, declare, confirm, operation, step_fields);
}
