#!/usr/bin/env sh
# Monta o editor web do Gandr em web/dist/ (site estático, sem servidor).
#
#   web/montar.sh            compila o gandr.wasm (perfil "web") e copia o site
#   web/montar.sh --rapido   usa o perfil release (compila mais rápido, .wasm maior)
#
# Precisa do alvo wasm32-unknown-unknown:  rustup target add wasm32-unknown-unknown
# e do Node 20 ou mais novo (a interface fica em web/ui: TypeScript, React e Vite).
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

# interface (index.html, app.js, estilo.css e assets/)
echo "montando a interface (web/ui)..."
# Reinstala as dependências quando faltam ou quando o package-lock.json mudou
# desde a última instalação (por exemplo, depois de trocar de branch).
marca="$aqui/ui/node_modules/.gandr-lock"
trava=$(cksum < "$aqui/ui/package-lock.json")
if [ ! -d "$aqui/ui/node_modules" ] || [ "$(cat "$marca" 2>/dev/null || true)" != "$trava" ]; then
    npm --prefix "$aqui/ui" ci --no-audit --no-fund
    printf '%s\n' "$trava" > "$marca"
fi
npm --prefix "$aqui/ui" run build

cp "$wasm" "$dist/gandr.wasm"
# o tamanho, para o editor mostrar quanto já baixou
tamanho=$(wc -c < "$dist/gandr.wasm" | tr -d ' ')
sed "s/<meta name=\"gandr-tamanho\" content=\"[0-9]*\"/<meta name=\"gandr-tamanho\" content=\"$tamanho\"/" "$dist/index.html" > "$dist/index.novo"
mv "$dist/index.novo" "$dist/index.html"
cp "$aqui/desenhos.js" \
   "$aqui/markdown.js" "$aqui/realce.js" "$aqui/chamadas.js" "$aqui/nucleo.js" "$aqui/trabalhador.js" \
   "$aqui/projeto.js" "$aqui/compartilhar.js" "$aqui/exemplos.js" "$dist/"
# o trabalhador inteiro num arquivo só (veja o importScripts dele)
cat "$aqui/chamadas.js" "$aqui/nucleo.js" "$aqui/trabalhador.js" > "$dist/trabalhador.js"
cp "$aqui/exercicios.json" "$dist/"
cp "$aqui/exemplos/"*.json "$dist/exemplos/"
# Gandr em <script type="text/gandr"> numa página qualquer, e a página de exemplo
cp "$aqui/gandr-script.js" "$dist/"
cp "$aqui/exemplos/script.html" "$dist/exemplos/"
# programas de exemplos/ (menos os exercícios e os que usam pacotes, em
# pacotes/ e web/, que o editor ainda não resolve) para o menu Exemplos, com
# as subpastas, e um índice
# "caminho<TAB>nível" que o editor usa para agrupar os que não estão no
# catálogo de exemplos.js
(cd "$raiz/exemplos" && find . -name '*.gandr' -not -path './exercicios/*' -not -path './pacotes/*' -not -path './web/*' | sed 's|^\./||' | LC_ALL=C sort) |
while IFS= read -r ex; do
    mkdir -p "$dist/exemplos/$(dirname "$ex")"
    cp "$raiz/exemplos/$ex" "$dist/exemplos/$ex"
    nivel=$(sed -n 's/^#n[^ ]*vel[[:space:]]*\([a-z0-9]*\).*/\1/p' "$raiz/exemplos/$ex" | head -n 1)
    printf '%s\t%s\n' "$ex" "$nivel" >> "$dist/exemplos/indice.txt"
done
cp "$aqui/fontes/"* "$dist/fontes/"
cp "$raiz/assets/icone.svg" "$raiz/assets/icone.png" "$dist/imagens/"

# os avisos das bibliotecas de outros autores que o editor leva
node "$raiz/licencas/gerar.mjs" web - "$dist/licencas.txt"

# o editor funciona sem internet depois da primeira visita
node "$aqui/offline.mjs" "$dist"

echo "pronto: $dist (gandr.wasm com $tamanho bytes)"
echo "para abrir: python3 \"$aqui/servir.py\"  e visite http://localhost:8000/"
