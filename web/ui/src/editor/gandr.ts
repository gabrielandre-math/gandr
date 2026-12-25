// A linguagem Gandr no CodeMirror: realce (as mesmas regras do realce.js),
// recuo pelas chaves, dobra de blocos e autocompletar com palavras
// reservadas, funções do padrão, módulos, trechos prontos e os nomes do
// próprio programa.
import { StreamLanguage, HighlightStyle, syntaxHighlighting, foldService, LanguageSupport, StringStream, type StreamParser } from '@codemirror/language';
import { tags as t, Tag } from '@lezer/highlight';
import { pickedCompletion, snippetCompletion, type Completion, type CompletionContext, type CompletionResult } from '@codemirror/autocomplete';
import { NATIVAS, MODULOS } from './nativas';

const semAcentos = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '');

const PALAVRAS = new Set([
  'var', 'variavel', 'const', 'constante', 'fixo', 'funcao', 'retorna', 'retornar', 'se', 'senao',
  'enquanto', 'fazer', 'faca', 'repita', 'repetir', 'ate', 'para', 'em', 'cada', 'de', 'passo',
  'escolha', 'escolher', 'caso', 'padrao', 'sustar', 'continua', 'continuar', 'e', 'ou', 'nao',
  'contem', 'assercao', 'classe', 'interface', 'enumeracao', 'registro', 'extensao', 'modulo',
  'novo', 'isto', 'super', 'herda', 'implementa', 'mescla', 'construtor', 'publico', 'privado',
  'protegido', 'estatico', 'abstrata', 'abstrato', 'operador', 'estrangeira', 'tente', 'tentar',
  'pegue', 'pegar', 'finalmente', 'falhar', 'tendo', 'importar', 'exportar', 'como', 'tudo',
  'lanca', 'lancar', 'relanca', 'relancar', 'final', 'obter', 'definir', 'entao', 'fimse',
  'fimpara', 'fimenquanto', 'fimescolha', 'outrocaso', 'tarefa', 'aguardar', 'paralelo', 'produzir',
]);
const LITERAIS = new Set(['verdadeiro', 'falso', 'nulo']);
const TIPOS = new Set(['inteiro', 'real', 'texto', 'logico', 'caractere', 'vazio', 'qualquer', 'numero']);

/** Formas escritas que o autocompletar oferece (sem acento, a forma oficial). */
const PALAVRAS_ESCRITAS = [
  'var', 'const', 'funcao', 'retorna', 'produzir', 'se', 'senao', 'enquanto', 'faca', 'repita', 'ate', 'para', 'em', 'cada', 'de',
  'passo', 'escolha', 'caso', 'padrao', 'sustar', 'continua', 'tarefa', 'aguardar', 'paralelo', 'e', 'ou', 'nao', 'contem', 'assercao', 'classe',
  'interface', 'enumeracao', 'registro', 'extensao', 'modulo', 'novo', 'isto', 'super', 'herda', 'implementa',
  'construtor', 'publico', 'privado', 'protegido', 'estatico', 'abstrata', 'abstrato', 'operador', 'tente', 'pegue',
  'finalmente', 'falhar', 'importar', 'exportar', 'como', 'tudo', 'lanca', 'final', 'obter', 'definir',
  'entao', 'fimse', 'fimpara', 'fimenquanto', 'fimescolha', 'outrocaso',
];
const LITERAIS_ESCRITOS = ['verdadeiro', 'falso', 'nulo'];
const TIPOS_ESCRITOS = ['inteiro', 'real', 'texto', 'logico', 'caractere', 'vazio', 'qualquer', 'numero', 'int', 'long', 'short', 'byte', 'sbyte', 'ushort', 'uint', 'float', 'double'];

export const interpolacao = Tag.define();

interface EstadoLexico {
  /** Textos abertos, de fora para dentro: a aspa (três, se o texto tem várias linhas), a crase de um caractere ou `int`, um `${`. */
  pilha: string[];
  chaves: number[]; // profundidade de { } dentro de cada interpolação
  comentario: number; // profundidade de /* */ aninhados
  abertos: Aberto[]; // o que está aberto no código, para o recuo
  recuo: number; // o recuo da linha de agora
  ultimo: string; // o fim do código já lido: `;`, `{` ou um operador, que segue na linha de baixo
  ternarios: number; // `?` de uma escolha entre dois valores à espera do `:`
  cadeia: number; // quantos abertos havia numa linha de `.metodo()`; -1 fora de uma
}

