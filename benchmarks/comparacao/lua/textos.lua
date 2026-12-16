-- Mesmo programa de benchmarks/textos.gandr (os textos aqui são só ASCII,
-- então contar bytes é o mesmo que contar caracteres).
-- print do Lua separa por tabulação; o Gandr separa por espaço.
local function escreva(...)
  local t = table.pack(...)
  for k = 1, t.n do t[k] = tostring(t[k]) end
  io.write(table.concat(t, " ", 1, t.n), "\n")
end
local partes = {}
for i = 1, 200000 do partes[#partes + 1] = "item " .. i end
local junto = table.concat(partes, ",")
local pedacos = {}
for p in string.gmatch(junto, "[^,]+") do pedacos[#pedacos + 1] = p end
local vogais = 0
local frase = string.rep("o rato roeu a roupa do rei de roma", 20000)
for k = 1, #frase do
  local c = string.sub(frase, k, k)
  if string.find("aeiou", c, 1, true) then vogais = vogais + 1 end
end
local s = ""
for i = 1, 20000 do s = s .. (i % 10) end
local maiusc = 0
for _, p in ipairs(pedacos) do
  if string.sub(string.upper(p), 1, 6) == "ITEM 1" then maiusc = maiusc + 1 end
end
escreva(#junto, #pedacos, vogais, #s, maiusc)
