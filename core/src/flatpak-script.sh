set -euo pipefail
export LC_ALL=C

usage() {
    printf 'Uso: %s [--install | --check | --uninstall | --help]\n' "${0##*/}"
    printf '%s\n' '--install     Instala o Flatpak de usuário (padrão).' \
        '--check       Confere ambiente e instalação sem alterar o estado.' \
        '--uninstall   Remove a instalação registrada por este script.' \
        '--help        Mostra esta ajuda.'
}

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

if (( $# > 1 )); then
    usage >&2
    exit 2
fi
mode=${1---install}
case "$mode" in
    --help) usage; exit 0 ;;
    --install|--check|--uninstall) ;;
    *) usage >&2; exit 2 ;;
esac

tools=(flatpak uname grep)
case "$mode" in
    --install) tools+=(flock stat mkdir mktemp mv rm cat) ;;
    --uninstall) tools+=(flock stat cmp rm) ;;
esac
for tool in "${tools[@]}"; do
    command -v "$tool" >/dev/null || fail "Comando obrigatório ausente: $tool"
done
[[ $(uname -s) == Linux ]] || fail 'O Flatpak de usuário requer Linux.'
host_arch=$(flatpak --default-arch) || fail 'Não foi possível consultar a arquitetura do Flatpak.'
[[ $host_arch == "$arch" ]] || fail "Arquitetura incompatível: esperado $arch, encontrado $host_arch."

