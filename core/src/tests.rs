use super::*;
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering::SeqCst},
};

#[derive(Default, Clone)]
struct Spy {
    catalog: Arc<Mutex<Option<Snapshot>>>,
    capabilities: Arc<Mutex<HashMap<Id, RevisionCapabilities>>>,
    context: Arc<Mutex<Option<LocalContext>>>,
    stopped: Arc<AtomicBool>,
    renamed: Arc<AtomicBool>,
    removed: Arc<AtomicBool>,
    absent: Arc<AtomicBool>,
    tools_mode: Arc<Mutex<usize>>,
    effects: Arc<Mutex<Vec<BoxSpec>>>,
    during_create: Arc<Mutex<Option<std::sync::mpsc::SyncSender<()>>>>,
    box_changed: Arc<AtomicBool>,
    ran: Arc<Mutex<Vec<Destination>>>,
    collected: Arc<Mutex<Vec<Field>>>,
    discovery: Arc<Mutex<Option<AppCatalog>>>,
    discovery_calls: Arc<Mutex<Vec<&'static str>>>,
    during_apps: Arc<Mutex<Option<std::sync::mpsc::SyncSender<()>>>>,
    bad_image: Arc<AtomicBool>,
    nested: Arc<AtomicBool>,
}
impl Store for Spy {
    fn profiles(&self) -> Result<Vec<Profile>> {
        Ok(vec![])
    }
    fn load(&self, _: Id) -> Result<Snapshot> {
        self.catalog.lock().unwrap().clone().ok_or_else(missing)
    }
    fn insert(&self, p: &Portable) -> Result<Snapshot> {
        let s = Snapshot {
            generation: 0,
            data: p.data.clone(),
        };
        *self.catalog.lock().unwrap() = Some(s.clone());
        Ok(s)
    }
    fn save(&self, w: Write) -> Result<Snapshot> {
        if let Some(c) = w.context_update {
            *self.context.lock().unwrap() = Some(c);
        }
        let s = Snapshot {
            generation: w.expected_generation + 1,
            data: w.data,
        };
        *self.catalog.lock().unwrap() = Some(s.clone());
        Ok(s)
    }
    fn versions(&self, p: Id, s: Id) -> Result<Vec<Revision>> {
        Ok(self
            .load(p)?
            .data
            .scripts
            .into_iter()
            .filter(|x| x.id == s)
            .map(|x| x.head)
            .collect())
    }
    fn revision_capabilities(&self, _: Id, r: Id) -> Result<Option<RevisionCapabilities>> {
        Ok(self.capabilities.lock().unwrap().get(&r).cloned())
    }
    fn set_revision_capabilities(
        &self,
        profile: Id,
        generation: u64,
        capabilities: &RevisionCapabilities,
    ) -> Result<Snapshot> {
        self.capabilities
            .lock()
            .unwrap()
            .insert(capabilities.declaration.revision, capabilities.clone());
        self.save(Write {
            data: self.load(profile)?.data,
            expected_generation: generation,
            revision: None,
            context_update: None,
        })
    }
    fn local_context(&self, _: Id) -> Result<Option<LocalContext>> {
        Ok(Some(self.context.lock().unwrap().clone().unwrap_or_else(
            || LocalContext {
                preferred_box: Some("test".into()),
                ..catalog::defaults()
            },
        )))
    }
    fn set_context(&self, p: Id, g: u64, c: Option<&LocalContext>) -> Result<Snapshot> {
        self.save(Write {
            data: self.load(p)?.data,
            expected_generation: g,
            revision: None,
            context_update: Some(c.cloned().unwrap_or_else(catalog::defaults)),
        })
    }
    fn record(&self, _: &Run) -> Result<()> {
        Ok(())
    }
    fn runs(&self, _: Id) -> Result<Vec<Run>> {
        Ok(vec![])
    }
}
impl VersionControl for Spy {
    fn commit(&self, _: Id, _: Id, _: Option<&str>, _: &Draft) -> Result<String> {
        Ok("abc".into())
    }
}
impl Archive for Spy {
    fn read(&self, _: &Path) -> Result<(Portable, String)> {
        panic!()
    }
    fn write(&self, _: &Path, _: &Portable) -> Result<PathBuf> {
        panic!()
    }
}
impl Environment for Spy {
    fn apps(&self, mode: CatalogMode, _: &AtomicBool) -> Result<AppCatalog> {
        self.discovery_calls.lock().unwrap().push(match mode {
            CatalogMode::Local => "local",
            CatalogMode::Refresh => "refresh",
        });
        if let Some(tx) = self.during_apps.lock().unwrap().take() {
            tx.send(()).unwrap();
            tx.send(()).unwrap();
        }
        self.discovery.lock().unwrap().clone().ok_or_else(missing)
    }
    fn check_flatpak(&self, selected: &FlatpakRef, _: &AtomicBool) -> Result<()> {
        self.discovery_calls.lock().unwrap().push("flatpak");
        let catalog = self.discovery.lock().unwrap();
        ensure(
            catalog.as_ref().is_some_and(|c| {
                c.entries
                    .iter()
                    .any(|e| e.package.as_ref() == Some(selected))
            }),
            "Referência ausente.",
        )
    }
    fn detect(&self) -> Result<Host> {
        Ok(Host {
            distro: "bazzite".into(),
            version: "42".into(),
            arch: "x86_64".into(),
            managers: vec!["flatpak".into()],
            immutable: true,
            container: self.nested.load(SeqCst),
        })
    }
    fn collect(&self, f: &[Field]) -> Result<Vec<Fact>> {
        self.collected.lock().unwrap().extend(f);
        Ok(vec![])
    }
    fn boxes(&self) -> Result<Vec<BoxInfo>> {
        let mut boxes = vec![
            BoxInfo {
                name: "test".into(),
                runtime: "podman".into(),
                container_id: if self.box_changed.load(SeqCst) {
                    "b"
                } else {
                    "a"
                }
                .repeat(64),
                running: !self.stopped.load(SeqCst),
            },
            BoxInfo {
                name: "second".into(),
                runtime: "podman".into(),
                container_id: "c".repeat(64),
                running: true,
            },
        ];
        if self.renamed.load(SeqCst) {
            boxes[0].name = "renamed".into()
        }
        if self.removed.load(SeqCst) {
            boxes.remove(0);
        }
        Ok(boxes)
    }
    fn resolve(&self, d: Destination, b: Option<&BoxInfo>) -> Result<ExecutionSite> {
        let mut system = self.detect()?;
        if d == Destination::Distrobox {
            system.distro = "ubuntu".into();
            system.managers = vec!["apt".into()]
        }
        Ok(ExecutionSite {
            system,
            selected_box: b.cloned(),
        })
    }
    fn check(&self, s: &ExecutionSite, d: &Draft) -> Result<Check> {
        Ok(Check {
            blockers: d
                .target
                .requires
                .iter()
                .filter(|r| !s.system.managers.contains(r))
                .cloned()
                .collect(),
            warnings: vec![],
        })
    }
    fn tools(&self, _: &ExecutionSite) -> Result<Vec<ToolStatus>> {
        use ToolAvailability::*;
        let mut items: Vec<_> = SITE_TOOLS
            .iter()
            .enumerate()
            .map(|(i, name)| ToolStatus {
                name: name.to_string(),
                availability: match i {
                    0 => Available,
                    1 => Missing,
                    _ => Unknown,
                },
            })
            .collect();
        match *self.tools_mode.lock().unwrap() {
            0 => panic!("sondagem não autorizada"),
            2 => items[1].name = "bash".into(),
            3 => return Err(missing()),
            4 => self.box_changed.store(true, SeqCst),
            _ => (),
        }
        Ok(items)
    }
}
impl BoxCreator for Spy {
    fn verify_image(&self, reference: &str, arch: &str, _: &AtomicBool) -> Result<VerifiedImage> {
        self.discovery_calls.lock().unwrap().push("image");
        let repo = if self.bad_image.load(SeqCst) {
            "evil.example/other"
        } else {
            reference.split_once(':').unwrap().0
        };
        Ok(VerifiedImage {
            requested: reference.into(),
            arch: arch.into(),
            pinned: format!("{repo}@sha256:{}", "a".repeat(64)),
        })
    }
    fn validate(&self, _: &BoxSpec) -> Result<BoxCheck> {
        Ok(BoxCheck {
            image_present: !self.absent.load(SeqCst),
            free_bytes: None,
            warnings: vec![],
        })
    }
    fn create(&self, spec: &BoxSpec, _: &AtomicBool) -> Result<BoxInfo> {
        self.effects.lock().unwrap().push(spec.clone());
        if let Some(tx) = self.during_create.lock().unwrap().take() {
            tx.send(()).unwrap();
            tx.send(()).unwrap();
        }
        if spec.name == "falha" {
            return Err(missing());
        }
        Ok(BoxInfo {
            name: spec.name.clone(),
            runtime: "podman".into(),
            container_id: "d".repeat(64),
            running: false,
        })
    }
}
impl Runner for Spy {
    fn run(&self, s: &Step, _: u32, _: &AtomicBool, _: &mut dyn FnMut(String)) -> Result<Outcome> {
        let destination = s.revision.content.target.destination;
        self.ran.lock().unwrap().push(destination);
        Ok(Outcome {
            script: s.revision.script,
            revision: s.revision.id,
            destination,
            operation: s.operation,
            invocation: s.invocation,
            status: Status::Succeeded,
            code: Some(0),
            log: String::new(),
        })
    }
}
impl AgentClient for Spy {
    fn probe(&self, _: &Agent) -> Result<()> {
        panic!("tráfego inesperado")
    }
    fn complete(&self, _: &Prompt, _: &AtomicBool) -> Result<String> {
        panic!("tráfego inesperado")
    }
}
impl Spy {
    fn app(&self) -> impl InstallApps {
        service(
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
            self.clone(),
        )
    }
}
fn approve(p: Plan) -> Consent {
    Consent {
        plan: p.id,
        digest: p.digest,
    }
}
#[test]
fn new_profiles_get_lifecycle_preamble_and_saved_customizations_are_kept() {
    let spy = Spy::default();
    let app = spy.app();
    let snapshot = app.create("Perfil").unwrap();
    let profile = snapshot.data.profile.id;
    let mut settings = snapshot.data.settings;
    for operation in ["--install", "--check", "--uninstall", "--help"] {
        assert!(
            settings.preamble.contains(operation),
            "Operação ausente no pré-prompt padrão: {operation}"
        );
    }
    settings.preamble = "Orientação personalizada".into();
    settings.use_preamble = false;
    app.apply(
        profile,
        snapshot.generation,
        Change::Preferences(settings.clone()),
    )
    .unwrap();
    assert_eq!(spy.app().open(profile).unwrap().data.settings, settings);
}

