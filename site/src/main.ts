import '@fontsource-variable/jetbrains-mono';
import './estilo.css';

import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import Lenis from 'lenis';

import { blocoHtml, escapar, htmlComCursor, tokenizar, type Linguagem } from './realce';
import { lerClasses, svgClasses, svgFluxoBusca, type ClasseUml } from './diagramas';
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
import contaCs from './trechos/Conta.cs?raw';
import contaJava from './trechos/Main.java?raw';
import pilhaGandr from './trechos/pilha.gandr?raw';
import pilhaSaida from './trechos/pilha.saida?raw';
import idadeGandr from './trechos/idade.gandr?raw';
import idadeSaida from './trechos/idade.saida?raw';
import nivelSaida from './trechos/nivel.saida?raw';
import corretorSaida from './trechos/corretor.saida?raw';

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
    if (lenis) lenis.scrollTo(alvo as HTMLElement, { offset: id === '#inicio' ? -200 : -24, duration: 1.3 });
    else alvo.scrollIntoView();
    if (id === '#conteudo') (alvo as HTMLElement).focus?.();
  });
}

// topo: fundo depois de rolar, some ao descer, volta ao subir
{
  const topo = $('#topo');
  let ultimo = 0;
  ScrollTrigger.create({
    start: 0,
    end: 'max',
    onUpdate: (st) => {
      const y = st.scroll();
      topo.classList.toggle('rolado', y > 12);
      const desce = y > ultimo;
      topo.classList.toggle('escondido', desce && y > 640);
      ultimo = y;
    },
  });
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
    const palavras = (el.textContent ?? '').trim().split(/\s+/);
    el.innerHTML = palavras.map((p) => `<span class="pal-luz">${escapar(p)}</span>`).join(' ');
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

function colorirCorretor(texto: string): string {
  const linhas = linhasDe(texto);
  return linhas
    .map((bruta, i) => {
      if (i === 0) return `<span class="te-sec">${escapar(bruta)}</span>`;
      const m = /^(.{20})(\s*)(\d+,\d)(\s+\d\/\d)(.*)$/u.exec(bruta);
      if (m) {
        const nota = parseFloat(m[3].replace(',', '.'));
        const cls = nota >= 7 ? 'te-dica' : 'te-erro';
        return `<span class="te-forte">${escapar(m[1])}</span>${m[2]}<span class="${cls}">${m[3]}</span>${escapar(m[4])}<span class="te-sec">${escapar(m[5])}</span>`;
      }
      return `<span class="te-forte">${escapar(bruta)}</span>`;
    })
    .join('\n');
}

$('[data-terminal="corretor"]').innerHTML = colorirCorretor(corretorSaida);
$('[data-terminal="nivel"]').innerHTML = colorirDiagnostico(nivelSaida);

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

  async function executarDeVerdade() {
    const codigo = texto.value;
    marcarBotao(true);
    const primeira = !aquecido;
    aquecido = true;
    const aviso = setTimeout(() => {
      saida.innerHTML = `<span class="apagado">${primeira ? 'Carregando o Gandr no navegador...' : 'Rodando...'}</span>`;
    }, 120);
    const r = await executarNoGandr(codigo);
    clearTimeout(aviso);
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
    const diagnosticos = e.diagnosticos.length ? formatarDiagnosticos(e.diagnosticos, codigo, 'conta.gandr') : '';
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

function realcarLinhas(pre: HTMLElement, linhas: number[]) {
  $$('.ln', pre).forEach((ln, i) => ln.classList.toggle('atual', linhas.includes(i + 1)));
}

function montarHistoria() {
  // código de cada painel
  for (const pre of $$('pre[data-trecho]')) {
    let codigo = TRECHOS[pre.dataset.trecho!] ?? '';
    if (pre.dataset.ate) codigo = linhasDe(codigo).slice(0, Number(pre.dataset.ate)).join('\n');
    pre.innerHTML = blocoHtml(codigo, (pre.dataset.ling as Linguagem) ?? 'gandr');
  }

  const figura = (nome: string) => $(`[data-figura="${nome}"]`);
  const codigoDoPainel = (i: number) => $(`[data-painel="${i}"] pre`);

  // fluxograma da busca, com a execução para alvo 23
  figura('fluxo').innerHTML = svgFluxoBusca(buscaFluxo) + '<p class="figura-legenda"></p>';
  // classes
  figura('classes').innerHTML = svgClasses(lerClasses(contaClasses), 380);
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

  const linhasFluxo: Record<string, number[]> = {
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
  const execucao: [string, string][] = [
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

  const linhaTempo: Record<string, () => gsap.core.Timeline> = {
    fluxo: () => {
      const f = figura('fluxo');
      const pre = codigoDoPainel(0);
      const legenda = $('.figura-legenda', f);
      const nos = $$('.d-no', f);
      const arestas = $$('.d-aresta', f);
      const tl = gsap.timeline({ paused: true });
      tl.call(() => {
        nos.forEach((n) => n.classList.remove('aceso'));
        realcarLinhas(pre, []);
        legenda.textContent = '';
      });
      tl.fromTo(nos, { autoAlpha: 0, scale: 0.92, transformOrigin: '50% 50%' }, { autoAlpha: 1, scale: 1, stagger: 0.06, duration: 0.4, ease: 'back.out(1.6)' }, 0);
      tl.fromTo($$('.d-traco', f), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, stagger: 0.06, duration: 0.45, ease: 'power2.inOut' }, 0.15);
      tl.fromTo($$('.d-rotulo', f), { autoAlpha: 0 }, { autoAlpha: 1, stagger: 0.05, duration: 0.3 }, 0.5);
      tl.set(arestas, { autoAlpha: 1 }, 0);
      const rodada = gsap.timeline({ repeat: -1, repeatDelay: 1.4 });
      execucao.forEach(([no, texto], k) => {
        rodada.call(
          () => {
            nos.forEach((n) => n.classList.toggle('aceso', n.dataset.no === no));
            realcarLinhas(pre, linhasFluxo[no] ?? []);
            legenda.textContent = texto;
          },
          undefined,
          k * 0.9,
        );
      });
      rodada.to({}, { duration: 0.9 });
      tl.add(rodada, '+=0.3');
      return tl;
    },
    classes: () => {
      const f = figura('classes');
      const tl = gsap.timeline({ paused: true });
      const ordem = ['Conta', 'Conta.a0', 'Conta.a1', 'Conta.m0', 'Conta.m1', 'Conta.m2', 'heranca', 'Poupanca', 'Poupanca.a0', 'Poupanca.m0', 'Poupanca.m1'];
      gsap.set($$('[data-parte]', f), { autoAlpha: 0 });
      let t = 0;
      for (const nome of ordem) {
        const els = $$(`[data-parte="${nome}"]`, f);
        if (!els.length) continue;
        if (nome === 'heranca') {
          tl.set(els, { autoAlpha: 1 }, t);
          tl.fromTo($$('.d-traco', els[0]), { strokeDasharray: 1, strokeDashoffset: 1 }, { strokeDashoffset: 0, duration: 0.6, ease: 'power2.inOut' }, t);
          tl.fromTo($$('.d-seta-oca, .d-rotulo', els[0]), { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.3 }, t + 0.45);
          t += 0.6;
        } else if (!nome.includes('.')) {
          tl.fromTo(els, { autoAlpha: 0, y: 12 }, { autoAlpha: 1, y: 0, duration: 0.55, ease: 'power3.out' }, t);
          t += 0.3;
        } else {
          tl.fromTo(els, { autoAlpha: 0, x: -8 }, { autoAlpha: 1, x: 0, duration: 0.4, ease: 'power3.out' }, t);
          t += 0.14;
        }
      }
      return tl;
    },
    pilha: () => {
      const f = figura('pilha');
      const pre = codigoDoPainel(2);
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
      const pre = codigoDoPainel(3);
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
    $('.figura-legenda', figura('fluxo')).textContent = 'saída: 5';
    const itens = $$('.pilha-item', figura('pilha'));
    itens[3].style.display = 'none';
    itens[2].classList.add('topo-pilha');
    $('.pilha-rotulo', figura('pilha')).textContent = 'desenhar(p)';
    $$('.ln', codigoDoPainel(3))[1]?.classList.add('com-erro');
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
      { conceito: 'Divisão inteira', textos: ['\\', '/ entre int', '/ entre int'], marcas: [['\\'], ['/'], ['/']] },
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
  const telas = $$('.tela');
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

// benchmarks/RESULTADOS.md, "Depois das otimizações (15/12/2026)": menor tempo de 7 rodadas, em ms.
// benchmarks/comparar.py --rodadas 5, 16/12/2026: [programa, Python (ms), Gandr (ms)]
const MEDIDAS: [string, number, number][] = [
  ['laco_enquanto', 639, 15],
  ['laco_numerico', 564, 17],
  ['fibonacci', 85, 11],
  ['ordenacao', 438, 300],
  ['funcoes', 146, 180],
  ['poo_campos', 120, 153],
  ['poo_metodos', 120, 223],
  ['textos', 97, 180],
  ['dicionarios', 337, 678],
  ['coletor', 191, 531],
  ['estruturas', 125, 425],
];

function montarDesempenho() {
  const max = Math.max(...MEDIDAS.map((m) => Math.max(m[1], m[2])));
  const fmt = (n: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: 0 });
  const vezes = (a: number, b: number) => {
    const r = a / b;
    return r >= 10 ? String(Math.floor(r)) : r.toLocaleString('pt-BR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  };
  const comparar = (py: number, g: number) =>
    g <= py ? `<strong>${vezes(py, g)}x mais rápido</strong>` : `<span class="barra-lento">${vezes(g, py)}x mais lento</span>`;
  const caixa = $('.barras');
  caixa.innerHTML = MEDIDAS.map(
    ([nome, py, g]) => `
    <div class="barra" role="row">
      <span class="barra-nome" role="rowheader">${nome}</span>
      <span class="barra-trilhos" role="cell" aria-hidden="true">
        <span class="barra-antes" style="width:${((py / max) * 100).toFixed(2)}%"></span>
        <span class="barra-depois" style="width:${((g / max) * 100).toFixed(2)}%"></span>
      </span>
      <span class="barra-valores" role="cell"><span class="sr">Python </span>${fmt(py)} / <span class="sr">Gandr </span>${fmt(g)} ms ${comparar(py, g)}</span>
    </div>`,
  ).join('');
  if (movimentoReduzido) return;
  const tl = gsap.timeline({ scrollTrigger: { trigger: caixa, start: 'top 80%' } });
  tl.fromTo($$('.barra-antes', caixa), { scaleX: 0 }, { scaleX: 1, duration: 0.9, stagger: 0.05, ease: 'power3.out' });
  tl.fromTo($$('.barra-depois', caixa), { scaleX: 0 }, { scaleX: 1, duration: 0.9, stagger: 0.05, ease: 'power3.out' }, 0.35);
  tl.fromTo($$('.barra-valores', caixa), { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.5, stagger: 0.05 }, 0.5);

  // o 42 grande conta a partir de 1
  const valor = $('.medida-grande .medida-valor');
  const texto = valor.firstChild as Text;
  const obj = { v: 1 };
  gsap.to(obj, {
    v: 42,
    duration: 1.4,
    ease: 'power2.out',
    scrollTrigger: { trigger: valor, start: 'top 85%' },
    onUpdate: () => (texto.data = String(Math.round(obj.v))),
  });
}

// ------------------------------------------------------------------ início

montarHistoria();
montarLado();
montarFerramentas();
montarDesempenho();
prepararEntradas();
iniciarHeroi();

window.addEventListener('load', () => ScrollTrigger.refresh());
document.fonts?.ready.then(() => ScrollTrigger.refresh());
