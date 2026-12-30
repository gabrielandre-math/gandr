// As partes soltas de cada mascote: o rabinho, os braços, os discos, a aba.
// Cada uma tem a mola dela. Quando o corpo anda, ela fica para trás; quando ele
// para, ela passa um pouco e assenta.
import { fichaDe, PONTOS, type Ficha, type Ponto, type Quem } from './formas';

const suave = (x: number, a: number, b: number) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const TAU = Math.PI * 2;

export interface Parte {
  /** Quanto um ponto do contorno pertence a ela, de 0 a 1. */
  peso: (x: number, y: number, f: Ficha) => number;
  /** Onde ela é presa. */
  em: Ponto;
  /** Força e freio da mola: baixa e solta balança, alta e presa mal se mexe. */
  mola: [number, number];
  /** Quanto sente o corpo: ao girar, ao ir para o lado e ao subir. */
  sente: [number, number, number];
  /** Até onde ela dobra para cada lado antes de encostar no corpo. */
  limite?: [number, number];
}
const parte = (peso: Parte['peso'], em: Ponto, mola: [number, number], sente: Parte['sente'], limite?: Parte['limite']): Parte => ({ peso, em, mola, sente, limite });
/** O ângulo com que a parte aparece: perto do limite ela dobra cada vez menos. */
export const dobra = (p: Parte, a: number) => { const l = p.limite?.[a < 0 ? 0 : 1] ?? 0.75; return l > 5 ? a : l * Math.tanh(a / l); };
/** Um braço que sai do meio, na direção `a`. */
const braco = (a: number, abre: number, mola: [number, number], limite?: Parte['limite']): Parte => {
  const cx = Math.cos(a), cy = Math.sin(a);
  return parte((x, y) => {
    const r = Math.hypot(x, y) || 1;
    return suave((x * cx + y * cy) / r, Math.cos(abre), Math.cos(abre * 0.35)) * suave(r, 0.3, 0.85);
  }, [cx * 0.22, cy * 0.22], mola, [0.5, 0.3 * Math.abs(cy), 0.22], limite);
};

export const PARTES: Record<Quem, Parte[]> = {
  broto: [
    parte((x, y) => suave(-y, 0.08, 1) * suave(-x, -0.5, 0.55), [0.1, -0.35], [230, 8], [0.9, 0.8, 0.5], [0.34, 1]), // o rabinho
    parte((_, y) => suave(y, -0.1, 1), [0, -0.1], [170, 11], [0.3, 0.25, 0.15]), // o alto da cabeça
  ],
  balao: [
    parte((_, y) => suave(-y, 0.5, 1), [-0.4, -0.5], [95, 5.5], [0.8, 0.9, 0.3]), // a ponta
    parte((x) => suave(-x, 0, 1), [0, 0], [130, 9], [0.1, 0.18, 0.05]), // a bochecha esquerda
    parte((x) => suave(x, 0, 1), [0, 0], [115, 8], [0.1, 0.18, 0.05]), // a direita
  ],
  astro: [0, 1, 2, 3, 4].map((i) => braco(Math.PI / 2 - (i * TAU) / 5, 0.66, [150 + i * 23, 8 + (i % 3) * 1.4], [0.38, 0.38])),
  seta: [
    parte((x, y) => suave(-x + y, 0.5, 1.9), [-0.35, 0.4], [260, 11], [0.3, 0.3, 0.2]), // a ponta
    parte((x, y) => suave(x - y * 0.2, 0.25, 1.1), [0.2, 0.1], [170, 8], [0.45, 0.3, 0.32]), // a asa do lado
    parte((x, y) => suave(-y - x * 0.1, 0.3, 1.05), [-0.2, -0.3], [150, 8], [0.45, 0.4, 0.3]), // a de baixo
  ],
  zero: [
    parte((_, y) => suave(y, -0.4, 1.05), [0, -0.5], [100, 7], [0.35, 0.42, 0.1]), // de cima
    parte((_, y) => suave(-y, -0.2, 1), [0, 0.1], [150, 9], [0.12, 0.2, 0.1]), // de baixo
  ],
  pilha: [
    parte((_, y) => suave(-y, 0.262, 0.3), [0, -0.6], [240, 13], [0.06, 0.12, 0.05]),
    parte((_, y) => (y > 0 ? 1 - suave(y, 0.305, 0.335) : 1 - suave(-y, 0.262, 0.3)), [0, 0], [150, 9.5], [0.12, 0.3, 0.12]),
    parte((_, y) => suave(y, 0.305, 0.335), [0, 0.6], [95, 7], [0.25, 0.5, 0.26], [9, 9]), // o de cima pode dar voltas
  ],
  mais: [0, 1, 2, 3].map((i) => braco(Math.PI / 2 - (i * TAU) / 4, 0.8, [170 + i * 31, 9 + (i % 2) * 2])),
  degrau: [
    parte((x, y) => suave(y - x, 0, 0.75), [-0.3, 0.38], [130, 8.5], [0.2, 0.26, 0.3]), // o bloco de cima
    parte((x, y) => suave(x - y, 0, 0.75), [0.3, -0.38], [200, 11], [0.14, 0.16, 0.12]), // o de baixo
  ],
  gomo: [
    parte((_, y, f) => suave(y, f.chao, f.alto + 0.25) ** 1.2, [0, -0.5], [115, 4.2], [0.5, 0.62, 0.3]), // a gelatina
    parte((_, y, f) => Math.sin(Math.PI * Math.min(1, Math.max(0, (y - f.chao) / (f.alto - f.chao)))), [0, 0], [260, 6], [0.2, -0.3, 0.1]), // a barriga, no contrapé
  ],
  pasta: [
    parte((x, y) => suave(y, 0.42, 0.78) * suave(-x, -0.08, 0.3), [-0.95, 0.42], [210, 8], [0.4, 0.3, 0.12], [0.09, 0.26]), // a aba, que nunca baixa até a tampa
    parte((_, y, f) => suave(y, f.chao, f.alto), [0, -0.7], [170, 10], [0.22, 0.26, 0.12]), // a tampa
  ],
};

/** O peso de cada ponto em cada parte, e por último o do meio do rosto. */
const pesos = new Map<Quem, Float32Array[]>();
export function pesosDe(q: Quem): Float32Array[] {
  let w = pesos.get(q);
  if (!w) {
    const f = fichaDe(q);
    w = (PARTES[q] ?? []).map((p) => {
      const l = new Float32Array(PONTOS + 1);
      f.pontos.forEach(([x, y], i) => { l[i] = p.peso(x, y, f); });
      l[PONTOS] = p.peso(f.bola[0], f.bola[1], f);
      return l;
    });
    pesos.set(q, w);
  }
  return w;
}
