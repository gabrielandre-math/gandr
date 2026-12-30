#!/bin/sh
# Instala o Gandr pelo Terminal: o editor e o comando `gandr` no macOS, só o
# comando no Linux.
#
#   curl -fsSL https://raw.githubusercontent.com/gabrielandre-math/gandr/main/instalar.sh | sh
#
# Rodar de novo atualiza. Para tirar:
#
#   curl -fsSL https://raw.githubusercontent.com/gabrielandre-math/gandr/main/instalar.sh | sh -s -- --desinstalar
#
# Baixa os arquivos da página de lançamentos do repositório, confere a soma
# SHA-256 de cada um e só então troca a versão anterior. Não usa sudo e não
# muda nenhuma proteção do sistema.
#
# Variáveis: GANDR_VERSAO escolhe a versão (ex.: v1.0.0) e GANDR_ENDERECO o
# lugar de onde baixar (usado nos testes, com os arquivos ainda não publicados).

set -eu

REPOSITORIO="https://github.com/gabrielandre-math/gandr"
IDENTIFICADOR="io.github.gabrielandre-math.gandr"
MARCA="# comando gandr"
LINHA="export PATH=\"\$HOME/.local/bin:\$PATH\" $MARCA"
PASTA_COMANDO="$HOME/.local/bin"
TEMPORARIA=""
MONTADA=""

diga() { printf '%s\n' "$*"; }
erro() { printf '\nNão deu para continuar: %s\n' "$*" >&2; exit 1; }

limpar() {
  # o macOS às vezes ainda está lendo o disco: na segunda vez, solta de todo jeito
  [ -z "$MONTADA" ] || hdiutil detach -quiet "$MONTADA" 2>/dev/null ||
    hdiutil detach -quiet -force "$MONTADA" 2>/dev/null || true
  [ -z "$TEMPORARIA" ] || rm -rf "$TEMPORARIA"
}

# O arquivo que o terminal lê ao abrir, conforme o shell da pessoa.
arquivo_do_shell() {
  case "${SHELL:-}" in
    */zsh) echo "${ZDOTDIR:-$HOME}/.zshrc" ;;
    */bash) if [ "$SISTEMA" = Darwin ]; then echo "$HOME/.bash_profile"; else echo "$HOME/.bashrc"; fi ;;
    *) echo "" ;;
  esac
}

e_o_gandr() {
  [ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$1/Contents/Info.plist" 2>/dev/null)" = "$IDENTIFICADOR" ]
}

# A pasta onde o app já está; sem nenhum, a de Aplicativos em que dá para gravar.
pasta_do_app() {
  for p in /Applications "$HOME/Applications"; do
    if [ -d "$p/Gandr.app" ] && [ -w "$p" ] && e_o_gandr "$p/Gandr.app"; then echo "$p"; return; fi
  done
  if [ -w /Applications ] && [ ! -e /Applications/Gandr.app ]; then echo /Applications; else echo "$HOME/Applications"; fi
}

app_aberto() { pgrep -x gandr-ide >/dev/null 2>&1; }

baixar() {
  diga "Baixando $1"
  curl -fL --retry 3 --progress-bar -o "$TEMPORARIA/$1" "$ENDERECO/$1" ||
    erro "o arquivo $1 não veio. Confira a internet e rode o comando de novo."
  esperada=$(awk -v n="$1" '$2 == n || $2 == "*" n { print $1 }' "$TEMPORARIA/somas.txt")
  [ -n "$esperada" ] || erro "a lista de somas não tem o arquivo $1."
  if command -v shasum >/dev/null 2>&1; then
    soma=$(shasum -a 256 "$TEMPORARIA/$1" | cut -d ' ' -f 1)
  else
    soma=$(sha256sum "$TEMPORARIA/$1" | cut -d ' ' -f 1)
  fi
  [ "$soma" = "$esperada" ] ||
    erro "o arquivo $1 chegou diferente do publicado e foi descartado. Nada mudou no computador."
}

