# Galeria local da GUI

Para conferir uma mudança de interface, encontre o percurso afetado e reproduza as capturas localmente. Use os registros antigos para comparar versões.

A GUI v0.3 amplia a interface da v0.2. A versão do executável continua sendo 0.1.0-alpha.1. As capturas do percurso original mostram o aplicativo GTK instalado a partir do pacote Linux x86_64 em uma sessão Xvfb com perfis temporários. Os exemplos usam comandos inofensivos e um servidor HTTP de teste.

## Comparação com os quatro SVGs da v0.3

A jornada gera 48 capturas em `docs/.gallery/v03-NN-tema-largura.png`. Cada estado aparece em Grafite, Papel e Oceano, nas janelas de 1440 × 960, 1280 × 720, 1024 × 768 e 800 × 600. Para comparar com os modelos use Oceano em 1440 × 960. A montagem reproduzível abaixo mostra os SVGs à esquerda e o GTK à direita.

| Modelo | Diferenças visíveis no GTK |
|---|---|
| [01 · Explorar](../prompts/gui-v0.3/01-explorar.svg) | Para Y, o perfil de teste mostra um script e a opção de criar um rascunho. A disponibilidade tem um seletor próprio. O painel direito fica vazio. |
| [02 · Métodos](../prompts/gui-v0.3/02-metodos.svg) | VS Code é um script do perfil na jornada principal da galeria. A ficha identifica autoria, ID e versão Git. O ensaio com catálogo simulado também mostra a ficha de um aplicativo externo com Flatpak, IA e escrita manual. |
| [03 · Distribuições](../prompts/gui-v0.3/03-distribuicoes.svg) | A seleção de Ubuntu 24.04 mostra o publicador e a tag copiável antes da verificação. O ensaio simulado verifica metadados, apresenta o digest e confere a mesma referência na revisão D11. A entrada manual por digest continua disponível. |
| [04 · Editor](../prompts/gui-v0.3/04-editor.svg) | A ficha inclui agente, autoria, versão base e controles de caixa. O painel de código mantém Fechar, Indentar e o controle de quebra visual. O teste usa Bash inofensivo. |

Em Oceano a 1440 × 960, as duas áreas de 594 px começam em x=220 e x=826, com o topo em y=67, limite inferior em y=912 e separador das ações em y=846. A faixa de 12 px entre as áreas permaneceu livre nos dois tamanhos com colunas, nos três temas.

