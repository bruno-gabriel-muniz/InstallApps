# GUI v0.2 e contratos para revisão de Bruno

O [contrato público](../core/src/contracts.rs) e a cópia de referência do teste consumidor permanecem em v1.1. Os blocos de diff deste documento são propostas para o chat de desenho. Nenhum deles está em vigor.

## Já disponível

- `Outcome { script: Id, revision: Id, … }` e migração 002. Um registro legado sem correspondência confiável usa `Id::nil()` para o script, conserva revisão e log e aparece como não identificado. Cobertura em `legacy_history_is_scoped_and_keeps_unidentified_logs`, `offline` e na jornada GTK de arquivamento.
- `InstallApps::resolve(&self, profile: Id, destination: Destination, selected: Option<&BoxInfo>) -> Result<ExecutionSite>` e `Environment::resolve`. S03 e S17 verificam o ambiente sem salvar uma versão ou iniciar caixa. Teste `resolve_before_save_checks_profile_and_live_identity`.
- `inspect` chama `Environment::check` no destino efetivo. `plan` fixa os requisitos por passo e `execute` revalida. O pré-prompt padrão já orienta verificar dependências, evitar sudo, chamadas ao host e criação de caixas.

## S18 e D11 · Criar uma caixa

Com um perfil vazio, `InstallApps::boxes(&self) -> Result<Vec<BoxInfo>>` pode retornar uma lista vazia. `Environment::resolve(&self, destination: Destination, selected: Option<&BoxInfo>) -> Result<ExecutionSite>` só consulta uma caixa já ativa. Não existe operação para criar uma caixa. S18, D11 e F16 aguardam contrato. Proposta de porta de efeito separada e aprovação efêmera própria na fachada, desvinculada de Consent de execução.

```diff
+pub struct BoxSpec { pub name: String, pub image: String, pub runtime: String }
+pub struct BoxPlan { pub id: Id, pub profile: Id, pub generation: u64, pub spec: BoxSpec, pub digest: String }
+pub struct BoxConsent { pub plan: Id, pub digest: String }
+pub trait BoxCreator: Send + Sync {
+    fn validate(&self, spec: &BoxSpec) -> Result<()>;
+    fn create(&self, spec: &BoxSpec, cancel: &AtomicBool) -> Result<BoxInfo>;
+}
 pub trait InstallApps: Send + Sync {
+    fn plan_box(&self, profile: Id, spec: BoxSpec) -> Result<BoxPlan>;
+    fn create_box(&self, consent: BoxConsent, cancel: &AtomicBool) -> Result<BoxInfo>;
```

Sem migração. Validar nome, imagem por digest, runtime rootless local, execução fora de contêiner e conflito antes e após confirmação. O plano vincula todos esses dados. D11 informa downloads, espaço e compartilhamento. Consumo único, prazo e saída limitados, cancelamento sem remoção ou inicialização automática. Conferir identidade por nova enumeração, informando estado parcial em erro. Testar também cancelamento anterior ao efeito, revogação, alteração de imagem, criação sem iniciar e ausência de chamadas ao Runner. A opção dedicada depende do vínculo a seguir.

## S03, S09 e S17 · Vínculo local por script

`LocalContext.preferred_box: Option<String>` admite uma preferência. `InstallApps::plan(&self, profile: Id, scripts: &[Id]) -> Result<Plan>` não recebe uma seleção concreta. Para A e B com `Target.destination == Distrobox`, escolher uma caixa para B mudaria a de A. `inspect(&self, profile: Id, draft: &Draft) -> Result<Check>` tampouco recebe o ID. Proposta para que o próprio núcleo resolva a mesma escolha ao inspecionar e planejar.

```diff
+pub struct BoxBinding { pub script: Id, pub runtime: String, pub container_id: String }
 pub struct LocalContext {
+    #[serde(default)]
+    pub bindings: Vec<BoxBinding>,
 pub trait InstallApps: Send + Sync {
-    fn inspect(&self, profile: Id, draft: &Draft) -> Result<Check>;
+    fn inspect(&self, profile: Id, script: Id, draft: &Draft, selected: Option<&BoxInfo>) -> Result<Check>;
 pub enum Change {
     Save {
+        binding: Option<BoxBinding>,
 pub struct Write {
+    pub context_update: Option<LocalContext>,
```

O ID novo já é escolhido antes de salvar. O argumento selected permite conferir uma escolha ainda não salva. Armazenar o vínculo junto com a versão na mesma transação local, remover ao arquivar ou mudar para Direct. Usar a preferência só sem vínculo explícito. Nenhuma identidade de caixa em Draft, Git, arquivo portátil ou prompt. Campo ausente migra para lista vazia. Testar duas caixas, nomes reutilizados, troca de perfil, conflito de geração, rollback, expiração do plano, importação sem vínculos e recusa de caixa parada sem fallback.

## S04 e S17 · Fatos do destino e ferramentas

`InstallApps::collect(&self, fields: &[Field]) -> Result<Vec<Fact>>` consulta o sistema do aplicativo. `ExecutionSite.system: Host` inclui distro, versão, arquitetura e gerenciadores. `Check` só traz bloqueios e avisos. Em host e caixa de distribuições diferentes não há como representar em `Request.context: Vec<Fact>` a origem separada de cada dado técnico ou a disponibilidade estruturada de ferramentas. Proposta para o conjunto fechado de campos.

```diff
 pub enum Field {
+    SiteOs, SiteVersion, SiteArch, SiteManagers, SiteTools,
 pub trait InstallApps: Send + Sync {
+    fn collect_site(&self, profile: Id, site: &ExecutionSite, fields: &[Field]) -> Result<Vec<Fact>>;
 pub trait Environment: Send + Sync {
+    fn tools(&self, site: &ExecutionSite) -> Result<Vec<String>>;
```

Revalidar o destino no núcleo. Reusar Host e limitar tools a uma lista fixa de comandos e disponibilidade, sem caminhos ou inventário. Fatos temporários, sem migração ou persistência em LocalContext. Validar campos em collect, compose e save_context. Testar origem, autorização por campo, pré-prompt desligado, troca de caixa durante coleta, indisponibilidade, ausência de nomes, IDs e credenciais no texto, recusa de envio automático com dados. Nenhuma consulta de runtime no desktop.
