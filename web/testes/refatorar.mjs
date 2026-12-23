// As refatorações no editor, como no Rider: Refatorar (Ctrl+Alt+Shift+T),
// Envolver com (Ctrl+Alt+T), Gerar (Alt+Insert), Alt+Enter com correções e
// refatorações separadas, e mudar assinatura (Ctrl+F6). Usa o gandr.wasm de
// verdade e monta o editor de web/ui num DOM simulado (jsdom).
//
//   node web/testes/refatorar.mjs      (depois de sh web/montar.sh)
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

const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
const entrada = `
  import { montarEditor, editor, ligarSemantica, corrigirAqui, acoesAqui, mudarAssinaturaAqui, ligarMudarAssinatura, aplicarEdicaoDoServidor, cursorLsp, substituirTexto } from './editor/editor';
  import { lerCorrecoes } from './editor/recursos';
  window.__t = { montarEditor, editor, ligarSemantica, corrigirAqui, acoesAqui, mudarAssinaturaAqui, ligarMudarAssinatura, aplicarEdicaoDoServidor, cursorLsp, substituirTexto, lerCorrecoes };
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



const conta = [
  'exportar classe Conta {',
  '    titular: texto;',
  '    saldo: real;',
  '    depositar(valor: real) {',
  '        isto.saldo = isto.saldo + valor;',
  '    }',
  '}',
  '',
].join('\n');
const programa = [
  'importar { Conta } de "conta";',
  'função preco(base: real, taxa: real): real {',
  '    retorna base + base * taxa;',
  '}',
  'var total = preco(100.0, 0.1);',
  'escreva(total);',
  'var c = novo Conta();',
  'c.depositar(total);',
  '',
].join('\n');
const arquivos = { 'p.gandr': programa, 'conta.gandr': conta };
let ativo = 'p.gandr';
const lsp = (texto, metodo, params) => g.lsp({ principal: 'p.gandr', arquivos: { ...arquivos, [ativo]: texto } }, ativo, metodo, params);

// ----- o servidor responde só o que o pedido quer ------------------------------------------------
{
  const posDe = (texto, marca, desloc = 0) => {
    const linhas = texto.slice(0, texto.indexOf(marca) + desloc).split('\n');
    return { line: linhas.length - 1, character: linhas.at(-1).length };
  };
  const trecho = 'base * taxa';
  const pedir = (only) => (lsp(programa, 'textDocument/codeAction', {
    range: { start: posDe(programa, trecho), end: posDe(programa, trecho, trecho.length) },
    context: { diagnostics: [], only },
  }).resultado || []);
  const extrair = pedir(['refactor.extract']);
  confere(extrair.length > 0 && extrair.every((a) => a.kind.startsWith('refactor.extract')), 'pedir refactor.extract traz só extrações', extrair.map((a) => [a.title, a.kind]));
  confere(extrair.some((a) => a.title === 'Extrair variável') && extrair.some((a) => a.title === 'Extrair função') && !extrair.some((a) => a.title === 'Extrair constante'), 'a seleção com parâmetros oferece extrair variável e função, sem constante', extrair.map((a) => a.title));
  const v = extrair.find((a) => a.title === 'Extrair variável');
  confere(v?.gandr?.selecao && v.gandr.renomear === true, 'a extração diz onde fica o nome novo e pede para renomear', v?.gandr);
  confere(pedir(['source.generate']).length === 0, 'fora de classe não há nada para gerar');
  const envolver = pedir(['refactor.surround']);
  confere(envolver.every((a) => a.kind === 'refactor.surround'), 'pedir refactor.surround traz só envolver', envolver.map((a) => a.kind));
  const cmd = (lsp(programa, 'textDocument/codeAction', { range: { start: posDe(programa, 'preco(base', 2), end: posDe(programa, 'preco(base', 2) }, context: { diagnostics: [], only: ['refactor.rewrite'] } }).resultado || [])
    .find((a) => a.command?.command === 'gandr.mudarAssinatura');
  confere(cmd && /Mudar assinatura de `preco`/.test(cmd.title), 'no nome da função há o comando de mudar assinatura', cmd);
}

// ----- partes puras ------------------------------------------------------------------------------
{
  const lidas = T.lerCorrecoes([
    { title: 'Extrair variável', kind: 'refactor.extract', edit: { changes: { 'p.gandr': [] } } },
    { title: 'Mudar assinatura', kind: 'refactor.rewrite', command: { command: 'gandr.mudarAssinatura', arguments: ['p.gandr', { line: 1, character: 10 }] } },
    { title: 'Trocar por _x', kind: 'quickfix', edit: { changes: { 'p.gandr': [] } } },
    { title: 'Criar função', kind: 'quickfix', isPreferred: true, edit: { changes: { 'p.gandr': [] } }, gandr: { selecao: { start: { line: 0, character: 1 }, end: { line: 0, character: 3 } }, renomear: true } },
    { title: 'Sem nada', kind: 'refactor' },
  ]);
  confere(lidas.map((c) => c.titulo).join() === 'Criar função,Trocar por _x,Extrair variável,Mudar assinatura', 'correções primeiro (a preferida antes), depois as refatorações na ordem do servidor; ação vazia fica de fora', lidas.map((c) => c.titulo));
  confere(lidas[3].comando?.command === 'gandr.mudarAssinatura' && lidas[0].selecao?.start.character === 1 && lidas[0].renomear, 'a ação guarda o comando, a seleção e o pedido de renomear', lidas);
}

const editados = [];
T.ligarSemantica({
  consultar: async (metodo, params, texto) => {
    const r = lsp(texto, metodo, params);
    if (typeof r?.erro === 'string') throw new Error(r.erro);
    return r?.resultado ?? null;
  },
  ativo: () => ativo,
  abrirEm: () => {},
  editarArquivo: (nome, trocas) => editados.push([nome, trocas]),
  textoDe: (nome) => arquivos[nome] ?? null,
});
const pedidosDeAssinatura = [];
T.ligarMudarAssinatura((pos) => pedidosDeAssinatura.push(pos));
T.montarEditor(w.document.getElementById('ed'), { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
const v = T.editor();
T.substituirTexto(programa, 0);
await esperar(300);
const menu = () => [...v.dom.querySelectorAll('.sem-correcao')].map((m) => m.textContent);
const escolher = (titulo) => [...v.dom.querySelectorAll('.sem-correcao')].find((m) => m.textContent === titulo)?.dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true }));
const selecionar = (marca, tam = marca.length, desloc = 0) => {
  const de = v.state.doc.toString().indexOf(marca) + desloc;
  v.dispatch({ selection: { anchor: de, head: de + tam } });
};

// Refatorar: extrair variável da seleção, com o nome selecionado e o renomear aberto
selecionar('base * taxa');
T.acoesAqui('refatorar');
await esperar(120);
confere(menu().includes('Extrair variável') && menu().includes('Extrair função'), 'Refatorar na seleção mostra as extrações', menu());
confere(v.dom.querySelector('.sem-correcoes')?.getAttribute('aria-label') === 'Refatorar', 'o menu diz que é o de refatorar');
escolher('Extrair variável');
await esperar(150);
let texto = v.state.doc.toString();
confere(/var \w+ = base \* taxa;\n\s+retorna base \+ \w+;/.test(texto), 'extrair variável troca o código', texto.split('\n').slice(1, 5));
const s = v.state.selection.main;
const nomeNovo = v.state.sliceDoc(s.from, s.to);
confere(/^\w+$/.test(nomeNovo) && texto.includes(`var ${nomeNovo} = base * taxa`), 'o nome novo fica selecionado', nomeNovo);
confere(v.dom.querySelector('.sem-renomear') !== null, 'o renomear já abre no nome novo, como no Rider');
v.dom.querySelector('.sem-renomear input')?.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
await esperar(50);

// Envolver com: a linha do escreva dentro de um se
selecionar('escreva(total);');
T.acoesAqui('envolver');
await esperar(120);
confere(menu()[0] === 'Envolver com se' && menu().includes('Envolver com tente / pegue'), 'Envolver com lista se, laços e tente', menu());
escolher('Envolver com se');
await esperar(100);
texto = v.state.doc.toString();
confere(/se \(?verdadeiro\)? \{\n\s+escreva\(total\);\n\}/.test(texto) || /se [^\n]*\{\n\s+escreva\(total\);\n\}/.test(texto), 'envolver com se põe a linha dentro do bloco', texto.split('\n').slice(4, 9));
const sel2 = v.state.selection.main;
confere(sel2.from !== sel2.to, 'a condição do se fica selecionada para digitar', v.state.sliceDoc(sel2.from, sel2.to));

// Envolver sem seleção numa linha vazia avisa em vez de abrir menu
v.dispatch({ selection: { anchor: v.state.doc.length } });
T.acoesAqui('envolver');
await esperar(120);
confere(v.dom.querySelector('.sem-correcao') === null, 'sem nada para envolver o menu não abre');

// Alt+Enter: correções e refatorações separadas por uma linha
T.substituirTexto(programa + 'var dobro = calcular(total);\n', 0);
await esperar(200);
selecionar('calcular', 0, 2);
T.corrigirAqui();
await esperar(150);
const itensAlt = menu();
confere(itensAlt[0] === 'Criar função calcular', 'Alt+Enter no nome que não existe oferece criar a função primeiro', itensAlt);
escolher('Criar função calcular');
await esperar(100);
texto = v.state.doc.toString();
confere(/função calcular\(total: real\)/.test(texto), 'criar função a partir do uso escreve a função com o parâmetro tipado', texto.split('\n').slice(-6));

// Alt+Enter mostra a divisa quando há correção e refatoração juntas
T.substituirTexto('var total = 1 + 2;\nescreva(total + totol);\n', 0);
await esperar(200);
selecionar('total + totol', 5, 8);
T.corrigirAqui();
await esperar(150);
const linhas = [...(v.dom.querySelector('.sem-correcoes')?.children || [])].map((e) => e.className);
const iDivisa = linhas.indexOf('sem-correcoes-divisa');
confere(iDivisa > 0 && iDivisa < linhas.length - 1, 'uma linha fina separa as correções das refatorações', [menu(), linhas]);
v.dispatch({ selection: { anchor: 0 } });

// Gerar: cursor dentro da classe em outro arquivo aberto
ativo = 'conta.gandr';
T.substituirTexto(conta, 0);
await esperar(200);
selecionar('saldo: real', 0);
T.acoesAqui('gerar');
await esperar(150);
confere(menu().includes('Gerar construtor') && menu().includes('Gerar paraTexto()') && menu().includes('Gerar igualdade e dispersão'), 'Gerar dentro da classe oferece construtor, paraTexto e igualdade', menu());
escolher('Gerar construtor');
await esperar(100);
texto = v.state.doc.toString();
confere(/construtor\(titular: texto, saldo: real\) \{\n\s+isto\.titular = titular;\n\s+isto\.saldo = saldo;/.test(texto), 'gerar construtor escreve os campos no construtor', texto);
v.dispatch({ selection: { anchor: 0 } });

// Gerar fora de classe só avisa
ativo = 'p.gandr';
T.substituirTexto(programa, 0);
await esperar(200);
selecionar('escreva(total);', 0);
T.acoesAqui('gerar');
await esperar(120);
confere(v.dom.querySelector('.sem-correcao') === null, 'fora de classe Gerar não abre menu');

// Mudar assinatura: Ctrl+F6 chama o diálogo com a posição; a edição do servidor muda declaração e chamada
selecionar('preco(base', 0, 2);
T.mudarAssinaturaAqui();
confere(pedidosDeAssinatura.length === 1 && pedidosDeAssinatura[0].line === 1, 'Ctrl+F6 abre o diálogo de mudar assinatura no cursor', pedidosDeAssinatura);
selecionar('preco(base', 0, 2);
T.acoesAqui('refatorar');
await esperar(150);
confere(menu().some((m) => /Mudar assinatura de preco/.test(m)), 'Refatorar no nome da função traz mudar assinatura', menu());
escolher(menu().find((m) => /Mudar assinatura de preco/.test(m)));
confere(pedidosDeAssinatura.length === 2 && pedidosDeAssinatura[1].line === 1, 'escolher mudar assinatura no menu também abre o diálogo', pedidosDeAssinatura);

const pos = pedidosDeAssinatura[1];
const info = lsp(v.state.doc.toString(), 'gandr/assinatura', { position: pos }).resultado;
confere(info?.nome === 'preco' && info.parametros.map((p) => p.nome).join() === 'base,taxa' && info.retorno === 'real' && info.chamadas === 1, 'o diálogo recebe nome, parâmetros, retorno e quantas chamadas', info);
const edicao = lsp(v.state.doc.toString(), 'gandr/mudarAssinatura', {
  position: pos,
  parametros: [{ de: 1, nome: 'juros', tipo: 'real', padrao: '' }, { de: 0, nome: 'base', tipo: 'real', padrao: '' }, { de: null, nome: 'arredondar', tipo: 'lógico', padrao: 'falso', valor: '' }],
  retorno: 'real',
}).resultado;
const n = T.aplicarEdicaoDoServidor(edicao);
texto = v.state.doc.toString();
confere(n > 0 && texto.includes('função preco(juros: real, base: real, arredondar: lógico = falso): real') && texto.includes('retorna base + base * juros') && texto.includes('preco(0.1, 100.0)'), 'mudar assinatura reordena, renomeia, acrescenta e acerta a chamada', texto.split('\n').slice(1, 5));
const recusa = lsp(texto, 'gandr/mudarAssinatura', { position: pos, parametros: [{ de: null, nome: 'outro', tipo: 'inteiro' }] });
confere(typeof recusa?.erro === 'string' && /ainda é usado/.test(recusa.erro), 'tirar um parâmetro ainda usado volta com o motivo para o diálogo', recusa);

// ----- estilos -----------------------------------------------------------------------------------
const tabela = css.match(/\.tabela-assinatura\{[^}]*\}/)?.[0] || '';
confere(tabela.length > 0, 'o diálogo de assinatura tem a sua tabela no CSS');
const divisa = css.match(/\.sem-correcoes-divisa\{[^}]*\}/)?.[0] || '';
confere(/height:1px/.test(divisa) && !/border-left|border-radius/.test(divisa), 'a divisa do menu é só uma linha fina', divisa);

console.log(`${total - falhas} de ${total} verificações das refatorações no editor passaram`);
if (falhas) process.exit(1);
