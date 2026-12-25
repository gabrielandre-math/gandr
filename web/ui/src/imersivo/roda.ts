// Uma lista que dá a volta aparece como roda: cada nó tem o lugar dele, e quem
// anda são os ponteiros. O núcleo manda a lista em fila; aqui as mesmas peças,
// com as mesmas chaves, ganham o lugar na roda, olhando o trecho inteiro para
// nenhum nó mudar de lugar à toa.
import type { Cena, Desenho, Passo, Peca } from './rastro';

export type Ponto = [number, number];
/** Uma roda maior do que isto não cabe com a letra legível: continua em fila. */
const NA_RODA = 12;
/** Uma letra de um nome, no tamanho em que o núcleo o mede. */
const LETRA = 7.4;
const PONTOS = 14;

interface Lido {
  nos: Map<string, Peca>;
  /** Na ordem em que o núcleo os pôs. */
  ordem: string[];
  prox: Map<string, string>;
  ant: Map<string, string>;
  linhas: Map<string, Peca>;
}
/** Uma sequência de nós em volta de uma roda. */
interface Volta {
  nos: string[];
  fecha: boolean;
}
interface Estado {
  /** Em que ângulo cada nó está, em voltas (0 é o alto), e em que roda. */
  onde: Map<string, { t: number; roda: number }>;
}

function ler(c: Cena): Lido | null {
  // os andares de uma lista de saltos, e os nós que não couberam, só em fila
  if (c.pecas.some((q) => /\.p\d+$/.test(q.chave ?? ''))) return null;
  const caixas = c.pecas.filter((q) => q.tipo === 'caixa' && q.papel !== 'ponteiro' && q.papel !== 'etiqueta' && q.chave);
  if (caixas.some((q) => !/^o\d+$/.test(q.chave!))) return null;
  const nos = new Map(caixas.map((q) => [q.chave!, q]));
  const [prox, ant, linhas] = [new Map<string, string>(), new Map<string, string>(), new Map<string, Peca>()];
  for (const q of c.pecas) {
    const m = q.tipo === 'linha' ? /^(o\d+)([<>])(o\d+)$/.exec(q.chave ?? '') : null;
    if (!m) continue;
    linhas.set(q.chave!, q);
    if (m[2] === '>') prox.set(m[1], m[3]);
    else ant.set(m[3], m[1]);
  }
  const ordem = [...nos.values()].sort((a, b) => a.y! - b.y! || a.x! - b.x!).map((q) => q.chave!);
  return { nos, ordem, prox, ant, linhas };
}

/** As voltas fechadas, cada uma a partir do nó mais à esquerda na fila. */
function voltasDe(l: Lido): string[][] {
  const vs: string[][] = [];
  const postos = new Set<string>();
  for (const n of l.ordem) {
    const daqui: string[] = [];
    for (let x: string | undefined = n; x && !postos.has(x); x = l.prox.get(x)) {
      if (!daqui.includes(x)) {
        daqui.push(x);
        continue;
      }
      const volta = daqui.slice(daqui.indexOf(x));
      const k = volta.indexOf(l.ordem.find((y) => volta.includes(y))!);
      vs.push([...volta.slice(k), ...volta.slice(0, k)]);
      break;
    }
    daqui.forEach((x) => postos.add(x));
  }
  return vs;
}

/** O que vai em volta de cada roda neste passo. Uma que se abre no meio de uma troca continua roda. */
function emVolta(l: Lido, antes: Estado): Volta[] {
  const vs: Volta[] = voltasDe(l).map((nos) => ({ nos, fecha: true }));
  const postos = new Set(vs.flatMap((v) => v.nos));
  const chegam = new Set(l.prox.values());
  const filas = l.ordem.filter((n) => !postos.has(n) && !chegam.has(n)).map((n) => {
    const f: string[] = [];
    for (let x: string | undefined = n; x && !postos.has(x) && !f.includes(x); x = l.prox.get(x)) f.push(x);
    return f;
  });
  for (const f of filas.sort((a, b) => b.length - a.length)) {
    const deAntes = f.filter((n) => antes.onde.has(n)).length;
    // a cauda de quem já está numa roda não é outra roda, a não ser enquanto uma se parte em duas
    if (l.prox.has(f[f.length - 1]) && deAntes < 2) continue;
    if (deAntes >= 2 || (!vs.length && (f.length > 1 || filas.length === 1 || deAntes))) vs.push({ nos: f, fecha: false });
  }
  return vs;
}

