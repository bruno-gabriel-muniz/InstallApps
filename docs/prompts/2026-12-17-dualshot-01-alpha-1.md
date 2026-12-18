# InstallApps · DualShot 01 · Prompt integral para Codex

Implemente agora o InstallApps 0.1.0-alpha.1, aplicativo desktop Linux funcional e testável. Este documento inteiro é uma única instrução de execução. Entregue o repositório implementado, testado, documentado e com commits locais. Um plano, telas estáticas, respostas simuladas em produção ou apenas o esqueleto não encerram a tarefa. Trabalhe até concluir os fluxos abaixo. O segundo momento do DualShot será o teste manual do Bruno e a correção de defeitos com regressões.

## 1. Limites e resultado esperado

O InstallApps permite que uma pessoa peça a um agente um script de instalação, entenda e revise a resposta, guarde versões, reúna scripts em grupos ordenados e execute uma instalação local. Uma pessoa experiente também pode escrever o Bash diretamente e inspecionar diferenças. Interface e ajuda em português brasileiro. Identificadores e commits em inglês. Sem login remoto, telemetria, assinatura, loja ou servidor próprio. Rices, provisionamento de ferramentas de desenvolvimento e DistroShell ficam fora deste projeto. Não edite esses projetos.

Exemplo de aceite que deve funcionar sem conta de IA, sem rede e sem instalar aplicativos de verdade durante o teste: criar perfil “Bruno”, cadastrar agente manual “Meu chat”, pedir “Prepare o app de exemplo”, copiar a solicitação, colar a resposta de teste, revisar, salvar a versão 1, adicionar ao grupo “Essenciais”, revisar o plano, executar, ver a mensagem do exemplo, exportar, importar como outro perfil, conferir o conteúdo e exigir nova revisão. A resposta de teste pode ser apenas `printf '%s\n' 'Exemplo concluído'`. Nunca pré-carregue dados de teste no perfil real. Inclua esse roteiro no README.

A meta é atender diversas distribuições por meio de scripts adequados a cada ambiente. Não prometa que qualquer Bash funciona em todo Linux. Prefira um Distrobox viável para instalar aplicativos. Suporte também execução direta no ambiente em que o InstallApps foi iniciado, por escolha explícita. Mostre o alvo detectado, inclusive se houver indícios de contêiner. Não atravesse automaticamente para o host. Priorize uma experiência útil em Bazzite, inclusive com Flatpak de usuário quando disponível. Não trate Bazzite como Fedora mutável. Ofereça instruções para investigar incompatibilidades.

## 2. Instruções permanentes

Inspecione a raiz, instruções vigentes, status e histórico. Use Git existente ou inicialize localmente na raiz do projeto novo. Preserve trabalho alheio e selecione explicitamente os arquivos de cada commit. Se já houver instruções, preserve as compatíveis e integre o bloco abaixo ao AGENTS.md da raiz. Em projeto novo use literalmente este bloco, sem o delimitador. Mantenha um único AGENTS.md com essa capitalização.

```markdown
# InstallApps — Agent Instructions

## Project Overview

InstallApps is a Linux desktop application for creating, reviewing,
grouping and running versioned installation scripts with optional AI help.
Prioritize maintainability, testability and usability. Keep changes small.

## Development Environment

- Read README.md for setup and DOCS-AGENTS.md for navigation.
- Read the relevant sections of DOCS.md, contracts and tests before editing.
- Use stable Rust and the committed Cargo.lock.
- Run cargo run --locked -p installapps to launch the app.
- Use cargo fmt --all and cargo clippy --workspace --all-targets --locked -- -D warnings.
- Run cargo test --workspace --locked and ./scripts/test-e2e.sh.
- Use ./scripts/coverage.sh for the coverage report.

## Testing and Code Quality

- Test observable behavior at the lowest useful level. Cover integration
  boundaries and complete user journeys, including keyboard-only use.
- Reproduce each bug with a failing regression test before fixing it.
- Never weaken assertions, hide failures or exclude code to improve metrics.
- Keep tests isolated from personal data, live agents and real installations.
- Report checks that failed or could not run and explain why.

## Architectural Contracts

- Preserve approved public interfaces, types, signatures and Rustdoc.
- Implement the first working release against the supplied contracts.
- If blocked, report the exact contract, a minimal example, impact and a
  proposed diff to Bruno. He will take it to the original design chat.
  Wait for an explicitly approved replacement before applying any change
  to that contract. Continue independent work in the meantime.
- Do not bypass the contract through alternate public APIs or UI logic.
- Prefer simple private helpers and existing abstractions.
- Never execute model output or imported content automatically.

## Documentation and Git

- Keep code maps and implementation notes out of this file.
- Before every commit, review README.md, DOCS.md, DOCS-AGENTS.md,
  Rustdoc and these instructions. Update affected documentation in
  the same commit. Preserve approved contracts.
- Commit each feature, bug fix or refactor separately with its tests
  and documentation. Use English Conventional Commits.
- Check staged changes and run relevant checks before committing.
- Never publish, rewrite history or discard unrelated work by default.
```

## 3. Implementação e fronteiras

Use Cargo workspace, Rust estável, edition 2024, dependências estáveis compatíveis verificadas no ambiente e Cargo.lock versionado. Crates core (pacote installapps-core, biblioteca installapps_core), infra (installapps-infra) e desktop (binário installapps). Core contém contratos, modelos, validação, planejamento, casos de uso e implementações puras. Infra implementa portas para sistema, persistência, Git, HTTP e processos. Desktop compõe dependências, apresenta estado, traduz falhas e despacha intenções. Nenhuma dependência de GTK ou plataforma no core. Evite ciclo de dependências. Use módulos privados e injeção por construtores. Funções de composição e construtores que conectam crates são permitidos sem duplicar operações de negócio.

- GTK 4 com gtk4-rs, GLib/GIO, GtkBuilder para layouts reutilizáveis, CSS com classes próprias e GActions para comandos. Prefira widgets nativos. Não exija GNOME. Escolha o menor requisito GTK compatível com os widgets usados e registre as versões testadas. Use arquivo .desktop e ícone SVG original simples de três camadas. Entregue build local, instalação opcional em prefixo de usuário e instruções de remoção sem apagar perfis.
- GTK somente na thread principal. Envie trabalho bloqueante para workers e devolva eventos por async-channel consumido pelo contexto GLib. Rust padrão para processos, nix para grupos de processos, reqwest blocking com rustls para Ollama em worker com prazo finito. Nenhuma espera de processo, Git, banco ou HTTP na thread de renderização. Cancelamento responsivo, descarte de respostas atrasadas por ID e perfil.
- rusqlite com SQLite bundled e migrações numeradas, serde/serde_json, uuid v4, time, sha2, thiserror, tracing com dados sensíveis omitidos, directories para XDG, tempfile e Git CLI local. Testes com cargo test, proptest, servidor HTTP local descartável, cargo-llvm-cov e automação da aplicação real via AT-SPI em sessão D-Bus com Xvfb. É permitido usar Python apenas no driver externo de testes de acessibilidade. GitHub Actions com dependências nativas e ferramentas fixadas em versões compatíveis.
- Todos os métodos abaixo são síncronos no núcleo, chamados fora da thread GTK. Implemente literalmente o módulo público contracts em core e reexporte apenas quando necessário. Os blocos Rust deste documento formam um único arquivo em ordem. São permitidos rustfmt, imports equivalentes e derives mecânicos de serialização, comparação e diagnóstico sem alteração de comportamento. Não serializar automaticamente um objeto de domínio como backup. O DTO de transporte é privado e explícito. Documente implementações e auxiliares relevantes sem alterar os contratos.

## 4. Contratos aprovados v1.1 · primeira implementação

