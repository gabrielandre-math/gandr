// As expressões. Cada uma diz, a cada instante, onde o corpo, as partes soltas
// e os olhos devem estar; quem leva até lá são as molas do motor, e por isso
// uma passa para a outra sem corte. Os olhos e a postura dizem a emoção. O que
// o corpo faz com ela é de cada um, em ATUA.
import { ATOS, COMUNS } from './atos';
import type { Ficha, Olho, Quem } from './formas';

export interface Pose {
  /** Para o lado, a partir do meio. */
  x: number;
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
  /** O zero que vira um, o balão que enche, a pasta que abre: de -1 a 1. */
  proprio: number;
  /** Voltas do corpo por baixo do rosto, contadas em passos da forma. */
  giro: number;
  /** Dobra a coluna para um lado, com o pé no lugar. */
  curva: number;
  /** Tomba o corpo inteiro em volta do meio dele, em radianos. */
  rola: number;
  /** Gira em pé, em voltas: no meio da volta ele está de costas. */
  roda: number;
  /** Enrola até virar uma bola, de 0 a 1. */
  bola: number;
  /** O alto achata com um peso em cima, de 0 a 1. */
  chapa: number;
  /** Para que lado o corpo está virado: 0 é o desenho dele, 1 é o espelho. */
  rumo: number;
  /** A folha da pasta: quanto sai, a inclinação e o quanto vai para o lado. */
  papel: number;
  papelGira: number;
  papelX: number;
  /** Quanto do corpo está abaixo da linha do chão, de 0 a 1: ele surge e some por ali. */
  fundo: number;
  /** Estica até virar uma barra baixa, do tamanho de um recuo, de 0 a 1. */
  barra: number;
  /** Quantas peças da pilha aparecem. */
  pecas: number;
  /** 1: o corpo rola e o rosto continua de pé. */
  nivel: number;
}
export const NEUTRA: Pose = { x: 0, y: 0, amassa: 0, gira: 0, vira: 0, sobe: 0, fecha: 1, abre: 1, murcha: 0, proprio: 0, giro: 0, curva: 0, rola: 0, roda: 0, bola: 0, chapa: 0, rumo: 0, papel: 0, papelGira: 0, papelX: 0, fundo: 0, barra: 0, pecas: 3, nivel: 0 };
/** Onde uma parte solta deve estar: ângulo e deslocamento. */
export interface Solta { a: number; x: number; y: number }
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
  ps: Solta[];
  bolinhas: Bolinha[];
  /** A cara de agora. Quando ela muda, os olhos fecham, trocam de forma fechados e abrem. */
  cara: string;
  /** A pose já diz onde o corpo está a cada instante: as molas ficam só para as partes soltas. */
  direto: boolean;
}
export type Mania = 'olha' | 'inclina' | 'propria' | 'pisca';
export type Humor = 'parado' | 'ouvindo' | 'curioso' | 'pensando' | 'falando' | 'preocupado' | 'dormindo';
export type Gesto = 'cumprimenta' | 'ideia' | 'surpreso' | 'comemora' | 'orgulhoso' | 'confuso' | 'acorda' | 'aceno' | 'pulo';
export type Expressao = Humor | Gesto;
/** Quanto dura cada gesto, em segundos. Depois ele volta para o humor em que estava. */
export const DURACAO: Record<Gesto, number> = { cumprimenta: 2.4, ideia: 2.3, surpreso: 1.5, comemora: 2.8, orgulhoso: 3.2, confuso: 2.7, acorda: 1.2, aceno: 1.1, pulo: 0.9 };
/** Quantos passos iguais cada forma tem numa volta: o asterisco gira um quinto e parece o mesmo. */
export const VOLTA: Partial<Record<Quem, number>> = { astro: 5, mais: 4, zero: 1, broto: 1 };
/** Quanto dura uma mania. */
export const DURA_MANIA = 2.4;

