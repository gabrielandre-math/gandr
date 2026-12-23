// Confere os links da tela de turmas (turmas.html): o link de primeiro acesso
// e o de senha nova abrem a tela de escolher a senha, tanto numa aba nova
// quanto colados na aba que já mostra a tela de entrar (aí só o # muda e a
// página não recarrega). Monta a tela de verdade num DOM simulado (jsdom),
// com as respostas da API de contas simuladas.
//
//   node web/testes/turmas.mjs
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const ui = join(web, 'ui');
const requireUi = createRequire(join(ui, 'package.json'));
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

const pacote = await build({
  entryPoints: [join(ui, 'src', 'turmas', 'main.tsx')],
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: ui,
  define: { 'process.env.NODE_ENV': '"production"' },
  loader: { '.css': 'empty', '.png': 'empty', '.svg': 'empty', '.woff2': 'empty' },
  logLevel: 'silent',
});
const codigoDaTela = pacote.outputFiles[0].text;

const VALE = 'b0SpnQoI-r5ttwJdmmwVsI9bKZfwBGDwFwv3WSUhjM4';
const VENCIDO = 'sLc6cmnBAfIMTC10j7u-YkddvTsKAugiRc3iPJ3rhLk';
const GAB = { id: 1, nome: 'Gabriel André', email: 'gab@teste.br', papel: 'professor' };

/** A API de contas simulada: sem sessão até a senha ser escolhida. */
function servidor() {
  const pedidos = [];
  let sessao = false;
  const responder = (status, corpo) =>
    new Response(JSON.stringify(corpo), { status, headers: { 'Content-Type': 'application/json' } });
  const fetch = async (url, opcoes = {}) => {
    const u = new URL(url, 'http://localhost:8080/');
    const metodo = opcoes.method || 'GET';
    const rota = u.pathname.replace('/conta/api/', '');
    pedidos.push(`${metodo} ${rota}`);
    if (metodo === 'GET' && rota === 'eu') {
      return sessao ? responder(200, { conta: GAB, csrf: 'x', instituicao: 'Turmas do Gandr', termos_pendentes: false }) : responder(401, { erro: 'entre primeiro' });
    }
    if (metodo === 'GET' && rota === 'servidor') return responder(200, { nome: 'Turmas do Gandr', email: false, termos_versao: '1', contato: null });
    if (metodo === 'GET' && rota === 'senha/link') {
      const codigo = u.searchParams.get('codigo');
      if (codigo === VALE) return responder(200, { nome: GAB.nome, email: GAB.email, motivo: 'primeiro', expira: 1897573514 });
      return responder(404, { erro: 'este link venceu ou já foi usado' });
    }
    if (metodo === 'POST' && rota === 'senha/link') {
      const corpo = JSON.parse(opcoes.body);
      if (corpo.codigo !== VALE) return responder(404, { erro: 'este link venceu ou já foi usado' });
      sessao = true;
      return responder(200, { conta: GAB, csrf: 'x' });
    }
    if (metodo === 'GET' && rota === 'turmas') return responder(200, { turmas: [] });
    if (metodo === 'GET' && rota === 'prazos') return responder(200, { prazos: [] });
    if (metodo === 'GET' && rota === 'convites') return responder(200, { convites: [] });
    return responder(404, { erro: `rota simulada ausente: ${metodo} ${rota}` });
  };
  return { fetch, pedidos };
}

const esperar = (ms) => new Promise((r) => setTimeout(r, ms));

/** Abre turmas.html num endereço e devolve a janela e a API simulada. */
async function abrir(url) {
  const dom = new JSDOM('<!doctype html><html><body><div id="raiz"></div></body></html>', {
    runScripts: 'dangerously',
    pretendToBeVisual: true,
    url,
  });
  const w = dom.window;
  w.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
  const api = servidor();
  w.fetch = api.fetch;
  w.eval(codigoDaTela);
  await ate(w, () => titulo(w) !== '');
  return { w, api };
}

const titulo = (w) => w.document.querySelector('h1')?.textContent.trim() ?? '';

async function ate(w, cond, ms = 2000) {
  const fim = Date.now() + ms;
  while (Date.now() < fim) {
    if (cond()) return true;
    await esperar(20);
  }
  return cond();
}

const BASE = 'http://localhost:8080/editor/turmas.html';

