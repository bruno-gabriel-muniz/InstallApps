# Arquitetura

Se o destino mudar depois da revisão, o plano precisa de nova conferência. O Core verifica a versão, o destino e a autorização antes de entregar o comando ao adaptador de execução.

A interface reúne scripts em um plano que o usuário pode revisar. As operações de disco, rede e processos ficam nos adaptadores.

```mermaid
flowchart LR
    GTK["desktop · GTK"] -->|chama| API["core · InstallApps"]
    API -->|usa| Ports["Sete portas do núcleo"]
    Infra["infra · adaptadores"] -->|implementa| Ports
    GTK -->|compõe| Infra
    Infra --> Storage["SQLite, Git e JSON"]
    Infra --> Runtime["Linux, Bash e Podman"]
    Infra --> AI["Ollama local"]
```

O [núcleo](../../core/src/lib.rs) é síncrono e independente do GTK. A [infraestrutura](../../infra/src/lib.rs) depende do núcleo. O [desktop](../../desktop/src/main.rs) compõe os dois, mantém widgets na thread GTK e encaminha trabalho bloqueante a outras threads. Veja os [contratos e as sete portas](contracts.md), as [jornadas da interface](interfaces.md) e os [testes](testing.md).

## Regras da fachada

Uma instância mantém uma trava de mutação, um plano de execução e um de criação por perfil, com exclusão mútua global entre os dois efeitos. A geração do catálogo e a revisão atual do script precisam corresponder às usadas para preparar a alteração. Alterações de contexto, atribuição, catálogo e capacidades invalidam ambos os planos. Salvar passa pela checagem local com alvo irrestrito. A compatibilidade efetiva é exigida ao executar. Arquivar preserva versões. Salvar uma restauração cria uma nova revisão Legacy. A cópia valida referências e hashes antes de recriar IDs e commits.

1. A fachada percorre a seleção em ordem e mantém a primeira ocorrência de cada script.
2. Após conferir hashes e histórico, calcula o SHA-256 da representação JSON ordenada do plano com o campo `digest` vazio. Cada passo inclui a operação e a invocação fechada.
3. A execução consome a aprovação antes de comparar o digest. Um cancelamento ou digest incorreto exige nova revisão.
4. A execução reconstrói o plano com o pedido original. Cada passo revalida geração, sistema, ambiente, versão, capacidades confirmadas e invocação. O registro passa de pendente para em execução e depois para o resultado final. Falha, cancelamento ou prazo esgotado fazem o executor ignorar os próximos passos. Uma falha de gravação também impede o avanço.

## Persistência

O esquema 003 acrescenta `revision_capabilities`, com chave por perfil e revisão, e grava operação e invocação nos resultados. Alterar uma declaração ou confirmação no banco incrementa a geração na mesma transação. O JSON de contexto anterior abre com bindings vazio. Write.context_update grava vínculos na transação do catálogo. Uma troca de vínculo exige cabeça e geração atuais, incrementa a geração uma vez e conserva a revisão Git. Arquivar ou salvar para execução direta remove a associação.

A migração 001 cria as tabelas `profiles` (catálogo, geração e contexto em colunas separadas), `versions` (revisões imutáveis por perfil) e `runs` (execuções). A conexão habilita chaves estrangeiras. Um bloqueio exclusivo de arquivo precede a recuperação de execuções interrompidas. A ordem de inserção resolve empates de segundo. Falha de gravação desfaz a transação.

O Git bare por UUID usa ambiente limpo, identidade técnica, sem modelos, filtros, assinatura ou hooks. O commit com script.sh e metadata.json precede a transação. O pai vem da cabeça SQLite. Em falha pode sobrar uma referência órfã. O próximo salvamento do script a substitui usando o pai confirmado. Não faça coleta de objetos manualmente.

Regressão de reabertura imediata com descritor duplicado durante criação de processo. O fechamento implícito do original podia manter o bloqueio até o último descritor fechar. Db agora desbloqueia explicitamente ao sair. A segunda instância continua impedida enquanto a primeira vive.

### Esquema físico e arquivos

```mermaid
erDiagram
    profiles ||--o{ versions : "FK profile"
    profiles ||--o{ runs : "FK profile"
    versions ||--o| revision_capabilities : "FK composta"
    profiles {
        text id PK
        text name
        text normalized UK
        integer generation
        text catalog "JSON do catálogo"
        text context "JSON opcional"
    }
    versions {
        text profile PK, FK
        text id PK
        text script "UUID lógico"
        text revision "JSON"
    }
    runs {
        text profile PK, FK
        text id PK
        text data "JSON de execução e resultados"
        integer active
    }
    revision_capabilities {
        text profile PK, FK
        text revision PK, FK
        text data "JSON de capacidades e confirmação"
    }
```

As FKs são `versions.profile → profiles.id`, `runs.profile → profiles.id`
e `revision_capabilities(profile, revision) → versions(profile, id)`.
Os dois primeiros campos `profile` são anuláveis no DDL 001 e a
aplicação sempre grava um perfil. SQLite permite que essas duas FKs
tenham valor nulo. A associação entre `versions.script` e um script
do catálogo JSON é lógica. O mesmo vale para a identidade de revisão
nos resultados de uma execução. Grupos, scripts, agentes, preferências,
vínculos e resultados são coleções ou campos serializados.

A migração 002 transforma os dados de execuções em Rust e preserva o
DDL 001. A 003 acrescenta a relação composta de capacidades e atualiza
o JSON do histórico. `PRAGMA user_version` identifica a revisão do
esquema. [DDL 001](../../infra/src/001.sql) · [DDL 003](../../infra/src/003.sql) · [Migração 002](../../infra/src/store.rs)

