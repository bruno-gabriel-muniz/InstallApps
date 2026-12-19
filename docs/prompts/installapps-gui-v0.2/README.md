# InstallApps — Especificação de interface v0.2

> Cópia textual do pacote aprovado. Os caminhos das imagens são referências ao pacote local. Os 33 PNGs e o visualizador dependente deles ficaram fora do Git. O prompt abaixo aponta para o original já arquivado.

**Revisão aprovada em 18/12/2026 por Bruno Gabriel.**

Este pacote consolida a nova interface gráfica do InstallApps após os testes da primeira versão. A aprovação se refere aos 15 conjuntos de protótipos da revisão de design, incluindo os temas, o fluxo de IA e as telas de execução. As imagens são reconstruções estáticas desses protótipos, acrescidas dos estados auxiliares necessários para conservar os fluxos existentes.

## Comece aqui

- Visualizador das referências (`specifications/gui/preview.html`) — abra no navegador depois de extrair o pacote.
- [Sistema visual](specifications/gui/DESIGN-SYSTEM.md) — proporções, cores, tipografia e regras de layout.
- [Componentes](specifications/gui/COMPONENTS.md) — padrões reutilizáveis e comportamento.
- [Navegação](specifications/gui/NAVIGATION.md) — seções, transições e estados.
- [Atalhos](specifications/gui/SHORTCUTS.md) — ações, escopo e tratamento de conflitos.
- [Diálogos](specifications/gui/DIALOGS.md) — confirmação, privacidade e operações auxiliares.
- [Evolução funcional e contratos](specifications/gui/CONTRACTS.md) — limites da fachada Rust, novas funcionalidades e preparação de distribuição.
- [Critérios de aceite](specifications/gui/ACCEPTANCE-CRITERIA.md) — verificações objetivas e regressões.
- [Prompt para implementação](../2026-12-18-gui-v0.2.md) — instruções para o Codex.

## Telas

| ID | Referência |
|---|---|
| S00 | [Boas-vindas](specifications/gui/screens/S00.md) |
| S01 | [Início](specifications/gui/screens/S01.md) |
| S02 | [Biblioteca de scripts](specifications/gui/screens/S02.md) |
| S03 | [Criar ou editar script](specifications/gui/screens/S03.md) |
| S04-A | [Pedido à IA](specifications/gui/screens/S04-A.md) |
| S04-B | [Compartilhamento de dados](specifications/gui/screens/S04-B.md) |
| S04-C | [Revisão do prompt](specifications/gui/screens/S04-C.md) |
| S04-D | [Proposta da IA](specifications/gui/screens/S04-D.md) |
| S05 | [Versões do script](specifications/gui/screens/S05.md) |
| S05-D | [Detalhes da versão](specifications/gui/screens/S05-D.md) |
| S06 | [Grupos](specifications/gui/screens/S06.md) |
| S07 | [Editar grupo](specifications/gui/screens/S07.md) |
| S08 | [Agentes](specifications/gui/screens/S08.md) |
| S09 | [Revisar instalação](specifications/gui/screens/S09.md) |
| S10 | [Instalação em andamento](specifications/gui/screens/S10.md) |
| S11 | [Resultado da execução](specifications/gui/screens/S11.md) |
| S12 | [Histórico](specifications/gui/screens/S12.md) |
| S13 | [Perfis e arquivos](specifications/gui/screens/S13.md) |
| S13-EXPORT | [Exportar perfil](specifications/gui/screens/S13-EXPORT.md) |
| S14 | [Importar perfil](specifications/gui/screens/S14.md) |
| S15 | [Preferências](specifications/gui/screens/S15.md) |
| S16 | [Ajuda](specifications/gui/screens/S16.md) |
| S17 | [Minha máquina](specifications/gui/screens/S17.md) |
| S17-DETECT | [Detectar informações](specifications/gui/screens/S17-DETECT.md) |
| S18 | [Criar Distrobox](specifications/gui/screens/S18.md) |


## Precedência e escopo

1. As novas referências visuais e regras de layout substituem as disposições de GUI da seção 6 do DualShot original que entrarem em conflito.
2. As regras de negócio, segurança, privacidade, persistência, limites de tamanho, contratos públicos e testes do projeto continuam vigentes. A nova interface reorganiza as operações existentes.
3. As propostas de evolução de contrato estão identificadas no documento de contratos. Aprovação visual não equivale à aprovação de uma assinatura Rust nova. Não simule capacidade inexistente nem contorne o núcleo por acesso direto da GUI à infraestrutura.
4. Em desacordo entre o conteúdo ilustrativo de uma imagem e uma regra de comportamento, prevalece a regra textual. Preserve o logotipo real do projeto.

Copie a pasta `specifications/gui/` para o repositório junto ao README deste pacote, ou integre o índice ao DOCS-AGENTS.md. As imagens utilizam caminhos relativos e permanecem disponíveis após extrair o ZIP.
