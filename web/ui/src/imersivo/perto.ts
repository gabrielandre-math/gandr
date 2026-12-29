// Um grafo com as ligações mais curtas: os vértices chegam perto um do outro, do
// tamanho que eram, e a letra deles cresce quando a cena é pequena para tudo.
import { ehVertice, mudarLugares } from './anotar';
import { desviar, pesoDe } from './desvio';
import { donosDosTextos } from './nomes';
import type { Cena, Desenho } from './rastro';

/** Quanto do vão sobra, na largura e na altura, e o que as notas passam da beira esquerda e da direita. */
export type Encurta = [number, number, number, number];
/** O menor que um lado pode ficar. */
const MINIMO = 0.5;
/** A seta entre dois vértices, com a ponta e uma folga, sem o peso no meio e com ele. */
const [SETA, COM_PESO] = [24, 18];
/** Numa ligação em pé, o peso não sai do meio: a ponta precisa do lugar dela embaixo dele. */
const PONTA = 14;
/** Encolher menos do que isto não muda a letra. */
const VALE = 0.8;
/** A margem em volta dos vértices, que fica como era. */
const BEIRA = 48;
/** Mais vértices do que isto não são comparados dois a dois. */
const MUITOS = 60;
const curvas = (c: Cena) => c.pecas.filter((q) => q.tipo === 'linha' && (q.pontos?.length ?? 0) > 2).length;
/** Quantas setas acabam embaixo de uma nota ou do peso de outra ligação. */
function pontasTapadas(c: Cena): number {
  const escritos = c.pecas.flatMap((q) => {
    if (q.papel === 'etiqueta') return [{ x: q.x! + q.largura! / 2, y: q.y! + q.altura! / 2, w: q.largura!, h: q.altura! }];
    if (q.tipo !== 'texto') return [];
    const w = (q.texto ?? '').length * 7.2;
    return [{ x: q.x! + (q.ancora === 'middle' ? 0 : q.ancora === 'end' ? -w / 2 : w / 2), y: q.y! - 4, w, h: 12 }];
  });
  return c.pecas.filter((q) => {
    if (q.tipo !== 'linha' || !(q.seta || q.setaInicio) || (q.pontos?.length ?? 0) < 2) return false;
    const [ps, n] = [q.pontos!, q.pontos!.length];
    const [[x, y], [px, py]] = q.seta ? [ps[n - 1], ps[n - 2]] : [ps[0], ps[1]];
    const l = Math.hypot(px - x, py - y) || 1;
    // o meio da ponta, um pouco antes do fim da linha
    const [mx, my] = [x + ((px - x) * 4) / l, y + ((py - y) * 4) / l];
    return escritos.some((o) => Math.abs(o.x - mx) < o.w / 2 + 4 && Math.abs(o.y - my) < o.h / 2 + 6);
  }).length;
}
/** Com duas ou mais notas por vértice, alguma que ficava embaixo dele teria de ir para o lado: apertadas, não se sabe de quem elas são. */
const mudaramDeLado = (a: Cena, b: Cena) => a.pecas.some((q) => /\.r1$/.test(q.chave ?? '')) && a.pecas.some((q, i) => q.tipo === 'texto' && q.ancora !== b.pecas[i].ancora);

