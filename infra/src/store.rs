use super::*;
use rusqlite::{Connection, OptionalExtension, params};

pub struct Db {
    connection: Mutex<Connection>,
    lock: File,
}

fn conflict() -> Failure {
    error(Kind::Conflict, "Perfil alterado. Recarregue e compare.")
}
fn load(db: &Connection, p: Id) -> Result<Snapshot> {
    let (generation, data): (u64, String) = db
        .query_row(
            "SELECT generation,catalog FROM profiles WHERE id=?",
            [p.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(storage)?
        .ok_or_else(|| error(Kind::Missing, "Perfil não encontrado."))?;
    Ok(Snapshot {
        generation,
        data: parse(&data)?,
    })
}
fn append(tx: &Connection, id: Id, r: &Revision) -> Result<()> {
    tx.execute(
        "INSERT INTO versions VALUES(?,?,?,?)",
        params![
            id.to_string(),
            r.script.to_string(),
            r.id.to_string(),
            json(r)?
        ],
    )
    .map_err(storage)?;
    Ok(())
}
fn list<T: DeserializeOwned>(
    db: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
) -> Result<Vec<T>> {
    db.prepare(sql)
        .map_err(storage)?
        .query_map(args, |r| r.get::<_, String>(0))
        .map_err(storage)?
        .map(|r| parse(&r.map_err(storage)?))
        .collect()
}
fn record(db: &Connection, r: &Run) -> Result<()> {
    db.execute("INSERT INTO runs VALUES(?,?,?,?) ON CONFLICT(profile,id) DO UPDATE SET data=excluded.data,active=excluded.active",params![r.profile.to_string(),r.id.to_string(),json(r)?,r.ended_utc.is_none()]).map_err(storage)?;
    Ok(())
}
fn migrate_runs(
    db: &Connection,
    mut update: impl FnMut(&str, &str, &mut Run) -> Result<bool>,
) -> Result<()> {
    let mut last = i64::MIN;
    // Read one log at a time, without holding a cursor across updates.
    while let Some((row, profile, id, data)) = db
        .query_row(
            "SELECT rowid,profile,id,data FROM runs WHERE rowid>? ORDER BY rowid LIMIT 1",
            [last],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            },
        )
        .optional()
        .map_err(storage)?
    {
        last = row;
        let mut run: Run = parse(&data)?;
        if update(&profile, &id, &mut run)? {
            db.execute(
                "UPDATE runs SET data=? WHERE rowid=?",
                params![json(&run)?, row],
            )
            .map_err(storage)?;
        }
    }
    Ok(())
}
/// Migration 002. The primary key (profile, id) selects at most one revision.
/// Only rewrite a run when its stored identities and the revision agree.
fn migrate_history(db: &Connection) -> Result<()> {
    let mut lookup = db
        .prepare("SELECT script,revision FROM versions WHERE profile=? AND id=?")
        .map_err(storage)?;
    migrate_runs(db, |profile, id, run| {
        if profile != run.profile.to_string() || id != run.id.to_string() {
            return Ok(false);
        }
        let mut changed = false;
        for step in &mut run.results {
            if !step.script.is_nil() {
                continue;
            }
            let found = lookup
                .query_row(params![profile, step.revision.to_string()], |r| {
                    Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?))
                })
                .optional()
                .map_err(storage)?;
            if let Some((Some(script), raw)) = found
                && let Ok(v) = parse::<Revision>(&raw)
                && v.id == step.revision
                && !v.script.is_nil()
                && v.script.to_string() == script
                && v.content.target.destination == step.destination
            {
                step.script = v.script;
                changed = true;
            }
        }
        Ok(changed)
    })?;
    db.pragma_update(None, "user_version", 2).map_err(storage)
}
fn migrate_capabilities(db: &Connection) -> Result<()> {
    db.execute_batch(include_str!("003.sql")).map_err(storage)?;
    // Outcome deserialization supplies the defaults, including when script is absent.
    migrate_runs(db, |_, _, _| Ok(true))?;
    db.pragma_update(None, "user_version", 3).map_err(storage)
}
fn write_capabilities(db: &Connection, p: Id, state: &RevisionCapabilities) -> Result<()> {
    db.execute(
        "INSERT INTO revision_capabilities(profile,revision,data) VALUES(?,?,?)
         ON CONFLICT(profile,revision) DO UPDATE SET data=excluded.data",
        params![
            p.to_string(),
            state.declaration.revision.to_string(),
            json(state)?
        ],
    )
    .map_err(storage)?;
    Ok(())
}
impl Drop for Db {
    fn drop(&mut self) {
        let _ = self.lock.unlock();
    }
}
impl Db {
    pub fn open(dir: &Path) -> Result<Self> {
        private(dir)?;
        let file = dir.join("catalog.sqlite");
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .mode(0o600)
            .open(&file)
            .map_err(storage)?;
        lock.try_lock()
            .map_err(|_| error(Kind::Conflict, "Outra instância está usando o catálogo."))?;
        let mut db = Connection::open(file).map_err(storage)?;
        db.execute_batch("PRAGMA foreign_keys=ON;")
            .map_err(storage)?;
        let tx = db.transaction().map_err(storage)?;
        let version = tx
            .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .map_err(storage)?;
        if version > 3 {
            return Err(error(Kind::Incompatible, "Banco de versão mais recente."));
        }
        if version == 0 {
            tx.execute_batch(include_str!("001.sql")).map_err(storage)?;
        }
        if version < 2 {
            migrate_history(&tx)?;
        }
        if version < 3 {
            migrate_capabilities(&tx)?;
        }
        for mut run in list::<Run>(&tx, "SELECT data FROM runs WHERE active=1", [])? {
            run.status = Status::Interrupted;
            run.ended_utc = Some(time::OffsetDateTime::now_utc().unix_timestamp());
            for r in &mut run.results {
                match r.status {
                    Status::Running => r.status = Status::Interrupted,
                    Status::Pending => r.status = Status::Skipped,
                    _ => (),
                }
            }
            record(&tx, &run)?;
        }
        tx.commit().map_err(storage)?;
        Ok(Self {
            connection: Mutex::new(db),
            lock,
        })
    }
}
impl Store for Db {
    fn profiles(&self) -> Result<Vec<Profile>> {
        let db = self.connection.lock().unwrap();
        db.prepare("SELECT id,name FROM profiles ORDER BY normalized")
            .map_err(storage)?
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))
            .map_err(storage)?
            .map(|r| {
                let (s, name) = r.map_err(storage)?;
                Ok(Profile {
                    id: Id::parse_str(&s).map_err(|_| error(Kind::Storage, "ID inválido."))?,
                    name,
                })
            })
            .collect()
    }
    fn insert(&self, b: &Portable) -> Result<Snapshot> {
        let mut db = self.connection.lock().unwrap();
        let tx = db.transaction().map_err(storage)?;
        let p = &b.data.profile;
        tx.execute(
            "INSERT INTO profiles VALUES(?,?,?,0,?,NULL)",
            params![
                p.id.to_string(),
                p.name,
                p.name.to_lowercase(),
                json(&b.data)?
            ],
        )
        .map_err(storage)?;
        for r in &b.versions {
            append(&tx, p.id, r)?
        }
        for declaration in &b.capabilities {
            write_capabilities(
                &tx,
                p.id,
                &RevisionCapabilities {
                    declaration: declaration.clone(),
                    locally_confirmed: false,
                },
            )?;
        }
        tx.commit().map_err(storage)?;
        Ok(Snapshot {
            data: b.data.clone(),
            generation: 0,
        })
    }
    fn load(&self, p: Id) -> Result<Snapshot> {
        load(&self.connection.lock().unwrap(), p)
    }
    fn save(&self, w: Write) -> Result<Snapshot> {
        let mut db = self.connection.lock().unwrap();
        let tx = db.transaction().map_err(storage)?;
        let p = &w.data.profile;
        if tx.execute("UPDATE profiles SET name=?, normalized=?, catalog=?,generation=generation+1 WHERE id=? AND generation=?",params![p.name,p.name.to_lowercase(),json(&w.data)?,p.id.to_string(),w.expected_generation]).map_err(storage)?!=1{return Err(conflict())}
        if let Some(ctx) = &w.context_update
            && tx
                .execute(
                    "UPDATE profiles SET context=? WHERE id=?",
                    params![json(ctx)?, p.id.to_string()],
                )
                .map_err(storage)?
                != 1
        {
            return Err(conflict());
        }
        if let Some(r) = w.revision {
            append(&tx, p.id, &r)?
        }
        tx.commit().map_err(storage)?;
        Ok(Snapshot {
            generation: w.expected_generation + 1,
            data: w.data,
        })
    }
    fn versions(&self, p: Id, s: Id) -> Result<Vec<Revision>> {
        list(
            &self.connection.lock().unwrap(),
            "SELECT revision FROM versions WHERE profile=? AND script=? ORDER BY rowid DESC",
            [p.to_string(), s.to_string()],
        )
    }
    fn revision_capabilities(&self, p: Id, revision: Id) -> Result<Option<RevisionCapabilities>> {
        self.connection
            .lock()
            .unwrap()
            .query_row(
                "SELECT data FROM revision_capabilities WHERE profile=? AND revision=?",
                [p.to_string(), revision.to_string()],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(storage)?
            .map(|data| parse(&data))
            .transpose()
    }
    fn set_revision_capabilities(
        &self,
        p: Id,
        generation: u64,
        capabilities: &RevisionCapabilities,
    ) -> Result<Snapshot> {
        let mut db = self.connection.lock().unwrap();
        let tx = db.transaction().map_err(storage)?;
        if tx
            .execute(
                "UPDATE profiles SET generation=generation+1 WHERE id=? AND generation=?",
                params![p.to_string(), generation],
            )
            .map_err(storage)?
            != 1
        {
            return Err(conflict());
        }
        write_capabilities(&tx, p, capabilities)?;
        let snapshot = load(&tx, p)?;
        tx.commit().map_err(storage)?;
        Ok(snapshot)
    }
    fn local_context(&self, p: Id) -> Result<Option<LocalContext>> {
        self.connection
            .lock()
            .unwrap()
            .query_row(
                "SELECT context FROM profiles WHERE id=?",
                [p.to_string()],
                |r| r.get::<_, Option<String>>(0),
            )
            .map_err(storage)?
            .map(|s| parse(&s))
            .transpose()
    }
    fn set_context(&self, p: Id, g: u64, c: Option<&LocalContext>) -> Result<Snapshot> {
        let mut db = self.connection.lock().unwrap();
        let tx = db.transaction().map_err(storage)?;
        if tx
            .execute(
                "UPDATE profiles SET context=?,generation=generation+1 WHERE id=? AND generation=?",
                params![c.map(json).transpose()?, p.to_string(), g],
            )
            .map_err(storage)?
            != 1
        {
            return Err(conflict());
        }
        let s = load(&tx, p)?;
        tx.commit().map_err(storage)?;
        Ok(s)
    }
    fn record(&self, r: &Run) -> Result<()> {
        record(&self.connection.lock().unwrap(), r)
    }
    fn runs(&self, p: Id) -> Result<Vec<Run>> {
        list(
            &self.connection.lock().unwrap(),
            "SELECT data FROM runs WHERE profile=? ORDER BY rowid DESC",
            [p.to_string()],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_duplicate() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path()).unwrap();
        let _dup = db.lock.try_clone().unwrap();
        drop(db);
        Db::open(dir.path()).unwrap();
    }
    #[test]
    fn lock_before_recovery() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path()).unwrap();
        assert!(Db::open(dir.path()).is_err());
        let profile = Id::new_v4();
        db.connection
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO profiles VALUES(?,'p','p',0,'{}',NULL)",
                [profile.to_string()],
            )
            .unwrap();
        db.record(&Run {
            id: Id::new_v4(),
            profile,
            started_utc: 0,
            ended_utc: None,
            status: Status::Running,
            results: vec![],
        })
        .unwrap();
        drop(db);
        let db = Db::open(dir.path()).unwrap();
        assert_eq!(db.runs(profile).unwrap()[0].status, Status::Interrupted);
    }

    #[test]
    fn migration_rolls_back_schema_and_prior_rows_on_invalid_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalog.sqlite");
        let profile = Id::new_v4();
        let run = Id::new_v4();
        let broken = Id::new_v4();
        let legacy_data = serde_json::json!({
            "id": run, "profile": profile, "started_utc": 1, "ended_utc": 2,
            "status": "Succeeded", "results": [{
                "revision": Id::new_v4(), "destination": "Direct", "status": "Succeeded",
                "code": 0, "log": "histórico"
            }]
        })
        .to_string();
        let db = Connection::open(&path).unwrap();
        db.execute_batch(include_str!("001.sql")).unwrap();
        db.pragma_update(None, "user_version", 2).unwrap();
        db.execute(
            "INSERT INTO profiles VALUES(?,'p','p',0,'{}',NULL)",
            [profile.to_string()],
        )
        .unwrap();
        for (id, data) in [(run, legacy_data.as_str()), (broken, "invalid")] {
            db.execute(
                "INSERT INTO runs VALUES(?,?,?,0)",
                params![profile.to_string(), id.to_string(), data],
            )
            .unwrap();
        }
        drop(db);
        assert!(matches!(Db::open(dir.path()), Err(e) if e.kind == Kind::Storage));
        let db = Connection::open(&path).unwrap();
        assert_eq!(
            db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            db.query_row("SELECT data FROM runs WHERE id=?", [run.to_string()], |r| r
                .get::<_, String>(0),)
                .unwrap(),
            legacy_data
        );
        assert!(
            db.prepare("SELECT data FROM revision_capabilities")
                .is_err()
        );
    }

    #[test]
    fn legacy_context_without_bindings_opens_empty() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path()).unwrap();
        let profile = Profile {
            id: Id::new_v4(),
            name: "legacy".into(),
        };
        let bundle = Portable {
            data: Library {
                profile: profile.clone(),
                settings: Settings {
                    theme: Theme::Graphite,
                    preamble: String::new(),
                    use_preamble: false,
                    default_agent: None,
                    timeout_secs: 900,
                },
                agents: vec![],
                scripts: vec![],
                groups: vec![],
            },
            versions: vec![],
            capabilities: vec![],
        };
        db.insert(&bundle).unwrap();
        db.connection.lock().unwrap().execute("UPDATE profiles SET context=? WHERE id=?", params![r#"{"facts":[],"experience":"Unspecified","preferences":"","strategy":"PreferDistrobox","preferred_box":null}"#, profile.id.to_string()]).unwrap();
        let ctx = db.local_context(profile.id).unwrap().unwrap();
        assert!(ctx.bindings.is_empty());
    }

    #[test]
    fn context_and_catalog_save_roll_back_together() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(dir.path()).unwrap();
        let profile = Profile {
            id: Id::new_v4(),
            name: "rollback".into(),
        };
        let bundle = Portable {
            data: Library {
                profile: profile.clone(),
                settings: Settings {
                    theme: Theme::Graphite,
                    preamble: String::new(),
                    use_preamble: false,
                    default_agent: None,
                    timeout_secs: 900,
                },
                agents: vec![],
                scripts: vec![],
                groups: vec![],
            },
            versions: vec![],
            capabilities: vec![],
        };
        db.insert(&bundle).unwrap();
        let old = db.local_context(profile.id).unwrap();
        db.connection.lock().unwrap().execute_batch("CREATE TRIGGER reject_context BEFORE UPDATE OF context ON profiles BEGIN SELECT RAISE(ABORT,'fixture'); END;").unwrap();
        let mut changed = bundle.data.clone();
        changed.profile.name = "changed".into();
        let context = LocalContext {
            facts: vec![],
            experience: Experience::Unspecified,
            preferences: "new".into(),
            strategy: Strategy::Ask,
            preferred_box: None,
            bindings: vec![],
        };
        let result = db.save(Write {
            expected_generation: 0,
            data: changed,
            revision: None,
            context_update: Some(context),
        });
        assert_eq!(result.unwrap_err().kind, Kind::Storage);
        assert_eq!(db.load(profile.id).unwrap().generation, 0);
        assert_eq!(db.load(profile.id).unwrap().data.profile.name, "rollback");
        assert_eq!(db.local_context(profile.id).unwrap(), old);
    }
}
