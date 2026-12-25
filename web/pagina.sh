#!/usr/bin/env sh
# Prepara a pasta que vai para a hospedagem: a landing (site/proposta) na raiz e
# o editor (web/dist) em editor/. Não publica nada.
#
#   sh web/montar.sh && sh web/pagina.sh [destino]     (padrão: web/pagina)
#   python3 web/servir.py 8000 web/pagina              para ver antes
set -eu

aqui="$(cd "$(dirname "$0")" && pwd)"
destino="${1:-$aqui/pagina}"
if [ ! -f "$aqui/dist/gandr.wasm" ]; then
    echo "falta montar o editor: rode sh web/montar.sh" >&2
    exit 1
fi
if [ -e "$destino" ]; then
    echo "a pasta $destino já existe; apague ou escolha outra" >&2
    exit 1
fi
mkdir -p "$destino/editor"
cp -R "$aqui/dist/." "$destino/editor/"
# as páginas da plataforma de turmas só funcionam com o servidor dela, e a
# vitrine das peças é só para quem mexe na interface
rm -f "$destino/editor/painel.html" "$destino/editor/turmas.html" "$destino/editor/pecas.html" "$destino/editor/pecas.js"
# o GitHub Pages não deve tratar os arquivos com o Jekyll
: > "$destino/.nojekyll"
# a landing usa o motor do Assistir e o .wasm de editor/; os arquivos que só
# servem para gerar a página ficam de fora
for arquivo in "$aqui/../site/proposta/"*; do
    case "${arquivo##*/}" in
        editor | trechos | LEIA-ME.md | gerar-*) ;;
        *) cp -R "$arquivo" "$destino/" ;;
    esac
done
echo "pronto: $destino"
