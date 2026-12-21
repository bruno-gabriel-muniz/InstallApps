# Proposta v1.5 · Aplicativos da biblioteca e preferências da IA

Proposta para aprovação separada de A, B e C. O contrato vigente é v1.4.
O diagnóstico por origem segue em proposta própria. A manutenção do InstallApps
passou à proposta v1.6. A revisão anterior discutia acrescentar `Operation::Update`,
uma alternativa preservada abaixo para comparação.
[Contrato vigente](contracts-v1.4.md) · [Diagnóstico por origem](catalog-diagnostics-proposal.md) · [Manutenção](contracts-v1.6-proposal.md) · [Roteiro](contracts-roadmap.md)

## A · Revisar instalação ou atualização

### Problema, cenário e limite atual

Ana quer usar o mesmo botão para preparar o editor no host novo e manter o do
host atual em dia. Hoje `plan` invoca instalação sem argumentos e
`plan_operation` escolhe a invocação de uma revisão pelos dados de v1.4.
`Check` roda o Bash conferido. `Step` e `Outcome` representam operação,
invocação e execução, mas carecem de um efeito previsto e de evidência do
estado. O Flatpak preparado em Explorar hoje gera Bash com referência completa
e registro local de propriedade para remoção. Seu preparo consulta AppStream
e identidade do remoto, que podem mudar antes da execução.
[Planejamento atual](../../core/src/plan.rs) · [Catálogo e preparo Flatpak](contracts.md#catálogo-e-preparo-flatpak)

### Comportamento e alternativas

A biblioteca oferece **Revisar instalação / atualização** e **Remover**.
No novo protocolo, a primeira ação abre uma revisão com destino, origem,
versão observada, candidata e efeito previsto. Em dia, abre o resultado da
revisão sem iniciar execução. Indique a razão de indisponibilidade da remoção.
Para scripts existentes, o primeiro botão abre a revisão de instalação atual,
com a operação efetiva descrita. Mantenha a verificação Bash como ação
secundária explícita, quando declarada. Apagar o item da biblioteca continua
distinto de remover o aplicativo.

Recomenda-se manter `Operation::{Install, Check, Uninstall}` e acrescentar
`ScriptCapabilities::ConvergentV1 { check, uninstall }`. A semântica de
instalação convergente pertence à declaração da revisão, confirmada localmente.
Uma operação `Update` separada daria uma intenção adicional para consumidores,
com outra capacidade, argumento, serialização, armazenamento e combinações
de consentimento. Serve se um consumidor precisar autorizar atualizações
exclusivas, sem permitir instalação inicial. O cenário acima pede uma intenção
única com efeito revisado, o que dispensa a nova operação e uma nova flag.

| Invocação | Legacy e FlagsV1 | ConvergentV1 conferido |
| --- | --- | --- |
| Sem argumentos | Preserva uso de `plan`, inclusive em grupos. Também é o caminho de instalação de Legacy e FlagsV1 pendente em `plan_operation`. | Equivale a `--install` no uso manual do script. A fachada usa `--install` explícito. A revisão nova fica bloqueada sem confirmação, inclusive no planejador legado. |
| `--install` | Mantém a instalação explícita já definida para FlagsV1 conferido. | Instala se ausente, atualiza só para candidata compatível e superior aprovada, preserva a instalação em dia e encerra com explicação se as condições falharem. |
| `--check` | Mantém a verificação declarada em FlagsV1, com consentimento. | Opcional e destinado a diagnóstico. O script deve consultar sem alterar o sistema. Qualquer execução exige consentimento próprio, inclusive dentro de uma jornada de grupo. |
| `--uninstall` | Mantém o comportamento v1.4, se declarado e conferido. | Disponível se declarada e conferida. Exige prova de propriedade e a implantação esperada. Preserva dados e componentes preexistentes ou compartilhados. |
| `--help` | Mantém o que cada script oferece no terminal. | Ajuda humana sem efeitos esperados. A GUI mostra ajuda a partir das capacidades e jamais invoca a flag para descobrir o protocolo. |

O Bash novo recusa argumentos extras ou desconhecidos. O planejador legado
continua a tratar Legacy e FlagsV1 da mesma forma e encaminha ConvergentV1 ao
novo fluxo por meio de erro específico. Assim um consumidor antigo sempre
falha com segurança ao encontrar uma revisão que exige o novo plano.

### Estado observado, efeito e resultado

| Estado observado | Critério | Efeito de Install |
| --- | --- | --- |
| Ausente | Consulta bem-sucedida confirma ausência da identidade no destino. | Instalar candidata compatível e fixada. |
| Instalado | Instalação identificada, comparação conclusiva ainda indisponível. | Suspender se a ordem ou a propriedade não puder ser demonstrada. |
| Atualizado | Instalação igual à candidata ou comprovadamente mais recente. | Preservar. Quando mais recente, explicar que a candidata seria um downgrade. |
| Atualização disponível | Candidata superior, compatível e vinculada à instalação observada. | Atualizar quando a propriedade e a origem permitirem. |
| Desconhecido | Evidência ausente, conflitante ou insuficiente. | Explicar a lacuna. Oferecer execução condicional somente dentro dos limites abaixo. |
| Incompatível | Evidência de arquitetura, ramo, destino ou requisito incompatível. | Bloquear com causa. |
| Falha de consulta | O mecanismo de observação falhou, expirou ou devolveu dados inválidos. | Bloquear e oferecer nova consulta. Cancelamento é interrupção da consulta, sem inferência de estado. |

Identidade do aplicativo, implantação, propriedade, versão e origem são dados
distintos. Use ordenação definida pela fonte confiável. IDs de commits Flatpak
diferentes, nomes de tags ou strings de versão soltas não provam precedência.
Troca de ramo ou origem é outro caso de uso. Uma revisão de instalação pode
planejar `Instalar`, `Atualizar`, `Preservar`, `Condicional` ou `Bloquear`.
Uma de remoção planeja `Remover` se houver evidência suficiente. O histórico
guarda o efeito e a evidência pós-execução separadamente. Um processo com
saída zero pode ter resultado de processo bem-sucedido e efeito não verificado.
Uma falha ou cancelamento pode deixar efeitos parciais. Qualquer verificação
futura usa evidência do destino e jamais repete a operação automaticamente.

Recomenda-se adiar uma resposta estruturada de `--check`. A saída limitada
existente se destina à pessoa. Código de saída informa o resultado do processo.
Texto, JSON impresso, código zero e sugestões de IA deixam o efeito **sem
verificação**. Metadados tipados de um adaptador gerenciado podem preencher
a observação e o resultado sem executar Bash. Um diagnóstico Bash autorizado
fica no histórico como `Check`, sem promover suas alegações a evidência
gerenciada e sem conceder permissão para instalar ou remover.

### Consentimento, mudanças e limites

- Preserve confirmação por perfil, revisão e SHA-256 dos bytes, geração do
  catálogo, escopo do perfil, identidade do host ou da caixa em execução,
  prazo, cancelamento e histórico. Ao confirmar, consuma o plano uma vez,
  inclusive se a revalidação falhar. Nenhuma execução tácita.
- Vincule ao digest o pedido, ordem, invocação, revisão, origem (inclusive
  âncora), identidade e estado local esperado, destino e seu ambiente, versão
  e identidade imutável do artefato, efeitos possíveis e motivos de passos
  omitidos. Antes do efeito, compare candidata, origem, artefato, ambiente e
  instalação local com os valores aprovados. Qualquer mudança invalida os
  passos afetados, interrompe a fila e exige nova prévia e nova confirmação.
  Preserve os resultados já registrados. Uma candidata retirada também
  invalida a operação. O perfil nunca transfere seu plano para outro.
- Para Flatpak gerenciado, uma implementação futura deve vincular remoto de
  usuário, sua configuração/chaveiro, referência completa, implantação
  anterior e commit candidato autenticado. O adaptador só aplica a identidade
  aprovada e reobserva depois. Dependências alteradas precisam caber no
  plano, com escopo e efeitos revisados. Se o adaptador não puder fixar o
  conjunto de alterações ou proteger a condição local na transação, bloqueie
  o fluxo gerenciado. Uma trava do InstallApps coordena apenas participantes.
  Teste concorrência com alterações externas. Remoção requer propriedade
  demonstrável e exclui limpeza automática de componentes alheios.
- Para Bash arbitrário, a fachada pode garantir revisão, argumentos, destino
  e supervisão, dentro dos limites atuais de isolamento. O Bash pode
  ignorar origem, versão e condições declaradas. Ofereça execução condicional
  em revisão própria somente quando houver candidata e identidade imutável
  explícitas e o Bash revisado vincular origem, artefato e destino e declarar
  guardas imediatamente antes dos efeitos. A prévia enumera instalação,
  avanço ou preservação para aquela candidata. O script deve parar se
  detectar condição fora do plano. Sem essa evidência de revisão, mantenha
  bloqueado. Rotule a execução e o efeito como não verificado quando faltar
  evidência do programa. Uma fonte atualizada fora da revisão exige nova
  aprovação. Editar o Bash salvo exige diff, nova revisão e conferência.

### Fontes

| Fonte | O programa pode conferir com integração específica | Revisão humana |
| --- | --- | --- |
| Flatpak de usuário | Escopo, identidade do remoto e chaveiro, referência, commits autenticados, estado local e resultante, quando suportados pelo adaptador. | Adequação do remoto, permissões do aplicativo e propriedade quando faltar evidência local. |
| Git oficial | Identidade do repositório configurado, commit fixado e assinatura sob chave autorizada, quando disponível. | Confirmar o vínculo com o projeto por canal conhecido, avaliar scripts de build e dependências. Uma tag pode mudar. |
| Release autenticada | Assinatura sob âncora já confiável, identidade da versão e soma do artefato, quando vinculadas pelo manifesto assinado. | Legitimidade da âncora, adequação da release e do instalador. |
| AppImage de terceiro | Arquitetura e bytes; autoria somente com assinatura e âncora conhecidas. | Procedência, compatibilidade de execução e controle do arquivo instalado. Soma do mesmo download fornece integridade contra corrupção. |
| Gerenciador do destino | Presença, identidade do destino e metadados/política da fonte, se um adaptador específico os consultar. | Efeitos de dependências, hooks, repositórios e política administrativa do destino. Sem fallback para o host. |

O primeiro adaptador gerenciado proposto é o Flatpak de usuário. Para as
outras fontes, apresente orientação de revisão e os dados efetivamente
verificados, sem serviço genérico de confiança. Uma recomendação ou afirmação
de IA sempre aparece como sugestão.

## B · Revisar grupos em uma fila

Hoje uma lista explícita de scripts vai para `plan`; duplicatas de ID
preservam a primeira posição e a invocação é sem argumentos. Um grupo
existente continua com essa semântica. A nova entrada recebe a lista
ordenada de revisões esperadas e prepara um plano único. Uma aprovação
fixa a fila inteira. A proposta B depende da representação de A, que pode
ser aprovada primeiro e usada apenas no fluxo individual.
[Regras da fachada](architecture.md#regras-da-fachada)

| Caso | Regra proposta |
| --- | --- |
| Ausente ou atualização disponível | Planejar o efeito explícito para o destino aprovado. |
| Em dia | Mostrar `Preservar` e registrar preservação sem processo se houver execução da fila. Uma fila só de preservações dispensa execução. |
| Dependência indisponível ou estado inconclusivo | Marcar impedimento na revisão. A pessoa pode aprovar a fila revisada com a omissão explícita. Passos dependentes identificados pelo adaptador são omitidos com motivo. Requisitos desconhecidos seguem a ordem e os impedimentos revisados. |
| Falha intermediária, deriva ou cancelamento | Parar no primeiro erro durante a execução. Registrar o que ocorreu, marcar o restante com motivo e exigir nova revisão para tentar novamente. Etapas anteriores podem ter produzido efeitos. |
| Protocolos misturados | Legacy e FlagsV1 usam zero argumentos na fila, como antes. A revisão os identifica como instalação pelo fluxo legado. ConvergentV1 só entra após conferência e com condições verificáveis. Bash condicional que exige consentimento próprio fica fora da fila e pode ser revisado individualmente. |
| Duplicatas | Mesmo ID aparece uma vez. Para itens gerenciados, compare também identidade do aplicativo e destino (incluindo escopo). Revisões ou fontes concorrentes para a mesma identidade e destino bloqueiam as duas entradas até revisão. Para Bash sem identidade verificável, mostre os IDs e preserve a ordem. |
| Destinos diferentes | Mostre o destino por linha. Semântica independente por alvo. Revalide antes de cada passo e preserve a identidade da caixa. A fila nunca inicia caixa nem recorre ao host. |
| Resultado individual | Registre estado observado, efeito planejado, status do processo, resultado verificado quando disponível e motivo de cada omissão. Sem remoção coletiva. |

## C · Separar experiência e nível da resposta

Hoje `LocalContext.experience` é privado por perfil e máquina. O seletor
temporário de resposta usa o estado GTK. Ana pode ser experiente e ainda
preferir respostas guiadas. Registre **Resumida**, **Guiada** ou **Técnica**
por perfil local, com **Guiada** de padrão. Experiência mantém o valor
existente, ou `Unspecified` na falta de registro. Alterar o seletor em um
pedido vale apenas para esse pedido. Preferências do perfil oferecem a
gravação deliberada do padrão.

Reaproveite o contexto privado e seu controle de geração. Use enum fechado
para o valor persistente e para a escolha temporária no Desktop. A composição
existente já inclui a instrução de nível no texto exato revisado e autoriza
experiência separadamente. Adie um novo tipo público de pedido até surgir
um consumidor que precise transmitir o nível separadamente. A escolha de
estilo só regula a explicação e mantém avisos essenciais. Evite gravar
preferências em campo livre ou inferir protocolo a partir do texto.
Experiência entra só se selecionada para compartilhamento. O nível entra
somente como instrução visível no texto aprovado para aquela solicitação.
[Composição atual no Desktop](../../desktop/src/request_style.rs) · [Privacidade](../user/getting-started.md#agentes-e-privacidade)

## Anexo técnico · Diff conceitual

Os trechos mostram o delta público candidato. Tipos atuais são referenciados
pelo nome do contrato v1.4. Os tipos de identidade, prova e armazenamento
interno seguem a política acima. As funções livres representam assinaturas
de métodos da fachada; a inclusão em traits e o diff completo precisam de
aprovação, pois afetam implementadores externos.

```diff
 // enum ScriptCapabilities
+ConvergentV1 { check: bool, uninstall: bool },

+enum InstallationState {
+    Absent, Installed, UpToDate, UpdateAvailable, Unknown, Incompatible, QueryFailed,
+}
+enum PlannedEffect { Install, Update, Preserve, Remove, Conditional, Block }
+enum EvidenceSource { ManagedFlatpak, Insufficient }
+enum VerifiedEffect { Installed, Updated, Preserved, Removed }
+struct InstallationEvidence {
+    state: InstallationState,
+    source: EvidenceSource,
+    installed_version: Option<String>,
+    candidate: Option<ReviewedCandidate>,
+    explanation: Option<String>,
+}
+struct ReviewedCandidate {
+    version: String,
+    source_label: String,
+    artifact_label: String,
+}
+struct ReviewedStep {
+    script: Id,
+    revision: Id,
+    site: ExecutionSite,
+    observed: Option<InstallationEvidence>,
+    effect: Option<PlannedEffect>, // None para instalação pelo fluxo legado
+}
+struct InstallationReview {
+    id: Id,
+    digest: String,
+    steps: Vec<ReviewedStep>,
+}
+struct ReviewedResult {
+    step: ReviewedStep,
+    status: Status, // também cobre preservado sem processo e omitido
+    process: Option<Outcome>,
+    verified: Option<VerifiedEffect>,
+    explanation: Option<String>,
+}
+fn review_operation(&self, profile: Id, request: OperationRequest,
+                    cancel: &AtomicBool) -> Result<InstallationReview>;
+// Decisão B, com Install como operação da fila.
+fn review_queue(&self, profile: Id, requests: &[(Id, Id)],
+                cancel: &AtomicBool) -> Result<InstallationReview>;
+fn execute_review(&self, profile: Id, consent: Consent, cancel: &AtomicBool,
+                  event: &mut dyn FnMut(Event)) -> Result<Id>;
+fn reviewed_results(&self, profile: Id, run: Id) -> Result<Vec<ReviewedResult>>;
+
+// Decisão C, campo de LocalContext.
+#[serde(default)]
+pub response_level: ResponseLevel,
+enum ResponseLevel { Brief, Guided, Technical } // Default = Guided
```

A fachada fornece rótulos seguros de origem e artefato para exibição.
As identidades canônicas e pré-condições ficam no plano interno vinculado
ao digest, sem depender dos rótulos. Omitir impedimentos em B significa
aprovar o plano que já os mostra
como omitidos. Para alterar a seleção, produza nova prévia. A disponibilidade
de `Check` continua em `plan_operation`, estendida ao protocolo novo com
a mesma regra de consentimento. Os efeitos aplicáveis usam a revisão da
nova fachada. A representação principal de histórico pode continuar usando
`Run`; o detalhe paralelo por execução evita alterar o layout de `Outcome`
e preserva a leitura antiga. O detalhe mantém posição e causa, inclusive sem
processo. Use `Succeeded` com efeito verificado `Preserved` para uma
preservação observada e `Skipped` com motivo para omissão. A assinatura mostra só a interface de consumo. O adaptador Flatpak
gerenciado precisa de operações concretas de observar e aplicar dentro da
fronteira Infra, com decisão de sequência e consentimento no Core. Avaliar
a extensão tipada das portas existentes junto do diff completo, sem acrescentar
um executor genérico ou embutir política de libflatpak no Desktop.

## Anexo técnico · Camadas, persistência e compatibilidade

| Camada | Mudança proposta |
| --- | --- |
| Core | Validar declaração, digest, identidade e efeitos. Congelar seleção e ordem. Reutilizar `Consent`, `Operation`, `Invocation` e regras de geração. Armazenar o detalhe do resultado atomicamente com o histórico. |
| Infra | Observar e aplicar Flatpak de usuário no destino suportado, com pré-condições. Reusar execução Bash posicional e supervisão de host/caixa, prazos e cancelamento. Acrescentar persistência do detalhe com migração nova se necessário. |
| Desktop | Manter duas ações principais, explicar efeitos e evidência, oferecer diagnóstico explícito e revisão por fila. Fazer chamadas fora da thread GTK e descartar resultados ao trocar de perfil. Carregar o seletor tipado por perfil e distinguir alteração local da alteração no pedido. |

Migração aditiva, com leitura dos dados antigos. Revisões existentes preservam
Legacy ou FlagsV1, IDs, SHA-256 e semântica. O histórico antigo mantém sua
operação e invocação e fica sem detalhe convergente. Nenhum resultado antigo
ganha verificação retroativa. Exportar revisão ConvergentV1 requer formato
portátil novo, com importação estrita e confirmação local pendente.
Manter leitura de JSON 1 e 2 e permitir escrever formato 2 para perfis sem
dados novos portáteis. Leitores antigos devem recusar a versão nova
explicitamente. Confirmações, vínculos, comprovantes locais, resultados e
consentimentos ficam privados. C é aditiva no JSON de contexto SQLite,
com padrão na leitura, sem exportar nível ou experiência no arquivo
portátil. Importar em perfil novo começa em Guiada e Unspecified. A cópia
privada de dados conserva ambos. Testar leitores antigos e documentar o
limite de abertura do banco novo antes de publicar.

## Anexo técnico · Segurança, testes e aprovação

Valide no Core com espiões e testes de consumidor. Cubra matriz Legacy,
FlagsV1 e ConvergentV1 por invocação, confirmação pendente, preservação em
dia, candidato inferior, remoção sem propriedade, consulta falha e mudança
de origem, bytes, implantação, ambiente, revisão ou perfil. Um Bash que
mente via texto/JSON ou sai com zero nunca produz verificação gerenciada.
A revisão de metadados jamais executa Bash. Teste os supervisores de host
e caixa com processos simulados, timeout e cancelamento. Use fixtures de
Flatpak para transação, efeitos parciais, concorrência externa e
reobservação. Teste filas mistas, duplicatas, dependentes, pausa por falha
e registro de cada omissão. Verifique arquivos portáteis antigos, recusa
de protocolo desconhecido, atomicidade da migração, defaults de C,
dois perfis e seleção exclusiva por pedido. No GTK, teste a jornada por
teclado, nomes acessíveis, foco, troca de perfil e prévia do texto.

Aprovações independentes. **A** pede o protocolo convergente, o limite de
execução condicional, o modelo de evidência e a fronteira Flatpak. **B**
pede a fila mista, a omissão explícita e a parada na primeira falha. **C**
pede preferência privada, Guiada por padrão e reutilização da composição.
Para A e B, aprove o diff completo de fachada, portas e persistência antes
da implementação. As duas ações da GUI, uma ajuda estática e a composição
do seletor temporário já podem ser desenhadas com os contratos atuais,
mantendo o efeito disponível em v1.4.
