use super::*;

pub(super) fn matches_revision(declaration: &CapabilityDeclaration, revision: &Revision) -> bool {
    declaration.revision == revision.id && declaration.sha256 == revision.sha256
}

impl Service {
    pub(super) fn revision_capabilities(
        &self,
        profile: Id,
        revision: &Revision,
    ) -> Result<RevisionCapabilities> {
        ensure(
            hash(revision.content.bash.as_bytes()) == revision.sha256,
            "O Bash não corresponde ao hash da revisão.",
        )?;
        let stored = self.db.revision_capabilities(profile, revision.id)?;
        match stored {
            Some(stored) => {
                ensure(
                    matches_revision(&stored.declaration, revision),
                    "A declaração não corresponde à revisão.",
                )?;
                Ok(stored)
            }
            None => Ok(RevisionCapabilities {
                declaration: CapabilityDeclaration {
                    revision: revision.id,
                    sha256: revision.sha256.clone(),
                    capabilities: ScriptCapabilities::Legacy,
                },
                locally_confirmed: false,
            }),
        }
    }

    pub(super) fn update_capabilities(
        &self,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
        confirm: bool,
    ) -> Result<Snapshot> {
        let mut state = self.state.lock().unwrap();
        let data = self.writable(&state, profile, generation)?;
        let head = &data
            .scripts
            .iter()
            .find(|s| s.id == script)
            .ok_or_else(missing)?
            .head;
        if declaration.revision != head.id {
            return Err(conflict());
        }
        ensure(
            matches_revision(&declaration, head),
            "O hash da declaração não corresponde à revisão.",
        )?;
        ensure(
            self.db.versions(profile, script)?.first() == Some(head),
            "Histórico divergente.",
        )?;
        let stored = self.revision_capabilities(profile, head)?;
        if confirm {
            ensure(
                declaration.capabilities != ScriptCapabilities::Legacy
                    && stored.declaration == declaration,
                "Declare as capacidades desta revisão antes de confirmá-las.",
            )?;
        }
        let saved = self.db.set_revision_capabilities(
            profile,
            generation,
            &RevisionCapabilities {
                declaration,
                locally_confirmed: confirm,
            },
        )?;
        state.plans.remove(&profile);
        state.box_plans.remove(&profile);
        Ok(saved)
    }
}
