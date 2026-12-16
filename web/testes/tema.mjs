// Confere a troca de tema do editor: com View Transitions, o tema novo cresce num
// círculo a partir do ponto clicado; sem ela, ou com movimento reduzido, a troca é direta.
//
//   node web/testes/tema.mjs      (depois de sh web/montar.sh)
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

const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
confere(/::view-transition-new\(root\)[^{]*\{[^}]*animation:none/.test(css.replace(/\s+/g, '')) || /::view-transition-old\(root\),::view-transition-new\(root\)\{[^}]*animation:none/.test(css), 'o CSS tira a animação padrão da transição, para o círculo mandar');

const pacote = await build({
  stdin: {
    contents: `
      import { alternarTema } from './controle';
      import { useEstado } from './estado';
      window.__alternar = alternarTema;
      window.__estado = useEstado;
    `,
    resolveDir: join(web, 'ui', 'src'),
    loader: 'ts',
  },
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
  define: { 'process.env.NODE_ENV': '"production"' },
  logLevel: 'silent',
});

function janela({ comTransicao, reduzido }) {
  const dom = new JSDOM('<!doctype html><html data-tema="claro"><body><button id="btTema"></button></body></html>',
    { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
  const w = dom.window;
  w.matchMedia = (q) => ({ matches: !!reduzido && /reduce/.test(q), addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
  w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
  const registro = { chamadas: 0, temaDentro: null, animacoes: [] };
  if (comTransicao) {
    w.document.startViewTransition = (mudar) => {
      registro.chamadas++;
      mudar();
      registro.temaDentro = w.document.documentElement.dataset.tema;
      return { ready: Promise.resolve(), finished: Promise.resolve() };
    };
  }
  w.Element.prototype.animate = function (quadros, opcoes) {
    registro.animacoes.push({ alvo: this.tagName, quadros, opcoes });
    return { finished: Promise.resolve() };
  };
  for (const f of ['chamadas.js', 'projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) {
    try { w.eval(readFileSync(join(web, 'dist', f), 'utf8')); } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  return { w, registro };
}

const espera = (ms) => new Promise((r) => setTimeout(r, ms));

{
  const { w, registro } = janela({ comTransicao: true });
  w.__alternar({ clientX: 120, clientY: 40 });
  await espera(10);
  const raiz = w.document.documentElement;
  confere(registro.chamadas === 1, 'com View Transitions, a troca passa por ela');
  confere(registro.temaDentro === 'escuro', 'o tema muda dentro da transição, para a foto nova sair escura', registro.temaDentro);
  confere(w.__estado.getState().tema === 'escuro', 'o estado do editor fica com o tema escuro');
  const a = registro.animacoes[0];
  confere(a && a.alvo === 'HTML', 'a animação roda na raiz da página', a && a.alvo);
  confere(a?.opcoes?.pseudoElement === '::view-transition-new(root)', 'a animação recorta a foto nova', a?.opcoes?.pseudoElement);
  const [de, ate] = a?.quadros?.clipPath || [];
  confere(de === 'circle(0px at 120px 40px)', 'o círculo nasce no ponto clicado', de);
  const m = /^circle\(([\d.]+)px at 120px 40px\)$/.exec(ate || '');
  const preciso = Math.hypot(Math.max(120, w.innerWidth - 120), Math.max(40, w.innerHeight - 40));
  confere(m && Math.abs(+m[1] - preciso) < 0.5, 'o círculo termina cobrindo a janela toda', { ate, preciso });
  confere(a?.opcoes?.duration >= 300 && a?.opcoes?.duration <= 800, 'a duração fica entre 300 e 800 ms', a?.opcoes?.duration);
  confere(!raiz.classList.contains('trocando-tema'), 'a marca de troca sai quando a transição acaba');
  w.__alternar();
  await espera(10);
  confere(raiz.dataset.tema === 'claro', 'sem ponto clicado, a troca funciona também (sai do botão do tema)');
}
{
  const { w, registro } = janela({ comTransicao: false });
  w.__alternar({ clientX: 10, clientY: 10 });
  confere(w.document.documentElement.dataset.tema === 'escuro' && registro.animacoes.length === 0, 'sem View Transitions, a troca é direta');
}
{
  const { w, registro } = janela({ comTransicao: true, reduzido: true });
  w.__alternar({ clientX: 10, clientY: 10 });
  confere(w.document.documentElement.dataset.tema === 'escuro' && registro.chamadas === 0, 'com movimento reduzido, a troca é direta');
}

console.log(`${total - falhas} de ${total} verificações da troca de tema passaram`);
if (falhas) process.exit(1);
