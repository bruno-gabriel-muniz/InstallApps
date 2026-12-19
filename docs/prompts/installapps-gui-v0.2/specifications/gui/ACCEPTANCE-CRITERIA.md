# Critérios de aceite e regressão

Execute verificações em ambientes temporários e dados fictícios. Não use instalações reais ou agentes externos nos testes automatizados. A comparação visual avalia estrutura e hierarquia, não exige igualdade de todos os pixels entre fontes/temas/sistemas distintos.

## Layout no desktop

| ID | Verificação | Esperado |
|---|---|---|
| L01 | Capturar janela em 1440×960, 1366×768, 1600×900 e 1920×1080 | Três áreas quando a largura lógica permitir; navegação estável e duas células de conteúdo iguais com diferença ≤1 px lógico |
| L02 | S01, S02 sem seleção, S05 | Área 3 vazia, cor de fundo externo do tema; área 2 não se expande |
| L03 | Selecionar e desmarcar item em S02, S06, S08, S12, S13, S15 | Conteúdo contextual muda dentro da terceira coluna, sem variar limites |
| L04 | Inspecionar limites de cards, campos, ações e superfícies | Nenhum filho cruza limite da sua coluna |
| L05 | Testar botão “Abrir execução” e ações de S03/S06 | Botões compactos, texto integral, largura natural, alinhamento consistente |
| L06 | S03, S05-D, S10 | Editor/logs legíveis e amplos na terceira coluna, scroll próprio |
| L07 | Redimensionar e ampliar fonte | Sem rolagem horizontal global, sem terceira coluna estreita; modo alternativo preserva conteúdo e rascunho |
| L08 | Alternar Grafite, Papel, Oceano | Paleta e hierarquia consistentes; Papel off-white, Oceano contrastante; cancelar restaura |
| L09 | Esconder/abrir detalhe | Sem deslocamento das ações principais e sem perda de dados |
| L10 | Inspecionar logo e barra superior | Logo real preservado; versão, perfil, ajuda e estado de execução visíveis quando pertinentes |

Use medidas de widgets reais em testes de layout quando viável, não apenas inspeção de CSS. Registrar capturas da implementação nas telas principais e comparar lado a lado com os PNG de referência.

## Fluxos de regressão

| ID | Comportamento observável |
|---|---|
| F01 | Primeira abertura → criar perfil → S01; importar cria novo perfil sem executar scripts. |
| F02 | Criar script, editar Bash na área 3, salvar, voltar e localizar no catálogo. |
| F03 | Pedido à IA → seleção de dados → conferência → proposta → usar no editor sem salvar. |
| F04 | Compartilhamento inicia desmarcado; seleção coletiva marca só disponíveis; desmarcar tudo limpa; voltar preserva seleção válida. |
| F05 | Alterar agente, destino, perfil ou pré-prompt invalida prévia e dados. Texto copiado/enviado igual ao exibido. |
| F06 | Manual funciona sem rede/Ollama. Resposta inválida preserva rascunho, esclarecimento volta ao pedido. |
| F07 | Versão antiga abre tela própria e edita como cópia nova; histórico imutável. |
| F08 | Arquivar após execução, reiniciar e recuperar identidade da versão, script e log. Órfão legado permanece legível. |
| F09 | Montar/reordenar grupo por teclado; combinar grupos sem duplicatas e mostrar descartes antes de revisar. |
| F10 | Plano exibe destino efetivo de cada passo, código/diff, avisos; autorização única; editar/reconfigurar invalida plano. |
| F11 | Progresso, falha, cancelamento, timeout, interrupção e logs persistidos sem simular instalação atual. |
| F12 | Criar/renomear/exportar/importar pelo contexto; cancelamento não modifica dados. Importação valida bytes novamente. |
| F13 | Detectar dados opcionais não coleta listas de arquivos nem envia nada. Cancelar descarta; salvar apenas em S17. |
| F14 | Resolver destino ativo antes de salvar, mostrar distro/arquitetura; caixa parada não inicia; falha informa estado. |
| F15 | Troca de perfil/destino durante worker invalida resposta tardia; não vaza estado entre perfis. |
| F16 | Criação de caixa (após aprovação de contrato): cancelar sem efeito, revisão específica, conflito de nome, runtime incompatível, sucesso verificado, sem script instalado automaticamente. |
| F17 | Dependência ausente é sinalizada no destino de execução e o usuário recebe orientação; não há fallback silencioso para host. |
| F18 | Atalhos chamam as mesmas operações da GUI, respeitam foco e editor; Tab/F6/Shift+F6/Esc e diálogos preservam foco; execução sempre requer D04. |
| F19 | Preferências e temas persistem por perfil; prévia e cancelamento corretos. |
| F20 | Regressões e critérios de aceite de todas as telas complementares e diálogos. |

## Ferramentas e entrega

Leia instruções do repositório e use os comandos já estabelecidos, inclusive quando aplicáveis:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./scripts/test-e2e.sh
./scripts/coverage.sh
cargo build --release --locked
```

Acrescente testes de comportamento para bugs reproduzíveis e verificação visual em sessão gráfica. Documente testes executados, resultados, capturas e o que não puder ser validado. Não enfraqueça testes para aprovar a implementação. Valide distribuição local separadamente em diretório temporário, incluindo reinstalação, atualização, desinstalação sem perda de dados e início fora da dev-box.
