// Confere a saída grande do editor: o buffer compacto (web/ui/src/terminal.ts),
// a saída em fluxo do núcleo (pedaços durante a execução, sem a saída inteira
// na resposta) e o terminal virtualizado, que só desenha as linhas visíveis.
//
//   node web/testes/terminal.mjs      (depois de sh web/montar.sh)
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
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)).slice(0, 600));
  }
}

// ----- o buffer ---------------------------------------------------------------------------------
const modulo = await build({
  entryPoints: [join(web, 'ui', 'src', 'terminal.ts')],
  bundle: true,
  format: 'esm',
  write: false,
  logLevel: 'silent',
});
const { BufferSaida, geometria, LINHAS_DA_FIGURA } = await import('data:text/javascript;base64,' + Buffer.from(modulo.outputFiles[0].text).toString('base64'));

{
  const b = new BufferSaida();
  confere(b.vazio && b.linhas === 0, 'começa vazio');
  b.escrever('olá');
  confere(b.linhas === 1 && b.linha(0) === 'olá', 'linha sem \\n no fim conta', [b.linhas, b.linha(0)]);
  b.escrever(' mundo\nsegunda\n');
  confere(b.linhas === 2, 'o \\n do fim não abre linha nova', b.linhas);
  confere(b.linha(0) === 'olá mundo' && b.linha(1) === 'segunda', 'linhas montadas de pedaços', [b.linha(0), b.linha(1)]);
  b.eco('Ana');
  confere(b.linhas === 3 && b.ehEco(2) && b.linha(2) === 'Ana', 'eco do leia numa linha própria e marcada', [b.linhas, b.linha(2)]);
  b.escrever('fim sem quebra');
  b.eco('x');
  confere(b.linha(3) === 'fim sem quebra' && b.linha(4) === 'x' && b.ehEco(4) && !b.ehEco(3), 'eco depois de texto sem \\n começa outra linha', [b.linha(3), b.linha(4)]);
  b.figura({ tipo: 'figura', formato: 'svg', conteudo: '<svg/>' });
  confere(b.figuraEm(5)?.formato === 'svg', 'figura guardada na sua primeira linha');
  confere(b.linhas === 5 + LINHAS_DA_FIGURA, 'a figura ocupa linhas fixas', b.linhas);
  confere(b.dentroDeFigura(6) && !b.dentroDeFigura(5) && !b.dentroDeFigura(4), 'linhas cobertas pela figura');
  confere(b.maiorLinha === 'fim sem quebra'.length, 'guarda a linha mais comprida', b.maiorLinha);
  const v = b.versao;
  b.limpar();
  confere(b.vazio && b.linhas === 0 && b.versao > v && !b.figuraEm(5) && !b.ehEco(2), 'limpar zera tudo e muda a versão');
}

{
  // pedaços no formato do núcleo: 0 texto, 1 eco, 2 figura em JSON
  const b = new BufferSaida();
  b.pedaco(0, 'Nome: ');
  b.pedaco(1, 'Bia');
  b.pedaco(0, 'Oi, Bia\n');
  b.pedaco(2, JSON.stringify({ formato: 'texto', conteudo: 'x', texto: 'x' }));
  confere(b.linha(0) === 'Nome: ' && b.linha(1) === 'Bia' && b.ehEco(1) && b.linha(2) === 'Oi, Bia' && b.figuraEm(3)?.formato === 'texto', 'pedaços do núcleo na ordem', [0, 1, 2].map((i) => b.linha(i)));
  // trechos no formato antigo
  const t = new BufferSaida();
  t.trechos([{ tipo: 'saida', texto: 'a\n' }, { tipo: 'entrada', texto: 'b' }, { tipo: 'saida', texto: 'c' }]);
  confere(t.texto() === 'a\nb\nc' && t.ehEco(1), 'trechos antigos', t.texto());
}

