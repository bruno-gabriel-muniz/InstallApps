use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use uuid::Uuid;

/// Identidade estável. Nunca use nome visível como caminho ou chave.
pub type Id = Uuid;
/// Falhas tratáveis pela interface. A mensagem é segura para o usuário.
pub type Result<T> = std::result::Result<T, Failure>;
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Invalid,
    Missing,
    Conflict,
    Incompatible,
    Unavailable,
    Cancelled,
    Timeout,
    Storage,
    Process,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Failure {
    pub kind: Kind,
    pub message: String,
}
/// Preferências pertencem ao perfil local ativo.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Graphite,
    Paper,
    Ocean,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Settings {
    pub theme: Theme,
    pub preamble: String,
    pub use_preamble: bool,
    pub default_agent: Option<Id>,
    pub timeout_secs: u32,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Profile {
    pub id: Id,
    pub name: String,
}
/// Manual usa a área de transferência por ação humana. Ollama recebe somente o texto aprovado.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub enum Provider {
    Manual,
    Ollama { model: String },
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Agent {
    pub id: Id,
    pub name: String,
    pub provider: Provider,
}
/// Dados detectados localmente, sem nome do usuário, hostname ou variáveis secretas.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Host {
    pub distro: String,
    pub version: String,
    pub arch: String,
    pub managers: Vec<String>,
    pub immutable: bool,
    pub container: bool,
}
/// Preferência usada ao sugerir o destino de novos scripts.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    PreferDistrobox,
    Direct,
    Ask,
}
/// Nível declarado pelo usuário, utilizado somente para adaptar explicações.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Experience {
    Beginner,
    Intermediate,
    Advanced,
    Unspecified,
}
/// Preferência local de apresentação, independente da experiência técnica.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ResponseLevel {
    Brief,
    #[default]
    Guided,
    Technical,
}
/// Campos fechados que podem ser solicitados individualmente.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    Os,
    Version,
    Arch,
    Cpu,
    Ram,
    Gpu,
    FreeSpace,
    Desktop,
    Managers,
    Immutable,
    Container,
    Distrobox,
    Experience,
    Preferences,
    Destination,
    SiteOs,
    SiteVersion,
    SiteArch,
    SiteManagers,
    SiteTools,
}
/// Observação editável. Timestamp opcional em segundos UTC para indicar desatualização.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Fact {
    pub field: Field,
    pub value: String,
    pub detected_utc: Option<i64>,
}
/// Contexto local por perfil e máquina. Nunca compõe o backup ou histórico Git.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct LocalContext {
    pub facts: Vec<Fact>,
    pub experience: Experience,
    /// Ausência em contexto antigo equivale a Guided. A escolha no pedido é temporária.
    #[serde(default)]
    pub response_level: ResponseLevel,
    pub preferences: String,
    pub strategy: Strategy,
    pub preferred_box: Option<String>,
    /// Vínculos explícitos privados por script. Contextos legados começam sem vínculos.
    #[serde(default)]
    pub bindings: Vec<BoxBinding>,
}
/// Classe portátil do destino para o qual o Bash foi escrito. Nunca carrega o nome da caixa.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    Direct,
    Distrobox,
}
/// Caixa existente do usuário. Identidade verificada no runtime local.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct BoxInfo {
    pub name: String,
    pub runtime: String,
    pub container_id: String,
    pub running: bool,
}
/// Identidade local persistida. O nome é informativo e não substitui o ID integral.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct BoxBinding {
    pub script: Id,
    pub name: String,
    pub runtime: String,
    pub container_id: String,
}
/// Intenção explícita para um rascunho. Keep conserva o vínculo, Preferred remove-o.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub enum BoxSelection {
    Keep,
    Preferred,
    Explicit(BoxInfo),
}
/// Especificação local de criação. Imagem qualificada e fixada por digest.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct BoxSpec {
    pub name: String,
    pub image: String,
    pub runtime: String,
}
/// Prévia local sem aquisição de imagem nem alteração do runtime.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct BoxCheck {
    pub image_present: bool,
    pub free_bytes: Option<u64>,
    pub warnings: Vec<String>,
}
/// Plano efêmero de criação, independente de planos de instalação.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct BoxPlan {
    pub id: Id,
    pub profile: Id,
    pub generation: u64,
    pub spec: BoxSpec,
    pub check: BoxCheck,
    pub digest: String,
}
/// Consentimento de uso único exclusivo para a criação exibida.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct BoxConsent {
    pub plan: Id,
    pub digest: String,
}
/// Comandos fixos inspecionados no destino. Não é um inventário de pacotes.
pub const SITE_TOOLS: &[&str] = &[
    "bash", "git", "curl", "wget", "tar", "gzip", "unzip", "python3", "node", "npm",
];
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAvailability {
    Available,
    Missing,
    Unknown,
}
/// Disponibilidade de um comando permitido, sem caminho nem saída bruta.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct ToolStatus {
    pub name: String,
    pub availability: ToolAvailability,
}
/// Ambiente efetivo de um passo. None identifica execução direta.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct ExecutionSite {
    pub system: Host,
    pub selected_box: Option<BoxInfo>,
}
/// Listas vazias significam qualquer valor. Todos os comandos indicados são necessários.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Target {
    pub destination: Destination,
    pub distros: Vec<String>,
    pub arches: Vec<String>,
    pub requires: Vec<String>,
}
/// Conteúdo integral de uma versão. Agente preferido pode mudar sem alterar a autoria histórica.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Draft {
    pub name: String,
    pub description: String,
    pub bash: String,
    pub target: Target,
    pub author: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Revision {
    pub id: Id,
    pub script: Id,
    pub content: Draft,
    pub sha256: String,
    pub commit: String,
    pub created_utc: i64,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Script {
    pub id: Id,
    pub agent: Option<Id>,
    pub head: Revision,
}
/// A ordem define a sequência de execução. Um script aparece no máximo uma vez por grupo.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Group {
    pub id: Id,
    pub name: String,
    pub scripts: Vec<Id>,
}
/// Visão consistente de um perfil. Não inclua segredos nem repositórios.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Library {
    pub profile: Profile,
    pub settings: Settings,
    pub agents: Vec<Agent>,
    pub scripts: Vec<Script>,
    pub groups: Vec<Group>,
}
/// Versão de catálogo para impedir gravação sobre uma edição concorrente.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Snapshot {
    pub generation: u64,
    pub data: Library,
}
/// Operações atômicas validadas no núcleo. expected_head ausente cria um script novo.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub enum Change {
    Rename(String),
    Preferences(Settings),
    PutAgent(Agent),
    RemoveAgent(Id),
    Assign {
        script: Id,
        agent: Option<Id>,
    },
    Save {
        script: Id,
        expected_head: Option<Id>,
        draft: Draft,
        agent: Option<Id>,
        selection: BoxSelection,
    },
    RemoveScript(Id),
    PutGroup(Group),
    RemoveGroup(Id),
}
/// Pedido em linguagem natural. A versão base é opcional em criações.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Request {
    pub agent: Agent,
    pub goal: String,
    pub base: Option<Revision>,
    pub context: Vec<Fact>,
    pub preamble: Option<String>,
}
/// Texto exato a exibir antes do envio. O destino também faz parte da revisão.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Prompt {
    pub agent: Agent,
    pub text: String,
}
/// Sugestão editável sem permissão de execução ou gravação automática.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Proposal {
    pub bash: String,
    pub explanation: String,
}
/// Verificações locais e avisos por versão. Avisos não certificam segurança.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Check {
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
}
/// Operação solicitada para uma revisão ativa.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// Solicita instalação; em ConvergentV1, instala, atualiza ou preserva conforme a revisão.
    #[default]
    Install,
    /// Verifica o estado atual executando o Bash revisado.
    Check,
    /// Solicita a remoção do aplicativo.
    Uninstall,
}
/// Protocolo declarado da revisão. Uma declaração de Bash não garante seu comportamento.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub enum ScriptCapabilities {
    /// Instalação com zero argumentos.
    #[default]
    Legacy,
    /// Instalação explícita e operações opcionais.
    FlagsV1 {
        /// A revisão aceita `--check`.
        check: bool,
        /// A revisão aceita `--uninstall`.
        uninstall: bool,
    },
    /// Instalação convergente confirmada localmente para a revisão e declaração exatas.
    /// Em Bash, zero argumentos equivale manualmente a --install; na fachada usa
    /// Invocation::Install. --help é apenas documentação no terminal. Argumentos
    /// extras ou desconhecidos devem ser recusados pelo Bash declarado.
    ConvergentV1 {
        /// A revisão Bash aceita verificação individual com consentimento próprio.
        check: bool,
        /// A revisão Bash declara remoção; a fachada ainda exige prova de propriedade.
        uninstall: bool,
    },
}
/// Declaração portátil de execução convergente. Nunca inclui confirmação local, segredos
/// ou identidade da instalação de usuário. O modo é obrigatório somente em ConvergentV1.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub enum Convergence {
    /// Referência canônica completa app/ID/ARCH/BRANCH. O remoto é selecionado localmente.
    /// Em ConvergentV1 gerenciado, check e uninstall são false: as operações são da fachada.
    Flatpak { reference: String },
    /// Declara uma candidata única e guardas conferidas nos bytes do Bash.
    /// source é a origem HTTPS canônica sem credenciais, parâmetros ou fragmento.
    /// artifact é o SHA-256 minúsculo dos bytes que o Bash deve validar antes dos efeitos.
    Bash { candidate: ReviewedCandidate },
}
/// Declaração portátil vinculada ao ID e ao SHA-256 do Bash revisado.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDeclaration {
    /// Revisão à qual a declaração pertence.
    pub revision: Id,
    /// Hash dos bytes exatos do Bash.
    pub sha256: String,
    /// Protocolo e operações declarados.
    pub capabilities: ScriptCapabilities,
    /// Ausente em Legacy e FlagsV1. O arquivo portátil exige v3 para ConvergentV1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convergence: Option<Convergence>,
}
/// Estado local das capacidades de uma revisão.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct RevisionCapabilities {
    /// Declaração da revisão. Sem registro explícito, usa Legacy.
    pub declaration: CapabilityDeclaration,
    /// Confirmação local para a declaração exata.
    pub locally_confirmed: bool,
    /// Vínculo privado na confirmação de Flatpak, ausente em todos os outros casos.
    /// Mudança de remoto/configuração exige nova confirmação explícita.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flatpak: Option<FlatpakRef>,
}
/// Pedido individual vinculado à revisão esperada do script ativo.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationRequest {
    /// Identidade do script ativo.
    pub script: Id,
    /// Revisão ativa apresentada ao consumidor.
    pub expected_revision: Id,
    /// Operação solicitada.
    pub operation: Operation,
}
/// Seleção fechada dos argumentos posicionais enviados ao Bash.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Invocation {
    /// Zero argumentos.
    #[default]
    NoArguments,
    /// Um argumento literal `--install`.
    Install,
    /// Um argumento literal `--check`.
    Check,
    /// Um argumento literal `--uninstall`.
    Uninstall,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Step {
    pub revision: Revision,
    pub site: ExecutionSite,
    pub check: Check,
    /// Operação efetiva vinculada ao digest.
    pub operation: Operation,
    /// Argumentos derivados pela fachada e vinculados ao digest.
    pub invocation: Invocation,
}
/// Plano transitório produzido localmente. digest vincula perfil, geração, ambiente e passos.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Plan {
    pub id: Id,
    pub profile: Id,
    pub generation: u64,
    pub host: Host,
    pub steps: Vec<Step>,
    pub digest: String,
    pub timeout_secs: u32,
}
/// Confirmação explícita, de uso único, vinculada ao plano exibido.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Consent {
    pub plan: Id,
    pub digest: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    TimedOut,
    Skipped,
    Interrupted,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Outcome {
    /// Identidade estável preservada mesmo após arquivar o script.
    /// Em resultados legados sem vínculo verificável, nil representa ausência.
    #[serde(default, skip_serializing_if = "Id::is_nil")]
    pub script: Id,
    pub revision: Id,
    pub destination: Destination,
    /// Operação vinculada ao passo. Resultados antigos representam instalação.
    #[serde(default)]
    pub operation: Operation,
    /// Invocação vinculada ao passo. Resultados antigos usam zero argumentos.
    #[serde(default)]
    pub invocation: Invocation,
    pub status: Status,
    pub code: Option<i32>,
    pub log: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Run {
    pub id: Id,
    pub profile: Id,
    pub started_utc: i64,
    pub ended_utc: Option<i64>,
    pub status: Status,
    pub results: Vec<Outcome>,
}
/// Eventos ordenados para atualizar o progresso sem bloquear o executor.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub enum Event {
    Started(Id),
    Output {
        revision: Id,
        text: String,
    },
    Finished(Outcome),
    /// Atualização de linha do histórico revisado já persistida. index começa em zero.
    Reviewed {
        run: Id,
        index: usize,
        result: Box<ReviewedResult>,
    },
}
/// Prévia não confiável até revalidação do mesmo arquivo na importação.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Preview {
    pub name: String,
    pub scripts: usize,
    pub groups: usize,
    pub agents: usize,
    pub sha256: String,
    pub warnings: Vec<String>,
}
/// Identidade do remoto de usuário, com impressão da configuração e da chave.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UserRemote {
    pub name: String,
    pub fingerprint: String,
}
/// Referência de aplicativo, sempre no escopo do usuário.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FlatpakRef {
    pub remote: UserRemote,
    pub app_id: String,
    pub arch: String,
    pub branch: String,
}
/// Estado conhecido para uma identidade e destino. Somente consulta positiva confirma ausência.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationState {
    Absent,
    /// Instalação identificada, com precedência ainda inconclusiva.
    Installed,
    /// Mesma candidata ou implantação comprovadamente mais recente.
    UpToDate,
    /// Candidata autenticada, compatível e comprovadamente superior.
    UpdateAvailable,
    /// Informação insuficiente ou não consultada, sem falha de uma consulta efetiva.
    Unknown,
    Incompatible,
    /// Consulta falhou ou expirou. Cancelamento de consulta interrompe a revisão.
    QueryFailed,
}
/// Candidata exata. No modo gerenciado, source é rótulo seguro do remoto e artifact é
/// o commit OSTree autenticado. Em Bash os valores são declarados, com o formato de Convergence.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ReviewedCandidate {
    pub version: String,
    pub source: String,
    pub artifact: String,
}
/// Observação apresentada na revisão. Texto de Bash jamais preenche um estado observado.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct InstallationEvidence {
    pub state: InstallationState,
    pub installed_version: Option<String>,
    pub candidate: Option<ReviewedCandidate>,
    /// Causa segura de incompatibilidade, falha, incerteza ou preservação de versão superior.
    pub explanation: Option<String>,
}
/// Ação prevista. A operação solicitada permanece separada.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlannedEffect {
    /// Instalação sem argumentos, conforme o protocolo existente.
    LegacyInstall,
    Install,
    Update,
    Preserve,
    Remove,
    /// Só Bash individual: instalar, avançar para a candidata fixada ou preservar.
    /// A interface apresenta todos os ramos e suas guardas declaradas.
    ConditionalInstall,
    /// Executa diagnóstico Bash com consentimento próprio, sem efeito autorizado de instalação.
    BashCheck,
}
/// Efeito demonstrado por evidência independente do resultado do executor.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifiedEffect {
    Installed,
    Updated,
    Preserved,
    Removed,
}
/// Linha imutável da revisão. Uma linha impedida tem blocker e nenhum efeito planejado.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ReviewedStep {
    pub request: OperationRequest,
    pub name: String,
    pub sha256: String,
    pub destination: Destination,
    /// Ausente se o ambiente requerido não pôde ser resolvido.
    pub site: Option<ExecutionSite>,
    pub observation: InstallationEvidence,
    /// Presente no modo gerenciado após confirmação do vínculo, inclusive se a consulta falhar.
    pub flatpak: Option<FlatpakRef>,
    /// Some somente para Bash efetivamente elegível; nunca constrói argumentos livres.
    pub invocation: Option<Invocation>,
    pub effect: Option<PlannedEffect>,
    /// Em fila executável, esta linha é omitida com a causa mostrada antes da aprovação.
    pub blocker: Option<Failure>,
}
/// Revisão efêmera, somente para apresentação. Nem a serialização nem o digest conferem autoridade.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct InstallationReview {
    pub id: Id,
    pub profile: Id,
    pub generation: u64,
    pub digest: String,
    /// Ordem definitiva, incluindo todas as omissões e preservações.
    pub steps: Vec<ReviewedStep>,
    /// Exige ao menos uma ação executável e ausência de conflitos impeditivos de toda a fila.
    pub can_execute: bool,
}
/// Conclusão por linha, preservando a distinção entre execução e prova.
/// status é da linha. Sucesso do processo Bash com verified ausente aparece como
/// efeito não verificado. Em omissão, interrupção ou falha, reason explica a causa.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ReviewedResult {
    pub step: ReviewedStep,
    /// Ação coberta pelo consentimento, mesmo se a fila parar antes do passo.
    /// Em ConditionalInstall o vínculo de origem, artefato e guardas é declarativo.
    /// Ausente para preservações e omissões revisadas; BashCheck só autoriza diagnóstico.
    pub authorized: Option<PlannedEffect>,
    pub status: Status,
    /// Some somente quando houve resultado do supervisor Bash; nunca sintetizado.
    pub process: Option<Outcome>,
    /// Some só com reobservação independente e correspondência ao alvo e efeito fixados.
    /// Ausente para Bash, mesmo com código zero.
    pub verified: Option<VerifiedEffect>,
    /// Identidade e implantação observadas antes/depois de uma ação gerenciada.
    /// after pode existir mesmo depois de falha; só verified comprova o efeito previsto.
    pub flatpak_before: Option<FlatpakObservation>,
    pub flatpak_after: Option<FlatpakObservation>,
    pub reason: Option<Failure>,
}
/// Identidade da implantação no destino. Commit é identidade do artefato, não ordem
/// de versão. instance deve distinguir remoção/reinstalação e substituição externa
/// mesmo com o mesmo commit. Sem evidência suficiente, o adaptador bloqueia mutações.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct FlatpakDeployment {
    pub commit: String,
    pub instance: String,
}
/// Evidência do adaptador no escopo de usuário. Sem material de chave, caminhos ou credenciais.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct FlatpakObservation {
    pub evidence: InstallationEvidence,
    /// Identidade estável e local da instalação (máquina, usuário e repositório efetivo).
    pub installation: String,
    /// Some quando a implantação e a origem correspondem à referência consultada.
    pub deployed: Option<FlatpakDeployment>,
    /// Resumo canônico e reprodutível das condições de execução, incluindo origem,
    /// candidata, implantação, dependências, opções e capacidades do adaptador.
    /// Vinculado ao digest do consentimento; não é prova de propriedade.
    pub guard: String,
    /// Motivo pelo qual o adaptador não pode garantir o efeito solicitado.
    pub mutation_blocker: Option<Failure>,
}
/// Unidade interna à fronteira Core/Infra, produzida pela fachada após revisão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatpakPlan {
    pub site: ExecutionSite,
    pub reference: FlatpakRef,
    pub before: FlatpakObservation,
    /// Exclusivamente Install, Update ou Remove; o executor recusa os demais.
    pub effect: PlannedEffect,
}
/// Informação de exibição. Relações documentadas apontam para outras chaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub key: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub summary: String,
    pub maintainer: Option<String>,
    pub version: Option<String>,
    pub source: String,
    pub related: Vec<String>,
    pub package: Option<FlatpakRef>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogState {
    Ready,
    NoFlatpak,
    NoUserRemote,
    NoMetadata,
    Offline,
}
/// Metadados locais, inclusive os antigos ainda úteis para pesquisa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppCatalog {
    pub entries: Vec<AppEntry>,
    pub remotes: Vec<UserRemote>,
    pub updated_utc: Option<i64>,
    pub state: CatalogState,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogMode {
    Local,
    Refresh,
}
/// Manifesto de uma plataforma. pinned é a imagem qualificada com digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedImage {
    pub requested: String,
    pub pinned: String,
    pub arch: String,
}
/// Fachada de casos de uso do desktop. Toda operação verifica o escopo do perfil.
pub trait InstallApps: Send + Sync {
    /// Lê o índice local. Só Refresh permite atualizar metadados pela rede.
    fn apps(&self, profile: Id, mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog>;
    /// Revalida origem, escopo e referência locais e devolve somente um rascunho.
    fn prepare_flatpak(
        &self,
        profile: Id,
        selected: &FlatpakRef,
        cancel: &AtomicBool,
    ) -> Result<Draft>;
    /// Consulta explícita de metadados para a plataforma local, sem criar plano.
    fn verify_image(
        &self,
        profile: Id,
        reference: &str,
        cancel: &AtomicBool,
    ) -> Result<VerifiedImage>;
    /// Lista perfis disponíveis sem carregar seus scripts.
    fn profiles(&self) -> Result<Vec<Profile>>;
    /// Cria perfil vazio com preferências iniciais e nome local único.
    fn create(&self, name: &str) -> Result<Snapshot>;
    /// Carrega o catálogo e suas preferências em uma leitura consistente.
    fn open(&self, profile: Id) -> Result<Snapshot>;
    /// Confere geração, integridade e regras da alteração antes de persistir.
    fn apply(&self, profile: Id, generation: u64, change: Change) -> Result<Snapshot>;
    /// Retorna as versões da mais recente para a mais antiga, inclusive de scripts arquivados.
    fn versions(&self, profile: Id, script: Id) -> Result<Vec<Revision>>;
    /// Recupera as preferências locais sem iniciar nenhuma coleta.
    fn context(&self, profile: Id) -> Result<LocalContext>;
    /// Coleta só os campos técnicos autorizados para prévia temporária, sem gravar.
    fn collect(&self, fields: &[Field]) -> Result<Vec<Fact>>;
    /// Salva contexto local validado ou apaga com None, invalidando planos pendentes.
    fn save_context(
        &self,
        profile: Id,
        generation: u64,
        context: Option<LocalContext>,
    ) -> Result<Snapshot>;
    /// Lista caixas existentes após ação do usuário, sem criar ou iniciar nenhuma.
    fn boxes(&self) -> Result<Vec<BoxInfo>>;
    /// Resolve e valida o ambiente atual sem salvar versão nem iniciar caixa.
    fn resolve(
        &self,
        profile: Id,
        destination: Destination,
        selected: Option<&BoxInfo>,
    ) -> Result<ExecutionSite>;
    /// Resolve o destino do rascunho pela mesma regra usada em inspect e plan.
    fn resolve_draft(
        &self,
        profile: Id,
        script: Id,
        destination: Destination,
        selection: &BoxSelection,
    ) -> Result<ExecutionSite>;
    /// Coleta apenas fatos selecionados do destino revalidado, sem persistir ou transmitir.
    fn collect_site(
        &self,
        profile: Id,
        site: &ExecutionSite,
        fields: &[Field],
    ) -> Result<Vec<Fact>>;
    /// Verifica criação local e registra prévia efêmera, sem alterar o runtime.
    fn plan_box(&self, profile: Id, spec: BoxSpec) -> Result<BoxPlan>;
    /// Revoga a prévia correspondente ao perfil e ID, sem efeitos no runtime.
    fn discard_box_plan(&self, profile: Id, plan: Id) -> Result<()>;
    /// Consome o consentimento, revalida e cria caixa sem iniciar ou instalar scripts.
    fn create_box(&self, consent: BoxConsent, cancel: &AtomicBool) -> Result<BoxInfo>;
    /// Obtém os dados mínimos para verificar compatibilidade local.
    fn detect(&self) -> Result<Host>;
    /// Compõe a solicitação exata, sem transmitir dados ou incluir pré-prompt desativado.
    fn compose(&self, request: &Request) -> Result<Prompt>;
    /// Testa disponibilidade do agente integrado sem enviar o catálogo.
    fn probe(&self, agent: &Agent) -> Result<()>;
    /// Envia o texto confirmado ao agente integrado e devolve uma proposta revisável.
    fn generate(&self, prompt: &Prompt, cancel: &AtomicBool) -> Result<Proposal>;
    /// Converte resposta colada em proposta sem avaliar Bash ou Markdown ativo.
    fn parse(&self, response: &str) -> Result<Proposal>;
    /// Verifica sintaxe e requisitos do rascunho sem instalar ou executar seu conteúdo.
    fn inspect(
        &self,
        profile: Id,
        script: Id,
        draft: &Draft,
        selection: &BoxSelection,
    ) -> Result<Check>;
    /// Resolve IDs de scripts ativos em ordem, elimina repetições e registra um plano efêmero.
    /// Legacy e FlagsV1 preservam seus argumentos. ConvergentV1 retorna Incompatible.
    fn plan(&self, profile: Id, scripts: &[Id]) -> Result<Plan>;
    /// Consulta as capacidades de uma revisão pertencente ao script do perfil.
    fn capabilities(&self, profile: Id, script: Id, revision: Id) -> Result<RevisionCapabilities>;
    /// Declara as capacidades da revisão ativa e revoga a confirmação anterior.
    fn declare_capabilities(
        &self,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
    ) -> Result<Snapshot>;
    /// Confirma a declaração exata da revisão ativa após conferência humana local.
    /// Flatpak gerenciado exige confirm_flatpak_capabilities.
    fn confirm_capabilities(
        &self,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
    ) -> Result<Snapshot>;
    /// Confirma a declaração gerenciada e seleciona um remoto de usuário local após revisão.
    /// Confere perfil, geração, revisão ativa, SHA-256, destino direto, ref e fingerprint.
    /// Consulta local sem instalação nem execução Bash. Cancelamento deixa a gravação intacta.
    fn confirm_flatpak_capabilities(
        &self,
        profile: Id,
        generation: u64,
        script: Id,
        declaration: CapabilityDeclaration,
        selected: &FlatpakRef,
        cancel: &AtomicBool,
    ) -> Result<Snapshot>;
    /// Planeja uma operação individual. Executar qualquer operação exige consentimento.
    /// ConvergentV1 retorna Incompatible e exige review_operation.
    fn plan_operation(&self, profile: Id, request: OperationRequest) -> Result<Plan>;
    /// Consome aprovação válida, revalida o plano e registra o resultado mesmo em falha parcial.
    fn execute(
        &self,
        consent: Consent,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(Event),
    ) -> Result<Run>;
    /// Revisa sem executar Bash nem modificar instalações. Observação gerenciada
    /// pode consultar metadados autenticados com prazo e cancelamento. Check gerenciado
    /// só observa. Check de Bash produz prévia executável com consentimento próprio.
    /// Legacy e FlagsV1 conservam seleção de argumentos e capacidades de plan_operation.
    /// Flatpak gerenciado nunca executa o Bash da revisão.
    fn review_operation(
        &self,
        profile: Id,
        request: OperationRequest,
        cancel: &AtomicBool,
    ) -> Result<InstallationReview>;
    /// Revisa fila Install. Cada par é (script, revisão ativa esperada). Preserva a
    /// primeira posição de duplicatas exatas. Conflitos de identidade ou origem para
    /// o mesmo destino bloqueiam a aprovação da fila. Omissões elegíveis são explícitas.
    fn review_queue(
        &self,
        profile: Id,
        scripts: &[(Id, Id)],
        cancel: &AtomicBool,
    ) -> Result<InstallationReview>;
    /// Consome o consentimento da revisão uma vez, inclusive se a revalidação falhar.
    /// Missing indica plano inexistente ou de outro perfil, Invalid indica digest
    /// inválido ou revisão não executável, Timeout indica prévia vencida.
    /// Após admissão durável, retorna Run mesmo com falha de operação ou cancelamento.
    /// Interrompe na primeira falha/deriva, registra o restante e nunca retoma.
    /// Falha de persistência para a sequência e retorna Storage; o diário permite
    /// exibir execução interrompida, com efeitos parciais possíveis.
    fn execute_review(
        &self,
        profile: Id,
        consent: Consent,
        cancel: &AtomicBool,
        emit: &mut dyn FnMut(Event),
    ) -> Result<Run>;
    /// Lê detalhe privado por ordem de revisão. Execução legada existente tem vetor vazio;
    /// perfil ou execução fora do escopo retorna Missing.
    fn reviewed_results(&self, profile: Id, run: Id) -> Result<Vec<ReviewedResult>>;
    /// Lista execuções do perfil em ordem cronológica inversa com resultados por versão.
    fn history(&self, profile: Id) -> Result<Vec<Run>>;
    /// Exporta dados portáteis validados em arquivo novo, sem incluir credenciais.
    fn export(&self, profile: Id, destination: &Path) -> Result<()>;
    /// Lê, valida e resume o arquivo sem alterar perfis.
    fn preview(&self, source: &Path) -> Result<Preview>;
    /// Reconfere bytes e cria uma cópia independente com novo nome e identidades locais.
    fn import(&self, source: &Path, expected_sha256: &str, name: &str) -> Result<Snapshot>;
}

/// Conteúdo portátil interno. O adaptador converte para um esquema versionado próprio.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Portable {
    pub data: Library,
    pub versions: Vec<Revision>,
    /// Declarações das revisões incluídas, sem a confirmação local.
    #[serde(default)]
    pub capabilities: Vec<CapabilityDeclaration>,
}
/// Unidade de escrita validada. A revisão é incluída somente quando existe nova versão.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Write {
    pub expected_generation: u64,
    pub data: Library,
    pub revision: Option<Revision>,
    /// Some substitui o contexto na mesma transação. None conserva o existente.
    pub context_update: Option<LocalContext>,
}
/// Persistência transacional. SQLite é a fonte de verdade.
pub trait Store: Send + Sync {
    /// Lê somente os identificadores e nomes dos perfis.
    fn profiles(&self) -> Result<Vec<Profile>>;
    /// Insere o perfil inteiro ou nada, incluindo versões importadas.
    fn insert(&self, bundle: &Portable) -> Result<Snapshot>;
    /// Obtém a geração e os dados ativos do perfil.
    fn load(&self, profile: Id) -> Result<Snapshot>;
    /// Grava se a geração continuar atual e incrementa a geração uma vez.
    fn save(&self, write: Write) -> Result<Snapshot>;
    /// Recupera o histórico imutável de um script do perfil.
    fn versions(&self, profile: Id, script: Id) -> Result<Vec<Revision>>;
    /// Lê a declaração e a confirmação local de uma revisão do perfil, se existirem.
    fn revision_capabilities(
        &self,
        profile: Id,
        revision: Id,
    ) -> Result<Option<RevisionCapabilities>>;
    /// Grava declaração, confirmação e eventual vínculo Flatpak e incrementa a geração
    /// em uma única transação. Nova declaração revoga confirmação e vínculo anteriores.
    fn set_revision_capabilities(
        &self,
        profile: Id,
        generation: u64,
        capabilities: &RevisionCapabilities,
    ) -> Result<Snapshot>;
    /// Carrega o contexto privado local, se existir.
    fn local_context(&self, profile: Id) -> Result<Option<LocalContext>>;
    /// Substitui ou remove o contexto local e incrementa a geração na mesma transação.
    fn set_context(
        &self,
        profile: Id,
        generation: u64,
        value: Option<&LocalContext>,
    ) -> Result<Snapshot>;
    /// Cria ou atualiza atomicamente a execução e seus passos, sem mudar a geração.
    fn record(&self, run: &Run) -> Result<()>;
    /// Grava atomicamente cabeçalho, resultados revisados e evidência de propriedade.
    /// Preserva coordenadas e resultados terminais. Só instalação inicialmente ausente,
    /// concluída e verificada nesta execução, pode criar propriedade. Atualização verificada
    /// transfere a prova à nova implantação; remoção verificada encerra a prova. Falha,
    /// cancelamento ou interrupção nunca concedem propriedade. Não muda a geração.
    fn record_review(&self, run: &Run, results: &[ReviewedResult]) -> Result<()>;
    /// Lê linhas revisadas do run pertencente ao perfil, com a regra da fachada.
    fn reviewed_results(&self, profile: Id, run: Id) -> Result<Vec<ReviewedResult>>;
    /// Propriedade comprovada para perfil e script nesta exata implantação, sem considerar
    /// instalações preexistentes, propriedade de outro perfil ou implantações substituídas.
    fn owns_flatpak(
        &self,
        profile: Id,
        script: Id,
        reference: &FlatpakRef,
        installation: &str,
        deployment: &FlatpakDeployment,
    ) -> Result<bool>;
    /// Retorna as execuções do perfil, incluindo as interrompidas.
    fn runs(&self, profile: Id) -> Result<Vec<Run>>;
}
/// Histórico Git local privado dos scripts. Não confundir com Git do projeto.
pub trait VersionControl: Send + Sync {
    /// Cria commit local para o conteúdo exato sobre o pai indicado e retorna seu OID.
    fn commit(
        &self,
        profile: Id,
        script: Id,
        parent: Option<&str>,
        draft: &Draft,
    ) -> Result<String>;
}
/// Detecção e verificações sem efeitos de instalação.
pub trait Environment: Send + Sync {
    /// Inventário e cache de metadados sem instalação nem inclusão de remotos.
    fn apps(&self, mode: CatalogMode, cancel: &AtomicBool) -> Result<AppCatalog>;
    /// Confere novamente a referência na instalação de usuário, sem rede.
    fn check_flatpak(&self, selected: &FlatpakRef, cancel: &AtomicBool) -> Result<()>;
    /// Observa o Flatpak de usuário direto, resolve a candidata autenticada e as
    /// pré-condições do efeito solicitado, inclusive dependências já satisfeitas.
    /// Consulta limitada, sem executar aplicativo,
    /// alterar remotos, instalações ou dependências, ou pedir autenticação interativa.
    /// Retorna Cancelled ao cancelar, Timeout ao expirar e falha específica em erro
    /// de consulta. O Core nunca converte erro em estado Absent.
    fn observe_flatpak(
        &self,
        site: &ExecutionSite,
        selected: &FlatpakRef,
        operation: Operation,
        timeout_secs: u32,
        cancel: &AtomicBool,
    ) -> Result<FlatpakObservation>;
    /// Lê dados locais sem interpretar os arquivos como comandos.
    fn detect(&self) -> Result<Host>;
    /// Lê somente as categorias técnicas pedidas, sem rede ou elevação.
    fn collect(&self, fields: &[Field]) -> Result<Vec<Fact>>;
    /// Enumera Distroboxes locais do usuário sem modificar seu estado.
    fn boxes(&self) -> Result<Vec<BoxInfo>>;
    /// Resolve ambiente direto ou caixa selecionada já ativa, sem criar ou iniciar caixas.
    fn resolve(
        &self,
        destination: Destination,
        selected: Option<&BoxInfo>,
    ) -> Result<ExecutionSite>;
    /// Verifica o Bash e os requisitos no ambiente efetivo sem rodar o script.
    fn check(&self, site: &ExecutionSite, draft: &Draft) -> Result<Check>;
    /// Consulta a disponibilidade dos comandos SITE_TOOLS sem executá-los.
    fn tools(&self, site: &ExecutionSite) -> Result<Vec<ToolStatus>>;
}
/// Efeito local explícito de criação de caixa, separado da execução de Bash.
pub trait BoxCreator: Send + Sync {
    /// Consulta registro e metadados da plataforma Linux solicitada, sem camadas.
    fn verify_image(
        &self,
        reference: &str,
        arch: &str,
        cancel: &AtomicBool,
    ) -> Result<VerifiedImage>;
    /// Valida a especificação e condições locais, sem rede ou efeitos no runtime.
    fn validate(&self, spec: &BoxSpec) -> Result<BoxCheck>;
    /// Cria caixa sem iniciá-la, com prazo, saída e cancelamento limitados.
    fn create(&self, spec: &BoxSpec, cancel: &AtomicBool) -> Result<BoxInfo>;
}
/// Comunicação com o provedor integrado. O modo manual permanece local.
pub trait AgentClient: Send + Sync {
    /// Confere o serviço e a disponibilidade do modelo escolhido.
    fn probe(&self, agent: &Agent) -> Result<()>;
    /// Devolve texto bruto com limite de tamanho, prazo e cancelamento.
    fn complete(&self, prompt: &Prompt, cancel: &AtomicBool) -> Result<String>;
}
/// Executor de uma única revisão autorizada. O serviço decide a sequência.
pub trait Runner: Send + Sync {
    /// Executa os bytes revisados, entrega saída limitada e encerra ao cancelar ou expirar.
    fn run(
        &self,
        step: &Step,
        timeout_secs: u32,
        cancel: &AtomicBool,
        output: &mut dyn FnMut(String),
    ) -> Result<Outcome>;
    /// Aplica só o efeito e a identidade fixados. Confere condições no limite da
    /// mutação, inclusive frente a alterações externas; sem essa garantia, Unavailable
    /// antes de efeitos. Deriva detectada retorna Conflict. Recusa alterações implícitas
    /// de dependências, origem, escopo, dados e refs alheias. Nunca faz fallback para Bash.
    /// Cancelled/Timeout/Process após início podem deixar efeitos parciais, sem rollback.
    /// Ok informa conclusão do adaptador; o Core exige reobservação independente.
    fn apply_flatpak(
        &self,
        plan: &FlatpakPlan,
        timeout_secs: u32,
        cancel: &AtomicBool,
    ) -> Result<()>;
}
/// Fronteira de arquivo local. Nenhum caminho dentro do conteúdo é utilizado.
pub trait Archive: Send + Sync {
    /// Valida estrutura e limites e devolve dados e SHA-256 dos mesmos bytes lidos.
    /// Aceita v1/v2 com a semântica original e v3 para declarações ConvergentV1.
    fn read(&self, path: &Path) -> Result<(Portable, String)>;
    /// Publica arquivo novo de forma atômica, preservando existentes. Emite v2
    /// se nenhuma revisão exportada é ConvergentV1; senão emite v3, sem dados locais.
    fn write(&self, path: &Path, bundle: &Portable) -> Result<PathBuf>;
}
