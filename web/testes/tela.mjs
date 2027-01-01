// O editor como o aluno usa, montado inteiro num DOM simulado (jsdom): a janela
// que estreita não perde o código, Ctrl+Enter roda sem mexer no texto, os
// diálogos abrem com o foco certo, e o estilo do editor vale sobre o do
// CodeMirror.
//
//   node web/testes/tela.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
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

const pacote = await build({
  entryPoints: [join(web, 'ui', 'src', 'main.tsx')],
  bundle: true,
  format: 'iife',
  write: false,
  jsx: 'automatic',
  absWorkingDir: join(web, 'ui'),
  loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
  define: { 'process.env.NODE_ENV': '"production"' },
  logLevel: 'silent',
});
const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
const html = readFileSync(join(web, 'dist', 'index.html'), 'utf8')
  .replace(/<script[^>]*src=[^>]*><\/script>/g, '')
  .replace(/<link rel="stylesheet"[^>]*>/, `<style>${css}</style>`);

const erros = [];
const vc = new VirtualConsole();
vc.on('error', (...a) => erros.push(a.map(String).join(' ')));
vc.on('jsdomError', (e) => {
  if (!/Not implemented/.test(e.message)) erros.push(e.message);
});
const dom = new JSDOM(html, { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: vc });
const w = dom.window;
const nada = () => {};
// a janela muda de largura no meio do teste
let estreita = false;
const ouvintes = new Set();
w.matchMedia = (q) => ({
  get matches() { return /max-width/.test(q) && estreita; },
  addEventListener: (_, f) => /max-width/.test(q) && ouvintes.add(f), removeEventListener: (_, f) => ouvintes.delete(f), addListener: nada, removeListener: nada,
});
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
w.Range.prototype.getClientRects = () => [];
w.Range.prototype.getBoundingClientRect = () => ({ top: 0, left: 0, right: 0, bottom: 0, width: 0, height: 0 });
w.Element.prototype.scrollIntoView = nada;
w.Element.prototype.scrollTo = nada;
w.scrollTo = nada;
w.TextDecoder = TextDecoder;
w.fetch = async () => new w.Response('', { status: 404 });
w.Worker = class {
  constructor() {
    throw new Error('sem trabalhador no teste');
  }
};
for (const f of ['projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) w.eval(readFileSync(join(web, f), 'utf8'));
w.eval(pacote.outputFiles[0].text);
await new Promise((r) => setTimeout(r, 800));

const d = w.document;
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
const visao = () => { const c = d.querySelector('.cm-content'); return (c.cmTile && c.cmTile.root && c.cmTile.root.view) || c.cmView.view; };
const texto = () => visao().state.doc.toString();
const tecla = (el, o) => el.dispatchEvent(new w.KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...o }));
const codigo = 'var a = 1;\nescreva(a);\n';

// ----- o arquivo aberto do computador --------------------------------------------------------
{
  const abas = () => [...d.querySelectorAll('.abas-trilho [role=tab]')].map((a) => a.textContent.trim() + (a.querySelector('.marca-principal') ? ' (principal)' : ''));
  let escolhido = null;
  w.HTMLInputElement.prototype.click = function () {
    if (this.type !== 'file') return;
    Object.defineProperty(this, 'files', { value: [escolhido] });
    this.onchange();
  };
  const abrir = async (nome, conteudo) => {
    escolhido = { name: nome, arrayBuffer: async () => new TextEncoder().encode(conteudo) };
    tecla(d.body, { key: 'k', code: 'KeyK', ctrlKey: true });
    await espera(300);
    [...d.querySelectorAll('[cmdk-item]')].find((i) => /Abrir arquivo do computador/.test(i.textContent))?.click();
    await espera(500);
    return d.querySelector('[data-sonner-toast]')?.textContent || '';
  };
  // na primeira visita o projeto só tem o exemplo de boas-vindas
  await abrir('media.gandr', 'escreva(7);\n');
  confere(abas().join() === 'programa.gandr,media.gandr (principal)', 'na primeira visita, Executar passa a rodar o arquivo que a pessoa abriu', abas());
  confere(texto() === 'escreva(7);\n', 'o arquivo aberto aparece no editor', texto());
  // com um programa da pessoa no projeto, o principal fica e o aviso diz qual é
  const dito = await abrir('ajuda.gandr', 'escreva(8);\n');
  confere(abas().join() === 'programa.gandr,media.gandr (principal),ajuda.gandr', 'num projeto em uso o arquivo principal não muda', abas());
  confere(/Executar continua rodando media\.gandr/.test(dito), 'e o aviso diz qual arquivo o Executar roda', dito);
  await abrir('dados.csv', 'a,b\n1,2\n');
  confere(abas()[1] === 'media.gandr (principal)', 'um arquivo de dados não vira o principal', abas());
}

