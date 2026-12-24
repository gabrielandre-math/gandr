// O palco: a tela cheia onde a cena acontece, com o relógio, os controles, o
// teclado e as perguntas. O tempo é um número só; andar, voltar, pular e
// arrastar a linha do tempo são jeitos de mudar esse número.
import { resumo } from '../paineis/usosDaGrade';
import { acontecimentos, type Acontecimento } from './acontecimentos';
import { arranjar, type Arranjo } from './arranjo';
import { instanteDaPergunta, quadro, TEMAS, vistaDe, type Tela } from './cena';
import type { Fonte, Trecho } from './gravar';
import { esperarLetras, medidor, pintar } from './pintor';
import { letrasDaCena, telaDoPalco } from './letras';
import { linhasDe, passosComFim, variaveisDe, type Passo } from './rastro';
import type { CenaAberta } from './porta';

export interface Parada {
  /** A linha e o arquivo (0: no fim do programa). */
  linha: number;
  arquivo?: string;
  /** O passo na execução inteira. */
  passo: number;
  fim: boolean;
}
export interface OpcoesDoPalco {
  tema: 'claro' | 'escuro';
  /** Onde cada valor de uma linha do código está na tela, para saírem dali. */
  origens?: (linha: number, arquivo?: string) => [number, number][];
  /** Onde a pessoa parou, para o editor voltar para lá. */
  aoSair?: (parada: Parada) => void;
  /** A pessoa pediu menos animação, no sistema ou no editor. */
  menosMovimento?: boolean;
  /** Dentro de uma página, e não por cima dela: sem prender o teclado nem o botão de sair. */
  embutido?: boolean;
  /** Quem explica a execução: ganha o botão no alto e o lugar do painel. Sem isto, nada aparece. */
  explicar?: (cena: CenaAberta) => () => void;
}

/** Quantos passos do fim o botão de ver o fim mostra. */
const ULTIMOS = 400;
const VELOCIDADES = [0.5, 1, 2, 4];
const NOMES: Record<string, [string, string]> = {
  troca: ['Próxima troca', 'trocas'],
  comparação: ['Próxima comparação', 'comparações'],
  mudança: ['Próxima mudança de valor', 'mudanças'],
  descida: ['Próxima descida', 'descidas'],
  chamada: ['Próxima chamada', 'chamadas'],
  retorno: ['Próximo retorno', 'retornos'],
  volta: ['Próxima volta do laço', 'voltas'],
  escrita: ['Próxima escrita', 'escritas'],
  criação: ['Próxima criação', 'criações'],
};

const desenho = (d: string) => `<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d="${d}"/></svg>`;
const ICONES = {
  tocar: desenho('M7 4.5v15l12-7.5z'),
  pausar: desenho('M6 4.5h4.2v15H6zM13.8 4.5H18v15h-4.2z'),
  voltar: desenho('M17 5v14L7.5 12zM5 5h2v14H5z'),
  avancar: desenho('M7 5v14l9.500-7zM17 5h2v14h-2z'),
  repetir: desenho('M12 5a7 7 0 1 1-6.700 5h2.200a5 5 0 1 0 4.500-3v3L7.500 6 12 2z'),
};

const el = <K extends keyof HTMLElementTagNameMap>(nome: K, classe: string, dentro = '', attrs: Record<string, string> = {}) => {
  const e = document.createElement(nome);
  e.className = classe;
  e.innerHTML = dentro;
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  return e;
};

export class Palco {
  raiz: HTMLElement;
  private fonte: Fonte;
  private trecho: Trecho | null = null;
  /** Onde começam os trechos já vistos, para voltar por eles. */
  private vistos: number[] = [];
  private carregando = 0;
  private evs: Acontecimento[] = [];
  private passos: Passo[] = [];
  private linhas: (arquivo?: string) => string[] = () => [];
  private inicio: number[] = [];
  private total = 0;
  private t = 0;
  private tocando = false;
  private velocidade = 1;
  /** Uma corrida até um instante: um passo, a volta ou um pulo. */
  private corrida: { ate: number; ritmo: number; depois?: () => void } | null = null;
  private perguntar = false;
  private pergunta: number | null = null;
  private respondidas = new Map<number, boolean>();
  private comPergunta = new Set<number>();
  private arranjo!: Arranjo;
  private tela!: Tela;
  private tema: 'claro' | 'escuro';
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private olhar: [number, number] = [0, 0];
  private olhando: [number, number] = [0, 0];
  private anterior = 0;
  private pedido = 0;
  private sujo = true;
  private opcoes: OpcoesDoPalco;
  private menosMovimento = matchMedia('(prefers-reduced-motion: reduce)');
  private marco = 'comparação';
  private marcos: string[] = [];
  private pecas: Record<string, HTMLElement> = {};
  private falada = '';
  private limpar: (() => void)[] = [];

