# Instalação por usuário no Linux

Se você usa Bazzite e tem o código na dev-box, comece pelo **pacote nativo**. Prepare o arquivo dentro da caixa e instale no Bazzite para que ele apareça no menu do KDE. Compilar sozinho deixa a cópia do menu como estava.

Já tem o pacote nativo de uma fonte confiável? Vá ao [passo 2](#2-instalar-no-bazzite). Já instalou antes? Veja [como atualizar](update.md).

O AppImage x86_64 é uma alternativa experimental. Ele reúne o programa em um arquivo e ainda depende do GTK do sistema. Os dois formatos usam a sua conta.

## Requisitos e compatibilidade

| Onde | Requisitos |
|---|---|
| Dev-box para compilar | Rust estável compatível com o projeto, compilador C, pkg-config e GTK 4.8+ de desenvolvimento |
| Host para instalar | Linux, Bash, Python 3.11+, Git, tar, coreutils, flock, ldd e sessão gráfica com GTK 4.8+, GLib/GIO e glibc compatíveis com a compilação |
| Distrobox de destino, opcional | Podman local rootless, Distrobox configurado e caixa ativa quando for executar scripts nela |

O executável nativo e o AppImage gerados em Ubuntu 24.04 precisam de
bibliotecas com versões compatíveis. Se o carregador indicar símbolos
ausentes, gere o pacote em um ambiente compatível com o host.
`desktop-file-validate` melhora a verificação quando disponível.
A execução Bash direta usa `/proc` e memfd selável.

## 1. Compilar na dev-box

Na dev-box Ubuntu 24.04, instale as dependências de desenvolvimento se
estiverem ausentes. Execute na caixa de desenvolvimento.

```bash
sudo apt-get update
sudo apt-get install --no-install-recommends gcc libc6-dev pkg-config libgtk-4-dev
```

Na raiz do projeto, gere o pacote e valide a instalação em um diretório
temporário.

```bash
pkg-config --atleast-version=4.8 gtk4
./scripts/build-release.sh
./scripts/test-install.sh
```

Com o pacote nativo pronto, [continue no Bazzite](#2-instalar-no-bazzite).

Para também gerar o AppImage x86_64, a dev-box precisa de `file`, `curl`
para o primeiro download e das dependências do appimagetool. O script
confere a soma fixada das ferramentas antes de executar.

```bash
./scripts/build-appimage.sh
./scripts/test-appimage.sh
```

Os artefatos e somas ficam em `target/` ou no diretório indicado por
`CARGO_TARGET_DIR`. Use um diretório visível pelo host. [Detalhes do AppImage](../development/distribution.md)

## 2. Instalar no Bazzite

Abra um terminal do **sistema principal**, na raiz do projeto
compartilhado com a dev-box, e escolha um pacote de origem confiável.
Os comandos abaixo pressupõem o diretório padrão de build.

```bash
pacote="$PWD/target/installapps-linux-$(uname -m).tar.gz"
./install.sh --install "$pacote"
./install.sh --check
"$HOME/.local/bin/installapps" --diagnose
```

O instalador extrai os arquivos necessários em uma pasta temporária,
verifica a arquitetura, as somas, as bibliotecas e o lançador.
Se recebeu uma soma de referência por um canal confiável, acrescente
`--sha256 SOMA`. Só use o programa de instalação e o pacote de origem
confiável. O arquivo `SHA256SUMS` interno permite detectar corrupção.
A assinatura de release é que autentica o manifesto do pacote.

Para instalar o AppImage gerado por você no passo anterior, use a soma
do build local. Em um download, compare com a soma do manifesto assinado
e autenticado antes de executar.

```bash
appimage="$PWD/target/InstallApps-x86_64.AppImage"
read -r soma _ < "$appimage.sha256"
./install.sh --install "$appimage" --sha256 "$soma"
./install.sh --check
```

Abra **InstallApps** pelo menu. O binário gerenciado fica em
`~/.local/bin/installapps`. O lançador e o ícone ficam em
`applications` e `icons/hicolor/scalable/apps` sob `$XDG_DATA_HOME`,
por padrão `~/.local/share`. Com `PREFIX=/caminho/absoluto` explícito,
os recursos ficam em `PREFIX/share` e o menu precisa incluir essa pasta.
Use o mesmo ambiente para atualizar, verificar e remover.

O identificador desktop é `io.github.installapps.InstallApps` nos dois
formatos. Feche uma instância anterior antes de abrir o novo executável.
Se encontrar entradas adicionais, use o [diagnóstico](troubleshooting.md#o-aplicativo-não-abre-ou-abre-outra-versão)
para identificar arquivos de outra origem.

## Atualizar ou remover

Veja o [fluxo de instalação, atualização e recuperação](update.md) e o
[guia de desinstalação](uninstall.md). Em um checkout, `./install.sh
--install` ou `--update` sem pacote compila a árvore atual. No pacote
extraído, os comandos antigos `scripts/install.sh install`, `update`,
`verify` e `remove` continuam aceitos.

## Identificar a compilação

`installapps --version` retorna a versão declarada no Cargo.
`installapps --build-info` mostra commit, SHA-256 das fontes de
compilação, estado Git nas árvores de código, alvo, perfil, formato e
revisões da GUI e dos contratos. Dois builds podem compartilhar a mesma
versão pública. Uma árvore sem Git indica `commit=archive` e usa o SHA-256
das fontes para identificação. O hash de fontes identifica entradas de
compilação. A autenticação do pacote usa um manifesto assinado.

`installapps --diagnose` inclui o caminho em uso e indícios de contêiner.
Use `--diagnose --sanitized` para compartilhar sem revelar o caminho.
Para verificar a instalação, caminhos e remotos, use
`./install.sh --diagnose` ou `./install.sh --diagnose --sanitized`.

## Dados e destinos

Dados locais ficam em `$XDG_DATA_HOME/installapps`, por padrão
`~/.local/share/installapps`. Se a dev-box e o host compartilham dados,
confira se ambos usam o mesmo diretório. Faça o backup com o aplicativo
fechado, antes de abrir uma versão nova.

Cada versão de script guarda o destino. **Ambiente atual** significa o
sistema que abriu o InstallApps. Confira o plano ao alternar entre host e
dev-box. **Distrobox** usa a caixa vinculada ao script ou a preferência do
perfil. A manutenção do InstallApps preserva os vínculos e as escolhas.

A criação opcional exige Podman 5 local rootless e distrobox-create
1.8.1.2 no host fora de contêiner. A prévia exige nome livre e imagem
identificada por registro, repositório e digest. A criação aprovada
deixa a caixa parada. A inicialização manual continua necessária para
verificar o ambiente e executar scripts.
