# Mesmo programa de benchmarks/dicionarios.gandr.
quadrados = {}
for i in range(0, 400000):
    quadrados[i] = i * i
soma = 0
for i in range(0, 400000):
    soma = soma + quadrados[i] % 1000
contagem = {}
palavras = ["sol", "mar", "céu", "rio", "lua", "sal", "pão", "chá"]
for i in range(0, 1400000):
    p = palavras[(i * 7 + i // 3) % 8]
    contagem[p] = contagem.get(p, 0) + 1
print(soma, len(quadrados), contagem["sol"], contagem["chá"], "verdadeiro" if "mar" in contagem else "falso")
