// Markdown simples para os enunciados dos exercícios, escrito do zero.
//
// Aceita: títulos (#), parágrafos, listas com -, * ou + e numeradas (1.),
// blocos de código entre ``` (ou com quatro espaços), citação (>), linha
// horizontal (---), tabelas com | e uma linha de traços, `código`, **negrito**, __negrito__, *itálico* e _itálico_.
// Todo o texto é escapado: HTML escrito no enunciado aparece como texto.

(function (raiz) {
  'use strict';

  const ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
  const escapar = (s) => String(s).replace(/[&<>"']/g, (c) => ESCAPES[c]);

  /** Negrito e itálico num trecho sem código. */
  function enfase(s) {
    let r = escapar(s);
    r = r.replace(/\*\*(?=\S)([\s\S]*?\S)\*\*/g, '<strong>$1</strong>');
    r = r.replace(/(^|[^\p{L}\p{N}_])__(?=\S)([\s\S]*?\S)__(?![\p{L}\p{N}_])/gu, '$1<strong>$2</strong>');
    r = r.replace(/\*(?=\S)([^*]*?\S)\*/g, '<em>$1</em>');
    r = r.replace(/(^|[^\p{L}\p{N}_])_(?=\S)([^_]*?\S)_(?![\p{L}\p{N}_])/gu, '$1<em>$2</em>');
    return r;
  }

  /** Formatação dentro de uma linha: `código` primeiro, depois ênfase no resto. */
  function emLinha(s) {
    let out = '';
    let i = 0;
    while (i < s.length) {
      const ini = s.indexOf('`', i);
      if (ini < 0) {
        out += enfase(s.slice(i));
        break;
      }
      let crases = 1;
      while (s[ini + crases] === '`') crases++;
      const marca = '`'.repeat(crases);
      const fim = s.indexOf(marca, ini + crases);
      if (fim < 0) {
        out += enfase(s.slice(i));
        break;
      }
      out += enfase(s.slice(i, ini));
      out += '<code>' + escapar(s.slice(ini + crases, fim).trim()) + '</code>';
      i = fim + crases;
    }
    return out;
  }

  const RE_TITULO = /^(#{1,6})\s+(.*?)\s*#*\s*$/;
  const RE_LISTA = /^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$/;
  const RE_CERCA = /^\s*(```+|~~~+)\s*([\w-]*)\s*$/;
  const RE_REGRA = /^\s*([-*_])(\s*\1){2,}\s*$/;

  const RE_TRACOS = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/;

  /** As células de uma linha de tabela (`\\|` é uma barra escrita). */
  function celulas(linha) {
    const s = linha.trim().replace(/^\|/, '').replace(/(^|[^\\])\|$/, '$1');
    return s.split(/(?<!\\)\|/).map((c) => c.trim().replace(/\\\|/g, '|'));
  }

  function renderizar(texto) {
    const linhas = String(texto ?? '').replace(/\r\n?/g, '\n').split('\n');
    const out = [];
    let i = 0;
    let paragrafo = [];

    const fecharParagrafo = () => {
      if (paragrafo.length) {
        out.push('<p>' + paragrafo.map(emLinha).join('<br>') + '</p>');
        paragrafo = [];
      }
    };

    while (i < linhas.length) {
      const linha = linhas[i];

      if (linha.trim() === '') {
        fecharParagrafo();
        i++;
        continue;
      }

      const cerca = RE_CERCA.exec(linha);
      if (cerca) {
        fecharParagrafo();
        const marca = cerca[1];
        const corpo = [];
        i++;
        while (i < linhas.length && !linhas[i].trim().startsWith(marca)) corpo.push(linhas[i++]);
        i++; // a cerca que fecha
        const classe = cerca[2] ? ` class="linguagem-${escapar(cerca[2])}"` : '';
        out.push(`<pre><code${classe}>${escapar(corpo.join('\n'))}</code></pre>`);
        continue;
      }

      if (paragrafo.length === 0 && /^( {4}|\t)/.test(linha)) {
        const corpo = [];
        while (i < linhas.length && (/^( {4}|\t)/.test(linhas[i]) || linhas[i].trim() === '')) {
          corpo.push(linhas[i].replace(/^( {4}|\t)/, ''));
          i++;
        }
        while (corpo.length && corpo[corpo.length - 1].trim() === '') corpo.pop();
        out.push(`<pre><code>${escapar(corpo.join('\n'))}</code></pre>`);
        continue;
      }

      const titulo = RE_TITULO.exec(linha);
      if (titulo) {
        fecharParagrafo();
        const n = Math.min(6, titulo[1].length + 1); // # vira h2: o h1 da página é o título do exercício
        out.push(`<h${n}>${emLinha(titulo[2])}</h${n}>`);
        i++;
        continue;
      }

      if (RE_REGRA.test(linha)) {
        fecharParagrafo();
        out.push('<hr>');
        i++;
        continue;
      }

      if (/^\s*>/.test(linha)) {
        fecharParagrafo();
        const corpo = [];
        while (i < linhas.length && /^\s*>/.test(linhas[i])) corpo.push(linhas[i++].replace(/^\s*>\s?/, ''));
        out.push('<blockquote>' + renderizar(corpo.join('\n')) + '</blockquote>');
        continue;
      }

      const item = RE_LISTA.exec(linha);
      if (item) {
        fecharParagrafo();
        const numerada = /\d/.test(item[2]);
        const tag = numerada ? 'ol' : 'ul';
        const inicio = numerada ? parseInt(item[2], 10) : 1;
        const itens = [];
        while (i < linhas.length) {
          const m = RE_LISTA.exec(linhas[i]);
          if (!m || /\d/.test(m[2]) !== numerada) break;
          const partes = [m[3]];
          i++;
          // linhas seguintes com recuo continuam o mesmo item
          while (i < linhas.length && /^\s{2,}\S/.test(linhas[i]) && !RE_LISTA.test(linhas[i])) {
            partes.push(linhas[i].trim());
            i++;
          }
          itens.push('<li>' + emLinha(partes.join(' ')) + '</li>');
        }
        const atributo = numerada && inicio !== 1 ? ` start="${inicio}"` : '';
        out.push(`<${tag}${atributo}>${itens.join('')}</${tag}>`);
        continue;
      }

      const tracos = linhas[i + 1] || '';
      if (linha.includes('|') && tracos.includes('|') && RE_TRACOS.test(tracos) && celulas(tracos).length === celulas(linha).length) {
        fecharParagrafo();
        const n = celulas(linha).length;
        const fila = (l, tag) => {
          const cs = celulas(l);
          return '<tr>' + Array.from({ length: n }, (_, k) => `<${tag}>${emLinha(cs[k] || '')}</${tag}>`).join('') + '</tr>';
        };
        const corpo = [];
        const cabeca = fila(linha, 'th');
        i += 2;
        while (i < linhas.length && linhas[i].includes('|') && linhas[i].trim() !== '') corpo.push(fila(linhas[i++], 'td'));
        out.push(`<table><thead>${cabeca}</thead><tbody>${corpo.join('')}</tbody></table>`);
        continue;
      }

      paragrafo.push(linha.trim());
      i++;
    }
    fecharParagrafo();
    return out.join('\n');
  }

  const api = { renderizarMarkdown: renderizar, escapar };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrMarkdown = api;
})(typeof self !== 'undefined' ? self : this);
