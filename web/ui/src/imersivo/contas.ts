// A conta e as perguntas de uma linha, do jeito que a faixa do alto mostra e a
// frase conta: os valores no lugar dos nomes, uma parte por vez, só até onde o
// programa olhou. Quem diz o que foi olhado é o núcleo, pela execução.
import { encurtar, type Origem, type Operando } from './acontecimentos';
import type { Conta, OperandoLido, PerguntaLida } from './rastro';

/** Uma linha da faixa: `5 > 3 Sim`, `1 + 2 = 3` ou `visitado[4] Não`. */
export interface Linha {
  /** `e` ou `ou`, quando ela continua a linha de cima. */
  junta?: string;
  /** A comparação com um `nao` na frente: `nao 18 % 2 == 1`. A resposta já é a do todo. */
  nega?: boolean;
  esq?: Operando;
  op?: string;
  dir?: Operando;
  texto?: string;
  /** `maximo(7, 9)`: a função pronta e o que ela recebeu. */
  chama?: { nome: string; args: Operando[] };
  fecho: string;
  bom: boolean;
  /** Numa conta de bits, os três números em binário, com o mesmo tanto de casas. */
  bits?: [string, string, string];
}
export interface Feita {
  linhas: Linha[];
  /** Uma frase por linha: a pergunta (ou a conta) e a resposta. */
  frases: [string, string][];
}

export const EM_PALAVRAS: Record<string, string> = {
  '==': 'é igual a',
  '!=': 'é diferente de',
  '<': 'é menor que',
  '>': 'é maior que',
  '<=': 'é menor ou igual a',
  '>=': 'é maior ou igual a',
};
const VEZES: Record<string, string> = { '*': 'vezes', '+': 'mais', '-': 'menos', '/': 'dividido por', '\\': 'dividido por', '**': 'elevado a' };
/** O que cada função pronta de número faz, dito com os números dela. */
const PRONTAS: Record<string, (xs: string[], r: string) => string> = {
  maximo: (xs, r) => (xs.length > 1 ? `O maior entre ${lista(xs)} é ${r}.` : `O maior é ${r}.`),
  minimo: (xs, r) => (xs.length > 1 ? `O menor entre ${lista(xs)} é ${r}.` : `O menor é ${r}.`),
  absoluto: ([x], r) => `O valor absoluto de ${x} é ${r}.`,
  raiz: ([x], r) => `A raiz quadrada de ${x} é ${r}.`,
  piso: ([x], r) => `${x} arredondado para baixo é ${r}.`,
  teto: ([x], r) => `${x} arredondado para cima é ${r}.`,
  arredondar: ([x, casas], r) => `${x} arredondado${casas ? `, com ${casas} ${casas === '1' ? 'casa' : 'casas'},` : ''} é ${r}.`,
  potencia: ([x, n], r) => `${x} elevado a ${n} é ${r}.`,
};
const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
/** `O maior entre 7 e 9 é 9.` */
export const fraseDaPronta = (nome: string, args: string[], r: string) => PRONTAS[nome](args, r);
const DOS_BITS: Record<string, string> = {
  '&': 'o bit fica 1 quando os dois são 1',
  '|': 'o bit fica 1 quando pelo menos um é 1',
  '^': 'o bit fica 1 quando os dois são diferentes',
};
const LETRAS = 26;

const cortar = (s: string, n: number) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);
const maiuscula = (s: string) => s && s[0].toUpperCase() + s.slice(1);
export const ehObjeto = (t: string) => /^<.* #\d+>$/.test(t);
const numero = (t: string) => /^-?\d+(\.\d+)?(e-?\d+)?$/.test(t);

