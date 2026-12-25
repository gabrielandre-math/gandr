// O que o servidor de linguagem já sabe, mostrado no editor como num IDE
// profissional: realce pelo significado (campo, parâmetro, constante, classe,
// interface), dicas no código com o tipo de `var` e o nome do parâmetro,
// Alt+Enter com as correções e a lâmpada na calha, Shift+F12 (ou Alt+F7) com
// todos os usos num painel e os usos do nome sob o cursor destacados.
// Nenhuma regra da linguagem mora aqui: este arquivo só pede e desenha.
import { teclaCtrl } from '../util';
import { Prec, RangeSet, RangeSetBuilder, StateEffect, StateField, type EditorState, type Extension, type StateEffectType, type Text } from '@codemirror/state';
import {
  Decoration, EditorView, GutterMarker, ViewPlugin, WidgetType, gutter, keymap, showPanel, showTooltip,
  type DecorationSet, type Panel, type Tooltip, type ViewUpdate,
} from '@codemirror/view';
import { forEachDiagnostic } from '@codemirror/lint';
import { avisar, comecarRenomear, consultar, deLsp, fonteSemantica, mudancasDe, paraLsp, type IntervaloLsp, type TrocaLsp } from './semantica';

// ----- realce pelo significado ------------------------------------------------------------------

/** A mesma ordem da legenda do servidor (TIPOS_DE_TOKEN em lsp/recursos.rs). */
const CLASSE_DO_TIPO = ['mod', 'cls', 'enum', 'itf', 'reg', 'par', 'var', 'cam', 'mem', 'fun', 'met'];

const marcasDeToken = new Map<number, Decoration>();
function marcaDeToken(tipo: number, mods: number) {
  const chave = tipo * 8 + (mods & 7);
  let m = marcasDeToken.get(chave);
  if (!m) {
    let classe = `cm-s cm-s-${CLASSE_DO_TIPO[tipo] || 'var'}`;
    if (mods & 1) classe += ' cm-s-decl';
    if (mods & 2) classe += ' cm-s-const';
    if (mods & 4) classe += ' cm-s-lib';
    m = Decoration.mark({ class: classe });
    marcasDeToken.set(chave, m);
  }
  return m;
}

/** Os tokens do protocolo (grupos de 5 números relativos) como marcas do CodeMirror. */
export function decodificarTokens(doc: Text, dados: number[]): DecorationSet {
  const b = new RangeSetBuilder<Decoration>();
  let linha = 0;
  let coluna = 0;
  let ultimo = -1;
  for (let i = 0; i + 4 < dados.length; i += 5) {
    if (dados[i]) {
      linha += dados[i];
      coluna = dados[i + 1];
    } else coluna += dados[i + 1];
    if (linha >= doc.lines) break;
    const l = doc.line(linha + 1);
    const de = l.from + coluna;
    const ate = Math.min(l.to, de + dados[i + 2]);
    if (de >= ate || de < ultimo) continue;
    b.add(de, ate, marcaDeToken(dados[i + 3], dados[i + 4]));
    ultimo = ate;
  }
  return b.finish();
}

const tokensEfeito = StateEffect.define<DecorationSet>();
const campoTokens = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(d, tr) {
    for (const e of tr.effects) if (e.is(tokensEfeito)) return e.value;
    return tr.docChanged ? d.map(tr.changes) : d;
  },
  provide: (f) => EditorView.decorations.from(f),
});

// ----- dicas no código --------------------------------------------------------------------------

class DicaNoCodigo extends WidgetType {
  constructor(readonly texto: string, readonly parametro: boolean, readonly esquerda: boolean, readonly direita: boolean) {
    super();
  }
  eq(o: DicaNoCodigo) {
    return o.texto === this.texto && o.parametro === this.parametro && o.esquerda === this.esquerda && o.direita === this.direita;
  }
  toDOM() {
    const s = document.createElement('span');
    s.className = `cm-dica-codigo${this.parametro ? ' cm-dica-parametro' : ' cm-dica-tipo'}${this.esquerda ? ' esq' : ''}${this.direita ? ' dir' : ''}`;
    s.textContent = this.texto;
    s.setAttribute('aria-hidden', 'true');
    return s;
  }
  ignoreEvent() {
    return true;
  }
}

function textoDaDica(r: any): string {
  if (typeof r.label === 'string') return r.label;
  if (Array.isArray(r.label)) return r.label.map((p: any) => p?.value ?? '').join('');
  return '';
}