/** Um `(`, `[`, `{` ou bloco de palavras (`entao`, `faca`, `repita`, `escolha`) ainda sem fecho. */
interface Aberto {
  readonly t: '(' | '[' | '{' | 'entao' | 'faca' | 'repita' | 'escolha';
  /** O recuo da linha que abriu: o que está dentro fica um nível depois dela, e o fecho volta para ela. */
  readonly recuo: number;
  /** De uma `escolha`: se o último `caso` tem o código na linha de baixo. */
  readonly caso?: 'nenhum' | 'embaixo' | 'ao lado';
  readonly cadeia: number;
  /** O `(` do `para (inicio; teste; passo)`. */
  readonly para?: boolean;
}

const RE_NOME = /^[\p{L}_][\p{L}\p{N}_]*/u;
/** Um `caso` ou `padrao` com o código na linha de baixo; no `escolha ... fimescolha` o `:` é opcional. */
const RE_CASO = /^\s*(?:(?:caso(?![\p{L}\p{N}_])|padr[aã]o\s*:).*:\s*(?:\/\/.*)?$|padr[aã]o\s*:\s*(?:\/\/.*)?$|(?:outrocaso|caso(?![\p{L}\p{N}_])[^:]*)\s*:?\s*(?:\/\/.*)?$)/u;
/** O começo de um `caso`. */
const RE_COMECA_CASO = /^\s*(?:caso(?![\p{L}\p{N}_])|padr[aã]o\s*:|outrocaso(?![\p{L}\p{N}_]))/u;
const RE_NUMERO = /^(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)/;

// O fecho de um comentário ou texto é um pedaço à parte: assim o recuo de uma linha
// quebrada logo antes dele ainda sabe que está lá dentro.

function comentarioDeBloco(stream: StringStream, s: EstadoLexico) {
  const inicio = stream.pos;
  while (!stream.eol()) {
    if (s.comentario === 1 && stream.pos > inicio && stream.match('*/', false)) break;
    if (stream.match('/*')) s.comentario++;
    else if (stream.match('*/')) {
      s.comentario--;
      if (s.comentario === 0) break;
    } else stream.next();
  }
  return 'comment';
}

function dentroDeTexto(stream: StringStream, s: EstadoLexico, aspa: string) {
  const cru = aspa === '`' || aspa === 'c"';
  const fim = aspa === 'c"' ? '"' : aspa;
  if (!cru && stream.match('${')) {
    s.pilha.push('int');
    s.chaves.push(0);
    return 'interpolacao';
  }
  const inicio = stream.pos;
  while (!stream.eol()) {
    const c = stream.peek();
    if (c === '\\' && aspa !== 'c"') {
      stream.next();
      stream.next();
      continue;
    }
    if (stream.match(fim, false)) {
      if (stream.pos > inicio) break;
      stream.match(fim);
      s.pilha.pop();
      break;
    }
    if (!cru && c === '$' && stream.string.charAt(stream.pos + 1) === '{') break;
    stream.next();
  }
  return 'string';
}

const ABRE: Record<string, Aberto['t']> = { ')': '(', ']': '[', '}': '{' };

/** Quem um fecho encerra: o par dele mais próximo. Um `(` esquecido no caminho não atrapalha, um bloco sim. */
function quemFecha(abertos: Aberto[], palavra: string): number {
  const par = ABRE[palavra];
  for (let i = abertos.length - 1; i >= 0; i--) {
    const t = abertos[i].t;
    if (par ? t === par : t.length > 1 && serve(t, palavra)) return i;
    if (t === '{' || (par && par !== '{' && t.length > 1)) return -1;
  }
  return -1;
}

function serve(bloco: string, palavra: string) {
  if (palavra === 'ate') return bloco === 'repita';
  if (palavra === 'senao' || palavra === 'fimse') return bloco === 'entao';
  return palavra === 'fimescolha' ? bloco === 'escolha' : bloco === 'faca';
}

function fechar(s: EstadoLexico, palavra: string, comecoDaLinha: boolean) {
  const i = quemFecha(s.abertos, palavra);
  if (i < 0) return;
  if (comecoDaLinha) s.cadeia = s.abertos[i].cadeia;
  s.abertos.length = i;
}

