// O painel do professor com a aula em andamento: os números da turma mudam sem
// recarregar a página, continuam na tela se o servidor parar de responder, e uma
// entrega nova não tira o professor da correção que ele está fazendo.
//
//   node web/testes/painel.mjs
import { dirname, join } from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ui = join(dirname(fileURLToPath(import.meta.url)), '..', 'ui');
const doUi = createRequire(pathToFileURL(join(ui, 'package.json')));
const { JSDOM } = doUi('jsdom');
const { build } = doUi('esbuild');

let total = 0;
let falhas = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)));
  }
}

const pacote = await build({
  entryPoints: [join(ui, 'src', 'painel', 'main.tsx')],
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: ui,
  define: { 'process.env.NODE_ENV': '"production"' },
  loader: { '.css': 'empty', '.png': 'empty', '.svg': 'empty', '.woff2': 'empty' },
  logLevel: 'silent',
});
const codigoDoPainel = pacote.outputFiles[0].text;

const AGORA = 1798800000;
const atividade = (id, titulo) => ({
  id, titulo, tipo: 'exercicio', exercicio: `banco/${id}`, prova: null, peso: 1, nota_maxima: 10,
  abre: null, prazo: null, momento: 'aberta', publicada: true, entregaram: 0, media: null,
});
const aluno = (conta, nome) => ({ usuario: `conta:${conta}`, conta, nome, email: `${conta}@aluno.br`, matricula: null, media: null });
const celula = () => ({ nota: null, calculada: null, manual: null, tentativas: 0, entrega: null, conta_na_media: true });
const estado = () => ({ estado: 'nao_abriu', atrasada: false, erro: null });

