// Confere o Aprender gandr.
//
// 1. Todos os programas: lê docs/aprender com o mesmo leitor da tela, roda cada trecho no
//    gandr.wasm (semente 7, sem limite de passos) e compara com a saída ou o erro escrito no
//    texto, pela mesma regra do botão Rodar. Desenha também os diagramas pedidos.
// 2. A tela: monta o Aprender num DOM simulado (jsdom) e confere o início, o índice, a busca
//    sem acento, a navegação, a lista "Nesta página", o Rodar e os desenhos.
//
//   node web/testes/aprender.mjs      (depois de sh web/montar.sh)
import { readdirSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const raiz = join(web, '..');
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
}

const pasta = join(raiz, 'docs', 'aprender');
const fontes = Object.fromEntries(
  readdirSync(pasta)
    .filter((f) => f.endsWith('.md'))
    .sort()
    .map((f) => [f.replace(/\.md$/, ''), readFileSync(join(pasta, f), 'utf8')]),
);

// ----- o leitor e a comparação, os mesmos da tela ---------------------------------------------
const leitor = await build({
  stdin: {
    contents: "export * from './conteudo'; export { montarRodada, confere, arquivosDo, PRINCIPAL } from './comparar';",
    resolveDir: join(web, 'ui', 'src', 'aprender'),
    loader: 'ts',
  },
  bundle: true,
  format: 'esm',
  write: false,
  logLevel: 'silent',
});
const A = await import('data:text/javascript;base64,' + Buffer.from(leitor.outputFiles[0].text).toString('base64'));

const topicos = Object.entries(fontes).map(([id, texto]) => A.lerTopico(id, texto));
confere(topicos.length >= 40, 'há pelo menos 40 tópicos', topicos.length);
for (const t of topicos) {
  confere(t.titulo && t.parte && t.resumo, `${t.id}: título, parte e resumo`, { titulo: t.titulo, parte: t.parte });
}

// ----- cada programa, pelo núcleo --------------------------------------------------------------
const modulo = await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm')));
const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(modulo);
const SEMENTE = 7;

function rodar(t) {
  const arquivos = A.arquivosDo(t);
  const bruto = t.modulos.length
    ? g.executarProjeto({ principal: A.PRINCIPAL, arquivos }, t.entrada ?? '', 0, SEMENTE)
    : g.executar(t.codigo, t.entrada ?? '', 0, SEMENTE);
  return A.montarRodada(bruto, arquivos);
}

let trechos = 0;
let desenhos = 0;
for (const topico of topicos) {
  for (const b of topico.blocos) {
    if (b.tipo !== 'trecho') continue;
    const t = b.trecho;
    trechos++;
    const onde = `${topico.id}.md:${t.linha}`;
    confere(t.erro ? t.erroEsperado !== undefined : t.saida !== undefined, `${onde}: o texto mostra a saída ou o erro`);
    let r;
    try {
      r = rodar(t);
    } catch (e) {
      confere(false, `${onde}: o núcleo rodou`, String(e));
      continue;
    }
    confere(A.confere(t, r), `${onde}: ${t.erro ? 'dá o erro do texto' : 'sai como no texto'}`, t.erro ? { esperado: t.erroEsperado, veio: r.erros } : { esperado: t.saida, veio: r.saida, erros: r.erros });
    if (t.diagrama) {
      desenhos++;
      let ok = false;
      let detalhe = '';
      try {
        if (t.diagrama === 'classes') ok = /^<svg/.test(g.diagramaClasses(t.codigo).svg ?? '');
        else if (t.diagrama === 'fluxo') ok = /^<svg/.test(g.fluxograma(t.codigo, t.funcao ?? '').svg ?? '');
        else if (t.diagrama === 'chamadas') ok = /^<svg/.test(g.arvoreChamadas({ principal: A.PRINCIPAL, arquivos: A.arquivosDo(t) }, t.entrada ?? '', 0, SEMENTE).svg ?? '');
        else if (t.diagrama === 'memoria') {
          const rs = g.rastrear(`${t.codigo}\nescreva("");\n`, t.entrada ?? '', 0, SEMENTE);
          const ultimo = rs.passos?.[rs.passos.length - 1];
          ok = !!ultimo && (ultimo.globais?.length > 0 || ultimo.quadros?.some((q) => q.variaveis.length > 0));
        }
      } catch (e) {
        detalhe = String(e);
      }
      confere(ok, `${onde}: desenha o diagrama ${t.diagrama}`, detalhe || undefined);
    }
  }
}
confere(trechos >= 200, 'há pelo menos 200 programas no Aprender', trechos);
console.log(`aprender: ${trechos} programas e ${desenhos} diagramas conferidos no núcleo`);

