// Projetos de vários arquivos do editor: modelo, nomes de arquivos, guarda no
// navegador (localStorage), exportar e importar como .json ou .zip.
//
// Um projeto é:
//   { id, nome, principal, ativo, arquivos: [{ nome, texto }], alterado }
// `principal` é o arquivo que o botão Executar roda; `ativo` é a aba aberta.
// Os nomes dos arquivos são caminhos com "/" (por exemplo "util/listas.gandr"),
// os mesmos que aparecem no `importar { x } de "util/listas"`.
//
// Serve à página (window.GandrProjeto) e aos testes no Node (require).

(function (raiz) {
  'use strict';

  const FORMATO = 'gandr-projeto-1';
  const CHAVE_LISTA = 'gandr.projetos';
  const PREFIXO = 'gandr.projeto.';

  // ===== nomes de arquivos =============================================================

  /** Caminho sem "./", sem barras invertidas e sem "a/../". */
  function normalizarNome(nome) {
    const partes = [];
    for (const p of String(nome || '').split(/[\\/]+/)) {
      if (p === '' || p === '.') continue;
      if (p === '..') {
        if (partes.length && partes[partes.length - 1] !== '..') partes.pop();
        else partes.push('..');
      } else partes.push(p);
    }
    return partes.join('/');
  }

  /**
   * Confere o nome de um arquivo novo ou renomeado. Sem extensão, ganha
   * ".gandr". Devolve { nome } ou { erro }.
   */
  /** Arquivo de diagrama do editor UML: diagramas/<tipo>.uml.json. */
  const ehDiagrama = (nome) => /^diagramas\/[\w-]+\.uml\.json$/.test(normalizarNome(String(nome || '')));

  /** Extensões que um arquivo de dados criado no editor pode ter. */
  const DADOS = /\.(txt|csv|tsv|json|md|dat|log|ini|toml|xml|html)$/i;

  /** Arquivo de dados: tudo que não é código nem diagrama (o programa lê e grava com `arquivos`). */
  const ehDados = (nome) => !!nome && !/\.gandr$/.test(nome) && !ehDiagrama(nome);

  function validarNomeArquivo(nome, existentes, atual) {
    let n = normalizarNome(String(nome || '').trim());
    if (!n) return { erro: 'Digite um nome para o arquivo.' };
    if (!/\.[^./]+$/.test(n)) n += '.gandr';
    if (!n.endsWith('.gandr') && !DADOS.test(n)) return { erro: 'O nome termina em .gandr (código) ou numa extensão de texto, como .txt ou .csv.' };
    if (n.split('/').some((p) => p === '..')) return { erro: 'O nome não pode subir de pasta com "..".' };
    if (/[\u0000-\u001f:*?"<>|]/.test(n)) return { erro: 'O nome não pode ter os caracteres : * ? " < > |.' };
    if (n.split('/').some((p) => p === '.gandr' || p === '.teste.gandr')) return { erro: 'Falta o nome antes de .gandr.' };
    const minusculo = n.toLowerCase();
    if ((existentes || []).some((e) => e !== atual && e.toLowerCase() === minusculo)) {
      return { erro: `Já existe um arquivo chamado ${n}.` };
    }
    return { nome: n };
  }

  // ===== modelo ========================================================================

  function novoId() {
    return `p${Date.now().toString(36)}${Math.floor(Math.random() * 1e6).toString(36)}`;
  }

  /** Texto inicial de um arquivo novo, com o nível escolhido nas preferências. */
  function textoInicial(nivel, comentario) {
    const linhas = [];
    if (comentario) linhas.push(`// ${comentario}`);
    if (nivel && nivel !== 'completo') linhas.push(`#nível ${nivel}`);
    if (linhas.length) linhas.push('');
    return linhas.join('\n') + (linhas.length ? '\n' : '');
  }

  function novoProjeto(nome, arquivos, principal) {
    const lista = (arquivos && arquivos.length ? arquivos : [{ nome: 'programa.gandr', texto: '' }]).map((a) => ({
      nome: normalizarNome(a.nome),
      texto: String(a.texto ?? ''),
    }));
    // um projeto sempre tem um programa para rodar, mesmo aberto só com dados
    if (lista.every((a) => ehDados(a.nome))) lista.unshift({ nome: 'programa.gandr', texto: '' });
    const pedido = normalizarNome(principal || '');
    const p = lista.some((a) => a.nome === pedido) ? pedido : lista.find((a) => !ehDados(a.nome)).nome;
    return {
      id: novoId(),
      nome: String(nome || 'Meu projeto').trim() || 'Meu projeto',
      principal: p,
      ativo: p,
      arquivos: lista,
      alterado: Date.now(),
    };
  }

  function acharArquivo(projeto, nome) {
    return projeto.arquivos.find((a) => a.nome === nome) || null;
  }

  const primeiroPrograma = (projeto) => (projeto.arquivos.find((a) => !ehDados(a.nome)) || projeto.arquivos[0]).nome;

  /** Deixa o projeto coerente (principal e ativo existem, nomes normalizados, sem repetidos). */
  function arrumar(projeto) {
    const vistos = new Set();
    // Arruma os objetos no lugar: o editor guarda referência ao arquivo aberto.
    projeto.arquivos = (projeto.arquivos || [])
      .filter((a) => a && typeof a === 'object')
      .map((a) => {
        a.nome = normalizarNome(a.nome);
        a.texto = String(a.texto ?? '');
        return a;
      })
      .filter((a) => a.nome && !vistos.has(a.nome) && vistos.add(a.nome));
    if (!projeto.arquivos.length) projeto.arquivos.push({ nome: 'programa.gandr', texto: '' });
    if (!acharArquivo(projeto, projeto.principal)) projeto.principal = primeiroPrograma(projeto);
    if (!acharArquivo(projeto, projeto.ativo)) projeto.ativo = projeto.principal;
    if (!projeto.id) projeto.id = novoId();
    if (!projeto.nome) projeto.nome = 'Meu projeto';
    return projeto;
  }

  function criarArquivo(projeto, nome, texto) {
    const v = validarNomeArquivo(nome, projeto.arquivos.map((a) => a.nome));
    if (v.erro) throw new Error(v.erro);
    projeto.arquivos.push({ nome: v.nome, texto: String(texto ?? '') });
    projeto.ativo = v.nome;
    projeto.alterado = Date.now();
    return v.nome;
  }

  function renomearArquivo(projeto, antigo, novo) {
    const a = acharArquivo(projeto, antigo);
    if (!a) throw new Error(`não existe o arquivo ${antigo}`);
    const v = validarNomeArquivo(novo, projeto.arquivos.map((x) => x.nome), antigo);
    if (v.erro) throw new Error(v.erro);
    a.nome = v.nome;
    if (projeto.principal === antigo) projeto.principal = v.nome;
    if (projeto.ativo === antigo) projeto.ativo = v.nome;
    projeto.alterado = Date.now();
    return v.nome;
  }

  function apagarArquivo(projeto, nome) {
    if (projeto.arquivos.length <= 1) throw new Error('O projeto precisa ter pelo menos um arquivo.');
    const i = projeto.arquivos.findIndex((a) => a.nome === nome);
    if (i < 0) return;
    projeto.arquivos.splice(i, 1);
    if (projeto.principal === nome) projeto.principal = primeiroPrograma(projeto);
    if (projeto.ativo === nome) projeto.ativo = projeto.arquivos[Math.max(0, i - 1)].nome;
    projeto.alterado = Date.now();
  }

  /** JSON que a máquina virtual (gandr.wasm) recebe: {principal, arquivos: {nome: texto}}. */
  function paraVm(projeto, principal) {
    const arquivos = {};
    for (const a of projeto.arquivos) arquivos[a.nome] = a.texto;
    // com um arquivo de dados aberto, quem é conferido é o programa principal
    const alvo = principal && !ehDados(principal) ? principal : projeto.principal;
    return JSON.stringify({ principal: alvo, arquivos });
  }

  // ===== exportar e importar em JSON ===================================================

  function exportarJson(projeto) {
    const arquivos = {};
    for (const a of projeto.arquivos) arquivos[a.nome] = a.texto;
    return JSON.stringify({ formato: FORMATO, nome: projeto.nome, principal: projeto.principal, arquivos }, null, 2) + '\n';
  }

  /** Lê um projeto exportado (ou um objeto já lido). */
  function importarJson(texto) {
    const d = typeof texto === 'string' ? JSON.parse(texto) : texto;
    if (!d || typeof d !== 'object') throw new Error('o arquivo não é um projeto');
    if (d.formato !== FORMATO) {
      throw new Error(`formato desconhecido (${d.formato === undefined ? 'sem campo "formato"' : JSON.stringify(d.formato)}); este editor lê "${FORMATO}"`);
    }
    let arquivos = [];
    if (Array.isArray(d.arquivos)) arquivos = d.arquivos.map((a) => ({ nome: a.nome, texto: a.texto }));
    else if (d.arquivos && typeof d.arquivos === 'object') arquivos = Object.entries(d.arquivos).map(([nome, t]) => ({ nome, texto: t }));
    arquivos = arquivos.filter((a) => typeof a.nome === 'string' && normalizarNome(a.nome) && typeof a.texto === 'string');
    if (!arquivos.length) throw new Error('o projeto não tem arquivos');
    for (const a of arquivos) {
      // diagramas do editor UML (diagramas/<tipo>.uml.json) vêm junto com o código
      // e os arquivos de dados, com o nome que o programa deu
      if (ehDados(normalizarNome(a.nome)) || ehDiagrama(a.nome)) {
        a.nome = normalizarNome(a.nome);
        continue;
      }
      const v = validarNomeArquivo(a.nome, []);
      if (v.erro) throw new Error(`${a.nome}: ${v.erro}`);
      a.nome = v.nome;
    }
    return novoProjeto(d.nome, arquivos, d.principal);
  }

  // ===== zip (sem compressão ao gravar; lê "armazenado" e "deflate") ====================

  let tabelaCrc = null;
  function crc32(bytes) {
    if (!tabelaCrc) {
      tabelaCrc = new Uint32Array(256);
      for (let n = 0; n < 256; n++) {
        let c = n;
        for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
        tabelaCrc[n] = c >>> 0;
      }
    }
    let c = 0xffffffff;
    for (let i = 0; i < bytes.length; i++) c = tabelaCrc[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  }

  function dataDos(d) {
    const hora = (d.getHours() << 11) | (d.getMinutes() << 5) | (d.getSeconds() >> 1);
    const dia = ((Math.max(1980, d.getFullYear()) - 1980) << 9) | ((d.getMonth() + 1) << 5) | d.getDate();
    return [hora, dia];
  }

  /** Arquivo .zip (método "armazenado") com os arquivos do projeto e um projeto.json. */
  function criarZip(projeto, quando) {
    const cod = new TextEncoder();
    const [hora, dia] = dataDos(quando || new Date());
    const entradas = projeto.arquivos.map((a) => ({ nome: a.nome, dados: cod.encode(a.texto) }));
    entradas.push({
      nome: 'projeto.json',
      dados: cod.encode(JSON.stringify({ formato: FORMATO, nome: projeto.nome, principal: projeto.principal }, null, 2) + '\n'),
    });
    const partes = [];
    const central = [];
    let deslocamento = 0;
    for (const e of entradas) {
      const nome = cod.encode(e.nome);
      const crc = crc32(e.dados);
      const local = new DataView(new ArrayBuffer(30));
      local.setUint32(0, 0x04034b50, true);
      local.setUint16(4, 20, true);
      local.setUint16(6, 0x0800, true); // nomes em UTF-8
      local.setUint16(8, 0, true);
      local.setUint16(10, hora, true);
      local.setUint16(12, dia, true);
      local.setUint32(14, crc, true);
      local.setUint32(18, e.dados.length, true);
      local.setUint32(22, e.dados.length, true);
      local.setUint16(26, nome.length, true);
      local.setUint16(28, 0, true);
      partes.push(new Uint8Array(local.buffer), nome, e.dados);
      const c = new DataView(new ArrayBuffer(46));
      c.setUint32(0, 0x02014b50, true);
      c.setUint16(4, 20, true);
      c.setUint16(6, 20, true);
      c.setUint16(8, 0x0800, true);
      c.setUint16(10, 0, true);
      c.setUint16(12, hora, true);
      c.setUint16(14, dia, true);
      c.setUint32(16, crc, true);
      c.setUint32(20, e.dados.length, true);
      c.setUint32(24, e.dados.length, true);
      c.setUint16(28, nome.length, true);
      c.setUint32(42, deslocamento, true);
      central.push(new Uint8Array(c.buffer), nome);
      deslocamento += 30 + nome.length + e.dados.length;
    }
    const tamCentral = central.reduce((s, b) => s + b.length, 0);
    const fim = new DataView(new ArrayBuffer(22));
    fim.setUint32(0, 0x06054b50, true);
    fim.setUint16(8, entradas.length, true);
    fim.setUint16(10, entradas.length, true);
    fim.setUint32(12, tamCentral, true);
    fim.setUint32(16, deslocamento, true);
    const todas = partes.concat(central, [new Uint8Array(fim.buffer)]);
    const saida = new Uint8Array(todas.reduce((s, b) => s + b.length, 0));
    let i = 0;
    for (const b of todas) {
      saida.set(b, i);
      i += b.length;
    }
    return saida;
  }

  async function inflarBruto(bytes) {
    if (typeof DecompressionStream === 'undefined') {
      throw new Error('este navegador não descompacta arquivos .zip comprimidos; exporte o projeto como .json');
    }
    const fluxo = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
    return new Uint8Array(await new Response(fluxo).arrayBuffer());
  }

  /** Entradas de um .zip: [{ nome, dados: Uint8Array }]. */
  async function lerEntradasZip(bytes) {
    const v = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    let fim = -1;
    for (let i = bytes.length - 22; i >= Math.max(0, bytes.length - 22 - 65535); i--) {
      if (v.getUint32(i, true) === 0x06054b50) {
        fim = i;
        break;
      }
    }
    if (fim < 0) throw new Error('o arquivo não é um .zip válido');
    const total = v.getUint16(fim + 10, true);
    let p = v.getUint32(fim + 16, true);
    const dec = new TextDecoder();
    const entradas = [];
    for (let k = 0; k < total; k++) {
      if (v.getUint32(p, true) !== 0x02014b50) throw new Error('o índice do .zip está corrompido');
      const metodo = v.getUint16(p + 10, true);
      const tamComp = v.getUint32(p + 20, true);
      const nomeN = v.getUint16(p + 28, true);
      const extraN = v.getUint16(p + 30, true);
      const comentN = v.getUint16(p + 32, true);
      const local = v.getUint32(p + 42, true);
      const nome = dec.decode(bytes.subarray(p + 46, p + 46 + nomeN));
      p += 46 + nomeN + extraN + comentN;
      if (nome.endsWith('/')) continue; // pasta
      const ini = local + 30 + v.getUint16(local + 26, true) + v.getUint16(local + 28, true);
      const comp = bytes.subarray(ini, ini + tamComp);
      let dados;
      if (metodo === 0) dados = comp;
      else if (metodo === 8) dados = await inflarBruto(comp);
      else throw new Error(`${nome}: método de compressão ${metodo} não suportado`);
      entradas.push({ nome, dados });
    }
    return entradas;
  }

  /** Lê um projeto de um .zip: os arquivos .gandr e, se houver, o projeto.json. */
  async function importarZip(bytes) {
    const entradas = await lerEntradasZip(bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes));
    const dec = new TextDecoder();
    let nomes = entradas.map((e) => normalizarNome(e.nome)).filter((n) => !/(^|\/)(__MACOSX|\.)/.test(n));
    // zip de uma pasta: tira a pasta comum do começo
    const primeiro = nomes[0] ? nomes[0].split('/')[0] : '';
    const prefixo = primeiro && nomes.length && nomes.every((n) => n.startsWith(`${primeiro}/`)) ? `${primeiro}/` : '';
    let manifesto = null;
    const arquivos = [];
    for (const e of entradas) {
      const n = normalizarNome(e.nome);
      if (!nomes.includes(n)) continue;
      const rel = prefixo ? n.slice(prefixo.length) : n;
      if (rel === 'projeto.json') {
        try {
          manifesto = JSON.parse(dec.decode(e.dados));
        } catch (_) { /* manifesto ruim: ignora */ }
      } else if (rel.endsWith('.gandr') || ehDiagrama(rel) || DADOS.test(rel)) {
        arquivos.push({ nome: rel, texto: dec.decode(e.dados).replace(/\r\n?/g, '\n') });
      }
    }
    if (!arquivos.some((a) => a.nome.endsWith('.gandr'))) throw new Error('o .zip não tem arquivos .gandr');
    const nome = (manifesto && manifesto.nome) || (prefixo ? prefixo.slice(0, -1) : 'Projeto importado');
    return novoProjeto(nome, arquivos, manifesto && manifesto.principal);
  }

  // ===== guarda no navegador ===========================================================

  /** Guarda de projetos sobre um objeto como o localStorage (getItem/setItem/removeItem). */
  function criarArmazem(armazenamento) {
    const ler = (k) => {
      try {
        return armazenamento.getItem(k);
      } catch (_) {
        return null;
      }
    };
    const gravar = (k, v) => {
      try {
        if (v === null) armazenamento.removeItem(k);
        else armazenamento.setItem(k, v);
        return true;
      } catch (_) {
        return false; // navegação privada ou sem espaço
      }
    };
    function listar() {
      try {
        const l = JSON.parse(ler(CHAVE_LISTA) || '[]');
        return Array.isArray(l) ? l.filter((x) => x && x.id) : [];
      } catch (_) {
        return [];
      }
    }
    function carregar(id) {
      try {
        const p = JSON.parse(ler(PREFIXO + id) || 'null');
        return p ? arrumar(p) : null;
      } catch (_) {
        return null;
      }
    }
    function salvar(projeto) {
      arrumar(projeto);
      const ok = gravar(PREFIXO + projeto.id, JSON.stringify(projeto));
      const lista = listar().filter((x) => x.id !== projeto.id);
      lista.unshift({ id: projeto.id, nome: projeto.nome, alterado: projeto.alterado || Date.now() });
      gravar(CHAVE_LISTA, JSON.stringify(lista));
      return ok;
    }
    function apagar(id) {
      gravar(PREFIXO + id, null);
      gravar(CHAVE_LISTA, JSON.stringify(listar().filter((x) => x.id !== id)));
    }
    /** O código do editor antigo (um arquivo só) vira o primeiro projeto. */
    function migrarAntigo() {
      const antigo = ler('gandr.codigo');
      if (antigo === null || listar().length) return null;
      const p = novoProjeto('Meu projeto', [{ nome: 'programa.gandr', texto: antigo }]);
      salvar(p);
      return p;
    }
    return { listar, carregar, salvar, apagar, migrarAntigo };
  }

  const api = {
    FORMATO,
    normalizarNome,
    validarNomeArquivo,
    ehDados,
    textoInicial,
    novoProjeto,
    acharArquivo,
    arrumar,
    criarArquivo,
    renomearArquivo,
    apagarArquivo,
    paraVm,
    exportarJson,
    importarJson,
    crc32,
    criarZip,
    lerEntradasZip,
    importarZip,
    criarArmazem,
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrProjeto = api;
})(typeof self !== 'undefined' ? self : this);
