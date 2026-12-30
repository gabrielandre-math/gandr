// A atuação de cada um dos mascotes.
import type { Quem } from '../formas';
import { ASTRO } from './astro';
import { BALAO } from './balao';
import { BROTO } from './broto';
import { COMUNS, type Atos } from './comum';
import { DEGRAU } from './degrau';
import { GOMO } from './gomo';
import { MAIS } from './mais';
import { PASTA } from './pasta';
import { PILHA } from './pilha';
import { SETA } from './seta';
import { ZERO } from './zero';

export { COMUNS };
export const ATOS: Partial<Record<Quem, Atos>> = { broto: BROTO, balao: BALAO, astro: ASTRO, seta: SETA, zero: ZERO, pilha: PILHA, mais: MAIS, degrau: DEGRAU, gomo: GOMO, pasta: PASTA };
