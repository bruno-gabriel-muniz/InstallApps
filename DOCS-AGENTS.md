# Guia rápido para agentes
Leia [as regras](AGENTS.md) e [arquitetura](DOCS.md#arquitetura).
Workspace na raiz. core/src/lib.rs contém a biblioteca de domínio, infra/src/lib.rs os adaptadores e desktop/src/main.rs o binário. Use `cargo test --locked -p installapps-core` para o núcleo, `cargo test --locked -p installapps-infra` para integração e `cargo check --locked -p installapps` para GTK.

Em impedimento de contrato, apresente a Bruno a assinatura exata, reprodução mínima, impacto e diff proposto para o chat de desenho. Aguarde substituição aprovada sem editar a interface nem a referência.

Contrato v1.1 com as evoluções de Outcome e InstallApps::resolve em core/src/contracts.rs. Rode `cargo test -p installapps-core --locked --test consumer`. A referência core/tests/approved.txt é congelada.

Em core/src, lib.rs compõe service e Service. validation e catalog cuidam de Change, prompt de Request, portable da cópia e plan da sequência. Testes com seis portas espiãs em tests.rs. Veja [regras](DOCS.md#regras-da-fachada).

Em infra/src, store::Db implementa Store com 001.sql e git::Git implementa VersionControl. Teste com cargo test --locked -p installapps-infra orphan.

Archive → infra/src/archive.rs, Document privado. Teste cargo test --locked -p installapps-infra archive.

AgentClient → infra/src/ollama.rs. Teste de loopback com cargo test --locked -p installapps-infra isolated_http.

Environment → system::Linux. Runner → process::Bash e supervisor.sh/interrupt.sh. connect compõe o serviço. Teste cargo test --locked -p installapps-infra --test journeys.

Desktop em desktop/src. main.rs mantém Ui, quadros e tasks. shell.ui e style.css definem estrutura e temas. groups::draw liga a fila às marcas do grupo ou dos scripts no quadro atual. Ui::context_form conserva a lista de origem inativa até voltar, cancelar ou salvar. Ui::split abre o complemento no desktop e Ui::details aguarda ação explícita. Ui::filterable_card fecha o detalhe se o filtro ocultar o item. workspace.rs controla a célula contextual e conserva painéis por Frame. Ui::layout mantém o campo em foco ao reduzir a largura e distingue a abertura explícita do painel. scripts/accessibility.py mede as duas colunas por AT-SPI. widgets::paired_fields alinha os filtros de S02 e os requisitos de S03. widgets::theme_choices usa os mesmos tokens nas amostras e na janela. widgets.rs define os tokens de Grafite, Papel e Oceano. shortcuts.rs registra GActions e vincula comandos aos botões. widgets::find_text monta a busca na área de texto em foco, sem marcar o rascunho como alterado. widgets.rs e help.rs concentram controles e dicas.

|Telas|Módulo → ação → fachada|Teste|
|---|---|---|
|S00–01, S08, S13–15|profiles → criar, editar e copiar → create/apply/export/preview/import|scripts/accessibility.py, journeys::offline|
|S02–05|editor → pedir, conferir e salvar → compose/parse/resolve/inspect/apply/versions|accessibility, prompt|
|S06–07|groups → ordenar e salvar → apply|accessibility, keeps_first|
|S09–12|review::show, active, result e history → conferir o passo, autorizar e acompanhar → plan/execute/history|accessibility, failure_cancel_and_limit|
|S16–17|help e machine → detectar e selecionar → collect/resolve/save_context|only_authorized_fields_and_no_traffic|

Rode ./scripts/test-e2e.sh no Linux como usuário comum. CAPTURE=1 atualiza capturas. Veja [jornadas](DOCS.md#jornadas-gtk).

Runtime falso em infra/tests/runtime.sh, injetado pelo teste system::tests::verified_runtime_and_internal_cancel. O teste real é optativo. Veja [ensaio](DOCS.md#ensaio-de-caixa).

Empacotamento em data, scripts/build-release.sh e scripts/install.sh. Rode `./scripts/build-release.sh` e `./scripts/test-install.sh`. Para testar o binário instalado veja o [README](README.md#testar).

machine::share monta a etapa de campos autorizados. editor::confer recebe o Prompt composto pelo núcleo, o resumo da seleção e a classe de destino escolhida em S04-A. O teste de contraste fica em widgets::tests. A sequência completa em scripts/accessibility.py cobre modal, cópia, servidor HTTP descartável, temas, privacidade, versões, fila e interrupção. Consulte [validação](DOCS.md#acessibilidade-e-validação).

CI em .github/workflows/linux.yml. Para reproduzir a [cobertura](DOCS.md#cobertura), use ./scripts/coverage.sh. Não confunda a contagem de entradas DA com os totais LF/LH do LLVM.

Veja [histórico e destino](DOCS.md#histórico-e-destino). A migração 002 está em store::migrate_history. Testes legacy_history e resolve_before_save. S03 e S17 usam machine::Probe. Preserve o isolamento por perfil e não leia SQLite direto do desktop. Após mexer nos fluxos, execute também cargo build --workspace --locked e cargo doc --workspace --no-deps --locked.

### Índice da GUI v0.2

Veja a [galeria das telas e dimensões medidas](docs/gui-v0.2.md). Para atualizar os PNG com o binário do pacote, siga a seção de reprodução da galeria. Em scripts/accessibility.py, columns mede as áreas, in_column verifica os limites de controles e same_line compara o alinhamento dos centros por papel acessível.

S00 e S01 ficam em profiles. S02, S03 e S05/S05-D ficam em editor. S04-A e S04-C/D usam editor, S04-B usa machine. S06 e S07 ficam em groups. S08, S13, S13-EXPORT, S14 e S15 ficam em profiles. S09–S12 e D04/D05 ficam em review. S16 usa help. S17 usa machine::form e S17-DETECT separa machine::collect de preview. S18 e D11 dependem de [aprovação contratual](docs/contratos-gui.md). D08 usa Ui::guard para saídas e Ui::back_steps para voltar sem perder alterações nos quadros anteriores.