/** Em voltas: a distância entre dois ângulos, pelo lado mais curto. */
const longe = (a: number, b: number) => Math.abs(((a - b + 1.5) % 1) - 0.5);

/** Os ângulos de cada nó, com quem já estava o mais perto possível de onde estava. */
function porNaRoda(vs: Volta[], antes: Estado): Estado {
  const onde: Estado['onde'] = new Map();
  const ocupadas = new Set<number>();
  // cada roda continua no lugar em que estava a maioria dos nós dela
  const daRoda = vs.map((v) => {
    const votos = [0, 0];
    for (const n of v.nos) if (antes.onde.has(n)) votos[antes.onde.get(n)!.roda]++;
    return { v, votos };
  });
  for (const { v, votos } of daRoda.sort((a, b) => Math.max(...b.votos) - Math.max(...a.votos)).slice(0, 2)) {
    let roda = votos[1] > votos[0] ? 1 : 0;
    if (ocupadas.has(roda)) roda = 1 - roda;
    ocupadas.add(roda);
    const n = v.nos.length;
    const custo = (o: number) => v.nos.reduce((s, k, i) => {
      const a = antes.onde.get(k);
      return s + (a?.roda === roda ? longe((i + o) / n, a.t) : 0);
    }, 0);
    let melhor = 0;
    for (let o = 1; o < n; o++) if (custo(o) < custo(melhor) - 1e-6) melhor = o;
    v.nos.forEach((k, i) => onde.set(k, { t: ((i + melhor) % n) / n, roda }));
  }
  return { onde };
}

interface Medida {
  rx: number;
  ry: number;
  /** A maior largura e a altura de um nó. */
  w: number;
  h: number;
  deLado: boolean;
}
const noArco = (m: Medida, t: number, dentro = 0): Ponto => [(m.rx - dentro) * Math.sin(2 * Math.PI * t), -(m.ry - dentro) * Math.cos(2 * Math.PI * t)];
export interface Caixa {
  x: number;
  y: number;
  w: number;
  h: number;
}
const cobre = (c: Caixa, [x, y]: Ponto, folga = 3) => Math.abs(x - c.x) < c.w / 2 + folga && Math.abs(y - c.y) < c.h / 2 + folga;

/** Os pontos de um caminho, só com o trecho fora das duas caixas. */
export function aparar(f: (k: number) => Ponto, a: Caixa, b: Caixa, quantos = PONTOS): Ponto[] {
  let [de, ate] = [0, 1];
  while (de < 0.45 && cobre(a, f(de))) de += 0.01;
  while (ate > 0.55 && cobre(b, f(ate))) ate -= 0.01;
  return Array.from({ length: quantos }, (_, i) => f(de + ((ate - de) * i) / (quantos - 1)));
}

/** De uma caixa a outra, desviando das que estão no caminho. */
function rota(a: Caixa, b: Caixa, outras: Caixa[]): Ponto[] {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const d = Math.hypot(dx, dy) || 1;
  let pontos: Ponto[] = [];
  for (const curva of [0, 40, -40, 80, -80, 130, -130]) {
    const [cx, cy] = [(a.x + b.x) / 2 - (dy / d) * curva * 2, (a.y + b.y) / 2 + (dx / d) * curva * 2];
    const f = (k: number): Ponto => [(1 - k) ** 2 * a.x + 2 * k * (1 - k) * cx + k * k * b.x, (1 - k) ** 2 * a.y + 2 * k * (1 - k) * cy + k * k * b.y];
    const p = aparar(f, a, b);
    if (!curva) pontos = p;
    if (!outras.some((o) => p.some((q) => cobre(o, q, 5)))) return p;
  }
  return pontos;
}

/** O laço de um nó que aponta para si mesmo: sai de um lado e volta por baixo. */
export function laco(c: Caixa, lado: 1 | -1): Ponto[] {
  const [p0, p1, p2, p3]: Ponto[] = [[c.w / 2 + 3, 0], [c.w / 2 + 40, 4], [c.w / 5 + 14, c.h / 2 + 42], [c.w / 5, c.h / 2 + 4]];
  return Array.from({ length: PONTOS }, (_, i) => {
    const k = i / (PONTOS - 1);
    const em = (e: 0 | 1) => (1 - k) ** 3 * p0[e] + 3 * k * (1 - k) ** 2 * p1[e] + 3 * k * k * (1 - k) * p2[e] + k ** 3 * p3[e];
    return [c.x + lado * em(0), c.y + em(1)];
  });
}

