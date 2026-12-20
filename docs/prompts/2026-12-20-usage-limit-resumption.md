# InstallApps — Retomada após esgotamento da franquia

A sessão anterior foi interrompida pelo esgotamento
do limite de utilização de cinco horas do Codex.

Retome a tarefa anterior a partir do último estado
disponível, preservando integralmente o progresso.

## 1. Recuperação do contexto

Consulte, nesta ordem:

- AGENTS.md e instruções específicas aplicáveis.
- .codex/checkpoint.md, caso existente.
- git status, git diff e git diff --cached.
- Histórico dos commits recentes.
- Prompts originais e complementares da tarefa atual
  registrados em docs/prompts/.

Identifique:

- Etapas concluídas.
- Alterações parcialmente implementadas.
- Alterações ainda não commitadas.
- Testes executados e resultados válidos.
- Pendências e impedimentos.
- Próxima ação necessária.

Valide o checkpoint contra o estado real do projeto.

Caso o checkpoint esteja ausente ou desatualizado,
reconstrua o progresso utilizando os arquivos,
commits e especificações disponíveis.

Não descarte alterações locais.
Não reinicie atividades já concluídas.
Não confunda alterações preexistentes do usuário
com alterações da tarefa.

## 2. Objetivos da tarefa interrompida

Continue os requisitos dos prompts anteriores,
incluindo:

- Correção do catálogo Flatpak e processamento
  de metadados AppStream superiores a 32 MiB.
- Separação dos limites de cache e processamento.
- Melhoria das mensagens de diagnóstico.
- Simplificação da utilização das operações individuais.
- Melhoria da usabilidade do editor e da biblioteca.
- Simplificação da instalação e atualização.
- Identificação das compilações.
- Empacotamento AppImage.
- Planejamento da autoatualização.
- Diagramas Mermaid e atualização da documentação.
- Proposta dos contratos v1.5, quando necessária.
- Ampliação da cobertura de testes.

Considere essa lista uma referência de recuperação.
Consulte os requisitos detalhados originais conforme
necessário.

## 3. Metas de cobertura vigentes

Preserve as metas definidas no complemento mais recente:

| Camada    | Mínimo | Objetivo |
|-----------|--------|----------|
| Core      | 97%    | 99%      |
| Infra     | 95%    | 97%      |
| Desktop   | 95%    | 97%      |
| Workspace | 95%    | 97%      |

Priorize testes comportamentais, regressões,
condições de fronteira e cenários reais.

Não reduza artificialmente os critérios de qualidade.

## 4. Eficiência e gestão de contexto

- Preserve as configurações atuais de Sol Medium.
- Execute diretamente tarefas simples.
- Utilize especialistas somente quando necessário.
- Priorize um especialista por vez.
- Evite investigações duplicadas.
- Consulte apenas os trechos relevantes dos documentos.
- Não carregue todo o histórico de desenvolvimento.
- Evite saídas excessivamente extensas de comandos.
- Reutilize evidências válidas sobre código inalterado.
- Execute testes direcionados durante o desenvolvimento.
- Consolide as verificações globais ao finalizar etapas
  relevantes.

## 5. Continuidade

Atualize .codex/checkpoint.md após cada etapa
significativa enquanto houver trabalho pendente.

Registre especialmente:

- Objetivo e referências aos prompts.
- Commits realizados.
- Alterações locais pendentes.
- Testes concluídos.
- Cobertura atual.
- Próxima ação concreta.

Mantenha o checkpoint conciso e suficiente para
retomada em outra sessão.

Não dependa de um aviso do usuário sobre a franquia
para preservar o progresso.

## 6. Finalização

Preserve os contratos públicos v1.4.

Realize commits incrementais seguindo Conventional Commits.

Atualize a documentação e o histórico dos prompts.

Remova o checkpoint somente após a conclusão da tarefa.

Não realize push.

Ao finalizar, apresente:

- Progresso recuperado da sessão anterior.
- Trabalho realizado nesta sessão.
- Cobertura por camada.
- Testes e verificações.
- Commits realizados.
- Pendências e limitações restantes.
- Consumo incremental, quando disponível.

Prossiga autonomamente após recuperar o contexto.
Não aguarde confirmação intermediária, salvo quando
houver uma decisão que exija autorização explícita
do usuário.
