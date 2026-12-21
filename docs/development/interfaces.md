# Interface GTK

Para acompanhar o que acontece ao clicar em um botão, identifique a tela, veja o que acontece ao cancelar e confira para onde volta o foco. Para aprender a usar o aplicativo, comece pelos [primeiros passos](../user/getting-started.md).

A GUI v0.4 integra o [ciclo de vida v1.4](contracts-v1.4.md) às [ações persistentes da v0.3](../prompts/gui-v0.3/CODEX.md). Os códigos S identificam telas e os códigos D identificam diálogos. Consulte as [medidas e capturas](gallery.md) e a [integração com os contratos](contracts.md).

## Jornadas GTK

Cada quadro retém seus widgets durante a navegação interna. Saídas de workers voltam pelo contexto GLib com número de página. Trocar de tela invalida a entrega de tarefas anteriores. A execução mantém canal separado. A preferência privada last contém o UUID do último perfil em dados XDG.

|Telas|Intenção e diálogos|
|---|---|
|S00, S01|Criar ou reabrir, experimentar sem salvar, acessar grupos e última execução|
|Explorar|Pesquisa local por nome, descrição e ID. Escolha explícita da revisão, de S03 ou de S04.|
|S02, S03|Filtrar, selecionar, editar, salvar, atribuir D01, arquivar D02, acrescentar D03, proteger edição D08|
|S04, S05|Pedido, compartilhamento explícito, conferência, proposta editável, diferenças, versões e restauração D02|
|S06, S07|Selecionar grupos, ordenar fila e membros, excluir D02|
|S08|Manter agente, testar modelo, definir padrão, remover D02|
|S09, S10|Revisar plano, D04 autorizar uma vez, progresso, D05 interromper|
|S11, S12|Resultado, logs, histórico e pedido de correção por passo com falha ou tempo esgotado|
|S13, S14|Perfis, D06 nome, D07 exportação, prévia e cópia independente|
|S15, S16|Tema, pré-prompt, tempo e ajuda pesquisável|
|S17|Contexto opcional, detecção D09, edição, apagar D02|
|S18|Conferir a criação da caixa e autorizar em D11|

O despacho GTK usa um pool GLib limitado a quatro workers para leituras e alterações. Os trabalhos enfileirados verificam a geração da página antes de iniciar. Isto limita a criação concorrente de processos ao listar perfis grandes. O indicador de espera acompanha o número de tarefas pendentes na página. Execução e inicialização permanecem independentes.

## Organização da interface

A navegação de 208 px inclui a seção ativa e a identificação do sistema e da versão. O perfil fica no cabeçalho. O GtkBox homogêneo de shell.ui divide o restante igualmente após descontar margens de 12 e 20 px e intervalo de 12 px. A célula contextual fica reservada mesmo vazia no desktop. Em 1440 px, ambas medem 594 px. Em cada coluna e nos diálogos, `workspace::Page` coloca o cabeçalho e as ações fora do GtkScrolledWindow expansível. Voltar ou Fechar fica no topo. A barra inferior só aparece nos quadros com ações. O conteúdo tem margens laterais de 24 px e rolagem própria. Cada quadro mantém os campos, o disparador e a rolagem de cada painel. Fechar devolve o foco ao botão. Abaixo de 1040 px aparece uma área por vez. Ao encolher com foco no formulário, a área contextual fica montada e oculta até abrir o painel ou ampliar a janela. Abaixo de 860 px o Menu substitui a navegação. As medidas são lógicas. Botões de ação têm largura natural e grupos usam GtkFlowBox. Em S07, Subir, Descer e Retirar ficam numa linha GtkBox para preservar Tab inclusive quando a primeira ação está desabilitada. Na fila de S06 a ação mais longa de remoção fica abaixo. Em S13 o perfil ativo precede as ações de arquivo. Navegação mantém o realce em toda a linha.

