// O que cada tecla faz no editor: Enter, Tab, Backspace, `;`, chaves, aspas, colar,
// desfazer e o encontro delas com a lista de sugestões. Cada caso digita tecla por
// tecla no editor de web/ui (jsdom), com o servidor de linguagem de verdade.
//
//   node web/testes/teclas.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM } = requireUi('jsdom');
const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(new WebAssembly.Module(readFileSync(join(web, 'dist', 'gandr.wasm'))));

const pacote = await build({
  stdin: {
    contents: `
      import { montarEditor, editor, ligarSemantica } from './editor/editor';
      import { limparColado } from './editor/teclas';
      import { quaseIgual } from './editor/semantica';
      import { EditorView } from '@codemirror/view';
      import { undo } from '@codemirror/commands';
      import { completionStatus, currentCompletions, closeCompletion } from '@codemirror/autocomplete';
      window.__t = { montarEditor, editor, ligarSemantica, limparColado, quaseIgual, EditorView, undo, completionStatus, currentCompletions, closeCompletion };
    `,
    resolveDir: join(web, 'ui', 'src'),
    loader: 'ts',
  },
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  logLevel: 'silent',
});
const dom = new JSDOM('<!doctype html><html><body><div id="ed"></div></body></html>', { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
const w = dom.window;
w.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {} });
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
w.document.createRange = () => {
  const r = new w.Range();
  r.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
  r.getClientRects = () => [];
  return r;
};
w.eval(pacote.outputFiles[0].text);
const T = w.__t;
T.ligarSemantica({
  consultar: async (metodo, params, texto) => g.lsp({ principal: 'p.gandr', arquivos: { 'p.gandr': texto } }, 'p.gandr', metodo, params)?.resultado ?? null,
  ativo: () => 'p.gandr',
  abrirEm() {},
  editarArquivo() {},
  textoDe: () => null,
});
T.montarEditor(w.document.getElementById('ed'), { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
const v = T.editor();
const espera = (ms) => new Promise((ok) => setTimeout(ok, ms));

const CODIGO = { Enter: 13, Tab: 9, Backspace: 8, Escape: 27, '.': 190 };
/** Uma tecla, como o navegador faz: primeiro os atalhos; se ninguém pegou, a letra entra no texto. */
function tecla(k, mods = {}) {
  const e = new w.KeyboardEvent('keydown', { key: k, keyCode: CODIGO[k] || k.toUpperCase().charCodeAt(0), bubbles: true, cancelable: true, ...mods });
  v.contentDOM.dispatchEvent(e);
  if (e.defaultPrevented || k.length > 1 || mods.ctrlKey) return;
  const { from, to } = v.state.selection.main;
  if (v.state.facet(T.EditorView.inputHandler).some((f) => f(v, from, to, k, () => v.state.update({})))) return;
  v.dispatch({ ...v.state.replaceSelection(k), userEvent: 'input.type', scrollIntoView: false });
}
/** `{Tab}`, `{Enter}`, `{...}`: teclas; `{lista}`: espera as sugestões; o resto, letra por letra. */
async function digitar(t) {
  for (const m of t.matchAll(/\{(Enter|Tab|STab|Backspace|Escape|lista|desfazer)\}|([\s\S])/g)) {
    if (m[1] === 'lista') {
      for (let k = 0; k < 40 && T.completionStatus(v.state) !== 'active'; k++) await espera(10);
      await espera(90); // o Enter que já vinha no caminho não aceita a lista recém-aberta
    } else if (m[1] === 'desfazer') T.undo(v);
    else if (m[1] === 'STab') tecla('Tab', { shiftKey: true });
    else tecla(m[1] || (m[2] === '\n' ? 'Enter' : m[2]));
  }
}
function por(t) {
  T.closeCompletion(v);
  const a = t.indexOf('‸');
  const b = t.lastIndexOf('‸');
  const doc = t.replaceAll('‸', '');
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: a < 0 ? doc.length : a, head: a < 0 ? doc.length : b > a ? b - 1 : a } });
}
function ver() {
  const { from, to } = v.state.selection.main;
  const d = v.state.doc.toString();
  return from === to ? `${d.slice(0, from)}‸${d.slice(from)}` : `${d.slice(0, from)}‸${d.slice(from, to)}‸${d.slice(to)}`;
}

let falhas = 0;
let total = 0;
function confere(ok, nome, detalhe) {
  total++;
  if (ok) return;
  falhas++;
  console.log(`FALHOU: ${nome}\n${typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)}`);
}
async function caso(nome, antes, teclas, depois) {
  por(antes);
  await digitar(teclas);
  const r = ver();
  confere(r === depois, nome, `  ficou:    ${JSON.stringify(r)}\n  esperado: ${JSON.stringify(depois)}`);
}

