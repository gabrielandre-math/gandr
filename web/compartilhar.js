// Compartilhar por link: o código (um arquivo ou o projeto inteiro) vai
// comprimido no fragmento da URL (#p=...), então nada passa por servidor.
//
// Formato do fragmento: "p=" + letra do método + base64url dos bytes.
//   d  deflate puro (CompressionStream('deflate-raw') do navegador)
//   l  LZ77 simples implementado aqui (quando o navegador não tem CompressionStream)
// Os bytes descomprimidos são o JSON
//   {"v": 1, "n": nome, "p": principal, "a": {caminho: texto}, "e": entrada}
// ("e" só aparece quando a entrada foi incluída).
//
// Serve à página (window.GandrCompartilhar) e aos testes no Node (require).

(function (raiz) {
  'use strict';

  const LIMITE = 8 * 1024 * 1024; // bytes descomprimidos aceitos de um link

  // ===== base64url =====================================================================

  const ALFABETO = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
  const VALOR = new Int16Array(128).fill(-1);
  for (let i = 0; i < ALFABETO.length; i++) VALOR[ALFABETO.charCodeAt(i)] = i;

  function paraBase64Url(bytes) {
    let s = '';
    let i = 0;
    for (; i + 2 < bytes.length; i += 3) {
      const n = (bytes[i] << 16) | (bytes[i + 1] << 8) | bytes[i + 2];
      s += ALFABETO[n >> 18] + ALFABETO[(n >> 12) & 63] + ALFABETO[(n >> 6) & 63] + ALFABETO[n & 63];
    }
    const resto = bytes.length - i;
    if (resto === 1) {
      const n = bytes[i] << 16;
      s += ALFABETO[n >> 18] + ALFABETO[(n >> 12) & 63];
    } else if (resto === 2) {
      const n = (bytes[i] << 16) | (bytes[i + 1] << 8);
      s += ALFABETO[n >> 18] + ALFABETO[(n >> 12) & 63] + ALFABETO[(n >> 6) & 63];
    }
    return s;
  }

  function deBase64Url(texto) {
    const s = String(texto).replace(/=+$/, '').replace(/\+/g, '-').replace(/\//g, '_');
    const n = s.length;
    if (n % 4 === 1) throw new Error('o link está cortado');
    const saida = new Uint8Array(Math.floor((n * 3) / 4));
    let j = 0;
    let acc = 0;
    let bits = 0;
    for (let i = 0; i < n; i++) {
      const c = s.charCodeAt(i);
      const v = c < 128 ? VALOR[c] : -1;
      if (v < 0) throw new Error('o link tem caracteres inválidos');
      acc = (acc << 6) | v;
      bits += 6;
      if (bits >= 8) {
        bits -= 8;
        saida[j++] = (acc >> bits) & 0xff;
      }
    }
    return saida.subarray(0, j);
  }

  // ===== LZ77 simples ==================================================================
  //
  // A cada 8 itens vem um byte de marcas (bit 1 = cópia, bit 0 = byte literal).
  // Uma cópia ocupa 3 bytes: distância (16 bits, little-endian, 1 a 65535) e
  // comprimento menos 3 (0 a 255, ou seja, 3 a 258 bytes).

  function lzComprimir(dados) {
    const n = dados.length;
    const saida = [];
    const cabeca = new Int32Array(1 << 15).fill(-1);
    const anterior = new Int32Array(n).fill(-1);
    const hash = (i) => ((dados[i] << 10) ^ (dados[i + 1] << 5) ^ dados[i + 2]) & 0x7fff;
    let i = 0;
    let posMarcas = -1;
    let marcas = 0;
    let itens = 8;
    const novoItem = (copia) => {
      if (itens === 8) {
        if (posMarcas >= 0) saida[posMarcas] = marcas;
        posMarcas = saida.length;
        saida.push(0);
        marcas = 0;
        itens = 0;
      }
      if (copia) marcas |= 1 << itens;
      itens++;
    };
    const inserir = (k) => {
      if (k + 2 < n) {
        const h = hash(k);
        anterior[k] = cabeca[h];
        cabeca[h] = k;
      }
    };
    while (i < n) {
      let melhor = 0;
      let dist = 0;
      if (i + 2 < n) {
        let cand = cabeca[hash(i)];
        let passos = 48;
        const max = Math.min(258, n - i);
        while (cand >= 0 && i - cand <= 65535 && passos-- > 0) {
          let k = 0;
          while (k < max && dados[cand + k] === dados[i + k]) k++;
          if (k > melhor) {
            melhor = k;
            dist = i - cand;
            if (k === max) break;
          }
          cand = anterior[cand];
        }
      }
      if (melhor >= 3) {
        novoItem(true);
        saida.push(dist & 0xff, dist >> 8, melhor - 3);
        for (let k = 0; k < melhor; k++) inserir(i + k);
        i += melhor;
      } else {
        novoItem(false);
        saida.push(dados[i]);
        inserir(i);
        i++;
      }
    }
    if (posMarcas >= 0) saida[posMarcas] = marcas;
    return Uint8Array.from(saida);
  }

  function lzDescomprimir(dados, limite = LIMITE) {
    let saida = new Uint8Array(Math.max(64, dados.length * 3));
    let n = 0;
    const garantir = (extra) => {
      if (n + extra > limite) throw new Error('o conteúdo do link é grande demais');
      if (n + extra <= saida.length) return;
      const maior = new Uint8Array(Math.max(saida.length * 2, n + extra));
      maior.set(saida.subarray(0, n));
      saida = maior;
    };
    let i = 0;
    while (i < dados.length) {
      const marcas = dados[i++];
      for (let b = 0; b < 8 && i < dados.length; b++) {
        if (marcas & (1 << b)) {
          if (i + 3 > dados.length) throw new Error('o link está corrompido');
          const dist = dados[i] | (dados[i + 1] << 8);
          const tam = dados[i + 2] + 3;
          i += 3;
          if (dist === 0 || dist > n) throw new Error('o link está corrompido');
          garantir(tam);
          for (let k = 0; k < tam; k++) saida[n + k] = saida[n - dist + k];
          n += tam;
        } else {
          garantir(1);
          saida[n++] = dados[i++];
        }
      }
    }
    return saida.slice(0, n);
  }

  // ===== deflate do navegador ==========================================================

  const temDeflate = () => typeof CompressionStream !== 'undefined' && typeof DecompressionStream !== 'undefined';

  async function lerFluxo(fluxo, limite) {
    const leitor = fluxo.getReader();
    const partes = [];
    let total = 0;
    for (;;) {
      const { done, value } = await leitor.read();
      if (done) break;
      total += value.length;
      if (total > limite) {
        leitor.cancel();
        throw new Error('o conteúdo do link é grande demais');
      }
      partes.push(value);
    }
    const saida = new Uint8Array(total);
    let i = 0;
    for (const p of partes) {
      saida.set(p, i);
      i += p.length;
    }
    return saida;
  }

  const deflate = (bytes) => lerFluxo(new Blob([bytes]).stream().pipeThrough(new CompressionStream('deflate-raw')), Infinity);
  const inflar = (bytes, limite = LIMITE) => lerFluxo(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate-raw')), limite);

  // ===== texto <-> fragmento ===========================================================

  /** Comprime um texto: "d..." (deflate) ou "l..." (LZ), em base64url. */
  async function codificar(texto, opcoes = {}) {
    const bytes = new TextEncoder().encode(texto);
    if (temDeflate() && !opcoes.lz) return `d${paraBase64Url(await deflate(bytes))}`;
    return `l${paraBase64Url(lzComprimir(bytes))}`;
  }

  async function decodificar(codigo) {
    const metodo = codigo[0];
    const bytes = deBase64Url(codigo.slice(1));
    let dados;
    if (metodo === 'l') dados = lzDescomprimir(bytes);
    else if (metodo === 'd') {
      if (!temDeflate()) throw new Error('este navegador é antigo demais para abrir o link. Use um navegador atualizado');
      try {
        dados = await inflar(bytes);
      } catch (e) {
        throw new Error(/grande/.test(e.message) ? e.message : 'o link está corrompido ou cortado');
      }
    } else throw new Error('o link não é do editor do Gandr');
    return new TextDecoder('utf-8', { fatal: true }).decode(dados);
  }

  /**
   * Fragmento (sem "#") com o projeto inteiro ou só um arquivo.
   * opcoes: { arquivo: caminho (só ele), entrada: texto (incluída se dada), lz: true (força LZ) }.
   */
  async function fragmentoDoProjeto(projeto, opcoes = {}) {
    const a = {};
    let principal = projeto.principal;
    if (opcoes.arquivo) {
      const arq = projeto.arquivos.find((x) => x.nome === opcoes.arquivo);
      a[opcoes.arquivo] = arq ? arq.texto : '';
      principal = opcoes.arquivo;
    } else for (const arq of projeto.arquivos) a[arq.nome] = arq.texto;
    const dados = { v: 1, n: projeto.nome, p: principal, a };
    if (opcoes.entrada) dados.e = opcoes.entrada;
    return `p=${await codificar(JSON.stringify(dados), opcoes)}`;
  }

  /**
   * Lê o fragmento de um link (com ou sem "#"). Devolve null se o fragmento
   * não é de projeto, ou { nome, principal, arquivos: [{nome, texto}], entrada }.
   */
  async function projetoDoFragmento(fragmento) {
    const f = String(fragmento || '').replace(/^#/, '');
    const m = /(?:^|&)p=([A-Za-z0-9_-]+)/.exec(f);
    if (!m) return null;
    let d;
    try {
      d = JSON.parse(await decodificar(m[1]));
    } catch (e) {
      throw new Error(e instanceof SyntaxError ? 'o link está corrompido' : e.message);
    }
    if (!d || d.v !== 1 || !d.a || typeof d.a !== 'object') throw new Error('o link foi feito em outra versão do editor e não pode ser aberto nesta');
    const arquivos = Object.entries(d.a)
      .filter(([nome, texto]) => typeof nome === 'string' && typeof texto === 'string')
      .map(([nome, texto]) => ({ nome, texto }));
    if (!arquivos.length) throw new Error('o link não tem arquivos');
    return {
      nome: typeof d.n === 'string' && d.n.trim() ? d.n.trim() : 'Projeto compartilhado',
      principal: typeof d.p === 'string' ? d.p : arquivos[0].nome,
      arquivos,
      entrada: typeof d.e === 'string' ? d.e : '',
    };
  }

  const api = {
    paraBase64Url,
    deBase64Url,
    lzComprimir,
    lzDescomprimir,
    codificar,
    decodificar,
    fragmentoDoProjeto,
    projetoDoFragmento,
    temDeflate,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrCompartilhar = api;
})(typeof self !== 'undefined' ? self : this);
