#!/usr/bin/env bash
set -euo pipefail

die() { printf '%s\n' "$*" >&2; exit 1; }
usage() {
  cat <<'HELP'
Uso
  ./install.sh --install [pacote.tar.gz | arquivo.AppImage] [--sha256 HASH]
  ./install.sh --update [pacote.tar.gz | arquivo.AppImage] [--sha256 HASH]
  ./install.sh --check
  ./install.sh --diagnose [--sanitized]
  ./install.sh --rollback
  ./install.sh --uninstall
  ./install.sh --help

No checkout, instalar ou atualizar sem pacote compila a árvore atual.
Para trocar de formato, acrescente --migrate. Para escolher uma versão mais
antiga, acrescente --allow-downgrade. Use somente arquivos de origem confiável.
HELP
}
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)
mode=${1:---install}
if (($#)); then shift; fi
case $mode in
  --install|install) mode=install ;;
  --update|update) mode=update ;;
  --check|verify|check) mode=check ;;
  --diagnose) mode=diagnose ;;
  --rollback) mode=rollback ;;
  --uninstall|remove|uninstall) mode=remove ;;
  --help|help) usage; exit ;;
  *) usage >&2; exit 2 ;;
esac
package= expected= expected_current= expected_version= migrate=false downgrade=false sanitized=false
while (($#)); do
  case $1 in
    --sha256) (($# > 1)) || die 'Informe o SHA-256.'; expected=$2; shift ;;
    --expected-current) (($# > 1)) || die 'Informe a versão instalada esperada.'; expected_current=$2; shift ;;
    --expected-version) (($# > 1)) || die 'Informe a versão candidata esperada.'; expected_version=$2; shift ;;
    --migrate) migrate=true ;;
    --allow-downgrade) downgrade=true ;;
    --sanitized) sanitized=true ;;
    -*) die "Opção desconhecida: $1" ;;
    *) [[ -z $package ]] || die 'Informe apenas um pacote.'; package=$1 ;;
  esac
  shift
done
if [[ $mode == diagnose ]]; then
  args=()
  if $sanitized; then args+=(--sanitized); fi
  exec "$root/scripts/diagnose-install.sh" "${args[@]}"
fi
(( EUID != 0 )) || die 'Execute como usuário comum.'
for tool in realpath sha256sum cmp flock od tr install tar; do
  command -v "$tool" >/dev/null || die "Ferramenta necessária ausente: $tool."
done
if [[ $mode == install || $mode == update || $mode == rollback ]]; then
  command -v python3 >/dev/null || die 'Instale Python 3.11 ou superior para processar pacotes.'
