// O palco: a tela cheia onde a cena acontece, com o relógio, os controles, o
// teclado e as perguntas. O tempo é um número só; andar, voltar, pular e
// arrastar a linha do tempo são jeitos de mudar esse número.
import { resumo } from '../paineis/usosDaGrade';
import { acontecimentos, type Acontecimento } from './acontecimentos';
import { arranjar, type Arranjo } from './arranjo';
import { instanteDaPergunta, quadro, TEMAS, vistaDe, type Tela } from './cena';
import { Barra, DesenhoDeTocar, Dicas, dizerVelocidade, el, esperaDaRepeticao, ICONES, Lista, ritmo, VELOCIDADES } from './controles';
import type { Fonte, Trecho } from './gravar';
import { esperarLetras, medidor, pintar } from './pintor';
import { letrasDaCena, telaDoPalco } from './letras';
import { Previa } from './previa';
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
/** Onde fica guardada a última velocidade escolhida. */
const GUARDADA = 'gandr.assistir.velocidade';
/** Cada momento para onde dá para pular: no botão e na lista. */
const NOMES: Record<string, [string, string]> = {
  comparação: ['Próxima comparação', 'Comparação'],
  troca: ['Próxima troca', 'Troca'],
  mudança: ['Próxima mudança de valor', 'Mudança de valor'],
  descida: ['Próxima mudança de nó', 'Mudança de nó'],
  chamada: ['Próxima chamada', 'Chamada'],
  retorno: ['Próximo retorno', 'Retorno'],
  volta: ['Próxima volta do laço', 'Volta do laço'],
  escrita: ['Próxima escrita', 'Escrita'],
  criação: ['Próxima criação', 'Criação'],
};
/** Estes só entram na lista quando o programa tem algum. */
const RAROS = ['troca', 'descida'];

/** O que um acontecimento é para a lista de saltos: a pergunta do `enquanto` é comparação e também começo de volta. */
const marcosDe = (e: Acontecimento): string[] => [...(e.marco ? [e.marco] : []), ...(e.volta && e.marco !== 'volta' ? ['volta'] : [])];

