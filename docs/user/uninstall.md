# Desinstalar o InstallApps

Conclua as operações e feche as janelas do InstallApps. No host, execute
na raiz do projeto ou do pacote extraído

```bash
./install.sh --check
./install.sh --uninstall
```

Repita o `PREFIX` e o `XDG_DATA_HOME` usados na instalação. O instalador
remove o executável, o ícone, o lançador e o registro da instalação
gerenciada. O catálogo SQLite, os perfis, as preferências, os scripts,
o histórico Git, as exportações, os dados privados e a última cópia de
recuperação permanecem no disco.

O instalador recusa conflitos com arquivos externos ou modificados.
Use `./install.sh --diagnose` para localizar atalhos de outras
instalações, inclusive exportações de Distrobox. Confira a origem de
cada entrada antes de removê-la. [Diagnóstico do menu](troubleshooting.md)
