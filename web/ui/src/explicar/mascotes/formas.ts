// O desenho dos dez mascotes: um contorno de 240 pontos, uma cor e dois olhos brancos.
export const PONTOS = 240;
export type Ponto = [number, number];
/**
 * Um olho é um traço de ponta redonda, em ângulo sobre a bola: meio (x, y), comprimento, grossura, ângulo e curva.
 * As pálpebras cobrem uma parte dele, de 0 a 1: a de baixo sobe quando ele ri, e a de cima desce, inclinada ou não.
 */
export interface Olho { x: number; y: number; c: number; g: number; a: number; k: number; baixo: number; cima: number; cai: number }
export interface Ficha {
  cor: string;
  tinta: [number, number, number];
  pontos: Ponto[];
  olhos: [Olho, Olho];
  /** A bola invisível em que os olhos andam: centro e raios. */
  bola: [number, number, number, number];
  /** Até onde os olhos vão sem sair do corpo: lados, cima e baixo. */
  alcance: [number, number, number];
  /** Para onde olha quando está parado. */
  mira: [number, number];
  chao: number;
  alto: number;
  largo: number;
  /** Onde encosta no chão: meio e metade da largura. */
  pe: [number, number];
  /** Pressa, molejo e altura do pulo: o temperamento de cada um. */
  pressa: number;
  molejo: number;
  salto: number;
  /** Corpos que se separam: cada pedaço anda com a parte de mesmo número. */
  pedacos?: Ponto[][];
}

const PI = Math.PI, TAU = PI * 2;
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const entre = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));

/** Reparte o contorno em pontos iguais, no sentido do relógio, a partir do mais alto. */
function repartir(ps: Ponto[]): Ponto[] {
  let area = 0;
  for (let i = 0; i < ps.length; i++) {
    const [a, b] = ps[i], [c, d] = ps[(i + 1) % ps.length];
    area += a * d - c * b;
  }
  if (area > 0) ps = ps.slice().reverse();
  const m = ps.reduce((s, p) => s + p[0], 0) / ps.length;
  const altura = (p: Ponto) => p[1] - Math.abs(p[0] - m) * 0.25;
  let k = 0;
  ps.forEach((p, i) => { if (altura(p) > altura(ps[k])) k = i; });
  ps = [...ps.slice(k), ...ps.slice(0, k)];
  ps.push(ps[0]);
  const ac = [0];
  for (let i = 1; i < ps.length; i++) ac.push(ac[i - 1] + Math.hypot(ps[i][0] - ps[i - 1][0], ps[i][1] - ps[i - 1][1]));
  const out: Ponto[] = [];
  for (let i = 0, j = 0; i < PONTOS; i++) {
    const q = (ac[ac.length - 1] * i) / PONTOS;
    while (ac[j + 1] < q) j++;
    const t = (q - ac[j]) / (ac[j + 1] - ac[j] || 1);
    out.push([mix(ps[j][0], ps[j + 1][0], t), mix(ps[j][1], ps[j + 1][1], t)]);
  }
  return out;
}

/** Polígono de cantos arredondados. Cada vértice: x, y, raio. */
function canto(vs: [number, number, number][]): Ponto[] {
  const ps: Ponto[] = [], n = vs.length;
  for (let i = 0; i < n; i++) {
    const [x, y, r] = vs[i], [ax, ay] = vs[(i + n - 1) % n], [bx, by] = vs[(i + 1) % n];
    const la = Math.hypot(ax - x, ay - y), lb = Math.hypot(bx - x, by - y);
    const ux = (ax - x) / la, uy = (ay - y) / la, wx = (bx - x) / lb, wy = (by - y) / lb;
    const meio = Math.acos(entre(ux * wx + uy * wy, -1, 1)) / 2;
    const d = Math.min(r / Math.tan(meio), la * 0.5, lb * 0.5), rr = d * Math.tan(meio), h = rr / Math.sin(meio);
    const mx = ux + wx, my = uy + wy, ml = Math.hypot(mx, my) || 1, cx = x + (mx / ml) * h, cy = y + (my / ml) * h;
    const a = Math.atan2(y + uy * d - cy, x + ux * d - cx);
    let b = Math.atan2(y + wy * d - cy, x + wx * d - cx);
    while (b - a > Math.PI) b -= TAU;
    while (b - a < -Math.PI) b += TAU;
    for (let q = 0; q <= 18; q++) { const t = mix(a, b, q / 18); ps.push([cx + Math.cos(t) * rr, cy + Math.sin(t) * rr]); }
  }
  return repartir(ps);
}

