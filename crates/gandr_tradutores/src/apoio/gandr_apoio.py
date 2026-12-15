"""Apoio aos programas traduzidos do Gandr para Python.

Cada função tem o mesmo nome e o mesmo comportamento da biblioteca do Gandr:
`escreva` mostra `verdadeiro` e `falso`, `formatar` usa vírgula decimal,
`leia.inteiro` pergunta de novo quando a pessoa digita outra coisa.

Gerado por `gandr traduzir --para python`. Pode ser copiado junto com o
programa traduzido para qualquer lugar.
"""

import math
import random as _random
import sys
import time as _time
import unicodedata as _unicodedata
from decimal import Decimal as _Decimal

sys.setrecursionlimit(20000)


class _Ausente:
    """Argumento que não foi passado (o parâmetro usa o valor padrão)."""

    def __repr__(self):
        return "AUSENTE"


AUSENTE = _Ausente()


def _p(x, padrao=None):
    """Valor de um parâmetro opcional da biblioteca."""
    return padrao if x is None or x is AUSENTE else x


# ----- objetos ------------------------------------------------------------------------

_proximo_id = 0


class Objeto:
    """Base das classes do programa: numera os objetos e inicia os campos."""

    def __new__(cls, *args, **kwargs):
        global _proximo_id
        obj = super().__new__(cls)
        _proximo_id += 1
        obj._id = _proximo_id
        for k in reversed(cls.__mro__):
            iniciar = k.__dict__.get("_campos")
            if iniciar is not None:
                iniciar(obj)
        return obj

    def __init__(self, *args, **kwargs):
        pass

    def __hash__(self):
        dispersao = getattr(type(self), "dispersão", None)
        if dispersao is not None:
            return hash(dispersao(self))
        return object.__hash__(self)

    # comparações pelo método `comparar` (interface Comparável)
    def __lt__(self, outro):
        if hasattr(self, "comparar"):
            return self.comparar(outro) < 0
        return NotImplemented

    def __gt__(self, outro):
        if hasattr(self, "comparar"):
            return self.comparar(outro) > 0
        return NotImplemented

    def __le__(self, outro):
        if hasattr(self, "comparar"):
            return self.comparar(outro) <= 0
        return NotImplemented

    def __ge__(self, outro):
        if hasattr(self, "comparar"):
            return self.comparar(outro) >= 0
        return NotImplemented

    def __iter__(self):
        it = self.iterador() if hasattr(self, "iterador") else self
        while it.temPróximo():
            yield it.próximo()

    def __str__(self):
        return texto(self)

    __repr__ = __str__


class Comparável(Objeto):
    pass


class Iterador(Objeto):
    pass


class Iterável(Objeto):
    pass


def ordenável(cls):
    """Completa `>`, `<=` e `>=` a partir de `<` (como o Gandr faz)."""
    cls.__gt__ = lambda a, b: b < a
    cls.__le__ = lambda a, b: not (b < a)
    cls.__ge__ = lambda a, b: not (a < b)
    return cls


class Caractere(str):
    """Um caractere do Gandr (diferente de um texto de tamanho 1)."""

    __slots__ = ()

    def __repr__(self):
        return "`" + str.__str__(self) + "`"


class Registro(Objeto):
    """Base dos registros: igualdade e dispersão pelos campos."""

    _nomes = ()

    def _valores_registro(self):
        return tuple(getattr(self, n) for n in self._nomes)

    def __eq__(self, outro):
        return type(self) is type(outro) and self._valores_registro() == outro._valores_registro()

    def __hash__(self):
        return hash((type(self).__name__, self._valores_registro()))

    def com(self, **mudancas):
        valores = {n: getattr(self, n) for n in self._nomes}
        valores.update(mudancas)
        return type(self)(**valores)


class Enumeração(Objeto):
    """Base das enumerações: cada variante é um objeto com `_variante` e `_valores`."""

    _variante = ""
    _valores = ()
    _ordinal = 0

    def __eq__(self, outro):
        return (
            isinstance(outro, Enumeração)
            and type(self) is type(outro)
            and self._variante == outro._variante
            and self._valores == outro._valores
        )

    def __hash__(self):
        return hash((type(self).__name__, self._variante, self._valores))

    def nome(self):
        return self._variante

    def ordinal(self):
        return self._ordinal


def enumeração(cls, variantes):
    """Cria as variantes da enumeração `cls`: [("Círculo", ["raio"]), ("Ponto", [])]."""
    todas = []
    for ordem, (nome, campos) in enumerate(variantes):
        if campos:

            def fabrica(*valores, _nome=nome, _campos=tuple(campos), _ordem=ordem):
                obj = cls.__new__(cls)
                obj._variante = _nome
                obj._ordinal = _ordem
                obj._valores = tuple(valores)
                obj._campos_variante = _campos
                for n, v in zip(_campos, valores):
                    setattr(obj, n, v)
                return obj

            fabrica.__name__ = nome
            setattr(cls, nome, staticmethod(fabrica))
        else:
            obj = cls.__new__(cls)
            obj._variante = nome
            obj._ordinal = ordem
            obj._valores = ()
            obj._campos_variante = ()
            setattr(cls, nome, obj)
            todas.append(obj)
    cls.valores = staticmethod(lambda: list(todas))
    return cls


def é_variante(x, enum, nome):
    return isinstance(x, enum) and x._variante == nome


# ----- erros --------------------------------------------------------------------------


class Erro(Objeto, Exception):
    def __init__(self, mensagem="", causa=None, *resto):
        Exception.__init__(self, mensagem)
        self.mensagem = mensagem
        self.causa = causa
        self.pilha = _pilha()

    def __str__(self):
        return texto(self)


