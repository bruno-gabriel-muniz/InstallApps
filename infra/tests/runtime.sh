#!/bin/bash
set -eu
[[ $1 == --remote=false ]]
shift
case $1 in
  info) printf 'true\n' ;;
  ps)
    [[ $* == *'label=manager=distrobox'* ]]
    printf '%064d active running\n%064d stopped exited\n' 1 2 ;;
  exec)
    [[ $2 == -i && $3 == --user && $4 == "$(id -u)" && $5 == "$(printf %064d 1)" ]]
    shift 5
    [[ $1 == /usr/bin/env && $2 == -i ]]
    case "$*" in
      *' probe '*) printf 'x86_64\napt\nID=ubuntu\nVERSION_ID="24.04"\n' ;;
      *' check apt') printf '/usr/bin/apt\n' ;;
      *) exec "$@" ;;
    esac ;;
  *) exit 2 ;;
esac
