-- Mesmo programa de benchmarks/dicionarios.gandr.
-- print do Lua separa por tabulação; o Gandr separa por espaço.
local function escreva(...)
  local t = table.pack(...)
  for k = 1, t.n do t[k] = tostring(t[k]) end
  io.write(table.concat(t, " ", 1, t.n), "\n")
end
local quadrados = {}
local n = 0
for i = 0, 399999 do
  if quadrados[i] == nil then n = n + 1 end
  quadrados[i] = i * i
end
local soma = 0
for i = 0, 399999 do
  soma = soma + quadrados[i] % 1000
end
local contagem = {}
local palavras = { "sol", "mar", "céu", "rio", "lua", "sal", "pão", "chá" }
for i = 0, 1399999 do
  local p = palavras[(i * 7 + i // 3) % 8 + 1]
  contagem[p] = (contagem[p] or 0) + 1
end
escreva(soma, n, contagem["sol"], contagem["chá"], contagem["mar"] ~= nil and "verdadeiro" or "falso")
