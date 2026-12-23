// Trabalhadores: o gandr.wasm roda num Web Worker (trabalhador.js), para a
// página não travar. Um para executar (Parar encerra e recomeça), um auxiliar
// para verificar, formatar e desenhar enquanto o aluno digita, e um do
// terminal, criado quando a aba abre. No app de computador cada trabalhador é
// um canal do núcleo nativo (nativo.ts), com as mesmas operações.

import { NATIVO, CanalNativo, type AoPedaco } from './nativo';

export type { AoPedaco };
let decodificador: TextDecoder | null = null;
const decodificar = (bytes: Uint8Array) => (decodificador ??= new TextDecoder()).decode(bytes);

/** Quanto do gandr.wasm já chegou, de 0 a 100. Só na internet lenta dá tempo de ver. */
export const baixando: { avisar: (parte: number) => void } = { avisar: () => {} };

/**
 * Na primeira visita, o gandr.wasm que está chegando já fica para o uso sem internet: o offline.js acha a cópia, confere
 * a soma e não baixa os mesmos megabytes de novo (e apaga esta caixa depois).
 */
function guardarParaDepois(r: Response) {
  if (!('caches' in window) || !navigator.serviceWorker || navigator.serviceWorker.controller) return;
  const copia = r.clone();
  void caches.open('gandr-editor-visita').then((c) => c.put('gandr.wasm', copia)).catch(() => undefined); // sem espaço: baixa depois
}

/** O gandr.wasm em pedaços, contando o que chega (o tamanho aberto vem escrito no index.html). */
async function baixarWasm(): Promise<Response> {
  const r = await fetch('gandr.wasm');
  const total = Number(document.querySelector('meta[name=gandr-tamanho]')?.getAttribute('content')) || 0;
  if (!r.ok || !r.body || !total) return r;
  guardarParaDepois(r);
  let chegou = 0;
  let dito = -1;
  const leitor = r.body.getReader();
  const corpo = new ReadableStream<Uint8Array>({
    async pull(saida) {
      const { done, value } = await leitor.read();
      if (done) return saida.close();
      chegou += value.length;
      const parte = Math.min(100, Math.floor((chegou / total) * 100));
      if (parte !== dito) baixando.avisar((dito = parte));
      saida.enqueue(value);
    },
    cancel: (motivo) => leitor.cancel(motivo),
  });
  return new Response(corpo, { headers: { 'Content-Type': 'application/wasm' } });
}

let moduloWasm: WebAssembly.Module | null = null;
const moduloPronto = (async () => {
  if (NATIVO) return;
  try {
    if (WebAssembly.compileStreaming) moduloWasm = await WebAssembly.compileStreaming(baixarWasm());
    else moduloWasm = await WebAssembly.compile(await (await baixarWasm()).arrayBuffer());
  } catch {
    try {
      moduloWasm = await WebAssembly.compile(await (await fetch('gandr.wasm')).arrayBuffer());
    } catch {
      moduloWasm = null; // cada trabalhador tenta baixar sozinho
    }
  }
})();

// `leia` interativo que espera a resposta no próprio trabalhador: precisa de
// SharedArrayBuffer, que o navegador só libera com isolamento de origem
// (cabeçalhos COOP e COEP; veja web/servir.py). Sem isso, o editor reexecuta.
export const ENTRADA_BLOQUEANTE =
  NATIVO || (typeof SharedArrayBuffer === 'function' && typeof Atomics === 'object' && self.crossOriginIsolated === true);
const TAMANHO_CANAL = 8 + 64 * 1024;

export interface ErroParado extends Error {
  parado?: boolean;
}

interface Pendente {
  resolver: (v: any) => void;
  rejeitar: (e: Error) => void;
}

export class Trabalhador {
  nome: string;
  private seq = 0;
  private pendentes = new Map<number, Pendente>();
  private fluxos = new Map<number, AoPedaco>();
  private w: Worker | null = null;
  private falha: string | null = null;
  private canal: SharedArrayBuffer | null = null;
  private nativo: CanalNativo | null = null;
  carregado!: Promise<{ ok: boolean; versao?: string; erro?: string }>;
  private aoCarregar!: (r: { ok: boolean; versao?: string; erro?: string }) => void;
  aoPedirEntrada: ((m: { saida: string }) => void) | null = null;

  constructor(nome: string) {
    this.nome = nome;
    this.iniciar();
  }

