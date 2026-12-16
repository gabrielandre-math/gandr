// Confere a disposição da página do editor: monta a interface de web/ui num
// DOM simulado (jsdom), aplica o estilo.css montado e verifica que o editor de
// código e os painéis ficam com a altura da janela, e não encolhidos até as
// abas. O jsdom não calcula tamanhos, então a conta da coluna principal é feita
// aqui com os valores que o CSS dá a cada elemento renderizado.
//
//   node web/testes/disposicao.mjs      (depois de sh web/montar.sh)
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
w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
w.Range.prototype.getClientRects = () => [];
w.Range.prototype.getBoundingClientRect = () => ({ top: 0, left: 0, right: 0, bottom: 0, width: 0, height: 0 });
w.Element.prototype.scrollIntoView = nada;
w.Element.prototype.scrollTo = nada;
w.scrollTo = nada;
w.fetch = async () => new w.Response('', { status: 404 });
// Sem trabalhador: a página tem de abrir com a faixa de erro e, num segundo
// momento, sem ela (o caso normal), com a mesma disposição.
w.Worker = class {
  constructor() {
    throw new Error('sem trabalhador no teste');
  }
};
for (const f of ['projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) w.eval(readFileSync(join(web, f), 'utf8'));
w.eval(pacote.outputFiles[0].text);
await new Promise((r) => setTimeout(r, 800));

const d = w.document;
const estilo = (el) => w.getComputedStyle(el);
const px = (v) => (/^-?[\d.]+px$/.test(v) ? parseFloat(v) : null);
const cresce = (el) => parseFloat(estilo(el).flexGrow || '0') > 0;
const altura100 = (el) => estilo(el).height === '100%';

const app = d.querySelector('.app');
confere(!!app, 'a página tem .app');

function conferirColuna(rotulo) {
  const filhos = [...app.children];
  const principal = d.querySelector('.app > .principal');
  confere(!!principal, `${rotulo}: .principal é filho direto de .app`);
  if (!principal) return;
  const s = estilo(app);
  if (s.display === 'grid') {
    const linhas = (s.gridTemplateRows || '').trim().split(/\s+/).filter(Boolean);
    confere(linhas.length === filhos.length, `${rotulo}: a grade de .app tem uma linha por filho (${linhas.length} linhas, ${filhos.length} filhos)`, filhos.map((f) => f.className));
    const i = filhos.indexOf(principal);
    confere(/fr$/.test(linhas[i] || ''), `${rotulo}: a linha de .principal é a flexível`, linhas);
    return;
  }
  confere(s.display === 'flex' && s.flexDirection === 'column', `${rotulo}: .app é uma coluna flexível`, `${s.display} ${s.flexDirection}`);
  confere(cresce(principal), `${rotulo}: .principal cresce para ocupar a altura que sobra`);
  confere(estilo(principal).minHeight === '0px' || estilo(principal).minHeight === '0', `${rotulo}: .principal pode encolher (min-height: 0)`);
  for (const f of filhos) {
    if (f !== principal) confere(!cresce(f), `${rotulo}: .${f.className.split(' ')[0]} não disputa a altura com .principal`);
  }
  // conta da coluna numa janela de 900px: o que sobra para .principal
  const janela = 900;
  let fixo = 0;
  for (const f of filhos) {
    if (f === principal) continue;
    const s2 = estilo(f);
    fixo += px(s2.height) ?? px(s2.minHeight) ?? 60;
  }
  const sobra = janela - fixo;
  confere(sobra >= janela * 0.75, `${rotulo}: numa janela de ${janela}px sobram pelo menos 75% para o editor e os painéis (${sobra}px)`);
}

// com a faixa de erro (o trabalhador não abriu)
confere(!!d.querySelector('.faixa-erro'), 'sem trabalhador, a faixa de erro aparece');
conferirColuna('com a faixa de erro');
// sem a faixa (como quando o núcleo carrega)
d.querySelector('.faixa-erro')?.remove();
conferirColuna('sem a faixa de erro');

// cadeia de alturas até o código e a saída
const grupo = d.querySelector('.principal > [data-group]');
confere(!!grupo && (cresce(grupo) || altura100(grupo) || grupo.style.height === '100%'), 'o grupo de painéis ocupa .principal');
for (const sel of ['.area-editor', '.paineis']) {
  const el = d.querySelector(sel);
  confere(!!el && (altura100(el) || cresce(el)), `${sel} ocupa a altura do seu painel`);
}
const grupoEditor = d.querySelector('.grupo-editor');
confere(!!grupoEditor && cresce(grupoEditor) && estilo(grupoEditor).minHeight !== 'auto', '.grupo-editor cresce dentro da área do editor');
const codigo = d.querySelector('.codigo');
confere(!!codigo && altura100(codigo), '.codigo ocupa o painel do código');
const cm = d.querySelector('.codigo .cm-editor');
confere(!!cm && altura100(cm), 'o CodeMirror ocupa .codigo');
const corpo = d.querySelector('.corpo-painel');
confere(!!corpo && cresce(corpo) && /^0(px)?$/.test(estilo(corpo).minHeight), '.corpo-painel cresce abaixo das abas');
const painel = d.querySelector('.corpo-painel > .painel');
confere(!!painel && estilo(painel).position === 'absolute', 'o painel ativo preenche .corpo-painel');
const saida = d.querySelector('#painelSaida .rolagem');
confere(!!saida && cresce(saida), 'a área da saída cresce dentro do painel');
// tamanhos iniciais dos painéis não podem ser zero
for (const id of ['editor', 'paineis', 'codigo']) {
  const p = d.getElementById(id);
  const fg = p ? parseFloat(p.style.flexGrow || estilo(p).flexGrow || '0') : 0;
  confere(!!p && fg > 0, `o painel ${id} começa com tamanho maior que zero`, p ? p.getAttribute('style') : 'não existe');
}

confere(erros.length === 0, 'a página monta sem erros', erros.slice(0, 3));

console.log(`${total - falhas} de ${total} verificações da disposição passaram`);
process.exit(falhas ? 1 : 0);
