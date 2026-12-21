# Índice de desenvolvimento

Siga as [regras globais](AGENTS.md) e abra só as instruções das crates afetadas.
Use a linha da tarefa para escolher referências e testes. Os comandos partem da raiz.
Para rastrear decisões antigas, consulte o [histórico dos prompts de desenvolvimento](docs/prompts/README.md).
Para registrar pedidos, siga [Development Prompt History](AGENTS.md#development-prompt-history). Para o texto enviado pelo aplicativo, veja [Domínio e casos de uso](#domínio-e-casos-de-uso).

## Coordenação no Codex

[Delegação](AGENTS.md#coordination) · [gui](.codex/agents/gui.toml) · [backend](.codex/agents/backend.toml) · [Limite da sessão](.codex/config.toml)

Em uma nova sessão no projeto confiável, os perfis `gui` e `backend` usam GPT-6.2 Sol com raciocínio Medium e velocidade Standard. No CLI 0.179.0, Standard é definido por `service_tier = "default"` em cada perfil. O limite de dois subagentes exclui o coordenador. Os agentes compartilham as permissões da sessão. [Implementação dos perfis no CLI 0.179.0](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/core/src/agent/role.rs#L168-L202)

Para verificar sem iniciar subagentes, rode `codex app-server --strict-config --print-startup-config` e consulte localmente a descrição de `agent_type` em `codex debug prompt-input`. Confira se os dois perfis aparecem com o modelo e o raciocínio esperados. Compartilhe apenas o resultado da verificação.

Para registrar uma tarefa substancial, use o [coletor local](docs/development/metrics.md) e siga as [regras de relato de consumo](AGENTS.md#usage-reporting). O guia descreve fontes do Codex, anexos de testes e cobertura, comparações e feedback.

Para retomar uma tarefa, use o [checkpoint local](AGENTS.md#checkpoints) e confira a revisão antes de reaproveitar verificações. O [guia de contribuição](CONTRIBUTING.md#usar-ia-durante-o-desenvolvimento) resume as responsabilidades e a leitura de contexto.

## Contratos e integração

- Para decisões arquiteturais em análise, consulte o [roteiro de contratos](docs/development/contracts-roadmap.md).

- [Arquitetura](docs/development/architecture.md), [contrato vigente](core/src/contracts.rs) e [ciclo de vida de scripts v1.4](docs/development/contracts-v1.4.md). Confira a [referência congelada](core/tests/approved.txt) com `cargo test --locked -p installapps-core --test consumer`.
- Em caso de lacuna, siga o [procedimento para Bruno](AGENTS.md#architectural-contracts). Consulte as [capacidades da GUI](docs/development/contracts.md) e as limitações do runtime.

## Domínio e casos de uso

[Instruções de core](core/AGENTS.md) · [Fachada e sete portas](core/src/lib.rs) · [Testes com espiões](core/src/tests.rs) · `cargo test --locked -p installapps-core`

| Tarefa | Referência | Em `core/src` | Teste ou filtro |
|---|---|---|---|
| Descoberta externa | [Explorar, S03 e S18](docs/development/contracts.md#explorar-s03-e-s18--operações-disponíveis) | `discovery.rs` | `discovery`, `approved_source_and_consumer` |
| Perfis, catálogo e grupos | [Regras da fachada](docs/development/architecture.md#regras-da-fachada) | `validation.rs`, `catalog.rs` | `boundaries` |
| Criação e vínculo | [Destinos](docs/development/contracts.md) | `boxes.rs`, `catalog.rs`, `plan.rs` | `box_consent`, `private_bindings` |
| Fatos temporários | [Privacidade](docs/user/getting-started.md#agentes-e-privacidade) | `site.rs`, `prompt.rs` | `site_facts` |
| Pedido à IA e privacidade | [Agentes e privacidade](docs/user/getting-started.md#agentes-e-privacidade) | `prompt.rs`, `preamble.txt` | `prompt`, `only_authorized_fields_and_no_traffic` |
| Versões, histórico e destino | [Histórico e destino](docs/development/architecture.md#histórico-e-destino) | `lib.rs`, `catalog.rs` | `resolve_before_save` |
| Ordem, revisão e autorização | [Regras da fachada](docs/development/architecture.md#regras-da-fachada) | `plan.rs`, `lib.rs` | `keeps_first`, `one_shot_mixed_plan` |
| Ciclo de vida | [Contratos v1.4](docs/development/contracts-v1.4.md) | `capabilities.rs`, `plan.rs` | `individual_lifecycle` |

## Adaptadores e persistência

[Instruções de infra](infra/AGENTS.md) · [Composição em connect](infra/src/lib.rs) · `cargo test --locked -p installapps-infra`

| Porta | Referência | Em `infra/src` | Teste ou filtro |
|---|---|---|---|
| Store, VersionControl | [Persistência](docs/development/architecture.md#persistência), [migrações 002 e 003](docs/development/architecture.md#histórico-e-destino) | `store::Db`, `001.sql`, `003.sql`, `git::Git` | `orphan`, `failed_sqlite`, `legacy_history`, `migration_rolls_back` |
| Archive | [Formato portátil](docs/development/architecture.md#arquivo-portátil), [exemplo](docs/example.installapps.json) | `archive::JsonFile` e [validação no núcleo](core/src/portable.rs) | `archive`, `independent_copy` |
| AgentClient | [Ollama](docs/development/architecture.md#integração-com-ollama) | `ollama::Ollama` | `isolated_http` |
| Environment, catálogo Flatpak | [Catálogo e preparo](docs/development/contracts.md#catálogo-e-preparo-flatpak) | `flatpak` | `flatpak::` |
| BoxCreator, metadados OCI | [Verificação](docs/development/contracts.md#verificação-oci) | `oci.rs`, `creator::Creator` | `oci::` |
| BoxCreator | [Criação](docs/development/contracts.md) | `creator::Creator` | `creation_` com [runtime simulado](infra/tests/create.sh) |
| Environment, Runner | [Ambientes e processos](docs/development/architecture.md#ambientes-e-processos), [ensaio de caixa](docs/development/testing.md#ensaio-de-caixa) | `system::Linux`, `process::Bash`, `supervisor.sh`, `interrupt.sh` | `verified_runtime_and_internal_cancel` com [runtime simulado](infra/tests/runtime.sh) |

Para as [jornadas de integração](infra/tests/journeys.rs), rode `cargo test --locked -p installapps-infra --test journeys`.

## Interface GTK

[Instruções de desktop](desktop/AGENTS.md) · [Jornadas GTK](docs/development/interfaces.md#jornadas-gtk) · [Galeria local](docs/development/gallery.md) · `cargo test --locked -p installapps`

Para a GUI v0.3, consulte os [quatro protótipos aprovados](docs/prompts/gui-v0.3/CODEX.md) e as [ações v1.3 disponíveis para integração](docs/development/contracts.md#explorar-s03-e-s18--operações-disponíveis). Para a v0.2, consulte a tela em `screens/` e a imagem em `assets/` do pacote local `installapps-gui-v0.2/specifications/gui/`, quando disponível. O [pacote textual](docs/prompts/installapps-gui-v0.2/README.md) preserva as especificações. Gere a galeria da implementação localmente.

| Telas | Em `desktop/src` | Ações da fachada | Teste complementar |
|---|---|---|---|
| Explorar | `explore`, `workspace`, `editor`, `review` | apps, prepare_flatpak, open, plan, compose | `INSTALLAPPS_GUI_V03=1 ./scripts/test-e2e.sh` |
| S00–01, S08, S13–15 | `profiles` | create, apply, probe, export, preview, import | `offline`, `contrast` |
| S02–05, S05-D | `editor`, `machine::share` em S04-B, `editor::confer` em S04-C | compose, generate, parse, resolve_draft, collect_site, inspect, apply, versions, capabilities, declare_capabilities, confirm_capabilities | `INSTALLAPPS_GUI_V04=1 ./scripts/test-e2e.sh` |
| S06–07 | `groups` | apply, plan | `move_only_selected` |
| S09–12, D04/D05 | `review` | plan, plan_operation, execute, history | `INSTALLAPPS_GUI_V04=1 ./scripts/test-e2e.sh` |
| S18, D11 | `creation`, `editor`, `machine` | verify_image, plan_box, discard_box_plan, create_box | `./scripts/test-boxes.sh` |
| S16–17, S17-DETECT | `help`, `machine` | collect, resolve, collect_site, save_context | `latest_destination_wins` |

- [Painéis e foco](docs/development/interfaces.md#organização-da-interface) em `shell.ui` e `workspace.rs` (cabeçalho, rolagem e ações de `Page`). Quadros, tarefas e proteção D08 em `main.rs` (`Ui::guard`, `Ui::back_steps`).
- [Temas](docs/development/gallery.md#medidas-e-comparação-visual) e controles em `style.css` e `widgets.rs`. [Atalhos](docs/development/interfaces.md#atalhos) em `shortcuts.rs` e `widgets::find_text`.
- [Acessibilidade](docs/development/testing.md#acessibilidade-e-validação) em [scripts/accessibility.py](scripts/accessibility.py). Rode `./scripts/test-e2e.sh` como usuário comum. Para medidas procure `columns`, `in_column` e `same_line`. Para gerar os PNGs locais siga a [reprodução da galeria](docs/development/gallery.md#reproduzir-as-capturas).

## Ambiente, CI e distribuição

- [Diagnóstico de desenvolvimento](docs/development/diagnostics.md). Use `./scripts/doctor.sh` com o modo da tarefa. Para espaço e retenção de alvos, veja [armazenamento de desenvolvimento](docs/development/diagnostics.md#armazenamento-de-desenvolvimento) e teste com `python3 scripts/test-artifacts.py`.
- [Compilação](docs/user/installation.md#1-compilar-na-dev-box) e [pré-requisitos dos testes](docs/development/testing.md#preparar-os-testes). Após mudanças de fluxo rode também `cargo build --workspace --locked` e `cargo doc --workspace --no-deps --locked`.
- Consulte a [CI Linux](.github/workflows/linux.yml). Para validar os pisos locais de [cobertura](docs/development/testing.md#cobertura), use `./scripts/coverage.sh --strict` e confira LF/LH no LCOV. Para reutilizar estágios concluídos após interrupção, veja [retomada da instrumentação](docs/development/diagnostics.md#instrumentação-llvm-e-retomada).
- [Instalação e manutenção](docs/user/installation.md) em `data/` e `scripts/install.sh`. Rode `./scripts/build-release.sh` e depois `./scripts/test-install.sh` no mesmo ambiente.
- [AppImage e preparação de releases](docs/development/distribution.md) em `scripts/build-appimage.sh` e `.github/workflows/distribution.yml`. Teste com `./scripts/test-appimage.sh` e `python3 scripts/test-maintenance.py`.
