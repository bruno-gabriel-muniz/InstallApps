#!/bin/bash
set -eu
cd "$(dirname "$0")"
printf '%s\n' "$*" >> calls
id=$(printf %064d 3)
image=quay.io/example/base@sha256:$(printf %064d 4)
if [[ $1 == --version ]]; then echo 'distrobox: 1.8.1.2'; exit; fi
if [[ $1 == --name ]]; then
    [[ $DBX_CONTAINER_MANAGER == podman && $DBX_CONTAINER_GENERATE_ENTRY == 0 ]]
    [[ $* == "--name nova --image $image --additional-flags --pull=never" && $# == 6 ]]
    [[ -f local ]]
    touch created
    if [[ -f hang ]]; then sleep 30; fi
    if [[ -f fail ]]; then echo 'segredo'; exit 1; fi
    exit 0
fi
[[ $1 == --remote=false ]]
shift
case $1 in
 info) if [[ -f rootful ]]; then echo false; else echo true; fi ;;
 version) if [[ -f legacy ]]; then echo 4.0; else echo 5.4.2; fi ;;
 ps) if [[ -f created ]]; then echo "$id nova created"; fi ;;
 container)
   if [[ $2 == exists ]]; then [[ -f conflict || -f created ]]; exit; fi
   [[ $3 == --format && $4 == '{{.ID}} '* ]]
   [[ $2 == inspect && ${!#} == "$id" ]]
   if [[ -f wrong ]]; then echo wrong; else echo "$id nova created distrobox $id"; fi ;;
 image)
   if [[ $2 == exists ]]; then [[ -f local ]]; exit; fi
   [[ $3 == --format && $4 == '{{.ID}} '* ]]
   [[ $2 == inspect && ${!#} == "$image" && -f local ]]
   echo "$id $image" ;;
 pull) [[ $2 == "$image" && $# == 2 ]]; touch local ;;
 *) exit 2 ;;
esac