```rust
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use uuid::Uuid;

/// Identidade estável. Nunca use nome visível como caminho ou chave.
pub type Id = Uuid;
/// Falhas tratáveis pela interface. A mensagem é segura para o usuário.
pub type Result<T> = std::result::Result<T, Failure>;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind { Invalid, Missing, Conflict, Incompatible, Unavailable, Cancelled, Timeout, Storage, Process }
#[derive(Debug, Clone)]
pub struct Failure { pub kind: Kind, pub message: String }
/// Preferências pertencem ao perfil local ativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme { Graphite, Paper, Ocean }
#[derive(Debug, Clone)]
pub struct Settings {
    pub theme: Theme, pub preamble: String, pub use_preamble: bool,
    pub default_agent: Option<Id>, pub timeout_secs: u32,
}
#[derive(Debug, Clone)]
pub struct Profile { pub id: Id, pub name: String }
/// Manual usa a área de transferência por ação humana. Ollama recebe somente o texto aprovado.
#[derive(Debug, Clone)]
pub enum Provider { Manual, Ollama { model: String } }
#[derive(Debug, Clone)]
pub struct Agent { pub id: Id, pub name: String, pub provider: Provider }
/// Dados detectados localmente, sem nome do usuário, hostname ou variáveis secretas.
#[derive(Debug, Clone)]
pub struct Host {
    pub distro: String, pub version: String, pub arch: String,
    pub managers: Vec<String>, pub immutable: bool, pub container: bool,
}
/// Preferência usada ao sugerir o destino de novos scripts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy { PreferDistrobox, Direct, Ask }
/// Nível declarado pelo usuário, utilizado somente para adaptar explicações.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Experience { Beginner, Intermediate, Advanced, Unspecified }
/// Campos fechados que podem ser solicitados individualmente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field { Os, Version, Arch, Cpu, Ram, Gpu, FreeSpace, Desktop, Managers,
    Immutable, Container, Distrobox, Experience, Preferences, Destination }
/// Observação editável. Timestamp opcional em segundos UTC para indicar desatualização.
#[derive(Debug, Clone)]
pub struct Fact { pub field: Field, pub value: String, pub detected_utc: Option<i64> }
/// Contexto local por perfil e máquina. Nunca compõe o backup ou histórico Git.
#[derive(Debug, Clone)]
pub struct LocalContext {
    pub facts: Vec<Fact>, pub experience: Experience, pub preferences: String,
    pub strategy: Strategy, pub preferred_box: Option<String>,
}
/// Classe portátil do destino para o qual o Bash foi escrito. Nunca carrega o nome da caixa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination { Direct, Distrobox }
/// Caixa existente do usuário. Identidade verificada no runtime local.
#[derive(Debug, Clone)]
pub struct BoxInfo { pub name: String, pub runtime: String, pub container_id: String, pub running: bool }
/// Ambiente efetivo de um passo. None identifica execução direta.
#[derive(Debug, Clone)]
pub struct ExecutionSite { pub system: Host, pub selected_box: Option<BoxInfo> }
/// Listas vazias significam qualquer valor. Todos os comandos indicados são necessários.
#[derive(Debug, Clone)]
pub struct Target {
    pub destination: Destination, pub distros: Vec<String>, pub arches: Vec<String>, pub requires: Vec<String>,
}
/// Conteúdo integral de uma versão. Agente preferido pode mudar sem alterar a autoria histórica.
#[derive(Debug, Clone)]
pub struct Draft {
    pub name: String, pub description: String, pub bash: String,
    pub target: Target, pub author: String,
}
#[derive(Debug, Clone)]
pub struct Revision {
    pub id: Id, pub script: Id, pub content: Draft, pub sha256: String,
    pub commit: String, pub created_utc: i64,
}
#[derive(Debug, Clone)]
pub struct Script { pub id: Id, pub agent: Option<Id>, pub head: Revision }
/// A ordem define a sequência de execução. Um script aparece no máximo uma vez por grupo.
#[derive(Debug, Clone)]
pub struct Group { pub id: Id, pub name: String, pub scripts: Vec<Id> }
/// Visão consistente de um perfil. Não inclua segredos nem repositórios.
#[derive(Debug, Clone)]
pub struct Library {
    pub profile: Profile, pub settings: Settings, pub agents: Vec<Agent>,
    pub scripts: Vec<Script>, pub groups: Vec<Group>,
}
/// Versão de catálogo para impedir gravação sobre uma edição concorrente.
#[derive(Debug, Clone)]
pub struct Snapshot { pub generation: u64, pub data: Library }
/// Operações atômicas validadas no núcleo. expected_head ausente cria um script novo.
#[derive(Debug, Clone)]
pub enum Change {
    Rename(String), Preferences(Settings), PutAgent(Agent), RemoveAgent(Id),
    Assign { script: Id, agent: Option<Id> },
    Save { script: Id, expected_head: Option<Id>, draft: Draft, agent: Option<Id> },
    RemoveScript(Id), PutGroup(Group), RemoveGroup(Id),
}
/// Pedido em linguagem natural. A versão base é opcional em criações.
#[derive(Debug, Clone)]
pub struct Request {
    pub agent: Agent, pub goal: String, pub base: Option<Revision>,
    pub context: Vec<Fact>, pub preamble: Option<String>,
}
/// Texto exato a exibir antes do envio. O destino também faz parte da revisão.
#[derive(Debug, Clone)]
pub struct Prompt { pub agent: Agent, pub text: String }
/// Sugestão editável sem permissão de execução ou gravação automática.
#[derive(Debug, Clone)]
pub struct Proposal { pub bash: String, pub explanation: String }
/// Verificações locais e avisos por versão. Avisos não certificam segurança.
#[derive(Debug, Clone)]
pub struct Check { pub blockers: Vec<String>, pub warnings: Vec<String> }
#[derive(Debug, Clone)]
pub struct Step { pub revision: Revision, pub site: ExecutionSite, pub check: Check }
/// Plano transitório produzido localmente. digest vincula perfil, geração, ambiente e passos.
#[derive(Debug, Clone)]
pub struct Plan {
    pub id: Id, pub profile: Id, pub generation: u64, pub host: Host,
    pub steps: Vec<Step>, pub digest: String, pub timeout_secs: u32,
}
/// Confirmação explícita, de uso único, vinculada ao plano exibido.
#[derive(Debug, Clone)]
pub struct Consent { pub plan: Id, pub digest: String }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Pending, Running, Succeeded, Failed, Cancelled, TimedOut, Skipped, Interrupted }
#[derive(Debug, Clone)]
pub struct Outcome {
    pub revision: Id, pub destination: Destination, pub status: Status, pub code: Option<i32>, pub log: String,
}
#[derive(Debug, Clone)]
pub struct Run {
    pub id: Id, pub profile: Id, pub started_utc: i64, pub ended_utc: Option<i64>,
    pub status: Status, pub results: Vec<Outcome>,
}
/// Eventos ordenados para atualizar o progresso sem bloquear o executor.
#[derive(Debug, Clone)]
pub enum Event { Started(Id), Output { revision: Id, text: String }, Finished(Outcome) }
/// Prévia não confiável até revalidação do mesmo arquivo na importação.
#[derive(Debug, Clone)]
pub struct Preview {
    pub name: String, pub scripts: usize, pub groups: usize, pub agents: usize,
    pub sha256: String, pub warnings: Vec<String>,
}
```

