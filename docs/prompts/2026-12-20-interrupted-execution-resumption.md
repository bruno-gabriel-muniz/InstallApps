# InstallApps — Retomada de execução interrompida

A execução anterior foi interrompida pelo esgotamento da
janela de utilização de 5 horas do Codex.

Recupere o progresso existente e continue a implementação
até concluir os requisitos pendentes.

## 1. Recuperação de contexto

Leia somente o necessário, nesta ordem:

1. AGENTS.md e instruções aplicáveis.
2. .codex/checkpoint.md, caso exista.
3. git status --short.
4. git log -10 --oneline.
5. git diff --stat e git diff --cached --stat.
6. Prompts mais recentes relacionados à tarefa em docs/prompts/.
7. Trechos específicos dos arquivos em implementação.

O último commit de referência conhecido no GitHub é 5318ac7,
correspondente à GUI v0.4 e aos contratos v1.4.

Considere que podem existir commits locais posteriores,
arquivos novos e alterações ainda não commitadas.

Identifique o que foi concluído, o que está parcialmente
implementado e o que permanece pendente.

Preserve todo o progresso válido da execução anterior,
inclusive alterações não commitadas.

Não utilize git reset, git clean ou restaurações indiscriminadas.

Apresente um resumo breve do estado recuperado e prossiga
automaticamente com a execução.

## 2. Escopo da tarefa

Recupere os requisitos integrais dos prompts originais.
Utilize a lista abaixo como referência complementar.

### Prioridade 1 — Catálogo Flatpak

- Corrigir a leitura dos metadados AppStream do Flathub.
- Investigar a utilização compartilhada do limite de 32 MiB.
- Suportar catálogos reais, incluindo XML de 52 MiB e
  arquivos gzip de aproximadamente 12 MiB.
- Separar os limites de armazenamento, entrada compactada
  e conteúdo descompactado.
- Preservar limites de segurança, cancelamento e validações.
- Melhorar os diagnósticos e as mensagens apresentadas na GUI.
- Adicionar testes de regressão representativos.

O ambiente real possui 3.597 aplicativos disponíveis no
Flathub do usuário, incluindo com.visualstudio.code.

A libflatpak está disponível no Bazzite, mas não foi
encontrada diretamente na dev-box.

### Prioridade 2 — Interface gráfica

- Melhorar a descoberta das operações de instalação,
  verificação e desinstalação.
- Facilitar o gerenciamento de scripts pela tela Explorar.
- Explicar operações indisponíveis e seus requisitos.
- Simplificar a declaração e confirmação de capacidades.
- Preservar as três colunas, responsividade, temas e ações fixas.
- Manter as garantias de revisão e consentimento dos contratos v1.4.

### Prioridade 3 — Distribuição e atualização

- Simplificar a primeira instalação e as atualizações.
- Preservar o instalador nativo existente.
- Diferenciar versão, compilação e commit do executável.
- Facilitar a identificação de instalações desatualizadas.
- Avaliar e implementar o suporte a AppImage conforme o
  escopo autorizado no prompt original.
- Planejar a possibilidade de o InstallApps atualizar a si
  próprio, preservando segurança e recuperação de falhas.

### Prioridade 4 — Documentação

Atualizar o README e a documentação com diagramas Mermaid
baseados na implementação real.

Incluir:

- Arquitetura do software.
- Relacionamentos do banco de dados.
- Organização dos agentes de desenvolvimento.
- Ciclo de vida dos scripts.
- Fluxos de instalação e atualização.

Manter a documentação acessível a usuários iniciantes
e útil para colaboradores técnicos.

## 3. Cobertura de testes

As novas metas de cobertura de linhas são:

| Componente | Mínimo | Objetivo |
|------------|--------|----------|
| Core       | 97%    | 99%      |
| Infra      | 95%    | 97%      |
| Desktop    | 95%    | 97%      |
| Workspace  | 95%    | 97%      |

A última medição conhecida antes desta tarefa foi:

- Core: 97,00%
- Infra: 93,38%
- Desktop: 87,68%
- Workspace: 90,74%

Priorize testes comportamentais, regressões, tratamento
de erros, casos extremos e integração entre componentes.

Não manipule os indicadores de cobertura por meio de:

- Exclusões artificiais de código.
- Testes sem asserções relevantes.
- Redução dos limites estabelecidos.
- Remoção de funcionalidades.
- Alterações injustificadas no código de produção.

Preserve a coleta LLVM das jornadas GTK e o encerramento
adequado das aplicações instrumentadas.

Atualize os verificadores automáticos de cobertura e a
documentação quando os novos mínimos forem atingidos.

## 4. Economia de contexto e utilização

Esta tarefa já atravessou mais de uma janela de utilização
do Codex. Trabalhe com eficiência.

- Utilize preferencialmente um único agente.
- Acione especialistas somente para necessidades concretas.
- Evite duplicação de contexto entre agentes.
- Não releia integralmente arquivos já analisados sem necessidade.
- Prefira pesquisas direcionadas e intervalos específicos.
- Não carregue históricos completos de sessões anteriores.
- Resuma saídas extensas de ferramentas.
- Execute testes direcionados durante o desenvolvimento.
- Reserve a validação integral para a consolidação das etapas.
- Reaproveite evidências válidas quando a implementação
  correspondente permanecer inalterada.
- Evite repetições desnecessárias de capturas e jornadas GTK.

## 5. Persistência do progresso

Crie ou atualize .codex/checkpoint.md após cada etapa
significativa e antes de operações demoradas.

O checkpoint deverá registrar de maneira concisa:

- Objetivo atual.
- Commit de referência.
- Etapas concluídas.
- Arquivos modificados.
- Decisões técnicas.
- Testes executados e resultados.
- Cobertura mais recente.
- Problemas encontrados.
- Próxima ação concreta.
- Requisitos ainda pendentes.

Mantenha o checkpoint suficientemente pequeno para permitir
que outra sessão retome o trabalho com baixo consumo de contexto.

Não versione o checkpoint temporário.

## 6. Arquitetura e versionamento

- Respeite as instruções do AGENTS.md.
- Preserve os contratos públicos v1.4 aprovados.
- Caso sejam necessários novos contratos, documente a proposta
  v1.5 e aguarde aprovação para as alterações contratuais.
- Continue as demais atividades independentes.
- Preserve alterações preexistentes do usuário.
- Registre os prompts relevantes conforme as regras do projeto.
- Realize commits incrementais seguindo Conventional Commits.
- Não execute git push.

## 7. Critérios de conclusão

Antes de encerrar, verifique:

- Requisitos funcionais implementados.
- Testes unitários e de integração.
- Jornadas GTK aplicáveis.
- Cobertura consolidada.
- Rustfmt, Clippy e Rustdoc.
- Compilação release.
- Empacotamento e instalação em ambiente temporário.
- Documentação atualizada.
- Integridade dos contratos públicos.

Se alguma meta permanecer pendente, registre a causa concreta
e o trabalho necessário para alcançá-la.

Ao finalizar, apresente:

1. Progresso recuperado da sessão anterior.
2. Alterações realizadas nesta sessão.
3. Cobertura anterior e atual por componente.
4. Resultados das validações.
5. Commits realizados.
6. Pendências e decisões arquiteturais.
7. Comandos necessários para atualizar minha instalação.
8. Consumo incremental, somente se disponível diretamente.

Remova o checkpoint temporário apenas após concluir efetivamente
a tarefa.

Comece imediatamente pela recuperação do estado local e
continue a partir da primeira pendência identificada.
