// O que cada tecla faz ao escrever código, no padrão das IDEs profissionais:
// Enter, Tab, Backspace, `;`, chaves, parênteses, aspas, colar e desfazer.
//
// A regra é a tecla nunca surpreender. O Enter só aceita uma sugestão quando ela
// muda alguma coisa; quem digita o fecho que o editor já pôs passa por cima dele
// (o editor conta os pares, não importa quem os escreveu); o Tab no começo da
// linha leva ao recuo certo e só passa dele se for apertado de novo, no meio dela
// põe um espaço ou sai do parêntese, e Esc seguido de Tab sai do editor, para quem
// navega só pelo teclado.
import { EditorSelection, EditorState, Prec, type ChangeSpec, type Extension } from '@codemirror/state';
import { EditorView, ViewPlugin, keymap, type Command, type ViewUpdate } from '@codemirror/view';
import { getIndentation, indentUnit } from '@codemirror/language';
import { isolateHistory } from '@codemirror/commands';
import { acceptCompletion, closeCompletion, completionKeymap, completionStatus, selectedCompletion } from '@codemirror/autocomplete';
import { contarPares, estadoAntesDaLinha, situacaoEm, situacaoNaLinha, type Situacao } from './lexico';
import { recuosCertos } from './gandr';
import { classeDaOpcao, melhorPeloTexto, mudaOTexto } from './semantica';

// ----- sugestões: Enter e Tab -------------------------------------------------------------------

/** Quando a lista apareceu: um Enter que já vinha no caminho ainda é só um Enter. */
const RECEM_ABERTA = 75;

const vigia = ViewPlugin.fromClass(
  class {
    aberta = 0;
    /** Tab apertado com as sugestões a caminho: aceita a primeira quando elas chegarem. */
    tabEsperando: { pos: number; ate: number } | null = null;
    relogio: ReturnType<typeof setTimeout> | undefined;
    /** Onde o último Tab deixou o cursor, já no recuo certo: o próximo passa dele. */
    tabEm = -1;
    /** O fim do espaço que o Tab pôs depois de uma palavra, como `retorna`. */
    espacoEm = -1;
    constructor(readonly view: EditorView) {}
    update(u: ViewUpdate) {
      const era = completionStatus(u.startState);
      const agora = completionStatus(u.state);
      if (agora === 'active' && era !== 'active') this.aberta = Date.now();
      if (u.docChanged || u.selectionSet) this.tabEm = this.espacoEm = -1;
      const e = this.tabEsperando;
      if (!e) return;
      if (u.docChanged || u.state.selection.main.head !== e.pos || Date.now() > e.ate) this.tabEsperando = null;
      else if (agora !== 'pending') {
        this.tabEsperando = null;
        // o CodeMirror não aceita outra transação no meio desta
        if (agora === 'active') queueMicrotask(() => aceitar(this.view));
      }
    }
    esperar(pos: number) {
      this.tabEsperando = { pos, ate: Date.now() + 600 };
    }
    destroy() {
      clearTimeout(this.relogio);
    }
  },
);

function aceitar(v: EditorView) {
  const c = selectedCompletion(v.state);
  if (!c) return false;
  if (!mudaOTexto(v.state, c)) {
    closeCompletion(v);
    return false;
  }
  return acceptCompletion(v);
}

/** Palavras que nunca terminam uma linha: depois delas vem um espaço e mais alguma coisa. */
const PEDE_MAIS = /(?:^|[^\p{L}\p{N}_.])(?:var|const(?:ante)?|retorna(?:r)?|novo|nova|caso|se|enquanto|para|em|de|at[eé]|passo|herda|implementa|fun[cç][aã]o|classe|interface|registro|enumera[cç][aã]o|importar|e|ou|n[aã]o)$/u;

const enterNaLista: Command = (v) => {
  if (completionStatus(v.state) !== 'active') return false;
  const recente = Date.now() - (v.plugin(vigia)?.aberta ?? 0) < RECEM_ABERTA;
  const c = selectedCompletion(v.state);
  // o palpite para um erro de digitação só entra com Tab: o Enter não troca um nome novo
  if (recente || !c || classeDaOpcao(c) >= 4) {
    closeCompletion(v);
    return false;
  }
  return aceitar(v);
};

