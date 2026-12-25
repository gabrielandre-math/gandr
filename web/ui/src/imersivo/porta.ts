// O que a cena mostra para quem explica a execução, sem ela saber quem é.
import type { Acontecimento } from './acontecimentos';
import type { Trecho } from './gravar';
import type { Passo } from './rastro';

export interface CenaAberta {
  raiz: HTMLElement;
  trecho(): Trecho | null;
  /** A lista muda de identidade quando a cena troca de trecho. */
  acontecimentos(): Acontecimento[];
  passos(): Passo[];
  /** O acontecimento que está na tela, ou -1 antes de a cena abrir. */
  agora(): number;
  tocando(): boolean;
  pausar(): void;
  andar(lado: 1 | -1): void;
  /** As perguntas da cena que o aluno já respondeu, e quantas ele acertou. */
  respostas(): { certas: number; total: number };
  /** Leva a cena até um acontecimento e para nele. */
  irPara(i: number): void;
  /** O lugar da cena mudou de tamanho. */
  medir(): void;
}
