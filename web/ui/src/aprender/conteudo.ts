// Leitor dos textos do Aprender (docs/aprender/*.md) e dos capítulos do livro (docs/livro/*.md).
//
// Um markdown pequeno, só com o que os textos usam: cabeçalho com titulo, parte, resumo e livro;
// títulos ## e ###; parágrafos; listas; citações; tabelas; e blocos de código. Os blocos `gandr` são
// programas que rodam: o bloco `entrada` logo depois é o que o programa lê e o bloco `saida` (ou
// `erro`) é o que ele deve mostrar. Atributos depois de `gandr`:
//   erro                o programa não compila ou para com erro;
//   diagrama=classes    desenha as classes ao lado (também fluxo, fluxo:função, chamadas, memoria);
//   modulo=nome.gandr   não roda sozinho: é um arquivo do projeto do próximo bloco que roda.
// Sem nenhuma importação, para os testes lerem os mesmos textos que a tela.

export type Diagrama = 'classes' | 'fluxo' | 'chamadas' | 'memoria';

export interface Modulo {
  nome: string;
  codigo: string;
}

export interface Trecho {
  /** Posição do bloco no tópico, para a chave na tela e as mensagens dos testes. */
  indice: number;
  linha: number;
  codigo: string;
  /** O programa deve falhar (bloco `gandr erro`). */
  erro: boolean;
  diagrama?: Diagrama;
  /** Função do fluxograma (diagrama=fluxo:nome); vazia, a primeira. */
  funcao?: string;
  modulos: Modulo[];
  entrada?: string;
  saida?: string;
  /** Texto do erro esperado (bloco `erro`). */
  erroEsperado?: string;
}

export type Bloco =
  | { tipo: 'titulo'; nivel: 2 | 3; texto: string; id: string }
  | { tipo: 'paragrafo'; texto: string }
  | { tipo: 'lista'; ordenada: boolean; itens: string[] }
  | { tipo: 'nota'; texto: string }
  | { tipo: 'tabela'; cabecalho: string[]; linhas: string[][] }
  | { tipo: 'trecho'; trecho: Trecho }
  | { tipo: 'codigo'; linguagem: string; codigo: string };

export interface Topico {
  id: string;
  titulo: string;
  parte: string;
  resumo: string;
  /** Capítulo do livro que aprofunda o assunto (nome do arquivo sem .md). */
  livro: string;
  blocos: Bloco[];
  secoes: { id: string; texto: string }[];
}

/** Tira acentos e caixa: "Herança" e "heranca" se encontram. */
export function normalizar(s: string) {
  return s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
}

