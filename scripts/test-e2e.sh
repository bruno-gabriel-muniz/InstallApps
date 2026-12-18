#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(id -u)" != 0
if [[ -z ${INSTALLAPPS_BIN:-} && -z ${INSTALLAPPS_PACKAGE:-} ]]; then
  cargo build --locked -p installapps
  export INSTALLAPPS_BIN="$PWD/target/debug/installapps"
fi
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
export HOME=$root XDG_DATA_HOME=$root/data XDG_CONFIG_HOME=$root/config XDG_CACHE_HOME=$root/cache XDG_RUNTIME_DIR=$root/runtime
mkdir -m700 "$XDG_RUNTIME_DIR"
if [[ -n ${INSTALLAPPS_PACKAGE:-} ]]; then
  unset PREFIX
  tar -xzf "$INSTALLAPPS_PACKAGE" -C "$root"
  installer="$root/installapps-linux-$(uname -m)/scripts/install.sh"
  "$installer" install
  "$installer" verify
  export INSTALLAPPS_BIN="$root/.local/bin/installapps"
  test -f "$XDG_DATA_HOME/applications/io.github.installapps.InstallApps.desktop"
fi
export GDK_BACKEND=x11 GTK_A11Y=atspi GSK_RENDERER=cairo GSETTINGS_BACKEND=memory
unset DBUS_SESSION_BUS_ADDRESS WAYLAND_DISPLAY
timeout 240 dbus-run-session -- xvfb-run -a -s '-screen 0 1920x1080x24' /usr/bin/python3 scripts/accessibility.py
if [[ -n ${INSTALLAPPS_PACKAGE:-} ]]; then
  "$installer" remove
  test -s "$XDG_DATA_HOME/installapps/catalog.sqlite"
fi
