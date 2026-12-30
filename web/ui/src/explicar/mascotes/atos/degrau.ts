// Degrau: sobe um bloco por vez. A bolinha usa ele de escada, e ele usa o próprio bloco de braço.
import { arregala, desigual, pinta, umOlho } from '../jeitos';
import { dura, k as c, mix, seno, vai, voo } from '../tempo';
import { confete, olha, pisca, respira, treme, type Atos } from './comum';
import type { Instante } from '../jeitos';

/** 0 é o bloco de cima, à esquerda; 1 é o de baixo, à direita. */
const bloco = (s: Instante, i: number, y: number, x = 0, a = 0) => { s.ps[i].y += y; s.ps[i].x += x; s.ps[i].a += a; };
/** A bolinha que sobe a escada: do chão ao primeiro degrau, ao segundo e ao alto. `u` vai de 0 a 3. */
const sobe = (s: Instante, u: number, r: number, o = 1) => { const px = [1.32, 0.72, -0.28, -0.28], py = [s.f.chao + 0.14, 0.3 + s.ps[1].y, 1.06 + s.ps[0].y, 1.9], i = Math.min(2, Math.floor(u)), d = u - i; s.bolinhas.push({ x: mix(px[i], px[i + 1], d), y: mix(py[i], py[i + 1], d) + 4 * d * (1 - d) * (i < 2 ? 0.42 : 0), r, o }); };

