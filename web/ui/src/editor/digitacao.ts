// Ao digitar: as letras novas surgem com um fade curto e o cursor desliza
// (preferência "Animar o que você digita"), e um som de teclado bem baixo
// (preferência "Som de teclado"). O som é gerado na hora pelo Web Audio, sem
// arquivo de áudio: um estalo de ruído filtrado e um corpo grave curto.
//
// Desempenho: a animação só marca os trechos digitados nos últimos 240 ms
// (no máximo 48), mapeados a cada edição, então o custo não cresce com o
// tamanho do arquivo. Colar, desfazer e trocar todo o texto não animam.
import { StateEffect, RangeSetBuilder, type Transaction } from '@codemirror/state';
import { ViewPlugin, Decoration, EditorView, type ViewUpdate, type DecorationSet } from '@codemirror/view';
import { useEstado } from '../estado';

/** Quanto dura a animação de cada letra (o CSS usa o mesmo valor). */
export const DURACAO_TINTA = 240;
/** Quantos trechos animam ao mesmo tempo, no máximo. */
const MAX_TRECHOS = 48;
/** Um trecho digitado maior que isso (autocompletar longo, por exemplo) não anima. */
const MAX_TAMANHO = 40;

function preferencias() {
  return useEstado.getState().preferencias;
}