/** Âncora de um título: minúsculas, sem acento, palavras ligadas por hífen. */
export function ancora(texto: string) {
  return normalizar(texto.replace(/[`*_]/g, ''))
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

function lerCabecalho(linhas: string[]): { campos: Record<string, string>; inicio: number } {
  const campos: Record<string, string> = {};
  if (linhas[0]?.trim() !== '---') return { campos, inicio: 0 };
  let i = 1;
  for (; i < linhas.length && linhas[i].trim() !== '---'; i++) {
    const m = linhas[i].match(/^(\w+):\s*(.*)$/);
    if (m) campos[m[1]] = m[2].trim();
  }
  return { campos, inicio: i + 1 };
}

function lerAtributos(info: string) {
  const partes = info.trim().split(/\s+/);
  const linguagem = partes.shift() || '';
  const attrs: Record<string, string> = {};
  for (const p of partes) {
    const i = p.indexOf('=');
    if (i < 0) attrs[p] = '';
    else attrs[p.slice(0, i)] = p.slice(i + 1);
  }
  return { linguagem, attrs };
}

const celulas = (linha: string) =>
  linha
    .trim()
    .replace(/^\|/, '')
    .replace(/\|$/, '')
    .split(/(?<!\\)\|/)
    .map((c) => c.trim().replace(/\\\|/g, '|'));

/** Lê um texto inteiro. `id` é o nome do arquivo sem .md. */
export function lerTopico(id: string, fonte: string): Topico {
  const linhas = fonte.replace(/\r\n?/g, '\n').split('\n');
  const { campos, inicio } = lerCabecalho(linhas);
  const blocos: Bloco[] = [];
  const secoes: { id: string; texto: string }[] = [];
  let titulo = campos.titulo || '';
  let modulos: Modulo[] = [];
  let ultimoTrecho: Trecho | null = null;
  let indice = 0;
  const usadas = new Set<string>();

  let i = inicio;
  while (i < linhas.length) {
    const linha = linhas[i];
    const cerca = linha.match(/^```(.*)$/);
    if (cerca) {
      const { linguagem, attrs } = lerAtributos(cerca[1]);
      const comeco = i + 1;
      const corpo: string[] = [];
      i++;
      while (i < linhas.length && !/^```\s*$/.test(linhas[i])) corpo.push(linhas[i++]);
      i++;
      const codigo = corpo.join('\n');
      if (linguagem === 'gandr' && attrs.modulo) {
        modulos.push({ nome: attrs.modulo, codigo });
        continue;
      }
      if (linguagem === 'gandr' && !('arquivo' in attrs)) {
        const t: Trecho = { indice: indice++, linha: comeco, codigo, erro: 'erro' in attrs, modulos };
        modulos = [];
        const d = attrs.diagrama;
        if (d) {
          const [tipo, funcao] = d.split(':');
          if (tipo === 'classes' || tipo === 'fluxo' || tipo === 'chamadas' || tipo === 'memoria') {
            t.diagrama = tipo;
            if (funcao) t.funcao = funcao;
          }
        }
        blocos.push({ tipo: 'trecho', trecho: t });
        ultimoTrecho = t;
        continue;
      }
      // entrada, saída e erro pertencem ao último programa, se vierem logo depois dele
      const anterior = blocos[blocos.length - 1];
      if (ultimoTrecho && anterior?.tipo === 'trecho' && anterior.trecho === ultimoTrecho) {
        if (linguagem === 'entrada') {
          ultimoTrecho.entrada = codigo + '\n';
          continue;
        }
        if (linguagem === 'saida') {
          ultimoTrecho.saida = codigo;
          continue;
        }
        if (linguagem === 'erro') {
          ultimoTrecho.erroEsperado = codigo;
          continue;
        }
      }
      blocos.push({ tipo: 'codigo', linguagem: linguagem || 'texto', codigo });
      continue;
    }
    if (!linha.trim()) {
      i++;
      continue;
    }
    const tit = linha.match(/^(#{1,4})\s+(.*)$/);
    if (tit) {
      const nivel = tit[1].length;
      const texto = tit[2].trim();
      i++;
      if (nivel === 1) {
        if (!titulo) titulo = texto.replace(/^Capítulo\s+\d+\.\s*/, '').replace(/^Apêndice\s+\w\.\s*/, '');
        continue;
      }
      let a = ancora(texto) || 'secao';
      for (let n = 2; usadas.has(a); n++) a = `${ancora(texto)}-${n}`;
      usadas.add(a);
      const nv = nivel === 2 ? 2 : 3;
      blocos.push({ tipo: 'titulo', nivel: nv, texto, id: a });
      if (nv === 2) secoes.push({ id: a, texto });
      continue;
    }
    if (/^\s*\|/.test(linha) && /^\s*\|?\s*:?-{2,}/.test(linhas[i + 1] || '')) {
      const cabecalho = celulas(linha);
      i += 2;
      const corpo: string[][] = [];
      while (i < linhas.length && /^\s*\|/.test(linhas[i])) corpo.push(celulas(linhas[i++]));
      blocos.push({ tipo: 'tabela', cabecalho, linhas: corpo });
      continue;
    }
    if (/^>\s?/.test(linha)) {
      const partes: string[] = [];
      while (i < linhas.length && /^>/.test(linhas[i])) partes.push(linhas[i++].replace(/^>\s?/, ''));
      blocos.push({ tipo: 'nota', texto: partes.join(' ').trim() });
      continue;
    }
    const item = linha.match(/^(\s*)([-*]|\d+\.)\s+(.*)$/);
    if (item) {
      const ordenada = /\d/.test(item[2]);
      const itens: string[] = [];
      while (i < linhas.length) {
        const m = linhas[i].match(/^\s*([-*]|\d+\.)\s+(.*)$/);
        if (m) {
          itens.push(m[2]);
          i++;
        } else if (/^\s{2,}\S/.test(linhas[i]) && itens.length) {
          itens[itens.length - 1] += ' ' + linhas[i].trim();
          i++;
        } else break;
      }
      blocos.push({ tipo: 'lista', ordenada, itens });
      continue;
    }
    const partes: string[] = [];
    while (i < linhas.length && linhas[i].trim() && !/^(```|#{1,4}\s|>|\s*([-*]|\d+\.)\s)/.test(linhas[i]) && !(/^\s*\|/.test(linhas[i]) && /^\s*\|?\s*:?-{2,}/.test(linhas[i + 1] || ''))) {
      partes.push(linhas[i++].trim());
    }
    blocos.push({ tipo: 'paragrafo', texto: partes.join(' ') });
  }
  return { id, titulo: titulo || id, parte: campos.parte || '', resumo: campos.resumo || '', livro: campos.livro || '', blocos, secoes };
}

// ----- texto corrido -----------------------------------------------------------------------------

export type Pedaco =
  | { tipo: 'texto'; texto: string }
  | { tipo: 'codigo'; texto: string }
  | { tipo: 'forte'; filhos: Pedaco[] }
  | { tipo: 'enfase'; filhos: Pedaco[] }
  | { tipo: 'link'; destino: string; filhos: Pedaco[] };

/** Divide uma linha em código, negrito, itálico e links. */
export function pedacos(s: string): Pedaco[] {
  const saida: Pedaco[] = [];
  let texto = '';
  const soltar = () => {
    if (texto) saida.push({ tipo: 'texto', texto });
    texto = '';
  };
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '\\' && i + 1 < s.length) {
      texto += s[i + 1];
      i += 2;
      continue;
    }
    if (c === '`') {
      let n = 1;
      while (s[i + n] === '`') n++;
      const marca = '`'.repeat(n);
      const fim = s.indexOf(marca, i + n);
      if (fim > 0) {
        soltar();
        saida.push({ tipo: 'codigo', texto: s.slice(i + n, fim).replace(/^ (.*) $/, '$1') });
        i = fim + n;
        continue;
      }
    }
    if (c === '*' && s[i + 1] === '*') {
      const fim = s.indexOf('**', i + 2);
      if (fim > i + 2) {
        soltar();
        saida.push({ tipo: 'forte', filhos: pedacos(s.slice(i + 2, fim)) });
        i = fim + 2;
        continue;
      }
    }
    if ((c === '*' || c === '_') && s[i + 1] && s[i + 1] !== ' ' && (c === '*' || !/[\p{L}\p{N}]/u.test(s[i - 1] || ''))) {
      const fim = s.indexOf(c, i + 1);
      if (fim > i + 1 && s[fim - 1] !== ' ' && (c === '*' || !/[\p{L}\p{N}]/u.test(s[fim + 1] || ''))) {
        soltar();
        saida.push({ tipo: 'enfase', filhos: pedacos(s.slice(i + 1, fim)) });
        i = fim + 1;
        continue;
      }
    }
    if (c === '[') {
      const m = s.slice(i).match(/^\[([^\]]+)\]\(([^)\s]+)\)/);
      if (m) {
        soltar();
        saida.push({ tipo: 'link', destino: m[2], filhos: pedacos(m[1]) });
        i += m[0].length;
        continue;
      }
    }
    texto += c;
    i++;
  }
  soltar();
  return saida;
}

