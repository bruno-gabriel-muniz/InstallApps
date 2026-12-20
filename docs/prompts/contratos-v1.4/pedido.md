# InstallApps — Contratos v1.4 e continuidade de desenvolvimento

## 1. Objetivo

Implementar os contratos v1.4 referentes ao ciclo de vida
dos scripts de instalação.

Aproveite esta etapa para aprimorar as instruções de
continuidade de desenvolvimento e gestão de contexto
presentes no AGENTS.md.

A versão de referência desta solicitação corresponde
ao commit cb68403.

Os contratos v1.3 e sua integração com a GUI v0.3
já foram concluídos.

Preserve as funcionalidades existentes.

## 2. Aprovação arquitetural

Aprovo o modelo conceitual apresentado em:

docs/development/contracts-v1.4-proposal.md

Autorizo as alterações contratuais necessárias para
implementar exclusivamente as operações, capacidades,
invocações, persistência, portabilidade, planejamento
e histórico descritos neste pedido.

Preserve as demais interfaces públicas.

Antes de alterar o código, registre o diff contratual
completo da v1.4 na documentação de desenvolvimento.

Caso surja uma necessidade de alteração pública fora
deste escopo, apresente a proposta adicional para Bruno
e prossiga com as tarefas independentes.

## 3. Organização e consumo

Priorize o agente Backend.

O coordenador será responsável pelos contratos públicos,
integração, documentação compartilhada e commits.

Não acione o agente GUI para redesenhar as interfaces
nesta etapa.

Permita somente adaptações de compatibilidade necessárias
para manter o workspace compilável e os consumidores
existentes funcionando.

Utilize as configurações atuais de Sol Medium.

Evite repetições de análises, leituras extensas e
verificações idênticas sobre o mesmo estado do código.

## 4. Aprimoramento do AGENTS.md

Revise a instrução atual sobre criação de checkpoints
quando a franquia estiver próxima do esgotamento.

Preserve a finalidade da regra e remova a obrigação de
solicitar ao usuário que acompanhe a franquia e avise
quando chegar a 20%.

Substitua a instrução por uma política de continuidade
orientada a etapas.

### Checkpoints

Utilize .codex/checkpoint.md como documento temporário
de continuidade para tarefas extensas.

Adicione exclusivamente esse caminho ao .gitignore
quando necessário.

Não versione o checkpoint.

Crie ou atualize o checkpoint:

- Após concluir uma etapa significativa de uma tarefa
  que ainda possui trabalho substancial pendente.
- Antes de interromper voluntariamente uma tarefa.
- Quando o usuário informar que a franquia está baixa.
- Quando houver indicação disponível de interrupção próxima.
- Quando surgir um bloqueio que impeça a continuidade.

Não atualize o checkpoint desnecessariamente após cada
comando ou alteração pequena.

Mantenha um documento conciso, preferencialmente com
até 500 palavras, contendo:

- Objetivo da tarefa.
- Caminho do prompt original.
- Branch e HEAD de referência.
- Etapas concluídas.
- Commits realizados.
- Alterações locais relevantes ainda não commitadas.
- Verificações executadas.
- Pendências e impedimentos.
- Próxima ação concreta.

Não inclua credenciais, dados pessoais, raciocínio interno,
logs completos ou cópias integrais de arquivos.

Ao iniciar uma sessão, verifique se existe um checkpoint.

Leia-o somente quando estiver relacionado à tarefa atual
ou quando houver solicitação de retomada.

Valide suas informações contra o estado real do Git.

O checkpoint não constitui autorização para continuar
automaticamente uma tarefa diferente da solicitada.

Remova o checkpoint correspondente ao concluir a tarefa.

Preserve checkpoints de outras tarefas que possam existir.

### Coordenação

Reforce as seguintes regras:

- Reutilizar evidências dos especialistas.
- Evitar repetir integralmente investigações delegadas.
- Não acionar especialistas para tarefas triviais.
- Priorizar testes direcionados durante o desenvolvimento.
- Realizar a integração e as verificações globais exigidas
  quando houver uma alteração relevante consolidada.
- Não reduzir critérios de qualidade para economizar tokens.

### Monitoramento

Preserve o acompanhamento incremental de tokens existente.

Utilize métricas diretamente disponíveis ou de obtenção
simples.

Não realize investigações extensas em logs históricos
exclusivamente para produzir o relatório de consumo,
salvo solicitação explícita do usuário.

Quando métricas estiverem indisponíveis, informe isso
de maneira concisa.

### Correção de instruções desatualizadas

Atualize desktop/AGENTS.md para reconhecer a GUI v0.3
e preservar as especificações aprovadas mais recentes,
mantendo as regras da v0.2 ainda aplicáveis.

Revise a referência à primeira versão funcional no
AGENTS.md raiz, adequando-a ao estágio atual do projeto.

Preserve as regras de aprovação contratual, privacidade,
histórico dos prompts e commits incrementais.

