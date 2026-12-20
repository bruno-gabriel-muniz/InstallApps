use installapps_core::contracts::*;
use installapps_infra::connect;
use proptest::prelude::{ProptestConfig, prop_assert_eq, prop_assert_ne, proptest};
use std::{
    fs,
    sync::atomic::{AtomicBool, Ordering},
};

fn draft(name: &str, code: &str) -> Draft {
    Draft {
        name: name.into(),
        description: "Teste".into(),
        bash: code.into(),
        author: "Eu".into(),
        target: Target {
            destination: Destination::Direct,
            distros: vec![],
            arches: vec![],
            requires: vec![],
        },
    }
}
fn save(id: Id, draft: Draft) -> Change {
    Change::Save {
        script: id,
        expected_head: None,
        draft,
        agent: None,
        selection: BoxSelection::Preferred,
    }
}
fn consent(p: Plan) -> Consent {
    Consent {
        plan: p.id,
        digest: p.digest,
    }
}
#[test]
fn capabilities_round_trip_preserves_bash_and_requires_local_confirmation() {
    let dir = tempfile::tempdir().unwrap();
    let app = connect(dir.path()).unwrap();
    let profile = app.create("Origem").unwrap().data.profile.id;
    let script = Id::new_v4();
    let content = draft(
        "Exemplo",
        "if [[ $# == 0 ]]; then exit 41; fi\nprintf '%s/%s\\n' \"$#\" \"$1\"\n",
    );
    assert!(
        app.inspect(profile, script, &content, &BoxSelection::Preferred)
            .unwrap()
            .blockers
            .is_empty()
    );
    assert!(app.history(profile).unwrap().is_empty());
    let revision = app
        .apply(profile, 0, save(script, content.clone()))
        .unwrap()
        .data
        .scripts
        .remove(0)
        .head;
    let declaration = CapabilityDeclaration {
        revision: revision.id,
        sha256: revision.sha256.clone(),
        capabilities: ScriptCapabilities::FlagsV1 {
            check: true,
            uninstall: true,
        },
    };
    assert_eq!(
        app.declare_capabilities(profile, 1, script, declaration.clone())
            .unwrap()
            .generation,
        2
    );
    assert_eq!(
        app.confirm_capabilities(profile, 2, script, declaration.clone())
            .unwrap()
            .generation,
        3
    );
    drop(app);
    let app = connect(dir.path()).unwrap();
    assert_eq!(
        app.capabilities(profile, script, revision.id).unwrap(),
        RevisionCapabilities {
            declaration: declaration.clone(),
            locally_confirmed: true,
        }
    );
    let request = OperationRequest {
        script,
        expected_revision: revision.id,
        operation: Operation::Check,
    };
    let plan = app.plan_operation(profile, request).unwrap();
    let run = app
        .execute(consent(plan), &AtomicBool::new(false), &mut |_| {})
        .unwrap();
    let outcome = &run.results[0];
    assert_eq!(outcome.status, Status::Succeeded);
    assert_eq!(outcome.operation, Operation::Check);
    assert_eq!(outcome.invocation, Invocation::Check);
    assert!(outcome.log.contains("1/--check\n"));
    let path = dir.path().join("profile.installapps.json");
    app.export(profile, &path).unwrap();
    let raw = fs::read_to_string(&path).unwrap();
    let document: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(document["schema_version"], 2);
    assert_eq!(
        document["scripts"][0]["versions"][0]["capabilities"],
        serde_json::to_value(&declaration).unwrap(),
    );
    assert!(!raw.contains("locally_confirmed"));
    let copy = app
        .import(&path, &app.preview(&path).unwrap().sha256, "Cópia")
        .unwrap()
        .data;
    let copied = &copy.scripts[0];
    assert_ne!(copied.id, script);
    assert_ne!(copied.head.id, revision.id);
    assert_eq!(copied.head.content, content);
    let copy_profile = copy.profile.id;
    assert_eq!(
        app.capabilities(copy_profile, copied.id, copied.head.id)
            .unwrap(),
        RevisionCapabilities {
            declaration: CapabilityDeclaration {
                revision: copied.head.id,
                ..declaration
            },
            locally_confirmed: false,
        }
    );
    assert!(
        app.plan_operation(
            copy_profile,
            OperationRequest {
                script: copied.id,
                expected_revision: copied.head.id,
                operation: Operation::Check,
            }
        )
        .is_err()
    );
    drop(app);
    let app = connect(dir.path()).unwrap();
    assert_eq!(app.history(profile).unwrap(), [run]);
    assert!(app.history(copy_profile).unwrap().is_empty());
}
#[test]
fn offline() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let app = connect(root).unwrap();
    let p = app.create("Bruno").unwrap().data.profile.id;
    assert!(app.create("BRUNO").is_err());
    let a = Agent {
        id: Id::new_v4(),
        name: "Meu chat".into(),
        provider: Provider::Manual,
    };
    app.probe(&a).unwrap();
    app.apply(p, 0, Change::PutAgent(a.clone())).unwrap();
    let s = Id::new_v4();
    assert!(
        app.apply(p, 1, save(s, draft("Exemplo", "if then")))
            .is_err()
    );
    let body = "printf '%s\\n' 'Exemplo concluído'\n";
    let original = draft("Exemplo", body);
    let r = app
        .apply(p, 1, save(s, original.clone()))
        .unwrap()
        .data
        .scripts
        .remove(0)
        .head;
    assert!(app.apply(p, 2, save(s, original.clone())).is_err());
    let assigned = app
        .apply(
            p,
            2,
            Change::Assign {
                script: s,
                agent: Some(a.id),
            },
        )
        .unwrap();
    assert_eq!(assigned.data.scripts[0].head, r);
    let g = Group {
        id: Id::new_v4(),
        name: "Essenciais".into(),
        scripts: vec![s],
    };
    app.apply(p, 3, Change::PutGroup(g.clone())).unwrap();
    let mut c = app.context(p).unwrap();
    assert_eq!(c.strategy, Strategy::PreferDistrobox);
    c.preferences = "SENTINELA".into();
    app.save_context(p, 4, Some(c)).unwrap();
    let plan = app.plan(p, &[s, s]).unwrap();
    assert_eq!(plan.steps.len(), 1);
    assert!(app.history(p).unwrap().is_empty());
    let run = app
        .execute(consent(plan), &AtomicBool::new(false), &mut |_| {})
        .unwrap();
    assert_eq!(run.status, Status::Succeeded, "{run:?}");
    assert!(run.results[0].log.contains("Exemplo concluído"));
    let path = root.join("bruno.installapps.json");
    app.export(p, &path).unwrap();
    let raw = fs::read_to_string(&path).unwrap();
    assert!(!raw.contains("SENTINELA") && !raw.contains(&r.commit));
    let prev = app.preview(&path).unwrap();
    fs::write(&path, format!("{raw}\n")).unwrap();
    assert!(app.import(&path, &prev.sha256, "Cópia").is_err());
    for bad in [
        raw.replace(&r.sha256, "0"),
        raw.replace(&s.to_string(), "referência"),
        raw.replace("\"schema_version\": 2", "\"schema_version\": 3"),
    ] {
        fs::write(&path, bad).unwrap();
        assert!(app.preview(&path).is_err())
    }
    fs::write(&path, raw).unwrap();
    let copy = app.import(&path, &prev.sha256, "Cópia").unwrap().data;
    let id = copy.profile.id;
    assert_ne!(p, id);
    assert_eq!(copy.scripts[0].head.content, original);
    assert_eq!(copy.groups[0].scripts, [copy.scripts[0].id]);
    assert!(app.history(id).unwrap().is_empty() && app.context(id).unwrap().preferences.is_empty());
    assert!(app.versions(id, s).is_err());
    app.apply(id, 0, Change::RemoveAgent(copy.agents[0].id))
        .unwrap();
    assert!(app.open(id).unwrap().data.scripts[0].agent.is_none());
    let new = app
        .apply(
            p,
            5,
            Change::Save {
                script: s,
                expected_head: Some(r.id),
                draft: draft("Exemplo", "false"),
                agent: None,
                selection: BoxSelection::Preferred,
            },
        )
        .unwrap();
    app.apply(
        p,
        6,
        Change::Save {
            script: s,
            expected_head: Some(new.data.scripts[0].head.id),
            draft: original,
            agent: None,
            selection: BoxSelection::Preferred,
        },
    )
    .unwrap();
    let archived = app.apply(p, 7, Change::RemoveScript(s)).unwrap();
    assert!(archived.data.groups[0].scripts.is_empty());
    drop(app);
    let app = connect(root).unwrap();
    assert_eq!(app.history(p).unwrap()[0], run);
    assert!(app.open(p).unwrap().data.scripts.is_empty());
    assert_eq!(run.results[0].script, s);
    assert_eq!(run.results[0].revision, r.id);
    assert!(app.plan(p, &[s]).is_err());
    assert_eq!(app.versions(p, s).unwrap().len(), 3);
    assert_eq!(app.context(p).unwrap().preferences, "SENTINELA");
}

