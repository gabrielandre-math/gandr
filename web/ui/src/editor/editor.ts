// O editor de código: CodeMirror 6 com a linguagem Gandr, diagnósticos na
// linha (sublinhado, ícone na calha, mensagem no fim da linha e régua à
// direita), linha do passo a passo, dobra, busca e autocompletar (o do
// servidor de linguagem, pelo tipo, está em semantica.ts). Cada
// arquivo do projeto tem o próprio EditorState, para o desfazer e a seleção
// de cada aba ficarem separados.
import { EditorState, StateEffect, StateField, RangeSet, RangeSetBuilder, type Extension, type Text } from '@codemirror/state';
import {
  EditorView, keymap, lineNumbers, highlightActiveLineGutter, highlightSpecialChars, drawSelection, dropCursor,
  rectangularSelection, crosshairCursor, highlightActiveLine, Decoration, WidgetType, ViewPlugin, gutter, GutterMarker, showPanel, runScopeHandlers, tooltips, type Panel, type ViewUpdate, type DecorationSet,
} from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, isolateHistory, undo } from '@codemirror/commands';
import { indentOnInput, bracketMatching, foldGutter, foldKeymap, indentUnit } from '@codemirror/language';
import { searchKeymap, highlightSelectionMatches } from '@codemirror/search';
import { autocompletion, closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
import { setDiagnostics, lintGutter, lintKeymap, type Diagnostic as DiagCM } from '@codemirror/lint';
import { gandr } from './gandr';
import { completarSemantico, paraLsp, semantica } from './semantica';
import { digitacao } from './digitacao';
import { guias } from './guias';
import { teclas } from './teclas';
import { acoesDoEditor, aplicarEdicao, calhaDasCorrecoes, recursos, trocasDaEdicao, type ModoAcoes } from './recursos';
import { acoesDoProjeto, projeto, type ModoHierarquia } from './projeto';
import { ancorar, explicarNaSelecao, type Flutuante } from './selecao';
import { definir, ler, type Diagnostico } from '../estado';
import { ehTelefone } from '../telefone';

export interface Ganchos {
  aoMudar: (texto: string) => void;
  /** As linhas marcadas para parar mudaram (clique na calha ou F9). */
  aoMudarParadas?: () => void;
  aoMoverCursor: (linha: number, coluna: number, selecionados: number) => void;
  explicar: (codigo: string) => void;
  /** Onde ficam o botão Explicar e o balão da explicação (editor/selecao.ts). */
  aoFlutuar?: (f: Flutuante) => void;
  /** Esc no editor sem botão na tela: fecha o balão, se houver (true: fechou). */
  aoEsc?: () => boolean;
}

const PESO: Record<string, number> = { dica: 1, aviso: 2, erro: 3 };
/** Variável sem uso e código que nunca roda ficam apagados; o obsoleto fica riscado. */
const CLASSE_DO_CODIGO: Record<string, string> = { W0101: 'cm-desnecessario', W0104: 'cm-desnecessario', W0106: 'cm-desnecessario', W0107: 'cm-obsoleto' };

// ----- posições ---------------------------------------------------------------------------

export function indiceDe(doc: Text, linha: number, coluna = 1) {
  const l = doc.line(Math.max(1, Math.min(linha, doc.lines)));
  return Math.min(l.from + Math.max(0, coluna - 1), l.to);
}

// ----- linha do passo a passo -------------------------------------------------------------

const destacarEfeito = StateEffect.define<number | null>();
const linhaPasso = Decoration.line({ class: 'cm-linha-passo' });

const campoPasso = StateField.define<{ linha: number | null; deco: DecorationSet }>({
  create: () => ({ linha: null, deco: Decoration.none }),
  update(v, tr) {
    let linha = v.linha;
    for (const e of tr.effects) if (e.is(destacarEfeito)) linha = e.value;
    if (linha !== null && linha > tr.state.doc.lines) linha = null;
    if (linha === v.linha && !tr.docChanged) return v;
    if (linha === null) return { linha, deco: Decoration.none };
    const l = tr.state.doc.line(linha);
    return { linha, deco: Decoration.set([linhaPasso.range(l.from)]) };
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.deco),
});

// ----- linhas marcadas para parar (o "continuar até a próxima parada") ---------------------

/**
 * O que uma parada pede além da linha: só parar quando a condição der
 * verdadeiro, só a partir de certa passagem (`3`, `>= 3`, `== 3`, `% 2`) ou,
 * com mensagem de registro, escrever a mensagem e seguir sem parar.
 */
export interface OpcoesParada {
  condicao?: string;
  contagem?: string;
  registro?: string;
}

function limpar(op: OpcoesParada): OpcoesParada {
  const r: OpcoesParada = {};
  for (const k of ['condicao', 'contagem', 'registro'] as const) {
    const v = op[k]?.trim();
    if (v) r[k] = v;
  }
  return r;
}

/** Texto curto que explica a parada, para o título da marca. */
function descreverParada(op: OpcoesParada): string {
  const partes: string[] = [];
  if (op.condicao) partes.push(`quando ${op.condicao}`);
  if (op.contagem) partes.push(`na contagem ${op.contagem}`);
  if (op.registro) return `Registra "${op.registro}"${partes.length ? ` ${partes.join(', ')}` : ''} sem parar. Clique com o botão direito para editar.`;
  return partes.length ? `Para ${partes.join(', ')}. Clique com o botão direito para editar.` : 'O programa para aqui. Clique com o botão direito para definir condição, contagem ou registro.';
}

class MarcaParada extends GutterMarker {
  constructor(readonly op: OpcoesParada) {
    super();
  }
  eq(o: GutterMarker) {
    return o instanceof MarcaParada && o.op.condicao === this.op.condicao && o.op.contagem === this.op.contagem && o.op.registro === this.op.registro;
  }
  toDOM() {
    const s = document.createElement('span');
    s.className = 'cm-parada-marca' + (this.op.registro ? ' registro' : this.op.condicao || this.op.contagem ? ' condicional' : '');
    s.title = descreverParada(this.op);
    return s;
  }
}
const marcaParada = new MarcaParada({});
/** Liga ou desliga a parada da linha que começa nesta posição. */
const alternarParadaEfeito = StateEffect.define<number>();
/** Põe (ou troca) a parada da linha que começa em `pos`; `op` nulo tira. */
const definirParadaEfeito = StateEffect.define<{ pos: number; op: OpcoesParada | null }>();

const campoParadas = StateField.define<RangeSet<MarcaParada>>({
  create: () => RangeSet.empty,
  update(set, tr) {
    let r = set.map(tr.changes);
    for (const e of tr.effects) {
      if (e.is(alternarParadaEfeito)) {
        let tem = false;
        r.between(e.value, e.value, (de) => {
          if (de === e.value) tem = true;
        });
        r = tem ? r.update({ filter: (de) => de !== e.value }) : r.update({ add: [marcaParada.range(e.value)] });
      } else if (e.is(definirParadaEfeito)) {
        const { pos, op } = e.value;
        r = r.update({ filter: (de) => de !== pos });
        if (op) r = r.update({ add: [new MarcaParada(limpar(op)).range(pos)] });
      }
    }
    return r;
  },
});

function alternarNaLinha(v: EditorView, inicio: number) {
  v.dispatch({ effects: alternarParadaEfeito.of(v.state.doc.lineAt(inicio).from) });
}

/** As opções da parada da linha que começa em `pos` (nulo: a linha não tem parada). */
function opcoesNaLinha(estado: EditorState, pos: number): OpcoesParada | null {
  let achado: OpcoesParada | null = null;
  estado.field(campoParadas, false)?.between(pos, pos, (de, _ate, m) => {
    if (de === pos) achado = m.op;
  });
  return achado;
}

// o editor de uma parada: um painel embaixo, como o de renomear
const editarParadaEfeito = StateEffect.define<number | null>();
const campoEditarParada = StateField.define<number | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(editarParadaEfeito)) return e.value;
    return v === null ? null : tr.changes.mapPos(v);
  },
  provide: (f) => showPanel.from(f, (pos) => (pos === null ? null : (view) => painelParada(view, pos))),
});

