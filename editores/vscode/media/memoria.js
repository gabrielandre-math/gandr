// Desenho do painel de memória (roda dentro do webview).
//
// Recebe o JSON de `gandr rastrear --json` e desenha, para cada passo, os
// quadros da pilha com suas variáveis e os objetos do montão, com setas das
// referências até os objetos. O formato é:
//
//   { "arquivo": "programa.gandr", "saida": "texto completo",
//     "erro": null | { "codigo", "mensagem", "linha", "coluna" },
//     "truncado": false, "contadores": { ... },
//     "passos": [ {
//       "linha": 5, "coluna": 1, "arquivo": "programa.gandr",
//       "explicacao": "linha 4: a variável `i` passou de 2 para 3",
//       "saida": "saída até este passo",
//       "quadros": [ { "funcao": "programa principal", "linha": 5,
//                      "variaveis": [ { "nome": "i", "valor": { "tipo": "inteiro", "texto": "3" } },
//                                     { "nome": "v", "valor": { "ref": 1 } } ] } ],
//       "globais": [ ...mesmo formato das variáveis... ],
//       "montao": { "1": { "tipo": "vetor", "itens": [valores] },
//                   "2": { "tipo": "dicionário", "entradas": [[chave, valor]] },
//                   "3": { "tipo": "Conta", "classe": "Conta", "campos": { "saldo": valor } },
//                   "4": { "tipo": "função", "nome": "f" } }
//   } ] }
//
// Um valor simples vem já em texto, como aparece no código (`"oi"`, `3`,
// `verdadeiro`), e é desenhado assim, sem aspas a mais. O passo k mostra a
// memória antes de executar a linha dele; a explicação conta o que a linha do
// passo anterior fez.
//
// O desenho é tolerante a variações: aceita variáveis como lista ou como
// objeto, nomes de campo com ou sem acento e referências escritas como
// { "ref": id }, { "referencia": id }, { "$ref": id } ou { "id": id }.

