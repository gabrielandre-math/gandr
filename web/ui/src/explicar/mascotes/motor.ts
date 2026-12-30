// Desenha e anima os mascotes num canvas 2D, sem imagem e sem biblioteca. Os
// olhos andam sobre uma bola invisível dentro do corpo: quando ela gira, eles
// encurvam e afinam perto da borda, e o mascote olha para aquele lado.
// Só anima o que está na tela, com a página à vista, e dormindo desenha menos.
import { fichaDe, PONTOS, type Ficha, type Olho, type Ponto, type Quem } from './formas';
import { ACOES, FICA, PASSO_DURA, passadaDe, trajeto, voltaDe, type Acao, type OpcoesDaAcao } from './acoes';
import { ATOS } from './atos';
import { ATUA, DURA_MANIA, DURACAO, ehGesto, encenar, NEUTRA, proprio, VOLTA, type Bolinha, type Expressao, type Gesto, type Humor, type Instante, type Mania, type Pose, type Solta } from './jeitos';
import { dobra, PARTES, pesosDe } from './partes';

const TAU = Math.PI * 2;
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const entre = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));
/** O maior dos dois, com o encontro arredondado. */
const maior = (a: number, b: number, r: number) => { const h = Math.max(r - Math.abs(a - b), 0) / r; return Math.max(a, b) + h * h * r * 0.25; };
/** Força e freio da mola de cada parte da pose. */
const MOLAS: Record<keyof Pose, [number, number]> = { x: [190, 19], y: [1500, 66], amassa: [460, 15], gira: [210, 15], vira: [260, 25], sobe: [260, 25], fecha: [1500, 64], abre: [620, 27], murcha: [90, 14], proprio: [230, 14], giro: [250, 27], curva: [230, 14], rola: [260, 24], roda: [260, 26], bola: [300, 26], chapa: [300, 22], rumo: [240, 28], papel: [260, 24], papelGira: [260, 24], papelX: [260, 24], fundo: [260, 28], barra: [260, 28], pecas: [260, 28], nivel: [260, 24] };
const CAMPOS = Object.keys(NEUTRA) as (keyof Pose)[];
const DO_OLHO = ['x', 'y', 'c', 'g', 'a', 'k', 'baixo', 'cima', 'cai'] as const;
/** Quanto dois braços vizinhos podem se aproximar. */
const VAO: Partial<Record<Quem, number>> = { astro: 0.26, mais: 0.42 };
/** O espaço que sobra entre o olho e a borda do corpo, e entre uma bolinha e o corpo. */
const MARGEM = 0.085, SOLTA = 0.07;
const SONO = 45; // segundos quieto até dormir

const dentro = (x: number, y: number, c: Ponto[]) => { let r = false; for (let i = 0, j = c.length - 1; i < c.length; j = i++) if (c[i][1] > y !== c[j][1] > y && x < ((c[j][0] - c[i][0]) * (y - c[i][1])) / (c[j][1] - c[i][1]) + c[i][0]) r = !r; return r; };
const perto = (x: number, y: number, c: Ponto[]) => { let d = Infinity; for (const q of c) d = Math.min(d, (q[0] - x) ** 2 + (q[1] - y) ** 2); return Math.sqrt(d); };
/** Quanto o olho precisa andar para ficar a `m` da borda. */
const paraDentro = (o: Ponto[], c: Ponto[], m: number, rx: number, ry: number): Ponto => {
  let pior = 0, dx = 0, dy = 0;
  for (let i = 0; i < o.length; i += 3) {
    const x = o[i][0] + rx, y = o[i][1] + ry;
    let d = Infinity, qx = 0, qy = 0;
    for (let j = 0; j < c.length; j += 2) { const u = x - c[j][0], w = y - c[j][1], n = u * u + w * w; if (n < d) { d = n; qx = u; qy = w; } }
    d = Math.sqrt(d) || 0.01;
    const s = dentro(x, y, c) ? 1 : -1, falta = m - s * d;
    if (falta > pior) { pior = falta; dx = ((s * qx) / d) * falta; dy = ((s * qy) / d) * falta; }
  }
  return [dx, dy];
};

/** O corpo gira e o rosto continua de pé, com um olho ao lado do outro. */
const nivela = (o: Olho, a: number): Olho => { const w = Math.cos(a), q = Math.sin(a); return { ...o, x: o.x * w + o.y * q, y: -o.x * q + o.y * w, a: o.a - (a * 180) / Math.PI }; };
/** O corpo visto de lado: em cada altura, a mesma largura de antes, com o meio no lugar. */
const deLado = (c: Ponto[], quem: Quem): Ponto[] => {
  const N = 40, e = new Array<number>(N + 1).fill(Infinity), d = new Array<number>(N + 1).fill(-Infinity); let y0 = Infinity, y1 = -Infinity;
  for (const [, y] of c) { if (y < y0) y0 = y; if (y > y1) y1 = y; }
  const h = (y1 - y0) / N || 1;
  c.forEach(([ax, ay], i) => {
    const [bx, by] = c[(i + 1) % c.length], a = (ay - y0) / h, b = (by - y0) / h;
    for (let j = Math.ceil(Math.min(a, b)); j <= Math.max(a, b); j++) { const x = b === a ? ax : ax + ((bx - ax) * (j - a)) / (b - a); if (x < e[j]) e[j] = x; if (x > d[j]) d[j] = x; }
  });
  let m = e.map((x, j) => (d[j] > x ? (d[j] - x) / 2 : 0));
  for (let vez = 0; vez < 2; vez++) m = m.map((x, j) => (j > 3 && j < N - 3 ? (m[j - 1] + 2 * x + m[j + 1]) / 4 : x));
  if (quem === 'broto') { // a ponta dele é estreita vista de frente, e abre em curva até o corpo
    m = m.map((x, j) => Math.min(x, 0.2 + 2.3 * (j / N) ** 1.8)); for (let vez = 0; vez < 14; vez++) m = m.map((x, j) => (j > 1 && j < N - 5 ? (m[j - 1] + 2 * x + m[j + 1]) / 4 : x));
  }
  if (quem === 'degrau') m = m.map((x, j) => Math.min(x, 0.42 + 0.18 * Math.sqrt(1 - (1 - Math.min(1, Math.min(j, N - j) / 7)) ** 2))); // e a escada é um bloco só, de cantos redondos
  return c.map(([x, y]) => { const q = (y - y0) / h, j = Math.min(N - 1, Math.floor(q)), meio = mix(e[j] < Infinity ? (e[j] + d[j]) / 2 : 0, e[j + 1] < Infinity ? (e[j + 1] + d[j + 1]) / 2 : 0, q - j), u = q - j, larga = j === N - 1 ? m[j] * Math.sqrt(1 - Math.min(1, u)) : j === 0 ? m[1] * Math.sqrt(Math.max(0, u)) : mix(m[j], m[j + 1], u), abre = 1.02 + 30 * entre((Math.min(q, N - q) - 2) / 3, 0, 1); return [Math.max(-larga, Math.min(larga, (x - meio) * abre)), y]; }); // longe do topo e do pé, todo ponto vai para a beira: o vão do rabo se fecha
};

/** O círculo de mesma área, ponto a ponto com o contorno: é a bola em que ele se enrola. */
const bolas = new Map<Ficha, Ponto[]>();
const bolaDe = (f: Ficha) => {
  let b = bolas.get(f);
  if (!b) {
    let area = 0;
    f.pontos.forEach(([x, y], i) => { const [u, w] = f.pontos[(i + 1) % PONTOS]; area += x * w - u * y; });
    const r = Math.sqrt(Math.abs(area) / TAU), cy = f.chao + r;
    b = f.pontos.map((_, i) => { const a = TAU / 4 - (i / PONTOS) * TAU; return [Math.cos(a) * r, cy + Math.sin(a) * r]; });
    bolas.set(f, b);
  }
  return b;
};

/** A barra em que o Degrau se encaixa no recuo, também ponto a ponto com o contorno. */
const barras = new Map<Ficha, Ponto[]>();
const barraDe = (f: Ficha) => {
  let b = barras.get(f);
  if (!b) {
    const r = 0.3, reto = 0.72, volta = 4 * reto + TAU * r, cy = f.chao + r;
    b = f.pontos.map((_, i): Ponto => {
      let d = (i / PONTOS) * volta;
      if (d < reto) return [d, cy + r];
      if ((d -= reto) < Math.PI * r) return [reto + Math.sin(d / r) * r, cy + Math.cos(d / r) * r];
      if ((d -= Math.PI * r) < 2 * reto) return [reto - d, cy - r];
      if ((d -= 2 * reto) < Math.PI * r) return [-reto - Math.sin(d / r) * r, cy - Math.cos(d / r) * r];
      return [-reto + d - Math.PI * r, cy + r];
    });
    barras.set(f, b);
  }
  return b;
};

