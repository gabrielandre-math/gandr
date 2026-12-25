// O modo imersivo em qualquer página, fora do editor. A montagem faz deste
// arquivo o dist/imersivo.js; web/imersivo/LEIA-ME.md mostra como usar.
import './palco.css';
import { Palco } from './palco';
import { fonteDe, type Fonte } from './gravar';

export interface OpcoesDaPagina {
  nome?: string;
  tema?: 'claro' | 'escuro';
  /** O que o programa lê com `leia()`, uma resposta por linha. */
  entrada?: string;
  /** Quantos passos gravar, no máximo. Sem dizer, o programa roda até acabar, mesmo que não acabe nunca. */
  limite?: number;
  /** A pasta com o trabalhador.js e o gandr.wasm (sem dizer: a mesma do imersivo.js). */
  base?: string;
  /** Por cima da página inteira, com botão de sair, e não dentro do elemento. */
  telaCheia?: boolean;
  /** Em tela cheia: a pessoa saiu. */
  aoSair?: () => void;
}
/** O que o gravar.mjs escreve: a execução pronta, sem precisar do gandr.wasm. */
export interface Gravacao {
  codigo: string;
  total: number;
  saida: string;
  erro?: { linha: number; mensagem: string } | null;
  truncado?: boolean;
  pedidos: Record<string, unknown>;
}

const nucleos = new Map<string, Promise<(op: string, ...args: unknown[]) => Promise<any>>>();
/** O Gandr rodando fora da página. O mesmo serve para todos os programas. */
function nucleo(base: string) {
  let n = nucleos.get(base);
  if (n) return n;
  n = new Promise((pronto, falhou) => {
    const w = new Worker(base + 'trabalhador.js');
    const esperam = new Map<number, [(x: any) => void, (e: Error) => void]>();
    let ultimo = 0;
    const cair = (motivo: string) => {
      nucleos.delete(base);
      w.terminate();
      const e = new Error(motivo);
      falhou(e);
      for (const [, erro] of esperam.values()) erro(e);
    };
    w.onerror = () => cair('não foi possível carregar o Gandr');
    w.onmessage = ({ data: m }) => {
      if (m.tipo === 'falhou') cair(m.erro);
      else if (m.tipo === 'pronto')
        pronto((op, ...args) => new Promise((ok, erro) => {
          esperam.set(++ultimo, [ok, erro]);
          w.postMessage({ id: ultimo, op, args });
        }));
      else if (esperam.has(m.id)) {
        const [ok, erro] = esperam.get(m.id)!;
        esperam.delete(m.id);
        if (m.ok) ok(m.resultado);
        else erro(new Error(m.erro));
      }
    };
    w.postMessage({ tipo: 'iniciar' });
  });
  nucleos.set(base, n);
  return n;
}

const abrir = (onde: HTMLElement, fonte: Fonte, o: OpcoesDaPagina) =>
  new Palco(o.telaCheia ? document.body : onde, o.nome || 'Assistir ao algoritmo', fonte, { tema: o.tema || 'claro', embutido: !o.telaCheia, aoSair: o.aoSair });

/** Roda o código e mostra ele acontecendo dentro de `onde`. Um erro no código chega como exceção, com a linha. */
export async function assistir(onde: HTMLElement, codigo: string, o: OpcoesDaPagina = {}): Promise<Palco> {
  const chamar = await nucleo(new URL(o.base || '.', o.base ? document.baseURI : import.meta.url).href);
  const semente = Math.floor(Math.random() * 2 ** 52);
  const gravar = (entrada: string) => chamar('viagemGravar', { principal: 'principal.gandr', arquivos: { 'principal.gandr': codigo } }, entrada, o.limite || 0, semente);
  const r = await gravar(o.entrada || '');
  if (!r.compilou) {
    const d = (r.diagnosticos || []).find((x: any) => x.severidade === 'erro');
    throw new Error(d ? `Linha ${d.linha}: ${d.mensagem}` : 'O programa tem erros.');
  }
  if (!r.total) throw new Error('O programa não tem nenhuma linha para executar.');
  const fonte = (g: any, entrada: string): Fonte =>
    fonteDe((de, quantos) => chamar('viagemCenas', de, quantos), g, codigo, undefined, async (linha) => {
      const mais = `${entrada && !entrada.endsWith('\n') ? `${entrada}\n` : entrada}${linha}\n`;
      return fonte(await gravar(mais), mais);
    });
  return abrir(onde, fonte(r, o.entrada || ''), o);
}

/** Guarda a execução inteira, para a página mostrar sem o Gandr. `chamar` é o núcleo que já gravou o programa. */
export async function guardar(chamar: (de: number, quantos: number) => any, g: Omit<Gravacao, 'codigo' | 'pedidos'>, codigo: string): Promise<Gravacao> {
  const pedidos: Record<string, unknown> = {};
  const fonte = fonteDe((de, quantos) => {
    const j = chamar(de, quantos);
    pedidos[de] = JSON.parse(JSON.stringify(j));
    return j;
  }, g, codigo);
  for (let t = await fonte.pedir(0); !t.acaba; ) t = await fonte.pedir(t.ate);
  return { codigo, total: g.total, saida: g.saida, erro: g.erro, truncado: g.truncado, pedidos };
}

/** Mostra uma execução já gravada, sem baixar o Gandr. */
export const assistirGravacao = (onde: HTMLElement, g: Gravacao, o: OpcoesDaPagina = {}): Palco => abrir(onde, fonteDe((de) => JSON.parse(JSON.stringify(g.pedidos[de])), g, g.codigo), o);

export { cenaDaGravacao } from './rolagem';