Os dados externos ilustrados em 01–03 vêm das operações [aprovadas na v1.3](contracts.md#explorar-s03-e-s18--operações-disponíveis). O logotipo, as cores, a fonte do sistema e o indicador de foco seguem a aplicação GTK.

Na retomada de 19 de dezembro, a jornada conferiu as dimensões das 48 capturas e comparou os quatro estados em Oceano com os SVGs. A regressão de teclado abre uma ficha em Explorar e outra em S18, encolhe a janela para 800 × 600 com a busca em foco e confere que Esc preserva a consulta, fecha a ficha oculta e devolve o foco ao resultado.

## Ciclo de vida na v0.4

```bash
INSTALLAPPS_GUI_V04=1 CAPTURE=1 ./scripts/test-e2e.sh
```

A jornada salva as capturas `v04-*.png` em `docs/.gallery/`. A matriz registra a ficha de Scripts (S02), o editor (S03) e a revisão de desinstalação (S09) nos três temas e nos quatro tamanhos usados na v0.3. Os arquivos `v04-S03-operacoes-*` mostram a seção expandida. As capturas dos diálogos mostram a conferência do Bash e a autorização de desinstalação com foco em Cancelar. A jornada usa scripts descartáveis e preserva os dados locais do usuário.

## Percurso pela interface

O [editor Bash](../assets/editor-bash.webp) mostra o vínculo de um script com uma caixa. Na [revisão de dois destinos](../assets/revisao-de-instalacao.webp), cada passo identifica sua própria caixa. As duas capturas vêm da jornada GTK com runtime simulado. Nomes, imagens de contêiner e espaço informado servem apenas para o teste.

A galeria local inclui os estados sem seleção, autorização, interrupção e alterações pendentes. Os arquivos seguem os identificadores das telas. As exceções principais são `inicio.png` (S01), `editor.png` (S03), `revisao.png` (S09) e `resultado.png` (S11). Os registros com prefixo `v12-` cobrem vínculo, compartilhamento, conferência, revisão, ferramentas, criação e confirmação (S03, S04-B/C, S09, S17, S18 e D11).

## Medidas e comparação visual

O driver lê a posição e a dimensão dos componentes GTK por AT-SPI. Em desktop, a navegação mede 208 px, a primeira célula começa em x=220 e o intervalo entre células mede 12 px. A margem direita mede 20 px. Em 1440 px a segunda célula começa em x=826. As medidas abaixo são em pixels lógicos.

| Janela | Principal | Contextual | Diferença |
|---|---:|---:|---:|
| 1180 × 760 | 464 | 464 | 0 |
| 1366 × 768 | 557 | 557 | 0 |
| 1440 × 960 | 594 | 594 | 0 |
| 1600 × 900 | 674 | 674 | 0 |
| 1920 × 1080 | 834 | 834 | 0 |

Na largura de 1040 px, a biblioteca mantém duas áreas de 394 px. Abaixo desse limite, o modo compacto mostra uma área de cada vez. Ao reduzir para 640 × 480, o teste confere os campos nas duas áreas, a volta da ajuda e a alternância pelo teclado.

Nas cinco capturas de S03, a faixa central de 12 px manteve a cor do fundo, sem sobreposição de cartões. Em S01, S02 sem seleção, S05 e S13, a área direita vazia manteve a cor externa. A leitura dos pixels do editor confirmou as seguintes cores.

| Tema | Fundo | Principal | Contextual ativa |
|---|---|---|---|
| Grafite | `#101216` | `#1C2128` | `#14171B` |
| Papel | `#EAE6DD` | `#FCFBF8` | `#F4F1EA` |
| Oceano | `#071B2A` | `#15384C` | `#102A3B` |

A comparação com os protótipos priorizou posição, hierarquia e legibilidade. O GTK usa a fonte do sistema, o logotipo SVG do aplicativo e contornos de foco. Os controles explícitos de abrir e fechar detalhes permitem navegar por teclado. Formulários longos têm rolagem por coluna. Os diálogos foram capturados pela própria janela, sem a janela principal ao fundo.

## Reproduzir as capturas

Para a v0.3 use Bash, ImageMagick e `gdk-pixbuf-thumbnailer` com suporte a SVG. As imagens temporárias ficam fora do Git.

```bash
INSTALLAPPS_GUI_V03=1 CAPTURE=1 ./scripts/test-e2e.sh
CAPTURE=1 ./scripts/test-boxes.sh
pares=()
for svg in docs/prompts/gui-v0.3/*.svg; do
  numero=${svg##*/}
  numero=${numero%%-*}
  ref="docs/.gallery/v03-ref-$numero.png"
  gdk-pixbuf-thumbnailer -s 1440 "$svg" "$ref"
  prefixo=v03-fixture
  if [[ $numero == 04 ]]; then prefixo=v03; fi
  pares+=("$ref" "docs/.gallery/$prefixo-$numero-oceano-1440.png")
done
montage "${pares[@]}" -tile 2x4 -geometry 960x640+4+4 docs/.gallery/v03-comparacao.png
```

A jornada simulada gera mais 36 capturas em `docs/.gallery/v03-fixture-*.png`. Ela usa o catálogo local da fixture em 01 e 02 e mostra a imagem com digest verificado em 03. A montagem usa o editor da jornada sem simulador em 04.

Na raiz, em Linux com as [dependências de teste](testing.md#preparar-os-testes) e o comando `import` do ImageMagick, execute

```sh
./scripts/build-release.sh
./scripts/test-install.sh
INSTALLAPPS_PACKAGE="$PWD/target/installapps-linux-$(uname -m).tar.gz" CAPTURE=1 ./scripts/test-e2e.sh
CAPTURE=1 ./scripts/test-boxes.sh
```

Os dois testes gravam os PNGs em `docs/.gallery/`, ignorado pelo Git. O primeiro percorre a interface, os tamanhos e os temas. O segundo acrescenta os casos de Distrobox. As duas capturas publicadas vêm de `v12-S03-grafite.png` e `v12-S09-duas.png`. Para atualizar uma delas, confira o conteúdo, remova dados privados e converta sem perdas com ImageMagick, por exemplo

```sh
convert docs/.gallery/v12-S03-grafite.png -define webp:lossless=true -define webp:method=6 docs/assets/editor-bash.webp
compare -metric AE docs/.gallery/v12-S03-grafite.png docs/assets/editor-bash.webp null:
```

O resultado esperado é zero pixels diferentes. Siga a [política de imagens](../../AGENTS.md#documentation-images). Horários, IDs, hashes e caminhos temporários variam. Consulte os [resultados e verificações manuais](testing.md#evidência-local-da-alpha1) antes de testar no sistema principal.

[Índice da documentação](../README.md)
