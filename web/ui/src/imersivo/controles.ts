// As peças dos controles do palco: a lista que abre do botão, a barra de
// arrastar, a dica com o atalho, o desenho do botão de tocar e o ritmo do
// relógio nas velocidades baixas. Nada aqui sabe da cena.

export const el = <K extends keyof HTMLElementTagNameMap>(nome: K, classe: string, dentro = '', attrs: Record<string, string> = {}) => {
  const e = document.createElement(nome);
  e.className = classe;
  e.innerHTML = dentro;
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  return e;
};

const desenho = (d: string, tam = 22) => `<svg viewBox="0 0 24 24" width="${tam}" height="${tam}" aria-hidden="true">${d}</svg>`;
const cheio = (d: string) => `<path d="${d}" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>`;
const traco = (d: string) => `<path d="${d}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`;
export const ICONES = {
  voltar: desenho(cheio('M17.5 6v12L9 12z') + traco('M6 6v12')),
  avancar: desenho(cheio('M6.5 6v12L15 12z') + traco('M18 6v12')),
  seta: desenho(traco('M6.5 9.5l5.5 5.5 5.5-5.5'), 18),
  esquerda: desenho(traco('M14.5 6.5L9 12l5.5 5.5'), 18),
  direita: desenho(traco('M9.5 6.5L15 12l-5.5 5.5'), 18),
  certo: desenho(traco('M5.5 12.5l4.3 4.3 8.7-9.3'), 18),
  errado: desenho(traco('M7 7l10 10M17 7L7 17'), 18),
};

const prender = (a: number, x: number, b: number) => Math.max(a, Math.min(b, x));

// ----- o ritmo ---------------------------------------------------------------------------

export const VELOCIDADES = [0.1, 0.25, 0.5, 1, 2, 4];
export const dizerVelocidade = (v: number) => `${String(v).replace('.', ',')}x`;

/** O gesto mais comprido que as velocidades baixas fazem, em milissegundos. */
const GESTO = 5200;
/**
 * Abaixo de 1x, o tempo a mais se divide: o gesto estica até o dobro, mais ou
 * menos, e o resto vira parada para ler. Assim 0,1x dura dez vezes mais sem a
 * cena andar aos pedacinhos.
 */
export function ritmo(v: number, dura: number): { gesto: number; leitura: number } {
  if (v >= 1) return { gesto: 1 / v, leitura: 0 };
  let gesto = Math.min(1 / v, 1 + 1.35 * (1 - v) ** 1.3);
  if (gesto * dura > GESTO) gesto = Math.max(1, GESTO / dura);
  return { gesto, leitura: dura * (1 / v - gesto) };
}

/** Segurar repete, cada vez mais depressa: quanto falta esperar até a repetição `n`. */
export const esperaDaRepeticao = (n: number) => Math.max(70, 300 * 0.84 ** n);

// ----- o botão de tocar ------------------------------------------------------------------

type Pontos = number[];
// as duas metades do triângulo viram as duas barras
const TOCAR: Pontos = [8, 5, 13.5, 8.5, 13.5, 15.5, 8, 19, 13.5, 8.5, 19, 12, 19, 12, 13.5, 15.5];
const PAUSAR: Pontos = [6.8, 5.5, 9.6, 5.5, 9.6, 18.5, 6.8, 18.5, 14.4, 5.5, 17.2, 5.5, 17.2, 18.5, 14.4, 18.5];
const VOLTA = 2 * Math.PI * 21;

