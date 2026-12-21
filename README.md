# InstallApps

**Guarde os comandos que montam seu ambiente Linux e revise cada passo antes de executá-los de novo.**

Quando precisei reinstalar o Linux, tive de reconstruir meu ambiente de trabalho. Uso Bazzite e Distrobox, e uma parte importante desse processo é lembrar quais comandos usar para cada aplicativo e em qual ambiente eles devem rodar.

Criei o InstallApps para organizar esse trabalho. Ele reúne scripts Bash, pequenos arquivos com comandos de terminal, em uma biblioteca com histórico de versões. Posso ajustar uma instalação hoje e, na próxima vez, conferir o que mudou antes de repetir o processo.

**Versão 0.1.0-alpha.1** · [Instalar](docs/user/installation.md) · [Atualizar ou recuperar](docs/user/update.md) · [Primeiros passos](docs/user/getting-started.md) · [Requisitos e compatibilidade](docs/user/installation.md#requisitos-e-compatibilidade)

![Tela de revisão do InstallApps com dois scripts, seus destinos e o código do primeiro passo](docs/assets/revisao-de-instalacao.webp)

*Interface real do InstallApps em um teste com duas Distroboxes simuladas. À esquerda, a ordem dos scripts. À direita, o destino e o código do passo selecionado.*

## O que dá para fazer na alpha

- **Organizar scripts por perfil.** Separe, por exemplo, os aplicativos de trabalho dos que você está testando. Em [Explorar](docs/user/getting-started.md#explorar-aplicativos), busque aplicativos Flatpak e scripts salvos. Você pode preparar um rascunho Flatpak, revisar um script da biblioteca, escrever outro ou pedir ajuda à IA. Em Scripts, filtre por compatibilidade.
- **Comparar versões.** Se mudou os comandos de instalação de um editor de texto, abra o histórico do script para ver a diferença. Você pode recuperar uma versão anterior e editá-la sem perder as demais.
- **Montar grupos.** Reúna o editor, o terminal e outras ferramentas em um grupo chamado *Desenvolvimento*. Ajuste a ordem e revise a fila. Se dois grupos incluírem o mesmo script, só a primeira ocorrência entra no plano.
- **Instalar, verificar e desinstalar.** Declare as operações de um script e confira o Bash da revisão salva para disponibilizar as opções na biblioteca. Cada execução tem plano e autorização próprios. [Operações dos scripts](docs/user/getting-started.md#operações-dos-novos-scripts)
- **Conferir o que aconteceu.** O histórico de execuções mostra a operação, a versão usada, o destino e a saída de cada passo. Isso ajuda a investigar uma falha, mas não comprova que o aplicativo continua instalado.
- **Levar a biblioteca para outra máquina.** Exporte o perfil e importe uma cópia independente. O arquivo contém texto legível. Confira se há segredos nos scripts antes de compartilhá-lo. Os logs e os vínculos locais com caixas ficam de fora.

Para experimentar, siga o [exemplo que só imprime uma mensagem](docs/user/getting-started.md#salvar-o-primeiro-script). Você pode escrever, salvar e executar o script sem configurar IA.

## Onde os comandos rodam

**Ambiente atual** é onde o InstallApps foi aberto. Se você iniciou o programa dentro de um contêiner de desenvolvimento, os comandos também rodam ali. Para usar o sistema principal como destino direto, abra a instalação nativa.

A integração experimental com **Distrobox** permite usar uma caixa, um contêiner com ferramentas de outra distribuição Linux. Você pode escolher uma caixa preferida para o perfil ou vincular uma caixa específica a um script. Você pode verificar a imagem para a arquitetura local ou informar um digest. A criação exige autorização separada e deixa a caixa parada. Veja [como escolher e preparar o destino](docs/user/getting-started.md#escolher-onde-executar).

> **Antes de executar**, confira o código inteiro e o destino de cada passo. Scripts podem alterar arquivos e acessar a rede. Uma caixa pode compartilhar sua pasta pessoal. O InstallApps não desfaz alterações, mesmo se você interromper a execução.

## Ajuda opcional de IA

No [editor Bash](docs/assets/editor-bash.webp), use **Pedir à IA** para preparar uma solicitação. Você escolhe quais dados incluir e confere o texto antes de copiá-lo para um chat ou de usar a integração experimental com Ollama. O envio automático ao Ollama recusa o bloco de dados da máquina. [Veja o que pode ser compartilhado](docs/user/getting-started.md#agentes-e-privacidade).

Uma proposta pode ser comparada e editada. Aceitá-la leva o código ao rascunho. Salvar uma versão e autorizar a execução são etapas separadas. Essa revisão também vale para scripts importados.

## Limites e próximos testes

A compatibilidade depende da distribuição, da arquitetura e dos comandos de cada script. O InstallApps não gerencia drivers, kernel ou operações que pedem senha de administrador.

As [verificações ainda pendentes](docs/development/testing.md#verificações-manuais-pendentes) incluem o uso no Bazzite com uma caixa real, a integração com uma instalação de teste do Ollama e a navegação com leitor de tela. Se encontrar um problema, consulte o [guia de diagnóstico](docs/user/troubleshooting.md).

## Como o InstallApps funciona

A interface GTK chama a fachada InstallApps. O Core valida as regras de
perfis, versões, planos e autorização. As portas pertencem ao Core e os
adaptadores de Infra as implementam. O Desktop compõe a aplicação.

```mermaid
flowchart LR
    User["Pessoa usuária"] --> Desktop["Desktop GTK4"]
    Desktop --> Facade["Fachada InstallApps"]
    subgraph Core["Core"]
        Facade --> Ports["Sete portas"]
    end
    Desktop -->|compõe| Infra["Adaptadores de Infra"]
    Infra -->|implementa| Ports
    Infra --> SQL["SQLite"]
    Infra --> Git["Git local"]
    Infra --> Flatpak["Flatpak de usuário"]
    Infra --> Podman["Podman e Distrobox"]
    Infra --> Bash["Execução Bash"]
    Infra --> Agent["Agente de IA via Ollama local"]
```

<details>
<summary>Como os dados são guardados</summary>

```mermaid
erDiagram
    profiles ||--o{ versions : "FK profile"
    profiles ||--o{ runs : "FK profile"
    versions ||--o| revision_capabilities : "FK profile e revision"
    profiles {
        text id PK
        integer generation
        text catalog "JSON"
        text context "JSON"
    }
    versions {
        text profile PK, FK
        text id PK
        text script
        text revision "JSON"
    }
    runs {
        text profile PK, FK
        text id PK
        text data "JSON"
    }
    revision_capabilities {
        text profile PK, FK
        text revision PK, FK
        text data "JSON"
    }
```

SQLite guarda o catálogo, o contexto privado, os metadados das revisões e
o histórico de execuções. O Git local guarda o Bash e os metadados
versionados. SQLite e Git ficam nos diretórios de dados XDG da conta.
A exportação portátil é um JSON separado. [Persistência e migrações](docs/development/architecture.md#persistência)

</details>

<details>
<summary>Da descoberta ao histórico</summary>

```mermaid
flowchart LR
    Discover["Descoberta ou biblioteca"] --> Draft["Rascunho Bash"]
    Draft --> Review["Revisão e validação"]
    Review --> Save["Salvar versão no Git"]
    Save --> Caps["Declarar e confirmar capacidades"]
    Save --> Plan["Preparar plano"]
    Caps --> Plan
    Plan --> Consent["Autorizar a execução"]
    Consent --> Run["Executar"]
    Run --> History["Histórico"]
```

As capacidades opcionais são confirmadas para a revisão salva. Cada
execução tem autorização própria. [Ciclo de vida v1.4](docs/development/contracts-v1.4.md)

</details>

## Como o projeto é desenvolvido

O InstallApps também é meu experimento pessoal de desenvolvimento assistido por IA. Uso o ChatGPT para explorar o desenho da aplicação e planejar mudanças. Participo das decisões de [arquitetura](docs/development/architecture.md), defino com essa ajuda os [contratos entre as partes do programa](docs/development/contracts.md) e aprovo as mudanças nesses contratos.

Uso o Codex para implementar e testar. Quando o trabalho é dividido entre agentes, o coordenador integra as mudanças, o agente **GUI** cuida da interface GTK e o **Backend** trabalha no núcleo e na infraestrutura. O [histórico dos prompts](docs/prompts/README.md) reúne pedidos originais, especificações, decisões posteriores e commits.

<details>
<summary>Como os agentes de desenvolvimento colaboram</summary>

```mermaid
flowchart LR
    Bruno["Bruno define objetivos e aprova decisões"] --> Design["ChatGPT auxilia no desenho e na arquitetura"]
    Design --> Bruno
    Bruno --> Contracts["Contratos públicos aprovados"]
    Bruno --> Codex["Codex coordena e integra"]
    Contracts --> Codex
    Codex --> GUI["Agente GUI implementa Desktop"]
    Codex --> Backend["Agente Backend implementa Core e Infra"]
    Contracts --> GUI
    Contracts --> Backend
    GUI --> Validate["Testes e documentação"]
    Backend --> Validate
    Codex --> Validate
    Validate --> Git["Histórico Git"]
```

Os agentes desse fluxo atuam no desenvolvimento do projeto. Os agentes
configurados no aplicativo ajudam a preparar propostas de scripts durante
o uso, com revisão e consentimento da pessoa usuária. [Agentes e privacidade](docs/user/getting-started.md#agentes-e-privacidade)

</details>

Sugestões, relatos de uso e contribuições são bem-vindos. Veja [como contribuir](CONTRIBUTING.md) ou consulte o [índice da documentação](docs/README.md).

## Licença

O código e a documentação autoral do InstallApps estão sob a [licença MIT](LICENSE). Dependências e materiais de terceiros mantêm suas próprias licenças e atribuições.
