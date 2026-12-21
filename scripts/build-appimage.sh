#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname -- "$0")/.."
[[ $(uname -s -m) == 'Linux x86_64' ]] || { echo 'Build AppImage requer Linux x86_64.' >&2; exit 1; }
for requirement in file sha256sum; do
  command -v "$requirement" >/dev/null || { echo "Dependência de empacotamento ausente: $requirement" >&2; exit 127; }
done
if ! command -v cargo >/dev/null; then
  if [[ -x .tools/cargo/bin/cargo ]]; then source .tools/env; fi
fi
target=$(realpath -m -- "${CARGO_TARGET_DIR:-target}")
tool_dir=$target/appimage-tools
tool=$tool_dir/appimagetool-1.9.1
runtime=$tool_dir/runtime-x86_64-20251108
tool_url=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
runtime_url=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
mkdir -p -- "$tool_dir"
stage=$(mktemp -d "$target/.appimage.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
checked_tool() {
  local output=$1 url=$2 hash=$3
  if [[ ! -f $output ]]; then
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
      --connect-timeout 15 --max-time 120 "$url" -o "$stage/download"
    printf '%s  %s\n' "$hash" "$stage/download" | sha256sum --check --strict
    install -m755 "$stage/download" "$output"
  fi
  printf '%s  %s\n' "$hash" "$output" | sha256sum --check --strict
  chmod u+x -- "$output"
}
checked_tool "$tool" "$tool_url" ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
checked_tool "$runtime" "$runtime_url" 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
# O alvo privado isola a variante AppImage do release nativo.
run=$(python3 scripts/artifacts.py new packaging)
exec 9<"$run/lock"
flock -n 9
printf 'Alvo privado do AppImage: %s\n' "$run"
CARGO_TARGET_DIR="$run/build" CARGO_BUILD_BUILD_DIR="$run/build" INSTALLAPPS_BUILD_FORMAT=appimage \
  cargo build --locked --release -p installapps
id=io.github.installapps.InstallApps
app=$stage/InstallApps.AppDir
mkdir -p -- "$app/usr/"{bin,share/applications,share/doc/installapps,share/icons/hicolor/scalable/apps}
install -m755 data/appimage/AppRun "$app/AppRun"
install -m755 "$run/build/release/installapps" "$app/usr/bin/"
install -m644 "data/$id.desktop" "$app/usr/share/applications/"
install -m644 "data/$id.svg" "$app/usr/share/icons/hicolor/scalable/apps/"
install -m644 LICENSE "$app/usr/share/doc/installapps/"
# The runtime and its embedded dependencies keep their upstream licenses.
install -m644 docs/development/distribution.md "$app/usr/share/doc/installapps/"
ln -s "usr/share/applications/$id.desktop" "$app/$id.desktop"
ln -s "usr/share/icons/hicolor/scalable/apps/$id.svg" "$app/$id.svg"
ln -s "$id.svg" "$app/.DirIcon"
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2>/dev/null || printf '0')}
name=InstallApps-x86_64.AppImage
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" \
  --runtime-file "$runtime" --no-appstream "$app" "$stage/$name"
APPIMAGE_EXTRACT_AND_RUN=1 "$stage/$name" --build-info > "$stage/appimage-build-info.txt"
(
  cd "$stage"
  sha256sum "$name" > "$name.sha256"
)
for output in "$name" "$name.sha256" appimage-build-info.txt; do
  mv -fT -- "$stage/$output" "$target/$output"
done
printf 'AppImage em %s/%s\n' "$target" "$name"
python3 scripts/artifacts.py complete packaging "${run##*/}" '' discard
