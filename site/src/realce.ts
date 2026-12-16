// Realce de sintaxe para os trechos do site: Gandr, C# e Java.
//
// tokenizar(código, linguagem) devolve, para cada linha, a lista de pedaços
// com a sua classe. html(pedaços) monta o HTML escapado. A digitação do herói
// usa os pedaços para mostrar só um prefixo da linha sem perder as cores.

export type Linguagem = 'gandr' | 'csharp' | 'java';

export type Classe =
  | 'com' // comentário
  | 'txt' // texto entre aspas
  | 'int' // ${ } de interpolação
  | 'num' // número
  | 'pal' // palavra reservada
  | 'lit' // verdadeiro, falso, nulo, true, false, null
  | 'tip' // tipo embutido
  | 'fun' // nome chamado como função
  | 'cls' // nome com inicial maiúscula
  | 'dir' // #nível
  | 'pon' // pontuação e operadores
  | 'nom'; // demais nomes e espaços

export interface Pedaco {
  c: Classe;
  t: string;
}

const semAcento = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '');

// Palavras reservadas do Gandr, na forma sem acento (o Gandr aceita as duas).
const GANDR_PAL = new Set(
  (
    'var variavel const constante funcao retorna se senao enquanto fazer faca repita ate para em cada de passo ' +
    'escolha caso padrao sustar continua e ou nao classe interface enumeracao registro extensao modulo novo isto ' +
    'super herda implementa mescla construtor publico privado protegido estatico abstrata abstrato operador tente ' +
    'pegue finalmente falhar tendo importar exportar como tudo final obter definir entao fimse fimpara fimenquanto ' +
    'fimescolha outrocaso'
  ).split(' '),
);
const GANDR_LIT = new Set(['verdadeiro', 'falso', 'nulo']);
const GANDR_TIP = new Set(['inteiro', 'real', 'texto', 'logico', 'caractere', 'vazio', 'qualquer', 'decimal']);

const C_PAL = new Set(
  (
    'public private protected static class new return if else while for foreach do this base super extends ' +
    'implements throw try catch finally using namespace void var get set interface abstract override virtual ' +
    'sealed final readonly const in is as'
  ).split(' '),
);
const C_LIT = new Set(['true', 'false', 'null']);
const C_TIP = new Set(['int', 'double', 'string', 'String', 'bool', 'boolean', 'char', 'long', 'float', 'decimal', 'object']);

const RE_NOME = /[\p{L}_][\p{L}\p{N}_]*/uy;
const RE_NUM = /\d[\d_]*(?:\.\d[\d_]*)?/y;

function casar(re: RegExp, s: string, i: number): string | null {
  re.lastIndex = i;
  const m = re.exec(s);
  return m ? m[0] : null;
}

