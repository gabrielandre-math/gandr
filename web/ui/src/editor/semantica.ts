// O editor ligado ao servidor de linguagem do Gandr (o mesmo do `gandr lsp`,
// rodando no gandr.wasm no navegador e no núcleo nativo no app de computador):
// sugestões pelo tipo depois do ponto, ajuda de assinatura ao abrir "(",
// explicação ao parar o mouse, ir para a definição (F12 ou Ctrl/Cmd+clique) e
// renomear em todo o projeto (F2). Nenhuma regra da linguagem mora aqui: este
// arquivo só leva o pedido e desenha a resposta.
import { Prec, StateEffect, StateField, type Extension, type Text } from '@codemirror/state';
import { EditorView, hoverTooltip, keymap, showPanel, showTooltip, ViewPlugin, type Panel, type Tooltip, type ViewUpdate } from '@codemirror/view';
import { acceptCompletion, type Completion, type CompletionContext, type CompletionResult } from '@codemirror/autocomplete';
import { completarGandr, TRECHOS } from './gandr';

export interface PosicaoLsp {
  line: number;
  character: number;
}
export interface IntervaloLsp {
  start: PosicaoLsp;
  end: PosicaoLsp;
}
export interface TrocaLsp {
  range: IntervaloLsp;
  newText: string;
}

/** Quem leva os pedidos ao núcleo e mexe nos outros arquivos do projeto. */
export interface Semantica {
  /** Resultado do pedido (null: sem resposta ou o núcleo ainda carregando). */
  consultar(metodo: string, params: object, texto: string): Promise<any>;
  /** Nome do arquivo aberto no editor. */
  ativo(): string;
  /** Abre outro arquivo do projeto com o trecho selecionado. */
  abrirEm(nome: string, trecho: IntervaloLsp): void;
  /** Aplica as trocas num arquivo que não está aberto. */
  editarArquivo(nome: string, trocas: TrocaLsp[]): void;
  /** Texto de outro arquivo do projeto (para mostrar a linha de um uso). */
  textoDe(nome: string): string | null;
}

let fonte: Semantica | null = null;

export function ligarSemantica(s: Semantica | null) {
  fonte = s;
}

/** Quem atende os pedidos agora (null: editor sem o núcleo). */
export const fonteSemantica = () => fonte;

// ----- posições (linha e coluna do protocolo contam de 0, em UTF-16, como o CodeMirror) -----

export function paraLsp(doc: Text, pos: number): PosicaoLsp {
  const l = doc.lineAt(Math.max(0, Math.min(pos, doc.length)));
  return { line: l.number - 1, character: pos - l.from };
}

export function deLsp(doc: Text, p: PosicaoLsp): number {
  const l = doc.line(Math.max(1, Math.min(p.line + 1, doc.lines)));
  return Math.min(l.to, l.from + Math.max(0, p.character));
}

/** As trocas do protocolo como mudanças do CodeMirror, em ordem. */
export function mudancasDe(doc: Text, trocas: TrocaLsp[]) {
  return trocas
    .map((t) => ({ from: deLsp(doc, t.range.start), to: deLsp(doc, t.range.end), insert: t.newText }))
    .sort((a, b) => a.from - b.from || a.to - b.to);
}

const ESPERA_MAXIMA = 1500;

export async function consultar(texto: string, metodo: string, params: object): Promise<any> {
  if (!fonte) return null;
  try {
    return await Promise.race([fonte.consultar(metodo, params, texto), new Promise((ok) => setTimeout(() => ok(null), ESPERA_MAXIMA))]);
  } catch {
    return null;
  }
}

// ----- texto com marcação simples (a documentação vem em markdown) ------------------------------

