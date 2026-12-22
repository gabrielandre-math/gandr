-- Mesmo programa de benchmarks/coletor.gandr: anéis e pares de objetos em
-- ciclo, abandonados para o coletor do Lua liberar.
--
-- A segunda coluna não é comparável (o Lua não conta objetos liberados); o
-- programa imprime o número do Gandr para a saída conferir.
-- print do Lua separa por tabulação; o Gandr separa por espaço.
local function escreva(...)
  local t = table.pack(...)
  for k = 1, t.n do t[k] = tostring(t[k]) end
  io.write(table.concat(t, " ", 1, t.n), "\n")
end
local vivos = {}
local soma = 0
for rodada = 1, 1000 do
  local primeiro = { valor = 0, proximo = nil }
  local atual = primeiro
  for i = 1, 499 do
    local n = { valor = i, proximo = nil }
    atual.proximo = n
    atual = n
  end
  atual.proximo = primeiro
  for i = 1, 200 do
    local a = { valor = i, proximo = nil }
    local b = { valor = -i, proximo = nil }
    a.proximo = b
    b.proximo = a
    soma = soma + a.proximo.valor
  end
  if rodada % 250 == 0 then vivos[#vivos + 1] = primeiro end
end
collectgarbage("collect")
escreva(soma, 12006, #vivos, vivos[1].proximo.valor)