export function decorarDicas(doc: Text, lista: any[]): DecorationSet {
  const itens: { pos: number; deco: Decoration }[] = [];
  for (const r of lista) {
    if (!r?.position) continue;
    const texto = textoDaDica(r);
    if (!texto) continue;
    const pos = deLsp(doc, r.position);
    const w = new DicaNoCodigo(texto, r.kind === 2, !!r.paddingLeft, !!r.paddingRight);
    itens.push({ pos, deco: Decoration.widget({ widget: w, side: r.kind === 2 ? -1 : 1 }) });
  }
  itens.sort((a, b) => a.pos - b.pos);
  return Decoration.set(itens.map((i) => i.deco.range(i.pos)), true);
}

const dicasEfeito = StateEffect.define<DecorationSet>();
const campoDicas = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(d, tr) {
    for (const e of tr.effects) if (e.is(dicasEfeito)) return e.value;
    if (!tr.docChanged || d === Decoration.none) return d;
    // As dicas das linhas que mudaram saem até a resposta nova chegar: uma dica velha mente.
    const mudadas: [number, number][] = [];
    tr.changes.iterChangedRanges((_a, _b, de, ate) => {
      mudadas.push([tr.state.doc.lineAt(de).from, tr.state.doc.lineAt(ate).to]);
    });
    return d.map(tr.changes).update({ filter: (de) => !mudadas.some(([a, b]) => de >= a && de <= b) });
  },
  provide: (f) => EditorView.decorations.from(f),
});

let dicasLigadas = true;
const vistas = new Set<EditorView>();

/** Liga ou desliga as dicas no código (Preferências, Editor). */
export function ligarDicasNoCodigo(ligadas: boolean) {
  if (dicasLigadas === ligadas) return;
  dicasLigadas = ligadas;
  for (const v of vistas) {
    if (ligadas) v.plugin(pedidos)?.agendar(0);
    else v.dispatch({ effects: dicasEfeito.of(Decoration.none) });
  }
}

// ----- os pedidos ao núcleo, com espera depois da última tecla ---------------------------------

const ESPERA_TOKENS = 220;
const ESPERA_USOS = 320;

const pedidos = ViewPlugin.fromClass(
  class {
    relogio: ReturnType<typeof setTimeout> | undefined;
    relogioUsos: ReturnType<typeof setTimeout> | undefined;
    tentativas = 0;
    vivo = true;
    constructor(readonly view: EditorView) {
      vistas.add(view);
      this.agendar(0);
      setTimeout(() => this.vivo && sincronizarPainel(view), 0);
    }
    update(u: ViewUpdate) {
      if (u.docChanged) {
        this.tentativas = 0;
        this.agendar(ESPERA_TOKENS);
      }
      if (u.docChanged || u.selectionSet) this.agendarUsos();
    }
    agendar(ms: number) {
      clearTimeout(this.relogio);
      this.relogio = setTimeout(() => void this.pedir(), ms);
    }
    async pedir() {
      const v = this.view;
      if (!this.vivo || !fonteSemantica()) return;
      const doc = v.state.doc;
      const texto = doc.toString();
      const fim = paraLsp(doc, doc.length);
      const [tokens, dicas] = await Promise.all([
        consultar(texto, 'textDocument/semanticTokens/full', {}),
        dicasLigadas ? consultar(texto, 'textDocument/inlayHint', { range: { start: { line: 0, character: 0 }, end: fim } }) : null,
      ]);
      if (!this.vivo || v.state.doc !== doc) return;
      if (tokens === null && this.tentativas < 40) {
        // o núcleo ainda está carregando: tenta de novo daqui a pouco
        this.tentativas++;
        this.agendar(700);
        return;
      }
      const efeitos: StateEffect<unknown>[] = [];
      const dados: number[] = Array.isArray(tokens?.data) ? tokens.data : [];
      // Com erro de sintaxe o servidor não tem árvore: fica o realce de antes, deslocado.
      if (dados.length || v.state.field(campoTokens) === Decoration.none) efeitos.push(tokensEfeito.of(decodificarTokens(doc, dados)));
      if (dicasLigadas && Array.isArray(dicas)) efeitos.push(dicasEfeito.of(decorarDicas(doc, dicas)));
      if (efeitos.length) v.dispatch({ effects: efeitos });
    }
    agendarUsos() {
      clearTimeout(this.relogioUsos);
      const v = this.view;
      if (v.state.field(campoUsosCursor).marcas !== Decoration.none) return;
      this.relogioUsos = setTimeout(() => void this.pedirUsos(), ESPERA_USOS);
    }
    async pedirUsos() {
      const v = this.view;
      const sel = v.state.selection.main;
      if (!this.vivo || !sel.empty || !fonteSemantica()) return;
      const palavra = v.state.wordAt(sel.head);
      if (!palavra || !/^[\p{L}_]/u.test(v.state.sliceDoc(palavra.from, palavra.to))) return;
      const doc = v.state.doc;
      const r = await consultar(doc.toString(), 'textDocument/references', { position: paraLsp(doc, sel.head), context: { includeDeclaration: true } });
      if (!this.vivo || v.state.doc !== doc || !Array.isArray(r)) return;
      const ativo = fonteSemantica()?.ativo();
      const trechos: { de: number; ate: number }[] = [];
      for (const l of r) {
        if (!l?.range || (l.uri && l.uri !== ativo)) continue;
        const de = deLsp(doc, l.range.start);
        const ate = deLsp(doc, l.range.end);
        if (ate > de) trechos.push({ de, ate });
      }
      const cursor = v.state.selection.main.head;
      if (!trechos.some((t) => t.de <= cursor && cursor <= t.ate)) return;
      trechos.sort((a, b) => a.de - b.de);
      const b = new RangeSetBuilder<Decoration>();
      let ultimo = -1;
      for (const t of trechos) if (t.de >= ultimo) {
        b.add(t.de, t.ate, marcaUso);
        ultimo = t.ate;
      }
      v.dispatch({ effects: usosCursorEfeito.of({ de: palavra.from, ate: palavra.to, marcas: b.finish() }) });
    }
    destroy() {
      this.vivo = false;
      vistas.delete(this.view);
      clearTimeout(this.relogio);
      clearTimeout(this.relogioUsos);
    }
  },
);

