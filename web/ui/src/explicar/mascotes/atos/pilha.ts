// Pilha: três discos que se empilham, saem do lugar e voltam. O de cima é chapéu; o do meio é o rosto.
import { arregala, desigual, pinta, umOlho } from '../jeitos';
import { dura, k as c, PI, seno, vai, voo } from '../tempo';
import { confete, olha, pisca, respira, treme, type Atos } from './comum';
import type { Instante } from '../jeitos';

/** 0 é o disco de baixo, 1 o do meio e 2 o de cima. */
const disco = (s: Instante, i: number, x: number, y = 0, a = 0) => { s.ps[i].x += x; s.ps[i].y += y; s.ps[i].a += a; };

export const PILHA: Atos = {
  cumprimenta(s, t) { // tira o disco de cima como quem tira o chapéu, e se inclina
    const { p } = s, h = c(t, [0, 0], [0.18, -0.08], [0.5, 1, 'b'], [1.35, 1], [1.62, 0, 'i']), r = dura(t, 0.5, 1.45, 0.25); disco(s, 2, Math.max(0, h) * 0.62, h > 0 ? h * 0.5 - Math.max(0, h) * r * 0.14 : h * 0.3, -Math.max(0, h) * 0.55 + r * seno(t * 13) * 0.1); disco(s, 1, -r * 0.1); p.gira = r * 0.13; p.curva = r * 0.12; p.x = -r * 0.05; p.amassa = c(t, [0, 0], [0.17, 0.22], [0.36, -0.08], [1.55, 0], [1.66, 0.22, 'o'], [1.82, -0.06], [2, 0.03], [2.2, 0]);
    olha(s, t, [0, 0.4, 0.05], [0.1, 0.1, -0.1], [0.4, -0.2, 0.05], [1.5, 0.2, 0.2], [1.75, 0.1, 0.05]); if (t > 0.4 && t < 1.5) pinta(s, 'feliz'); else if (t > 1.72 && t < 2.15) umOlho(s, 1, 'feliz');
  },
  ideia(s, t) { // aperta, os discos voam, o de cima dá uma volta inteira e tudo encaixa de novo: toc, toc, toc
    const { p } = s, v = (a: number, d: number) => voo(t, a, d); disco(s, 0, 0, v(0.38, 0.62) * 0.12); disco(s, 1, c(t, [0.38, 0], [0.7, -0.1], [1.05, 0]), v(0.36, 0.76) * 0.42); disco(s, 2, c(t, [0.36, 0], [0.8, 0.12], [1.26, 0]), v(0.34, 0.94) * 0.95, -2 * PI * vai(t, 0.4, 1.2)); p.amassa = c(t, [0, 0], [0.32, 0.4], [0.4, -0.1, 'o'], [0.98, 0], [1.04, 0.1, 'o'], [1.12, 0.05], [1.18, 0.12, 'o'], [1.25, 0.08], [1.34, 0.22, 'o'], [1.52, -0.07], [1.7, 0]);
    olha(s, t, [0, 0.4, 0.05], [0.06, 0, -0.5], [0.4, 0.05, 0.8], [1.3, 0.1, 0.3]); if (t < 0.34) p.fecha = 0.45; else if (t < 1.28) arregala(s, 1); else pinta(s, 'feliz'); const u = (t - 1.28) / 0.6; if (u > 0 && u < 1) for (let i = 0; i < 5; i++) { const a = PI * (0.12 + i * 0.19); s.bolinhas.push({ x: Math.cos(a) * (0.8 + u * 0.4), y: 1 + seno(a) * (0.3 + u * 0.42), r: 0.085 * (1 - u) * Math.min(1, u * 9), o: 1 }); }
  },
  surpreso(s, t) { // cada disco foge para um lado, para no ar e cai no lugar, um de cada vez
    const { p } = s; const f = (q: number, x: number) => c(t, [0, 0], [0.06, 0], [0.16, x, 'o'], [q, x * 0.92], [q + 0.12, -x * 0.12, 'o'], [q + 0.28, 0]); disco(s, 0, f(0.62, 0.24)); disco(s, 1, f(0.8, -0.34), voo(t, 0.06, 0.4) * 0.12); disco(s, 2, f(0.98, 0.46), c(t, [0, 0], [0.06, 0], [0.18, 0.4, 'o'], [0.94, 0.34], [1.06, 0, 'i']), f(1, -0.32)); p.y = voo(t, 0.05, 0.28) * 0.2; p.amassa = c(t, [0, 0], [0.05, 0.22], [0.14, -0.1, 'o'], [0.4, 0]); for (const q of [0.72, 0.9, 1.08]) p.amassa += c(t, [q - 0.03, 0], [q + 0.03, 0.1, 'o'], [q + 0.14, 0]);
    s.ps.forEach((q) => { q.x += dura(t, 0.2, 0.62) * treme(s, 0.02); }); olha(s, t, [0, 0.4, 0.05], [0.06, 0, 0.3], [0.5, -0.4, 0], [0.86, 0.3, 0.5], [1.15, 0.2, 0.05]); pisca(s, t, 0.8, 1.1); arregala(s, c(t, [0, 0], [0.06, 1.2], [0.9, 0.8], [1.4, 0]));
  },
  comemora(s, t) { // rebola, faz a mola e joga o disco de cima para o alto
    const { p } = s, on = 1 - vai(t, 1.2, 1.45); s.ps.forEach((q, i) => { q.x += seno(t * 13 - i * 1.15) * [0.13, 0.24, 0.33][i] * on * vai(t, 0, 0.2); }); p.y = Math.abs(seno(t * 6.5)) * 0.14 * on + voo(t, 1.62, 0.44) * 0.32; p.curva = seno(t * 13 - 1) * 0.14 * on; p.gira = -seno(t * 13) * 0.05 * on; p.amassa = -Math.cos(t * 13) * 0.07 * on + c(t, [1.4, 0], [1.58, 0.36], [1.68, -0.18, 'o'], [2.02, 0], [2.1, 0.22, 'o'], [2.24, -0.04], [2.42, 0.02], [2.5, 0.16, 'o'], [2.68, 0]);
    disco(s, 2, 0, c(t, [1.6, 0], [2, 1.15, 'o'], [2.46, 0, 'i']), 2 * PI * 2 * vai(t, 1.64, 2.44)); disco(s, 1, 0, voo(t, 1.64, 0.56) * 0.3); olha(s, t, [0, 0, 0.1], [0.3, 0.3, 0.1], [0.75, -0.3, 0.1], [1.25, 0, 0], [1.66, 0, 0.8], [2.46, 0.1, 0.1]); pinta(s, 'feliz'); confete(s, t, 0.35, 0, 0.9, 6, 0.8); confete(s, t, 1.72, 0, 1, 10, 1);
  },
  orgulhoso(s, t) { // se estica com os três discos no ar, separados e alinhados
    const { p } = s, r = c(t, [0, 0], [0.16, -0.25], [0.5, 1, 'b'], [2.7, 1], [2.9, -0.1, 'i'], [3.1, 0]), w = (i: number) => seno(t * 3 - i * 0.8) * 0.03 * Math.max(0, r); disco(s, 0, 0.03 * r); disco(s, 1, -0.05 * r, 0.1 * r + w(1)); disco(s, 2, 0.05 * r, 0.3 * r + w(2), -0.05 * r); p.amassa = c(t, [0, 0], [0.16, 0.18], [0.42, -0.06], [2.86, 0], [2.94, 0.18, 'o'], [3.1, 0]); p.curva = Math.max(0, r) * seno(t * 1.8) * 0.08; p.gira = Math.max(0, r) * 0.03; olha(s, t, [0, 0.3, 0], [0.2, 0.3, 0.3], [1.42, -0.45, 0], [2.12, 0.3, 0.3]); if (t < 0.18 || t > 2.92) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 0, 'aberto');
  },
  confuso(s, t) { // o de cima escorrega, ele tenta equilibrar e o de baixo sai do lugar
    const { p } = s; disco(s, 2, c(t, [0, 0], [0.9, 0.5], [1.1, 0.56], [1.3, -0.16, 'b'], [1.7, -0.1], [2.1, 0]), c(t, [0.9, 0], [1.1, -0.06], [1.25, 0]), c(t, [0, 0], [0.9, -0.24], [1.1, -0.36], [1.3, 0.08, 'o'], [1.6, 0])); disco(s, 1, c(t, [0, 0], [0.9, -0.12], [1.15, 0.1], [1.4, -0.06], [2, -0.1], [2.3, 0])); disco(s, 0, c(t, [1.2, 0], [1.42, -0.32, 'b'], [2, -0.3], [2.2, 0.06, 'o'], [2.4, 0])); p.gira = c(t, [0, 0], [0.9, 0.09], [1.12, 0.12], [1.35, -0.07, 'o'], [2, -0.05], [2.3, 0]); p.amassa = c(t, [1.15, 0], [1.28, 0.12, 'o'], [1.5, -0.03], [2.1, 0], [2.24, 0.14, 'o'], [2.45, 0]);
    olha(s, t, [0, 0.4, 0.05], [0.25, 0.2, 0.6], [0.85, 0.5, 0.6], [1.3, 0, 0], [1.55, -0.3, -0.6], [2.25, 0.2, 0.05]); pisca(s, t, 1.26, 2.24); desigual(s, t < 1.3 ? 1 : 0, 1);
  },
  curioso(s, t) { // o disco do meio sai feito gaveta para olhar de perto, de um lado e do outro
    const { p } = s, T = t % 4.2; respira(s, 0.6); const g = c(T, [0, 0], [0.18, -0.08], [0.46, 0.4, 'b'], [1.7, 0.38], [1.88, 0.46], [2.14, -0.44, 'b'], [3.3, -0.42], [3.5, 0.06, 'o'], [3.7, 0]); disco(s, 1, g); disco(s, 2, c(T, [0, 0], [0.5, -0.1], [1.7, -0.08], [2.2, 0.14], [3.3, 0.12], [3.6, 0]), dura(T, 0.3, 3.4) * 0.03, g * -0.12); disco(s, 0, -g * 0.2); p.curva += g * 0.2; p.amassa += c(T, [0, 0], [0.18, 0.1], [0.4, -0.05], [1.88, 0.06], [2.1, -0.05], [3.4, 0], [3.52, 0.12, 'o'], [3.7, 0]);
    olha(s, T, [0, 0.4, 0.05], [0.15, 0.62, 0.05], [0.95, 0.6, -0.5], [1.4, 0.6, 0.3], [1.92, -0.6, 0], [2.6, -0.6, 0.4], [3, -0.6, -0.4], [3.5, 0.3, 0.05]); pisca(s, T, 1.88, 3.44); if (T > 0.3 && T < 1.85) desigual(s, 1, 0.9); else if (T > 2.1 && T < 3.4) arregala(s, 0.5);
  },
  pensando(s, t) { // passa o disco de cima para o lado e de volta, procurando a ordem certa
    const { p } = s, P = 5, T = t % P; respira(s, 0.6); const a = c(T, [0.25, 0], [0.5, 0.5], [0.8, 1], [1.7, 1], [2, 0.5], [2.25, 0]), b = c(T, [2.6, 0], [2.85, 0.5], [3.15, 1], [4.05, 1], [4.35, 0.5], [4.6, 0]), arco = (u: number) => 4 * u * (1 - u);
    disco(s, 2, a * 0.72 - b * 0.72, arco(a) * 0.12 + arco(b) * 0.12 + (a + b) * 0.3 + (a + b) * seno(t * 4) * 0.03, -a * 0.2 + b * 0.2); disco(s, 1, -a * 0.12 + b * 0.12); for (const q of [2.25, 4.6]) p.amassa += c(T, [q - 0.04, 0], [q + 0.03, 0.12, 'o'], [q + 0.2, 0]); p.amassa += c(T, [0.1, 0], [0.25, 0.08], [0.45, 0], [2.45, 0], [2.6, 0.08], [2.8, 0]); p.curva += -a * 0.14 + b * 0.14; p.gira = a * 0.05 - b * 0.05;
    olha(s, T, [0, 0.1, 0.5], [0.3, 0.45, 0.7], [1.2, -0.2, 0.2], [1.7, 0.4, 0.7], [2.35, 0, 0.1], [2.65, -0.45, 0.7], [3.5, 0.2, 0.2], [4.05, -0.4, 0.7]); pisca(s, T, 1.16, 2.3, 3.46, 4.64); if ((T > 1.2 && T < 1.7) || (T > 3.5 && T < 4.05)) desigual(s, T < 2 ? 0 : 1, 1);
  },
  preocupado(s, t) { // os discos se apertam e batem uns nos outros
    const { p, bolinhas, f } = s, T = Math.max(0, t - 0.4) % 4, on = c(t, [0, 0], [0.12, -0.2], [0.38, 1, 'b']), tr = dura(T, 0, 0.8) + dura(T, 2.4, 3.3); pinta(s, 'medo'); disco(s, 2, on * -0.1 + tr * treme(s, 0.05), -0.07 * on + c(T, [0.9, 0], [1.3, 0.16], [2.2, 0.14], [2.36, 0, 'i']) + tr * Math.abs(treme(s, 0.04)), on * 0.04); disco(s, 1, on * 0.1 - tr * treme(s, 0.04) + c(T, [0.9, 0], [1.4, -0.22], [2.2, -0.2], [2.38, 0.05, 'o'], [3, 0])); disco(s, 0, tr * treme(s, 0.03)); p.amassa = c(t, [0, 0], [0.12, -0.1], [0.34, 0.24, 'o'], [0.6, 0.13]) + c(T, [2.2, 0], [2.4, 0.13, 'o'], [3, 0]); p.murcha = 0.2 * on; p.x = 0.06 * on; p.curva = c(T, [0, 0.08], [1.4, -0.12], [2.2, -0.1], [2.4, 0.12, 'o'], [4, 0.08]);
    olha(s, T, [0, 0.4, -0.4], [0.95, 0, -0.1], [1.3, -0.6, 0], [2.3, 0.4, -0.5], [3.3, 0.1, -0.2]); pisca(s, T, 1.2, 2.24, 3.26); const u = (T - 1.4) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: f.largo + 0.16, y: f.alto * 0.8 - u * u * 0.9, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // a pilha vai escorregando; quando quase cai, volta tudo de um tranco
    const { p, bolinhas, f } = s, on = vai(t, 0.2, 1.3), P = 7, T = Math.max(0, t - 1.2) % P, cai = c(T, [0, 0], [5.3, 1, 'l'], [5.5, -0.18, 'o'], [5.8, 0.03], [P, 0]), ar = 0.5 - 0.5 * Math.cos(t * 1.2); pinta(s, 'sono'); disco(s, 2, on * cai * 0.5, on * ar * 0.05, -on * cai * 0.2); disco(s, 1, on * cai * 0.18, on * ar * 0.02); disco(s, 0, -on * cai * 0.12); p.amassa = on * (0.12 - ar * 0.1) + c(T, [5.3, 0], [5.46, 0.12, 'o'], [5.8, 0]); p.murcha = 0.2 * on; p.curva = on * cai * 0.12; p.vira = 0.2; p.sobe = -0.3 * on;
    if (t > 1.2) for (let i = 0; i < 3; i++) { const u = (t * 0.26 + i / 3) % 1; bolinhas.push({ x: f.largo * 0.85 + 0.2 + u * 0.3 + seno(u * 7 + i) * 0.08 + cai * 0.2, y: f.alto * 0.6 + u * 0.85, r: (0.035 + u * 0.09) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // o do meio escapa, ele percebe e puxa de volta com um tranco
    const { p } = s; respira(s, 0.5); disco(s, 1, c(t, [0, 0], [0.9, -0.42], [1.2, -0.42], [1.34, 0.12, 'o'], [1.5, -0.04], [1.65, 0])); disco(s, 2, c(t, [1.24, 0], [1.4, -0.16, 'o'], [1.6, 0.05], [1.75, 0])); p.amassa += c(t, [1.1, 0], [1.22, -0.07], [1.36, 0.14, 'o'], [1.6, 0]); olha(s, t, [0, 0.44, 0.05], [0.5, 0, 0], [0.95, -0.5, -0.5], [1.4, 0.3, 0.1], [2, 0.44, 0.05]); if (t > 0.95 && t < 1.3) arregala(s, 0.8); else if (t > 1.5 && t < 2.1) pinta(s, 'calmo');
  },
  mania2(s, t) { // um bambolê com os três
    const { p } = s, on = dura(t, 0.1, 2.2, 0.3); respira(s, 0.6); s.ps.forEach((q, i) => { q.x += seno(t * 8 - i * 1.3) * [0.09, 0.17, 0.24][i] * on; q.y += on * Math.max(0, seno(t * 8 - i * 1.3 + 1)) * 0.02 * i; }); p.vira = 0.44 * (1 - on) + on * seno(t * 8 - 1.3) * 0.3; p.sobe = 0.05; if (t > 0.4 && t < 1.9) pinta(s, 'feliz');
  },
};