def _pilha():
    """`em função` para cada chamada em andamento, da mais recente à mais antiga."""
    import traceback

    nomes = []
    for quadro in reversed(traceback.extract_stack()[:-2]):
        if quadro.filename.endswith("gandr_apoio.py") or quadro.name.startswith("<"):
            continue
        nomes.append("em " + quadro.name)
    return "\n".join(nomes)


class ErroDeValor(Erro):
    pass


class ErroDeTipo(Erro):
    pass


class ErroDeÍndice(Erro):
    pass


class ErroDeChave(Erro):
    pass


class ErroDeConversão(Erro):
    pass


class ErroAritmético(Erro):
    pass


class ErroDeNulo(Erro):
    pass


class ErroDeArquivo(Erro):
    pass


class ErroDeAsserção(Erro):
    pass


class ErroDeEstouroDePilha(Erro):
    pass


class ErroNãoImplementado(Erro):
    pass


def erro_de(e):
    """O erro do Gandr que corresponde a uma exceção do Python."""
    if isinstance(e, Erro):
        return e
    if isinstance(e, ZeroDivisionError):
        return ErroAritmético("divisão por zero")
    if isinstance(e, IndexError):
        return ErroDeÍndice("posição fora dos limites")
    if isinstance(e, KeyError):
        chave = texto(e.args[0] if e.args else None, True)
        return ErroDeChave(f"a chave {chave} não existe no dicionário")
    if isinstance(e, RecursionError):
        return ErroDeEstouroDePilha("recursão profunda demais")
    if isinstance(e, (AttributeError, TypeError)) and "NoneType" in str(e):
        return ErroDeNulo("o valor é nulo")
    if isinstance(e, TypeError):
        return ErroDeTipo(str(e))
    if isinstance(e, OverflowError):
        return ErroAritmético(str(e))
    if isinstance(e, ValueError):
        return ErroDeValor(str(e))
    return Erro(str(e))


def asserção(cond, mensagem=None):
    if not cond:
        if mensagem is None:
            raise ErroDeAsserção("asserção falhou")
        raise ErroDeAsserção("asserção falhou: " + texto(mensagem))


def desembrulhar(x):
    if x is None:
        raise ErroDeNulo("o valor é nulo")
    return x


def regex(padrao, opcoes=""):
    import re

    flags = 0
    if "i" in opcoes:
        flags |= re.IGNORECASE
    if "m" in opcoes:
        flags |= re.MULTILINE
    if "s" in opcoes:
        flags |= re.DOTALL
    return re.compile(padrao, flags)


def sem_tradução(nome):
    raise ErroNãoImplementado(nome + " não tem tradução para Python")


# ----- texto dos valores --------------------------------------------------------------


def _real(r):
    if math.isnan(r):
        return "NaN"
    if math.isinf(r):
        return "infinito" if r > 0 else "-infinito"
    if r == int(r) and abs(r) < 1e16:
        return f"{r:.1f}"
    d = _Decimal(repr(r))
    s = format(d, "f")
    if "e" in s or "E" in s:
        return s
    if len(s) < 24:
        return s if "." in s else s + ".0"
    sinal, digitos, exp = d.as_tuple()
    ds = "".join(map(str, digitos)).rstrip("0") or "0"
    e10 = len(digitos) + exp - 1
    mant = ds[0] + ("." + ds[1:] if len(ds) > 1 else "")
    return ("-" if sinal else "") + mant + "e" + str(e10)


def _debug(t):
    r = ['"']
    for c in t:
        if c == "\\":
            r.append("\\\\")
        elif c == '"':
            r.append('\\"')
        elif c == "\n":
            r.append("\\n")
        elif c == "\t":
            r.append("\\t")
        elif c == "\r":
            r.append("\\r")
        elif c == "\0":
            r.append("\\0")
        elif ord(c) < 0x20 or ord(c) == 0x7F:
            r.append("\\u{%x}" % ord(c))
        else:
            r.append(c)
    r.append('"')
    return "".join(r)


def _exibir(v, dentro, caminho):
    if v is None or v is AUSENTE:
        return "nulo"
    if v is True:
        return "verdadeiro"
    if v is False:
        return "falso"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, float):
        return _real(v)
    if isinstance(v, Caractere):
        return "`" + str.__str__(v) + "`" if dentro else str.__str__(v)
    if isinstance(v, str):
        return _debug(v) if dentro else v
    if id(v) in caminho:
        if isinstance(v, list):
            return "[...]"
        if isinstance(v, dict):
            return "{...}"
        if isinstance(v, Conjunto):
            return "#{...}"
        if isinstance(v, tuple):
            return "(...)"
        return type(v).__name__ + "(...)"
    caminho = caminho + (id(v),)
    if isinstance(v, list):
        return "[" + ", ".join(_exibir(x, True, caminho) for x in v) + "]"
    if isinstance(v, tuple):
        s = ", ".join(_exibir(x, True, caminho) for x in v)
        return "(" + s + ("," if len(v) == 1 else "") + ")"
    if isinstance(v, dict):
        if not v:
            return "{:}"
        return (
            "{"
            + ", ".join(
                _exibir(k, True, caminho) + ": " + _exibir(x, True, caminho) for k, x in v.items()
            )
            + "}"
        )
    if isinstance(v, Conjunto):
        return "#{" + ", ".join(_exibir(x, True, caminho) for x in v) + "}"
    if isinstance(v, Intervalo):
        passo = f" passo {v.passo}" if v.passo != 1 else ""
        return f"{_exibir(v.início, False, caminho)}..{'=' if v.inclusivo else ''}{_exibir(v.fim, False, caminho)}{passo}"
    if isinstance(v, Objeto):
        f = getattr(v, "paraTexto", None)
        if f is not None and callable(f):
            return f()
        if isinstance(v, Erro):
            m = getattr(v, "mensagem", "")
            nome = type(v).__name__
            return nome + ": " + m if isinstance(m, str) and m else nome
        if isinstance(v, Enumeração):
            if not v._valores:
                return v._variante
            partes = (
                n + ": " + _exibir(x, True, caminho) for n, x in zip(v._campos_variante, v._valores)
            )
            return v._variante + "(" + ", ".join(partes) + ")"
        if isinstance(v, Registro):
            partes = (n + ": " + _exibir(getattr(v, n), True, caminho) for n in v._nomes)
            return type(v).__name__ + "(" + ", ".join(partes) + ")"
        return f"<{type(v).__name__} #{v._id}>"
    if isinstance(v, type):
        return f"<classe {v.__name__}>"
    if callable(v):
        return f"<função {getattr(v, '__name__', 'anônima')}>"
    return str(v)


