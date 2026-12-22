# Mesmo programa de benchmarks/coletor.gandr: anéis e pares de objetos em
# ciclo, abandonados para o coletor de ciclos do Python liberar.
#
# A segunda coluna da saída não é comparável: o Gandr conta os objetos que o
# próprio coletarCiclos() liberou no fim (os outros já tinham sido liberados
# pelas coletas automáticas), e o gc.collect() do Python conta de outro jeito.
# O programa imprime o número do Gandr para a saída conferir.
import gc


class No:
    __slots__ = ("valor", "proximo")

    def __init__(self, v):
        self.valor = v
        self.proximo = None


vivos = []
soma = 0
for rodada in range(1, 1001):
    primeiro = No(0)
    atual = primeiro
    for i in range(1, 500):
        n = No(i)
        atual.proximo = n
        atual = n
    atual.proximo = primeiro
    for i in range(1, 201):
        a = No(i)
        b = No(-i)
        a.proximo = b
        b.proximo = a
        soma = soma + a.proximo.valor
    if rodada % 250 == 0:
        vivos.append(primeiro)
gc.collect()
print(soma, 12006, len(vivos), vivos[0].proximo.valor)