const tabNaLista: Command = (v) => {
  const s = completionStatus(v.state);
  if (s === 'active') {
    if (aceitar(v)) return true;
    // a palavra já estava inteira: o Tab só a confirma
    const pos = v.state.selection.main.head;
    const l = v.state.doc.lineAt(pos);
    if (!v.state.selection.main.empty || v.state.selection.ranges.length > 1) return false;
    if (!l.text.slice(pos - l.from) && PEDE_MAIS.test(l.text.slice(0, pos - l.from))) {
      v.dispatch({ changes: { from: pos, insert: ' ' }, selection: { anchor: pos + 1 }, scrollIntoView: true, userEvent: 'input.type' });
      const p = v.plugin(vigia);
      if (p) p.espacoEm = pos + 1;
    }
    return true;
  }
  if (s !== 'pending' || !v.state.selection.main.empty) return false;
  const pos = v.state.selection.main.head;
  const l = v.state.doc.lineAt(pos);
  const antes = /(\.?)([\p{L}_][\p{L}\p{N}_]*)$/u.exec(l.text.slice(0, pos - l.from));
  if (!antes) return false;
  if (antes[1]) {
    // membro de um objeto: só o servidor sabe quais são
    v.plugin(vigia)?.esperar(pos);
    return true;
  }
  return melhorPeloTexto(v, pos - antes[2].length, pos);
};

// ----- digitar por cima do fecho, aspas e ponto e vírgula --------------------------------------------

const ABRE: Record<string, string> = { ')': '(', ']': '[', '}': '{' };

function cursorEm(v: EditorView, pos: number) {
  v.dispatch({ selection: { anchor: pos }, scrollIntoView: true, userEvent: 'input.type' });
  return true;
}

/** O fecho que já está ali, mesmo na linha de baixo (como no Visual Studio): passa por cima quando os pares já fecham. */
function porCimaDoFecho(v: EditorView, pos: number, fecha: string, s: Situacao) {
  const doc = v.state.doc;
  const atual = doc.lineAt(pos);
  if (fecha !== '}' && doc.sliceString(pos, pos + 1) === fecha)
    return contarPares(atual.text, ABRE[fecha], fecha, estadoAntesDaLinha(v.state, atual.from)) <= 0 && cursorEm(v, pos + 1);
  if (s.interpolado) return fecha === '}' && doc.sliceString(pos, pos + 1) === '}' && cursorEm(v, pos + 1);
  const adiante = /^\s*([)\]}])/.exec(doc.sliceString(pos, Math.min(doc.length, pos + 400)));
  if (!adiante || adiante[1] !== fecha || contarPares(doc.toString(), ABRE[fecha], fecha) > 0) return false;
  const chave = pos + adiante[0].length - 1;
  const alvo = doc.lineAt(chave);
  if (alvo.number === atual.number) return cursorEm(v, chave + 1);
  // as linhas vazias entre o cursor e o fecho somem
  const emBranco = !atual.text.trim();
  const mudancas: ChangeSpec[] = emBranco ? [{ from: atual.from, to: alvo.from }] : alvo.number > atual.number + 1 ? [{ from: atual.to, to: alvo.from - 1 }] : [];
  const cs = v.state.changes(mudancas);
  v.dispatch({ changes: cs, selection: { anchor: cs.mapPos(chave + 1, 1) }, scrollIntoView: true, userEvent: 'input.type' });
  return true;
}