def texto(v, literal=False):
    return _exibir(v, literal, ())


def _texto_de(t):
    return f"{t:.{0}f}"


def casas(x, n):
    """`${x:.2}`: o número com `n` casas e vírgula decimal."""
    return f"{float(x):.{n}f}".replace(".", ",")


def escreva(*valores, separador=None, fim=None):
    sep = " " if separador is None else separador
    fim = "\n" if fim is None else fim
    sys.stdout.write(sep.join(texto(v) for v in valores) + fim)


# ----- leitura ------------------------------------------------------------------------


def _ler(mensagem):
    if mensagem is not None and mensagem is not AUSENTE:
        sys.stdout.write(texto(mensagem))
        sys.stdout.flush()
    linha = sys.stdin.readline()
    if linha == "":
        raise Erro("a entrada acabou: o programa pediu um valor, mas não há mais nada para ler")
    return linha.rstrip("\n").rstrip("\r")


def _ler_inteiro(t):
    t = t.strip().replace("_", "")
    if t.startswith("+"):
        t = t[1:]
    if not t or not (t.isdigit() or (t[0] == "-" and t[1:].isdigit())):
        return None
    if not t.isascii():
        return None
    return int(t)


def _ler_real(t):
    t = t.strip()
    if not t:
        return None
    if "," in t and "." not in t:
        t = t.replace(",", ".")
    try:
        if t.lower() in ("nan", "inf", "-inf", "infinity", "+inf"):
            return None
        return float(t.replace("_", ""))
    except ValueError:
        return None


def leia(mensagem=None):
    return _ler(mensagem)


def _leia_inteiro(mensagem=None):
    while True:
        linha = _ler(mensagem)
        n = _ler_inteiro(linha)
        if n is not None:
            return n
        sys.stdout.write(f'"{linha.strip()}" não é um número inteiro. Tente de novo.\n')


def _leia_real(mensagem=None):
    while True:
        linha = _ler(mensagem)
        x = _ler_real(linha)
        if x is not None:
            return x
        sys.stdout.write(f'"{linha.strip()}" não é um número. Tente de novo.\n')


def _leia_inteiros(mensagem=None):
    import re

    while True:
        linha = _ler(mensagem)
        partes = [p for p in re.split(r"[\s,;]+", linha) if p]
        valores = [_ler_inteiro(p) for p in partes]
        if all(v is not None for v in valores):
            return valores
        sys.stdout.write("Digite números inteiros separados por espaço. Tente de novo.\n")


def _leia_reais(mensagem=None):
    import re

    while True:
        linha = _ler(mensagem)
        partes = [p for p in re.split(r"[\s;]+", linha) if p]
        valores = [_ler_real(p) for p in partes]
        if all(v is not None for v in valores):
            return valores
        sys.stdout.write("Digite números separados por espaço. Tente de novo.\n")


leia.inteiro = _leia_inteiro
leia.real = _leia_real
leia.inteiros = _leia_inteiros
leia.reais = _leia_reais


# ----- números ------------------------------------------------------------------------


def divint(a, b):
    """`a \\ b` do Gandr: divisão inteira que corta a parte fracionária (rumo ao zero)."""
    if isinstance(a, int) and isinstance(b, int):
        if b == 0:
            raise ErroAritmético("divisão por zero")
        q = abs(a) // abs(b)
        return q if (a >= 0) == (b >= 0) else -q
    if b == 0:
        raise ErroAritmético("divisão por zero")
    return float(math.trunc(a / b))


def resto(a, b):
    """`a % b` do Gandr: o resto tem o sinal de `a` (como em C e em Rust)."""
    if isinstance(a, int) and isinstance(b, int):
        if b == 0:
            raise ErroAritmético("divisão por zero")
        return a - b * divint(a, b)
    if b == 0:
        return math.nan
    return math.fmod(a, b)


def _arredondar_casas(x, c):
    if c is None or c is AUSENTE or c == 0:
        return float(math.floor(abs(x) + 0.5) * (1 if x >= 0 else -1))
    f = 10.0 ** max(-15, min(15, c))
    y = x * f
    y = math.floor(abs(y) + 0.5) * (1 if y >= 0 else -1)
    return y / f


def inteiro(v):
    if isinstance(v, bool):
        return int(v)
    if isinstance(v, int):
        return v
    if isinstance(v, float):
        if math.isnan(v) or math.isinf(v):
            raise ErroDeConversão(f"não dá para converter {_real(v)} em inteiro")
        return int(v)
    if isinstance(v, Caractere):
        if v.isdigit():
            return int(v)
        raise ErroDeConversão(f"o caractere `{v}` não é um dígito")
    if isinstance(v, str):
        n = _ler_inteiro(v)
        if n is None:
            raise ErroDeConversão(f"não dá para converter {_debug(v)} em inteiro")
        return n
    if v is None:
        raise ErroDeNulo("inteiro() de um valor nulo")
    raise ErroDeTipo("inteiro() converte números, textos, caracteres e lógicos")