fi
prefix=${PREFIX:-$HOME/.local}
share=$prefix/share
if [[ -z ${PREFIX:-} && ${XDG_DATA_HOME:-} == /* ]]; then share=$XDG_DATA_HOME; fi
id=io.github.installapps.InstallApps
bin=$prefix/bin/installapps
icon=$share/icons/hicolor/scalable/apps/$id.svg
entry=$share/applications/$id.desktop
receipt=$prefix/bin/.installapps.sha256
previous=$prefix/bin/.installapps-previous
files=("$bin" "$icon" "$entry" "$receipt")

[[ $bin != *['"$%\\`']* ]] || die 'O prefixo contém caracteres especiais incompatíveis com o lançador.'
for file in "${files[@]}" "$previous"; do
  [[ $file == /* && ! $file =~ [[:cntrl:]] ]] || die 'Use caminhos absolutos sem caracteres de controle.'
  resolved=$(realpath -m -- "$file")
  case "$resolved" in
    /usr/*|/etc/*|/bin/*|/sbin/*|/lib*/*|/boot/*|/opt/*|/sys/*|/proc/*|/dev/*) die "Destino de sistema recusado: $file" ;;
  esac
done

format() {
  if [[ $(od -An -tx1 -j8 -N3 -- "$1" | tr -d ' \n') == 414902 ]]; then
    printf 'appimage\n'
  else
    printf 'native\n'
  fi
}

run_binary() {
  local target=$1
  shift
  if [[ $(format "$target") == appimage ]]; then
    APPIMAGE_EXTRACT_AND_RUN=1 "$target" "$@" 8<&- 9<&-
  else
    LD_BIND_NOW=1 "$target" "$@" 8<&- 9<&-
  fi
}

runtime() {
  PATH=/usr/bin:/bin:/usr/local/bin command -v git >/dev/null || die 'Instale Git no sistema que abrirá o aplicativo.'
  if [[ $(format "$1") == native ]]; then
    local libs
    libs=$(LC_ALL=C ldd -r "$1" 2>&1) || die "$libs"
    if [[ $libs == *'not found'* || $libs == *'undefined symbol'* ]]; then
      die "Bibliotecas incompatíveis. Recompile em uma distribuição compatível. $libs"
    fi
  fi
  run_binary "$1" --check-runtime
}

version() {
  local banner
  banner=$(run_binary "$1" --check-runtime) || return
  [[ $banner =~ ^InstallApps[[:space:]]([^[:space:]]+) ]] || return 1
  printf '%s\n' "${BASH_REMATCH[1]}"
}

if [[ $mode == install ]]; then mkdir -p -- "$prefix/bin"; fi
[[ -d $prefix/bin ]] || die 'Instalação não encontrada.'
exec 9< "$prefix/bin"
flock -n 9 || die 'Outro instalador está em andamento.'
owned=false
for file in "${files[@]}" "$previous"; do
  [[ ! -L $file ]] || die "Link simbólico recusado: $file"
  if [[ -e $file ]]; then
    [[ -f $file && -O $file ]] || die "Arquivo externo: $file"
    if [[ $file != "$previous" ]]; then owned=true; fi
  fi
done
digest() { sha256sum -- "$bin" "$icon" "$entry"; }
if $owned; then
  [[ -f $receipt ]] || die 'Arquivos sem registro de instalação. Confira os caminhos antes de instalar.'
  digest | cmp -s - "$receipt" || die 'Arquivos locais modificados. Confira os arquivos antes de continuar.'
elif [[ $mode != install ]]; then
  die 'Instalação não encontrada. Use --install.'
fi

desktop_exec() {
  if [[ $(format "$1") == appimage ]]; then
    printf 'Exec=/usr/bin/env APPIMAGE_EXTRACT_AND_RUN=1 "%s"\n' "$bin"
  else
    printf 'Exec="%s"\n' "$bin"
  fi
}
verify() {
  runtime "$bin"
  grep -Fxq "$(desktop_exec "$bin")" "$entry" || die 'Lançador aponta para outro executável.'
  run_binary "$bin" --check-runtime "$entry"
  if command -v desktop-file-validate >/dev/null; then desktop-file-validate "$entry"; fi
  digest | cmp -s - "$receipt"
  printf 'Instalação verificada em %s (%s)\n' "$bin" "$(format "$bin")"
}
if [[ $mode == check ]]; then verify; exit; fi

# A sessão gráfica segura um bloqueio compartilhado desde o início.
if [[ ${XDG_RUNTIME_DIR:-} == /* && -d $XDG_RUNTIME_DIR && -O $XDG_RUNTIME_DIR &&
      $(stat -c '%a' -- "$XDG_RUNTIME_DIR") == 700 ]]; then
  session_lock=$XDG_RUNTIME_DIR/installapps.maintenance.lock
  [[ ! -L $session_lock && ( ! -e $session_lock || ( -f $session_lock && -O $session_lock ) ) ]] ||
    die 'Bloqueio de manutenção inválido.'
  exec 8>> "$session_lock"
  flock -n 8 || die 'InstallApps em execução. Conclua as operações e feche a aplicação antes de continuar.'
fi

running() {
  local link target installed
  installed=$(realpath -m -- "$bin")
  for link in /proc/[0-9]*/exe; do
    target=$(readlink -- "$link") || continue
    case $target in
      "$installed"|"$installed (deleted)")
        die 'InstallApps em execução. Conclua as operações e feche a aplicação antes de continuar.' ;;
    esac
  done
}
running

stages=()
changed=0
scratch=$(mktemp -d)
cleanup() {
  local rc=$? i stage
  trap - EXIT INT TERM
  for ((i=changed-1; i>=0; i--)); do
    if $owned; then
      mv -fT -- "${stages[i]}/old" "${files[i]}" || {
        printf 'Recupere a cópia em %s\n' "${stages[i]}" >&2
        stages[i]=
        rc=1
      }
    else
      rm -f -- "${files[i]}"
    fi
  done
  for stage in "${stages[@]}"; do
    if [[ -n $stage ]]; then rm -rf -- "$stage"; fi
  done
  rm -rf -- "$scratch"
  exit "$rc"
}
trap cleanup EXIT
trap 'exit 1' INT TERM

read_backup() {
  local backup=$1 restore=$2 index hash
  mkdir -- "$restore"
  python3 "$root/scripts/package.py" backup "$backup" "$restore"
  for index in 0 1 2; do
    hash=$(sha256sum < "$restore/$index")
    printf '%s  %s\n' "${hash%% *}" "${files[index]}"
  done | cmp -s - "$restore/3" || die 'Integridade da cópia de recuperação inválida.'
}
if [[ $mode == rollback ]]; then
  [[ -f $previous ]] || die 'Não há versão anterior registrada.'
  restore=$scratch/backup
  read_backup "$previous" "$restore"
  chmod 755 "$restore/0"
  runtime "$restore/0"
