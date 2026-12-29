// Quanto cada estrutura ocupa no trecho inteiro, e as peças que todos os blocos usam:
// o título, a nota, a janela de uma estrutura enorme e os textos lidos letra por letra.
import { cortar } from './acontecimentos';
import { fileiras, novo, type Ator, type Atores } from './arranjo';
import { desviar } from './desvio';
import { andaresDe, apertar, arvoreDeitada, deLado, deOutroJeito, emDuasColunas, emPe as emPeNaTela, grafoDeitado, grafoEmPe, notasEmbaixo } from './emPe';
import { deOutroEixo, ehRef, variaveisDe, type Apontado, type Cena, type Desenho, type Passo, type Peca, type Valor, type Variavel } from './rastro';
import { letrasDe } from './casas';
import { emCasa, emTexto, naChave, nomeDeObjeto } from './nome';
import { donosDosTextos } from './nomes';
import { chegarPerto, osDois, quantoEncurta, valeEncurtar, type Encurta } from './perto';
import { achatar, dobrar, ehNo, fileirasDeNos, soArvore } from './nucleo';

export const CASA = 78;
export const VAO = 7;
/** Quanto a peça do núcleo, feita para o painel, cresce na tela cheia. */
export const CRESCE = 2.15;
/** O mais que uma casa cresce para caber o valor. */
export const LARGA = 210;

/** Num vetor com objetos de classes diferentes e sem nome, a classe diz mais do que os números. Quem está desenhado ao lado já se reconhece pelo valor. */
export const pelaClasse = (xs: Valor[], p: Passo) => {
  if (!ehRef(xs[0]) && !xs.slice(0, 60).some(ehRef)) return false;
  const os = xs.slice(0, 60).flatMap((x) => (ehRef(x) && p.montao[String(x.ref)]?.campos ? [x.ref] : []));
  if (new Set(os.map((id) => p.montao[String(id)].classe)).size < 2) return false;
  const aoLado = new Set(p.desenhos.flatMap((d) => (d.cobre || d.doPrograma ? (d.cena?.pecas ?? []) : [])).filter((q) => q.texto).map((q) => q.chave));
  return !os.every((id) => aoLado.has(`o${id}`)) && os.some((id) => /^[-\d]/.test(nomeDeObjeto(p, id)));
};
/** Como cada casa se escreve. */
export const escritaDe = (p: Passo, porClasse: boolean) => (v: Valor) => (porClasse && ehRef(v) ? (p.montao[String(v.ref)]?.classe ?? emCasa(v, p)) : emCasa(v, p));
/** O número da linha e, ao lado, de quem ela é. */
export const linhasComNome = (d: Desenho) => d.nomesDasLinhas?.map((n, l) => `${l} ${cortar(n, 12)}`);
export const larguraDe = (letras: number, tam: number) => letras * tam * 0.6;
export const num = (n: number) => n.toLocaleString('pt-BR');

