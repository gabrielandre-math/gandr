// Os mascotes fora do editor: esta montagem (mascotes.js) põe `Mascotes` na
// página, sem depender de mais nada.
import { fichaDe, porForma, QUEM, type Ficha, type Quem } from './formas';
import { ehGesto, EXPRESSOES, type Expressao } from './jeitos';
import { Mascote, reduzirMascotes, rostoDe, type Opcoes } from './motor';
import { TURMA } from './turma';

/** Um mascote num canvas. `estado` aceita qualquer expressão: as de um momento só (comemora, surpreso...) voltam sozinhas. */
function criar(canvas: HTMLCanvasElement, { estado, ...op }: Partial<Opcoes> & { estado?: Expressao } = {}) {
  const m = new Mascote(canvas, { quem: 'broto', ...op });
  const eu = {
    canvas, m,
    estado(e: Expressao) { if (ehGesto(e)) m.gesto(e); else m.humor(e); return eu; },
    olhar(x?: number, y?: number) { m.olhar(x, y); return eu; },
    olharPara(r: { left: number; top: number; width: number; height: number }) { m.olharPara(r); return eu; },
    trocar(q: string) { m.trocar(q as Quem); return eu; },
    falar(a: number, forte = false) { m.falar(a, forte); return eu; },
    toque() { m.toque(); return eu; },
    destruir: () => m.destruir(),
    get quem() { return m.quem; },
    get folga() { return m.op.folga ?? 1.24; },
    set folga(v: number) { m.op.folga = v; m.sujo = true; },
  };
  return estado ? eu.estado(estado) : eu;
}

/** As fichas prontas. Pôr uma nova aqui (240 pontos no contorno) deixa `trocar` ir para ela. */
const FICHAS = new Proxy({} as Record<string, Ficha>, {
  get: (_, q) => (typeof q === 'string' ? fichaDe(q as Quem) : undefined),
  set: (_, q, f) => (porForma(String(q), f as Ficha), true),
  has: (_, q) => QUEM.includes(q as Quem),
  ownKeys: () => QUEM,
  getOwnPropertyDescriptor: (_, q) => (QUEM.includes(q as Quem) ? { enumerable: true, configurable: true, value: fichaDe(q as Quem) } : undefined),
});

(globalThis as unknown as { Mascotes: unknown }).Mascotes = { criar, foto: rostoDe, FICHAS, TURMA, ESTADOS: EXPRESSOES, parar: reduzirMascotes };
