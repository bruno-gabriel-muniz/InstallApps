# Regras comuns

Trabalhe no checkout local. Consulte AGENTS.md aplicável, .codex/checkpoint.md se existir, git status --short --branch, últimos commits e resumo dos diffs preparados e não preparados. A base 06e1e4b é uma referência histórica. Não reverta para ela. Preserve trabalho preexistente e confira se há uma tarefa anterior ainda aberta antes de mexer nos mesmos arquivos.

Use uma sessão e um agente. Leia só os trechos envolvidos. Não recupere conversas ou registros locais do Codex. Registre brevemente conclusão, testes, próximos passos e impedimentos no checkpoint após cada marco. Arquive o pedido desta etapa e as regras uma vez conforme AGENTS.md. Use Conventional Commits em inglês, commits locais por mudança coesa e sem push. Não inclua arquivos alheios, credenciais ou dados pessoais.

Contratos v1.4 e referência aprovada continuam congelados até Bruno aprovar explicitamente o diff correspondente. Se uma parte exigir extensão, produza a proposta mínima, continue os itens independentes e identifique a decisão pendente. Não simule recursos com opções inoperantes. Sem alterações na instalação pessoal, no host ou nos remotos para testes. Use prefixos, perfis e dados descartáveis.

Teste o comportamento alterado durante a etapa. Em entregas de código, execute as verificações exigidas pelo repositório, incluindo cobertura estrita na consolidação e os perfis LLVM das jornadas GTK pertinentes, com encerramento normal. A referência publicada registrou Core 97,40%, Infra 95,14%, Desktop 94,10%, workspace 94,88%. Pisos 97/95/95/95, alvos 99/97/97/97. Priorize cenários reais que faltam, sem excluir código ou mascarar falhas. Não atribua à etapa problemas anteriores sem comparar a base. Para texto isolado, valide links, comandos e formatação. Relate testes feitos, falhas, commits, como experimentar e pendências em poucas linhas.

## Decisões mais recentes

Este plano substitui o menu de cinco ações do pacote anterior. Duas ações principais para aplicativos da biblioteca, “Revisar instalação / atualização” e “Remover”. Uma única operação convergente deve instalar se ausente, atualizar se possível e necessário, e preservar o que está em dia. Nunca instalar e depois atualizar como duas etapas cegas. A checagem é interna ao fluxo. A revisão identifica o efeito previsto e mantém a autorização explícita. Não confunda atualizar um aplicativo com trocar automaticamente a revisão Bash salva ou com atualizar o próprio InstallApps.

O checkpoint único é .codex/checkpoint.md. Não arquive “Continue a tarefa” como novo pedido. Retome a etapa em curso sem reler o pacote inteiro. Use apenas o arquivo da etapa ativa e os anexos necessários. Não registre as prévias STAR no README ou no histórico público antes da aprovação individual. Use staging por caminho.
