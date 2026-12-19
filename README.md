# InstallApps 0.1.0-alpha.1

Aplicativo Linux em desenvolvimento para escrever, revisar e executar scripts Bash versionados, com ajuda opcional de agentes.

## Compilar
Use Rust estável com Cargo e edição 2024. Em Ubuntu 24.04, instale para compilação
`build-essential pkg-config libgtk-4-dev`. GTK mínimo 4.8. SQLite é compilado junto.
Em execução use GTK 4, Bash e Git. Para desenvolver, execute na raiz

```sh
cargo build --workspace --locked
cargo run --locked -p installapps
cargo test --workspace --locked
```

Veja a [referência técnica](DOCS.md), o [índice de desenvolvimento](DOCS-AGENTS.md)
e o [histórico dos prompts](docs/prompts/README.md), que inclui a
[especificação original](docs/prompts/2026-12-17-dualshot-01-alpha-1.md).

## Primeiro uso seguro em até dez minutos
1. Crie o perfil Bruno. Em Agentes crie Meu chat, Manual, marque como padrão e salve.
2. Em Scripts crie Exemplo. Escolha explicitamente Ambiente atual. Confira se você está em contêiner.
3. Em Pedir à IA escreva “Prepare o app de exemplo”. Escolha **Preparar solicitação → Continuar sem dados** e copie o texto integral sem enviar a um serviço.
4. Digite a resposta abaixo, marque Tratar como Bash puro e analise.

```bash
printf '%s\n' 'Exemplo concluído'
```

5. Confira o código e as diferenças, use no editor e salve a versão 1 com Ctrl+S.
6. Com o script marcado use Adicionar a grupo e crie Essenciais. Marque o grupo, revise e confirme somente se reconhecer o comando.
7. Marque a autorização, execute e confira “Exemplo concluído”.
8. Em Perfis e arquivos exporte para um arquivo novo com final .installapps.json. Importe, confira o hash e abra com outro nome. Verifique conteúdo e histórico vazio. Para executar na cópia faça nova revisão.

Bash pode acessar a rede e seus arquivos. O InstallApps não desfaz alterações. Não execute código que não compreenda. O arquivo de perfil é texto legível e pode conter segredos digitados.

