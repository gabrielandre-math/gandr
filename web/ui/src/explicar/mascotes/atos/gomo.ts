// Gomo: gelatina. Demora para começar, demora para parar, e só solta uma bolinha quando entram duas.
import { arregala, desigual, pinta, umOlho } from '../jeitos';
import { dura, k as c, mix, seno, treme as mola, vai, voo } from '../tempo';
import { bolha, confete, fecha, olha, pisca, respira, type Atos } from './comum';
import type { Instante } from '../jeitos';

/** O balanço da gelatina: o alto vai, a barriga fica no contrapé. */
const balanca = (s: Instante, x: number, b = -x * 0.45) => { s.ps[0].x += x; s.ps[1].x += b; };
const cai = (s: Instante, t: number, q: number, n = 1) => { const w = t > q ? t - q : 0; s.p.amassa += mola(w, 2.6, 4.2) * 0.26 * n; balanca(s, 0, mola(w, 3.4, 4) * 0.08 * n); };
/** Uma bolinha que vem de fora, de um lado, e entra pela base. */
const entra = (s: Instante, l: number, u: number, r = 0.13) => { if (u > 0 && u < 1) s.bolinhas.push({ x: l * mix(1.65, 0.8, u), y: s.f.chao + 0.42 + voo(u, 0, 0.5) * 0.22 + voo(u, 0.5, 0.5) * 0.12, r: r * Math.min(1, u * 6), o: 1 }); };