const seno = Math.sin, PI = Math.PI;
/** O valor da última pose que já começou. */
const em = (t: number, ...ks: [number, number][]) => { let v = ks[0][1]; for (const [q, x] of ks) if (t >= q) v = x; return v; };
/** Um pulo: sobe e desce entre `a` e `a + d`. */
const pulo = (t: number, a: number, d: number) => { const u = (t - a) / d; return u > 0 && u < 1 ? 4 * u * (1 - u) : 0; };
/** Vai de 0 a 1 entre `a` e `b`, devagar nas pontas. */
const vai = (t: number, a: number, b: number) => { const u = Math.min(1, Math.max(0, (t - a) / (b - a))); return u * u * (3 - 2 * u); };
/** Um balanço que perde força. */
const balanca = (t: number, hz: number, freio: number) => (t > 0 ? seno(t * hz * 2 * PI) * Math.exp(-t * freio) : 0);
const lado = (s: Instante) => Math.sign(s.f.mira[0]) || 1;
const sorteio = (n: number) => { const x = seno(n * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };

// ===== os olhos ==================================================================================
// A emoção mexe no olho que ele já tem: o balão continua com parênteses, a seta com
// as barras, o sinal de mais com um ponto e um traço.
type Par = [Partial<Olho>, Partial<Olho>];
const par = (x: number, m: Partial<Olho>, n: Partial<Olho> = m): Par => [{ x: -x, y: 0, a: 0, ...m }, { x, y: 0, a: 0, ...n }];
export interface Olhar { feliz: Par; calmo: Par; sono: Par; medo: Par }
const OLHOS: Record<Quem, Olhar> = {
  broto: { feliz: par(0.35, { c: 0.32, k: 0.13, g: 0.16 }), calmo: par(0.29, { c: 0.3, k: -0.11, g: 0.14 }), sono: par(0.29, { c: 0.28, k: -0.03, g: 0.09 }), medo: par(0.27, { c: 0.16, g: 0.23, k: 0, a: 52 }, { c: 0.16, g: 0.23, k: 0, a: -52 }) },
  balao: { feliz: par(0.39, { c: 0.38, k: 0.18, g: 0.16 }), calmo: par(0.38, { c: 0.38, k: -0.16, g: 0.14 }), sono: par(0.32, { c: 0.4, k: -0.08, g: 0.1 }), medo: par(0.35, { c: 0.32, g: 0.16, k: 0.08, a: 34 }, { c: 0.32, g: 0.16, k: 0.08, a: -34 }) },
  astro: { feliz: par(0.33, { c: 0.38, k: 0.15, g: 0.18, y: 0.03 }, { c: 0.23, k: 0.1, g: 0.125, y: -0.03 }), calmo: par(0.3, { c: 0.4, k: -0.12, g: 0.17, y: 0.02 }, { c: 0.23, k: -0.09, g: 0.125, y: -0.05 }), sono: par(0.3, { c: 0.38, k: -0.03, g: 0.11 }, { c: 0.18, k: -0.02, g: 0.11, y: -0.04 }), medo: par(0.28, { c: 0.32, g: 0.2, k: 0, a: 42 }, { c: 0.14, g: 0.2, k: 0, a: -42, y: -0.04 }) },
  seta: { feliz: par(0.3, { c: 0.28, k: 0.11, g: 0.15, a: 14 }), calmo: par(0.29, { c: 0.28, k: -0.1, g: 0.13, a: 14 }), sono: par(0.25, { c: 0.3, k: 0, g: 0.085, a: 5 }), medo: par(0.24, { c: 0.26, g: 0.15, k: 0, a: 38 }, { c: 0.26, g: 0.15, k: 0, a: -30 }) },
  zero: { feliz: par(0.32, { baixo: 0.52, g: 0.41 }), calmo: par(0.31, { cima: 0.56 }), sono: par(0.31, { c: 0.2, k: -0.02, g: 0.11 }), medo: par(0.33, { g: 0.31, cima: 0.34, cai: 0.6 }, { g: 0.31, cima: 0.34, cai: -0.6 }) },
  pilha: { feliz: par(0.37, { c: 0.32, k: 0.1, g: 0.16 }), calmo: par(0.34, { c: 0.3, k: -0.05, g: 0.12 }), sono: par(0.34, { c: 0.3, k: 0, g: 0.08 }), medo: par(0.31, { c: 0.24, g: 0.16, k: 0, a: 28 }, { c: 0.24, g: 0.16, k: 0, a: -28 }) },
  mais: { feliz: par(0.33, { baixo: 0.5, g: 0.42 }, { c: 0.3, k: 0.12, g: 0.17 }), calmo: par(0.31, { cima: 0.55 }, { c: 0.28, k: -0.08, g: 0.15 }), sono: par(0.31, { c: 0.18, k: 0, g: 0.13 }, { c: 0.28, k: 0, g: 0.1 }), medo: par(0.31, { g: 0.32, cima: 0.34, cai: 0.6 }, { c: 0.24, g: 0.17, k: 0, a: -32 }) },
  degrau: { feliz: par(0.36, { c: 0.28, k: 0.12, g: 0.19, y: 0.13 }, { c: 0.28, k: 0.12, g: 0.19, y: -0.13 }), calmo: par(0.35, { c: 0.28, k: -0.09, g: 0.15, y: 0.13 }, { c: 0.28, k: -0.09, g: 0.15, y: -0.13 }), sono: par(0.35, { c: 0.26, k: 0, g: 0.1, y: 0.1 }, { c: 0.26, k: 0, g: 0.1, y: -0.16 }), medo: par(0.33, { c: 0.24, g: 0.2, k: 0, a: 46, y: 0.1 }, { c: 0.24, g: 0.2, k: 0, a: -46, y: -0.12 }) },
  gomo: { feliz: par(0.38, { c: 0.38, k: -0.21, g: 0.17 }), calmo: par(0.34, { c: 0.34, k: 0.13, g: 0.14 }), sono: par(0.32, { c: 0.32, k: -0.03, g: 0.09 }), medo: par(0.3, { c: 0.28, g: 0.15, k: 0.07, a: 26 }, { c: 0.28, g: 0.15, k: 0.07, a: -26 }) },
  pasta: { feliz: par(0.39, { c: 0.3, k: 0.12, g: 0.19 }), calmo: par(0.38, { c: 0.26, k: -0.09, g: 0.15 }), sono: par(0.38, { c: 0.26, k: 0, g: 0.095 }), medo: par(0.36, { c: 0.18, g: 0.2, k: 0, a: 54 }, { c: 0.18, g: 0.2, k: 0, a: -54 }) },
};
export const pinta = (s: Instante, qual: keyof Olhar) => { s.cara = qual; (OLHOS[s.quem] ?? OLHOS.broto)[qual].forEach((m, i) => Object.assign(s.os[i], s.f.olhos[i], m)); };
/** Só um dos olhos: a piscadela, ou abrir um para espiar. */
export const umOlho = (s: Instante, i: 0 | 1, qual: keyof Olhar | 'aberto') => { s.cara += `${i}${qual}`; Object.assign(s.os[i], s.f.olhos[i], qual === 'aberto' ? {} : (OLHOS[s.quem] ?? OLHOS.broto)[qual][i]); };
/** Arregala o olho que ele tem. `k` de 0 a 1. */
export const arregala = (s: Instante, quanto = 1) => s.os.forEach((o) => {
  let k = quanto;
  const fundo = s.quem === 'gomo'; // o olho em ‿ abre e fica redondo
  if (fundo) k = Math.min(1.1, k * 1.6); else if (s.quem === 'zero') k *= 0.7; // o do zero já é grande
  o.g += (fundo ? 0.2 : 0.09 + o.g * 0.28) * k; o.c *= fundo ? 1 - 0.85 * k : 1 + 0.12 * k; o.k *= 1 - (fundo ? 0.9 : 0.35) * k; o.x *= 1 + (Math.abs(o.a) > 30 && Math.abs(o.a) < 60 ? 0.42 : s.quem === 'mais' ? 0.32 : 0.15) * k;
});
/** Aperta um olho: a pílula em pé vira uma bolinha, o redondo encolhe e desce a pálpebra e o traço afina. */
export const aperta = (o: Olho, k: number) => { if (o.c < 0.08) { o.g *= 1 - 0.2 * k; o.cima = 0.28 * k; } else if (Math.abs(o.a) > 60 && !o.k) { o.c *= 1 - 0.72 * k; o.g *= 1 - 0.1 * k; } else { o.g *= 1 - 0.3 * k; o.c *= 1 - 0.18 * k; } };
/** Um olho maior, o outro apertado. `n` é o que cresce. */
export const desigual = (s: Instante, n: 0 | 1, k = 1) => {
  const a = s.os[n], b = s.os[1 - n];
  a.g *= 1 + 0.32 * k; a.c *= 1 + 0.12 * k; a.y += 0.07 * k; b.y -= 0.05 * k;
  aperta(b, k);
};

// ===== o que cada corpo faz ======================================================================
type Cena = (s: Instante, t: number) => void;
interface Atuacao {
  /** Respiração: vezes por segundo e tamanho. */
  folego: [number, number];
  /** Segundos entre uma piscada e outra, no mínimo e no máximo. */
  pisca: [number, number];
  oi: Cena; ideia: Cena; susto: Cena; festa: Cena; orgulho: Cena; duvida: Cena; pensa: Cena; medo: Cena; sono: Cena; mania: Cena;
}
/** Todas as partes de uma vez. */
export const todas = (s: Instante, f: (q: Solta, i: number) => void) => s.ps.forEach(f);
/** Mexe uma parte do jeito que ela se mexe: o disco e a gelatina deslizam, o bloco sobe e o resto dobra. */
export const mexe = (s: Instante, i: number, v: number) => { const q = s.ps[i]; if (s.quem === 'pilha' || s.quem === 'gomo') q.x += v * 0.55; else if (s.quem === 'degrau') q.y += Math.abs(v) * 0.5; else q.a += v; };
/** Empurra um braço para fora ou para dentro, na direção em que ele aponta. */
export const estica = (s: Instante, i: number, quanto: number) => { const a = PI / 2 - (i * 2 * PI) / s.ps.length; s.ps[i].x += Math.cos(a) * quanto; s.ps[i].y += seno(a) * quanto; };

export const ATUA: Record<Quem, Atuacao> = {
  // esperto: tudo passa pelo rabinho
  broto: {
    folego: [0.34, 1], pisca: [2, 4.6],
    oi(s, t) {
      const { p, ps } = s, abana = vai(t, 0.35, 0.5) * (1 - vai(t, 1.95, 2.25));
      p.amassa = em(t, [0, 0.2], [0.14, -0.14], [0.42, 0.1], [0.55, 0]); p.y = pulo(t, 0.14, 0.32) * 0.2;
      ps[0].a = abana * seno(t * 25) * 0.95; p.gira = abana * (0.1 + seno(t * 25 + 1.9) * 0.045); ps[1].a = -abana * 0.1;
    },
    ideia(s, t) {
      const { p, ps } = s;
      ps[0].a = em(t, [0, -0.36], [0.36, 0.6], [1.3, 0.1]); p.amassa = em(t, [0, 0.24], [0.36, -0.2], [0.72, -0.1], [1.5, 0]);
      p.y = pulo(t, 0.36, 0.4) * 0.3; p.gira = em(t, [0, 0.12], [0.36, -0.12], [1.3, 0]);
    },
    susto(s, t) { const { p, ps } = s; p.y = pulo(t, 0.08, 0.42) * 0.42; p.amassa = em(t, [0, 0.16], [0.08, -0.24], [0.5, 0.12], [0.66, -0.03]); ps[0].a = em(t, [0, 0], [0.08, 0.95], [0.75, 0.2]); p.x = em(t, [0, 0], [0.08, 0.1], [0.9, 0]); },
    festa(s, t) { // corre atrás do rabo, uma volta em cada pulo
      const { p, ps } = s, n = Math.min(2, Math.floor(t / 0.9)), c = t - n * 0.9;
      p.amassa = c < 0.16 ? 0.24 : c < 0.68 ? -0.13 : 0.12; p.y = pulo(c, 0.16, 0.52) * [0.34, 0.44, 0.3][n];
      p.giro = -(n < 2 ? n + vai(c, 0.06, 0.88) : 2); ps[0].a = c < 0.16 ? -0.3 : 0.35 + (n === 2 ? seno(t * 26) * 0.5 : 0);
    },
    orgulho(s, t) { const { p, ps } = s; p.amassa = em(t, [0, 0.16], [0.22, -0.18]); p.gira = em(t, [0, 0], [0.22, 0.13]); ps[1].a = -0.16; ps[0].a = 0.3 + seno(t * 3.4) * 0.28; },
    duvida(s, t) { const { p, ps } = s; p.gira = em(t, [0, 0.06], [0.14, -0.27], [1.3, 0.2]); ps[0].a = em(t, [0, 0], [0.24, 0.8], [1.42, -0.7]); ps[1].a = em(t, [0.1, -0.2], [1.36, 0.18]); },
    pensa(s, t) { s.ps[0].a = seno(t * 1.8) * 0.3; },
    medo(s, t) { s.ps[0].a = -0.5 + seno(t * 38) * 0.03; s.ps[1].a = 0.16; }, // o rabo entre as pernas
    sono(s, t) { s.ps[0].a = -0.25 + seno(t * 0.9) * 0.12; s.ps[1].a = -0.2 * vai(t % 6.2, 0, 5); },
    mania(s, t) { // repara no próprio rabo
      const { p, ps } = s, ve = t > 0.2 && t < 1.7;
      if (ve) { p.vira = -0.48; p.sobe = -0.16; p.gira = 0.1; }
      ps[0].a = em(t, [0, 0], [0.5, 0.7], [0.7, 0], [1.05, 0.75], [1.25, 0]);
      if (t > 1.7) { p.sobe = 0.12; pinta(s, 'feliz'); }
    },
  },
  // calmo e cheio de ar
  balao: {
    folego: [0.2, 1.7], pisca: [3.4, 6.6],
    oi(s, t) {
      const { p, ps, bolinhas, f } = s;
      p.proprio = vai(t, 0, 0.55) * 0.9 - vai(t, 0.62, 0.8) * 1.05 + vai(t, 1.2, 1.7) * 0.15; p.amassa = em(t, [0, -0.02], [0.62, 0.08], [0.95, 0]);
      p.gira = t > 0.62 ? balanca(t - 0.62, 1.05, 0.9) * 0.2 : -0.05; ps[0].a = t > 0.62 ? balanca(t - 0.8, 1.05, 0.7) * 0.6 : 0.2;
      for (let i = 0; i < 3; i++) { const u = (t - 0.62 - i * 0.3) / 0.95; if (u > 0 && u < 1) bolinhas.push({ x: -0.98 - u * 0.42 - i * 0.05, y: f.chao + 0.25 + u * (1.02 - i * 0.24), r: (0.06 + i * 0.022) * Math.min(1, u * 7) * Math.min(1, (1 - u) * 3), o: 1 }); }
    },
    ideia(s, t) { // enche até sair do chão
      const { p, ps } = s;
      p.proprio = em(t, [0, -0.7], [0.36, 1], [1.45, 0]); p.amassa = em(t, [0, 0.14], [0.36, -0.05], [1.55, 0.13], [1.7, 0]);
      p.y = vai(t, 0.36, 0.8) * (1 - vai(t, 1.3, 1.52)) * (0.36 + seno(t * 6) * 0.03); ps[0].a = seno(t * 5) * 0.4 * vai(t, 0.4, 0.8) * (1 - vai(t, 1.5, 1.9));
    },
    susto(s, t) { const { p, ps } = s; p.proprio = em(t, [0, -1.25], [0.34, 0.35], [0.7, 0]); p.amassa = em(t, [0, -0.1], [0.34, -0.12], [0.8, 0]); p.x = em(t, [0, 0.07], [0.5, 0]); ps[0].a = em(t, [0, -0.12], [0.4, 0.2], [0.8, 0]); },
    festa(s, t) { // quica devagar, de um lado para o outro
      const { p, ps } = s, n = Math.min(1, Math.floor(t / 1.28)), c = t - n * 1.28, l = n ? 1 : -1, fim = t > 2.5;
      p.y = pulo(c, 0.2, 0.98) * 0.52; p.amassa = c < 0.2 ? 0.2 : fim ? 0.1 : -0.04; p.proprio = c < 0.2 ? -0.4 : 0.55; p.x = fim ? 0 : l * 0.13; p.gira = fim ? 0 : -l * 0.2; ps[0].a = l * 0.55 * seno(c * 5);
    },
    orgulho(s, t) { const { p, ps } = s; p.proprio = vai(t, 0.1, 1) * 1.15 * (1 - vai(t, 2.7, 3.1)); p.gira = 0.05 * seno(t * 1.7); p.amassa = -0.07; ps[0].a = 0.32; ps[0].y = 0.05; },
    duvida(s, t) { const { p, ps } = s; p.gira = em(t, [0, 0.19], [1.35, -0.17]); ps[0].a = seno(t * 4.6) * 0.65; p.proprio = -0.3; },
    pensa(s, t) { s.p.proprio = seno(t * 1.35) * 0.4; s.ps[0].a = seno(t * 1.35 - 0.8) * 0.3; },
    medo(s, t) { s.p.proprio = -0.6 + seno(t * 2.4) * 0.08; s.ps[0].a = 0.45; s.ps[0].y = 0.03; },
    sono(s, t) { s.p.proprio = seno(t * 1.15) * 0.75; s.ps[0].a = seno(t * 1.15 - 0.9) * 0.25; },
    mania(s, t) { // soluço
      const { p, ps } = s, dois = t > 1.05, c = dois ? t - 1.05 : t;
      p.proprio = em(c, [0, -0.35], [0.22, 0.95], [0.42, 0]); p.y = pulo(c, 0.22, 0.24) * 0.1; ps[0].a = c > 0.22 ? balanca(c - 0.22, 2.2, 3) * 0.7 : 0;
      if (c > 0.22 && c < 0.6) arregala(s, 0.6); if (!dois && t > 0.62) p.vira = -0.3;
    },
  },
  // animado: cinco braços, cada um na hora dele
  astro: {
    folego: [0.42, 1], pisca: [1.4, 3.6],
    oi(s, t) { // acena com o braço da direita
      const { p, ps } = s, on = vai(t, 0.2, 0.4) * (1 - vai(t, 1.95, 2.25));
      p.amassa = em(t, [0, 0.17], [0.18, -0.08], [0.45, 0]); p.gira = on * 0.16; ps[1].a = on * (0.14 + seno(t * 17) * 0.36); estica(s, 1, on * 0.14); ps[0].a = on * 0.14; ps[2].a = -on * 0.16; ps[4].a = on * 0.12; p.x = -on * 0.05;
    },
    ideia(s, t) { // encolhe os braços e solta um por um
      const { p } = s;
      todas(s, (_, i) => estica(s, i, t < 0.36 ? -0.17 : t < 1.5 ? (t > 0.36 + i * 0.07 ? 0.2 : -0.17) : 0));
      p.y = pulo(t, 0.4, 0.42) * 0.32; p.amassa = em(t, [0, 0.12], [0.36, -0.06], [1.5, 0]); p.giro = t < 0.36 ? -0.16 : 0;
    },
    susto(s, t) { const { p } = s; todas(s, (q, i) => { estica(s, i, em(t, [0, -0.14], [0.08, 0.27], [0.75, 0.06])); q.a = t > 0.08 && t < 0.8 ? seno(t * 52 + i * 2) * 0.05 : 0; }); p.y = pulo(t, 0.08, 0.36) * 0.26; p.amassa = em(t, [0, 0.1], [0.08, -0.1], [0.5, 0.07], [0.65, 0]); },
    festa(s, t) { // estrela para um lado e para o outro
      const { p } = s, v = vai(t, 0.12, 0.98) - vai(t, 1.24, 2.1);
      p.x = -0.24 + v * 0.48; if (t < 0.1) p.x = -0.1; if (t > 2.2) p.x = 0;
      p.giro = -v * 2; p.y = (pulo(t, 0.14, 0.42) + pulo(t, 0.56, 0.42) + pulo(t, 1.26, 0.42) + pulo(t, 1.68, 0.42)) * 0.17; p.amassa = t > 2.2 && t < 2.36 ? 0.15 : 0;
      if (t > 2.3) todas(s, (_, i) => estica(s, i, 0.15));
    },
    orgulho(s, t) { const { p, ps } = s; p.amassa = -0.08; p.gira = -0.07 + seno(t * 2.2) * 0.04; ps[1].a = -0.27; ps[4].a = 0.27; ps[2].a = 0.08; ps[3].a = -0.08; estica(s, 0, 0.13 * vai(t, 0.1, 0.5)); },
    duvida(s, t) { const { p, ps } = s; p.gira = em(t, [0, -0.2], [1.35, 0.18]); ps[0].a = em(t, [0, 0.12], [1.35, -0.12]) + seno(t * 15) * 0.09 * vai(t, 0.25, 0.5); ps[1].a = 0.1; ps[4].a = -0.1; }, // coça a cabeça
    pensa(s, t) { const k = Math.floor(t * 1.4) % 5; todas(s, (_, i) => { if (i === k) estica(s, i, 0.11); }); }, // conta nos dedos
    medo(s, t) { todas(s, (q, i) => { estica(s, i, -0.07); q.a = [0, -0.15, 0.08, -0.08, 0.15][i] + seno(t * 33 + i) * 0.02; }); },
    sono(s, t) { const { ps } = s; ps[0].a = 0.3 * vai(t % 6.2, 0, 5); ps[1].a = -0.3 + seno(t * 1.15) * 0.05; ps[4].a = 0.3 - seno(t * 1.15) * 0.05; },
    mania(s, t) { todas(s, (q, i) => { const u = t - 0.15 - i * 0.16, w = u > 0 && u < 0.36 ? seno((u / 0.36) * PI) : 0; estica(s, i, w * 0.24); q.a = w * 0.16; }); s.p.gira = seno(t * 2.6) * 0.06; }, // uma ola nos braços
  },
  // rápida e precisa, como um clique
  seta: {
    folego: [0.5, 0.7], pisca: [1.6, 3.4],
    oi(s, t) { // dois cliques
      const { p, ps, bolinhas } = s, c = t < 0.95 ? t : t - 0.95, bate = c > 0.2 && c < 0.34 && t < 1.7;
      p.x = c < 0.2 ? 0.1 : bate ? -0.2 : 0; p.y = bate ? 0.12 : 0; p.amassa = c < 0.2 && t < 1.7 ? 0.12 : 0; p.gira = c < 0.2 ? -0.07 : bate ? 0.05 : 0; ps[0].x = bate ? -0.12 : 0; ps[0].y = bate ? 0.12 : 0;
      const u = (c - 0.26) / 0.42;
      if (u > 0 && u < 1 && t < 1.7) for (let i = 0; i < 3; i++) { const a = PI * (0.5 + i * 0.25); bolinhas.push({ x: -1.12 + Math.cos(a) * (0.12 + u * 0.32), y: 1.18 + seno(a) * (0.12 + u * 0.32), r: 0.07 * (1 - u), o: 1 }); }
      if (t > 1.75) { ps[1].a = balanca(t - 1.75, 3.4, 4) * 0.4; ps[2].a = -ps[1].a; }
    },
    ideia(s, t) { // aponta para cima
      const { p, ps } = s;
      p.gira = em(t, [0, 0.1], [0.34, -0.5], [1.55, 0]); p.amassa = em(t, [0, 0.16], [0.34, -0.16], [0.6, 0]); p.y = pulo(t, 0.34, 0.3) * 0.2; ps[0].y = em(t, [0, -0.06], [0.34, 0.13], [1.55, 0]); ps[1].a = em(t, [0, 0], [0.34, -0.3], [0.8, 0]); ps[2].a = -ps[1].a;
    },
    susto(s, t) { const { p, ps } = s; p.x = em(t, [0, -0.05], [0.07, 0.3], [0.9, 0]); p.gira = em(t, [0, 0.05], [0.07, -0.24], [0.9, 0]) + (t < 0.8 ? seno(t * 60) * 0.02 : 0); p.y = pulo(t, 0.07, 0.24) * 0.14; ps[1].a = em(t, [0, 0], [0.07, 0.42], [0.8, 0]); ps[2].a = em(t, [0, 0], [0.07, -0.42], [0.8, 0]); },
    festa(s, t) { // corre em zigue-zague e dá um pulo batendo as asas
      const { p, ps } = s;
      if (t < 1.35) { const k = Math.floor(t / 0.34), l = k % 2 ? 1 : -1; p.x = l * 0.2; p.gira = -l * 0.24; p.y = pulo(t % 0.34, 0.02, 0.28) * 0.13; ps[1].a = l * 0.2; ps[2].a = l * 0.25; }
      else { const c = t - 1.35; p.amassa = c < 0.14 ? 0.2 : c < 0.75 ? -0.1 : 0.12; p.y = pulo(c, 0.14, 0.62) * 0.48; p.gira = c > 0.14 && c < 0.6 ? -0.3 : 0; ps[1].a = c > 0.14 ? seno(c * 26) * 0.4 * Math.exp(-c * 1.5) : 0.3; ps[2].a = -ps[1].a; if (t > 2.25) p.amassa = 0; }
    },
    orgulho(s, t) { const { p, ps } = s; p.gira = em(t, [0, 0.1], [0.18, -0.2]); p.amassa = -0.1; ps[1].a = 0.24; ps[2].a = -0.24; ps[0].y = 0.09; ps[0].x = seno(t * 7) * 0.02; },
    duvida(s, t) { const { p } = s; p.gira = em(t, [0, 0.32], [0.55, -0.46], [1.2, 0.26], [1.75, -0.2], [2.3, 0]); p.x = em(t, [0, -0.09], [0.55, 0.09], [1.2, -0.07], [1.75, 0.04], [2.3, 0]); }, // aponta para cá, para lá
    pensa(s, t) { s.p.gira += seno(t * 2.2) * 0.05; s.ps[0].x = seno(t * 9) * 0.02; s.ps[1].a = seno(t * 2.2) * 0.12; },
    medo(s, t) { const { ps } = s; s.p.gira += 0.17; ps[0].x = 0.12; ps[0].y = -0.12; ps[1].a = -0.25 + seno(t * 40) * 0.02; ps[2].a = 0.25; },
    sono(s, t) { s.p.gira += 0.16; s.ps[0].x = 0.08; s.ps[0].y = -0.16 * vai(t % 6.2, 0, 5); },
    mania(s, t) { const { p, ps } = s, a = pulo(t, 0.3, 0.16) + pulo(t, 0.52, 0.16) + pulo(t, 1.5, 0.16); p.x = -a * 0.16; p.y = a * 0.1; ps[0].x = -a * 0.1; ps[0].y = a * 0.1; if (t < 1.4) { p.vira = 0.4; p.sobe = 0.2; } }, // clica sozinha
  },
  // educado, vira um e rola
  zero: {
    folego: [0.26, 1.2], pisca: [2.6, 5.4],
    oi(s, t) { const { p, ps } = s, r = vai(t, 0.12, 0.45) - vai(t, 0.72, 1.02) + (vai(t, 1.2, 1.4) - vai(t, 1.55, 1.8)) * 0.5; ps[0].a = r * 0.46; p.gira = r * 0.16; p.x = -r * 0.08; p.sobe = r > 0.3 ? -0.3 : 0.12; p.amassa = -0.03 + r * 0.06; }, // faz uma reverência
    ideia(s, t) { const { p } = s; p.proprio = em(t, [0, -0.35], [0.36, 0.55], [1.6, 0]); p.amassa = em(t, [0, 0.22], [0.36, -0.1], [0.8, 0]); p.y = pulo(t, 0.36, 0.42) * 0.36; }, // vira um 1
    susto(s, t) { const { p, ps } = s; p.amassa = em(t, [0, 0.2], [0.09, -0.2], [0.85, 0]); p.proprio = em(t, [0, 0], [0.09, 0.15], [0.85, 0]); if (t > 0.1 && t < 0.85) { p.x = seno(t * 55) * 0.022; ps[0].x = seno(t * 55 + 2) * 0.03; } },
    festa(s, t) { // rola para um lado e volta
      const { p, ps } = s, v = vai(t, 0.18, 1.2) - vai(t, 1.4, 2.35);
      p.x = t < 0.16 ? -0.16 : t > 2.45 ? 0 : -0.26 + v * 0.54; p.giro = -v; p.amassa = t < 0.16 ? 0.14 : 0; ps[0].a = t > 2.4 ? balanca(t - 2.4, 2, 3) * 0.3 : 0; p.y = pulo(t, 2.38, 0.3) * 0.14;
    },
    orgulho(s, t) { const { p, ps } = s; p.proprio = vai(t, 0.1, 0.4) * 0.5 * (1 - vai(t, 2.8, 3.1)); ps[0].a = -0.13; p.gira = -0.04 + seno(t * 1.6) * 0.03; },
    duvida(s, t) { const { p, ps } = s; p.gira = t < 0.12 ? 0.05 : -Math.cos((t - 0.12) * 5.2) * 0.34 * Math.exp(-(t - 0.12) * 0.85); ps[0].a = p.gira * 0.7; p.x = -p.gira * 0.2; }, // bamboleia como um pino
    pensa(s, t) { s.p.proprio = Math.floor(t / 1.45) % 4 === 1 ? 0.5 : 0; s.ps[0].a = seno(t * 1.4) * 0.09; },
    medo(s, t) { s.p.proprio = -0.35; s.ps[0].a = 0.1 + seno(t * 36) * 0.015; s.ps[1].x = 0.05; },
    sono(s, t) { const d = t % 6.2; s.ps[0].a = d < 5 ? 0.42 * vai(d, 0, 5) : -0.08; },
    mania(s, t) { const { p } = s; p.proprio = em(t, [0, -0.25], [0.24, 0.55], [1.5, -0.15], [1.7, 0]); p.amassa = em(t, [0, 0.14], [0.24, -0.05], [1.5, 0.08], [1.7, 0]); if (t > 0.6 && t < 1.4) p.sobe = 0.35; },
  },
  // três discos que nunca ficam quietos juntos
  pilha: {
    folego: [0.3, 1.1], pisca: [2.2, 5],
    oi(s, t) { // tira o disco de cima, como um chapéu
      const { p, ps } = s, c = pulo(t, 0.18, 0.62) + pulo(t, 1.05, 0.62);
      ps[2].y = c * 0.36; ps[2].x = c * 0.13; ps[2].a = -c * 0.2; p.amassa = t < 0.18 ? 0.14 : (t > 0.8 && t < 0.92) || (t > 1.67 && t < 1.79) ? 0.12 : 0; ps[1].x = -c * 0.05; p.gira = c * 0.05;
    },
    ideia(s, t) { // aperta e os discos saltam em ordem
      const { p, ps } = s;
      ps.forEach((q, i) => { q.y = t < 0.36 ? -0.05 * i : pulo(t, 0.36 + (2 - i) * 0.05, 0.52 + i * 0.12) * [0.06, 0.2, 0.42][i]; q.x = t < 0.36 ? 0 : balanca(t - 0.5, 2.4, 2.6) * [0.05, -0.1, 0.15][i]; });
      p.amassa = em(t, [0, 0.2], [0.36, -0.03]);
    },
    susto(s, t) { const { p, ps } = s; ps[0].x = em(t, [0, 0], [0.07, 0.17], [0.7, 0]); ps[1].x = em(t, [0, 0], [0.07, -0.27], [0.62, 0]); ps[2].x = em(t, [0, 0], [0.07, 0.31], [0.55, 0]); ps[2].y = pulo(t, 0.07, 0.4) * 0.3; p.y = pulo(t, 0.07, 0.3) * 0.12; p.amassa = t < 0.07 ? 0.14 : 0; },
    festa(s, t) { const { p, ps } = s, on = 1 - vai(t, 2.35, 2.7); ps.forEach((q, i) => { q.x = seno(t * 9.4 - i * 1.25) * [0.13, 0.22, 0.29][i] * on; }); p.y = Math.abs(seno(t * 4.7)) * 0.15 * on; p.gira = seno(t * 4.7) * 0.07 * on; p.amassa = Math.cos(t * 9.4) * 0.05 * on; }, // rebola
    orgulho(s, t) { const { p, ps } = s, r = vai(t, 0.1, 0.4) * (1 - vai(t, 2.8, 3.1)); ps[0].x = 0.03 * r; ps[1].x = -0.05 * r; ps[2].x = 0.05 * r; ps[1].y = 0.04 * r; ps[2].y = 0.12 * r; ps[2].a = -0.08 * r; p.amassa = -0.05; }, // os três alinhados
    duvida(s, t) { const { p, ps } = s, cai = vai(t, 0.1, 1.15); ps[2].x = t < 1.3 ? cai * 0.4 : em(t, [1.3, -0.1], [1.6, 0]); ps[2].a = t < 1.3 ? -cai * 0.22 : 0; ps[1].x = t < 1.3 ? -cai * 0.12 : 0.05; p.gira = t < 1.3 ? cai * 0.09 : -0.07; }, // o de cima quase cai
    pensa(s, t) { s.ps.forEach((q, i) => { q.x = seno(t * 1.5 + i * 2.1) * [0.05, 0.1, 0.14][i]; }); },
    medo(s, t) { s.ps[1].x = 0.09 + seno(t * 37) * 0.012; s.ps[2].x = -0.12 - seno(t * 37) * 0.012; s.ps[2].y = -0.05; },
    sono(s, t) { const d = t % 6.2; s.ps[2].x = d < 5 ? 0.3 * vai(d, 0.4, 5) : 0; s.ps[2].a = d < 5 ? -0.16 * vai(d, 0.4, 5) : 0; s.ps[1].x = 0.05 * seno(t * 1.15); },
    mania(s, t) { const { p, ps } = s; ps[1].x = em(t, [0, 0], [0.2, -0.3], [1.15, 0.07], [1.4, 0]); ps[2].x = em(t, [0, 0], [1.2, -0.1], [1.45, 0]); if (t > 0.35 && t < 1.15) { p.vira = -0.45; p.sobe = -0.25; } p.amassa = t > 1.1 && t < 1.25 ? 0.1 : 0; }, // o do meio escapa, e ele puxa de volta
  },
  // exato: gira em quartos de volta
  mais: {
    folego: [0.38, 0.9], pisca: [1.8, 4],
    oi(s, t) { const { p, ps } = s, on = vai(t, 0.16, 0.36) * (1 - vai(t, 1.9, 2.2)); ps[1].a = on * (0.16 + seno(t * 14) * 0.36); ps[3].a = -on * 0.2; estica(s, 1, on * 0.1); p.gira = on * 0.09; p.x = -on * 0.04; p.amassa = em(t, [0, 0.14], [0.16, -0.05], [0.4, 0]); },
    ideia(s, t) { const { p } = s; p.giro = em(t, [0, -0.5], [0.4, 0]); p.amassa = em(t, [0, 0.12], [0.4, -0.12], [0.9, 0]); p.y = pulo(t, 0.4, 0.42) * 0.36; todas(s, (_, i) => estica(s, i, em(t, [0, -0.1], [0.55, 0.15], [1.5, 0]))); }, // vira um x e estala
    susto(s, t) { const { p, ps } = s; todas(s, (_, i) => estica(s, i, em(t, [0, -0.1], [0.08, 0.25], [0.8, 0]))); ps[1].a = em(t, [0, 0], [0.08, 0.3], [0.8, 0]); ps[3].a = em(t, [0, 0], [0.08, -0.3], [0.8, 0]); p.y = pulo(t, 0.08, 0.36) * 0.28; p.amassa = t > 0.45 && t < 0.58 ? 0.1 : 0; },
    festa(s, t) { // hélice
      const { p } = s, n = Math.min(1, Math.floor(t / 1.3)), c = t - n * 1.3;
      p.y = pulo(c, 0.2, 0.86) * 0.46; p.amassa = c < 0.2 ? 0.2 : c > 1.08 && c < 1.2 ? 0.13 : 0; p.giro = n ? 4 - 4 * vai(c, 0.16, 1.06) : 4 * vai(c, 0.16, 1.06); todas(s, (_, i) => estica(s, i, c > 0.2 && c < 1 ? 0.12 : 0));
    },
    orgulho(s, t) { const { p, ps } = s; ps[1].a = -0.31; ps[3].a = 0.31; estica(s, 1, -0.03); estica(s, 3, -0.03); estica(s, 0, 0.08); p.amassa = -0.07; p.gira = seno(t * 2.1) * 0.05; }, // mãos na cintura
    duvida(s, t) { const { p, ps } = s, on = vai(t, 0.1, 0.35) * (1 - vai(t, 2.1, 2.4)), k = t > 1.2 ? 0.75 + seno((t - 1.2) * 9) * 0.25 : 1; ps[1].a = 0.36 * on * k; ps[3].a = -0.36 * on * k; estica(s, 0, -0.1 * on); p.gira = on * (t < 1.2 ? -0.13 : 0.13); }, // dá de ombros
    pensa(s, t) { const k = Math.floor(t / 1.45); s.p.giro = k % 4 === 1 ? 0.12 : 0; s.ps[1].a = seno(t * 1.7) * 0.12; s.ps[3].a = seno(t * 1.7 + 1) * 0.12; },
    medo(s, t) { const { ps } = s; ps[1].a = -0.3 + seno(t * 35) * 0.02; ps[3].a = 0.3 - seno(t * 35) * 0.02; todas(s, (_, i) => estica(s, i, -0.05)); },
    sono(s, t) { const { ps } = s; ps[1].a = -0.32 + seno(t * 1.15) * 0.06; ps[3].a = 0.32 - seno(t * 1.15) * 0.06; ps[0].a = 0.25 * vai(t % 6.2, 0, 5); },
    mania(s, t) { s.p.giro = em(t, [0, -0.08], [0.22, 1], [1.2, 0.93], [1.38, 2]); s.p.amassa = pulo(t, 0.3, 0.2) * 0.07 + pulo(t, 1.46, 0.2) * 0.07; }, // tique, taque
  },
  // sobe um bloco por vez
  degrau: {
    folego: [0.28, 1], pisca: [2.4, 5.2],
    oi(s, t) { const { p, ps } = s, on = 1 - vai(t, 2, 2.3), m = seno(t * 10.5) * on; ps[0].y = Math.max(0, m) * 0.3; ps[1].y = Math.max(0, -m) * 0.3; p.gira = -m * 0.08; p.x = m * 0.05; }, // marcha no lugar
    ideia(s, t) { const { p, ps } = s; ps[0].y = em(t, [0, -0.13], [0.36, 0.34], [1.5, 0]); ps[1].y = em(t, [0, 0.1], [0.36, -0.03], [0.62, 0.22], [1.5, 0]); p.amassa = em(t, [0, 0.14], [0.36, -0.08], [0.9, 0]); p.y = pulo(t, 0.38, 0.4) * 0.26; },
    susto(s, t) { const { p, ps } = s; ps[0].x = em(t, [0, 0], [0.07, -0.2], [0.75, 0]); ps[1].x = em(t, [0, 0], [0.07, 0.2], [0.68, 0]); ps[0].y = em(t, [0, 0], [0.07, 0.18], [0.7, 0]); p.y = pulo(t, 0.07, 0.34) * 0.2; p.amassa = t < 0.07 ? 0.14 : t > 0.42 && t < 0.55 ? 0.1 : 0; },
    festa(s, t) { // sobe a escada e pula do alto
      const { p, ps } = s;
      if (t < 1.4) { const k = t / 0.35, m = Math.floor(k) % 2, c = pulo(k % 1, 0, 1); ps[m].y = c * 0.34; ps[m].x = (m ? 1 : -1) * c * 0.04; p.y = vai(t, 0, 1.4) * 0.05; p.gira = (m ? 1 : -1) * c * 0.12; }
      else { const c = t - 1.4; p.amassa = c < 0.16 ? 0.22 : c < 0.8 ? -0.14 : 0.16; if (c > 0.95) p.amassa = 0; p.y = pulo(c, 0.16, 0.64) * 0.52; ps[0].y = c > 0.16 && c < 0.7 ? 0.14 : 0; ps[1].y = c > 0.16 && c < 0.7 ? -0.1 : 0; }
    },
    orgulho(s, t) { const { p, ps } = s, r = vai(t, 0.1, 0.45) * (1 - vai(t, 2.8, 3.1)); ps[0].y = 0.24 * r; ps[1].y = -0.03 * r; p.gira = 0.05 + seno(t * 1.8) * 0.03; p.amassa = -0.04; },
    duvida(s, t) { const { p, ps } = s, g = seno(t * 3.6) * (1 - vai(t, 2.1, 2.6)); ps[0].y = g * 0.16; ps[1].y = -g * 0.2; p.gira = -g * 0.17; }, // gangorra
    pensa(s, t) { const k = Math.floor(t / 0.72) % 4; s.ps[0].y = k === 0 ? 0.1 : 0; s.ps[1].y = k === 2 ? 0.13 : 0; },
    medo(s, t) { s.ps[0].y = -0.16; s.ps[0].x = 0.09 + seno(t * 36) * 0.012; s.ps[1].x = -0.08; },
    sono(s, t) { const d = t % 6.2; s.ps[0].y = d < 5 ? -0.13 * vai(d, 0, 5) : 0.04; s.ps[0].a = d < 5 ? 0.14 * vai(d, 0, 5) : 0; },
    mania(s, t) { const { p, ps } = s; ps[1].y = em(t, [0, 0], [0.2, 0.36], [0.8, -0.03], [0.95, 0]); ps[0].y = em(t, [0, 0], [0.2, -0.05], [0.8, 0.07], [0.95, 0]); p.gira = em(t, [0, 0], [0.2, 0.09], [0.8, -0.05], [1, 0]); if (t > 0.9 && t < 1.8) { p.vira = 0.5; p.sobe = -0.25; } }, // o de baixo tenta subir
  },
  // gelatina: tudo continua balançando
  gomo: {
    folego: [0.32, 1.3], pisca: [2.8, 6],
    oi(s, t) { const { p, ps } = s; ps[0].x = t < 0.18 ? 0.12 : em(t, [0.18, -0.3], [0.52, 0.3], [0.9, -0.24], [1.28, 0.16], [1.66, 0]); p.amassa = t < 0.18 ? 0.12 : -0.05 + seno(t * 16) * 0.03; ps[1].x = -ps[0].x * 0.3; },
    ideia(s, t) { const { p, ps } = s; p.amassa = em(t, [0, 0.32], [0.4, -0.29], [0.78, 0.12], [1, -0.06], [1.3, 0]); p.y = pulo(t, 0.42, 0.4) * 0.28; ps[1].x = t > 0.8 ? balanca(t - 0.8, 4, 3) * 0.12 : 0; }, // achata e dispara
    susto(s, t) { const { p, ps } = s, on = Math.exp(-t * 2.2); p.amassa = em(t, [0, 0.16], [0.08, -0.22], [0.4, 0]); ps[0].x = seno(t * 44) * 0.09 * on; ps[1].x = seno(t * 44 + 1.8) * 0.11 * on; ps[1].y = seno(t * 31) * 0.05 * on; }, // treme inteiro
    festa(s, t) { const { p, ps } = s, n = Math.min(3, Math.floor(t / 0.62)), c = t - n * 0.62, on = n < 4 && t < 2.45; p.amassa = !on ? 0 : c < 0.15 ? 0.25 : c < 0.32 ? -0.17 : c < 0.5 ? -0.05 : 0.14; p.y = on ? pulo(c, 0.15, 0.4) * [0.16, 0.28, 0.4, 0.2][n] : 0; ps[0].x = on ? (n % 2 ? 0.14 : -0.14) : 0; },
    orgulho(s, t) { const { p, ps } = s; p.amassa = -0.24 * vai(t, 0.1, 0.9) * (1 - vai(t, 2.7, 3.1)); ps[0].x = 0.05 * seno(t * 2); ps[1].x = 0.03 * seno(t * 2 + 2); },
    duvida(s, t) { const { p, ps } = s; ps[0].x = em(t, [0, -0.38], [1.1, 0.34], [2, 0]); p.x = em(t, [0, 0.06], [1.1, -0.06], [2, 0]); ps[1].x = em(t, [0, 0.08], [1.1, -0.08], [2, 0]); }, // escorre para um lado
    pensa(s, t) { s.ps[0].x = seno(t * 1.9) * 0.12; s.ps[1].x = seno(t * 1.9 + 1.4) * 0.05; },
    medo(s, t) { s.p.amassa += 0.04; s.ps[0].x = 0.1 + seno(t * 30) * 0.02; s.ps[1].x = seno(t * 30 + 1.6) * 0.025; },
    sono(s, t) { s.p.amassa = 0.12 + seno(t * 1.15) * 0.08; s.ps[0].x = seno(t * 0.575) * 0.07; },
    mania(s, t) { const { p, ps } = s; ps[0].x = t > 0.1 && t < 0.26 ? 0.4 : 0; ps[1].x = t > 0.1 && t < 0.2 ? -0.25 : 0; if (t > 0.3 && t < 1) arregala(s, 0.55); if (t >= 1 && t < 1.9) { p.vira = 0.2; pinta(s, 'feliz'); } }, // leva um peteleco
  },
  // guarda uma folha e gosta de mostrar
  pasta: {
    folego: [0.24, 1], pisca: [2.6, 5.6],
    oi(s, t) { const { p, ps } = s, on = vai(t, 0.16, 0.4) * (1 - vai(t, 1.9, 2.2)); p.proprio = on * (0.72 + seno(t * 12) * 0.34); ps[0].a = on * seno(t * 12 - 0.8) * 0.16; p.gira = on * 0.06; p.amassa = em(t, [0, 0.13], [0.16, -0.03], [2.2, 0.06], [2.3, 0]); }, // abre e a folha acena
    ideia(s, t) { const { p, ps } = s; p.proprio = em(t, [0, -0.3], [0.36, 1.5], [0.85, 0.85], [1.7, 0]); p.amassa = em(t, [0, 0.2], [0.36, -0.1], [0.7, 0]); p.y = pulo(t, 0.36, 0.34) * 0.2; ps[0].a = em(t, [0, 0], [0.36, 0.5], [0.8, 0]); }, // a folha salta para fora
    susto(s, t) { const { p, ps } = s; p.proprio = em(t, [0, 0.7], [0.12, -0.35], [0.9, 0]); p.y = pulo(t, 0.12, 0.36) * 0.26; p.amassa = em(t, [0, 0], [0.12, -0.14], [0.48, 0.13], [0.62, 0]); ps[0].a = em(t, [0, 0.3], [0.12, -0.14], [0.7, 0]); }, // fecha de uma vez
    festa(s, t) { const { p, ps } = s, k = Math.floor(t / 0.44), c = t % 0.44, on = t < 2.4, l = k % 2 ? 1 : -1; p.proprio = on ? (c < 0.22 ? 1.15 : 0.05) : 0; p.y = on ? pulo(c, 0.04, 0.32) * 0.2 : 0; p.gira = on ? l * 0.13 : 0; p.amassa = on && c > 0.36 ? 0.12 : 0; ps[0].a = on ? l * 0.2 : 0; }, // bate palmas com a tampa
    orgulho(s, t) { const { p, ps } = s, r = vai(t, 0.1, 0.5) * (1 - vai(t, 2.8, 3.1)); p.proprio = r * (0.95 + seno(t * 2.4) * 0.06); p.gira = 0.09 * r; ps[1].a = -0.05 * r; p.amassa = -0.03; },
    duvida(s, t) { const { p, ps } = s; p.proprio = em(t, [0, 0], [0.3, 0.42], [1.5, -0.1], [1.75, 0]); if (t > 0.35 && t < 1.5) { p.vira = 0.1; p.sobe = 0.55; } p.gira = em(t, [0, -0.06], [0.3, 0.12], [1.5, -0.14], [2.3, 0]); ps[0].a = em(t, [0, 0], [0.3, 0.25], [1.5, 0]); }, // espia o que tem dentro
    pensa(s, t) { s.p.proprio = 0.28 + seno(t * 1.7) * 0.28; s.ps[0].a = seno(t * 1.7 - 0.7) * 0.14; },
    medo(s, t) { s.p.proprio = -0.3; s.ps[0].a = -0.12 + seno(t * 36) * 0.02; s.ps[1].a = 0.06; },
    sono(s, t) { s.p.proprio = 0.1 + 0.2 * (0.5 + 0.5 * seno(t * 1.15)); s.ps[0].a = -0.14 + seno(t * 1.15 - 0.6) * 0.07; },
    mania(s, t) { const { p, ps } = s; p.proprio = em(t, [0, 0], [0.12, 0.75], [1.2, -0.25], [1.45, 0]); if (t > 0.4 && t < 1.2) { p.vira = 0; p.sobe = 0.5; } p.amassa = t > 1.18 && t < 1.32 ? 0.12 : 0; ps[0].a = em(t, [0, 0], [1.2, -0.3], [1.4, 0]); }, // a folha escapa, e ele fecha
  },
};

// ===== as expressões =============================================================================
const olhando = (s: Instante) => { s.p.vira = s.solto ? s.f.mira[0] : s.olhar[0]; s.p.sobe = s.solto ? s.f.mira[1] : s.olhar[1]; };
/** Olhares curtos, de quem está vivo: o olho anda antes, e o corpo mal acompanha. */
const olhadinha = (s: Instante, n: number) => { const k = Math.floor(s.relogio * 0.62 + s.semente), r = sorteio(k + s.semente); s.p.vira += (r - 0.5) * n; s.p.sobe += (sorteio(k * 3 + 1) - 0.5) * n * 0.6; };
const ATOR = (s: Instante) => ATUA[s.quem] ?? ATUA.broto;

const JEITOS: Record<Expressao, (s: Instante) => void> = {
  parado(s) {
    const { p, ps, os, relogio, semente, solto, olhar, mania, f } = s, [hz, n] = ATOR(s).folego, w = relogio * hz * 2 * PI + semente;
    olhando(s);
    // respira: o corpo primeiro, as partes um pouco depois
    p.amassa = -seno(w) * 0.017 * n; p.gira = seno(w * 0.37) * 0.014 - (solto ? 0 : olhar[0] * 0.07);
    ps.forEach((_, i) => mexe(s, i, seno(w - 0.7 - i * 0.55) * 0.03 * n));
    if (solto) olhadinha(s, 0.16);
    if (!mania) return;
    const m = mania.t, l = -(Math.sign(f.mira[0]) || 1);
    if (mania.nome === 'propria') ATOR(s).mania(s, m);
    else if (mania.nome === 'olha' && solto) { // os olhos vão antes; o corpo só vira se a coisa interessa
      p.vira = em(m, [0, l * 0.55], [0.8, l * 0.72], [1.55, f.mira[0]]); p.sobe = em(m, [0, 0.08], [0.8, 0.36], [1.55, f.mira[1]]); p.gira = em(m, [0, 0], [0.32, -l * 0.08], [0.95, -l * 0.13], [1.7, 0]);
    } else if (mania.nome === 'inclina') { const on = m > 0.12 && m < 1.7; if (on) { p.gira = l * 0.15; desigual(s, l > 0 ? 1 : 0, 0.7); } }
    void os;
  },

  ouvindo(s) { // chega mais perto, com os olhos abertos no que está sendo escrito
    const { p, ps, t, relogio } = s, [hz, n] = ATOR(s).folego;
    olhando(s);
    p.gira = -p.vira * 0.15; p.abre = 1.12; p.x = p.vira * 0.05;
    p.amassa = em(t, [0, 0.09], [0.13, -0.1], [0.42, -0.045]) - seno(relogio * hz * 7) * 0.01 * n;
    ps.forEach((_, i) => mexe(s, i, seno(relogio * hz * 7 - i * 0.6) * 0.03));
    arregala(s, 0.3);
  },

  curioso(s) { // cabeça de lado, um olho maior que o outro
    const { p, ps, t, relogio } = s, l = lado(s);
    olhando(s);
    p.sobe += 0.05; p.gira = -l * em(t, [0, -0.06], [0.13, 0.2]) + seno(relogio * 1.6) * 0.015; p.x = l * em(t, [0, -0.02], [0.13, 0.06]);
    p.amassa = em(t, [0, 0.12], [0.13, -0.1], [0.45, -0.04]);
    ps.forEach((_, i) => mexe(s, i, l * (0.12 + seno(relogio * 1.6 - i) * 0.03) * (i % 2 ? -1 : 1)));
    desigual(s, l > 0 ? 0 : 1);
  },

  pensando(s) { // quatro poses, cada uma parada um tempo
    const { p, os, t, bolinhas, f } = s, k = Math.floor(t / 1.45) % 4, d = t % 1.45;
    p.vira = [0.56, 0.18, -0.56, -0.15][k]; p.sobe = [0.42, 0.56, 0.42, 0.14][k]; p.gira = [-0.13, -0.04, 0.13, 0.05][k];
    p.amassa = em(d, [0, 0.06], [0.16, -0.04], [0.4, 0]);
    ATOR(s).pensa(s, t);
    if (k === 3) os.forEach((o) => aperta(o, 0.8));
    else desigual(s, k === 2 ? 1 : 0, 0.75);
    for (let i = 0; i < 3; i++) { // as reticências
      const u = ((t * 0.9 - i * 0.2) % 1.6 + 1.6) % 1.6, o = Math.min(1, u * 8) * Math.min(1, Math.max(0, (1.25 - u) * 6));
      bolinhas.push({ x: f.bola[0] + (i - 1) * 0.27, y: f.alto + 0.27 + 0.09 * seno(Math.min(u * 5, PI)), r: 0.075 * o, o, presa: true });
    }
  },

  falando(s) { // a cada frase, outra pose; os olhos abrem com a voz, e uma parte gesticula
    const { p, ps, os, t, relogio, voz, solto, olhar } = s, k = Math.floor(t / 1.7), d = t % 1.7, r = sorteio(k + 3 + s.semente), l = k % 2 ? 1 : -1;
    p.amassa = -voz.a * 0.3 + seno(relogio * 2) * 0.01 + em(d, [0, 0.06], [0.14, 0]); p.y = voz.a * 0.08 + (voz.forte ? 0.04 : 0);
    p.abre = 0.92 + voz.a * 1.2 + (voz.forte ? 0.1 : 0); p.gira = l * (0.04 + r * 0.1);
    p.vira = solto ? l * (0.18 + r * 0.32) : olhar[0] * 0.95; p.sobe = (solto ? 0.1 + r * 0.18 : olhar[1] * 0.8) + voz.a * 0.12;
    if (k % 3 === 1) { os[0].g *= 1.14; os[1].g *= 0.9; }
    if (ps.length) { const i = Math.floor(r * ps.length) % ps.length, g = d > 0.2 && d < 1.15 ? 1 : 0; mexe(s, i, l * g * (0.22 + voz.a * 0.45)); if (s.quem !== 'pilha' || i === 2) ps[i].y += g * voz.a * 0.2; }
    if (s.quem === 'pasta' || s.quem === 'balao') p.proprio = voz.a * 1.5 + (k % 4 === 2 && d < 1 ? 0.35 : 0);
  },

  preocupado(s) { // recua, encolhe e fica olhando para o erro
    const { p, t, relogio, bolinhas, f } = s, l = lado(s), k = Math.floor(Math.max(0, t - 0.5) / 1.6) % 3, d = Math.max(0, t - 0.5) % 1.6;
    p.murcha = 0.42; p.amassa = em(t, [0, 0.17], [0.24, 0.04]) + seno(relogio * 1.7) * 0.012; p.x = l * em(t, [0, 0.14], [0.6, 0.05]);
    p.vira = l * [-0.4, 0.26, -0.34][k]; p.sobe = [-0.16, 0.04, -0.22][k]; p.gira = -l * em(t, [0, 0.14], [0.5, [0.07, -0.02, 0.05][k]]);
    if (k === 1 && d < 0.5) p.x += seno(relogio * 42) * 0.012; // um tremelique
    ATOR(s).medo(s, t); pinta(s, 'medo');
    const u = d / 1.28; // a gota escorre
    if (t > 0.7 && k !== 1 && u < 1) bolinhas.push({ x: -l * (f.largo + 0.1), y: f.alto * 0.72 - u * u * 0.62, r: 0.085 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },

  dormindo(s) { // vai baixando, dá uma cabeçada e volta; a bolha enche com o ar
    const { p, os, t, bolinhas, f } = s, d = t % 6.2, cai = vai(d, 0, 5), l = lado(s), ar = 0.5 + 0.5 * seno(t * 1.15);
    p.murcha = 0.5; p.amassa = 0.05 + seno(t * 1.15) * 0.045; p.gira = l * (d < 5 ? 0.03 + cai * 0.11 : -0.02);
    p.vira = f.mira[0] * 0.45; p.sobe = d < 5 ? -0.12 - cai * 0.16 : 0.04;
    pinta(s, 'sono'); ATOR(s).sono(s, t);
    if (d >= 5 && d < 5.35) os.forEach((o) => { o.g *= 1.7; });
    if (t > 0.8) for (let i = 0; i < 3; i++) { const u = ((t * 0.3 + i / 3) % 1), r = Math.min(1, (t - 0.8) * 2); bolinhas.push({ x: f.bola[0] + 0.4 + u * 0.34 + seno(u * 7 + i) * 0.06, y: f.alto - 0.08 + u * 0.62, r: (0.03 + u * 0.08) * r * (0.85 + ar * 0.3), o: Math.min(1, u * 5) * (1 - u) * 1.3 }); }
  },

  cumprimenta(s) {
    const { p, t } = s;
    p.vira = s.solto ? s.f.mira[0] * 0.35 : s.olhar[0] * 0.6; p.sobe = 0.12;
    ATOR(s).oi(s, t);
    if (t > 0.3 && t < 2.15) pinta(s, 'feliz'); else if (t <= 0.3) arregala(s, 0.7);
  },

  ideia(s) { // aperta, estoura e olha para a bolinha que apareceu
    const { p, t, bolinhas, f } = s, d = t - 0.36;
    p.sobe = d < 0 ? -0.2 : 0.46; p.vira = d < 0 ? 0 : 0.08; if (d < 0) p.fecha = 0.08;
    ATOR(s).ideia(s, t);
    if (d < 0) return;
    if (d > 1.05) pinta(s, 'feliz'); else arregala(s, d < 0.4 ? 1 : 0.55);
    const u = Math.min(1, d / 0.16), quica = d < 0.7 ? Math.abs(seno(d * 9)) * 0.3 * (1 - d / 0.7) : 0, fim = Math.max(0, 1 - Math.max(0, d - 1.55) * 6);
    bolinhas.push({ x: f.bola[0], y: f.alto + 0.3 + quica + Math.max(0, 1 - d * 5) * -0.3, r: 0.15 * u * fim, o: 1, presa: true });
  },

  surpreso(s) {
    const { p, t, olhar, solto } = s;
    p.vira = solto ? s.f.mira[0] * 0.4 : olhar[0]; p.sobe = solto ? 0.12 : olhar[1];
    ATOR(s).susto(s, t);
    if (t < 0.08) p.fecha = 0.1; else arregala(s, em(t, [0, 1.25], [0.62, 0.85], [1.1, 0.35]));
    if (t > 0.62 && t < 0.72) p.fecha = 0.08; // pisca, sem acreditar
  },

  comemora(s) {
    const { p, t, bolinhas, f } = s;
    p.sobe = 0.12; p.vira = s.solto ? 0 : s.olhar[0] * 0.4;
    ATOR(s).festa(s, t); if (t < 2.6) pinta(s, 'feliz');
    for (let n = 0; n < 2; n++) { // duas rodadas de confete, cada bolinha com a direção dela
      const u = (t - 0.3 - n * 1.15) / 0.8;
      if (u > 0 && u < 1) for (let i = 0; i < 7; i++) {
        const a = (i / 6) * PI * 1.1 - 0.05 * PI + (sorteio(i + n * 9 + s.semente) - 0.5) * 0.35, r = 0.95 + (1 - (1 - u) * (1 - u)) * (0.4 + sorteio(i * 3 + n) * 0.32);
        bolinhas.push({ x: f.bola[0] + Math.cos(a) * r, y: 0.15 + seno(a) * r * 0.95 - u * u * 0.32, r: (0.045 + sorteio(i + 5) * 0.045) * (1 - u * u), o: 1 });
      }
    }
  },

  confuso(s) { // um olho maior, o outro apertado; no meio, troca
    const { p, t } = s, a = t < 1.25;
    p.vira = a ? -0.22 : 0.22; p.sobe = 0.18;
    ATOR(s).duvida(s, t); desigual(s, a ? 0 : 1);
    if (t > 1.2 && t < 1.3) p.fecha = 0.1;
  },

  orgulhoso(s) { // peito para cima e olhos fechados; abre um para ver se alguém reparou
    const { p, os, t, f } = s, espia = t > 1.45 && t < 2.15, l = lado(s), n = l > 0 ? 1 : 0;
    p.murcha = -0.3 * vai(t, 0.1, 0.4); p.sobe = em(t, [0, -0.1], [0.2, 0.34], [1.45, 0.2], [2.15, 0.36]); p.vira = l * em(t, [0, 0], [0.2, 0.22], [1.45, 0.42], [2.15, 0.2]);
    ATOR(s).orgulho(s, t);
    if (t < 0.16 || t > 2.95) return;
    pinta(s, 'calmo');
    if (espia) Object.assign(os[n], f.olhos[n], { y: os[n].y });
  },

  acorda(s) {
    const { p, ps, t } = s;
    p.fecha = em(t, [0, 0.3], [0.14, 1], [0.4, 0.08], [0.52, 1], [0.62, 0.08], [0.72, 1]); p.amassa = em(t, [0, 0.12], [0.14, -0.15], [0.55, 0.03], [0.7, 0]);
    if (t > 0.14 && t < 0.62) { p.gira = seno(t * 36) * 0.045; ps.forEach((_, i) => mexe(s, i, seno(t * 36 - i) * 0.12)); arregala(s, 0.4); } // se sacode
  },

  aceno(s) { // terminou de explicar: confirma com a cabeça
    const { p, ps, t } = s;
    p.sobe = em(t, [0, 0.32], [0.14, -0.3], [0.4, 0.24], [0.6, -0.05], [0.75, 0.14]); p.vira = s.solto ? s.f.mira[0] * 0.5 : s.olhar[0] * 0.8; p.amassa = em(t, [0, -0.07], [0.14, 0.14], [0.4, -0.08], [0.6, 0.05], [0.75, 0]);
    ps.forEach((_, i) => mexe(s, i, em(t, [0, 0], [0.14, 0.12], [0.5, 0]) * (i % 2 ? -1 : 1)));
    if (t > 0.28 && t < 1) pinta(s, 'feliz');
  },

  pulo(s) { // um pulo só, sem festa: abaixa, sobe e assenta
    const { p, ps, t, f } = s, u = pulo(t, 0.14, 0.44);
    p.y = u * 0.4 * f.salto; p.sobe = 0.16;
    p.amassa = t < 0.14 ? 0.24 : t < 0.58 ? -0.2 * Math.cos(((t - 0.14) / 0.44) * PI) : 0.2 * Math.exp(-(t - 0.58) * 9) * Math.cos((t - 0.58) * 17);
    ps.forEach((_, i) => mexe(s, i, u * 0.16 * (i % 2 ? -1 : 1)));
    if (t < 0.84) pinta(s, 'feliz');
  },
};
export const EXPRESSOES = Object.keys(JEITOS) as Expressao[];
/** A atuação que já diz a pose de cada instante, quando o mascote tem a dele. */
export const encenar = (qual: Expressao, s: Instante) => {
  const dele = ATOS[s.quem] ?? (ATUA[s.quem] ? undefined : ATOS.broto), ato = dele?.[qual] ?? (dele && COMUNS[qual]);
  if (!ato) return JEITOS[qual](s);
  s.direto = true;
  const m = qual === 'parado' && s.mania && (s.mania.nome === 'propria' ? dele?.mania : s.mania.nome === 'inclina' ? dele?.mania2 : undefined);
  if (m) m(s, s.mania!.t); else ato(s, s.t);
};
export const ehGesto = (e: Expressao): e is Gesto => e in DURACAO;

// ===== a forma que muda ==========================================================================
const suave = (x: number, a: number, b: number) => vai(x, a, b);
/** O que muda no contorno inteiro: o zero vira um, o balão enche, a tampa da pasta deita. */
export function proprio(quem: Quem, v: number, x: number, y: number, f: Ficha): [number, number] {
  if (quem === 'balao') { const w = suave(-y, 0.55, 1.05); return [x * (1 + 0.13 * v * (1 - w)), (y - f.chao) * (1 + 0.1 * v) + f.chao]; }
  if (quem === 'zero') { const w = Math.max(-0.35, Math.min(1.15, v)); return [x * (1 - 0.4 * w), f.chao + (y - f.chao) * (1 + 0.1 * w)]; }
  if (quem === 'gomo') { const h = suave(y, f.chao, f.alto), w = Math.max(0, 1 - (x / 0.74) ** 2) ** 0.6; return [x * (1 + 0.04 * v), y + v * (0.36 * h + 0.86 * w * (1 - h) ** 1.5)]; } // levanta a saia e deixa passar por baixo
  if (quem === 'pasta') { const h = suave(y, f.chao, f.alto); return [x * (1 + 0.05 * v * h), y - Math.max(0, v) * 0.13 * h]; }
  return [x, y];
}