{
  // muitos dados: blocos, índice e busca que cruza a divisa entre blocos
  const b = new BufferSaida();
  const t0 = performance.now();
  const lote = [];
  for (let i = 1; i <= 1_000_000; i++) {
    lote.push(i);
    if (lote.length === 20000) {
      b.escrever(lote.join('\n') + '\n');
      lote.length = 0;
    }
  }
  const ms = performance.now() - t0;
  confere(b.linhas === 1_000_000, 'um milhão de linhas', b.linhas);
  confere(b.linha(0) === '1' && b.linha(499_999) === '500000' && b.linha(999_999) === '1000000', 'acesso direto a qualquer linha');
  confere(b.partes().length > 1, 'o texto fica em vários blocos', b.partes().length);
  confere(b.partes().join('').length === b.tamanho, 'as partes somam o tamanho');
  confere(ms < 4000, `guardar um milhão de linhas é rápido (${Math.round(ms)} ms)`);
  const t1 = performance.now();
  confere(b.procurar('777777', 0) === 777_776, 'procura para frente', b.procurar('777777', 0));
  confere(performance.now() - t1 < 3000, 'a busca num milhão de linhas é rápida');
  confere(b.procurar('777777', 777_777) === 777_776, 'a busca dá a volta');
  confere(b.procurar('12345', 200_000, true) === 123_458, 'procura para trás', b.procurar('12345', 200_000, true));
  confere(b.procurar('nada disso', 0) === -1, 'sem resultado devolve -1');
  // texto que cruza dois blocos
  const c = new BufferSaida();
  c.escrever('x'.repeat((1 << 20) - 3) + 'AGU');
  c.escrever('LHA\nresto\n');
  confere(c.partes().length === 2, 'dois blocos', c.partes().length);
  confere(c.procurar('agulha', 0) === 0, 'acha o que cruza a divisa dos blocos, sem diferença de maiúsculas');
  confere(c.procurar('agulha', 0, false, true) === -1, 'com maiúsculas exatas não acha');
  confere(c.linha(0).endsWith('AGULHA') && c.linha(1) === 'resto', 'linha que cruza blocos sai inteira');
}

{
  const g = geometria(100, 20, 400);
  confere(g.altura === 2000 && g.escala === 1 && g.linhaDoTopo(200) === 10 && g.rolagemDaLinha(10) === 200, 'saída pequena: rolagem direta');
  const G = geometria(10_000_000, 20, 400);
  confere(G.altura === 8_000_000 && G.escala > 1, 'saída enorme: barra proporcional', [G.altura, G.escala]);
  const fim = G.linhaDoTopo(G.altura - 400);
  confere(Math.abs(fim - (10_000_000 - 20)) < 1e-6, 'o fim da barra mostra as últimas linhas', fim);
  confere(Math.abs(G.linhaDoTopo(G.rolagemDaLinha(1234567)) - 1234567) < 1e-6, 'linha e rolagem vão e voltam');
}

