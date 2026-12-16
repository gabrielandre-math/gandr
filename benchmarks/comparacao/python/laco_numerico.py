# Mesmo programa de benchmarks/laco_numerico.gandr (no nível do módulo, como lá).
soma = 0
for i in range(1, 10000001):
    soma = soma + i % 7
print(soma)
