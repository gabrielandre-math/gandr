#!/usr/bin/env bash
# Testa o instalar.sh como a pessoa usa: baixa por curl, instala, abre o app,
# atualiza e desinstala. Roda no macOS e no Linux do GitHub Actions, com os
# arquivos de uma execução, antes de eles irem para a página de lançamentos.
#
#   desktop/instalador/testar-terminal.sh pasta-com-os-arquivos v1.0.0
set -euo pipefail

pasta=$(cd "$1" && pwd)
export GANDR_VERSAO="$2"
export GANDR_ENDERECO="http://127.0.0.1:8123"
raiz=$(cd "$(dirname "$0")/../.." && pwd)
mac=$([ "$(uname -s)" = Darwin ] && echo sim || true)

falhou() { echo "FALHOU: $*"; exit 1; }
certo() { echo "ok: $*"; }

cp "$raiz/instalar.sh" "$pasta/instalar.sh"
somar() { (cd "$pasta" && rm -f somas.txt && shasum -a 256 gandr-* Gandr-* 2>/dev/null > somas.txt || true); }
somar
(cd "$pasta" && exec python3 -m http.server 8123 --bind 127.0.0.1 >/dev/null 2>&1) & servidor=$!
trap 'kill $servidor' EXIT
curl -fsS --retry 10 --retry-connrefused -o /dev/null "$GANDR_ENDERECO/somas.txt"
pelo_terminal() { curl -fsSL "$GANDR_ENDERECO/instalar.sh" | sh -s -- "$@"; }

# um arquivo do shell sem quebra de linha no fim, para ver se a nossa não gruda
if [ -n "$mac" ]; then export SHELL=/bin/zsh; perfil=$HOME/.zshrc; else export SHELL=/bin/bash; perfil=$HOME/.bashrc; fi
printf 'export DE_ANTES=1' > "$perfil"
PATH=$(printf %s "$PATH" | tr ':' '\n' | grep -vxF "$HOME/.local/bin" | paste -sd: -)
export PATH

echo "== instalar"
pelo_terminal
app=/Applications/Gandr.app
comando=$HOME/.local/bin/gandr
"$comando" --version
abrir_terminal() { if [ -n "$mac" ]; then zsh -lic "$1"; else bash -ic "$1"; fi; }
[ "$(abrir_terminal 'command -v gandr' 2>/dev/null)" = "$comando" ] || falhou "o terminal novo não acha o gandr"
[ "$(abrir_terminal 'echo $DE_ANTES' 2>/dev/null)" = 1 ] || falhou "a linha que já existia no $perfil se perdeu"
printf 'escreva("oi do terminal");\n' > "$pasta/oi.gandr"
[ "$("$comando" executar "$pasta/oi.gandr")" = "oi do terminal" ] || falhou "o gandr não rodou um programa"
certo "comando gandr no terminal novo"

if [ -n "$mac" ]; then
  codesign --verify --deep --strict "$app"
  ! xattr -lr "$app" | grep com.apple.quarantine || falhou "o app recebeu a marca de quarentena"
  ! xattr "$comando" | grep com.apple.quarantine || falhou "o comando recebeu a marca de quarentena"
  certo "sem marca de quarentena"
  echo "Proteção do sistema: $(spctl --status 2>&1 || true)"
  echo "Avaliação do app: $(spctl --assess --type execute -vv "$app" 2>&1 || true)"

  esperar() { for _ in $(seq 20); do if pgrep -x gandr-ide >/dev/null; then return 0; fi; sleep 1; done; return 1; }
  open "$app"
  esperar || falhou "o app não abriu"
  sleep 8
  pgrep -x gandr-ide >/dev/null || falhou "o app abriu e fechou sozinho"
  certo "app aberto pelo Finder, sem aviso no caminho"

  if pelo_terminal > "$pasta/saida.txt" 2>&1; then falhou "instalou por cima do app aberto"; fi
  grep -q "o Gandr está aberto" "$pasta/saida.txt" || falhou "não explicou que o app está aberto"
  pkill -x gandr-ide; sleep 2
  certo "com o app aberto, pede para fechar e não mexe em nada"
fi

echo "== atualizar"
pelo_terminal >/dev/null
[ "$(grep -c '# comando gandr' "$perfil")" = 1 ] || falhou "a linha do PATH entrou duas vezes"
[ -z "$mac" ] || [ -z "$(find /Applications -maxdepth 1 -name '.Gandr-novo*')" ] || falhou "sobrou uma cópia em Aplicativos"
certo "instalar de novo troca a versão"

echo "== arquivo estragado"
for a in "$pasta"/gandr-*.tar.gz; do cp "$a" "$a.bom"; echo estragado >> "$a"; done
if pelo_terminal > "$pasta/saida.txt" 2>&1; then falhou "aceitou um arquivo estragado"; fi
grep -q "chegou diferente do publicado" "$pasta/saida.txt" || falhou "não explicou o arquivo estragado"
"$comando" --version >/dev/null || falhou "o arquivo estragado quebrou o que já estava instalado"
[ -z "$mac" ] || codesign --verify --deep --strict "$app"
for a in "$pasta"/gandr-*.tar.gz; do mv "$a.bom" "$a"; done
certo "arquivo estragado é recusado e nada muda"

echo "== desinstalar"
pelo_terminal --desinstalar
[ ! -e "$comando" ] || falhou "o comando ficou"
[ -z "$mac" ] || [ ! -e "$app" ] || falhou "o app ficou"
[ "$(cat "$perfil")" = "export DE_ANTES=1" ] || falhou "o $perfil não voltou ao que era"
certo "tudo tirado"
