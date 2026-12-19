# Diálogos e etapas contextuais

Os IDs históricos permanecem como referência de comportamento. Alguns antigos diálogos tornam-se área contextual, conforme a revisão aprovada. O seletor de arquivos pode usar janela nativa.

| ID | Operação | Apresentação e regras |
|---|---|---|
| D01 | Trocar agente | Painel contextual ou seletor curto. Mostrar agente ou Sem agente e efeito em solicitações futuras. Cancelar/aplicar. |
| D02 | Arquivar, excluir, restaurar, apagar contexto | Confirmação explícita, nome do alvo e consequência; foco inicial em Cancelar. Ação final com verbo específico. |
| D03 | Adicionar a grupo | Painel contextual. Escolher grupo ou criar por nome; informar duplicatas, inclusão ao fim e quantidade. |
| D04 | Autorizar execução | Diálogo modal, total e destino de passos; código integral disponível na revisão S09; aviso de alterações e rede; caixa desmarcada “Revisei os scripts e autorizo esta execução”. Voltar em foco inicial. Executar agora só habilita com plano válido e caixa marcada. |
| D05 | Interromper execução | Modal com consequências do que já foi executado. Continuar instalação ou Interromper. Sair durante execução oferece permanecer ou cancelar e sair após finalização. |
| D06 | Criar/renomear perfil | Terceira coluna de S13; nome obrigatório, colisão, Cancelar/Salvar. |
| D07 | Exportar perfil | S13-EXPORT. Resumo de conteúdo, aviso de segredo e arquivo não criptografado; escolher destino, salvar cópia, feedback de caminho. |
| D08 | Alterações pendentes | Modal Continuar editando/Descartar/Salvar quando válido. Não gravar proposta sem revisão. |
| D09 | Detectar informações | S17-DETECT. Categorias desmarcadas e valor/fonte, selecionar tudo/desmarcar tudo, prévia de valores antes/depois. Usar no formulário não persiste. |
| D10 | Selecionar dados para IA | S04-B, etapa dedicada ampla. Campos inicialmente desmarcados, valores exatos, agente/tipo, Selecionar tudo/Desmarcar tudo, continuar sem dados/incluir. |
| D11 | Autorizar criação de Distrobox (proposta funcional) | Modal específico depois de S18; nome, imagem exata, runtime, possíveis downloads, armazenamento e arquivos compartilhados. Foco em Cancelar; confirmação explícita. Só disponibilizar operação se contrato e implementação reais estiverem aprovados. |

## Condições invariantes

- Confirmações críticas não são substituídas por painel comum ou atalho.
- Selecionar dados é separado de detectar e separado de enviar. Sem pré-prompt, a solicitação não inclui contexto automático. Toda seleção nova começa desmarcada.
- Modal tem dimensões adequadas ao conteúdo, rolagem e ações acessíveis sem cortar textos. Reter foco e devolver ao disparador; Esc segue a interação atual.
- Nada é enviado, executado, arquivado, restaurado ou criado somente por abrir o diálogo.

## Referências complementares das confirmações

As três referências seguintes representam estados específicos das confirmações que preservam as regras aprovadas da aplicação. São complementos de documentação ao protótipo visual aprovado.

### D04 — antes de autorizar

D04 autorização de execução (`assets/D04.png`)

### D05 — interromper

D05 interrupção de execução (`assets/D05.png`)

### D08 — proteger alterações

D08 alterações pendentes (`assets/D08.png`)