(function () {
  'use strict';

  const vscode = acquireVsCodeApi();
  const SVG = 'http://www.w3.org/2000/svg';

  const el = (id) => document.getElementById(id);
  const elementos = {
    titulo: el('titulo'),
    situacao: el('situacao'),
    atualizar: el('atualizar'),
    controles: el('controles'),
    inicio: el('inicio'),
    anterior: el('anterior'),
    tocar: el('tocar'),
    proximo: el('proximo'),
    fim: el('fim'),
    linhaDoTempo: el('linhaDoTempo'),
    rotuloPasso: el('rotuloPasso'),
    conteudo: el('conteudo'),
    pilha: el('pilha'),
    montao: el('montao'),
    setas: el('setas'),
    saida: el('saida'),
    explicacao: el('explicacao'),
  };

  const estadoSalvo = vscode.getState() || {};
  let arquivo = estadoSalvo.arquivo || '';
  let passos = [];
  let indice = 0;
  let tocando = null;
  let erroGeral = '';

  // -------------------------------------------------------------------------
  // Normalização do formato

  function campo(objeto, ...nomes) {
    if (!objeto || typeof objeto !== 'object') return undefined;
    for (const n of nomes) if (objeto[n] !== undefined) return objeto[n];
    return undefined;
  }

  /** Lista de variáveis: aceita [{nome, valor}] ou {nome: valor}. */
  function listaDeVariaveis(v) {
    if (Array.isArray(v)) {
      return v.map((item, i) =>
        item && typeof item === 'object' && !Array.isArray(item) && ('nome' in item || 'valor' in item)
          ? { nome: String(campo(item, 'nome') ?? i), valor: campo(item, 'valor'), tipo: campo(item, 'tipo') }
          : { nome: String(i), valor: item },
      );
    }
    if (v && typeof v === 'object') return Object.keys(v).map((k) => ({ nome: k, valor: v[k] }));
    return [];
  }

  function normalizarPasso(p, i) {
    const quadros = (campo(p, 'quadros', 'pilha', 'frames') || []).map((q, j) => ({
      funcao: String(campo(q, 'funcao', 'função', 'nome') ?? `quadro ${j + 1}`),
      linha: campo(q, 'linha'),
      variaveis: listaDeVariaveis(campo(q, 'variaveis', 'variáveis', 'locais')),
    }));
    let montao = campo(p, 'montao', 'montão', 'heap') || {};
    if (Array.isArray(montao)) {
      const m = {};
      montao.forEach((o, j) => {
        m[String(campo(o, 'id') ?? j)] = o;
      });
      montao = m;
    }
    const saida = campo(p, 'saida', 'saída');
    const explicacao = campo(p, 'explicacao', 'explicação');
    return {
      numero: i + 1,
      linha: campo(p, 'linha'),
      arquivo: campo(p, 'arquivo'),
      explicacao: typeof explicacao === 'string' ? explicacao : undefined,
      evento: campo(p, 'evento', 'tipo'),
      quadros,
      globais: listaDeVariaveis(campo(p, 'globais', 'global')),
      montao,
      saida: typeof saida === 'string' ? saida : saida === undefined ? undefined : JSON.stringify(saida),
      erro: campo(p, 'erro'),
    };
  }

  function normalizar(rastro) {
    erroGeral = '';
    let lista = Array.isArray(rastro) ? rastro : campo(rastro, 'passos', 'steps');
    if (!Array.isArray(lista)) lista = [];
    if (rastro && !Array.isArray(rastro) && rastro.erro) erroGeral = textoDoErro(rastro.erro);
    if (rastro && !Array.isArray(rastro) && rastro.truncado) {
      erroGeral = erroGeral
        ? `${erroGeral}\n(o rastro foi cortado: o programa é longo demais para mostrar todos os passos)`
        : 'O rastro foi cortado: o programa é longo demais para mostrar todos os passos.';
    }
    return lista.map(normalizarPasso);
  }

  /** `{ codigo, mensagem, linha }` vira "erro E3007 na linha 4: mensagem". */
  function textoDoErro(erro) {
    if (typeof erro === 'string') return erro;
    if (!erro || typeof erro !== 'object') return String(erro);
    const mensagem = campo(erro, 'mensagem', 'message');
    if (mensagem === undefined) return JSON.stringify(erro);
    const codigo = campo(erro, 'codigo', 'código');
    const linha = campo(erro, 'linha');
    let s = codigo ? `erro ${codigo}` : 'erro';
    if (linha !== undefined && linha !== null) s += ` na linha ${linha}`;
    return `${s}: ${mensagem}`;
  }

  // -------------------------------------------------------------------------
  // Valores

  /** Classe de estilo de um valor simples pelo tipo dele. */
  function classeDoTipo(tipo) {
    const t = String(tipo || '')
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '');
    if (t === 'inteiro' || t === 'real') return 'numero';
    if (t === 'texto' || t === 'caractere') return 'texto';
    if (t === 'logico') return 'logico';
    if (t === 'nulo') return 'nulo';
    return 'simples';
  }

  function referenciaDe(valor, montao) {
    if (!valor || typeof valor !== 'object' || Array.isArray(valor)) return undefined;
    const chaves = Object.keys(valor).filter((k) => k !== 'tipo');
    if (chaves.length !== 1) return undefined;
    const k = chaves[0];
    if (!['ref', 'referencia', 'referência', '$ref', 'id', 'endereco', 'endereço'].includes(k)) return undefined;
    const alvo = String(valor[k]);
    return Object.prototype.hasOwnProperty.call(montao, alvo) ? alvo : undefined;
  }

  function criar(tag, classe, texto) {
    const e = document.createElement(tag);
    if (classe) e.className = classe;
    if (texto !== undefined) e.textContent = texto;
    return e;
  }

  /** Desenha um valor; referências viram um ponto de onde sai uma seta. */
  function desenharValor(valor, montao) {
    const alvo = referenciaDe(valor, montao);
    if (alvo !== undefined) {
      const r = criar('span', 'valor referencia');
      r.dataset.alvo = alvo;
      r.title = `referência para o objeto ${alvo}`;
      r.appendChild(criar('span', 'ponteiro'));
      return r;
    }
    if (valor === null || valor === undefined) return criar('span', 'valor nulo', 'nulo');
    if (typeof valor === 'boolean') return criar('span', 'valor logico', valor ? 'verdadeiro' : 'falso');
    if (typeof valor === 'number') return criar('span', 'valor numero', String(valor));
    if (typeof valor === 'string') return criar('span', 'valor texto', JSON.stringify(valor));
    if (Array.isArray(valor)) {
      const lista = criar('span', 'valor lista');
      valor.forEach((v) => {
        const c = criar('span', 'celula');
        c.appendChild(desenharValor(v, montao));
        lista.appendChild(c);
      });
      if (valor.length === 0) lista.appendChild(criar('span', 'vazio', 'vazio'));
      return lista;
    }
    // { "tipo": "inteiro", "texto": "3" }: valor simples já escrito como no código.
    if ('texto' in valor && Object.keys(valor).every((k) => k === 'texto' || k === 'tipo')) {
      const e = criar('span', `valor ${classeDoTipo(valor.tipo)}`, String(valor.texto));
      if (valor.tipo) e.title = String(valor.tipo);
      return e;
    }
    // { "tipo": "real", "valor": 2.5 }: valor com tipo explícito.
    if ('valor' in valor && Object.keys(valor).every((k) => k === 'valor' || k === 'tipo')) {
      const e = desenharValor(valor.valor, montao);
      if (valor.tipo) e.title = String(valor.tipo);
      return e;
    }
    const obj = criar('span', 'valor objeto');
    for (const k of Object.keys(valor)) {
      const par = criar('span', 'par');
      par.appendChild(criar('span', 'chave', k));
      par.appendChild(desenharValor(valor[k], montao));
      obj.appendChild(par);
    }
    return obj;
  }

  const chaveValor = (v) => {
    try {
      return JSON.stringify(v);
    } catch (_) {
      return String(v);
    }
  };

  // -------------------------------------------------------------------------
  // Pilha

  function desenharQuadro(nome, linha, variaveis, montao, classe, prefixo, anterior) {
    const quadro = criar('div', `quadro ${classe}`);
    const cab = criar('div', 'cabecalho');
    cab.appendChild(criar('span', 'nome-funcao', nome));
    if (linha !== undefined && linha !== null) cab.appendChild(criar('span', 'linha-quadro', `linha ${linha}`));
    quadro.appendChild(cab);
    if (variaveis.length === 0) {
      quadro.appendChild(criar('div', 'sem-variaveis', 'sem variáveis'));
      return quadro;
    }
    const tabela = criar('table', 'variaveis');
    for (const v of variaveis) {
      const tr = criar('tr');
      const chave = `${prefixo}:${v.nome}`;
      const atual = chaveValor(v.valor);
      if (anterior && anterior.has(chave) && anterior.get(chave) !== atual) tr.classList.add('mudou');
      if (anterior && !anterior.has(chave)) tr.classList.add('nova');
      const nome = criar('td', 'nome', v.nome);
      if (v.tipo) nome.title = String(v.tipo);
      tr.appendChild(nome);
      const td = criar('td', 'conteudo-valor');
      td.appendChild(desenharValor(v.valor, montao));
      tr.appendChild(td);
      tabela.appendChild(tr);
    }
    quadro.appendChild(tabela);
    return quadro;
  }

  /** Mapa "quadro:variável" -> valor, para destacar o que mudou. */
  function mapaDeValores(p) {
    const m = new Map();
    if (!p) return m;
    for (const v of p.globais) m.set(`g:${v.nome}`, chaveValor(v.valor));
    p.quadros.forEach((q, i) => {
      for (const v of q.variaveis) m.set(`${i}:${q.funcao}:${v.nome}`, chaveValor(v.valor));
    });
    for (const id of Object.keys(p.montao)) m.set(`m:${id}`, chaveValor(p.montao[id]));
    return m;
  }

  // -------------------------------------------------------------------------
  // Montão

  const CAMPOS_SEQUENCIA = ['elementos', 'itens', 'valores', 'vetor', 'lista'];
  const CAMPOS_REGISTRO = ['campos', 'atributos', 'propriedades'];
  const CAMPOS_PARES = ['pares', 'entradas', 'chaves'];

  function linhaDeCampo(nome, valor, montao) {
    const tr = criar('tr');
    tr.appendChild(criar('td', 'nome', nome));
    const td = criar('td', 'conteudo-valor');
    td.appendChild(valor instanceof Node ? valor : desenharValor(valor, montao));
    tr.appendChild(td);
    return tr;
  }

  function desenharObjeto(id, objeto, montao, anterior) {
    const caixa = criar('div', 'objeto');
    caixa.dataset.id = id;
    const chave = `m:${id}`;
    if (anterior && !anterior.has(chave)) caixa.classList.add('novo');
    else if (anterior && anterior.get(chave) !== chaveValor(objeto)) caixa.classList.add('mudou');

    const tipo = campo(objeto, 'tipo', 'classe') ?? 'objeto';
    const cab = criar('div', 'cabecalho');
    cab.appendChild(criar('span', 'tipo-objeto', String(tipo)));
    cab.appendChild(criar('span', 'id-objeto', `#${id}`));
    caixa.appendChild(cab);

    if (!objeto || typeof objeto !== 'object' || Array.isArray(objeto)) {
      const corpo = criar('div', 'corpo');
      corpo.appendChild(desenharValor(objeto, montao));
      caixa.appendChild(corpo);
      return caixa;
    }

    const tabela = criar('table', 'campos');
    for (const k of Object.keys(objeto)) {
      if (k === 'tipo' || k === 'id' || (k === 'classe' && (!('tipo' in objeto) || objeto.tipo === objeto.classe))) {
        continue;
      }
      const v = objeto[k];
      // a caixa de uma função mostra só o nome dela
      if (k === 'nome' && typeof v === 'string') {
        const corpo = criar('div', 'corpo');
        corpo.appendChild(criar('span', 'valor simples', v));
        caixa.appendChild(corpo);
        continue;
      }
      if (CAMPOS_SEQUENCIA.includes(k) && Array.isArray(v)) {
        const seq = criar('div', 'sequencia');
        v.forEach((item, i) => {
          const c = criar('div', 'celula-indexada');
          c.appendChild(criar('span', 'indice', String(i)));
          const cv = criar('div', 'celula-valor');
          cv.appendChild(desenharValor(item, montao));
          c.appendChild(cv);
          seq.appendChild(c);
        });
        if (v.length === 0) seq.appendChild(criar('span', 'vazio', 'vazio'));
        const tr = criar('tr');
        const td = criar('td', 'linha-sequencia');
        td.colSpan = 2;
        td.appendChild(seq);
        tr.appendChild(td);
        tabela.appendChild(tr);
      } else if (CAMPOS_REGISTRO.includes(k) && v && typeof v === 'object') {
        for (const item of listaDeVariaveis(v)) tabela.appendChild(linhaDeCampo(item.nome, item.valor, montao));
      } else if (CAMPOS_PARES.includes(k) && Array.isArray(v)) {
        for (const par of v) {
          const [ch, va] = Array.isArray(par) ? par : [campo(par, 'chave'), campo(par, 'valor')];
          const nome = criar('span');
          nome.appendChild(desenharValor(ch, montao));
          const tr = linhaDeCampo('', va, montao);
          tr.firstChild.appendChild(nome);
          tabela.appendChild(tr);
        }
      } else {
        tabela.appendChild(linhaDeCampo(k, v, montao));
      }
    }
    if (tabela.childNodes.length > 0) caixa.appendChild(tabela);
    return caixa;
  }

  // -------------------------------------------------------------------------
  // Setas

  function desenharSetas() {
    const svg = elementos.setas;
    while (svg.firstChild) svg.removeChild(svg.firstChild);
    const conteudo = elementos.conteudo;
    const base = conteudo.getBoundingClientRect();
    const largura = conteudo.scrollWidth;
    const altura = conteudo.scrollHeight;
    svg.setAttribute('width', String(largura));
    svg.setAttribute('height', String(altura));
    svg.setAttribute('viewBox', `0 0 ${largura} ${altura}`);

    const defs = document.createElementNS(SVG, 'defs');
    const marcador = document.createElementNS(SVG, 'marker');
    marcador.setAttribute('id', 'ponta');
    marcador.setAttribute('viewBox', '0 0 10 10');
    marcador.setAttribute('refX', '9');
    marcador.setAttribute('refY', '5');
    marcador.setAttribute('markerWidth', '7');
    marcador.setAttribute('markerHeight', '7');
    marcador.setAttribute('orient', 'auto-start-reverse');
    const ponta = document.createElementNS(SVG, 'path');
    ponta.setAttribute('d', 'M 0 0 L 10 5 L 0 10 z');
    ponta.setAttribute('class', 'ponta');
    marcador.appendChild(ponta);
    defs.appendChild(marcador);
    svg.appendChild(defs);

    const rolagemX = conteudo.scrollLeft;
    const rolagemY = conteudo.scrollTop;
    const caixas = new Map();
    for (const c of elementos.montao.querySelectorAll('.objeto')) caixas.set(c.dataset.id, c);

    let n = 0;
    for (const ref of conteudo.querySelectorAll('.referencia')) {
      const destino = caixas.get(ref.dataset.alvo);
      if (!destino) continue;
      ref.dataset.n = String(n++);
      const p = ref.querySelector('.ponteiro').getBoundingClientRect();
      const d = destino.getBoundingClientRect();
      const sx = p.left + p.width / 2 - base.left + rolagemX;
      const sy = p.top + p.height / 2 - base.top + rolagemY;
      const dentroDoDestino = destino.contains(ref);
      let ex;
      const ey = d.top - base.top + rolagemY + 14;
      if (dentroDoDestino || sx > d.right - base.left + rolagemX) ex = d.right - base.left + rolagemX;
      else ex = d.left - base.left + rolagemX;
      const ida = ex >= sx ? 1 : -1;
      const curva = Math.max(30, Math.abs(ex - sx) / 2);
      const caminho = document.createElementNS(SVG, 'path');
      caminho.setAttribute(
        'd',
        dentroDoDestino
          ? `M ${sx} ${sy} C ${ex + 40} ${sy}, ${ex + 40} ${ey}, ${ex} ${ey}`
          : `M ${sx} ${sy} C ${sx + ida * curva} ${sy}, ${ex - ida * curva} ${ey}, ${ex} ${ey}`,
      );
      caminho.setAttribute('class', 'seta');
      caminho.setAttribute('marker-end', 'url(#ponta)');
      caminho.dataset.n = ref.dataset.n;
      svg.appendChild(caminho);
    }
  }

  /** Ao passar o mouse numa referência, realça a seta e o objeto apontado. */
  function realcar(evento, ligado) {
    const ref = evento.target instanceof Element ? evento.target.closest('.referencia') : null;
    if (!ref) return;
    const caminho = elementos.setas.querySelector(`path[data-n="${CSS.escape(ref.dataset.n || '')}"]`);
    if (caminho) caminho.classList.toggle('realce', ligado);
    const caixa = elementos.montao.querySelector(`.objeto[data-id="${CSS.escape(ref.dataset.alvo || '')}"]`);
    if (caixa) caixa.classList.toggle('realce', ligado);
  }

  let setasPendentes = false;
  function agendarSetas() {
    if (setasPendentes) return;
    setasPendentes = true;
    requestAnimationFrame(() => {
      setasPendentes = false;
      desenharSetas();
    });
  }

  // -------------------------------------------------------------------------
  // Passo atual

  function limpar(no) {
    while (no.firstChild) no.removeChild(no.firstChild);
  }

  function mensagem(texto, classe = 'aviso') {
    limpar(elementos.pilha);
    limpar(elementos.montao);
    limpar(elementos.setas);
    elementos.saida.hidden = true;
    elementos.conteudo.classList.add('so-mensagem');
    const m = criar('div', `mensagem ${classe}`);
    for (const linha of String(texto).split('\n')) {
      m.appendChild(criar('div', '', linha || ' '));
    }
    elementos.pilha.appendChild(m);
  }

  function desenharPasso() {
    if (passos.length === 0) return;
    indice = Math.max(0, Math.min(indice, passos.length - 1));
    const p = passos[indice];
    const anterior = indice > 0 ? mapaDeValores(passos[indice - 1]) : null;

    limpar(elementos.pilha);
    limpar(elementos.montao);
    elementos.conteudo.classList.remove('so-mensagem');

    elementos.pilha.appendChild(criar('h2', '', 'Pilha'));
    if (p.globais.length > 0) {
      elementos.pilha.appendChild(
        desenharQuadro('global', undefined, p.globais, p.montao, 'global', 'g', anterior),
      );
    }
    p.quadros.forEach((q, i) => {
      const classe = i === p.quadros.length - 1 ? 'atual' : '';
      elementos.pilha.appendChild(
        desenharQuadro(q.funcao, q.linha, q.variaveis, p.montao, classe, `${i}:${q.funcao}`, anterior),
      );
    });
    if (p.globais.length === 0 && p.quadros.length === 0) {
      elementos.pilha.appendChild(criar('div', 'sem-variaveis', 'pilha vazia'));
    }

    elementos.montao.appendChild(criar('h2', '', 'Montão'));
    const ids = Object.keys(p.montao);
    if (ids.length === 0) elementos.montao.appendChild(criar('div', 'sem-variaveis', 'nenhum objeto'));
    for (const id of ids) elementos.montao.appendChild(desenharObjeto(id, p.montao[id], p.montao, anterior));

    const erro = p.erro ? textoDoErro(p.erro) : indice === passos.length - 1 ? erroGeral : '';
    if (erro) {
      const caixa = criar('div', 'mensagem erro');
      for (const linha of erro.split('\n')) caixa.appendChild(criar('div', '', linha || ' '));
      elementos.pilha.appendChild(caixa);
    }

    if (elementos.explicacao) {
      limpar(elementos.explicacao);
      if (p.explicacao) {
        elementos.explicacao.hidden = false;
        elementos.explicacao.appendChild(desenharExplicacao(p.explicacao));
      } else {
        elementos.explicacao.hidden = true;
      }
    }

    if (p.saida !== undefined && p.saida !== '') {
      elementos.saida.hidden = false;
      limpar(elementos.saida);
      elementos.saida.appendChild(criar('h2', '', 'Saída'));
      elementos.saida.appendChild(criar('pre', '', p.saida));
    } else {
      elementos.saida.hidden = true;
    }

    elementos.linhaDoTempo.max = String(passos.length - 1);
    elementos.linhaDoTempo.value = String(indice);
    const linha = p.linha !== undefined && p.linha !== null ? ` · linha ${p.linha}` : '';
    const evento = p.evento ? ` · ${p.evento}` : '';
    elementos.rotuloPasso.textContent = `Passo ${p.numero} de ${passos.length}${linha}${evento}`;
    elementos.inicio.disabled = elementos.anterior.disabled = indice === 0;
    elementos.fim.disabled = elementos.proximo.disabled = indice === passos.length - 1;

    vscode.setState({ arquivo, indice });
    vscode.postMessage({ tipo: 'passo', linha: Number(p.linha) || 0, arquivo: p.arquivo });
    agendarSetas();
  }

  /** A explicação do passo, com os trechos entre crases em fonte de código. */
  function desenharExplicacao(texto) {
    const e = criar('span', 'texto-explicacao');
    String(texto)
      .split('`')
      .forEach((parte, i) => {
        if (parte === '') return;
        e.appendChild(i % 2 === 1 ? criar('code', '', parte) : document.createTextNode(parte));
      });
    return e;
  }

  function irPara(i) {
    indice = i;
    desenharPasso();
  }

  function pararDeTocar() {
    if (tocando) clearInterval(tocando);
    tocando = null;
    elementos.tocar.textContent = '▶';
    elementos.tocar.setAttribute('aria-label', 'Tocar');
  }

  function alternarTocar() {
    if (tocando) {
      pararDeTocar();
      return;
    }
    if (indice >= passos.length - 1) irPara(0);
    elementos.tocar.textContent = '⏸';
    elementos.tocar.setAttribute('aria-label', 'Pausar');
    tocando = setInterval(() => {
      if (indice >= passos.length - 1) pararDeTocar();
      else irPara(indice + 1);
    }, 700);
  }

  // -------------------------------------------------------------------------
  // Eventos

  elementos.atualizar.addEventListener('click', () => vscode.postMessage({ tipo: 'atualizar' }));
  elementos.inicio.addEventListener('click', () => irPara(0));
  elementos.anterior.addEventListener('click', () => irPara(indice - 1));
  elementos.proximo.addEventListener('click', () => irPara(indice + 1));
  elementos.fim.addEventListener('click', () => irPara(passos.length - 1));
  elementos.tocar.addEventListener('click', alternarTocar);
  elementos.linhaDoTempo.addEventListener('input', () => {
    pararDeTocar();
    irPara(Number(elementos.linhaDoTempo.value));
  });
  elementos.conteudo.addEventListener('scroll', agendarSetas);
  elementos.conteudo.addEventListener('mouseover', (e) => realcar(e, true));
  elementos.conteudo.addEventListener('mouseout', (e) => realcar(e, false));
  window.addEventListener('resize', agendarSetas);

  document.addEventListener('keydown', (e) => {
    if (passos.length === 0 || e.target === elementos.linhaDoTempo) return;
    if (e.key === 'ArrowLeft') irPara(indice - 1);
    else if (e.key === 'ArrowRight') irPara(indice + 1);
    else if (e.key === 'Home') irPara(0);
    else if (e.key === 'End') irPara(passos.length - 1);
    else if (e.key === ' ' && e.target.tagName !== 'BUTTON') alternarTocar();
    else return;
    e.preventDefault();
  });

  window.addEventListener('message', (evento) => {
    const m = evento.data;
    if (!m || typeof m !== 'object') return;
    if (m.tipo === 'carregando') {
      elementos.titulo.textContent = `Memória: ${m.arquivo}`;
      elementos.situacao.textContent = 'rastreando...';
      elementos.atualizar.disabled = true;
      return;
    }
    if (m.tipo !== 'dados') return;
    pararDeTocar();
    if (elementos.explicacao) elementos.explicacao.hidden = true;
    elementos.atualizar.disabled = false;
    elementos.situacao.textContent = m.aviso ? 'o programa terminou com erro' : '';
    elementos.situacao.title = m.aviso || '';
    const mesmoArquivo = m.arquivo === arquivo;
    arquivo = m.arquivo || arquivo;
    elementos.titulo.textContent = `Memória: ${arquivo}`;
    if (m.erro) {
      passos = [];
      elementos.controles.hidden = true;
      mensagem(m.erro, 'erro');
      vscode.postMessage({ tipo: 'passo', linha: 0 });
      return;
    }
    passos = normalizar(m.rastro);
    if (m.aviso && !erroGeral) erroGeral = m.aviso;
    if (passos.length === 0) {
      elementos.controles.hidden = true;
      mensagem(erroGeral || 'O rastreamento não trouxe nenhum passo.');
      return;
    }
    elementos.controles.hidden = false;
    // Rodar de novo o mesmo arquivo mantém o passo; o estado salvo vale só
    // para a primeira carga depois de o painel ser recriado.
    let inicial = 0;
    if (mesmoArquivo) inicial = Number.isInteger(estadoSalvo.indice) ? estadoSalvo.indice : indice;
    estadoSalvo.indice = undefined;
    indice = Math.min(inicial, passos.length - 1);
    desenharPasso();
  });

  mensagem('Rode "Gandr: Mostrar memória" com um arquivo .gandr aberto.');
})();
