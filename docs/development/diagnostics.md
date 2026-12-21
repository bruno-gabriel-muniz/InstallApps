# Diagnóstico do ambiente de desenvolvimento

Antes de compilar, testar a GUI, medir cobertura ou gerar um pacote, escolha o modo da tarefa na tabela. Use o resultado para corrigir o pré-requisito no ambiente indicado. Para revisão só de texto, confira os comandos pelos guias e scripts correspondentes.

Execute na raiz do checkout. Se Rust foi instalado localmente em `.tools`,
carregue `source .tools/env` na sessão antes da sondagem.

| Comando | O que verifica |
| --- | --- |
| `./scripts/doctor.sh` | Ambiente atual e integrações opcionais |
| `./scripts/doctor.sh --build` | Rust estável, toolchain C, GTK 4.8+ e bibliotecas nativas |
| `./scripts/doctor.sh --gui` | Pré-requisitos das jornadas GTK sob Xvfb e D-Bus |
| `./scripts/doctor.sh --coverage` | Compilação, jornadas GTK, cargo-llvm-cov e ferramentas LLVM |
| `./scripts/doctor.sh --package` | Release nativo, instalação temporária e AppImage em x86_64 |
| `./scripts/doctor.sh --storage` | Espaço, alvos especializados e potencial de recuperação |
| `./scripts/doctor.sh --help` | Sintaxe e códigos de saída |

`--json` funciona sozinho ou combinado com um modo. Nos modos de
ambiente, o objeto tem `schema_version` (inteiro, atualmente 1), `mode`
e `checks`. Cada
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
  na caixa. A versão de `uuid` no lockfile exige Rust 1.89 ou superior.
  A versão de referência é a fixada na [CI](../../.github/workflows/linux.yml).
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

## Armazenamento de desenvolvimento

Use `./scripts/doctor.sh --storage` antes de um build grande ou de uma
medição de cobertura, quando o espaço for relevante. O modo faz o
inventário do checkout e dos alvos. Com `--json`, os campos
`storage`, `artifacts` e `commands` trazem os totais em bytes, a
classificação dos caminhos e os comandos de prévia. As verificações
usuais do doctor fazem apenas as consultas de espaço pertinentes a cada
modo.

`./scripts/clean.sh` apresenta inventário e ajuda. Use `--status` só para
o inventário ou escolha `--coverage`, `--tests` ou `--packaging` com
`--dry-run` para conferir caminhos e motivos antes de remover. A remoção
requer conclusão registrada e trava exclusiva da execução. Alvos de
origem incerta, legados sem marcador, link para outro diretório, execução
ativa, com falha, interrompida ou explicitamente preservada ficam no
checkout. Relatórios, pacotes finais, ferramentas, perfis convencionais
e checkpoints ficam fora das categorias de descarte.

O inventário usa blocos alocados de `du -x`. Os totais por categoria são
calculados em consultas independentes e podem compartilhar blocos ou
hard links. O volume lógico da limpeza usa o tamanho aparente dos alvos
removidos. Espaço livre vem de `statvfs` e também varia com a atividade
no mesmo sistema de arquivos, snapshots e arquivos ainda abertos.

## Instrumentação LLVM e retomada

1. Rode `./scripts/doctor.sh --coverage` na caixa de desenvolvimento.
   Use os binários LLVM da toolchain Rust ativa. Se configurar `LLVM_COV`
   e `LLVM_PROFDATA`, ambos precisam corresponder à versão LLVM do Rust.
   O relatório LCOV completo é a verificação definitiva de compatibilidade.
   Para reproduzir a cobertura da CI, exporte
   `INSTALLAPPS_TEST_LIBFLATPAK=1` para o diagnóstico e para a medição.
   Sem a biblioteca, o teste nativo retorna cedo e o relatório de Infra
   pode ficar abaixo do piso. Use a libflatpak da distribuição da caixa.
   Se ela já estiver disponível em uma extração privada, use
   `LD_LIBRARY_PATH` apenas na sessão de validação. A biblioteca do host
   pode depender de versões diferentes das bibliotecas da caixa.
2. Execute `./scripts/coverage.sh --strict`. Anote o identificador
   `run.ID`. O alvo normal do Cargo pode continuar em uso. A instrumentação
   fica em `target/coverage-runs/run.ID`, com o alvo do workspace separado
   da compilação da jornada Distrobox. Dentro da execução, cada tentativa
   tem seu próprio diretório de perfis. Com a validação, publicação e
   registro de conclusão bem-sucedidos, o script remove o build do
   workspace e os builds da jornada Distrobox. O identificador das
   entradas, perfis, selos, logs e relatórios ficam disponíveis. Execute
   `./scripts/coverage.sh --strict --keep-artifacts` para manter os
   builds e permitir reutilização explícita depois do sucesso. A
   preservação continua valendo nas retomadas da mesma execução.
3. Se houver interrupção, confira se o processo terminou e repita
   `./scripts/coverage.sh --resume run.ID --strict` no mesmo checkout e
   ambiente. O script confere as entradas, os objetos instrumentados e
   as somas dos perfis e do LCOV da caixa. Etapas concluídas são
   reaproveitadas. Uma etapa interrompida grava em novo diretório.
4. Em caso de mudança de código, toolchain ou configuração, ou de
   incompatibilidade nas evidências seladas, inicie uma nova medição.
   Mantenha os arquivos anteriores para investigação. Saia de sessões
   que já carregaram `cargo llvm-cov show-env` antes de medir.

Se faltar um perfil GTK, confira a etapa indicada e o encerramento do
binário pelo Ctrl+Q. SIGKILL não descarrega os contadores do processo
interrompido. Um perfil escrito antes da conclusão da jornada também é
insuficiente. Para investigar um perfil suspeito, confira o arquivo no
diretório da tentativa e use `llvm-profdata merge -failure-mode=any`
com a mesma toolchain. O arquivo `reports/llvm.log` contém as mensagens
da exportação do workspace, quando ela chega a ser executada.

Cada publicação tem seu próprio diretório em `coverage/runs/`. Consulte
o caminho impresso pelo comando para evitar confundir o resumo vigente
com uma medição anterior. `python3 scripts/test-coverage.py` exercita
perfis ausentes, falhas LLVM, alterações no executável, reaproveitamento e
LCOV incompleto usando arquivos descartáveis.
