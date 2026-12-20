# Primeiros passos

Vamos salvar uma versão, conferir o comando que será executado e encontrar a saída no histórico. O exemplo só imprime uma mensagem. Você pode fazer todo o percurso sem IA, Distrobox ou acesso à rede.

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

1. Na lista **Scripts**, deixe marcado apenas **Exemplo**. Escolha **Revisar operação** ou pressione **Ctrl+Enter**.
2. Confira se há só um passo. Em **Ver passo**, compare o destino, a versão e o código integral com o que você salvou. Se algo estiver diferente, volte ao editor.
3. Clique em **Confirmar instalação…**. Se reconhecer o comando, marque **Revisei os scripts e autorizo esta execução** e selecione **Confirmar instalação**. Cada plano pede sua própria confirmação.
4. Em **Resultado**, procure `Exemplo concluído` na saída. Em **Histórico → Abrir execução**, você pode consultar o registro outra vez, mesmo se arquivar o script.

**Cuidado com outros scripts.** O Bash pode acessar seus arquivos e a rede. Interromper uma execução pode deixar alterações parciais. O InstallApps não desfaz essas alterações.

## Explorar aplicativos

Abra **Explorar** com **Alt+8**. Digite parte do nome, descrição ou ID para buscar no catálogo Flatpak local e na biblioteca do perfil. A busca é incremental, funciona sem rede e ignora acentos. Use os filtros de origem e disponibilidade. A lista distingue aplicativos encontrados, alternativas e scripts da biblioteca. Com **Ctrl+F**, volte à busca. Use as setas e **Enter** para abrir os detalhes. **Esc** fecha a ficha e depois limpa a pesquisa.

**Atualizar catálogo** consulta os remotos Flatpak de usuário elegíveis. Você pode cancelar a consulta e tentar novamente. A tela mostra a idade dos metadados e indica quando estão desatualizados. Se a atualização estiver indisponível, use o índice local que ainda estiver válido. A busca na biblioteca continua disponível mesmo sem Flatpak ou metadados.

Em janela estreita, a ficha ocupa o lugar dos resultados. Use **Esc** para voltar ao item selecionado. Mudar a busca ou os filtros fecha a ficha anterior.

Em **Como deseja instalar?**, escolha um método e clique em **Preparar instalação**.

- **Flatpak de usuário** confere o remoto e a referência do pacote e abre um rascunho Bash editável para o **Ambiente atual**. A configuração do remoto pode mudar após o preparo. Confira-a na revisão antes de autorizar. Salvar e executar são ações independentes.
- **Script da biblioteca** abre a revisão da versão salva do script selecionado.
- **Escrever um script** abre um rascunho com o nome preenchido.
- **Pedir à IA** abre um objetivo editável. Você escolhe o agente e os dados que deseja compartilhar.

Use **Criar a partir da pesquisa** para iniciar um rascunho livre.

Em **F1**, abra **Buscar aplicativos** e siga **Leia também · Preparar instalação** para consultar os métodos.

## Operações dos novos scripts

**Validar script** examina sintaxe e requisitos com a análise estática do editor. **Verificar instalação** executa Bash no destino escolhido e exige a mesma revisão e autorização das outras operações.

Use **Editar script → Operações disponíveis** para escolher o protocolo. **Script tradicional** instala sem argumentos. **Script com operações padronizadas** inclui a instalação com `--install` e permite selecionar `--check` para verificar e `--uninstall` para solicitar a remoção. Escolha apenas as operações que o código implementa. O pré-prompt padrão e o gerador Flatpak seguem essa convenção e também oferecem `--help` no próprio script.

1. Salve a versão. Se preparou as opções no rascunho, elas aparecem no editor da versão salva para a etapa seguinte.
2. Use **Declarar capacidades**. A declaração é vinculada ao ID e ao SHA-256 da revisão salva. Alterá-la revoga a conferência anterior.
3. Use **Conferir capacidades** pelo editor ou pelos detalhes do script. Confira nome, revisão, hash, argumentos e Bash integral. Marque a conferência e confirme explicitamente. A declaração descreve um comportamento esperado. O Bash pode ignorar os argumentos, alterar arquivos ou acessar a rede.

