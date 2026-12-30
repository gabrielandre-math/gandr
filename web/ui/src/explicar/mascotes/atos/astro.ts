// Astro: atleta. Cinco braços, dois viram pernas: dá estrela, conta nos dedos e faz malabarismo.
import { arregala, desigual, estica, pinta, todas, umOlho } from '../jeitos';
import { cosseno, dura, k as c, seno, vai, voo } from '../tempo';
import { confete, olha, pisca, respira, treme, type Atos } from './comum';
import type { Instante } from '../jeitos';

/** 0 é a cabeça, 1 e 4 são os braços da direita e da esquerda, 2 e 3 são as pernas. */
const anda = (s: Instante, q: number, n: number) => { estica(s, 2, -Math.max(0, q) * 0.2 * n); estica(s, 3, -Math.max(0, -q) * 0.2 * n); s.p.gira += -q * 0.07 * n; s.ps[1].a += q * 0.2 * n; s.ps[4].a += q * 0.2 * n; };

export const ASTRO: Atos = {
  cumprimenta(s, t) { // polichinelo e tchau com os dois braços
    const { p, ps } = s, on = dura(t, 0.75, 2.25, 0.2), w = seno(t * 17);
    p.y = voo(t, 0.14, 0.3) * 0.3 + voo(t, 0.48, 0.26) * 0.16; p.amassa = c(t, [0, 0], [0.11, 0.24], [0.2, -0.12, 'o'], [0.43, 0.16, 'o'], [0.55, -0.08], [0.76, 0.14, 'o'], [0.92, 0]);
    const x = c(t, [0, 0], [0.14, -0.1], [0.28, 1, 'o'], [0.46, 0.1], [0.6, 0.8, 'o'], [0.8, 0]); ps[2].a = x * 0.24; ps[3].a = -x * 0.24; ps[1].a = x * 0.6 + on * (0.42 + w * 0.32); ps[4].a = -x * 0.6 - on * (0.3 - seno(t * 17 + 1.2) * 0.26); estica(s, 1, on * 0.16); estica(s, 4, on * 0.1);
    p.gira = on * w * 0.06; p.curva = -on * seno(t * 17 - 0.9) * 0.1; if (t > 0.9) anda(s, seno(t * 8.5) * on, 0.7); ps[0].a = on * w * -0.12; olha(s, t, [0, -0.2, 0.1], [0.1, 0, -0.2], [0.24, -0.1, 0.2]); if (t > 0.3 && t < 1.5) pinta(s, 'feliz'); else if (t >= 1.5 && t < 1.98) umOlho(s, 1, 'feliz');
  },
  ideia(s, t) { // encolhe tudo e solta um braço por vez, até brilhar
    const { p, ps } = s; ps.forEach((q, i) => { const a = 0.3 + i * 0.09; estica(s, i, c(t, [0, 0], [0.26, -0.17], [a, -0.17], [a + 0.1, 0.32, 'o'], [a + 0.24, 0.1], [1.5, 0.14], [1.9, 0]) + dura(t, 0.95, 1.65, 0.12) * seno(t * 20 - i * 1.26) * 0.09); q.a = c(t, [0, 0], [0.26, 0.08], [a + 0.1, 0]); });
    p.giro = c(t, [0, 0], [0.28, 0.12], [0.86, -1, 's'], [2.3, -1]); p.y = voo(t, 0.74, 0.44) * 0.46; p.amassa = c(t, [0, 0], [0.26, 0.2], [0.6, 0.12], [0.74, 0.26], [0.82, -0.14, 'o'], [1.15, -0.02], [1.22, 0.2, 'o'], [1.36, -0.06], [1.5, 0]);
    olha(s, t, [0, -0.2, 0.1], [0.06, 0, -0.3], [0.7, 0, 0.5], [1.4, 0, 0.2]); if (t < 0.3) p.fecha = 0.35; else if (t < 1.25) arregala(s, 0.95); else pinta(s, 'feliz');
    const u = (t - 0.98) / 0.7; if (u > 0 && u < 1) for (let i = 0; i < 5; i++) { const a = Math.PI / 2 + i * 1.2566 + 0.628, r = 1.02 + (1 - (1 - u) ** 3) * 0.42; s.bolinhas.push({ x: cosseno(a) * r, y: 0.24 + seno(a) * r, r: 0.1 * Math.min(1, u * 8) * (1 - u * u), o: 1 }); }
  },
  surpreso(s, t) { // vira uma estrela dura, na ponta dos pés
    const { p, ps } = s, e = c(t, [0, 0], [0.07, -0.16], [0.19, 0.34, 'o'], [0.7, 0.26], [1, 0]), tr = dura(t, 0.4, 0.95); ps.forEach((q, i) => { estica(s, i, e); q.a = tr * treme(s, 0.05) * (i % 2 ? 1 : -1); }); p.y = voo(t, 0.07, 0.34) * 0.42; p.amassa = c(t, [0, 0], [0.06, 0.2], [0.13, -0.18, 'o'], [0.4, -0.04], [0.47, 0.14, 'o'], [0.6, -0.12], [0.95, -0.1], [1.15, 0]); p.x = c(t, [0, 0], [0.07, 0], [0.4, 0.14, 'o'], [1.4, 0]); p.gira = c(t, [0, 0], [0.14, -0.14, 'o'], [0.6, 0], [1.4, 0]) + tr * seno(t * 12) * 0.05;
    olha(s, t, [0, -0.2, 0.1], [0.07, -0.3, 0.1], [0.72, 0.3, 0.1], [0.98, -0.3, 0.1]); pisca(s, t, 0.66, 1); arregala(s, c(t, [0, 0], [0.07, 1.15], [0.8, 0.75], [1.4, 0]));
  },
  comemora(s, t) { // estrela para lá, estrela para cá e espacate no ar
    const { p, ps } = s; p.x = c(t, [0, 0], [0.1, -0.06], [0.78, 0.4], [0.9, 0.42], [1.56, -0.32], [1.72, -0.32], [2.3, 0], [2.8, 0]); p.giro = c(t, [0, 0], [0.1, 0.12], [0.78, -2.06], [0.86, -2], [0.94, -2.1], [1.58, 0.06], [1.66, 0]); p.y = voo(t, 0.14, 0.32) * 0.16 + voo(t, 0.46, 0.32) * 0.16 + voo(t, 0.96, 0.3) * 0.16 + voo(t, 1.26, 0.3) * 0.16 + voo(t, 1.8, 0.52) * 0.58;
    p.amassa = c(t, [0, 0], [0.1, 0.16], [0.2, 0], [0.8, 0], [0.88, 0.14, 'o'], [0.98, 0], [1.6, 0], [1.76, 0.32], [1.84, -0.24, 'o'], [2.26, -0.05], [2.34, 0.3, 'o'], [2.48, -0.08], [2.64, 0]); const e = dura(t, 1.86, 2.3, 0.1); ps[2].a = e * 0.5; ps[3].a = -e * 0.5; estica(s, 2, e * 0.16); estica(s, 3, e * 0.16);
    const alto = dura(t, 1.84, 2.72, 0.14); ps[1].a += alto * (0.5 + seno(t * 20) * 0.1); ps[4].a -= alto * (0.5 - seno(t * 20) * 0.1); estica(s, 1, alto * 0.18); estica(s, 4, alto * 0.18); olha(s, t, [0, 0, 0.1], [0.1, 0.3, 0], [0.9, -0.3, 0], [1.76, 0, 0.35]); pinta(s, 'feliz'); confete(s, t, 0.82, 0.4, 0.8, 5, 0.7); confete(s, t, 1.9, 0, 0.9, 11, 1.15);
  },
  orgulhoso(s, t) { // mostra o muque de um lado e do outro
    const { p, ps } = s, r = dura(t, 0.1, 3, 0.3), l = c(t, [0, 0], [0.5, 1, 'b'], [1.3, 1], [1.55, -1, 'b'], [2.7, -1], [3, 0]); ps[1].a = r * (0.36 + l * 0.32); ps[4].a = -r * (0.36 - l * 0.32); estica(s, 1, r * Math.max(0, l) * 0.18); estica(s, 4, r * Math.max(0, -l) * 0.18); estica(s, 0, r * 0.12); p.curva = -l * 0.2; p.gira = l * 0.05; p.amassa = c(t, [0, 0], [0.15, 0.18], [0.4, -0.12, 'b'], [1.4, 0.04], [1.6, -0.12], [2.8, -0.08], [3.1, 0]) + r * seno(t * 13) * 0.012; ps[2].a = 0.1 * r; ps[3].a = -0.1 * r; ps[0].a = l * -0.16;
    olha(s, t, [0, -0.2, 0], [0.2, 0.35, 0.3], [1.42, -0.4, 0.05], [2.12, -0.35, 0.35]); if (t < 0.18 || t > 2.95) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 0, 'aberto');
  },
  confuso(s, t) { // coça a cabeça, equilibrado num pé só
    const { p, ps } = s, on = dura(t, 0.12, 2.4, 0.26), coça = seno(t * 21) * dura(t, 0.4, 1.15, 0.1) + seno(t * 21) * dura(t, 1.5, 2.1, 0.1); ps[1].a = on * (0.78 + coça * 0.14); estica(s, 1, on * 0.1); ps[0].a = on * (0.16 - coça * 0.12); ps[4].a = on * 0.3; estica(s, 3, -on * 0.22); ps[3].a = -on * 0.2; p.gira = c(t, [0, 0], [0.36, -0.18, 'b'], [1.1, -0.14], [1.32, 0.12, 'b'], [2.1, 0.08], [2.5, 0]) + on * seno(t * 5) * 0.05; p.curva = -p.gira * 1.3; p.x = on * 0.05; p.amassa = c(t, [0, 0], [0.13, 0.12], [0.34, -0.08], [1.2, 0.06], [1.36, -0.06], [2.3, 0], [2.42, 0.1, 'o'], [2.6, 0]);
    olha(s, t, [0, -0.2, 0.1], [0.15, 0.4, 0.4], [0.8, 0, 0.5], [1.22, -0.45, 0.3], [2, 0, 0.1]); pisca(s, t, 1.18, 1.95); desigual(s, t < 1.2 ? 1 : 0, 1);
  },
  curioso(s, t) { // vai na ponta dos pés, para com a mão na testa e volta depressa
    const { p, ps } = s, T = t % 4.3, a = dura(T, 0.3, 1.25, 0.15), b = dura(T, 3.3, 3.9, 0.1), v = dura(T, 1.2, 3.2, 0.25); respira(s, 0.7); p.x = c(T, [0, 0], [0.3, 0], [1.25, -0.32], [3.3, -0.32], [3.9, 0]); anda(s, seno((T - 0.3) * 13.2) * a, 1); anda(s, seno((T - 3.3) * 21) * b, 1); p.y = (a * Math.abs(seno((T - 0.3) * 13.2)) + b * Math.abs(seno((T - 3.3) * 21))) * 0.08;
    p.amassa += -a * 0.1 - v * 0.1 + c(T, [0, 0], [0.16, 0.14], [0.3, 0], [3.16, 0], [3.28, 0.18], [3.4, 0], [3.9, 0], [4, 0.12, 'o'], [4.2, 0]); ps[4].a -= v * 0.62; estica(s, 4, v * 0.06); p.curva += -v * 0.3; p.gira += v * 0.07; ps[0].a += v * 0.14;
    olha(s, T, [0, -0.2, 0.1], [0.12, -0.55, 0.1], [1.4, -0.6, 0.25], [2, -0.55, -0.25], [2.6, -0.62, 0.1], [3.2, 0.4, 0], [4, -0.2, 0.1]); pisca(s, T, 1.36, 3.14); if (T > 1.35 && T < 3.1) desigual(s, 0, 0.9);
  },
  pensando(s, t) { // conta nos braços: um, dois, três, quatro, cinco; perde a conta e sacode tudo
    const { p, ps } = s, P = 4.8, T = t % P, ordem = [1, 0, 4, 3, 2]; respira(s, 0.7); const zera = dura(T, 3.75, 4.5, 0.12);
    ordem.forEach((i, n) => { const q = 0.35 + n * 0.62, u = c(T, [q, 0], [q + 0.14, 1.5, 'o'], [q + 0.3, 1], [3.7, 1], [3.86, 0]); estica(s, i, u * 0.15 - (1 - Math.min(1, u)) * 0.05 * vai(T, 0, 0.3) * (1 - vai(T, 4.4, 4.7)) + zera * seno(T * 30 + i * 2) * 0.05); ps[i].a = zera * seno(T * 30 + i) * 0.14; p.amassa += c(T, [q - 0.08, 0], [q, 0.05], [q + 0.12, -0.05, 'o'], [q + 0.3, 0]); });
    p.gira = c(T, [0, 0], [0.5, -0.09], [1.1, 0], [1.7, 0.09], [2.3, 0.07], [2.9, -0.07], [3.6, 0], [P, 0]) + zera * seno(T * 30) * 0.05; p.curva -= p.gira * 1.4; olha(s, T, [0, 0, 0.35], [0.3, 0.45, 0.25], [0.95, 0, 0.6], [1.55, -0.45, 0.25], [2.2, -0.4, -0.35], [2.8, 0.4, -0.35], [3.5, 0, 0.45], [4.5, 0, 0.3]); pisca(s, T, 0.9, 2.14, 4.48); if (zera > 0.5) p.fecha = Math.min(p.fecha, 0.3); else if (T > 3.3 && T < 3.72) desigual(s, 0, 1);
  },
  preocupado(s, t) { // junta os joelhos e rói a mão
    const { p, ps, bolinhas, f } = s, T = Math.max(0, t - 0.4) % 4, on = c(t, [0, 0], [0.12, -0.1], [0.4, 1, 'b']), tr = dura(T, 0, 0.8) + dura(T, 2.4, 3.2); pinta(s, 'medo'); ps[1].a = -on * 0.28 + treme(s, 0.03); ps[4].a = on * 0.28 - treme(s, 0.03); ps[2].a = -on * 0.2; ps[3].a = on * 0.2; todas(s, (_, i) => estica(s, i, -0.1 * on + (i === 1 ? c(T, [0.9, 0], [1.2, -0.06], [2.3, -0.06], [2.5, 0]) : 0)));
    ps[0].a = on * 0.2 + c(T, [0, 0], [1.2, -0.4], [2.3, -0.35], [2.5, 0]); p.amassa = c(t, [0, 0], [0.12, -0.12], [0.34, 0.16, 'o'], [0.6, 0.06]) + c(T, [2.2, 0], [2.4, 0.12, 'o'], [3, 0]) + tr * treme(s, 0.014); p.x = on * 0.06 + tr * treme(s, 0.022); p.curva = c(T, [0, 0.12], [0.9, 0.1], [1.3, -0.24], [2.2, -0.2], [2.4, 0.16, 'o'], [4, 0.12]); p.gira = -p.curva * 0.3;
    olha(s, T, [0, 0.35, -0.2], [0.95, 0, -0.1], [1.3, -0.5, 0.05], [2.3, 0.4, -0.25], [3.3, 0.1, -0.1]); pisca(s, T, 1.2, 2.24, 3.25); const u = (T - 1.4) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: f.largo * 0.7 + 0.2, y: f.alto * 0.8 - u * u * 0.6, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // os braços caem um a um; a cabeça pende, endireita e pende de novo
    const { p, ps, bolinhas, f } = s, on = (a: number) => vai(t, a, a + 0.7), P = 7, T = Math.max(0, t - 1.2) % P, cai = c(T, [0, 0], [5.4, 1, 'l'], [5.56, -0.25, 'o'], [6.1, 0], [P, 0]), ar = 0.5 - 0.5 * cosseno(t * 1.2); pinta(s, 'sono'); ps[1].a = -on(0.2) * (0.38 - ar * 0.07); ps[4].a = on(0.4) * (0.38 - ar * 0.07); ps[0].a = -on(0.6) * (0.15 + cai * 0.55); ps[2].a = on(0.5) * 0.18; ps[3].a = -on(0.5) * 0.18;
    p.amassa = on(0.3) * (0.14 - ar * 0.1) + c(T, [5.4, 0], [5.52, -0.12, 'o'], [5.9, 0]); p.curva = on(0.6) * (0.08 + cai * 0.45); p.gira = -on(0.6) * cai * 0.07; p.vira = 0.12 + cai * 0.1; p.sobe = -0.12 * on(0.4) - cai * 0.12; if (t > 1.2) for (let i = 0; i < 3; i++) { const u = (t * 0.27 + i / 3) % 1; bolinhas.push({ x: f.largo * 0.6 + 0.25 + u * 0.3 + seno(u * 7 + i) * 0.08, y: f.alto * 0.72 + u * 0.8, r: (0.035 + u * 0.085) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // malabarismo com três bolinhas
    const { p, ps } = s, on = dura(t, 0.12, 2.1, 0.2); respira(s, 0.5); const q = t * 5.2; ps[1].a += on * (0.2 + Math.max(0, seno(q)) * 0.3); ps[4].a -= on * (0.2 + Math.max(0, -seno(q)) * 0.3); p.gira = on * seno(q) * 0.05; p.amassa += on * seno(q * 2) * 0.025; p.vira = on * cosseno(q) * 0.35; p.sobe = 0.1 + on * 0.4; if (t > 0.3 && t < 1.9) arregala(s, 0.35);
    for (let i = 0; i < 3; i++) { const u = ((q / 6.283 + i / 3) % 1 + 1) % 1; s.bolinhas.push({ x: cosseno(u * 6.283) * 0.78, y: 0.86 + Math.max(0, seno(u * 6.283)) * 0.72 - Math.max(0, -seno(u * 6.283)) * 0.1, r: 0.095 * on, o: 1 }); }
  },
  mania2(s, t) { // uma ola que corre pelos braços
    const { ps } = s; respira(s, 0.6); ps.forEach((q, i) => { const w = voo(t, 0.15 + i * 0.16, 0.42) + voo(t, 1.05 + i * 0.16, 0.42); estica(s, i, w * 0.26); q.a += w * 0.12; }); s.p.gira = seno(t * 3.6) * 0.08 * dura(t, 0.1, 2.1); olha(s, t, [0, -0.2, 0.15], [0.3, 0.3, 0.3], [0.8, -0.3, 0.1], [1.3, 0.3, 0.3], [1.9, -0.2, 0.15]);
  },
};