function painelParada(view: EditorView, pos: number): Panel {
  const linha = view.state.doc.lineAt(pos).number;
  const op = opcoesNaLinha(view.state, view.state.doc.line(linha).from) ?? {};
  const dom = document.createElement('form');
  dom.className = 'sem-renomear editar-parada';
  const titulo = document.createElement('span');
  titulo.className = 'editar-parada-titulo';
  titulo.textContent = `Ponto de parada da linha ${linha}`;
  const campo = (rotulo: string, valor: string | undefined, dica: string) => {
    const l = document.createElement('label');
    l.textContent = rotulo;
    const c = document.createElement('input');
    c.value = valor ?? '';
    c.placeholder = dica;
    c.spellcheck = false;
    c.setAttribute('autocapitalize', 'off');
    l.append(c);
    return { l, c };
  };
  const cond = campo('Condição', op.condicao, 'i == 3 e total > 10');
  const cont = campo('Contagem', op.contagem, '3, >= 3 ou % 2');
  const reg = campo('Registro', op.registro, 'i = {i}');
  cont.c.style.minWidth = '90px';
  cont.c.style.width = '90px';
  const dica = document.createElement('span');
  dica.className = 'sem-renomear-dica';
  dica.textContent = 'Com um registro, o programa escreve a mensagem e continua. Enter salva, Esc fecha.';
  const tirar = document.createElement('button');
  tirar.type = 'button';
  tirar.className = 'editar-parada-tirar';
  tirar.textContent = 'Remover';
  dom.append(titulo, cond.l, cont.l, reg.l, tirar, dica);
  const fechar = () => {
    view.dispatch({ effects: editarParadaEfeito.of(null) });
    view.focus();
  };
  const inicio = () => view.state.doc.lineAt(view.state.field(campoEditarParada) ?? pos).from;
  dom.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      fechar();
    }
  });
  tirar.addEventListener('click', () => {
    view.dispatch({ effects: [definirParadaEfeito.of({ pos: inicio(), op: null }), editarParadaEfeito.of(null)] });
    view.focus();
  });
  dom.addEventListener('submit', (e) => {
    e.preventDefault();
    const novo = { condicao: cond.c.value, contagem: cont.c.value, registro: reg.c.value };
    const contagem = novo.contagem.trim();
    if (contagem && !/^(>=|==|>|=|%)?\s*\d+$/.test(contagem)) {
      dica.className = 'sem-renomear-erro';
      dica.textContent = 'A contagem precisa ser um número, ou algo como >= 3, == 3, > 3 ou % 2.';
      return;
    }
    view.dispatch({ effects: [definirParadaEfeito.of({ pos: inicio(), op: novo }), editarParadaEfeito.of(null)] });
    view.focus();
  });
  return {
    dom,
    top: false,
    mount: () => cond.c.focus(),
  };
}

