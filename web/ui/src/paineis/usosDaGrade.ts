// O que um passo fez numa grade (vetor, matriz, tupla, conjunto ou
// dicionário), a partir das marcas que o núcleo manda: que casas a linha leu
// ou escreveu, quais o laço já percorreu e que variável aponta para onde. A
// frase do passo sai daqui: "Leu m[2][2], que vale 4", "Comparou v[0] e v[1]:
// 3 e 1", "Trocou v[0] e v[1]".

import { fraseDeChaves } from './frasesDeRede';
import { nomeDoObjeto, varianteSemDados } from './valores';

export type Valor = any;
export type Montao = Record<string, any>;

export interface Apontado {
  nome: string;
  eixo: 0 | 1;
  valor: number;
  /** O valor da variável quando ela é uma chave, e não uma posição. */
  texto?: string;
}

export interface DesenhoDeGrade {
  id: number;
  forma: string;
  nomes: string[];
  grade: number[];
  marcas: { lidas: number[][]; escritas: number[][]; passadas: number[][]; linhas: number[] };
  apontados: Apontado[];
  /** O grafo que a matriz ou a lista de arestas forma, mostrado ao lado. */
  rede?: any;
  /** Os nomes das linhas e colunas, no lugar dos números. */
  rotulos?: string[];
  /** Chaves procuradas que não estão no dicionário ou conjunto. */
  faltam?: string[];
  /** O que o passo usou dentro dos valores de um dicionário, pelo número de cada um. */
  dentro?: [number, DesenhoDeGrade['marcas']][];
  espera?: boolean;
}

export const ehRef = (v: Valor) => v && typeof v === 'object' && v.ref !== undefined && v.ref !== null;
export const mesmoValor = (a: Valor, b: Valor) => (ehRef(a) || ehRef(b) ? a?.ref === b?.ref : a?.tipo === b?.tipo && a?.texto === b?.texto);

/** Uma tupla pequena guardada dentro de outra, `(("A", "B"), 4)`: escrita por inteiro, porque é ela que diz o que o item é. */
export function parCurto(o: { tipo?: string; itens?: Valor[] }, escrever: (v: Valor) => string): string | null {
  if (o.tipo !== 'tupla' || !o.itens?.length || o.itens.length > 4 || o.itens.some((x) => ehRef(x))) return null;
  const t = `(${o.itens.map(escrever).join(', ')})`;
  return t.length <= 24 ? t : null;
}
/** O valor em poucas letras: `3`, `"ana"`, `(1, 2)`, `Aluno #4`. */
export function resumo(v: Valor, montao: Montao, nivel = 0): string {
  if (!ehRef(v)) return v?.texto ?? 'nulo';
  const o = montao[String(v.ref)];
  if (!o) return `#${v.ref}`;
  if (o.classe) return varianteSemDados(o) ? o.classe : nomeDoObjeto(o);
  if (o.curto) return o.curto;
  if (nivel > 1) return parCurto(o, (x) => resumo(x, montao, nivel)) ?? '…';
  const itens = (xs: Valor[]) => xs.slice(0, 6).map((x) => resumo(x, montao, nivel + 1)).join(', ') + (xs.length > 6 ? ', …' : '');
  if (o.tipo === 'vetor') return `[${itens(o.itens)}]`;
  if (o.tipo === 'tupla') return `(${itens(o.itens)})`;
  if (o.tipo === 'conjunto') return `{${itens(o.itens)}}`;
  if (Array.isArray(o.entradas)) {
    const pares = o.entradas.slice(0, 4).map(([k, x]: [Valor, Valor]) => `${resumo(k, montao, nivel + 1)}: ${resumo(x, montao, nivel + 1)}`);
    return `{${pares.join(', ')}${o.entradas.length > 4 ? ', …' : ''}}`;
  }
  return o.nome ? `função ${o.nome}` : `#${v.ref}`;
}

