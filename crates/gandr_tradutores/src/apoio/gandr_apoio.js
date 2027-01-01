// Apoio aos programas traduzidos do Gandr para JavaScript (ES2020).
//
// Cada função tem o mesmo nome e o mesmo comportamento da biblioteca do Gandr:
// `escreva` mostra `verdadeiro` e `falso`, `formatar` usa vírgula decimal,
// `leia.inteiro` pergunta de novo quando a pessoa digita outra coisa.
//
// Os inteiros do Gandr viram BigInt (5n) e os reais viram Number (5.0), para
// que `7 / 2` continue dando 3 e `7.0 / 2` continue dando 3,5.
//
// Funciona no Node (lê a entrada padrão) e no navegador (usa prompt()).
// Gerado por `gandr traduzir --para javascript`.

import * as _eu from "./gandr_apoio.js";

const _node = typeof globalThis.process !== "undefined" && typeof globalThis.process.getBuiltinModule === "function";
const _fs = _node ? globalThis.process.getBuiltinModule("fs") : null;

// ----- saída --------------------------------------------------------------------------

let _saida = "";

function _escrever(s) {
  if (_fs) {
    _saida += s;
    if (_saida.length > 8192) _descarregar();
  } else {
    _saida += s;
    let i;
    while ((i = _saida.indexOf("\n")) >= 0) {
      console.log(_saida.slice(0, i));
      _saida = _saida.slice(i + 1);
    }
  }
}

function _descarregar() {
  if (_saida.length === 0) return;
  if (_fs) {
    const b = Buffer.from(_saida, "utf8");
    let feito = 0;
    while (feito < b.length) {
      try {
        feito += _fs.writeSync(1, b, feito, b.length - feito);
      } catch (e) {
        if (e.code !== "EAGAIN") throw e;
      }
    }
  } else {
    console.log(_saida);
  }
  _saida = "";
}

if (_node) {
  const processo = globalThis.process;
  processo.on("exit", _descarregar);
  processo.on("uncaughtException", (e) => {
    _descarregar();
    const erro = erro_de(e);
    processo.stderr.write("erro: " + texto(erro) + "\n");
    processo.exit(1);
  });
}

// ----- valores básicos ----------------------------------------------------------------

const _caracteres = new Map();

/** Um caractere do Gandr. Cada caractere existe uma vez só, então `===` compara. */
export class Caractere {
  constructor(c) {
    this.c = c;
  }
  toString() {
    return this.c;
  }
  valueOf() {
    return this.c;
  }
}

export function car(c) {
  let x = _caracteres.get(c);
  if (x === undefined) {
    x = new Caractere(c);
    _caracteres.set(c, x);
  }
  return x;
}

const _segmentador = typeof Intl !== "undefined" && Intl.Segmenter ? new Intl.Segmenter("pt", { granularity: "grapheme" }) : null;

function _grafemas(t) {
  if (!/[^\x00-\x7f]/.test(t) && !t.includes("\r\n")) return t.split("");
  if (_segmentador) return Array.from(_segmentador.segment(t), (s) => s.segment);
  return Array.from(t);
}

export function car_em(t, i) {
  const g = _grafemas(t);
  const n = Number(i);
  if (n < 0 || n >= g.length) throw _fora(n, g.length, "texto");
  return _letra(g[n]);
}

// Um grafema: caractere se for um escalar só, texto se juntar vários.
function _letra(g) {
  return g.length === 1 || (g.length === 2 && g.codePointAt(0) > 0xffff) ? car(g) : g;
}

export function caracteres(t) {
  return _grafemas(t).map(_letra);
}

export class Tupla extends Array {
  static get [Symbol.species]() {
    return Array;
  }
}

export function tup(...itens) {
  const t = new Tupla();
  for (const x of itens) t.push(x);
  return t;
}

export function tupla(valores = null) {
  return tup(...(valores === null || valores === undefined ? [] : iterar(valores)));
}

/** Chave de dicionário e de conjunto: valores iguais dão a mesma chave. */
function _chave(k) {
  if (k === null || typeof k !== "object") return k;
  if (k instanceof Caractere) return k;
  if (Array.isArray(k) || k instanceof Registro || k instanceof Enumeracao) return "\u0000" + _exibir(k, true, []);
  return k;
}

/** Chave de um objeto com `dispersão()`: objetos iguais (`==`) dão a mesma chave. */
// Cada dispersão ocupa as vagas "h#0", "h#1"...; `_vagas` guarda quantas já
// foram usadas, para que uma vaga liberada por `remover` não esconda as de depois.
const _vagas = new WeakMap();

function _chave_em(m, k, original) {
  if (k !== null && typeof k === "object" && typeof k.dispersao === "function") {
    const h = "\u0001" + String(k.dispersao()) + "#";
    const n = (_vagas.get(m) || new Map()).get(h) || 0;
    let livre = null;
    for (let i = 0; i < n; i++) {
      const c = h + i;
      const p = m.get(c);
      if (p === undefined) {
        if (livre === null) livre = c;
      } else if (igual(original(p), k)) return c;
    }
    return livre !== null ? livre : h + n;
  }
  return _chave(k);
}

function _ocupar(m, c) {
  if (typeof c !== "string" || c[0] !== "\u0001") return;
  const i = c.lastIndexOf("#");
  const h = c.slice(0, i + 1);
  const n = Number(c.slice(i + 1)) + 1;
  let v = _vagas.get(m);
  if (!v) {
    v = new Map();
    _vagas.set(m, v);
  }
  if ((v.get(h) || 0) < n) v.set(h, n);
}

/** Um real e as coleções não servem de chave. */
function _muda(x) {
  if (typeof x === "number") return true;
  return (Array.isArray(x) && !(x instanceof Tupla)) || x instanceof Dicionario || x instanceof Conjunto;
}

export class Dicionario {
  _c(k) {
    return _chave_em(this._m, k, (p) => p[0]);
  }
  constructor(pares) {
    this._m = new Map();
    if (pares) for (const [k, v] of pares) this.set(k, v);
  }
  get size() {
    return this._m.size;
  }
  get(k) {
    const p = this._m.get(this._c(k));
    if (p === undefined) throw new ErroDeChave(`a chave ${texto(k, true)} não existe no dicionário`);
    return p[1];
  }
  obter(k, padrao) {
    const p = this._m.get(this._c(k));
    return p === undefined ? padrao : p[1];
  }
  set(k, v) {
    if (_muda(k)) throw new ErroDeTipo(`${tipo_de(k)} não pode ser chave de dicionário (${_SO_FIXOS})`);
    const c = this._c(k);
    const p = this._m.get(c);
    if (p) p[1] = v;
    else {
      this._m.set(c, [k, v]);
      _ocupar(this._m, c);
    }
    return this;
  }
  has(k) {
    return this._m.has(this._c(k));
  }
  delete(k) {
    return this._m.delete(this._c(k));
  }
  clear() {
    this._m.clear();
  }
  *keys() {
    for (const p of this._m.values()) yield p[0];
  }
  *values() {
    for (const p of this._m.values()) yield p[1];
  }
  *entries() {
    for (const p of this._m.values()) yield tup(p[0], p[1]);
  }
  [Symbol.iterator]() {
    return this.entries();
  }
  toString() {
    return texto(this);
  }
}

export function dicionario(pares) {
  if (pares instanceof Dicionario) return new Dicionario(pares.entries());
  return new Dicionario(pares || []);
}

export class Conjunto {
  _c(x) {
    return _chave_em(this._m, x, (p) => p);
  }
  constructor(itens) {
    this._m = new Map();
    if (itens) for (const x of iterar(itens)) this.adicionar(x);
  }
  get size() {
    return this._m.size;
  }
  adicionar(x) {
    if (_muda(x)) throw new ErroDeTipo(`${tipo_de(x)} não pode entrar num conjunto (${_SO_FIXOS})`);
    const c = this._c(x);
    if (!this._m.has(c)) {
      this._m.set(c, x);
      _ocupar(this._m, c);
    }
  }
  has(x) {
    return this._m.has(this._c(x));
  }
  delete(x) {
    return this._m.delete(this._c(x));
  }
  [Symbol.iterator]() {
    return this._m.values();
  }
  toString() {
    return texto(this);
  }
}

export function conjunto(itens) {
  return new Conjunto(itens || []);
}

export class Intervalo {
  constructor(inicio, fim, inclusivo = false, passo = null) {
    const limites = passo === null || passo === undefined ? [inicio, fim] : [inicio, fim, passo];
    if (limites.some((x) => typeof x !== "bigint")) {
      const t = limites.map(nome_tipo);
      const ultimo = t.pop();
      throw new ErroDeTipo(`intervalos${t.length > 1 ? " com passo" : ""} são de inteiros, não de ${t.join(", ")} e ${ultimo}`);
    }
    this.inicio = inicio;
    this.fim = fim;
    this.inclusivo = inclusivo;
    this.passo = limites[2] ?? 1n;
    if (this.passo === 0n) throw new ErroAritmetico("passo zero no intervalo");
  }
  *[Symbol.iterator]() {
    const p = this.passo;
    for (let x = this.inicio; p > 0 ? (this.inclusivo ? x <= this.fim : x < this.fim) : (this.inclusivo ? x >= this.fim : x > this.fim); x += p) {
      yield x;
    }
  }
  get size() {
    let n = 0;
    for (const _ of this) n++;
    return n;
  }
  has(x) {
    if (typeof x !== "bigint") return false;
    if (this.passo == 1) return this.inclusivo ? this.inicio <= x && x <= this.fim : this.inicio <= x && x < this.fim;
    for (const y of this) if (igual(x, y)) return true;
    return false;
  }
}

export function intervalo(inicio, fim) {
  return new Intervalo(inicio, fim, false);
}

/** `para i de a ate b passo p`, com a conferência dos limites. */
export function de_ate(inicio, fim, passo = 1n) {
  for (const [x, parte] of [[inicio, "início"], [fim, "fim"], [passo, "passo"]]) {
    if (typeof x !== "bigint") throw new ErroDeTipo(`o ${parte} do \`para\` precisa ser inteiro, mas é ${nome_tipo(x)}`);
  }
  if (passo === 0n) throw new ErroAritmetico("o passo do `para` é zero");
  return new Intervalo(inicio, fim, true, passo);
}

/** O que `para cada` percorre num valor sem tipo no programa (num dicionário, as chaves). */
export function iterar(x) {
  if (typeof x === "string") return caracteres(x);
  // o laço percorre o que havia no começo, mesmo que o corpo mude a coleção
  if (x instanceof Dicionario) return [...x.keys()];
  if (x instanceof Conjunto) return [...x];
  if (x !== null && x !== undefined && x[Symbol.iterator]) return x;
  throw new ErroDeTipo(`não dá para percorrer ${nome_tipo(x)} com \`para cada\``);
}

/** `para cada (k, v) em x`: num dicionário, os pares. */
export function iterar_pares(x) {
  return x instanceof Dicionario ? [...x] : iterar(x);
}

/** Argumentos com nome passados a uma função da biblioteca com parâmetros variáveis. */
export class Nomeados {
  constructor(o) {
    this.o = o;
  }
}

export function nomeados(o) {
  return new Nomeados(o);
}

function _separar(args) {
  if (args.length > 0 && args[args.length - 1] instanceof Nomeados) {
    return [args.slice(0, -1), args[args.length - 1].o];
  }
  return [args, {}];
}

export const AUSENTE = undefined;

export function vazio(_x) {
  return null;
}

// ----- objetos ------------------------------------------------------------------------

let _proximo_id = 0;
const _SEM_CONSTRUTOR = Symbol("sem construtor");

/** Base das classes do programa: numera os objetos, inicia os campos e chama `construtor`. */
/** Nome da classe como no Gandr: `Mapa.Ponto` para uma classe aninhada. */
function nomeDaClasse(k) {
  return Object.hasOwn(k, "_nomeGandr") ? k._nomeGandr : k.name;
}

export class Objeto {
  constructor(...args) {
    this._id = ++_proximo_id;
    const cadeia = [];
    for (let p = Object.getPrototypeOf(this); p && p !== Objeto.prototype; p = Object.getPrototypeOf(p)) {
      if (Object.prototype.hasOwnProperty.call(p, "_campos")) cadeia.push(p._campos);
    }
    for (let i = cadeia.length - 1; i >= 0; i--) cadeia[i].call(this);
    if (args[0] !== _SEM_CONSTRUTOR) this.construtor(...args);
  }
  construtor() {}
  [Symbol.iterator]() {
    const it = typeof this.iterador === "function" ? this.iterador() : this;
    return {
      next() {
        if (it.temProximo()) return { value: it.proximo(), done: false };
        return { value: undefined, done: true };
      },
    };
  }
  toString() {
    return texto(this);
  }
}

export class Comparavel extends Objeto {}
export class Iterador extends Objeto {}
export class Iteravel extends Objeto {}

const _FIM = Symbol("fim");

/** O que uma função com `produzir` devolve: percorre com `para cada` ou com `temPróximo()` e `próximo()`. */
export class Gerador extends Iterador {
  construtor(passos) {
    this._passos = passos;
    this._espiado = _FIM;
  }
  temProximo() {
    if (this._espiado === _FIM) {
      const r = this._passos.next();
      if (!r.done) this._espiado = r.value;
    }
    return this._espiado !== _FIM;
  }
  proximo() {
    if (!this.temProximo()) throw new Erro("o gerador já entregou todos os itens");
    const v = this._espiado;
    this._espiado = _FIM;
    return v;
  }
  iterador() {
    return this;
  }
}

/** Corpo de uma função com `produzir`: `return gandr.gerador(function* () { ... }.call(this))`. */
export function gerador(passos) {
  return new Gerador(passos);
}
implementar(Gerador, [Iteravel]);

/** Interfaces e mesclas: copia os métodos que a classe não tem e anota a ligação. */
export function implementar(cls, extras) {
  cls._interfaces = (cls._interfaces || []).concat(extras);
  for (const m of extras) {
    for (let p = m.prototype; p && p !== Objeto.prototype && p !== Object.prototype; p = Object.getPrototypeOf(p)) {
      for (const nome of Object.getOwnPropertyNames(p)) {
        if (nome === "constructor") continue;
        if (nome === "_campos") {
          const deles = p._campos;
          const meu = Object.prototype.hasOwnProperty.call(cls.prototype, "_campos") ? cls.prototype._campos : null;
          cls.prototype._campos = function () {
            deles.call(this);
            if (meu) meu.call(this);
          };
          continue;
        }
        if (!(nome in cls.prototype) || cls.prototype[nome] === Objeto.prototype[nome]) {
          Object.defineProperty(cls.prototype, nome, Object.getOwnPropertyDescriptor(p, nome));
        }
      }
    }
  }
}

