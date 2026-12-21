use super::*;

pub(super) fn operation_label(operation: Operation) -> &'static str {
    match operation {
        Operation::Install => "Instalar",
        Operation::Check => "Verificar instalação",
        Operation::Uninstall => "Desinstalar",
    }
}

pub(super) fn archive_question(name: &str) -> String {
    format!(
        "Arquivar {name} e remover dos grupos? O histórico permanece. Arquivar o script não desinstala o aplicativo."
    )
}

pub(super) fn pending(state: &RevisionCapabilities) -> bool {
    state.declaration.capabilities != ScriptCapabilities::Legacy && !state.locally_confirmed
}

pub(super) fn summary(state: &RevisionCapabilities) -> &'static str {
    if pending(state) {
        "Operações padronizadas · aguardando conferência local"
    } else if state.locally_confirmed {
        "Operações padronizadas · conferidas neste perfil"
    } else {
        "Script tradicional · instalação sem argumentos"
    }
}

pub(super) fn declares(state: &RevisionCapabilities, operation: Operation) -> bool {
    match (state.declaration.capabilities, operation) {
        (_, Operation::Install) => true,
        (ScriptCapabilities::FlagsV1 { check, .. }, Operation::Check) => check,
        (ScriptCapabilities::FlagsV1 { uninstall, .. }, Operation::Uninstall) => uninstall,
        _ => false,
    }
}

pub(super) fn unavailable(
    state: &RevisionCapabilities,
    operation: Operation,
) -> Option<&'static str> {
    if operation == Operation::Install {
        None
    } else if state.declaration.capabilities == ScriptCapabilities::Legacy {
        Some("Script tradicional sem suporte declarado para esta operação.")
    } else if !declares(state, operation) {
        Some("Esta capacidade ainda não foi declarada nesta revisão.")
    } else if !state.locally_confirmed {
        Some("A capacidade declarada aguarda conferência local.")
    } else {
        None
    }
}

#[cfg(test)]
fn supports(state: &RevisionCapabilities, operation: Operation) -> bool {
    unavailable(state, operation).is_none()
}

// As capacidades só alteram o Snapshot. Preserve o contexto e o histórico já carregados.
pub(super) fn update_capabilities(
    u: &Ui,
    profile: Id,
    stage: &'static str,
    save: impl FnOnce(&Api) -> Result<Snapshot> + Send + 'static,
    done: impl FnOnce(&Ui) + 'static,
) {
    if u.running.borrow().is_some() {
        u.say("Aguarde a execução ou interrompa antes de alterar capacidades.");
        return;
    }
    u.task_delivery(
        move |api| {
            save(&api).map_err(|mut error| {
                error.message = format!("{stage}. {}", error.message);
                error
            })
        },
        move |u, snapshot, current| {
            let data = u.data();
            if data.profile.id == profile && data.snap.generation <= snapshot.generation {
                let mut model = (*data).clone();
                model.snap = snapshot;
                u.install(model);
                if current {
                    done(u);
                }
            }
        },
    );
}

pub(super) fn confirm(
    u: &Ui,
    profile: Id,
    revision: &Revision,
    state: &RevisionCapabilities,
    done: impl Fn(&Ui) + 'static,
) {
    let data = u.data();
    if !pending(state)
        || data.profile.id != profile
        || !data
            .scripts
            .iter()
            .any(|s| s.id == revision.script && s.head.id == revision.id)
    {
        u.say("A conferência exige uma declaração pendente da revisão ativa.");
        return;
    }
    let ScriptCapabilities::FlagsV1 {
        check: verify,
        uninstall,
    } = state.declaration.capabilities
    else {
        return;
    };
    let generation = data.snap.generation;
    let script = revision.script;
    let declaration = state.declaration.clone();
    let (dialog, page) = u.dialog("Conferir capacidades");
    page.identify(&revision.content.name);
    dialog.set_default_size(600, 520);
    heading(&page, &revision.content.name);
    label(
        &page,
        &format!("Revisão {}\nSHA-256 {}", revision.id, declaration.sha256),
    )
    .set_selectable(true);
    let mut operations = vec![(Operation::Install, "--install")];
    if verify {
        operations.push((Operation::Check, "--check"));
    }
    if uninstall {
        operations.push((Operation::Uninstall, "--uninstall"));
    }
    for (operation, argument) in operations {
        label(
            &page,
            &format!("{} · {argument}", operation_label(operation)),
        );
    }
    label(&page, "A declaração descreve o comportamento esperado. Bash arbitrário pode ignorar os argumentos e desrespeitar a declaração. Confira o código integral antes de confirmar.")
        .add_css_class("warning");
    area(&page, "Código Bash integral", &revision.content.bash, false);
    let approved = check(
        page.actions(),
        "Conferi o código e as operações declaradas",
        false,
    );
    let done = Rc::new(done);
    dialog_actions(&dialog, &page, "Cancelar", |bar| {
        let accept = primary(
            bar,
            "Confirmar capacidades",
            cb!(u,dialog,approved,done=>{
                if !approved.is_active() { return; }
                approved.set_active(false);
                dialog.close();
                let declaration = declaration.clone();
                let done = done.clone();
                update_capabilities(&u, profile, "Falha ao confirmar capacidades", move |api| {
                    api.confirm_capabilities(profile, generation, script, declaration)
                }, move |u| done(u));
            }),
        );
        accept.set_sensitive(false);
        approved.connect_toggled(move |w| accept.set_sensitive(w.is_active()));
    });
    dialog.present();
}

#[test]
fn optional_operations_require_the_exact_local_confirmation() {
    for capabilities in [
        ScriptCapabilities::Legacy,
        ScriptCapabilities::FlagsV1 {
            check: true,
            uninstall: false,
        },
        ScriptCapabilities::FlagsV1 {
            check: false,
            uninstall: true,
        },
        ScriptCapabilities::FlagsV1 {
            check: true,
            uninstall: true,
        },
    ] {
        let mut state = RevisionCapabilities {
            declaration: CapabilityDeclaration {
                revision: Id::nil(),
                sha256: String::new(),
                capabilities,
            },
            locally_confirmed: false,
        };
        assert!(supports(&state, Operation::Install));
        assert!(!supports(&state, Operation::Check));
        assert!(!supports(&state, Operation::Uninstall));
        state.locally_confirmed = true;
        assert_eq!(
            supports(&state, Operation::Check),
            matches!(
                capabilities,
                ScriptCapabilities::FlagsV1 { check: true, .. }
            )
        );
        assert_eq!(
            supports(&state, Operation::Uninstall),
            matches!(
                capabilities,
                ScriptCapabilities::FlagsV1 {
                    uninstall: true,
                    ..
                }
            )
        );
    }
}