/** Um objeto dentro de uma frase: pelo texto que ele guarda ou, sem nenhum, pelos valores: `Aresta (0, 3, 7)`. */
export function dizerObjeto(v: Valor, montao: Montao): string {
  const o = ehRef(v) ? montao[String(v.ref)] : undefined;
  if (!o?.classe || !o.campos) return resumo(v, montao);
  const simples = Object.values(o.campos as Record<string, Valor>).filter((x) => !ehRef(x) && x.tipo !== 'nulo' && x.tipo !== 'lógico');
  // um sim ou não nunca é o nome dele
  if (!simples.length) return o.classe.split('.').pop()!;
  if (simples.length < 2 || simples.length > 4 || simples.some((x) => x.tipo === 'texto')) return resumo(v, montao);
  return `${o.classe.split('.').pop()}(${simples.map((x) => x.texto).join(', ')})`;
}

const emPoucas: Dizer = (v, m) => resumo(v, m);

export type Marca = 'lida' | 'escrita' | 'passada';

/** As casas marcadas, pela chave `linha:coluna` (num vetor, `0:posição`). O uso do passo cobre o rastro. */
export function mapaDeMarcas(d: DesenhoDeGrade): Map<string, Marca> {
  const m = new Map<string, Marca>();
  const por = (trechos: number[][], marca: Marca) => {
    for (const t of trechos) {
      const [linha, de, ate] = t.length === 3 ? t : [0, t[0], t[1]];
      for (let k = de; k <= ate; k++) m.set(`${linha}:${k}`, marca);
    }
  };
  por(d.marcas.passadas, 'passada');
  por(d.marcas.lidas, 'lida');
  por(d.marcas.escritas, 'escrita');
  return m;
}

/** As casas do passo, em ordem de posição, até `maximo`. */
function casas(trechos: number[][], maximo: number): [number, number][] {
  const v: [number, number][] = [];
  for (const t of trechos) {
    const [linha, de, ate] = t.length === 3 ? t : [-1, t[0], t[1]];
    for (let k = de; k <= ate && v.length < maximo; k++) v.push([linha, k]);
  }
  return v;
}
const quantas = (trechos: number[][]) => trechos.reduce((s, t) => s + t[t.length - 1] - t[t.length - 2] + 1, 0);

const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);

/** Como um valor se chama na frase. */
export type Dizer = (v: Valor, montao: Montao) => string;