```rust
/// Fachada de casos de uso do desktop. Toda operação verifica o escopo do perfil.
pub trait InstallApps: Send + Sync {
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
    fn save_context(&self, profile: Id, generation: u64, context: Option<LocalContext>) -> Result<Snapshot>;
    /// Lista caixas existentes após ação do usuário, sem criar ou iniciar nenhuma.
    fn boxes(&self) -> Result<Vec<BoxInfo>>;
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
    fn inspect(&self, profile: Id, draft: &Draft) -> Result<Check>;
    /// Resolve IDs de scripts ativos em ordem, elimina repetições e registra um plano efêmero.
    fn plan(&self, profile: Id, scripts: &[Id]) -> Result<Plan>;
    /// Consome aprovação válida, revalida o plano e registra o resultado mesmo em falha parcial.
    fn execute(&self, consent: Consent, cancel: &AtomicBool, emit: &mut dyn FnMut(Event)) -> Result<Run>;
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
#[derive(Debug, Clone)]
pub struct Portable { pub data: Library, pub versions: Vec<Revision> }
/// Unidade de escrita validada. A revisão é incluída somente quando existe nova versão.
#[derive(Debug, Clone)]
pub struct Write {
    pub expected_generation: u64, pub data: Library, pub revision: Option<Revision>,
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
    /// Carrega o contexto privado local, se existir.
    fn local_context(&self, profile: Id) -> Result<Option<LocalContext>>;
    /// Substitui ou remove o contexto local e incrementa a geração na mesma transação.
    fn set_context(&self, profile: Id, generation: u64, value: Option<&LocalContext>) -> Result<Snapshot>;
    /// Cria ou atualiza atomicamente a execução e seus passos, sem mudar a geração.
    fn record(&self, run: &Run) -> Result<()>;
    /// Retorna as execuções do perfil, incluindo as interrompidas.
    fn runs(&self, profile: Id) -> Result<Vec<Run>>;
}
/// Histórico Git local privado dos scripts. Não confundir com Git do projeto.
pub trait VersionControl: Send + Sync {
    /// Cria commit local para o conteúdo exato sobre o pai indicado e retorna seu OID.
    fn commit(&self, profile: Id, script: Id, parent: Option<&str>, draft: &Draft) -> Result<String>;
}
/// Detecção e verificações sem efeitos de instalação.
pub trait Environment: Send + Sync {
    /// Lê dados locais sem interpretar os arquivos como comandos.
    fn detect(&self) -> Result<Host>;
    /// Lê somente as categorias técnicas pedidas, sem rede ou elevação.
    fn collect(&self, fields: &[Field]) -> Result<Vec<Fact>>;
    /// Enumera Distroboxes locais do usuário sem modificar seu estado.
    fn boxes(&self) -> Result<Vec<BoxInfo>>;
    /// Resolve ambiente direto ou caixa selecionada já ativa, sem criar ou iniciar caixas.
    fn resolve(&self, destination: Destination, selected: Option<&BoxInfo>) -> Result<ExecutionSite>;
    /// Verifica o Bash e os requisitos no ambiente efetivo sem rodar o script.
    fn check(&self, site: &ExecutionSite, draft: &Draft) -> Result<Check>;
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
    fn run(&self, step: &Step, timeout_secs: u32, cancel: &AtomicBool,
           output: &mut dyn FnMut(String)) -> Result<Outcome>;
}
/// Fronteira de arquivo local. Nenhum caminho dentro do conteúdo é utilizado.
pub trait Archive: Send + Sync {
    /// Valida estrutura e limites, retornando dados e SHA-256 dos mesmos bytes lidos.
    fn read(&self, path: &Path) -> Result<(Portable, String)>;
    /// Publica um arquivo novo de forma atômica, preservando arquivos existentes.
    fn write(&self, path: &Path, bundle: &Portable) -> Result<PathBuf>;
}
```

Implemente a fachada uma vez, compondo as seis portas. Use relógio e gerador de IDs injetáveis internamente para determinismo. Debug não autoriza logar dados completos. Proteja os contratos com teste de compilação de um consumidor, mocks das portas e comparação do arquivo formatado com referência aprovada no primeiro commit de contratos. Não regenere a referência para fazer passar CI. Registre no DOCS-AGENTS.md como encaminhar uma proposta de alteração para Bruno.

## 5. Comportamento e invariantes

### Perfis, scripts e grupos

- Perfis locais separam catálogos no mesmo usuário Linux. Não são fronteira de segurança. Na primeira abertura ofereça criar ou importar. Nas seguintes, reabra o último perfil válido salvo em preferência local privada. Permita trocar e renomear. Não implemente exclusão irreversível de perfil nesta versão. Troca não deve vazar seleções, saídas, respostas tardias ou rascunhos. Proteja alterações pendentes com salvar, descartar ou voltar. Durante instalação impeça troca até concluir ou cancelar.
- Nomes sem espaços externos, 1–80 caracteres, sem controles, únicos por categoria ativa no perfil, comparados em minúsculas. Mesma regra para nomes de perfil na máquina. Descrição até 2.000 caracteres, pedido e pré-prompt até 8.000 cada. Script UTF-8 não vazio, sem NUL, até 256 KiB. Preserve bytes, inclusive quebra final, entre revisão e execução. Texto sem marcação ativa. Exiba erros junto ao campo. Nenhum salvamento silencioso de conteúdo gerado.
- Salvar exige sintaxe Bash válida. Permita guardar scripts destinados a outro sistema, sinalizando incompatibilidade. Não crie revisão vazia para conteúdo idêntico. Restaurar copia conteúdo antigo como nova revisão. Trocar o agente altera só a associação, sem regenerar, executar ou trocar autoria de versões existentes. Exclusão de agente mostra impacto e limpa associações e padrão na mesma transação. Ausência de agente permite edição manual. O padrão vale como sugestão na criação. Remover script arquiva, remove vínculos de grupos e preserva versões para histórico. Remover grupo preserva scripts. Grupos podem estar vazios durante edição. Instalação exige seleção não vazia. Ao combinar grupos siga a ordem escolhida pelo usuário e mantenha a primeira ocorrência de cada ID. Mostre duplicatas eliminadas antes da aprovação.
- Use geração otimista e valide todas as chaves por perfil. Em conflito mantenha a edição local, ofereça recarregar e comparar. Salvar versão precisa conferir também expected_head. SHA-256 de Revision cobre os bytes do Bash. Datas UTC em segundos Unix, exibidas em hora local. Transações com foreign_keys habilitado em toda conexão. Diretórios privados 0700 e arquivos privados 0600 quando suportados. Não armazene dados junto ao binário. Inicialização detecta execuções abandonadas somente depois de garantir instância exclusiva sobre o diretório de dados. Marque-as Interrupted sem retomar automaticamente.

### Minha máquina e privacidade

Separe as verificações operacionais mínimas de compatibilidade (Host, locais, necessárias ao planejar) do levantamento opcional para personalização (S17). Não inicie inventário de hardware, listagem de caixas ou envio ao abrir o app. Só consulte caixas ao acionar a busca ou verificar um destino configurado. Ofereça o cadastro no primeiro acesso e ao pedir ajuda à IA, com opção de pular sem insistência. Funcione sem preencher nada. Se o usuário não souber responder, ofereça “Detectar neste computador” com explicação de cada categoria antes da coleta e alternativa manual para cada campo.

- Guarde LocalContext separadamente de Library em área XDG local privada por perfil nesta instalação. Não use identificador de hardware. Padrão sem fatos, nível não informado, preferências vazias, PreferDistrobox e nenhuma caixa vinculada. Nenhuma permissão de coleta ou de envio persiste. Não exporte, sincronize ou replique o contexto em Git, telemetria, logs, relatórios de erro, execução ou backup. Ao importar reconfigure o destino local. Não injete os dados no Bash, metadados ou comentários. Avise que texto digitado ou respostas de agentes podem reproduzir dados e devem ser revisados antes de salvar.
- Consentimento por categoria e por coleta. Sem pré-seleção de hardware. Leia só fontes locais mínimas e filtradas como os-release, /proc, /sys e estatísticas do volume de instalação. CPU por família e núcleos, RAM e espaço livre aproximados em GiB, GPU por família quando disponível. Não leia inventários completos para filtrar depois. Sem sudo, rede, hostname, conta Linux, IP, MAC, seriais, UUID de dispositivo, chaves, lista de arquivos, variáveis completas ou programas pessoais. Use limites e prazos. Campo ausente significa desconhecido, nunca inferido. Prévia editável identifica origem e data. Cancelar descarta a coleta. Salvar substitui só os campos escolhidos. Permita apagar um campo ou o contexto inteiro e descartar prévias em memória. Não altere dados de uma versão anterior ao editar o contexto.
- Nível técnico sempre autodeclarado. Preferências livres até 2.000 caracteres, cada fato técnico até 200, comandos e nomes de caixas validados separadamente. Nunca interprete dados como comandos ou instruções. LocalContext.facts só contém campos técnicos únicos. Experience, Preferences e Destination são projetados em Fact apenas para a solicitação autorizada. Dados preenchidos à mão servem de orientação ao agente e nunca substituem verificações operacionais.
- Texto visível antes de coletar e no menu: “O InstallApps usa estes dados neste computador e não os envia a serviços de armazenamento externo. Detectar não envia nada à IA. Você escolhe o que salvar e o que incluir em cada pedido. Ao copiar e colar em outro serviço, os dados passam a seguir as regras dele.” Explique riscos de histórico da área de transferência e de scripts com rede. Nenhum upload próprio. Não prometa a privacidade de serviços de terceiros. O endereço local do Ollama sozinho não comprova processamento offline. Para a integração automática, exija serviço local em modo exclusivamente local e modelo local verificados. Se não puder assegurar isso, bloqueie o envio automático de contexto, ofereça recompor sem dados ou cópia manual deliberada. Nunca reenvie campos em segundo plano.