export class Palco {
  raiz: HTMLElement;
  private fonte: Fonte;
  private trecho: Trecho | null = null;
  /** O trecho seguinte que já foi buscado. */
  private adiantado = -1;
  /** O momento cuja cena já foi montada antes da hora. */
  private montada = -1;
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
  /** A velocidade em que o relógio anda agora: ela vai até a escolhida aos poucos. */
  private andando = 1;
  /** A parada para ler, abaixo de 1x: em que instante, e quanto dela já passou. */
  private leitura: { em: number; gasto: number; dura: number } | null = null;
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
  /** Os momentos que já apareceram em algum trecho. */
  private marcos = new Set<string>();
  private barra!: Barra;
  private barraTrechos!: Barra;
  private desenhoTocar!: DesenhoDeTocar;
  private listas: Lista[] = [];
  private dicas!: Dicas;
  private previa = new Previa();
  private repetidas = 0;
  private ultimaTecla = 0;
  private faladoDe = -1;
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
      (this.pecas.sair = el('button', 'palco-texto palco-sair', 'Voltar ao código', { type: 'button', 'aria-keyshortcuts': 'Escape' })),
      el('span', 'palco-nome', ''),
      (this.pecas.perguntas = el('button', 'palco-texto palco-chave', '<i></i><span>Perguntas</span>', { type: 'button', role: 'switch', 'aria-checked': 'false', 'aria-keyshortcuts': 'q' })),
      (this.pecas.ciclo = el('button', 'palco-texto palco-ciclo', `<span></span>${ICONES.seta}`, { type: 'button' })),
      (this.pecas.tema = el('button', 'palco-texto palco-tema', '', { type: 'button' })),
    );
    topo.querySelector('.palco-nome')!.textContent = nome;
    const barra = el('div', 'palco-controles');
    const b = (chave: string, classe: string, icone: string, rotulo: string, tecla: string) => (this.pecas[chave] = el('button', classe, icone, { type: 'button', 'aria-label': rotulo, 'aria-keyshortcuts': tecla }));
    const botoes = el('div', 'palco-botoes');
    botoes.append(b('voltar', 'palco-botao palco-voltar', ICONES.voltar, 'Voltar um passo', 'ArrowLeft'), b('tocar', 'palco-tocar', '', 'Pausar', 'Space'), b('avancar', 'palco-botao palco-avancar', ICONES.avancar, 'Avançar um passo', 'ArrowRight'));
    this.desenhoTocar = new DesenhoDeTocar(this.pecas.tocar);
    this.barra = new Barra({
      classe: '',
      rotulo: 'Ponto da execução',
      max: 1,
      ponta: 9,
      aoPegar: () => this.pegar(),
      aoMudar: (v) => this.arrastar(v),
      aoSoltar: () => this.soltar(),
      aoPassar: (v, x, arrastando) => this.preverEm(v, x, arrastando),
      puxar: (v, folga) => this.puxar(v, folga),
    });
    this.pecas.tempo = this.barra.campo;
    // o nome do salto fica no botão; os outros nomes guardam a largura, para nada em volta mexer
    const pular = (this.pecas.saltos = el('div', 'palco-pular'));
    this.pecas.pular = el('button', 'palco-proxima', `<span class="palco-nomes">${Object.entries(NOMES).map(([m, [n]]) => `<span data-m="${m}">${n}</span>`).join('')}</span>`, { type: 'button', 'aria-keyshortcuts': 'n' });
    this.pecas.qual = el('button', 'palco-qual', ICONES.seta, { type: 'button', 'aria-label': 'Escolher para onde pular' });
    pular.append(this.pecas.pular, this.pecas.qual);
    this.pecas.velocidade = el('div', 'palco-velocidade', `${VELOCIDADES.map((v) => `<button type="button" role="radio" data-v="${v}" aria-checked="false"><span data-t="${dizerVelocidade(v)}">${dizerVelocidade(v)}</span></button>`).join('')}<i></i>`, { role: 'radiogroup', 'aria-label': 'Velocidade' });
    barra.append(botoes, this.barra.raiz, pular, this.pecas.velocidade);
    // um programa comprido: em que pedaço dele a cena está
    this.pecas.trechos = el('div', 'palco-trechos', '', { hidden: '', role: 'group', 'aria-label': 'Trecho do programa' });
    this.pecas.antes = el('button', 'palco-texto palco-antes', `${ICONES.esquerda}<span>Trecho anterior</span>`, { type: 'button', 'aria-label': 'Trecho anterior' });
    this.barraTrechos = new Barra({
      classe: 'palco-onde',
      rotulo: 'Passo do programa em que o trecho começa',
      max: Math.max(1, fonte.total - 1),
      ponta: 0,
      aoMudar: (v) => this.mostrarQuais(v),
      aoSoltar: () => void this.abrirTrecho(Number((this.pecas.onde as HTMLInputElement).value)),
    });
    this.pecas.onde = this.barraTrechos.campo;
    this.pecas.quais = el('span', 'palco-quais');
    this.pecas.depois = el('button', 'palco-texto palco-depois', `<span>Próximo trecho</span>${ICONES.direita}`, { type: 'button', 'aria-label': 'Próximo trecho' });
    this.pecas.ultimo = el('button', 'palco-texto palco-ultimo', fonte.acaba === 'erro' ? 'Ver o erro' : 'Ver o fim', { type: 'button' });
    this.pecas.trechos.append(this.pecas.antes, this.barraTrechos.raiz, this.pecas.quais, this.pecas.depois, this.pecas.ultimo);
    this.pecas.espera = el('p', 'palco-espera', 'Preparando a animação...', { role: 'status' });
    this.pecas.pergunta = el('div', 'palco-pergunta', '', { hidden: '' });
    this.pecas.fala = el('p', 'palco-fala', '', { 'aria-live': 'polite' });
    this.pecas.aviso = el('p', 'palco-fala palco-aviso', '', { role: 'status' });
    this.raiz.append(this.canvas, topo, this.pecas.espera, this.pecas.pergunta, this.pecas.trechos, barra, this.previa.raiz, this.pecas.fala, this.pecas.aviso);
    onde.append(this.raiz);
    this.ligar();
    this.mudarVelocidade(this.velocidadeGuardada());
    this.andando = this.velocidade;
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
    // montar a cena ocupa a página: o aviso tem de estar na tela antes, senão ela só parece travada
    this.pecas.espera.textContent = this.trecho ? 'Preparando o próximo trecho...' : 'Preparando a animação...';
    this.pecas.espera.hidden = false;
    this.raiz.classList.add('e-carregando');
    if (this.trecho) await new Promise<void>((ok) => {
      requestAnimationFrame(() => setTimeout(ok, 0));
      // numa aba que não está à vista os quadros não vêm
      setTimeout(ok, 120);
    });
    if (vez !== this.carregando) return;
    let t: Trecho;
    try {
      t = await this.fonte.pedir(de);
    } catch (e) {
      if (vez !== this.carregando) return;
      this.pecas.espera.hidden = false;
      this.pecas.espera.textContent = `Não foi possível abrir a animação: ${(e as Error).message}`;
      return;
    }
    if (vez !== this.carregando) return;
    if (!t.passos.length) {
      this.pecas.espera.hidden = false;
      this.pecas.espera.textContent = 'O programa não executou nenhuma linha, então não há animação para mostrar.';
      return;
    }
    this.pecas.espera.hidden = true;
    this.raiz.classList.remove('e-carregando');
    this.trecho = t;
    if (this.vistos[this.vistos.length - 1] !== de) this.vistos.push(de);
    this.passos = passosComFim(t);
    this.linhas = linhasDe(t);
    this.evs = acontecimentos(t);
    this.inicio = [];
    this.total = 0;
    this.t = 0;
    this.leitura = null;
    this.faladoDe = -1;
    this.respondidas.clear();
    this.comPergunta.clear();
    for (const e of this.evs) {
      this.inicio.push(this.total);
      this.total += e.dura;
    }
    this.escolherPerguntas();
    for (const e of this.evs) for (const m of marcosDe(e)) if (NOMES[m]) this.marcos.add(m);
    if (!this.marcos.has(this.marco)) this.marco = Object.keys(NOMES).find((m) => this.marcos.has(m)) || 'comparação';
    (this.pecas.pular as HTMLButtonElement).disabled = (this.pecas.qual as HTMLButtonElement).disabled = !this.marcos.size;
    // a largura do botão é a do nome mais comprido entre os que este programa usa
    this.pecas.pular.querySelectorAll<HTMLElement>('[data-m]').forEach((x) => (x.hidden = !this.marcos.has(x.dataset.m!) && x.dataset.m !== this.marco));
    this.barra.max = this.total;
    // comprido: diz que pedaço é este e deixa escolher outro
    const comprido = !(t.comeca && t.acaba);
    this.pecas.trechos.hidden = !comprido;
    if (comprido) {
      (this.pecas.onde as HTMLInputElement).value = String(t.de);
      (this.pecas.antes as HTMLButtonElement).disabled = t.de === 0;
      (this.pecas.depois as HTMLButtonElement).disabled = (this.pecas.ultimo as HTMLButtonElement).disabled = t.acaba;
    }
    if (de === 0) this.origens = this.opcoes.origens?.(this.evs[0]?.linha ?? 0, this.evs[0]?.arquivo) ?? [];
    this.fundo = Math.max(...this.passos.map((p) => p.quadros.length));
    this.medirTela();
    if (depois) depois();
    else this.tocar(true);
  }

  /** Diz que passos são estes. Arrastando, diz onde o trecho começaria. */
  private mostrarQuais(de = this.trecho!.de) {
    const t = this.trecho!;
    const n = (x: number) => Math.round(x).toLocaleString('pt-BR');
    const outro = Math.round(de) !== t.de;
    const quais = outro ? `A partir do passo ${n(de + 1)}` : `Passos ${n(t.de + 1)} a ${n(t.ate)}`;
    this.pecas.quais.textContent = this.fonte.acaba === 'sem parar' ? (outro ? quais : `${quais}. O programa não termina.`) : `${quais} de ${n(this.fonte.total)}`;
    this.pecas.onde.setAttribute('aria-valuetext', this.pecas.quais.textContent);
    this.barraTrechos.medir();
    this.barraTrechos.por(de, de, Math.min(this.fonte.total, de + t.ate - t.de));
  }

  private trechoAnterior(depois?: () => void) {
    const de = this.trecho?.de ?? 0;
    this.vistos = this.vistos.filter((x) => x < de);
    void this.abrirTrecho(this.vistos[this.vistos.length - 1] ?? Math.max(0, de - 1200), depois);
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
    em(p.antes, 'click', () => this.trechoAnterior());
    em(p.depois, 'click', () => this.trecho && void this.abrirTrecho(this.trecho.ate));
    em(p.ultimo, 'click', () => void this.abrirTrecho(Math.max(0, this.fonte.total - ULTIMOS)));
    em(p.onde, 'change', () => void this.abrirTrecho(Number((p.onde as HTMLInputElement).value)));
    em(p.onde, 'keydown', (e: KeyboardEvent) => {
      // de passo em passo levaria mil toques: cada tecla anda um trecho
      const vai = { ArrowLeft: p.antes, ArrowDown: p.antes, PageDown: p.antes, ArrowRight: p.depois, ArrowUp: p.depois, PageUp: p.depois, End: p.ultimo }[e.key];
      if (!vai && e.key !== 'Home') return;
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Home') void this.abrirTrecho(0);
      else vai!.click();
    });
    em(p.sair, 'click', () => this.sair());
    em(p.tocar, 'click', () => this.alternar());
    em(this.canvas, 'click', () => {
      // o clique que só fechou uma lista não mexe na cena
      if (this.listas.every((l) => performance.now() - l.fechouAgora > 400)) this.alternar();
    });
    this.segurar(p.avancar, 1);
    this.segurar(p.voltar, -1);
    em(p.pular, 'click', () => this.pular());
    em(p.perguntas, 'click', () => this.ligarPerguntas());
    em(p.tema, 'click', () => {
      this.tema = this.tema === 'escuro' ? 'claro' : 'escuro';
      this.pintarTema();
    });
    em(p.velocidade, 'click', (e: MouseEvent) => {
      const v = (e.target as HTMLElement).closest<HTMLElement>('[data-v]')?.dataset.v;
      if (v) this.mudarVelocidade(Number(v));
    });
    em(p.velocidade, 'keydown', (e: KeyboardEvent) => {
      const lado = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key];
      if (!lado) return;
      e.preventDefault();
      e.stopPropagation();
      this.maisOuMenos(lado);
      p.velocidade.querySelector<HTMLElement>('[aria-checked="true"]')?.focus();
    });
    // quem clica continua com o teclado na cena: o espaço pausa, e não aperta de novo o último botão
    em(this.raiz, 'mousedown', (e: MouseEvent) => {
      const alvo = e.target as HTMLElement;
      if (alvo.closest('input:not(.palco-tempo), textarea, a, [data-foco]')) return;
      if (alvo.closest('button, .palco-barra, .palco-cena')) {
        e.preventDefault();
        if (!alvo.closest('.palco-pergunta')) this.raiz.focus({ preventScroll: true });
      }
    });
    this.listas = [
      new Lista({
        raiz: this.raiz,
        botao: p.qual,
        junto: p.saltos,
        nome: 'Para onde pular',
        titulo: () => ['Pular para', this.comprido ? 'neste trecho' : 'no programa'],
        itens: () => this.saltos(),
        atual: () => this.marco,
        aoRealcar: (m) => this.marcar(m ?? this.marco),
        aoEscolher: (m) => {
          this.marco = m;
          this.mostrarMarco();
          this.pular();
        },
      }),
      new Lista({
        raiz: this.raiz,
        botao: p.ciclo,
        nome: 'Velocidade',
        itens: () => VELOCIDADES.map((v) => ({ valor: String(v), rotulo: dizerVelocidade(v), nota: v === 1 ? 'normal' : v === 0.1 ? 'bem devagar' : undefined })),
        atual: () => String(this.velocidade),
        aoEscolher: (v) => this.mudarVelocidade(Number(v)),
      }),
    ];
    this.limpar.push(() => this.listas.forEach((l) => l.fechar()));
    this.dicas = new Dicas(this.raiz);
    this.dicas.por(p.sair, () => ['Voltar ao código', 'Esc']);
    this.dicas.por(p.perguntas, () => ['Pausar e perguntar o próximo resultado', 'Q']);
    this.dicas.por(p.voltar, () => ['Voltar', '←']);
    this.dicas.por(p.tocar, () => [p.tocar.getAttribute('aria-label')!, 'Espaço']);
    this.dicas.por(p.avancar, () => ['Avançar', '→']);
    this.dicas.por(p.pular, () => ['Pular até lá', 'N']);
    this.dicas.por(p.velocidade, () => ['Velocidade', '− +']);
    em(this.raiz, 'keydown', (e: KeyboardEvent) => this.tecla(e));
    em(window, 'resize', () => this.medirTela());
    em(document, 'visibilitychange', () => {
      this.anterior = 0;
    });
    em(this.menosMovimento, 'change', () => {
      this.raiz.classList.toggle('e-calmo', this.calmo);
      this.sujo = true;
    });
    this.raiz.classList.toggle('e-calmo', this.calmo);
    // o teclado do telefone cobre o pé da tela: a resposta sobe com ele
    if (window.visualViewport)
      for (const tipo of ['resize', 'scroll'])
        em(window.visualViewport, tipo, () => {
          const v = window.visualViewport!;
          this.raiz.style.setProperty('--teclado', `${Math.max(0, Math.round(this.raiz.getBoundingClientRect().bottom - v.offsetTop - v.height))}px`);
        });
    if (matchMedia('(hover: hover)').matches)
      em(this.raiz, 'pointermove', (e: PointerEvent) => {
        this.olhar = [(e.clientX / this.raiz.clientWidth) * 2 - 1, (e.clientY / this.raiz.clientHeight) * 2 - 1];
      });
  }

  private tecla(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const alvo = e.target as HTMLElement;
    const k = e.key.toLowerCase();
    const botao = alvo.tagName === 'BUTTON' && !alvo.classList.contains('e-pelo-ponteiro');
    // quem escreve a resposta usa as teclas para escrever
    if (alvo.closest('.palco-resposta') && k !== 'escape' && k !== 'tab') return;
    if (k === 'tab') return this.opcoes.embutido ? undefined : this.prenderFoco(e);
    if (k === 'escape') this.sair();
    else if (this.pergunta !== null && /^[1-3]$/.test(k)) (this.pecas.pergunta.querySelectorAll('button')[Number(k) - 1] as HTMLElement | undefined)?.click();
    // segurar a tecla repete, cada vez mais depressa; o espaço não repete
    else if (e.repeat && (k === ' ' || performance.now() - this.ultimaTecla < esperaDaRepeticao(this.repetidas))) {
      if (k !== ' ' || !botao) e.preventDefault();
      return;
    } else if (k === ' ' && !botao) this.apertar('tocar', () => this.alternar());
    else if (k === 'arrowright' || (k === 'arrowup' && alvo === this.pecas.tempo)) this.apertar('avancar', () => this.passo(1, e.repeat));
    else if (k === 'arrowleft' || (k === 'arrowdown' && alvo === this.pecas.tempo)) this.apertar('voltar', () => this.passo(-1, e.repeat));
    else if (k === 'n') this.apertar('saltos', () => this.pular());
    else if (k === 'q') this.apertar('perguntas', () => this.ligarPerguntas());
    else if (k === '+' || k === '=') this.maisOuMenos(1);
    else if (k === '-') this.maisOuMenos(-1);
    else if (k === 'home' || k === 'end') this.irPara(k === 'home' ? 0 : this.total);
    else if (k === 'pageup' || k === 'pagedown') this.irPara(this.t + (k === 'pageup' ? 0.1 : -0.1) * this.total);
    else return;
    this.repetidas = e.repeat ? this.repetidas + 1 : 0;
    this.ultimaTecla = performance.now();
    e.preventDefault();
  }

  private prenderFoco(e: KeyboardEvent) {
    const xs = [...this.raiz.querySelectorAll<HTMLElement>('button, input, select, textarea, a[href], [tabindex="0"]')].filter((x) => x.offsetParent && !(x as HTMLButtonElement).disabled && x.tabIndex >= 0);
    const agora = document.activeElement!;
    // não há mais nada para aquele lado: dá a volta
    const lado = e.shiftKey ? Node.DOCUMENT_POSITION_PRECEDING : Node.DOCUMENT_POSITION_FOLLOWING;
    if (agora !== this.raiz ? !xs.some((x) => agora.compareDocumentPosition(x) & lado) : e.shiftKey) {
      e.preventDefault();
      xs[e.shiftKey ? xs.length - 1 : 0]?.focus();
    }
  }

  /** O atalho acende o botão que ele aperta. */
  private apertar(peca: string, f: () => void) {
    const b = this.pecas[peca];
    b.classList.add('e-apertado');
    setTimeout(() => b.classList.remove('e-apertado'), 170);
    f();
  }

  /** Um toque anda um acontecimento; segurar continua, cada vez mais depressa. */
  private segurar(b: HTMLElement, lado: 1 | -1) {
    let vez: ReturnType<typeof setTimeout> | undefined;
    let n = 0;
    const repetir = () => {
      this.passo(lado, true);
      vez = setTimeout(repetir, esperaDaRepeticao(n++));
    };
    const parar = () => clearTimeout(vez);
    b.addEventListener('pointerdown', (e) => {
      if (e.button) return;
      parar();
      n = 0;
      vez = setTimeout(repetir, 380);
    });
    for (const tipo of ['pointerup', 'pointerleave', 'pointercancel', 'blur']) b.addEventListener(tipo, parar);
    b.addEventListener('contextmenu', (e) => n && e.preventDefault());
    b.addEventListener('click', () => {
      // o fim de quem segurou não conta mais um
      if (n) n = 0;
      else this.passo(lado);
    });
    this.limpar.push(parar);
  }

  private get calmo() {
    return !!this.opcoes.menosMovimento || this.menosMovimento.matches;
  }
  private get comprido() {
    return !!this.trecho && !(this.trecho.comeca && this.trecho.acaba);
  }

  // ----- a barra de tempo -----

  private irPara(t: number) {
    if (!this.evs.length) return;
    this.parar();
    this.fecharPergunta();
    this.t = Math.max(0, Math.min(this.total, t));
    this.sujo = true;
  }
  private tocavaAntes = false;
  private pegar() {
    this.tocavaAntes = this.tocando;
    this.raiz.focus({ preventScroll: true });
  }
  private arrastar(v: number) {
    this.irPara(v);
  }
  private soltar() {
    // quem estava assistindo continua assistindo, dali
    if (this.tocavaAntes && !this.noFim) this.tocar(true);
  }
  /** O acontecimento marcado que está a menos de `folga` dali. */
  private puxar(v: number, folga: number) {
    let [melhor, perto] = [v, folga];
    const { i } = this.onde(v);
    for (let k = Math.max(0, i - 3); k <= Math.min(this.evs.length - 1, i + 3); k++) {
      const d = Math.abs(this.descanso(k) - v);
      if (marcosDe(this.evs[k]).includes(this.marco) && d < perto) [melhor, perto] = [this.descanso(k), d];
    }
    return melhor;
  }
  private preverEm(v: number | null, x: number, arrastando: boolean) {
    if (v === null || !this.evs.length || !this.medir) return this.previa.esconder();
    const { i } = this.onde(v);
    const ev = this.evs[i];
    const [r, b] = [this.raiz.getBoundingClientRect(), this.barra.raiz.getBoundingClientRect()];
    const nome = ev.marco && NOMES[ev.marco] ? NOMES[ev.marco][1] : '';
    let [qual, todos] = [0, 0];
    if (nome) this.evs.forEach((e, k) => e.marco === ev.marco && (todos++, k <= i && qual++));
    this.previa.mostrar(
      { ev, u: (this.descanso(i) - this.inicio[i]) / ev.dura, linhaDoCodigo: this.linhas(ev.arquivo)[ev.linha - 1] ?? '', conta: nome ? `${nome} ${qual} de ${todos}` : '', arranjo: this.arranjo, tela: this.tela, tema: this.tema, medir: this.medir, parado: true },
      // no telefone a legenda encosta na barra: arrastando, o cartão fica em cima dela
      b.left - r.left + x, arrastando && r.width < 700 ? this.tela.base * this.tela.aumento! + 4 : r.bottom - b.top + 2, r.width, arrastando,
    );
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
    this.dicas.fechar();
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
    const estado = this.tocando ? 'pausar' : this.noFim && this.pergunta === null ? 'repetir' : 'tocar';
    if (b.dataset.estado === estado) return;
    this.desenhoTocar.mostrar(estado);
    b.setAttribute('aria-label', { pausar: 'Pausar', repetir: 'Ver de novo', tocar: 'Continuar' }[estado]);
  }

  /** Nas duas pontas não há mais para onde andar. */
  private pontas() {
    const marca = (b: HTMLElement, sim: boolean) => b.getAttribute('aria-disabled') !== String(sim) && b.setAttribute('aria-disabled', String(sim));
    const n = this.evs.length;
    // com uma pergunta aberta, quem faz a cena andar é a resposta
    marca(this.pecas.tocar, this.pergunta !== null);
    marca(this.pecas.voltar, !n || (this.t <= 0 && !this.trecho!.de));
    marca(this.pecas.avancar, !n || (!!this.trecho!.acaba && this.t >= this.descanso(n - 1) - 1));
  }

  /** `seguido`: o botão está preso, e cada passo tem de caber no intervalo até o próximo. */
  private passo(lado: 1 | -1, seguido = false) {
    if (!this.evs.length || this.raiz.classList.contains('e-carregando')) return;
    // quem aperta de novo antes de chegar já quer o próximo
    if (this.corrida && this.corrida.ritmo > 0 === lado > 0) this.t = this.corrida.ate;
    const { i } = this.onde();
    this.fecharPergunta();
    this.tocar(false);
    if (lado > 0) {
      const aqui = this.descanso(i);
      if (this.t >= aqui - 1 && i === this.evs.length - 1 && this.trecho && !this.trecho.acaba) return void this.abrirTrecho(this.trecho.ate, () => this.passo(1));
      const ate = this.t < aqui - 1 ? aqui : this.descanso(Math.min(this.evs.length - 1, i + 1));
      this.corrida = { ate, ritmo: Math.max(this.passada(i), seguido ? (ate - this.t) / 110 : 0) };
    } else {
      if (this.t <= 0 && this.trecho?.de) return this.trechoAnterior(() => ((this.t = this.descanso(this.evs.length - 1)), (this.sujo = true)));
      const ate = i > 0 ? this.descanso(i - 1) : 0;
      this.corrida = { ate, ritmo: -Math.max(1.8, (this.t - ate) / (seguido ? 110 : 700)) };
    }
  }

  /** Quanto o relógio anda por milissegundo num gesto pedido no botão: devagar nas velocidades baixas, mas sem parada. */
  private passada(i: number) {
    return 1 / ritmo(this.velocidade, this.evs[i].dura).gesto;
  }

  private pular() {
    if (!this.evs.length) return;
    const { i } = this.onde();
    const daqui = this.t < this.descanso(i) - 1 ? i : i + 1;
    let j = this.evs.findIndex((e, k) => k >= daqui && k > (this.t > 0 ? i : -1) && marcosDe(e).includes(this.marco));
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
      depois: () => (this.corrida = { ate: this.descanso(j), ritmo: this.passada(j) }),
    };
  }

  private velocidadeGuardada() {
    try {
      const v = Number(localStorage.getItem(GUARDADA));
      return VELOCIDADES.includes(v) ? v : 1;
    } catch {
      return 1; // a página não deixa guardar
    }
  }

  private mudarVelocidade(v: number) {
    this.velocidade = v;
    try {
      localStorage.setItem(GUARDADA, String(v));
    } catch {
      /* vale só desta vez */
    }
    const p = this.pecas;
    p.ciclo.firstElementChild!.textContent = dizerVelocidade(v);
    p.ciclo.setAttribute('aria-label', `Velocidade ${dizerVelocidade(v)}`);
    p.velocidade.querySelectorAll('button').forEach((b) => {
      const sim = Number(b.dataset.v) === v;
      b.setAttribute('aria-checked', String(sim));
      b.tabIndex = sim ? 0 : -1;
    });
    this.sublinhar();
  }
  private maisOuMenos(lado: number) {
    const n = VELOCIDADES.indexOf(this.velocidade) + lado;
    if (!(n in VELOCIDADES)) return;
    this.mudarVelocidade(VELOCIDADES[n]);
    this.pecas.aviso.textContent = `Velocidade ${dizerVelocidade(this.velocidade)}`;
    this.apertar('ciclo', () => {});
  }
  /** O traço vai para baixo da velocidade escolhida, com a largura dela. */
  private sublinhar() {
    const p = this.pecas.velocidade;
    const s = p.querySelector<HTMLElement>('[aria-checked="true"] span');
    if (!s?.offsetWidth) return;
    const i = p.lastElementChild as HTMLElement;
    i.style.transform = `translateX(${s.offsetLeft}px)`;
    i.style.width = `${s.offsetWidth}px`;
  }

  private saltos() {
    const vezes = new Map<string, number>();
    for (const e of this.evs) for (const m of marcosDe(e)) vezes.set(m, (vezes.get(m) ?? 0) + 1);
    return Object.entries(NOMES)
      .filter(([m]) => this.marcos.has(m) || !RAROS.includes(m))
      .map(([valor, [, rotulo]]) => ({ valor, rotulo, nota: (vezes.get(valor) ?? 0).toLocaleString('pt-BR'), desligado: !this.marcos.has(valor) }));
  }

  private mostrarMarco() {
    const nome = NOMES[this.marco][0];
    this.pecas.pular.setAttribute('aria-label', nome);
    this.pecas.pular.querySelectorAll<HTMLElement>('[data-m]').forEach((x) => x.classList.toggle('e-vale', x.dataset.m === this.marco));
    this.marcar(this.marco);
  }
  /** Onde estão na barra os momentos daquele tipo. */
  private marcar(m: string) {
    this.barra.marcar(this.evs.flatMap((e, i) => (marcosDe(e).includes(m) ? [this.descanso(i)] : [])));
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
    // responder já foi parar para pensar
    if (this.leitura) this.leitura.gasto = 1;
    this.botaoTocar();
    const caixa = this.pecas.pergunta;
    caixa.hidden = false;
    caixa.innerHTML = '';
    const texto = el('p', '');
    texto.textContent = p.texto;
    caixa.append(this.linhaDaPergunta(i));
    const opcoes = el('div', 'palco-opcoes');
    p.opcoes.forEach((o, k) => {
      const b = el('button', '', '', { type: 'button' });
      b.textContent = o;
      b.addEventListener('click', () => {
        const certa = k === p.certa;
        this.respondidas.set(i, certa);
        opcoes.querySelectorAll('button').forEach((x, n) => {
          (x as HTMLButtonElement).disabled = true;
          if (n !== p.certa && n !== k) return;
          x.classList.add(n === p.certa ? 'certa' : 'errada');
          x.insertAdjacentHTML('afterbegin', n === p.certa ? ICONES.certo : ICONES.errado);
        });
        texto.textContent = certa ? 'Certo.' : `A resposta certa é ${p.opcoes[p.certa]}.`;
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
    texto.textContent = this.evs[i].frase[1] || 'Digite a entrada do programa.';
    caixa.append(this.linhaDaPergunta(i));
    const f = el('form', 'palco-resposta');
    const campo = el('input', '', '', { type: 'text', 'aria-label': `Resposta: ${texto.textContent}`, autocomplete: 'off', autocapitalize: 'off', spellcheck: 'false', enterkeyhint: 'send' });
    const enviar = el('button', '', 'Responder', { type: 'submit' });
    f.append(campo, enviar);
    f.addEventListener('submit', (e) => {
      e.preventDefault();
      campo.disabled = enviar.disabled = true;
      enviar.textContent = 'Rodando...';
      const de = this.trecho!.de;
      void this.fonte.responder!(campo.value).then(
        (fonte) => {
          if (!fonte) return this.fechar();
          this.fonte = fonte;
          this.fecharPergunta();
          this.barraTrechos.max = Math.max(1, fonte.total - 1);
          // até aqui a execução é a mesma: a cena segue de onde parou
          void this.abrirTrecho(de, () => {
            this.t = this.inicio[Math.min(i, this.evs.length - 1)];
            this.tocar(true);
          });
        },
        () => {
          campo.disabled = enviar.disabled = false;
          enviar.textContent = 'Responder';
          campo.focus({ preventScroll: true });
        },
      );
    });
    caixa.append(texto, f);
    campo.focus({ preventScroll: true });
  }

  /** No telefone a pergunta cobre a legenda inteira, e leva a linha do código junto. */
  private linhaDaPergunta(i: number) {
    const e = this.evs[i];
    return Object.assign(el('code', '', '', { 'aria-hidden': 'true' }), { textContent: (this.linhas(e.arquivo)[e.linha - 1] ?? '').trim() });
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
    // a régua das velocidades só entra quando sobra barra ao lado dela
    this.raiz.classList.toggle('e-estreita', estreita);
    this.raiz.classList.toggle('e-media', !estreita && w < 1180);
    for (const l of this.listas) l.fechar();
    const escala = Math.min(2, devicePixelRatio || 1);
    this.canvas.width = Math.round(w * escala);
    this.canvas.height = Math.round(h * escala);
    const trechos = this.pecas.trechos.hidden ? 0 : estreita ? 92 : 44;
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
    this.medirBarras();
    this.sujo = true;
  }

  private medirBarras() {
    this.barra.medir();
    this.barraTrechos.medir();
    this.sublinhar();
    this.previa.esquecer();
    if (!this.trecho) return;
    this.mostrarMarco();
    if (!this.comprido) return;
    // o lugar do texto já é o do maior: a barra ao lado não muda de tamanho debaixo da mão
    const q = this.pecas.quais;
    const n = this.fonte.total.toLocaleString('pt-BR');
    q.style.minWidth = '';
    if (!this.raiz.classList.contains('e-estreita') && this.fonte.acaba !== 'sem parar') {
      q.textContent = `Passos ${n} a ${n} de ${n}`;
      q.style.minWidth = `${q.offsetWidth}px`;
    }
    this.mostrarQuais();
  }

  /** Os instantes em que as velocidades baixas param para ler, com a parte da parada que cabe a cada um. */
  private paradas(i: number): [number, number][] {
    const e = this.evs[i];
    const fim = this.descanso(i);
    // a pergunta fica à vista sozinha antes de a resposta chegar
    return e.tipo === 'compara' || e.tipo === 'conta' ? [[this.inicio[i] + e.dura * instanteDaPergunta(e), 0.4], [fim, 0.6]] : [[fim, 1]];
  }

  /** O relógio tocando: anda `dt` milissegundos de verdade. */
  private andar(dt: number) {
    const v = this.andando;
    if (v >= 1) {
      this.leitura = null;
      this.t += dt * v;
      return;
    }
    for (let voltas = 0; dt > 0 && voltas < 6; voltas++) {
      const { i } = this.onde();
      const r = ritmo(v, this.evs[i].dura);
      const parou = this.leitura;
      if (parou && parou.em === this.t && parou.gasto < 1) {
        const total = Math.max(1, r.leitura * parou.dura);
        const falta = total * (1 - parou.gasto);
        parou.gasto = Math.min(1, parou.gasto + dt / total);
        dt -= falta;
        continue;
      }
      const proxima = [i, i + 1].flatMap((k) => (this.evs[k] ? this.paradas(k) : [])).find(([em]) => em > this.t);
      const falta = proxima ? (proxima[0] - this.t) * r.gesto : Infinity;
      if (falta > dt) {
        this.t += dt / r.gesto;
        return;
      }
      dt -= falta;
      this.t = proxima![0];
      this.leitura = { em: this.t, gasto: 0, dura: proxima![1] };
    }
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
      // a mudança de velocidade acelera ou freia, sem pulo
      const longe = Math.log(this.velocidade / this.andando);
      this.andando = Math.abs(longe) < 0.01 ? this.velocidade : this.andando * Math.exp(longe * (1 - Math.exp(-dt / 150)));
      if (this.evs.length) this.andar(dt);
      if (this.t >= this.total && this.evs.length) {
        this.t = this.total;
        this.tocando = false;
        this.falar();
        // o programa continua: o trecho seguinte entra sozinho
        if (this.trecho && !this.trecho.acaba) void this.abrirTrecho(this.trecho.ate);
      }
    }
    if (this.tocando && this.trecho && !this.trecho.acaba && (this.total - this.t) / this.andando < 12000 && this.adiantado !== this.trecho.ate) {
      this.adiantado = this.trecho.ate;
      void this.fonte.adiantar?.(this.adiantado).catch(() => null);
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
    this.pontas();
    this.desenhoTocar.andar(dt, this.calmo);
    const l = this.leitura;
    this.desenhoTocar.espera(this.tocando && l && l.em === this.t && l.gasto < 1 && ritmo(this.andando, this.evs[this.onde().i].dura).leitura * l.dura > 600 ? l.gasto : null);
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
    pintar(ctx, quadro(this.arranjo, ev, u, this.linhas(ev.arquivo)[ev.linha - 1] ?? '', { tema, tela, medir: this.medir, olhar: this.olhando, origens: i === 0 ? this.origens.map(([x, y]): [number, number] => [x / (tela.aumento ?? 1), y / (tela.aumento ?? 1)]) : undefined, parado: this.calmo }));
    // no fim do gesto nada se mexe: é a hora de montar a cena seguinte, para o gesto dela começar sem engasgo
    if (this.tocando && u > 0.9 && this.montada !== i + 1 && this.evs[i + 1]) {
      this.montada = i + 1;
      setTimeout(() => this.evs[i + 1] && this.arranjo.atores(this.evs[i + 1].para), 0);
    }
    if (!this.barra.arrastando) this.barra.campo.value = String(Math.round(this.t));
    this.barra.por(this.t);
    if (this.faladoDe === i) {
      if (!this.tocando && !this.corrida) this.falar();
      return;
    }
    this.faladoDe = i;
    this.barra.campo.setAttribute('aria-valuetext', `${i + 1} de ${this.evs.length}: ${ev.frase.join('')}`);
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
    return `Animação da execução. ${vs.filter(Boolean).join('. ')}.`;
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
      respostas: () => ({ certas: [...this.respondidas.values()].filter(Boolean).length, total: this.respondidas.size }),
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
