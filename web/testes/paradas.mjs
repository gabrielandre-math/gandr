// Confere o aviso de parada do passo a passo: com F8 apertado várias vezes
// seguidas, fica na tela só um aviso, o da parada atual, em vez de empilhar.
// Monta o Toaster de verdade (sonner) num DOM simulado (jsdom).
//
//   node web/testes/paradas.mjs      (depois de sh web/montar.sh)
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

// ----- toda frase de parada passa pelo aviso de id fixo ------------------------------------------
const controle = readFileSync(join(web, 'ui', 'src', 'controle.ts'), 'utf8');
const soltas = controle.split('\n').filter((l) => /\baviso\(/.test(l) && /FRASES_DE_PARADA|frase\b/.test(l));
confere(soltas.length === 0, 'as frases de parada não usam o aviso comum, que empilha', soltas);
confere((controle.match(/avisoDeParada\(/g) || []).length >= 2, 'a procura (F8) e a reprodução usam o aviso de parada');

// ----- o Toaster mostra um aviso só ---------------------------------------------------------------
const entrada = `
  import { createElement } from 'react';
  import { createRoot } from 'react-dom/client';
  import { flushSync } from 'react-dom';
  import { Toaster, toast } from 'sonner';
  import { avisoDeParada } from './avisoDeParada';
  window.__montar = (pai) => {
    const raiz = createRoot(pai);
    flushSync(() => raiz.render(createElement(Toaster, { position: 'bottom-right' })));
  };
  window.__parada = (texto) => avisoDeParada(texto);
  window.__comum = (texto) => toast(texto);
`;
const pacote = await build({
  stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'ts' },
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  define: { 'process.env.NODE_ENV': '"production"' },
  logLevel: 'silent',
});
const dom = new JSDOM('<!doctype html><html><body><div id="raiz"></div></body></html>',
  { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
const w = dom.window;
w.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.eval(pacote.outputFiles[0].text);
w.__montar(w.document.getElementById('raiz'));
const esperar = (ms) => new Promise((r) => setTimeout(r, ms));
const naTela = () => [...w.document.querySelectorAll('[data-sonner-toast]')]
  .filter((t) => t.getAttribute('data-removed') !== 'true')
  .map((t) => t.textContent.trim());

await esperar(50);
const frases = ['Parou numa linha marcada.', 'Parou depois do pausar().', 'Parou numa linha marcada.', 'Nenhuma parada até o fim do programa.'];
for (const f of frases) {
  w.__parada(f);
  await esperar(30);
}
await esperar(100);
const paradas = naTela();
confere(paradas.length === 1, 'com F8 rápido fica um aviso de parada só', paradas);
confere(paradas[0] === frases[frases.length - 1], 'o aviso que fica é o da parada atual', paradas);

// O controle do teste: avisos comuns empilham, então a contagem acima mede algo.
w.__comum('um');
w.__comum('dois');
await esperar(100);
confere(naTela().length === 3, 'avisos comuns seguem empilhando (o teste vê a pilha)', naTela());

console.log(`${total - falhas} de ${total} conferências passaram`);
process.exit(falhas ? 1 : 0);
