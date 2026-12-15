// Editor web do Gandr: tudo roda no navegador (gandr.wasm num Web Worker).
//
// Partes: trabalhadores (execução e auxiliar), projetos com vários arquivos
// (abas), editor (textarea com camadas de realce e sublinhado, números de
// linha, recuo automático), verificação enquanto digita, execução e passo a
// passo, painel de memória, diagramas, exemplos, arquivos e exercícios.

/* global GandrRealce, GandrMarkdown, GandrMemoria, GandrProjeto, GandrCompartilhar, GandrExemplos, GandrDesenhos */
(function () {
  'use strict';

  const $ = (id) => document.getElementById(id);
  const semAcentos = (s) => String(s).normalize('NFD').replace(/[̀-ͯ]/g, '');
  const RECUO = '    ';
  const MAX_PASSOS_RASTRO = 5000;
  const LIMITE_EXECUCAO = 200000000;

  // ===== pequenos utilitários ==========================================================

  let temporizadorAviso = null;
  function aviso(texto, ms = 3500) {
    const a = $('aviso');
    a.textContent = texto;
    a.hidden = false;
    clearTimeout(temporizadorAviso);
    temporizadorAviso = setTimeout(() => {
      a.hidden = true;
    }, ms);
  }

  function baixar(nome, conteudo, tipo = 'text/plain;charset=utf-8') {
    const url = URL.createObjectURL(new Blob([conteudo], { type: tipo }));
    const a = document.createElement('a');
    a.href = url;
    a.download = nome;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
  }

  function lerArquivo(arquivo) {
    return new Promise((resolver, rejeitar) => {
      const leitor = new FileReader();
      leitor.onload = () => resolver(String(leitor.result).replace(/\r\n?/g, '\n'));
      leitor.onerror = () => rejeitar(leitor.error);
      leitor.readAsText(arquivo, 'utf-8');
    });
  }

  function lembrar(chave, valor) {
    try {
      if (valor === null) localStorage.removeItem(chave);
      else localStorage.setItem(chave, valor);
    } catch (_) { /* navegação privada ou sem espaço */ }
  }

  function recordar(chave) {
    try {
      return localStorage.getItem(chave);
    } catch (_) {
      return null;
    }
  }

  /** Nome de arquivo a partir do nome do aluno: "Ana Sousa" -> "ana-sousa". */
  function nomeDeArquivo(nome) {
    const s = semAcentos(nome).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
    return (s || 'aluno').slice(0, 80);
  }

  function hash(texto) {
    let h = 0x811c9dc5;
    for (let i = 0; i < texto.length; i++) {
      h ^= texto.charCodeAt(i);
      h = Math.imul(h, 0x01000193) >>> 0;
    }
    return h.toString(16).padStart(8, '0');
  }

  function criar(tag, classe, texto) {
    const e = document.createElement(tag);
    if (classe) e.className = classe;
    if (texto !== undefined) e.textContent = texto;
    return e;
  }

  /** Parte final de um caminho: "util/listas.gandr" -> "listas.gandr". */
  function nomeBase(caminho) {
    return String(caminho).split('/').pop();
  }

  // ===== preferências ==================================================================

  const PREFERENCIAS_PADRAO = {
    ultimoProjeto: null, // id do projeto aberto por último (reaberto ao começar)
    nivelPadrao: 'completo', // nível dos arquivos e projetos novos
    entradaInterativa: true, // leia pergunta na Saída quando o campo de entrada acaba
    tamanhoFonte: 14, // px do código, da saída e do terminal
    mostrarEntrada: true, // campo de entrada embaixo do editor
    lembrarPainel: true, // abrir no último painel usado
    painel: 'Saida', // o último painel usado
  };
  const NIVEIS = ['completo', 'algoritmos1', 'algoritmos2', 'poo', 'estruturas'];

  function lerPreferencias() {
    try {
      const p = JSON.parse(recordar('gandr.preferencias') || '{}');
      return Object.assign({}, PREFERENCIAS_PADRAO, p && typeof p === 'object' ? p : {});
    } catch (_) {
      return Object.assign({}, PREFERENCIAS_PADRAO);
    }
  }

  const preferencias = lerPreferencias();

  function guardarPreferencias() {
    lembrar('gandr.preferencias', JSON.stringify(preferencias));
  }

  /** Aplica as preferências que mudam a página (letra e campo de entrada). */
  function aplicarPreferencias() {
    const t = Math.min(24, Math.max(11, Math.round(Number(preferencias.tamanhoFonte) || 14)));
    preferencias.tamanhoFonte = t;
    if (!NIVEIS.includes(preferencias.nivelPadrao)) preferencias.nivelPadrao = 'completo';
    const raizCss = document.documentElement.style;
    raizCss.setProperty('--tam-codigo', `${t}px`);
    raizCss.setProperty('--altura-linha', `${Math.round(t * 1.5)}px`);
    $('caixaEntrada').hidden = preferencias.mostrarEntrada === false;
  }

  // ===== diálogos ======================================================================

  /**
   * Pede um texto num diálogo. `validar(texto)` devolve { nome } ou { erro }.
   * Resolve com o texto validado ou null (cancelado).
   */
  function pedirTexto({ titulo, rotulo, valor, validar, botao }) {
    const d = $('dialogoNome');
    const campo = $('campoNome');
    const erro = $('erroNome');
    $('tituloDialogoNome').textContent = titulo;
    $('rotuloNome').textContent = rotulo;
    $('okNome').textContent = botao || 'Confirmar';
    campo.value = valor || '';
    erro.textContent = '';
    if (typeof d.showModal !== 'function') {
      const t = prompt(`${titulo}\n${rotulo}`, valor || '');
      if (t === null) return Promise.resolve(null);
      const v = validar ? validar(t) : { nome: t.trim() };
      if (v.erro) {
        aviso(v.erro, 5000);
        return Promise.resolve(null);
      }
      return Promise.resolve(v.nome);
    }
    return new Promise((resolver) => {
      const aoEnviar = (e) => {
        if (e.submitter && e.submitter.value === 'cancelar') return;
        const v = validar ? validar(campo.value) : { nome: campo.value.trim() };
        if (v.erro || !v.nome) {
          e.preventDefault();
          erro.textContent = v.erro || 'Digite um nome.';
          campo.focus();
        }
      };
      const aoFechar = () => {
        $('formNome').removeEventListener('submit', aoEnviar);
        d.removeEventListener('close', aoFechar);
        if (d.returnValue !== 'ok') return resolver(null);
        const v = validar ? validar(campo.value) : { nome: campo.value.trim() };
        resolver(v.erro ? null : v.nome);
      };
      $('formNome').addEventListener('submit', aoEnviar);
      d.addEventListener('close', aoFechar);
      d.returnValue = '';
      d.showModal();
      campo.focus();
      const ponto = campo.value.lastIndexOf('.');
      campo.setSelectionRange(0, ponto > 0 ? ponto : campo.value.length);
    });
  }

  // ===== trabalhadores =================================================================

  let moduloWasm = null;
  const moduloPronto = (async () => {
    try {
      if (WebAssembly.compileStreaming) {
        moduloWasm = await WebAssembly.compileStreaming(fetch('gandr.wasm'));
      } else {
        const r = await fetch('gandr.wasm');
        moduloWasm = await WebAssembly.compile(await r.arrayBuffer());
      }
    } catch (_) {
      try {
        const r = await fetch('gandr.wasm');
        moduloWasm = await WebAssembly.compile(await r.arrayBuffer());
      } catch (e) {
        moduloWasm = null; // cada trabalhador tenta baixar sozinho
      }
    }
  })();

  // `leia` interativo que espera a resposta no próprio trabalhador: precisa de
  // SharedArrayBuffer, que o navegador só libera com isolamento de origem
  // (cabeçalhos COOP e COEP; veja web/servir.py). Sem isso, o editor usa o
  // modo de reexecução.
  const ENTRADA_BLOQUEANTE =
    typeof SharedArrayBuffer === 'function' && typeof Atomics === 'object' && self.crossOriginIsolated === true;
  const TAMANHO_CANAL = 8 + 64 * 1024;

  class Trabalhador {
    constructor(nome) {
      this.nome = nome;
      this.seq = 0;
      this.pendentes = new Map();
      this.iniciar();
    }

    iniciar() {
      this.w = new Worker('trabalhador.js');
      this.carregado = new Promise((resolver) => {
        this.aoCarregar = resolver;
      });
      this.w.onmessage = (ev) => this.receber(ev.data);
      this.w.onerror = (ev) => {
        ev.preventDefault();
        this.falharTodos(new Error(ev.message || 'erro no trabalhador'));
      };
      this.canal = ENTRADA_BLOQUEANTE ? new SharedArrayBuffer(TAMANHO_CANAL) : null;
      moduloPronto.then(() => {
        try {
          this.w.postMessage({ tipo: 'iniciar', modulo: moduloWasm, canal: this.canal });
        } catch (_) {
          this.w.postMessage({ tipo: 'iniciar', modulo: null, canal: this.canal });
        }
      });
    }

    receber(m) {
      if (m.tipo === 'pronto') {
        this.aoCarregar({ ok: true, versao: m.versao });
        return;
      }
      if (m.tipo === 'falhou') {
        this.aoCarregar({ ok: false, erro: m.erro });
        return;
      }
      if (m.tipo === 'pedirEntrada') {
        if (this.aoPedirEntrada) this.aoPedirEntrada(m);
        else this.responderEntrada(null);
        return;
      }
      const p = this.pendentes.get(m.id);
      if (!p) return;
      this.pendentes.delete(m.id);
      if (m.ok) p.resolver(m.resultado);
      else p.rejeitar(new Error(m.erro));
    }

    falharTodos(erro) {
      for (const p of this.pendentes.values()) p.rejeitar(erro);
      this.pendentes.clear();
    }

    chamar(op, ...args) {
      return new Promise((resolver, rejeitar) => {
        const id = ++this.seq;
        this.pendentes.set(id, { resolver, rejeitar });
        this.w.postMessage({ id, op, args });
      });
    }

    ocupado() {
      return this.pendentes.size > 0;
    }

    /** Responde a um pedido de linha (null: fim da entrada). */
    responderEntrada(linha) {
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
      this.w.terminate();
      const erro = new Error('parado');
      erro.parado = true;
      this.falharTodos(erro);
      this.iniciar();
    }
  }

  const execucao = new Trabalhador('execução');
  const auxiliar = new Trabalhador('auxiliar');

  auxiliar.carregado.then((r) => {
    if (r.ok) {
      $('situacaoVerificacao').textContent = '';
      agendarVerificacao(0);
    } else {
      $('situacaoVerificacao').textContent = `O Gandr não carregou: ${r.erro}`;
      $('situacaoVerificacao').classList.add('ruim');
    }
  });

  // ===== editor ========================================================================

  const ta = $('codigo');
  const camadas = $('camadas');
  const realce = $('realce');
  const sublinhados = $('sublinhados');
  const calha = $('calha');
  const linhaAtual = $('linhaAtual');

  let inicios = [0]; // índice de cada começo de linha no texto
  let diagnosticos = []; // da verificação
  let diagnosticosExtras = []; // erro de execução e funções proibidas
  let linhaDestacada = null;

  function alturaLinha() {
    return parseFloat(getComputedStyle(ta).lineHeight) || 21;
  }

  function calcularInicios(t) {
    inicios = [0];
    for (let i = 0; i < t.length; i++) if (t.charCodeAt(i) === 10) inicios.push(i + 1);
  }

  /** Índice no texto de (linha, coluna), ambos a partir de 1 (coluna em UTF-16). */
  function indiceDe(linha, coluna) {
    const l = Math.max(1, Math.min(linha, inicios.length));
    const ini = inicios[l - 1];
    const fimLinha = l < inicios.length ? inicios[l] - 1 : ta.value.length;
    return Math.min(ini + Math.max(0, (coluna || 1) - 1), fimLinha);
  }

  function linhaDoIndice(i) {
    let a = 0;
    let b = inicios.length - 1;
    while (a < b) {
      const m = (a + b + 1) >> 1;
      if (inicios[m] <= i) a = m;
      else b = m - 1;
    }
    return a + 1;
  }

  const PESO = { dica: 1, aviso: 2, erro: 3 };
  const NOME_PESO = ['', 'dica', 'aviso', 'erro'];

  function todosDiagnosticos() {
    return diagnosticos.concat(diagnosticosExtras);
  }

  function desenharSublinhados(t) {
    const sev = new Uint8Array(t.length + 1);
    for (const d of todosDiagnosticos()) {
      if (!d.linha || !doAtivo(d)) continue;
      const ini = indiceDe(d.linha, d.coluna);
      let fim = d.fim ? indiceDe(d.fim.linha, d.fim.coluna) : ini + 1;
      if (fim <= ini) fim = ini + 1;
      fim = Math.min(fim, t.length + 1);
      const p = PESO[d.severidade] || 1;
      for (let i = ini; i < fim; i++) if (sev[i] < p) sev[i] = p;
    }
    let out = '';
    let i = 0;
    const esc = GandrRealce.escapar;
    while (i <= t.length) {
      const p = sev[i];
      if (!p) {
        let j = i;
        while (j < t.length && !sev[j]) j++;
        out += esc(t.slice(i, j));
        if (j === i) break;
        i = j;
        continue;
      }
      let j = i;
      let pedaco = '';
      while (j <= t.length && sev[j] === p) {
        const c = j < t.length ? t[j] : '';
        if (c === '\n' || c === '') {
          // fim de linha: um espaço sublinhado mostra o lugar sem deslocar nada
          if (pedaco) out += `<span class="sub ${NOME_PESO[p]}">${esc(pedaco)}</span>`;
          pedaco = '';
          out += `<span class="sub ${NOME_PESO[p]}"> </span>` + (c === '\n' ? '\n' : '');
        } else pedaco += c;
        j++;
      }
      if (pedaco) out += `<span class="sub ${NOME_PESO[p]}">${esc(pedaco)}</span>`;
      i = j;
    }
    sublinhados.innerHTML = out + '\n ';
  }

  function desenharCalha() {
    const porLinha = new Map();
    for (const d of todosDiagnosticos()) {
      if (!d.linha || !doAtivo(d)) continue;
      porLinha.set(d.linha, Math.max(porLinha.get(d.linha) || 0, PESO[d.severidade] || 1));
    }
    const partes = [];
    for (let l = 1; l <= inicios.length; l++) {
      const p = porLinha.get(l);
      let classe = p === 3 ? 'com-erro' : p === 2 ? 'com-aviso' : '';
      if (l === linhaDestacada) classe += ' atual';
      partes.push(`<div${classe ? ` class="${classe.trim()}"` : ''}>${l}</div>`);
    }
    calha.innerHTML = partes.join('');
  }

  function desenharEditor() {
    const t = ta.value;
    calcularInicios(t);
    realce.innerHTML = GandrRealce.realcar(t) + '\n ';
    desenharSublinhados(t);
    desenharCalha();
    sincronizarRolagem();
    mostrarProblemaDaLinha();
  }

  function redesenharMarcas() {
    desenharSublinhados(ta.value);
    desenharCalha();
    mostrarProblemaDaLinha();
  }

  function sincronizarRolagem() {
    const x = ta.scrollLeft;
    const y = ta.scrollTop;
    camadas.style.transform = `translate(${-x}px, ${-y}px)`;
    calha.style.transform = `translateY(${-y}px)`;
  }

  function destacarLinha(linha) {
    linhaDestacada = linha || null;
    if (!linhaDestacada) {
      linhaAtual.hidden = true;
    } else {
      linhaAtual.hidden = false;
      const pad = parseFloat(getComputedStyle(ta).paddingTop) || 12;
      linhaAtual.style.top = `${pad + (linhaDestacada - 1) * alturaLinha()}px`;
      mostrarLinha(linhaDestacada);
    }
    desenharCalha();
  }

  /** Rola o editor até a linha ficar visível. */
  function mostrarLinha(linha) {
    const h = alturaLinha();
    const topo = (linha - 1) * h;
    if (topo < ta.scrollTop || topo + 2 * h > ta.scrollTop + ta.clientHeight) {
      ta.scrollTop = Math.max(0, topo - ta.clientHeight / 3);
      sincronizarRolagem();
    }
  }

  /** Leva o cursor para (linha, coluna) e seleciona até `fim`, se houver. */
  function irPara(linha, coluna, fim, arquivo) {
    if (arquivo && atual() && arquivo !== atual().ativo) abrirAba(arquivo);
    calcularInicios(ta.value);
    const ini = indiceDe(linha, coluna || 1);
    const ate = fim ? Math.max(ini, indiceDe(fim.linha, fim.coluna)) : ini;
    ta.focus();
    ta.setSelectionRange(ini, ate);
    mostrarLinha(linha);
    mostrarProblemaDaLinha();
  }

  // ===== projeto e abas de arquivos ====================================================

  function armazenamento() {
    try {
      if (window.localStorage) return window.localStorage;
    } catch (_) { /* bloqueado */ }
    const m = new Map();
    return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
  }

  const armazem = GandrProjeto.criarArmazem(armazenamento());
  let projeto = null; // projeto do aluno, guardado no navegador
  let projetoExercicio = null; // um arquivo só, enquanto um exercício está aberto
  const estadoAbas = new Map(); // arquivo -> seleção e rolagem
  let arquivoDestacado = null; // arquivo da linha destacada pelo passo a passo
  let arquivoNoEditor = null; // o objeto do arquivo cujo texto está na textarea

  /** Copia o texto da textarea para o arquivo que ela mostra. */
  function sincronizarEditor() {
    const a = arquivoAtivo();
    if (a && a === arquivoNoEditor) a.texto = ta.value;
  }

  /** O projeto que está no editor (o do exercício, se houver um aberto). */
  function atual() {
    return projetoExercicio || projeto;
  }

  function arquivoAtivo() {
    const p = atual();
    return p ? GandrProjeto.acharArquivo(p, p.ativo) : null;
  }

  /** O diagnóstico é do arquivo aberto no editor? */
  function doAtivo(d) {
    return !d.arquivo || d.arquivo === atual().ativo;
  }

  function guardarEstadoAba() {
    const a = arquivoAtivo();
    if (!a || a !== arquivoNoEditor) return;
    a.texto = ta.value;
    estadoAbas.set(a.nome, { ini: ta.selectionStart, fim: ta.selectionEnd, topo: ta.scrollTop, esquerda: ta.scrollLeft });
  }

  /** Mostra no editor o arquivo ativo do projeto atual. */
  function carregarAtivo(opcoes = {}) {
    const a = arquivoAtivo();
    if (!a) return;
    ta.value = a.texto;
    arquivoNoEditor = a;
    const e = estadoAbas.get(a.nome);
    if (e) {
      ta.setSelectionRange(Math.min(e.ini, ta.value.length), Math.min(e.fim, ta.value.length));
      ta.scrollTop = e.topo;
      ta.scrollLeft = e.esquerda;
    } else {
      ta.setSelectionRange(0, 0);
      ta.scrollTop = 0;
      ta.scrollLeft = 0;
    }
    diagnosticos = [];
    if (linhaDestacada && arquivoDestacado !== a.nome) destacarLinha(null);
    desenharAbas();
    aoMudarCodigo({ troca: !opcoes.mudou });
  }

  /** Abre a aba de um arquivo do projeto atual. */
  function abrirAba(nome) {
    const p = atual();
    if (!nome || !GandrProjeto.acharArquivo(p, nome)) return false;
    if (p.ativo === nome) return true;
    guardarEstadoAba();
    p.ativo = nome;
    carregarAtivo();
    salvarDepois();
    return true;
  }

  function desenharAbas() {
    const p = atual();
    const caixa = $('abasArquivos');
    caixa.textContent = '';
    for (const a of p.arquivos) {
      const ativa = a.nome === p.ativo;
      const aba = criar('div', 'aba-arquivo');
      aba.dataset.ativa = ativa ? 'sim' : 'nao';
      const b = criar('button', 'nome-aba');
      b.type = 'button';
      b.setAttribute('role', 'tab');
      b.setAttribute('aria-selected', String(ativa));
      b.tabIndex = ativa ? 0 : -1;
      if (a.nome === p.principal && p.arquivos.length > 1) {
        const m = criar('span', 'marca-principal', '★');
        m.title = 'Arquivo principal (o que Executar roda)';
        b.appendChild(m);
      }
      b.appendChild(document.createTextNode(a.nome));
      b.title = a.nome === p.principal ? `${a.nome} (principal)` : a.nome;
      b.addEventListener('click', () => abrirAba(a.nome));
      b.addEventListener('dblclick', () => renomearArquivo(a.nome));
      b.addEventListener('keydown', (e) => {
        if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
        const i = p.arquivos.findIndex((x) => x.nome === a.nome);
        const prox = p.arquivos[(i + (e.key === 'ArrowRight' ? 1 : p.arquivos.length - 1)) % p.arquivos.length];
        abrirAba(prox.nome);
        const alvo = [...caixa.querySelectorAll('.nome-aba')][p.arquivos.indexOf(prox)];
        if (alvo) alvo.focus();
        e.preventDefault();
      });
      aba.appendChild(b);
      if (!projetoExercicio) {
        const mais = criar('button', 'acoes-aba', '⋯');
        mais.type = 'button';
        mais.setAttribute('aria-label', `Ações do arquivo ${a.nome}`);
        mais.setAttribute('aria-haspopup', 'menu');
        mais.addEventListener('click', (e) => abrirMenuArquivo(a.nome, e.currentTarget));
        aba.appendChild(mais);
      }
      caixa.appendChild(aba);
    }
    $('btNovoArquivo').hidden = !!projetoExercicio;
    $('nomeProjeto').textContent = projetoExercicio ? 'exercício' : projeto.nome;
    const ativa = caixa.querySelector('[data-ativa="sim"]');
    if (ativa && ativa.scrollIntoView) ativa.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    if (!$('painelTestes').hidden) atualizarPainelTestes();
  }

  let temporizadorProjeto = null;
  function salvarDepois() {
    clearTimeout(temporizadorProjeto);
    temporizadorProjeto = setTimeout(salvarAgora, 500);
  }

  /** Guarda o projeto (ou a resposta do exercício) no navegador. */
  function salvarAgora() {
    clearTimeout(temporizadorProjeto);
    sincronizarEditor();
    if (projetoExercicio) {
      if (exercicio) lembrar(exercicio.chave, projetoExercicio.arquivos[0].texto);
      return;
    }
    if (!projeto || projeto.temporario) return;
    projeto.alterado = Date.now();
    armazem.salvar(projeto);
    if (preferencias.ultimoProjeto !== projeto.id) {
      preferencias.ultimoProjeto = projeto.id;
      guardarPreferencias();
    }
  }

  /**
   * Troca o projeto do editor. Um projeto `temporario` (exemplo, link
   * compartilhado) só é guardado quando o aluno muda alguma coisa nele.
   */
  function trocarProjeto(novo) {
    salvarAgora();
    if (exercicio) fecharExercicio(true);
    projeto = GandrProjeto.arrumar(novo);
    estadoAbas.clear();
    diagnosticosExtras = [];
    $('entrada').value = projeto.entrada || '';
    painelMemoria.limpar();
    limparTestes();
    carregarAtivo({ mudou: true });
    if (!projeto.temporario) salvarAgora();
  }

  function nivelInicial() {
    return GandrProjeto.textoInicial(preferencias.nivelPadrao);
  }

  async function novoProjeto() {
    const nome = await pedirTexto({
      titulo: 'Novo projeto',
      rotulo: 'Nome do projeto',
      valor: `Projeto ${armazem.listar().length + 1}`,
      botao: 'Criar',
    });
    if (!nome) return;
    trocarProjeto(GandrProjeto.novoProjeto(nome, [{ nome: 'programa.gandr', texto: nivelInicial() }]));
    aviso(`Projeto criado: ${nome}`);
  }

  function abrirListaDeProjetos() {
    salvarAgora();
    const lista = $('listaProjetos');
    lista.textContent = '';
    const projetos = armazem.listar();
    if (!projetos.length) lista.appendChild(criar('li', 'vazio', 'Nenhum projeto guardado ainda.'));
    for (const item of projetos) {
      const li = criar('li', projeto && item.id === projeto.id && !projetoExercicio ? 'atual' : '');
      const info = criar('div', 'info');
      info.appendChild(criar('strong', '', item.nome));
      info.appendChild(criar('span', '', `alterado em ${new Date(item.alterado || Date.now()).toLocaleString('pt-BR')}`));
      li.appendChild(info);
      const abrir = criar('button', '', 'Abrir');
      abrir.type = 'button';
      abrir.addEventListener('click', () => {
        const p = armazem.carregar(item.id);
        $('dialogoProjetos').close();
        if (!p) {
          aviso('Não consegui ler esse projeto.');
          return;
        }
        trocarProjeto(p);
        aviso(`Projeto aberto: ${p.nome}`);
      });
      li.appendChild(abrir);
      const apagar = criar('button', 'discreto perigo', 'Apagar');
      apagar.type = 'button';
      apagar.addEventListener('click', () => {
        if (!confirm(`Apagar o projeto "${item.nome}" deste navegador? Isso não pode ser desfeito.`)) return;
        apagarProjeto(item.id);
        abrirListaDeProjetos();
      });
      li.appendChild(apagar);
      lista.appendChild(li);
    }
    const d = $('dialogoProjetos');
    if (!d.open) {
      if (typeof d.showModal === 'function') d.showModal();
      else d.setAttribute('open', '');
    }
  }

  async function renomearProjeto() {
    if (projetoExercicio) return aviso('Feche o exercício para mexer nos projetos.');
    const nome = await pedirTexto({ titulo: 'Renomear projeto', rotulo: 'Novo nome do projeto', valor: projeto.nome, botao: 'Renomear' });
    if (!nome) return;
    projeto.nome = nome;
    delete projeto.temporario;
    salvarAgora();
    desenharAbas();
  }

  function apagarProjeto(id) {
    armazem.apagar(id);
    if (projeto && projeto.id === id && !projetoExercicio) {
      const outro = armazem.listar()[0];
      const p = (outro && armazem.carregar(outro.id)) || GandrProjeto.novoProjeto('Meu projeto', [{ nome: 'programa.gandr', texto: nivelInicial() }]);
      projeto = null;
      trocarProjeto(p);
    }
  }

  function apagarProjetoAtual() {
    if (projetoExercicio) return aviso('Feche o exercício para mexer nos projetos.');
    if (!confirm(`Apagar o projeto "${projeto.nome}" deste navegador? Isso não pode ser desfeito. Exporte antes se quiser guardar uma cópia.`)) return;
    const nome = projeto.nome;
    apagarProjeto(projeto.id);
    aviso(`Projeto apagado: ${nome}`);
  }

  async function novoArquivo() {
    if (projetoExercicio) return aviso('O exercício tem um arquivo só.');
    const nomes = projeto.arquivos.map((a) => a.nome);
    const nome = await pedirTexto({
      titulo: 'Novo arquivo',
      rotulo: 'Nome do arquivo (por exemplo util.gandr ou modelos/pessoa.gandr)',
      valor: 'novo.gandr',
      validar: (t) => GandrProjeto.validarNomeArquivo(t, nomes),
      botao: 'Criar',
    });
    if (!nome) return;
    guardarEstadoAba();
    GandrProjeto.criarArquivo(projeto, nome, nivelInicial());
    delete projeto.temporario;
    carregarAtivo();
    salvarAgora();
    ta.focus();
  }

  async function renomearArquivo(antigo) {
    if (projetoExercicio) return;
    const nomes = projeto.arquivos.map((a) => a.nome);
    const nome = await pedirTexto({
      titulo: 'Renomear arquivo',
      rotulo: 'Novo nome (os importar que usam o nome antigo não mudam sozinhos)',
      valor: antigo,
      validar: (t) => GandrProjeto.validarNomeArquivo(t, nomes, antigo),
      botao: 'Renomear',
    });
    if (!nome || nome === antigo) return;
    guardarEstadoAba();
    GandrProjeto.renomearArquivo(projeto, antigo, nome);
    if (estadoAbas.has(antigo)) {
      estadoAbas.set(nome, estadoAbas.get(antigo));
      estadoAbas.delete(antigo);
    }
    for (const d of diagnosticosExtras) if (d.arquivo === antigo) d.arquivo = nome;
    delete projeto.temporario;
    desenharAbas();
    salvarAgora();
    agendarVerificacao(0);
  }

  function apagarArquivo(nome) {
    if (projetoExercicio) return;
    if (projeto.arquivos.length <= 1) return aviso('O projeto precisa ter pelo menos um arquivo.');
    if (!confirm(`Apagar o arquivo ${nome} do projeto? Isso não pode ser desfeito.`)) return;
    guardarEstadoAba();
    GandrProjeto.apagarArquivo(projeto, nome);
    estadoAbas.delete(nome);
    diagnosticosExtras = diagnosticosExtras.filter((d) => d.arquivo !== nome);
    delete projeto.temporario;
    carregarAtivo();
    salvarAgora();
    aviso(`Arquivo apagado: ${nome}`);
  }

  function definirPrincipal(nome) {
    if (projetoExercicio) return;
    projeto.principal = nome;
    delete projeto.temporario;
    desenharAbas();
    salvarAgora();
    aviso(`${nome} agora é o arquivo principal: é ele que Executar e Passo a passo rodam.`);
  }

  // menu de cada aba
  let arquivoDoMenu = null;
  function abrirMenuArquivo(nome, botao) {
    const m = $('menuArquivo');
    arquivoDoMenu = nome;
    $('btPrincipalArquivo').disabled = nome === projeto.principal;
    $('btApagarArquivo').disabled = projeto.arquivos.length <= 1;
    m.hidden = false;
    const r = botao.getBoundingClientRect();
    m.style.left = `${Math.min(r.left, window.innerWidth - m.offsetWidth - 8)}px`;
    m.style.top = `${r.bottom + 4}px`;
    m.querySelector('button:not(:disabled)').focus();
  }

  function fecharMenus(excetoAlvo) {
    const menuP = $('menuProjeto');
    if (!menuP.hidden && !(excetoAlvo && $('menuProjetoCaixa').contains(excetoAlvo))) {
      menuP.hidden = true;
      $('btMenuProjeto').setAttribute('aria-expanded', 'false');
    }
    const menuA = $('menuArquivo');
    if (!menuA.hidden && !(excetoAlvo && (menuA.contains(excetoAlvo) || (excetoAlvo.classList && excetoAlvo.classList.contains('acoes-aba'))))) {
      menuA.hidden = true;
    }
  }

  // ===== exportar e importar ===========================================================

  function exportarProjeto(tipo) {
    salvarAgora();
    const p = atual();
    const base = nomeDeArquivo(p.nome || 'projeto');
    if (tipo === 'zip') baixar(`${base}.zip`, GandrProjeto.criarZip(p), 'application/zip');
    else baixar(`${base}.json`, GandrProjeto.exportarJson(p), 'application/json;charset=utf-8');
    aviso(`Projeto exportado como ${base}.${tipo}`);
  }

  async function importarProjeto(arquivo) {
    const bytes = new Uint8Array(await arquivo.arrayBuffer());
    let p;
    if (bytes[0] === 0x50 && bytes[1] === 0x4b) p = await GandrProjeto.importarZip(bytes);
    else p = GandrProjeto.importarJson(new TextDecoder().decode(bytes));
    trocarProjeto(p);
    aviso(`Projeto importado: ${p.nome} (${p.arquivos.length} ${p.arquivos.length === 1 ? 'arquivo' : 'arquivos'})`);
  }

  /** Insere texto no lugar da seleção, mantendo o desfazer do navegador. */
  function inserir(texto, ini = ta.selectionStart, fim = ta.selectionEnd) {
    ta.setSelectionRange(ini, fim);
    let feito = false;
    try {
      feito = document.execCommand('insertText', false, texto);
    } catch (_) {
      feito = false;
    }
    if (!feito) {
      ta.setRangeText(texto, ini, fim, 'end');
      ta.dispatchEvent(new Event('input'));
    }
  }

  function inicioDaLinha(t, i) {
    return t.lastIndexOf('\n', i - 1) + 1;
  }

  let escapeAntesDoTab = false;

  ta.addEventListener('keydown', (e) => {
    const t = ta.value;
    const ini = ta.selectionStart;
    const fim = ta.selectionEnd;

    if (e.key === 'Escape') {
      escapeAntesDoTab = true;
      return;
    }
    if (e.key === 'Tab') {
      if (escapeAntesDoTab) {
        escapeAntesDoTab = false;
        return; // deixa o Tab mudar o foco
      }
      e.preventDefault();
      const l0 = inicioDaLinha(t, ini);
      const multi = t.slice(ini, fim).includes('\n');
      if (!multi && !e.shiftKey) {
        const col = ini - l0;
        inserir(' '.repeat(4 - (col % 4)));
        return;
      }
      // recua ou desfaz o recuo das linhas selecionadas
      const l1 = fim > ini && t[fim - 1] === '\n' ? fim - 1 : fim;
      const fimBloco = t.indexOf('\n', l1) < 0 ? t.length : t.indexOf('\n', l1);
      const bloco = t.slice(l0, fimBloco);
      const novo = bloco
        .split('\n')
        .map((ln) => (e.shiftKey ? ln.replace(/^( {1,4}|\t)/, '') : RECUO + ln))
        .join('\n');
      inserir(novo, l0, fimBloco);
      ta.setSelectionRange(l0, l0 + novo.length);
      return;
    }
    escapeAntesDoTab = false;

    if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey && !e.shiftKey && !e.altKey) {
      e.preventDefault();
      const l0 = inicioDaLinha(t, ini);
      const linha = t.slice(l0, ini);
      const recuo = (linha.match(/^[ \t]*/) || [''])[0];
      const antes = linha.trimEnd();
      const abre = /[{([]$/.test(antes);
      const depois = t.slice(fim).match(/^[ \t]*([})\]])?/);
      if (abre && depois && depois[1]) {
        const meio = '\n' + recuo + RECUO;
        inserir(meio + '\n' + recuo);
        const pos = ini + meio.length;
        ta.setSelectionRange(pos, pos);
      } else {
        inserir('\n' + recuo + (abre ? RECUO : ''));
      }
      return;
    }

    if ((e.key === '}' || e.key === ')' || e.key === ']') && ini === fim) {
      const l0 = inicioDaLinha(t, ini);
      const linha = t.slice(l0, ini);
      if (/^[ \t]+$/.test(linha)) {
        e.preventDefault();
        const novo = linha.replace(/( {1,4}|\t)$/, '');
        inserir(novo + e.key, l0, ini);
      }
      return;
    }

    if (e.key === 'Backspace' && ini === fim && ini > 0) {
      const l0 = inicioDaLinha(t, ini);
      const linha = t.slice(l0, ini);
      if (/^ +$/.test(linha) && linha.length % 4 === 0) {
        e.preventDefault();
        inserir('', ini - 4, ini);
      }
    }
  });

  ta.addEventListener('scroll', sincronizarRolagem);
  ta.addEventListener('input', () => {
    sincronizarEditor();
    if (projeto && projeto.temporario && !projetoExercicio) delete projeto.temporario;
    diagnosticosExtras = diagnosticosExtras.filter((d) => d.proibida || !doAtivo(d));
    aoMudarCodigo({ mudou: true });
  });
  for (const ev of ['keyup', 'click', 'select']) ta.addEventListener(ev, mostrarProblemaDaLinha);
  for (const ev of ['keyup', 'click', 'select', 'input', 'focus']) ta.addEventListener(ev, mostrarPosicao);

  /** Linha e coluna do cursor, no rodapé. */
  function mostrarPosicao() {
    const antes = ta.value.slice(0, ta.selectionStart);
    const linha = antes.split('\n').length;
    const coluna = ta.selectionStart - antes.lastIndexOf('\n');
    const sel = Math.abs(ta.selectionEnd - ta.selectionStart);
    $('posicaoCursor').textContent = `linha ${linha}, coluna ${coluna}` + (sel ? ` (${sel} selecionados)` : '');
  }

  function mostrarProblemaDaLinha() {
    const caixa = $('problemaDaLinha');
    calcularInicios(ta.value);
    const linha = linhaDoIndice(ta.selectionStart);
    const daLinha = todosDiagnosticos()
      .filter((d) => d.linha && doAtivo(d) && d.linha <= linha && (d.fim ? d.fim.linha : d.linha) >= linha)
      .sort((a, b) => (PESO[b.severidade] || 0) - (PESO[a.severidade] || 0));
    caixa.textContent = '';
    if (!daLinha.length) return;
    const d = daLinha[0];
    caixa.appendChild(criar('span', d.severidade, `${d.severidade} ${d.codigo}: `));
    caixa.appendChild(document.createTextNode(d.mensagem + (d.sugestao ? ` (sugestão: ${d.sugestao})` : '')));
  }

  // ===== verificação enquanto digita ===================================================

  let temporizadorVerificacao = null;
  let versaoCodigo = 0;

  function aoMudarCodigo(opcoes = {}) {
    versaoCodigo++;
    desenharEditor();
    agendarVerificacao(opcoes.troca ? 0 : undefined);
    salvarDepois();
    if (opcoes.mudou && painelMemoria.ativo()) {
      if (linhaDestacada) destacarLinha(null);
      $('mAviso').hidden = false;
      $('mAviso').textContent = 'O código mudou depois desta gravação. Clique em Passo a passo de novo para ver o programa atual.';
    }
  }

  function agendarVerificacao(atraso = 450) {
    clearTimeout(temporizadorVerificacao);
    temporizadorVerificacao = setTimeout(verificarAgora, atraso);
  }

  async function verificarAgora() {
    const versao = versaoCodigo;
    const codigo = ta.value;
    const situacao = $('situacaoVerificacao');
    const p = atual();
    if (!p) return;
    sincronizarEditor();
    try {
      const ds = await auxiliar.chamar('verificarProjeto', GandrProjeto.paraVm(p, p.ativo));
      let proibidas = [];
      if (exercicio && exercicio.dados.funcoes_proibidas && exercicio.dados.funcoes_proibidas.length) {
        proibidas = await auxiliar.chamar('usosProibidos', codigo, exercicio.dados.funcoes_proibidas);
      }
      if (versao !== versaoCodigo) return; // o código mudou enquanto verificava
      diagnosticos = ds;
      diagnosticosExtras = diagnosticosExtras
        .filter((d) => !d.proibida)
        .concat(
          proibidas.map((u) => ({
            proibida: true,
            codigo: 'proibida',
            severidade: 'aviso',
            mensagem: `este exercício não permite usar \`${u.nome}\``,
            sugestao: 'resolva sem essa função: o exercício não aceita o uso dela',
            linha: u.linha,
            coluna: u.coluna,
            fim: u.fim,
          })),
        );
      mostrarProibidas(proibidas);
      redesenharMarcas();
      desenharProblemas();
      const erros = ds.filter((d) => d.severidade === 'erro' && doAtivo(d)).length;
      const deOutros = ds.filter((d) => d.severidade === 'erro' && !doAtivo(d)).length;
      situacao.classList.toggle('ruim', erros + deOutros > 0);
      situacao.classList.toggle('bom', erros === 0);
      situacao.classList.toggle('bom', erros + deOutros === 0);
      situacao.textContent = (erros === 0 ? 'sem erros' : erros === 1 ? '1 erro' : `${erros} erros`)
        + (deOutros ? ` (e ${deOutros} em arquivos importados)` : '');
    } catch (e) {
      situacao.textContent = `não consegui verificar: ${e.message}`;
      situacao.classList.add('ruim');
    }
  }

  function desenharProblemas() {
    const lista = $('listaProblemas');
    lista.textContent = '';
    const ativo = atual() ? atual().ativo : '';
    const todos = todosDiagnosticos()
      .slice()
      .sort((a, b) => Number(!doAtivo(a)) - Number(!doAtivo(b))
        || String(a.arquivo || '').localeCompare(String(b.arquivo || ''))
        || (a.linha || 1e9) - (b.linha || 1e9) || (a.coluna || 0) - (b.coluna || 0));
    for (const d of todos) {
      const li = criar('li');
      const b = criar('button', 'problema');
      b.type = 'button';
      b.appendChild(criar('span', `selo ${d.severidade}`, d.severidade));
      const corpo = criar('span');
      corpo.appendChild(criar('span', 'msg', d.mensagem));
      corpo.appendChild(document.createTextNode(' '));
      const outro = d.arquivo && d.arquivo !== ativo ? `${d.arquivo}, ` : '';
      const lugar = d.linha ? `${outro}linha ${d.linha}, coluna ${d.coluna}` : 'sem posição';
      corpo.appendChild(criar('span', 'lugar', `${lugar} · ${d.codigo}`));
      b.appendChild(corpo);
      if (d.sugestao) b.appendChild(criar('span', 'sug', `sugestão: ${d.sugestao}`));
      else if (d.explicacao) b.appendChild(criar('span', 'sug', d.explicacao));
      if (d.linha) b.addEventListener('click', () => irPara(d.linha, d.coluna, d.fim, d.arquivo));
      b.setAttribute('aria-label', `${d.severidade} na ${lugar}: ${d.mensagem}`);
      li.appendChild(b);
      if (/^[EWD]\d{4}$/.test(d.codigo)) {
        const acoes = criar('div', 'acoes-problema');
        const ex = criar('button', 'discreto', `Explicar ${d.codigo}`);
        ex.type = 'button';
        ex.addEventListener('click', () => explicarCodigo(d.codigo));
        acoes.appendChild(ex);
        li.appendChild(acoes);
      }
      lista.appendChild(li);
    }
    $('semProblemas').hidden = todos.length > 0;
    const conta = $('contaProblemas');
    const erros = todos.filter((d) => d.severidade === 'erro').length;
    conta.hidden = todos.filter((d) => d.severidade !== 'dica').length === 0;
    conta.textContent = String(erros || todos.filter((d) => d.severidade !== 'dica').length);
    conta.classList.toggle('so-avisos', erros === 0);
  }

  async function explicarCodigo(codigo) {
    const caixa = $('explicacaoLonga');
    try {
      const r = await auxiliar.chamar('explicar', codigo);
      caixa.textContent = '';
      caixa.appendChild(criar('h4', '', `${r.codigo}: ${r.titulo || 'código desconhecido'}`));
      caixa.appendChild(document.createTextNode(r.explicacao || 'Não há explicação para este código.'));
      caixa.hidden = false;
      mostrarAba('Problemas');
      caixa.scrollIntoView({ block: 'nearest' });
    } catch (e) {
      aviso(`não consegui explicar: ${e.message}`);
    }
  }

  // ===== abas ==========================================================================

  const ABAS = ['Saida', 'Problemas', 'Memoria', 'Diagramas', 'Terminal', 'Testes', 'Exercicio'];
  function mostrarAba(nome) {
    const chave = semAcentos(nome);
    if (chave !== 'Exercicio' && preferencias.painel !== chave && ABAS.includes(chave)) {
      preferencias.painel = chave;
      guardarPreferencias();
    }
    for (const a of ABAS) {
      const ativa = a === chave;
      $(`aba${a}`).setAttribute('aria-selected', String(ativa));
      $(`aba${a}`).tabIndex = ativa ? 0 : -1;
      $(`painel${a}`).hidden = !ativa;
    }
    if (chave === 'Memoria') painelMemoria.redesenharSetas();
    if (chave === 'Diagramas') desenharDiagrama();
    if (chave === 'Testes') atualizarPainelTestes();
    if (chave === 'Terminal') abrirTerminal();
  }
  for (const a of ABAS) {
    $(`aba${a}`).addEventListener('click', () => mostrarAba(a));
    $(`aba${a}`).addEventListener('keydown', (e) => {
      if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
      const visiveis = ABAS.filter((x) => !$(`aba${x}`).hidden);
      const i = visiveis.indexOf(a);
      const prox = visiveis[(i + (e.key === 'ArrowRight' ? 1 : visiveis.length - 1)) % visiveis.length];
      mostrarAba(prox);
      $(`aba${prox}`).focus();
      e.preventDefault();
      e.stopPropagation();
    });
  }

  // ===== execução ======================================================================

  let rodando = false;

  function definirRodando(sim, texto) {
    rodando = sim;
    $('btExecutar').disabled = sim;
    $('btPasso').disabled = sim;
    $('btTestar').disabled = sim;
    $('btRodarTestes').disabled = sim;
    $('btRodarTestesArquivo').disabled = sim || !ehArquivoDeTeste(atual() && atual().ativo);
    $('btParar').disabled = !sim;
    if (texto !== undefined) {
      const s = $('situacaoExecucao');
      s.textContent = texto;
      s.classList.remove('ruim', 'bom');
    }
  }

  /** "linha 3" ou, num projeto com vários arquivos, "util.gandr, linha 3". */
  function textoDoLugar(linha, arquivo) {
    const p = atual();
    return arquivo && p && p.arquivos.length > 1 ? `${arquivo}, linha ${linha}` : `linha ${linha}`;
  }

  function linkDeLinha(linha, coluna, rotulo, arquivo) {
    const b = criar('button', 'link-linha', rotulo || textoDoLugar(linha, arquivo));
    b.type = 'button';
    b.addEventListener('click', () => irPara(linha, coluna || 1, null, arquivo));
    return b;
  }

  function mostrarErroExecucao(alvo, r) {
    alvo.textContent = '';
    const d = (r.diagnosticos || []).find((x) => x.severidade === 'erro' && r.erro && x.codigo === r.erro.codigo);
    const e = r.erro;
    const caixa = criar('div', 'caixa-erro');
    caixa.setAttribute('role', 'alert');
    const titulo = criar('div', 'titulo-erro', `erro ${e.codigo}: ${e.mensagem}`);
    caixa.appendChild(titulo);
    if (e.linha) {
      const p = criar('p');
      p.appendChild(document.createTextNode('O programa parou na '));
      p.appendChild(linkDeLinha(e.linha, e.coluna, null, e.arquivo));
      p.appendChild(document.createTextNode('.'));
      caixa.appendChild(p);
    }
    if (d && d.explicacao) caixa.appendChild(criar('p', '', d.explicacao));
    if (d && d.sugestao) caixa.appendChild(criar('p', '', `Sugestão: ${d.sugestao}`));
    if (d && d.pilha && d.pilha.length > 1) {
      const p = criar('p');
      p.appendChild(document.createTextNode('Chamadas: '));
      d.pilha.forEach((q, i) => {
        if (i) p.appendChild(document.createTextNode(' ← '));
        p.appendChild(linkDeLinha(q.linha, q.coluna, `${q.funcao} (${textoDoLugar(q.linha, q.arquivo)})`, q.arquivo));
      });
      caixa.appendChild(p);
    }
    const ex = criar('button', 'discreto', `Explicar ${e.codigo}`);
    ex.type = 'button';
    ex.addEventListener('click', () => explicarCodigo(e.codigo));
    caixa.appendChild(ex);
    alvo.appendChild(caixa);
  }

  function mostrarErrosDeCompilacao(alvo, ds) {
    alvo.textContent = '';
    const erros = ds.filter((d) => d.severidade === 'erro');
    const caixa = criar('div', 'caixa-erro');
    caixa.setAttribute('role', 'alert');
    caixa.appendChild(
      criar('div', 'titulo-erro', erros.length === 1 ? 'O programa tem 1 erro e não foi executado.' : `O programa tem ${erros.length} erros e não foi executado.`),
    );
    for (const d of erros.slice(0, 5)) {
      const p = criar('p');
      if (d.linha) {
        p.appendChild(linkDeLinha(d.linha, d.coluna, null, d.arquivo));
        p.appendChild(document.createTextNode(': '));
      }
      p.appendChild(document.createTextNode(`${d.mensagem} (${d.codigo})`));
      caixa.appendChild(p);
    }
    alvo.appendChild(caixa);
  }

  function marcarErroDeExecucao(r) {
    diagnosticosExtras = diagnosticosExtras.filter((d) => d.proibida);
    if (r.erro && r.erro.linha) {
      const d = (r.diagnosticos || []).find((x) => x.codigo === r.erro.codigo && x.linha);
      if (d) diagnosticosExtras.push({ ...d, execucao: true });
    }
    redesenharMarcas();
    desenharProblemas();
  }

  // ----- leia interativo --------------------------------------------------------------

  let esperaEntrada = null; // { resolver } enquanto o campo de resposta está aberto
  const PAROU = Symbol('parou');

  /** Mostra a saída com as respostas do aluno no meio, como num terminal. */
  function desenharTrechos(trechos) {
    const pre = $('saida');
    pre.textContent = '';
    for (const t of trechos || []) {
      if (t.tipo === 'entrada') pre.appendChild(criar('span', 'eco-entrada', `${t.texto}\n`));
      else if (t.tipo === 'figura') pre.appendChild(GandrDesenhos.elementoDaFigura(document, t));
      else pre.appendChild(document.createTextNode(t.texto));
    }
  }

  /** Mostra a saída de uma execução, com as figuras (desenhar, gráficos e imagens) no lugar do texto delas. */
  function mostrarSaida(r) {
    if (r.trechos && r.trechos.some((t) => t.tipo === 'entrada' || t.tipo === 'figura')) desenharTrechos(r.trechos);
    else if (r.figuras && r.figuras.length) desenharTrechos(GandrDesenhos.pedacosDaSaida(r.saida, r.figuras));
    else $('saida').textContent = r.saida;
  }

  /** Abre o campo de resposta e espera: devolve a linha, null (fim) ou PAROU. */
  function pedirRespostaAoAluno() {
    const form = $('formLeia');
    form.hidden = false;
    $('campoLeia').value = '';
    $('situacaoExecucao').textContent = 'O programa está esperando você digitar uma linha.';
    setTimeout(() => {
      $('campoLeia').focus();
      if (form.scrollIntoView) form.scrollIntoView({ block: 'nearest' });
    }, 0);
    return new Promise((resolver) => {
      esperaEntrada = { resolver };
    });
  }

  function responderAoPrograma(valor) {
    if (!esperaEntrada) return;
    const { resolver } = esperaEntrada;
    esperaEntrada = null;
    $('formLeia').hidden = true;
    if (valor !== PAROU) $('situacaoExecucao').textContent = 'Executando...';
    resolver(valor);
  }

  /**
   * Executa com `leia` interativo. Com SharedArrayBuffer, o trabalhador fica
   * parado esperando cada resposta. Sem ele, a cada pedido sem resposta o
   * programa para, o aluno responde e tudo roda de novo desde o começo com as
   * respostas acumuladas, a mesma semente e o mesmo relógio (a saída até o
   * pedido sai igual).
   */
  async function executarComPerguntas(p, entrada) {
    const opcoes = { semente: Math.floor(Math.random() * 2 ** 52), relogio: Date.now(), respostas: [] };
    if (ENTRADA_BLOQUEANTE) {
      execucao.aoPedirEntrada = async (m) => {
        $('saida').appendChild(document.createTextNode(m.saida));
        const linha = await pedirRespostaAoAluno();
        if (linha === PAROU) return;
        if (linha !== null) $('saida').appendChild(criar('span', 'eco-entrada', `${linha}\n`));
        execucao.responderEntrada(linha);
      };
      try {
        return await execucao.chamar('executarInterativo', GandrProjeto.paraVm(p), entrada, LIMITE_EXECUCAO, { ...opcoes, modo: 'bloquear' });
      } finally {
        execucao.aoPedirEntrada = null;
      }
    }
    for (;;) {
      const r = await execucao.chamar('executarInterativo', GandrProjeto.paraVm(p), entrada, LIMITE_EXECUCAO, { ...opcoes, modo: 'reexecutar' });
      if (!r.falta_entrada) return r;
      desenharTrechos(r.trechos);
      const linha = await pedirRespostaAoAluno();
      if (linha === PAROU) {
        const erro = new Error('parado');
        erro.parado = true;
        throw erro;
      }
      if (linha === null) {
        // fim da entrada: roda uma última vez sem perguntar (o leia avisa)
        return execucao.chamar('executarInterativo', GandrProjeto.paraVm(p), entrada, LIMITE_EXECUCAO, { ...opcoes, modo: 'nenhum' });
      }
      opcoes.respostas.push(linha);
    }
  }

  async function executar() {
    if (rodando) return;
    salvarAgora();
    const p = atual();
    const entrada = $('entrada').value;
    mostrarAba('Saida');
    $('saida').textContent = '';
    $('erroExecucao').textContent = '';
    definirRodando(true, 'Executando...');
    const inicio = performance.now();
    try {
      const interativo = preferencias.entradaInterativa !== false;
      const r = interativo
        ? await executarComPerguntas(p, entrada)
        : await execucao.chamar('executarProjeto', GandrProjeto.paraVm(p), entrada, LIMITE_EXECUCAO);
      const ms = Math.round(performance.now() - inicio);
      mostrarSaida(r);
      const s = $('situacaoExecucao');
      if (!r.compilou) {
        mostrarErrosDeCompilacao($('erroExecucao'), r.diagnosticos);
        definirRodando(false, 'O programa tem erros.');
        s.classList.add('ruim');
      } else if (r.erro) {
        mostrarErroExecucao($('erroExecucao'), r);
        definirRodando(false, `O programa parou com um erro (${ms} ms).`);
        s.classList.add('ruim');
      } else {
        definirRodando(false, `Terminou sem erros em ${ms} ms.`);
        s.classList.add('bom');
        if (!r.saida && !(r.trechos || []).length) $('saida').textContent = '(o programa não escreveu nada)';
      }
      marcarErroDeExecucao(r);
    } catch (e) {
      if (e.parado) definirRodando(false, 'Execução interrompida.');
      else definirRodando(false, `Falha: ${e.message}`);
    } finally {
      responderAoPrograma(PAROU);
    }
  }

  async function passoAPasso() {
    if (rodando) return;
    salvarAgora();
    const p = atual();
    const entrada = $('entrada').value;
    definirRodando(true, 'Gravando os passos...');
    $('mAviso').hidden = true;
    try {
      const r = await execucao.chamar('rastrearProjeto', GandrProjeto.paraVm(p), entrada, MAX_PASSOS_RASTRO);
      if (!r.compilou) {
        mostrarAba('Saida');
        $('saida').textContent = '';
        mostrarErrosDeCompilacao($('erroExecucao'), r.diagnosticos);
        definirRodando(false, 'O programa tem erros.');
        painelMemoria.limpar();
        return;
      }
      $('saida').textContent = r.saida;
      $('erroExecucao').textContent = '';
      if (r.erro) mostrarErroExecucao($('erroExecucao'), r);
      marcarErroDeExecucao(r);
      painelMemoria.carregar(r);
      if (!r.passos.length) aviso('O programa não tem passos para mostrar.');
      definirRodando(false, `Gravados ${r.passos.length} passos. Use as setas para andar no tempo.`);
      mostrarAba('Memoria');
      $('mBarra').focus();
    } catch (e) {
      if (e.parado) definirRodando(false, 'Gravação interrompida.');
      else definirRodando(false, `Falha: ${e.message}`);
    }
  }

  function parar() {
    responderAoPrograma(PAROU);
    execucao.reiniciar();
    definirRodando(false, 'Execução interrompida.');
    aviso('Programa parado.');
  }

  const painelMemoria = GandrMemoria.criarPainel(
    {
      vazio: $('memoriaVazia'),
      conteudo: $('memoriaConteudo'),
      inicio: $('mInicio'),
      voltar: $('mVoltar'),
      avancar: $('mAvancar'),
      fim: $('mFim'),
      barra: $('mBarra'),
      rotulo: $('mRotulo'),
      explicacao: $('mExplicacao'),
      aviso: $('mAviso'),
      desenho: $('mDesenho'),
      pilha: $('mPilha'),
      montao: $('mMontao'),
      setas: $('mSetas'),
      saida: $('mSaida'),
    },
    (passo) => {
      if (!passo) {
        destacarLinha(null);
        return;
      }
      if (passo.arquivo && atual() && passo.arquivo !== atual().ativo) abrirAba(passo.arquivo);
      arquivoDestacado = passo.arquivo || (atual() && atual().ativo);
      destacarLinha(passo.linha);
    },
  );

  // ===== formatar ======================================================================

  async function formatar() {
    try {
      const r = await auxiliar.chamar('formatar', ta.value);
      if (r.codigo === null) {
        aviso('Corrija os erros de sintaxe antes de formatar.');
        mostrarAba('Problemas');
        return;
      }
      if (r.codigo === ta.value) {
        aviso('O código já está formatado.');
        return;
      }
      const pos = ta.selectionStart;
      ta.focus();
      inserir(r.codigo, 0, ta.value.length);
      const p = Math.min(pos, ta.value.length);
      ta.setSelectionRange(p, p);
      aviso('Código formatado.');
    } catch (e) {
      aviso(`não consegui formatar: ${e.message}`);
    }
  }

  // ===== diagramas =====================================================================

  let svgAtual = '';

  async function atualizarListaDiagramas() {
    const sel = $('selDiagrama');
    const anterior = sel.value;
    let funcoes = [];
    try {
      funcoes = await auxiliar.chamar('funcoes', ta.value);
    } catch (_) { /* sem lista */ }
    sel.textContent = '';
    sel.appendChild(new Option('Diagrama de classes', 'classes'));
    sel.appendChild(new Option('Fluxograma do programa principal', 'fluxo:'));
    for (const f of funcoes) sel.appendChild(new Option(`Fluxograma de ${f}`, `fluxo:${f}`));
    sel.appendChild(new Option('Árvore de chamadas (roda o programa)', 'chamadas'));
    if ([...sel.options].some((o) => o.value === anterior)) sel.value = anterior;
  }

  /** Coloca o SVG gerado pelo Gandr na página, sem scripts nem atributos de evento. */
  function inserirSvg(alvo, svg) {
    const doc = new DOMParser().parseFromString(svg, 'image/svg+xml');
    const raiz = doc.documentElement;
    if (!raiz || raiz.nodeName !== 'svg' || doc.querySelector('parsererror')) throw new Error('SVG inválido');
    for (const n of raiz.querySelectorAll('script, foreignObject')) n.remove();
    for (const n of [raiz, ...raiz.querySelectorAll('*')]) {
      for (const a of [...n.attributes]) {
        if (/^on/i.test(a.name) || /^\s*javascript:/i.test(a.value)) n.removeAttribute(a.name);
      }
    }
    alvo.textContent = '';
    alvo.appendChild(document.importNode(raiz, true));
  }

  /**
   * Árvore de chamadas: roda o programa principal do projeto (com o campo de
   * entrada) no trabalhador de execução, para o botão Parar funcionar.
   */
  async function desenharArvoreDeChamadas(alvo) {
    $('notaDiagrama').textContent = '';
    if (rodando) {
      alvo.textContent = '';
      alvo.appendChild(criar('p', 'nota', 'Espere o programa terminar e clique em Atualizar.'));
      return;
    }
    salvarAgora();
    const p = atual();
    alvo.textContent = '';
    alvo.appendChild(criar('p', 'nota', 'Rodando o programa para desenhar as chamadas...'));
    definirRodando(true, 'Desenhando a árvore de chamadas...');
    const pedido = pedidoDiagrama;
    try {
      const r = await execucao.chamar('arvoreChamadas', GandrProjeto.paraVm(p), $('entrada').value, 0);
      definirRodando(false, 'Árvore de chamadas pronta.');
      if (pedido !== pedidoDiagrama) return;
      if (!r.svg) {
        svgAtual = '';
        alvo.textContent = '';
        alvo.appendChild(criar('p', 'ruim', r.erro || 'Não foi possível desenhar.'));
        if (r.diagnosticos && r.diagnosticos.length) {
          const caixa = criar('div');
          mostrarErrosDeCompilacao(caixa, r.diagnosticos);
          alvo.appendChild(caixa);
        }
        return;
      }
      svgAtual = r.svg;
      inserirSvg(alvo, r.svg);
      let nota = r.chamadas === 1 ? '1 chamada de função.' : `${r.chamadas} chamadas de funções.`;
      if (r.omitidas) nota += ` Mais ${r.omitidas} não couberam no desenho.`;
      if (!r.chamadas) nota = 'O programa não chamou nenhuma função escrita nele.';
      nota += ' A árvore usa só o campo de entrada (não pergunta).';
      $('notaDiagrama').textContent = nota;
    } catch (e) {
      svgAtual = '';
      alvo.textContent = '';
      if (e.parado) {
        definirRodando(false, 'Execução interrompida.');
        alvo.appendChild(criar('p', 'nota', 'Interrompido.'));
      } else {
        definirRodando(false, `Falha: ${e.message}`);
        alvo.appendChild(criar('p', 'ruim', `não consegui desenhar: ${e.message}`));
      }
    }
  }

  let pedidoDiagrama = 0; // só o pedido mais novo desenha

  async function desenharDiagrama() {
    const alvo = $('diagrama');
    const pedido = ++pedidoDiagrama;
    await atualizarListaDiagramas();
    if (pedido !== pedidoDiagrama) return;
    const escolha = $('selDiagrama').value || 'classes';
    if (escolha === 'chamadas') return desenharArvoreDeChamadas(alvo);
    $('notaDiagrama').textContent = '';
    try {
      const r = escolha === 'classes'
        ? await auxiliar.chamar('diagramaClasses', ta.value)
        : await auxiliar.chamar('fluxograma', ta.value, escolha.slice('fluxo:'.length));
      if (pedido !== pedidoDiagrama) return;
      if (!r.svg) {
        svgAtual = '';
        alvo.textContent = '';
        alvo.appendChild(criar('p', 'ruim', r.erro || 'Não foi possível desenhar.'));
        return;
      }
      svgAtual = r.svg;
      inserirSvg(alvo, r.svg);
    } catch (e) {
      alvo.textContent = '';
      alvo.appendChild(criar('p', 'ruim', `não consegui desenhar: ${e.message}`));
    }
  }

  // ===== exemplos ======================================================================

  let gruposDeExemplos = GandrExemplos.grupos(null);

  function desenharExemplos() {
    const sel = $('selExemplos');
    while (sel.options.length > 1) sel.remove(1);
    for (const g of sel.querySelectorAll('optgroup')) g.remove();
    for (const g of gruposDeExemplos) {
      const grupo = document.createElement('optgroup');
      grupo.label = g.titulo;
      for (const ex of g.exemplos) grupo.appendChild(new Option(ex.titulo, ex.id));
      sel.appendChild(grupo);
    }
  }

  async function abrirExemplo(ex) {
    if (exercicio && !confirm('Abrir um exemplo fecha o exercício (sua resposta fica guardada neste navegador). Continuar?')) return;
    try {
      const arquivos = [];
      for (const { caminho, nome } of GandrExemplos.nomesNoProjeto(ex)) {
        const r = await fetch(`exemplos/${caminho}`);
        if (!r.ok) throw new Error(`${caminho}: HTTP ${r.status}`);
        arquivos.push({ nome, texto: (await r.text()).replace(/\r\n?/g, '\n') });
      }
      const p = GandrProjeto.novoProjeto(`Exemplo: ${ex.titulo}`, arquivos);
      p.temporario = true;
      p.entrada = ex.entrada || '';
      trocarProjeto(p);
      aviso(`Exemplo aberto: ${ex.titulo}. Ele vira um projeto guardado quando você mudar algo.`);
    } catch (e) {
      aviso(`não consegui abrir o exemplo: ${e.message}`);
    }
  }

  function prepararExemplos() {
    const sel = $('selExemplos');
    desenharExemplos();
    // O índice gerado pelo montar.sh traz exemplos novos que o catálogo não cita.
    fetch('exemplos/indice.txt')
      .then((r) => (r.ok ? r.text() : Promise.reject(new Error(`HTTP ${r.status}`))))
      .then((texto) => {
        gruposDeExemplos = GandrExemplos.grupos(GandrExemplos.lerIndice(texto));
        desenharExemplos();
      })
      .catch(() => {});
    sel.addEventListener('change', () => {
      const ex = GandrExemplos.acharExemplo(gruposDeExemplos, sel.value);
      sel.value = '';
      if (ex) abrirExemplo(ex);
    });
  }

  // ===== arquivos e dialetos ===========================================================

  const DIALETOS = { alg: 'visualg', por: 'portugol', delegua: 'delegua', egua: 'delegua' };

  async function abrirArquivoDeCodigo(arquivo) {
    const texto = await lerArquivo(arquivo);
    const ext = (arquivo.name.split('.').pop() || '').toLowerCase();
    const dialeto = DIALETOS[ext];
    if (!dialeto) {
      adicionarAoProjeto(arquivo.name, texto);
      aviso(`Arquivo aberto no projeto: ${arquivo.name}`);
      return;
    }
    const r = await auxiliar.chamar('traduzir', dialeto, texto);
    if (r.codigo === null) {
      const primeiro = (r.diagnosticos || []).find((d) => d.severidade === 'erro');
      const onde = primeiro && primeiro.linha ? ` (linha ${primeiro.linha}: ${primeiro.mensagem})` : '';
      aviso(`Não consegui traduzir ${arquivo.name}${onde}.`, 6000);
      return;
    }
    const nome = arquivo.name.replace(/\.[^.]+$/, '') + '.gandr';
    adicionarAoProjeto(nome, r.codigo);
    const avisos = (r.diagnosticos || []).length;
    aviso(`${arquivo.name} (${r.dialeto}) traduzido para Gandr${avisos ? `, com ${avisos} observação(ões)` : ''}.`, 5000);
  }

  /** Põe um arquivo aberto do computador no projeto (substitui, se já houver um com o mesmo nome). */
  function adicionarAoProjeto(nome, texto) {
    const v = GandrProjeto.validarNomeArquivo(nome.replace(/\.txt$/i, ''), []);
    const n = v.nome || 'aberto.gandr';
    guardarEstadoAba();
    const existente = GandrProjeto.acharArquivo(projeto, n);
    if (existente) {
      if (!confirm(`O projeto já tem um arquivo ${n}. Substituir o conteúdo dele?`)) return;
      existente.texto = texto;
      projeto.ativo = n;
    } else GandrProjeto.criarArquivo(projeto, n, texto);
    delete projeto.temporario;
    estadoAbas.delete(n);
    carregarAtivo({ mudou: true });
    salvarAgora();
  }

  function baixarCodigo() {
    const a = arquivoAtivo();
    let nome = a ? nomeBase(a.nome) : 'programa.gandr';
    if (!nome.endsWith('.gandr')) nome += '.gandr';
    baixar(nome, ta.value);
  }

  // ===== compartilhar por link =========================================================

  async function atualizarLink() {
    salvarAgora();
    const p = atual();
    const soArquivo = document.querySelector('input[name="oQue"]:checked').value === 'arquivo';
    const entrada = $('compartilharEntrada').checked ? $('entrada').value : '';
    $('arquivoCompartilhado').textContent = p.ativo;
    $('arquivosCompartilhados').textContent = p.arquivos.length === 1 ? '1 arquivo' : `${p.arquivos.length} arquivos`;
    try {
      const frag = await GandrCompartilhar.fragmentoDoProjeto(p, { arquivo: soArquivo ? p.ativo : null, entrada });
      const url = new URL(location.href);
      url.search = '';
      url.hash = frag;
      const link = url.href;
      $('linkCompartilhado').value = link;
      const kb = (link.length / 1024).toFixed(1).replace('.', ',');
      $('tamanhoLink').textContent = link.length > 8000
        ? `O link tem ${kb} KB. Alguns aplicativos cortam links tão longos; se der problema, exporte o projeto como .zip.`
        : `O link tem ${link.length} caracteres.`;
    } catch (e) {
      $('linkCompartilhado').value = '';
      $('tamanhoLink').textContent = `Não consegui gerar o link: ${e.message}`;
    }
  }

  // ===== ver em Python ou JavaScript ===================================================

  async function mostrarTraducao() {
    const p = atual();
    const alvo = $('selTraducao').value;
    const nota = $('notaTraducao');
    const campo = $('codigoTraduzido');
    nota.textContent = 'Traduzindo...';
    try {
      const r = await auxiliar.chamar('traduzirProjeto', GandrProjeto.paraVm(p, p.ativo), alvo);
      if (r.erro) {
        campo.value = '';
        const ds = (r.diagnosticos || []).filter((d) => d.severidade === 'erro');
        const linhas = ds.map((d) => `linha ${d.linha}: ${d.mensagem}${d.codigo ? ` [${d.codigo}]` : ''}`);
        nota.textContent = [r.erro + '.', ...linhas].join(' ');
        return;
      }
      const [principal, ...outros] = r.arquivos;
      campo.value = principal ? principal.conteudo : '';
      const apoio = outros.map((a) => a.caminho).join(', ');
      nota.textContent = apoio
        ? `Para rodar, o código precisa também de: ${apoio} (gerado por gandr traduzir na linha de comando).`
        : '';
    } catch (e) {
      campo.value = '';
      nota.textContent = `Não consegui traduzir: ${e.message}`;
    }
  }

  async function abrirTraducao() {
    const d = $('dialogoTraducao');
    if (typeof d.showModal === 'function') d.showModal();
    else d.setAttribute('open', '');
    await mostrarTraducao();
  }

  async function copiarTraducao() {
    const campo = $('codigoTraduzido');
    try {
      await navigator.clipboard.writeText(campo.value);
    } catch (_) {
      campo.select();
      document.execCommand('copy');
    }
    aviso('Código copiado.');
  }

  async function abrirCompartilhar() {
    const d = $('dialogoCompartilhar');
    await atualizarLink();
    if (typeof d.showModal === 'function') d.showModal();
    else d.setAttribute('open', '');
    $('linkCompartilhado').select();
  }

  async function copiarLink() {
    const campo = $('linkCompartilhado');
    try {
      await navigator.clipboard.writeText(campo.value);
    } catch (_) {
      campo.select();
      document.execCommand('copy');
    }
    aviso('Link copiado.');
  }

  /** Abre o projeto de um link compartilhado (#p=...), se houver um. */
  async function projetoDoLink() {
    if (!/(^#|&)p=/.test(location.hash)) return false;
    try {
      const d = await GandrCompartilhar.projetoDoFragmento(location.hash);
      if (!d) return false;
      const arquivos = [];
      for (const a of d.arquivos) {
        const v = GandrProjeto.validarNomeArquivo(a.nome, arquivos.map((x) => x.nome));
        if (!v.erro) arquivos.push({ nome: v.nome, texto: a.texto });
      }
      if (!arquivos.length) throw new Error('o link não tem arquivos válidos');
      const p = GandrProjeto.novoProjeto(d.nome, arquivos, d.principal);
      p.temporario = true;
      p.entrada = d.entrada;
      trocarProjeto(p);
      aviso(`Projeto do link aberto: ${p.nome}. Ele é guardado neste navegador quando você mudar algo.`, 6000);
      return true;
    } catch (e) {
      aviso(`Não consegui abrir o link: ${e.message}`, 7000);
      return false;
    } finally {
      const url = new URL(location.href);
      url.hash = '';
      history.replaceState(null, '', url.href.replace(/#$/, ''));
    }
  }

  // ===== preferências (diálogo) =========================================================

  function abrirPreferencias() {
    $('prefTamanho').value = String(preferencias.tamanhoFonte);
    $('valorTamanho').textContent = String(preferencias.tamanhoFonte);
    $('prefNivel').value = preferencias.nivelPadrao;
    $('prefEntradaInterativa').checked = preferencias.entradaInterativa !== false;
    $('prefMostrarEntrada').checked = preferencias.mostrarEntrada !== false;
    $('prefLembrarPainel').checked = preferencias.lembrarPainel !== false;
    const d = $('dialogoPreferencias');
    if (typeof d.showModal === 'function') d.showModal();
    else d.setAttribute('open', '');
  }

  function mudouPreferencia() {
    preferencias.tamanhoFonte = Number($('prefTamanho').value);
    $('valorTamanho').textContent = String(preferencias.tamanhoFonte);
    preferencias.nivelPadrao = $('prefNivel').value;
    preferencias.entradaInterativa = $('prefEntradaInterativa').checked;
    preferencias.mostrarEntrada = $('prefMostrarEntrada').checked;
    preferencias.lembrarPainel = $('prefLembrarPainel').checked;
    aplicarPreferencias();
    guardarPreferencias();
    sincronizarRolagem();
    redesenharMarcas();
  }

  for (const id of ['prefTamanho', 'prefNivel', 'prefEntradaInterativa', 'prefMostrarEntrada', 'prefLembrarPainel']) {
    $(id).addEventListener(id === 'prefTamanho' ? 'input' : 'change', mudouPreferencia);
  }
  $('btPreferencias').addEventListener('click', abrirPreferencias);
  $('btPreferenciasPadrao').addEventListener('click', () => {
    const { ultimoProjeto, painel } = preferencias;
    Object.assign(preferencias, PREFERENCIAS_PADRAO, { ultimoProjeto, painel });
    abrirPreferencias();
    mudouPreferencia();
  });

  // ===== exercícios ====================================================================

  let exercicio = null; // { dados, chave }

  function chaveDoExercicio(dados) {
    return `gandr.exercicio.${hash(`${dados.titulo}\n${dados.arquivo_inicial || ''}`)}`;
  }

  function validarExercicio(dados) {
    if (!dados || typeof dados !== 'object') throw new Error('o arquivo não é um exercício');
    if (dados.formato !== 'gandr-exercicio-1') {
      throw new Error(`formato desconhecido (${dados.formato === undefined ? 'sem campo "formato"' : JSON.stringify(dados.formato)}); este editor lê "gandr-exercicio-1"`);
    }
    if (typeof dados.titulo !== 'string' || !dados.titulo.trim()) throw new Error('o exercício não tem título');
    if (!Array.isArray(dados.testes)) dados.testes = [];
    if (!Array.isArray(dados.funcoes_proibidas)) dados.funcoes_proibidas = [];
    dados.funcoes_proibidas = dados.funcoes_proibidas.filter((f) => typeof f === 'string' && f.trim());
    return dados;
  }

  function abrirExercicio(dados, origem) {
    dados = validarExercicio(dados);
    salvarAgora();
    guardarEstadoAba();
    exercicio = { dados, chave: chaveDoExercicio(dados), origem };
    $('abaExercicio').hidden = false;
    $('exTitulo').textContent = dados.titulo;
    const partes = [];
    if (dados.nivel) partes.push(`nível ${dados.nivel}`);
    if (dados.limite_passos) partes.push(`limite de ${Number(dados.limite_passos).toLocaleString('pt-BR')} instruções por teste`);
    $('exNivel').textContent = partes.join(' · ');
    $('exEnunciado').innerHTML = GandrMarkdown.renderizarMarkdown(dados.enunciado || '');
    desenharTestes(null);
    mostrarProibidas([]);
    const guardado = recordar(exercicio.chave);
    const nome = `${nomeDeArquivo(dados.titulo)}.gandr`;
    projetoExercicio = GandrProjeto.novoProjeto(dados.titulo, [{ nome, texto: guardado !== null ? guardado : String(dados.arquivo_inicial || '') }]);
    diagnosticosExtras = [];
    limparTestes();
    carregarAtivo({ mudou: true });
    $('entrada').value = dados.testes[0] ? dados.testes[0].entrada || '' : '';
    mostrarAba('Exercicio');
    if (guardado !== null) aviso('Sua resposta guardada neste navegador foi recuperada.');
  }

  function fecharExercicio(silencioso) {
    if (!exercicio) return;
    salvarAgora();
    exercicio = null;
    projetoExercicio = null;
    limparTestes();
    $('abaExercicio').hidden = true;
    diagnosticosExtras = diagnosticosExtras.filter((d) => !d.proibida);
    redesenharMarcas();
    desenharProblemas();
    if ($('abaExercicio').getAttribute('aria-selected') === 'true') mostrarAba('Saida');
    const url = new URL(location.href);
    if (url.searchParams.has('exercicio')) {
      url.searchParams.delete('exercicio');
      history.replaceState(null, '', url);
    }
    if (!silencioso) {
      $('entrada').value = projeto.entrada || '';
      carregarAtivo({ mudou: true });
      aviso('Exercício fechado. Sua resposta continua guardada neste navegador.');
    }
  }

  function mostrarProibidas(usos) {
    const caixa = $('exProibidas');
    if (!exercicio || !exercicio.dados.funcoes_proibidas.length) {
      caixa.hidden = true;
      return;
    }
    caixa.hidden = false;
    const lista = exercicio.dados.funcoes_proibidas.map((f) => `${f}`).join(', ');
    caixa.classList.toggle('violado', usos.length > 0);
    caixa.textContent = '';
    if (!usos.length) {
      caixa.appendChild(document.createTextNode(`Este exercício não permite usar: ${lista}.`));
      return;
    }
    caixa.appendChild(document.createTextNode(`Atenção: o código usa função proibida neste exercício (${lista}). A resposta não deve usá-la. Veja `));
    usos.slice(0, 5).forEach((u, i) => {
      if (i) caixa.appendChild(document.createTextNode(', '));
      caixa.appendChild(linkDeLinha(u.linha, u.coluna, `${u.nome} na linha ${u.linha}`));
    });
    caixa.appendChild(document.createTextNode('.'));
  }

  function visivel(s) {
    return s.replace(/ /g, '·').replace(/\t/g, '→');
  }

  /** Tabela linha a linha entre a saída esperada e a obtida. */
  function comparacao(esperado, obtido) {
    const tabela = criar('table', 'comparacao');
    const cab = criar('tr');
    for (const t of ['', 'esperado', 'obtido']) cab.appendChild(criar('th', '', t));
    tabela.appendChild(cab);
    const a = esperado.split('\n');
    const b = obtido.split('\n');
    const n = Math.max(a.length, b.length);
    let mostradas = 0;
    for (let i = 0; i < n && mostradas < 60; i++) {
      const ea = i < a.length ? a[i] : null;
      const ob = i < b.length ? b[i] : null;
      const tr = criar('tr', ea === ob ? '' : 'diferente');
      tr.appendChild(criar('td', 'num', String(i + 1)));
      // a última "linha" vazia depois do \n final só aparece se for diferente
      if (i === n - 1 && ea === '' && ob === '') continue;
      const tdA = criar('td', 'esp', ea === null ? '(nada)' : ea === '' && i < a.length - 1 ? '(linha vazia)' : visivel(ea));
      const tdB = criar('td', 'obt', ob === null ? '(nada)' : ob === '' && i < b.length - 1 ? '(linha vazia)' : visivel(ob));
      if (ea === null) tdA.classList.add('marca-invisivel');
      if (ob === null) tdB.classList.add('marca-invisivel');
      tr.appendChild(tdA);
      tr.appendChild(tdB);
      tabela.appendChild(tr);
      mostradas++;
    }
    return tabela;
  }

  function primeiraDiferenca(esperado, obtido) {
    const a = esperado.split('\n');
    const b = obtido.split('\n');
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
      if (a[i] !== b[i]) {
        if (a[i] === undefined) return `a saída tem linhas a mais a partir da linha ${i + 1}`;
        if (b[i] === undefined || (b[i] === '' && i === b.length - 1)) return `faltou a linha ${i + 1}: "${a[i]}"`;
        if (a[i].trim() === b[i].trim()) return `linha ${i + 1}: só os espaços são diferentes`;
        return `linha ${i + 1}: esperava "${a[i]}" e saiu "${b[i]}"`;
      }
    }
    return 'a diferença está nas quebras de linha';
  }

  function desenharTestes(resultados) {
    const lista = $('exTestes');
    const resumo = $('exResumo');
    lista.textContent = '';
    resumo.className = 'resumo-testes';
    const testes = exercicio ? exercicio.dados.testes : [];
    if (!testes.length) {
      resumo.textContent = 'Este exercício não traz testes públicos.';
      return;
    }
    if (!resultados) {
      resumo.textContent = `${testes.length} ${testes.length === 1 ? 'teste' : 'testes'}. Clique em Testar para rodar.`;
      testes.forEach((t, i) => {
        const li = criar('li');
        const cab = criar('div', 'cabeca-teste');
        cab.appendChild(criar('strong', '', t.nome || `teste ${i + 1}`));
        cab.appendChild(criar('span', 'nota', `peso ${t.peso ?? 1}`));
        li.appendChild(cab);
        lista.appendChild(li);
      });
      return;
    }
    const passaram = resultados.filter((r) => r.passou).length;
    const pesoTotal = resultados.reduce((s, r) => s + r.peso, 0);
    const pesoOk = resultados.filter((r) => r.passou).reduce((s, r) => s + r.peso, 0);
    resumo.classList.add(passaram === resultados.length ? 'tudo-certo' : 'falhou');
    resumo.textContent = `${passaram} de ${resultados.length} testes passaram (peso ${pesoOk} de ${pesoTotal}).`;
    resultados.forEach((r) => {
      const li = criar('li', r.passou ? 'passou' : 'falhou');
      const cab = criar('div', 'cabeca-teste');
      cab.appendChild(criar('strong', '', r.nome));
      cab.appendChild(criar('span', 'estado', r.passou ? 'passou' : 'falhou'));
      li.appendChild(cab);
      if (!r.passou) {
        let motivo;
        if (!r.compilou) motivo = 'o programa tem erros de compilação';
        else if (r.erro) motivo = `o programa parou com o erro ${r.erro.codigo}: ${r.erro.mensagem}`;
        else motivo = primeiraDiferenca(r.esperado, r.obtido);
        const p = criar('p', 'nota', motivo);
        if (r.erro && r.erro.linha) {
          p.appendChild(document.createTextNode(' '));
          p.appendChild(linkDeLinha(r.erro.linha, r.erro.coluna, `(ir para a linha ${r.erro.linha})`));
        }
        li.appendChild(p);
      }
      const det = criar('details', 'detalhe-teste');
      if (!r.passou) det.open = true;
      det.appendChild(criar('summary', '', 'entrada e saídas'));
      det.appendChild(criar('div', 'nota', 'Entrada:'));
      det.appendChild(criar('pre', 'bloco-entrada', r.entrada || '(nenhuma)'));
      det.appendChild(comparacao(r.esperado, r.obtido));
      det.appendChild(criar('p', 'nota', 'Espaços aparecem como · e tabulações como →.'));
      li.appendChild(det);
      lista.appendChild(li);
    });
  }

  async function testar() {
    if (!exercicio || rodando) return;
    mostrarAba('Exercicio');
    definirRodando(true, 'Rodando os testes...');
    $('exResumo').textContent = 'Rodando os testes...';
    try {
      const r = await execucao.chamar('testar', ta.value, exercicio.dados.testes, Number(exercicio.dados.limite_passos) || 0);
      desenharTestes(r);
      const ok = r.filter((x) => x.passou).length;
      definirRodando(false, `Testes: ${ok} de ${r.length} passaram.`);
    } catch (e) {
      desenharTestes(null);
      if (e.parado) {
        $('exResumo').textContent = 'Testes interrompidos.';
        definirRodando(false, 'Testes interrompidos.');
      } else definirRodando(false, `Falha: ${e.message}`);
    }
  }

  // ===== terminal (REPL) =================================================================

  // O terminal tem um trabalhador só dele, criado quando a aba abre pela
  // primeira vez: a sessão (variáveis e funções declaradas) vive na instância
  // do .wasm desse trabalhador. Parar encerra o trabalhador e a sessão.
  let trabalhadorTerminal = null;
  let terminalOcupado = false;
  const historicoTerminal = []; // comandos já enviados, para as setas
  let posHistorico = 0;
  let rascunhoTerminal = '';

  function abrirTerminal() {
    if (!trabalhadorTerminal) {
      trabalhadorTerminal = new Trabalhador('terminal');
      linhaTerminal('info', 'Terminal do Gandr: o que você declarar aqui continua valendo nos comandos seguintes. Digite :ajuda para os comandos.');
    }
    setTimeout(() => $('terminalEntrada').focus(), 0);
  }

  function linhaTerminal(classe, texto) {
    const h = $('terminalHistorico');
    h.appendChild(criar('div', classe, texto));
    h.scrollTop = h.scrollHeight;
  }

  function ajustarEntradaTerminal() {
    const e = $('terminalEntrada');
    e.rows = Math.min(10, e.value.split('\n').length);
    $('terminalPrompt').textContent = e.value.includes('\n') ? '..' : '>>';
  }

  function terminalRodando(sim) {
    terminalOcupado = sim;
    $('btPararTerminal').disabled = !sim;
    $('situacaoTerminal').textContent = sim ? 'Avaliando...' : 'Pronto.';
  }

  async function reiniciarSessaoTerminal() {
    if (!trabalhadorTerminal) return;
    if (terminalOcupado) {
      trabalhadorTerminal.reiniciar();
      terminalRodando(false);
    } else await trabalhadorTerminal.chamar('replReiniciar');
    linhaTerminal('info', 'Sessão recomeçada: as declarações anteriores foram esquecidas.');
  }

  function comandoDoTerminal(texto) {
    const t = texto.trim();
    if (t === ':ajuda') {
      linhaTerminal('info', [
        'Escreva declarações (var, const, função, classe...) e expressões; o valor de uma expressão aparece logo abaixo.',
        'Blocos com { continuam na linha seguinte até fechar.',
        ':limpar   esquece tudo o que foi declarado',
        ':tela     limpa a tela',
        'O terminal não lê a entrada: leia() aqui avisa que a entrada acabou.',
      ].join('\n'));
      return true;
    }
    if (t === ':limpar') {
      reiniciarSessaoTerminal();
      return true;
    }
    if (t === ':tela') {
      $('terminalHistorico').textContent = '';
      return true;
    }
    if (t === ':sair' || t === ':q') {
      linhaTerminal('info', 'No navegador o terminal continua aberto; use :limpar para recomeçar.');
      return true;
    }
    return false;
  }

  async function enviarTerminal() {
    if (terminalOcupado) return;
    const e = $('terminalEntrada');
    const texto = e.value;
    if (!texto.trim()) return;
    if (texto.trim().startsWith(':')) {
      linhaTerminal('comando', texto);
      e.value = '';
      ajustarEntradaTerminal();
      lembrarComando(texto);
      comandoDoTerminal(texto) || linhaTerminal('erro', `comando desconhecido: ${texto.trim()} (veja :ajuda)`);
      return;
    }
    abrirTerminal();
    terminalRodando(true);
    try {
      const r = await trabalhadorTerminal.chamar('replAvaliar', texto, LIMITE_EXECUCAO);
      if (r.incompleto) {
        // bloco aberto: continua na próxima linha
        e.value = `${texto}\n${recuoDaUltimaLinha(texto)}    `;
        ajustarEntradaTerminal();
        e.setSelectionRange(e.value.length, e.value.length);
        terminalRodando(false);
        return;
      }
      linhaTerminal('comando', texto);
      lembrarComando(texto);
      e.value = '';
      ajustarEntradaTerminal();
      if (r.saida) linhaTerminal('', r.saida.replace(/\n$/, ''));
      if (r.valor !== null && r.valor !== undefined) linhaTerminal('valor', r.valor);
      const erros = (r.diagnosticos || []).filter((d) => d.severidade === 'erro');
      for (const d of erros) {
        const onde = texto.includes('\n') && d.linha ? `linha ${d.linha}: ` : '';
        linhaTerminal('erro', `${onde}erro ${d.codigo}: ${d.mensagem}${d.sugestao ? `\n  dica: ${d.sugestao}` : ''}`);
      }
      for (const d of (r.diagnosticos || []).filter((x) => x.severidade !== 'erro')) {
        linhaTerminal('info', `${d.severidade} ${d.codigo}: ${d.mensagem}`);
      }
      terminalRodando(false);
    } catch (err) {
      terminalRodando(false);
      if (err.parado) linhaTerminal('erro', 'Parado. A sessão foi recomeçada (as declarações anteriores foram esquecidas).');
      else linhaTerminal('erro', `Falha: ${err.message}`);
    }
  }

  function recuoDaUltimaLinha(texto) {
    const ultima = texto.split('\n').pop();
    return ultima.match(/^\s*/)[0];
  }

  function lembrarComando(texto) {
    if (historicoTerminal[historicoTerminal.length - 1] !== texto) historicoTerminal.push(texto);
    if (historicoTerminal.length > 200) historicoTerminal.shift();
    posHistorico = historicoTerminal.length;
    rascunhoTerminal = '';
  }

  $('terminalEntrada').addEventListener('keydown', (ev) => {
    const e = ev.target;
    if (ev.key === 'Enter' && !ev.shiftKey) {
      ev.preventDefault();
      enviarTerminal();
    } else if (ev.key === 'ArrowUp' && !e.value.slice(0, e.selectionStart).includes('\n')) {
      if (posHistorico === 0) return;
      if (posHistorico === historicoTerminal.length) rascunhoTerminal = e.value;
      ev.preventDefault();
      posHistorico--;
      e.value = historicoTerminal[posHistorico];
      ajustarEntradaTerminal();
    } else if (ev.key === 'ArrowDown' && !e.value.slice(e.selectionEnd).includes('\n')) {
      if (posHistorico >= historicoTerminal.length) return;
      ev.preventDefault();
      posHistorico++;
      e.value = posHistorico === historicoTerminal.length ? rascunhoTerminal : historicoTerminal[posHistorico];
      ajustarEntradaTerminal();
    } else if (ev.key === 'Tab' && !ev.shiftKey && e.value.includes('\n')) {
      ev.preventDefault();
      e.setRangeText('    ', e.selectionStart, e.selectionEnd, 'end');
    }
  });
  $('terminalEntrada').addEventListener('input', ajustarEntradaTerminal);
  $('btLimparTerminal').addEventListener('click', () => {
    $('terminalHistorico').textContent = '';
    $('terminalEntrada').focus();
  });
  $('btReiniciarTerminal').addEventListener('click', () => {
    reiniciarSessaoTerminal();
    $('terminalEntrada').focus();
  });
  $('btPararTerminal').addEventListener('click', () => {
    if (!trabalhadorTerminal || !terminalOcupado) return;
    trabalhadorTerminal.reiniciar();
  });

  // ===== aba Testes (arquivos *.teste.gandr do projeto) ==================================

  const ehArquivoDeTeste = (nome) => /\.teste\.gandr$/.test(nome || '');
  let ultimoResultadoTestes = null;

  /** Mostra ou esconde a explicação de como escrever testes e acerta os botões. */
  function atualizarPainelTestes() {
    const p = atual();
    const tem = !!p && p.arquivos.some((a) => ehArquivoDeTeste(a.nome));
    $('testesVazio').hidden = tem;
    $('btCriarTeste').hidden = !!projetoExercicio;
    $('btRodarTestes').disabled = rodando || !tem;
    $('btRodarTestesArquivo').disabled = rodando || !ehArquivoDeTeste(p && p.ativo);
    if (!tem) {
      $('resumoTestesProjeto').textContent = '';
      $('resumoTestesProjeto').className = 'resumo-testes';
      $('resultadoTestes').textContent = '';
      $('contaTestes').hidden = true;
    } else if (!ultimoResultadoTestes) {
      const n = p.arquivos.filter((a) => ehArquivoDeTeste(a.nome)).length;
      $('resumoTestesProjeto').className = 'resumo-testes';
      $('resumoTestesProjeto').textContent = `${n} ${n === 1 ? 'arquivo' : 'arquivos'} de testes. Clique em Rodar testes.`;
    }
  }

  function limparTestes() {
    ultimoResultadoTestes = null;
    $('resultadoTestes').textContent = '';
    $('contaTestes').hidden = true;
    atualizarPainelTestes();
  }

  function plural(n, um, varios) {
    return `${n} ${n === 1 ? um : varios}`;
  }

  function desenharResultadoTestes(r) {
    const caixa = $('resultadoTestes');
    caixa.textContent = '';
    const resumo = $('resumoTestesProjeto');
    const total = r.passou + r.falhou + r.pulado;
    const partes = [`${plural(r.passou, 'passou', 'passaram')} de ${plural(total, 'teste', 'testes')}`];
    if (r.falhou) partes.push(plural(r.falhou, 'falhou', 'falharam'));
    if (r.pulado) partes.push(plural(r.pulado, 'pulado', 'pulados'));
    if (r.com_erro) partes.push(`${plural(r.com_erro, 'arquivo', 'arquivos')} com erro`);
    const ok = !r.falhou && !r.com_erro;
    resumo.className = `resumo-testes ${ok ? 'tudo-certo' : 'falhou'}`;
    resumo.textContent = r.arquivos.length ? `${partes.join(', ')}.` : 'Nenhum arquivo de testes para rodar.';
    const conta = $('contaTestes');
    conta.hidden = ok;
    conta.textContent = String(r.falhou + r.com_erro);
    for (const a of r.arquivos) {
      const cab = criar('h3', 'arquivo-testes');
      const abrir = criar('button', 'link-linha', a.arquivo);
      abrir.type = 'button';
      abrir.title = 'Abrir o arquivo';
      abrir.addEventListener('click', () => abrirAba(a.arquivo));
      cab.appendChild(abrir);
      const p = a.testes.filter((t) => t.situacao === 'passou').length;
      cab.appendChild(criar('span', 'nota', `${p} de ${a.testes.length}`));
      caixa.appendChild(cab);
      if (!a.compilou) {
        const alvo = criar('div');
        mostrarErrosDeCompilacao(alvo, a.diagnosticos || []);
        const titulo = alvo.querySelector('.titulo-erro');
        if (titulo) titulo.textContent = 'O arquivo de testes tem erros e não foi executado.';
        caixa.appendChild(alvo);
      } else if (a.erro) {
        const alvo = criar('div');
        mostrarErroExecucao(alvo, { erro: a.erro, diagnosticos: a.diagnosticos || [] });
        const titulo = alvo.querySelector('.titulo-erro');
        if (titulo) titulo.textContent = `fora dos testes, erro ${a.erro.codigo}: ${a.erro.mensagem}`;
        caixa.appendChild(alvo);
      }
      if (!a.testes.length) {
        if (a.compilou && !a.erro) caixa.appendChild(criar('p', 'nota', 'Nenhum teste neste arquivo (ou nenhum passou no filtro).'));
        continue;
      }
      const lista = criar('ol', 'lista-testes');
      for (const t of a.testes) {
        const li = criar('li', t.situacao);
        const c = criar('div', 'cabeca-teste');
        c.appendChild(criar('strong', '', t.nome_completo));
        c.appendChild(criar('span', 'estado', t.situacao));
        li.appendChild(c);
        if (t.mensagem) li.appendChild(criar('pre', 'mensagem-teste', t.mensagem));
        if (t.linha) {
          const lugar = criar('p', 'nota');
          lugar.appendChild(linkDeLinha(t.linha, t.coluna, `${t.arquivo}, linha ${t.linha}`, t.arquivo));
          li.appendChild(lugar);
        }
        if (t.saida) {
          const det = criar('details', 'detalhe-teste');
          det.appendChild(criar('summary', '', 'o que o teste escreveu'));
          det.appendChild(criar('pre', 'bloco-entrada', t.saida));
          li.appendChild(det);
        }
        lista.appendChild(li);
      }
      caixa.appendChild(lista);
    }
  }

  async function rodarTestesDoProjeto(soEste) {
    if (rodando) return;
    salvarAgora();
    const p = atual();
    if (!p) return;
    mostrarAba('Testes');
    const arquivo = soEste ? p.ativo : '';
    if (soEste && !ehArquivoDeTeste(arquivo)) return aviso('Abra um arquivo .teste.gandr para rodar só ele.');
    definirRodando(true, 'Rodando os testes...');
    $('resumoTestesProjeto').className = 'resumo-testes';
    $('resumoTestesProjeto').textContent = 'Rodando os testes...';
    const inicio = performance.now();
    try {
      const r = await execucao.chamar('testarProjeto', GandrProjeto.paraVm(p), arquivo, $('filtroTestes').value.trim(), 0);
      ultimoResultadoTestes = r;
      desenharResultadoTestes(r);
      const ms = Math.round(performance.now() - inicio);
      definirRodando(false, `Testes: ${r.passou} passaram, ${r.falhou} falharam (${ms} ms).`);
    } catch (e) {
      const texto = e.parado ? 'Testes interrompidos.' : `Falha: ${e.message}`;
      $('resumoTestesProjeto').textContent = texto;
      definirRodando(false, texto);
    }
  }

  /** Cria um arquivo de testes para o arquivo principal, com um exemplo. */
  function criarArquivoDeTeste() {
    if (projetoExercicio) return;
    const base = projeto.principal.replace(/\.gandr$/, '');
    const nomes = projeto.arquivos.map((a) => a.nome);
    let nome = `${base}.teste.gandr`;
    for (let i = 2; nomes.includes(nome); i++) nome = `${base}${i}.teste.gandr`;
    const modulo = nomeBase(base);
    const texto =
      'importar { teste, afirmar } de testes\n' +
      `// importar { minhaFunção } de "${modulo}"\n\n` +
      'teste("um exemplo", função() {\n    afirmar.igual(1 + 1, 2)\n})\n';
    guardarEstadoAba();
    GandrProjeto.criarArquivo(projeto, nome, texto);
    delete projeto.temporario;
    carregarAtivo();
    salvarAgora();
    atualizarPainelTestes();
    aviso(`Arquivo criado: ${nome}`);
  }

  function textoDaResposta(nome) {
    const limpar = (s) => String(s).replace(/[\r\n]+/g, ' ').trim();
    let codigo = ta.value;
    // tira um cabeçalho de entrega antigo (resposta reaberta)
    codigo = codigo.replace(/^\/\/ exercício: .*\n\/\/ aluno: .*\n/, '');
    return `// exercício: ${limpar(exercicio.dados.titulo)}\n// aluno: ${limpar(nome)}\n${codigo}`;
  }

  function baixarResposta() {
    if (!exercicio) return;
    const d = $('dialogoAluno');
    const campo = $('nomeAluno');
    campo.value = recordar('gandr.aluno') || '';
    $('previaArquivo').textContent = `${nomeDeArquivo(campo.value || 'nome do aluno')}.gandr`;
    if (typeof d.showModal === 'function') {
      d.returnValue = '';
      d.showModal();
      campo.focus();
    } else {
      const nome = prompt('Seu nome completo:');
      if (nome && nome.trim()) entregar(nome.trim());
    }
  }

  function entregar(nome) {
    lembrar('gandr.aluno', nome);
    salvarAgora();
    baixar(`${nomeDeArquivo(nome)}.gandr`, textoDaResposta(nome));
    aviso(`Resposta baixada: ${nomeDeArquivo(nome)}.gandr`);
  }

  $('nomeAluno').addEventListener('input', () => {
    $('previaArquivo').textContent = `${nomeDeArquivo($('nomeAluno').value || 'nome do aluno')}.gandr`;
  });
  $('dialogoAluno').addEventListener('close', () => {
    const d = $('dialogoAluno');
    const nome = $('nomeAluno').value.trim();
    if (d.returnValue === 'baixar' && nome) entregar(nome);
  });

  async function exercicioDaUrl() {
    const param = new URLSearchParams(location.search).get('exercicio');
    if (!param) return false;
    let url;
    try {
      url = new URL(param, location.href);
    } catch (_) {
      aviso('O endereço do exercício é inválido.', 6000);
      return false;
    }
    if (url.origin !== location.origin) {
      aviso('Por segurança, o exercício precisa estar no mesmo site do editor.', 7000);
      return false;
    }
    try {
      const r = await fetch(url.href, { cache: 'no-cache' });
      if (!r.ok) throw new Error(`HTTP ${r.status}`);
      abrirExercicio(await r.json(), url.href);
      return true;
    } catch (e) {
      aviso(`Não consegui abrir o exercício: ${e.message}`, 7000);
      return false;
    }
  }

  // ===== entrega pela plataforma (LTI 1.3) ==============================================
  // Aberto pelo Moodle, Canvas ou Blackboard (gandr lti servir), o endereço traz
  // ?lti=<sessão>: o botão Entregar manda a resposta ao servidor, que corrige e
  // envia a nota ao livro de notas da plataforma.

  const sessaoLti = new URLSearchParams(location.search).get('lti');

  function prepararLti() {
    if (!sessaoLti || !exercicio) return;
    $('btEntregarLti').hidden = false;
    $('btBaixarResposta').hidden = true;
    $('btFecharExercicio').hidden = true;
  }

  async function entregarLti() {
    if (!sessaoLti || !exercicio || rodando) return;
    const botao = $('btEntregarLti');
    const caixa = $('exEntrega');
    botao.disabled = true;
    caixa.hidden = false;
    caixa.textContent = 'Corrigindo a resposta...';
    salvarAgora();
    try {
      const url = new URL(`../lti/entregar?sessao=${encodeURIComponent(sessaoLti)}`, location.href);
      const r = await fetch(url.href, { method: 'POST', headers: { 'Content-Type': 'text/plain; charset=utf-8' }, body: ta.value });
      const j = await r.json();
      if (!r.ok || j.erro) throw new Error(j.erro || `HTTP ${r.status}`);
      const nota = Number(j.nota).toLocaleString('pt-BR', { maximumFractionDigits: 2 });
      const maximo = Number(j.maximo).toLocaleString('pt-BR', { maximumFractionDigits: 2 });
      caixa.textContent = `Nota ${nota} de ${maximo}. ${j.resumo || ''} ${j.enviada ? 'A nota foi para o livro de notas.' : `A nota não foi para o livro de notas: ${j.mensagem}`}`.trim();
      aviso(j.enviada ? `Entregue: nota ${nota} de ${maximo}` : `Corrigido (nota ${nota}), mas a nota não foi enviada`, 6000);
    } catch (e) {
      caixa.textContent = `A entrega falhou: ${e.message}. Sua resposta continua guardada neste navegador; tente de novo.`;
    } finally {
      botao.disabled = false;
    }
  }

  $('btEntregarLti').addEventListener('click', entregarLti);

  // ===== tema ==========================================================================

  function alternarTema() {
    const raiz = document.documentElement;
    const escuroAgora = raiz.dataset.tema
      ? raiz.dataset.tema === 'escuro'
      : matchMedia('(prefers-color-scheme: dark)').matches;
    raiz.dataset.tema = escuroAgora ? 'claro' : 'escuro';
    lembrar('gandr.tema', raiz.dataset.tema);
    painelMemoria.redesenharSetas();
  }

  // ===== ligações ======================================================================

  $('btExecutar').addEventListener('click', executar);
  $('btPasso').addEventListener('click', passoAPasso);
  $('btPassoVazio').addEventListener('click', passoAPasso);
  $('btParar').addEventListener('click', parar);
  $('formLeia').addEventListener('submit', (ev) => {
    ev.preventDefault();
    responderAoPrograma($('campoLeia').value);
  });
  $('btFimEntrada').addEventListener('click', () => responderAoPrograma(null));
  $('campoLeia').addEventListener('keydown', (ev) => {
    // Ctrl+D encerra a entrada, como no terminal
    if (ev.key === 'd' && ev.ctrlKey) {
      ev.preventDefault();
      responderAoPrograma(null);
    }
  });
  $('btRodarTestes').addEventListener('click', () => rodarTestesDoProjeto(false));
  $('btRodarTestesArquivo').addEventListener('click', () => rodarTestesDoProjeto(true));
  $('btCriarTeste').addEventListener('click', criarArquivoDeTeste);
  $('filtroTestes').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') rodarTestesDoProjeto(false);
  });
  $('btFormatar').addEventListener('click', formatar);
  $('btDiagramas').addEventListener('click', () => mostrarAba('Diagramas'));
  $('btAtualizarDiagrama').addEventListener('click', desenharDiagrama);
  $('selDiagrama').addEventListener('change', desenharDiagrama);
  $('btBaixarSvg').addEventListener('click', () => {
    if (!svgAtual) {
      aviso('Desenhe um diagrama primeiro.');
      return;
    }
    const escolha = $('selDiagrama').value.replace('fluxo:', 'fluxograma-').replace(/[^\w-]+/g, '-');
    baixar(`${escolha || 'diagrama'}.svg`, svgAtual, 'image/svg+xml');
  });
  $('btLimparSaida').addEventListener('click', () => {
    $('saida').textContent = '';
    $('erroExecucao').textContent = '';
  });
  $('btAbrir').addEventListener('click', () => $('arquivoCodigo').click());
  $('arquivoCodigo').addEventListener('change', async (e) => {
    const f = e.target.files && e.target.files[0];
    e.target.value = '';
    if (!f) return;
    try {
      if (exercicio) fecharExercicio(true);
      await abrirArquivoDeCodigo(f);
    } catch (erro) {
      aviso(`não consegui abrir: ${erro.message}`);
    }
  });
  $('btBaixar').addEventListener('click', baixarCodigo);
  $('btMenuProjeto').addEventListener('click', () => {
    const m = $('menuProjeto');
    m.hidden = !m.hidden;
    $('btMenuProjeto').setAttribute('aria-expanded', String(!m.hidden));
    if (!m.hidden) m.querySelector('button').focus();
  });
  for (const id of ['menuProjeto', 'menuArquivo']) {
    $(id).addEventListener('click', (e) => {
      if (e.target.closest('button')) fecharMenus();
    });
    $(id).addEventListener('keydown', (e) => {
      const itens = [...$(id).querySelectorAll('button:not(:disabled)')];
      const i = itens.indexOf(document.activeElement);
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault();
        itens[(i + (e.key === 'ArrowDown' ? 1 : itens.length - 1)) % itens.length].focus();
      } else if (e.key === 'Escape') {
        fecharMenus();
        (id === 'menuProjeto' ? $('btMenuProjeto') : ta).focus();
      }
    });
  }
  document.addEventListener('click', (e) => fecharMenus(e.target), true);
  $('btNovoProjeto').addEventListener('click', novoProjeto);
  $('btCompartilhar').addEventListener('click', abrirCompartilhar);
  $('btCopiarLink').addEventListener('click', copiarLink);
  $('btVerTraducao').addEventListener('click', abrirTraducao);
  $('selTraducao').addEventListener('change', mostrarTraducao);
  $('btCopiarTraducao').addEventListener('click', copiarTraducao);
  for (const el of document.querySelectorAll('input[name="oQue"], #compartilharEntrada')) el.addEventListener('change', atualizarLink);
  window.addEventListener('hashchange', () => {
    projetoDoLink();
  });
  $('btAbrirProjeto').addEventListener('click', abrirListaDeProjetos);
  $('btRenomearProjeto').addEventListener('click', renomearProjeto);
  $('btApagarProjeto').addEventListener('click', apagarProjetoAtual);
  $('btExportarZip').addEventListener('click', () => exportarProjeto('zip'));
  $('btExportarJson').addEventListener('click', () => exportarProjeto('json'));
  $('btImportarProjeto').addEventListener('click', () => $('arquivoProjeto').click());
  $('arquivoProjeto').addEventListener('change', async (e) => {
    const f = e.target.files && e.target.files[0];
    e.target.value = '';
    if (!f) return;
    try {
      await importarProjeto(f);
    } catch (erro) {
      aviso(`Não consegui importar o projeto: ${erro.message}`, 7000);
    }
  });
  $('btNovoArquivo').addEventListener('click', novoArquivo);
  $('btRenomearArquivo').addEventListener('click', () => renomearArquivo(arquivoDoMenu));
  $('btPrincipalArquivo').addEventListener('click', () => definirPrincipal(arquivoDoMenu));
  $('btApagarArquivo').addEventListener('click', () => apagarArquivo(arquivoDoMenu));
  $('entrada').addEventListener('input', () => {
    if (projetoExercicio || !projeto) return;
    projeto.entrada = $('entrada').value;
    salvarDepois();
  });
  $('btAbrirExercicio').addEventListener('click', () => $('arquivoExercicio').click());
  $('arquivoExercicio').addEventListener('change', async (e) => {
    const f = e.target.files && e.target.files[0];
    e.target.value = '';
    if (!f) return;
    try {
      abrirExercicio(JSON.parse(await lerArquivo(f)), f.name);
      aviso(`Exercício aberto: ${exercicio.dados.titulo}`);
    } catch (erro) {
      aviso(`Não consegui abrir o exercício: ${erro.message}`, 6000);
    }
  });
  $('btTestar').addEventListener('click', testar);
  $('btBaixarResposta').addEventListener('click', baixarResposta);
  $('btFecharExercicio').addEventListener('click', () => fecharExercicio(false));
  $('btTema').addEventListener('click', alternarTema);

  document.addEventListener('keydown', (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    if (ctrl && e.key === 'Enter') {
      e.preventDefault();
      if (e.shiftKey) passoAPasso();
      else executar();
      return;
    }
    if (e.shiftKey && e.altKey && (e.key === 'F' || e.key === 'f')) {
      e.preventDefault();
      formatar();
      return;
    }
    if (ctrl && (e.key === 's' || e.key === 'S')) {
      e.preventDefault();
      baixarCodigo();
      return;
    }
    // setas andam no tempo quando o painel de memória está aberto e o foco
    // não está num campo de texto
    if ($('painelMemoria').hidden || !painelMemoria.ativo()) return;
    const alvo = e.target;
    if (alvo === $('mBarra')) return; // a barra já trata as setas
    if (alvo instanceof HTMLTextAreaElement || alvo instanceof HTMLInputElement || alvo instanceof HTMLSelectElement) return;
    if (alvo && alvo.getAttribute && alvo.getAttribute('role') === 'tab') return;
    if (e.key === 'ArrowLeft') painelMemoria.voltar();
    else if (e.key === 'ArrowRight') painelMemoria.avancar();
    else if (e.key === 'Home') painelMemoria.primeiro();
    else if (e.key === 'End') painelMemoria.ultimo();
    else return;
    e.preventDefault();
  });

  window.addEventListener('beforeunload', salvarAgora);

  // ===== começo ========================================================================

  const BOAS_VINDAS = `// Bem-vindo ao editor do Gandr! Tudo roda no seu navegador.
// Executar (Ctrl+Enter) roda o programa; Passo a passo mostra a memória.

função fatorial(n: inteiro): inteiro {
    se n <= 1 {
        retorna 1
    }
    retorna n * fatorial(n - 1)
}

var notas = [7, 9, 4]
var soma = 0
para cada nota em notas {
    soma += nota
}
escreva("Soma das notas: \${soma}")
escreva("5! = \${fatorial(5)}")
`;

  /** Último projeto aberto, o código do editor antigo ou um projeto novo de boas-vindas. */
  function projetoInicial() {
    const ultimo = preferencias.ultimoProjeto && armazem.carregar(preferencias.ultimoProjeto);
    if (ultimo) return ultimo;
    const primeiro = armazem.listar()[0];
    const guardado = primeiro && armazem.carregar(primeiro.id);
    if (guardado) return guardado;
    const migrado = armazem.migrarAntigo();
    if (migrado && migrado.arquivos[0].texto.trim()) return migrado;
    return GandrProjeto.novoProjeto('Meu projeto', [{ nome: 'programa.gandr', texto: BOAS_VINDAS }]);
  }

  async function comecar() {
    aplicarPreferencias();
    prepararExemplos();
    projeto = projetoInicial();
    $('entrada').value = projeto.entrada || '';
    const doLink = await projetoDoLink();
    const veioDaUrl = !doLink && (await exercicioDaUrl());
    if (veioDaUrl) prepararLti();
    if (!veioDaUrl && !doLink) {
      carregarAtivo();
      salvarAgora();
    }
    const painel = preferencias.painel;
    if (!veioDaUrl && preferencias.lembrarPainel !== false && painel !== 'Saida' && painel !== 'Exercicio' && ABAS.includes(painel)) {
      mostrarAba(painel);
    }
    desenharProblemas();
  }

  comecar();
})();
