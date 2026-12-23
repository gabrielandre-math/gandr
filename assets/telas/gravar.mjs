// Grava a animação do topo do README: abre o editor de verdade no Chrome, digita,
// executa e fotografa cada passo. O montar.py junta as fotos num arquivo só.
//
//   sh web/montar.sh
//   node assets/telas/gravar.mjs claro /tmp/quadros-claro
//   python3 assets/telas/montar.py /tmp/quadros-claro assets/telas/editor-claro.webp
//
// Usa o Chrome instalado (ou o da variável CHROME) e o Node 22, sem outros pacotes.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const raiz = join(dirname(fileURLToPath(import.meta.url)), '../..');
const dist = join(raiz, 'web/dist');
const { fragmentoDoProjeto } = createRequire(import.meta.url)(join(raiz, 'web/compartilhar.js'));
const [tema = 'claro', saida = join(tmpdir(), `quadros-${tema}`)] = process.argv.slice(2);
const LARGURA = 1180;
const ALTURA = 720;
const ESCALA = 1.25;
const POR_LETRA = 30; // ms de cada letra na animação

// ===== os programas das cenas ================================================

const ALGORITMO = `funcao maior(v: inteiro[]): inteiro {
    var topo = v[0];
    para x em v {
        se x > topo { topo = x; }
    }
    retorna topo;
}

var notas = [7, 4, 9, 10, 6];
escreva("Maior nota:", maior(notas));`;

const CLASSES = [
  `classe abstrata Conta {
    titular: texto = "";
    saldo: real = 0.0;
    abstrato rendimento(): real;
}`,
  `

classe Poupanca herda Conta {
    rendimento(): real { retorna isto.saldo * 0.005; }
}`,
  `

classe Corrente herda Conta {
    rendimento(): real { retorna 0.0; }
}`,
];

const ORDENACAO = `#nivel algoritmos2

funcao ordenarNotas(v: inteiro[]) {
    para i de 1 ate tamanho(v) - 1 {
        var chave = v[i];
        var j = i - 1;
        enquanto j >= 0 e v[j] > chave {
            v[j + 1] = v[j];
            j -= 1;
        }
        v[j + 1] = chave;
    }
}

var notas = [7, 9, 4, 10, 6];
ordenarNotas(notas);
escreva("Em ordem:", notas);
`;

const ARVORE = `#nivel estruturas
importar { ArvoreBinariaDeBusca } de estruturas;

var arvore = novo ArvoreBinariaDeBusca<inteiro>();
para x em [50, 30, 70, 20, 40, 60, 80, 65] {
    arvore.inserir(x);
}

escreva("Em ordem:", arvore.emOrdem());
desenhar(arvore);
`;

// ===== servidor e navegador ==================================================

const TIPOS = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json', '.png': 'image/png', '.woff2': 'font/woff2' };
const servidor = createServer((req, res) => {
  const caminho = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(/^(\.\.[/\\])+/, '');
  const arquivo = join(dist, caminho.endsWith('/') ? `${caminho}index.html` : caminho);
  if (!existsSync(arquivo)) return res.writeHead(404).end();
  res.writeHead(200, { 'content-type': TIPOS[extname(arquivo)] || 'application/octet-stream' }).end(readFileSync(arquivo));
});
await new Promise((ok) => servidor.listen(0, '127.0.0.1', ok));
const site = `http://127.0.0.1:${servidor.address().port}/`;