[[ -z ${FLATPAK_USER_DIR:-} ]] || fail 'Use a instalação de usuário padrão do Flatpak.'
user_dir=${XDG_DATA_HOME:-${HOME:?HOME ausente}/.local/share}/flatpak
[[ $user_dir == /* ]] || fail 'O diretório do Flatpak de usuário deve ser absoluto.'

list_apps() {
    flatpak list "$1" --app --columns=ref
}

# Flatpak can create an empty repository while reading the user installation.
# Skip these queries when there is no existing user repository.
user_apps() {
    if [[ -f $user_dir/repo/config ]]; then
        list_apps --user
    else
        return 0
    fi
}

has_ref() {
    # Flatpak list shows the ref without its kind. --app selects the kind.
    grep -Fx -- "${ref#app/}" <<< "$1" >/dev/null
}

remote_ready() {
    local remotes
    if [[ ! -f $user_dir/repo/config ]]; then
        printf 'Não há repositório Flatpak de usuário configurado para o remoto %s.\n' "$remote" >&2
        return 1
    fi
    if ! remotes=$(flatpak remotes --user --columns=name); then
        printf 'Não foi possível consultar os remotos de usuário.\n' >&2
        return 1
    fi
    if ! grep -Fx -- "$remote" <<< "$remotes" >/dev/null; then
        printf 'Remoto Flatpak de usuário indisponível: %s\n' "$remote" >&2
        return 1
    fi
}

user_origin() {
    flatpak info --user --show-origin "$ref"
}

apps=$(user_apps) || fail 'Não foi possível consultar os Flatpaks de usuário.'
if [[ $mode == --check ]]; then
    remote_status=0
    remote_ready || remote_status=1
    if has_ref "$apps"; then
        origin=$(user_origin) || fail 'Não foi possível consultar a origem da instalação.'
        [[ $origin == "$remote" ]] || fail "Instalado no escopo de usuário com outra origem: $origin"
        printf 'Instalado no escopo de usuário: %s (%s)\n' "$ref" "$remote"
        exit "$remote_status"
    fi
    system_apps=$(list_apps --system) ||
        fail "Ausente no escopo de usuário: $ref. Não foi possível consultar os Flatpaks do sistema."
    if has_ref "$system_apps"; then
        fail "Instalado somente no escopo do sistema: $ref"
    fi
    fail "Ausente no escopo de usuário: $ref"
fi

if [[ $mode == --install ]]; then
    remote_ready || exit 1
elif ! has_ref "$apps"; then
    printf 'Já ausente no escopo de usuário: %s\n' "$ref"
    exit 0
fi

state_base=${XDG_STATE_HOME:-${HOME:?HOME ausente}/.local/state}
if [[ $state_base != /* ]]; then
    state_base=${HOME:?HOME ausente}/.local/state
fi
state_dir=$state_base/installapps-flatpak-v1
record=$state_dir/$record_key
umask 077
if [[ $mode == --install ]]; then
    mkdir -p -- "$state_dir" || fail 'Não foi possível criar o diretório de registros.'
fi
[[ -d $state_dir && ! -L $state_dir && -O $state_dir ]] &&
    [[ $(stat -c '%a' -- "$state_dir") == 700 ]] ||
    fail 'O diretório privado de registros está ausente ou é inválido.'

# Serialize generated scripts sharing this state directory, including copies
# generated with different remote names for the same ref.
exec {lock_fd}<"$state_dir"
flock -x "$lock_fd" || fail 'Não foi possível bloquear o diretório de registros.'
apps=$(user_apps) || fail 'Não foi possível consultar os Flatpaks de usuário.'

deployment_record() {
    local info observed_ref origin commit location identity
    info=$(flatpak info --user --show-ref --show-origin --show-commit --show-location "$ref") || return 1
    IFS=' ' read -r observed_ref origin commit location <<< "$info"
    [[ $observed_ref == "$ref" && $origin == "$remote" && $commit =~ ^[0-9a-f]{64}$ &&
       $location == /* && $info != *$'\n'* && -d $location && ! -L $location ]] || return 1
    # Bind the record to the local deployment, including same-commit reinstalls.
    identity=$(stat -c '%d:%i:%z' -- "$location") || return 1
    printf 'v1\n%s\n%s\n%s\n%s\n%s\n%s\n' "$ref" "$remote" "$fingerprint" "$commit" "$location" "$identity"
}

if [[ $mode == --install ]]; then
    if has_ref "$apps"; then
        origin=$(user_origin) || fail 'Não foi possível consultar a origem da instalação.'
        [[ $origin == "$remote" ]] || fail "Instalado no escopo de usuário com outra origem: $origin"
        printf 'Já instalado no escopo de usuário: %s\n' "$ref"
        exit 0
    fi
    # Discard stale ownership before an installation can start. If an
    # installation is interrupted, it must never inherit a previous record.
    remote_ready || exit 1
    rm -f -- "$record" || fail 'Não foi possível descartar o registro anterior.'
    pending=$(mktemp -- "$state_dir/.pending.XXXXXXXX")
    trap 'rm -f -- "$pending"' EXIT
    flatpak install --user --noninteractive "$remote" "$ref" 2>"$pending" ||
        { cat -- "$pending" >&2; fail 'A instalação falhou. Nenhum registro de instalação foi criado.'; }
    if [[ -s $pending ]]; then
        cat -- "$pending" >&2
    fi
    # The CLI can exit successfully after skipping an install that raced
    # with another process. Do not claim that deployment.
    if grep -q '^Skipping:' "$pending"; then
        fail 'O Flatpak pulou a instalação. Nenhum registro foi criado.'
    fi
    expected=$(deployment_record) ||
        fail 'A instalação terminou sem uma implantação identificável. Nenhum registro foi criado.'
    printf '%s\n' "$expected" > "$pending"
    mv -T -- "$pending" "$record"
    trap - EXIT
    printf 'Instalado no escopo de usuário: %s\n' "$ref"
    exit 0
fi

if ! has_ref "$apps"; then
    printf 'Já ausente no escopo de usuário: %s\n' "$ref"
    exit 0
fi
[[ -f $record && ! -L $record && -O $record ]] &&
    [[ $(stat -c '%a:%h' -- "$record") == 600:1 ]] ||
    fail 'Registro de instalação ausente ou inválido. A instalação foi preservada.'
# Flatpak may automatically remove newly unused end-of-life runtimes even
# with --no-related. The CLI cannot disable that cleanup.
runtimes=$(flatpak list --user --all --runtime --columns=options) ||
    fail 'Não foi possível consultar os runtimes Flatpak de usuário.'
if grep -Eq '(^|, *)eol(-rebase)?=' <<< "$runtimes"; then
    fail 'Há runtimes Flatpak de usuário em fim de vida. A remoção foi bloqueada para preservá-los.'
fi
expected=$(deployment_record) ||
    fail 'Não foi possível confirmar a implantação registrada. A instalação foi preservada.'
cmp -s -- "$record" <(printf '%s\n' "$expected") ||
    fail 'O registro diverge da implantação atual. A instalação foi preservada.'
flatpak uninstall --user --noninteractive --no-related "$ref" ||
    fail 'Não foi possível concluir a remoção do Flatpak.'
rm -f -- "$record" || fail 'O aplicativo foi removido, mas o registro não pôde ser apagado.'
printf 'Removido do escopo de usuário: %s\n' "$ref"
