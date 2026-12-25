// Que sugestão vem primeiro: o que a gramática permite onde o cursor está, o que costuma
// vir ali e o que o próprio programa usou por perto. Tudo sai do texto em volta do cursor;
// nada é guardado nem enviado. O peso não depende das letras digitadas: a ordem não pula
// enquanto a palavra cresce.

const SO_ASCII = /^[\x00-\x7f]*$/;
const semAcento = (t: string) => (SO_ASCII.test(t) ? t.toLowerCase() : t.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase());

// ----- o texto em pedaços -------------------------------------------------------------------------

/** Um pedaço do código: `n` nome ou palavra, `v` número ou texto, `o` sinal. */
export interface Pedaco {
  t: string;
  /** Sem acento e em minúsculas: a palavra da linguagem que ele pode ser. */
  p: string;
  tipo: 'n' | 'v' | 'o';
  de: number;
  /** O primeiro da linha. */
  linha: boolean;
}

const RE_NOME = /[\p{L}_][\p{L}\p{N}_]*/uy;
const RE_NUMERO = /\d[\w]*(?:\.\d[\w]*)?/y;
const RE_SINAL = /\.\.\.|\.\.=|\.\.|==|!=|<=|>=|=>|->|<-|\?\?|\?\.|\+\+|--|\*\*|[-+*/%]=|[^\s]/uy;

/** Lê o código, pulando comentários; o código dentro de `${}` entra como o de fora. */
export function pedacos(texto: string): Pedaco[] {
  const v: Pedaco[] = [];
  // aspas e interpolações abertas, de fora para dentro
  const pilha: { aspa: string; chaves: number }[] = [];
  let linha = true;
  let i = 0;
  const por = (tipo: Pedaco['tipo'], t: string, simples = false) => {
    v.push({ t, p: tipo === 'n' && !simples ? semAcento(t) : t, tipo, de: i, linha });
    linha = false;
    i += t.length;
  };
  while (i < texto.length) {
    const c = texto[i];
    const topo = pilha[pilha.length - 1];
    if (c === '\n') {
      // só o texto de três aspas atravessa a linha
      pilha.length = pilha[0]?.aspa.length === 3 ? 1 : 0;
      linha = true;
      i++;
    } else if (topo && topo.aspa !== '$') {
      if (c === '\\') i += 2;
      else if (texto.startsWith(topo.aspa, i)) {
        pilha.pop();
        i += topo.aspa.length;
      } else if (c === '$' && texto[i + 1] === '{' && topo.aspa !== '`') {
        pilha.push({ aspa: '$', chaves: 0 });
        v.push({ t: '${', p: '${', tipo: 'o', de: i, linha: false });
        i += 2;
      } else i++;
    } else if (c === ' ' || c === '\t' || c === '\r') i++;
    else if (c === '/' && texto[i + 1] === '/') {
      const f = texto.indexOf('\n', i);
      i = f < 0 ? texto.length : f;
    } else if (c === '/' && texto[i + 1] === '*') {
      let n = 0;
      do {
        if (texto.startsWith('/*', i)) (n++, (i += 2));
        else if (texto.startsWith('*/', i)) (n--, (i += 2));
        else i++;
      } while (n > 0 && i < texto.length);
    } else if (c === '"' || c === "'" || c === '`') {
      const aspa = c !== '`' && texto.startsWith(c + c + c, i) ? c + c + c : c;
      v.push({ t: c, p: c, tipo: 'v', de: i, linha });
      linha = false;
      pilha.push({ aspa, chaves: 0 });
      i += aspa.length;
    } else if (topo && c === '}' && topo.chaves === 0) {
      pilha.pop();
      v.push({ t: '}$', p: '}$', tipo: 'v', de: i, linha: false });
      i++;
    } else {
      if (topo) topo.chaves += c === '{' ? 1 : c === '}' ? -1 : 0;
      const k = texto.charCodeAt(i);
      // quase todo sinal tem uma letra só: a expressão regular fica para os outros
      if (SOZINHOS.has(c)) por('o', c);
      else {
        const re = k > 47 && k < 58 ? RE_NUMERO : letraSimples(k) || k > 127 ? RE_NOME : RE_SINAL;
        let f = i;
        let maiuscula = false;
        if (re === RE_NOME)
          for (let l = k; letraSimples(l); l = texto.charCodeAt(++f)) if (l > 64 && l < 91) maiuscula = true;
        // um nome sem acento é lido letra a letra
        if (f > i && !(texto.charCodeAt(f) > 127)) por('n', texto.slice(i, f), !maiuscula);
        else {
          re.lastIndex = i;
          const m = re.exec(texto);
          por(!m || re === RE_SINAL ? 'o' : re === RE_NOME ? 'n' : 'v', m?.[0] ?? c);
        }
      }
    }
  }
  return v;
}

/** Letra sem acento, algarismo ou `_`. */
const letraSimples = (k: number) => (k > 96 && k < 123) || (k > 64 && k < 91) || (k > 47 && k < 58) || k === 95;

const SOZINHOS = new Set([...'(){}[];,:@#']);

// ----- o lugar do cursor ----------------------------------------------------------------------------

/** O que uma chave aberta contém. */
type Bloco = 'classe' | 'funcao' | 'laco' | 'se' | 'escolha' | 'tente' | 'pegue' | 'bloco' | 'valor' | 'padrao';

const PALAVRAS_DE_VALOR = new Set(['verdadeiro', 'falso', 'nulo', 'isto', 'super']);
/** Palavras da linguagem que não terminam uma expressão. */
const RESERVADAS = new Set(
  ('var variavel const constante fixo funcao retorna retornar se senao enquanto fazer faca repita repetir ate para em escolha escolher caso padrao sustar continua continuar e ou nao contem ' +
    'assercao classe interface enumeracao registro extensao mescla novo herda implementa construtor publico privado protegido estatico abstrata abstrato operador tente tentar pegue pegar ' +
    'finalmente falhar tendo importar exportar tarefa aguardar paralelo produzir entao fimse fimpara fimenquanto fimescolha outrocaso e').split(' '),
);
const CORPOS = new Set(['classe', 'interface', 'registro', 'enumeracao', 'extensao', 'mescla']);

/** No começo da linha, estas palavras sempre começam uma instrução. */
const COMECA_LINHA = new Set(['var', 'const', 'retorna', 'classe', 'enquanto', 'importar', 'interface', 'registro', 'enumeracao', 'sustar', 'continua', 'tente', 'escolha', 'exportar']);

/** Na linha de baixo, continuam a frase de cima. */
const SEGUEM = new Set(['e', 'ou', 'herda', 'implementa', 'mescla']);
/** Sem chave depois, abrem um bloco no estilo do VisuAlg. */
const ABREM = new Set(['entao', 'faca', 'fazer', 'repita', 'senao', 'outrocaso']);

