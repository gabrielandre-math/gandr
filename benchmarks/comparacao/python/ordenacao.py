# Mesmo programa de benchmarks/ordenacao.gandr.
import sys

sys.setrecursionlimit(10000)


def gerar(n):
    v = []
    x = 12345
    for i in range(1, n + 1):
        x = (x * 1103515245 + 12345) % 2147483648
        v.append(x % 1000000)
    return v


def rapida(v, ini, fim):
    i = ini
    j = fim
    pivo = v[(ini + fim) // 2]
    while i <= j:
        while v[i] < pivo:
            i += 1
        while v[j] > pivo:
            j -= 1
        if i <= j:
            t = v[i]
            v[i] = v[j]
            v[j] = t
            i += 1
            j -= 1
    if ini < j:
        rapida(v, ini, j)
    if i < fim:
        rapida(v, i, fim)


def intercalar(v, aux, ini, meio, fim):
    i = ini
    j = meio
    k = ini
    while i < meio and j < fim:
        if v[i] <= v[j]:
            aux[k] = v[i]
            i += 1
        else:
            aux[k] = v[j]
            j += 1
        k += 1
    while i < meio:
        aux[k] = v[i]
        i += 1
        k += 1
    while j < fim:
        aux[k] = v[j]
        j += 1
        k += 1
    for p in range(ini, fim):
        v[p] = aux[p]


def por_intercalacao(v, aux, ini, fim):
    if fim - ini < 2:
        return
    meio = (ini + fim) // 2
    por_intercalacao(v, aux, ini, meio)
    por_intercalacao(v, aux, meio, fim)
    intercalar(v, aux, ini, meio, fim)


def esta_ordenado(v):
    for i in range(1, len(v)):
        if v[i - 1] > v[i]:
            return False
    return True


def logico(b):
    return "verdadeiro" if b else "falso"


n = 100000
a = gerar(n)
rapida(a, 0, n - 1)
b = gerar(n)
aux = gerar(n)
por_intercalacao(b, aux, 0, n)
c = gerar(n)
c.sort()
print(logico(esta_ordenado(a)), logico(esta_ordenado(b)), logico(esta_ordenado(c)), a[0], a[n - 1], b[n // 2], c[n // 3])
