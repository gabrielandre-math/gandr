#!/bin/sh
# Confere um pacote de turmas pronto, como o professor usa: tira do arquivo
# numa pasta com espaço e acento no nome, abre sem Rust nem Node no caminho e
# entra pelo endereço da rede.
#
#   sh crates/gandr_turmas/pacote/conferir.sh <gandr-turmas-....tar.gz ou .zip>
set -eu
pacote=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
porta=${PORTA:-18473}
raiz=$(mktemp -d)
servidor=
limpar() {
    [ -z "$servidor" ] || kill "$servidor" 2>/dev/null || true
    [ -z "$servidor" ] || wait "$servidor" 2>/dev/null || true
    rm -rf "$raiz"
}
trap limpar EXIT
falhou() { echo "FALHOU: $1" >&2; cat "$raiz"/saida* >&2 2>/dev/null || true; exit 1; }

pasta="$raiz/Minhas aulas de programação"
mkdir -p "$pasta"
cd "$pasta"
case "$pacote" in
*.zip)
    # o tar do Git no Windows não lê zip; o do próprio Windows lê
    if command -v unzip >/dev/null; then unzip -q "$pacote"
    elif [ -x /c/Windows/System32/tar.exe ]; then /c/Windows/System32/tar.exe -xf "$(cygpath -w "$pacote")"
    else tar -xf "$pacote"; fi ;;
*) tar -xzf "$pacote" ;;
esac
cd gandr-turmas
gandr=./gandr
[ -f gandr.exe ] && gandr=./gandr.exe

subir() { # argumentos do gandr turmas iniciar; deixa o endereço em $url
    PATH=/usr/bin:/bin "$gandr" turmas iniciar --porta "$porta" "$@" >"$raiz/saida" 2>&1 &
    servidor=$!
    url=
    for _ in $(seq 60); do
        url=$(sed -n 's/.*Endereço dos alunos: *//p' "$raiz/saida" | tr -d '\r')
        [ -n "$url" ] && return
        kill -0 "$servidor" 2>/dev/null || falhou "o servidor não ficou de pé"
        sleep 0.5
    done
    falhou "o servidor não disse o endereço"
}
parar() { kill "$servidor"; wait "$servidor" 2>/dev/null || true; servidor=; }
pegar() { curl -fsS --noproxy '*' "$url$1"; }

subir --nome "Ana Lima" --email ana@escola.br
grep -q 'Escolher a senha de Ana Lima: http.*#senha=' "$raiz/saida" || falhou "sem o link da senha"
grep -qi 'aviso' "$raiz/saida" && falhou "aviso na primeira subida"
pegar /editor/turmas.html | grep -qi '<html' || falhou "a tela de turmas não abriu"
pegar /editor/index.html | grep -qi '<html' || falhou "o editor não abriu"
pegar /editor/gandr.wasm >"$raiz/gandr.wasm"
[ "$(head -c 4 "$raiz/gandr.wasm" | od -An -tx1 | tr -d ' \n')" = 0061736d ] || falhou "o gandr.wasm não veio"
[ -f dados/turmas.sqlite ] || falhou "sem o banco de dados"
PATH=/usr/bin:/bin "$gandr" turmas iniciar --porta "$porta" >"$raiz/saida2" 2>&1 && falhou "subiu duas vezes na mesma porta"
grep -q 'já está em uso' "$raiz/saida2" || falhou "a porta ocupada não foi explicada"
parar

# a segunda vez não pergunta nada e dá um link novo a quem não escolheu a senha
subir </dev/null
grep -q 'Escolher a senha de Ana Lima' "$raiz/saida" || falhou "sem link novo na segunda vez"
parar
echo "pacote de turmas certo: $url"
