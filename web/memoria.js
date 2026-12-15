// Painel de memória e linha do tempo do editor web.
//
// Lê o rastro do gandr.wasm (o formato está em CONTEXTO.md e em
// crates/gandr_cli/src/rastreio.rs) e desenha, para o passo escolhido, os
// quadros da pilha com as variáveis, as globais e o montão com as caixas
// (vetores como fila de células, dicionários, objetos com campos), com setas
// das referências até as caixas. O que mudou desde o passo anterior fica
// destacado. As estruturas marcadas com @visualizar (passo.desenhos) aparecem
// desenhadas antes do montão (ver desenhos.js). Adaptado do painel de
// memória da extensão do VS Code.

(function (raiz) {
  'use strict';

  const SVG = 'http://www.w3.org/2000/svg';

  function criar(tag, classe, texto) {
    const e = document.createElement(tag);
    if (classe) e.className = classe;
    if (texto !== undefined) e.textContent = texto;
    return e;
  }

  function limpar(no) {
    while (no.firstChild) no.removeChild(no.firstChild);
  }

  const ehRef = (v) => v && typeof v === 'object' && v.ref !== undefined && v.ref !== null;
  const chave = (v) => (ehRef(v) ? `#${v.ref}` : v ? `${v.tipo}:${v.texto}` : 'nada');
  const CLASSE_TIPO = {
    inteiro: 'numero', real: 'numero', texto: 'texto', caractere: 'texto',
    'lógico': 'logico', nulo: 'nulo',
  };

  /**
   * Monta o painel. `el` traz os elementos da página; `aoMudar(passo, indice)`
   * é chamado a cada passo mostrado (o editor destaca a linha).
   */
  function criarPainel(el, aoMudar) {
    let passos = [];
    let indice = 0;
    let rastro = null;

    // ----- valores -------------------------------------------------------------------------

    function desenharValor(v, montao, mudou) {
      if (ehRef(v)) {
        const id = String(v.ref);
        const r = criar('span', 'valor referencia');
        r.dataset.alvo = id;
        const caixa = montao[id];
        const tipo = caixa ? caixa.tipo : 'objeto';
        r.title = `referência para ${tipo} #${id}`;
        r.setAttribute('aria-label', `referência para ${tipo} número ${id}`);
        r.appendChild(criar('span', 'ponteiro'));
        if (mudou) r.classList.add('mudou');
        return r;
      }
      if (!v || typeof v !== 'object') return criar('span', 'valor nulo', 'nulo');
      const s = criar('span', `valor ${CLASSE_TIPO[v.tipo] || 'outro'}`, v.texto ?? '');
      if (v.tipo) s.title = v.tipo;
      if (mudou) s.classList.add('mudou');
      return s;
    }

    // ----- pilha ---------------------------------------------------------------------------

    function quadro(titulo, linha, variaveis, montao, classe, prefixo, anterior) {
      const q = criar('section', `quadro ${classe}`);
      const cab = criar('header', 'cabecalho');
      cab.appendChild(criar('span', 'nome-funcao', titulo));
      if (linha) cab.appendChild(criar('span', 'linha-quadro', `linha ${linha}`));
      q.appendChild(cab);
      if (!variaveis.length) {
        q.appendChild(criar('div', 'sem-variaveis', 'sem variáveis'));
        return q;
      }
      const tabela = criar('table', 'variaveis');
      for (const v of variaveis) {
        const tr = criar('tr');
        const k = `${prefixo}:${v.nome}`;
        const atual = chave(v.valor);
        let mudou = false;
        if (anterior) {
          if (!anterior.has(k)) tr.classList.add('nova');
          else if (anterior.get(k) !== atual) mudou = true;
        }
        if (mudou) tr.classList.add('mudou');
        tr.appendChild(criar('th', 'nome', v.nome));
        const td = criar('td', 'conteudo-valor');
        td.appendChild(desenharValor(v.valor, montao, false));
        tr.appendChild(td);
        tabela.appendChild(tr);
      }
      q.appendChild(tabela);
      return q;
    }

    /** Mapa "lugar:variável" -> valor resumido, para comparar passos. */
    function mapaDoPasso(p) {
      const m = new Map();
      if (!p) return m;
      for (const v of p.globais || []) m.set(`g:${v.nome}`, chave(v.valor));
      (p.quadros || []).forEach((q, i) => {
        for (const v of q.variaveis || []) m.set(`${i}:${q.funcao}:${v.nome}`, chave(v.valor));
      });
      return m;
    }

    // ----- montão --------------------------------------------------------------------------

    function celulas(itens, antes, montao, rotular) {
      const fila = criar('div', 'fila');
      itens.forEach((item, i) => {
        const c = criar('div', 'celula');
        const mudou = antes && (i >= antes.length || chave(antes[i]) !== chave(item));
        if (mudou) c.classList.add('mudou');
        const cv = criar('div', 'celula-valor');
        cv.appendChild(desenharValor(item, montao, false));
        c.appendChild(cv);
        if (rotular) c.appendChild(criar('div', 'indice', String(i)));
        fila.appendChild(c);
      });
      if (!itens.length) fila.appendChild(criar('span', 'sem-variaveis', 'vazio'));
      return fila;
    }

    function caixa(id, obj, montao, montaoAntes, temAntes) {
      const c = criar('section', 'caixa');
      c.dataset.id = id;
      const antes = montaoAntes ? montaoAntes[id] : undefined;
      if (temAntes && !antes) c.classList.add('nova');
      const cab = criar('header', 'cabecalho');
      cab.appendChild(criar('span', 'tipo-caixa', obj.tipo || 'objeto'));
      cab.appendChild(criar('span', 'id-caixa', `#${id}`));
      c.appendChild(cab);
      const corpo = criar('div', 'corpo');
      if (Array.isArray(obj.itens)) {
        const rotular = obj.tipo === 'vetor' || obj.tipo === 'tupla';
        corpo.appendChild(celulas(obj.itens, antes && antes.itens, montao, rotular));
      } else if (Array.isArray(obj.entradas)) {
        const t = criar('table', 'entradas');
        const mapaAntes = new Map((antes && antes.entradas ? antes.entradas : []).map(([k, v]) => [chave(k), chave(v)]));
        for (const [k, v] of obj.entradas) {
          const tr = criar('tr');
          if (antes && mapaAntes.get(chave(k)) !== chave(v)) tr.classList.add('mudou');
          const th = criar('th');
          th.appendChild(desenharValor(k, montao, false));
          tr.appendChild(th);
          const td = criar('td');
          td.appendChild(desenharValor(v, montao, false));
          tr.appendChild(td);
          t.appendChild(tr);
        }
        if (!obj.entradas.length) corpo.appendChild(criar('span', 'sem-variaveis', 'vazio'));
        else corpo.appendChild(t);
      } else if (obj.campos && typeof obj.campos === 'object') {
        const t = criar('table', 'campos');
        const nomes = Object.keys(obj.campos);
        for (const n of nomes) {
          const tr = criar('tr');
          const v = obj.campos[n];
          if (antes && antes.campos && chave(antes.campos[n]) !== chave(v)) tr.classList.add('mudou');
          tr.appendChild(criar('th', 'nome', n));
          const td = criar('td');
          td.appendChild(desenharValor(v, montao, false));
          tr.appendChild(td);
          t.appendChild(tr);
        }
        if (!nomes.length) corpo.appendChild(criar('span', 'sem-variaveis', 'sem campos'));
        else corpo.appendChild(t);
      } else if (obj.nome) {
        corpo.appendChild(criar('span', 'valor outro', `${obj.nome}(...)`));
      }
      c.appendChild(corpo);
      if (antes && JSON.stringify(antes) !== JSON.stringify(obj)) c.classList.add('mudou');
      return c;
    }

    // ----- setas ---------------------------------------------------------------------------

    function desenharSetas() {
      const svg = el.setas;
      limpar(svg);
      const area = el.desenho;
      const base = area.getBoundingClientRect();
      const w = area.scrollWidth;
      const h = area.scrollHeight;
      svg.setAttribute('width', String(w));
      svg.setAttribute('height', String(h));
      svg.setAttribute('viewBox', `0 0 ${w} ${h}`);

      const defs = document.createElementNS(SVG, 'defs');
      const marcador = document.createElementNS(SVG, 'marker');
      marcador.setAttribute('id', 'pontaSeta');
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

      const caixas = new Map();
      for (const c of el.montao.querySelectorAll('.caixa')) caixas.set(c.dataset.id, c);
      let n = 0;
      for (const ref of area.querySelectorAll('.referencia')) {
        const destino = caixas.get(ref.dataset.alvo);
        if (!destino) continue;
        ref.dataset.n = String(n);
        const p = ref.querySelector('.ponteiro').getBoundingClientRect();
        const d = destino.getBoundingClientRect();
        const sx = p.left + p.width / 2 - base.left;
        const sy = p.top + p.height / 2 - base.top;
        const dentro = destino.contains(ref);
        const ey = d.top - base.top + 15;
        let ex = d.left - base.left;
        if (dentro || sx > d.right - base.left) ex = d.right - base.left;
        const ida = ex >= sx ? 1 : -1;
        const curva = Math.max(28, Math.abs(ex - sx) / 2);
        const caminho = document.createElementNS(SVG, 'path');
        caminho.setAttribute(
          'd',
          dentro || (ex === d.right - base.left && sx > ex)
            ? `M ${sx} ${sy} C ${Math.max(sx, ex) + 36} ${sy}, ${Math.max(sx, ex) + 36} ${ey}, ${ex} ${ey}`
            : `M ${sx} ${sy} C ${sx + ida * curva} ${sy}, ${ex - ida * curva} ${ey}, ${ex} ${ey}`,
        );
        caminho.setAttribute('class', ref.closest('.mudou') ? 'seta mudou' : 'seta');
        caminho.setAttribute('marker-end', 'url(#pontaSeta)');
        caminho.dataset.n = String(n);
        svg.appendChild(caminho);
        n++;
      }
    }

    let setasPendentes = false;
    function agendarSetas() {
      if (setasPendentes) return;
      setasPendentes = true;
      requestAnimationFrame(() => {
        setasPendentes = false;
        if (passos.length && !el.desenho.closest('[hidden]')) desenharSetas();
      });
    }

    function realcar(evento, ligado) {
      const ref = evento.target instanceof Element ? evento.target.closest('.referencia') : null;
      if (!ref) return;
      const caminho = el.setas.querySelector(`path[data-n="${CSS.escape(ref.dataset.n || '')}"]`);
      if (caminho) caminho.classList.toggle('realce', ligado);
      const c = el.montao.querySelector(`.caixa[data-id="${CSS.escape(ref.dataset.alvo || '')}"]`);
      if (c) c.classList.toggle('realce', ligado);
    }

    // ----- estruturas desenhadas (@visualizar) ---------------------------------------------

    /**
     * As estruturas marcadas com @visualizar do passo, desenhadas pelo Gandr
     * (desenhos.js monta o SVG da cena). A que mudou desde o passo anterior
     * fica destacada.
     */
    function desenharEstruturas(p, ant) {
      const desenhos = Array.isArray(p.desenhos) ? p.desenhos : [];
      if (!desenhos.length || typeof GandrDesenhos === 'undefined') return;
      const antes = new Map((ant && Array.isArray(ant.desenhos) ? ant.desenhos : []).map((d) => [d.id, d.texto]));
      el.montao.appendChild(criar('h3', '', 'Estruturas'));
      for (const d of desenhos) {
        const fig = criar('figure', 'estrutura');
        if (ant && antes.get(d.id) !== d.texto) fig.classList.add(antes.has(d.id) ? 'mudou' : 'nova');
        fig.appendChild(criar('figcaption', 'cabecalho', d.titulo || d.forma || 'estrutura'));
        const imagem = criar('div', 'estrutura-imagem');
        imagem.innerHTML = GandrDesenhos.cenaParaSvg(d.cena || {}, `${d.titulo}: ${d.texto || ''}`);
        fig.appendChild(imagem);
        const texto = criar('pre', 'estrutura-texto', d.texto || '');
        texto.hidden = true;
        fig.appendChild(texto);
        fig.title = 'Clique para ver em texto';
        fig.addEventListener('click', () => {
          texto.hidden = !texto.hidden;
          imagem.hidden = !texto.hidden;
        });
        el.montao.appendChild(fig);
      }
    }

    // ----- passo atual ---------------------------------------------------------------------

    function desenhar() {
      if (!passos.length) return;
      indice = Math.max(0, Math.min(indice, passos.length - 1));
      const p = passos[indice];
      const ant = indice > 0 ? passos[indice - 1] : null;
      const mapaAntes = ant ? mapaDoPasso(ant) : null;
      const montao = p.montao || {};

      limpar(el.pilha);
      limpar(el.montao);
      el.pilha.appendChild(criar('h3', '', 'Pilha'));
      if ((p.globais || []).length) {
        el.pilha.appendChild(quadro('globais', null, p.globais, montao, 'global', 'g', mapaAntes));
      }
      (p.quadros || []).forEach((q, i, todos) => {
        const classe = i === todos.length - 1 ? 'atual' : '';
        const titulo = i === 0 ? q.funcao : `${q.funcao}()`;
        el.pilha.appendChild(quadro(titulo, q.linha, q.variaveis || [], montao, classe, `${i}:${q.funcao}`, mapaAntes));
      });

      desenharEstruturas(p, ant);
      el.montao.appendChild(criar('h3', '', 'Montão'));
      const ids = Object.keys(montao).sort((a, b) => Number(a) - Number(b));
      if (!ids.length) el.montao.appendChild(criar('div', 'sem-variaveis', 'nenhum objeto ainda'));
      for (const id of ids) el.montao.appendChild(caixa(id, montao[id], montao, ant ? ant.montao || {} : null, !!ant));

      el.explicacao.textContent = p.explicacao || '';
      el.saida.textContent = p.saida || '';
      el.barra.max = String(passos.length - 1);
      el.barra.value = String(indice);
      const linha = p.linha ? `, linha ${p.linha}` : '';
      const total = rastro && rastro.truncado ? `${passos.length - 1}+` : String(passos.length);
      el.rotulo.textContent = p.fim ? `Fim (passo ${indice + 1} de ${total})` : `Passo ${indice + 1} de ${total}${linha}`;
      el.barra.setAttribute('aria-valuetext', el.rotulo.textContent);
      el.inicio.disabled = el.voltar.disabled = indice === 0;
      el.fim.disabled = el.avancar.disabled = indice === passos.length - 1;
      agendarSetas();
      if (aoMudar) aoMudar(p, indice);
    }

    function irPara(i) {
      if (!passos.length) return;
      indice = Math.max(0, Math.min(i, passos.length - 1));
      desenhar();
    }

    /** Passo final sintético: a memória do último passo com a saída completa. */
    function passoFinal(r) {
      const ultimo = r.passos[r.passos.length - 1];
      const escrito = (r.saida || '').slice((ultimo.saida || '').length).replace(/\n$/, '');
      const fatos = [];
      if (escrito) {
        const curto = escrito.length > 60 ? escrito.slice(0, 60) + '…' : escrito;
        fatos.push(`escreveu "${curto.replace(/\n/g, '⏎')}"`);
      }
      if (r.erro) fatos.push(`o programa parou com o erro ${r.erro.codigo}: ${r.erro.mensagem}`);
      else if (r.truncado) fatos.push('a gravação parou aqui (passos demais), mas o programa continuou até o fim');
      else fatos.push('o programa terminou');
      return {
        ...ultimo,
        fim: true,
        linha: r.erro && r.erro.linha ? r.erro.linha : ultimo.linha,
        saida: r.saida || '',
        explicacao: `linha ${ultimo.linha}: ${fatos.join('; ')}`,
      };
    }

    function carregar(r) {
      rastro = r;
      passos = Array.isArray(r.passos) ? r.passos.slice() : [];
      if (passos.length) passos.push(passoFinal(r));
      indice = 0;
      el.vazio.hidden = passos.length > 0;
      el.conteudo.hidden = passos.length === 0;
      if (r.truncado) {
        el.aviso.hidden = false;
        el.aviso.textContent = `Só os primeiros ${r.passos.length} passos foram gravados. Para ver mais, diminua o programa ou a entrada.`;
      } else el.aviso.hidden = true;
      if (passos.length) desenhar();
    }

    function limparTudo() {
      passos = [];
      rastro = null;
      el.vazio.hidden = false;
      el.conteudo.hidden = true;
      if (aoMudar) aoMudar(null, -1);
    }

    el.inicio.addEventListener('click', () => irPara(0));
    el.voltar.addEventListener('click', () => irPara(indice - 1));
    el.avancar.addEventListener('click', () => irPara(indice + 1));
    el.fim.addEventListener('click', () => irPara(passos.length - 1));
    el.barra.addEventListener('input', () => irPara(Number(el.barra.value)));
    el.desenho.addEventListener('mouseover', (e) => realcar(e, true));
    el.desenho.addEventListener('mouseout', (e) => realcar(e, false));
    window.addEventListener('resize', agendarSetas);
    if (typeof ResizeObserver !== 'undefined') new ResizeObserver(agendarSetas).observe(el.desenho);

    return {
      carregar,
      limpar: limparTudo,
      irPara,
      avancar: () => irPara(indice + 1),
      voltar: () => irPara(indice - 1),
      primeiro: () => irPara(0),
      ultimo: () => irPara(passos.length - 1),
      ativo: () => passos.length > 0,
      redesenharSetas: agendarSetas,
    };
  }

  raiz.GandrMemoria = { criarPainel };
})(typeof self !== 'undefined' ? self : this);