/** Curvas de Bézier seguidas, do jeito de um caminho de SVG: começo e, depois, dois controles e um fim por curva. */
function curvas(de: Ponto, cs: [Ponto, Ponto, Ponto][]): Ponto[] {
  const ps: Ponto[] = [];
  for (const [a, b, c] of cs) {
    for (let i = 0; i < 60; i++) {
      const t = i / 60, u = 1 - t, f = (q: 0 | 1) => u * u * u * de[q] + 3 * u * u * t * a[q] + 3 * u * t * t * b[q] + t * t * t * c[q];
      ps.push([f(0), -f(1)]);
    }
    de = c;
  }
  return repartir(ps);
}

/** Um disco da pilha visto de lado: um traço grosso de ponta redonda. */
const disco = (y: number, x: number, w: number, r: number): Ponto[] => {
  const ps: Ponto[] = [];
  for (const l of [1, -1]) for (let i = 0; i <= 24; i++) { const a = (l * PI) / 2 - (i / 24) * PI; ps.push([x + l * (w - r) + Math.cos(a) * r, y + Math.sin(a) * r]); }
  return ps;
};
const DISCOS: [number, number, number][] = [[-0.6, -0.03, 0.92], [0.02, 0.05, 1.02], [0.62, -0.05, 0.86]];

