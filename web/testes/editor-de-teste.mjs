// O editor de web/ui montado no jsdom, com as teclas passando pelos mesmos atalhos do
// navegador. Serve aos testes que digitam: teclas.mjs, programas.mjs e acaso.mjs.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const web = join(dirname(fileURLToPath(import.meta.url)), '..');
export const raiz = join(web, '..');
const require = createRequire(import.meta.url);
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM } = requireUi('jsdom');

/** Monta o editor. `servidor`: com o servidor de linguagem de web/dist/gandr.wasm. */
export async function montar({ servidor = false } = {}) {
  const pacote = await build({
    stdin: {
      contents: `
        import { montarEditor, editor, ligarSemantica, novoEstado, trocarEstado, aplicarFormato, trocasDoFormato, mostrarDiagnosticos } from './editor/editor';
        import { limparColado } from './editor/teclas';
        import { quaseIgual } from './editor/semantica';
        import { EditorView } from '@codemirror/view';
        import { undo, redo, undoDepth } from '@codemirror/commands';
        import { completionStatus, currentCompletions, closeCompletion } from '@codemirror/autocomplete';
        window.__t = { montarEditor, editor, ligarSemantica, novoEstado, trocarEstado, aplicarFormato, trocasDoFormato, mostrarDiagnosticos, redo, undoDepth, limparColado, quaseIgual, EditorView, undo, completionStatus, currentCompletions, closeCompletion };
      `,
      resolveDir: join(web, 'ui', 'src'),
      loader: 'ts',
    },
    bundle: true,
    format: 'iife',
    write: false,
    absWorkingDir: join(web, 'ui'),
    logLevel: 'silent',
  });
  const dom = new JSDOM('<!doctype html><html><body><div id="ed"></div></body></html>', { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
  const w = dom.window;
  w.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {} });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.document.createRange = () => {
    const r = new w.Range();
    r.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
    r.getClientRects = () => [];
    return r;
  };
  w.eval(pacote.outputFiles[0].text);
  const T = w.__t;
  if (servidor) {
    const { criarGandr } = require(join(web, 'nucleo.js'));
    const g = criarGandr(new WebAssembly.Module(readFileSync(join(web, 'dist', 'gandr.wasm'))));
    T.ligarSemantica({
      consultar: async (metodo, params, texto) => g.lsp({ principal: 'p.gandr', arquivos: { 'p.gandr': texto } }, 'p.gandr', metodo, params)?.resultado ?? null,
      ativo: () => 'p.gandr',
      abrirEm() {},
      editarArquivo() {},
      textoDe: () => null,
    });
  }
  T.montarEditor(w.document.getElementById('ed'), { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
  const v = T.editor();
  const espera = (ms) => new Promise((ok) => setTimeout(ok, ms));

  const CODIGO = { Enter: 13, Tab: 9, Backspace: 8, Escape: 27, '.': 190, '/': 191, Delete: 46, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Home: 36, End: 35 };
  /** Uma tecla, como o navegador faz: primeiro os atalhos; se ninguém pegou, a letra entra no texto. */
  function tecla(k, mods = {}) {
    const e = new w.KeyboardEvent('keydown', { key: k, keyCode: CODIGO[k] || k.toUpperCase().charCodeAt(0), bubbles: true, cancelable: true, ...mods });
    v.contentDOM.dispatchEvent(e);
    if (e.defaultPrevented || k.length > 1 || mods.ctrlKey) return;
    const { from, to } = v.state.selection.main;
    if (v.state.facet(T.EditorView.inputHandler).some((f) => f(v, from, to, k, () => v.state.update({})))) return;
    v.dispatch({ ...v.state.replaceSelection(k), userEvent: 'input.type', scrollIntoView: false });
  }
  function por(t) {
    T.closeCompletion(v);
    const a = t.indexOf('‸');
    const b = t.lastIndexOf('‸');
    const doc = t.replaceAll('‸', '');
    v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: a < 0 ? doc.length : a, head: a < 0 ? doc.length : b > a ? b - 1 : a } });
  }
  function ver() {
    const { from, to } = v.state.selection.main;
    const d = v.state.doc.toString();
    return from === to ? `${d.slice(0, from)}‸${d.slice(from)}` : `${d.slice(0, from)}‸${d.slice(from, to)}‸${d.slice(to)}`;
  }

  return { T, v, w, tecla, por, ver, espera };
}
