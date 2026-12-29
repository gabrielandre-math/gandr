// O caminho de uma ligação sem passar por trás de um nó que não é ponta dela:
// um arco por fora, entre os nós de uma estrutura, ou o vão entre os cartões.
import type { Cena, Peca } from './rastro';

export type Ponto = [number, number];
/** Uma peça que a ligação não atravessa, pelo centro. */
export interface Peso {
  x: number;
  y: number;
  w: number;
  h: number;
  redondo?: boolean;
  /** O quanto incomoda passar por ela: um nó vale 1; o que está escrito embaixo dele, menos. */
  vale?: number;
}
const PONTOS = 15;

const dentro = (o: Peso, x: number, y: number, folga: number) => (o.redondo ? Math.hypot(x - o.x, y - o.y) < o.w / 2 + folga : Math.abs(x - o.x) < o.w / 2 + folga && Math.abs(y - o.y) < o.h / 2 + folga);
/** Quanto do caminho fica por trás das peças, no comprimento dele. */
export function atras(ps: Ponto[], outros: Peso[], folga = 3): number {
  let n = 0;
  for (let i = 1; i < ps.length; i++) {
    const [[x0, y0], [x1, y1]] = [ps[i - 1], ps[i]];
    const perto = outros.filter((o) => Math.max(x0, x1) > o.x - o.w / 2 - folga && Math.min(x0, x1) < o.x + o.w / 2 + folga && Math.max(y0, y1) > o.y - o.h / 2 - folga && Math.min(y0, y1) < o.y + o.h / 2 + folga);
    if (!perto.length) continue;
    const d = Math.hypot(x1 - x0, y1 - y0);
    const k = Math.max(1, Math.ceil(d / 4));
    for (let j = 0; j < k; j++) for (const o of perto) if (dentro(o, x0 + ((x1 - x0) * (j + 0.5)) / k, y0 + ((y1 - y0) * (j + 0.5)) / k, folga)) n += (d / k) * (o.vale ?? 1);
  }
  return n;
}
/** Quanto de um caminho corre colado em outro já feito: dois assim se leem como um só. */
function colado(ps: Ponto[], tracos: Ponto[][]): number {
  let n = 0;
  for (const t of tracos)
    for (let i = 1; i < ps.length - 1; i++)
      for (let j = 1; j < t.length; j++) {
        const [[x0, y0], [x1, y1]] = [t[j - 1], t[j]];
        const l2 = (x1 - x0) ** 2 + (y1 - y0) ** 2 || 1;
        const k = Math.max(0, Math.min(1, ((ps[i][0] - x0) * (x1 - x0) + (ps[i][1] - y0) * (y1 - y0)) / l2));
        if (Math.hypot(ps[i][0] - x0 - (x1 - x0) * k, ps[i][1] - y0 - (y1 - y0) * k) < 6) {
          n++;
          break;
        }
      }
  return n;
}
/** Quanto do caminho, em comprimento, corre junto de outro já feito, e quantas vezes ele corta algum. */
function comOutros(ps: Ponto[], tracos: Ponto[][]): [number, number] {
  let [junto, corta] = [0, 0];
  for (const t of tracos)
    for (let i = 1; i < ps.length; i++) {
      const [[ax, ay], [bx, by]] = [ps[i - 1], ps[i]];
      const d = Math.hypot(bx - ax, by - ay) || 1;
      for (let j = 1; j < t.length; j++) {
        const [[cx, cy], [ex, ey]] = [t[j - 1], t[j]];
        const lado = (x: number, y: number) => ((bx - ax) * (y - ay) - (by - ay) * (x - ax)) / d;
        const [p, q] = [lado(cx, cy), lado(ex, ey)];
        const f = Math.hypot(ex - cx, ey - cy) || 1;
        const [r, s] = [[ax, ay], [bx, by]].map(([x, y]) => ((ex - cx) * (y - cy) - (ey - cy) * (x - cx)) / f);
        if (p * q < 0 && r * s < 0) corta++;
        // quase na mesma reta: o pedaço em que um está do lado do outro
        if (Math.abs(p) > 9 || Math.abs(q) > 9) continue;
        const [u, v] = [[cx, cy], [ex, ey]].map(([x, y]) => ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / d);
        junto += Math.max(0, Math.min(d, Math.max(u, v)) - Math.max(0, Math.min(u, v)));
      }
    }
  return [junto, corta];
}
/** Um caminho corta o outro. */
export const cruzam = (a: Ponto[], b: Ponto[]) => comOutros(a, [b])[1] > 0;
/** Quanto de um caminho corre no mesmo traço de outro: duas setas assim se leem como uma. */
export const noMesmoTraco = (a: Ponto[], tracos: Ponto[][]) => comOutros(a, tracos)[0];
/** Onde a reta do centro de `o` até (x, y) sai dele. */
export function beira(o: Peso, [x, y]: Ponto, folga = 0): Ponto {
  const [dx, dy] = [x - o.x, y - o.y];
  const d = Math.hypot(dx, dy) || 1;
  const k = o.redondo ? o.w / 2 / d : Math.min(dx ? o.w / 2 / Math.abs(dx) : Infinity, dy ? o.h / 2 / Math.abs(dy) : Infinity);
  return [o.x + dx * (k + folga / d), o.y + dy * (k + folga / d)];
}