export function tokenizar(codigo: string, ling: Linguagem): Pedaco[][] {
  const linhas: Pedaco[][] = [[]];
  let atual = linhas[0];
  const pal = ling === 'gandr' ? GANDR_PAL : C_PAL;
  const lit = ling === 'gandr' ? GANDR_LIT : C_LIT;
  const tip = ling === 'gandr' ? GANDR_TIP : C_TIP;

  const por = (c: Classe, t: string) => {
    const ultimo = atual[atual.length - 1];
    if (ultimo && ultimo.c === c && (c === 'nom' || c === 'pon' || c === 'txt' || c === 'com')) ultimo.t += t;
    else atual.push({ c, t });
  };

  let i = 0;
  const s = codigo.replace(/\r\n/g, '\n').replace(/\n$/, '');
  while (i < s.length) {
    const ch = s[i];
    if (ch === '\n') {
      atual = [];
      linhas.push(atual);
      i++;
      continue;
    }
    if (ch === '/' && s[i + 1] === '/') {
      const fim = s.indexOf('\n', i);
      const j = fim < 0 ? s.length : fim;
      por('com', s.slice(i, j));
      i = j;
      continue;
    }
    if (ling === 'gandr' && ch === '#' && /[\p{L}]/u.test(s[i + 1] ?? '')) {
      const nome = casar(RE_NOME, s, i + 1) ?? '';
      por('dir', '#' + nome);
      i += 1 + nome.length;
      continue;
    }
    if (ch === '"' || (ch === '$' && s[i + 1] === '"')) {
      // texto, com interpolação ${ } no Gandr e { } no C# ($"...")
      const csInterp = ch === '$';
      if (csInterp) {
        por('txt', '$"');
        i += 2;
      } else {
        por('txt', '"');
        i++;
      }
      while (i < s.length && s[i] !== '"' && s[i] !== '\n') {
        if (s[i] === '\\') {
          por('txt', s.slice(i, i + 2));
          i += 2;
          continue;
        }
        const abreGandr = ling === 'gandr' && s[i] === '$' && s[i + 1] === '{';
        const abreCs = csInterp && s[i] === '{';
        if (abreGandr || abreCs) {
          const abre = abreGandr ? '${' : '{';
          atual.push({ c: 'int', t: abre });
          i += abre.length;
          let nivel = 1;
          const ini = i;
          while (i < s.length && nivel > 0) {
            if (s[i] === '{') nivel++;
            else if (s[i] === '}') nivel--;
            if (nivel > 0) i++;
          }
          const dentro = s.slice(ini, i);
          for (const p of tokenizar(dentro, ling)[0]) atual.push(p);
          atual.push({ c: 'int', t: '}' });
          i++;
          continue;
        }
        por('txt', s[i]);
        i++;
      }
      if (s[i] === '"') {
        por('txt', '"');
        i++;
      }
      continue;
    }
    const num = /\d/.test(ch) ? casar(RE_NUM, s, i) : null;
    if (num) {
      atual.push({ c: 'num', t: num });
      i += num.length;
      continue;
    }
    const nome = casar(RE_NOME, s, i);
    if (nome) {
      const chave = ling === 'gandr' ? semAcento(nome) : nome;
      let c: Classe = 'nom';
      if (pal.has(chave)) c = 'pal';
      else if (lit.has(chave)) c = 'lit';
      else if (tip.has(chave)) c = 'tip';
      else if (/^\p{Lu}/u.test(nome)) c = 'cls';
      else if (s[i + nome.length] === '(' || s[i + nome.length] === '<') c = 'fun';
      atual.push({ c, t: nome });
      i += nome.length;
      continue;
    }
    if (ch === ' ' || ch === '\t') {
      por('nom', ch);
      i++;
      continue;
    }
    por('pon', ch);
    i++;
  }
  return linhas;
}

const ESC: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' };
export const escapar = (s: string) => s.replace(/[&<>"]/g, (c) => ESC[c]);

// Nomes soltos e pontuação viram um span por palavra ou sinal, para a tabela
// do lado a lado conseguir marcar `length`, `;` ou `/` nos três programas.
function pedacoHtml(c: Classe, t: string): string {
  if (c === 'nom') {
    return t
      .split(/(\s+)/)
      .map((p) => (p === '' || /^\s+$/.test(p) ? p : `<span class="t-nom">${escapar(p)}</span>`))
      .join('');
  }
  if (c === 'pon') return [...t].map((ch) => `<span class="t-pon">${escapar(ch)}</span>`).join('');
  return `<span class="t-${c}">${escapar(t)}</span>`;
}

export function html(pedacos: Pedaco[], limite = Infinity): string {
  let out = '';
  let resta = limite;
  for (const p of pedacos) {
    if (resta <= 0) break;
    const t = p.t.length > resta ? p.t.slice(0, resta) : p.t;
    resta -= t.length;
    out += pedacoHtml(p.c, t);
  }
  return out;
}

export const tamanhoDaLinha = (pedacos: Pedaco[]) => pedacos.reduce((n, p) => n + p.t.length, 0);

/** HTML de uma linha com o cursor de digitação na coluna `col`. */
export function htmlComCursor(pedacos: Pedaco[], col: number): string {
  let antes = '';
  let depois = '';
  let resta = col;
  for (const p of pedacos) {
    if (resta >= p.t.length) {
      antes += pedacoHtml(p.c, p.t);
      resta -= p.t.length;
    } else if (resta > 0) {
      antes += pedacoHtml(p.c, p.t.slice(0, resta));
      depois += pedacoHtml(p.c, p.t.slice(resta));
      resta = 0;
    } else {
      depois += pedacoHtml(p.c, p.t);
    }
  }
  return `${antes}<span class="cursor"></span>${depois}`;
}

/** Bloco de código com números de linha, pronto para um <pre>. */
export function blocoHtml(codigo: string, ling: Linguagem): string {
  return tokenizar(codigo, ling)
    .map((l, n) => `<span class="ln" data-n="${n + 1}">${html(l) || ' '}</span>`)
    .join('');
}
