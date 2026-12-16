# Mesmo programa de benchmarks/poo_campos.gandr.
class Ponto:
    def __init__(self, x, y):
        self.x = x
        self.y = y


class Particula:
    def __init__(self):
        self.pos = Ponto(0, 0)
        self.vel = Ponto(1, 2)


ps = []
for i in range(1, 101):
    ps.append(Particula())
for passo in range(1, 10001):
    for p in ps:
        p.pos.x = p.pos.x + p.vel.x
        p.pos.y = p.pos.y + p.vel.y
        if p.pos.x > 1000:
            p.pos.x = 0
soma = 0
for p in ps:
    soma = soma + p.pos.x + p.pos.y
print(soma)