interface Corpo { ps: Ponto[]; tinta: number[]; bola: number[]; chao: number; alto: number; largo: number; pe: number[] }
const corpoDe = (f: Ficha): Corpo => ({ ps: f.pontos, tinta: f.tinta, bola: f.bola, chao: f.chao, alto: f.alto, largo: f.largo, pe: f.pe });

const soltasDe = (q: Quem) => (PARTES[q] ?? []).map(() => ({ v: { a: 0, x: 0, y: 0 }, d: { a: 0, x: 0, y: 0 } }));

export interface Opcoes {
  quem: Quem;
  humor?: Humor;
  /** Olha para o ponteiro do mouse. */
  seguir?: boolean;
  sombra?: boolean;
  /** Espaço em volta: 1 encosta na borda; mais que isso deixa lugar para pular. */
  folga?: number;
  /** Quanto o canvas passa da caixa dele, dos lados e em cima, para o pulo e a inclinação não serem cortados. */
  sobra?: [number, number];
  /** Quanto do pulo aparece, de 0 a 1: um rosto que enche a janela quase não sai do lugar. */
  salto?: number;
  /** Cochila depois de um tempo sem nada acontecer. */
  cochila?: boolean;
  /** Depois de tantos segundos sem novidade ele para de se mexer, e volta com um gesto ou um toque. */
  descansa?: number;
  /** Fica quieto: um quadro só, sem relógio. */
  quieto?: boolean;
}

/** Até onde o olhar vai sem levar os olhos para a borda do corpo, onde eles ficariam finos demais. */
const noRosto = (x: number, y: number): [number, number] => {
  const k = Math.max(1, Math.hypot(x / 0.74, y / 0.52));
  return [x / k, y / k];
};

/** Um ponto de apoio, em pixels do canvas. */
export interface Apoios { topo: Lugar; base: Lugar; esquerda: Lugar; direita: Lugar }
interface Lugar { x: number; y: number }
interface Tarefa { nome: Acao; segundos: number; op: OpcoesDaAcao; leva?: { x: number; y: number; alto?: number }; de: Lugar | null; t: number; pronto: () => void }
const NO_LUGAR: Solta = { a: 0, x: 0, y: 0 }, DA_SOLTA: (keyof Solta)[] = ['a', 'x', 'y'];
interface Medida { ps: Ponto[]; lugar: (x: number, y: number) => Ponto; baixo: number; cabeca: number; e: number; dpr: number; W: number; H: number; cx: number; chaoY: number; sombra: boolean; quanto: number; vira: number; pedacos: Ponto[][] | null }

export class Mascote {
  humorAtual: Humor;
  private gestoAtual: Gesto | null = null;
  private desde: number;
  private f: Ficha;
  private v: Pose;
  private d: Partial<Record<keyof Pose, number>> = {};
  private os: [Olho, Olho];
  private dos: Partial<Olho>[] = [{}, {}];
  private corpo: Corpo;
  private de: Corpo | null = null;
  private muda = 1;
  private dm = 0;
  private topo = 0;
  private dt = 0;
  private olho: [number, number] = [0, 0];
  private alvo: [number, number] = [0, 0];
  private preso = false;
  private solto = true;
  private voz = { a: 0, forte: false };
  private pisca: number;
  private piscando = 0;
  private mania: { nome: Mania; desde: number } | null = null;
  private proxima: number;
  private mexeu: number;
  private bolinhas: Bolinha[] = [];
  /** As partes soltas: onde estão e com que velocidade. */
  private soltas: { v: Solta; d: Solta }[] = [];
  /** O último quadro, em pontos da tela, para quem confere a animação. */
  quadro: { corpo: Ponto[]; casa: Ponto[]; olhos: Ponto[][]; sombra: number[]; bolas: number[][] } = { corpo: [], casa: [], olhos: [], sombra: [], bolas: [] };
  private semente: number;
  private ctx: CanvasRenderingContext2D | null;
  quem: Quem;
  /** A ação que a página está conduzindo, e em que ponto dela. */
  private conduz: { nome: Acao; k: number; op: OpcoesDaAcao } | null = null;
  /** Uma forma entre duas, também pela mão da página. */
  private entreFormas: { de: Quem; k: number } | null = null;
  /** O que ainda falta da pose de antes: some aos poucos, e a atuação nova já começa na hora certa. */
  private falta: Partial<Record<keyof Pose, [number, number]>> = {};
  private cena = '';
  /** O balanço que as partes soltas ainda têm em volta do lugar em que a atuação as põe. */
  private resto: Solta[] = [];
  private eraDireto = false;
  /** Os olhos trocam de cara fechados: a cara que está na tela e há quanto tempo a troca começou. */
  private cara = '';
  private troca = 1;
  private tinta: { cor: number[] | null; agora: number[] } | null = null;
  visto = false;
  sujo = true;

  constructor(readonly canvas: HTMLCanvasElement, readonly op: Opcoes) {
    this.quem = op.quem;
    this.f = fichaDe(op.quem);
    this.semente = (sementes += 1.7);
    this.humorAtual = op.humor ?? 'parado';
    this.desde = this.mexeu = relogio;
    this.proxima = relogio + 2 + Math.random() * 4;
    this.pisca = 1.5 + Math.random() * 3;
    this.v = { ...NEUTRA, vira: this.f.mira[0], sobe: this.f.mira[1] };
    this.os = [{ ...this.f.olhos[0] }, { ...this.f.olhos[1] }];
    this.corpo = corpoDe(this.f);
    this.soltas = soltasDe(op.quem);
    this.ctx = canvas.getContext('2d');
    vivos.set(canvas, this);
    olheiro?.observe(canvas);
    if (!olheiro) this.visto = true;
    acordar();
  }

  get expressao(): Expressao { return this.gestoAtual ?? this.humorAtual; }

