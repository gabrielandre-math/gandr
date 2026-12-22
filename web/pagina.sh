#!/usr/bin/env sh
# Prepara a pasta que vai para a hospedagem: o editor (web/dist) em editor/ e
# uma raiz que leva para ele. Não publica nada.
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
# as páginas da plataforma de turmas só funcionam com o servidor dela
rm -f "$destino/editor/painel.html" "$destino/editor/turmas.html"
# o GitHub Pages não deve tratar os arquivos com o Jekyll
: > "$destino/.nojekyll"
cat > "$destino/index.html" <<'FIM'
<!doctype html>
<html lang="pt-BR">
  <head>
    <meta charset="utf-8" />
    <title>Editor do Gandr</title>
    <meta http-equiv="refresh" content="0; url=./editor/" />
    <link rel="canonical" href="./editor/" />
  </head>
  <body>
    <p><a href="./editor/">Abrir o editor do Gandr</a></p>
  </body>
</html>
FIM
echo "pronto: $destino"
