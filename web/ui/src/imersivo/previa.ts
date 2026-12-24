// A prévia da barra: o acontecimento debaixo do ponteiro, em pequeno, com a
// linha e a frase dele. A cena pequena é a mesma, desenhada uma vez por acontecimento.
import type { Acontecimento } from './acontecimentos';
import type { Arranjo } from './arranjo';
import { quadro, TEMAS, type Tela } from './cena';
import { el } from './controles';
import { pintar, type Medir, type Traco } from './pintor';

export interface DaPrevia {
  ev: Acontecimento;
  /** De 0 a 1: o ponto em que tudo dele está à vista. */
  u: number;
  linhaDoCodigo: string;
  /** "4 de 12", contando os do mesmo tipo. */
  conta: string;
  arranjo: Arranjo;
  tela: Tela;
  tema: 'claro' | 'escuro';
  medir: Medir;
  parado: boolean;
}

const LARGURA = 252;
const ALTURA = 142;

/** O retângulo que as coisas da cena ocupam, sem as que atravessam a tela. */
function limites(tracos: Traco[], tela: Tela): [number, number, number, number] {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const t of tracos) {
    if (t.a < 0.1) continue;
    const [a, b, c, d] =
      t.o === 'ret' ? [t.x, t.y, t.x + t.w, t.y + t.h]
      : t.o === 'cir' ? [t.x - t.r, t.y - t.r, t.x + t.r, t.y + t.r]
      : t.o === 'eli' ? [t.x - t.rx, t.y - t.ry, t.x + t.rx, t.y + t.ry]
      : t.o === 'txt' ? (([w, e]) => [t.x - e, t.y - t.t, t.x - e + w, t.y + t.t * 0.3])(((w) => [w, t.al === 'c' ? w / 2 : t.al === 'd' ? w : 0])(t.s.length * t.t * 0.6))
      : [Math.min(...t.p.map(([x]) => x)), Math.min(...t.p.map(([, y]) => y)), Math.max(...t.p.map(([x]) => x)), Math.max(...t.p.map(([, y]) => y))];
    if (c - a > tela.w * 0.97) continue;
    [x0, y0, x1, y1] = [Math.min(x0, a), Math.min(y0, b), Math.max(x1, c), Math.max(y1, d)];
  }
  return x1 > x0 && y1 > y0 ? [Math.max(0, x0), Math.max(0, y0), Math.min(tela.w, x1), Math.min(tela.h, y1)] : [0, tela.topo, tela.w, tela.h - tela.base];
}

export class Previa {
  raiz = el('div', 'palco-previa', '<canvas></canvas><p class="palco-previa-onde"><b></b><span></span></p><p class="palco-previa-frase"></p>', { 'aria-hidden': 'true' });
  private canvas = this.raiz.querySelector('canvas')!;
  private de: Acontecimento | null = null;
  private chave = '';
  private pedido = 0;

  /** `x` é o meio do cartão dentro do palco. Arrastando, a cena grande já mostra o ponto, e o desenho pequeno sobra. */
  mostrar(d: DaPrevia, x: number, base: number, largura: number, arrastando: boolean) {
    this.raiz.classList.toggle('e-sem-cena', arrastando);
    if (this.de !== d.ev) {
      this.de = d.ev;
      this.raiz.querySelector('b')!.textContent = `Linha ${d.ev.linha}`;
      this.raiz.querySelector('span')!.textContent = d.conta;
      this.raiz.querySelector('.palco-previa-frase')!.textContent = d.ev.frase.join('').trim();
    }
    const metade = this.raiz.offsetWidth / 2;
    this.raiz.style.left = `${Math.max(10, Math.min(largura - 2 * metade - 10, x - metade))}px`;
    this.raiz.style.bottom = `${base}px`;
    this.raiz.classList.add('a-vista');
    if (arrastando) return;
    // o ponteiro que passa depressa não desenha todos no caminho: só o último de cada quadro
    cancelAnimationFrame(this.pedido);
    this.pedido = requestAnimationFrame(() => this.desenhar(d));
  }
  esconder() {
    cancelAnimationFrame(this.pedido);
    this.raiz.classList.remove('a-vista');
  }
  /** A cena mudou de tamanho, de tema ou de trecho. */
  esquecer() {
    this.de = null;
    this.chave = '';
    this.esconder();
  }
  private desenhar({ ev, u, linhaDoCodigo, arranjo, tela, tema, medir, parado }: DaPrevia) {
    const chave = `${ev.k}:${ev.tipo}:${ev.frase.join('')}`;
    if (chave === this.chave) return;
    this.chave = chave;
    const tracos = quadro(arranjo, ev, u, linhaDoCodigo, { tema: TEMAS[tema], tela, medir, semLegenda: true, parado });
    // só o pedaço da tela em que há coisas, o maior que couber no cartão
    const [x0, y0, x1, y1] = limites(tracos, tela);
    const [w, h] = [LARGURA, ALTURA];
    const zoom = Math.min(1, (w - 20) / (x1 - x0), (h - 16) / (y1 - y0));
    const escala = Math.min(2, devicePixelRatio || 1);
    [this.canvas.width, this.canvas.height] = [Math.round(w * escala), Math.round(h * escala)];
    [this.canvas.style.width, this.canvas.style.height] = [`${w}px`, `${h}px`];
    const ctx = this.canvas.getContext('2d')!;
    const z = zoom * escala;
    ctx.fillStyle = TEMAS[tema].fundo;
    ctx.fillRect(0, 0, this.canvas.width, this.canvas.height);
    ctx.setTransform(z, 0, 0, z, (w * escala) / 2 - ((x0 + x1) / 2) * z, (h * escala) / 2 - ((y0 + y1) / 2) * z);
    pintar(ctx, tracos);
  }
}
