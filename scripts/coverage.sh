#!/usr/bin/env bash
set -euo pipefail
cd -- "${BASH_SOURCE[0]%/*}/.."

fail() { printf 'Cobertura: %s\n' "$*" >&2; exit 1; }
usage() { printf 'Uso: %s [--resume run.ID] [--strict] [--keep-artifacts] [--hotspots N]\n' "$0"; }
resume=
retention=discard
args=()
while (($#)); do
  case $1 in
    --resume)
      if [[ -n $resume || $# -lt 2 || ! $2 =~ ^run\.[a-zA-Z0-9_]+$ ]]; then usage >&2; exit 2; fi
      resume=$2
      shift ;;
    --help|-h) usage; exit 0 ;;
    --strict) args+=("$1") ;;
    --keep-artifacts) retention=keep ;;
    --hotspots)
      if [[ $# -lt 2 || ! $2 =~ ^[0-9]+$ ]]; then usage >&2; exit 2; fi
      args+=("$1" "$2")
      shift ;;
    *) usage >&2; exit 2 ;;
  esac
  shift
done
if [[ -v CARGO_LLVM_COV || -v CARGO_LLVM_COV_TARGET_DIR || -v CARGO_LLVM_COV_BUILD_DIR || -v LLVM_PROFILE_FILE ]]; then
  fail 'Ambiente já instrumentado. Abra uma sessão sem cargo llvm-cov show-env.'
fi
if [[ -n $resume ]]; then
  run=$(python3 scripts/artifacts.py check coverage "$resume") || fail 'Execução inexistente ou inválida.'
else
  run=$(python3 scripts/artifacts.py new coverage)
fi
id=${run##*/}
exec 9<"$run/lock"
flock -n 9 || fail 'Esta execução já está em andamento.'
if [[ -n $resume ]]; then
  [[ -s $run/inputs ]] || fail 'Execução sem identificação.'
  [[ -d $run/workspace && ! -L $run/workspace ]] || fail 'Os alvos instrumentados já foram liberados.'
  if [[ -e $run/completed.json && ! -f $run/keep-artifacts ]]; then
    fail 'Execução concluída. Consulte o relatório publicado ou finalize a limpeza com clean.sh.'
  fi
fi
if [[ $retention == keep ]]; then touch -- "$run/keep-artifacts"; fi
if [[ -f $run/keep-artifacts ]]; then retention=keep; fi
printf 'Execução LLVM: %s. Retomada: ./scripts/coverage.sh --resume %s\n' "$id" "$id"
trap 'code=$?; if (( code )); then printf "Cobertura %s terminou com código %s. Evidências em target/coverage-runs/%s.\n" "$id" "$code" "$id" >&2; fi' EXIT

export CARGO_TARGET_DIR="$run/workspace"
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR"
unset INSTALLAPPS_PACKAGE INSTALLAPPS_FIXTURE INSTALLAPPS_BUILD_FORMAT
mkdir -p -- "$CARGO_TARGET_DIR"
instrument=$(cargo llvm-cov show-env --sh) ||
  fail 'Falha ao preparar LLVM. Confira ./scripts/doctor.sh --coverage.'
eval "$instrument"
[[ ${CARGO_LLVM_COV_TARGET_DIR:-} == "$CARGO_TARGET_DIR" ]] ||
  fail 'Cargo reportou um alvo diferente do diretório privado da execução.'
llvm_bin=$(rustc --print target-libdir)/../bin
export LLVM_PROFDATA=${LLVM_PROFDATA:-$llvm_bin/llvm-profdata}
export LLVM_COV=${LLVM_COV:-$llvm_bin/llvm-cov}

inputs() {
  local roots=(Cargo.toml Cargo.lock core infra desktop data
    scripts/{artifacts.py,coverage.sh,coverage-summary.py,coverage-limits.tsv,test-boxes.sh,test-e2e.sh,accessibility.py,discovery-fixture.rs})
  if [[ -d .cargo ]]; then roots+=(.cargo); fi
  local cargo_config cargo_home=${CARGO_HOME:-$HOME/.cargo}
  # Hash configuration without recording private environment values.
  {
    git ls-files --cached --others --exclude-standard -z -- "${roots[@]}" |
      LC_ALL=C sort -zu |
      while IFS= read -r -d '' path; do
        if [[ -f $path ]]; then sha256sum -- "$path" || exit; fi
      done || return
    for cargo_config in "$cargo_home/config" "$cargo_home/config.toml"; do
      if [[ -f $cargo_config ]]; then sha256sum -- "$cargo_config" || return; fi
    done
    rustc -vV && cargo --version && cargo llvm-cov --version &&
      sha256sum -- "$LLVM_PROFDATA" "$LLVM_COV" && pkg-config --modversion gtk4 gio-2.0 || return
    printf '%s\0' "$PWD" "$instrument" "${CC:-}" "${RUSTFLAGS:-}" "${CARGO_ENCODED_RUSTFLAGS:-}" \
      "${PKG_CONFIG_PATH:-}" "${INSTALLAPPS_TEST_LIBFLATPAK+set}" "${LD_LIBRARY_PATH:-}" \
      "${LC_ALL:-}" "${LC_CTYPE:-}" "${LANG:-}"
  } | sha256sum
}
fingerprint=$(inputs) || fail 'Falha ao identificar entradas. Confira Rust, LLVM e GTK com doctor --coverage.'
if [[ -s $run/inputs ]]; then
  [[ $(<"$run/inputs") == "$fingerprint" ]] || fail 'Entradas incompatíveis com a execução. Inicie uma medição nova.'
else
  printf '%s\n' "$fingerprint" > "$run/inputs"
fi

stage_files() {
  local name=$1 attempt=$2
  files=("$attempt"/*.profraw)
  (("${#files[@]}")) || fail "Perfis LLVM ausentes na etapa $name. Confira o binário e seu encerramento."
  if [[ $name == box ]]; then files+=("$attempt/box-desktop.lcov"); fi
  local file
  for file in "${files[@]}"; do
    [[ -s $file ]] || fail "Evidência vazia ou ausente na etapa $name."
  done
}
shopt -s nullglob
files=()
stage() {
  local name=$1 attempt seal=$run/$1.sha256
  shift
  if [[ -f $seal.attempt ]]; then
    attempt=$(<"$seal.attempt")
    stage_files "$name" "$attempt"
    sha256sum -- "${files[@]}" | cmp -s -- "$seal" - ||
      fail "Evidências incompatíveis ou incompletas na etapa $name. Inicie uma medição nova."
    printf 'Reutilizando etapa %s.\n' "$name"
    return
  fi
  attempt=$(mktemp -d "$run/$name.XXXXXXXX")
  "$@" "$attempt"
  stage_files "$name" "$attempt"
  "$LLVM_PROFDATA" merge -failure-mode=any -sparse "$attempt"/*.profraw -o "$attempt/check.profdata" ||
    fail "Perfis LLVM incompatíveis na etapa $name."
  sha256sum -- "${files[@]}" > "$seal.tmp"
  mv -fT -- "$seal.tmp" "$seal"
  printf '%s\n' "$attempt" > "$seal.attempt.tmp"
  mv -fT -- "$seal.attempt.tmp" "$seal.attempt"
}

objects() {
  find "$CARGO_TARGET_DIR/debug" -type f -executable -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum
}
check_objects() {
  objects | cmp -s -- "$run/objects.sha256" - ||
    fail 'Objetos instrumentados ausentes ou alterados. Inicie uma medição nova.'
}
rust_tests() (
  export LLVM_PROFILE_FILE="$1/rust-%p-%m.profraw"
  cargo test --workspace --locked
  cargo build --locked -p installapps
  objects > "$run/objects.sha256"
)
stage rust rust_tests
check_objects
export INSTALLAPPS_BIN="$CARGO_TARGET_DIR/debug/installapps"
[[ -x $INSTALLAPPS_BIN ]] || fail 'Executável instrumentado ausente.'

runtime_checks() (
  export LLVM_PROFILE_FILE="$1/runtime-%p-%m.profraw"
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
)
stage runtime runtime_checks

run_gtk_journey() {
  local journey=$1 override=$2 attempt=$3
  local flags=()
  if [[ -n $override ]]; then flags+=("$override"); fi
  LLVM_PROFILE_FILE="$attempt/gtk-$journey-%p-%m.profraw" \
    INSTALLAPPS_GUI_V03= INSTALLAPPS_GUI_V04= env "${flags[@]}" ./scripts/test-e2e.sh
}
stage principal run_gtk_journey principal ''
stage v03 run_gtk_journey v03 INSTALLAPPS_GUI_V03=1
stage v04 run_gtk_journey v04 INSTALLAPPS_GUI_V04=1

box_journey() {
  INSTALLAPPS_GUI_V03= INSTALLAPPS_GUI_V04= INSTALLAPPS_BOX_COVERAGE_DIR="$1" \
    ./scripts/test-boxes.sh --coverage "$1/box-desktop.lcov"
}
stage box box_journey

[[ $(inputs) == "$fingerprint" ]] || fail 'Entradas mudaram durante a medição.'
check_objects
# cargo llvm-cov report reads *.profraw immediately under its target.
# Link only the profiles from completed phases.
declare -A expected=()
for name in rust runtime principal v03 v04; do
  attempt=$(<"$run/$name.sha256.attempt")
  stage_files "$name" "$attempt"
  sha256sum -- "${files[@]}" | cmp -s -- "$run/$name.sha256" - || fail "Evidências da etapa $name foram alteradas."
  for profile in "${files[@]}"; do
    link=$CARGO_TARGET_DIR/$name-${profile##*/}
    expected[$link]=1
    if [[ ! -L $link && ! -e $link ]]; then ln -s -- "$profile" "$link"; fi
    [[ -L $link && $(readlink -- "$link") == "$profile" ]] ||
      fail "Perfil inesperado no alvo LLVM da etapa $name."
  done
done
for profile in "$CARGO_TARGET_DIR"/*.profraw; do
  [[ ${expected[$profile]:-} ]] || fail 'Perfil não registrado encontrado no alvo LLVM.'
done

report_dir=$run/reports
mkdir -p -- "$report_dir"
report() {
  if ! cargo llvm-cov report --failure-mode any "$@" 2>"$report_dir/llvm.log" ||
     grep -Eiq 'warning:|error:|mismatch' "$report_dir/llvm.log"; then
    cat "$report_dir/llvm.log" >&2
    fail 'Falha de consolidação LLVM. Confira objetos e perfis da execução.'
  fi
}
report --lcov --output-path "$report_dir/workspace.lcov"
report > "$report_dir/report.txt"
box_attempt=$(<"$run/box.sha256.attempt")
stage_files box "$box_attempt"
sha256sum -- "${files[@]}" | cmp -s -- "$run/box.sha256" - || fail 'Evidência da jornada de caixa foi alterada.'
cp -- "$box_attempt/box-desktop.lcov" "$report_dir/"
result=0
python3 scripts/coverage-summary.py "$report_dir/workspace.lcov" \
  --box-desktop-lcov "$report_dir/box-desktop.lcov" "${args[@]}" | tee "$report_dir/summary.txt" || result=$?
if (( result > 1 )); then fail 'Relatórios LCOV incompletos ou incompatíveis.'; fi
[[ ! -L coverage && ! -L coverage/runs ]] || fail 'Destino dos relatórios usa link simbólico.'
mkdir -p coverage/runs
pending=$(mktemp -d 'coverage/.report.XXXXXXXX')
publication=coverage/runs/$id.${pending##*.}
cp -- "$report_dir/"{workspace.lcov,box-desktop.lcov,report.txt,summary.txt} "$pending/"
mv -T -- "$pending" "$publication"
printf 'Relatórios consolidados: %s\n' "$publication"
if (( result == 0 )); then
  python3 scripts/artifacts.py complete coverage "$id" "${publication##*/}" "$retention"
fi
exit "$result"