const abrir = (s: EstadoLexico, t: Aberto['t'], mais?: Partial<Aberto>) => s.abertos.push({ t, recuo: s.recuo, cadeia: s.cadeia, ...mais });

function codigo(stream: StringStream, s: EstadoLexico) {
  if (stream.eatSpace()) return null;
  const emInterpolacao = s.pilha[s.pilha.length - 1] === 'int';
  if (stream.match('//')) {
    stream.skipToEnd();
    return 'comment';
  }
  if (stream.match('/*')) {
    s.comentario = 1;
    return comentarioDeBloco(stream, s);
  }
  const c = stream.peek() || '';
  const aspa = (stream.match(/^(?:"""|'''|c"|["'`])/) as RegExpMatchArray | null)?.[0];
  if (aspa) {
    s.pilha.push(aspa);
    return 'string';
  }
  if (c === '#') {
    stream.next();
    if (stream.match(RE_NOME)) return 'meta';
    return null;
  }
  if (/\d/.test(c) && stream.match(RE_NUMERO)) return 'number';
  const m = stream.match(RE_NOME) as RegExpMatchArray | null;
  if (m) {
    const palavra = m[0];
    const chave = semAcentos(palavra);
    // depois do ponto é um membro, mesmo com nome de palavra da linguagem: `fila.contem(3)`
    if (/(?:^|[^.])\.$/.test(stream.string.slice(0, stream.start))) return stream.match(/^ *\(/, false) ? 'function' : 'variableName';
    if (palavra === 'é' || PALAVRAS.has(chave)) {
      if (!emInterpolacao) recuoDePalavra(stream, s, chave);
      return 'keyword';
    }
    // `quando` só é palavra no filtro do `pegue`: `pegue (erro: T) quando ...`
    if (chave === 'quando' && /(?:\)|(?<![\p{L}\p{N}_])peg(?:ue|ar))\s*$/u.test(stream.string.slice(0, stream.start))) {
      return 'keyword';
    }
    if (LITERAIS.has(chave)) return 'atom';
    if (TIPOS.has(chave)) return 'typeName';
    if (stream.match(/^ *\(/, false)) return 'function';
    if (/^\p{Lu}/u.test(palavra)) return 'className';
    return 'variableName';
  }
  stream.next();
  if (emInterpolacao) {
    const i = s.chaves.length - 1;
    if (c === '{') s.chaves[i]++;
    else if (c === '}') {
      if (s.chaves[i] === 0) {
        s.pilha.pop();
        s.chaves.pop();
        return 'interpolacao';
      }
      s.chaves[i]--;
    }
  } else if (c === '{' || c === '(' || c === '[') {
    const antes = stream.string.slice(0, stream.start);
    if (c === '{' && /(?<![\p{L}\p{N}_.])escolh(?:a|er)(?![\p{L}\p{N}_])[^{};]*$/u.test(antes)) abrir(s, c, { caso: 'nenhum' });
    else abrir(s, c, c === '(' && /(?<![\p{L}\p{N}_.])para\s*$/u.test(antes) ? { para: true } : undefined);
  } else if (ABRE[c]) fechar(s, c, !stream.string.slice(0, stream.start).trim());
  else if (c === ';') {
    // a instrução acabou: um `(` ou `[` ainda aberto foi esquecido e não empurra as linhas de baixo
    let i = s.abertos.length;
    while (i && /[([]/.test(s.abertos[i - 1].t) && !s.abertos[i - 1].para) i--;
    if (!i || !s.abertos[i - 1].para) s.abertos.length = i;
  }
  if (/[+\-*/%=<>!&|^~?:]/.test(c)) return 'operator';
  if (/[{}()[\]]/.test(c)) return 'bracket';
  return 'punctuation';
}

/** O resto da linha começa com `{` (então a palavra abre um bloco com chaves). */
const chaveAdiante = (stream: StringStream) => /^\s*\{/.test(stream.string.slice(stream.pos));

/**
 * Recuo dos blocos no estilo do VisuAlg: `faça`, `então`, `repita` e `escolha x`
 * abrem um nível; `fimpara`, `fimenquanto`, `fimse`, `fimescolha` e o `até` no
 * começo da linha fecham. Com chaves (`faça {`, `repita {`, `escolha x {`) quem
 * conta é a própria `{`.
 */
function recuoDePalavra(stream: StringStream, s: EstadoLexico, chave: string) {
  const comecoDaLinha = stream.string.slice(0, stream.start).trim() === '';
  if (chave === 'entao' || chave === 'faca' || chave === 'repita') {
    if (!chaveAdiante(stream)) abrir(s, chave);
  } else if (chave === 'escolha') {
    if (!stream.string.slice(stream.pos).includes('{')) abrir(s, chave, { caso: 'nenhum' });
  } else if (chave === 'senao') {
    // o `senao` de `se ... entao` fecha um bloco e abre outro
    if (quemFecha(s.abertos, chave) >= 0) {
      fechar(s, chave, comecoDaLinha);
      abrir(s, 'entao');
    }
  } else if (/^fim(para|enquanto|se|escolha)$/.test(chave) || (chave === 'ate' && comecoDaLinha)) fechar(s, chave, comecoDaLinha);
}

/** O fecho no começo da linha, se houver: `}`, `)`, `]` ou a palavra que encerra o bloco. */
function fechoNoComeco(texto: string): string | null {
  const m = /^\s*(?:([}\])])|(fimpara|fimenquanto|fimse|fimescolha|sen[aã]o|at[eé])(?![\p{L}\p{N}_]))/u.exec(texto);
  return m && (m[1] || semAcentos(m[2]));
}

/** Uma declaração na primeira coluna: o que ficou aberto acima dela foi esquecido. */
const RE_DO_COMECO = /^(?:(?:abstrat[ao]\s+)?(?:fun[cç][aã]o\s+[\p{L}_]|classe\s|interface\s|registro\s|enumera[cç][aã]o\s)|importar\s)/u;

/** O operador no fim da linha deixa a conta para a linha de baixo. */
const RE_SEGUE = /(?:[+\-*/\\%^=&|<]|\s>|>=|>>|(?<![\p{L}\p{N}_)\]])!|\.)$/u;
const RE_NAO_SEGUE = /(?:\+\+|--|=>|->|\.\*)$/;

const segue = (ultimo: string) => /^(?:e|ou|\?|:)$/.test(ultimo) || (RE_SEGUE.test(ultimo) && !RE_NAO_SEGUE.test(ultimo));

const leitor: StreamParser<EstadoLexico> = {
  name: 'gandr',
  startState: () => ({ pilha: [], chaves: [], comentario: 0, abertos: [], recuo: 0, ultimo: '', ternarios: 0, cadeia: -1 }),
  copyState: (s) => ({ ...s, pilha: s.pilha.slice(), chaves: s.chaves.slice(), abertos: s.abertos.slice() }),
  token(stream, s) {
    // texto sem fechar para no fim da linha (como no compilador), menos o de três aspas
    if (stream.sol() && s.pilha.length) {
      s.pilha = s.pilha.slice(0, s.pilha.findIndex((p) => p.length === 3 && p !== 'int') + 1);
      s.chaves = s.chaves.slice(0, s.pilha.filter((p) => p === 'int').length);
    }
    if (s.comentario > 0) return comentarioDeBloco(stream, s);
    if (stream.sol() && !s.pilha.length && /\S/.test(stream.string)) comecarLinha(stream, s);
    const topo = s.pilha[s.pilha.length - 1];
    if (topo && topo !== 'int') return dentroDeTexto(stream, s, topo);
    const tipo = codigo(stream, s);
    if (tipo && tipo !== 'comment' && !s.pilha.length) {
      const t = stream.current();
      if (t === '?' && /\s\?$/.test(stream.string.slice(0, stream.pos))) {
        s.ternarios++;
        s.ultimo = t;
      } else if (t === ':' && s.ternarios) {
        s.ternarios--;
        s.ultimo = t;
      } else if (t === '?' || t === ':') s.ultimo = '';
      else {
        if (/[;{}]/.test(t)) s.ternarios = 0;
        s.ultimo = tipo === 'operator' || tipo === 'punctuation' ? stream.string.slice(Math.max(0, stream.pos - 2), stream.pos) : t;
        // o nome depois do ponto pode ser igual a uma palavra: `x.e`
        if (tipo !== 'keyword' && /^(?:e|ou)$/.test(t)) s.ultimo = '';
      }
    }
    return tipo;
  },
  indent(s, textoDepois, cx) {
    if (s.comentario > 0 || s.pilha.some((p) => p === '"""' || p === "'''")) return null;
    const vazia = !textoDepois.trim();
    const fecho = fechoNoComeco(textoDepois);
    if (fecho) {
      const i = quemFecha(s.abertos, fecho);
      if (i >= 0) return s.abertos[i].recuo;
    }
    const topo = s.abertos[s.abertos.length - 1];
    const base = topo ? topo.recuo + cx.unit : 0;
    if (topo?.caso) {
      if (RE_COMECA_CASO.test(textoDepois)) return base;
      // linha vazia: o lugar do próximo `caso`, ou do código do `caso` que ficou aberto
      if (vazia && topo.caso !== 'embaixo') return base;
      return base + cx.unit;
    }
    // depois de `.metodo()` sem `;`, a cadeia ainda pode seguir
    if (vazia && s.cadeia === s.abertos.length && !/;$/.test(s.ultimo)) return s.recuo;
    return base + (segue(s.ultimo) || /^\s*\??\.[\p{L}_]/u.test(textoDepois) ? cx.unit : 0);
  },
  languageData: {
    commentTokens: { line: '//', block: { open: '/*', close: '*/' } },
    closeBrackets: { brackets: ['(', '[', '{', '"', "'", '`', '"""', "'''"] },
    indentOnInput: /^\s*(?:[}\])]|fimpara|fimenquanto|fimse|fimescolha|outrocaso|senão|senao|at[eé] |caso |padr[aã]o\s*:|\??\.[\p{L}_])$/u,
  },
  tokenTable: { interpolacao, function: t.function(t.variableName) },
};