/** `;` dentro dos parênteses: a instrução termina depois deles, então o `;` vai para o fim. */
function pontoEVirgula(v: EditorView, pos: number) {
  const l = v.state.doc.lineAt(pos);
  const resto = l.text.slice(pos - l.from);
  if (resto[0] === ';') return cursorEm(v, pos + 1);
  const m = /^\s*([)\]]+)\s*(;?)\s*$/.exec(resto);
  if (!m || contarPares(l.text, '(', ')', estadoAntesDaLinha(v.state, l.from)) !== 0) return false;
  const antes = l.text.slice(0, pos - l.from);
  // dentro de um `(` ainda sem nada, ou no `para (...; ...; ...)`, o `;` fica onde foi digitado
  if (/^\s*para\s*\(/.test(l.text) || /[,(]\s*$/.test(antes) && !/\(\s*$/.test(antes)) return false;
  // primeiro no lugar digitado: desfazer uma vez devolve o `;` para lá
  v.dispatch({ changes: { from: pos, insert: ';' }, selection: { anchor: pos + 1 }, userEvent: 'input.type' });
  const fim = pos + 1 + resto.trimEnd().length;
  v.dispatch({
    changes: [{ from: pos, to: pos + 1 }, m[2] ? [] : { from: fim, insert: ';' }],
    selection: { anchor: m[2] ? fim - 1 : fim },
    scrollIntoView: true,
    userEvent: 'input.type',
    annotations: isolateHistory.of('full'),
  });
  return true;
}

/** `/` numa linha que só tem o ` * ` do editor: a pessoa quer fechar o comentário. */
function fecharComentario(v: EditorView, pos: number) {
  const doc = v.state.doc;
  const l = doc.lineAt(pos);
  if (!/^\s*\* $/.test(l.text) || pos !== l.to) return false;
  const baixo = l.number < doc.lines ? doc.line(l.number + 1) : null;
  const fecho = baixo && /^\s*\*\//.exec(baixo.text);
  if (baixo && fecho) v.dispatch({ changes: { from: l.from, to: baixo.from }, selection: { anchor: l.from + fecho[0].length }, scrollIntoView: true, userEvent: 'input.type' });
  else v.dispatch({ changes: { from: pos - 1, to: pos, insert: '/' }, selection: { anchor: pos }, scrollIntoView: true, userEvent: 'input.type' });
  return true;
}

const CURVAS: Record<string, string> = { '“': '"', '”': '"', '„': '"', '‘': "'", '’': "'" };

function literal(v: EditorView, pos: number, texto: string) {
  v.dispatch({ changes: { from: pos, insert: texto }, selection: { anchor: pos + 1 }, scrollIntoView: true, userEvent: 'input.type' });
  return true;
}

/** No meio das três aspas que fecham um texto de várias linhas. */
const tresFechando = (st: EditorState, pos: number, aspa: string) => new RegExp(`${aspa}{3}`).test(st.sliceDoc(Math.max(0, pos - 2), pos + 2));

function aoDigitar(v: EditorView, de: number, ate: number, texto: string): boolean {
  const st = v.state;
  if (st.readOnly || v.compositionStarted || st.selection.ranges.length > 1 || texto.length !== 1) return false;
  const sel = st.selection.main;
  if (de !== sel.from || ate !== sel.to) return false;
  // aspas curvas do teclado do celular viram as retas no código
  if (CURVAS[texto] && situacaoEm(st, de).em === 'codigo') {
    const reta = CURVAS[texto];
    v.dispatch(sel.empty
      ? { changes: { from: de, insert: reta + reta }, selection: { anchor: de + 1 }, userEvent: 'input.type' }
      : { changes: [{ from: de, insert: reta }, { from: ate, insert: reta }], selection: { anchor: de + 1, head: ate + 1 }, userEvent: 'input.type' });
    return true;
  }
  if (sel.empty && v.plugin(vigia)?.espacoEm === de) {
    // o espaço que o Tab pôs: quem digita o seu passa por cima, e o `;` fica no lugar dele
    if (texto === ' ') return cursorEm(v, de);
    if (texto === ';') {
      v.dispatch({ changes: { from: de - 1, to: de, insert: ';' }, selection: { anchor: de }, scrollIntoView: true, userEvent: 'input.type' });
      return true;
    }
  }
  if (!/[)\]};"'`{([/]/.test(texto)) return false;
  const s = situacaoEm(st, de);
  if (texto === '/') return sel.empty && s.em === 'comentario' && !s.linha && fecharComentario(v, de);
  if (texto === '{' && s.em === 'texto' && s.aspa !== '`' && st.sliceDoc(de - 1, de) === '$') {
    // "${" dentro do texto fecha com a chave; com seleção, ela vira o valor
    v.dispatch({
      changes: [{ from: de, insert: '{' }, { from: ate, insert: '}' }],
      selection: { anchor: de + 1, head: ate + 1 },
      userEvent: 'input.type',
    });
    return true;
  }
  if (!sel.empty) return false;
  // num texto ou comentário o parêntese é só um parêntese: não ganha par
  if (/[([{]/.test(texto)) return s.em !== 'codigo' && literal(v, de, texto);
  if (/["'`]/.test(texto)) {
    if (s.em === 'texto' && s.aspa![0] === texto && st.sliceDoc(de, de + 1) === texto && (s.aspa!.length === 1 || s.fechado || tresFechando(st, de, texto))) return cursorEm(v, de + 1);
    if (s.em === 'codigo') return false;
    // dentro de um texto ou comentário a aspa é só uma aspa
    return literal(v, de, texto);
  }
  if (s.em !== 'codigo') return false;
  if (texto === ';') return pontoEVirgula(v, de);
  return porCimaDoFecho(v, de, texto, s);
}

/**
 * Teclado com aspas mortas (US internacional): a aspa chega por composição, e o fecho
 * automático do CodeMirror não vê. Quando a composição termina numa aspa sozinha, ela
 * fecha ou passa por cima do mesmo jeito.
 */
const aspasMortas = ViewPlugin.fromClass(
  class {
    constructor(readonly view: EditorView) {}
  },
  {
    eventHandlers: {
      compositionend(e: CompositionEvent, v) {
        const aspa = e.data;
        if (aspa !== '"' && aspa !== "'") return;
        setTimeout(() => {
          const sel = v.state.selection.main;
          const pos = sel.head;
          if (!sel.empty || v.state.sliceDoc(pos - 1, pos) !== aspa) return;
          const antes = situacaoEm(v.state, pos - 1);
          const depois = v.state.sliceDoc(pos, pos + 1);
          if (antes.em === 'texto' && antes.aspa === aspa && depois === aspa) v.dispatch({ changes: { from: pos, to: pos + 1 }, userEvent: 'input.type' });
          else if (antes.em === 'codigo' && !/[\p{L}\p{N}_"']/u.test(depois)) v.dispatch({ changes: { from: pos, insert: aspa }, selection: { anchor: pos }, userEvent: 'input.type' });
        }, 0);
      },
    },
  },
);

// ----- Enter ------------------------------------------------------------------------------------

function inserirLinha(v: EditorView, de: number, ate: number, texto: string, cursor = texto.length) {
  v.dispatch({ changes: { from: de, to: ate, insert: texto }, selection: { anchor: de + cursor }, scrollIntoView: true, userEvent: 'input' });
  return true;
}

/** Os casos em que quebrar a linha pede mais do que uma linha nova; o resto é do CodeMirror. */
const quebrarLinha: Command = (v) => {
  const st = v.state;
  const sel = st.selection.main;
  if (st.readOnly || !sel.empty || st.selection.ranges.length > 1) return false;
  const pos = sel.head;
  const l = st.doc.lineAt(pos);
  const antes = l.text.slice(0, pos - l.from);
  const depois = l.text.slice(pos - l.from);
  const recuo = /^\s*/.exec(l.text)![0];
  if (antes.length < recuo.length) return false;
  const s = situacaoEm(st, pos);
  if (s.em === 'comentario') {
    if (s.linha) {
      // no meio do comentário a outra metade continua comentário; no fim, a linha nova é código
      const marca = /^\s*(\/\/\/?\s*)/.exec(l.text)?.[1];
      if (!depois.trim() || !marca || antes.trim() === marca.trim()) return false;
      const sobra = /\s*$/.exec(antes)![0].length;
      const pulo = /^\s*/.exec(depois)![0].length;
      return inserirLinha(v, pos - sobra, pos + pulo, `\n${recuo}${marca.trimEnd()} `);
    }
    if (/^\s*\/\*\*$/.test(antes) && !depois.replace(/\*\/\s*$/, '').trim() && !fechaAdiante(st, pos)) {
      const meio = `\n${recuo} * `;
      const fecho = depois.includes('*/') ? '' : '*/';
      return inserirLinha(v, pos, pos + (/^\s*/.exec(depois)![0].length), `${meio}\n${recuo} ${fecho}`, meio.length);
    }
    const estrela = /^(\s*)(\/\*\*|\*)(\s|$)/.exec(antes);
    if (estrela) return inserirLinha(v, pos, pos, `\n${estrela[1]}${estrela[2] === '*' ? '' : ' '}* `);
    // num comentário simples o texto de baixo começa na mesma coluna do de cima
    const simples = /^(\s*)\/\*(\s*)\S/.exec(antes);
    if (simples) return inserirLinha(v, pos, pos + /^\s*/.exec(depois)![0].length, `\n${simples[1]}  ${simples[2]}`);
    return false;
  }
  if (s.em === 'texto' && /^["']$/.test(s.aspa!) && !s.interpolado && s.fechado && antes.length > s.inicio! + 1 && !/^["']/.test(depois) && !/(^|[^\\])(\\\\)*\\$/.test(antes)) {
    // um texto não atravessa a linha: vira dois, somados
    const dentroDeParenteses = contarPares(antes, '(', ')') > 0;
    const base = dentroDeParenteses ? ' '.repeat(s.inicio!) : recuo + st.facet(indentUnit);
    return inserirLinha(v, pos, pos, `${s.aspa} +\n${base}${s.aspa}`);
  }
  return false;
};

/** Já existe um fecho para o comentário aberto aqui? */
function fechaAdiante(st: EditorState, pos: number) {
  const resto = st.doc.sliceString(pos, Math.min(st.doc.length, pos + 4000));
  const fecha = resto.indexOf('*/');
  const abre = resto.indexOf('/*');
  return fecha >= 0 && resto.slice(0, fecha).includes('\n') && (abre < 0 || fecha < abre);
}

// ----- Tab --------------------------------------------------------------------------------------

/** Deixa a linha com `n` espaços no começo, sem mexer nos que já estão certos. */
function recuar(l: { from: number; text: string }, n: number): ChangeSpec {
  const tem = /^\s*/.exec(l.text)![0];
  if (/[^ ]/.test(tem)) return { from: l.from, to: l.from + tem.length, insert: ' '.repeat(n) };
  return n > tem.length ? { from: l.from, insert: ' '.repeat(n - tem.length) } : { from: l.from, to: l.from + tem.length - n };
}

/** Recua ou volta as linhas da seleção até o próximo múltiplo do recuo. */
function mudarLinhas(v: EditorView, para: (recuo: number) => number, vazias: boolean) {
  const st = v.state;
  const mudancas: ChangeSpec[] = [];
  let feita = -1;
  for (const r of st.selection.ranges)
    for (let p = r.from; p <= r.to; ) {
      const l = st.doc.lineAt(p);
      p = l.to + 1;
      // a seleção que termina no começo de uma linha não inclui essa linha
      if (l.from <= feita || (!r.empty && l.from === r.to && r.from < l.from) || (!vazias && !l.text.trim())) continue;
      feita = l.from;
      const recuo = /^\s*/.exec(l.text)![0].replace(/\t/g, '    ').length;
      if (para(recuo) !== recuo) mudancas.push(recuar(l, para(recuo)));
    }
  if (mudancas.length) {
    const cs = st.changes(mudancas);
    v.dispatch({ changes: cs, selection: EditorSelection.create(st.selection.ranges.map((r) => EditorSelection.range(cs.mapPos(r.anchor, 1), cs.mapPos(r.head, 1))), st.selection.mainIndex), scrollIntoView: true, userEvent: 'input.indent' });
  }
  return true;
}

const tabComShift: Command = (v) => {
  if (v.state.readOnly) return false;
  const u = v.state.facet(indentUnit).length;
  return mudarLinhas(v, (n) => Math.max(0, Math.ceil(n / u) - 1) * u, true);
};

const tab: Command = (v) => {
  const st = v.state;
  if (st.readOnly) return false;
  const unidade = st.facet(indentUnit).length;
  const umNivel = (n: number) => (Math.floor(n / unidade) + 1) * unidade;
  if (st.selection.ranges.some((r) => !r.empty)) return mudarLinhas(v, umNivel, false);
  if (st.selection.ranges.length === 1) {
    const pos = st.selection.main.head;
    const l = st.doc.lineAt(pos);
    const col = pos - l.from;
    const antes = l.text.slice(0, col);
    const p = v.plugin(vigia);
    if (!antes.trim() && situacaoEm(st, pos).em === 'codigo') {
      // no começo da linha: o primeiro Tab leva ao recuo certo, o seguinte passa dele
      const recuo = /^\s*/.exec(l.text)![0].length;
      const deNovo = p?.tabEm === pos;
      const vazia = recuo === l.text.length;
      let alvo = getIndentation(st, l.from) ?? recuo;
      if (deNovo) alvo = umNivel(recuo);
      // numa linha vazia de `escolha` há dois lugares: o do `caso` e o do código dele
      else if (vazia && col === alvo) alvo = Math.max(alvo, getIndentation(paraOCorpo(st, pos), l.from) ?? 0);
      v.dispatch({ changes: alvo === recuo ? [] : recuar(l, alvo), selection: { anchor: l.from + alvo }, scrollIntoView: true, userEvent: 'input.indent' });
      if (p) p.tabEm = l.from + alvo;
      return true;
    }
    if (antes.trim()) {
      // antes do fecho: sai dele
      const prox = l.text[col];
      const s = situacaoNaLinha(l.text, col, estadoAntesDaLinha(st, l.from));
      const sai = s.em === 'texto' ? prox === s.aspa : s.em === 'codigo' && (/[)\]]/.test(prox || '') || (prox === '}' && !!s.interpolado));
      if (sai) {
        v.dispatch({ selection: { anchor: pos + 1 }, scrollIntoView: true, userEvent: 'select' });
        return true;
      }
    }
  }
  // no meio da linha: um espaço depois de uma palavra; outro Tab anda até a próxima coluna
  v.dispatch(
    st.changeByRange((r) => {
      const l = st.doc.lineAt(r.head);
      const col = r.head - l.from;
      const n = /\S$/.test(l.text.slice(0, col)) ? 1 : unidade - (col % unidade);
      return { changes: { from: r.head, insert: ' '.repeat(n) }, range: EditorSelection.cursor(r.head + n) };
    }),
    { scrollIntoView: true, userEvent: 'input.indent' },
  );
  const p = v.plugin(vigia);
  const r = v.state.selection.main;
  if (p && v.state.selection.ranges.length === 1 && r.head - st.selection.main.head === 1) p.espacoEm = r.head;
  return true;
};

/** O mesmo texto com uma palavra no cursor: onde ficaria o código, e não o próximo `caso`. */
const paraOCorpo = (st: EditorState, pos: number) => st.update({ changes: { from: pos, insert: 'x' } }).state;

/** Mover linhas com vários cursores e um deles na borda do arquivo: não há para onde ir, e o CodeMirror dá erro. */
const naBorda = (cima: boolean): Command => (v) => {
  const { doc, selection } = v.state;
  return selection.ranges.length > 1 && selection.ranges.some((r) => (cima ? doc.lineAt(r.from).from === 0 : doc.lineAt(r.to).to === doc.length));
};

// ----- colar ------------------------------------------------------------------------------------

/** Aspas curvas, espaços especiais e tabulações de um PDF ou slide viram código que compila. */
export function limparColado(texto: string): string {
  let t = texto.replace(/\r\n?/g, '\n').replace(/[\u00a0\u2007\u202f]/g, ' ').replace(/[\u200b\ufeff]/g, '');
  t = t.replace(/^[ \t]*\t[ \t]*/gm, (r) => r.replace(/\t/g, '    '));
  if (!/[“”‘’„]/.test(t) || t.includes('"')) return t;
  return t.replace(/[“”„]/g, '"').replace(/(^|[\s(=,[+])‘([^’\n]*)’/gm, "$1'$2'");
}

const recuarColado = EditorState.transactionFilter.of((tr) => {
  if (!tr.docChanged || !tr.isUserEvent('input.paste') || tr.startState.selection.ranges.length > 1) return tr;
  let de = -1;
  let ate = -1;
  let linhas = 0;
  let vazio = true;
  tr.changes.iterChanges((_a, _b, c, d, ins) => {
    de = c;
    ate = d;
    linhas = ins.lines;
    vazio = !ins.toString().trim();
  });
  if (vazio || linhas > 3000) return tr;
  const st = tr.state;
  const primeira = st.doc.lineAt(de);
  if (situacaoEm(tr.startState, tr.startState.selection.main.from).em !== 'codigo') return tr;
  // a primeira linha só muda se o que foi colado começa nela
  const ini = primeira.text.slice(0, de - primeira.from).trim() ? primeira.to + 1 : primeira.from;
  if (ini >= ate) return tr;
  const deLinha = st.doc.lineAt(ini).number - 1;
  const ateLinha = st.doc.lineAt(ate).number - 1;
  // um arquivo grande não é relido inteiro: basta começar numa linha da primeira coluna
  let inicio = Math.max(0, deLinha - 2000);
  while (inicio > 0 && inicio < deLinha && !/^[^\s})\]]/.test(st.doc.line(inicio + 1).text)) inicio++;
  const texto = [];
  for (let i = inicio; i <= ateLinha; i++) texto.push(st.doc.line(i + 1).text);
  const recuos: ChangeSpec[] = [];
  recuosCertos(texto, deLinha - inicio, ateLinha - inicio).forEach((n, i) => {
    const l = st.doc.line(deLinha + i + 1);
    if (/^\s*/.exec(l.text)![0].length !== n && l.text.trim()) recuos.push(recuar(l, n));
  });
  return recuos.length ? [tr, { changes: recuos, sequential: true }] : tr;
});

// ----- desfazer ---------------------------------------------------------------------------------

/** Ctrl+Z volta palavra por palavra e linha por linha, não tudo o que foi digitado sem pausa. */
const passosDoDesfazer = EditorState.transactionExtender.of((tr) => {
  if (!tr.docChanged || !tr.isUserEvent('input') || tr.isUserEvent('input.type.compose')) return null;
  let nova = tr.isUserEvent('input.complete') || tr.isUserEvent('input.paste');
  if (!nova)
    tr.changes.iterChanges((a, _b, _c, _d, ins) => {
      const t = ins.sliceString(0, 2);
      if (t[0] === '\n' || (t === ' ' && /\S/.test(tr.startState.sliceDoc(a - 1, a)))) nova = true;
    });
  return nova ? { annotations: isolateHistory.of('before') } : null;
});

// ----- montagem ---------------------------------------------------------------------------------

/** As teclas da lista de sugestões vêm antes de tudo; as outras, antes das do CodeMirror. */
export function teclas(): Extension[] {
  return [
    vigia,
    aspasMortas,
    recuarColado,
    passosDoDesfazer,
    EditorView.clipboardInputFilter.of(limparColado),
    Prec.highest(keymap.of([{ key: 'Enter', run: enterNaLista }, { key: 'Tab', run: tabNaLista }, ...completionKeymap.filter((k) => k.key !== 'Enter')])),
    Prec.high(EditorView.inputHandler.of(aoDigitar)),
    keymap.of([
      { key: 'Enter', run: quebrarLinha },
      { key: 'Tab', run: tab, shift: tabComShift },
      { key: 'Alt-ArrowUp', run: naBorda(true) },
      { key: 'Alt-ArrowDown', run: naBorda(false) },
    ]),
  ];
}