#[test]
fn only_authorized_fields_and_no_traffic() {
    let spy = Spy::default();
    let app = spy.app();
    let id = app.create("Perfil").unwrap().data.profile.id;
    app.collect(&[Field::Gpu]).unwrap();
    app.save_context(id, 0, None).unwrap();
    assert_eq!(*spy.collected.lock().unwrap(), [Field::Gpu]);
    assert!(app.collect(&[Field::Experience]).is_err());
}
#[test]
fn one_shot_mixed_plan_rechecks_runtime() {
    let spy = Spy::default();
    let app = spy.app();
    let id = app.create("Perfil").unwrap().data.profile.id;
    let ids = [Id::from_u128(1), Id::from_u128(2)];
    use Destination::*;
    for (i, destination) in [Direct, Distrobox].into_iter().enumerate() {
        let draft = Draft {
            name: i.to_string(),
            description: String::new(),
            author: "Eu".into(),
            bash: "true".into(),
            target: Target {
                destination,
                arches: vec![],
                distros: vec![],
                requires: vec![["flatpak", "apt"][i].into()],
            },
        };
        app.apply(
            id,
            i as u64,
            Change::Save {
                script: ids[i],
                draft,
                expected_head: None,
                agent: None,
                selection: BoxSelection::Preferred,
            },
        )
        .unwrap();
    }
    let plan = || app.plan(id, &ids).unwrap();
    let run = |c| app.execute(c, &AtomicBool::new(false), &mut |_| {});
    let old = plan();
    let mut bad = approve(plan());
    bad.digest.clear();
    assert!(run(approve(old)).is_err() && run(bad).is_err());
    let stale = approve(plan());
    app.save_context(id, 2, None).unwrap();
    assert!(app.plan(id, &ids).is_err());
    app.save_context(
        id,
        3,
        Some(LocalContext {
            preferred_box: Some("test".into()),
            ..catalog::defaults()
        }),
    )
    .unwrap();
    assert!(run(stale).is_err());
    let p = plan();
    assert!(p.steps.iter().all(|step| {
        step.operation == Operation::Install && step.invocation == Invocation::NoArguments
    }));
    spy.box_changed.store(true, SeqCst);
    assert!(run(approve(p)).is_err());
    assert!(spy.ran.lock().unwrap().is_empty());
    let c = approve(plan());
    assert_eq!(run(c.clone()).unwrap().status, Status::Succeeded);
    assert!(run(c).is_err());
    assert_eq!(*spy.ran.lock().unwrap(), [Direct, Distrobox]);
}