  constructor(onde: HTMLElement, nome: string, fonte: Fonte, opcoes: OpcoesDoPalco) {
    this.opcoes = opcoes;
    this.tema = opcoes.tema;
    this.fonte = fonte;
    this.raiz = el('section', 'palco', '', { role: opcoes.embutido ? 'group' : 'dialog', ...(opcoes.embutido ? {} : { 'aria-modal': 'true' }), 'aria-label': `${nome}, em tela cheia`, tabindex: '-1' });
    this.canvas = el('canvas', 'palco-cena', '', { role: 'img' });
    this.ctx = this.canvas.getContext('2d')!;
    this.raiz.classList.toggle('embutido', !!opcoes.embutido);
    const topo = el('header', 'palco-topo');
    topo.append(
      (this.pecas.sair = el('button', 'palco-texto', 'Voltar ao código', { type: 'button', 'aria-keyshortcuts': 'Escape' })),
      el('span', 'palco-nome', ''),
      (this.pecas.perguntas = el('button', 'palco-texto palco-chave', '<i></i><span>Perguntas</span>', { type: 'button', role: 'switch', 'aria-checked': 'false', title: 'A cena para e pergunta o que acontece antes de mostrar (Q)' })),
      (this.pecas.ciclo = el('button', 'palco-texto palco-ciclo', '1x', { type: 'button', 'aria-label': 'Velocidade 1x' })),
      (this.pecas.tema = el('button', 'palco-texto', '', { type: 'button' })),
    );
    topo.querySelector('.palco-nome')!.textContent = nome;
    const barra = el('div', 'palco-controles');
    const b = (chave: string, classe: string, icone: string, rotulo: string, tecla: string) => (this.pecas[chave] = el('button', classe, icone, { type: 'button', 'aria-label': rotulo, title: `${rotulo} (${tecla})` }));
    const botoes = el('div', 'palco-botoes');
    botoes.append(b('voltar', 'palco-botao', ICONES.voltar, 'Voltar um acontecimento', 'seta para a esquerda'), b('tocar', 'palco-tocar', ICONES.pausar, 'Pausar', 'espaço'), b('avancar', 'palco-botao', ICONES.avancar, 'Avançar um acontecimento', 'seta para a direita'));
    const linha = el('div', 'palco-linha', '<div class="palco-marcas"></div>');
    this.pecas.tempo = el('input', 'palco-tempo', '', { type: 'range', min: '0', max: '1', step: '1', value: '0', 'aria-label': 'Ponto da execução' });
    linha.append(this.pecas.tempo);
    const pular = el('div', 'palco-pular');
    this.pecas.pular = el('button', 'palco-proxima', '', { type: 'button', title: 'Pular (N)' });
    this.pecas.qual = el('select', 'palco-qual', '', { 'aria-label': 'Para onde pular' });
    pular.append(this.pecas.pular, this.pecas.qual);
    this.pecas.velocidade = el('div', 'palco-velocidade', VELOCIDADES.map((v) => `<button type="button" data-v="${v}" aria-pressed="${v === 1}">${String(v).replace('.', ',')}x</button>`).join(''), { role: 'group', 'aria-label': 'Velocidade' });
    barra.append(botoes, linha, pular, this.pecas.velocidade);
    // um programa comprido: em que pedaço dele a cena está
    this.pecas.trechos = el('div', 'palco-trechos', '', { hidden: '', role: 'group', 'aria-label': 'Trecho do programa' });
    this.pecas.antes = el('button', 'palco-texto', 'Trecho anterior', { type: 'button' });
    this.pecas.onde = el('input', 'palco-tempo palco-onde', '', { type: 'range', min: '0', max: String(Math.max(0, fonte.total - 1)), step: '1', value: '0', 'aria-label': 'Passo do programa em que o trecho começa' });
    this.pecas.quais = el('span', 'palco-quais');
    this.pecas.depois = el('button', 'palco-texto', 'Próximo trecho', { type: 'button' });
    this.pecas.ultimo = el('button', 'palco-texto', fonte.acaba === 'erro' ? 'Ver o erro' : 'Ver o fim', { type: 'button' });
    this.pecas.trechos.append(this.pecas.antes, this.pecas.onde, this.pecas.quais, this.pecas.depois, this.pecas.ultimo);
    this.pecas.espera = el('p', 'palco-espera', 'Preparando a cena...', { role: 'status' });
    this.pecas.pergunta = el('div', 'palco-pergunta', '', { hidden: '' });
    this.pecas.fala = el('p', 'palco-fala', '', { 'aria-live': 'polite' });
    this.raiz.append(this.canvas, topo, this.pecas.espera, this.pecas.pergunta, this.pecas.trechos, barra, this.pecas.fala);
    onde.append(this.raiz);
    this.ligar();
    this.pintarTema();
    this.medirTela();
    if (!opcoes.embutido) {
      this.cobrir(onde);
      this.raiz.focus({ preventScroll: true });
    }
    requestAnimationFrame(() => this.raiz.classList.add('aberto'));
    if (opcoes.explicar) this.limpar.push(opcoes.explicar(this.porta()));
    void this.abrirTrecho(0);
    this.pedido = requestAnimationFrame((x) => this.quadroDaVez(x));
  }

