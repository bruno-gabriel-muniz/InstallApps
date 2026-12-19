# Proposta v1.3 · Descoberta e verificação de imagens

**Para revisão de Bruno.** O [contrato v1.2](../../core/src/contracts.rs) e a [referência do consumidor](../../core/tests/approved.txt) continuam vigentes. O diff abaixo é uma proposta de assinaturas. Sua aprovação exigiria atualizar os implementadores dos três traits, os espiões, a referência e o consumidor juntos. Mantém sete portas, a composição da aplicação, os dados portáteis e a persistência atual.

## Onde a GUI encontra o limite

| Pedido | O que a v1.2 fornece | O que falta |
|---|---|---|
| Procurar um nome que não esteja no perfil | `InstallApps::open` retorna `Library.scripts`. `Script` contém ID, agente e revisão. | Catálogo por fonte, aliases, relações, pacotes, estado e idade. Não há vínculo entre aplicativo e script. |
| Preparar Flatpak | `detect().managers` pode incluir o executável. `inspect` verifica um rascunho já escrito. | Enumerar remotos configurados para o usuário, consultar AppStream, validar a referência no ambiente atual e produzir um rascunho. |
| Verificar Ubuntu 24.04 | `BoxSpec.image` exige digest. `BoxCreator::validate` é local e `BoxCheck` informa presença, espaço e avisos. | Obter e conferir os metadados do registro e a arquitetura antes de `plan_box`. |

Exemplo mínimo com perfil existente, sem operação em curso e nome livre. A tentativa revoga a prévia anterior e devolve `Kind::Invalid` antes de chamar o adaptador.

```rust
let spec = BoxSpec {
    name: "dev".into(),
    image: "docker.io/library/ubuntu:24.04".into(),
    runtime: "podman".into(),
};
assert_eq!(api.plan_box(profile, spec).unwrap_err().kind, Kind::Invalid);
```

Com a proposta, o worker chama `api.verify_image(profile, &spec.image, &cancel)` quando a pessoa escolhe **Verificar imagem**. A tela mostra `verified.pinned`. Somente **Revisar criação** envia `BoxSpec { image: verified.pinned, ..spec }` a `plan_box`. A referência em D11 vem de `plan.spec.image`. O campo `plan.digest` identifica o plano completo e continua vinculado a `BoxConsent`.

## Diff Rust para revisão

