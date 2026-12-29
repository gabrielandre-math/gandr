// Confere a ajuda da IA do editor e o modo prova.
//
// 1. O núcleo (gandr.wasm): a lista de provedores, a regra do endereço, a requisição de cada
//    protocolo e a leitura da resposta com o filtro do nível.
// 2. A tela (jsdom): os botões aparecem só com a IA ligada; no modo prova somem e nenhum dos três
//    pedidos (nem a busca de modelos) chama o fetch; com a IA ligada o pedido sai uma vez, com a
//    chave da aba e o aviso de envio antes do primeiro.
//
//   node web/testes/ia.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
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
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe).slice(0, 1200)));
  }
}

// ----- núcleo --------------------------------------------------------------------------------
const modulo = await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm')));
for (const n of ['ia_provedores', 'ia_requisicao', 'ia_resposta', 'ia_modelos_requisicao', 'ia_modelos_resposta', 'ia_sem_conexao']) {
  confere(WebAssembly.Module.exports(modulo).some((e) => e.name === n), `o .wasm exporta ${n}`);
}
const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(modulo);

const { provedores } = g.iaProvedores();
const ids = provedores.map((p) => p.id);
confere(
  ids.join() === 'ollama,anthropic,openai,chatgpt,claude-plano,gemini,mistral,deepseek,grok,groq,openrouter,compativel',
  'os provedores são os da Nullversity, com as contas dos planos do ChatGPT e do Claude Code',
  ids,
);
confere(provedores.filter((p) => p.conta).map((p) => p.id).join() === 'chatgpt,claude-plano', 'só o ChatGPT e o Claude Code entram pela conta do plano');
{
  const r = g.iaRequisicao({ tipo: 'erro', nivel: 'medio', arquivo: 'a.gandr', codigo: 'escreva(y);\n', erro: { codigo: 'E2001', mensagem: 'x', linha: 1 }, provedor: 'chatgpt', endereco: '', modelo: 'gpt-teste' });
  const corpo = JSON.parse(r.corpo);
  confere(r.url === 'https://api.openai.com/v1/responses' && corpo.store === false && corpo.stream === true && corpo.instructions, 'ChatGPT pelo plano: API Responses com store false e stream true', r.url);
  const fluxo = 'data: {"type":"response.output_text.delta","delta":"A variável y não foi declarada antes da linha 1. "}\n\ndata: {"type":"response.output_text.delta","delta":"Declare com var antes de usar."}\n\ndata: {"type":"response.completed","response":{}}\n\n';
  const lido = g.iaResposta('chatgpt', 'medio', fluxo, 200, false);
  confere(lido.texto === 'A variável y não foi declarada antes da linha 1. Declare com var antes de usar.', 'ChatGPT pelo plano: o texto sai do fluxo de eventos', lido);
  const cc = g.iaRequisicao({ tipo: 'erro', nivel: 'medio', arquivo: 'a.gandr', codigo: 'escreva(y);\n', erro: { codigo: 'E2001', mensagem: 'x', linha: 1 }, provedor: 'claude-plano', endereco: '', modelo: 'sonnet' });
  confere(cc.erro && cc.erro.codigo === 'so_no_app', 'o Claude Code pelo plano não monta requisição HTTP: só o app roda o programa', cc);
}
confere(provedores.find((p) => p.id === 'ollama').local === true && provedores.find((p) => p.id === 'openai').local === false, 'só o Ollama é local por padrão');