/**
 * De um nó a outro em arco, por fora dos que estão no caminho. O arco fica à
 * esquerda de quem anda por ele: a ida por cima e a volta por baixo.
 */
export function arco(a: Peso, b: Peso, outros: Peso[], tracos: Ponto[][] = [], fora?: (p: Ponto) => boolean): Ponto[] {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const d = Math.hypot(dx, dy) || 1;
  const [nx, ny] = [dy / d, -dx / d];
  let melhor: { nota: number; ps: Ponto[] } | null = null;
  for (const alto of [26, 34, 44, 56, 70, 86, 106, 130, 160, 200])
    for (const s of [1, -1])
      for (const t of [0.5, 0.3, 0.7]) {
        const nota0 = alto + (s < 0 ? 9 : 0) + (t === 0.5 ? 0 : 8);
        if (melhor && nota0 >= melhor.nota) continue;
        const meio: Ponto = [a.x + dx * t + nx * alto * 2 * s, a.y + dy * t + ny * alto * 2 * s];
        const [i, f] = [beira(a, meio, 1), beira(b, meio, 1)];
        const ps = Array.from({ length: PONTOS }, (_, k): Ponto => {
          const u = k / (PONTOS - 1);
          return [0, 1].map((e) => (1 - u) ** 2 * i[e] + 2 * u * (1 - u) * meio[e] + u * u * f[e]) as Ponto;
        });
        const nota = nota0 + atras(ps, outros, 5) * 12 + colado(ps, tracos) * 14 + (fora && ps.some(fora) ? 30 : 0);
        if (!melhor || nota < melhor.nota) melhor = { nota, ps };
      }
  return melhor!.ps;
}

const ehNo = (q: Peca) => !!q.chave && (q.tipo === 'circulo' || (q.tipo === 'caixa' && q.papel !== 'etiqueta'));
/** A peça pelo centro dela. */
export const pesoDe = (q: Peca): Peso => (q.tipo === 'circulo' ? { x: q.cx!, y: q.cy!, w: q.r! * 2, h: q.r! * 2, redondo: true } : { x: q.x! + (q.largura ?? 0) / 2, y: q.y! + (q.altura ?? 0) / 2, w: q.largura ?? 0, h: q.altura ?? 0 });
/** O que está escrito embaixo de um nó, no tamanho em que o núcleo o mede. */
const daNota = (q: Peca): Peso => {
  const w = (q.texto?.length ?? 0) * 6.8;
  return { x: q.x! + (q.ancora === 'start' ? w / 2 : q.ancora === 'end' ? -w / 2 : 0), y: q.y! - 4, w, h: 12, vale: 0.3 };
};
/** As peças de uma cena que uma ligação de `de` a `ate` não pode atravessar. */
export const noCaminho = (pecas: Peca[], de: string, ate: string): Peso[] => pecas.flatMap((q) => {
  const k = q.chave ?? '';
  if (k === de || k === ate || k.startsWith(`${de}.`) || k.startsWith(`${ate}.`)) return [];
  return ehNo(q) ? [pesoDe(q)] : q.tipo === 'texto' && /\.r\d*$/.test(k) ? [daNota(q)] : [];
});

