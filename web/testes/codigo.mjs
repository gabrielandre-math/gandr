// O editor ligado ao servidor de linguagem como num IDE profissional: realce
// pelo significado, dicas no código, usos do nome (Shift+F12 e sob o cursor),
// Alt+Enter com as correções, a lâmpada e a estrutura do arquivo. Usa o
// gandr.wasm de verdade e monta o editor de web/ui num DOM simulado (jsdom).
//
//   node web/testes/codigo.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM } = requireUi('jsdom');

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)).slice(0, 600));
  }
}

const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(new WebAssembly.Module(readFileSync(join(web, 'dist', 'gandr.wasm'))));

const util = 'exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n';
const programa = [
  'importar { dobro } de "util";',
  'constante LIMITE = 10;',
  'classe Conta {',
  '    saldo: real = 0.0;',
  '    depositar(valor: real) {',
  '        isto.saldo = isto.saldo + valor;',
  '    }',
  '}',
  'função soma(a: inteiro, b: inteiro): inteiro {',
  '    retorna a + b;',
  '}',
  'var c = novo Conta();',
  'c.depositar(2.5);',
  'var total = soma(1, 2);',
  'var naoUso = 3;',
  'escreva(dobro(total), LIMITE);',
  '',
].join('\n');
const arquivos = { 'p.gandr': programa, 'util.gandr': util };
const lsp = (texto, metodo, params, ativo = 'p.gandr') => g.lsp({ principal: 'p.gandr', arquivos: { ...arquivos, [ativo]: texto } }, ativo, metodo, params);
const posDe = (texto, marca, desloc = 0) => {
  const antes = texto.slice(0, texto.indexOf(marca) + desloc);
  const linhas = antes.split('\n');
  return { line: linhas.length - 1, character: linhas.at(-1).length };
};

// ----- o servidor responde o que o editor pede ----------------------------------------------------

{
  const tokens = lsp(programa, 'textDocument/semanticTokens/full', {}).resultado;
  confere(Array.isArray(tokens?.data) && tokens.data.length > 0 && tokens.data.length % 5 === 0, 'tokens semânticos em grupos de cinco', tokens);
  const dicas = lsp(programa, 'textDocument/inlayHint', {}).resultado || [];
  const rotulos = dicas.map((d) => d.label);
  confere(rotulos.includes('a:') && rotulos.includes('b:'), 'dica com o nome dos parâmetros de soma(1, 2)', rotulos);
  confere(rotulos.includes(': inteiro'), 'dica com o tipo de var total', rotulos);
  confere(!rotulos.includes(': Conta'), 'sem dica de tipo depois de novo Conta()', rotulos);
  confere(!rotulos.some((r) => r.startsWith('valores')), 'escreva(...) não ganha o nome do parâmetro que recebe vários valores', rotulos);
  const usos = lsp(programa, 'textDocument/references', { position: posDe(programa, 'soma(1'), context: { includeDeclaration: true } }).resultado || [];
  confere(usos.length === 2 && usos.every((u) => u.uri === 'p.gandr'), 'usos de soma: a declaração e a chamada, com o nome do arquivo', usos);
  const acoes = lsp(programa, 'textDocument/codeAction', { range: { start: posDe(programa, 'var naoUso'), end: posDe(programa, 'var naoUso', 14) }, context: { diagnostics: [] } }).resultado || [];
  confere(acoes.some((a) => /_naoUso/.test(a.title) && a.edit?.changes?.['p.gandr']), 'Alt+Enter na variável sem uso oferece o nome com _', acoes.map((a) => a.title));
  const estrutura = lsp(programa, 'textDocument/documentSymbol', {}).resultado || [];
  const conta = estrutura.find((s) => s.name === 'Conta');
  confere(conta && conta.children?.some((m) => m.name === 'depositar') && conta.children.some((m) => m.name === 'saldo'), 'estrutura do arquivo com a classe e os membros dentro', estrutura.map((s) => s.name));
  const projeto = lsp(programa, 'workspace/symbol', { query: 'dob' }).resultado || [];
  confere(projeto.some((s) => s.name === 'dobro' && s.location?.uri === 'util.gandr'), 'símbolo de outro arquivo do projeto pela busca', projeto);
}

// ----- o editor desenha as respostas ------------------------------------------------------------

const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
const entrada = `
  import { montarEditor, editor, ligarSemantica, mostrarDiagnosticos, encontrarUsos, corrigirAqui, ligarDicasNoCodigo, substituirTexto } from './editor/editor';
  import { decodificarTokens, montarUsos, lerCorrecoes } from './editor/recursos';
  import { Text } from '@codemirror/state';
  window.__t = { montarEditor, editor, ligarSemantica, mostrarDiagnosticos, encontrarUsos, corrigirAqui, ligarDicasNoCodigo, substituirTexto, decodificarTokens, montarUsos, lerCorrecoes, Text };
`;
const pacote = await build({
  stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'ts' },
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  logLevel: 'silent',
});
const dom = new JSDOM(`<!doctype html><html data-tema="claro"><head><style>${css}</style></head><body><div id="ed"></div></body></html>`,
  { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
const w = dom.window;
w.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.document.createRange = () => {
  const r = new w.Range();
  r.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
  r.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: [][Symbol.iterator] });
  return r;
};
w.eval(pacote.outputFiles[0].text);
const T = w.__t;
const esperar = (ms) => new Promise((ok) => setTimeout(ok, ms));

