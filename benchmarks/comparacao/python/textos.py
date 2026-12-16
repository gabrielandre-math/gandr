# Mesmo programa de benchmarks/textos.gandr.
partes = []
for i in range(1, 200001):
    partes.append(f"item {i}")
junto = ",".join(partes)
pedacos = junto.split(",")
vogais = 0
for c in "o rato roeu a roupa do rei de roma" * 20000:
    if c in "aeiou":
        vogais += 1
s = ""
for i in range(1, 20001):
    s = s + f"{i % 10}"
maiusc = 0
for p in pedacos:
    if p.upper().startswith("ITEM 1"):
        maiusc += 1
print(len(junto), len(pedacos), vogais, len(s), maiusc)