/** Desenha um passo, com o centro da primeira roda em (0, 0). */
function desenhar(d: Desenho, l: Lido, vs: Volta[], e: Estado, ms: Medida[], jaForam: Set<string>): Peca[] {
  const caixas = new Map<string, Caixa>();
  const m = ms[0];
  const [mx, my] = [ms[0].rx + ms[1].rx, ms[0].ry + ms[1].ry];
  const centro = (roda: number): Ponto => (m.deLado ? [roda * (mx + m.w + 90), 0] : [0, roda * (my + m.h + 100)]);
  const caber = (k: string, [x, y]: Ponto) => caixas.set(k, { x, y, w: l.nos.get(k)!.largura!, h: m.h });
  for (const [k, { t, roda }] of e.onde) {
    if (!l.nos.has(k)) continue;
    const [[cx, cy], [x, y]] = [centro(roda), noArco(ms[roda], t)];
    caber(k, [cx + x, cy + y]);
  }
  // quem está fora da roda fica do lado dela (na tela em pé, embaixo), perto de quem ele aponta
  const fora = l.ordem.filter((k) => !e.onde.has(k));
  const usadas = new Set([...e.onde.values()].map((o) => o.roda)).size;
  const ultima = ms[Math.max(0, usadas - 1)];
  const [fx, fy] = centro(Math.max(0, usadas - 1));
  fora.forEach((k, i) => {
    if (m.deLado) {
      const alvo = caixas.get(l.prox.get(k) ?? '');
      let y = alvo ? Math.max(-ultima.ry, Math.min(ultima.ry, alvo.y)) : (i - (fora.length - 1) / 2) * (m.h + 40);
      const x = fx + ultima.rx + m.w + 70;
      while ([...caixas.values()].some((c) => Math.abs(c.x - x) < m.w && Math.abs(c.y - y) < m.h + 30)) y += 12;
      caber(k, [x, y]);
    } else {
      // de quem ele aponta para o lado de fora, para a seta não cortar a roda
      const alvo = caixas.get(l.prox.get(k) ?? '');
      // quem ainda vai entrar espera embaixo: só quem já esteve nela sobe para o lado do alvo
      const emCima = !!alvo && jaForam.has(k) && usadas < 2 && alvo.y < fy - ultima.ry * 0.45;
      let x = !alvo ? (i - (fora.length - 1) / 2) * (m.w + 24) : emCima ? alvo.x + Math.min(m.w + 40, Math.max(ultima.rx, 90)) : alvo.x;
      const y = emCima ? fy - ultima.ry - m.h - 46 : fy + ultima.ry + m.h + 58;
      const lado = x > 0 ? -1 : 1;
      while ([...caixas.values()].some((c) => Math.abs(c.x - x) < (c.w + l.nos.get(k)!.largura!) / 2 + 16 && Math.abs(c.y - y) < m.h + 20)) x += 12 * lado;
      caber(k, [x, y]);
    }
  });

  const pecas: Peca[] = [];
  const outras = (a: string, b: string) => [...caixas].flatMap(([k, c]) => (k === a || k === b ? [] : [c]));
  const ligar = (a: string, b: string, volta: boolean): Ponto[] => {
    const [ca, cb] = [caixas.get(a)!, caixas.get(b)!];
    if (a === b) return laco(ca, volta ? -1 : 1);
    const [oa, ob] = [e.onde.get(a), e.onde.get(b)];
    const v = oa && ob && oa.roda === ob.roda ? vs.find((x) => x.nos.includes(a)) : undefined;
    const n = v?.nos.length ?? 0;
    const passo = v ? (volta ? v.nos[(v.nos.indexOf(b) + 1) % n] === a : v.nos[(v.nos.indexOf(a) + 1) % n] === b) : false;
    if (!v || !passo) return rota(ca, cb, outras(a, b));
    // de um vizinho ao outro, em volta; o caminho de volta corre por dentro
    const [cx, cy] = centro(oa!.roda);
    const dentro = l.ant.size ? (volta ? 5 : -5) : 0;
    const f = (k: number): Ponto => {
      const [x, y] = noArco(ms[oa!.roda], oa!.t + ((volta ? -1 : 1) * k) / n, dentro);
      return [cx + x, cy + y];
    };
    return aparar(f, ca, cb);
  };
  for (const [k, q] of l.linhas) {
    const [, x, s, y] = /^(o\d+)([<>])(o\d+)$/.exec(k)!;
    if (!caixas.has(x) || !caixas.has(y)) continue;
    pecas.push({ ...q, pontos: s === '>' ? ligar(x, y, false) : ligar(y, x, true) });
  }
  for (const [k, q] of l.nos) {
    const c = caixas.get(k)!;
    pecas.push({ ...q, x: c.x - c.w / 2, y: c.y - c.h / 2 });
  }
  // o nulo de quem não aponta para ninguém, do lado de fora
  const lado = (k: string): 'cima' | 'baixo' | 'direita' | 'esquerda' => {
    const o = e.onde.get(k);
    if (!o) return m.deLado ? 'direita' : 'baixo';
    const [x, y] = noArco(ms[o.roda], o.t);
    const { ry } = ms[o.roda];
    return y < -ry * 0.45 ? 'cima' : y > ry * 0.45 ? 'baixo' : x > 0 ? 'direita' : 'esquerda';
  };
  const dupla = d.forma === 'lista_dupla';
  for (const [k, c] of caixas) {
    const nulos: [boolean, string][] = [...(l.prox.has(k) ? [] : [[false, `${k}.nulo`] as [boolean, string]]), ...(dupla && !l.ant.has(k) ? [[true, `${k}.antes`] as [boolean, string]] : [])];
    for (const [antes, chave] of nulos) {
      // do lado de onde a seta sairia, se não houver outro nó ali
      const tapado = (s: number) => outras(k, k).some((o) => cobre(o, [c.x + s * (c.w / 2 + 28), c.y], 24));
      const s = antes ? -1 : !dupla && tapado(1) && !tapado(-1) ? -1 : 1;
      if (tapado(s)) {
        // entre dois nós, para cima, onde não fica nome nenhum da fila de baixo
        const y = c.y - c.h / 2 - 3;
        pecas.push({ tipo: 'linha', chave: `${chave}.l`, pontos: [[c.x, y], [c.x, y - 12]], seta: true } as Peca);
        pecas.push({ tipo: 'texto', chave, x: c.x, y: y - 17, texto: 'nulo', ancora: 'middle', pequeno: true } as Peca);
        continue;
      }
      const x = c.x + (s * c.w) / 2 + s * 3;
      pecas.push({ tipo: 'linha', chave: `${chave}.l`, pontos: [[x, c.y], [x + s * 16, c.y]], seta: true } as Peca);
      pecas.push({ tipo: 'texto', chave, x: x + s * 20, y: c.y + 4, texto: 'nulo', ancora: s < 0 ? 'end' : 'start', pequeno: true } as Peca);
    }
  }
  const nomes = new Map<string, string[]>();
  for (const [nome, chave] of d.apontam ?? []) nomes.set(chave, [...(nomes.get(chave) ?? []), nome]);
  for (const [k, quais] of nomes) {
    const c = caixas.get(k);
    if (!c) continue;
    const onde = lado(k);
    // embaixo da roda, as setas saem por cima
    const embaixo = !m.deLado && !e.onde.has(k) ? (l.prox.get(k) === k || l.ant.get(k) === k ? 34 : 20) : 0;
    const semSeta = l.prox.has(k) && (!dupla || l.ant.has(k));
    quais.forEach((nome, i) => {
      const q = d.cena!.pecas.find((p) => p.tipo === 'texto' && p.chave === `nome:${nome}`);
      if (!q) return;
      const deitado = (onde === 'direita' || onde === 'esquerda') && semSeta && e.onde.has(k);
      if (embaixo) pecas.push({ ...q, x: c.x, y: c.y + c.h / 2 + embaixo + i * 15.5, ancora: 'middle' });
      else if (deitado) {
        const s = onde === 'direita' ? 1 : -1;
        pecas.push({ ...q, x: c.x + s * (c.w / 2 + 12), y: c.y + 4 + (i - (quais.length - 1) / 2) * 15.5, ancora: s > 0 ? 'start' : 'end' });
      } else if (onde === 'baixo' && e.onde.has(k) && l.prox.get(k) !== k) pecas.push({ ...q, x: c.x, y: c.y + c.h / 2 + 20 + i * 15.5, ancora: 'middle' });
      else pecas.push({ ...q, x: c.x, y: c.y - c.h / 2 - 10 - i * 15.5, ancora: 'middle' });
    });
  }
  return pecas;
}

