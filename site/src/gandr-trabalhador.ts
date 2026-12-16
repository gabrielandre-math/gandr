// Web Worker do editor do topo: o programa roda fora da página, que continua
// respondendo, e o botão Parar encerra o trabalhador.

import { atender, compilarModulo, type Pedido } from './gandr-wasm';

let modulo: Promise<WebAssembly.Module> | null = null;

self.onmessage = async (ev: MessageEvent<{ id: number; url: string; pedido: Pedido }>) => {
  const { id, url, pedido } = ev.data;
  try {
    modulo ??= compilarModulo(url);
    const m = await modulo;
    const inicio = performance.now();
    const resposta = atender(m, pedido);
    self.postMessage({ id, ok: true, resposta, ms: performance.now() - inicio });
  } catch (erro) {
    if (!(erro instanceof WebAssembly.RuntimeError)) modulo = null;
    self.postMessage({ id, ok: false, erro: erro instanceof Error ? erro.message : String(erro) });
  }
};