inteiro.de = lambda t: _ler_inteiro(t) if isinstance(t, str) else None
inteiro.máximo = 9223372036854775807
inteiro.mínimo = -9223372036854775808
longo = inteiro
inteiroGrande = inteiro


def real(v):
    if isinstance(v, bool):
        return float(v)
    if isinstance(v, (int, float)):
        return float(v)
    if isinstance(v, str):
        x = _ler_real(v)
        if x is None:
            raise ErroDeConversão(f"não dá para converter {_debug(v)} em real")
        return x
    if v is None:
        raise ErroDeNulo("real() de um valor nulo")
    raise ErroDeTipo("real() converte números e textos")


real.de = lambda t: _ler_real(t) if isinstance(t, str) else None
número = real


def caractere(codigo):
    return Caractere(chr(codigo))


def lógico(v):
    if isinstance(v, bool):
        return v
    if isinstance(v, (int, float)):
        return v != 0
    if isinstance(v, str):
        t = v.strip().lower()
        if t in ("verdadeiro", "sim", "v", "s", "1", "true"):
            return True
        if t in ("falso", "não", "nao", "n", "f", "0", "false", ""):
            return False
        raise ErroDeConversão(f"não dá para converter {_debug(v)} em lógico")
    return v is not None


def formatar(x, casas=None, largura=None):
    x = float(x)
    if casas is None or casas is AUSENTE:
        s = _real(x).replace(".", ",")
    else:
        s = f"{x:.{max(0, min(20, casas))}f}".replace(".", ",")
    if largura is not None and largura is not AUSENTE and largura > len(s):
        s = " " * (largura - len(s)) + s
    return s


def absoluto(x):
    return abs(x)


def arredondar(x, casas=None):
    return _arredondar_casas(float(x), casas)


def raiz(x):
    if x < 0:
        raise ErroDeValor("raiz de número negativo: " + _real(float(x)))
    return math.sqrt(x)


def potência(base, expoente):
    return float(base) ** float(expoente)


def _chave_ordem(v):
    return _Ordem(v)


class _Ordem:
    """Compara valores como o Gandr (objetos com `comparar` ou `<`)."""

    __slots__ = ("v",)

    def __init__(self, v):
        self.v = v

    def __lt__(self, outro):
        return menor(self.v, outro.v)


def menor(a, b):
    return a < b


def _extremo(valores, chave, maior):
    if len(valores) == 1 and isinstance(valores[0], (list, tuple, Conjunto, Intervalo)):
        valores = list(valores[0])
    if not valores:
        raise ErroDeValor("máximo de um vetor vazio" if maior else "mínimo de um vetor vazio")
    melhor = valores[0]
    k_melhor = chave(melhor) if chave else melhor
    for v in valores[1:]:
        k = chave(v) if chave else v
        if (menor(k_melhor, k) if maior else menor(k, k_melhor)):
            melhor, k_melhor = v, k
    return melhor


def máximo(*valores, chave=None):
    return _extremo(valores, chave, True)


def mínimo(*valores, chave=None):
    return _extremo(valores, chave, False)


def somar(valores):
    total = 0
    for v in valores:
        total = total + v
    return total


# ----- coleções -----------------------------------------------------------------------


class Conjunto:
    """Conjunto que guarda a ordem em que os elementos entraram (como o do Gandr)."""

    def __init__(self, itens=()):
        self._d = dict.fromkeys(itens)

    def __iter__(self):
        return iter(self._d)

    def __len__(self):
        return len(self._d)

    def __contains__(self, x):
        return x in self._d

    def __eq__(self, outro):
        return isinstance(outro, Conjunto) and set(self._d) == set(outro._d)

    __hash__ = None

    def __str__(self):
        return texto(self)

    __repr__ = __str__

    def adicionar(self, x):
        self._d[x] = None


def conjunto(itens=()):
    if itens is None or itens is AUSENTE:
        itens = ()
    return Conjunto(itens)


class Intervalo:
    def __init__(self, início, fim, inclusivo=False, passo=None):
        self.início = início
        self.fim = fim
        self.inclusivo = inclusivo
        self.passo = passo if passo is not None else 1
        if self.passo == 0:
            raise ErroAritmético("passo zero no intervalo")

    def _range(self):
        if self.passo > 0:
            return range(self.início, self.fim + (1 if self.inclusivo else 0), self.passo)
        return range(self.início, self.fim - (1 if self.inclusivo else 0), self.passo)

    def __iter__(self):
        if isinstance(self.início, int) and isinstance(self.fim, int):
            return iter(self._range())
        return iter(_intervalo_geral(self))

    def __len__(self):
        return len(self._range())

    def __contains__(self, x):
        if self.passo == 1 and not isinstance(self.início, int):
            return self.início <= x <= self.fim if self.inclusivo else self.início <= x < self.fim
        return x in self._range()

    def __eq__(self, outro):
        return isinstance(outro, Intervalo) and (self.início, self.fim, self.inclusivo, self.passo) == (
            outro.início,
            outro.fim,
            outro.inclusivo,
            outro.passo,
        )

    __hash__ = None


def _intervalo_geral(iv):
    if isinstance(iv.início, str):
        a, b = ord(iv.início), ord(iv.fim)
        for c in range(a, b + (1 if iv.inclusivo else 0), iv.passo):
            yield Caractere(chr(c))
        return
    x = iv.início
    while (x <= iv.fim if iv.inclusivo else x < iv.fim) if iv.passo > 0 else (
        x >= iv.fim if iv.inclusivo else x > iv.fim
    ):
        yield x
        x = x + iv.passo


