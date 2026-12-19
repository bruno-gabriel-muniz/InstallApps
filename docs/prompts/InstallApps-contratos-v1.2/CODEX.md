# Tarefa para o Codex — InstallApps, contratos v1.2 e integração GUI v0.2

Você está trabalhando no repositório https://github.com/bruno-gabriel-muniz/InstallApps.

## Objetivo e aprovação de escopo

Implemente as capacidades que ainda estão bloqueadas segundo `docs/contratos-gui.md` (criação de Distroboxes, vínculo local de caixa por script e informações do ambiente de instalação para IA), mantendo a GUI v0.2 já aprovada.

**Quando Bruno fornecer este pacote e solicitar sua execução, considere aprovada apenas a substituição contratual explícita contida nele**, conforme AGENTS.md. Não considere isso autorização para alterar outras interfaces públicas, executar instalações reais, publicar, iniciar caixas, usar credenciais ou expandir escopo. Se houver impedimento contratual novo, descreva exemplo mínimo, impacto e diff proposto, continue trabalho independente e aguarde nova aprovação.

Este pacote acompanha três arquivos obrigatórios: `DESIGN.md` (regras normativas), `contracts-v1.2.rs` (contrato integral proposto) e `contracts-v1.2.patch` (diff contra o original). Leia todos antes de editar. Não é necessário reinterpretar os protótipos aprovados. Leia também os AGENTS.md aplicáveis, README.md, DOCS.md, DOCS-AGENTS.md, docs/gui-v0.2.md, docs/contratos-gui.md, docs/instalacao.md e os testes existentes.

## 0. Sincronização e preparação

1. Registre branch, HEAD e git status, sem descartar ou sobrescrever mudanças existentes. A análise foi feita no commit `404cf5d872024b47fc1082d59036f021e105d737`. O blob original de `core/src/contracts.rs` é `848c066aec19ac0997513838ebf60dc36778f414`.
2. Confirme o arquivo real, os contratos e a referência `core/tests/approved.txt`. Se o blob estiver intocado, verifique com `git apply --check /caminho/contracts-v1.2.patch` antes de usar o patch, ou copie a versão integral. Nunca aplique os dois. Se a base contratual mudou, identifique e compare mudanças com a proposta. Não sobrescreva contratos novos ou alterações do usuário; se houver incompatibilidade semântica, pare a migração contratual e apresente a divergência. Se o pacote não está disponível, peça os arquivos em vez de inventá-los.
3. Confirme stable Rust, Cargo.lock, compilador C e GTK conforme README. Execute os checks iniciais possíveis. Registre falhas preexistentes. Prepare testes de regressão reproduzindo os três limites no nível mais baixo útil antes de corrigir.
4. Preserve o byte a byte das interfaces não afetadas, inclusive Outcome.script, resolve (consulta concreta), import/export e demais portas. Ao aplicar v1.2, formate os arquivos Rust com rustfmt. Mantenha a cópia aprovada `core/tests/approved.txt` exatamente idêntica ao contrato final formatado (única atualização autorizada nesta tarefa). Atualize documentação de versão e teste consumidor sem enfraquecer a igualdade nem testes Send + Sync/object safety. Não introduza DTOs públicos alternativos para contornar a fronteira.
5. Como o pacote acrescenta mudanças interdependentes à mesma interface, organize a migração de modo que cada commit concluído seja coerente e compilável. Prefira um primeiro commit de migração ponta a ponta do contrato com testes e implementação mínima completa das novas portas, seguido por integração visual e empacotamento/verificação, ou commits menores por capacidade quando tecnicamente viável sem referências intermediárias não aprovadas. Não faça commit de placeholders, todo!, APIs vazias ou testes desativados.

## 1. Núcleo e armazenamento: vínculo por script

