# InstallApps — Etapa 02A
## Diagnóstico, observabilidade e eficiência dos agentes

O objetivo desta etapa é melhorar o próprio processo de
desenvolvimento do InstallApps, reduzindo falhas ambientais,
investigações redundantes, consumo desnecessário de contexto
e dificuldades de acompanhamento.

A etapa 01 foi concluída no commit dc1ba1e.

Esta tarefa antecede a revisão documental da etapa 02.

## 1. Recuperação inicial

Leia:

- AGENTS.md
- DOCS-AGENTS.md
- .codex/checkpoint.md, caso exista.
- Os scripts existentes relacionados ao ambiente de
  desenvolvimento, testes, cobertura e empacotamento.

Consulte apenas as seções relevantes da documentação.

Preserve os contratos públicos v1.4, a implementação atual
e as alterações locais preexistentes.

Utilize um único agente inicialmente.

## 2. Implementar scripts/doctor.sh

Crie um diagnóstico modular do ambiente de desenvolvimento.

Antes de implementar, identifique verificações já existentes
para evitar duplicação de código e responsabilidades.

Ofereça os seguintes modos:

./scripts/doctor.sh
./scripts/doctor.sh --build
./scripts/doctor.sh --gui
./scripts/doctor.sh --coverage
./scripts/doctor.sh --package
./scripts/doctor.sh --json
./scripts/doctor.sh --help

Permita combinar --json com os modos específicos.

O diagnóstico deve ser rápido, modular, reproduzível,
adequado ao consumo por humanos e agentes.

### Ambiente

Verifique quando pertinente:

- Distribuição e versão.
- Arquitetura.
- Ambiente nativo ou contêiner.
- Presença de Distrobox.
- Disponibilidade de diretórios temporários.
- Espaço livre relevante.
- Permissões necessárias.
- Variáveis de ambiente indispensáveis.

Diferencie dependências do sistema principal e da caixa
de desenvolvimento.

### Compilação

Verifique:

- Rust.
- Cargo.
- Clippy.
- Rustfmt.
- Compilador C.
- pkg-config.
- GTK4.
- Bibliotecas nativas exigidas pelo projeto.
- Compatibilidade com as versões mínimas documentadas.

### Integrações

Verifique conforme a finalidade da tarefa:

- Flatpak.
- libflatpak carregável.
- Git.
- SQLite.
- Podman.
- Distrobox.
- Dependências de integração com IA.

Diferencie dependências obrigatórias, opcionais e
necessárias apenas para funcionalidades específicas.

Não considere a ausência de uma integração opcional
como bloqueio geral.

### Testes

Verifique:

- Python.
- Dependências utilizadas pelas jornadas GTK.
- AT-SPI.
- D-Bus.
- Xvfb, quando exigido.
- Ferramentas LLVM.
- cargo-llvm-cov.
- llvm-profdata.
- Disponibilidade dos diretórios de instrumentação.
- Possíveis conflitos entre builds convencionais e
  instrumentados.

### Distribuição

Verifique os requisitos efetivos dos scripts de:

- Compilação release.
- Empacotamento nativo.
- Geração de AppImage.
- Instalação temporária.
- Verificação dos artefatos.

### Comportamento

Cada verificação deve apresentar um dos seguintes estados:

- OK
- WARN
- ERROR
- SKIP

Diferencie indisponibilidade, incompatibilidade e ausência
de uma dependência.

Para cada problema, informe resumidamente:

- O que foi detectado.
- Qual atividade é afetada.
- Como investigar ou resolver.
- Em qual ambiente a correção deve ocorrer.

Defina códigos de saída documentados:

0 — Nenhum impedimento para o modo solicitado.
1 — Dependência obrigatória ausente ou incompatível.
2 — Argumentos inválidos ou falha interna do diagnóstico.

O modo JSON deverá produzir dados estruturados válidos,
com esquema simples e estável.

O diagnóstico não deve:

- Instalar ou remover pacotes.
- Solicitar privilégios administrativos.
- Alterar configurações do usuário.
- Iniciar contêineres.
- Executar scripts da biblioteca.
- Consultar serviços externos automaticamente.
- Expor credenciais, tokens ou variáveis sensíveis.
- Descartar artefatos existentes.

Evite criar uma infraestrutura excessivamente complexa
para esse diagnóstico.

## 3. Melhorar a infraestrutura de cobertura

Investigue os problemas encontrados nas execuções anteriores.

- Perda de perfis LLVM após encerramento inadequado.
- Sobrescrita de binários instrumentados.
- Consulta de perfis no diretório incorreto.
- Consolidação de resultados incompletos.
- Dependências nativas indisponíveis durante a medição.

Aproveite as verificações e soluções existentes.

Garanta, quando ainda necessário:

- Diretórios independentes para builds instrumentados.
- Identificação inequívoca dos artefatos utilizados.
- Verificação da presença dos perfis esperados.
- Encerramento adequado das jornadas GTK.
- Detecção de resultados incompatíveis ou incompletos.
- Mensagens claras para diagnóstico.
- Reaproveitamento seguro de evidências válidas.

Não altere os mínimos de cobertura.

| Camada | Mínimo | Objetivo |
|--------|--------|----------|
| Core | 97% | 99% |
| Infra | 95% | 97% |
| Desktop | 95% | 97% |
| Workspace | 95% | 97% |

Não crie mecanismos para excluir artificialmente linhas,
arquivos ou componentes da medição.