|Área|Detalhes sob demanda|
|---|---|
|Explorar|Busca incremental por igualdade, prefixo, trecho e termos no catálogo local e na biblioteca do perfil. A ficha mostra métodos da seleção. A atualização é explícita, com estados, idade dos metadados e cancelamento. O preparo Flatpak abre S03 em modo editável no ambiente atual. Ctrl+F foca a busca, ↑ e ↓ movem o foco, Enter abre a ficha e Esc fecha a ficha antes de limpar.|
|S01|Gerenciadores e informações do ambiente, com acesso à ajuda|
|S02–S05|A busca e os filtros ficam no centro de S02. A ficha da direita mostra agente, versão, requisitos, validação e operação individual. A seleção de lote é independente dos filtros. Em S03, o destino, Usar ambiente escolhido, Validar script e os três requisitos empilhados ficam à esquerda. Salvar versão e Arquivar ficam na base, com Arquivar somente nas versões existentes. O Editor Bash reúne pedido à IA, desfazer, refazer e revisão à direita. D08 protege alterações antes de D02. Revisar uma edição pendente exige confirmar o salvamento primeiro. S05 lista o histórico sem ocupar a direita. S05-D mostra uma revisão imutável com Git e SHA-256 no centro, código e diferenças na direita.|
|S06–S07|Ordem, requisitos dos membros e tempo por passo. A fila editável no centro antecipa duplicatas antes do plano.|
|S08|Criação e edição no contexto da lista ou da tela que solicitou o cadastro. Gerenciar agentes abre S08 a partir do editor, mantendo o rascunho. Ao editar ou remover agentes a posição na lista é recalculada pela identidade estável. Instruções do perfil. Modelo e teste de conexão aparecem ao escolher Ollama.|
|S09–S12|Em S09 e S11 o primeiro passo abre no desktop. A revisão vem identificada como instalação, verificação ou desinstalação. Cada passo mostra operação, argumentos efetivos e revisão, inclusive a indicação Sem argumentos. A lista mantém destino e estado visíveis. Código, hash, diferenças e logs pertencem ao contexto do passo. D04 exige nova marcação para cada plano. A desinstalação destaca aplicativo e destino e começa com foco em Cancelar. S10 usa eventos do núcleo para contar passos, mantém a saída do passo atual e preserva a pausa ao navegar. A barra oferece retorno à execução ou ao resultado. S12 abre a prévia por registro e mantém busca e filtros de estado e operação ao ampliar o resultado.|
|S13–S14 e S17|Criar, renomear, exportar e importar mantêm a lista visível. Antes da abertura de um perfil, a importação usa o formulário central. Em Minha máquina, Computador e sistema reúne os campos locais. Ambiente de execução distingue o sistema atual da caixa preferida do perfil. A partir do editor é possível escolher a classe Distrobox ao salvar a preferência. S17-DETECT mostra fontes no centro e a prévia temporária à direita. Alterar as fontes invalida valores e consultas pendentes.|
|S15–S16|Amostras e prévia por perfil. Categorias de agente e pré-prompt, limite de execução, atalhos e privacidade. Na ajuda local, escolha um artigo à direita ou pesquise também nas dicas dos controles.|

Em Explorar e no seletor de distribuições, Esc fecha primeiro a ficha selecionada, inclusive quando a janela compacta a oculta. A consulta permanece e o foco retorna ao resultado. Com a ficha fechada, Esc pode limpar a consulta.

No organizador, a ordem ocupa a área principal. Selecionar scripts abre a lista de caixas de seleção na direita ou alterna entre áreas em janela compacta. Retirar atualiza a marca mesmo com o painel fechado. Além dos botões, arrastar um membro para outro ponto reposiciona somente IDs que já estão na fila. A regressão da fila de grupos verifica se Remover da seleção desmarca o grupo na lista original. Antes, a fila mudava sem refletir no controle.

### Biblioteca, Explorar e editor

Em Explorar, os dados técnicos ficam em uma seção recolhível. **Gerenciar
script** abre os detalhes da revisão salva e permite retornar à pesquisa
com o filtro e o foco preservados. A indisponibilidade do catálogo
Flatpak não impede pesquisar a biblioteca nem criar um rascunho.

No editor Bash, **Protocolo e declaração da revisão**, **Compatibilidade e requisitos**,
**Configurações de IA** e **Informações técnicas** podem ser abertas
conforme a tarefa. A validação expande os requisitos quando encontra um
bloqueio de compatibilidade. A biblioteca mostra as operações indisponíveis
com o motivo. Declarar suporte e conferir a revisão salva são passos
distintos e seguem o contrato v1.4.

## Estado e confirmação

S02 consulta `capabilities` pelo script e revisão exibidos. **Revisar instalação** e **Remover** são as ações principais da biblioteca. A ficha **Gerenciar script** inclui **Verificar instalação** em **Compatibilidade**. Verificar e remover só abrem plano com a capacidade declarada e conferida. Quando indisponíveis, a tela indica o motivo e orienta para declarar ou conferir a revisão. Um pedido individual envia `OperationRequest` a `plan_operation`. Grupos e seleção de lote conservam `plan`, com instalação sem argumentos. S09 recalcula com o mesmo pedido, inclusive a revisão esperada e a operação, e desabilita a autorização anterior durante a consulta.

Em S03, **Só instalar** e **Multifuncional · instalação e remoção** preparam o protocolo no rascunho. S04 compartilha essa escolha e as opções de operação com o editor. **Nível da resposta** e as alterações do pré-prompt no pedido são temporários. O **Nível técnico** é parte do contexto local e entra no texto somente por seleção explícita. Salvar, declarar e confirmar são ações separadas. As duas gravações de capacidades adotam a geração do Snapshot devolvido. A conferência mostra revisão, SHA-256, argumentos declarados e Bash integral. Alterar a declaração revoga a confirmação local. Importações mantêm declarações pendentes e apontam para a biblioteca. Uma revisão restaurada começa como tradicional. A conferência da declaração habilita a seleção da operação. Autorizar a execução exige um plano próprio e consentimento de uso único.