export interface Contexto {
  /** `inicio` de instrução, `valor` (cabe uma expressão), `depois` de um valor, `membro` depois do ponto ou `tipo`. */
  lugar: 'inicio' | 'valor' | 'depois' | 'membro' | 'tipo' | 'corpo';
  /** O que pesa cada palavra da linguagem; a que não está aqui não cabe. */
  palavras: Map<string, number>;
  /** O pedaço logo antes e, depois do ponto, o objeto. */
  antes: string;
  /** Blocos abertos, de dentro para fora. */
  blocos: Bloco[];
  /** Depois de `novo`, `herda`...: só classes. */
  soClasses?: boolean;
  /** Logo depois da chave de um `escolha`: só `caso` e `padrao`. */
  soPalavras?: boolean;
  /** O nome da função ou do método em volta. */
  funcao?: string;
}

const mapa = (o: Record<string, number>) => new Map(Object.entries(o));

function blocoDe(cab: Pedaco[], fora: Bloco | undefined): Bloco {
  const um = cab[0]?.p;
  const ultimo = cab[cab.length - 1];
  if (!cab.length) return 'bloco';
  if (ultimo.t === '=>') return 'funcao';
  if (cab.slice(0, 5).some((c) => CORPOS.has(c.p) && c.tipo === 'n') && um !== 'importar') return 'classe';
  if (um === 'importar') return 'padrao';
  if (cab.some((c) => c.p === 'funcao') || ['construtor', 'obter', 'definir', 'operador'].includes(um)) return 'funcao';
  if (ultimo.tipo === 'o' && !/^[)\]>?]$/.test(ultimo.t)) return 'valor';
  if (['retorna', 'em', 'e', 'ou'].includes(ultimo.p)) return 'valor';
  if (um === 'para' || um === 'enquanto' || um === 'repita' || um === 'faca' || um === 'fazer') return 'laco';
  if (um === 'se' || um === 'senao') return 'se';
  if (cab.some((c) => c.p === 'escolha')) return 'escolha';
  if (um === 'tente') return 'tente';
  if (um === 'pegue' || um === 'finalmente') return 'pegue';
  if (fora === 'classe') return 'funcao';
  // `x = se c {` e `se c { 1 } senao {`: o bloco é um valor
  if (cab.some((c) => c.p === 'se' || c.p === 'senao')) return 'valor';
  return 'bloco';
}

/** Também podem ser nomes, mas depois de um valor ligam as partes da frase: `para i de`, `10 passo`. */
const LIGAM = new Set(['de', 'passo', 'como']);

/** Termina uma expressão: depois dele só cabe um operador, uma palavra que liga ou um sinal. */
const terminaValor = (c: Pedaco, anterior: Pedaco | undefined): boolean =>
  c.tipo === 'v' ||
  (c.tipo === 'n' && !(LIGAM.has(c.p) && anterior && (anterior.tipo === 'v' || /^[\p{L}_)\]}]/u.test(anterior.t)) && !RESERVADAS.has(anterior.p)) && (!RESERVADAS.has(c.p) || anterior?.t === '.' || anterior?.t === '?.' || PALAVRAS_DE_VALOR.has(c.p))) ||
  /^(?:[)\]}!]|\+\+|--)$/.test(c.t);

/** Há um parêntese aberto e a linha de cima acabou num valor: faltou fechar. */
const topoAberto = (a: { c: string }[]) => a.length > 0 && a[a.length - 1].c !== '{';

/**
 * Onde o cursor está, pelos pedaços antes dele. `sugerido` é o lugar que o editor já
 * conhece (depois de `:`, no corpo de uma classe).
 */