### Destino da instalação

Use uma única caixa preferida por perfil nesta versão. O usuário pode trocá-la em S17. Ofereça Distrobox por padrão quando viável, inclusive em Bazzite. A preferência orienta criação e revisão. O destino de cada versão é explícito e imutável, registrado em Target.destination. A caixa concreta é uma escolha local, separada e confirmada no plano. O mesmo grupo pode conter passos diretos e em caixa. A revisão mostra o destino de cada passo.

1. Verifique se o aplicativo funciona em espaço de usuário na distribuição da caixa, com dependências, arquitetura, integração gráfica e método de manutenção adequados. Considere capacidade disponível se informada. Prefira a caixa para manter dependências separadas. Para drivers, kernel, serviços do sistema, Flatpak do host, acesso especial a hardware ou integração incompatível, explique a limitação. Se houver dúvida, peça escolha. Caso a alternativa direta seja compatível, ofereça-a ao usuário com justificativa. Nenhuma conversão silenciosa, inclusive se faltar Distrobox. A estratégia Ask sempre pede escolha. O exemplo offline da seção 1 usa destino direto selecionado explicitamente.
2. Suporte real na primeira versão para Distrobox já criado, inicializado e em execução, com runtime local rootless verificado. Liste as caixas existentes e indique paradas ou incompatíveis. Não crie, baixe imagens, ligue, remova ou exporte apps automaticamente. Se faltar caixa, oriente a preparação manual e ofereça nova verificação. Mantenha o limite de scripts sem elevação e sem sudo, mesmo dentro da caixa. Informe quando isso inviabilizar a instalação. Não aninhe Distrobox ou tente alcançar o host se o InstallApps já estiver em contêiner. A execução direta nessa situação permanece no ambiente atual.
3. Resolva a caixa pelo nome escolhido e confirme identidade completa, runtime e estado no planejamento e imediatamente antes de rodar. Use comandos locais documentados com argumentos separados, sem interpretar nomes pelo shell. Prefira execução via runtime rootless por ID completo verificado quando necessário para impedir criação ou partida implícita. Valide nessa rota o ambiente de usuário da caixa. Não use caminhos do host como se existissem dentro dela. Transfira somente os bytes aprovados via canal controlado para execução com Bash e entrada não interativa. A IA escreve o corpo para o destino escolhido, sem invólucros distrobox, comandos para o host ou escolha de caixa. Verifique sintaxe, gerenciador, Bash e requisitos no destino real. Se caixa ausente ou incompatível, permita guardar Bash sintaticamente válido verificado localmente e marque destino pendente, bloqueando execução.
4. Vincule ExecutionSite de cada passo ao digest. Mudança de geração, caixa, identidade, versão, disponibilidade ou ambiente relevante exige revisão nova. Recuse reusar consentimento. Não faça fallback durante execução. Garanta cancelamento e timeout também dentro da caixa, por supervisor do grupo de processos do passo no destino. Não mate a caixa inteira. Bloqueie rotas que não forneçam esse controle. Não trate encerrar o cliente do runtime como prova de término interno.
5. Para reduzir trabalho de revisão mostre primeiro diferenças desde a versão anterior, destino, operações previstas, alterações no host, riscos e forma de atualizar ou remover. Agrupe avisos iguais, mantenha código integral acessível e uma confirmação por plano. Explique “O Distrobox ajuda a organizar dependências. Ele pode acessar sua pasta pessoal e outros recursos do sistema. Revise o script antes de executar.” Nunca dispense D04 ou ofereça confiança permanente.

### Agentes e texto enviado

Manual funciona por copiar solicitação e colar resposta, inclusive com chats externos como Codex. Permita vários agentes manuais nomeados. Ollama é integração real, exclusivamente em http://127.0.0.1:11434 na v1, sem proxy, redirecionamento, download de modelos ou credenciais. Consulte GET /api/tags para testar modelo. POST /api/chat com model, messages contendo o texto mostrado como mensagem de usuário e stream=false. Leia message.content. Resposta HTTP limitada a 2 MiB, texto do agente a 512 KiB, conexão 5 s, chamada 120 s. Interrompa espera da GUI no cancelamento, descarte resultado tardio e informe que o serviço pode continuar processando. Não faça retry silencioso. Modo manual não chama HTTP, probe manual verifica apenas a configuração e generate manual devolve Invalid com orientação para colar. Disponibilize alternativa manual se serviço falhar.

Pré-prompt padrão visível, editável, restaurável e ligado inicialmente. Persistir preferência global por perfil e permitir exceção por solicitação. Texto inicial literal:

> Considere a máquina, o sistema operacional, a arquitetura, os recursos disponíveis, as preferências e o nível técnico que o usuário decidiu informar. Diferencie o sistema principal do ambiente de instalação. Adapte a explicação ao nível declarado e mantenha todos os avisos relevantes. Não invente informações ausentes. Se faltar um dado decisivo, explique o que falta e como preenchê-lo ou detectá-lo em “Minha máquina”. Nesse caso, responda apenas com a pergunta, sem código.
>
> Prefira instalar em Distrobox quando viável para simplificar manutenção e reduzir mudanças no sistema principal. Respeite o destino escolhido. Se ele não servir, explique o motivo e peça nova escolha antes de gerar código. Considere integração com a área de trabalho, hardware, requisitos, atualização e remoção. Diga o que pode afetar arquivos compartilhados. Gere apenas o Bash que deve rodar dentro do ambiente escolhido, sem criar caixas, chamar o host, usar sudo ou repetir o perfil da máquina no código. Resuma as mudanças e os pontos que merecem revisão.
>
> Crie ou altere somente o script de instalação solicitado. Priorize manutenção, legibilidade, funções pequenas e execução repetível. Confira os requisitos do sistema e explique o que será alterado, os riscos e como verificar o resultado. Prefira instalação no escopo do usuário. Evite privilégios administrativos, alterações destrutivas e executar conteúdo baixado sem verificação. Se você tem acesso autorizado ao repositório do script, use Git, revise o diff e faça um commit local por mudança independente. Se só puder responder em texto, sugira uma mensagem de commit e deixe o versionamento para o InstallApps. Nunca execute a instalação por conta própria.

Componha nesta ordem: pré-prompt opcional com sub-bloco delimitado de contexto selecionado, objetivo, conteúdo base se edição e instrução de formato “Se faltar informação indispensável ou o destino for inviável, responda somente com a pergunta em português. Caso contrário, explique em português e entregue exatamente um bloco bash com o script completo para o ambiente de execução, sem comandos para mudar de ambiente.” O Request.context contém exclusivamente campos marcados para este pedido, nunca o Host completo. Sem pré-prompt, force contexto vazio até em chamadas diretas à fachada. Não envie campos desmarcados, valores vazios, nome real da caixa ou IDs. Se o agente fizer uma pergunta sem código, exiba como esclarecimento sem preencher o editor. Ofereça S17 e nova conferência antes de reenviar. Em texto ambíguo sem cercas, exija a escolha explícita “Tratar como Bash puro” e validação antes de aceitar como código. Delimite os dados como conteúdo. Quando desligado omita integralmente o bloco opcional. O formato continua visível. Nunca inclua outros scripts, logs ou arquivos ocultos. Mostre o texto integral e o destino antes de enviar ou copiar. Invalide a prévia se mudar qualquer entrada. Não abra URLs da resposta. Aceite um único bloco bash ou sh e explicação externa, ou Bash puro sem cercas. Rejeite cercas ambíguas e respostas vazias com opção de corrigir manualmente. Sempre mostrar código e diferenças. O modelo não tem acesso direto ao executor.