// ----- usos do nome sob o cursor ----------------------------------------------------------------

const marcaUso = Decoration.mark({ class: 'cm-uso' });
interface UsosCursor {
  de: number;
  ate: number;
  marcas: DecorationSet;
}
const SEM_USOS: UsosCursor = { de: 0, ate: 0, marcas: Decoration.none };
const usosCursorEfeito = StateEffect.define<UsosCursor>();
const campoUsosCursor = StateField.define<UsosCursor>({
  create: () => SEM_USOS,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(usosCursorEfeito)) return e.value;
    if (v.marcas === Decoration.none) return v;
    if (tr.docChanged) return SEM_USOS;
    const s = tr.state.selection.main;
    return tr.selection && (!s.empty || s.head < v.de || s.head > v.ate) ? SEM_USOS : v;
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.marcas),
});

// ----- encontrar usos (Shift+F12 ou Alt+F7) -----------------------------------------------------

export interface UsoEncontrado {
  arquivo: string;
  trecho: IntervaloLsp;
  linha: number;
  coluna: number;
  antes: string;
  nome: string;
  depois: string;
}

interface BuscaDeUsos {
  nome: string;
  itens: UsoEncontrado[];
  escolhido: number;
  /** O que a lista conta, no singular e no plural (padrão: uso e usos). */
  conta?: [string, string];
}

let painelAberto: BuscaDeUsos | null = null;
const usosEfeito = StateEffect.define<BuscaDeUsos | null>();
const campoPainelUsos = StateField.define<BuscaDeUsos | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(usosEfeito)) return e.value;
    return v;
  },
  provide: (f) => showPanel.from(f, (b) => (b ? (view) => painelUsos(view, b) : null)),
});

/** O painel de usos é um só para o projeto: segue o aluno quando ele troca de arquivo. */
function sincronizarPainel(view: EditorView) {
  const aqui = view.state.field(campoPainelUsos);
  if (aqui !== painelAberto) view.dispatch({ effects: usosEfeito.of(painelAberto) });
}

/** A linha do uso cortada em volta do nome, para caber no painel. */
function previa(texto: string, trecho: IntervaloLsp) {
  const linhas = texto.split('\n');
  const linha = linhas[trecho.start.line] ?? '';
  const ini = trecho.start.character;
  const fim = trecho.end.line === trecho.start.line ? trecho.end.character : linha.length;
  let antes = linha.slice(0, ini).replace(/^\s+/, '');
  if (antes.length > 60) antes = `…${antes.slice(-58)}`;
  let depois = linha.slice(fim);
  if (depois.length > 80) depois = `${depois.slice(0, 78)}…`;
  return { antes, nome: linha.slice(ini, fim), depois };
}

/** Os usos que o servidor achou, com a linha de cada um, agrupados por arquivo (o aberto primeiro). */
export function montarUsos(lista: any[], ativo: string, textoAtivo: string, textoDe: (nome: string) => string | null): UsoEncontrado[] {
  const textos = new Map<string, string | null>([[ativo, textoAtivo]]);
  const itens: UsoEncontrado[] = [];
  for (const l of lista) {
    if (!l?.range?.start) continue;
    const arquivo = String(l.uri || ativo);
    if (!textos.has(arquivo)) textos.set(arquivo, textoDe(arquivo));
    const texto = textos.get(arquivo) ?? '';
    itens.push({ arquivo, trecho: l.range, linha: l.range.start.line + 1, coluna: l.range.start.character + 1, ...previa(texto, l.range) });
  }
  const ordemArquivo = (a: string) => (a === ativo ? '' : a);
  itens.sort((a, b) => ordemArquivo(a.arquivo).localeCompare(ordemArquivo(b.arquivo)) || a.linha - b.linha || a.coluna - b.coluna);
  return itens.filter((u, i) => i === 0 || u.arquivo !== itens[i - 1].arquivo || u.linha !== itens[i - 1].linha || u.coluna !== itens[i - 1].coluna);
}