#[test]
fn recheck_between_steps_and_refuse_writes() {
    let spy = Spy::default();
    let api = spy.app();
    let p = api.create("A").unwrap().data.profile.id;
    let s = Id::new_v4();
    let d = Draft {
        name: "A".into(),
        description: String::new(),
        bash: "true".into(),
        author: "Eu".into(),
        target: Target {
            destination: Destination::Distrobox,
            distros: vec![],
            arches: vec![],
            requires: vec![],
        },
    };
    api.apply(
        p,
        0,
        Change::Save {
            script: s,
            expected_head: None,
            agent: None,
            draft: d,
            selection: BoxSelection::Preferred,
        },
    )
    .unwrap();
    let plan = || approve(api.plan(p, &[s]).unwrap());
    let creation = authorize(api.plan_box(p, spec()).unwrap());
    let cancelled = api
        .execute(plan(), &AtomicBool::new(true), &mut |_| {})
        .unwrap();
    assert_eq!(cancelled.status, Status::Cancelled);
    let r = api
        .execute(plan(), &AtomicBool::new(false), &mut |e| {
            if matches!(e, Event::Started(_)) {
                assert!(api.plan(p, &[s]).is_err());
                assert_eq!(
                    api.create_box(creation.clone(), &AtomicBool::new(false))
                        .unwrap_err()
                        .kind,
                    Kind::Conflict
                );
                assert!(api.plan_box(p, spec()).is_err());
                assert!(spy.effects.lock().unwrap().is_empty());
                assert!(api.apply(p, 1, Change::RemoveScript(s)).is_err());
                spy.box_changed.store(true, SeqCst);
            }
        })
        .unwrap();
    assert_eq!(r.status, Status::Failed);
    assert!(spy.ran.lock().unwrap().is_empty());
}

#[test]
fn resolve_before_save_checks_profile_and_live_identity() {
    use Destination::*;
    let spy = Spy::default();
    let app = spy.app();
    let p = app.create("P").unwrap().data.profile.id;
    let mut b = app.boxes().unwrap().remove(0);
    assert!(app.resolve(Id::new_v4(), Direct, None).is_err());
    assert_eq!(
        app.resolve(p, Direct, None).unwrap().system.distro,
        "bazzite"
    );
    assert!(app.resolve(p, Direct, Some(&b)).is_err());
    assert!(app.resolve(p, Distrobox, None).is_err());
    assert_eq!(
        app.resolve(p, Distrobox, Some(&b)).unwrap().system.distro,
        "ubuntu"
    );
    b.running = false;
    assert!(app.resolve(p, Distrobox, Some(&b)).is_err());
    b.running = true;
    spy.box_changed.store(true, SeqCst);
    assert!(app.resolve(p, Distrobox, Some(&b)).is_err());
    b.name = "missing".into();
    assert!(app.resolve(p, Distrobox, Some(&b)).is_err());
    assert!(app.open(p).unwrap().data.scripts.is_empty());
    assert!(spy.ran.lock().unwrap().is_empty());
}

