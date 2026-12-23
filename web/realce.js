// Realce de sintaxe do Gandr, escrito do zero.
//
// realcar(texto) devolve HTML com <span class="t-..."> em volta de cada
// pedaço; todo o texto do programa é escapado. Classes: t-com (comentário),
// t-txt (texto), t-int (interpolação ${ }), t-num (número), t-pal (palavra
// reservada), t-lit (verdadeiro, falso, nulo), t-tip (tipo), t-fun (nome
// chamado como função), t-cls (nome com inicial maiúscula), t-dir (#nível).

(function (raiz) {
  'use strict';

  const semAcentos = (s) => s.normalize('NFD').replace(/[̀-ͯ]/g, '');

  const PALAVRAS = new Set([
    'var', 'variavel', 'const', 'constante', 'fixo', 'funcao', 'retorna', 'retornar', 'se', 'senao',
    'enquanto', 'fazer', 'faca', 'repita', 'repetir', 'ate', 'para', 'em', 'cada', 'de', 'passo',
    'escolha', 'escolher', 'caso', 'padrao', 'sustar', 'continua', 'continuar', 'e', 'ou', 'nao',
    'contem', 'assercao', 'classe', 'interface', 'enumeracao', 'registro', 'extensao', 'modulo',
    'novo', 'isto', 'super', 'herda', 'implementa', 'mescla', 'construtor', 'publico', 'privado',
    'protegido', 'estatico', 'abstrata', 'abstrato', 'operador', 'estrangeira', 'tente', 'tentar',
    'pegue', 'pegar', 'finalmente', 'falhar', 'tendo', 'importar', 'exportar', 'como', 'tudo',
    'lanca', 'lancar', 'relanca', 'relancar', 'final', 'obter', 'definir', 'entao', 'fimse',
    'fimpara', 'fimenquanto', 'fimescolha', 'outrocaso',
  ]);
  const LITERAIS = new Set(['verdadeiro', 'falso', 'nulo']);
  const TIPOS = new Set([
    'inteiro', 'real', 'texto', 'logico', 'caractere', 'vazio', 'qualquer', 'numero',
  ]);

  const ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
  const escapar = (s) => s.replace(/[&<>"']/g, (c) => ESCAPES[c]);
  const span = (classe, s) => `<span class="${classe}">${escapar(s)}</span>`;

  const RE_NOME = /[\p{L}_][\p{L}\p{N}_]*/uy;
  const RE_NUMERO = /(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)/y;

  function comentarioDeBloco(t, i) {
    let nivel = 0;
    let j = i;
    while (j < t.length) {
      if (t[j] === '/' && t[j + 1] === '*') {
        nivel++;
        j += 2;
      } else if (t[j] === '*' && t[j + 1] === '/') {
        nivel--;
        j += 2;
        if (nivel === 0) break;
      } else j++;
    }
    return j;
  }

  function texto(t, i) {
    const aspa = t[i];
    let out = '<span class="t-txt">' + escapar(aspa);
    i++;
    while (i < t.length) {
      const c = t[i];
      if (c === '\n') break; // texto sem fechar: para no fim da linha
      if (c === '\\') {
        out += escapar(t.slice(i, i + 2));
        i += 2;
        continue;
      }
      if (c === aspa) {
        out += escapar(c);
        i++;
        break;
      }
      if (c === '$' && t[i + 1] === '{') {
        out += '</span><span class="t-int">${</span>';
        const [h, j] = codigo(t, i + 2, true);
        out += h;
        i = j;
        if (t[i] === '}') {
          out += '<span class="t-int">}</span>';
          i++;
        }
        out += '<span class="t-txt">';
        continue;
      }
      out += escapar(c);
      i++;
    }
    return [out + '</span>', i];
  }

  /** Realça código a partir de i. Com `ateChave`, para na `}` que fecha uma interpolação. */
  function codigo(t, i, ateChave) {
    let out = '';
    let profundidade = 0;
    while (i < t.length) {
      const c = t[i];
      if (c === '}' && ateChave && profundidade === 0) break;
      if (ateChave && c === '\n') break;
      if (c === '/' && t[i + 1] === '/') {
        let j = t.indexOf('\n', i);
        if (j < 0) j = t.length;
        out += span('t-com', t.slice(i, j));
        i = j;
        continue;
      }
      if (c === '/' && t[i + 1] === '*') {
        const j = comentarioDeBloco(t, i);
        out += span('t-com', t.slice(i, j));
        i = j;
        continue;
      }
      if (c === '"' || c === "'") {
        const [h, j] = texto(t, i);
        out += h;
        i = j;
        continue;
      }
      if (c === '#') {
        RE_NOME.lastIndex = i + 1;
        const m = RE_NOME.exec(t);
        if (m) {
          out += span('t-dir', '#' + m[0]);
          i += 1 + m[0].length;
          continue;
        }
      }
      if (c >= '0' && c <= '9') {
        RE_NUMERO.lastIndex = i;
        const m = RE_NUMERO.exec(t);
        if (m) {
          out += span('t-num', m[0]);
          i += m[0].length;
          continue;
        }
      }
      RE_NOME.lastIndex = i;
      const m = RE_NOME.exec(t);
      if (m) {
        const palavra = m[0];
        const chave = semAcentos(palavra);
        let classe = '';
        // depois do ponto é um membro, mesmo com nome de palavra da linguagem: `fila.contem(3)`
        const membro = t[i - 1] === '.' && t[i - 2] !== '.';
        if (!membro && (palavra === 'é' || PALAVRAS.has(chave))) classe = 't-pal';
        else if (!membro && LITERAIS.has(chave)) classe = 't-lit';
        else if (!membro && TIPOS.has(chave)) classe = 't-tip';
        else {
          let j = i + palavra.length;
          while (t[j] === ' ') j++;
          if (t[j] === '(') classe = 't-fun';
          else if (/^\p{Lu}/u.test(palavra)) classe = 't-cls';
        }
        out += classe ? span(classe, palavra) : escapar(palavra);
        i += palavra.length;
        continue;
      }
      if (c === '{') profundidade++;
      else if (c === '}') profundidade--;
      out += escapar(c);
      i++;
    }
    return [out, i];
  }

  function realcar(t) {
    let out = '';
    let i = 0;
    // Uma `}` solta no nível de cima não encerra nada: continua realçando.
    while (i < t.length) {
      const [h, j] = codigo(t, i, false);
      out += h;
      i = j;
      if (i < t.length) {
        out += escapar(t[i]);
        i++;
      }
    }
    return out;
  }

  const api = { realcar, escapar };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else raiz.GandrRealce = api;
})(typeof self !== 'undefined' ? self : this);