### Git dos scripts e portabilidade

Use um repositório Git local privado por perfil, independente do código do InstallApps. Um histórico linear por script, refs derivadas de UUID. É aceitável usar Git plumbing com blobs, árvores, commit-tree e refs internas por revisão, sem checkout. Grave o Bash e metadados estáveis de cada revisão com identidade técnica local, sem depender da configuração pessoal. Não interprete nomes como argumentos Git. Isole configuração, hooks, assinatura, filtros e variáveis GIT_* externas. Sem remotes ou push. Vincule a versão SQLite somente após o commit local bem-sucedido. Se a transação falhar, um objeto órfão não deve virar versão ativa. Use o OID salvo no banco como pai real, reconcilie referências órfãs de forma recuperável e teste falhas entre etapas. Se Git faltar, explique como resolver, preserve rascunho e permita leitura. Preâmbulo desligado não desliga o histórico interno.

Arquivo único .installapps.json UTF-8, schema_version=1, com nome, preferências, agentes sem segredos, scripts ativos com versões em ordem, autoria, datas, alvos incluindo classe de destino sem vínculo local, hashes e grupos ordenados. Exclua histórico de execuções, logs, caminhos locais, dados do host, credenciais de integração, consentimentos, pasta .git e scripts arquivados. Avise que texto livre e Bash podem conter segredos e o arquivo não é criptografado. Permita salvar pelo seletor nativo em pendrive ou pasta sincronizada. Sem sincronização própria.

Limite 16 MiB inclusive na leitura efetiva, 500 scripts, 2.000 versões totais, 200 grupos e 50 agentes. Aplique os mesmos limites à exportação. Valide esquema, tamanhos, unicidade, referências, tipos, hashes, versão atual e enumerações antes de escrever. Rejeite versões desconhecidas, arquivos especiais e links simbólicos como arquivo final. Não execute scripts ou conecte agentes durante importação. Confirme SHA dos bytes já lidos na segunda leitura, sem reabrir para processar. Recrie IDs, vínculos e commits em ordem no perfil novo. Não confie em OIDs recebidos. Em falha deixe perfis anteriores intactos, sem perfil parcial. Hash detecta alterações, não prova autoria. Toda instalação, inclusive após importação, exige revisão nova.

### Instalação

- Leia os-release como dados e detecte arquitetura, gerenciadores e sinais de sistema imutável ou contêiner com heurísticas documentadas. Target.distros usa IDs exatos em minúsculas e arches usa arquitetura local normalizada. requires aceita somente nomes simples de executáveis, verificados em PATH confiável sem invocá-los. Versão do SO é informativa. Exiba “não verificado” na ausência de restrições. Não deduza compatibilidade pelo sucesso da última execução.
- Verifique sintaxe com Bash limpo em modo -n, sem arquivos de inicialização, BASH_ENV, ENV, funções exportadas ou carregamento de perfis, com prazo e limites de saída. Analise conteúdo como texto para alertar sobre sudo, alterações administrativas, remoções, rede e downloads encadeados. Explique as limitações das heurísticas. Bloqueie sintaxe inválida, requisito ausente, alvo incompatível, versão divergente e execução do app como root. Não ofereça elevação automática nem entrada de senha. Scripts interativos e operações administrativas ficam fora do suporte inicial.
- Crie um plano em memória com UUID novo, versões fixas e digest em representação canônica incluindo IDs, ordem, hashes recalculados, alvos, verificações, host, geração e timeout. Mostre alterações, avisos e código integral de cada passo. Exija confirmação humana para este plano, inclusive se o script já rodou. Registre apenas um plano pendente por perfil, invalide ao substituir, sair ou editar. Consuma atomicamente o consentimento uma única vez, confira digest e ambiente novamente antes de iniciar. Recuse concorrência de instalações e mutações do perfil em execução. Confira cada versão antes de iniciá-la. Se houver divergência, interrompa e exija novo plano.
- Execute os bytes aprovados com Bash sem login e sem configuração herdada, usando arquivo temporário privado imutável durante uso ou descritor seguro. Sem shell intermediário, interpolação de entradas, eval pelo aplicativo ou stdin interativo. Diretório temporário por passo, ambiente mínimo explícito compatível com sessão Linux e Flatpak de usuário. Documente a lista. O script tem os direitos do usuário e pode modificar arquivos e acessar rede. O aplicativo não é uma sandbox. Mostre isso na confirmação.
- Um passo por vez. Salve estado antes de iniciar cada passo e ao terminar. Saída stdout e stderr drenada concorrentemente com identificação, conversão UTF-8 tolerante, remoção de escapes de terminal, limite de 256 KiB por passo com marcador e fila limitada. Continue drenando após o limite. Não grave saída bruta em tracing. Mostre ao usuário que logs locais podem conter dados pessoais. Em código diferente de zero, falha de inicialização, cancelamento ou timeout, pare e marque restantes Skipped. Timeout padrão 900 s por passo, intervalo 10–7200. Cancelar encerra grupo de processos com TERM, aguarda até 3 s, envia KILL se necessário e recolhe o filho. Trate descendentes que mantêm pipes abertos sem travar a interface. Não prometa desfazer mudanças ou encerrar processos que escaparam do grupo. Falha ao registrar resultado impede novos passos. Botão de repetir cria nova prévia com versões atuais e destaca mudanças.

## 6. GUI completa e normativa

Implemente esta especificação declarativa. Cada linha da seção de telas descreve uma região na ordem de leitura. Elementos entre colchetes são controles. “→” indica destino ou resultado. Os IDs são estáveis para testes e documentação. Todas as ações descritas precisam funcionar. Não exiba botões futuros. Rótulos e dados de exemplo não criam registros reais.

### Sistema visual

Janela inicial 1180 × 760, redimensionável até 640 × 480 com rolagem. Layout desktop com barra superior de 56, navegação à esquerda de 208, conteúdo fluido com margens de 24 e painel de detalhes de 320 onde indicado. Abaixo de 1040 mostre detalhes como página com Voltar. Abaixo de 860 recolha a navegação em [Menu] e empilhe campos. Não esconda a ação primária nem mensagens críticas. Suporte ampliação de texto e evite alturas fixas para texto. Grade de 8, espaçamento interno de 12–16, cantos de 10, uma ação primária por contexto. Fonte sans do sistema, corpo 11 pt, título 18 pt semibold, código monoespaçado 11 pt, números de linha opcionais. Ícones simbólicos acompanhados de texto em ações principais. Evite painéis decorativos. Estados com ícone, texto e cor. Foco de 3 px, sem corte. Controles com área de interação de pelo menos 36 × 36 px, objetivo de 44 px nas ações primárias.

| Tema | Fundo | Superfície | Texto | Secundário | Destaque | Texto sobre destaque | Erro |
|---|---|---|---|---|---|---|---|
| Grafite, padrão | #111418 | #1C2128 | #F3F6FA | #B8C2D0 | #81D6BA | #0A211B | #FF9B97 |
| Papel | #F5F6F8 | #FFFFFF | #17212D | #475569 | #174EAB | #FFFFFF | #A71F32 |
| Oceano | #071B2A | #102C40 | #EEF8FF | #B5D1E4 | #80CDFD | #062035 | #FFAAA3 |

Use destaque para foco e seleção com indicador adicional. Erro como primeiro plano sobre superfícies neutras. Verifique contraste WCAG AA de texto normal ≥4,5:1, texto grande e indicadores ≥3:1 em cada tema. Respeite alto contraste e redução de movimento do sistema. Prévia de tema imediata, cancelar restaura tema anterior.

### Estrutura permanente