fn sample(name: &str) -> Draft {
    Draft {
        name: name.into(),
        description: String::new(),
        bash: "true".into(),
        author: "Manual".into(),
        target: Target {
            destination: Destination::Distrobox,
            distros: vec![],
            arches: vec![],
            requires: vec![],
        },
    }
}
#[test]
fn private_bindings_follow_scripts_and_never_fall_back() {
    use BoxSelection::*;
    let spy = Spy::default();
    let app = spy.app();
    let p = app.create("Perfil").unwrap().data.profile.id;
    let ids = [Id::new_v4(), Id::new_v4()];
    let boxes = app.boxes().unwrap();
    let save = |g, idx: usize, expected_head, draft, selection| {
        app.apply(
            p,
            g,
            Change::Save {
                script: ids[idx],
                expected_head,
                draft,
                selection,
                agent: None,
            },
        )
    };
    let resolve = || app.resolve_draft(p, ids[0], Destination::Distrobox, &Keep);
    assert!(
        app.resolve_draft(p, Id::nil(), Destination::Direct, &Keep)
            .is_err()
    );
    assert!(
        app.resolve_draft(p, ids[0], Destination::Direct, &Explicit(boxes[0].clone()))
            .is_err()
    );
    assert_eq!(resolve().unwrap().selected_box.as_ref(), Some(&boxes[0]));
    spy.stopped.store(true, SeqCst);
    let a = save(0, 0, None, sample("A"), Explicit(boxes[0].clone())).unwrap();
    let head = &a.data.scripts[0].head;
    assert!(resolve().is_err());
    spy.stopped.store(false, SeqCst);
    save(1, 1, None, sample("B"), Explicit(boxes[1].clone())).unwrap();
    let mut ctx = app.context(p).unwrap();
    ctx.preferred_box = Some("second".into());
    app.save_context(p, 2, Some(ctx.clone())).unwrap();
    ctx.bindings.clear();
    assert!(app.save_context(p, 3, Some(ctx)).is_err());
    let plan = app.plan(p, &ids).unwrap();
    for (step, b) in plan.steps.iter().zip(&boxes) {
        assert_eq!(step.site.selected_box.as_ref(), Some(b))
    }
    for changed in [&spy.renamed, &spy.removed] {
        changed.store(true, SeqCst);
        assert!(resolve().is_err());
        assert!(app.plan(p, &ids).is_err());
        changed.store(false, SeqCst);
    }
    spy.box_changed.store(true, SeqCst);
    assert!(resolve().is_err());
    assert!(app.plan(p, &ids).is_err());
    assert!(app.inspect(p, ids[0], &sample("A"), &Keep).is_err());
    spy.box_changed.store(false, SeqCst);
    let stale = approve(app.plan(p, &ids).unwrap());
    let change = |g, rev, sel| save(g, 0, Some(rev), sample("A"), sel);
    assert!(change(3, head.id, Keep).is_err());
    assert!(change(2, head.id, Preferred).is_err());
    assert!(change(3, Id::new_v4(), Preferred).is_err());
    let updated = change(3, head.id, Preferred).unwrap();
    assert_eq!(updated.data.scripts[0].head, *head);
    assert_eq!(resolve().unwrap().selected_box.as_ref(), Some(&boxes[1]));
    assert!(
        app.execute(stale, &AtomicBool::new(false), &mut |_| {})
            .is_err()
    );
    assert!(spy.ran.lock().unwrap().is_empty());
    change(4, head.id, Explicit(boxes[0].clone())).unwrap();
    let mut d = sample("A2");
    let head = save(5, 0, Some(head.id), d.clone(), Keep)
        .unwrap()
        .data
        .scripts[0]
        .head
        .id;
    assert_eq!(resolve().unwrap().selected_box.as_ref(), Some(&boxes[0]));
    d.target.destination = Destination::Direct;
    save(6, 0, Some(head), d, Keep).unwrap();
    assert_eq!(app.context(p).unwrap().bindings.len(), 1);
    app.apply(p, 7, Change::RemoveScript(ids[1])).unwrap();
    assert!(app.context(p).unwrap().bindings.is_empty());
    app.save_context(p, 8, None).unwrap();
    assert!(resolve().is_err());
}

