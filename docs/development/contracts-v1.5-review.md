# InstallApps v1.5 · Revisão arquitetural do contrato candidato

**Aguarda aprovação final do diff público.** Base vigente v1.4 em `931d705`.
O candidato é a referência Rust completa da revisão. O patch tem como alvo
`core/src/contracts.rs`. A etapa 04 depende de aprovação expressa.
[Candidato](contracts-v1.5-candidate.rs) · [Patch](contracts-v1.5.patch) · [Proposta de partida](contracts-v1.5-proposal.md) · [Pedido integral](../prompts/2026-12-21-etapa-03b.md)

## 1. Resumo executivo

A biblioteca ganha uma revisão que distingue instalação inicial, atualização,
preservação, impedimento e execução condicional. Flatpak de usuário é a
primeira integração com observação e prova do efeito pelo programa. Bash
convergente é individual e os efeitos dependem das guardas conferidas no
script. Uma autorização cobre a fila de instalação exibida, com resultados
por linha e parada na primeira falha. O contexto local guarda nível de
resposta e experiência em campos independentes.

A aplicação gerenciada requer que a Infra demonstre as garantias do efeito
que pretende habilitar. Até lá, a revisão pode apresentar observações
disponíveis e motivos de bloqueio. O contrato vigente e sua referência
congelada continuam regendo a aplicação.

## 2. Decisões aprovadas conceitualmente

| Decisão | Formalização |
| --- | --- |
| A1 | `Install`, `Check` e `Uninstall` seguem como operações. `ConvergentV1` é declarado e confirmado para o ID, SHA-256 e declaração exatos da revisão ativa. |
| A2 | Flatpak de usuário, direto, com observação autenticada, plano no Core, aplicação restrita na Infra e observação posterior. |
| A3 | Bash condicional individual com candidata imutável e guardas explícitas. Toda execução exige aprovação; efeitos declarados aparecem sem verificação independente. |
| B1/B2 | Uma fila ordenada de instalações elegíveis, com revisão e destino por item, omissões explícitas, parada na primeira falha e histórico individual. |
| C | `ResponseLevel::{Brief, Guided, Technical}` no perfil local, com padrão `Guided`. A escolha temporária usa o texto aprovado do pedido. |
| D/E | Manutenção aprovada conceitualmente para v1.6 e autenticação mínima para v1.7, com contratos próprios. |

## 3. Decisões descartadas ou adiadas

A intenção de atualizar continua em `Install`, sem `Operation::Update`.
Depois de falha ou cancelamento de grupo, uma nova revisão consulta o estado
atual e preserva o que estiver comprovadamente em dia. B3 foi descartada.
Remoção fica individual. O diagnóstico avançado por origem foi adiado (F).
O recorte de A2 bloqueia operações que precisariam alterar dependências
compartilhadas. O Core organiza a fila de aplicativos, sem gerir dependências
como uma segunda fila.

## 4. Alterações públicas

O diff adiciona **13 tipos públicos e 10 métodos de trait**. A contagem de
métodos inclui as duas assinaturas de `reviewed_results` em fronteiras
distintas. Sete portas permanecem disponíveis. Três recebem métodos
(`Store`, `Environment`, `Runner`); `Archive` amplia a semântica de leitura
e escrita com as mesmas assinaturas. A fachada `InstallApps` recebe cinco
métodos. `VersionControl`, `BoxCreator` e `AgentClient` conservam suas
interfaces.

| Interface | Novos métodos |
| --- | --- |
| `InstallApps` | `confirm_flatpak_capabilities`, `review_operation`, `review_queue`, `execute_review`, `reviewed_results` |
| `Store` | `record_review`, `reviewed_results`, `owns_flatpak` |
| `Environment` | `observe_flatpak` |
| `Runner` | `apply_flatpak` |

Outras mudanças de compilação são o campo `LocalContext.response_level`,
a variante `ScriptCapabilities::ConvergentV1`, os campos
`CapabilityDeclaration.convergence` e `RevisionCapabilities.flatpak` e
`Event::Reviewed`. `UserRemote` e `FlatpakRef` ganham Serde para persistir
vínculo e evidência privados. `Consent`, `OperationRequest`, `Invocation`,
`Step`, `Outcome` e `Run` são reutilizados.

## 5. Justificativas das adições