Barra superior: [Menu quando compacto] InstallApps · [Perfil atual ▾] | estado de execução clicável se ativo | [Ajuda F1].
Lateral: [Início Alt+1] [Scripts Alt+2] [Grupos Alt+3] [Agentes Alt+4] [Histórico Alt+5] [Perfis e arquivos Alt+6] [Preferências Alt+7]. Rodapé lateral com versão e sistema detectado. Realce a seção atual e anuncie-a. A primeira abertura S00 dispensa a lateral. Cabeçalho de página com trilha de retorno nas subpáginas, título, explicação de uma frase e ação principal à direita. Rodapé contextual sempre visível mostra explicação do controle em foco e atalho disponível. Formulários longos com ações fixas e corpo rolável.

### Telas e transições

**S00 · Boas-vindas** — centro até 560 px. Título “Onde você quer começar?” Texto “Seu perfil fica neste computador. Você pode levá-lo em um arquivo.” Campo [Nome do perfil] com foco inicial, [Criar perfil] → S01, separador, [Importar arquivo] → S14. [Como funciona?] → S16. Falha conserva entrada. Se o último perfil sumiu e há outros, ofereça [Abrir perfil existente].

**S01 · Início** — cabeçalho “O que você quer instalar?” [Criar script] → S03. Faixa com sistema, arquitetura, gerenciadores, [Minha máquina] → S17 e [Entender ambiente] → S16 contextual. No primeiro acesso mostre convite dispensável “Quer adaptar as sugestões de instalação a este computador?” com [Configurar] e [Agora não]. Coluna principal com grupos recentes por última execução dos scripts associados, desempate por nome, contagem e [Revisar instalação] → S09. Coluna direita “Última execução” com resultado e [Ver detalhes] → S11. Sem dados, exiba trilha operacional “1. Crie um script · 2. Monte um grupo · 3. Revise e instale” com links e [Experimentar exemplo] abrindo S03 com o printf de demonstração sem salvar ou rodar.

**S02 · Scripts** — [Novo script] → S03. [Buscar por nome ou descrição] [Filtro de compatibilidade] [Filtrar por agente]. Lista com seleção múltipla, nome, agente ou “Sem agente”, versão e resultado da verificação. Painel mostra descrição, requisitos, data e [Editar] → S03, [Versões] → S05, [Trocar agente] → D01, [Arquivar] → D02. Barra de seleção com quantidade, [Adicionar a grupo] → D03, [Revisar instalação] → S09 e [Limpar]. Lista vazia ensina a criar. Filtro sem resultados oferece [Limpar filtros]. Atualize verificação em segundo plano sem reordenar o foco.

**S03 · Criar ou editar script** — [Voltar] [Salvar versão Ctrl+S]. Topo [Nome] [Descrição] [Agente ▾] [Gerenciar agentes] com retorno ao rascunho. Centro [Escrever código] [Pedir à IA] → S04. Editor Bash multilinha com copiar, colar, desfazer, refazer e quebra visual opcional. Lateral “Onde pode rodar” com [Destino de execução] [Escolher caixa em Minha máquina] → S17, justificativa da sugestão, indicação de destino pendente e [Distribuições] [Arquiteturas] [Comandos necessários] em listas editáveis, ajuda com exemplos, [Usar ambiente escolhido] preenchendo distro e arquitetura do destino verificado, [Verificar] e resultado por requisito. Exiba “Qualquer” quando vazio. Rodapé mostra autoria, base e alterações pendentes. Ao salvar volte a S02 com o item selecionado e opção de adicionar a grupo. Rascunho novo pode entrar em S04 sem Bash. Detecte edição manual após proposta para indicar autoria mista.

**S04 · Assistente de criação e alteração** — página com indicador de três etapas, permitindo voltar sem perder texto.
1. Pedido. [Agente] [O que deseja instalar ou mudar?] [Usar pré-prompt] [Minha máquina] → S17 [Escolher dados para este pedido] → D10 [Exibir e editar nesta solicitação] [Restaurar] e resumo do destino. Sem agente, [Cadastrar agente] → S08 com retorno. [Preparar solicitação].
2. Conferência. Mostre separadamente agente destinatário, ambiente de execução, campos incluídos e texto completo somente leitura. [Alterar seleção] → D10. Sem contexto exiba “Nenhum dado automático incluído”. Se a resposta pedir esclarecimento, volte ao pedido preservando texto e pergunta. Manual oferece [Copiar solicitação] e [Colar ou digitar resposta] com área de texto e [Analisar resposta]. Ollama oferece [Enviar ao modelo], progresso, [Cancelar pedido] e alternativa manual. Nenhum envio ao entrar na etapa.
3. Proposta. Explicação, autoria, avisos, [Código completo] [Diferenças] com linhas adicionadas e retiradas identificadas por texto e sinais. Use diff por linhas, por exemplo crate similar. [Usar no editor] → S03 com proposta sem salvar. [Ajustar pedido] retorna a 1. [Descartar proposta] retorna ao original. Resposta inválida conserva texto com erro e ação para revisão manual. Não descarte o rascunho anterior em falha.

**S05 · Versões** — lista cronológica inversa com versão, data, autor e OID abreviado. Detalhe com [Código] [Diferenças para a atual] [Metadados] [Copiar código] [Restaurar como nova versão] → D02 e S03 preenchido para salvar. Versão atual sem restauração. Versões arquivadas acessíveis pelo histórico em leitura.

**S06 · Grupos** — [Novo grupo] → S07, [Pesquisar], lista com caixas de seleção, nome e quantidade. Detalhe exibe ordem dos scripts, avisos e [Editar] [Excluir grupo]. Seleção múltipla mantém fila visível de grupos com [Subir] [Descer] [Remover da seleção] e [Revisar instalação] → S09. Grupo vazio orienta adicionar scripts. Sem grupos, ação de criação.

**S07 · Organizar grupo** — [Nome do grupo], coluna esquerda “Disponíveis” com [Buscar] e [Adicionar], direita “Ordem de instalação” numerada com [Subir Alt+↑] [Descer Alt+↓] [Retirar]. Permita arrastar como complemento. Mantenha foco no item movido e anuncie a nova posição. Desabilite limites com motivo. [Cancelar] [Salvar grupo Ctrl+S] → S06. Abaixo do limite de largura, alterne listas por abas com contagens.

**S08 · Agentes** — [Novo agente], lista com nome, tipo, indicador de padrão e número de scripts vinculados. Detalhe ou formulário com [Nome] [Tipo manual ou Ollama] e, se integrado, endereço local somente leitura, [Modelo] [Testar conexão] e resultado. Manual explica o processo de copiar e colar. [Definir como padrão] [Salvar] [Excluir] → D02 com vínculos afetados. Botão [Configurar pré-prompt] → S15. Nunca exija Ollama para os demais fluxos.

**S09 · Revisar instalação** — resumo do ambiente e total após remover duplicatas. Lista numerada com estado por item. Detalhe mostra nome, versão, origem, destino efetivo (sistema atual ou caixa com nome e distribuição), diferenças, impacto no host, requisitos, código integral, hash copiável e alertas. [Editar script] invalida plano e abre S03. [Remover deste plano] recalcula sem alterar grupos. [Verificar novamente] recompõe o plano. Em bloqueio explique correção e impeça executar. Rodapé com aviso “Estes scripts poderão alterar seus arquivos e acessar a rede. O InstallApps não desfaz essas alterações.” [Voltar] [Confirmar instalação…] → D04. Não há execução por duplo clique ou tecla global.

**S10 · Instalação em andamento** — “Etapa 2 de 4” como modelo de texto dinâmico, título do script, tempo, progresso por passos concluídos, lista com estados, painel expansível [Mostrar saída] [Pausar rolagem] [Copiar saída] e [Cancelar instalação] → D05. Permita consultar outras páginas enquanto o processo roda com retorno pela barra superior. Ao concluir, S11 se a tela ainda estiver em foco, senão anuncie resultado e ofereça link. Nunca simule porcentagem interna de um script.

**S11 · Resultado e detalhes** — estado geral por extenso, data, duração, totais e lista navegável de passos com versão, classe de destino, status, código de saída se disponível e saída truncada identificada. [Ver versão] → S05. [Revisar novamente] monta plano atualizado via S09. Indique scripts arquivados e permita remover ausentes da nova seleção. Falha ensina onde consultar saída e como ajustar. [Voltar ao histórico] → S12.

