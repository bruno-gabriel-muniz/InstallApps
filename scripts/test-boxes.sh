#!/usr/bin/env bash
# Injeta caminhos de executáveis descartáveis apenas na cópia de teste.
set -euo pipefail
cd "$(dirname "$0")/.."
report=
if [[ ${1:-} == --coverage && $# == 2 ]]; then
  report=$(realpath -m "$2")
elif (( $# )); then
  echo "Uso: $0 [--coverage relatório.lcov]" >&2
  exit 2
fi
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
cp -R Cargo.toml Cargo.lock core desktop infra data "$root/"
cp infra/tests/create.sh "$root/distrobox-create"
cp infra/tests/runtime.sh "$root/runtime"
cat > "$root/podman" <<'MOCK'
#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
case "$2" in
  exec)
    if [[ $6 == "$(printf %064d 1)" && $* == *' -n -s' ]] &&
       mv plan-delay plan-started 2>/dev/null; then
      for _ in {1..60}; do
        [[ ! -f plan-release ]] || break
        sleep 0.05
      done
      touch plan-finished
    fi
    if [[ -f started && $6 == "$(printf %064d 3)" ]]; then
      [[ $* == *' probe '* ]] && { printf 'aarch64\ndnf\nID=fedora\nVERSION_ID="42"\n'; exit 0; }
      [[ $* == *' -n -s' ]] && exec /bin/bash -n -s
      exit 2
    fi
    if [[ -f changed && $* == *' tools bash '* ]]; then
      printf '%s\n' no no unknown yes yes no unknown yes yes no
      exit 0
    fi
    exec ./runtime "$@" ;;
  ps)
    ./runtime "$@"
    if [[ -f hide-created ]]; then exit 0; fi
    if [[ -f started ]]; then printf '%064d nova running\n' 3; exit 0; fi ;;
  pull)
    if [[ -f pull-delay ]]; then
      printf '%s\n' "$$" > pull-started
      exec sleep 30
    fi ;;
esac
exec ./distrobox-create "$@"
MOCK
chmod 700 "$root"/{podman,runtime,distrobox-create}
sed -i -e "s|binary: \"podman\".into()|binary: \"$root/podman\".into()|" \
       -e "s|creator: \"distrobox-create\".into()|creator: \"$root/distrobox-create\".into()|" \
       -e 's/nested: container,/nested: || false,/' \
       -e 's/installed: || command_available("distrobox"),/installed: || true,/' "$root/infra/src/system.rs"
grep -Fq "$root/podman" "$root/infra/src/system.rs"
grep -Fq "$root/distrobox-create" "$root/infra/src/system.rs"
# A fachada e as validações permanecem no caminho normal. Só as consultas
# externas são substituídas no checkout temporário usado neste ensaio.
cp scripts/discovery-fixture.rs "$root/infra/src/discovery_fixture.rs"
printf '\nmod discovery_fixture;\n' >> "$root/infra/src/lib.rs"
sed -i -e 's/super::flatpak::apps(mode, cancel)/{ let _ = cancel; super::discovery_fixture::apps(mode) }/' \
       -e 's/super::flatpak::check(selected, cancel)/{ let _ = cancel; super::discovery_fixture::check(selected) }/' \
       -e 's/container: container(),/container: false,/' \
       -e 's/managers: managers(),/managers: [managers(), vec!["flatpak".into()]].concat(),/' \
       "$root/infra/src/system.rs"
sed -i 's/super::oci::verify(reference, arch, cancel)/{ let _ = cancel; super::discovery_fixture::verify(reference, arch) }/' \
    "$root/infra/src/creator.rs"
# Evita que a aplicação ou o instalador reutilizem o executável de teste.
run=
if [[ -z $report || -z ${INSTALLAPPS_BOX_COVERAGE_DIR:-} ]]; then
  run=$(python3 scripts/artifacts.py new tests)
  exec 9<"$run/lock"
  flock -n 9
  printf 'Alvo privado da jornada: %s\n' "$run"
  export CARGO_TARGET_DIR="$run/build"
else
  export CARGO_TARGET_DIR="$INSTALLAPPS_BOX_COVERAGE_DIR/target"
fi
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR"
if [[ -n $report ]]; then
  evidence=${INSTALLAPPS_BOX_COVERAGE_DIR:-$run}
  if [[ -z ${CARGO_LLVM_COV:-} ]]; then
    instrument=$(cargo llvm-cov show-env --sh)
    eval "$instrument"
  fi
  export LLVM_PROFILE_FILE="$root/box-build-%p-%m.profraw"
fi
cargo build --manifest-path "$root/Cargo.toml" -p installapps --locked
if [[ -n $report ]]; then export LLVM_PROFILE_FILE="$evidence/box-gtk-%p-%m.profraw"; fi
export INSTALLAPPS_BIN="$CARGO_TARGET_DIR/debug/installapps" INSTALLAPPS_FIXTURE="$root"
unset INSTALLAPPS_PACKAGE
./scripts/test-e2e.sh
if [[ -n $report ]]; then
  # Filtra o escopo pela cópia idêntica do Desktop. Os adaptadores alterados
  # para a fixture continuam sendo medidos na compilação normal.
  diff -qr desktop "$root/desktop"
  llvm_bin=$(rustc --print target-libdir)/../bin
  profiles=("$evidence"/box-gtk-*.profraw)
  for profile in "${profiles[@]}"; do
    [[ -s $profile ]] || { echo 'Jornada Distrobox sem perfil LLVM válido.' >&2; exit 1; }
  done
  "${LLVM_PROFDATA:-$llvm_bin/llvm-profdata}" merge -failure-mode=any -sparse "${profiles[@]}" -o "$evidence/box.profdata"
  "${LLVM_COV:-$llvm_bin/llvm-cov}" export -format=lcov -instr-profile="$evidence/box.profdata" \
    "$INSTALLAPPS_BIN" "$root/desktop/src" 2>"$evidence/box-llvm.log" |
    awk -v "from=SF:$root/" -v "to=SF:$PWD/" 'index($0, from) == 1 { $0 = to substr($0, length(from) + 1) } { print }' > "$report"
  if [[ -s $evidence/box-llvm.log ]]; then
    cat -- "$evidence/box-llvm.log" >&2
    exit 1
  fi
  grep -q '^SF:' "$report"
fi
if [[ -n $run ]]; then
  python3 scripts/artifacts.py complete tests "${run##*/}" '' discard
fi