#[test]
fn archived_script_cannot_be_reused_as_a_draft() {
    let dir = tempfile::tempdir().unwrap();
    let api = connect(dir.path()).unwrap();
    let p = api.create("local").unwrap().data.profile.id;
    let id = Id::new_v4();
    api.apply(p, 0, save(id, draft("bound", "true"))).unwrap();
    api.apply(p, 1, Change::RemoveScript(id)).unwrap();
    assert!(
        api.resolve_draft(p, id, Destination::Direct, &BoxSelection::Keep)
            .is_err()
    );
}
#[test]
fn failure_cancel_and_limit() {
    let dir = tempfile::tempdir().unwrap();
    let app = connect(dir.path()).unwrap();
    let p = app.create("A").unwrap().data.profile.id;
    let mut ids = vec![];
    for (i, body) in [
        "printf '\\033[31merr\\033[0m' >&2; printf '%300000s' x",
        "exit 3",
        "echo cancel; sleep 40",
    ]
    .iter()
    .enumerate()
    {
        let s = Id::new_v4();
        app.apply(p, i as u64, save(s, draft(&i.to_string(), body)))
            .unwrap();
        ids.push(s);
    }
    let cancel = AtomicBool::new(false);
    let run = app
        .execute(consent(app.plan(p, &ids).unwrap()), &cancel, &mut |_| {})
        .unwrap();
    assert_eq!(run.status, Status::Failed);
    assert_eq!(run.results[1].code, Some(3));
    assert_eq!(run.results[2].status, Status::Skipped);
    let log = &run.results[0].log;
    assert!(log.len() <= 262144 && log.contains("truncada") && !log.contains('\x1b'));
    let r = app
        .execute(
            consent(app.plan(p, &ids[2..]).unwrap()),
            &cancel,
            &mut |e| {
                if matches!(e, Event::Output { .. }) {
                    cancel.store(true, Ordering::Release)
                }
            },
        )
        .unwrap();
    assert_eq!(r.status, Status::Cancelled);
}
proptest! {
 #![proptest_config(ProptestConfig::with_cases(8))]
 #[test]
 fn independent_copy(n in "[a-z]{1,15}"){
 let dir=tempfile::tempdir().unwrap();
 let app=connect(dir.path()).unwrap();
 let p=app.create("A").unwrap().data.profile.id;
 let s=Id::new_v4();let d=draft(&n,"printf ok");
 app.apply(p,0,save(s,d.clone())).unwrap();
 let path=dir.path().join("a.installapps.json");app.export(p,&path).unwrap();
 let copy=app.import(&path,&app.preview(&path).unwrap().sha256,"B").unwrap();
 prop_assert_ne!(copy.data.scripts[0].id,s);
 prop_assert_eq!(&copy.data.scripts[0].head.content,&d);
 }
}

