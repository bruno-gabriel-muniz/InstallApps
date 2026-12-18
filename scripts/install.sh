#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

die() {
  printf '%s\n' "$*" >&2
  exit 1
}

mode=${1:-install}
case $mode in
  install|update|verify|remove|uninstall) ;;
  *) die 'Use install, update, verify ou remove.' ;;
esac
(( EUID != 0 )) || die 'Execute como usuário comum.'
prefix=${PREFIX:-$HOME/.local}
share=$prefix/share
if [[ -z ${PREFIX:-} && ${XDG_DATA_HOME:-} == /* ]]; then
  share=$XDG_DATA_HOME
fi
id=io.github.installapps.InstallApps
bin=$prefix/bin/installapps
icon=$share/icons/hicolor/scalable/apps/$id.svg
entry=$share/applications/$id.desktop
receipt=$prefix/bin/.installapps.sha256
files=("$bin" "$icon" "$entry" "$receipt")

# O caminho Exec entre aspas aceita espaços. Recuse caracteres que
# exigiriam mais uma camada de escape no formato desktop.
[[ $bin != *['"$%\\`']* ]] || die 'O prefixo contém caracteres especiais incompatíveis com o lançador.'
for file in "${files[@]}"; do
  [[ $file == /* && ! $file =~ [[:cntrl:]] ]] || die 'Use caminhos absolutos sem caracteres de controle.'
  resolved=$(realpath -m -- "$file")
  case "$resolved" in
    /usr/*|/etc/*|/bin/*|/sbin/*|/lib*/*|/boot/*|/opt/*|/sys/*|/proc/*|/dev/*) die "Destino de sistema recusado: $file" ;;
  esac
done

runtime() {
  PATH=/usr/bin:/bin:/usr/local/bin command -v git >/dev/null || die 'Instale Git no sistema que abrirá o aplicativo.'
  local libs
  libs=$(LC_ALL=C ldd -r "$1" 2>&1) || die "$libs"
  if [[ $libs == *'not found'* || $libs == *'undefined symbol'* ]]; then
    die "Bibliotecas incompatíveis. Recompile em uma distribuição compatível. $libs"
  fi
  LD_BIND_NOW=1 "$1" --check-runtime
}

if [[ $mode == install || $mode == update ]]; then
  if [[ -f Cargo.toml ]]; then
    ./scripts/build-release.sh
    source_bin=${CARGO_TARGET_DIR:-target}/release/installapps
  else
    sha256sum --check --strict SHA256SUMS
    [[ $(<architecture) == "$(uname -m)" ]] || die 'Arquitetura diferente do sistema principal.'
    source_bin=$PWD/installapps
  fi
  runtime "$source_bin"
  mkdir -p -- "$prefix/bin"
fi

[[ -d $prefix/bin ]] || die 'Instalação não encontrada.'
exec 9< "$prefix/bin"
flock -n 9 || die 'Outro instalador está em andamento.'
owned=false
for file in "${files[@]}"; do
  [[ ! -L $file ]] || die "Link simbólico recusado: $file"
  if [[ -e $file ]]; then
    [[ -f $file && -O $file ]] || die "Arquivo externo: $file"
    owned=true
  fi
done
digest() {
  sha256sum -- "$bin" "$icon" "$entry"
}
if $owned; then
  [[ -f $receipt ]] || die 'Arquivos sem registro de instalação. Mova os arquivos antigos antes de instalar.'
  digest | cmp -s - "$receipt" || die 'Arquivos locais modificados. Confira os arquivos antes de continuar.'
elif [[ $mode != install ]]; then
  die 'Instalação não encontrada.'
fi

verify() {
  runtime "$bin"
  "$bin" --check-runtime "$entry"
  if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$entry"
  fi
  digest | cmp -s - "$receipt"
  printf 'Instalação verificada em %s\n' "$bin"
}
if [[ $mode == verify ]]; then
  verify
  exit
fi

# Temporários na mesma partição de cada arquivo. Preserve o anterior
# até validar também o lançador no destino final.
stages=()
changed=0
cleanup() {
  local rc=$? i
  trap - EXIT INT TERM
  for ((i=changed-1; i>=0; i--)); do
    if $owned; then
      mv -fT -- "${stages[i]}/old" "${files[i]}" || die "Recupere a cópia em ${stages[i]}"
    else
      rm -f -- "${files[i]}"
    fi
  done
  for stage in "${stages[@]}"; do
    rm -rf -- "$stage"
  done
  exit "$rc"
}
trap cleanup EXIT
trap 'exit 1' INT TERM
for file in "${files[@]}"; do
  dir=$(dirname -- "$file")
  mkdir -p -- "$dir"
  stage=$(mktemp -d "$dir/.installapps.XXXXXXXX")
  stages+=("$stage")
  if $owned; then cp -p -- "$file" "$stage/old"; fi
done
if [[ $mode == remove || $mode == uninstall ]]; then
  for file in "${files[@]}"; do
    changed=$((changed+1))
    rm -- "$file"
  done
  changed=0
  printf 'InstallApps removido. Dados pessoais preservados.\n'
  exit
fi
install -m755 "$source_bin" "${stages[0]}/new"
install -m644 "data/$id.svg" "${stages[1]}/new"
while IFS= read -r line; do
  if [[ $line == Exec=* ]]; then
    printf 'Exec="%s"\n' "$bin"
  else
    printf '%s\n' "$line"
  fi
done < "data/$id.desktop" > "${stages[2]}/new"
chmod 644 "${stages[2]}/new"
for i in "${!files[@]}"; do
  if (( i == 3 )); then digest > "${stages[i]}/new"; fi
  changed=$((i+1))
  mv -fT -- "${stages[i]}/new" "${files[i]}"
done
verify
changed=0
