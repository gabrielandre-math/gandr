// Quanto cada estrutura ocupa no trecho inteiro, e as peças que todos os blocos usam:
// o título, a nota, a janela de uma estrutura enorme e os textos lidos letra por letra.
import { cortar } from './acontecimentos';
import { fileiras, novo, type Ator, type Atores } from './arranjo';
import { desviar } from './desvio';
import { apertar, arvoresEmPe, deLado, emDuasColunas, emPe as emPeNaTela, grafoEmPe } from './emPe';
import { ehRef, variaveisDe, type Apontado, type Desenho, type Passo, type Valor, type Variavel } from './rastro';
import { letrasDe } from './casas';
import { emCasa, nomeDeObjeto } from './nome';
import { resumo } from '../paineis/usosDaGrade';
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
  /** As letras dos nomes que param juntos numa casa. */
  maisNome: Map<number, number>;
  /** Os vetores em que cada objeto é escrito pela classe dele, do começo ao fim. */
  pelaClasse: Set<number>;
  /** As letras do nome da estrutura. */
  titulo: Map<number, number>;
  /** O mais de linhas e de colunas que cada tabela chega a ter. */
  tabela: Map<number, [number, number]>;
  /** Os vetores que guardam uma tabela, com o tanto de casas de cada linha dela. */
  dobra: Map<number, number>;
  /** As tabelas em que cada linha tem o seu tamanho: uma lista de listas. */
  desiguais: Set<number>;
  /** Os dicionários que guardam coleções. */
  comColecao: Set<number>;
  /** As variáveis que já apontaram para uma linha e para uma coluna de cada tabela. */
  eixos: Map<number, [Set<string>, Set<string>]>;
  /** Os vetores de textos do mesmo tamanho que formam um quadro, com uma linha embaixo da outra (`#..#`), e quantas letras cada linha tem. */
  figuras: Map<number, number>;
  /** As estruturas que têm um desenho do núcleo em algum passo. */
  desenhadas: Set<number>;
  /** O trecho em fases, e o tamanho dos desenhos em cada uma: montar solto e usar ligado pedem lugares diferentes. */
  fases: Cenas[];
  faseDe: Map<Passo, number>;
  /** De um vetor comprido em que a linha não mexe: a última posição em que o programa mexeu. */
  parou: WeakMap<Passo, Map<number, number>>;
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
      for (const a of x.apontados ?? []) if (a.eixo === 0) juntar({ ...a, eixo: 1 });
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
  /** As árvores que podem virar uma lista recuada, e o maior que ela fica assim. */
  recuada: Map<number, { w: number; h: number; vezes: number; contra: number }>;
  /** Os grafos deitados que também podem ficar em pé, no telefone, e as listas que cabem duas por linha, no computador: o tamanho assim. */
  virados: Map<number, [number, number]>;
}
/** O desenho como ele cabe na tela: a lista desce, no telefone, e fica com as setas curtas, no computador. */
export const naTela = (d: Desenho, estreita: boolean) => desviar(estreita ? emPeNaTela(d) : apertar(d));
export const cenasDe = (t: Tamanhos, p: Passo): Cenas => t.fases[t.faseDe.get(moldeDe(p)) ?? 0];

/** Em que fileira o nome de cada índice fica, com `naLinha` casas por linha. */
export const fileirasEm = (xs: { nome: string; valor: number }[], naLinha: number, passoX: number, total = Infinity) =>
  fileiras(xs.map((a) => ({ nome: a.nome, x: emQueCasa(a.valor, naLinha, total)[0] * passoX + emQueCasa(a.valor, naLinha, total)[1] * 1e5 })), 26);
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
export const casasAVista = (estreita: boolean, w: number) => Math.max(16, Math.floor((estreita ? 2700 : 4300) / (w + VAO)));
/** Até este tanto de casas, o vetor fica numa linha só enquanto der para ler. */
export const CURTO = { pc: 16, telefone: 10 };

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

/**
 * Numa função que só faz uma conta, a tabela e os textos de quem espera o
 * resultado continuam na tela, com os índices no lugar. Numa recursão vale só a
 * chamada de agora, senão as metades de cada andar se amontoam.
 */