const calhaParadas = gutter({
  class: 'cm-paradas',
  markers: (v) => v.state.field(campoParadas),
  initialSpacer: () => marcaParada,
  domEventHandlers: {
    mousedown(v, linha, ev) {
      if ((ev as MouseEvent).button !== 0) return false;
      alternarNaLinha(v, linha.from);
      return true;
    },
    contextmenu(v, linha, ev) {
      ev.preventDefault();
      v.dispatch({ effects: editarParadaEfeito.of(linha.from) });
      return true;
    },
  },
});

/** As linhas (a partir de 1) marcadas para parar neste estado do editor. */
export function paradasDe(estado: EditorState): number[] {
  return paradasComOpcoesDe(estado).map((p) => p.linha);
}

/** As paradas deste estado do editor, com a linha (a partir de 1) e as opções. */
export function paradasComOpcoesDe(estado: EditorState): ({ linha: number } & OpcoesParada)[] {
  const porLinha = new Map<number, OpcoesParada>();
  const it = estado.field(campoParadas, false)?.iter();
  if (!it) return [];
  for (; it.value; it.next()) porLinha.set(estado.doc.lineAt(it.from).number, it.value.op);
  return [...porLinha].sort((a, b) => a[0] - b[0]).map(([linha, op]) => ({ linha, ...op }));
}

/** Liga ou desliga a parada da linha (sem linha: a do cursor). */
export function alternarParada(linha?: number) {
  if (!view) return;
  const doc = view.state.doc;
  const pos = linha ? doc.line(Math.max(1, Math.min(linha, doc.lines))).from : view.state.selection.main.head;
  alternarNaLinha(view, pos);
}

/** Abre o editor da parada da linha (sem linha: a do cursor): condição, passagem e registro. */
export function editarParada(linha?: number) {
  if (!view) return;
  const doc = view.state.doc;
  const pos = linha ? doc.line(Math.max(1, Math.min(linha, doc.lines))).from : doc.lineAt(view.state.selection.main.head).from;
  view.dispatch({ effects: editarParadaEfeito.of(pos) });
}

// ----- mensagem no fim da linha -----------------------------------------------------------

interface Marca {
  linha: number;
  severidade: string;
  texto: string;
}

class MensagemNaLinha extends WidgetType {
  constructor(readonly m: Marca) {
    super();
  }
  eq(o: MensagemNaLinha) {
    return o.m.texto === this.m.texto && o.m.severidade === this.m.severidade;
  }
  toDOM() {
    const s = document.createElement('span');
    s.className = `cm-msg-linha ${this.m.severidade}`;
    s.append(textoComCodigo(this.m.texto));
    return s;
  }
  ignoreEvent() {
    return true;
  }
}

const marcasEfeito = StateEffect.define<Marca[]>();
const campoMarcas = StateField.define<{ marcas: Marca[]; deco: DecorationSet }>({
  create: () => ({ marcas: [], deco: Decoration.none }),
  update(v, tr) {
    let marcas = v.marcas;
    let mudou = false;
    for (const e of tr.effects) if (e.is(marcasEfeito)) {
      marcas = e.value;
      mudou = true;
    }
    if (!mudou && !tr.docChanged) return v;
    if (tr.docChanged && !mudou) {
      // enquanto o aluno digita, a mensagem só fica nas linhas que não mudaram de número
      marcas = marcas.filter((m) => m.linha <= tr.state.doc.lines);
    }
    const b = new RangeSetBuilder<Decoration>();
    for (const m of [...marcas].sort((a, b) => a.linha - b.linha)) {
      const l = tr.state.doc.line(m.linha);
      b.add(l.to, l.to, Decoration.widget({ widget: new MensagemNaLinha(m), side: 1 }));
    }
    return { marcas, deco: b.finish() };
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.deco),
});