function comecarLinha(stream: StringStream, s: EstadoLexico) {
  s.recuo = stream.indentation();
  if (s.recuo === 0 && RE_DO_COMECO.test(stream.string)) s.abertos = [];
  s.cadeia = /^\s*\??\.[\p{L}_]/u.test(stream.string) ? s.abertos.length : -1;
  const i = s.abertos.length - 1;
  if (s.abertos[i]?.caso && RE_COMECA_CASO.test(stream.string)) {
    const comDoisPontos = s.abertos[i].t === '{';
    const embaixo = RE_CASO.test(stream.string) && (!comDoisPontos || /:\s*(?:\/\/.*)?$/.test(stream.string));
    s.abertos[i] = { ...s.abertos[i], caso: embaixo ? 'embaixo' : 'ao lado' };
  }
}

export const gandrStream = StreamLanguage.define<EstadoLexico>(leitor);

function lerLinha(s: EstadoLexico, linha: string, recuo?: number) {
  const stream = new StringStream(linha, 4, 4, recuo);
  while (!stream.eol()) {
    stream.start = stream.pos;
    leitor.token(stream, s);
  }
}

/**
 * O recuo certo de cada linha de `de` a `ate` (contadas do zero), como no formatador: cada
 * linha é medida contra o recuo novo das de cima, não contra o que elas tinham. Dentro de
 * um comentário de bloco as linhas acompanham a que o abriu.
 */
