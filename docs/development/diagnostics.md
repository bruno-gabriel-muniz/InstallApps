# Diagnóstico do ambiente de desenvolvimento

Execute na raiz do checkout. Se Rust foi instalado localmente em `.tools`,
carregue `source .tools/env` na sessão antes da sondagem.

| Comando | O que verifica |
| --- | --- |
| `./scripts/doctor.sh` | Ambiente atual e integrações opcionais |
| `./scripts/doctor.sh --build` | Rust estável, toolchain C, GTK 4.8+ e bibliotecas nativas |
| `./scripts/doctor.sh --gui` | Pré-requisitos das jornadas GTK sob Xvfb e D-Bus |
| `./scripts/doctor.sh --coverage` | Compilação, jornadas GTK, cargo-llvm-cov e ferramentas LLVM |
| `./scripts/doctor.sh --package` | Release nativo, instalação temporária e AppImage em x86_64 |
| `./scripts/doctor.sh --help` | Sintaxe e códigos de saída |

`--json` funciona sozinho ou combinado com um modo. O objeto tem
`schema_version` (inteiro, atualmente 1), `mode` e `checks`. Cada
verificação tem `id`, `status`, `reason`, `requirement`, `scope`,
`activity`, `detail` e `action`. Para automação, use `status`,
`reason`, `requirement` e `scope` em vez de interpretar as mensagens.

- **OK** indica que a sondagem passou. **WARN** indica um recurso opcional
  indisponível ou uma condição que merece atenção. **ERROR** bloqueia o
  modo. **SKIP** registra uma sondagem fora do escopo ou sem pré-requisito.
- O processo retorna **0** sem impedimentos, **1** com impedimentos e
  **2** com argumentos inválidos ou erro interno. No caso 2, a mensagem
  vai para stderr.
- `missing` indica ausência constatada, `unavailable` indica acesso ou
  sondagem malsucedida, e `incompatible` indica incompatibilidade observada.

## Host e caixa de desenvolvimento

Rode os modos de build, GUI, cobertura e empacotamento onde as respectivas
tarefas serão executadas. Os escopos `current`, `development` e `host`
indicam o ambiente que deve ser conferido. A sondagem só inspeciona o
ambiente atual. Para usar Flatpak e Distrobox no sistema principal, repita
o modo padrão no terminal do host. Esse modo verifica a presença dos
executáveis e tenta carregar a libflatpak. SQLite é compilado via
`rusqlite` e a integração Ollama é opcional. A sondagem não inicia
serviços nem consulta modelos.

- Para problemas em GTK, verifique `pkg-config --print-errors --exists gtk4`
  na caixa. O piso de Rust da sondagem corresponde à edição 2024. A versão
  de referência para o lockfile é a fixada na [CI](../../.github/workflows/linux.yml).
- Para falhas nas jornadas, confira a introspecção GDK 4 e pyatspi em
  `/usr/bin/python3` e confira se `locale charmap` informa UTF-8. Elas
  criam a própria sessão X11 e D-Bus, mesmo se o host tiver sessão Wayland. Consulte os
  [pré-requisitos](testing.md#preparar-os-testes).
- Para a instalação do pacote no host, use os requisitos do
  [guia de instalação](../user/installation.md#requisitos-e-compatibilidade).
  O modo de empacotamento verifica ferramentas no ambiente de compilação.
  Os scripts de empacotamento verificam as somas e os executáveis gerados.
- Use `python3 scripts/test-doctor.py` para validar o diagnóstico com
  ferramentas simuladas. ShellCheck é opcional.
