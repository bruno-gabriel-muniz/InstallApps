# Proposta v1.5 · Catálogo e manutenção do InstallApps

Os contratos aprovados continuam em v1.4. A proposta precisa de
revisão e aprovação antes de alterar trait, tipo, enum ou contrato de
persistência público. [Ciclo de vida v1.4](contracts-v1.4.md)

## O que a pessoa quer atualizar?

| Escolha | Resultado esperado | Situação |
|---|---|---|
| Atualizar catálogo | Renovar os resultados da busca | Já existe. Diagnóstico por origem em análise |
| Revisar instalação ou atualização de um aplicativo | Instalar se ausente, atualizar se necessário e possível, preservar se estiver em dia | Proposta para um fluxo único, que exigiria ampliar o contrato aprovado |
| Atualizar o InstallApps | Conferir a versão e escolher **Atualizar e reiniciar** | Proposta para a instalação gerenciada |

A verificação de uma instalação já existe para scripts que declaram e confirmam essa capacidade. A checagem de versão para decidir entre instalar, atualizar ou preservar faz parte do fluxo proposto. [Decisões mais recentes dos fluxos v2](../prompts/InstallApps-fluxos-v2/REGRAS.md#decisões-mais-recentes)

Na proposta de atualização do InstallApps, o programa informa o que muda, se é preciso salvar algo e como recuperar a versão anterior. Também cuidaria da assinatura, da trava e da troca de arquivos. Hoje, a [manutenção do InstallApps](../user/update.md) é feita pelo instalador.

## Diagnóstico e origens do catálogo

Em v1.4, `apps(profile, Local, cancel)` pode retornar `Ready` com dados
de um remoto saudável enquanto outro remoto falhou. A GUI recebe as
entradas utilizáveis e o tracing local registra a falha. A UI consegue
distinguir uma falha total (`Failure`) de `NoMetadata`, mas carece de
diagnóstico por remoto e indicação de cache reaproveitado no resultado
parcial.

Exemplo mínimo. Dois remotos de usuário elegíveis foram configurados.
Um foi indexado e o XML do outro falhou. A busca deve continuar no
primeiro e, se presente, usar apenas um cache do segundo com a mesma
identidade. O detalhe deve dizer qual origem falhou, o motivo e a idade
dos dados exibidos. A saída para suporte deve omitir nomes e caminhos.

Alternativas avaliadas. O tracing e o diagnóstico externo podem ser
mantidos como único canal de investigação. Uma extensão pode retornar
um relatório paralelo opcional para preservar o antigo resultado. A
modificação direta de `AppCatalog` ou de `CatalogState` é incompatível
com consumidores que constroem o struct ou fazem match exaustivo.

```diff
+struct CatalogReport {
+    catalog: AppCatalog,
+    sources: Vec<SourceStatus>,
+    cache: CacheStatus,
+}
+enum SourceIssue {
+    MissingMetadata, LimitExceeded, ReadFailed, InvalidGzip, InvalidXml,
+    Disabled, Ineligible, GpgConfiguration, RefreshFailed, Timeout,
+}
+// Porta Environment e fachada da nova revisão, se aprovadas.
+fn catalog_report(&self, profile: Id, mode: CatalogMode,
+                  cancel: &AtomicBool) -> Result<CatalogReport>;
```

`SourceStatus` vincularia a identidade da origem, os metadados servidos
e a ocorrência. `CacheStatus` indicaria falta, uso, corrupção ou erro de
persistência. A Infra distingue causas e protege dados sensíveis. A
fachada mantém autorização, escopo e identidade. A GUI escolhe o texto
e a saída sanitizada. Um cancelamento descarta respostas da consulta,
inclusive se o perfil mudou. O cache privado pode manter a versão do
formato atual enquanto armazena o índice compatível. Problemas de
sondagem ficam em memória.

Para descoberta em escopo de sistema, a alteração mínima é representar
explicitamente `User` e `System` no descritor de origem. `System`
pode aparecer como leitura, sem habilitar o preparo de instalação de
usuário. Instalar no escopo do sistema é um fluxo separado e precisaria
de destino, consentimento e um contrato próprio. A alternativa atual
é detectar remotos de sistema no diagnóstico local. Testes devem cobrir
remoto de sistema exclusivo, identidade simultânea user/system com
mesmo nome, GPG inválido, publicação parcial, cache incompatível,
conflitos, tempo esgotado e cancelamento.

## Distribuição e atualização do próprio InstallApps

Exemplo mínimo. A pessoa pede a consulta de versões estáveis, revisa um
AppImage de versão superior e aprova aquele pacote. Uma operação de
script ainda está ativa. A aplicação informa o impedimento e preserva
a sessão. Após o encerramento, um atualizador externo confere os bytes,
substitui a instalação e registra a versão de recuperação.

Hoje `InstallApps` e suas sete portas gerenciam perfis e scripts. A
execução de scripts exige consentimento específico e o supervisor
controla a árvore de processos. Imputar manutenção do próprio executável
ao `Runner` colocaria a troca do binário sob o processo que precisa
encerrar. O script de manutenção externo e explícito funciona com v1.4.
A outra alternativa é a integração por uma porta de distribuição
separada do catálogo e pela mesma transação do instalador.

```diff
+struct BuildInfo { version: String, revision: String, target: String }
+struct InstallationInfo { build: BuildInfo, format: DistributionFormat, managed: bool }
+struct ReleaseInfo { version: String, source: UpdateSource, asset_sha256: String }
+struct UpdatePlan { id: Id, installed: InstallationInfo, candidate: ReleaseInfo, digest: String }
+struct UpdateConsent { plan: Id, digest: String }
+enum UpdateStatus { Staged, AwaitingClose, Installed, Restored, Failed }
+trait Distribution: Send + Sync {
+    fn installed(&self) -> Result<InstallationInfo>;
+    fn releases(&self, source: &UpdateSource, cancel: &AtomicBool) -> Result<Vec<ReleaseInfo>>;
+    fn prepare(&self, plan: &UpdatePlan, consent: UpdateConsent,
+               cancel: &AtomicBool) -> Result<UpdateStatus>;
+}
```

O diff é indicativo e os nomes que dependem de aprovação permanecem
fora do código. `UpdateSource` contém a origem esperada, canal e
identidade da âncora. O plano também precisa vincular arquitetura,
destino e formato. `BuildInfo` identifica fontes, perfil e revisões
de GUI e contrato, enquanto `InstallationInfo` conhece o local e o
formato gerenciados. O caminho local ficaria omitido para suporte.
O serviço decide versão, canal, compatibilidade e bloqueio de execução.
Antes de preparar, consome o consentimento uma vez e revalida ambos os
lados da atualização. A GUI apresenta as notas vivas da origem e pede
aprovação. O atualizador independente recebe um pedido fechado,
valida assinatura, manifesto e arquivo, obtém a trava de manutenção,
reconfere a instalação e publica a troca após a saída normal da sessão.

Assinatura separada de um manifesto que vincula origem, versão, alvo,
asset e checksum, verificada com a chave distribuída por um canal já
confiado. Uma soma obtida junto ao pacote detecta corrupção, mas os dois
arquivos podem ser trocados pela mesma origem comprometida. A âncora
prévia precisa de política de rotação e revogação. A seleção interna
deve recusar prévias e downgrades por padrão e rejeitar replay que
contrarie a versão já instalada.

Use uma área de manutenção privada, independente dos perfis, com
consentimento descartável e registro de execução/recovery. Nenhuma
migração de catálogo faz parte da substituição. Quando uma versão nova
exigir esquema incompatível, o plano inclui backup consistente e
confirmação antes da primeira abertura. Para voltar, valide a
compatibilidade e preserve os dados existentes. Arquivos antigos,
nativos, AppImages, distribuições não gerenciadas e versões sem
metadados precisam ter comportamento documentado. Cancelar durante
consulta ou download descarta o temporário. Depois de iniciar a
publicação, finalize a verificação ou restaure a cópia anterior.

Testes necessários incluem manifesto adulterado, chave errada, hash
incorreto, consentimento revogado ou reaproveitado, arquivo trocado
entre etapas, sessão ativa, mudança concorrente da instalação,
cancelamento, publicação parcial, queda de processo, falha na
verificação pós-publicação, migração incompatível e recuperação sem
perda de dados.

## Atualizar aplicativos da biblioteca

O fluxo mais recente propõe uma única revisão que indica o efeito previsto no destino. A opção técnica a seguir é uma proposta anterior para discussão.

Uma ampliação separada pode incluir `Operation::Update` e a respectiva
capacidade e invocação fechada. Isso muda matches exaustivos, exige
compatibilidade da serialização de declarações, resultados, planos e
JSON portátil, e altera a geração dos digests de consentimento. Scripts
legados continuam sem a capacidade de atualizar. Um novo protocolo
precisa de confirmação por revisão e continua incapaz de inferir
suporte a partir do texto Bash. As migrações não devem transformar
resultados antigos em Update. Teste a matriz de revisões e capacidades,
os dois supervisores, a ordem de argumentos, cancelamento e consumo do
consentimento; nenhuma dessas operações atualiza automaticamente o
próprio InstallApps.