// ----- a janela que estreita monta o editor de novo, com o mesmo texto -----------------------
{
  const v = visao();
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: codigo } });
  for (const valor of [true, false]) {
    estreita = valor;
    for (const f of [...ouvintes]) f({ matches: valor });
    await espera(300);
    confere(!!d.querySelector(valor ? '.divisor-h' : '.divisor-v'), `a janela ${valor ? 'estreita empilha' : 'larga põe lado a lado'} o editor e os painéis sem recarregar`);
    confere(texto() === codigo, `o código continua no editor na janela ${valor ? 'estreita' : 'larga'}`, texto());
  }
  confere(visao() !== v, 'o editor foi montado de novo (é o caso que perdia o texto)');
}

// ----- teclado ---------------------------------------------------------------------------------
{
  tecla(d.querySelector('.cm-content'), { key: 'Enter', code: 'Enter', keyCode: 13, ctrlKey: true });
  await espera(50);
  confere(texto() === codigo, 'Ctrl+Enter não põe uma linha em branco no código', texto());

  tecla(d.body, { key: ',', code: 'Comma', ctrlKey: true });
  await espera(300);
  const janela = d.querySelector('.janela');
  confere(!!janela, 'as Preferências abrem');
  confere(d.activeElement === janela, 'o foco fica na janela, e não no botão Fechar (a dica dele comia o primeiro Esc)', d.activeElement?.outerHTML?.slice(0, 120));
  tecla(d.activeElement, { key: 'k', code: 'KeyK', ctrlKey: true });
  await espera(200);
  confere(!d.querySelector('[cmdk-root]'), 'Ctrl+K não abre a paleta por cima de um diálogo');
  tecla(d.activeElement, { key: 'Escape', code: 'Escape', keyCode: 27 });
  await espera(500);
  confere(!d.querySelector('.janela'), 'um Esc fecha as Preferências');
}

// ----- estilo ----------------------------------------------------------------------------------
{
  // o CodeMirror põe uma classe gerada na frente das regras dele: as nossas precisam de mais peso
  const soltas = [...css.matchAll(/(?:^|[}{,])([^{}@,]*\.cm-[^{}@,]*)(?=[,{])/g)].map((m) => m[1].trim()).filter((s) => !s.startsWith(':root:root:root'));
  confere(soltas.length === 0, 'toda regra .cm- do estilo montado vence a do CodeMirror', soltas.slice(0, 5));
}

// ----- realce ----------------------------------------------------------------------------------
{
  const { realcar } = createRequire(import.meta.url)(join(web, 'realce.js'));
  const h = realcar('fila.contem(3);\nse 3 contem x { }\n');
  confere(!/t-pal">contem<\/span>\(/.test(h) && /t-pal">contem</.test(h), 'depois do ponto, contem é um método; sozinho, é palavra da linguagem', h);
}

// ----- enunciado: tabela e bloco de código -------------------------------------------------------
{
  const { renderizarMarkdown } = createRequire(import.meta.url)(join(web, 'markdown.js'));
  const h = renderizarMarkdown('Exemplo:\n\n| Entrada | Saída |\n|---|:---:|\n| `4` | a \\| b |\n\nfim | sem tabela');
  confere(h.includes('<table><thead><tr><th>Entrada</th><th>Saída</th></tr></thead><tbody><tr><td><code>4</code></td><td>a | b</td></tr></tbody></table>'), 'a tabela do enunciado vira tabela', h);
  confere(h.endsWith('<p>fim | sem tabela</p>'), 'uma barra sozinha não vira tabela', h);
}

confere(erros.length === 0, 'a página não registra erros', erros.slice(0, 3));
console.log(falhas === 0 ? `tela: ${total} conferências, tudo certo` : `tela: ${falhas} de ${total} falharam`);
process.exit(falhas === 0 ? 0 : 1);