def intervalo(início, fim):
    return Intervalo(início, fim, False)


def de_até(início, fim, passo):
    """`para i de a até b passo p` com passo que só se sabe na execução."""
    if passo == 0:
        raise ErroAritmético("passo zero no laço")
    if passo > 0:
        return range(início, fim + 1, passo)
    return range(início, fim - 1, passo)


def caracteres(t):
    return [Caractere(c) for c in t]


def iterar(x):
    if isinstance(x, str) and not isinstance(x, Caractere):
        return caracteres(x)
    return x


def tamanho(v):
    if v is None:
        raise ErroDeNulo("tamanho de um valor nulo")
    return len(v)


def vetor(n, valor=None):
    return [clonar(valor) for _ in range(n)]


def tupla(valores=None):
    return tuple(_p(valores, ()))


def dicionário(pares=None):
    return dict(_p(pares, ()))


def ordenado(valores, chave=None):
    chave = _p(chave)
    if chave is None:
        return sorted(valores, key=_chave_ordem)
    return sorted(valores, key=lambda v: _Ordem(chave(v)))


def _ordenar_com(v, comparador):
    import functools

    if comparador is None or comparador is AUSENTE:
        v.sort(key=_chave_ordem)
    else:
        v.sort(key=functools.cmp_to_key(comparador))
    return v


def ordenar(valores, comparador=None):
    return _ordenar_com(valores, comparador)


def mapear(valores, f):
    return [f(x) for x in valores]


def filtrar(valores, f):
    return [x for x in valores if f(x)]


filtrarPor = filtrar


def reduzir(valores, f, inicial):
    acc = inicial
    for x in valores:
        acc = f(acc, x)
    return acc


def algum(valores, f):
    return any(f(x) for x in valores)


def todos(valores, f):
    return all(f(x) for x in valores)


todosEmCondição = todos


def enumerar(valores):
    return [(i, x) for i, x in enumerate(valores)]


def zipar(a, b):
    return [(x, y) for x, y in zip(a, b)]


def clonar(v, _feitos=None):
    feitos = {} if _feitos is None else _feitos
    if id(v) in feitos:
        return feitos[id(v)]
    if isinstance(v, list):
        r = []
        feitos[id(v)] = r
        r.extend(clonar(x, feitos) for x in v)
        return r
    if isinstance(v, dict):
        r = {}
        feitos[id(v)] = r
        for k, x in v.items():
            r[k] = clonar(x, feitos)
        return r
    if isinstance(v, tuple):
        return tuple(clonar(x, feitos) for x in v)
    if isinstance(v, Conjunto):
        return Conjunto(v)
    return v


def mesmo(a, b):
    return a is b


def igual(a, b, _vistos=None):
    """Igualdade estrutural que termina mesmo com coleções que contêm a si mesmas."""
    if a is b:
        return True
    if isinstance(a, bool) or isinstance(b, bool):
        return type(a) is type(b) and a == b
    if isinstance(a, list) and isinstance(b, list):
        par = (id(a), id(b))
        if _vistos is None:
            _vistos = set()
        if par in _vistos:
            return True
        _vistos.add(par)
        return len(a) == len(b) and all(igual(x, y, _vistos) for x, y in zip(a, b))
    if isinstance(a, dict) and isinstance(b, dict):
        par = (id(a), id(b))
        if _vistos is None:
            _vistos = set()
        if par in _vistos:
            return True
        _vistos.add(par)
        if len(a) != len(b):
            return False
        for k, x in a.items():
            if k not in b or not igual(x, b[k], _vistos):
                return False
        return True
    if type(a) is tuple and type(b) is tuple:
        return len(a) == len(b) and all(igual(x, y, _vistos) for x, y in zip(a, b))
    return a == b


def encontrar(valores, f):
    for x in valores:
        if f(x):
            return x
    return None


primeiroEmCondição = encontrar


def encontrarÍndice(valores, f):
    for i, x in enumerate(valores):
        if f(x):
            return i
    return None


def encontrarÚltimo(valores, f):
    for x in reversed(valores):
        if f(x):
            return x
    return None


def encontrarÚltimoÍndice(valores, f):
    for i in range(len(valores) - 1, -1, -1):
        if f(valores[i]):
            return i
    return None


def paraCada(valores, f):
    for x in valores:
        f(x)


def inverter(valores):
    if isinstance(valores, str):
        return valores[::-1]
    if isinstance(valores, tuple):
        return valores[::-1]
    return list(reversed(valores))


def incluído(valores, item):
    return item in valores


def método(o, nome, *args, **nomeados):
    """Chama o método `nome` da biblioteca escolhido pelo tipo do valor (para `qualquer`)."""
    f = globals().get(tipo_de(o) + "_" + nome)
    if f is not None:
        return f(o, *args, **nomeados)
    if isinstance(o, Objeto) or not callable(globals().get(nome)):
        return getattr(o, nome)(*args, **nomeados)
    return globals()[nome](o, *args, **nomeados)


def tipo_de(v, estatico=None):
    if estatico is not None:
        return estatico
    if v is None:
        return "nulo"
    if isinstance(v, bool):
        return "lógico"
    if isinstance(v, int):
        return "inteiro"
    if isinstance(v, float):
        return "real"
    if isinstance(v, Caractere):
        return "caractere"
    if isinstance(v, str):
        return "texto"
    if isinstance(v, list):
        return "vetor"
    if isinstance(v, dict):
        return "dicionário"
    if isinstance(v, tuple):
        return "tupla"
    if isinstance(v, Conjunto):
        return "conjunto"
    if isinstance(v, Intervalo):
        return "intervalo"
    if isinstance(v, Objeto):
        return type(v).__name__
    if callable(v):
        return "função"
    return type(v).__name__


