// Confere a análise da aba Big O e o modo de comparar funções: mede as funções
// do exemplo de buscas e ordenações no gandr.wasm, confere as contas (expoente,
// R², fator por 10, cruzamento, projeção) e desenha a aba no jsdom com uma
// função e com várias.
//
//   node web/testes/bigo.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const raiz = join(web, '..');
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
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)));
  }
}
const perto = (v, a, b) => v !== null && v >= a && v <= b;

// ----- medidas de verdade, pelo núcleo --------------------------------------------------------

const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm'))));
const prog = { arquivos: { 'p.gandr': readFileSync(join(raiz, 'exemplos', 'complexidade', 'buscas_e_ordenacoes.gandr'), 'utf8') } };
const funcoes = g.complexidadeFuncoes(prog).funcoes;
const nomes = ['buscaLinear', 'buscaBinaria', 'ordenarPorInsercao', 'ordenarPorIntercalacao'];
const medidas = {};
for (const nome of nomes) {
  const m = g.complexidadeMedir(prog, nome, 'aleatoria');
  confere(Array.isArray(m.pontos) && m.pontos.length > 3, `${nome} medida com a entrada aleatória`, m.diagnosticos?.[0]?.mensagem);
  medidas[nome] = m;
}

// ----- as contas -------------------------------------------------------------------------------

const contas = await build({
  entryPoints: [join(web, 'ui', 'src', 'paineis', 'contasBigO.ts')],
  bundle: true,
  format: 'cjs',
  write: false,
  logLevel: 'silent',
});
const modulo = { exports: {} };
new Function('module', 'exports', contas.outputFiles[0].text)(modulo, modulo.exports);
const a = modulo.exports;

const k = Object.fromEntries(nomes.map((n) => [n, a.expoente(medidas[n].pontos)]));
confere(perto(k.buscaLinear, 0.97, 1.03), 'busca linear: expoente perto de 1', k.buscaLinear);
confere(perto(k.buscaBinaria, -0.05, 0.3), 'busca binária: expoente perto de 0', k.buscaBinaria);
confere(perto(k.ordenarPorInsercao, 1.85, 2.15), 'inserção: expoente perto de 2', k.ordenarPorInsercao);
confere(perto(k.ordenarPorIntercalacao, 1.02, 1.3), 'intercalação: expoente um pouco acima de 1', k.ordenarPorIntercalacao);
for (const n of nomes) confere(perto(a.r2(medidas[n]), 0.97, 1), `${n}: R² da ordem ajustada perto de 1`, a.r2(medidas[n]));
const f = a.fatorDez(medidas.buscaLinear.pontos);
confere(f && perto(f.fator, 9.9, 10.1) && f.ate === 100000, 'busca linear: n × 10 dá operações × 10', f);
const fi = a.fatorDez(medidas.ordenarPorInsercao.pontos);
confere(fi && perto(fi.fator, 80, 125), 'inserção: n × 10 dá operações × 100', fi);
const cr = a.cruzamentos(medidas.ordenarPorInsercao, medidas.ordenarPorIntercalacao, 'ins', 'int');
confere(cr.length === 1 && cr[0].antes === 'ins' && perto(cr[0].n, 30, 100), 'inserção ganha da intercalação até um n entre 30 e 100', cr);
confere(a.cruzamentos(medidas.buscaBinaria, medidas.buscaLinear, 'b', 'l').length === 0, 'busca binária e linear não se cruzam');
const pi = a.projecao(medidas.ordenarPorInsercao, 1e6);
const pm = a.projecao(medidas.ordenarPorIntercalacao, 1e6);
confere(pi > 1e11 && pi < 1e13 && pm > 1e7 && pm < 1e9, 'projeção para n = 1 milhão nas grandezas de n² e n log n', { pi, pm });
confere(a.arredondar(54.7) === 55 && a.arredondar(1234) === 1200, 'arredonda para dois algarismos', [a.arredondar(54.7), a.arredondar(1234)]);
confere(/trilh/.test(a.grandeza(1.8e12)) && /milh/.test(a.grandeza(2.9e8)) && a.grandeza(4500) === '4.500', 'grandeza por extenso', [a.grandeza(1.8e12), a.grandeza(2.9e8)]);
confere(a.duracao(7200000) === '2 h' && a.duracao(0.5) === 'menos de 1 ms', 'duração em palavras', [a.duracao(7200000), a.duracao(0.5)]);