  /** O estado que dura: pensando, falando, ouvindo. */
  humor(h: Humor) {
    if (h === this.humorAtual) return this;
    this.humorAtual = h;
    this.mexeu = relogio;
    if (!this.gestoAtual) this.virar();
    return this;
  }
  /** Um gesto toca uma vez e devolve o humor. */
  gesto(g: Gesto) {
    if (quietos() || this.op.quieto) { if (this.op.descansa) { this.gestoAtual = g; this.sujo = true; acordar(); } return this; }
    this.gestoAtual = g;
    this.mexeu = relogio;
    if (this.humorAtual === 'dormindo') this.humorAtual = 'parado';
    this.virar();
    return this;
  }
  private virar() {
    this.desde = relogio;
    this.mania = null; this.gracas = 0;
    this.aprumarVoltas();
    this.sujo = true;
    acordar();
  }
  trocar(q: Quem) {
    if (q === this.quem) return this;
    this.de = this.comoEsta(); // parte da forma como ela está agora, com as partes fora do lugar
    this.quem = q; this.f = fichaDe(q); this.muda = 0; this.dm = 0; this.sujo = true; this.v.giro = this.d.giro = 0; this.v.proprio = this.d.proprio = 0; this.falta = {}; this.entreFormas = null; this.soltas = soltasDe(q);
    acordar();
    return this;
  }
  /** Volume da voz agora, de 0 a 0,3 mais ou menos, e se a sílaba é forte. */
  falar(a: number, forte = false) { this.voz = { a, forte }; }
  /** Olha para um ponto, de -1 a 1 em cada eixo. Sem nada, volta a olhar para onde quiser. */
  olhar(x?: number, y = 0) {
    this.preso = x != null;
    this.solto = !this.preso;
    if (x != null) { this.alvo = noRosto(x, y); this.despertar(); }
    this.sujo = true;
    acordar();
  }
  /** Olha para um lugar da página. */
  olharPara(alvo: { left: number; top: number; width: number; height: number }) {
    const b = this.canvas.getBoundingClientRect();
    const dx = alvo.left + alvo.width / 2 - b.left - b.width / 2, dy = b.top + b.height / 2 - alvo.top - alvo.height / 2;
    this.olhar(dx / (Math.abs(dx) + 160) * 1.25, dy / (Math.abs(dy) + 160) * 1.15);
  }
  /**
   * Uma ação conduzida pela página: `k` vai de 0 a 1, para a frente e para trás, e a mesma conta dá a mesma pose.
   * Piscar, respirar e olhar continuam por conta dele. Sem nome, ele volta ao humor em que estava.
   */
  acao(nome: Acao | null, k = 0, op: OpcoesDaAcao = {}) {
    if (nome && !ACOES[nome]) return this;
    for (const q of this.fila.splice(0)) q.pronto(); // a página assume
    if (!nome && !this.conduz) return this;
    this.conduz = nome ? { nome, k: entre(k, 0, 1), op } : null;
    if (!nome) { this.desde = relogio; this.aprumarVoltas(); }
    this.mexeu = relogio; this.sujo = true; this.medida = null;
    acordar();
    return this;
  }
  /** Uma forma no meio do caminho entre duas: 0 é a primeira e 1 é a segunda. */
  forma(de: Quem, para: Quem, k: number) {
    if (this.quem !== para || !this.entreFormas || this.entreFormas.de !== de) {
      this.quem = para; this.f = fichaDe(para); this.soltas = soltasDe(para); this.dm = 0; this.falta = {};
    }
    this.entreFormas = { de, k: entre(k, 0, 1) };
    this.de = k < 1 ? corpoDe(fichaDe(de)) : null; this.muda = entre(k, 0, 1); this.compor();
    this.sujo = true; this.medida = null; acordar();
    return this;
  }
  /** Pinta o corpo de outra cor, com uma passagem suave. Sem cor, volta para a dele. */
  cor(hex?: string) {
    const c = hex && /^#[0-9a-f]{6}$/i.test(hex) ? [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) : null;
    this.tinta = { cor: c, agora: this.tinta?.agora ?? [...this.f.tinta] };
    this.sujo = true; this.mexeu = relogio; acordar();
    return this;
  }
  /** A cor com que ele está agora. */
  get tintaAgora() { return (this.tinta?.agora ?? this.f.tinta).map(Math.round); }
  /** Onde ele encosta nas coisas agora, em pixels do canvas: em cima, embaixo e dos lados. */
  apoios(): Apoios {
    if (this.conduz && !this.medida) this.assumir();
    const { ps, dpr } = this.medir(), q = (i: number) => ({ x: ps[i][0] / dpr, y: ps[i][1] / dpr });
    let c = 0, b = 0, l = 0, r = 0;
    for (let i = 1; i < PONTOS; i++) { if (ps[i][1] < ps[c][1]) c = i; if (ps[i][1] > ps[b][1]) b = i; if (ps[i][0] < ps[l][0]) l = i; if (ps[i][0] > ps[r][0]) r = i; }
    return { topo: q(c), base: q(b), esquerda: q(l), direita: q(r) };
  }
  /** Quantos pixels ele anda num passo inteiro de `andar`. */
  get passada() { return passadaDe(this.quem) * this.medir().e / this.medir().dpr; }
  // ----- sozinho, pelo relógio: a mesma ação, do começo ao fim, e o caminho na página
  private fila: Tarefa[] = [];
  /** Onde o canvas está agora, em pixels, a partir de onde a página o pôs. */
  onde = { x: 0, y: 0 };
  /** Faz uma ação inteira em `segundos`. Várias seguidas entram na fila. Avisa quando termina. */
  fazer(nome: Acao, segundos = 0.9, op: OpcoesDaAcao = {}, leva?: { x: number; y: number; alto?: number }): Promise<void> {
    return new Promise((pronto) => {
      if (quietos() || this.op.quieto || !this.visto) { // sem animação, ele já aparece onde ia chegar
        if (leva) this.por(this.onde.x + leva.x, this.onde.y + leva.y);
        if (FICA[nome]) this.acao(nome, 1, op); else if (this.conduz) this.acao(null);
        return pronto();
      }
      this.fila.push({ nome, segundos, op, leva, de: null, t: 0, pronto }); this.sujo = true; this.mexeu = relogio; acordar();
    });
  }
  private por(x: number, y: number) { this.onde = { x, y }; const v = x || y ? `${x.toFixed(1)}px ${y.toFixed(1)}px` : ''; if ('translate' in this.canvas.style) this.canvas.style.translate = v; else (this.canvas as HTMLElement).style.transform = v && `translate(${v.replace(' ', ',')})`; }
  /** Vai até um ponto, em pixels a partir de onde está: a pé quando é plano, num salto quando muda de altura. */
  ir(x: number, y = 0, op: OpcoesDaAcao & { jeito?: 'andar' | 'saltar' | 'rolar' } = {}): Promise<void> {
    const l = Math.sign(x) || 1, { jeito = Math.abs(y) > 8 ? 'saltar' : 'andar', ...resto } = op, p = this.f.pressa;
    if (jeito === 'saltar') return this.fazer('saltar', 0.95 / p, { ...resto, lado: x ? l : 0 }, { x, y, alto: Math.max(26, Math.abs(x) * 0.28 + Math.max(0, -y) * 0.3) });
    const passo = jeito === 'rolar' ? this.volta : this.passada, n = Math.max(1, Math.round(Math.abs(x) / passo)), e = this.medir().e / this.medir().dpr;
    let fim = Promise.resolve();
    for (let i = 0; i < n; i++) fim = this.fazer(jeito, (jeito === 'rolar' ? 0.9 : PASSO_DURA[this.quem] ?? 0.52) / p, { ...resto, lado: l, passo: Math.abs(x) / n / e }, { x: x / n, y: y / n });
    return fim;
  }
  /** Surge por trás da linha do chão. */
  entrar(op: OpcoesDaAcao = {}) { return this.fazer('surgir', 1.05 / this.f.pressa, op); }
  /** Some por ela. Fica escondido até `entrar`. */
  sair(op: OpcoesDaAcao = {}) { return this.fazer('sumir', 0.7 / this.f.pressa, op); }
  /** Só os olhos aparecem, olham para os lados e somem de novo. */
  espiar(op: OpcoesDaAcao = {}) { return this.fazer('espiar', 2.8, op); }
  /** Quantos pixels ele anda numa volta de `rolar`. */
  get volta() { return voltaDe(this.quem) * this.medir().e / this.medir().dpr; }
  private tocar(dt: number) {
    const q = this.fila[0];
    if (!q) return;
    q.de ??= { ...this.onde }; q.t = Math.min(1, q.t + dt / q.segundos); this.mexeu = relogio;
    this.conduz = { nome: q.nome, k: q.t, op: q.op };
    if (q.leva) { const u = q.nome === 'saltar' ? trajeto(q.t) : { x: q.t, y: 0 }; this.por(q.de.x + q.leva.x * u.x, q.de.y + q.leva.y * u.x - u.y * (q.leva.alto ?? 0)); }
    if (q.t < 1) return;
    this.fila.shift(); if (!this.fila.length && !FICA[q.nome]) { this.conduz = null; this.desde = relogio; this.aprumarVoltas(); }
    q.pronto();
  }
  /** A pose da ação neste instante, inteira, sem esperar o próximo quadro. */
  private assumir() {
    const { p, ps } = this.encena(false);
    this.soltas.forEach((q, j) => { for (const k of DA_SOLTA) q.v[k] = ps[j][k] + (this.resto[j]?.[k] ?? 0); });
    for (const k of CAMPOS) this.v[k] = p[k] + (this.falta[k]?.[0] ?? 0);
  }
  private medida: Medida | null = null;
  /** Uma tecla: ele dá uma quicadinha. */
  toque() { this.d.amassa = (this.d.amassa ?? 0) + 1.5; this.despertar(); acordar(); }
  /** Já está parado num canto: para no meio de nada, com os olhos abertos. */
  get descansando() {
    return !!this.op.descansa && !this.fila.length && !this.gestoAtual && !this.mania && !this.de && this.piscando <= 0 && this.v.fecha > 0.97 && this.v.y < 0.01 && relogio - this.mexeu > this.op.descansa && Math.abs(this.d.amassa ?? 0) + Math.abs(this.d.gira ?? 0) + Math.abs(this.d.vira ?? 0) < 0.25;
  }
  /** Descansando, de vez em quando ele faz uma graça curta e volta a ficar quieto. Depois de seis sem ninguém mexer, para de vez. */
  private gracas = 0;
  private hora: ReturnType<typeof setTimeout> | undefined;
  /** Chamado enquanto ele descansa: marca a próxima graça, sem gastar um quadro até lá. */
  esperar() {
    if (this.hora || this.gracas >= 6) return;
    this.hora = setTimeout(() => {
      this.hora = undefined;
      if (!this.descansando || !this.visto || quietos()) return;
      this.gracas++;
      const n = this.mexeu;
      if (this.humorAtual === 'parado') this.mania = { nome: this.gracas % 2 ? 'propria' : 'inclina', desde: relogio }; else this.mexeu = relogio - this.op.descansa! + 2.6;
      this.sujo = true; if (this.mania) this.mexeu = n;
      acordar();
    }, 5200 + Math.random() * 4200);
  }
  private despertar() {
    this.mexeu = relogio; this.gracas = 0;
    if (this.humorAtual === 'dormindo') { this.humorAtual = 'parado'; this.gesto('acorda'); }
  }
  apontar(x: number, y: number) {
    if (this.op.seguir === false || !this.visto || this.preso) return;
    const r = this.canvas.getBoundingClientRect();
    this.solto = false;
    this.alvo = noRosto((x - r.left - r.width / 2) / 300, -(y - r.top - r.height / 2) / 300);
    if (Math.hypot(x - r.left - r.width / 2, y - r.top - r.height / 2) < 420) this.despertar();
  }
  soltar() { if (!this.preso) this.solto = true; }
  destruir() { clearTimeout(this.hora); for (const q of this.fila.splice(0)) q.pronto(); vivos.delete(this.canvas); olheiro?.unobserve(this.canvas); }

