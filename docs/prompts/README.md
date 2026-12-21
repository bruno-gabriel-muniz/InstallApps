# Histórico dos prompts de desenvolvimento

Estes textos preservam os pedidos originais. Consulte-os apenas para esclarecer a origem de uma decisão. As instruções vigentes estão no [AGENTS.md](../../AGENTS.md) e nas [regras por crate](../../DOCS-AGENTS.md). As assinaturas aprovadas estão em [contracts.rs](../../core/src/contracts.rs).

O InstallApps usa o [pré-prompt padrão](../../core/src/preamble.txt) e a [composição da solicitação](../../core/src/prompt.rs) durante a execução. Os agentes de desenvolvimento do Codex ficam em [gui.toml](../../.codex/agents/gui.toml) e [backend.toml](../../.codex/agents/backend.toml).

## 2026-12-17 · [DualShot 01 · InstallApps 0.1.0-alpha.1](2026-12-17-dualshot-01-alpha-1.md)

O pedido definiu a primeira versão Linux com perfis, scripts versionados, grupos, IA opcional e execução após revisão. A data vem do commit original `7a7bedf`, que registrou `specifications/InstallApps-DualShot.md`.

- **Implementado** em `8656e00` e `4477621` (contratos e núcleo), `d770d20` e `f5915f7` (persistência e portabilidade), `788db22` e `bd83124` (Ollama e execução) e `d6025cc` (GTK). A validação da alpha está em `dc16ed9` e `bd760c0`.
- **Substituído em parte** pelas regras atuais de trabalho (seção 2), pelas mudanças aprovadas de `Outcome.script` (`2e330f4`) e `InstallApps::resolve` (`3ab6ed0`) na seção 4 e pela revisão visual v0.2 onde houver conflito com a seção 6.
- **Seguem pendentes** as [verificações manuais](../development/testing.md#verificações-manuais-pendentes) em Bazzite, com recursos de acessibilidade e com Ollama de teste.

## 2026-12-18 · [Reforma da GUI v0.2](2026-12-18-gui-v0.2.md)

O objetivo era reorganizar as telas conforme os protótipos aprovados por Bruno, com navegação fixa, duas colunas de conteúdo, três temas e revisão do fluxo de IA. A data vem da aprovação registrada no pacote local `installapps-gui-v0.2/`. O texto foi copiado de `specifications/gui/IMPLEMENTATION-PROMPT.md` desse pacote. As referências internas a telas, imagens e critérios de aceite são relativas ao pacote original.

- **Implementado** em `d9e1df6` (colunas e temas), `807cd80` (editor e versões), `0edddfd` (IA), `d5ea192` (perfis e agentes), `622e076` (grupos), `4bcd695` (revisão e logs) e `9b61b56` (detecção). Os testes de layout estão em `6a6779f` e a [galeria](../development/gallery.md) em `404cf5d`.
- **Especificações** no [índice do pacote v0.2](installapps-gui-v0.2/README.md), incluindo as telas, os diálogos e os critérios de aceite. O texto de `IMPLEMENTATION-PROMPT.md` é idêntico ao pedido já arquivado acima.
- **Revisado na v1.2** com a implementação de S18/D11, vínculo por script e dados do destino, lacunas registradas em `e23a518`.

## 2026-12-18 · [Contratos v1.2 e integração com a GUI](InstallApps-contratos-v1.2/CODEX.md)

O pedido inclui o [desenho](InstallApps-contratos-v1.2/DESIGN.md), a [referência Rust](InstallApps-contratos-v1.2/contracts-v1.2.rs) e o [patch](InstallApps-contratos-v1.2/contracts-v1.2.patch). A data corresponde aos commits de implementação. O pacote é histórico. Para desenvolver, consulte sempre o contrato vigente indicado no início desta página.

- **Implementado** em `e079197` (vínculo, criação com consentimento e fatos do destino), `91d6310` e `5482e88` (inspeção no adaptador), `c0c4853` (testes) e `ee4c9d2` (integração GTK). A validação com caixa real permanece pendente.

## 2026-12-18 · [Documentação e governança](2026-12-18-documentation-and-governance.md)

Pedido integral recebido na conversa, sem anexo separado. O objetivo foi facilitar a entrada no projeto, separar os guias por público e formalizar a licença e o registro de evidências e solicitações.

- **Implementado** em `7499115` (prompt e especificações recuperadas), `0812a8d` (MIT), `010dba2` (governança dos agentes), `ab01412` (imagens e galeria local), `6836c3c` (guias e contribuição) e `9eab7c5` (apresentação no GitHub).
- A [política de imagens](../../AGENTS.md#documentation-images) substitui a prática de versionar a galeria completa. As [instruções de reprodução](../development/gallery.md#reproduzir-as-capturas) preservam o acesso às jornadas. O [índice técnico](../../DOCS-AGENTS.md) aponta para as referências atuais.

## 2026-12-18 · GUI v0.3 · Descoberta e navegação persistente

Pedido original preservado em `0270a60:docs/prompts/2026-12-18-gui-v0.3.md`. A revisão estende o desenho da v0.2 com pesquisa de aplicativos, seleção de distribuições em S18 e acesso permanente às ações principais.

O pacote de 19 de dezembro prevalece nas decisões de interface.

## 2026-12-19 · [Implementação da GUI v0.3](gui-v0.3/pedido.md)

Pedido integral da conversa e [especificação de implementação](gui-v0.3/CODEX.md) em `4f09cb7`, junto dos quatro protótipos de 1440 × 960 em Oceano aprovados por Bruno.

O pedido de continuação repete integralmente o [pedido original](gui-v0.3/pedido.md) a partir da segunda linha. A primeira linha passou a ser “Continue a implementar a GUI v0.3 do InstallApps conforme o pacote”.

- [Explorar](gui-v0.3/01-explorar.svg) e [Métodos](gui-v0.3/02-metodos.svg) mostram a busca sem e com seleção.
- [Distribuições](gui-v0.3/03-distribuicoes.svg) mostra S18 após verificação. [Editor](gui-v0.3/04-editor.svg) mostra S03 com o formulário rolado.
- **Implementado na v1.2** em `9fe834d` (painéis), `b22e3ee` (Explorar), `a38a9af` (editor), `148ff45` (validação local) e `b317e6b` (seletor de distribuições).
- **Continuação** em `32a9243` (limites de validação), `6b45c0b` (busca compacta) e `4d4f9a3` (ajuda). A [galeria](../development/gallery.md) registra as diferenças dos quatro modelos e como reproduzir as 48 capturas.
- **Proposta** em `8ba9bed`. A [proposta v1.3](../development/contracts-v1.3-proposal.md) cobre catálogo AppStream, preparo de Flatpak e verificação de imagens por tag. O [pacote aprovado](contratos-v1.3/CODEX.md) sucede a proposta.

## 2026-12-19 · [Eficiência dos agentes](2026-12-19-agent-efficiency.md)

Pedido integral da conversa, implementado neste commit. Atualiza a seleção de modelo descrita no [pedido de documentação e governança](2026-12-18-documentation-and-governance.md) com perfis explícitos para GUI e Backend, delegação seletiva, gestão de contexto e relato de consumo. As mudanças estão nos [perfis e no guia de coordenação](../../DOCS-AGENTS.md#coordenação-no-codex) e nas [instruções do projeto](../../AGENTS.md#coordination).

## 2026-12-19 · [Retomada da GUI v0.3](2026-12-19-gui-v0.3-resumption.md)

Pedido integral da conversa. Retoma o [pacote v0.3 aprovado](gui-v0.3/CODEX.md) após `32a9243`, `6b45c0b`, `4d4f9a3`, `8741546` e `857a85e`. A correção de Esc em Explorar e S18 está em `946ecfd`. A [galeria](../development/gallery.md#comparação-com-os-quatro-svgs-da-v03) compara os estados e o [guia de testes](../development/testing.md#cobertura) registra a investigação da cobertura. O catálogo externo, o preparo Flatpak e a verificação OCI por tag foram aprovados no [pedido seguinte](contratos-v1.3/pedido.md) e integrados ao GTK em `b85d11d`.

[Voltar à documentação](../README.md)

## 2026-12-19 · [Implementação dos contratos v1.3](contratos-v1.3/pedido.md)

Pedido integral da conversa e pacote aprovado após `5955574`. Prompt e pacote arquivados em `566ddf3`. Backend implementado em `930ea1f`. Consulte o [contrato vigente](../development/contracts.md) e a [validação local](../development/testing.md#evidência-local-dos-contratos-v13). Veja as [instruções](contratos-v1.3/CODEX.md), a [referência Rust](contratos-v1.3/contracts-v1.3.rs), o [patch](contratos-v1.3/contracts-v1.3.patch) e os exemplos privados de [Core](contratos-v1.3/core-discovery.rs) e [OCI](contratos-v1.3/infra-oci.rs). Esta aprovação sucede a [proposta v1.3](../development/contracts-v1.3-proposal.md).


## 2026-12-19 · [Integração v1.3 e ciclo de vida dos scripts](2026-12-19-v1.3-integration-and-script-lifecycle.md)

Pedido integral da conversa após `60179eb`. O [guia da interface](../development/interfaces.md) descreve a integração da GUI v0.3 ao catálogo, preparo Flatpak e verificação OCI. As operações dos novos scripts estão no pré-prompt (`333c27d`) e no gerador Flatpak (`aff0081`). A seleção de operações pela biblioteca aguarda revisão da [proposta v1.4](../development/contracts-v1.4-proposal.md) em `0f43677`.


## 2026-12-19 · [Continuidade com limite de uso](2026-12-19-usage-limit-checkpoint.md)

Pedido integral recebido durante a integração v1.3. A regra de retomada está em [AGENTS.md](../../AGENTS.md#context). Combina aviso em torno de 20% quando o limite restante for conhecido pelo usuário e um registro local do progresso antes de uma interrupção por limite.

## 2026-12-19 · [Contratos v1.4 e continuidade](contratos-v1.4/pedido.md)

Pedido integral da conversa com referência em `cb68403`. Aprova a [proposta v1.4](../development/contracts-v1.4-proposal.md). O [contrato e o diff registrados antes da implementação](../development/contracts-v1.4.md) estão em `d915870`. A [política de continuidade por etapas](../../AGENTS.md#checkpoints) substitui a instrução sobre aviso de franquia em `50c9697`.

Implementado na fachada, na Infra e no consumidor externo. A seleção de operações individuais fica disponível para a integração futura da GUI. Consulte a [evidência de testes e cobertura](../development/testing.md#evidência-local-dos-contratos-v14).

## 2026-12-19 · [GUI v0.4 e ciclo de vida dos scripts](2026-12-19-gui-v0.4.md)

Pedido integral recebido na conversa e arquivado em `e8efec0`. A GUI integra os contratos v1.4 de `d24c7ca` à biblioteca, ao editor, à revisão, à execução e ao histórico GTK. A implementação está em `4dc13e3` e o ajuste para novos rascunhos Flatpak em `32467f3`. [Evidência local da GUI v0.4](../development/testing.md#evidência-local-da-gui-v04)

## 2026-12-20 · [Distribuição, atualização e documentação](2026-12-20-distribution.md)

Pedido original de diagnóstico da instalação, identificação da compilação,
instalador nativo, AppImage, manutenção e diagramas. Implementação iniciada
sobre `5318ac7` e retomada no complemento abaixo.

## 2026-12-20 · [Catálogo Flatpak, usabilidade e cobertura](2026-12-20-flatpak-usability-and-coverage.md)

Complemento com o diagnóstico em Bazzite, novos critérios de cobertura e
prioridade para corrigir o catálogo e simplificar a interface. Mantém os
contratos v1.4 e as entregas de distribuição do pedido original.

## 2026-12-20 · [Retomada após esgotamento da franquia](2026-12-20-usage-limit-resumption.md)

Pedido integral da conversa. Retoma distribuição, catálogo, usabilidade e
cobertura a partir de `6bb4d19`, com validação do checkpoint e preservação
das alterações locais.

## 2026-12-20 · [Retomada de execução interrompida](2026-12-20-interrupted-execution-resumption.md)

Pedido integral da conversa. Retoma as pendências de distribuição, catálogo
Flatpak, usabilidade, documentação e cobertura a partir de `409f72b`.
Mantém os contratos v1.4 e os mínimos que constam no complemento de cobertura.
[Acompanhamento da validação](../development/testing.md#validação-da-retomada-da-distribuição)

## 2026-12-21 · [Retomada e interface dos fluxos v2](2026-12-21-fluxos-v2.md)

Pedido integral da conversa, com as [regras comuns](InstallApps-fluxos-v2/REGRAS.md)
e as especificações de [retomada](InstallApps-fluxos-v2/00-retomada.md) e
[interface](InstallApps-fluxos-v2/01-interface.md). O pacote substitui as
especificações anteriores de interface e operações nos pontos conflitantes.
A etapa 00 instalou a regra de retomada no commit `61251dc`.
O [pedido de execução da etapa 01](InstallApps-fluxos-v2/01-pedido-2026-12-21.md)
encerrou a tarefa anterior de cobertura e confirmou o escopo da etapa.
A etapa 01 implementou os fluxos GTK e a composição do pedido sob os
contratos v1.4. As jornadas instrumentadas registraram 95,14% de
cobertura de linhas no Desktop.

## 2026-12-21 · [Etapa 02A — Diagnóstico, observabilidade e eficiência](InstallApps-fluxos-v2/02A-diagnostico.md)

Pedido integral da conversa. Acrescenta o diagnóstico modular, a retomada
de cobertura e o acompanhamento por objetivos após a etapa 01 (`dc1ba1e`).
Diagnóstico em `1f1e706`, instruções em `ac6f46a` e cobertura retomável em
`3d2e378`. A revisão documental da etapa 02 continua como objetivo separado.
[Guia técnico](../development/diagnostics.md)

## 2026-12-21 · [Etapa 02B — Humanização e revisão da documentação](InstallApps-fluxos-v2/02B-pedido-2026-12-21.md)

Pedido integral e [instruções da etapa 02](InstallApps-fluxos-v2/02-documentacao.md)
com o [patch editorial original](InstallApps-fluxos-v2/documentacao.patch),
preparado para `06e1e4b`. A revisão foi reconciliada com a interface de
`dc1ba1e` e o diagnóstico e a validação da etapa 02A, concluída em `7a7595b`.
Os guias de uso e o pedido integral foram versionados em `2f29faf`.
[Primeiros passos](../user/getting-started.md) · [Referência técnica](../../DOCS.md)

## 2026-12-21 · [Etapa 02C — Observabilidade e avaliação](2026-12-21-etapa-02c.md)

Pedido integral da conversa. Implementa métricas locais de desenvolvimento,
retomadas, comparações, feedback posterior e resumo de verificação da CI.
Coletor e testes em `a8f37f2`.
[Guia do coletor](../development/metrics.md) · [Esquema](../development/metrics.schema.json)

## 2026-12-21 · [Etapa 02D · Recuperação de armazenamento e ciclo de vida dos artefatos](2026-12-21-etapa-02d.md)

Pedido integral da conversa, sem anexos. A etapa sucede a 02C (`bd0e485`) e registra a recuperação dos alvos históricos, a retenção de builds especializados, o diagnóstico de armazenamento e as evidências de espaço da tarefa.

- **Implementado** em `4f6e37e` para [limpeza e armazenamento](../development/diagnostics.md#armazenamento-de-desenvolvimento). Em `e01c10f`, as [métricas de armazenamento](../development/metrics.md#armazenamento) continuam opcionais no esquema v1.

## 2026-12-21 · [Etapa 03 · Revisão arquitetural](2026-12-21-etapa-03.md)

Pedido integral da conversa, com a [especificação de decisões](InstallApps-fluxos-v2/03-decisoes.md)
do pacote Fluxos v2. Referência inicial `2cbf46c`. Etapa documental para
aprovação separada das propostas v1.5, v1.6, v1.7 e do diagnóstico por origem.

## 2026-12-21 · [Etapa 02E · Telemetria de consumo do Codex](2026-12-21-stage-02e.md)

Pedido integral recebido na conversa para medir consumo no Codex CLI e ampliar o coletor local da etapa 02C, com prioridade temporária sobre 03B.

- **Implementado** em `feb3839` (franquias manuais), `08ff3c3` (rollout interativo experimental) e `54b731a` (Exec JSONL), com consolidação e procedimentos no [guia de métricas](../development/metrics.md).

## 2026-12-21 · [Etapa 03B · Formalização dos contratos públicos v1.5](2026-12-21-etapa-03b.md)

Pedido integral recebido na conversa, com referência inicial `931d705`.
Formaliza as decisões conceituais A, B e C para a revisão final e mantém
D, E e F no roteiro. O [contrato candidato e o diff público](../development/contracts-v1.5-review.md)
aguardam aprovação expressa para implementação na etapa 04.