function irParaUso(view: EditorView, u: UsoEncontrado) {
  const f = fonteSemantica();
  if (!f) return;
  if (u.arquivo === f.ativo()) {
    const de = deLsp(view.state.doc, u.trecho.start);
    const ate = deLsp(view.state.doc, u.trecho.end);
    view.dispatch({ selection: { anchor: de, head: ate }, effects: EditorView.scrollIntoView(de, { y: 'center' }) });
  } else f.abrirEm(u.arquivo, u.trecho);
}

function painelUsos(view: EditorView, b: BuscaDeUsos): Panel {
  const dom = document.createElement('section');
  dom.className = 'sem-usos';
  const [um, varios] = b.conta ?? ['uso', 'usos'];
  const rotulo = `${varios[0].toUpperCase()}${varios.slice(1)} de ${b.nome}`;
  dom.setAttribute('aria-label', rotulo);
  const topo = document.createElement('header');
  topo.className = 'sem-usos-topo';
  const titulo = document.createElement('h3');
  const arquivos = new Set(b.itens.map((u) => u.arquivo)).size;
  titulo.append(`${b.itens.length} ${b.itens.length === 1 ? um : varios} de `);
  const cod = document.createElement('code');
  cod.textContent = b.nome;
  titulo.append(cod);
  if (arquivos > 1) titulo.append(` em ${arquivos} arquivos`);
  const dica = document.createElement('span');
  dica.className = 'sem-usos-dica';
  dica.textContent = 'Use as setas para escolher, Enter para abrir e Esc para fechar';
  const fechar = document.createElement('button');
  fechar.type = 'button';
  fechar.className = 'sem-usos-fechar';
  fechar.setAttribute('aria-label', `Fechar a lista de ${varios}`);
  fechar.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8"/></svg>';
  topo.append(titulo, dica, fechar);
  const lista = document.createElement('div');
  lista.className = 'sem-usos-lista';
  lista.tabIndex = 0;
  lista.setAttribute('role', 'listbox');
  lista.setAttribute('aria-label', rotulo);
  const linhas: HTMLElement[] = [];
  let grupo = '';
  b.itens.forEach((u, i) => {
    if (u.arquivo !== grupo) {
      grupo = u.arquivo;
      const g = document.createElement('div');
      g.className = 'sem-usos-arquivo';
      const n = b.itens.filter((x) => x.arquivo === grupo).length;
      g.textContent = grupo;
      const q = document.createElement('span');
      q.textContent = String(n);
      g.append(q);
      lista.append(g);
    }
    const el = document.createElement('div');
    el.className = 'sem-usos-item';
    el.setAttribute('role', 'option');
    el.id = `sem-uso-${i}`;
    const pos = document.createElement('span');
    pos.className = 'sem-usos-pos';
    pos.textContent = `${u.linha}:${u.coluna}`;
    const cod2 = document.createElement('code');
    const marca = document.createElement('mark');
    marca.textContent = u.nome;
    cod2.append(u.antes, marca, u.depois);
    el.append(pos, cod2);
    el.addEventListener('mousedown', (e) => {
      e.preventDefault();
      escolher(i);
      irParaUso(view, u);
    });
    linhas.push(el);
    lista.append(el);
  });
  dom.append(topo, lista);
  const escolher = (i: number) => {
    linhas[b.escolhido]?.removeAttribute('aria-selected');
    b.escolhido = Math.max(0, Math.min(i, linhas.length - 1));
    const el = linhas[b.escolhido];
    if (!el) return;
    el.setAttribute('aria-selected', 'true');
    lista.setAttribute('aria-activedescendant', el.id);
    el.scrollIntoView?.({ block: 'nearest' });
  };
  const fecharPainel = () => {
    painelAberto = null;
    view.dispatch({ effects: usosEfeito.of(null) });
    view.focus();
  };
  fechar.addEventListener('click', fecharPainel);
  lista.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown') escolher(b.escolhido + 1);
    else if (e.key === 'ArrowUp') escolher(b.escolhido - 1);
    else if (e.key === 'Home') escolher(0);
    else if (e.key === 'End') escolher(linhas.length - 1);
    else if (e.key === 'PageDown') escolher(b.escolhido + 10);
    else if (e.key === 'PageUp') escolher(b.escolhido - 10);
    else if (e.key === 'Enter') {
      const u = b.itens[b.escolhido];
      if (u) {
        irParaUso(view, u);
        if (u.arquivo === fonteSemantica()?.ativo()) view.focus();
      }
    } else if (e.key === 'Escape') fecharPainel();
    else return;
    e.preventDefault();
    e.stopPropagation();
  });
  return {
    dom,
    top: false,
    mount: () => {
      escolher(b.escolhido);
      if (!painelFocado) return;
      painelFocado = false;
      lista.focus();
    },
  };
}