  /** A pose, os olhos e as partes que a cena de agora pede. */
  private encena(comTudo = true) {
    const { f } = this, p: Pose = { ...NEUTRA }, os: [Olho, Olho] = [{ ...f.olhos[0] }, { ...f.olhos[1] }], ps: Solta[] = (PARTES[this.quem] ?? PARTES.broto).map(() => ({ a: 0, x: 0, y: 0 })); // uma forma registrada por fora se mexe como o Broto, sem partes soltas
    const e = this.expressao, c = this.conduz, bolinhas: Bolinha[] = [];
    const s: Instante = { t: (relogio - this.desde) * f.pressa, relogio, semente: this.semente, f, quem: this.quem, olhar: this.olho, solto: this.solto, voz: this.voz, mania: this.mania && { nome: this.mania.nome, t: (relogio - this.mania.desde) * f.pressa }, p, os, ps, bolinhas, cara: '', direto: false };
    if (c) { s.direto = true; ACOES[c.nome](s, c.k, c.op); } else encenar(e, s);
    p.vira *= f.alcance[0]; p.sobe *= p.sobe > 0 ? f.alcance[1] : f.alcance[2];
    if (comTudo) this.bolinhas = bolinhas;
    return { p, os, ps, s, e };
  }

  andar(dt: number) {
    const { f } = this;
    this.medida = null;
    this.tocar(dt);
    this.olho = this.olho.map((q, i) => q + (this.alvo[i] - q) * Math.min(1, dt * 14)) as [number, number];
    if (this.gestoAtual && (relogio - this.desde) * f.pressa > DURACAO[this.gestoAtual]) { this.gestoAtual = null; this.desde = relogio; this.aprumarVoltas(); }
    if (this.op.cochila && this.humorAtual === 'parado' && !this.gestoAtual && !this.conduz && relogio - this.mexeu > SONO) this.humor('dormindo');
    if (this.expressao !== 'parado' || this.conduz) { this.mania = null; this.proxima = relogio + 2.5; }
    else if (this.mania && relogio - this.mania.desde > DURA_MANIA / f.pressa) { this.mania = null; this.proxima = relogio + 2 + Math.random() * 4; this.aprumarVoltas(); }
    else if (!this.mania && relogio > this.proxima) {
      const ms: Mania[] = ATOS[this.quem] ? ['inclina', 'propria', 'pisca', 'propria', 'inclina'] : ['olha', 'pisca', 'inclina', 'olha', 'pisca', 'propria'];
      this.mania = { nome: ms[Math.floor(Math.random() * ms.length)], desde: relogio };
      if (this.mania.nome === 'pisca') this.pisca = 0;
    }
    const { p, os, ps, s, e } = this.encena();
    this.pisca -= dt;
    if (this.pisca < 0 && this.gestoAtual) this.pisca = 0.2; // no meio de um gesto, quem fecha os olhos é o gesto
    if (this.pisca < 0) { this.piscando = 0.1; const [a, b] = ATUA[this.quem]?.pisca ?? [2, 5]; this.pisca = Math.random() < 0.2 || this.mania?.nome === 'pisca' ? 0.24 : a + Math.random() * (b - a); if (this.mania?.nome === 'pisca') this.mania = null; }
    if (this.piscando > 0) { this.piscando -= dt; if (e !== 'dormindo') p.fecha = Math.min(p.fecha, 0.07); }
    // mudou de cara: fecha, troca com os olhos fechados e abre
    if (s.cara !== this.cara && this.troca >= 1) this.troca = 0;
    if (this.troca < 1) {
      const era = this.troca; this.troca = Math.min(1, this.troca + dt / 0.17);
      if (era < 0.4 && this.troca >= 0.4) { this.cara = s.cara; this.os = [{ ...os[0] }, { ...os[1] }]; this.dos = [{}, {}]; }
      if (e !== 'dormindo') p.fecha = Math.min(p.fecha, this.troca < 0.4 ? 1 - this.troca / 0.4 : 0.06 + ((this.troca - 0.4) / 0.6) * 0.94);
    }
    const vale = s.cara === this.cara; // antes da troca, os olhos ficam como estavam
    const n = Math.max(1, Math.ceil(dt / 0.007)), h = dt / n, cena = this.conduz ? this.conduz.nome : `${e}${this.desde}${this.mania?.desde ?? ''}`;
    if (s.direto && (!this.eraDireto || cena !== this.cena)) this.resto = this.soltas.map((q, j) => ({ a: q.v.a - ps[j].a - Math.round((q.v.a - ps[j].a) / TAU) * TAU, x: q.v.x - ps[j].x, y: q.v.y - ps[j].y }));
    if (s.direto && (!this.eraDireto || cena !== this.cena)) for (const k of CAMPOS) {
      const w = k === 'roda' ? 1 : k === 'rola' || k === 'papelGira' ? TAU : 0, q = this.v[k] - p[k]; // uma volta inteira não se desfaz
      this.falta[k] = [w ? q - Math.round(q / w) * w : q, entre(this.d[k] ?? 0, -6, 6)];
    }
    if (this.conduz && this.conduz.k < 0.1 && (this.conduz.nome === 'surgir' || this.conduz.nome === 'espiar')) { this.falta = {}; this.resto = []; } // ele estava escondido: não há pose de antes
    this.cena = cena; this.eraDireto = s.direto;
    const era = { ...this.v }, dera = { ...this.d };
    if (s.direto) for (const k of CAMPOS) {
      const q = this.falta[k];
      if (q) { // a pose de antes some em um quarto de segundo, sem tranco
        const w = k === 'fecha' || k === 'abre' ? 60 : 17;
        for (let i = 0; i < n; i++) { q[1] += (-w * w * q[0] - 2 * w * q[1]) * h; q[0] += q[1] * h; }
        if (Math.abs(q[0]) < 1e-4 && Math.abs(q[1]) < 1e-3) delete this.falta[k];
      }
      this.v[k] = p[k] + (q?.[0] ?? 0); this.d[k] = entre((this.v[k] - era[k]) / dt, -14, 14);
    }
    for (let i = 0; i < n; i++) {
      const antes = { gira: this.d.gira ?? 0, x: this.d.x ?? 0, y: this.d.y ?? 0 };
      if (s.direto) { const u = 1 / n; antes.gira -= ((this.d.gira ?? 0) - (dera.gira ?? 0)) * u; antes.x -= ((this.d.x ?? 0) - (dera.x ?? 0)) * u; antes.y -= ((this.d.y ?? 0) - (dera.y ?? 0)) * u; }
      else for (const k of CAMPOS) {
        const [r, a] = MOLAS[k], q = f.pressa, b = k === 'fecha' ? 1 : f.molejo;
        const v = (this.d[k] ?? 0) + ((p[k] - this.v[k]) * r * q - (this.d[k] ?? 0) * a * b) * h;
        this.d[k] = v; this.v[k] += v * h;
      }
      if (this.v.y < 0 && !s.direto) { // bateu no chão: o peso vira achatamento
        const cai = Math.max(0, -(this.d.y ?? 0));
        this.v.y = 0; this.d.y = 0; this.d.amassa = (this.d.amassa ?? 0) + cai * 0.55;
        for (const q of this.soltas) q.d.y -= cai * 0.16;
      }
      if (s.direto) this.soltas.forEach((q, j) => { q.v = this.resto[j] ?? { a: 0, x: 0, y: 0 }; }); // a atuação põe a parte no lugar; a mola só cuida do balanço em volta
      this.soltas.forEach((q, j) => {
        const { mola: [r, a], sente: [g, l, c] } = PARTES[this.quem][j], alvo = s.direto ? NO_LUGAR : ps[j], b = f.molejo;
        // o que o corpo acelerou neste passo empurra a parte para o lado contrário
        const mg = (this.d.gira ?? 0) - antes.gira, mx = (this.d.x ?? 0) - antes.x, my = (this.d.y ?? 0) - antes.y;
        q.d.a += (alvo.a - q.v.a) * r * h - q.d.a * a * b * h - mg * g - mx * l * 0.6;
        q.d.x += (alvo.x - q.v.x) * r * h - q.d.x * a * b * h + mg * g * 0.4 - mx * l * 0.35;
        q.d.y += (alvo.y - q.v.y) * r * h - q.d.y * a * b * h - my * c * 0.4;
        q.v.a = entre(q.v.a + q.d.a * h, -1.6, 1.6); q.v.x = entre(q.v.x + q.d.x * h, -0.9, 0.9); q.v.y = entre(q.v.y + q.d.y * h, -0.6, 1.3);
      });
      if (s.direto) this.soltas.forEach((q, j) => { this.resto[j] = q.v; q.v = { a: q.v.a + ps[j].a, x: q.v.x + ps[j].x, y: q.v.y + ps[j].y }; });
      if (vale) os.forEach((alvo, j) => { const o = this.os[j], d = this.dos[j]; for (const k of DO_OLHO) { const v = (d[k] ?? 0) + ((alvo[k] - o[k]) * 430 - (d[k] ?? 0) * 25) * h; d[k] = v; o[k] += v * h; } });
      // a parte de cima atrasa um pouco em relação ao resto
      this.dt += ((entre(-(this.d.gira ?? 0) * 0.13 - (this.d.vira ?? 0) * 0.035, -0.24, 0.24) - this.topo) * 150 - this.dt * 9) * h; this.topo += this.dt * h;
      if (this.de && !this.entreFormas) { this.dm += ((1 - this.muda) * 190 - this.dm * 15) * h; this.muda += this.dm * h; if (Math.abs(1 - this.muda) < 0.001 && Math.abs(this.dm) < 0.01) { this.muda = 1; this.dm = 0; this.de = null; } }
    }
    if (this.entreFormas) { const u = this.entreFormas.k, w = fichaDe(this.entreFormas.de).olhos; if (u < 1) this.os = this.os.map((o, j) => { const m = { ...o }; for (const k of DO_OLHO) m[k] = mix(w[j][k], f.olhos[j][k], u); return m; }) as [Olho, Olho]; }
    if (this.tinta) { const w = this.tinta, alvo = w.cor ?? f.tinta; w.agora = w.agora.map((c, i) => c + (alvo[i] - c) * Math.min(1, dt * 9)); if (!w.cor && w.agora.every((c, i) => Math.abs(c - alvo[i]) < 1)) this.tinta = null; }
    this.compor();
  }

