// Balão: calmo e cheio de ar. Enche, flutua, murcha e assobia; a pontinha faz as vezes de mão.
import { arregala, desigual, pinta, umOlho } from '../jeitos';
import { dura, k as c, seno, vai, voo } from '../tempo';
import { bolha, confete, olha, pisca, respira, treme, type Atos } from './comum';

export const BALAO: Atos = {
  cumprimenta(s, t) { // enche o peito, sobe devagar e acena com a pontinha
    const { p, ps } = s, on = dura(t, 0.35, 2.1, 0.35), w = seno(t * 9.5);
    p.proprio = c(t, [0, 0], [0.18, -0.9], [0.55, 1.5, 'o'], [1.9, 0.9], [2.1, -0.4], [2.3, 0]); p.y = c(t, [0, 0], [0.3, 0], [0.75, 0.32, 'o'], [1.75, 0.27], [2.02, 0, 'i']); p.amassa = c(t, [0, 0], [0.18, 0.2], [0.42, -0.1], [2, -0.06], [2.08, 0.2, 'o'], [2.24, -0.05], [2.4, 0]);
    p.gira = on * w * 0.14; p.curva = -on * seno(t * 9.5 - 0.8) * 0.16; ps[0].a = on * seno(t * 9.5 - 1.5) * 1.1; p.x = on * w * 0.05; olha(s, t, [0, -0.4, 0.1], [0.12, -0.1, -0.2], [0.4, -0.15, 0.2], [2, -0.2, 0.05]);
    if (t > 0.45 && t < 1.5) pinta(s, 'feliz'); else if (t >= 1.5 && t < 1.95) umOlho(s, 0, 'feliz');
  },
  ideia(s, t) { // sopra uma bolinha para o alto e sobe atrás dela
    const { p, ps } = s;
    p.proprio = c(t, [0, 0], [0.4, 2, 'o'], [0.5, 2.1], [0.72, -0.8, 'o'], [1, 0.4], [1.6, 0.8], [2, 0]); p.amassa = c(t, [0, 0], [0.4, -0.08], [0.52, 0.12], [0.68, 0.2, 'o'], [0.86, -0.18, 'o'], [1.3, -0.06], [1.72, 0], [1.8, 0.2, 'o'], [1.95, -0.05], [2.2, 0]);
    p.y = voo(t, 0.74, 1) * 0.44; p.curva = c(t, [0, 0], [0.45, -0.16], [0.7, 0.14, 'o'], [1.1, 0]); ps[0].a = c(t, [0, 0], [0.45, 0.4], [0.75, -0.6, 'o'], [1.2, 0.4], [1.8, 0]); olha(s, t, [0, -0.3, 0.1], [0.1, 0, 0.05], [0.62, 0, 0.7], [1.7, 0, 0.35]);
    if (t < 0.5) pinta(s, 'calmo'); else if (t < 1.4) arregala(s, 0.8); else pinta(s, 'feliz');
    const sobe = c(t, [0.52, 0], [1.1, 1, 'o'], [1.9, 1.05]), some = 1 - vai(t, 1.95, 2.1); if (t > 0.52) bolha(s, seno(t * 5) * 0.06, 0.1 + sobe * 0.3, 0.17 * Math.min(1, (t - 0.52) * 6) * some * (1 + (1 - some) * 0.8), some);
  },
  surpreso(s, t) { // o ar escapa e ele sai de ré, fazendo zigue-zague
    const { p, ps } = s, f = dura(t, 0.06, 0.72, 0.08);
    p.proprio = c(t, [0, 0], [0.07, 1.2], [0.7, -1.9, 'o'], [0.95, 0.9, 'o'], [1.15, 0]); p.x = c(t, [0, 0], [0.07, -0.02], [0.4, 0.3, 'o'], [0.7, 0.18], [1.4, 0]); p.y = f * (0.3 + seno(t * 19) * 0.12); p.gira = f * seno(t * 23) * 0.34; p.amassa = c(t, [0, 0], [0.06, 0.12], [0.2, -0.2, 'o'], [0.7, -0.04], [0.78, 0.26, 'o'], [0.95, -0.12], [1.15, 0]); ps[0].a = f * seno(t * 23 - 1) * 0.8;
    olha(s, t, [0, -0.4, 0.1], [0.07, -0.2, 0.1], [0.8, -0.4, 0.1]); pisca(s, t, 0.8); arregala(s, c(t, [0, 0], [0.07, 1.2], [0.8, 0.8], [1.4, 0]));
  },
  comemora(s, t) { // sobe, solta o ar girando feito foguete e quica de volta
    const { p, ps } = s;
    p.proprio = c(t, [0, 0], [0.3, 2.2, 'o'], [0.62, 2], [1.4, -1], [1.7, 0.6, 'o'], [2.1, 1.3, 'o'], [2.7, 0]); p.y = c(t, [0, 0], [0.12, 0], [0.55, 0.4, 'o'], [1.05, 0.56], [1.5, 0, 'i']) + voo(t, 1.66, 0.62) * 0.34 + voo(t, 2.36, 0.26) * 0.06;
    p.x = c(t, [0, 0], [0.55, -0.12], [0.85, 0.34], [1.15, -0.32], [1.5, 0.05], [2.3, 0]); p.gira = c(t, [0, 0], [0.55, 0.12], [0.85, -0.4], [1.15, 0.4], [1.5, 0], [1.9, -0.1], [2.3, 0]); p.roda = -vai(t, 0.6, 1.4);
    p.amassa = c(t, [0, 0], [0.12, 0.2], [0.5, -0.06], [1.45, -0.12], [1.56, 0.36, 'o'], [1.72, -0.2, 'o'], [2.26, -0.05], [2.34, 0.22, 'o'], [2.5, -0.04], [2.7, 0]); ps[0].a = seno(t * 14) * 0.7 * dura(t, 0.2, 2.5); olha(s, t, [0, 0, 0.1], [0.3, 0, 0.35], [1.5, 0, 0.1]); pinta(s, 'feliz'); confete(s, t, 0.56, 0, 0.9, 8, 0.9); confete(s, t, 1.62, 0, 0.9, 9, 1.1);
  },
  orgulhoso(s, t) { // enche tanto que sai do chão; quando abre o olho, desce num tranco e disfarça
    const { p, ps } = s, r = dura(t, 0.1, 2.95, 0.4), q = c(t, [1.36, 0], [1.5, 1, 'o'], [2, 0.2], [2.3, 0]);
    p.proprio = r * 1.9 - q * 1.5 + seno(t * 2.6) * 0.1 * r; p.y = r * 0.2 * (1 - q) + r * seno(t * 2.6) * 0.03; p.amassa = -0.05 * r + c(t, [1.44, 0], [1.54, 0.2, 'o'], [1.75, 0]); p.gira = r * seno(t * 1.7) * 0.06; p.curva = -0.1 * r; ps[0].a = r * (0.5 + seno(t * 2.6) * 0.15);
    olha(s, t, [0, -0.3, 0.1], [0.2, -0.26, 0.4], [1.42, 0.45, 0], [2.12, -0.3, 0.42]); if (t < 0.18 || t > 2.95) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 1, 'aberto');
  },
  confuso(s, t) { // pende devagar para um lado e para o outro e solta um suspiro
    const { p, ps } = s; p.gira = c(t, [0, 0], [0.5, 0.27, 'b'], [1.05, 0.24], [1.6, -0.25, 'b'], [2.05, -0.22], [2.6, 0]); p.curva = -p.gira * 1.2; ps[0].a = c(t, [0, 0], [0.6, -0.9], [1.1, -0.7], [1.75, 0.9], [2.1, 0.7], [2.6, 0]) + seno(t * 6) * 0.08; p.proprio = c(t, [0, 0], [0.5, 0.5], [1.9, 0.9], [2.4, -0.9], [2.7, 0]); p.amassa = c(t, [0, 0], [0.5, -0.06], [1.95, -0.06], [2.35, 0.12], [2.7, 0]); p.y = 0.05 * dura(t, 0.3, 2, 0.4);
    olha(s, t, [0, -0.4, 0.1], [0.2, -0.45, 0.35], [0.8, 0, 0.5], [1.25, 0.45, 0.3], [2.1, 0, -0.2]); pisca(s, t, 1.22, 2.08); desigual(s, t < 1.24 ? 0 : 1, 1);
  },
  curioso(s, t) { // flutua até o lado, espia por cima, desce, espia por baixo
    const { p, ps } = s, T = t % 4.4; respira(s, 0.7); p.x = c(T, [0, 0], [0.5, 0], [1.3, -0.32], [2.6, -0.32], [3.5, 0.1], [4.4, 0]); p.y = c(T, [0, 0], [0.4, 0], [1.1, 0.36], [1.9, 0.33], [2.4, 0, 'i'], [2.7, 0], [3.1, 0.12], [3.6, 0]); p.gira = c(T, [0, 0], [1.1, 0.2], [2, 0.16], [2.5, 0.02], [3.1, -0.1], [3.8, 0]);
    p.curva += c(T, [0, 0], [0.4, 0.06], [1.2, -0.3], [2, -0.26], [2.6, -0.45], [3, -0.2], [3.6, 0.1], [4.4, 0]); p.amassa += c(T, [0, 0], [0.4, 0.14], [0.8, -0.1], [2.38, -0.05], [2.48, 0.24, 'o'], [2.9, 0.16], [3.1, -0.05], [3.6, 0], [3.68, 0.12, 'o'], [4, 0]); p.proprio = c(T, [0, 0], [0.4, -0.4], [1, 0.9], [2.3, 0.2], [3.1, 0.6], [4.2, 0]); ps[0].a = seno(T * 4) * 0.35;
    olha(s, T, [0, -0.4, 0.1], [0.3, -0.6, 0.2], [1.2, -0.62, -0.3], [2, -0.4, 0], [2.5, -0.62, -0.05], [3, 0.4, 0.1], [3.9, -0.4, 0.1]); pisca(s, T, 1.98, 2.96); if (T > 0.4 && T < 2) arregala(s, 0.45); else if (T > 2.4 && T < 2.95) desigual(s, 0, 0.9);
  },
  pensando(s, t) { // o mesmo aviso de quem está escrevendo: três pontos que sobem em ordem, no ritmo do ar
    const { p, ps } = s, P = 4.4, T = t % P; respira(s, 0.6); p.proprio = seno(t * 1.43) * 0.7 + 0.3; p.y = (0.5 - 0.5 * Math.cos(t * 1.43)) * 0.14; p.gira = seno(t * 0.95) * 0.1; p.curva += seno(t * 0.95 - 0.7) * -0.14; p.x = seno(t * 0.95) * 0.08; ps[0].a = seno(t * 1.43 - 1) * 0.5;
    olha(s, T, [0, -0.1, 0.45], [0.4, -0.45, 0.4], [1.5, 0, 0.55], [2.2, 0.45, 0.4], [3.2, 0.2, -0.15], [4, -0.1, 0.45]); pisca(s, T, 1.45, 3.15); if (T > 3.2 && T < 3.95) desigual(s, 1, 0.9);
    for (let i = 0; i < 3; i++) { const u = (t * 0.95 - i * 0.16) % 1.35; bolha(s, (i - 1) * 0.3, 0.26 + voo(u, 0, 0.5) * 0.2, 0.09 * vai(t, 0.1 + i * 0.12, 0.3 + i * 0.12) * (1 + voo(u, 0, 0.5) * 0.25)); }
  },
  preocupado(s, t) { // murcha até ficar pequeno, engole em seco e tenta encher de novo
    const { p, ps, bolinhas, f } = s, T = Math.max(0, t - 0.6) % 4.2, on = vai(t, 0, 0.5), tr = dura(T, 0, 0.7) + dura(T, 2.6, 3.4); pinta(s, 'medo');
    p.proprio = -1.7 * on + c(T, [0.9, 0], [1.9, 1.5], [2.3, 1.4], [2.55, 0, 'o'], [4.2, 0]) + tr * treme(s, 0.1); p.murcha = 0.3 * on; p.amassa = c(t, [0, 0], [0.3, 0.2, 'o'], [0.6, 0.1]) + c(T, [0.9, 0], [1.9, -0.1], [2.3, -0.08], [2.55, 0.12, 'o'], [3, 0]); p.x = on * 0.08 + tr * treme(s, 0.022); p.curva = c(T, [0, 0.1], [1.7, -0.14], [2.4, -0.1], [2.6, 0.18, 'o'], [4.2, 0.1]); ps[0].a = 0.55 * on + treme(s, 0.05); p.gira = c(T, [0, 0], [1.8, 0.08], [2.5, -0.05], [4.2, 0]);
    olha(s, T, [0, 0.35, -0.25], [0.9, -0.1, -0.05], [1.5, -0.5, 0.05], [2.5, 0.4, -0.3], [3.4, 0.1, -0.2]); pisca(s, T, 1.45, 2.46, 3.35); const u = (T - 1.3) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: f.largo + 0.1, y: f.alto * 0.75 - u * u * 0.8, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // sobe com o ar e desce com ele, balançando como barco
    const { p, ps, bolinhas, f } = s, on = vai(t, 0.2, 1.4), ar = 0.5 - 0.5 * Math.cos(t * 1.15); pinta(s, 'sono'); p.proprio = on * (ar * 2 - 0.7); p.y = on * ar * 0.2; p.gira = on * seno(t * 0.575) * 0.12; p.curva = on * (0.1 - seno(t * 0.575 - 0.6) * 0.14); p.murcha = 0.25 * on * (1 - ar); p.amassa = on * (0.1 - ar * 0.14); ps[0].a = on * (0.3 - seno(t * 1.15 - 0.8) * 0.45); p.vira = -0.2; p.sobe = -0.14 * on;
    if (t > 1) for (let i = 0; i < 3; i++) { const u = (t * 0.24 + i / 3) % 1; bolinhas.push({ x: -f.largo * 0.86 - 0.06 - u * 0.25 - seno(u * 7 + i) * 0.08, y: f.alto * 0.7 + 0.1 + u * 0.75, r: (0.035 + u * 0.09) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // soluça duas vezes e finge que não foi nada
    const { p, ps } = s; respira(s, 0.6); olha(s, t, [0, s.f.mira[0], s.f.mira[1]], [0.2, -0.2, 0.1], [0.64, 0.4, 0.05], [1.3, 0, 0.1], [1.75, -0.5, 0.25]);
    for (const q of [0.3, 1.1]) { p.proprio += c(t, [q - 0.2, 0], [q, -0.6], [q + 0.07, 1.6, 'o'], [q + 0.35, 0]); p.y += voo(t, q + 0.02, 0.26) * 0.16; p.amassa += c(t, [q, 0], [q + 0.07, -0.16, 'o'], [q + 0.28, 0], [q + 0.34, 0.14, 'o'], [q + 0.5, 0]); ps[0].a += c(t, [q, 0], [q + 0.1, 0.7, 'o'], [q + 0.5, 0]); if (t > q + 0.02 && t < q + 0.4) arregala(s, 0.7); } if (t > 1.75 && t < 2.2) pinta(s, 'calmo');
  },
  mania2(s, t) { // se espreguiça para cima e deixa o corpo cair
    const { p, ps } = s, e = c(t, [0, 0], [0.9, 1], [1.4, 1.05], [1.75, -0.2, 'i'], [2.1, 0]); respira(s, 0.6); p.amassa -= e * 0.2; p.proprio = e * 1.3; p.y = Math.max(0, e) * 0.12; p.curva += e * 0.18; ps[0].a = e * 0.7 + treme(s, 0.04) * Math.max(0, e); olha(s, t, [0, -0.5, 0.12], [0.4, -0.1, 0.35], [1.8, -0.5, 0.12]); if (t > 0.35 && t < 1.7) pinta(s, 'calmo');
  },
};
