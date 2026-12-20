use super::*;
use std::collections::HashSet;
use validation::*;

fn validate(p: &Portable) -> Result<()> {
    let l = &p.data;
    library(l)?;
    ensure(
        l.scripts.len() <= 500
            && p.versions.len() <= 2000
            && l.agents.len() <= 50
            && l.groups.len() <= 200,
        "Limites do arquivo excedidos.",
    )?;
    let mut ids: HashSet<_> = l
        .agents
        .iter()
        .map(|a| a.id)
        .chain(l.groups.iter().map(|g| g.id))
        .chain(l.scripts.iter().map(|s| s.id))
        .chain([l.profile.id, Id::nil()])
        .collect();
    let mut latest = HashMap::new();
    let mut revisions = HashMap::new();
    for r in &p.versions {
        draft(&r.content)?;
        ensure(
            ids.insert(r.id)
                && l.scripts.iter().any(|s| s.id == r.script)
                && hash(r.content.bash.as_bytes()) == r.sha256,
            "Versão duplicada, ausente ou hash inválido.",
        )?;
        latest.insert(r.script, r);
        revisions.insert(r.id, r);
    }
    let mut declarations = HashSet::new();
    for declaration in &p.capabilities {
        ensure(
            declarations.insert(declaration.revision)
                && revisions
                    .get(&declaration.revision)
                    .is_some_and(|r| capabilities::matches_revision(declaration, r)),
            "Declaração de capacidades duplicada ou vinculada à revisão errada.",
        )?;
    }
    ensure(
        l.scripts
            .iter()
            .all(|s| latest.get(&s.id) == Some(&&s.head)),
        "Versão atual inconsistente.",
    )
}
impl Service {
    pub(super) fn read(&self, path: &Path) -> Result<(Portable, String)> {
        let (p, h) = self.archive.read(path)?;
        validate(&p)?;
        Ok((p, h))
    }
    pub(super) fn backup(&self, id: Id, path: &Path) -> Result<()> {
        let _guard = self.state.lock().unwrap();
        let data = self.open(id)?.data;
        let mut versions = vec![];
        for s in &data.scripts {
            versions.extend(self.db.versions(id, s.id)?.into_iter().rev())
        }
        let mut capabilities = vec![];
        for r in &versions {
            if let Some(state) = self.db.revision_capabilities(id, r.id)? {
                capabilities.push(state.declaration);
            }
        }
        let p = Portable {
            data,
            versions,
            capabilities,
        };
        validate(&p)?;
        self.archive.write(path, &p)?;
        Ok(())
    }
    pub(super) fn copy(&self, path: &Path, expected: &str, n: &str) -> Result<Snapshot> {
        let (mut p, h) = self.read(path)?;
        ensure(h == expected, "Arquivo alterado. Faça nova prévia.")?;
        let _guard = self.state.lock().unwrap();
        self.available(n, None)?;
        let l = &mut p.data;
        let id = (self.id)();
        l.profile = Profile { id, name: n.into() };
        let mut map = HashMap::new();
        for a in &mut l.agents {
            let old = a.id;
            a.id = (self.id)();
            map.insert(old, a.id);
        }
        l.settings.default_agent = l.settings.default_agent.map(|a| map[&a]);
        let mut revisions = HashMap::new();
        for s in &mut l.scripts {
            let old = s.id;
            s.id = (self.id)();
            map.insert(old, s.id);
            s.agent = s.agent.map(|a| map[&a]);
            let mut parent = None;
            for r in p.versions.iter_mut().filter(|r| r.script == old) {
                let old_revision = r.id;
                r.id = (self.id)();
                revisions.insert(old_revision, r.id);
                r.script = s.id;
                r.commit = self.git.commit(id, s.id, parent.as_deref(), &r.content)?;
                parent = Some(r.commit.clone());
                s.head = r.clone();
            }
        }
        for declaration in &mut p.capabilities {
            declaration.revision = revisions[&declaration.revision];
        }
        for g in &mut l.groups {
            g.id = (self.id)();
            for script in &mut g.scripts {
                *script = map[script]
            }
        }
        validate(&p)?;
        self.db.insert(&p)
    }
}
