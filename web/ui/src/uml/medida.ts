// As mesmas medidas do núcleo (crates/gandr_diagramas/src/uml/medida.rs e
// svg.rs::largura_texto): um diagrama gerado e um desenhado aqui têm caixas
// do mesmo tamanho.
import type { Linha } from './modelo';

export const TAMANHO = 13;
export const ALTURA_LINHA = 18;
export const CABECA_VIDA = 40;
const FOLGA_H = 14;

const MAIUSCULA = /\p{Lu}/u;

/** Largura aproximada de um texto em Onest. */
export function larguraTexto(s: string, tamanho: number): number {
  let w = 0;
  for (const c of s) {
    if ("ilj.,:;'!| ".includes(c)) w += 0.32;
    else if ('ftr()[]-'.includes(c)) w += 0.42;
    else if ('mwMW'.includes(c)) w += 0.85;
    else if (MAIUSCULA.test(c)) w += 0.68;
    else w += 0.57;
  }
  return w * tamanho;
}

export const alturaCabeca = (estereotipo: boolean) => (estereotipo ? 48 : 34);

const LETRAS = 52;

/** O membro como sai no desenho (membro_curto do núcleo): um comprido perde o fim dos parâmetros,
 *  e não o nome nem o tipo devolvido. O texto inteiro fica na dica e no inspetor. */
export function membroCurto(t: string): string {
  const c = [...t];
  if (c.length <= LETRAS) return t;
  const fim = c.lastIndexOf(')');
  const cauda = fim >= 0 && c.length - fim < LETRAS / 2 ? c.slice(fim).join('') : '';
  const cabe = LETRAS - 1 - [...cauda].length;
  return `${c.slice(0, cabe).join('').trimEnd()}…${cauda}`;
}

export function larguraCaixa(nome: string, estereotipo: string | null | undefined, secoes: Linha[][]): number {
  let w = larguraTexto(nome, TAMANHO) + 8;
  if (estereotipo) w = Math.max(w, larguraTexto(`«${estereotipo}»`, 11));
  for (const s of secoes) for (const l of s) w = Math.max(w, larguraTexto(membroCurto(l.texto), TAMANHO));
  return Math.ceil(Math.max(w + 2 * FOLGA_H, 96));
}

export function alturaCaixa(estereotipo: boolean, secoes: Linha[][]): number {
  let h = alturaCabeca(estereotipo);
  for (const s of secoes) h += s.length ? 10 + s.length * ALTURA_LINHA : 12;
  return h;
}