/** O que a linha que acabou de rodar fez nesta estrutura, em palavras. `resumo` é como quem mostra a frase chama os valores. */
export function fraseDoPasso(d: DesenhoDeGrade, montao: Montao, antes: Montao | null, comparou: boolean, naCena = false, dizer?: Dizer): string {
  const resumo: Dizer = dizer ?? emPoucas;
  const nome = d.nomes[0];
  if (d.forma === 'dicionário' || d.forma === 'conjunto') {
    const f = fraseDeChaves(d, montao, antes, naCena, resumo);
    if (f) return f;
  }
  // na cena a frase vem sozinha, sem o título do painel: ela mesma diz em que estrutura foi
  const [em, dela, fimDe] = nome ? [` em ${nome}`, ` de ${nome}`, ` no fim de ${nome}`] : ['', '', ''];
  const obj = montao[String(d.id)] || {};
  const velho = antes?.[String(d.id)];
  const matriz = d.forma === 'matriz';
  const dic = Array.isArray(obj.entradas);
  const itensDe = (m: Montao | null, linha: number): Valor[] | undefined => {
    const o = m?.[String(d.id)];
    return linha < 0 ? o?.itens : m?.[String(o?.itens?.[linha]?.ref)]?.itens;
  };
  const chamar = ([l, k]: [number, number]) => (dic ? `${nome}[${resumo(obj.entradas[k]?.[0], montao)}]` : d.forma === 'conjunto' ? resumo(obj.itens?.[k], montao) : l < 0 ? `${nome}[${k}]` : `${nome}[${l}][${k}]`);
  const valer = ([l, k]: [number, number]) => resumo(dic ? obj.entradas[k]?.[1] : itensDe(montao, l)?.[k], montao);
  const escritas = casas(d.marcas.escritas, 3);
  const nEscritas = quantas(d.marcas.escritas);
  if (nEscritas > 3 && naCena) return `Escreve em ${nEscritas.toLocaleString('pt-BR')} posições${dela}.`;
  if (nEscritas > 3) return `Escreveu em ${nEscritas.toLocaleString('pt-BR')} casas.`;
  if (escritas.length) {
    if (d.forma === 'conjunto') return naCena ? `Adiciona ${lista(escritas.map(chamar))}${em}.` : `Entrou ${lista(escritas.map(chamar))}.`;
    const antigo = ([l, k]: [number, number]) => (dic ? velho?.entradas?.find(([c]: [Valor]) => mesmoValor(c, obj.entradas[k]?.[0]))?.[1] : itensDe(antes, l)?.[k]);
    if (escritas.length === 2 && !dic) {
      const [a, b] = escritas;
      const [va, vb] = [antigo(a), antigo(b)];
      const [na, nb] = [itensDe(montao, a[0])?.[a[1]], itensDe(montao, b[0])?.[b[1]]];
      if (va && vb && mesmoValor(va, nb) && mesmoValor(vb, na)) return naCena ? `Troca ${chamar(a)} com ${chamar(b)}. Agora ${chamar(a)} é ${valer(a)} e ${chamar(b)} é ${valer(b)}.` : `Trocou ${chamar(a)} e ${chamar(b)}: agora ${valer(a)} e ${valer(b)}.`;
    }
    return `${escritas
      .map((c) => {
        const v = antigo(c);
        if (!v) return `${chamar(c)} ${naCena ? 'recebe' : 'recebeu'} ${valer(c)}`;
        const novo = dic ? obj.entradas[c[1]]?.[1] : itensDe(montao, c[0])?.[c[1]];
        // um objeto não vira outro: a casa é que passa a guardar outro
        if (naCena && ehRef(novo) && montao[String(novo.ref)]?.campos) return `${chamar(c)} agora guarda ${mesmoValor(v, novo) ? 'o mesmo ' : ''}${dizer ? resumo(novo, montao) : dizerObjeto(novo, montao)}`;
        const t = resumo(v, antes || {});
        if (naCena) return t === valer(c) ? `${chamar(c)} continua com ${t}` : `${chamar(c)} era ${t} e agora é ${valer(c)}`;
        return t === valer(c) ? `${chamar(c)} continuou ${t}` : `${chamar(c)} foi de ${t} para ${valer(c)}`;
      })
      .join('; ')
      .replace(/^/, '')}.`;
  }
  // na cena, o que a linha mudou vem antes do que ela leu
  const mudouDeTamanho = naCena && velho && (obj.itens || obj.entradas || []).length !== (velho.itens || velho.entradas || []).length;
  const nLidas = mudouDeTamanho ? 0 : quantas(d.marcas.lidas);
  if (nLidas > 3) return `Leu ${nLidas.toLocaleString('pt-BR')} casas.`;
  const lidas = mudouDeTamanho ? [] : casas(d.marcas.lidas, 3);
  if (lidas.length) {
    if (d.forma === 'conjunto') return `Procurou ${lista(lidas.map(chamar))}.`;
    const verbo = comparou ? 'Comparou' : 'Leu';
    if (lidas.length === 1) return `${verbo} ${chamar(lidas[0])}, que vale ${valer(lidas[0])}.`;
    return `${verbo} ${lista(lidas.map(chamar))}: ${lista(lidas.map(valer))}.`;
  }
  if (matriz && d.marcas.linhas.length === 1 && !mudouDeTamanho) return `Pegou a linha ${d.marcas.linhas[0]}.`;
  // sem leitura nem escrita anotada: um método da linguagem pode ter mudado o tamanho
  const n = (obj.itens || obj.entradas || []).length;
  const eram = velho && (velho.itens || velho.entradas || []).length;
  if (antes && !velho) return 'Criada neste passo.';
  if (velho && n !== eram && naCena) {
    const dif = Math.abs(n - eram);
    const [mais, menos]: [Valor[], Valor[]] = n > eram ? [obj.itens ?? [], velho.itens ?? []] : [velho.itens ?? [], obj.itens ?? []];
    const verbo = n > eram ? 'Adiciona' : 'Remove';
    const onde = n > eram ? em : dela;
    let i = 0;
    while (i < menos.length && mesmoValor(mais[i], menos[i])) i++;
    // os de antes e os de depois do pedaço são os mesmos: foi um pedaço só, ali
    const inteiro = mais.length === menos.length + dif && menos.slice(i).every((x, k) => mesmoValor(x, mais[i + dif + k]));
    if (!inteiro || dif > 3) return `${verbo} ${dif === 1 ? 'um item' : `${dif} itens`}${onde}.`;
    const texto = (x: Valor) => {
      const t = resumo(x, n > eram ? montao : antes!);
      return t === '[]' ? 'um vetor vazio' : t === '{}' ? 'um dicionário vazio' : matriz ? `a linha ${t}` : t;
    };
    const quais = lista(mais.slice(i, i + dif).map(texto));
    // com um valor igual ao lado, não dá para saber qual dos dois saiu ou entrou
    if (!nome || (i > 0 && mesmoValor(mais[i - 1], mais[i + dif - 1]))) return `${verbo} ${quais}${onde}.`;
    if (!menos.length && n < eram) return `${verbo} ${quais}${onde}.`;
    if (i === menos.length) return n > eram ? `${verbo} ${quais}${fimDe}.` : `${verbo} ${quais} do fim${dela}.`;
    if (i === 0) return `${verbo} ${quais} ${n > eram ? 'no' : 'do'} começo${dela}.`;
    return `${verbo} ${quais}${onde}, ${n > eram ? 'na' : 'da'} posição ${i}.`;
  }
  if (velho && n !== eram) {
    if (!obj.itens || !velho.itens || matriz) return n > eram ? `Entrou ${n - eram === 1 ? 'um item' : `${n - eram} itens`}.` : `Saiu ${eram - n === 1 ? 'um item' : `${eram - n} itens`}.`;
    let i = 0;
    while (i < Math.min(n, eram) && mesmoValor(obj.itens[i], velho.itens[i])) i++;
    const dif = Math.abs(n - eram);
    const quem = n > eram ? obj.itens.slice(i, i + dif) : velho.itens.slice(i, i + dif);
    if (dif > 3) return n > eram ? `Entraram ${dif} itens.` : `Saíram ${dif} itens.`;
    const textos = lista(quem.map((x: Valor) => resumo(x, n > eram ? montao : antes!)));
    return `${n > eram ? (dif > 1 ? 'Entraram' : 'Entrou') : dif > 1 ? 'Saíram' : 'Saiu'} ${textos}.`;
  }
  if (velho && obj.itens && !matriz && velho.itens.some((x: Valor, i: number) => !mesmoValor(x, obj.itens[i]))) {
    if (!naCena) return 'Os valores mudaram de lugar.';
    const textos = (xs: Valor[], m: Montao) => xs.map((x) => resumo(x, m)).sort().join('\n');
    return `Os valores${dela} mudam${textos(velho.itens, antes!) === textos(obj.itens, montao) ? ' de posição' : ''}.`;
  }
  return '';
}

