// O tamanho e o lugar da linha do código e da frase. O Assistir desenha as duas
// no canvas e a página da landing escreve as duas em HTML: as contas são as mesmas.
import type { Tela } from './cena';

const entre = (a: number, x: number, b: number) => Math.max(a, Math.min(b, x));

export interface Letras {
  /** A margem dos dois lados. */
  lado: number;
  codigo: number;
  frase: number;
  /** De uma linha da frase até a outra, em vezes o tamanho da letra. */
  salto: number;
  peso: number;
  /** A altura da linha do código com duas linhas de frase. */
  altura: number;
}

export const PESO_DA_FRASE = 520;
/** O aperto entre as letras da frase, em vezes o tamanho dela. */
export const APERTO = -0.02;

/** Quanto aumentar a cena para ela encher o lugar que tem: `alto` é a altura livre, entre as margens. */
export const aumentoDaCena = (w: number, alto: number) => (w < 700 ? 1 : entre(0.8, Math.min(w / 600, alto / 470), 2.2));

export function letrasDaCena(w: number, h: number): Letras {
  const estreita = w < 700;
  const baixa = h < 560;
  const codigo = entre(14, w * 0.012, 19);
  const frase = estreita ? entre(20, w * 0.054, 30) : baixa ? 21 : entre(21, w * 0.0215, 35);
  const salto = 1.2;
  return { lado: entre(20, w * 0.06, 104), codigo, frase, salto, peso: PESO_DA_FRASE, altura: codigo * 1.5 + frase * (0.4 + 2 * salto) };
}

/** A tela cheia: a barra de cima, a cena, a linha com a frase e os controles. As medidas da cena vêm divididas pelo aumento. */
export function telaDoPalco(w: number, h: number, { trechos = 0, trilha = 0 } = {}): Tela {
  const estreita = w < 700;
  const baixa = h < 560;
  const controles = (estreita ? 128 : baixa ? 64 : 84) + trechos;
  const base = Math.round(controles + 14 + letrasDaCena(w, h).altura);
  const topo = estreita ? 56 : baixa ? 48 : 64;
  const z = aumentoDaCena(w, h - topo - base);
  return { w: w / z, h: h / z, topo: topo / z + trilha, base: base / z, controles: controles / z, aumento: z };
}
