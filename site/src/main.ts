import '@fontsource-variable/jetbrains-mono';
import './estilo.css';

import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import Lenis from 'lenis';

import { blocoHtml, escapar, htmlComCursor, tokenizar, type Linguagem } from './realce';
import { lerClasses, svgClasses, svgFluxoBusca, svgSequencia, type ClasseUml } from './diagramas';
import { aquecer, classes as classesDoGandr, executar as executarNoGandr, formatarDiagnosticos, parar } from './motor';

import heroCodigo from './trechos/hero/conta.gandr?raw';
import heroSaida from './trechos/hero/conta.saida?raw';
import heroClasses from './trechos/hero/conta.classes.mmd?raw';
import heroErroCodigo from './trechos/hero-erro/conta.gandr?raw';
import heroErroSaida from './trechos/hero-erro/conta.saida?raw';
import buscaGandr from './trechos/busca.gandr?raw';
import buscaFluxo from './trechos/busca.fluxo.mmd?raw';
import buscaCs from './trechos/Busca.cs?raw';
import buscaJava from './trechos/Busca.java?raw';
import contaGandr from './trechos/conta.gandr?raw';
import contaClasses from './trechos/conta.classes.mmd?raw';
import contaSequencia from './trechos/conta.sequencia.mmd?raw';
import insercaoGandr from './trechos/insercao.gandr?raw';
import insercaoSaida from './trechos/insercao.saida?raw';
import exemploAnimaisSaida from './trechos/exemplos/animais.saida?raw';
import contaCs from './trechos/Conta.cs?raw';
import contaJava from './trechos/Main.java?raw';
import pilhaGandr from './trechos/pilha.gandr?raw';
import pilhaSaida from './trechos/pilha.saida?raw';
import idadeGandr from './trechos/idade.gandr?raw';
import idadeSaida from './trechos/idade.saida?raw';
import exemploAnimais from './trechos/exemplos/animais.gandr?raw';
import exemploNotas from './trechos/exemplos/notas.gandr?raw';
import exemploHanoi from './trechos/exemplos/hanoi.gandr?raw';
import exemploPalavras from './trechos/exemplos/palavras.gandr?raw';

// Os cartões da seção Terminal: arquivos de entrada e o que o terminal mostrou
// (os .resultado são gravados e conferidos por scripts/verificar-trechos.mjs).
const arquivosDosComandos = import.meta.glob<string>('./trechos/comandos/*', {
  query: '?raw',
  import: 'default',
  eager: true,
});
const arquivoDoComando = (nome: string) => arquivosDosComandos[`./trechos/comandos/${nome}`] ?? '';

gsap.registerPlugin(ScrollTrigger);

const $ = <T extends Element = HTMLElement>(sel: string, raiz: ParentNode = document) => raiz.querySelector(sel) as T;
const $$ = <T extends Element = HTMLElement>(sel: string, raiz: ParentNode = document) =>
  Array.from(raiz.querySelectorAll(sel)) as T[];

const movimentoReduzido = matchMedia('(prefers-reduced-motion: reduce)').matches;
if (movimentoReduzido) document.documentElement.classList.add('sem-movimento');

const TRECHOS: Record<string, string> = {
  'busca.gandr': buscaGandr,
  'conta.gandr': contaGandr,
  'pilha.gandr': pilhaGandr,
  'idade.gandr': idadeGandr,
  'animais.gandr': exemploAnimais,
  'insercao.gandr': insercaoGandr,
};

const linhasDe = (s: string) => s.replace(/\r\n/g, '\n').replace(/\n$/, '').split('\n');
const espera = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

// ------------------------------------------------------------------ tema

