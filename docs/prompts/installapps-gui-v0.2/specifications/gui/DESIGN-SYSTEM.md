# Sistema visual — v0.2

A organização busca reduzir o percurso do olhar e tornar as operações compreensíveis por descoberta progressiva. A composição tem três áreas de largura estável. A implementação deve seguir a estrutura aprovada, inclusive quando não houver conteúdo contextual.

## Estrutura permanente

Início — terceira coluna desocupada (`assets/S01.png`)

| Região | Largura lógica em desktop | Responsabilidade |
|---|---:|---|
| Barra superior | janela inteira, 56–58 px de altura de referência | Marca real do InstallApps, perfil ativo, execução em andamento quando houver, ajuda |
| Coluna 1 | 208 px de referência | Navegação principal. Não cresce ao abrir um detalhe |
| Coluna 2 | 50% da área restante | Operações principais, listagens, formulário e informações essenciais |
| Coluna 3 | 50% da área restante | Editor, detalhe ou configurações contextuais; sem conteúdo fica vazia |
| Rodapé | janela inteira, cerca de 30 px | Ajuda contextual e atalho do controle em foco |

Para medir a regra, desconte da largura interna da janela a navegação, margens e espaçamentos. Divida o espaço restante em duas partes iguais, admitindo diferença de 1 pixel lógico pelo arredondamento. Use um contêiner de duas células homogêneas ou cálculo equivalente. Ambas precisam de largura mínima efetivamente utilizável. O tamanho natural do filho não pode determinar a divisão.

Referência das imagens (1440×960): coluna 2 em x=220 com 594 px; coluna 3 em x=826 com 594 px; separação de 12 px. A altura útil é comum às duas. Não imponha essas coordenadas a todas as resoluções.

### Regras obrigatórias

- A terceira coluna permanece reservada sempre no layout desktop. Sem conteúdo, usa o fundo externo do tema (Grafite próximo do preto). Sem título, cartão, placeholder ou decoração. A segunda coluna não aumenta sua largura.
- As superfícies, listas, cartões, avisos e editores pertencem à sua própria coluna. Nenhum filho atravessa a separação central. Cartões podem acompanhar a largura da coluna, jamais a largura de ambas.
- Títulos, rótulos, campos, itens e grupos de botões partem de uma mesma margem interna. Use alinhamento inicial e espaçamento previsível. O texto das ações permanece perto da informação que lhe dá contexto.
- Botões comuns têm largura natural de rótulo + padding. O destaque da entrada ativa da navegação pode preencher sua linha, pois cumpre função de orientação espacial. Campos, editor e logs podem preencher sua coluna quando isso melhora a leitura.
- Ao selecionar um item, preencha a terceira coluna sem deslocar as demais. Ao sair do detalhe, restaure seu fundo vazio. Alterações não salvas exigem proteção.
- Versões detalhadas e revisão/execução têm páginas próprias mantendo o padrão das colunas. O editor Bash ocupa a terceira coluna durante criação e edição.
- Avisos críticos, destino e bloqueios permanecem perceptíveis, mesmo que a operação contextual esteja fechada.
- Primeira abertura S00 é a exceção de layout: formulário central, sem menu de perfil ativo e sem navegação.

## Dimensões e adaptação

| Elemento | Referência |
|---|---|
| Grade e afastamentos | 8 px como unidade; 12 px entre colunas; 16–24 px de margem/padding em áreas de trabalho |
| Cartões | padding 12–16 px; cantos cerca de 8–10 px |
| Botão | altura mínima de interação 36 px; 44 px desejável em ações principais; padding horizontal 12–16 px |
| Fonte | sans do sistema, corpo ~11 pt (14–15 px na referência), títulos ~18 pt, código monoespaçado ~11 pt |
| Foco | contorno de 3 px, sem corte |
| Janela inicial | 1180×760 (referência histórica), redimensionável até 640×480 |

Em larguras desktop suficientes, aplique a igualdade das duas colunas independentemente do conteúdo. Como referência inicial, mantenha três áreas a partir de 1040 px e navegação recolhível abaixo de 860 px. Se fontes ampliadas ou uma janela pequena tornarem as duas áreas ilegíveis, permita alternar entre área principal e contextual por página/aba. Os limiares podem seguir as larguras mínimas reais dos widgets. Preserve foco, rascunho, seleção, ações de voltar e acesso a avisos. Nunca comprima a terceira coluna num canto estreito para manter as três simultaneamente.

Cada coluna tem rolagem vertical independente quando necessária. As ações finais de formulários longos permanecem acessíveis. Não introduza rolagem horizontal da janela; código e logs podem ter rolagem interna ou quebra visual opcional. Não reduza a fonte para caber.

## Temas aprovados

Grafite (`assets/theme-grafite.png`)
Papel (`assets/theme-papel.png`)
Oceano (`assets/theme-oceano.png`)

| Token | Grafite | Papel | Oceano |
|---|---|---|---|
| Fundo externo / área vazia | #101216 | #EAE6DD | #071B2A |
| Superfície principal | #1C2128 | #FCFBF8 | #15384C |
| Superfície contextual ativa | #14171B | #F4F1EA | #102A3B |
| Texto | #F3F6FA | #292824 | #EEF8FF |
| Texto secundário | #ADB5BF | #68655F | #B0C8D5 |
| Destaque / ação principal | #81D6BA | #174EAB | #E9B872 |
| Texto sobre destaque | #10251E | #FFFFFF | #302313 |
| Botão secundário / cartão | #292F37 | #E5E0D6 | #101418 |
| Divisor / contorno discreto | #39414B | #CCC6BB | #35586B |
| Erro | #FF9B97 | #A71F32 | #FFAAA3 |
| Aviso | #E9B872 | #77511C | #E9B872 |

Grafite mantém o caráter escuro original. Papel usa fundo externo off-white bege e área central mais clara. Oceano combina azul, controles quase pretos e realce quente, evitando monocromia.

As cores de erro/aviso são aplicadas como texto ou indicador sobre superfície contrastante, nunca o único sinal. Os divisores são decorativos e não bastam como indicador de foco. Verifique contrastes de texto normal ≥4,5:1 e indicadores relevantes ≥3:1. Valores de contraste insuficientes em bordas de controles podem ser corrigidos com token de contorno funcional separado, preservando a paleta aprovada. A mudança de tema é imediata em prévia e Cancelar restaura o anterior.

## Evidência de referência

As imagens são desenhos de interface de alta fidelidade, sem dados reais ou ações funcionais. Orientam a implementação GTK, que deve respeitar o sistema de fontes, escala, foco, acessibilidade e o logotipo existente. Os rótulos e detalhes técnicos são ilustrativos; o texto de cada tela especifica a operação integral.