export function recuosCertos(linhas: string[], de: number, ate: number): number[] {
  const s = leitor.startState!(4);
  const cx = { unit: 4 } as Parameters<NonNullable<StreamParser<EstadoLexico>['indent']>>[2];
  for (let i = 0; i < de; i++) lerLinha(s, linhas[i]);
  const r: number[] = [];
  const soComentario: number[] = [];
  let desvio = 0;
  for (let i = de; i <= ate; i++) {
    const linha = linhas[i];
    const tinha = /^ */.exec(linha)![0].length;
    const certo = linha.trim() ? leitor.indent!(s, linha.trimStart(), cx) as number | null : 0;
    // o texto de várias linhas não muda: os espaços são dele
    r.push(certo ?? (s.comentario ? Math.max(0, tinha + desvio) : tinha));
    if (certo !== null && linha.trim()) desvio = certo - tinha;
    lerLinha(s, linha, r[r.length - 1]);
    if (certo === null || !linha.trim()) continue;
    // um comentário sozinho fica com a linha que ele explica, a de baixo
    if (/^\s*(?:\/\/|\/\*.*\*\/\s*$)/.test(linha)) soComentario.push(r.length - 1);
    else {
      if (!fechoNoComeco(linha)) for (const k of soComentario) r[k] = certo;
      soComentario.length = 0;
    }
  }
  return r;
}