Siga a seção 2 de DESIGN.md. Pontos de entrada atuais: core/src/catalog.rs (edit/defaults), core/src/lib.rs (context/save_context/resolve/inspect/service), core/src/plan.rs (site/step/build/start/sequence), core/src/validation.rs e infra/src/store.rs. Localize demais implementações de Store, Environment e consumidores.
- Adicione funções privadas para validar e resolver o vínculo único por script e seleção, aproveitando a resolução já segura da fachada. Faça resolve_draft, inspect e plan compartilharem regras. Preserve resolução de Direct e preferência legado.
- Implemente a alteração seletiva de LocalContext.bindings, com validação de identidade integral e escopo, na mesma unidade Write de persistência. Não use save_context como segunda gravação do Save. Atualize SQL transacional de save, serialização e fakes. Leia registros JSON antigos sem bindings, mantenha esquema 2 e importação sem vínculos. Nunca exponha vínculos em Git, Portable ou prompt.
- Mantenha geração e invalidadores de plano. Uma mudança de vínculo sem mudança de conteúdo não gera Git commit nem Revision nova. Trate arquivamento, Direct, context reset e operações concorrentes. Falha de resolução jamais redireciona para outra caixa. Não exija caixa ativa para persistir vínculo válido parado, nem marque ambiente parado como verificado.
- Adapte todos os usos Change::Save, Write, LocalContext, inspect, novos fakes e consumidores, sem hardcode de ID/distro no desktop.

Testes obrigatórios: contexto antigo; criação com ID novo; duas caixas para A e B; grupo resolve cada identidade; editar com Keep; trocar preferência preserva explícitos; Preferred remove o vínculo; salvar alteração apenas de vínculo sem nova revisão; no-op permanece rejeitado; contexto Some não pode trocar bindings arbitrariamente; reset explícito; Direct/arquivo limpa; caixa parada/ausente/renomeada/substituída por mesmo nome bloqueia sem fallback; troca de perfil; geração/revisão antigas; falha SQL com rollback de contexto+catálogo; reabrir e resolver; export/import sem nome/ID; consentimento de plano antigo rejeitado sem Runner.

## 2. Núcleo e infraestrutura: nova porta BoxCreator

Siga a seção 3 de DESIGN.md. Atualize Service e construtor com a sétima porta BoxCreator. Preserve padrões de composição de infra/src/lib.rs, enumeração e isolamento de infra/src/system.rs e cancelamento/prazo de infra/src/process.rs.
- Use estrutura privada de planos de criação e controle de exclusão mútua compartilhado com execução, validação local sem rede, digest, consumo único, descarte e revalidação. Não reutilize Consent nem Runner. Active libera inclusive quando o adaptador retorna erro. Não invente digest de imagens. Reutilize verificações rootless local e ambiente externo; valide imagem e nome em limites fechados.
- A implementação real precisa confirmar a versão suportada de Distrobox e Podman, verificar a semântica de argumentos e assegurar criação parada com imagem fixada por digest. Veja referências oficiais no DESIGN.md. Se a versão do runtime não permitir cumprir as garantias, retorne Unavailable/Invalid de forma informativa. Nenhum fallback menos seguro. Não invoque real Distrobox nos testes comuns/CI.
- Evite efeitos colaterais em validação e revogação (inclusive pull). Limite o processo real e trate cancelamento, erros, possíveis efeitos parciais e verificação posterior. Não apagar caixas ou imagens sem consentimento específico (remoção fora do escopo). Não instalar, entrar, iniciar, exportar ou criar mais caixas.

Testes obrigatórios com fake e mock de runtime: perfil inexistente/errado; nome/injeção/digest inválidos; root/remote/nested; conflito com caixa não-Distrobox; plano sem efeito; descarte idempotente e não remove plano novo/externo; troca de plano, spec/digest/geração, reuso, cancelamento anterior ao efeito, mudança de presença local, bloqueio concorrente nos dois sentidos; prazo/erro/estado parcial sanitizado; criação verificada parada por identidade e imagem; nenhuma chamada Runner, nenhuma alteração de catálogo/Git/histórico, nenhuma execução/initialização/remoção. Teste adaptador com mocks de argumentos, sem shell de interpolação, sem rede ou instalação real.

