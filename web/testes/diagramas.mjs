// Confere as cores e a lousa do painel Diagramas.
//
// 1. Cores: desenha um diagrama de classes, um fluxograma e uma árvore de chamadas
//    com o .wasm de verdade, põe cada SVG num DOM simulado (jsdom) com o estilo.css
//    montado e confere, no tema escuro e no claro, a cor que o CSS dá a cada
//    elemento: fundo do arquivo transparente, caixas escuras e texto claro no tema
//    escuro, nenhuma cor clara fixa sobrando.
// 2. Lousa: monta o componente com um SVG no estado e confere o zoom com
//    Ctrl e a roda, o arrastar e as teclas.
//
//   node web/testes/diagramas.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM, VirtualConsole } = requireUi('jsdom');

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)));
  }
  return cond;
}

// ----- os desenhos, pelo núcleo ----------------------------------------------------------------
const modulo = await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm')));
const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(modulo);
const banco = readFileSync(join(web, 'dist', 'exemplos', 'poo', 'banco.gandr'), 'utf8');
const fib = 'função fib(n: inteiro): inteiro {\n    se n < 2 { retorna n; }\n    retorna fib(n - 1) + fib(n - 2);\n}\nescreva(fib(4));\n';
const desenhos = {
  classes: g.diagramaClasses(banco).svg,
  fluxograma: g.fluxograma(fib, 'fib').svg,
  chamadas: g.arvoreChamadas({ arquivos: { 'f.gandr': fib } }, '', 0).svg,
};
for (const [nome, svg] of Object.entries(desenhos)) confere(typeof svg === 'string' && svg.startsWith('<svg'), `o núcleo desenha: ${nome}`);

// ----- cores ------------------------------------------------------------------------------------
const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');

