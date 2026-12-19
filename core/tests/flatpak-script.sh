set -euo pipefail

script=$1
export HOME="$PWD/home"
export XDG_DATA_HOME="$PWD/data"
export XDG_STATE_HOME="$PWD/state"
export PATH="$PWD/bin:/usr/bin:/bin"
export FIXTURE=$PWD
mkdir -p bin home
cat > bin/flatpak <<'FAKE'
#!/bin/bash
set -euo pipefail
cd "$FIXTURE"
ref=app/org.example.Editor/x86_64/stable
commit=$(printf 'a%.0s' {1..64})
case "$*" in
    '--default-arch') cat arch ;;
    'remotes --user --columns=name')
        [[ -f $XDG_DATA_HOME/flatpak/repo/config ]] || { touch read-created-repo; exit 99; }
        cat remotes
        ;;
    'list --user --app --columns=ref')
        [[ -f $XDG_DATA_HOME/flatpak/repo/config ]] || { touch read-created-repo; exit 99; }
        cat other-refs
        if [[ -f origin ]]; then printf '%s\n' "${ref#app/}"; fi
        ;;
    'list --system --app --columns=ref') cat system ;;
    "info --user --show-origin $ref") cat origin ;;
    "info --user --show-ref --show-origin --show-commit --show-location $ref")
        printf '%s %s %s %s\n' "$ref" "$(cat origin)" "$commit" "$PWD/deployment with spaces"
        ;;
    'list --user --all --runtime --columns=options') cat runtimes ;;
    "install --user --noninteractive flathub $ref")
        [[ ! -f origin ]]
        printf 'install\n' >> mutations
        sleep 0.15
        mkdir 'deployment with spaces'
        printf 'flathub\n' > origin
        if [[ -f install-fails ]]; then exit 1; fi
        if [[ -f install-skips ]]; then printf 'Skipping: already installed\n' >&2; fi
        ;;
    "uninstall --user --noninteractive --no-related $ref")
        printf 'uninstall\n' >> mutations
        [[ ! -f uninstall-fails ]] || exit 1
        rm -- origin
        rmdir 'deployment with spaces'
        ;;
    *) printf 'Unexpected Flatpak invocation: %s\n' "$*" >&2; exit 99 ;;
esac
FAKE
chmod +x bin/flatpak
printf 'x86_64\n' > arch
printf 'flathub\n' > remotes
printf 'org.example.Editor/x86_64/beta\norg.example.Editor/aarch64/stable\norg.example.Editors/x86_64/stable\n' > other-refs
touch system runtimes

expect() {
    local wanted=$1 message=$2 status=0 output
    shift 2
    output=$(/bin/bash "$script" "$@" 2>&1) || status=$?
    if [[ $status != "$wanted" || $output != *"$message"* ]]; then
        printf 'Expected status %s and %s for (%s), got %s and %s\n' "$wanted" "$message" "$*" "$status" "$output" >&2
        exit 1
    fi
}

for bad in --unknown ''; do expect 2 Uso "$bad"; done
expect 2 Uso --install --uninstall
expect 2 Uso --help --install
expect 2 Uso --check --check
mv bin/flatpak bin/flatpak-disabled
# The Rust test separately exercises PATH containing no utilities.
PATH="$PWD/bin" expect 1 'Comando obrigatório ausente: flatpak' --check
mv bin/flatpak-disabled bin/flatpak
expect 1 'repositório Flatpak de usuário' --check
printf 'org.example.Editor/x86_64/stable\n' > system
expect 1 'somente no escopo do sistema' --check
: > system
[[ ! -e read-created-repo && ! -e mutations && ! -e $XDG_STATE_HOME ]]
mkdir -p "$XDG_DATA_HOME/flatpak/repo"
touch "$XDG_DATA_HOME/flatpak/repo/config"
printf 'aarch64\n' > arch
expect 1 'Arquitetura incompatível' --check
printf 'x86_64\n' > arch
printf 'flathub-alt\n' > remotes
expect 1 'Remoto Flatpak de usuário indisponível' --install
expect 1 'Remoto Flatpak de usuário indisponível' --check
expect 1 'Ausente no escopo de usuário' --check
printf 'flathub\n' > remotes
expect 1 'Ausente no escopo de usuário' --check
printf 'org.example.Editor/x86_64/stable\n' > system
expect 1 'somente no escopo do sistema' --check
expect 0 'Já ausente no escopo de usuário' --uninstall
[[ ! -e mutations && ! -e $XDG_STATE_HOME ]]

mkdir 'deployment with spaces'
printf 'flathub\n' > origin
expect 0 'Instalado no escopo de usuário' --check
expect 0 'Já instalado' --install
expect 1 'Registro de instalação ausente ou inválido' --uninstall
printf 'private-origin\n' > origin
expect 1 'outra origem' --install
expect 1 'outra origem' --check
[[ ! -e mutations ]]
rm origin
rmdir 'deployment with spaces'

# An unsuccessful/ambiguous Flatpak operation may leave an app installed.
# Neither the retry nor a subsequent removal should claim it as owned.
for marker in install-fails install-skips; do
    touch "$marker"
    expect 1 'Nenhum registro' --install
    expect 0 'Já instalado' --install
    expect 1 'Registro de instalação ausente ou inválido' --uninstall
    rm "$marker" origin
    rmdir 'deployment with spaces'
done
: > mutations
printf 'personal data\n' > personal-data
printf 'shared runtime\n' > shared-runtime
expect 0 'no escopo de usuário' &
first=$!
expect 0 'no escopo de usuário' --install &
second=$!
# Either concurrent process may acquire the lock first.
wait "$first" || exit 1
wait "$second" || exit 1
[[ $(cat mutations) == install ]]
record=("$XDG_STATE_HOME"/installapps-flatpak-v1/*)
[[ ${#record[@]} == 1 && -f $record ]]
cp -- "$record" backup
expect 0 'Instalado no escopo de usuário' --check
cmp -- "$record" backup
printf '\0' >> "$record"
expect 1 'registro diverge' --uninstall
rm "$record"
ln -s "$PWD/backup" "$record"
expect 1 'Registro de instalação ausente ou inválido' --uninstall
rm "$record"
install -m 600 backup "$record"
printf 'pinned, eol=Obsolete\n' > runtimes
expect 1 'runtimes Flatpak de usuário em fim de vida' --uninstall
: > runtimes
touch uninstall-fails
expect 1 'Não foi possível concluir a remoção' --uninstall
cmp -- "$record" backup
rm uninstall-fails
expect 0 'Removido do escopo de usuário' --uninstall
expect 0 'Já ausente no escopo de usuário' --uninstall
[[ ! -e $record && ! -e origin ]]
[[ $(cat mutations) == $'install\nuninstall\nuninstall' ]]
[[ $(cat personal-data) == 'personal data' && $(cat shared-runtime) == 'shared runtime' ]]
expect 1 'somente no escopo do sistema' --check

expect 0 'Instalado no escopo de usuário' --install
mv 'deployment with spaces' original-deployment
mkdir 'deployment with spaces'
expect 1 'registro diverge' --uninstall