  /** A página de trás sai de cena: nem as barras de rolagem dela, nem o leitor de tela passam para lá. */
  private cobrir(onde: HTMLElement) {
    const atras = [...onde.children].filter((x): x is HTMLElement => x instanceof HTMLElement && x !== this.raiz && !x.inert && !x.style.visibility);
    for (const x of atras) x.inert = true;
    const some = setTimeout(() => atras.forEach((x) => (x.style.visibility = 'hidden')), 440);
    this.limpar.push(() => {
      clearTimeout(some);
      for (const x of atras) {
        x.inert = false;
        x.style.visibility = '';
      }
    });
  }

  /** Traz o trecho que começa no passo `de` e começa a mostrar. */
  private async abrirTrecho(de: number, depois?: () => void) {
    const vez = ++this.carregando;
    this.tocar(false);
    this.fecharPergunta();
    const espera = setTimeout(() => (this.pecas.espera.hidden = false), this.trecho ? 160 : 0);
    let t: Trecho;
    try {
      t = await this.fonte.pedir(de);
    } catch (e) {
      clearTimeout(espera);
      if (vez !== this.carregando) return;
      this.pecas.espera.hidden = false;
      this.pecas.espera.textContent = `A cena não abriu: ${(e as Error).message}`;
      return;
    }
    clearTimeout(espera);
    if (vez !== this.carregando) return;
    if (!t.passos.length) {
      this.pecas.espera.hidden = false;
      this.pecas.espera.textContent = 'Nenhuma linha do programa rodou, então não há cena para mostrar.';
      return;
    }
    this.pecas.espera.hidden = true;
    this.trecho = t;
    if (this.vistos[this.vistos.length - 1] !== de) this.vistos.push(de);
    this.passos = passosComFim(t);
    this.linhas = linhasDe(t);
    this.evs = acontecimentos(t);
    this.inicio = [];
    this.total = 0;
    this.t = 0;
    this.respondidas.clear();
    this.comPergunta.clear();
    for (const e of this.evs) {
      this.inicio.push(this.total);
      this.total += e.dura;
    }
    this.escolherPerguntas();
    const tem = new Set(this.evs.map((e) => e.marco));
    this.marcos = Object.keys(NOMES).filter((m) => tem.has(m));
    if (!this.marcos.includes(this.marco)) this.marco = this.marcos[0] || 'comparação';
    this.pecas.qual.innerHTML = this.marcos.map((m) => `<option value="${m}">${NOMES[m][0]}</option>`).join('');
    (this.pecas.pular as HTMLButtonElement).disabled = (this.pecas.qual as HTMLSelectElement).disabled = !this.marcos.length;
    (this.pecas.tempo as HTMLInputElement).max = String(Math.round(this.total));
    this.mostrarMarco();
    // comprido: diz que pedaço é este e deixa escolher outro
    const comprido = !(t.comeca && t.acaba);
    this.pecas.trechos.hidden = !comprido;
    if (comprido) {
      const n = (x: number) => x.toLocaleString('pt-BR');
      const quais = `Passos ${n(t.de + 1)} a ${n(t.ate)}`;
      this.pecas.quais.textContent = this.fonte.acaba === 'sem parar' ? `${quais}. O programa não para sozinho.` : `${quais} de ${n(this.fonte.total)}`;
      (this.pecas.onde as HTMLInputElement).value = String(t.de);
      this.pecas.onde.style.setProperty('--foi', `${(t.ate / this.fonte.total) * 100}%`);
      (this.pecas.antes as HTMLButtonElement).disabled = t.de === 0;
      (this.pecas.depois as HTMLButtonElement).disabled = (this.pecas.ultimo as HTMLButtonElement).disabled = t.acaba;
    }
    if (de === 0) this.origens = this.opcoes.origens?.(this.evs[0]?.linha ?? 0, this.evs[0]?.arquivo) ?? [];
    this.fundo = Math.max(...this.passos.map((p) => p.quadros.length));
    this.medirTela();
    if (depois) depois();
    else this.tocar(true);
  }
  private fundo = 1;
  private origens: [number, number][] = [];