```diff
--- a/core/src/contracts.rs
+++ b/core/src/contracts.rs
@@ -379,8 +379,79 @@
     pub sha256: String,
     pub warnings: Vec<String>,
 }
+/// Identidade do remoto de usuário, com impressão da configuração e da chave.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct UserRemote {
+    pub name: String,
+    pub fingerprint: String,
+}
+/// Referência de aplicativo, sempre no escopo do usuário.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct FlatpakRef {
+    pub remote: UserRemote,
+    pub app_id: String,
+    pub arch: String,
+    pub branch: String,
+}
+/// Informação de exibição. Relações documentadas apontam para outras chaves.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct AppEntry {
+    pub key: String,
+    pub name: String,
+    pub aliases: Vec<String>,
+    pub summary: String,
+    pub maintainer: Option<String>,
+    pub version: Option<String>,
+    pub source: String,
+    pub related: Vec<String>,
+    pub package: Option<FlatpakRef>,
+}
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub enum CatalogState {
+    Ready,
+    NoFlatpak,
+    NoUserRemote,
+    NoMetadata,
+    Offline,
+}
+/// Metadados locais, inclusive os antigos ainda úteis para pesquisa.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct AppCatalog {
+    pub entries: Vec<AppEntry>,
+    pub remotes: Vec<UserRemote>,
+    pub updated_utc: Option<i64>,
+    pub state: CatalogState,
+}
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum CatalogMode {
+    Local,
+    Refresh,
+}
+/// Manifesto de uma plataforma. pinned é a imagem qualificada com digest.
+#[derive(Debug, Clone, PartialEq, Eq)]
+pub struct VerifiedImage {
+    pub requested: String,
+    pub pinned: String,
+    pub arch: String,
+}
 /// Fachada de casos de uso do desktop. Toda operação verifica o escopo do perfil.
 pub trait InstallApps: Send + Sync {
+    /// Lê o índice local. Só Refresh permite atualizar metadados pela rede.
+    fn apps(&self, profile: Id, mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog>;
+    /// Revalida origem, escopo e referência locais e devolve somente um rascunho.
+    fn prepare_flatpak(
+        &self,
+        profile: Id,
+        selected: &FlatpakRef,
+        cancel: &AtomicBool,
+    ) -> Result<Draft>;
+    /// Consulta explícita de metadados para a plataforma local, sem criar plano.
+    fn verify_image(
+        &self,
+        profile: Id,
+        reference: &str,
+        cancel: &AtomicBool,
+    ) -> Result<VerifiedImage>;
     /// Lista perfis disponíveis sem carregar seus scripts.
     fn profiles(&self) -> Result<Vec<Profile>>;
     /// Cria perfil vazio com preferências iniciais e nome local único.
@@ -523,6 +594,10 @@
 }
 /// Detecção e verificações sem efeitos de instalação.
 pub trait Environment: Send + Sync {
+    /// Inventário e cache de metadados sem instalação nem inclusão de remotos.
+    fn apps(&self, mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog>;
+    /// Confere novamente a referência na instalação de usuário, sem rede.
+    fn check_flatpak(&self, selected: &FlatpakRef, cancel: &AtomicBool) -> Result<()>;
     /// Lê dados locais sem interpretar os arquivos como comandos.
     fn detect(&self) -> Result<Host>;
     /// Lê somente as categorias técnicas pedidas, sem rede ou elevação.
@@ -542,6 +617,13 @@
 }
 /// Efeito local explícito de criação de caixa, separado da execução de Bash.
 pub trait BoxCreator: Send + Sync {
+    /// Consulta registro e metadados da plataforma Linux solicitada, sem camadas.
+    fn verify_image(
+        &self,
+        reference: &str,
+        arch: &str,
+        cancel: &AtomicBool,
+    ) -> Result<VerifiedImage>;
     /// Valida a especificação e condições locais, sem rede ou efeitos no runtime.
     fn validate(&self, spec: &BoxSpec) -> Result<BoxCheck>;
     /// Cria caixa sem iniciá-la, com prazo, saída e cancelamento limitados.
```

## Origem e preparo de aplicativos

