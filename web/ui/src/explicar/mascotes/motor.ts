// Desenha e anima os mascotes num canvas 2D, sem imagem e sem biblioteca. Os
// olhos andam sobre uma bola invisível dentro do corpo: quando ela gira, eles
// encurvam e afinam perto da borda, e o mascote olha para aquele lado.
// Só anima o que está na tela, com a página à vista, e dormindo desenha menos.
import { fichaDe, PONTOS, type Ficha, type Olho, type Ponto, type Quem } from './formas';
import { DURACAO, ehGesto, encenar, NEUTRA, proprio, VOLTA, type Bolinha, type Expressao, type Gesto, type Humor, type Mania, type Pose } from './jeitos';

const TAU = Math.PI * 2;
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const entre = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));
/** Força e freio da mola de cada parte da pose. */
const MOLAS: Record<keyof Pose, [number, number]> = { y: [520, 27], amassa: [460, 15], gira: [210, 15], vira: [260, 25], sobe: [260, 25], fecha: [1500, 64], abre: [620, 27], murcha: [90, 14], proprio: [230, 14], giro: [150, 15] };
const CAMPOS = Object.keys(NEUTRA) as (keyof Pose)[];
const DO_OLHO = ['x', 'y', 'c', 'g', 'a', 'k'] as const;
const SONO = 45; // segundos quieto até dormir

interface Corpo { ps: Ponto[]; tinta: number[]; bola: number[]; chao: number; alto: number; largo: number; pe: number[] }
const corpoDe = (f: Ficha): Corpo => ({ ps: f.pontos, tinta: f.tinta, bola: f.bola, chao: f.chao, alto: f.alto, largo: f.largo, pe: f.pe });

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
  /** Fica quieto: um quadro só, sem relógio. */
  quieto?: boolean;
}

