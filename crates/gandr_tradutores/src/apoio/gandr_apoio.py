"""Apoio aos programas traduzidos do Gandr para Python.

Cada função tem o mesmo nome e o mesmo comportamento da biblioteca do Gandr:
`escreva` mostra `verdadeiro` e `falso`, `formatar` usa vírgula decimal,
`leia.inteiro` pergunta de novo quando a pessoa digita outra coisa.

Gerado por `gandr traduzir --para python`. Pode ser copiado junto com o
programa traduzido para qualquer lugar.
"""

import math
import random as _random
import re as _re
import sys
import time as _time
import unicodedata as _unicodedata
from decimal import Decimal as _Decimal


def _niveis_de_chamada():
    """Quantas chamadas cabem, uma dentro da outra.

    Até o Python 3.10 cada chamada gasta a pilha do sistema, e passar do fim dela
    derruba o interpretador em vez de dar o erro que o programa pode pegar. No
    Linux a pilha pode crescer; no macOS e no Windows o limite é que diminui.
    """
    if sys.version_info >= (3, 11):
        return 20000
    if sys.platform == "win32":
        return 1000
    if sys.platform.startswith("linux"):
        import resource

        pilha = 64 * 1024 * 1024
        atual, maximo = resource.getrlimit(resource.RLIMIT_STACK)
        if atual != resource.RLIM_INFINITY and atual < pilha:
            if maximo != resource.RLIM_INFINITY and maximo < pilha:
                return 3000
            resource.setrlimit(resource.RLIMIT_STACK, (pilha, maximo))
        return 20000
    return 3000


sys.setrecursionlimit(_niveis_de_chamada())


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

    def __init_subclass__(cls, **kwargs):
        super().__init_subclass__(**kwargs)
        igual = cls.__dict__.get("__eq__")
        if igual is not None:
            # o `operador ==` só vale entre dois objetos
            cls.__eq__ = lambda a, b: isinstance(b, Objeto) and igual(a, b)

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
        dispersao = getattr(type(self), "dispersao", None)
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
        while it.temProximo():
            yield it.proximo()

    def __str__(self):
        return texto(self)

    __repr__ = __str__


class Comparavel(Objeto):
    pass


class Iterador(Objeto):
    pass


class Iteravel(Objeto):
    pass


_FIM = object()


class Gerador(Iterador, Iteravel):
    """O que uma função com `produzir` devolve: percorre com `para cada` ou
    com `temPróximo()` e `próximo()`, como na máquina do Gandr."""

    def __init__(self, passos):
        self._passos = passos
        self._espiado = _FIM

    def temProximo(self):
        if self._espiado is _FIM:
            self._espiado = next(self._passos, _FIM)
        return self._espiado is not _FIM

    def proximo(self):
        if not self.temProximo():
            raise Erro("o gerador já entregou todos os itens")
        v, self._espiado = self._espiado, _FIM
        return v

    def iterador(self):
        return self

    def __iter__(self):
        while self.temProximo():
            yield self.proximo()


def gerador(f):
    """`@gandr.gerador`: a função com `produzir` passa a devolver um `Gerador`."""
    import functools

    @functools.wraps(f)
    def novo(*args, **kwargs):
        return Gerador(f(*args, **kwargs))

    return novo


def ordenavel(cls):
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