instalar_app() {
  destino=$(pasta_do_app)
  app="$destino/Gandr.app"
  if [ -e "$app" ] && ! e_o_gandr "$app"; then
    erro "já existe outro app chamado Gandr em $destino."
  fi
  mkdir -p "$destino"
  mkdir "$TEMPORARIA/disco"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$TEMPORARIA/disco" "$TEMPORARIA/$1" ||
    erro "o macOS não abriu o arquivo $1."
  MONTADA="$TEMPORARIA/disco"
  # Copia ao lado e troca no fim: se algo falhar, a versão anterior continua lá.
  novo="$destino/.Gandr-novo-$$.app"
  if ! ditto "$MONTADA/Gandr.app" "$novo" || ! codesign --verify --deep --strict "$novo"; then
    rm -rf "$novo"
    erro "a cópia do app não ficou inteira."
  fi
  if [ -e "$app" ]; then mv "$app" "$TEMPORARIA/anterior.app"; fi
  if ! mv "$novo" "$app"; then
    [ ! -e "$TEMPORARIA/anterior.app" ] || mv "$TEMPORARIA/anterior.app" "$app"
    rm -rf "$novo"
    erro "não consegui gravar em $destino."
  fi
  if hdiutil detach -quiet "$MONTADA" 2>/dev/null; then MONTADA=""; fi
}

# Antes de trocar qualquer coisa, vê se o comando novo roda neste sistema.
conferir_comando() {
  mkdir "$TEMPORARIA/comando"
  tar -xzf "$TEMPORARIA/$1" -C "$TEMPORARIA/comando"
  [ "$("$TEMPORARIA/comando/gandr" -c 'escreva("ok");' 2>/dev/null)" = ok ] ||
    erro "o comando gandr desta versão não roda neste sistema. Nada mudou no computador."
}

instalar_comando() {
  [ ! -d "$PASTA_COMANDO/gandr" ] || erro "existe uma pasta chamada $PASTA_COMANDO/gandr."
  mkdir -p "$PASTA_COMANDO"
  cp "$TEMPORARIA/comando/gandr" "$PASTA_COMANDO/.gandr-novo-$$"
  chmod 755 "$PASTA_COMANDO/.gandr-novo-$$"
  mv -f "$PASTA_COMANDO/.gandr-novo-$$" "$PASTA_COMANDO/gandr"
}

# Põe ~/.local/bin no caminho do terminal, uma vez só.
preparar_terminal() {
  TERMINAL_NOVO=""
  case ":$PATH:" in *":$PASTA_COMANDO:"*) return ;; esac
  arquivo=$(arquivo_do_shell)
  TERMINAL_NOVO=sim
  if [ -z "$arquivo" ]; then
    diga "Para usar o comando gandr, ponha $PASTA_COMANDO no PATH do seu terminal."
  elif ! grep -qF "$MARCA" "$arquivo" 2>/dev/null; then
    # sem quebra de linha no fim, a nossa se juntaria à última linha da pessoa
    if [ -s "$arquivo" ] && [ -n "$(tail -c 1 "$arquivo")" ]; then echo >> "$arquivo"; fi
    printf '%s\n' "$LINHA" >> "$arquivo"
  fi
}