/** O desenho do botão: triângulo, barras ou volta, e em redor quanto falta da parada para ler. */
export class DesenhoDeTocar {
  private forma: SVGPathElement;
  private aro: SVGCircleElement;
  /** 0 é o triângulo, 1 são as barras. */
  private u = 0;
  private alvo = 0;
  constructor(private botao: HTMLElement) {
    botao.innerHTML = `<svg class="palco-aro" viewBox="0 0 46 46" width="46" height="46" aria-hidden="true"><circle cx="23" cy="23" r="21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-dasharray="${VOLTA}" stroke-dashoffset="${VOLTA}"/></svg><svg class="palco-forma" viewBox="0 0 24 24" width="30" height="30" aria-hidden="true"><path fill="currentColor" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg><svg class="palco-de-novo" viewBox="0 0 24 24" width="28" height="28" aria-hidden="true">${traco('M6.3 8.2A7 7 0 1 1 5 12.5M6 4v4.6h4.6')}</svg>`;
    this.forma = botao.querySelector('.palco-forma path')!;
    this.aro = botao.querySelector('circle')!;
    this.por(0);
  }
  private por(u: number) {
    this.u = u;
    const e = u * u * (3 - 2 * u);
    const p = TOCAR.map((x, i) => (x + (PAUSAR[i] - x) * e).toFixed(2));
    const quatro = (i: number) => `M${p[i]} ${p[i + 1]}L${p[i + 2]} ${p[i + 3]}L${p[i + 4]} ${p[i + 5]}L${p[i + 6]} ${p[i + 7]}z`;
    this.forma.setAttribute('d', quatro(0) + quatro(8));
  }
  mostrar(estado: 'tocar' | 'pausar' | 'repetir') {
    this.alvo = estado === 'pausar' ? 1 : 0;
    this.botao.dataset.estado = estado;
  }
  /** Um quadro da mudança de forma. */
  andar(dt: number, parado: boolean) {
    if (this.u === this.alvo) return;
    const d = parado ? 1 : dt / 190;
    this.por(this.alvo > this.u ? Math.min(1, this.u + d) : Math.max(0, this.u - d));
  }
  /** Quanto da parada para ler já passou, ou nulo fora dela. */
  espera(quanto: number | null) {
    this.aro.style.strokeDashoffset = String(VOLTA * (1 - (quanto ?? 0)));
    this.botao.classList.toggle('e-lendo', quanto !== null);
  }
}

// ----- a dica ----------------------------------------------------------------------------

/** O nome do botão e o atalho, ao parar o ponteiro ou chegar pelo teclado. */
export class Dicas {
  private caixa = el('div', 'palco-dica', '', { 'aria-hidden': 'true' });
  private espera: ReturnType<typeof setTimeout> | undefined;
  private ultima = 0;
  constructor(private raiz: HTMLElement) {
    raiz.append(this.caixa);
  }
  por(alvo: HTMLElement, dizer: () => [string, string?]) {
    const abrir = () => {
      const [texto, tecla] = dizer();
      this.caixa.textContent = texto;
      if (tecla) this.caixa.append(Object.assign(document.createElement('kbd'), { textContent: tecla }));
      const [r, q] = [this.raiz.getBoundingClientRect(), alvo.getBoundingClientRect()];
      const w = this.caixa.offsetWidth;
      const embaixo = q.top - r.top < 80;
      this.caixa.style.left = `${prender(8, q.left - r.left + q.width / 2 - w / 2, Math.max(8, r.width - w - 8))}px`;
      this.caixa.style.top = embaixo ? `${q.bottom - r.top + 6}px` : `${q.top - r.top - this.caixa.offsetHeight - 8}px`;
      this.caixa.classList.add('a-vista');
    };
    alvo.addEventListener('pointerenter', (e) => {
      if (e.pointerType !== 'mouse') return;
      clearTimeout(this.espera);
      this.espera = setTimeout(abrir, performance.now() - this.ultima < 250 ? 0 : 480);
    });
    for (const sai of ['pointerleave', 'pointerdown', 'blur']) alvo.addEventListener(sai, () => this.fechar());
    alvo.addEventListener('focus', () => alvo.matches(':focus-visible') && abrir());
  }
  fechar() {
    clearTimeout(this.espera);
    if (this.caixa.classList.contains('a-vista')) this.ultima = performance.now();
    this.caixa.classList.remove('a-vista');
  }
}

// ----- a lista ---------------------------------------------------------------------------

export interface Item {
  valor: string;
  rotulo: string;
  /** O que vem à direita, mais fraco. */
  nota?: string;
  desligado?: boolean;
}
export interface OpcoesDaLista {
  raiz: HTMLElement;
  /** O botão que abre e para onde o foco volta. */
  botao: HTMLElement;
  /** A peça em que a lista se encosta (sem dizer: o botão). */
  junto?: HTMLElement;
  nome: string;
  /** O título escrito no alto da lista, e a nota dele. */
  titulo?: () => [string, string];
  itens: () => Item[];
  atual: () => string;
  aoEscolher: (valor: string) => void;
  /** O item debaixo do ponteiro ou do foco, e nulo quando a lista fecha. */
  aoRealcar?: (valor: string | null) => void;
}

const simples = (s: string) => s.normalize('NFD').replace(/[^\w ]/g, '').toLowerCase();

