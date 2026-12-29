// O que acende na cena, quando a peça que diz o valor não é a que o rastro
// anotou: o campo do objeto que está num vetor, e não a posição dele; e o nó da
// árvore que mora num vetor, junto com a casa.
import { chaveDaCasa, type Acontecimento } from './acontecimentos';
import { ehRef, variavel, type Desenho, type Passo, type Valor } from './rastro';

/** `processos[i].falta`: o objeto e o campo a que o código leva, na memória do passo. */
export function campoLido(nome: string, p: Passo): { id: number; campo: string } | null {
  const pedacos = [...nome.matchAll(/^[\p{L}_][\p{L}\d_]*|[!?]?\.([\p{L}_][\p{L}\d_]*)|\[([^[\]]+)\]|[!?]/gu)];
  if (pedacos.length < 3 || !nome.includes('[') || pedacos.map((m) => m[0]).join('') !== nome) return null;
  const u = pedacos[pedacos.length - 1];
  if (!u[1]) return null;
  let v: Valor | undefined = variavel(p, pedacos[0][0]);
  for (const m of pedacos.slice(1, -1)) {
    const o: Passo['montao'][string] | undefined = ehRef(v) ? p.montao[String(v.ref)] : undefined;
    if (m[1]) v = o?.campos?.[m[1]];
    else if (m[2]) {
      const chave = /^(-?\d+|"[^"]*")$/.test(m[2]) ? m[2] : variavel(p, m[2])?.texto;
      v = chave === undefined ? undefined : o?.entradas ? o.entradas.find(([c]) => c.texto === chave)?.[1] : o?.itens?.[Number(chave)];
    }
  }
  return ehRef(v) && p.montao[String(v.ref)]?.campos?.[u[1]] ? { id: v.ref, campo: u[1] } : null;
}

/** As casas do que a linha leu, sem as posições dos objetos de que ela só olhou um campo. */
export function semAsPosicoes(usa: string[], ev: Acontecimento): string[] {
  const nomes = [ev.conta?.esq, ev.conta?.dir, ...(ev.linhas ?? []).flatMap((l) => [l.esq, l.dir])].flatMap((q) => (q?.nome.includes('].') ? [q.nome] : []));
  const lidos = new Set(nomes.flatMap((n) => campoLido(n, ev.de.passo)?.id ?? []));
  if (!lidos.size) return usa;
  const p = ev.para.passo;
  const deles = new Set(p.desenhos.flatMap((d) => {
    const o = d.cena || d.forma === 'matriz' ? undefined : p.montao[String(d.id)];
    return (o?.itens ?? o?.entradas?.map((e) => e[1]) ?? []).flatMap((v, k) => (ehRef(v) && lidos.has(v.ref) ? [chaveDaCasa(d, p, ev.para.pecas, 0, k)] : []));
  }));
  return usa.filter((k) => !deles.has(k));
}

interface NoDaCasa {
  no: string;
  vetor: Desenho;
  k: number;
}
const pares = new WeakMap<Passo, NoDaCasa[]>();
/** De onde o núcleo conta o número dos nós que são casas de um vetor. */
const DAS_CASAS = 2 ** 42;
/** Cada nó de uma árvore que mora num vetor, com a casa dele. */
export const nosDasCasas = (p: Passo, pecas: Record<string, number[]>): [string, string][] => nosDasPosicoes(p).map(({ no, vetor, k }) => [no, chaveDaCasa(vetor, p, pecas, 0, k)]);
/** O mesmo, com a posição no lugar da peça que está nela agora. */
export function nosDasPosicoes(p: Passo): NoDaCasa[] {
  let xs = pares.get(p);
  if (xs) return xs;
  xs = [];
  for (const d of p.desenhos) {
    const vetor = d.id < 1e9 || d.id >= 2e9 ? undefined : p.desenhos.find((x) => x.id === d.id - 1e9 && !x.cena);
    if (vetor) for (const { no, k } of posicoesDosNos(d, p)) xs.push({ no: `cena:${d.id}:${no}`, vetor, k });
  }
  pares.set(p, xs);
  return xs;
}
/** A chave de cada nó da árvore `d`, que mora num vetor, com a posição em que ele está. */
export function posicoesDosNos(d: Desenho, p: Passo): { no: string; k: number }[] {
  if (d.id < 1e9 || d.id >= 2e9 || d.forma !== 'árvore' || !d.cena) return [];
  const itens = p.montao[String(d.id - 1e9)]?.itens;
  const nos = d.cena.pecas.filter((q) => (q.tipo === 'circulo' || (q.tipo === 'caixa' && q.papel === 'valor')) && q.chave);
  if (!itens || !nos.length) return [];
  const com = (k: number[]) => nos.map((q, i) => ({ no: q.chave!, k: k[i] }));
  // o nó de um objeto está onde o vetor o guarda, sem repetir quem está em duas casas no meio de uma troca
  const objetos = nos.map((q) => itens.findIndex((v) => ehRef(v) && `o${v.ref}` === q.chave));
  if (objetos.every((k) => k >= 0)) return com(objetos);
  // o nó diz de que casa é, e a árvore pode ter só algumas delas
  const casa = nos.map((q) => Number(q.chave!.slice(1)) - DAS_CASAS - (d.id - 1e9) * 1024);
  if (casa.every((k) => k >= 0 && k < Math.min(1024, itens.length))) return com(casa);
  // o núcleo dá os nós na ordem das casas; a primeira pode ficar de fora, quando a raiz é a casa 1
  const serve = (c: number) => nos.length + c <= itens.length && nos.every((q, k) => q.texto === (itens[k + c].texto ?? q.texto));
  // com todos os valores iguais as duas servem: quem sabe onde está a raiz é a conta dos filhos
  let comeco = (/2i e 2i \+ 1/.test(d.porque ?? '') ? [1, 0] : [0, 1]).find(serve);
  if (comeco === undefined) {
    // o heap de um pedaço do vetor, `dados[ini + p]`: vale quando só há um pedaço com estes valores
    const outros = Array.from({ length: Math.max(0, itens.length - nos.length - 1) }, (_, i) => i + 2).filter(serve);
    if (outros.length === 1) comeco = outros[0];
  }
  return comeco === undefined ? [] : com(nos.map((_, k) => k + comeco!));
}

const repetidos = new WeakMap<Passo, string[][]>();
/** O objeto que está em duas estruturas, a peça do balde que também é um nó da árvore: as peças dele nos dois desenhos. */
export function pecasDoMesmo(p: Passo): string[][] {
  let r = repetidos.get(p);
  if (r) return r;
  const onde = new Map<string, string[]>();
  for (const d of p.desenhos)
    for (const q of d.cena?.pecas ?? []) {
      if (!/^o\d+$/.test(q.chave ?? '') || q.tipo === 'texto') continue;
      const xs = onde.get(q.chave!) ?? onde.set(q.chave!, []).get(q.chave!)!;
      if (!xs.includes(`cena:${d.id}:${q.chave}`)) xs.push(`cena:${d.id}:${q.chave}`);
    }
  repetidos.set(p, (r = [...onde.values()].filter((xs) => xs.length > 1)));
  return r;
}