## 5. Contratos v1.4

Adote os seguintes modelos públicos.

### Operação

pub enum Operation {
    Install,
    Check,
    Uninstall,
}

### Capacidades

pub enum ScriptCapabilities {
    Legacy,
    FlagsV1 {
        check: bool,
        uninstall: bool,
    },
}

### Solicitação

pub struct OperationRequest {
    pub script: Id,
    pub expected_revision: Id,
    pub operation: Operation,
}

### Invocação

pub enum Invocation {
    NoArguments,
    Install,
    Check,
    Uninstall,
}

Adicione os derives, validações, Rustdoc e mecanismos
de compatibilidade necessários.

A invocação representa exclusivamente uma das formas
fechadas de chamada do Bash.

NoArguments corresponde a zero argumentos.

Install corresponde a --install.

Check corresponde a --check.

Uninstall corresponde a --uninstall.

Não aceite argumentos arbitrários provenientes da GUI.

Não represente os argumentos efetivos como uma string
livre fornecida pelo consumidor.

O núcleo deve derivar e validar a invocação efetiva
conforme operação, capacidades e modalidade do plano.

## 6. Declaração das capacidades

Associe as capacidades à revisão exata do script e
ao hash do Bash correspondente.

Implemente os mecanismos públicos mínimos necessários
para declarar, consultar e confirmar essas capacidades.

Scripts antigos devem ser tratados como Legacy.

Scripts novos escritos manualmente devem iniciar como
Legacy até declaração explícita de suporte ao protocolo.

Scripts produzidos pela IA exigem revisão humana antes
da habilitação das capacidades.

Scripts produzidos internamente podem receber capacidades
conhecidas quando houver comprovação de que o modelo
gerado permaneceu íntegro.

Nunca deduza suporte pela simples presença de palavras
ou flags no conteúdo Bash.

Alterações no código devem invalidar a confiança anterior
nas capacidades quando o conteúdo deixar de corresponder
à declaração revisada.

Uma restauração ou importação deve exigir nova conferência
local antes de habilitar operações adicionais.

Diferencie a declaração portátil de capacidades da
confirmação local dessa declaração.

Não confie em indicadores de aprovação recebidos de
arquivos importados.

## 7. Planejamento de operações

Preserve a operação plan existente para instalações
tradicionais e grupos.

Adicione à fachada uma operação equivalente a:

fn plan_operation(
    &self,
    profile: Id,
    request: OperationRequest,
) -> Result<Plan>;

Valide:

- Existência do perfil.
- Existência do script ativo.
- Correspondência da revisão esperada.
- Capacidades declaradas e confirmadas.
- Operação solicitada.
- Ambiente de execução.
- Identidade da Distrobox.
- Requisitos aplicáveis.
- Compatibilidade entre operação e invocação.

Scripts Legacy permitem instalação sem argumentos.

Scripts FlagsV1 permitem instalação individual
com --install.

Permita --check e --uninstall somente quando as
capacidades correspondentes estiverem habilitadas.

Instalações tradicionais e grupos continuam utilizando
zero argumentos conforme a proposta aprovada.

Não implemente desinstalação coletiva nesta versão.

## 8. Requisitos por operação

Avalie quais requisitos são necessários para cada operação.

Uma ferramenta utilizada exclusivamente durante a
instalação não deve impedir indevidamente a remoção
de um aplicativo.

Por exemplo, a ausência de curl não deve impedir a
remoção de um aplicativo quando o procedimento de
remoção não utiliza curl.

A operação --check deve poder informar dependências
ausentes sem ser bloqueada antecipadamente pelos mesmos
requisitos que pretende diagnosticar.

Preserve as verificações indispensáveis de destino,
identidade, compatibilidade e disponibilidade do Bash.

Caso seja necessário ampliar a representação pública
dos requisitos específicos por operação, documente
a proposta e o impacto antes de introduzir essa
ampliação adicional.

Não ignore silenciosamente bloqueios existentes.

## 9. Planos e consentimento

Acrescente a cada Step a operação e a invocação efetivas.

Inclua essas informações na composição do digest do plano.

Preserve as demais informações já vinculadas ao digest.

Uma autorização de instalação nunca poderá ser utilizada
para desinstalação ou verificação.

Revalide imediatamente antes da execução:

- Revisão e hash.
- Geração do perfil.
- Capacidades e confirmação local.
- Destino efetivo.
- Identidade do ambiente.
- Operação.
- Invocação.

Preserve consentimento de uso único.

Invalide planos anteriores quando houver alteração
relevante.

Mantenha cancelamento, timeout e exclusão mútua.

Verifique especialmente a reconstrução dos planos antes
da execução e de cada passo.

Ela deve preservar a operação originalmente solicitada,
sem reconstruir toda solicitação como uma instalação
tradicional.

## 10. Runner e infraestrutura

Adapte os supervisores de execução direta e Distrobox.