/** Quanto as ligações podem chegarPerto sem que um vértice, a nota dele ou o peso de uma ligação encoste no do lado. Nada quando ele não pode mudar. */
export function quantoEncurta(d: Desenho): Encurta | null {
  const c = d.cena!;
  const nos = new Map(c.pecas.filter(ehVertice).map((q) => [q.chave!, pesoDe(q)]));
  if (d.roda || nos.size > MUITOS) return null;
  // o que fica escrito em volta de um vértice é dele
  const donos = donosDosTextos(d);
  const cercos = new Map([...nos].map(([k, o]) => [k, { e: o.w / 2, d: o.w / 2, c: o.h / 2, b: o.h / 2 }]));
  for (const q of c.pecas) {
    const k = q.tipo === 'texto' ? donos.get(q) : undefined;
    const [o, s] = [nos.get(k ?? ''), cercos.get(k ?? '')];
    if (!o || !s) continue;
    const w = (q.texto ?? '').length * 7.2;
    const x = q.x! - o.x - (q.ancora === 'middle' ? w / 2 : q.ancora === 'end' ? w : 0);
    [s.e, s.d, s.c, s.b] = [Math.max(s.e, -x), Math.max(s.d, x + w), Math.max(s.c, o.y - q.y! + 10), Math.max(s.b, q.y! - o.y + 3)];
  }
  let [kx, ky] = [MINIMO, MINIMO];
  const xs = [...nos].map(([k, o]) => ({ ...o, s: cercos.get(k)! }));
  const pares = xs.flatMap((a, i) => xs.slice(i + 1).map((b) => {
    const [esq, dir, alto, baixo] = [...(a.x < b.x ? [a, b] : [b, a]), ...(a.y < b.y ? [a, b] : [b, a])];
    return { dx: Math.abs(a.x - b.x), dy: Math.abs(a.y - b.y), w: esq.s.d + dir.s.e + 14, h: alto.s.b + baixo.s.c + 14 };
  }));
  // os da mesma linha e os da mesma coluna decidem; os outros se afastam no que faltar menos
  for (const p of pares) if (p.dy < p.h * 0.6 && p.dx > 1) kx = Math.max(kx, p.w / p.dx);
  for (const p of pares) if (p.dx < p.w * 0.6 && p.dy > 1) ky = Math.max(ky, p.h / p.dy);
  for (const p of pares) {
    if (p.dx * kx >= p.w || p.dy * ky >= p.h) continue;
    const [x, y] = [p.w / Math.max(1, p.dx), p.h / Math.max(1, p.dy)];
    if (x / kx < y / ky) kx = x;
    else ky = y;
  }
  for (const q of c.pecas) {
    const m = q.tipo === 'linha' || q.papel === 'etiqueta' ? /^([^<>]+)[<>-]([^<>]+?)(\.w)?$/.exec(q.chave ?? '') : null;
    const [a, b] = [nos.get(m?.[1] ?? ''), nos.get(m?.[2] ?? '')];
    if (!a || !b || a === b) continue;
    const [dx, dy] = [Math.abs(a.x - b.x), Math.abs(a.y - b.y)];
    const deitada = dx / Math.hypot(dx, dy);
    const falta = ((a.w + b.w) / 2) * deitada + ((a.h + b.h) / 2) * (1 - deitada) + (q.papel === 'etiqueta' ? (q.largura ?? 0) * deitada + (q.altura ?? 0) * (1 - deitada) + COM_PESO + (m![0].includes('>') ? PONTA * (1 - deitada) : 0) : SETA);
    const tem = Math.hypot(dx * kx, dy * ky);
    if (tem < falta) [kx, ky] = [kx * (dx ? falta / tem : 1), ky * (dy ? falta / tem : 1)];
  }
  [kx, ky] = [Math.min(1, kx), Math.min(1, ky)];
  // uma ligação reta que teria de dar a volta diz menos do que a letra maior
  if (kx * ky > VALE) return [kx, ky, 0, 0];
  const r = desviar(encolher(d, [kx, ky, 0, 0]));
  const era = desviar(c);
  if (curvas(r) > curvas(era) || pontasTapadas(r) > pontasTapadas(era) || mudaramDeLado(era, r)) return null;
  const pontas = r.pecas.flatMap((q) => {
    if (q.tipo !== 'texto') return [];
    const w = (q.texto ?? '').length * 7.2;
    const x = q.x! - (q.ancora === 'middle' ? w / 2 : q.ancora === 'end' ? w : 0);
    return [[x, x + w]];
  });
  return [kx, ky, Math.max(0, ...pontas.map(([x]) => 6 - x)), Math.max(0, ...pontas.map(([, x]) => x + 6 - r.largura))];
}
/** O que serve para dois momentos do mesmo grafo. */
export const osDois = (a: Encurta, b: Encurta) => a.map((x, i) => Math.max(x, b[i])) as Encurta;
export const valeEncurtar = ([kx, ky, e, d]: Encurta, largura: number) => (kx + (e + d) / largura) * ky < VALE;

const prontas = new WeakMap<Cena, Map<string, Cena>>();
/** O grafo com as ligações encurtadas. */
export function chegarPerto(d: Desenho, k: Encurta): Cena {
  const deles = prontas.get(d.cena!) ?? prontas.set(d.cena!, new Map()).get(d.cena!)!;
  let r = deles.get(k.join());
  if (!r) deles.set(k.join(), (r = desviar(encolher(d, k))));
  return r;
}
function encolher(d: Desenho, [kx, ky, esq, dir]: Encurta): Cena {
  const c = d.cena!;
  const vs = c.pecas.filter(ehVertice).map((q) => [q.chave!, pesoDe(q)] as const);
  if (!vs.length) return c;
  // o vértice que entra depois não tira do lugar os que já estavam
  const vai = ([x, y]: [number, number]): [number, number] => [esq + BEIRA + (x - BEIRA) * kx, BEIRA + (y - BEIRA) * ky];
  const [x1, y1] = vai([c.largura - BEIRA, c.altura - BEIRA]);
  return { ...mudarLugares(c, new Map(vs.map(([chave, o]) => [chave, vai([o.x, o.y])])), donosDosTextos(d), vai), largura: x1 + BEIRA + dir, altura: y1 + BEIRA };
}
