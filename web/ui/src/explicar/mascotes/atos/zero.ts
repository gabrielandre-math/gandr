// Zero: educado e redondo. Rola, balança como joão-bobo e, quando se anima, vira 1.
import { arregala, desigual, pinta, umOlho } from '../jeitos';
import { dura, k as c, PI, seno, vai, voo } from '../tempo';
import { confete, olha, pisca, respira, treme, type Atos } from './comum';

export const ZERO: Atos = {
  cumprimenta(s, t) { // uma reverência bem funda e outra pequena
    const { p, ps } = s, r = c(t, [0, 0], [0.16, -0.24], [0.5, 1, 'b'], [0.88, 1], [1.16, -0.14], [1.32, 0], [1.44, 0], [1.62, 0.5, 'b'], [1.86, 0.45], [2.1, -0.05], [2.3, 0]); p.curva = -r * 0.66; p.gira = -r * 0.12; p.amassa = r * 0.07 + c(t, [0, 0], [0.16, -0.08], [1.1, 0], [1.2, -0.12], [1.36, 0.04], [1.5, 0]); p.x = r * 0.12; ps[0].a = r * 0.12; p.proprio = -r * 0.1;
    olha(s, t, [0, -0.4, 0.15], [0.16, -0.2, 0.3], [0.4, -0.25, -0.45], [0.98, -0.2, 0.25], [1.5, -0.2, -0.2], [1.95, -0.3, 0.15]); if (t > 0.26 && t < 1) pinta(s, 'calmo'); else if (t >= 1.05 && t < 1.9) pinta(s, 'feliz');
  },
  ideia(s, t) { // gira feito moeda, vira 1 com um salto e volta a ser 0
    const { p } = s; p.roda = vai(t, 0.34, 0.86); p.proprio = c(t, [0, 0], [0.3, -0.4], [0.58, 1.1, 'o'], [1.5, 1], [1.62, 1.08], [1.76, -0.3, 'o'], [1.95, 0]); p.y = voo(t, 0.34, 0.52) * 0.52 + voo(t, 1.6, 0.2) * 0.1; p.amassa = c(t, [0, 0], [0.3, 0.34], [0.42, -0.2, 'o'], [0.8, -0.02], [0.9, 0.16, 'o'], [1.04, -0.08], [1.2, 0], [1.76, 0], [1.86, 0.22, 'o'], [2, -0.05], [2.2, 0]); p.gira = c(t, [0.8, 0], [0.95, -0.08], [1.15, 0.06], [1.4, 0]);
    olha(s, t, [0, -0.4, 0.15], [0.06, 0, -0.3], [0.5, 0, 0.5], [1.3, 0.2, 0.3]); if (t < 0.32) p.fecha = 0.45; else if (t < 1.35) arregala(s, 0.8); else pinta(s, 'feliz'); const u = (t - 0.9) / 0.6; if (u > 0 && u < 1) for (let i = 0; i < 6; i++) { const a = PI * (0.1 + i * 0.16); s.bolinhas.push({ x: Math.cos(a) * (0.7 + u * 0.5), y: 0.9 + seno(a) * (0.6 + u * 0.45), r: 0.075 * (1 - u) * Math.min(1, u * 9), o: 1 }); }
  },
  surpreso(s, t) { // pula reto e fica alternando entre 0 e 1, sem saber qual é
    const { p, ps } = s; p.y = voo(t, 0.07, 0.36) * 0.48; p.proprio = c(t, [0, 0], [0.07, -0.3], [0.2, 0.7, 'o'], [0.44, -0.4, 'o'], [0.6, 0.35], [0.76, -0.2], [0.92, 0.1], [1.1, 0]); p.amassa = c(t, [0, 0], [0.06, 0.26], [0.14, -0.26, 'o'], [0.4, -0.04], [0.47, 0.24, 'o'], [0.6, -0.12], [0.75, 0.06], [0.9, 0]); p.x = c(t, [0, 0], [0.07, 0], [0.42, 0.12, 'o'], [1.4, 0]) + dura(t, 0.5, 1) * treme(s, 0.02); ps[0].x = dura(t, 0.5, 1) * treme(s, 0.04);
    olha(s, t, [0, -0.4, 0.15], [0.07, -0.1, 0.1], [0.78, 0.35, 0.05], [1.05, -0.35, 0.1]); pisca(s, t, 0.7, 1); arregala(s, c(t, [0, 0], [0.07, 1.2], [0.8, 0.8], [1.4, 0]));
  },
  comemora(s, t) { // rola até o canto, volta rolando e roda como pião
    const { p, ps } = s; p.x = c(t, [0, 0], [0.12, 0.08], [0.7, -0.36], [0.86, -0.38], [1.5, 0.36], [1.62, 0.36], [2.1, 0], [2.8, 0]); p.rola = c(t, [0, 0], [0.12, -0.12], [0.72, 2 * PI + 0.15], [0.84, 2 * PI], [0.92, 2 * PI + 0.2], [1.52, -0.15], [1.62, 0]); p.y = c(t, [1.66, 0], [1.86, 0.34, 'o'], [2.12, 0, 'i']); p.roda = 2 * vai(t, 1.66, 2.36);
    p.bola = dura(t, 0.14, 1.56, 0.14) * 0.45; p.amassa = c(t, [0, 0], [0.1, 0.2], [0.22, 0], [0.74, 0], [0.82, 0.12, 'o'], [0.94, 0], [1.5, 0], [1.62, 0.32], [1.72, -0.22, 'o'], [2.1, -0.02], [2.18, 0.26, 'o'], [2.32, -0.08], [2.5, 0]); ps[0].a = c(t, [2.3, 0], [2.42, 0.2], [2.6, -0.1], [2.8, 0]); olha(s, t, [0, 0, 0.1], [1.6, 0, 0.2]); pinta(s, 'feliz'); confete(s, t, 0.78, -0.3, 0.9, 5, 0.7); confete(s, t, 1.76, 0, 1, 11, 1.1);
  },
  orgulhoso(s, t) { // ajeita a postura até ficar quase um 1
    const { p, ps } = s, r = dura(t, 0.1, 3, 0.35); p.proprio = r * 0.55 + c(t, [2.9, 0], [3.05, -0.2], [3.2, 0]); p.amassa = c(t, [0, 0], [0.15, 0.2], [0.42, -0.14, 'b'], [2.85, -0.08], [3.05, 0.1, 'o'], [3.2, 0]); p.curva = r * (-0.14 + seno(t * 2) * 0.06); p.gira = r * seno(t * 2) * 0.03; ps[0].a = r * -0.12; olha(s, t, [0, -0.3, 0], [0.2, -0.25, 0.4], [1.42, 0.45, 0], [2.12, -0.25, 0.42]); if (t < 0.18 || t > 2.95) return; pinta(s, 'calmo'); if (t > 1.42 && t < 2.12) umOlho(s, 1, 'aberto');
  },
  confuso(s, t) { // joão-bobo: vai, volta e quase cai
    const { p, ps } = s, d = Math.max(0, t - 0.16), b = -Math.cos(d * 5.4) * 0.5 * Math.exp(-d * 0.75) + 0.5 * Math.exp(-d * 9); p.gira = c(t, [0, 0], [0.16, 0]) + (t > 0.16 ? b * vai(t, 0.16, 0.34) * (1 - vai(t, 2.2, 2.6)) : 0); p.x = -p.gira * 0.3; p.curva = p.gira * -0.5; ps[0].a = p.gira * 0.3; p.amassa = c(t, [0, 0], [0.14, 0.14], [0.36, 0]); p.vira = c(t, [0, -0.4], [0.2, 0], [2.6, -0.4]) + p.gira * 0.8; p.sobe = 0.25 - Math.abs(p.gira) * 0.4; pisca(s, t, 1.05, 2.2); desigual(s, Math.floor(d / 0.58) % 2 ? 1 : 0, 0.9);
  },
  curioso(s, t) { // rola um quarto para o lado, espia deitado e volta
    const { p } = s, T = t % 4.2; respira(s, 0.7); p.x = c(T, [0, 0], [0.4, 0.05], [1, -0.32], [1.15, -0.28], [2.6, -0.28], [2.75, -0.32], [3.35, 0.03], [3.55, 0]); p.rola = c(T, [0, 0], [0.4, -0.1], [1, 0.72], [1.2, 0.58, 'b'], [2.6, 0.6], [2.75, 0.68], [3.35, -0.12], [3.6, 0]); p.amassa += c(T, [0, 0], [0.36, 0.16], [0.6, -0.04], [1, 0.04], [1.3, -0.06], [2.6, 0], [2.74, 0.12], [3, -0.04], [3.4, 0.08], [3.7, 0]) + dura(T, 1.4, 2.4) * seno(T * 7) * 0.02; p.proprio = c(T, [0, 0], [1.2, -0.12], [2.6, -0.12], [3.4, 0]);
    olha(s, T, [0, -0.4, 0.15], [0.2, -0.62, 0], [1.3, -0.55, 0.2], [1.8, -0.2, 0.3], [2.3, -0.6, 0], [3.4, -0.4, 0.15]); pisca(s, T, 1.75, 3.35); if (T > 1.1 && T < 2.65) desigual(s, 0, 0.9);
  },
  pensando(s, t) { // anda de um lado para o outro rolando de leve; de vez em quando arrisca um 1
    const { p, ps } = s, P = 5.6, T = t % P; respira(s, 0.6); p.x = c(T, [0, 0], [1.1, -0.26], [1.9, -0.26], [3.3, 0.26], [4.1, 0.26], [P, 0]); p.rola = -p.x * 0.62 / 0.7; p.curva += c(T, [0, 0], [1.1, -0.1], [1.9, 0], [2.6, 0.12], [3.3, 0], [P, 0]); p.proprio = c(T, [1.2, 0], [1.42, 0.75, 'b'], [1.8, 0.7], [1.94, -0.12, 'o'], [2.1, 0], [3.4, 0], [3.62, 0.75, 'b'], [3.98, 0.7], [4.12, -0.12, 'o'], [4.3, 0]); p.amassa += c(T, [1.1, 0], [1.24, 0.14], [1.42, -0.06], [1.8, 0], [1.96, 0.12, 'o'], [2.2, 0], [3.3, 0], [3.44, 0.14], [3.62, -0.06], [4, 0], [4.14, 0.12, 'o'], [4.4, 0]); ps[0].a = p.x * 0.3;
    olha(s, T, [0, -0.3, 0.3], [0.2, -0.45, 0.35], [1.1, -0.1, 0.55], [1.9, 0.4, 0.3], [2.6, 0.4, -0.2], [3.3, 0.1, 0.55], [4.1, -0.4, 0.3]); pisca(s, T, 1.88, 2.54, 4.06); if (T > 2.6 && T < 3.25) desigual(s, 1, 0.9);
    const tres = [0.5, 1.5, 3.7]; tres.forEach((q, i) => { const on = c(T, [q, 0], [q + 0.16, 1.3, 'o'], [q + 0.3, 1], [P - 0.4, 1], [P - 0.15, 0]); if (on > 0.02) s.bolinhas.push({ x: s.f.bola[0] + (i - 1) * 0.28 + p.x, y: s.f.alto + 0.42 + voo(T, q, 0.36) * 0.16 + seno(t * 2 - i) * 0.02, r: 0.085 * on, o: 1 }); });
  },
  preocupado(s, t) { // se encolhe e balança de leve, com os olhos correndo
    const { p, ps, bolinhas, f } = s, T = Math.max(0, t - 0.4) % 4, on = c(t, [0, 0], [0.12, -0.15], [0.4, 1, 'b']), tr = dura(T, 0, 0.7) + dura(T, 2.4, 3.2); pinta(s, 'medo'); p.proprio = -0.3 * on; p.murcha = 0.34 * on; p.amassa = c(t, [0, 0], [0.12, -0.16], [0.36, 0.24, 'o'], [0.6, 0.12]) + c(T, [0.9, 0], [1.3, -0.1], [2.2, -0.08], [2.42, 0.12, 'o'], [3, 0]); p.x = on * 0.08 + tr * treme(s, 0.022); p.curva = c(T, [0, 0.16], [0.9, 0.14], [1.4, -0.3], [2.2, -0.26], [2.42, 0.22, 'o'], [4, 0.16]); p.gira = -p.curva * 0.25; ps[0].a = 0.06 * on + tr * treme(s, 0.03);
    olha(s, T, [0, 0.35, -0.25], [0.95, 0, -0.1], [1.35, -0.5, 0.05], [1.8, 0.1, 0], [2.3, 0.4, -0.3], [3.3, 0, -0.2]); pisca(s, T, 1.3, 2.24, 3.26); const u = (T - 1.4) / 1.1; if (u > 0 && u < 1) bolinhas.push({ x: f.largo + 0.2, y: f.alto * 0.86 - u * u, r: 0.09 * Math.min(1, u * 6) * Math.min(1, (1 - u) * 5), o: 0.9 });
  },
  dormindo(s, t) { // vai tombando até deitar de lado
    const { p, bolinhas } = s, cai = c(t, [0, 0], [0.5, 0.06], [1.5, 0.16], [2.1, 1, 'i'], [2.24, 0.9, 'o'], [2.44, 1]), ar = 0.5 - 0.5 * Math.cos(t * 1.2); pinta(s, 'sono'); p.rola = -cai * (PI / 2 - 0.12); p.x = cai * 0.12; p.amassa = c(t, [0, 0], [0.6, 0.08], [2.08, 0], [2.18, 0.18, 'o'], [2.4, 0.03], [2.7, 0.06]) - ar * 0.09 * cai; p.murcha = 0.12; p.vira = 0.05; p.sobe = -0.12; p.proprio = -ar * 0.05;
    if (t > 2.4) for (let i = 0; i < 3; i++) { const u = (t * 0.27 + i / 3) % 1; bolinhas.push({ x: 1.05 + u * 0.24 + seno(u * 7 + i) * 0.08, y: 0.35 + u * 0.95, r: (0.035 + u * 0.09) * Math.min(1, u * 5), o: Math.min(1, (1 - u) * 2.2) }); }
  },
  mania(s, t) { // vira 1 para ver como fica
    const { p } = s; respira(s, 0.6); p.proprio = c(t, [0, 0], [0.18, -0.3], [0.4, 1.1, 'o'], [0.55, 0.95], [1.4, 1], [1.55, 1.1], [1.7, -0.3, 'o'], [1.9, 0]); p.amassa += c(t, [0, 0], [0.18, 0.2], [0.34, -0.12, 'o'], [0.55, 0], [1.55, 0], [1.72, 0.16, 'o'], [1.9, 0]); p.gira = c(t, [0.4, 0], [0.8, 0.07], [1.2, -0.07], [1.5, 0]); olha(s, t, [0, -0.42, 0.2], [0.4, -0.4, -0.3], [0.85, 0.4, -0.3], [1.3, 0, 0.2], [1.95, -0.42, 0.2]); if (t > 1.3 && t < 2) pinta(s, 'feliz');
  },
  mania2(s, t) { // uma voltinha de moeda
    const { p } = s; respira(s, 0.6); p.roda = vai(t, 0.35, 1.25); p.y = voo(t, 0.35, 0.5) * 0.12; p.amassa += c(t, [0, 0], [0.3, 0.18], [0.46, -0.12, 'o'], [0.85, 0.06], [1.2, -0.03], [1.34, 0.08], [1.6, 0]); p.vira = c(t, [0, -0.42], [0.35, 0], [1.4, 0], [1.6, -0.42]); p.sobe = 0.15; if (t > 1.3 && t < 1.95) pinta(s, 'feliz');
  },
};