export function anotarEspera(passos: Passo[]) {
  const viam: { letras: EmLetras[]; desenhos: Map<number, Desenho>; daLinha: string[]; recebidos: Set<string | undefined> }[] = [];
  for (const p of passos) {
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
      // as contas de quem chamou: a linha que espera ainda vai usar estas variáveis
      for (const v of p.quadros[k].variaveis)
        if (viam[k]?.daLinha.includes(v.nome) && !viam[k + 1]?.recebidos.has(v.valor.texto) && !ehRef(v.valor) && v.valor.tipo !== 'nulo' && !daqui.has(v.nome) && !globais.has(v.nome)) {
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

/** Um texto que o programa já abriu em letras continua aberto, no lugar dele, enquanto alguma variável à vista o segura. */
export function anotarParadas(passos: Passo[]) {
  const [abertos, nomes] = [new Set<string>(), new Set<string>()];
  const abertosEm = (p: Passo) => (p.letras ?? []).flatMap((x) => (x.total > 1 ? [[x.nome, textoDe(p, x.nome) ?? '']] : [])).filter(([, t]) => t);
  for (const p of passos) for (const [nome, t] of abertosEm(p)) [abertos.add(t), nomes.add(nome)];
  if (!abertos.size) return;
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
      if (!t || !(jaAbriram.has(t) || (abertos.has(t) && nomes.has(nome))) || dentro.has(t) || deFora(nome)) continue;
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

/** Um índice à vista: em cima de uma casa ou uma antes da primeira ou depois da última. */
export const cabeNoVetor = (a: Apontado, n: number) => a.eixo === 0 && a.valor >= -1 && a.valor <= n;
/** Está fora do trecho em que a função trabalha? A posição que uma variável aponta (o pivô, no fim do trecho) está em jogo. */
export const foraDoTrecho = (t: [number, number] | undefined, k: number, apontados: Pick<Apontado, 'valor' | 'guarda' | 'longe'>[] = []) => !!t && (k < t[0] || k > t[1]) && !apontados.some((a) => a.valor === k && !a.guarda && !a.longe);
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

/** O tamanho dos desenhos do núcleo nos passos de uma fase. */
function medirCenas(passos: Passo[], estreita: boolean): Cenas {
  const t: Cenas = { cena: new Map(), dobradas: new Map(), soArvore: new Map(), achatada: new Map(), recuada: new Map(), virados: new Map() };
  const emFila = new Map<number, number>();
  const maisCheio = new Map<number, number>();
  const vistos = new Set<unknown>();
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!d.cena) continue;
      const c = t.cena.get(d.id) || [0, 0];
      const agora = naTela(d, estreita);
      if (d.forma === 'grafo') {
        // enquanto é montado, um grafo é uma fileira de vértices soltos, bem mais larga: vale a forma com mais ligações
        const cheio = d.cena.pecas.reduce((n, q) => n + (q.tipo === 'linha' ? 1 : ehNo(q) ? 1e3 : 0), 0);
        const virado = estreita ? grafoEmPe(d) : null;
        if (cheio > (maisCheio.get(d.id) ?? 0)) t.virados.delete(d.id);
        if (virado && cheio >= (maisCheio.get(d.id) ?? 0)) t.virados.set(d.id, [Math.max(t.virados.get(d.id)?.[0] ?? 0, virado.largura), Math.max(t.virados.get(d.id)?.[1] ?? 0, virado.altura)]);
        if (cheio >= (maisCheio.get(d.id) ?? 0)) t.cena.set(d.id, cheio > (maisCheio.get(d.id) ?? 0) ? [agora.largura, agora.altura] : [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
        maisCheio.set(d.id, Math.max(cheio, maisCheio.get(d.id) ?? 0));
      } else t.cena.set(d.id, [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
      if (estreita && d.forma === 'árvore') {
        const r = deLado(d);
        const m = t.recuada.get(d.id) ?? { w: 0, h: 0, vezes: 0, contra: 0 };
        m.vezes++;
        // um filho sozinho, de um lado do pai, diz se é o esquerdo ou o direito: só passa enquanto a árvore é montada
        if (!r || r.deUm) m.contra++;
        if (r) [m.w, m.h] = [Math.max(m.w, r.largura), Math.max(m.h, r.altura)];
        t.recuada.set(d.id, m);
      }
      const colunas = estreita ? arvoresEmPe(d) : emDuasColunas(d);
      if (colunas) t.virados.set(d.id, [Math.max(t.virados.get(d.id)?.[0] ?? 0, colunas.largura), Math.max(t.virados.get(d.id)?.[1] ?? 0, colunas.altura)]);
      const baixa = d.forma === 'árvore' ? achatar(agora) : null;
      if (baixa) t.achatada.set(d.id, [Math.max(t.achatada.get(d.id)?.[0] ?? 0, baixa.largura), Math.max(t.achatada.get(d.id)?.[1] ?? 0, baixa.altura)]);
      const so = soArvore(d.cena);
      if (so) t.soArvore.set(d.id, [Math.max(t.soArvore.get(d.id)?.[0] ?? 0, so.largura), Math.max(t.soArvore.get(d.id)?.[1] ?? 0, so.altura)]);
      // o que é sempre uma fila, com no máximo um ou outro nó solto, pode dobrar
      const { fs, maior: m } = fileirasDeNos(d.cena);
      const soltos = fs.reduce((n, f, i) => n + (i === m ? 0 : f.nos.length), 0);
      emFila.set(d.id, soltos > 2 || fs.length > 2 || emFila.get(d.id) === 0 ? 0 : Math.max(emFila.get(d.id) ?? 1, fs[m]?.nos.length ?? 1));
    }
  // enquanto as listas são só uma ou duas, elas continuam como estão
  for (const p of passos)
    for (const d of p.desenhos) {
      const [w, h] = t.virados.get(d.id) ?? [0, 0];
      if (!w || !d.cena || (estreita ? d.forma !== 'árvore' || arvoresEmPe(d) : emDuasColunas(d))) continue;
      const c = naTela(d, estreita);
      t.virados.set(d.id, [Math.max(w, c.largura), Math.max(h, c.altura)]);
    }
  for (const [id, n] of emFila) if (n > 3) t.dobradas.set(id, [2, 3, 4].filter((k) => n / k >= 1.5).map((k) => ({ porLinha: Math.ceil(n / k), w: 0, h: 0 })));
  for (const p of passos)
    for (const d of p.desenhos)
      if (d.cena && !vistos.has(d.cena)) {
        vistos.add(d.cena);
        for (const x of t.dobradas.get(d.id) ?? []) {
          const c = dobrar(naTela(d, false), x.porLinha);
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
  const t: Tamanhos = { itens: new Map(), letras: new Map(), chaves: new Map(), figuras: new Map(), desenhadas: new Set(), fases: [], faseDe: new Map(), parou: new WeakMap(), ordem: new Map(), nomes: new Map(), textos: new Map(), linha: new Map(), maisNome: new Map(), pelaClasse: new Set(), titulo: new Map(), eixos: new Map(), tabela: new Map(), dobra: new Map(), desiguais: new Set(), comColecao: new Set(), antes: new Set(), depois: new Set() };
  const maior = (m: Map<number, number>, id: number, n: number) => m.set(id, Math.max(m.get(id) ?? 0, n));
  const medidos = new Map<number, Set<unknown>>();
  const ultimos = new Map<string, Valor[]>();
  const mexeu = new Map<number, number>();
  const compridos = new Map<number, number>();
  const quadros = new Map<number, Quadro>();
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
        continue;
      }
      const naLinha = new Map<number, number>();
      for (const a of d.apontados ?? []) if (a.eixo === 0) naLinha.set(a.valor, (naLinha.get(a.valor) ?? -1) + a.nome.length + 1);
      for (const n of naLinha.values()) maior(t.linha, d.id, n);
      if (d.forma !== 'matriz') {
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        if (n > 8) {
          const agora = alvoDaJanela(d, 0, n);
          // quem acabou de crescer mostra o item que chegou no fim
          if (n > (compridos.get(d.id) ?? n)) mexeu.set(d.id, n - 1);
          compridos.set(d.id, n);
          if (agora !== undefined) mexeu.set(d.id, agora);
          else if (mexeu.has(d.id)) (t.parou.get(p) ?? t.parou.set(p, new Map()).get(p)!).set(d.id, mexeu.get(d.id)!);
        }
        for (const a of d.apontados ?? []) if (cabeNoVetor(a, n) && (a.valor < 0 || a.valor >= n)) (a.valor < 0 ? t.antes : t.depois).add(d.id);
      } else {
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
        const escrita = escritaDe(p, t.pelaClasse.has(d.id));
        if (d.forma === 'vetor' && o.itens?.length) {
          const q = quadros.get(d.id) ?? { serve: true, tamanhos: new Set(), quase: false, sinais: true };
          quadros.set(d.id, q);
          if (q.serve) verQuadro(q, o.itens);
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
        for (const e of (o.entradas || []).slice(0, 300)) maior(t.chaves, d.id, resumo(e[0], p.montao).length);
      }
    }
  }
  for (const [id, q] of quadros) if ((t.itens.get(id) ?? 0) > 2 && ehQuadro(q, t.itens.get(id)!)) t.figuras.set(id, Math.max(...q.tamanhos) + (q.quase ? 1 : 0));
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
  t.fases = emFases(passos, estreita).map((ps, i) => {
    for (const p of ps) t.faseDe.set(p, i);
    return medirCenas(ps, estreita);
  });
  // se a árvore pode vir recuada, isso vale do começo ao fim
  const recuos = new Map<number, [number, number]>();
  for (const f of t.fases) for (const [id, m] of f.recuada) recuos.set(id, [(recuos.get(id)?.[0] ?? 0) + m.vezes, (recuos.get(id)?.[1] ?? 0) + m.contra]);
  for (const f of t.fases) for (const [id, m] of f.recuada) [m.vezes, m.contra] = recuos.get(id)!;
  return t;
}

export const tamanhoDaCasa = (letras: number, casa = CASA, folga = 30, larga = LARGA + 120) => {
  // um texto comprido vem em letra um pouco menor, e a casa cresce até um limite
  const tam = letras > 10 ? 24 : 30;
  const w = Math.min(tam < 30 ? larga : LARGA, Math.max(casa, larguraDe(letras, tam) + folga));
  return { w, tam, cabe: Math.floor((w - Math.min(18, folga - 2)) / (tam * 0.6)) };
};

type Mexido = Pick<Desenho, 'marcas' | 'apontados' | 'daVez' | 'naVolta'> & { forma?: string };
/** A posição em que a linha está mexendo, se ela mexe nesta estrutura. */
function alvoDaJanela(d: Mexido, eixo: 0 | 1, total: number): number | undefined {
  const t = d.marcas?.escritas?.[0] ?? d.marcas?.lidas?.[0];
  const doTrecho = t && (d.forma === 'matriz' ? t[eixo] : t[0]);
  return (eixo ? undefined : (d.daVez ?? d.naVolta)) ?? doTrecho ?? d.apontados?.find((a) => a.eixo === eixo && a.valor >= 0 && a.valor < total)?.valor;
}
/** Em que parte de uma estrutura enorme a linha está mexendo. Numa linha que não mexe nela, a janela fica onde `parou`. */
export function janela(d: Mexido, eixo: 0 | 1, total: number, cabem: number, parou = 0): [number, number] {
  if (total <= cabem) return [0, total];
  const alvo = alvoDaJanela(d, eixo, total) ?? parou;
  // anda aos pulos, para a cena não deslizar a cada passo
  const pulo = Math.max(1, Math.floor(cabem / 2));
  const de = Math.min(total - cabem, Math.max(0, Math.floor(alvo / pulo) * pulo - Math.floor(pulo / 2)));
  return [de, de + cabem];
}

export const nota = (m: Atores, chave: string, texto: string, x: number, y: number, anc: Ator['anc'] = 'c') => m.set(chave, novo({ forma: 'texto', x, y, texto, tam: 20, mono: false, apagado: 0.45, anc }));

/** `a.principal e a.apoio` vira `a.principal e apoio`: o dono é o mesmo. */
const semRepetir = (t: string) => t.split(' e ').map((n, i, xs) => (i && n.includes('.') && n.split('.')[0] === xs[0].split('.')[0] ? n.slice(n.indexOf('.') + 1) : n)).join(' e ');
export const textoDoTitulo = (d: Desenho) => (d.rotulo ? cortar(d.rotulo, 30) : d.deFora ? cortar(semRepetir(d.deFora), 30) : d.nomes.length ? cortar(d.nomes.join(' e '), 30) : (d.titulo || d.forma).replace(/\s*#\d+$/, ''));
/** O nome da estrutura, como está no código. `W` é a largura do que fica embaixo: um nome mais largo do que isso fica no meio. */
export function titulo(m: Atores, d: Desenho, x: number, y: number, anc: Ator['anc'] = 'e', W = Infinity) {
  const t = textoDoTitulo(d);
  if (larguraDe(t.length, 25) > W) [x, anc] = [x + W / 2, 'c'];
  m.set(`bloco:${d.id}`, novo({ forma: 'texto', x, y, anc, texto: t, tam: 25, peso: 600, apagado: 0.2 }));
}