// ----- a aba no jsdom --------------------------------------------------------------------------

const pacote = await build({
  stdin: {
    contents: `
      import { createRoot } from 'react-dom/client';
      import { flushSync } from 'react-dom';
      import * as Tooltip from '@radix-ui/react-tooltip';
      import { Complexidade } from './paineis/Complexidade';
      import { useEstado } from './estado';
      window.__estado = useEstado;
      window.__montar = () => {
        const r = createRoot(document.getElementById('r'));
        flushSync(() => r.render(<Tooltip.Provider><Complexidade /></Tooltip.Provider>));
      };
    `,
    resolveDir: join(web, 'ui', 'src'),
    loader: 'tsx',
  },
  bundle: true,
  format: 'iife',
  write: false,
  jsx: 'automatic',
  absWorkingDir: join(web, 'ui'),
  loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
  define: { 'process.env.NODE_ENV': '"production"' },
  logLevel: 'silent',
});

function janela() {
  const dom = new JSDOM('<!doctype html><html data-tema="claro"><body><div id="r" style="width:960px"></div></body></html>', {
    runScripts: 'dangerously',
    pretendToBeVisual: true,
    url: 'http://localhost/',
  });
  const w = dom.window;
  w.matchMedia = (q) => ({ matches: /reduce/.test(q), addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
  w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
  w.ResizeObserver = class { observe() {} disconnect() {} unobserve() {} };
  const erros = [];
  w.console.error = (...x) => erros.push(x.join(' ').slice(0, 300));
  for (const arq of ['chamadas.js', 'projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) {
    try { w.eval(readFileSync(join(web, 'dist', arq), 'utf8')); } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  return { w, erros };
}
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
const semNaN = (d) => [...d.querySelectorAll('svg path')].every((p) => !/NaN|Infinity/.test(p.getAttribute('d') || ''));
const proibidos = /[\u2014\u2013\u00b7]/;

{
  // uma função, os três casos
  const { w, erros } = janela();
  const ins = funcoes.find((x) => x.nome === 'ordenarPorInsercao');
  const casos = {};
  for (const caso of ins.casos) casos[caso.chave] = g.complexidadeMedir(prog, 'ordenarPorInsercao', caso.chave);
  const b = w.__estado.getState().bigO;
  w.__estado.setState({ carga: 'teste', bigO: { ...b, funcoes, escolha: 'ordenarPorInsercao', medidaDe: 'ordenarPorInsercao', medidas: casos } });
  w.__montar();
  await espera(50);
  const d = w.document;
  confere(d.querySelectorAll('.bigo-grafico path.bigo-linha').length === 3, 'uma função: uma curva por caso', d.querySelectorAll('.bigo-grafico path.bigo-linha').length);
  confere(d.getElementById('bigoAjustes')?.querySelectorAll('tbody tr').length === 3, 'uma função: uma linha da análise por caso');
  confere(/a entrada (já )?ordenada/.test(d.getElementById('bigoConclusoes')?.textContent || ''), 'uma função: as conclusões falam das entradas', d.getElementById('bigoConclusoes')?.textContent);
  confere(d.getElementById('bigoModo-uma')?.getAttribute('aria-checked') === 'true', 'começa no modo de uma função');
  confere(semNaN(d), 'uma função: nenhum caminho com NaN');
  confere(!proibidos.test(d.querySelector('.painel-bigo').textContent), 'uma função: sem travessão nem ponto médio no texto');
  confere(!erros.length, 'uma função: sem erro no console', erros);
}

{
  // comparar quatro funções
  const { w, erros } = janela();
  const b = w.__estado.getState().bigO;
  w.__estado.setState({
    carga: 'teste',
    bigO: { ...b, funcoes, escolha: 'buscaLinear', modo: 'comparar', comparar: { ...b.comparar, nomes, medidas, casos: Object.fromEntries(nomes.map((n) => [n, 'aleatoria'])) } },
  });
  w.__montar();
  await espera(50);
  const d = w.document;
  const texto = d.querySelector('.painel-bigo').textContent;
  confere(d.getElementById('bigoModo-comparar')?.getAttribute('aria-checked') === 'true', 'comparar: o modo marcado');
  confere(d.querySelectorAll('#bigoEscolha input[type=checkbox]').length === funcoes.length, 'comparar: uma caixa por função do arquivo');
  confere(d.querySelectorAll('#bigoEscolha input:checked').length === 4, 'comparar: as quatro marcadas');
  confere([...d.querySelectorAll('#bigoEscolha input')].filter((x) => x.disabled).length === 2, 'comparar: as que não dá para medir ficam desligadas');
  confere(d.querySelectorAll('.bigo-grafico path.bigo-linha').length === 4, 'comparar: uma curva por função', d.querySelectorAll('.bigo-grafico path.bigo-linha').length);
  confere(d.querySelectorAll('.bigo-grafico .bigo-marca').length >= 1, 'comparar: o cruzamento marcado no gráfico');
  confere(/cruzam em n ≈ \d+/.test(d.querySelector('.bigo-grafico').textContent), 'comparar: a marca diz o n do cruzamento');
  confere(d.querySelectorAll('#bigoLadoALado tbody tr').length >= 9, 'comparar: tabela lado a lado por n');
  confere(d.querySelectorAll('#bigoLadoALado .bigo-menor').length >= 9, 'comparar: a menor de cada n em destaque');
  const conc = d.getElementById('bigoConclusoes')?.textContent || '';
  confere(/Da que cresce mais devagar para a que cresce mais rápido: buscaBinaria.*buscaLinear.*ordenarPorIntercalacao.*ordenarPorInsercao/.test(conc), 'comparar: o ranking pela ordem', conc);
  confere(/Até n ≈ \d+, ordenarPorInsercao faz menos operações que ordenarPorIntercalacao/.test(conc), 'comparar: até onde a inserção ganha', conc);
  confere(/com n = 1\.000\.000/.test(conc) && /trilh/.test(conc), 'comparar: a projeção para n = 1 milhão', conc);
  confere(/expoente k/.test(d.getElementById('bigoMetodo')?.textContent || ''), 'comparar: a nota explica o método');
  confere(semNaN(d), 'comparar: nenhum caminho com NaN');
  confere(!proibidos.test(texto), 'comparar: sem travessão nem ponto médio no texto');
  // trocar a escala não quebra nada
  d.getElementById('bigoEscala-linear').dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
  await espera(50);
  confere(semNaN(d), 'comparar: escala linear sem NaN');
  // desmarcar uma tira a curva
  d.querySelector('#bigoEscolha input[data-funcao=buscaLinear]').click();
  await espera(50);
  confere(d.querySelectorAll('.bigo-grafico path.bigo-linha').length === 3, 'comparar: desmarcar tira a curva');
  // voltar ao modo de uma função
  d.getElementById('bigoModo-uma').click();
  await espera(50);
  confere(w.__estado.getState().bigO.modo === 'uma' && d.getElementById('selFuncaoBigO'), 'volta ao modo de uma função');
  confere(!erros.length, 'comparar: sem erro no console', erros);
}

console.log(`${total - falhas} de ${total} verificações do Big O passaram`);
if (falhas) process.exit(1);
