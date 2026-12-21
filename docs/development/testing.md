# Desenvolvimento e testes

Para validar uma mudança, comece pelo teste que reproduz o comportamento. Depois confira as jornadas afetadas e a [cobertura](#cobertura). Os relatórios datados registram o que foi medido em cada revisão.

## Preparar os testes

Comece pelo [ambiente de compilação](../user/installation.md#1-compilar-na-dev-box). Use Rust estável, o `Cargo.lock` do projeto e um usuário comum. Execute os comandos na raiz. Se a sua cópia já contém a instalação local de Rust em `.tools`, use `source .tools/env` para essa sessão.

No Ubuntu 24.04, além das dependências de compilação, os testes gráficos usam

```sh
sudo apt-get install xvfb xauth dbus-x11 at-spi2-core python3-pyatspi python3-gi gir1.2-gtk-4.0 x11-xkb-utils xdotool flatpak libflatpak0
```

O teste nativo de AppStream usa uma instalação Flatpak de usuário em um diretório temporário. A CI define `INSTALLAPPS_TEST_LIBFLATPAK=1` para exigir a biblioteca nesse teste. As fixtures de atualização, cache e OCI usam metadados locais ou respostas de transporte isoladas.

Reserve `127.0.0.1:11434` para o servidor descartável da jornada GTK. O teste recusa a execução se a porta já estiver ocupada. As jornadas usam Xvfb e diretórios temporários. ImageMagick é necessário apenas para [gerar as capturas](gallery.md#reproduzir-as-capturas).

## Verificar o workspace

Rode primeiro o [modo do doctor.sh correspondente à tarefa](diagnostics.md). A [CI Linux](../../.github/workflows/linux.yml) automatiza as verificações de Rust, as jornadas GTK e a coleta de cobertura. Para recuperar uma medição local interrompida, use o mesmo checkout e ambiente conforme o [guia de retomada](diagnostics.md#instrumentação-llvm-e-retomada).

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
cargo doc --workspace --no-deps --locked
cargo test --workspace --locked
./scripts/test-e2e.sh
INSTALLAPPS_GUI_V03=1 ./scripts/test-e2e.sh
INSTALLAPPS_GUI_V04=1 ./scripts/test-e2e.sh
./scripts/test-boxes.sh
```

O [índice técnico](../../DOCS-AGENTS.md) relaciona cada área aos testes específicos. O teste do [JSON de exemplo](../example.installapps.json) lê o arquivo diretamente da árvore do projeto.

Para registrar verificações e associar a cobertura à revisão medida, consulte o [guia de métricas locais](metrics.md#testes-diagnóstico-e-cobertura). Teste o coletor com `PYTHONDONTWRITEBYTECODE=1 python3 scripts/test-metrics.py`.

## Ensaio de caixa

A jornada GTK `./scripts/test-boxes.sh` usa uma cópia temporária das crates com runtime simulado e respostas locais de catálogo Flatpak e metadados OCI. O binário fica em um alvo privado em `target/test-runs/box.*/build` nas jornadas independentes. Após sucesso o build é removido. Se houver falha, o build fica disponível para diagnóstico. A cobertura consolidada usa o diretório reservado à tentativa Distrobox e decide a retenção ao publicar. A fachada, as validações e a navegação percorrem o caminho normal. O teste confere busca, métodos, cancelamento, rascunho Flatpak e a referência fixada das cinco imagens até D11. O simulador exige o comando de criação esperado e registra as chamadas. A jornada também cobre tentativa inválida, criação parada, retorno ao rascunho, reabertura, troca para execução direta e a conferência dos dados nos três temas. A CI usa o binário de produção instrumentado na cobertura e executa a jornada simulada em uma etapa própria.

O teste automático substitui o executável do runtime por fixture que exige ID completo e usuário, responde às sondagens e executa o supervisor localmente com saída e espera inofensivas. Não simula isolamento real. Para ensaio opcional em máquina fora de contêiner, somente com caixa rootless de teste autorizada e já ativa, rode `INSTALLAPPS_TEST_BOX=nome cargo test --locked -p installapps-infra existing_box -- --ignored`. O corpo só imprime ok.

## Distribuição local

O [guia de instalação](../user/installation.md) descreve o pacote Linux, as dependências e a reversão de atualizações. O teste test-install.sh simula colisão e falha após substituição. O modo INSTALLAPPS_PACKAGE do teste GTK abre o binário instalado fora da árvore do projeto, com XDG descartável, e verifica o catálogo após remover os arquivos instalados.

Para executar a jornada com o pacote instalado fora da árvore do projeto, rode no mesmo ambiente

```sh
./scripts/build-release.sh
./scripts/test-install.sh
INSTALLAPPS_PACKAGE="$PWD/target/installapps-linux-$(uname -m).tar.gz" ./scripts/test-e2e.sh
```

Para testar AppImage no mesmo ambiente, gere primeiro os dois artefatos.
A jornada v0.4 pode ser executada com a instalação AppImage em um prefixo
descartável.

```sh
./scripts/build-appimage.sh
INSTALLAPPS_TEST_GUI=1 INSTALLAPPS_GUI_V04=1 ./scripts/test-appimage.sh
python3 scripts/test-maintenance.py
```

## Acessibilidade e validação

Em S07 e na fila de S06, Alt+↑ e Alt+↓ funcionam com foco em um controle da linha. O teste de regressão reproduziu a ausência de movimento e verifica os títulos numerados antes de confirmar o plano deduplicado. A mudança preserva o foco no item. As paletas possuem teste de luminância relativa sRGB com razão mínima 4,5 para os pares de texto definidos.

A jornada `INSTALLAPPS_GUI_V03=1` cria um perfil temporário e scripts de exemplo, confere o painel vazio, os filtros, a entrada inválida, o foco, os métodos e o retorno à consulta. Em Explorar e S18, `compact_search` altera a busca em 800 × 600 com uma ficha oculta e volta a 1440 × 960 para conferir o foco, a consulta e a ausência da ficha antiga. A cobertura inclui essa jornada em uma segunda sessão Xvfb.

A jornada `INSTALLAPPS_GUI_V04=1` usa Bash descartável que registra os argumentos em um diretório temporário. Exercita os protocolos tradicional e padronizado, a preparação de capacidades antes de salvar, a declaração, a conferência no editor e na biblioteca, edição, restauração, acesso à conferência após importação, planejamento, revalidação, autorização, cancelamento, filtros de histórico e grupos tradicionais. As opções são selecionadas por teclado. O driver confere o foco inicial em Cancelar na desinstalação e as ações persistentes da biblioteca e da revisão. A matriz cobre Grafite, Papel e Oceano em 1440 × 960, 1280 × 720, 1024 × 768 e 800 × 600. A [galeria local](gallery.md#ciclo-de-vida-na-v04) registra as telas e os diálogos.

A jornada v0.4 confere o bloqueio da declaração e da conferência com
alterações pendentes, a volta ao protocolo tradicional e a reabertura
da revisão de desinstalação sem executar o Bash. Também confere a
prévia da restauração do pré-prompt e o cancelamento dessa troca.
A jornada principal verifica o filtro de grupos, a reordenação por
teclado e arraste e a revisão da versão atual a partir de um resultado
anterior. A jornada de caixas confere a preservação dos requisitos ao
cancelar a substituição e a ausência de download quando a imagem já está
disponível localmente.
Se a imagem passa a estar disponível entre a revisão e a autorização,
a jornada confere que é preciso revisar de novo antes de criar a caixa.

Em S03, `editor_navigation` reduz a janela para 1040 × 540. O driver rola as colunas, exige deslocamento do conteúdo e compara os retângulos AT-SPI das ações e dos títulos antes e depois. Os controles fixos precisam continuar dentro da respectiva coluna.

O driver compara a largura de quatro letras estreitas e quatro largas em GtkTextView com o CSS do aplicativo. A regressão reproduziu 16 e 60 px, respectivamente, quando a regra global de fonte prevalecia sobre a classe monospace.

Em Scripts, Grupos, Histórico e Ajuda, ao ocultar o cartão da seleção o filtro fecha o detalhe correspondente. A busca mantém o foco e os itens marcados para operações em lote continuam selecionados. Esc em um detalhe visível devolve o foco à ação de origem.

As confirmações D02, D04, D05 e D08 usam uma linha de botões com quebra de texto quando falta espaço. O foco inicial fica na ação que permite voltar. Em D04, os centros de Voltar e Confirmar instalação antes diferiam em 53 px na vertical. O teste mede o alinhamento e o foco dentro de D04, D05 e D08. O GtkBox permite chegar à autorização por Tab mesmo com a ação de execução desabilitada.

S04 protege o objetivo, as instruções personalizadas, a resposta manual e as alterações no código proposto. Ao voltar ou ajustar o pedido, D08 considera os textos das etapas que serão fechadas. Descartar essas alterações preserva o rascunho anterior. O diálogo não oferece Salvar nestas etapas. Usar no editor transfere a proposta ao formulário e a gravação da versão continua separada.

O driver usa eventos X11 e observa a árvore AT-SPI. O driver identifica a janela X11 principal pela sessão do processo, que inclui o runtime e a aplicação no AppImage. O identificador é mantido ao abrir e fechar modais. Mede as duas áreas, confirma a ausência de filhos nos contextos vazios e verifica a retenção do rascunho em 640×480. O cenário de prazo usa uma espera descartável interrompida após dez segundos. A área de transferência da sessão isolada recebe o exemplo em UTF-8 para impedir perdas de acento na emulação de teclas. Os testes não acessam o perfil pessoal. Em Xvfb sem gerenciador de janelas o driver devolve a ativação X11 à janela depois dos modais.

## Regressões

Na biblioteca, um plano de lote que terminava após uma mudança na seleção podia abrir a revisão dos itens anteriores. A jornada com runtime simulado retém a resposta, muda a seleção e libera a resposta antiga. O teste confere que ela não abre a revisão e que o próximo pedido usa os itens da nova seleção.

Um novo rascunho preparado pelo catálogo Flatpak aparecia como restauração depois de salvo. A jornada simulada salva o rascunho, confere a mensagem de nova versão e verifica que a biblioteca oferece somente a instalação tradicional.

Regressão S04 → S08. A lista de agentes era construída apenas ao abrir o formulário e ficava desatualizada ao cadastrar sem sair. As listas abertas agora recebem o novo agente e o salvamento lê a seleção no modelo corrente. O teste inline_agent conserva o rascunho na volta.

Regressões S17. Ao aceitar uma medição, o evento de edição indicava incorretamente origem manual até reabrir. A linha agora mostra data da medição aceita imediatamente. Alterar ou apagar o contexto pelo menu de perfil podia manter uma conferência anterior em memória. O retorno descarta a seleção e volta à etapa de pedido, mantendo o objetivo. O driver confere a ausência de uma sentinela na nova prévia.

Para reproduzir falha entre Git e SQLite, rode `cargo test --locked -p installapps-infra --test journeys failed_sqlite`. Um gatilho temporário recusa a inserção de versão após o commit local. O teste confere geração, reversão da cópia e o pai Git real do salvamento seguinte.

O teste de arquivos tenta exportar duas vezes para o mesmo caminho e confere a integridade dos bytes. Uma cópia inválida deve permitir recuperação. A sequência usa espera curta e marcador de PID no HOME temporário para verificar encerramento. A simulação de queda inicia instância própria e interrompe o binário durante a espera. Ao reabrir, a execução deve aparecer interrompida, sem retomar. A instância dos testes anteriores encerra normalmente antes desse ensaio para gravar os perfis LLVM, que não são descarregados em SIGKILL.

A ajuda central fornece nomes, dicas de foco e descrições. Quando GTK identifica o tema HighContrast, a aplicação deixa as cores para o sistema. O driver usa setxkbmap no display isolado para testar Ctrl+? em ABNT2 e US e abre a instância de recuperação com ampliação de 125%.

## Cobertura

Instale os componentes e gere o relatório local com

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --version 0.9.4 --locked
./scripts/coverage.sh
```

O script imprime o diretório do relatório em `coverage/runs/`.
`summary.txt` registra os totais por camada. `report.txt` e
`workspace.lcov` registram a medição dos testes Rust e do binário de
produção. `box-desktop.lcov` registra o Desktop na jornada isolada.
Veja a [configuração da CI](../../.github/workflows/linux.yml).

O resumo do job Linux GTK mostra o resultado de cada verificação e indica a primeira etapa a consultar. Quando a cobertura é iniciada, o resumo inclui a revisão testada, o estado da árvore e o identificador das entradas LLVM quando disponível. Em caso de falha, a primeira fase sem evidência ajuda a localizar a investigação.

A CI no Ubuntu 24.04 fixa Rust e cargo-llvm-cov, compila a documentação e executa `scripts/coverage.sh`. A medição usa `show-env` para instrumentar os pacotes, os testes e o binário executado sob AT-SPI. O relatório agrupa LF e LH de cada arquivo LCOV, com todas as linhas de produção, inclusive a GUI. A tabela `report.txt` permite conferir a soma global. Os mínimos novos são Core 97%, Infra 95%, Desktop 95% e Workspace 95%.
Os objetivos são Core 99% e 97% nas outras camadas.
`./scripts/coverage.sh --strict --hotspots 7` aplica os mínimos sem
arredondar e lista os arquivos com mais linhas descobertas. Os valores
estão em [coverage-limits.tsv](../../scripts/coverage-limits.tsv).
Durante a transição, a CI exibe os mínimos novos e bloqueia apenas
pelos critérios anteriores. A CI publica os relatórios consolidados mesmo se o piso falhar.

As jornadas principal, v0.3 e v0.4 usam o binário instrumentado da execução.
As três encerram o aplicativo pelo atalho Ctrl+Q e conferem a saída com
código zero. O encerramento forçado fica no tratamento de falhas e no
cenário que simula a interrupção do processo. Veja o
[diagnóstico LLVM e a retomada](diagnostics.md#instrumentação-llvm-e-retomada).

O ensaio com Distrobox simulado também encerra pelo teclado. Ele
exporta o perfil LLVM com o próprio executável instrumentado e confere
que os arquivos do Desktop são idênticos aos originais. O resumo soma
somente as linhas do Desktop cuja execução a jornada isolada acrescenta
ao relatório de produção. A contagem de linhas medidas continua vindo
do relatório de produção, assim como os números de Core e Infra.

Na retomada da GUI v0.3, a jornada original passou sob AT-SPI e não produziu perfil LLVM, pois finalizava o aplicativo com SIGTERM. Com a compilação da retomada, a mesclagem somente dos perfis Rust registrou 37,75% no workspace e 4,08% no desktop, reproduzindo aproximadamente os 37,91% e 4,09% reportados. Esses percentuais baixos medem principalmente a execução dos testes Rust. Para investigar ocorrências futuras, confirme os perfis de cada jornada e compare LH com e sem os perfis GTK usando os mesmos objetos instrumentados.

O relatório local da retomada usou Rust 1.100.1, cargo-llvm-cov 0.9.4 e GTK 4.14.5. Com o mesmo binário, a jornada GTK principal elevou a cobertura do workspace a 86,30% e a do desktop a 81,73%. A tabela inclui também os perfis da jornada v0.3.

|Área|Linhas cobertas / medidas|Cobertura|
|---|---:|---:|
|Core|1213 / 1255|96,65%|
|Infra|1848 / 2007|92,08%|
|Desktop|4874 / 5387|90,48%|
|Workspace|7935 / 8649|91,74%|

## Evidência local dos contratos v1.3

A revisão `930ea1f` passou em 72 testes Rust. O ensaio que requer Distrobox real permaneceu ignorado. Passaram também rustfmt, Clippy, compilação, Rustdoc, instalação temporária do release e as três jornadas GTK. A verificação nativa usou libflatpak 1.14.6 e AppStream em diretórios temporários. Uma conferência adicional da API Flatpak atualizou metadados de um repositório OSTree local assinado. Os testes OCI usaram respostas simuladas e socket Unix isolado.

O relatório final reúne os perfis LLVM das jornadas principal e v0.3. Uma tentativa anterior parou em `refuse_unsupported_or_changed_runtime_before_effect` com `Process` em vez de `Unavailable`. A repetição integral passou com as mesmas asserções.

| Área | Linhas cobertas / medidas | Cobertura |
|---|---:|---:|
| Core | 1478 / 1530 | 96,60% |
| Infra | 3529 / 3839 | 91,92% |
| Desktop | 4874 / 5387 | 90,48% |
| Workspace | 9881 / 10756 | 91,87% |

### Estabilidade da fixture do Podman

Sob quatro execuções concorrentes, 16 de 100 repetições dos quatro testes de criação falharam antes da correção. O diagnóstico registrou `ETXTBSY` no primeiro `--version`: outro processo podia herdar por instantes um descritor de escrita para a fixture. Os testes agora criam um link em cada diretório temporário para a fixture executável versionada. O arquivo executado permanece estável e os efeitos do Podman simulado continuam isolados. As mesmas 100 repetições passaram após a correção, com as asserções originais.

### Integração GTK da v1.3

A revisão `b85d11d` passou em 75 testes Rust, incluindo o consumidor do contrato e a leitura nativa de AppStream com libflatpak 1.14.6. O ensaio que requer Distrobox real permaneceu ignorado. Passaram rustfmt, Clippy, compilação, Rustdoc, empacotamento e instalação em prefixo temporário.

As jornadas GTK principal, v0.3 e com simulador passaram. A jornada v0.3 mede os controles de ação e valida a retenção do contexto em janela compacta. A validação visual usou 48 capturas regulares e 36 com catálogo e OCI simulados, nos três temas e quatro tamanhos. O simulador confirmou a preparação Flatpak e a referência OCI exata de cada imagem em D11, além do cancelamento da verificação e da criação parada autorizada.

Com os mesmos objetos instrumentados, a comparação dos perfis LLVM produziu estes resultados.

| Perfis incluídos | Desktop | Workspace |
| --- | ---: | ---: |
| Testes Rust | 220 / 6077 (3,62%) | 5260 / 11492 (45,77%) |
| Testes Rust e GTK principal | 4427 / 6077 (72,85%) | 9483 / 11492 (82,52%) |
| Testes Rust e ambas as jornadas GTK | 5258 / 6077 (86,52%) | 10340 / 11492 (89,98%) |

O relatório completo alcançou 96,69% no Core (1517 / 1569) e 92,69% na Infra (3565 / 3846). A medição em `b85d11d` gravou seis perfis da jornada principal e um da v0.3. Uma execução anterior de `coverage.sh` passou durante a revisão do código. Na compilação final, o processo da jornada principal recebeu SIGTERM. As jornadas foram repetidas em sessões Xvfb próprias com o mesmo binário instrumentado e os perfis parciais foram retirados antes da mesclagem.

Desde `930ea1f`, o desktop ganhou 690 linhas medidas e 384 linhas cobertas. Os caminhos de sucesso com catálogo e OCI simulados são exercitados em `test-boxes.sh`, cuja compilação é separada. O relatório conta todas as linhas do binário de produção. As metas originais passaram.

## Evidência local dos contratos v1.4

O workspace passou em 81 testes Rust, incluindo o consumidor congelado v1.4, a migração 003 e a leitura nativa de AppStream com libflatpak 1.14.6. O teste que requer uma Distrobox real permaneceu ignorado. Passaram também rustfmt, Clippy, compilação, Rustdoc e instalação do pacote em prefixo temporário. As fixtures verificaram os parâmetros posicionais nos dois supervisores e a preservação de dados e de instalações preexistentes pelo gerador Flatpak.

As jornadas GTK principal, v0.3 e com Distrobox simulada passaram. A primeira execução da jornada principal detectou que a mensagem de erro de importação havia perdido um trecho esperado pela interface. A mensagem foi ajustada e as jornadas foram reexecutadas com as mesmas asserções.

O relatório inicialmente mediu 88,66% na Infra em um ambiente sem a libflatpak. Para a medição final, a biblioteca e suas dependências foram extraídas em diretório temporário. A suíte instrumentada foi reexecutada com `INSTALLAPPS_TEST_LIBFLATPAK=1`, e o relatório combinou os novos perfis Rust com quatro perfis da jornada GTK principal e um da v0.3. Os pisos de cobertura foram mantidos.

| Área | Linhas cobertas / medidas | Cobertura |
|---|---:|---:|
| Core | 1712 / 1765 | 97,00% |
| Infra | 3819 / 4109 | 92,94% |
| Desktop | 5260 / 6079 | 86,53% |
| Workspace | 10791 / 11953 | 90,28% |

## Evidência local da GUI v0.4

A integração GTK em `4dc13e3` passou pela jornada principal também com o pacote Linux instalado em prefixo temporário. A jornada v0.4 passou com o pacote recompilado em `32467f3` e verificou a preservação do catálogo após a remoção do executável. A galeria de 41 capturas inclui a biblioteca, o editor e a revisão de desinstalação nos três temas e nos quatro tamanhos da matriz. A conferência de capacidades e a autorização de desinstalação também foram registradas. [Reproduzir a galeria](gallery.md#ciclo-de-vida-na-v04)

A validação local usou Ubuntu 24.04, GTK 4.14.5, Rust 1.100.1, cargo-llvm-cov 0.9.4 e libflatpak 1.14.6. Passaram rustfmt, Clippy, compilação, Rustdoc, 83 testes Rust, a instalação temporária e as jornadas GTK principal, v0.3, v0.4 e com Distrobox simulada. Entre os testes Rust passaram o consumidor do contrato e a leitura nativa de AppStream. O ensaio opcional com Distrobox real permaneceu ignorado. O sandbox bloqueou sockets locais na primeira tentativa. Os testes foram reexecutados com autorização para abrir esses sockets. As jornadas usaram Xvfb, com diagnósticos de foco do GTK e de cache do AT-SPI.

A execução final de `coverage.sh` mesclou os testes Rust com quatro perfis LLVM da jornada principal, um da v0.3 e um da v0.4. O ensaio GTK com Distrobox simulada passou em compilação própria. Todos os pisos de cobertura foram atingidos.

| Área | Linhas cobertas / medidas | Cobertura |
|---|---:|---:|
| Core | 1712 / 1765 | 97,00% |
| Infra | 3837 / 4109 | 93,38% |
| Desktop | 6277 / 7159 | 87,68% |
| Workspace | 11826 / 13033 | 90,74% |

## Regressão de catálogos AppStream grandes

No Bazzite, o diagnóstico de `5318ac7` encontrou Flatpak 1.18.6, libflatpak
disponível, Flathub de usuário habilitado com GPG, 3.597 aplicativos
retornados no CLI e AppStream de aproximadamente 52 MiB em XML. O índice
do InstallApps não era publicado. Antes da correção, a fixture de 31 MiB
passou, a de 52 MiB retornou `NoMetadata` e a atualização com gzip de
52 MiB expandidos serviu um índice anterior sem o novo aplicativo.

As fixtures geradas em teste agora cobrem XML de 31, 52 e 64 MiB, gzip,
as duas representações na mesma implantação, limite de expansão,
cancelamento, prazo, corrupção, falha isolada por origem e cache
compatível. A fixture inclui Visual Studio Code e Code OSS com IDs
distintos. Os testes verificam atualização explícita e reabertura
offline. Os testes de retomada verificam que uma mudança no remoto
interrompe a atualização antes do acesso à rede e preserva o cache.
Também verificam o filtro de confiança removido, atributos XML
inválidos e o processamento do aplicativo seguinte depois de um
componente ambíguo. Quando dois remotos ultrapassam juntos o limite de
entradas, o catálogo exibe o que coube e reaproveita o índice do outro
remoto assim que o conjunto volta a caber. A validação nativa usou
libflatpak 1.14.6 extraída em diretório temporário.

## Validação da retomada da distribuição

A jornada GTK v0.4 passou com a instalação AppImage na primeira
validação. A retomada recompilou os dois formatos e repetiu a instalação
nativa e a migração em prefixos temporários, com rollback e preservação
de dados. A jornada com Distrobox real continua condicionada a uma
caixa rootless descartável e autorizada.

No Bazzite, os dois formatos passaram pelos testes de instalação em
prefixos descartáveis e o AppImage retornou sua versão em execução
direta. A consulta local da fachada, usando AppStream
real e banco e cache temporários, retornou 3.419 entradas do Flathub.
Encontrou Code e Code OSS, gravou o índice e leu o cache na segunda
consulta. O XML media 53.758.523 bytes e o gzip 11.763.397 bytes. O
diagnóstico sanitizado mostrou remotos de usuário e de sistema ativos.
A instalação existente tinha um lançador gerenciado, um processo em
execução e um executável diferente do novo build.

O build de release produziu um manifesto local coerente para os dois
artefatos. Dois builds consecutivos do AppImage, com as mesmas fontes e
ferramentas, produziram o mesmo SHA-256.

As jornadas detectaram perda da marca de edição em campos recolhidos e
um bloqueio de Tab no rodapé de Explorar. A correção mantém o aviso
de descarte e o acesso por teclado aos métodos de instalação. O teste
de pacote encontrou uma colisão entre a detecção de processos e um
build paralelo. A manutenção verifica o executável gerenciado e usa a
trava da sessão para bloquear uma atualização em uso.

Foram aprovados 115 testes Rust, sete testes Python e quatro jornadas
GTK. Os novos cenários GTK verificam a recuperação de uma leitura de
catálogo rejeitada, a paginação, a falha do preparo Flatpak e da
verificação OCI, a reabertura dos requisitos inválidos e o cancelamento
da criação de uma caixa antes que o contêiner seja criado. Também
verificam a ausência de metadados, a revalidação após a caixa mudar,
o descarte de uma resposta antiga da validação do editor, a recuperação
após falha na abertura do SQLite e a atualização do histórico quando
a execução termina em segundo plano. Os diagnósticos
de linha de comando conferem o lançador ausente e o bloqueio de
manutenção em um diretório de sessão descartável.
Os testes Rust verificam, entre outros casos, a alteração de remotos,
o limite agregado do catálogo e a identidade e o armazenamento da
imagem local.

O relatório de produção registrou 6.583/7.512 linhas no Desktop
(87,63%) e 13.253/14.481 no workspace (91,52%). A jornada isolada
exercitou mais 486 linhas do Desktop. O binário instrumentado de
produção teve o mesmo SHA-256 antes e depois da coleta dos testes Rust
finais. A tabela reúne os resultados dos dois relatórios LCOV.

| Camada | Referência `5318ac7` | Retomada | Linhas | Mínimo / objetivo | Situação |
|---|---:|---:|---:|---:|---|
| Core | 97,00% | 97,40% | 1.720/1.766 | 97% / 99% | Atingido |
| Infra | 93,38% | 95,14% | 4.950/5.203 | 95% / 97% | Atingido |
| Desktop | 87,68% | 94,10% | 7.069/7.512 | 95% / 97% | Abaixo |
| Workspace | 90,74% | 94,88% | 13.739/14.481 | 95% / 97% | Abaixo |

Na retomada seguinte, as quatro jornadas GTK passaram com coleta LLVM. A
medição integrada manteve 1.720/1.766 linhas no Core (97,40%) e
4.950/5.203 na Infra (95,14%). O Desktop passou a 7.130/7.512 (94,91%)
e o workspace a 13.800/14.481 (95,30%). Os novos cenários cobriram
61 linhas adicionais no Desktop. O modo estrito ainda falha no Desktop,
onde faltam sete linhas para 95%. A CI continua com os pisos da transição.

## Validação da Etapa 02A

Na Distrobox Ubuntu 24.04, os testes Rust e as quatro jornadas GTK
passaram com a infraestrutura de `3d2e378`. A primeira medição consolidou
os perfis e a retomada reproduziu os quatro relatórios byte a byte.
O modo estrito retornou 1, com Infra em 91,85% e Workspace em 94,27%.
O teste nativo de AppStream havia retornado cedo porque a libflatpak
estava indisponível na caixa.

A segunda medição exigiu o teste nativo com
`INSTALLAPPS_TEST_LIBFLATPAK=1`. A libflatpak 1.14.6 e as dependências
Ubuntu foram extraídas em diretório privado e carregadas apenas na
sessão de teste. A execução `run.CVog0POd` e sua retomada passaram em
modo estrito. A retomada reaproveitou as seis etapas e reproduziu
`workspace.lcov`, `box-desktop.lcov`, `report.txt` e `summary.txt`
byte a byte.

| Camada | Linhas cobertas / medidas | Cobertura |
| --- | ---: | ---: |
| Core | 1.732 / 1.778 | 97,41% |
| Infra | 4.951 / 5.203 | 95,16% |
| Desktop | 7.612 / 8.001 | 95,14% |
| Workspace | 14.295 / 14.982 | 95,41% |

Em comparação com o relatório local anterior, cuja revisão exata não
foi confirmada, o resultado tem uma linha coberta a menos em
`infra/src/process.rs`. Os avisos de foco GTK, cache AT-SPI e DRI3
persistiram nas sessões Xvfb.

## Evidência local da alpha.1

Ubuntu 24.04 x86_64 em contêiner, GTK 4.14.5, Git CLI, Rust 1.100.1 e cargo-llvm-cov 0.9.4. A execução local da GUI v0.2 com contratos v1.2 teve 41 testes Rust aprovados e um ensaio optativo com Distrobox real ignorado. Passaram compilação de release, Clippy, rustfmt, Rustdoc, instalação em prefixo temporário e validação do lançador com GIO. O ensaio AT-SPI com Xvfb também passou com o pacote extraído, incluindo reabertura do histórico arquivado e remoção com preservação dos dados. A sessão virtual avisou que DRI3 não estava disponível e registrou avisos transitórios do cache AT-SPI. O driver concluiu com renderização Cairo. Esses resultados locais foram registrados em `ee4c9d2` e não atestam a execução da CI remota.

|Área|Linhas cobertas / medidas|Cobertura|
|---|---:|---:|
|Core|1213 / 1255|96,65%|
|Infra|1825 / 1984|91,99%|
|Desktop|4051 / 4588|88,30%|
|Workspace|7089 / 7827|90,57%|

A medição é uma execução local, sujeita a variações em caminhos dependentes do ambiente. A [galeria da GUI v0.2](gallery.md) registra as medidas das colunas e explica como reproduzir as capturas com perfis temporários. Nenhum aplicativo de exemplo foi instalado. O servidor de teste respondeu apenas no loopback e a caixa foi simulada.

## Verificações manuais pendentes

- No Bazzite real, sem iniciar em contêiner, conferir os indicadores de imutabilidade e Podman rootless. Exercitar somente o printf na caixa já autorizada. Confirmar UID, HOME, gerenciadores e visibilidade da saída. Repetir com a caixa parada e conferir o bloqueio.
- Com leitor de tela e alto contraste, percorrer modais, conferir leitura da posição na fila, estados e retorno do foco. Redimensionar durante a edição, testar ampliação e o arraste físico. O teste automático usa o teclado.
- Em instalação Ollama de teste, confirmar modelo local sem contexto automático. Nunca usar dados pessoais para o diagnóstico.

[Índice da documentação](../README.md)