const chrome = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/usr/bin/chromium'].find((c) => c && existsSync(c));
if (!chrome) throw new Error('não achei o Chrome; diga onde ele está na variável CHROME');
const perfil = mkdtempSync(join(tmpdir(), 'gandr-gravar-'));
const navegador = spawn(chrome, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${perfil}`, '--no-first-run', '--hide-scrollbars', '--force-color-profile=srgb', '--lang=pt-BR', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
const endereco = await new Promise((ok, erro) => {
  let texto = '';
  navegador.stderr.on('data', (d) => {
    texto += d;
    const m = /DevTools listening on (ws:\S+)/.exec(texto);
    if (m) ok(m[1]);
  });
  navegador.on('exit', () => erro(new Error(`o Chrome fechou: ${texto}`)));
});
const porta = new URL(endereco).port;
const [aba] = (await (await fetch(`http://127.0.0.1:${porta}/json`)).json()).filter((t) => t.type === 'page');
const ws = new WebSocket(aba.webSocketDebuggerUrl);
await new Promise((ok) => ws.addEventListener('open', ok));
let numero = 0;
const espera = new Map();
ws.addEventListener('message', (m) => {
  const r = JSON.parse(m.data);
  if (!r.id) return;
  const { ok, erro } = espera.get(r.id);
  espera.delete(r.id);
  if (r.error) erro(new Error(r.error.message));
  else ok(r.result);
});
const cdp = (method, params = {}) => new Promise((ok, erro) => {
  espera.set(++numero, { ok, erro });
  ws.send(JSON.stringify({ id: numero, method, params }));
});
const pausa = (ms) => new Promise((ok) => setTimeout(ok, ms));
async function avaliar(expressao) {
  const r = await cdp('Runtime.evaluate', { expression: expressao, returnByValue: true, awaitPromise: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
}
async function ate(expressao, oque) {
  for (let i = 0; i < 200; i++) {
    if (await avaliar(expressao)) return;
    await pausa(100);
  }
  throw new Error(`esperei demais: ${oque || expressao}`);
}

// ===== câmera ================================================================

rmSync(saida, { recursive: true, force: true });
mkdirSync(saida, { recursive: true });
const quadros = [];
let ultima = '';
async function foto(ms) {
  const { data } = await cdp('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true });
  if (data === ultima) quadros.at(-1).ms += ms;
  else {
    const arquivo = `${String(quadros.length).padStart(4, '0')}.png`;
    writeFileSync(join(saida, arquivo), Buffer.from(data, 'base64'));
    quadros.push({ arquivo, ms });
    ultima = data;
  }
}
/** Filma o que se mexe sozinho: cada quadro dura o tempo que a foto levou. */
async function filmar(ms) {
  const fim = performance.now() + ms;
  while (performance.now() < fim) {
    const antes = performance.now();
    await foto(0);
    await pausa(Math.max(0, 70 - (performance.now() - antes)));
    quadros.at(-1).ms += Math.round(performance.now() - antes);
  }
}

// ===== mãos ==================================================================

async function tecla(key, code, vk, texto) {
  await cdp('Input.dispatchKeyEvent', { type: 'keyDown', key, code, windowsVirtualKeyCode: vk, text: texto });
  await cdp('Input.dispatchKeyEvent', { type: 'keyUp', key, code, windowsVirtualKeyCode: vk });
}
const enter = () => tecla('Enter', 'Enter', 13, '\r');
const fim = () => tecla('End', 'End', 35);
const baixo = () => tecla('ArrowDown', 'ArrowDown', 40);

/** Digita como quem usa o editor: ele mesmo recua as linhas e fecha as chaves. */
async function digitar(texto) {
  const linhas = texto.split('\n');
  for (let i = 0; i < linhas.length; i++) {
    const linha = linhas[i].trim();
    if (i > 0) {
      if (linha === '}') {
        // a chave já está na linha de baixo
        await baixo();
        await fim();
        await foto(POR_LETRA * 2);
        continue;
      }
      await enter();
      await foto(POR_LETRA * 2);
    }
    for (const c of linha) {
      await cdp('Input.dispatchKeyEvent', { type: 'keyDown', key: c, text: c });
      await cdp('Input.dispatchKeyEvent', { type: 'keyUp', key: c });
      await foto(POR_LETRA);
    }
  }
}
async function clicar(seletor) {
  await ate(`(() => { const e = document.querySelector(${JSON.stringify(seletor)}); return !!e && !e.disabled; })()`, seletor);
  const { x, y } = await avaliar(`(() => { const r = document.querySelector(${JSON.stringify(seletor)}).getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  await cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
  await cdp('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: 1 });
  await cdp('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
}
const tirarMouse = () => cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x: LARGURA / 2, y: ALTURA - 4 });
/** A lista de sugestões espera 60 ms parados: nesta velocidade ela não abre, mas cada foto demora mais que isso. */
const sugestoes = (ver) => avaliar(`document.documentElement.classList.toggle('sem-sugestoes', ${!ver})`);
let visita = 0;
async function abrir(nome, arquivo, texto, abaInicial) {
  const f = await fragmentoDoProjeto({ nome, principal: arquivo, arquivos: [{ nome: arquivo, texto }] });
  await cdp('Page.navigate', { url: `${site}?cena=${++visita}#${f}&aba=${abaInicial}` });
  await pausa(500);
  await ate(`/sem erros|erro|aviso/.test(document.querySelector('.rodape, footer')?.textContent || '')`, 'o editor carregar');
  await avaliar('document.fonts.ready.then(() => true)');
  // o aviso "Projeto do link aberto" sai sozinho; a gravação espera
  await ate(`!document.querySelector('[data-sonner-toast]')`, 'o aviso do link sair');
  await avaliar(`document.head.insertAdjacentHTML('beforeend', '<style>.sem-sugestoes .cm-tooltip-autocomplete { visibility: hidden }</style>')`);
  await sugestoes(false);
  await clicar('.cm-content');
  await cdp('Input.dispatchKeyEvent', { type: 'keyDown', key: 'End', code: 'End', windowsVirtualKeyCode: 35, modifiers: 2 });
  await cdp('Input.dispatchKeyEvent', { type: 'keyUp', key: 'End', code: 'End', windowsVirtualKeyCode: 35, modifiers: 2 });
  await tirarMouse();
  await pausa(300);
}
/** Espera, sem filmar, o editor conferir o que foi digitado: o texto tem de ser o do roteiro. */
async function conferir(esperado) {
  await ate(`/sem erros/.test(document.querySelector('footer.rodape').textContent) && !document.querySelector('.cm-tooltip')`, 'o editor ficar sem erros').catch(() => {});
  const tela = await avaliar(`[...document.querySelectorAll('.cm-line')].map((l) => l.textContent).join('\\n')`);
  const limpo = (t) => t.replace(/\s+/g, ' ').trim();
  if (limpo(tela) !== limpo(esperado)) throw new Error(`o editor ficou com outro texto:\n${tela}`);
}

// ===== cenas =================================================================

try {
  await cdp('Page.enable');
  await cdp('Emulation.setDeviceMetricsOverride', { width: LARGURA, height: ALTURA, deviceScaleFactor: ESCALA, mobile: false });
  const preferencias = { guiaVisto: true, mostrarEntrada: false, tamanhoFonte: 15, dicasNoCodigo: false, animarDigitacao: false, ligaduras: false };
  await cdp('Page.addScriptToEvaluateOnNewDocument', {
    source: `if (location.port === '${new URL(site).port}' && !localStorage.getItem('gandr.preferencias')) { localStorage.setItem('gandr.tema', '${tema}'); localStorage.setItem('gandr.preferencias', ${JSON.stringify(JSON.stringify(preferencias))}); }`,
  });

  // 1. algoritmo: digitar e executar
  await abrir('Notas', 'notas.gandr', '#nivel algoritmos2\n\n', 'Saida');
  await foto(500);
  // a lista de sugestões aparece uma vez, com tempo de ler, e completa o nome
  await digitar(ALGORITMO.slice(0, -'tas));'.length));
  await sugestoes(true);
  await filmar(700);
  await enter();
  await sugestoes(false);
  await foto(150);
  await digitar('));');
  await conferir(`#nivel algoritmos2\n\n${ALGORITMO}`);
  await foto(400);
  await clicar('#btExecutar');
  await tirarMouse();
  await filmar(400);
  await foto(1000);

  // 2. passo a passo: a memória e o fluxograma
  await clicar('#btPasso');
  await tirarMouse();
  await ate(`!!document.querySelector('[id$="Avancar"]')`, 'o passo a passo');
  await filmar(500);
  for (let i = 0; i < 5; i++) {
    await clicar('[id$="Avancar"]');
    await filmar(330);
  }
  await foto(300);
  await clicar('#abaFluxo');
  await tirarMouse();
  await filmar(700);
  for (let i = 0; i < 6; i++) {
    await clicar('[id$="Avancar"]');
    await filmar(330);
  }
  await foto(700);

  // 3. orientação a objetos: o diagrama de classes sai do código
  await abrir('Banco', 'banco.gandr', '#nivel poo\n\n', 'Diagramas');
  await foto(400);
  for (const [i, parte] of CLASSES.entries()) {
    await digitar(parte);
    await conferir(`#nivel poo\n\n${CLASSES.slice(0, i + 1).join('')}`);
    await foto(200);
    await clicar('#btGerarUml');
    await tirarMouse();
    await filmar(150);
    await clicar('#painelDiagramas [aria-label="Caber no painel"]');
    await tirarMouse();
    await filmar(450);
    await foto(i === CLASSES.length - 1 ? 1500 : 150);
    await avaliar(`document.querySelector('.cm-content').focus()`);
  }

  // 4. Big O medido
  await abrir('Ordenação', 'ordenar.gandr', ORDENACAO, 'Complexidade');
  await foto(400);
  await clicar('#btMedirBigO');
  await tirarMouse();
  await ate(`!!document.querySelector('[aria-label^="Operações por tamanho"]')`, 'o gráfico');
  const grafico = `document.querySelector('[aria-label^="Operações por tamanho"]').scrollIntoView({ block: 'end' })`;
  for (let i = 0; i < 6; i++) {
    // o texto de cima cresce durante a medida; o gráfico fica à vista
    await avaliar(grafico);
    await filmar(330);
  }
  await ate(`!!document.querySelector('#btMedirBigO:not(:disabled)') && !document.querySelector('#btParar')`, 'a medida acabar');
  await avaliar(grafico);
  await filmar(900);
  await foto(1500);

  // 5. estrutura de dados desenhada
  await abrir('Árvore', 'arvore.gandr', ARVORE, 'Saida');
  await foto(500);
  await clicar('#btExecutar');
  await tirarMouse();
  await filmar(500);
  await foto(1900);
} catch (e) {
  const { data } = await cdp('Page.captureScreenshot', { format: 'png' });
  writeFileSync(join(saida, 'erro.png'), Buffer.from(data, 'base64'));
  console.error(e);
  process.exitCode = 1;
} finally {
  writeFileSync(join(saida, 'quadros.json'), JSON.stringify(quadros));
  console.log(`${quadros.length} quadros, ${(quadros.reduce((t, q) => t + q.ms, 0) / 1000).toFixed(1)} s em ${saida}`);
  ws.close();
  navegador.kill();
  servidor.close();
}