// ----- programas inteiros, como um aluno digita --------------------------------------------------
await caso('algoritmo com se e senao', '', 'se (nota > 5) {\nescreva("a");\n} senao {\nescreva("b");\n}\nfim', 'se (nota > 5) {\n    escreva("a");\n} senao {\n    escreva("b");\n}\nfim‸');
await caso('classe com construtor e método', '', 'classe Conta {\nsaldo: real;\nconstrutor(s: real) {\nisto.saldo = s;\n}\n}\nx', 'classe Conta {\n    saldo: real;\n    construtor(s: real) {\n        isto.saldo = s;\n    }\n}\nx‸');
await caso('blocos do VisuAlg', '', 'se x > 1 entao\nescreva(1);\nsenao\nescreva(2);\nfimse\n', 'se x > 1 entao\n    escreva(1);\nsenao\n    escreva(2);\nfimse\n‸');
await caso('repita volta no ate', '', 'repita\nx = 1;\nate x > 1;\n', 'repita\n    x = 1;\nate x > 1;\n‸');
await caso('casos da escolha', '', 'escolha x {\ncaso 1: escreva(1);\ncaso 2:\nescreva(2);\npadrao:\nescreva(3);\n}\n', 'escolha x {\n    caso 1: escreva(1);\n    caso 2:\n        escreva(2);\n    padrao:\n        escreva(3);\n}\n‸');
await caso('conta que segue na outra linha', '', 'var a = 1 +\n2;\nb', 'var a = 1 +\n    2;\nb‸');

// ----- Enter -------------------------------------------------------------------------------------
await caso('Enter entre chaves abre o bloco', 'se a {‸}', '\n', 'se a {\n    ‸\n}');
await caso('Enter no meio do comentário', '    // um dois‸ tres', '\n', '    // um dois\n    // ‸tres');
await caso('Enter no fim do comentário', 'se a {\n    // um‸\n}', '\n', 'se a {\n    // um\n    ‸\n}');
await caso('/** abre a documentação', '/**‸', '\n', '/**\n * ‸\n */');
await caso('a documentação continua', '/**\n * oi‸\n */', '\n', '/**\n * oi\n * ‸\n */');
await caso('Enter no meio de um texto', 'escreva("oi ‸mundo");', '\n', 'escreva("oi " +\n        "‸mundo");');
await caso('Enter depois de um nome novo', '', 'var cont\n', 'var cont\n‸');
await caso('Enter com a palavra já inteira', '', 'enquanto x > 1 faca{lista}\n', 'enquanto x > 1 faca\n    ‸');
await caso('Enter aceita a sugestão que completa', '', 'escr{lista}\n', 'escreva(‸)');

// ----- fechos, aspas e ponto e vírgula --------------------------------------------------------------
await caso('passa por cima do ) que já existe', 'f(1‸)', ')', 'f(1)‸');
await caso('põe o ) que falta', 'f(g(1‸)', ')', 'f(g(1)‸)');
await caso('passa por cima da chave da linha de baixo', 'se a {\n    b;\n    ‸\n}', '}', 'se a {\n    b;\n}‸');
await caso('põe a } que falta', 'se a {\n    se b {\n        c;\n    ‸\n}', '}', 'se a {\n    se b {\n        c;\n    }‸\n}');
await caso('aspas: fecha e passa por cima', 'f("a‸")', '"', 'f("a"‸)');
await caso('aspas num comentário ficam sozinhas', '// ‸', '"', '// "‸');
await caso('apóstrofo dentro do texto', 'f("copo d‸")', "'", 'f("copo d\'‸")');
await caso('${ dentro do texto fecha sozinho', 'f("‸")', '${nome}!', 'f("${nome}!‸")');
await caso('; dentro dos parênteses vai para o fim', '', 'escreva("oi";', 'escreva("oi");‸');
await caso('desfazer devolve o ; para onde foi digitado', '', 'escreva("oi";{desfazer}', 'escreva("oi";‸)');
await caso('; por cima do ;', 'f(1)‸;', ';', 'f(1);‸');
await caso('; no texto é só um ;', 'f("a‸")', ';', 'f("a;‸")');
await caso('Backspace entre aspas vazias apaga as duas', '', 'f("{Backspace}', 'f(‸)');
await caso('envolver a seleção', 'x = ‸a + b‸;', '(', 'x = (‸a + b‸);');

// ----- Tab ---------------------------------------------------------------------------------------
await caso('Tab vai para o recuo do bloco', 'se a {\n    se b {\n‸\n    }\n}', '{Tab}', 'se a {\n    se b {\n        ‸\n    }\n}');
await caso('Tab no meio da linha anda até a coluna', 'x‸y', '{Tab}', 'x   ‸y');
await caso('Tab sai dos parênteses', 'f(1‸);', '{Tab}', 'f(1)‸;');
await caso('Tab sai do texto', 'f("a‸");', '{Tab}', 'f("a"‸);');
await caso('Tab com seleção recua as linhas', '‸a;\nb;‸', '{Tab}', '    ‸a;\n    b;‸');
await caso('Shift+Tab volta o recuo', '        x‸', '{STab}', '    x‸');
await caso('Tab sem esperar a lista', '', 'escr{Tab}', 'escreva(‸)');
await caso('se e Tab abre o bloco', '', 'se{lista}{Tab}', 'se ‸condicao‸ {\n    \n}');
await caso('para e Tab abre o laço com contador', '', 'para{lista}{Tab}', 'para ‸i‸ de 1 ate 10 {\n    \n}');
await caso('os campos do trecho andam com Tab', '', 'para{lista}{Tab}k{Tab}0{Tab}5{Tab}x', 'para k de 0 ate 5 {\n    x‸\n}');

