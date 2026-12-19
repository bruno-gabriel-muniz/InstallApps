# Instalação nativa por usuário no Linux

Este guia descreve a instalação para uma conta de usuário. Se você já tem um pacote compatível de origem confiável, comece pela etapa 2. Para gerar o pacote, use uma cópia do projeto com o arquivo Cargo.lock.

## Requisitos e compatibilidade

| Onde | Para que serve | O que é necessário |
|---|---|---|
| Ambiente de desenvolvimento (dev-box) | Compilar e testar o pacote | Rust estável com Cargo e edição 2024, compilador C, pkg-config e arquivos de desenvolvimento do GTK 4.8 ou superior |
| Sistema principal (host) | Instalar e abrir pelo menu | Linux com sessão gráfica, Bash, Git, GTK 4.8+, GLib/GIO, glibc, libgcc e bibliotecas compatíveis com a compilação |
| Distrobox de destino (opcional) | Executar scripts dentro de outra distribuição | Podman local sem privilégios de root, Distrobox configurado e caixa ativa. Veja os requisitos específicos no fim do guia. |

Para extrair, instalar e verificar, use tar, gzip, coreutils, cmp, flock e ldd. O validador desktop-file-validate é opcional. A execução direta exige Linux com /proc e memfd selável. O pacote dispensa Rust no sistema principal. A dev-box pode ser uma Distrobox separada. Compilar nela não determina o destino dos scripts.

O pacote contém o executável, o ícone SVG, o arquivo desktop, o instalador, este guia, a licença MIT e somas SHA-256. GTK Builder, CSS, textos e auxiliares Bash usados internamente estão incorporados ao programa. O SQLite vem compilado junto. O diretório de trabalho e a caixa de desenvolvimento não participam da inicialização pelo menu.

## 1. Compilar na dev-box

Use Rust estável com Cargo. Na dev-box Ubuntu 24.04, instale as dependências nativas da compilação com

```bash
sudo apt-get update
sudo apt-get install --no-install-recommends gcc libc6-dev pkg-config libgtk-4-dev
```

Se o Cargo informar ``linker `cc` not found``, confira se `command -v cc` encontra o compilador na mesma caixa. A toolchain Rust local em `.tools` também depende dele. Na raiz do projeto, verifique o GTK 4.8 ou superior, gere o pacote e teste a instalação em um diretório temporário.

```bash
pkg-config --atleast-version=4.8 gtk4
./scripts/build-release.sh
./scripts/test-install.sh
```

O script usa Cargo do PATH ou a toolchain local em `.tools`. A compilação isolada equivale a `cargo build --locked --release -p installapps`. O pacote fica em `target/installapps-linux-<arquitetura>.tar.gz`, ou no diretório indicado por CARGO_TARGET_DIR. Guarde-o em uma pasta visível pelo host.

## 2. Instalar no Bazzite

Abra um terminal do sistema principal. Na raiz do projeto compartilhado com a dev-box, execute os comandos abaixo. Se copiou o pacote para outro local, ajuste a primeira linha.

```bash
pacote="$PWD/target/installapps-linux-$(uname -m).tar.gz"
pasta=$(mktemp -d)
tar -xzf "$pacote" -C "$pasta"
cd "$pasta/installapps-linux-$(uname -m)"
./scripts/install.sh install
./scripts/install.sh verify
```

Abra **InstallApps** pelo menu de aplicativos ou execute `"$HOME/.local/bin/installapps"`. Para confirmar a independência da caixa, feche a instância de desenvolvimento, deixe a dev-box parada e confira o sistema informado em Início. A detecção de contêiner usa indícios locais. Se o app já estiver aberto na sessão, o GTK pode ativar a instância existente.

O instalador confere as somas, arquitetura, bibliotecas e símbolos com ldd -r e o carregador dinâmico. O modo `--check-runtime` verifica a versão do GTK sem abrir o catálogo e valida o lançador com GIO. A verificação detecta incompatibilidades, incluindo glibc antiga. Não baixa bibliotecas, não usa sudo e não altera a imagem do sistema. As somas permitem detectar danos e não atestam a origem do pacote.