export function contextoDe(v: Pedaco[], sugerido: string, novaLinha: boolean, texto = ''): Contexto {
  const abertos: { c: string; i: number; inicio: number; bloco?: Bloco }[] = [];
  let inicio = 0;
  let fechado: { bloco?: Bloco; cab: Pedaco[] } | undefined;
  const soltarParenteses = () => {
    while (abertos.length && abertos[abertos.length - 1].c !== '{') abertos.pop();
  };
  for (let i = 0; i < v.length; i++) {
    const c = v[i];
    // uma linha que ficou pela metade não estraga as de baixo
    // `linhas: para i de 1 ate 3`: o nome do laço não é o começo da frase
    if ((c.p === 'para' || c.p === 'enquanto') && v[i - 1]?.t === ':' && i - 2 === inicio) inicio = i;
    if (c.linha && (COMECA_LINHA.has(c.p) || (c.p === 'para' && !/^[(,[]$/.test(v[i - 1]?.t ?? '')))) {
      soltarParenteses();
      inicio = i;
    }
    if (c.linha && c.tipo === 'n' && topoAberto(abertos) && terminaValor(v[i - 1], v[i - 2]) && !SEGUEM.has(c.p)) {
      soltarParenteses();
      inicio = i;
    }
    if (c.t === ';' && abertos.length && v[inicio]?.p !== 'para') soltarParenteses();
    // uma linha nova fora de parênteses que vem depois de um valor começa outra instrução
    const topo = abertos[abertos.length - 1];
    if (c.linha && i > inicio && c.tipo === 'n' && (!topo || topo.c === '{') && terminaValor(v[i - 1], v[i - 2]) && !SEGUEM.has(c.p)) inicio = i;
    if (c.tipo === 'v') continue;
    if (c.tipo === 'n') {
      if (v[i + 1]?.t !== '{' && ABREM.has(c.p) && (c.p !== 'senao' || c.linha)) inicio = i + 1;
      continue;
    }
    if (c.t === '(' || c.t === '[') abertos.push({ c: c.t, i, inicio });
    else if (c.t === '{') {
      const fora = abertos[abertos.length - 1];
      const cab = v.slice(inicio, i);
      // `mapear(v, funcao(x) {`: o corpo de uma função no meio da chamada é código
      const naChamada = fora && fora.c !== '{' ? v.slice(fora.i, i) : [];
      const bloco =
        naChamada.length && !naChamada.some((x) => x.p === 'funcao') && v[i - 1]?.t !== '=>' && !cab.some((x) => x.p === 'se' || x.p === 'senao')
          ? 'valor'
          : blocoDe(cab, abertos.filter((a) => a.c === '{').pop()?.bloco);
      abertos.push({ c: '{', i, inicio, bloco });
      if (bloco !== 'valor' && bloco !== 'padrao') inicio = i + 1;
    } else if (c.t === ')' || c.t === ']') {
      if (topo && topo.c !== '{') abertos.pop();
    } else if (c.t === '}') {
      let a = abertos.pop();
      while (a && a.c !== '{') a = abertos.pop();
      if (a) {
        fechado = { bloco: a.bloco, cab: v.slice(a.inicio, a.i) };
        inicio = a.bloco === 'valor' || a.bloco === 'padrao' ? a.inicio : i + 1;
      }
    } else if (c.t === ';' && (!topo || topo.c === '{')) inicio = i + 1;
    else if (c.t === ':' && (!topo || topo.c === '{') && topo?.bloco !== 'valor' && ['caso', 'padrao', 'outrocaso'].includes(v[inicio]?.p) && !v.slice(inicio, i).some((x) => x.t === '?')) inicio = i + 1;
  }
  const topo = abertos[abertos.length - 1];
  const p = v[v.length - 1];
  const antes = p?.t === '.' || p?.t === '?.' ? `${v[v.length - 2]?.t ?? ''}.` : (p?.p ?? '');
  const blocos = abertos.filter((a) => a.bloco).map((a) => a.bloco!).reverse();
  const daFuncao = abertos.filter((a) => a.bloco === 'funcao').pop();
  const cabFuncao = daFuncao ? v.slice(daFuncao.inicio, daFuncao.i) : [];
  const funcao = cabFuncao[cabFuncao.findIndex((c) => c.t === '(') - 1]?.t;
  const base = { antes, blocos, funcao };
  if (p?.t === '.' || p?.t === '?.') return { ...base, lugar: 'membro', palavras: new Map() };
  if (sugerido === 'tipo') return { ...base, lugar: 'tipo', palavras: mapa({ funcao: 0.5 }) };
  if (sugerido === 'membro') return { ...base, lugar: 'corpo', palavras: palavrasDoCorpo(v, inicio) };
  const cab = v.slice(inicio);
  const emBloco = !topo || topo.c === '{';
  if (emBloco && topo?.bloco !== 'valor' && topo?.bloco !== 'padrao' && (cab.length === 0 || (novaLinha && terminaValor(p, v[v.length - 2]))))
    return { ...base, lugar: 'inicio', soPalavras: topo?.bloco === 'escolha' && p?.t === '{', palavras: palavrasDoInicio(v, blocos, novaLinha && p?.t !== '}' ? undefined : fechado, p, novaLinha, texto) };
  if (cab.length === 1 && ['senao', 'exportar'].includes(p.p)) return { ...base, lugar: 'inicio', palavras: p.p === 'senao' ? mapa({ se: 5 }) : mapa({ funcao: 5, classe: 3, var: 0.5, const: 1, registro: 1, interface: 1, enumeracao: 1 }) };
  if (cab.length === 1 && p.p === 'substituir') return { ...base, lugar: 'inicio', palavras: mapa({ var: 5, funcao: 5 }) };
  const depois = !!p && terminaValor(p, v[v.length - 2]);
  const cx: Contexto = depois
    ? { ...base, lugar: 'depois', palavras: palavrasDepois(cab, topo?.c, fechado) }
    : { ...base, lugar: 'valor', palavras: palavrasDoValor(p?.p ?? '', cab, topo?.c, blocos), soClasses: ['novo', 'herda', 'implementa', 'mescla'].includes(p?.p) };
  // na linha de baixo pode ser o resto da frase ou uma instrução nova, com a de cima pela metade
  if (novaLinha && (emBloco || !/^[,([{]$/.test(p?.t ?? '')) && topo?.bloco !== 'valor' && topo?.bloco !== 'padrao' && topo?.c !== '[') {
    const inicios = palavrasDoInicio(v, blocos, undefined, p, true, texto);
    const palavras = new Map(cx.palavras);
    for (const [k, x] of inicios) palavras.set(k, Math.max(x, palavras.get(k) ?? 0));
    return { ...base, lugar: 'inicio', palavras };
  }
  return cx;
}

function palavrasDoCorpo(v: Pedaco[], inicio: number) {
  const ja = new Set(v.slice(inicio).map((c) => c.p));
  const m = mapa({ construtor: 4, privado: 6, publico: 1, protegido: 1, estatico: 2, abstrato: 1, obter: 1.5, definir: 0.8, operador: 0.8, final: 0.3, const: 0.3, var: 0.3, classe: 0.2, enumeracao: 0.2, registro: 0.1, interface: 0.1 });
  if (['privado', 'publico', 'protegido'].some((x) => ja.has(x))) for (const x of ['privado', 'publico', 'protegido']) m.delete(x);
  for (const x of ja) m.delete(x);
  return m;
}

function palavrasDoInicio(v: Pedaco[], blocos: Bloco[], fechado: { bloco?: Bloco; cab: Pedaco[] } | undefined, p: Pedaco | undefined, novaLinha: boolean, texto: string) {
  const funcao = blocos.includes('funcao');
  const metodo = funcao && blocos.includes('classe');
  const k = blocos.findIndex((b) => b === 'funcao' || b === 'classe');
  const perto = k < 0 ? blocos : blocos.slice(0, k);
  const laco = perto.includes('laco');
  const m = mapa({ escreva: 18, se: 12, var: 15, para: 8, enquanto: 4.5, const: 1, escolha: 1.2, tente: 0.6, falhar: 1, repita: 1.2, faca: 0.2, fazer: 0.2, assercao: 0.2, tendo: 0.05, paralelo: 0.05, aguardar: 0.05, medir: 0.05, tipo: 0.02 });
  if (funcao) {
    m.set('retorna', 14);
    m.set('produzir', 0.2);
    if (p?.t !== '{') m.set('falhar', 1.5);
  } else {
    m.set('funcao', 6);
    m.set('classe', 5);
    for (const [n, x] of [['interface', 1], ['registro', 0.9], ['enumeracao', 0.7], ['extensao', 0.1], ['mescla', 0.1], ['exportar', 0.8], ['modulo', 0.05], ['abstrata', 0.05]] as const) m.set(n, x);
    // o `importar` fica no alto do arquivo: sobe enquanto só há outros antes dele
    let i = 0;
    while (i < v.length && (v[i].p === 'importar' || v[i].t === '#' || !v[i].linha)) i++;
    m.set('importar', i === v.length ? 6 : 0.4);
  }
  if (metodo) {
    m.set('isto', 16);
    // a primeira linha do construtor da filha
    const cab = v.slice(0).reverse();
    const constr = cab.findIndex((c) => c.p === 'construtor');
    m.set('super', p?.t === '{' && constr >= 0 && !cab.slice(0, constr).some((c) => c.t === '{' && c !== p) ? 12 : 0.7);
  }
  if (laco) {
    // `se achou { sustar; }`
    const noSe = perto[0] === 'se' && p?.t === '{';
    m.set('sustar', noSe ? 14 : 1);
    m.set('continua', noSe ? 5 : 0.5);
  }
  if (perto.includes('escolha')) {
    if (perto[0] === 'escolha' && p?.t === '{') return mapa({ caso: 10, padrao: 1 });
    m.set('sustar', 0.6);
    // logo depois do `caso x:`, na mesma linha, vem o que ele faz
    if (novaLinha) (m.set('caso', 9), m.set('padrao', 5));
  }
  if (fechado && p?.t === '}') {
    const b = fechado.bloco;
    // na mesma linha do `}` quase sempre vem o resto da instrução
    const w = novaLinha ? 1 : 60;
    if (b === 'se' && !(fechado.cab[0]?.p === 'senao' && fechado.cab[1]?.p !== 'se')) {
      m.set('senao', 3 * w);
      // `} se` na mesma linha é o `senao` a caminho
      if (!novaLinha) m.delete('se');
    }
    if (b === 'tente' || (b === 'pegue' && fechado.cab[0]?.p !== 'finalmente')) {
      m.set('pegue', (b === 'tente' ? 6 : 1) * w);
      m.set('finalmente', (b === 'tente' ? 1 : 2) * w);
    }
    if (fechado.cab[0]?.p === 'senao' && v.some((c) => c.p === 'tente')) m.set('finalmente', w);
    if (b === 'laco' && fechado.cab[0]?.p === 'repita') m.set('ate', 20 * w);
    if (b === 'laco' && ['faca', 'fazer'].includes(fechado.cab[0]?.p)) m.set('enquanto', 20 * w);
  }
  // o estilo do VisuAlg, com `entao` e `faca` em vez de chaves
  if (/(?:ent[aã]o|fa[cç]a|repita)\s*(?:\/\/.*)?\n|escolha [^{\n]*\n/i.test(texto)) {
    const conta = (a: string) => v.filter((c) => c.p === a).length;
    if (conta('entao') > conta('fimse')) (m.set('fimse', 6), m.set('senao', 4));
    const cabecas = v.filter((c, i) => c.p === 'faca' && v[i + 1]?.t !== '{' && !c.linha);
    if (cabecas.length > conta('fimpara') + conta('fimenquanto')) (m.set('fimpara', 6), m.set('fimenquanto', 4));
    if (conta('repita') > 0) m.set('ate', 5);
    if (conta('escolha') > conta('fimescolha')) (m.set('fimescolha', 2), m.set('caso', 9), m.set('outrocaso', 5));
  }
  return m;
}

function palavrasDoValor(p: string, cab: Pedaco[], topo: string | undefined, blocos: Bloco[]) {
  const metodo = blocos.includes('classe') && blocos.includes('funcao');
  if (['novo', 'herda', 'implementa', 'mescla'].includes(p)) return new Map();
  if (cab[0]?.p === 'importar') return mapa({ tudo: 0.3 });
  if (p === 'caso' || (cab[0]?.p === 'caso' && !topo?.match(/[([]/))) return mapa({ verdadeiro: 1, falso: 1, nulo: 0.8 });
  const m = mapa({ novo: 2, verdadeiro: 1, falso: 1, nulo: 1.2, nao: 0.6, funcao: 0.3, se: 0.5, escolha: 0.05, aguardar: 0.05, tarefa: 0.05, tipo: 0.02, para: 0.02, medir: 0.02 });
  if (metodo) (m.set('isto', 14), m.set('super', 1.2));
  if (p === '=') (m.set('novo', 8), m.set('se', 1), m.set('verdadeiro', 1.5), m.set('falso', 2), m.set('nulo', 2), m.set('leia', 6));
  else if (p === 'retorna') (m.set('novo', 2.5), m.set('verdadeiro', 4), m.set('falso', 4), m.set('nulo', 2.5));
  else if (p === '==' || p === '!=') (m.set('nulo', 9), m.set('verdadeiro', 0.5), m.set('falso', 0.5), m.set('novo', 0.1), m.set('nao', 0.02));
  else if (['se', 'enquanto', 'e', 'ou'].includes(p)) (m.set('nao', 5), m.set('novo', 0.02), m.set('se', 0.01), m.set('var', 0.3), m.set('nulo', 0.1), m.set('verdadeiro', p === 'enquanto' ? 3 : 0.2));
  else if (p === 'nao') (m.set('em', 0.5), m.set('contem', 0.5), m.set('novo', 0.02));
  else if (p === 'falhar') (m.set('novo', 60), m.set('isto', 0.2));
  else if (/^(?:[-+*/%<>]|<=|>=|\*\*|\.\.=?)$/.test(p)) (m.set('novo', 0.1), m.set('verdadeiro', 0.01), m.set('falso', 0.01), m.set('nulo', 0.02), m.set('nao', 0.01), m.set('funcao', 0.01));
  else if (p === 'escolha' || p === 'em' || p === 'ate' || p === 'de' || p === 'passo') (m.set('novo', 0.05), m.set('nulo', 0.01), m.set('verdadeiro', p === 'escolha' ? 0.5 : 0.01), m.set('falso', 0.01), m.set('nao', 0.05));
  return m;
}

/** Depois de um valor, na mesma instrução: o que a frase ainda espera. */
function palavrasDepois(cab: Pedaco[], topo: string | undefined, fechado: { bloco?: Bloco; cab: Pedaco[] } | undefined) {
  const um = cab[0]?.p;
  const tem = (x: string) => cab.some((c) => c.p === x);
  const ultimo = cab[cab.length - 1];
  if (um === 'importar') return tem('de') ? mapa({ como: 0.5 }) : tem('{') && ultimo?.t !== '}' ? mapa({ como: 1 }) : tem('{') ? mapa({ de: 9 }) : ultimo?.p === 'tudo' ? mapa({ como: 9 }) : tem('tudo') ? mapa({ de: 9 }) : mapa({ como: 5, de: 3 });
  const corpo = cab.slice(0, 5).find((c) => CORPOS.has(c.p))?.p;
  if (corpo && topo !== '(') {
    const m = mapa({ herda: 6, implementa: 5, mescla: 0.3 });
    if (corpo === 'registro' || corpo === 'enumeracao') m.delete('herda');
    if (corpo === 'interface') m.delete('implementa');
    for (const c of cab) m.delete(c.p);
    return m;
  }
  if (um === 'para' && (!topo || topo === '{')) {
    if (!tem('em') && !tem('de')) return cab[1]?.p === 'cada' ? mapa({ em: 20, de: 0.3 }) : mapa({ de: 10, em: 8 });
    if (tem('de') && !tem('em')) {
      if (!tem('ate')) return mapa({ ate: 30 });
      return tem('passo') ? mapa({ faca: 3 }) : mapa({ passo: 6, faca: 2 });
    }
    return mapa({ faca: 2, passo: 0.3 });
  }
  const m = mapa({ e: 6, ou: 4, em: 1, contem: 0.5, 'é': 0.6, nao: 0.4, como: 0.02 });
  if (um === 'se' && !topo?.match(/[([]/)) m.set('entao', 0.7);
  if (um === 'enquanto' && !topo?.match(/[([]/)) m.set('faca', 0.7);
  if (ultimo?.p === 'tipo') m.set('de', 3);
  if (um === 'pegue' && ultimo?.t === ')') return mapa({ quando: 5 });
  if (um === 'tendo') m.set('como', 9);
  if (um === 'contar') m.set('para', 9);
  if (cab.some((c) => c.t === '..' || c.t === '..=')) m.set('passo', 2);
  if (ultimo?.t === '}' && fechado?.cab.some((c) => c.p === 'se')) m.set('senao', 60);
  if (topo === '[' || topo === '{') {
    // compreensão: [n * n para cada n em lista se n > 0]
    let i = cab.length - 1;
    for (let n = 0; i >= 0; i--) {
      if (/^[)\]}]$/.test(cab[i].t)) n++;
      else if (/^[([{]$/.test(cab[i].t) && n-- === 0) break;
    }
    const dentro = cab.slice(i + 1);
    const para = dentro.some((c) => c.p === 'para');
    if (!para) m.set('para', 3);
    else if (!dentro.some((c) => c.p === 'em')) return mapa({ em: 30 });
    else m.set('se', 4);
  }
  return m;
}

// ----- o que costuma vir ----------------------------------------------------------------------------

/** Funções da biblioteca, pela frequência com que um iniciante as usa. */
const FUNCOES: Record<string, number> = {
  escreva: 8, tamanho: 4, leia: 3, texto: 2, inteiro: 2, real: 1.6, aleatorio: 0.8, arredondar: 0.8, raiz: 0.8, maximo: 0.8, minimo: 0.8, formatar: 0.7, absoluto: 0.6, potencia: 0.4, somar: 0.6, vetor: 0.8,
  ordenado: 0.4, ordenar: 0.4, mapear: 0.4, filtrar: 0.4, reduzir: 0.2, algum: 0.2, todos: 0.2, enumerar: 0.3, clonar: 0.2, matematica: 0.6, tempo: 0.3, conjunto: 0.3, dicionario: 0.2, caractere: 0.3, intervalo: 0.1, inverter: 0.2,
};
/** Métodos da biblioteca. */
const METODOS: Record<string, number> = {
  tamanho: 10, adicionar: 10, remover: 4, removerUltimo: 3, removerPrimeiro: 2, removerEm: 2, inserir: 2.5, vazio: 4, contem: 5, dividir: 4, maiusculo: 3, minusculo: 3, mapear: 4, filtrar: 4, ordenar: 3, juntar: 4, chaves: 2, valores: 2, obter: 2, aparar: 2, substituir: 2, inverter: 1.5,
  fatiar: 1.5, somar: 2, encontrar: 1.5, caracteres: 1.5, ultimo: 1.5, primeiro: 1.5, reduzir: 1.5, pares: 1.5, paraCada: 1, construtor: 12, mensagem: 6, limpar: 1, trocar: 2, inteiro: 6, real: 5, texto: 2, escolher: 2, embaralhar: 1.5, raiz: 2, pi: 2,
};
const TIPOS: Record<string, number> = { inteiro: 14, texto: 10, real: 8, logico: 6, vazio: 1.5, caractere: 1, dicionario: 1, conjunto: 0.6, qualquer: 0.3, int: 0.4, double: 0.2, long: 0.1, float: 0.1 };

/** Trechos que começam pela mesma palavra ficam sempre nesta ordem. */
const DO_TRECHO: Record<string, number> = { 'para de ate': 0.6, 'para cada': 0.4, 'se senao': 0.2 };

/** Quanto cabe a cada família quando nada a favorece: nomes do programa e nomes prontos. */
const DOS_NOMES = { inicio: 16, valor: 45, depois: 0, membro: 30, tipo: 14, corpo: 12 };

interface Uso {
  /** Tudo o que apareceu, e só o que apareceu no mesmo lugar da frase. */
  perto: number;
  igual: number;
  /** Declarada e ainda não usada: `para cada nota em notas {` pede `nota` logo adiante. */
  nova: boolean;
}

const DECLARAM = new Set(['var', 'const', 'cada', 'para']);

/** Quantos pedaços para trás ainda contam. */
const MEMORIA = 1600;

/** Quanto vale cada sinal de que é este o nome que vem agora. */
export const SINAIS = {
  /** Por pedaço igual antes dele, numa frase parecida já escrita: `dy = centros[i].1 - ` depois de `dx = ...`. */
  frase: 2.4,
  /** O próprio nome que recebe o valor: `menor = minimo(menor, `, `isto.nome = nome`. */
  recebe: 1.3,
  mesmoCampo: 12,
  /** O nome do parâmetro daquele lugar: `novo Parada(km, altura`. */
  parametro: 8,
  /** Já apareceu nesta conta, e quase nunca se repete: `prova1 + prova2`. */
  repetido: 0.45,
  /** Declarado logo depois do último que apareceu na conta. */
  seguinte: 3,
  /** O texto ao lado fala dele: `escreva("total:", total)`. */
  falado: 5,
  /** Dentro do laço, a variável que o espera do lado de fora: `var soma = 0;`. */
  acumula: 3,
  /** Função declarada e ainda não chamada, no programa principal. */
  semUso: 5,
  /** Atributo ou método que ninguém usou, depois do ponto. */
  membroSemUso: 1.7,
  /** No construtor, o atributo com o nome de um parâmetro; e o que já recebeu valor. */
  doConstrutor: 3,
  jaRecebeu: 0.04,
  /** Recebeu valor na instrução de cima: quase sempre é usado logo. */
  acabouDeReceber: 1.5,
  /** Está na condição do bloco de agora: `se x < menor {` pede `menor = x`. */
  daCondicao: 3,
  /** O mesmo, no valor. */
  daCondicaoNoValor: 2,
  /** Declarada e ainda não usada. */
  nova: 2.5,
  /** Quanto pesa o que está a poucos pedaços, a uma tela, e em qualquer lugar. */
  colado: 0.7,
  perto: 0.5,
  longe: 0.02,
  /** Quantos pedaços são "colado". */
  alcance: 35,
  /** O mesmo lugar da frase vale mais. */
  mesmoLugar: 4,
  /** Quanto o que já foi escrito decide, contra o que costuma vir. */
  escrito: 0.72,
  /** Os nomes do programa no começo de uma instrução e no meio de uma conta. */
  nomesNoInicio: 40,
  nomesNoValor: 55,
};

/** Até onde uma frase parecida é comparada. */
const FRASE = 8;

/** Quantos pedaços antes de `i` são iguais aos últimos escritos (um número vale por outro). */
function frasesIguais(v: Pedaco[], i: number, fim: Pedaco[]) {
  let n = 0;
  while (n < FRASE && i - 1 - n >= 0 && fim.length - 1 - n >= 0) {
    const a = v[i - 1 - n];
    const b = fim[fim.length - 1 - n];
    if (a.tipo !== b.tipo || (a.tipo !== 'v' && a.p !== b.p)) break;
    n++;
  }
  return n;
}

/** Os nomes que a instrução do cursor torna mais prováveis, ou menos, e por quanto. */
function daInstrucao(v: Pedaco[], cx: Contexto): Map<string, number> {
  const m = new Map<string, number>();
  const vezes = (nome: string, x: number) => m.set(nome, (m.get(nome) ?? 1) * x);
  if (cx.lugar === 'inicio') {
    for (const n of daCondicao(v, true)) vezes(n, SINAIS.daCondicao);
    if (cx.blocos.includes('laco')) for (const n of acumuladores(v)) vezes(n, SINAIS.acumula);
  } else if (cx.lugar === 'membro' && cx.antes === 'isto.' && cx.funcao === 'construtor') doConstrutor(v, vezes);
  if ((cx.lugar === 'inicio' || cx.lugar === 'valor') && !cx.blocos.includes('funcao'))
    for (const n of semUso(v)) vezes(n, SINAIS.semUso);
  if (cx.lugar === 'membro') for (const n of membrosSemUso(v)) vezes(n, SINAIS.membroSemUso);
  if (cx.lugar !== 'valor') return m;
  for (const n of daCondicao(v, false)) vezes(n, SINAIS.daCondicaoNoValor);
  const recebeu = daInstrucaoDeCima(v);
  if (recebeu) vezes(recebeu, SINAIS.acabouDeReceber);
  // o começo da instrução, e o `(` mais de dentro ainda aberto
  let i = v.length - 1;
  let fundo = 0;
  let chamada = -1;
  let argumento = 0;
  for (; i >= 0; i--) {
    const c = v[i];
    if (c.t === ')' || c.t === ']' || c.t === '}') fundo++;
    else if (c.t === '(' || c.t === '[' || c.t === '{') {
      if (fundo === 0 && c.t === '{') break;
      if (fundo === 0 && chamada < 0) chamada = c.t === '(' ? i : -2;
      if (fundo > 0) fundo--;
    } else if (c.t === ';' && fundo === 0) break;
    else if (c.t === ',' && fundo === 0 && chamada === -1) argumento++;
    if (c.linha && fundo === 0 && chamada === -1) {
      i--;
      break;
    }
  }
  const inicio = i + 1;
  const frase = v.slice(inicio);
  const igual = frase.findIndex((c) => /^(?:[-+*/%]|\*\*)?=$/.test(c.t));
  const simples = (k: number) => frase[k]?.tipo === 'n' && frase[k - 1]?.t !== '.' && frase[k + 1]?.t !== '.' && frase[k + 1]?.t !== '(';
  if (igual > 0 && frase[igual].t === '=') {
    const alvo = frase[igual - 1];
    if (frase[igual - 2]?.t === '.' && frase[igual - 3]?.p === 'isto') {
      if (igual === frase.length - 1) vezes(alvo.t, SINAIS.mesmoCampo);
    } else if (igual === 1) vezes(alvo.t, SINAIS.recebe);
  }
  // o parâmetro que está sendo preenchido
  if (chamada > 0 && v[chamada - 1].tipo === 'n') {
    const nome = v[chamada - 1].t;
    for (let k = v.length - 1; k > 0; k--) {
      if (v[k].t !== '(' || k === chamada) continue;
      const eh = (v[k - 1].t === nome && v[k - 2]?.p === 'funcao') || (v[k - 1].p === 'construtor' && classeEmVolta(v, k) === nome) || (v[k - 1].t === nome && v[k - 1].linha && v[chamada - 2]?.t === '.');
      if (!eh) continue;
      let n = 0;
      let dentro = 0;
      for (let j = k + 1; j < v.length; j++) {
        const t = v[j].t;
        if (dentro === 0 && n === argumento && v[j].tipo === 'n') {
          vezes(v[j].t, SINAIS.parametro);
          break;
        }
        if (/^[([{<]$/.test(t)) dentro++;
        else if (t === ')' && dentro === 0) break;
        else if (/^[)\]}>]$/.test(t)) dentro--;
        else if (t === ',' && dentro === 0) n++;
      }
      break;
    }
  }
  // o que já entrou na conta sai da frente, e entra o declarado logo depois dele
  const conta = frase.slice(igual > 0 ? igual + 1 : 0);
  let ultimo = '';
  conta.forEach((_, k) => {
    if (simples(k + (igual > 0 ? igual + 1 : 0)) && !RESERVADAS.has(conta[k].p)) {
      if (conta[k].t !== ultimo) vezes(conta[k].t, m.has(conta[k].t) ? 1 : SINAIS.repetido);
      ultimo = conta[k].t;
    }
  });
  if (ultimo) {
    // só se os dois nasceram do mesmo jeito: `var a = 1; var b = 2;`, `(x: real, y: real)`
    const jeito = (k: number) => `${v[k + 1]?.t} ${v[k + 2]?.tipo === 'v' ? '1' : v[k + 2]?.t}`;
    const declarados = v.map((_, k) => k).filter((k) => v[k].tipo === 'n' && ehDeclarado(v, k));
    const k = declarados.findLastIndex((d) => v[d].t === ultimo);
    const [este, outro] = [declarados[k], declarados[k + 1]];
    if (k >= 0 && outro !== undefined && v[outro].t !== ultimo && jeito(este) === jeito(outro)) vezes(v[outro].t, SINAIS.seguinte);
  }
  return m;
}

/** O nome de `var x`, `var a, b`, `para cada x` ou de um parâmetro `x: tipo`. */
function ehDeclarado(v: Pedaco[], k: number) {
  const a = v[k - 1];
  if (!a) return false;
  if (DECLARAM.has(a.p) && a.tipo === 'n' && !RESERVADAS.has(v[k].p)) return true;
  return (a.t === '(' || a.t === ',') && v[k + 1]?.t === ':';
}

/**
 * Os nomes da condição do `se` ou `enquanto` de agora. Só na primeira instrução do `se`; no
 * `enquanto`, até o bloco dar um valor novo a eles (é o que faz o laço terminar).
 */
function daCondicao(v: Pedaco[], noInicio: boolean) {
  let fundo = 0;
  let i = v.length - 1;
  let instrucoes = 0;
  for (; i >= 0; i--) {
    if (v[i].t === '}') fundo++;
    else if (v[i].t === '{' && fundo-- === 0) break;
    else if (v[i].t === ';' && fundo === 0) instrucoes++;
  }
  let j = i - 1;
  while (j >= 0 && v[j].p !== 'se' && v[j].p !== 'enquanto' && !/^[;{}]$/.test(v[j].t)) j--;
  const laco = v[j]?.p === 'enquanto';
  if (j < 0 || (v[j].p !== 'se' && !laco) || (instrucoes > 0 && !(laco && noInicio))) return [];
  const nomes = new Set<string>();
  for (let k = j + 1; k < i; k++) if (v[k].tipo === 'n' && v[k - 1].t !== '.' && v[k + 1].t !== '(' && !RESERVADAS.has(v[k].p)) nomes.add(v[k].t);
  for (let k = i; k < v.length - 1; k++) if (/^[-+*/%]?=$/.test(v[k + 1].t)) nomes.delete(v[k].t);
  return nomes;
}

/** `total` depois de `total = total + x;` ou de `var total = 0;`. */
function daInstrucaoDeCima(v: Pedaco[]) {
  let i = v.length - 1;
  while (i >= 0 && !/^[;{}]$/.test(v[i].t)) i--;
  if (v[i]?.t !== ';') return '';
  let j = i - 1;
  while (j > 0 && !/^[;{}]$/.test(v[j - 1].t)) j--;
  if (v[j]?.p === 'var' || v[j]?.p === 'const') j++;
  return v[j]?.tipo === 'n' && /^(?:[-+*/%]|\*\*)?=$/.test(v[j + 1]?.t ?? '') ? v[j].t : '';
}

/** Declaradas com `var` antes do laço de agora e sem receber valor dentro dele. */
function acumuladores(v: Pedaco[]) {
  let fundo = 0;
  let abre = -1;
  for (let i = v.length - 1; i >= 0 && abre < 0; i--) {
    if (v[i].t === '}') fundo++;
    else if (v[i].t === '{') {
      if (fundo > 0) fundo--;
      else for (let j = i - 1; j >= 0 && !/^[;{}]$/.test(v[j].t) && abre < 0; j--) if (v[j].p === 'para' || v[j].p === 'enquanto' || v[j].p === 'repita') abre = j;
    }
  }
  if (abre < 0) return [];
  const nomes = new Set<string>();
  for (let i = Math.max(1, abre - 200); i < abre; i++) if (v[i - 1].p === 'var' && v[i].tipo === 'n') nomes.add(v[i].t);
  for (let i = abre; i < v.length; i++) if (v[i].linha) nomes.delete(v[i].t);
  return nomes;
}

/** Funções declaradas que ninguém chamou ainda. */
function semUso(v: Pedaco[]) {
  const nomes = new Set<string>();
  for (let i = 1; i < v.length; i++) {
    if (v[i].tipo !== 'n') continue;
    if (v[i - 1].p === 'funcao') nomes.add(v[i].t);
    else if (v[i + 1]?.t === '(') nomes.delete(v[i].t);
  }
  return nomes;
}

/** Métodos e atributos escritos no corpo de uma classe que ainda não vieram depois de um ponto. */
function membrosSemUso(v: Pedaco[]) {
  const nomes = new Set<string>();
  const usados = new Set<string>();
  for (let i = 1; i < v.length; i++) {
    if (v[i].tipo !== 'n') continue;
    if (v[i - 1].t === '.') usados.add(v[i].t);
    else if ((v[i].linha || /^(?:privado|publico|protegido|estatico)$/.test(v[i - 1].p)) && /^[:(]$/.test(v[i + 1]?.t ?? '') && !RESERVADAS.has(v[i].p)) nomes.add(v[i].t);
  }
  for (const n of usados) nomes.delete(n);
  return nomes;
}

/** `isto.` no construtor: primeiro os atributos dos parâmetros que faltam guardar. */
function doConstrutor(v: Pedaco[], vezes: (nome: string, x: number) => void) {
  let i = v.length - 1;
  while (i > 0 && v[i].p !== 'construtor') i--;
  let j = i + 2;
  for (; j < v.length && v[j].t !== '{'; j++) if (v[j].tipo === 'n' && /^[(,]$/.test(v[j - 1].t)) vezes(v[j].t, SINAIS.doConstrutor);
  for (; j + 3 < v.length; j++) if (v[j].p === 'isto' && v[j + 1].t === '.' && v[j + 3].t === '=') vezes(v[j + 2].t, SINAIS.jaRecebeu);
}

/** As palavras dos textos entre aspas da linha do cursor, sem as que ligam uma frase. */
function falados(texto: string): string[] {
  const linha = texto.slice(texto.lastIndexOf('\n') + 1);
  if (!/["']/.test(linha)) return [];
  const ditas = [...linha.matchAll(/"([^"]*)(?:"|$)|'([^']*)'/g)].map((m) => m[1] ?? m[2]).join(' ');
  return (semAcento(ditas.replace(/\$\{[^}]*\}?/g, ' ')).match(/[a-z0-9]{3,}/g) ?? []).slice(-12);
}

/** `precoFinal` fala de `preco final`: quantas partes do nome aparecem nas palavras ditas. */
function falaDe(nome: string, ditas: string[]) {
  const partes = nome.replace(/([a-z0-9])([A-Z])/g, '$1 $2').split(/[ _]+/).map(semAcento).filter((x) => x.length > 2);
  if (!partes.length) return 0;
  // o plural e o singular contam: `notas` e `nota`
  const sim = (x: string) => ditas.some((d) => d === x || (Math.abs(d.length - x.length) <= 2 && (d.startsWith(x) || x.startsWith(d))));
  return partes.filter(sim).length / partes.length;
}

function classeEmVolta(v: Pedaco[], k: number) {
  let fundo = 0;
  for (let i = k; i > 0; i--) {
    if (v[i].t === '}') fundo++;
    else if (v[i].t === '{' && fundo-- === 0) {
      for (let j = i - 1; j >= 0 && !v[j].linha; j--) if (CORPOS.has(v[j].p)) return v[j + 1]?.t;
      if (CORPOS.has(v[i - 2]?.p)) return v[i - 1].t;
      for (let j = i - 1; j >= Math.max(0, i - 12); j--) if (CORPOS.has(v[j].p)) return v[j + 1]?.t;
      return undefined;
    }
  }
  return undefined;
}

/** O que o programa já escreveu, com mais peso para o que está perto e no mesmo lugar da frase. */
function usosDe(v: Pedaco[], depois: Pedaco[], cx: Contexto): { usos: Map<string, Uso>; soma: number } {
  const usos = new Map<string, Uso>();
  let soma = 0;
  const ver = (lista: Pedaco[], i: number, d: number, fator: number) => {
    const c = lista[i];
    if (c.tipo !== 'n') return;
    const a = lista[i - 1];
    const membro = a?.t === '.' || a?.t === '?.';
    if (membro !== (cx.lugar === 'membro')) return;
    const antes = membro ? `${lista[i - 2]?.t ?? ''}.` : (a?.p ?? '');
    // o nome de um tipo depois de `:` não diz nada sobre um valor, e o contrário também
    if (!membro && (antes === ':') !== (cx.lugar === 'tipo')) return;
    const comeco = !a || /^[;{}]$/.test(a.t) || c.linha;
    if (cx.lugar === 'inicio' && !comeco && RESERVADAS.has(c.p)) return;
    const mesmo = cx.lugar === 'inicio' ? comeco : antes === cx.antes;
    const iguais = mesmo && fator === 1 ? frasesIguais(lista, i, v) : 0;
    const w = fator * (SINAIS.colado * Math.exp(-d / SINAIS.alcance) + SINAIS.perto * Math.exp(-d / 200) + SINAIS.longe) * (mesmo ? SINAIS.mesmoLugar : cx.lugar === 'inicio' ? 0.5 : 1) * (1 + SINAIS.frase * Math.max(0, iguais - 1));
    const u = usos.get(c.t);
    if (u) {
      u.perto += w;
      if (mesmo) u.igual += w;
      u.nova = false;
    } else usos.set(c.t, { perto: w, igual: mesmo ? w : 0, nova: fator === 1 && DECLARAM.has(antes) });
    soma += w;
  };
  const n = v.length;
  for (let i = Math.max(1, n - MEMORIA); i < n; i++) ver(v, i, n - i, 1);
  for (let i = 1; i < Math.min(depois.length, MEMORIA / 4); i++) ver(depois, i, i + 20, 0.6);
  return { usos, soma };
}

export interface Candidato {
  rotulo: string;
  /** O tipo do CodeMirror: keyword, variable, function... */
  tipo: string;
  /** Grupo do servidor: 0 e 1 do tipo esperado, 2 local, 3 do arquivo, 4 biblioteca... */
  grupo: number;
  /** Já escolhido antes nesta máquina. */
  recente: number;
}

/** O peso de cada candidato: quanto maior, mais provável. Zero: não cabe aqui. */
export function pesador(texto: string, seguinte: string, sugerido: string): { cx: Contexto; peso: (c: Candidato) => number } {
  const v = pedacos(texto);
  const novaLinha = /(?:^|\n)[ \t]*$/.test(texto);
  const cx = contextoDe(v, sugerido, novaLinha, texto);
  const { usos, soma } = usosDe(v, pedacos(seguinte), cx);
  const instrucao = daInstrucao(v, cx);
  const ditas = cx.lugar === 'valor' || cx.lugar === 'membro' ? falados(texto) : [];
  const nomes = DOS_NOMES[cx.lugar];
  // num programa que mal começou, o que costuma vir conta mais do que o que já veio
  const fe = (SINAIS.escrito * soma) / (soma + 5);
  const peso = (c: Candidato) => {
    const palavra = c.tipo === 'keyword' || (c.tipo === 'constant' && PALAVRAS_DE_VALOR.has(semAcento(c.rotulo)));
    const chave = semAcento(c.rotulo.split(' ')[0]);
    const classe = c.tipo === 'class' || c.tipo === 'interface' || c.tipo === 'enum';
    let fixo: number;
    // argumento com nome: `separador:`
    if (c.rotulo.endsWith(':')) return (1 - fe) * 0.5;
    if (cx.antes === 'caso' && c.tipo === 'enum' && c.grupo === 0) return 20 - c.recente / 100;
    if (palavra && !cx.palavras.has(chave) && cx.lugar !== 'membro') return 0;
    if ((cx.lugar === 'depois' || cx.soPalavras) && !palavra) return 0;
    if (palavra && cx.lugar !== 'membro') {
      fixo = cx.palavras.get(chave)!;
    } else if (cx.lugar === 'membro') fixo = c.grupo >= 8 ? 0.02 : (METODOS[c.rotulo] ?? 1) + (c.tipo === 'property' ? 1.5 : 0);
    else if (cx.lugar === 'tipo') fixo = TIPOS[c.rotulo] ?? (c.grupo >= 4 ? 0.05 : 1.5);
    else if (cx.lugar === 'corpo') fixo = c.grupo === 0 ? 2 : 0.5;
    else {
      const biblioteca = c.grupo >= 4 || (c.tipo === 'function' && FUNCOES[c.rotulo] !== undefined);
      if (biblioteca) fixo = classe ? (cx.soClasses || cx.antes === 'falhar' ? (c.rotulo === 'ErroDeValor' ? 1.2 : /^Erro/.test(c.rotulo) ? 0.6 : 0.2) : 0.01) : (FUNCOES[c.rotulo] ?? 0.04) * (cx.lugar === 'inicio' ? (c.rotulo === 'escreva' ? 1 : 0.05) : c.rotulo === 'escreva' ? 0.02 : 1);
      else fixo = classe ? (cx.soClasses ? 6 : cx.lugar === 'inicio' ? 0.1 : 0.5) : c.tipo === 'function' ? 1.6 : c.grupo <= 2 ? 5 : 3;
      if (cx.palavras.has(c.rotulo)) fixo = Math.max(fixo, cx.palavras.get(c.rotulo)!);
    }
    if (c.recente) fixo *= 1 + c.recente / 12;
    const u = usos.get(c.rotulo) ?? usos.get(chave);
    // uma palavra da linguagem ou uma classe só conta pelo que veio no mesmo lugar da frase
    const usado = !u ? 0 : cx.lugar === 'valor' && (palavra || classe) ? u.igual : u.perto * (cx.lugar === 'inicio' && palavra ? 0.6 : 1);
    let p = (1 - fe) * fixo + (fe * nomesOuPalavras(cx, nomes) * usado) / (soma || 1);
    // o tipo que se espera ali: numa condição quase sempre vem uma comparação, então pesa menos
    const condicao = ['se', 'enquanto', 'e', 'ou', 'nao', 'ate'].includes(cx.antes);
    if (cx.lugar === 'valor' || cx.lugar === 'membro') p *= c.grupo === 0 ? (condicao ? 1.6 : 3) : c.grupo === 1 ? (condicao ? 1.2 : 1.7) : 1;
    if (u?.nova && !palavra) p *= SINAIS.nova;
    if (!palavra) p *= instrucao.get(c.rotulo) ?? 1;
    if (ditas.length && !palavra && c.grupo < 4) p *= 1 + (SINAIS.falado - 1) * falaDe(c.rotulo, ditas);
    // `super.` quase sempre chama o método que está sendo sobrescrito
    if (cx.antes === 'super.' && c.rotulo === cx.funcao) p *= 20;
    return p * (DO_TRECHO[c.rotulo] ?? 1);
  };
  return { cx, peso };
}

const nomesOuPalavras = (cx: Contexto, nomes: number) => (cx.lugar === 'depois' ? 12 : cx.lugar === 'corpo' ? 6 : cx.lugar === 'inicio' ? SINAIS.nomesNoInicio : cx.lugar === 'valor' ? SINAIS.nomesNoValor : nomes + 40);