/** O texto sem as marcas, para a busca e os resumos. */
export function textoPuro(s: string) {
  const junta = (ps: Pedaco[]): string => ps.map((p) => (p.tipo === 'texto' || p.tipo === 'codigo' ? p.texto : junta(p.filhos))).join('');
  return junta(pedacos(s));
}

// ----- busca -------------------------------------------------------------------------------------

export interface Achado {
  topico: string;
  /** Seção onde a palavra aparece (âncora), ou vazio para o começo do tópico. */
  secao: string;
  rotulo: string;
  /** Trecho do texto em volta da palavra. */
  contexto: string;
  pontos: number;
}

function trechoEmVolta(texto: string, termo: string) {
  const n = normalizar(texto);
  const p = n.indexOf(termo);
  if (p < 0) return texto.slice(0, 110);
  const ini = Math.max(0, p - 40);
  const fim = Math.min(texto.length, p + termo.length + 70);
  return (ini > 0 ? '...' : '') + texto.slice(ini, fim).trim() + (fim < texto.length ? '...' : '');
}

/**
 * Procura em títulos, resumos, seções, texto e código. Sem acento e sem caixa; todas as palavras
 * da busca precisam aparecer. Título vale mais que seção, que vale mais que texto e código.
 */
export function buscar(topicos: Topico[], consulta: string, limite = 24): Achado[] {
  const termos = normalizar(consulta).split(/\s+/).filter(Boolean);
  if (!termos.length) return [];
  const achados: Achado[] = [];
  const tem = (s: string) => {
    const n = normalizar(s);
    return termos.every((t) => n.includes(t));
  };
  for (const t of topicos) {
    if (tem(`${t.titulo} ${t.parte}`)) achados.push({ topico: t.id, secao: '', rotulo: t.titulo, contexto: t.resumo, pontos: 100 });
    let secao = '';
    let rotuloSecao = t.titulo;
    const visto = new Set<string>();
    for (const b of t.blocos) {
      let texto = '';
      let pontos = 10;
      if (b.tipo === 'titulo') {
        if (b.nivel === 2) {
          secao = b.id;
          rotuloSecao = `${t.titulo}: ${textoPuro(b.texto)}`;
        }
        texto = textoPuro(b.texto);
        pontos = 60;
      } else if (b.tipo === 'paragrafo' || b.tipo === 'nota') texto = textoPuro(b.texto);
      else if (b.tipo === 'lista') texto = b.itens.map(textoPuro).join(' ');
      else if (b.tipo === 'tabela') texto = [b.cabecalho, ...b.linhas].flat().map(textoPuro).join(' ');
      else if (b.tipo === 'trecho') {
        texto = b.trecho.codigo;
        pontos = 6;
      }
      if (!texto || !tem(texto)) continue;
      const chave = `${secao}|${pontos >= 60 ? 't' : 'c'}`;
      if (visto.has(chave)) continue;
      visto.add(chave);
      achados.push({ topico: t.id, secao, rotulo: rotuloSecao, contexto: trechoEmVolta(texto.replace(/\s+/g, ' '), termos[0]), pontos });
    }
  }
  achados.sort((a, b) => b.pontos - a.pontos);
  // um achado por seção, os melhores primeiro
  const unicos: Achado[] = [];
  const ja = new Set<string>();
  for (const a of achados) {
    const k = `${a.topico}|${a.secao}`;
    if (ja.has(k)) continue;
    ja.add(k);
    unicos.push(a);
    if (unicos.length >= limite) break;
  }
  return unicos;
}

/** Agrupa os tópicos pela parte, na ordem em que aparecem. */
export function partes(topicos: Topico[]) {
  const grupos: { parte: string; topicos: Topico[] }[] = [];
  for (const t of topicos) {
    let g = grupos.find((x) => x.parte === t.parte);
    if (!g) grupos.push((g = { parte: t.parte, topicos: [] }));
    g.topicos.push(t);
  }
  return grupos;
}
