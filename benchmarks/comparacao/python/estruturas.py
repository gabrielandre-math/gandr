# Mesmo programa de benchmarks/estruturas.gandr, com as estruturas escritas
# em Python do mesmo jeito que o módulo estruturas do Gandr as escreve:
# pilha e fila sobre um vetor (desenfileirar tira do começo, O(n)), heap
# binário com comparador, árvore AVL recursiva e tabela hash com
# encadeamento que dobra quando a carga passa de 0,75.


class Pilha:
    def __init__(self):
        self.itens = []

    def empilhar(self, x):
        self.itens.append(x)

    def desempilhar(self):
        return self.itens.pop()

    def vazio(self):
        return len(self.itens) == 0


class Fila:
    def __init__(self):
        self.itens = []

    def enfileirar(self, x):
        self.itens.append(x)

    def desenfileirar(self):
        return self.itens.pop(0)


def comparar_natural(a, b):
    return -1 if a < b else (1 if a > b else 0)


class Heap:
    def __init__(self, tipo="mínimo", comparador=None):
        self.itens = []
        self.tipo = tipo
        self.comparador = comparador

    def inserir(self, x):
        self.itens.append(x)
        self.subir(len(self.itens) - 1)

    def remover_topo(self):
        topo = self.itens[0]
        ultimo = self.itens.pop()
        if self.itens:
            self.itens[0] = ultimo
            self.descer(0)
        return topo

    def vazio(self):
        return len(self.itens) == 0

    def vem_antes(self, a, b):
        c = self.comparador(a, b) if self.comparador is not None else comparar_natural(a, b)
        return c < 0 if self.tipo == "mínimo" else c > 0

    def subir(self, posicao):
        i = posicao
        while i > 0:
            pai = (i - 1) // 2
            if not self.vem_antes(self.itens[i], self.itens[pai]):
                break
            self.itens[i], self.itens[pai] = self.itens[pai], self.itens[i]
            i = pai

    def descer(self, posicao):
        i = posicao
        n = len(self.itens)
        while True:
            esquerdo = 2 * i + 1
            direito = 2 * i + 2
            melhor = i
            if esquerdo < n and self.vem_antes(self.itens[esquerdo], self.itens[melhor]):
                melhor = esquerdo
            if direito < n and self.vem_antes(self.itens[direito], self.itens[melhor]):
                melhor = direito
            if melhor == i:
                break
            self.itens[i], self.itens[melhor] = self.itens[melhor], self.itens[i]
            i = melhor


class NoAVL:
    def __init__(self, valor):
        self.valor = valor
        self.esquerda = None
        self.direita = None
        self.altura = 1


class ArvoreAVL:
    def __init__(self):
        self.raiz = None
        self.rotacoes = 0
        self.quantidade = 0

    def inserir(self, x):
        self.raiz = self.inserir_em(self.raiz, x)

    def contem(self, x):
        atual = self.raiz
        while atual is not None:
            if x == atual.valor:
                return True
            atual = atual.esquerda if x < atual.valor else atual.direita
        return False

    def altura_total(self):
        return self.alt(self.raiz)

    def alt(self, n):
        return 0 if n is None else n.altura

    def atualizar(self, no):
        no.altura = 1 + max(self.alt(no.esquerda), self.alt(no.direita))

    def fator(self, no):
        return self.alt(no.esquerda) - self.alt(no.direita)

    def girar_direita(self, y):
        x = y.esquerda
        y.esquerda = x.direita
        x.direita = y
        self.atualizar(y)
        self.atualizar(x)
        self.rotacoes += 1
        return x

    def girar_esquerda(self, x):
        y = x.direita
        x.direita = y.esquerda
        y.esquerda = x
        self.atualizar(x)
        self.atualizar(y)
        self.rotacoes += 1
        return y

    def equilibrar(self, no):
        self.atualizar(no)
        f = self.fator(no)
        if f > 1:
            if self.fator(no.esquerda) < 0:
                no.esquerda = self.girar_esquerda(no.esquerda)
            return self.girar_direita(no)
        if f < -1:
            if self.fator(no.direita) > 0:
                no.direita = self.girar_direita(no.direita)
            return self.girar_esquerda(no)
        return no

    def inserir_em(self, n, x):
        if n is None:
            self.quantidade += 1
            return NoAVL(x)
        if x < n.valor:
            n.esquerda = self.inserir_em(n.esquerda, x)
        elif n.valor < x:
            n.direita = self.inserir_em(n.direita, x)
        else:
            return n
        return self.equilibrar(n)


def espalhar(chave, capacidade):
    h = 0
    for b in str(chave).encode():
        h = (h * 31 + b) % capacidade
    return h


class TabelaHash:
    def __init__(self, capacidade=8):
        self.baldes = [[] for _ in range(capacidade)]
        self.quantidade = 0
        self.colisoes = 0

    def inserir(self, chave, valor):
        balde = self.baldes[espalhar(chave, len(self.baldes))]
        for i, par in enumerate(balde):
            if par[0] == chave:
                balde[i] = (chave, valor)
                return
        if balde:
            self.colisoes += 1
        balde.append((chave, valor))
        self.quantidade += 1
        if self.quantidade / len(self.baldes) > 0.75:
            self.redimensionar(len(self.baldes) * 2)

    def obter(self, chave):
        for par in self.baldes[espalhar(chave, len(self.baldes))]:
            if par[0] == chave:
                return par[1]
        raise KeyError(chave)

    def redimensionar(self, capacidade):
        antigos = self.baldes
        self.baldes = [[] for _ in range(capacidade)]
        for balde in antigos:
            for par in balde:
                self.baldes[espalhar(par[0], capacidade)].append(par)


p = Pilha()
f = Fila()
for i in range(1, 20001):
    p.empilhar(i)
    f.enfileirar(i)
s = 0
while not p.vazio():
    s = s + p.desempilhar() - f.desenfileirar()

h = Heap()
x = 7
for i in range(1, 10001):
    x = (x * 31 + 11) % 100003
    h.inserir(x)
anterior = -1
em_ordem = True
while not h.vazio():
    t = h.remover_topo()
    if t < anterior:
        em_ordem = False
    anterior = t

avl = ArvoreAVL()
for i in range(1, 5001):
    avl.inserir((i * 7919) % 10007)
achados = 0
for i in range(1, 10001):
    if avl.contem(i):
        achados += 1

th = TabelaHash()
for i in range(1, 5001):
    th.inserir(f"k{i}", i)
soma_th = 0
for i in range(1, 5001):
    soma_th = soma_th + th.obter(f"k{i}")

print(s, "verdadeiro" if em_ordem else "falso", avl.altura_total(), achados, soma_th)