  /** O corpo entre a forma de antes e a de agora. */
  private compor() {
    const a = this.de, t = this.muda, para = corpoDe(this.f), listas = (x: number[], y: number[]) => y.map((c, i) => mix(x[i], c, t));
    this.corpo = !a ? para : {
      ps: para.ps.map((q, i) => [mix(a.ps[i][0], q[0], t), mix(a.ps[i][1], q[1], t)]), tinta: para.tinta.map((c, i) => Math.round(entre(mix(a.tinta[i], c, entre(t, 0, 1)), 0, 255))),
      bola: listas(a.bola, para.bola), pe: listas(a.pe, para.pe), chao: mix(a.chao, para.chao, t), alto: mix(a.alto, para.alto, t), largo: mix(a.largo, para.largo, t),
    };
  }

  /** Um ponto do contorno (ou do rosto, que é o último) com as partes soltas no lugar em que estão. */
  private mexe(x: number, y: number, i: number, quanto: number): Ponto {
    const w = pesosDe(this.quem), pr = this.proprioAgora * quanto;
    if (Math.abs(pr) > 0.002) [x, y] = proprio(this.quem, pr, x, y, this.f);
    let dx = 0, dy = 0;
    // no Balão, as duas bochechas subindo juntas afundariam o meio do topo: só vale a diferença entre elas
    const juntas = this.quem === 'balao' && this.soltas.length === 3 ? (this.soltas[1].v.y + this.soltas[2].v.y) * 0.46 : 0;
    for (let j = 0; j < this.soltas.length; j++) {
      const p = (w[j]?.[i] ?? 0) * quanto;
      if (p < 0.002) continue;
      const { x: tx, y: solta } = this.soltas[j].v, ty = j ? solta - juntas : solta, parte = PARTES[this.quem][j], a = this.angulos[j], [ex, ey] = parte.em, c = Math.cos(a * p), s = Math.sin(a * p), rx = x - ex, ry = y - ey;
      dx += rx * c - ry * s - rx + tx * p; dy += rx * s + ry * c - ry + ty * p;
    }
    return [x + dx, y + dy];
  }
  /** O ângulo de cada parte neste quadro. Dois braços vizinhos nunca fecham o vão entre eles. */
  private angulos: number[] = [];
  /** Quanto os olhos estão afastados da borda agora. */
  private recuo = [0, 0];
  /** Desenha uma pose só, sem o quadro de antes. */
  private parado = false;
  private medirPartes() {
    const ps = PARTES[this.quem] ?? [], n = ps.length, a = (this.angulos = this.soltas.map((q, j) => dobra(ps[j], q.v.a)));
    if (VAO[this.quem]) for (let vez = 0; vez < 3; vez++) for (let j = 0; j < n; j++) { const k = (j + 1) % n, passa = a[k] - a[j] - VAO[this.quem]!; if (passa > 0) { a[j] += passa / 2; a[k] -= passa / 2; } }
  }
  /** Um quarto de volta deixa o mais igual, mas com outro braço em cima: aqui a conta volta a zero e cada braço passa a ser o do lugar em que está. */
  private aprumarVoltas() {
    const n = Math.round(this.v.giro + (this.d.giro ?? 0) * 0.05), N = VOLTA[this.quem] ?? 0, q = this.soltas.length;
    if (!n) return;
    this.v.giro -= n;
    if (N < 2 || N !== q) return;
    const a = (n * TAU) / N, c = Math.cos(a), w = Math.sin(a), vira = (z: Solta): Solta => ({ a: z.a, x: z.x * c - z.y * w, y: z.x * w + z.y * c }), de = (i: number) => (((i + n) % N) + N) % N;
    this.soltas = this.soltas.map((_, i) => ({ v: vira(this.soltas[de(i)].v), d: vira(this.soltas[de(i)].d) }));
  }
  /** O zero só afina em pé: no meio de uma volta, o rosto ficaria para fora. */
  private get proprioAgora() { const g = this.v.giro; return this.quem === 'zero' ? this.v.proprio * Math.max(0, 1 - Math.abs(g - Math.round(g)) * 5) : this.v.proprio; }
  private get novo() { return this.de ? 1 - entre(this.muda, 0, 1) : 0; }
  private gira(): [number, number] { const n = VOLTA[this.quem], g = n ? (-this.v.giro * TAU) / n : 0; return [Math.sin(-g), Math.cos(-g)]; }
  /** O contorno do jeito que está agora, para servir de partida para outro mascote. */
  private comoEsta(): Corpo {
    this.medirPartes();
    const b = this.corpo, q = 1 - this.novo, [s, c] = this.gira();
    return { ...b, ps: b.ps.map(([x, y], i) => { const [u, v] = this.mexe(x, y, i, q); return [c * u - s * v, s * u + c * v]; }) };
  }

  /** Quanto do corpo está espelhado: virado para o outro lado ou de costas, no meio de um giro. */
  private get espelho() { const g = (1 - Math.cos(this.v.roda * TAU)) / 2; return this.v.rumo + (1 - 2 * this.v.rumo) * g; }

  /** Quem está encostado nele, e onde fica o canvas do outro em relação ao dele, em pixels. */
  private vizinho: { m: Mascote; onde: () => [number, number] } | null = null;
  /** Os dois passam a ter corpo um para o outro: quando se encostam, amassam no ponto de contato e nenhum passa por cima. `null` desfaz. `onde` só é preciso quando os canvas não estão na página. */
  encosta(outro: Mascote | null, onde?: () => [number, number]) {
    const era = this.vizinho?.m; if (era?.vizinho?.m === this) era.vizinho = null;
    this.vizinho = null; if (!outro) return;
    const na = (a: Mascote, b: Mascote) => (): [number, number] => { const p = a.canvas.getBoundingClientRect(), q = b.canvas.getBoundingClientRect(); return [q.left - p.left, q.top - p.top]; };
    this.vizinho = { m: outro, onde: onde ?? na(this, outro) }; outro.vizinho = { m: this, onde: onde ? () => { const [x, y] = onde(); return [-x, -y]; } : na(outro, this) };
  }
  /** Em cada altura, a divisa fica no meio do que os dois ocupariam juntos. */
  private amassar(meus: Ponto[][], e: number, dpr: number) {
    const { m: o, onde } = this.vizinho!, guarda = o.medida, dele = o.medir(true); o.medida = guarda;
    const [ox, oy] = onde(), z = dpr / dele.dpr, seus = (dele.pedacos ?? [dele.ps]).map((c) => c.map(([x, y]): Ponto => [x * z + ox * dpr, y * z + oy * dpr]));
    const centro = (g: Ponto[][]) => { let a = Infinity, b = -Infinity; for (const c of g) for (const [x] of c) { if (x < a) a = x; if (x > b) b = x; } return (a + b) / 2; };
    const l = centro(seus) >= centro(meus) ? 1 : -1, passo = Math.max(1, e * 0.03), beira = (g: Ponto[][], q: number) => { // até onde o corpo vai em cada altura, no rumo q
      const m = new Map<number, number>();
      for (const c of g) for (let i = 0; i < c.length; i++) { const [ax, ay] = c[i], [bx, by] = c[(i + 1) % c.length], a = ay / passo, b = by / passo; for (let j = Math.ceil(Math.min(a, b)); j <= Math.max(a, b); j++) { const x = q * (b === a ? ax : ax + ((bx - ax) * (j - a)) / (b - a)), w = m.get(j); if (w === undefined || x > w) m.set(j, x); } }
      return m;
    };
    const eu = beira(meus, l), ele = beira(seus, -l), divisa = new Map<number, number>(); let toca = false;
    for (const [j, a] of eu) { const b = ele.get(j); if (b !== undefined) { divisa.set(j, (a - b) / 2); if (a > -b) toca = true; } }
    if (!toca) return;
    const macio = e * 0.022;
    for (const c of meus) for (const p of c) {
      const q = p[1] / passo, j = Math.floor(q), a = divisa.get(j), b = divisa.get(j + 1), d = a === undefined ? b : b === undefined ? a : mix(a, b, q - j); if (d === undefined) continue;
      const x = l * p[0], k = (x - d) / macio; if (k > -6) p[0] = l * (d - macio * Math.log(1 + Math.exp(-Math.min(k, 40)))); // k grande: fica na divisa
    }
  }

