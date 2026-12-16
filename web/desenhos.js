// Desenhos das estruturas no editor web.
//
// Duas coisas, usadas pela saída (app.js) e pelo painel Memória (memoria.js):
//
// - Figuras na saída. Uma figura é um pedaço da saída que também existe como
//   imagem: o desenho de `desenhar(valor)` e o `mostrar()` dos módulos
//   `gráfico` (tartaruga, tela, gráficos de dados) e `imagens`. Ela chega de
//   dois jeitos, os dois com o mesmo formato genérico:
//     executar / executarProjeto:  r.figuras = [{inicio, fim, formato, conteudo}]
//                                  (inicio e fim em unidades UTF-16 de r.saida:
//                                  o trecho da saída que a figura substitui)
//     executarInterativo:          r.trechos traz {tipo: 'figura', texto,
//                                  formato, conteudo} no meio da transcrição
//   `formato` diz como ler `conteudo`; só 'svg' (um documento SVG) é
//   desenhado, e um formato desconhecido mostra o texto (com as quebras de linha). O texto da figura
//   continua na saída (copiar e leitores de tela). O SVG é gerado pelo Gandr,
//   mas leva textos e imagens do programa do aluno, e links de compartilhar
//   carregam programas de outras pessoas: por isso ele não vai direto para o
//   innerHTML, passa por DOMParser e só ficam os elementos e atributos de
//   desenho da lista abaixo (sem scripts, sem eventos, sem links externos;
//   imagens só como data:image/png;base64).
//
// - Desenhos do rastro. Cada passo do rastro pode trazer `desenhos`: as
//   estruturas marcadas com @visualizar, já dispostas em pixels
//   ({id, titulo, forma, texto, cena: {largura, altura, pecas, legenda}}).
//   `cenaParaSvg` monta o SVG com classes do tema, para o painel seguir o
//   tema claro ou escuro.