export const realceGandr = HighlightStyle.define([
  { tag: t.comment, color: 'var(--c-com)', fontStyle: 'italic' },
  { tag: t.string, color: 'var(--c-txt)' },
  { tag: interpolacao, color: 'var(--c-int)', fontWeight: '600' },
  { tag: t.number, color: 'var(--c-num)' },
  { tag: t.keyword, color: 'var(--c-pal)', fontWeight: '550' },
  { tag: t.atom, color: 'var(--c-lit)' },
  { tag: t.typeName, color: 'var(--c-tip)' },
  { tag: t.function(t.variableName), color: 'var(--c-fun)' },
  { tag: t.className, color: 'var(--c-cls)' },
  { tag: t.meta, color: 'var(--c-dir)' },
  { tag: t.operator, color: 'var(--texto-2)' },
  { tag: t.bracket, color: 'var(--texto-2)' },
]);

/** Dobra do `{` no fim da linha até a `}` que o fecha (pula textos e comentários). */
const dobraDeChaves = foldService.of((estado, inicioLinha, fimLinha) => {
  const linha = estado.doc.sliceString(inicioLinha, fimLinha);
  const semComentario = linha.replace(/\/\/.*$/, '').trimEnd();
  if (!semComentario.endsWith('{')) return null;
  const doc = estado.doc;
  let pos = inicioLinha + semComentario.length;
  let nivel = 1;
  const fim = doc.length;
  const texto = doc.sliceString(pos, Math.min(fim, pos + 200000));
  let aspa = '';
  for (let i = 0; i < texto.length; i++) {
    const c = texto[i];
    if (aspa) {
      if (c === '\\') i++;
      else if (c === aspa || c === '\n') aspa = '';
      continue;
    }
    if (c === '"' || c === "'") aspa = c;
    else if (c === '/' && texto[i + 1] === '/') {
      const n = texto.indexOf('\n', i);
      if (n < 0) break;
      i = n;
    } else if (c === '{') nivel++;
    else if (c === '}') {
      nivel--;
      if (nivel === 0) {
        const fecha = pos + i;
        if (doc.lineAt(fecha).number === doc.lineAt(inicioLinha).number) return null;
        return { from: inicioLinha + semComentario.length, to: fecha };
      }
    }
  }
  return null;
});

// ----- autocompletar -------------------------------------------------------------------

const trecho = (label: string, detail: string, modelo: string) => snippetCompletion(modelo, { label, detail, type: 'keyword' });

export const TRECHOS: Completion[] = [
  trecho('se', 'bloco', 'se ${condicao} {\n\t${}\n}'),
  trecho('se senao', 'bloco', 'se ${1:condicao} {\n\t${2}\n} senao {\n\t${3}\n}'),
  trecho('enquanto', 'repetição', 'enquanto ${condicao} {\n\t${}\n}'),
  trecho('para de ate', 'repetição com contador', 'para ${1:i} de ${2:1} ate ${3:10} {\n\t${4}\n}'),
  trecho('para cada', 'repetição', 'para cada ${1:item} em ${2:lista} {\n\t${3}\n}'),
  trecho('funcao', 'declaração', 'funcao ${1:nome}(${2}) {\n\t${3}\n}'),
  trecho('classe', 'declaração', 'classe ${1:Nome} {\n\tconstrutor(${2}) {\n\t\t${3}\n\t}\n}'),
  trecho('tente pegue', 'tratar erro', 'tente {\n\t${1}\n} pegue (${2:erro}) {\n\t${3}\n}'),
  trecho('escolha', 'vários casos', 'escolha ${1:valor} {\n\tcaso ${2:1}:\n\t\t${3}\n\tpadrao:\n\t\t${4}\n}'),
  trecho('importar', 'módulo', 'importar ${nome};'),
];

/** Depois do `}` de um `se`: o `senao` já com o bloco. */
export const TRECHO_SENAO = trecho('senao', 'bloco', 'senao {\n\t${}\n}');
/** No corpo de uma classe. */
export const TRECHO_CONSTRUTOR = trecho('construtor', 'roda quando o objeto é criado', 'construtor(${1}) {\n\t${2}\n}');

/**
 * Escreve o nome da função já com os parênteses: o cursor fica dentro quando ela
 * recebe alguma coisa e depois quando não recebe. Se o `(` já está ali, só entra nele.
 */
