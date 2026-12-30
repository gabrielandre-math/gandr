// Os mascotes fora do editor: esta montagem (mascotes.js) põe `Mascotes` na
// página, sem depender de mais nada.
import { fichaDe, porForma, QUEM, type Ficha, type Quem } from './formas';
import { ACOES, SALTO, trajeto, type Acao, type OpcoesDaAcao } from './acoes';
import { empurra, jogaBolinha, seBatem, seCumprimentam, seOlham } from './dupla';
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
    acao(nome: Acao | null, k = 0, op: OpcoesDaAcao = {}) { m.acao(nome, k, op); return eu; },
    fazer: (nome: Acao, segundos?: number, op?: OpcoesDaAcao) => m.fazer(nome, segundos, op),
    ir: (x: number, y?: number, op?: Parameters<Mascote['ir']>[2]) => m.ir(x, y, op),
    entrar: (op?: OpcoesDaAcao) => m.entrar(op),
    sair: (op?: OpcoesDaAcao) => m.sair(op),
    espiar: (op?: OpcoesDaAcao) => m.espiar(op),
    forma(de: string, para: string, k: number) { m.forma(de as Quem, para as Quem, k); return eu; },
    cor(hex?: string) { m.cor(hex); return eu; },
    encosta(outro: { m: Mascote } | null) { m.encosta(outro && outro.m); return eu; },
    apoios: () => m.apoios(),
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

type Par = { m: Mascote };
/** Cenas de dois. Cada uma avisa quando termina. */
const dupla = {
  olhar: (a: Par, b: Par) => seOlham(a.m, b.m),
  cumprimentar: (a: Par, b: Par) => seCumprimentam(a.m, b.m),
  empurrar: (a: Par, b: Par, px?: number) => empurra(a.m, b.m, px),
  jogar: (a: Par, b: Par, vezes?: number) => jogaBolinha(a.m, b.m, vezes),
  bater: (a: Par, b: Par) => seBatem(a.m, b.m),
};

(globalThis as unknown as { Mascotes: unknown }).Mascotes = { criar, foto: rostoDe, FICHAS, TURMA, ESTADOS: EXPRESSOES, ACOES: Object.keys(ACOES), SALTO, trajeto, dupla, parar: reduzirMascotes };