// ----- sugestões ----------------------------------------------------------------------------------
async function lista(antes, teclas) {
  por(antes);
  await digitar(teclas);
  await espera(150);
  return T.completionStatus(v.state) === 'active' ? T.currentCompletions(v.state).map((o) => o.label) : null;
}
for (const [nome, antes, teclas] of [
  ['nome de variável nova', '', 'var c'],
  ['nome de função nova', '', 'funcao som'],
  ['parâmetro novo', '', 'funcao soma(a'],
  ['parâmetro de método', 'classe A {\n    ‸\n}', 'falar(t'],
  ['comentário', '', '// se'],
  ['comentário de bloco', '/* ‸ */', 'se'],
  ['texto', 'escreva("‸")', 'se'],
  ['número', '', 'var a = 1e'],
  ['ponto do número', '', 'var a = 1.'],
]) {
  const r = await lista(antes, teclas);
  confere(r === null, `a lista não abre em: ${nome}`, r?.slice(0, 5));
}
{
  let r = await lista('', 'se');
  confere(r?.[0] === 'se', 'a palavra digitada inteira vem primeiro', r?.slice(0, 4));
  r = await lista('', 'funcao f(a: in');
  confere(r?.[0] === 'inteiro' && !r.includes('inverter'), 'depois de : só aparecem tipos', r);
  r = await lista('var nota = 1;\nescreva("‸")', '${no');
  confere(r?.[0] === 'nota', 'dentro de ${ } a lista abre com as variáveis', r?.slice(0, 4));
  r = await lista('', 'esrceva');
  confere(r?.[0] === 'escreva', 'duas letras trocadas ainda acham escreva', r);
  r = await lista('', 'x');
  confere(!r?.includes('texto'), 'uma letra só não procura no meio dos nomes', r);
  r = await lista('', 'le');
  confere(r?.[0] === 'leia', 'leia vem antes das outras funções da biblioteca', r?.slice(0, 4));
  r = await lista('classe A {\n    ‸\n}', 'con');
  confere(/^construtor\(/.test(r?.[0]) && !r.includes('conectar'), 'no corpo da classe vem o construtor', r);
  r = await lista('funcao dobro(x: inteiro): inteiro { retorna x * 2; }\n‸', 'mapear([1], do');
  confere(r?.[0] === 'dobro', 'a função entra como valor', r?.slice(0, 4));
}
await caso('função como valor entra sem parênteses', 'funcao dobro(x: inteiro): inteiro { retorna x * 2; }\n‸', 'mapear([1], dob{lista}{Tab}', 'funcao dobro(x: inteiro): inteiro { retorna x * 2; }\nmapear([1], dobro‸)');
await caso('função sem parâmetros deixa o cursor depois', 'funcao oi() { escreva(1); }\n‸', 'oi{lista}{Tab}', 'funcao oi() { escreva(1); }\noi()‸');
confere(T.quaseIgual('equanto', 'enquanto') && T.quaseIgual('escreav', 'escreva') && !T.quaseIgual('conta', 'escreva'), 'erro de digitação de uma letra');

// ----- colar e desfazer ---------------------------------------------------------------------------
{
  const colar = (antes, t) => {
    por(antes);
    const limpo = T.limparColado(t);
    v.dispatch({ ...v.state.replaceSelection(limpo), userEvent: 'input.paste' });
    return ver();
  };
  let r = colar('se a {\n    ‸\n}', 'para i de 1 ate 3 {\nescreva(i);\n}');
  confere(r === 'se a {\n    para i de 1 ate 3 {\n        escreva(i);\n    }‸\n}', 'colar acerta o recuo', r);
  r = colar('', '\tescreva(“oi”);\u00a0');
  confere(r === '    escreva("oi"); ‸', 'colar de um PDF endireita aspas, tabulação e espaço', r);
  por('');
  await digitar('var a = 1;\nvar b = 2;');
  T.undo(v);
  confere(v.state.doc.toString().startsWith('var a = 1;\nvar b'), 'desfazer volta um pedaço, não as duas linhas', ver());
}

// ----- aspas de teclado com teclas mortas ------------------------------------------------------------
{
  por('escreva(‸)');
  v.dispatch({ changes: { from: 8, insert: '"' }, selection: { anchor: 9 }, userEvent: 'input.type.compose' });
  v.contentDOM.dispatchEvent(new w.CompositionEvent('compositionend', { data: '"', bubbles: true }));
  await espera(20);
  confere(ver() === 'escreva("‸")', 'a aspa de tecla morta também fecha', ver());
}

console.log(`${total - falhas} de ${total} verificações das teclas passaram`);
process.exit(falhas ? 1 : 0);