// ----- links internos apontam para tópicos que existem -----------------------------------------
for (const [id, texto] of Object.entries(fontes)) {
  for (const m of texto.matchAll(/\]\(([^)#\s]+\.md)(#[^)]*)?\)/g)) {
    const alvo = m[1];
    if (alvo.startsWith('../livro/')) {
      let existe = true;
      try { readFileSync(join(raiz, 'docs', 'livro', alvo.slice('../livro/'.length))); } catch { existe = false; }
      confere(existe, `${id}.md: o link ${alvo} leva a um capítulo do livro`);
    } else if (!/^https?:/.test(alvo)) {
      confere(alvo.replace(/^\.\//, '').replace(/\.md$/, '') in fontes, `${id}.md: o link ${alvo} leva a um tópico`);
    }
  }
}

// ----- texto sem travessão nem ponto médio -----------------------------------------------------
for (const [id, texto] of Object.entries(fontes)) {
  confere(!/[\u2014\u2013\u00b7]/.test(texto), `${id}.md: sem travessão, meia-risca nem ponto médio`);
}

// ----- a tela ----------------------------------------------------------------------------------
{
  const virtual = {
    name: 'aprender-teste',
    setup(b) {
      b.onResolve({ filter: /^\.\/fontes$/ }, (a) => (a.importer.includes('aprender') ? { path: 'fontes', namespace: 'teste' } : undefined));
      b.onResolve({ filter: /^\.\.\/nucleo$/ }, (a) => (/aprender[\\/]trabalho/.test(a.importer) ? { path: 'nucleo', namespace: 'teste' } : undefined));
      b.onLoad({ filter: /^fontes$/, namespace: 'teste' }, () => ({
        contents: `import { lerTopico } from './conteudo';
          const brutos = ${JSON.stringify(fontes)};
          export const TOPICOS = Object.entries(brutos).map(([id, t]) => lerTopico(id, t));
          export const carregarLivro = async () => [];`,
        resolveDir: join(web, 'ui', 'src', 'aprender'),
        loader: 'ts',
      }));
      b.onLoad({ filter: /^nucleo$/, namespace: 'teste' }, () => ({
        contents: `export class Trabalhador {
            constructor(nome) { this.nome = nome; this.carregado = Promise.resolve({ ok: true, versao: 'teste' }); }
            async chamar(op, ...args) { window.__chamadas.push(op); return window.__gandr[op](...args); }
          }`,
        loader: 'js',
      }));
    },
  };
  const entrada = `
    import { createRoot } from 'react-dom/client';
    import * as Tooltip from '@radix-ui/react-tooltip';
    import { CascaAprender } from './aprender/Casca';
    import { abrirAprender, irPara, useAprender } from './aprender/estado';
    window.__aprender = { abrirAprender, irPara, useAprender };
    createRoot(document.getElementById('raiz')).render(<Tooltip.Provider><CascaAprender /></Tooltip.Provider>);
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
    plugins: [virtual],
    logLevel: 'silent',
  });
  const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
  const erros = [];
  const vc = new VirtualConsole();
  vc.on('error', (...a) => erros.push(a.map(String).join(' ')));
  vc.on('jsdomError', (e) => { if (!/Not implemented|Could not parse CSS/.test(e.message)) erros.push(e.message); });
  const dom = new JSDOM(`<!doctype html><html data-tema="claro"><head><style>${css}</style></head><body><div id="raiz"></div></body></html>`,
    { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: vc });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.Element.prototype.scrollIntoView = nada;
  w.Element.prototype.scrollTo = nada;
  w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
  w.fetch = async () => ({ ok: false, status: 404, text: async () => '', json: async () => ({}), arrayBuffer: async () => new ArrayBuffer(0) });
  w.__gandr = g;
  w.__chamadas = [];
  for (const f of ['projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js', 'realce.js']) {
    try { w.eval(readFileSync(join(web, 'dist', f), 'utf8')); } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  const espera = (ms) => new Promise((r) => setTimeout(r, ms));
  const doc = w.document;
  const texto = (sel) => doc.querySelector(sel)?.textContent ?? '';
  const ate = async (cond, ms = 3000) => {
    for (let i = 0; i < ms / 25; i++) {
      if (cond()) return true;
      await espera(25);
    }
    return cond();
  };

  await espera(200);
  // F1 abre
  doc.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'F1', bubbles: true, cancelable: true }));
  confere(await ate(() => doc.querySelector('.aprender')), 'tela: F1 abre o Aprender', erros.slice(0, 3));
  confere(await ate(() => doc.querySelector('.ap-inicio')), 'tela: abre no início');
  const sumario = doc.querySelectorAll('.ap-sumario-titulo');
  confere(sumario.length === topicos.length, 'tela: o início lista todos os tópicos', sumario.length);
  const itens = doc.querySelectorAll('.ap-indice .ap-indice-item');
  confere(itens.length >= topicos.length, 'tela: o índice tem todos os tópicos', itens.length);
  confere(/Aprender/.test(texto('.ap-inicio h1')), 'tela: título do início', texto('.ap-inicio h1'));
  confere(!doc.querySelector('.aprender [class*="ladrilho"], .aprender [class*="chip"]'), 'tela: sem ladrilho nem chip');
  // os botões do índice, do sumário e da marca são texto, sem o botão nativo do sistema
  for (const sel of ['.ap-marca', '.ap-indice-item', '.ap-sumario li button']) {
    const el = doc.querySelector(sel);
    const cs = el && w.getComputedStyle(el);
    confere(cs && cs.getPropertyValue('appearance') === 'none' && /^0(px)?$/.test(cs.getPropertyValue('border-top-width') || '0'), `tela: ${sel} sem botão nativo`, cs && { appearance: cs.getPropertyValue('appearance'), borda: cs.getPropertyValue('border-top-width') });
  }
  const itemAtual = doc.querySelector('.ap-indice-item[aria-current="page"]');
  confere(itemAtual && /^0(px)?$/.test(w.getComputedStyle(itemAtual).getPropertyValue('border-top-width') || '0'), 'tela: item atual do índice sem borda');

  // busca sem acento leva ao tópico de herança
  const campo = doc.querySelector('.ap-busca input');
  confere(!!campo, 'tela: há o campo de busca');
  const definir = Object.getOwnPropertyDescriptor(w.HTMLInputElement.prototype, 'value').set;
  campo.focus();
  campo.dispatchEvent(new w.FocusEvent('focus', { bubbles: true }));
  definir.call(campo, 'heranca');
  campo.dispatchEvent(new w.Event('input', { bubbles: true }));
  confere(await ate(() => doc.querySelectorAll('.ap-achado').length > 0), 'tela: "heranca" sem acento acha resultados');
  confere(/[Hh]eran[cç]a/.test(texto('.ap-achado')), 'tela: o primeiro achado fala de herança', texto('.ap-achado'));
  campo.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
  confere(await ate(() => /[Hh]eran[cç]a/.test(texto('.ap-artigo h1'))), 'tela: Enter abre o tópico achado', texto('.ap-artigo h1'));
  confere(await ate(() => doc.querySelectorAll('.ap-nesta a, .ap-nesta button').length > 0), 'tela: o tópico mostra "Nesta página"');

  // um tópico com saída: Rodar compara
  const primeiro = topicos[0];
  w.__aprender.irPara(primeiro.id);
  confere(await ate(() => texto('.ap-artigo h1') === primeiro.titulo), 'tela: irPara abre o primeiro tópico', texto('.ap-artigo h1'));
  const rodarBt = await ate(() => doc.querySelector('.ap-acao-rodar')) && doc.querySelector('.ap-acao-rodar');
  confere(!!rodarBt, 'tela: o trecho tem o botão Rodar');
  rodarBt?.click();
  confere(await ate(() => /Igual à saída do texto/.test(texto('.ap-confere'))), 'tela: Rodar mostra que bate com o texto', texto('.ap-confere'));
  confere(doc.querySelectorAll('.ap-codigo .ap-linha').length > 0, 'tela: o código sai com linhas numeradas');
  confere(doc.querySelector('.ap-codigo [class^="r-"]'), 'tela: o código sai realçado');
  confere(texto('.ap-vizinho-prox').includes(topicos[1].titulo), 'tela: há o link para o próximo tópico', texto('.ap-vizinho-prox'));

  // um tópico com erro esperado
  const comErro = topicos.find((t) => t.blocos.some((b) => b.tipo === 'trecho' && b.trecho.erro));
  w.__aprender.irPara(comErro.id);
  await ate(() => texto('.ap-artigo h1') === comErro.titulo);
  const figuras = [...doc.querySelectorAll('.ap-artigo figure')];
  const idx = comErro.blocos.filter((b) => b.tipo === 'trecho').findIndex((b) => b.trecho.erro);
  figuras[idx]?.querySelector('.ap-acao-rodar')?.click();
  confere(await ate(() => /Deu o erro que o texto mostra/.test(figuras[idx]?.textContent ?? '')), `tela: Rodar no trecho com erro (${comErro.id})`, figuras[idx]?.querySelector('.ap-confere')?.textContent);

  // os desenhos: classes e memória
  for (const tipo of ['classes', 'memoria', 'fluxo']) {
    const t = topicos.find((x) => x.blocos.some((b) => b.tipo === 'trecho' && b.trecho.diagrama === tipo));
    if (!t) { confere(false, `há um trecho com diagrama ${tipo}`); continue; }
    w.__aprender.irPara(t.id);
    await ate(() => texto('.ap-artigo h1') === t.titulo);
    const sel = tipo === 'memoria' ? '.ap-diagrama svg [class^="ap-mem"]' : '.ap-diagrama svg';
    confere(await ate(() => doc.querySelector(sel), 5000), `tela: desenha o diagrama ${tipo} (${t.id})`, texto('.ap-diagrama'));
  }

  // Esc fecha
  doc.body.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  confere(await ate(() => !doc.querySelector('.aprender')), 'tela: Esc fecha');
  confere(erros.length === 0, 'tela: sem erros no console', erros.slice(0, 3));
}

// O app de computador fala com o núcleo por canais com nome (desktop/src-tauri/src/lib.rs). Todo
// Trabalhador da interface precisa de um canal com o mesmo nome, ou o app responde "canal desconhecido".
{
  const lib = readFileSync(join(raiz, 'desktop', 'src-tauri', 'src', 'lib.rs'), 'utf8');
  const nomes = new Set();
  const varrer = (pasta) => {
    for (const e of readdirSync(pasta, { withFileTypes: true })) {
      const p = join(pasta, e.name);
      if (e.isDirectory()) varrer(p);
      else if (/\.tsx?$/.test(e.name)) for (const m of readFileSync(p, 'utf8').matchAll(/new Trabalhador\(\s*'([^']+)'/g)) nomes.add(m[1]);
    }
  };
  varrer(join(web, 'ui', 'src'));
  confere(nomes.has('aprender'), 'o Aprender usa um Trabalhador com nome');
  for (const n of nomes) confere(lib.includes(`"${n}" => Ok(`), `o app de computador tem o canal "${n}"`);
  // O WebKit dos Macs mais antigos só entende -webkit-appearance e não entende :where().
  const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
  const regra = css.match(/\.ap-marca,\.ap-indice-item[^{]*\{([^}]*)\}/);
  confere(regra && /-webkit-appearance:none/.test(regra[1]) && /border:0/.test(regra[1]) && /background:(0 0|transparent)/.test(regra[1]),
    'estilo.css: os botões do Aprender perdem o botão nativo também no WebKit antigo', regra && regra[1]);
}

console.log(`${total - falhas}/${total} conferências passaram`);
if (falhas) process.exit(1);
