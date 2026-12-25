// Confere a animação e o som ao digitar no editor: as letras digitadas ganham a
// marca da animação por pouco tempo, colar e desfazer não animam, a animação
// para com Reduzir animações, o som só toca quando ligado e fica mudo no modo
// prova, e o custo não cresce com o tamanho do arquivo. Monta o editor de
// web/ui num DOM simulado (jsdom).
//
//   node web/testes/digitacao.mjs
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
const espera = (ms) => new Promise((r) => setTimeout(r, ms));

// ----- CSS -----------------------------------------------------------------------------------
const css = readFileSync(join(web, 'ui', 'src', 'estilo.css'), 'utf8').replace(/\s+/g, ' ');
const dentroDoSemMovimento = (css.match(/@media \(prefers-reduced-motion: no-preference\) \{(.*?)\} @keyframes tinta-surge/) || [])[1] || '';
confere(/\.cm-tinta \{[^}]*animation: tinta-surge 0\.24s/.test(dentroDoSemMovimento), 'a animação das letras dura 240 ms e só existe sem pedido de menos movimento', dentroDoSemMovimento.slice(0, 200));
confere(/\.cm-cursor-primary \{ transition: left 0\.08s/.test(dentroDoSemMovimento), 'o cursor desliza em 80 ms');
confere(/\.cm-cursorLayer \{ animation-timing-function: cubic-bezier/.test(dentroDoSemMovimento), 'o cursor pisca suave, sem apagar de uma vez');
confere(/\[data-digitar='animado'\] \.cm-tinta/.test(dentroDoSemMovimento), 'a animação depende da preferência (data-digitar)');
confere(/@keyframes tinta-sobe \{ from \{[^}]*translateY\(1\.5px\)/.test(css), 'as letras sobem só 1,5 px');
confere(!/@keyframes tinta-surge \{[^@]*transform/.test(css.slice(css.indexOf('@keyframes tinta-surge'), css.indexOf('@keyframes tinta-sobe'))), 'os símbolos não sobem (as ligaduras => e != não se desfazem)');

// ----- o editor montado -----------------------------------------------------------------------
const entrada = `
  import { montarEditor, editor, novoEstado, trocarEstado } from './editor/editor';
  import { tocarTecla, tocarAmostra, TIMBRES, ganhoDoVolume, teclaDaTransacao, DURACAO_TINTA } from './editor/digitacao';
  import { createElement as h } from 'react';
  import { createRoot } from 'react-dom/client';
  import { flushSync } from 'react-dom';
  import { Dialogos } from './componentes/Dialogos';
  import * as Dica from '@radix-ui/react-tooltip';
  window.__amostra = tocarAmostra;
  window.__timbres = TIMBRES;
  window.__montarDialogos = (el) => {
    const r = createRoot(el);
    flushSync(() => r.render(h(Dica.Provider, null, h(Dialogos))));
    return r;
  };
  import * as c from './controle';
  import { useEstado, definir } from './estado';
  window.__montar = (pai) => montarEditor(pai, { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
  window.__editor = editor;
  window.__novo = (t) => trocarEstado(novoEstado(t));
  window.__c = c;
  window.__estado = useEstado;
  window.__definir = definir;
  window.__tocar = tocarTecla;
  window.__ganho = ganhoDoVolume;
  window.__tecla = teclaDaTransacao;
  window.__duracao = DURACAO_TINTA;
`;
const pacote = await build({
  stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'tsx' },
  jsx: 'automatic',
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
  define: { 'process.env.NODE_ENV': '"production"' },
  logLevel: 'silent',
});
const dom = new JSDOM('<!doctype html><html data-tema="claro"><body><div id="ed"></div><div id="raiz"></div></body></html>',
  { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
const w = dom.window;
let menosMovimento = false;
w.matchMedia = (q) => ({ matches: /reduce/.test(q) ? menosMovimento : false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
w.Worker = class { constructor() { throw new Error('sem Worker no teste'); } };
w.document.createRange = () => {
  const r = new w.Range();
  r.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
  r.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: [][Symbol.iterator] });
  return r;
};

// um Web Audio de mentira que conta os sons tocados
const audio = { contextos: 0, sons: 0, tons: 0, picos: [] };
class Param {
  constructor() { this.value = 0; }
  setValueAtTime(v) { this.value = v; }
  linearRampToValueAtTime(v) { audio.picos.push(v); }
  exponentialRampToValueAtTime() {}
}
class No {
  constructor() { this.gain = new Param(); this.frequency = new Param(); this.Q = new Param(); this.playbackRate = new Param(); }
  connect(d) { return d; }
  start() {}
  stop() {}
}
w.AudioContext = class {
  constructor() { audio.contextos++; this.sampleRate = 48000; this.currentTime = 0; this.state = 'running'; this.destination = new No(); }
  createBuffer(_c, n) { const d = new Float32Array(n); return { getChannelData: () => d }; }
  createGain() { return new No(); }
  createBiquadFilter() { return new No(); }
  createOscillator() { audio.tons++; return new No(); }
  createBufferSource() { audio.sons++; return new No(); }
};

// os scripts antigos que o controle usa (projetos, compartilhar, exemplos)
for (const f of ['chamadas.js', 'projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js']) {
  try { w.eval(readFileSync(join(web, f), 'utf8')); } catch { /* opcional aqui */ }
}
w.eval(pacote.outputFiles[0].text);
const c = w.__c;
const raiz = w.document.documentElement;
w.__montar(w.document.getElementById('ed'));
const v = w.__editor();
w.__novo('escreva("oi");\n');

const digitar = (texto, evento = 'input.type') => {
  for (const ch of texto) {
    const pos = v.state.selection.main.head;
    v.dispatch({ changes: { from: pos, insert: ch }, selection: { anchor: pos + ch.length }, userEvent: evento });
  }
};
const marcas = () => [...v.contentDOM.querySelectorAll('.cm-tinta')];

// padrão: animação ligada, som desligado
c.mudarPreferencias({});
const p0 = w.__estado.getState().preferencias;
confere(p0.animarDigitacao === true && p0.somDigitacao === false && p0.volumeDigitacao === 35, 'por padrão a animação vem ligada, o som desligado e o volume em 35', p0);
confere(raiz.dataset.digitar === 'animado', 'a página fica marcada para animar o que se digita', raiz.dataset.digitar);

v.dispatch({ selection: { anchor: v.state.doc.length } });
digitar('nome');
let m = marcas();
confere(m.length === 4, 'cada letra digitada ganha a marca da animação', m.length);
confere(m.every((e) => e.classList.contains('cm-tinta-sobe')), 'letras sobem');
confere(new Set(m.map((e) => e.dataset.tinta)).size === 4, 'letras vizinhas ficam em marcas separadas (a animação de uma não reinicia a da outra)');
confere(v.state.doc.toString().endsWith('nome'), 'a animação não muda o texto', v.state.doc.toString());
digitar(' = ');
m = marcas();
confere(m.length === 5 && m[4].textContent === '=' && !m[4].classList.contains('cm-tinta-sobe'), 'o espaço não anima e o símbolo anima sem subir', m.map((e) => e.textContent));
await espera(w.__duracao + 160);
confere(marcas().length === 0, 'depois de 240 ms as marcas saem sozinhas', marcas().length);

// colar, desfazer e trocar o arquivo não animam
digitar('valor colado', 'input.paste');
confere(marcas().length === 0, 'colar não anima');
v.dispatch({ changes: { from: 0, to: 1, insert: 'E' }, userEvent: 'undo' });
confere(marcas().length === 0, 'desfazer não anima');
// Enter com recuo: só o que aparece anima
const antes = v.state.doc.length;
v.dispatch({ changes: { from: antes, insert: '\n    x' }, selection: { anchor: antes + 6 }, userEvent: 'input.type' });
m = marcas();
confere(m.length === 1 && m[0].textContent === 'x', 'a quebra de linha e o recuo do Enter não ganham marca', m.map((e) => e.textContent));
await espera(w.__duracao + 160);

// desligar a animação
c.mudarPreferencias({ animarDigitacao: false });
confere(raiz.dataset.digitar === '', 'desligar a animação tira a marca da página');
digitar('abc');
confere(marcas().length === 0, 'com a animação desligada nada ganha marca');
c.mudarPreferencias({ animarDigitacao: true });

// Reduzir animações e o pedido do sistema param a animação
c.mudarPreferencias({ reduzirAnimacoes: true });
digitar('abc');
confere(marcas().length === 0, 'com Reduzir animações a animação para');
c.mudarPreferencias({ reduzirAnimacoes: false });
menosMovimento = true;
digitar('abc');
confere(marcas().length === 0, 'quando o sistema pede menos movimento a animação para');
menosMovimento = false;

// ----- som -------------------------------------------------------------------------------------
await espera(40);
digitar('a');
confere(audio.sons === 0 && audio.contextos === 0, 'com o som desligado nenhum som toca e nenhum áudio é criado', audio);
c.mudarPreferencias({ somDigitacao: true });
await espera(30);
digitar('b');
confere(audio.sons === 1, 'com o som ligado cada tecla toca um som', audio.sons);
digitar('c');
confere(audio.sons === 1, 'tecla segurada não empilha estalos (menos de 22 ms entre um e outro)', audio.sons);
await espera(30);
v.dispatch({ changes: { from: v.state.doc.length - 1, to: v.state.doc.length }, userEvent: 'delete.backward' });
confere(audio.sons === 2, 'apagar também toca, mais baixo', audio.sons);
await espera(30);
digitar('colado', 'input.paste');
confere(audio.sons === 2, 'colar não toca', audio.sons);
w.__definir({ iaProva: true });
await espera(30);
digitar('x');
confere(audio.sons === 2, 'no modo prova o teclado fica mudo', audio.sons);
w.__definir({ iaProva: false });
c.mudarPreferencias({ volumeDigitacao: 0 });
await espera(30);
digitar('y');
confere(audio.sons === 2, 'volume zero não toca', audio.sons);
c.mudarPreferencias({ volumeDigitacao: 250 });
confere(w.__estado.getState().preferencias.volumeDigitacao === 100, 'o volume fica entre 0 e 100');
c.mudarPreferencias({ volumeDigitacao: 'muito' });
confere(w.__estado.getState().preferencias.volumeDigitacao === 35, 'um volume inválido volta para 35');
confere(w.__ganho(100) <= 0.35 && w.__ganho(35) < 0.05 && w.__ganho(0) === 0, 'o som é baixo: no máximo 0,35 de ganho e menos de 0,05 no volume padrão', [w.__ganho(100), w.__ganho(35)]);
confere(audio.picos.every((x) => x <= 0.35), 'nenhum estalo passa do teto de ganho', Math.max(...audio.picos));
c.mudarPreferencias({ somDigitacao: false });
await espera(30);
w.__tocar('letra', true);
confere(audio.sons === 3, 'o teste do volume nas Preferências toca mesmo com o som desligado');
confere(audio.contextos === 1, 'um só contexto de áudio para todos os sons', audio.contextos);

// os cinco timbres: cada um toca, diferente dos outros, e nenhum passa do teto
confere(w.__estado.getState().preferencias.timbreDigitacao === 'suave', 'o som padrão é o Suave');
c.mudarPreferencias({ timbreDigitacao: 'sirene' });
confere(w.__estado.getState().preferencias.timbreDigitacao === 'suave', 'um som que não existe volta para o Suave');
const ids = w.__timbres.map((t) => t.id);
confere(ids.join() === 'suave,mecanico,madeira,maquina,gota', 'cinco sons para escolher', ids);
confere(w.__timbres.every((t) => t.nome && t.descricao && !/[\u2014\u2013\u00b7]/.test(t.nome + t.descricao)), 'cada som tem nome e descrição, sem travessão');
c.mudarPreferencias({ volumeDigitacao: 100 });
const assinatura = {};
for (const id of ids) {
  for (const tecla of ['letra', 'espaco', 'enter', 'apagar']) {
    audio.picos = [];
    const antes = [audio.sons, audio.tons];
    await espera(25);
    w.__tocar(tecla, true, id);
    const feito = [audio.sons - antes[0], audio.tons - antes[1]];
    if (tecla === 'letra' || tecla === 'enter') assinatura[`${id}-${tecla}`] = feito.join('+');
    confere(feito[0] + feito[1] > 0, `o som ${id} toca ${tecla}`, feito);
    confere(audio.picos.length > 0 && audio.picos.every((x) => x > 0 && x <= 0.35), `o som ${id} em ${tecla} fica abaixo do teto mesmo no volume máximo`, audio.picos);
  }
}
const formas = new Set(ids.map((id) => assinatura[`${id}-letra`]));
confere(formas.size >= 4, 'os sons são feitos de jeitos diferentes (estalos e tons em quantidades distintas)', assinatura);
confere(assinatura['maquina-enter'] !== assinatura['maquina-letra'], 'na máquina de escrever o Enter toca a campainha', assinatura);
c.mudarPreferencias({ timbreDigitacao: 'madeira', somDigitacao: true });
audio.tons = 0;
await espera(25);
digitar('z');
confere(audio.tons >= 2, 'digitar usa o som escolhido (Madeira toca tons)', audio.tons);
await espera(30);
const antesAmostra = audio.sons + audio.tons;
w.__amostra('mecanico');
await espera(700);
confere(audio.sons + audio.tons - antesAmostra >= 6 * 3, 'a amostra toca uma frase curta de seis teclas com o som escolhido', audio.sons + audio.tons - antesAmostra);
c.mudarPreferencias({ volumeDigitacao: 35, timbreDigitacao: 'suave', somDigitacao: false });

// a janela de Preferências: larga, com as seções à esquerda e os sons para escolher
w.__definir({ dialogo: { tipo: 'preferencias' } });
w.__montarDialogos(w.document.getElementById('raiz'));
await espera(40);
const doc = w.document;
const janelaPref = doc.getElementById('dialogoPreferencias');
confere(janelaPref?.classList.contains('janela-xg'), 'as Preferências abrem na janela larga');
const links = [...doc.querySelectorAll('.secoes-pref .secao-pref-link')].map((b) => b.textContent);
confere(links.join() === 'Aparência,Editor,Mascote,Trechos de código,Digitação,Ajuda da IA', 'a coluna da esquerda lista as seis seções', links);
confere(['secaoAparencia', 'secaoEditor', 'secaoMascote', 'secaoTrechos', 'secaoDigitar', 'secaoIa'].every((id) => doc.getElementById(id)?.closest('.conteudo-pref')), 'cada seção está no conteúdo que rola');
confere(doc.querySelector('.secao-pref-link[aria-current="true"]')?.textContent === 'Aparência', 'a primeira seção começa marcada');
doc.querySelectorAll('.secao-pref-link')[4].click();
await espera(20);
confere(doc.querySelector('.secao-pref-link[aria-current="true"]')?.textContent === 'Digitação', 'clicar numa seção marca ela');
confere(!!doc.getElementById('btPreferenciasPadrao')?.closest('.rodape-pref'), 'Voltar ao padrão fica no rodapé fixo');
confere(!doc.getElementById('escolhaSomDigitacao'), 'com o som desligado a escolha do som fica escondida');
c.mudarPreferencias({ somDigitacao: true });
await espera(30);
const itens = [...doc.querySelectorAll('#escolhaSomDigitacao [role="radio"]')];
confere(itens.length === 5 && itens[0].id === 'som-suave' && itens[0].getAttribute('aria-checked') === 'true', 'com o som ligado aparecem os cinco sons, o Suave escolhido', itens.map((b) => b.id));
const antesClique = audio.sons + audio.tons;
doc.getElementById('som-maquina').click();
await espera(700);
confere(w.__estado.getState().preferencias.timbreDigitacao === 'maquina' && doc.getElementById('som-maquina').getAttribute('aria-checked') === 'true', 'clicar num som escolhe ele');
confere(audio.sons + audio.tons > antesClique, 'clicar num som toca a amostra');
confere(JSON.parse(w.localStorage.getItem('gandr.preferencias') || '{}').timbreDigitacao === 'maquina', 'o som escolhido fica guardado');
c.mudarPreferencias({ timbreDigitacao: 'suave', somDigitacao: false });
w.__definir({ dialogo: null });
await espera(30);

// que som cada transação pede
const tr = (insert, evento) => v.state.update({ changes: { from: 0, insert }, userEvent: evento });
confere(w.__tecla(tr('a', 'input.type')) === 'letra', 'letra soa como letra');
confere(w.__tecla(tr(' ', 'input.type')) === 'espaco', 'espaço soa como espaço');
confere(w.__tecla(tr('\n    ', 'input.type')) === 'enter', 'Enter soa como Enter');
confere(w.__tecla(v.state.update({ changes: { from: 0, to: 1 }, userEvent: 'delete.backward' })) === 'apagar', 'apagar soa como apagar');
confere(w.__tecla(tr('x', 'input.paste')) === null, 'colar não tem som');

// ----- arquivo grande: a animação não fica mais cara -----------------------------------------------
c.mudarPreferencias({ animarDigitacao: true, somDigitacao: false });
const linhas = [];
for (let i = 0; i < 100000; i++) linhas.push(`var x${i} = ${i} + 1`);
w.__novo(linhas.join('\n'));
v.dispatch({ selection: { anchor: 0 } });
const medir = (n) => {
  const t0 = w.performance.now();
  digitar('a'.repeat(n));
  return w.performance.now() - t0;
};
medir(40); // aquece
const comAnimacao = medir(120);
confere(marcas().length <= 48, 'no máximo 48 trechos animam ao mesmo tempo', marcas().length);
await espera(w.__duracao + 160);
c.mudarPreferencias({ animarDigitacao: false });
const semAnimacao = medir(120);
confere(comAnimacao < semAnimacao * 3 + 150, `digitar 120 letras num arquivo de 100 mil linhas custa quase o mesmo com a animação (${comAnimacao.toFixed(0)} ms contra ${semAnimacao.toFixed(0)} ms)`);

console.log(`tempos: ${comAnimacao.toFixed(0)} ms com animação, ${semAnimacao.toFixed(0)} ms sem`);
console.log(`${total - falhas} de ${total} verificações da digitação passaram`);
if (falhas) process.exit(1);
