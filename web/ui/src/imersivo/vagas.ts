// O lugar de cada estrutura, escolhido uma vez para um bom pedaço do programa:
// cada uma tem uma vaga do maior tamanho que ela alcança ali, e fica nela do
// começo ao fim. O trecho só é dividido quando a cena de antes e a de depois
// pedem tamanhos bem diferentes.
import type { Vista } from './arranjo';
import { fazerPlanta, type Bloco, type Folgas, type Lugar, type Ordem, type Peca, type Planta } from './planta';

/** Uma peça de um passo, com o papel dela: a mesma estrutura, ou a de mesmo nome em outra chamada. */
export type Montavel = Peca & { papel: string };
interface Forma {
  id: string;
  w: number;
  h: number;
  k: number;
  letra: number;
  casa?: number;
  perde: number;
}
interface Vaga {
  formas: Map<string, Forma>;
  ids: Set<number>;
  /** As formas da peça quando ela é maior: um vetor vazio que vira uma fileira de listas é medido pela fileira. */
  maior: { area: number; formas: Set<string> };
  /** O mesmo de cada estrutura que passa pela vaga: a forma escolhida tem de servir para todas as grandes. */
  deCada: Map<string, { area: number; formas: Set<string> }>;
}
const areaDe = (m: Montavel) => Math.min(...m.formas.filter((b) => (b.k ?? 1) === 1).map((b) => b.w * b.h));
/** As vagas de um pedaço do trecho, e o que dá para recolher. */
export type Vagas = Map<string, Vaga>;
const idDaForma = (b: Bloco, i: number) => b.id ?? String(i);

/** Duas peças com o mesmo papel à vista ao mesmo tempo ficam cada uma na sua vaga. */
export function comPapeis(ms: Montavel[]): Montavel[] {
  const usados = new Set<string>();
  for (const m of ms) {
    while (usados.has(m.papel)) m.papel += '+';
    usados.add(m.papel);
  }
  return ms;
}

/** Cada vaga cresce até caber a peça. */
export function juntar(vs: Vagas, ms: Montavel[]) {
  for (const m of ms) {
    const v = vs.get(m.papel) ?? { formas: new Map(), ids: new Set(), deCada: new Map(), maior: { area: 0, formas: new Set() } };
    vs.set(m.papel, v);
    m.ids?.forEach((id) => v.ids.add(id));
    const essa = { area: areaDe(m), formas: new Set(m.formas.map(idDaForma)) };
    if (essa.area > v.maior.area) v.maior = essa;
    if (m.ids && essa.area > (v.deCada.get(m.ids.join())?.area ?? 0)) v.deCada.set(m.ids.join(), essa);
    m.formas.forEach((b, i) => {
      const f = v.formas.get(idDaForma(b, i));
      if (!f) v.formas.set(idDaForma(b, i), { id: idDaForma(b, i), w: b.w, h: b.h, k: b.k ?? 1, letra: b.letra ?? 1, ...(b.casa ? { casa: b.casa } : {}), perde: b.perde ?? 0 });
      else [f.w, f.h, f.letra] = [Math.max(f.w, b.w), Math.max(f.h, b.h), Math.min(f.letra, b.letra ?? 1)];
    });
  }
}
export function unir(todas: Vagas[]): Vagas {
  const r: Vagas = new Map();
  for (const vs of todas)
    for (const [papel, v] of vs) {
      const u = r.get(papel) ?? { formas: new Map(), ids: new Set(), deCada: new Map(), maior: v.maior };
      if (v.maior.area > u.maior.area) u.maior = v.maior;
      r.set(papel, u);
      v.ids.forEach((id) => u.ids.add(id));
      for (const [id, x] of v.deCada) if (x.area > (u.deCada.get(id)?.area ?? 0)) u.deCada.set(id, x);
      for (const [id, f] of v.formas) {
        const g = u.formas.get(id);
        u.formas.set(id, g ? { ...g, w: Math.max(g.w, f.w), h: Math.max(g.h, f.h), letra: Math.min(g.letra, f.letra), perde: Math.max(g.perde, f.perde) } : f);
      }
    }
  return r;
}

