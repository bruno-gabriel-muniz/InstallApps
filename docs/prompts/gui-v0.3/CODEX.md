# InstallApps · Implementação da GUI v0.3

Bruno solicita implementar a pesquisa de aplicativos e métodos de instalação, a escolha pesquisável de distribuições e as ações persistentes. Use os quatro SVGs desta pasta como referência visual para GTK4. Esta tarefa é ativada por pedido explícito de Bruno. Após a implementação, trate o pacote como histórico.

## Preparação e divisão de trabalho

Confira o estado local, AGENTS.md, DOCS-AGENTS.md, regras das crates afetadas, docs/development/interfaces.md e contratos vigentes. Identifique o que já existe. Preserve alterações locais. O coordenador cuida de integração, documentos e commits. Encaminhe ao agente gui os SVGs e as instruções das telas em desktop/. Encaminhe ao backend somente os requisitos de dados, contratos e testes de core/ e infra/. Evite duplicar leituras. Trabalhem em arquivos distintos.

Abra as referências abaixo em um visualizador SVG ou renderize temporariamente com librsvg. Se a sessão só permitir leitura de texto, confira viewBox, grupos visuais, coordenadas e rótulos diretamente no XML. Use componentes GTK reais e os estilos do projeto. Não incorpore os SVGs como telas da aplicação. Nomes, dados de máquina, resultados, estado de verificação e código são exemplos simulados. Nunca copie esses valores para a lógica de produção.

| Referência | Estado a reproduzir |
|---|---|
| [01-explorar.svg](01-explorar.svg) | Pesquisa por Y, sem seleção, painel direito reservado e vazio |
| [02-metodos.svg](02-metodos.svg) | Busca por VS Code, resultado ativo e escolha do método |
| [03-distribuicoes.svg](03-distribuicoes.svg) | S18 vindo de Scripts, Ubuntu 24.04 selecionado após verificação |
| [04-editor.svg](04-editor.svg) | S03 durante rolagem, cabeçalho e ações permanecem no lugar |

## Estrutura comum

Use a grade existente em shell.ui. Referência de 1440 × 960 em Oceano, navegação de 208 px, painéis de 594 px a partir de x=220 e x=826, intervalo de 12 px, margens internas de 24 px. A área de trabalho vai de y=67 a 912. O separador de ações fica em y=846 quando há rodapé. São medidas de conferência nessa janela. Preserve o redimensionamento nativo, os temas Grafite, Papel e Oceano, o logotipo real, a tipografia e o contraste. Não codifique coordenadas absolutas. Mantenha a navegação com seleção de linha inteira e os demais botões com largura natural.

Cada painel tem um GtkBox vertical com cabeçalho fixo, GtkScrolledWindow expansível para o conteúdo e barra fixa quando aplicável. Não coloque o quadro inteiro dentro da rolagem. Use a altura disponível sem reservar rodapés desnecessários. Preserve os dois painéis de mesma largura mesmo com o direito vazio. Abaixo de 1040 px exiba um painel por vez. Abaixo de 860 px mantenha o Menu existente. As ações essenciais continuam acessíveis no painel ativo, com quebra de linha ou menu de ações secundárias quando necessário. Preserve o estado ao alternar.

## 01 e 02 · Explorar aplicativos

- Insira Explorar entre Início e Scripts. Ao entrar, foque a pesquisa. Mostre sugestões desde a primeira letra com índice local. Diferencie resultados principais, alternativas de terceiros e scripts do perfil. Pesquisar Y pode sugerir YouTube, VacuumTube e FreeTube se houver referências verificadas. Netflix pode encontrar clientes associados. VS Code pode sugerir VSCodium como aplicativo distinto. Um serviço sem pacote pode listar alternativas sem se apresentar como instalável.
- Busque por nome, alias, ID e descrição. Normalize caixa e acentuação, priorize correspondência exata, prefixo e depois termos relacionados. Evite duplicatas e resultados fora de ordem. Ctrl+F foca a busca, setas navegam, Enter abre detalhes. Esc fecha detalhes antes de limpar a consulta. Preserve filtros, posição e foco ao voltar. Filtros por origem e disponibilidade devem funcionar com o catálogo real.
- Sem seleção, a direita fica vazia. Após selecionar, mostre a origem, o ID, o destino, o mantenedor e a versão quando conhecidos. Mude os dados e avisos conforme o método ativo. Só ofereça opções sustentadas por dados reais. Um script da biblioteca requer vínculo confiável ou escolha humana. Não associe por semelhança de nome automaticamente.
- Flatpak prepara rascunho revisável com origem e ID validados. Confira ambiente e escopo de usuário. Nunca use descrições remotas como comandos. Script existente abre sua revisão. Pedir à IA abre S04 com objetivo editável e compartilhamento desmarcado. Escrita manual abre S03. Preparar instalação não instala, não grava automaticamente nem envia dados. Preserve os controles de revisão e consentimento.
- Prefira AppStream/Flatpak e fontes locais configuradas. Explique a ausência de Flatpak, repositório ou dados compatíveis. Não adicione remotos automaticamente. Atualize metadados em worker com prazo e cancelamento. Evite consulta remota por tecla. Cache limitado em XDG, idade visível quando desatualizado. Em indisponibilidade, mantenha a biblioteca utilizável. Diferencie carregando, nenhum resultado, offline e erro com opção de tentar novamente.

