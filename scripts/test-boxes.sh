#!/usr/bin/env bash
# Injeta caminhos de executáveis descartáveis apenas na cópia de teste.
set -euo pipefail
cd "$(dirname "$0")/.."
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
    if [[ -f started ]]; then printf '%064d nova running\n' 3; exit 0; fi ;;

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
# Evita que a aplicação ou o instalador reutilizem o executável de teste.
export CARGO_TARGET_DIR="$PWD/target/box-journey"
cargo build --manifest-path "$root/Cargo.toml" -p installapps --locked
export INSTALLAPPS_BIN="$CARGO_TARGET_DIR/debug/installapps" INSTALLAPPS_FIXTURE="$root"
unset INSTALLAPPS_PACKAGE
./scripts/test-e2e.sh
