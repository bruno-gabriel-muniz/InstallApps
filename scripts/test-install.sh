#!/usr/bin/env bash
# Valida o pacote extraído longe do checkout, sem Cargo no PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
archive=$(realpath -- "${1:-${CARGO_TARGET_DIR:-target}/installapps-linux-$(uname -m).tar.gz}")
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
tar -xzf "$archive" -C "$root"
cd "$root/installapps-linux-$(uname -m)"
test -s LICENSE
test -s instalacao.md
./installapps --version
./installapps --build-info | grep -Fx "format=native"
./installapps --build-info | grep -E "^source_sha256=[0-9a-f]{64}$"
./installapps --diagnose --sanitized | grep -Fx "executable=[omitido]"
export HOME="$root/home" XDG_RUNTIME_DIR="$root/session" XDG_DATA_DIRS="$root/desktop"
mkdir -m700 -- "$HOME" "$XDG_RUNTIME_DIR"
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
./install.sh --install "$archive"
cmp ./installapps "$bin"
# Reinstalar com o mesmo artefato é seguro e independe de Cargo ou rede.
./install.sh --install "$archive"
./install.sh --update "$archive"
"$tool" verify
grep -Fx "Exec=\"$bin\"" "$entry"
grep -Fx 'Terminal=false' "$entry"
[[ -s "$PREFIX/share/icons/hicolor/scalable/apps/$id.svg" ]]
(cd / && "$bin" --check-runtime "$entry")
cp "$PREFIX/bin/.installapps.sha256" "$root/receipt"
cp "$bin" "$root/binary"
mkdir -p "$XDG_DATA_DIRS/applications" "$root/alternate"
cp "$bin" "$root/alternate/installapps"
printf '[Desktop Entry]\nExec=distrobox-enter dev-box -- installapps\n' > "$XDG_DATA_DIRS/applications/InstallApps-dev.desktop"
report=$(PATH="$root/alternate:$PATH" ./install.sh --diagnose --sanitized)
grep -Fx 'distinct_executables=2' <<< "$report"
grep -Fx 'path_resolution=other' <<< "$report"
grep -Fx 'launchers=2' <<< "$report"
grep -Fx 'distrobox_launchers=1' <<< "$report"
if [[ $report == *"$root"* ]]; then exit 1; fi
# Uma sessão gráfica mantém um bloqueio compartilhado até encerrar.
(
  exec 5>"$XDG_RUNTIME_DIR/installapps.maintenance.lock"
  flock -s 5
  if "$tool" --update "$archive"; then exit 1; fi
)
cmp "$bin" "$root/binary"
printf 'pacote danificado' > "$root/invalido.tar.gz"
if "$tool" --update "$root/invalido.tar.gz"; then exit 1; fi
if "$tool" --update "$archive" --sha256 "$(printf '%064d' 0)"; then exit 1; fi
cmp "$bin" "$root/binary"
# O mesmo número de versão pode identificar builds diferentes.
cp ./installapps "$root/compiled"
printf 'nova compilação\n' >> installapps
sha256sum architecture installapps data/* > SHA256SUMS
"$tool" --update
cmp installapps "$bin"
test -s "$PREFIX/bin/.installapps-previous"
"$tool" --rollback
cmp "$bin" "$root/binary"
cmp "$root/receipt" "$PREFIX/bin/.installapps.sha256"
cp "$root/compiled" ./installapps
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