def é_tipo(v, nome):
    return tipo_de(v) == nome


def é_tupla(v, n):
    return isinstance(v, tuple) and len(v) == n


def memorizar(f):
    import functools

    guardado = {}

    @functools.wraps(f)
    def memorizada(*args):
        try:
            chave = args
            hash(chave)
        except TypeError:
            chave = texto(args)
        if chave not in guardado:
            guardado[chave] = f(*args)
        return guardado[chave]

    return memorizada


# ----- aleatório ----------------------------------------------------------------------


class _Espaço:
    pass


aleatório = _Espaço()
aleatório.inteiro = lambda mínimo, máximo: _random.randint(mínimo, máximo)
aleatório.real = lambda: _random.random()
aleatório.escolher = lambda valores: _random.choice(valores)
aleatório.semente = lambda semente: _random.seed(semente)
aleatório.embaralhar = lambda valores: _random.shuffle(valores)
aleatório.amostra = lambda valores, quantidade: _random.sample(list(valores), quantidade)
aleatórioEntre = aleatório.inteiro


# ----- matemática ---------------------------------------------------------------------


def _fatorial(n):
    if n < 0:
        raise ErroDeValor("fatorial de número negativo")
    return math.factorial(n)


def _é_primo(n):
    if n < 2:
        return False
    if n < 4:
        return True
    if n % 2 == 0 or n % 3 == 0:
        return False
    i = 5
    while i * i <= n:
        if n % i == 0 or n % (i + 2) == 0:
            return False
        i += 6
    return True