/** O tamanho da roda em que `n` nós de largura `w` cabem com lugar para as setas. */
function medir(n: number, w: number, h: number, deLado: boolean): Medida {
  const [ax, ay] = deLado ? [1.7, 1] : [0.82, 1];
  for (let s = 46; ; s += 4) {
    const m = { rx: s * ax, ry: s * ay, w, h, deLado };
    const ps = Array.from({ length: n }, (_, i) => noArco(m, i / n));
    if (n < 2 || s > 900 || ps.every((a, i) => ps.every((b, k) => k <= i || Math.abs(a[0] - b[0]) >= w + 26 || Math.abs(a[1] - b[1]) >= h + 20))) return m;
  }
}

export const cantos = (q: Peca): Ponto[] => {
  if (q.tipo === 'linha') return q.pontos as Ponto[];
  if (q.tipo === 'circulo') return [[q.cx! - q.r!, q.cy! - q.r!], [q.cx! + q.r!, q.cy! + q.r!]];
  if (q.tipo === 'caixa') return [[q.x!, q.y!], [q.x! + q.largura!, q.y! + q.altura!]];
  const w = (q.texto?.length ?? 0) * LETRA;
  const x = q.ancora === 'middle' ? q.x! - w / 2 : q.ancora === 'end' ? q.x! - w : q.x!;
  return [[x, q.y! - 11], [x + w, q.y! + 4]];
};

