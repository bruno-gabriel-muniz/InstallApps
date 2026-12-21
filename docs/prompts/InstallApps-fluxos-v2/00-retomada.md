# 00 • Instalação única da retomada

Na raiz do InstallApps, leia o AGENTS.md vigente, confira a branch, HEAD, git status --short e .codex/checkpoint.md, se houver. Preserve uma tarefa em curso. Se o checkpoint for de outra tarefa aberta, mantenha-o intacto e peça que Bruno escolha qual seguir antes de começar 01.

A regra nova já foi redigida. Defina PACOTE como o caminho da pasta deste arquivo. Execute git apply --check "$PACOTE/retomada.patch" e, em caso de sucesso, git apply "$PACOTE/retomada.patch". Se git apply --reverse --check indicar que já está aplicada, pule a aplicação. Havendo conflito, preserve o arquivo e mostre a divergência da seção Checkpoints. Não copie o arquivo inteiro sobre edições locais e não crie outro caminho de checkpoint.

Confira git diff --check, a seção instalada e git check-ignore .codex/checkpoint.md. A regra já existe no .gitignore de 06e1e4b. Teste em diretório descartável a gravação atômica e a leitura de um exemplo incompleto, sem tocar em um checkpoint real. Faça commit local específico das mudanças desta etapa, isolando edições preexistentes. Não afirme ter testado uma retomada real entre sessões se apenas simulou.

Aplique as regras já nesta sessão. Ao iniciar 01, grave o primeiro checkpoint antes de editar. Exemplo de campos abaixo. Use valores reais.

- Objetivo e limite da tarefa
- Etapa atual e arquivo de instruções relativo ao repositório
- Branch e HEAD
- O que ficou pronto e commits
- Mudanças locais da tarefa e alterações preexistentes a preservar
- Testes, revisão testada e resultado
- Decisões pendentes ou bloqueios
- Próxima ação concreta

Se a execução for interrompida entre duas gravações, reconcilie a nota com o Git antes de prosseguir. Nunca adicione o checkpoint ao commit.
