# Referência técnica
## Arquitetura

O núcleo síncrono independente de GTK controla os casos de uso. Infra depende do núcleo e concentra efeitos locais e HTTP. O desktop compõe ambos, mantém widgets na thread GTK e entrega trabalho bloqueante a outras threads. O lockfile fixa a resolução para o workspace inteiro. Desenvolvimento em Ubuntu 24.04 x86_64 com GTK 4.14.5 e Rust 1.100.1.

O módulo contracts reproduz os dois blocos Rust aprovados em ordem com rustfmt e derives mecânicos para comparação e persistência interna.

## Regras da fachada
Uma instância mantém uma trava de mutação, um plano por perfil e uma execução global. Geração e cabeça precisam coincidir. Alterações de contexto, atribuição e catálogo invalidam o plano. Salvar passa pela checagem local com alvo irrestrito. A compatibilidade efetiva é exigida ao executar. Arquivar preserva versões. Restaurar cria outra cabeça. A cópia valida referências e hashes antes de recriar IDs e commits.

O pedido contém pré-prompt opcional, dados marcados delimitados, objetivo, Bash base se houver e formato. Sem pré-prompt os fatos são ignorados. O modo automático recusa pedidos com o bloco de dados. Perguntas e texto puro permanecem como explicação até classificação humana.

O plano fixa as primeiras ocorrências em ordem. O digest usa JSON de estruturas ordenadas com digest vazio e SHA-256, após conferir hashes e histórico. A aprovação é removida antes da comparação. Cada etapa revalida geração, host, ambiente e versão. Pendente passa a em execução e ao resultado final. Em falha, cancelamento ou tempo esgotado, as seguintes são ignoradas. Falha ao registrar impede avanço.