export interface Plano {
  planta: Planta;
  /** De cada papel, o lugar e a forma escolhida, com o tamanho da vaga. */
  lugares: Map<string, Lugar & { id: string; w: number; h: number }>;
  vs: Vagas;
  /** O que não cabe grande neste pedaço. */
  fora: Set<string>;
}
/** O que o resto do programa já escolheu, para manter aqui quando dá: a forma de cada estrutura e a ordem delas. */
export interface Fixas {
  formas: Map<string, string>;
  ordem: Ordem | 'melhor';
  /** Onde cada uma estava na cena de antes. */
  antes?: Plano;
}
/** Em que ponto da tela, de -0,5 a 0,5, o plano põe cada papel. */
export const lugarNaTela = (plano: Plano, papel: string): [number, number] | undefined => {
  const l = plano.lugares.get(papel);
  return l && [l.x / (plano.planta.w || 1), l.y / (plano.planta.h || 1)];
};
/** Quantas estruturas saem do lugar entre um plano e outro. */
export const quantasMexem = (antes: Plano, depois: Plano) => [...depois.lugares.keys()].filter((papel) => {
  const [a, b] = [lugarNaTela(antes, papel), lugarNaTela(depois, papel)];
  return a && b && Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])) > 0.22;
}).length;
/** As formas da vaga: as da maior estrutura que passa por ela e, se der, só as que as outras grandes também têm. */
function formasDaVaga(v: Vaga): Forma[] {
  const [grandes, dela] = [[...v.deCada.values()].filter((x) => x.area * 3 > v.maior.area), [...v.formas.values()].filter((f) => v.maior.formas.has(f.id))];
  const deTodas = grandes.length > 1 ? dela.filter((f) => grandes.every((x) => x.formas.has(f.id))) : [];
  return deTodas.length ? deTodas : dela;
}
/** As formas que só entram quando a letra ficaria difícil sem elas: o grafo e a árvore com as ligações curtas e o plano com os pontos mais perto. */
const APERTADAS = new Set(['perto', 'baixa', 'curto']);
/** Com a letra deste tamanho, elas não são precisas. */
const FOLGADA = { pc: 0.38, telefone: 0.37 };
export function planejar(vs: Vagas, pesos: Map<string, number>, vista: Vista, folgas: Folgas, crescer: boolean, lugarDe: (papel: string) => number = () => 0, fixas?: Fixas): Plano {
  const comTodas = () => planejarCom(vs, pesos, vista, folgas, crescer, lugarDe, fixas);
  if (![...vs.values()].some((v) => [...v.formas.keys()].some((id) => APERTADAS.has(id)))) return comTodas();
  const sem: Vagas = new Map([...vs].map(([papel, v]) => {
    const formas = new Map([...v.formas].filter(([id]) => !APERTADAS.has(id)));
    return [papel, formas.size === v.formas.size ? v : { ...v, formas }];
  }));
  const solta = planejarCom(sem, pesos, vista, folgas, crescer, lugarDe, fixas);
  const plano = folgas.soltas || solta.planta.menor >= FOLGADA[vista.estreita ? 'telefone' : 'pc'] ? solta : comTodas();
  return { ...plano, vs };
}
function planejarCom(vs: Vagas, pesos: Map<string, number>, vista: Vista, folgas: Folgas, crescer: boolean, lugarDe: (papel: string) => number = () => 0, fixas?: Fixas): Plano {
  // sempre na mesma ordem: a estrutura que segue na cena de um pedaço para o outro não troca de lado
  const papeis = [...vs.keys()].sort((a, b) => lugarDe(a) - lugarDe(b));
  const daVaga = papeis.map((x) => formasDaVaga(vs.get(x)!).filter((f, i, fs) => !i || f.k < 1 || !fs.slice(0, i).some((g) => g.w <= f.w && g.h <= f.h && g.letra * g.k >= f.letra * f.k && g.perde <= f.perde)));
  const formas = papeis.map((x, i) => {
    const mesma = daVaga[i].filter((f) => f.id === fixas?.formas.get(x));
    return mesma.length ? mesma : daVaga[i];
  });
  const planta = fazerPlanta(papeis.map((x, i) => ({ formas: formas[i], peso: pesos.get(x), ids: [...vs.get(x)!.ids], fixa: x === 'recolhidas' })), vista, folgas, !crescer ? 'depressa' : (fixas?.ordem ?? 'melhor'), crescer, fixas?.antes && ((i) => lugarNaTela(fixas.antes!, papeis[i])));
  return { vs, planta, fora: new Set(), lugares: new Map(planta.lugares.map((l) => { const f = formas[l.i][l.forma]; return [papeis[l.i], { ...l, id: f.id, w: f.w, h: f.h }]; })) };
}

