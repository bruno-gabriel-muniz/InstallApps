#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null 2>&1; then
  if [[ -x "$PWD/.tools/cargo/bin/cargo" ]]; then
    export CARGO_HOME="$PWD/.tools/cargo"
    export RUSTUP_HOME="$PWD/.tools/rustup"
    export PATH="$CARGO_HOME/bin:$PATH"
  else
    echo 'Cargo não foi encontrado. Instale Rust estável com rustup ou adicione Cargo ao PATH.' >&2
    exit 127
  fi
fi
INSTALLAPPS_BUILD_FORMAT=native cargo build --locked --release -p installapps
target=${CARGO_TARGET_DIR:-target}
arch=$(uname -m)
name=installapps-linux-$arch
stage=$(mktemp -d "$target/.package.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
bundle=$stage/$name
mkdir -p "$bundle/scripts" "$bundle/data"
install -m755 "$target/release/installapps" "$bundle/installapps"
install -m755 scripts/{install,diagnose-install}.sh "$bundle/scripts/"
install -m755 install.sh "$bundle/"
install -m755 scripts/update-release.py "$bundle/scripts/"
install -m644 scripts/{package,diagnose-flatpak}.py "$bundle/scripts/"
install -m644 LICENSE "$bundle/"
install -m644 docs/user/installation.md "$bundle/instalacao.md"
install -m644 data/io.github.installapps.InstallApps.{desktop,svg} "$bundle/data/"
(
  cd "$bundle"
  printf '%s\n' "$arch" > architecture
  sha256sum architecture installapps data/* > SHA256SUMS
)
tar -C "$stage" -czf "$stage/$name.tar.gz" "$name"
"$bundle/installapps" --build-info > "$stage/native-build-info.txt"
(cd "$stage" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
for file in "$name.tar.gz" "$name.tar.gz.sha256" native-build-info.txt; do
  mv -fT "$stage/$file" "$target/$file"
done
printf 'Pacote em %s/%s.tar.gz\n' "$target" "$name"
