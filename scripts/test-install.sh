#!/usr/bin/env bash
# Valida o pacote extraído longe do checkout, sem Cargo no PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
archive=${1:-target/installapps-linux-$(uname -m).tar.gz}
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
tar -xzf "$archive" -C "$root"
cd "$root/installapps-linux-$(uname -m)"
test -s LICENSE
test -s instalacao.md
export PREFIX="$root/um prefixo"
export XDG_DATA_HOME="$root/dados"
export PATH="${VALIDATOR_DIR:-/usr/bin}:/usr/bin:/bin"
tool=$PWD/scripts/install.sh
id=io.github.installapps.InstallApps
entry=$PREFIX/share/applications/$id.desktop
bin=$PREFIX/bin/installapps
data=$PREFIX/share/installapps/catalog.sqlite
mkdir -p "$(dirname "$data")" "$PREFIX/bin"
printf 'sentinela' > "$data"
printf 'alheio' > "$bin"
if "$tool"; then exit 1; fi
[[ $(<"$bin") == alheio ]]
mv "$bin" "$root/alheio"
"$tool"
"$tool"
"$tool" update
"$tool" verify
grep -Fx "Exec=\"$bin\"" "$entry"
grep -Fx 'Terminal=false' "$entry"
[[ -s "$PREFIX/share/icons/hicolor/scalable/apps/$id.svg" ]]
(cd / && "$bin" --check-runtime "$entry")
cp "$PREFIX/bin/.installapps.sha256" "$root/receipt"
# Falha após publicar o novo binário e o ícone. Os três arquivos devem voltar.
printf '\n' >> "data/$id.svg"
printf 'inválido\n' > "data/$id.desktop"
sha256sum architecture installapps data/* > SHA256SUMS
if "$tool" update; then exit 1; fi
cmp "$root/receipt" "$PREFIX/bin/.installapps.sha256"
"$tool" verify
printf 'outra-arquitetura\n' > architecture
sha256sum architecture installapps data/* > SHA256SUMS
if "$tool" update; then exit 1; fi
"$tool" verify
printf 'alterado' >> "$entry"
if "$tool" remove; then exit 1; fi
truncate -s -8 "$entry"
"$tool" remove
[[ ! -e $entry && ! -e $bin && ! -e $PREFIX/bin/.installapps.sha256 ]]
[[ ! -e $PREFIX/share/icons/hicolor/scalable/apps/$id.svg && $(<"$data") == sentinela ]]
printf 'Instalação temporária OK\n'