  /** Perguntas no começo de cada situação nova e, depois, de vez em quando. */
  private escolherPerguntas() {
    const vezes = new Map<string, number>();
    this.evs.forEach((e, i) => {
      if (!e.pergunta) return;
      const chave = `${e.linha}:${e.conta?.valor === 'verdadeiro' || e.conta?.valor === 'falso' ? e.conta.valor : e.tipo}`;
      const n = vezes.get(chave) || 0;
      vezes.set(chave, n + 1);
      if (n < 2 || n % 4 === 0) this.comPergunta.add(i);
    });
  }

  private ligar() {
    const em = <T extends EventTarget>(alvo: T, tipo: string, f: (e: any) => void, o?: AddEventListenerOptions) => {
      alvo.addEventListener(tipo, f, o);
      this.limpar.push(() => alvo.removeEventListener(tipo, f, o));
    };
    const p = this.pecas;
    em(p.antes, 'click', () => {
      const de = this.trecho?.de ?? 0;
      this.vistos = this.vistos.filter((x) => x < de);
      void this.abrirTrecho(this.vistos[this.vistos.length - 1] ?? Math.max(0, de - 1200));
    });
    em(p.depois, 'click', () => this.trecho && void this.abrirTrecho(this.trecho.ate));
    em(p.ultimo, 'click', () => void this.abrirTrecho(Math.max(0, this.fonte.total - ULTIMOS)));
    em(p.onde, 'change', () => void this.abrirTrecho(Number((p.onde as HTMLInputElement).value)));
    em(p.sair, 'click', () => this.sair());
    em(p.tocar, 'click', () => this.alternar());
    em(this.canvas, 'click', () => this.alternar());
    em(p.avancar, 'click', () => this.passo(1));
    em(p.voltar, 'click', () => this.passo(-1));
    em(p.pular, 'click', () => this.pular());
    em(p.qual, 'change', () => {
      this.marco = (p.qual as HTMLSelectElement).value;
      this.mostrarMarco();
      this.pular();
    });
    em(p.perguntas, 'click', () => this.ligarPerguntas());
    em(p.tema, 'click', () => {
      this.tema = this.tema === 'escuro' ? 'claro' : 'escuro';
      this.pintarTema();
    });
    em(p.velocidade, 'click', (e: MouseEvent) => {
      const v = (e.target as HTMLElement).closest<HTMLElement>('[data-v]')?.dataset.v;
      if (v) this.mudarVelocidade(Number(v));
    });
    em(p.ciclo, 'click', () => this.mudarVelocidade(VELOCIDADES[(VELOCIDADES.indexOf(this.velocidade) + 1) % VELOCIDADES.length]));
    em(p.tempo, 'input', () => {
      this.parar();
      this.fecharPergunta();
      this.t = Number((p.tempo as HTMLInputElement).value);
      this.sujo = true;
    });
    em(this.raiz, 'keydown', (e: KeyboardEvent) => this.tecla(e));
    em(window, 'resize', () => this.medirTela());
    em(document, 'visibilitychange', () => {
      this.anterior = 0;
    });
    em(this.menosMovimento, 'change', () => (this.sujo = true));
    if (matchMedia('(hover: hover)').matches)
      em(this.raiz, 'pointermove', (e: PointerEvent) => {
        this.olhar = [(e.clientX / this.raiz.clientWidth) * 2 - 1, (e.clientY / this.raiz.clientHeight) * 2 - 1];
      });
  }