const FORMAS = {
  // uma vírgula
  broto: () => curvas([0.08, -0.92], [[[0.62, -0.92], [0.98, -0.55], [0.98, -0.03]], [[0.98, 0.62], [0.5, 1.02], [-0.38, 1.06]], [[-0.62, 1.07], [-0.68, 0.82], [-0.48, 0.7]], [[-0.36, 0.63], [-0.3, 0.56], [-0.28, 0.49]], [[-0.66, 0.4], [-0.86, 0.16], [-0.86, -0.12]], [[-0.86, -0.58], [-0.46, -0.92], [0.08, -0.92]]]),
  // um balão de fala
  balao: () => canto([[-1, 0.86, 0.5], [1, 0.86, 0.5], [1, -0.6, 0.5], [-0.12, -0.6, 0.2], [-0.72, -1.06, 0.13], [-0.62, -0.6, 0.12], [-1, -0.6, 0.46]]),
  // um asterisco de cinco braços
  astro: () => {
    const vs: [number, number, number][] = [], w = 0.36, L = 1.06;
    for (let i = 0; i < 5; i++) {
      const a = Math.PI / 2 - (i * TAU) / 5, c = Math.cos(a), s = Math.sin(a), b = a - TAU / 10, r = w / Math.sin(TAU / 10);
      vs.push([c * L - s * w, s * L + c * w, 0.3], [c * L + s * w, s * L - c * w, 0.3], [Math.cos(b) * r, Math.sin(b) * r, 0.12]);
    }
    return canto(vs);
  },
  // o ponteiro do mouse
  seta: () => canto([[-1.02, 1.12, 0.34], [1.24, 0.1, 0.36], [0.3, -0.24, 0.26], [-0.38, -1.16, 0.36]]),
  // o zero, que também vira um
  zero: () => canto([[-0.7, 1.08, 0.68], [0.7, 1.08, 0.68], [0.7, -1.0, 0.68], [-0.7, -1.0, 0.68]]),
  // três discos empilhados
  pilha: () => {
    const ds = [[0.62, -0.05, 0.86], [0.02, 0.05, 1.02], [-0.6, -0.03, 0.92]], r = 0.36, ps: Ponto[] = [];
    const arco = (y: number, i: number, cima: boolean) => mix(1, -1, i / 40) * ((cima ? i < 20 : i > 20) && Math.abs(y) > 0.5 ? Math.PI / 2 : 1.03);
    for (const [y, x, w] of ds) for (let i = 0; i <= 40; i++) { const a = arco(y, i, y > 0); ps.push([x + w - r + Math.cos(a) * r, y + Math.sin(a) * r]); }
    for (const [y, x, w] of ds.reverse()) for (let i = 0; i <= 40; i++) { const a = arco(y, i, y < 0); ps.push([x - w + r - Math.cos(a) * r, y - Math.sin(a) * r]); }
    return repartir(ps);
  },
  // o sinal de soma
  mais: () => canto([[-0.46, 1, 0.34], [0.46, 1, 0.34], [0.46, 0.46, 0.2], [1, 0.46, 0.34], [1, -0.46, 0.34], [0.46, -0.46, 0.2], [0.46, -1, 0.34], [-0.46, -1, 0.34], [-0.46, -0.46, 0.2], [-1, -0.46, 0.34], [-1, 0.46, 0.34], [-0.46, 0.46, 0.2]]),
  // o recuo de um bloco de código
  degrau: () => canto([[-1, 0.86, 0.36], [0.42, 0.86, 0.36], [0.42, 0.1, 0.18], [1, 0.1, 0.36], [1, -0.84, 0.36], [-0.44, -0.84, 0.36], [-0.44, -0.12, 0.18], [-1, -0.12, 0.36]]),
  // a porta lógica E, em pé
  gomo: () => {
    const ps: Ponto[] = [];
    for (let i = 0; i <= 200; i++) { const a = Math.PI * (1 - i / 200); ps.push([Math.cos(a) * 1.04, -0.12 + Math.sin(a) * 0.9]); }
    for (let i = 1; i < 40; i++) { const a = -(i / 40) * (Math.PI / 2); ps.push([0.66 + Math.cos(a) * 0.38, -0.12 + Math.sin(a) * 0.42]); }
    for (let i = 0; i < 40; i++) { const a = -Math.PI / 2 - (i / 40) * (Math.PI / 2); ps.push([-0.66 + Math.cos(a) * 0.38, -0.12 + Math.sin(a) * 0.42]); }
    return repartir(ps);
  },
  // uma pasta de arquivos
  pasta: () => canto([[-1.02, 0.82, 0.24], [-0.2, 0.82, 0.2], [0.02, 0.56, 0.16], [1.02, 0.56, 0.3], [1.02, -0.8, 0.34], [-1.02, -0.8, 0.34]]),
};
export type Quem = keyof typeof FORMAS;

