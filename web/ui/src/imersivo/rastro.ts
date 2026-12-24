// O rastro que o editor já grava, visto pelo modo imersivo: cada passo com a
// pilha, as globais, o montão, o que a linha leu e escreveu e as contas dela.
// Nada aqui sabe o nome do algoritmo.

export interface Valor {
  tipo?: string;
  texto?: string;
  ref?: number;
}
export interface Variavel {
  nome: string;
  valor: Valor;
}
export interface Caixa {
  tipo: string;
  classe?: string;
  itens?: Valor[];
  campos?: Record<string, Valor>;
}
export type Montao = Record<string, Caixa>;
export interface Parte {
  texto: string;
  com?: string | null;
  valor: string;
}
export interface Conta {
  linha: number;
  coluna: number;
  partes: Parte[];
  /** Em que altura da pilha está a linha que chamou (só nas voltas). */
  fundo?: number;
}
export interface Desenho {
  id: number;
  forma: string;
  nomes: string[];
  grade?: number[];
  marcas?: { lidas: number[][]; escritas: number[][]; passadas: number[][] };
  apontados?: { nome: string; eixo: number; valor: number }[];
}
export interface Passo {
  linha: number;
  coluna: number;
  saida: string;
  quadros: { funcao: string; linha: number; variaveis: Variavel[] }[];
  globais: Variavel[];
  montao: Montao;
  desenhos: Desenho[];
  contas: Conta[];
  objetos?: { lidas: number[]; escritas: number[]; passadas: number[] };
  voltas?: Conta[];
  comparou?: boolean;
}
export interface Rastro {
  codigo: string;
  saida: string;
  passos: Passo[];
  /** As contas da última linha, que terminam depois do último passo. */
  contasFim: Conta[];
  voltasFim: Conta[];
}

/** Os passos com o fim do programa como um passo a mais. */
export function passosComFim(r: Rastro): Passo[] {
  const u = r.passos[r.passos.length - 1];
  if (!u) return [];
  const fim: Passo = { ...u, saida: r.saida, quadros: u.quadros.slice(0, 1), contas: r.contasFim, voltas: r.voltasFim, objetos: { lidas: [], escritas: [], passadas: [] } };
  return [...r.passos, fim];
}

export const ehRef = (v: Valor | undefined): v is Valor & { ref: number } => !!v && v.ref !== undefined && v.ref !== null;
export const mesmo = (a?: Valor, b?: Valor) => !!a && !!b && (ehRef(a) || ehRef(b) ? a.ref === b.ref : a.texto === b.texto);

/** As variáveis que a função que está rodando enxerga, as dela primeiro. */
export function variaveisDe(p: Passo): Variavel[] {
  const q = p.quadros[p.quadros.length - 1];
  const daqui = q ? q.variaveis : [];
  return [...daqui, ...p.globais.filter((g) => !daqui.some((v) => v.nome === g.nome))];
}
export const variavel = (p: Passo, nome: string) => variaveisDe(p).find((v) => v.nome === nome)?.valor;

const PARES: Record<string, string> = { '(': ')', '[': ']', '{': '}' };

/** Percorre um texto de código pulando aspas, com a profundidade de parênteses. */
function fora(texto: string, f: (i: number, fundo: number) => boolean | void) {
  let fundo = 0;
  let aspas = '';
  for (let i = 0; i < texto.length; i++) {
    const c = texto[i];
    if (aspas) {
      if (c === aspas) aspas = '';
      continue;
    }
    if (c === '"' || c === "'") {
      aspas = c;
      continue;
    }
    if (PARES[c]) fundo++;
    else if (c === ')' || c === ']' || c === '}') fundo--;
    if (f(i, fundo)) return;
  }
}

const COMPARACOES = ['==', '!=', '<=', '>=', '<', '>'];
const CONTAS = [' + ', ' - ', ' * ', ' / ', ' // ', ' % '];

/** `v[j] > v[j + 1]` em `v[j]`, `>`, `v[j + 1]`. Só com um operador fora dos parênteses. */
export function dividir(texto: string): { esq: string; op: string; dir: string; compara: boolean } | null {
  let achou: { i: number; op: string; compara: boolean } | null = null;
  let demais = false;
  fora(texto, (i, fundo) => {
    if (fundo !== 0) return;
    if (achou && i < achou.i + achou.op.length) return;
    const c = COMPARACOES.find((o) => texto.startsWith(o, i));
    const a = CONTAS.find((o) => texto.startsWith(o, i));
    const op = c || a;
    if (!op) return;
    if (achou) {
      demais = true;
      return true;
    }
    achou = { i, op, compara: !!c };
  });
  if (!achou || demais) return null;
  const { i, op, compara } = achou as { i: number; op: string; compara: boolean };
  return { esq: texto.slice(0, i).trim(), op: op.trim(), dir: texto.slice(i + op.length).trim(), compara };
}

/** O pedaço da linha que está rodando, a partir da coluna do passo: `se i == j`, `soma += m[i][j];`. */
export function pedaco(linha: string, coluna: number): [number, number] {
  const de = Math.max(0, coluna - 1);
  let ate = linha.length;
  fora(linha.slice(de), (i, fundo) => {
    const c = linha[de + i];
    if ((c === ';' && fundo <= 0) || (c === '{' && fundo === 1)) {
      ate = de + i + (c === ';' ? 1 : 0);
      return true;
    }
  });
  return [de, ate];
}