**S12 · Histórico** — [Filtro de estado] [Buscar script] lista por data com resultado, quantidade de passos e duração. [Abrir execução] → S11 ou S10 se ativa. Mensagem vazia orienta onde iniciar. Não chame uma execução bem-sucedida de prova de instalação atual.

**S13 · Perfis e arquivos** — perfil ativo destacado. Lista com [Abrir] [Renomear] [Criar perfil] → D06. [Importar] → S14. [Exportar perfil ativo] → D07. Explique “A cópia é manual. Alterações futuras não são sincronizadas.” Mostre o que viaja no arquivo e o que permanece na máquina.

**S14 · Importar perfil** — [Escolher arquivo] pelo seletor nativo, resumo com nome, contagens, versão do formato, hash e avisos. Campo [Nome da cópia] com sugestão única. [Cancelar] [Importar como novo perfil] → abrir cópia em S01. Erro de arquivo aponta causa e permite escolher outro. Se bytes mudarem, descarte confirmação e refaça prévia.

**S15 · Preferências** — seções Aparência, Agentes e Execução. Link [Minha máquina e destino padrão] → S17. Três cartões selecionáveis com amostra real de cores e nome. [Agente padrão] [Usar pré-prompt por padrão] [Texto do pré-prompt] [Restaurar texto original] [Tempo máximo por script em segundos]. [Cancelar alterações] [Salvar preferências Ctrl+S]. Mostre prévia do texto mesmo desligado com status “Não será enviado”. Alterações valem para futuras solicitações e planos.

**S16 · Ajuda** — painel pesquisável com contexto atual, atalhos completos, glossário (script, Bash, agente, modelo, pré-prompt, Git, commit, hash, versão, distribuição, arquitetura, requisito, Flatpak, contêiner, Distrobox, host, caixa, dados locais, perfil, grupo, plano, timeout e log), guia inicial, privacidade e solução de falhas. [Voltar] devolve foco ao elemento de origem. Conteúdo disponível offline.

**S17 · Minha máquina** — acessível também pelo menu de perfil. Página com retorno à origem preservando rascunhos. No topo inclua o aviso de privacidade literal da seção 5 e [Detectar neste computador] → D09. Exiba as opções “Preencher manualmente”, “Detectar só o que eu escolher” e “Pular”. Sem obrigatoriedade de preenchimento.

- **Computador e sistema** — campos opcionais editáveis para distribuição, versão, arquitetura, família de CPU, memória, GPU, espaço disponível, ambiente gráfico, gerenciadores, sistema imutável, ambiente em contêiner e disponibilidade de Distrobox. Em cada linha apresente valor, origem, data quando detectado, [Editar] e [Limpar]. Permita “Não sei”.
- **Como prefere instalar?** — [Iniciante / Intermediário / Avançado / Não informar], [Preferências e restrições] com exemplo “Uso Bazzite, prefiro evitar mudanças no sistema e preciso de atalhos no menu”. Dica para evitar segredos. [Preferir Distrobox quando viável / Ambiente atual / Perguntar sempre]. [Buscar caixas locais] [Caixa preferida] [Verificar novamente]. Indique distribuição interna quando verificada, estado, limitações e próximo passo. Não confunda campos manuais com verificação do runtime.
- **Dados locais** — resumo do que ficará salvo, [Apagar contexto local] → D02, [Cancelar] e [Salvar neste computador Ctrl+S]. Ao apagar, volte aos padrões, invalide propostas de envio pendentes e mantenha scripts. Apagar não remove dados que o usuário já compartilhou ou incorporou em texto livre. Ao retornar a S04 ofereça D10, sem marcar ou enviar nada.

### Diálogos e acessibilidade

| ID | Conteúdo e desfecho |
|---|---|
| D01 | Escolher agente ou “Sem agente”, mostrar efeito somente em solicitações futuras, cancelar ou aplicar. |
| D02 | Nomear alvo e consequência de arquivar, excluir ou restaurar. Foco inicial em Cancelar, botão específico com verbo. |
| D03 | Selecionar grupo ou criar um com nome, informar duplicatas, acrescentar ao fim e confirmar quantidade adicionada. |
| D04 | Exibir total e destino. Caixa desmarcada “Revisei os scripts e autorizo esta execução”. Foco inicial em Voltar. [Executar agora] só habilita após marcar e validar plano. |
| D05 | Explicar efeitos já realizados. [Continuar instalação] ou [Interromper]. Fechar janela em execução oferece permanecer ou cancelar e sair após finalização. |
| D06 | Nome obrigatório, validação de colisão, cancelar ou criar/renomear. |
| D07 | Resumo, aviso sobre segredos, [Escolher destino] e [Salvar cópia]. Em colisão pedir novo nome. Confirmar caminho efetivo. |
| D08 | Alterações pendentes ao sair. [Continuar editando] [Descartar] [Salvar] quando válido. Nunca salve proposta sem revisão. |
| D09 | Detectar dados. Liste categorias técnicas desmarcadas, finalidade e fonte, com aviso de privacidade. [Detectar seleção] abre prévia por campo com valor anterior e novo, indisponíveis e [Usar selecionados no formulário]. Só S17 salva. [Cancelar] descarta tudo. |
| D10 | Dados para esta solicitação. Exiba agente, tipo de integração, aviso de compartilhamento e caixas individuais desmarcadas com valores exatos, inclusive nível, preferências e destino genérico. [Continuar sem dados] ou [Incluir na prévia]. Sem envio neste diálogo. Ao desligar pré-prompt, trocar agente, perfil ou destino, limpe seleção e prévia. |

Cada botão, campo, rótulo, estado e termo técnico deve ter explicação em português simples com atalho quando houver. Crie catálogo central de mensagens e ações usado por tooltip, rodapé de foco, descrição acessível e S16. Para rótulos estáticos associe ajuda ao controle correspondente. Termos sem controle recebem botão de ajuda focável. Ações desabilitadas devem ter motivo legível sem hover. Use papéis, nomes, descrições, relações e estados acessíveis reais. Anuncie resultados sem roubar foco. Nunca dependa só de cor, mouse ou memória de atalhos.

Tab e Shift+Tab percorrem regiões e controles em ordem visual. Setas percorrem listas, abas, menus, grupos de opções e grades, respeitando o sentido do componente. Nos campos preserve edição nativa. Tab sai do editor, use espaços para indentação e botão ou atalho documentado para indentar. Enter ativa item ou botão focado, Espaço alterna seleção, Esc fecha o nível atual com proteção de rascunho. Um modal retém o foco e o devolve ao disparador. F6 e Shift+F6 alternam regiões. Ctrl+F busca, Ctrl+N cria conforme seção, Ctrl+S salva no editor ativo, F1 abre ajuda contextual, Ctrl+? abre atalhos, Alt+← volta fora de edição, Alt+1…7 navega. Não intercepte atalhos de texto ou dispare execução via Enter implícito. Teste teclados ABNT2 e US para o atalho de ajuda e ofereça alternativa visível. Em cada tela cubra carregamento, vazio quando aplicável, erro com recuperação, sucesso e indisponibilidade. Restaure seleção e rolagem ao voltar.

## 7. Testes e validação obrigatória

Use cenários Dado/Quando/Então legíveis, fixtures pequenas e asserções de efeitos observáveis. Não imponha BDD por framework. Controle relógio, IDs e diretórios. Nenhum teste toca no perfil real, instala pacotes, eleva privilégios ou precisa de modelo disponível. Testes de Bash usam apenas fixtures inofensivas de saída, espera, código de retorno e arquivos temporários próprios. Testes do Git dos scripts usam repositórios temporários separados do projeto.

