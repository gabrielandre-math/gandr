// As expressões. Cada uma diz, a cada instante, onde o corpo e os olhos devem
// estar; quem leva até lá são as molas do motor, e por isso uma passa para a
// outra sem corte. A preparação (abaixar antes de pular, fechar os olhos antes
// de arregalar) está escrita aqui, com a hora de cada pose.
import type { Ficha, Olho, Quem } from './formas';

export interface Pose {
  /** Altura do pulo. */
  y: number;
  /** Achata (positivo) ou estica (negativo). */
  amassa: number;
  gira: number;
  /** Para onde o rosto vira: lado e altura. */
  vira: number;
  sobe: number;
  fecha: number;
  abre: number;
  murcha: number;
  /** O movimento que só ele tem, de -1 a 1. */
  proprio: number;
  /** Volta do corpo por baixo do rosto, para as formas que giram. */
  giro: number;
}
export const NEUTRA: Pose = { y: 0, amassa: 0, gira: 0, vira: 0, sobe: 0, fecha: 1, abre: 1, murcha: 0, proprio: 0, giro: 0 };
/** Uma bolinha solta em volta dele: a ideia, o sono, a festa. */
export interface Bolinha { x: number; y: number; r: number; o: number; /** Acompanha o corpo. */ presa?: boolean }
export interface Instante {
  /** Segundos desde que a expressão começou, no ritmo do mascote. */
  t: number;
  relogio: number;
  semente: number;
  f: Ficha;
  quem: Quem;
  olhar: [number, number];
  /** Ninguém está apontando nada: ele olha para onde quiser. */
  solto: boolean;
  voz: { a: number; forte: boolean };
  mania: { nome: Mania; t: number } | null;
  p: Pose;
  os: [Olho, Olho];
  bolinhas: Bolinha[];
}
export type Mania = 'olha' | 'inclina' | 'proprio' | 'pisca' | 'estica';
export type Humor = 'parado' | 'ouvindo' | 'curioso' | 'pensando' | 'falando' | 'preocupado' | 'dormindo';
export type Gesto = 'cumprimenta' | 'ideia' | 'surpreso' | 'comemora' | 'orgulhoso' | 'confuso' | 'acorda' | 'aceno' | 'pulo';
export type Expressao = Humor | Gesto;
/** Quanto dura cada gesto, em segundos. Depois ele volta para o humor em que estava. */
export const DURACAO: Record<Gesto, number> = { cumprimenta: 2.3, ideia: 2, surpreso: 1.2, comemora: 2.64, orgulhoso: 2.6, confuso: 2.4, acorda: 0.9, aceno: 1.1, pulo: 0.86 };

