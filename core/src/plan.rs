use super::*;
use std::collections::HashSet;
use std::sync::atomic::Ordering;

fn ordered(ids: &[Id]) -> Vec<Id> {
    let mut seen = HashSet::new();
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}
fn digest(plan: &Plan) -> String {
    let mut p = plan.clone();
    p.digest.clear();
    hash(&serde_json::to_vec(&p).expect("plano serializável"))
}

pub(super) struct ReviewedPlan {
    plan: Plan,
    request: Option<OperationRequest>,
}

fn invocation(
    request: Option<OperationRequest>,
    revision: &Revision,
    capabilities: RevisionCapabilities,
) -> Result<(Operation, Invocation)> {
    let Some(request) = request else {
        return Ok((Operation::Install, Invocation::NoArguments));
    };
    if request.expected_revision != revision.id {
        return Err(conflict());
    }
    let invocation = match (request.operation, capabilities.declaration.capabilities) {
        (Operation::Install, ScriptCapabilities::FlagsV1 { .. })
            if capabilities.locally_confirmed =>
        {
            Invocation::Install
        }
        (Operation::Install, _) => Invocation::NoArguments,
        (Operation::Check, ScriptCapabilities::FlagsV1 { check: true, .. })
            if capabilities.locally_confirmed =>
        {
            Invocation::Check
        }
        (
            Operation::Uninstall,
            ScriptCapabilities::FlagsV1 {
                uninstall: true, ..
            },
        ) if capabilities.locally_confirmed => Invocation::Uninstall,
        _ => {
            return Err(fail(
                Kind::Unavailable,
                "Operação não confirmada para esta revisão.",
            ));
        }
    };
    Ok((request.operation, invocation))
}

impl Service {
    fn step(&self, id: Id, s: &Script, request: Option<OperationRequest>) -> Result<Step> {
        let revision = s.head.clone();
        ensure(
            self.db.versions(id, s.id)?.first() == Some(&revision),
            "Histórico divergente.",
        )?;
        let (operation, invocation) = invocation(
            request,
            &revision,
            self.revision_capabilities(id, &revision)?,
        )?;
        let site = self.resolve_draft(
            id,
            s.id,
            revision.content.target.destination,
            &BoxSelection::Keep,
        )?;
        let mut draft = revision.content.clone();
        let installation_requirements = if operation == Operation::Install {
            vec![]
        } else {
            std::mem::take(&mut draft.target.requires)
        };
        let mut check = self.env.check(&site, &draft)?;
        if !installation_requirements.is_empty() {
            check.warnings.push(format!(
                "Requisitos aplicados somente à instalação: {}.",
                installation_requirements.join(", ")
            ));
        }
        Ok(Step {
            revision,
            site,
            check,
            operation,
            invocation,
        })
    }
    fn build(
        &self,
        id: Id,
        profile: Id,
        ids: &[Id],
        request: Option<OperationRequest>,
    ) -> Result<Plan> {
        ensure(!ids.is_empty(), "Selecione pelo menos um script.")?;
        let snap = self.open(profile)?;
        let host = self.detect()?;
        let mut steps = vec![];
        for i in ordered(ids) {
            let s = snap
                .data
                .scripts
                .iter()
                .find(|s| s.id == i)
                .ok_or_else(missing)?;
            steps.push(self.step(profile, s, request)?);
        }
        let mut p = Plan {
            id,
            profile,
            generation: snap.generation,
            host,
            steps,
            digest: String::new(),
            timeout_secs: snap.data.settings.timeout_secs,
        };
        p.digest = digest(&p);
        Ok(p)
    }
    pub(super) fn review(
        &self,
        profile: Id,
        ids: &[Id],
        request: Option<OperationRequest>,
    ) -> Result<Plan> {
        let mut state = self.state.lock().unwrap();
        state.plans.remove(&profile);
        if state.active.is_some() {
            return Err(conflict());
        }
        let p = self.build((self.id)(), profile, ids, request)?;
        state.plans.insert(
            profile,
            ReviewedPlan {
                plan: p.clone(),
                request,
            },
        );
        Ok(p)
    }
    pub(super) fn start(
        &self,
        c: Consent,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(Event),
    ) -> Result<Run> {
        let reviewed = {
            let mut state = self.state.lock().unwrap();
            let profile = *state
                .plans
                .iter()
                .find(|(_, reviewed)| reviewed.plan.id == c.plan)
                .map(|(i, _)| i)
                .ok_or_else(conflict)?;
            let reviewed = state.plans.remove(&profile).unwrap();
            let p = &reviewed.plan;
            if state.active.is_some() || p.digest != c.digest {
                return Err(conflict());
            }
            let ids: Vec<_> = p.steps.iter().map(|s| s.revision.script).collect();
            if self.build(p.id, profile, &ids, reviewed.request)? != *p {
                return Err(conflict());
            }
            ensure(
                p.steps.iter().all(|s| s.check.blockers.is_empty()),
                "Resolva os bloqueios antes de executar a operação.",
            )?;
            state.active = Some(profile);
            reviewed
        };
        let result = self.sequence(&reviewed, cancel, emit);
        self.state.lock().unwrap().active = None;
        result
    }
    fn sequence(
        &self,
        reviewed: &ReviewedPlan,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(Event),
    ) -> Result<Run> {
        use Status::*;
        let p = &reviewed.plan;
        let mut run = Run {
            id: (self.id)(),
            profile: p.profile,
            started_utc: (self.now)(),
            ended_utc: None,
            status: Running,
            results: p
                .steps
                .iter()
                .map(|s| Outcome {
                    script: s.revision.script,
                    revision: s.revision.id,
                    destination: s.revision.content.target.destination,
                    operation: s.operation,
                    invocation: s.invocation,
                    status: Pending,
                    code: None,
                    log: String::new(),
                })
                .collect(),
        };
        for (i, step) in p.steps.iter().enumerate() {
            run.results[i].status = Running;
            self.db.record(&run)?;
            emit(Event::Started(step.revision.id));
            let mut out = run.results[i].clone();
            if cancel.load(Ordering::Acquire) {
                out.status = Cancelled
            } else if self
                .build(p.id, p.profile, &[step.revision.script], reviewed.request)
                .map_or(true, |q| {
                    q.generation != p.generation || q.host != p.host || q.steps[0] != *step
                })
            {
                out.status = Failed;
                out.log = "Ambiente ou versão mudou. Revise novamente.".into();
            } else {
                match self.runner.run(step, p.timeout_secs, cancel, &mut |text| {
                    emit(Event::Output {
                        revision: step.revision.id,
                        text,
                    })
                }) {
                    Ok(result) => out = result,
                    Err(e) => {
                        out.status = Failed;
                        out.log = e.message
                    }
                }
            }
            run.results[i] = out.clone();
            emit(Event::Finished(out.clone()));
            if out.status != Succeeded {
                run.status = out.status;
                for r in &mut run.results[i + 1..] {
                    r.status = Skipped
                }
                break;
            }
            self.db.record(&run)?;
        }
        if run.status == Running {
            run.status = Succeeded
        }
        run.ended_utc = Some((self.now)());
        self.db.record(&run)?;
        Ok(run)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
    #[test]
    fn keeps_first(ids in prop::collection::vec(0u128..20,0..100)){
    let all:Vec<_>=ids.into_iter().map(Id::from_u128).collect();
    let first:Vec<_>=all.iter().enumerate().filter(|(i,x)|!all[..*i].contains(x)).map(|(_,x)|*x).collect();
    prop_assert_eq!(ordered(&all),first);
    }
    }
}
