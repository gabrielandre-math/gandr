// Seta: rápida e precisa. Recua, mira e dispara; quando não sabe para onde ir, gira feito bússola.
import { arregala, desigual, pinta, umOlho } from '../jeitos';
import { cosseno, dura, k as c, PI, seno, vai, voo } from '../tempo';
import { confete, olha, pisca, respira, treme, type Atos } from './comum';
import type { Instante } from '../jeitos';

/** Um bote: recua até `q`, dispara, bate e volta. */
const bote = (t: number, q: number) => c(t, [q - 0.22, 0], [q, -0.5], [q + 0.07, 1.15, 'o'], [q + 0.16, 0.85], [q + 0.34, 0]);
const estalo = (s: Instante, t: number, q: number, x: number, y: number) => { const u = (t - q) / 0.4; if (u > 0 && u < 1) for (let i = 0; i < 4; i++) { const a = PI * (0.42 + i * 0.28); s.bolinhas.push({ x: x + cosseno(a) * (0.1 + u * 0.36), y: y + seno(a) * (0.1 + u * 0.36), r: 0.075 * (1 - u), o: 1 }); } };

export const SETA: Atos = {
  cumprimenta(s, t) { // dois cliques no ar e uma reverência
    const { p, ps } = s, b = bote(t, 0.34) + bote(t, 0.86), r = dura(t, 1.25, 2.1, 0.25); p.x = -b * 0.24; p.y = Math.max(0, b) * 0.24; p.amassa = -Math.abs(b) * 0.12 + (b < 0 ? -b * 0.4 : 0) + c(t, [1.15, 0], [1.3, 0.1], [1.5, 0]); p.gira = b * 0.12 + r * (0.3 + seno(t * 11) * 0.05); ps[0].x = -b * 0.14; ps[0].y = b * 0.14; ps[1].a = -b * 0.36 + r * seno(t * 11) * 0.3; ps[2].a = b * 0.36 - r * seno(t * 11 + 1) * 0.3; p.curva = r * -0.16;
    estalo(s, t, 0.41, -1.3, 1.36); estalo(s, t, 0.93, -1.3, 1.36); olha(s, t, [0, 0.1, 0.1], [0.12, -0.4, 0.3], [1.1, 0.1, 0]); if (t < 1) arregala(s, 0.35); else if (t < 1.6) pinta(s, 'feliz'); else if (t < 2) umOlho(s, 1, 'feliz');
  },
  ideia(s, t) { // aponta para cima, dispara e estoura a bolinha
    const { p, ps, f } = s, b = c(t, [0.5, 0], [0.72, -0.5], [0.8, 1.2, 'o'], [0.98, 0.5], [1.2, 0]); p.gira = c(t, [0, 0], [0.12, 0.12], [0.36, -0.72, 'b'], [1.25, -0.7], [1.55, 0.08], [1.75, 0]); p.y = Math.max(0, b) * 0.42; p.amassa = c(t, [0, 0], [0.12, 0.14], [0.34, -0.06], [0.72, 0.3], [0.8, -0.32, 'o'], [1.02, -0.04], [1.16, 0.2, 'o'], [1.32, -0.05], [1.5, 0]); ps[1].a = c(t, [0, 0], [0.36, 0.2], [0.72, 0.3], [0.82, -0.5, 'o'], [1.2, 0.2], [1.6, 0]); ps[2].a = -ps[1].a; ps[0].x = -Math.max(0, b) * 0.1; ps[0].y = Math.max(0, b) * 0.1;
    olha(s, t, [0, 0.1, 0.1], [0.1, -0.2, 0.5], [0.9, 0, 0.5], [1.5, 0.15, 0.1]); if (t < 0.78) desigual(s, 0, 0.7); else if (t < 1.35) arregala(s, 0.9); else pinta(s, 'feliz');
    const px = 0.1, py = f.alto + 1; if (t > 0.2 && t < 0.84) s.bolinhas.push({ x: px, y: py + seno(t * 9) * 0.03, r: 0.16 * Math.min(1, (t - 0.2) * 6), o: 1 }); const u = (t - 0.84) / 0.6; if (u > 0 && u < 1) for (let i = 0; i < 8; i++) { const a = (i / 8) * 2 * PI; s.bolinhas.push({ x: px + cosseno(a) * u * 0.62, y: py + seno(a) * u * 0.5 - u * u * 0.35, r: 0.07 * (1 - u), o: 1 }); }
  },
  surpreso(s, t) { // dá um pulo para trás e fica vibrando, como flecha cravada
    const { p, ps } = s, v = Math.exp(-Math.max(0, t - 0.4) * 4.5) * (t > 0.4 ? 1 : 0); p.x = c(t, [0, 0], [0.06, -0.03], [0.38, 0.32, 'o'], [1.05, 0.28], [1.45, 0]); p.y = voo(t, 0.06, 0.32) * 0.34; p.gira = c(t, [0, 0], [0.12, -0.34, 'o'], [0.4, -0.1], [1.2, 0]) + v * seno(t * 62) * 0.13; p.amassa = c(t, [0, 0], [0.05, 0.18], [0.12, -0.28, 'o'], [0.36, -0.04], [0.42, 0.18, 'o'], [0.56, -0.06], [1, 0]); ps[1].a = c(t, [0, 0], [0.12, 0.55, 'o'], [0.8, 0.2], [1.2, 0]); ps[2].a = -ps[1].a; ps[0].x = v * seno(t * 62 - 1) * 0.1;
    olha(s, t, [0, 0.1, 0.1], [0.06, -0.4, 0.2], [0.8, 0.2, 0.1], [1.05, -0.4, 0.1]); pisca(s, t, 0.72, 0.96); arregala(s, c(t, [0, 0], [0.06, 1.2], [0.8, 0.75], [1.4, 0]));
  },
  comemora(s, t) { // costura de um lado ao outro, faz um laço no ar e crava no chão
    const { p, ps } = s; p.x = c(t, [0, 0], [0.1, 0.06], [0.24, -0.36, 'o'], [0.42, -0.36], [0.56, 0.36, 'o'], [0.74, 0.36], [0.88, -0.3, 'o'], [1.05, -0.3], [1.45, 0.1], [1.9, 0], [2.8, 0]); p.gira = c(t, [0, 0], [0.18, 0.26], [0.3, 0], [0.42, 0], [0.5, -0.36], [0.62, 0], [0.74, 0], [0.82, 0.32], [0.95, 0], [1.05, 0.1], [1.2, 0]); p.y = voo(t, 0.1, 0.16) * 0.1 + voo(t, 0.42, 0.16) * 0.1 + voo(t, 0.74, 0.16) * 0.1 + voo(t, 1.08, 0.78) * 0.72; p.rola = 2 * PI * vai(t, 1.12, 1.78);
    p.amassa = c(t, [0, 0], [0.08, 0.16], [0.17, -0.2], [0.27, 0.1, 'o'], [0.42, 0.1], [0.5, -0.2], [0.6, 0.1, 'o'], [0.74, 0.1], [0.82, -0.2], [0.92, 0.1, 'o'], [1.05, 0.3], [1.14, -0.28, 'o'], [1.5, 0], [1.84, -0.14], [1.92, 0.3, 'o'], [2.06, -0.1], [2.2, 0]); const v = t > 1.88 ? Math.exp(-(t - 1.88) * 4) * seno((t - 1.88) * 44) : 0; p.gira += v * 0.14; ps[1].a = seno(t * 24) * 0.2 * dura(t, 0.1, 1.8) + v * 0.4; ps[2].a = -ps[1].a; olha(s, t, [0, 0, 0.1], [0.1, -0.4, 0.1], [0.42, 0.4, 0.1], [0.74, -0.4, 0.1], [1.05, 0, 0.35], [1.9, 0.1, 0.1]); pinta(s, 'feliz'); confete(s, t, 1.2, 0, 0.9, 7, 0.9); confete(s, t, 1.9, 0, 0.5, 9, 1.2);
  },
  orgulhoso(s, t) { // empina o nariz, e a ponta brilha
    const { p, ps, bolinhas } = s, r = dura(t, 0.1, 3, 0.3); p.gira = c(t, [0, 0], [0.14, 0.14], [0.36, -0.26, 'b'], [2.8, -0.22], [3.1, 0]) + r * seno(t * 2.2) * 0.04; p.amassa = c(t, [0, 0], [0.14, 0.16], [0.36, -0.18, 'b'], [2.85, -0.12], [3.1, 0]); ps[0].x = -0.07 * r; ps[0].y = 0.12 * r; ps[1].a = r * (0.3 + seno(t * 4.4) * 0.08); ps[2].a = -r * (0.3 + seno(t * 4.4 + 1) * 0.08); p.curva = r * -0.12;
    for (const q of [0.55, 1.1, 2.3]) { const u = (t - q) / 0.42; if (u > 0 && u < 1) for (let i = 0; i < 4; i++) { const a = (i * PI) / 2 + u; bolinhas.push({ x: -0.86 + cosseno(a) * 0.3 * u, y: 1.72 + seno(a) * 0.3 * u, r: 0.07 * seno(u * PI), o: 1 }); } }
    olha(s, t, [0, 0.1, 0], [0.2, 0.25, 0.4], [1.42, -0.4, 0], [2.12, 0.25, 0.4]); if (t < 0.18 || t > 2.95) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 0, 'aberto');
  },
  confuso(s, t) { // bússola: aponta para todo lado e não acha o norte
    const { p, ps } = s; p.gira = c(t, [0, 0], [0.14, -0.1], [0.36, 0.52, 'b'], [0.62, 0.48], [0.86, -0.66, 'b'], [1.12, -0.6], [1.34, 0.36, 'b'], [1.55, 0.3], [1.78, -0.36, 'b'], [1.98, -0.3], [2.3, 0, 'b']); p.x = -p.gira * 0.18; p.curva = p.gira * 0.4; for (const q of [0.24, 0.74, 1.22, 1.66]) p.amassa += c(t, [q - 0.12, 0], [q, 0.12], [q + 0.12, -0.1, 'o'], [q + 0.26, 0]); ps[1].a = -p.gira * 0.4; ps[2].a = -p.gira * 0.4;
    olha(s, t, [0, 0.1, 0.1], [0.12, -0.5, 0], [0.66, 0.4, 0.4], [1.15, -0.4, 0.1], [1.6, 0.35, 0.2], [2.1, 0, 0]); pisca(s, t, 0.64, 1.58, 2.08); desigual(s, Math.floor(t / 0.62) % 2 ? 1 : 0, 0.9);
  },
  curioso(s, t) { // avança aos pouquinhos, como quem caça, e recua de uma vez
    const { p, ps } = s, T = t % 4; respira(s, 0.6); const f = (q: number) => c(T, [q - 0.18, 0], [q - 0.04, 0.12], [q + 0.06, -0.16, 'o'], [q + 0.22, 0]); p.x = c(T, [0, 0], [0.5, 0.03], [0.6, -0.14, 'o'], [1.15, -0.12], [1.25, -0.27, 'o'], [1.8, -0.25], [1.9, -0.4, 'o'], [3, -0.4], [3.12, -0.42], [3.3, 0, 'o'], [4, 0]); p.amassa += f(0.55) + f(1.2) + f(1.85) + c(T, [2.9, 0], [3.06, 0.2], [3.16, -0.2, 'o'], [3.4, 0.1], [3.6, 0]); p.gira = c(T, [0, 0], [0.5, 0.1], [1.8, 0.18], [2.2, 0.3], [2.9, 0.28], [3.2, -0.12, 'o'], [3.6, 0]); ps[0].x = seno(T * 26) * 0.03 * dura(T, 2, 2.9); ps[1].a = seno(T * 9) * 0.12; ps[2].a = seno(T * 9 + 1.4) * 0.16; p.curva += c(T, [0, 0], [2, -0.12], [2.9, -0.12], [3.3, 0.06], [3.8, 0]);
    olha(s, T, [0, 0.1, 0.1], [0.3, -0.5, 0.15], [2, -0.6, -0.1], [2.5, -0.6, 0.3], [3.05, 0.2, 0.2], [3.6, 0.1, 0.1]); pisca(s, T, 1.1, 1.74, 3.5); if (T > 0.3 && T < 2) desigual(s, 0, 0.7); else if (T >= 2 && T < 3.1) arregala(s, 0.6);
  },
  pensando(s, t) { // como o ponteiro quando espera: uma rodinha de pontos gira, e ele tamborila a ponta
    const { p, ps, f } = s, P = 4, T = t % P, bate = dura(T, 0.2, 1.4, 0.15) + dura(T, 2.2, 3.2, 0.15); respira(s, 0.7); ps[0].y = Math.max(0, seno(T * 15)) * 0.13 * bate; ps[0].x = -ps[0].y; p.gira = c(T, [0, 0.03], [0.4, 0.15], [1.5, 0.13], [1.9, -0.15], [3.2, -0.13], [P, 0.03]); p.curva -= p.gira * 0.9; p.x = -p.gira * 0.2; p.amassa += c(T, [1.5, 0], [1.66, 0.1], [1.9, -0.06], [2.1, 0], [3.3, 0], [3.5, 0.1], [3.7, 0]); ps[1].a = seno(t * 2.4) * 0.14; ps[2].a = seno(t * 2.4 + 1.3) * 0.14;
    olha(s, T, [0, 0.1, 0.5], [0.3, -0.35, 0.4], [1.1, 0.05, 0.55], [1.8, 0.45, 0.3], [2.6, 0.1, -0.2], [3.5, 0.1, 0.5]); pisca(s, T, 1.06, 2.54, 3.45); if (T > 2.6 && T < 3.4) desigual(s, 0, 0.9);
    const n = Math.floor(t * 9), on = vai(t, 0.1, 0.4); for (let i = 0; i < 7; i++) { const a = PI / 2 - (i / 7) * 2 * PI, idade = (((n - i) % 7) + 7) % 7; s.bolinhas.push({ x: 0.12 + cosseno(a) * 0.23, y: f.alto + 0.66 + seno(a) * 0.23, r: (0.078 - idade * 0.0075) * on, o: 1 - idade * 0.11 }); }
  },
  preocupado(s, t) { // baixa a ponta, se encolhe e espia de rabo de olho
    const { p, ps, bolinhas } = s, T = Math.max(0, t - 0.4) % 4, on = c(t, [0, 0], [0.1, -0.2], [0.36, 1, 'b']), tr = dura(T, 0, 0.7) + dura(T, 2.4, 3.3); pinta(s, 'medo'); ps[0].x = 0.2 * on + tr * treme(s, 0.03); ps[0].y = -0.22 * on + c(T, [0.9, 0], [1.3, 0.2], [2.2, 0.18], [2.4, 0, 'o']); ps[1].a = -0.4 * on + treme(s, 0.04); ps[2].a = 0.4 * on - treme(s, 0.04); p.gira = on * 0.18 + c(T, [0.9, 0], [1.4, -0.22], [2.2, -0.2], [2.4, 0.05, 'o'], [3.4, 0]); p.amassa = c(t, [0, 0], [0.1, -0.12], [0.34, 0.18, 'o'], [0.6, 0.08]) + c(T, [2.2, 0], [2.42, 0.12, 'o'], [3, 0]); p.x = on * 0.1 + tr * treme(s, 0.024); p.murcha = 0.25 * on;
    olha(s, T, [0, 0.35, -0.3], [0.95, -0.1, -0.05], [1.3, -0.5, 0.05], [2.3, 0.35, -0.3], [3.3, 0, -0.2]); pisca(s, T, 1.2, 2.24, 3.26); const u = (T - 1.4) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: 1.02, y: 1.02 - u * u * 0.8, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // a ponta vai caindo e ele acaba escorado de lado
    const { p, ps, bolinhas } = s, on = vai(t, 0.2, 1.5), P = 6.8, T = Math.max(0, t - 1.4) % P, cai = c(T, [0, 0], [5.4, 1, 'l'], [5.54, -0.2, 'o'], [6.1, 0], [P, 0]), ar = 0.5 - 0.5 * cosseno(t * 1.25); pinta(s, 'sono'); p.gira = on * (0.2 + cai * 0.24); ps[0].x = on * (0.06 + cai * 0.1); ps[0].y = -on * (0.1 + cai * 0.16); p.amassa = on * (0.12 - ar * 0.1) + c(T, [5.4, 0], [5.5, -0.12, 'o'], [5.9, 0]); ps[1].a = -on * (0.18 - ar * 0.16); ps[2].a = on * (0.18 - ar * 0.12); p.vira = 0; p.sobe = -0.14 * on; p.murcha = 0.2 * on;
    if (t > 1.2) for (let i = 0; i < 3; i++) { const u = (t * 0.3 + i / 3) % 1; bolinhas.push({ x: 0.8 + u * 0.32 + seno(u * 7 + i) * 0.08, y: 1.15 + u * 0.75, r: (0.035 + u * 0.085) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // uma bolinha passa voando, ele acompanha e dá o bote
    const { p, ps } = s; respira(s, 0.5); const bx = c(t, [0, 1.15], [0.5, 0.5], [1, -0.6], [1.36, -1.25]), by = 1.75 + seno(t * 6) * 0.18, pega = 1.4; p.vira = c(t, [0, 0.1], [0.15, 0.5], [0.5, 0.2], [1, -0.35], [1.35, -0.55], [1.8, -0.2], [2.2, 0.1]); p.sobe = 0.35; const b = bote(t, 1.34); p.x = -b * 0.2; p.y = Math.max(0, b) * 0.3; p.amassa += b < 0 ? -b * 0.5 : -b * 0.14; p.gira = c(t, [0, 0], [0.5, -0.12], [1.1, 0.12], [1.34, 0.18], [1.5, 0], [2, 0]); ps[0].x = -Math.max(0, b) * 0.12; ps[0].y = Math.max(0, b) * 0.12; ps[2].a = seno(t * 16) * 0.16 * dura(t, 0.7, 1.35);
    if (t < pega) s.bolinhas.push({ x: bx, y: by, r: 0.11 * Math.min(1, t * 6), o: 1 }); estalo(s, t, pega, -1.25, 1.72); if (t < 1.4) arregala(s, 0.4); else if (t > 1.55 && t < 2.15) pinta(s, 'feliz');
  },
  mania2(s, t) { // clica sozinha, no ritmo
    const { p, ps } = s, b = bote(t, 0.4) + bote(t, 0.72) + bote(t, 1.5); respira(s, 0.6); p.x = -b * 0.14; p.y = Math.max(0, b) * 0.1; ps[0].x = -b * 0.1; ps[0].y = b * 0.1; p.amassa += b < 0 ? -b * 0.24 : 0; ps[1].a = -b * 0.24; ps[2].a = b * 0.24; olha(s, t, [0, 0.15, 0.12], [0.2, -0.3, 0.3], [1, 0.2, 0.1], [1.3, -0.3, 0.3], [2, 0.15, 0.12]);
  },
};
