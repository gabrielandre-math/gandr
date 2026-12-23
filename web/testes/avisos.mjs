// Confere o balão de aviso, erro e dica do editor: cor só como um ponto pequeno,
// sem faixa colorida na lateral; o nível e o código no alto, a mensagem, a
// sugestão e o botão Explicar. Monta o editor de web/ui num DOM simulado (jsdom).
//
//   node web/testes/avisos.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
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
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)));
  }
}

// ----- o CSS montado não tem barra lateral colorida -----------------------------------------------
const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
// O cursor do editor é uma borda esquerda de propósito; fora ele, nenhuma.
const barraBorda = (css.match(/[^{}]+\{[^}]*border-left[^;}]*var\(--(erro|aviso|dica|verde)\)[^}]*\}/g) || [])
  .filter((regra) => !/^\s*(?::root)* ?\.cm-cursor\s*\{/.test(regra));
confere(barraBorda.length === 0, 'nenhuma borda esquerda colorida de erro, aviso, dica ou verde', barraBorda);
const barraSombra = css.match(/box-shadow:\s*inset\s+[1-9]\d*px\s+0(\s+0)?\s+var\(--(erro|aviso|dica|verde)\)/g) || [];
confere(barraSombra.length === 0, 'nenhuma sombra interna fazendo barra lateral colorida', barraSombra);
const diag = css.match(/\.cm-diagnostic\{[^}]*\}/);
confere(diag && /border:0\s*!important/.test(diag[0]), 'o .cm-diagnostic tira a borda que o CodeMirror põe na esquerda', diag && diag[0]);

// ----- ícones soltos, sem ladrilho ou disco de fundo em volta -----------------------------------
const regrasDeIcone = (css.match(/[^{}]+\{[^}]*\}/g) || []).filter((regra) => {
  const seletor = regra.slice(0, regra.indexOf('{'));
  return /icone/.test(seletor) && !/bt-icone/.test(seletor);
});
const comFundo = regrasDeIcone.filter((regra) => /background(-color)?:(?!\s*(none|transparent))/.test(regra) || /(^|[{;])\s*border(-width)?:\s*(?!0|none)/.test(regra));
confere(regrasDeIcone.length > 0 && comFundo.length === 0, 'nenhum ícone envolto em ladrilho ou disco com fundo ou borda', comFundo);

// ----- o balão montado pelo editor --------------------------------------------------------------
const entrada = `
  import { montarEditor, mostrarDiagnosticos, editor } from './editor/editor';
  import { forEachDiagnostic } from '@codemirror/lint';
  window.__montar = (pai, ganchos) => montarEditor(pai, ganchos);
  window.__mostrar = (ds) => mostrarDiagnosticos(ds);
  window.__baloes = () => {
    const v = editor();
    const lista = [];
    forEachDiagnostic(v.state, (d) => lista.push(d));
    return lista.map((d) => ({ d, no: d.renderMessage ? d.renderMessage(v) : null }));
  };
`;
const pacote = await build({
  stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'ts' },
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  logLevel: 'silent',
});
const dom = new JSDOM(`<!doctype html><html data-tema="escuro"><head><style>${css}</style></head><body><div id="ed"></div></body></html>`,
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
const explicados = [];
w.__montar(w.document.getElementById('ed'), { explicar: (c) => explicados.push(c) });
w.__mostrar([
  { severidade: 'aviso', codigo: 'W0101', mensagem: 'a variável `itensVetor` nunca é usada', sugestao: 'se for proposital, comece o nome com _', linha: 1, coluna: 1 },
  { severidade: 'erro', codigo: 'E0201', mensagem: 'nome `x` não definido', linha: 1, coluna: 2 },
  { severidade: 'dica', codigo: 'D0001', mensagem: 'dá para usar `para cada`', linha: 1, coluna: 3 },
]);
const baloes = w.__baloes();
confere(baloes.length === 3, 'os três diagnósticos chegam ao editor', baloes.length);
const [aviso, erro, dica] = baloes.map((b) => b.no);
confere(aviso && aviso.classList.contains('diag-aviso'), 'o balão do aviso tem a classe do nível');
confere(aviso?.querySelector('.diag-topo .diag-ponto') !== null, 'o nível aparece como um ponto no alto');
confere(aviso?.querySelector('.diag-nivel')?.textContent === 'aviso', 'o nível vem escrito: aviso', aviso?.querySelector('.diag-nivel')?.textContent);
confere(aviso?.querySelector('.diag-codigo')?.textContent === 'W0101', 'o código fica no alto, uma vez só');
confere(aviso?.querySelector('.diag-msg code')?.textContent === 'itensVetor', 'o nome entre crases vira código');
confere(!/`/.test(aviso?.querySelector('.diag-msg')?.textContent || '`'), 'a mensagem não mostra as crases');
confere(/^Sugestão/.test(aviso?.querySelector('.diag-sug')?.textContent || ''), 'a sugestão vem numa linha própria');
confere(erro?.classList.contains('diag-erro') && erro.querySelector('.diag-nivel').textContent === 'erro', 'o erro tem o seu nível');
confere(erro?.querySelector('.diag-sug') === null, 'sem sugestão, não sobra linha vazia');
confere(dica?.classList.contains('diag-dica'), 'a dica tem o seu nível');
const d0 = baloes[0].d;
confere(!d0.source, 'o código não se repete embaixo do balão', d0.source);
confere(d0.actions?.length === 1 && d0.actions[0].name === 'Explicar', 'o botão diz só Explicar', d0.actions?.map((a) => a.name));
d0.actions[0].apply(null, 0, 0);
confere(explicados[0] === 'W0101', 'Explicar abre a explicação do código certo', explicados);

// as cores dos pontos seguem o nível
const caixa = w.document.createElement('div');
caixa.append(aviso, erro, dica);
w.document.body.append(caixa);
for (const nivel of ['erro', 'aviso']) {
  confere(new RegExp(`\\.diag-${nivel} \\.diag-ponto\\{background:var\\(--${nivel}\\)`).test(css), `o ponto do ${nivel} tem a cor do ${nivel}`);
}
confere(/\.diag-ponto\{[^}]*background:var\(--dica\)/.test(css), 'o ponto da dica tem a cor da dica');

console.log(`${total - falhas} de ${total} verificações dos avisos passaram`);
if (falhas) process.exit(1);