#[test]
fn validation_and_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let api = connect(dir.path()).unwrap();
    let snap = api.create("A").unwrap();
    let p = snap.data.profile.id;
    api.apply(p, 0, Change::Rename("B".into())).unwrap();
    assert!(api.apply(p, 0, Change::Rename("C".into())).is_err());
    let mut settings = snap.data.settings;
    settings.timeout_secs = 9;
    assert!(
        api.apply(p, 1, Change::Preferences(settings.clone()))
            .is_err()
    );
    settings.timeout_secs = 10;
    settings.theme = Theme::Paper;
    api.apply(p, 1, Change::Preferences(settings)).unwrap();
    let group = Group {
        id: Id::new_v4(),
        name: "G".into(),
        scripts: vec![],
    };
    api.apply(p, 2, Change::PutGroup(group.clone())).unwrap();
    api.apply(p, 3, Change::RemoveGroup(group.id)).unwrap();
    let mut d = draft("A", "true");
    let script = Id::new_v4();
    d.target.requires = vec!["no-such-command".into()];
    d.target.destination = Destination::Distrobox;
    api.apply(p, 4, save(script, d.clone())).unwrap();
    assert!(api.plan(p, &[script]).is_err());
    let base = api.versions(p, script).unwrap().remove(0);
    let agent = Agent {
        id: Id::new_v4(),
        name: "Local".into(),
        provider: Provider::Ollama {
            model: "model".into(),
        },
    };
    let request = Request {
        agent: agent.clone(),
        goal: "Corrija".into(),
        base: Some(base.clone()),
        preamble: Some("...".into()),
        context: vec![Fact {
            field: Field::Destination,
            value: "Distrobox".into(),
            detected_utc: None,
        }],
    };
    let prompt = api.compose(&request).unwrap();
    assert!(prompt.text.contains("true"));
    assert_eq!(
        api.generate(&prompt, &AtomicBool::new(false))
            .unwrap_err()
            .kind,
        Kind::Invalid
    );
    assert_eq!(
        api.parse("Qual ambiente?").unwrap().explanation,
        "Qual ambiente?"
    );
    api.apply(p, 5, Change::PutAgent(agent)).unwrap();
    let edit = |head, draft| Change::Save {
        script,
        expected_head: Some(head),
        draft,
        agent: None,
        selection: BoxSelection::Preferred,
    };
    assert!(api.apply(p, 6, edit(base.id, d.clone())).is_err());
    d.target.destination = Destination::Direct;
    assert!(api.apply(p, 6, edit(Id::new_v4(), d.clone())).is_err());
    api.apply(p, 6, edit(base.id, d)).unwrap();
    let plan = api.plan(p, &[script]).unwrap();
    assert!(!plan.steps[0].check.blockers.is_empty());
    assert!(
        api.execute(consent(plan), &AtomicBool::new(false), &mut |_| {})
            .is_err()
    );
    assert!(api.history(p).unwrap().is_empty());
    let mut c = api.context(p).unwrap();
    c.facts = api.collect(&[Field::Arch]).unwrap();
    api.save_context(p, 7, Some(c)).unwrap();
    assert!(api.save_context(p, 7, None).is_err());
    api.save_context(p, 8, None).unwrap();
    assert!(api.context(p).unwrap().facts.is_empty());
}