## 4. Atualizar permanentemente o AGENTS.md

Adicione as seções seguintes ao AGENTS.md principal.

Preserve o idioma e o estilo das instruções existentes.

Evite redundâncias com regras já implementadas.

### Development Diagnostics

- Run the smallest relevant diagnostic mode before tasks
  requiring compilation, GUI testing, coverage or packaging.
- Skip environment diagnostics for documentation-only work
  unless a relevant command must be verified.
- Reuse diagnostic results throughout the current task
  while the relevant environment remains unchanged.
- Do not repeatedly investigate known environmental issues.
- Distinguish host and container dependencies.
- Report actionable blockers and continue independent work.
- Never install system dependencies without authorization.

### Execution Objectives and Progress

- Before substantial work, communicate a concise list of
  observable objectives and their completion criteria.
- Organize work into a small number of meaningful stages.
- Explain the current objective, its purpose and the
  expected result before starting each significant stage.
- Report meaningful discoveries, implementation decisions,
  failures and changes of direction as they occur.
- Explain relevant decisions through technical evidence,
  constraints and consequences.
- Communicate progress using completed objectives whenever
  practical, such as "Objective 2/4".
- Avoid invented progress percentages and unsupported
  estimates of completion time.
- Avoid narrating individual commands, routine file reads
  and minor edits.
- During long-running work, provide concise updates when
  meaningful progress or relevant changes occur.
- Communicate in Brazilian Portuguese unless requested
  otherwise.
- Keep working autonomously within the authorized scope.

### Error Reporting and Recovery

- Identify relevant errors encountered throughout execution,
  including those successfully resolved.
- Group repeated occurrences of the same underlying issue.
- Distinguish pre-existing defects, implementation mistakes,
  environmental problems, tool limitations and test failures.
- Record the observed symptom, confirmed or suspected cause,
  corrective action and verification result.
- Clearly distinguish confirmed causes from hypotheses.
- Report persistent warnings and unresolved risks.
- Avoid reproducing extensive logs or sensitive information.
- Preserve useful lessons in the appropriate development
  documentation when they can prevent recurring failures.

### Final Execution Report

For substantial tasks, provide a concise final report with
the following sections when applicable:

1. Objectives and completion status.
2. Implemented changes.
3. Relevant technical decisions and justifications.
4. Errors encountered and corrective actions.
5. Validation results.
6. Coverage before and after implementation.
7. Remaining limitations and risks.
8. Commits and repository status.
9. Available incremental usage metrics.
10. Recommended next objective.

Report failed checks even when the implementation was
committed successfully.

Never claim successful validation without supporting
evidence.

Omit irrelevant sections for small tasks.

## 5. Melhorar o checkpoint

Preserve o mecanismo implementado na etapa 00.

Acrescente ao checkpoint, quando relevante:

- Objetivos planejados.
- Objetivos concluídos.
- Objetivo em execução.
- Próximo objetivo.
- Problemas relevantes já resolvidos.
- Problemas ainda pendentes.
- Diagnósticos ambientais reutilizáveis.
- Artefatos de validação ainda válidos.

Mantenha o checkpoint compacto, preferencialmente com
até 350 palavras.

Não registre históricos completos, raciocínio interno,
credenciais ou saídas extensas de ferramentas.

Mantenha a possibilidade de retomada com a instrução:

"Continue a tarefa."

## 6. Documentação técnica

Crie, se adequado à organização existente:

docs/development/diagnostics.md

Documente:

- Utilização do doctor.sh.
- Modos disponíveis.
- Interpretação dos resultados.
- Diferenças entre host e Distrobox.
- Soluções para problemas recorrentes.
- Diagnóstico de instrumentação LLVM.
- Procedimento de recuperação de medições interrompidas.

Atualize os índices existentes.

Mantenha o AGENTS.md compacto, referenciando documentação
detalhada quando necessário.

## 7. Validação

Teste o diagnóstico utilizando ambientes simulados e
diretórios temporários.

Inclua cenários de:

- Dependência disponível.
- Dependência ausente.
- Versão incompatível.
- Dependência opcional ausente.
- Ambiente incompleto.
- Caminhos contendo espaços.
- Variáveis ausentes.
- Saída JSON.
- Argumentos inválidos.
- Falha de ferramentas externas.
- Perfis LLVM incompletos.
- Artefatos incompatíveis.

Utilize ShellCheck quando disponível.

Não exija a instalação de novas ferramentas exclusivamente
para executar essas verificações.

Execute as validações pertinentes às mudanças realizadas.

Caso altere a infraestrutura de cobertura, valide seu
funcionamento com a medição consolidada correspondente.

## 8. Economia de contexto

Não carregue todas as especificações do pacote de fluxos.

Não releia históricos completos das sessões anteriores.

Evite comandos redundantes e saídas excessivas.

Não utilize subagentes sem necessidade concreta.

Reaproveite evidências válidas.

Priorize soluções simples, determinísticas e reutilizáveis.

## 9. Encerramento

Arquive este pedido integral conforme AGENTS.md.

Realize commits incrementais seguindo Conventional Commits.

Não execute git push.

Não avance automaticamente para a etapa 02.

Utilize nesta própria execução o novo modelo de comunicação
por objetivos e o novo padrão de relatório final.

Informe também eventuais oportunidades adicionais de
redução de consumo identificadas durante a implementação.