// partes puras
{
  const doc = T.Text.of(['var x = 1;', 'escreva(x);']);
  const deco = T.decodificarTokens(doc, [0, 4, 1, 6, 1, 1, 8, 1, 6, 0]);
  const marcas = [];
  deco.between(0, doc.length, (de, ate, d) => {
    marcas.push([de, ate, d.spec.class]);
  });
  confere(marcas.length === 2 && marcas[0][0] === 4 && marcas[1][0] === 19 && /cm-s-var cm-s-decl/.test(marcas[0][2]), 'tokens relativos viram marcas nas posições certas', marcas);
  const usos = T.montarUsos([
    { uri: 'util.gandr', range: { start: { line: 0, character: 16 }, end: { line: 0, character: 21 } } },
    { uri: 'p.gandr', range: { start: { line: 1, character: 8 }, end: { line: 1, character: 13 } } },
  ], 'p.gandr', 'linha um\nescreva(dobro(2))', (n) => (n === 'util.gandr' ? util : null));
  confere(usos[0].arquivo === 'p.gandr' && usos[0].nome === 'dobro' && usos[0].antes === 'escreva(' && usos[0].depois === '(2))', 'o uso no arquivo aberto vem primeiro, com a linha em volta do nome', usos[0]);
  confere(usos[1].arquivo === 'util.gandr' && usos[1].nome === 'dobro' && usos[1].linha === 1, 'o uso em outro arquivo traz a linha daquele arquivo', usos[1]);
  const corr = T.lerCorrecoes([
    { title: 'B', isPreferred: false, edit: { changes: { 'p.gandr': [] } } },
    { title: 'A', isPreferred: true, edit: { changes: { 'p.gandr': [] } } },
    { title: 'A', isPreferred: true, edit: { changes: { 'p.gandr': [] } } },
  ]);
  confere(corr.map((c) => c.titulo).join() === 'A,B', 'a correção preferida vem primeiro e sem repetir', corr.map((c) => c.titulo));
}

const abertos = [];
const editados = [];
T.ligarSemantica({
  consultar: async (metodo, params, texto) => {
    const r = lsp(texto, metodo, params);
    if (typeof r?.erro === 'string') throw new Error(r.erro);
    return r?.resultado ?? null;
  },
  ativo: () => 'p.gandr',
  abrirEm: (nome, trecho) => abertos.push([nome, trecho]),
  editarArquivo: (nome, trocas) => editados.push([nome, trocas]),
  textoDe: (nome) => arquivos[nome] ?? null,
});
T.montarEditor(w.document.getElementById('ed'), { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
const v = T.editor();
T.substituirTexto(programa, 0);
await esperar(600);

const conteudo = v.contentDOM;
const textosDe = (sel) => [...conteudo.querySelectorAll(sel)].map((e) => e.textContent);
confere(textosDe('.cm-s-cam').includes('saldo'), 'o campo saldo ganha a cor de campo', textosDe('.cm-s').slice(0, 30));
confere(textosDe('.cm-s-par').includes('valor'), 'o parâmetro valor ganha o estilo de parâmetro', textosDe('.cm-s-par'));
confere(textosDe('.cm-s-cls').includes('Conta'), 'a classe Conta ganha a cor de classe', textosDe('.cm-s-cls'));
confere(textosDe('.cm-s-const').includes('LIMITE'), 'a constante LIMITE fica como constante', textosDe('.cm-s-const'));
confere(textosDe('.cm-s-fun').includes('soma') && textosDe('.cm-s-met').includes('depositar'), 'função e método com as suas cores', [textosDe('.cm-s-fun'), textosDe('.cm-s-met')]);
const dicas = textosDe('.cm-dica-codigo');
confere(dicas.includes('a:') && dicas.includes('b:') && dicas.includes(': inteiro'), 'as dicas aparecem no código', dicas);
confere(!dicas.includes(': Conta'), 'sem dica depois de novo Conta()', dicas);

// desligar as dicas tira tudo; ligar traz de volta
T.ligarDicasNoCodigo(false);
confere(textosDe('.cm-dica-codigo').length === 0, 'desligar as dicas no código tira todas', textosDe('.cm-dica-codigo'));
T.ligarDicasNoCodigo(true);
await esperar(300);
confere(textosDe('.cm-dica-codigo').length === dicas.length, 'ligar as dicas traz de volta', textosDe('.cm-dica-codigo'));

// usos do nome sob o cursor
v.dispatch({ selection: { anchor: programa.indexOf('soma(1') + 1 } });
await esperar(500);
confere(textosDe('.cm-uso').join() === 'soma,soma', 'o cursor em soma destaca a declaração e a chamada', textosDe('.cm-uso'));
v.dispatch({ selection: { anchor: programa.indexOf('escreva') + 2 } });
confere(textosDe('.cm-uso').length === 0, 'sair do nome apaga o destaque', textosDe('.cm-uso'));

// Shift+F12: o painel de usos
v.dispatch({ selection: { anchor: programa.indexOf('total)') + 1 } });
T.encontrarUsos();
await esperar(100);
const painel = v.dom.querySelector('.sem-usos');
confere(painel !== null, 'Shift+F12 abre o painel de usos');
confere(/2 usos de total/.test(painel?.querySelector('h3')?.textContent || ''), 'o painel diz quantos usos e de qual nome', painel?.querySelector('h3')?.textContent);
const itens = [...(painel?.querySelectorAll('.sem-usos-item') || [])];
confere(itens.length === 2 && itens[0].querySelector('mark')?.textContent === 'total', 'cada uso com a linha e o nome marcado', itens.map((i) => i.textContent));
confere(itens[1]?.getAttribute('aria-selected') === 'true', 'o uso onde o cursor está já vem escolhido', itens.map((i) => i.getAttribute('aria-selected')));
itens[0]?.dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true }));
const sel = v.state.selection.main;
confere(v.state.sliceDoc(sel.from, sel.to) === 'total' && sel.from === programa.indexOf('var total') + 4, 'clicar no uso leva o cursor até ele', [sel.from, sel.to]);
painel?.querySelector('.sem-usos-lista')?.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
confere(v.dom.querySelector('.sem-usos') === null, 'Esc fecha o painel de usos');

