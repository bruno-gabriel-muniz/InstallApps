# Galeria local da GUI v0.2

A revisão v0.2 descreve a interface. A versão do executável continua sendo 0.1.0-alpha.1. As capturas do percurso original mostram o aplicativo GTK instalado a partir do pacote Linux x86_64 em uma sessão Xvfb com perfis temporários. Os exemplos usam comandos inofensivos e um servidor HTTP de teste.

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
