use super::*;
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering::SeqCst},
};

#[derive(Default, Clone)]
struct Spy {
    catalog: Arc<Mutex<Option<Snapshot>>>,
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
        Ok(Some(LocalContext {
            preferred_box: Some("test".into()),
            ..catalog::defaults()
        }))
    }
    fn set_context(&self, p: Id, g: u64, _: Option<&LocalContext>) -> Result<Snapshot> {
        self.save(Write {
            data: self.load(p)?.data,
            expected_generation: g,
            revision: None,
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
        Ok(vec![BoxInfo {
            name: "test".into(),
            runtime: "podman".into(),
            container_id: self.box_changed.load(SeqCst).to_string(),
            running: true,
        }])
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
        },
    )
    .unwrap();
    let plan = || approve(api.plan(p, &[s]).unwrap());
    let cancelled = api
        .execute(plan(), &AtomicBool::new(true), &mut |_| {})
        .unwrap();
    assert_eq!(cancelled.status, Status::Cancelled);
    let r = api
        .execute(plan(), &AtomicBool::new(false), &mut |e| {
            if matches!(e, Event::Started(_)) {
                assert!(api.plan(p, &[s]).is_err());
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