// ----- régua à direita: onde estão os problemas e a linha do passo -------------------------

const regua = ViewPlugin.fromClass(
  class {
    el: HTMLElement;
    constructor(readonly view: EditorView) {
      this.el = document.createElement('div');
      this.el.className = 'cm-regua';
      this.el.setAttribute('aria-hidden', 'true');
      view.dom.appendChild(this.el);
      this.el.addEventListener('mousedown', (e) => {
        const alvo = (e.target as HTMLElement).closest('[data-linha]') as HTMLElement | null;
        if (!alvo) return;
        e.preventDefault();
        const pos = view.state.doc.line(Number(alvo.dataset.linha)).from;
        view.dispatch({ selection: { anchor: pos }, effects: EditorView.scrollIntoView(pos, { y: 'center' }) });
        view.focus();
      });
      this.desenhar();
    }
    update(u: ViewUpdate) {
      if (u.docChanged || u.transactions.some((t) => t.effects.some((e) => e.is(marcasEfeito) || e.is(destacarEfeito)))) this.desenhar();
    }
    desenhar() {
      const st = this.view.state;
      const total = Math.max(st.doc.lines, 1);
      const partes: string[] = [];
      for (const m of st.field(campoMarcas).marcas) {
        partes.push(`<i class="${m.severidade}" data-linha="${m.linha}" style="top:${((m.linha - 0.5) / total) * 100}%"></i>`);
      }
      const passo = st.field(campoPasso).linha;
      if (passo) partes.push(`<i class="passo" data-linha="${passo}" style="top:${((passo - 0.5) / total) * 100}%"></i>`);
      this.el.innerHTML = partes.join('');
    }
    destroy() {
      this.el.remove();
    }
  },
);

// ----- textos em português ---------------------------------------------------------------

const frases = EditorState.phrases.of({
  'Find': 'Procurar',
  'Replace': 'Substituir',
  'next': 'próximo',
  'previous': 'anterior',
  'all': 'todos',
  'match case': 'diferenciar maiúsculas',
  'regexp': 'expressão regular',
  'by word': 'palavra inteira',
  'replace': 'substituir',
  'replace all': 'substituir tudo',
  'close': 'fechar',
  'current match': 'ocorrência atual',
  'on line': 'na linha',
  'Go to line': 'Ir para a linha',
  'go': 'ir',
  'Folded lines': 'Linhas dobradas',
  'Unfolded lines': 'Linhas abertas',
  'to': 'até',
  'folded code': 'código dobrado',
  'unfold': 'abrir',
  'Fold line': 'Dobrar',
  'Unfold line': 'Abrir',
  'Diagnostics': 'Problemas',
  'No diagnostics': 'Nenhum problema',
  'Completions': 'Sugestões',
  'Selection deleted': 'Seleção apagada',
});

// ----- montagem ---------------------------------------------------------------------------

let ganchos: Ganchos | null = null;
let view: EditorView | null = null;

function marcadorDobra(aberto: boolean) {
  const s = document.createElement('span');
  s.className = `cm-dobra ${aberto ? 'aberta' : 'fechada'}`;
  s.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5.5 6.5 8 9l2.5-2.5"/></svg>';
  return s;
}

function extensoes(): Extension[] {
  return [
    calhaParadas,
    lineNumbers(),
    foldGutter({ markerDOM: marcadorDobra }),
    lintGutter(),
    calhaDasCorrecoes(),
    highlightActiveLineGutter(),
    highlightSpecialChars(),
    history(),
    drawSelection(),
    dropCursor(),
    EditorState.allowMultipleSelections.of(true),
    indentOnInput(),
    indentUnit.of('    '),
    EditorState.tabSize.of(4),
    bracketMatching(),
    closeBrackets(),
    teclas(),
    autocompletion({ icons: false, activateOnTypingDelay: 20, interactionDelay: 0, defaultKeymap: false }),
    rectangularSelection(),
    crosshairCursor(),
    highlightActiveLine(),
    guias,
    highlightSelectionMatches(),
    // Ctrl+Enter executa e F8 anda entre as paradas (App.tsx): aqui a tecla só
    // não pode fazer também a ação do CodeMirror (abrir linha, ir ao próximo erro)
    keymap.of([
      { key: 'Mod-Enter', run: () => true, shift: () => true },
      { key: 'F8', run: () => !!ler().rastro, shift: () => !!ler().rastro },
    ]),
    keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...searchKeymap, ...historyKeymap, ...foldKeymap, ...lintKeymap]),
    gandr(completarSemantico),
    semantica(),
    recursos(),
    projeto(),
    campoPasso,
    campoMarcas,
    campoParadas,
    campoEditarParada,
    keymap.of([
      { key: 'F9', run: (v) => { alternarNaLinha(v, v.state.selection.main.head); return true; } },
      { key: 'Shift-F9', run: (v) => { v.dispatch({ effects: editarParadaEfeito.of(v.state.doc.lineAt(v.state.selection.main.head).from) }); return true; } },
    ]),
    regua,
    explicarNaSelecao({ aoFlutuar: (f) => ganchos?.aoFlutuar?.(f), aoEsc: () => ganchos?.aoEsc?.() ?? false }),
    digitacao(),
    frases,
    EditorView.contentAttributes.of({ 'aria-label': 'Código do programa', 'aria-description': 'Tab recua o código. Esc e depois Tab sai do editor.', spellcheck: 'false', autocapitalize: 'off', autocorrect: 'off' }),
    // os balões cabem no que sobra da tela com o teclado do celular aberto
    tooltips({ tooltipSpace: espacoDosBaloes }),
    avisarMudancas(),
  ];
}