/** Até onde o olhar vai sem levar os olhos para a borda do corpo, onde eles ficariam finos demais. */
const noRosto = (x: number, y: number): [number, number] => {
  const k = Math.max(1, Math.hypot(x / 0.74, y / 0.52));
  return [x / k, y / k];
};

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
  private volta = 0;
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
  private semente: number;
  private ctx: CanvasRenderingContext2D | null;
  quem: Quem;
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
    if (quietos() || this.op.quieto) return this;
    this.gestoAtual = g;
    this.mexeu = relogio;
    if (this.humorAtual === 'dormindo') this.humorAtual = 'parado';
    if (g === 'comemora') this.volta = 1;
    this.virar();
    return this;
  }
  private virar() {
    this.desde = relogio;
    this.mania = null;
    this.piscando = Math.max(this.piscando, 0.07); // pisca na troca: a cara nova já aparece pronta
    const n = VOLTA[this.quem];
    if (n) this.v.giro -= Math.round(this.v.giro);
    this.sujo = true;
    acordar();
  }
  trocar(q: Quem) {
    if (q === this.quem) return this;
    this.de = this.corpo; this.quem = q; this.f = fichaDe(q); this.muda = 0; this.dm = 0; this.sujo = true; this.v.giro = 0;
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
  /** Uma tecla: ele dá uma quicadinha. */
  toque() { this.d.amassa = (this.d.amassa ?? 0) + 1.5; this.despertar(); }
  private despertar() {
    this.mexeu = relogio;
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
  destruir() { vivos.delete(this.canvas); olheiro?.unobserve(this.canvas); }

  andar(dt: number) {
    const { f } = this, p: Pose = { ...NEUTRA }, os: [Olho, Olho] = [{ ...f.olhos[0] }, { ...f.olhos[1] }];
    this.olho = this.olho.map((q, i) => q + (this.alvo[i] - q) * Math.min(1, dt * 14)) as [number, number];
    if (this.gestoAtual && (relogio - this.desde) * f.pressa > DURACAO[this.gestoAtual]) { this.gestoAtual = null; this.desde = relogio; }
    if (this.op.cochila && this.humorAtual === 'parado' && !this.gestoAtual && relogio - this.mexeu > SONO) this.humor('dormindo');
    const e = this.expressao;
    if (e !== 'parado') { this.mania = null; this.proxima = relogio + 2.5; }
    else if (this.mania && relogio - this.mania.desde > 1.8) { this.mania = null; this.proxima = relogio + 2.5 + Math.random() * 4.5; }
    else if (!this.mania && relogio > this.proxima) {
      const ms: Mania[] = ['olha', 'proprio', 'inclina', 'olha', 'pisca', 'estica', 'proprio'];
      this.mania = { nome: ms[Math.floor(Math.random() * ms.length)], desde: relogio };
      if (this.mania.nome === 'pisca') this.pisca = 0;
    }
    this.bolinhas = [];
    encenar(e, { t: (relogio - this.desde) * f.pressa, relogio, semente: this.semente, f, quem: this.quem, olhar: this.olho, solto: this.solto, voz: this.voz, mania: this.mania && { nome: this.mania.nome, t: (relogio - this.mania.desde) * f.pressa }, p, os, bolinhas: this.bolinhas });

    if (VOLTA[this.quem] && e === 'comemora') p.proprio = 0; // nesses, quem gira é a volta

    p.vira *= f.alcance[0]; p.sobe *= p.sobe > 0 ? f.alcance[1] : f.alcance[2];
    this.pisca -= dt;
    if (this.pisca < 0) { this.piscando = 0.1; this.pisca = Math.random() < 0.22 || this.mania?.nome === 'pisca' ? 0.25 : 2 + Math.random() * 3.4; }
    if (this.piscando > 0) { this.piscando -= dt; if (e !== 'dormindo') p.fecha = Math.min(p.fecha, 0.07); }
    if (this.volta > 0) this.volta = Math.max(0, this.volta - dt / 0.75);
    const n = Math.max(1, Math.ceil(dt / 0.007)), h = dt / n;
    for (let i = 0; i < n; i++) {
      for (const k of CAMPOS) {
        const [r, a] = MOLAS[k], q = f.pressa, b = k === 'fecha' ? 1 : f.molejo;
        const v = (this.d[k] ?? 0) + ((p[k] - this.v[k]) * r * q - (this.d[k] ?? 0) * a * b) * h;
        this.d[k] = v; this.v[k] += v * h;
      }
      os.forEach((alvo, j) => { const o = this.os[j], d = this.dos[j]; for (const k of DO_OLHO) { const v = (d[k] ?? 0) + ((alvo[k] - o[k]) * 430 - (d[k] ?? 0) * 25) * h; d[k] = v; o[k] += v * h; } });
      // a parte de cima atrasa um pouco em relação ao resto
      this.dt += ((entre(-(this.d.gira ?? 0) * 0.13 - (this.d.vira ?? 0) * 0.035, -0.24, 0.24) - this.topo) * 150 - this.dt * 9) * h; this.topo += this.dt * h;
      if (this.de) { this.dm += ((1 - this.muda) * 190 - this.dm * 15) * h; this.muda += this.dm * h; if (Math.abs(1 - this.muda) < 0.001 && Math.abs(this.dm) < 0.01) { this.muda = 1; this.dm = 0; this.de = null; } }
    }
    const a = this.de, t = this.muda, para = corpoDe(f), listas = (x: number[], y: number[]) => y.map((c, i) => mix(x[i], c, t));
    this.corpo = !a ? para : {
      ps: para.ps.map((q, i) => [mix(a.ps[i][0], q[0], t), mix(a.ps[i][1], q[1], t)]), tinta: para.tinta.map((c, i) => Math.round(entre(mix(a.tinta[i], c, entre(t, 0, 1)), 0, 255))),
      bola: listas(a.bola, para.bola), pe: listas(a.pe, para.pe), chao: mix(a.chao, para.chao, t), alto: mix(a.alto, para.alto, t), largo: mix(a.largo, para.largo, t),
    };
  }

  desenhar() {
    const { canvas: cv, ctx, v, corpo: b, f, quem } = this;
    if (!ctx) return;
    const { folga = 1.24, sombra = true, sobra: [lados, cima] = [0, 0], salto = 1 } = this.op, vy = v.y * salto;
    const dpr = Math.min(devicePixelRatio || 1, 3), W = Math.round((cv.clientWidth || 100) * dpr), H = Math.round((cv.clientHeight || 100) * dpr);
    if (cv.width !== W || cv.height !== H) { cv.width = W; cv.height = H; }
    ctx.clearRect(0, 0, W, H);
    // o chão fica sempre na mesma altura do quadro; e = pontos da tela por unidade do corpo
    const L = W / (1 + 2 * lados), A = H / (1 + cima); // a caixa
    const e = Math.min((A * 0.5) / (1.05 * folga), (L * 0.5) / (1.1 * Math.min(folga, 1.2))), alto = b.alto - b.chao;
    const chaoY = H - A + A * (sombra ? 0.9 : 0.5 + (0.5 * alto * e) / A), cx = W / 2;
    const sn = Math.sin(v.gira), cs = Math.cos(v.gira), mu = v.murcha, semente = this.semente, novo = this.de ? 1 - entre(this.muda, 0, 1) : 0, pr = v.proprio * (1 - novo);
    let sobra = 0; // levanta o corpo inclinado até ele só encostar no chão
    const mexido = (x: number, y: number): Ponto => (pr > 0.002 || pr < -0.002 ? proprio(quem, pr, x, y, f, relogio) : [x, y]);
    const lugar = (x: number, y: number): Ponto => {
      let h = (y - b.chao) / alto;
      const u = entre(h, 0, 1.2);
      x *= 1 + mu * (0.13 * (1 - u) * (1 - u) - 0.09 * u); h -= mu * 0.17 * h * (0.4 + 0.6 * u) + mu * 0.018 * u * Math.cos(x * 2.6);
      y = h * alto; x += this.topo * u * u * 0.9 + 0.006 * Math.sin(relogio * 2.2 + y * 3 + semente);
      x *= 1 + v.amassa * 0.75; y *= 1 - v.amassa;
      return [cx + (cs * x - sn * y) * e, chaoY - (sn * x + cs * y + vy) * e - sobra];
    };
    if (sombra) {
      const s = 1 - entre(v.y, 0, 1) * 0.75;
      ctx.fillStyle = `rgba(0,0,0,${0.2 * s})`; ctx.beginPath(); ctx.ellipse(cx + b.pe[0] * e, chaoY - e * 0.01, Math.max(1, (b.pe[1] + 0.05) * e * s * (1 + v.amassa * 0.6 + mu * 0.1)), e * 0.075 * s, 0, 0, TAU); ctx.fill();
    }
    const cor = `rgb(${b.tinta.join()})`;
    // o corpo, que pode girar por baixo do rosto
    const passos = VOLTA[quem], giro = passos ? ((v.giro + v.proprio) * TAU) / passos : 0, [gs, gc] = [Math.sin(-giro), Math.cos(-giro)];
    const ps = b.ps.map(([x, y]) => lugar(...mexido(gc * x - gs * y, gs * x + gc * y)));
    let baixo = -Infinity;
    for (const q of ps) if (q[1] > baixo) baixo = q[1];
    sobra = baixo - (chaoY - vy * e);
    for (const q of ps) q[1] -= sobra;
    for (const q of this.bolinhas) if (q.r > 0.004 && q.o > 0.01) { // atrás do corpo, para não cobrir os olhos
      const [x, y] = q.presa ? lugar(q.x, q.y) : [cx + q.x * e, chaoY - (q.y - b.chao) * e];
      ctx.globalAlpha = entre(q.o, 0, 1); ctx.fillStyle = cor; ctx.beginPath(); ctx.arc(x, y, q.r * e, 0, TAU); ctx.fill();
    }
    ctx.globalAlpha = 1;
    if (quem === 'pasta' && pr > 0.02) { // a folha sai de trás da pasta
      const s = Math.min(1.1, pr) * 0.52, q = ([[-0.62, 0.2], [-0.62, 0.5 + s], [0.5, 0.42 + s], [0.5, 0.2]] as Ponto[]).map(([x, y]) => lugar(...mexido(x, y)));
      ctx.fillStyle = '#d3ecff'; ctx.strokeStyle = '#d3ecff'; ctx.lineJoin = 'round'; ctx.lineWidth = e * 0.12; ctx.beginPath(); q.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y))); ctx.closePath(); ctx.fill(); ctx.stroke();
    }
    ctx.beginPath(); ctx.moveTo((ps[PONTOS - 1][0] + ps[0][0]) / 2, (ps[PONTOS - 1][1] + ps[0][1]) / 2);
    for (let i = 0; i < PONTOS; i++) { const q = ps[i], r = ps[(i + 1) % PONTOS]; ctx.quadraticCurveTo(q[0], q[1], (q[0] + r[0]) / 2, (q[1] + r[1]) / 2); }
    ctx.closePath(); ctx.fillStyle = cor; ctx.fill();
    ctx.save(); ctx.clip(); ctx.fillStyle = '#fff';
    // o rosto vai junto com o corpo sem entortar; no zero, ele aperta com o corpo
    const [mx, my] = mexido(b.bola[0], b.bola[1]), noOlho = quem === 'zero' ? (x: number, y: number) => lugar(...mexido(x, y)) : (x: number, y: number) => lugar(x + mx - b.bola[0], y + my - b.bola[1]);
    for (const o of this.os) this.olhoEm(ctx, o, noOlho, e / dpr);
    ctx.restore();
  }

  /** Um olho: um traço de ponta redonda desenhado sobre a bola e projetado na tela. */
  private olhoEm(ctx: CanvasRenderingContext2D, o: Olho, lugar: (x: number, y: number) => Ponto, escala: number) {
    if (o.g < 0.03 && o.c < 0.03) return; // a forma sem olhos, de onde um mascote nasce
    const { v, corpo: b, volta: q } = this;
    const pequeno = escala < 24, z = pequeno ? 1.44 : escala < 36 ? 1.34 : 1.28, afasta = pequeno ? 1.26 : 1.16;
    const inteira = q > 0 ? TAU * (1 - (1 - q) * (1 - q) * (3 - 2 * (1 - q))) : 0, vira = entre(v.vira, -1.05, 1.05) + inteira, sobe = entre(v.sobe, -0.8, 0.8);
    const sy = Math.sin(vira), cy = Math.cos(vira), sx = Math.sin(sobe), cx = Math.cos(sobe);
    const g = Math.max(0.02, o.g) * z * 0.5, c = Math.max(0, o.c) * z * 0.5, an = (o.a * Math.PI) / 180, ca = Math.cos(an), sa = Math.sin(an), pts: Ponto[] = [], n = 13;
    const fl = o.k * z * (pequeno ? 1.2 : 1), ab = Math.abs(fl), R = ab > 0.004 && c > 0.01 ? (c * c + ab * ab) / (2 * ab) : 0, meia = R ? 2 * Math.atan2(ab, c) : 0, sg = Math.sign(fl) || 1;
    // o meio do traço e a direção dele, de -1 a 1
    const espinha = (s: number) => (R ? [Math.sin(s * meia) * R, sg * (Math.cos(s * meia) * R - R + ab * 0.5), -sg * Math.sin(s * meia), Math.cos(s * meia)] : [s * c, 0, 0, 1]);
    const altura = v.fecha * v.abre, redondo = entre(Math.round((g * escala) / 4), 12, 64); // olho grande na tela pede mais pontos na ponta
    const por = (x: number, y: number) => pts.push([ca * x - sa * y + o.x * afasta, (sa * x + ca * y) * altura + o.y]);
    for (const lado of [1, -1]) {
      for (let i = 0; i <= n; i++) { const [x, y, dy, dx] = espinha(lado * mix(-1, 1, i / n)); por(x - dy * g * lado, y + dx * g * lado); }
      const [x, y, dy, dx] = espinha(lado), a0 = Math.atan2(dy, dx) + (lado * Math.PI) / 2;
      for (let i = 1; i < redondo; i++) { const a = a0 - (i / redondo) * Math.PI; por(x + Math.cos(a) * g, y + Math.sin(a) * g); }
    }
    let frente = false;
    ctx.beginPath();
    pts.forEach(([x, y], i) => {
      const X = Math.sin(x) * Math.cos(y), Y0 = Math.sin(y), Z0 = Math.cos(x) * Math.cos(y), Z1 = Z0 * cx - Y0 * sx;
      let xx = X * cy + Z1 * sy, yy = Y0 * cx + Z0 * sx;
      if (Z1 * cy - X * sy < 0) { const r = Math.hypot(xx, yy) || 1; xx = (xx / r) * 1.02; yy = (yy / r) * 1.02; } else frente = true;
      const [px, py] = lugar(b.bola[0] + xx * b.bola[2], b.bola[1] + yy * b.bola[3]);
      if (i) ctx.lineTo(px, py); else ctx.moveTo(px, py);
    });
    if (frente) { ctx.closePath(); ctx.fill(); }
  }

  /** Vai direto para o quadro em que a expressão está mais clara, sem animar. */
  posar(e: Expressao, t = (POSE_FIXA[e] ?? 1) / this.f.pressa) {
    if (ehGesto(e)) this.gestoAtual = e; else { this.gestoAtual = null; this.humorAtual = e; }
    this.desde = relogio; this.volta = 0;
    for (let q = 0; q < t; q += 1 / 60) { relogio += 1 / 60; this.pisca = 9; this.piscando = 0; this.proxima = relogio + 9; this.andar(1 / 60); }
    this.desenhar();
  }
}
/** A hora de cada expressão que serve para uma figura parada. */
const POSE_FIXA: Partial<Record<Expressao, number>> = { preocupado: 1.5, comemora: 0.4, cumprimenta: 0.75, ideia: 1.55, surpreso: 0.32, confuso: 0.8, orgulhoso: 0.8, acorda: 0.25, aceno: 0.55, pulo: 0.37, dormindo: 3, pensando: 0.9 };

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
    try { rostos.set(k, c.toDataURL()); } catch { rostos.set(k, ''); }
    m.destruir();
    c.remove();
  }
  return rostos.get(k)!;
}