type Cru = { cor: string; olhos: number[][]; bola: Ficha['bola']; mira: Ficha['mira']; alcance: Ficha['alcance']; pressa: number; molejo: number; salto: number };
const CRU: Record<Quem, Cru> = {
  broto: { cor: '#1f9e66', olhos: [[-0.27, 0, 0.1, 0.3, 90, 0], [0.27, 0, 0.1, 0.3, 90, 0]], bola: [0.07, -0.02, 0.86, 0.82], mira: [0.56, 0.3], alcance: [1, 1, 0.45], pressa: 1.05, molejo: 1, salto: 1 },
  balao: { cor: '#ff6a13', olhos: [[-0.26, 0, 0.36, 0.17, 90, 0.13], [0.26, 0, 0.36, 0.17, 90, -0.13]], bola: [0, 0.13, 1, 0.74], mira: [-0.5, 0.12], alcance: [0.95, 0.9, 0.7], pressa: 0.82, molejo: 0.85, salto: 0.95 },
  astro: { cor: '#ee3a34', olhos: [[-0.28, 0.05, 0.42, 0.25, 90, 0], [0.29, -0.06, 0.2, 0.25, 90, 0]], bola: [0, 0.04, 0.68, 0.66], mira: [-0.24, 0.16], alcance: [0.72, 0.8, 0.8], pressa: 1.12, molejo: 0.95, salto: 1.1 },
  seta: { cor: '#7446f5', olhos: [[-0.22, 0, 0.3, 0.18, 52, 0], [0.24, 0, 0.3, 0.18, 52, 0]], bola: [-0.1, 0.2, 0.74, 0.66], mira: [0.16, 0.12], alcance: [0.42, 0.3, 0.6], pressa: 1.3, molejo: 1.1, salto: 1.05 },
  zero: { cor: '#98245c', olhos: [[-0.31, 0, 0, 0.38, 0, 0], [0.31, 0, 0, 0.38, 0, 0]], bola: [0, 0.3, 0.7, 0.72], mira: [-0.42, 0.2], alcance: [0.95, 1, 1], pressa: 0.95, molejo: 1.35, salto: 0.8 },
  pilha: { cor: '#f5ae00', olhos: [[-0.33, 0, 0.26, 0.18, 0, 0], [0.33, 0, 0.26, 0.18, 0, 0]], bola: [0.02, 0.02, 0.86, 0.86], mira: [0.44, 0.04], alcance: [0.7, 0.28, 0.4], pressa: 0.85, molejo: 0.9, salto: 0.75 },
  mais: { cor: '#2a5fff', olhos: [[-0.28, 0, 0, 0.4, 0, 0], [0.33, 0, 0.24, 0.18, 0, 0]], bola: [0, 0, 0.86, 0.86], mira: [0.4, 0.14], alcance: [0.8, 0.75, 0.55], pressa: 1.1, molejo: 1.2, salto: 0.95 },
  degrau: { cor: '#0d8c99', olhos: [[-0.36, 0.13, 0.36, 0.27, 90, 0], [0.36, -0.13, 0.36, 0.27, 90, 0]], bola: [-0.3, 0.38, 0.66, 0.5], mira: [0.2, 0.06], alcance: [0.8, 0.8, 0.8], pressa: 0.9, molejo: 1.1, salto: 0.85 },
  gomo: { cor: '#fb4f9b', olhos: [[-0.32, 0, 0.32, 0.16, 0, -0.12], [0.32, 0, 0.32, 0.16, 0, -0.12]], bola: [0, 0, 0.96, 0.74], mira: [-0.5, 0.2], alcance: [0.9, 0.85, 0.3], pressa: 0.95, molejo: 0.6, salto: 1.3 },
  pasta: { cor: '#139ff0', olhos: [[-0.38, 0, 0.26, 0.22, 90, 0], [0.38, 0, 0.26, 0.22, 90, 0]], bola: [0, -0.12, 0.98, 0.66], mira: [0.4, 0.12], alcance: [0.95, 0.8, 0.7], pressa: 0.88, molejo: 1.15, salto: 0.8 },
};
export const QUEM = Object.keys(CRU) as Quem[];

const prontas = new Map<Quem, Ficha>();
/** Uma forma de fora da turma, para a página que transforma um símbolo num mascote. */
export const porForma = (nome: string, f: Ficha) => void prontas.set(nome as Quem, f);
/** A ficha de um mascote. O contorno é calculado uma vez, na primeira vez em que ele aparece. */
export function fichaDe(q: Quem): Ficha {
  let f = prontas.get(q);
  if (!f) {
    const cru = CRU[q], pontos = FORMAS[q]();
    const chao = Math.min(...pontos.map((p) => p[1]));
    const xs = pontos.filter((p) => p[1] < chao + 0.3).map((p) => p[0]), [a, b] = [Math.min(...xs), Math.max(...xs)];
    f = {
      ...cru, pontos, chao, alto: Math.max(...pontos.map((p) => p[1])), largo: Math.max(...pontos.map((p) => Math.abs(p[0]))), pe: [(a + b) / 2, (b - a) / 2],
      tinta: [1, 3, 5].map((i) => parseInt(cru.cor.slice(i, i + 2), 16)) as Ficha['tinta'],
      olhos: cru.olhos.map(([x, y, c, g, a2, k]) => ({ x, y, c, g, a: a2, k, baixo: 0, cima: 0, cai: 0 })) as Ficha['olhos'],
    };
    if (q === 'pilha') f.pedacos = DISCOS.map(([y, x, w]) => disco(y, x, w, 0.36));
    prontas.set(q, f);
  }
  return f;
}