/** Uma lista de escolher um: abre para onde houver lugar, anda pelas setas, Home, End e pela letra. */
export class Lista {
  aberta = false;
  private caixa: HTMLElement;
  private some: ReturnType<typeof setTimeout> | undefined;
  /** O ponteiro que fechou a lista não aperta também o que está atrás. */
  fechouAgora = 0;
  constructor(private o: OpcoesDaLista) {
    this.caixa = el('div', 'palco-lista', '', { role: 'menu', 'aria-label': o.nome, hidden: '' });
    o.raiz.append(this.caixa);
    o.botao.setAttribute('aria-haspopup', 'menu');
    o.botao.setAttribute('aria-expanded', 'false');
    o.botao.addEventListener('click', (e) => {
      if (this.aberta) return this.fechar(true);
      // aberta pelo ponteiro, a lista não mostra o contorno de quem anda pelo teclado
      this.caixa.classList.toggle('e-ponteiro', e.detail > 0);
      this.abrir();
    });
    o.botao.addEventListener('keydown', (e) => {
      if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
      e.preventDefault();
      e.stopPropagation();
      this.caixa.classList.remove('e-ponteiro');
      this.abrir(e.key === 'ArrowDown' ? 'primeiro' : 'ultimo');
    });
    this.caixa.addEventListener('keydown', (e) => this.tecla(e));
    this.caixa.addEventListener('click', (e) => this.escolher((e.target as HTMLElement).closest<HTMLElement>('[role]')));
    this.caixa.addEventListener('pointermove', (e) => {
      const i = (e.target as HTMLElement).closest<HTMLElement>('.palco-item:not([aria-disabled])');
      if (i && e.pointerType === 'mouse' && i !== document.activeElement) {
        this.caixa.classList.add('e-ponteiro');
        this.focar(i);
      }
    });
  }
  private get itens() {
    return [...this.caixa.querySelectorAll<HTMLElement>('.palco-item:not([aria-disabled])')];
  }
  private focar(i?: HTMLElement) {
    if (!i) return;
    i.focus({ preventScroll: true });
    i.scrollIntoView?.({ block: 'nearest' });
    this.o.aoRealcar?.(i.dataset.valor!);
  }
  private fora = (e: Event) => {
    const alvo = e.target as Node;
    if (this.caixa.contains(alvo) || this.o.botao.contains(alvo)) return;
    this.fechouAgora = performance.now();
    this.fechar();
  };

  abrir(onde: 'atual' | 'primeiro' | 'ultimo' = 'atual') {
    if (this.aberta) return;
    clearTimeout(this.some);
    this.aberta = true;
    const { raiz, botao, junto = botao } = this.o;
    const atual = this.o.atual();
    const c = this.caixa;
    c.innerHTML = '';
    const titulo = this.o.titulo?.();
    if (titulo) {
      const t = el('div', 'palco-lista-titulo', '<span></span><small></small>', { 'aria-hidden': 'true' });
      t.children[0].textContent = titulo[0];
      t.children[1].textContent = titulo[1];
      c.append(t);
    }
    for (const x of this.o.itens()) {
      const i = el('div', 'palco-item', `${ICONES.certo}<span></span><small></small>`, { role: 'menuitemradio', tabindex: '-1', 'aria-checked': String(x.valor === atual), 'data-valor': x.valor, ...(x.desligado ? { 'aria-disabled': 'true' } : {}) });
      i.children[1].textContent = x.rotulo;
      if (x.nota) i.children[2].textContent = x.nota;
      else i.children[2].remove();
      c.append(i);
    }
    c.hidden = false;
    c.classList.remove('fechando');
    // encostada no botão, do lado em que cabe, sem sair da tela
    const [r, q] = [raiz.getBoundingClientRect(), junto.getBoundingClientRect()];
    const [emCima, embaixo] = [q.top - r.top - 16, r.bottom - q.bottom - 16];
    const sobe = emCima > embaixo;
    c.style.maxHeight = `${Math.max(emCima, embaixo)}px`;
    c.style.minWidth = `${Math.min(r.width - 16, q.width)}px`;
    const w = c.offsetWidth;
    c.style.left = `${prender(8, q.right - r.left - w, Math.max(8, r.width - w - 8))}px`;
    c.style.top = sobe ? 'auto' : `${q.bottom - r.top + 8}px`;
    c.style.bottom = sobe ? `${r.bottom - q.top + 8}px` : 'auto';
    c.dataset.lado = sobe ? 'cima' : 'baixo';
    botao.setAttribute('aria-expanded', 'true');
    const xs = this.itens;
    this.focar(onde === 'primeiro' ? xs[0] : onde === 'ultimo' ? xs[xs.length - 1] : (xs.find((x) => x.dataset.valor === atual) ?? xs[0]));
    document.addEventListener('pointerdown', this.fora, true);
  }

