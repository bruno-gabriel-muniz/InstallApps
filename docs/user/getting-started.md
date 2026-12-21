# Primeiros passos

Se você quer instalar algo agora, comece por [Explorar](#explorar-aplicativos). Para uma instalação sob medida, veja [como pedir ajuda à IA](#como-pedir-ajuda-à-ia). Se prefere aprender sem mexer no sistema, siga o exemplo abaixo. Ele só escreve uma mensagem e funciona sem rede.

## Criar um perfil

1. Depois de [instalar](installation.md), abra **InstallApps** pelo menu ou execute `~/.local/bin/installapps` no terminal do sistema principal.
2. Em **Nome do perfil**, digite `Teste` e clique em **Criar perfil**. Se já houver um perfil aberto, use **Perfis e arquivos → Criar perfil**.
3. Confira o sistema indicado em **Início**. Um perfil separa scripts, grupos e preferências. Os comandos ainda têm as permissões da sua conta de usuário.

## Salvar o primeiro script

1. Abra **Scripts → Novo script** (ou **Alt+2**, depois **Ctrl+N**). Em **Nome**, escreva `Exemplo`. Deixe **Sem agente**.
2. Em **Destino de execução**, escolha **Ambiente atual**. O comando vai rodar onde o próprio InstallApps está aberto.
3. Abra **Editor Bash** se o painel estiver fechado. Em **Escrever código Bash**, cole só esta linha.

   ```bash
   printf '%s\n' 'Exemplo concluído'
   ```

4. Deixe os requisitos vazios para este exemplo. Use **Validar script** para inspecionar a sintaxe e os requisitos. Leia o código antes de autorizar sua execução.
5. Clique em **Salvar versão** ou pressione **Ctrl+S**. A versão fica na biblioteca. A execução exige uma revisão separada.

No editor, **Voltar** fica no topo. **Salvar versão** permanece ao pé do formulário e **Revisar instalação** ao pé do código, mesmo ao rolar. Se houver alterações, confirme o salvamento para revisar a nova versão. Ao editar um item salvo, **Arquivar…** pede confirmação e conserva o histórico.

Os números à esquerda do código acompanham as linhas do script e ficam fora do texto copiado. **Quebra visual** permite ler linhas longas sem alterar o conteúdo. Se apenas essa opção mudar, **Ctrl+Enter** ainda abre a revisão da versão salva sem pedir outra gravação.

Em uma janela estreita, **Ctrl+Shift+P** alterna entre o formulário e o painel de código. **F1** abre a ajuda. Veja também a [lista de atalhos](../development/interfaces.md#atalhos).

## Revisar e executar

1. Na lista **Scripts**, deixe marcado apenas **Exemplo**. Escolha **Revisar instalação** ou pressione **Ctrl+Enter**.
2. Confira se há só um passo. Em **Ver passo**, compare o destino, a versão e o código integral com o que você salvou. Se algo estiver diferente, volte ao editor.
3. Clique em **Confirmar instalação…**. Se reconhecer o comando, marque **Revisei os scripts e autorizo esta execução** e selecione **Confirmar instalação**. Cada plano pede sua própria confirmação.
4. Em **Resultado**, procure `Exemplo concluído` na saída. Em **Histórico → Abrir execução**, você pode consultar o registro outra vez, mesmo se arquivar o script.

**Cuidado com outros scripts.** O Bash pode acessar seus arquivos e a rede. Interromper uma execução pode deixar alterações parciais. O InstallApps não desfaz essas alterações.

## Explorar aplicativos

1. Abra **Explorar** (**Alt+8**) e procure o aplicativo que você quer usar. Por exemplo, busque `Visual Studio Code` se quer editar código e abrir o terminal integrado. O catálogo local e a biblioteca do perfil podem aparecer juntos nos resultados.
2. Abra a ficha e confira se o resultado atende ao seu uso. Para um Flatpak, compare o ID e o link do pacote com a documentação do projeto e confira o remoto. Prefira uma publicação indicada pelo próprio projeto. Um pacote comunitário pode ter outro mantenedor.
3. Em **Como deseja instalar?**, selecione **Flatpak de usuário** quando houver uma opção compatível e clique em **Preparar instalação**. O rascunho abre no **Ambiente atual**. Para instalar no Bazzite, abra o InstallApps no próprio Bazzite.
4. Confira o remoto, o ID e o código no editor. Salve a versão, clique em **Revisar instalação** e autorize quando o plano mostrar o código e o destino esperados. Para uma instalação que exige adaptação, escolha **Pedir à IA**. Para escrever os comandos, escolha **Escrever um script**.
5. Abra o aplicativo instalado e experimente o uso que motivou a instalação. Se houver falha no script, [investigue a saída e prepare uma correção](#se-algo-der-errado). Guarde a versão que funcionou para [usar novamente](#reutilizar-o-trabalho).

**Atualizar catálogo** consulta os remotos Flatpak de usuário elegíveis e renova os resultados da busca. A biblioteca continua disponível se faltar o catálogo. Veja [como investigar a origem do problema](troubleshooting.md#o-catálogo-flatpak-está-indisponível).

Se o resultado for um script salvo, **Script da biblioteca** abre a revisão de instalação e **Gerenciar script** abre a ficha da versão. Para começar com um nome que ainda não existe na lista, use **Criar a partir da pesquisa**.

Use **Ctrl+F** para voltar à busca, as setas para navegar e **Enter** para abrir o item. **Esc** fecha a ficha antes de limpar a consulta. Em uma janela estreita, a ficha ocupa o lugar dos resultados.

## Operações dos novos scripts

- **Revisar instalação** abre o plano de uma versão salva. O passo mostra o comando, os argumentos e o destino. A instalação tradicional roda sem argumentos. Uma versão com operações padronizadas e conferidas usa `--install` na revisão individual. Grupos e lotes rodam a instalação sem argumentos.
- **Remover** abre o fluxo de revisão de remoção de um script selecionado. Para prosseguir, a revisão precisa ter a remoção declarada e conferida. O script permanece na biblioteca. **Arquivar** retira o script da biblioteca ativa e dos grupos, preservando o histórico e a instalação.
- **Verificar instalação** fica em **Compatibilidade**, na ficha **Gerenciar script**. Quando a revisão tem essa operação conferida, ela abre um plano para executar `--check` no destino. **Validar script**, no editor, faz uma análise estática do código e dos requisitos. O histórico registra execuções passadas. Para saber o estado atual, use a verificação quando disponível.

No editor, **O que este script deve fazer?** oferece **Só instalar** ou **Multifuncional · instalação e remoção**. No modo multifuncional, **Protocolo e declaração da revisão** oferece as opções de **Verificação com --check** e **Desinstalação com --uninstall**. Marque apenas o que o Bash implementa. Ao pedir ajuda à IA, as mesmas escolhas aparecem no pedido e as opções ficam em **Detalhes do protocolo**. O pedido multifuncional também solicita ajuda com `--help`. Um novo script começa com as opções de verificação e remoção marcadas. Confira se elas fazem sentido para o seu caso.

1. Salve a versão. A escolha feita no rascunho orienta o pedido e a declaração.
2. Use **Declarar capacidades** para registrar as operações daquela revisão salva.
3. Abra **Conferir capacidades** e leia o Bash integral com os argumentos indicados. Confirme a declaração se o código respeitar as operações. Alterar a declaração exige nova conferência. Cada execução também pede autorização própria.

O rascunho Flatpak gerado pelo InstallApps prevê instalação, verificação e remoção de usuário para a referência escolhida. A remoção preserva instalações anteriores e dados pessoais. Ela exige o registro privado da implantação feita pelo script, em `$XDG_STATE_HOME/installapps-flatpak-v1` (por padrão `~/.local/state/installapps-flatpak-v1`). Ela para se a implantação já não corresponder ao registro ou se o Flatpak puder limpar automaticamente runtimes de usuário em fim de vida.

## Navegar pela biblioteca

Em **Scripts**, combine a busca com os filtros de agente e compatibilidade. Se o item aberto sair da lista, o detalhe fecha. Os itens marcados para o lote continuam selecionados mesmo após **Limpar busca e filtros**. Confira a contagem antes de revisar.

Em código, solicitações e logs, **Ctrl+F** busca no texto, **Enter** avança e **Esc** retorna à seleção. Durante a execução, pausar a rolagem permite ler a saída sem interromper o processo. Use a barra superior para voltar à execução se mudar de tela.

Em **Preferências**, use as setas para experimentar Grafite, Papel ou Oceano. **Cancelar alterações** restaura o tema do perfil e **Salvar preferências** guarda sua escolha.

## Reutilizar o trabalho

- **Versões** — Altere a mensagem e salve de novo. Em **Detalhes do script → Versões**, compare as revisões. Restaurar abre uma cópia editável. Salvar cria uma revisão tradicional e mantém as anteriores. Para oferecer operações adicionais na revisão restaurada, declare e confira as capacidades novamente.
- **Grupos** — Crie um grupo **Desenvolvimento** para reunir, por exemplo, um editor, um terminal e as ferramentas do projeto. Em **Scripts**, marque os scripts que você já testou e use **Adicionar a grupo**. Em **Grupos**, ajuste a ordem com **Editar ordem** e **Alt+↑** ou **Alt+↓**. Selecione um ou mais grupos e use **Revisar instalação** para conferir toda a fila e os destinos antes de autorizar. Se o mesmo script aparecer em dois grupos, vale a primeira ocorrência.
- **Perfis e arquivos** — Use **Exportar perfil ativo** e um nome novo terminado em `.installapps.json`. Na outra máquina, use **Importar**, confira a origem e o hash e escolha **Importar como novo perfil**. Revise os comandos antes de executá-los. O hash ajuda a detectar mudanças nos dados, mas não identifica o autor.

A cópia é texto sem criptografia e pode incluir segredos escritos no código ou nos campos livres. Ela leva versões e grupos, deixando de fora os logs de execução, o contexto local e os vínculos de caixas. Configure novamente o destino na máquina de chegada. Declarações importadas ficam aguardando conferência local nos detalhes dos scripts. Não há sincronização automática.

## Escolher onde executar

**Ambiente atual** acompanha o aplicativo. Se você abriu o InstallApps dentro de uma caixa de desenvolvimento, este é o ambiente atual. Se abrir a instalação nativa no Bazzite, o mesmo destino passa a apontar para o sistema principal. Revise os comandos ao mudar de ambiente.

**Distrobox** permite trabalhar com ferramentas de outra distribuição dentro de um contêiner, também chamado de caixa. Use o InstallApps no sistema principal, fora de contêiner, e confira os [requisitos de execução e criação](installation.md#dados-e-destinos). Ela ajuda a separar dependências. Por exemplo, uma ferramenta de linha de comando pode usar os pacotes do Ubuntu dentro da caixa, enquanto seus aplicativos Flatpak continuam no Bazzite. A caixa pode compartilhar a pasta pessoal e outros recursos do sistema. Revise o script com esse acesso em mente.

- Para usar uma caixa existente, abra **Minha máquina → Buscar caixas locais**, escolha a preferida e salve a preferência. Ela atende aos scripts com destino Distrobox sem vínculo individual.
- Para fixar uma caixa em um script, use **Escolher caixa exclusiva** no editor. **Usar preferida** remove o vínculo ao salvar. Alterar apenas o vínculo mantém a versão do código.
- Para criar uma caixa, abra **Criar caixa…** no editor com destino Distrobox ou em **Minha máquina**. Dê um nome e procure uma distribuição por nome e versão, por exemplo `Ubuntu 24.04`. Confira a origem e use **Informações avançadas** para copiar a referência.

O seletor oferece Ubuntu 24.04 e 22.04, Ubuntu Toolbox 24.04 e Debian Toolbox 13 e 12. Escolha a distribuição e a versão e selecione **Verificar imagem**. A consulta verifica metadados para a arquitetura local. Use **Informações avançadas** para conferir a referência e o digest. Você pode cancelar a consulta ou selecionar outra imagem.

Se já tiver o digest publicado pelo fornecedor para sua arquitetura, use **Inserir referência manual** e informe `registro/repositório@sha256:` seguido dos 64 dígitos hexadecimais minúsculos. Em **Revisar criação**, confira a referência fixada pelo digest, o download, o espaço e os compartilhamentos. A criação só ocorre após autorização explícita. **Usar no rascunho** ainda exige salvar.

Em **F1**, abra **Buscar distribuição e versão** para consultar a verificação e a entrada manual.

A caixa nova fica parada. No terminal do sistema principal, entre nela com `distrobox enter NOME_DA_CAIXA` e mantenha-a ativa para verificar e executar. O InstallApps não inicia caixas nem exporta atalhos de aplicativos. Para um aplicativo gráfico, confira a integração e a abertura pelo menu separadamente. [Comando distrobox enter](https://distrobox.it/usage/distrobox-enter/)

Use **Usar ambiente escolhido** no editor para conferir a distribuição e a arquitetura. Em caso de falha, veja o [diagnóstico](troubleshooting.md).

## Como pedir ajuda à IA

Em **Agentes**, cadastre o chat que vai usar. No editor, abra **Pedir à IA**. Você pode começar com “Instale” e explicar como vai saber se deu certo.

> Instale um cliente de YouTube no Bazzite para usar na TV. Quero abrir em tela cheia, escolher vídeos, pausar e voltar usando apenas o controle, sem mouse nem teclado. Dê preferência a um Flatpak de usuário. Se a navegação com controle depender de configuração adicional, explique o que falta antes de gerar o script.

Antes de aceitar uma sugestão, confira qual cliente a IA escolheu. Depois de instalar, teste a navegação com o controle. Um script concluído com sucesso só informa o resultado dos comandos.

Se estiver usando uma caixa, informe o destino de forma precisa. Por exemplo, “Instalar o editor na Distrobox Ubuntu 24.04. Verificar primeiro se as ferramentas de que ele precisa estão disponíveis dentro da caixa.” Separar as dependências pode facilitar o diagnóstico. Uma ferramenta instalada no Bazzite pode faltar dentro da caixa.

Se quiser remover o aplicativo mais tarde com o mesmo script, escolha **Multifuncional · instalação e remoção** no pedido. Depois, [declare e confira as operações na versão salva](#operações-dos-novos-scripts).

### Se a IA sugerir um projeto no Git

1. Comece pelo site ou pela documentação oficial do aplicativo e siga o link para o repositório. Confira a organização ou conta mantenedora. Um nome parecido pode indicar uma cópia mantida por terceiros.
2. Confira qual release e qual arquivo o script baixa. Quando o projeto oferecer assinatura ou uma soma publicada por um canal que você já confia, compare antes de executar. Confira a autoria pelo canal oficial. O nome da tag e a soma distribuída junto do arquivo são insuficientes para isso.
3. Abra o código indicado e confira o que o script baixa, executa e modifica. Se a origem ficar incerta, peça a referência ou procure outra fonte. As indicações da IA precisam dessa conferência.

### Se algo der errado

1. Em **Resultado** ou em **Histórico → Abrir execução**, abra o passo que falhou. Confira a operação, o destino e as mudanças já feitas.
2. Use **Pedir correção à IA**, disponível para falhas ou estouro de tempo. Em **Saída registrada**, selecione só as linhas necessárias e clique em **Usar trecho selecionado**. Você também pode digitar o trecho. Edite **Trecho do erro para compartilhar**, retire segredos e caminhos pessoais e mantenha o texto em até 3.000 bytes.
3. Clique em **Vincular revisão e preparar pedido**. O InstallApps tenta usar a revisão que produziu a saída. Se precisar escolhê-la, confira o script e a versão. Por exemplo, acrescente ao pedido “O download parou com `curl: command not found` na caixa Ubuntu 24.04. Confira a dependência e preserve os arquivos já criados.”
4. [Confira o pedido completo](#agentes-e-privacidade), compare a proposta com o código antes de usar no editor e salve uma nova versão. Revise e autorize um novo plano. Se resolver o problema, mantenha essa versão para o próximo uso.

## Agentes e privacidade

Em **Minha máquina**, o **Nível técnico** descreve sua familiaridade. Se você salvar o contexto com **Salvar neste computador**, ele fica neste perfil e só entra no pedido se você o selecionar. O cadastro é opcional. Você pode digitar informações ou escolher categorias em **Detectar neste computador**. Compare a prévia com os valores atuais e aplique ao formulário antes de salvar. A detecção é local. Apagar o contexto remove também as preferências de caixa e os vínculos individuais. Textos já incorporados a versões ou copiados anteriormente permanecem.

Ao abrir **Pedir à IA**, confira o que vai sair do aplicativo.

1. **Pedido** — Escreva o objetivo e escolha o destino. Escolha **Nível da resposta** (**Resumida**, **Guiada** ou **Técnica**) conforme o detalhe que você quer receber. O padrão é **Guiada**. O nível da resposta, a escolha do destino no pedido, o uso e a edição do pré-prompt nessa tela valem só para esse pedido. Se você usar a proposta, o destino vai para o rascunho e pode ser salvo com ele. O protocolo escolhido fica também no rascunho. O pedido pode incluir o objetivo, o pré-prompt e o Bash da versão de base.
2. **Compartilhamento** — A seleção começa vazia. Você decide se inclui sistema, arquitetura, hardware, espaço livre, ambiente gráfico, gerenciadores, preferências, experiência e destino. Distribuição, versão, arquitetura, gerenciadores e ferramentas do ambiente de instalação são consultados para esse pedido. A seleção de compartilhamento também é temporária. O nome da caixa fica no computador. Para omitir esses campos, escolha **Continuar sem dados**. Desligar o pré-prompt também exclui os campos automáticos.
3. **Conferência** — Leia o texto integral, inclusive o código e o objetivo, antes de copiar ou enviar. Retire dados pessoais e segredos. Se mudar o destino ou os dados, confira a nova prévia.
4. **Proposta** — Compare as diferenças e edite o código. **Usar no editor** transfere a proposta e o destino para o rascunho. Salvar e executar continuam sendo decisões separadas.

Se precisar de outro agente, use **Cadastrar agente** no pedido ou **Gerenciar agentes** no editor. Perfis novos recebem o pré-prompt padrão atualizado. Perfis existentes conservam o texto salvo.

No modo **Manual**, a cópia pode ficar no histórico da área de transferência e o serviço em que você colar o texto aplicará suas próprias regras. No modo **Ollama**, o aplicativo se conecta a `127.0.0.1:11434` e exige o nome exato de um modelo já instalado. Não baixa modelos. A conexão local não comprova processamento offline. O envio automático recusa o bloco de dados selecionados. Refaça o pedido sem esses dados.

[Voltar à documentação](../README.md)
