// Um vetor cheio de objetos simples vira uma tabela: cada objeto é uma linha.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { novo } from './arranjo';
import { ehRef, variaveisDe, type Desenho, type Passo, type Valor } from './rastro';
import { emCasa, ehOpcao } from './nome';
import type { Bloco } from './planta';
import { cabeNoVetor, janela, larguraDe, nota, num, type Tamanhos, titulo } from './medidas';

/** Um vetor cheio de objetos simples: cada um é uma linha, e os campos são as colunas. */
export interface Ficha {
  campos: string[];
  /** Os objetos que passam pelo vetor no trecho. */
  membros: Set<number>;
  /** Quantas letras cada coluna tem, com o nome dela. */
  letras: number[];
  /** O mais de linhas de uma vez, com os que esperam fora do vetor. */
  linhas: number;
  /** Quantos campos não couberam: nenhuma linha os usa. */
  escondidos: number;
  foraDela: number;
  classes: Set<string>;
}
export type Fichas = Map<number, Ficha>;
/** O nome da coluna que diz de que classe é cada um: os casos de uma enumeração levam o nome dela. */
const nomeDaColuna = (c: string, f: Ficha) => {
  const donos = new Set([...f.classes].map((x) => x.replace(/\.?[^.]*$/, '')));
  return (c === 'classe' && f.classes.size > 1 && donos.size === 1 && [...donos][0]) || c;
};
/** Menos objetos do que isso ficam em cartões, com as setas. */
export const POUCOS = 4;
export const LINHA = 56;

export const textoDoCampo = (v: Valor | undefined, p: Passo) => (v ? cortar(emCasa(v, p), 18) : '');

/**
 * Os vetores que viram ficha: quatro objetos ou mais, com poucos campos e sem
 * levar a outros objetos. `comLigacoes`: também os que levam, quando são tantos
 * que os cartões não caberiam na tela; a ligação vira o nome do outro.
 */
export function acharFichas(passos: Passo[], estreita: boolean, comLigacoes = false): Fichas {
  const fs: Fichas = new Map();
  const naoServe = new Set<number>();
  const vistos = new Set<unknown>();
  // o que já é vértice de um grafo ou nó de uma árvore à vista não se repete numa tabela
  const nos = new Set<string>();
  for (const p of passos) for (const d of p.desenhos) for (const q of d.cena?.pecas ?? []) if (q.chave?.startsWith('o')) nos.add(q.chave);
  const donos = new Map<number, number>();
  const maximos = new Map<number, number>();
  // só opções de uma enumeração, sem dados: cada uma é um valor na casa dela
  const comDados = new Set<number>();
  for (const p of passos)
    for (const d of p.desenhos) {
      const o = p.montao[String(d.id)];
      if (d.forma !== 'vetor' || d.cena || naoServe.has(d.id) || !o?.itens?.length || vistos.has(o)) continue;
      vistos.add(o);
      const f = fs.get(d.id) ?? { campos: [], membros: new Set(), letras: [], linhas: 0, escondidos: 0, foraDela: 0, classes: new Set() };
      const serve = o.itens.every((x) => {
        const c = ehRef(x) ? p.montao[String(x.ref)] : undefined;
        if (!c?.campos || nos.has(`o${x.ref}`) || (donos.get(x.ref!) ?? d.id) !== d.id) return x.tipo === 'nulo';
        donos.set(x.ref!, d.id);
        if (!ehOpcao(p, x.ref!)) comDados.add(d.id);
        return comLigacoes || Object.values(c.campos).every((v) => !ehRef(v) || !p.montao[String(v.ref)]?.campos || ehOpcao(p, v.ref));
      });
      if (!serve) {
        naoServe.add(d.id);
        fs.delete(d.id);
        continue;
      }
      for (const x of o.itens) if (ehRef(x)) f.membros.add(x.ref) && f.classes.add(p.montao[String(x.ref)].classe ?? '');
      maximos.set(d.id, Math.max(maximos.get(d.id) ?? 0, o.itens.length));
      fs.set(d.id, f);
    }
  for (const [id, f] of fs) if (!comDados.has(id) || maximos.get(id)! < POUCOS || f.membros.size < POUCOS) fs.delete(id);
  if (!fs.size) return fs;
  const medidos = new Set<unknown>();
  for (const p of passos)
    for (const [id, f] of fs) {
      const no = p.montao[String(id)];
      if (!no) continue;
      const dentro = new Set((no.itens ?? []).map((x) => x.ref));
      let fora = 0;
      for (const m of f.membros) {
        const o = p.montao[String(m)];
        if (!o?.campos) continue;
        if (!dentro.has(m)) fora++;
        if (medidos.has(o)) continue;
        medidos.add(o);
        const cs: [string, Valor][] = [...(f.classes.size > 1 ? [['classe', { tipo: 'nome', texto: o.classe?.split('.').pop() ?? '' }] as [string, Valor]] : []), ...Object.entries(o.campos)];
        for (const [n, v] of cs) {
          let k = f.campos.indexOf(n);
          if (k < 0) k = f.campos.push(n) - 1;
          f.letras[k] = Math.max(f.letras[k] ?? n.length, textoDoCampo(v, p).length);
        }
      }
      f.foraDela = Math.max(f.foraDela, fora);
      f.linhas = Math.max(f.linhas, no.itens?.length ?? 0);
    }
  // o que passa da largura fica de fora, a não ser que o programa use mais do que o resto
  const citados = new Set(passos.flatMap((p) => p.daLinha ?? []));
  for (const [id, f] of fs) {
    const larga = () => f.letras.reduce((s, n) => s + larguraDe(n, 24) + 34, 0);
    // sai primeiro o que nenhuma linha usa: a coluna que o programa lê não pode faltar
    while (f.campos.length > 1 && larga() > (estreita ? 820 : 1200)) {
      const k = f.campos.findLastIndex((c) => !citados.has(c));
      if (k < 0 && larga() <= (estreita ? 1000 : 1500)) break;
      const fora = k < 0 ? f.campos.length - 1 : k;
      [f.campos, f.letras] = [f.campos, f.letras].map((xs) => (xs as unknown[]).filter((_, i) => i !== fora)) as [string[], number[]];
      f.escondidos++;
    }
    if (!f.campos.length || larga() > (estreita ? 1000 : 1500)) fs.delete(id);
  }
  return fs;
}
/** Os objetos que aparecem numa ficha neste passo. */
export const nasFichas = (p: Passo, fs: Fichas) => new Set([...fs].flatMap(([id, f]) => (p.montao[String(id)] ? [...f.membros] : [])));

