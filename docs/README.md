# Documentação do InstallApps

Para montar seu ambiente, escolha um aplicativo em [Explorar](user/getting-started.md#explorar-aplicativos). Se precisar adaptar os comandos, veja [um pedido para usar o YouTube com controle](user/getting-started.md#como-pedir-ajuda-à-ia) e [como corrigir um erro](user/getting-started.md#se-algo-der-errado).

## Usar o aplicativo

| Quero… | Onde começar |
|---|---|
| Ver se posso usar no meu Linux | [Requisitos e compatibilidade](user/installation.md#requisitos-e-compatibilidade) |
| Compilar, instalar ou remover | [Instalação por usuário e manutenção](user/installation.md) |
| Atualizar ou voltar à versão anterior | [Atualização e recuperação](user/update.md) |
| Desinstalar | [Remoção e dados preservados](user/uninstall.md) |
| Criar um perfil e testar sem instalar nada | [Primeiros passos com um comando que só imprime uma mensagem](user/getting-started.md) |
| Buscar um script ou preparar um novo | [Explorar aplicativos](user/getting-started.md#explorar-aplicativos) |
| Escolher entre o sistema principal e uma caixa | [Ambientes de execução](user/getting-started.md#escolher-onde-executar) |
| Saber o que vai para a IA | [Agentes e privacidade](user/getting-started.md#agentes-e-privacidade) |
| Preparar vários aplicativos de uma vez | [Versões, grupos e exportação](user/getting-started.md#reutilizar-o-trabalho) |
| Investigar um erro | [Diagnóstico da alpha](user/troubleshooting.md) |

## Entender e modificar o projeto

- [Arquitetura](development/architecture.md) explica o caminho da revisão à execução, a persistência e o formato de [um perfil portátil](example.installapps.json).
- [Contratos](development/contracts.md) apresenta a fachada, as portas e os limites da integração com Distrobox.
- [Ciclo de vida v1.4](development/contracts-v1.4.md) descreve os contratos usados para declarar, selecionar, revisar e autorizar operações de scripts.
- [Distribuição Linux](development/distribution.md) descreve os pacotes e a preparação de releases.
- [Roteiro de contratos](development/contracts-roadmap.md) reúne as propostas v1.5 a v1.7 e o diagnóstico por origem.
- [Interface GTK](development/interfaces.md) reúne as telas, os estados e os [atalhos](development/interfaces.md#atalhos).
- [Como contribuir](../CONTRIBUTING.md) explica contratos, responsabilidades e retomada por checkpoint.
- [Desenvolvimento e testes](development/testing.md) cobre o ambiente, as jornadas, a cobertura e as verificações manuais pendentes. Veja como [gerar a galeria local](development/gallery.md#reproduzir-as-capturas).
- [Diagnóstico de desenvolvimento](development/diagnostics.md) mostra qual modo do `doctor.sh` usar e [como recuperar uma medição LLVM interrompida](development/diagnostics.md#instrumentação-llvm-e-retomada).
- [Métricas locais de desenvolvimento](development/metrics.md) cobre coleta, retomadas, comparações e feedback.
- [Histórico dos prompts](prompts/README.md) relaciona os pedidos de desenvolvimento às implementações. Para localizar código e testes por tarefa, consulte o [índice dos agentes](../DOCS-AGENTS.md).

[Como contribuir](../CONTRIBUTING.md) · [Página do projeto](../README.md)
