# Contratos v1.4 · Ciclo de vida de scripts

Há duas decisões diferentes. Primeiro, a pessoa confere o que aquela versão do script sabe fazer. Depois, escolhe se autoriza uma execução concreta. Mudar a versão exige uma nova conferência.

Bruno aprovou o [modelo conceitual v1.4](contracts-v1.4-proposal.md) para a implementação a partir de `cb68403`. O [diff público completo](contracts-v1.4.patch) registra as alterações em relação a esse commit.

## Declaração e confirmação

`capabilities(profile, script, revision)` consulta o estado por revisão, inclusive após ela sair da posição ativa. Uma revisão sem registro tem declaração implícita Legacy e não requer confirmação para instalar. `declare_capabilities` grava a declaração da revisão ativa e limpa a confirmação local. `confirm_capabilities` exige a mesma declaração, incluindo revisão e SHA-256 do Bash, e a geração esperada. As duas gravações atualizam a geração e revogam planos pendentes. Edição e restauração por novo salvamento criam outra revisão com capacidades Legacy. Rascunhos manuais, da IA e do gerador Flatpak seguem a declaração explícita neste fluxo. Uma declaração FlagsV1 descreve a interface esperada. Bash arbitrário pode ignorá-la.

## Planejamento e requisitos

| Entrada | Capacidade | Operação | Argumentos |
|---|---|---|---|
| `plan` individual ou grupo | qualquer | Install | zero |
| `plan_operation` | Legacy ou FlagsV1 pendente | Install | zero |
| `plan_operation` | FlagsV1 confirmado | Install | `--install` |
| `plan_operation` | FlagsV1 confirmado com a opção ativa | Check ou Uninstall | `--check` ou `--uninstall` |

As demais combinações são recusadas. A revisão esperada deve coincidir com a ativa. O núcleo conserva o pedido original durante a validação de consentimento e antes de cada passo. O digest inclui operação e invocação junto dos campos anteriores. O consentimento é de uso único. Os supervisores passam cada argumento como valor posicional e preservam o Bash revisado.

A lista preexistente `Target.requires` continua bloqueando a instalação quando houver ferramentas ausentes. Para Check e Uninstall, o plano informa que a lista se aplica à instalação e mantém as verificações de identidade, destino, distribuição, arquitetura, Bash e sintaxe. O script é responsável por diagnosticar e respeitar seus requisitos de verificação e remoção. Essa política usa o contrato existente do ambiente e dispensa novos campos de requisitos. `inspect` permanece uma análise estática. Check executa Bash e exige o mesmo consentimento das demais operações.

## Persistência e portabilidade

A migração SQLite 003 cria o armazenamento de declarações e confirmações por perfil e revisão e atualiza o histórico em uma transação. Resultados antigos assumem Install e NoArguments, inclusive quando o script original não pode ser identificado. IDs, hashes, Bash e commits existentes são preservados.

O formato portátil JSON 2 grava por versão o campo opcional `capabilities`, com revisão, SHA-256 e protocolo declarado. O formato 1 continua legível como Legacy. A importação valida os IDs, a associação do campo à versão e o hash dos bytes do Bash, depois remapeia os IDs das declarações. Uma declaração importada começa pendente de confirmação local. Vínculos locais, manifestos Flatpak, confirmações, planos, consentimentos e histórico ficam no ambiente de origem.
