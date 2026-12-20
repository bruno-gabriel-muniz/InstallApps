#!/usr/bin/env bash
# Diagnóstico somente leitura. A saída sanitizada usa valores controlados.
set -euo pipefail
safe=false
if [[ ${1:-} == --sanitized ]]; then safe=true; shift; fi
(($# == 0)) || { printf 'Use --diagnose [--sanitized]\n' >&2; exit 2; }
id=io.github.installapps.InstallApps
prefix=${PREFIX:-$HOME/.local}
data_home=${XDG_DATA_HOME:-$HOME/.local/share}
cache_home=${XDG_CACHE_HOME:-$HOME/.cache}
[[ $data_home == /* ]] || data_home=$HOME/.local/share
[[ $cache_home == /* ]] || cache_home=$HOME/.cache
share=$data_home
if [[ -n ${PREFIX:-} ]]; then share=$prefix/share; fi
bin=$prefix/bin/installapps
entry=$share/applications/$id.desktop
receipt=$prefix/bin/.installapps.sha256

if [[ -e /.dockerenv || -e /run/.containerenv || -e /run/systemd/container || -n ${container:-} ]]; then
  printf 'environment=container\n'
else
  printf 'environment=host-or-undetected\n'
fi
if [[ -n ${DISTROBOX_ENTER_PATH:-} || -n ${DISTROBOX_HOST_HOME:-} ]]; then printf 'distrobox=indicated\n'; fi
if [[ -n ${PREFIX:-} ]]; then printf 'prefix=explicit\n'; else printf 'prefix=default\n'; fi
if [[ -n ${XDG_DATA_HOME:-} ]]; then printf 'xdg_data=explicit\n'; else printf 'xdg_data=default\n'; fi
if ! $safe; then printf 'expected_executable=%q\nexpected_launcher=%q\n' "$bin" "$entry"; fi

IFS=: read -r -a path_dirs <<< "$PATH"
declare -A visited=()
binaries=0
for dir in "${path_dirs[@]}" "$prefix/bin"; do
  path=${dir:-.}/installapps
  [[ -f $path && -x $path ]] || continue
  destination=$(realpath -e -- "$path") || continue
  [[ -z ${visited[$destination]+present} ]] || continue
  visited[$destination]=1
  binaries=$((binaries+1))
  if ! $safe; then printf 'executable_candidate=%q\n' "$path"; fi
done
printf 'distinct_executables=%s\n' "$binaries"
selected=$(type -P installapps || :)
if [[ -z $selected ]]; then printf 'path_resolution=missing\n'
elif [[ $selected -ef $bin ]]; then printf 'path_resolution=managed\n'
else printf 'path_resolution=other\n'; fi

if [[ -f $receipt && ! -L $receipt && -f $bin && -f $entry ]]; then
  if sha256sum -- "$bin" "$share/icons/hicolor/scalable/apps/$id.svg" "$entry" 2>/dev/null | cmp -s - "$receipt"; then
    printf 'receipt=verified\n'
  else printf 'receipt=mismatch\n'; fi
else printf 'receipt=missing-or-incomplete\n'; fi
if [[ -f $entry ]] && grep -Fxq -e "Exec=\"$bin\"" -e "Exec=/usr/bin/env APPIMAGE_EXTRACT_AND_RUN=1 \"$bin\"" "$entry"; then printf 'managed_launcher=matches\n'
elif [[ -e $entry || -L $entry ]]; then printf 'managed_launcher=other\n'
else printf 'managed_launcher=missing\n'; fi

if [[ -n ${CARGO_TARGET_DIR:-} ]]; then
  target=$CARGO_TARGET_DIR
else
  target=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)/target
fi
for profile in debug release; do
  if [[ -f $target/$profile/installapps && -f $bin ]]; then
    if cmp -s -- "$target/$profile/installapps" "$bin"; then
      printf 'compiled_%s=identical\n' "$profile"
    else printf 'compiled_%s=different\n' "$profile"; fi
  fi
done

IFS=: read -r -a desktop_dirs <<< "${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
declare -A launchers=()
exports=0
shopt -s nullglob nocaseglob
for dir in "$share" "$data_home" "${desktop_dirs[@]}"; do
  [[ $dir == /* ]] || continue
  for file in "$dir"/applications/*installapps*.desktop; do
    [[ -f $file ]] || continue
    destination=$(realpath -m -- "$file")
    [[ -z ${launchers[$destination]+present} ]] || continue
    launchers[$destination]=1
    if grep -Eiq '^Exec=.*(distrobox|distrobox-enter)' "$file"; then exports=$((exports+1)); fi
    if ! $safe; then printf 'launcher_candidate=%q\n' "$file"; fi
  done
done
shopt -u nullglob nocaseglob
printf 'launchers=%s\ndistrobox_launchers=%s\n' "${#launchers[@]}" "$exports"
active=0
for link in /proc/[0-9]*/exe; do
  exe=$(readlink -- "$link") || continue
  case $exe in
    */installapps|*/'installapps (deleted)')
      active=$((active+1))
      if ! $safe; then printf 'running_executable=%q\n' "$exe"; fi ;;
  esac
done
printf 'running_instances=%s\n' "$active"

if command -v python3 >/dev/null; then
  helper=$(dirname -- "${BASH_SOURCE[0]}")/diagnose-flatpak.py
  python3 "$helper" "$data_home" "$cache_home"
else
  printf 'flatpak_diagnostics=python3_missing\n'
fi