/** O maior que cada estrutura fica no trecho: o lugar dela não muda enquanto ela cresce. */
export interface Tamanhos {
  itens: Map<number, number>;
  letras: Map<number, number>;
  chaves: Map<number, number>;
  ordem: Map<number, number>;
  /** Quantos índices param na mesma casa de uma vez (numa tabela, na mesma coluna). */
  nomes: Map<number, number>;
  /** Os vetores em que algum índice fica uma casa antes da primeira, e os em que fica uma depois da última. */
  antes: Set<number | string>;
  depois: Set<number | string>;
  /** O texto mais comprido de cada variável que se lê letra por letra, e os índices na mesma letra. */
  textos: Map<string, [number, number]>;
  /** As letras do nome mais comprido que anda pelas linhas de uma tabela. */
  linha: Map<number, number>;
  /** As do maior nome sozinho: num mapa, dois na mesma linha ficam um embaixo do outro. */
  linhaSo: Map<number, number>;
  /** As tabelas de letras ou de sim e não, como o desenho de um labirinto: nelas o que se vê é a casa. Um número é para ler. */
  mapas: Set<number>;
  /** As letras dos nomes que param juntos numa casa. */
  maisNome: Map<number, number>;
  /** De onde o programa tira pelo começo: o primeiro é o próximo a sair, e fica sempre à vista. */
  filas: Set<number>;
  /** Os vetores em que cada objeto é escrito pela classe dele, do começo ao fim. */
  pelaClasse: Set<number>;
  /** As letras do nome da estrutura. */
  titulo: Map<number, number>;
  /** O mais de linhas e de colunas que cada tabela chega a ter. */
  tabela: Map<number, [number, number]>;
  /** Das que só crescem: até que passo ficam com no máximo metade do que vão ter, e o tamanho até lá. */
  metade: Map<number, { ate: number; itens: number; tabela: [number, number] }>;
  /** Dos desenhos que ficam menores depois de prontos (o nó solto que entrou na lista): a partir de que passo, e o maior que ficam daí em diante. */
  prontas: Map<number, { de: number; w: number; h: number }>;
  /** As árvores que nunca chegam a ter muitos andares. */
  rasas: Set<number>;
  /** De cada grafo que pode vir com as ligações mais curtas, o quanto elas encurtam. */
  encurta: Map<number, Encurta>;
  /** Os vetores que guardam uma tabela, com o tanto de casas de cada linha dela. */
  dobra: Map<number, number>;
  /** Destes, os que são lidos com `l * largura + c`: as letras dos nomes que param juntos numa linha, e quantos param na mesma coluna. */
  linhaEColuna: Map<number, [number, number]>;
  /** As tabelas em que cada linha tem o seu tamanho: uma lista de listas. */
  desiguais: Set<number>;
  /** Os dicionários que guardam coleções. */
  comColecao: Set<number>;
  /** Os dicionários com uma chave de vários valores, `(cidade, vales)`. */
  chaveComposta: Set<number>;
  /** Desses, os que têm vários valores dos dois lados. */
  parDePares: Set<number>;
  /** Os dicionários de funções com o corpo comprido: cortado, ele não diz nada, e ficam só as chaves. O corpo aparece na caixa da variável que pega uma delas. */
  soChaves: Set<number>;
  /** Da fila, da pilha e do heap: o mais de casas que cada um chega a ter, e as letras da maior. */
  fileiras: Map<number, [number, number]>;
  /** As variáveis que já apontaram para uma linha e para uma coluna de cada tabela. */
  eixos: Map<number, [Set<string>, Set<string>]>;
  /** Os vetores de textos do mesmo tamanho que formam um quadro, com uma linha embaixo da outra (`#..#`), e quantas letras cada linha tem. */
  figuras: Map<number, number>;
  /** Destes quadros, os que são palavras do mesmo tamanho: também podem ser lidos como um vetor comum. */
  dePalavras: Set<number>;
  /** As estruturas que têm um desenho do núcleo em algum passo. */
  desenhadas: Set<number>;
  /** O trecho em fases, e o tamanho dos desenhos em cada uma: montar solto e usar ligado pedem lugares diferentes. */
  fases: Cenas[];
  faseDe: Map<Passo, number>;
  porNumero: Map<number, Passo>;
  /** De cada estrutura que pode não caber inteira, o que tem de ficar à vista em cada passo: as linhas e as colunas, da mais importante para a menos. */
  alvos: Map<number, { passo: number; alvos: [number[], number[]]; n: [number, number] }[]>;
  /** Onde a parte à vista começa em cada passo, para cada tamanho dela. */
  janelas: Map<string, Map<number, number>>;
}
/** As linhas da tabela `d` que o programa também tem na mão com um nome: `balde = baldes[i]`. */
export const linhasNaMao = (d: Desenho, p: Passo): { linha: Desenho; l: number }[] => {
  const ls = d.forma !== 'matriz' ? [] : p.desenhos.flatMap((x) => {
    const l = x.id === d.id || x.cena || x.forma !== 'vetor' ? -1 : d.grade!.indexOf(x.id);
    return l < 0 ? [] : [{ linha: x, l }];
  });
  // duas linhas, cada uma com o seu índice: em cima das colunas não se vê de quem é cada um, e elas ficam à parte
  const quem = new Set(ls.map(({ linha }) => (linha.apontados ?? []).map((a) => a.nome).sort().join()).filter(Boolean));
  return quem.size > 1 ? [] : ls;
};
const comLinhas = new WeakMap<Desenho, Desenho>();
/** A tabela com o que se sabe das linhas dela que têm nome: o nome do lado da linha e os índices em cima das colunas. A linha não se repete à parte. */
export function tabelaInteira(d: Desenho, p: Passo): Desenho {
  if (d.forma !== 'matriz' || d.cena) return d;
  let r = comLinhas.get(d);
  if (r) return r;
  r = d;
  const quais = linhasNaMao(d, p);
  if (quais.length) {
    const apontados = [...(d.apontados ?? [])];
    const juntar = (a: Apontado) => apontados.some((x) => x.nome === a.nome && x.eixo === a.eixo) || apontados.push(a);
    const marcas = { lidas: [...(d.marcas?.lidas ?? [])], escritas: [...(d.marcas?.escritas ?? [])], passadas: [...(d.marcas?.passadas ?? [])], linhas: d.marcas?.linhas ?? [] };
    for (const { linha: x, l } of quais) {
      for (const nome of x.nomes) if (!/[.[]/.test(nome)) juntar({ nome, eixo: 0, valor: l });
      for (const a of x.apontados ?? []) if (a.eixo === 0 && !deOutroEixo(d, p, a.nome, 1)) juntar({ ...a, eixo: 1 });
      for (const k of ['lidas', 'escritas', 'passadas'] as const)
        for (const [a, b] of x.marcas?.[k] ?? []) if (!marcas[k].some((m) => m[0] === l && m[1] === a && m[2] === b)) marcas[k].push([l, a, b]);
    }
    r = { ...d, apontados, marcas };
  }
  comLinhas.set(d, r);
  return r;
}
/** O maior que cada desenho do núcleo fica numa fase, em cada forma que ele pode ter. */
export interface Cenas {
  cena: Map<number, [number, number]>;
  /** As dobras de uma fila de nós comprida: quantos nós por linha e o maior que ela fica assim. */
  dobradas: Map<number, { porLinha: number; w: number; h: number }[]>;
  /** O tamanho da árvore de um heap sem o vetor dele embaixo. */
  soArvore: Map<number, [number, number]>;
  /** O tamanho da árvore de muitos andares com eles mais juntos. */
  achatada: Map<number, [number, number]>;
  /** O tamanho do grafo com as ligações mais curtas. */
  perto: Map<number, [number, number]>;
  /** As árvores que podem virar uma lista recuada, e o maior que ela fica assim. */
  recuada: Map<number, { w: number; h: number; vezes: number; contra: number; varios: boolean; serve: boolean }>;
  /** Os grafos deitados que também podem ficar em pé, no telefone, e as listas que cabem duas por linha, no computador: o tamanho assim. */
  virados: Map<number, [number, number]>;
  /** No telefone, a árvore com o que está do lado de cada nó embaixo dele. */
  comNotas: Map<number, [number, number]>;
}
/** O desenho como ele cabe na tela: a lista desce, no telefone, e fica com as setas curtas, no computador. */
const semAviso = new WeakMap<Cena, Cena>();
/** Vazio, o heap não tem árvore nem vetor: um aviso basta. */
function umAvisoSo(c: Cena): Cena {
  let r = semAviso.get(c);
  if (!r) semAviso.set(c, (r = c.pecas.length < 4 && c.pecas.some((q) => q.texto === '(heap vazio)') ? { ...c, pecas: c.pecas.filter((q) => q.texto !== '(vazio)') } : c));
  return r;
}
/** Um par numa fila de prioridade chega cortado bem antes do número que decide: aqui ele volta inteiro. */
function paresInteiros(d: Desenho, p: Passo, cabem: number): Map<string, string> | null {
  if (!d.cena?.pecas.some((q) => q.texto?.startsWith('(') && q.texto.includes('…'))) return null;
  const o = p.montao[String(d.id)];
  const itens = o?.itens ?? Object.values(o?.campos ?? {}).flatMap((v) => (ehRef(v) ? [p.montao[String(v.ref)]?.itens ?? []] : [])).find((xs) => xs.length) ?? [];
  const m = new Map<string, string>();
  const vezes = new Map<string, number>();
  for (const x of itens) {
    const t = emTexto(x, p);
    const vs = p.montao[String(x.ref)]?.itens?.map((v) => emTexto(v, p)) ?? [t];
    // uma tupla dentro da outra vem só com as reticências
    const veio = [...(p.montao[String(x.ref)]?.itens ? `(${p.montao[String(x.ref)]!.itens!.map((v, i) => (ehRef(v) && !p.montao[String(v.ref)]?.campos ? '…' : vs[i])).join(', ')})` : t)];
    const letras = [...t];
    const corte = veio.length > 16 ? `${veio.slice(0, 15).join('')}…` : veio.join('');
    const n = vezes.get(corte) ?? 0;
    vezes.set(corte, n + 1);
    if (corte === t) continue;
    // o que passa do lugar sai do primeiro valor, nunca do que decide
    const sobra = letras.length - cabem;
    // `(("3 andar", "tomada"), 2.0)`: o número que decide vem na frente, como nos nós de uma lista, e o par sem as marcas de fora
    const [par, decide] = p.montao[String(x.ref)]?.itens ?? [];
    const dentro = vs.length === 2 && /^(inteiro|real)$/.test(decide?.tipo ?? '') ? p.montao[String(par.ref)]?.itens : undefined;
    const limpo = dentro && `${vs[1].replace(/\.0$/, '')}: ${dentro.map((v) => emTexto(v, p).replace(/^["`](.*)["`]$/, '$1')).join(', ')}`;
    const curto = limpo ? cortar(limpo, cabem) : sobra > 0 && vs.length > 1 ? `(${[cortar(vs[0], Math.max(4, vs[0].length - sobra)), ...vs.slice(1)].join(', ')})` : t;
    for (const k of ['hv', 'hvv']) m.set(`${k}${corte}#${n}`, curto);
  }
  return m;
}
const alargados = [new WeakMap<Desenho, Desenho>(), new WeakMap<Desenho, Desenho>()];
/** O desenho com os pares inteiros: as casas e os vãos ficam mais largos na medida do texto, para a letra não diminuir. Na tela em pé cabe menos do texto de cada um. */
export function comPares(d: Desenho, p: Passo, estreita: boolean): Desenho {
  if (!d.cena) return d;
  const prontos = alargados[estreita ? 1 : 0];
  let r = prontos.get(d);
  if (r) return r;
  r = d;
  const inteiros = paresInteiros(d, p, estreita ? 23 : 32);
  if (inteiros?.size) {
    const pecas = d.cena.pecas.map((q) => (inteiros.has(q.chave ?? '') ? { ...q, texto: inteiros.get(q.chave!) } : q));
    const k = Math.min(estreita ? 1.55 : 2.15, Math.max(1, ...pecas.map((q, i) => (q !== d.cena!.pecas[i] && q.largura ? (q.texto!.length * 0.6 * 21) / (q.largura * CRESCE * 0.86) : 1))));
    const mais = <T,>(x: T) => (typeof x === 'number' ? x * k : x);
    r = { ...d, cena: { ...d.cena, largura: d.cena.largura * k, pecas: k === 1 ? pecas : pecas.map((q) => ({ ...q, x: mais(q.x), cx: mais(q.cx), pontos: q.pontos?.map(([x, y]) => [x * k, y] as [number, number]), ...(q.tipo === 'caixa' ? { largura: mais(q.largura) } : {}) })) } };
  }
  prontos.set(d, r);
  return r;
}
export const naTela = (d: Desenho, estreita: boolean) => desviar(umAvisoSo(estreita ? emPeNaTela(d) : apertar(d)));
/** As casas de uma fila, de uma pilha ou de um heap, na ordem em que elas estão. Nada nos outros desenhos. */
export function casasDoDesenho(d: Desenho): Peca[] | null {
  if (!/^(fila|pilha|deque|heap)$/.test(d.forma)) return null;
  const casas = (d.cena?.pecas ?? []).filter((q) => q.tipo === 'caixa' && q.papel === 'valor' && q.chave);
  // o heap é desenhado duas vezes, como árvore e como vetor: contam as do vetor
  const doVetor = casas.filter((q) => q.chave!.startsWith('hvv'));
  return doVetor.length ? doVetor : casas;
}
/** O passo do programa em que a cena de agora está. Quem volta de uma chamada mostra as variáveis de bem antes, mas as estruturas já são as de agora. */
export const momentoDe = (t: Pick<Tamanhos, 'porNumero'>, p: Passo) => (p.molde && p.molde.passo < p.passo ? (t.porNumero.get(p.passo) ?? p.molde) : moldeDe(p));
export const cenasDe = (t: Tamanhos, p: Passo): Cenas => t.fases[t.faseDe.get(momentoDe(t, p)) ?? 0];

/** Em que fileira o nome de cada índice fica, com `naLinha` casas por linha. */
/** Quanto um nome que divide a fileira pode passar da beira sem chegar no vizinho. */
export const SOBRA = 36;
/** Com `bloco` (a largura dele e quanto as casas estão fora do meio), o nome comprido já conta no lugar em que `noBloco` o põe. */
export const fileirasEm = (xs: { nome: string; valor: number }[], naLinha: number, passoX: number, total = Infinity, bloco?: [number, number]) =>
  fileiras(
    xs.map((a) => {
      const [c, l] = emQueCasa(a.valor, naLinha, total);
      return { nome: a.nome, x: (bloco ? noBloco(c * passoX, a.nome, ((naLinha - 1) * passoX) / 2 - bloco[1], bloco[0] + 2 * SOBRA) : c * passoX) + l * 1e5 };
    }),
    26,
  );
/** A coluna e a linha de uma posição. A que passa da última casa fica do lado dela, e não na linha de baixo. */
export const emQueCasa = (k: number, naLinha: number, total: number): [number, number] =>
  k < 0 ? [k, 0] : k > 0 && k === total && k % naLinha === 0 ? [naLinha, k / naLinha - 1] : [k % naLinha, Math.floor(k / naLinha)];
/** O tamanho de cada casa de um vetor. */
export function medidaDaCasa(t: Tamanhos, id: number, estreita: boolean) {
  const maximo = t.itens.get(id) || 1;
  // com poucas casas, um texto comprido cabe inteiro
  return tamanhoDaCasa(t.letras.get(id) || 1, estreita ? 60 : maximo > 12 ? 64 : CASA, 26, maximo < 5 ? 460 : undefined);
}
/** Em quantas casas por linha `n` casas podem ser divididas: numa linha só, em duas, em três... */
export const divisoes = (n: number, linhas = 6) => [...new Set(Array.from({ length: Math.min(linhas, Math.ceil(n / 2)) || 1 }, (_, i) => Math.ceil(Math.max(1, n) / (i + 1))))];
/** Um vetor com mais casas do que isto mostra uma parte de cada vez: menos quando as casas são largas. */
export const casasAVista = (estreita: boolean, w: number, total = Infinity) => {
  const cabem = Math.max(16, Math.floor((estreita ? 2700 : 4300) / (w + VAO)));
  // por poucas casas a mais, o vetor inteiro um pouco menor vale mais do que uma parte dele
  return total <= cabem * 1.3 ? Math.max(cabem, total) : cabem;
};
/** Até este tanto de casas, o vetor fica numa linha só enquanto der para ler. */
export const CURTO = { pc: 16, telefone: 10 };

/** Até este tanto de letras, o corpo de uma função cabe na casa dela. */
const CORPO = 24;
/** A casa de uma letra. */
export const LETRA = 60;
/** Quantas letras de um texto ficam à vista de uma vez. */
export const LETRAS = 48;
export interface EmLetras {
  nome: string;
  /** As letras à vista, a partir da posição `de`. */
  letras: string[];
  de: number;
  /** Quantas letras o texto inteiro tem. */
  total: number;
  indices: { nome: string; valor: number; campo?: boolean; guarda?: boolean; longe?: boolean }[];
  passadas: number[][];
  trecho?: [number, number];
  circular?: boolean;
  bits?: number;
}
/** O que quem chamou a função de agora deixou à vista enquanto espera por ela. */
export const moldeDe = (p: Passo) => p.molde ?? p;
export const daEspera = new WeakMap<Passo, { letras: EmLetras[]; desenhos: Set<number>; variaveis: Variavel[] }>();
/** As variáveis de quem chamou a função de agora que a linha que espera ainda vai usar. */
export const variaveisEmEspera = (p: Passo): Variavel[] => daEspera.get(moldeDe(p))?.variaveis ?? [];
/** Os textos que já apareceram abertos em letras e que a função de agora ainda segura, sem ler nenhuma. */
const paradas = new WeakMap<Passo, EmLetras[]>();
/** Os textos que a função de agora lê letra por letra, os de quem espera por ela e os que só continuam abertos. */
export const emLetras = (p: Passo): EmLetras[] => [...letrasDaFuncao(p), ...(daEspera.get(moldeDe(p))?.letras ?? []), ...(paradas.get(moldeDe(p)) ?? [])];

/** Um texto que chega a ser maior do que isto, de quem só vai usá-lo depois, tomaria o lugar da função de agora. */
const BREVE = 7;
/**
 * Diz se, depois do passo `i`, a chamada aberta na altura `k` ainda vai ler
 * aquele nome. O laço que volta ao começo, `para cada x em v`, dá outro valor a
 * `x` sem ler o de agora. Um texto comprido não conta.
 */
function ultimoUso(passos: Passo[]): (i: number, k: number, nome: string) => boolean {
  let proxima = 0;
  const abertas: number[] = [];
  /** De cada nome de cada chamada, os passos que falam dele, e se é para lhe dar outro valor. */
  const falam = new Map<string, { i: number; troca: boolean }[]>();
  const compridas = new Set<string>();
  const quais = passos.map((p, i) => {
    const n = p.quadros.length;
    abertas.length = Math.min(abertas.length, n);
    // (outra função na mesma altura é outra chamada)
    if (i && abertas.length === n && passos[i - 1].quadros[n - 1]?.funcao !== p.quadros[n - 1]?.funcao) abertas.pop();
    while (abertas.length < n) abertas.push(proxima++);
    const ns = p.daLinha ?? [];
    const fim = ns[0] === 'para' ? ns.findIndex((x) => x === 'em' || x === 'de') : ns[0] === 'var' ? 2 : 0;
    for (const [j, nome] of ns.entries()) {
      const k = `${abertas[n - 1]} ${nome}`;
      (falam.get(k) ?? falam.set(k, []).get(k)!).push({ i, troca: j < fim && !ns.includes(nome, fim) });
    }
    for (const v of p.quadros[n - 1]?.variaveis ?? []) if ((v.valor.texto?.length ?? 0) > BREVE) compridas.add(`${abertas[n - 1]} ${v.nome}`);
    return abertas.slice(0, -1);
  });
  // os passos vêm em ordem: cada nome só anda para a frente na lista dele
  const onde = new Map<string, number>();
  return (i, k, nome) => {
    const quem = `${quais[i][k]} ${nome}`;
    const xs = falam.get(quem);
    if (!xs || compridas.has(quem)) return false;
    let j = onde.get(quem) ?? 0;
    while (j < xs.length && xs[j].i <= i) j++;
    onde.set(quem, j);
    return j < xs.length && !xs[j].troca;
  };
}

/**
 * Numa função que só faz uma conta, a tabela e os textos de quem espera o
 * resultado continuam na tela, com os índices no lugar. Numa recursão vale só a
 * chamada de agora, senão as metades de cada andar se amontoam.
 */
export function anotarEspera(passos: Passo[]) {
  const usa = ultimoUso(passos);
  // numa recursão, o que cada andar guardou já está na linha das chamadas, em cima
  const recursivas = new Set(passos.flatMap((p) => { const f = p.quadros[p.quadros.length - 1]?.funcao; return p.quadros.slice(0, -1).some((q) => q.funcao === f) ? [f] : []; }));
  const viam: { letras: EmLetras[]; desenhos: Map<number, Desenho>; daLinha: string[]; recebidos: Set<string | undefined> }[] = [];
  for (const [agora, p] of passos.entries()) {
    const n = p.quadros.length;
    viam.length = Math.min(viam.length, n);
    // o que chegou inteiro num parâmetro já está na tela com o nome dele
    const entrou = !viam[n - 1];
    const recebidos = entrou ? new Set(p.quadros[n - 1]?.variaveis.map((v) => v.valor.texto)) : viam[n - 1].recebidos;
    viam[n - 1] = { letras: letrasDaFuncao(p), desenhos: new Map(p.desenhos.filter((d) => !d.espera).map((d) => [d.id, d])), daLinha: p.daLinha ?? [], recebidos };
    if (n < 2) continue;
    const nomes = new Set(p.quadros[n - 1].variaveis.map((v) => v.nome));
    const [daqui, globais] = [new Set(nomes), new Set(p.globais.map((v) => v.nome))];
    const funcoes = new Set([p.quadros[n - 1].funcao]);
    const [letras, quais, variaveis]: [EmLetras[], Map<number, Desenho>, Variavel[]] = [[], new Map(), []];
    for (let k = n - 2; k >= 0; k--) {
      if (funcoes.has(p.quadros[k].funcao)) continue;
      funcoes.add(p.quadros[k].funcao);
      for (const x of viam[k]?.letras ?? [])
        if (!nomes.has(x.nome) && !viam[n - 1].letras.some((y) => y.nome === x.nome)) {
          letras.push({ ...x, indices: x.indices.filter((i) => !nomes.has(i.nome)) });
          nomes.add(x.nome);
        }
      for (const [id, d] of viam[k]?.desenhos ?? []) if (!quais.has(id)) quais.set(id, d);
      // as contas de quem chamou: a linha que espera, ou uma depois dela, ainda vai usar estas variáveis
      for (const v of p.quadros[k].variaveis)
        if ((viam[k]?.daLinha.includes(v.nome) ? !viam[k + 1]?.recebidos.has(v.valor.texto) : !recursivas.has(p.quadros[k].funcao) && usa(agora, k, v.nome)) && !ehRef(v.valor) && v.valor.tipo !== 'nulo' && !daqui.has(v.nome) && !globais.has(v.nome)) {
          daqui.add(v.nome);
          variaveis.push(v);
        }
    }
    for (const [i, d] of p.desenhos.entries()) {
      const antes = d.espera ? quais.get(d.id) : undefined;
      if (antes && !d.apontados?.length) p.desenhos[i] = { ...d, apontados: antes.apontados?.filter((a) => !nomes.has(a.nome)) };
    }
    daEspera.set(p, { letras, desenhos: new Set(quais.keys()), variaveis });
  }
}

/** Com tantas estruturas na tela em pé, o texto que é só cópia de outro fica na caixa da variável dele. */
const CHEIA = 4;
/** Um texto que o programa já abriu em letras continua aberto, no lugar dele, enquanto alguma variável à vista o segura. */
export function anotarParadas(passos: Passo[], estreita: boolean) {
  for (const p of passos) paradas.delete(p);
  const [abertos, nomes] = [new Set<string>(), new Set<string>()];
  const abertosEm = (p: Passo) => (p.letras ?? []).flatMap((x) => (x.total > 1 ? [[x.nome, textoDe(p, x.nome) ?? '']] : [])).filter(([, t]) => t);
  for (const p of passos) for (const [nome, t] of abertosEm(p)) [abertos.add(t), nomes.add(nome)];
  if (!abertos.size) return;
  // `comeco` e `novo1` com o mesmo texto que `s` abriu: ninguém lê as letras deles
  const semCopias = estreita && passos.some((p) => p.desenhos.filter((d) => !d.espera && d.id < 1e9).length + (p.letras?.length ?? 0) >= CHEIA);
  const jaAbriram = new Set<string>();
  for (const p of passos) {
    for (const [, t] of abertosEm(p)) jaAbriram.add(t);
    const ja = new Set([...letrasDaFuncao(p), ...(daEspera.get(p)?.letras ?? [])].map((x) => x.nome));
    const dentro = new Set([...ja].map((n) => textoDe(p, n)));
    // o de quem espera pode não ter mais nome aqui: vale o que está escrito nele
    for (const x of daEspera.get(p)?.letras ?? []) if (x.letras.length === x.total) dentro.add(x.letras.join(''));
    const isto = variaveisDe(p).find((v) => v.nome === 'isto')?.valor;
    const campos = ehRef(isto) ? Object.keys(p.montao[String(isto.ref)]?.campos ?? {}).map((c) => `isto.${c}`) : [];
    const mais: EmLetras[] = [];
    // dentro de uma chamada, o texto de fora que ela não recebeu nem lê é só mais uma variável
    const dela = new Set((p.quadros.length > 1 ? p.quadros[p.quadros.length - 1] : undefined)?.variaveis.map((v) => v.nome));
    const deFora = (nome: string) => p.quadros.length > 1 && !dela.has(nome) && !nome.startsWith('isto.') && !(p.letras ?? []).some((x) => x.nome === nome);
    for (const nome of [...variaveisDe(p).map((v) => v.nome), ...campos]) {
      const t = ja.has(nome) ? null : textoDe(p, nome);
      // com o mesmo nome, já desde o começo; com outro (o parâmetro que o recebeu), depois de abrir
      if (!t || !(jaAbriram.has(t) || (abertos.has(t) && nomes.has(nome))) || dentro.has(t) || deFora(nome) || (semCopias && !nomes.has(nome))) continue;
      dentro.add(t);
      const todas = letrasDe(t);
      mais.push({ nome, letras: todas.slice(0, LETRAS), de: 0, total: todas.length, indices: [], passadas: [] });
    }
    if (mais.length) paradas.set(p, mais);
  }
}

export const deValores = (o: Passo['montao'][string] | undefined): o is Passo['montao'][string] & { itens: Valor[] } => !!o?.itens && o.tipo !== 'tupla' && o.itens.every((x) => !ehRef(x));
/** Os textos das casas de um desenho, na ordem. */
const escritosEm = (d: Desenho, comeco = '') => d.cena!.pecas.filter((q) => (q.tipo === 'caixa' || q.tipo === 'circulo') && (!q.papel || q.papel === 'valor') && q.texto && (q.chave ?? '').startsWith(comeco)).map((q) => q.texto!);

/**
 * O desenho de um objeto mostra um dos vetores dele, e o de uma árvore, o valor
 * de cada nó. O que o objeto guarda e ninguém mostra ganha o vetor dele: a
 * segunda pilha de uma pilha com mínimo, as vendas que o método do nó percorre.
 */
export function anotarEsquecidos(passos: Passo[]) {
  /** De cada campo, se ele é o que o desenho mostra em todos os passos. */
  const mostra = new Map<string, boolean>();
  const usam = new Map<string, Set<string>>();
  const vistos = new Set<unknown>();
  for (const p of passos) {
    const q = p.quadros[p.quadros.length - 1];
    if (q) for (const n of p.daLinha ?? []) (usam.get(q.funcao) ?? usam.set(q.funcao, new Set()).get(q.funcao)!).add(n);
    for (const d of p.desenhos) {
      const o = d.cena && d.forma !== 'grafo' && d.forma !== 'árvore' ? p.montao[String(d.id)] : undefined;
      if (!o?.campos || vistos.has(d.cena)) continue;
      vistos.add(d.cena);
      const escritos = escritosEm(d).slice().sort().join();
      for (const [campo, v] of Object.entries(o.campos)) {
        const c = ehRef(v) ? p.montao[String(v.ref)] : undefined;
        if (!deValores(c)) continue;
        const k = `${d.id}.${campo}`;
        mostra.set(k, mostra.get(k) !== false && c.itens.map((x) => x.texto ?? '').sort().join() === escritos);
      }
    }
  }
  const citados = new Set([...usam.values()].flatMap((s) => [...s]));
  const novo = (id: number, nome: string, antes: Passo | undefined, p: Passo): Desenho => {
    const [a, b] = [antes, p].map((x) => x?.montao[String(id)]?.itens ?? []);
    const escritas = b.flatMap((v, k) => (antes?.montao[String(id)] && a[k]?.texto !== v.texto ? [[k, k]] : []));
    return { id, forma: 'vetor', nomes: [nome], marcas: { lidas: [], escritas, passadas: [], linhas: [] } };
  };
  // `isto.inicio` que já aponta para uma casa tem o lugar dele
  const apontam = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => [...(d.apontam ?? []).map(([n]) => n), ...(d.apontados ?? []).map((a) => a.nome)].map((n) => `${d.id}.${n.replace(/^.*\./, '')}`))));
  for (const p of passos) {
    const q = p.quadros[p.quadros.length - 1];
    const isto = q?.variaveis.find((v) => v.nome === 'isto')?.valor;
    if (!ehRef(isto) || q.funcao === 'construtor' || !p.desenhos.some((d) => d.id === isto.ref && d.cena)) continue;
    const campos = Object.entries(p.montao[String(isto.ref)]?.campos ?? {}).filter(([c, v]) => !ehRef(v) && v.tipo !== 'nulo' && usam.get(q.funcao)?.has(c) && !apontam.has(`${isto.ref}.${c}`));
    if (campos.length) p.semLugar = campos.map(([c]) => c);
  }
  passos.forEach((p, i) => {
    for (const d of [...p.desenhos]) {
      const o = d.cena ? p.montao[String(d.id)] : undefined;
      for (const [campo, v] of Object.entries(o?.campos ?? {})) {
        if (d.forma !== 'grafo' && ehRef(v) && p.montao[String(v.ref)]?.entradas && citados.has(campo) && !p.desenhos.some((x) => x.id === v.ref)) {
          // o dicionário que o objeto guarda ao lado da lista, e que o programa consulta
          p.desenhos.push({ ...novo(v.ref, `${d.nomes[0] ? `${d.nomes[0]}.` : ''}${campo}`, undefined, p), forma: 'dicionário', espera: d.espera });
          continue;
        }
        if (!ehRef(v) || mostra.get(`${d.id}.${campo}`) !== false || p.desenhos.some((x) => x.id === v.ref)) continue;
        // só quando se sabe qual é o que o desenho mostra
        if ([...mostra].some(([k, sim]) => sim && k.startsWith(`${d.id}.`))) p.desenhos.push({ ...novo(v.ref, `${d.nomes[0] ? `${d.nomes[0]}.` : ''}${campo}`, passos[i - 1], p), espera: d.espera });
      }
    }
    const q = p.quadros[p.quadros.length - 1];
    const isto = q?.variaveis.find((v) => v.nome === 'isto')?.valor;
    if (!ehRef(isto) || q.funcao === 'construtor' || !p.cobertas?.includes(isto.ref)) return;
    const no = p.desenhos.find((d) => d.cena?.pecas.some((x) => x.chave === `o${isto.ref}`));
    if (!no) return;
    for (const [campo, v] of Object.entries(p.montao[String(isto.ref)]?.campos ?? {})) {
      const c = ehRef(v) ? p.montao[String(v.ref)] : undefined;
      if (!deValores(c) || !c.itens.length || !usam.get(q.funcao)?.has(campo) || p.desenhos.some((x) => x.id === v.ref)) continue;
      const escritos = escritosEm(no, `o${isto.ref}`).join(' ');
      if (!c.itens.every((x) => escritos.includes(x.texto ?? ''))) p.desenhos.push(novo(v.ref!, `isto.${campo}`, undefined, p));
    }
  });
}