const seno = Math.sin;
/** O valor da última pose que já começou. */
const em = <T>(t: number, ...ks: [number, T][]): T => { let v = ks[0][1]; for (const [q, x] of ks) if (t >= q) v = x; return v; };
/** Os dois olhos iguais, espelhados. */
const pares = (os: Instante['os'], x: number, m: Partial<Olho>, espelho = 0) => os.forEach((e, i) => Object.assign(e, { x: i ? x : -x, y: 0, k: 0, a: i ? -espelho : espelho }, m));
const bolas = (os: Instante['os'], x: number, g: number) => pares(os, x, { c: 0, g });
const rindo = (os: Instante['os']) => pares(os, 0.31, { c: 0.36, k: 0.13, g: 0.155 });
const lado = (s: Instante) => Math.sign(s.f.mira[0]) || 1;
const sorteio = (n: number) => { const x = seno(n * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };

const JEITOS: Record<Expressao, (s: Instante) => void> = {
  parado(s) {
    const { p, os, f, t, relogio, semente, solto, olhar, mania } = s;
    p.amassa = seno(relogio * 1.9 + semente) * 0.018;
    p.gira = seno(relogio * 0.7 + semente) * 0.022;
    p.vira = solto ? f.mira[0] : olhar[0];
    p.sobe = solto ? f.mira[1] : olhar[1];
    if (!solto) p.gira += -olhar[0] * 0.07;
    if (!mania) return;
    const m = mania.t;
    if (mania.nome === 'olha' && solto) {
      const l = -lado(s);
      p.vira = em(m, [0, l * 0.55], [0.75, l * 0.75], [1.25, -l * 0.6]);
      p.sobe = em(m, [0, 0.1], [0.75, 0.45], [1.25, 0.05]);
      p.gira = em(m, [0, -l * 0.05], [0.75, -l * 0.12], [1.25, l * 0.06]);
    } else if (mania.nome === 'inclina') {
      p.gira = lado(s) * -0.2;
      os[0].g *= 1.22; os[0].c *= 1.1; os[1].g *= 0.82; os[1].c *= 0.8;
    } else if (mania.nome === 'estica') {
      p.amassa = em(m, [0, 0.16], [0.28, -0.2], [1, 0.08], [1.25, 0]);
      p.fecha = em(m, [0, 0.1], [1, 1]);
      p.sobe = em(m, [0, -0.1], [0.28, 0.5], [1, 0.1]);
    } else if (mania.nome === 'proprio') {
      p.proprio = em(m, [0, -0.3], [0.2, 1], [0.95, 0]);
      p.amassa = em(m, [0, 0.12], [0.2, -0.06], [0.95, 0.06], [1.1, 0]);
      p.sobe += 0.12;
    }
    void t;
  },

  ouvindo(s) { // chega mais perto, com os olhos abertos no que está sendo escrito
    const { p, f, t, relogio, solto, olhar } = s;
    p.vira = solto ? f.mira[0] : olhar[0]; p.sobe = solto ? f.mira[1] : olhar[1];
    p.gira = -p.vira * 0.16 + seno(relogio * 1.3) * 0.015; p.abre = 1.2;
    p.amassa = em(t, [0, 0.12], [0.12, -0.13], [0.4, -0.05]) + seno(relogio * 2.2) * 0.012;
  },

  curioso(s) { // cabeça de lado, um olho maior que o outro
    const { p, os, t, relogio, solto, olhar, f } = s;
    p.vira = solto ? f.mira[0] : olhar[0]; p.sobe = (solto ? f.mira[1] : olhar[1]) + 0.05;
    p.gira = -lado(s) * em(t, [0, -0.08], [0.12, 0.24]) + seno(relogio * 1.6) * 0.02;
    p.amassa = em(t, [0, 0.14], [0.12, -0.12], [0.45, -0.05]);
    const [a, b] = lado(s) > 0 ? os : [os[1], os[0]];
    a.g *= 1.35; a.c *= 1.12; b.g *= 0.78; b.c *= 0.72;
  },

  pensando(s) { // quatro poses, cada uma parada um tempo
    const { p, os, t, bolinhas, f } = s;
    const k = Math.floor(t / 1.45) % 4, d = t % 1.45;
    p.vira = [0.62, 0.2, -0.62, -0.15][k]; p.sobe = [0.46, 0.62, 0.46, 0.2][k];
    p.gira = [-0.17, -0.05, 0.17, 0.05][k];
    p.amassa = em(d, [0, 0.07], [0.16, -0.05], [0.4, 0]) + seno(t * 2.6) * 0.012;
    p.proprio = k === 1 ? 0.35 : k === 3 ? -0.3 : 0;
    if (k === 3) pares(os, 0.3, { c: 0.26, g: 0.15 }, -10); // aperta os dois
    else {
      const menor = os[k === 2 ? 0 : 1], maior = os[k === 2 ? 1 : 0];
      menor.c *= 0.4; menor.g *= 0.72; maior.g *= 0.95; maior.c *= 0.85;
    }
    for (let i = 0; i < 3; i++) { // as reticências
      const u = ((t * 0.9 - i * 0.2) % 1.6 + 1.6) % 1.6, o = Math.min(1, u * 8) * Math.min(1, Math.max(0, (1.25 - u) * 6));
      bolinhas.push({ x: f.bola[0] + (i - 1) * 0.27, y: f.alto + 0.26 + 0.09 * seno(Math.min(u * 5, Math.PI)), r: 0.075 * o, o, presa: true });
    }
  },

  falando(s) { // a cada frase, outra pose; os olhos abrem com a voz
    const { p, os, t, relogio, voz, solto, olhar } = s;
    const k = Math.floor(t / 1.7), d = t % 1.7, r = sorteio(k + 3), l = k % 2 ? 1 : -1;
    p.amassa = -voz.a * 0.34 + seno(relogio * 2) * 0.012 + em(d, [0, 0.07], [0.14, 0]);
    p.y = voz.a * 0.1 + (voz.forte ? 0.05 : 0);
    p.abre = 0.9 + voz.a * 1.45 + (voz.forte ? 0.12 : 0);
    p.gira = l * (0.05 + r * 0.13);
    p.vira = solto ? l * (0.2 + r * 0.35) : olhar[0] * 0.95;
    p.sobe = (solto ? 0.1 + r * 0.2 : olhar[1] * 0.8) + voz.a * 0.14;
    if (k % 3 === 1) { os[0].g *= 1.18; os[1].g *= 0.88; }
    if (k % 4 === 2) p.proprio = em(d, [0, -0.2], [0.18, 0.75], [1, 0]);
  },

  preocupado(s) { // susto, e depois murcha e fica olhando para o erro
    const { p, os, t, relogio, bolinhas, f } = s;
    if (t < 0.55) {
      p.y = t > 0.08 && t < 0.26 ? 0.26 : 0; p.amassa = t < 0.08 ? 0.16 : -0.2; p.gira = seno(relogio * 48) * 0.03; p.sobe = 0.05;
      bolas(os, 0.32, 0.4);
      return;
    }
    const k = Math.floor((t - 0.55) / 1.6) % 3, d = (t - 0.55) % 1.6;
    p.murcha = 0.85; p.amassa = 0.05 + seno(relogio * 1.7) * 0.014;
    p.vira = [-0.42, 0.3, -0.38][k]; p.sobe = [-0.2, 0.02, -0.26][k]; p.gira = [0.09, -0.05, 0.07][k];
    if (k === 1 && d < 0.5) p.gira += seno(relogio * 40) * 0.018; // um tremelique
    p.proprio = -0.35;
    pares(os, 0.29, { c: 0.24, g: 0.2, y: 0.02 }, 36);
    const u = (d / 1.6) * 1.25; // a gota escorre
    if (k !== 1 && u < 1) bolinhas.push({ x: f.bola[0] + f.bola[2] * 0.98, y: f.bola[1] + 0.62 - u * u * 0.55, r: 0.085 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },

  dormindo(s) { // vai baixando, dá uma cabeçada e volta
    const { p, os, t, bolinhas, f } = s;
    const d = t % 6.2, cai = Math.min(1, d / 5);
    p.murcha = 0.42; p.amassa = seno(t * 1.15) * 0.055; p.gira = lado(s) * (d < 5 ? 0.05 + cai * cai * 0.16 : -0.03);
    p.vira = f.mira[0] * 0.5; p.sobe = d < 5 ? -0.12 - cai * 0.2 : 0.06;
    pares(os, 0.3, { c: 0.28, g: d >= 5 && d < 5.35 ? 0.17 : 0.105, k: -0.05 });
    for (let i = 0; i < 3; i++) {
      const u = ((t * 0.32 + i / 3) % 1);
      if (t > 0.8) bolinhas.push({ x: f.bola[0] + 0.42 + u * 0.34 + seno(u * 7 + i) * 0.06, y: f.alto - 0.05 + u * 0.62, r: 0.035 + u * 0.075, o: Math.min(1, u * 5) * (1 - u) * 1.3 });
    }
  },

  cumprimenta(s) { // pula para dentro e balança de um lado para o outro
    const { p, os, t } = s;
    if (t < 0.16) { p.amassa = 0.3; p.sobe = -0.1; return; }
    if (t < 0.5) { p.y = 0.34 * s.f.salto; p.amassa = -0.2; bolas(os, 0.3, 0.38); p.proprio = 0.6; return; }
    const k = Math.floor((t - 0.5) / 0.27);
    p.gira = k < 6 ? (k % 2 ? -0.26 : 0.26) : 0; p.proprio = k < 6 ? (k % 2 ? -0.8 : 0.8) : 0; p.sobe = 0.16;
    p.amassa = seno((t - 0.5) * 23) * 0.05;
    if (t < 2) rindo(os);
  },

  ideia(s) { // aperta, estoura e olha para a bolinha que apareceu
    const { p, os, t, bolinhas, f } = s;
    if (t < 0.32) { p.amassa = 0.24; p.fecha = 0.08; p.sobe = -0.22; p.gira = 0.05; p.proprio = -0.5; return; }
    const d = t - 0.32;
    if (d < 0.36) { p.y = 0.26 * f.salto; p.amassa = -0.24; bolas(os, 0.32, 0.44); p.sobe = 0.4; }
    else { p.amassa = em(d, [0.36, 0.14], [0.5, -0.05]); p.gira = -0.1; p.sobe = 0.52; p.vira = 0.15; if (d > 0.95) rindo(os); else bolas(os, 0.3, 0.34); }
    p.proprio = d < 1.1 ? 1 : 0;
    const u = Math.min(1, d / 0.16), quica = d < 0.7 ? Math.abs(seno(d * 9)) * 0.34 * (1 - d / 0.7) : 0;
    bolinhas.push({ x: f.bola[0], y: f.alto + 0.28 + quica + Math.max(0, 1 - d * 5) * -0.3, r: 0.15 * u * (d > 1.45 ? Math.max(0, 1 - (d - 1.45) * 7) : 1), o: 1, presa: true });
  },

  surpreso(s) {
    const { p, os, t, olhar, solto } = s;
    if (t < 0.09) { p.amassa = 0.2; p.fecha = 0.1; return; }
    if (t < 0.46) { p.y = t < 0.3 ? 0.3 * s.f.salto : 0; p.amassa = -0.24; bolas(os, 0.35, 0.47); p.sobe = 0.08; return; }
    p.amassa = em(t, [0.46, 0.13], [0.6, 0]); p.vira = solto ? 0 : olhar[0]; p.sobe = solto ? 0.1 : olhar[1];
    bolas(os, 0.32, em(t, [0.46, 0.27], [0.85, 0.35]));
  },

  comemora(s) { // três pulos; no primeiro, os olhos dão a volta inteira
    const { p, os, t, bolinhas, f } = s;
    const c = t % 0.88, n = Math.floor(t / 0.88), no = 0.17, ar = 0.5, l = n % 2 ? -1 : 1;
    if (c < no) p.amassa = 0.27;
    else if (c < no + ar) { const q = (c - no) / ar; p.y = 4 * q * (1 - q) * 0.38 * f.salto; p.amassa = -0.2 * Math.cos(q * Math.PI); }
    else p.amassa = 0.2;
    p.gira = c >= no && c < no + ar ? l * 0.17 : l * 0.05; p.sobe = 0.14; p.proprio = c >= no * 0.6 && c < no + ar ? l : 0; p.giro = n + (c > no ? 1 : 0);
    rindo(os);
    const u = (c - no) / 0.62;
    if (u > 0 && u < 1) for (let i = 0; i < 7; i++) {
      const a = (i / 7) * Math.PI * 1.25 - 0.4 + sorteio(i + n * 9) * 0.3, r = 0.85 + (1 - (1 - u) * (1 - u)) * (0.45 + sorteio(i * 3 + n) * 0.3);
      bolinhas.push({ x: f.bola[0] + Math.cos(a) * r, y: 0.15 + seno(a) * r * 0.95 - u * u * 0.3, r: (0.045 + sorteio(i + 5) * 0.05) * (1 - u * u), o: 1 });
    }
  },

  confuso(s) { // um olho redondo, o outro num traço; troca o lado da cabeça
    const { p, os, t, relogio } = s;
    const l = t < 1.15 ? 1 : -1, d = t < 1.15 ? t : t - 1.15;
    p.gira = l * em(d, [0, -0.05], [0.12, 0.25]); p.vira = l * -0.2 + seno(relogio * 5) * 0.05; p.sobe = 0.2;
    p.amassa = em(d, [0, 0.12], [0.12, -0.08], [0.4, 0]); p.proprio = l * -0.5;
    const [a, b] = l > 0 ? os : [os[1], os[0]];
    Object.assign(a, { x: a === os[0] ? -0.3 : 0.3, y: 0.06, c: 0, g: 0.4, k: 0, a: 0 });
    Object.assign(b, { x: b === os[0] ? -0.3 : 0.3, y: -0.03, c: 0.26, g: 0.15, k: 0, a: l * 16 });
  },

  orgulhoso(s) { // peito para cima, olhos fechados e dois acenos
    const { p, os, t } = s;
    if (t < 0.2) { p.amassa = 0.2; p.sobe = -0.15; return; }
    const d = t - 0.2;
    p.amassa = em(d, [0, -0.17], [0.7, -0.02], [0.86, -0.15], [1.2, -0.02], [1.36, -0.15]); p.murcha = -0.35;
    p.sobe = em(d, [0, 0.44], [0.7, 0.2], [0.86, 0.44], [1.2, 0.2], [1.36, 0.44]); p.vira = lado(s) * 0.3; p.gira = -lado(s) * 0.1; p.proprio = 0.8;
    pares(os, 0.3, { c: 0.34, g: 0.145, k: -0.13 });
  },

  acorda(s) {
    const { p, os, t, relogio } = s;
    p.fecha = em(t, [0, 0.3], [0.12, 1], [0.34, 0.08], [0.44, 1]); p.amassa = em(t, [0, 0.12], [0.12, -0.17], [0.5, 0.04], [0.65, 0]);
    if (t > 0.12) { p.gira = t < 0.5 ? seno(relogio * 34) * 0.05 : 0; bolas(os, 0.3, 0.32); }
  },

  aceno(s) { // terminou de explicar: confirma com a cabeça
    const { p, os, t } = s;
    p.sobe = em(t, [0, 0.35], [0.14, -0.34], [0.4, 0.26], [0.6, -0.05], [0.75, 0.15]); p.amassa = em(t, [0, -0.08], [0.14, 0.17], [0.4, -0.1], [0.6, 0.06], [0.75, 0]);
    if (t > 0.3) rindo(os);
  },

  pulo(s) { // um pulo só, sem festa
    const { p, os, t, f } = s, no = 0.13, ar = 0.48;
    if (t < no) p.amassa = 0.28;
    else if (t < no + ar) { const q = (t - no) / ar; p.y = 4 * q * (1 - q) * 0.4 * f.salto; p.amassa = -0.22 * Math.cos(q * Math.PI); }
    else p.amassa = 0.18;
    p.sobe = 0.16; p.proprio = t >= no && t < no + ar ? 0.9 : 0;
    rindo(os);
  },
};
export const EXPRESSOES = Object.keys(JEITOS) as Expressao[];
export const encenar = (qual: Expressao, s: Instante) => JEITOS[qual](s);
export const ehGesto = (e: Expressao): e is Gesto => e in DURACAO;

// ===== o movimento que é só dele =================================================================
/** Quantos passos iguais cada forma tem numa volta: o asterisco e o sinal de soma giram sem parecer tortos. */
export const VOLTA: Partial<Record<Quem, number>> = { astro: 5, mais: 4 };

const suave = (x: number, a: number, b: number) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
/** Mexe um ponto do contorno (ou do olho) conforme a forma. `v` vai de -1 a 1 e pode passar um pouco, pela mola. */
export function proprio(quem: Quem, v: number, x: number, y: number, f: Ficha, relogio: number): [number, number] {
  switch (quem) {
    case 'broto': { // o rabinho da vírgula abana
      const w = suave(-y, 0.25, 1) * suave(-x, -0.35, 0.5), a = v * 0.55 * w, px = 0.1, py = -0.35, c = Math.cos(a), s = seno(a);
      return [px + (x - px) * c - (y - py) * s, py + (x - px) * s + (y - py) * c];
    }
    case 'balao': { // enche de ar, e a ponta balança
      const w = suave(-y, 0.55, 1.05);
      return [x * (1 + 0.13 * v * (1 - w)) + w * v * 0.22, (y - f.chao) * (1 + 0.1 * v) + f.chao];
    }
    case 'seta': { // dá uma estocada para onde aponta
      const d = (-x + y) * 0.7071, k = 0.2 * v * (0.35 + suave(d, -0.4, 1.5));
      return [x - k, y + k];
    }
    case 'zero': { // o 0 vira 1
      const w = Math.max(-0.35, Math.min(1.15, v));
      return [x * (1 - 0.4 * w), f.chao + (y - f.chao) * (1 + 0.1 * w)];
    }
    case 'pilha': { // os discos escorregam e se empilham de novo
      const n = suave(y, 0.22, 0.4) + suave(y, -0.42, -0.2); // 0 embaixo, 2 em cima
      return [x + v * (n === 1 ? -0.16 : n > 1 ? -0.16 + (n - 1) * 0.4 : -0.16 * n), y + Math.max(0, v) * 0.12 * Math.max(0, n - 1)];
    }
    case 'degrau': // um bloco sobe e o outro desce, como quem sobe escada
      return [x, y + v * 0.13 * (1 - 2 * suave(x, -0.45, 0.45)) + Math.abs(v) * 0.13];
    case 'gomo': { // gelatina
      const h = (y - f.chao) / (f.alto - f.chao);
      return [x * (1 + 0.1 * v * seno(h * 5 + relogio * 9)) + 0.13 * v * h * seno(relogio * 13), y * (1 + 0.1 * v * seno(relogio * 11))];
    }
    case 'pasta': { // a frente deita e a folha aparece atrás
      const h = suave(y, f.chao, f.alto);
      return [x * (1 + 0.05 * v * h), y - Math.max(0, v) * 0.13 * h];
    }
    default: return [x, y];
  }
}
