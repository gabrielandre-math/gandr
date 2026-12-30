// As ações que a página conduz: andar, saltar, empurrar, puxar. Cada uma é uma
// conta de `k`, de 0 a 1, e por isso anda para a frente e para trás com a
// rolagem. Quem leva o mascote de um lugar a outro é a página; aqui está o peso.
import { arregala, desigual, mexe, estica, pinta, todas, type Instante } from './jeitos';
import type { Quem } from './formas';
import { cosseno, dura, entre, k as c, PI, seno, vai } from './tempo';

export interface OpcoesDaAcao {
  /** Para onde: 1 é a direita e -1 é a esquerda. */
  lado?: number;
  /** De 0 a 1,5: quanto da ação aparece. */
  forca?: number;
  /** De 0 a 1: o peso do que ele carrega. */
  peso?: number;
  /** De 0 a 1: passeio ou correria. */
  pressa?: number;
  /** A cara durante a ação, quando não é a dela. */
  cara?: 'normal' | 'feliz' | 'calmo' | 'sono' | 'medo';
}
export type Acao = 'andar' | 'saltar' | 'pousar' | 'empurrar' | 'puxar' | 'carregar' | 'pegar' | 'largar' | 'sentar' | 'levar' | 'cansar' | 'virar' | 'juntar';

/** Para que lado o desenho de cada um já está virado. Quem é igual dos dois lados não precisa virar. */
const FRENTE: Partial<Record<Quem, number>> = { broto: 1, balao: -1, seta: -1, degrau: 1, pasta: 1 };
/** Quanto cada um anda num passo, em metades da altura. */
const PASSADA: Partial<Record<Quem, number>> = { broto: 1.5, balao: 1.25, astro: 1.25, seta: 1.7, zero: 1.1, pilha: 1.15, mais: 1.57, degrau: 1.1, gomo: 1.0, pasta: 0.95 };
export const passadaDe = (q: Quem) => PASSADA[q] ?? 1.5;

type Cena = (s: Instante, k: number, op: OpcoesDaAcao) => void;
const ladoDe = (op: OpcoesDaAcao) => ((op.lado ?? 1) < 0 ? -1 : 1);
/** Vira o corpo para onde ele vai. */
const deFrente = (s: Instante, l: number) => { const f = FRENTE[s.quem]; s.p.rumo = f && f !== l ? 1 : 0; };
/** Os braços de quem tem braços; nos outros, a parte que balança. `d` é o da direita e `e` o da esquerda, para cima. */
export const bracos = (s: Instante, d: number, e = d) => {
  const { ps, quem } = s;
  if (quem === 'mais') { ps[1].a += d; ps[3].a -= e; }
  else if (quem === 'astro') { ps[1].a += d; ps[4].a -= e; ps[2].a -= d * 0.3; ps[3].a += e * 0.3; }
  else if (quem === 'broto') { ps[0].a -= e * 0.6; ps[1].a += (d - e) * 0.2; }
  else if (quem === 'pasta') s.p.proprio += Math.max(0, (d + e) * 0.5);
  else ps.forEach((_, i) => mexe(s, i, (i % 2 ? -d : e) * 0.5));
};
/** Os braços vão para um lado: o da frente agarra e o de trás acompanha. */
const agarra = (s: Instante, l: number, quanto: number) => {
  const { ps, quem } = s;
  if (quem === 'mais' || quem === 'astro') { const perto = quem === 'mais' ? (l > 0 ? 1 : 3) : l > 0 ? 1 : 4; estica(s, perto, 0.26 * quanto); ps[0].a -= l * 0.3 * quanto; ps[quem === 'mais' ? 2 : l > 0 ? 3 : 2].a -= l * 0.22 * quanto; }
  else ps.forEach((_, i) => mexe(s, i, -l * (s.p.rumo ? -1 : 1) * 0.22 * quanto * (i + 1) / ps.length));
};
const rosto = (s: Instante, op: OpcoesDaAcao, padrao?: OpcoesDaAcao['cara']) => { const q = op.cara ?? padrao; if (q && q !== 'normal') pinta(s, q); };
/** Tremor de quem faz força: pequeno, irregular e pelo relógio. */
const forcando = (s: Instante, n: number) => (seno(s.relogio * 47 + s.semente) * 0.6 + seno(s.relogio * 71) * 0.4) * n;
/** Respira por baixo de qualquer ação. */
const folego = (s: Instante, n = 1) => { s.p.amassa -= seno(s.relogio * 2.1 + s.semente) * 0.014 * n; };
/** Olha com a cabeça toda, sem perder o que a página mandou olhar. */
const olhaPara = (s: Instante, x: number, y: number) => { s.p.vira = s.solto ? x : s.olhar[0]; s.p.sobe = s.solto ? y : s.olhar[1]; };