  /** Fecha. Com `voltar`, o foco vai para o botão. */
  fechar(voltar = false) {
    if (!this.aberta) return;
    this.aberta = false;
    document.removeEventListener('pointerdown', this.fora, true);
    this.o.botao.setAttribute('aria-expanded', 'false');
    if (voltar) {
      const { botao } = this.o;
      // quem veio pelo ponteiro não vê contorno, e o espaço continua sendo o de tocar
      if (this.caixa.classList.contains('e-ponteiro')) {
        botao.classList.add('e-pelo-ponteiro');
        botao.addEventListener('blur', () => botao.classList.remove('e-pelo-ponteiro'), { once: true });
      }
      botao.focus({ preventScroll: true });
    }
    this.o.aoRealcar?.(null);
    this.caixa.classList.add('fechando');
    this.some = setTimeout(() => (this.caixa.hidden = true), 120);
  }

  private escolher(i: HTMLElement | null) {
    if (!this.aberta || !i?.dataset.valor || i.hasAttribute('aria-disabled')) return;
    const v = i.dataset.valor;
    this.fechar(true);
    this.o.aoEscolher(v);
  }

  private tecla(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    // o Tab sai da lista a partir do botão, como se ela não estivesse aberta
    if (e.key === 'Tab') return this.fechar(true);
    e.preventDefault();
    this.caixa.classList.remove('e-ponteiro');
    const xs = this.itens;
    const n = xs.indexOf(document.activeElement as HTMLElement);
    if (e.key === 'Escape') this.fechar(true);
    else if (e.key === 'Enter' || e.key === ' ') this.escolher(xs[n]);
    else if (e.key === 'ArrowDown') this.focar(xs[(n + 1) % xs.length]);
    else if (e.key === 'ArrowUp') this.focar(xs[(n - 1 + xs.length) % xs.length]);
    else if (e.key === 'Home') this.focar(xs[0]);
    else if (e.key === 'End') this.focar(xs[xs.length - 1]);
    else if (e.key.length === 1) {
      const letra = simples(e.key);
      this.focar(letra ? [...xs.slice(n + 1), ...xs.slice(0, n + 1)].find((x) => simples(x.children[1].textContent!).startsWith(letra)) : undefined);
    }
  }
}

// ----- a barra ---------------------------------------------------------------------------

export interface OpcoesDaBarra {
  classe: string;
  rotulo: string;
  max: number;
  /** Metade do pino: ele anda entre as duas pontas menos isto. */
  ponta: number;
  /** O valor mudou pela mão de alguém. */
  aoMudar: (v: number, arrastando: boolean) => void;
  aoPegar?: () => void;
  aoSoltar?: () => void;
  /** O ponteiro está sobre a barra (em pixels a partir da ponta dela), ou saiu. */
  aoPassar?: (v: number | null, x: number, arrastando: boolean) => void;
  /** Perto de uma marca, o clique cai nela. */
  puxar?: (v: number, folga: number) => number;
}

/**
 * Uma barra de arrastar. Quem o teclado e o leitor de tela usam é um campo de
 * faixa que não se vê; o traço, o pino e o arrastar, com mouse ou dedo, são daqui.
 */