instalar() {
  if [ "$SISTEMA" = Darwin ] && app_aberto; then
    erro "o Gandr está aberto. Salve o que estiver fazendo, feche o app e rode o comando de novo."
  fi

  versao="${GANDR_VERSAO:-}"
  if [ -z "$versao" ]; then
    versao=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$REPOSITORIO/releases/latest") ||
      erro "não consegui abrir a página de lançamentos. Confira a internet."
    versao=${versao##*/}
  fi
  case "$versao" in
    v0.*) erro "a versão 1.0 ainda não foi publicada. Enquanto isso, use o editor no navegador." ;;
    v[0-9]*) ;;
    *) erro "não achei nenhuma versão publicada." ;;
  esac
  ENDERECO="${GANDR_ENDERECO:-$REPOSITORIO/releases/download/$versao}"

  TEMPORARIA=$(mktemp -d "${TMPDIR:-/tmp}/gandr.XXXXXX")
  trap limpar EXIT
  trap 'exit 1' HUP INT TERM

  diga "Gandr ${versao#v} para $NOME"
  curl -fsSL --retry 3 -o "$TEMPORARIA/somas.txt" "$ENDERECO/somas.txt" ||
    erro "não achei os arquivos da versão $versao."

  if [ "$SISTEMA" = Darwin ]; then
    disco="Gandr-${versao#v}-macOS-$APP.dmg"
    baixar "$disco"
  fi
  baixar "$COMANDO"

  conferir_comando "$COMANDO"
  [ "$SISTEMA" != Darwin ] || instalar_app "$disco"
  instalar_comando
  preparar_terminal

  diga ""
  diga "Pronto."
  [ "$SISTEMA" != Darwin ] || diga "  Editor:  $app"
  diga "  Comando: $PASTA_COMANDO/gandr"
  diga ""
  [ "$SISTEMA" != Darwin ] || diga "Para abrir o editor, procure por Gandr no Launchpad ou rode: open -a Gandr"
  [ -z "$TERMINAL_NOVO" ] || diga "Para usar o comando gandr, abra uma janela nova do terminal."
  if [ "$SISTEMA" = Linux ]; then
    diga "O editor para Linux está em $REPOSITORIO/releases, em .deb, .rpm e .AppImage."
  fi
}

desinstalar() {
  tirou=""
  if [ "$SISTEMA" = Darwin ]; then
    ! app_aberto || erro "o Gandr está aberto. Salve o que estiver fazendo, feche o app e rode o comando de novo."
    for p in /Applications "$HOME/Applications"; do
      if [ -d "$p/Gandr.app" ] && e_o_gandr "$p/Gandr.app"; then
        rm -rf "$p/Gandr.app" || erro "não consegui tirar $p/Gandr.app."
        diga "Tirei $p/Gandr.app"
        tirou=sim
      fi
    done
  fi
  if [ -f "$PASTA_COMANDO/gandr" ]; then
    rm -f "$PASTA_COMANDO/gandr"
    diga "Tirei $PASTA_COMANDO/gandr"
    tirou=sim
  fi
  arquivo=$(arquivo_do_shell)
  if [ -n "$arquivo" ] && grep -qxF "$LINHA" "$arquivo" 2>/dev/null; then
    copia=$(mktemp "${TMPDIR:-/tmp}/gandr.XXXXXX")
    grep -vxF "$LINHA" "$arquivo" > "$copia" || true
    # escreve por cima, para manter as permissões e um possível atalho
    cat "$copia" > "$arquivo"
    rm -f "$copia"
    diga "Tirei a linha do gandr de $arquivo"
  fi
  if [ -n "$tirou" ]; then
    diga "Os seus programas e as preferências do editor continuam no computador."
  else
    diga "O Gandr não está instalado por aqui."
  fi
}

principal() {
  SISTEMA=$(uname -s)
  maquina=$(uname -m)
  # um terminal aberto pelo Rosetta diz x86_64 num Mac com chip da Apple
  if [ "$SISTEMA" = Darwin ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then
    maquina=arm64
  fi
  case "$SISTEMA-$maquina" in
    Darwin-arm64) NOME="Mac com chip da Apple"; APP=Apple-Silicon; COMANDO=gandr-macos-arm64.tar.gz ;;
    Darwin-x86_64) NOME="Mac com Intel"; APP=Intel; COMANDO=gandr-macos-x86_64.tar.gz ;;
    Linux-x86_64) NOME="Linux"; COMANDO=gandr-linux-x86_64.tar.gz ;;
    *) erro "ainda não há Gandr para $SISTEMA em $maquina." ;;
  esac
  command -v curl >/dev/null 2>&1 || erro "falta o programa curl."

  case "${1:-}" in
    "") instalar ;;
    --desinstalar) desinstalar ;;
    *) erro "opção desconhecida: $1. A única é --desinstalar." ;;
  esac
}

# Tudo em funções e a chamada na última linha: se o download do script parar no
# meio, nada roda pela metade.
principal "$@"
