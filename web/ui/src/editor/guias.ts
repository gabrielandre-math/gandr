// As linhas finas que ligam o começo de um bloco ao fim dele. O traço do bloco onde o
// cursor está fica um pouco mais forte, para ver de relance dentro de quê se escreve.
//
// Só as linhas à vista são medidas, então o custo não cresce com o arquivo.
import { RangeSetBuilder, type Text } from '@codemirror/state';
import { Decoration, ViewPlugin, type DecorationSet, type EditorView, type ViewUpdate } from '@codemirror/view';

/** Uma linha vazia procura as vizinhas com código até esta distância. */
const PERTO = 40;

function niveisDoTexto(texto: string) {
  let n = 0;
  for (const c of texto) {
    if (c === ' ') n++;
    else if (c === '\t') n += 4 - (n % 4);
    else return Math.ceil(n / 4);
  }
  return -1;
}

/** Quantos blocos atravessam a linha; uma linha vazia acompanha a vizinha mais funda. */
function nivelDa(doc: Text, n: number) {
  const aqui = niveisDoTexto(doc.line(n).text);
  if (aqui >= 0) return aqui;
  const procurar = (passo: number) => {
    for (let i = n + passo, k = 0; i >= 1 && i <= doc.lines && k < PERTO; i += passo, k++) {
      const v = niveisDoTexto(doc.line(i).text);
      if (v >= 0) return v;
    }
    return 0;
  };
  const antes = procurar(-1);
  const depois = procurar(1);
  // depois de um bloco fechado, no fim do arquivo, não há bloco nenhum
  return Math.max(antes, depois);
}

const guardadas = new Map<string, Decoration>();
function decoracao(niveis: number, ativo: number) {
  const chave = `${niveis}/${ativo}`;
  let d = guardadas.get(chave);
  if (!d) {
    const style = `--guias:${niveis}${ativo >= 0 ? `;--guia-ativa:${ativo}` : ''}`;
    d = Decoration.line({ class: ativo >= 0 ? 'cm-guias cm-guia-ativa' : 'cm-guias', attributes: { style } });
    guardadas.set(chave, d);
  }
  return d;
}

function montar(view: EditorView): DecorationSet {
  const { doc, selection } = view.state;
  const partes = view.visibleRanges.map((r) => [doc.lineAt(r.from).number, doc.lineAt(r.to).number]);
  const niveis = new Map<number, number>();
  const nivel = (n: number) => {
    let v = niveis.get(n);
    if (v === undefined) niveis.set(n, (v = nivelDa(doc, n)));
    return v;
  };
  // o bloco do cursor: numa linha que abre um bloco, é ele; senão, o que está em volta
  const cursor = doc.lineAt(selection.main.head).number;
  const abre = cursor < doc.lines && nivel(cursor + 1) > nivel(cursor);
  const fecha = cursor > 1 && !abre && nivel(cursor - 1) > nivel(cursor) && /^\s*(?:[}\])]|fim)/.test(doc.line(cursor).text);
  const ativo = abre || fecha ? nivel(cursor) : nivel(cursor) - 1;
  let de = abre ? cursor + 1 : fecha ? cursor - 1 : cursor;
  let ate = de;
  if (ativo >= 0 && partes.length) {
    const topo = partes[0][0];
    const fundo = partes[partes.length - 1][1];
    while (de > topo && nivel(de - 1) > ativo) de--;
    while (ate < fundo && nivel(ate + 1) > ativo) ate++;
  }
  const b = new RangeSetBuilder<Decoration>();
  for (const [a, z] of partes)
    for (let n = a; n <= z; n++) {
      const v = nivel(n);
      if (v > 0) b.add(doc.line(n).from, doc.line(n).from, decoracao(v, ativo >= 0 && n >= de && n <= ate ? ativo : -1));
    }
  return b.finish();
}

export const guias = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = montar(view);
    }
    update(u: ViewUpdate) {
      if (u.docChanged || u.viewportChanged || u.selectionSet) this.decorations = montar(u.view);
    }
  },
  { decorations: (p) => p.decorations },
);
