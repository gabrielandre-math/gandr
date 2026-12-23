// O autocompletar no nível do Rider: a lista vem do servidor de linguagem (gandr.wasm de
// verdade), ordenada pelo tipo esperado e pelo uso, com busca sem acento e por iniciais,
// importação automática, código gerado (sobrescrever, construtor), posfixos e trechos.
//
//   node web/testes/completar.mjs      (depois de sh web/montar.sh)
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
let arquivos = { 'p.gandr': '', 'util.gandr': util };
const lsp = (texto, metodo, params) => g.lsp({ principal: 'p.gandr', arquivos: { ...arquivos, 'p.gandr': texto } }, 'p.gandr', metodo, params);
/** Itens do servidor no ponto marcado com ‸. */
function itens(texto) {
  const i = texto.indexOf('‸');
  const limpo = texto.replace('‸', '');
  const linhas = limpo.slice(0, i).split('\n');
  const r = lsp(limpo, 'textDocument/completion', { position: { line: linhas.length - 1, character: linhas.at(-1).length } });
  const res = r?.resultado;
  return Array.isArray(res) ? res : res?.items || [];
}

// ----- o servidor -------------------------------------------------------------------------------
{
  const imp = itens('var y = dob‸\n').find((i) => i.label === 'dobro');
  confere(imp?.additionalTextEdits?.[0]?.newText === 'importar { dobro } de "util";\n', 'dobro de outro arquivo vem com o importar pronto', imp);
  const tipo = itens('var t: texto = "a"\nvar n: inteiro = 1\nvar x: inteiro = ‸\n');
  const pos = (r) => tipo.findIndex((i) => i.label === r);
  confere(pos('n') >= 0 && pos('t') >= 0 && pos('n') < pos('t'), 'o inteiro vem antes do texto quando se espera um inteiro', tipo.slice(0, 6).map((i) => i.label));
  const pf = itens('var ok = verdadeiro\nok.‸\n').find((i) => i.label === 'se');
  confere(pf?.textEdit?.range?.start?.character === 0 && /^se ok \{/.test(pf.textEdit.newText), 'ok.se troca a expressão inteira por um se', pf);
  const nomes = itens('função f(a: inteiro, frete: real) {}\nf(1, ‸)\n').map((i) => i.label);
  confere(nomes.includes('frete:'), 'argumento nomeado na chamada', nomes.slice(0, 8));
  const sob = itens('classe A {\n    falar(): texto {\n        retorna "a"\n    }\n}\nclasse B herda A {\n    ‸\n}\n').find((i) => /^falar/.test(i.label));
  confere(sob && /@sobrescreve/.test(sob.insertText || sob.textEdit?.newText || ''), 'dentro da classe filha aparece sobrescrever falar', sob);
  const by = itens('var cor: by‸\n').find((i) => i.label === 'byte');
  confere(by && /0 a 255/.test(JSON.stringify(by.documentation ?? '') + (by.detail ?? '')), 'depois de : o completar oferece byte com a faixa', by);
  const hov = lsp('var cor: byte = 200;\nescreva(cor);\n', 'textDocument/hover', { position: { line: 1, character: 9 } });
  const textoHov = JSON.stringify(hov?.resultado ?? '');
  confere(/var cor: byte/.test(textoHov) && /0 a 255/.test(textoHov), 'o hover de uma variável byte mostra o tipo escrito e a faixa', textoHov);
}

const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
const entrada = `
  import { montarEditor, editor, ligarSemantica, substituirTexto } from './editor/editor';
  import { casar, modeloDeLsp, registrarUso, filtrarOpcoes, opcoesDoServidor, definirTrechos } from './editor/semantica';
  import { startCompletion, currentCompletions, acceptCompletion, completionStatus } from '@codemirror/autocomplete';
  window.__t = { montarEditor, editor, ligarSemantica, substituirTexto, casar, modeloDeLsp, registrarUso, filtrarOpcoes, opcoesDoServidor, definirTrechos, startCompletion, currentCompletions, acceptCompletion, completionStatus };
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

// ----- busca sem acento e por iniciais ----------------------------------------------------------
{
  confere(T.casar('funcao', 'função')?.classe === 0, 'funcao acha função (sem acento)');
  confere(T.casar('minim', 'mínimo')?.classe === 0, 'minim acha mínimo');
  const on = T.casar('oN', 'obterNome');
  confere(on?.classe === 1 && on.letras.join() === '0,5', 'oN acha obterNome pelas iniciais', on);
  confere(T.casar('nome', 'obterNome')?.classe === 1, 'nome acha obterNome pelo começo da palavra');
  confere(T.casar('onc', 'obterNomeCompleto')?.classe === 1, 'onc acha obterNomeCompleto');
  confere(T.casar('ter', 'obterNome')?.classe === 2, 'ter acha obterNome no meio');
  confere(T.casar('z', 'obterNome') === null, 'letra que não está no nome não casa');
  confere(T.modeloDeLsp('f(${1:a}, $2)$0 \\$x #{y}') === 'f(${1:a}, ${2})${0} $x #\\{y}', 'trecho do protocolo vira trecho do editor', T.modeloDeLsp('f(${1:a}, $2)$0 \\$x #{y}'));
  const lista = T.opcoesDoServidor([
    { label: 'alfa', kind: 6, sortText: '3000' },
    { label: 'alto', kind: 6, sortText: '3001' },
  ], false);
  confere(T.filtrarOpcoes(0, lista, 'al').options.map((o) => o.label).join() === 'alfa,alto', 'sem uso, vale a ordem do servidor');
  T.registrarUso('alto');
  confere(T.filtrarOpcoes(0, lista, 'al').options.map((o) => o.label).join() === 'alto,alfa', 'o que você escolheu antes sobe');
}

// ----- no editor ----------------------------------------------------------------------------------
T.ligarSemantica({
  consultar: async (metodo, params, texto) => {
    const r = lsp(texto, metodo, params);
    if (typeof r?.erro === 'string') throw new Error(r.erro);
    return r?.resultado ?? null;
  },
  ativo: () => 'p.gandr',
  abrirEm() {},
  editarArquivo() {},
  textoDe: (nome) => arquivos[nome] ?? null,
});
T.montarEditor(w.document.getElementById('ed'), { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
const v = T.editor();

/** Escreve o texto, pede a lista, escolhe o rótulo e devolve o código. */
async function completarNoEditor(texto, rotulo, explicito = true) {
  const fim = texto.indexOf('‸');
  T.substituirTexto(texto.replace('‸', ''), 0);
  v.focus();
  v.dispatch({ selection: { anchor: fim } });
  T.startCompletion(v);
  for (let k = 0; k < 40 && T.completionStatus(v.state) !== 'active'; k++) await esperar(25);
  await esperar(120); // o editor ignora Enter nos primeiros 75 ms da lista
  const opcoes = T.currentCompletions(v.state);
  const i = opcoes.findIndex((o) => o.label === rotulo);
  if (i < 0) return { codigo: null, rotulos: opcoes.map((o) => o.label) };
  for (let k = 0; k < i; k++) v.contentDOM.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
  T.acceptCompletion(v);
  await esperar(20);
  return { codigo: v.state.doc.toString(), rotulos: opcoes.map((o) => o.label) };
}

{
  const r = await completarNoEditor('var y = dob‸', 'dobro');
  confere(r.rotulos[0] === 'dobro', 'dobro é o primeiro da lista', r.rotulos.slice(0, 5));
  confere(r.codigo === 'importar { dobro } de "util";\nvar y = dobro', 'escolher dobro escreve o importar no topo', r.codigo);
}
{
  const r = await completarNoEditor('função mínimo(a: inteiro): inteiro { retorna a }\nvar m = minim‸', 'mínimo');
  confere(r.rotulos[0] === 'mínimo', 'minim sem acento traz mínimo primeiro', r.rotulos.slice(0, 5));
}
{
  const r = await completarNoEditor('função obterNomeCompleto(): texto { retorna "a" }\nvar n = oNC‸', 'obterNomeCompleto');
  confere(r.codigo?.endsWith('var n = obterNomeCompleto()'), 'oNC acha e escreve obterNomeCompleto', r);
}
{
  const r = await completarNoEditor('var ok = verdadeiro\nok.se‸', 'se');
  confere(/^var ok = verdadeiro\nse ok \{\n {4}\n\}$/.test(r.codigo || ''), 'ok.se vira se ok { }', r);
}
{
  const texto = 'classe A {\n    falar(): texto {\n        retorna "a"\n    }\n}\nclasse B herda A {\n    ‸\n}';
  const lista = (await completarNoEditor(texto, '__nenhum__')).rotulos;
  const rot = lista.find((l) => /^falar/.test(l));
  const s = rot ? await completarNoEditor(texto, rot) : { codigo: null };
  confere(/classe B herda A \{\n {4}@sobrescreve\n {4}falar\(\): texto \{\n {8}retorna super\.falar\(\);\n {4}\}\n\}/.test(s.codigo || ''), 'sobrescrever gera o método com o recuo certo', s.codigo || lista);
}
{
  T.definirTrechos([{ gatilho: 'meutr', corpo: 'escreva(${1:x})$0', descricao: 'teste' }]);
  const r = await completarNoEditor('meut‸', 'meutr');
  confere(r.codigo === 'escreva(x)', 'trecho do usuário expande com o campo', r);
}

console.log(`${total - falhas} de ${total} verificações do autocompletar passaram`);
if (falhas) process.exit(1);