function trechoComCodigo(texto: string, pai: HTMLElement) {
  for (const parte of texto.split(/(`[^`]+`|\*\*[^*]+\*\*)/)) {
    if (!parte) continue;
    if (parte.length > 2 && parte.startsWith('`') && parte.endsWith('`')) {
      const c = document.createElement('code');
      c.textContent = parte.slice(1, -1);
      pai.append(c);
    } else if (parte.length > 4 && parte.startsWith('**') && parte.endsWith('**')) {
      const b = document.createElement('strong');
      b.textContent = parte.slice(2, -2);
      pai.append(b);
    } else pai.append(parte);
  }
}

export function markdown(md: string): HTMLElement {
  const raiz = document.createElement('div');
  raiz.className = 'sem-doc';
  const partes = md.split(/```[\w-]*\n?([\s\S]*?)```/);
  partes.forEach((parte, i) => {
    if (i % 2 === 1) {
      const pre = document.createElement('pre');
      pre.textContent = parte.replace(/\n$/, '');
      raiz.append(pre);
      return;
    }
    for (const par of parte.split(/\n\s*\n/)) {
      const t = par.trim();
      if (!t || /^-{3,}$/.test(t)) continue;
      const p = document.createElement('p');
      trechoComCodigo(t.replace(/\n/g, ' '), p);
      raiz.append(p);
    }
  });
  return raiz;
}

function textoDoHover(c: any): string {
  if (!c) return '';
  if (typeof c === 'string') return c;
  if (Array.isArray(c)) return c.map(textoDoHover).filter(Boolean).join('\n\n');
  if (typeof c.value === 'string') return c.language ? '```' + c.language + '\n' + c.value + '\n```' : c.value;
  return '';
}

// ----- autocompletar ---------------------------------------------------------------------------

// tipo do item no protocolo -> tipo do CodeMirror (a classe do ícone e a cor)
const TIPOS: Record<number, string> = {
  1: 'text', 2: 'method', 3: 'function', 4: 'function', 5: 'property', 6: 'variable', 7: 'class', 8: 'interface',
  9: 'namespace', 10: 'property', 13: 'enum', 14: 'keyword', 17: 'text', 20: 'enum', 21: 'constant', 22: 'class', 25: 'type',
};
const PESO: Record<number, number> = { 5: 3, 2: 3, 6: 2, 21: 2, 3: 1, 7: 1, 14: -1 };
const ROTULO_TIPO: Record<number, string> = {
  2: 'método', 3: 'função', 4: 'construtor', 5: 'campo', 6: 'variável', 7: 'classe', 8: 'interface', 9: 'módulo',
  13: 'enumeração', 14: 'palavra-chave', 17: 'arquivo', 20: 'variante', 21: 'constante', 22: 'registro', 25: 'tipo',
};

function encurtar(s: string, n = 52) {
  return s.length > n ? s.slice(0, n - 1) + '…' : s;
}

function opcaoDe(i: any): Completion {
  const doc = typeof i.documentation === 'string' ? i.documentation : i.documentation?.value;
  const detalhe = i.detail || ROTULO_TIPO[i.kind];
  return {
    label: i.label,
    type: TIPOS[i.kind] || 'text',
    detail: detalhe ? encurtar(String(detalhe)) : undefined,
    info: doc || (i.detail && String(i.detail).length > 52) ? () => markdown([i.detail ? '`' + i.detail + '`' : '', doc || ''].filter(Boolean).join('\n\n')) : undefined,
    apply: typeof i.insertText === 'string' && i.insertText !== i.label ? i.insertText : undefined,
    boost: PESO[i.kind] ?? 0,
  };
}

const RE_PALAVRA = /[\p{L}_][\p{L}\p{N}_]*/u;

/** O começo da linha termina dentro de um texto entre aspas ou de um comentário? */
function dentroDeTextoOuComentario(antes: string) {
  let aspa = '';
  for (let i = 0; i < antes.length; i++) {
    const c = antes[i];
    if (aspa) {
      if (c === '\\') i++;
      else if (c === aspa) aspa = '';
    } else if (c === '"' || c === "'") aspa = c;
    else if (c === '/' && antes[i + 1] === '/') return true;
  }
  return aspa !== '';
}

/** Sugestões do núcleo, com as do texto como reserva enquanto ele não responde. */
export async function completarSemantico(cx: CompletionContext): Promise<CompletionResult | null> {
  const textual = completarGandr(cx);
  const palavra = cx.matchBefore(RE_PALAVRA);
  const de = palavra ? palavra.from : cx.pos;
  const depoisDoPonto = de > 0 && cx.state.sliceDoc(de - 1, de) === '.' && cx.state.sliceDoc(de - 2, de) !== '..';
  if (!fonte) return textual;
  if (!depoisDoPonto && !textual) return null; // comentário, ou palavra vazia sem pedido
  if (depoisDoPonto && dentroDeTextoOuComentario(cx.state.doc.lineAt(cx.pos).text.slice(0, cx.pos - cx.state.doc.lineAt(cx.pos).from))) return null;
  const r = await consultar(cx.state.doc.toString(), 'textDocument/completion', { position: paraLsp(cx.state.doc, cx.pos) });
  if (cx.aborted) return null;
  const itens: any[] = Array.isArray(r) ? r : r?.items || [];
  if (!r) return depoisDoPonto ? null : textual;
  if (!itens.length) return depoisDoPonto ? null : textual;
  const opcoes = itens.map(opcaoDe);
  const ehImport = /^\s*importar\b/.test(cx.state.doc.lineAt(cx.pos).text);
  return {
    from: de,
    options: depoisDoPonto || ehImport ? opcoes : [...TRECHOS, ...opcoes],
    validFor: /^[\p{L}_][\p{L}\p{N}_]*$/u,
  };
}

// ----- avisos curtos perto do cursor ("não achei a definição") --------------------------------

const avisoEfeito = StateEffect.define<{ pos: number; texto: string } | null>();
const campoAviso = StateField.define<Tooltip | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(avisoEfeito)) return e.value ? criarAviso(e.value.pos, e.value.texto) : null;
    if (v && (tr.docChanged || tr.selection)) return null;
    return v;
  },
  provide: (f) => showTooltip.from(f),
});

function criarAviso(pos: number, texto: string): Tooltip {
  return {
    pos,
    above: true,
    create: () => {
      const dom = document.createElement('div');
      dom.className = 'sem-aviso';
      dom.textContent = texto;
      return { dom };
    },
  };
}

let temporizadorAviso: ReturnType<typeof setTimeout> | undefined;
export function avisar(view: EditorView, texto: string) {
  view.dispatch({ effects: avisoEfeito.of({ pos: view.state.selection.main.head, texto }) });
  clearTimeout(temporizadorAviso);
  temporizadorAviso = setTimeout(() => {
    if (view.state.field(campoAviso, false)) view.dispatch({ effects: avisoEfeito.of(null) });
  }, 2200);
}

// ----- ajuda de assinatura ---------------------------------------------------------------------

const assinaturaEfeito = StateEffect.define<Tooltip | null>();
const campoAssinatura = StateField.define<Tooltip | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(assinaturaEfeito)) return e.value;
    if (v && tr.docChanged) return { ...v, pos: tr.changes.mapPos(v.pos) };
    return v;
  },
  provide: (f) => showTooltip.from(f),
});

function corpoAssinatura(r: any): HTMLElement | null {
  const sigs: any[] = r?.signatures || [];
  if (!sigs.length) return null;
  const s = sigs[Math.min(r.activeSignature ?? 0, sigs.length - 1)] || sigs[0];
  const ativo = s.activeParameter ?? r.activeParameter ?? 0;
  const dom = document.createElement('div');
  dom.className = 'sem-assinatura';
  const linha = document.createElement('code');
  linha.className = 'sem-assinatura-linha';
  const rotulo: string = s.label || '';
  const params: any[] = s.parameters || [];
  const p = params[ativo];
  let ini = -1;
  let fim = -1;
  if (p) {
    if (Array.isArray(p.label)) [ini, fim] = p.label;
    else if (typeof p.label === 'string') {
      // o parâmetro dentro dos parênteses (não um trecho igual no nome)
      let busca = rotulo.indexOf('(') + 1;
      for (let k = 0; k <= ativo; k++) {
        const achou = rotulo.indexOf(params[k]?.label ?? '', busca);
        if (achou < 0) break;
        if (k === ativo) {
          ini = achou;
          fim = achou + p.label.length;
        }
        busca = achou + String(params[k]?.label ?? '').length;
      }
    }
  }
  if (ini >= 0 && fim > ini) {
    const forte = document.createElement('strong');
    forte.textContent = rotulo.slice(ini, fim);
    linha.append(rotulo.slice(0, ini), forte, rotulo.slice(fim));
  } else linha.textContent = rotulo;
  dom.append(linha);
  if (sigs.length > 1) {
    const n = document.createElement('span');
    n.className = 'sem-assinatura-n';
    n.textContent = `${(r.activeSignature ?? 0) + 1} de ${sigs.length}`;
    dom.append(n);
  }
  const doc = textoDoHover(p?.documentation) || textoDoHover(s.documentation);
  if (doc) dom.append(markdown(doc));
  return dom;
}

const pedirAssinatura = ViewPlugin.fromClass(
  class {
    temporizador: ReturnType<typeof setTimeout> | undefined;
    pedido = 0;
    constructor(readonly view: EditorView) {}
    update(u: ViewUpdate) {
      const aberto = !!u.state.field(campoAssinatura, false);
      let abriu = false;
      for (const tr of u.transactions) {
        if (!tr.isUserEvent('input')) continue;
        tr.changes.iterChanges((_a, _b, _c, _d, ins) => {
          if (/[(,]/.test(ins.toString())) abriu = true;
        });
      }
      if (abriu || (aberto && (u.docChanged || u.selectionSet))) this.agendar(abriu ? 0 : 90);
    }
    agendar(ms: number) {
      clearTimeout(this.temporizador);
      this.temporizador = setTimeout(() => this.pedir(), ms);
    }
    async pedir() {
      const v = this.view;
      const n = ++this.pedido;
      const pos = v.state.selection.main.head;
      const r = await consultar(v.state.doc.toString(), 'textDocument/signatureHelp', { position: paraLsp(v.state.doc, pos) });
      if (n !== this.pedido || v.state.selection.main.head !== pos) return;
      const dom = corpoAssinatura(r);
      v.dispatch({ effects: assinaturaEfeito.of(dom ? { pos, above: true, create: () => ({ dom }) } : null) });
    }
    destroy() {
      clearTimeout(this.temporizador);
    }
  },
);

function fecharAssinatura(v: EditorView) {
  if (!v.state.field(campoAssinatura, false)) return false;
  v.dispatch({ effects: assinaturaEfeito.of(null) });
  return true;
}

// ----- explicação ao parar o mouse ------------------------------------------------------------

const explicacao = hoverTooltip(
  async (view, pos) => {
    if (!fonte) return null;
    const r = await consultar(view.state.doc.toString(), 'textDocument/hover', { position: paraLsp(view.state.doc, pos) });
    const md = textoDoHover(r?.contents);
    if (!md.trim()) return null;
    const de = r.range ? deLsp(view.state.doc, r.range.start) : pos;
    const ate = r.range ? deLsp(view.state.doc, r.range.end) : pos;
    return {
      pos: de,
      end: ate,
      above: true,
      create: () => {
        const dom = markdown(md);
        dom.classList.add('sem-hover');
        return { dom };
      },
    };
  },
  { hoverTime: 380 },
);

// ----- ir para a definição -------------------------------------------------------------------

async function irParaDefinicao(view: EditorView, pos = view.state.selection.main.head) {
  if (!fonte) return false;
  const r = await consultar(view.state.doc.toString(), 'textDocument/definition', { position: paraLsp(view.state.doc, pos) });
  const loc = Array.isArray(r) ? r[0] : r;
  const nome: string | undefined = loc?.uri ?? loc?.targetUri;
  const trecho: IntervaloLsp | undefined = loc?.targetSelectionRange ?? loc?.range ?? loc?.targetRange;
  if (!nome || !trecho) {
    avisar(view, 'Não achei onde isto foi declarado.');
    return true;
  }
  if (nome === fonte.ativo()) {
    const de = deLsp(view.state.doc, trecho.start);
    const ate = deLsp(view.state.doc, trecho.end);
    view.dispatch({ selection: { anchor: de, head: ate }, effects: EditorView.scrollIntoView(de, { y: 'center' }), userEvent: 'select.definicao' });
    view.focus();
  } else fonte.abrirEm(nome, trecho);
  return true;
}

const cliqueDefinicao = EditorView.domEventHandlers({
  mousedown(e, view) {
    if (!(e.ctrlKey || e.metaKey) || e.button !== 0 || e.altKey || e.shiftKey || !fonte) return false;
    const pos = view.posAtCoords({ x: e.clientX, y: e.clientY });
    if (pos === null) return false;
    e.preventDefault();
    view.dispatch({ selection: { anchor: pos } });
    void irParaDefinicao(view, pos);
    return true;
  },
});

// ----- renomear ----------------------------------------------------------------------------------

interface Renomeacao {
  pos: number;
  nome: string;
  erro?: string;
}

const renomearEfeito = StateEffect.define<Renomeacao | null>();
const campoRenomear = StateField.define<Renomeacao | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(renomearEfeito)) return e.value;
    if (v && tr.docChanged) return null;
    return v;
  },
  provide: (f) => showPanel.from(f, (r) => (r ? (view) => painelRenomear(view, r) : null)),
});

function painelRenomear(view: EditorView, r: Renomeacao): Panel {
  const dom = document.createElement('form');
  dom.className = 'sem-renomear';
  const rotulo = document.createElement('label');
  rotulo.textContent = `Renomear ${r.nome} para`;
  const campo = document.createElement('input');
  campo.value = r.nome;
  campo.spellcheck = false;
  campo.setAttribute('autocapitalize', 'off');
  campo.setAttribute('aria-label', 'Novo nome');
  rotulo.append(campo);
  const dica = document.createElement('span');
  dica.className = r.erro ? 'sem-renomear-erro' : 'sem-renomear-dica';
  dica.textContent = r.erro || 'Enter troca em todo o projeto, Esc cancela';
  dom.append(rotulo, dica);
  const fechar = () => {
    view.dispatch({ effects: renomearEfeito.of(null) });
    view.focus();
  };
  campo.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      fechar();
    }
  });
  dom.addEventListener('submit', (e) => {
    e.preventDefault();
    const novo = campo.value.trim();
    if (!novo || novo === r.nome) return fechar();
    void aplicarRenomear(view, r, novo, dica);
  });
  return {
    dom,
    top: true,
    mount: () => {
      campo.focus();
      campo.select();
    },
  };
}

async function aplicarRenomear(view: EditorView, r: Renomeacao, novo: string, dica: HTMLElement) {
  if (!fonte) return;
  dica.className = 'sem-renomear-dica';
  dica.textContent = 'Trocando…';
  const texto = view.state.doc.toString();
  const res = await consultarComErro(texto, 'textDocument/rename', { position: paraLsp(view.state.doc, r.pos), newName: novo });
  if (typeof res === 'string' || !res) {
    dica.className = 'sem-renomear-erro';
    dica.textContent = typeof res === 'string' ? res : 'Não consegui renomear agora.';
    return;
  }
  if (view.state.doc.toString() !== texto) return; // o texto mudou no meio
  const porArquivo = new Map<string, TrocaLsp[]>();
  for (const [nome, trocas] of Object.entries(res.changes || {})) porArquivo.set(nome, trocas as TrocaLsp[]);
  for (const d of res.documentChanges || []) {
    if (d?.textDocument?.uri && Array.isArray(d.edits)) porArquivo.set(d.textDocument.uri, [...(porArquivo.get(d.textDocument.uri) || []), ...d.edits]);
  }
  let total = 0;
  const ativo = fonte.ativo();
  for (const [nome, trocas] of porArquivo) {
    total += trocas.length;
    if (nome === ativo) view.dispatch({ changes: mudancasDe(view.state.doc, trocas), effects: renomearEfeito.of(null), userEvent: 'input.renomear' });
    else fonte.editarArquivo(nome, trocas);
  }
  view.dispatch({ effects: renomearEfeito.of(null) });
  view.focus();
  const arquivos = porArquivo.size;
  avisar(view, `${total} ${total === 1 ? 'troca' : 'trocas'}${arquivos > 1 ? ` em ${arquivos} arquivos` : ''}.`);
}

/** Como consultar, mas devolve o texto do erro do núcleo (o nome inválido, por exemplo). */
async function consultarComErro(texto: string, metodo: string, params: object): Promise<any> {
  if (!fonte) return null;
  try {
    return await fonte.consultar(metodo, params, texto);
  } catch (e) {
    return String((e as Error)?.message || e);
  }
}

async function comecarRenomear(view: EditorView) {
  if (!fonte) return false;
  const pos = view.state.selection.main.head;
  const res = await consultarComErro(view.state.doc.toString(), 'textDocument/prepareRename', { position: paraLsp(view.state.doc, pos) });
  if (!res || typeof res === 'string' || res.defaultBehavior) {
    avisar(view, typeof res === 'string' ? res : 'Não dá para renomear isto.');
    return true;
  }
  const trecho: IntervaloLsp | undefined = res.range ?? res;
  if (!trecho?.start) {
    avisar(view, 'Não dá para renomear isto.');
    return true;
  }
  const de = deLsp(view.state.doc, trecho.start);
  const ate = deLsp(view.state.doc, trecho.end);
  view.dispatch({ effects: renomearEfeito.of({ pos: de, nome: res.placeholder || view.state.sliceDoc(de, ate) }) });
  return true;
}

// ----- montagem ---------------------------------------------------------------------------------

export function semantica(): Extension[] {
  return [
    campoAviso,
    campoAssinatura,
    campoRenomear,
    pedirAssinatura,
    explicacao,
    cliqueDefinicao,
    Prec.high(
      keymap.of([
        { key: 'Tab', run: acceptCompletion },
        { key: 'Escape', run: fecharAssinatura },
        { key: 'F12', run: (v) => (fonte ? (void irParaDefinicao(v), true) : false) },
        { key: 'F2', run: (v) => (fonte ? (void comecarRenomear(v), true) : false) },
        { key: 'Mod-Shift-Space', run: (v) => (fonte ? (void pedirAssinaturaAgora(v), true) : false) },
      ]),
    ),
  ];
}

function pedirAssinaturaAgora(v: EditorView) {
  const p = v.plugin(pedirAssinatura);
  p?.agendar(0);
}