function espacoDosBaloes() {
  const v = window.visualViewport;
  const base = document.querySelector('.teclas-codigo')?.getBoundingClientRect().top;
  const fim = v ? v.offsetTop + v.height : window.innerHeight;
  return { top: v?.offsetTop ?? 0, left: v?.offsetLeft ?? 0, right: (v?.offsetLeft ?? 0) + (v?.width ?? window.innerWidth), bottom: base ? Math.min(base, fim) : fim };
}

function avisarMudancas(): Extension {
  return EditorView.updateListener.of((u) => {
    if (!ganchos) return;
    if (u.docChanged) ganchos.aoMudar(u.state.doc.toString());
    if (u.transactions.some((t) => t.docChanged && (t.isUserEvent('input') || t.isUserEvent('delete')))) ultimaTecla = Date.now();
    if (u.selectionSet || u.docChanged) soltarErros(u);
    if (u.startState.field(campoParadas, false) !== u.state.field(campoParadas, false)) ganchos.aoMudarParadas?.();
    if (u.focusChanged) definir({ noCodigo: u.view.hasFocus });
    if (u.docChanged || u.selectionSet || u.focusChanged) {
      const sel = u.state.selection.main;
      const l = u.state.doc.lineAt(sel.head);
      ganchos.aoMoverCursor(l.number, sel.head - l.from + 1, Math.abs(sel.to - sel.from));
    }
  });
}

/** Um arquivo de dados (.txt, .csv): texto puro, sem realce, avisos nem servidor de linguagem. */
function extensoesDeDados(): Extension[] {
  return [
    lineNumbers(),
    highlightActiveLineGutter(),
    highlightSpecialChars(),
    history(),
    drawSelection(),
    dropCursor(),
    highlightActiveLine(),
    keymap.of([{ key: 'Mod-Enter', run: () => true, shift: () => true }]),
    keymap.of([...defaultKeymap, ...searchKeymap, ...historyKeymap]),
    campoPasso,
    frases,
    EditorView.contentAttributes.of({ 'aria-label': 'Arquivo de dados', spellcheck: 'false', autocapitalize: 'off', autocorrect: 'off' }),
    avisarMudancas(),
  ];
}

export function novoEstado(texto: string, dados = false) {
  return EditorState.create({ doc: texto, extensions: dados ? extensoesDeDados() : extensoes() });
}

export function montarEditor(pai: HTMLElement, g: Ganchos) {
  ganchos = g;
  view = new EditorView({ parent: pai, state: aoDesmontar ?? novoEstado('') });
  aoDesmontar = null;
  return view;
}

// a janela que fica estreita (ou larga) empilha os painéis e monta o editor de novo:
// o texto, o cursor e o desfazer passam de um para o outro
let aoDesmontar: EditorState | null = null;

export function desmontarEditor() {
  aoDesmontar = view?.state ?? null;
  view?.destroy();
  view = null;
}

export const editor = () => view;

export function texto() {
  return view ? view.state.doc.toString() : '';
}

/** O texto selecionado e a linha onde ele começa (null: nada selecionado). */
export function selecao(): { texto: string; linha: number } | null {
  if (!view) return null;
  const { from, to } = view.state.selection.main;
  if (from === to) return null;
  return { texto: view.state.sliceDoc(from, to), linha: view.state.doc.lineAt(from).number };
}

/** Marca a seleção como o trecho que a IA vai explicar: o balão fica junto dele e o botão some. */
export function ancorarSelecao() {
  if (!view) return;
  const { from, to } = view.state.selection.main;
  view.dispatch({ effects: ancorar.of(from === to ? null : { from, to }) });
}

/** Tira a marca do trecho explicado. */
export function soltarAncora() {
  view?.dispatch({ effects: ancorar.of(null) });
}

