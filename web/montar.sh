#!/usr/bin/env sh
# Monta o editor web do Gandr em web/dist/ (site estático, sem servidor).
#
#   web/montar.sh            compila o gandr.wasm (perfil "web") e copia o site
#   web/montar.sh --rapido   usa o perfil release (compila mais rápido, .wasm maior)
#
# Precisa do alvo wasm32-unknown-unknown:  rustup target add wasm32-unknown-unknown
set -eu

aqui="$(cd "$(dirname "$0")" && pwd)"
raiz="$(cd "$aqui/.." && pwd)"
perfil="web"
if [ "${1:-}" = "--rapido" ]; then
    perfil="release"
fi

echo "compilando gandr_web para wasm32-unknown-unknown (perfil $perfil)..."
cargo build --manifest-path "$raiz/Cargo.toml" -p gandr_web \
    --target wasm32-unknown-unknown --profile "$perfil"

alvo="${CARGO_TARGET_DIR:-$raiz/target}"
wasm="$alvo/wasm32-unknown-unknown/$perfil/gandr_web.wasm"
dist="$aqui/dist"

rm -rf "$dist"
mkdir -p "$dist/fontes" "$dist/exemplos" "$dist/imagens"
cp "$wasm" "$dist/gandr.wasm"
cp "$aqui/index.html" "$aqui/estilo.css" "$aqui/app.js" "$aqui/memoria.js" \
   "$aqui/markdown.js" "$aqui/realce.js" "$aqui/nucleo.js" "$aqui/trabalhador.js" \
   "$aqui/projeto.js" "$aqui/compartilhar.js" "$dist/"
cp "$aqui/exemplos/"*.json "$dist/exemplos/"
# programas de exemplos/ que aparecem no menu Exemplos do editor
for ex in ola media tabuada notas frequencia algoritmos erro_didatico poo/banco poo/zoologico; do
    cp "$raiz/exemplos/$ex.gandr" "$dist/exemplos/"
done
cp "$aqui/fontes/"* "$dist/fontes/"
cp "$raiz/assets/marca.png" "$dist/imagens/marca.png"

tamanho=$(wc -c < "$dist/gandr.wasm" | tr -d ' ')
echo "pronto: $dist (gandr.wasm com $tamanho bytes)"
echo "para abrir: python3 -m http.server -d \"$dist\" 8000  e visite http://localhost:8000/"
