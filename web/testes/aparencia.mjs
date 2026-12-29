// Confere a aparência do editor (famílias de cores, fontes, ligaduras, modo compacto, barra só com ícones),
// a logo animada, a abertura da primeira visita e o guia de primeiros passos.
//
//   node web/testes/aparencia.mjs      (depois de sh web/montar.sh)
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

// ----- CSS -----------------------------------------------------------------------------------
const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8').replace(/\s+/g, ' ');
const bloco = (seletor) => {
  const i = css.indexOf(seletor + '{') >= 0 ? css.indexOf(seletor + '{') : css.indexOf(seletor + ' {');
  if (i < 0) return '';
  return css.slice(i, css.indexOf('}', i));
};
const FAMILIAS = ['grafite', 'areia', 'oceano', 'ameixa'];
for (const f of FAMILIAS) {
  const claro = bloco(`[data-familia=${f}]`) || bloco(`[data-familia='${f}']`) || bloco(`[data-familia="${f}"]`);
  const escuro = bloco(`[data-familia=${f}][data-tema=escuro]`) || bloco(`[data-familia='${f}'][data-tema='escuro']`) || bloco(`[data-familia="${f}"][data-tema="escuro"]`);
  for (const [nome, b] of [['clara', claro], ['escura', escuro]]) {
    const chaves = ['--fundo', '--superficie', '--texto', '--verde', '--verde-forte', '--borda'];
    confere(chaves.every((k) => b.includes(k + ':')), `a família ${f} tem a versão ${nome} com fundo, superfície, texto, borda e destaque`, b.slice(0, 160));
  }
}
confere(/\.logo \.ponto ?\{ ?color: ?var\(--marca\)/.test(css), 'o ponto do logo fica no verde da marca em qualquer família');
confere(/\[data-densidade=['"]?compacta['"]?\] \.topo ?\{/.test(css) && /\[data-densidade=['"]?compacta['"]?\] \.bt ?\{/.test(css), 'o modo compacto diminui a barra de cima e os botões');
confere(/\[data-barra=['"]?icones['"]?\] \.topo \.bt-texto ?\{ ?display: ?none/.test(css), 'a barra só com ícones esconde o texto dos botões de cima');
confere(/font-variant-ligatures: ?var\(--ligaduras/.test(css), 'as ligaduras do código seguem a preferência');
{
  const hover = (css.match(/\.topo \.logo:hover \.ponto ?\{([^}]*)\}/) || [])[1] || '';
  confere(/transform: ?translateX?\(1\.5px\)/.test(hover) && !/animation/.test(hover), 'ao passar o mouse o ponto só se afasta 1,5px, sem animação que se repete');
  const trans = (css.match(/\.logo \.ponto ?\{[^}]*transition: ?(transform[^;}]*)/) || [])[1] || '';
  const ms = [...trans.matchAll(/(\d*\.?\d+)(ms|s)\b/g)].map((m) => (m[2] === 's' ? +m[1] * 1000 : +m[1])).filter((v) => v >= 1 && v < 5000);
  confere(ms.length > 0 && ms.every((v) => v >= 150 && v <= 300), 'a transição do ponto dura entre 150 e 300 ms');
  confere(!/ponto-pula|logo-letra/.test(css), 'o logo não tem mais letras pulando nem ponto quicando');
}
confere(/prefers-reduced-motion: ?reduce\) ?\{[^@]*\.topo \.logo:hover \.ponto/.test(css), 'com movimento reduzido o logo fica parado');
confere(/\.abertura \.topo/.test(css) && /\.abertura-curta \.app/.test(css), 'a abertura tem a versão normal e a curta');
const corDaSombra = /\.guia-foco ?\{[^}]*0 0 0 200vmax/.test(css);
confere(corDaSombra, 'o guia escurece o resto da tela em volta do alvo');
const html = readFileSync(join(web, 'dist', 'index.html'), 'utf8');
confere(/dataset\.familia/.test(html) && /classList\.add\(curta \? 'abertura-curta' : 'abertura'\)/.test(html), 'o index.html aplica a família e a abertura antes do primeiro desenho');

// ----- comportamento ----------------------------------------------------------------------------
const pacote = await build({
  stdin: {
    contents: `
      import { createElement } from 'react';
      import { createRoot } from 'react-dom/client';
      import { flushSync } from 'react-dom';
      import * as c from './controle';
      import { useEstado } from './estado';
      import { Guia, PASSOS } from './componentes/Guia';
      import { Logo } from './componentes/Topo';
      window.__c = c;
      window.__estado = useEstado;
      window.__passos = PASSOS;
      window.__montar = (el) => { const r = createRoot(el); flushSync(() => r.render(createElement('div', null, createElement(Logo), createElement(Guia)))); return r; };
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

function janela({ comTransicao } = {}) {
  const dom = new JSDOM(
    '<!doctype html><html data-tema="claro"><body><button id="btExecutar">Executar</button><button id="btPasso">Passo</button><div class="codigo"><div class="cm-editor"></div></div><button id="abaDiagramas">Diagramas</button><button class="gatilho-paleta">Comandos</button><div id="raiz"></div></body></html>',
    { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/', virtualConsole: (() => { const v = new (requireUi('jsdom').VirtualConsole)(); v.on('error', (...a) => console.log('ERRO', ...a)); v.on('jsdomError', (e) => { if (!/Not implemented/.test(e.message)) console.log('JSDOM', e.message); }); return v; })() },
  );
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
  w.Element.prototype.getBoundingClientRect = function () { return { top: 20, left: 40, right: 140, bottom: 52, width: 100, height: 32 }; };
  const registro = { transicoes: 0, familiaDentro: null };
  if (comTransicao) {
    w.document.startViewTransition = (mudar) => {
      registro.transicoes++;
      mudar();
      registro.familiaDentro = w.document.documentElement.dataset.familia;
      return { ready: Promise.resolve(), finished: Promise.resolve() };
    };
  }
  if (comTransicao) w.Element.prototype.animate = function () { return { finished: Promise.resolve(), cancel() {}, stop() {} }; };
  for (const f of ['chamadas.js', 'projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) {
    try { w.eval(readFileSync(join(web, 'dist', f), 'utf8')); } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  return { w, registro };
}

const espera = (ms) => new Promise((r) => setTimeout(r, ms));

{
  const { w, registro } = janela({ comTransicao: true });
  const c = w.__c;
  const raiz = w.document.documentElement;
  const css2 = raiz.style;
  c.mudarPreferencias({});
  confere(raiz.dataset.familia === 'gandr' && raiz.dataset.densidade === 'confortavel', 'sem escolha, fica a família Gandr no modo confortável', raiz.dataset);
  c.mudarPreferencias({ familia: 'grafite' });
  confere(raiz.dataset.familia === 'grafite', 'escolher Grafite marca a página com a família', raiz.dataset.familia);
  c.mudarPreferencias({ familia: 'inventada' });
  confere(raiz.dataset.familia === 'gandr', 'uma família que não existe volta para a Gandr');
  c.mudarPreferencias({ fonteCodigo: 'fira', fonteInterface: 'inter' });
  confere(/Fira Code/.test(css2.getPropertyValue('--mono')) && /Inter/.test(css2.getPropertyValue('--fonte')), 'as fontes escolhidas vão para --mono e --fonte', [css2.getPropertyValue('--mono'), css2.getPropertyValue('--fonte')]);
  c.mudarPreferencias({ fonteCodigo: 'comic' });
  confere(/JetBrains/.test(css2.getPropertyValue('--mono')), 'uma fonte que não existe volta para a JetBrains Mono');
  c.mudarPreferencias({ ligaduras: false });
  confere(css2.getPropertyValue('--ligaduras') === 'none', 'desligar as ligaduras põe --ligaduras: none');
  c.mudarPreferencias({ densidade: 'compacta', barraSoIcones: true });
  confere(raiz.dataset.densidade === 'compacta' && raiz.dataset.barra === 'icones', 'modo compacto e barra só com ícones vão para a página');
  c.mudarPreferencias({ barraSoIcones: false });
  confere(raiz.dataset.barra === undefined, 'desligar a barra só com ícones tira a marca');
  const guardadas = JSON.parse(w.localStorage.getItem('gandr.preferencias') || '{}');
  confere(guardadas.densidade === 'compacta' && guardadas.fonteCodigo === 'jetbrains', 'as escolhas ficam guardadas no navegador', guardadas);
  c.mudarPreferencias({ guiaVisto: true });
  c.mudarPreferencias({ mascote: 'pilha', trechos: [{ gatilho: 'oi', corpo: 'escreva(1);', descricao: 'meu' }] });
  const desfazer = c.preferenciasPadrao();
  const p = w.__estado.getState().preferencias;
  confere(p.mascote === 'pilha' && p.trechos[0]?.gatilho === 'oi', 'voltar ao padrão não apaga os trechos nem o mascote da pessoa', p.trechos);
  desfazer();
  confere(w.__estado.getState().preferencias.densidade === 'compacta', 'e dá para desfazer');
  c.preferenciasPadrao();
  c.mudarPreferencias({ mascote: '' });
  confere(p.densidade === 'confortavel' && p.familia === 'gandr' && p.guiaVisto === true, 'voltar ao padrão desfaz a aparência mas não mostra o guia de novo', p);

  c.escolherFamilia('oceano', { clientX: 50, clientY: 50 });
  await espera(5);
  confere(registro.transicoes === 1 && registro.familiaDentro === 'oceano', 'trocar a família usa o mesmo círculo da troca de tema', registro);
  c.escolherFamilia('oceano');
  confere(registro.transicoes === 1, 'escolher a família que já está não faz transição');
}

{
  const { w } = janela();
  const c = w.__c;
  const est = w.__estado;
  const d = w.document;
  est.setState({ carga: 'pronto' });
  w.__montar(d.getElementById('raiz'));
  const logo = d.querySelector('.logo');
  confere(logo && logo.textContent === 'gandr.' && logo.getAttribute('aria-label') === 'gandr.', 'o logo continua lendo "gandr."');
  confere(d.querySelectorAll('.logo-letra').length === 0 && logo.querySelector('.ponto'), 'o logo é a palavra inteira com o ponto separado');

  await espera(50);
  est.setState({ carga: 'pronto' }); // sem Worker no teste a carga falha; aqui finge que o núcleo abriu
  c.convidarParaGuia();
  await espera(60);
  confere(est.getState().guia === -1 && /Primeira vez/.test(d.body.textContent), 'na primeira vez aparece o convite para o guia');
  d.getElementById('guiaComecar').click();
  await espera(250);
  confere(est.getState().guia === 0 && /1 de 5/.test(d.body.textContent), 'Começar abre o passo 1 de 5');
  confere(!!d.querySelector('.guia-foco'), 'o passo destaca o alvo na tela');
  confere(!!d.getElementById('guiaSair'), 'dá para sair do guia em qualquer passo');

  est.setState((s) => ({ execucaoId: s.execucaoId + 1, rodando: true }));
  await espera(5);
  confere(est.getState().guia === 0, 'enquanto o programa roda, o passo espera');
  est.setState({ rodando: false });
  await espera(250);
  confere(est.getState().guia === 1, 'rodar de verdade avança para o passo 2');
  d.getElementById('guiaProximo').click();
  await espera(250);
  confere(est.getState().guia === 2, 'Pular este passo avança sem a ação');
  est.setState({ rastro: { passos: [1, 2, 3], gravados: 3 }, passo: 2 });
  await espera(250);
  confere(est.getState().guia === 3, 'gravar e avançar na memória leva ao passo 4');
  est.setState({ painel: 'Diagramas' });
  await espera(250);
  confere(est.getState().guia === 4 && /5 de 5/.test(d.body.textContent), 'abrir os Diagramas leva ao último passo');
  est.setState({ paleta: true });
  await espera(250);
  confere(est.getState().guia === null && est.getState().preferencias.guiaVisto === true, 'abrir a paleta conclui o guia e lembra que foi visto');
  est.setState({ paleta: false });

  c.convidarParaGuia();
  confere(est.getState().guia === null, 'depois de visto, o convite não volta sozinho');
  c.abrirGuia();
  await espera(250);
  confere(est.getState().guia === 0, 'a paleta reabre o guia no passo 1');
  w.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape' }));
  await espera(250);
  confere(est.getState().guia === null, 'Esc sai do guia');
}

// sem travessão no que a pessoa lê
for (const arq of ['componentes/Guia.tsx', 'componentes/Dialogos.tsx', 'componentes/Paleta.tsx', 'controle.ts']) {
  const texto = readFileSync(join(web, 'ui', 'src', arq), 'utf8');
  confere(!texto.includes('\u2014'), `${arq} não tem travessão`);
}

console.log(`${total - falhas} de ${total} verificações da aparência e do guia passaram`);
if (falhas) process.exit(1);