const prontas = new WeakMap<Cena, Cena>();
/** A mesma cena, com as ligações que passariam por trás de um nó por fora dele. */
export function desviar(c: Cena): Cena {
  let r = prontas.get(c);
  if (!r) prontas.set(c, (r = comPesosLivres(notasLivres(comDesvios(c)))));
  prontas.set(r, r);
  return r;
}
/** O mesmo numa cena em que o que está escrito embaixo de cada nó já tem o lugar dele, com as ligações saindo depois dele. */
export function desviarSoLinhas(c: Cena): Cena {
  const r = comPesosLivres(comDesvios(c));
  prontas.set(c, r);
  prontas.set(r, r);
  return r;
}
function comDesvios(c: Cena): Cena {
  const nos = new Map(c.pecas.filter(ehNo).map((q) => [q.chave!, q]));
  if (nos.size < 3 || nos.size > 80) return c;
  let largura = c.largura;
  let altura = c.altura;
  let mudou = false;
  const tracos: Ponto[][] = [];
  const pecas = c.pecas.map((q): Peca => {
    const m = q.tipo === 'linha' && q.pontos && q.pontos.length > 1 ? /^([^<>]+)([<>])([^<>]+)$/.exec(q.chave ?? '') : null;
    if (m && m[1] === m[3] && nos.has(m[1]) && q.pontos!.every(([x, y]) => Math.hypot(x - q.pontos![0][0], y - q.pontos![0][1]) < 1)) {
      mudou = true;
      return { ...q, pontos: voltaNele(pesoDe(nos.get(m[1])!), m[1], c.pecas) };
    }
    if (!m || !nos.has(m[1]) || !nos.has(m[3]) || m[1] === m[3]) return q;
    const so = noCaminho(c.pecas, m[1], m[3]);
    const nosDoMeio = so.filter((o) => !o.vale);
    // a curva que já existe para contornar um nó passa a uma folga dele e do que está escrito nele: colada, ela parece sair dele ou chegar nele
    const raspa = (ps: Ponto[]) => atras(ps, nosDoMeio, 5) + atras(ps, so.filter((o) => o.vale), 0);
    const colada = q.pontos!.length > 2 && !!q.seta && raspa(q.pontos!) > 8;
    if (atras(q.pontos!, nosDoMeio, -2) < 8 && !colada) {
      tracos.push(q.pontos!);
      return q;
    }
    const [de, ate] = m[2] === '>' ? [m[1], m[3]] : [m[3], m[1]];
    // numa lista, a ligação sai da casa do ponteiro
    const [a, b] = [pesoDe(nos.get(`${de}.p`) ?? nos.get(de)!), pesoDe(nos.get(ate)!)];
    const pontos = arco(a, b, so, tracos, ([x, y]) => x < 2 || y < 2);
    if (colada ? raspa(pontos) > raspa(q.pontos!) * 0.5 : atras(pontos, nosDoMeio, -2) >= atras(q.pontos!, nosDoMeio, -2)) {
      if (colada) tracos.push(q.pontos!);
      return q;
    }
    tracos.push(pontos);
    mudou = true;
    [largura, altura] = [Math.max(largura, ...pontos.map((p) => p[0] + 6)), Math.max(altura, ...pontos.map((p) => p[1] + 6))];
    return { ...q, pontos };
  });
  return mudou ? { ...c, largura, altura, pecas } : c;
}

/** A ligação que passou a sair de um nó e chegar nele mesmo: uma volta do lado em que há mais lugar. */
function voltaNele(o: Peso, chave: string, pecas: Peca[]): Ponto[] {
  const r = Math.max(o.w, o.h) / 2;
  const saem = pecas.flatMap((q) => {
    const m = q.tipo === 'linha' ? /^([^<>]+)[<>]([^<>]+)$/.exec(q.chave ?? '') : null;
    const ps = q.pontos ?? [];
    return !m || m[1] === m[2] || ps.length < 2 ? [] : m[1] === chave ? [ps[1]] : m[2] === chave ? [ps[ps.length - 2]] : [];
  });
  const nos = pecas.filter((q) => ehNo(q) && q.chave !== chave).map(pesoDe);
  const perto = [...saem, ...nos.filter((n) => Math.hypot(n.x - o.x, n.y - o.y) < r * 6).map((n): Ponto => [n.x, n.y])].map(([x, y]) => Math.atan2(y - o.y, x - o.x));
  const livre = (a: number) => Math.min(Math.PI, ...perto.map((b) => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)))));
  // na beira de fora do desenho a volta sairia da cena
  const lados = [-Math.PI / 2, 0, Math.PI, Math.PI / 2].filter((a) => o.x + Math.cos(a) * r * 2.2 > 0 && o.y + Math.sin(a) * r * 2.2 > 0);
  const lado = (lados.length ? lados : [0]).reduce((a, b) => (livre(b) > livre(a) + 0.2 ? b : a));
  const [cx, cy, raio] = [o.x + Math.cos(lado) * r * 1.35, o.y + Math.sin(lado) * r * 1.35, r * 0.72];
  return Array.from({ length: 13 }, (_, k) => lado - 2.3 + (k * 4.6) / 12).map((a): Ponto => [cx + Math.cos(a) * raio, cy + Math.sin(a) * raio]);
}

