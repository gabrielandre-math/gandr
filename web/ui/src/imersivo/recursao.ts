// A recursão que se divide: quando cada chamada faz duas ou mais, a pilha de
// chamadas mostra só um galho de cada vez. Aqui fica o desenho de todas elas,
// com a de agora acesa e, do lado de cada uma, o que ela devolveu.
import type { Acontecimento, Estado } from './acontecimentos';
import { novo } from './arranjo';
import { nota } from './medidas';
import type { Bloco } from './planta';
import { ehRef, type Passo } from './rastro';

interface Chamada {
  pai: Chamada | null;
  filhas: Chamada[];
  funcao: string;
  /** Os parâmetros que são um valor simples, com o que cada um recebeu. */
  recebeu: Map<string, string>;
  comObjeto: boolean;
  /** Em que momento ela começou, quando terminou e o que devolveu. */
  nasce: number;
  acaba: number;
  valor?: string;
}
export interface ArvoreDeChamadas {
  raizes: Chamada[];
  titulo: string;
  escrito: (c: Chamada) => string;
  /** O lugar de cada chamada, a partir do canto da árvore dela. */
  lugares: Map<Chamada, { x: number; y: number }>;
  casa: number;
  w: number;
  h: number;
}

/** O que um estado mostra da árvore: em que momento ele está e qual chamada está rodando. */
const quando = new WeakMap<Estado, { agora: number; aberta: Chamada | null }>();
const doTrecho = new WeakMap<Passo, ArvoreDeChamadas>();
export const arvoreDeChamadas = (passos: Passo[]) => (passos.length ? doTrecho.get(passos[0]) : undefined);

const ALTO = 50;
const DESCE = 88;
/** Mais chamadas do que isso não se leem num desenho pequeno. */
const MUITAS = { total: 34, folhas: 12, andares: 7 };

/** Acha as chamadas nos acontecimentos do trecho inteiro. */
export function anotarRecursao(passos: Passo[], evs: Acontecimento[]) {
  const todas: Chamada[] = [];
  const pilha: Chamada[] = [];
  let agora = 0;
  const estados = new Map<Estado, { agora: number; aberta: Chamada[] }>();
  for (const ev of evs) {
    if (!estados.has(ev.de)) estados.set(ev.de, { agora, aberta: pilha.slice() });
    const n = ev.para.andares.length - 1;
    if (ev.marco === 'chamada') {
      agora++;
      while (pilha.length >= n && pilha.length) pilha.pop()!.acaba ||= agora;
      const q = ev.para.passo.quadros[n];
      const vs = (q?.variaveis ?? []).filter((v) => v.nome !== 'isto');
      const montao = ev.para.passo.montao;
      const c: Chamada = {
        pai: pilha[pilha.length - 1] ?? null, filhas: [], funcao: ev.para.andares[n]?.funcao ?? '', nasce: agora, acaba: 0,
        recebeu: new Map(vs.filter((v) => !ehRef(v.valor) && v.valor.tipo !== 'nulo').map((v) => [v.nome, v.valor.texto ?? ''])),
        comObjeto: (q?.variaveis ?? []).some((v) => ehRef(v.valor) && !!montao[String(v.valor.ref)]?.classe),
      };
      c.pai?.filhas.push(c);
      todas.push(c);
      pilha.push(c);
    } else if (ev.marco === 'retorno') {
      agora++;
      const c = pilha[pilha.length - 1];
      if (c && ev.valor !== undefined) c.valor ??= ev.valor === 'verdadeiro' ? 'V' : ev.valor === 'falso' ? 'F' : ev.valor;
      if (c) c.acaba ||= agora;
      while (pilha.length > Math.max(0, n)) pilha.pop()!.acaba ||= agora;
    }
    estados.set(ev.para, { agora, aberta: pilha.slice() });
  }
  const a = montar(todas);
  if (!a) return;
  doTrecho.set(passos[0], a);
  for (const [e, { agora, aberta }] of estados) quando.set(e, { agora, aberta: aberta.findLast((c) => a.lugares.has(c)) ?? null });
}

