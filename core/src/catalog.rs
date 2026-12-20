use super::*;
use validation::*;

pub(super) fn defaults() -> LocalContext {
    LocalContext {
        facts: vec![],
        experience: Experience::Unspecified,
        preferences: String::new(),
        strategy: Strategy::PreferDistrobox,
        preferred_box: None,
        bindings: vec![],
    }
}
pub(super) fn empty(profile: Profile) -> Portable {
    Portable {
        data: Library {
            profile,
            settings: Settings {
                theme: Theme::Graphite,
                preamble: include_str!("preamble.txt").trim_end().into(),
                use_preamble: true,
                default_agent: None,
                timeout_secs: 900,
            },
            agents: vec![],
            scripts: vec![],
            groups: vec![],
        },
        versions: vec![],
        capabilities: vec![],
    }
}
fn put<T>(items: &mut Vec<T>, value: T, key: impl Fn(&T) -> Id) {
    if let Some(i) = items.iter_mut().find(|i| key(i) == key(&value)) {
        *i = value
    } else {
        items.push(value)
    }
}
fn remove<T>(items: &mut Vec<T>, id: Id, key: impl Fn(&T) -> Id) -> Result<()> {
    let pos = items
        .iter()
        .position(|i| key(i) == id)
        .ok_or_else(missing)?;
    items.remove(pos);
    Ok(())
}
impl Service {
    pub(super) fn edit(&self, id: Id, g: u64, c: Change) -> Result<Snapshot> {
        let mut state = self.state.lock().unwrap();
        let mut data = self.writable(&state, id, g)?;
        let current_context = self.context(id)?;
        let mut context_update: Option<LocalContext> = None;
        let mut revision = None;
        match c {
            Change::Rename(n) => {
                self.available(&n, Some(id))?;
                data.profile.name = n
            }
            Change::Preferences(s) => data.settings = s,
            Change::PutAgent(a) => put(&mut data.agents, a, |a| a.id),
            Change::RemoveAgent(i) => {
                remove(&mut data.agents, i, |a| a.id)?;
                if data.settings.default_agent == Some(i) {
                    data.settings.default_agent = None
                }
                for s in &mut data.scripts {
                    if s.agent == Some(i) {
                        s.agent = None
                    }
                }
            }
            Change::Assign { script, agent } => {
                data.scripts
                    .iter_mut()
                    .find(|s| s.id == script)
                    .ok_or_else(missing)?
                    .agent = agent
            }
            Change::PutGroup(group) => put(&mut data.groups, group, |g| g.id),
            Change::RemoveGroup(i) => remove(&mut data.groups, i, |g| g.id)?,
            Change::RemoveScript(i) => {
                remove(&mut data.scripts, i, |s| s.id)?;
                let mut updated = current_context.clone();
                updated.bindings.retain(|b| b.script != i);
                if updated != current_context {
                    context_update = Some(updated);
                }
                for group in &mut data.groups {
                    group.scripts.retain(|s| *s != i)
                }
            }
            Change::Save {
                script,
                expected_head,
                draft: content,
                agent,
                selection,
            } => {
                draft(&content)?;
                let old = data.scripts.iter().find(|s| s.id == script);
                if old.map(|s| s.head.id) != expected_head
                    || (old.is_none() && !self.db.versions(id, script)?.is_empty())
                {
                    return Err(conflict());
                }
                ensure(!script.is_nil(), "ID de script inválido.")?;
                let binding = self.binding(
                    script,
                    content.target.destination,
                    &selection,
                    &current_context,
                )?;
                let prior = current_context.bindings.iter().find(|b| b.script == script);
                if prior != binding.as_ref() {
                    let mut updated = current_context;
                    updated.bindings.retain(|b| b.script != script);
                    updated.bindings.extend(binding);
                    context_update = Some(updated);
                }
                if let Some(s) = old.filter(|s| s.head.content == content) {
                    ensure(context_update.is_some(), "Conteúdo e destino idênticos.")?;
                    ensure(
                        s.agent == agent,
                        "Para alterar só o agente use Trocar agente.",
                    )?;
                } else {
                    let parent = old.map(|s| s.head.commit.clone());
                    // A verificação de sintaxe é local mesmo se o destino estiver indisponível.
                    let mut syntax = content.clone();
                    syntax.target = Target {
                        destination: Destination::Direct,
                        distros: vec![],
                        arches: vec![],
                        requires: vec![],
                    };
                    let check = self
                        .env
                        .check(&self.env.resolve(Destination::Direct, None)?, &syntax)?;
                    ensure(check.blockers.is_empty(), check.blockers.join("\n"))?;
                    let head = Revision {
                        id: (self.id)(),
                        script,
                        sha256: hash(content.bash.as_bytes()),
                        content,
                        commit: String::new(),
                        created_utc: (self.now)(),
                    };
                    put(
                        &mut data.scripts,
                        Script {
                            id: script,
                            head,
                            agent,
                        },
                        |s| s.id,
                    );
                    library(&data)?;
                    let r = &mut data
                        .scripts
                        .iter_mut()
                        .find(|s| s.id == script)
                        .unwrap()
                        .head;
                    r.commit = self.git.commit(id, script, parent.as_deref(), &r.content)?;
                    revision = Some(r.clone());
                }
            }
        }
        library(&data)?;
        let saved = self.db.save(Write {
            expected_generation: g,
            data,
            revision,
            context_update,
        })?;
        state.plans.remove(&id);
        state.box_plans.remove(&id);
        Ok(saved)
    }
    pub(super) fn available(&self, n: &str, except: Option<Id>) -> Result<()> {
        name(n)?;
        ensure(
            !self
                .db
                .profiles()?
                .iter()
                .any(|p| Some(p.id) != except && p.name.to_lowercase() == n.to_lowercase()),
            "Já há um perfil com esse nome.",
        )
    }
    pub(super) fn writable(&self, state: &State, id: Id, g: u64) -> Result<Library> {
        let s = self.open(id)?;
        if s.generation != g || state.active == Some(id) {
            return Err(conflict());
        }
        Ok(s.data)
    }
}
