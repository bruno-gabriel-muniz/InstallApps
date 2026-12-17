//! Casos de uso do InstallApps.
pub mod contracts;
use contracts::*;
use sha2::{Digest, Sha256};

fn fail(kind: Kind, message: impl Into<String>) -> Failure {
    Failure {
        kind,
        message: message.into(),
    }
}
fn ensure(ok: bool, message: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(fail(Kind::Invalid, message))
    }
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
mod prompt;
mod validation;

mod catalog;
mod plan;
mod portable;
use std::{
    collections::HashMap,
    path::Path,
    sync::{Mutex, atomic::AtomicBool},
};

fn missing() -> Failure {
    fail(Kind::Missing, "Item ausente neste perfil. Recarregue.")
}
fn conflict() -> Failure {
    fail(
        Kind::Conflict,
        "Plano ou edição desatualizada ou instalação ativa. Recarregue e compare.",
    )
}

#[derive(Default)]
struct State {
    plans: HashMap<Id, Plan>,
    active: Option<Id>,
}

struct Service {
    db: Box<dyn Store>,
    git: Box<dyn VersionControl>,
    env: Box<dyn Environment>,
    client: Box<dyn AgentClient>,
    runner: Box<dyn Runner>,
    archive: Box<dyn Archive>,
    now: fn() -> i64,
    id: fn() -> Id,
    state: Mutex<State>,
}
/// Compõe a fachada única com os seis adaptadores da instalação.
pub fn service(
    db: impl Store + 'static,
    git: impl VersionControl + 'static,
    env: impl Environment + 'static,
    client: impl AgentClient + 'static,
    runner: impl Runner + 'static,
    archive: impl Archive + 'static,
) -> impl InstallApps {
    Service {
        db: Box::new(db),
        git: Box::new(git),
        env: Box::new(env),
        client: Box::new(client),
        runner: Box::new(runner),
        archive: Box::new(archive),
        now: || time::OffsetDateTime::now_utc().unix_timestamp(),
        id: Id::new_v4,
        state: Mutex::default(),
    }
}
impl InstallApps for Service {
    fn profiles(&self) -> Result<Vec<Profile>> {
        self.db.profiles()
    }
    fn create(&self, n: &str) -> Result<Snapshot> {
        let _guard = self.state.lock().unwrap();
        self.available(n, None)?;
        self.db.insert(&catalog::empty(Profile {
            id: (self.id)(),
            name: n.into(),
        }))
    }
    fn open(&self, id: Id) -> Result<Snapshot> {
        let s = self.db.load(id)?;
        validation::library(&s.data)?;
        ensure(id == s.data.profile.id, "Perfil inconsistente.")?;
        Ok(s)
    }
    fn apply(&self, id: Id, g: u64, c: Change) -> Result<Snapshot> {
        self.edit(id, g, c)
    }
    fn versions(&self, id: Id, s: Id) -> Result<Vec<Revision>> {
        self.open(id)?;
        let v = self.db.versions(id, s)?;
        if v.is_empty() {
            return Err(missing());
        }
        Ok(v)
    }
    fn context(&self, id: Id) -> Result<LocalContext> {
        self.open(id)?;
        Ok(self.db.local_context(id)?.unwrap_or_else(catalog::defaults))
    }
    fn collect(&self, fields: &[Field]) -> Result<Vec<Fact>> {
        ensure(
            fields.iter().copied().all(prompt::technical) && validation::unique(fields.iter()),
            "Selecione categorias técnicas distintas.",
        )?;
        self.env.collect(fields)
    }
    fn save_context(&self, id: Id, g: u64, c: Option<LocalContext>) -> Result<Snapshot> {
        let mut state = self.state.lock().unwrap();
        self.writable(&state, id, g)?;
        if let Some(v) = &c {
            prompt::facts(&v.facts, true)?;
            validation::text(&v.preferences, 2000)?;
            ensure(
                v.preferred_box.as_deref().is_none_or(validation::simple),
                "Confira o nome da caixa.",
            )?;
        }
        let snap = self.db.set_context(id, g, c.as_ref())?;
        state.plans.remove(&id);
        Ok(snap)
    }
    fn boxes(&self) -> Result<Vec<BoxInfo>> {
        self.env.boxes()
    }
    fn resolve(
        &self,
        id: Id,
        destination: Destination,
        selected: Option<&BoxInfo>,
    ) -> Result<ExecutionSite> {
        self.open(id)?;
        let selected = if destination == Destination::Distrobox {
            let chosen = selected.ok_or_else(|| fail(Kind::Missing, "Escolha uma caixa ativa."))?;
            ensure(
                chosen.running,
                "A caixa está parada. Inicie-a e verifique novamente.",
            )?;
            let current = self
                .env
                .boxes()?
                .into_iter()
                .find(|b| b.name == chosen.name)
                .ok_or_else(|| fail(Kind::Unavailable, "A caixa não está disponível."))?;
            ensure(
                current == *chosen,
                "A caixa mudou. Atualize a seleção e tente novamente.",
            )?;
            Some(current)
        } else {
            ensure(
                selected.is_none(),
                "Remova a caixa selecionada para usar o ambiente atual.",
            )?;
            None
        };
        let site = self.env.resolve(destination, selected.as_ref())?;
        ensure(
            site.selected_box == selected
                && validation::simple(&site.system.distro)
                && site.system.distro != "desconhecida"
                && validation::simple(&site.system.arch),
            "Ambiente não verificado. Confira a distribuição e a arquitetura no destino.",
        )?;
        Ok(site)
    }
    fn detect(&self) -> Result<Host> {
        self.env.detect()
    }
    fn compose(&self, r: &Request) -> Result<Prompt> {
        prompt::compose(r)
    }
    fn probe(&self, a: &Agent) -> Result<()> {
        validation::agent(a)?;
        match a.provider {
            Provider::Manual => Ok(()),
            _ => self.client.probe(a),
        }
    }
    fn generate(&self, p: &Prompt, c: &AtomicBool) -> Result<Proposal> {
        prompt::allow_send(p)?;
        self.parse(&self.client.complete(p, c)?)
    }
    fn parse(&self, s: &str) -> Result<Proposal> {
        prompt::parse(s)
    }
    fn inspect(&self, id: Id, d: &Draft) -> Result<Check> {
        self.open(id)?;
        validation::draft(d)?;
        self.env.check(&self.site(id, d.target.destination)?, d)
    }
    fn plan(&self, id: Id, s: &[Id]) -> Result<Plan> {
        self.review(id, s)
    }
    fn execute(&self, c: Consent, cancel: &AtomicBool, e: &mut dyn FnMut(Event)) -> Result<Run> {
        self.start(c, cancel, e)
    }
    fn history(&self, id: Id) -> Result<Vec<Run>> {
        self.open(id)?;
        self.db.runs(id)
    }
    fn export(&self, id: Id, path: &Path) -> Result<()> {
        self.backup(id, path)
    }
    fn preview(&self, path: &Path) -> Result<Preview> {
        let (p, sha256) = self.read(path)?;
        Ok(Preview {
            name: p.data.profile.name,
            scripts: p.data.scripts.len(),
            groups: p.data.groups.len(),
            agents: p.data.agents.len(),
            sha256,
            warnings: vec![
                "Origem não autenticada. Reconfigure a caixa e revise antes de executar.".into(),
            ],
        })
    }
    fn import(&self, path: &Path, h: &str, n: &str) -> Result<Snapshot> {
        self.copy(path, h, n)
    }
}
#[cfg(test)]
mod tests;
