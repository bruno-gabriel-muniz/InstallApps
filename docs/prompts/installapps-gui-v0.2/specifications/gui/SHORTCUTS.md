# Atalhos de teclado

Mapeamento aprovado como referência. Verificar colisões com GTK e ambiente desktop (incluindo ABNT2 e US) antes de fixar bindings. Se houver conflito real, preservar a função mais importante e documentar o ajuste no catálogo da ajuda.

| Atalho | Ação | Escopo |
|---|---|---|
| Alt+1 | Início | Global |
| Alt+2 | Scripts | Global |
| Alt+3 | Grupos | Global |
| Alt+4 | Agentes | Global |
| Alt+5 | Histórico | Global |
| Alt+6 | Perfis e arquivos | Global |
| Alt+7 | Preferências | Global |
| Alt+← | Voltar | Fora de edição de texto |
| Ctrl+, | Preferências | Global quando disponível |
| Ctrl+N | Criar item | Seção atual |
| Ctrl+S | Salvar | Formulário/editor ativo válido |
| Ctrl+F | Pesquisar | Seção ou editor em foco |
| Ctrl+Enter | Abrir revisão de execução | Contexto válido, jamais executa |
| Ctrl+Shift+A | Pedir à IA | Criação/edição de script |
| Ctrl+Shift+P | Mostrar/fechar painel contextual | Se houver contexto pertinente; fechamento não expande a coluna 2 |
| F2 | Renomear | Item selecionado, quando suportado |
| F5 | Atualizar | Tela com consulta pertinente |
| F6 / Shift+F6 | Alternar regiões / sentido inverso | Pula região vazia |
| F1 | Ajuda | Contextual |
| Ctrl+/ ou Ctrl+? | Consultar atalhos | Oferecer alternativa visível |
| Esc | Fechar interação prioritária | Respeitar edição, modal, cancelamento e rascunhos |
| Tab / Shift+Tab | Próximo/anterior | Ordem visual |
| Alt+↑ / Alt+↓ | Subir/descer item | Ordem do grupo ou da fila, quando focada |
| Setas, Espaço, Enter | Navegar/alternar/ativar | Comportamento nativo |
| Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y | Desfazer/refazer | Editor ou campo conforme suporte |
| Ctrl+A / C / V / X | Selecionar tudo/copiar/colar/recortar | Componente de edição focado |

Ações de botão e de teclado chamam a mesma operação. Nenhum atalho executa scripts, aceita consentimento, exclui definitivamente, envia dados à IA ou cria caixas silenciosamente. Ctrl+Enter somente prepara ou abre revisão; D04 continua obrigatório. Enter em controles focados segue comportamento explícito, sem confirmação implícita de execução.

Exibir atalhos em ajuda, tooltips, rodapé contextual e quando pertinente nos rótulos. Validar teclado completo, inclinação da ordem entre colunas e retorno de foco após diálogo.