  /** Onde cada ponto do corpo está agora, em pontos da tela. */
  private medir(cru_ = false): Medida {
    const { canvas: cv, v, corpo: b, f } = this;
    const { folga = 1.24, sombra = true, sobra: [lados, cima] = [0, 0], salto = 1 } = this.op, solto = this.conduz ? 1 : salto, vy = v.y * salto, am = v.amassa * (0.35 + 0.65 * solto);
    const dpr = Math.min(devicePixelRatio || 1, 3), W = Math.round((cv.clientWidth || 100) * dpr), H = Math.round((cv.clientHeight || 100) * dpr);
    // o chão fica sempre na mesma altura do quadro; e = pontos da tela por unidade do corpo
    const L = W / (1 + 2 * lados), A = H / (1 + cima); // a caixa
    const e = Math.min((A * 0.5) / (1.05 * folga), (L * 0.5) / (1.1 * Math.min(folga, 1.2))), alto = b.alto - b.chao;
    const chaoY = H - A + A * (sombra ? 0.9 : 0.5 + (0.5 * alto * e) / A), cx = W / 2 + v.x * solto * e;
    const sn = Math.sin(v.gira), cs = Math.cos(v.gira), mu = v.murcha, semente = this.semente, quanto = 1 - this.novo;
    const cu = Math.abs(v.curva) < 0.004 ? 0 : v.curva, rs = Math.sin(v.rola), rc = Math.cos(v.rola), ch = v.chapa, meio = alto / 2;
    const fino = 1 - 0.16 * Math.abs(Math.sin(v.roda * TAU)); // de lado ele é um pouco mais estreito
    let sobra = 0; // levanta o corpo inclinado até ele só encostar no chão
    const lugar = (x: number, y: number): Ponto => {
      let h = (y - b.chao) / alto;
      const u = entre(h, 0, 1.2);
      x *= fino * (1 + mu * (0.13 * (1 - u) * (1 - u) - 0.09 * u)); h -= mu * 0.17 * h * (0.4 + 0.6 * u) + mu * 0.018 * u * Math.cos(x * 2.6);
      if (ch) { const w = entre((h - 0.45) / 0.55, 0, 1.3); h -= ch * w * w * (0.2 - 0.09 * x * x); x *= 1 + ch * 0.12 * w; }
      y = h * alto; x += this.topo * u * u * 0.9 + 0.006 * Math.sin(relogio * 2.2 + y * 3 + semente);
      if (cu) { const a = cu * h, q = Math.sin(a), w = Math.cos(a); [x, y] = [((1 - w) / cu) * alto + x * w, (q / cu) * alto - x * q]; }
      if (rs || rc < 1) { const q = y - meio; [x, y] = [x * rc - q * rs, x * rs + q * rc + meio]; }
      x *= 1 + am * 0.75; y *= 1 - am;
      return [cx + (cs * x - sn * y) * e, chaoY - (sn * x + cs * y + vy) * e - sobra];
    };
    this.medirPartes();
    // o corpo, que pode girar por baixo do rosto, enrolar e mostrar as costas
    const [gs, gc] = this.gira(), vira = this.espelho, bo = v.bola, redonda = bo > 0.003 ? bolaDe(f) : null;
    let cru = b.ps.map(([x, y], i): Ponto => { const [u, w] = this.mexe(x, y, i, quanto); return [gc * u - gs * w, gs * u + gc * w]; });
    if (vira > 0.002) { // vira passando pela vista de lado, que é igual dos dois lados: por isso ele nunca fica com duas pontas
      const u = vira < 0.5 ? vira : 1 - vira, lado = u > 0.002 ? deLado(cru, this.quem) : cru, c = cru.map(([x, y], i): Ponto => [mix(x, lado[i][0], 2 * u), mix(y, lado[i][1], 2 * u)]);
      cru = vira < 0.5 ? c : c.map((_, i): Ponto => { const q = c[(PONTOS - i) % PONTOS]; return [-q[0], q[1]]; });
    }
    if (redonda) cru = cru.map(([x, y], i) => [mix(x, redonda[i][0], bo), mix(y, redonda[i][1], bo)]);
    if (v.barra > 0.003) { const q = barraDe(f); cru = cru.map(([x, y], i) => [mix(x, q[i][0], v.barra), mix(y, q[i][1], v.barra)]); }
    const ps = cru.map(([x, y]) => lugar(x, y)), virado = ([x, y]: Ponto): Ponto => [x * (1 - 2 * vira), y]; // um pedaço reto vira como um cartão
    // os discos da pilha se soltam de verdade, e somem primeiro o de cima, depois o de baixo
    const some = (j: number) => entre(v.pecas - [1, 0, 2][j], 0, 1);
    const pedacos = f.pedacos && !this.de ? f.pedacos.map((c, j) => { const { x: tx, y: ty } = this.soltas[j].v, a = this.angulos[j], [ex, ey] = PARTES[this.quem][j].em, z = some(j), sa = Math.sin(a) * z, ca = Math.cos(a) * z; return z < 0.02 ? [] : c.map(([x, y]) => lugar(...virado([ex + (x - ex) * ca - (y - ey) * sa + tx, ey + (x - ex) * sa + (y - ey) * ca + ty]))); }) : null;
    let baixo = -Infinity, cabeca = Infinity;
    for (const q of pedacos ? pedacos.flat() : ps) { if (q[1] > baixo) baixo = q[1]; if (q[1] < cabeca) cabeca = q[1]; }
    if (baixo < 0) baixo = chaoY;
    // no ar, rolando, ele gira em volta do próprio meio; no chão, encosta
    sobra = (baixo - (chaoY - vy * e)) * (rc < 0.999 ? 1 - entre(vy * 5 - 0.2, 0, 1) * 0.75 : 1);
    if (v.fundo) { const olhos = b.bola[1] - b.chao - 0.2; sobra -= (v.fundo < 0.5 ? v.fundo * 2 * olhos : mix(olhos, alto + 0.25, v.fundo * 2 - 1)) * e; } // desce para trás da linha do chão; na metade do caminho, só os olhos estão de fora
    for (const q of ps) q[1] -= sobra;
    if (pedacos) for (const c of pedacos) for (const q of c) q[1] -= sobra;
    baixo -= sobra; cabeca -= sobra;
    if (this.vizinho && !cru_) this.amassar(pedacos ? pedacos : [ps], e, dpr);
    return (this.medida = { ps, lugar, baixo, cabeca, e, dpr, W, H, cx, chaoY, sombra, quanto, vira, pedacos });
  }