/** As formas da ficha: uma embaixo da outra ou, na tela larga, em duas ou três colunas; só uma parte de cada vez em último caso. */
export function blocosDeFicha(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, f: Ficha, t: Tamanhos, estreita: boolean, emOutra: Set<number>): Bloco[] {
  const formas: [number, number][] = [[14, 1], ...(estreita || f.linhas < 9 ? [] : [[28, 2], ...(f.linhas < 12 ? [] : [[42, 3]])] as [number, number][]), ...(f.linhas > 8 ? [[8, 1]] as [number, number][] : []), ...(estreita && f.linhas > 5 ? [[5, 1]] as [number, number][] : [])];
  return formas.map(([maximo, partes]) => ({ ...blocoDeFicha(d, e, f, t, maximo, partes, emOutra), id: `${maximo}`, perde: (partes - 1) * 0.02 + (f.linhas > maximo ? (estreita ? (maximo < 8 ? 0.28 : 0.1) : 0.9) : 0) }));
}

function blocoDeFicha(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, f: Ficha, t: Tamanhos, maximo: number, partes: number, emOutra: Set<number>): Bloco {
  const p = e.passo;
  const xs = p.montao[String(d.id)]?.itens ?? [];
  const cabem = Math.min(f.linhas, maximo);
  const dentro = new Set(xs.map((x) => x.ref));
  const nomes = new Map<number, string[]>();
  for (const v of variaveisDe(p)) if (ehRef(v.valor) && f.membros.has(v.valor.ref)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) ?? []), v.nome]);
  const [de, ate] = janela(d, 0, xs.length, cabem, t, p);
  // um objeto que uma variável segura e o vetor não tem (ainda, ou no meio de uma troca) espera embaixo
  const fora = [...f.membros].filter((id) => p.montao[String(id)] && !dentro.has(id) && !emOutra.has(id) && nomes.has(id)).slice(-2);
  const larguras = f.letras.map((n) => larguraDe(n, 24) + 34);
  const larga = larguras.reduce((a, b) => a + b, 0);
  // à esquerda, os índices; à direita, as variáveis que seguram cada objeto
  const ladoE = 72 + larguraDe(Math.max(0, ...(d.apontados ?? []).map((a) => a.nome.length), t.linha.get(d.id) ?? 0), 25);
  const ladoD = 20 + larguraDe(Math.max(3, ...[...nomes.values()].map((ns) => ns.join(', ').length)), 24);
  const porParte = Math.ceil(cabem / partes);
  const linhas = porParte + Math.min(2, f.foraDela);
  const deCada = ladoE + 60 + larga + ladoD;
  const [W, H] = [deCada * partes + 24 * (partes - 1), 44 + 40 + linhas * (LINHA + 6) + (f.foraDela ? 14 : 0) + (t.depois.has(d.id) ? 30 : 0) + (f.linhas > cabem ? 34 : 0)];
  const naPosicao = (d.apontados ?? []).filter((a) => cabeNoVetor(a, xs.length) && (a.valor >= de || !de) && (a.valor < ate || ate === xs.length));
  const andou = new Set(p.objetos?.passadas ?? []);
  const usadas = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
  const aVista = new Set([...xs.slice(de, ate).map((x) => x.ref!), ...fora]);
  return {
    w: W,
    h: H,
    letra: 0.8,
    nomes: new Set([...naPosicao.map((a) => a.nome), ...[...nomes].flatMap(([id, ns]) => (aVista.has(id) ? ns : []))]),
    por(m, x, y) {
      const x0 = x - W / 2 + ladoE;
      const topo = y - H / 2;
      titulo(m, d, x0, topo + 12);
      const colunas = larguras.map((_, k) => x0 + 60 + larguras.slice(0, k).reduce((a, b) => a + b, 0) + 18);
      /** Quanto a parte em que a linha `k` está anda para o lado, e a altura da linha nela. */
      const anda = (k: number) => Math.min(partes - 1, Math.max(0, Math.floor((k - de) / porParte))) * (deCada + 24);
      const altura = (k: number) => topo + 84 + (k - de - Math.min(partes - 1, Math.max(0, Math.floor((k - de) / porParte))) * porParte + 0.5) * (LINHA + 6);
      for (let i = 0; i < partes; i++)
        if (!i || de + i * porParte < ate) f.campos.forEach((c, k) => m.set(`coluna:${d.id}:${c}${i ? `:${i}` : ''}`, novo({ forma: 'texto', x: colunas[k] + i * (deCada + 24), y: topo + 60, anc: 'e', texto: nomeDaColuna(c, f), tam: 21, apagado: 0.35 })));
      if (f.escondidos) nota(m, `campos:${d.id}`, `mais ${f.escondidos} ${f.escondidos === 1 ? 'campo' : 'campos'}`, x0 + 60 + larga, topo + 12, 'd');
      const linha = (id: number, cy: number, copia: string, dx = 0) => {
        const o = p.montao[String(id)];
        const passou = andou.has(id) ? 1 : 0;
        m.set(`no:${id}${copia}`, novo({ x: x0 + dx + 60 + larga / 2, y: cy, w: larga, h: LINHA, esp: 20, r: 6, cartao: 1, usado: passou, entra: [0, 50] }));
        f.campos.forEach((c, k) => {
          const v = c === 'classe' && f.classes.size > 1 ? { tipo: 'nome', texto: o?.classe?.split('.').pop() } : o?.campos?.[c];
          if (v) m.set(`valor:${id}:${c}${copia}`, novo({ forma: 'texto', x: colunas[k] + dx, y: cy, z: -2, anc: 'e', texto: textoDoCampo(v, p), tam: 24, peso: 550, camada: 1 }));
        });
        if (!copia && nomes.has(id)) nomes.get(id)!.forEach((n, i, ns) => m.set(`nome:${n}`, novo({ forma: 'texto', x: x0 + dx + 60 + larga + 16 + larguraDe(ns.slice(0, i).join(', ').length + (i ? 2 : 0), 24), y: cy, anc: 'e', texto: n, tam: 24, peso: 700, camada: 5 })));
      };
      for (let k = de; k < ate; k++) {
        const [dx, cy] = [anda(k), altura(k)];
        const aqui = naPosicao.filter((a) => a.valor === k);
        m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: x0 + dx + 24, y: cy, w: 48, h: LINHA, esp: 20, r: 6, texto: num(k), tam: 24, apagado: aqui.length ? 0 : 0.5, usado: usadas(k) ? 1 : 0 }));
        let ox = x0 + dx - 26;
        for (const a of aqui) {
          m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 25, peso: 700, camada: 3 }));
          ox -= larguraDe(a.nome.length + 1, 25);
        }
        const id = xs[k].ref;
        // no meio de uma troca, o mesmo objeto fica em duas posições
        if (id !== undefined && p.montao[String(id)]) linha(id, cy, xs.findLastIndex((x) => x.ref === id) === k ? '' : `~${k}`, dx);
      }
      // o índice uma posição antes da primeira ou depois da última: não tem linha ali, e o nome vem com o número
      for (const k of [-1, xs.length]) {
        const aqui = naPosicao.filter((a) => a.valor === k);
        if (!aqui.length) continue;
        const cy = k < 0 ? topo + 60 : xs.length ? altura(ate - 1) + LINHA / 2 + 20 : altura(de);
        const dx = k < 0 ? 0 : anda(ate - 1);
        m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: x0 + dx + 24, y: cy, texto: num(k), tam: 24 }));
        aqui.forEach((a, i) => m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: x0 + dx - 26 - larguraDe(aqui.slice(0, i).reduce((s, b) => s + b.nome.length + 1, 0), 25), y: cy, anc: 'd', texto: a.nome, tam: 25, peso: 700, camada: 3 })));
      }
      // sem nenhum objeto, o lugar deles, como num vetor vazio
      if (!xs.length && !fora.length) m.set(`vazio:${d.id}`, novo({ x: x0 + 60 + larga / 2, y: altura(de), w: larga, h: LINHA, oco: 1, apagado: 0.4 }));
      fora.forEach((id, i) => linha(id, topo + 84 + (porParte + i + 0.5) * (LINHA + 6) + 14 + (t.depois.has(d.id) ? 30 : 0), ''));
      if (ate - de < xs.length) nota(m, `faixa:${d.id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(xs.length)}`, x, y + H / 2 - 12);
    },
  };
}