// ----- a saída em fluxo do núcleo (gandr.wasm) ----------------------------------------------------
const { criarGandr } = require(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm'))));
const projeto = (codigo) => JSON.stringify({ principal: 'p.gandr', arquivos: { 'p.gandr': codigo } });

{
  const b = new BufferSaida();
  let pedacos = 0;
  const t0 = performance.now();
  const r = gandr.executarInterativo(projeto('var v = [];\npara i de 1 ate 1000000 {\n  v.adicionar(i);\n}\npara cada x em v {\n  escreva(x);\n}\nescreva("fim");\n'), '', Number.MAX_SAFE_INTEGER, {
    transmitir: true,
    aoPedaco: (tipo, bytes) => {
      pedacos++;
      b.pedaco(tipo, new TextDecoder().decode(bytes));
    },
  });
  const ms = Math.round(performance.now() - t0);
  confere(r.compilou && !r.erro, 'o programa de um milhão de linhas roda sem erro', r.erro);
  confere(r.transmitido === true && r.saida === '' && !(r.trechos || []).length, 'a resposta não carrega a saída de novo', [r.transmitido, (r.saida || '').length]);
  confere(b.linhas === 1_000_001 && b.linha(0) === '1' && b.linha(999_999) === '1000000' && b.linha(1_000_000) === 'fim', 'a saída chegou inteira pelos pedaços', [b.linhas, b.linha(1_000_000)]);
  confere(pedacos > 10 && pedacos < 2000, `a saída veio em lotes (${pedacos})`);
  console.log(`  um milhão de linhas no gandr.wasm: ${ms} ms, ${pedacos} lotes, ${(b.tamanho / 1e6).toFixed(1)} MB`);
}

{
  // leia respondido: o eco vem do núcleo, na ordem
  const b = new BufferSaida();
  const r = gandr.executarInterativo(projeto('escreva("Nome: ");\nvar n = leia();\nescreva("Oi, " + n);\n'), '', 0, {
    respostas: ['Ana'],
    pedirLinha: () => undefined,
    transmitir: true,
    aoPedaco: (tipo, bytes) => b.pedaco(tipo, new TextDecoder().decode(bytes)),
  });
  confere(!r.erro && b.texto() === 'Nome: \nAna\nOi, Ana\n' && b.ehEco(1), 'eco do leia entre as linhas', b.texto());
  // sem transmitir, tudo como antes
  const s = gandr.executarInterativo(projeto('escreva(1);\nescreva(2);\n'), '', 0, {});
  confere(s.saida === '1\n2\n' && !s.transmitido, 'sem transmitir a resposta traz a saída', s);
}

// ----- o terminal só desenha o que aparece ------------------------------------------------------
{
  const entrada = `
    import { createElement } from 'react';
    import * as Tooltip from '@radix-ui/react-tooltip';
    import { createRoot } from 'react-dom/client';
    import { flushSync } from 'react-dom';
    import { Saida } from './paineis/Saida';
    import { saidaDoPrograma } from './controle';
    import { definir } from './estado';
    window.__teste = { Tooltip, createElement, createRoot, flushSync, Saida, saidaDoPrograma, definir };
  `;
  const pacote = await build({
    stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'tsx' },
    bundle: true,
    format: 'iife',
    write: false,
    jsx: 'automatic',
    absWorkingDir: join(web, 'ui'),
    loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
  });
  const vc = new VirtualConsole();
  const errosDoDom = [];
  vc.on('error', (...a) => errosDoDom.push(a.map(String).join(' ')));
  vc.on('jsdomError', (e) => {
    if (!/Not implemented/.test(e.message)) errosDoDom.push(e.message);
  });
  const dom = new JSDOM('<!doctype html><div id="raiz" style="height:400px"></div>', { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: vc });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.Element.prototype.scrollIntoView = nada;
  w.fetch = async () => new w.Response('', { status: 404 });
  w.TextDecoder = TextDecoder;
  w.TextEncoder = TextEncoder;
  w.Worker = class {
    constructor() {
      throw new Error('sem trabalhador no teste');
    }
  };
  Object.defineProperty(w.HTMLElement.prototype, 'clientHeight', { get: () => 440 });
  Object.defineProperty(w.HTMLElement.prototype, 'clientWidth', { get: () => 800 });
  for (const f of ['projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) w.eval(readFileSync(join(web, f), 'utf8'));
  w.eval(pacote.outputFiles[0].text);
  const { Tooltip, createElement, createRoot, flushSync, Saida, saidaDoPrograma, definir } = w.__teste;
  const raiz = createRoot(w.document.getElementById('raiz'));
  flushSync(() => raiz.render(createElement(Tooltip.Provider, null, createElement(Saida))));
  confere(w.document.body.textContent.includes('Nenhuma saída ainda'), 'sem saída mostra o aviso de vazio');
  const linhas = [];
  for (let i = 1; i <= 200_000; i++) linhas.push(`linha ${i}`);
  saidaDoPrograma.escrever(linhas.join('\n') + '\n');
  flushSync(() => definir({ saidaVersao: saidaDoPrograma.versao, execucaoId: 1 }));
  await new Promise((r) => setTimeout(r, 50));
  const desenhadas = w.document.querySelectorAll('.terminal-linha').length;
  confere(desenhadas > 5 && desenhadas < 60, `200 mil linhas, só ${desenhadas} desenhadas`, desenhadas);
  const texto = w.document.getElementById('saida')?.textContent || '';
  confere(texto.includes('linha 200000') && !texto.includes('linha 1linha 2'), 'segue o fim da saída', texto.slice(-200));
  confere(w.document.body.textContent.includes('200.000 linhas'), 'a barra conta as linhas');
  confere(!!w.document.getElementById('btSalvarSaida') && !w.document.getElementById('btSalvarSaida').disabled, 'botão de salvar a saída');
  confere(!!w.document.getElementById('btBuscarSaida'), 'botão de procurar na saída');
  confere(!errosDoDom.length, 'o terminal desenha sem erros', errosDoDom);
  raiz.unmount();
}

console.log(`${total - falhas}/${total} verificações do terminal passaram`);
process.exit(falhas ? 1 : 0);