/** Um objeto escrito com os campos à vista: `Pais(nome: "Chile", ouro: 1)`. */
const DADOS = /^\p{Lu}[\p{L}\d_.]*\([\p{L}_][\p{L}\d_]*: /u;
export const ehDados = (o: OperandoLido) => DADOS.test(o.valor);
/** `Evento.Tecla(letra: "i")` do jeito que o programa a escreve: `Tecla("i")`. */
export const comoVariante = (t: string) => t.replace(/^(?:[\p{L}\d_]+\.)+/u, '').replace(/"[^"]*"|([(,] ?)[\p{L}_][\p{L}\d_]*: /gu, (x, antes?: string) => antes ?? x);
/** Ele aparece pelo nome da variável ou, vindo de uma casa, pelo texto que ele guarda. */
const dosDados = (o: OperandoLido) => cortar(/^[\p{L}_][\p{L}\d_]*$/u.test(o.texto) ? o.texto : (/: ("[^"]+")/.exec(o.valor)?.[1] ?? o.com ?? o.texto), LETRAS);

/** O que aparece no lugar do nome: o valor, ou o próprio nome quando o valor é um objeto ou é comprido demais. */
export const mostrar = (o: OperandoLido) => (DADOS.test(o.valor) ? dosDados(o) : o.quem ? cortar(o.quem, LETRAS) : ehObjeto(o.valor) || /^(função|<|\{|\[)/.test(o.valor) ? cortar(o.texto, LETRAS) : cortar(o.valor, LETRAS));

/** `3 vezes 4 dá 12.` */
export function fraseDaConta(c: { esq: { valor: string }; op: string; dir: { valor: string }; valor: string }): string {
  const [a, b, r] = [c.esq.valor, c.dir.valor, c.valor];
  if (c.op === '%') return `${a} dividido por ${b} deixa resto ${r}.`;
  if (DOS_BITS[c.op]) return `${a} ${c.op} ${b} dá ${r}: ${DOS_BITS[c.op]}.`;
  if (c.op === '<<' || c.op === '>>') return `${a} ${c.op} ${b} dá ${r}${b === '0' ? '' : `: os bits andam ${b} ${b === '1' ? 'casa' : 'casas'} para a ${c.op === '<<' ? 'esquerda' : 'direita'}`}.`;
  if (c.op === '+' && r[0] === '"') return `${a} mais ${b} forma ${r}.`;
  // a divisão de inteiros joga fora o que sobra
  const sobra = /^[/\\]$/.test(c.op) && [a, b, r].every((x) => /^\d+$/.test(x)) ? Number(a) - Number(b) * Number(r) : 0;
  return `${a} ${VEZES[c.op] ?? c.op} ${b} dá ${r}${sobra > 0 ? `, e ${sobra === 1 ? 'sobra' : 'sobram'} ${sobra}` : ''}.`;
}
export const comoSeDiz = (op: string) => VEZES[op] ?? op;

/** Os números de uma conta de bits escritos em binário, uma casa embaixo da outra. */
export function emBits(op: string, a: string, b: string, r: string): [string, string, string] | undefined {
  const anda = op === '<<' || op === '>>';
  if ((!DOS_BITS[op] && !anda) || ![a, b, r].every((x) => /^\d+$/.test(x) && Number(x) < 65536)) return undefined;
  const escritos = [a, b, r].map((x) => Number(x).toString(2));
  const casas = Math.max(4, ...escritos.filter((_, i) => !anda || i !== 1).map((x) => x.length));
  return escritos.map((x, i) => (anda && i === 1 ? '' : x.padStart(casas, '0'))) as [string, string, string];
}

type De = (texto: string) => Origem;

/** Um real com até `casas` casas, sem zeros sobrando. */
function comCasas(t: string, casas: number): string {
  const n = Number(t);
  if (!/\.\d{5,}|e-/.test(t) || !Number.isFinite(n)) return t;
  const r = Math.abs(n) >= 0.001 ? n.toFixed(casas) : n.toPrecision(Math.max(2, casas - 2));
  return /e/.test(r) ? r : r.replace(/0+$/, '').replace(/\.$/, '.0');
}
const FAZ: Record<string, (a: number, b: number) => number> = { '+': (a, b) => a + b, '-': (a, b) => a - b, '*': (a, b) => a * b, '/': (a, b) => a / b, '**': (a, b) => a ** b };
/** Quem refizer a conta com os números da tela chega no resultado da tela? */
function fecha(op: string, a: string, b: string, r: string): boolean {
  const certo = FAZ[op]?.(Number(a), Number(b));
  if (certo === undefined || !Number.isFinite(certo)) return true;
  const [, casas = '', e = '0'] = /\.(\d+)(?:e([+-]?\d+))?$/.exec(r) ?? [];
  return Math.abs(certo - Number(r)) <= 0.51 * 10 ** (Number(e) - casas.length);
}
/** Com quantas casas os reais de uma conta aparecem para ela fechar no papel: quatro, quando dá. */
function casasQueFecham(o: OperandoLido): number {
  const contas: [string, OperandoLido, OperandoLido, OperandoLido][] = [];
  const ir = (x: OperandoLido) => {
    if (!x.conta) return;
    contas.push([x.conta.op, x.conta.esq, x.conta.dir, x]);
    ir(x.conta.esq);
    ir(x.conta.dir);
  };
  ir(o);
  if (!contas.some((c) => c.slice(1).some((x) => (x as OperandoLido).exato))) return 4;
  const como = (x: OperandoLido, casas: number) => (x === o || x.valor === '0.0' ? x.valor : comCasas(x.exato ?? x.valor, casas));
  for (let casas = 4; casas <= 8; casas++) if (contas.every(([op, a, b, r]) => fecha(op, como(a, casas), como(b, casas), como(r, casas)))) return casas;
  return 4;
}

/** As contas de dentro para fora: `(a + b) / 2` é `3 + 4 = 7` e depois `7 / 2 = 3`. */
export function contasDe(o: OperandoLido, de: De): Feita {
  const f: Feita = { linhas: [], frases: [] };
  const casas = casasQueFecham(o);
  // juntar dois vetores é uma conta com os valores deles, e não com os nomes
  const como = (x: OperandoLido) => (/^\[/.test(x.valor) ? encurtar(x.valor, LETRAS) : casas > 4 && x !== o && x.exato && x.valor !== '0.0' ? comCasas(x.exato, casas) : mostrar(x));
  const feito = (x: OperandoLido) => !!x.conta || !!x.pronta;
  const ir = (x: OperandoLido) => {
    x.dentro?.forEach(ir);
    if (x.pronta && x.args) {
      x.args.forEach(ir);
      // `arredondar(5.0)`: nada mudou, então não há o que mostrar
      if (x.args.length === 1 && Number(x.args[0].valor) === Number(x.valor)) return;
      const args = x.args.map((q): Operando => ({ valor: como(q), nome: feito(q) ? como(q) : q.texto, de: feito(q) ? null : de(q.texto) }));
      const r = cortar(como(x), LETRAS);
      f.linhas.push({ chama: { nome: x.pronta, args }, fecho: `= ${r}`, bom: true });
      f.frases.push([PRONTAS[x.pronta](args.map((q) => q.valor), r), '']);
      return;
    }
    if (!x.conta) return;
    const { esq, op, dir } = x.conta;
    ir(esq);
    ir(dir);
    // o que a linha de cima acabou de calcular não precisa de nome
    const deBits = !!emBits(op, esq.valor, dir.valor, x.valor);
    const lado = (q: OperandoLido): Operando => ({ valor: como(q), nome: feito(q) && !deBits ? como(q) : q.texto, de: feito(q) ? null : de(q.texto) });
    const [a, b, r] = [lado(esq), lado(dir), /^\[/.test(x.valor) ? como(x) : cortar(como(x), LETRAS)];
    f.linhas.push({ esq: a, op, dir: b, fecho: `= ${r}`, bom: true, bits: emBits(op, a.valor, b.valor, r) });
    f.frases.push([fraseDaConta({ esq: a, op, dir: b, valor: r }), '']);
  };
  ir(o);
  // os números em binário só na última conta de bits: as de antes dela dizem de onde veio cada um
  const u = f.linhas.findLastIndex((l) => l.bits);
  f.linhas.forEach((l, i) => i !== u && delete l.bits);
  return f;
}

/** Quantas linhas a faixa do alto mostra de uma vez. */
export const LINHAS = 4;
/** As contas de uma linha em pedaços que cabem na faixa, na ordem em que foram feitas: a conta nunca começa pela metade. */
export function emEtapas(fs: Feita[]): Feita[] {
  const saem: Feita[] = [];
  const altura = (l: Linha) => (l.bits ? LINHAS : 1);
  for (const f of fs) {
    // uma conta de cinco partes vem em três e duas: a última sozinha não diria de onde o número saiu
    const n = f.linhas.length;
    const porVez = n > LINHAS ? Math.ceil(n / Math.ceil(n / LINHAS)) : n;
    f.linhas.forEach((l, i) => {
      const u = saem[saem.length - 1];
      const cheia = u ? u.linhas.reduce((n, x) => n + altura(x), 0) : LINHAS;
      // uma conta nova só divide a faixa com a de antes se couber inteira
      const falta = i ? altura(l) : Math.min(LINHAS, f.linhas.reduce((n, x) => n + altura(x), 0));
      if (cheia + falta > LINHAS || (i && i % porVez === 0)) saem.push({ linhas: [l], frases: [f.frases[i]] });
      else {
        u.linhas.push(l);
        u.frases.push(f.frases[i]);
      }
    });
  }
  return saem;
}

/** Os dois lados e o resultado de uma linha da faixa, para o que voa dela. */
export const contaDaLinha = (l: Linha) => ({ esq: l.esq ?? l.chama!.args[0], op: l.op ?? ',', dir: l.dir ?? l.chama!.args[l.chama!.args.length - 1], valor: l.fecho.slice(2) });

/** `i + 1`: conta de passar de casa em casa, que não precisa ser aberta. */
export const facil = (o: OperandoLido) => !o.pronta && !o.dentro?.length && (!o.conta || (/^[+-]$/.test(o.conta.op) && !o.conta.esq.conta && !o.conta.dir.conta && (/^\d+$/.test(o.conta.dir.texto) || /^\d+$/.test(o.conta.esq.texto))));

/** `n!.esq` se lê `n.esq`. */
const semSinal = (t: string) => t.replace(/([\p{L}\d_\])])[!?](?=\.)/gu, '$1');
const PERTENCE = /^(contem|contém|inclui|contemChave|contémChave|temChave|contemValor|contémValor)$/;
const VAZIO = /^(vazi[oa]|estaVazi[oa]|estáVazi[oa]|ehVazi[oa])$/;

/** As contas que cabem numa frase curta, as últimas: a faixa mostra as outras. */
export const ultimasQueCabem = (xs: string[], letras = 110) => {
  let i = 0;
  while (i < xs.length - 1 && xs.slice(i).join(' ').length > letras) i++;
  return xs.slice(i);
};

/** Uma pergunta da condição. Com `nao` na frente, a pergunta e a resposta já são as do todo: `nao achou`, Sim. */
function pergunta(q: PerguntaLida, de: De): { antes: Feita; linha: Linha; frase: string; sim: boolean; nega: boolean } {
  const antes: Feita = { linhas: [], frases: [] };
  const doTodo = q.sim !== !!q.nega;
  const [nao, naoDiz] = q.nega ? ['nao ', 'não '] : ['', ''];
  const nada = { antes, sim: doTodo, nega: !!q.nega };
  const fecho = (sim: boolean) => ({ junta: q.junta, fecho: sim ? 'Sim' : 'Não', bom: sim });
  if (q.op) {
    const [esq, dir] = [q.esq!, q.dir!];
    // o resto de uma divisão se pergunta com a divisão inteira
    const resto = esq.conta?.op === '%' && !ehObjeto(dir.valor) ? esq.conta : undefined;
    const lado = (o: OperandoLido): Operando => ({ valor: mostrar(o), nome: o.texto, de: o.conta ? null : de(o.texto) });
    const [a, b] = [lado(esq), lado(dir)];
    if (resto) a.valor = `${mostrar(resto.esq)} % ${mostrar(resto.dir)}`;
    for (const o of [esq, dir])
      if (!(resto && o === esq) && (o.conta || o.pronta) && !facil(o) && numero(o.valor)) {
        const f = contasDe(o, de);
        // em cima de uma conta de bits sobra pouco lugar
        const u = f.linhas.findIndex((l) => l.bits);
        if (u > 0) for (const xs of [f.linhas, f.frases]) xs.splice(0, u);
        antes.linhas.push(...f.linhas);
        antes.frases.push(...f.frases);
        (o === esq ? a : b).nome = o.valor;
      }
    const linha: Linha = { ...fecho(doTodo), ...(q.nega && { nega: true }), esq: a, op: q.op, dir: b };
    const nulo = dir.valor === 'nulo' || esq.valor === 'nulo';
    let frase: string;
    if (nulo && (dir.texto === 'nulo' || esq.texto === 'nulo') && /^[!=]=$/.test(q.op)) {
      const quem = dir.texto === 'nulo' ? esq : dir;
      [linha.esq, linha.dir] = [{ ...(quem === esq ? a : b), valor: cortar(quem.texto, LETRAS) }, { valor: 'nulo', nome: 'nulo', de: null }];
      frase = q.op === '==' ? `${semSinal(quem.texto)} ${naoDiz}é nulo?` : `${semSinal(quem.texto)} ${naoDiz}é diferente de nulo?`;
    } else if (resto) frase = `${mostrar(resto.esq)} dividido por ${mostrar(resto.dir)} ${naoDiz}deixa resto ${q.op === '==' ? '' : `${EM_PALAVRAS[q.op].replace(/^é /, '')} `}${b.valor}?`;
    else if (/^(verdadeiro|falso)$/.test(dir.texto) && q.op === '==') frase = `${semSinal(esq.com ?? esq.texto)} ${naoDiz}é ${dir.texto}?`;
    else frase = `${a.valor} ${naoDiz}${EM_PALAVRAS[q.op]} ${b.valor}?`;
    return { ...nada, linha, frase };
  }
  if (q.vale) {
    const t = q.vale.com ?? q.vale.texto;
    return { ...nada, linha: { ...fecho(doTodo), texto: `${nao}${t}`, esq: { valor: `${nao}${t}`, nome: `${nao}${t}`, de: de(q.vale.texto) } }, frase: /^(verdadeiro|falso)$/.test(t) ? `A condição é ${nao}${t}?` : `${semSinal(t)} é ${q.nega ? 'falso' : 'verdadeiro'}?` };
  }
  const args = (q.args ?? []).map(mostrar);
  const valor = q.valor ?? null;
  const dono = valor !== null && valor.length <= 16 ? valor : (q.dono ?? '');
  const chamada = `${dono ? `${dono}.` : ''}${q.chama}(${args.join(', ')})`;
  if (dono && PERTENCE.test(q.chama!) && args.length === 1) return { ...nada, linha: { ...fecho(doTodo), texto: `${nao}${chamada}` }, frase: `${args[0]} ${q.nega ? (valor === null ? 'está fora de' : 'falta em') : valor === null ? 'está em' : 'aparece em'} ${dono}?` };
  if (dono && VAZIO.test(q.chama!) && !args.length) {
    // `nao fila.vazio()` já se pergunta do lado certo
    return { ...nada, nega: false, linha: { ...fecho(doTodo), texto: `${nao}${chamada}` }, frase: q.nega ? `${semSinal(dono)} tem algum item?` : `${semSinal(dono)} está ${/a$/.test(q.chama!) ? 'vazia' : 'vazio'}?` };
  }
  return { ...nada, linha: { ...fecho(doTodo), texto: `${nao}${chamada}` }, frase: `${semSinal(chamada)} devolve ${q.nega ? 'falso' : 'verdadeiro'}?` };
}

/** O que a resposta faz, quando ela não é óbvia: mais de uma pergunta, um `nao` na frente ou um laço que olha no fim. */
function entao(c: Conta): string {
  const v = c.vale;
  if (v === undefined) return '';
  if (c.papel === 'se') return v ? ' Então entra no se.' : c.senao ? ' Então vai para o senao.' : ' Então não entra no se.';
  if (c.papel === 'enquanto') return v ? ' Então o laço continua.' : ' Então o laço termina.';
  if (c.papel === 'faz') return v ? ' Então o laço continua.' : ' Então o laço termina.';
  if (c.papel === 'ate') return v ? ' Então o laço termina.' : ' Então o laço continua.';
  return '';
}

export interface Perguntado extends Feita {
  /** A última pergunta: é ela que decide. */
  ultima: string;
  sim: boolean;
  /** Mais de uma pergunta, um `nao` na frente, ou contas antes da pergunta. */
  composta: boolean;
  /** O que vem depois da última resposta. */
  depois: string;
}

/** As perguntas de uma condição, com os valores, e a frase inteira em `[antes da resposta, resposta]`. */
export function perguntado(c: Conta, de: De): (Perguntado & { frase: [string, string] }) | null {
  if (!c.perguntas?.length) return null;
  const ps = c.perguntas.map((q) => pergunta(q, de));
  const u = ps[ps.length - 1];
  // com mais de uma pergunta, só abre a conta que não se faz de cabeça
  const abre = (p: (typeof ps)[number]) => ps.length === 1 || (ps.length < 3 && p.antes.linhas.length === 1 && !/^[+-]$/.test(p.antes.linhas[0].op ?? ''));
  const linhas = ps.flatMap((p) => (abre(p) ? [...p.antes.linhas.slice(-3), p.linha] : [p.linha]));
  const composta = ps.length > 1 || u.nega || linhas.length > 1;
  const fim = c.papel === 'ate' || c.papel === 'faz' || ps.length > 1 || u.nega ? entao(c) : '';
  const resto = c.pulou ? ' O resto da condição não é testado.' : '';
  // de muitas perguntas, a frase conta as últimas: a faixa mostra as outras
  const ditas = ps.slice(ps.length > 3 ? -1 : -3);
  const diz = (p: (typeof ps)[number], i: number) => {
    const n = ps.length - ditas.length + i;
    const j = c.perguntas![n].junta;
    const contas = abre(p) ? ultimasQueCabem(p.antes.frases.slice(-3).map(([x]) => x), 60).map((x) => `${x} `).join('') : '';
    return n && j ? `${contas}${maiuscula(j)} ${p.frase}` : `${contas}${p.frase}`;
  };
  // muitas perguntas com a mesma resposta: a faixa mostra cada uma, e a frase diz a conta delas
  const outras = ps.slice(0, -1);
  const iguais = ps.length > 3 && outras.every((p) => p.sim === outras[0].sim);
  const resumo = ps.length > 3 ? `As ${outras.length} primeiras ${iguais ? `condições são ${outras[0].sim ? 'verdadeiras' : 'falsas'}` : `respostas são ${lista(outras.map((p) => (p.sim ? 'Sim' : 'Não')))}`}. ` : '';
  const cedo = resumo + ditas.slice(0, -1).map((p, i) => `${diz(p, i)} ${p.sim ? 'Sim' : 'Não'}. `).join('');
  let depois = `${resto}${fim}`;
  const antes = `${cedo}${diz(u, ditas.length - 1)} `;
  if (antes.length + depois.length > 165) depois = fim || resto;
  return { linhas, frases: [], ultima: u.frase, sim: u.sim, composta, depois, frase: [antes, `${u.sim ? 'Sim' : 'Não'}.${depois}`] };
}
