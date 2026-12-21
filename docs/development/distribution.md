# Distribuição Linux

Para instalar na sua máquina, use o [guia de instalação](../user/installation.md). Esta página explica como preparar os arquivos que outra pessoa vai receber e como conferir sua origem.

O pacote nativo usa as bibliotecas do sistema. O AppImage x86_64
experimental contém o executável, os recursos desktop e o runtime Type 2
do projeto AppImage. Nesta primeira embalagem o GTK, GLib/GIO, libflatpak,
libc e bibliotecas do driver gráfico vêm do ambiente de execução. Isso
mantém o carregamento da libflatpak no mesmo conjunto de bibliotecas do
host. O AppRun também mantém o PATH e os diretórios XDG existentes.
Git, Bash, Flatpak, Podman e Distrobox continuam a ser ferramentas do
ambiente atual. Compilar em uma Distrobox continua independente de abrir
o AppImage no host.

O runtime Type 2 usa MIT e inclui componentes redistribuídos com licenças
próprias no código upstream. O appimagetool é uma ferramenta de build. O
AppDir inclui a licença MIT do InstallApps. [AppDir](https://docs.appimage.org/reference/appdir.html) · [Runtime Type 2](https://github.com/AppImage/type2-runtime/tree/20251108) · [appimagetool 1.9.1](https://github.com/AppImage/appimagetool/releases/tag/1.9.1)

Os SHA-256 fixados no script validam as ferramentas antes de usá-las.
O appimagetool recebe o runtime fixado como entrada para evitar um
download da versão mais recente. Após preencher `target/appimage-tools`
e o cache do Cargo, repita o build offline com a mesma toolchain e
bibliotecas do sistema. Igualdade byte a byte entre máquinas exige
também controlar o compilador e o ambiente.

O runtime estático informa as licenças em `--appimage-help`. Para
redistribuir, acompanhe o artefato com esses avisos e com acesso ao
código-fonte correspondente e às instruções de recompilação do runtime,
inclusive o patch do libfuse 3.15.0 (LGPL 2.1). O código do AppDir está
neste repositório. As ferramentas e fontes de terceiros mantêm as licenças
próprias. [Instruções de build](https://github.com/AppImage/type2-runtime/blob/20251108/BUILD.md) · [Patch do libfuse](https://github.com/AppImage/type2-runtime/tree/20251108/patches/libfuse) · [Fonte do libfuse 3.15.0](https://github.com/libfuse/libfuse/tree/fuse-3.15.0)

A integração de menu usa a mesma identificação da instalação nativa.
O lançador registrado usa extração automática temporária, que dispensa
FUSE. O caminho persistente continua em `~/.local/bin/installapps`, ou
sob o PREFIX explícito. A compatibilidade depende do GTK e da glibc do
host. Em execução direta, `APPIMAGE_EXTRACT_AND_RUN=1` é a alternativa
quando a montagem FUSE não estiver disponível.

## Artefatos e assinatura

O workflow manual **Build Linux release candidates** compila e verifica
os dois formatos, gera somas SHA-256, informações de build e um manifesto
`release.json` para x86_64. Use uma árvore limpa com o mesmo commit nos
dois builds. O workflow disponibiliza candidatos na execução do Actions,
sem criar release ou tag.

Antes de uma publicação, o mantenedor confere o commit, os testes e a
compatibilidade nas distribuições que pretende anunciar. Prepare os
avisos de licenças e o código-fonte correspondente ao runtime. Gere a
assinatura destacada de `release.json` com a chave já autorizada por
uma âncora estabelecida fora do canal de download. Promova o manifesto,
a assinatura, os arquivos e as notas da versão juntos. A tag usada pelo
link de notas tem formato `v<versão>`. Nenhuma credencial deve entrar no
repositório ou no trabalho de build. [Fluxo de atualização](../user/update.md)

Com a chave e o artefato já aprovados, o mantenedor pode assinar
localmente com `gpg --local-user IMPRESSAO_DIGITAL --detach-sign
--output release.json.sig release.json`. Publique a chave pública por
um canal independente já confiado.

A assinatura GPGV é verificada antes de interpretar o manifesto. O
atualizador externo só aceita o incremento de versão no formato da
instalação atual e a aprovação vinculada ao manifesto e à versão e ao
formato da instalação conferida.
O instalador verifica os bytes da cópia privada, consulta o bloqueio da
sessão e mantém uma versão anterior. O usuário conclui a operação após
fechar a interface. Para automatizar esse fechamento a partir da GUI,
veja a [proposta de manutenção v1.6](contracts-v1.6-proposal.md).


## Ciclo de vida dos builds locais

A variante AppImage compila em `target/packaging-runs/appimage.*/build`.
Depois de verificar o executável e publicar o AppImage, sua soma e
`appimage-build-info.txt`, o script libera esse alvo. A construção
interrompida ou com falha preserva o alvo para investigação. As ferramentas
em `appimage-tools` e os pacotes finais seguem no diretório de saída, que
pode ser escolhido com `CARGO_TARGET_DIR`.

O pacote nativo reutiliza `release` no alvo convencional selecionado.
O staging do pacote nativo e do AppImage e os prefixos temporários de
instalação são retirados ao sair normalmente ou após falha tratada pelo
script. As jornadas GTK comuns reutilizam `target/debug` quando compilam
o executável e usam ambiente temporário para os dados de teste. Capturas
explicitamente solicitadas ficam no destino da galeria.

Para futuras reduções, avalie suprimir objetos incrementais em builds
especializados descartáveis, medindo o custo de repetir uma etapa após
falha. A configuração dev já omite símbolos de depuração. Alterar níveis
de símbolos, stripping ou LTO requer medir tamanho, tempo de compilação
e capacidade de diagnóstico nos perfis convencionais e nos pacotes.