#[test]
fn script_descriptor_cannot_be_changed_during_execution() {
    let dir = tempfile::tempdir().unwrap();
    let api = connect(dir.path()).unwrap();
    let p = api.create("Selos").unwrap().data.profile.id;
    let s = Id::new_v4();
    let d = draft(
        "Bytes",
        r#"if printf '\n' >> "$0"; then exit 42; fi
printf 'inalterado'
"#,
    );
    api.apply(p, 0, save(s, d)).unwrap();
    let r = api
        .execute(
            consent(api.plan(p, &[s]).unwrap()),
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .unwrap();
    assert_eq!(r.results[0].code, Some(0));
    assert!(r.results[0].log.contains("inalterado"));
}

#[test]
fn failed_sqlite_write_does_not_advance_the_git_parent() {
    let dir = tempfile::tempdir().unwrap();
    let api = connect(dir.path()).unwrap();
    let id = api.create("Teste").unwrap().data.profile.id;
    let s = Id::new_v4();
    let first = api.apply(id, 0, save(s, draft("Versão", "true"))).unwrap();
    let head = &first.data.scripts[0].head;
    let commit = |code| {
        api.apply(
            id,
            1,
            Change::Save {
                script: s,
                expected_head: Some(head.id),
                agent: None,
                draft: draft("Versão", code),
                selection: BoxSelection::Preferred,
            },
        )
    };
    let db = rusqlite::Connection::open(dir.path().join("catalog.sqlite")).unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON; CREATE TRIGGER reject_version BEFORE INSERT ON versions BEGIN SELECT RAISE(ABORT,'fixture'); END;").unwrap();
    assert_eq!(commit("false").unwrap_err().kind, Kind::Storage);
    assert_eq!(api.open(id).unwrap(), first);
    let path = dir.path().join("copy.installapps.json");
    api.export(id, &path).unwrap();
    let sha = api.preview(&path).unwrap().sha256;
    assert!(api.import(&path, &sha, "Clone").is_err());
    assert_eq!(api.profiles().unwrap().len(), 1);
    db.execute_batch("DROP TRIGGER reject_version").unwrap();
    let last = commit("printf fim").unwrap();
    let oid = &last.data.scripts[0].head.commit;
    let parent = std::process::Command::new("git")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .current_dir(dir.path().join(id.to_string()))
        .args(["rev-parse", &format!("{oid}^")])
        .output()
        .unwrap();
    assert!(parent.status.success());
    assert_eq!(
        String::from_utf8(parent.stdout).unwrap().trim(),
        head.commit
    );
}

#[test]
fn legacy_history_is_scoped_and_keeps_unidentified_logs() {
    let dir = tempfile::tempdir().unwrap();
    let app = connect(dir.path()).unwrap();
    let profile = app.create("A").unwrap().data.profile.id;
    let other = app.create("B").unwrap().data.profile.id;
    let script = Id::new_v4();
    let make = |p| {
        app.apply(p, 0, save(script, draft("Nome", "printf ok")))
            .unwrap()
            .data
            .scripts[0]
            .head
            .id
    };
    let revision = make(profile);
    let foreign = make(other);
    app.apply(profile, 1, Change::RemoveScript(script)).unwrap();
    drop(app);
    let db = rusqlite::Connection::open(dir.path().join("catalog.sqlite")).unwrap();
    let broken = Id::new_v4();
    db.execute(
        "INSERT INTO versions SELECT profile,script,?,revision FROM versions WHERE profile=?",
        [broken.to_string(), profile.to_string()],
    )
    .unwrap();
    let results:Vec<_> = [revision,foreign,broken,Id::new_v4()].map(|id| serde_json::json!({
        "revision":id,"log":"preservado","status":"Succeeded","code":0,"destination":"Direct"
    })).into();
    let id = Id::new_v4();
    let data = serde_json::json!({"profile":profile,"id":id,"started_utc":1,"ended_utc":2,"status":"Succeeded","results":results});
    db.execute(
        "INSERT INTO runs VALUES(?,?,?,0)",
        [profile.to_string(), id.to_string(), data.to_string()],
    )
    .unwrap();
    db.execute_batch("DROP TABLE revision_capabilities; PRAGMA user_version=1")
        .unwrap();
    drop(db);
    for _ in 0..2 {
        let app = connect(dir.path()).unwrap();
        let runs = app.history(profile).unwrap();
        assert_eq!(runs.len(), 1);
        let steps = &runs[0].results;
        assert_eq!(steps.len(), 4);
        assert_eq!(steps[0].script, script);
        assert!(steps[1..].iter().all(|o| o.script.is_nil()));
        assert!(steps.iter().all(|o| o.log == "preservado"));
        assert!(
            steps
                .iter()
                .all(|o| o.operation == Operation::Install
                    && o.invocation == Invocation::NoArguments)
        );
        assert!(app.history(other).unwrap().is_empty());
    }
    let db = rusqlite::Connection::open(dir.path().join("catalog.sqlite")).unwrap();
    let version: u32 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, 3);
    let data: String = db
        .query_row("SELECT data FROM runs", [], |r| r.get(0))
        .unwrap();
    let data: serde_json::Value = serde_json::from_str(&data).unwrap();
    assert_eq!(data["results"][0]["script"], script.to_string());
    assert!(data["results"][1].get("script").is_none());
    assert_eq!(data["results"][1]["operation"], "Install");
    assert_eq!(data["results"][1]["invocation"], "NoArguments");
}
