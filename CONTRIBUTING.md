# Como contribuir com o InstallApps

O InstallApps é um experimento pessoal. Relatos de uso, perguntas, propostas, correções de documentação e código são bem-vindos. Você pode começar contando qual tarefa tentou resolver no Linux. Não há prazo garantido de resposta ou manutenção.

## Abrir uma issue

No GitHub, procure primeiro em **Issues**. Se não encontrar o assunto, use **New issue** e dê um título que identifique o problema ou a proposta.

- Para um erro, informe versão, distribuição, arquitetura, uso de contêiner, destino, tela, passos e teclas, resultado esperado e resultado observado. Se possível, reproduza com o [script de exemplo](docs/user/getting-started.md#salvar-o-primeiro-script) em um perfil descartável.
- Para uma melhoria, explique a necessidade, dê um exemplo de uso e indique o que mudaria para quem já usa o aplicativo. Discuta mudanças grandes antes de implementá-las.
- Remova caminhos pessoais, segredos e informações da máquina. Evite anexar perfis, scripts privados, solicitações de IA e logs completos.

## Preparar o ambiente

Trabalhe em uma branch da sua cópia do repositório. Siga os [requisitos de compilação](docs/user/installation.md#1-compilar-na-dev-box) e use Rust estável com o `Cargo.lock` versionado. Antes de compilar, rode `./scripts/doctor.sh --build` na dev-box. Use o modo correspondente ao seu trabalho. Para um ajuste só de texto, confira os links, as âncoras, os exemplos e a formatação. [Modos de diagnóstico](docs/development/diagnostics.md)

Na raiz do projeto, execute

```sh
cargo build --workspace --locked
cargo run --locked -p installapps
```

O segundo comando abre o aplicativo no ambiente de desenvolvimento e usa os dados XDG dessa sessão. Para testes, prefira as [jornadas isoladas e os comandos de verificação](docs/development/testing.md). Não use dados pessoais, serviços de IA reais nem instalações de aplicativos para reproduzir um erro.

## Respeitar os contratos

Leia a [arquitetura](docs/development/architecture.md) e o [contrato vigente](docs/development/contracts.md). A interface usa a fachada `InstallApps`. As decisões de negócio ficam no núcleo e os efeitos externos passam pelas portas definidas ali.

Se uma mudança exigir alterar uma assinatura, um tipo público ou seu Rustdoc, abra uma discussão com o trecho exato, um exemplo mínimo, impacto na compatibilidade e um diff proposto. Aguarde Bruno aprovar explicitamente a substituição antes de aplicá-la. Não crie um caminho paralelo na interface para contornar o contrato.

## Preparar uma contribuição

1. Para corrigir um bug, reproduza-o primeiro com um teste que falhe. Cubra o comportamento observável e, na GUI, o percurso pelo teclado. Rode as [verificações pertinentes](docs/development/testing.md) e relate limitações.
2. Para documentação, encontre o guia pelo [índice](docs/README.md). Atualize a fonte principal e os links relativos, confira as âncoras e siga a [política de imagens](AGENTS.md#documentation-images). Uma correção de texto pode ser enviada por conta própria.
3. Separe as mudanças em commits pequenos, com testes e documentação correspondentes. Use [Conventional Commits](https://www.conventionalcommits.org/) em inglês, por exemplo `fix(desktop): restore focus after review` ou `docs: clarify Distrobox setup`.
4. Antes de abrir o pull request, confira `git diff --check` e `git diff --cached`. No GitHub, relacione a issue e descreva o que mudou, como validar e o que ficou sem teste.

## Usar IA durante o desenvolvimento

Você pode usar IA para planejar, escrever e testar. Confira o resultado com o código e os testes, explique no pull request onde houve assistência e revise qualquer comando antes de executá-lo. Nunca envie credenciais, perfis ou dados privados ao modelo.

Em tarefas com agentes, o coordenador integra, valida e faz os commits. O especialista GUI cuida do Desktop GTK. O especialista Backend cuida do Core e da Infra. Os contratos aprovados guiam a integração.

Para retomar trabalho longo, o coordenador guarda um resumo local em `.codex/checkpoint.md`, com a revisão, as verificações concluídas e a próxima ação. Confira o estado do Git e leia só as instruções, arquivos e trechos do histórico que afetam a tarefa. [Regras do checkpoint](AGENTS.md#checkpoints)

Em tarefas substanciais, registre uma execução local e reutilize o identificador ao retomar. [Guia de métricas](docs/development/metrics.md)

O [histórico de desenvolvimento](docs/prompts/README.md) registra pedidos substanciais, especificações e decisões posteriores. Siga as [regras de registro](AGENTS.md#development-prompt-history) desde o primeiro commit da tarefa. Em trabalho coordenado, cabe ao coordenador versionar os textos e conferir sua presença no Git. Os registros antigos servem para entender decisões da época.