/** Uma turma guardada na memória, que muda no meio do teste. */
function turma() {
  const t = { atividades: [], alunos: [], avaliar: [], fora: false, pedidos: [] };
  const responder = (corpo, status = 200) => new Response(JSON.stringify(corpo), { status, headers: { 'Content-Type': 'application/json' } });
  const mesa = () => ({
    atividades: t.atividades, alunos: t.alunos, media: null, agora: AGORA, vistos: {}, fotos: {},
    celulas: t.alunos.map(() => t.atividades.map(celula)),
    estados: t.alunos.map(() => t.atividades.map(estado)),
    pendencias: { avaliar: t.avaliar, travados: [], prazos: [], provas: [] },
  });
  t.fetch = async (url, opcoes = {}) => {
    const u = new URL(url, 'http://localhost:8080/');
    const rota = u.pathname.replace(/^\/(painel|conta)\/api\//, '');
    t.pedidos.push(`${opcoes.method || 'GET'} ${rota}`);
    if (t.fora) throw new TypeError('sem rede');
    if (rota === 'inicio') return responder({ turma: { titulo: 'Algoritmos da noite', pasta: '' }, professor: 'Ana Lima', exercicios: [], provas: [], ia: null, agora: AGORA });
    if (rota === 'mesa') return responder(mesa());
    if (rota === 'eu') return responder({ conta: { id: 1, nome: 'Ana Lima', papel: 'professor' }, csrf: 'x' });
    if (rota === 'comentarios') return responder({ comentarios: [] });
    if (rota === 'correcao') {
      const id = Number(u.searchParams.get('atividade'));
      const alunos = t.avaliar.filter((p) => p.atividade === id).map((p) => ({
        usuario: p.usuario, conta: p.conta, nome: p.nome, matricula: null, calculada: null, manual: null, falta_avaliar: true, melhor: null,
        entregas: [{ id: p.entrega, quando: AGORA, exercicio: `banco/${id}`, falta_avaliar: true }],
      }));
      return responder({ atividade: id, nota_maxima: 10, alunos });
    }
    if (rota === 'corrigir') {
      return responder({
        id: Number(u.searchParams.get('id')), usuario: 'conta:7', exercicio: 'banco/1', quando: AGORA, codigo: 'escreva(1);', nota: null, maximo: 10,
        resumo: null, detalhes: null, prova: null, atividade: 1, nota_final: null,
      });
    }
    // o sino espera a próxima novidade: aqui ela não chega
    if (rota.startsWith('notificacoes')) return new Promise(() => {});
    return responder({ erro: `rota simulada ausente: ${rota}` }, 404);
  };
  return t;
}

const esperar = (ms) => new Promise((r) => setTimeout(r, ms));
async function ate(cond, ms = 2500) {
  const fim = Date.now() + ms;
  while (Date.now() < fim) {
    if (cond()) return true;
    await esperar(20);
  }
  return cond();
}

/** Abre o painel de uma turma. `passar()` faz o relógio de 20 segundos bater. */
async function abrir(t, parte = '') {
  const dom = new JSDOM('<!doctype html><html><body><div id="raiz"></div></body></html>', {
    runScripts: 'dangerously',
    pretendToBeVisual: true,
    url: `http://localhost:8080/editor/painel.html?turma=t1${parte ? `#parte=${parte}` : ''}`,
  });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.Element.prototype.scrollIntoView = nada;
  w.scrollTo = nada;
  w.fetch = t.fetch;
  const relogios = [];
  const deVerdade = w.setInterval.bind(w);
  w.setInterval = (f, ms, ...resto) => (ms === 20_000 ? relogios.push(f) : deVerdade(f, ms, ...resto));
  w.eval(codigoDoPainel);
  const texto = () => w.document.querySelector('.ms-principal')?.textContent.replace(/\s+/g, ' ') ?? '';
  await ate(() => w.document.querySelector('.ms-principal h1'));
  const ir = (rotulo) => [...w.document.querySelectorAll('.ms-nav a')].find((a) => a.textContent.trim().startsWith(rotulo)).click();
  return { w, texto, ir, passar: () => relogios.forEach((f) => f()) };
}

// ----- a aula anda com o painel aberto -----------------------------------------------------
{
  const t = turma();
  const p = await abrir(t);
  confere(p.texto().includes('0 alunos, 0 atividades'), 'a turma nova abre vazia', p.texto());

  t.atividades = [atividade(1, 'Tabuada')];
  p.ir('Corrigir');
  await ate(() => p.texto().includes('Tabuada'));
  p.ir('Visão geral');
  confere(await ate(() => p.texto().includes('0 alunos, 1 atividade')), 'a atividade publicada aparece ao trocar de parte', p.texto());

  t.alunos = [aluno(7, 'Beto Reis')];
  p.passar();
  confere(await ate(() => p.texto().includes('1 aluno, 1 atividade')), 'o aluno que entra aparece sem mexer em nada', p.texto());

  t.alunos = [aluno(7, 'Beto Reis'), aluno(8, 'Caio Melo')];
  p.w.document.dispatchEvent(new p.w.Event('visibilitychange'));
  confere(await ate(() => p.texto().includes('2 alunos, 1 atividade')), 'voltar para a aba atualiza os números', p.texto());

  // o servidor some e volta
  t.fora = true;
  p.passar();
  confere(await ate(() => p.texto().includes('Não foi possível atualizar')), 'sem servidor, o aviso aparece', p.texto());
  confere(p.texto().includes('2 alunos, 1 atividade'), 'e os últimos números continuam na tela', p.texto());
  t.fora = false;
  p.passar();
  confere(await ate(() => !p.texto().includes('Não foi possível atualizar')), 'quando o servidor volta, o aviso sai', p.texto());
}

// ----- uma entrega nova não troca a correção em andamento ------------------------------------
{
  const t = turma();
  t.atividades = [atividade(1, 'Tabuada'), atividade(2, 'Média')];
  t.alunos = [aluno(7, 'Beto Reis'), aluno(8, 'Caio Melo')];
  const pendente = (a, conta, nome, entrega) => ({ atividade: a, usuario: `conta:${conta}`, conta, nome, entrega, quando: AGORA });
  t.avaliar = [pendente(2, 7, 'Beto Reis', 70)];
  const p = await abrir(t, 'corrigir');
  const escolhida = () => p.w.document.querySelector('.ms-cabeca button, .ms-cabeca select')?.textContent ?? '';
  confere(await ate(() => escolhida().includes('Média')), 'a correção abre na atividade que tem entrega esperando', escolhida());
  const area = () => p.w.document.querySelector('textarea');
  await ate(area);
  const escrever = Object.getOwnPropertyDescriptor(p.w.HTMLTextAreaElement.prototype, 'value').set;
  if (area()) {
    escrever.call(area(), 'Faltou a divisão.');
    area().dispatchEvent(new p.w.Event('input', { bubbles: true }));
  }
  const pedidos = t.pedidos.filter((x) => x === 'GET mesa').length;
  t.avaliar = [pendente(1, 8, 'Caio Melo', 80), ...t.avaliar];
  p.passar();
  await ate(() => t.pedidos.filter((x) => x === 'GET mesa').length > pedidos);
  await esperar(150);
  confere(t.pedidos.filter((x) => x === 'GET mesa').length > pedidos, 'a mesa pediu os números de novo', t.pedidos);
  confere(escolhida().includes('Média'), 'a atividade aberta continua a mesma', escolhida());
  confere(area()?.value === 'Faltou a divisão.', 'o comentário escrito continua lá', area()?.value ?? 'sem campo de comentário');
}

console.log(`${total - falhas} de ${total} conferências passaram`);
process.exit(falhas ? 1 : 0);
