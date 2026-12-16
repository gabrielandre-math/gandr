-- Mesmo programa de benchmarks/ordenacao.gandr. As posições começam em 0, como
-- no Gandr, e a tabela é deslocada em 1 por baixo (v[p + 1]).
-- print do Lua separa por tabulação; o Gandr separa por espaço.
local function escreva(...)
  local t = table.pack(...)
  for k = 1, t.n do t[k] = tostring(t[k]) end
  io.write(table.concat(t, " ", 1, t.n), "\n")
end
local function gerar(n)
  local v = {}
  local x = 12345
  for i = 1, n do
    x = (x * 1103515245 + 12345) % 2147483648
    v[i] = x % 1000000
  end
  return v
end

local function rapida(v, ini, fim)
  local i, j = ini, fim
  local pivo = v[(ini + fim) // 2 + 1]
  while i <= j do
    while v[i + 1] < pivo do i = i + 1 end
    while v[j + 1] > pivo do j = j - 1 end
    if i <= j then
      local t = v[i + 1]
      v[i + 1] = v[j + 1]
      v[j + 1] = t
      i = i + 1
      j = j - 1
    end
  end
  if ini < j then rapida(v, ini, j) end
  if i < fim then rapida(v, i, fim) end
end

local function intercalar(v, aux, ini, meio, fim)
  local i, j, k = ini, meio, ini
  while i < meio and j < fim do
    if v[i + 1] <= v[j + 1] then
      aux[k + 1] = v[i + 1]
      i = i + 1
    else
      aux[k + 1] = v[j + 1]
      j = j + 1
    end
    k = k + 1
  end
  while i < meio do aux[k + 1] = v[i + 1]; i = i + 1; k = k + 1 end
  while j < fim do aux[k + 1] = v[j + 1]; j = j + 1; k = k + 1 end
  for p = ini, fim - 1 do v[p + 1] = aux[p + 1] end
end

local function porIntercalacao(v, aux, ini, fim)
  if fim - ini < 2 then return end
  local meio = (ini + fim) // 2
  porIntercalacao(v, aux, ini, meio)
  porIntercalacao(v, aux, meio, fim)
  intercalar(v, aux, ini, meio, fim)
end

local function estaOrdenado(v)
  for i = 2, #v do
    if v[i - 1] > v[i] then return "falso" end
  end
  return "verdadeiro"
end

local n = 100000
local a = gerar(n)
rapida(a, 0, n - 1)
local b = gerar(n)
local aux = gerar(n)
porIntercalacao(b, aux, 0, n)
local c = gerar(n)
table.sort(c)
escreva(estaOrdenado(a), estaOrdenado(b), estaOrdenado(c), a[1], a[n], b[n // 2 + 1], c[n // 3 + 1])