  desenhar() {
    const { canvas: cv, ctx, v, corpo: b, f, quem } = this;
    if (!ctx) return;
    const m0 = this.medir(), { ps, lugar, baixo, e, dpr, W, H, cx, chaoY, sombra, quanto, vira, pedacos } = m0, pr = this.proprioAgora * quanto;
    let cabeca = m0.cabeca;
    if (cv.width !== W || cv.height !== H) { cv.width = W; cv.height = H; }
    ctx.clearRect(0, 0, W, H);
    const cor = `rgb(${(this.tinta ? this.tinta.agora.map(Math.round) : b.tinta).join()})`;
    ctx.save();
    if (v.fundo > 0.002) { ctx.beginPath(); ctx.rect(0, 0, W, chaoY + e * 0.02); ctx.clip(); }
    if (sombra && v.fundo < 0.98 && v.pecas > 0.1) { // fica embaixo do que está mais perto do chão, e some conforme ele sobe
      let n = 0, m = 0, dd = 0; const perto = e * (0.1 + entre(v.y, 0, 0.6) * 1.1);
      for (const q of ps) { const w = Math.exp((q[1] - baixo) / perto); n += w; m += w * q[0]; }
      m /= n;
      for (const q of ps) { const w = Math.exp((q[1] - baixo) / perto); dd += w * (q[0] - m) ** 2; }
      const s = (1 - entre(v.y * 1.5, 0, 1) * 0.6) * (1 - v.fundo), larga = (Math.sqrt(dd / n) * 1.55 + e * 0.12) * s;
      ctx.fillStyle = `rgba(0,0,0,${0.2 * s})`; ctx.beginPath(); ctx.ellipse(m, chaoY - e * 0.01, Math.max(1, larga), e * 0.075 * s, 0, 0, TAU); ctx.fill();
      this.quadro.sombra = [m, larga];
    }
    const virado = ([x, y]: Ponto): Ponto => [x * (1 - 2 * vira), y]; // um pedaço reto vira como um cartão
    // a folha é um retângulo que mora atrás da pasta: a tampa a mostra, e `papel` a puxa para fora
    const folha = quem === 'pasta' && (pr > 0.02 || v.papel > 0.01) && v.bola < 0.4 ? ((): Ponto[] => {
      const alta = 0.44 + Math.min(1.1, Math.max(0, pr)) * 0.52 + v.papel * quanto, sa = Math.sin(v.papelGira), ca = Math.cos(v.papelGira), mx = -0.06 + v.papelX;
      return ([[-0.56, -0.86], [-0.56, 0.06], [0.56, 0], [0.56, -0.86]] as Ponto[]).map(([x, y]) => lugar(...virado([mx + x * ca - (y + 0.42) * sa, alta - 0.42 + x * sa + (y + 0.42) * ca])));
    })() : null;
    if (folha) for (const q of folha) cabeca = Math.min(cabeca, q[1] - e * 0.06);
    const borda = pedacos ? pedacos.flat() : folha ? [...ps, ...folha.flatMap((q, i): Ponto[] => { const r = folha[(i + 1) % 4]; return [0, 0.25, 0.5, 0.75].map((t) => [mix(q[0], r[0], t), mix(q[1], r[1], t)]); })] : ps;
    this.quadro.bolas = [];
    for (const q of this.bolinhas) if (q.r > 0.004 && q.o > 0.01) { // só aparece depois que se soltou do corpo, para não virar um caroço nele
      const [x, y] = q.presa ? [lugar(q.x, q.y)[0], cabeca - (q.y - b.alto) * e] : [cx + q.x * e, chaoY - (q.y - b.chao) * e];
      const r = Math.min(q.r * e, [...(pedacos ?? [ps]), ...(folha ? [folha] : [])].some((c) => dentro(x, y, c)) ? 0 : perto(x, y, borda) - SOLTA * e);
      if (r < 0.4) continue;
      this.quadro.bolas.push([x, y, r]);
      ctx.globalAlpha = entre(q.o, 0, 1); ctx.fillStyle = cor; ctx.beginPath(); ctx.arc(x, y, r, 0, TAU); ctx.fill();
    }
    ctx.globalAlpha = 1;
    if (folha) { // a folha sai de trás da pasta
      ctx.fillStyle = '#d3ecff'; ctx.strokeStyle = '#d3ecff'; ctx.lineJoin = 'round'; ctx.lineWidth = e * 0.12; ctx.beginPath(); folha.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y))); ctx.closePath(); ctx.fill(); ctx.stroke();
      const [a, b2, c, d] = folha, em = (u: number, w: number): Ponto => [mix(mix(b2[0], c[0], u), mix(a[0], d[0], u), w), mix(mix(b2[1], c[1], u), mix(a[1], d[1], u), w)];
      ctx.strokeStyle = '#9ccdf2'; ctx.lineCap = 'round'; ctx.lineWidth = e * 0.055; // o que está escrito nela
      for (const [w, u] of [[0.2, 0.86], [0.42, 0.7], [0.64, 0.8]]) { const p0 = em(0.12, w), p1 = em(u, w); ctx.beginPath(); ctx.moveTo(...p0); ctx.lineTo(...p1); ctx.stroke(); }
    }
    ctx.beginPath(); ctx.moveTo((ps[PONTOS - 1][0] + ps[0][0]) / 2, (ps[PONTOS - 1][1] + ps[0][1]) / 2);
    for (let i = 0; i < PONTOS; i++) { const q = ps[i], r = ps[(i + 1) % PONTOS]; ctx.quadraticCurveTo(q[0], q[1], (q[0] + r[0]) / 2, (q[1] + r[1]) / 2); }
    ctx.closePath();
    if (pedacos) {
      ctx.beginPath();
      for (const c of pedacos) { c.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y))); ctx.closePath(); }
    }
    ctx.fillStyle = cor; ctx.fill();
    if (vira > 0.02 && vira < 0.98 && !pedacos) { ctx.strokeStyle = cor; ctx.lineJoin = 'round'; ctx.lineWidth = e * 0.16 * vira * (1 - vira); ctx.stroke(); } // fecha a dobra do contorno
    ctx.save(); ctx.clip(); ctx.fillStyle = '#fff';
    // o rosto vai junto com o corpo sem entortar; no zero, ele aperta com o corpo
    const [bx, by] = [b.bola[0], b.bola[1]], [mx0, my0] = this.mexe(bx, by, PONTOS, quanto), bo = v.bola, eixo = bolaDe(f)[60][1];
    // virado, o rosto fica do outro lado; enrolado, no meio da bola
    const mx = mix(mix(mx0, -mx0, vira), 0, Math.max(bo, v.barra)), my = mix(mix(my0, eixo, bo), b.chao + 0.32, v.barra);
    const noOlho = quem === 'zero' ? (x: number, y: number) => { const [u, w] = proprio(quem, pr, x, y, f), [c, d] = proprio(quem, pr, bx, by, f); return lugar(u + mx - c, w + my - d); } : (x: number, y: number) => lugar(x + mx - bx, y + my - by);
    this.quadro.corpo = ps; this.quadro.olhos = [];
    const casa = pedacos?.[1].length ? pedacos[1] : ps, olhos = this.os.map((o) => v.pecas < 0.4 ? null : this.olhoEm(v.nivel > 0.003 ? nivela(o, v.rola * v.nivel) : o, noOlho, e / dpr));
    // os dois olhos andam juntos para dentro quando um chega perto da borda
    let rx = 0, ry = 0;
    const deFrente = entre(Math.cos(v.roda * TAU) * 1.6 - 0.2, 0, 1); // de lado, os olhos somem pela borda
    for (let vez = 0; vez < 7 && deFrente > 0; vez++) {
      let anda = 0;
      for (const o of olhos) if (o) { const [x, y] = paraDentro(o, casa, MARGEM * e, rx, ry); rx += x * 0.7; ry += y * 0.7; anda += Math.abs(x) + Math.abs(y); }
      if (anda < 0.2) break;
    }
    // aos poucos: sem isso, os olhos tremem quando a borda mais perto muda de lado
    const quanta = this.parado ? 1 : 0.38;
    this.recuo[0] += (rx / e - this.recuo[0]) * quanta; this.recuo[1] += (ry / e - this.recuo[1]) * quanta;
    rx = this.recuo[0] * e * deFrente; ry = this.recuo[1] * e * deFrente;
    for (const o of olhos) if (o) {
      for (const q of o) { q[0] += rx; q[1] += ry; }
      this.quadro.olhos.push(o);
      ctx.beginPath(); o.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y))); ctx.closePath(); ctx.fill();
    }
    this.quadro.casa = casa;
    ctx.restore();
    ctx.restore();
  }

  /** Um olho: um traço de ponta redonda desenhado sobre a bola e projetado na tela. */
  private olhoEm(o: Olho, lugar: (x: number, y: number) => Ponto, escala: number): Ponto[] | null {
    if (o.g < 0.03 && o.c < 0.03) return null; // a forma sem olhos, de onde um mascote nasce
    const { v, corpo: b } = this;
    const pequeno = escala < 24, z = pequeno ? 1.44 : escala < 36 ? 1.34 : 1.28, afasta = pequeno ? 1.26 : 1.16;
    const volta = v.roda * TAU, vira = entre(v.vira, -1.05, 1.05) + volta, solta = Math.sin(volta) ** 2, sobe = entre(v.sobe, -0.8, 0.8);
    const sy = Math.sin(vira), cy = Math.cos(vira), sx = Math.sin(sobe), cx = Math.cos(sobe);
    const g = Math.max(0.02, o.g) * z * 0.5, c = Math.max(0, o.c) * z * 0.5, an = (o.a * Math.PI) / 180, ca = Math.cos(an), sa = Math.sin(an), pts: Ponto[] = [], n = 13;
    // olho gordo não faz curva, e a curva nunca fecha mais que a grossura do traço: o lado de dentro embolaria
    const fl = o.k * z * (pequeno ? 1.2 : 1) * entre((c / g - 0.9) / 0.35, 0, 1), Rm = g * 1.25, ab = Math.min(Math.abs(fl), c < Rm ? Rm - Math.sqrt(Rm * Rm - c * c) : Infinity), R = ab > 0.004 && c > 0.01 ? (c * c + ab * ab) / (2 * ab) : 0, meia = R ? 2 * Math.atan2(ab, c) : 0, sg = Math.sign(fl) || 1;
    // o meio do traço e a direção dele, de -1 a 1
    const espinha = (s: number) => (R ? [Math.sin(s * meia) * R, sg * (Math.cos(s * meia) * R - R + ab * 0.5), -sg * Math.sin(s * meia), Math.cos(s * meia)] : [s * c, 0, 0, 1]);
    const altura = Math.max(v.fecha * v.abre, 0.045 / (Math.abs(sa) * c + g)), redondo = entre(Math.round((g * escala) / 4), 12, 64); // olho grande na tela pede mais pontos na ponta
    const hx = Math.abs(ca) * c + g, hy = Math.abs(sa) * c + g + ab * 0.5, baixo = entre(o.baixo, 0, 0.9), cima = entre(o.cima, 0, 0.9);
    const por = (x: number, y: number) => {
      const X = ca * x - sa * y, q = X / hx;
      let Y = sa * x + ca * y;
      if (baixo > 0.01) Y = maior(Y, hy * (-1.15 + 2.1 * baixo + 0.5 * baixo * (1 - q * q)), hy * 0.22);
      if (cima > 0.01) Y = -maior(-Y, -hy * (1.15 - 2.1 * cima + o.cai * q), hy * 0.22);
      pts.push([X + o.x * afasta, Y * altura + o.y]);
    };
    for (const lado of [1, -1]) {
      for (let i = 0; i <= n; i++) { const [x, y, dy, dx] = espinha(lado * mix(-1, 1, i / n)); por(x - dy * g * lado, y + dx * g * lado); }
      const [x, y, dy, dx] = espinha(lado), a0 = Math.atan2(dy, dx) + (lado * Math.PI) / 2;
      for (let i = 1; i < redondo; i++) { const a = a0 - (i / redondo) * Math.PI; por(x + Math.cos(a) * g, y + Math.sin(a) * g); }
    }
    let frente = false;
    let meioX = 0, meioY = 0;
    // o olho em arco estreita por igual perto da borda: na bola, uma perna sairia mais comprida que a outra
    const arco = Math.abs(o.a) < 45 ? entre(Math.abs(o.k) / 0.07, 0, 1) : 0, ox = o.x * afasta, oy = o.y, aperto = Math.max(solta > 0.05 ? 0.1 : 0.42, Math.cos(ox + vira));
    const X0 = Math.sin(ox) * Math.cos(oy), W0 = Math.cos(ox) * Math.cos(oy) * cx - Math.sin(oy) * sx, meio = [X0 * cy + W0 * sy, Math.sin(oy) * cx + Math.cos(ox) * Math.cos(oy) * sx];
    const la = pts.map(([x, y]): Ponto => {
      const X = Math.sin(x) * Math.cos(y), Y0 = Math.sin(y), Z0 = Math.cos(x) * Math.cos(y), Z1 = Z0 * cx - Y0 * sx;
      let xx = X * cy + Z1 * sy, yy = Y0 * cx + Z0 * sx;
      if (Z1 * cy - X * sy < 0) { const r = Math.hypot(xx, yy) || 1; xx = (xx / r) * 1.02; yy = (yy / r) * 1.02; } else frente = true;
      if (arco) { xx = mix(xx, meio[0] + (x - ox) * aperto, arco); yy = mix(yy, meio[1] + (y - oy) * 0.94, arco); }
      xx = b.bola[0] + xx * mix(b.bola[2], b.largo * 1.04, solta); yy = b.bola[1] + yy * b.bola[3];
      meioX += xx / pts.length; meioY += yy / pts.length;
      return [xx, yy];
    });
    // o corpo estica, e o olho acompanha só um pouco
    const m = entre(v.amassa, -0.5, 0.5), kx = (1 + m * 0.3) / (1 + m * 0.75), ky = (1 - m * 0.4) / (1 - m);
    return frente ? la.map(([x, y]) => lugar(b.bola[0] + (x - b.bola[0]) * kx, meioY + (y - meioY) * ky)) : null;
  }

  aprumar() { this.v.gira = this.v.curva = this.topo = 0; this.parado = true; this.desenhar(); this.parado = false; }
  /** Vai direto para o quadro em que a expressão está mais clara, sem animar. */
  posar(e: Expressao, t = (POSE_FIXA[e] ?? 1) / this.f.pressa) {
    if (this.conduz) { // na ação, a pose já está pronta
      for (let q = 0; q < 0.6; q += 1 / 60) { relogio += 1 / 60; this.pisca = 9; this.piscando = 0; this.falta = {}; this.andar(1 / 60); }
      this.parado = true; this.desenhar(); this.parado = false;
      return;
    }
    if (ehGesto(e)) this.gestoAtual = e; else { this.gestoAtual = null; this.humorAtual = e; }
    this.desde = relogio; this.aprumarVoltas();
    for (let q = 0; q < t; q += 1 / 60) { relogio += 1 / 60; this.pisca = 9; this.piscando = 0; this.proxima = relogio + 9; this.andar(1 / 60); }
    this.parado = true; this.desenhar(); this.parado = false;
  }
}
/** A hora de cada expressão que serve para uma figura parada. */
const POSE_FIXA: Partial<Record<Expressao, number>> = { preocupado: 1.7, comemora: 0.4, cumprimenta: 0.75, ideia: 1.7, surpreso: 0.32, confuso: 0.8, orgulhoso: 0.8, acorda: 0.6, aceno: 0.55, pulo: 0.37, dormindo: 3, pensando: 1.65 };

