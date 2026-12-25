// O painel Explicar do Assistir, num navegador de verdade e com um provedor de mentira: os marcos, a explicação de um
// passo, a conferência, os erros, o telefone, sem IA conectada no navegador e no app, e a prova. Nada sai para a rede.
//
//   sh web/montar.sh
//   node web/testes/explicar.mjs [pasta-das-capturas]
import { createServer } from 'node:http';
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}
async function cenario(nome, f) {
  try {
    await f();
  } catch (e) {
    confere(false, nome, String(e.message || e));
    await nav.foto(`falha-${nome.replace(/[^a-z]+/gi, '-').slice(0, 30)}`);
  }
}
const dist = join(import.meta.dirname, '../dist');
const PAGINA = join(dist, 'teste-explicar.html');
const LANDING = join(dist, 'teste-explicar-fora.html');

const PROGRAMA = `var notas = [5, 8, 3, 9, 2];
para i em 0..4 {
    para j em 0..(4 - i) {
        se notas[j] > notas[j + 1] {
            var guardada = notas[j];
            notas[j] = notas[j + 1];
            notas[j + 1] = guardada;
        }
    }
}
escreva(notas);
`;

/** O que o provedor de mentira responde, e o app de mentira (só quando a página abre com #app). Roda dentro da página. */
function deMentira() {
  const respostas = {
    passo: 'A linha 4 olhou duas notas que estão lado a lado e perguntou se a da esquerda é maior que a da direita.\n\nComo a resposta foi sim, o programa entra no `se` e vai trocar as duas. É assim que as notas grandes vão andando para o fim, uma casa por vez.',
    outro: 'Pense numa fila de crianças por altura. O professor olha duas que estão juntas e, se a da frente é mais alta, pede para as duas trocarem de lugar. Esta linha é o professor olhando.',
    errada: 'Aqui `guardada` recebe 77, e depois `contador` muda.',
    marcos: (n) => [
      'O programa guarda as cinco notas numa fila, na ordem em que foram escritas. Ainda está tudo bagunçado: o 9 vem antes do 2.',
      'O programa andou pela fila comparando cada nota com a vizinha. Toda vez que a da esquerda era maior, as duas trocavam. Com isso o 9, que é a maior, foi empurrado até o fim.',
      'Mais uma passada pela fila, só que desta vez sem olhar o último lugar, porque o 9 já está nele. O 8 é o maior dos que sobraram e para logo antes do 9.',
      'De novo a mesma ideia, com menos notas para olhar. O 5 chega na posição dele.',
      'Sobraram só duas notas para comparar. Depois dela não tem mais nada fora de ordem.',
      'Com a fila arrumada, o programa mostra as notas na tela, da menor para a maior.',
      'Acabou. O programa não precisou de outra fila para arrumar as notas: só trocou vizinhas.',
    ].slice(0, n).map((t, i) => `[${i + 1}] ${t}`).join('\n\n'),
  };
  window.modo = 'ok';
  window.pedidos = [];
  const responder = (usuario) => {
    if (window.modo === 'errada') return respostas.errada;
    if (/Explique as etapas/.test(usuario)) return respostas.marcos((usuario.match(/^\[\d+\] /gm) || []).length);
    return /de outro jeito/.test(usuario) ? respostas.outro : respostas.passo;
  };
  const deVerdade = window.fetch;
  window.fetch = async (url, o = {}) => {
    const u = String(url?.url || url);
    if (!/^https?:/.test(u) || u.startsWith(location.origin) || /^http:\/\/127\.0\.0\.1:4782\d\//.test(u)) return deVerdade(url, o);
    const sai = (j, status = 200) => new Response(JSON.stringify(j), { status });
    if (/\/(api\/tags|models)/.test(u)) return sai({ models: [{ name: 'qwen2.5-coder:7b' }], data: [{ id: 'qwen2.5-coder:7b' }] });
    const corpo = JSON.parse(o.body);
    const usuario = corpo.messages.at(-1).content;
    window.pedidos.push({ url: u, usuario, sistema: corpo.messages[0].content, chave: o.headers?.authorization });
    if (window.modo === 'cai') throw new TypeError('sem rede');
    if (window.modo === 'limite') return sai({ error: { message: 'too many' } }, 429);
    await new Promise((ok, nao) => {
      const t = setTimeout(ok, window.modo === 'lento' ? 60000 : 350);
      o.signal?.addEventListener('abort', () => (clearTimeout(t), nao(new DOMException('parou', 'AbortError'))));
    });
    const texto = responder(usuario);
    return sai({ message: { content: texto }, choices: [{ message: { content: texto } }] });
  };
  if (location.hash === '#celular') Object.defineProperty(navigator, 'userAgent', { value: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)' });
  if (!location.hash.startsWith('#app')) return;
  // o app: cada canal é um núcleo em wasm, e as contas são de mentira
  const nucleos = {};
  let cru = null;
  const canal = (nome) => (nucleos[nome] ??= (async () => {
    const original = GandrChamadas.criarApi;
    if (!window.GandrNucleo && !window.criarGandr) await new Promise((ok) => { const s = document.createElement('script'); s.src = 'nucleo.js'; s.onload = ok; document.head.append(s); });
    const modulo = await (window.moduloDoTeste ??= deVerdade('gandr.wasm').then((r) => r.arrayBuffer()).then((b) => WebAssembly.compile(b)));
    GandrChamadas.criarApi = (t) => ((cru = t), original(t));
    (window.criarGandr || window.GandrNucleo.criarGandr)(modulo);
    GandrChamadas.criarApi = original;
    return cru;
  })());
  window.contaDoChatGpt = { conectado: false, email: '', plano: false };
  const comandos = {
    gandr_chamar: async (a) => (await canal(a.canal))({ ...a }, () => null, () => {}),
    arquivos_iniciais: () => (window.iniciais || []).splice(0),
    ia_prova_estado: () => location.hash === '#app-prova',
    ia_chave: () => null,
    ia_chatgpt_estado: () => JSON.stringify(window.contaDoChatGpt),
    ia_claude_code_estado: () => JSON.stringify({ instalado: false, pronto: false, nota: 'Não achei o Claude Code neste computador. Instale e entre com /login.' }),
    ia_chatgpt_entrar: () => new Promise((ok) => (window.entrou = () => { window.contaDoChatGpt = { conectado: true, email: 'aluna@exemplo.edu.br', plano: true }; ok('{"resultado":"ok"}'); })),
    ia_modelos: () => JSON.stringify({ modelos: ['qwen2.5-coder:7b'], sugerido: 'qwen2.5-coder:7b' }),
    ia_pedir: ({ pedido }) => { const p = JSON.parse(pedido); window.pedidos.push(p); return JSON.stringify({ texto: respostas.passo }); },
  };
  const ouvintes = [];
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
    transformCallback: (f) => (ouvintes.push(f), ouvintes.length - 1),
    invoke: async (nome, args) => {
      if (nome === 'plugin:event|listen' && args.event === 'gandr-abrir') window.sistemaMandouAbrir = () => ouvintes[args.handler]({});
      return comandos[nome] ? comandos[nome](args) : null;
    },
  };
}
writeFileSync(PAGINA, readFileSync(join(dist, 'index.html'), 'utf8').replace('<head>', `<head><script src="chamadas.js"></script><script>(${deMentira})()</script>`));

const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: 8197 });
let onde = 'window';
let linkDoApp = '';
const no = (corpo, ...args) => nav.rodar(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, ...args);
const ate = (corpo, oQue, ms = 15000, ...args) => nav.ate(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, oQue, ms, ...args);
const COM_IA = { iaLigada: true, iaProvedor: 'ollama', iaModelo: 'qwen2.5-coder:7b', mascote: 'broto' };

