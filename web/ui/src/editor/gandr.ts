// A linguagem Gandr no CodeMirror: realce (as mesmas regras do realce.js),
// recuo pelas chaves, dobra de blocos e autocompletar com palavras
// reservadas, funções do padrão, módulos, trechos prontos e os nomes do
// próprio programa.
import { StreamLanguage, HighlightStyle, syntaxHighlighting, foldService, LanguageSupport, type StringStream } from '@codemirror/language';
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
  pilha: ('"' | "'" | 'int')[];
  chaves: number[]; // profundidade de { } dentro de cada interpolação
  comentario: number; // profundidade de /* */ aninhados
  nivel: number; // ( [ { abertos no código, para o recuo
  casos: number[]; // o nível de cada `caso` aberto: as linhas dele ganham um recuo
  continua: boolean; // a última coisa escrita foi um operador: a conta segue na linha de baixo
}

const RE_NOME = /^[\p{L}_][\p{L}\p{N}_]*/u;
/** Um `caso` ou `padrao` com o código na linha de baixo. */
const RE_CASO = /^\s*(?:(?:caso(?![\p{L}\p{N}_])|padr[aã]o\s*:).*:\s*(?:\/\/.*)?$|padr[aã]o\s*:\s*(?:\/\/.*)?$|outrocaso\s*:?\s*(?:\/\/.*)?$)/u;
/** O começo de outro `caso`: volta ao recuo da `escolha`. */
const RE_COMECA_CASO = /^\s*(?:caso(?![\p{L}\p{N}_])|padr[aã]o\s*:|outrocaso(?![\p{L}\p{N}_]))/u;
const RE_NUMERO = /^(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)/;

function comentarioDeBloco(stream: StringStream, s: EstadoLexico) {
  while (!stream.eol()) {
    if (stream.match('/*')) s.comentario++;
    else if (stream.match('*/')) {
      s.comentario--;
      if (s.comentario === 0) break;
    } else stream.next();
  }
  return 'comment';
}

function dentroDeTexto(stream: StringStream, s: EstadoLexico, aspa: string) {
  if (stream.match('${')) {
    s.pilha.push('int');
    s.chaves.push(0);
    return 'interpolacao';
  }
  while (!stream.eol()) {
    const c = stream.peek();
    if (c === '\\') {
      stream.next();
      stream.next();
      continue;
    }
    if (c === aspa) {
      stream.next();
      s.pilha.pop();
      break;
    }
    if (c === '$' && stream.string.charAt(stream.pos + 1) === '{') break;
    stream.next();
  }
  return 'string';
}

/** Fecha os `caso` de níveis mais fundos do que o de agora. */
function fecharCasos(s: EstadoLexico) {
  while (s.casos.length && s.casos[s.casos.length - 1] > s.nivel) s.casos.pop();
}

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
  if (c === '"' || c === "'") {
    stream.next();
    s.pilha.push(c);
    return dentroDeTexto(stream, s, c);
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
  } else if (c === '{' || c === '(' || c === '[') s.nivel++;
  else if (c === '}' || c === ')' || c === ']') {
    s.nivel = Math.max(0, s.nivel - 1);
    fecharCasos(s);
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
  if (chave === 'entao') s.nivel++;
  else if ((chave === 'faca' || chave === 'repita') && !chaveAdiante(stream)) s.nivel++;
  else if (chave === 'escolha' && !stream.string.slice(stream.pos).includes('{')) s.nivel++;
  else if (/^fim(para|enquanto|se|escolha)$/.test(chave) || (chave === 'ate' && comecoDaLinha)) {
    s.nivel = Math.max(0, s.nivel - 1);
    fecharCasos(s);
  }
}

/** Linhas que voltam um nível: fechamentos e as palavras que fecham um bloco. */
const RE_FECHA = /^\s*([}\])]|(fimpara|fimenquanto|fimse|fimescolha|outrocaso)(?![\p{L}\p{N}_])|sen[aã]o\s*$|at[eé](?![\p{L}\p{N}_]))/u;

export const gandrStream = StreamLanguage.define<EstadoLexico>({
  name: 'gandr',
  startState: () => ({ pilha: [], chaves: [], comentario: 0, nivel: 0, casos: [], continua: false }),
  copyState: (s) => ({ ...s, pilha: s.pilha.slice(), chaves: s.chaves.slice(), casos: s.casos.slice() }),
  token(stream, s) {
    // texto sem fechar para no fim da linha (como no compilador)
    if (stream.sol() && s.pilha.length) {
      s.pilha = [];
      s.chaves = [];
    }
    if (s.comentario > 0) return comentarioDeBloco(stream, s);
    if (stream.sol() && RE_COMECA_CASO.test(stream.string)) {
      while (s.casos.length && s.casos[s.casos.length - 1] >= s.nivel) s.casos.pop();
      if (RE_CASO.test(stream.string)) s.casos.push(s.nivel);
    }
    const topo = s.pilha[s.pilha.length - 1];
    if (topo === '"' || topo === "'") return dentroDeTexto(stream, s, topo);
    const tipo = codigo(stream, s);
    if (tipo && tipo !== 'comment' && !s.pilha.length) {
      const t = stream.current();
      s.continua = tipo === 'operator' ? !/[?:!]/.test(t) && !/(?:\+\+|--)$/.test(stream.string.slice(0, stream.pos)) : tipo === 'keyword' && /^(?:e|ou)$/.test(t);
    }
    return tipo;
  },
  indent(s, textoDepois, cx) {
    if (s.comentario > 0) return null;
    const fecha = RE_FECHA.test(textoDepois) ? 1 : 0;
    const nivel = Math.max(0, s.nivel - fecha);
    // o `caso` do nível que esta linha fecha, ou que outro `caso` encerra, não conta
    const limite = fecha ? nivel : RE_COMECA_CASO.test(textoDepois) ? s.nivel - 1 : s.nivel;
    const casos = s.casos.filter((n) => n <= limite).length;
    const segue = !fecha && (s.continua || /^\s*\.[\p{L}_]/u.test(textoDepois)) ? 1 : 0;
    return (nivel + casos + segue) * cx.unit;
  },
  languageData: {
    commentTokens: { line: '//', block: { open: '/*', close: '*/' } },
    closeBrackets: { brackets: ['(', '[', '{', '"', "'"] },
    indentOnInput: /^\s*(?:[}\])]|fimpara|fimenquanto|fimse|fimescolha|outrocaso|senão|senao|at[eé] |caso [^:]*:|padr[aã]o\s*:|\.[\p{L}_])$/u,
  },
  tokenTable: { interpolacao, function: t.function(t.variableName) },
});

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
export const TRECHO_CONSTRUTOR = trecho('construtor', 'como o objeto nasce', 'construtor(${1}) {\n\t${2}\n}');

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
    detail: n.assinatura.length > 48 ? n.assinatura.slice(0, 46) + '…' : n.assinatura,
    info: n.doc.replace(/`/g, ''),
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
