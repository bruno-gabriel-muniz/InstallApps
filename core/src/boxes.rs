use super::*;
use std::sync::atomic::Ordering;
fn valid(spec: &BoxSpec) -> bool {
    let Some((path, digest)) = spec.image.split_once("@sha256:") else {
        return false;
    };
    spec.runtime == "podman"
        && spec.name.len() <= 63
        && spec.name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && spec
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        && valid_repository(path)
        && digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

pub(super) fn valid_repository(path: &str) -> bool {
    let Some((host, repo)) = path.split_once('/') else {
        return false;
    };
    let component = |word: &str| {
        word.starts_with(|c: char| c.is_ascii_alphanumeric())
            && word.ends_with(|c: char| c.is_ascii_alphanumeric())
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    path.len() <= 255
        && host.contains('.')
        && host.split('.').all(component)
        // OCI permite hífens repetidos, ponto simples e um ou dois sublinhados.
        && repo.split("__").all(|part| part.split(['/', '.', '_']).all(component))
}

fn identity(name: &str, runtime: &str, id: &str) -> bool {
    validation::simple(name)
        && runtime == "podman"
        && id.len() == 64
        && id
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}
pub(super) fn validate_context(c: &LocalContext, data: &Library) -> Result<()> {
    prompt::facts(&c.facts, true)?;
    validation::text(&c.preferences, 2000)?;
    ensure(
        c.preferred_box.as_deref().is_none_or(validation::simple),
        "Confira o nome da caixa.",
    )?;
    ensure(
        validation::unique(c.bindings.iter().map(|b| b.script))
            && c.bindings.iter().all(|b| {
                identity(&b.name, &b.runtime, &b.container_id)
                    && data.scripts.iter().any(|s| {
                        s.id == b.script
                            && s.head.content.target.destination == Destination::Distrobox
                    })
            }),
        "Vínculo local inválido ou fora deste perfil.",
    )
}
impl Service {
    pub(super) fn binding(
        &self,
        script: Id,
        dest: Destination,
        selection: &BoxSelection,
        context: &LocalContext,
    ) -> Result<Option<BoxBinding>> {
        match (dest, selection) {
            (Destination::Direct, BoxSelection::Explicit(_)) => Err(fail(
                Kind::Invalid,
                "Remova a caixa para usar o ambiente atual.",
            )),
            (Destination::Direct, _) | (_, BoxSelection::Preferred) => Ok(None),
            (_, BoxSelection::Keep) => Ok(context
                .bindings
                .iter()
                .find(|b| b.script == script)
                .cloned()),
            (_, BoxSelection::Explicit(b)) => {
                ensure(
                    identity(&b.name, &b.runtime, &b.container_id),
                    "Identidade inválida.",
                )?;
                ensure(
                    self.boxes()?.iter().any(|v| {
                        v.name == b.name
                            && v.runtime == b.runtime
                            && v.container_id == b.container_id
                    }),
                    "A caixa mudou ou foi removida. Escolha novamente.",
                )?;
                Ok(Some(BoxBinding {
                    script,
                    name: b.name.clone(),
                    runtime: b.runtime.clone(),
                    container_id: b.container_id.clone(),
                }))
            }
        }
    }
    pub(super) fn draft_site(
        &self,
        id: Id,
        script: Id,
        dest: Destination,
        selection: &BoxSelection,
    ) -> Result<ExecutionSite> {
        let snap = self.open(id)?;
        ensure(
            !script.is_nil()
                && (snap.data.scripts.iter().any(|s| s.id == script)
                    || self.db.versions(id, script)?.is_empty()),
            "Script inválido ou arquivado.",
        )?;
        let c = self.context(id)?;
        let binding = self.binding(script, dest, selection, &c)?;
        let site = if dest == Destination::Direct {
            self.resolve(id, dest, None)?
        } else {
            let name = binding
                .as_ref()
                .map(|b| &b.name)
                .or(c.preferred_box.as_ref())
                .ok_or_else(|| fail(Kind::Missing, "Escolha uma caixa em Minha máquina."))?;
            let current = self
                .boxes()?
                .into_iter()
                .find(|b| b.name == *name)
                .ok_or_else(|| {
                    fail(
                        Kind::Unavailable,
                        "Caixa ausente ou renomeada. Confira o destino.",
                    )
                })?;
            ensure(
                binding.is_none_or(|b| {
                    current.container_id == b.container_id && current.runtime == b.runtime
                }),
                "A identidade da caixa mudou. Escolha novamente.",
            )?;
            self.resolve(id, dest, Some(&current))?
        };
        if self.open(id)?.generation != snap.generation {
            return Err(conflict());
        }
        Ok(site)
    }
    pub(super) fn review_box(&self, profile: Id, spec: BoxSpec) -> Result<BoxPlan> {
        let mut state = self.state.lock().unwrap();
        state.box_plans.remove(&profile);
        if state.active.is_some() {
            return Err(conflict());
        }
        let generation = self.open(profile)?.generation;
        ensure(
            valid(&spec),
            "Confira nome, runtime e imagem qualificada por digest SHA-256.",
        )?;
        let check = self.box_creator.validate(&spec)?;
        ensure(
            check.free_bytes != Some(0)
                && check.warnings.len() <= 10
                && check.warnings.iter().all(|w| {
                    w.len() <= 300
                        && !w.contains(['/', '\\', '='])
                        && !w.chars().any(char::is_control)
                }),
            "Confira espaço livre e avisos do runtime.",
        )?;
        let mut plan = BoxPlan {
            id: (self.id)(),
            profile,
            generation,
            spec,
            check,
            digest: String::new(),
        };
        plan.digest = hash(&serde_json::to_vec(&plan).expect("plano serializável"));
        state.box_plans.insert(profile, plan.clone());
        Ok(plan)
    }
    pub(super) fn start_box(&self, c: BoxConsent, cancel: &AtomicBool) -> Result<BoxInfo> {
        let p = {
            let mut state = self.state.lock().unwrap();
            let profile = state
                .box_plans
                .values()
                .find(|p| p.id == c.plan)
                .ok_or_else(conflict)?
                .profile;
            let p = state.box_plans.remove(&profile).unwrap();
            if state.active.is_some()
                || p.digest != c.digest
                || self.open(profile)?.generation != p.generation
            {
                return Err(conflict());
            }
            state.active = Some(profile);
            p
        };
        let result = (|| {
            let ready = || {
                if cancel.load(Ordering::Acquire) {
                    Err(fail(Kind::Cancelled, "Criação cancelada."))
                } else {
                    Ok(())
                }
            };
            ready()?;
            let check = self.box_creator.validate(&p.spec)?;
            if check.image_present != p.check.image_present
                || check.warnings != p.check.warnings
                || check.free_bytes == Some(0)
                || check.free_bytes.is_some() != p.check.free_bytes.is_some()
            {
                return Err(conflict());
            }
            ready()?;
            let b = self.box_creator.create(&p.spec, cancel)?;
            ensure(
                !b.running
                    && b.name == p.spec.name
                    && identity(&b.name, &b.runtime, &b.container_id),
                "Resultado inesperado. Verifique se há uma caixa parcial.",
            )?;
            Ok(b)
        })();
        self.state.lock().unwrap().active = None;
        result
    }
}