/** Os instantes do salto em que ele sai do chão e em que cai: entre um e outro, a página o leva. */
export const SALTO = { sai: 0.24, cai: 0.76 };
/** Onde a página põe o mascote num salto: o quanto já foi, de 0 a 1, e a altura, de 0 a 1. */
export const trajeto = (k: number) => { const u = entre((k - SALTO.sai) / (SALTO.cai - SALTO.sai), 0, 1); return { x: u, y: 4 * u * (1 - u) }; };

/** Cada um anda do jeito da própria forma. O corpo fica preso ao chão enquanto toca nele, e a página avança por igual. */
const PASSO: Partial<Record<Quem, Cena>> = {
  mais(s, k, op) { // tomba de braço em braço, um quarto de volta por passo
    const { p } = s, l = ladoDe(op), u = c(k, [0, 0], [0.16, -0.07], [0.72, 1, 'i'], [0.84, 1.05, 'o'], [1, 1]);
    p.x = l * passadaDe('mais') * (u - k); p.amassa = c(k, [0, 0], [0.16, 0.05], [0.5, -0.05], [0.72, 0.02], [0.8, 0.13, 'o'], [1, 0]);
    todas(s, (_, i) => estica(s, i, 0.05 * dura(k, 0.2, 0.75)));
    p.giro = -l * u; // o corpo tomba por baixo do rosto, que só acompanha um pouco
    p.gira = -l * 0.22 * dura(k, 0.12, 0.86, 0.3); olhaPara(s, l * 0.4, 0.05);
  },
};

const comum = (s: Instante, k: number, op: OpcoesDaAcao) => { // pulinhos: agacha, sai, cai e absorve
  const { p } = s, l = ladoDe(op), v = op.pressa ?? 0.4, sai = 0.3 - v * 0.12, cai = 0.8, u = entre((k - sai) / (cai - sai), 0, 1), alto = 0.2 + v * 0.16;
  deFrente(s, l);
  p.y = 4 * u * (1 - u) * alto; p.x = l * passadaDe(s.quem) * (u - k);
  p.amassa = c(k, [0, 0.1], [sai * 0.6, 0.2], [sai, 0.02, 'i'], [sai + 0.12, -0.15, 'o'], [0.62, -0.03], [cai, -0.09], [cai + 0.06, 0.2, 'o'], [1, 0.1]);
  p.gira = -l * c(k, [0, 0.02], [sai, 0.12], [0.55, 0.06], [cai, -0.05], [1, 0.02]);
  p.curva = l * c(k, [0, 0.06], [sai, -0.12], [0.55, 0], [cai, 0.16], [1, 0.06]);
  bracos(s, c(k, [0, 0.1], [sai, -0.3], [0.6, 0.35], [cai + 0.05, 0.3], [1, 0.1]));
  olhaPara(s, l * 0.5, c(k, [0, -0.05], [0.5, 0.12], [cai, -0.12], [1, -0.05]));
};

