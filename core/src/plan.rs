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

impl Service {
    pub(super) fn site(&self, id: Id, dest: Destination) -> Result<ExecutionSite> {
        let selected = if dest == Destination::Distrobox {
            let name = self
                .context(id)?
                .preferred_box
                .ok_or_else(|| fail(Kind::Missing, "Escolha uma caixa em Minha máquina."))?;
            Some(
                self.boxes()?
                    .into_iter()
                    .find(|b| b.name == name && b.running)
                    .ok_or_else(|| {
                        fail(
                            Kind::Unavailable,
                            "Caixa ausente ou parada. Inicie-a e verifique novamente.",
                        )
                    })?,
            )
        } else {
            None
        };
        self.env.resolve(dest, selected.as_ref())
    }
    fn step(&self, id: Id, s: &Script) -> Result<Step> {
        let revision = s.head.clone();
        ensure(
            self.db.versions(id, s.id)?.first() == Some(&revision),
            "Histórico divergente.",
        )?;
        let site = self.site(id, revision.content.target.destination)?;
        let check = self.env.check(&site, &revision.content)?;
        Ok(Step {
            revision,
            site,
            check,
        })
    }
    fn build(&self, id: Id, profile: Id, ids: &[Id]) -> Result<Plan> {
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
            steps.push(self.step(profile, s)?);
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
    pub(super) fn review(&self, profile: Id, ids: &[Id]) -> Result<Plan> {
        let mut state = self.state.lock().unwrap();
        state.plans.remove(&profile);
        if state.active.is_some() {
            return Err(conflict());
        }
        let p = self.build((self.id)(), profile, ids)?;
        state.plans.insert(profile, p.clone());
        Ok(p)
    }
    pub(super) fn start(
        &self,
        c: Consent,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(Event),
    ) -> Result<Run> {
        let p = {
            let mut state = self.state.lock().unwrap();
            let profile = *state
                .plans
                .iter()
                .find(|(_, p)| p.id == c.plan)
                .map(|(i, _)| i)
                .ok_or_else(conflict)?;
            let p = state.plans.remove(&profile).unwrap();
            if state.active.is_some() || p.digest != c.digest {
                return Err(conflict());
            }
            let ids: Vec<_> = p.steps.iter().map(|s| s.revision.script).collect();
            if self.build(p.id, profile, &ids)? != p {
                return Err(conflict());
            }
            ensure(
                p.steps.iter().all(|s| s.check.blockers.is_empty()),
                "Resolva os bloqueios antes de instalar.",
            )?;
            state.active = Some(profile);
            p
        };
        let result = self.sequence(&p, cancel, emit);
        self.state.lock().unwrap().active = None;
        result
    }
    fn sequence(&self, p: &Plan, cancel: &AtomicBool, emit: &mut dyn FnMut(Event)) -> Result<Run> {
        use Status::*;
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
                .build(p.id, p.profile, &[step.revision.script])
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
