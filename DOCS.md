# Referência técnica
## Arquitetura

O núcleo síncrono independente de GTK controla os casos de uso. Infra depende do núcleo e concentra efeitos locais e HTTP. O desktop compõe ambos, mantém widgets na thread GTK e entrega trabalho bloqueante a outras threads. O lockfile fixa a resolução para o workspace inteiro. Desenvolvimento em Ubuntu 24.04 x86_64 com GTK 4.14.5 e Rust 1.100.1.

O contrato v1.2 mantém Outcome.script e InstallApps::resolve e acrescenta BoxCreator às seis portas anteriores. A referência formatada é verificada por um consumidor externo.

## Regras da fachada
Uma instância mantém uma trava de mutação, um plano de instalação e um de criação por perfil, com exclusão mútua global entre os dois efeitos. Geração e cabeça precisam coincidir. Alterações de contexto, atribuição e catálogo invalidam ambos os planos. Salvar passa pela checagem local com alvo irrestrito. A compatibilidade efetiva é exigida ao executar. Arquivar preserva versões. Restaurar cria outra cabeça. A cópia valida referências e hashes antes de recriar IDs e commits.

S18 abre pelo editor ou por Minha máquina. D11 mantém o foco inicial em Cancelar. O fechamento revoga a prévia. O botão de criação consome a aprovação antes do worker e bloqueia repetições. Ao voltar, o editor recebe apenas a seleção temporária. Minha máquina pode atualizar a lista sem alterar a preferência.

S04-B começa sem dados marcados e fica entre o pedido e a conferência mesmo com o pré-prompt desligado. Voltar preserva a seleção e editar instruções ou trocar agente ou destino a limpa. O retorno de compose só abre a conferência se os campos ainda coincidirem. A conferência identifica o pré-prompt e os valores selecionados. Antes de copiar ou enviar, o worker recompõe o pedido e confere a igualdade do Prompt e do ExecutionSite com a prévia. Alterações exigem nova revisão. A proposta editada conserva o código recebido como referência de autoria mista. S03 recalcula a autoria exibida com a mesma regra usada ao salvar, inclusive após desfazer uma edição. O pré-prompt revisado é usado em perfis novos e ao restaurar o original. O pedido contém pré-prompt opcional, dados marcados delimitados, objetivo, Bash base se houver e formato. Sem pré-prompt os fatos são ignorados. O modo automático recusa pedidos com o bloco de dados. Perguntas e texto puro permanecem como explicação até classificação humana.

O plano fixa as primeiras ocorrências em ordem. O digest usa JSON de estruturas ordenadas com digest vazio e SHA-256, após conferir hashes e histórico. A aprovação é removida antes da comparação. Cada etapa revalida geração, host, ambiente e versão. Pendente passa a em execução e ao resultado final. Em falha, cancelamento ou tempo esgotado, as seguintes são ignoradas. Falha ao registrar impede avanço.

## Persistência
O esquema continua na versão 002. O JSON de contexto anterior abre com bindings vazio. Write.context_update grava vínculos na transação do catálogo. Uma troca de vínculo exige cabeça e geração atuais, incrementa a geração uma vez e conserva a revisão Git. Arquivar ou salvar para execução direta remove a associação.

A migração 001 cria profiles com catálogo, geração e contexto em coluna separada, versions imutáveis por perfil e runs por execução. A conexão habilita chaves estrangeiras. Um bloqueio exclusivo de arquivo precede a recuperação de execuções interrompidas. A ordem de inserção resolve empates de segundo. Falha de gravação desfaz a transação.

O Git bare por UUID usa ambiente limpo, identidade técnica, sem modelos, filtros, assinatura ou hooks. O commit com script.sh e metadata.json precede a transação. O pai vem da cabeça SQLite. Em falha pode sobrar uma referência órfã. O próximo salvamento do script a substitui usando o pai confirmado. Não faça coleta de objetos manualmente.

## Arquivo portátil
[Exemplo mínimo validado](docs/example.installapps.json). JSON UTF-8 v1 com campos fechados. model nulo identifica manual. Cada script inclui head e versões da mais antiga à mais recente, com destino, metadados e SHA-256. Grupos contêm IDs em ordem. Máximo de 16 MiB, 500 scripts, 2000 versões, 200 grupos e 50 agentes. Publicação por temporário na mesma pasta sem substituir. A leitura recusa links finais, arquivos especiais, campos extras e versões desconhecidas. O hash cobre os mesmos bytes decodificados. Sem contexto, histórico de execuções ou OIDs.

