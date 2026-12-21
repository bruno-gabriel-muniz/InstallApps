use super::*;

pub(super) const MODEL: &str = include_str!("../../core/src/preamble.txt");
pub(super) const GIT_HINT: &str = "Prefira Flatpak de usuário. Se usar Git, confirme a origem na documentação oficial, registre links e versão e verifique a assinatura ou evidência equivalente com uma referência confiável. Um nome parecido ou uma tag não comprovam autoria. Peça a referência se faltar confirmação. Relatos da IA são sugestões e precisam de conferência.";

pub(super) const RESPONSE_LEVELS: [&str; 3] = ["Resumida", "Guiada", "Técnica"];

pub(super) fn summary(operations: ScriptCapabilities) -> String {
    match operations {
        ScriptCapabilities::Legacy => "Instalação sem argumentos".into(),
        ScriptCapabilities::FlagsV1 { check, uninstall } => {
            let mut labels = vec!["Instalação", "Ajuda"];
            if check {
                labels.push("Verificação");
            }
            if uninstall {
                labels.push("Remoção");
            }
            labels.join(" · ")
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Style {
    pub operations: ScriptCapabilities,
    pub response: u32,
}

impl Style {
    pub fn instruction(self) -> String {
        let operations = match self.operations {
            ScriptCapabilities::Legacy => "Implemente somente instalação sem argumentos.".into(),
            ScriptCapabilities::FlagsV1 { check, uninstall } => {
                let mut operations = String::from(
                    "Aceite uma operação por vez. Instale sem argumentos ou com --install. Ofereça --help com as operações e seus efeitos.",
                );
                if check {
                    operations
                        .push_str(" Implemente --check para verificar sem alterar o sistema.");
                }
                if uninstall {
                    operations.push_str(" Implemente --uninstall apenas para artefatos comprovadamente instalados pelo script. Preserve dados e componentes preexistentes.");
                }
                operations
            }
        };
        let response = match self.response {
            0 => "Resumida. Seja breve.",
            2 => "Técnica. Detalhe requisitos e decisões técnicas.",
            _ => "Guiada. Explique os passos e os efeitos em linguagem acessível.",
        };
        format!(
            "Operações solicitadas\n{operations} Confira dependências e compatibilidade antes de fazer alterações. Preserve os dados e rejeite argumentos imprevistos. Peça esclarecimento sobre requisitos decisivos ausentes.\n\nNível da resposta · {response} Sempre inclua avisos essenciais de segurança, impactos e limitações."
        )
    }

    pub fn conflicts(self, preamble: &str) -> bool {
        // Detect known old templates and explicit flags outside the requested
        // protocol. The complete custom text remains available for review.
        if preamble.contains("Todo novo script de instalação aceita uma operação por vez.") {
            return true;
        }
        let (install, check, uninstall) = match self.operations {
            ScriptCapabilities::Legacy => (false, false, false),
            ScriptCapabilities::FlagsV1 { check, uninstall } => (true, check, uninstall),
        };
        [
            ("--install", install),
            ("--help", install),
            ("--check", check),
            ("--uninstall", uninstall),
            ("--update", false),
            ("--check-update", false),
        ]
        .into_iter()
        .any(|(flag, allowed)| !allowed && preamble.contains(flag))
    }
}

#[test]
fn instructions_follow_the_selected_protocol_and_response_level() {
    let legacy = Style {
        operations: ScriptCapabilities::Legacy,
        response: 0,
    };
    let text = legacy.instruction();
    assert!(text.contains("instalação sem argumentos") && text.contains("Resumida"));
    assert!(text.contains("avisos essenciais"));
    assert!(!text.contains("--"));
    for check in [false, true] {
        for uninstall in [false, true] {
            let style = Style {
                operations: ScriptCapabilities::FlagsV1 { check, uninstall },
                response: 2,
            };
            let text = style.instruction();
            assert!(text.contains("--install") && text.contains("--help"));
            assert!(text.contains("Técnica") && !text.contains("--update"));
            assert_eq!(text.contains("--check"), check);
            assert_eq!(text.contains("--uninstall"), uninstall);
            assert_eq!(style.conflicts("O script deve aceitar --check"), !check);
            assert_eq!(style.conflicts("Exija --uninstall"), !uninstall);
            assert!(style.conflicts("Use --check-update"));
            assert!(!style.conflicts(MODEL));
        }
    }
}
