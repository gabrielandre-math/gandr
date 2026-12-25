#!/usr/bin/env sh
# Quando a landing e o editor saem de commits diferentes, a landing usa o
# Assistir do commit dela, em motor/, e não o de editor/. Roda depois do
# web/pagina.sh, pelo fluxo "Site e editor na web".
#
#   sh web/motor.sh <dist montado no commit da landing> <pasta publicada>
set -eu

motor="$1"
pagina="$2"
mkdir "$pagina/motor"
for arquivo in imersivo.js imersivo.css trabalhador.js chamadas.js nucleo.js gandr.wasm; do
    cp "$motor/$arquivo" "$pagina/motor/"
done
# o compartilhar.js continua o do editor: é ele que abre o link
sed -i \
    -e "s#'./editor/imersivo.js'#'./motor/imersivo.js'#" \
    -e "s#'editor/imersivo.css'#'motor/imersivo.css'#" \
    -e "s#'editor/gandr.wasm'#'motor/gandr.wasm'#" \
    -e "s#base: 'editor/'#base: 'motor/'#" \
    "$pagina/cenas.js"
if [ "$(grep -o "'\(\./\)\{0,1\}motor/[a-z.]*'" "$pagina/cenas.js" | wc -l)" -ne 4 ]; then
    echo "a landing não aponta para motor/ nos quatro lugares; confira o cenas.js" >&2
    exit 1
fi
# os mascotes da landing também são os do commit dela
if [ -f "$pagina/companhia.js" ]; then
    cp "$motor/mascotes.js" "$pagina/motor/"
    sed -i "s#'./editor/mascotes.js'#'./motor/mascotes.js'#" "$pagina/companhia.js"
    if ! grep -q "'./motor/mascotes.js'" "$pagina/companhia.js"; then
        echo "a landing não aponta para motor/mascotes.js; confira o companhia.js" >&2
        exit 1
    fi
fi
echo "pronto: a landing usa $pagina/motor"