const LETRA = 7.2;
const LINHA = 13;
/**
 * O que está escrito embaixo de um vértice, quando dali sai uma ligação com peso
 * ou com ponta: os dois números ficariam empilhados, e a ponta coberta. Ele vai
 * para o lado do vértice em que não há ligação.
 */
function notasLivres(c: Cena): Cena {
  const nos = c.pecas.filter(ehNo);
  if (nos.length < 3 || nos.length > 60 || !c.pecas.some((q) => q.tipo === 'linha' && (q.seta || c.pecas.some((o) => o.chave === `${q.chave}.w`)))) return c;
  const linhas = c.pecas.filter((q) => q.tipo === 'linha' && q.pontos && q.pontos.length > 1);
  const novos = new Map<Peca, Peca>();
  const postos: Peso[] = [];
  for (const no of nos) {
    const notas = c.pecas.filter((q) => q.tipo === 'texto' && /\.r\d*$/.test(q.chave ?? '') && q.chave!.replace(/\.r\d*$/, '') === no.chave);
    const o = pesoDe(no);
    if (!notas.length || notas.some((q) => q.ancora !== 'middle' || Math.abs(q.x! - o.x) > 3 || q.y! < o.y + o.h / 2)) continue;
    // com uma ligação que volta para ele mesmo, em cima e dos lados já não há lugar para o nome de quem aponta
    if (linhas.some((q) => q.chave === `${no.chave}>${no.chave}`)) { postos.push(...notas.map(daNota)); continue; }
    // para que lado cada ligação sai dele
    const saem = linhas.flatMap((q) => { const m = /^([^<>]+)[<>]([^<>]+)$/.exec(q.chave ?? ''); const ps = q.pontos!; return m?.[1] === no.chave ? [ps[1]] : m?.[2] === no.chave ? [ps[ps.length - 2]] : []; }).map(([x, y]) => Math.atan2(y - o.y, x - o.x));
    // com lugar para um número crescer, o desenho não anda quando 9 vira 10
    const [w, h] = [Math.max(4, ...notas.map((q) => q.texto!.length)) * LETRA, notas.length * LINHA];
    /** O quanto o lugar está livre: longe das ligações dele, e sem encostar em outro nó, em outra nota nem no traço de ninguém. */
    const livre = (p: Peso, angulo: number, abre: number) => {
      const perto = Math.min(Math.PI, ...saem.map((a) => Math.abs(Math.atan2(Math.sin(a - angulo), Math.cos(a - angulo)))));
      const bate = [...nos.filter((x) => x !== no).map(pesoDe), ...postos].some((x) => Math.abs(x.x - p.x) < (x.w + p.w) / 2 + 3 && Math.abs(x.y - p.y) < (x.h + p.h) / 2 + 2);
      const ponta = linhas.some((q) => q.seta && Math.abs(q.pontos![q.pontos!.length - 1][0] - p.x) < p.w / 2 + 3 && Math.abs(q.pontos![q.pontos!.length - 1][1] - p.y) < p.h / 2 + 6);
      // no vão entre dois nós vizinhos, não se sabe de qual dos dois ele é
      const doVizinho = Math.abs(Math.sin(angulo)) < 0.1 && nos.some((x) => { const v = pesoDe(x); return x !== no && Math.abs(v.y - p.y) < (v.h + p.h) / 2 && Math.abs(v.x - p.x) - (v.w + p.w) / 2 < 16; });
      return (perto > abre ? 1 : perto / abre) - (bate ? 5 : 0) - (doVizinho ? 0.45 : 0) - (ponta ? 0.5 : 0) - Math.min(0.6, linhas.reduce((n, q) => n + atras(q.pontos!, [p], 0), 0) / 40);
    };
    const embaixo: Peso = { x: o.x, y: o.y + o.h / 2 + 5 + h / 2, w, h };
    const lugares: [Peso, number, number, 'middle' | 'start' | 'end'][] = [
      [embaixo, Math.PI / 2, 0.95, 'middle'],
      [{ x: o.x + o.w / 2 + 5 + w / 2, y: o.y, w, h }, 0, 0.5, 'start'],
      [{ x: o.x - o.w / 2 - 5 - w / 2, y: o.y, w, h }, Math.PI, 0.5, 'end'],
      [{ x: o.x, y: o.y - o.h / 2 - 5 - h / 2, w, h }, -Math.PI / 2, 0.95, 'middle'],
      // em cima, encostado num canto do nó: a seta entra pelo outro
      [{ x: o.x - o.w / 2 + w / 2 - 6, y: o.y - o.h / 2 - 5 - h / 2, w, h }, -Math.PI * 0.72, 0.8, 'start'],
      [{ x: o.x + o.w / 2 - w / 2 + 6, y: o.y - o.h / 2 - 5 - h / 2, w, h }, -Math.PI * 0.28, 0.8, 'end'],
    ];
    // um texto comprido na beira alarga o desenho, e a letra de tudo diminui: ali ele só vai quando embaixo não dá mesmo
    const notasDe = lugares.map(([p, a, abre], i) => livre(p, a, abre) - (i && notas.some((q) => q.texto!.length > 5) && (p.x - w / 2 < 0 || p.x + w / 2 > c.largura) ? 0.45 : 0));
    // embaixo é o de sempre: outro lado só quando ali a ligação atrapalha de verdade
    let k = 0;
    if (notasDe[0] < 0.9) for (let i = 1; i < lugares.length; i++) if (notasDe[i] > notasDe[k] + 0.25) k = i;
    const [p, , , ancora] = lugares[k];
    postos.push(p);
    if (!k) continue;
    notas.sort((a, b) => a.y! - b.y!).forEach((q, i) => novos.set(q, { ...q, x: ancora === 'middle' ? p.x : ancora === 'start' ? p.x - w / 2 : p.x + w / 2, y: p.y - h / 2 + i * LINHA + 10, ancora }));
  }
  if (!novos.size) return c;
  const pecas = c.pecas.map((q) => novos.get(q) ?? q);
  // um nome do lado do vértice da beira alarga a cena
  const lados = [...novos.values()].map((q) => { const w = Math.max(4, q.texto!.length) * LETRA; return q.ancora === 'start' ? [q.x!, q.x! + w] : q.ancora === 'end' ? [q.x! - w, q.x!] : [q.x! - w / 2, q.x! + w / 2]; });
  const [dx, dy] = [Math.max(0, 4 - Math.min(...lados.map((x) => x[0]))), Math.max(0, 14 - Math.min(...[...novos.values()].map((q) => q.y!)))];
  const largura = Math.max(c.largura, ...lados.map((x) => x[1] + 4)) + dx;
  const anda = (q: Peca): Peca => ({ ...q, ...(q.x === undefined ? {} : { x: q.x + dx }), ...(q.cx === undefined ? {} : { cx: q.cx + dx }), ...(q.y === undefined ? {} : { y: q.y + dy }), ...(q.cy === undefined ? {} : { cy: q.cy + dy }), ...(q.pontos ? { pontos: q.pontos.map(([x, y]): Ponto => [x + dx, y + dy]) } : {}) });
  return { ...c, largura, altura: c.altura + dy, pecas: dx || dy ? pecas.map(anda) : pecas, aoLado: true };
}