export class Barra {
  raiz: HTMLElement;
  campo: HTMLInputElement;
  marcas: SVGPathElement;
  private cheio: HTMLElement;
  private pino: HTMLElement;
  private mira: HTMLElement;
  private largura = 0;
  arrastando = false;
  constructor(private o: OpcoesDaBarra) {
    this.raiz = el('div', 'palco-barra');
    this.campo = el('input', `palco-tempo ${o.classe}`, '', { type: 'range', min: '0', max: String(o.max), step: '1', value: '0', 'aria-label': o.rotulo });
    const desenhada = el('div', 'palco-trilho', '<svg class="palco-marcas"><path/></svg><i class="palco-fio"></i><i class="palco-foi"></i><i class="palco-mira"></i><i class="palco-pino"></i>', { 'aria-hidden': 'true' });
    const peca = (c: string) => desenhada.querySelector<HTMLElement>(c)!;
    [this.marcas, this.cheio, this.mira, this.pino] = [desenhada.querySelector('path')!, peca('.palco-foi'), peca('.palco-mira'), peca('.palco-pino')];
    this.raiz.append(this.campo, desenhada);
    this.campo.addEventListener('input', () => {
      this.por(Number(this.campo.value));
      o.aoMudar(Number(this.campo.value), false);
    });
    const valor = (e: PointerEvent) => {
      const x = prender(0, e.clientX - this.raiz.getBoundingClientRect().left - o.ponta, this.util);
      return [(x / this.util) * this.max, x + o.ponta] as const;
    };
    const mirar = (e: PointerEvent) => {
      const [solto, x] = valor(e);
      const v = this.arrastando ? solto : (o.puxar?.(solto, (5 / this.util) * this.max) ?? solto);
      const em = v === solto ? x : this.lugar(v);
      this.mira.style.transform = `translateX(${em}px)`;
      o.aoPassar?.(v, em, this.arrastando);
      return v;
    };
    let pegou = 0;
    this.raiz.addEventListener('pointerdown', (e) => {
      if (e.button || !this.largura) return;
      e.preventDefault();
      this.raiz.setPointerCapture?.(e.pointerId);
      o.aoPegar?.();
      const v = mirar(e);
      pegou = e.clientX;
      this.arrastando = true;
      this.raiz.classList.add('e-arrastando');
      this.mudar(v);
      mirar(e);
    });
    this.raiz.addEventListener('pointermove', (e) => {
      if (this.arrastando) {
        // a mão que treme no clique não tira o pino da marca
        if (Math.abs(e.clientX - pegou) < 3) return;
        pegou = -99;
        this.mudar(mirar(e));
      } else if (e.pointerType === 'mouse') {
        this.raiz.classList.add('e-mirando');
        mirar(e);
      }
    });
    const soltar = (e: PointerEvent) => {
      if (!this.arrastando) return;
      this.arrastando = false;
      this.raiz.classList.remove('e-arrastando');
      if (this.raiz.classList.contains('e-mirando')) mirar(e);
      else o.aoPassar?.(null, 0, false);
      o.aoSoltar?.();
    };
    this.raiz.addEventListener('pointerup', soltar);
    this.raiz.addEventListener('pointercancel', soltar);
    this.raiz.addEventListener('pointerleave', () => {
      this.raiz.classList.remove('e-mirando');
      if (!this.arrastando) o.aoPassar?.(null, 0, false);
    });
  }
  private mudar(v: number) {
    this.campo.value = String(Math.round(v));
    this.por(v);
    this.o.aoMudar(v, true);
  }
  get max() {
    return Number(this.campo.max) || 1;
  }
  set max(v: number) {
    this.campo.max = String(Math.round(v));
  }
  /** A largura por onde o pino anda. */
  get util() {
    return Math.max(1, this.largura - 2 * this.o.ponta);
  }
  lugar(v: number) {
    return this.o.ponta + prender(0, v / this.max, 1) * this.util;
  }
  medir() {
    this.largura = this.raiz.clientWidth;
  }
  /** Põe o pino em `v`, com o traço cheio de `de` (sem dizer: do começo) até `ate`. */
  por(v: number, de?: number, ate = v) {
    const [a, b] = [de === undefined ? 0 : this.lugar(de), this.lugar(ate)];
    this.pino.style.transform = `translateX(${this.lugar(v).toFixed(2)}px)`;
    // um pedaço pequeno demais ainda se vê, e não passa da ponta
    const w = de === undefined ? b : Math.max(10, b - a);
    this.cheio.style.transform = `translateX(${Math.max(0, Math.min(a, this.largura - w)).toFixed(2)}px)`;
    this.cheio.style.width = `${w.toFixed(2)}px`;
  }

  /**
   * As marcas em cima do traço. Poucas são riscos. Muitas, que virariam um
   * pente, são um relevo: mais alto onde acontece mais.
   */
  marcar(vs: number[]) {
    const [w, h, ponta] = [this.util, 10, this.o.ponta];
    let d = '';
    if (vs.length * 7 <= w) {
      let ultimo = -9;
      for (const v of vs) {
        const x = Math.round((v / this.max) * w);
        if (x - ultimo < 4) continue;
        ultimo = x;
        d += `M${x + ponta - 1} 2h2v${h - 2}h-2z`;
      }
    } else {
      const passo = 6;
      const casas = new Array<number>(Math.ceil(w / passo) + 1).fill(0);
      for (const v of vs) casas[Math.round(((v / this.max) * w) / passo)]++;
      const lisas = casas.map((_, i) => [-2, -1, 0, 1, 2].reduce((s, j) => s + (casas[i + j] ?? 0) * (3 - Math.abs(j)), 0));
      const maior = Math.max(1, ...lisas);
      const y = (i: number) => (h - (lisas[i] / maior) * (h - 1)).toFixed(1);
      d = `M${ponta} ${h}${lisas.map((_, i) => `L${Math.min(w, i * passo) + ponta} ${y(i)}`).join('')}V${h}z`;
    }
    this.marcas.setAttribute('d', d);
    this.marcas.classList.toggle('e-relevo', vs.length * 7 > w);
  }
}