  private tecla(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const alvo = e.target as HTMLElement;
    const k = e.key.toLowerCase();
    // quem escreve a resposta usa as teclas para escrever
    if (alvo.closest('.palco-resposta') && k !== 'escape' && k !== 'tab') return;
    if (k === 'tab') return this.opcoes.embutido ? undefined : this.prenderFoco(e);
    if (k === 'escape') this.sair();
    else if (this.pergunta !== null && /^[1-3]$/.test(k)) (this.pecas.pergunta.querySelectorAll('button')[Number(k) - 1] as HTMLElement | undefined)?.click();
    else if (alvo.tagName === 'SELECT' || (alvo === this.pecas.onde && k.startsWith('arrow'))) return;
    else if (k === ' ' && alvo.tagName !== 'BUTTON') this.alternar();
    else if (k === 'arrowright') this.passo(1);
    else if (k === 'arrowleft') this.passo(-1);
    else if (k === 'n') this.pular();
    else if (k === 'q') this.ligarPerguntas();
    else return;
    e.preventDefault();
  }

  private prenderFoco(e: KeyboardEvent) {
    const xs = [...this.raiz.querySelectorAll<HTMLElement>('button, input, select')].filter((x) => x.offsetParent && !(x as HTMLButtonElement).disabled);
    const [a, z] = [xs[0], xs[xs.length - 1]];
    const agora = document.activeElement;
    if (e.shiftKey ? agora === a || agora === this.raiz : agora === z) {
      e.preventDefault();
      (e.shiftKey ? z : a).focus();
    }
  }

  private onde(t = this.t): { i: number; u: number } {
    let [a, b] = [0, this.evs.length - 1];
    while (a < b) {
      const m = (a + b + 1) >> 1;
      if (this.inicio[m] < t || (m === 0 && t === 0)) a = m;
      else b = m - 1;
    }
    return { i: a, u: Math.min(1, Math.max(0, (t - this.inicio[a]) / this.evs[a].dura)) };
  }

  /** O instante de um acontecimento em que tudo dele está à vista. */
  private descanso(i: number) {
    const e = this.evs[i];
    return this.inicio[i] + e.dura * (e.tipo === 'compara' ? 0.84 : e.tipo === 'conta' ? 0.88 : 0.999);
  }

  private get noFim() {
    return !!this.evs.length && this.t >= this.total - 1;
  }

  alternar() {
    if (this.pergunta !== null || !this.evs.length) return;
    if (this.tocando || this.corrida) return this.parar();
    if (this.noFim) {
      this.t = 0;
      this.respondidas.clear();
    }
    this.tocar(true);
  }

  private tocar(sim: boolean) {
    this.tocando = sim;
    this.corrida = null;
    this.anterior = 0;
    this.sujo = true;
    this.botaoTocar();
  }

  private parar() {
    this.tocar(false);
  }

  private botaoTocar() {
    const b = this.pecas.tocar;
    const estado = this.tocando ? 'pausar' : this.noFim ? 'repetir' : 'tocar';
    if (b.dataset.estado === estado) return;
    b.dataset.estado = estado;
    b.innerHTML = ICONES[estado];
    const rotulo = { pausar: 'Pausar', repetir: 'Ver de novo', tocar: 'Continuar' }[estado];
    b.setAttribute('aria-label', rotulo);
    b.title = `${rotulo} (espaço)`;
  }

  private passo(lado: 1 | -1) {
    if (!this.evs.length) return;
    // quem aperta de novo antes de chegar já quer o próximo
    if (this.corrida && this.corrida.ritmo > 0 === lado > 0) this.t = this.corrida.ate;
    const { i } = this.onde();
    this.fecharPergunta();
    this.tocar(false);
    if (lado > 0) {
      const aqui = this.descanso(i);
      if (this.t >= aqui - 1 && i === this.evs.length - 1 && this.trecho && !this.trecho.acaba) return void this.abrirTrecho(this.trecho.ate, () => this.passo(1));
      const ate = this.t < aqui - 1 ? aqui : this.descanso(Math.min(this.evs.length - 1, i + 1));
      this.corrida = { ate, ritmo: Math.max(1, this.velocidade) };
    } else {
      const ate = i > 0 ? this.descanso(i - 1) : 0;
      this.corrida = { ate, ritmo: -Math.max(1.8, (this.t - ate) / 700) };
    }
  }