/** O texto que `nome` guarda no passo: `t`, `isto.frase`. */
export function textoDe(p: Passo, nome: string): string | null {
  const [raiz, ...campos] = nome.split('.');
  let v: Valor | undefined = variaveisDe(p).find((x) => x.nome === raiz)?.valor;
  for (const c of campos) v = ehRef(v) ? p.montao[String(v.ref)]?.campos?.[c] : undefined;
  return v?.tipo === 'texto' ? (v.texto ?? '').replace(/^"([\s\S]*)"$/, '$1') : null;
}

/** Os textos que a função de agora lê letra por letra. */
export function letrasDaFuncao(p: Passo): EmLetras[] {
  return (p.letras ?? []).flatMap((x) => {
    const todas = x.bits === undefined ? letrasDe(textoDe(p, x.nome) ?? '') : [...x.bits.toString(2).padStart(x.total, '0')].reverse();
    // um texto cortado ou com sinais escritos de outro jeito não tem as posições certas
    if (!todas.length || todas.length !== x.total) return [];
    const [de, ate] = janela({ marcas: { escritas: [], linhas: [], ...x.marcas }, apontados: x.apontados }, 0, todas.length, LETRAS);
    return [{ nome: x.nome, circular: x.circular, bits: x.bits, letras: todas.slice(de, ate), de, total: todas.length, indices: x.apontados.filter((a) => a.valor >= Math.max(de, 0) - (de ? 0 : 1) && a.valor < ate + (ate === todas.length ? 1 : 0)), passadas: x.marcas.passadas, trecho: x.trecho }];
  });
}