## Integração
Ollama usa GET /api/tags e POST /api/chat sem proxy, repetição nem redirecionamento, somente em http://127.0.0.1:11434. Limites de conexão 5 s, chamada 120 s, HTTP 2 MiB e texto 512 KiB. O cancelamento abandona a espera. A tarefa HTTP pode terminar depois. A [FAQ](https://docs.ollama.com/faq) descreve OLLAMA_NO_CLOUD. O cliente não consegue atestar a configuração do servidor e bloqueia o envio automático do bloco de contexto. Um novo provedor exigiria primeiro aprovar extensão de Provider, adaptar o DTO e testar AgentClient.

Regressão de reabertura imediata com descritor duplicado durante criação de processo. O fechamento implícito do original podia manter o bloqueio até o último descritor fechar. Db agora desbloqueia explicitamente ao sair. A segunda instância continua impedida enquanto a primeira vive.

## Ambientes e processos
No destino, a consulta de ferramentas testa arquivos executáveis para a lista fixa SITE_TOOLS. No host usa metadados e permissão de execução. Na caixa usa um trecho fixo de /bin/sh com os nomes passados por argumento. O teste availability_does_not_invoke_the_executable verifica que a consulta deixa um executável sentinela intacto.

Dados em $XDG_DATA_HOME/installapps ou ~/.local/share/installapps. Host usa ID e VERSION_ID de os-release, arquitetura do build, caminhos executáveis em /usr/bin:/bin:/usr/local/bin, marcador OSTree ou Bazzite, /run/.containerenv, /.dockerenv, /run/systemd/container ou variável container. São indícios. S17 lê sob demanda /proc, fabricante DRM, volume HOME e desktop. Fatos datados ficam no SQLite por perfil. Limpar contexto não apaga texto já incorporado.

|Escolha|Condição|Efeito|
|---|---|---|
|Preferir caixa|App de usuário, caixa inicializada compatível|Conferir dependências e recursos na caixa|
|Direto|Escolha explícita, inclusive Flatpak de usuário|Permanece no ambiente atual|
|Perguntar, driver ou integração incerta|Revisar ambiente|Escolha explícita|
|Caixa parada, trocada ou aninhada|Sem rota válida|Bloquear sem mudar destino|

