# Mesmo programa de benchmarks/poo_metodos.gandr.
class Forma:
    def __init__(self, nome):
        self.nome = nome

    def area(self):
        return 0.0

    def dobro(self):
        return 2 * self.area()


class Retangulo(Forma):
    def __init__(self, l, a):
        super().__init__("retângulo")
        self.largura = float(l)
        self.altura = float(a)

    def area(self):
        return self.largura * self.altura


class Circulo(Forma):
    def __init__(self, r):
        super().__init__("círculo")
        self.raio = float(r)

    def area(self):
        return 3.0 * self.raio * self.raio


formas = [Retangulo(2, 3), Circulo(1), Retangulo(1, 1), Circulo(2)]
total = 0.0
for i in range(1, 250001):
    for f in formas:
        total = total + f.dobro()
print(total)