/** `x é C`, também para interfaces e mesclas. */
export function e(x, cls) {
  if (x instanceof cls) return true;
  if (x === null || typeof x !== "object") return false;
  for (let c = x.constructor; c && c !== Object; c = Object.getPrototypeOf(c)) {
    if (Object.prototype.hasOwnProperty.call(c, "_interfaces")) {
      for (const i of c._interfaces) if (i === cls || i.prototype instanceof cls) return true;
    }
  }
  return false;
}

/** Completa `$maior`, `$menorIgual` e `$maiorIgual` a partir de `$menor`. */
export function ordenavel(cls) {
  return cls;
}

export class Registro extends Objeto {
  static get _nomes() {
    return [];
  }
  com(mudancas) {
    const nomes = this.constructor._nomes;
    const valores = nomes.map((n) => (Object.prototype.hasOwnProperty.call(mudancas, n) ? mudancas[n] : this[n]));
    return new this.constructor(...valores);
  }
  $igual(outro) {
    if (!(outro instanceof Registro) || outro.constructor !== this.constructor) return false;
    return this.constructor._nomes.every((n) => igual(this[n], outro[n]));
  }
}

export class Enumeracao extends Objeto {
  nome() {
    return this._variante;
  }
  ordinal() {
    return BigInt(this._ordinal);
  }
  $igual(outro) {
    return (
      outro instanceof Enumeracao &&
      outro.constructor === this.constructor &&
      outro._variante === this._variante &&
      outro._valores.length === this._valores.length &&
      outro._valores.every((v, i) => igual(v, this._valores[i]))
    );
  }
}

/** Cria as variantes da enumeração: [["Círculo", ["raio"]], ["Ponto", []]]. */
export function enumeracao(cls, variantes) {
  const todas = [];
  variantes.forEach(([nome, campos], ordem) => {
    const criar = (valores) => {
      const obj = new cls(_SEM_CONSTRUTOR);
      obj._variante = nome;
      obj._ordinal = ordem;
      obj._valores = valores;
      obj._campos_variante = campos;
      campos.forEach((c, i) => {
        obj[c] = valores[i];
      });
      return obj;
    };
    if (campos.length > 0) {
      cls[nome] = (...valores) => criar(valores);
    } else {
      const obj = criar([]);
      cls[nome] = obj;
      todas.push(obj);
    }
  });
  cls.valores = () => todas.slice();
  return cls;
}

export function e_variante(x, enumeracao, nome) {
  return x instanceof enumeracao && x._variante === nome;
}

export function e_tupla(x, n) {
  return x instanceof Tupla && x.length === Number(n);
}

// ----- erros --------------------------------------------------------------------------

export class Erro extends Objeto {
  construtor(mensagem = "", causa = null) {
    this.mensagem = mensagem;
    this.causa = causa;
    this.pilha = _pilha();
  }
  get message() {
    return this.mensagem;
  }
}