#[test]
fn site_facts_are_selected_temporary_and_revalidated() {
    use Field::{SiteArch, SiteManagers, SiteOs, SiteTools, SiteVersion};
    let spy = Spy::default();
    let api = spy.app();
    let p = api.create("P").unwrap().data.profile.id;
    let site = api
        .resolve(p, Destination::Distrobox, Some(&api.boxes().unwrap()[0]))
        .unwrap();
    let collect = |fields: &[Field]| api.collect_site(p, &site, fields);
    assert!(collect(&[]).unwrap().is_empty());
    assert!(collect(&[Field::Os]).is_err());
    assert!(collect(&[SiteArch, SiteArch]).is_err());
    assert!(api.collect(&[SiteOs]).is_err());
    let direct = api.resolve(p, Destination::Direct, None).unwrap();
    assert_eq!(
        api.collect_site(p, &direct, &[SiteOs]).unwrap()[0].value,
        "bazzite"
    );
    assert_eq!(collect(&[SiteOs]).unwrap()[0].value, "ubuntu");
    *spy.tools_mode.lock().unwrap() = 1;
    let facts = collect(&[SiteOs, SiteTools, SiteArch, SiteVersion, SiteManagers]).unwrap();
    assert!(spy.collected.lock().unwrap().is_empty());
    assert_eq!(
        facts[1].value,
        "presentes=bash | ausentes=git | desconhecidos=curl,wget,tar,gzip,unzip,python3,node,npm"
    );
    assert!(
        api.save_context(
            p,
            0,
            Some(LocalContext {
                facts: facts.clone(),
                ..api.context(p).unwrap()
            })
        )
        .is_err()
    );
    let mut r = Request {
        agent: Agent {
            id: Id::new_v4(),
            name: "Local".into(),
            provider: Provider::Ollama {
                model: "local".into(),
            },
        },
        context: facts,
        goal: "objetivo".into(),
        base: None,
        preamble: Some("Orientação".into()),
    };
    let prompt = api.compose(&r).unwrap();
    assert!(prompt.text.contains("ubuntu") && prompt.text.contains("apt"));
    for private in [
        "test",
        "aaaaaaaa",
        "/usr/",
        "bazzite",
        &r.context[0].detected_utc.unwrap().to_string(),
    ] {
        assert!(!prompt.text.contains(private))
    }
    assert!(api.generate(&prompt, &AtomicBool::new(false)).is_err());
    r.context[1].value.push_str(",bash");
    assert!(api.compose(&r).is_err());
    r.context.remove(1);
    r.context[0].value = "/etc/token".into();
    assert!(api.compose(&r).is_err());
    r.preamble = None;
    assert!(!api.compose(&r).unwrap().text.contains("token"));
    for mode in [2, 3, 4] {
        *spy.tools_mode.lock().unwrap() = mode;
        assert!(collect(&[SiteTools]).is_err())
    }
}
fn spec() -> BoxSpec {
    BoxSpec {
        name: "nova".into(),
        runtime: "podman".into(),
        image: format!("quay.io/example/base@sha256:{}", "a".repeat(64)),
    }
}
fn authorize(plan: BoxPlan) -> BoxConsent {
    BoxConsent {
        plan: plan.id,
        digest: plan.digest,
    }
}
#[test]
fn invalid_oci_repository_revokes_previous_review() {
    let spy = Spy::default();
    let api = spy.app();
    let profile = api.create("P").unwrap().data.profile.id;
    let image = |path: &str| BoxSpec {
        image: spec().image.replace("quay.io/example/base", path),
        ..spec()
    };
    for path in [
        "quay.io/a..b/base",
        "quay.io/a/b___c",
        "quay.io/a/b.-c",
        "quay.io/a/b_-c",
        "quay.io/a/b._c",
        "qu_ay.io/example/base",
        "quay.io/example/base:latest",
    ] {
        let valid = image("quay.io/a.b/c_d__e---f");
        let consent = authorize(api.plan_box(profile, valid).unwrap());
        assert_eq!(
            api.plan_box(profile, image(path)).unwrap_err().kind,
            Kind::Invalid
        );
        assert_eq!(
            api.create_box(consent, &AtomicBool::new(false))
                .unwrap_err()
                .kind,
            Kind::Conflict
        );
    }
    assert!(spy.effects.lock().unwrap().is_empty());
}
#[test]
fn changing_image_digest_revokes_only_the_superseded_review() {
    let spy = Spy::default();
    let api = spy.app();
    let profile = api.create("P").unwrap().data.profile.id;
    let old = authorize(api.plan_box(profile, spec()).unwrap());
    let changed = BoxSpec {
        image: format!("quay.io/example/base@sha256:{}", "b".repeat(64)),
        ..spec()
    };
    let current = api.plan_box(profile, changed.clone()).unwrap();
    assert_eq!(current.spec, changed);

    let cancel = AtomicBool::new(false);
    assert_eq!(
        api.create_box(old.clone(), &cancel).unwrap_err().kind,
        Kind::Conflict
    );
    // Um descarte tardio de D11 não deve revogar a nova prévia.
    api.discard_box_plan(profile, old.plan).unwrap();
    assert!(!api.create_box(authorize(current), &cancel).unwrap().running);
    assert_eq!(*spy.effects.lock().unwrap(), [changed]);
}
#[test]
fn box_consent_is_separate_consumed_and_revocable() {
    let spy = Spy::default();
    let api = spy.app();
    let p = api.create("P").unwrap().data.profile.id;
    let plan = || authorize(api.plan_box(p, spec()).unwrap());
    let create = |c| api.create_box(c, &AtomicBool::new(false));
    assert!(api.plan_box(Id::new_v4(), spec()).is_err());
    for (name, image) in [
        ("bad;name", spec().image),
        ("ok", "repo:latest".into()),
        ("ok", "r.s/i@sha256:ff".into()),
    ] {
        assert!(
            api.plan_box(
                p,
                BoxSpec {
                    name: name.into(),
                    image,
                    ..spec()
                }
            )
            .is_err()
        );
    }
    let old = plan();
    let next = plan();
    api.discard_box_plan(p, old.plan).unwrap();
    api.discard_box_plan(Id::new_v4(), next.plan).unwrap();
    assert!(create(old).is_err());
    for _ in 0..2 {
        api.discard_box_plan(p, next.plan).unwrap()
    }
    assert!(create(next).is_err());
    let c = plan();
    assert!(
        create(BoxConsent {
            digest: String::new(),
            ..c.clone()
        })
        .is_err()
    );
    assert!(create(c).is_err());
    let c = plan();
    spy.absent.store(true, SeqCst);
    assert!(create(c).is_err());
    let c = plan();
    assert_eq!(
        api.create_box(c.clone(), &AtomicBool::new(true))
            .unwrap_err()
            .kind,
        Kind::Cancelled
    );
    assert!(create(c).is_err());
    let c = plan();
    api.save_context(p, 0, None).unwrap();
    assert!(create(c).is_err());
    assert!(spy.effects.lock().unwrap().is_empty());
    let fail = api
        .plan_box(
            p,
            BoxSpec {
                name: "falha".into(),
                ..spec()
            },
        )
        .unwrap();
    assert!(create(authorize(fail)).is_err());
    let c = plan();
    let (tx, rx) = std::sync::mpsc::sync_channel(0);
    *spy.during_create.lock().unwrap() = Some(tx);
    std::thread::scope(|s| {
        let worker = s.spawn(|| create(c.clone()));
        rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        let blocked = api.plan_box(p, spec()).is_err()
            && api.plan(p, &[Id::nil()]).unwrap_err().kind == Kind::Conflict;
        rx.recv().unwrap();
        assert!(blocked);
        assert!(!worker.join().unwrap().unwrap().running);
    });
    assert!(create(c).is_err());
    assert_eq!(
        *spy.effects.lock().unwrap(),
        [
            BoxSpec {
                name: "falha".into(),
                ..spec()
            },
            spec()
        ]
    );
    assert!(spy.ran.lock().unwrap().is_empty());
    assert_eq!(api.open(p).unwrap().generation, 1);
}