O diretório XDG de dados do InstallApps guarda SQLite, os repositórios
Git privados e a seleção do último perfil. O diretório XDG de cache
contém o índice Flatpak descartável. Arquivos JSON exportados são criados
no caminho escolhido pela pessoa usuária.

## Histórico e destino

Cada Run contém um Outcome por passo, inclusive passos pendentes ou ignorados. Outcome.script é o ID do script e Outcome.revision identifica os bytes revisados. A migração 002 roda na transação de abertura após adquirir o bloqueio e antes da recuperação de execuções interrompidas. O banco parte de 001 e avança para user_version 2. A leitura percorre uma execução por vez e a chave primária (perfil, revisão) identifica no máximo uma versão. São conferidos os IDs da execução e do perfil, a associação entre colunas e JSON da versão e a classe de destino. Em caso de ausência ou divergência, o campo script fica ausente no JSON e Id::nil() sinaliza ausência em memória. O domínio proíbe nil como ID de script. O log original permanece disponível. A migração não modifica cabeças, grupos, Git ou o formato portátil.

A migração 003 registra Install e NoArguments nos resultados antigos e conserva as identidades ausentes e o log. Um resultado registra a operação do passo. O estado atual de um aplicativo requer nova consulta.

O worker consulta versions uma vez por script identificado no histórico do perfil. Indexa os nomes da época e números de versão a partir das revisões imutáveis. A execução recém-concluída usa a numeração conferida na revisão. S11 e S12 permitem ler revisões arquivadas. Somente scripts ativos conhecidos voltam à seleção para revisão com as versões atuais.

InstallApps::resolve(profile, destination, selected) verifica o perfil antes de consultar o runtime. Direct requer None. Distrobox exige BoxInfo ativo e igual à entrada atual, inclusive nome, runtime e ID completo. Environment::resolve confere a caixa de novo antes da sondagem interna. A fachada exige que o site corresponda à seleção e que distribuição e arquitetura estejam disponíveis. Não gera plano nem executa o rascunho.

S17 diferencia o sistema do InstallApps e o interior da caixa consultada. S03 consulta o vínculo individual, a caixa preferida ou o ambiente atual, conforme o rascunho. Campos já preenchidos com valores diferentes exigem confirmação. A geração da página protege contra respostas de outro perfil e o contador da consulta descarta respostas obsoletas mesmo ao voltar ao primeiro destino. A verificação do plano permanece independente.

## Arquivo portátil

O JSON UTF-8 é exportado no formato 2. Cada script inclui head e versões da mais antiga à mais recente, com destino, metadados, SHA-256 e, quando presente, uma declaração de capacidades validada contra os bytes do Bash. A cópia remapeia as revisões das declarações e exige confirmação local. O [exemplo mínimo do formato 1](../example.installapps.json) continua importável como Legacy. O campo model nulo identifica o agente manual. Grupos contêm IDs em ordem. Máximo de 16 MiB, 500 scripts, 2000 versões, 200 grupos e 50 agentes. Publicação por temporário na mesma pasta sem substituir. A leitura recusa links finais, arquivos especiais, campos extras e versões desconhecidas. O hash do arquivo cobre os mesmos bytes decodificados. Contexto, histórico de execuções, confirmações, manifestos locais e OIDs ficam na origem.

## Integração com Ollama

Ollama usa GET /api/tags e POST /api/chat sem proxy, repetição nem redirecionamento, somente em http://127.0.0.1:11434. Limites de conexão 5 s, chamada 120 s, HTTP 2 MiB e texto 512 KiB. O cancelamento abandona a espera. A tarefa HTTP pode terminar depois. A [FAQ](https://docs.ollama.com/faq) descreve OLLAMA_NO_CLOUD. O cliente não consegue atestar a configuração do servidor e bloqueia o envio automático do bloco de contexto. Um novo provedor exigiria primeiro aprovar extensão de Provider, adaptar o DTO e testar AgentClient.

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

Direto usa memfd selado em /proc. A regressão demonstrou que um temporário apenas desvinculado ainda permitia anexar bytes pelo descritor. O kernel agora proíbe escrita e redimensionamento. Cada execução usa Bash com descritor selado, diretório por passo, Bash sem inicialização e stdin nulo. Ambiente PATH, LANG=C.UTF-8, HOME, DISPLAY, WAYLAND_DISPLAY, XDG_RUNTIME_DIR, DBUS_SESSION_BUS_ADDRESS, XDG_DATA_HOME, XDG_STATE_HOME, XDG_CONFIG_HOME, XDG_CACHE_HOME e XAUTHORITY quando presentes. Na caixa, PATH, LANG e HOME. O executor sinaliza o grupo, aguarda até três segundos e força encerramento. Descendentes fora do grupo podem sobreviver. Saída limitada a 256 KiB, fila de 16 blocos e espera limitada por pipes herdados. Não há sandbox ou reversão.

Nos dois destinos, o caminho do descritor permanece em `$0`. O supervisor direto acrescenta os argumentos posicionais após o caminho. O supervisor da caixa recebe primeiro o identificador de cancelamento e o prazo, descarta esses dois parâmetros e repassa os restantes ao Bash como valores. Assim `$#` é zero para a instalação tradicional e um quando há uma flag, disponível em `$1`. `inspect` usa a análise sintática do Bash com `-n`.

[Índice da documentação](../README.md)
