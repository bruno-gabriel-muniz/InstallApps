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

Veja a [referência técnica](DOCS.md), [navegação do projeto](DOCS-AGENTS.md)
e a [especificação original](specifications/InstallApps-DualShot.md).

## Primeiro uso seguro em até dez minutos
1. Crie o perfil Bruno. Em Agentes crie Meu chat, Manual, marque como padrão e salve.
2. Em Scripts crie Exemplo. Escolha explicitamente Ambiente atual. Confira se você está em contêiner.
3. Em Pedir à IA escreva “Prepare o app de exemplo”. Prepare e copie sem enviar a um serviço.
4. Digite a resposta abaixo, marque Tratar como Bash puro e analise.

```bash
printf '%s\n' 'Exemplo concluído'
```

5. Confira o código e as diferenças, use no editor e salve a versão 1 com Ctrl+S.
6. Com o script marcado use Adicionar a grupo e crie Essenciais. Marque o grupo, revise e confirme somente se reconhecer o comando.
7. Marque a autorização, execute e confira “Exemplo concluído”.
8. Em Perfis e arquivos exporte para um arquivo novo com final .installapps.json. Importe, confira o hash e abra com outro nome. Verifique conteúdo e histórico vazio. Para executar na cópia faça nova revisão.

Bash pode acessar a rede e seus arquivos. O InstallApps não desfaz alterações. Não execute código que não compreenda. O arquivo de perfil é texto legível e pode conter segredos digitados.

[Início](docs/inicio.png) · [Revisão](docs/revisao.png) · [Resultado](docs/resultado.png). Capturas do teste GTK em Xvfb.

## Instalação opcional no usuário
Para instalar o build de desenvolvimento e seu lançador use `./scripts/install.sh`. O prefixo padrão é ~/.local. Mantenha ~/.local/bin no PATH da sessão gráfica. O lançador usa o comando installapps. Remova os três arquivos instalados com `./scripts/install.sh remove`. Os perfis ficam em $XDG_DATA_HOME/installapps (padrão ~/.local/share/installapps) e permanecem intactos. Para outro prefixo passe o mesmo PREFIX absoluto nos dois comandos.

## Testar
Use usuário comum e porta 127.0.0.1:11434 livre. O driver exige bind exclusivo para o servidor Ollama descartável e falha se outro serviço estiver ativo. No Ubuntu 24.04 instale para os testes xvfb, xauth, dbus-x11, at-spi2-core, python3-pyatspi, python3-gi, gir1.2-gtk-4.0 e xdotool. ImageMagick é opcional para capturas.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./scripts/test-e2e.sh
```

Atalhos incluem Alt+1…7 para seções, Ctrl+N para criar, Ctrl+S para salvar, Alt+↑ ou Alt+↓ para ordenar uma fila, Esc para voltar, F1 para ajuda.

Para medir cobertura instale `rustup component add llvm-tools-preview` e `cargo install cargo-llvm-cov --version 0.9.4 --locked`. Rode `./scripts/coverage.sh`. O relatório fica em coverage/ com resumo, tabela e LCOV. O script inclui o aplicativo instrumentado no teste gráfico.

Na execução direta, use Linux com /proc e suporte a memfd e selos. Essa proteção mantém os bytes revisados estáveis. O restante do sistema continua acessível ao script.