// ----- link aberto numa aba nova ---------------------------------------------------------
{
  const { w, api } = await abrir(`${BASE}#senha=${VALE}`);
  await ate(w, () => titulo(w).startsWith('Boas-vindas'));
  confere(titulo(w) === 'Boas-vindas, Gabriel', 'o link de primeiro acesso abre a tela de escolher a senha', titulo(w));
  confere(w.location.hash === '', 'o código sai da barra de endereço', w.location.href);
  confere(api.pedidos.includes('GET senha/link'), 'a tela confere o link no servidor', api.pedidos);
  confere(!api.pedidos.includes('GET eu'), 'com link de senha a tela não cai na entrada', api.pedidos);
  const campos = [...w.document.querySelectorAll('input[type="password"]')];
  confere(campos.length >= 1, 'a tela tem o campo da senha nova', campos.length);
}

// ----- link colado na aba que já mostra a tela de entrar -----------------------------------
{
  const { w, api } = await abrir(BASE);
  confere(titulo(w) === 'Entrar', 'sem link e sem sessão, a tela de entrar', titulo(w));
  w.location.hash = `#senha=${VALE}`;
  const abriu = await ate(w, () => titulo(w).startsWith('Boas-vindas'));
  confere(abriu, 'colar o link na mesma aba abre a tela de escolher a senha', titulo(w));
  confere(w.location.hash === '', 'o código sai da barra de endereço também aqui', w.location.href);

  // escolher a senha entra na conta
  const senhas = [...w.document.querySelectorAll('input[type="password"]')];
  const definir = Object.getOwnPropertyDescriptor(w.HTMLInputElement.prototype, 'value').set;
  for (const s of senhas) {
    definir.call(s, 'uma senha comprida');
    s.dispatchEvent(new w.Event('input', { bubbles: true }));
  }
  const aceite = w.document.querySelector('input[type="checkbox"]');
  if (aceite && !aceite.checked) aceite.click();
  w.document.querySelector('form').dispatchEvent(new w.Event('submit', { bubbles: true, cancelable: true }));
  await ate(w, () => api.pedidos.includes('POST senha/link'));
  confere(api.pedidos.includes('POST senha/link'), 'a senha escolhida vai para o servidor', api.pedidos);
  const dentro = await ate(w, () => titulo(w) !== '' && !titulo(w).startsWith('Boas-vindas'));
  confere(dentro && titulo(w) !== 'Entrar', 'depois da senha a conta abre, sem voltar para a entrada', titulo(w));

  // um # sem código (como o do teste de mesa) não muda a tela
  const antes = titulo(w);
  w.location.hash = '#qualquer';
  await esperar(100);
  confere(titulo(w) === antes, 'um # sem código não troca a tela', titulo(w));
}

// ----- link vencido ----------------------------------------------------------------------
{
  const { w } = await abrir(`${BASE}#senha=${VENCIDO}`);
  await ate(w, () => titulo(w) === 'Este link não vale mais');
  confere(titulo(w) === 'Este link não vale mais', 'link vencido avisa em vez de mostrar a entrada', titulo(w));
}

// ----- o registro do painel em palavras ---------------------------------------------------------
{
  const p = await build({
    stdin: { contents: "export { textoDoDetalhe } from './src/painel/Registro.tsx';", resolveDir: ui, loader: 'ts' },
    bundle: true, format: 'cjs', platform: 'node', write: false, loader: { '.css': 'empty', '.png': 'empty', '.svg': 'empty', '.woff2': 'empty' }, logLevel: 'silent',
  });
  const m = { exports: {} };
  new Function('module', 'exports', 'require', 'location', p.outputFiles[0].text)(m, m.exports, requireUi, { search: '', hash: '', origin: 'http://localhost' });
  const nomes = { acoes: [], pessoas: { 4: 'Carla Dias' }, atividades: { 2: 'Prova 1' }, exercicios: { 't/notas': 'Média' } };
  const texto = (acao, detalhe) => m.exports.textoDoDetalhe({ quando: 0, nome: 'Ana', acao, detalhe }, nomes);
  confere(texto('nota', '{"atividade":2,"conta":4,"motivo":"nomes bons","nota":8.5}') === 'Prova 1, Carla Dias, nota 8,5: nomes bons', 'registro: a nota à mão sai com a atividade, o aluno e o motivo', texto('nota', '{"atividade":2,"conta":4,"motivo":"nomes bons","nota":8.5}'));
  confere(texto('dica', '{"exercicio":"t/notas","texto":"Confira o laço","usuarios":["conta:4"]}') === 'Média, Carla Dias: Confira o laço', 'registro: a dica sai com o exercício e o aluno');
  confere(texto('dica', '{"exercicio":"t/notas","texto":"Um texto compri...').startsWith('Média: Um texto compri'), 'registro: o detalhe cortado ainda se lê', texto('dica', '{"exercicio":"t/notas","texto":"Um texto compri...'));
}

console.log(`${total - falhas} de ${total} conferências passaram`);
process.exit(falhas ? 1 : 0);
