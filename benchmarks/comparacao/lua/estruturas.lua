-- Mesmo programa de benchmarks/estruturas.gandr, com as estruturas escritas
-- em Lua do mesmo jeito que o módulo estruturas do Gandr: pilha e fila sobre
-- um vetor (desenfileirar tira do começo, O(n)), heap binário com
-- comparador, árvore AVL recursiva e tabela hash com encadeamento.
local function escreva(...)
  local t = table.pack(...)
  for k = 1, t.n do t[k] = tostring(t[k]) end
  io.write(table.concat(t, " ", 1, t.n), "\n")
end

-- Pilha e fila
local Pilha = {}
Pilha.__index = Pilha
function Pilha.novo() return setmetatable({ itens = {} }, Pilha) end
function Pilha:empilhar(x) self.itens[#self.itens + 1] = x end
function Pilha:desempilhar() return table.remove(self.itens) end
function Pilha:vazio() return #self.itens == 0 end

local Fila = {}
Fila.__index = Fila
function Fila.novo() return setmetatable({ itens = {} }, Fila) end
function Fila:enfileirar(x) self.itens[#self.itens + 1] = x end
function Fila:desenfileirar() return table.remove(self.itens, 1) end

-- Heap (posições a partir de 0, deslocadas em 1 na tabela)
local function compararNatural(a, b)
  if a < b then return -1 elseif a > b then return 1 else return 0 end
end
local Heap = {}
Heap.__index = Heap
function Heap.novo(tipo, comparador)
  return setmetatable({ itens = {}, tipo = tipo or "mínimo", comparador = comparador }, Heap)
end
function Heap:vemAntes(a, b)
  local c
  if self.comparador then c = self.comparador(a, b) else c = compararNatural(a, b) end
  if self.tipo == "mínimo" then return c < 0 else return c > 0 end
end
function Heap:subir(posicao)
  local it = self.itens
  local i = posicao
  while i > 0 do
    local pai = (i - 1) // 2
    if not self:vemAntes(it[i + 1], it[pai + 1]) then break end
    it[i + 1], it[pai + 1] = it[pai + 1], it[i + 1]
    i = pai
  end
end
function Heap:descer(posicao)
  local it = self.itens
  local i = posicao
  local n = #it
  while true do
    local esquerdo, direito, melhor = 2 * i + 1, 2 * i + 2, i
    if esquerdo < n and self:vemAntes(it[esquerdo + 1], it[melhor + 1]) then melhor = esquerdo end
    if direito < n and self:vemAntes(it[direito + 1], it[melhor + 1]) then melhor = direito end
    if melhor == i then break end
    it[i + 1], it[melhor + 1] = it[melhor + 1], it[i + 1]
    i = melhor
  end
end
function Heap:inserir(x)
  self.itens[#self.itens + 1] = x
  self:subir(#self.itens - 1)
end
function Heap:removerTopo()
  local it = self.itens
  local topo = it[1]
  local ultimo = table.remove(it)
  if #it > 0 then
    it[1] = ultimo
    self:descer(0)
  end
  return topo
end
function Heap:vazio() return #self.itens == 0 end

-- Árvore AVL
local AVL = {}
AVL.__index = AVL
function AVL.novo() return setmetatable({ raiz = nil, rotacoes = 0, quantidade = 0 }, AVL) end
local function alt(n) if n == nil then return 0 else return n.altura end end
local function atualizar(no) no.altura = 1 + math.max(alt(no.esquerda), alt(no.direita)) end
local function fator(no) return alt(no.esquerda) - alt(no.direita) end
function AVL:girarDireita(y)
  local x = y.esquerda
  y.esquerda = x.direita
  x.direita = y
  atualizar(y)
  atualizar(x)
  self.rotacoes = self.rotacoes + 1
  return x
end
function AVL:girarEsquerda(x)
  local y = x.direita
  x.direita = y.esquerda
  y.esquerda = x
  atualizar(x)
  atualizar(y)
  self.rotacoes = self.rotacoes + 1
  return y
end
function AVL:equilibrar(no)
  atualizar(no)
  local f = fator(no)
  if f > 1 then
    if fator(no.esquerda) < 0 then no.esquerda = self:girarEsquerda(no.esquerda) end
    return self:girarDireita(no)
  end
  if f < -1 then
    if fator(no.direita) > 0 then no.direita = self:girarDireita(no.direita) end
    return self:girarEsquerda(no)
  end
  return no
end
function AVL:inserirEm(n, x)
  if n == nil then
    self.quantidade = self.quantidade + 1
    return { valor = x, esquerda = nil, direita = nil, altura = 1 }
  end
  if x < n.valor then
    n.esquerda = self:inserirEm(n.esquerda, x)
  elseif n.valor < x then
    n.direita = self:inserirEm(n.direita, x)
  else
    return n
  end
  return self:equilibrar(n)
end
function AVL:inserir(x) self.raiz = self:inserirEm(self.raiz, x) end
function AVL:contem(x)
  local atual = self.raiz
  while atual ~= nil do
    if x == atual.valor then return true end
    if x < atual.valor then atual = atual.esquerda else atual = atual.direita end
  end
  return false
end
function AVL:altura() return alt(self.raiz) end

-- Tabela hash com encadeamento
local function espalhar(chave, capacidade)
  local s = tostring(chave)
  local h = 0
  for k = 1, #s do h = (h * 31 + string.byte(s, k)) % capacidade end
  return h
end
local TabelaHash = {}
TabelaHash.__index = TabelaHash
function TabelaHash.novo(capacidade)
  local t = setmetatable({ baldes = {}, quantidade = 0, colisoes = 0 }, TabelaHash)
  for i = 1, capacidade or 8 do t.baldes[i] = {} end
  return t
end
function TabelaHash:redimensionar(capacidade)
  local antigos = self.baldes
  self.baldes = {}
  for i = 1, capacidade do self.baldes[i] = {} end
  for _, balde in ipairs(antigos) do
    for _, par in ipairs(balde) do
      local destino = self.baldes[espalhar(par[1], capacidade) + 1]
      destino[#destino + 1] = par
    end
  end
end
function TabelaHash:inserir(chave, valor)
  local balde = self.baldes[espalhar(chave, #self.baldes) + 1]
  for i, par in ipairs(balde) do
    if par[1] == chave then
      balde[i] = { chave, valor }
      return
    end
  end
  if #balde > 0 then self.colisoes = self.colisoes + 1 end
  balde[#balde + 1] = { chave, valor }
  self.quantidade = self.quantidade + 1
  if self.quantidade / #self.baldes > 0.75 then self:redimensionar(#self.baldes * 2) end
end
function TabelaHash:obter(chave)
  for _, par in ipairs(self.baldes[espalhar(chave, #self.baldes) + 1]) do
    if par[1] == chave then return par[2] end
  end
  error("chave ausente: " .. tostring(chave))
end

local p = Pilha.novo()
local f = Fila.novo()
for i = 1, 20000 do
  p:empilhar(i)
  f:enfileirar(i)
end
local s = 0
while not p:vazio() do s = s + p:desempilhar() - f:desenfileirar() end

local h = Heap.novo()
local x = 7
for i = 1, 10000 do
  x = (x * 31 + 11) % 100003
  h:inserir(x)
end
local anterior = -1
local emOrdem = true
while not h:vazio() do
  local t = h:removerTopo()
  if t < anterior then emOrdem = false end
  anterior = t
end

local avl = AVL.novo()
for i = 1, 5000 do avl:inserir((i * 7919) % 10007) end
local achados = 0
for i = 1, 10000 do
  if avl:contem(i) then achados = achados + 1 end
end

local th = TabelaHash.novo()
for i = 1, 5000 do th:inserir("k" .. i, i) end
local somaTh = 0
for i = 1, 5000 do somaTh = somaTh + th:obter("k" .. i) end

escreva(s, emOrdem and "verdadeiro" or "falso", avl:altura(), achados, somaTh)
