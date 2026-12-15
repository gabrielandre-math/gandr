// Desenhos das estruturas no editor web.
//
// Duas coisas, usadas pela saída (app.js) e pelo painel Memória (memoria.js):
//
// - Figuras na saída. Uma figura é um pedaço da saída que também existe como
//   imagem: hoje, o desenho de `desenhar(valor)`; amanhã, qualquer outra
//   saída gráfica (um gráfico, por exemplo). Ela chega de dois jeitos, os
//   dois com o mesmo formato genérico:
//     executar / executarProjeto:  r.figuras = [{inicio, fim, formato, conteudo}]
//                                  (inicio e fim em unidades UTF-16 de r.saida:
//                                  o trecho da saída que a figura substitui)
//     executarInterativo:          r.trechos traz {tipo: 'figura', texto,
//                                  formato, conteudo} no meio da transcrição
//   `formato` diz como ler `conteudo`; só 'svg' (um documento SVG) é
//   desenhado, e um formato desconhecido mostra o texto. O texto da figura
//   continua na saída (copiar e leitores de tela).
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
      if (p.tipo === 'caixa') {
        if (p.papel === 'etiqueta') {
          partes.push(`<rect x="${n(p.x)}" y="${n(p.y)}" width="${n(p.largura)}" height="${n(p.altura)}" rx="3" class="d-etiqueta"/>`);
          partes.push(`<text x="${n(p.x + p.largura / 2)}" y="${n(p.y + p.altura / 2 + 4)}" text-anchor="middle" class="d-texto d-pequeno">${xml(p.texto)}</text>`);
        } else if (p.papel === 'ponteiro') {
          partes.push(`<rect x="${n(p.x)}" y="${n(p.y)}" width="${n(p.largura)}" height="${n(p.altura)}" class="d-caixa"/>`);
          partes.push(`<circle cx="${n(p.x + p.largura / 2)}" cy="${n(p.y + p.altura / 2)}" r="3" class="d-ponto"/>`);
        } else {
          const fundo = destaque ? ` style="fill:${destaque}"` : '';
          partes.push(`<rect x="${n(p.x)}" y="${n(p.y)}" width="${n(p.largura)}" height="${n(p.altura)}" rx="2" class="d-caixa${destaque ? ' d-destaque' : ''}"${fundo}/>`);
          if (p.texto) partes.push(`<text x="${n(p.x + p.largura / 2)}" y="${n(p.y + p.altura / 2 + 4.5)}" text-anchor="middle" class="d-texto${destaque ? ' d-sobre-destaque' : ''}">${xml(p.texto)}</text>`);
        }
      } else if (p.tipo === 'circulo') {
        let classe = 'd-caixa';
        let estilo = '';
        if (p.cor === 'vermelho') classe = 'd-no-vermelho';
        else if (p.cor === 'preto') classe = 'd-no-preto';
        if (destaque) estilo = p.cor ? ` style="stroke:${destaque};stroke-width:3.5"` : ` style="fill:${destaque}"`;
        partes.push(`<circle cx="${n(p.cx)}" cy="${n(p.cy)}" r="${n(p.r)}" class="${classe}"${estilo}/>`);
        const tinta = p.cor ? ' d-claro' : destaque ? ' d-sobre-destaque' : '';
        partes.push(`<text x="${n(p.cx)}" y="${n(p.cy + 4.5)}" text-anchor="middle" class="d-texto${tinta}">${xml(p.texto)}</text>`);
      } else if (p.tipo === 'linha') {
        const d = (p.pontos || []).map(([x, y], i) => `${i ? 'L' : 'M'}${n(x)},${n(y)}`).join(' ');
        const estilo = destaque ? ` style="stroke:${destaque};stroke-width:3"` : '';
        partes.push(`<path d="${d}" class="d-linha"${estilo}${p.seta ? ' marker-end="url(#dPonta)"' : ''}${p.setaInicio ? ' marker-start="url(#dPonta)"' : ''}/>`);
      } else if (p.tipo === 'texto') {
        const ancora = ['start', 'middle', 'end'].includes(p.ancora) ? p.ancora : 'start';
        partes.push(`<text x="${n(p.x)}" y="${n(p.y)}" text-anchor="${ancora}" class="d-texto${p.pequeno ? ' d-pequeno' : ''}">${xml(p.texto)}</text>`);
      }
    }
    partes.push('</svg>');
    return partes.join('');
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
    if (f.formato !== 'svg' || !/^\s*<svg[\s>]/.test(f.conteudo || '')) return doc.createTextNode(f.texto || '');
    const caixa = doc.createElement('span');
    caixa.className = 'figura-saida';
    caixa.setAttribute('role', 'img');
    caixa.setAttribute('aria-label', f.texto || 'figura');
    const imagem = doc.createElement('span');
    imagem.className = 'figura-imagem';
    imagem.setAttribute('aria-hidden', 'true');
    // O SVG vem do próprio Gandr (os textos do programa já vêm escapados).
    imagem.innerHTML = f.conteudo;
    caixa.appendChild(imagem);
    const copia = doc.createElement('span');
    copia.className = 'figura-texto';
    copia.textContent = f.texto || '';
    caixa.appendChild(copia);
    return caixa;
  }

  const api = { cenaParaSvg, pedacosDaSaida, elementoDaFigura };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrDesenhos = api;
})(typeof self !== 'undefined' ? self : this);
