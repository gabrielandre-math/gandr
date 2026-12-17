// O "Explicar" junto da seleção. O editor só mede: diz onde a seleção
// assentou e onde está o trecho explicado; quem decide mostrar o botão e o
// balão é a tela, que sabe se a IA está ligada e fora do modo prova.
//
// A seleção assenta quando o botão do mouse já subiu e nada mudou por
// ESPERA ms, com pelo menos MINIMO letras que não são espaço e um só trecho
// selecionado. Digitar, mexer na seleção, sair do editor e Esc escondem o
// botão na hora, então ele nunca fica no caminho de quem está escrevendo.
import { Prec, StateEffect, StateField, type Extension } from '@codemirror/state';
import { EditorView, ViewPlugin, keymap, type ViewUpdate } from '@codemirror/view';

export const ESPERA = 350;
export const MINIMO = 3;

/** Posições em px, contadas do canto de cima à esquerda da caixa do editor. */
export interface Flutuante {
  /** Onde o botão fica: na ponta da seleção onde o mouse soltou (null: escondido). */
  botao: { x: number; y: number; acima: boolean } | null;
  /** O trecho explicado agora, para o balão (null: nenhum). */
  ancora: { topo: number; base: number; x: number } | null;
  /** A parte visível do texto, para o balão não sair dela. */
  visivel: { topo: number; base: number; largura: number };
}

export interface GanchosDaSelecao {
  aoFlutuar: (f: Flutuante) => void;
  /** Esc no editor; devolve true se fechou alguma coisa (o balão). */
  aoEsc: () => boolean;
}

/** Marca o trecho que a IA está explicando (null: nenhum). Também esconde o botão. */
export const ancorar = StateEffect.define<{ from: number; to: number } | null>({
  map: (v, m) => (v ? { from: m.mapPos(v.from, 1), to: m.mapPos(v.to, -1) } : null),
});

const campoAncora = StateField.define<{ from: number; to: number } | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(ancorar)) return e.value;
    if (v && tr.docChanged) {
      const from = tr.changes.mapPos(v.from, 1);
      return { from, to: Math.max(from, tr.changes.mapPos(v.to, -1)) };
    }
    return v;
  },
});

/** O trecho da seleção que vale para o botão (null: seleção acidental ou vazia). */
export function selecaoQueVale(view: EditorView) {
  const sel = view.state.selection;
  if (sel.ranges.length !== 1) return null;
  const r = sel.main;
  if (r.empty) return null;
  if (view.state.sliceDoc(r.from, r.to).replace(/\s+/g, '').length < MINIMO) return null;
  return { from: r.from, to: r.to, head: r.head };
}

function plugin(g: GanchosDaSelecao) {
  return ViewPlugin.fromClass(
    class {
      pressionado = false;
      relogio: ReturnType<typeof setTimeout> | null = null;
      assentada: { from: number; to: number; head: number } | null = null;
      ultimo = '';
      baixo: (e: MouseEvent) => void;
      cima: () => void;
      rolou: () => void;

      constructor(readonly view: EditorView) {
        this.baixo = (e) => {
          if (e.button !== 0) return;
          this.pressionado = true;
          this.esconder();
        };
        this.cima = () => {
          if (!this.pressionado) return;
          this.pressionado = false;
          this.agendar();
        };
        this.rolou = () => this.medir();
        view.contentDOM.addEventListener('mousedown', this.baixo);
        view.dom.ownerDocument.addEventListener('mouseup', this.cima);
        view.scrollDOM.addEventListener('scroll', this.rolou, { passive: true });
        this.medir();
      }

      update(u: ViewUpdate) {
        const ancorou = u.transactions.some((t) => t.effects.some((e) => e.is(ancorar)));
        if (u.docChanged || ancorou || (u.focusChanged && !u.view.hasFocus)) this.esconder();
        else if (u.selectionSet) {
          this.esconder();
          if (!this.pressionado) this.agendar();
        } else if (u.focusChanged && u.view.hasFocus && !this.pressionado) this.agendar();
        if (u.docChanged || u.selectionSet || u.focusChanged || u.geometryChanged || u.viewportChanged || ancorou) this.medir();
      }

      parar() {
        if (this.relogio) clearTimeout(this.relogio);
        this.relogio = null;
      }

      esconder() {
        this.parar();
        if (!this.assentada) return;
        this.assentada = null;
        this.medir();
      }

      agendar() {
        this.parar();
        this.relogio = setTimeout(() => {
          this.relogio = null;
          if (this.pressionado) return;
          this.assentada = selecaoQueVale(this.view);
          this.medir();
        }, ESPERA);
      }

      /** Esc esconde o botão; se não havia botão, fecha o balão. */
      esc() {
        if (this.assentada) {
          this.esconder();
          return true;
        }
        return g.aoEsc();
      }

      medir() {
        this.view.requestMeasure({
          key: this,
          read: (v): Flutuante => {
            const caixa = v.dom.getBoundingClientRect();
            const vis = v.scrollDOM.getBoundingClientRect();
            const visivel = { topo: vis.top - caixa.top, base: vis.bottom - caixa.top, largura: vis.width };
            let botao: Flutuante['botao'] = null;
            const a = this.assentada;
            if (a && selecaoQueVale(v)) {
              // o mouse soltou no fim: o botão fica embaixo; seleção feita para cima: fica em cima
              const acima = a.head === a.from;
              // fora do trecho desenhado não há coordenada exata: vale a linha inteira
              const linha = v.lineBlockAt(a.head);
              const c = v.coordsAtPos(a.head, acima ? 1 : -1) ?? {
                left: v.contentDOM.getBoundingClientRect().left,
                top: v.documentTop + linha.top,
                bottom: v.documentTop + linha.bottom,
              };
              if (!vis.height || (c.bottom >= vis.top && c.top <= vis.bottom)) {
                botao = { x: c.left - caixa.left, y: (acima ? c.top : c.bottom) - caixa.top, acima };
              }
            }
            let ancora: Flutuante['ancora'] = null;
            const r = v.state.field(campoAncora, false);
            if (r) {
              const docTopo = v.documentTop - caixa.top;
              ancora = {
                topo: docTopo + v.lineBlockAt(r.from).top,
                base: docTopo + v.lineBlockAt(r.to).bottom,
                x: v.contentDOM.getBoundingClientRect().left - caixa.left,
              };
            }
            return { botao, ancora, visivel };
          },
          write: (f) => {
            const texto = JSON.stringify(f);
            if (texto === this.ultimo) return;
            this.ultimo = texto;
            g.aoFlutuar(f);
          },
        });
      }

      destroy() {
        this.parar();
        this.view.contentDOM.removeEventListener('mousedown', this.baixo);
        this.view.dom.ownerDocument.removeEventListener('mouseup', this.cima);
        this.view.scrollDOM.removeEventListener('scroll', this.rolou);
      }
    },
  );
}

/** Esc vem antes do Esc padrão (que desfaz a seleção), mas não come o que fecha as sugestões ou a busca. */
function teclaEsc(medidor: ReturnType<typeof plugin>) {
  return Prec.highest(
    keymap.of([
      {
        key: 'Escape',
        run(v) {
          if (v.dom.querySelector('.cm-tooltip-autocomplete, .cm-panel.cm-search')) return false;
          return v.plugin(medidor)?.esc() ?? false;
        },
      },
    ]),
  );
}

/** O botão Explicar e o balão da explicação, medidos para a tela. */
export function explicarNaSelecao(g: GanchosDaSelecao): Extension {
  const medidor = plugin(g);
  return [campoAncora, medidor, teclaEsc(medidor)];
}
