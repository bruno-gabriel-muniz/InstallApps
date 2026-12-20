//! Casos de uso do InstallApps.
#[expect(
    clippy::large_enum_variant,
    reason = "Change::Save tem representação pública congelada no contrato v1.2"
)]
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

mod boxes;
mod capabilities;
mod catalog;
mod discovery;
mod plan;
mod portable;
mod site;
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
    plans: HashMap<Id, plan::ReviewedPlan>,
    box_plans: HashMap<Id, BoxPlan>,
    active: Option<Id>,
}

struct Service {
    db: Box<dyn Store>,
    git: Box<dyn VersionControl>,
    env: Box<dyn Environment>,
    client: Box<dyn AgentClient>,
    runner: Box<dyn Runner>,
    archive: Box<dyn Archive>,
    box_creator: Box<dyn BoxCreator>,
    now: fn() -> i64,
    id: fn() -> Id,
    state: Mutex<State>,
}
/// Compõe a fachada única com os sete adaptadores da instalação.
pub fn service(
    db: impl Store + 'static,
    git: impl VersionControl + 'static,
    env: impl Environment + 'static,
    client: impl AgentClient + 'static,
    runner: impl Runner + 'static,
    archive: impl Archive + 'static,
    box_creator: impl BoxCreator + 'static,
) -> impl InstallApps {
    Service {
        db: Box::new(db),
        git: Box::new(git),
        env: Box::new(env),
        client: Box::new(client),
        runner: Box::new(runner),
        archive: Box::new(archive),
        box_creator: Box::new(box_creator),
        now: || time::OffsetDateTime::now_utc().unix_timestamp(),
        id: Id::new_v4,
        state: Mutex::default(),
    }
}
impl InstallApps for Service {
    fn apps(&self, profile: Id, mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog> {
        self.read_apps(profile, mode, cancel)
    }
    fn prepare_flatpak(
        &self,
        profile: Id,
        selected: &FlatpakRef,
        cancel: &AtomicBool,
    ) -> Result<Draft> {
        self.flatpak_draft(profile, selected, cancel)
    }
    fn verify_image(
        &self,
        profile: Id,
        reference: &str,
        cancel: &AtomicBool,
    ) -> Result<VerifiedImage> {
        self.verified(profile, reference, cancel)
    }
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
        let snap = self.open(id)?;
        let context = self.db.local_context(id)?.unwrap_or_else(catalog::defaults);
        boxes::validate_context(&context, &snap.data)?;
        Ok(context)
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
        let data = self.writable(&state, id, g)?;
        if let Some(v) = &c {
            boxes::validate_context(v, &data)?;
            ensure(
                self.context(id)?.bindings == v.bindings,
                "Altere o vínculo no editor do script.",
            )?;
        }
        let snap = self.db.set_context(id, g, c.as_ref())?;
        state.plans.remove(&id);
        state.box_plans.remove(&id);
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
            let chosen = selected.ok_or_else(|| fail(Kind::Missing, "Escolha uma caixa."))?;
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
    fn resolve_draft(
        &self,
        id: Id,
        script: Id,
        destination: Destination,
        selection: &BoxSelection,
    ) -> Result<ExecutionSite> {
        self.draft_site(id, script, destination, selection)
    }
    fn collect_site(&self, id: Id, site: &ExecutionSite, fields: &[Field]) -> Result<Vec<Fact>> {
        self.site_facts(id, site, fields)
    }
    fn plan_box(&self, profile: Id, spec: BoxSpec) -> Result<BoxPlan> {
        self.review_box(profile, spec)
    }
    fn discard_box_plan(&self, profile: Id, plan: Id) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        if state.box_plans.get(&profile).is_some_and(|p| p.id == plan) {
            state.box_plans.remove(&profile);
        }
        Ok(())
    }
    fn create_box(&self, consent: BoxConsent, cancel: &AtomicBool) -> Result<BoxInfo> {
        self.start_box(consent, cancel)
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
    fn inspect(&self, id: Id, script: Id, d: &Draft, selection: &BoxSelection) -> Result<Check> {
        self.open(id)?;
        validation::draft(d)?;
        let site = self.resolve_draft(id, script, d.target.destination, selection)?;
        self.env.check(&site, d)
    }
    fn plan(&self, id: Id, s: &[Id]) -> Result<Plan> {
        self.review(id, s, None)
    }
    fn capabilities(&self, profile: Id, script: Id, revision: Id) -> Result<RevisionCapabilities> {
        self.open(profile)?;
        let revision = self
            .db
            .versions(profile, script)?
            .into_iter()
            .find(|r| r.id == revision)
            .ok_or_else(missing)?;
        self.revision_capabilities(profile, &revision)
    }
    fn declare_capabilities(
        &self,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
    ) -> Result<Snapshot> {
        self.update_capabilities(profile, generation, script, declaration, false)
    }
    fn confirm_capabilities(
        &self,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
    ) -> Result<Snapshot> {
        self.update_capabilities(profile, generation, script, declaration, true)
    }
    fn plan_operation(&self, profile: Id, request: OperationRequest) -> Result<Plan> {
        self.review(profile, &[request.script], Some(request))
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
