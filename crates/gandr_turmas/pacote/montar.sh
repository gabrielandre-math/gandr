#!/bin/sh
# Monta o pacote de turmas: uma pasta com o gandr, o editor e os exercícios,
# que o professor abre com dois cliques, sem Rust nem Node.
#
#   sh crates/gandr_turmas/pacote/montar.sh <gandr já compilado> <nome do pacote> [pasta de saída]
#
# O editor precisa estar montado em web/dist (sh web/montar.sh). O nome diz o
# sistema e o formato: gandr-turmas-linux-x86_64.tar.gz ou
# gandr-turmas-windows-x86_64.zip. ALVO=x86_64-pc-windows-msvc diz o alvo do
# Rust, quando não é o deste computador: os avisos das bibliotecas mudam com ele.
set -eu
cd "$(dirname "$0")/../../.."
[ $# -ge 2 ] || { sed -n '5p' "$0" >&2; exit 64; }
gandr=$1 nome=$2 saida=${3:-target/pacote-turmas}
aqui=crates/gandr_turmas/pacote
[ -f "$gandr" ] || { echo "erro: não achei $gandr" >&2; exit 1; }
[ -f web/dist/index.html ] || { echo "erro: monte o editor antes, com sh web/montar.sh" >&2; exit 1; }

mkdir -p "$saida"
saida=$(cd "$saida" && pwd)
p="$saida/gandr-turmas"
rm -rf "$saida/gandr-turmas" "$saida/${nome:?}"
mkdir -p "$p/exemplos"
cp "$gandr" "$p/"
cp -R web/dist "$p/editor"
cp -R exercicios "$p/exercicios"
cp -R exemplos/exercicios "$p/exemplos/exercicios"
node licencas/gerar.mjs gandr "${ALVO:-$(rustc -vV | sed -n 's/^host: //p')}" "$p/licencas.txt"
cp LICENSE NOTICE "$aqui/LEIA-ME.txt" "$p/"
case "$nome" in
*windows*) cp "$aqui/abrir.bat" "$p/Abrir as turmas.bat" ;;
*macos*) cp "$aqui/abrir.sh" "$p/Abrir as turmas.command" ;;
*) cp "$aqui/abrir.sh" "$p/abrir-as-turmas.sh" ;;
esac
find "$p" -maxdepth 1 \( -name gandr -o -name '*.sh' -o -name '*.command' \) -exec chmod +x {} +

cd "$saida"
case "$nome" in
*.zip)
    # -a: o formato sai do nome (o tar do Windows e o do macOS fazem zip)
    if command -v zip >/dev/null; then zip -qr "$nome" gandr-turmas
    elif [ -x /c/Windows/System32/tar.exe ]; then /c/Windows/System32/tar.exe -a -cf "$nome" gandr-turmas
    else tar -a -cf "$nome" gandr-turmas; fi ;;
*) tar -czf "$nome" gandr-turmas ;;
esac
echo "$saida/$nome ($(du -h "$nome" | cut -f1))"