fn discovery_fixture() -> (Spy, Id, FlatpakRef) {
    let spy = Spy::default();
    let profile = spy.app().create("Discovery").unwrap().data.profile.id;
    let remote = UserRemote {
        name: "flathub".into(),
        fingerprint: "a".repeat(64),
    };
    let package = FlatpakRef {
        remote: remote.clone(),
        app_id: "org.example.Editor".into(),
        arch: "x86_64".into(),
        branch: "stable".into(),
    };
    let entry = AppEntry {
        key: "editor".into(),
        name: "  <b>Editor</b>  ".into(),
        aliases: vec!["   Edit\n\t app ".into()],
        summary: "Normal\u{202e} text".into(),
        maintainer: None,
        version: None,
        source: "flathub".into(),
        related: vec!["alternative".into()],
        package: Some(package.clone()),
    };
    let alternative = AppEntry {
        key: "alternative".into(),
        name: "Alternative".into(),
        package: Some(FlatpakRef {
            app_id: "org.example.Alternative".into(),
            ..package.clone()
        }),
        related: vec![],
        ..entry.clone()
    };
    *spy.discovery.lock().unwrap() = Some(AppCatalog {
        entries: vec![entry, alternative],
        remotes: vec![remote],
        updated_utc: None,
        state: CatalogState::Ready,
    });
    (spy, profile, package)
}

#[test]
fn discovery_flows_keep_profile_unchanged_and_image_can_reach_review() {
    let (spy, profile, package) = discovery_fixture();
    let app = spy.app();
    let cancel = AtomicBool::new(false);
    let before = app.open(profile).unwrap();
    let apps = app.apps(profile, CatalogMode::Local, &cancel).unwrap();
    assert_eq!(apps.entries[0].name, "‹b›Editor‹/b›");
    assert_eq!(apps.entries[0].summary, "Normal text");
    assert_eq!(apps.entries[0].aliases, ["Edit app"]);
    assert_eq!(apps.entries[0].related, [apps.entries[1].key.as_str()]);
    assert_ne!(apps.entries[0].package, apps.entries[1].package);
    let draft = app.prepare_flatpak(profile, &package, &cancel).unwrap();
    assert!(
        draft
            .bash
            .contains("remote='flathub' ref='app/org.example.Editor/x86_64/stable'")
    );
    assert_eq!(draft.target.arches, ["x86_64"]);
    assert_eq!(draft.target.destination, Destination::Direct);
    let reference = "docker.io/library/ubuntu:24.04";
    let verified = app.verify_image(profile, reference, &cancel).unwrap();
    assert_eq!(verified.requested, reference);
    assert_eq!(verified.arch, "x86_64");
    let plan = app
        .plan_box(
            profile,
            BoxSpec {
                name: "nova".into(),
                image: verified.pinned.clone(),
                runtime: "podman".into(),
            },
        )
        .unwrap();
    assert_eq!(plan.spec.image, verified.pinned);
    assert_eq!(app.open(profile).unwrap(), before);
    assert_eq!(
        *spy.discovery_calls.lock().unwrap(),
        ["local", "flatpak", "image"]
    );
    assert!(spy.effects.lock().unwrap().is_empty());
    assert!(spy.ran.lock().unwrap().is_empty());
}

