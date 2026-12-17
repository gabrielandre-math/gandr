// Ao digitar: as letras novas surgem com um fade curto e o cursor desliza
// (preferência "Animar o que você digita"), e um som de teclado bem baixo
// (preferência "Som de teclado", com cinco timbres para escolher). O som é
// gerado na hora pelo Web Audio, sem arquivo de áudio: ruído filtrado para os
// estalos e tons curtos para o corpo, a madeira, a gota e a campainha.
//
// Desempenho: a animação só marca os trechos digitados nos últimos 240 ms
// (no máximo 48), mapeados a cada edição, então o custo não cresce com o
// tamanho do arquivo. Colar, desfazer e trocar todo o texto não animam.
import { StateEffect, RangeSetBuilder, type Transaction } from '@codemirror/state';
import { ViewPlugin, Decoration, EditorView, type ViewUpdate, type DecorationSet } from '@codemirror/view';
import { useEstado, type TimbreDigitacao } from '../estado';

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

const variar = (x: number, quanto: number) => x * (1 + (Math.random() * 2 - 1) * quanto);

/** Ruído num filtro, com subida curta e queda exponencial: o estalo de uma tecla. */
function estalo(ctx: AudioContext, saida: AudioNode, t: number, o: { filtro: BiquadFilterType; freq: number; q: number; pico: number; dura: number; atraso?: number }) {
  const ini = t + (o.atraso || 0);
  const fonte = ctx.createBufferSource();
  fonte.buffer = ruido;
  fonte.playbackRate.value = variar(1, 0.08);
  const filtro = ctx.createBiquadFilter();
  filtro.type = o.filtro;
  filtro.frequency.value = variar(o.freq, 0.1);
  filtro.Q.value = o.q;
  const env = ctx.createGain();
  env.gain.setValueAtTime(0, ini);
  env.gain.linearRampToValueAtTime(o.pico, ini + 0.0015);
  env.gain.exponentialRampToValueAtTime(0.0001, ini + o.dura);
  fonte.connect(filtro).connect(env).connect(saida);
  fonte.start(ini, Math.random() * 0.03, o.dura + 0.01);
}

/** Um tom curto que desliza de uma frequência a outra: o corpo, a madeira, a gota, a campainha. */
function tom(ctx: AudioContext, saida: AudioNode, t: number, o: { onda: OscillatorType; de: number; ate: number; pico: number; dura: number; atraso?: number; subida?: number }) {
  const ini = t + (o.atraso || 0);
  const osc = ctx.createOscillator();
  osc.type = o.onda;
  const de = variar(o.de, 0.04);
  osc.frequency.setValueAtTime(de, ini);
  osc.frequency.exponentialRampToValueAtTime(de * (o.ate / o.de), ini + Math.min(o.dura, 0.05));
  const env = ctx.createGain();
  env.gain.setValueAtTime(0, ini);
  env.gain.linearRampToValueAtTime(o.pico, ini + (o.subida || 0.002));
  env.gain.exponentialRampToValueAtTime(0.0001, ini + o.dura);
  osc.connect(env).connect(saida);
  osc.start(ini);
  osc.stop(ini + o.dura + 0.01);
}

type Receita = (ctx: AudioContext, saida: AudioNode, t: number, tecla: Tecla, pico: number) => void;

/** A altura de cada tecla num timbre: letra, espaço, Enter e apagar. */
const altura = (letra: number, espaco: number, enter: number, apagar: number) => ({ letra, espaco, enter, apagar });

const SUAVE = {
  estalo: altura(2300, 1250, 1000, 2900),
  corpo: altura(210, 140, 118, 250),
  dura: altura(0.045, 0.07, 0.085, 0.035),
  forca: altura(1, 0.9, 0.95, 0.65),
};
const MECANICO = { clique: altura(4300, 3600, 3400, 4800), retorno: altura(1700, 1050, 900, 2000), forca: altura(1, 0.95, 1, 0.7) };
const MADEIRA = { nota: altura(820, 560, 470, 980), forca: altura(1, 0.9, 0.95, 0.7) };
const MAQUINA = { corpo: altura(1350, 820, 700, 1600), forca: altura(1, 0.9, 1, 0.7) };
const GOTA = { nota: altura(880, 620, 520, 1100), forca: altura(1, 0.85, 0.9, 0.7) };

