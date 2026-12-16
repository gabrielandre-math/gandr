-- Mesmo programa de benchmarks/laco_enquanto.gandr.
local function contar(n)
  local i = 0
  local acumulado = 0
  while i < n do
    if i % 3 == 0 then acumulado = acumulado + i else acumulado = acumulado - 1 end
    i = i + 1
  end
  return acumulado
end
print(contar(10000000))