// ===== o relógio de todos ========================================================================
const vivos = new Map<HTMLCanvasElement, Mascote>();
let relogio = 0, vez = 0, ultimo = 0, sementes = 0, desligado = false, pulo = 0;
const menos = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : null;
const quietos = () => desligado || !!menos?.matches;
/** A preferência do Gandr de reduzir as animações. */
export function reduzirMascotes(sim: boolean) {
  desligado = sim;
  for (const m of vivos.values()) m.sujo = true;
  acordar();
}
const olheiro = typeof IntersectionObserver === 'function' ? new IntersectionObserver((es) => {
  for (const e of es) { const m = vivos.get(e.target as HTMLCanvasElement); if (m) { m.visto = e.isIntersecting; m.sujo = true; } }
  acordar();
}) : null;

function quadro(agora: number) {
  vez = 0;
  const dt = Math.min(0.05, (agora - ultimo) / 1000 || 0.016), parado = quietos();
  let anda = false, acesos = false;
  for (const m of vivos.values()) if (m.visto && m.expressao !== 'dormindo') acesos = true;
  // com todos dormindo, um quadro em cada três basta
  if (!parado && !acesos && ++pulo % 3) { acordar(); return; }
  ultimo = agora; relogio += acesos || parado ? dt : dt;
  for (const m of vivos.values()) {
    if (!m.visto || !m.canvas.isConnected) continue;
    if (parado || m.op.quieto) { if (m.sujo) { m.sujo = false; m.posar(m.expressao); } continue; }
    if (m.descansando && !m.sujo) { m.esperar(); continue; }
    m.sujo = false;
    m.andar(dt); m.desenhar(); anda = true;
  }
  if (anda) acordar();
}
function acordar() { if (!vez && typeof requestAnimationFrame === 'function' && !document.hidden) vez = requestAnimationFrame(quadro); }

let dorme: ReturnType<typeof setTimeout> | undefined;
if (typeof document !== 'undefined') {
  document.addEventListener('visibilitychange', acordar);
  addEventListener('pointermove', (e) => {
    if (e.pointerType === 'touch' || !vivos.size) return;
    clearTimeout(dorme);
    dorme = setTimeout(() => vivos.forEach((m) => m.soltar()), 4500); // sem mouse, cada um volta para a própria pose
    vivos.forEach((m) => m.apontar(e.clientX, e.clientY));
  }, { passive: true });
}

/** O rosto como imagem, para ficar ao lado das respostas. */
const rostos = new Map<string, string>();
export function rostoDe(quem: Quem, e: Expressao = 'parado'): string {
  const k = `${quem}-${e}`;
  if (!rostos.has(k)) {
    const c = document.createElement('canvas');
    c.style.cssText = 'position:fixed;left:-999px;top:0;width:72px;height:72px';
    document.body.append(c);
    const m = new Mascote(c, { quem, sombra: false, folga: e === 'parado' ? 0.98 : 1.12, seguir: false, quieto: true });
    m.posar(e);
    if (e === 'parado') m.aprumar(); // na figura ele não está trocando o peso de lado
    try { rostos.set(k, c.toDataURL()); } catch { rostos.set(k, ''); }
    m.destruir();
    c.remove();
  }
  return rostos.get(k)!;
}