| Tipo | Responsabilidade pública |
| --- | --- |
| `ResponseLevel` | Preferência tipada com padrão explícito e independente de `Experience`. |
| `Convergence` | Seleciona o mecanismo na declaração portátil; o marcador Flatpak sobrevive à importação e impede fallback para Bash. Carrega a ref sem configuração local, ou a candidata declarada de Bash. |
| `InstallationState` | Sete estados fechados; ausência, desconhecimento e falha de consulta têm significados distintos. |
| `ReviewedCandidate` | Expõe versão, origem e artefato sem exigir da interface que interprete logs. Em Bash é a declaração da pessoa; em Flatpak vem de metadados autenticados. |
| `InstallationEvidence` | Une estado e dados explicativos, compartilhados na revisão e na reobservação. |
| `PlannedEffect` | O efeito previsto e o limite de ação autorizado têm vocabulário comum; a operação continua sendo a intenção. |
| `VerifiedEffect` | Separa instalação, atualização, preservação e remoção comprovadas do término do executor. |
| `ReviewedStep` | Linha única para aplicativo, revisão, destino, origem, observação, efeito, invocação ou omissão. É reutilizada no resultado. |
| `InstallationReview` | Identifica e apresenta a fila integral coberta pelo digest e indica se há ação autorizável. |
| `ReviewedResult` | Preserva ação autorizada, status da linha, eventual processo, prova e causa da falha ou omissão. |
| `FlatpakDeployment` | Distingue a identidade do artefato da instância implantada, necessária para conferir substituição externa e propriedade. |
| `FlatpakObservation` | Transporta evidência autenticada e pré-condições comparáveis, com motivo de inviabilidade da aplicação. |
| `FlatpakPlan` | Limita a porta mutável a um aplicativo de usuário, destino, observação esperada e efeito específico. |

`confirm_flatpak_capabilities` reúne a seleção local e a confirmação em uma
gravação, sem mudar a assinatura de confirmação de Bash. `review_operation`
separa prévia de execução. O rascunho de `prepare_flatpak` permanece
compatível com o fluxo vigente. O modo gerenciado é opt-in após salvar a
revisão, declarar `Convergence::Flatpak` e confirmar o vínculo local.
`review_queue` é uma entrada dedicada a Install
com revisões esperadas. `execute_review` aceita só o consentimento em vez
de confiar em uma cópia do plano entregue pelo cliente.
`InstallApps::reviewed_results` mantém o formato do histórico tradicional.
`Store::record_review` grava o diário e a propriedade na mesma transação;
`Store::reviewed_results` recupera o detalhe por execução e perfil;
`owns_flatpak` consulta a propriedade da implantação exata sem passar pelo
Bash. `observe_flatpak` e `apply_flatpak` separam a porta de consulta da
porta de mutação; a primeira também verifica o resultado após a segunda.

`Event::Reviewed` sinaliza a linha persistida, inclusive se a linha não
teve processo. O detalhe cabe no histórico sem inventar códigos de saída ou
resultados de Bash para efeitos gerenciados. `RevisionCapabilities.flatpak`
conserva a seleção local e o fingerprint na mesma transação da confirmação;
`CapabilityDeclaration.convergence` descreve o mecanismo que deverá ser
confirmado.

## 6. Impactos por camada e semântica de execução

### Core e fachada

Para revisão válida, o Core lê um snapshot de perfil, confere vínculo de
script, revisão ativa, SHA-256 e compatibilidade do destino. ID fora do escopo
usa `Missing`, revisão ou geração desatualizada usa `Conflict`, forma ou
combinação inválida usa `Invalid`. Entradas com identidade inválida, ID
inexistente ou revisão desatualizada abortam a prévia inteira. Impedimentos
locais de uma identidade válida entram na linha, com causa. Cancelar a
consulta devolve `Cancelled`, sem registrar plano executável incompleto. A
observação gerenciada permite rede limitada para metadados autenticados,
sem mudar remotos, implantações ou dependências. `Check` gerenciado apresenta
essa observação, sem consentimento de execução e sem processo; `BashCheck`
exige consentimento distinto.