export const DEGRAU: Atos = {
  cumprimenta(s, t) { // marcha no lugar e levanta o bloco de cima como quem ergue a mão
    const { p } = s, m = dura(t, 0.1, 0.95, 0.1), q = seno(t * 14.5), on = dura(t, 0.95, 2.2, 0.2), w = seno(t * 15); bloco(s, 0, m * Math.max(0, q) * 0.32 + on * (0.34 + w * 0.09), on * w * 0.1, on * w * 0.12); bloco(s, 1, m * Math.max(0, -q) * 0.32 - on * 0.03); p.gira = -m * q * 0.1 + on * (0.05 - w * 0.03); p.x = m * q * 0.05; p.curva = m * q * 0.1 - on * 0.1; p.amassa = c(t, [0, 0], [0.08, 0.14], [0.2, 0], [0.85, 0], [0.95, 0.18], [1.1, -0.08, 'o'], [1.3, 0], [2.1, 0], [2.22, 0.14, 'o'], [2.4, 0]);
    olha(s, t, [0, 0.2, 0.05], [0.1, 0, 0.1], [0.95, 0, 0.35], [1.3, 0.1, 0.1]); if (t < 0.9) arregala(s, 0.3); else if (t < 1.65) pinta(s, 'feliz'); else if (t < 2.08) umOlho(s, 1, 'feliz');
  },
  ideia(s, t) { // a bolinha sobe os degraus aos pulos e, no alto, ele salta junto
    const { p } = s, u = c(t, [0.1, 0], [0.42, 1, 'l'], [0.74, 2, 'l'], [0.86, 2]), v = c(t, [0.86, 0], [1.2, 1, 'o'], [1.9, 1.06]), some = 1 - vai(t, 1.95, 2.1); if (t > 0.06) sobe(s, u + v * 0.9, 0.16 * Math.min(1, (t - 0.06) * 9) * some, some);
    bloco(s, 1, c(t, [0.4, 0], [0.47, -0.14, 'o'], [0.6, 0.05], [0.72, 0], [0.86, 0.12], [0.98, 0.3, 'o'], [1.3, 0.16], [1.6, 0])); bloco(s, 0, c(t, [0.72, 0], [0.8, -0.2, 'o'], [0.92, 0.4, 'o'], [1.2, 0.18], [1.7, 0])); p.y = voo(t, 0.88, 0.44) * 0.44; p.amassa = c(t, [0, 0], [0.42, 0], [0.48, 0.08, 'o'], [0.6, 0], [0.74, 0.06], [0.84, 0.3], [0.94, -0.2, 'o'], [1.28, -0.03], [1.35, 0.24, 'o'], [1.5, -0.07], [1.7, 0]);
    olha(s, t, [0, 0.3, 0], [0.08, 0.6, -0.4], [0.34, 0.5, 0.1], [0.6, -0.1, 0.5], [0.95, -0.05, 0.75], [1.8, 0.1, 0.3]); if (t < 1.3) arregala(s, t < 0.85 ? 0.5 : 0.95); else pinta(s, 'feliz');
  },
  surpreso(s, t) { // os blocos se afastam num estalo e voltam a encaixar
    const { p } = s, e = c(t, [0, 0], [0.06, -0.1], [0.14, 1, 'o'], [0.7, 0.85], [0.84, -0.14, 'i'], [1, 0]); bloco(s, 0, e * 0.26, -e * 0.24 + dura(t, 0.2, 0.7) * treme(s, 0.03), e * 0.14); bloco(s, 1, -e * 0.04, e * 0.24 - dura(t, 0.2, 0.7) * treme(s, 0.03), e * -0.06); p.y = voo(t, 0.06, 0.32) * 0.36; p.amassa = c(t, [0, 0], [0.05, 0.22], [0.13, -0.16, 'o'], [0.37, -0.02], [0.44, 0.18, 'o'], [0.6, 0], [0.82, 0], [0.9, 0.14, 'o'], [1.1, 0]); p.x = c(t, [0, 0], [0.38, -0.12, 'o'], [1.4, 0]);
    olha(s, t, [0, 0.2, 0.05], [0.06, 0.1, 0.1], [0.9, 0.35, 0], [1.15, -0.2, 0.1]); pisca(s, t, 0.82, 1.12); arregala(s, c(t, [0, 0], [0.06, 1.2], [0.8, 0.8], [1.4, 0]));
  },
  comemora(s, t) { // sobe em si mesmo quatro vezes e pula lá do alto
    const { p } = s, k = Math.min(3.999, t / 0.32), n = Math.floor(k), d = k - n, sob = t < 1.28; const y = sob ? 4 * d * (1 - d) : 0; bloco(s, n % 2, y * (n % 2 ? 0.24 : 0.42), (n % 2 ? 1 : -1) * y * 0.05); p.y = sob ? (n + vai(d, 0.2, 0.9)) * 0.07 : c(t, [1.28, 0.28], [1.44, 0.2], [1.5, 0.24], [1.8, 0.78, 'o'], [2.14, 0, 'i']); p.gira = sob ? (n % 2 ? 1 : -1) * y * 0.13 : -vai(t, 1.5, 2.1) * 0; p.roda = vai(t, 1.52, 2.08); p.amassa = c(t, [1.28, 0], [1.44, 0.3], [1.54, -0.24, 'o'], [2.1, -0.06], [2.2, 0.36, 'o'], [2.36, -0.1], [2.52, 0.03], [2.7, 0]); if (!sob) { bloco(s, 0, c(t, [1.5, 0], [1.7, 0.2], [2.1, 0.1], [2.22, -0.14, 'o'], [2.4, 0])); bloco(s, 1, c(t, [1.5, 0], [1.7, -0.08], [2.2, 0.1, 'o'], [2.4, 0])); }
    olha(s, t, [0, 0, 0.1], [0.1, 0, 0.45], [1.3, 0, -0.2], [1.55, 0, 0.3], [2.2, 0.1, 0.1]); pinta(s, 'feliz'); confete(s, t, 1.6, 0, 1.1, 8, 0.9); confete(s, t, 2.14, 0, 0.7, 9, 1);
  },
  orgulhoso(s, t) { // cresce um degrau
    const { p } = s, r = c(t, [0, 0], [0.16, -0.2], [0.44, 1, 'b'], [2.75, 1], [2.95, -0.1, 'i'], [3.15, 0]); bloco(s, 0, 0.32 * r + seno(t * 2.8) * 0.02 * r); bloco(s, 1, 0.08 * r); p.amassa = c(t, [0, 0], [0.16, 0.2], [0.4, -0.12, 'b'], [2.8, -0.08], [2.98, 0.16, 'o'], [3.15, 0]); p.gira = Math.max(0, r) * (0.05 + seno(t * 1.8) * 0.04); p.curva = -Math.max(0, r) * 0.12; olha(s, t, [0, 0.2, 0], [0.2, 0.2, 0.4], [1.42, -0.45, 0], [2.12, 0.25, 0.4]); if (t < 0.18 || t > 2.95) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 0, 'aberto');
  },
  confuso(s, t) { // gangorra: um bloco sobe, o outro desce, e troca
    const { p } = s, g = c(t, [0, 0], [0.12, 0.1], [0.4, -1, 'b'], [0.95, -0.95], [1.3, 1, 'b'], [1.9, 0.95], [2.25, 0, 'b']); bloco(s, 0, g * 0.2); bloco(s, 1, -g * 0.15); p.gira = -g * 0.22; p.curva = g * 0.2; p.amassa = c(t, [0, 0], [0.12, 0.1], [0.4, -0.04], [0.98, 0.04], [1.1, 0.12], [1.32, -0.05], [2, 0.08], [2.3, 0]); olha(s, t, [0, 0.2, 0.05], [0.14, 0.45, 0.3], [0.7, 0.1, 0.45], [1.1, -0.4, 0.35], [1.7, 0, 0.45], [2.15, 0.2, 0.05]); pisca(s, t, 1.08, 2.12); desigual(s, t < 1.12 ? 1 : 0, 1);
  },
  curioso(s, t) { // o bloco de cima sobe como periscópio, olha para um lado, para o outro, e desce
    const { p } = s, T = t % 4.4, h = c(T, [0, 0], [0.2, -0.14], [0.6, 0.42, 'b'], [3.2, 0.4], [3.42, -0.1, 'i'], [3.6, 0]); respira(s, 0.6); bloco(s, 0, h, c(T, [0.7, 0], [1, 0.12, 'b'], [1.8, 0.12], [2.1, -0.16, 'b'], [3.1, -0.14], [3.3, 0]), c(T, [0.7, 0], [1, -0.16, 'b'], [1.8, -0.14], [2.1, 0.17, 'b'], [3.1, 0.15], [3.3, 0])); bloco(s, 1, -Math.max(0, h) * 0.12); p.amassa += c(T, [0, 0], [0.2, 0.18], [0.5, -0.1], [3.2, -0.05], [3.46, 0.2, 'o'], [3.62, -0.04], [3.8, 0]); p.curva += c(T, [0.7, 0], [1, 0.18, 'b'], [1.8, 0.16], [2.1, -0.2, 'b'], [3.1, -0.18], [3.4, 0]); p.x = c(T, [0.7, 0], [1, 0.06], [1.8, 0.06], [2.1, -0.08], [3.1, -0.08], [3.4, 0]);
    olha(s, T, [0, 0.2, 0.05], [0.2, 0, -0.2], [0.5, 0, 0.3], [0.86, 0.6, 0.15], [1.4, 0.6, -0.3], [1.95, -0.6, 0.15], [2.6, -0.6, -0.2], [3.2, 0.2, 0.05]); pisca(s, T, 1.92, 3.4); if (T > 0.6 && T < 1.9) desigual(s, 1, 0.9); else if (T > 2 && T < 3.2) desigual(s, 0, 0.9);
  },
  pensando(s, t) { // uma bolinha sobe a escada, para no alto, desce, e ele acompanha com os olhos
    const { p } = s, P = 4.6, T = t % P, u = c(T, [0.1, 0], [0.5, 1, 'l'], [0.7, 1], [1.1, 2, 'l'], [2.5, 2], [2.9, 1, 'l'], [3.1, 1], [3.5, 0, 'l'], [P, 0]), r = 0.12 * vai(T, 0.02, 0.16) * (1 - vai(T, 3.6, 3.8)); respira(s, 0.6);
    for (const [q, i] of [[0.5, 1], [2.9, 1], [1.1, 0]] as const) { bloco(s, i, c(T, [q - 0.02, 0], [q + 0.05, -0.1, 'o'], [q + 0.18, 0.03], [q + 0.32, 0])); p.amassa += c(T, [q - 0.02, 0], [q + 0.05, 0.05, 'o'], [q + 0.24, 0]); } const pinga = T > 1.1 && T < 2.5 ? Math.abs(seno((T - 1.1) * 6.73)) * 0.24 : 0; if (r > 0.004) { sobe(s, u, r); const b = s.bolinhas[s.bolinhas.length - 1]; b.y += pinga; }
    if (T > 1.2 && T < 2.5) bloco(s, 0, -Math.max(0, 0.08 - pinga * 0.8)); p.gira = c(T, [0, -0.04], [0.5, -0.06], [1.3, 0.06], [2.5, 0.05], [3.3, -0.07], [P, -0.04]); p.curva += c(T, [0, 0.1], [0.6, 0.12], [1.4, -0.12], [2.5, -0.1], [3.2, 0.14], [P, 0.1]);
    p.vira = c(T, [0, 0.4], [0.3, 0.6], [0.7, 0.5], [1.1, -0.1], [2.5, -0.05], [2.9, 0.5], [3.5, 0.6], [3.9, 0.3], [P, 0.4]); p.sobe = c(T, [0, -0.2], [0.3, 0], [0.7, 0.2], [1.1, 0.55], [2.5, 0.55], [2.9, 0.15], [3.5, -0.4], [4, 0.15], [P, -0.2]); pisca(s, T, 1.7, 3.62); if (T > 3.75 && T < 4.4) desigual(s, 0, 1);
  },
  preocupado(s, t) { // os blocos se fecham, ele treme e espia por cima
    const { p, bolinhas, f } = s, T = Math.max(0, t - 0.4) % 4, on = c(t, [0, 0], [0.12, -0.2], [0.38, 1, 'b']), tr = dura(T, 0, 0.75) + dura(T, 2.4, 3.3); pinta(s, 'medo'); bloco(s, 0, -0.1 * on + c(T, [0.9, 0], [1.35, 0.24], [2.2, 0.22], [2.38, 0, 'i']), 0.05 * on + tr * treme(s, 0.03)); bloco(s, 1, 0.04 * on, -0.12 * on - tr * treme(s, 0.03)); p.murcha = 0.26 * on; p.amassa = c(t, [0, 0], [0.12, -0.1], [0.34, 0.22, 'o'], [0.6, 0.12]) + c(T, [0.9, 0], [1.3, -0.06], [2.2, -0.04], [2.4, 0.12, 'o'], [3, 0]); p.x = -0.08 * on + tr * treme(s, 0.02); p.curva = c(T, [0, -0.1], [0.9, -0.08], [1.4, 0.16], [2.2, 0.14], [2.4, -0.14, 'o'], [4, -0.1]); p.gira = -p.curva * 0.3;
    olha(s, T, [0, -0.3, -0.3], [0.95, 0, -0.1], [1.35, 0.5, 0.05], [2.3, -0.4, -0.3], [3.3, 0, -0.2]); pisca(s, T, 1.25, 2.24, 3.26); const u = (T - 1.4) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: -f.largo - 0.16, y: f.alto * 0.9 - u * u * 0.9, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // os blocos sobem e descem com o ar, como pistões cansados
    const { p, bolinhas } = s, on = vai(t, 0.2, 1.3), w = t * 1.2, ar = 0.5 - 0.5 * Math.cos(w); pinta(s, 'sono'); bloco(s, 0, on * (-0.2 + ar * 0.2), 0, on * (0.06 + 0.06 * (1 - ar))); bloco(s, 1, on * (0.1 - ar * 0.12)); p.amassa = on * (0.13 - ar * 0.1); p.murcha = 0.24 * on; p.gira = on * (0.04 - ar * 0.05); p.curva = on * seno(w * 0.5) * 0.08; p.vira = 0.05; p.sobe = -0.14 * on;
    if (t > 1.2) for (let i = 0; i < 3; i++) { const u = (t * 0.26 + i / 3) % 1; bolinhas.push({ x: 0.66 + u * 0.42 + seno(u * 7 + i) * 0.08, y: 0.62 + u * 1.05, r: (0.035 + u * 0.09) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // o bloco de baixo tenta alcançar o de cima e quase consegue
    const { p } = s; respira(s, 0.5); bloco(s, 1, c(t, [0, 0], [0.18, -0.1], [0.4, 0.3, 'o'], [0.6, 0.24], [0.74, 0.16], [0.98, 0.56, 'o'], [1.3, 0.5], [1.44, -0.12, 'i'], [1.6, 0.04], [1.8, 0]) + dura(t, 0.95, 1.32) * treme(s, 0.02)); bloco(s, 0, c(t, [0.9, 0], [1.1, -0.1], [1.42, -0.08], [1.52, 0.08, 'o'], [1.8, 0])); p.gira = c(t, [0, 0], [0.4, 0.07], [1, 0.12], [1.35, 0.1], [1.5, -0.04, 'o'], [1.8, 0]); p.amassa += c(t, [1.38, 0], [1.48, 0.16, 'o'], [1.7, 0]); olha(s, t, [0, 0.2, 0.06], [0.2, 0.6, -0.3], [0.9, 0.6, 0.1], [1.5, 0, 0.1], [2, 0.2, 0.06]); if (t > 0.4 && t < 1.4) arregala(s, 0.4); else if (t > 1.5 && t < 2.1) pinta(s, 'calmo');
  },
  mania2(s, t) { // batuca com os blocos
    const { p } = s, on = dura(t, 0.1, 2.1, 0.15), q = seno(t * 11.5); respira(s, 0.5); bloco(s, 0, on * Math.max(0, q) * 0.2); bloco(s, 1, on * Math.max(0, -q) * 0.2); p.gira = -on * q * 0.05; p.curva += on * q * 0.07; p.vira = 0.2 + on * q * 0.15; p.sobe = 0.06 + on * 0.1; if (t > 0.5 && t < 1.9) pinta(s, 'feliz');
  },
};