/** O peso de cada ligação num ponto dela em que não fica em cima de um nó, do que está escrito embaixo dele nem de outro peso. */
export function comPesosLivres(c: Cena): Cena {
  const pesos = c.pecas.filter((q) => q.papel === 'etiqueta' && q.chave?.endsWith('.w'));
  if (!pesos.length || pesos.length > 80) return c;
  const fixos = c.pecas.flatMap((q) => (ehNo(q) ? [pesoDe(q)] : q.tipo === 'texto' && /\.r\d*$/.test(q.chave ?? '') ? [daNota(q)] : []));
  const linhas = new Map(c.pecas.flatMap((q) => (q.tipo === 'linha' && q.pontos ? [[q.chave, q.pontos] as const] : [])));
  // a ponta de cada seta também conta: tapada, não se sabe para que lado a ligação vai
  for (const q of c.pecas) if (q.tipo === 'linha' && q.seta && q.pontos?.length) { const [x, y] = q.pontos[q.pontos.length - 1]; fixos.push({ x, y, w: 9, h: 9 }); }
  const postos = pesos.map(pesoDe);
  const bate = (p: Peso, i: number) => {
    const n = (o: Peso) => Math.max(0, (p.w + o.w) / 2 + 1 - Math.abs(p.x - o.x)) * Math.max(0, (p.h + o.h) / 2 - 1 - Math.abs(p.y - o.y));
    return fixos.reduce((s, o) => s + n(o), 0) + postos.reduce((s, o, k) => s + (k === i ? 0 : n(o)), 0);
  };
  const novos = new Map<Peca, Peca>();
  pesos.forEach((q, i) => {
    const ps = linhas.get(q.chave!.slice(0, -2));
    const era = postos[i];
    let melhor = bate(era, i);
    if (!melhor || !ps || ps.length < 2) return;
    // o quanto o peso fica de lado do meio da linha: a ida e a volta têm cada uma o seu
    const cada = ps.slice(1).map((p, k) => Math.hypot(p[0] - ps[k][0], p[1] - ps[k][1]));
    const tudo = cada.reduce((a, b) => a + b, 0);
    const em = (t: number): Ponto => {
      let falta = tudo * t;
      for (let k = 0; k < cada.length; k++) {
        if (falta <= cada[k] || k === cada.length - 1) return [ps[k][0] + ((ps[k + 1][0] - ps[k][0]) * falta) / (cada[k] || 1), ps[k][1] + ((ps[k + 1][1] - ps[k][1]) * falta) / (cada[k] || 1)];
        falta -= cada[k];
      }
      return ps[0];
    };
    const [mx, my] = em(0.5);
    const [dx, dy] = Math.hypot(era.x - mx, era.y - my) < 12 ? [era.x - mx, era.y - my] : [0, 0];
    for (const t of [0.44, 0.56, 0.38, 0.62, 0.32, 0.68, 0.26, 0.74]) {
      const [x, y] = em(t);
      const p = { ...era, x: x + dx, y: y + dy };
      const n = bate(p, i);
      if (n < melhor - 1) [melhor, postos[i]] = [n, p];
      if (!n) break;
    }
    if (postos[i] !== era) novos.set(q, { ...q, x: postos[i].x - q.largura! / 2, y: postos[i].y - q.altura! / 2 });
  });
  return novos.size ? { ...c, pecas: c.pecas.map((q) => novos.get(q) ?? q) } : c;
}

