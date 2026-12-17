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