elif [[ $mode != remove ]]; then
  payload=$root
  if [[ -z $package && -f $root/Cargo.toml ]]; then
    (cd "$root" && ./scripts/build-release.sh)
    target=${CARGO_TARGET_DIR:-target}
    [[ $target == /* ]] || target=$root/$target
    package=$target/installapps-linux-$(uname -m).tar.gz
  fi
  if [[ -n $package ]]; then
    [[ -r $package && -f $package ]] || die 'Pacote não encontrado.'
    cp -- "$package" "$scratch/package"
    if [[ -n $expected ]]; then
      [[ $expected =~ ^[a-fA-F0-9]{64}$ ]] || die 'SHA-256 inválido.'
      printf '%s  %s\n' "${expected,,}" "$scratch/package" | sha256sum --check --strict
    fi
    if [[ $package == *.AppImage ]]; then
      [[ $(uname -m) == x86_64 ]] || die 'O AppImage requer Linux x86_64.'
      [[ $expected ]] || die 'Informe --sha256 com a soma obtida de origem confiável.'
      [[ $(format "$scratch/package") == appimage ]] || die 'Formato AppImage inválido.'
      [[ -r $root/data/$id.desktop && -r $root/data/$id.svg ]] || die 'Recursos do instalador ausentes.'
      source_bin=$scratch/package
      chmod 755 "$source_bin"
    else
      mkdir "$scratch/data"
      python3 "$root/scripts/package.py" extract "$scratch/package" "$scratch" "$(uname -m)"
      payload=$scratch
    fi
  fi
  if [[ -z ${source_bin:-} ]]; then
    [[ $(<"$payload/architecture") == "$(uname -m)" ]] || die 'Arquitetura diferente do sistema principal.'
    (cd "$payload" && sha256sum --check --strict SHA256SUMS)
    source_bin=$payload/installapps
  fi
  runtime "$source_bin"
  candidate=$(version "$source_bin")
  [[ -z $expected_version || $candidate == "$expected_version" ]] ||
    die 'A versão do executável diverge do manifesto aprovado.'
  printf 'Candidata %s (%s) · destino %s\n' "$candidate" "$(format "$source_bin")" "$bin"
  if $owned; then
    current=$(version "$bin") || current=
    if [[ -z $current ]]; then
      $downgrade || die 'Versão instalada ilegível. Confira a origem e use --allow-downgrade para confirmar a substituição.'
      current=unknown
    fi
    [[ -z $expected_current || $current == "$expected_current" ]] ||
      die 'A versão instalada mudou desde a aprovação.'
    printf 'Instalada %s (%s)\n' "$current" "$(format "$bin")"
    if [[ $(format "$source_bin") != "$(format "$bin")" ]] && ! $migrate; then
      die 'Para confirmar a troca de formato, repita com --migrate.'
    fi
    if [[ $current != unknown && -r $root/scripts/package.py ]]; then
      comparison=$(python3 "$root/scripts/package.py" compare "$candidate" "$current")
      [[ $comparison != older ]] || $downgrade || die 'Versão anterior. Use --allow-downgrade para confirmar.'
    fi
  else
    printf 'Instalação nova.\n'
  fi
fi

running
for file in "${files[@]}"; do
  dir=$(dirname -- "$file")
  mkdir -p -- "$dir"
  stage=$(mktemp -d "$dir/.installapps.XXXXXXXX")
  stages+=("$stage")
  if $owned; then cp -p -- "$file" "$stage/old"; fi
done
if [[ $mode == remove ]]; then
  for file in "${files[@]}"; do
    changed=$((changed+1))
    rm -- "$file"
  done
  # A cópia anterior é mantida para recuperação manual.
  changed=0
  printf 'InstallApps removido. Dados pessoais preservados.\n'
  exit
fi
if [[ $mode == rollback ]]; then
  for i in "${!files[@]}"; do cp -p -- "$restore/$i" "${stages[i]}/new"; done
else
  install -m755 "$source_bin" "${stages[0]}/new"
  install -m644 "$payload/data/$id.svg" "${stages[1]}/new"
  while IFS= read -r line; do
    if [[ $line == Exec=* ]]; then
      desktop_exec "$source_bin"
    else
      printf '%s\n' "$line"
    fi
  done < "$payload/data/$id.desktop" > "${stages[2]}/new"
  chmod 644 "${stages[2]}/new"
fi

save_previous=false
if $owned && ! cmp -s -- "$bin" "${stages[0]}/new"; then
  save_previous=true
  mkdir "$scratch/old"
  for i in "${!files[@]}"; do cp -p -- "${stages[i]}/old" "$scratch/old/$i"; done
  umask 077
  tar -czf "${stages[0]}/previous" -C "$scratch/old" -- 0 1 2 3
fi
running
for i in "${!files[@]}"; do
  if (( i == 3 )) && [[ $mode != rollback ]]; then digest > "${stages[i]}/new"; fi
  changed=$((i+1))
  mv -fT -- "${stages[i]}/new" "${files[i]}"
done
verify
if $save_previous; then
  # Never replace a backup we cannot establish as ours.
  if [[ -e $previous ]]; then
    [[ $(stat -c '%a' -- "$previous") == 600 ]] || die 'Arquivo de recuperação externo.'
    read_backup "$previous" "$scratch/verified-backup"
  fi
  mv -fT -- "${stages[0]}/previous" "$previous"
fi
changed=0
