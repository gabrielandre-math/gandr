// Mais: exato. Quatro braços iguais: acena, põe na cintura, coça o queixo e vira um x quando descobre algo.
import { arregala, desigual, estica, pinta, todas, umOlho } from '../jeitos';
import { dura, k as c, PI, seno, vai, voo } from '../tempo';
import { bolha, confete, fecha, olha, pisca, respira, treme, type Atos } from './comum';

/** O braço 0 é o de cima, 1 o da direita, 2 o de baixo e 3 o da esquerda. */
export const MAIS: Atos = {
  cumprimenta(s, t) { // a mão na cintura e o outro braço dando tchau bem alto
    const { p, ps } = s, on = dura(t, 0.14, 2.25, 0.22), w = seno(t * 15.5);
    p.y = voo(t, 0.16, 0.3) * 0.22; p.amassa = c(t, [0, 0], [0.13, 0.28], [0.22, -0.22, 'o'], [0.44, 0.04], [0.5, 0.18, 'o'], [0.64, -0.06], [0.8, 0]); p.amassa += on * seno(t * 31) * 0.014;
    ps[1].a = on * (0.72 + w * 0.42); estica(s, 1, on * 0.16); ps[3].a = on * 0.42; estica(s, 3, -on * 0.08); ps[0].a = -on * (0.08 + seno(t * 15.5 - 1) * 0.12); p.gira = on * (0.1 - w * 0.035); p.curva = -on * (0.16 + seno(t * 15.5 - 0.8) * 0.06);
    olha(s, t, [0, 0.3, 0.1], [0.1, 0.1, -0.15], [0.24, 0.2, 0.2]); if (t < 0.22) arregala(s, 0.5); else if (t > 0.45 && t < 1.55) pinta(s, 'feliz'); else if (t < 1.98 && t > 0.45) umOlho(s, 1, 'feliz');
  },
  ideia(s, t) { // junta tudo, estala virando um x e solta uma bolinha de cada ponta
    const { p } = s;
    p.giro = c(t, [0, 0], [0.32, -0.2], [0.5, 0.6], [0.62, 0.47], [0.72, 0.5], [1.5, 0.5], [1.62, 0.42], [1.76, 1.08, 'o'], [1.92, 1]); p.y = voo(t, 0.36, 0.4) * 0.5 + voo(t, 1.6, 0.26) * 0.18;
    todas(s, (_, i) => estica(s, i, c(t, [0, 0], [0.32, -0.2], [0.44, 0.26, 'o'], [0.6, 0.1], [0.78, 0.16], [1.5, 0.13], [1.62, -0.12], [1.76, 0.12, 'o'], [1.95, 0]) + (t > 0.8 && t < 1.5 ? seno(t * 12 + i * PI / 2) * 0.05 : 0)));
    p.amassa = c(t, [0, 0], [0.32, 0.3], [0.44, -0.12, 'o'], [0.74, 0], [0.8, 0.22, 'o'], [0.94, -0.05], [1.1, 0], [1.5, 0], [1.6, 0.14], [1.72, -0.12, 'o'], [1.9, 0.1], [2.1, 0]);
    olha(s, t, [0, 0.3, 0.1], [0.05, 0, -0.35], [0.36, 0, 0.45], [1.1, 0.2, 0.25]); if (t < 0.34) p.fecha = 0.4; else if (t < 1.1) arregala(s, 1); else pinta(s, 'feliz');
    const u = (t - 0.42) / 0.85; if (u > 0 && u < 1) for (let i = 0; i < 4; i++) { const a = PI / 4 + (i * PI) / 2, r = 1.05 + (1 - (1 - u) ** 3) * 0.55; s.bolinhas.push({ x: Math.cos(a) * r, y: 0.45 + seno(a) * r, r: 0.12 * Math.min(1, u * 8) * (1 - u * u), o: 1 }); }
  },
  surpreso(s, t) { // os braços disparam para fora e ele fica no ar um instante a mais
    const { p, ps } = s, e = c(t, [0, 0], [0.07, -0.18], [0.15, 0.36, 'o'], [0.62, 0.24], [0.9, 0.05], [1.5, 0]);
    todas(s, (_, i) => { if (i !== 2) estica(s, i, e); }); ps[1].a = c(t, [0, 0], [0.15, 0.5, 'o'], [0.9, 0.3], [1.4, 0]) + dura(t, 0.45, 1) * treme(s, 0.05); ps[3].a = c(t, [0, 0], [0.15, -0.5, 'o'], [0.9, -0.3], [1.4, 0]) - dura(t, 0.45, 1) * treme(s, 0.05);
    p.y = voo(t, 0.07, 0.42) * 0.5; p.x = c(t, [0, 0], [0.07, 0], [0.46, 0.14, 'o'], [1.5, 0]); p.amassa = c(t, [0, 0], [0.06, 0.24], [0.14, -0.2, 'o'], [0.46, -0.05], [0.53, 0.22, 'o'], [0.66, -0.08], [1.4, 0]); p.gira = c(t, [0, 0], [0.15, -0.16, 'o'], [0.5, -0.05], [1.3, 0]);
    olha(s, t, [0, 0.3, 0.1], [0.07, -0.1, 0.1], [0.7, 0.35, 0], [0.95, -0.2, 0.05], [1.25, 0.3, 0.1]); pisca(s, t, 0.62, 0.84); arregala(s, c(t, [0, 0], [0.07, 1.25], [0.75, 0.8], [1.4, 0]));
  },
  comemora(s, t) { // dá estrela até o canto, volta de hélice e termina de braços para cima
    const { p, ps } = s;
    p.x = c(t, [0, 0], [0.12, 0], [0.82, 0.42], [1.05, 0.42], [1.9, 0], [2.8, 0]); p.giro = c(t, [0, 0], [0.12, 0.08], [0.82, -1.06], [0.95, -1], [1.08, -0.94], [1.86, -8, 'l'], [2.8, -8]);
    p.y = voo(t, 0.16, 0.3) * 0.12 + voo(t, 0.48, 0.3) * 0.12 + c(t, [1.08, 0], [1.5, 0.62, 'o'], [1.88, 0, 'i']); p.amassa = c(t, [0, 0], [0.1, 0.24], [0.2, -0.05], [0.8, 0], [0.88, 0.2, 'o'], [1.03, 0.3], [1.12, -0.26, 'o'], [1.5, 0], [1.86, -0.06], [1.94, 0.32, 'o'], [2.08, -0.14], [2.22, 0.06], [2.36, 0]);
    const alto = dura(t, 1.96, 2.75, 0.14); todas(s, (_, i) => estica(s, i, dura(t, 1.12, 1.84) * 0.14)); const w = seno(t * 19) * 0.12; ps[1].a += alto * (0.8 + w); ps[3].a -= alto * (0.8 - w); estica(s, 1, alto * 0.14); estica(s, 3, alto * 0.14);
    p.curva = alto * seno(t * 9.5) * 0.12; olha(s, t, [0, 0, 0.1], [0.12, 0.4, 0], [0.9, -0.1, 0.4], [1.9, 0, 0.2]); pinta(s, 'feliz'); confete(s, t, 0.84, 0.42, 0.9, 6, 0.8); confete(s, t, 1.96, 0, 1, 10, 1.15);
  },
  orgulhoso(s, t) { // mãos na cintura e queixo para cima
    const { p, ps } = s, r = dura(t, 0.08, 3.05, 0.3), esp = dura(t, 1.42, 2.12, 0.12);
    ps[1].a = -r * 0.4; ps[3].a = r * 0.4; estica(s, 1, -0.05 * r); estica(s, 3, -0.05 * r); estica(s, 0, r * 0.12); p.amassa = c(t, [0, 0], [0.16, 0.2], [0.4, -0.2, 'b'], [2.9, -0.15], [3.15, 0]) + seno(t * 3.2) * 0.018 * r;
    p.curva = r * (seno(t * 1.9) * 0.1 - 0.06) + esp * 0.18; p.gira = r * seno(t * 1.9) * 0.05; ps[0].a = r * seno(t * 1.9 - 0.7) * 0.12;
    olha(s, t, [0, 0.2, 0], [0.18, 0.28, 0.42], [1.42, -0.42, 0], [2.12, 0.3, 0.46]); if (t < 0.18 || t > 2.95) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 0, 'aberto');
  },
  confuso(s, t) { // dá de ombros, tenta virar um x, não era isso, e volta
    const { p, ps } = s, o = c(t, [0, 0], [0.14, -0.2], [0.34, 1, 'b'], [0.9, 0.9], [1.06, 0]) + c(t, [1.8, 0], [2, 1, 'b'], [2.4, 0.9], [2.65, 0]);
    ps[1].a = o * 0.6; ps[3].a = -o * 0.6; estica(s, 0, -0.14 * o); p.amassa = c(t, [0, 0], [0.14, 0.12], [0.34, -0.1, 'b'], [0.95, -0.05], [1.08, 0.18], [1.2, -0.08], [1.7, 0.08], [1.85, 0.12], [2, -0.1], [2.6, 0]);
    p.giro = c(t, [0, 0], [1, 0], [1.08, -0.08], [1.22, 0.5, 'b'], [1.62, 0.5], [1.7, 0.56], [1.84, 0, 'b']); p.gira = c(t, [0, 0], [0.36, -0.16, 'b'], [0.95, -0.18], [1.15, 0.04], [1.7, 0.04], [2, 0.2, 'b'], [2.4, 0.18], [2.7, 0]); p.curva = -p.gira * 0.9;
    olha(s, t, [0, 0.2, 0.1], [0.15, -0.4, 0.25], [0.6, 0.35, 0.3], [1.12, 0, 0.4], [1.45, 0.1, -0.3], [1.9, 0.35, 0.2]); pisca(s, t, 1.08, 1.68); desigual(s, t < 1.1 || t > 1.72 ? 0 : 1, 1);
  },
  curioso(s, t) { // se inclina com o braço em pala, vai um passo e confere de novo
    const { p, ps } = s, T = t % 4.2, a = dura(T, 0.15, 1.6, 0.22), b = dura(T, 2.2, 3.5, 0.22);
    respira(s, 0.7); p.x = c(T, [0, 0], [1.72, 0], [2.08, 0.32], [3.56, 0.32], [3.94, 0]); p.giro = c(T, [0, 0], [1.66, 0], [1.74, 0.1], [2.08, -1], [3.5, -1], [3.6, -1.1], [3.94, 0]);
    p.amassa += c(T, [0, 0], [0.12, 0.14], [0.36, -0.14, 'b'], [1.55, -0.1], [1.72, 0.18], [1.9, -0.06], [2.12, 0.18, 'o'], [2.4, -0.12], [3.45, -0.1], [3.6, 0.16], [3.75, -0.06], [3.98, 0.12, 'o'], [4.2, 0]);
    p.curva += a * 0.4 - b * 0.34; p.gira = -a * 0.1 + b * 0.1; const v = T > 1.9 && T < 3.8; if (v) { ps[1].a += b * 0.5; ps[2].a -= b * 0.2; } else { ps[3].a -= a * 0.55; ps[1].a -= a * 0.28; } ps[0].a -= v ? 0 : a * 0.2;
    olha(s, T, [0, 0.3, 0.1], [0.1, 0.58, 0.2], [0.8, 0.45, -0.25], [1.25, 0.6, 0.1], [1.66, 0.3, 0], [2.14, -0.5, 0.22], [2.85, -0.55, -0.2], [3.5, 0.2, 0.05]); pisca(s, T, 1.62, 3.48);
    if (T > 0.2 && T < 1.6) desigual(s, 0, 0.9); else if (T > 2.2 && T < 3.45) desigual(s, 1, 0.9);
  },
  pensando(s, t) { // a mão no queixo, batucando; a cada tentativa gira um quarto, e um ponto acende
    const { p, ps } = s, P = 4.4, T = t % P, passo = [1.15, 2.3, 3.45], bat = dura(T, 0.1, 1, 0.12) + dura(T, 1.5, 2.15, 0.12) + dura(T, 2.65, 3.3, 0.12);
    respira(s, 0.8); let g = 0; for (const q of passo) g -= c(T, [q - 0.14, 0], [q, -0.12], [q + 0.24, 1.08], [q + 0.36, 1]); const antes = 3 * Math.floor(t / P); p.giro = g - antes;
    const n = passo.filter((q) => T > q + 0.05).length, mao = (((3 - n - antes) % 4) + 4) % 4, sai = passo.reduce((a, q) => a * (1 - dura(T, q - 0.2, q + 0.3, 0.12)), 1);
    ps[mao].a = (0.62 + Math.max(0, seno(T * 14)) * 0.16 * bat) * sai; estica(s, mao, -0.06 * sai);
    for (const q of passo) p.amassa += c(T, [q - 0.2, 0], [q - 0.02, 0.12], [q + 0.1, -0.1, 'o'], [q + 0.24, 0.12, 'o'], [q + 0.42, 0]); p.gira = c(T, [0, 0.1], [1, 0.12], [1.4, -0.09], [2.2, -0.1], [2.55, 0.12], [3.3, 0.12], [3.7, 0], [P, 0.1]); p.curva -= p.gira * 1.1;
    olha(s, T, [0, 0.05, 0.4], [0.2, -0.45, 0.42], [1.2, 0.1, 0.5], [1.5, 0.45, 0.45], [2.32, 0, 0.5], [2.65, -0.35, -0.12], [3.5, 0.1, 0.5]); pisca(s, T, 1.1, 2.26, 3.42); if (T > 2.7 && T < 3.35) desigual(s, 1, 0.9);
    passo.forEach((q, i) => { const some = 1 - vai(T, P - 0.3, P - 0.08), u = c(T, [q, 0], [q + 0.2, 1.35, 'o'], [q + 0.36, 1]), v = Math.max(0, T - q); bolha(s, (i - 1) * 0.28, 0.26 + voo(T, q, 0.36) * 0.22 + seno(v * 10) * 0.04 * Math.exp(-v * 3), 0.085 * u * some); });
  },
  preocupado(s, t) { // se abraça e treme; espia para um lado e para o outro
    const { p, ps, bolinhas, f } = s, T = Math.max(0, t - 0.4) % 4.2, on = c(t, [0, 0], [0.12, -0.15], [0.4, 1, 'b']), tr = dura(T, 0, 0.6) + dura(T, 2.2, 3);
    pinta(s, 'medo'); ps[1].a = -0.4 * on + treme(s, 0.05); ps[3].a = 0.4 * on - treme(s, 0.05); todas(s, (_, i) => estica(s, i, (i === 2 ? 0 : -0.08) * on)); p.murcha = 0.3 * on;
    p.amassa = c(t, [0, 0], [0.12, -0.14], [0.36, 0.2, 'o'], [0.6, 0.1]) + tr * treme(s, 0.014) + c(T, [0.7, 0], [1, 0.05], [1.3, -0.08], [2.1, -0.06], [2.22, 0.12, 'o'], [3, 0]); p.x = tr * treme(s, 0.02) + c(t, [0, 0], [0.36, 0.1]) - c(T, [2.1, 0], [2.3, 0.14, 'o'], [3.4, 0.12], [4.2, 0]);
    p.curva = c(T, [0, 0.1], [0.9, 0.1], [1.3, -0.24], [2.1, -0.22], [2.3, 0.2, 'o'], [4.2, 0.1]); p.gira = c(T, [0, 0], [1.3, 0.09], [2.1, 0.08], [2.3, -0.08], [4.2, 0]); ps[0].a = -p.curva * 0.8;
    olha(s, T, [0, 0.3, -0.25], [0.9, 0, -0.1], [1.2, -0.55, 0.05], [2.18, 0.35, -0.25], [3.2, 0.5, 0], [3.8, 0.3, -0.25]); pisca(s, T, 1.08, 2.12, 3.14);
    const u = (T - 1.4) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: f.largo + 0.2, y: f.alto * 0.9 - u * u * 0.95, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // os braços arriam, ele vai tombando, acorda num susto e volta a cair
    const { p, ps, bolinhas, f } = s, on = vai(t, 0.2, 1.4), P = 7.5, T = Math.max(0, t - 1) % P, cai = c(T, [0, 0], [5.9, 1, 'l'], [6.05, -0.2, 'o'], [6.6, 0], [P, 0]), ar = 0.5 - 0.5 * Math.cos(t * 1.25);
    pinta(s, 'sono'); if (T > 5.95 && T < 6.5) arregala(s, 0.4); ps[1].a = on * (-0.62 + ar * 0.12); ps[3].a = on * (0.62 - ar * 0.12); ps[0].a = -on * cai * 0.5; p.murcha = 0.35 * on; p.amassa = on * (0.1 - ar * 0.09) + c(T, [5.9, 0], [6.02, -0.14, 'o'], [6.4, 0]);
    p.curva = on * cai * 0.55; p.gira = -on * cai * 0.1; p.vira = 0.2 + cai * 0.12; p.sobe = -0.14 * on - cai * 0.14;
    if (t > 1.2) for (let i = 0; i < 3; i++) { const u = (t * 0.28 + i / 3) % 1; bolinhas.push({ x: f.largo * 0.78 + u * 0.3 + seno(u * 7 + i) * 0.08 + cai * 0.25, y: f.alto * 0.75 + u * 0.75 - cai * 0.2, r: (0.035 + u * 0.085) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // tique, taque: vai e volta como um ponteiro
    const { p } = s; respira(s, 0.6); olha(s, t, [0, s.f.mira[0], s.f.mira[1]], [0.3, 0.4, 0.05], [0.9, -0.4, 0.05], [1.5, 0.4, 0.05], [2.05, s.f.mira[0], s.f.mira[1]]);
    p.giro += c(t, [0.2, 0], [0.3, 0.1], [0.48, -1.1], [0.58, -1], [0.82, -1], [0.9, -1.1], [1.08, 0.1], [1.18, 0], [1.42, 0], [1.5, 0.1], [1.68, -1.1], [1.78, -1]); for (const q of [0.42, 1.02, 1.62]) p.amassa += c(t, [q - 0.12, 0], [q - 0.04, -0.06], [q + 0.03, 0.12, 'o'], [q + 0.16, 0]);
  },
  mania2(s, t) { // se espreguiça com os quatro braços e estala
    const { p, ps } = s, e = c(t, [0, 0], [0.3, -0.08], [1.1, 0.24], [1.4, 0.26], [1.5, -0.06, 'o'], [1.7, 0]);
    respira(s, 0.6); todas(s, (_, i) => { if (i !== 2) estica(s, i, e); }); ps[1].a += e * 1.6 + (e > 0.18 ? treme(s, 0.03) : 0); ps[3].a -= e * 1.6 + (e > 0.18 ? treme(s, 0.03) : 0); p.amassa += -e * 0.5 + c(t, [1.4, 0], [1.52, 0.14, 'o'], [1.8, 0]); p.curva += c(t, [0, 0], [1.1, -0.14], [1.4, -0.14], [1.6, 0]);
    olha(s, t, [0, 0.4, 0.14], [0.35, 0.1, 0.3], [1.6, 0.4, 0.14]); if (t > 0.3 && t < 1.45) pinta(s, 'calmo'); if (t > 1.7) fecha(s, t, 1.72, 1.84);
  },
};
