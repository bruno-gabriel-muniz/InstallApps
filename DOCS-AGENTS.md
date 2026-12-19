# Índice de desenvolvimento

Siga as [regras globais](AGENTS.md) e abra só as instruções das crates afetadas.
Use a linha da tarefa para escolher referências e testes. Os comandos partem da raiz.
Para rastrear decisões antigas, consulte o [histórico dos prompts de desenvolvimento](docs/prompts/README.md).
Para o texto enviado pelo aplicativo, veja [Domínio e casos de uso](#domínio-e-casos-de-uso).

## Coordenação no Codex

[Delegação](AGENTS.md#coordination) · [gui](.codex/agents/gui.toml) · [backend](.codex/agents/backend.toml) · [Limite da sessão](.codex/config.toml)

Em uma nova sessão no projeto confiável, os dois especialistas usam a seleção de modelo do Codex. O [limite de dois subagentes](https://developers.openai.com/codex/subagents/) exclui o coordenador. A divisão dos arquivos é uma regra de trabalho e os agentes compartilham as permissões da sessão.

Para verificar no CLI 0.179.0, rode `codex app-server --strict-config --print-startup-config` e confira localmente em `codex debug prompt-input` se `spawn_agent` oferece `gui` e `backend` em `agent_type`. O contexto indica três vagas contando o coordenador. Não compartilhe a saída integral.

## Contratos e integração

- [Arquitetura](DOCS.md#arquitetura) e [contrato vigente](core/src/contracts.rs) v1.2 com vínculos, criação e fatos do destino. Confira a [referência congelada](core/tests/approved.txt) com `cargo test --locked -p installapps-core --test consumer`.
- Em caso de lacuna, siga o [procedimento para Bruno](AGENTS.md#architectural-contracts). Consulte as [capacidades da GUI](docs/contratos-gui.md) e as limitações do runtime.

## Domínio e casos de uso

[Instruções de core](core/AGENTS.md) · [Fachada e sete portas](core/src/lib.rs) · [Testes com espiões](core/src/tests.rs) · `cargo test --locked -p installapps-core`

| Tarefa | Referência | Em `core/src` | Teste ou filtro |
|---|---|---|---|
| Perfis, catálogo e grupos | [Regras da fachada](DOCS.md#regras-da-fachada) | `validation.rs`, `catalog.rs` | `boundaries` |
| Criação e vínculo | [Destinos](docs/contratos-gui.md) | `boxes.rs`, `catalog.rs`, `plan.rs` | `box_consent`, `private_bindings` |
| Fatos temporários | [Privacidade](README.md#agentes-e-privacidade) | `site.rs`, `prompt.rs` | `site_facts` |
| Pedido à IA e privacidade | [Agentes e privacidade](README.md#agentes-e-privacidade) | `prompt.rs`, `preamble.txt` | `prompt`, `only_authorized_fields_and_no_traffic` |
| Versões, histórico e destino | [Histórico e destino](DOCS.md#histórico-e-destino) | `lib.rs`, `catalog.rs` | `resolve_before_save` |
| Ordem, revisão e autorização | [Regras da fachada](DOCS.md#regras-da-fachada) | `plan.rs`, `lib.rs` | `keeps_first`, `one_shot_mixed_plan` |

## Adaptadores e persistência

[Instruções de infra](infra/AGENTS.md) · [Composição em connect](infra/src/lib.rs) · `cargo test --locked -p installapps-infra`

| Porta | Referência | Em `infra/src` | Teste ou filtro |
|---|---|---|---|
| Store, VersionControl | [Persistência](DOCS.md#persistência), [migração 002](DOCS.md#histórico-e-destino) | `store::Db`, `001.sql`, `store::migrate_history`, `git::Git` | `orphan`, `failed_sqlite`, `legacy_history` |
| Archive | [Formato portátil](DOCS.md#arquivo-portátil), [exemplo](docs/example.installapps.json) | `archive::JsonFile` e [validação no núcleo](core/src/portable.rs) | `archive`, `independent_copy` |
| AgentClient | [Ollama](DOCS.md#integração) | `ollama::Ollama` | `isolated_http` |
| BoxCreator | [Criação](docs/contratos-gui.md) | `creator::Creator`, `creation_` com [runtime simulado](infra/tests/create.sh) |
| Environment, Runner | [Ambientes e processos](DOCS.md#ambientes-e-processos), [ensaio de caixa](DOCS.md#ensaio-de-caixa) | `system::Linux`, `process::Bash`, `supervisor.sh`, `interrupt.sh` | `verified_runtime_and_internal_cancel` com [runtime simulado](infra/tests/runtime.sh) |

Para as [jornadas de integração](infra/tests/journeys.rs), rode `cargo test --locked -p installapps-infra --test journeys`.

## Interface GTK

[Instruções de desktop](desktop/AGENTS.md) · [Jornadas GTK](DOCS.md#jornadas-gtk) · [Galeria v0.2](docs/gui-v0.2.md) · `cargo test --locked -p installapps`

Para conferir o desenho aprovado por Bruno, consulte a tela em `screens/` e a imagem em `assets/` do pacote local `installapps-gui-v0.2/specifications/gui/`, quando disponível. O [pacote textual](docs/prompts/installapps-gui-v0.2/README.md) preserva as especificações. Gere a galeria da implementação localmente.

| Telas | Em `desktop/src` | Ações da fachada | Teste complementar |
|---|---|---|---|
| S00–01, S08, S13–15 | `profiles` | create, apply, probe, export, preview, import | `offline`, `contrast` |
| S02–05, S05-D | `editor`, `machine::share` em S04-B, `editor::confer` em S04-C | compose, generate, parse, resolve_draft, collect_site, inspect, apply, versions | `attribution_tracks_the_original_proposal` |
| S06–07 | `groups` | apply, plan | `move_only_selected` |
| S09–12, D04/D05 | `review` | plan, execute, history | `failure_cancel_and_limit` |
| S18, D11 | `creation`, `editor`, `machine` | plan_box, discard_box_plan, create_box | `./scripts/test-boxes.sh` |
| S16–17, S17-DETECT | `help`, `machine` | collect, resolve, collect_site, save_context | `latest_destination_wins` |

- [Painéis e foco](DOCS.md#organização-da-interface) em `shell.ui` e `workspace.rs`. Quadros, tarefas e proteção D08 em `main.rs` (`Ui::guard`, `Ui::back_steps`).
- [Temas](docs/gui-v0.2.md#medidas-e-comparação-visual) e controles em `style.css` e `widgets.rs`. [Atalhos](DOCS.md#atalhos) em `shortcuts.rs` e `widgets::find_text`.
- [Acessibilidade](DOCS.md#acessibilidade-e-validação) em [scripts/accessibility.py](scripts/accessibility.py). Rode `./scripts/test-e2e.sh` como usuário comum. Para medidas procure `columns`, `in_column` e `same_line`. Para gerar os PNGs locais siga a [reprodução da galeria](docs/gui-v0.2.md#reproduzir-as-capturas).

## Ambiente, CI e distribuição

- [Compilação](README.md#compilar) e [pré-requisitos dos testes](README.md#testar). Após mudanças de fluxo rode também `cargo build --workspace --locked` e `cargo doc --workspace --no-deps --locked`.
- [CI Linux](.github/workflows/linux.yml) e [cobertura](DOCS.md#cobertura) com `./scripts/coverage.sh`. Confira LF/LH no LCOV.
- [Instalação e manutenção](docs/instalacao.md) em `data/` e `scripts/install.sh`. Rode `./scripts/build-release.sh` e depois `./scripts/test-install.sh` no mesmo ambiente.