export const ACOES: Record<Acao, Cena> = {
  andar(s, k, op) { (PASSO[s.quem] ?? comum)(s, k, op); rosto(s, op); },

  saltar(s, k, op) { // a página faz o caminho entre SALTO.sai e SALTO.cai
    const { p } = s, l = op.lado ?? 0, n = op.forca ?? 1, { sai, cai } = SALTO;
    if (l) deFrente(s, l < 0 ? -1 : 1);
    p.amassa = n * c(k, [0, 0], [sai * 0.7, 0.34], [sai, 0.06, 'i'], [sai + 0.06, -0.3, 'o'], [0.5, -0.07], [cai - 0.04, -0.2], [cai, -0.1], [cai + 0.06, 0.36, 'o'], [0.92, -0.08], [1, 0]);
    p.gira = -l * n * c(k, [0, 0], [sai * 0.7, -0.1], [sai + 0.05, 0.24, 'o'], [0.5, 0.04], [cai, -0.13], [0.9, 0.05], [1, 0]);
    p.curva = l * n * c(k, [0, 0], [sai * 0.7, 0.2], [sai + 0.05, -0.12], [cai, 0.12], [cai + 0.07, 0.22], [1, 0]);
    // os braços ficam para trás na subida e lá em cima na descida
    bracos(s, n * c(k, [0, 0], [sai * 0.7, -0.45], [sai + 0.08, -0.5], [0.52, 0.2], [cai, 0.6], [cai + 0.08, -0.25], [1, 0]));
    olhaPara(s, l * 0.45, c(k, [0, 0.1], [sai * 0.6, -0.2], [sai + 0.05, 0.5], [0.5, 0.1], [cai, -0.35], [1, 0.1]));
    if (!op.cara && k > sai && k < cai) arregala(s, 0.4);
    rosto(s, op);
  },

  pousar(s, k, op) {
    const { p } = s, n = op.forca ?? 1;
    p.amassa = n * c(k, [0, -0.14], [0.12, 0.4, 'o'], [0.36, -0.13], [0.58, 0.07], [0.78, -0.02], [1, 0]);
    bracos(s, n * c(k, [0, 0.55], [0.16, -0.35, 'o'], [0.42, 0.14], [0.7, -0.04], [1, 0]));
    p.fecha = c(k, [0, 1], [0.1, 0.1], [0.24, 0.1], [0.36, 1]); olhaPara(s, s.f.mira[0], c(k, [0, -0.3], [0.4, 0.1], [1, s.f.mira[1]]));
    folego(s); rosto(s, op);
  },

  empurrar(s, k, op) { // encosta, põe o peso, e o pé escorrega um pouco antes de firmar
    const { p } = s, l = ladoDe(op), n = op.forca ?? 1, f = c(k, [0, 0], [0.09, -0.35], [0.22, 1, 'o'], [0.36, 0.72], [0.45, 1.12, 'o'], [0.6, 0.76], [0.69, 1.25, 'o'], [0.88, 1.1], [1, 0]);
    deFrente(s, l);
    p.gira = -l * 0.32 * f * n; p.curva = -l * 0.3 * Math.max(0, f) * n; p.x = -l * 0.1 * Math.max(0, f);
    p.amassa = (f > 0 ? 0.1 : -0.12) * f * n + forcando(s, 0.012 * dura(k, 0.26, 0.9) * n) + dura(k, 0.18, 0.4) * 0.08;
    agarra(s, l, Math.max(0, f) * n);
    olhaPara(s, l * 0.75, -0.1 + forcando(s, 0.01));
    if (k > 0.2 && k < 0.92) aperto(s, 0.75 * n); else rosto(s, op);
  },

  puxar(s, k, op) { // agarra na frente e joga o peso para trás
    const { p } = s, l = ladoDe(op), n = op.forca ?? 1, f = c(k, [0, 0], [0.14, -0.3], [0.28, 1, 'o'], [0.4, 0.6], [0.5, 1.15, 'o'], [0.63, 0.7], [0.72, 1.3, 'o'], [0.88, 1.12], [1, 0]);
    deFrente(s, l);
    p.gira = l * 0.36 * f * n; p.curva = l * 0.26 * Math.max(0, f) * n; p.x = l * 0.06 * Math.max(0, f);
    p.amassa = 0.12 * Math.max(0, f) * n + forcando(s, 0.013 * dura(k, 0.34, 0.92) * n);
    agarra(s, l, c(k, [0, 0], [0.16, 1.1], [0.88, 1.35], [1, 0]) * n);
    olhaPara(s, l * c(k, [0, 0.5], [0.16, 0.8], [0.4, 0.5], [1, 0.4]), c(k, [0, 0], [0.34, 0.28], [1, 0.05]));
    if (k > 0.3 && k < 0.94) aperto(s, 0.8 * n); else rosto(s, op);
  },

  carregar(s, k, op) { // o peso achata o alto, e ele balança embaixo dele: `k` é um balanço inteiro
    const { p } = s, n = op.peso ?? 0.5, a = k * 2 * PI;
    p.chapa = 0.3 + n * 0.45; p.amassa = 0.03 + n * 0.08 + cosseno(a * 2) * 0.03; p.gira = seno(a) * 0.05 * (0.5 + n); p.x = -seno(a) * 0.04; p.murcha = n * 0.15;
    bracos(s, 0.5 + n * 0.12 + forcando(s, 0.01 * n));
    olhaPara(s, s.f.mira[0], 0.5); folego(s, 0.6); if (n > 0.7) aperto(s, 0.5); rosto(s, op);
  },
  pegar(s, k, op) {
    ACOES.carregar(s, 0, op);
    const { p } = s, n = op.peso ?? 0.5, q = c(k, [0, 0], [0.3, 0], [0.5, 1.25, 'o'], [0.72, 0.9], [1, 1]);
    p.chapa *= Math.max(0, q); p.amassa = p.amassa * q + c(k, [0, 0], [0.28, -0.16], [0.42, 0.06 + n * 0.1, 'o'], [0.75, 0]); p.sobe = c(k, [0, 0.2], [0.2, 0.75], [1, 0.5]); p.murcha *= Math.max(0, q);
    todas(s, (w) => { const v = c(k, [0, 0], [0.26, 1.3], [0.5, 0.8], [1, 1]); w.a *= v; w.x *= v; w.y *= v; });
  },
  largar(s, k, op) {
    ACOES.carregar(s, 0, op);
    const { p } = s, q = c(k, [0, 1], [0.22, 1.3], [0.36, 0, 'o'], [1, 0]);
    p.chapa *= q; p.amassa = p.amassa * q + c(k, [0, 0], [0.22, 0.12], [0.42, -0.24, 'o'], [0.68, 0.07], [1, 0]); p.sobe = c(k, [0, 0.5], [0.4, 0.7], [1, 0.12]); p.murcha *= q; p.y = 0;
    todas(s, (w) => { const v = c(k, [0, 1], [0.22, 0.6], [0.4, 1.7, 'o'], [0.8, -0.1], [1, 0]); w.a *= v; w.x *= v; w.y *= v; });
    if (k > 0.45) rosto(s, op, 'feliz');
  },

  sentar(s, k, op) { // dá um pulinho para se ajeitar, assenta e relaxa
    const { p } = s, l = op.lado ?? (Math.sign(s.f.mira[0]) || 1);
    p.y = c(k, [0, 0], [0.1, 0], [0.24, 0.16, 'o'], [0.38, 0, 'i'], [1, 0]);
    p.amassa = c(k, [0, 0], [0.1, 0.18], [0.2, -0.14], [0.38, -0.04], [0.46, 0.3, 'o'], [0.62, 0.08], [0.78, 0.15], [1, 0.13]); p.murcha = c(k, [0, 0], [0.38, 0], [0.55, 0.36], [1, 0.3]);
    p.gira = -l * c(k, [0, 0], [0.45, 0], [0.64, 0.09], [0.82, -0.05], [1, -0.02]) + (k > 0.9 ? seno(s.relogio * 1.3) * 0.02 : 0);
    bracos(s, c(k, [0, 0], [0.24, 0.4], [0.48, -0.4], [1, -0.26]));
    olhaPara(s, l * 0.35, c(k, [0, -0.3], [0.4, -0.2], [0.7, 0.1], [1, 0.12])); folego(s, 1.4);
    rosto(s, op, k > 0.6 ? 'calmo' : undefined);
  },

  levar(s, k, op) { // o tranco vem de `lado`: o corpo vai, a cabeça fica, e depois troca
    const { p } = s, l = ladoDe(op), n = op.forca ?? 1;
    p.x = -l * n * c(k, [0, 0], [0.12, 0.14, 'o'], [0.45, 0.05], [0.8, 0]); p.gira = l * n * c(k, [0, 0], [0.12, 0.2, 'o'], [0.34, -0.11], [0.56, 0.05], [0.8, -0.015], [1, 0]);
    p.curva = l * n * c(k, [0, 0], [0.1, 0.3, 'o'], [0.32, -0.2], [0.55, 0.08], [0.85, 0]); p.amassa = n * c(k, [0, 0], [0.12, 0.12, 'o'], [0.36, -0.06], [0.7, 0]);
    bracos(s, n * c(k, [0, 0], [0.14, 0.5, 'o'], [0.4, -0.1], [0.8, 0]));
    p.fecha = c(k, [0, 1], [0.05, 0.1], [0.2, 0.1], [0.3, 1]); olhaPara(s, l * c(k, [0, 0], [0.35, 0], [0.5, 0.7], [1, 0.5]), 0.08);
    if (k > 0.3 && k < 0.75) desigual(s, l > 0 ? 1 : 0, 0.8); rosto(s, op);
  },

  cansar(s, k, op) { // solta o ar e murcha; fica assim, ofegante, até a próxima ação
    const { p } = s, l = op.lado ?? 1, ar = vai(k, 0.45, 0.75), f = seno(s.relogio * 5.2);
    p.amassa = c(k, [0, 0], [0.16, -0.16], [0.4, 0.24, 'o'], [0.55, 0.13], [0.75, 0.19], [1, 0.17]) - f * 0.035 * ar; p.murcha = c(k, [0, 0], [0.16, -0.15], [0.45, 0.62], [1, 0.55]);
    p.curva = l * c(k, [0, 0], [0.16, -0.08], [0.5, 0.34], [1, 0.28]); p.gira = -l * c(k, [0, 0], [0.45, 0.06], [1, 0.05]);
    bracos(s, c(k, [0, 0], [0.16, 0.25], [0.42, -0.62, 'o'], [0.6, -0.45], [1, -0.5]) + f * 0.05 * ar);
    p.vira = l * c(k, [0, 0.1], [0.4, 0.3], [0.7, -0.1], [1, -0.15]); p.sobe = c(k, [0, 0.1], [0.16, 0.45], [0.42, -0.4], [1, -0.3]);
    rosto(s, op, k > 0.38 ? 'sono' : undefined);
  },

  virar(s, k, op) { // os olhos vão primeiro, o corpo abaixa e vira
    const { p } = s, l = ladoDe(op), f = FRENTE[s.quem], u = c(k, [0, 0], [0.2, 0], [0.7, 1], [1, 1]);
    if (f) p.rumo = f === l ? 1 - u : u;
    p.vira = l * c(k, [0, -0.55], [0.35, 0.5], [0.6, 0.8], [1, 0.6]); p.sobe = c(k, [0, 0.1], [0.3, -0.18], [0.7, 0.14], [1, 0.1]);
    p.amassa = c(k, [0, 0], [0.28, 0.16], [0.6, -0.1], [0.82, 0.05], [1, 0]); p.gira = -l * c(k, [0, 0], [0.25, -0.07], [0.65, 0.12], [1, 0.03]); p.y = c(k, [0, 0], [0.3, 0], [0.5, 0.07], [0.7, 0]);
    bracos(s, l * c(k, [0, 0], [0.4, -0.2], [0.75, 0.2], [1, 0]), -l * c(k, [0, 0], [0.4, -0.2], [0.75, 0.2], [1, 0])); folego(s); rosto(s, op);
  },

  juntar(s, k, op) { // abre os braços, agarra dos dois lados, puxa até encostar, e os dois o jogam de volta
    const { p } = s, n = op.forca ?? 1, abre = c(k, [0, 0], [0.12, -0.5], [0.26, 1, 'b'], [0.34, 0.95], [0.6, -0.55, 'i'], [0.64, 1.35, 'o'], [0.8, 0.35], [0.9, 0.05], [1, 0]);
    const [d, e] = s.quem === 'astro' ? [1, 4] : [1, 3];
    if (s.quem === 'mais' || s.quem === 'astro') { estica(s, d, 0.36 * abre * n); estica(s, e, 0.36 * abre * n); estica(s, 0, -0.1 * abre); }
    const forca = dura(k, 0.33, 0.6, 0.08), bate = k > 0.6;
    p.amassa = c(k, [0, 0], [0.12, 0.12], [0.26, 0.04], [0.34, 0.1], [0.6, -0.16], [0.64, 0.42, 'o'], [0.78, -0.14], [0.9, 0.05], [1, 0]) * n + forcando(s, 0.016 * forca);
    p.y = c(k, [0, 0], [0.62, 0], [0.72, 0.18, 'o'], [0.82, 0, 'i'], [1, 0]) * n;
    p.gira = forcando(s, 0.02 * forca) + (bate ? c(k, [0.6, 0], [0.7, 0.22], [0.82, -0.12], [0.92, 0.04], [1, 0]) * n : 0);
    bracos(s, c(k, [0, 0], [0.12, -0.2], [0.3, 0.05], [0.6, 0.12], [0.66, 0.7, 'o'], [0.82, -0.2], [1, 0]) * n);
    p.vira = bate ? c(k, [0.6, 0], [0.7, -0.4], [0.84, 0.4], [1, 0.1]) : c(k, [0, 0], [0.13, -0.5], [0.2, -0.5], [0.27, 0.5], [0.33, 0.5], [0.4, 0]); p.sobe = c(k, [0, 0], [0.4, -0.05], [0.6, 0], [0.7, 0.3], [1, 0]);
    if (k > 0.36 && k < 0.61) aperto(s, 1); else if (bate && k < 0.86) arregala(s, 1); else rosto(s, op);
  },
};
/** Os dois olhos espremidos, de quem faz força. */
function aperto(s: Instante, n: number) {
  s.cara = 'força';
  s.os.forEach((o, i) => { const l = i ? 1 : -1; Object.assign(o, s.f.olhos[i], { x: l * 0.32, y: 0.02, c: 0.24, g: 0.2 - 0.03 * n, k: 0, a: l * 30, baixo: 0, cima: 0 }); });
}