class Enumeracao(Objeto):
    """Base das enumerações: cada variante é um objeto com `_variante` e `_valores`."""

    _variante = ""
    _valores = ()
    _ordinal = 0

    def __eq__(self, outro):
        return (
            isinstance(outro, Enumeracao)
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


def enumeracao(cls, variantes):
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


def e_variante(x, enum, nome):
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


class ErroDeIndice(Erro):
    pass


class ErroDeChave(Erro):
    pass


class ErroDeConversao(Erro):
    pass


class ErroAritmetico(Erro):
    pass


class ErroDeNulo(Erro):
    pass


class ErroDeArquivo(Erro):
    pass


class ErroDeAssercao(Erro):
    pass


class ErroDeEstouroDePilha(Erro):
    pass


class ErroNaoImplementado(Erro):
    pass


def erro_de(e):
    """O erro do Gandr que corresponde a uma exceção do Python."""
    if isinstance(e, Erro):
        return e
    if isinstance(e, ZeroDivisionError):
        return ErroAritmetico("divisão por zero")
    if isinstance(e, IndexError):
        return ErroDeIndice("posição fora dos limites")
    if isinstance(e, KeyError):
        chave = texto(e.args[0] if e.args else None, True)
        return ErroDeChave(f"a chave {chave} não existe no dicionário")
    if isinstance(e, RecursionError):
        return ErroDeEstouroDePilha("recursão profunda demais")
    if isinstance(e, TypeError) and "' not supported between instances of '" in str(e):
        a, b = (_TIPOS_PYTHON.get(t, "objeto") for t in str(e).split("'")[3:6:2])
        return ErroDeTipo(f"não dá para comparar {a} com {b}")
    if isinstance(e, TypeError):
        m = _re.match(r"unsupported operand type\(s\) for ([^\s:=]+)=?(?: or pow\(\))?: '(.+)' and '(.+)'", str(e))
        if m:
            a, b = (_TIPOS_PYTHON.get(t, "objeto") for t in m.groups()[1:])
            return ErroDeTipo(f"o operador `{m[1]}` não funciona entre {a} e {b}")
        m = _re.match(r"can only concatenate (\w+) \(not \"(.+)\"\) to", str(e))
        if m:
            a, b = (_TIPOS_PYTHON.get(t, "objeto") for t in m.groups())
            return ErroDeTipo(f"o operador `+` não funciona entre {a} e {b}")
        m = _re.match(r"bad operand type for unary (.): '(.+)'", str(e))
        if m:
            t = _TIPOS_PYTHON.get(m[2])
            if m[1] == "~":
                return ErroDeTipo(f"`~` precisa de inteiro, mas recebeu {t or 'objeto'}")
            if t is None:
                return ErroDeTipo(f"a classe {m[2]} não define `operador -` (unário)")
            return ErroDeTipo(f"não dá para negar {t}")
    if isinstance(e, (AttributeError, TypeError)) and "NoneType" in str(e):
        return ErroDeNulo("o valor é nulo")
    if isinstance(e, TypeError):
        for nome, tipo in (("list", "vetor"), ("dict", "dicionário"), ("Conjunto", "conjunto")):
            if f"unhashable type: '{nome}'" in str(e):
                return ErroDeTipo(f"{tipo} não pode ser chave de dicionário ({_SO_FIXOS})")
        for padrao, mensagem in _ERROS_DE_TIPO:
            m = _re.match(padrao, str(e))
            if m:
                return ErroDeTipo(mensagem.format(*(_TIPOS_PYTHON.get(t, t) for t in m.groups())))
        return ErroDeTipo(str(e))
    if isinstance(e, AttributeError):
        m = _re.match(r"(?:type object )?'(.+?)'(?: object)? has no attribute '(.+)'", str(e))
        if m:
            return Erro(f"{_TIPOS_PYTHON.get(m[1], m[1])} não tem o membro `{m[2]}`")
    if isinstance(e, OverflowError):
        return ErroAritmetico(str(e))
    if isinstance(e, ValueError):
        return ErroDeValor(str(e))
    return Erro(str(e))


_ERROS_DE_TIPO = (
    (r"'(.+)' object is not callable", "{} não é uma função"),
    (r"(?:\w+\.)*(\w+)\(\) missing \d+ required positional arguments?: (.+)", "`{}`: falta o argumento {}"),
    (
        r"(?:\w+\.)*(\w+)\(\) takes (?:from \d+ to )?(\d+) positional arguments? but (\d+) (?:was|were) given",
        "`{}` recebe {} argumento(s), mas recebeu {}",
    ),
    (r"cannot unpack non-iterable (.+) object", "esperava tupla, mas recebeu {}"),
    (r"'(.+)' object cannot be interpreted as an integer", "esperava inteiro, mas recebeu {}"),
    (r"'in <string>' requires string as left operand, not (.+)", "não dá para procurar {} dentro de texto"),
    (r"'str' object does not support item assignment", "textos não podem ser alterados por posição"),
    (r"'(.+)' object does not support item assignment", "não dá para guardar com [ ] em {}"),
    (r"slice indices must be integers", "os limites da fatia precisam ser inteiros"),
    (r"'(.+)' object is not iterable", "não dá para percorrer {} com `para cada`"),
    (r"'(.+)' object is not subscriptable", "não dá para acessar {} com um índice"),
)
_SO_FIXOS = "só valores que não mudam: números, textos, tuplas, registros"
_TIPOS_PYTHON = {
    "int": "inteiro",
    "float": "real",
    "bool": "lógico",
    "str": "texto",
    "Caractere": "caractere",
    "list": "vetor",
    "dict": "dicionário",
    "tuple": "tupla",
    "Conjunto": "conjunto",
    "NoneType": "nulo",
    "function": "função",
    "builtin_function_or_method": "função",
    "method": "função",
    "type": "classe",
    "Intervalo": "intervalo",
    "Regex": "regex",
}


def _errado(o_que, v):
    return ErroDeTipo(f"{o_que}, mas recebeu {tipo_de(v)}")


def assercao(cond, mensagem=None):
    if not cond:
        if mensagem is None:
            raise ErroDeAssercao("asserção falhou")
        raise ErroDeAssercao("asserção falhou: " + texto(mensagem))


def desembrulhar(x):
    if x is None:
        raise ErroDeNulo("o valor é nulo")
    return x


class Tarefa:
    """`tarefa f(x)`: a tradução roda a função na hora e guarda o resultado."""

    def __init__(self, valor):
        self.valor = valor


def tarefa(f):
    return Tarefa(f())


def aguardar(t):
    return t.valor


class Regex:
    """O valor regex do Gandr: guarda o padrão e as opções como foram escritos."""

    def __init__(self, padrao, opcoes=""):
        import re

        opcoes = _p(opcoes, "")
        for c in opcoes:
            if c not in "ims":
                raise Erro(f"expressão regular inválida: opção desconhecida `{c}`: as opções são i, m e s")
        self.padrao = padrao
        self.opcoes = "".join(c for c in "ims" if c in opcoes)
        flags = 0
        if "i" in opcoes:
            flags |= re.IGNORECASE
        if "m" in opcoes:
            flags |= re.MULTILINE
        if "s" in opcoes:
            flags |= re.DOTALL
        try:
            self.re = re.compile(_padrao_python(padrao, "m" in opcoes), flags)
        except re.error as e:
            raise Erro(f"expressão regular inválida: {e}")
        self.nomes = list(self.re.groupindex.keys())

    def __eq__(self, outro):
        return isinstance(outro, Regex) and (self.padrao, self.opcoes) == (outro.padrao, outro.opcoes)

    __hash__ = None

    def __str__(self):
        return "r/" + self.padrao.replace("/", "\\/") + "/" + self.opcoes


def _padrao_python(p, multilinha):
    """Traduz a sintaxe de regex do Gandr para o módulo re do Python."""
    r = []
    i = 0
    na_classe = False
    while i < len(p):
        c = p[i]
        if c == "\\" and i + 1 < len(p):
            d = p[i + 1]
            if d == "k" and p[i + 2 : i + 3] == "<":
                f = p.index(">", i)
                r.append("(?P=" + p[i + 3 : f] + ")")
                i = f + 1
                continue
            r.append(c + d)
            i += 2
            continue
        if na_classe:
            if c == "]":
                na_classe = False
        elif c == "[":
            na_classe = True
            if p[i + 1 : i + 2] == "]":
                r.append("[]")
                i += 2
                continue
        elif c == "(" and p[i + 1 : i + 3] == "?<" and p[i + 3 : i + 4] not in ("=", "!"):
            r.append("(?P<")
            i += 3
            continue
        elif c == "$" and not multilinha:
            r.append("\\Z")
            i += 1
            continue
        r.append(c)
        i += 1
    return "".join(r)


class Correspondencia:
    def __init__(self, re_, m, alvo):
        self._m = m
        self._nomes = re_.re.groupindex
        g = _graf(alvo) if not alvo.isascii() else None
        if g is None:
            self._ini, self._fim = m.start(), m.end()
        else:
            # posições em grafemas
            pos = []
            k = 0
            for idx, x in enumerate(g):
                for _ in x:
                    pos.append(idx)
                    k += 1
            pos.append(len(g))
            self._ini, self._fim = pos[m.start()], pos[m.end()]

    def __str__(self):
        return f"<correspondência {_debug(self._m.group(0))} em {self._ini}..{self._fim}>"


def regex(padrao, opcoes=""):
    return Regex(padrao, opcoes)


def _como_regex(x):
    if isinstance(x, Regex):
        return x
    if not isinstance(x, str):
        raise _errado("esperava uma expressão regular (regex) ou um texto com o padrão", x)
    return Regex(str(x))


def regex_corresponde(r, alvo):
    return r.re.fullmatch(alvo) is not None


def regex_buscar(r, alvo):
    m = r.re.search(alvo)
    return Correspondencia(r, m, alvo) if m else None


def regex_buscarTodos(r, alvo):
    return [Correspondencia(r, m, alvo) for m in r.re.finditer(alvo)]


def _expandir(r, m, modelo):
    s = []
    i = 0
    n = r.re.groups
    while i < len(modelo):
        c = modelo[i]
        if c == "$" and i + 1 < len(modelo):
            d = modelo[i + 1]
            if d == "$":
                s.append("$")
                i += 2
                continue
            if d.isdigit() and d.isascii():
                j = i + 1
                k = 0
                while j < len(modelo) and modelo[j].isdigit() and modelo[j].isascii() and k * 10 + int(modelo[j]) <= n:
                    k = k * 10 + int(modelo[j])
                    j += 1
                if j == i + 1:
                    raise Erro(f"expressão regular inválida: ${d} se refere a um grupo que não existe")
                s.append(m.group(k) or "")
                i = j
                continue
            if d in "{<":
                fecha = "}" if d == "{" else ">"
                f = modelo.find(fecha, i + 2)
                if f >= 0:
                    nome = modelo[i + 2 : f]
                    if nome.isdigit() and int(nome) <= n:
                        g = int(nome)
                    elif nome in r.re.groupindex:
                        g = r.re.groupindex[nome]
                    else:
                        raise Erro(
                            f"expressão regular inválida: não existe grupo chamado `{nome}` para ${d}{nome}{fecha}"
                        )
                    s.append(m.group(g) or "")
                    i = f + 1
                    continue
        s.append(c)
        i += 1
    return "".join(s)


def regex_substituirTodos(r, alvo, novo_texto):
    if isinstance(novo_texto, str):
        return r.re.sub(lambda m: _expandir(r, m, novo_texto), alvo)
    if callable(novo_texto):
        return r.re.sub(lambda m: texto(novo_texto(m.group(0))), alvo)
    raise _errado("o substituto precisa ser um texto ou uma função", novo_texto)


def regex_dividir(r, alvo):
    partes = []
    ultimo = 0
    for m in r.re.finditer(alvo):
        if m.start() == m.end() and (m.start() == 0 or m.start() == len(alvo)):
            continue
        partes.append(alvo[ultimo : m.start()])
        ultimo = m.end()
    partes.append(alvo[ultimo:])
    return partes


def regex_padrao(r):
    return r.padrao


def regex_opcoes(r):
    return r.opcoes


def regex_nomes(r):
    return list(r.nomes)


def correspondencia_texto(m):
    return m._m.group(0)


def correspondencia_inicio(m):
    return m._ini


def correspondencia_fim(m):
    return m._fim


def correspondencia_grupo(m, qual=None):
    if qual is None or qual is AUSENTE:
        return m._m.group(0)
    if isinstance(qual, str):
        if qual not in m._nomes:
            raise ErroDeChave(f"não existe grupo chamado {_debug(qual)}")
        return m._m.group(qual)
    if isinstance(qual, bool) or not isinstance(qual, int):
        raise _errado("o grupo é escolhido por número ou por nome", qual)
    n = m._m.re.groups
    if not 0 <= qual <= n:
        raise ErroDeIndice(f"a expressão tem {n} grupo{'' if n == 1 else 's'}; o grupo {qual} não existe")
    return m._m.group(qual)


def correspondencia_grupos(m):
    return list(m._m.groups())


def correspondencia_nomeados(m):
    return dict(m._m.groupdict())


def texto_corresponde(t, expressao):
    return regex_corresponde(_como_regex(expressao), t)


def texto_buscar(t, expressao):
    return regex_buscar(_como_regex(expressao), t)


def texto_buscarTodos(t, expressao):
    return [m.group(0) for m in _como_regex(expressao).re.finditer(t)]


def sem_traducao(nome):
    raise ErroNaoImplementado(nome + " não tem tradução para Python")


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
        return type(v).__qualname__ + "(...)"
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
        return f"{_exibir(v.inicio, False, caminho)}..{'=' if v.inclusivo else ''}{_exibir(v.fim, False, caminho)}{passo}"
    if isinstance(v, Objeto):
        f = getattr(v, "paraTexto", None)
        if f is not None and callable(f):
            return f()
        if isinstance(v, Erro):
            m = getattr(v, "mensagem", "")
            nome = type(v).__qualname__
            return nome + ": " + m if isinstance(m, str) and m else nome
        if isinstance(v, Enumeracao):
            if not v._valores:
                return v._variante
            partes = (
                n + ": " + _exibir(x, True, caminho) for n, x in zip(v._campos_variante, v._valores)
            )
            return v._variante + "(" + ", ".join(partes) + ")"
        if isinstance(v, Registro):
            partes = (n + ": " + _exibir(getattr(v, n), True, caminho) for n in v._nomes)
            return type(v).__qualname__ + "(" + ", ".join(partes) + ")"
        return f"<{type(v).__qualname__} #{v._id}>"
    if isinstance(v, type):
        return f"<classe {v.__qualname__}>"
    if callable(v):
        return f"<função {getattr(v, '__name__', 'anonima')}>"
    return str(v)


def texto(v, literal=False):
    return _exibir(v, literal, ())


def _texto_de(t):
    return f"{t:.{0}f}"


def _no_meio(x, n):
    """Se `x` cai no meio entre dois números de `n` casas, como 6.25 com uma.

    Valem 15 algarismos, como nas planilhas: a média de 2.3 e 2.4 é
    2.3499999999999996 na base 2, e 2.35 na conta do papel."""
    d = _Decimal(f"{x:.14e}")
    if d.adjusted() + n + 1 > 14:
        d = _Decimal(repr(x))
    d = d.normalize().as_tuple()
    return d.exponent == -n - 1 and d.digits[-1] == 5


def _fixo(x, n):
    """`x` com `n` casas e ponto. O 5 sobe, como na conta do papel: 6.25 dá 6.3."""
    if not math.isfinite(x):
        return _real(x)
    if _no_meio(x, n):
        x += math.copysign(0.5 / 10.0**n, x)
    return f"{x:.{n}f}"


def casas(x, n):
    """`${x:.2}`: o número com `n` casas e vírgula decimal."""
    return _fixo(float(x), n).replace(".", ",")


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


def div(a, b):
    """`a / b` do Gandr: como em C# e Java, entre dois inteiros é a divisão inteira (rumo ao zero)."""
    if isinstance(a, int) and isinstance(b, int) and not isinstance(a, bool) and not isinstance(b, bool):
        return divint(a, b)
    if isinstance(b, (int, float)) and b == 0:
        raise ErroAritmetico("divisão por zero")
    return a / b


def divint(a, b):
    """`a \\ b` do Gandr: divisão inteira que corta a parte fracionária (rumo ao zero)."""
    if isinstance(a, int) and isinstance(b, int):
        if b == 0:
            raise ErroAritmetico("divisão por zero")
        q = abs(a) // abs(b)
        return q if (a >= 0) == (b >= 0) else -q
    if b == 0:
        raise ErroAritmetico("divisão por zero")
    return float(math.trunc(a / b))


def resto(a, b):
    """`a % b` do Gandr: o resto tem o sinal de `a` (como em C e em Rust)."""
    if isinstance(a, Objeto):
        return a % b
    if isinstance(a, int) and isinstance(b, int):
        if b == 0:
            raise ErroAritmetico("divisão por zero")
        return a - b * divint(a, b)
    _numeros_ou_erro("%", a, b)
    if b == 0:
        raise ErroAritmetico("divisão por zero")
    return math.fmod(a, b)


def _numeros_ou_erro(op, a, b):
    for v in (a, b):
        if isinstance(v, bool) or not isinstance(v, (int, float)):
            raise ErroDeTipo(f"o operador `{op}` não funciona entre {nome_tipo(a)} e {nome_tipo(b)}")


def desl_esq(a, b):
    """`a << b` do Gandr: de 0 a 63 casas."""
    return a << _casas(a, b)


def desl_dir(a, b):
    """`a >> b` do Gandr: de 0 a 63 casas."""
    return a >> _casas(a, b)


def _casas(a, b):
    if isinstance(a, int) and isinstance(b, int) and not 0 <= b <= 63:
        raise ErroAritmetico(f"não dá para deslocar {b} casas: o inteiro tem 64 bits")
    return b


def _arredondar_casas(x, c):
    c = 0 if c is None or c is AUSENTE else max(-15, min(15, c))
    if not math.isfinite(x):
        return x
    if c >= 0:
        return float(_fixo(x, c))
    f = 10.0**c
    y = x * f
    y = math.floor(abs(y) + 0.5) * (1 if y >= 0 else -1)
    return y / f


def _para_inteiro(x, o_que):
    """O real `x`, já sem a parte fracionária, como inteiro de 64 bits."""
    if not math.isfinite(x) or not -(2.0**63) <= x < 2.0**63:
        raise ErroDeConversao(f"{o_que}: {_real(float(x))} não cabe num inteiro")
    return int(x)


def _cortado(x):
    """`x` sem a parte fracionária, ainda como real (infinito continua infinito)."""
    return float(math.trunc(x)) if math.isfinite(x) else x


def _piso(x):
    return float(math.floor(x)) if math.isfinite(x) else x


def _teto(x):
    return float(math.ceil(x)) if math.isfinite(x) else x


def inteiro(v):
    if isinstance(v, bool):
        return int(v)
    if isinstance(v, int):
        return v
    if isinstance(v, float):
        return _para_inteiro(_cortado(v), "inteiro()")
    if isinstance(v, Caractere):
        if v.isdigit():
            return int(v)
        raise ErroDeConversao(f"o caractere `{v}` não é um dígito")
    if isinstance(v, str):
        n = _ler_inteiro(v)
        if n is None:
            raise ErroDeConversao(f"não dá para converter {_debug(v)} em inteiro")
        return n
    if v is None:
        raise ErroDeNulo("inteiro() de um valor nulo")
    raise _errado("inteiro() converte números, textos, caracteres e lógicos", v)


inteiro.de = lambda t: _ler_inteiro(t) if isinstance(t, str) else None
inteiro.maximo = 9223372036854775807
inteiro.minimo = -9223372036854775808
longo = inteiro
inteiroGrande = inteiro

# Tipos com tamanho do C# (int, short, byte...): a faixa de cada um e a
# conferência antes de guardar, como a máquina do Gandr (erro E3026).
_FAIXAS = {
    "int": (-2147483648, 2147483647),
    "short": (-32768, 32767),
    "byte": (0, 255),
    "sbyte": (-128, 127),
    "ushort": (0, 65535),
    "uint": (0, 4294967295),
}
_FLOAT_MAXIMO = 3.4028234663852886e38


def confere_faixa(tipo, v, profundidade=0):
    if v is None:
        return v
    if profundidade > 0:
        if isinstance(v, list):
            for x in v:
                confere_faixa(tipo, x, profundidade - 1)
        return v
    if tipo == "float":
        if isinstance(v, float) and math.isfinite(v) and abs(v) > _FLOAT_MAXIMO:
            raise ErroAritmetico(f"estouro: {_real(v)} não cabe em float (até cerca de 3.4e38)")
        return v
    f = _FAIXAS.get(tipo)
    if f is None or isinstance(v, bool) or not isinstance(v, int):
        return v
    if v < f[0] or v > f[1]:
        raise ErroAritmetico(f"estouro: {v} não cabe em {tipo} ({f[0]} a {f[1]})")
    return v


def com_tamanho(tipo, v):
    return confere_faixa(tipo, real(v) if tipo in ("float", "double") else inteiro(v))


def real(v):
    if isinstance(v, bool):
        raise _errado("real() converte números e textos", v)
    if isinstance(v, (int, float)):
        return float(v)
    if isinstance(v, str) and not isinstance(v, Caractere):
        x = _ler_real(v)
        if x is None:
            raise ErroDeConversao(f"não dá para converter {_debug(v)} em real")
        return x
    if v is None:
        raise ErroDeNulo("real() de um valor nulo")
    raise _errado("real() converte números e textos", v)


real.de = lambda t: _ler_real(t) if isinstance(t, str) else None
numero = real


def caractere(codigo):
    if not 0 <= codigo <= 0x10FFFF or 0xD800 <= codigo <= 0xDFFF:
        raise ErroDeConversao(f"{codigo} não é um código de caractere válido")
    return Caractere(chr(codigo))


def logico(v):
    if isinstance(v, bool):
        return v
    if isinstance(v, int):
        return v != 0
    if isinstance(v, str) and not isinstance(v, Caractere):
        t = _sem_acentos(v.strip()).lower()
        if t in ("verdadeiro", "sim", "v"):
            return True
        if t in ("falso", "nao", "f"):
            return False
        raise ErroDeConversao(f"não dá para converter {_debug(v)} em lógico")
    if v is None:
        raise ErroDeNulo("lógico() de um valor nulo")
    raise _errado("lógico() converte lógicos, inteiros e textos", v)


def _sem_acentos(t):
    return "".join(c for c in _unicodedata.normalize("NFD", t) if _unicodedata.category(c) != "Mn")


def formatar(x, casas=None, largura=None):
    x = float(x)
    if casas is None or casas is AUSENTE:
        s = _real(x).replace(".", ",")
    else:
        s = _fixo(x, max(0, min(20, casas))).replace(".", ",")
    if largura is not None and largura is not AUSENTE and largura > len(s):
        s = " " * (largura - len(s)) + s
    return s


def absoluto(x):
    return abs(x)


def arredondar(x, casas=None):
    return _arredondar_casas(float(x), casas)


def raiz(x):
    if x < 0:
        raise ErroAritmetico("raiz de número negativo: " + _real(float(x)))
    return math.sqrt(x)


def potencia(base, expoente):
    """`base` elevada a `expoente`, em reais (o que não existe é NaN)."""
    x, y = float(base), float(expoente)
    impar = math.isfinite(y) and y % 2 == 1
    try:
        return math.pow(x, y)
    except OverflowError:
        return -math.inf if x < 0 and impar else math.inf
    except ValueError:
        if x == 0:
            return math.copysign(math.inf, x) if impar else math.inf
        return math.nan


def pot(base, expoente):
    """`base ** expoente` do Gandr: entre inteiros, o expoente não pode ser negativo."""
    if isinstance(base, int) and isinstance(expoente, int):
        if expoente < 0:
            raise ErroAritmetico("expoente negativo em potência de inteiros")
        return base**expoente
    if isinstance(base, (int, float)) and isinstance(expoente, (int, float)):
        return potencia(base, expoente)
    return base**expoente


def _chave_ordem(v):
    return _Ordem(v)


class _Ordem:
    """Compara valores como o Gandr (objetos com `comparar` ou `<`)."""

    __slots__ = ("v",)

    def __init__(self, v):
        self.v = v

    def __lt__(self, outro):
        return menor(self.v, outro.v, nome=tipo_de)


def menor(a, b, trocados=False, nome=None):
    """`a < b`, só entre valores que o Gandr compara."""
    try:
        if _comparaveis(a, b):
            return a < b
    except TypeError:
        pass
    if trocados:
        a, b = b, a
    nome = nome or nome_tipo
    raise ErroDeTipo(f"não dá para comparar {nome(a)} com {nome(b)}")


def _comparaveis(a, b):
    """O Python aceita o que o Gandr recusa: dois vetores, lógico com número, caractere com texto."""
    if isinstance(a, tuple) and isinstance(b, tuple):
        return all(_comparaveis(x, y) for x, y in zip(a, b))
    return not isinstance(a, list) and all(
        isinstance(a, t) == isinstance(b, t) for t in (bool, Caractere)
    )


def _extremo(valores, chave, maior):
    if len(valores) == 1 and isinstance(valores[0], list):
        valores = valores[0]
    if not valores:
        raise Erro(("maximo" if maior else "minimo") + ": a coleção está vazia")
    melhor = valores[0]
    k_melhor = chave(melhor) if chave else melhor
    for v in valores[1:]:
        k = chave(v) if chave else v
        if (menor(k_melhor, k, True, tipo_de) if maior else menor(k, k_melhor, nome=tipo_de)):
            melhor, k_melhor = v, k
    return melhor


def maximo(*valores, chave=None):
    return _extremo(valores, chave, True)


def minimo(*valores, chave=None):
    return _extremo(valores, chave, False)


def como_real(x):
    """O inteiro vira real; o resto (o nulo, por exemplo) fica como está."""
    return float(x) if type(x) is int else x


def com_reais(f, quais, resto=None):
    """A função `f`, que recebe em real os argumentos das posições `quais` (e de `resto` em diante)."""
    def nova(*args):
        return f(*(como_real(x) if i in quais or resto is not None and i >= resto else x
                   for i, x in enumerate(args)))
    return nova


def chamar(f, *args):
    """Chama um valor que pode ser uma classe: o inteiro que vai para um parâmetro real vira real."""
    quais = getattr(f, "_reais", ())
    return f(*(como_real(x) if i in quais else x for i, x in enumerate(args)))


def _vetor(v):
    if not isinstance(v, list):
        raise ErroDeTipo(f"esperava vetor, mas recebeu {nome_tipo(v)}")
    return v


def somar(valores, total=0):
    for v in _vetor(valores):
        total = total + v
    return total


# ----- coleções -----------------------------------------------------------------------


class Conjunto:
    """Conjunto que guarda a ordem em que os elementos entraram (como o do Gandr)."""

    def __init__(self, itens=()):
        self._d = {}
        for x in itens:
            self.adicionar(x)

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
        if isinstance(x, (float, list, dict, Conjunto)):
            raise ErroDeTipo(f"{tipo_de(x)} não pode entrar num conjunto ({_SO_FIXOS})")
        self._d[x] = None


def conjunto(itens=()):
    if itens is None or itens is AUSENTE:
        itens = ()
    return Conjunto(itens)


def _eh_inteiro(x):
    return isinstance(x, int) and not isinstance(x, bool)


class Intervalo:
    def __init__(self, inicio, fim, inclusivo=False, passo=None):
        limites = [inicio, fim] if passo is None else [inicio, fim, passo]
        if not all(_eh_inteiro(x) for x in limites):
            *antes, ultimo = [nome_tipo(x) for x in limites]
            com = "" if passo is None else " com passo"
            raise ErroDeTipo(f"intervalos{com} são de inteiros, não de {', '.join(antes)} e {ultimo}")
        self.inicio = inicio
        self.fim = fim
        self.inclusivo = inclusivo
        self.passo = passo if passo is not None else 1
        if self.passo == 0:
            raise ErroAritmetico("passo zero no intervalo")

    def _range(self):
        if self.passo > 0:
            return range(self.inicio, self.fim + (1 if self.inclusivo else 0), self.passo)
        return range(self.inicio, self.fim - (1 if self.inclusivo else 0), self.passo)

    def __iter__(self):
        return iter(self._range())

    def __len__(self):
        return len(self._range())

    def __contains__(self, x):
        return _eh_inteiro(x) and x in self._range()

    def __eq__(self, outro):
        return isinstance(outro, Intervalo) and (self.inicio, self.fim, self.inclusivo, self.passo) == (
            outro.inicio,
            outro.fim,
            outro.inclusivo,
            outro.passo,
        )

    __hash__ = None


def intervalo(inicio, fim):
    return Intervalo(inicio, fim, False)


def de_ate(inicio, fim, passo):
    """`para i de a até b passo p` com passo que só se sabe na execução."""
    for x, parte in ((inicio, "início"), (fim, "fim"), (passo, "passo")):
        if not _eh_inteiro(x):
            raise ErroDeTipo(f"o {parte} do `para` precisa ser inteiro, mas é {nome_tipo(x)}")
    if passo == 0:
        raise ErroAritmetico("o passo do `para` é zero")
    if passo > 0:
        return range(inicio, fim + 1, passo)
    return range(inicio, fim - 1, passo)


def _letra(g):
    """Um grafema: caractere se for um escalar só, texto se juntar vários."""
    return Caractere(g) if len(g) == 1 else g


def caracteres(t):
    if t.isascii() and "\r\n" not in t:
        return [Caractere(c) for c in t]
    return [_letra(g) for g in _graf(t)]


def car_em(t, i):
    """`t[i]` contando grafemas."""
    g = t if t.isascii() and "\r\n" not in t else _graf(t)
    if i < 0 or i >= len(g):
        raise _fora(i, len(g), "texto")
    return _letra(g[i])


def indice(o, i):
    """`o[i]` com a mesma conferência de limites do Gandr."""
    if o is None:
        raise ErroDeNulo("acesso com [ ] num valor nulo")
    if isinstance(o, str):
        return car_em(o, i)
    if isinstance(o, (list, tuple)):
        if not isinstance(i, int) or isinstance(i, bool) or i < 0 or i >= len(o):
            raise _fora(i, len(o), "tupla" if isinstance(o, tuple) else "vetor")
        return o[i]
    return o[i]


def definirIndice(o, i, v):
    """`o[i] = v` com a mesma conferência de limites do Gandr."""
    if o is None:
        raise ErroDeNulo("acesso com [ ] num valor nulo")
    if isinstance(o, list) and (not isinstance(i, int) or isinstance(i, bool) or i < 0 or i >= len(o)):
        raise _fora(i, len(o), "vetor")
    o[i] = v


def iterar(x):
    """O que `para cada` percorre num valor sem tipo no programa (num dicionário, as chaves)."""
    if isinstance(x, str) and not isinstance(x, Caractere):
        return caracteres(x)
    if isinstance(x, (str, type)) or not hasattr(type(x), "__iter__"):
        raise ErroDeTipo(f"não dá para percorrer {nome_tipo(x)} com `para cada`")
    # o laço percorre o que havia no começo, mesmo que o corpo mude a coleção
    return list(x) if isinstance(x, (dict, Conjunto)) else x


def iterar_pares(x):
    """`para cada (k, v) em x`: num dicionário, os pares."""
    return list(x.items()) if isinstance(x, dict) else iterar(x)


def tamanho(v):
    if v is None:
        raise ErroDeNulo("tamanho de um valor nulo")
    if isinstance(v, str):
        return len(_graf(v))
    if not hasattr(type(v), "__len__"):
        raise ErroDeTipo(f"tamanho mede textos e coleções, mas recebeu {nome_tipo(v)}")
    return len(v)


def vetor(n, valor=None):
    if not _eh_inteiro(n):
        raise ErroDeTipo(f"esperava inteiro, mas recebeu {nome_tipo(n)}")
    if n < 0:
        raise ErroAritmetico(f"tamanho negativo para vetor: {n}")
    return [clonar(valor) for _ in range(n)]


def tupla(valores=None):
    return tuple(_p(valores, ()))


def dicionario(pares=None):
    return dict(_p(pares, ()))


def ordenado(valores, chave=None):
    chave = _p(chave)
    _vetor(valores)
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


todosEmCondicao = todos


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


primeiroEmCondicao = encontrar


def encontrarIndice(valores, f):
    for i, x in enumerate(valores):
        if f(x):
            return i
    return None


def encontrarUltimo(valores, f):
    for x in reversed(valores):
        if f(x):
            return x
    return None


def encontrarUltimoIndice(valores, f):
    for i in range(len(valores) - 1, -1, -1):
        if f(valores[i]):
            return i
    return None


def paraCada(valores, f):
    for x in valores:
        f(x)


def inverter(valores):
    if isinstance(valores, str):
        return "".join(reversed(_graf(valores)))
    if isinstance(valores, tuple):
        return valores[::-1]
    if not isinstance(valores, list):
        raise _errado("inverter recebe um vetor ou um texto", valores)
    return list(reversed(valores))


def incluido(valores, item):
    return item in valores


def metodo(o, nome, *args, **nomeados):
    """Chama o método `nome` da biblioteca escolhido pelo tipo do valor (para `qualquer`)."""
    f = globals().get(texto_semAcentos(tipo_de(o)) + "_" + texto_semAcentos(nome))
    if f is not None:
        return f(o, *args, **nomeados)
    if not isinstance(o, Objeto) and callable(globals().get(nome)):
        return globals()[nome](o, *args, **nomeados)
    if o is None:
        raise ErroDeNulo(f"o valor é nulo; não dá para chamar `{nome}`")
    if not callable(getattr(o, nome, None)):
        raise ErroDeTipo(f"{nome_tipo(o)} não tem o método `{nome}`")
    return getattr(o, nome)(*args, **nomeados)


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
    if isinstance(v, Regex):
        return "regex"
    if isinstance(v, Correspondencia):
        return "correspondência"
    if isinstance(v, Objeto):
        return type(v).__qualname__
    if callable(v):
        return "função"
    return type(v).__name__


def nome_tipo(v):
    """O nome do tipo nas mensagens das contas e das comparações."""
    if isinstance(v, Objeto):
        return "objeto"
    return "classe" if isinstance(v, type) else tipo_de(v)


def e_tipo(v, nome):
    return tipo_de(v) == nome


def e_tupla(v, n):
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


class _Espaco:
    pass


def _sortear(minimo, maximo):
    if minimo > maximo:
        raise ErroAritmetico(f"sorteio entre {minimo} e {maximo}: o mínimo é maior que o máximo")
    return _random.randint(minimo, maximo)


def _escolher(valores):
    if not valores:
        raise _vazia("aleatorio.escolher")
    return _random.choice(valores)


def _amostra(valores, quantidade):
    if not 0 <= quantidade <= len(valores):
        raise ErroAritmetico(f"amostra de {quantidade} elementos de um vetor com {len(valores)}")
    return _random.sample(list(valores), quantidade)


aleatorio = _Espaco()
aleatorio.inteiro = _sortear
aleatorio.real = lambda: _random.random()
aleatorio.escolher = _escolher
aleatorio.semente = lambda semente: _random.seed(semente)
aleatorio.embaralhar = lambda valores: _random.shuffle(valores)
aleatorio.amostra = _amostra
aleatorioEntre = aleatorio.inteiro


# ----- matemática ---------------------------------------------------------------------


def _fatorial(n):
    if n < 0:
        raise ErroAritmetico("fatorial de número negativo")
    return math.factorial(n)


def _e_primo(n):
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
    if n < 0:
        raise ErroAritmetico(f"fibonacci({n}): a posição não pode ser negativa")
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def _combinacao(n, k):
    if n < 0 or k < 0:
        raise ErroAritmetico(f"combinação({n}, {k}): os números não podem ser negativos")
    return math.comb(n, k)


def _arranjo(n, k):
    if n < 0 or k < 0:
        raise ErroAritmetico(f"arranjo({n}, {k}): os números não podem ser negativos")
    return math.perm(n, k)


def _primos(limite):
    if limite > 10_000_000:
        raise ErroAritmetico(f"primos até {limite}: o limite é 10.000.000")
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
    a, b, c = float(a), float(b), float(c)
    if a == 0:
        raise ErroAritmetico("bhaskara com a = 0: a equação não é do segundo grau")
    d = b * b - 4 * a * c
    if d < 0:
        return []
    if d == 0:
        return [-b / (2 * a) + 0.0]
    r1 = (-b - math.sqrt(d)) / (2 * a)
    r2 = (-b + math.sqrt(d)) / (2 * a)
    return sorted([r1, r2])


def _existe(x, o_que):
    if x != x:
        raise ErroDeConversao(f"{o_que}: o resultado não é um número")
    return x


def _conta(f, x):
    """`f(x)` sem exceção do Python: fora do domínio é NaN, grande demais é infinito."""
    try:
        return f(float(x))
    except ValueError:
        return math.nan
    except OverflowError:
        return math.inf


def _raiz_matematica(x):
    if x < 0:
        raise ErroDeConversao(f"raiz de número negativo ({_real(float(x))})")
    return math.sqrt(x)


def _logaritmo(f, nome):
    return lambda x: -math.inf if x == 0 else _existe(_conta(f, x), nome)


matematica = _Espaco()
matematica.pi = math.pi
matematica.e = math.e
matematica.infinito = math.inf
matematica.raiz = _raiz_matematica
matematica.potencia = lambda a, b: _existe(potencia(a, b), "potencia")
matematica.seno = lambda x: _conta(math.sin, x)
matematica.cosseno = lambda x: _conta(math.cos, x)
matematica.tangente = lambda x: _conta(math.tan, x)
matematica.arcoSeno = lambda x: _existe(_conta(math.asin, x), "arcoSeno")
matematica.arcoCosseno = lambda x: _existe(_conta(math.acos, x), "arcoCosseno")
matematica.arcoTangente = math.atan
matematica.arcoTangente2 = math.atan2
matematica.log = _logaritmo(math.log, "log")
matematica.log10 = _logaritmo(math.log10, "log10")
matematica.log2 = _logaritmo(math.log2, "log2")
matematica.exp = lambda x: _conta(math.exp, x)
matematica.piso = lambda x: _para_inteiro(_piso(x), "piso")
matematica.teto = lambda x: _para_inteiro(_teto(x), "teto")
matematica.arredondar = arredondar
matematica.absoluto = lambda x: abs(float(x))
matematica.radianos = math.radians
matematica.graus = math.degrees
matematica.mdc = lambda a, b: math.gcd(a, b)
matematica.mmc = lambda a, b: abs(a * b) // math.gcd(a, b) if a and b else 0
matematica.fatorial = _fatorial
matematica.combinacao = _combinacao
matematica.arranjo = _arranjo
matematica.permutacao = lambda n: _arranjo(n, n)
matematica.fibonacci = _fibonacci
matematica.ePrimo = _e_primo
matematica.primos = _primos
matematica.bhaskara = _bhaskara
matematica.hipotenusa = lambda a, b: math.hypot(a, b)


def _combinacoes(valores, k):
    import itertools

    if k < 0:
        raise ErroAritmetico(f"combinações de {k} elementos: o tamanho não pode ser negativo")
    total = math.comb(len(valores), k)
    if total > 1_000_000:
        raise ErroAritmetico(f"seriam {total} combinações; o limite é 1000000")
    return [list(c) for c in itertools.combinations(valores, k)]


def _permutacoes(valores):
    import itertools

    if len(valores) > 9:
        raise ErroAritmetico(
            f"um vetor com {len(valores)} elementos tem permutações demais para listar (o limite é 9 elementos)"
        )
    return [list(c) for c in itertools.permutations(valores)]


matematica.combinacoes = _combinacoes
matematica.permutacoes = _permutacoes


# ----- tempo e sistema ----------------------------------------------------------------

_inicio = _time.monotonic()
tempo = _Espaco()
tempo.agora = lambda: _time.time()
tempo.milissegundos = lambda: int((_time.monotonic() - _inicio) * 1000)
tempo.dormir = lambda ms: _time.sleep(ms / 1000)

sistema = _Espaco()
sistema.argumentos = lambda: list(sys.argv[1:])
sistema.sair = lambda codigo=0: sys.exit(_p(codigo, 0))
sistema.plataforma = lambda: sys.platform
sistema.escreverErro = lambda *v: sys.stderr.write(" ".join(texto(x) for x in v) + "\n")


# ----- métodos dos tipos da biblioteca (receptor_nome) --------------------------------


def _graf(t):
    """Grafemas aproximados: marcas combinadas, junções (ZWJ), tons de pele,
    bandeiras (pares de indicadores regionais) e o par \\r\\n ficam juntos."""
    r = []
    for c in t:
        o = ord(c)
        if r:
            ant = r[-1]
            u = ord(ant[-1])
            if (
                (c == "\n" and ant == "\r")
                or _unicodedata.category(c) in ("Mn", "Me", "Mc")
                or o in (0x200D, 0xFE0E, 0xFE0F)
                or 0x1F3FB <= o <= 0x1F3FF
                or 0xE0020 <= o <= 0xE007F
                or u == 0x200D
                or (
                    0x1F1E6 <= o <= 0x1F1FF
                    and 0x1F1E6 <= u <= 0x1F1FF
                    and sum(1 for x in ant if 0x1F1E6 <= ord(x) <= 0x1F1FF) % 2 == 1
                )
            ):
                r[-1] += c
                continue
        r.append(c)
    return r


def texto_tamanho(t):
    return len(_graf(t))


def texto_vazio(t):
    return len(t) == 0


def texto_maiusculo(t):
    return t.upper()


def texto_minusculo(t):
    return t.lower()


texto_tudoMaiusculo = texto_maiusculo
texto_tudoMinusculo = texto_minusculo


def texto_aparar(t):
    return t.strip()


def texto_apararInicio(t):
    return t.lstrip()


def texto_apararFim(t):
    return t.rstrip()


def texto_dividir(t, separador=None):
    separador = _p(separador)
    if separador is None:
        return t.split()
    if isinstance(separador, Regex):
        return regex_dividir(separador, t)
    if separador == "":
        return _graf(t)
    return t.split(separador)


def texto_inclui(t, parte):
    return parte in t


texto_contem = texto_inclui


def texto_comecaCom(t, prefixo):
    return t.startswith(prefixo)


def texto_terminaCom(t, sufixo):
    return t.endswith(sufixo)


def texto_substituir(t, antigo, novo_texto):
    if antigo == "":
        raise ErroAritmetico("substituir: o texto a procurar está vazio")
    return t.replace(antigo, novo_texto)


def texto_substituirTodos(t, expressao, novo_texto):
    if isinstance(expressao, Regex):
        return regex_substituirTodos(expressao, t, novo_texto)
    if expressao == "":
        raise ErroAritmetico("substituirTodos: o texto a procurar está vazio")
    if isinstance(novo_texto, str):
        return t.replace(expressao, novo_texto)
    import re

    return re.sub(re.escape(expressao), lambda m: texto(novo_texto(m.group(0))), t)


def _limites(n, inicio, fim):
    inicio = _p(inicio, 0)
    fim = _p(fim, n)
    if inicio < 0:
        inicio += n
    if fim < 0:
        fim += n
    inicio = max(0, min(n, inicio))
    fim = max(0, min(n, fim))
    return inicio, fim


def texto_fatiar(t, inicio, fim=None):
    g = _graf(t)
    a, b = _limites(len(g), inicio, fim)
    return "".join(g[a:b])


texto_subtexto = texto_fatiar


def texto_caracteres(t):
    return caracteres(t)


def texto_grafemas(t):
    return _graf(t)


def texto_repetir(t, vezes):
    if not _eh_inteiro(vezes):
        raise ErroDeTipo(f"esperava inteiro, mas recebeu {nome_tipo(vezes)}")
    if vezes < 0:
        raise ErroAritmetico(f"repetir um número negativo de vezes: {vezes}")
    if len(t.encode("utf-8", "surrogatepass")) * vezes > 100_000_000:
        raise ErroAritmetico("o texto repetido ficaria grande demais")
    return t * vezes


def texto_inverter(t):
    return "".join(reversed(_graf(t)))


def texto_encontrar(t, parte):
    i = t.find(parte)
    return None if i < 0 else len(_graf(t[:i]))


def texto_encontrarUltimo(t, parte):
    i = t.rfind(parte)
    return None if i < 0 else len(_graf(t[:i]))


def texto_contar(t, parte):
    if parte == "":
        raise ErroAritmetico("contar: o texto a procurar está vazio")
    return t.count(parte)


def texto_linhas(t):
    return t.splitlines()


def texto_eNumero(t):
    return _ler_real(t) is not None


def texto_semAcentos(t):
    return "".join(
        c for c in _unicodedata.normalize("NFD", t) if not _unicodedata.combining(c)
    )


def texto_comparar(t, outro):
    return -1 if t < outro else (1 if t > outro else 0)


def texto_concatenar(t, *partes):
    return t + "".join(texto(p) for p in partes)


def texto_particao(t, separador):
    if separador == "":
        raise ErroAritmetico("partição: o separador está vazio")
    a, s, b = t.partition(separador)
    return (a, s, b) if s else (a, "", "")


def _preencher(t, largura, preenchimento, esquerda, direita):
    p = _p(preenchimento, " ")
    if len(_graf(p)) != 1:
        raise ErroAritmetico(
            f"o preenchimento precisa ser um caractere só, mas {_debug(p)} tem {len(_graf(p))}"
        )
    falta = largura - len(_graf(t))
    if falta <= 0:
        return t
    if largura > 10_000_000:
        raise ErroAritmetico("largura grande demais")
    antes = falta // 2 if esquerda and direita else falta if esquerda else 0
    return p * antes + t + p * (falta - antes)


def texto_centralizar(t, largura, preenchimento=None):
    return _preencher(t, largura, preenchimento, True, True)


def texto_preencherEsquerda(t, largura, preenchimento=None):
    return _preencher(t, largura, preenchimento, True, False)


def texto_preencherDireita(t, largura, preenchimento=None):
    return _preencher(t, largura, preenchimento, False, True)


def texto_eLetra(t):
    return len(t) > 0 and t.isalpha()


def texto_eDigito(t):
    return len(t) > 0 and all("0" <= c <= "9" for c in t)


def texto_eEspaco(t):
    return len(t) > 0 and t.isspace()


def caractere_eLetra(c):
    return c.isalpha()


def caractere_eDigito(c):
    return "0" <= c <= "9"


def caractere_eEspaco(c):
    return c.isspace()


def caractere_maiusculo(c):
    return Caractere(c.upper())


def caractere_minusculo(c):
    return Caractere(c.lower())


def caractere_codigo(c):
    return ord(c)


def caractere_comparar(c, outro):
    return texto_comparar(c, outro)


def inteiro_comparar(n, outro):
    return -1 if n < outro else (1 if n > outro else 0)


real_comparar = inteiro_comparar


def inteiro_ePar(n):
    return n % 2 == 0


def inteiro_eImpar(n):
    return n % 2 != 0


inteiro_ePrimo = _e_primo


def inteiro_absoluto(n):
    return abs(n)


def inteiro_paraBinario(n):
    return format(n, "b")


def inteiro_paraHexadecimal(n):
    return format(n, "X")


def inteiro_formatar(n, casas=None):
    if casas is None or casas is AUSENTE:
        return str(n)
    return formatar(float(n), casas)


def inteiro_raiz(n):
    return raiz(n)


def inteiro_potencia(n, e):
    if e < 0:
        raise ErroAritmetico(f"expoente negativo em potência de inteiros: {n}.potencia({e})")
    return n**e


def inteiro_mdc(a, b):
    return math.gcd(a, b)


def inteiro_mmc(a, b):
    return abs(a * b) // math.gcd(a, b) if a and b else 0


def inteiro_limitar(n, minimo, maximo):
    if not minimo <= maximo:
        raise ErroAritmetico(
            f"limitar({texto(minimo)}, {texto(maximo)}): o mínimo é maior que o máximo"
        )
    return max(minimo, min(maximo, n))


real_limitar = inteiro_limitar


def real_arredondar(x, casas=None):
    return _arredondar_casas(x, casas)


def real_arredondarParaBaixo(x):
    return _para_inteiro(_piso(x), "arredondarParaBaixo")


def real_arredondarParaCima(x):
    return _para_inteiro(_teto(x), "arredondarParaCima")


def real_truncar(x):
    return _para_inteiro(_cortado(x), "truncar")


def real_absoluto(x):
    return abs(x)


def real_formatar(x, casas=None):
    return formatar(x, casas)


def real_raiz(x):
    return raiz(x)


def real_potencia(x, e):
    return potencia(x, e)


def real_eFinito(x):
    return math.isfinite(x)


def real_eNaN(x):
    return math.isnan(x)


def vetor_tamanho(v):
    return len(v)


def vetor_vazio(v):
    return len(v) == 0


def vetor_adicionar(v, *itens):
    v.extend(itens)
    return v


vetor_empilhar = vetor_adicionar


def vetor_inserir(v, posicao, item):
    if not 0 <= posicao <= len(v):
        raise ErroDeIndice(
            f"posição {posicao} inválida para inserir: o vetor tem {len(v)} elementos (posições 0 a {len(v)})"
        )
    v.insert(posicao, item)


def _fora(i, n, oque):
    if not _eh_inteiro(i):
        return ErroDeTipo(f"não dá para acessar {oque} com um índice {nome_tipo(i)}")
    if n == 0:
        faixa = f"o {oque} está vazio"
    else:
        faixa = f"o {oque} tem {n} elemento{'' if n == 1 else 's'} (posições 0 a {n - 1})"
    return ErroDeIndice(f"posição {i} fora dos limites: {faixa}")


def _checar(v, i):
    if not 0 <= i < len(v):
        raise _fora(i, len(v), "vetor")


def vetor_remover(v, posicao):
    if not 0 <= posicao < len(v):
        raise ErroDeIndice(f"posição {posicao} fora dos limites: o vetor tem {len(v)} elementos")
    return v.pop(posicao)


def vetor_removerUltimo(v):
    if not v:
        raise _vazia("removerUltimo")
    return v.pop()


def vetor_removerPrimeiro(v):
    if not v:
        raise _vazia("removerPrimeiro")
    return v.pop(0)


def vetor_inclui(v, item):
    return any(igual(x, item) for x in v)


vetor_contem = vetor_inclui


def vetor_indice(v, item):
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


def _vazia(o_que):
    return Erro(o_que + ": a coleção está vazia")


def vetor_primeiro(v):
    if not v:
        raise _vazia("primeiro")
    return v[0]


def vetor_ultimo(v):
    if not v:
        raise _vazia("ultimo")
    return v[-1]


def vetor_copiar(v):
    return list(v)


def vetor_limpar(v):
    v.clear()


def vetor_fatiar(v, inicio, fim=None):
    a, b = _limites(len(v), inicio, fim)
    return v[a:b]


def vetor_mapear(v, f):
    return [f(x) for x in v]


def vetor_filtrar(v, f):
    return [x for x in v if f(x)]


vetor_filtrarPor = vetor_filtrar


def vetor_reduzir(v, f, inicial):
    return reduzir(v, f, inicial)


def vetor_somar(v, total=0):
    return somar(v, total)


def vetor_maximo(v):
    return _extremo([v], None, True)


def vetor_minimo(v):
    return _extremo([v], None, False)


def vetor_media(v):
    if not v:
        raise _vazia("media")
    return somar(v) / len(v)


def vetor_enumerar(v):
    return enumerar(v)


def vetor_algum(v, f):
    return any(f(x) for x in v)


def vetor_todos(v, f):
    return all(f(x) for x in v)


def vetor_trocar(v, i, j):
    _checar(v, i)
    _checar(v, j)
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


def vetor_buscaBinaria(v, item):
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


def vetor_unicos(v):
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


def vetor_agruparPor(v, chave):
    return vetor_agrupar(v, chave)


def vetor_distintos(v):
    return vetor_unicos(v)


def vetor_distintosPor(v, chave):
    r, vistos = [], []
    for x in v:
        k = chave(x)
        if k not in vistos:
            vistos.append(k)
            r.append(x)
    return r


def vetor_uniao(v, outro):
    return vetor_unicos(list(v) + list(outro))


def vetor_intersecao(v, outro):
    return vetor_unicos([x for x in v if x in outro])


def vetor_exceto(v, outro):
    return vetor_unicos([x for x in v if x not in outro])


def vetor_ordenadoPor(v, chave):
    return sorted(v, key=lambda x: _Ordem(chave(x)))


def vetor_ordenadoPorDecrescente(v, chave):
    return sorted(v, key=lambda x: _Ordem(chave(x)), reverse=True)


def _quantidade(n, nome):
    if n < 0:
        raise ErroAritmetico(f"{nome}: a quantidade não pode ser negativa, mas é {n}")
    return n


def vetor_pegar(v, n):
    return v[: _quantidade(n, "pegar")]


def vetor_pular(v, n):
    return v[_quantidade(n, "pular") :]


def _prefixo(v, f):
    n = 0
    while n < len(v) and f(v[n]):
        n += 1
    return n


def vetor_pegarEnquanto(v, f):
    return v[: _prefixo(v, f)]


def vetor_pularEnquanto(v, f):
    return v[_prefixo(v, f) :]


def vetor_maximoPor(v, chave):
    return _extremo([v], chave, True)


def vetor_minimoPor(v, chave):
    return _extremo([v], chave, False)


def vetor_contarQuando(v, f):
    return sum(1 for x in v if f(x))


def vetor_achatar(v):
    r = []
    for x in v:
        if isinstance(x, list):
            r.extend(x)
        else:
            r.append(x)
    return r


def vetor_mapearEAchatar(v, f):
    r = []
    for x in v:
        y = f(x)
        if not isinstance(y, list):
            raise ErroDeTipo("mapearEAchatar: a função precisa devolver um vetor, mas recebeu " + tipo_de(y))
        r.extend(y)
    return r


def vetor_paraDicionario(v, chave, valor=None):
    d = {}
    for x in v:
        k = chave(x)
        if k in d:
            raise ErroAritmetico(f"paraDicionário: a chave `{texto(k)}` aparece mais de uma vez")
        d[k] = valor(x) if valor else x
    return d


def _positivo(n, o_que):
    if n <= 0:
        raise ErroAritmetico(f"{o_que} precisa ser maior que zero, mas é {n}")
    return n


def vetor_janelas(v, n):
    _positivo(n, "o tamanho da janela")
    return [v[i : i + n] for i in range(len(v) - n + 1)]


def vetor_pedacos(v, n):
    _positivo(n, "o tamanho do pedaço")
    return [v[i : i + n] for i in range(0, len(v), n)]


def vetor_zipar(v, outro):
    return zipar(v, outro)


vetor_encontrar = encontrar
vetor_encontrarIndice = encontrarIndice
vetor_encontrarUltimo = encontrarUltimo
vetor_encontrarUltimoIndice = encontrarUltimoIndice
vetor_paraCada = paraCada


def dicionario_tamanho(d):
    return len(d)


def dicionario_vazio(d):
    return len(d) == 0


def dicionario_chaves(d):
    return list(d.keys())


def dicionario_valores(d):
    return list(d.values())


def dicionario_itens(d):
    return list(d.items())


def dicionario_contem(d, chave):
    return chave in d


def dicionario_obter(d, chave, se_ausente=None):
    return d.get(chave, _p(se_ausente))


def dicionario_remover(d, chave):
    if chave in d:
        del d[chave]
        return True
    return False


def dicionario_limpar(d):
    d.clear()


def dicionario_mesclar(d, outro):
    r = dict(d)
    r.update(outro)
    return r


dicionario_concatenar = dicionario_mesclar


def dicionario_definirSeAusente(d, chave, valor):
    return d.setdefault(chave, valor)


def dicionario_contar(d, valor):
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


def conjunto_contem(c, item):
    return item in c


def conjunto_uniao(c, outro):
    return Conjunto(list(c) + list(outro))


def conjunto_intersecao(c, outro):
    return Conjunto(x for x in c if x in outro)


def conjunto_diferenca(c, outro):
    return Conjunto(x for x in c if x not in outro)


def conjunto_diferencaSimetrica(c, outro):
    return Conjunto([x for x in c if x not in outro] + [x for x in outro if x not in c])


def conjunto_eSubconjunto(c, outro):
    return all(x in outro for x in c)


def conjunto_paraVetor(c):
    return list(c)


def conjunto_limpar(c):
    c._d.clear()


# ----- mais métodos de números, texto e vetor ------------------------------------------


def inteiro_arredondar(n, casas=None):
    if casas is None or casas is AUSENTE or casas >= 0:
        return n
    f = 10 ** min(-casas, 18)
    r = n + (f // 2 if n >= 0 else -(f // 2))
    q = abs(r) // f * f
    return q if r >= 0 else -q


def inteiro_arredondarParaBaixo(n):
    return n


inteiro_arredondarParaCima = inteiro_arredondarParaBaixo
inteiro_truncar = inteiro_arredondarParaBaixo


def inteiro_eFinito(n):
    return True


def inteiro_eNaN(n):
    return False


def _real_na_base(x, base):
    if not math.isfinite(x):
        return _real(x)
    neg = x < 0
    x = abs(x)
    parte = math.trunc(x)
    frac = x - parte
    if parte >= 1.8e19:
        return _real(-x if neg else x)
    s = format(int(parte), "b" if base == 2 else "X")
    if frac > 0:
        s += "."
        casas = 0
        while frac > 0 and casas < 52:
            frac *= base
            d = int(frac)
            s += "0123456789ABCDEF"[d]
            frac -= d
            casas += 1
    return "-" + s if neg else s


def real_paraBinario(x):
    return _real_na_base(x, 2)


def real_paraHexadecimal(x):
    return _real_na_base(x, 16)


def texto_bytes(t):
    return list(t.encode("utf-8"))


def texto_escalares(t):
    return [Caractere(c) for c in t]


def _numero_br(x, casas):
    return _fixo(float(x), min(casas, 20)).replace(".", ",")


def _aplicar_espec(v, espec):
    if espec is None:
        return _exibir(v, False, ())
    e = espec.strip()
    alinhar = None
    if e and e[0] in "<>^":
        alinhar = e[0]
        e = e[1:]
    largura, _, casas = e.partition(".")
    zeros = alinhar is None and len(largura) > 1 and largura.startswith("0")
    try:
        largura = int(largura) if largura else 0
    except ValueError:
        raise ErroAritmetico("formatar: largura inválida em {:" + e + "}")
    numero = isinstance(v, (int, float)) and not isinstance(v, bool)
    if casas:
        if not numero:
            raise ErroDeTipo("formatar: casas decimais só valem para números")
        if not casas.isdecimal():
            raise ErroAritmetico("formatar: casas inválidas em {:" + e + "}")
        s = _numero_br(v, int(casas))
    else:
        s = _exibir(v, False, ())
    n = len(_graf(s))
    if largura > n and zeros and numero:
        sinal = "-" if s.startswith("-") else ""
        s = sinal + "0" * (largura - n) + s[len(sinal):]
    elif largura > n:
        falta = largura - n
        alinhar = alinhar or (">" if numero else "<")
        if alinhar == ">":
            s = " " * falta + s
        elif alinhar == "^":
            s = " " * (falta // 2) + s + " " * (falta - falta // 2)
        else:
            s = s + " " * falta
    return s


def texto_formatar(modelo, *valores):
    s = []
    proximo = 0
    i = 0
    while i < len(modelo):
        c = modelo[i]
        if c == "{" and modelo[i + 1 : i + 2] == "{":
            s.append("{")
            i += 2
        elif c == "}" and modelo[i + 1 : i + 2] == "}":
            s.append("}")
            i += 2
        elif c == "{":
            f = modelo.find("}", i)
            if f < 0:
                raise ErroAritmetico("formatar: `{` sem o `}` que fecha")
            dentro = modelo[i + 1 : f]
            pos, dois, espec = dentro.partition(":")
            pos = pos.strip()
            if not pos:
                idx = proximo
                proximo += 1
            else:
                try:
                    idx = int(pos)
                except ValueError:
                    raise ErroAritmetico("formatar: {" + dentro + "} não é uma posição válida")
            if idx >= len(valores):
                n = len(valores)
                raise ErroAritmetico(
                    f"formatar: o modelo pede o valor {idx}, mas só {n} {'foi' if n == 1 else 'foram'} passado{'' if n == 1 else 's'}"
                )
            s.append(_aplicar_espec(valores[idx], espec if dois else None))
            i = f + 1
        elif c == "}":
            raise ErroAritmetico("formatar: `}` sem o `{` que abre")
        else:
            s.append(c)
            i += 1
    return "".join(s)


def vetor_encaixar(v, inicio, quantidade, *novos):
    n = len(v)
    if inicio < 0:
        inicio = max(n + inicio, 0)
    inicio = min(inicio, n)
    if quantidade < 0:
        raise ErroAritmetico(f"encaixar: quantidade negativa ({quantidade})")
    fim = min(inicio + quantidade, n)
    removidos = v[inicio:fim]
    v[inicio:fim] = list(novos)
    return removidos


# ----- formatos -----------------------------------------------------------------------

formatos = _Espaco()


def _milhares(n):
    s = str(abs(n))
    r = []
    for i, c in enumerate(s):
        if i > 0 and (len(s) - i) % 3 == 0:
            r.append(".")
        r.append(c)
    return ("-" if n < 0 else "") + "".join(r)


def _reais_br(x, casas):
    if not math.isfinite(x):
        return _real(x)
    s = _fixo(abs(x), casas)
    parte, _, frac = s.partition(".")
    r = _milhares(int(parte))
    if frac:
        r += "," + frac
    if x < 0 and any(c not in "0,." for c in r):
        r = "-" + r
    return r


def _texto_json(t):
    r = ['"']
    for c in t:
        if c == '"':
            r.append('\\"')
        elif c == "\\":
            r.append("\\\\")
        elif c == "\n":
            r.append("\\n")
        elif c == "\t":
            r.append("\\t")
        elif c == "\r":
            r.append("\\r")
        elif ord(c) < 0x20:
            r.append("\\u%04x" % ord(c))
        else:
            r.append(c)
    r.append('"')
    return "".join(r)


def _arvore_json(v, caminho):
    """O valor como árvore de JSON: (tipo, conteúdo)."""
    if v is None or v is AUSENTE:
        return ("nulo", None)
    if isinstance(v, bool):
        return ("lógico", v)
    if isinstance(v, int):
        return ("inteiro", v)
    if isinstance(v, float):
        return ("real", v) if math.isfinite(v) else ("nulo", None)
    if isinstance(v, str):
        return ("texto", str.__str__(v))
    if id(v) in caminho:
        raise Erro(f"o {tipo_de(v)} contém a si mesmo (um ciclo) e não pode virar JSON")
    caminho = caminho + (id(v),)
    if isinstance(v, (list, tuple, Conjunto)):
        return ("lista", [_arvore_json(x, caminho) for x in v])
    if isinstance(v, dict):
        return (
            "mapa",
            [(k if isinstance(k, str) else _exibir(k, False, ()), _arvore_json(x, caminho)) for k, x in v.items()],
        )
    if isinstance(v, Enumeracao) and not getattr(v, "_valores", None):
        return ("texto", v._variante)
    if isinstance(v, Registro):
        return ("mapa", [(n, _arvore_json(getattr(v, n), caminho)) for n in type(v)._nomes])
    if isinstance(v, Objeto):
        return ("mapa", [(n, _arvore_json(x, caminho)) for n, x in vars(v).items() if not n.startswith("_")])
    return ("texto", _exibir(v, False, ()))


def _escrever_json(a, recuo, nivel, s):
    tipo, x = a

    def quebra(n):
        if recuo is not None:
            s.append("\n" + " " * (recuo * n))

    sep = "," if recuo is not None else ", "
    if tipo == "nulo":
        s.append("null")
    elif tipo == "lógico":
        s.append("true" if x else "false")
    elif tipo == "inteiro":
        s.append(str(x))
    elif tipo == "real":
        s.append(_real(x))
    elif tipo == "texto":
        s.append(_texto_json(x))
    elif tipo == "lista":
        if not x:
            s.append("[]")
            return
        s.append("[")
        for i, y in enumerate(x):
            if i > 0:
                s.append(sep)
            quebra(nivel + 1)
            _escrever_json(y, recuo, nivel + 1, s)
        quebra(nivel)
        s.append("]")
    else:
        if not x:
            s.append("{}")
            return
        s.append("{")
        for i, (k, y) in enumerate(x):
            if i > 0:
                s.append(sep)
            quebra(nivel + 1)
            s.append(_texto_json(k) + ": ")
            _escrever_json(y, recuo, nivel + 1, s)
        quebra(nivel)
        s.append("}")


def _json(valor, recuo=None):
    if recuo is AUSENTE:
        recuo = None
    if recuo is not None:
        recuo = max(0, min(16, recuo))
    s = []
    _escrever_json(_arvore_json(valor, ()), recuo, 0, s)
    return "".join(s)


class _LeitorJson:
    def __init__(self, t):
        self.c = t
        self.i = 0

    def erro(self, msg):
        linha = self.c[: min(self.i, len(self.c))].count("\n") + 1
        return Erro(f"JSON mal formatado na linha {linha}: {msg}")

    def espacos(self):
        while self.i < len(self.c) and self.c[self.i].isspace():
            self.i += 1

    def achou(self):
        if self.i < len(self.c):
            return f", mas achou '{self.c[self.i]}'"
        return ", mas o texto acabou"

    def atual(self):
        return self.c[self.i] if self.i < len(self.c) else None

    def espera(self, ch):
        self.espacos()
        if self.atual() == ch:
            self.i += 1
        else:
            raise self.erro(f"esperava '{ch}'{self.achou()}")

    def valor(self, prof):
        if prof > 500:
            raise self.erro("aninhamento fundo demais")
        self.espacos()
        c = self.atual()
        if c == "{":
            self.i += 1
            m = {}
            self.espacos()
            if self.atual() == "}":
                self.i += 1
                return m
            while True:
                self.espacos()
                if self.atual() != '"':
                    raise self.erro(f"as chaves de um objeto JSON ficam entre aspas{self.achou()}")
                k = self.texto()
                self.espera(":")
                m[k] = self.valor(prof + 1)
                self.espacos()
                c = self.atual()
                if c == ",":
                    self.i += 1
                elif c == "}":
                    self.i += 1
                    return m
                else:
                    raise self.erro(f"esperava ',' ou '}}'{self.achou()}")
        if c == "[":
            self.i += 1
            l = []
            self.espacos()
            if self.atual() == "]":
                self.i += 1
                return l
            while True:
                l.append(self.valor(prof + 1))
                self.espacos()
                c = self.atual()
                if c == ",":
                    self.i += 1
                elif c == "]":
                    self.i += 1
                    return l
                else:
                    raise self.erro(f"esperava ',' ou ']'{self.achou()}")
        if c == '"':
            return self.texto()
        if c is not None and (c == "-" or c in "0123456789"):
            return self.numero()
        if c is None:
            raise self.erro("esperava um valor, mas o texto acabou")
        for p, v in (("true", True), ("false", False), ("null", None)):
            if self.c.startswith(p, self.i):
                self.i += len(p)
                return v
        raise self.erro(f"valor inesperado{self.achou()}")

    def hex4(self):
        h = self.c[self.i : self.i + 4]
        self.i += 4
        try:
            if len(h) < 4:
                raise ValueError
            return int(h, 16)
        except ValueError:
            raise self.erro("\\u precisa de 4 dígitos hexadecimais")

    def texto(self):
        self.i += 1
        s = []
        while True:
            c = self.atual()
            if c is None:
                raise self.erro("texto sem as aspas de fechamento")
            if c == '"':
                self.i += 1
                return "".join(s)
            if c == "\\":
                self.i += 1
                e = self.atual()
                self.i += 1
                if e == "u":
                    cod = self.hex4()
                    if 0xD800 <= cod < 0xDC00 and self.c.startswith("\\u", self.i):
                        self.i += 2
                        baixo = self.hex4()
                        cod = 0x10000 + ((cod - 0xD800) << 10) + ((baixo - 0xDC00) & 0x3FF)
                    s.append(chr(cod))
                elif e in ('"', "\\", "/"):
                    s.append(e)
                elif e in ("n", "t", "r", "b", "f"):
                    s.append({"n": "\n", "t": "\t", "r": "\r", "b": "\b", "f": "\f"}[e])
                else:
                    raise self.erro("escape inválido dentro do texto")
            else:
                s.append(c)
                self.i += 1

    def numero(self):
        ini = self.i
        while self.i < len(self.c) and (self.c[self.i] in "0123456789+-.eE"):
            self.i += 1
        s = self.c[ini : self.i]
        if not any(x in s for x in ".eE"):
            try:
                return int(s)
            except ValueError:
                pass
        try:
            r = float(s)
            if math.isfinite(r):
                return r
        except ValueError:
            pass
        raise self.erro(f"número inválido: {s}")


def _ler_json(texto_json):
    l = _LeitorJson(texto_json)
    v = l.valor(0)
    l.espacos()
    if l.i < len(l.c):
        raise l.erro(f"sobrou texto depois do valor{l.achou()}")
    return v


def _porcentagem(valor, casas=None):
    x = valor * 100.0
    if casas is None or casas is AUSENTE:
        s = _real(x).replace(".", ",")
    else:
        s = _reais_br(x, max(0, min(15, casas)))
    if s.endswith(",0"):
        s = s[:-2]
    return s + "%"


formatos.json = _json
formatos.lerJson = _ler_json
formatos.moeda = lambda valor: "R$ " + _reais_br(float(valor), 2)
formatos.porcentagem = _porcentagem
formatos.milhares = _milhares


# ----- sistema e tempo ----------------------------------------------------------------


def _variavel(nome):
    import os

    return os.environ.get(nome)


sistema.variavel = _variavel


def _agora_utc():
    return _time.gmtime()


tempo.data = lambda: _time.strftime("%d/%m/%Y", _agora_utc())
tempo.hora = lambda: _time.strftime("%H:%M:%S", _agora_utc())


# ----- geometria, vetores e matrizes --------------------------------------------------


def _numeros(v, o_que):
    if not isinstance(v, (list, tuple)):
        raise _errado(f"{o_que} precisa ser um vetor de números", v)
    r = []
    for x in v:
        if isinstance(x, bool) or not isinstance(x, (int, float)):
            raise _errado(f"{o_que} precisa ter só números", x)
        r.append(float(x))
    return r


def _mesma_dimensao(p, q):
    if len(p) != len(q):
        raise ErroAritmetico(f"os vetores têm tamanhos diferentes ({len(p)} e {len(q)})")


def _soma(xs):
    s = 0.0
    for x in xs:
        s += x
    return s


def _matriz(m):
    r = [_numeros(l, "cada linha da matriz") for l in m]
    if r and any(len(l) != len(r[0]) for l in r):
        raise ErroAritmetico("as linhas da matriz têm tamanhos diferentes")
    return r


def _quadrada(m, o_que):
    if any(len(l) != len(m) for l in m):
        raise ErroAritmetico(f"{o_que} só existe para matrizes quadradas (mesmo número de linhas e colunas)")


def _limpo(x):
    r = float(round(x))
    return r + 0.0 if abs(x - r) < 1e-9 else x


def _gauss(m, inverter):
    n = len(m)
    a = [l[:] for l in m]
    inv = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    det = 1.0
    for c in range(n):
        p = c
        for x in range(c, n):
            if abs(a[x][c]) >= abs(a[p][c]):
                p = x
        if abs(a[p][c]) < 1e-12:
            return 0.0, None
        if p != c:
            a[p], a[c] = a[c], a[p]
            inv[p], inv[c] = inv[c], inv[p]
            det = -det
        piv = a[c][c]
        det *= piv
        for j in range(n):
            a[c][j] /= piv
            inv[c][j] /= piv
        for i in range(n):
            if i != c:
                f = a[i][c]
                if f != 0.0:
                    for j in range(n):
                        a[i][j] -= f * a[c][j]
                        inv[i][j] -= f * inv[c][j]
    return _limpo(det), ([[_limpo(x) for x in l] for l in inv] if inverter else None)


def _distancia(p, q):
    p, q = _numeros(p, "o ponto"), _numeros(q, "o ponto")
    _mesma_dimensao(p, q)
    return math.sqrt(_soma((x - y) * (x - y) for x, y in zip(p, q)))


def _ponto_medio(p, q):
    p, q = _numeros(p, "o ponto"), _numeros(q, "o ponto")
    _mesma_dimensao(p, q)
    return [(x + y) / 2.0 for x, y in zip(p, q)]


def _inclinacao(p, q):
    p, q = _numeros(p, "o ponto"), _numeros(q, "o ponto")
    if len(p) != 2 or len(q) != 2:
        raise ErroAritmetico("a inclinação é calculada entre pontos do plano: [x, y]")
    if p[0] == q[0]:
        raise ErroAritmetico("os dois pontos estão na mesma vertical: a reta não tem inclinação")
    return (q[1] - p[1]) / (q[0] - p[0])


def _area_poligono(vertices):
    ps = [_numeros(p, "cada vértice") for p in vertices]
    if len(ps) < 3 or any(len(p) != 2 for p in ps):
        raise ErroAritmetico("o polígono precisa de pelo menos 3 vértices [x, y]")
    s = 0.0
    for i in range(len(ps)):
        p, q = ps[i], ps[(i + 1) % len(ps)]
        s += p[0] * q[1] - q[0] * p[1]
    return abs(s) / 2.0


def _produto_escalar(u, v):
    u, v = _numeros(u, "o vetor"), _numeros(v, "o vetor")
    _mesma_dimensao(u, v)
    return _soma(x * y for x, y in zip(u, v))


def _produto_vetorial(u, v):
    p, q = _numeros(u, "o vetor"), _numeros(v, "o vetor")
    if len(p) != 3 or len(q) != 3:
        raise ErroAritmetico("o produto vetorial é definido para vetores de 3 coordenadas")
    return [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]


def _norma(v):
    return math.sqrt(_soma(x * x for x in _numeros(v, "o vetor")))


def _normalizar(v):
    p = _numeros(v, "o vetor")
    n = math.sqrt(_soma(x * x for x in p))
    if n == 0.0:
        raise ErroAritmetico("o vetor nulo não tem direção para normalizar")
    return [x / n for x in p]


def _somar_vetores(u, v):
    u, v = _numeros(u, "o vetor"), _numeros(v, "o vetor")
    _mesma_dimensao(u, v)
    return [x + y for x, y in zip(u, v)]


def _subtrair_vetores(u, v):
    u, v = _numeros(u, "o vetor"), _numeros(v, "o vetor")
    _mesma_dimensao(u, v)
    return [x - y for x, y in zip(u, v)]


def _multiplicar_vetor(v, k):
    return [x * float(k) for x in _numeros(v, "o vetor")]


def _angulo_entre(u, v):
    p, q = _numeros(u, "o vetor"), _numeros(v, "o vetor")
    _mesma_dimensao(p, q)
    np_ = math.sqrt(_soma(x * x for x in p))
    nq = math.sqrt(_soma(x * x for x in q))
    if np_ == 0.0 or nq == 0.0:
        raise ErroAritmetico("o vetor nulo não forma ângulo com outro vetor")
    c = _soma(x * y for x, y in zip(p, q)) / (np_ * nq)
    return math.acos(max(-1.0, min(1.0, c)))


def _identidade(n):
    if not 0 <= n <= 1000:
        raise ErroAritmetico(f"identidade({n}): o tamanho vai de 0 a 1000")
    return [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]


def _transposta(m):
    m = _matriz(m)
    colunas = len(m[0]) if m else 0
    return [[l[j] for l in m] for j in range(colunas)]


def _somar_matrizes(a, b):
    x, y = _matriz(a), _matriz(b)
    if len(x) != len(y) or (x and len(x[0]) != len(y[0])):
        raise ErroAritmetico("só dá para somar matrizes do mesmo tamanho")
    return [[p + q for p, q in zip(l, k)] for l, k in zip(x, y)]


def _multiplicar_matrizes(a, b):
    x, y = _matriz(a), _matriz(b)
    cx = len(x[0]) if x else 0
    if cx != len(y):
        raise ErroAritmetico(
            f"a primeira matriz tem {cx} colunas e a segunda tem {len(y)} linhas; precisam ser iguais"
        )
    cy = len(y[0]) if y else 0
    return [[_soma(l[k] * y[k][j] for k in range(cx)) for j in range(cy)] for l in x]


def _determinante(m):
    m = _matriz(m)
    _quadrada(m, "o determinante")
    return _gauss(m, False)[0]


def _inversa(m):
    m = _matriz(m)
    _quadrada(m, "a inversa")
    _, inv = _gauss(m, True)
    if inv is None:
        raise ErroAritmetico("a matriz não tem inversa (o determinante é zero)")
    return inv


matematica.distancia = _distancia
matematica.pontoMedio = _ponto_medio
matematica.inclinacao = _inclinacao
matematica.areaPoligono = _area_poligono
matematica.produtoEscalar = _produto_escalar
matematica.produtoVetorial = _produto_vetorial
matematica.norma = _norma
matematica.normalizar = _normalizar
matematica.somarVetores = _somar_vetores
matematica.subtrairVetores = _subtrair_vetores
matematica.multiplicarVetor = _multiplicar_vetor
matematica.anguloEntre = _angulo_entre
matematica.identidade = _identidade
matematica.transposta = _transposta
matematica.somarMatrizes = _somar_matrizes
matematica.multiplicarMatrizes = _multiplicar_matrizes
matematica.determinante = _determinante
matematica.inversa = _inversa
