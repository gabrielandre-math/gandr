// O que as atuações de todos usam: olhar em saltos, piscar na hora, respirar.
// Uma atuação é uma cena curta. Ela diz onde o corpo está a cada instante, com
// preparo, exagero e assentamento, e as partes soltas balançam por cima.
import { arregala, mexe, pinta, type Expressao, type Instante } from '../jeitos';
import { cosseno, dura, k as c, mix, PI, seno, sorteio, voo } from '../tempo';

export type Ato = (s: Instante, t: number) => void;
export type Atos = Partial<Record<Expressao | 'mania' | 'mania2', Ato>>;

/** Olha em saltos, como olho de verdade: chega em um décimo de segundo e fica parado. */
export function olha(s: Instante, t: number, ...ps: [number, number, number][]) {
  let [, x, y] = ps[0];
  for (let i = 1; i < ps.length; i++) { const u = c(t, [ps[i][0], 0], [ps[i][0] + 0.1, 1, 'o']); x = mix(x, ps[i][1], u); y = mix(y, ps[i][2], u); }
  s.p.vira = x; s.p.sobe = y;
}
/** Pisca nos instantes dados. */
export const pisca = (s: Instante, t: number, ...qs: number[]) => { for (const q of qs) if (t > q && t < q + 0.13) s.p.fecha = 0.05; };
/** Fecha os olhos entre dois instantes, com força. */
export const fecha = (s: Instante, t: number, a: number, b: number) => { if (t > a && t < b) s.p.fecha = 0.06; };
/** Respira: o corpo primeiro, as partes um pouco depois. */
export const respira = (s: Instante, n = 1, hz = 0.3) => { const w = s.relogio * hz * 2 * PI + s.semente; s.p.amassa -= seno(w) * 0.02 * n; s.p.curva += seno(w * 0.43) * 0.02 * n; s.ps.forEach((_, i) => mexe(s, i, seno(w - 0.8 - i * 0.5) * 0.03 * n)); };
/** Passa de uma pose sorteada para outra a cada `p` segundos, passando um pouco do ponto. */
export const troca = (t: number, p: number, f: (k: number) => number) => { const q = Math.floor(t / p), d = t - q * p; return mix(f(q - 1), f(q), c(d, [0, 0], [0.3, 1, 'b'])); };
export const lado = (s: Instante) => Math.sign(s.f.mira[0]) || 1;
/** Tremor pequeno e irregular. */
export const treme = (s: Instante, n: number) => (seno(s.relogio * 43 + s.semente) * 0.6 + seno(s.relogio * 67) * 0.4) * n;
/** Uma bolinha acima da cabeça. */
export const bolha = (s: Instante, x: number, y: number, r: number, o = 1) => { if (r > 0.004) s.bolinhas.push({ x: s.f.bola[0] + x, y: s.f.alto + y, r, o, presa: true }); };
/** Uma chuva de bolinhas que sai de um ponto e cai com peso. */
export function confete(s: Instante, t: number, q: number, x: number, y: number, n = 7, alto = 1) {
  const u = (t - q) / 0.95;
  if (u <= 0 || u >= 1) return;
  for (let i = 0; i < n; i++) {
    const r = (j: number) => sorteio(i * 7 + j + q * 31 + s.semente), a = PI * (0.12 + 0.76 * ((i + 0.5) / n)) + (r(1) - 0.5) * 0.3, v = 1.3 + r(2) * 0.8;
    s.bolinhas.push({ x: x + cosseno(a) * v * u * 1.05, y: y + seno(a) * v * u * 1.25 * alto - 1.5 * u * u, r: (0.05 + r(3) * 0.045) * Math.min(1, (1 - u) * 3), o: 1 });
  }
}