| Estado conhecido | Semântica e efeito de Install |
| --- | --- |
| `Absent` | Consulta bem-sucedida confirma ausência da ref no destino. Instalar só candidata compatível, fixada e autorizável. |
| `Installed` | Presença identificada com comparação inconclusiva. Bloquear avanço gerenciado. |
| `UpToDate` | Igualdade de identidade com candidata válida ou precedência comprovadamente superior da instalação. Preservar e explicar eventual downgrade evitado. |
| `UpdateAvailable` | Candidata autenticada e superior à implantação compatível. Só atualizar com vínculo e propriedade válidos. |
| `Unknown` | Observação inexistente, insuficiente ou conflitante. Bloquear mutação gerenciada. Usar no Bash não observado; a prévia pode permitir execução condicional individual. |
| `Incompatible` | Evidência de escopo, arquitetura, ramo, origem ou ambiente incompatível. Bloquear com causa. |
| `QueryFailed` | Consulta tentada falhou, expirou ou produziu resposta inválida. Bloquear com causa e permitir nova consulta. |

Presença usa identidade de ref, destino e origem. Propriedade é condição de
mutação separada do estado observado. A candidata usa metadados autenticados
da origem vinculada à mesma ref. Precedência exige regra verificável da
origem, por exemplo ancestralidade verificada em uma cadeia confiável sob
política de avanço explícita; igualdade de commit só prova identidade.
Hashes, timestamps, posição em AppStream e strings de versão, sozinhos,
são insuficientes. Histórico divergente ou metadados inconclusivos impedem
o avanço. Remoção gerenciada pode ser revisada sem uma nova candidata se a
consulta local comprovar origem, implantação e propriedade. Falha de uma
consulta necessária impede a remoção.

### Fila, resultados e cancelamento

Cada entrada é `(script, revisão esperada)` e solicita Install. A fila mantém
a sequência fornecida; duplicata exata mantém a primeira posição. Revisões
diferentes do mesmo script são um conflito. Apps gerenciados também colidem
por instalação de usuário e ref completa, independentemente do remoto.
Duas entradas distintas para a mesma identidade, inclusive de origens
diferentes, bloqueiam a aprovação da fila inteira até nova seleção. Se a
identidade de instalação não puder ser resolvida, o Core bloqueia a
aprovação quando a mesma ref direta puder colidir. Scripts de identidade
externa desconhecida são deduplicados apenas pelo ID. Cada linha usa seu
destino real; caixa exige runtime e ID integral já ativos.

A fila roda Legacy e FlagsV1 com zero argumentos. Bash convergente
individual aparece como omissão com causa. Uma fila pode reter impedimentos
como omissões explícitas, por exemplo requisitos ausentes ou falha de
consulta, se a pessoa aprovar a fila exibida. Se a revisão já identifica
que o requisito de um passo está indisponível, a linha é omitida com o
motivo. Uma fila vazia ou só de omissões e preservações dispensa execução
e não emite autorização aplicável. Em fila que execute, uma preservação
é revalidada no momento da linha, fica `Succeeded` e pode comprovar
`Preserved`, sem executar processo. Omissões revisadas ficam `Skipped`.
Alterar seleção, ordem, destino ou justificativas exige nova revisão.

Na admissão, o diário é gravado antes de efeitos. Linhas por fazer iniciam
`Pending`; antes da mutação, o passo fica `Running`. Na primeira falha, deriva,
expiração ou cancelamento, a linha em curso fica `Failed`, `TimedOut` ou
`Cancelled`, e as demais elegíveis ficam `Skipped` com motivo que identifica
a causa e a linha que parou a execução. Omissões revisadas conservam sua
causa. Cancelamento entre passos marca a primeira linha elegível pendente
como `Cancelled`, sem iniciá-la. Cancelamento depois do último resultado
terminal preserva o resultado já estabelecido. Falha da gravação interrompe
a sequência e devolve `Storage`; linhas registradas em andamento são lidas
como `Interrupted` após queda, com efeito possivelmente parcial e passos
restantes omitidos por interrupção. Sem efeitos externos antes da primeira
gravação durável, e sem reexecução por recuperação. O status geral reflete a
primeira interrupção ou falha, ou `Succeeded` se todas as linhas executáveis
concluírem. O prazo vigente de perfil limita cada passo e a observação;
a verificação pós-efeito usa orçamento separado e limitado.