export function aplicarChamada(nome: string, assinatura: string): NonNullable<Completion['apply']> {
  const semParametros = /^[^(]*\(\s*\)/.test(assinatura);
  return (view, c, from, to) => {
    const ja = view.state.sliceDoc(to, to + 1) === '(';
    view.dispatch({
      changes: { from, to, insert: ja ? nome : `${nome}()` },
      selection: { anchor: from + nome.length + (ja || !semParametros ? 1 : 2) },
      scrollIntoView: true,
      userEvent: 'input.complete',
      annotations: pickedCompletion.of(c),
    });
  };
}

export const OPCOES_FIXAS: Completion[] = [
  ...PALAVRAS_ESCRITAS.map((p): Completion => ({ label: p, type: 'keyword' })),
  ...LITERAIS_ESCRITOS.map((p): Completion => ({ label: p, type: 'constant' })),
  ...TIPOS_ESCRITOS.map((p): Completion => ({ label: p, type: 'type' })),
  ...NATIVAS.map((n): Completion => ({
    label: n.nome,
    type: 'function',
    detail: n.assinatura.length > 40 ? n.assinatura.slice(0, 39) + '…' : n.assinatura,
    info: n.doc,
    apply: n.assinatura.startsWith('(') ? aplicarChamada(n.nome, n.assinatura) : n.nome,
  })),
];

const RE_DECLARACAO = /(?:\bvar|\bconst|\bconstante|\bfun[cç][aã]o|\bclasse|\binterface|\benumera[cç][aã]o|\bregistro)\s+([\p{L}_][\p{L}\p{N}_]*)/gu;
const RE_PARAMETRO = /fun[cç][aã]o\s*[\p{L}_]*\s*\(([^)]*)\)/gu;

export function nomesDoPrograma(texto: string): Completion[] {
  const vistos = new Map<string, Completion>();
  for (const m of texto.matchAll(RE_DECLARACAO)) {
    const tipo = /clas|inter|regis|enum/.test(m[0]) ? 'class' : /fun/.test(m[0]) ? 'function' : 'variable';
    if (!vistos.has(m[1])) vistos.set(m[1], { label: m[1], type: tipo, detail: 'neste arquivo' });
  }
  for (const m of texto.matchAll(RE_PARAMETRO)) {
    for (const p of m[1].split(',')) {
      const nome = p.trim().split(/[\s:=]/)[0];
      if (nome && /^[\p{L}_]/u.test(nome) && !vistos.has(nome)) vistos.set(nome, { label: nome, type: 'variable', detail: 'parâmetro' });
    }
  }
  return [...vistos.values()];
}

/** O autocompletar só pelo texto: o que vale enquanto o núcleo não responde. */
export function completarGandr(cx: CompletionContext): CompletionResult | null {
  const antes = cx.state.sliceDoc(Math.max(0, cx.pos - 2000), cx.pos);
  // nada de sugestões dentro de comentários de linha
  const linha = antes.slice(antes.lastIndexOf('\n') + 1);
  if (/\/\//.test(linha.replace(/"(?:[^"\\]|\\.)*"/g, ''))) return null;
  if (/importar\s+[\p{L}_]*$/u.test(linha)) {
    const w = cx.matchBefore(/[\p{L}_][\p{L}\p{N}_]*/u);
    return { from: w ? w.from : cx.pos, options: MODULOS.map((m) => ({ label: m, type: 'namespace', detail: 'módulo do padrão' })) };
  }
  const palavra = cx.matchBefore(/[\p{L}_][\p{L}\p{N}_]*/u);
  if (!palavra || (palavra.from === palavra.to && !cx.explicit)) return null;
  if (palavra.from > 0 && cx.state.sliceDoc(palavra.from - 1, palavra.from) === '.') return null;
  return {
    from: palavra.from,
    options: [...TRECHOS, ...OPCOES_FIXAS, ...nomesDoPrograma(cx.state.doc.toString())],
    validFor: /^[\p{L}_][\p{L}\p{N}_]*$/u,
  };
}

type FonteDeSugestoes = (cx: CompletionContext) => CompletionResult | null | Promise<CompletionResult | null>;

export function gandr(completar: FonteDeSugestoes = completarGandr) {
  return new LanguageSupport(gandrStream, [
    syntaxHighlighting(realceGandr),
    dobraDeChaves,
    gandrStream.data.of({ autocomplete: completar }),
  ]);
}