/** `la * 5 + ca` diz uma linha e uma coluna da tabela que mora no vetor; `5 * i`, só a linha. */
export function linhaEColuna(a: Apontado): [string, string | null] | null {
  const m = /^\(?([^()]+?)\)? \* (\S+)(?: \+ (.+))?$/u.exec(a.nome);
  if (!m || (!m[3] && /^[^\d]/.test(m[1]))) return null;
  return m[3] ? [m[1], m[3]] : [m[2], null];
}
/** Os nomes das linhas e os das colunas de um vetor em que mora uma tabela de `largura` colunas, cada um uma vez. */
export function emLinhasEColunas(xs: Apontado[], largura: number): [{ nome: string; valor: number }[], { nome: string; valor: number }[]] {
  const [ls, cs] = [new Map<string, number>(), new Map<string, number>()];
  for (const a of xs) {
    const [l, c] = linhaEColuna(a) ?? [];
    if (!l) continue;
    ls.set(l, Math.floor(a.valor / largura));
    if (c) cs.set(c, a.valor % largura);
  }
  return [[...ls].map(([nome, valor]) => ({ nome, valor })), [...cs].map(([nome, valor]) => ({ nome, valor }))];
}

/** Um índice à vista: em cima de uma casa ou uma antes da primeira ou depois da última. */
export const cabeNoVetor = (a: Apontado, n: number) => a.eixo === 0 && a.valor >= -1 && a.valor <= n;
/** Está fora do trecho em que a função trabalha? A posição que uma variável aponta (o pivô, no fim do trecho) está em jogo. */
export const foraDoTrecho = (t: [number, number] | undefined, k: number, apontados: Pick<Apontado, 'valor' | 'guarda' | 'longe' | 'acaba'>[] = []) => !!t && (k < t[0] || k > t[1]) && !apontados.some((a) => a.valor === k && !a.guarda && !a.longe && !a.acaba);
export const FORA = 0.72;

/**
 * O trecho dividido onde os desenhos mudam muito de tamanho de uma vez: os nós
 * soltos, enquanto são criados, e a lista deles, depois. Cada corte move a cena,
 * e por isso só vale quando o que se ganha de letra é bastante, por bastante tempo.
 */
function emFases(passos: Passo[], estreita: boolean): Passo[][] {
  const N = passos.length;
  if (N < 24 || !passos.some((p) => p.desenhos.some((d) => d.cena))) return [passos];
  // o que importa é o lado que aperta: a tela deitada é bem mais larga do que alta
  const razao = estreita ? 1 : 2.8;
  const POUCO = estreita ? 150 : 110;
  const partes = Math.min(48, Math.floor(N / 6));
  const corte = (i: number) => Math.round((i * N) / partes);
  const tamanhos = Array.from({ length: partes }, (_, i) => {
    const m = new Map<number, number>();
    const vistos = new Set<unknown>();
    for (const p of passos.slice(corte(i), corte(i + 1)))
      for (const d of p.desenhos) {
        if (!d.cena || d.forma === 'grafo' || vistos.has(d.cena)) continue;
        vistos.add(d.cena);
        const { largura: w, altura: h } = naTela(d, estreita);
        const fs = estreita || w < 420 ? 9 : fileirasDeNos(d.cena).fs.length;
        // uma fila comprida pode dobrar
        const m1 = Math.min(Math.max(w / razao, h), fs === 1 ? Math.max(w / 2 / razao, h * 2) : Infinity, !estreita && emDuasColunas(d) ? Math.max((w * 2) / razao, h * 0.6) : Infinity);
        m.set(d.id, Math.max(m.get(d.id) ?? POUCO, m1));
      }
    return m;
  });
  /** O quanto a fase aperta: a soma, passo a passo, do maior que cada desenho fica nela. */
  const aperto = (a: number, b: number) => {
    const m = new Map<number, [number, number]>();
    for (let i = a; i < b; i++) for (const [id, x] of tamanhos[i]) {
      const [n, k] = m.get(id) ?? [0, 0];
      m.set(id, [Math.max(n, x), k + 1]);
    }
    return Math.max(0, ...[...m.values()].map(([n, k]) => k * Math.log(n / POUCO)));
  };
  const minimo = Math.max(1, Math.ceil(partes * 0.12));
  const maiorEm = (a: number, b: number) => Math.max(POUCO, ...tamanhos.slice(a, b).flatMap((m) => [...m.values()]));
  /** Encolher no meio do programa incomoda mais do que crescer. */
  const preco = (a: number, k: number, b: number) => (maiorEm(k, b) > maiorEm(a, k) ? 0.24 : 0.12) * partes;
  let melhor = { custo: aperto(0, partes), cortes: [] as number[] };
  for (let i = minimo; i <= partes - minimo; i++) {
    const um = aperto(0, i) + preco(0, i, partes);
    const c = um + aperto(i, partes);
    if (c < melhor.custo) melhor = { custo: c, cortes: [i] };
    if (um >= melhor.custo) continue;
    for (let j = i + minimo; j <= partes - minimo; j++) {
      const d = um + aperto(i, j) + preco(i, j, partes) + aperto(j, partes);
      if (d < melhor.custo) melhor = { custo: d, cortes: [i, j] };
    }
  }
  const ks = [0, ...melhor.cortes.map(corte), N];
  return ks.slice(1).map((ate, i) => passos.slice(ks[i], ate));
}