/** `em função` para cada chamada em andamento, da mais recente à mais antiga. */
function _pilha() {
  const linhas = String(new Error().stack || "").split("\n");
  const nomes = [];
  for (const l of linhas) {
    const m = /^\s*at (?:new )?([^\s(]+)[^(]*\((.*)\)$/.exec(l);
    if (!m || m[2].includes("gandr_apoio")) continue;
    const nome = m[1].split(".").pop();
    if (nome === "<anonymous>" || nome === "Object") continue;
    nomes.push("em " + nome);
  }
  return nomes.join("\n");
}

export class ErroDeValor extends Erro {}
export class ErroDeTipo extends Erro {}
export class ErroDeIndice extends Erro {}
export class ErroDeChave extends Erro {}
export class ErroDeConversao extends Erro {}
export class ErroAritmetico extends Erro {}
export class ErroDeNulo extends Erro {}
export class ErroDeArquivo extends Erro {}
export class ErroDeAssercao extends Erro {}
export class ErroDeEstouroDePilha extends Erro {}
export class ErroNaoImplementado extends Erro {}

/** O erro do Gandr que corresponde a uma exceção do JavaScript. */
export function erro_de(e) {
  if (e instanceof Erro) return e;
  const m = e && e.message ? String(e.message) : String(e);
  if (e instanceof RangeError) {
    if (/division by zero/i.test(m)) return new ErroAritmetico("divisão por zero");
    if (/call stack/i.test(m)) return new ErroDeEstouroDePilha("recursão profunda demais");
    if (/exponent/i.test(m)) return new ErroAritmetico("expoente negativo em potência de inteiros");
    return new ErroAritmetico(m);
  }
  if (e instanceof TypeError) {
    if (/null|undefined/.test(m)) return new ErroDeNulo("o valor é nulo");
    const r = /^(.+) is not (a function|iterable)/.exec(m);
    if (r && r[2] === "iterable") return new ErroDeTipo("esperava uma tupla ou um vetor");
    if (r) return new ErroDeTipo(`\`${r[1]}\` não é uma função`);
    return new ErroDeTipo(m);
  }
  if (e instanceof SyntaxError) return new ErroDeValor(m);
  return new Erro(m);
}

export function assercao(cond, mensagem) {
  if (!cond) {
    if (mensagem === undefined) throw new ErroDeAssercao("asserção falhou");
    throw new ErroDeAssercao("asserção falhou: " + texto(mensagem));
  }
}

export function desembrulhar(x) {
  if (x === null || x === undefined) throw new ErroDeNulo("o valor é nulo");
  return x;
}

// `tarefa f(x)`: a tradução roda a função na hora e guarda o resultado.
export class Tarefa {
  constructor(valor) {
    this.valor = valor;
  }
}

export function tarefa(f) {
  return new Tarefa(f());
}

export function aguardar(t) {
  return t.valor;
}

export function sem_traducao(nome) {
  throw new ErroNaoImplementado(nome + " não tem tradução para JavaScript");
}

function _fora(i, n, oque) {
  const faixa = n === 0 ? `o ${oque} está vazio` : `o ${oque} tem ${n} elemento${n === 1 ? "" : "s"} (posições 0 a ${n - 1})`;
  return new ErroDeIndice(`posição ${i} fora dos limites: ${faixa}`);
}

// ----- operações para tipos que só se conhecem na execução ----------------------------

function _num(x) {
  if (typeof x === "bigint") return Number(x);
  if (typeof x === "number") return x;
  if (x === null || x === undefined) throw new ErroDeTipo("faltou um argumento numérico");
  throw new ErroDeTipo(`esperava número, mas recebeu ${nome_tipo(x)}`);
}

function _numerico(x) {
  return typeof x === "bigint" || typeof x === "number";
}

export function soma(a, b) {
  if (a !== null && typeof a === "object" && typeof a.$soma === "function") return a.$soma(b);
  if (typeof a === "bigint" && typeof b === "bigint") return a + b;
  if (_numerico(a) && _numerico(b)) return _num(a) + _num(b);
  if (typeof a === "string" && typeof b === "string") return a + b;
  if (Array.isArray(a) && Array.isArray(b) && !(a instanceof Tupla) && !(b instanceof Tupla)) return [...a, ...b];
  throw new ErroDeTipo(`o operador \`+\` não funciona entre ${nome_tipo(a)} e ${nome_tipo(b)}`);
}

function _aritmetica(nome, simbolo, a, b, inteiros, reais) {
  if (a !== null && typeof a === "object" && typeof a[nome] === "function") return a[nome](b);
  if (typeof a === "bigint" && typeof b === "bigint") return inteiros(a, b);
  if (_numerico(a) && _numerico(b)) return reais(_num(a), _num(b));
  throw new ErroDeTipo(`o operador \`${simbolo}\` não funciona entre ${nome_tipo(a)} e ${nome_tipo(b)}`);
}

export function sub(a, b) {
  return _aritmetica("$sub", "-", a, b, (x, y) => x - y, (x, y) => x - y);
}

export function mul(a, b) {
  return _aritmetica("$mul", "*", a, b, (x, y) => x * y, (x, y) => x * y);
}

export function div(a, b) {
  if (a !== null && typeof a === "object" && typeof a.$div === "function") return a.$div(b);
  if (!_numerico(a) || !_numerico(b)) throw new ErroDeTipo(`o operador \`/\` não funciona entre ${nome_tipo(a)} e ${nome_tipo(b)}`);
  // como em C# e Java: entre dois inteiros é a divisão inteira (BigInt já trunca)
  if (typeof a === "bigint" && typeof b === "bigint") {
    if (b === 0n) throw new ErroAritmetico("divisão por zero");
    return a / b;
  }
  if (_num(b) === 0) throw new ErroAritmetico("divisão por zero");
  return _num(a) / _num(b);
}

export function divint(a, b) {
  return _aritmetica(
    "$divint",
    "\\",
    a,
    b,
    (x, y) => {
      if (y === 0n) throw new ErroAritmetico("divisão por zero");
      return x / y;
    },
    (x, y) => {
      if (y === 0) throw new ErroAritmetico("divisão por zero");
      return Math.trunc(x / y);
    },
  );
}

export function resto(a, b) {
  return _aritmetica(
    "$resto",
    "%",
    a,
    b,
    (x, y) => {
      if (y === 0n) throw new ErroAritmetico("divisão por zero");
      return x % y;
    },
    (x, y) => {
      if (y === 0) throw new ErroAritmetico("divisão por zero");
      return x % y;
    },
  );
}

export function pot(a, b) {
  return _aritmetica(
    "$pot",
    "**",
    a,
    b,
    (x, y) => {
      if (y < 0n) throw new ErroAritmetico("expoente negativo em potência de inteiros");
      return x ** y;
    },
    (x, y) => x ** y,
  );
}

export function neg(a) {
  if (_numerico(a)) return -a;
  if (a instanceof Objeto) {
    if (typeof a.$neg === "function") return a.$neg();
    throw new ErroDeTipo(`a classe ${tipo_de(a)} não define \`operador -\` (unário)`);
  }
  throw new ErroDeTipo(`não dá para negar ${nome_tipo(a)}`);
}

/** `&`, `|` e `^` entre valores sem tipo declarado. */
export function bits(op, a, b) {
  if (typeof a !== "bigint" || typeof b !== "bigint") {
    throw new ErroDeTipo(`o operador \`${op}\` não funciona entre ${nome_tipo(a)} e ${nome_tipo(b)}`);
  }
  return op === "&" ? a & b : op === "|" ? a | b : a ^ b;
}

function _casas(op, a, b) {
  if (typeof a !== "bigint" || typeof b !== "bigint") {
    throw new ErroDeTipo(`o operador \`${op}\` não funciona entre ${nome_tipo(a)} e ${nome_tipo(b)}`);
  }
  if (b < 0n || b > 63n) throw new ErroAritmetico(`não dá para deslocar ${b} casas: o inteiro tem 64 bits`);
  return b;
}

/** `a << b`, com `b` de 0 a 63. */
export function desl_esq(a, b) {
  return a << _casas("<<", a, b);
}

/** `a >> b`, com `b` de 0 a 63. */
export function desl_dir(a, b) {
  return a >> _casas(">>", a, b);
}

export function igual(a, b, vistos = null) {
  if (a === b) return true;
  if (a === null || b === null || a === undefined || b === undefined) return false;
  if (_numerico(a) && _numerico(b)) return _num(a) === _num(b);
  if (typeof a !== "object" || typeof b !== "object") return false;
  // o `operador ==` só vale entre dois objetos do programa, ou dois valores do mesmo tipo da biblioteca
  if (typeof a.$igual === "function") return (a instanceof Objeto ? b instanceof Objeto : a.constructor === b.constructor) && a.$igual(b);
  if (Array.isArray(a) || a instanceof Dicionario) {
    // coleções que contêm a si mesmas: um par já visto conta como igual
    if (vistos === null) vistos = new Map();
    let ja = vistos.get(a);
    if (ja === undefined) {
      ja = new Set();
      vistos.set(a, ja);
    }
    if (ja.has(b)) return true;
    ja.add(b);
  }
  if (Array.isArray(a)) {
    if (!Array.isArray(b) || a.length !== b.length || a instanceof Tupla !== b instanceof Tupla) return false;
    for (let i = 0; i < a.length; i++) if (!igual(a[i], b[i], vistos)) return false;
    return true;
  }
  if (a instanceof Dicionario) {
    if (!(b instanceof Dicionario) || a.size !== b.size) return false;
    for (const [k, v] of a) if (!b.has(k) || !igual(v, b.get(k), vistos)) return false;
    return true;
  }
  if (a instanceof Conjunto) {
    if (!(b instanceof Conjunto) || a.size !== b.size) return false;
    for (const x of a) if (!b.has(x)) return false;
    return true;
  }
  if (a instanceof Intervalo) {
    return (
      b instanceof Intervalo &&
      igual(a.inicio, b.inicio) &&
      igual(a.fim, b.fim) &&
      a.inclusivo === b.inclusivo &&
      igual(a.passo, b.passo)
    );
  }
  return false;
}

/** `a < b`, só entre valores que o Gandr compara. */
export function menor(a, b, trocados = false, nome = nome_tipo) {
  if (a !== null && typeof a === "object") {
    if (typeof a.$menor === "function") return a.$menor(b);
    if (typeof a.comparar === "function") return a.comparar(b) < 0;
  }
  if (!_comparaveis(a, b)) {
    if (trocados) [a, b] = [b, a];
    throw new ErroDeTipo(`não dá para comparar ${nome(a)} com ${nome(b)}`);
  }
  if (a instanceof Tupla) {
    for (let i = 0; i < a.length && i < b.length; i++) {
      if (menor(a[i], b[i])) return true;
      if (menor(b[i], a[i])) return false;
    }
    return a.length < b.length;
  }
  return a < b;
}

export function menor_igual(a, b) {
  return !menor(b, a, true);
}

export function maior_igual(a, b) {
  return !menor(a, b);
}

function _comparaveis(a, b) {
  if (a instanceof Tupla && b instanceof Tupla) {
    for (let i = 0; i < a.length && i < b.length; i++) if (!_comparaveis(a[i], b[i])) return false;
    return true;
  }
  if (a instanceof Caractere || b instanceof Caractere) return a instanceof Caractere && b instanceof Caractere;
  if (_numerico(a) || _numerico(b)) return _numerico(a) && _numerico(b);
  if (typeof a === "object" && a !== null) return typeof a.comparar === "function" || typeof a.$menor === "function";
  return typeof a === typeof b && (typeof a === "string" || typeof a === "boolean");
}

export function maior(a, b) {
  return menor(b, a, true);
}

export function em(x, colecao) {
  if (colecao === null || colecao === undefined) throw new ErroDeNulo("`em` com um valor nulo");
  if (typeof colecao === "string") {
    if (typeof x !== "string" && !(x instanceof Caractere)) throw new ErroDeTipo(`não dá para procurar ${nome_tipo(x)} dentro de texto`);
    return colecao.includes(String(x));
  }
  if (Array.isArray(colecao)) return colecao.some((y) => igual(x, y));
  if (typeof colecao.has === "function") return colecao.has(x);
  if (typeof colecao.contem === "function") return colecao.contem(x);
  for (const y of iterar(colecao)) if (igual(x, y)) return true;
  return false;
}

export function indice(o, i) {
  if (o === null || o === undefined) throw new ErroDeNulo("acesso com [ ] num valor nulo");
  if (typeof o === "string") return car_em(o, i);
  if (Array.isArray(o)) {
    if (typeof i !== "bigint") throw new ErroDeTipo(`não dá para acessar ${tipo_de(o)} com um índice ${nome_tipo(i)}`);
    const n = Number(i);
    if (n < 0 || n >= o.length) throw _fora(n, o.length, o instanceof Tupla ? "tupla" : "vetor");
    return o[n];
  }
  if (o instanceof Dicionario) return o.get(i);
  if (typeof o.$indice === "function") return o.$indice(i);
  throw new ErroDeTipo(`não dá para acessar ${tipo_de(o)} com um índice ${tipo_de(i)}`);
}

export function definirIndice(o, i, v) {
  if (Array.isArray(o) && !(o instanceof Tupla) && typeof i === "bigint") {
    const n = Number(i);
    if (n < 0 || n >= o.length) throw _fora(n, o.length, "vetor");
    o[n] = v;
    return;
  }
  if (o instanceof Dicionario) {
    o.set(i, v);
    return;
  }
  if (typeof o?.$definirIndice === "function") {
    o.$definirIndice(i, v);
    return;
  }
  if (typeof o === "string") throw new ErroDeTipo("textos não podem ser alterados por posição");
  throw new ErroDeTipo(`não dá para guardar com [ ] em ${nome_tipo(o)}`);
}

/** `v[a:b:c]` com posições negativas contadas do fim. */
export function fatia(o, a, b, c) {
  if (o === null || o === undefined) throw new ErroDeNulo("fatia de um valor nulo");
  const texto_ = typeof o === "string";
  if (!texto_ && !Array.isArray(o)) throw new ErroDeTipo(`${nome_tipo(o)} não pode ser fatiado com [i:j]`);
  for (const [x, parte] of [[a, "início"], [b, "fim"], [c, "passo"]]) {
    if (x === null || x === undefined || typeof x === "bigint") continue;
    throw new ErroDeTipo(`o ${parte} da fatia precisa ser inteiro, mas é ${nome_tipo(x)}`);
  }
  const itens = texto_ ? _grafemas(o) : Array.from(o);
  const n = itens.length;
  const passo = c === null || c === undefined ? 1 : Number(c);
  if (passo === 0) throw new ErroAritmetico("passo zero na fatia");
  const ajustar = (x, padrao) => {
    if (x === null || x === undefined) return padrao;
    let k = Number(x);
    if (k < 0) k += n;
    return passo > 0 ? Math.max(0, Math.min(n, k)) : Math.max(-1, Math.min(n - 1, k));
  };
  const r = [];
  if (passo > 0) {
    const ini = ajustar(a, 0);
    const fim = ajustar(b, n);
    for (let i = ini; i < fim; i += passo) r.push(itens[i]);
  } else {
    const ini = ajustar(a, n - 1);
    const fim = ajustar(b, -1);
    for (let i = ini; i > fim; i += passo) r.push(itens[i]);
  }
  if (texto_) return r.join("");
  if (o instanceof Tupla) return tup(...r);
  return r;
}

// ----- texto dos valores --------------------------------------------------------------

function _digitos(r) {
  // dígitos mínimos que identificam o número, e o expoente decimal
  const s = Math.abs(r).toExponential();
  const [mant, exp] = s.split("e");
  return [mant.replace(".", ""), Number(exp)];
}

function _real(r) {
  if (Number.isNaN(r)) return "NaN";
  if (!Number.isFinite(r)) return r > 0 ? "infinito" : "-infinito";
  if (Number.isInteger(r) && Math.abs(r) < 1e16) {
    return (Object.is(r, -0) ? "-" : "") + Math.abs(r).toFixed(1).replace(/^(-?)/, r < 0 ? "-" : "");
  }
  const [d, e] = _digitos(r);
  const sinal = r < 0 ? "-" : "";
  let s;
  if (e >= d.length - 1) s = d + "0".repeat(e - d.length + 1);
  else if (e >= 0) s = d.slice(0, e + 1) + "." + d.slice(e + 1);
  else s = "0." + "0".repeat(-e - 1) + d;
  s = sinal + s;
  if (s.length < 24) return s.includes(".") ? s : s + ".0";
  return sinal + d[0] + (d.length > 1 ? "." + d.slice(1) : "") + "e" + e;
}

function _debug(t) {
  let r = '"';
  for (const c of t) {
    if (c === "\\") r += "\\\\";
    else if (c === '"') r += '\\"';
    else if (c === "\n") r += "\\n";
    else if (c === "\t") r += "\\t";
    else if (c === "\r") r += "\\r";
    else if (c === "\0") r += "\\0";
    else if (c.codePointAt(0) < 0x20 || c.codePointAt(0) === 0x7f) r += "\\u{" + c.codePointAt(0).toString(16) + "}";
    else r += c;
  }
  return r + '"';
}

// Se `x` cai no meio entre dois números de `casas` casas, como 6.25 com uma.
// Valem 15 algarismos, como nas planilhas: a média de 2.3 e 2.4 é
// 2.3499999999999996 na base 2, e 2.35 na conta do papel.
function _no_meio(x, casas) {
  const partes = (s) => {
    const [m, e] = s.split("e");
    return [m.replace(".", "").replace(/0+$/, ""), Number(e)];
  };
  let [d, e] = partes(Math.abs(x).toExponential(14));
  if (e + casas + 1 > 14) [d, e] = partes(Math.abs(x).toExponential());
  return d.endsWith("5") && d.length - 1 - e === casas + 1;
}

// `x` com `casas` casas e ponto. O 5 sobe, como na conta do papel: 6.25 dá 6.3.
function _fixo(x, casas) {
  if (!Number.isFinite(x)) return _real(x);
  // o `toFixed` esquece o sinal do -0.0 e desiste das casas a partir de 1e21
  if (Object.is(x, -0)) return "-" + _fixo(0, casas);
  if (Math.abs(x) >= 1e21) return BigInt(x) + (casas > 0 ? "." + "0".repeat(casas) : "");
  if (_no_meio(x, casas)) return (x + (Math.sign(x) * 0.5) / 10 ** casas).toFixed(casas);
  // com mais de 15 algarismos o empate exato fica com o par, e o `toFixed` sobe
  const s = x.toFixed(casas);
  const longo = x.toFixed(Math.min(100, casas + 30));
  const corte = longo.length - (Math.min(100, casas + 30) - casas);
  if (!/^50*$/.test(longo.slice(corte))) return s;
  const curto = longo.slice(0, corte).replace(/\.$/, "");
  return "02468".includes(curto[curto.length - 1]) ? curto : s;
}

function _exibir(v, dentro, caminho) {
  if (v === null || v === undefined) return "nulo";
  if (v === true) return "verdadeiro";
  if (v === false) return "falso";
  if (typeof v === "bigint") return v.toString();
  if (typeof v === "number") return _real(v);
  if (typeof v === "string") return dentro ? _debug(v) : v;
  if (v instanceof Caractere) return dentro ? "`" + v.c + "`" : v.c;
  if (typeof v === "function") {
    if (/^class\s/.test(Function.prototype.toString.call(v))) return `<classe ${nomeDaClasse(v)}>`;
    return `<função ${v.name || "anonima"}>`;
  }
  if (caminho.includes(v)) {
    if (v instanceof Tupla) return "(...)";
    if (Array.isArray(v)) return "[...]";
    if (v instanceof Dicionario) return "{...}";
    if (v instanceof Conjunto) return "#{...}";
    return nomeDaClasse(v.constructor) + "(...)";
  }
  const c = caminho.concat([v]);
  if (v instanceof Tupla) {
    const s = v.map((x) => _exibir(x, true, c)).join(", ");
    return "(" + s + (v.length === 1 ? "," : "") + ")";
  }
  if (Array.isArray(v)) return "[" + v.map((x) => _exibir(x, true, c)).join(", ") + "]";
  if (v instanceof Dicionario) {
    if (v.size === 0) return "{:}";
    const partes = [];
    for (const [k, x] of v) partes.push(_exibir(k, true, c) + ": " + _exibir(x, true, c));
    return "{" + partes.join(", ") + "}";
  }
  if (v instanceof Conjunto) return "#{" + Array.from(v, (x) => _exibir(x, true, c)).join(", ") + "}";
  if (v instanceof Intervalo) {
    const passo = v.passo == 1 ? "" : ` passo ${_exibir(v.passo, false, c)}`;
    return `${_exibir(v.inicio, false, c)}..${v.inclusivo ? "=" : ""}${_exibir(v.fim, false, c)}${passo}`;
  }
  if (v instanceof Objeto) {
    if (typeof v.paraTexto === "function") return v.paraTexto();
    if (v instanceof Erro) {
      const nome = nomeDaClasse(v.constructor);
      return typeof v.mensagem === "string" && v.mensagem ? nome + ": " + v.mensagem : nome;
    }
    if (v instanceof Enumeracao) {
      if (v._valores.length === 0) return v._variante;
      const partes = v._campos_variante.map((n, i) => n + ": " + _exibir(v._valores[i], true, c));
      return v._variante + "(" + partes.join(", ") + ")";
    }
    if (v instanceof Registro) {
      const partes = v.constructor._nomes.map((n) => n + ": " + _exibir(v[n], true, c));
      return nomeDaClasse(v.constructor) + "(" + partes.join(", ") + ")";
    }
    return `<${nomeDaClasse(v.constructor)} #${v._id}>`;
  }
  return String(v);
}

export function texto(v, literal = false) {
  return _exibir(v, literal, []);
}

/** `${x:.2}`: o número com `n` casas e vírgula decimal. */
export function casas(x, n) {
  return _fixo(_num(x), Number(n)).replace(".", ",");
}

export function escreva(...args) {
  const [valores, o] = _separar(args);
  const sep = o.separador === undefined || o.separador === null ? " " : o.separador;
  const fim = o.fim === undefined || o.fim === null ? "\n" : o.fim;
  _escrever(valores.map((v) => texto(v)).join(sep) + fim);
}

// ----- leitura ------------------------------------------------------------------------

let _entrada = "";
let _acabou = false;

function _linha() {
  if (!_fs) {
    const r = globalThis.prompt ? globalThis.prompt("") : null;
    return r === null ? null : r;
  }
  for (;;) {
    const i = _entrada.indexOf("\n");
    if (i >= 0) {
      const l = _entrada.slice(0, i);
      _entrada = _entrada.slice(i + 1);
      return l.endsWith("\r") ? l.slice(0, -1) : l;
    }
    if (_acabou) {
      if (_entrada.length === 0) return null;
      const l = _entrada;
      _entrada = "";
      return l;
    }
    const b = Buffer.alloc(65536);
    let n = 0;
    try {
      n = _fs.readSync(0, b, 0, b.length, null);
    } catch (e) {
      if (e.code === "EAGAIN") continue;
      if (e.code === "EOF") n = 0;
      else throw e;
    }
    if (n === 0) _acabou = true;
    else _entrada += b.toString("utf8", 0, n);
  }
}

function _ler(mensagem) {
  if (mensagem !== undefined && mensagem !== null) _escrever(texto(mensagem));
  _descarregar();
  const l = _linha();
  if (l === null) throw new Erro("a entrada acabou: o programa pediu um valor, mas não há mais nada para ler");
  return l;
}

function _ler_inteiro(t) {
  t = t.trim().replace(/_/g, "");
  if (t.startsWith("+")) t = t.slice(1);
  if (!/^-?[0-9]+$/.test(t)) return null;
  return BigInt(t);
}

function _ler_real(t) {
  t = t.trim();
  if (!t) return null;
  if (t.includes(",") && !t.includes(".")) t = t.replace(/,/g, ".");
  t = t.replace(/_/g, "");
  if (!/^[+-]?([0-9]+\.?[0-9]*|\.[0-9]+)([eE][+-]?[0-9]+)?$/.test(t)) return null;
  return Number(t);
}

export function leia(mensagem) {
  return _ler(mensagem);
}

leia.inteiro = function (mensagem) {
  for (;;) {
    const l = _ler(mensagem);
    const n = _ler_inteiro(l);
    if (n !== null) return n;
    _escrever(`"${l.trim()}" não é um número inteiro. Tente de novo.\n`);
  }
};

leia.real = function (mensagem) {
  for (;;) {
    const l = _ler(mensagem);
    const x = _ler_real(l);
    if (x !== null) return x;
    _escrever(`"${l.trim()}" não é um número. Tente de novo.\n`);
  }
};

leia.inteiros = function (mensagem) {
  for (;;) {
    const l = _ler(mensagem);
    const v = l.split(/[\s,;]+/).filter((p) => p).map(_ler_inteiro);
    if (v.every((x) => x !== null)) return v;
    _escrever("Digite números inteiros separados por espaço. Tente de novo.\n");
  }
};

leia.reais = function (mensagem) {
  for (;;) {
    const l = _ler(mensagem);
    const v = l.split(/[\s;]+/).filter((p) => p).map(_ler_real);
    if (v.every((x) => x !== null)) return v;
    _escrever("Digite números separados por espaço. Tente de novo.\n");
  }
};

// ----- números ------------------------------------------------------------------------

function _arredondar_meio(y) {
  return Math.sign(y) * Math.floor(Math.abs(y) + 0.5);
}

/** O real `x`, já sem a parte fracionária, como inteiro de 64 bits. */
function _para_inteiro(x, o_que) {
  if (!(x >= -(2 ** 63) && x < 2 ** 63)) throw new ErroDeConversao(`${o_que}: ${_real(x)} não cabe num inteiro`);
  return BigInt(x);
}

export function inteiro(v) {
  if (typeof v === "boolean") return v ? 1n : 0n;
  if (typeof v === "bigint") return v;
  if (typeof v === "number") return _para_inteiro(Math.trunc(v), "inteiro()");
  if (v instanceof Caractere) {
    if (/^[0-9]$/.test(v.c)) return BigInt(v.c);
    throw new ErroDeConversao(`o caractere \`${v.c}\` não é um dígito`);
  }
  if (typeof v === "string") {
    const n = _ler_inteiro(v);
    if (n === null) throw new ErroDeConversao(`não dá para converter ${_debug(v)} em inteiro`);
    return n;
  }
  if (v === null || v === undefined) throw new ErroDeNulo("inteiro() de um valor nulo");
  throw _errado("inteiro() converte números, textos, caracteres e lógicos", v);
}

const _errado = (o_que, v) => new ErroDeTipo(`${o_que}, mas recebeu ${tipo_de(v)}`);
const _vazia = (o_que) => new Erro(`${o_que}: a coleção está vazia`);
const _SO_FIXOS = "só valores que não mudam: números, textos, tuplas, registros";
inteiro.de = (t) => (typeof t === "string" ? _ler_inteiro(t) : null);
inteiro.maximo = 9223372036854775807n;
inteiro.minimo = -9223372036854775808n;
export const longo = inteiro;
export const inteiroGrande = inteiro;

// Tipos com tamanho do C# (int, short, byte...): a faixa de cada um e a
// conferência antes de guardar, como a máquina do Gandr (erro E3026).
const _FAIXAS = {
  int: [-2147483648n, 2147483647n, 32],
  short: [-32768n, 32767n, 16],
  byte: [0n, 255n, 8],
  sbyte: [-128n, 127n, 8],
  ushort: [0n, 65535n, 16],
  uint: [0n, 4294967295n, 32],
};
const _FLOAT_MAXIMO = 3.4028234663852886e38;

export function confere_faixa(tipo, v, profundidade = 0) {
  if (v === null || v === undefined) return v;
  if (profundidade > 0) {
    if (Array.isArray(v)) for (const x of v) confere_faixa(tipo, x, profundidade - 1);
    return v;
  }
  if (tipo === "float") {
    if (typeof v === "number" && Number.isFinite(v) && Math.abs(v) > _FLOAT_MAXIMO) {
      throw new ErroAritmetico(`estouro: ${_real(v)} não cabe em float (até cerca de 3.4e38)`);
    }
    return v;
  }
  const f = _FAIXAS[tipo];
  if (!f || typeof v !== "bigint") return v;
  if (v < f[0] || v > f[1]) {
    throw new ErroAritmetico(`estouro: ${v} não cabe em ${tipo} (${f[0]} a ${f[1]})`);
  }
  return v;
}

export function com_tamanho(tipo, v) {
  const real_ = tipo === "float" || tipo === "double";
  return confere_faixa(tipo, real_ ? real(v) : inteiro(v));
}

export function real(v) {
  if (typeof v === "bigint") return Number(v);
  if (typeof v === "number") return v;
  if (typeof v === "string") {
    const x = _ler_real(v);
    if (x === null) throw new ErroDeConversao(`não dá para converter ${_debug(v)} em real`);
    return x;
  }
  if (v === null || v === undefined) throw new ErroDeNulo("real() de um valor nulo");
  throw _errado("real() converte números e textos", v);
}
real.de = (t) => (typeof t === "string" ? _ler_real(t) : null);
export const numero = real;

export function caractere(codigo) {
  const n = Number(codigo);
  if (!(n >= 0 && n <= 0x10ffff) || (n >= 0xd800 && n <= 0xdfff)) {
    throw new ErroDeConversao(`${codigo} não é um código de caractere válido`);
  }
  return car(String.fromCodePoint(n));
}

export function logico(v) {
  if (typeof v === "boolean") return v;
  if (typeof v === "bigint") return v !== 0n;
  if (typeof v === "string") {
    const t = v.trim().normalize("NFD").replace(/\p{Mn}/gu, "").toLowerCase();
    if (["verdadeiro", "sim", "v"].includes(t)) return true;
    if (["falso", "nao", "f"].includes(t)) return false;
    throw new ErroDeConversao(`não dá para converter ${_debug(v)} em lógico`);
  }
  if (v === null || v === undefined) throw new ErroDeNulo("lógico() de um valor nulo");
  throw _errado("lógico() converte lógicos, inteiros e textos", v);
}

export function formatar(x, casas_ = null, largura = null) {
  x = _num(x);
  let s;
  if (casas_ === null || casas_ === undefined) s = _real(x).replace(".", ",");
  else s = _fixo(x, Math.max(0, Math.min(20, Number(casas_)))).replace(".", ",");
  if (largura !== null && largura !== undefined && Number(largura) > s.length) s = " ".repeat(Number(largura) - s.length) + s;
  return s;
}

export function absoluto(x) {
  return typeof x === "bigint" ? (x < 0n ? -x : x) : Math.abs(_num(x));
}

export function arredondar(x, casas_ = null) {
  x = _num(x);
  const casas = Math.max(-15, Math.min(15, Number(casas_ ?? 0)));
  if (!Number.isFinite(x)) return x;
  if (casas >= 0) return Number(_fixo(x, casas));
  const f = 10 ** casas;
  return _arredondar_meio(x * f) / f;
}

export function raiz(x) {
  x = _num(x);
  if (x < 0) throw new ErroAritmetico("raiz de número negativo: " + _real(x));
  return Math.sqrt(x);
}

export function potencia(base, expoente) {
  return _num(base) ** _num(expoente);
}

function _extremo(valores, chave, maior_) {
  if (valores.length === 1 && Array.isArray(valores[0]) && !(valores[0] instanceof Tupla)) valores = valores[0];
  if (valores.length === 0) throw _vazia(maior_ ? "maximo" : "minimo");
  let melhor = valores[0];
  let km = chave ? chave(melhor) : melhor;
  for (const v of valores.slice(1)) {
    const k = chave ? chave(v) : v;
    if (maior_ ? menor(km, k, true, tipo_de) : menor(k, km, false, tipo_de)) {
      melhor = v;
      km = k;
    }
  }
  return melhor;
}

export function maximo(...args) {
  const [valores, o] = _separar(args);
  return _extremo(valores, o.chave, true);
}

export function minimo(...args) {
  const [valores, o] = _separar(args);
  return _extremo(valores, o.chave, false);
}

/** O inteiro vira real; o resto (o nulo, por exemplo) fica como está. */
export const como_real = (x) => (typeof x === "bigint" ? Number(x) : x);

/** A função `f`, que recebe em real os argumentos das posições `quais` (e de `resto` em diante). */
export const com_reais = (f, quais, resto = Infinity) => (...args) =>
  f(...args.map((x, i) => (quais.includes(i) || i >= resto ? como_real(x) : x)));

/** Chama um valor que pode ser uma classe (e aí cria um objeto dela) ou um objeto com `operador chamar`. */
export function chamar(f, ...args) {
  if (f === null || f === undefined) throw new ErroDeNulo("chamada de um valor nulo");
  if (typeof f.$chamar === "function") return f.$chamar(...args);
  if (typeof f !== "function") throw new ErroDeTipo(`${nome_tipo(f)} não é uma função`);
  if (!/^class\b/.test(Function.prototype.toString.call(f))) return f(...args);
  return new f(...args.map((x, i) => (f._reais?.includes(i) ? como_real(x) : x)));
}

function _vetor(v) {
  if (!Array.isArray(v) || v instanceof Tupla) throw new ErroDeTipo(`esperava vetor, mas recebeu ${nome_tipo(v)}`);
  return v;
}

export function somar(valores, total = 0n) {
  for (const v of _vetor(valores)) total = soma(total, v);
  return total;
}

// ----- coleções -----------------------------------------------------------------------

export function tamanho(v) {
  if (v === null || v === undefined) throw new ErroDeNulo("tamanho de um valor nulo");
  if (typeof v === "string") return BigInt(_grafemas(v).length);
  if (Array.isArray(v)) return BigInt(v.length);
  if (v.size !== undefined) return BigInt(v.size);
  if (typeof v.tamanho === "function") return v.tamanho();
  throw new ErroDeTipo(`tamanho mede textos e coleções, mas recebeu ${nome_tipo(v)}`);
}

export function clonar(v, feitos = new Map()) {
  if (v === null || typeof v !== "object") return v;
  if (feitos.has(v)) return feitos.get(v);
  if (v instanceof Tupla) return tup(...v.map((x) => clonar(x, feitos)));
  if (Array.isArray(v)) {
    const r = [];
    feitos.set(v, r);
    for (const x of v) r.push(clonar(x, feitos));
    return r;
  }
  if (v instanceof Dicionario) {
    const d = new Dicionario();
    feitos.set(v, d);
    for (const [k, x] of v) d.set(k, clonar(x, feitos));
    return d;
  }
  if (v instanceof Conjunto) return new Conjunto(v);
  return v;
}

function _inteiro(n) {
  if (typeof n !== "bigint") throw new ErroDeTipo(`esperava inteiro, mas recebeu ${nome_tipo(n)}`);
}

export function vetor(n, valor = null) {
  _inteiro(n);
  if (n < 0) throw new ErroAritmetico(`tamanho negativo para vetor: ${n}`);
  const r = [];
  for (let i = 0; i < Number(n); i++) r.push(clonar(valor, new Map()));
  return r;
}

function _comparador(f) {
  if (f === null || f === undefined) {
    return (a, b) => (menor(a, b, false, tipo_de) ? -1 : menor(b, a, false, tipo_de) ? 1 : 0);
  }
  return (a, b) => Number(f(a, b));
}

export function ordenado(valores, chave = null) {
  const v = [..._vetor(valores)];
  if (chave === null || chave === undefined) return v.sort(_comparador(null));
  const c = _comparador(null);
  return v.sort((a, b) => c(chave(a), chave(b)));
}

export function ordenar(valores, comparador = null) {
  valores.sort(_comparador(comparador));
  return valores;
}

export function mapear(valores, f) {
  return Array.from(iterar(valores), (x) => f(x));
}

export function filtrar(valores, f) {
  return Array.from(iterar(valores)).filter((x) => f(x));
}
export const filtrarPor = filtrar;

export function reduzir(valores, f, inicial) {
  let acc = inicial;
  for (const x of iterar(valores)) acc = f(acc, x);
  return acc;
}

export function algum(valores, f) {
  for (const x of iterar(valores)) if (f(x)) return true;
  return false;
}

export function todos(valores, f) {
  for (const x of iterar(valores)) if (!f(x)) return false;
  return true;
}
export const todosEmCondicao = todos;

export function enumerar(valores) {
  return Array.from(iterar(valores), (x, i) => tup(BigInt(i), x));
}

export function zipar(a, b) {
  const va = Array.from(iterar(a));
  const vb = Array.from(iterar(b));
  const r = [];
  for (let i = 0; i < va.length && i < vb.length; i++) r.push(tup(va[i], vb[i]));
  return r;
}

export function mesmo(a, b) {
  return a === b;
}

export function encontrar(valores, f) {
  for (const x of iterar(valores)) if (f(x)) return x;
  return null;
}
export const primeiroEmCondicao = encontrar;

export function encontrarIndice(valores, f) {
  let i = 0n;
  for (const x of iterar(valores)) {
    if (f(x)) return i;
    i++;
  }
  return null;
}

export function encontrarUltimo(valores, f) {
  const v = Array.from(iterar(valores));
  for (let i = v.length - 1; i >= 0; i--) if (f(v[i])) return v[i];
  return null;
}

export function encontrarUltimoIndice(valores, f) {
  const v = Array.from(iterar(valores));
  for (let i = v.length - 1; i >= 0; i--) if (f(v[i])) return BigInt(i);
  return null;
}

export function paraCada(valores, f) {
  for (const x of iterar(valores)) f(x);
}

export function inverter(valores) {
  if (typeof valores === "string") return _grafemas(valores).reverse().join("");
  if (valores instanceof Tupla) return tup(...Array.from(valores).reverse());
  if (!Array.isArray(valores)) throw _errado("inverter recebe um vetor ou um texto", valores);
  return [...valores].reverse();
}

export function incluido(valores, item) {
  return em(item, valores);
}

// Chama o método `nome` da biblioteca escolhido pelo tipo do valor (para `qualquer`).
export function metodo(o, nome, ...args) {
  const f = _eu[texto_semAcentos(tipo_de(o)) + "_" + texto_semAcentos(nome)];
  if (typeof f === "function") return f(o, ...args);
  if (!(o instanceof Objeto) && typeof _eu[nome] === "function") return _eu[nome](o, ...args);
  if (o === null || o === undefined) throw new ErroDeNulo(`o valor é nulo; não dá para chamar \`${nome}\``);
  if (typeof o[nome] !== "function") throw new ErroDeTipo(`${nome_tipo(o)} não tem o método \`${nome}\``);
  return o[nome](...args);
}

export function tipo_de(v, estatico = null) {
  if (estatico !== null) return estatico;
  if (v === null || v === undefined) return "nulo";
  if (typeof v === "boolean") return "lógico";
  if (typeof v === "bigint") return "inteiro";
  if (typeof v === "number") return "real";
  if (typeof v === "string") return "texto";
  if (v instanceof Caractere) return "caractere";
  if (v instanceof Tupla) return "tupla";
  if (Array.isArray(v)) return "vetor";
  if (v instanceof Dicionario) return "dicionário";
  if (v instanceof Conjunto) return "conjunto";
  if (v instanceof Intervalo) return "intervalo";
  if (v instanceof Regex) return "regex";
  if (v instanceof Correspondencia) return "correspondência";
  if (typeof v === "function") return "função";
  if (v instanceof Objeto) return nomeDaClasse(v.constructor);
  return typeof v;
}

/** O nome do tipo nas mensagens das contas e das comparações. */
function nome_tipo(v) {
  if (v instanceof Objeto) return "objeto";
  return typeof v === "function" && v.prototype instanceof Objeto ? "classe" : tipo_de(v);
}

export function e_tipo(v, nome) {
  return tipo_de(v) === nome;
}

export function memorizar(f, nome = f.name) {
  const guardado = new Map();
  const memorizada = function (...args) {
    const chave = args.length === 1 && typeof args[0] !== "object" ? args[0] : texto(tup(...args), true);
    if (!guardado.has(chave)) guardado.set(chave, f.apply(this, args));
    return guardado.get(chave);
  };
  Object.defineProperty(memorizada, "name", { value: nome });
  return memorizada;
}

// O valor regex do Gandr: guarda o padrão e as opções como foram escritos.
const _PALAVRA = "\\p{L}\\p{N}\\p{M}_";

function _padrao_js(p) {
  // \w e \b do Gandr valem para letras acentuadas: com a opção u, viram classes Unicode
  let r = "";
  let naClasse = false;
  for (let i = 0; i < p.length; i++) {
    const c = p[i];
    if (c === "\\" && i + 1 < p.length) {
      const d = p[i + 1];
      i++;
      if (d === "w") r += naClasse ? _PALAVRA : `[${_PALAVRA}]`;
      else if (d === "W" && !naClasse) r += `[^${_PALAVRA}]`;
      else if (d === "b" && !naClasse) r += `(?:(?<=[${_PALAVRA}])(?![${_PALAVRA}])|(?<![${_PALAVRA}])(?=[${_PALAVRA}]))`;
      else if (d === "B" && !naClasse) r += `(?:(?<=[${_PALAVRA}])(?=[${_PALAVRA}])|(?<![${_PALAVRA}])(?![${_PALAVRA}]))`;
      else if (d === "d") r += naClasse ? "0-9" : "[0-9]";
      else if (/[A-Za-z0-9^$\\.*+?()[\]{}|\/]/.test(d) || (naClasse && d === "-")) r += "\\" + d;
      else r += d;
      continue;
    }
    if (naClasse) {
      if (c === "]") naClasse = false;
    } else if (c === "[") {
      naClasse = true;
      if (p[i + 1] === "^") {
        r += "[^";
        i++;
        continue;
      }
    }
    r += c;
  }
  return r;
}

export class Regex {
  constructor(padrao, opcoes = "") {
    if (opcoes === null || opcoes === undefined || opcoes === AUSENTE) opcoes = "";
    for (const c of opcoes) if (!"ims".includes(c)) throw new Erro(`expressão regular inválida: opção desconhecida \`${c}\`: as opções são i, m e s`);
    this.padrao = padrao;
    this.opcoes = [..."ims"].filter((c) => opcoes.includes(c)).join("");
    try {
      this.re = new RegExp(_padrao_js(padrao), this.opcoes + "gu");
      this.inteira = new RegExp("(?:" + _padrao_js(padrao) + ")(?![\\s\\S])", this.opcoes + "yu");
    } catch (e) {
      throw new Erro("expressão regular inválida: " + e.message);
    }
    this.nomes = [...padrao.matchAll(/\(\?<([A-Za-z_\p{L}][\p{L}\p{N}_]*)>/gu)].map((m) => m[1]);
    this.grupos = new RegExp("|" + this.re.source, "u").exec("").length - 1;
  }
  $igual(outro) {
    return outro instanceof Regex && outro.padrao === this.padrao && outro.opcoes === this.opcoes;
  }
  toString() {
    return "r/" + this.padrao.replaceAll("/", "\\/") + "/" + this.opcoes;
  }
  *_todas(alvo) {
    this.re.lastIndex = 0;
    yield* alvo.matchAll(this.re);
  }
}

export class Correspondencia {
  constructor(m, alvo) {
    this._m = m;
    const ini = m.index;
    const fim = m.index + m[0].length;
    this._ini = _grafemas(alvo.slice(0, ini)).length;
    this._fim = this._ini + _grafemas(alvo.slice(ini, fim)).length;
    if (ini === fim) this._fim = this._ini;
  }
  toString() {
    return `<correspondência ${_debug(this._m[0])} em ${this._ini}..${this._fim}>`;
  }
}

export function regex(padrao, opcoes = "") {
  return new Regex(padrao, opcoes);
}

function _como_regex(x) {
  if (x instanceof Regex) return x;
  if (typeof x !== "string") throw _errado("esperava uma expressão regular (regex) ou um texto com o padrão", x);
  return new Regex(x);
}

export function regex_corresponde(r, alvo) {
  r.inteira.lastIndex = 0;
  return r.inteira.test(alvo);
}
export function regex_buscar(r, alvo) {
  for (const m of r._todas(alvo)) return new Correspondencia(m, alvo);
  return null;
}
export const regex_buscarTodos = (r, alvo) => Array.from(r._todas(alvo), (m) => new Correspondencia(m, alvo));

function _expandir(r, m, modelo) {
  let s = "";
  let i = 0;
  const g = (k) => (m[k] === undefined ? "" : m[k]);
  while (i < modelo.length) {
    const c = modelo[i];
    if (c === "$" && i + 1 < modelo.length) {
      const d = modelo[i + 1];
      if (d === "$") {
        s += "$";
        i += 2;
        continue;
      }
      if (d >= "0" && d <= "9") {
        let j = i + 1;
        let k = 0;
        while (j < modelo.length && modelo[j] >= "0" && modelo[j] <= "9" && k * 10 + Number(modelo[j]) <= r.grupos) {
          k = k * 10 + Number(modelo[j]);
          j++;
        }
        if (j === i + 1) throw new Erro(`expressão regular inválida: $${d} se refere a um grupo que não existe`);
        s += g(k);
        i = j;
        continue;
      }
      if (d === "{" || d === "<") {
        const fecha = d === "{" ? "}" : ">";
        const f = modelo.indexOf(fecha, i + 2);
        if (f >= 0) {
          const nome = modelo.slice(i + 2, f);
          if (/^\d+$/.test(nome) && Number(nome) <= r.grupos) s += g(Number(nome));
          else if (r.nomes.includes(nome)) s += m.groups[nome] === undefined ? "" : m.groups[nome];
          else throw new Erro(`expressão regular inválida: não existe grupo chamado \`${nome}\` para $${d}${nome}${fecha}`);
          i = f + 1;
          continue;
        }
      }
    }
    s += c;
    i++;
  }
  return s;
}

export function regex_substituirTodos(r, alvo, novo) {
  if (typeof novo !== "string" && typeof novo !== "function") {
    throw _errado("o substituto precisa ser um texto ou uma função", novo);
  }
  let s = "";
  let ultimo = 0;
  for (const m of r._todas(alvo)) {
    s += alvo.slice(ultimo, m.index);
    s += typeof novo === "string" ? _expandir(r, m, novo) : texto(novo(m[0]));
    ultimo = m.index + m[0].length;
  }
  return s + alvo.slice(ultimo);
}

export function regex_dividir(r, alvo) {
  const partes = [];
  let ultimo = 0;
  for (const m of r._todas(alvo)) {
    const fim = m.index + m[0].length;
    if (m.index === fim && (m.index === 0 || m.index === alvo.length)) continue;
    partes.push(alvo.slice(ultimo, m.index));
    ultimo = fim;
  }
  partes.push(alvo.slice(ultimo));
  return partes;
}
export const regex_padrao = (r) => r.padrao;
export const regex_opcoes = (r) => r.opcoes;
export const regex_nomes = (r) => r.nomes.slice();

export const correspondencia_texto = (m) => m._m[0];
export const correspondencia_inicio = (m) => BigInt(m._ini);
export const correspondencia_fim = (m) => BigInt(m._fim);
export function correspondencia_grupo(m, qual = null) {
  if (qual === null || qual === undefined || qual === AUSENTE) return m._m[0];
  if (typeof qual === "string") {
    if (!m._m.groups || !(qual in m._m.groups)) throw new ErroDeChave(`não existe grupo chamado ${_debug(qual)}`);
    return m._m.groups[qual] === undefined ? null : m._m.groups[qual];
  }
  if (typeof qual !== "bigint") throw _errado("o grupo é escolhido por número ou por nome", qual);
  const n = m._m.length - 1;
  const k = Number(qual);
  if (k < 0 || k > n) throw new ErroDeIndice(`a expressão tem ${n} grupo${n === 1 ? "" : "s"}; o grupo ${k} não existe`);
  return m._m[k] === undefined ? null : m._m[k];
}
export const correspondencia_grupos = (m) => m._m.slice(1).map((x) => (x === undefined ? null : x));
export function correspondencia_nomeados(m) {
  const d = new Dicionario();
  for (const [k, v] of Object.entries(m._m.groups || {})) d.set(k, v === undefined ? null : v);
  return d;
}

export const texto_corresponde = (t, e) => regex_corresponde(_como_regex(e), t);
export const texto_buscar = (t, e) => regex_buscar(_como_regex(e), t);
export const texto_buscarTodos = (t, e) => Array.from(_como_regex(e)._todas(t), (m) => m[0]);

// ----- aleatório ----------------------------------------------------------------------

let _semente = null;

function _aleatorio() {
  if (_semente === null) return Math.random();
  // gerador simples e reproduzível (mulberry32) depois de `aleatório.semente`
  _semente = (_semente + 0x6d2b79f5) | 0;
  let t = _semente;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

export const aleatorio = {
  inteiro(min, max) {
    if (min > max) throw new ErroAritmetico(`sorteio entre ${min} e ${max}: o mínimo é maior que o máximo`);
    const a = Number(min);
    const b = Number(max);
    return BigInt(a + Math.floor(_aleatorio() * (b - a + 1)));
  },
  real() {
    return _aleatorio();
  },
  escolher(valores) {
    const v = Array.from(iterar(valores));
    if (v.length === 0) throw _vazia("aleatorio.escolher");
    return v[Math.floor(_aleatorio() * v.length)];
  },
  semente(s) {
    _semente = Number(BigInt.asIntN(32, BigInt(s)));
  },
  embaralhar(valores) {
    for (let i = valores.length - 1; i > 0; i--) {
      const j = Math.floor(_aleatorio() * (i + 1));
      [valores[i], valores[j]] = [valores[j], valores[i]];
    }
  },
  amostra(valores, quantidade) {
    const v = Array.from(iterar(valores));
    if (quantidade < 0 || quantidade > v.length) {
      throw new ErroAritmetico(`amostra de ${quantidade} elementos de um vetor com ${v.length}`);
    }
    aleatorio.embaralhar(v);
    return v.slice(0, Number(quantidade));
  },
};
export const aleatorioEntre = aleatorio.inteiro;

// ----- matemática ---------------------------------------------------------------------

function _mdc(a, b) {
  a = a < 0n ? -a : a;
  b = b < 0n ? -b : b;
  while (b !== 0n) [a, b] = [b, a % b];
  return a;
}

function _fatorial(n) {
  if (n < 0n) throw new ErroAritmetico("fatorial de número negativo");
  let r = 1n;
  for (let i = 2n; i <= n; i++) r *= i;
  return r;
}

function _e_primo(n) {
  n = BigInt(n);
  if (n < 2n) return false;
  if (n < 4n) return true;
  if (n % 2n === 0n || n % 3n === 0n) return false;
  for (let i = 5n; i * i <= n; i += 6n) if (n % i === 0n || n % (i + 2n) === 0n) return false;
  return true;
}

function _combinacoes_de(v, k, ini, atual, r) {
  if (atual.length === k) {
    r.push(atual.slice());
    return;
  }
  for (let i = ini; i < v.length; i++) {
    atual.push(v[i]);
    _combinacoes_de(v, k, i + 1, atual, r);
    atual.pop();
  }
}

function _permutacoes_de(v) {
  if (v.length <= 1) return [v.slice()];
  const r = [];
  v.forEach((x, i) => {
    for (const p of _permutacoes_de(v.slice(0, i).concat(v.slice(i + 1)))) r.push([x, ...p]);
  });
  return r;
}

function _existe(x, o_que) {
  if (Number.isNaN(x)) throw new ErroDeConversao(`${o_que}: o resultado não é um número`);
  return x;
}

function _arranjo(n, k) {
  if (n < 0n || k < 0n) throw new ErroAritmetico(`arranjo(${n}, ${k}): os números não podem ser negativos`);
  if (k > n) return 0n;
  let r = 1n;
  for (let i = 0n; i < k; i++) r *= n - i;
  return r;
}

function _combinacao(n, k) {
  if (n < 0n || k < 0n) throw new ErroAritmetico(`combinação(${n}, ${k}): os números não podem ser negativos`);
  if (k > n) return 0n;
  if (n - k < k) k = n - k;
  let r = 1n;
  for (let i = 0n; i < k; i++) r = (r * (n - i)) / (i + 1n);
  return r;
}

export const matematica = {
  pi: Math.PI,
  e: Math.E,
  infinito: Infinity,
  raiz: (x) => {
    if (x < 0) throw new ErroDeConversao(`raiz de número negativo (${_real(_num(x))})`);
    return Math.sqrt(_num(x));
  },
  potencia: (a, b) => _existe(potencia(a, b), "potencia"),
  seno: (x) => Math.sin(_num(x)),
  cosseno: (x) => Math.cos(_num(x)),
  tangente: (x) => Math.tan(_num(x)),
  arcoSeno: (x) => _existe(Math.asin(_num(x)), "arcoSeno"),
  arcoCosseno: (x) => _existe(Math.acos(_num(x)), "arcoCosseno"),
  arcoTangente: (x) => Math.atan(_num(x)),
  arcoTangente2: (y, x) => Math.atan2(_num(y), _num(x)),
  log: (x) => _existe(Math.log(_num(x)), "log"),
  log10: (x) => _existe(Math.log10(_num(x)), "log10"),
  log2: (x) => _existe(Math.log2(_num(x)), "log2"),
  exp: (x) => Math.exp(_num(x)),
  piso: (x) => _para_inteiro(Math.floor(_num(x)), "piso"),
  teto: (x) => _para_inteiro(Math.ceil(_num(x)), "teto"),
  arredondar,
  absoluto: (x) => Math.abs(_num(x)),
  radianos: (x) => (_num(x) * Math.PI) / 180,
  graus: (x) => (_num(x) * 180) / Math.PI,
  mdc: _mdc,
  mmc: (a, b) => (a === 0n || b === 0n ? 0n : absoluto(a * b) / _mdc(a, b)),
  fatorial: _fatorial,
  permutacao: (n) => _arranjo(n, n),
  combinacao: _combinacao,
  arranjo: _arranjo,
  fibonacci: (n) => {
    if (n < 0n) throw new ErroAritmetico(`fibonacci(${n}): a posição não pode ser negativa`);
    let a = 0n;
    let b = 1n;
    for (let i = 0n; i < n; i++) [a, b] = [b, a + b];
    return a;
  },
  ePrimo: _e_primo,
  primos: (limite) => {
    if (limite > 10000000n) throw new ErroAritmetico(`primos até ${limite}: o limite é 10.000.000`);
    const r = [];
    for (let i = 2n; i <= limite; i++) if (_e_primo(i)) r.push(i);
    return r;
  },
  bhaskara: (a, b, c) => {
    [a, b, c] = [_num(a), _num(b), _num(c)];
    if (a === 0) throw new ErroAritmetico("bhaskara com a = 0: a equação não é do segundo grau");
    const d = b * b - 4 * a * c;
    if (d < 0) return [];
    if (d === 0) return [-b / (2 * a) + 0];
    const r1 = (-b - Math.sqrt(d)) / (2 * a);
    const r2 = (-b + Math.sqrt(d)) / (2 * a);
    return [Math.min(r1, r2), Math.max(r1, r2)];
  },
  hipotenusa: (a, b) => Math.hypot(_num(a), _num(b)),
  combinacoes: (v, k) => {
    if (k < 0n) throw new ErroAritmetico(`combinações de ${k} elementos: o tamanho não pode ser negativo`);
    const itens = Array.from(iterar(v));
    const total = _combinacao(BigInt(itens.length), k);
    if (total > 1000000n) throw new ErroAritmetico(`seriam ${total} combinações; o limite é 1000000`);
    const r = [];
    _combinacoes_de(itens, Number(k), 0, [], r);
    return r;
  },
  permutacoes: (v) => {
    const itens = Array.from(iterar(v));
    if (itens.length > 9) {
      throw new ErroAritmetico(
        `um vetor com ${itens.length} elementos tem permutações demais para listar (o limite é 9 elementos)`,
      );
    }
    return _permutacoes_de(itens);
  },
};

// ----- tempo e sistema ----------------------------------------------------------------

const _inicio = Date.now();

export const tempo = {
  agora: () => Date.now() / 1000,
  milissegundos: () => BigInt(Date.now() - _inicio),
  dormir: (ms) => {
    const fim = Date.now() + Number(ms);
    while (Date.now() < fim) {
      // espera ativa: o JavaScript não tem uma pausa síncrona
    }
  },
};

export const sistema = {
  argumentos: () => (_node ? globalThis.process.argv.slice(2) : []),
  sair: (codigo = 0n) => {
    _descarregar();
    if (_node) globalThis.process.exit(Number(codigo));
    throw new Erro("sistema.sair");
  },
  plataforma: () => (_node ? globalThis.process.platform : "navegador"),
  escreverErro: (...valores) => {
    const t = valores.map((v) => texto(v)).join(" ");
    if (_node) globalThis.process.stderr.write(t + "\n");
    else console.error(t);
  },
};

// ----- métodos dos tipos da biblioteca (receptor_nome) --------------------------------

function _limites(n, inicio, fim) {
  let a = inicio === undefined || inicio === null ? 0 : Number(inicio);
  let b = fim === undefined || fim === null ? n : Number(fim);
  if (a < 0) a += n;
  if (b < 0) b += n;
  return [Math.max(0, Math.min(n, a)), Math.max(0, Math.min(n, b))];
}

export const texto_tamanho = (t) => BigInt(_grafemas(t).length);
export const texto_vazio = (t) => t.length === 0;
export const texto_maiusculo = (t) => t.toUpperCase();
export const texto_minusculo = (t) => t.toLowerCase();
export const texto_tudoMaiusculo = texto_maiusculo;
export const texto_tudoMinusculo = texto_minusculo;
export const texto_aparar = (t) => t.trim();
export const texto_apararInicio = (t) => t.trimStart();
export const texto_apararFim = (t) => t.trimEnd();
export function texto_dividir(t, separador = null) {
  if (separador === null || separador === undefined) return t.split(/\s+/).filter((p) => p);
  if (separador === "") return _grafemas(t);
  if (separador instanceof Regex) return regex_dividir(separador, t);
  return t.split(separador);
}
export const texto_inclui = (t, parte) => t.includes(String(parte));
export const texto_contem = texto_inclui;
export const texto_comecaCom = (t, p) => t.startsWith(String(p));
export const texto_terminaCom = (t, s) => t.endsWith(String(s));
export function texto_substituir(t, a, n) {
  if (a === "") throw new ErroAritmetico("substituir: o texto a procurar está vazio");
  return t.split(String(a)).join(String(n));
}
export function texto_substituirTodos(t, a, n) {
  if (a instanceof Regex) return regex_substituirTodos(a, t, n);
  if (a === "") throw new ErroAritmetico("substituirTodos: o texto a procurar está vazio");
  if (typeof n === "string") return t.split(String(a)).join(n);
  return t.split(String(a)).map((p, i) => (i === 0 ? p : texto(n(a)) + p)).join("");
}
export function texto_fatiar(t, inicio, fim = null) {
  const g = _grafemas(t);
  const [a, b] = _limites(g.length, inicio, fim);
  return g.slice(a, b).join("");
}
export const texto_subtexto = texto_fatiar;
export const texto_caracteres = (t) => caracteres(t);
export const texto_grafemas = (t) => _grafemas(t);
export function texto_repetir(t, n) {
  _inteiro(n);
  if (n < 0) throw new ErroAritmetico(`repetir um número negativo de vezes: ${n}`);
  if (new TextEncoder().encode(t).length * Number(n) > 100000000) {
    throw new ErroAritmetico("o texto repetido ficaria grande demais");
  }
  return t.repeat(Number(n));
}
export const texto_inverter = (t) => _grafemas(t).reverse().join("");
export function texto_encontrar(t, parte) {
  const i = t.indexOf(String(parte));
  return i < 0 ? null : BigInt(_grafemas(t.slice(0, i)).length);
}
export function texto_encontrarUltimo(t, parte) {
  const i = t.lastIndexOf(String(parte));
  return i < 0 ? null : BigInt(_grafemas(t.slice(0, i)).length);
}
export function texto_contar(t, parte) {
  if (String(parte) === "") throw new ErroAritmetico("contar: o texto a procurar está vazio");
  return BigInt(t.split(String(parte)).length - 1);
}
export const texto_linhas = (t) => t.split(/\r?\n/).filter((l, i, v) => i < v.length - 1 || l !== "");
export const texto_eNumero = (t) => _ler_real(t) !== null;
export const texto_semAcentos = (t) => t.normalize("NFD").replace(/[̀-ͯ]/g, "");
export const texto_comparar = (t, o) => (t < String(o) ? -1n : t > String(o) ? 1n : 0n);
export const texto_concatenar = (t, ...partes) => t + partes.map((p) => texto(p)).join("");
export function texto_particao(t, sep) {
  if (sep === "") throw new ErroAritmetico("partição: o separador está vazio");
  const i = t.indexOf(sep);
  if (i < 0) return tup(t, "", "");
  return tup(t.slice(0, i), sep, t.slice(i + sep.length));
}
function _preencher(t, largura, p, esquerda, direita) {
  p = p === null || p === undefined ? " " : String(p);
  const letras = _grafemas(p).length;
  if (letras !== 1) {
    throw new ErroAritmetico(`o preenchimento precisa ser um caractere só, mas ${_debug(p)} tem ${letras}`);
  }
  const falta = Number(largura) - _grafemas(t).length;
  if (falta <= 0) return t;
  if (largura > 10000000) throw new ErroAritmetico("largura grande demais");
  const antes = esquerda && direita ? Math.floor(falta / 2) : esquerda ? falta : 0;
  return p.repeat(antes) + t + p.repeat(falta - antes);
}

export const texto_centralizar = (t, largura, p = " ") => _preencher(t, largura, p, true, true);
export const texto_preencherEsquerda = (t, largura, p = " ") => _preencher(t, largura, p, true, false);
export const texto_preencherDireita = (t, largura, p = " ") => _preencher(t, largura, p, false, true);
export const texto_eLetra = (t) => t.length > 0 && /^\p{L}+$/u.test(t);
export const texto_eDigito = (t) => /^[0-9]+$/.test(t);
export const texto_eEspaco = (t) => t.length > 0 && /^\s+$/.test(t);

export const caractere_eLetra = (c) => /^\p{L}$/u.test(c.c);
export const caractere_eDigito = (c) => /^[0-9]$/.test(c.c);
export const caractere_eEspaco = (c) => /^\s$/.test(c.c);
export const caractere_maiusculo = (c) => car(c.c.toUpperCase());
export const caractere_minusculo = (c) => car(c.c.toLowerCase());
export const caractere_codigo = (c) => BigInt(c.c.codePointAt(0));
export const caractere_comparar = (c, o) => texto_comparar(c.c, o.c);

export const inteiro_comparar = (n, o) => (n < o ? -1n : n > o ? 1n : 0n);
export const real_comparar = inteiro_comparar;
export const inteiro_ePar = (n) => n % 2n === 0n;
export const inteiro_eImpar = (n) => n % 2n !== 0n;
export const inteiro_ePrimo = _e_primo;
export const inteiro_absoluto = (n) => (n < 0n ? -n : n);
export const inteiro_paraBinario = (n) => n.toString(2);
export const inteiro_paraHexadecimal = (n) => n.toString(16).toUpperCase();
export const inteiro_formatar = (n, casas_ = null) => (casas_ === null || casas_ === undefined ? n.toString() : formatar(Number(n), casas_));
export const inteiro_raiz = (n) => raiz(n);
export function inteiro_potencia(n, e) {
  if (e < 0n) throw new ErroAritmetico(`expoente negativo em potência de inteiros: ${n}.potencia(${e})`);
  return n ** e;
}
export const inteiro_mdc = _mdc;
export const inteiro_mmc = (a, b) => matematica.mmc(a, b);
export function inteiro_limitar(n, a, b) {
  if (!(a <= b)) {
    throw new ErroAritmetico(`limitar(${texto(a)}, ${texto(b)}): o mínimo é maior que o máximo`);
  }
  return n < a ? a : n > b ? b : n;
}
export const real_limitar = inteiro_limitar;

export const real_arredondar = (x, casas_ = null) => arredondar(x, casas_);
export const real_arredondarParaBaixo = (x) => _para_inteiro(Math.floor(x), "arredondarParaBaixo");
export const real_arredondarParaCima = (x) => _para_inteiro(Math.ceil(x), "arredondarParaCima");
export const real_truncar = (x) => _para_inteiro(Math.trunc(x), "truncar");
export const real_absoluto = (x) => Math.abs(x);
export const real_formatar = (x, casas_ = null) => formatar(x, casas_);
export const real_raiz = (x) => raiz(x);
export const real_potencia = (x, e) => x ** _num(e);
export const real_eFinito = (x) => Number.isFinite(x);
export const real_eNaN = (x) => Number.isNaN(x);

export const vetor_tamanho = (v) => BigInt(v.length);
export const vetor_vazio = (v) => v.length === 0;
export function vetor_adicionar(v, ...itens) {
  v.push(...itens);
  return v;
}
export const vetor_empilhar = vetor_adicionar;
export const vetor_inserir = (v, p, item) => {
  if (p < 0 || p > v.length) {
    throw new ErroDeIndice(
      `posição ${p} inválida para inserir: o vetor tem ${v.length} elementos (posições 0 a ${v.length})`,
    );
  }
  v.splice(Number(p), 0, item);
};
export function vetor_remover(v, p) {
  const n = Number(p);
  if (n < 0 || n >= v.length) {
    throw new ErroDeIndice(`posição ${n} fora dos limites: o vetor tem ${v.length} elementos`);
  }
  return v.splice(n, 1)[0];
}
export function vetor_removerUltimo(v) {
  if (v.length === 0) throw _vazia("removerUltimo");
  return v.pop();
}
export function vetor_removerPrimeiro(v) {
  if (v.length === 0) throw _vazia("removerPrimeiro");
  return v.shift();
}
export const vetor_inclui = (v, item) => v.some((x) => igual(x, item));
export const vetor_contem = vetor_inclui;
export function vetor_indice(v, item) {
  const i = v.findIndex((x) => igual(x, item));
  return i < 0 ? null : BigInt(i);
}
export const vetor_contar = (v, item) => BigInt(v.filter((x) => igual(x, item)).length);
export const vetor_inverter = (v) => v.slice().reverse();
export const vetor_ordenar = (v, comparador = null) => {
  v.sort(_comparador(comparador));
};
export const vetor_ordenarPor = (v, chave) => {
  const c = _comparador(null);
  v.sort((a, b) => c(chave(a), chave(b)));
};
export const vetor_juntar = (v, sep = ", ") => v.map((x) => texto(x)).join(sep);
export function vetor_primeiro(v) {
  if (v.length === 0) throw _vazia("primeiro");
  return v[0];
}
export function vetor_ultimo(v) {
  if (v.length === 0) throw _vazia("ultimo");
  return v[v.length - 1];
}
export const vetor_copiar = (v) => v.slice();
export const vetor_limpar = (v) => {
  v.length = 0;
};
export function vetor_fatiar(v, inicio, fim = null) {
  const [a, b] = _limites(v.length, inicio, fim);
  return v.slice(a, b);
}
export const vetor_mapear = (v, f) => v.map((x) => f(x));
export const vetor_filtrar = (v, f) => v.filter((x) => f(x));
export const vetor_filtrarPor = vetor_filtrar;
export const vetor_reduzir = (v, f, inicial) => reduzir(v, f, inicial);
export const vetor_somar = (v, total) => somar(v, total);
export const vetor_maximo = (v) => _extremo([v], null, true);
export const vetor_minimo = (v) => _extremo([v], null, false);
export function vetor_media(v) {
  if (v.length === 0) throw _vazia("media");
  return _num(somar(v)) / v.length;
}
export const vetor_enumerar = (v) => enumerar(v);
export const vetor_algum = (v, f) => v.some((x) => f(x));
export const vetor_todos = (v, f) => v.every((x) => f(x));
export const vetor_trocar = (v, i, j) => {
  for (const p of [i, j]) if (p < 0 || p >= v.length) throw _fora(p, v.length, "vetor");
  [v[Number(i)], v[Number(j)]] = [v[Number(j)], v[Number(i)]];
};
export const vetor_concatenar = (v, ...outros) => v.concat(...outros.map((o) => Array.from(o)));
export const vetor_paraTupla = (v) => tup(...v);
export function vetor_embaralhar(v, semente = null) {
  if (semente === null || semente === undefined) return aleatorio.embaralhar(v);
  // com semente, a mesma ordem toda vez (sem mexer no gerador global)
  const antes = _semente;
  aleatorio.semente(semente);
  aleatorio.embaralhar(v);
  _semente = antes;
}
export function vetor_buscaBinaria(v, item) {
  let a = 0;
  let b = v.length - 1;
  while (a <= b) {
    const m = (a + b) >> 1;
    if (igual(v[m], item)) return BigInt(m);
    if (menor(v[m], item)) a = m + 1;
    else b = m - 1;
  }
  return null;
}
export function vetor_unicos(v) {
  const r = [];
  for (const x of v) if (!r.some((y) => igual(x, y))) r.push(x);
  return r;
}
export function vetor_agrupar(v, chave) {
  const d = new Dicionario();
  for (const x of v) {
    const k = chave(x);
    if (!d.has(k)) d.set(k, []);
    d.get(k).push(x);
  }
  return d;
}
export const vetor_agruparPor = (v, chave) => vetor_agrupar(v, chave);
export const vetor_distintos = (v) => vetor_unicos(v);
export function vetor_distintosPor(v, chave) {
  const r = [];
  const vistos = [];
  for (const x of v) {
    const k = chave(x);
    if (!vistos.some((y) => igual(y, k))) {
      vistos.push(k);
      r.push(x);
    }
  }
  return r;
}
export const vetor_uniao = (v, outro) => vetor_unicos([...v, ...outro]);
export const vetor_intersecao = (v, outro) => vetor_unicos(v.filter((x) => outro.some((y) => igual(x, y))));
export const vetor_exceto = (v, outro) => vetor_unicos(v.filter((x) => !outro.some((y) => igual(x, y))));
export function vetor_ordenadoPor(v, chave) {
  const c = _comparador(null);
  return [...v].sort((a, b) => c(chave(a), chave(b)));
}
export function vetor_ordenadoPorDecrescente(v, chave) {
  const c = _comparador(null);
  return [...v].sort((a, b) => c(chave(b), chave(a)));
}
function _quantidade(n, nome) {
  if (n < 0) throw new ErroAritmetico(`${nome}: a quantidade não pode ser negativa, mas é ${n}`);
  return Number(n);
}
export const vetor_pegar = (v, n) => v.slice(0, _quantidade(n, "pegar"));
export const vetor_pular = (v, n) => v.slice(_quantidade(n, "pular"));
function _prefixo(v, f) {
  let n = 0;
  while (n < v.length && f(v[n])) n++;
  return n;
}
export const vetor_pegarEnquanto = (v, f) => v.slice(0, _prefixo(v, f));
export const vetor_pularEnquanto = (v, f) => v.slice(_prefixo(v, f));
export const vetor_maximoPor = (v, chave) => _extremo([v], chave, true);
export const vetor_minimoPor = (v, chave) => _extremo([v], chave, false);
export const vetor_contarQuando = (v, f) => BigInt(v.filter((x) => f(x)).length);
export const vetor_achatar = (v) => v.flatMap((x) => (Array.isArray(x) ? x : [x]));
export function vetor_mapearEAchatar(v, f) {
  const r = [];
  for (const x of v) {
    const y = f(x);
    if (!Array.isArray(y)) throw new ErroDeTipo("mapearEAchatar: a função precisa devolver um vetor, mas recebeu " + tipo_de(y));
    r.push(...y);
  }
  return r;
}
export function vetor_paraDicionario(v, chave, valor = null) {
  const d = new Dicionario();
  for (const x of v) {
    const k = chave(x);
    if (d.has(k)) throw new ErroAritmetico("paraDicionário: a chave `" + texto(k) + "` aparece mais de uma vez");
    d.set(k, valor ? valor(x) : x);
  }
  return d;
}
function _positivo(n, o_que) {
  if (n <= 0) throw new ErroAritmetico(`${o_que} precisa ser maior que zero, mas é ${n}`);
  return Number(n);
}

export function vetor_janelas(v, n) {
  n = _positivo(n, "o tamanho da janela");
  const r = [];
  for (let i = 0; i + n <= v.length; i++) r.push(v.slice(i, i + n));
  return r;
}
export function vetor_pedacos(v, n) {
  n = _positivo(n, "o tamanho do pedaço");
  const r = [];
  for (let i = 0; i < v.length; i += n) r.push(v.slice(i, i + n));
  return r;
}
export const vetor_zipar = (v, o) => zipar(v, o);
export const vetor_encontrar = encontrar;
export const vetor_encontrarIndice = encontrarIndice;
export const vetor_encontrarUltimo = encontrarUltimo;
export const vetor_encontrarUltimoIndice = encontrarUltimoIndice;
export const vetor_paraCada = paraCada;

export const dicionario_tamanho = (d) => BigInt(d.size);
export const dicionario_vazio = (d) => d.size === 0;
export const dicionario_chaves = (d) => [...d.keys()];
export const dicionario_valores = (d) => [...d.values()];
export const dicionario_itens = (d) => [...d.entries()];
export const dicionario_contem = (d, k) => d.has(k);
export const dicionario_obter = (d, k, se_ausente = null) => d.obter(k, se_ausente);
export const dicionario_remover = (d, k) => d.delete(k);
export const dicionario_limpar = (d) => d.clear();
export function dicionario_mesclar(d, outro) {
  const r = new Dicionario(d.entries());
  for (const [k, v] of outro) r.set(k, v);
  return r;
}
export const dicionario_concatenar = dicionario_mesclar;
export function dicionario_definirSeAusente(d, k, v) {
  if (!d.has(k)) d.set(k, v);
  return d.get(k);
}
export const dicionario_contar = (d, valor) => BigInt([...d.values()].filter((x) => igual(x, valor)).length);

export const tupla_tamanho = (t) => BigInt(t.length);
export const tupla_paraVetor = (t) => Array.from(t);
export const tupla_paraTexto = (t) => texto(t);

export const intervalo_paraVetor = (iv) => Array.from(iv);
export const intervalo_tamanho = (iv) => BigInt(iv.size);

export const conjunto_tamanho = (c) => BigInt(c.size);
export const conjunto_vazio = (c) => c.size === 0;
export const conjunto_adicionar = (c, x) => {
  c.adicionar(x);
};
export const conjunto_remover = (c, x) => c.delete(x);
export const conjunto_contem = (c, x) => c.has(x);
export const conjunto_uniao = (c, o) => new Conjunto([...c, ...o]);
export const conjunto_intersecao = (c, o) => new Conjunto([...c].filter((x) => o.has(x)));
export const conjunto_diferenca = (c, o) => new Conjunto([...c].filter((x) => !o.has(x)));
export const conjunto_diferencaSimetrica = (c, o) => new Conjunto([...[...c].filter((x) => !o.has(x)), ...[...o].filter((x) => !c.has(x))]);
export const conjunto_eSubconjunto = (c, o) => [...c].every((x) => o.has(x));
export const conjunto_paraVetor = (c) => [...c];
export const conjunto_limpar = (c) => c._m.clear();

// ----- mais métodos de números, texto e vetor -----------------------------------------

export function inteiro_arredondar(n, casas = null) {
  if (casas === null || casas === undefined || casas >= 0n) return n;
  const e = -casas < 18n ? -casas : 18n;
  const f = 10n ** e;
  const r = n + (n >= 0n ? f / 2n : -(f / 2n));
  return (r / f) * f;
}
export const inteiro_arredondarParaBaixo = (n) => n;
export const inteiro_arredondarParaCima = (n) => n;
export const inteiro_truncar = (n) => n;
export const inteiro_eFinito = () => true;
export const inteiro_eNaN = () => false;

function _real_na_base(x, base) {
  if (!Number.isFinite(x)) return _real(x);
  const neg = x < 0;
  x = Math.abs(x);
  const parte = Math.trunc(x);
  let frac = x - parte;
  if (parte >= 1.8e19) return _real(neg ? -x : x);
  let s = BigInt(parte).toString(base).toUpperCase();
  if (frac > 0) {
    s += ".";
    let casas = 0;
    while (frac > 0 && casas < 52) {
      frac *= base;
      const d = Math.trunc(frac);
      s += "0123456789ABCDEF"[d];
      frac -= d;
      casas++;
    }
  }
  return neg ? "-" + s : s;
}
export const real_paraBinario = (x) => _real_na_base(x, 2);
export const real_paraHexadecimal = (x) => _real_na_base(x, 16);

export const texto_bytes = (t) => Array.from(new TextEncoder().encode(t), (b) => BigInt(b));
export const texto_escalares = (t) => Array.from(t, (c) => car(c));

function _numero_br(x, casas) {
  return _fixo(Number(x), Math.min(casas, 20)).replace(".", ",");
}

function _aplicar_espec(v, espec) {
  if (espec === null) return _exibir(v, false, []);
  let e = espec.trim();
  let alinhar = null;
  if (e && "<>^".includes(e[0])) {
    alinhar = e[0];
    e = e.slice(1);
  }
  const ponto = e.indexOf(".");
  const largTxt = ponto < 0 ? e : e.slice(0, ponto);
  const casas = ponto < 0 ? null : e.slice(ponto + 1);
  if (largTxt && !/^\d+$/.test(largTxt)) throw new ErroAritmetico("formatar: largura inválida em {:" + e + "}");
  const largura = largTxt ? Number(largTxt) : 0;
  const zeros = alinhar === null && largTxt.length > 1 && largTxt.startsWith("0");
  const numero = typeof v === "bigint" || typeof v === "number";
  let s;
  if (casas !== null) {
    if (!numero) throw new ErroDeTipo("formatar: casas decimais só valem para números");
    if (!/^\d+$/.test(casas)) throw new ErroAritmetico("formatar: casas inválidas em {:" + e + "}");
    s = _numero_br(v, Number(casas));
  } else s = _exibir(v, false, []);
  const n = _grafemas(s).length;
  if (largura > n && zeros && numero) {
    const sinal = s.startsWith("-") ? "-" : "";
    s = sinal + "0".repeat(largura - n) + s.slice(sinal.length);
  } else if (largura > n) {
    const falta = largura - n;
    const a = alinhar || (numero ? ">" : "<");
    if (a === ">") s = " ".repeat(falta) + s;
    else if (a === "^") s = " ".repeat(Math.floor(falta / 2)) + s + " ".repeat(falta - Math.floor(falta / 2));
    else s = s + " ".repeat(falta);
  }
  return s;
}

export function texto_formatar(modelo, ...valores) {
  let s = "";
  let proximo = 0;
  let i = 0;
  while (i < modelo.length) {
    const c = modelo[i];
    if (c === "{" && modelo[i + 1] === "{") {
      s += "{";
      i += 2;
    } else if (c === "}" && modelo[i + 1] === "}") {
      s += "}";
      i += 2;
    } else if (c === "{") {
      const f = modelo.indexOf("}", i);
      if (f < 0) throw new ErroAritmetico("formatar: `{` sem o `}` que fecha");
      const dentro = modelo.slice(i + 1, f);
      const dois = dentro.indexOf(":");
      const pos = (dois < 0 ? dentro : dentro.slice(0, dois)).trim();
      const espec = dois < 0 ? null : dentro.slice(dois + 1);
      let idx;
      if (!pos) idx = proximo++;
      else if (/^\d+$/.test(pos)) idx = Number(pos);
      else throw new ErroAritmetico("formatar: {" + dentro + "} não é uma posição válida");
      if (idx >= valores.length) {
        const n = valores.length;
        throw new ErroAritmetico(`formatar: o modelo pede o valor ${idx}, mas só ${n} ${n === 1 ? "foi" : "foram"} passado${n === 1 ? "" : "s"}`);
      }
      s += _aplicar_espec(valores[idx], espec);
      i = f + 1;
    } else if (c === "}") {
      throw new ErroAritmetico("formatar: `}` sem o `{` que abre");
    } else {
      s += c;
      i++;
    }
  }
  return s;
}

export function vetor_encaixar(v, inicio, quantidade, ...novos) {
  const n = v.length;
  let ini = Number(inicio);
  if (ini < 0) ini = Math.max(n + ini, 0);
  ini = Math.min(ini, n);
  if (quantidade < 0) throw new ErroAritmetico(`encaixar: quantidade negativa (${quantidade})`);
  const fim = Math.min(ini + Number(quantidade), n);
  return v.splice(ini, fim - ini, ...novos);
}

// ----- formatos -----------------------------------------------------------------------

function _milhares(n) {
  const neg = n < 0n;
  const s = (neg ? -n : n).toString();
  let r = "";
  for (let i = 0; i < s.length; i++) {
    if (i > 0 && (s.length - i) % 3 === 0) r += ".";
    r += s[i];
  }
  return (neg ? "-" : "") + r;
}

function _reais_br(x, casas) {
  if (!Number.isFinite(x)) return _real(x);
  const s = _fixo(Math.abs(x), casas);
  const ponto = s.indexOf(".");
  const parte = ponto < 0 ? s : s.slice(0, ponto);
  let r = _milhares(BigInt(parte));
  if (ponto >= 0) r += "," + s.slice(ponto + 1);
  if (x < 0 && /[^0,.]/.test(r)) r = "-" + r;
  return r;
}

function _texto_json(t) {
  let r = '"';
  for (const c of t) {
    if (c === '"') r += '\\"';
    else if (c === "\\") r += "\\\\";
    else if (c === "\n") r += "\\n";
    else if (c === "\t") r += "\\t";
    else if (c === "\r") r += "\\r";
    else if (c.codePointAt(0) < 0x20) r += "\\u" + c.codePointAt(0).toString(16).padStart(4, "0");
    else r += c;
  }
  return r + '"';
}

function _arvore_json(v, caminho) {
  if (v === null || v === undefined || v === AUSENTE) return ["nulo", null];
  if (typeof v === "boolean") return ["lógico", v];
  if (typeof v === "bigint") return ["inteiro", v];
  if (typeof v === "number") return Number.isFinite(v) ? ["real", v] : ["nulo", null];
  if (typeof v === "string") return ["texto", v];
  if (v instanceof Caractere) return ["texto", v.c];
  if (caminho.includes(v)) throw new Erro(`o ${tipo_de(v)} contém a si mesmo (um ciclo) e não pode virar JSON`);
  const c = caminho.concat([v]);
  if (Array.isArray(v) || v instanceof Conjunto) return ["lista", Array.from(v, (x) => _arvore_json(x, c))];
  if (v instanceof Dicionario) {
    const m = [];
    for (const [k, x] of v) m.push([typeof k === "string" ? k : _exibir(k, false, []), _arvore_json(x, c)]);
    return ["mapa", m];
  }
  if (v instanceof Enumeracao && v._valores.length === 0) return ["texto", v._variante];
  if (v instanceof Registro) return ["mapa", v.constructor._nomes.map((n) => [n, _arvore_json(v[n], c)])];
  if (v instanceof Objeto) {
    return ["mapa", Object.keys(v).filter((n) => !n.startsWith("_")).map((n) => [n, _arvore_json(v[n], c)])];
  }
  return ["texto", _exibir(v, false, [])];
}

function _escrever_json(a, recuo, nivel) {
  const [tipo, x] = a;
  const quebra = (n) => (recuo === null ? "" : "\n" + " ".repeat(recuo * n));
  const sep = recuo === null ? ", " : ",";
  if (tipo === "nulo") return "null";
  if (tipo === "lógico") return x ? "true" : "false";
  if (tipo === "inteiro") return x.toString();
  if (tipo === "real") return _real(x);
  if (tipo === "texto") return _texto_json(x);
  if (tipo === "lista") {
    if (x.length === 0) return "[]";
    return "[" + x.map((y) => quebra(nivel + 1) + _escrever_json(y, recuo, nivel + 1)).join(sep) + quebra(nivel) + "]";
  }
  if (x.length === 0) return "{}";
  return (
    "{" +
    x.map(([k, y]) => quebra(nivel + 1) + _texto_json(k) + ": " + _escrever_json(y, recuo, nivel + 1)).join(sep) +
    quebra(nivel) +
    "}"
  );
}

function _json(valor, recuo = null) {
  let r = recuo === null || recuo === undefined || recuo === AUSENTE ? null : Number(recuo);
  if (r !== null) r = Math.max(0, Math.min(16, r));
  return _escrever_json(_arvore_json(valor, []), r, 0);
}

class _LeitorJson {
  constructor(t) {
    this.c = Array.from(t);
    this.i = 0;
  }
  erro(msg) {
    const linha = this.c.slice(0, Math.min(this.i, this.c.length)).filter((c) => c === "\n").length + 1;
    return new Erro(`JSON mal formatado na linha ${linha}: ${msg}`);
  }
  espacos() {
    while (this.i < this.c.length && /\s/u.test(this.c[this.i])) this.i++;
  }
  achou() {
    return this.i < this.c.length ? `, mas achou '${this.c[this.i]}'` : ", mas o texto acabou";
  }
  atual() {
    return this.i < this.c.length ? this.c[this.i] : null;
  }
  espera(ch) {
    this.espacos();
    if (this.atual() === ch) this.i++;
    else throw this.erro(`esperava '${ch}'${this.achou()}`);
  }
  valor(prof) {
    if (prof > 500) throw this.erro("aninhamento fundo demais");
    this.espacos();
    const c = this.atual();
    if (c === "{") {
      this.i++;
      const m = new Dicionario();
      this.espacos();
      if (this.atual() === "}") {
        this.i++;
        return m;
      }
      for (;;) {
        this.espacos();
        if (this.atual() !== '"') throw this.erro(`as chaves de um objeto JSON ficam entre aspas${this.achou()}`);
        const k = this.texto();
        this.espera(":");
        m.set(k, this.valor(prof + 1));
        this.espacos();
        const d = this.atual();
        if (d === ",") this.i++;
        else if (d === "}") {
          this.i++;
          return m;
        } else throw this.erro(`esperava ',' ou '}'${this.achou()}`);
      }
    }
    if (c === "[") {
      this.i++;
      const l = [];
      this.espacos();
      if (this.atual() === "]") {
        this.i++;
        return l;
      }
      for (;;) {
        l.push(this.valor(prof + 1));
        this.espacos();
        const d = this.atual();
        if (d === ",") this.i++;
        else if (d === "]") {
          this.i++;
          return l;
        } else throw this.erro(`esperava ',' ou ']'${this.achou()}`);
      }
    }
    if (c === '"') return this.texto();
    if (c !== null && (c === "-" || (c >= "0" && c <= "9"))) return this.numero();
    if (c === null) throw this.erro("esperava um valor, mas o texto acabou");
    for (const [p, v] of [
      ["true", true],
      ["false", false],
      ["null", null],
    ]) {
      if (this.c.slice(this.i, this.i + p.length).join("") === p) {
        this.i += p.length;
        return v;
      }
    }
    throw this.erro(`valor inesperado${this.achou()}`);
  }
  hex4() {
    const h = this.c.slice(this.i, this.i + 4).join("");
    this.i += 4;
    if (!/^[0-9a-fA-F]{4}$/.test(h)) throw this.erro("\\u precisa de 4 dígitos hexadecimais");
    return parseInt(h, 16);
  }
  texto() {
    this.i++;
    let s = "";
    for (;;) {
      const c = this.atual();
      if (c === null) throw this.erro("texto sem as aspas de fechamento");
      if (c === '"') {
        this.i++;
        return s;
      }
      if (c === "\\") {
        this.i++;
        const e = this.atual();
        this.i++;
        if (e === "u") {
          let cod = this.hex4();
          if (cod >= 0xd800 && cod < 0xdc00 && this.c[this.i] === "\\" && this.c[this.i + 1] === "u") {
            this.i += 2;
            const baixo = this.hex4();
            cod = 0x10000 + ((cod - 0xd800) << 10) + ((baixo - 0xdc00) & 0x3ff);
          }
          s += String.fromCodePoint(cod);
        } else if (e === '"' || e === "\\" || e === "/") s += e;
        else if (e !== null && "ntrbf".includes(e)) s += { n: "\n", t: "\t", r: "\r", b: "\b", f: "\f" }[e];
        else throw this.erro("escape inválido dentro do texto");
      } else {
        s += c;
        this.i++;
      }
    }
  }
  numero() {
    const ini = this.i;
    while (this.i < this.c.length && "0123456789+-.eE".includes(this.c[this.i])) this.i++;
    const s = this.c.slice(ini, this.i).join("");
    if (!/[.eE]/.test(s) && /^-?\d+$/.test(s)) return BigInt(s);
    const r = Number(s);
    if (s !== "" && Number.isFinite(r) && /^-?\d+(\.\d+)?([eE][+-]?\d+)?$/.test(s)) return r;
    throw this.erro(`número inválido: ${s}`);
  }
}

function _ler_json(textoJson) {
  const l = new _LeitorJson(textoJson);
  const v = l.valor(0);
  l.espacos();
  if (l.i < l.c.length) throw l.erro(`sobrou texto depois do valor${l.achou()}`);
  return v;
}

export const formatos = {
  json: _json,
  lerJson: _ler_json,
  moeda: (valor) => "R$ " + _reais_br(Number(valor), 2),
  porcentagem: (valor, casas = null) => {
    const x = Number(valor) * 100;
    let s = casas === null || casas === undefined ? _real(x).replace(".", ",") : _reais_br(x, Math.max(0, Math.min(15, Number(casas))));
    if (s.endsWith(",0")) s = s.slice(0, -2);
    return s + "%";
  },
  milhares: (valor) => _milhares(BigInt(valor)),
};

// ----- sistema e tempo ----------------------------------------------------------------

sistema.variavel = (nome) => {
  if (!_node) return null;
  const v = globalThis.process.env[nome];
  return v === undefined ? null : v;
};

const _dois = (n) => String(n).padStart(2, "0");
tempo.data = () => {
  const d = new Date();
  return `${_dois(d.getUTCDate())}/${_dois(d.getUTCMonth() + 1)}/${String(d.getUTCFullYear()).padStart(4, "0")}`;
};
tempo.hora = () => {
  const d = new Date();
  return `${_dois(d.getUTCHours())}:${_dois(d.getUTCMinutes())}:${_dois(d.getUTCSeconds())}`;
};

// ----- geometria, vetores e matrizes --------------------------------------------------

function _numeros(v, o_que) {
  if (!Array.isArray(v)) throw _errado(`${o_que} precisa ser um vetor de números`, v);
  return Array.from(v, (x) => {
    if (!_numerico(x)) throw _errado(`${o_que} precisa ter só números`, x);
    return Number(x);
  });
}
function _mesma_dimensao(p, q) {
  if (p.length !== q.length) throw new ErroAritmetico(`os vetores têm tamanhos diferentes (${p.length} e ${q.length})`);
}
const _somar = (xs) => xs.reduce((s, x) => s + x, 0);
function _matriz(m) {
  const r = Array.from(m, (l) => _numeros(l, "cada linha da matriz"));
  if (r.length && r.some((l) => l.length !== r[0].length)) throw new ErroAritmetico("as linhas da matriz têm tamanhos diferentes");
  return r;
}
function _quadrada(m, o_que) {
  if (m.some((l) => l.length !== m.length)) {
    throw new ErroAritmetico(`${o_que} só existe para matrizes quadradas (mesmo número de linhas e colunas)`);
  }
}
function _limpo(x) {
  const r = Math.round(x);
  return Math.abs(x - r) < 1e-9 ? r + 0 : x;
}
function _gauss(m, inverter) {
  const n = m.length;
  const a = m.map((l) => l.slice());
  let inv = [];
  for (let i = 0; i < n; i++) inv.push(Array.from({ length: n }, (_, j) => (i === j ? 1 : 0)));
  let det = 1;
  for (let c = 0; c < n; c++) {
    let p = c;
    for (let x = c; x < n; x++) if (Math.abs(a[x][c]) >= Math.abs(a[p][c])) p = x;
    if (Math.abs(a[p][c]) < 1e-12) return [0, null];
    if (p !== c) {
      [a[p], a[c]] = [a[c], a[p]];
      [inv[p], inv[c]] = [inv[c], inv[p]];
      det = -det;
    }
    const piv = a[c][c];
    det *= piv;
    for (let j = 0; j < n; j++) {
      a[c][j] /= piv;
      inv[c][j] /= piv;
    }
    for (let i = 0; i < n; i++) {
      if (i !== c) {
        const f = a[i][c];
        if (f !== 0) {
          for (let j = 0; j < n; j++) {
            a[i][j] -= f * a[c][j];
            inv[i][j] -= f * inv[c][j];
          }
        }
      }
    }
  }
  return [_limpo(det), inverter ? inv.map((l) => l.map(_limpo)) : null];
}

Object.assign(matematica, {
  distancia(p, q) {
    [p, q] = [_numeros(p, "o ponto"), _numeros(q, "o ponto")];
    _mesma_dimensao(p, q);
    return Math.sqrt(_somar(p.map((x, i) => (x - q[i]) * (x - q[i]))));
  },
  pontoMedio(p, q) {
    [p, q] = [_numeros(p, "o ponto"), _numeros(q, "o ponto")];
    _mesma_dimensao(p, q);
    return p.map((x, i) => (x + q[i]) / 2);
  },
  inclinacao(p, q) {
    [p, q] = [_numeros(p, "o ponto"), _numeros(q, "o ponto")];
    if (p.length !== 2 || q.length !== 2) throw new ErroAritmetico("a inclinação é calculada entre pontos do plano: [x, y]");
    if (p[0] === q[0]) throw new ErroAritmetico("os dois pontos estão na mesma vertical: a reta não tem inclinação");
    return (q[1] - p[1]) / (q[0] - p[0]);
  },
  areaPoligono(vertices) {
    const ps = Array.from(vertices, (p) => _numeros(p, "cada vértice"));
    if (ps.length < 3 || ps.some((p) => p.length !== 2)) throw new ErroAritmetico("o polígono precisa de pelo menos 3 vértices [x, y]");
    let s = 0;
    for (let i = 0; i < ps.length; i++) {
      const [p, q] = [ps[i], ps[(i + 1) % ps.length]];
      s += p[0] * q[1] - q[0] * p[1];
    }
    return Math.abs(s) / 2;
  },
  produtoEscalar(u, v) {
    [u, v] = [_numeros(u, "o vetor"), _numeros(v, "o vetor")];
    _mesma_dimensao(u, v);
    return _somar(u.map((x, i) => x * v[i]));
  },
  produtoVetorial(u, v) {
    const [p, q] = [_numeros(u, "o vetor"), _numeros(v, "o vetor")];
    if (p.length !== 3 || q.length !== 3) throw new ErroAritmetico("o produto vetorial é definido para vetores de 3 coordenadas");
    return [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
  },
  norma: (v) => Math.sqrt(_somar(_numeros(v, "o vetor").map((x) => x * x))),
  normalizar(v) {
    const p = _numeros(v, "o vetor");
    const n = Math.sqrt(_somar(p.map((x) => x * x)));
    if (n === 0) throw new ErroAritmetico("o vetor nulo não tem direção para normalizar");
    return p.map((x) => x / n);
  },
  somarVetores(u, v) {
    [u, v] = [_numeros(u, "o vetor"), _numeros(v, "o vetor")];
    _mesma_dimensao(u, v);
    return u.map((x, i) => x + v[i]);
  },
  subtrairVetores(u, v) {
    [u, v] = [_numeros(u, "o vetor"), _numeros(v, "o vetor")];
    _mesma_dimensao(u, v);
    return u.map((x, i) => x - v[i]);
  },
  multiplicarVetor: (v, k) => _numeros(v, "o vetor").map((x) => x * Number(k)),
  anguloEntre(u, v) {
    const [p, q] = [_numeros(u, "o vetor"), _numeros(v, "o vetor")];
    _mesma_dimensao(p, q);
    const np = Math.sqrt(_somar(p.map((x) => x * x)));
    const nq = Math.sqrt(_somar(q.map((x) => x * x)));
    if (np === 0 || nq === 0) throw new ErroAritmetico("o vetor nulo não forma ângulo com outro vetor");
    const c = _somar(p.map((x, i) => x * q[i])) / (np * nq);
    return Math.acos(Math.max(-1, Math.min(1, c)));
  },
  identidade(n) {
    if (n < 0n || n > 1000n) throw new ErroAritmetico(`identidade(${n}): o tamanho vai de 0 a 1000`);
    const k = Number(n);
    return Array.from({ length: k }, (_, i) => Array.from({ length: k }, (_, j) => (i === j ? 1 : 0)));
  },
  transposta(m) {
    m = _matriz(m);
    const colunas = m.length ? m[0].length : 0;
    return Array.from({ length: colunas }, (_, j) => m.map((l) => l[j]));
  },
  somarMatrizes(a, b) {
    const [x, y] = [_matriz(a), _matriz(b)];
    if (x.length !== y.length || (x.length && x[0].length !== y[0].length)) throw new ErroAritmetico("só dá para somar matrizes do mesmo tamanho");
    return x.map((l, i) => l.map((p, j) => p + y[i][j]));
  },
  multiplicarMatrizes(a, b) {
    const [x, y] = [_matriz(a), _matriz(b)];
    const cx = x.length ? x[0].length : 0;
    if (cx !== y.length) {
      throw new ErroAritmetico(`a primeira matriz tem ${cx} colunas e a segunda tem ${y.length} linhas; precisam ser iguais`);
    }
    const cy = y.length ? y[0].length : 0;
    return x.map((l) => Array.from({ length: cy }, (_, j) => _somar(Array.from({ length: cx }, (_, k) => l[k] * y[k][j]))));
  },
  determinante(m) {
    m = _matriz(m);
    _quadrada(m, "o determinante");
    return _gauss(m, false)[0];
  },
  inversa(m) {
    m = _matriz(m);
    _quadrada(m, "a inversa");
    const [, inv] = _gauss(m, true);
    if (inv === null) throw new ErroAritmetico("a matriz não tem inversa (o determinante é zero)");
    return inv;
  },
});