/** As listas do trecho que dão a volta viram rodas, na tela deitada e na tela em pé. */
export function emRodas(passos: Passo[]): void {
  const deles = new Map<number, { d: Desenho; l: Lido }[]>();
  const fica = new Set<number>();
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!/^lista(_dupla)?$/.test(d.forma) || !d.cena || fica.has(d.id)) continue;
      const l = ler(d.cena);
      // vazia, ela não diz nada
      if (l && !l.nos.size && !d.cena.pecas.some((q) => q.tipo === 'caixa')) continue;
      if (!l || l.nos.size > NA_RODA) {
        fica.add(d.id);
        continue;
      }
      deles.set(d.id, [...(deles.get(d.id) ?? [])]);
      deles.get(d.id)!.push({ d, l });
    }
  for (const [id, xs] of deles) {
    if (fica.has(id)) continue;
    // uma roda de verdade: quase sempre que há volta, ninguém fica numa cauda antes dela
    let [comVolta, inteiras] = [0, 0];
    for (const { l } of xs) {
      const vs = voltasDe(l);
      if (!vs.length) continue;
      const nelas = new Set(vs.flat());
      comVolta++;
      if (l.nos.size - nelas.size <= 1) inteiras++;
    }
    if (!comVolta || inteiras < comVolta * 0.6) continue;
    const w = Math.max(...xs.flatMap(({ l }) => [...l.nos.values()].map((q) => q.largura!)));
    const h = [...xs[0].l.nos.values()][0].altura!;
    let e: Estado = { onde: new Map() };
    let antes = new Set<string>();
    const quadros = xs.map(({ d, l }) => {
      const vs = emVolta(l, e);
      const jaForam = [...e.onde.keys()].every((k) => antes.has(k)) ? antes : new Set([...antes, ...e.onde.keys()]);
      antes = jaForam;
      e = porNaRoda(vs, e);
      return { d, l, vs, e, jaForam };
    });
    // cada roda tem o tamanho que ela pede no trecho
    const cabem = [1, 1];
    for (const q of quadros) for (const v of q.vs) {
      const roda = q.e.onde.get(v.nos[0])?.roda ?? 0;
      cabem[roda] = Math.max(cabem[roda], v.nos.length);
    }
    for (const deLado of [true, false]) {
      const ms = cabem.map((n) => medir(n, w, h, deLado));
      const feitos = quadros.map((q) => desenhar(q.d, q.l, q.vs, q.e, ms, q.jaForam));
      const ps = feitos.flatMap((f) => f.flatMap(cantos));
      const borda = (i: 0 | 1, f: (a: number, b: number) => number) => ps.reduce((s, p) => f(s, p[i]), i === 0 ? ps[0][0] : ps[0][1]);
      const [x0, y0] = [borda(0, Math.min) - 10, borda(1, Math.min) - 8];
      const [largura, altura] = [borda(0, Math.max) + 10 - x0, borda(1, Math.max) + 12 - y0];
      feitos.forEach((f, i) => {
        const pecas = f.map((q): Peca => (q.tipo === 'linha' ? { ...q, pontos: q.pontos!.map(([a, b]): Ponto => [a - x0, b - y0]) } : { ...q, x: q.x! - x0, y: q.y! - y0 }));
        const { d } = quadros[i];
        if (deLado) d.roda = { deitada: { ...d.cena!, largura, altura, pecas }, emPe: null! };
        else d.roda!.emPe = { ...d.cena!, largura, altura, pecas };
      });
    }
    for (const { d } of quadros) {
      d.inteiro ??= { ...d };
      d.cena = d.roda!.deitada;
    }
  }
}
