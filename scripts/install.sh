#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
prefix=${PREFIX:-$HOME/.local}
id=io.github.installapps.InstallApps
[[ "$prefix" == /* && "$prefix" != / ]] || exit 2
bin=$prefix/bin/installapps
entry=$prefix/share/applications/$id.desktop
icon=$prefix/share/icons/hicolor/scalable/apps/$id.svg
case "${1:-install}" in
  install)
    cargo build --locked -p installapps
    install -Dm755 "${CARGO_TARGET_DIR:-target}/debug/installapps" "$bin"
    install -Dm644 "data/$id.svg" "$icon"
    install -Dm644 "data/$id.desktop" "$entry"
    printf 'Executável em %s. Inclua a pasta bin no PATH da sessão gráfica.\n' "$bin"
    ;;
  remove)
    rm -f -- "$bin" "$entry" "$icon"
    ;;
  *) echo 'Use install ou remove.' >&2; exit 2 ;;
esac