let painelFocado = false;

async function encontrarUsos(view: EditorView) {
  const f = fonteSemantica();
  if (!f) return false;
  const pos = view.state.selection.main.head;
  const palavra = view.state.wordAt(pos);
  const doc = view.state.doc;
  const texto = doc.toString();
  const r = await consultar(texto, 'textDocument/references', { position: paraLsp(doc, pos), context: { includeDeclaration: true } });
  if (!Array.isArray(r) || !r.length) {
    avisar(view, 'Nenhum uso encontrado aqui.');
    return true;
  }
  const itens = montarUsos(r, f.ativo(), texto, (n) => f.textoDe(n));
  const nome = palavra ? view.state.sliceDoc(palavra.from, palavra.to) : itens[0]?.nome || '';
  const daqui = itens.findIndex((u) => u.arquivo === f.ativo() && deLsp(doc, u.trecho.start) <= pos && pos <= deLsp(doc, u.trecho.end));
  painelAberto = { nome, itens, escolhido: Math.max(0, daqui) };
  painelFocado = true;
  view.dispatch({ effects: usosEfeito.of(painelAberto) });
  return true;
}

/** Ctrl+Alt+B: as classes que estendem ou implementam o tipo, ou os métodos que sobrescrevem o do cursor. */
async function irParaImplementacao(view: EditorView) {
  const f = fonteSemantica();
  if (!f) return false;
  const pos = view.state.selection.main.head;
  const palavra = view.state.wordAt(pos);
  const doc = view.state.doc;
  const texto = doc.toString();
  const r = await consultar(texto, 'textDocument/implementation', { position: paraLsp(doc, pos) });
  if (!Array.isArray(r) || !r.length) {
    avisar(view, 'Nenhuma implementação encontrada para este nome.');
    return true;
  }
  const itens = montarUsos(r, f.ativo(), texto, (n) => f.textoDe(n));
  if (itens.length === 1) {
    irParaUso(view, itens[0]);
    return true;
  }
  const nome = palavra ? view.state.sliceDoc(palavra.from, palavra.to) : '';
  painelAberto = { nome, itens, escolhido: 0, conta: ['implementação', 'implementações'] };
  painelFocado = true;
  view.dispatch({ effects: usosEfeito.of(painelAberto) });
  return true;
}

// ----- Alt+Enter: correções rápidas, refatorações e a lâmpada ------------------------------------

export interface Correcao {
  titulo: string;
  preferida: boolean;
  /** O tipo do protocolo: quickfix, refactor.extract, source.generate... */
  tipo: string;
  trocas: Map<string, TrocaLsp[]>;
  /** Ação que pede mais do que trocas (o diálogo de mudar assinatura). */
  comando?: { command: string; arguments: any[] };
  /** Onde o cursor fica depois de aplicar (no texto novo). */
  selecao?: IntervaloLsp;
  /** Depois de aplicar, já abre o renomear no nome selecionado. */
  renomear?: boolean;
}

/** Que pedido fez o menu: muda os tipos pedidos e o texto quando não há nada. */
export type ModoAcoes = 'correcoes' | 'envolver' | 'refatorar' | 'gerar';

const MODOS: Record<ModoAcoes, { tipos: string[]; vazio: string; rotulo: string }> = {
  correcoes: { tipos: ['quickfix', 'refactor.extract', 'refactor.inline', 'refactor.rewrite'], vazio: 'Nenhuma correção ou refatoração aqui.', rotulo: 'Correções e refatorações' },
  envolver: { tipos: ['refactor.surround'], vazio: 'Selecione as linhas que você quer envolver.', rotulo: 'Envolver com' },
  refatorar: { tipos: ['refactor'], vazio: 'Nenhuma refatoração aqui.', rotulo: 'Refatorar' },
  gerar: { tipos: ['source.generate'], vazio: 'Nada para gerar aqui. Coloque o cursor dentro de uma classe.', rotulo: 'Gerar' },
};

interface MenuCorrecoes {
  pos: number;
  itens: Correcao[];
  escolhido: number;
  rotulo: string;
}

const ehCorrecao = (c: Correcao) => !c.tipo || c.tipo === 'quickfix' || c.tipo.startsWith('quickfix.');