/** A forma da peça para a vaga dela, e quanto ela encolhe se for maior do que a vaga. */
export function naVaga(m: Montavel, l: { id: string; w: number; h: number }): { b: Bloco; k: number } {
  const encolhe = (b: Bloco) => Math.min(1, l.w / b.w, l.h / b.h);
  const i = m.formas.findIndex((b, j) => idDaForma(b, j) === l.id);
  if (i >= 0) return { b: m.formas[i], k: encolhe(m.formas[i]) };
  const cabe = m.formas.find((b) => encolhe(b) > 0.99) ?? m.formas.reduce((a, b) => (encolhe(b) * (b.k ?? 1) > encolhe(a) * (a.k ?? 1) ? b : a));
  return { b: cabe, k: encolhe(cabe) };
}

/** Uma parte da planta: o centro e o tamanho. */
export interface Enquadre {
  x: number;
  y: number;
  w: number;
  h: number;
}
/** A parte da planta em que estão as vagas `quais`. */
export function cercoDe(plano: Plano, quais: string[]): Enquadre {
  const ls = quais.flatMap((x) => plano.lugares.get(x) ?? []);
  if (!ls.length) return { x: 0, y: 0, w: plano.planta.w, h: plano.planta.h };
  const [x0, x1] = [Math.min(...ls.map((l) => l.x - (l.w * l.escala) / 2)), Math.max(...ls.map((l) => l.x + (l.w * l.escala) / 2))];
  const [y0, y1] = [Math.min(...ls.map((l) => l.y - (l.h * l.escala) / 2)), Math.max(...ls.map((l) => l.y + (l.h * l.escala) / 2))];
  return { x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 };
}
/** A câmera só muda quando a letra cresce bastante com isso. */
const GANHO = 1.3;
/**
 * De cada passo, a parte da planta com o que está na tela por perto dele: até
 * `perto` passos antes e depois. Quem vai e volta a toda hora conta sempre, e
 * assim a câmera quase não se mexe. Nada quando a planta inteira serve.
 */
export function enquadrar(planos: Plano[], papeis: string[][], perto: number, folga: Folgas, vista: Vista): (Enquadre | undefined)[] {
  const n = planos.length;
  const zoom = (w: number, h: number) => Math.min(folga.maximo, vista.w / (w + folga.lados), vista.h / (h + folga.alto));
  const conta = new Map<string, number>();
  const r: { q: Enquadre; z: number }[] = [];
  const feitos = new Map<Plano, Map<string, { q: Enquadre; z: number }>>();
  const somar = (i: number, d: number) => i >= 0 && i < n && papeis[i].forEach((x) => conta.set(x, (conta.get(x) ?? 0) + d));
  for (let i = 0; i < Math.min(perto, n); i++) somar(i, 1);
  for (let i = 0; i < n; i++) {
    somar(i + perto, 1);
    somar(i - perto - 1, -1);
    const plano = planos[i];
    const quais = [...plano.lugares.keys()].filter((x) => (conta.get(x) ?? 0) > 0);
    const deles = feitos.get(plano) ?? feitos.set(plano, new Map()).get(plano)!;
    const chave = quais.join();
    let f = deles.get(chave);
    if (!f) {
      const q = cercoDe(plano, quais);
      deles.set(chave, (f = { q, z: zoom(q.w, q.h) }));
    }
    r.push(f);
  }
  return r.map(({ q, z }, i) => (z > zoom(planos[i].planta.w, planos[i].planta.h) * GANHO ? q : undefined));
}

/** Onde vale dividir `n` passos, com o custo de cada pedaço e o preço de cada corte. */
export function dividir(cortes: number[], custo: (a: number, b: number) => number, preco: number): number[] {
  const ks = cortes;
  const melhor: { c: number; de: number }[] = [{ c: -preco, de: 0 }];
  for (let j = 1; j < ks.length; j++) {
    melhor[j] = { c: Infinity, de: 0 };
    for (let i = 0; i < j; i++) {
      if (melhor[i].c + preco >= melhor[j].c) continue;
      const c = melhor[i].c + preco + custo(i, j);
      if (c < melhor[j].c) melhor[j] = { c, de: i };
    }
  }
  const r = [ks.length - 1];
  while (r[0] > 0) r.unshift(melhor[r[0]].de);
  return r;
}