/** As cenas que servem para todos, no temperamento de cada um. */
export const COMUNS: Atos = {
  parado(s) {
    const { p, relogio, semente, solto, olhar, f } = s, w = relogio * 0.21 + semente, g = f.pressa;
    p.vira = solto ? f.mira[0] : olhar[0]; p.sobe = solto ? f.mira[1] : olhar[1];
    respira(s, 1.7, 0.27 * g);
    // troca o peso de lado de tempos em tempos
    p.gira = troca(relogio + semente, 5.3, (q) => (sorteio(q + 5) - 0.5) * 0.12) - (solto ? 0 : olhar[0] * 0.09); p.curva += seno(w * 2.1) * 0.06 - p.gira * 0.9 + (solto ? 0 : olhar[0] * 0.1);
    if (solto) { p.vira += troca(relogio * 1.1 + semente, 1.9, (q) => (sorteio(q) > 0.5 ? (sorteio(q + 9) - 0.5) * 0.5 : 0)); p.sobe += troca(relogio * 1.1 + semente, 1.9, (q) => (sorteio(q) > 0.5 ? (sorteio(q + 3) - 0.4) * 0.22 : 0)); }
  },
  ouvindo(s, t) { // chega mais perto e vai concordando
    const { p, relogio, solto, olhar } = s, l = lado(s), T = t % 3.4, sim = c(T, [0, 0], [0.12, 0.05], [0.26, -0.2, 'o'], [0.44, 0.08], [0.58, -0.12], [0.8, 0]) * (Math.floor(t / 3.4) ? 1 : 0);
    respira(s, 1, 0.26);
    p.vira = solto ? s.f.mira[0] * 0.5 : olhar[0]; p.sobe = (solto ? 0.06 : olhar[1]) + sim * 1.1;
    p.amassa += c(t, [0, 0], [0.14, 0.12], [0.36, -0.09, 'o'], [0.6, -0.05]) - sim * 0.35; p.curva += l * (c(t, [0, 0], [0.36, 0.2, 'b']) + seno(relogio * 1.1) * 0.03); p.gira = -l * c(t, [0, 0], [0.36, 0.06]);
    s.os.forEach((o) => { o.g *= 1.06; o.c *= 1.06; });
    s.ps.forEach((_, i) => mexe(s, i, l * 0.16 * (i % 2 ? -1 : 1) * c(t, [0, 0], [0.4, 1, 'b'])));
  },
  falando(s, t) { // cada frase é uma pose; a voz abre os olhos e empurra o corpo
    const { p, ps, os, voz, solto, olhar } = s, P = 1.6, q = (f: (n: number) => number) => troca(t, P, (n) => (n < 0 ? 0 : f(sorteio(n * 3 + s.semente))) * (n % 2 ? 1 : -1)), n = Math.floor(t / P), d = t % P, v = voz.a;
    p.gira = q((r) => 0.05 + r * 0.11); p.curva = -q((r) => 0.08 + r * 0.16) + treme(s, 0) + v * 0.1 * (n % 2 ? -1 : 1);
    p.amassa = c(d, [0, 0], [0.1, 0.1], [0.26, -0.05], [0.44, 0]) - v * 0.36; p.y = v * 0.1 + (voz.forte ? 0.05 : 0) + voo(d, 0.12, 0.2) * 0.05; p.x = q((r) => r * 0.06);
    p.vira = solto ? q((r) => 0.18 + r * 0.34) : olhar[0] * 0.95; p.sobe = (solto ? 0.1 + sorteio(n) * 0.18 : olhar[1] * 0.8) + v * 0.14;
    p.abre = 0.92 + v * 1.1 + (voz.forte ? 0.1 : 0);
    if (n % 3 === 1) { os[0].g *= 1.14; os[1].g *= 0.9; }
    if (s.quem === 'pasta' || s.quem === 'balao') p.proprio = v * (s.quem === 'pasta' ? 2.6 : 3.4) + (n % 4 === 2 ? dura(d, 0.2, 1, 0.2) * 0.4 : 0); // a tampa é a boca dela
    if (ps.length) { const i = s.quem === 'pasta' || s.quem === 'balao' ? 0 : Math.floor(sorteio(n + 2) * ps.length) % ps.length, g = dura(d, 0.12, 1.2, 0.2); mexe(s, i, (n % 2 ? 1 : -1) * g * (0.3 + v * 0.5)); if (s.quem !== 'pilha' || i === 2) ps[i].y += g * v * 0.25; }
  },
  acorda(s, t) { // abre um olho, se sacode e se espicha
    const { p, ps } = s, sac = dura(t, 0.2, 0.62, 0.1);
    p.fecha = c(t, [0, 0.25], [0.1, 0.35], [0.16, 0.06], [0.24, 0.06], [0.34, 1]); p.amassa = c(t, [0, 0.14], [0.18, 0.24], [0.4, -0.04], [0.66, 0.05], [0.86, -0.22, 'o'], [1.05, 0.05], [1.2, 0]);
    p.vira = seno(t * 34) * 0.32 * sac; p.gira = seno(t * 34 + 0.7) * 0.1 * sac; p.curva = -seno(t * 34 - 0.6) * 0.16 * sac; ps.forEach((_, i) => mexe(s, i, seno(t * 34 - 1.2 - i) * 0.3 * sac));
    if (t > 0.62) p.sobe = 0.2; if (t > 0.34 && t < 0.9) arregala(s, 0.4);
  },
  aceno(s, t) { // confirma com a cabeça, com o corpo todo
    const { p, ps } = s, q = c(t, [0, 0], [0.13, -0.5], [0.3, 1, 'o'], [0.48, -0.25], [0.64, 0.6], [0.85, 0]), l = lado(s);
    p.sobe = 0.05 - q * 0.42; p.vira = s.solto ? s.f.mira[0] * 0.5 : s.olhar[0] * 0.8; p.amassa = q * 0.17; p.curva = l * q * 0.24;
    ps.forEach((_, i) => mexe(s, i, q * 0.14 * (i % 2 ? -1 : 1))); if (t > 0.22 && t < 0.95) pinta(s, 'feliz');
  },
  pulo(s, t) {
    const { p, ps, f } = s;
    p.y = voo(t, 0.17, 0.42) * 0.44 * f.salto; p.sobe = c(t, [0, 0.1], [0.12, -0.15], [0.3, 0.35], [0.6, -0.1], [0.85, 0.1]); p.vira = f.mira[0] * 0.6;
    p.amassa = c(t, [0, 0], [0.13, 0.32], [0.18, 0, 'i'], [0.24, -0.3, 'o'], [0.4, -0.05], [0.56, -0.14], [0.6, 0], [0.66, 0.3, 'o'], [0.78, -0.08], [0.9, 0]);
    ps.forEach((_, i) => mexe(s, i, c(t, [0, 0], [0.13, -0.15], [0.35, 0.3], [0.6, 0.35], [0.7, -0.12], [0.9, 0]) * (i % 2 ? -1 : 1))); if (t > 0.2 && t < 0.72) pinta(s, 'feliz');
  },
};
