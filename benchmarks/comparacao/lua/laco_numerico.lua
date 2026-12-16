-- Mesmo programa de benchmarks/laco_numerico.gandr. A variável é global, como
-- no Gandr, onde o laço está no nível do programa.
soma = 0
for i = 1, 10000000 do
  soma = soma + i % 7
end
print(soma)