## 3. Núcleo e infraestrutura: contexto Site e ferramentas

Siga a seção 4 de DESIGN.md. Alterações previstas em core/src/prompt.rs, core/src/lib.rs, core/src/preamble.txt, infra/src/system.rs, desktop/src/editor.rs, desktop/src/review.rs e arquivos descobertos de S04/S17.
- Adicione categorias Site* fechadas e validação separada de local/host, coleta_site apenas dos campos autorizados e do ExecutionSite revalidado, Environment::tools apenas da lista SITE_TOOLS. Adote representação determinística Available/Missing/Unknown e validação das saídas sem caminhos ou dados brutos. Detectar comandos sem executá-los.
- O pré-prompt padrão distingue os dois sistemas, recomenda checagens de ferramentas e dependências antes dos passos de instalação, pede dados decisivos ausentes e respeita a caixa escolhida. Não sobrescrever pré-prompts personalizados de perfis existentes. Não mudar a política de envio privado já existente. Preserve Target.requires e verificação de compatibilidade independente da IA.
- Site* fica apenas em contexto de solicitação temporária e UI, nunca no contexto local persistido. Valide formato, tamanho, unicidade e campos em compose. O texto compartilhado deve distinguir origem de cada categoria e omitir timestamps, nome/ID de caixa, caminhos e credenciais coletados automaticamente. Preserve dados desligados com pré-prompt off.

Testes obrigatórios: host e caixa diferentes; Direct; seleção parcial e vazia (sem probe tools); campos de host rejeitados em collect_site, Site* rejeitados em collect e save_context; verificações duplicadas e saída inválida da porta; disponibilidade presente/ausente/desconhecida, erro geral, ausência de ferramenta sem falsa certeza; troca de identidade/estado entre coleta e revalidação; campos selecionados e nenhum extra; desativação pré-prompt; troca de destino/perfil limpa prévia; não há timestamp, nomes e IDs reais, caminhos ou credenciais coletados automaticamente; envio automático continua recusado com dados; nenhum processo em compose; nenhum comando novo executado pelo probe.

## 4. GUI v0.2: integrar as capacidades, não redesenhar

Use componentes e workers existentes da aplicação GTK. Leia os protótipos/documentos e as capturas que o repositório contém. Evite bloquear a UI, invalidar formulários inadvertidamente ou persistir escolhas sem Salvar. Erros e cancelamento claros e previsíveis.
- S03: estrutura existente com primeira coluna navegação, segunda ações/formulário e terceira contexto avançado/editor Bash. Destino direto/preferida/exclusiva visíveis; escolha explícita, estado e ações de verificar/criar; S04 CTA de IA destacada. Usar resolve_draft mesmo antes de existir um Bash válido. Uma caixa parada não vira destino verificado. Na edição, inicialize Keep e mostre vínculo atual real; ao mudar para Direct o vínculo só desaparece ao salvar. Ao criar caixa, seleção no rascunho não equivale à gravação.
- S09: site efetivo de cada passo e bloqueios; preservar tela de revisão/consentimento de instalação e distinção com criação de caixa.
- S17: lista de caixas, preferência do perfil, detalhes técnicos do destino verificado, ação de criar. Não disparar sondagens sem ação prevista na UI. Não consultar runtime diretamente no desktop.
- S18, D11 e F16: fluxo aprovado de criação com parâmetros, prévia, consentimento, cancelamento e feedback. Caixa dedicada é opção, não política automática. Sem digest inventado. Após criação parada, explicar que precisa ser inicializada manualmente antes de verificar/executar. Reentrância e duplo clique não geram efeito duplicado.
- S04/compartilhamento: separar dados de Máquina e Ambiente de instalação; categorias explícitas, Selecionar tudo e Limpar seleção; mostrar texto exato para revisão manual; não esconder o ponto de compartilhamento. Limpar contexto da escolha anterior ao trocar destino ou perfil. Não enviar nem executar resposta da IA automaticamente.
- Preservar padrões aprovados para Início, Biblioteca, versões, grupos, agentes, histórico, perfis/preferências/execução e atalhos. Colunas 2 e 3 compartilham igualmente a área útil; quando terceira inativa seu espaço permanece vazio com fundo temático de baixo destaque (preto no grafite). Botões junto ao texto, não ocupam a largura disponível; cartões contidos na própria coluna, alinhados com ações; manter legibilidade sem comprimidos no canto. Editores e versões com suas telas próprias conforme docs. Preservar design em Grafite, Papel e Oceano, acessibilidade de teclado, foco e redimensionamento. Diálogos cabem no conteúdo, com rolagem quando necessário. Não inventar novas telas ou mudar cores/navegação além do necessário. Aproveite a infraestrutura de capturas existente.