const menuEfeito = StateEffect.define<MenuCorrecoes | null>();
const campoMenu = StateField.define<MenuCorrecoes | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(menuEfeito)) return e.value;
    if (v && (tr.docChanged || tr.selection)) return null;
    return v;
  },
  provide: (f) => showTooltip.from(f, (m) => (m ? tooltipMenu(m) : null)),
});

function tooltipMenu(m: MenuCorrecoes): Tooltip {
  return {
    pos: m.pos,
    above: false,
    create(view) {
      const dom = document.createElement('div');
      dom.className = 'sem-correcoes';
      dom.setAttribute('role', 'menu');
      dom.setAttribute('aria-label', m.rotulo);
      m.itens.forEach((c, i) => {
        // as correções ficam em cima; uma linha fina separa as refatorações
        if (i > 0 && ehCorrecao(m.itens[i - 1]) && !ehCorrecao(c)) {
          const linha = document.createElement('div');
          linha.className = 'sem-correcoes-divisa';
          linha.setAttribute('role', 'separator');
          dom.append(linha);
        }
        const el = document.createElement('div');
        el.className = 'sem-correcao';
        el.setAttribute('role', 'menuitem');
        if (i === m.escolhido) el.setAttribute('aria-selected', 'true');
        el.textContent = c.titulo.replace(/`/g, '');
        el.addEventListener('mousedown', (e) => {
          e.preventDefault();
          void aplicarCorrecao(view, c);
        });
        dom.append(el);
      });
      return { dom };
    },
  };
}

/** As trocas de uma edição do protocolo agrupadas por arquivo. */
export function trocasDaEdicao(edit: any): Map<string, TrocaLsp[]> {
  const trocas = new Map<string, TrocaLsp[]>();
  for (const [nome, t] of Object.entries(edit?.changes || {})) trocas.set(nome, t as TrocaLsp[]);
  for (const d of edit?.documentChanges || []) {
    if (d?.textDocument?.uri && Array.isArray(d.edits)) trocas.set(d.textDocument.uri, [...(trocas.get(d.textDocument.uri) || []), ...d.edits]);
  }
  return trocas;
}

/** As ações do protocolo: correções primeiro (a preferida antes), depois as refatorações na ordem do servidor. */
export function lerCorrecoes(lista: any[]): Correcao[] {
  const v: Correcao[] = [];
  for (const a of lista) {
    if (!a?.title) continue;
    const trocas = trocasDaEdicao(a.edit);
    const comando = a.command && typeof a.command.command === 'string' ? { command: a.command.command, arguments: Array.isArray(a.command.arguments) ? a.command.arguments : [] } : undefined;
    if (!trocas.size && !comando) continue;
    v.push({
      titulo: String(a.title),
      preferida: !!a.isPreferred,
      tipo: typeof a.kind === 'string' ? a.kind : 'quickfix',
      trocas,
      comando,
      selecao: a.gandr?.selecao?.start ? a.gandr.selecao : undefined,
      renomear: !!a.gandr?.renomear,
    });
  }
  const peso = (c: Correcao) => (ehCorrecao(c) ? (c.preferida ? 0 : 1) : 2);
  const vistos = new Set<string>();
  return v
    .map((c, i) => [c, i] as const)
    .sort((x, y) => peso(x[0]) - peso(y[0]) || x[1] - y[1])
    .map(([c]) => c)
    .filter((c) => !vistos.has(c.titulo) && !!vistos.add(c.titulo));
}

type AbrirAssinatura = (posicao: { line: number; character: number }) => void;
let abrirAssinatura: AbrirAssinatura | null = null;

/** Quem abre o diálogo de mudar assinatura (a interface liga ao montar). */
export function ligarMudarAssinatura(f: AbrirAssinatura | null) {
  abrirAssinatura = f;
}

/** Aplica as trocas de uma edição: o arquivo aberto no editor, os outros pela fonte. */
export function aplicarEdicao(view: EditorView, trocas: Map<string, TrocaLsp[]>, userEvent = 'input.refatorar') {
  const f = fonteSemantica();
  if (!f) return 0;
  const ativo = f.ativo();
  let total = 0;
  for (const [nome, t] of trocas) {
    total += t.length;
    if (nome === ativo) view.dispatch({ changes: mudancasDe(view.state.doc, t), userEvent, scrollIntoView: true });
    else f.editarArquivo(nome, t);
  }
  return total;
}

async function aplicarCorrecao(view: EditorView, c: Correcao) {
  view.dispatch({ effects: menuEfeito.of(null) });
  if (!fonteSemantica()) return;
  if (c.comando) {
    if (c.comando.command === 'gandr.mudarAssinatura' && abrirAssinatura) {
      const pos = c.comando.arguments[1];
      abrirAssinatura(pos?.line !== undefined ? pos : paraLsp(view.state.doc, view.state.selection.main.head));
    }
    return;
  }
  aplicarEdicao(view, c.trocas, ehCorrecao(c) ? 'input.corrigir' : 'input.refatorar');
  if (c.selecao) {
    const doc = view.state.doc;
    const de = deLsp(doc, c.selecao.start);
    const ate = deLsp(doc, c.selecao.end);
    view.dispatch({ selection: { anchor: de, head: ate }, scrollIntoView: true });
  }
  view.focus();
  if (c.renomear) await comecarRenomear(view);
}

async function pedirAcoes(view: EditorView, tipos: string[], soCursor = false): Promise<Correcao[] | null> {
  const doc = view.state.doc;
  const s = view.state.selection.main;
  const de = soCursor ? s.head : s.from;
  const ate = soCursor ? s.head : s.to;
  const r = await consultar(doc.toString(), 'textDocument/codeAction', {
    range: { start: paraLsp(doc, de), end: paraLsp(doc, ate) },
    context: { diagnostics: [], only: tipos, triggerKind: 1 },
  });
  if (view.state.doc !== doc) return null;
  return Array.isArray(r) ? lerCorrecoes(r) : [];
}

export async function abrirAcoes(view: EditorView, modo: ModoAcoes = 'correcoes') {
  if (!fonteSemantica()) return false;
  const { tipos, vazio, rotulo } = MODOS[modo];
  const s = view.state.selection.main;
  const pos = s.head;
  const itens = await pedirAcoes(view, tipos);
  const agora = view.state.selection.main;
  if (itens === null || agora.head !== pos || agora.anchor !== s.anchor) return true;
  if (!itens.length) {
    avisar(view, vazio);
    return true;
  }
  view.dispatch({ effects: menuEfeito.of({ pos: Math.min(s.from, s.to), itens, escolhido: 0, rotulo }) });
  return true;
}

const abrirCorrecoes = (view: EditorView) => abrirAcoes(view, 'correcoes');

/** Ctrl+F6: o diálogo de mudar assinatura da função no cursor. */
function mudarAssinaturaAqui(view: EditorView) {
  if (!fonteSemantica() || !abrirAssinatura) return false;
  abrirAssinatura(paraLsp(view.state.doc, view.state.selection.main.head));
  return true;
}

function moverNoMenu(view: EditorView, passo: number) {
  const m = view.state.field(campoMenu);
  if (!m) return false;
  const n = m.itens.length;
  view.dispatch({ effects: menuEfeito.of({ ...m, escolhido: (m.escolhido + passo + n) % n }) });
  return true;
}

const teclasDoMenu = Prec.highest(
  keymap.of([
    { key: 'ArrowDown', run: (v) => moverNoMenu(v, 1) },
    { key: 'ArrowUp', run: (v) => moverNoMenu(v, -1) },
    {
      key: 'Enter',
      run: (v) => {
        const m = v.state.field(campoMenu);
        if (!m) return false;
        void aplicarCorrecao(v, m.itens[m.escolhido]);
        return true;
      },
    },
    {
      key: 'Escape',
      run: (v) => {
        if (!v.state.field(campoMenu)) return false;
        v.dispatch({ effects: menuEfeito.of(null) });
        return true;
      },
    },
  ]),
);

// A lâmpada aparece na linha do cursor quando há correção para ela.
class Lampada extends GutterMarker {
  toDOM(view: EditorView) {
    const b = document.createElement('span');
    b.className = 'cm-lampada';
    b.title = `Correções (${teclaCtrl}+.)`;
    b.innerHTML =
      '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5.6 10.4c-.9-.8-1.6-1.9-1.6-3.3a4 4 0 0 1 8 0c0 1.4-.7 2.5-1.6 3.3-.4.4-.6.8-.6 1.3v.3H6.2v-.3c0-.5-.2-.9-.6-1.3Z"/><path d="M6.4 14h3.2"/></svg>';
    b.addEventListener('mousedown', (e) => {
      e.preventDefault();
      void abrirCorrecoes(view);
    });
    return b;
  }
}
const lampada = new Lampada();
const lampadaEfeito = StateEffect.define<number | null>();
const campoLampada = StateField.define<RangeSet<GutterMarker>>({
  create: () => RangeSet.empty,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(lampadaEfeito)) return e.value === null ? RangeSet.empty : RangeSet.of([lampada.range(e.value)]);
    if (!v.size || (!tr.docChanged && !tr.selection)) return v;
    const mapeado = v.map(tr.changes);
    const l = tr.state.doc.lineAt(tr.state.selection.main.head).from;
    let fica = false;
    mapeado.between(l, l, (de) => {
      if (de === l) fica = true;
    });
    return fica ? mapeado : RangeSet.empty;
  },
});

const calhaLampada = gutter({
  class: 'cm-calha-lampada',
  markers: (v) => v.state.field(campoLampada),
  initialSpacer: () => lampada,
});

function temDiagnosticoNaLinha(st: EditorState, de: number, ate: number) {
  let tem = false;
  forEachDiagnostic(st, (_d, a, b) => {
    if (a <= ate && b >= de) tem = true;
  });
  return tem;
}

const pedirLampada = ViewPlugin.fromClass(
  class {
    relogio: ReturnType<typeof setTimeout> | undefined;
    vivo = true;
    constructor(readonly view: EditorView) {}
    update(u: ViewUpdate) {
      const linhaMudou = u.state.doc.lineAt(u.state.selection.main.head).number !== u.startState.doc.lineAt(u.startState.selection.main.head).number;
      // os problemas novos chegam como efeito do lint; os efeitos daqui não contam
      const diagnosticos = !u.docChanged && u.transactions.some((t) => t.effects.some((e) => !EFEITOS_PROPRIOS.some((p) => e.is(p))));
      if (u.docChanged || linhaMudou || diagnosticos) this.agendar();
    }
    agendar() {
      clearTimeout(this.relogio);
      this.relogio = setTimeout(() => void this.pedir(), 260);
    }
    async pedir() {
      const v = this.view;
      if (!this.vivo || !fonteSemantica()) return;
      const l = v.state.doc.lineAt(v.state.selection.main.head);
      const temAgora = v.state.field(campoLampada).size > 0;
      if (!temDiagnosticoNaLinha(v.state, l.from, l.to)) {
        if (temAgora) v.dispatch({ effects: lampadaEfeito.of(null) });
        return;
      }
      const itens = await pedirAcoes(v, ['quickfix'], true);
      if (!this.vivo || itens === null || v.state.doc.lineAt(v.state.selection.main.head).from !== l.from) return;
      let ja = false;
      v.state.field(campoLampada).between(l.from, l.from, () => {
        ja = true;
      });
      if (itens.length && !ja) v.dispatch({ effects: lampadaEfeito.of(l.from) });
      else if (!itens.length && temAgora) v.dispatch({ effects: lampadaEfeito.of(null) });
    }
    destroy() {
      this.vivo = false;
      clearTimeout(this.relogio);
    }
  },
);

// ----- montagem ---------------------------------------------------------------------------------

const EFEITOS_PROPRIOS: StateEffectType<any>[] = [lampadaEfeito, tokensEfeito, dicasEfeito, usosCursorEfeito, menuEfeito, usosEfeito];

/** A calha da lâmpada fica antes da calha dos problemas. */
export function calhaDasCorrecoes(): Extension[] {
  return [campoLampada, calhaLampada];
}

export function recursos(): Extension[] {
  return [
    campoTokens,
    campoDicas,
    campoUsosCursor,
    campoPainelUsos,
    campoMenu,
    pedidos,
    pedirLampada,
    teclasDoMenu,
    Prec.high(
      keymap.of([
        // Ctrl+. (Cmd+. no Mac) do VS Code e do Visual Studio, Alt+Enter do Rider
        ...['Alt-Enter', 'Mod-.', 'Ctrl-.'].map((key) => ({ key, run: (v: EditorView) => (fonteSemantica() ? (void abrirCorrecoes(v), true) : false) })),
        { key: 'Shift-F12', run: (v) => (fonteSemantica() ? (void encontrarUsos(v), true) : false) },
        { key: 'Alt-F7', run: (v) => (fonteSemantica() ? (void encontrarUsos(v), true) : false) },
        { key: 'Mod-Alt-t', run: (v) => (fonteSemantica() ? (void abrirAcoes(v, 'envolver'), true) : false) },
        { key: 'Mod-Alt-Shift-t', run: (v) => (fonteSemantica() ? (void abrirAcoes(v, 'refatorar'), true) : false) },
        { key: 'Alt-Insert', run: (v) => (fonteSemantica() ? (void abrirAcoes(v, 'gerar'), true) : false) },
        { key: 'Mod-F6', run: mudarAssinaturaAqui },
        { key: 'Mod-Alt-b', run: (v) => (fonteSemantica() ? (void irParaImplementacao(v), true) : false) },
      ]),
    ),
  ];
}

/** Para a paleta: as ações do editor aberto. */
export const acoesDoEditor = {
  encontrarUsos: (v: EditorView) => void encontrarUsos(v),
  corrigir: (v: EditorView) => void abrirCorrecoes(v),
  acoes: (v: EditorView, modo: ModoAcoes) => void abrirAcoes(v, modo),
  mudarAssinatura: (v: EditorView) => void mudarAssinaturaAqui(v),
  implementacao: (v: EditorView) => void irParaImplementacao(v),
};