Em **Scripts → Detalhes do script**, escolha **Instalar**, **Verificar instalação** ou **Desinstalar**, conforme as opções conferidas localmente. **Revisar operação** abre um plano com a operação, os argumentos efetivos e o destino. Mesmo com capacidades conferidas, autorize cada execução separadamente. Enquanto uma declaração aguarda conferência, fica disponível a instalação tradicional. Grupos e lotes usam apenas a instalação sem argumentos.

**Arquivar** retira o script da biblioteca ativa e dos grupos. O aplicativo continua no destino. **Desinstalar** solicita a remoção no destino e mantém o script na biblioteca. O histórico registra operação, resultado e saída do Bash. O sucesso de uma execução passada não certifica o estado atual da instalação.

O script Flatpak atua sobre a referência exata da instalação de usuário no **Ambiente atual**. A verificação informa se encontrou a referência apenas no sistema. A remoção requer o registro privado da implantação criada pelo script, em `$XDG_STATE_HOME/installapps-flatpak-v1` (por padrão `~/.local/state/installapps-flatpak-v1`). Ela preserva aplicações preexistentes, a instalação do sistema e os dados pessoais. Sem um registro correspondente, após uma troca da implantação ou quando há runtimes Flatpak de usuário em fim de vida, a remoção recusa prosseguir. Isso evita também a limpeza automática de runtimes que o Flatpak pode fazer nessa condição.

## Navegar pela biblioteca

Em **Scripts**, combine a busca com os filtros de agente e compatibilidade. Se o item aberto sair da lista, o detalhe fecha. Os itens marcados para o lote continuam selecionados mesmo após **Limpar busca e filtros**. Confira a contagem antes de revisar.

Em código, solicitações e logs, **Ctrl+F** busca no texto, **Enter** avança e **Esc** retorna à seleção. Durante a execução, pausar a rolagem permite ler a saída sem interromper o processo. Use a barra superior para voltar à execução se mudar de tela.

Em **Preferências**, use as setas para experimentar Grafite, Papel ou Oceano. **Cancelar alterações** restaura o tema do perfil e **Salvar preferências** guarda sua escolha.

## Reutilizar o trabalho

- **Versões** — Altere a mensagem e salve de novo. Em **Detalhes do script → Versões**, compare as revisões. Restaurar abre uma cópia editável. Salvar cria uma revisão tradicional e mantém as anteriores. Para oferecer operações adicionais na revisão restaurada, declare e confira as capacidades novamente.
- **Grupos** — Marque scripts e use **Adicionar a grupo**. Em **Grupos**, ordene os itens com **Alt+↑** e **Alt+↓**. Se combinar grupos que repetem um script, vale a primeira ocorrência. Confira a fila antes de autorizar.
- **Perfis e arquivos** — Use **Exportar perfil ativo** e um nome novo terminado em `.installapps.json`. Na outra máquina, use **Importar**, confira a origem e o hash e escolha **Importar como novo perfil**. Revise os comandos antes de executá-los. O hash ajuda a detectar mudanças nos dados, mas não identifica o autor.

A cópia é texto sem criptografia e pode incluir segredos escritos no código ou nos campos livres. Ela leva versões e grupos, deixando de fora os logs de execução, o contexto local e os vínculos de caixas. Configure novamente o destino na máquina de chegada. Declarações importadas ficam aguardando conferência local nos detalhes dos scripts. Não há sincronização automática.

## Escolher onde executar

**Ambiente atual** acompanha o aplicativo. Se você abriu o InstallApps dentro de uma caixa de desenvolvimento, este é o ambiente atual. Se abrir a instalação nativa no Bazzite, o mesmo destino passa a apontar para o sistema principal. Revise os comandos ao mudar de ambiente.

