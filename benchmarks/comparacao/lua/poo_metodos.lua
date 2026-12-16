-- Mesmo programa de benchmarks/poo_metodos.gandr, com herança por metatabelas.
local Forma = {}
Forma.__index = Forma
function Forma.novo(nome) return setmetatable({ nome = nome }, Forma) end
function Forma:area() return 0.0 end
function Forma:dobro() return 2 * self:area() end

local Retangulo = setmetatable({}, { __index = Forma })
Retangulo.__index = Retangulo
function Retangulo.novo(l, a)
  local r = Forma.novo("retângulo")
  r.largura = l + 0.0
  r.altura = a + 0.0
  return setmetatable(r, Retangulo)
end
function Retangulo:area() return self.largura * self.altura end

local Circulo = setmetatable({}, { __index = Forma })
Circulo.__index = Circulo
function Circulo.novo(raio)
  local c = Forma.novo("círculo")
  c.raio = raio + 0.0
  return setmetatable(c, Circulo)
end
function Circulo:area() return 3.0 * self.raio * self.raio end

local formas = { Retangulo.novo(2, 3), Circulo.novo(1), Retangulo.novo(1, 1), Circulo.novo(2) }
local total = 0.0
for i = 1, 250000 do
  for _, f in ipairs(formas) do
    total = total + f:dobro()
  end
end
print(string.format("%.1f", total))
