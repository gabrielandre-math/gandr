// A saída que o programa escreve aos poucos e que é ela mesma o resultado: um
// desenho feito de sinais, uma tabela com as colunas alinhadas, uma linha
// escrita em pedaços. Ela fica na cena enquanto cresce, e não só no fim.
import type { Estado } from './acontecimentos';
import { novo, saidaNoEspaco } from './arranjo';
import type { Bloco } from './planta';
import type { Passo } from './rastro';

export interface SaidaViva {
  linhas: number;
  letras: number;
  /** Cabe toda: no fim ela já está na cena. */
  inteira: boolean;
  /** O passo da primeira linha escrita: antes dela não há lugar guardado. */
  desde: number;
}
/** Vezes que a mesma linha de código tem de escrever para a saída ser uma coisa só. */
const VEZES = 3;
const TAM = 26;
const SALTO = TAM * 1.43;
/** Espaços que alinham colunas, ou só sinais: a linha sozinha não diz nada, só junto com as outras. */
const deFigura = (l: string) => /^\s|\s{2,}|\t/.test(l) || (l.trim() !== '' && !/[\p{L}\d]/u.test(l));

export function acharSaidaViva(passos: Passo[], estreita: boolean): SaidaViva | null {
  const deCada = new Map<string, { vezes: number; figura: number; pedacos: number }>();
  for (let i = 1; i < passos.length; i++) {
    const [a, b] = [passos[i - 1], passos[i]];
    if (b.saida.length <= a.saida.length) continue;
    const veio = b.saida.slice(a.saida.length);
    const chave = `${a.arquivo}:${a.linha}`;
    const x = deCada.get(chave) ?? { vezes: 0, figura: 0, pedacos: 0 };
    deCada.set(chave, x);
    x.vezes++;
    if (!veio.endsWith('\n')) x.pedacos++;
    else if (deFigura(veio.slice(0, -1))) x.figura++;
  }
  if (![...deCada.values()].some((x) => x.vezes >= VEZES && (x.pedacos >= VEZES || x.figura * 2 >= x.vezes))) return null;
  const linhas = passos[passos.length - 1].saida.trimEnd().split('\n');
  const letras = Math.max(...linhas.map((l) => l.replace(/\t/g, '        ').length));
  // um desenho estreito e comprido, feito só de sinais, só se entende inteiro
  const soSinais = linhas.every((l) => !/[\p{L}\d]/u.test(l)) && letras <= 24;
  const [maisLinhas, maisLetras] = estreita ? [soSinais ? 18 : 9, 34] : [soSinais ? 18 : 10, 56];
  const desde = passos[Math.max(0, passos.findIndex((p) => p.saida.length > 0) - 1)].passo;
  return { linhas: Math.min(maisLinhas, linhas.length), letras: Math.min(maisLetras, Math.max(12, letras)), inteira: linhas.length <= maisLinhas && letras <= maisLetras, desde };
}

export const lugarDaSaida = (s: SaidaViva) => ({ w: s.letras * TAM * 0.6 + 12, h: 40 + s.linhas * SALTO });
export function blocoDaSaida(s: SaidaViva, e: Pick<Estado, 'saida' | 'fim'>): Bloco {
  const { w, h } = lugarDaSaida(s);
  return {
    w,
    h,
    letra: TAM / 30,
    por(m, x, y) {
      const dela = saidaNoEspaco(e.saida, w, s.linhas * SALTO + 1, TAM);
      if (!dela.linhas.length) return;
      m.set('saida', novo({ forma: 'texto', x: x - w / 2, y: y - h / 2 + 12, anc: 'e', texto: dela.titulo.startsWith('a saída') && !e.fim ? 'a saída até agora' : dela.titulo, tam: 20, mono: false, apagado: 0.45 }));
      dela.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: x - w / 2, y: y - h / 2 + 40 + (i + 0.5) * dela.salto, anc: 'e', texto: l, tam: dela.tam, peso: 500 })));
    },
  };
}