**Distrobox** permite trabalhar com ferramentas de outra distribuição dentro de um contêiner, também chamado de caixa. Use o InstallApps no sistema principal, fora de contêiner, e confira os [requisitos de execução e criação](installation.md#dados-e-destinos). A caixa pode acessar sua pasta pessoal e outros recursos do sistema.

- Para usar uma caixa existente, abra **Minha máquina → Buscar caixas locais**, escolha a preferida e salve a preferência. Ela atende aos scripts com destino Distrobox sem vínculo individual.
- Para fixar uma caixa em um script, use **Escolher caixa exclusiva** no editor. **Usar preferida** remove o vínculo ao salvar. Alterar apenas o vínculo mantém a versão do código.
- Para criar uma caixa, abra **Criar caixa…** no editor com destino Distrobox ou em **Minha máquina**. Dê um nome e procure uma distribuição por nome e versão, por exemplo `Ubuntu 24.04`. Confira a origem e use **Informações avançadas** para copiar a referência.

O seletor oferece Ubuntu 24.04 e 22.04, Ubuntu Toolbox 24.04 e Debian Toolbox 13 e 12. Escolha a distribuição e a versão e selecione **Verificar imagem**. A consulta verifica metadados para a arquitetura local. Use **Informações avançadas** para conferir a referência e o digest. Você pode cancelar a consulta ou selecionar outra imagem.

Se já tiver o digest publicado pelo fornecedor para sua arquitetura, use **Inserir referência manual** e informe `registro/repositório@sha256:` seguido dos 64 dígitos hexadecimais minúsculos. Em **Revisar criação**, confira a referência fixada pelo digest, o download, o espaço e os compartilhamentos. A criação só ocorre após autorização explícita. **Usar no rascunho** ainda exige salvar.

Em **F1**, abra **Buscar distribuição e versão** para consultar a verificação e a entrada manual.

A caixa nova fica parada. Inicialize-a manualmente com [distrobox enter](https://distrobox.it/usage/distrobox-enter/) e mantenha-a ativa para verificar e executar. Use **Usar ambiente escolhido** no editor para conferir a distribuição e a arquitetura. Em caso de falha, veja o [diagnóstico](troubleshooting.md).

## Agentes e privacidade

Em **Minha máquina**, você pode deixar o cadastro vazio, digitar informações ou escolher categorias em **Detectar neste computador**. Compare a prévia com os valores atuais, aplique ao formulário e use **Salvar neste computador** se quiser guardá-los. A detecção é local. Apagar o contexto remove também as preferências de caixa e os vínculos individuais. Textos já incorporados a versões ou copiados anteriormente permanecem.

Para experimentar a IA, cadastre um agente em **Agentes** e abra **Pedir à IA** no editor.

1. **Pedido** — Escreva o objetivo e escolha o destino. O pedido pode incluir suas instruções, o pré-prompt do perfil e o código Bash da versão de base.
2. **Compartilhamento** — A seleção começa vazia. Você decide se inclui sistema, arquitetura, hardware, espaço livre, ambiente gráfico, gerenciadores, preferências, experiência e destino. Distribuição, versão, arquitetura, gerenciadores e ferramentas do ambiente de instalação são consultados temporariamente. Para omitir esses campos, escolha **Continuar sem dados**. Desligar o pré-prompt também exclui os campos automáticos.
3. **Conferência** — Leia o texto integral, inclusive o código e o objetivo, antes de copiar ou enviar. Retire dados pessoais e segredos. Se mudar o destino ou os dados, confira a nova prévia.
4. **Proposta** — Compare as diferenças e edite o código. **Usar no editor** transfere a proposta e o destino para o rascunho. Salvar e executar continuam sendo decisões separadas.

Se precisar cadastrar outro agente, use **Gerenciar agentes** no editor e volte ao rascunho. Perfis novos recebem o pré-prompt padrão atualizado. Perfis existentes conservam o texto salvo.

No modo **Manual**, a cópia pode ficar no histórico da área de transferência e o serviço em que você colar o texto aplicará suas próprias regras. No modo **Ollama**, o aplicativo se conecta a `127.0.0.1:11434` e exige o nome exato de um modelo já instalado. Não baixa modelos. A conexão local não comprova processamento offline. O envio automático recusa o bloco de dados selecionados. Refaça o pedido sem esses dados.

[Voltar à documentação](../README.md)