const programa = 'var total = 3;\nescreva("Total: " + total);\n';
const base = { tipo: 'erro', nivel: 'medio', arquivo: 'principal.gandr', codigo: programa, erro: { codigo: 'E2001', mensagem: 'tipos diferentes', linha: 2 } };
{
  const r = g.iaRequisicao({ ...base, provedor: 'openai', endereco: '', modelo: 'gpt-teste' });
  confere(r.url === 'https://api.openai.com/v1/chat/completions' && r.metodo === 'POST', 'OpenAI: /chat/completions', r.url);
  confere(r.chave && r.chave.cabecalho === 'authorization' && r.chave.prefixo === 'Bearer ', 'OpenAI: chave no Authorization com Bearer', r.chave);
  const corpo = JSON.parse(r.corpo);
  confere(corpo.model === 'gpt-teste' && corpo.messages[0].role === 'system', 'OpenAI: modelo e instrução do sistema', corpo);
  confere(/2 \| escreva/.test(corpo.messages[1].content) && /E2001/.test(corpo.messages[1].content), 'a mensagem leva o código numerado e o erro', corpo.messages[1].content.slice(0, 300));
  confere(!/sk-/.test(r.corpo) && !r.cabecalhos.some(([k]) => /authorization|x-api-key/i.test(k)), 'a requisição do núcleo nunca leva a chave');
}
{
  const r = g.iaRequisicao({ ...base, provedor: 'anthropic', endereco: '', modelo: 'claude-teste' });
  confere(r.url === 'https://api.anthropic.com/v1/messages' && r.chave.cabecalho === 'x-api-key', 'Anthropic: /v1/messages com x-api-key', r);
  confere(r.cabecalhos.some(([k, v]) => k === 'anthropic-version' && v === '2023-06-01'), 'Anthropic: anthropic-version');
}
{
  const r = g.iaRequisicao({ ...base, provedor: 'ollama', endereco: '', modelo: 'qwen2.5-coder' });
  confere(r.url === 'http://127.0.0.1:11434/api/chat' && r.local === true && r.chave === null, 'Ollama: /api/chat local, sem chave', r);
}
{
  const ok = g.iaRequisicao({ ...base, provedor: 'compativel', endereco: 'http://localhost:1234/v1', modelo: 'm' });
  confere(ok.url === 'http://localhost:1234/v1/chat/completions' && ok.local === true, 'compatível em localhost aceita http', ok);
  const ruim = g.iaRequisicao({ ...base, provedor: 'compativel', endereco: 'http://servidor.exemplo/v1', modelo: 'm' });
  confere(ruim.erro && ruim.erro.codigo === 'endereco_invalido', 'http fora deste computador é recusado', ruim);
  const sem = g.iaRequisicao({ ...base, provedor: 'openai', endereco: '', modelo: '' });
  confere(sem.erro, 'sem modelo não monta a requisição', sem);
}
{
  const dica = g.iaRequisicao({ tipo: 'dica', nivel: 'pistas', provedor: 'openai', endereco: '', modelo: 'm', arquivo: 'a.gandr', codigo: 'escreva(1);\n', enunciado: 'Some dois números' });
  const [sistema, aluno] = JSON.parse(dica.corpo).messages;
  confere(/exercício avaliado: nunca escreva a solução/.test(sistema.content), 'no exercício a instrução proíbe a solução em qualquer nível', sistema.content.slice(0, 400));
  confere(/sem a resposta/.test(aluno.content) && /Some dois números/.test(aluno.content), 'a dica pede o próximo passo sem a resposta e leva o enunciado', aluno.content.slice(0, 400));
}
{
  const texto = 'Veja a linha 2.\n\n```gandr\nvar total = 3\nescreva("Total: " + texto(total))\n```\n\nO que muda?';
  const corpo = JSON.stringify({ choices: [{ message: { content: texto } }] });
  const pistas = g.iaResposta('openai', 'pistas', corpo, 200, false);
  confere(pistas.texto && !/```/.test(pistas.texto) && /linha 2/.test(pistas.texto), 'nível Pistas tira o código da resposta', pistas);
  const completo = g.iaResposta('openai', 'completo', corpo, 200, false);
  confere(/```gandr/.test(completo.texto), 'nível Completo mantém o código', completo);
  const ingles = g.iaResposta('openai', 'medio', JSON.stringify({ choices: [{ message: { content: 'The variable is a number and the text cannot be added without converting it first.' } }] }), 200, false);
  confere(ingles.insistir === true, 'resposta em inglês pede uma segunda tentativa', ingles);
  const recusa = g.iaResposta('openai', 'medio', '{"error":{"message":"bad key"}}', 401, false);
  confere(recusa.erro && recusa.erro.codigo === 'chave_recusada', '401 vira chave recusada', recusa);
  const modelos = g.iaModelosResposta('ollama', JSON.stringify({ models: [{ name: 'nomic-embed-text' }, { name: 'qwen2.5-coder:7b' }, { name: 'llama3.2' }] }), 200);
  confere(!modelos.modelos.includes('nomic-embed-text') && modelos.sugerido === 'qwen2.5-coder:7b', 'a lista de modelos tira os de embedding e sugere um de código', modelos);
}

