# Mesmo programa de benchmarks/laco_enquanto.gandr.
def contar(n):
    i = 0
    acumulado = 0
    while i < n:
        if i % 3 == 0:
            acumulado += i
        else:
            acumulado -= 1
        i += 1
    return acumulado


print(contar(10000000))
