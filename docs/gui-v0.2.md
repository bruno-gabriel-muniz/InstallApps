# InstallApps · GUI v0.2

A revisão v0.2 descreve a interface. A versão do executável continua sendo 0.1.0-alpha.1. As capturas do percurso original mostram o aplicativo GTK instalado a partir do pacote Linux x86_64 em uma sessão Xvfb com perfis temporários. Os exemplos usam comandos inofensivos e um servidor HTTP de teste.

## Percurso pela interface

| Tela | Capturas | O que conferir |
|---|---|---|
| S00 e S01 | [Boas-vindas](S00.png) · [Início](inicio.png) | O primeiro perfil começa em um formulário central. Depois de abrir o perfil, a área direita fica livre. |
| S02 | [Sem seleção](S02-empty.png) · [Detalhes](S02.png) · [Adicionar a grupo](D03.png) | A pesquisa e os filtros ficam na lista. As marcas do lote são independentes do detalhe. |
| S03 | [Editor Bash](editor.png) · [Alterações pendentes](D08.png) | O rascunho fica à esquerda. Código, requisitos, verificação e salvamento ficam à direita. |
| S04 | [Pedido](S04-A.png) · [Compartilhamento](S04-B.png) · [Seleção](S04-B-selected.png) · [Conferência](S04-C.png) · [Proposta](S04-D.png) | A seleção começa vazia. A prévia permite percorrer o texto completo. Usar uma proposta atualiza o rascunho. |
| S05 | [Versões](S05.png) · [Revisão histórica](S05-D.png) | A página de uma revisão mostra autoria, Git, SHA-256, código e diferenças para a atual, quando aplicável. |
| S06 e S07 | [Grupos](S06.png) · [Ordem e seleção](S07.png) | A ordem fica no centro e a escolha dos membros à direita. Alt+↑ e Alt+↓ movem o item em foco. |
| S08 | [Agentes](S08.png) | O cadastro abre ao lado da lista. O modo manual funciona sem modelo instalado. |
| S09 | [Revisão](revisao.png) · [Autorização](D04.png) | Cada passo identifica versão, destino e verificações. A autorização começa desmarcada. |
| S10 | [Progresso e saída](S10.png) · [Interrupção](D05.png) | A barra superior permite voltar à execução. A pausa afeta apenas a rolagem. |
| S11 e S12 | [Resultado](resultado.png) · [Histórico](S12.png) | A execução guarda a identidade da revisão e o log, inclusive após arquivar o script. |
| S13 e S14 | [Perfis](S13.png) · [Criar](S13-create.png) · [Exportar](S13-export.png) · [Importar](S14.png) | A lista permanece no centro enquanto a operação ocupa o painel. A importação exige prévia e nova conferência dos bytes. |
| S15 e S16 | [Preferências](S15.png) · [Ajuda](S16.png) | O tema tem prévia imediata. As categorias e os artigos abrem à direita. |
| S17 | [Minha máquina](S17.png) · [Detecção](S17-DETECT.png) | Detectar, aplicar ao formulário, salvar e compartilhar são escolhas separadas. |

## Temas no mesmo editor

| Grafite | Papel | Oceano |
|---|---|---|
| [![Editor em Grafite](theme-grafite.png)](theme-grafite.png) | [![Editor em Papel](theme-papel.png)](theme-papel.png) | [![Editor em Oceano](theme-oceano.png)](theme-oceano.png) |

## Medidas e comparação visual

O driver lê a posição e a dimensão dos componentes GTK por AT-SPI. Em desktop, a navegação mede 208 px, a primeira célula começa em x=220 e o intervalo entre células mede 12 px. A margem direita mede 20 px. Em 1440 px a segunda célula começa em x=826. As medidas abaixo são em pixels lógicos.

