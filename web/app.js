// Editor web do Gandr: tudo roda no navegador (gandr.wasm num Web Worker).
//
// Partes: trabalhadores (execução e auxiliar), editor (textarea com camadas de
// realce e sublinhado, números de linha, recuo automático), verificação
// enquanto digita, execução e passo a passo, painel de memória, diagramas,
// exemplos, arquivos e exercícios.

/* global GandrRealce, GandrMarkdown, GandrMemoria */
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
      moduloPronto.then(() => {
        try {
          this.w.postMessage({ tipo: 'iniciar', modulo: moduloWasm });
        } catch (_) {
          this.w.postMessage({ tipo: 'iniciar', modulo: null });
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
      if (!d.linha) continue;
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
      if (!d.linha) continue;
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
  function irPara(linha, coluna, fim) {
    calcularInicios(ta.value);
    const ini = indiceDe(linha, coluna || 1);
    const ate = fim ? Math.max(ini, indiceDe(fim.linha, fim.coluna)) : ini;
    ta.focus();
    ta.setSelectionRange(ini, ate);
    mostrarLinha(linha);
    mostrarProblemaDaLinha();
  }

  function definirCodigo(texto, nome) {
    ta.value = texto;
    ta.setSelectionRange(0, 0);
    ta.scrollTop = 0;
    ta.scrollLeft = 0;
    if (nome) $('nomeArquivo').textContent = nome;
    diagnosticosExtras = [];
    aoMudarCodigo();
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
    diagnosticosExtras = diagnosticosExtras.filter((d) => d.proibida);
    aoMudarCodigo();
  });
  for (const ev of ['keyup', 'click', 'select']) ta.addEventListener(ev, mostrarProblemaDaLinha);

  function mostrarProblemaDaLinha() {
    const caixa = $('problemaDaLinha');
    calcularInicios(ta.value);
    const linha = linhaDoIndice(ta.selectionStart);
    const daLinha = todosDiagnosticos()
      .filter((d) => d.linha && d.linha <= linha && (d.fim ? d.fim.linha : d.linha) >= linha)
      .sort((a, b) => (PESO[b.severidade] || 0) - (PESO[a.severidade] || 0));
    caixa.textContent = '';
    if (!daLinha.length) return;
    const d = daLinha[0];
    caixa.appendChild(criar('span', d.severidade, `${d.severidade} ${d.codigo}: `));
    caixa.appendChild(document.createTextNode(d.mensagem + (d.sugestao ? ` (sugestão: ${d.sugestao})` : '')));
  }

  // ===== verificação enquanto digita ===================================================

  let temporizadorVerificacao = null;
  let temporizadorSalvar = null;
  let versaoCodigo = 0;

  function aoMudarCodigo() {
    versaoCodigo++;
    desenharEditor();
    agendarVerificacao();
    clearTimeout(temporizadorSalvar);
    temporizadorSalvar = setTimeout(salvarCodigo, 500);
    if (painelMemoria.ativo()) {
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
    try {
      const ds = await auxiliar.chamar('verificar', codigo);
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
      const erros = ds.filter((d) => d.severidade === 'erro').length;
      situacao.classList.toggle('ruim', erros > 0);
      situacao.classList.toggle('bom', erros === 0);
      situacao.textContent = erros === 0 ? 'sem erros' : erros === 1 ? '1 erro' : `${erros} erros`;
    } catch (e) {
      situacao.textContent = `não consegui verificar: ${e.message}`;
      situacao.classList.add('ruim');
    }
  }

  function desenharProblemas() {
    const lista = $('listaProblemas');
    lista.textContent = '';
    const todos = todosDiagnosticos()
      .slice()
      .sort((a, b) => (a.linha || 1e9) - (b.linha || 1e9) || (a.coluna || 0) - (b.coluna || 0));
    for (const d of todos) {
      const li = criar('li');
      const b = criar('button', 'problema');
      b.type = 'button';
      b.appendChild(criar('span', `selo ${d.severidade}`, d.severidade));
      const corpo = criar('span');
      corpo.appendChild(criar('span', 'msg', d.mensagem));
      corpo.appendChild(document.createTextNode(' '));
      const lugar = d.linha ? `linha ${d.linha}, coluna ${d.coluna}` : 'sem posição';
      corpo.appendChild(criar('span', 'lugar', `${lugar} · ${d.codigo}`));
      b.appendChild(corpo);
      if (d.sugestao) b.appendChild(criar('span', 'sug', `sugestão: ${d.sugestao}`));
      else if (d.explicacao) b.appendChild(criar('span', 'sug', d.explicacao));
      if (d.linha) b.addEventListener('click', () => irPara(d.linha, d.coluna, d.fim));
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

  const ABAS = ['Saida', 'Problemas', 'Memoria', 'Diagramas', 'Exercicio'];
  function mostrarAba(nome) {
    const chave = semAcentos(nome);
    for (const a of ABAS) {
      const ativa = a === chave;
      $(`aba${a}`).setAttribute('aria-selected', String(ativa));
      $(`aba${a}`).tabIndex = ativa ? 0 : -1;
      $(`painel${a}`).hidden = !ativa;
    }
    if (chave === 'Memoria') painelMemoria.redesenharSetas();
    if (chave === 'Diagramas') desenharDiagrama();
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
    $('btParar').disabled = !sim;
    if (texto !== undefined) {
      const s = $('situacaoExecucao');
      s.textContent = texto;
      s.classList.remove('ruim', 'bom');
    }
  }

  function linkDeLinha(linha, coluna, rotulo) {
    const b = criar('button', 'link-linha', rotulo || `linha ${linha}`);
    b.type = 'button';
    b.addEventListener('click', () => irPara(linha, coluna || 1));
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
      p.appendChild(linkDeLinha(e.linha, e.coluna));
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
        p.appendChild(linkDeLinha(q.linha, q.coluna, `${q.funcao} (linha ${q.linha})`));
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
        p.appendChild(linkDeLinha(d.linha, d.coluna));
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

  async function executar() {
    if (rodando) return;
    const codigo = ta.value;
    const entrada = $('entrada').value;
    mostrarAba('Saida');
    $('saida').textContent = '';
    $('erroExecucao').textContent = '';
    definirRodando(true, 'Executando...');
    const inicio = performance.now();
    try {
      const r = await execucao.chamar('executar', codigo, entrada, LIMITE_EXECUCAO);
      const ms = Math.round(performance.now() - inicio);
      $('saida').textContent = r.saida;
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
        if (!r.saida) $('saida').textContent = '(o programa não escreveu nada)';
      }
      marcarErroDeExecucao(r);
    } catch (e) {
      if (e.parado) definirRodando(false, 'Execução interrompida.');
      else definirRodando(false, `Falha: ${e.message}`);
    }
  }

  async function passoAPasso() {
    if (rodando) return;
    const codigo = ta.value;
    const entrada = $('entrada').value;
    definirRodando(true, 'Gravando os passos...');
    $('mAviso').hidden = true;
    try {
      const r = await execucao.chamar('rastrear', codigo, entrada, MAX_PASSOS_RASTRO);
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
    (passo) => destacarLinha(passo ? passo.linha : null),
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

  async function desenharDiagrama() {
    const alvo = $('diagrama');
    await atualizarListaDiagramas();
    const escolha = $('selDiagrama').value || 'classes';
    try {
      const r = escolha === 'classes'
        ? await auxiliar.chamar('diagramaClasses', ta.value)
        : await auxiliar.chamar('fluxograma', ta.value, escolha.slice('fluxo:'.length));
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

  const EXEMPLOS = [
    { arquivo: 'ola.gandr', titulo: 'Olá, mundo' },
    { arquivo: 'media.gandr', titulo: 'Média de números lidos', entrada: '3\n7\n8\n10\n' },
    { arquivo: 'tabuada.gandr', titulo: 'Tabuada', entrada: '7\n' },
    { arquivo: 'notas.gandr', titulo: 'Notas e situação dos alunos' },
    { arquivo: 'frequencia.gandr', titulo: 'Frequência de palavras' },
    { arquivo: 'algoritmos.gandr', titulo: 'Ordenação, busca binária e mdc' },
    { arquivo: 'erro_didatico.gandr', titulo: 'Um erro de propósito' },
    { arquivo: 'banco.gandr', titulo: 'POO: banco' },
    { arquivo: 'zoologico.gandr', titulo: 'POO: zoológico' },
  ];

  function prepararExemplos() {
    const sel = $('selExemplos');
    for (const ex of EXEMPLOS) sel.appendChild(new Option(ex.titulo, ex.arquivo));
    sel.addEventListener('change', async () => {
      const ex = EXEMPLOS.find((x) => x.arquivo === sel.value);
      sel.value = '';
      if (!ex) return;
      if (exercicio && !confirm('Abrir um exemplo fecha o exercício (sua resposta fica guardada neste navegador). Continuar?')) return;
      try {
        const r = await fetch(`exemplos/${ex.arquivo}`);
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        fecharExercicio(true);
        definirCodigo((await r.text()).replace(/\r\n?/g, '\n'), ex.arquivo);
        $('entrada').value = ex.entrada || '';
        aviso(`Exemplo aberto: ${ex.titulo}`);
      } catch (e) {
        aviso(`não consegui abrir o exemplo: ${e.message}`);
      }
    });
  }

  // ===== arquivos e dialetos ===========================================================

  const DIALETOS = { alg: 'visualg', por: 'portugol', delegua: 'delegua', egua: 'delegua' };

  async function abrirArquivoDeCodigo(arquivo) {
    const texto = await lerArquivo(arquivo);
    const ext = (arquivo.name.split('.').pop() || '').toLowerCase();
    const dialeto = DIALETOS[ext];
    if (!dialeto) {
      definirCodigo(texto, arquivo.name);
      aviso(`Arquivo aberto: ${arquivo.name}`);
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
    definirCodigo(r.codigo, nome);
    const avisos = (r.diagnosticos || []).length;
    aviso(`${arquivo.name} (${r.dialeto}) traduzido para Gandr${avisos ? `, com ${avisos} observação(ões)` : ''}.`, 5000);
  }

  function baixarCodigo() {
    let nome = $('nomeArquivo').textContent.trim() || 'programa.gandr';
    if (!nome.endsWith('.gandr')) nome += '.gandr';
    baixar(nome, ta.value);
  }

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
    salvarCodigo();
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
    definirCodigo(guardado !== null ? guardado : String(dados.arquivo_inicial || ''), nome);
    $('entrada').value = dados.testes[0] ? dados.testes[0].entrada || '' : '';
    mostrarAba('Exercicio');
    if (guardado !== null) aviso('Sua resposta guardada neste navegador foi recuperada.');
  }

  function fecharExercicio(silencioso) {
    if (!exercicio) return;
    salvarCodigo();
    exercicio = null;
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
      definirCodigo(recordar('gandr.codigo') || '', 'programa.gandr');
      aviso('Exercício fechado. Sua resposta continua guardada neste navegador.');
    }
  }

  function salvarCodigo() {
    if (exercicio) lembrar(exercicio.chave, ta.value);
    else lembrar('gandr.codigo', ta.value);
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
    salvarCodigo();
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
  $('btParar').addEventListener('click', parar);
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

  window.addEventListener('beforeunload', salvarCodigo);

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

  async function comecar() {
    prepararExemplos();
    const veioDaUrl = await exercicioDaUrl();
    if (!veioDaUrl) {
      const guardado = recordar('gandr.codigo');
      definirCodigo(guardado !== null && guardado.trim() ? guardado : BOAS_VINDAS, 'programa.gandr');
    }
    desenharProblemas();
  }

  comecar();
})();
