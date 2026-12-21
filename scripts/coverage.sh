#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p coverage
eval "$(cargo llvm-cov show-env --sh)"
test -n "${LLVM_PROFILE_FILE:?}"
cargo llvm-cov clean --workspace
cargo test --workspace --locked
cargo build --locked -p installapps
export INSTALLAPPS_BIN="${CARGO_LLVM_COV_TARGET_DIR:?}/debug/installapps"
unset INSTALLAPPS_PACKAGE INSTALLAPPS_FIXTURE
# The instrumented production binary must answer these without starting GTK.
"$INSTALLAPPS_BIN" --version | grep -E '^InstallApps [0-9]'
"$INSTALLAPPS_BIN" --build-info | grep -Fx 'format=cargo'
"$INSTALLAPPS_BIN" --diagnose | grep -E '^executable="'
"$INSTALLAPPS_BIN" --diagnose --sanitized | grep -Fx 'executable=[omitido]'
"$INSTALLAPPS_BIN" --check-runtime
(
  export XDG_RUNTIME_DIR
  XDG_RUNTIME_DIR=$(mktemp -d)
  trap 'rm -rf -- "$XDG_RUNTIME_DIR"' EXIT
  if "$INSTALLAPPS_BIN" --check-runtime "$XDG_RUNTIME_DIR/ausente.desktop" >"$XDG_RUNTIME_DIR/error" 2>&1; then
    exit 1
  fi
  grep -Fx 'O GIO não conseguiu carregar o lançador.' "$XDG_RUNTIME_DIR/error"
  if flock -x "$XDG_RUNTIME_DIR/installapps.maintenance.lock" "$INSTALLAPPS_BIN" >"$XDG_RUNTIME_DIR/error" 2>&1; then
    exit 1
  fi
  grep -F 'A sessão de manutenção do InstallApps está bloqueada.' "$XDG_RUNTIME_DIR/error"
)
profile_dir=${LLVM_PROFILE_FILE%/*}
run_gtk_journey() {
  local journey=$1 profile
  shift
  local prefix="$profile_dir/installapps-gtk-$journey-"
  LLVM_PROFILE_FILE="$prefix%p-%m.profraw" INSTALLAPPS_GUI_V03= INSTALLAPPS_GUI_V04= env "$@" ./scripts/test-e2e.sh
  for profile in "$prefix"*.profraw; do
    if [[ -s $profile ]]; then
      return 0
    fi
  done
  echo "Jornada GTK $journey sem perfil LLVM. Confira o binário instrumentado e o encerramento do aplicativo." >&2
  return 1
}
run_gtk_journey principal
run_gtk_journey v03 INSTALLAPPS_GUI_V03=1
run_gtk_journey v04 INSTALLAPPS_GUI_V04=1
cargo llvm-cov report --lcov --output-path coverage/workspace.lcov
cargo llvm-cov report | tee coverage/report.txt
./scripts/test-boxes.sh --coverage coverage/box-desktop.lcov
python3 scripts/coverage-summary.py coverage/workspace.lcov \
  --box-desktop-lcov coverage/box-desktop.lcov "$@" | tee coverage/summary.txt