/** A partir de quantos andares uma árvore fica melhor deitada numa tela deitada. */
const FUNDA = 7;
/** Dois nomes de variável, um em cima do outro. */
function nomesBatem(c: Cena): boolean {
  const xs = c.pecas.filter((q) => q.tipo === 'texto' && q.chave?.startsWith('nome:') && q.texto).map((q) => { const w = q.texto!.length * 7.4; return { y: q.y!, x: q.x! - (q.ancora === 'middle' ? w / 2 : q.ancora === 'end' ? w : 0), w }; });
  return xs.some((a, i) => xs.slice(0, i).some((b) => Math.abs(a.y - b.y) < 11 && a.x < b.x + b.w && b.x < a.x + a.w));
}
/** O tamanho dos desenhos do núcleo nos passos de uma fase. */
function medirCenas(passos: Passo[], estreita: boolean, fundas: Set<number>, encurta: Map<number, Encurta>, rasas: Set<number>): Cenas {
  const t: Cenas = { cena: new Map(), dobradas: new Map(), soArvore: new Map(), achatada: new Map(), perto: new Map(), recuada: new Map(), virados: new Map(), comNotas: new Map() };
  const emFila = new Map<number, number>();
  const maisCheio = new Map<number, number>();
  const semDescer = new Set<number>();
  const semAchatar = new Set<number>();
  const vistos = new Set<unknown>();
  for (const p of passos)
    for (const desenho of p.desenhos) {
      const d = comPares(desenho, p, estreita);
      if (!d.cena) continue;
      const c = t.cena.get(d.id) || [0, 0];
      const agora = naTela(d, estreita);
      if (d.forma === 'grafo') {
        // enquanto é montado, um grafo é uma fileira de vértices soltos, bem mais larga: vale a forma com mais ligações
        const cheio = d.cena.pecas.reduce((n, q) => n + (q.tipo === 'linha' ? 1 : ehNo(q) ? 1e3 : 0), 0);
        const virado = estreita ? grafoEmPe(d) : grafoDeitado(d);
        if (cheio > (maisCheio.get(d.id) ?? 0)) t.virados.delete(d.id);
        if (virado && cheio >= (maisCheio.get(d.id) ?? 0)) t.virados.set(d.id, [Math.max(t.virados.get(d.id)?.[0] ?? 0, virado.largura), Math.max(t.virados.get(d.id)?.[1] ?? 0, virado.altura)]);
        const curto = encurta.get(d.id);
        if (curto && cheio >= (maisCheio.get(d.id) ?? 0)) {
          const [r, u] = [chegarPerto(d, curto), cheio > (maisCheio.get(d.id) ?? 0) ? [0, 0] : (t.perto.get(d.id) ?? [0, 0])];
          t.perto.set(d.id, [Math.max(u[0], r.largura), Math.max(u[1], r.altura)]);
        }
        if (cheio >= (maisCheio.get(d.id) ?? 0)) t.cena.set(d.id, cheio > (maisCheio.get(d.id) ?? 0) ? [agora.largura, agora.altura] : [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
        maisCheio.set(d.id, Math.max(cheio, maisCheio.get(d.id) ?? 0));
      } else t.cena.set(d.id, [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
      if (estreita && d.forma === 'árvore') {
        const r = deLado(d, p);
        const m = t.recuada.get(d.id) ?? { w: 0, h: 0, vezes: 0, contra: 0, varios: false, serve: false };
        m.vezes++;
        // um filho sozinho, de um lado do pai, diz se é o esquerdo ou o direito: só passa enquanto a árvore é montada
        if (!r || r.deUm || r.poucos) m.contra++;
        if (r && !r.deDois) m.varios = true;
        if (r && !r.poucos) m.serve = true;
        if (r) [m.w, m.h] = [Math.max(m.w, r.largura), Math.max(m.h, r.altura)];
        t.recuada.set(d.id, m);
      }
      const colunas = estreita ? deOutroJeito(d) : fundas.has(d.id) ? arvoreDeitada(d) : emDuasColunas(d);
      if (colunas) t.virados.set(d.id, [Math.max(t.virados.get(d.id)?.[0] ?? 0, colunas.largura), Math.max(t.virados.get(d.id)?.[1] ?? 0, colunas.altura)]);
      const baixa = d.forma === 'árvore' ? achatar(agora, estreita) : null;
      if (baixa && nomesBatem(baixa)) semAchatar.add(d.id);
      if (baixa) t.achatada.set(d.id, [Math.max(t.achatada.get(d.id)?.[0] ?? 0, baixa.largura), Math.max(t.achatada.get(d.id)?.[1] ?? 0, baixa.altura)]);
      const [estreitada, nela] = [estreita ? notasEmbaixo(d) : null, t.comNotas.get(d.id) ?? [0, 0]];
      if (estreitada) t.comNotas.set(d.id, [Math.max(nela[0], estreitada.largura), Math.max(nela[1], estreitada.altura)]);
      else if (d.forma === 'árvore' && d.cena.pecas.some(ehNo)) semDescer.add(d.id);
      const so = soArvore(d.cena);
      if (so) t.soArvore.set(d.id, [Math.max(t.soArvore.get(d.id)?.[0] ?? 0, so.largura), Math.max(t.soArvore.get(d.id)?.[1] ?? 0, so.altura)]);
      // o que é sempre uma fila, com no máximo um ou outro nó solto, pode dobrar
      const { fs, maior: m } = fileirasDeNos(d.cena);
      const soltos = fs.reduce((n, f, i) => n + (i === m ? 0 : f.nos.length), 0);
      emFila.set(d.id, soltos > 2 || fs.length > 2 || emFila.get(d.id) === 0 ? 0 : Math.max(emFila.get(d.id) ?? 1, fs[m]?.nos.length ?? 1));
    }
  // (com muitos andares ela já é a forma de sempre)
  for (const id of semAchatar) if (rasas.has(id)) t.achatada.delete(id);
  // só quando em todos os passos dá, e a árvore fica bem mais estreita
  for (const [id, [w]] of t.comNotas) if (semDescer.has(id) || w > (t.cena.get(id)?.[0] ?? 0) * 0.88) t.comNotas.delete(id);
  // o grafo que em algum passo não vira (as notas que chegam mudam a proporção dele) fica sempre deitado: ele não caberia no lugar do virado
  for (const p of passos)
    for (const desenho of p.desenhos) {
      if (desenho.forma !== 'grafo' || !t.virados.has(desenho.id)) continue;
      const d = comPares(desenho, p, estreita);
      const cheio = (d.cena?.pecas ?? []).reduce((n, q) => n + (q.tipo === 'linha' ? 1 : ehNo(q) ? 1e3 : 0), 0);
      if (cheio >= maisCheio.get(d.id)! && !(estreita ? grafoEmPe(d) : grafoDeitado(d))) t.virados.delete(d.id);
    }
  // enquanto as listas são só uma ou duas, elas continuam como estão
  for (const p of passos)
    for (const desenho of p.desenhos) {
      const d = comPares(desenho, p, estreita);
      const [w, h] = t.virados.get(d.id) ?? [0, 0];
      if (!w || !d.cena || d.forma === 'grafo' || (estreita ? !/^(árvore|tabela_hash)$/.test(d.forma) || deOutroJeito(d) : fundas.has(d.id) ? arvoreDeitada(d) : emDuasColunas(d))) continue;
      const c = naTela(d, estreita);
      t.virados.set(d.id, [Math.max(w, c.largura), Math.max(h, c.altura)]);
    }
  // uma fila de poucos nós não se quebra: numa linha só se vê que é uma lista
  for (const [id, n] of emFila) if (n > 5) t.dobradas.set(id, [2, 3, 4].filter((k) => n / k >= 1.5).map((k) => ({ porLinha: Math.ceil(n / k), w: 0, h: 0 })));
  for (const p of passos)
    for (const d of p.desenhos)
      if (d.cena && !vistos.has(d.cena)) {
        vistos.add(d.cena);
        for (const x of t.dobradas.get(d.id) ?? []) {
          const c = dobrar(naTela(d, false), x.porLinha, donosDosTextos(d));
          [x.w, x.h] = [Math.max(x.w, c.largura), Math.max(x.h, c.altura)];
        }
      }
  return t;
}

/** De cada vetor de textos: se ele continua podendo ser um quadro, com uma linha embaixo da outra, e os tamanhos que as linhas já tiveram. */
type Quadro = { serve: boolean; tamanhos: Set<number>; quase: boolean; sinais: boolean; itens?: number; cresce?: boolean; palavras?: boolean };
/**
 * Textos todos do mesmo tamanho são as linhas de um quadro: um desenho feito de
 * poucos sinais (`#..#`), ou a grade de uma cifra. Um quadro em que o programa
 * cola uma letra em cada linha passa por momentos com uma linha maior do que as
 * outras; palavras soltas quase do mesmo tamanho não são isso.
 */
function verQuadro(q: Quadro, xs: Valor[]) {
  const ts = xs.map((x) => (x.tipo === 'texto' ? (x.texto ?? '').replace(/^"([\s\S]*)"$/, '$1') : null));
  if (ts.some((x) => x === null)) return void (q.serve = false);
  const ns = ts.map((x) => x!.length);
  const [a, b] = [Math.min(...ns), Math.max(...ns)];
  if (b - a > 1) return void (q.serve = false);
  if (a !== b) q.quase = true;
  else if (ts.length > 2 || q.tamanhos.size) q.tamanhos.add(a);
  // palavras têm letras variadas; um desenho repete meia dúzia de sinais
  const sinais = new Set(ts.join(''));
  // uma lista que vai ganhando palavras de letras até ficar bem mais alta do que larga é uma lista de palavras, e não uma grade
  if (q.itens !== undefined && q.itens !== xs.length) q.cresce = true;
  q.itens = xs.length;
  q.palavras = (q.palavras ?? true) && [...sinais].every((c) => /\p{L}/u.test(c));
  q.sinais &&= sinais.size <= 8 && [...sinais].some((c) => !/[\p{L}\d]/u.test(c));
}
const ehQuadro = (q: Quadro, itens: number) => q.serve && !(q.cresce && q.palavras && itens > 2 * Math.max(0, ...q.tamanhos)) && Math.max(0, ...q.tamanhos) >= 4 && (q.quase ? q.tamanhos.size > 2 : itens > 3 || q.sinais) && (q.quase || q.tamanhos.size === 1 || q.sinais);

export function medir(passos: Passo[], estreita: boolean): Tamanhos {
  const t: Tamanhos = { itens: new Map(), letras: new Map(), chaves: new Map(), figuras: new Map(), dePalavras: new Set(), desenhadas: new Set(), fases: [], faseDe: new Map(), porNumero: new Map(passos.map((p) => [p.passo, p])), ordem: new Map(), nomes: new Map(), textos: new Map(), linha: new Map(), linhaSo: new Map(), mapas: new Set(), maisNome: new Map(), filas: acharFilas(passos), pelaClasse: new Set(), titulo: new Map(), eixos: new Map(), tabela: new Map(), metade: new Map(), prontas: new Map(), encurta: new Map(), rasas: new Set(), dobra: new Map(), linhaEColuna: new Map(), desiguais: new Set(), comColecao: new Set(), chaveComposta: new Set(), parDePares: new Set(), soChaves: new Set(), fileiras: new Map(), antes: new Set(), depois: new Set(), alvos: alvosDasJanelas(passos), janelas: new Map() };
  const maior = (m: Map<number, number>, id: number, n: number) => m.set(id, Math.max(m.get(id) ?? 0, n));
  const medidos = new Map<number, Set<unknown>>();
  const ultimos = new Map<string, Valor[]>();
  const comValor = new Set<number>();
  const quadros = new Map<number, Quadro>();
  /** De cada nome, os vetores que ele já teve na mão. */
  const deCadaNome = new Map<string, Set<number>>();
  const comNumeros = new Set<number>();
  for (const p of passos) {
    for (const x of emLetras(p)) {
      const [n, c] = t.textos.get(x.nome) ?? [0, 0];
      t.textos.set(x.nome, [Math.max(n, x.letras.length), c]);
      for (const i of x.indices) if (i.valor < 0 || i.valor >= x.total) (i.valor < 0 ? t.antes : t.depois).add(x.nome);
    }
    for (const doNucleo of p.desenhos) {
      const d = tabelaInteira(doNucleo, p);
      if (!t.ordem.has(d.id)) t.ordem.set(d.id, t.ordem.size);
      if (d.dobra) t.dobra.set(d.id, d.dobra);
      maior(t.titulo, d.id, textoDoTitulo(d).length);
      if (d.cena) {
        t.desenhadas.add(d.id);
        const casas = casasDoDesenho(comPares(d, p, estreita));
        if (casas) t.fileiras.set(d.id, [Math.max(t.fileiras.get(d.id)?.[0] ?? 0, casas.length), Math.max(t.fileiras.get(d.id)?.[1] ?? 0, ...casas.map((q) => q.texto?.length ?? 0))]);
        continue;
      }
      const naLinha = new Map<number, number>();
      for (const a of d.apontados ?? []) if (a.eixo === 0) naLinha.set(a.valor, (naLinha.get(a.valor) ?? -1) + a.nome.length + 1);
      for (const n of naLinha.values()) maior(t.linha, d.id, n);
      if (d.forma === 'matriz') for (const a of d.apontados ?? []) if (a.eixo === 0) maior(t.linhaSo, d.id, a.nome.length);
      if (d.forma !== 'matriz') {
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        for (const a of d.apontados ?? []) if (cabeNoVetor(a, n) && (a.valor < 0 || a.valor >= n)) (a.valor < 0 ? t.antes : t.depois).add(d.id);
      } else {
        const casas = d.grade!.slice(0, 8).flatMap((l) => p.montao[String(l)]?.itens?.slice(0, 8) ?? []);
        if (casas.some((v) => v.tipo === 'inteiro' || v.tipo === 'real' || ehRef(v))) comNumeros.add(d.id);
        else if (casas.length) t.mapas.add(d.id);
        const eixos = t.eixos.get(d.id) ?? [new Set(), new Set()];
        for (const a of d.apontados ?? []) eixos[a.eixo].add(a.nome);
        t.eixos.set(d.id, eixos);
      }
      if (d.forma === 'matriz') {
        const [l, c] = t.tabela.get(d.id) ?? [1, 1];
        const deCada = d.grade!.map((x) => p.montao[String(x)]?.itens?.length ?? 0);
        t.tabela.set(d.id, [Math.max(l, deCada.length), Math.max(c, ...deCada)]);
        if (new Set(deCada).size > 1) t.desiguais.add(d.id);
        for (const c of d.chavesDasLinhas ?? []) maior(t.chaves, d.id, c.length);
        for (const c of linhasComNome(d) ?? []) maior(t.chaves, d.id, c.length);
        for (const c of d.chavesDasColunas ?? []) maior(t.letras, d.id, Math.min(12, c.length));
      }
      const ids = d.forma === 'matriz' ? d.grade! : [d.id];
      for (const id of ids) {
        const o = p.montao[String(id)];
        if (!o || medidos.get(d.id)?.has(o)) continue;
        // o mesmo vetor pode ser a linha de uma tabela e ter o nome dele também
        (medidos.get(d.id) ?? medidos.set(d.id, new Set()).get(d.id)!).add(o);
        const xs = o.itens || (o.entradas || []).map((e) => e[1]);
        maior(t.itens, d.id, xs.length);
        if (o.entradas && xs.some((x) => ehRef(x) && p.montao[String(x.ref)]?.itens)) t.comColecao.add(d.id);
        if (pelaClasse(xs, p)) t.pelaClasse.add(d.id);
        if (o.entradas?.some(([k]) => ehRef(k))) t.chaveComposta.add(d.id);
        if (o.entradas?.some(([k, v]) => ehRef(k) && ehRef(v))) t.parDePares.add(d.id);
        if (o.entradas?.length) {
          const corpos = o.entradas.map(([, v]) => (ehRef(v) && p.montao[String(v.ref)]?.curto) || '');
          if (corpos.every((c) => c.length > CORPO)) t.soChaves.add(d.id);
          else (t.soChaves.delete(d.id), comValor.add(d.id));
        }
        const escrita = escritaDe(p, t.pelaClasse.has(d.id));
        if (d.forma === 'vetor' && o.itens?.length) {
          const q = quadros.get(d.id) ?? { serve: true, tamanhos: new Set(), quase: false, sinais: true };
          quadros.set(d.id, q);
          if (q.serve) verQuadro(q, o.itens);
for (const n of d.nomes) (deCadaNome.get(n) ?? deCadaNome.set(n, new Set()).get(n)!).add(d.id);
        }
        // num vetor que muda uma casa por passo, só a casa nova ainda não foi medida
        let maisComprido = 0;
        const antes = ultimos.get(`${d.id}/${id}`);
        ultimos.set(`${d.id}/${id}`, xs);
        for (let i = 0; i < xs.length && i < 300; i++) {
          const x = xs[i];
          if (antes && antes[i] === x && x.texto !== undefined) continue;
          maisComprido = Math.max(maisComprido, escrita(x).length);
        }
        maior(t.letras, d.id, maisComprido);
        for (const e of (o.entradas || []).slice(0, 300)) maior(t.chaves, d.id, naChave(e[0], p).length);
      }
    }
  }
  for (const id of comValor) t.soChaves.delete(id);
  acharMetades(t, passos);
  const deLista = new Set([...deCadaNome.values()].filter((ids) => ids.size > 2).flatMap((ids) => [...ids]));
  for (const [id, q] of quadros) if ((t.itens.get(id) ?? 0) > 2 && ehQuadro(q, t.itens.get(id)!)) {
    t.figuras.set(id, Math.max(...q.tamanhos) + (q.quase ? 1 : 0));
    // um quadro de letras é um só: uma variável que passa por vários vetores de palavras guarda listas
    if (!q.sinais && !q.quase && (t.itens.get(id)! > 8 || deLista.has(id))) t.dePalavras.add(id);
  }
  for (const id of comNumeros) t.mapas.delete(id);
  // com o tamanho das casas decidido, quantas fileiras de nomes cabem embaixo delas
  const quantas = (xs: { nome: string; valor: number }[], passoX: number) => 1 + Math.max(-1, ...fileirasEm(xs, 1e6, passoX));
  for (const p of passos) {
    for (const x of emLetras(p)) {
      const [n, c] = t.textos.get(x.nome)!;
      t.textos.set(x.nome, [n, Math.max(c, quantas(x.indices.map((i) => ({ ...i, valor: i.valor - x.de })), LETRA + VAO))]);
    }
    for (const doNucleo of p.desenhos) {
      const d = tabelaInteira(doNucleo, p);
      if (d.apontados?.length && !d.cena && d.forma !== 'matriz') {
        const juntos = new Map<number, number>();
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        const cabem = d.apontados.filter((a) => cabeNoVetor(a, n));
        for (const a of cabem) juntos.set(a.valor, (juntos.get(a.valor) ?? -1) + a.nome.length + 1);
        maior(t.maisNome, d.id, Math.max(0, ...juntos.values()));
        maior(t.nomes, d.id, quantas(cabem, medidaDaCasa(t, d.id, estreita).w + VAO));
      } else if (d.apontados?.length && !d.cena) {
        // na tabela de casas juntas, a mais apertada
        maior(t.nomes, d.id, quantas(d.apontados.filter((a) => a.eixo === 1), tamanhoDaCasa(t.letras.get(d.id) || 1, 46, 14).w + VAO));
      }
    }
  }
  for (const p of passos)
    for (const d of p.desenhos) {
      const pares = d.dobra ? (d.apontados ?? []).flatMap((a) => linhaEColuna(a) ?? []) : [];
      if (!pares.length) continue;
      const conta = (quais: { nome: string; valor: number }[], de: (n: string) => number) => Math.max(0, ...quais.map((x) => quais.filter((y) => y.valor === x.valor).reduce((n, y) => n + de(y.nome), 0)));
      const [ls, cs] = emLinhasEColunas(d.apontados!, d.dobra!);
      const antes = t.linhaEColuna.get(d.id) ?? [0, 0];
      t.linhaEColuna.set(d.id, [Math.max(antes[0], conta(ls, (n) => n.length + 1)), Math.max(antes[1], conta(cs, () => 1))]);
    }
  /** As árvores que chegam a ter muitos andares e são mais altas do que largas. */
  const fundas = new Set(estreita ? [] : passos.flatMap((p) => p.desenhos.flatMap((d) => (d.forma === 'árvore' && d.cena && d.cena.altura > d.cena.largura * 0.8 && andaresDe(d.cena) >= FUNDA && arvoreDeitada(d) ? [d.id] : []))));
  t.encurta = acharCurtos(passos, estreita);
  const andares = new Map<number, number>();
  for (const p of passos) for (const d of p.desenhos) if (d.forma === 'árvore' && d.cena) maior(andares, d.id, fileirasDeNos(d.cena).fs.length);
  t.rasas = new Set([...andares].flatMap(([id, n]) => (n < 5 ? [id] : [])));
  t.fases = emFases(passos, estreita).map((ps, i) => {
    for (const p of ps) t.faseDe.set(p, i);
    return medirCenas(ps, estreita, fundas, t.encurta, t.rasas);
  });
  acharProntas(t, passos, estreita);
  // se a árvore pode vir recuada, isso vale do começo ao fim
  const recuos = new Map<number, { vezes: number; contra: number; varios: boolean; serve: boolean }>();
  for (const f of t.fases) for (const [id, m] of f.recuada) { const r = recuos.get(id) ?? { vezes: 0, contra: 0, varios: false, serve: false }; recuos.set(id, { vezes: r.vezes + m.vezes, contra: r.contra + m.contra, varios: r.varios || m.varios, serve: r.serve || m.serve }); }
  for (const f of t.fases) for (const [id, m] of f.recuada) Object.assign(m, recuos.get(id));
  return t;
}

/** De cada grafo, o quanto as ligações dele encurtam: o mesmo do começo ao fim, para os vértices não andarem. */
function acharCurtos(passos: Passo[], estreita: boolean): Map<number, Encurta> {
  const [r, larguras, vistos, nao] = [new Map<number, Encurta>(), new Map<number, number>(), new Set<unknown>(), new Set<number>()];
  for (const p of passos)
    for (const desenho of p.desenhos) {
      if (desenho.forma !== 'grafo' || !desenho.cena || nao.has(desenho.id) || vistos.has(desenho.cena)) continue;
      vistos.add(desenho.cena);
      const d = comPares(desenho, p, estreita);
      if (!d.cena!.pecas.some((q) => q.tipo === 'linha')) continue;
      const k = quantoEncurta(d);
      if (k) r.set(d.id, osDois(k, r.get(d.id) ?? k));
      else nao.add(d.id);
      larguras.set(d.id, Math.max(larguras.get(d.id) ?? 0, d.cena!.largura));
    }
  for (const id of nao) r.delete(id);
  for (const [id, k] of r) if (!valeEncurtar(k, larguras.get(id)!)) r.delete(id);
  return r;
}

/** O que ainda tem no máximo metade das casas não precisa do lugar inteiro: a cena cresce uma vez só, e a letra é maior até lá. */
function acharMetades(t: Tamanhos, passos: Passo[]) {
  const vidas = new Map<number, { de: number; n: [number, number][]; so: boolean }>();
  for (const [i, p] of passos.entries())
    for (const d of p.desenhos) {
      if (d.cena || !(d.forma === 'matriz' ? (t.tabela.get(d.id)?.[0] ?? 0) > 5 : (t.itens.get(d.id) ?? 0) > 5)) continue;
      const o = p.montao[String(d.id)];
      const n = d.forma === 'matriz' ? d.grade!.length : (o?.itens ?? o?.entradas)?.length ?? 0;
      const v = vidas.get(d.id) ?? vidas.set(d.id, { de: p.passo, n: [], so: true }).get(d.id)!;
      const antes = v.n[v.n.length - 1]?.[1] ?? 0;
      if (n < antes) v.so = false;
      // quem escreve a casa nova é a linha de antes, e já nela a casa aparece
      if (n !== antes || !v.n.length) v.n.push([passos[Math.max(0, i - 1)].passo, n]);
    }
  const fim = passos[passos.length - 1].passo;
  for (const [id, v] of vidas) {
    const total = v.n[v.n.length - 1][1];
    const metade = Math.ceil(total / 2);
    const ate = v.n.find(([, n]) => n > metade)?.[0] ?? v.de;
    if (!v.so || (ate - v.de) * 5 < fim - v.de) continue;
    const [l, c] = t.tabela.get(id) ?? [0, 0];
    t.metade.set(id, { ate, itens: metade, tabela: [Math.min(l, metade), c] });
  }
}
/** Enquanto uma lista é montada, o nó novo espera solto embaixo dela. Pronta, ela não precisa mais desse lugar. */
function acharProntas(t: Tamanhos, passos: Passo[], estreita: boolean) {
  const vidas = new Map<number, { passo: number; i: number; w: number; h: number }[]>();
  passos.forEach((p, i) => {
    for (const d of p.desenhos) {
      if (!d.cena || d.forma === 'grafo') continue;
      const c = naTela(comPares(d, p, estreita), estreita);
      const v = vidas.get(d.id) ?? vidas.set(d.id, []).get(d.id)!;
      const u = v[v.length - 1];
      if (!u || u.w !== c.largura || u.h !== c.altura) v.push({ passo: p.passo, i, w: c.largura, h: c.altura });
    }
  });
  for (const [id, v] of vidas) {
    const area = Math.max(...v.map((x) => x.w)) * Math.max(...v.map((x) => x.h));
    let achou: { de: number; w: number; h: number } | undefined;
    let [w, h] = [0, 0];
    for (let k = v.length - 1; k > 0; k--) {
      [w, h] = [Math.max(w, v[k].w), Math.max(h, v[k].h)];
      if (w * h > area * 0.72) break;
      if (passos.length - v[k].i >= Math.max(20, passos.length * 0.15)) achou = { de: v[k].passo, w, h };
    }
    if (achou) t.prontas.set(id, achou);
  }
}
export const estaPronta = (t: Tamanhos, id: number, p: Passo) => { const m = t.prontas.get(id); return m && momentoDe(t, p).passo >= m.de ? m : undefined; };
/** Está na parte em que ela ainda é pequena? */
export const naMetade = (t: Tamanhos, id: number, p: Passo) => { 
  const m = t.metade.get(id);
  if (!m || momentoDe(t, p).passo >= m.ate) return undefined;
  const o = p.montao[String(id)];
  return ((o?.entradas ?? o?.itens)?.length ?? 0) > m.itens ? undefined : m;
};

/**
 * A estrutura que o programa cria de novo a cada volta, com o mesmo nome
 * (`grupos = grupos.ordenadoPor(...)`), é a mesma na cena: o tamanho e as
 * formas dela são os da maior.
 */
export function igualar(t: Tamanhos, papeis: Map<number, string>) {
  const grupos = new Map<string, number[]>();
  for (const id of t.ordem.keys()) {
    const papel = papeis.get(id);
    if (papel?.startsWith('v:') && papel.length > 2 && !t.desenhadas.has(id)) (grupos.get(papel) ?? grupos.set(papel, []).get(papel)!).push(id);
  }
  for (const ids of grupos.values()) {
    if (ids.length < 2) continue;
    for (const m of [t.itens, t.letras, t.chaves, t.nomes, t.linha, t.linhaSo, t.maisNome, t.titulo]) {
      const maior = Math.max(...ids.map((id) => m.get(id) ?? 0));
      if (maior) for (const id of ids) m.set(id, maior);
    }
    for (const s of [t.antes, t.depois]) if (ids.some((id) => s.has(id))) for (const id of ids) s.add(id);
  }
}

export const tamanhoDaCasa = (letras: number, casa = CASA, folga = 30, larga = LARGA + 120) => {
  // um texto comprido vem em letra um pouco menor, e a casa cresce até um limite
  const tam = letras > 10 ? 24 : 30;
  const w = Math.min(tam < 30 ? larga : LARGA, Math.max(casa, larguraDe(letras, tam) + folga));
  return { w, tam, cabe: Math.floor((w - Math.min(18, folga - 2)) / (tam * 0.6)) };
};

/** As listas que perdem o primeiro item e continuam com os outros. */
function acharFilas(passos: Passo[]): Set<number> {
  const [r, antes] = [new Set<number>(), new Map<number, Valor[]>()];
  const igual = (a: Valor, b: Valor) => (a.ref ?? a.texto) === (b.ref ?? b.texto);
  for (const p of passos)
    for (const d of p.desenhos) {
      const [xs, u] = [p.montao[String(d.id)]?.itens, antes.get(d.id)];
      if (!xs || xs === u || d.cena || r.has(d.id)) continue;
      antes.set(d.id, xs);
      if (u && xs.length && xs.length === u.length - 1 && !igual(u[0], xs[0]) && xs.every((x, k) => igual(x, u[k + 1]))) r.add(d.id);
    }
  return r;
}

/**
 * O que a parte à vista de uma estrutura enorme não pode deixar de fora: a casa
 * lida ou escrita, o item que acabou de entrar, o objeto que uma variável
 * segura e os índices, primeiro os que andam. Um índice parado (`metade`) não
 * prende a janela.
 */
function alvosDasJanelas(passos: Passo[]): Tamanhos['alvos'] {
  const r: Tamanhos['alvos'] = new Map();
  const MUITAS = 1;
  const grandes = new Set<number>();
  const valores = new Map<string, Set<number>>();
  const tamanhoDe = (p: Passo, d: Desenho) => (d.forma === 'matriz' ? Math.max(d.grade!.length, ...d.grade!.slice(0, 3).map((l) => p.montao[String(l)]?.itens?.length ?? 0)) : ((p.montao[String(d.id)]?.itens ?? p.montao[String(d.id)]?.entradas)?.length ?? 0));
  for (const p of passos)
    for (const d of p.desenhos) {
      if (d.cena) continue;
      if (!grandes.has(d.id) && tamanhoDe(p, d) > MUITAS) grandes.add(d.id);
      for (const a of d.apontados ?? []) {
        const k = `${d.id}/${a.eixo}/${a.nome}`;
        (valores.get(k) ?? valores.set(k, new Set()).get(k)!).add(a.valor);
      }
    }
  if (!grandes.size) return r;
  const antes = new Map<number, { itens: Valor[]; entradas: number; indices: Map<string, number>; alvos: [number[], number[]] }>();
  for (const p of passos)
    for (const doNucleo of p.desenhos) {
      if (doNucleo.cena || !grandes.has(doNucleo.id)) continue;
      const d = tabelaInteira(doNucleo, p);
      const o = p.montao[String(d.id)];
      const u = antes.get(d.id);
      const itens = d.forma === 'matriz' ? d.grade!.map((l): Valor => ({ tipo: 'ref', ref: l })) : (o?.itens ?? []);
      const entradas = o?.entradas?.length ?? 0;
      const indices = new Map((d.apontados ?? []).map((a) => [`${a.eixo}/${a.nome}`, a.valor]));
      const [m, vez] = [d.marcas, d.daVez ?? d.naVolta];
      const alvos = ([0, 1] as const).map((eixo) => {
        const casas = (ts: number[][] | undefined) => (ts ?? []).slice(0, 6).flatMap((t) => (d.forma === 'matriz' ? (eixo ? [t[1], ...(t[2] - t[1] < 4 ? [t[2]] : [])] : [t[0]]) : eixo ? [] : [t[0]]));
        const agora = [...(eixo || vez === undefined ? [] : [vez]), ...casas(m?.escritas), ...casas(m?.lidas)];
        if (!eixo && !agora.length) {
          const cresceu = u && (itens.length > u.itens.length || entradas > u.entradas);
          if (cresceu) agora.push(entradas > u.entradas ? entradas - 1 : itens.length > u.itens.length + 1 ? itens.length - 1 : Math.max(0, itens.findIndex((v, k) => u.itens[k] === undefined || (v.ref ?? v.texto) !== (u.itens[k].ref ?? u.itens[k].texto))));
        }
        // a casa que vai sair já está à vista no passo de antes, e a ponta de onde ela saiu continua
        if (!eixo && d.forma === 'vetor' && u && itens.length === u.itens.length - 1 && itens.length) {
          const saiu = u.itens.findIndex((v, k) => !itens[k] || (v.ref ?? v.texto) !== (itens[k].ref ?? itens[k].texto));
          const la = r.get(d.id)?.at(-1);
          if (la && !la.alvos[0].includes(saiu)) la.alvos[0].unshift(saiu);
          if (!agora.length) agora.push(Math.min(saiu, itens.length - 1));
        }
        const js = (d.apontados ?? []).filter((a) => a.eixo === eixo).sort((a, b) => valores.get(`${d.id}/${eixo}/${b.nome}`)!.size - valores.get(`${d.id}/${eixo}/${a.nome}`)!.size);
        agora.push(...js.filter((a) => u && u.indices.get(`${eixo}/${a.nome}`) !== a.valor).map((a) => a.valor));
        if (!eixo && itens.some((v) => ehRef(v)) && d.forma !== 'matriz') {
          const daLinha = new Set(p.daLinha);
          const mexidos = new Set([...(p.objetos?.escritas ?? []), ...(p.objetos?.lidas ?? []), ...variaveisDe(p).filter((v) => ehRef(v.valor) && (daLinha.has(v.nome) || !js.length)).map((v) => v.valor.ref!)]);
          if (mexidos.size) itens.forEach((v, k) => ehRef(v) && mexidos.has(v.ref) && agora.length < 8 && agora.push(k));
        }
        // sem nada acontecendo nela, a parte à vista continua onde estava
        return [...new Set([...agora, ...(agora.length ? [] : (u?.alvos[eixo].slice(0, 3) ?? [])), ...js.map((a) => a.valor)])].slice(0, 8);
      }) as [number[], number[]];
      antes.set(d.id, { itens, entradas, indices, alvos });
      (r.get(d.id) ?? r.set(d.id, []).get(d.id)!).push({ passo: p.passo, alvos, n: [Math.max(itens.length, entradas), d.forma === 'matriz' ? Math.max(0, ...d.grade!.map((l) => p.montao[String(l)]?.itens?.length ?? 0)) : 0] });
    }
  return r;
}

/** Onde começa a parte de `cabem` casas que mostra mais dos `alvos`: o primeiro sempre, e os outros se der. */
function melhorComeco(alvos: number[], total: number, cabem: number, antes: number | undefined): number {
  const xs = alvos.map((x) => Math.min(total - 1, Math.max(0, x)));
  if (!xs.length) return Math.min(antes ?? 0, total - cabem);
  const vale = (de: number) => xs.reduce((s, x, i) => s + (x >= de && x < de + cabem ? (i ? 1 / (i + 1) : 10) : 0), 0);
  // anda aos pulos, para a cena não deslizar a cada passo
  const pulo = Math.max(1, Math.floor(cabem / 2));
  const certo = Math.min(total - cabem, Math.max(0, Math.floor(xs[0] / pulo) * pulo - Math.floor(pulo / 2)));
  const comecos = [...(antes === undefined ? [] : [Math.min(antes, total - cabem)]), certo, ...xs.flatMap((x) => [x - cabem + 1, x])].map((k) => Math.min(total - cabem, Math.max(0, k)));
  return comecos.reduce((a, b) => (vale(b) > vale(a) + 1e-9 ? b : a));
}

/** Em que parte de uma estrutura enorme a linha está mexendo. */
export function janela(d: Pick<Desenho, 'marcas' | 'apontados' | 'daVez' | 'naVolta'> & { forma?: string; id?: number }, eixo: 0 | 1, total: number, cabem: number, t?: Tamanhos, p?: Passo): [number, number] {
  if (total <= cabem) return [0, total];
  const sabidos = d.id === undefined ? undefined : t?.alvos.get(d.id);
  if (sabidos && p) {
    const chave = `${d.id}/${eixo}/${cabem}`;
    let js = t!.janelas.get(chave);
    if (!js) {
      t!.janelas.set(chave, (js = new Map()));
      // numa lista que ainda vai crescer, a parte à vista já deixa o lugar dos próximos
      const vaiTer = sabidos.map((x) => x.n[eixo]);
      for (let i = vaiTer.length - 2; i >= 0; i--) vaiTer[i] = Math.max(vaiTer[i], vaiTer[i + 1]);
      let de: number | undefined;
      sabidos.forEach((x, i) => js!.set(x.passo, (de = melhorComeco(x.alvos[eixo], Math.max(cabem, vaiTer[i]), cabem, de))));
    }
    const de = js.get(moldeDe(p).passo) ?? js.get(p.passo);
    if (de !== undefined) return [Math.min(de, total - 1), Math.min(total, de + cabem)];
  }
  const m = d.marcas;
  const doTrecho = [...(m?.escritas || []), ...(m?.lidas || [])].map((x) => (d.forma === 'matriz' ? x[eixo] : x[0]));
  const vez = eixo ? undefined : (d.daVez ?? d.naVolta);
  const alvos = [...(vez === undefined ? [] : [vez]), ...doTrecho, ...(d.apontados ?? []).filter((a) => a.eixo === eixo && a.valor >= 0 && a.valor < total).map((a) => a.valor)];
  const de = melhorComeco(alvos, total, cabem, undefined);
  return [de, de + cabem];
}

export const nota = (m: Atores, chave: string, texto: string, x: number, y: number, anc: Ator['anc'] = 'c') => m.set(chave, novo({ forma: 'texto', x, y, texto, tam: 20, mono: false, apagado: 0.45, anc }));

/** `a.principal e a.apoio` vira `a.principal e apoio`: o dono é o mesmo. */
const semRepetir = (t: string) => t.split(' e ').map((n, i, xs) => (i && n.includes('.') && n.split('.')[0] === xs[0].split('.')[0] ? n.slice(n.indexOf('.') + 1) : n)).join(' e ');
const nomesDoTitulo = (d: Desenho) => { const ns = d.deLonge ? d.nomes.filter((n) => !d.deLonge!.includes(n)) : d.nomes; return ns.length ? ns : d.nomes; };
export const textoDoTitulo = (d: Desenho) => (d.rotulo ? cortar(d.rotulo, 30) : d.deFora ? cortar(semRepetir(d.deFora), 30) : d.nomes.length ? cortar(nomesDoTitulo(d).join(' e '), 30) : (d.titulo || d.forma).replace(/\s*#\d+$/, ''));
/** O nome da estrutura, como está no código. `W` é a largura do que fica embaixo: um nome mais largo do que isso fica no meio. */
export function titulo(m: Atores, d: Desenho, x: number, y: number, anc: Ator['anc'] = 'e', W = Infinity) {
  const t = textoDoTitulo(d);
  if (larguraDe(t.length, 25) > W) [x, anc] = [x + W / 2, 'c'];
  m.set(`bloco:${d.id}`, novo({ forma: 'texto', x, y, anc, texto: t, tam: 25, peso: 600, apagado: 0.2 }));
}
/** Um nome comprido na primeira ou na última casa, `j % tamanho(chave)`, chega para dentro do vetor em vez de invadir o vizinho. */
export const noBloco = (x: number, nome: string, meio: number, W: number) => {
  const sobra = W / 2 - larguraDe(nome.length, 26) / 2;
  return nome.length < 8 ? x : sobra <= 0 ? meio : Math.min(meio + sobra, Math.max(meio - sobra, x));
};
/** Nenhum outro nome na mesma fileira que `a`. */
export const sozinho = <T,>(xs: T[], fileira: number[], a: T) => xs.every((o, i) => o === a || fileira[i] !== fileira[xs.indexOf(a)]);