/** O sistema ou a preferência Reduzir animações pedem menos movimento. */
function movimentoReduzido() {
  if (typeof document === 'undefined') return true;
  if (document.documentElement.dataset.movimento === 'reduzido') return true;
  return typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/** Se a animação das letras está valendo agora. */
export function animando() {
  return preferencias().animarDigitacao && !movimentoReduzido();
}

/** Se o som está valendo agora (no modo prova ele fica mudo). */
export function somLigado() {
  const p = preferencias();
  return p.somDigitacao && p.volumeDigitacao > 0 && !useEstado.getState().iaProva;
}

// ----- animação das letras ---------------------------------------------------------------

interface Trecho {
  de: number;
  ate: number;
  quando: number;
  id: number;
  /** Só letras e números: pode subir. Símbolos só aparecem, para não desfazer as ligaduras (=>, !=) no meio. */
  palavra: boolean;
}

const limparEfeito = StateEffect.define<null>();

function digitado(tr: Transaction) {
  // input.type: letras, espaço, Enter e os pares do fecha-parênteses; input.complete: o autocompletar
  return (tr.isUserEvent('input.type') && !tr.isUserEvent('input.type.compose')) || tr.isUserEvent('input.complete');
}

const tinta = ViewPlugin.fromClass(
  class {
    trechos: Trecho[] = [];
    deco: DecorationSet = Decoration.none;
    relogio: ReturnType<typeof setTimeout> | null = null;
    proximo = 1;

    constructor(readonly view: EditorView) {}

    update(u: ViewUpdate) {
      if (!u.docChanged) {
        if (u.transactions.some((t) => t.effects.some((e) => e.is(limparEfeito)))) this.desenhar();
        return;
      }
      const ligado = animando();
      const agora = performance.now();
      for (const tr of u.transactions) {
        if (!tr.docChanged) continue;
        if (this.trechos.length) {
          const mapeados: Trecho[] = [];
          for (const t of this.trechos) {
            const de = tr.changes.mapPos(t.de, 1);
            const ate = tr.changes.mapPos(t.ate, -1);
            if (ate > de) mapeados.push({ ...t, de, ate });
          }
          this.trechos = mapeados;
        }
        if (!ligado || !digitado(tr)) continue;
        tr.changes.iterChanges((_fa, _ta, fb, _tb, inserido) => {
          const texto = inserido.toString();
          // só o que aparece: tira a quebra de linha e o recuo que o Enter põe
          const corte = texto.lastIndexOf('\n');
          const ini = corte >= 0 ? fb + corte + 1 : fb;
          const resto = corte >= 0 ? texto.slice(corte + 1) : texto;
          const visivel = resto.replace(/^\s+/, '');
          if (!visivel || visivel.length > MAX_TAMANHO) return;
          const de = ini + (resto.length - visivel.length);
          this.trechos.push({ de, ate: de + visivel.length, quando: agora, id: this.proximo++, palavra: /^[\p{L}\p{N}_]+$/u.test(visivel) });
        });
      }
      if (this.trechos.length > MAX_TRECHOS) this.trechos.splice(0, this.trechos.length - MAX_TRECHOS);
      this.desenhar();
    }

    desenhar() {
      const agora = performance.now();
      this.trechos = this.trechos.filter((t) => agora - t.quando < DURACAO_TINTA + 40);
      if (!this.trechos.length) {
        this.deco = Decoration.none;
        return;
      }
      const b = new RangeSetBuilder<Decoration>();
      for (const t of [...this.trechos].sort((a, z) => a.de - z.de || a.ate - z.ate)) {
        // um atributo diferente por trecho: dois trechos vizinhos não viram um só (o que reiniciaria a animação do primeiro)
        b.add(t.de, t.ate, Decoration.mark({ class: t.palavra ? 'cm-tinta cm-tinta-sobe' : 'cm-tinta', attributes: { 'data-tinta': String(t.id) } }));
      }
      this.deco = b.finish();
      this.agendar();
    }

    agendar() {
      if (this.relogio !== null) return;
      this.relogio = setTimeout(() => {
        this.relogio = null;
        if (this.trechos.length) this.view.dispatch({ effects: limparEfeito.of(null) });
      }, DURACAO_TINTA + 60);
    }

    destroy() {
      if (this.relogio !== null) clearTimeout(this.relogio);
    }
  },
  { decorations: (p) => p.deco },
);

// ----- som -------------------------------------------------------------------------------

export type Tecla = 'letra' | 'espaco' | 'enter' | 'apagar';

/** Cor de cada tecla: frequência do estalo, do corpo, duração e força. */
const TIMBRE: Record<Tecla, { estalo: number; corpo: number; dura: number; forca: number }> = {
  letra: { estalo: 2300, corpo: 210, dura: 0.045, forca: 1 },
  espaco: { estalo: 1250, corpo: 140, dura: 0.07, forca: 0.9 },
  enter: { estalo: 1000, corpo: 118, dura: 0.085, forca: 0.95 },
  apagar: { estalo: 2900, corpo: 250, dura: 0.035, forca: 0.65 },
};

let contexto: AudioContext | null = null;
let ruido: AudioBuffer | null = null;
let ultimoSom = 0;

function audio(): AudioContext | null {
  if (!contexto) {
    const Ctor = (globalThis as unknown as { AudioContext?: typeof AudioContext; webkitAudioContext?: typeof AudioContext }).AudioContext
      || (globalThis as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!Ctor) return null;
    try {
      contexto = new Ctor();
    } catch {
      return null;
    }
    // 80 ms de ruído branco, sorteado uma vez; cada tecla toca um pedaço diferente
    const n = Math.round(contexto.sampleRate * 0.08);
    ruido = contexto.createBuffer(1, n, contexto.sampleRate);
    const dados = ruido.getChannelData(0);
    for (let i = 0; i < n; i++) dados[i] = Math.random() * 2 - 1;
  }
  if (contexto.state === 'suspended') contexto.resume().catch(() => {});
  return contexto;
}

/** O ganho de saída para o volume de 0 a 100 (curva quadrática: o meio já é baixo). */
export function ganhoDoVolume(volume: number) {
  const v = Math.max(0, Math.min(100, volume)) / 100;
  return 0.35 * v * v;
}

/** Toca uma tecla. `forcar` ignora a preferência (o teste do volume nas Preferências). */
export function tocarTecla(tipo: Tecla, forcar = false) {
  if (!forcar && !somLigado()) return;
  const agora = performance.now();
  if (agora - ultimoSom < 22) return; // tecla segurada: não empilha estalos
  ultimoSom = agora;
  const ctx = audio();
  if (!ctx || !ruido) return;
  const tim = TIMBRE[tipo];
  const pico = ganhoDoVolume(preferencias().volumeDigitacao) * tim.forca;
  if (pico <= 0) return;
  const t = ctx.currentTime + 0.002;
  const variar = (x: number, quanto: number) => x * (1 + (Math.random() * 2 - 1) * quanto);

  const fim = ctx.createGain();
  fim.gain.value = 1;
  const suave = ctx.createBiquadFilter();
  suave.type = 'lowpass';
  suave.frequency.value = 5200;
  suave.connect(fim).connect(ctx.destination);

  // estalo: ruído num passa-faixa, com subida de 1,5 ms e queda exponencial
  const fonte = ctx.createBufferSource();
  fonte.buffer = ruido;
  fonte.playbackRate.value = variar(1, 0.08);
  const faixa = ctx.createBiquadFilter();
  faixa.type = 'bandpass';
  faixa.frequency.value = variar(tim.estalo, 0.12);
  faixa.Q.value = 0.9;
  const env = ctx.createGain();
  env.gain.setValueAtTime(0, t);
  env.gain.linearRampToValueAtTime(pico, t + 0.0015);
  env.gain.exponentialRampToValueAtTime(0.0001, t + tim.dura);
  fonte.connect(faixa).connect(env).connect(suave);
  fonte.start(t, Math.random() * 0.03, tim.dura + 0.01);

  // corpo: um seno grave bem curto, a "batida" da tecla no fundo
  const osc = ctx.createOscillator();
  osc.type = 'sine';
  osc.frequency.setValueAtTime(variar(tim.corpo, 0.06), t);
  osc.frequency.exponentialRampToValueAtTime(tim.corpo * 0.7, t + tim.dura);
  const envCorpo = ctx.createGain();
  envCorpo.gain.setValueAtTime(0, t);
  envCorpo.gain.linearRampToValueAtTime(pico * 0.45, t + 0.002);
  envCorpo.gain.exponentialRampToValueAtTime(0.0001, t + tim.dura * 0.8);
  osc.connect(envCorpo).connect(suave);
  osc.start(t);
  osc.stop(t + tim.dura + 0.01);
}

/** Que som a transação pede (null: nenhum). */
export function teclaDaTransacao(tr: Transaction): Tecla | null {
  if (!tr.docChanged) return null;
  if (tr.isUserEvent('delete')) return 'apagar';
  if (!tr.isUserEvent('input.type')) return null;
  let texto = '';
  tr.changes.iterChanges((_a, _b, _c, _d, ins) => {
    if (!texto) texto = ins.toString();
  });
  if (texto.includes('\n')) return 'enter';
  if (/^[ \t]+$/.test(texto)) return 'espaco';
  return 'letra';
}

const somAoDigitar = EditorView.updateListener.of((u) => {
  if (!u.docChanged) return;
  for (const tr of u.transactions) {
    const tecla = teclaDaTransacao(tr);
    if (tecla) {
      tocarTecla(tecla);
      return;
    }
  }
});

/** As extensões do editor para a animação e o som ao digitar. */
export function digitacao() {
  return [tinta, somAoDigitar];
}