/** Troca o arquivo do editor (sem disparar aoMudar). */
export function trocarEstado(estado: EditorState) {
  if (!view) return;
  const g = ganchos;
  ganchos = null;
  view.setState(estado);
  ganchos = g;
}

/** Troca todo o texto como uma edição (o desfazer volta ao texto anterior). */
export function substituirTexto(novo: string, cursor?: number) {
  if (!view) return;
  view.dispatch({
    changes: { from: 0, to: view.state.doc.length, insert: novo },
    selection: cursor !== undefined ? { anchor: Math.min(cursor, novo.length) } : undefined,
  });
}

/**
 * As trocas que levam o texto ao formatado, uma por pedaço que muda: assim o cursor, as
 * paradas, as dobras e a rolagem ficam com o código deles. `null`: os textos são outros.
 */
export function trocasDoFormato(velho: string, novo: string): { from: number; to: number; insert: string }[] | null {
  const trocas: { from: number; to: number; insert: string }[] = [];
  const branco = /\s/;
  let i = 0;
  let j = 0;
  while (i < velho.length || j < novo.length) {
    if (velho[i] === novo[j]) {
      i++;
      j++;
      continue;
    }
    // os dois recomeçam do espaço em branco: o que difere entre dois sinais é uma troca só
    let de = i;
    let dj = j;
    while (de > 0 && dj > 0 && branco.test(velho[de - 1]) && branco.test(novo[dj - 1])) de--, dj--;
    while (i < velho.length && branco.test(velho[i])) i++;
    while (j < novo.length && branco.test(novo[j])) j++;
    if (velho[i] !== novo[j]) {
      // um `;` ou uma vírgula que o formatador pôs ou tirou
      if (novo[j] && /[;,]/.test(novo[j])) for (j++; j < novo.length && branco.test(novo[j]); ) j++;
      else if (velho[i] && /[;,]/.test(velho[i])) for (i++; i < velho.length && branco.test(velho[i]); ) i++;
      if (velho[i] !== novo[j]) return null;
    }
    // o que os dois pedaços têm igual nas pontas não precisa mudar
    let ate = i;
    let aj = j;
    while (de < ate && dj < aj && velho[de] === novo[dj]) de++, dj++;
    while (de < ate && dj < aj && velho[ate - 1] === novo[aj - 1]) ate--, aj--;
    trocas.push({ from: de, to: ate, insert: novo.slice(dj, aj) });
  }
  return trocas;
}

/** O texto que saiu do formatador: um passo só do desfazer. */
export function aplicarFormato(novo: string) {
  if (!view) return;
  const st = view.state;
  const trocas = trocasDoFormato(st.doc.toString(), novo);
  const cs = trocas && st.changes(trocas);
  if (!cs || cs.apply(st.doc).toString() !== novo) {
    // conta o que não é espaço até o cursor, que o formatador quase nunca muda
    let falta = st.sliceDoc(0, st.selection.main.head).replace(/\s+/g, '').length;
    let pos = 0;
    while (falta > 0 && pos < novo.length) if (/\S/.test(novo[pos++])) falta--;
    view.dispatch({ changes: { from: 0, to: st.doc.length, insert: novo }, selection: { anchor: pos }, scrollIntoView: true, annotations: isolateHistory.of('full') });
    return;
  }
  view.dispatch({ changes: cs, selection: st.selection.map(cs, 1), annotations: isolateHistory.of('full'), userEvent: 'format' });
}

export function irPara(linha: number, coluna?: number, fim?: { linha: number; coluna: number }) {
  if (!view) return;
  const doc = view.state.doc;
  const ini = indiceDe(doc, linha, coluna || 1);
  const ate = fim ? Math.max(ini, indiceDe(doc, fim.linha, fim.coluna)) : ini;
  view.dispatch({ selection: { anchor: ini, head: ate }, effects: EditorView.scrollIntoView(ini, { y: 'center' }) });
  focar();
}

/** Onde cada valor escrito numa instrução está na tela, na ordem do código. */
export function lugaresDosValores(linha: number): [number, number][] {
  if (!view || linha < 1 || linha > view.state.doc.lines) return [];
  const { from } = view.state.doc.line(linha);
  const texto = view.state.doc.sliceString(from, from + 4000);
  const fim = texto.search(/;/);
  const lugares: [number, number][] = [];
  // um nome com número (`v2`) é lido inteiro e fica de fora
  for (const m of texto.slice(texto.indexOf('='), fim < 0 ? undefined : fim).matchAll(/"[^"\n]*"|`[^`\n]*`|[\p{L}_][\p{L}\d_]*|-?\d+(?:\.\d+)?/gu)) {
    if (/^[\p{L}_]/u.test(m[0])) continue;
    const p = view.coordsAtPos(from + texto.indexOf('=') + m.index + Math.floor(m[0].length / 2));
    if (!p) return [];
    lugares.push([p.left, (p.top + p.bottom) / 2]);
  }
  return lugares;
}