  private iniciar() {
    this.carregado = new Promise((r) => {
      this.aoCarregar = r;
    });
    if (NATIVO) {
      this.nativo ??= new CanalNativo(this.nome, (m) => {
        if (this.aoPedirEntrada) this.aoPedirEntrada(m);
        else this.responderEntrada(null);
      });
      this.nativo.carregar().then(this.aoCarregar);
      return;
    }
    try {
      this.w = new Worker('trabalhador.js');
      this.falha = null;
    } catch (e) {
      // sem Worker (página aberta como arquivo, sandbox sem permissão...):
      // a interface abre do mesmo jeito e avisa que não dá para rodar.
      this.w = null;
      this.falha = 'o navegador não deixou abrir o trabalhador (' + ((e as Error).message || 'sem Worker') + ')';
      this.aoCarregar({ ok: false, erro: this.falha });
      return;
    }
    const w = this.w;
    w.onmessage = (ev) => this.receber(ev.data);
    w.onerror = (ev) => {
      ev.preventDefault();
      this.falharTodos(new Error(ev.message || 'erro no trabalhador'));
      this.aoCarregar({ ok: false, erro: ev.message || 'o trabalhador não abriu' });
    };
    this.canal = ENTRADA_BLOQUEANTE ? new SharedArrayBuffer(TAMANHO_CANAL) : null;
    moduloPronto.then(() => {
      try {
        w.postMessage({ tipo: 'iniciar', modulo: moduloWasm, canal: this.canal });
      } catch {
        w.postMessage({ tipo: 'iniciar', modulo: null, canal: this.canal });
      }
    });
  }

  private receber(m: any) {
    if (m.tipo === 'pronto') return this.aoCarregar({ ok: true, versao: m.versao });
    if (m.tipo === 'falhou') return this.aoCarregar({ ok: false, erro: m.erro });
    if (m.tipo === 'pedirEntrada') {
      if (this.aoPedirEntrada) this.aoPedirEntrada(m);
      else this.responderEntrada(null);
      return;
    }
    if (m.tipo === 'pedacos') {
      const f = this.fluxos.get(m.id);
      if (f) for (const p of m.lista) f(p.tipo, decodificar(p.bytes));
      return;
    }
    const p = this.pendentes.get(m.id);
    if (!p) return;
    this.pendentes.delete(m.id);
    this.fluxos.delete(m.id);
    if (m.ok) p.resolver(m.resultado);
    else p.rejeitar(new Error(m.erro));
  }

  private falharTodos(erro: Error) {
    for (const p of this.pendentes.values()) p.rejeitar(erro);
    this.pendentes.clear();
    this.fluxos.clear();
  }

  chamar<T = any>(op: string, ...args: unknown[]): Promise<T> {
    return new Promise((resolver, rejeitar) => {
      const id = ++this.seq;
      if (this.nativo) {
        this.pendentes.set(id, { resolver, rejeitar });
        this.nativo.chamar(op, args).then(
          (r) => this.receber({ id, ok: true, resultado: r }),
          (e) => this.receber({ id, ok: false, erro: String((e as Error)?.message || e) }),
        );
        return;
      }
      if (!this.w) return rejeitar(new Error(this.falha || 'trabalhador indisponível'));
      this.pendentes.set(id, { resolver, rejeitar });
      // a função que recebe a saída em fluxo fica aqui; o trabalhador só sabe
      // que deve transmitir
      const opcoes = op === 'executarInterativo' ? (args[3] as { aoPedaco?: AoPedaco } | undefined) : undefined;
      if (opcoes && typeof opcoes.aoPedaco === 'function') {
        this.fluxos.set(id, opcoes.aoPedaco);
        args = [...args.slice(0, 3), { ...opcoes, aoPedaco: undefined, transmitir: true }];
      }
      this.w.postMessage({ id, op, args });
    });
  }

  /** Responde a um pedido de linha (null: fim da entrada). */
  responderEntrada(linha: string | null) {
    if (this.nativo) return this.nativo.responderEntrada(linha);
    if (!this.canal) return;
    const ctl = new Int32Array(this.canal, 0, 2);
    if (linha === null) Atomics.store(ctl, 0, 2);
    else {
      const bytes = new TextEncoder().encode(linha).subarray(0, TAMANHO_CANAL - 8);
      new Uint8Array(this.canal, 8, bytes.length).set(bytes);
      Atomics.store(ctl, 1, bytes.length);
      Atomics.store(ctl, 0, 1);
    }
    Atomics.notify(ctl, 0);
  }

  /** Encerra o que estiver rodando e começa um trabalhador novo. */
  reiniciar() {
    const erro: ErroParado = new Error('parado');
    erro.parado = true;
    if (this.nativo) {
      // o canal continua o mesmo: para o programa e descarta a fila
      this.nativo.parar();
      this.falharTodos(erro);
      return;
    }
    this.w?.terminate();
    this.falharTodos(erro);
    this.iniciar();
  }
}