[Distrobox](https://distrobox.it/) compartilha recursos. Para evitar partida implícita pelo [enter](https://distrobox.it/usage/distrobox-enter/), a rota usa podman --remote=false info e ps com label manager=distrobox e exec -i por ID completo. Confere UID, HOME, Bash, /proc e setsid. O supervisor recebe o script por pipe, abre descritor, remove o arquivo, usa setsid e stdin nulo. Outra chamada exec sinaliza cancelamento por arquivo privado e aguarda remoção do diretório. O supervisor controla prazo, TERM e KILL. Perda do runtime pode impedir confirmação. Não testado em caixa real.

Direto usa memfd selado em /proc. A regressão demonstrou que um temporário apenas desvinculado ainda permitia anexar bytes pelo descritor. O kernel agora proíbe escrita e redimensionamento. Cada execução usa Bash com descritor selado, diretório por passo, Bash sem inicialização e stdin nulo. Ambiente PATH, LANG=C.UTF-8, HOME, DISPLAY, WAYLAND_DISPLAY, XDG_RUNTIME_DIR, DBUS_SESSION_BUS_ADDRESS, XDG_DATA_HOME, XDG_CONFIG_HOME, XDG_CACHE_HOME e XAUTHORITY quando presentes. Na caixa, PATH, LANG e HOME. O executor sinaliza o grupo, aguarda até três segundos e força encerramento. Descendentes fora do grupo podem sobreviver. Saída limitada a 256 KiB, fila de 16 blocos e espera limitada por pipes herdados. Não há sandbox ou reversão.

## Jornadas GTK
Cada quadro retém seus widgets durante a navegação interna. Saídas de workers voltam pelo contexto GLib com número de página. Trocar de tela invalida a entrega de tarefas anteriores. A instalação mantém canal separado. A preferência privada last contém o UUID do último perfil em dados XDG.

|Telas|Intenção e diálogos|
|---|---|
|S00, S01|Criar ou reabrir, experimentar sem salvar, acessar grupos e última execução|
|S02, S03|Filtrar, selecionar, editar, salvar, atribuir D01, arquivar D02, acrescentar D03, proteger edição D08|
|S04, S05|Pedido, compartilhamento explícito, conferência, proposta editável, diferenças, versões e restauração D02|
|S06, S07|Selecionar grupos, ordenar fila e membros, excluir D02|
|S08|Manter agente, testar modelo, definir padrão, remover D02|
|S09, S10|Revisar plano, D04 autorizar uma vez, progresso, D05 interromper|
|S11, S12|Resultado, logs, histórico e nova revisão|
|S13, S14|Perfis, D06 nome, D07 exportação, prévia e cópia independente|
|S15, S16|Tema, pré-prompt, tempo e ajuda pesquisável|
|S17|Contexto opcional, detecção D09, edição, apagar D02|

### Organização da interface

A navegação de 208 px inclui a seção ativa e a identificação do sistema e da versão. O perfil fica no cabeçalho. O GtkBox homogêneo de shell.ui divide o restante igualmente após descontar margens de 12 e 20 px e intervalo de 12 px. A célula contextual fica reservada mesmo vazia no desktop. Em 1440 px, ambas medem 594 px. Cada coluna tem rolagem própria. Cada quadro mantém os campos, o disparador e a rolagem de cada painel. Fechar devolve o foco ao botão. Abaixo de 1040 px aparece uma área por vez. Ao encolher com foco no formulário, a área contextual fica montada e oculta até abrir o painel ou ampliar a janela. Abaixo de 860 px o Menu substitui a navegação. As medidas são lógicas. Botões de ação têm largura natural e grupos usam GtkFlowBox. Em S07, Subir, Descer e Retirar ficam numa linha GtkBox para preservar Tab inclusive quando a primeira ação está desabilitada. Na fila de S06 a ação mais longa de remoção fica abaixo. Em S13 o perfil ativo precede as ações de arquivo. Navegação mantém o realce em toda a linha.

|Área|Detalhes sob demanda|
|---|---|
|S01|Gerenciadores e informações do ambiente, com acesso à ajuda|
|S02–S05|A busca e os filtros ficam no centro de S02. A ficha da direita mostra agente, versão, requisitos e verificação. A seleção de lote é independente dos filtros. S03 monta Bash e requisitos à direita. Distribuições e arquiteturas dividem uma linha. Usar ambiente escolhido e Verificar ficam juntos acima de Salvar versão e Revisar instalação. S05 lista o histórico sem ocupar a direita. S05-D mostra uma revisão imutável com Git e SHA-256 no centro, código e diferenças na direita.|
|S06–S07|Ordem, requisitos dos membros e tempo por passo. A fila editável no centro antecipa duplicatas antes do plano.|
|S08|Criação e edição no contexto da lista ou da tela que solicitou o cadastro. Gerenciar agentes abre S08 a partir do editor, mantendo o rascunho. Ao editar ou remover agentes a posição na lista é recalculada pela identidade estável. Instruções do perfil. Modelo e teste de conexão aparecem ao escolher Ollama.|
|S09–S12|Em S09 e S11 o primeiro passo abre no desktop. A lista mantém destino e estado visíveis. Código, hash, diferenças e logs pertencem ao contexto do passo. D04 exige nova marcação para cada plano. S10 usa eventos do núcleo para contar passos, mantém a saída do passo atual e preserva a pausa ao navegar. A barra oferece retorno à execução ou ao resultado. S12 abre a prévia por registro e mantém a busca ao ampliar o resultado.|
|S13–S14 e S17|Criar, renomear, exportar e importar mantêm a lista visível. Antes da abertura de um perfil, a importação usa o formulário central. Em Minha máquina, Computador e sistema reúne os campos locais. Ambiente de execução distingue o sistema atual da caixa preferida do perfil. A partir do editor é possível escolher a classe Distrobox ao salvar a preferência. S17-DETECT mostra fontes no centro e a prévia temporária à direita. Alterar as fontes invalida valores e consultas pendentes.|
|S15–S16|Amostras e prévia por perfil. Categorias de agente e pré-prompt, limite de execução, atalhos e privacidade. Na ajuda local, escolha um artigo à direita ou pesquise também nas dicas dos controles.|

### Atalhos

|Teclas|Efeito|
|---|---|
|Alt+1…7|Início, Scripts, Grupos, Agentes, Histórico, Perfis e arquivos, Preferências|
|Alt+←, Esc|Voltar. Esc prioriza seletor, diálogo ou painel e respeita a proteção de edição.|
|Ctrl+F, Ctrl+,|Buscar na tela atual e abrir Preferências, respectivamente|
|F1, Ctrl+/, Ctrl+?|F1 abre a ajuda pesquisável. Ctrl+/ abre o artigo de atalhos. Ctrl+? continua disponível em ABNT2 e US.|
|F6, Shift+F6|Próxima área visível ou anterior|
|Tab, Shift+Tab|Próximo controle ou anterior|
|Ctrl+N|Criar script no Início ou em Scripts, grupo, agente ou perfil na respectiva lista|
|Ctrl+S|Salvar o formulário atual, incluindo campos de painéis fechados|
|Ctrl+Enter|Revisar seleção, versão do editor ou resultado com scripts ativos. Rascunhos exigem decisão para salvar. Não confirma o plano.|
|Ctrl+Shift+A, Ctrl+Shift+P|Pedir à IA no editor e alternar painel contextual|
|F2|Editar nome no formulário da linha em foco ou renomear perfil|
|F5|Atualizar visão principal, verificar rascunho, atualizar caixas ou recalcular plano, conforme a página|
|Alt+↑, Alt+↓|Mover na fila ou no grupo|
|Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y|Desfazer e refazer pelo GTK. Ctrl+Y depende do componente.|
|Ctrl+A/C/V/X|Selecionar tudo, copiar, colar e recortar pelo GTK|
|Ctrl+Q|Sair com proteção de edição e de instalação ativa|

As GActions de operação ativam os botões sensíveis do quadro atual. A autorização de execução é local ao diálogo D04. Os atalhos de edição permanecem com o GTK. Com foco em um texto multilinha, Ctrl+F abre a busca local. Enter seleciona a próxima ocorrência e reinicia no topo ao chegar ao fim. Esc fecha a busca e retorna ao texto. Nos demais controles Ctrl+F usa o campo de busca da página quando disponível.

### Ensaio de caixa
A jornada GTK `./scripts/test-boxes.sh` usa uma cópia temporária das crates com caminhos de executáveis simulados no construtor de Linux. O binário fica em `target/box-journey`. O simulador exige o comando de criação esperado e registra as chamadas. O teste cobre revisão, cancelamento, tentativa inválida, criação parada, retorno ao rascunho, reabertura, troca para execução direta e a conferência dos dados nos três temas. O fluxo de CI inclui essa jornada separadamente da cobertura.

O teste automático substitui o executável do runtime por fixture que exige ID completo e usuário, responde às sondagens e executa o supervisor localmente com saída e espera inofensivas. Não simula isolamento real. Para ensaio opcional em máquina fora de contêiner, somente com caixa rootless de teste autorizada e já ativa, rode `INSTALLAPPS_TEST_BOX=nome cargo test --locked -p installapps-infra existing_box -- --ignored`. O corpo só imprime ok.

## Acessibilidade e validação
Em S07 e na fila de S06, Alt+↑ e Alt+↓ funcionam com foco em um controle da linha. O teste de regressão reproduziu a ausência de movimento e verifica os títulos numerados antes de confirmar o plano deduplicado. A mudança preserva o foco no item. As paletas possuem teste de luminância relativa sRGB com razão mínima 4,5 para os pares de texto definidos.

O driver compara a largura de quatro letras estreitas e quatro largas em GtkTextView com o CSS do aplicativo. A regressão reproduziu 16 e 60 px, respectivamente, quando a regra global de fonte prevalecia sobre a classe monospace.

Em Scripts, Grupos, Histórico e Ajuda, ao ocultar o cartão da seleção o filtro fecha o detalhe correspondente. A busca mantém o foco e os itens marcados para operações em lote continuam selecionados. Esc em um detalhe visível devolve o foco à ação de origem.

As confirmações D02, D04, D05 e D08 usam uma linha de botões com quebra de texto quando falta espaço. O foco inicial fica na ação que permite voltar. Em D04, os centros de Voltar e Executar agora antes diferiam em 53 px na vertical. O teste mede o alinhamento e o foco dentro de D04, D05 e D08. O GtkBox permite chegar à autorização por Tab mesmo com Executar agora desabilitado.

S04 protege o objetivo, as instruções personalizadas, a resposta manual e as alterações no código proposto. Ao voltar ou ajustar o pedido, D08 considera os textos das etapas que serão fechadas. Descartar essas alterações preserva o rascunho anterior. O diálogo não oferece Salvar nestas etapas. Usar no editor transfere a proposta ao formulário e a gravação da versão continua separada.

O driver usa eventos X11 e observa a árvore AT-SPI. O driver mantém o ID X11 da janela principal por processo para evitar a corrida contra o fechamento de modais. Mede as duas áreas, confirma a ausência de filhos nos contextos vazios e verifica a retenção do rascunho em 640×480. O cenário de prazo usa uma espera descartável interrompida após dez segundos. A área de transferência da sessão isolada recebe o exemplo em UTF-8 para impedir perdas de acento na emulação de teclas. Os testes não acessam o perfil pessoal. Em Xvfb sem gerenciador de janelas o driver devolve a ativação X11 à janela depois dos modais.

## Cobertura
A CI no Ubuntu 24.04 fixa Rust e cargo-llvm-cov, compila a documentação e executa scripts/coverage.sh. A medição usa show-env para instrumentar os pacotes, os testes e o binário executado sob AT-SPI. O relatório agrupa LF e LH de cada arquivo LCOV, com todas as linhas de produção, inclusive a GUI. A tabela report.txt permite conferir a soma global. Ausência de instrumentação ou de execução faz falhar. Metas são 95% no núcleo, 90% em infra e 85% no conjunto. Não há piso isolado no desktop. A CI publica os artefatos mesmo em falha. Para investigar uma falha compare o nome do caso e a árvore AT-SPI exibida com a tela esperada, reproduza o comando localmente e adicione regressão antes da correção.

Regressão S04 → S08. A lista de agentes era construída apenas ao abrir o formulário e ficava desatualizada ao cadastrar sem sair. As listas abertas agora recebem o novo agente e o salvamento lê a seleção no modelo corrente. O teste inline_agent conserva o rascunho na volta.

## Histórico e destino

Cada Run contém um Outcome por passo, inclusive passos pendentes ou ignorados. Outcome.script é o ID do script e Outcome.revision identifica os bytes revisados. A migração 002 roda na transação de abertura após adquirir o bloqueio e antes da recuperação de execuções interrompidas. O banco parte de 001 e avança para user_version 2. A leitura percorre uma execução por vez e a chave primária (perfil, revisão) identifica no máximo uma versão. São conferidos os IDs da execução e do perfil, a associação entre colunas e JSON da versão e a classe de destino. Em caso de ausência ou divergência, o campo script fica ausente no JSON e Id::nil() sinaliza ausência em memória. O domínio proíbe nil como ID de script. O log original permanece disponível. A migração não modifica cabeças, grupos, Git ou o formato portátil.

O worker consulta versions uma vez por script identificado no histórico do perfil. Indexa os nomes da época e números de versão a partir das revisões imutáveis. A execução recém-concluída usa a numeração conferida na revisão. S11 e S12 permitem ler revisões arquivadas. Somente scripts ativos conhecidos voltam à seleção para revisão com as versões atuais.

InstallApps::resolve(profile, destination, selected) verifica o perfil antes de consultar o runtime. Direct requer None. Distrobox exige BoxInfo ativo e igual à entrada atual, inclusive nome, runtime e ID completo. Environment::resolve confere a caixa de novo antes da sondagem interna. A fachada exige que o site corresponda à seleção e que distribuição e arquitetura estejam disponíveis. Não gera plano nem executa o rascunho.

S17 diferencia o sistema do InstallApps e o interior da caixa consultada. S03 consulta a caixa salva no perfil ou o ambiente atual. Campos já preenchidos com valores diferentes exigem confirmação. A geração da página protege contra respostas de outro perfil e o contador da consulta descarta respostas obsoletas mesmo ao voltar ao primeiro destino. A verificação do plano permanece independente.

## Distribuição local

O [guia de instalação](docs/instalacao.md) descreve o pacote Linux, as dependências e a reversão de atualizações. O teste test-install.sh simula colisão e falha após substituição. O modo INSTALLAPPS_PACKAGE do teste GTK abre o binário instalado fora da árvore do projeto, com XDG descartável, e verifica o catálogo após remover os arquivos instalados.

## Regressões e detalhes de implementação

Regressões S17. Ao aceitar uma medição, o evento de edição indicava incorretamente origem manual até reabrir. A linha agora mostra data da medição aceita imediatamente. Alterar ou apagar o contexto pelo menu de perfil podia manter uma conferência anterior em memória. O retorno descarta a seleção e volta à etapa de pedido, mantendo o objetivo. O driver confere a ausência de uma sentinela na nova prévia.

Para reproduzir falha entre Git e SQLite, rode `cargo test --locked -p installapps-infra --test journeys failed_sqlite`. Um gatilho temporário recusa a inserção de versão após o commit local. O teste confere geração, reversão da cópia e o pai Git real do salvamento seguinte.

O teste de arquivos tenta exportar duas vezes para o mesmo caminho e confere a integridade dos bytes. Uma cópia inválida deve permitir recuperação. A sequência usa espera curta e marcador de PID no HOME temporário para verificar encerramento. A simulação de queda inicia instância própria e interrompe o binário durante a espera. Ao reabrir, a execução deve aparecer interrompida, sem retomar. A instância dos testes anteriores encerra normalmente antes desse ensaio para gravar os perfis LLVM, que não são descarregados em SIGKILL.

O despacho GTK usa um pool GLib limitado a quatro workers para leituras e alterações. Os trabalhos enfileirados verificam a geração da página antes de iniciar. Isto limita a criação concorrente de processos ao listar perfis grandes. O indicador de espera acompanha o número de tarefas pendentes na página. Execução e inicialização permanecem independentes.

No organizador, a ordem ocupa a área principal. Selecionar scripts abre a lista de caixas de seleção na direita ou alterna entre áreas em janela compacta. Retirar atualiza a marca mesmo com o painel fechado. Além dos botões, arrastar um membro para outro ponto reposiciona somente IDs que já estão na fila. A regressão da fila de grupos verifica se Remover da seleção desmarca o grupo na lista original. Antes, a fila mudava sem refletir no controle.

A ajuda central fornece nomes, dicas de foco e descrições. Quando GTK identifica o tema HighContrast, a aplicação deixa as cores para o sistema. O driver usa setxkbmap no display isolado para testar Ctrl+? em ABNT2 e US e abre a instância de recuperação com ampliação de 125%.

## Evidência local da alpha.1

Ubuntu 24.04 x86_64 em contêiner, GTK 4.14.5, Git CLI, Rust 1.100.1 e cargo-llvm-cov 0.9.4. A execução local da GUI v0.2 com contratos v1.2 teve 41 testes Rust aprovados e um ensaio optativo com Distrobox real ignorado. Passaram compilação de release, Clippy, rustfmt, Rustdoc, instalação em prefixo temporário e validação do lançador com GIO. O ensaio AT-SPI com Xvfb também passou com o pacote extraído, incluindo reabertura do histórico arquivado e remoção com preservação dos dados. A sessão virtual avisou que DRI3 não estava disponível e registrou avisos transitórios do cache AT-SPI. O driver concluiu com renderização Cairo. A CI remota ainda não foi executada.

|Área|Linhas cobertas / medidas|Cobertura|
|---|---:|---:|
|Core|1213 / 1255|96,65%|
|Infra|1825 / 1984|91,99%|
|Desktop|4051 / 4588|88,30%|
|Workspace|7089 / 7827|90,57%|

A medição é uma execução local, sujeita a variações em caminhos dependentes do ambiente. A [galeria da GUI v0.2](docs/gui-v0.2.md) registra as medidas das colunas e explica como reproduzir as capturas com perfis temporários. Nenhum aplicativo de exemplo foi instalado. O servidor de teste respondeu apenas no loopback e a caixa foi simulada.

### Verificações manuais pendentes

- No Bazzite real, sem iniciar em contêiner, conferir os indicadores de imutabilidade, Flatpak de usuário e Podman rootless. Exercitar somente o printf na caixa já autorizada. Confirmar UID, HOME, gerenciadores e visibilidade da saída. Repetir com a caixa parada e conferir o bloqueio.
- Com leitor de tela e alto contraste, percorrer modais, conferir leitura da posição na fila, estados e retorno do foco. Redimensionar durante a edição, testar ampliação e o arraste físico. O teste automático usa o teclado.
- Em instalação Ollama de teste, confirmar modelo local sem contexto automático. Nunca usar dados pessoais para o diagnóstico.

### Limitações de interface

A restauração de seleção e rolagem não se estende a recargas de catálogo. Alguns controles usam ajuda genérica e erros no rodapé. A inspeção mostra bloqueios e avisos juntos. Conflitos preservam o formulário, sem tela dedicada para comparar e recarregar. A escolha de caixa exige conferência humana de integração e manutenção. Não há atestado de processamento exclusivamente local do Ollama.

### Fronteiras da GUI v0.2

As [capacidades do contrato v1.2](docs/contratos-gui.md) incluem preferência por perfil, vínculo por script, criação parada e coleta temporária no destino. A autorização para criar uma caixa é independente da revisão de instalação. O núcleo consome o plano mesmo em caso de digest incorreto ou cancelamento e revalida as condições antes do efeito. O digest cobre a serialização JSON do plano com o próprio campo vazio.