export const GOMO: Atos = {
  cumprimenta(s, t) { // uma onda grande para cada lado e um pulinho molenga
    const { p } = s, on = dura(t, 0.1, 1.7, 0.2), w = seno((t - 0.1) * 8.2); balanca(s, on * w * 0.34); p.curva = on * seno((t - 0.1) * 8.2 - 0.7) * 0.2; p.gira = -on * w * 0.05; p.amassa = c(t, [0, 0], [0.12, 0.16], [0.3, -0.06], [0.5, 0], [1.5, 0], [1.66, 0.3], [1.76, -0.2, 'o'], [1.98, 0]) - on * Math.abs(w) * 0.05; p.y = voo(t, 1.7, 0.3) * 0.24; cai(s, t, 1.99, 1);
    olha(s, t, [0, -0.4, 0.15], [0.1, -0.1, 0.1], [0.4, -0.3, 0.2], [0.8, 0.3, 0.2], [1.2, -0.2, 0.2], [1.7, 0, 0.2]); if (t < 0.22) arregala(s, 0.5); else if (t < 1.4) pinta(s, 'feliz'); else if (t < 1.95) umOlho(s, 0, 'feliz');
  },
  ideia(s, t) { // entram duas bolinhas, ele engole, incha e solta uma maior pelo alto
    const { p } = s, u = t / 0.42; entra(s, 1, u); entra(s, -1, u); p.amassa = c(t, [0, 0], [0.38, -0.04], [0.5, 0.18, 'o'], [0.62, 0.06], [0.86, 0.36], [0.95, -0.36, 'o'], [1.15, 0.04], [1.3, 0]); cai(s, t, 1.12, 1.2); p.proprio = 0; p.y = voo(t, 0.93, 0.32) * 0.3; const trem = dura(t, 0.52, 0.9); balanca(s, trem * seno(t * 34) * 0.05, trem * seno(t * 34 + 1.6) * 0.08); p.curva = trem * seno(t * 17) * 0.06;
    olha(s, t, [0, -0.4, 0.15], [0.06, 0.5, -0.1], [0.24, -0.5, -0.1], [0.46, 0, 0], [0.94, 0, 0.7], [1.9, 0, 0.3]); if (t > 0.5 && t < 0.92) p.fecha = 0.35; else if (t < 1.4) arregala(s, 0.9); else pinta(s, 'feliz');
    const v = Math.max(0, t - 0.94), some = 1 - vai(t, 1.95, 2.12); if (t > 0.94) bolha(s, seno(t * 4) * 0.03, 0.28 + c(v, [0, -0.3], [0.32, 0.5, 'o'], [0.62, 0, 'i'], [0.8, 0.14, 'o'], [0.96, 0, 'i'], [1.2, 0]), 0.2 * Math.min(1, v * 9) * some * (1 + (1 - some) * 0.6), some);
  },
  surpreso(s, t) { // o susto corre pelo corpo e volta
    const { p } = s, w = Math.exp(-t * 2.1); p.y = voo(t, 0.07, 0.4) * 0.42; p.amassa = c(t, [0, 0], [0.06, 0.24], [0.15, -0.36, 'o'], [0.44, -0.05], [0.5, 0]); cai(s, t, 0.46, 1.3); balanca(s, seno(t * 40) * 0.1 * w * vai(t, 0.06, 0.14), seno(t * 40 + 1.8) * 0.12 * w); p.x = c(t, [0, 0], [0.07, 0], [0.46, 0.12, 'o'], [1.4, 0]); olha(s, t, [0, -0.4, 0.15], [0.07, -0.2, 0.1], [0.8, 0.3, 0.05], [1.1, -0.3, 0.1]); pisca(s, t, 0.74, 1.06); arregala(s, c(t, [0, 0], [0.06, 1.2], [0.8, 0.85], [1.4, 0]));
  },
  comemora(s, t) { // três pulos cada vez maiores; em cada queda ele se espalha
    const { p } = s, qs: [number, number, number][] = [[0.16, 0.36, 0.26], [0.72, 0.46, 0.46], [1.4, 0.6, 0.72]]; p.x = c(t, [0, 0], [0.16, 0], [0.52, -0.3], [0.72, -0.3], [1.18, 0.28], [1.4, 0.28], [2, 0]); p.roda = vai(t, 1.46, 1.96); for (const [q, d, h] of qs) { p.y += voo(t, q, d) * h; p.amassa += c(t, [q - 0.16, 0], [q - 0.03, 0.32], [q + 0.07, -0.34, 'o'], [q + d - 0.1, -0.05], [q + d - 0.02, -0.1], [q + d, 0]); } cai(s, t, 0.52, t < 0.7 ? 1.3 : 0); cai(s, t, 1.18, t < 1.36 ? 1.4 : 0); cai(s, t, 2, 1.7);
    balanca(s, c(t, [0, 0], [0.3, 0.16], [0.56, -0.2, 'o'], [0.72, 0], [0.95, -0.18], [1.22, 0.24, 'o'], [1.4, 0], [1.7, 0.12], [2.04, -0.12, 'o'], [2.4, 0])); olha(s, t, [0, 0, 0.1], [0.14, -0.4, 0.2], [0.7, 0.4, 0.2], [1.38, 0, 0.45], [2, 0, 0.1]); pinta(s, 'feliz'); confete(s, t, 0.78, 0, 0.7, 5, 0.7); confete(s, t, 1.5, 0, 0.9, 11, 1.1);
  },
  orgulhoso(s, t) { // cresce como pão no forno
    const { p } = s, r = c(t, [0, 0], [0.18, -0.35], [0.95, 1], [2.6, 1.06], [2.86, 0, 'i']); p.amassa = -0.27 * r + seno(t * 2.8) * 0.014 * r; cai(s, t, 2.84, 0.8); p.murcha = -0.3 * Math.max(0, r); balanca(s, Math.max(0, r) * seno(t * 2.1) * 0.08); p.curva = Math.max(0, r) * -0.08; olha(s, t, [0, -0.3, 0], [0.3, -0.2, 0.45], [1.42, 0.45, 0], [2.12, -0.2, 0.45]); if (t < 0.22 || t > 2.85) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 1, 'aberto');
  },
  confuso(s, t) { // escorre para um lado, percebe, escorre para o outro
    const { p } = s; balanca(s, c(t, [0, 0], [0.14, 0.08], [0.6, -0.36, 'b'], [1.1, -0.38], [1.6, 0.35, 'b'], [2, 0.33], [2.4, 0, 'b'])); p.curva = c(t, [0, 0], [0.6, -0.16], [1.1, -0.18], [1.6, 0.18], [2, 0.16], [2.45, 0]); p.murcha = c(t, [0, 0], [0.6, 0.16], [1.15, 0.05], [1.6, 0.16], [2.4, 0]); p.amassa = c(t, [0, 0], [0.6, 0.06], [1.2, -0.05], [1.7, 0.06], [2.4, 0]); olha(s, t, [0, -0.4, 0.15], [0.2, -0.5, 0], [0.8, 0, 0.5], [1.25, 0.5, 0.1], [1.9, 0, 0.5], [2.3, -0.2, 0.1]); pisca(s, t, 1.22, 2.28); desigual(s, t < 1.24 ? 0 : 1, 1);
  },
  curioso(s, t) { // se estica como lesma, encosta a cabeça lá adiante e o resto vem atrás
    const { p } = s, T = t % 4.4; respira(s, 0.8); balanca(s, c(T, [0, 0], [0.2, 0.14], [0.8, -0.4, 'b'], [1.5, -0.4], [1.75, -0.1], [2, 0.1], [2.4, 0], [2.7, -0.18], [3.2, 0.36], [3.5, 0.1], [3.8, -0.06], [4.1, 0])); p.x = c(T, [0, 0], [1.4, -0.02], [1.8, -0.3], [2.9, -0.3], [3.5, 0]); p.curva += c(T, [0, 0], [0.8, -0.18], [1.5, -0.17], [1.9, 0.06], [2.4, 0], [3.1, 0.2], [3.7, 0]); p.amassa += c(T, [0, 0], [0.2, 0.14], [0.8, -0.16], [1.5, -0.1], [1.8, 0.16, 'o'], [2.05, -0.05], [2.3, -0.17], [2.8, -0.15], [3, 0.12], [3.3, -0.08], [3.6, 0.1], [3.9, 0]);
    olha(s, T, [0, -0.45, 0.15], [0.2, -0.65, 0], [1, -0.6, -0.28], [1.7, -0.2, 0.1], [2.25, -0.4, 0.45], [2.65, 0.1, 0.45], [3, 0.5, 0], [3.8, -0.4, 0.15]); pisca(s, T, 1.66, 2.96); if (T > 0.6 && T < 1.65) arregala(s, 0.6); else if (T > 2.2 && T < 2.9) desigual(s, 0, 0.9);
  },
  pensando(s, t) { // entra uma bolinha só: ele prova, balança a cabeça e devolve. Entram duas: sai uma pelo alto
    const { p } = s, P = 5.4, T = t % P; respira(s, 0.6); entra(s, 1, (T - 0.2) / 0.45); if (T > 1.4 && T < 1.9) entra(s, 1, 1 - (T - 1.4) / 0.5); entra(s, 1, (T - 2.5) / 0.45); entra(s, -1, (T - 2.7) / 0.45);
    for (const [q, n] of [[0.66, 1], [1.42, 0.7], [2.96, 0.8], [3.16, 1]]) { const w = Math.max(0, T - q); p.amassa += mola(w, 2.8, 5) * 0.2 * n; balanca(s, 0, mola(w, 3.6, 4.5) * 0.1 * n); } const nega = dura(T, 0.95, 1.4, 0.08), moe = dura(T, 3.25, 3.85, 0.1); p.vira = 0; p.amassa += moe * seno(T * 26) * 0.05 + c(T, [3.75, 0], [3.95, 0.26], [4.02, -0.24, 'o'], [4.2, 0.03], [4.4, 0]); balanca(s, moe * seno(T * 26 + 1) * 0.06 + nega * seno((T - 0.95) * 27) * 0.14 + c(T, [1.3, 0], [1.44, -0.16, 'o'], [1.8, 0]));
    olha(s, T, [0, 0, 0.25], [0.15, 0.6, -0.1], [0.68, 0.1, 0.1], [1.42, 0.6, -0.05], [1.95, 0, 0.4], [2.45, 0.6, -0.1], [2.75, -0.6, -0.1], [3.2, 0, 0], [4, 0, 0.65], [4.9, 0, 0.25]); p.vira += nega * seno((T - 0.95) * 27) * 0.4; pisca(s, T, 1.9, 4.86); fecha(s, T, 0.98, 1.36); if (moe > 0.4) p.fecha = Math.min(p.fecha, 0.4); else if (T > 4 && T < 4.8) arregala(s, 0.6); else if (T > 1.95 && T < 2.45) desigual(s, 1, 0.9);
    if (T > 4) { const v = T - 4; bolha(s, 0, 0.26 + c(v, [0, -0.3], [0.3, 0.46, 'o'], [0.58, 0, 'i'], [0.74, 0.12, 'o'], [0.9, 0, 'i']), 0.17 * Math.min(1, v * 9) * (1 - vai(v, 1.05, 1.25))); }
  },
  preocupado(s, t) { // vira uma poça e só levanta a testa para espiar
    const { p, bolinhas, f } = s, T = Math.max(0, t - 0.5) % 4.2, on = c(t, [0, 0], [0.14, -0.25], [0.5, 1, 'b']), tr = dura(T, 0, 0.8) + dura(T, 2.5, 3.4); pinta(s, 'medo'); p.amassa = 0.26 * on + c(T, [0.9, 0], [1.5, -0.2], [2.3, -0.18], [2.46, 0.06, 'o'], [3, 0]); p.murcha = 0.34 * on; balanca(s, tr * seno(t * 34) * 0.04 + c(T, [0.9, 0], [1.6, -0.26], [2.3, -0.24], [2.5, 0.1, 'o'], [3, 0]), tr * seno(t * 34 + 1.6) * 0.06); p.x = 0.05 * on; p.curva = c(T, [0, 0.06], [1.5, -0.16], [2.3, -0.14], [2.5, 0.1], [4.2, 0.06]);
    olha(s, T, [0, 0.35, -0.2], [0.95, 0, 0], [1.4, -0.55, 0.15], [2.35, 0.4, -0.2], [3.4, 0, -0.1]); pisca(s, T, 1.3, 2.3, 3.35); const u = (T - 1.5) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: f.largo + 0.02, y: f.alto * 0.95 - u * u * 0.9, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // derrete, e sobe e desce como massa
    const { p, bolinhas, f } = s, on = vai(t, 0.2, 1.6), w = t * 1.1, ar = 0.5 - 0.5 * Math.cos(w), n = t % 11.4; pinta(s, 'sono'); p.amassa = on * (0.3 - ar * 0.22); p.murcha = on * (0.34 - ar * 0.12); balanca(s, on * seno(w * 0.5) * 0.12, on * seno(w * 0.5 + 1.4) * 0.05); p.vira = -0.15; p.sobe = -0.06 * on; if (n > 10.9 && t > 9) p.amassa += c(n, [10.9, 0], [11, -0.08, 'o'], [11.4, 0]);
    if (t > 1.6) { const r = n < 10.9 ? (0.06 + ar * 0.12) * vai(n, 0, 1.6) : 0; bolinhas.push({ x: -f.largo * 0.96 - r, y: f.chao + 0.62 + r, r, o: 0.85 }); if (n > 10.9) for (let i = 0; i < 4; i++) { const u = (n - 10.9) / 0.4, a = i * 1.6 + 0.4; if (u < 1) bolinhas.push({ x: -f.largo - 0.2 + Math.cos(a) * u * 0.26, y: f.chao + 0.8 + seno(a) * u * 0.26, r: 0.04 * (1 - u), o: 1 }); } }
  },
  mania(s, t) { // alguém invisível dá um peteleco, e ele balança até parar
    respira(s, 0.5); balanca(s, c(t, [0.2, 0], [0.28, 0.5, 'o'], [0.34, 0.5]) * (t < 0.34 ? 1 : 0) + (t >= 0.34 ? Math.cos((t - 0.34) * 11.5) * 0.5 * Math.exp(-(t - 0.34) * 2) : 0), t > 0.24 ? seno((t - 0.24) * 11.5 + 0.6) * -0.16 * Math.exp(-(t - 0.24) * 2) : 0); olha(s, t, [0, -0.5, 0.2], [0.34, -0.6, 0], [0.95, 0.5, 0.1], [1.5, -0.4, 0.15]); pisca(s, t, 0.26, 0.92); if (t > 0.36 && t < 1.4) arregala(s, 0.6);
  },
  mania2(s, t) { // dois quiques sem sair do lugar
    const { p } = s; respira(s, 0.5); for (const [q, h] of [[0.3, 0.16], [0.95, 0.26]]) { p.y += voo(t, q, 0.34) * h; p.amassa += c(t, [q - 0.18, 0], [q - 0.03, 0.24], [q + 0.06, -0.22, 'o'], [q + 0.3, 0]); } cai(s, t, 0.64, t < 0.8 ? 0.8 : 0); cai(s, t, 1.29, 1.1); olha(s, t, [0, -0.5, 0.2], [0.2, 0, 0.1], [1.4, -0.5, 0.2]); if (t > 0.3 && t < 1.7) pinta(s, 'feliz');
  },
};
