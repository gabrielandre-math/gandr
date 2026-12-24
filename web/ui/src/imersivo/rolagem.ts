// A mesma cena num canvas da página, sem botões: quem manda no tempo é a
// página, por exemplo com a rolagem. Só mostra execuções já gravadas.
import { acontecimentos, type Acontecimento } from './acontecimentos';
import { arranjar, type Arranjo } from './arranjo';
import { instanteDaPergunta, quadro, TEMAS, vistaDe, type Tela, type Tema } from './cena';
import { fonteDe } from './gravar';
import { aumentoDaCena } from './letras';
import type { Gravacao } from './pagina';
import { esperarLetras, medidor, pintar } from './pintor';
import { linhasDe, passosComFim } from './rastro';

export interface OpcoesDaRolagem {
  tema?: 'claro' | 'escuro';
  /** Troca cores do tema, para a cena assentar na página. O fundo do canvas fica transparente. */
  cores?: Partial<Tema>;
  /** O espaço livre em cima e embaixo da cena, em pixels, conforme o tamanho do canvas. A linha e a frase são da página. */
  margens?: (w: number, h: number) => { topo: number; base: number };
  /** Quanto aumentar a cena. Sem isto, vale a mesma conta do Assistir em tela cheia. */
  aumento?: (w: number, h: number) => number;
  /** Variáveis e estruturas que a página não quer na cena, pelo nome. O que acontece com uma estrutura escondida também sai. */
  esconder?: string[];
  /** Num canvas estreito, as estruturas uma embaixo da outra, em vez de lado a lado. */
  emPe?: boolean;
  /** Onde cada valor da primeira linha está escrito na página, em pixels do canvas, para eles saírem dali. */
  origens?: () => [number, number][];
  /** Sem deslocamentos: cada coisa aparece já no lugar. */
  parado?: boolean;
}

export interface CenaDaPagina {
  /** O que acontece, em ordem. A frase vem em duas partes: a segunda é a resposta, que só aparece no ponto `resposta`. */
  acontecimentos: { linha: number; codigo: string; trecho: [number, number]; tipo: string; dura: number; frase: [string, string]; resposta: number }[];
  /** Mostra o acontecimento `i` no ponto `u`, de 0 a 1, e diz onde ficou o ponto verde no canvas. O mesmo `u` dá sempre a mesma imagem. */
  mostrar(i: number, u: number, olhar?: [number, number]): { x: number; y: number; r: number } | null;
  /** Depois de mudar o tamanho do canvas na página. */
  medir(): void;
}

export async function cenaDaGravacao(canvas: HTMLCanvasElement, g: Gravacao, o: OpcoesDaRolagem = {}): Promise<CenaDaPagina> {
  const t = await fonteDe((de) => JSON.parse(JSON.stringify(g.pedidos[de])), g, g.codigo).pedir(0);
  if (o.esconder) {
    const fica = (nome: string) => !o.esconder!.includes(nome);
    t.passos = t.passos.map((p) => ({ ...p, desenhos: p.desenhos.filter((d) => !d.nomes.length || d.nomes.some(fica)) }));
  }
  const passos = passosComFim(t);
  const evs: Acontecimento[] = acontecimentos(t);
  const linhas = linhasDe(t);
  await Promise.race([esperarLetras(), new Promise((r) => setTimeout(r, 2000))]);
  const ctx = canvas.getContext('2d')!;
  const medir = medidor(ctx);
  const tema: Tema = { ...TEMAS[o.tema || 'claro'], ...o.cores };
  let tela: Tela;
  let arranjo: Arranjo;
  let z = 1;
  const cena: CenaDaPagina = {
    acontecimentos: evs.map((e) => ({ linha: e.linha, codigo: linhas(e.arquivo)[e.linha - 1] ?? '', trecho: e.trecho, tipo: e.tipo, dura: e.dura, frase: [e.frase[0], e.frase[1]], resposta: instanteDaPergunta(e) + 0.03 })),
    medir() {
      const [cw, ch] = [canvas.clientWidth, canvas.clientHeight];
      if (!cw || !ch) return;
      const m = o.margens?.(cw, ch) ?? { topo: 40, base: 40 };
      z = o.aumento?.(cw, ch) || aumentoDaCena(cw, ch - m.topo - m.base);
      const [w, h] = [cw / z, ch / z];
      const escala = Math.min(2, devicePixelRatio || 1);
      canvas.width = Math.round(cw * escala);
      canvas.height = Math.round(ch * escala);
      ctx.setTransform(escala * z, 0, 0, escala * z, 0, 0);
      tela = { w, h, base: m.base / z, controles: 0, topo: m.topo / z };
      arranjo = arranjar(passos, { ...vistaDe(tela), emPe: o.emPe && w < 700, semCaixa: o.esconder });
    },
    mostrar(i, u, olhar) {
      if (!arranjo) return null;
      const ev = evs[Math.max(0, Math.min(evs.length - 1, i))];
      ctx.clearRect(0, 0, tela.w, tela.h);
      const tracos = quadro(arranjo, ev, u, '', { tema, tela, medir, olhar, origens: ev === evs[0] ? o.origens?.().map(([x, y]): [number, number] => [x / z, y / z]) : undefined, parado: o.parado, semLegenda: true });
      pintar(ctx, tracos);
      const p = tracos.findLast((x) => x.o === 'eli');
      return p?.o === 'eli' ? { x: p.x * z, y: p.y * z, r: p.rx * z } : null;
    },
  };
  cena.medir();
  return cena;
}