/** Abre o editor com o programa, já na cena. */
async function abrir({ telefone = false, tema = 'claro', pref = {}, app = '', animado = false, codigo = PROGRAMA } = {}) {
  onde = 'window';
  await nav.abrir('/versao.json');
  await nav.rodar(`(tema, pref) => {
    localStorage.clear();
    localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true, ...pref }));
    localStorage.setItem('gandr.tema', tema);
  }`, tema, { reduzirAnimacoes: !animado, ...pref });
  const endereco = `teste-explicar.html${app}`;
  await nav.abrir(`/${endereco}`);
  await nav.ate(`() => Object.keys(localStorage).some((k) => k.startsWith('gandr.projeto.'))`, 'o projeto aparecer', 30000);
  await nav.rodar(`(codigo) => {
    const k = Object.keys(localStorage).find((k) => k.startsWith('gandr.projeto.'));
    const p = JSON.parse(localStorage[k]);
    p.arquivos[0].texto = codigo;
    sessionStorage.projeto = JSON.stringify([k, p]);
  }`, codigo);
  await nav.abrir('/versao.json');
  await nav.rodar(`() => { const [k, p] = JSON.parse(sessionStorage.projeto); localStorage[k] = JSON.stringify(p); }`);
  if (telefone) {
    await nav.rodar(`(e) => { document.body.innerHTML = '<iframe id="telefone" src="' + e + '" style="border:0;width:390px;height:780px"></iframe>'; }`, endereco);
    onde = `document.getElementById('telefone').contentWindow`;
  } else await nav.abrir(`/${endereco}`);
  await ate(`(j, d) => !!d.querySelector('#btAssistir:not([disabled])')`, 'o editor abrir', 30000);
  await esperar(200);
  await no(`(j, d) => { const b = d.querySelector('#btAssistir'); b.focus(); b.click(); }`);
  await ate(`(j, d) => d.querySelector('.palco.aberto') && d.querySelector('.palco-espera').hidden`, 'a cena abrir', 30000);
}
const tecla = (k, mais = {}) => no(`(j, d, k, mais) => { (d.activeElement || d.body).dispatchEvent(new j.KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true, ...mais })); }`, k, mais);
const clicar = async (q) => {
  await ate(`(j, d, q) => !!d.querySelector(q)`, `achar ${q}`, 6000, q);
  await no(`(j, d, q) => d.querySelector(q).click()`, q);
};
const texto = (q) => no(`(j, d, q) => d.querySelector(q)?.textContent ?? null`, q);
const tem = (q) => no(`(j, d, q) => !!d.querySelector(q)`, q);
const quantosPedidos = () => no(`(j) => j.pedidos.length`);
const modo = (m) => no(`(j, d, m) => { j.modo = m; }`, m);
const escrever = (q, v) => no(`(j, d, q, v) => { const i = d.querySelector(q); i.focus(); Object.getOwnPropertyDescriptor(i.constructor.prototype, 'value').set.call(i, v); i.dispatchEvent(new j.Event('input', { bubbles: true })); }`, q, v);
/** Quem acabou de conectar escolhe o mascote antes da primeira explicação. */
const pularMascote = async () => {
  await clicar('#btPularMascote');
  await ate(`(j, d) => !!d.querySelector('#btPedirExplicacao')`, 'seguir para a explicação');
};
const marcos = () => no(`(j, d) => [...d.querySelectorAll('.explicar-marcos li')].map((x) => [x.querySelector('button').textContent, x.className])`);
/** Vai para o marco `n` (o primeiro é 0) e espera a cena chegar. */
const irAoMarco = async (n) => {
  await no(`(j, d, n) => d.querySelectorAll('.explicar-marcos li button')[n].click()`, n);
  await ate(`(j, d, n) => d.querySelectorAll('.explicar-marcos li')[n].className === 'aqui'`, `a cena chegar ao marco ${n + 1}`, 8000, n);
  await quieta();
};
/** O serviço que o app abre em 127.0.0.1 (desktop/src-tauri/src/navegador.rs), de mentira. */
async function gandrDeMentira() {
  const g = { pedidos: [], perguntas: 0, semChave: 0, conectado: false, permitido: false, permitir: () => (g.permitido = true) };
  const chave = 'chave-deste-navegador';
  const s = createServer((req, res) => {
    let corpo = '';
    req.on('data', (x) => (corpo += x));
    req.on('end', async () => {
      const cors = { 'access-control-allow-origin': req.headers.origin || '', 'access-control-allow-headers': 'authorization, content-type', 'cross-origin-resource-policy': 'cross-origin' };
      if (req.method === 'OPTIONS') return res.writeHead(204, cors).end();
      const sai = (j, status = 200) => res.writeHead(status, { ...cors, 'content-type': 'application/json' }).end(JSON.stringify(j));
      const ligado = req.headers.authorization === `Bearer ${chave}`;
      if (req.url === '/gandr') return sai({ gandr: '1.0.0', ligado });
      if (req.url === '/ligar') return (g.perguntas++, sai({ pergunta: 'p1', codigo: '0482' }));
      if (req.url === '/ligar/p1') {
        await esperar(150);
        return sai(g.permitido ? { estado: 'permitido', chave } : { estado: 'esperando' });
      }
      if (!ligado) return (g.semChave++, sai({ erro: { codigo: 'sem_permissao', mensagem: 'sem permissão' } }, 401));
      if (req.url === '/chatgpt') return sai({ conectado: g.conectado, email: g.conectado ? 'aluna@exemplo.edu.br' : '', plano: g.conectado });
      if (req.url === '/chatgpt/entrar') return ((g.conectado = true), sai({ resultado: 'ok' }));
      if (req.url === '/claude') return sai({ instalado: true, pronto: false, nota: 'O Claude Code está instalado, mas sem login. Abra o terminal, rode claude e entre com /login.' });
      if (req.url === '/modelos') return sai({ modelos: ['gpt-5.2'], sugerido: 'gpt-5.2' });
      if (req.url === '/pedir') return (g.pedidos.push(JSON.parse(corpo)), sai({ texto: 'O Gandr respondeu pela conta.' }));
      sai({}, 404);
    });
  });
  await new Promise((ok, nao) => s.on('error', nao).listen(47821, '127.0.0.1', ok));
  g.fechar = () => new Promise((ok) => (s.closeAllConnections(), s.close(ok)));
  return g;
}
/** Espera a cena parar de andar. */
const quieta = async () => {
  for (let v = -1, u = -2; v !== u; await esperar(160)) [u, v] = [v, await no(`(j, d) => Number(d.querySelector('.palco-tempo:not(.palco-onde)').value)`)];
};
/** Um passo para a frente, até o painel mostrar outro. */
const avancar = async () => {
  const antes = await texto('.explicar-onde p');
  for (let k = 0; k < 4 && (await texto('.explicar-onde p')) === antes; k++) {
    await no(`(j, d) => d.querySelector('.palco-avancar, [aria-label="Avançar um acontecimento"]').click()`);
    await quieta();
  }
};
const lugar = () => no(`(j, d) => { const q = (s) => d.querySelector(s)?.getBoundingClientRect(); const [p, x] = [q('.palco'), q('.explicar')]; return { cena: [p.width, p.height].map(Math.round), painel: x && [x.left, x.top, x.width, x.height].map(Math.round), tela: [j.innerWidth, j.innerHeight] }; }`);