[Editor Bash](docs/assets/editor-bash.webp) · [Revisão de dois destinos](docs/assets/revisao-de-instalacao.webp) · [Como reproduzir a galeria da GUI v0.2](docs/development/gallery.md#reproduzir-as-capturas)

## Instalação nativa no Bazzite

Na dev-box execute `./scripts/build-release.sh` na raiz do projeto. O script usa Cargo no PATH ou a toolchain local em `.tools` quando disponível. Se Cargo não estiver instalado, instale Rust estável com rustup e adicione Cargo ao PATH.

No terminal do **sistema principal**, a partir da raiz compartilhada, execute

```bash
pasta=$(mktemp -d)
tar -xzf "target/installapps-linux-$(uname -m).tar.gz" -C "$pasta"
cd "$pasta/installapps-linux-$(uname -m)"
./scripts/install.sh install
./scripts/install.sh verify
```

Abra **InstallApps** pelo menu ou por `~/.local/bin/installapps`. O pacote dispensa Rust no host. O executável requer GTK 4.8+, bibliotecas compatíveis, Bash e Git. A compilação x86_64 feita no Ubuntu 24.04 usa símbolos de glibc até 2.39. A verificação no host é necessária.

Para atualizar, extraia o pacote novo e rode `./scripts/install.sh update` dentro dele. Use `./scripts/install.sh remove` para remover os arquivos instalados. O catálogo permanece em `$XDG_DATA_HOME/installapps` ou `~/.local/share/installapps`. Veja o [guia de instalação, atualização e remoção](docs/user/installation.md) para prefixos alternativos, instalação antiga sem registro e incompatibilidades de bibliotecas.

## Usar o painel lateral

Em Grupos, marque scripts à direita e ordene a fila à esquerda com Alt+↑ e Alt+↓. Ao combinar grupos, a primeira ocorrência prevalece.

Em Scripts, combine a busca com os filtros de agente e compatibilidade. Se o item em detalhe sair da lista, o painel fecha e a seleção de lote permanece. **Limpar busca e filtros** mantém os scripts marcados. Para consultar o hash de uma revisão, abra **Detalhes do script → Versões** e escolha a revisão. Restaurar abre uma cópia editável. A revisão original continua disponível. Na edição, **Gerenciar agentes** abre a lista e permite voltar ao rascunho. Use **Editor Bash** para reabrir a coluna de código, requisitos e salvamento.

A navegação reúne sete seções. Em Perfis e arquivos, crie, renomeie, exporte ou confira uma cópia à direita. Agentes usa a mesma área para cadastro e edição. No desktop a área de trabalho tem duas colunas iguais, cada uma com rolagem própria. Os botões no centro abrem detalhes à direita sem deslocar o conteúdo. Os campos preservam as alterações durante a troca de painel. Na área **Editor Bash**, use **Usar ambiente escolhido** para consultar distribuição e arquitetura antes de salvar. Para Distrobox, escolha a preferida em Minha máquina ou use **Escolher caixa exclusiva** no editor. **Usar preferida** remove o vínculo individual ao salvar. Alterar só esse vínculo preserva a versão atual. Ambiente atual é onde o InstallApps está rodando, mesmo se a versão foi criada em outro ambiente.

Ao estreitar a janela durante uma edição, a área com o campo em foco continua visível. Use **Ctrl+Shift+P** para alternar entre o formulário e o painel. Ao ampliar a janela, você volta a ver as duas áreas.

Na revisão, use **Ver passo** para conferir o destino efetivo, o código, as diferenças e o hash. **Confirmar instalação…** abre uma autorização para aquele plano. Durante a execução, acompanhe os passos à esquerda e a saída à direita. Pause a rolagem para ler sem parar o processo. Se sair da tela, use a barra superior para voltar.

No Histórico use **Abrir execução** para consultar a revisão executada, destino e log, inclusive após arquivar o script. O resultado anterior não comprova que um aplicativo continua instalado. Uma nova revisão considera apenas scripts ativos.

## Testar
Use usuário comum e porta 127.0.0.1:11434 livre. O driver exige bind exclusivo para o servidor Ollama descartável e falha se outro serviço estiver ativo. No Ubuntu 24.04 instale para os testes xvfb, xauth, dbus-x11, at-spi2-core, python3-pyatspi, python3-gi, gir1.2-gtk-4.0, x11-xkb-utils e xdotool. ImageMagick é opcional para capturas.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./scripts/test-e2e.sh
./scripts/test-boxes.sh
```

Em **Preferências**, percorra Grafite, Papel e Oceano com as setas. A janela muda imediatamente. Use **Cancelar alterações** para restaurar o tema do perfil ou **Salvar preferências** para persistir. As categorias à direita reúnem pré-prompt, limite de execução, atalhos e privacidade.

Em código, solicitações e logs, Ctrl+F busca no texto, Enter avança e Esc retorna à seleção. Use Ctrl+/ ou F1 para consultar os [atalhos](docs/development/interfaces.md#atalhos). Ctrl+Shift+P alterna o painel, Ctrl+Shift+A abre o pedido à IA e Ctrl+Enter revisa a seleção. Confirme cada execução separadamente.

Depois de gerar o pacote, teste a manutenção com `./scripts/test-install.sh`. Para rodar a jornada gráfica com a instalação temporária e testar a remoção sem apagar o catálogo, use `INSTALLAPPS_PACKAGE="target/installapps-linux-$(uname -m).tar.gz" ./scripts/test-e2e.sh`.

Para medir cobertura instale `rustup component add llvm-tools-preview` e `cargo install cargo-llvm-cov --version 0.9.4 --locked`. Rode `./scripts/coverage.sh`. O relatório fica em coverage/ com resumo, tabela e LCOV. O script inclui o aplicativo instrumentado no teste gráfico.

Na execução direta, use Linux com /proc e suporte a memfd e selos. Essa proteção mantém os bytes revisados estáveis. O restante do sistema continua acessível ao script.

## Agentes e privacidade
O cadastro em Minha máquina é opcional. Deixe em branco, preencha à mão ou escolha as categorias em Detectar neste computador. Na prévia de detecção, compare o valor atual com o detectado e marque o que deseja levar ao formulário. Alterar a seleção de fontes descarta a prévia. Em **Computador e sistema** ajuste o nível, as preferências e o destino padrão. Só Salvar neste computador persiste. Apagar contexto local mantém versões e textos que você já compartilhou.

O InstallApps usa estes dados neste computador e não os envia a serviços de armazenamento externo. Detectar não envia nada à IA. Você escolhe o que salvar e o que incluir em cada pedido. Ao copiar e colar em outro serviço, os dados passam a seguir as regras dele.

Em Pedir à IA passe por Pedido, Compartilhamento, Conferência e Proposta. Você pode editar o código proposto e comparar as diferenças antes de transferi-lo ao rascunho. Ao voltar, confirme se deseja descartar os textos editados. Para gravar a proposta, use **Usar no editor**, confira o rascunho e salve a versão. A classe de destino escolhida em Pedido só entra nos dados automáticos se você marcar Destino em Compartilhamento. Ela passa ao rascunho junto com a proposta aceita. Confira a seleção e a solicitação integral. Desligar o pré-prompt remove também os campos. No modo manual a cópia pode ficar no histórico da área de transferência. O Ollama opcional precisa estar em 127.0.0.1:11434 com o nome exato do modelo instalado. Não há download automático. A conexão local não comprova processamento offline, por isso a integração recusa o bloco de dados selecionados. Recomponha sem dados ou faça a cópia manual deliberada. Examine também o objetivo, o Bash base e qualquer resposta antes de compartilhar ou salvar.

Os [contratos v1.2](docs/development/contracts.md) distinguem o sistema onde o aplicativo roda do ambiente onde o script será instalado. Os fatos do destino são temporários. Em **Compartilhamento**, marque distribuição, versão, arquitetura, gerenciadores ou ferramentas do ambiente de instalação. Ao conferir, revise o texto integral. Se o destino ou os dados mudarem antes da cópia, refaça a seleção. Perfis existentes conservam o pré-prompt salvo.

## Destino e diagnóstico
Não há garantia de que um script funcione em toda distribuição. Compare a distribuição, arquitetura e comandos necessários com o alvo da revisão. Em Bazzite evite operações no sistema imutável. Para aplicativos em espaço de usuário avalie uma caixa compatível ou Flatpak de usuário quando disponível. O destino direto permanece onde o aplicativo foi iniciado, mesmo dentro de contêiner.

Fora de contêiner, use uma [Distrobox](https://distrobox.it/) existente ou abra **Criar caixa…** no editor ou em Minha máquina. Informe nome e imagem fixada por digest. Revise o download, o espaço e o compartilhamento de arquivos antes de confirmar. Veja os [requisitos do runtime](docs/user/installation.md#dados-e-destinos). Se cancelar após o início, verifique se ficaram imagens ou caixas parciais.

A nova caixa fica parada. **Usar no rascunho** preserva a escolha até você salvar. Inicialize a caixa manualmente pelo [distrobox enter](https://distrobox.it/usage/distrobox-enter/) e mantenha-a ativa para verificar ou instalar. Em Minha máquina, use **Buscar caixas locais** e salve a preferência se quiser usá-la em scripts sem vínculo exclusivo. Apagar o contexto local remove a preferência e todos os vínculos. Confirme a distribuição no plano. A caixa compartilha arquivos e pode acessar recursos do sistema. Confira integração gráfica, dependências, espaço e como manter e remover o aplicativo. Drivers, kernel, sudo, senha e serviços administrativos ficam fora do suporte. O InstallApps não inicia caixas nem exporta atalhos. O ambiente interno de execução é mínimo.

- Se o destino falhar, confira `cat /etc/os-release`, `uname -m` e `command -v flatpak` no ambiente escolhido. Para a caixa confira `podman info --format '{{.Host.Security.Rootless}}'`, `distrobox list`, usuário, HOME, Bash e setsid. Não há troca automática para o host.
- Se não conseguir salvar, confira sintaxe, espaço livre e `git --version`. Em conflito mantenha o rascunho, compare com a versão salva e reabra o perfil.
- Uma falha ou cancelamento pode deixar alterações. Consulte Histórico e revise novamente. Logs locais podem conter dados pessoais. Não envie saídas brutas.
- Para migrar entre máquinas, leve apenas a cópia manual. Confira nome, origem e hash antes de importar. Hash não comprova autoria. Configure a caixa e os dados locais de novo. Não existe sincronização automática.

## Relatar problemas
Informe a versão, distribuição, arquitetura, indicação de contêiner, destino direto ou caixa, tela, teclas, resultado esperado e observado. Reproduza com o exemplo inofensivo e uma biblioteca descartável quando possível. Não anexe perfis, logs completos, dados de máquina, caminhos pessoais, scripts privados, senhas ou tokens. Veja também [histórico e destino](docs/development/architecture.md#histórico-e-destino).

Para a validação manual de acessibilidade e Bazzite veja [evidência local e pendências](docs/development/testing.md#evidência-local-da-alpha1). Na caixa de desenvolvimento usada para esta entrega, o Rust foi preparado fora do Git em .tools. Se o Cargo não estiver no PATH, execute `source .tools/env` na raiz dessa cópia antes dos comandos.

## Licença

O código e a documentação autoral do InstallApps estão sob a [licença MIT](LICENSE). Dependências e materiais de terceiros mantêm suas próprias licenças e atribuições.