#[test]
fn discovery_rejects_invalid_adapter_data_and_unsafe_selection() {
    let (spy, profile, mut package) = discovery_fixture();
    let app = spy.app();
    let cancel = AtomicBool::new(false);
    for (key, related) in [
        ("editor", "editor"),
        ("alternative", "missing"),
        ("alternative", "editor"),
    ] {
        let mut catalog = spy.discovery.lock().unwrap();
        let entries = &mut catalog.as_mut().unwrap().entries;
        entries[1].key = key.into();
        entries[0].related = vec![related.into()];
        drop(catalog);
        assert_eq!(
            app.apps(profile, CatalogMode::Refresh, &cancel)
                .unwrap_err()
                .kind,
            Kind::Invalid
        );
    }
    package.app_id = "org.OnlyTwo".into();
    assert_eq!(
        app.prepare_flatpak(profile, &package, &cancel)
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
    package.app_id = "org.example.Editor".into();
    package.remote.name = "remote.flatpak".into();
    assert_eq!(
        app.prepare_flatpak(profile, &package, &cancel)
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
    assert_eq!(*spy.discovery_calls.lock().unwrap(), ["refresh"; 3]);
    for invalid in [
        "docker.io/library/../ubuntu:24.04",
        "docker.io/library/ubuntu:v+2",
    ] {
        assert_eq!(
            app.verify_image(profile, invalid, &cancel)
                .unwrap_err()
                .kind,
            Kind::Invalid
        );
    }
    assert_eq!(*spy.discovery_calls.lock().unwrap(), ["refresh"; 3]);
    spy.bad_image.store(true, SeqCst);
    assert_eq!(
        app.verify_image(profile, "docker.io/library/ubuntu:24.04", &cancel)
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
}

#[test]
fn discovery_blocks_unscoped_requests_and_drops_late_results() {
    let (spy, profile, package) = discovery_fixture();
    let app = spy.app();
    let cancel = AtomicBool::new(false);
    let reference = "docker.io/library/ubuntu:24.04";
    let other = Id::new_v4();
    assert!(app.apps(other, CatalogMode::Refresh, &cancel).is_err());
    assert!(app.prepare_flatpak(other, &package, &cancel).is_err());
    assert!(app.verify_image(other, reference, &cancel).is_err());
    assert!(spy.discovery_calls.lock().unwrap().is_empty());
    for changed in [true, false] {
        let (tx, rx) = std::sync::mpsc::sync_channel(0);
        *spy.during_apps.lock().unwrap() = Some(tx);
        std::thread::scope(|scope| {
            let result = scope.spawn(|| {
                app.apps(profile, CatalogMode::Refresh, &cancel)
                    .unwrap_err()
                    .kind
            });
            rx.recv().unwrap();
            if changed {
                let generation = app.open(profile).unwrap().generation;
                app.save_context(profile, generation, None).unwrap();
            } else {
                cancel.store(true, SeqCst);
            }
            rx.recv().unwrap();
            assert_eq!(
                result.join().unwrap(),
                if changed {
                    Kind::Conflict
                } else {
                    Kind::Cancelled
                }
            );
        });
    }
}

#[test]
fn discovery_preserves_catalog_states_and_rejects_unverified_flatpak_origins() {
    let (spy, profile, mut package) = discovery_fixture();
    let app = spy.app();
    let cancel = AtomicBool::new(false);
    for state in [
        CatalogState::Ready,
        CatalogState::NoFlatpak,
        CatalogState::NoUserRemote,
        CatalogState::NoMetadata,
        CatalogState::Offline,
    ] {
        let catalog = AppCatalog {
            entries: vec![],
            remotes: vec![],
            updated_utc: None,
            state,
        };
        *spy.discovery.lock().unwrap() = Some(catalog.clone());
        assert_eq!(
            app.apps(profile, CatalogMode::Local, &cancel).unwrap(),
            catalog
        );
    }

    spy.nested.store(true, SeqCst);
    assert_eq!(
        app.prepare_flatpak(profile, &package, &cancel)
            .unwrap_err()
            .kind,
        Kind::Incompatible
    );
    spy.nested.store(false, SeqCst);
    package.remote.fingerprint = "b".repeat(64);
    assert_eq!(
        app.prepare_flatpak(profile, &package, &cancel)
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
    assert_eq!(
        *spy.discovery_calls.lock().unwrap(),
        ["local", "local", "local", "local", "local", "flatpak"]
    );
}

#[test]
fn discovery_rejects_catalogs_with_ambiguous_sources_and_packages() {
    let (spy, profile, _) = discovery_fixture();
    let app = spy.app();
    let original = app.open(profile).unwrap();
    let catalog = spy.discovery.lock().unwrap().clone().unwrap();
    let mut duplicate_source = catalog.clone();
    duplicate_source.remotes.push(catalog.remotes[0].clone());
    let mut missing_label = catalog.clone();
    missing_label.entries[0].name.clear();
    let mut duplicate_package = catalog.clone();
    duplicate_package.entries[1].package = catalog.entries[0].package.clone();
    for invalid in [duplicate_source, missing_label, duplicate_package] {
        *spy.discovery.lock().unwrap() = Some(invalid);
        let err = app
            .apps(profile, CatalogMode::Local, &AtomicBool::new(false))
            .unwrap_err();
        assert_eq!(err.kind, Kind::Invalid);
    }
    assert_eq!(app.open(profile).unwrap(), original);
}

#[test]
fn discovery_skips_untrusted_catalog_states_without_modifying_the_library() {
    let (spy, profile, _) = discovery_fixture();
    let app = spy.app();
    let cancel = AtomicBool::new(false);
    let before = app.open(profile).unwrap();
    let catalog = spy.discovery.lock().unwrap().clone().unwrap();
    for state in [
        CatalogState::NoFlatpak,
        CatalogState::NoUserRemote,
        CatalogState::NoMetadata,
    ] {
        *spy.discovery.lock().unwrap() = Some(AppCatalog {
            state,
            ..catalog.clone()
        });
        let error = app.apps(profile, CatalogMode::Local, &cancel).unwrap_err();
        assert_eq!(error.kind, Kind::Invalid);
        assert!(error.message.contains("Estado inconsistente"));
    }
    let mut offline = AppCatalog {
        state: CatalogState::Offline,
        ..catalog
    };
    offline.entries[0].summary = "Editor & compilador".into();
    *spy.discovery.lock().unwrap() = Some(offline);
    let available = app.apps(profile, CatalogMode::Local, &cancel).unwrap();
    assert_eq!(available.state, CatalogState::Offline);
    assert_eq!(available.entries[0].summary, "Editor ＆ compilador");
    assert_eq!(app.open(profile).unwrap(), before);
    assert!(spy.ran.lock().unwrap().is_empty());
}

#[test]
fn individual_lifecycle_binds_capabilities_requirements_and_consent_to_revision() {
    let spy = Spy::default();
    let app = spy.app();
    let profile = app.create("Operações").unwrap().data.profile.id;
    let script = Id::new_v4();
    let draft = Draft {
        name: "Exemplo".into(),
        description: String::new(),
        author: "Manual".into(),
        bash: "printf '%s' '--check --uninstall'".into(),
        target: Target {
            destination: Destination::Distrobox,
            distros: vec!["ubuntu".into()],
            arches: vec!["x86_64".into()],
            requires: vec!["curl".into()],
        },
    };
    let save = |generation, expected_head, draft| {
        app.apply(
            profile,
            generation,
            Change::Save {
                script,
                expected_head,
                draft,
                agent: None,
                selection: BoxSelection::Preferred,
            },
        )
        .unwrap()
    };
    let revision = save(0, None, draft.clone()).data.scripts.remove(0).head;
    let request = |operation| OperationRequest {
        script,
        expected_revision: revision.id,
        operation,
    };
    let plan = |operation| app.plan_operation(profile, request(operation));
    let run = |consent| app.execute(consent, &AtomicBool::new(false), &mut |_| {});
    let capabilities = || app.capabilities(profile, script, revision.id).unwrap();
    let legacy = capabilities();
    assert_eq!(legacy.declaration.capabilities, ScriptCapabilities::Legacy);
    assert!(!legacy.locally_confirmed);
    assert_eq!(
        plan(Operation::Install).unwrap().steps[0].invocation,
        Invocation::NoArguments
    );
    assert_eq!(plan(Operation::Check).unwrap_err().kind, Kind::Unavailable);
    assert_eq!(
        app.inspect(profile, script, &draft, &BoxSelection::Keep)
            .unwrap()
            .blockers,
        ["curl"]
    );
    assert!(spy.ran.lock().unwrap().is_empty());

    let declare = |generation, declaration| {
        app.declare_capabilities(profile, generation, script, declaration)
    };
    let confirm = |generation, declaration| {
        app.confirm_capabilities(profile, generation, script, declaration)
    };
    let check_only = CapabilityDeclaration {
        capabilities: ScriptCapabilities::FlagsV1 {
            check: true,
            uninstall: false,
        },
        ..legacy.declaration
    };
    let both = CapabilityDeclaration {
        capabilities: ScriptCapabilities::FlagsV1 {
            check: true,
            uninstall: true,
        },
        ..check_only.clone()
    };
    assert!(confirm(1, check_only.clone()).is_err());
    assert!(
        declare(
            1,
            CapabilityDeclaration {
                sha256: "0".repeat(64),
                ..check_only.clone()
            }
        )
        .is_err()
    );
    assert_eq!(declare(1, check_only.clone()).unwrap().generation, 2);
    assert_eq!(plan(Operation::Check).unwrap_err().kind, Kind::Unavailable);
    assert!(confirm(1, check_only.clone()).is_err());
    assert!(confirm(2, both.clone()).is_err());
    let pending = approve(plan(Operation::Install).unwrap());
    assert_eq!(confirm(2, check_only).unwrap().generation, 3);
    assert!(run(pending).is_err());
    assert!(plan(Operation::Uninstall).is_err());

    let p = plan(Operation::Install).unwrap();
    assert_eq!(p.steps[0].invocation, Invocation::Install);
    assert_eq!(p.steps[0].check.blockers, ["curl"]);
    let install_digest = p.digest.clone();
    assert!(run(approve(p)).is_err());
    assert_eq!(
        app.plan(profile, &[script, script]).unwrap().steps[0].invocation,
        Invocation::NoArguments
    );
    let check = plan(Operation::Check).unwrap();
    assert!(check.steps[0].check.blockers.is_empty());
    assert!(check.steps[0].check.warnings[0].contains("curl"));
    let digest = |mut p: Plan| {
        p.digest.clear();
        hash(&serde_json::to_vec(&p).unwrap())
    };
    assert_eq!(digest(check.clone()), check.digest);
    let mut altered = check.clone();
    altered.steps[0].operation = Operation::Uninstall;
    assert_ne!(digest(altered), check.digest);
    let mut altered = check.clone();
    altered.steps[0].invocation = Invocation::Uninstall;
    assert_ne!(digest(altered), check.digest);
    assert!(
        run(Consent {
            plan: check.id,
            digest: install_digest,
        })
        .is_err()
    );
    assert!(run(approve(check)).is_err());
    let consent = approve(plan(Operation::Check).unwrap());
    let result = run(consent.clone()).unwrap().results.remove(0);
    assert_eq!(result.operation, Operation::Check);
    assert_eq!(result.invocation, Invocation::Check);
    assert!(run(consent).is_err());

    assert_eq!(declare(3, both.clone()).unwrap().generation, 4);
    assert!(!capabilities().locally_confirmed);
    assert_eq!(confirm(4, both.clone()).unwrap().generation, 5);
    let stale = approve(plan(Operation::Uninstall).unwrap());
    spy.box_changed.store(true, SeqCst);
    assert!(run(stale).is_err());
    let interrupted = app
        .execute(
            approve(plan(Operation::Uninstall).unwrap()),
            &AtomicBool::new(false),
            &mut |event| {
                if matches!(event, Event::Started(_)) {
                    spy.box_changed.store(false, SeqCst);
                }
            },
        )
        .unwrap();
    assert_eq!(interrupted.status, Status::Failed);
    assert_eq!(interrupted.results[0].invocation, Invocation::Uninstall);
    let result = run(approve(plan(Operation::Uninstall).unwrap()))
        .unwrap()
        .results
        .remove(0);
    assert_eq!(result.operation, Operation::Uninstall);
    assert_eq!(result.invocation, Invocation::Uninstall);
    assert_eq!(*spy.ran.lock().unwrap(), [Destination::Distrobox; 2]);

    let stale = approve(plan(Operation::Uninstall).unwrap());
    let edited = save(
        5,
        Some(revision.id),
        Draft {
            bash: "true".into(),
            target: Target {
                destination: Destination::Direct,
                ..draft.target
            },
            ..draft
        },
    )
    .data
    .scripts
    .remove(0)
    .head;
    assert!(run(stale).is_err());
    assert_eq!(plan(Operation::Install).unwrap_err().kind, Kind::Conflict);
    assert_eq!(confirm(6, both).unwrap_err().kind, Kind::Conflict);
    assert_eq!(
        app.capabilities(profile, script, edited.id)
            .unwrap()
            .declaration
            .capabilities,
        ScriptCapabilities::Legacy
    );
    assert_eq!(
        app.plan_operation(
            profile,
            OperationRequest {
                expected_revision: edited.id,
                ..request(Operation::Uninstall)
            }
        )
        .unwrap_err()
        .kind,
        Kind::Unavailable
    );
}