## 03 · Distribuições em S18

- Ofereça busca por nome e versão, inclusive Ubuntu 24.04. Diferencie origem oficial da distribuição, variantes Toolbox e comunidade. Use referências verificáveis em registros dos fornecedores e na lista de compatibilidade do Distrobox. Preserve entrada avançada por referência manual. De S17, preserve o contexto de Minha máquina. De S03, mantenha todo o rascunho.
- A ilustração mostra o estado final verificado. Inicialmente apresente Verificar imagem e deixe Revisar criação indisponível. A verificação explícita consulta metadados OCI, sem baixar camadas, valida registro, repositório, digest e arquitetura. Exiba a referência completa em Informações avançadas, com opção de copiar. Se não puder verificar, informe o motivo e permita tentar de novo. Ao mudar a seleção invalide a verificação e qualquer prévia anterior. Descarte respostas atrasadas.
- A tag amigável é convertida em referência imutável compatível com BoxSpec ANTES de plan_box. Mantenha a validação local sem rede. Revisar criação abre D11 com o mesmo digest. A criação requer autorização própria e mantém a caixa parada. Preserve cancelamento, descarte, Podman rootless, ausência de fallback e vínculo só ao salvar.

## 04 · Editor e demais telas

A imagem mostra um script existente com alterações. Nome e descrição estão acima da área visível. Verifique Voltar no topo, Salvar versão e Arquivar separados na base e Revisar instalação no painel de código. Mantenha Ctrl+S, confirmação D02 ao arquivar e proteção D08 de alterações pendentes. Oculte Arquivar ao criar um script. Preserve as condições reais para habilitar revisão de uma versão salva. Nunca revise uma versão antiga como se incluísse o rascunho atual.

Aplique o padrão persistente às demais telas com formulários e listas extensas. Priorize Voltar, Salvar, Continuar, Cancelar e confirmação conforme a jornada. Não duplique botões. Evite que o editor de código ou o último campo fiquem sob a barra. Garanta navegação por teclado, foco visível e retorno ao item anterior.

## Limites arquiteturais e entrega

Preserve a fachada pública e core/tests/approved.txt. Nenhuma consulta HTTP, OCI ou execução de processo diretamente no desktop. Se faltarem operações, entregue docs/development/contracts-v1.3-proposal.md com exemplo mínimo, operações ausentes, tipos e diff Rust, cancelamento, origem, cache, erros e testes. Aguarde aprovação de Bruno para alterar contratos. Continue os ajustes de navegação e componentes independentes. Não publique resultados fictícios na GUI para simular integrações.

Teste busca, origem, entrada inválida, concorrência, indisponibilidade, troca de imagem, digest, retorno e cancelamento com fontes simuladas. Em GTK, compare a posição vertical das ações antes e depois de rolar até o fim. Confira foco, teclado, abas estreitas e ausência de sobreposição. Compare capturas em 1440 × 960 com cada SVG e confira 1280 × 720, 1024 × 768 e 800 × 600 nos três temas. Use docs/.gallery/ para capturas temporárias. Não faça instalações reais.

Rode os checks aplicáveis do projeto, reporte resultados e diferenças visuais justificadas. Atualize os guias de uso e desenvolvimento. Registre este prompt e os quatro SVGs em docs/prompts/README.md com situação real. Confira o orçamento global de imagens antes de fazer commit. Se os arquivos já estiverem em HEAD, não crie cópias. O coordenador faz commits incrementais em inglês conforme AGENTS.md, verifica os cinco caminhos em HEAD e não faz push. Informe commits, pendências e testes não executados.