Em Explorar e S18, a seleção pertence ao quadro. Ao editar a consulta ou mudar os filtros, `Ui::clear_selection` desmonta a ficha inclusive se a coluna estiver oculta pelo modo compacto. O foco permanece no controle em edição. Fechar explicitamente a ficha devolve o foco ao item.

S18 abre pelo editor ou por Minha máquina. A busca local em `creation::IMAGES` filtra nome, versão, origem e referência. A consulta explícita a `verify_image` fixa a imagem para a arquitetura local. A revisão encaminha `VerifiedImage.pinned` a `plan_box`. Mudanças na seleção invalidam consultas e prévias. As referências e os digests aparecem em Informações avançadas. Selecionar outra imagem troca a ficha e editar a busca fecha os detalhes. A entrada manual compartilha o nome da caixa e exige digest. Fechar esse formulário volta ao seletor. Ao concluir a criação, o retorno atravessa os dois quadros até a origem.

As referências abaixo aparecem na [lista de compatibilidade do Distrobox](https://distrobox.it/compatibility/#containers-distros). A procedência documental não confirma disponibilidade, digest ou arquitetura em tempo de execução.

| Categoria | Tags | Publicação |
|---|---|---|
| Imagem da distribuição | `docker.io/library/ubuntu:24.04` e `:22.04` | [Canonical no Docker Hub](https://hub.docker.com/_/ubuntu) |
| Variante para contêineres | `quay.io/toolbx/ubuntu-toolbox:24.04` | [Toolbx para Ubuntu 24.04](https://github.com/containers/toolbox/blob/main/images/ubuntu/24.04/Containerfile) |
| Comunidade | `quay.io/toolbx-images/debian-toolbox:13` e `:12` | [Imagens comunitárias do projeto toolbx-images](https://github.com/toolbx-images/images#debian) |

D11 mantém o foco inicial em Cancelar. O fechamento revoga a prévia. O botão de criação consome a aprovação antes do worker e bloqueia repetições. Ao voltar, o editor recebe apenas a seleção temporária. Minha máquina pode atualizar a lista sem alterar a preferência.

S04-B começa sem dados marcados e fica entre o pedido e a conferência mesmo com o pré-prompt desligado. Voltar preserva a seleção e editar instruções ou trocar agente ou destino a limpa. O retorno de compose só abre a conferência se os campos ainda coincidirem. A conferência identifica o pré-prompt e os valores selecionados. Antes de copiar ou enviar, o worker recompõe o pedido e confere a igualdade do Prompt e do ExecutionSite com a prévia. Alterações exigem nova revisão. A proposta editada conserva o código recebido como referência de autoria mista. S03 recalcula a autoria exibida com a mesma regra usada ao salvar, inclusive após desfazer uma edição. O pré-prompt revisado é usado em perfis novos e ao restaurar o original. O pedido contém pré-prompt opcional, dados marcados delimitados, objetivo, Bash base se houver e formato. Sem pré-prompt os fatos são ignorados. O modo automático recusa pedidos com o bloco de dados. Perguntas e texto puro permanecem como explicação até classificação humana.

Quando um passo falha ou estoura o tempo, **Pedir correção à IA** abre a saída e um campo editável para um trecho de até 3.000 bytes. A busca tenta vincular o script e a revisão do resultado. Se o vínculo falhar, o usuário escolhe a base. O pedido segue pela mesma conferência de compartilhamento. **Usar no editor** transfere a proposta ao rascunho.

## Atalhos

|Teclas|Efeito|
|---|---|
|Alt+1…7|Início, Scripts, Grupos, Agentes, Histórico, Perfis e arquivos, Preferências|
|Alt+8|Explorar. A nova seção fica entre Início e Scripts e conserva os atalhos das sete seções anteriores.|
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
|F5|Atualizar visão principal, validar rascunho, atualizar caixas ou recalcular plano, conforme a página|
|Alt+↑, Alt+↓|Mover na fila ou no grupo|
|Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y|Desfazer e refazer pelo GTK. Ctrl+Y depende do componente.|
|Ctrl+A/C/V/X|Selecionar tudo, copiar, colar e recortar pelo GTK|
|Ctrl+Q|Sair com proteção de edição e de instalação ativa|

As GActions de operação ativam os botões sensíveis do quadro atual. A autorização de execução é local ao diálogo D04. Os atalhos de edição permanecem com o GTK. Com foco em um texto multilinha, Ctrl+F abre a busca local. Enter seleciona a próxima ocorrência e reinicia no topo ao chegar ao fim. Esc fecha a busca e retorna ao texto. Nos demais controles Ctrl+F usa o campo de busca da página quando disponível.

## Limitações de interface

A restauração de seleção e rolagem não se estende a recargas de catálogo. Alguns controles usam ajuda genérica e erros no rodapé. A inspeção mostra bloqueios e avisos juntos. Conflitos preservam o formulário, sem tela dedicada para comparar e recarregar. A escolha de caixa exige conferência humana de integração e manutenção. Não há atestado de processamento exclusivamente local do Ollama.

[Índice da documentação](../README.md)