function rgb(cor) {
  cor = String(cor).trim().toLowerCase();
  if (cor === 'transparent' || cor === 'none' || cor === '') return null;
  // o estilo.css montado sai minificado: transparent vira #0000, e há cores com alfa (#rgba, #rrggbbaa)
  let m = cor.match(/^#([0-9a-f]{3,4})$/);
  if (m) {
    const p = m[1].split('').map((h) => parseInt(h + h, 16));
    return p.length === 4 && p[3] === 0 ? null : p.slice(0, 3);
  }
  m = cor.match(/^#([0-9a-f]{6}|[0-9a-f]{8})$/);
  if (m) {
    const p = [0, 2, 4, 6].slice(0, m[1].length / 2).map((i) => parseInt(m[1].slice(i, i + 2), 16));
    return p.length === 4 && p[3] === 0 ? null : p.slice(0, 3);
  }
  m = cor.match(/^rgba?\(([^)]+)\)$/);
  if (m) {
    const p = m[1].split(',').map((x) => parseFloat(x));
    if (p.length > 3 && p[3] === 0) return null;
    return p.slice(0, 3);
  }
  return undefined;
}
const luz = (c) => {
  const l = c.map((v) => {
    v /= 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
};
const contraste = (a, b) => {
  const [x, y] = [luz(a), luz(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};

function lousa(tema, svg) {
  const dom = new JSDOM(`<!doctype html><html data-tema="${tema}"><head><style>${css}</style></head><body><div class="diagrama lousa"><div class="diagrama-svg">${svg}</div></div></body></html>`);
  const w = dom.window;
  const raiz = w.getComputedStyle(w.document.documentElement);
  // O jsdom não resolve var(): as variáveis do desenho moram na raiz, então a conta é feita aqui.
  const resolver = (valor, n = 0) => {
    const m = String(valor).trim().match(/^var\(\s*(--[\w-]+)\s*(?:,\s*(.+))?\)$/);
    if (!m || n > 8) return String(valor).trim();
    const v = raiz.getPropertyValue(m[1]).trim();
    return resolver(v || m[2] || '', n + 1);
  };
  // fill e stroke herdam: sobe até achar quem define.
  const efetiva = (el, prop) => {
    for (let e = el; e && e.nodeType === 1; e = e.parentElement) {
      const v = w.getComputedStyle(e).getPropertyValue(prop).trim();
      const attr = e.getAttribute(prop);
      if (v && v !== 'initial' && v !== 'inherit') return resolver(v);
      if (attr) return attr;
    }
    return prop === 'fill' ? '#000000' : 'none';
  };
  return { w, doc: w.document, efetiva, resolver, superficie: rgb(resolver(raiz.getPropertyValue('--superficie'))) };
}

const CLARAS = ['#ffffff', '#fff', '#f4f2ee', '#fffefb'];
for (const [nome, svg] of Object.entries(desenhos)) {
  if (typeof svg !== 'string') continue;
  // tema escuro
  {
    const { doc, efetiva, superficie } = lousa('escuro', svg);
    const raiz = doc.querySelector('.diagrama-svg svg');
    const fundo = raiz.querySelector(':scope > rect[x="0"][y="0"], :scope > rect[width="100%"]');
    confere(fundo, `${nome}: o arquivo traz o retângulo de fundo`);
    if (fundo) confere(rgb(efetiva(fundo, 'fill')) === null, `${nome}, escuro: o fundo do arquivo fica transparente`, efetiva(fundo, 'fill'));

    const visiveis = [...raiz.querySelectorAll('rect, polygon, path, circle, line, text')].filter((e) => e !== fundo && !e.closest('defs'));
    const sobraClara = visiveis.filter((e) => {
      const f = efetiva(e, 'fill');
      return e.tagName !== 'line' && f !== 'none' && CLARAS.includes(f.toLowerCase()) && e.tagName !== 'text';
    });
    confere(sobraClara.length === 0, `${nome}, escuro: nenhuma forma com miolo claro fixo`, sobraClara.slice(0, 3).map((e) => e.outerHTML.slice(0, 120)));

    const caixas = visiveis.filter((e) => (e.tagName === 'rect' || e.tagName === 'polygon') && rgb(efetiva(e, 'fill')));
    confere(caixas.length > 0, `${nome}, escuro: há caixas desenhadas`);
    const caixasClaras = caixas.filter((e) => {
      const f = rgb(efetiva(e, 'fill'));
      const verde = /1f9e66|34c27f/i.test(e.getAttribute('fill') || '');
      return !verde && luz(f) > 0.2;
    });
    confere(caixasClaras.length === 0, `${nome}, escuro: as caixas ficam escuras`, caixasClaras.slice(0, 3).map((e) => `${e.getAttribute('fill')} -> ${efetiva(e, 'fill')}`));

    const textos = visiveis.filter((e) => e.tagName === 'text' && e.textContent.trim());
    confere(textos.length > 0, `${nome}, escuro: há texto`);
    const ilegiveis = textos.filter((t) => {
      const cor = rgb(efetiva(t, 'fill'));
      if (!cor) return true;
      // o fundo do texto: a caixa embaixo dele, se for texto sobre o verde; senão a lousa ou a caixa escura
      const sobreVerde = /ffffff/i.test(t.getAttribute('fill') || '');
      const atras = sobreVerde ? rgb('#34c27f') : superficie;
      return contraste(cor, atras) < 4.5;
    });
    confere(ilegiveis.length === 0, `${nome}, escuro: todo texto com contraste de pelo menos 4,5 contra o fundo`,
      ilegiveis.slice(0, 3).map((t) => `${t.textContent} ${efetiva(t, 'fill')}`));

    const tracos = visiveis.filter((e) => {
      const s = efetiva(e, 'stroke');
      return s !== 'none' && rgb(s) && e.tagName !== 'text';
    });
    confere(tracos.length > 0, `${nome}, escuro: há linhas`);
    const tracosApagados = tracos.filter((e) => contraste(rgb(efetiva(e, 'stroke')), superficie) < 1.8);
    confere(tracosApagados.length === 0, `${nome}, escuro: linhas e bordas visíveis contra a lousa`,
      tracosApagados.slice(0, 3).map((e) => `${e.tagName} ${efetiva(e, 'stroke')}`));
    const tintaFixa = tracos.filter((e) => /^#161614$/i.test(efetiva(e, 'stroke')));
    confere(tintaFixa.length === 0, `${nome}, escuro: nenhuma linha com a tinta escura fixa`);

    const pontas = [...raiz.querySelectorAll('marker path')];
    for (const p of pontas) {
      const f = rgb(efetiva(p, 'fill'));
      const original = (p.getAttribute('fill') || '').toLowerCase();
      if (!f || original === 'none') continue;
      const id = p.closest('marker').id;
      // a ponta oca tem a cor da lousa (a linha não aparece por dentro); a cheia, a cor das ligações
      if (original === '#f4f2ee') confere(String(f) === String(superficie), `${nome}, escuro: ponta oca ${id} com a cor da lousa`, efetiva(p, 'fill'));
      else confere(contraste(f, superficie) >= 3, `${nome}, escuro: ponta ${id} visível contra a lousa`, efetiva(p, 'fill'));
    }
  }
  // tema claro: o desenho continua claro, mas sobre a lousa e sem o fundo fixo
  {
    const { doc, efetiva } = lousa('claro', svg);
    const raiz = doc.querySelector('.diagrama-svg svg');
    const fundo = raiz.querySelector(':scope > rect[x="0"][y="0"], :scope > rect[width="100%"]');
    if (fundo) confere(rgb(efetiva(fundo, 'fill')) === null, `${nome}, claro: o fundo do arquivo fica transparente`);
    const caixa = [...raiz.querySelectorAll('rect[fill="#ffffff"], polygon[fill="#ffffff"], rect[fill="#f4f2ee"][stroke="#1f9e66"]')].find((e) => e !== fundo);
    if (caixa) confere(luz(rgb(efetiva(caixa, 'fill')) || [0, 0, 0]) > 0.8, `${nome}, claro: as caixas continuam claras`, efetiva(caixa, 'fill'));
    const texto = [...raiz.querySelectorAll('text')].find((t) => !t.getAttribute('fill'));
    if (texto) confere(luz(rgb(efetiva(texto, 'fill')) || [255, 255, 255]) < 0.05, `${nome}, claro: o texto continua escuro`, efetiva(texto, 'fill'));
  }
}
// O "Baixar SVG" usa o texto do núcleo como veio: o arquivo continua claro e com fundo.
confere(desenhos.classes.includes('fill="#f4f2ee"') && !desenhos.classes.includes('var(--'), 'o SVG do núcleo continua com as cores claras, para baixar');

// ----- desenhos das estruturas (desenhar, @visualizar) -----------------------------------------
{
  const { doc, efetiva } = lousa('escuro', '');
  doc.body.innerHTML = '<svg class="desenho-svg"><rect class="d-caixa"/><text class="d-texto">1</text><path class="d-linha"/></svg>';
  const caixa = doc.querySelector('.d-caixa');
  const texto = doc.querySelector('.d-texto');
  confere(rgb(efetiva(caixa, 'fill')) && luz(rgb(efetiva(caixa, 'fill'))) < 0.1, 'estruturas, escuro: caixa escura', efetiva(caixa, 'fill'));
  confere(rgb(efetiva(texto, 'fill')) && luz(rgb(efetiva(texto, 'fill'))) > 0.6, 'estruturas, escuro: texto claro', efetiva(texto, 'fill'));
  confere(efetiva(doc.querySelector('.d-linha'), 'fill') === 'none', 'estruturas: linha sem miolo');
}

// ----- figuras de desenhar() na saída: todas as estruturas seguem o tema -----------------------
// Cada programa de conformidade dos desenhos roda pelo .wasm; cada figura passa pelo
// elementoDaFigura (a mesma limpeza da saída) e vai para um DOM com o estilo.css nos dois temas.
{
  const fonte = readFileSync(join(web, 'desenhos.js'), 'utf8');
  const pasta = join(web, '..', 'conformidade', '33_desenhos');
  const programas = ['estruturas_pilha_fila_lista', 'pilha_fila_deque', 'fila_circular', 'listas', 'estruturas_arvores', 'arvores', 'estruturas_heap_tabela', 'heap_e_hash', 'estruturas_grafo_uniao', 'grafos', 'vetores_e_outros'];
  const figuras = [];
  for (const nome of programas) {
    const r = g.executar(readFileSync(join(pasta, `${nome}.gandr`), 'utf8'), '');
    confere(r.erro === null && (r.figuras || []).length > 0, `figuras: ${nome} desenha`, r.erro);
    for (const f of r.figuras || []) figuras.push({ nome, texto: r.saida.slice(f.inicio, f.fim), formato: f.formato, conteudo: f.conteudo });
  }
  confere(figuras.length >= 30, `figuras: estruturas desenhadas (${figuras.length})`);
  const formas = new Set();
  for (const tema of ['escuro', 'claro']) {
    const dom = new JSDOM(`<!doctype html><html data-tema="${tema}"><head><style>${css}</style></head><body><pre class="terminal-figura"></pre></body></html>`, { runScripts: 'outside-only' });
    const w = dom.window;
    w.eval(fonte);
    const raizCss = w.getComputedStyle(w.document.documentElement);
    const resolver = (valor, n = 0) => {
      const m = String(valor).trim().match(/^var\(\s*(--[\w-]+)\s*(?:,\s*(.+))?\)$/);
      if (!m || n > 8) return String(valor).trim();
      return resolver(raizCss.getPropertyValue(m[1]).trim() || m[2] || '', n + 1);
    };
    const efetiva = (el, prop) => {
      for (let e = el; e && e.nodeType === 1; e = e.parentElement) {
        const v = w.getComputedStyle(e).getPropertyValue(prop).trim();
        if (v && v !== 'initial' && v !== 'inherit') return resolver(v);
        const attr = e.getAttribute(prop);
        if (attr) return attr;
      }
      return '';
    };
    const lugar = w.document.querySelector('.terminal-figura');
    for (const f of figuras) {
      lugar.textContent = '';
      const el = w.GandrDesenhos.elementoDaFigura(w.document, f);
      lugar.appendChild(el);
      const svg = el.querySelector('svg');
      if (!confere(svg, `figuras, ${tema}: ${f.nome} vira imagem`)) continue;
      confere(svg.getAttribute('class') === 'desenho-svg', `figuras, ${tema}: ${f.nome} guarda a classe do tema depois da limpeza`);
      const fundo = svg.querySelector('rect.d-fundo');
      confere(fundo && rgb(efetiva(fundo, 'fill')) === null, `figuras, ${tema}: ${f.nome} sem fundo próprio (fica o da saída)`, fundo && efetiva(fundo, 'fill'));
      const pecas = [...svg.querySelectorAll('rect, path, circle, text')].filter((e) => !e.closest('defs'));
      const semClasse = pecas.filter((e) => !/^d-/.test(e.getAttribute('class') || ''));
      confere(semClasse.length === 0, `figuras, ${tema}: ${f.nome} toda peça com classe do tema`, semClasse.slice(0, 2).map((e) => e.outerHTML.slice(0, 100)));
      for (const c of svg.querySelectorAll('rect.d-caixa, circle.d-caixa')) {
        const l = luz(rgb(efetiva(c, 'fill')) || [128, 128, 128]);
        if (!confere(tema === 'escuro' ? l < 0.05 : l > 0.85, `figuras, ${tema}: ${f.nome} caixa na cor do tema`, efetiva(c, 'fill'))) break;
      }
      for (const t of svg.querySelectorAll('text.d-texto:not(.d-sobre-destaque):not(.d-claro):not(.d-rotulo):not(.d-pequeno)')) {
        const l = luz(rgb(efetiva(t, 'fill')) || [128, 128, 128]);
        if (!confere(tema === 'escuro' ? l > 0.6 : l < 0.05, `figuras, ${tema}: ${f.nome} texto legível no tema`, `${t.textContent} ${efetiva(t, 'fill')}`)) break;
      }
      for (const cls of ['d-moldura', 'd-ativo', 'd-livre', 'd-rotulo']) if (svg.querySelector(`.${cls}`)) formas.add(cls);
      const copia = el.querySelector('.figura-texto');
      confere(copia && copia.textContent === f.texto && f.texto.includes('\n'), `figuras: ${f.nome} guarda o texto com as quebras de linha`);
      confere(copia && w.getComputedStyle(copia).whiteSpace === 'pre', `figuras: a cópia em texto de ${f.nome} não junta as linhas`, copia && w.getComputedStyle(copia).whiteSpace);
      confere(copia && w.getComputedStyle(copia).position === 'absolute', `figuras: a cópia em texto de ${f.nome} fica escondida da tela`);
    }
    // um formato que o editor não desenha mostra o texto com as quebras
    const texto = w.GandrDesenhos.elementoDaFigura(w.document, { formato: 'outro', conteudo: '', texto: 'a\nb\n' });
    lugar.textContent = '';
    lugar.appendChild(texto);
    confere(texto.textContent === 'a\nb\n' && w.getComputedStyle(texto).whiteSpace === 'pre', `figuras, ${tema}: sem imagem, o texto mantém as quebras de linha`, w.getComputedStyle(texto).whiteSpace);
    // a limpeza só deixa as classes do desenho
    const sujo = w.GandrDesenhos.svgSeguro('<svg xmlns="http://www.w3.org/2000/svg"><rect class="d-caixa x-ruim"/><rect class="d-caixa d-ativo"/></svg>', w.document);
    confere(!sujo.children[0].hasAttribute('class') && sujo.children[1].getAttribute('class') === 'd-caixa d-ativo', 'figuras: a limpeza aceita só as classes d-*');
  }
  for (const cls of ['d-moldura', 'd-ativo', 'd-livre', 'd-rotulo']) confere(formas.has(cls), `figuras: aparece ${cls} (copo da pilha, topo, lugar livre, rótulo verde)`);
}

// ----- a lousa: zoom, arrastar e teclas ---------------------------------------------------------
{
  const entrada = `
    import { createRoot } from 'react-dom/client';
    import * as Tooltip from '@radix-ui/react-tooltip';
    import { useEstado } from './estado';
    import { Diagramas } from './paineis/Diagramas';
    import { Fluxo } from './paineis/Fluxo';
    window.__estado = useEstado;
    createRoot(document.getElementById('raiz')).render(<Tooltip.Provider><Diagramas /></Tooltip.Provider>);
    createRoot(document.getElementById('raizFluxo')).render(<Tooltip.Provider><Fluxo /></Tooltip.Provider>);
  `;
  const pacote = await build({
    stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'tsx' },
    bundle: true,
    format: 'iife',
    write: false,
    jsx: 'automatic',
    absWorkingDir: join(web, 'ui'),
    loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
  });
  const erros = [];
  const vc = new VirtualConsole();
  vc.on('error', (...a) => erros.push(a.map(String).join(' ')));
  vc.on('jsdomError', (e) => { if (!/Not implemented/.test(e.message)) erros.push(e.message); });
  const dom = new JSDOM(`<!doctype html><html data-tema="escuro"><head><style>${css}</style></head><body><div id="raiz"></div><div id="raizFluxo"></div></body></html>`,
    { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: vc });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.Element.prototype.setPointerCapture = nada;
  w.Element.prototype.releasePointerCapture = nada;
  w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
  w.fetch = async () => ({ ok: false, status: 404, text: async () => '', json: async () => ({}) });
  let baixado = null;
  w.Blob = class { constructor(partes) { this.partes = partes; } };
  w.URL.createObjectURL = (b) => { baixado = b.partes.join(''); return 'blob:teste'; };
  w.URL.revokeObjectURL = nada;
  w.HTMLAnchorElement.prototype.click = nada;
  for (const f of ['projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js', 'realce.js']) {
    try { w.eval(readFileSync(join(web, 'dist', f), 'utf8')); } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  const espera = (ms) => new Promise((r) => setTimeout(r, ms));
  await espera(150);
  w.__estado.setState({ diagramaSvg: desenhos.classes, diagramaEstado: 'pronto', diagramaEscolha: 'classes' });
  await espera(700);

  const caixa = w.document.getElementById('diagrama');
  const mundo = () => w.document.querySelector('.diagrama-mundo');
  const vista = () => {
    const t = mundo()?.style.transform || '';
    const m = t.match(/translate\(([-\d.]+)px,\s*([-\d.]+)px\)\s*scale\(([-\d.]+)\)/);
    return m ? { x: +m[1], y: +m[2], z: +m[3] } : null;
  };
  confere(caixa && caixa.classList.contains('lousa'), 'lousa: o painel vira lousa quando há desenho');
  confere(mundo() && mundo().querySelector('svg'), 'lousa: o SVG fica dentro do mundo com a transformação');
  const v0 = vista();
  confere(v0 && v0.z === 1, 'lousa: começa em 100% (sem tamanho de tela no jsdom)', mundo()?.style.transform);
  const zoomTexto = () => w.document.querySelector('.zoom-valor')?.textContent;
  confere(zoomTexto() === '100%', 'lousa: mostra o zoom', zoomTexto());

  caixa.dispatchEvent(new w.WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX: 200, clientY: 100, bubbles: true, cancelable: true }));
  await espera(50);
  const v1 = vista();
  confere(v1 && v1.z > 1.5, 'lousa: Ctrl com a roda amplia', v1);
  // o ponto sob o cursor fica parado
  if (v1) {
    const mx = (200 - v1.x) / v1.z;
    const my = (100 - v1.y) / v1.z;
    confere(Math.abs(mx - 200) < 0.5 && Math.abs(my - 100) < 0.5, 'lousa: o zoom é em torno do cursor', { mx, my });
  }
  confere(zoomTexto() !== '100%', 'lousa: o número do zoom acompanha', zoomTexto());

  caixa.dispatchEvent(new w.WheelEvent('wheel', { deltaY: 40, deltaX: 10, clientX: 10, clientY: 10, bubbles: true, cancelable: true }));
  await espera(50);
  const v2 = vista();
  confere(v2 && Math.abs(v2.y - (v1.y - 40)) < 0.01 && Math.abs(v2.x - (v1.x - 10)) < 0.01 && v2.z === v1.z, 'lousa: a roda sem Ctrl move a vista', { v1, v2 });

  const ponteiro = (tipo, x, y) => {
    const e = new w.MouseEvent(tipo, { clientX: x, clientY: y, button: 0, buttons: 1, bubbles: true, cancelable: true });
    Object.defineProperty(e, 'pointerId', { value: 1 });
    Object.defineProperty(e, 'pointerType', { value: 'mouse' });
    caixa.dispatchEvent(e);
  };
  ponteiro('pointerdown', 100, 100);
  await espera(20);
  confere(caixa.classList.contains('arrastando'), 'lousa: mostra a mão fechada ao arrastar');
  ponteiro('pointermove', 160, 130);
  await espera(20);
  ponteiro('pointerup', 160, 130);
  await espera(20);
  const v3 = vista();
  confere(v3 && Math.abs(v3.x - (v2.x + 60)) < 0.01 && Math.abs(v3.y - (v2.y + 30)) < 0.01, 'lousa: arrastar move o desenho', { v2, v3 });
  confere(!caixa.classList.contains('arrastando'), 'lousa: solta a mão ao terminar');

  const grade = caixa.style.backgroundPosition;
  confere(grade === `${v3.x}px ${v3.y}px`, 'lousa: a grade de pontos anda com a vista', grade);
  confere(caixa.style.backgroundSize === `${18 * v3.z}px ${18 * v3.z}px`, 'lousa: a grade cresce com o zoom', caixa.style.backgroundSize);

  caixa.dispatchEvent(new w.KeyboardEvent('keydown', { key: '-', bubbles: true, cancelable: true }));
  await espera(20);
  confere(vista().z < v3.z, 'lousa: a tecla - reduz', vista());
  caixa.dispatchEvent(new w.KeyboardEvent('keydown', { key: '0', bubbles: true, cancelable: true }));
  await espera(20);
  confere(Math.abs(vista().z - 1) < 1e-9, 'lousa: a tecla 0 volta a 100%', vista());
  for (let i = 0; i < 12; i++) { caixa.dispatchEvent(new w.WheelEvent('wheel', { deltaY: -200, ctrlKey: true, bubbles: true, cancelable: true })); await espera(5); }
  await espera(20);
  confere(Math.abs(vista().z - 4) < 1e-9, 'lousa: o zoom para em 400%', vista());

  for (let i = 0; i < 12; i++) { caixa.dispatchEvent(new w.WheelEvent('wheel', { deltaY: 200, ctrlKey: true, bubbles: true, cancelable: true })); await espera(5); }
  await espera(20);
  confere(vista().z < 0.4 && caixa.style.backgroundImage === 'none', 'lousa: a grade some abaixo de 40%', { z: vista().z, bg: caixa.style.backgroundImage });
  confere(Math.abs(vista().z - 0.1) < 1e-9, 'lousa: o zoom para em 10%', vista());
  caixa.dispatchEvent(new w.KeyboardEvent('keydown', { key: '0', bubbles: true, cancelable: true }));
  await espera(20);
  confere(caixa.style.backgroundImage === '', 'lousa: a grade volta no zoom normal', caixa.style.backgroundImage);

  // A pinça do trackpad no Safari e no app do macOS (WKWebView) chega como gesto, com a escala
  // acumulada desde o começo, e não como roda com ctrlKey.
  const gesto = (tipo, scale, x, y) => {
    const e = new w.Event(tipo, { bubbles: true, cancelable: true });
    Object.assign(e, { scale, clientX: x, clientY: y });
    caixa.dispatchEvent(e);
    return e;
  };
  const g0 = vista();
  const ini = gesto('gesturestart', 1, 200, 100);
  confere(ini.defaultPrevented, 'pinça do macOS: segura o zoom da página');
  gesto('gesturechange', 1.5, 200, 100);
  await espera(5);
  const g1 = gesto('gesturechange', 2, 200, 100);
  await espera(20);
  const gv = vista();
  confere(g1.defaultPrevented && gv && Math.abs(gv.z - g0.z * 2) < 1e-9, 'pinça do macOS: a escala é a do gesto, sem acumular os passos', { g0, gv });
  if (gv) {
    const mx0 = (200 - g0.x) / g0.z;
    const mx1 = (200 - gv.x) / gv.z;
    confere(Math.abs(mx0 - mx1) < 0.5, 'pinça do macOS: amplia em torno do cursor', { mx0, mx1 });
  }
  // o WebKit pode mandar a roda com ctrlKey junto com o gesto: não amplia duas vezes
  caixa.dispatchEvent(new w.WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX: 200, clientY: 100, bubbles: true, cancelable: true }));
  await espera(20);
  confere(Math.abs(vista().z - gv.z) < 1e-9, 'pinça do macOS: a roda com Ctrl durante o gesto não amplia de novo', vista());
  gesto('gesturechange', 0.5, 200, 100);
  gesto('gestureend', 0.5, 200, 100);
  await espera(20);
  confere(Math.abs(vista().z - g0.z * 0.5) < 1e-9, 'pinça do macOS: fechar os dedos reduz', vista());
  const solto = gesto('gesturechange', 3, 200, 100);
  await espera(20);
  confere(!solto.defaultPrevented && Math.abs(vista().z - g0.z * 0.5) < 1e-9, 'pinça do macOS: depois do fim, nada muda', vista());
  caixa.dispatchEvent(new w.WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX: 200, clientY: 100, bubbles: true, cancelable: true }));
  await espera(20);
  confere(vista().z > g0.z * 0.5 * 1.5, 'lousa: o Ctrl com a roda continua ampliando depois do gesto', vista());
  caixa.dispatchEvent(new w.KeyboardEvent('keydown', { key: '0', bubbles: true, cancelable: true }));
  await espera(20);

  // Fluxo: o painel começa com o convite e só mostra o quadro depois da gravação. A roda e a pinça
  // têm de ficar ligadas no quadro que aparece depois, e não só numa lousa que já existia.
  {
    w.__estado.setState({ rastro: null, fluxo: null });
    await espera(80);
    confere(!!w.document.getElementById('fluxoVazio') && !w.document.getElementById('fluxoVivo'), 'fluxo: começa com o convite, sem o quadro');
    const svgFluxo = '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="200" viewBox="0 0 300 200"><g class="fx-no" data-no="0"><rect x="10" y="10" width="120" height="40"/></g></svg>';
    w.__estado.setState({
      rastro: { id: 7, total: 4, gravados: 4 },
      passo: 0,
      passoVisto: { passo: 0, linha: 1 },
      fluxo: { rastro: 7, passo: 0, ativa: 'a.gandr:', pilha: [], cartoes: [{ chave: 'a.gandr:', titulo: 'principal', svg: svgFluxo, nos: [1], arestas: [], atual: 0, esperando: [], erro: '' }], erro: '' },
    });
    await espera(120);
    const quadro = w.document.getElementById('fluxoVivo');
    const mundoF = () => quadro?.querySelector('.diagrama-mundo, [style*="scale("]');
    const vistaF = () => {
      const t = mundoF()?.style.transform || '';
      const m = t.match(/translate\(([-\d.]+)px,\s*([-\d.]+)px\)\s*scale\(([-\d.]+)\)/);
      return m ? { x: +m[1], y: +m[2], z: +m[3] } : null;
    };
    confere(!!quadro && !!vistaF(), 'fluxo: o quadro aparece depois da gravação', mundoF()?.outerHTML?.slice(0, 120));
    if (quadro && vistaF()) {
      const f0 = vistaF();
      const ini = new w.Event('gesturestart', { bubbles: true, cancelable: true });
      Object.assign(ini, { scale: 1, clientX: 100, clientY: 80 });
      quadro.dispatchEvent(ini);
      const mud = new w.Event('gesturechange', { bubbles: true, cancelable: true });
      Object.assign(mud, { scale: 2, clientX: 100, clientY: 80 });
      quadro.dispatchEvent(mud);
      const fimG = new w.Event('gestureend', { bubbles: true, cancelable: true });
      Object.assign(fimG, { scale: 2, clientX: 100, clientY: 80 });
      quadro.dispatchEvent(fimG);
      await espera(30);
      const f1 = vistaF();
      confere(ini.defaultPrevented && f1 && Math.abs(f1.z - f0.z * 2) < 1e-9, 'fluxo: a pinça do macOS amplia o quadro que apareceu depois', { f0, f1 });
      const roda = new w.WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX: 100, clientY: 80, bubbles: true, cancelable: true });
      quadro.dispatchEvent(roda);
      await espera(30);
      confere(roda.defaultPrevented && vistaF().z > f1.z, 'fluxo: o Ctrl com a roda amplia o quadro que apareceu depois', vistaF());
      const anda = new w.WheelEvent('wheel', { deltaY: 30, clientX: 100, clientY: 80, bubbles: true, cancelable: true });
      const antes = vistaF();
      quadro.dispatchEvent(anda);
      await espera(30);
      confere(anda.defaultPrevented && Math.abs(vistaF().y - (antes.y - 30)) < 0.01, 'fluxo: a roda sem Ctrl move o quadro', { antes, depois: vistaF() });
    }
    w.__estado.setState({ rastro: null, fluxo: null });
    await espera(80);
  }

  // Baixar SVG: no escuro, o arquivo leva as cores da tela e o fundo da lousa; no claro, é o do núcleo.
  w.document.getElementById('btBaixarSvg').click();
  await espera(20);
  confere(typeof baixado === 'string' && baixado.startsWith('<svg'), 'baixar no escuro: sai um SVG', String(baixado).slice(0, 40));
  const arquivo = new w.DOMParser().parseFromString(baixado || '<svg/>', 'image/svg+xml');
  const fundoArq = arquivo.querySelector('svg > rect[x="0"][y="0"]');
  const lousaCor = w.getComputedStyle(caixa).backgroundColor;
  confere(fundoArq && fundoArq.getAttribute('fill') === lousaCor, 'baixar no escuro: o fundo tem a cor da lousa', fundoArq?.getAttribute('fill'));
  const clarasArq = [...arquivo.querySelectorAll('[fill]')].filter((e) => /^#(ffffff|f4f2ee)$/i.test(e.getAttribute('fill')));
  confere(clarasArq.length === 0, 'baixar no escuro: nenhuma cor clara fixa sobra', clarasArq.length);
  confere(!/class=/.test(baixado || ''), 'baixar no escuro: o arquivo não depende do estilo do editor');
  w.document.documentElement.dataset.tema = 'claro';
  baixado = null;
  w.document.getElementById('btBaixarSvg').click();
  await espera(20);
  confere(baixado === desenhos.classes, 'baixar no claro: sai o arquivo do núcleo, sem mudança');

  confere(erros.length === 0, 'lousa: sem erros na página', erros.slice(0, 3));
  w.close();
}