Passe os argumentos posicionais explicitamente ao Bash.

Não concatene argumentos ao código do script.

Não reescreva o conteúdo da revisão.

Não utilize eval ou interpretação adicional para
construir comandos a partir das flags.

Preserve os bytes originais do Bash revisado.

Verifique o comportamento de $0, $1 e $# em ambos
os ambientes.

Assegure que:

- Legacy recebe zero argumentos.
- Instalação tradicional recebe zero argumentos.
- Instalação explícita recebe exatamente --install.
- Verificação recebe exatamente --check.
- Desinstalação recebe exatamente --uninstall.

Não execute o script durante inspect.

A execução de --check continua sendo execução de
código Bash e exige revisão e autorização.

## 11. Persistência e histórico

Implemente migração transacional para os novos dados.

Preserve revisões, hashes, IDs, conteúdo e commits
Git existentes.

Associe capacidades à revisão correspondente.

Registre em cada Outcome a operação e a invocação
efetivamente utilizadas.

Resultados antigos devem ser identificados como
instalação tradicional sem argumentos.

Preserve resultados históricos sem identificação
confiável do script.

Não confunda sucesso de uma execução anterior com
comprovação do estado atual de instalação.

Não grave segredos ou novos dados pessoais nos logs.

## 12. Portabilidade

Atualize o formato portátil conforme a proposta v1.4.

Preserve importação dos formatos anteriores.

Exporte as declarações de capacidades associadas
às revisões correspondentes.

Valide estrutura, referências e hashes na importação.

Remapeie corretamente os IDs.

Exija revisão local das capacidades importadas.

Não transfira:

- Consentimentos.
- Planos pendentes.
- Histórico de execução.
- Vínculos locais de Distrobox.
- Confirmações locais das capacidades.
- Manifestos locais de instalação.

## 13. Segurança do ciclo de vida

Preserve as regras existentes para scripts produzidos
pelo InstallApps.

Verifique o comportamento do gerador Flatpak atual
para instalação, verificação e desinstalação.

A operação de remoção deve preservar:

- Dados pessoais.
- Configurações do usuário.
- Dependências compartilhadas.
- Instalações preexistentes não atribuíveis ao script.

Nunca apresente a declaração FlagsV1 como garantia
de comportamento seguro.

A aplicação não pode garantir que um Bash arbitrário
respeitará a operação solicitada.

## 14. Testes

Implemente testes comportamentais para:

- Scripts Legacy.
- FlagsV1 com diferentes capacidades.
- Declaração e confirmação local.
- Invalidação após alteração do Bash.
- Operações indisponíveis.
- Revisão esperada desatualizada.
- Alteração do destino.
- Digest diferente entre operações.
- Tentativa de reutilização do consentimento.
- Preservação da operação durante a revalidação.
- Argumentos recebidos pelos dois supervisores.
- Verificação estática sem execução.
- Instalações em grupo sem argumentos.
- Cancelamento e falhas parciais.
- Histórico de operações.
- Migração do banco v1.3.
- Importação e exportação de versões anteriores.
- Importação de declarações adulteradas.
- Preservação de arquivos e instalações preexistentes.

Utilize ambientes temporários, runtime simulado e
scripts de teste controlados.

Não execute instalações ou desinstalações reais.

Atualize o consumidor externo e a referência congelada
para a versão v1.4 aprovada.

## 15. Qualidade

Preserve os limites de cobertura vigentes.

A última referência disponível registrou:

- 75 testes Rust aprovados.
- Core com 96,69%.
- Infra com 92,69%.
- Desktop com 86,52%.
- Workspace com 89,98%.

Esses números representam resultados históricos.

Preserve a coleta dos perfis LLVM das jornadas GTK.

Não enfraqueça testes ou critérios de cobertura.

Evite repetir a galeria visual completa quando nenhuma
alteração visual relevante tiver sido realizada.

Execute as verificações de integração necessárias
para garantir a compatibilidade do workspace.

## 16. Documentação e commits

Atualize a documentação técnica, os contratos, o
histórico de prompts e as instruções dos agentes.

Registre este pedido integralmente no histórico
de desenvolvimento.

Faça commits incrementais e semanticamente coerentes,
seguindo Conventional Commits em inglês.

Mantenha a alteração das regras dos agentes separada
das alterações funcionais.

Não realize push.

## 17. Entrega

Apresente um relatório conciso contendo:

- Alterações nas instruções dos agentes.
- Contratos v1.4 efetivamente implementados.
- Estratégia de migração.
- Compatibilidade com scripts antigos.
- Funcionamento dos supervisores.
- Resultados dos testes e cobertura.
- Commits realizados.
- Pendências contratuais.
- Operações disponíveis para integração futura da GUI.
- Consumo incremental dos agentes, quando disponível.

Não encerre a tarefa enquanto existirem atividades
independentes autorizadas e executáveis.
