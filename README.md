# InstallApps

**Instale seus aplicativos no Linux e guarde o que funcionou para a próxima vez.**

Quando reinstalei o Bazzite, precisei redescobrir quais comandos tinham funcionado, onde eu os tinha executado e como havia resolvido cada erro. Criei o InstallApps para poder repetir esse trabalho sem começar do zero.

Pense no YouTube. Se quero assistir na TV, sentado no sofá, faz diferença conseguir escolher um vídeo com o controle. Um aplicativo que abre o site e exige mouse pode até instalar sem erro e ainda assim não resolver o meu problema.

**Versão 0.1.0-alpha.1** · [Instalar](docs/user/installation.md) · [Atualizar ou recuperar](docs/user/update.md) · [Primeiros passos](docs/user/getting-started.md) · [Requisitos e compatibilidade](docs/user/installation.md#requisitos-e-compatibilidade)

![Tela de revisão do InstallApps com dois scripts, seus destinos e o código do primeiro passo](docs/assets/revisao-de-instalacao.webp)

*Interface real do InstallApps em um teste com duas Distroboxes simuladas. À esquerda, a ordem dos scripts. À direita, o destino e o código do passo selecionado.*

## Qual caminho faz sentido para você?

- **Já sabe qual aplicativo quer?** Em [Explorar](docs/user/getting-started.md#explorar-aplicativos), procure o nome e confira se a opção atende ao seu uso. Quando há um Flatpak compatível, o InstallApps prepara os comandos para a sua conta. Você confere, salva e autoriza a instalação. Dá para fazer isso sem IA.
- **Precisa adaptar a instalação?** Use [Pedir à IA](docs/user/getting-started.md#como-pedir-ajuda-à-ia). Descreva como pretende usar o programa e onde ele vai rodar. Confira o Bash que a IA sugerir. Se algo falhar, selecione o trecho relevante da saída, retire dados privados e peça uma correção. Compare as mudanças antes de tentar de novo.
- **Já tem um script que funciona?** Guarde a versão que você testou e reúna os scripts em um grupo, como *Desenvolvimento*. Na próxima máquina, revise a fila e autorize a execução. [Montar e reutilizar grupos](docs/user/getting-started.md#reutilizar-o-trabalho)

Para aprender os controles sem instalar nada, [rode um exemplo que só imprime uma mensagem](docs/user/getting-started.md#salvar-o-primeiro-script).

## Onde instalar?

Para um Flatpak de usuário no Bazzite, abra o InstallApps no próprio Bazzite e escolha **Ambiente atual**. Se uma ferramenta exige bibliotecas diferentes das que você já usa, uma [Distrobox](docs/user/getting-started.md#escolher-onde-executar) pode ajudar. Uma caixa separada permite testar a correção de uma dependência sem trocar os pacotes das outras caixas.

**Confira o destino e o código antes de executar.** Uma caixa pode compartilhar sua pasta pessoal. Um script pode alterar arquivos e acessar a rede. Interrompê-lo deixa as mudanças já realizadas.

## O que fica guardado?

A biblioteca guarda as versões do código. O histórico mostra o que aconteceu em cada execução. Em [Scripts](docs/user/getting-started.md#operações-dos-novos-scripts), você também pode verificar a instalação ou desinstalar quando a versão oferece essas operações e você já conferiu o código. Para levar seus grupos e versões a outra máquina, [exporte o perfil](docs/user/getting-started.md#reutilizar-o-trabalho).

## Preciso conectar uma IA?

Você pode escrever o Bash ou copiar o pedido para o chat que preferir. Também existe uma integração experimental com Ollama. [Escolha o que compartilhar](docs/user/getting-started.md#agentes-e-privacidade) e confira o texto antes de enviá-lo. A proposta volta ao editor para você decidir o que aproveitar.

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

O diagrama mostra os campos principais.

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
    Save --> Caps["Declarar e conferir capacidades"]
    Caps --> Optional["Revisar instalação, verificação ou remoção"]
    Optional --> Plan
    Save --> Plan["Preparar plano"]
    Plan --> Consent["Autorizar a execução"]
    Consent --> Run["Executar"]
    Run --> History["Histórico"]
```

As capacidades opcionais são confirmadas para a revisão salva. Cada
execução tem autorização própria. [Ciclo de vida v1.4](docs/development/contracts-v1.4.md)

</details>

## Como o projeto é desenvolvido

Para acompanhar uma tarefa longa, divido o trabalho em etapas e registro onde parei. Quando retomo, o Codex confere os arquivos e os commits envolvidos. Isso permite começar pela próxima ação sem precisar reenviar a conversa inteira. O [guia de contribuição](CONTRIBUTING.md#usar-ia-durante-o-desenvolvimento) explica como retomar e validar o trabalho.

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