/** A função que mais se divide, quando as chamadas dela cabem num desenho. */
function montar(todas: Chamada[]): ArvoreDeChamadas | null {
  const divide = new Map<string, number>();
  for (const c of todas) if (c.filhas.filter((f) => f.funcao === c.funcao).length > 1) divide.set(c.funcao, (divide.get(c.funcao) ?? 0) + 1);
  const funcao = [...divide].sort((x, y) => y[1] - x[1])[0]?.[0];
  if (!funcao) return null;
  const dela = todas.filter((c) => c.funcao === funcao);
  // dentro de outra que também se divide, este seria só um galho do desenho
  if (funcao === 'anônima' || dela.some((c) => todasAcima(c).some((x) => x.funcao !== funcao && divide.has(x.funcao)))) return null;
  // uma função que anda por objetos já tem o desenho deles
  if (dela.some((c) => c.comObjeto || (c.pai && c.pai.funcao !== funcao && todasAcima(c).some((x) => x.funcao === funcao)))) return null;
  const nomes = [...(dela[0]?.recebeu.keys() ?? [])];
  const variam = nomes.filter((n) => new Set(dela.map((c) => c.recebeu.get(n))).size > 1);
  const cabe = (ns: string[]) => ns.length > 0 && dela.every((c) => ns.map((n) => c.recebeu.get(n) ?? '').join(', ').length <= 9);
  const mostra = [variam, variam.slice(0, 2), variam.slice(0, 1)].find(cabe);
  if (!mostra || new Set(dela.map((c) => mostra.map((n) => c.recebeu.get(n)).join())).size < 2) return null;
  const escrito = (c: Chamada) => mostra.map((n) => c.recebeu.get(n) ?? '').join(', ');
  const raizes = dela.filter((c) => c.pai?.funcao !== funcao);
  const letras = Math.max(...dela.map((c) => escrito(c).length));
  const casa = Math.max(50, letras * 24 * 0.6 + 24);
  const valor = Math.max(0, ...dela.map((c) => (c.valor ?? '').length));
  if (valor > 8) return null;
  const vaga = casa + (valor ? valor * 22 * 0.6 + 14 : 0) + 20;
  const lugares: ArvoreDeChamadas['lugares'] = new Map();
  let [w, h] = [0, 0];
  for (const r of raizes) {
    let [folhas, total, andares] = [0, 0, 0];
    const por = (c: Chamada, d: number): number => {
      total++;
      andares = Math.max(andares, d + 1);
      const xs = c.filhas.filter((f) => f.funcao === funcao).map((f) => por(f, d + 1));
      const x = xs.length ? (xs[0] + xs[xs.length - 1]) / 2 : folhas++ * vaga + casa / 2;
      lugares.set(c, { x, y: d * DESCE });
      return x;
    };
    por(r, 0);
    if (total > MUITAS.total || folhas > MUITAS.folhas || andares > MUITAS.andares) return null;
    [w, h] = [Math.max(w, folhas * vaga - 20), Math.max(h, (andares - 1) * DESCE + ALTO)];
  }
  const simples = funcao.split('.').pop()!;
  return { raizes, escrito, lugares, casa, w, h: h + 44, titulo: mostra.length === nomes.length ? `chamadas de ${simples}(${mostra.join(', ')})` : `chamadas de ${simples}: ${mostra.join(', ')}` };
}
const todasAcima = (c: Chamada): Chamada[] => (c.pai ? [c.pai, ...todasAcima(c.pai)] : []);

/** O desenho das chamadas já feitas num estado. Nada antes da primeira. */
export function blocoDasChamadas(a: ArvoreDeChamadas, e: Estado): Bloco | null {
  const q = quando.get(e);
  const raiz = q && a.raizes.findLast((r) => r.nasce <= q.agora);
  if (!raiz) return null;
  return {
    w: a.w,
    h: a.h,
    letra: 0.8,
    por(m, x, y) {
      // cada árvore no meio do lugar da maior
      const dentro = [...a.lugares].filter(([c]) => c === raiz || todasAcima(c).includes(raiz));
      const larga = Math.max(...dentro.map(([, l]) => l.x)) + a.casa / 2;
      const [x0, y0] = [x - larga / 2, y - a.h / 2 + 44 + ALTO / 2];
      nota(m, 'chamadas', a.titulo, x, y - a.h / 2 + 10);
      dentro.forEach(([c, l]) => {
        if (c.nasce > q.agora) return;
        const k = c.nasce;
        const acesa = c === q.aberta;
        const acabou = c.acaba > 0 && c.acaba <= q.agora;
        m.set(`chamada:${k}`, novo({ x: x0 + l.x, y: y0 + l.y, w: a.casa, h: ALTO, esp: 18, r: 6, texto: a.escrito(c), tam: 24, uso: acesa ? 0.85 : 0, usado: acabou && !acesa ? 1 : 0, apagado: 0 }));
        if (acabou && c.valor !== undefined) m.set(`devolveu:${k}`, novo({ forma: 'texto', x: x0 + l.x + a.casa / 2 + 8, y: y0 + l.y, anc: 'e', texto: c.valor, tam: 22, peso: 650, verde: 1, camada: 2 }));
        const pai = c !== raiz && c.pai && a.lugares.get(c.pai);
        if (pai) {
          const [de, ate]: [number, number][] = [[x0 + pai.x, y0 + pai.y + ALTO / 2], [x0 + l.x, y0 + l.y - ALTO / 2]];
          m.set(`liga:chamada:${k}`, novo({ forma: 'aresta', pontos: [de, [(de[0] + ate[0]) / 2, (de[1] + ate[1]) / 2], ate], x: de[0], y: de[1], w: 2.4, apagado: acesa ? 0.1 : 0.5, camada: -1 }));
        }
      });
    },
  };
}