def _fibonacci(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def _primos(limite):
    if limite < 2:
        return []
    crivo = [True] * (limite + 1)
    crivo[0] = crivo[1] = False
    for i in range(2, int(limite**0.5) + 1):
        if crivo[i]:
            for j in range(i * i, limite + 1, i):
                crivo[j] = False
    return [i for i, p in enumerate(crivo) if p]


def _bhaskara(a, b, c):
    d = b * b - 4 * a * c
    if d < 0:
        return []
    if d == 0:
        return [-b / (2 * a)]
    r1 = (-b - math.sqrt(d)) / (2 * a)
    r2 = (-b + math.sqrt(d)) / (2 * a)
    return sorted([r1, r2])


matemática = _Espaço()
matemática.pi = math.pi
matemática.e = math.e
matemática.infinito = math.inf
matemática.raiz = raiz
matemática.potência = potência
matemática.seno = math.sin
matemática.cosseno = math.cos
matemática.tangente = math.tan
matemática.arcoSeno = math.asin
matemática.arcoCosseno = math.acos
matemática.arcoTangente = math.atan
matemática.arcoTangente2 = math.atan2
matemática.log = math.log
matemática.log10 = math.log10
matemática.log2 = math.log2
matemática.exp = math.exp
matemática.piso = lambda x: math.floor(x)
matemática.teto = lambda x: math.ceil(x)
matemática.arredondar = arredondar
matemática.absoluto = lambda x: abs(float(x))
matemática.radianos = math.radians
matemática.graus = math.degrees
matemática.mdc = lambda a, b: math.gcd(a, b)
matemática.mmc = lambda a, b: abs(a * b) // math.gcd(a, b) if a and b else 0
matemática.fatorial = _fatorial
matemática.combinação = lambda n, k: math.comb(n, k)
matemática.arranjo = lambda n, k: math.perm(n, k)
matemática.permutação = _fatorial
matemática.fibonacci = _fibonacci
matemática.éPrimo = _é_primo
matemática.primos = _primos
matemática.bhaskara = _bhaskara
matemática.hipotenusa = lambda a, b: math.hypot(a, b)


def _combinações(valores, k):
    import itertools

    return [list(c) for c in itertools.combinations(valores, k)]


def _permutações(valores):
    import itertools

    return [list(c) for c in itertools.permutations(valores)]


matemática.combinações = _combinações
matemática.permutações = _permutações


# ----- tempo e sistema ----------------------------------------------------------------

_inicio = _time.monotonic()
tempo = _Espaço()
tempo.agora = lambda: _time.time()
tempo.milissegundos = lambda: int((_time.monotonic() - _inicio) * 1000)
tempo.dormir = lambda ms: _time.sleep(ms / 1000)

sistema = _Espaço()
sistema.argumentos = lambda: list(sys.argv[1:])
sistema.sair = lambda codigo=0: sys.exit(_p(codigo, 0))
sistema.plataforma = lambda: sys.platform
sistema.escreverErro = lambda *v: sys.stderr.write(" ".join(texto(x) for x in v) + "\n")


# ----- métodos dos tipos da biblioteca (receptor_nome) --------------------------------


def _graf(t):
    """Grafemas aproximados: junta as marcas de acento combinadas à letra anterior."""
    r = []
    for c in t:
        if r and (_unicodedata.combining(c) or c in "‍️" or 0x1F3FB <= ord(c) <= 0x1F3FF):
            r[-1] += c
        elif r and r[-1].endswith("‍"):
            r[-1] += c
        else:
            r.append(c)
    return r


def texto_tamanho(t):
    return len(_graf(t))


def texto_vazio(t):
    return len(t) == 0


def texto_maiúsculo(t):
    return t.upper()


def texto_minúsculo(t):
    return t.lower()


texto_tudoMaiúsculo = texto_maiúsculo
texto_tudoMinúsculo = texto_minúsculo


def texto_aparar(t):
    return t.strip()


def texto_apararInício(t):
    return t.lstrip()


def texto_apararFim(t):
    return t.rstrip()


def texto_dividir(t, separador=None):
    separador = _p(separador)
    if separador is None:
        return t.split()
    if separador == "":
        return _graf(t)
    return t.split(separador)


def texto_inclui(t, parte):
    return parte in t


texto_contém = texto_inclui


def texto_começaCom(t, prefixo):
    return t.startswith(prefixo)


def texto_terminaCom(t, sufixo):
    return t.endswith(sufixo)


def texto_substituir(t, antigo, novo_texto):
    return t.replace(antigo, novo_texto)


def texto_substituirTodos(t, expressão, novo_texto):
    return t.replace(expressão, novo_texto)


def _limites(n, início, fim):
    início = _p(início, 0)
    fim = _p(fim, n)
    if início < 0:
        início += n
    if fim < 0:
        fim += n
    início = max(0, min(n, início))
    fim = max(0, min(n, fim))
    return início, fim


def texto_fatiar(t, início, fim=None):
    g = _graf(t)
    a, b = _limites(len(g), início, fim)
    return "".join(g[a:b])


texto_subtexto = texto_fatiar


def texto_caracteres(t):
    return [Caractere(g) for g in _graf(t)]


def texto_grafemas(t):
    return _graf(t)


def texto_repetir(t, vezes):
    return t * vezes


def texto_inverter(t):
    return "".join(reversed(_graf(t)))


def texto_encontrar(t, parte):
    i = t.find(parte)
    return None if i < 0 else len(_graf(t[:i]))


def texto_encontrarÚltimo(t, parte):
    i = t.rfind(parte)
    return None if i < 0 else len(_graf(t[:i]))


def texto_contar(t, parte):
    return t.count(parte)


def texto_linhas(t):
    return t.splitlines()


def texto_éNúmero(t):
    return _ler_real(t) is not None


def texto_semAcentos(t):
    return "".join(
        c for c in _unicodedata.normalize("NFD", t) if not _unicodedata.combining(c)
    )


def texto_comparar(t, outro):
    return -1 if t < outro else (1 if t > outro else 0)


def texto_concatenar(t, *partes):
    return t + "".join(texto(p) for p in partes)


def texto_partição(t, separador):
    a, s, b = t.partition(separador)
    return (a, s, b)


def texto_centralizar(t, largura, preenchimento=None):
    return t.center(largura, _p(preenchimento, " "))


def texto_preencherEsquerda(t, largura, preenchimento=None):
    p = _p(preenchimento, " ")
    while len(t) < largura:
        t = p + t
    return t


def texto_preencherDireita(t, largura, preenchimento=None):
    p = _p(preenchimento, " ")
    while len(t) < largura:
        t = t + p
    return t


def texto_éLetra(t):
    return len(t) > 0 and t.isalpha()


def texto_éDígito(t):
    return len(t) > 0 and all("0" <= c <= "9" for c in t)


def texto_éEspaço(t):
    return len(t) > 0 and t.isspace()


def caractere_éLetra(c):
    return c.isalpha()


def caractere_éDígito(c):
    return "0" <= c <= "9"


def caractere_éEspaço(c):
    return c.isspace()


def caractere_maiúsculo(c):
    return Caractere(c.upper())


def caractere_minúsculo(c):
    return Caractere(c.lower())


def caractere_código(c):
    return ord(c)


def caractere_comparar(c, outro):
    return texto_comparar(c, outro)


def inteiro_comparar(n, outro):
    return -1 if n < outro else (1 if n > outro else 0)


real_comparar = inteiro_comparar


def inteiro_éPar(n):
    return n % 2 == 0


def inteiro_éÍmpar(n):
    return n % 2 != 0


inteiro_éPrimo = _é_primo


def inteiro_absoluto(n):
    return abs(n)


def inteiro_paraBinário(n):
    return format(n, "b")


def inteiro_paraHexadecimal(n):
    return format(n, "X")


def inteiro_formatar(n, casas=None):
    if casas is None or casas is AUSENTE:
        return str(n)
    return formatar(float(n), casas)


def inteiro_raiz(n):
    return raiz(n)


def inteiro_potência(n, e):
    return n**e


def inteiro_mdc(a, b):
    return math.gcd(a, b)


def inteiro_mmc(a, b):
    return abs(a * b) // math.gcd(a, b) if a and b else 0


def inteiro_limitar(n, mínimo, máximo):
    return max(mínimo, min(máximo, n))


real_limitar = inteiro_limitar


def real_arredondar(x, casas=None):
    return _arredondar_casas(x, casas)


def real_arredondarParaBaixo(x):
    return math.floor(x)


def real_arredondarParaCima(x):
    return math.ceil(x)


def real_truncar(x):
    return math.trunc(x)


def real_absoluto(x):
    return abs(x)


def real_formatar(x, casas=None):
    return formatar(x, casas)


def real_raiz(x):
    return raiz(x)


def real_potência(x, e):
    return x**e


def real_éFinito(x):
    return math.isfinite(x)


def real_éNaN(x):
    return math.isnan(x)


def vetor_tamanho(v):
    return len(v)


def vetor_vazio(v):
    return len(v) == 0


def vetor_adicionar(v, *itens):
    v.extend(itens)
    return v


vetor_empilhar = vetor_adicionar


def vetor_inserir(v, posição, item):
    v.insert(posição, item)


def _checar(v, i):
    if not -len(v) <= i < len(v):
        n = len(v)
        faixa = f"o vetor tem {n} elementos (posições 0 a {n - 1})" if n else "o vetor está vazio"
        raise ErroDeÍndice(f"posição {i} fora dos limites: {faixa}")


def vetor_remover(v, posição):
    _checar(v, posição)
    return v.pop(posição)


def vetor_removerÚltimo(v):
    if not v:
        raise ErroDeÍndice("removerÚltimo de um vetor vazio")
    return v.pop()


def vetor_removerPrimeiro(v):
    if not v:
        raise ErroDeÍndice("removerPrimeiro de um vetor vazio")
    return v.pop(0)


def vetor_inclui(v, item):
    return any(igual(x, item) for x in v)


vetor_contém = vetor_inclui


def vetor_índice(v, item):
    for i, x in enumerate(v):
        if igual(x, item):
            return i
    return None


def vetor_contar(v, item):
    return sum(1 for x in v if igual(x, item))


def vetor_inverter(v):
    return list(reversed(v))


def vetor_ordenar(v, comparador=None):
    _ordenar_com(v, comparador)


def vetor_ordenarPor(v, chave):
    v.sort(key=lambda x: _Ordem(chave(x)))


def vetor_juntar(v, separador=None):
    return _p(separador, ", ").join(texto(x) for x in v)


def vetor_primeiro(v):
    if not v:
        raise ErroDeÍndice("primeiro de um vetor vazio")
    return v[0]


def vetor_último(v):
    if not v:
        raise ErroDeÍndice("último de um vetor vazio")
    return v[-1]


def vetor_copiar(v):
    return list(v)


def vetor_limpar(v):
    v.clear()


def vetor_fatiar(v, início, fim=None):
    a, b = _limites(len(v), início, fim)
    return v[a:b]


def vetor_mapear(v, f):
    return [f(x) for x in v]


def vetor_filtrar(v, f):
    return [x for x in v if f(x)]


vetor_filtrarPor = vetor_filtrar


def vetor_reduzir(v, f, inicial):
    return reduzir(v, f, inicial)


def vetor_somar(v):
    return somar(v)


def vetor_máximo(v):
    return _extremo([v], None, True)


def vetor_mínimo(v):
    return _extremo([v], None, False)


def vetor_média(v):
    if not v:
        raise ErroAritmético("média de um vetor vazio")
    return somar(v) / len(v)


def vetor_enumerar(v):
    return enumerar(v)


def vetor_algum(v, f):
    return any(f(x) for x in v)


def vetor_todos(v, f):
    return all(f(x) for x in v)


def vetor_trocar(v, i, j):
    v[i], v[j] = v[j], v[i]


def vetor_concatenar(v, *outros):
    r = list(v)
    for o in outros:
        r.extend(o)
    return r


def vetor_paraTupla(v):
    return tuple(v)


def vetor_embaralhar(v, semente=None):
    if semente is None or semente is AUSENTE:
        _random.shuffle(v)
    else:
        _random.Random(semente).shuffle(v)


def vetor_buscaBinária(v, item):
    a, b = 0, len(v) - 1
    while a <= b:
        m = (a + b) // 2
        if v[m] == item:
            return m
        if menor(v[m], item):
            a = m + 1
        else:
            b = m - 1
    return None


def vetor_únicos(v):
    r = []
    for x in v:
        if x not in r:
            r.append(x)
    return r


def vetor_agrupar(v, chave):
    d = {}
    for x in v:
        d.setdefault(chave(x), []).append(x)
    return d


def vetor_janelas(v, n):
    return [v[i : i + n] for i in range(len(v) - n + 1)]


def vetor_pedaços(v, n):
    return [v[i : i + n] for i in range(0, len(v), n)]


def vetor_zipar(v, outro):
    return zipar(v, outro)


vetor_encontrar = encontrar
vetor_encontrarÍndice = encontrarÍndice
vetor_encontrarÚltimo = encontrarÚltimo
vetor_encontrarÚltimoÍndice = encontrarÚltimoÍndice
vetor_paraCada = paraCada


def dicionário_tamanho(d):
    return len(d)


def dicionário_vazio(d):
    return len(d) == 0


def dicionário_chaves(d):
    return list(d.keys())


def dicionário_valores(d):
    return list(d.values())


def dicionário_itens(d):
    return list(d.items())


def dicionário_contém(d, chave):
    return chave in d


def dicionário_obter(d, chave, se_ausente=None):
    return d.get(chave, _p(se_ausente))


def dicionário_remover(d, chave):
    if chave in d:
        del d[chave]
        return True
    return False


def dicionário_limpar(d):
    d.clear()


def dicionário_mesclar(d, outro):
    r = dict(d)
    r.update(outro)
    return r


dicionário_concatenar = dicionário_mesclar


def dicionário_definirSeAusente(d, chave, valor):
    return d.setdefault(chave, valor)


def dicionário_contar(d, valor):
    return sum(1 for x in d.values() if x == valor)


def tupla_tamanho(t):
    return len(t)


def tupla_paraVetor(t):
    return list(t)


def tupla_paraTexto(t):
    return texto(t)


def intervalo_paraVetor(iv):
    return list(iv)


def intervalo_tamanho(iv):
    return len(iv)


def conjunto_tamanho(c):
    return len(c)


def conjunto_vazio(c):
    return len(c) == 0


def conjunto_adicionar(c, item):
    c.adicionar(item)


def conjunto_remover(c, item):
    if item in c._d:
        del c._d[item]
        return True
    return False


def conjunto_contém(c, item):
    return item in c


def conjunto_união(c, outro):
    return Conjunto(list(c) + list(outro))


def conjunto_interseção(c, outro):
    return Conjunto(x for x in c if x in outro)


def conjunto_diferença(c, outro):
    return Conjunto(x for x in c if x not in outro)


def conjunto_diferençaSimétrica(c, outro):
    return Conjunto([x for x in c if x not in outro] + [x for x in outro if x not in c])


def conjunto_éSubconjunto(c, outro):
    return all(x in outro for x in c)


def conjunto_paraVetor(c):
    return list(c)


def conjunto_limpar(c):
    c._d.clear()