| Janela | Principal | Contextual | Diferença |
|---|---:|---:|---:|
| [1180 × 760](S03-1180.png) | 464 | 464 | 0 |
| [1366 × 768](S03-1366.png) | 557 | 557 | 0 |
| [1440 × 960](editor.png) | 594 | 594 | 0 |
| [1600 × 900](S03-1600.png) | 674 | 674 | 0 |
| [1920 × 1080](S03-1920.png) | 834 | 834 | 0 |

Na largura de 1040 px, a biblioteca mantém duas áreas de 394 px. Abaixo desse limite, [o modo compacto](S03-compact.png) mostra uma área de cada vez. Ao reduzir para 640 × 480, o teste confere os campos nas duas áreas, a volta da ajuda e a alternância pelo teclado.

Nas cinco capturas de S03, a faixa central de 12 px manteve a cor do fundo, sem sobreposição de cartões. Em S01, S02 sem seleção, S05 e S13, a área direita vazia manteve a cor externa. A leitura dos pixels do editor confirmou as seguintes cores.

| Tema | Fundo | Principal | Contextual ativa |
|---|---|---|---|
| Grafite | `#101216` | `#1C2128` | `#14171B` |
| Papel | `#EAE6DD` | `#FCFBF8` | `#F4F1EA` |
| Oceano | `#071B2A` | `#15384C` | `#102A3B` |

A comparação com os protótipos priorizou posição, hierarquia e legibilidade. O GTK usa a fonte do sistema, o logotipo SVG do aplicativo e contornos de foco. Os controles explícitos de abrir e fechar detalhes permitem navegar por teclado. Formulários longos têm rolagem por coluna. Os diálogos foram capturados pela própria janela, sem a janela principal ao fundo.

## Destinos e criação com os contratos v1.2

As capturas abaixo mostram o GTK em Xvfb com o runtime simulado. Os nomes de caixas, a imagem de teste e o espaço informado servem apenas para a jornada isolada. A [janela de 1180 × 760](v12-S03-menor.png) preserva a rolagem por coluna. Na [revisão com dois destinos](v12-S09-duas.png), cada passo identifica sua própria caixa.

| Tela | Grafite | Papel | Oceano |
|---|---|---|---|
| S03 | [Vínculo](v12-S03-grafite.png) | [Vínculo](v12-S03-papel.png) | [Vínculo](v12-S03-oceano.png) |
| S04-B | [Seleção](v12-S04-B-grafite.png) | [Seleção](v12-S04-B-papel.png) | [Seleção](v12-S04-B-oceano.png) |
| S04-C | [Conferência](v12-S04-C-grafite.png) | [Conferência](v12-S04-C-papel.png) | [Conferência](v12-S04-C-oceano.png) |
| S09 | [Revisão](v12-S09-grafite.png) | [Revisão](v12-S09-papel.png) | [Revisão](v12-S09-oceano.png) |
| S17 | [Ferramentas](v12-S17-grafite.png) | [Ferramentas](v12-S17-papel.png) | [Ferramentas](v12-S17-oceano.png) |
| S18 | [Criação](v12-S18-grafite.png) | [Criação](v12-S18-papel.png) | [Criação](v12-S18-oceano.png) |
| D11 | [Confirmação](v12-D11-grafite.png) | [Confirmação](v12-D11-papel.png) | [Confirmação](v12-D11-oceano.png) |

## Reproduzir as capturas

Na raiz, em Linux com as [dependências de teste](../README.md#testar) e o comando `import` do ImageMagick, execute

```sh
./scripts/build-release.sh
./scripts/test-install.sh
INSTALLAPPS_PACKAGE="$PWD/target/installapps-linux-$(uname -m).tar.gz" CAPTURE=1 ./scripts/test-e2e.sh
CAPTURE=1 ./scripts/test-boxes.sh
```

O último comando atualiza os PNG com prefixo v12 nesta pasta. Horários, IDs, hashes e caminhos temporários variam. Consulte os [resultados e verificações manuais](../DOCS.md#evidência-local-da-alpha1) antes de testar no sistema principal.