/**
 * Uma chave para cada casa, que segue o valor quando ele muda de lugar: numa
 * troca, as duas casas deslizam; ao entrar ou sair um item no meio, as
 * vizinhas abrem ou fecham o espaço.
 */
export function chavesDasCasas(textos: string[], antes: { textos: string[]; chaves: number[] } | null, proxima: () => number): number[] {
  if (!antes) return textos.map(proxima);
  const { textos: v, chaves } = antes;
  if (v.length === textos.length) {
    const dif: number[] = [];
    for (let i = 0; i < v.length; i++) if (v[i] !== textos[i]) dif.push(i);
    const soltas = new Map<string, number[]>();
    for (const i of dif) soltas.set(v[i], [...(soltas.get(v[i]) || []), chaves[i]]);
    const novas = chaves.slice();
    // só quando os mesmos valores trocaram de lugar; um valor escrito por cima fica na casa dele
    for (const i of dif) {
      const k = soltas.get(textos[i])?.shift();
      if (k === undefined) return chaves;
      novas[i] = k;
    }
    return novas;
  }
  const menor = Math.min(v.length, textos.length);
  let ini = 0;
  while (ini < menor && v[ini] === textos[ini]) ini++;
  let fim = 0;
  while (fim < menor - ini && v[v.length - 1 - fim] === textos[textos.length - 1 - fim]) fim++;
  return textos.map((_, i) => {
    if (i < ini) return chaves[i];
    if (i >= textos.length - fim) return chaves[i - textos.length + v.length];
    return i < v.length - fim ? chaves[i] : proxima();
  });
}
