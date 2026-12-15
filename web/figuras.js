// Figuras na saída do programa (tipo de saída "figura svg").
//
// Um programa que chama `mostrar()` num gráfico, numa tartaruga, numa tela ou
// numa imagem escreve na saída, no lugar do texto, a figura entre marcas:
//
//   ESC ] gandr;figura;<tipo> BEL <conteúdo> ESC ] gandr;fim BEL
//
// (veja `gandr_vm::marca_figura`). Por enquanto o único tipo é "svg". Este
// arquivo separa a saída em pedaços de texto e de figura e desenha cada figura
// num <div class="figura"> dentro do <pre> da saída. Qualquer outro recurso que
// queira mostrar um desenho na saída (diagramas de estruturas, por exemplo) só
// precisa escrever a mesma marca.
//
// O SVG vem do programa do aluno, que pode escrever a marca de propósito, e
// links de compartilhar carregam programas de outras pessoas. Por isso ele não
// vai direto para o innerHTML: passa por DOMParser e só ficam os elementos e
// atributos de desenho da lista abaixo (sem scripts, sem eventos, sem links
// externos; imagens só como data:image/png;base64).

(function (raiz) {
  'use strict';

  const MARCA = /\x1b\]gandr;figura;([a-z]+)\x07([\s\S]*?)\x1b\]gandr;fim\x07/g;

  /** Separa a saída em [{tipo: 'texto', texto}] e [{tipo: 'figura', formato, conteudo}]. */
  function partes(saida) {
    const r = [];
    let ultimo = 0;
    MARCA.lastIndex = 0;
    for (let m; (m = MARCA.exec(saida)); ) {
      if (m.index > ultimo) r.push({ tipo: 'texto', texto: saida.slice(ultimo, m.index) });
      r.push({ tipo: 'figura', formato: m[1], conteudo: m[2] });
      ultimo = MARCA.lastIndex;
    }
    if (ultimo < saida.length) r.push({ tipo: 'texto', texto: saida.slice(ultimo) });
    return r;
  }

  const temFigura = (saida) => typeof saida === 'string' && saida.includes('\x1b]gandr;figura;');

  /** A saída sem as figuras (para copiar como texto, por exemplo). */
  const soTexto = (saida) => partes(saida).filter((p) => p.tipo === 'texto').map((p) => p.texto).join('');

  const ELEMENTOS = new Set(['svg', 'g', 'line', 'rect', 'circle', 'ellipse', 'polygon', 'polyline', 'path', 'text', 'tspan', 'title', 'image']);
  const ATRIBUTOS = new Set([
    'width', 'height', 'viewBox', 'x', 'y', 'x1', 'y1', 'x2', 'y2', 'cx', 'cy', 'r', 'rx', 'ry', 'points', 'd',
    'fill', 'stroke', 'stroke-width', 'stroke-linecap', 'stroke-linejoin', 'stroke-dasharray', 'fill-opacity',
    'stroke-opacity', 'opacity', 'font-size', 'font-family', 'font-weight', 'text-anchor', 'dominant-baseline',
    'transform', 'preserveAspectRatio',
  ]);
  const TRANSFORMACAO = /^(\s*(rotate|translate|scale)\(\s*-?[\d.]+(\s*[ ,]\s*-?[\d.]+)*\s*\)\s*)+$/;
  const ESTILO = /^\s*image-rendering\s*:\s*(pixelated|crisp-edges|auto)\s*;?\s*$/;
  const PNG = /^data:image\/png;base64,[A-Za-z0-9+/=]+$/;
  const SVG_NS = 'http://www.w3.org/2000/svg';

  /** Limpa um elemento (e os filhos) pela lista; devolve falso se ele deve sair. */
  function limpar(el) {
    const nome = el.localName;
    if (el.namespaceURI !== SVG_NS || !ELEMENTOS.has(nome)) return false;
    for (const a of [...el.attributes]) {
      const n = a.name;
      const v = a.value;
      let ok = ATRIBUTOS.has(n) && !/url\s*\(|javascript:|expression/i.test(v);
      if (n === 'transform') ok = TRANSFORMACAO.test(v);
      else if (n === 'style') ok = ESTILO.test(v);
      else if (n === 'href' || n === 'xlink:href') ok = nome === 'image' && PNG.test(v);
      else if (n === 'xmlns' || n === 'xmlns:xlink') ok = true;
      if (!ok) el.removeAttribute(n);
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
   * Acrescenta a saída ao elemento: o texto como texto e cada figura num
   * <div class="figura">. Figura que não passa na limpeza vira um aviso.
   */
  function acrescentar(el, saida) {
    const doc = el.ownerDocument;
    for (const p of partes(saida)) {
      if (p.tipo === 'texto') {
        el.appendChild(doc.createTextNode(p.texto));
        continue;
      }
      const caixa = doc.createElement('div');
      caixa.className = 'figura';
      const svg = p.formato === 'svg' ? svgSeguro(p.conteudo, doc) : null;
      if (svg) caixa.appendChild(svg);
      else caixa.textContent = '(figura que o editor não conseguiu mostrar)';
      el.appendChild(caixa);
    }
  }

  const api = { partes, temFigura, soTexto, svgSeguro, acrescentar };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrFiguras = api;
})(typeof self !== 'undefined' ? self : this);