`authorized` registra a ação coberta pelo consentimento, inclusive para uma
linha elegível que ficou por executar. `process` contém apenas o resultado
real do supervisor, se disponível; `Run.results` mantém esses resultados
em ordem. A ação Flatpak registra status e evidência no detalhe, sem criar
um `Outcome` fictício. O adaptador devolve êxito ou falha da aplicação, e
o Core verifica a implantação de forma independente. A prova de instalação
requer ausência anterior e implantação da candidata aprovada; a de
atualização requer transição da implantação esperada para a candidata
superior aprovada. Ambas confirmam a identidade e origem no mesmo destino.
A prova de remoção requer ausência consultada da ref depois da remoção da
implantação esperada. A prova de preservação requer revalidação positiva da
observação que sustentou o plano. Divergência ou falha da observação
posterior torna uma aplicação que retornou sucesso uma falha de linha. Se a aplicação já falhou, o status original e a observação
posterior, quando disponível, registram a possibilidade de efeitos parciais;
a linha não ganha propriedade. `Event::Started` e `Event::Output` conservam
seu papel, `Event::Finished` acompanha um `Outcome` Bash, e
`Event::Reviewed` publica o estado durável da linha. A leitura de histórico
é a fonte de verdade.

### Infra e Desktop

Infra separa observação e aplicação gerenciadas da execução Bash existente
e persiste o diário sem precisar de GUI. Desktop apresenta nome, revisão e
hash, alvo e origem, observação, ação, impedimentos e omissões antes da
confirmação. Diferencia “processo concluído” de “efeito verificado” e mostra
uma causa após falha. Consultas e execução ocorrem fora da thread GTK; mudar
de perfil descarta a prévia e a autorização pendente na sessão do Desktop.
A fachada recusa consentimento com perfil divergente. A execução admitida
e a leitura de resultados continuam vinculadas ao perfil original.

## 7. Compatibilidade e migração

- **SQLite e Git locais.** Uma nova migração numerada, aditiva e transacional
  amplia declarações e acrescenta detalhe da execução e prova de propriedade.
  Migrações existentes permanecem intactas. Uma transação avança a versão
  do banco só após todas as mudanças e validações. Mantém IDs, revisões,
  SHA-256, commits Git, gerações, relações e resultados antigos. Nenhum
  resultado antigo recebe prova retroativa. Detalhe com ordinal por run
  preserva observação e efeito autorizados, processo, estado e provas
  pós-execução, sem duplicar logs desnecessariamente. Propriedade ativa pode
  ser indexada pela identidade local da instalação e ref, com vínculo a
  perfil, script e implantação; gravação atômica com o resultado.
- **JSON privado do contexto.** Campo ausente de nível lê como `Guided`.
  Experiência mantém o valor existente; criação ou falta de contexto usa
  `Unspecified`. Valores de nível desconhecidos são inválidos. Respeita
  gravação explícita via `save_context` e a geração vigente. A escolha
  temporária só muda a instrução de estilo visível no texto aprovado, sem
  expor o contexto inteiro ao agente. Experiência continua opt-in pela
  seleção dos campos; avisos essenciais independem do nível escolhido.
- **JSON portátil v1/v2.** Leitura conserva os esquemas, limites e regras
  atuais. v1 aceita revisões sem declaração; v2 admite declarações Legacy
  e FlagsV1 válidas, sem `convergence`. Exportação mantém v2 se todas as
  revisões incluídas couberem nele. Arquivo com v1/v2 e conteúdo v3 deve
  falhar antes da importação.
- **JSON portátil v3.** Mesmo envelope estrito e aninhamento de v2, com
  `"schema_version": 3`. Em `scripts[].versions[].capabilities` preserva
  `revision`, `sha256` e `capabilities`, acrescentando `convergence`
  exatamente quando `capabilities` for `ConvergentV1`. Serde usa enums
  externamente etiquetados; por exemplo
  `"capabilities":{"ConvergentV1":{"check":false,"uninstall":false}}`
  e `"convergence":{"Flatpak":{"reference":"app/org.example.Editor/x86_64/stable"}}`.
  Em Bash, `"convergence":{"Bash":{"candidate":{"version":"2.4","source":"https://example.org/editor","artifact":"<SHA-256 em 64 hex minúsculos>"}}}`.
  IDs precisam corresponder à revisão e hash aos bytes do Bash. Campos
  desconhecidos, duplicados ou nulos em declarações, variantes incompatíveis,
  confirmações e dados locais são recusados. Mantém o limite de 16 MiB e
  os limites estruturais vigentes. Leitores antigos recusam a versão 3
  antes da criação do perfil; o exportador nunca rebaixa o protocolo.