  private pular() {
    if (!this.evs.length) return;
    const { i } = this.onde();
    const daqui = this.t < this.descanso(i) - 1 ? i : i + 1;
    let j = this.evs.findIndex((e, k) => k >= daqui && k > (this.t > 0 ? i : -1) && e.marco === this.marco);
    // neste trecho não tem mais: procura no seguinte
    if (j < 0 && this.trecho && !this.trecho.acaba) return void this.abrirTrecho(this.trecho.ate, () => this.pular());
    if (j < 0) j = this.evs.length - 1;
    this.fecharPergunta();
    this.tocar(false);
    // o caminho até lá passa depressa, mas passa
    const ate = this.inicio[j] + 1;
    this.corrida = {
      ate,
      ritmo: Math.max(2, (ate - this.t) / 850),
      depois: () => (this.corrida = { ate: this.descanso(j), ritmo: Math.max(1, this.velocidade) }),
    };
  }

  private mudarVelocidade(v: number) {
    this.velocidade = v;
    const rotulo = `${String(v).replace('.', ',')}x`;
    this.pecas.ciclo.textContent = rotulo;
    this.pecas.ciclo.setAttribute('aria-label', `Velocidade ${rotulo}`);
    this.pecas.velocidade.querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(Number(b.dataset.v) === v)));
  }

  private mostrarMarco() {
    this.pecas.pular.textContent = NOMES[this.marco]?.[0] ?? '';
    (this.pecas.qual as HTMLSelectElement).value = this.marco;
    const marcas = this.raiz.querySelector('.palco-marcas')!;
    // centenas de marcas viram uma faixa cheia, que não diz nada
    const muitas = this.evs.filter((e) => e.marco === this.marco).length > 120;
    marcas.innerHTML = muitas ? '' : this.evs.map((e, i) => (e.marco === this.marco ? `<i style="left:${((this.inicio[i] / this.total) * 100).toFixed(2)}%"></i>` : '')).join('');
  }

  private ligarPerguntas() {
    this.perguntar = !this.perguntar;
    this.pecas.perguntas.setAttribute('aria-checked', String(this.perguntar));
    if (!this.perguntar && this.pergunta !== null) {
      this.fecharPergunta();
      this.tocar(true);
    }
  }

  private abrirPergunta(i: number, seguir: () => void) {
    const p = this.evs[i].pergunta!;
    this.pergunta = i;
    this.tocando = false;
    this.corrida = null;
    this.botaoTocar();
    const caixa = this.pecas.pergunta;
    caixa.hidden = false;
    caixa.innerHTML = '';
    const texto = el('p', '');
    texto.textContent = p.texto;
    const opcoes = el('div', 'palco-opcoes');
    p.opcoes.forEach((o, k) => {
      const b = el('button', '', '', { type: 'button' });
      b.textContent = o;
      b.addEventListener('click', () => {
        const certa = k === p.certa;
        this.respondidas.set(i, certa);
        opcoes.querySelectorAll('button').forEach((x, n) => {
          (x as HTMLButtonElement).disabled = true;
          if (n === p.certa) x.classList.add('certa');
          else if (n === k) x.classList.add('errada');
        });
        texto.textContent = certa ? 'Certo.' : `Era ${p.opcoes[p.certa]}. Veja por quê.`;
        setTimeout(() => {
          if (this.pergunta !== i) return;
          this.fecharPergunta();
          seguir();
        }, certa ? 650 : 1500);
      });
      opcoes.append(b);
    });
    caixa.append(texto, opcoes);
    (opcoes.firstChild as HTMLElement).focus({ preventScroll: true });
  }

  /** O programa parou num `leia`: quem assiste responde, e a cena segue daquela linha. */
  private abrirResposta() {
    if (this.pergunta !== null || !this.fonte.responder) return;
    this.tocar(false);
    const i = this.evs.length - 1;
    this.t = this.total;
    this.pergunta = i;
    const caixa = this.pecas.pergunta;
    caixa.hidden = false;
    caixa.innerHTML = '';
    const texto = el('p', '');
    texto.textContent = this.evs[i].frase[1] || 'O que o programa vai ler?';
    const f = el('form', 'palco-resposta');
    const campo = el('input', '', '', { type: 'text', 'aria-label': `Resposta: ${texto.textContent}`, autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', enterkeyhint: 'send' });
    const enviar = el('button', '', 'Responder', { type: 'submit' });
    f.append(campo, enviar);
    f.addEventListener('submit', (e) => {
      e.preventDefault();
      campo.disabled = enviar.disabled = true;
      const de = this.trecho!.de;
      void this.fonte.responder!(campo.value).then(
        (fonte) => {
          if (!fonte) return this.fechar();
          this.fonte = fonte;
          this.fecharPergunta();
          (this.pecas.onde as HTMLInputElement).max = String(Math.max(0, fonte.total - 1));
          // até aqui a execução é a mesma: a cena segue de onde parou
          void this.abrirTrecho(de, () => {
            this.t = this.inicio[Math.min(i, this.evs.length - 1)];
            this.tocar(true);
          });
        },
        () => (campo.disabled = enviar.disabled = false),
      );
    });
    caixa.append(texto, f);
    campo.focus({ preventScroll: true });
  }

  private fecharPergunta() {
    if (this.pergunta === null) return;
    this.pergunta = null;
    this.pecas.pergunta.hidden = true;
    this.pecas.pergunta.innerHTML = '';
    this.raiz.focus({ preventScroll: true });
  }

  private pintarTema() {
    this.raiz.dataset.tema = this.tema;
    this.pecas.tema.textContent = this.tema === 'escuro' ? 'Tema claro' : 'Tema escuro';
    this.sujo = true;
  }

  private medirTela() {
    const [w, h] = [this.raiz.clientWidth, this.raiz.clientHeight];
    const estreita = w < 700;
    const escala = Math.min(2, devicePixelRatio || 1);
    this.canvas.width = Math.round(w * escala);
    this.canvas.height = Math.round(h * escala);
    const trechos = this.pecas.trechos.hidden ? 0 : estreita ? 76 : 40;
    // as chamadas abertas ficam numa linha própria, em cima da cena
    const tela = (trilha: number) => telaDoPalco(w, h, { trechos, trilha });
    this.tela = tela(this.fundo > 1 ? 26 : 0);
    if (this.passos.length) {
      this.arranjo = arranjar(this.passos, vistaDe(this.tela));
      if (this.fundo > 1 && !this.arranjo.trilha) this.arranjo = arranjar(this.passos, vistaDe((this.tela = tela(0))));
    }
    const z = this.tela.aumento!;
    this.ctx.setTransform(escala * z, 0, 0, escala * z, 0, 0);
    const letras = letrasDaCena(w, h);
    for (const [nome, v] of [['trechos', trechos], ['lado', letras.lado], ['frase', letras.frase], ['legenda', this.tela.base * z], ['controles', this.tela.controles * z]] as const) this.raiz.style.setProperty(`--${nome}`, `${v}px`);
    this.sujo = true;
  }

  private quadroDaVez(agora: number) {
    this.pedido = requestAnimationFrame((x) => this.quadroDaVez(x));
    const dt = this.anterior ? Math.min(64, agora - this.anterior) : 0;
    this.anterior = agora;
    const antes = this.t;
    const c = this.corrida;
    if (c) {
      this.t += dt * c.ritmo;
      if (c.ritmo > 0 ? this.t >= c.ate : this.t <= c.ate) {
        this.t = c.ate;
        this.corrida = null;
        c.depois?.();
        if (!this.corrida) this.falar();
      }
    } else if (this.tocando) {
      this.t += dt * this.velocidade;
      if (this.t >= this.total && this.evs.length) {
        this.t = this.total;
        this.tocando = false;
        this.falar();
        // o programa continua: o trecho seguinte entra sozinho
        if (this.trecho && !this.trecho.acaba) void this.abrirTrecho(this.trecho.ate);
      }
    }
    if (this.trecho?.pede && this.noFim && !this.corrida && this.pergunta === null) this.abrirResposta();
    if (this.perguntar && this.t > antes && this.pergunta === null && !(c && c.ritmo > 2 && c.depois)) {
      const { i } = this.onde();
      const em = this.inicio[i] + this.evs[i].dura * instanteDaPergunta(this.evs[i]);
      if (this.comPergunta.has(i) && !this.respondidas.has(i) && antes < em && this.t >= em) {
        const corria = this.corrida;
        this.t = em;
        this.abrirPergunta(i, () => {
          if (corria) this.corrida = corria;
          else this.tocar(true);
        });
      }
    }
    const [ox, oy] = this.olhando;
    this.olhando = [ox + (this.olhar[0] - ox) * 0.06, oy + (this.olhar[1] - oy) * 0.06];
    const mexeu = Math.abs(this.olhando[0] - ox) + Math.abs(this.olhando[1] - oy) > 0.0006;
    if (this.t !== antes || this.sujo || mexeu) this.desenhar();
    this.botaoTocar();
  }

  private desenhar() {
    if (!this.evs.length) return;
    this.sujo = false;
    const { i, u } = this.onde();
    const ev = this.evs[i];
    const tema = TEMAS[this.tema];
    const { ctx, tela } = this;
    ctx.globalAlpha = 1;
    ctx.fillStyle = tema.fundo;
    ctx.fillRect(0, 0, tela.w, tela.h);
    if (!this.medir) {
      this.medir = medidor(ctx);
      void esperarLetras().then(() => (this.sujo = true));
    }
    pintar(ctx, quadro(this.arranjo, ev, u, this.linhas(ev.arquivo)[ev.linha - 1] ?? '', { tema, tela, medir: this.medir, olhar: this.olhando, origens: i === 0 ? this.origens.map(([x, y]): [number, number] => [x / (tela.aumento ?? 1), y / (tela.aumento ?? 1)]) : undefined, parado: this.opcoes.menosMovimento || this.menosMovimento.matches }));
    const tempo = this.pecas.tempo as HTMLInputElement;
    if (document.activeElement !== tempo || this.tocando || this.corrida) tempo.value = String(Math.round(this.t));
    tempo.style.setProperty('--foi', `${(this.t / this.total) * 100}%`);
    tempo.setAttribute('aria-valuetext', `${i + 1} de ${this.evs.length}: ${ev.frase.join('')}`);
    this.canvas.setAttribute('aria-label', this.descrever(ev));
    if (!this.tocando && !this.corrida) this.falar();
  }
  private medir: ReturnType<typeof medidor> | undefined;

  /** O leitor de tela ouve a frase quando a cena para, e não a cada quadro. */
  private falar() {
    if (!this.evs.length) return;
    const { i } = this.onde();
    const certas = [...this.respondidas.values()];
    const placar = this.noFim && certas.length ? ` Você acertou ${certas.filter(Boolean).length} de ${certas.length} ${certas.length === 1 ? 'pergunta' : 'perguntas'}.` : '';
    const s = this.evs[i].frase.join('').trim() + placar;
    if (s === this.falada) return;
    this.falada = s;
    this.pecas.fala.textContent = s;
    this.pecas.fala.classList.toggle('a-vista', !!placar);
  }

  private descrever(ev: Acontecimento): string {
    const p = ev.para.passo;
    const vs = variaveisDe(p).slice(0, 12).map((v) => {
      const t = resumo(v.valor, p.montao);
      return `${v.nome} vale ${t.length > 120 ? `${t.slice(0, 119)}…` : t}`;
    });
    const abertas = ev.para.andares.slice(1).map((a) => a.titulo);
    if (abertas.length) vs.unshift(`Dentro de ${abertas[abertas.length - 1]}`);
    return `Cena da execução. ${vs.filter(Boolean).join('. ')}.`;
  }

  /** O que o painel de explicar vê da cena e pode pedir a ela. */
  private porta(): CenaAberta {
    return {
      raiz: this.raiz,
      trecho: () => this.trecho,
      acontecimentos: () => this.evs,
      passos: () => this.passos,
      agora: () => (this.evs.length ? this.onde().i : -1),
      tocando: () => this.tocando,
      // para com o acontecimento inteiro à vista, e não no meio dele
      pausar: () => {
        if (!this.tocando || !this.evs.length) return;
        this.parar();
        const ate = this.descanso(this.onde().i);
        if (this.t < ate) this.corrida = { ate, ritmo: Math.max(1, this.velocidade) };
      },
      andar: (lado) => this.passo(lado),
      irPara: (i) => {
        if (!this.evs[i]) return;
        this.fecharPergunta();
        this.tocar(false);
        const [ate, fim] = [this.inicio[i] + 1, this.descanso(i)];
        // o caminho até lá passa depressa, para os dois lados, mas passa
        const ritmo = Math.max(2, Math.abs(ate - this.t) / 850) * (ate < this.t ? -1 : 1);
        this.corrida = { ate, ritmo, depois: () => (this.corrida = { ate: fim, ritmo: Math.max(1, this.velocidade) }) };
      },
      medir: () => this.medirTela(),
    };
  }

  sair() {
    if (this.opcoes.embutido) return;
    this.fechar();
  }

  /** Tira a cena da página. */
  fechar() {
    this.carregando++;
    cancelAnimationFrame(this.pedido);
    const { i } = this.onde();
    for (const f of this.limpar) f();
    this.raiz.classList.remove('aberto');
    this.raiz.classList.add('fechando');
    setTimeout(() => this.raiz.remove(), 260);
    const e = this.evs[i];
    const fim = !e || (this.noFim && !!this.trecho?.acaba);
    this.opcoes.aoSair?.({ linha: fim ? 0 : e.linha, arquivo: e?.arquivo, passo: e ? this.passos[e.k].passo : 0, fim });
  }
}
