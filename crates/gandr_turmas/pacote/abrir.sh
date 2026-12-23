#!/bin/sh
cd "$(dirname "$0")" || exit 1
./gandr turmas iniciar
printf '\nAperte Enter para fechar. '
read -r _