- **Importação.** Continua criando cópia independente com IDs locais novos,
  novo histórico Git local e bytes/hashes preservados. Remapeia a
  declaração junto da revisão. Uma declaração importada fica pendente de
  confirmação local. Flatpak gerenciado requer nova seleção de remoto.
  Nenhum modo convergente importado executa pelo fluxo legado. Preferências
  privadas, confirmações, propriedade, ambiente, consentimento e resultados
  ficam fora do arquivo portátil e do histórico Git de scripts.
- **Consumidores Rust.** A compatibilidade dos dados v1.4 com o leitor novo
  é unilateral. Leitores v1.4 mantêm acesso a arquivos v2 válidos; uso do
  aplicativo v1.4 sobre banco migrado não é contrato de downgrade.
  Implementadores de traits atualizam os dez métodos sem defaults.
  Literais dos três tipos com novos campos e matches exaustivos sobre
  `ScriptCapabilities` ou `Event` precisam ser revistos. O mesmo
  consumidor pode continuar usando `plan`, `plan_operation`, `execute`
  e `history` para Legacy/FlagsV1 com a semântica anterior.

## 8. Segurança e consentimento

### Vínculos e revalidação

O digest SHA-256 usa representação canônica versionada da revisão interna do
Core, incluindo ID da prévia, perfil, geração, prazo e limite de execução,
pedido, ordem, revisão e hash dos bytes, declaração confirmada, identidade e
requisitos efetivos de destino, origem e âncora de confiança, candidata,
artefato, implantação e precondições de dependências, efeito e causas das
omissões. Rótulos de apresentação são insuficientes para verificar
identidades. O plano efêmero é local, escopado e incompatível com
consentimento do planejador legado e de criação de caixa. Um digest válido
só autoriza quando a pessoa aprova a prévia exata que o Core reteve. A
confirmação de capacidades permite revisar e não consome nem concede
consentimento de execução.

A fachada valida perfil, plano, digest e prazo, e consome atomicamente o
consentimento reconhecido antes da revalidação de execução. Plano ausente,
descartado ou fora do perfil retorna `Missing`; digest divergente ou
revisão inelegível retorna `Invalid`; prévia vencida retorna `Timeout`.
Deriva encontrada depois do consumo e antes da admissão retorna `Conflict`. Qualquer alteração em origem/configuração/chaveiro,
artefato, candidata, implantação, ambiente, dependências relevantes,
revisão, hash ou perfil invalida a condição afetada. Candidata retirada
também invalida. Revalida por passo, antes do efeito e com exclusão mútua
para participantes do InstallApps no mesmo destino. A Infra deve revalidar
a condição dentro do limite crítico que protege a mutação externa. Se a
deriva aparece após a admissão, a fila para e registra a falha. Cada
tentativa nova requer revisão e aprovação próprias.

### Flatpak gerenciado

