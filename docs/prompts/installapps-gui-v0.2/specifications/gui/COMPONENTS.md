# Componentes compartilhados

A implementação deve concentrar regras de layout e estados em componentes pequenos usados pelas telas existentes. Não imponha novos nomes públicos de Rust para abstrações puramente visuais.

| Componente | Forma e comportamento |
|---|---|
| Estrutura da janela | Barra superior, navegação, duas áreas homogêneas, rodapé. A área contextual vazia existe sem conteúdo. |
| Navegação | Sete entradas alinhadas, seleção persistente, atalhos e indicador adicional além da cor. Logo real e perfil na barra superior. |
| Cabeçalho de seção | Título único, breve orientação se necessária, ação principal próxima. |
| Grupo de ações | Alinhamento inicial, largura natural, espaçamento constante, quebra de linha. Evitar centralização em superfícies largas. |
| Botão principal | Fundo de destaque e contraste de texto. Uma ação predominante por tarefa ou painel. Ações concorrentes em hierarquia clara. |
| Botão secundário | Fundo secundário, texto legível, contorno quando necessário. Mesmo estilo em todas as telas. |
| Link de ação | Ação menos frequente, rótulo explícito, alvo de interação confortável, foco visível. |
| Botão destrutivo | Texto/indicador de risco e confirmação quando aplicável. Não depender apenas da cor. |
| Item de lista/cartão | Nome e metadados próximos, ações alinhadas junto ao conteúdo. Limite físico da coluna; foco/seleção visual e acessível. |
| Campo/seleção | Rótulo imediatamente acima ou ao lado; largura coerente; descrição e erro perto do campo. Seletor da Distrobox mostra nome e estado. |
| Checkbox/lista de dados | Opção + valor exato, foco e marca clara. Selecionar tudo/Desmarcar tudo junto ao cabeçalho em listas longas. Indisponíveis não marcáveis. |
| Painel contextual | Conteúdo de um único item ou tarefa. Pode alternar ou esvaziar com proteção de rascunho. Sem contexto → fundo externo. |
| Editor Bash / diff | Monoespaçado, seleção/cópia/colar, undo/redo, indentação, quebra opcional, scroll independente. Diff mostra +/− e texto, sem depender de cor. |
| Saída/log | Monoespaçado, rótulo de stdout/stderr, copiar, pausar rolagem e indicação de truncamento. |
| Status | Texto por extenso, ícone quando útil e cor. Diferenciar verificado, pendente, desconhecido, erro, cancelado e bloqueado. |
| Progresso | Por passos concluídos e estado do passo atual, sem inventar progresso interno. |
| Aviso | Texto visível, hierarquia compatível com severidade, link para correção quando possível. Bloqueio explica o motivo ao lado da ação. |
| Diálogo | Só para confirmação, risco ou proteção de edição; formulários comuns usam a terceira coluna. Tamanho adaptável, rolagem se necessário, foco retido e devolvido. |

## Estados comuns

| Estado | Comportamento |
|---|---|
| Vazio | Indicar próximo passo útil na área principal. Contexto vazio não mostra texto ou cartões. |
| Carregando | Mostrar operação específica e permitir continuar o que for independente. Não bloquear thread gráfica. |
| Falha | Motivo compreensível e ação de recuperação. Preservar entradas e rascunhos. |
| Indisponível | Desabilitar ação com explicação visível; não simular sucesso. |
| Sucesso | Feedback junto à operação; manter seleção e foco quando possível. |
| Alterações pendentes | Identificador de edição, salvar/cancelar ou D08 ao sair. |
| Resposta assíncrona obsoleta | Ignorar se perfil, destino, seleção ou requisição não corresponderem ao estado atual. |

## Acessibilidade

Tab e Shift+Tab seguem a ordem de leitura; F6 alterna regiões disponíveis. Use papéis acessíveis, nomes, descrições e estados reais. Setas percorrem listas e grupos de seleção. Preserve atalhos de edição nativos; não intercepte teclas no editor sem motivo. Anuncie resultados sem roubar o foco. Todo controle desabilitado precisa de motivo legível mesmo sem hover. Use catálogo central de mensagens para tooltips, ajuda e rodapé de foco.