/** O ponto que fica a uma fração do caminho. */
export function aoLongo(ps: Ponto[], t: number): Ponto {
  const cada = ps.slice(1).map((p, k) => Math.hypot(p[0] - ps[k][0], p[1] - ps[k][1]));
  let falta = cada.reduce((a, b) => a + b, 0) * t;
  for (let k = 0; k < cada.length; k++) {
    if (falta <= cada[k] || k === cada.length - 1) return [ps[k][0] + ((ps[k + 1][0] - ps[k][0]) * falta) / (cada[k] || 1), ps[k][1] + ((ps[k + 1][1] - ps[k][1]) * falta) / (cada[k] || 1)];
    falta -= cada[k];
  }
  return ps[0];
}
const comprido = (ps: Ponto[]) => ps.slice(1).reduce((n, p, k) => n + Math.hypot(p[0] - ps[k][0], p[1] - ps[k][1]), 0);
/** Cada canto do caminho em três pontos, para ele dobrar macio. */
export function cantosMacios(ps: Ponto[]): Ponto[] {
  return ps.flatMap((p, i): Ponto[] => {
    if (!i || i === ps.length - 1) return [p];
    const perto = (q: Ponto): Ponto => {
      const d = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1;
      const k = Math.min(14, d / 2) / d;
      return [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k];
    };
    const [a, b] = [perto(ps[i - 1]), perto(ps[i + 1])];
    return [a, [(a[0] + b[0]) / 4 + p[0] / 2, (a[1] + b[1]) / 4 + p[1] / 2], b];
  });
}

/**
 * De um cartão a outro pelos vãos entre os que estão no caminho: sai de um
 * lado, anda por um corredor e entra pelo lado livre do outro. `sai` é o ponto
 * de onde a seta parte, quando ela é de uma casa que está dentro do cartão.
 */