try {
  await cenario('os marcos e o passo, com a IA conectada', async () => {
    await abrir({ pref: COM_IA });
    const antes = await lugar();
    await tecla('e');
    await ate(`(j, d) => !!d.querySelector('.explicar.aberto .explicar-frase')`, 'o painel abrir com a tecla E');
    await esperar(300);
    const l = await lugar();
    confere(antes.cena[0] === l.tela[0] && l.cena[0] + l.painel[2] === l.tela[0] && l.painel[0] === l.cena[0] && l.painel[2] >= 372, 'de lado, e a cena fica com o resto', [antes, l]);
    confere(await no(`(j, d) => d.querySelector('.palco-tocar').getAttribute('aria-label') !== 'Pausar'`), 'a cena para quando o painel abre');
    confere(await no(`(j, d) => d.querySelector('.explicar').contains(d.activeElement)`), 'o foco entra no painel');
    confere((await quantosPedidos()) === 0, 'nada é enviado sem pedir');
    await clicar('#aba-marcos');
    const ms = await marcos();
    confere(ms.length >= 3 && ms.length <= 9 && ms.some(([t]) => /já est(á|ão) na posição final/.test(t)) && /^Fim/.test(ms.at(-1)[0]), 'de 3 a 9 marcos, tirados da execução', ms);
    await irAoMarco(1);
    await irAoMarco(3);
    await irAoMarco(2);
    confere((await marcos()).map((x) => x[1]).join() .startsWith('foi,foi,aqui,'), 'a cena vai e volta pelos marcos', await marcos());
    // tocando, o marco de agora anda sozinho
    await no(`(j, d) => d.querySelector('.palco-tocar').click()`);
    await ate(`(j, d) => d.querySelectorAll('.explicar-marcos li.foi').length >= 3`, 'o marco acompanhar a cena', 40000);
    await no(`(j, d) => d.querySelector('.palco-tocar').click()`);
    await irAoMarco(1);

    await clicar('#aba-passo');
    // a pergunta que levou à troca
    for (let k = 0; k < 30 && !/Sim\./.test(await texto('.explicar-frase')); k++) {
      await avancar();
    }
    confere(/Nenhum valor mudou/.test(await texto('.explicar-conteudo')), 'uma pergunta não muda nada, e o painel diz', await texto('.explicar-conteudo'));
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.explicar-espera')`, 'mostrar que espera');
    confere(await no(`(j, d) => d.querySelector('.explicar-conversa [aria-live]').getAttribute('aria-busy') === 'true'`), 'o leitor de tela sabe que está esperando');
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'a explicação chegar');
    const p = await no(`(j) => j.pedidos[0]`);
    confere(/Linha 4: se notas\[j\] > notas\[j \+ 1\]/.test(p.usuario) && /Valores antes: .*notas = \[/.test(p.usuario) && /  4 \| /.test(p.usuario), 'o pedido leva a linha, os valores e o código', p.usuario.slice(0, 900));
    confere(/Nunca invente um valor/.test(p.sistema) && /aluno iniciante/.test(p.sistema), 'a instrução manda não inventar e falar simples');
    confere(/aparecem na execução.*pode ter erros/.test(await texto('.explicar-conferido')) && /Ollama, qwen2.5-coder:7b, nível Médio/.test(await texto('.explicar-conferido')), 'diz o que foi conferido e quem respondeu', await texto('.explicar-conferido'));
    await esperar(400);
    await nav.foto('explicar-computador-resposta');
    // de outro jeito
    await no(`(j, d) => [...d.querySelectorAll('.explicar-sugestoes button')].find((b) => /outro jeito/.test(b.textContent)).click()`);
    await ate(`(j, d) => d.querySelectorAll('.explicar-fala .explicar-texto').length === 2`, 'a segunda explicação');
    confere(/O que o aluno já leu/.test(await no(`(j) => j.pedidos[1].usuario`)), 'o segundo pedido leva o que já foi lido');
    // pergunta escrita: as letras não mexem na cena
    const passo = await texto('.explicar-onde span');
    await escrever('#campoExplicar', 'por que não');
    for (const k of [' ', 'n', 'q', 'e', 'ArrowRight']) await tecla(k);
    await esperar(300);
    confere((await texto('.explicar-onde span')) === passo && (await tem('.explicar.aberto')), 'quem escreve não aperta atalho');
    await tecla('Enter');
    await ate(`(j, d) => d.querySelectorAll('.explicar-fala .explicar-texto').length === 3`, 'a resposta da pergunta');
    confere(/O aluno pergunta: por que não/.test(await no(`(j) => j.pedidos[2].usuario`)), 'a pergunta do aluno vai no pedido');
    // as respostas ficam no passo delas
    await no(`(j, d) => d.querySelector('.palco-tempo:not(.palco-onde)').focus()`);
    await tecla('ArrowRight');
    await ate(`(j, d) => !d.querySelector('.explicar-fala')`, 'o outro passo não ter resposta');
    await quieta();
    await tecla('ArrowLeft');
    await ate(`(j, d) => d.querySelectorAll('.explicar-fala').length === 3`, 'as respostas do passo continuarem lá');
    confere((await quantosPedidos()) === 3, 'sem pedir de novo');

    // os marcos explicados
    await clicar('#aba-marcos');
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.explicar-do-marco .explicar-texto')`, 'a explicação de cada marco');
    await irAoMarco(2);
    await no(`(j, d) => { d.querySelector('.palco').focus(); d.querySelector('.explicar-conteudo').scrollTo(0, 0); }`);
    await esperar(500);
    await nav.foto('explicar-computador-marcos');

    // Esc recolhe, e só depois fecha a cena
    await no(`(j, d) => d.querySelector('#aba-marcos').focus()`);
    await tecla('Escape');
    await ate(`(j, d) => !!d.querySelector('.explicar.recolhido')`, 'Esc recolher');
    await esperar(400);
    const r = await lugar();
    confere(r.painel[2] === 60 && r.cena[0] === r.tela[0] - 60, 'recolhido, fica uma régua estreita', r);
    await nav.foto('explicar-computador-recolhido');
    confere(await no(`(j, d) => d.querySelector('.explicar').contains(d.activeElement)`), 'o foco fica no botão de abrir');
    await no(`(j, d) => d.querySelectorAll('.explicar-trilho li button')[1].click()`);
    await ate(`(j, d) => d.querySelectorAll('.explicar-trilho li button')[1].getAttribute('aria-current') === 'step'`, 'a régua também leva ao marco', 8000);
    await tecla('Escape');
    await ate(`(j, d) => !d.querySelector('.palco')`, 'o segundo Esc fechar a cena');
  });

  await cenario('escolher o mascote e o nome', async () => {
    await abrir({ pref: { ...COM_IA, mascote: '' } });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => d.querySelectorAll('.escolher-grade [role="radio"]').length === 10`, 'os dez para escolher');
    const marcado = () => no(`(j, d) => [...d.querySelectorAll('.escolher-grade [aria-checked="true"]')].map((b) => b.dataset.quem).join()`);
    confere((await marcado()) === 'broto' && (await no(`(j, d) => d.activeElement.dataset.quem`)) === 'broto', 'o Broto já vem marcado, com o foco nele', await marcado());
    const passo = await texto('.palco-tempo:not(.palco-onde)');
    await tecla('ArrowDown');
    await tecla('ArrowRight');
    confere((await marcado()) === 'mais' && (await texto('.palco-tempo:not(.palco-onde)')) === passo, 'as setas trocam de mascote, e não de passo', await marcado());
    await esperar(900);
    await nav.foto('mascote-escolher');
    await clicar('#btEscolherMascote');
    await ate(`(j, d) => !!d.querySelector('#nomeDoMascote')`, 'perguntar o nome');
    await escrever('#nomeDoMascote', '!!!');
    await clicar('#btGuardarNome');
    confere(await no(`(j, d) => !!d.querySelector('#nomeDoMascote[aria-invalid="true"]') && /pelo menos uma letra/.test(d.querySelector('.escolher').textContent)`), 'um nome sem letra não passa');
    await no(`(j, d) => [...d.querySelectorAll('.escolher-nomes button')].find((b) => b.textContent === 'Zeca').click()`);
    confere((await texto('#btGuardarNome')) === 'Ficar com Zeca', 'a sugestão entra no campo', await texto('#btGuardarNome'));
    await esperar(700);
    await nav.foto('mascote-nome');
    await clicar('#btGuardarNome');
    await ate(`(j, d) => !!d.querySelector('#btPedirExplicacao')`, 'seguir para a explicação');
    const guardado = await no(`(j) => { const p = JSON.parse(j.localStorage['gandr.preferencias']); return [p.mascote, p.mascoteNomes.mais]; }`);
    confere(guardado.join() === 'mais,Zeca', 'a escolha e o nome ficam guardados', guardado);
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'a explicação');
    confere((await texto('.explicar-nome')) === 'Zeca' && /ordem/.test(await no(`(j) => j.pedidos[0].sistema`)), 'quem responde é o escolhido, e o jeito dele vai no pedido', await no(`(j) => j.pedidos[0].sistema.slice(-400)`));
    await clicar('#btTrocarMascote');
    await ate(`(j, d) => d.querySelector('#btPularMascote')?.textContent === 'Cancelar'`, 'trocar depois');
    await clicar('#btPularMascote');
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'cancelar volta para a conversa');
  });

  await cenario('ouvir a explicação', async () => {
    await abrir({ pref: COM_IA });
    await no(`(j) => {
      j.vozes = []; j.lidas = [];
      const s = { getVoices: () => j.vozes, addEventListener: (n, f) => j.setTimeout(f, 50), speaking: false, cancel: () => { s.atual?.onend && j.clearTimeout(s.t); s.atual = null; }, speak: (u) => {
        if (!u.text.trim()) return;
        j.lidas.push(u.text); s.atual = u; u.onstart?.({});
        s.t = j.setTimeout(() => { u.onboundary?.({ name: 'word', charIndex: 12 }); s.t = j.setTimeout(() => u.onend?.({}), 500); }, 200);
      } };
      Object.defineProperty(j, 'speechSynthesis', { configurable: true, value: s });
      j.SpeechSynthesisUtterance = class { constructor(t) { this.text = t; } };
    }`);
    await clicar('#btExplicarCena');
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('[data-ouvir]')`, 'o botão Ouvir');
    confere((await no(`(j) => j.lidas.length`)) === 0, 'nada é lido sem pedir');
    await clicar('[data-ouvir]');
    await ate(`(j, d) => /Não achei uma voz em português/.test(d.querySelector('.explicar-aviso')?.textContent || '')`, 'sem voz, explicar o que falta');
    await esperar(300);
    await nav.foto('voz-falta');
    await no(`(j) => { j.vozes = [{ name: 'Luciana', lang: 'pt-BR' }]; }`);
    await clicar('[data-ouvir]');
    await ate(`(j, d) => d.querySelector('[data-ouvir]').textContent === 'Parar' && !d.querySelector('.explicar-aviso')`, 'ler, com o botão de parar');
    await esperar(330);
    await nav.foto('voz-lendo');
    await ate(`(j, d) => d.querySelector('[data-ouvir]').textContent === 'Ouvir'`, 'terminar de ler');
    confere((await no(`(j) => j.lidas.length`)) === 2, 'um parágrafo de cada vez', await no(`(j) => j.lidas`));
    await clicar('#btLerSempre');
    await esperar(100);
    await no(`(j, d) => d.querySelector('.explicar-sugestoes button').click()`);
    await ate(`(j) => j.lidas.length === 3`, 'com a voz ligada, a resposta nova já é lida');
    await avancar();
    confere(await no(`(j, d) => !d.querySelector('[data-ouvir][aria-pressed="true"]') && JSON.parse(j.localStorage['gandr.preferencias']).lerExplicacao`), 'mudar de passo para a leitura, e a escolha fica guardada');
  });

  await cenario('a resposta errada, os erros e o cancelar', async () => {
    await abrir({ pref: COM_IA, tema: 'escuro' });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => !!d.querySelector('#btPedirExplicacao')`, 'o painel abrir pelo botão');
    await modo('errada');
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.explicar-conferido')`, 'a resposta');
    confere(/A explicação cita .* que não aparecem na execução/.test(await texto('.explicar-conferido')) && (await no(`(j, d) => [...d.querySelectorAll('.duvida')].map((x) => x.textContent).join()`)) === '77,contador', 'aponta o que não existe na execução', [await texto('.explicar-conferido'), await no(`(j, d) => d.querySelector('.explicar-texto').innerHTML`)]);
    await nav.foto('explicar-escuro-conferido');
    const passar = async (m) => {
      await modo(m);
      await avancar();
      await ate(`(j, d) => !!d.querySelector('#btPedirExplicacao')`, 'outro passo');
      await clicar('#btPedirExplicacao');
    };
    await passar('limite');
    await ate(`(j, d) => /limite de uso da conta/i.test(d.querySelector('.explicar-falha')?.textContent || '')`, 'dizer que o limite acabou');
    confere(await no(`(j, d) => d.querySelector('.explicar-falha').getAttribute('role') === 'alert'`), 'o erro é anunciado');
    await modo('ok');
    await no(`(j, d) => d.querySelector('.explicar-falha button').click()`);
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'tentar de novo funcionar');
    await passar('cai');
    await ate(`(j, d) => /não foi enviada/.test(d.querySelector('.explicar-falha')?.textContent || '')`, 'dizer que não foi enviada');
    await passar('lento');
    await ate(`(j, d) => !!d.querySelector('.explicar-espera')`, 'esperar');
    await no(`(j, d) => d.querySelector('.explicar-espera button').click()`);
    await ate(`(j, d) => !d.querySelector('.explicar-fala') && !!d.querySelector('#btPedirExplicacao:not(:disabled)')`, 'cancelar voltar ao começo');
  });

  await cenario('sem IA, no navegador: explica o que dá e conecta sem fechar a cena', async () => {
    await abrir({ pref: {} });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => !!d.querySelector('.explicar-conectar')`, 'o convite para conectar');
    await clicar('#aba-marcos');
    await irAoMarco(2);
    await clicar('#aba-passo');
    await esperar(300);
    const t = await texto('.explicar-conteudo');
    confere(/Plano do ChatGPT/.test(t) && /Plano do Claude/.test(t) && /Esta página não recebe a sua senha/.test(t) && /apagada quando você recarrega/.test(t), 'mostra os planos, onde o login funciona e a chave', t);
    await ate(`(j, d) => !!d.querySelector('#btExplicarApp:not(:disabled)')`, 'o link do app ficar pronto');
    confere((await no(`(j, d) => [...d.querySelectorAll('.plano-app button')].map((b) => b.textContent).join()`)) === 'Conectar,Abrir este programa no app' && (await no(`(j, d) => d.querySelectorAll('.plano-app li svg').length`)) === 2, 'as duas marcas, Conectar e o caminho do app');
    confere(!(await tem('#btPedirExplicacao')) && (await tem('.explicar-frase')), 'o que o Gandr sabe continua ali');
    await nav.foto('explicar-navegador-sem-ia');
    // o clique que chamaria o app fica aqui: sem o Gandr instalado, este navegador trocaria a página por um erro
    await no(`(j, d) => d.addEventListener('click', (e) => { const a = e.target.closest?.('a[href^="gandr:"]'); if (a) { e.preventDefault(); j.linkDoApp = a.getAttribute('href'); } }, true)`);
    await clicar('#btExplicarApp');
    await ate(`(j, d) => /O app não abriu\?/.test(d.querySelector('.plano-app').textContent) && !!d.querySelector('#btExplicarAppPagina') && !!d.querySelector('#btExplicarAppProjeto')`, 'oferecer o app e o projeto para baixar');
    linkDoApp = await no(`(j) => j.linkDoApp`);
    const levado = await no(`async (j, d, l) => { const p = await j.GandrCompartilhar.projetoDoFragmento(l.split('?')[1]); return p.arquivos.map((a) => a.texto).join(); }`, linkDoApp);
    confere(/^gandr:\/\/abrir\?p=[dl][A-Za-z0-9_-]+&assistir=1$/.test(linkDoApp) && levado === PROGRAMA, 'o link leva o programa que está na tela', { link: linkDoApp.slice(0, 80), levado });
    await esperar(400);
    await nav.foto('explicar-navegador-app-chamado');
    await clicar('#btExplicarChave');
    await ate(`(j, d) => !!d.querySelector('#dialogoPreferencias #provedor-gemini')`, 'as Preferências abrirem');
    await esperar(500);
    confere(await no(`(j, d) => !!d.elementFromPoint(j.innerWidth / 2, j.innerHeight / 2).closest('#dialogoPreferencias') && !!d.querySelector('.palco')`), 'por cima da cena, que continua aberta');
    await clicar('#provedor-gemini');
    await ate(`(j, d) => !!d.querySelector('#prefIaChave')`, 'o campo da chave');
    await escrever('#prefIaChave', 'chave-inventada-para-teste');
    await clicar('#btIaGuardarChave');
    await ate(`(j, d) => !!d.querySelector('#prefIaChaveFinal')`, 'a chave guardada');
    await no(`(j, d) => [...d.querySelectorAll('#dialogoPreferencias button')].find((b) => b.textContent === 'Pronto').click()`);
    await ate(`(j, d) => !d.querySelector('#dialogoPreferencias') && !!d.querySelector('.escolher')`, 'perguntar quem vai explicar');
    await pularMascote();
    confere((await quantosPedidos()) === 0, 'conectar não envia nada');
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.janela-alerta')`, 'perguntar antes do primeiro envio');
    confere(await no(`(j, d) => !!d.elementFromPoint(j.innerWidth / 2, j.innerHeight / 2).closest('.janela-alerta') && /valores do passo/.test(d.querySelector('.janela-alerta').textContent)`), 'a pergunta aparece por cima e diz o que vai');
    await no(`(j, d) => [...d.querySelectorAll('.janela-alerta button')].pop().click()`);
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'a explicação');
    confere((await no(`(j) => j.pedidos[0].chave`)) === 'Bearer chave-inventada-para-teste', 'com a chave da aba');
    // sem internet, o pedido nem sai
    await no(`(j) => { Object.defineProperty(j.navigator, 'onLine', { configurable: true, get: () => false }); }`);
    await no(`(j, d) => d.querySelector('.explicar-sugestoes button').click()`);
    await ate(`(j, d) => /sem internet/.test(d.querySelector('.explicar-falha')?.textContent || '')`, 'dizer que está sem internet');
    confere((await quantosPedidos()) === 1, 'sem internet nada sai');
  });

  await cenario('sem IA, no app: a conta do plano', async () => {
    await abrir({ app: '#app', tema: 'claro' });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => !!d.querySelector('#btExplicarChatGpt') && /Não achei o Claude Code/.test(d.querySelector('.explicar-contas').textContent)`, 'as contas dos planos');
    await clicar('#aba-marcos');
    await irAoMarco(1);
    await clicar('#aba-passo');
    await esperar(300);
    await nav.foto('explicar-app-sem-ia');
    await clicar('#btExplicarChatGpt');
    await ate(`(j, d) => /Esperando o login/.test(d.querySelector('.explicar-contas').textContent)`, 'esperar a entrada');
    await no(`(j) => j.entrou()`);
    await pularMascote();
    confere(await tem('.palco'), 'a cena não fechou');
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.janela-alerta')`, 'perguntar antes do primeiro envio');
    await no(`(j, d) => [...d.querySelectorAll('.janela-alerta button')].pop().click()`);
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'a explicação pelo app');
    const p = await no(`(j) => j.pedidos[0]`);
    confere(p.tipo === 'passo' && p.provedor === 'chatgpt' && p.fatos.includes('Valores antes'), 'o app recebe os fatos', { ...p, codigo: '' });
  });

  await cenario('a conta do plano no navegador, pelo Gandr aberto no computador', async () => {
    await abrir({ pref: {} });
    await clicar('#btExplicarCena');
    await clicar('#btExplicarAppConectar');
    await ate(`(j, d) => /O Gandr não está aberto/.test(d.querySelector('.plano-app').textContent) && d.querySelector('#btExplicarAppConectar').textContent === 'Tentar de novo'`, 'dizer que o Gandr não está aberto');
    await esperar(400);
    await nav.foto('ponte-fechado');
    const g = await gandrDeMentira();
    try {
      await clicar('#btExplicarAppConectar');
      await ate(`(j, d) => d.querySelector('.plano-app-codigo output')?.textContent === '0482'`, 'mostrar o código');
      confere(!(await tem('.explicar-contas')) && !(await no(`(j) => j.localStorage['gandr.computador']`)), 'antes de permitir, nada da conta aparece');
      await esperar(300);
      await nav.foto('ponte-codigo');
      g.permitir();
      await ate(`(j, d) => /O login é feito na página da OpenAI/.test(d.querySelector('.explicar-contas')?.textContent || '') && /sem login/.test(d.querySelector('.explicar-contas').textContent)`, 'o estado de cada conta');
      await esperar(300);
      await nav.foto('ponte-contas');
      await clicar('#btExplicarChatGpt');
      await pularMascote();
      await clicar('#btPedirExplicacao');
      await ate(`(j, d) => !!d.querySelector('.janela-alerta')`, 'perguntar antes do primeiro envio');
      await no(`(j, d) => [...d.querySelectorAll('.janela-alerta button')].pop().click()`);
      await ate(`(j, d) => /O Gandr respondeu/.test(d.querySelector('.explicar-fala .explicar-texto')?.textContent || '')`, 'a explicação pela conta');
      confere(g.pedidos.length === 1 && g.pedidos[0].provedor === 'chatgpt' && (await quantosPedidos()) === 0, 'o pedido sai pelo Gandr, e a página não fala com a OpenAI', g.pedidos.length);
      confere(g.semChave === 0, 'cada chamada à conta leva a chave deste navegador', g.semChave);
      await no(`(j, d) => { j.antiga = true; j.location.reload(); }`);
      await ate(`(j, d) => !j.antiga && !!d.querySelector('#btAssistir:not([disabled])')`, 'o editor abrir de novo', 30000);
      const antes = g.perguntas;
      await no(`(j, d) => d.querySelector('#btAssistir').click()`);
      await ate(`(j, d) => d.querySelector('.palco.aberto') && d.querySelector('.palco-espera').hidden`, 'a cena abrir', 30000);
      await clicar('#btExplicarCena');
      await ate(`(j, d) => !!d.querySelector('#btPedirExplicacao')`, 'lembrar da ligação ao abrir de novo');
      confere(g.perguntas === antes, 'sem perguntar outra vez');
    } finally {
      await g.fechar();
    }
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => /O Gandr não está aberto/.test(d.querySelector('.explicar-falha')?.textContent || '')`, 'dizer que o Gandr fechou');
  });

  await cenario('sem IA, no telefone: leva o link para o computador', async () => {
    await abrir({ telefone: true, app: '#celular' });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => d.querySelector('#btExplicarApp')?.textContent === 'Copiar link para o computador'`, 'o botão de copiar o link');
    await esperar(500);
    await no(`(j, d) => d.querySelector('.explicar-chamada').scrollIntoView()`);
    confere(await no(`(j, d) => { const b = d.querySelector('#btExplicarApp').getBoundingClientRect(); return b.left >= 0 && b.right <= j.innerWidth && b.height >= 44; }`), 'o botão cabe e dá para tocar');
    await esperar(200);
    await nav.foto('explicar-celular-sem-ia');
  });

  await cenario('o link chega ao app: abre à parte e só roda quando a pessoa manda', async () => {
    await abrir({ app: '#app' });
    const outro = await no(`async (j) => j.GandrCompartilhar.fragmentoDoProjeto({ nome: 'Da aula', principal: 'principal.gandr', arquivos: [{ nome: 'principal.gandr', texto: 'var vindo = 7;\\nescreva(vindo);\\n' }] }, {})`);
    // chega com a cena de outro programa aberta
    await no(`(j, d, fragmento) => { j.iniciais = [{ tipo: 'link', fragmento, assistir: true }]; j.sistemaMandouAbrir(); }`, outro);
    await ate(`(j, d) => /Programa aberto pelo link/.test(d.querySelector('.janela-alerta')?.textContent || '')`, 'perguntar antes de rodar');
    await ate(`(j, d) => !d.querySelector('.palco') && /vindo = 7/.test(d.querySelector('.cm-content')?.textContent || '')`, 'a cena de antes fechar e o código do link aparecer');
    await esperar(600);
    confere(!(await tem('.palco')), 'nada roda sozinho');
    await nav.foto('app-programa-do-link');
    await no(`(j, d) => [...d.querySelectorAll('.janela-alerta button')].find((b) => b.textContent === 'Assistir').click()`);
    await ate(`(j, d) => d.querySelector('.palco.aberto') && d.querySelector('.palco-espera').hidden`, 'o Assistir abrir', 30000);
  });

  await cenario('na prova não existe', async () => {
    await abrir({ app: '#app-prova', pref: COM_IA });
    await tecla('e');
    await esperar(300);
    confere(!(await tem('#btExplicarCena')) && !(await tem('.explicar')) && (await tem('.palco-tocar')), 'nem botão, nem tecla, nem painel');
    await no(`(j, d, fragmento) => { j.iniciais = [{ tipo: 'link', fragmento, assistir: true }]; j.sistemaMandouAbrir(); }`, 'p=dq1YqS8wtyElVslIqKMrMS84syFGqBQA');
    await ate(`(j, d) => /Termine a prova/.test(d.body.textContent)`, 'dizer que na prova o link não abre');
    confere((await tem('.palco')) && !(await tem('.janela-alerta')), 'um link não tira o aluno da prova');
  });

  await cenario('o telefone', async () => {
    await abrir({ telefone: true, pref: COM_IA });
    const topo = await no(`(j, d) => { const xs = [...d.querySelectorAll('.palco-topo button')].filter((x) => x.offsetParent).map((x) => x.getBoundingClientRect()).sort((a, b) => a.left - b.left); return { cabe: xs[0].left >= 0 && xs.at(-1).right <= j.innerWidth, solto: xs.every((r, k) => !k || r.left >= xs[k - 1].right - 1), alvo: Math.min(...xs.map((r) => Math.min(r.width, r.height))) }; }`);
    confere(topo.cabe && topo.solto && topo.alvo >= 40, 'o botão cabe no alto', topo);
    await clicar('#btExplicarCena');
    await ate(`(j, d) => !!d.querySelector('.explicar.folha.aberto')`, 'a folha abrir');
    await esperar(500);
    await clicar('#aba-marcos');
    await irAoMarco(2);
    await nav.foto('explicar-telefone-marcos');
    await clicar('#aba-passo');
    const l = await lugar();
    confere(l.painel[1] + l.painel[3] === l.tela[1] && l.painel[1] >= l.tela[1] * 0.5 && l.cena[1] > l.tela[1] * 0.55, 'meia altura, com a cena à vista em cima', l);
    const antes = await texto('.explicar-onde span');
    await clicar('[aria-label="Próximo passo"]');
    await ate(`(j, d, a) => d.querySelector('.explicar-onde span').textContent !== a`, 'andar um passo pela folha', 8000, antes);
    for (let k = 0; k < 30 && !/Sim\./.test(await texto('.explicar-frase')); k++) await avancar();
    await clicar('#btPedirExplicacao');
    await ate(`(j, d) => !!d.querySelector('.explicar-fala .explicar-texto')`, 'a explicação no telefone');
    await esperar(500);
    await no(`(j, d) => { const c = d.querySelector('.explicar-conteudo'), t = d.querySelector('.explicar-fala'); c.scrollTop += t.getBoundingClientRect().top - c.getBoundingClientRect().top - 14; }`);
    await esperar(200);
    await nav.foto('explicar-telefone-resposta');
    const alvos = await no(`(j, d) => [...d.querySelectorAll('.explicar button, .explicar textarea')].filter((x) => x.offsetParent && !x.matches('.explicar-puxador, .explicar-solto')).map((x) => [x.textContent || x.getAttribute('aria-label') || x.id, x.getBoundingClientRect()]).filter(([, r]) => r.height < 40 || r.right > j.innerWidth + 1 || r.left < -1).map(([n, r]) => [n, Math.round(r.height)])`);
    confere(!alvos.length, 'alvos de dedo dentro da tela', alvos);
    await clicar('[data-recolher]');
    await ate(`(j, d) => !!d.querySelector('.explicar.folha.recolhido')`, 'recolher');
    await esperar(300);
    const r = await lugar();
    confere(r.painel[3] === 58 && r.cena[1] === r.tela[1] - 58, 'recolhida, sobra a alça, e os controles voltam', r);
    await nav.foto('explicar-telefone-recolhido');
    await clicar('.explicar-alca');
    await ate(`(j, d) => !!d.querySelector('.explicar.folha.aberto')`, 'a alça abrir de novo');
    // escolher o mascote no telefone
    await abrir({ telefone: true, pref: { ...COM_IA, mascote: '' } });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => !!d.querySelector('.escolher-grade')`, 'escolher no telefone');
    await esperar(700);
    const pes = await no(`(j, d) => [...d.querySelectorAll('.escolher button')].map((x) => x.getBoundingClientRect()).filter((r) => r.height < 40 || r.right > j.innerWidth + 1 || r.left < -1).length`);
    confere(!pes, 'na escolha, alvos de dedo dentro da tela', pes);
    await nav.foto('mascote-escolher-telefone');
    await clicar('#btEscolherMascote');
    await esperar(600);
    await nav.foto('mascote-nome-telefone');
    // sem IA, no telefone
    await abrir({ telefone: true, tema: 'escuro' });
    await clicar('#btExplicarCena');
    await ate(`(j, d) => !!d.querySelector('.explicar-conectar')`, 'o convite no telefone');
    await esperar(500);
    await no(`(j, d) => { const c = d.querySelector('.explicar-conteudo'), t = d.querySelector('.explicar-conversa'); c.scrollTop += t.getBoundingClientRect().top - c.getBoundingClientRect().top - 6; }`);
    await esperar(200);
    await nav.foto('explicar-telefone-sem-ia');
    // sem IA, no app
  });

  await cenario('telas do meio', async () => {
    for (const [w, h, onde] of [[1280, 740, 'lado'], [1000, 740, 'folha']]) {
      await nav.tamanho(w, h);
      await abrir({ pref: COM_IA });
      await clicar('#btExplicarCena');
      await ate(`(j, d) => !!d.querySelector('.explicar.aberto')`, 'o painel abrir');
      await esperar(500);
      const l = await lugar();
      const fora = await no(`(j, d) => { const p = d.querySelector('.palco').getBoundingClientRect(); return [...d.querySelectorAll('.palco-topo button, .palco-controles button')].filter((x) => x.offsetParent).map((x) => [x.textContent || x.getAttribute('aria-label'), x.getBoundingClientRect()]).filter(([, r]) => r.right > p.right + 1 || r.left < p.left - 1).map(([n]) => n); }`);
      confere(await tem(`.explicar.${onde}`) && l.cena[0] >= 850 && !fora.length, `${w} por ${h}: o painel em ${onde}, e os controles cabem no que sobra`, [l, fora]);
      await nav.foto(`meio-${w}`);
    }
    await nav.tamanho(1440, 900);
  });

  await cenario('fora do editor não aparece', async () => {
    onde = 'window';
    writeFileSync(LANDING, `<!doctype html><html lang="pt-BR"><meta charset="utf-8"><link rel="stylesheet" href="imersivo.css"><body><div id="cena" style="width:900px;height:560px;position:relative"></div></body></html>`);
    await nav.abrir('/teste-explicar-fora.html');
    await nav.rodar(`async (codigo) => { const { assistir } = await import('/imersivo.js'); await assistir(document.getElementById('cena'), codigo, {}); }`, PROGRAMA);
    await ate(`(j, d) => !!d.querySelector('.palco.aberto')`, 'a cena na página', 30000);
    confere(!(await tem('#btExplicarCena')) && !/Explicar/.test(await texto('.palco')), 'sem botão na landing');
    confere(!/iaRequisicao|explicar-/.test(readFileSync(join(dist, 'imersivo.js'), 'utf8')), 'o arquivo da landing não leva o painel');
  });
} finally {
  rmSync(PAGINA, { force: true });
  rmSync(LANDING, { force: true });
  await nav.fechar();
}
console.log(`${total - falhas} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