| Camada | Casos indispensáveis |
|---|---|
| Unitários | Nomes, limites, alvo, ordem estável, deduplicação, estados, restauração, atribuição independente, conflitos, formato de resposta, prompt ligado/desligado e digest sensível a mudanças. |
| Propriedades | Ordem conserva primeira ocorrência, importação/exportação conserva semântica com IDs novos, entradas malformadas não causam panic ou gravação parcial. |
| Integração | SQLite real em diretório temporário, migração e reabertura, rollback, isolamento de perfis, Git real e falha injetada antes de gravar banco, pai correto após falha, HTTP falso com sucesso/erro/timeout/resposta tardia, cancelamento de processo e limite de saída. |
| Segurança funcional | Nenhum processo instalador antes de D04. Consentimento repetido, alterado, vencido por nova geração ou pertencente a outro plano não inicia Runner. Mudança de ambiente bloqueia. Importação adversa não executa, não sobrescreve e não aceita referências cruzadas, hashes inválidos ou bytes trocados. |
| GUI | Catálogo completo, nomes acessíveis, atalhos sem conflito, ordem de foco, retorno de modal, layout compacto, seleção e movimentação por setas, contraste dos três temas e mensagens de erro acionáveis. |
| Regressão | Antes de cada correção reproduzir o defeito em teste, observar a falha e mantê-lo na suíte após corrigir. Documentar causa e comportamento protegido no mesmo commit. |

E2E automatizado contra binário real sob usuário comum, display isolado e XDG temporário. scripts/test-e2e.sh deve preparar ambiente, aguardar prontidão com prazo, falhar se testes não rodarem e limpar processos ao sair. Use seletores acessíveis e eventos reais de teclado. Separe hooks de teste do binário de produção. Não use sleeps fixos como sincronização.

1. Faça o roteiro da seção 1 só pelo teclado, feche, reabra e comprove persistência. Teste Tab, Shift+Tab, setas, atalhos e foco de retorno.
2. Crie dois agentes, altere o agente de um script, desligue pré-prompt e confirme ausência do bloco na solicitação. Simule modelo local por adaptador de teste ou servidor isolado, compare proposta, descarte e depois aceite outra. Confirme que salvar e executar são ações distintas.
3. Ordene dois grupos sobrepostos, confira deduplicação, execute uma sequência com falha no meio, valide passos ignorados e repetição só após nova confirmação.
4. Inicie script de espera, cancele, confira estado persistido e ausência do processo de teste. Simule reabertura após interrupção.
5. Importe cópia, troque de perfil, altere a cópia, confirme original preservado e nenhuma execução automática. Teste arquivo corrompido e destino existente.
6. Verifique os três temas, janela estreita, zoom, editor multilinha e proteção D08. Documente verificações manuais adicionais com leitor de tela e ambiente real Bazzite quando indisponíveis na CI.

Meta de cobertura de linhas medida por cargo-llvm-cov: pelo menos 95% no core, 90% em infra e 85% no workspace incluindo desktop. Meça separadamente e publique resumo e LCOV. Instrumente também o binário nos testes E2E e incorpore os perfis à medição global. Não exclua GUI, adaptadores ou caminhos de erro para inflar índices. Cobertura não substitui os fluxos de aceite. Faça CI falhar abaixo das metas, testes ausentes ou verificações quebradas. Diferencie resultado não medido de zero. Não declare aprovação sem evidência.

7. Percorra S17, D09 e D10 apenas por teclado. Teste pular, preenchimento manual, coleta parcial, indisponibilidade, cancelar antes de salvar, editar, apagar e reabrir. Com espiões das portas prove que nenhum coletor não selecionado rodou e que coleta ou salvamento não geraram tráfego. Use valores sentinela para verificar ausência no backup, logs, Git e prompt quando desmarcados. Teste pré-prompt desligado, agente trocado, pergunta sem código e bloqueio de envio automático de contexto quando processamento local for incerto.
8. Simule Bazzite com caixa Ubuntu e valide que o gerenciador é conferido na caixa. Cubra preferência inicial, destino explícito direto, caixa inexistente, parada, substituída sob mesmo nome, incompatível, importação sem vínculo, grupo misto, cancelamento interno e ausência de fallback. Teste a construção de argumentos com runtime falso e fixture inofensiva. Forneça também ensaio opcional real em caixa rootless de teste já existente e autorizada, sem instalar nada. Informe separadamente se só a simulação foi executada.

## 8. Documentação e histórico do desenvolvimento

README.md em pt-BR para humanos: proposta, limites, requisitos Linux, dependências de compilação e execução separadas, passos reproduzíveis para compilar, rodar, instalar no usuário e remover, primeiro uso seguro, coleta opcional, privacidade, seleção por pedido, preparação e limites do Distrobox, agentes, atalhos, como levar o perfil a outra máquina, riscos do Bash, privacidade, problemas comuns, testes e links. Mostre capturas reais das telas principais quando conseguir executar a GUI, sem inventar imagens ou resultados.

DOCS.md em pt-BR como referência aprofundada: arquitetura e dependências, responsabilidades, decisões e consequências, sequência de geração/revisão/execução, estados e transições, invariantes, matriz S00–S17 e D01–D10, catálogo de atalhos, formatos com exemplo validado de backup, migrações, caminhos XDG, atomicidade SQLite/Git, privacidade e ciclo de vida dos campos, matriz de decisão de destino, execução e cancelamento dentro da caixa, limites do executor, cancelamento, recuperação de falhas, compatibilidade observada por distribuição, extensão por provedor e estratégia de testes. Inclua como reproduzir falhas e interpretar cobertura.

DOCS-AGENTS.md como cola curta para agentes: mapa real de arquivos e símbolos, onde começar por tipo de mudança, portas e implementações, correspondência tela → ação → caso de uso → testes, comandos exatos e baratos para validar cada área, armadilhas, links para seções detalhadas e procedimento de proposta de contrato. Mantenha o mapa somente aqui e a explicação longa em DOCS.md. AGENTS.md contém regras de trabalho. Antes de cada commit confira todas as documentações e inclua as mudanças pertinentes no próprio commit. Evite alterações artificiais em textos que continuam corretos.

Sequência sugerida, dividindo ainda mais quando houver funcionalidades independentes:

1. Inicialize workspace compilável, instruções, documentação inicial fiel e verificações básicas.
2. Fixe contratos e testes de conformidade. Depois implemente invariantes e casos de uso por comportamento.
3. Construa perfis, armazenamento, versões Git, grupos e arquivo portátil em incrementos testáveis.
4. Implemente contexto local e coleta seletiva, agentes, verificação de ambiente e Distrobox, planejamento, executor e histórico, cada qual com seus testes.
5. Integre a GUI por jornada completa, incluindo acessibilidade, estilos e testes a cada incremento.
6. Complete E2E, cobertura, CI, instalação local e validação da documentação. Corrija deficiências encontradas em commits próprios.

Exemplos: `feat(profiles): import a portable profile as an independent copy`, `fix(runner): stop queued steps after cancellation`, `refactor(core): isolate target validation`. Não agrupe mudanças sem relação nem deixe documentação para um commit geral ao fim. Antes de cada commit revise git diff --cached, execute formatação, lint e testes aplicáveis ao estágio. Se a identidade Git de desenvolvimento não estiver configurada, não se passe por Bruno. Use identidade técnica local explícita apenas para o projeto novo e informe no relatório. Não altere configuração global. Sem push.

## 9. Critério de entrega

Rode os comandos do AGENTS.md, cargo build --workspace --locked, cargo doc --workspace --no-deps --locked e git status --short. Confira inicialização, fluxos reais, instalação em prefixo temporário e links dos documentos. Se faltar uma dependência, identifique-a, tente solução local autorizada e continue todas as etapas independentes. Não reduza o escopo para esconder limitações. Não instale aplicativos pessoais para validar este projeto. Deixe o repositório pronto para o teste do Bruno.

Confira também as referências oficiais https://distrobox.it/ e https://distrobox.it/usage/distrobox-enter/ para validar comportamento da versão instalada e https://docs.ollama.com/faq para conferir processamento local.

Responda em português com versão, resultado real por jornada, comandos para iniciar, resumo dos commits com hashes, cobertura medida por camada, verificações não executadas e riscos residuais. Inclua um roteiro manual de até dez minutos com o exemplo inofensivo e indique o que registrar ao relatar um bug, sem solicitar dados sensíveis. Se houver impedimento contratual, separe a proposta mínima para o chat de desenho. Não aplique a proposta sem o contrato substituto aprovado. Comece a implementação agora.
