#!/usr/bin/env bash
set -Eeu -o pipefail
trap 'printf "Falha interna no diagnóstico. Confira o ambiente de execução do Bash.\n" >&2; exit 2' ERR
user_ctype=${LC_ALL:-${LC_CTYPE:-${LANG:-C}}}
export LC_ALL=C RUSTUP_AUTO_INSTALL=0 CARGO_NET_OFFLINE=true

usage() {
  printf '%s\n' 'Uso: ./scripts/doctor.sh [--build|--gui|--coverage|--package|--storage] [--json]' \
    'Sem modo, verifica o ambiente e as integrações. --help exibe esta ajuda.' \
    'Saída: 0 pronto, 1 impedimento no modo, 2 argumentos inválidos ou falha interna.'
}

mode=environment
json=false
while (($#)); do
  case $1 in
    --json) if $json; then usage >&2; exit 2; fi; json=true ;;
    --help) if [[ $mode == environment && $# == 1 ]] && ! $json; then usage; exit 0; fi; usage >&2; exit 2 ;;
    --build|--gui|--coverage|--package|--storage)
      if [[ $mode != environment ]]; then usage >&2; exit 2; fi
      mode=${1#--} ;;
    *) usage >&2; exit 2 ;;
  esac
  shift
done
cd -- "${BASH_SOURCE[0]%/*}/.."
if [[ $mode == storage ]]; then
  args=(--status)
  if $json; then args+=(--json); fi
  exec ./scripts/clean.sh "${args[@]}"
fi

status=0
rows=()
quote() {
  local value=$1
  value=${value//\\/\\\\}
  value=${value//\"/\\\"}
  printf '"%s"' "$value"
}

record() {
  local id=$1 state=$2 reason=$3 requirement=$4 scope=$5 activity=$6 detail=$7 action=${8:-}
  if [[ $state == ERROR ]]; then status=1; fi
  if $json; then
    rows+=("$(printf '{"id":%s,"status":%s,"reason":%s,"requirement":%s,"scope":%s,"activity":%s,"detail":%s,"action":%s}' \
      "$(quote "$id")" "$(quote "$state")" "$(quote "$reason")" "$(quote "$requirement")" \
      "$(quote "$scope")" "$(quote "$activity")" "$(quote "$detail")" "$(quote "$action")")")
  else
    printf '%-5s %s [%s; %s] %s\n' "$state" "$id" "$scope" "$activity" "$detail"
    if [[ -n $action ]]; then printf '      %s\n' "$action"; fi
  fi
}

has() { command -v -- "$1" >/dev/null 2>&1; }

tool() {
  local id=$1 command=$2 severity=$3 scope=$4 activity=$5 requirement=required
  if [[ $severity == WARN ]]; then requirement=optional; fi
  if has "$command"; then
    record "$id" OK available "$requirement" "$scope" "$activity" 'Executável disponível.'
  else
    record "$id" "$severity" missing "$requirement" "$scope" "$activity" 'Executável ausente.' \
      "Confira $id no PATH do ambiente indicado."
  fi
}

version() {
  local id=$1 severity=$2 minimum=$3 activity=$4 scope=$5
  shift 5
  local output found requirement=required
  if [[ $severity == WARN ]]; then requirement=optional; fi
  if ! has "$1"; then
    record "$id" "$severity" missing "$requirement" "$scope" "$activity" 'Executável ausente.' \
      "Confira $id no PATH e a instalação da ferramenta."
  elif ! output=$("$@" 2>/dev/null) ||
       ! [[ $output =~ (^|[[:space:]])([0-9]{1,5}\.[0-9]{1,5}(\.[0-9]{1,5})?)(-[A-Za-z0-9.-]+)?([[:space:]]|$) ]]; then
    record "$id" "$severity" unavailable "$requirement" "$scope" "$activity" 'A consulta de versão falhou ou retornou formato inesperado.' \
      "Execute a consulta de versão de $id nesse ambiente."
  else
    found=${BASH_REMATCH[2]}
    local major minor min_major min_minor
    IFS=. read -r major minor _ <<< "$found"
    IFS=. read -r min_major min_minor <<< "$minimum"
    if [[ $id == rustc && ${BASH_REMATCH[4]} =~ ^-(nightly|beta|dev) ]]; then
      record "$id" "$severity" incompatible "$requirement" "$scope" "$activity" 'Toolchain Rust fora do canal estável.'         'Selecione Rust estável nesse ambiente.'
    elif (( 10#$major < min_major || (10#$major == min_major && 10#$minor < min_minor) )); then
      record "$id" "$severity" incompatible "$requirement" "$scope" "$activity" "Versão $found inferior a $minimum." \
        "Selecione $id $minimum ou superior nesse ambiente."
    else
      record "$id" OK available "$requirement" "$scope" "$activity" "Versão $found."
    fi
  fi
}

directory() {
  local id=$1 path=$2 activity=$3 create=$4 blocks mount
  if [[ $create == yes ]]; then
    while [[ ! -e $path && ! -L $path ]]; do path=${path%/*}; path=${path:-/}; done
  fi
  if [[ ! -d $path || ! -w $path || ! -x $path ]]; then
    record "$id" ERROR unavailable required current "$activity" 'Diretório ausente ou sem escrita/acesso.' \
      'Confira o caminho configurado e as permissões do diretório ou de seu ancestral.'
  elif ! blocks=$(df -Pk -- "$path" 2>/dev/null) ||
       ! read -r _ _ _ mount _ <<< "${blocks##*$'\n'}" || ! [[ $mount =~ ^[0-9]+$ ]]; then
    record "$id" WARN unavailable optional current "$activity" 'Espaço livre indeterminado.' 'Confira o volume com df -h.'
  elif (( mount == 0 )); then
    record "$id" ERROR unavailable required current "$activity" 'Volume sem espaço livre.' 'Escolha um volume com espaço.'
  elif (( mount < 1048576 )); then
    record "$id" WARN limited required current "$activity" "$mount KiB livres, menos de 1 GiB." 'Confira o espaço necessário para a operação.'
  else
    record "$id" OK available required current "$activity" "$mount KiB livres."
  fi
}

environment() {
  local distro=desconhecida release=desconhecida key value system
  if [[ -r /etc/os-release ]]; then
    while IFS='=' read -r key value; do
      value=${value#\"}; value=${value%\"}
      if [[ $value =~ ^[A-Za-z0-9._-]+$ ]]; then
        case $key in ID) distro=$value ;; VERSION_ID) release=$value ;; esac
      fi
    done < /etc/os-release
  fi
  system=$(uname -s 2>/dev/null)
  arch=$(uname -m 2>/dev/null)
  if [[ $system == Linux && $arch =~ ^[A-Za-z0-9_-]+$ ]]; then
    record system OK available required current ambiente "$system $arch, $distro $release."
  else
    record system ERROR incompatible required current ambiente 'Sistema ou arquitetura incompatível.' 'Use um ambiente Linux.'
  fi
  if [[ -n ${DISTROBOX_ENTER_PATH:-} || -n ${CONTAINER_ID:-} && ${container:-} == distrobox ]]; then
    record isolation OK available informational current ambiente 'Distrobox detectada. O host deve ser verificado separadamente.'
  elif [[ -n ${container:-} || -f /.dockerenv || -f /run/.containerenv ]]; then
    record isolation OK available informational current ambiente 'Contêiner detectado. O host deve ser verificado separadamente.'
  else
    record isolation OK available informational current ambiente 'Sem indicadores de contêiner.'
  fi
  if [[ -z ${HOME:-} || ! -d $HOME || ! -x $HOME ]]; then
    record home ERROR unavailable required current ambiente 'HOME ausente ou inacessível.' 'Configure um HOME acessível para o usuário.'
  else
    record home OK available required current ambiente 'HOME acessível.'
  fi
  directory temp "${TMPDIR:-/tmp}" 'arquivos temporários' no
}

flatpak_library() {
  local severity=WARN requirement=optional scope=host
  if [[ $mode != environment && -v INSTALLAPPS_TEST_LIBFLATPAK ]]; then
    severity=ERROR requirement=required scope=development
  fi
  if ! has python3; then
    record libflatpak "$severity" unavailable "$requirement" "$scope" 'catálogo/teste AppStream' \
      'Sondagem de carregamento indisponível sem Python.' 'Use Python 3 no ambiente a verificar.'
  elif python3 -IB -c 'import ctypes; ctypes.CDLL("libflatpak.so.0")' >/dev/null 2>&1; then
    record libflatpak OK available "$requirement" "$scope" 'catálogo/teste AppStream' 'libflatpak.so.0 carregável no ambiente atual.'
  else
    record libflatpak "$severity" unavailable "$requirement" "$scope" 'catálogo/teste AppStream' \
      'libflatpak.so.0 ausente ou não carregável.' 'Confira a biblioteca, suas dependências e a arquitetura no ambiente indicado.'
  fi
}

build() {
  local compiler=( "${CC:-cc}" )
  # CC may be an executable path, a wrapper, or a compiler with arguments.
  if ! has "${compiler[0]}"; then read -ra compiler <<< "${CC:-cc}"; fi
  local cc=${compiler[0]:-cc}
  # The locked uuid version requires Rust 1.89, above the edition 2024 floor.
  version rustc ERROR 1.89 compilação development rustc --version
  version cargo ERROR 1.89 compilação development cargo --version
  version clippy WARN 0.1 lint development cargo-clippy --version
  version rustfmt WARN 1.0 formatação development cargo-fmt --version
  if has "$cc" &&
     printf '#include <stdlib.h>\n' | "$cc" "${compiler[@]:1}" -x c -fsyntax-only - >/dev/null 2>&1; then
    record cc OK available required development compilação 'Compilador C e cabeçalhos da libc disponíveis.'
  elif has "$cc"; then
    record cc ERROR unavailable required development compilação 'Compilador C ou cabeçalhos da libc indisponíveis.' 'Confira CC e a toolchain C.'
  else
    record cc ERROR missing required development compilação 'Compilador C ausente.' 'Confira CC e o compilador no PATH.'
  fi
  tool pkg-config pkg-config ERROR development compilação
  if ! has pkg-config; then
    record gtk4 SKIP unavailable required development compilação 'Sondagem do GTK 4.8+ depende de pkg-config.'
  else
    version gtk4 ERROR 4.8 compilação development pkg-config --modversion gtk4
    local lib missing=false
    for lib in gtk4 glib-2.0 gobject-2.0 gio-2.0 pango cairo gdk-pixbuf-2.0 graphene-gobject-1.0; do
      if ! pkg-config --exists "$lib" >/dev/null 2>&1; then
        missing=true
        record "native-$lib" ERROR unavailable required development compilação 'Módulo nativo ou dependência indisponível.' \
          "Confira os pacotes de desenvolvimento e pkg-config --print-errors --exists $lib."
      fi
    done
    if ! $missing; then
      record native-libraries OK available required development compilação 'Módulos de desenvolvimento do GTK e dependências transitivas disponíveis.'
    fi
  fi
  record sqlite-build OK bundled required development compilação 'SQLite é compilado pelo rusqlite com bundled.'
  if [[ $mode != coverage ]]; then
    local target_dir=${CARGO_TARGET_DIR:-target}
    if [[ $target_dir != /* ]]; then target_dir=$PWD/$target_dir; fi
    directory cargo-target "$target_dir" compilação yes
  fi
}

local_runtime() {
  if (( EUID == 0 )); then
    record non-root ERROR incompatible required current "$1" 'Execução como root.' 'Use um usuário comum.'
  else
    record non-root OK available required current "$1" 'Usuário comum.'
  fi
}

gui() {
  local command charmap
  local_runtime 'jornadas GTK'
  if charmap=$(LC_ALL="$user_ctype" locale charmap 2>/dev/null) && [[ $charmap == UTF-8 ]]; then
    record gui-locale OK available required development 'entrada de texto GTK' 'Locale UTF-8 disponível.'
  else
    record gui-locale ERROR incompatible required development 'entrada de texto GTK'       'Locale UTF-8 indisponível na sessão.' 'Configure um locale UTF-8 existente e confira locale charmap.'
  fi
  version gui-python ERROR 3.0 'jornadas GTK' development /usr/bin/python3 --version
  for command in dbus-run-session Xvfb xvfb-run xauth xdotool setxkbmap timeout; do
    tool "$command" "$command" ERROR development 'jornadas GTK'
  done
  if [[ -r /usr/share/dbus-1/services/org.a11y.Bus.service || -r /usr/local/share/dbus-1/services/org.a11y.Bus.service ]]; then
    record at-spi OK available required development 'jornadas GTK' 'Serviço AT-SPI encontrado.'
  else
    record at-spi ERROR missing required development 'jornadas GTK' 'Serviço AT-SPI não encontrado nos diretórios padrão.' \
      'Confira o pacote at-spi2-core e sua instalação para D-Bus.'
  fi
  if /usr/bin/python3 -IB -c 'import pyatspi, gi; gi.require_version("Gdk", "4.0"); from gi.repository import Gdk, GLib' >/dev/null 2>&1; then
    record gui-modules OK available required development 'jornadas GTK' 'pyatspi, PyGObject e introspecção GDK 4 carregáveis.'
  else
    record gui-modules ERROR unavailable required development 'jornadas GTK' 'Falha ao importar os módulos ou a introspecção GDK 4.' \
      'Confira pyatspi, python3-gi e gir1.2-gtk-4.0 para /usr/bin/python3.'
  fi
}

coverage() {
  local command llvm_dir='' binary
  version python3 ERROR 3.0 'relatório LCOV' development python3 --version
  for command in git flock sha256sum cmp mktemp readlink; do
    tool "$command" "$command" ERROR development 'identificação e retomada LLVM'
  done
  version cargo-llvm-cov ERROR 0.0 'instrumentação LLVM' development cargo-llvm-cov llvm-cov --version
  if llvm_dir=$(rustc --print target-libdir 2>/dev/null) && [[ -n $llvm_dir ]]; then llvm_dir+=/../bin; fi
  for command in llvm-cov llvm-profdata; do
    case $command in llvm-cov) binary=${LLVM_COV:-$llvm_dir/$command} ;; *) binary=${LLVM_PROFDATA:-$llvm_dir/$command} ;; esac
    version "$command" ERROR 0.0 'instrumentação LLVM' development "$binary" --version
  done
  directory coverage-target "$PWD/target/coverage-runs" 'objetos e perfis LLVM' yes
  directory coverage-reports "$PWD/coverage" 'relatórios LLVM' yes
  if [[ -v LLVM_PROFILE_FILE || -v CARGO_LLVM_COV || -v CARGO_LLVM_COV_TARGET_DIR || -v RUSTFLAGS || -v CARGO_ENCODED_RUSTFLAGS ]]; then
    record instrumentation WARN conflict optional development 'instrumentação LLVM' \
      'Ambiente contém variáveis de instrumentação ou flags Rust.' 'Gere cobertura em uma sessão sem instrumentação herdada; preserve os diretórios de cada execução.'
  else
    record instrumentation OK isolated required development 'instrumentação LLVM' 'O script usa alvos e perfis separados por execução.'
  fi
}

package() {
  local command path target_dir=${CARGO_TARGET_DIR:-target}
  local_runtime 'instalação temporária'
  version python3 ERROR 3.11 'instalação temporária' development python3 --version
  for command in git realpath mktemp sha256sum cmp flock od tr install tar gzip ldd truncate; do
    tool "$command" "$command" ERROR development 'empacotamento e instalação temporária'
  done
  tool desktop-file-validate desktop-file-validate WARN development 'validação extra do lançador'
  if [[ $arch == x86_64 ]]; then
    tool file file ERROR development AppImage
    path=$target_dir/appimage-tools
    if [[ -s $path/appimagetool-1.9.1 && -s $path/runtime-x86_64-20251108 ]]; then
      record appimage-tools OK available required development AppImage 'Cache presente. O build confere as somas antes de usar.'
    else
      tool curl curl ERROR development 'primeira obtenção das ferramentas AppImage'
    fi
  else
    record appimage SKIP incompatible optional development AppImage 'AppImage disponível apenas para Linux x86_64.'
  fi
}

arch=
environment
case $mode in
  environment)
    tool git git WARN host 'persistência e histórico'
    tool flatpak flatpak WARN host 'catálogo e execução Flatpak'
    flatpak_library
    tool podman podman WARN host 'caixas de destino'
    tool distrobox distrobox WARN host 'caixas de destino'
    tool ollama ollama WARN host 'integração local com IA'
    record ollama-service SKIP not_probed optional host 'integração local com IA' 'Serviço e modelos Ollama não são consultados.'
    record sqlite-cli SKIP bundled optional current ambiente 'O projeto não exige o executável sqlite3.' ;;
  build) build ;;
  gui)
    if [[ -z ${INSTALLAPPS_BIN:-} && -z ${INSTALLAPPS_PACKAGE:-} ]]; then
      build
      if [[ -n ${CARGO_TARGET_DIR:-} && $CARGO_TARGET_DIR != target && $CARGO_TARGET_DIR != "$PWD/target" ]]; then
        record gui-target WARN conflict required development 'seleção do binário GTK'           'A jornada procura o binário padrão em target/debug.' 'Indique o executável com INSTALLAPPS_BIN.'
      fi
    elif [[ -n ${INSTALLAPPS_PACKAGE:-} && ! -r $INSTALLAPPS_PACKAGE || -z ${INSTALLAPPS_PACKAGE:-} && ! -x $INSTALLAPPS_BIN ]]; then
      record gui-input ERROR unavailable required development 'jornadas GTK' 'Artefato informado inacessível.' \
        'Confira INSTALLAPPS_PACKAGE ou INSTALLAPPS_BIN.'
    fi
    gui ;;
  coverage) build; gui; coverage; flatpak_library ;;
  package) build; package ;;
esac
if $json; then
  (
    IFS=,
    printf '{"schema_version":1,"mode":"%s","checks":[%s]}\n' "$mode" "${rows[*]}"
  )
fi
exit "$status"