/** Como cada timbre toca uma tecla. Nenhuma parte passa do pico, que vem do volume. */
const RECEITAS: Record<TimbreDigitacao, Receita> = {
  suave(ctx, saida, t, k, pico) {
    const p = pico * SUAVE.forca[k];
    estalo(ctx, saida, t, { filtro: 'bandpass', freq: SUAVE.estalo[k], q: 0.9, pico: p, dura: SUAVE.dura[k] });
    tom(ctx, saida, t, { onda: 'sine', de: SUAVE.corpo[k], ate: SUAVE.corpo[k] * 0.7, pico: p * 0.45, dura: SUAVE.dura[k] * 0.8 });
  },
  mecanico(ctx, saida, t, k, pico) {
    const p = pico * MECANICO.forca[k];
    // o clique do mecanismo e, 11 ms depois, a tecla batendo no fundo
    estalo(ctx, saida, t, { filtro: 'bandpass', freq: MECANICO.clique[k], q: 1.6, pico: p * 0.75, dura: 0.018 });
    estalo(ctx, saida, t, { filtro: 'bandpass', freq: MECANICO.retorno[k], q: 1.2, pico: p, dura: k === 'espaco' || k === 'enter' ? 0.06 : 0.04, atraso: 0.011 });
    tom(ctx, saida, t, { onda: 'sine', de: 170, ate: 115, pico: p * 0.3, dura: 0.035, atraso: 0.011 });
  },
  madeira(ctx, saida, t, k, pico) {
    const p = pico * MADEIRA.forca[k];
    const f = MADEIRA.nota[k];
    tom(ctx, saida, t, { onda: 'triangle', de: f, ate: f * 0.94, pico: p * 0.8, dura: 0.075, subida: 0.001 });
    tom(ctx, saida, t, { onda: 'sine', de: f * 2.7, ate: f * 2.6, pico: p * 0.2, dura: 0.03, subida: 0.001 });
    estalo(ctx, saida, t, { filtro: 'bandpass', freq: f * 2.2, q: 5, pico: p * 0.5, dura: 0.022 });
  },
  maquina(ctx, saida, t, k, pico) {
    const p = pico * MAQUINA.forca[k];
    // o tipo batendo no papel: seco e agudo, com o corpo da máquina logo atrás
    estalo(ctx, saida, t, { filtro: 'highpass', freq: 2600, q: 0.7, pico: p * 0.85, dura: 0.014 });
    estalo(ctx, saida, t, { filtro: 'bandpass', freq: MAQUINA.corpo[k], q: 2.4, pico: p, dura: k === 'espaco' ? 0.07 : 0.05, atraso: 0.004 });
    if (k === 'enter') {
      // a campainha do fim da linha, baixa e curta
      tom(ctx, saida, t, { onda: 'sine', de: 1760, ate: 1760, pico: p * 0.22, dura: 0.55, atraso: 0.06, subida: 0.003 });
      tom(ctx, saida, t, { onda: 'sine', de: 2637, ate: 2637, pico: p * 0.1, dura: 0.35, atraso: 0.06, subida: 0.003 });
    }
  },
  gota(ctx, saida, t, k, pico) {
    const p = pico * GOTA.forca[k];
    const f = GOTA.nota[k];
    tom(ctx, saida, t, { onda: 'sine', de: f, ate: f * 1.7, pico: p * 0.7, dura: 0.07, subida: 0.003 });
  },
};

/** Os sons para escolher, na ordem das Preferências. */
export const TIMBRES: { id: TimbreDigitacao; nome: string; descricao: string }[] = [
  { id: 'suave', nome: 'Suave', descricao: 'Estalo abafado e curto, quase só o toque.' },
  { id: 'mecanico', nome: 'Mecânico', descricao: 'Clique e a tecla batendo no fundo, como um teclado mecânico.' },
  { id: 'madeira', nome: 'Madeira', descricao: 'Toque oco e redondo, cada tecla numa nota.' },
  { id: 'maquina', nome: 'Máquina de escrever', descricao: 'Batida seca no papel; o Enter toca a campainha.' },
  { id: 'gota', nome: 'Gota', descricao: 'Um plim curto que sobe, sem estalo.' },
];

/** Toca uma tecla. `forcar` ignora a preferência (a amostra nas Preferências); `timbre` troca o som escolhido. */
export function tocarTecla(tipo: Tecla, forcar = false, timbre?: TimbreDigitacao) {
  if (!forcar && !somLigado()) return;
  const agora = performance.now();
  if (agora - ultimoSom < 22) return; // tecla segurada: não empilha estalos
  ultimoSom = agora;
  const ctx = audio();
  if (!ctx || !ruido) return;
  const p = preferencias();
  const pico = ganhoDoVolume(p.volumeDigitacao);
  if (pico <= 0) return;
  const receita = RECEITAS[timbre || p.timbreDigitacao] || RECEITAS.suave;
  const t = ctx.currentTime + 0.002;
  const suave = ctx.createBiquadFilter();
  suave.type = 'lowpass';
  suave.frequency.value = 5200;
  suave.connect(ctx.destination);
  receita(ctx, suave, t, tipo, pico);
}

const AMOSTRA: [Tecla, number][] = [['letra', 0], ['letra', 120], ['letra', 215], ['espaco', 340], ['letra', 470], ['enter', 600]];
let amostraAtual: ReturnType<typeof setTimeout>[] = [];

/** Uma frase curta digitada com o timbre: o que toca ao escolher um som nas Preferências. */
export function tocarAmostra(timbre: TimbreDigitacao) {
  for (const r of amostraAtual) clearTimeout(r);
  amostraAtual = AMOSTRA.map(([tecla, ms]) => setTimeout(() => tocarTecla(tecla, true, timbre), ms));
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
