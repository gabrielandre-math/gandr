// Ponte entre o JavaScript e o gandr.wasm (sem bibliotecas).
//
// Protocolo do ABI (detalhes em crates/gandr_web/src/abi.rs):
//   - texto de entrada: alocar(n), copiar os n bytes UTF-8, passar (ptr, n),
//     liberar(ptr, n) depois da chamada;
//   - resposta: ponteiro r para [4 bytes de tamanho n, little-endian][n bytes UTF-8],
//     devolvido com liberar(r, 4 + n);
//   - números vão como f64 (0 ou negativo: use o padrão).
//
// As operações estão em chamadas.js (carregue antes desta ponte).
// Serve ao Web Worker (importScripts) e aos testes no Node (require).

(function (raiz) {
  'use strict';

  const Chamadas = typeof module !== 'undefined' && module.exports ? require('./chamadas.js') : raiz.GandrChamadas;

  const codificador = new TextEncoder();
  const decodificador = new TextDecoder();

  /**
   * Cria a ponte a partir de um WebAssembly.Module já compilado.
   * Se o .wasm parar com um erro interno (armadilha), a instância é recriada
   * na próxima chamada, para um programa com problema não estragar os seguintes.
   */
  function criarGandr(modulo) {
    let ex = null;
    // Quem responde aos pedidos de linha do `leia` interativo durante uma
    // chamada a executarInterativo: (texto escrito desde o último pedido) ->
    // linha (texto), null (fim da entrada) ou undefined (ainda não há resposta).
    let pedirAtual = null;
    // Quem recebe os pedaços da saída em fluxo: (tipo, bytes UTF-8 copiados).
    let pedacoAtual = null;

    function transmitir(tipo, p, n) {
      if (pedacoAtual) pedacoAtual(tipo, new Uint8Array(ex.memory.buffer, p, n).slice());
    }
    const relogio = typeof performance !== 'undefined' ? () => performance.now() : () => Date.now();

    function pedirLinha(p, n, buf, cap) {
      const e = ex;
      const novo = decodificador.decode(new Uint8Array(e.memory.buffer, p, n).slice());
      const r = pedirAtual ? pedirAtual(novo) : null;
      if (r === undefined) return -2;
      if (r === null) return -1;
      const bytes = codificador.encode(String(r)).subarray(0, cap);
      new Uint8Array(e.memory.buffer, buf, bytes.length).set(bytes);
      return bytes.length;
    }

    function instancia() {
      if (!ex) ex = new WebAssembly.Instance(modulo, { gandr: { pedir_linha: pedirLinha, transmitir, agora_ms: relogio } }).exports;
      return ex;
    }

    function passar(e, texto) {
      const bytes = codificador.encode(String(texto ?? ''));
      const p = e.alocar(bytes.length);
      new Uint8Array(e.memory.buffer, p, bytes.length).set(bytes);
      return [p, bytes.length];
    }

    function receber(e, r) {
      const n = new DataView(e.memory.buffer).getUint32(r, true);
      const texto = decodificador.decode(new Uint8Array(e.memory.buffer, r + 4, n).slice());
      e.liberar(r, 4 + n);
      return texto;
    }

    /** Chama uma exportação com textos e números; devolve o texto da resposta. */
    function chamarTexto(nome, textos, numeros = []) {
      const e = instancia();
      const pares = [];
      try {
        for (const t of textos) pares.push(passar(e, t));
        const args = [];
        for (const [p, n] of pares) args.push(p, n);
        for (const x of numeros) args.push(Number(x) || 0);
        return receber(e, e[nome](...args));
      } catch (erro) {
        const mb = Math.round(e.memory.buffer.byteLength / 1048576);
        ex = null; // a memória pode ter ficado num estado ruim: recomeça
        const msg = erro && erro.message ? erro.message : String(erro);
        if (mb >= 1024 && /unreachable|memory|alloc|out of bounds/i.test(msg)) {
          const falta = new Error(
            `faltou memória: o programa chegou a usar ${mb} MB, o máximo que o navegador deixa para um programa. ` +
              'Guarde menos itens de uma vez ou rode no app de computador, que usa a memória do sistema.',
          );
          falta.memoria = mb;
          throw falta;
        }
        throw new Error(`erro interno do Gandr ao chamar ${nome}: ${msg}`);
      } finally {
        if (ex) for (const [p, n] of pares) e.liberar(p, n);
      }
    }

    // As operações (nomes, argumentos e números) vêm de chamadas.js, as mesmas
    // do app de computador; aqui só o transporte: relógio e semente, depois a
    // exportação do .wasm com o pedirLinha da execução interativa.
    function transporte(c, pedirLinha, aoPedaco) {
      if (c.sorteia) {
        const e = instancia();
        e.definir_relogio(c.relogio ?? Date.now());
        e.definir_semente(c.semente ?? Math.floor(Math.random() * 2 ** 52));
      }
      if (c.nome === 'versao') {
        const e = instancia();
        return receber(e, e.versao());
      }
      pedirAtual = c.perguntar ? pedirLinha : null;
      pedacoAtual = c.transmitir ? aoPedaco : null;
      if (c.transmitir) instancia().definir_transmissao(1);
      try {
        return chamarTexto(c.nome, c.textos, c.numeros);
      } finally {
        pedirAtual = null;
        pedacoAtual = null;
        if (c.transmitir && ex) ex.definir_transmissao(0);
      }
    }

    return Chamadas.criarApi(transporte);
  }

  const api = { criarGandr };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrNucleo = api;
})(typeof self !== 'undefined' ? self : this);