// ----- tela ----------------------------------------------------------------------------------
const pacote = await build({
  stdin: {
    contents: `
      import { createElement as h } from 'react';
      import { createRoot } from 'react-dom/client';
      import { flushSync } from 'react-dom';
      import * as c from './controle';
      import * as ia from './ia';
      import { useEstado } from './estado';
      import { CaixaErro } from './paineis/comum';
      import { usePonte } from './ponte';
      import { Exercicio } from './paineis/Exercicio';
      import { RespostaIa } from './paineis/RespostaIa';
      import { Rodape } from './componentes/Rodape';
      import { Dialogos } from './componentes/Dialogos';
      import * as Dica from '@radix-ui/react-tooltip';
      import { montarEditor, editor, novoEstado, trocarEstado } from './editor/editor';
      import { ExplicarSelecao } from './componentes/ExplicarSelecao';
      window.__c = c;
      window.__editor = editor;
      window.__montarEditor = (el, camada, texto) => {
        montarEditor(el, c.ganchosDoEditor);
        trocarEstado(novoEstado(texto));
        const r = createRoot(camada);
        flushSync(() => r.render(h(Dica.Provider, null, h(ExplicarSelecao))));
        return editor();
      };
      window.__ia = ia;
      window.__estado = useEstado;
      window.__ponte = usePonte;
      window.__montar = (el, caixa) => {
        const r = createRoot(el);
        flushSync(() => r.render(h(Dica.Provider, null, h('div', null, h(CaixaErro, { caixa }), h(Exercicio), h(RespostaIa, { lugar: 'Problemas' }), h(RespostaIa, { lugar: 'Exercicio' }), h(Rodape)))));
        return r;
      };
      window.__montarDialogos = (el) => {
        const r = createRoot(el);
        flushSync(() => r.render(h(Dica.Provider, null, h(Dialogos))));
        return r;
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
  const consola = new VirtualConsole();
  consola.on('error', (...a) => console.log('ERRO', ...a));
  consola.on('jsdomError', (e) => { if (!/Not implemented/.test(e.message)) console.log('JSDOM', e.message); });
  const dom = new JSDOM('<!doctype html><html data-tema="claro"><body><div id="raiz"></div></body></html>', {
    runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: consola,
  });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
  // jsdom não mede texto: as posições vêm zeradas, o que basta para o editor
  w.document.createRange = () => {
    const r = new w.Range();
    r.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
    r.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: [][Symbol.iterator] });
    return r;
  };
  w.Range.prototype.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: [][Symbol.iterator] });
  w.Range.prototype.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
  const rede = { chamadas: [] };
  // Só conta o que sai da página: os arquivos do próprio editor (gandr.wasm) ficam de fora.
  w.fetch = async (url, op) => {
    if (new URL(String(url), w.location.href).origin === w.location.origin) return { ok: false, status: 404, text: async () => '', arrayBuffer: async () => new ArrayBuffer(0) };
    rede.chamadas.push({ url: String(url), op });
    return { status: 200, text: async () => JSON.stringify({ choices: [{ message: { content: 'O texto e o número não se somam direto. Qual função transforma o número em texto?' } }] }) };
  };
  for (const f of ['chamadas.js', 'projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) {
    try { w.eval(readFileSync(join(web, 'dist', f), 'utf8')); } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  // O núcleo de verdade (o mesmo .wasm), no lugar do trabalhador auxiliar.
  w.__ia.configurarIa(async (op, ...args) => g[op](...args));
  const avisos = [];
  w.__ia.ligarTelaDaIa({
    mudarAvisados: (iaAvisados) => w.__c.mudarPreferencias({ iaAvisados }),
    confirmar: async (titulo, texto) => { avisos.push({ titulo, texto }); return true; },
  });
  return { w, rede, avisos };
}

const espera = (ms) => new Promise((r) => setTimeout(r, ms));
const caixa = { tipo: 'compilacao', titulo: '', erros: [{ codigo: 'E2001', mensagem: 'tipos diferentes', linha: 2, coluna: 9, severidade: 'erro' }] };
const exercicio = (prova) => ({
  formato: 'gandr-exercicio-1', titulo: 'Soma', enunciado: 'Leia dois números e escreva a soma.', nivel: 'algoritmos1',
  funcoes_proibidas: [], testes: [{ nome: 'um', entrada: '1\n2\n', saida: '3\n', peso: 1 }], ...(prova ? { modo_prova: true } : {}),
});
const ligarIa = (w) => w.__c.mudarPreferencias({ iaLigada: true, iaProvedor: 'openai', iaModelo: 'gpt-teste', iaNivel: 'medio' });

{
  const { w, rede, avisos } = janela();
  const d = w.document;
  const est = w.__estado;
  await espera(20);
  confere(est.getState().iaProvedores.length === 10 && !est.getState().iaProvedores.some((p) => p.conta), 'no navegador a tela recebe os dez provedores com chave ou local, sem as contas dos planos', est.getState().iaProvedores.map((p) => p.id));
  est.setState({ exercicio: exercicio(false), cursor: { linha: 1, coluna: 1, selecionados: 4 } });
  w.__montar(d.getElementById('raiz'), caixa);
  await espera(20);
  confere(!d.getElementById('btIaErro') && !d.getElementById('btDicaIa') && !d.getElementById('btIaTrecho'), 'com a IA desligada (o padrão) nenhum botão aparece');

  ligarIa(w);
  await espera(20);
  confere(d.getElementById('btIaErro') && d.getElementById('btDicaIa') && d.getElementById('btIaTrecho'), 'com a IA ligada aparecem Explicar com IA, Pedir uma dica e Explicar trecho');
  confere(d.getElementById('btIaErro').textContent === 'Explicar com IA' && !d.getElementById('btIaErro').querySelector('svg'), 'o botão é só texto, sem ícone');

  const erro = await w.__ia.guardarChave('openai', 'sk teste');
  confere(/espaços/.test(erro || ''), 'chave com espaço é recusada', erro);
  confere(!(await w.__ia.guardarChave('openai', 'sk-teste-9876')), 'a chave fica guardada na aba');
  confere(est.getState().iaFinais.openai === '9876', 'a tela só mostra o final da chave', est.getState().iaFinais);
  confere(!JSON.stringify(w.localStorage).includes('sk-teste'), 'a chave não vai para o localStorage');

  await w.__ia.pedirAjuda('erro', 'Erro E2001', 'Problemas', { arquivo: 'principal.gandr', codigo: programa, erro: base.erro });
  confere(rede.chamadas.length === 1, 'o pedido sai uma vez', rede.chamadas.length);
  const ch = rede.chamadas[0] || { op: { headers: {} } };
  confere(ch.url === 'https://api.openai.com/v1/chat/completions' && ch.op.headers.authorization === 'Bearer sk-teste-9876', 'vai para a OpenAI com a chave da aba', ch);
  confere(avisos.length === 1 && /api\.openai\.com/.test(avisos[0].titulo + avisos[0].texto), 'antes do primeiro envio a tela diz o que sai e para onde', avisos);
  const r = est.getState().iaResposta;
  confere(r && r.estado === 'pronto' && /Qual função/.test(r.texto) && r.lugar === 'Problemas', 'a resposta aparece em Problemas', r);
  await espera(20);
  confere(/Resposta de OpenAI, gpt-teste, nível Médio/.test(d.getElementById('respostaIa')?.textContent || ''), 'o rodapé diz de onde veio e o nível', d.getElementById('respostaIa')?.textContent);

  await w.__ia.pedirAjuda('dica', 'Dica', 'Exercicio', { arquivo: 'principal.gandr', codigo: programa, enunciado: 'Soma' });
  confere(rede.chamadas.length === 2 && avisos.length === 1, 'o segundo envio ao mesmo destino não pergunta de novo', { rede: rede.chamadas.length, avisos: avisos.length });

  // Ollama em 127.0.0.1: nada de aviso, nada de chave.
  w.__c.mudarPreferencias({ iaProvedor: 'ollama', iaModelo: 'qwen2.5-coder' });
  await w.__ia.pedirAjuda('trecho', 'Trecho', 'Problemas', { arquivo: 'principal.gandr', codigo: programa, trecho: 'var total = 3;' });
  confere(rede.chamadas[2] && rede.chamadas[2].url === 'http://127.0.0.1:11434/api/chat' && avisos.length === 1, 'o Ollama local não pede confirmação', rede.chamadas[2]);
}

{
  const { w, rede, avisos } = janela();
  const d = w.document;
  const est = w.__estado;
  await espera(20);
  ligarIa(w);
  await w.__ia.guardarChave('openai', 'sk-teste-1111');
  est.setState({ exercicio: exercicio(true), cursor: { linha: 3, coluna: 1, selecionados: 6 } });
  // O que abrirExercicio faz quando o exercicio.toml traz modo_prova = true.
  w.__ia.ligarModoProva('Soma');
  w.__montar(d.getElementById('raiz'), caixa);
  await espera(20);
  confere(est.getState().iaProva === true, 'o exercício em modo prova liga o modo prova');
  confere(!d.getElementById('btIaErro') && !d.getElementById('btDicaIa') && !d.getElementById('btIaTrecho') && !d.getElementById('respostaIa'),
    'no modo prova os botões da IA não são montados, mesmo com a IA ligada');
  confere(/modo prova, sem ajuda da IA/.test(d.getElementById('exNivel')?.textContent || ''), 'o exercício avisa que está em modo prova', d.getElementById('exNivel')?.textContent);

  await w.__ia.pedirAjuda('erro', 'Erro', 'Problemas', { arquivo: 'a.gandr', codigo: programa, erro: base.erro });
  await w.__ia.pedirAjuda('trecho', 'Trecho', 'Problemas', { arquivo: 'a.gandr', codigo: programa, trecho: 'var total' });
  await w.__ia.pedirAjuda('dica', 'Dica', 'Exercicio', { arquivo: 'a.gandr', codigo: programa });
  await w.__ia.buscarModelos();
  await w.__c.explicarErroComIa(base.erro);
  await w.__c.explicarTrechoComIa();
  await w.__c.pedirDica();
  confere(rede.chamadas.length === 0, 'no modo prova nenhum pedido chama o fetch', rede.chamadas);
  confere(avisos.length === 0 && est.getState().iaResposta === null, 'no modo prova nada pergunta nem aparece', { avisos, r: est.getState().iaResposta });

  // Fechar o exercício não traz a IA de volta.
  est.setState({ exercicio: null });
  await espera(20);
  confere(!d.getElementById('btIaErro') && est.getState().iaProva === true, 'o modo prova vale até a página fechar');
}

// A escolha do provedor nas Preferências: marcas oficiais, o plano primeiro (só no app), a chave como opção.
{
  const { w } = janela();
  const d = w.document;
  const est = w.__estado;
  await espera(20);
  w.__c.mudarPreferencias({ iaLigada: true, iaProvedor: 'ollama' });
  est.setState({ dialogo: { tipo: 'preferencias' } });
  w.__montarDialogos(d.getElementById('raiz'));
  await espera(30);
  const radios = () => [...d.querySelectorAll('#escolhaProvedor [role="radio"]')];
  confere(radios().length === 10 && !d.getElementById('tituloPlanos'), 'no navegador a escolha mostra os dez provedores, sem o grupo do plano', radios().map((b) => b.id));
  confere(radios()[0].id === 'provedor-ollama' && radios()[0].getAttribute('aria-checked') === 'true', 'o Ollama vem antes das chaves e começa escolhido');
  confere(!d.getElementById('prefIaProvedor'), 'a lista de escolha antiga saiu');
  const plano = d.querySelector('.plano-app');
  confere(/Plano do ChatGPT/.test(plano?.textContent) && /Plano do Claude/.test(plano.textContent) && d.getElementById('btPrefAppConectar')?.textContent === 'Conectar', 'no navegador o plano aparece antes, com o botão Conectar', plano?.textContent);
  d.getElementById('provedor-anthropic').click();
  await espera(20);
  confere(est.getState().preferencias.iaProvedor === 'anthropic' && d.getElementById('provedor-anthropic').getAttribute('aria-checked') === 'true', 'clicar no cartão escolhe o provedor');
  confere(!!d.getElementById('prefIaChave'), 'com um provedor de chave aparece o campo da chave');
  const campoChave = () => d.getElementById('prefIaChave');
  const olho = () => campoChave().parentElement.querySelector('.pc-ver');
  confere(campoChave().type === 'password' && olho()?.textContent === 'Mostrar', 'a chave começa escondida, com o botão Mostrar');
  olho().click();
  await espera(20);
  confere(campoChave().type === 'text' && olho().textContent === 'Esconder', 'Mostrar deixa ler a chave');
  olho().click();
  await espera(20);
  confere(campoChave().type === 'password' && !d.getElementById('prefIaChaveFinal'), 'Esconder volta a cobrir a chave, sem guardar nada');
  confere(d.getElementById('provedor-compativel')?.textContent.includes('Outro endereço'), 'o compatível aparece como outro endereço');

  // No app, e no navegador ligado a ele, chegam as contas dos planos: vêm primeiro, com o estado de cada uma.
  const doApp = [
    { id: 'chatgpt', nome: 'ChatGPT', endereco: '', chave: false, onde_criar: '', descricao: 'pelo plano', local: false, conta: true },
    { id: 'claude-plano', nome: 'Claude Code', endereco: '', chave: false, onde_criar: '', descricao: 'pelo plano', local: false, conta: true },
  ];
  est.setState({
    iaProvedores: [...doApp, ...est.getState().iaProvedores],
    iaContas: { chatgpt: { conectado: true, email: 'gab@gandr.dev', plano: true }, claude: { instalado: true, pronto: false, nota: 'Falta entrar no Claude Code.' }, entrando: false, nota: '' },
  });
  await espera(20);
  confere(!d.getElementById('tituloPlanos'), 'sem a ligação com o app, a conta não vira opção no navegador');
  w.__ponte.setState({ estado: 'ligada' });
  await espera(20);
  est.setState({ iaContas: { ...est.getState().iaContas, claude: { instalado: true, pronto: false, nota: 'Falta entrar no Claude Code.' } } });
  await espera(20);
  confere(!d.querySelector('.plano-app') && !!d.getElementById('btIaDesligarNavegador'), 'com a ligação, o convite sai e aparece Desconectar');
  confere(!!d.getElementById('tituloPlanos') && radios()[0].id === 'provedor-chatgpt' && radios()[1].id === 'provedor-claude-plano', 'no app o plano vem primeiro', radios().map((b) => b.id));
  const cg = d.getElementById('provedor-chatgpt').textContent;
  confere(/Plano do ChatGPT/.test(cg) && /Entrou como gab@gandr\.dev/.test(cg) && /conectado/.test(cg), 'o cartão do ChatGPT diz com que conta entrou', cg);
  const cl = d.getElementById('provedor-claude-plano').textContent;
  confere(/Plano do Claude/.test(cl) && /Falta entrar/.test(cl) && !/conectado/.test(cl), 'o cartão do Claude mostra o que falta', cl);
  d.getElementById('provedor-chatgpt').click();
  await espera(20);
  confere(!!d.getElementById('contaChatGpt') && !d.getElementById('prefIaChave'), 'o plano do ChatGPT mostra a conta, sem campo de chave');
  est.setState({ iaContas: { ...est.getState().iaContas, chatgpt: { conectado: false, email: '', plano: false } } });
  await espera(20);
  confere(!!d.getElementById('btIaEntrarChatGpt')?.querySelector('.marca-ia') && d.querySelectorAll('.passos-conta li').length === 3, 'sem conta: o botão Continuar com o ChatGPT leva a marca e os três passos aparecem');
  d.getElementById('provedor-claude-plano').click();
  await espera(20);
  confere(/\/login/.test(d.getElementById('contaClaudeCode')?.textContent || ''), 'o Claude explica a entrada pelo Claude Code');
}

// As marcas são os SVGs oficiais do pacote da LobeHub, sem ladrilho em volta.
{
  const pasta = join(web, 'ui', 'src', 'marcas', 'ia');
  const fonte = readFileSync(join(web, 'ui', 'src', 'marcas', 'ia.ts'), 'utf8');
  const bloco = fonte.slice(fonte.indexOf('POR_PROVEDOR'), fonte.indexOf('};', fonte.indexOf('POR_PROVEDOR')));
  const usados = [...bloco.matchAll(/:\s*'([a-z-]+)',/g)].map((m) => m[1]);
  const faltam = [...new Set(usados)].filter((f) => { try { return !/^<svg[\s>]/.test(readFileSync(join(pasta, `${f}.svg`), 'utf8')); } catch { return true; } });
  confere(usados.length === 11 && faltam.length === 0, 'cada provedor tem o SVG oficial na pasta de marcas', faltam);
  const css = readFileSync(join(web, 'ui', 'src', 'estilo.css'), 'utf8');
  const marca = css.slice(css.indexOf('.marca-ia {'), css.indexOf('}', css.indexOf('.marca-ia {')));
  confere(!/background|border/.test(marca), 'a marca fica solta, sem fundo nem borda em volta', marca);
}

// O controle liga o modo prova ao abrir o exercício e marca a entrega.
{
  const fonte = readFileSync(join(web, 'ui', 'src', 'controle.ts'), 'utf8');
  confere(/if \(dados\.modo_prova\) ligarModoProva\(dados\.titulo\)/.test(fonte), 'abrirExercicio liga o modo prova pelo exercicio.toml');
  confere(/\/\/ ia: desligada \(modo prova\)/.test(fonte), 'a resposta entregue registra que a IA estava desligada');
}

// Sem modelo escolhido, o pedido usa o recomendado do provedor; a lista e o esforço ficam no cartão e no balão.
{
  const { w, rede } = janela();
  const d = w.document;
  const est = w.__estado;
  await espera(20);
  let listaDaOpenAi = [{ id: 'gpt-4o-mini' }, { id: 'gpt-5' }, { id: 'gpt-5-mini' }];
  const fetchBase = w.fetch;
  w.fetch = async (url, op) => {
    if (String(url).endsWith('/v1/models')) {
      rede.chamadas.push({ url: String(url), op });
      return { status: 200, text: async () => JSON.stringify({ data: listaDaOpenAi }) };
    }
    return fetchBase(url, op);
  };
  const corpo = () => JSON.parse(rede.chamadas.filter((c) => c.url.endsWith('/chat/completions')).at(-1)?.op.body || '{}');
  w.__c.mudarPreferencias({ iaLigada: true, iaProvedor: 'openai', iaModelo: '', iaNivel: 'medio' });
  await w.__ia.guardarChave('openai', 'sk-teste-2222');
  est.setState({ exercicio: exercicio(false), cursor: { linha: 1, coluna: 1, selecionados: 4 } });
  w.__montar(d.getElementById('raiz'), caixa);
  await espera(20);

  await w.__ia.pedirAjuda('erro', 'Erro E2001', 'Problemas', { arquivo: 'principal.gandr', codigo: programa, erro: base.erro });
  const p0 = est.getState().preferencias;
  confere(rede.chamadas.length === 2 && rede.chamadas[0].url.endsWith('/v1/models'), 'sem modelo, o pedido busca a lista do provedor antes', rede.chamadas.map((c) => c.url));
  confere(p0.iaModelo === 'gpt-5' && corpo().model === 'gpt-5', 'e usa o modelo recomendado, sem passar por Preferências', { modelo: p0.iaModelo, corpo: corpo().model });
  confere(est.getState().iaResposta?.estado === 'pronto', 'a resposta chega normalmente', est.getState().iaResposta);
  confere(corpo().reasoning_effort === 'medium', 'o gpt-5 vai com o esforço padrão (médio)', corpo().reasoning_effort);
  await espera(20);
  confere(d.getElementById('respostaIaModelo')?.textContent.includes('gpt-5') && d.getElementById('respostaIaEsforco'), 'o rodapé do balão traz o modelo e o esforço para trocar ali');

  w.__ia.mudarEsforco('alto');
  await w.__ia.refazerPedido();
  confere(corpo().reasoning_effort === 'high' && corpo().model === 'gpt-5', 'trocar o esforço pede de novo, agora com esforço alto', corpo());
  w.__ia.mudarModelo('gpt-4o-mini');
  await w.__ia.refazerPedido();
  confere(corpo().model === 'gpt-4o-mini' && !('reasoning_effort' in corpo()), 'num modelo sem esforço o campo não vai', corpo());
  confere(est.getState().preferencias.iaEsforco === '', 'e o esforço guardado volta ao padrão', est.getState().preferencias.iaEsforco);
  await espera(20);
  confere(!d.getElementById('respostaIaEsforco'), 'o balão esconde o esforço quando o modelo não aceita');

  // provedor sem modelos: o balão mostra o motivo e um botão que abre Preferências na parte da IA
  listaDaOpenAi = [];
  w.__c.mudarPreferencias({ iaModelo: '' });
  est.setState({ iaModelos: { provedor: '', lista: [], sugerido: '', erro: '', buscando: false } });
  await w.__ia.pedirAjuda('erro', 'Erro E2001', 'Problemas', { arquivo: 'principal.gandr', codigo: programa, erro: base.erro });
  const rErro = est.getState().iaResposta;
  confere(rErro?.estado === 'erro' && rErro.acao === 'preferencias', 'sem modelo nenhum, o erro aponta para Preferências', rErro);
  await espera(30);
  const bt = d.getElementById('btAbrirPreferenciasIa');
  confere(bt && /Abrir Preferências da IA/.test(bt.textContent), 'o balão mostra o botão Abrir Preferências da IA');
  bt?.click();
  confere(est.getState().dialogo?.tipo === 'preferencias' && est.getState().dialogo.secao === 'secaoIa', 'o botão abre Preferências direto na parte da IA', est.getState().dialogo);
}

// No cartão do provedor conectado: o modelo numa lista, com o recomendado marcado, e o esforço quando o modelo aceita.
{
  const { w } = janela();
  const d = w.document;
  const est = w.__estado;
  await espera(20);
  w.fetch = async (url) => {
    if (String(url).includes('/v1/models')) return { status: 200, text: async () => JSON.stringify({ data: [{ id: 'claude-sonnet-4-5' }, { id: 'claude-opus-4-1' }, { id: 'claude-3-5-haiku-20241022' }] }) };
    return { status: 404, text: async () => '' };
  };
  w.__c.mudarPreferencias({ iaLigada: true, iaProvedor: 'anthropic', iaModelo: '' });
  est.setState({ dialogo: { tipo: 'preferencias' } });
  w.__montarDialogos(d.getElementById('raiz'));
  await espera(30);
  confere(d.getElementById('prefIaModeloTexto') && !d.getElementById('prefIaModelo'), 'sem chave guardada não há lista: só o campo para digitar');
  await w.__ia.guardarChave('anthropic', 'sk-ant-teste-3333');
  await espera(60);
  const pr = est.getState().preferencias;
  confere(est.getState().iaModelos.lista.length === 3 && pr.iaModelo === est.getState().iaModelos.sugerido && pr.iaModelo, 'ao guardar a chave a lista vem sozinha e o recomendado fica escolhido', { lista: est.getState().iaModelos, modelo: pr.iaModelo });
  const gatilho = d.getElementById('prefIaModelo');
  confere(gatilho && gatilho.getAttribute('role') === 'combobox' && gatilho.textContent.includes(pr.iaModelo), 'o modelo aparece numa lista de escolha', gatilho?.outerHTML.slice(0, 200));
  const esforco = d.getElementById('prefIaEsforco');
  confere(esforco && /Sem pensar antes/.test(esforco.textContent), 'o Claude Sonnet 4.5 mostra o esforço, com o padrão sem pensar antes', { modelo: est.getState().preferencias.iaModelo, txt: esforco?.textContent });
  w.__ia.mudarModelo('claude-3-5-haiku-20241022');
  await espera(30);
  confere(!d.getElementById('prefIaEsforco'), 'num modelo que não pensa antes, o esforço some');
  const ops = w.__ia.opcoesDeModelo(est.getState().iaModelos.lista, 'claude-sonnet-4-5', 'meu-modelo');
  confere(ops[0].valor === 'meu-modelo' && ops[0].nota === 'digitado' && ops.find((o) => o.valor === 'claude-sonnet-4-5').nota === 'recomendado', 'a lista marca o recomendado e mantém um modelo digitado à mão', ops);
  confere(JSON.stringify(w.__ia.esforcosDoModelo('chatgpt', 'gpt-5-codex')) === JSON.stringify({ opcoes: ['baixo', 'medio', 'alto'], padrao: 'medio' }) && w.__ia.esforcosDoModelo('ollama', 'qwen2.5-coder') === null, 'o esforço segue a mesma regra do núcleo (ChatGPT sim, Ollama não)');
}

// O botão Explicar junto da seleção e o balão ao lado do trecho.
{
  const { w, rede } = janela();
  const d = w.document;
  const est = w.__estado;
  await espera(20);
  d.body.insertAdjacentHTML('beforeend', '<div id="ed"></div><div id="camada"></div>');
  const v = w.__montarEditor(d.getElementById('ed'), d.getElementById('camada'), 'var total = 3;\nescreva("Total: " + total);\nvar   a = 1;\n');
  v.focus();
  const botao = () => d.getElementById('btExplicarSelecao');
  const selecionar = (anchor, head) => v.dispatch({ selection: { anchor, head }, userEvent: 'select.pointer' });
  const assentar = () => espera(450);

  selecionar(0, 9);
  await assentar();
  confere(est.getState().flutuante?.botao && !botao(), 'com a IA desligada o editor mede, mas o botão não existe', est.getState().flutuante);

  ligarIa(w);
  await w.__ia.guardarChave('openai', 'sk-teste-1111');
  selecionar(0, 13);
  await espera(160);
  confere(!botao(), 'logo depois de selecionar o botão ainda não aparece (a seleção precisa assentar)');
  await assentar();
  confere(botao() && /Explicar/.test(botao().textContent), 'com a IA ligada, a seleção assentada mostra o botão Explicar', d.getElementById('camada').innerHTML.slice(0, 300));
  confere(botao()?.dataset.lado === 'abaixo', 'seleção feita para baixo: o botão fica embaixo da ponta');
  selecionar(13, 0);
  await assentar();
  confere(botao()?.dataset.lado === 'acima', 'seleção feita para cima: o botão fica em cima');

  selecionar(4, 6);
  await assentar();
  confere(!botao(), 'duas letras são seleção acidental: nada aparece');
  selecionar(46, 49);
  await assentar();
  confere(!botao(), 'só espaços também não contam', JSON.stringify(v.state.sliceDoc(46, 49)));
  const EditorSelection = v.state.selection.constructor;
  v.dispatch({ selection: EditorSelection.create([EditorSelection.range(0, 3), EditorSelection.range(14, 21)]) });
  await assentar();
  confere(!botao(), 'várias seleções (vários cursores) não mostram o botão');

  // arrastando o mouse: só aparece depois que o botão do mouse sobe
  v.contentDOM.dispatchEvent(new w.MouseEvent('mousedown', { button: 0, bubbles: true }));
  selecionar(0, 13);
  await assentar();
  confere(!botao(), 'enquanto o mouse está apertado o botão não aparece');
  d.dispatchEvent(new w.MouseEvent('mouseup', { button: 0, bubbles: true }));
  selecionar(0, 13);
  await assentar();
  confere(botao(), 'quando o mouse sobe e a seleção assenta, o botão aparece');

  v.dispatch({ changes: { from: v.state.doc.length, insert: 'x' }, userEvent: 'input.type' });
  await espera(20);
  confere(est.getState().flutuante.botao === null, 'digitar esconde o botão na hora');
  await espera(200);
  confere(!botao(), 'e ele sai da tela');
  selecionar(0, 13);
  await assentar();
  v.contentDOM.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  await espera(20);
  confere(est.getState().flutuante.botao === null && v.state.selection.main.to === 13, 'Esc esconde o botão e mantém a seleção');
  await espera(200);

  selecionar(0, 13);
  await assentar();
  const antes = rede.chamadas.length;
  botao().dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
  await espera(250);
  const r = est.getState().iaResposta;
  confere(rede.chamadas.length === antes + 1, 'o clique em Explicar faz um pedido', rede.chamadas.length - antes);
  confere(r && r.lugar === 'Editor' && r.tipo === 'trecho' && r.estado === 'pronto', 'a explicação vem para o editor, não para Problemas', r);
  confere(JSON.parse(rede.chamadas.at(-1).op.body).messages[1].content.includes('var total = 3;'), 'o pedido leva o trecho selecionado');
  confere(d.getElementById('balaoExplicacao')?.querySelector('#respostaIa') && /Qual função/.test(d.getElementById('balaoExplicacao').textContent), 'a resposta abre no balão junto do trecho', d.getElementById('camada').innerHTML.slice(0, 400));
  confere(est.getState().flutuante?.ancora && !botao(), 'o balão fica preso ao trecho e o botão sai da frente', est.getState().flutuante);
  confere(v.state.selection.main.from === 0 && v.state.selection.main.to === 13, 'a seleção continua a mesma depois do clique');
  v.dispatch({ changes: { from: 0, insert: '// nota\n' } });
  await espera(40);
  confere(d.getElementById('balaoExplicacao') && est.getState().flutuante.ancora, 'escrever acima do trecho não fecha o balão (ele acompanha o trecho)');
  v.contentDOM.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
  await espera(40);
  confere(est.getState().iaResposta === null && !d.getElementById('balaoExplicacao'), 'Esc fecha o balão');

  // modo prova: nem botão nem balão, e nada sai
  w.__ia.ligarModoProva('Prova');
  selecionar(8, 21);
  await assentar();
  const antesProva = rede.chamadas.length;
  await w.__c.explicarTrechoComIa();
  await espera(40);
  confere(!botao() && !d.getElementById('balaoExplicacao') && rede.chamadas.length === antesProva, 'no modo prova não há botão, nem balão, nem pedido');
}

console.log(`${total - falhas} de ${total} conferências passaram`);
process.exit(falhas ? 1 : 0);