1. **Leitura local.** A fachada confere o perfil. O adaptador consulta somente os [remotos Flatpak do usuário e metadados locais](https://docs.flatpak.org/en/latest/flatpak-command-reference.html). Uma atualização explícita pode buscar metadados das fontes já habilitadas. Não inclui remotos, não transmite consultas, dados do perfil ou nomes de scripts. A GUI combina o índice com o perfil aberto em memória. Uma tecla nunca dispara rede.
2. **Identidade.** A chave inclui a fonte e a referência completa. Uma ficha sem pacote pode apontar para alternativas documentadas por chave. Só aceitar aliases e relações com origem identificada. Um cliente de terceiros tem identidade própria. Deduplicar pela chave, ordenar por igualdade, prefixo e termos, desempatar por nome e chave. Selecionar um script continua uma decisão humana.
3. **Cache.** Proponho 32 MiB no total em `$XDG_CACHE_HOME/installapps` (fallback `~/.cache/installapps`), com versão do formato, identidade do remoto, arquitetura e data UTC. Gravar atomicamente em área privada após validação. Usar o instante mais antigo das fontes incluídas para mostrar a idade. Marcar como desatualizado após 24 h, inclusive se a data faltar ou estiver no futuro. Descartar registros incompatíveis ou de origem removida. Preservar o último índice válido em caso de erro. Nenhuma gravação em SQLite, Git ou exportações.
4. **Preparar.** A fachada valida a identidade exata e o destino direto, exige Flatpak disponível e arquitetura compatível. O adaptador confere outra vez o remoto habilitado, sua impressão, o escopo de usuário e a referência `app/ID/arquitetura/ramo`. Rejeitar origem ambígua, opções, espaços, controles ou caracteres de shell nos identificadores. Gerar Bash de modelo fixo com `--user` e referência integral validada, sem interpolar textos AppStream. Usar `Target` direto com requisito `flatpak`. A versão publicada é informativa. A revisão fixa o código, sem garantia de congelar o conteúdo futuro do remoto. Entregar o `Draft` editável em S03. Salvar, revisar e executar continuam separados.

O limite da validação do remoto é a preparação. Um script Bash salvo contém o nome do remoto e a referência, sem a impressão da configuração. Se o remoto mudar depois, a execução genérica da v1.2 não confere essa impressão. Mostrar esse limite ao preparar o rascunho. Exigir a mesma identidade até a execução demandaria vincular a origem à versão salva e revalidá-la no plano e na execução.

## Registro OCI e ciclo de vida

O adaptador consulta por HTTPS apenas o [manifesto OCI](https://specs.opencontainers.org/distribution-spec/), o [índice de plataformas](https://specs.opencontainers.org/image-spec/image-index/) e a configuração necessária. Restringir a operação online aos registros e repositórios documentados do seletor. Uma referência manual imutável continua admitida pelo fluxo local existente. Recusar origem inesperada, redirecionamento não autorizado e respostas acima de 4 MiB por documento. Validar registro, caminho, tipo de mídia, tamanho e SHA-256 dos bytes, inclusive de cada descritor seguido. Selecionar o manifesto Linux da arquitetura local normalizada e conferir a configuração. Rejeitar plataforma ausente ou ambígua. Nunca buscar camadas ou iniciar caixa durante a verificação.

Para a primeira versão, limitar o adaptador às combinações de registro, repositório e tag da [tabela de S18](interfaces.md#estado-e-confirmação). Configurar por registro os destinos HTTPS admitidos para manifesto e autenticação anônima. Recusar desafios que indiquem outro servidor ou solicitem escopo além da leitura do repositório selecionado. Não enviar credenciais locais. Mapear `x86_64` para `amd64` e `aarch64` para `arm64`. Se houver variantes incompatíveis ou não for possível determinar um único manifesto compatível, devolver `Incompatible`.

A fachada compara a resposta com o pedido e confere o formato da imagem imutável. Uma troca de seleção, nome, perfil ou referência desabilita a revisão, cancela a consulta e descarta a prévia pelo ID com `discard_box_plan`. Mesmo em A → B → A, a GUI exige o mesmo número de requisição, página e perfil. Revalidar a geração após operações bloqueantes. Ao fechar D11, descartar o plano salvo se ainda não tiver sido consumido. Manter a criação parada, Podman local rootless, consentimento único e vínculo explícito ao salvar.

## Falhas e testes propostos

Sugiro prazos totais de 5 s para consultas locais, 30 s para atualizar e 15 s para verificar a imagem. Conferir `AtomicBool` antes do trabalho, entre leituras e antes da publicação. Encerrar filhos do adaptador ao cancelar ou expirar. Não segurar a trava de mutação durante a rede. O GTK mostra progresso e permite cancelar. A biblioteca continua disponível em todos os estados.

| Resultado | Resposta da interface |
|---|---|
| `Ready` sem correspondência | Mostrar consulta vazia ou nenhum resultado conforme o campo. |
| `NoFlatpak`, `NoUserRemote`, `NoMetadata`, `Offline` | Explicar a causa, identificar dados antigos e oferecer nova tentativa. |
| `Invalid`, `Missing`, `Incompatible`, `Conflict` | Corrigir a referência, trocar plataforma ou renovar a seleção. |
| `Unavailable`, `Timeout`, `Process`, `Storage` | Exibir mensagem segura e permitir nova tentativa, sem trocar automaticamente de fonte ou destino. |
| `Cancelled` | Retornar ao formulário sem publicar resultado ou conceder autorização. |

Após aprovação, ampliar o consumidor externo e usar espiões, XDG temporário, AppStream de teste e registro simulado. Cobrir remotos de sistema e usuário homônimos, troca da chave, metadados hostis, IDs inválidos, cache cheio ou corrompido, expiração, busca sem tráfego, offline e atualização concorrente. Verificar índice multiplataforma, digest divergente, resposta tardia, arquitetura incompatível, ausência de chamadas de camadas, cancelamento e prazo. No GTK, conferir que o digest exibido chega intacto a D11 e que preparar nunca grava, instala ou envia. Estes casos online dependem do contrato proposto.
