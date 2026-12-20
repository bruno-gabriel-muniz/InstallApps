#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")/.."
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
appimage=$(realpath -- "${1:-${CARGO_TARGET_DIR:-target}/InstallApps-x86_64.AppImage}")
native=$(realpath -- "${2:-${CARGO_TARGET_DIR:-target}/installapps-linux-x86_64.tar.gz}")
read -r checksum _ < "$appimage.sha256"
printf '%s  %s\n' "$checksum" "$appimage" | sha256sum -c --strict
export HOME=$root XDG_DATA_HOME=$root/data XDG_CACHE_HOME=$root/cache XDG_RUNTIME_DIR=$root/run
mkdir -m700 "$XDG_RUNTIME_DIR"
unset PREFIX
signed_input=(--sha256 "$checksum")
run() { APPIMAGE_EXTRACT_AND_RUN=1 "$@"; }
run "$appimage" --version
run "$appimage" --build-info | grep -Fx format=appimage
run "$appimage" --diagnose | grep -Fx "executable=\"$appimage\""
./install.sh --install "$native"
if ./install.sh --update "$appimage" "${signed_input[@]}"; then
  echo 'Troca de formato sem --migrate aceita.' >&2
  exit 1
fi
./install.sh --update "$appimage" "${signed_input[@]}" --migrate
bin=$HOME/.local/bin/installapps
entry=$XDG_DATA_HOME/applications/io.github.installapps.InstallApps.desktop
grep -Fx "Exec=/usr/bin/env APPIMAGE_EXTRACT_AND_RUN=1 \"$bin\"" "$entry"
run "$bin" --diagnose | grep -Fx "executable=\"$bin\""
./install.sh --check
if [[ ${INSTALLAPPS_TEST_GUI:-0} == 1 ]]; then
  APPIMAGE_EXTRACT_AND_RUN=1 INSTALLAPPS_BIN="$bin" ./scripts/test-e2e.sh
fi
./install.sh --rollback
"$bin" --build-info | grep -Fx format=native
./install.sh --uninstall
[[ ! -e $bin && ! -e $entry ]]
