# Referência técnica
## Arquitetura

O núcleo síncrono independente de GTK controla os casos de uso. Infra depende do núcleo e concentra efeitos locais e HTTP. O desktop compõe ambos, mantém widgets na thread GTK e entrega trabalho bloqueante a outras threads. O lockfile fixa a resolução para o workspace inteiro. Desenvolvimento em Ubuntu 24.04 x86_64 com GTK 4.14.5 e Rust 1.100.1.

O módulo contracts reproduz os dois blocos Rust aprovados em ordem com rustfmt e derives mecânicos para comparação e persistência interna.

## Regras da fachada
Uma instância mantém uma trava de mutação, um plano por perfil e uma execução global. Geração e cabeça precisam coincidir. Alterações de contexto, atribuição e catálogo invalidam o plano. Salvar passa pela checagem local com alvo irrestrito. A compatibilidade efetiva é exigida ao executar. Arquivar preserva versões. Restaurar cria outra cabeça. A cópia valida referências e hashes antes de recriar IDs e commits.

O pedido contém pré-prompt opcional, dados marcados delimitados, objetivo, Bash base se houver e formato. Sem pré-prompt os fatos são ignorados. O modo automático recusa pedidos com o bloco de dados. Perguntas e texto puro permanecem como explicação até classificação humana.

O plano fixa as primeiras ocorrências em ordem. O digest usa JSON de estruturas ordenadas com digest vazio e SHA-256, após conferir hashes e histórico. A aprovação é removida antes da comparação. Cada etapa revalida geração, host, ambiente e versão. Pendente passa a em execução e ao resultado final. Em falha, cancelamento ou tempo esgotado, as seguintes são ignoradas. Falha ao registrar impede avanço.

## Persistência
A migração 001 cria profiles com catálogo, geração e contexto em coluna separada, versions imutáveis por perfil e runs por execução. A conexão habilita chaves estrangeiras. Um bloqueio exclusivo de arquivo precede a recuperação de execuções interrompidas. A ordem de inserção resolve empates de segundo. Falha de gravação desfaz a transação.

O Git bare por UUID usa ambiente limpo, identidade técnica, sem modelos, filtros, assinatura ou hooks. O commit com script.sh e metadata.json precede a transação. O pai vem da cabeça SQLite. Em falha pode sobrar uma referência órfã. O próximo salvamento do script a substitui usando o pai confirmado. Não faça coleta de objetos manualmente.

## Arquivo portátil
[Exemplo mínimo validado](docs/example.installapps.json). JSON UTF-8 v1 com campos fechados. model nulo identifica manual. Cada script inclui head e versões da mais antiga à mais recente, com destino, metadados e SHA-256. Grupos contêm IDs em ordem. Máximo de 16 MiB, 500 scripts, 2000 versões, 200 grupos e 50 agentes. Publicação por temporário na mesma pasta sem substituir. A leitura recusa links finais, arquivos especiais, campos extras e versões desconhecidas. O hash cobre os mesmos bytes decodificados. Sem contexto, histórico de execuções ou OIDs.

## Integração
Ollama usa GET /api/tags e POST /api/chat sem proxy, repetição nem redirecionamento, somente em http://127.0.0.1:11434. Limites de conexão 5 s, chamada 120 s, HTTP 2 MiB e texto 512 KiB. O cancelamento abandona a espera. A tarefa HTTP pode terminar depois. A [FAQ](https://docs.ollama.com/faq) descreve OLLAMA_NO_CLOUD. O cliente não consegue atestar a configuração do servidor e bloqueia o envio automático do bloco de contexto. Um novo provedor exigiria primeiro aprovar extensão de Provider, adaptar o DTO e testar AgentClient.

Regressão de reabertura imediata com descritor duplicado durante criação de processo. O fechamento implícito do original podia manter o bloqueio até o último descritor fechar. Db agora desbloqueia explicitamente ao sair. A segunda instância continua impedida enquanto a primeira vive.
