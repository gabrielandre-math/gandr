-- Mesmo programa de benchmarks/funcoes.gandr: mapear, filtrar e reduzir com
-- funções anônimas, e um contador guardado numa closure.
-- print do Lua separa por tabulação; o Gandr separa por espaço.
local function escreva(...)
  local t = table.pack(...)
  for k = 1, t.n do t[k] = tostring(t[k]) end
  io.write(table.concat(t, " ", 1, t.n), "\n")
end
local function mapear(v, f)
  local r = {}
  for i = 1, #v do r[i] = f(v[i]) end
  return r
end
local function filtrar(v, f)
  local r = {}
  for i = 1, #v do
    local x = v[i]
    if f(x) then r[#r + 1] = x end
  end
  return r
end
local function reduzir(v, f, inicial)
  local a = inicial
  for i = 1, #v do a = f(a, v[i]) end
  return a
end
local function criarContador()
  local n = 0
  return function()
    n = n + 1
    return n
  end
end
local proximo = criarContador()
local v = {}
for i = 1, 200000 do v[#v + 1] = proximo() end
local total = 0
for rodada = 1, 5 do
  local dobrados = mapear(v, function(x) return x * 2 end)
  local pares = filtrar(dobrados, function(x) return x % 4 == 0 end)
  total = total + reduzir(pares, function(a, b) return a + b end, 0)
end
escreva(total, proximo())