export function destacarLinha(linha: number | null) {
  if (!view) return;
  const efeitos: StateEffect<unknown>[] = [destacarEfeito.of(linha)];
  if (linha && linha <= view.state.doc.lines) {
    const pos = view.state.doc.line(linha).from;
    efeitos.push(EditorView.scrollIntoView(pos, { y: 'nearest', yMargin: 60 }));
  }
  view.dispatch({ effects: efeitos });
}

const ROTULO_SEV: Record<string, string> = { erro: 'erro', aviso: 'aviso', dica: 'dica' };

/** Texto com `trechos de código` entre crases virando <code>. */
function textoComCodigo(texto: string): DocumentFragment {
  const frag = document.createDocumentFragment();
  texto.split(/(`[^`]+`)/).forEach((parte) => {
    if (!parte) return;
    if (parte.length > 2 && parte.startsWith('`') && parte.endsWith('`')) {
      const c = document.createElement('code');
      c.textContent = parte.slice(1, -1);
      frag.append(c);
    } else frag.append(parte);
  });
  return frag;
}

/** O balão do diagnóstico: um ponto de cor e o nível no alto, o código à direita, a mensagem e a sugestão. */
function corpoDiagnostico(d: Diagnostico): HTMLElement {
  const raiz = document.createElement('div');
  raiz.className = `diag diag-${d.severidade}`;
  const topo = document.createElement('div');
  topo.className = 'diag-topo';
  const ponto = document.createElement('i');
  ponto.className = 'diag-ponto';
  ponto.setAttribute('aria-hidden', 'true');
  const nivel = document.createElement('span');
  nivel.className = 'diag-nivel';
  nivel.textContent = ROTULO_SEV[d.severidade] || d.severidade;
  topo.append(ponto, nivel);
  if (d.codigo) {
    const cod = document.createElement('span');
    cod.className = 'diag-codigo';
    cod.textContent = d.codigo;
    topo.append(cod);
  }
  const msg = document.createElement('p');
  msg.className = 'diag-msg';
  msg.append(textoComCodigo(d.mensagem));
  raiz.append(topo, msg);
  if (d.sugestao) {
    const sug = document.createElement('p');
    sug.className = 'diag-sug';
    const rot = document.createElement('span');
    rot.textContent = 'Sugestão';
    sug.append(rot, textoComCodigo(d.sugestao));
    raiz.append(sug);
  }
  return raiz;
}

// A linha que ainda está sendo escrita não é um erro: `var x = ` só fica vermelha se a
// pessoa parar nela, terminar com `;` ou sair dali.
const PAUSA_NA_LINHA = 1500;
let ultimaTecla = 0;
let seguros: { ds: Diagnostico[]; linha: number; relogio: ReturnType<typeof setTimeout> } | null = null;

function aindaEscrevendo(d: Diagnostico) {
  if (!view || Date.now() - ultimaTecla >= PAUSA_NA_LINHA) return false;
  const { doc, selection } = view.state;
  const l = doc.lineAt(selection.main.head);
  if (doc.sliceString(selection.main.head, l.to).replace(/[)\]};\s]/g, '') || /[;{}]\s*$/.test(doc.sliceString(l.from, selection.main.head))) return false;
  if (d.linha === l.number) return true;
  // o que falta nesta linha às vezes só é notado na de baixo
  let n = l.number + 1;
  while (n < doc.lines && !doc.line(n).text.trim()) n++;
  return d.linha === n && /^E1/.test(d.codigo);
}

function soltarErros(u: { docChanged: boolean; state: EditorState }) {
  if (!seguros || (!u.docChanged && u.state.doc.lineAt(u.state.selection.main.head).number === seguros.linha)) return;
  const { ds, relogio } = seguros;
  clearTimeout(relogio);
  seguros = null;
  // com o texto mudado, a próxima verificação já vem
  if (!u.docChanged) queueMicrotask(() => marcarDiagnosticos(ds));
}

/** Mostra no editor os diagnósticos do arquivo aberto. */
export function mostrarDiagnosticos(ds: Diagnostico[]) {
  if (seguros) clearTimeout(seguros.relogio);
  seguros = null;
  if (!view) return;
  const agora = ds.filter((d) => !aindaEscrevendo(d));
  marcarDiagnosticos(agora);
  if (agora.length === ds.length) return;
  const relogio = setTimeout(() => {
    seguros = null;
    marcarDiagnosticos(ds);
  }, ultimaTecla + PAUSA_NA_LINHA - Date.now());
  seguros = { ds, linha: view.state.doc.lineAt(view.state.selection.main.head).number, relogio };
}

function marcarDiagnosticos(ds: Diagnostico[]) {
  if (!view) return;
  const doc = view.state.doc;
  const cm: DiagCM[] = [];
  const porLinha = new Map<number, Marca>();
  for (const d of ds) {
    if (!d.linha) continue;
    const from = indiceDe(doc, d.linha, d.coluna);
    let to = d.fim ? indiceDe(doc, d.fim.linha, d.fim.coluna) : from + 1;
    if (to <= from) to = Math.min(from + 1, doc.length);
    const sev = d.severidade === 'erro' ? 'error' : d.severidade === 'aviso' ? 'warning' : 'info';
    const acoes = /^[EWD]\d{4}$/.test(d.codigo) && ganchos
      ? [{ name: 'Explicar', apply: () => ganchos?.explicar(d.codigo) }]
      : undefined;
    cm.push({
      markClass: CLASSE_DO_CODIGO[d.codigo],
      from,
      to: Math.max(from, to),
      severity: sev,
      message: d.mensagem + (d.sugestao ? `\nSugestão: ${d.sugestao}` : ''),
      renderMessage: () => corpoDiagnostico(d),
      actions: acoes,
    });
    if (d.severidade === 'dica') continue;
    const atual = porLinha.get(d.linha);
    if (!atual || PESO[d.severidade] > PESO[atual.severidade]) porLinha.set(d.linha, { linha: d.linha, severidade: d.severidade, texto: d.mensagem });
  }
  const tr = setDiagnostics(view.state, cm);
  view.dispatch({ ...tr, effects: [...(Array.isArray(tr.effects) ? tr.effects : tr.effects ? [tr.effects] : []), marcasEfeito.of([...porLinha.values()])] });
}

/** Põe o cursor no código. No telefone não: abriria o teclado em cima do que a pessoa está lendo. */
export function focar() {
  if (!ehTelefone()) view?.focus();
}

/** Escreve um sinal no cursor como se viesse do teclado: fecha os pares e pede as sugestões. */
export function digitar(sinal: string) {
  if (!view) return;
  const v = view;
  v.focus();
  const { from, to } = v.state.selection.main;
  const inserir = () => v.state.update(v.state.replaceSelection(sinal), { userEvent: 'input.type', scrollIntoView: true });
  if (!v.state.facet(EditorView.inputHandler).some((f) => f(v, from, to, sinal, inserir))) v.dispatch(inserir());
}

/** Aperta uma tecla que o teclado do celular não tem (Tab, setas), com os atalhos do editor valendo. */
export function apertar(tecla: string) {
  if (!view) return;
  view.focus();
  runScopeHandlers(view, new KeyboardEvent('keydown', { key: tecla, bubbles: true, cancelable: true }), 'editor');
}

export function desfazer() {
  if (!view) return;
  view.focus();
  undo(view);
}

/** Shift+F12: todos os usos do nome sob o cursor, no painel de baixo. */
export function encontrarUsos() {
  if (view) acoesDoEditor.encontrarUsos(view);
}

/** Ctrl+. ou Alt+Enter: as correções da linha do cursor. */
export function corrigirAqui() {
  if (view) acoesDoEditor.corrigir(view);
}

/** Envolver com, Refatorar e Gerar, como os atalhos do editor. */
export function acoesAqui(modo: ModoAcoes) {
  if (view) acoesDoEditor.acoes(view, modo);
}

/** Ctrl+F6: mudar a assinatura da função no cursor. */
export function mudarAssinaturaAqui() {
  if (view) acoesDoEditor.mudarAssinatura(view);
}

/** Ctrl+Alt+B: ir para a implementação do nome sob o cursor. */
export function irParaImplementacao() {
  if (view) acoesDoEditor.implementacao(view);
}

/** Ctrl+H e Ctrl+Alt+H: hierarquia de tipos ou de chamadas do nome sob o cursor. */
export function abrirHierarquia(modo: ModoHierarquia) {
  if (view) acoesDoProjeto.hierarquia(view, modo);
}

/** Ctrl+Shift+F e Ctrl+Shift+R: buscar (e substituir) em todos os arquivos do projeto. */
export function buscarEmArquivos(substituir: boolean) {
  if (view) acoesDoProjeto.buscar(view, substituir);
}

/** Aplica uma edição do servidor de linguagem (WorkspaceEdit) no projeto; devolve quantas trocas. */
export function aplicarEdicaoDoServidor(edit: any): number {
  if (!view) return 0;
  const n = aplicarEdicao(view, trocasDaEdicao(edit));
  view.focus();
  return n;
}

/** Posição do cursor no protocolo (linha e coluna de 0). */
export function cursorLsp() {
  if (!view) return { line: 0, character: 0 };
  return paraLsp(view.state.doc, view.state.selection.main.head);
}

export { ligarDicasNoCodigo, ligarMudarAssinatura, type ModoAcoes } from './recursos';
export type { Flutuante } from './selecao';
export { definirTrechos } from './semantica';

export { ligarSemantica, definirAvaliador, mudancasDe, type Semantica, type TrocaLsp, type IntervaloLsp } from './semantica';