export function pelosVaos(a: Peso, b: Peso, outros: Peso[], tracos: Ponto[][] = [], sai?: number, faixas = [18, 28]): Ponto[] {
  // de um passo para o outro os cartões quase nunca saem do lugar: o mesmo caminho serve
  const n = (x: number) => Math.round(x);
  const chave = `${[a, b, ...outros].map((o) => `${n(o.x)} ${n(o.y)} ${n(o.w)} ${n(o.h)} ${o.vale ?? 1}`).join()}|${tracos.map((t) => t.map(([x, y]) => `${n(x)} ${n(y)}`).join()).join('/')}|${sai === undefined ? '' : n(sai)}|${faixas.length}`;
  const ja = caminhos.get(chave);
  if (ja) return ja.map(([x, y]) => [x, y]);
  const r = procurarVao(a, b, outros, tracos, sai, faixas);
  if (caminhos.size > 3000) caminhos.clear();
  caminhos.set(chave, r);
  return r.map(([x, y]) => [x, y]);
}
const caminhos = new Map<string, Ponto[]>();

/** Quanto custa andar por um trecho reto, em pé ou deitado: o que ele atravessa, o que encosta e o que corta. */
function custoDosTrechos(a: Peso, b: Peso, outros: Peso[], tracos: Ponto[][]) {
  const linhas = tracos.flatMap((t) => t.slice(1).map((q, i) => [t[i][0], t[i][1], q[0], q[1]] as const));
  /** O comprimento do trecho dentro da peça. */
  const nela = (o: Peso, x0: number, y0: number, x1: number, y1: number, folga: number) => {
    const [w, h] = [o.w / 2 + folga, o.h / 2 + folga];
    const [dx, dy] = [Math.min(x1, o.x + w) - Math.max(x0, o.x - w), Math.min(y1, o.y + h) - Math.max(y0, o.y - h)];
    return dx < 0 || dy < 0 || (x0 === x1 ? dx <= 0 && Math.abs(x0 - o.x) >= w : dy <= 0 && Math.abs(y0 - o.y) >= h) ? 0 : x0 === x1 ? dy : dx;
  };
  // milhares de caminhos dividem as mesmas poucas centenas de trechos
  const guardados = [new Map<number, number>(), new Map<number, number>()];
  const inteiro = (v: number) => Math.min(8191, Math.max(0, Math.round(v) + 4096));
  return (p: Ponto, q: Ponto, noMeio: boolean): number => {
    const [x0, x1] = p[0] < q[0] ? [p[0], q[0]] : [q[0], p[0]];
    const [y0, y1] = p[1] < q[1] ? [p[1], q[1]] : [q[1], p[1]];
    const k = ((inteiro(x0) * 8192 + inteiro(y0)) * 8192 + inteiro(x1)) * 8192 + inteiro(y1);
    const deles = guardados[noMeio ? 1 : 0];
    const ja = deles.get(k);
    if (ja !== undefined) return ja;
    let c = 0;
    for (const o of outros) {
      const perto = nela(o, x0, y0, x1, y1, 11);
      if (perto) c += (perto * 5 + nela(o, x0, y0, x1, y1, 4) * 40) * (o.vale ?? 1);
    }
    if (noMeio) c += (nela(b, x0, y0, x1, y1, 0) + nela(a, x0, y0, x1, y1, 6)) * 40;
    const emPe = x0 === x1;
    for (const [cx, cy, ex, ey] of linhas) {
      if (Math.max(cx, ex) < x0 - 9 || Math.min(cx, ex) > x1 + 9 || Math.max(cy, ey) < y0 - 9 || Math.min(cy, ey) > y1 + 9) continue;
      // de que lado do trecho cada ponta da outra está, e onde as duas retas se encontram
      const [f, g] = emPe ? [cx - x0, ex - x0] : [cy - y0, ey - y0];
      const [u, v] = emPe ? [cy, ey] : [cx, ex];
      const [m0, m1] = emPe ? [y0, y1] : [x0, x1];
      if (f * g < 0) {
        const em = u + ((v - u) * f) / (f - g);
        if (em > m0 && em < m1) c += 700;
      }
      if (Math.abs(f) <= 9 && Math.abs(g) <= 9) c += Math.max(0, Math.min(m1, Math.max(u, v)) - Math.max(m0, Math.min(u, v))) * 5;
    }
    deles.set(k, c);
    return c;
  };
}

