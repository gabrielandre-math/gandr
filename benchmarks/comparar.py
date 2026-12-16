#!/usr/bin/env python3
"""Compara o Gandr com Python 3 e Lua nos programas de benchmarks/.

Cada programa de benchmarks/*.gandr tem o mesmo algoritmo escrito em
comparacao/python/<nome>.py e comparacao/lua/<nome>.lua. O script roda cada
um várias vezes como processo novo (o tempo inclui abrir o programa e
compilar, para as três linguagens), confere a saída com o arquivo .saida e
mostra o menor tempo de cada linguagem numa tabela em Markdown.

Uso:
    python3 benchmarks/comparar.py [--rodadas N] [--gandr CAMINHO]
                                   [--interpretado] [--só TRECHO]

--gandr     binário do Gandr (padrão: target/release/gandr)
--interpretado  roda também `gandr executar --sem-nativo`, tudo no
                interpretador (a compilação nativa vem ligada por padrão)
--só        só os programas cujo nome contém o trecho

Lua é procurado como lua5.4, lua, lua5.3 e luajit; Python como python3. O
que não estiver instalado fica fora da tabela.
"""

import argparse
import os
import shutil
import statistics
import subprocess
import sys
import time

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)


def achar(*nomes):
    for nome in nomes:
        caminho = shutil.which(nome)
        if caminho:
            return caminho
    return None


def medir(comando, esperado, rodadas):
    """Menor tempo e mediana em ms, e se a saída confere."""
    tempos = []
    confere = True
    for _ in range(rodadas):
        inicio = time.perf_counter()
        r = subprocess.run(comando, capture_output=True, text=True)
        tempos.append((time.perf_counter() - inicio) * 1000)
        if r.returncode != 0 or r.stdout.strip() != esperado:
            confere = False
    return min(tempos), statistics.median(tempos), confere


def versao(comando):
    try:
        r = subprocess.run(comando, capture_output=True, text=True)
        return (r.stdout or r.stderr).strip().splitlines()[0]
    except OSError:
        return "?"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--rodadas", type=int, default=5)
    p.add_argument("--gandr", default=os.path.join(RAIZ, "target", "release", "gandr"))
    p.add_argument("--interpretado", action="store_true")
    p.add_argument("--só", "--so", dest="so", default="")
    args = p.parse_args()

    if not os.path.exists(args.gandr):
        sys.exit(f"não achei o Gandr em {args.gandr}; compile com: cargo build --release -p gandr_cli")
    python = achar("python3")
    lua = achar("lua5.4", "lua", "lua5.3", "luajit")

    linguagens = [("Gandr", lambda n: [args.gandr, "executar", os.path.join(AQUI, n + ".gandr")])]
    if args.interpretado:
        linguagens.append(("Gandr interpretado", lambda n: [args.gandr, "executar", "--sem-nativo", os.path.join(AQUI, n + ".gandr")]))
    if python:
        linguagens.append(("Python", lambda n: [python, "-I", os.path.join(AQUI, "comparacao", "python", n + ".py")]))
    if lua:
        linguagens.append(("Lua", lambda n: [lua, os.path.join(AQUI, "comparacao", "lua", n + ".lua")]))

    nomes = sorted(f[:-6] for f in os.listdir(AQUI) if f.endswith(".gandr") and args.so in f)
    print(f"Gandr: {versao([args.gandr, '--versão'])}", file=sys.stderr)
    if python:
        print(f"Python: {versao([python, '--version'])}", file=sys.stderr)
    print(f"Lua: {versao([lua, '-v']) if lua else 'não instalado'}", file=sys.stderr)

    cabecalho = "| programa | " + " | ".join(f"{nome} (ms)" for nome, _ in linguagens)
    extras = [nome for nome, _ in linguagens if nome not in ("Gandr",)]
    cabecalho += "".join(f" | Gandr / {nome}" for nome in extras) + " |"
    print(cabecalho)
    print("|---|" + "---:|" * (len(linguagens) + len(extras)))
    for nome in nomes:
        with open(os.path.join(AQUI, nome + ".saida"), encoding="utf-8") as arq:
            esperado = arq.read().strip()
        celulas = []
        minimos = {}
        for lingua, comando in linguagens:
            arquivo = comando(nome)[-1]
            if not os.path.exists(arquivo):
                celulas.append("sem versão")
                continue
            minimo, _mediana, confere = medir(comando(nome), esperado, args.rodadas)
            minimos[lingua] = minimo
            celulas.append(f"{minimo:.0f}" + ("" if confere else " (saída difere)"))
            print(f"  {nome} {lingua}: {minimo:.0f} ms", file=sys.stderr)
        for lingua in extras:
            if "Gandr" in minimos and lingua in minimos:
                celulas.append(f"{minimos['Gandr'] / minimos[lingua]:.2f}".replace(".", ","))
            else:
                celulas.append("")
        print(f"| {nome} | " + " | ".join(celulas) + " |")


if __name__ == "__main__":
    main()