// ----- estruturas no passo a passo: o desenho acompanha cada passo ---------------------------
// O rastro de um programa com pilha e fila passa, passo a passo, pelo componente das
// estruturas (o mesmo da Memória e do Teste de mesa): o valor que entrou fica marcado,
// a frase diz o que o passo fez e as peças que ficam mantêm a chave para deslizar.
{
  const codigo = '#nível estruturas\nimportar { Pilha, Fila } de estruturas;\nvar p = novo Pilha<inteiro>();\np.empilhar(3);\np.empilhar(7);\np.desempilhar();\nvar f = novo Fila<texto>();\nf.enfileirar("Ana");\nf.enfileirar("Bia");\nf.desenfileirar();\nescreva(f.tamanho());\n';
  const r = g.rastrear(codigo, '', 0);
  confere(r.erro === null && r.passos.length > 8, 'passo a passo: o rastro da pilha e da fila', r.erro);
  const entrada = `
    import { createRoot } from 'react-dom/client';
    import { flushSync } from 'react-dom';
    import { Estruturas } from './paineis/Estruturas';
    import { mudancasDaCena } from './paineis/mudancasDaCena';
    const raiz = createRoot(document.getElementById('raiz'));
    window.__mudancas = mudancasDaCena;
    window.__mostrar = (p, ant) => flushSync(() => raiz.render(<Estruturas p={p} ant={ant} id="tEstruturas" />));
  `;
  const pacote = await build({
    stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'tsx' },
    bundle: true,
    format: 'iife',
    write: false,
    jsx: 'automatic',
    absWorkingDir: join(web, 'ui'),
    loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
  });
  const erros = [];
  const vc = new VirtualConsole();
  vc.on('error', (...a) => erros.push(a.map(String).join(' ')));
  vc.on('jsdomError', (e) => { if (!/Not implemented/.test(e.message)) erros.push(e.message); });
  const dom = new JSDOM(`<!doctype html><html data-tema="escuro"><head><style>${css}</style></head><body><div class="estrutura-imagem"></div><div id="raiz"></div></body></html>`,
    { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: vc });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.eval(pacote.outputFiles[0].text);
  const espera = (ms) => new Promise((ok) => setTimeout(ok, ms));

  // os passos em que a pilha ou a fila mudou, na ordem do programa
  const frases = [];
  const marcas = [];
  const chavesQueFicam = [];
  let ant = null;
  for (const p of r.passos) {
    w.__mostrar(p, ant);
    await espera(5);
    for (const fig of w.document.querySelectorAll('#tEstruturas .estrutura')) {
      const frase = fig.querySelector('.estrutura-passo')?.textContent || '';
      if (!frase) continue;
      frases.push(frase);
      marcas.push({ frase, novas: [...fig.querySelectorAll('.d-nova')].map((e) => e.parentElement.textContent), mudaram: fig.querySelectorAll('.d-mudou').length });
    }
    const antes = new Map((ant?.desenhos || []).map((d) => [d.id, d]));
    for (const d of p.desenhos || []) {
      const v = antes.get(d.id);
      if (!v || v.texto === d.texto) continue;
      const chaves = new Set((v.cena.pecas || []).map((x) => x.chave));
      chavesQueFicam.push((d.cena.pecas || []).filter((x) => x.tipo === 'caixa' && chaves.has(x.chave)).length);
    }
    ant = p;
  }
  for (const esperada of ['Entrou 3 no topo.', 'Entrou 7 no topo.', 'Saiu 7 do topo; agora o topo é 3.', 'Entrou "Ana" no fim.', 'Entrou "Bia" no fim.', 'Saiu "Ana" da frente; agora a frente é "Bia".']) {
    confere(frases.includes(esperada), `passo a passo: a estrutura diz "${esperada}"`, frases);
  }
  const sete = marcas.find((m) => m.frase === 'Entrou 7 no topo.');
  confere(sete && sete.novas.length === 1 && sete.novas[0] === '7', 'passo a passo: no desenho, só o 7 empilhado fica marcado como novo', sete);
  const saiu = marcas.find((m) => m.frase.startsWith('Saiu 7 '));
  confere(saiu && saiu.novas.length === 0 && saiu.mudaram === 0, 'passo a passo: ao desempilhar nada fica marcado à toa', saiu);
  confere(chavesQueFicam.some((n) => n > 0), 'passo a passo: as peças que ficam têm a mesma chave (deslizam, não piscam)', chavesQueFicam);
  // sem passo anterior (o primeiro passo ou o Teste de mesa recém-aberto), nada marcado
  w.__mostrar(r.passos.at(-1), null);
  await espera(5);
  confere(!w.document.querySelector('#tEstruturas .d-nova, #tEstruturas .d-mudou, #tEstruturas .estrutura-passo'), 'passo a passo: sem o passo anterior, nada fica marcado');

  // vetor: um valor trocado no mesmo lugar e uma troca de lugar (como na ordenação)
  const cx = (chave, x, texto) => ({ tipo: 'caixa', chave, x, y: 10, largura: 40, altura: 34, texto, papel: 'valor' });
  const antesV = { pecas: [cx('v4#0', 0, '4'), cx('v8#0', 44, '8'), cx('v2#0', 88, '2'), { tipo: 'texto', chave: 'p3', x: 0, y: 60, texto: '0' }] };
  const troca = w.__mudancas({ pecas: [cx('v4#0', 0, '4'), cx('v5#0', 44, '5'), cx('v2#0', 88, '2')] }, antesV);
  confere(troca.resumo === '8 virou 5.' && troca.mudaram.has('v5#0') && troca.novas.size === 0, 'passo a passo: no vetor, um valor novo no mesmo lugar é "8 virou 5"', { ...troca, novas: [...troca.novas], mudaram: [...troca.mudaram] });
  const ordem = w.__mudancas({ pecas: [cx('v4#0', 0, '4'), cx('v2#0', 44, '2'), cx('v8#0', 88, '8')] }, antesV);
  confere(ordem.resumo === '2 e 8 trocaram de lugar.' && ordem.mudaram.size === 2, 'passo a passo: a troca de dois valores aparece como troca de lugar', ordem.resumo);
  const igualV = w.__mudancas(antesV, antesV);
  confere(igualV.resumo === '' && igualV.novas.size === 0 && igualV.mudaram.size === 0, 'passo a passo: sem mudança, sem frase');

  // as marcas seguem o tema: o que entrou e o que mudou têm a cor de aviso, a mesma da grade
  const raizCss = w.getComputedStyle(w.document.documentElement);
  const svg = w.document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('class', 'desenho-svg');
  const nova = w.document.createElementNS('http://www.w3.org/2000/svg', 'rect');
  nova.setAttribute('class', 'd-caixa d-nova');
  const mudou = w.document.createElementNS('http://www.w3.org/2000/svg', 'rect');
  mudou.setAttribute('class', 'd-destaque d-mudou');
  svg.append(nova, mudou);
  w.document.querySelector('.estrutura-imagem').appendChild(svg);
  for (const tema of ['escuro', 'claro']) {
    w.document.documentElement.dataset.tema = tema;
    confere(w.getComputedStyle(nova).stroke === 'var(--aviso)' && raizCss.getPropertyValue('--aviso').trim() !== '', `passo a passo, ${tema}: o valor novo usa a cor de aviso`, w.getComputedStyle(nova).stroke);
    confere(w.getComputedStyle(mudou).stroke === 'var(--aviso)', `passo a passo, ${tema}: o valor que mudou usa a cor de aviso, mesmo com destaque`, w.getComputedStyle(mudou).stroke);
  }
  confere(erros.length === 0, 'passo a passo: sem erros na página', erros.slice(0, 3));
  w.close();
}

console.log(`${total - falhas} de ${total} verificações dos diagramas passaram`);
if (falhas) process.exit(1);