function procurarVao(a: Peso, b: Peso, outros: Peso[], tracos: Ponto[][], sai: number | undefined, faixas: number[]): Ponto[] {
  const F = 5;
  // o último trecho cabe a ponta
  const ENTRA = [24, 36, 13];
  const [ae, ad, ac, ab] = [a.x - a.w / 2, a.x + a.w / 2, a.y - a.h / 2, a.y + a.h / 2];
  const [be, bd, bc, bb] = [b.x - b.w / 2, b.x + b.w / 2, b.y - b.h / 2, b.y + b.h / 2];
  const todos = [a, b, ...outros];
  // dois corredores quase no mesmo lugar são um só
  const semVizinhos = (xs: number[]) => xs.map(Math.round).sort((x, y) => x - y).filter((x, i, v) => !i || x - v[i - 1] > 2);
  const colunas = semVizinhos(todos.flatMap((o) => faixas.flatMap((f) => [o.x - o.w / 2 - f, o.x + o.w / 2 + f])));
  const fileiras = semVizinhos(todos.flatMap((o) => [18, 28].flatMap((f) => [o.y - o.h / 2 - f, o.y + o.h / 2 + f])));
  const x0 = sai ?? a.x;
  const xb = Math.max(be + Math.min(20, b.w / 3), Math.min(bd - Math.min(20, b.w / 3), x0));
  const candidatos: Ponto[][] = [];
  const porCima: [Ponto, number][] = [[[x0, ab + F], 1], [[x0, ac - F], -1]];
  // a um quarto da largura, quando do meio dele já sai ou chega outra
  const quarto = Math.max(be + 14, b.x - b.w * 0.27);
  const chegaEm: [Ponto, number][] = [[[b.x, bc - F], -1], [[xb, bc - F], -1], [[b.x, bb + F], 1], [[quarto, bb + F], 1]];
  const ladosDeA: [Ponto, number][] = sai === undefined ? [[[ad + F, a.y], 1], [[ae - F, a.y], -1]] : [];
  const ladosDeB: [Ponto, number][] = [[[bd + F, b.y], 1], [[be - F, b.y], -1]];
  for (const [p, s] of porCima)
    for (const [q, e] of chegaEm) {
      // direto, quando um está na frente do outro
      if (s === -e && Math.abs(p[0] - q[0]) < 1 && (q[1] - p[1]) * s > 0) candidatos.push([p, q]);
      for (const y of fileiras) if ((y - p[1]) * s > 0 && (y - q[1]) * e > 0) candidatos.push([p, [p[0], y], [q[0], y], q]);
      for (const y of [p[1] + 13 * s, p[1] + 27 * s])
        for (const x of colunas) for (const z of ENTRA) candidatos.push([p, [p[0], y], [x, y], [x, q[1] + z * e], [q[0], q[1] + z * e], q]);
    }
  for (const x of colunas) {
    for (const [q, e] of ladosDeB) {
      // o último trecho cabe a ponta
      if ((x - q[0]) * e < 20) continue;
      for (const [p, s] of ladosDeA) if ((x - p[0]) * s > 0) candidatos.push([p, [x, p[1]], [x, q[1]], q]);
      for (const [p, s] of porCima) {
        for (const y of [p[1] + 13 * s, p[1] + 27 * s]) candidatos.push([p, [p[0], y], [x, y], [x, q[1]], q]);
        // reto de verdade: a conta de cada trecho é de quem anda em pé ou deitado
        if (Math.abs(p[0] - x) < 1) candidatos.push([p, [p[0], q[1]], q]);
      }
    }
    for (const [p, s] of ladosDeA) if ((x - p[0]) * s > 0) for (const [q, e] of chegaEm) for (const z of ENTRA) candidatos.push([p, [x, p[1]], [x, q[1] + z * e], [q[0], q[1] + z * e], q]);
  }
  let melhor: { nota: number; ps: Ponto[] } | null = null;
  const pesados = candidatos.map((ps) => ({ ps, base: comprido(ps) + ps.length * 26 })).sort((x, y) => x.base - y.base);
  const custo = custoDosTrechos(a, b, outros, tracos);
  for (const { ps, base } of pesados) {
    if (melhor && base >= melhor.nota) break;
    let nota = base;
    for (let i = 1; i < ps.length && (!melhor || nota < melhor.nota); i++) nota += custo(ps[i - 1], ps[i], i > 1 && i < ps.length - 1);
    if (!melhor || nota < melhor.nota) melhor = { nota, ps };
  }
  if (melhor) melhor.ps = melhor.ps.filter((p, i, v) => !i || Math.hypot(p[0] - v[i - 1][0], p[1] - v[i - 1][1]) > 0.5);
  return melhor ? cantosMacios(melhor.ps) : [[a.x, a.y], [b.x, b.y]];
}
