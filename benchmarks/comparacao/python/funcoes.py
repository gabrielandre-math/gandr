# Mesmo programa de benchmarks/funcoes.gandr: mapear, filtrar e reduzir com
# funções anônimas, e um contador guardado numa closure.
from functools import reduce


def criar_contador():
    n = 0

    def proximo():
        nonlocal n
        n += 1
        return n

    return proximo


proximo = criar_contador()
v = []
for i in range(1, 200001):
    v.append(proximo())
total = 0
for rodada in range(1, 6):
    dobrados = list(map(lambda x: x * 2, v))
    pares = list(filter(lambda x: x % 4 == 0, dobrados))
    total = total + reduce(lambda a, b: a + b, pares, 0)
print(total, proximo())