(function (raiz) {
  'use strict';

  function xml(s) {
    return String(s ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  const n = (x) => String(Math.round(Number(x) * 10) / 10);
  const cor = (c) => (typeof c === 'string' && /^#[0-9a-fA-F]{3,8}$/.test(c) ? c : null);

  /**
   * O caminho da moldura de uma estrutura: "cima" é o copo da pilha (aberto em
   * cima, fundo arredondado), "lados" são as linhas de cima e de baixo da
   * fila; outro valor dá um retângulo arredondado.
   */
  function caminhoMoldura(x, y, l, a, abertura) {
    const r = Math.min(12, l / 2, a / 2);
    if (abertura === 'cima') {
      return `M${n(x)},${n(y)} L${n(x)},${n(y + a - r)} A${n(r)},${n(r)} 0 0 0 ${n(x + r)},${n(y + a)} L${n(x + l - r)},${n(y + a)} A${n(r)},${n(r)} 0 0 0 ${n(x + l)},${n(y + a - r)} L${n(x + l)},${n(y)}`;
    }
    if (abertura === 'lados') return `M${n(x)},${n(y)} L${n(x + l)},${n(y)} M${n(x)},${n(y + a)} L${n(x + l)},${n(y + a)}`;
    return `M${n(x + r)},${n(y)} L${n(x + l - r)},${n(y)} A${n(r)},${n(r)} 0 0 1 ${n(x + l)},${n(y + r)} L${n(x + l)},${n(y + a - r)} A${n(r)},${n(r)} 0 0 1 ${n(x + l - r)},${n(y + a)} L${n(x + r)},${n(y + a)} A${n(r)},${n(r)} 0 0 1 ${n(x)},${n(y + a - r)} L${n(x)},${n(y + r)} A${n(r)},${n(r)} 0 0 1 ${n(x + r)},${n(y)} Z`;
  }

  /** A classe da caixa de um valor pelo papel (valor, ativo, livre) e o destaque. */
  function classeDaCaixa(papel, destaque) {
    if (destaque) return papel === 'livre' ? 'd-destaque d-livre' : 'd-destaque';
    if (papel === 'ativo') return 'd-ativo';
    if (papel === 'livre') return 'd-livre';
    return 'd-caixa';
  }

  /** A cena de um desenho do rastro em SVG (texto), com classes do tema. */
  function cenaParaSvg(cena, titulo) {
    const w = n(cena.largura || 0);
    const h = n(cena.altura || 0);
    const partes = [
      `<svg xmlns="http://www.w3.org/2000/svg" class="desenho-svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" aria-label="${xml(titulo || 'desenho')}">`,
      '<defs><marker id="dPonta" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 Z" class="d-ponta"/></marker></defs>',
    ];
    for (const p of cena.pecas || []) {
      const destaque = cor(p.destaque);
      if (p.tipo === 'moldura') {
        partes.push(`<path d="${caminhoMoldura(+p.x, +p.y, +p.largura, +p.altura, p.abertura)}" class="d-moldura" stroke-linecap="round"/>`);
      } else if (p.tipo === 'caixa') {
        if (p.papel === 'etiqueta') {
          partes.push(`<rect x="${n(p.x)}" y="${n(p.y)}" width="${n(p.largura)}" height="${n(p.altura)}" rx="4" class="d-etiqueta"/>`);
          partes.push(`<text x="${n(p.x + p.largura / 2)}" y="${n(p.y + p.altura / 2 + 4)}" text-anchor="middle" class="d-texto d-pequeno">${xml(p.texto)}</text>`);
        } else if (p.papel === 'ponteiro') {
          partes.push(`<rect x="${n(p.x)}" y="${n(p.y)}" width="${n(p.largura)}" height="${n(p.altura)}" rx="7" class="d-caixa"/>`);
          partes.push(`<circle cx="${n(p.x + p.largura / 2)}" cy="${n(p.y + p.altura / 2)}" r="3" class="d-ponto"/>`);
        } else {
          const fundo = destaque ? ` style="fill:${destaque}"` : '';
          partes.push(`<rect x="${n(p.x)}" y="${n(p.y)}" width="${n(p.largura)}" height="${n(p.altura)}" rx="7" class="${classeDaCaixa(p.papel, destaque)}"${fundo}/>`);
          if (p.texto) partes.push(`<text x="${n(p.x + p.largura / 2)}" y="${n(p.y + p.altura / 2 + 4.5)}" text-anchor="middle" class="d-texto d-valor${destaque ? ' d-sobre-destaque' : ''}">${xml(p.texto)}</text>`);
        }
      } else if (p.tipo === 'circulo') {
        let classe = 'd-caixa';
        let estilo = '';
        if (p.cor === 'vermelho') classe = 'd-no-vermelho';
        else if (p.cor === 'preto') classe = 'd-no-preto';
        if (destaque) {
          classe = p.cor ? `${classe} d-com-destaque` : 'd-destaque';
          estilo = p.cor ? ` style="stroke:${destaque};stroke-width:3.5"` : ` style="fill:${destaque}"`;
        }
        partes.push(`<circle cx="${n(p.cx)}" cy="${n(p.cy)}" r="${n(p.r)}" class="${classe}"${estilo}/>`);
        const tinta = p.cor ? ' d-claro' : destaque ? ' d-sobre-destaque' : '';
        partes.push(`<text x="${n(p.cx)}" y="${n(p.cy + 4.5)}" text-anchor="middle" class="d-texto d-valor${tinta}">${xml(p.texto)}</text>`);
      } else if (p.tipo === 'linha') {
        const d = (p.pontos || []).map(([x, y], i) => `${i ? 'L' : 'M'}${n(x)},${n(y)}`).join(' ');
        const estilo = destaque ? ` style="stroke:${destaque};stroke-width:3"` : '';
        partes.push(`<path d="${d}" class="d-linha" stroke-linecap="round" stroke-linejoin="round"${estilo}${p.seta ? ' marker-end="url(#dPonta)"' : ''}${p.setaInicio ? ' marker-start="url(#dPonta)"' : ''}/>`);
      } else if (p.tipo === 'texto') {
        const ancora = ['start', 'middle', 'end'].includes(p.ancora) ? p.ancora : 'start';
        const classe = p.ativo ? ' d-rotulo' : p.pequeno ? ' d-pequeno' : '';
        partes.push(`<text x="${n(p.x)}" y="${n(p.y)}" text-anchor="${ancora}" class="d-texto${classe}">${xml(p.texto)}</text>`);
      }
    }
    partes.push('</svg>');
    return partes.join('');
  }

  // ----- limpeza do SVG das figuras -----

  const ELEMENTOS = new Set(['svg', 'g', 'defs', 'marker', 'line', 'rect', 'circle', 'ellipse', 'polygon', 'polyline', 'path', 'text', 'tspan', 'title', 'image']);
  const ATRIBUTOS = new Set([
    'width', 'height', 'viewBox', 'x', 'y', 'x1', 'y1', 'x2', 'y2', 'cx', 'cy', 'r', 'rx', 'ry', 'points', 'd',
    'fill', 'stroke', 'stroke-width', 'stroke-linecap', 'stroke-linejoin', 'stroke-dasharray', 'fill-opacity',
    'stroke-opacity', 'opacity', 'font-size', 'font-family', 'font-weight', 'text-anchor', 'dominant-baseline',
    'transform', 'preserveAspectRatio', 'id', 'refX', 'refY', 'markerWidth', 'markerHeight', 'markerUnits', 'orient',
  ]);
  const TRANSFORMACAO = /^(\s*(rotate|translate|scale)\(\s*-?[\d.]+(\s*[ ,]\s*-?[\d.]+)*\s*\)\s*)+$/;
  const ESTILO = /^\s*image-rendering\s*:\s*(pixelated|crisp-edges|auto)\s*;?\s*$/;
  const PNG = /^data:image\/png;base64,[A-Za-z0-9+/=]+$/;
  const PONTA = /^url\(#[A-Za-z][\w-]*\)$/;
  // Só as classes dos desenhos, que o tema pinta (claro ou escuro).
  const CLASSES = /^\s*(desenho-svg|d-[a-z-]+)(\s+(desenho-svg|d-[a-z-]+))*\s*$/;
  const SVG_NS = 'http://www.w3.org/2000/svg';

  /** Limpa um elemento (e os filhos) pela lista; devolve falso se ele deve sair. */
  function limpar(el) {
    const nome = el.localName;
    if (el.namespaceURI !== SVG_NS || !ELEMENTOS.has(nome)) return false;
    for (const a of [...el.attributes]) {
      const an = a.name;
      const v = a.value;
      let ok = ATRIBUTOS.has(an) && !/url\s*\(|javascript:|expression/i.test(v);
      if (an === 'transform') ok = TRANSFORMACAO.test(v);
      else if (an === 'style') ok = ESTILO.test(v);
      else if (an === 'class') ok = CLASSES.test(v);
      else if (an === 'marker-end' || an === 'marker-start') ok = PONTA.test(v);
      else if (an === 'href' || an === 'xlink:href') ok = nome === 'image' && PNG.test(v);
      else if (an === 'xmlns' || an === 'xmlns:xlink') ok = true;
      if (!ok) el.removeAttribute(an);
    }
    for (const filho of [...el.childNodes]) {
      if (filho.nodeType === 3) continue; // texto
      if (filho.nodeType !== 1 || !limpar(filho)) filho.remove();
    }
    return true;
  }

  /** O SVG como elemento seguro para pôr na página, ou null se for inválido. */
  function svgSeguro(texto, documento) {
    const doc = documento || raiz.document;
    if (!doc || typeof raiz.DOMParser === 'undefined') return null;
    const lido = new raiz.DOMParser().parseFromString(texto, 'image/svg+xml');
    const svg = lido.documentElement;
    if (!svg || svg.localName !== 'svg' || lido.getElementsByTagName('parsererror').length) return null;
    if (!limpar(svg)) return null;
    return doc.importNode(svg, true);
  }

  /**
   * Divide a saída em pedaços de texto e figuras (as figuras de
   * executar/executarProjeto). Figuras fora de ordem ou sobrepostas viram texto.
   */
  function pedacosDaSaida(saida, figuras) {
    const texto = String(saida || '');
    const pedacos = [];
    let pos = 0;
    const ordenadas = (figuras || []).slice().sort((a, b) => a.inicio - b.inicio);
    for (const f of ordenadas) {
      if (!(f.inicio >= pos && f.fim >= f.inicio && f.fim <= texto.length)) continue;
      if (f.inicio > pos) pedacos.push({ tipo: 'saida', texto: texto.slice(pos, f.inicio) });
      pedacos.push({ tipo: 'figura', texto: texto.slice(f.inicio, f.fim), formato: f.formato, conteudo: f.conteudo });
      pos = f.fim;
    }
    if (pos < texto.length) pedacos.push({ tipo: 'saida', texto: texto.slice(pos) });
    return pedacos;
  }

  /**
   * O elemento de uma figura da saída. Com formato conhecido, a imagem; o
   * texto fica junto, escondido, para copiar e para leitores de tela.
   */
  function elementoDaFigura(doc, f) {
    const svg = f.formato === 'svg' && /^\s*<svg[\s>]/.test(f.conteudo || '') ? svgSeguro(f.conteudo, doc) : null;
    if (!svg) {
      const texto = doc.createElement('span');
      texto.className = 'figura-sem-imagem';
      texto.textContent = f.texto || '';
      return texto;
    }
    const caixa = doc.createElement('span');
    caixa.className = 'figura-saida';
    caixa.setAttribute('role', 'img');
    caixa.setAttribute('aria-label', f.texto || 'figura');
    const imagem = doc.createElement('span');
    imagem.className = 'figura-imagem';
    imagem.setAttribute('aria-hidden', 'true');
    imagem.appendChild(svg);
    caixa.appendChild(imagem);
    const copia = doc.createElement('span');
    copia.className = 'figura-texto';
    copia.textContent = f.texto || '';
    caixa.appendChild(copia);
    return caixa;
  }

  const api = { cenaParaSvg, caminhoMoldura, pedacosDaSaida, elementoDaFigura, svgSeguro };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrDesenhos = api;
})(typeof self !== 'undefined' ? self : this);
