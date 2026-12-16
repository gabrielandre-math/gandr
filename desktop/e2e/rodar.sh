#!/bin/sh
# Teste de ponta a ponta do app de computador: abre o app de verdade com um
# .alg do VisuAlg na linha de comando e roda desktop/e2e/roteiro.js na janela.
#
#   sh web/montar.sh
#   (cd desktop/src-tauri && cargo build --features e2e)
#   sh desktop/e2e/rodar.sh [caminho/do/gandr-ide] [pasta-das-capturas]
#
# Sem tela (CI, servidor), roda de novo dentro do xvfb-run.
set -eu
if [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
  exec xvfb-run -a -s "-screen 0 1440x900x24" sh "$0" "$@"
fi
aqui=$(cd "$(dirname "$0")" && pwd)
app=${1:-"$aqui/../src-tauri/target/debug/gandr-ide"}
captura=${2:-}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# O arquivo vem em Windows-1252, como o VisuAlg grava ("divisão" com ã = 0xE3).
printf 'algoritmo "divis\343o"\r\nvar\r\n   a, b, c: inteiro\r\ninicio\r\n   a <- 10\r\n   b <- 0\r\n   escreval("antes")\r\n   c <- a div b\r\n   escreval(c)\r\nfimalgoritmo\r\n' > "$tmp/divisao.alg"

# Dados do app (projetos, pastas permitidas) longe dos do usuário.
export HOME="$tmp/casa" XDG_DATA_HOME="$tmp/casa/dados" XDG_CONFIG_HOME="$tmp/casa/config" XDG_CACHE_HOME="$tmp/casa/cache"
mkdir -p "$HOME"
export GANDR_E2E_ROTEIRO="$aqui/roteiro.js"
# A WebKitGTK sem placa de vídeo desenha sem composição.
export WEBKIT_DISABLE_COMPOSITING_MODE=1

# Com uma pasta, o roteiro grava a tela em cada passo (ver e2e_capturar).
if [ -n "$captura" ]; then
  mkdir -p "$captura"
  export GANDR_E2E_CAPTURA=$(cd "$captura" && pwd)
fi
"$app" "$tmp/divisao.alg"