const CAPTURAS = import.meta.glob('./assets/capturas/*.webp', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;
const captura = (nome: string) => CAPTURAS[`./assets/capturas/${nome}.webp`] ?? '';

function temaAtual(): 'claro' | 'escuro' {
  return document.documentElement.dataset.tema === 'claro' ? 'claro' : 'escuro';
}

function trocarCapturas() {
  const tema = temaAtual();
  for (const img of $$<HTMLImageElement>('img[data-claro]')) {
    const nome = tema === 'claro' ? img.dataset.claro! : img.dataset.escuro!;
    const url = captura(nome);
    if (url && img.getAttribute('src') !== url) img.src = url;
  }
}

function aplicarTema(tema: 'claro' | 'escuro') {
  document.documentElement.dataset.tema = tema;
  $('meta[name="theme-color"]')?.setAttribute('content', tema === 'claro' ? '#f6f5f1' : '#0c0c0b');
  trocarCapturas();
}

$('.tema').addEventListener('click', () => {
  const novo = temaAtual() === 'claro' ? 'escuro' : 'claro';
  try {
    localStorage.setItem('gandr-tema', novo);
  } catch {
    /* navegação privada */
  }
  const doc = document as Document & { startViewTransition?: (f: () => void) => unknown };
  if (doc.startViewTransition && !movimentoReduzido) doc.startViewTransition(() => aplicarTema(novo));
  else aplicarTema(novo);
});
aplicarTema(temaAtual());

// ------------------------------------------------------------------ rolagem suave

let lenis: Lenis | null = null;
if (!movimentoReduzido) {
  lenis = new Lenis({ lerp: 0.11, wheelMultiplier: 0.95 });
  lenis.on('scroll', ScrollTrigger.update);
  gsap.ticker.add((t) => lenis!.raf(t * 1000));
  gsap.ticker.lagSmoothing(0);
}

for (const a of $$<HTMLAnchorElement>('a[href^="#"]')) {
  a.addEventListener('click', (e) => {
    const id = a.getAttribute('href')!;
    const alvo = id === '#' ? null : document.querySelector(id);
    if (!alvo) return;
    e.preventDefault();
    if (lenis) lenis.scrollTo(alvo as HTMLElement, { offset: id === '#inicio' ? -200 : -88, duration: 1.3 });
    else alvo.scrollIntoView();
    if (id === '#conteudo') (alvo as HTMLElement).focus?.();
  });
}

// topo: largo e transparente no alto da página; ao rolar, vira uma barra
// flutuante menor. O link da seção que está na tela fica marcado.
{
  const topo = $('#topo');
  const marcarTopo = () => topo.classList.toggle('min', window.scrollY > 24);
  ScrollTrigger.create({ start: 0, end: 'max', onUpdate: marcarTopo });
  marcarTopo();

  const linksDoTopo = $$<HTMLAnchorElement>('.topo-nav a[href^="#"]');
  for (const a of linksDoTopo) {
    const secao = document.querySelector<HTMLElement>(a.getAttribute('href')!);
    if (!secao) continue;
    ScrollTrigger.create({
      trigger: secao,
      start: 'top 45%',
      end: 'bottom 45%',
      onToggle: (st) => {
        a.classList.toggle('on', st.isActive);
        if (st.isActive) a.setAttribute('aria-current', 'location');
        else a.removeAttribute('aria-current');
      },
    });
  }
}

// ------------------------------------------------------------------ texto que entra

/** Envolve cada palavra de um título em .palavra > .palavra-in, mantendo <br>, spans e code. */
function dividirPalavras(el: Element) {
  const percorrer = (no: Node) => {
    for (const filho of Array.from(no.childNodes)) {
      if (filho.nodeType === Node.TEXT_NODE) {
        const partes = (filho.textContent ?? '').split(/(\s+)/);
        const frag = document.createDocumentFragment();
        for (const p of partes) {
          if (!p) continue;
          if (/^\s+$/.test(p)) {
            frag.append(' ');
            continue;
          }
          const fora = document.createElement('span');
          fora.className = 'palavra';
          const dentro = document.createElement('span');
          dentro.className = 'palavra-in';
          dentro.textContent = p;
          fora.append(dentro);
          frag.append(fora);
        }
        filho.replaceWith(frag);
      } else if (filho.nodeType === Node.ELEMENT_NODE && (filho as Element).tagName !== 'BR') {
        const el2 = filho as Element;
        if (el2.tagName === 'CODE') {
          const fora = document.createElement('span');
          fora.className = 'palavra';
          const dentro = document.createElement('span');
          dentro.className = 'palavra-in';
          el2.replaceWith(fora);
          dentro.append(el2);
          fora.append(dentro);
        } else percorrer(el2);
      }
    }
  };
  percorrer(el);
}

function prepararEntradas() {
  if (movimentoReduzido) return;

  for (const el of $$('[data-dividir]')) {
    dividirPalavras(el);
    const palavras = $$('.palavra-in', el);
    const noHeroi = !!el.closest('.heroi');
    const anim = {
      yPercent: 0,
      duration: 1.1,
      ease: 'expo.out',
      stagger: 0.05,
    };
    gsap.set(palavras, { yPercent: 115 });
    if (noHeroi) gsap.to(palavras, { ...anim, delay: 0.15 });
    else gsap.to(palavras, { ...anim, scrollTrigger: { trigger: el, start: 'top 88%' } });
  }

  for (const el of $$('[data-surgir]')) {
    const noHeroi = !!el.closest('.heroi');
    gsap.fromTo(
      el,
      { autoAlpha: 0, y: 26 },
      {
        autoAlpha: 1,
        y: 0,
        duration: 1,
        ease: 'power3.out',
        delay: noHeroi ? 0.55 + (el.classList.contains('heroi-acoes') ? 0.1 : 0) : 0,
        scrollTrigger: noHeroi ? undefined : { trigger: el, start: 'top 90%' },
      },
    );
  }

  // parágrafo da ideia: as palavras acendem conforme a rolagem
  for (const el of $$('[data-palavras]')) {
    // cada palavra vira um pedaço que acende; um <code> acende inteiro
    el.innerHTML = Array.from(el.childNodes)
      .map((n) =>
        n.nodeType === Node.TEXT_NODE
          ? (n.textContent ?? '').replace(/\s+/g, ' ').replace(/\S+/g, (p) => `<span class="pal-luz">${escapar(p)}</span>`)
          : `<span class="pal-luz">${(n as Element).outerHTML}</span>`,
      )
      .join('')
      .trim();
    gsap.to($$('.pal-luz', el), {
      opacity: 1,
      ease: 'none',
      stagger: 0.1,
      scrollTrigger: { trigger: el, start: 'top 78%', end: 'bottom 52%', scrub: 0.6 },
    });
  }

  for (const el of $$('[data-contar]')) {
    const fim = Number(el.dataset.contar);
    const obj = { v: 0 };
    el.textContent = '0';
    gsap.to(obj, {
      v: fim,
      duration: 1.6,
      ease: 'power2.out',
      scrollTrigger: { trigger: el, start: 'top 90%' },
      onUpdate: () => (el.textContent = Math.round(obj.v).toLocaleString('pt-BR')),
    });
  }
}

// ------------------------------------------------------------------ saídas do terminal

/** Cores de uma mensagem de erro do Gandr, linha a linha. */
function colorirDiagnostico(texto: string): string {
  return linhasDe(texto)
    .map((bruta) => {
      const l = escapar(bruta);
      let m: RegExpExecArray | null;
      if ((m = /^(erro\[E\d+\])(:.*)$/.exec(l))) return `<span class="tl"><span class="te-erro">${m[1]}</span><span class="te-forte">${m[2]}</span></span>`;
      if ((m = /^(aviso\[\w+\])(:.*)$/.exec(l))) return `<span class="tl"><span class="te-aviso">${m[1]}</span><span class="te-forte">${m[2]}</span></span>`;
      if ((m = /^(\s*--&gt;)(.*)$/.exec(l))) return `<span class="tl"><span class="te-sec">${m[1]}</span>${m[2]}</span>`;
      if ((m = /^(\s*\d+ \|)(.*)$/.exec(l))) return `<span class="tl"><span class="te-sec">${m[1]}</span><span class="te-forte">${m[2]}</span></span>`;
      if ((m = /^(\s*= )(sugestão:)(.*)$/.exec(l))) return `<span class="tl"><span class="te-sec">${m[1]}</span><span class="te-dica">${m[2]}</span>${m[3]}</span>`;
      if ((m = /^(\s*= )([\p{L} ]+:)(.*)$/u.exec(l))) return `<span class="tl"><span class="te-sec">${m[1]}${m[2]}</span>${m[3]}</span>`;
      if (/^\s*\|/.test(l)) {
        const r = l
          .replace(/^(\s*\|)/, '<span class="te-sec">$1</span>')
          .replace(/(\^+)/g, '<span class="te-marca">$1</span>')
          .replace(/(-{2,})/g, '<span class="te-sec">$1</span>');
        return `<span class="tl">${r}</span>`;
      }
      return `<span class="tl">${l}</span>`;
    })
    .join('\n');
}


// ------------------------------------------------------------------ herói: a classe sendo escrita

interface EventoDiagrama {
  linha: number;
  partes: string[];
}

/** Quando cada linha termina de ser digitada, que parte do diagrama aparece. */
function eventosDoDiagrama(codigo: string): EventoDiagrama[] {
  const ev: EventoDiagrama[] = [];
  let classe: string | null = null;
  let a = 0;
  let m = 0;
  linhasDe(codigo).forEach((l, i) => {
    const abre = /^classe (\w+)(?: herda (\w+))?/.exec(l);
    if (abre) {
      classe = abre[1];
      a = m = 0;
      ev.push({ linha: i, partes: abre[2] ? [classe, 'heranca'] : [classe] });
      return;
    }
    if (!classe) return;
    if (/^}/.test(l)) {
      classe = null;
      return;
    }
    if (/^ {4}(?:\w+\(|obter |definir )/.test(l)) ev.push({ linha: i, partes: [`${classe}.m${m++}`] });
    else if (/^ {4}(?:(?:protegido|privado|publico) )?\w+\s*:/.test(l)) ev.push({ linha: i, partes: [`${classe}.a${a++}`] });
  });
  return ev;
}

function iniciarHeroi() {
  const app = $('#app-heroi');
  const pre = $('.codigo-heroi', app);
  const diagrama = $('.app-diagrama', app);
  const saida = $('.saida', app);
  const executar = $('[data-executar]', app);
  const repetir = $<HTMLButtonElement>('.app-repetir', app);

  const texto = $<HTMLTextAreaElement>('.editor-texto', app);
  const moldura = $('.editor-moldura', app);
  const dica = $('.editor-dica', app);
  const tituloSaida = $('.app-saida-titulo', app);
  const rotuloExecutar = $('.executar-rotulo', executar);

  const diagramaOriginal = svgClasses(lerClasses(heroClasses), 360);
  diagrama.innerHTML = diagramaOriginal;
  const partes = (nome: string) => $$(`[data-parte="${nome}"]`, diagrama);
  let todasPartes = $$('[data-parte]', diagrama);
  let geracao = 0;
  const eventos = eventosDoDiagrama(heroErroCodigo);

  const alvoErro = linhasDe(heroErroCodigo);
  const alvoFinal = linhasDe(heroCodigo);
  const textoErro = alvoErro.join('\n');

  const desenhar = (doc: string[], cursor: { l: number; c: number } | null, marcar: { erro?: number } = {}) => {
    const atual = cursor?.l ?? -1;
    pre.innerHTML = doc
      .map((linha, i) => {
        const pedacos = tokenizar(linha, 'gandr')[0];
        const corpo = cursor && i === cursor.l ? htmlComCursor(pedacos, cursor.c) : blocoInterno(pedacos);
        const cls = ['ln', i === atual ? 'atual' : '', i === marcar.erro ? 'com-erro' : ''].filter(Boolean).join(' ');
        return `<span class="${cls}" data-n="${i + 1}">${corpo || ' '}</span>`;
      })
      .join('');
    // mantém a linha atual à vista
    const alvo = Math.max(0, (cursor?.l ?? marcar.erro ?? 0) - 9);
    const ln = pre.children[alvo] as HTMLElement | undefined;
    if (ln) {
      const top = ln.offsetTop - 14;
      if (Math.abs(pre.scrollTop - top) > 2) gsap.to(pre, { scrollTop: top, duration: 0.5, ease: 'power2.out', overwrite: true });
    }
  };
  const blocoInterno = (pedacos: ReturnType<typeof tokenizar>[0]) => {
    // mesmo HTML da linha, sem o cursor
    const h = htmlComCursor(pedacos, Infinity);
    return h.replace('<span class="cursor"></span>', '');
  };

  const mostrarParte = (nome: string, imediato = false) => {
    const els = partes(nome);
    if (nome === 'heranca') {
      const traco = $$('.d-traco', els[0]);
      if (imediato) {
        gsap.set(els, { autoAlpha: 1 });
        gsap.set(traco, { strokeDashoffset: 0 });
        return;
      }
      gsap.set(els, { autoAlpha: 1 });
      gsap.fromTo(traco, { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 0.7, ease: 'power2.inOut' });
      gsap.fromTo($$('.d-seta-oca, .d-rotulo', els[0]), { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.3, delay: 0.55 });
      return;
    }
    if (imediato) {
      gsap.set(els, { autoAlpha: 1, x: 0, scale: 1 });
      return;
    }
    const caixa = !nome.includes('.');
    gsap.fromTo(
      els,
      caixa ? { autoAlpha: 0, scale: 0.94, transformOrigin: '50% 0%' } : { autoAlpha: 0, x: -8 },
      caixa
        ? { autoAlpha: 1, scale: 1, duration: 0.55, ease: 'back.out(1.5)' }
        : { autoAlpha: 1, x: 0, duration: 0.4, ease: 'power3.out' },
    );
  };

  const apertar = async () => {
    executar.classList.add('apertado');
    await espera(260);
    executar.classList.remove('apertado');
  };

  const estadoFinal = () => {
    desenhar(alvoFinal, null);
    pre.scrollTop = 0;
    todasPartes.forEach((p) => p.dataset.parte && mostrarParte(p.dataset.parte, true));
    saida.innerHTML = `<span class="saida-ok">${escapar(heroSaida.trim())}</span>`;
  };

  // ---------------------------------------------- editor que roda o Gandr em WebAssembly

  let editando = false;
  let rodando = false;
  let aquecido = false;
  let linhaErro: number | undefined;
  let ultimoDiagrama = diagramaOriginal;
  let pedidoDiagrama = 0;
  let esperaDiagrama = 0;

  // abas de arquivos: cada exemplo guarda o que o visitante escreveu nele
  const projetoNome = $('.app-projeto-nome', app);
  const abas = $$<HTMLButtonElement>('.app-arquivo', app);
  const EXEMPLOS_HEROI: Record<string, { projeto: string; codigo: () => string }> = {
    conta: { projeto: 'banco', codigo: () => alvoFinal.join('\n') },
    animais: { projeto: 'exemplos', codigo: () => exemploAnimais.trimEnd() },
    notas: { projeto: 'exemplos', codigo: () => exemploNotas.trimEnd() },
    hanoi: { projeto: 'exemplos', codigo: () => exemploHanoi.trimEnd() },
    palavras: { projeto: 'exemplos', codigo: () => exemploPalavras.trimEnd() },
  };
  const rascunhos = new Map<string, string>();
  let arquivoAtual = 'conta';
  const nomeArquivo = () => `${arquivoAtual}.gandr`;
  const marcarAba = (id: string) => {
    arquivoAtual = id;
    for (const a of abas) {
      const ativa = a.dataset.arquivo === id;
      a.classList.toggle('ativo', ativa);
      a.setAttribute('aria-selected', String(ativa));
    }
    projetoNome.textContent = EXEMPLOS_HEROI[id].projeto;
  };

  const aquecerUmaVez = () => {
    if (aquecido) return;
    aquecido = true;
    aquecer();
  };

  const desenharEdicao = () => {
    const doc = tokenizar(texto.value, 'gandr');
    pre.innerHTML = doc
      .map((pedacos, i) => {
        const cls = i === linhaErro ? 'ln com-erro' : 'ln';
        return `<span class="${cls}" data-n="${i + 1}">${blocoInterno(pedacos) || ' '}</span>`;
      })
      .join('');
    pre.scrollTop = texto.scrollTop;
    pre.scrollLeft = texto.scrollLeft;
  };

  const entrarEdicao = (codigo: string) => {
    geracao++; // para a demonstração, se ainda estiver rodando
    gsap.killTweensOf(pre);
    editando = true;
    app.classList.add('editavel');
    texto.hidden = false;
    dica.hidden = false;
    repetir.hidden = movimentoReduzido;
    if (texto.value !== codigo) texto.value = codigo;
    linhaErro = undefined;
    desenharEdicao();
    todasPartes.forEach((p) => p.dataset.parte && mostrarParte(p.dataset.parte, true));
  };

  const sairEdicao = () => {
    if (rodando) parar();
    execucaoAtual++; // a execução parada não escreve mais nada
    marcarBotao(false);
    rascunhos.delete('conta');
    marcarAba('conta');
    editando = false;
    pedidoDiagrama++;
    app.classList.remove('editavel');
    texto.hidden = true;
    dica.hidden = true;
    texto.value = '';
    tituloSaida.textContent = 'Saída do programa';
    diagrama.classList.remove('desatualizado');
    diagrama.innerHTML = diagramaOriginal;
    ultimoDiagrama = diagramaOriginal;
    todasPartes = $$('[data-parte]', diagrama);
  };

  /** Diagrama de classes do código do editor, feito pelo próprio Gandr (UML 2.5). */
  async function atualizarDiagrama(codigo: string) {
    const meu = ++pedidoDiagrama;
    const r = await classesDoGandr(codigo);
    if (meu !== pedidoDiagrama || !editando || !r) return;
    if (!r.compilou || !r.diagrama) {
      diagrama.classList.add('desatualizado');
      return;
    }
    diagrama.classList.remove('desatualizado');
    const nos = r.diagrama.nos.filter((n) => Array.isArray(n.secoes));
    let novo: string;
    if (!nos.length) {
      novo = '<p class="diagrama-vazio">Sem classes neste código. O diagrama aparece quando houver uma <code>classe</code>.</p>';
    } else {
      const porId = new Map(nos.map((n) => [n.id, n]));
      const herancas: [string, string][] = r.diagrama.ligacoes
        .filter((l) => l.tipo === 'heranca' && porId.has(l.de) && porId.has(l.para))
        .map((l) => [porId.get(l.para)!.nome, porId.get(l.de)!.nome]);
      // mães antes das filhas, para a seta de herança subir
      const ordem: typeof nos = [];
      const visitar = (n: (typeof nos)[number]) => {
        if (ordem.includes(n)) return;
        for (const [mae, filha] of herancas) {
          const m = nos.find((x) => x.nome === mae);
          if (filha === n.nome && m && m !== n) visitar(m);
        }
        if (!ordem.includes(n)) ordem.push(n);
      };
      nos.forEach(visitar);
      const classes: ClasseUml[] = ordem.map((n) => ({
        nome: n.nome,
        atributos: (n.secoes[0] ?? []).map((m) => ({ texto: m.texto })),
        metodos: (n.secoes[1] ?? []).map((m) => ({ texto: m.texto })),
      }));
      novo = svgClasses({ classes, herancas }, 360);
    }
    if (novo === ultimoDiagrama) return;
    ultimoDiagrama = novo;
    diagrama.innerHTML = novo;
    todasPartes = $$('[data-parte]', diagrama);
    if (!movimentoReduzido) gsap.fromTo(diagrama.firstElementChild, { autoAlpha: 0.35 }, { autoAlpha: 1, duration: 0.35 });
  }

  const marcarBotao = (agora: boolean) => {
    rodando = agora;
    executar.classList.toggle('rodando', agora);
    rotuloExecutar.textContent = agora ? 'Parar' : 'Executar';
  };

  const duracao = (ms: number) => (ms < 1 ? 'menos de 1 ms' : `${Math.round(ms).toLocaleString('pt-BR')} ms`);

  let execucaoAtual = 0;
  async function executarDeVerdade() {
    const codigo = texto.value;
    const minha = ++execucaoAtual;
    marcarBotao(true);
    const primeira = !aquecido;
    aquecido = true;
    const aviso = setTimeout(() => {
      saida.innerHTML = `<span class="apagado">${primeira ? 'Carregando o Gandr no navegador...' : 'Rodando...'}</span>`;
    }, 120);
    const r = await executarNoGandr(codigo);
    clearTimeout(aviso);
    // outra execução começou depois desta (troca de aba): esta não mostra nada
    if (minha !== execucaoAtual) return;
    marcarBotao(false);
    if (r.parado) {
      saida.innerHTML = '<span class="apagado">Programa parado.</span>';
      tituloSaida.textContent = 'Saída do programa';
      return;
    }
    if (!r.execucao) {
      saida.innerHTML = '<span class="te-erro">Não consegui carregar o Gandr neste navegador.</span>';
      return;
    }
    const e = r.execucao;
    const erros = e.diagnosticos.filter((d) => d.severidade === 'erro');
    const linha = erros[0]?.linha ?? e.erro?.linha ?? null;
    linhaErro = linha ? linha - 1 : undefined;
    desenharEdicao();
    const diagnosticos = e.diagnosticos.length ? formatarDiagnosticos(e.diagnosticos, codigo, nomeArquivo()) : '';
    if (!e.compilou) {
      const n = erros.length;
      const resumo = `${n} ${n === 1 ? 'erro encontrado' : 'erros encontrados'}; o programa não foi executado.`;
      saida.innerHTML = colorirDiagnostico(`${diagnosticos}\n\n${resumo}`);
      tituloSaida.textContent = 'Saída do programa';
    } else {
      const escrito = e.saida.replace(/\n$/, '');
      let html = escrito ? `<span class="saida-ok">${escapar(escrito)}</span>` : '<span class="apagado">O programa não escreveu nada.</span>';
      if (diagnosticos) html += `\n\n${colorirDiagnostico(diagnosticos)}`;
      saida.innerHTML = html;
      tituloSaida.textContent = `Saída do programa, em ${duracao(r.ms ?? 0)}`;
    }
    saida.scrollTop = 0;
    if (!movimentoReduzido) gsap.fromTo(saida, { autoAlpha: 0.3, y: 4 }, { autoAlpha: 1, y: 0, duration: 0.3, ease: 'power2.out' });
    void atualizarDiagrama(codigo);
  }

  const inserir = (t: string) => {
    // execCommand mantém o desfazer (Ctrl+Z) do navegador
    if (!document.execCommand('insertText', false, t)) {
      texto.setRangeText(t, texto.selectionStart, texto.selectionEnd, 'end');
      texto.dispatchEvent(new Event('input'));
    }
  };

  texto.addEventListener('keydown', (ev) => {
    if ((ev.ctrlKey || ev.metaKey) && ev.key === 'Enter') {
      ev.preventDefault();
      executar.click();
    } else if (ev.key === 'Escape') {
      texto.blur();
    } else if (ev.key === 'Tab' && !ev.shiftKey && !ev.ctrlKey && !ev.altKey && !ev.metaKey) {
      ev.preventDefault();
      inserir('    ');
    } else if (ev.key === 'Enter' && !ev.shiftKey && !ev.ctrlKey && !ev.altKey && !ev.metaKey) {
      const ini = texto.selectionStart;
      const antes = texto.value.slice(0, ini);
      const linhaAtual = antes.slice(antes.lastIndexOf('\n') + 1);
      let recuo = /^ */.exec(linhaAtual)![0];
      if (/[{(\[]\s*$/.test(linhaAtual)) recuo += '    ';
      ev.preventDefault();
      inserir(`\n${recuo}`);
    }
  });
  texto.addEventListener('input', () => {
    linhaErro = undefined;
    desenharEdicao();
    if (!aquecido) return;
    clearTimeout(esperaDiagrama);
    esperaDiagrama = window.setTimeout(() => atualizarDiagrama(texto.value), 450);
  });
  texto.addEventListener('scroll', () => {
    pre.scrollTop = texto.scrollTop;
    pre.scrollLeft = texto.scrollLeft;
  });
  texto.addEventListener('focus', aquecerUmaVez);
  moldura.addEventListener('pointerdown', () => {
    if (editando) return;
    entrarEdicao(alvoFinal.join('\n'));
    // a saída da demonstração interrompida passa a ser a do código final
    saida.innerHTML = `<span class="saida-ok">${escapar(heroSaida.trim())}</span>`;
    requestAnimationFrame(() => texto.focus());
  });

  for (const aba of abas) {
    aba.addEventListener('click', () => {
      const id = aba.dataset.arquivo!;
      if (editando && id === arquivoAtual) return;
      if (rodando) parar();
      if (editando) rascunhos.set(arquivoAtual, texto.value);
      marcarAba(id);
      entrarEdicao(rascunhos.get(id) ?? EXEMPLOS_HEROI[id].codigo());
      texto.scrollTop = 0;
      pre.scrollTop = 0;
      tituloSaida.textContent = 'Saída do programa';
      void executarDeVerdade();
    });
  }

  executar.addEventListener('click', () => {
    if (rodando) {
      parar();
      return;
    }
    if (!editando) entrarEdicao(alvoFinal.join('\n'));
    void executarDeVerdade();
  });

  if (movimentoReduzido) {
    estadoFinal();
    entrarEdicao(alvoFinal.join('\n'));
    return;
  }

  async function rodar() {
    if (editando) sairEdicao();
    const g = ++geracao;
    const vivo = () => g === geracao;
    repetir.hidden = true;
    gsap.set(todasPartes, { autoAlpha: 0 });
    saida.innerHTML = '<span class="apagado">Nenhuma execução ainda.</span>';
    pre.scrollTop = 0;
    desenhar([''], { l: 0, c: 0 });
    await espera(500);

    // 1. digitação, com o diagrama acompanhando
    const porSegundo = 92;
    let n = 0;
    let proxEvento = 0;
    let linhaAnterior = 0;
    let pausaAte = 0;
    await new Promise<void>((pronto) => {
      let antes = performance.now();
      const passo = (agora: number) => {
        if (!vivo()) return pronto();
        const dt = Math.min(64, agora - antes);
        antes = agora;
        if (agora >= pausaAte) {
          n += (dt / 1000) * porSegundo;
          // indentação entra de uma vez
          let i = Math.floor(n);
          while (i < textoErro.length && textoErro[i] === ' ' && (i === 0 || textoErro[i - 1] === '\n' || textoErro[i - 1] === ' ')) i++;
          if (i > Math.floor(n)) n = i;
        }
        const k = Math.min(textoErro.length, Math.floor(n));
        const doc = textoErro.slice(0, k).split('\n');
        const l = doc.length - 1;
        if (l > linhaAnterior) {
          // terminou a linha anterior: solta as partes do diagrama dessa linha
          for (let x = linhaAnterior; x < l; x++) {
            while (proxEvento < eventos.length && eventos[proxEvento].linha === x) {
              eventos[proxEvento].partes.forEach((p) => mostrarParte(p));
              proxEvento++;
            }
          }
          pausaAte = agora + (doc[l - 1] === '' ? 170 : 70);
          linhaAnterior = l;
        }
        desenhar(doc, { l, c: doc[l].length });
        if (k >= textoErro.length) return pronto();
        requestAnimationFrame(passo);
      };
      requestAnimationFrame(passo);
    });
    if (!vivo()) return;

    // 2. roda e o Gandr recusa: `saldo` é protegido
    await espera(650);
    if (!vivo()) return;
    await apertar();
    if (!vivo()) return;
    const ultima = alvoErro.length - 1;
    desenhar(alvoErro, null, { erro: ultima });
    saida.innerHTML = colorirDiagnostico(heroErroSaida);
    gsap.fromTo($$('.tl', saida), { autoAlpha: 0, y: 4 }, { autoAlpha: 1, y: 0, stagger: 0.035, duration: 0.3 });
    await espera(2900);
    if (!vivo()) return;

    // 3. troca `saldo` por `extrato` na última linha
    const de = alvoErro[ultima];
    const para = alvoFinal[ultima];
    let ini = 0;
    while (ini < de.length && de[ini] === para[ini]) ini++;
    let fimDe = de.length;
    let fimPara = para.length;
    while (fimDe > ini && fimPara > ini && de[fimDe - 1] === para[fimPara - 1]) {
      fimDe--;
      fimPara--;
    }
    const doc = [...alvoErro];
    const sufixo = de.slice(fimDe);
    for (let c = fimDe; c >= ini; c--) {
      if (!vivo()) return;
      doc[ultima] = de.slice(0, c) + sufixo;
      desenhar(doc, { l: ultima, c });
      await espera(c === fimDe ? 380 : 55);
    }
    await espera(200);
    const novo = para.slice(ini, fimPara);
    for (let c = 1; c <= novo.length; c++) {
      if (!vivo()) return;
      doc[ultima] = para.slice(0, ini) + novo.slice(0, c) + sufixo;
      desenhar(doc, { l: ultima, c: ini + c });
      await espera(70);
    }
    if (doc.join('\n') !== alvoFinal.join('\n')) desenhar(alvoFinal, { l: ultima, c: fimPara });

    // 4. roda de novo
    await espera(700);
    if (!vivo()) return;
    await apertar();
    if (!vivo()) return;
    desenhar(alvoFinal, null);
    saida.innerHTML = `<span class="saida-ok">${escapar(heroSaida.trim())}</span>`;
    gsap.fromTo(saida.firstElementChild, { autoAlpha: 0, y: 6 }, { autoAlpha: 1, y: 0, duration: 0.45, ease: 'power3.out' });
    await espera(600);
    if (vivo()) {
      entrarEdicao(alvoFinal.join('\n'));
      gsap.fromTo([repetir, dica], { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.4 });
    }
  }

  repetir.addEventListener('click', () => rodar());

  // entrada do aplicativo
  gsap.fromTo(
    app,
    { autoAlpha: 0, y: 70, rotateX: 16 },
    { autoAlpha: 1, y: 0, rotateX: 0, duration: 1.6, ease: 'expo.out', delay: 0.35 },
  );
  gsap.to('.heroi-palco', {
    yPercent: -5,
    ease: 'none',
    scrollTrigger: { trigger: '.heroi-palco', start: 'top 70%', end: 'bottom top', scrub: true },
  });

  // só começa quando o aplicativo está à vista
  const obs = new IntersectionObserver(
    (entradas) => {
      if (entradas.some((e) => e.isIntersecting)) {
        obs.disconnect();
        setTimeout(() => editando || rodar(), 900);
      }
    },
    { threshold: 0.35 },
  );
  obs.observe(app);
}

// ------------------------------------------------------------------ história: busca, classes, pilha, erro

const LINHAS_FLUXO: Record<string, number[]> = {
  n0: [1],
  n1: [2, 3],
  n2: [4],
  n3: [5],
  n4: [6],
  n5: [6],
  n6: [7],
  n7: [7],
  n8: [8],
  n9: [10],
  n10: [13],
};
const EXECUCAO_BUSCA: [string, string][] = [
  ['n0', 'v = [2, 5, 8, 12, 16, 23, 38], alvo = 23'],
  ['n1', 'inicio = 0, fim = 6'],
  ['n2', '0 <= 6, sim'],
  ['n3', 'meio = 3'],
  ['n4', 'v[3] é 12, não é 23'],
  ['n6', '12 < 23, sim'],
  ['n7', 'inicio = 4'],
  ['n2', '4 <= 6, sim'],
  ['n3', 'meio = 5'],
  ['n4', 'v[5] é 23'],
  ['n5', 'retorna 5'],
  ['n10', 'saída: 5'],
];


// ------------------------------------------------------------------ do código ao diagrama

/** Acende as linhas pelo número que o editor mostra (data-n) e rola até elas. */
function marcar(pre: HTMLElement, linhas: number[]) {
  let primeira: HTMLElement | null = null;
  for (const ln of $$('.ln', pre)) {
    const acesa = linhas.includes(Number(ln.dataset.n));
    ln.classList.toggle('atual', acesa);
    if (acesa && !primeira) primeira = ln;
  }
  if (primeira && pre.scrollHeight > pre.clientHeight) {
    const alvo = primeira.offsetTop - pre.clientHeight / 2 + primeira.offsetHeight;
    pre.scrollTo({ top: Math.max(0, alvo), behavior: movimentoReduzido ? 'auto' : 'smooth' });
  }
}

/** Um pedaço do código voa da linha até a parte do diagrama que ele vira. */
function voar(origem: Element | null, destino: Element | null) {
  if (!origem || !destino || movimentoReduzido) return;
  const a = origem.getBoundingClientRect();
  const b = destino.getBoundingClientRect();
  if (!a.width || !b.width) return;
  const voo = document.createElement('span');
  voo.className = 'voo';
  voo.textContent = (origem.textContent ?? '').trim().replace(/\s*\{$/, '').replace(/;$/, '');
  voo.style.left = `${a.left + 52}px`;
  voo.style.top = `${a.top}px`;
  document.body.append(voo);
  const dx = b.left - a.left - 52;
  const dy = b.top - a.top + (b.height - a.height) / 2;
  gsap
    .timeline({ onComplete: () => voo.remove() })
    .fromTo(voo, { autoAlpha: 0, scale: 0.96 }, { autoAlpha: 1, scale: 1, duration: 0.12 })
    .to(voo, { x: dx, y: dy, duration: 0.55, ease: 'power3.inOut' })
    .to(voo, { autoAlpha: 0, duration: 0.18 }, '-=0.12');
}

const numBR = (n: number) => n.toLocaleString('pt-BR');

/** Linhas do teste de mesa a partir do que `gandr rastrear` escreveu. */
function lerRastro(texto: string) {
  const linhas: { linha: number; nome: string; valor: string; frase: string }[] = [];
  for (const l of linhasDe(texto)) {
    const m = /^\d+\. linha (\d+): (.*)$/.exec(l);
    if (!m) continue;
    const criou = /^criou a variável `(\w+)` com (.+)$/.exec(m[2]);
    const mudou = /^a variável `(\w+)` passou de .+ para (.+)$/.exec(m[2]);
    const v = criou ?? mudou;
    if (v) linhas.push({ linha: Number(m[1]), nome: v[1], valor: v[2], frase: `linha ${m[1]}: ${m[2]}` });
  }
  return linhas;
}

/** As duas tabelas de `contar operacoes`: tamanho, operações e a ordem estimada. */
function lerContagens(texto: string) {
  const series: { pontos: [number, number][]; ordem: string }[] = [];
  let atual: { pontos: [number, number][]; ordem: string } | null = null;
  for (const l of linhasDe(texto)) {
    if (l.startsWith('contar operações')) {
      atual = { pontos: [], ordem: '' };
      series.push(atual);
      continue;
    }
    const p = /^\s*(\d+)\s+(\d+)\s/.exec(l);
    if (p && atual) atual.pontos.push([Number(p[1]), Number(p[2])]);
    const o = /^ordem de crescimento estimada: (.*)$/.exec(l);
    if (o && atual) atual.ordem = o[1];
  }
  return series;
}

function svgBigO(texto: string): string {
  const series = lerContagens(texto);
  const W = 560;
  const H = 420;
  const m = { e: 84, d: 28, t: 28, b: 56 };
  const maxN = Math.max(...series.flatMap((s) => s.pontos.map((p) => p[0])));
  const maxV = Math.max(...series.flatMap((s) => s.pontos.map((p) => p[1])));
  const topoV = Math.ceil(maxV / 500000) * 500000;
  const x = (n: number) => m.e + (n / maxN) * (W - m.e - m.d);
  const y = (v: number) => H - m.b - (v / topoV) * (H - m.t - m.b);
  const partes: string[] = [];
  for (let v = 0; v <= topoV; v += 500000) {
    partes.push(`<g class="b-grade"><line x1="${m.e}" x2="${W - m.d}" y1="${y(v)}" y2="${y(v)}" /><text x="${m.e - 10}" y="${y(v) + 4}" text-anchor="end">${numBR(v)}</text></g>`);
  }
  for (const n of series[0]?.pontos.map((p) => p[0]) ?? []) {
    partes.push(`<text class="b-eixo" x="${x(n)}" y="${H - m.b + 22}" text-anchor="middle">${n}</text>`);
  }
  partes.push(`<text class="b-eixo b-titulo-eixo" x="${W - m.d}" y="${H - 8}" text-anchor="end">elementos no vetor</text>`);
  series.forEach((s, k) => {
    const d = s.pontos.map((p, i) => `${i ? 'L' : 'M'}${x(p[0]).toFixed(1)} ${y(p[1]).toFixed(1)}`).join(' ');
    const ultimo = s.pontos[s.pontos.length - 1];
    const rotulo = k === 0 ? 'vetor invertido' : 'vetor ordenado';
    partes.push(`<g class="b-serie b-serie-${k}" data-serie="${k}">
      <path class="b-linha" pathLength="1" d="${d}" />
      ${s.pontos
        .map(
          (p, i) =>
            `<g class="b-ponto" data-i="${i}"><circle cx="${x(p[0])}" cy="${y(p[1])}" r="4.5" />${
              k === 0 && i >= 2 ? `<text class="b-valor" x="${x(p[0]) - 10}" y="${y(p[1]) - 12}" text-anchor="end">${numBR(p[1])}</text>` : ''
            }</g>`,
        )
        .join('')}
      <text class="b-ordem" x="${x(ultimo[0]) - 8}" y="${y(ultimo[1]) - 30}" text-anchor="end">${rotulo}: ${escapar(s.ordem)}</text>
    </g>`);
  });
  // quanto as operações crescem quando o tamanho dobra (último trecho de cada série)
  const dobra = series.map((s) => {
    const [a, b] = s.pontos.slice(-2);
    return (b[1] / a[1]).toLocaleString('pt-BR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  });
  partes.push(`<g class="b-dobra">
    <text class="b-dobra-titulo" x="${m.e + 14}" y="${m.t + 18}">de 400 para 800 elementos</text>
    <text class="b-dobra-0" x="${m.e + 14}" y="${m.t + 42}">invertido: ×${dobra[0]}</text>
    <text class="b-dobra-1" x="${m.e + 14}" y="${m.t + 62}">ordenado: ×${dobra[1] ?? ''}</text>
  </g>`);
  return `<svg class="diagrama diagrama-bigo" viewBox="0 0 ${W} ${H}" role="img" aria-label="Operações da inserção: ${series
    .map((s, k) => `${k === 0 ? 'vetor invertido' : 'vetor ordenado'}, ${s.ordem}`)
    .join('; ')}">${partes.join('')}</svg>`;
}

function montarOficina() {
  const secao = document.querySelector<HTMLElement>('.oficina');
  if (!secao) return;
  const cenas = $$('.cena', secao);
  const capitulos = $$('.capitulo', secao);
  const desenho = (nome: string) => $(`[data-desenho="${nome}"]`, secao);
  const codigoDe = (i: number) => $('pre', cenas[i]);

  desenho('classes').innerHTML = svgClasses(lerClasses(contaClasses), 380);
  desenho('sequencia').innerHTML = svgSequencia(contaSequencia) + '<p class="figura-legenda"></p>';
  desenho('fluxo').innerHTML = svgFluxoBusca(buscaFluxo) + '<p class="figura-legenda"></p>';
  desenho('bigo').innerHTML = svgBigO(insercaoSaida);

  const rastro = lerRastro(arquivoDoComando('2-rastrear.resultado'));
  const nomes = [...new Set(rastro.map((r) => r.nome))];
  desenho('mesa').innerHTML = `
    <div class="mesa">
      <table class="mesa-tabela">
        <thead><tr><th>linha</th>${nomes.map((n) => `<th><code>${escapar(n)}</code></th>`).join('')}</tr></thead>
        <tbody>${(() => {
          const valores: Record<string, string> = {};
          return rastro
            .map((r) => {
              valores[r.nome] = r.valor;
              return `<tr><td>${r.linha}</td>${nomes
                .map((n) => `<td class="${n === r.nome ? 'mudou' : ''}">${escapar(valores[n] ?? '')}</td>`)
                .join('')}</tr>`;
            })
            .join('');
        })()}</tbody>
      </table>
      <p class="mesa-frase"><span class="mesa-cmd">$ gandr rastrear soma.gandr</span><span class="mesa-texto"></span></p>
    </div>`;

  // ---- uma linha do tempo por cena
  const ordemClasses: [string, number][] = [
    ['Conta', 3],
    ['Conta.a0', 4],
    ['Conta.a1', 5],
    ['Conta.m0', 7],
    ['Conta.m1', 11],
    ['Conta.m2', 16],
    ['heranca', 21],
    ['Poupanca', 21],
    ['Poupanca.a0', 22],
    ['Poupanca.m0', 24],
    ['Poupanca.m1', 29],
  ];
  const linhaDoCodigo = (pre: HTMLElement, n: number) => $(`.ln[data-n="${n}"]`, pre);

  const linhas: (() => gsap.core.Timeline)[] = [
    // classes
    () => {
      const f = desenho('classes');
      const pre = codigoDe(0);
      const tl = gsap.timeline({ paused: true });
      tl.set($$('[data-parte]', f), { autoAlpha: 0 }, 0);
      tl.call(() => marcar(pre, []), undefined, 0);
      let t = 0.2;
      for (const [nome, n] of ordemClasses) {
        const els = $$(`[data-parte="${nome}"]`, f);
        if (!els.length) continue;
        tl.call(
          () => {
            marcar(pre, [n]);
            if (nome !== 'heranca') voar(linhaDoCodigo(pre, n), nome.includes('.') ? els[0] : $('.d-nome', els[0]));
          },
          undefined,
          t,
        );
        const chega = t + 0.5;
        if (nome === 'heranca') {
          tl.set(els, { autoAlpha: 1 }, chega);
          tl.fromTo($$('.d-traco', els[0]), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 0.6, ease: 'power2.inOut' }, chega);
          tl.fromTo($$('.d-seta-oca, .d-rotulo', els[0]), { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.3 }, chega + 0.45);
          t += 0.5;
        } else if (!nome.includes('.')) {
          tl.fromTo(els, { autoAlpha: 0, y: 12 }, { autoAlpha: 1, y: 0, duration: 0.5, ease: 'power3.out' }, chega);
          t += 0.75;
        } else {
          tl.fromTo(els, { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.3 }, chega);
          t += 0.55;
        }
      }
      tl.call(() => marcar(pre, []), undefined, t + 0.8);
      return tl;
    },
    // sequência
    () => {
      const f = desenho('sequencia');
      const pre = codigoDe(1);
      const legenda = $('.figura-legenda', f);
      const tl = gsap.timeline({ paused: true });
      const linhasMsg = [34, 25, 35, 36, 37, 37];
      const textos = [
        'novo Poupanca("Ana", 0.01) cria o objeto p',
        'super.construtor(titular) roda o construtor da Conta',
        'p.depositar(150.0)',
        'p.renderJuros()',
        'p.extrato lê a propriedade',
        'a propriedade devolve "Ana: R$ 151,50"',
      ];
      const parts = $$('.s-part', f);
      tl.call(() => {
        marcar(pre, []);
        legenda.textContent = '';
      }, undefined, 0);
      tl.set([...$$('.s-msg', f), ...$$('.s-ativa', f), parts[1]], { autoAlpha: 0 }, 0);
      tl.fromTo(parts[0], { autoAlpha: 0, y: -10 }, { autoAlpha: 1, y: 0, duration: 0.45, ease: 'power3.out' }, 0.1);
      tl.fromTo($('.s-vida', parts[0]), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 0.8, ease: 'power2.inOut' }, 0.3);
      linhasMsg.forEach((n, i) => {
        const t = 0.9 + i * 1.05;
        const msg = $(`[data-msg="${i}"]`, f);
        if (!msg) return;
        tl.call(() => {
          marcar(pre, [n]);
          legenda.textContent = textos[i];
        }, undefined, t);
        tl.set(msg, { autoAlpha: 1 }, t);
        tl.fromTo($('.d-traco', msg), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 0.5, ease: 'power2.out' }, t);
        tl.fromTo($('.s-texto', msg), { autoAlpha: 0, y: 4 }, { autoAlpha: 1, y: 0, duration: 0.3 }, t + 0.25);
        if (i === 0) {
          tl.fromTo(parts[1], { autoAlpha: 0, scale: 0.9, transformOrigin: '50% 0%' }, { autoAlpha: 1, scale: 1, duration: 0.4, ease: 'back.out(1.6)' }, t + 0.4);
          tl.fromTo($('.s-vida', parts[1]), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 0.7, ease: 'power2.inOut' }, t + 0.6);
        }
        const barras = $$(`[data-ativa="${i}"]`, f);
        if (barras.length) {
          tl.fromTo(barras, { autoAlpha: 0, scaleY: 0, transformOrigin: '50% 0%' }, { autoAlpha: 1, scaleY: 1, duration: 0.45, ease: 'power2.out' }, t + 0.45);
        }
      });
      return tl;
    },
    // fluxograma
    () => {
      const f = desenho('fluxo');
      const pre = codigoDe(2);
      const legenda = $('.figura-legenda', f);
      const nos = $$('.d-no', f);
      const tl = gsap.timeline({ paused: true });
      tl.call(() => {
        nos.forEach((n) => n.classList.remove('aceso'));
        marcar(pre, []);
        legenda.textContent = '';
      }, undefined, 0);
      tl.fromTo(nos, { autoAlpha: 0, scale: 0.92, transformOrigin: '50% 50%' }, { autoAlpha: 1, scale: 1, stagger: 0.06, duration: 0.4, ease: 'back.out(1.6)' }, 0);
      tl.fromTo($$('.d-traco', f), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, stagger: 0.06, duration: 0.45, ease: 'power2.inOut' }, 0.15);
      tl.fromTo($$('.d-rotulo', f), { autoAlpha: 0 }, { autoAlpha: 1, stagger: 0.05, duration: 0.3 }, 0.5);
      EXECUCAO_BUSCA.forEach(([no, texto], k) => {
        tl.call(
          () => {
            nos.forEach((n) => n.classList.toggle('aceso', n.dataset.no === no));
            marcar(pre, LINHAS_FLUXO[no] ?? []);
            legenda.textContent = texto;
          },
          undefined,
          1.6 + k * 0.8,
        );
      });
      return tl;
    },
    // teste de mesa
    () => {
      const f = desenho('mesa');
      const pre = codigoDe(3);
      const linhasTab = $$('tbody tr', f);
      const frase = $('.mesa-texto', f);
      const tl = gsap.timeline({ paused: true });
      tl.set(linhasTab, { autoAlpha: 0 }, 0);
      tl.call(() => {
        marcar(pre, []);
        frase.textContent = '';
      }, undefined, 0);
      rastro.forEach((r, i) => {
        const t = 0.4 + i * 0.75;
        tl.call(() => {
          marcar(pre, [r.linha]);
          frase.textContent = r.frase.replace(/`/g, '');
        }, undefined, t);
        tl.fromTo(linhasTab[i], { autoAlpha: 0, y: -8 }, { autoAlpha: 1, y: 0, duration: 0.35, ease: 'power2.out' }, t);
        tl.fromTo($('.mudou', linhasTab[i]), { backgroundColor: 'rgba(52, 194, 127, 0.45)' }, { backgroundColor: 'rgba(52, 194, 127, 0)', duration: 0.9 }, t + 0.1);
      });
      tl.call(() => {
        marcar(pre, [5]);
        frase.textContent = 'o programa terminou';
      }, undefined, 0.4 + rastro.length * 0.75);
      return tl;
    },
    // Big O
    () => {
      const f = desenho('bigo');
      const pre = codigoDe(4);
      const tl = gsap.timeline({ paused: true });
      tl.call(() => marcar(pre, []), undefined, 0);
      tl.fromTo($$('.b-grade, .b-eixo', f), { autoAlpha: 0 }, { autoAlpha: 1, stagger: 0.03, duration: 0.3 }, 0);
      const series = $$('.b-serie', f);
      series.forEach((s, k) => {
        const t0 = 0.6 + k * 3;
        tl.call(() => marcar(pre, k === 0 ? [18, 19, 20] : [21, 22, 23]), undefined, t0);
        tl.set(s, { autoAlpha: 1 }, t0);
        tl.fromTo($('.b-linha', s), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 2, ease: 'power1.inOut' }, t0);
        $$('.b-ponto', s).forEach((p, i) => {
          tl.fromTo(p, { autoAlpha: 0, scale: 0.4, transformOrigin: '50% 50%' }, { autoAlpha: 1, scale: 1, duration: 0.3, ease: 'back.out(2)' }, t0 + i * 0.62);
        });
        tl.fromTo($('.b-ordem', s), { autoAlpha: 0, y: 6 }, { autoAlpha: 1, y: 0, duration: 0.4 }, t0 + 2.1);
      });
      tl.fromTo($$('.b-dobra text', f), { autoAlpha: 0, x: -6 }, { autoAlpha: 1, x: 0, stagger: 0.15, duration: 0.4 }, 6.8);
      tl.set(series, { autoAlpha: 0 }, 0);
      return tl;
    },
  ];

  const tls = linhas.map((f) => f());

  if (movimentoReduzido) {
    secao.classList.add('oficina-empilhada');
    cenas.forEach((c, i) => {
      capitulos[i].append(c);
      c.classList.add('ativa');
      tls[i].progress(1, false);
    });
    return;
  }

  const mm = gsap.matchMedia();
  mm.add('(min-width: 1081px)', () => {
    let ativa = -1;
    const barras = capitulos.map((c) => {
      const b = document.createElement('span');
      b.className = 'cap-barra';
      b.innerHTML = '<i></i>';
      $('button', c).append(b);
      return $('i', b);
    });
    const ativar = (i: number) => {
      if (i === ativa) return;
      const anterior = cenas[ativa];
      ativa = i;
      capitulos.forEach((c, k) => c.classList.toggle('ativo', k === i));
      tls.forEach((tl, k) => k !== i && tl.pause());
      if (anterior) gsap.to(anterior, { autoAlpha: 0, y: -14, duration: 0.3, ease: 'power2.in', onComplete: () => anterior.classList.remove('ativa') });
      const c = cenas[i];
      c.classList.add('ativa');
      gsap.fromTo(c, { autoAlpha: 0, y: 22 }, { autoAlpha: 1, y: 0, duration: 0.55, ease: 'power3.out', delay: anterior ? 0.15 : 0 });
      tls[i].restart(true);
    };
    const n = cenas.length;
    const st = ScrollTrigger.create({
      trigger: $('.oficina-palco', secao),
      start: 'top top',
      end: () => `+=${innerHeight * (n - 0.4)}`,
      pin: true,
      onUpdate: (self) => {
        const pos = self.progress * n;
        const i = Math.min(n - 1, Math.floor(pos));
        barras.forEach((b, k) => gsap.set(b, { scaleX: k < i ? 1 : k === i ? Math.min(1, pos - i) : 0 }));
        ativar(i);
      },
    });
    capitulos.forEach((c, i) => {
      $('button', c).addEventListener('click', () => {
        const alvo = st.start + ((i + 0.05) / n) * (st.end - st.start);
        if (lenis) lenis.scrollTo(alvo, { duration: 1.1 });
        else scrollTo({ top: alvo, behavior: 'smooth' });
      });
    });
    ativar(0);
    return () => {
      barras.forEach((b) => b.parentElement?.remove());
      cenas.forEach((c) => {
        c.classList.remove('ativa');
        gsap.set(c, { clearProps: 'all' });
      });
      capitulos.forEach((c) => c.classList.remove('ativo'));
      tls.forEach((tl) => tl.pause());
    };
  });
  mm.add('(max-width: 1080px)', () => {
    secao.classList.add('oficina-empilhada');
    cenas.forEach((c, i) => {
      capitulos[i].append(c);
      c.classList.add('ativa');
      ScrollTrigger.create({ trigger: c, start: 'top 70%', once: true, onEnter: () => tls[i].restart(true) });
    });
    return () => {
      secao.classList.remove('oficina-empilhada');
      const lugar = $('.oficina-cenas', secao);
      cenas.forEach((c) => {
        lugar.append(c);
        c.classList.remove('ativa');
      });
    };
  });
}

function realcarLinhas(pre: HTMLElement, linhas: number[]) {
  $$('.ln', pre).forEach((ln, i) => ln.classList.toggle('atual', linhas.includes(i + 1)));
}

function montarHistoria() {
  // código de cada painel
  for (const pre of $$('pre[data-trecho]')) {
    let codigo = TRECHOS[pre.dataset.trecho!] ?? arquivoDoComando(pre.dataset.trecho!);
    const de = Number(pre.dataset.de ?? 1);
    const ate = pre.dataset.ate ? Number(pre.dataset.ate) : undefined;
    if (de > 1 || ate) codigo = linhasDe(codigo).slice(de - 1, ate).join('\n');
    pre.innerHTML = blocoHtml(codigo, (pre.dataset.ling as Linguagem) ?? 'gandr');
    if (de > 1) $$('.ln', pre).forEach((ln, i) => (ln.dataset.n = String(i + de)));
  }

  const figura = (nome: string) => $(`[data-figura="${nome}"]`);
  const codigoDoPainel = (i: number) => $(`[data-painel="${i}"] pre`);

  // saída do polimorfismo
  figura('saida').innerHTML = `<pre class="terminal">${linhasDe(exemploAnimaisSaida)
    .map((l) => `<span class="tl">${escapar(l)}</span>`)
    .join('\n')}</pre>`;
  // pilha
  figura('pilha').innerHTML = `
    <div class="pilha">
      <div class="pilha-rotulo"></div>
      <div class="pilha-torre">
        ${[10, 20, 30, 40].map((v) => `<div class="pilha-item" data-valor="${v}">${v}</div>`).join('')}
      </div>
      <pre class="terminal">${escapar(pilhaSaida.replace(/\n$/, ''))}</pre>
    </div>`;
  // erro
  figura('erro').innerHTML = `<pre class="terminal">${colorirDiagnostico(idadeSaida)}</pre>`;

  const linhaTempo: Record<string, () => gsap.core.Timeline> = {
    saida: () => {
      const f = figura('saida');
      const pre = codigoDoPainel(0);
      const tl = gsap.timeline({ paused: true });
      tl.set($$('.tl', f), { autoAlpha: 0 }, 0);
      const marcas: [number[], number][] = [
        [[3, 4, 10], 0.2],
        [[17, 18, 19], 0.9],
        [[22, 23, 24], 1.5],
        [[27], 2.1],
        [[28, 29], 2.7],
      ];
      for (const [linhas, t] of marcas) tl.call(() => realcarLinhas(pre, linhas), undefined, t);
      tl.to($$('.tl', f), { autoAlpha: 1, stagger: 0.45, duration: 0.3 }, 2.9);
      tl.call(() => realcarLinhas(pre, []), undefined, 4.2);
      return tl;
    },
    pilha: () => {
      const f = figura('pilha');
      const pre = codigoDoPainel(1);
      const rotulo = $('.pilha-rotulo', f);
      const itens = $$('.pilha-item', f);
      const term = $('.terminal', f);
      const tl = gsap.timeline({ paused: true });
      tl.call(() => {
        itens.forEach((it) => it.classList.remove('topo-pilha'));
        rotulo.textContent = '';
        realcarLinhas(pre, []);
      });
      tl.set(itens, { autoAlpha: 0, y: -60, display: 'grid' }, 0);
      tl.set(term, { autoAlpha: 0 }, 0);
      itens.forEach((it, k) => {
        const t = 0.2 + k * 0.6;
        tl.call(() => {
          rotulo.textContent = `p.empilhar(${it.dataset.valor})`;
          realcarLinhas(pre, [5, 6, 7]);
          itens.forEach((x) => x.classList.toggle('topo-pilha', x === it));
        }, undefined, t);
        tl.to(it, { autoAlpha: 1, y: 0, duration: 0.5, ease: 'back.out(1.7)' }, t);
      });
      const tPop = 0.2 + 4 * 0.6 + 0.4;
      tl.call(() => {
        rotulo.textContent = 'p.desempilhar() devolve 40';
        realcarLinhas(pre, [8]);
      }, undefined, tPop);
      tl.to(itens[3], { y: -70, autoAlpha: 0, duration: 0.5, ease: 'power2.in' }, tPop + 0.15);
      tl.set(itens[3], { display: 'none' }, tPop + 0.65);
      tl.call(() => {
        itens.forEach((x) => x.classList.toggle('topo-pilha', x === itens[2]));
      }, undefined, tPop + 0.7);
      tl.call(() => {
        rotulo.textContent = 'desenhar(p)';
        realcarLinhas(pre, [9]);
      }, undefined, tPop + 1.3);
      tl.fromTo(term, { autoAlpha: 0, y: 10 }, { autoAlpha: 1, y: 0, duration: 0.5 }, tPop + 1.4);
      return tl;
    },
    erro: () => {
      const f = figura('erro');
      const pre = codigoDoPainel(2);
      const tl = gsap.timeline({ paused: true });
      tl.call(() => $$('.ln', pre).forEach((ln) => ln.classList.remove('com-erro')));
      tl.fromTo($$('.tl', f), { autoAlpha: 0, x: -6 }, { autoAlpha: 1, x: 0, stagger: 0.07, duration: 0.35, ease: 'power2.out' }, 0.1);
      tl.call(() => $$('.ln', pre)[1]?.classList.add('com-erro'), undefined, 0.3);
      return tl;
    },
  };

  const paineis = $$('.painel');
  const passos = $$('.passo');

  if (movimentoReduzido) {
    // estado final de cada figura, sem animação, cada painel ao lado do seu texto
    passos.forEach((passo, i) => passo.append(paineis[i]));
    paineis.forEach((p) => p.classList.add('ativo'));
    const itens = $$('.pilha-item', figura('pilha'));
    itens[3].style.display = 'none';
    itens[2].classList.add('topo-pilha');
    $('.pilha-rotulo', figura('pilha')).textContent = 'desenhar(p)';
    $$('.ln', codigoDoPainel(2))[1]?.classList.add('com-erro');
    return;
  }

  const linhas = paineis.map((p) => {
    const nome = $('[data-figura]', p).dataset.figura!;
    return linhaTempo[nome]();
  });

  const mm = gsap.matchMedia();
  mm.add('(min-width: 1081px)', () => {
    let ativo = -1;
    const visual = $('.historia-visual');
    const ativar = (i: number) => {
      if (i === ativo) return;
      const anterior = paineis[ativo];
      ativo = i;
      passos.forEach((p, k) => p.classList.toggle('ativo', k === i));
      if (anterior) {
        gsap.to(anterior, { autoAlpha: 0, y: -16, duration: 0.35, ease: 'power2.in', onComplete: () => anterior.classList.remove('ativo') });
      }
      linhas.forEach((tl, k) => k !== i && tl.pause());
      const p = paineis[i];
      p.classList.add('ativo');
      gsap.fromTo(p, { autoAlpha: 0, y: 24 }, { autoAlpha: 1, y: 0, duration: 0.6, ease: 'power3.out', delay: anterior ? 0.2 : 0 });
      linhas[i].restart(true);
    };
    passos.forEach((passo, i) => {
      ScrollTrigger.create({
        trigger: passo,
        start: 'top 55%',
        end: 'bottom 55%',
        onToggle: (st) => st.isActive && ativar(i),
      });
    });
    ScrollTrigger.create({
      trigger: visual.parentElement,
      start: 'top 70%',
      onEnter: () => ativo < 0 && ativar(0),
      onLeaveBack: () => {},
    });
    // linha de progresso ao lado dos passos
    const ol = $('.historia-passos');
    const prog = document.createElement('span');
    prog.className = 'progresso';
    ol.append(prog);
    gsap.to(prog, { scaleY: 1, ease: 'none', scrollTrigger: { trigger: ol, start: 'top 55%', end: 'bottom 55%', scrub: true } });
    return () => {
      prog.remove();
      paineis.forEach((p) => {
        p.classList.remove('ativo');
        gsap.set(p, { clearProps: 'all' });
      });
    };
  });
  mm.add('(max-width: 1080px)', () => {
    const visual = $('.historia-visual');
    passos.forEach((passo, i) => {
      passo.append(paineis[i]);
      ScrollTrigger.create({
        trigger: paineis[i],
        start: 'top 78%',
        onEnter: () => linhas[i].restart(true),
        onEnterBack: () => linhas[i].play(),
        onLeave: () => linhas[i].pause(),
      });
    });
    return () => {
      paineis.forEach((p) => visual.append(p));
      linhas.forEach((tl) => tl.pause());
    };
  });
}

// ------------------------------------------------------------------ lado a lado

interface LinhaDicionario {
  conceito: string;
  textos: [string, string, string];
  marcas: [string[], string[], string[]];
}

const EXEMPLOS: Record<
  string,
  { codigos: [string, string, string]; arquivos: [string, string, string]; dicionario: LinhaDicionario[] }
> = {
  busca: {
    codigos: [buscaGandr, buscaCs, buscaJava],
    arquivos: ['busca.gandr', 'Busca.cs', 'Busca.java'],
    dicionario: [
      { conceito: 'Função', textos: ['funcao buscaBinaria(...)', 'static int BuscaBinaria(...)', 'static int buscaBinaria(...)'], marcas: [['funcao', 'buscaBinaria'], ['static', 'BuscaBinaria'], ['static', 'buscaBinaria']] },
      { conceito: 'Inteiro', textos: ['inteiro', 'int', 'int'], marcas: [['inteiro'], ['int'], ['int']] },
      { conceito: 'Laço', textos: ['enquanto', 'while', 'while'], marcas: [['enquanto'], ['while'], ['while']] },
      { conceito: 'Decisão', textos: ['se, senao se, senao', 'if, else if, else', 'if, else if, else'], marcas: [['se', 'senao'], ['if', 'else'], ['if', 'else']] },
      { conceito: 'Divisão inteira', textos: ['/ entre inteiros', '/ entre int', '/ entre int'], marcas: [['/'], ['/'], ['/']] },
      { conceito: 'Tamanho do vetor', textos: ['tamanho(v)', 'v.Length', 'v.length'], marcas: [['tamanho'], ['Length'], ['length']] },
      { conceito: 'Devolver o valor', textos: ['retorna', 'return', 'return'], marcas: [['retorna'], ['return'], ['return']] },
      { conceito: 'Escrever na tela', textos: ['escreva', 'Console.WriteLine', 'System.out.println'], marcas: [['escreva'], ['Console', 'WriteLine'], ['System', 'out', 'println']] },
      { conceito: 'Fim do comando', textos: ['fim da linha', ';', ';'], marcas: [[], [';'], [';']] },
    ],
  },
  conta: {
    codigos: [contaGandr, contaCs, contaJava],
    arquivos: ['conta.gandr', 'Conta.cs', 'Main.java'],
    dicionario: [
      { conceito: 'Classe', textos: ['classe', 'class', 'class'], marcas: [['classe'], ['class'], ['class']] },
      { conceito: 'Herança', textos: ['herda', ':', 'extends'], marcas: [['herda'], [':'], ['extends']] },
      { conceito: 'Campo protegido', textos: ['protegido', 'protected', 'protected'], marcas: [['protegido'], ['protected'], ['protected']] },
      { conceito: 'O próprio objeto', textos: ['isto', 'this', 'this'], marcas: [['isto'], ['this'], ['this']] },
      { conceito: 'Construtor da mãe', textos: ['super.construtor(...)', 'base(...)', 'super(...)'], marcas: [['super'], ['base'], ['super']] },
      { conceito: 'Criar objeto', textos: ['novo', 'new', 'new'], marcas: [['novo'], ['new'], ['new']] },
      { conceito: 'Propriedade de leitura', textos: ['obter extrato', 'Extrato { get }', 'getExtrato()'], marcas: [['obter'], ['get'], ['getExtrato']] },
      { conceito: 'Lançar erro', textos: ['falhar', 'throw', 'throw'], marcas: [['falhar'], ['throw'], ['throw']] },
      { conceito: 'Texto com valores', textos: ['"${x}"', '$"{x}"', 'String.format'], marcas: [['int:${'], ['int:{'], ['format']] },
    ],
  },
};

function montarLado() {
  const pres = (['gandr', 'csharp', 'java'] as const).map((l) => $(`pre[data-lado="${l}"]`));
  const arquivos = (['gandr', 'csharp', 'java'] as const).map((l) => $(`[data-arquivo="${l}"]`));
  const tbody = $('.dicionario tbody');
  const abas = $$<HTMLButtonElement>('.lado-abas button');
  const lings: Linguagem[] = ['gandr', 'csharp', 'java'];

  const limpar = () => {
    pres.forEach((p) => $$('.marcado', p).forEach((s) => s.classList.remove('marcado')));
    $$('tr.ativa', tbody).forEach((t) => t.classList.remove('ativa'));
  };
  const marcar = (linha: LinhaDicionario, tr: HTMLElement) => {
    limpar();
    tr.classList.add('ativa');
    pres.forEach((pre, k) => {
      const alvos = linha.marcas[k];
      if (!alvos.length) return;
      for (const s of $$('span[class^="t-"]', pre)) {
        const t = s.textContent ?? '';
        const ok = alvos.some((a) => {
          const m = /^(\w+):(.+)$/.exec(a);
          return m ? s.classList.contains(`t-${m[1]}`) && t === m[2] : t === a;
        });
        if (ok) s.classList.add('marcado');
      }
    });
  };

  const mostrar = (nome: string, animar: boolean) => {
    const ex = EXEMPLOS[nome];
    abas.forEach((b) => b.setAttribute('aria-selected', String(b.dataset.exemplo === nome)));
    pres.forEach((p, k) => (p.innerHTML = blocoHtml(ex.codigos[k], lings[k])));
    arquivos.forEach((a, k) => (a.textContent = ex.arquivos[k]));
    tbody.innerHTML = ex.dicionario
      .map(
        (d, i) =>
          `<tr tabindex="0" data-i="${i}" class="${d.marcas.every((m) => m.length) ? '' : ''}"><td>${escapar(d.conceito)}</td>${d.textos
            .map((t) => `<td><code>${escapar(t)}</code></td>`)
            .join('')}</tr>`,
      )
      .join('');
    $$<HTMLTableRowElement>('tr', tbody).forEach((tr) => {
      const linha = ex.dicionario[Number(tr.dataset.i)];
      const on = () => marcar(linha, tr);
      tr.addEventListener('mouseenter', on);
      tr.addEventListener('focus', on);
      tr.addEventListener('click', on);
      tr.addEventListener('mouseleave', limpar);
      tr.addEventListener('blur', limpar);
    });
    if (animar && !movimentoReduzido) {
      gsap.fromTo(
        pres.map((p) => $$('.ln', p)).flat(),
        { autoAlpha: 0, y: 6 },
        { autoAlpha: 1, y: 0, duration: 0.4, stagger: 0.006, ease: 'power2.out' },
      );
      gsap.fromTo($$('tr', tbody), { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.4, stagger: 0.03 });
    }
    ScrollTrigger.refresh();
  };

  abas.forEach((b) => b.addEventListener('click', () => mostrar(b.dataset.exemplo!, true)));
  // setas do teclado entre as abas
  $('.lado-abas').addEventListener('keydown', (e) => {
    const k = (e as KeyboardEvent).key;
    if (k !== 'ArrowLeft' && k !== 'ArrowRight') return;
    const i = abas.findIndex((b) => b.getAttribute('aria-selected') === 'true');
    const j = (i + (k === 'ArrowRight' ? 1 : -1) + abas.length) % abas.length;
    abas[j].focus();
    mostrar(abas[j].dataset.exemplo!, true);
  });
  mostrar('busca', false);
}

// ------------------------------------------------------------------ ferramentas

function montarFerramentas() {
  trocarCapturas();
  if (movimentoReduzido) return;
  const janela = $('.trilho-janela');
  const trilho = $('.trilho');
  const telas = $$('.trilho .tela');
  const mm = gsap.matchMedia();
  mm.add('(min-width: 861px)', () => {
    const distancia = () => Math.max(0, trilho.scrollWidth - window.innerWidth);
    const tween = gsap.to(trilho, {
      x: () => -distancia(),
      ease: 'none',
      scrollTrigger: {
        trigger: janela,
        start: () => (janela.offsetHeight < window.innerHeight ? 'center center' : 'top top'),
        end: () => `+=${distancia()}`,
        pin: true,
        scrub: 0.7,
        invalidateOnRefresh: true,
      },
    });
    telas.forEach((t) => {
      gsap.fromTo(
        $('img', t),
        { scale: 1.08 },
        {
          scale: 1,
          ease: 'none',
          scrollTrigger: { trigger: t, containerAnimation: tween, start: 'left right', end: 'center center', scrub: true },
        },
      );
    });
  });
  mm.add('(max-width: 860px)', () => {
    telas.forEach((t) => {
      gsap.fromTo(t, { autoAlpha: 0, y: 40 }, { autoAlpha: 1, y: 0, duration: 0.9, ease: 'power3.out', scrollTrigger: { trigger: t, start: 'top 88%' } });
    });
  });
}

// ------------------------------------------------------------------ desempenho

// benchmarks/comparar.py --rodadas 5, 18/12/2026, Gandr da main (registradores, valores de 16 bytes e
// compilação nativa ligada, o padrão), Python 3.13 e OpenJDK 21 (o tempo do Java conta subir a JVM):
// [programa, Python (ms), Java (ms), Gandr (ms)], menor tempo de 5 execuções, em ordem de Gandr / Python.
const MEDIDAS: [string, number, number, number][] = [
  ['laco_enquanto', 702, 49, 18],
  ['laco_numerico', 578, 49, 19],
  ['fibonacci', 101, 42, 13],
  ['ordenacao', 442, 107, 90],
  ['poo_campos', 139, 48, 29],
  ['poo_metodos', 145, 44, 31],
  ['funcoes', 149, 120, 71],
  ['dicionarios', 362, 186, 182],
  ['textos', 115, 266, 77],
  ['coletor', 195, 77, 338],
  ['estruturas', 145, 118, 356],
];

// A corrida: cada barra cresce no tempo real que o programa levou. Gandr, Python
// e Java saem juntos, e cada barra para quando o seu programa termina.
function montarDesempenho() {
  const max = Math.max(...MEDIDAS.map((m) => Math.max(m[1], m[2], m[3])));
  const fmt = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 0 });
  const vezes = (a: number, b: number) => {
    const r = a / b;
    return r >= 10 ? String(Math.floor(r)) : r.toLocaleString('pt-BR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  };
  const comparar = (outra: string, t: number, g: number) => {
    if (Math.abs(t - g) / Math.max(t, g) < 0.05) return `<span class="barra-lento">empata com o ${outra}</span>`;
    return g < t
      ? `<strong>${vezes(t, g)}x</strong> mais rápido que o ${outra}`
      : `<span class="barra-lento">${vezes(g, t)}x mais lento que o ${outra}</span>`;
  };
  const final = (py: number, jv: number, g: number) =>
    `<span class="barra-ms"><span class="sr">Python </span>${fmt(py)} / <span class="sr">Java </span>${fmt(jv)} / <span class="sr">Gandr </span>${fmt(g)} ms</span>` +
    `<span>${comparar('Python', py, g)}</span><span>${comparar('Java', jv, g)}</span>`;
  const caixa = $('.barras');
  caixa.innerHTML = MEDIDAS.map(
    ([nome, py, jv, g]) => `
    <div class="barra" role="row">
      <span class="barra-nome" role="rowheader">${nome}</span>
      <span class="barra-trilhos" role="cell" aria-hidden="true">
        <span class="barra-antes" style="width:${((py / max) * 100).toFixed(2)}%"></span>
        <span class="barra-java" style="width:${((jv / max) * 100).toFixed(2)}%"></span>
        <span class="barra-depois" style="width:${((g / max) * 100).toFixed(2)}%"></span>
      </span>
      <span class="barra-valores" role="cell">${final(py, jv, g)}</span>
    </div>`,
  ).join('');

  const relogio = $('.corrida-relogio');
  const botao = $('.corrida-repetir') as HTMLButtonElement;
  const linhas = $$('.barra', caixa).map((el, i) => ({
    py: MEDIDAS[i][1],
    jv: MEDIDAS[i][2],
    g: MEDIDAS[i][3],
    antes: $('.barra-antes', el),
    java: $('.barra-java', el),
    depois: $('.barra-depois', el),
    valores: $('.barra-valores', el),
    estado: 'fim',
  }));
  // quem já terminou mostra o tempo; quem não terminou aparece como rodando
  const parcial = (t: number, py: number, jv: number, g: number) => {
    const corredores: [string, number][] = [
      ['Gandr', g],
      ['Java', jv],
      ['Python', py],
    ];
    const prontos = corredores.filter(([, ms]) => t >= ms).sort((x, y) => x[1] - y[1]);
    const rodando = corredores.filter(([, ms]) => t < ms).map(([n]) => n);
    if (!rodando.length) return 'fim';
    const lista = rodando.length === 1 ? rodando[0] : `${rodando.slice(0, -1).join(', ')} e ${rodando[rodando.length - 1]}`;
    const fim = rodando.length === 3 ? 'os três rodando...' : `${lista} rodando...`;
    return [...prontos.map(([n, ms]) => `${n} ${fmt(ms)} ms`), fim].join(', ');
  };
  const mostrar = (t: number) => {
    relogio.textContent = `${fmt(Math.min(t, max))} ms`;
    for (const l of linhas) {
      gsap.set(l.antes, { scaleX: Math.min(t, l.py) / l.py });
      gsap.set(l.java, { scaleX: Math.min(t, l.jv) / l.jv });
      gsap.set(l.depois, { scaleX: Math.min(t, l.g) / l.g });
      const e = parcial(t, l.py, l.jv, l.g);
      if (e === l.estado) continue;
      l.estado = e;
      l.valores.classList.toggle('rodando', e !== 'fim');
      l.valores.innerHTML = e === 'fim' ? final(l.py, l.jv, l.g) : e;
    }
  };

  if (movimentoReduzido) {
    relogio.textContent = `${fmt(max)} ms`;
    botao.hidden = true;
  } else {
    const tempo = { t: 0 };
    let corrida: gsap.core.Tween | null = null;
    const correr = () => {
      corrida?.kill();
      tempo.t = 0;
      botao.disabled = true;
      mostrar(0);
      // um respiro antes da largada; depois o relógio anda em escala 1:1 com o tempo medido
      corrida = gsap.to(tempo, {
        t: max,
        duration: max / 1000,
        delay: 0.4,
        ease: 'none',
        onUpdate: () => mostrar(tempo.t),
        onComplete: () => {
          mostrar(max);
          botao.disabled = false;
        },
      });
    };
    mostrar(0);
    ScrollTrigger.create({ trigger: caixa, start: 'top 75%', once: true, onEnter: correr });
    botao.addEventListener('click', correr);
  }

}

// ------------------------------------------------------------------ VisuAlg

// benchmarks/visualg (RESULTADOS.md, 17/12/2026): [VisuAlg (ms), Gandr (ms), VisuAlg / Gandr como na tabela].
const CONTRA: [number, number, number][] = [
  [39600, 11.6, 3410],
  [24200, 9.1, 2660],
  [30400, 20.3, 1500],
];

// A seção fica presa na tela e a rolagem anda o relógio do VisuAlg de 0 ao fim.
// A raia do Gandr termina no primeiro pixel; o contador diz quantas vezes ele
// rodaria o mesmo programa no tempo que já passou.
function montarContra() {
  const secao = document.querySelector<HTMLElement>('.contra');
  if (!secao) return;
  const tempo = $('.contra-tempo', secao);
  const fioG = $('.raia-gandr .raia-fio', secao);
  const fioV = $('.raia-visualg .raia-fio', secao);
  const valorG = $('.raia-gandr .raia-valor', secao);
  const valorV = $('.raia-visualg .raia-valor', secao);
  const vezes = $('.contra-vezes', secao);
  const abas = $$<HTMLButtonElement>('[data-contra]', secao);
  const num = (n: number, casas: number) =>
    n.toLocaleString('pt-BR', { minimumFractionDigits: casas, maximumFractionDigits: casas });
  let atual = 0;
  let progresso = 1;

  const mostrar = () => {
    const [v, g, razao] = CONTRA[atual];
    const t = progresso * v;
    tempo.innerHTML = `${num(t / 1000, 1)}<small> s</small>`;
    gsap.set(fioV, { scaleX: progresso });
    // a barra do Gandr tem o tamanho do tempo dele perto do VisuAlg, com um mínimo para aparecer
    gsap.set(fioG, { width: `${((g / v) * 100).toFixed(3)}%`, scaleX: Math.min(1, t / g) });
    valorG.textContent = `${num(g, 1)} ms`;
    valorV.textContent = progresso >= 1 ? `${num(v / 1000, 1)} s` : 'rodando';
    secao.classList.toggle('contra-fim', progresso >= 1);
    vezes.textContent = razao.toLocaleString('pt-BR');
  };

  for (const aba of abas) {
    aba.addEventListener('click', () => {
      atual = Number(aba.dataset.contra);
      for (const b of abas) b.setAttribute('aria-selected', String(b === aba));
      mostrar();
    });
  }

  if (movimentoReduzido) {
    mostrar();
    return;
  }
  progresso = 0;
  mostrar();
  const mm = gsap.matchMedia();
  mm.add('(min-width: 861px)', () => {
    ScrollTrigger.create({
      trigger: $('.contra-palco', secao),
      start: 'top top',
      end: '+=160%',
      pin: true,
      scrub: 0.4,
      onUpdate: (st) => {
        progresso = st.progress;
        mostrar();
      },
    });
  });
  mm.add('(max-width: 860px)', () => {
    ScrollTrigger.create({
      trigger: $('.pista', secao),
      start: 'top 85%',
      end: 'top 25%',
      scrub: 0.4,
      onUpdate: (st) => {
        progresso = st.progress;
        mostrar();
      },
    });
  });
}

// ------------------------------------------------------------------ terminal

/** Cores de uma sessão de terminal com comandos do Gandr. */
function colorirSessao(texto: string): string {
  return linhasDe(texto)
    .map((bruta) => {
      const l = escapar(bruta);
      let m: RegExpExecArray | null;
      if ((m = /^\$ (\S+)(.*)$/.exec(l))) return `<span class="te-sec">$ </span><span class="te-forte">${m[1]}</span><span class="te-forte">${m[2]}</span>`;
      if ((m = /^(\s*)(✓)(.*)$/.exec(l))) return `${m[1]}<span class="te-dica">${m[2]}</span>${m[3]}`;
      if (/^Errado:$/.test(l)) return `<span class="te-erro">${l}</span>`;
      if (/^Certo:$/.test(l)) return `<span class="te-dica">${l}</span>`;
      if ((m = /^([EWD]\d{4})(:.*)$/.exec(l))) return `<span class="te-erro">${m[1]}</span><span class="te-forte">${m[2]}</span>`;
      if ((m = /^(\s*\/\/.*)$/.exec(l))) return `<span class="te-sec">${m[1]}</span>`;
      if ((m = /^(Medição:)(.*)$/.exec(l))) return `<span class="te-sec">${m[1]}</span>${m[2]}`;
      if ((m = /^(\d+\.)( .*)$/.exec(l))) return `<span class="te-sec">${m[1]}</span>${m[2]}`;
      return l;
    })
    .join('\n');
}

function montarComandos() {
  const secao = document.querySelector<HTMLElement>('#terminal');
  if (!secao) return;
  for (const pre of $$<HTMLElement>('[data-cmd-fonte]', secao)) {
    const nome = pre.dataset.cmdFonte!;
    const codigo = arquivoDoComando(nome).replace(/\s+$/, '');
    pre.innerHTML = nome.endsWith('.gandr')
      ? blocoHtml(codigo, 'gandr')
      : linhasDe(codigo)
          .map((l, n) => `<span class="ln" data-n="${n + 1}">${escapar(l) || ' '}</span>`)
          .join('');
  }
  for (const pre of $$<HTMLElement>('[data-cmd-saida]', secao)) {
    pre.innerHTML = colorirSessao(arquivoDoComando(`${pre.dataset.cmdSaida}.resultado`));
  }

  // A lista da esquerda acompanha o cartão que está no meio da tela.
  const links = $$<HTMLAnchorElement>('.comandos-lista a[data-cmd]', secao);
  const marcar = (id: string) => {
    for (const a of links) {
      const ativo = a.dataset.cmd === id;
      a.classList.toggle('ativo', ativo);
      if (ativo) a.setAttribute('aria-current', 'true');
      else a.removeAttribute('aria-current');
    }
  };
  marcar(links[0]?.dataset.cmd ?? '');
  for (const cartao of $$<HTMLElement>('[data-cmd-cartao]', secao)) {
    ScrollTrigger.create({
      trigger: cartao,
      start: 'top 55%',
      end: 'bottom 55%',
      onToggle: (st) => {
        if (st.isActive) marcar(cartao.dataset.cmdCartao!);
      },
    });
  }
}

// ------------------------------------------------------------------ comparação

function montarComparacao() {
  const janela = document.querySelector<HTMLElement>('.tabela-janela');
  const botao = janela?.querySelector<HTMLButtonElement>('.tabela-mais');
  if (!janela || !botao) return;
  // Sem script, a tabela fica inteira; com ele, começa nas seis primeiras linhas.
  janela.classList.add('tabela-recolhida');
  botao.hidden = false;
  botao.addEventListener('click', () => {
    const recolhida = janela.classList.toggle('tabela-recolhida');
    botao.setAttribute('aria-expanded', String(!recolhida));
    botao.textContent = recolhida ? 'Mostrar todas as linhas' : 'Mostrar menos linhas';
    ScrollTrigger.refresh();
  });
}

// ------------------------------------------------------------------ início

montarHistoria();
montarOficina();
montarLado();
montarFerramentas();
montarComandos();
montarContra();
montarDesempenho();
montarComparacao();
prepararEntradas();
iniciarHeroi();

window.addEventListener('load', () => ScrollTrigger.refresh());
document.fonts?.ready.then(() => ScrollTrigger.refresh());