O alvo inicial é a instalação real de usuário no destino direto, com ref
`app/ID/ARCH/BRANCH` e identidade local estável. Exclui instalações de
sistema, elevação, wrappers de host, migração de ramo, troca de origem,
rebases e remotos criados implicitamente. A origem precisa de configuração
compatível com o modelo já usado no catálogo, com remoto habilitado,
HTTPS verificado e chaveiro específico, sem autenticação interativa.
AppStream serve à descoberta. Candidata, precedência e artefato exigem
metadados autenticados e vinculação à ref e à instalação. Caches locais
precisam permitir revalidação da atualidade; falta de confirmação bloqueia
a mutação. [Catálogo vigente](contracts.md#catálogo-e-preparo-flatpak)

Uma remoção exige propriedade demonstrada para a instância implantada e
aprovação individual. Instalação preexistente, outro perfil, outro script,
histórico incompleto e substituição externa não concedem propriedade.
Preservar dados do usuário, configurações, runtimes e componentes alheios
é requisito da aplicação; o adaptador deve recusar operações que excedam
a ref, a implantação, o escopo ou as opções aprovadas. Neste recorte, todas
as dependências necessárias devem já estar satisfeitas e vinculadas à
observação. O adaptador avalia o conjunto efetivo de operações e rejeita
instalação, atualização ou limpeza implícita de outra ref, inclusive por
extensões, rebases e opções de limpeza.

A Infra vigente carrega `libflatpak.so.0` dinamicamente e usa um subconjunto
de catálogo e AppStream. A linha 1.14.6 foi validada no projeto para
AppStream. A API fornece refs instaladas, origem e commit, permite um
commit explícito em `add_update` e expõe operações/commits resolvidos em
`ready`. `add_install` recebe remoto, ref e subpaths, sem argumento de
commit. Examinar a lista resolvida e abortar cedo é uma opção de implementação
a validar; o callback por si só não comprova que as condições permanecem
válidas até o efeito. Desabilitar dependências, refs relacionadas e prune
também exige conferir a lista efetiva, o comportamento por versão e a
ausência de efeitos prévios indesejados. `get_deploy_dir` fornece um
caminho, insuficiente sozinho para provar identidade de instância ou
propriedade. [Adaptador atual](../../infra/src/flatpak/api.rs) · [Ensaios vigentes](testing.md) · [API libflatpak](https://docs.flatpak.org/en/latest/libflatpak-api-reference.html) · [Código da transação em 1.14.6](https://github.com/flatpak/flatpak/blob/1.14.6/common/flatpak-transaction.c)

### Bash condicional

| Invocação | Legacy / FlagsV1 | ConvergentV1 Bash |
| --- | --- | --- |
| Zero argumentos | Fluxo legado e grupos. | Equivale a `--install` no terminal; a fachada usa `Invocation::Install`. |
| `--install` | Instalação explícita de FlagsV1 confirmado no fluxo individual. | Só individual; aprova a candidata declarada e todos os ramos previstos, com término diante de condição fora da revisão. |
| `--check` | Diagnóstico conforme declaração confirmada e consentimento separado. | Opcional e individual; declara consulta sem efeitos de instalação, com consentimento próprio e resultado não verificado. |
| `--uninstall` | Semântica atual de FlagsV1 confirmado. | Opcional no protocolo do script, mas bloqueado na fachada enquanto faltar prova independente de propriedade e implantação. |
| `--help` | Comportamento próprio no terminal. | Ajuda no terminal; a GUI usa a declaração e nunca invoca a flag. |

O script convergente declara que recusa argumentos extras ou desconhecidos.
Os supervisores recebem apenas os argumentos fechados de `Invocation`.
Nenhuma descoberta de capacidades chama `--help`, `--check` ou executa o
script. A revisão condicional apresenta origem HTTPS canônica, versão, hash
imutável, destino, guardas e os efeitos possíveis de instalar se ausente,
avançar se superior e preservar se igual ou superior. Exige indicação de
como o Bash verificará origem, artefato, identidade, dependências e
precondições locais imediatamente antes de efeitos; condição não conferida
ou fora do plano deve fazê-lo parar. Atualizar a candidata exige editar e
reconferir a declaração e o Bash que veda outra candidata. Falta de guardas
conferidas impede a autorização. O Core verifica bytes, invocação, destino
e requisitos observáveis. O cumprimento das guardas pelo Bash permanece
declarado e é apresentado como tal. Saída textual, JSON impresso e código
zero nunca promovem um efeito a `VerifiedEffect`. Conteúdo de IA e arquivos
importados não adquirem confiança ou consentimento automático.

## 9. Matriz de testes obrigatórios para a etapa 04

| Fronteira | Casos e critérios |
| --- | --- |
| Contrato e consumidor | Diff aprovado e consumidor externo compilam; Rustdoc; implementadores atualizados; args fechados e v1.4 preservada em fixtures de Legacy e FlagsV1. |
| Core, revisão | Sete estados, ref incompatível, consulta falha/timeout/cancelamento, mesma candidata, precedência superior/inconclusiva, downgrade recusado, destino individual e conferência de revisão/hash. |
| Core, consentimento | Aprovação única, repetição/concorrência, prazo, perfil/digest trocados, geração alterada antes ou durante fila, deriva de origem/artefato/ambiente/dependências/implantação/candidata. Ausência de chamada mutável ante impedimento. |
| Infra, Flatpak real isolado | Ref completa, escopo usuário, remoto autenticado e trocado, instalação só do commit esperado, update fixo superior, dependência já presente/ausente, lista de operações implícitas, remoção com dados e refs alheias preservados, concorrência externa, instalação substituída com mesmo commit, cancelamento antes e após efeitos, prova pós-transação. |
| Bash e supervisores | Legado sem args, FlagsV1 com args correspondentes, convergente individual com candidata fixada; guardas conferidas; sem chamada automática Check/Help; confirmação individual; saída zero e JSON sem prova; cancelamento e timeout no host e na caixa simulada. |
| Fila e histórico | Ordem, duplicatas, conflitos por origem/destino, omissão revisada, preservação sem processo, primeira falha, cancelamento entre passos e em passo, atribuição individual, queda e erro de gravação, nova revisão recalculada sem retomada. |
| Banco, arquivo e privacidade | Fixtures SQLite anteriores, migração com rollback, Git e IDs intactos, histórico antigo sem prova, gravação atômica de propriedade; ida e volta JSON v1/v2/v3, versões inválidas, recusa em leitor v1.4, importação remapeada e confirmação pendente, ausência de evidências e preferências no portátil. |
| Desktop | Revisão e confirmação por teclado, omissões e avisos por linha, efeito não verificado, filtro por perfil, escolha temporária e persistência de nível independentes de experiência. |

## 10. Limitações e garantias experimentais

A etapa 04 deve demonstrar, em repositório assinado e instalação descartável,
a resolução e fixação da candidata na instalação inicial, a revalidação
da configuração/chaveiro até a mutação, e uma proteção eficaz contra
alterações externas da implantação, inclusive corrida entre `ready` e
aplicação. Deve demonstrar também identidade da instância após reinstalação
do mesmo commit, precedência confiável, escopo real, preservação de dados
e dependências, ausência de operações implícitas e reobservação conclusiva.
Uma trava da aplicação só coordena processos que a respeitam. Uma
reobservação posterior identifica divergências, mas não impede a corrida
anterior. Qualquer garantia insuficiente mantém a mutação correspondente
bloqueada. Cancelamento é cooperativo e pode deixar efeitos parciais; o
contrato requer diagnóstico e preservação do diário, sem prometer rollback.
A verificação pós-efeito observa o destino com prazo próprio, mesmo quando
o cancelamento já interrompeu a mutação, sem repetir operações.

Bash oferece revisão de bytes e supervisão, com limitações do ambiente atual.
A observação independente de um efeito Bash arbitrário, a adoção de
implantações Flatpak preexistentes e efeitos compartilhados de dependências
ficam fora deste recorte.

## 11. Decisões residuais

1. Aprovar o diff público, especialmente a declaração portátil separada do
   vínculo local, os métodos obrigatórios e o histórico detalhado.
2. Determinar, pelos ensaios, a versão mínima efetiva de libflatpak e quais
   mutações podem ser habilitadas em cada plataforma. Escolher o mecanismo de
   fixação e proteção somente com evidência experimental. Se necessário,
   manter apenas a observação nos ambientes sem garantias suficientes.
3. Confirmar no diff a política inicial de dependências já presentes, a
   recusa de adoção de implantação preexistente e o bloqueio de remoção
   convergente Bash sem prova independente.
4. Fixar na implementação os detalhes privados de armazenamento, da
   codificação canônica do digest, dos limites de tempo dentro do orçamento
   do perfil e da identidade de implantação suportada. Se a evidência
   exigir ampliar o contrato, solicitar aprovação de outro diff.

## Verificação documental da etapa 03B

- Aplicabilidade com `git apply --check` sobre a base vigente. Aplicação
  em repositório temporário independente e `cmp` byte a byte contra o
  candidato. SHA-256 do candidato validado
  `827dcad3db6c9b0f9078ab300d2d1b8be1a729a0f005ebb6b855655fc35dfab8`.
- `rustfmt --edition 2024 --check`, `cargo check --offline --locked -p installapps-core --lib`
  e Rustdoc com avisos tratados como erros passaram no módulo candidato
  isolado. A compilação cobre assinaturas, tipos e derives, sem incluir
  implementadores da etapa 04.
- Uma fixture Rust temporária verificou a ida e volta das declarações v1.4
  e convergentes no Serde, o padrão `Guided`, a rejeição de nível desconhecido
  e a rejeição de confirmação local indevida na declaração. O adaptador
  de arquivo v3 e a migração têm testes próprios na matriz da etapa 04.
- A aplicação do patch em subdiretório sem repositório próprio pode ser
  filtrada pelo prefixo do Git do checkout pai. Use um Git independente
  para a validação temporária e confirme o resultado com `cmp`.