Teste jornadas GTK com mocks/fixtures isolados: A e B em caixas diferentes, salvar e reabrir, apagar/Direct, criação e aprovação/cancelamento sem efeito indevido, atualização S17, escolher a nova caixa parada e estado pendente, selecionar todos/limpar, origem de dados diferenciada no texto e prévia atualizada, falha previsível/retry, navegação por teclado e ausência de largura excessiva. Reproduzir regressões v1.1 de histórico arquivado e resolve sem versão. Registrar capturas das telas alteradas nos três temas pela galeria existente. Verificar visualmente larguras em resolução de monitor menor e 1440x960, sem sobreposição, clipping ou linhas ilegíveis.

## 5. Qualidade, documentação e instalação

Ao finalizar, rodar o que estiver disponível (com --locked, sem alterar Cargo.lock arbitrariamente):

```bash
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --locked --no-deps
./scripts/test-e2e.sh
./scripts/coverage.sh
./scripts/build-release.sh
./scripts/test-install.sh
```

Use o ambiente de build documentado. Não instale dependências globais, use sudo ou crie caixas reais sem autorização; se uma ferramenta faltar, informe bloqueio preciso e como Bruno pode concluir a verificação. Não contorne testes por mocks que não verificam comportamento, ignore assertions ou anuncie checks não executados. Preserve teste opt-in de Distrobox real e não execute no ambiente pessoal. Se necessário, documente como rodá-lo em ambiente descartável. Avalie configuração CI já existente, não afirme que executou CI remota se não ocorreu.

Atualize README.md, DOCS.md, DOCS-AGENTS.md, Rustdoc, docs/gui-v0.2.md, docs/contratos-gui.md (marcar cada proposta efetivamente implementada e versão do contrato, manter limitações reais), documentação da instalação e galeria conforme mudanças efetivamente realizadas. Preserve instalador local, distribuição, arquivos de usuário e comportamento de desinstalação. Não ampliar escopo para Flatpak/DEB/RPM nesta tarefa.

Faça commits incrementais coerentes usando Conventional Commits em inglês, com testes e documentação. Exemplos ajustáveis: feat(core): implement approved v1.2 environment contracts; feat(desktop): integrate per-script boxes and consent flow; feat(desktop): expose selected installation site facts; docs: verify v1.2 interface and release. Não faça push, publicação, rebase destrutivo nem descarte de mudanças alheias.

## Entrega

Ao concluir, relate:
- HEAD de partida e commits criados; alterações por capacidade e arquivos principais;
- confirmação da igualdade do contrato v1.2 formatado e referência aprovada;
- comportamento de associação, migração legada, criação parada e privacidade, com evidência dos testes;
- capturas/artefatos e comandos de build/instalação verificados;
- checks com resultado real, métricas se disponíveis e limitações restantes; indicar qualquer divergência contratual para aprovação de Bruno.

Não diga "concluído" para capacidade que ficou simulada ou sem validação suficiente. Preserve interfaces aprovadas e a segurança da execução como invariantes.
