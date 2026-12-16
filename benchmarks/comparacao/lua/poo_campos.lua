-- Mesmo programa de benchmarks/poo_campos.gandr, com tabelas e metatabelas.
local Ponto = {}
Ponto.__index = Ponto
function Ponto.novo(x, y) return setmetatable({ x = x, y = y }, Ponto) end

local Particula = {}
Particula.__index = Particula
function Particula.novo()
  return setmetatable({ pos = Ponto.novo(0, 0), vel = Ponto.novo(1, 2) }, Particula)
end

local ps = {}
for i = 1, 100 do ps[#ps + 1] = Particula.novo() end
for passo = 1, 10000 do
  for _, p in ipairs(ps) do
    p.pos.x = p.pos.x + p.vel.x
    p.pos.y = p.pos.y + p.vel.y
    if p.pos.x > 1000 then p.pos.x = 0 end
  end
end
local soma = 0
for _, p in ipairs(ps) do soma = soma + p.pos.x + p.pos.y end
print(soma)
