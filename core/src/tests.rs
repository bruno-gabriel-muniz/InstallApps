use super::*;
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering::SeqCst},
};

#[derive(Default, Clone)]
struct Spy {
    catalog: Arc<Mutex<Option<Snapshot>>>,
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
    fn detect(&self) -> Result<Host> {
        Ok(Host {
            distro: "bazzite".into(),
            version: "42".into(),
            arch: "x86_64".into(),
            managers: vec!["flatpak".into()],
            immutable: true,
            container: false,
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