Na validação local da alpha, o pacote x86_64 gerado no Ubuntu 24.04 referenciava símbolos até GLIBC_2.39. Confira `getconf GNU_LIBC_VERSION` no host. Se o carregador rejeitar o executável, gere outro pacote em uma caixa da mesma arquitetura com GTK 4.8+ e versões de glibc e GLib iguais ou anteriores às do host. Repita a verificação diretamente no host. Não copie a glibc da dev-box para o sistema.

## 3. Atualizar e remover

Feche o aplicativo e faça uma cópia do catálogo conforme a seção seguinte. Para atualizar, compile e extraia o **novo** pacote como acima. Na pasta extraída, use

```bash
./scripts/install.sh update
./scripts/install.sh verify
```

Para remover, execute `./scripts/install.sh remove` na pasta extraída ou na raiz do projeto. Os comandos verify e remove funcionam sem recompilar. Rodar install ou update na raiz do projeto recompila o release. Repita o mesmo PREFIX e XDG_DATA_HOME usados ao instalar.

O binário e o registro `.installapps.sha256` ficam em `~/.local/bin`. O lançador e o ícone ficam em `applications` e `icons/hicolor/scalable/apps` dentro de `$XDG_DATA_HOME` (padrão `~/.local/share`). O lançador usa o caminho absoluto entre aspas, inclusive quando há espaços. Para um prefixo alternativo use `PREFIX="/caminho/absoluto"` em todos os comandos. Neste modo o binário usa bin e os dois recursos usam share dentro do prefixo. O menu precisa conhecer essa pasta share. O caminho do executável não pode conter aspas duplas, barra invertida, crase, cifrão, porcentagem ou controles.

Se já instalou a versão antiga sem registro, confira e mova para uma pasta de reserva apenas o binário anterior, `applications/io.github.installapps.InstallApps.desktop` e `icons/hicolor/scalable/apps/io.github.installapps.InstallApps.svg`. O instalador recusa conflitos, links finais e arquivos modificados. Cada substituição usa renomeação no mesmo sistema de arquivos. Falhas durante a publicação ou verificação restauram as cópias anteriores. Queda de energia ou SIGKILL podem exigir recuperação manual das pastas temporárias .installapps.*.

## Dados e destinos

Os perfis, versões, contexto e histórico continuam em `$XDG_DATA_HOME/installapps`, por padrão `~/.local/share/installapps`. O programa não cria diretórios de configuração, cache ou estado sem necessidade. A remoção mantém o catálogo. Ao compartilhar dados com uma dev-box, confira se ambas usam a mesma pasta XDG. Com o app fechado, guarde uma cópia do diretório inteiro antes de abrir o catálogo com uma versão nova. A migração SQLite 002 ocorre na abertura. Binários antigos que só aceitam 001 não abrem o catálogo atualizado. A exportação JSON portátil não inclui os logs.

Cada versão mantém seu destino. **Ambiente atual** passa a significar o sistema principal ao abrir o aplicativo nativamente. Confira o plano novamente, especialmente para scripts antes usados dentro da dev-box. **Distrobox** usa a caixa vinculada ao script ou, na ausência de vínculo, a preferência do perfil. Vínculos ficam no catálogo privado e precisam ser configurados novamente após importar. Apagar o contexto local remove também esses vínculos. A instalação não inicia caixas nem altera essas escolhas.

A criação opcional exige Podman 5 local rootless e distrobox-create 1.8.1.2 no host, fora de contêiner. O adaptador recusa configurações adicionais de Distrobox que poderiam alterar o comando. A prévia exige nome livre e imagem identificada por registro, repositório e digest SHA-256. Após a aprovação pode haver download. Em caso de interrupção confira as imagens e caixas locais. O aplicativo não remove resíduos. A inicialização manual continua necessária para verificar o ambiente e executar scripts.
