// A conta e as perguntas de uma linha, do jeito que a faixa do alto mostra e a
// frase conta: os valores no lugar dos nomes, uma parte por vez, só até onde o
// programa olhou. Quem diz o que foi olhado é o núcleo, pela execução.
import type { Origem, Operando } from './acontecimentos';
import type { Conta, OperandoLido, PerguntaLida } from './rastro';

/** Uma linha da faixa: `5 > 3 Sim`, `1 + 2 = 3` ou `visitado[4] Não`. */
export interface Linha {
  /** `e` ou `ou`, quando ela continua a linha de cima. */
  junta?: string;
  esq?: Operando;
  op?: string;
  dir?: Operando;
  texto?: string;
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
const DOS_BITS: Record<string, string> = {
  '&': 'fica 1 só onde os dois têm 1',
  '|': 'fica 1 onde pelo menos um tem 1',
  '^': 'fica 1 onde os dois são diferentes',
};
const LETRAS = 26;

const cortar = (s: string, n: number) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);
const maiuscula = (s: string) => s && s[0].toUpperCase() + s.slice(1);
export const ehObjeto = (t: string) => /^<.* #\d+>$/.test(t);
const numero = (t: string) => /^-?\d+(\.\d+)?(e-?\d+)?$/.test(t);

/** O que aparece no lugar do nome: o valor, ou o próprio nome quando o valor é um objeto ou é comprido demais. */
export const mostrar = (o: OperandoLido) => (o.quem ? cortar(o.quem, LETRAS) : ehObjeto(o.valor) || /^(função|<|\{|\[)/.test(o.valor) ? cortar(o.texto, LETRAS) : cortar(o.valor, LETRAS));

/** `3 vezes 4 dá 12.` */
export function fraseDaConta(c: { esq: { valor: string }; op: string; dir: { valor: string }; valor: string }): string {
  const [a, b, r] = [c.esq.valor, c.dir.valor, c.valor];
  if (c.op === '%') return `${a} dividido por ${b} deixa resto ${r}.`;
  if (DOS_BITS[c.op]) return `${a} ${c.op} ${b} dá ${r}: ${DOS_BITS[c.op]}.`;
  if (c.op === '<<' || c.op === '>>') return `${a} ${c.op} ${b} dá ${r}${b === '0' ? '' : `: os bits andam ${b} ${b === '1' ? 'casa' : 'casas'} para a ${c.op === '<<' ? 'esquerda' : 'direita'}`}.`;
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

/** As contas de dentro para fora: `(a + b) / 2` é `3 + 4 = 7` e depois `7 / 2 = 3`. */
export function contasDe(o: OperandoLido, de: De): Feita {
  const f: Feita = { linhas: [], frases: [] };
  const ir = (x: OperandoLido) => {
    if (!x.conta) return;
    const { esq, op, dir } = x.conta;
    ir(esq);
    ir(dir);
    // o que a linha de cima acabou de calcular não precisa de nome
    const deBits = !!emBits(op, esq.valor, dir.valor, x.valor);
    const lado = (q: OperandoLido): Operando => ({ valor: mostrar(q), nome: q.conta && !deBits ? mostrar(q) : q.texto, de: q.conta ? null : de(q.texto) });
    const [a, b, r] = [lado(esq), lado(dir), cortar(x.valor, LETRAS)];
    f.linhas.push({ esq: a, op, dir: b, fecho: `= ${r}`, bom: true, bits: emBits(op, a.valor, b.valor, r) });
    f.frases.push([fraseDaConta({ esq: a, op, dir: b, valor: r }), '']);
  };
  ir(o);
  // os números em binário só na última conta de bits: as de antes dela dizem de onde veio cada um
  const u = f.linhas.findLastIndex((l) => l.bits);
  f.linhas.forEach((l, i) => i !== u && delete l.bits);
  // em cima dela sobra pouco lugar
  if (u > 0) for (const xs of [f.linhas, f.frases]) xs.splice(0, u);
  return f;
}

/** `i + 1`: conta de passar de casa em casa, que não precisa ser aberta. */
export const facil = (o: OperandoLido) => !o.conta || (/^[+-]$/.test(o.conta.op) && !o.conta.esq.conta && !o.conta.dir.conta && (/^\d+$/.test(o.conta.dir.texto) || /^\d+$/.test(o.conta.esq.texto)));

const PERTENCE = /^(contem|contém|inclui|contemChave|contémChave|temChave|contemValor|contémValor)$/;
const VAZIO = /^(vazi[oa]|estaVazi[oa]|estáVazi[oa]|ehVazi[oa])$/;

/** Uma pergunta da condição. `simples` dá o valor de quem não guarda itens: o texto de `letra.eNumero()`. */
function pergunta(q: PerguntaLida, de: De, simples: (nome: string) => string | null): { antes: Feita; linha: Linha; frase: string; sim: boolean; nega: boolean } {
  const antes: Feita = { linhas: [], frases: [] };
  const nada = { antes, sim: q.sim, nega: !!q.nega };
  const fecho = (sim: boolean) => ({ junta: q.junta, fecho: sim ? 'Sim' : 'Não', bom: sim });
  if (q.op) {
    const [esq, dir] = [q.esq!, q.dir!];
    // o resto de uma divisão se pergunta com a divisão inteira
    const resto = esq.conta?.op === '%' && !ehObjeto(dir.valor) ? esq.conta : undefined;
    const lado = (o: OperandoLido): Operando => ({ valor: mostrar(o), nome: o.texto, de: o.conta ? null : de(o.texto) });
    const [a, b] = [lado(esq), lado(dir)];
    if (resto) a.valor = `${mostrar(resto.esq)} % ${mostrar(resto.dir)}`;
    for (const o of [esq, dir])
      if (!(resto && o === esq) && !facil(o) && numero(o.valor)) {
        const f = contasDe(o, de);
        antes.linhas.push(...f.linhas);
        antes.frases.push(...f.frases);
        (o === esq ? a : b).nome = o.valor;
      }
    const linha: Linha = { ...fecho(q.sim), esq: a, op: q.op, dir: b };
    const nulo = dir.valor === 'nulo' || esq.valor === 'nulo';
    let frase: string;
    if (nulo && (dir.texto === 'nulo' || esq.texto === 'nulo') && /^[!=]=$/.test(q.op)) {
      const quem = dir.texto === 'nulo' ? esq : dir;
      [linha.esq, linha.dir] = [{ ...(quem === esq ? a : b), valor: cortar(quem.texto, LETRAS) }, { valor: 'nulo', nome: 'nulo', de: null }];
      frase = q.op === '==' ? `${quem.texto} é nulo?` : `${quem.texto} guarda alguma coisa?`;
    } else if (resto) frase = `${mostrar(resto.esq)} dividido por ${mostrar(resto.dir)} deixa resto ${q.op === '==' ? '' : `${EM_PALAVRAS[q.op].replace(/^é /, '')} `}${b.valor}?`;
    else if (/^(verdadeiro|falso)$/.test(dir.texto) && q.op === '==') frase = `${esq.com ?? esq.texto} é ${dir.texto}?`;
    else frase = `${a.valor} ${EM_PALAVRAS[q.op]} ${b.valor}?`;
    return { ...nada, linha, frase };
  }
  if (q.vale) {
    const t = q.vale.com ?? q.vale.texto;
    return { ...nada, linha: { ...fecho(q.sim), texto: t, esq: { valor: t, nome: t, de: de(q.vale.texto) } }, frase: `${t}?` };
  }
  const args = (q.args ?? []).map(mostrar);
  const valor = q.dono ? simples(q.dono) : null;
  const dono = valor !== null && valor.length <= 16 ? valor : (q.dono ?? '');
  const chamada = `${dono ? `${dono}.` : ''}${q.chama}(${args.join(', ')})`;
  if (dono && PERTENCE.test(q.chama!) && args.length === 1) return { ...nada, linha: { ...fecho(q.sim), texto: chamada }, frase: `${args[0]} ${valor === null ? 'já está em' : 'aparece em'} ${dono}?` };
  if (dono && VAZIO.test(q.chama!) && !args.length) {
    // `nao fila.vazio()` já se pergunta do lado certo
    const sim = q.sim !== !!q.nega;
    return { ...nada, sim, nega: false, linha: { ...fecho(sim), texto: q.nega ? `nao ${chamada}` : chamada }, frase: q.nega ? `Ainda tem alguma coisa em ${dono}?` : `Não tem nada em ${dono}?` };
  }
  return { ...nada, linha: { ...fecho(q.sim), texto: chamada }, frase: `${chamada}?` };
}

/** O que a resposta faz, quando ela não é óbvia: mais de uma pergunta, um `nao` na frente ou um laço que olha no fim. */
function entao(c: Conta): string {
  const v = c.vale;
  if (v === undefined) return '';
  if (c.papel === 'se') return v ? ' Então entra no se.' : c.senao ? ' Então vai para o senao.' : ' Então não entra no se.';
  if (c.papel === 'enquanto') return v ? ' Então dá mais uma volta.' : ' Então o laço termina.';
  if (c.papel === 'faz') return v ? ' Então repete.' : ' Então o laço termina.';
  if (c.papel === 'ate') return v ? ' Então o laço termina.' : ' Então repete.';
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
export function perguntado(c: Conta, de: De, simples: (nome: string) => string | null): (Perguntado & { frase: [string, string] }) | null {
  if (!c.perguntas?.length) return null;
  const ps = c.perguntas.map((q) => pergunta(q, de, simples));
  const u = ps[ps.length - 1];
  // com mais de uma pergunta, só abre a conta que não se faz de cabeça
  const abre = (p: (typeof ps)[number]) => ps.length === 1 || (ps.length < 3 && p.antes.linhas.length === 1 && !/^[+-]$/.test(p.antes.linhas[0].op!));
  const linhas = ps.flatMap((p) => (abre(p) ? [...p.antes.linhas.slice(-3), p.linha] : [p.linha]));
  const composta = ps.length > 1 || u.nega || linhas.length > 1;
  const fim = c.papel === 'ate' || c.papel === 'faz' || ps.length > 1 || u.nega ? entao(c) : '';
  const resto = c.pulou ? ' O resto nem precisa ser olhado.' : '';
  // de muitas perguntas, a frase conta as últimas: a faixa mostra as outras
  const ditas = ps.slice(-3);
  const diz = (p: (typeof ps)[number], i: number) => {
    const j = c.perguntas![ps.length - ditas.length + i].junta;
    const contas = abre(p) ? p.antes.frases.slice(-3).map(([x]) => `${x} `).join('') : '';
    return i && j ? `${contas}${maiuscula(j)} ${p.frase.replace(/^(Ainda|Não)\b/u, (x) => x.toLowerCase())}` : `${contas}${p.frase}`;
  };
  const cedo = ditas.slice(0, -1).map((p, i) => `${diz(p, i)} ${p.sim ? 'Sim' : 'Não'}. `).join('');
  let depois = `${resto}${fim}`;
  const antes = `${cedo}${diz(u, ditas.length - 1)} `;
  if (antes.length + depois.length > 165) depois = fim || resto;
  return { linhas, frases: [], ultima: u.frase, sim: u.sim, composta, depois, frase: [antes, `${u.sim ? 'Sim' : 'Não'}.${depois}`] };
}