// Shift+F12 numa função de outro arquivo lista os dois arquivos
v.dispatch({ selection: { anchor: programa.indexOf('dobro(total') + 1 } });
T.encontrarUsos();
await esperar(100);
const arquivosNoPainel = [...v.dom.querySelectorAll('.sem-usos-arquivo')].map((e) => e.firstChild.textContent);
confere(arquivosNoPainel.includes('util.gandr'), 'os usos de uma função importada mostram o arquivo dela', arquivosNoPainel);
const deFora = [...v.dom.querySelectorAll('.sem-usos-item')].find((e) => e.textContent.includes('exportar função'));
deFora?.dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true }));
confere(abertos.some(([n]) => n === 'util.gandr'), 'clicar no uso de outro arquivo abre aquele arquivo', abertos);
v.dom.querySelector('.sem-usos-fechar')?.dispatchEvent(new w.MouseEvent('click', { bubbles: true }));

// Alt+Enter na variável sem uso e a lâmpada na calha
T.mostrarDiagnosticos([{ severidade: 'aviso', codigo: 'W0101', mensagem: 'a variável `naoUso` nunca é usada', linha: 15, coluna: 5, fim: { linha: 15, coluna: 11 } }]);
confere(textosDe('.cm-desnecessario').join('').includes('naoUso'), 'a variável sem uso fica apagada no código', textosDe('.cm-desnecessario'));
v.dispatch({ selection: { anchor: programa.indexOf('naoUso') + 2 } });
await esperar(500);
confere(v.dom.querySelector('.cm-calha-lampada .cm-lampada') !== null, 'a lâmpada aparece na linha que tem correção');
T.corrigirAqui();
await esperar(100);
const menu = [...v.dom.querySelectorAll('.sem-correcao')];
confere(menu.length >= 1 && /_naoUso/.test(menu[0].textContent), 'Alt+Enter mostra as correções da linha', menu.map((m) => m.textContent));
confere(!/`/.test(menu[0]?.textContent || ''), 'o menu mostra os nomes sem crases', menu[0]?.textContent);
menu[0]?.dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true }));
confere(v.state.doc.toString().includes('var _naoUso = 3;'), 'escolher a correção troca o código', v.state.doc.line(15).text);
confere(v.dom.querySelector('.sem-correcao') === null, 'o menu fecha depois da correção');
v.dispatch({ selection: { anchor: programa.indexOf('escreva') } });
T.corrigirAqui();
await esperar(100);
confere(v.dom.querySelector('.sem-correcao') === null, 'linha sem problema não abre menu');

// ----- estilos -----------------------------------------------------------------------------------
confere(/\.cm-content \.cm-s-cam,(?::root)* ?\.cm-content \.cm-s-cam span\{color:var\(--c-cam\)\}/.test(css), 'o campo usa a cor de campo do tema');
confere(/--c-cam:/.test(css.split("[data-tema='escuro']")[1] || css.split('[data-tema=escuro]')[1] || ''), 'o tema escuro tem a sua cor de campo');
confere(/\.cm-content \.cm-desnecessario[^{]*\{[^}]*opacity:\.5/.test(css), 'o código sem uso fica apagado');
confere(/\.cm-content \.cm-obsoleto\{[^}]*line-through/.test(css), 'o obsoleto fica riscado');
const lampadaCss = css.match(/\.cm-lampada\{[^}]*\}/)?.[0] || '';
confere(lampadaCss && !/background:(?!\s*(none|transparent))/.test(lampadaCss) && !/border-radius/.test(lampadaCss), 'a lâmpada fica solta, sem ladrilho em volta', lampadaCss);

console.log(`${total - falhas} de ${total} verificações do editor com o servidor de linguagem passaram`);
if (falhas) process.exit(1);
