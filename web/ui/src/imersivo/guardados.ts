// A coleção que é campo de um objeto fica dentro do cartão dele: a lista de
// jogadores do time, o dicionário de contas do banco. Assim ela tem sempre dono,
// e o cartão nunca fica vazio do lado dela.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { novo, type Atores } from './arranjo';
import { escritaDe, FORA, foraDoTrecho, larguraDe, pelaClasse, tamanhoDaCasa } from './medidas';
import { emCasa } from './nome';
import { ehRef, variaveisDe, type Apontado, type Desenho, type Passo, type Valor } from './rastro';

export interface Guardado {
  /** A coleção, ou as coleções que passam por este campo: uma cópia nova fica no lugar da antiga. */
  ids: Set<number>;
  dono: number;
  campo: string;
  /** O mais de itens que ela chega a ter, e as letras do maior deles. */
  n: number;
  letras: number;
  /** Num dicionário, as letras da maior chave. */
  chaves: number;
  /** Alguma variável aponta para uma posição dela. */
  indices: boolean;
  /** Os objetos que passam por ela, na ordem em que entram. */
  itens: Set<number>;
  /** Destes, os que não têm cartão: são linhas da ficha de outro vetor, e quem os segura aparece aqui, embaixo da casa. */
  semCartao?: Set<number>;
  /** Objetos de classes diferentes sem nome próprio: a classe diz mais do que os números. */
  porClasse: boolean;
  /** Ele e os outros vetores do mesmo objeto lidos com o mesmo índice, de cima para baixo: as casas deles formam colunas, e a posição vem embaixo do último. */
  par?: Guardado[];
}
/** Pelo número da coleção. */
export type Guardados = Map<number, Guardado>;
/** A coleção que está no campo agora. */
export const colecaoDe = (g: Guardado, p: Passo): number => p.montao[String(g.dono)]?.campos?.[g.campo]?.ref ?? -1;

/** Mais itens do que isto pedem um bloco só para eles. */
const MUITOS = 9;
const ALTO = 44;
const VAO = 5;
const LETRA = 22;

export const itensDe = (o: Passo['montao'][string] | undefined): Valor[] => o?.itens ?? o?.entradas?.map((e) => e[1]) ?? [];
/** Uma chave escrita na casa dela. */
const chaveEscrita = (v: Valor, p: Passo) => cortar(emCasa(v, p), 14);

/** As coleções do trecho que moram no cartão do dono. O que vale para um objeto vale para todos da mesma classe. */
export function acharGuardados(passos: Passo[], soltos: (p: Passo) => number[], fora: { has(id: number): boolean }): Guardados {
  const gs: Guardados = new Map();
  const doDono = new Map<string, Guardado>();
  const naoServe = new Set<string>();
  const doCampo = new Map<number, string>();
  const vistos = new Set<unknown>();
  const vezes = new Map<number, [number, number]>();
  /** De cada campo que é um vetor, as variáveis que andam nele. */
  const andam = new Map<string, Set<number>>();
  for (const p of passos) {
    const desenhada = new Map(p.desenhos.map((d) => [d.id, d]));
    for (const dono of soltos(p)) {
      const o = p.montao[String(dono)];
      for (const [campo, v] of Object.entries(o?.campos ?? {})) {
        const c = ehRef(v) ? p.montao[String(v.ref)] : undefined;
        if (!c || c.campos || (!c.itens && !c.entradas)) continue;
        const id = v.ref!;
        const onde = `${o!.classe}.${campo}`;
        doCampo.set(id, onde);
        const d = desenhada.get(id);
        const k = `${dono}.${campo}`;
        const g = gs.get(id) ?? doDono.get(k) ?? { ids: new Set(), dono, campo, n: 0, letras: 1, chaves: 0, indices: false, itens: new Set(), porClasse: false };
        gs.set(id, g);
        g.ids.add(id);
        doDono.set(k, g);
        // a função que para e continua só tem cartão enquanto espera: o vetor dela tem o bloco dele o tempo todo
        if (/\(\)$/.test(o!.classe ?? '') || g.dono !== dono || g.campo !== campo || fora.has(id) || d?.cena || d?.circular || (d && d.forma === 'matriz') || p.internos?.has(id)) naoServe.add(onde);
        if (d) {
          // com um nome só dela, é uma estrutura do programa que o objeto também guarda
          const t = vezes.get(id) ?? [0, 0];
          vezes.set(id, [t[0] + (!o!.classe?.includes('.') && d.nomes.some((n) => !n.includes('.')) ? 1 : 0), t[1] + 1]);
          if (d.apontados?.length) g.indices = true;
          if (c.itens) for (const x of d.indices ?? []) (andam.get(onde) ?? andam.set(onde, new Set()).get(onde)!).add(x);
        }
        if (vistos.has(c)) continue;
        vistos.add(c);
        const xs = itensDe(c);
        g.n = Math.max(g.n, xs.length);
        g.porClasse ||= pelaClasse(xs, p);
        let classe = 0;
        for (const x of xs) {
          const dentro = ehRef(x) ? p.montao[String(x.ref)] : undefined;
          if (dentro?.campos) g.itens.add(x.ref!);
          else if (dentro && (dentro.entradas || (dentro.itens?.length ?? 0) > 3)) naoServe.add(onde);
          g.letras = Math.max(g.letras, emCasa(x, p).length);
          if (dentro?.classe) classe = Math.max(classe, dentro.classe.length);
        }
        if (g.porClasse) g.letras = Math.max(g.letras, classe);
        for (const [k] of c.entradas ?? []) g.chaves = Math.max(g.chaves, chaveEscrita(k, p).length);
        if (g.n > MUITOS) naoServe.add(onde);
      }
    }
  }
  // o mesmo objeto numa coleção de fora, ou a coleção com dois nomes, continua no bloco dela
  // o valor de uma enumeração não muda: o nome que o `caso` dá a ele dura só aquela linha
  const deEnumeracao = (id: number) => doCampo.get(id)!.split('.').length > 2 && gs.get(id)!.n < 7;
  for (const [id, [comNome, todas]] of vezes) if (comNome > todas * 0.4 && !deEnumeracao(id)) naoServe.add(doCampo.get(id)!);
  for (const [id, onde] of doCampo) if (naoServe.has(onde)) gs.delete(id);
  return emPares(gs, passos, (id) => andam.get(doCampo.get(id)!));
}
/** Os vetores do mesmo objeto e do mesmo tamanho que o programa lê com o mesmo índice (`isto.voo[i]` e `isto.gas[i]`), um embaixo do outro. */
function emPares(gs: Guardados, passos: Passo[], andam: (id: number) => Set<number> | undefined): Guardados {
  const deCada = new Map<number, Guardado[]>();
  for (const g of new Set(gs.values())) if (!g.chaves && g.n > 1 && [...g.ids].some(andam)) deCada.set(g.dono, [...(deCada.get(g.dono) ?? []), g]);
  for (const [dono, todos] of deCada) {
    if (todos.length < 2) continue;
    // um que ganha a casa dele uma linha depois do outro ainda é par
    const casam = (a: Guardado, b: Guardado) => a.n === b.n && passos.every((p) => {
      const [x, y] = [a, b].map((g) => p.montao[String(colecaoDe(g, p))]?.itens?.length);
      return x === undefined || y === undefined || !p.montao[String(dono)] || Math.abs(x - y) < 2;
    });
    for (const g of todos) {
      const deles = [...g.ids].map(andam).find(Boolean)!;
      const outro = g.par ? undefined : todos.find((o) => o !== g && todos.indexOf(o) < todos.indexOf(g) && [...o.ids].some((id) => [...(andam(id) ?? [])].some((x) => deles.has(x))) && casam(o, g));
      if (!outro) continue;
      const par = [...(outro.par ?? [outro]), g];
      for (const x of par) x.par = par;
    }
    for (const g of todos) if (g.par) g.indices = g === g.par[g.par.length - 1] && g.par.some((x) => x.indices);
  }
  if (![...gs.values()].some((g) => g.par)) return gs;
  // os de um par ficam seguidos no cartão
  const r: Guardados = new Map();
  for (const g of gs.values()) for (const x of g.par ?? [g]) for (const id of x.ids) if (gs.get(id) === x) r.set(id, x);
  return r;
}

interface Medida {
  w: number;
  h: number;
  casa: number;
  chave: number;
  cabe: number;
  porLinha: number;
  linhas: number;
  /** De uma linha de casas até a outra. */
  passo: number;
  /** Onde as casas começam, depois do nome do campo. */
  x: number;
  y: number;
}
/** Embaixo do último dos que andam juntos vem o número de cada posição. */
const comPosicao = (g: Guardado) => !!g.par && g.par[g.par.length - 1] === g;
/** O espaço da coleção no cartão, com até `maximo` de largura. */
export function medidaDoGuardado(g: Guardado, largo: number): Medida {
  const { w: casa, cabe } = tamanhoDaCasa(Math.min(24, Math.max(...(g.par ?? [g]).map((x) => x.letras))), ALTO, 18);
  const chave = g.chaves ? Math.max(ALTO, larguraDe(g.chaves, LETRA) + 18) : 0;
  const cada = casa + (chave ? chave + 3 : 0) + (chave ? 14 : VAO);
  const nome = larguraDe(Math.max(...(g.par ?? [g]).map((x) => x.campo.length)), LETRA) + 16;
  const n = Math.max(1, g.n);
  // quebrados em duas linhas, os de um par já não se leem como colunas: por eles o cartão fica um pouco mais largo
  const maximo = g.par && nome + n * cada <= 760 ? Math.max(largo, nome + n * cada) : largo;
  // o nome em cima quando do lado dele só caberia uma casa
  const emCima = Math.floor((maximo - nome) / cada) < Math.min(2, n);
  const x = emCima ? 0 : nome;
  const porLinha = Math.min(n, Math.max(1, Math.floor((maximo - x) / cada)));
  const linhas = Math.ceil(n / porLinha);
  const passo = ALTO + 7 + (comPosicao(g) ? 26 : 0) + (g.indices ? 26 : 0);
  const y = emCima ? 28 : 0;
  return { w: Math.max(nome, x + porLinha * cada), h: y + linhas * passo + 5, casa, chave, cabe, porLinha, linhas, passo, x, y };
}

const apontadosEm = (g: Guardado, d: Desenho | undefined, p: Passo): Apontado[] => {
  if (g.par) return [...new Map(g.par.flatMap((x) => soDele(x, p.desenhos.find((q) => q.id === colecaoDe(x, p)), p)).map((a) => [a.nome, a])).values()];
  return soDele(g, d, p);
};
const soDele = (g: Guardado, d: Desenho | undefined, p: Passo): Apontado[] => {
  const js = (d?.apontados ?? []).filter((a) => a.eixo === 0 && a.valor >= 0 && a.valor < g.n);
  if (!g.semCartao?.size) return js;
  const xs = itensDe(p.montao[String(colecaoDe(g, p))]);
  return [...js, ...variaveisDe(p).flatMap((v): Apontado[] => {
    const k = ehRef(v.valor) && g.semCartao!.has(v.valor.ref) ? xs.findIndex((x) => x.ref === v.valor.ref) : -1;
    return k < 0 || k >= g.n || js.some((a) => a.nome === v.nome) ? [] : [{ nome: v.nome, eixo: 0, valor: k }];
  })];
};
/** O que está em cada ficha e também numa coleção de um cartão, e quantos sobram para esperar embaixo da ficha. */
export function repartir(passos: Passo[], fichas: Map<number, { membros: Set<number>; foraDela: number }>, gs: Guardados) {
  if (!fichas.size || !gs.size) return;
  const grupos = [...new Set(gs.values())];
  for (const g of grupos) g.semCartao = new Set([...g.itens].filter((x) => [...fichas.values()].some((f) => f.membros.has(x))));
  const comEles = grupos.filter((g) => g.semCartao!.size);
  if (!comEles.length) return;
  const mais = new Map<number, number>();
  for (const p of passos) {
    const seguros = new Set(variaveisDe(p).flatMap((v) => (ehRef(v.valor) ? [v.valor.ref] : [])));
    const guardados = new Set<number>();
    for (const g of comEles) for (const x of itensDe(p.montao[String(colecaoDe(g, p))])) if (ehRef(x) && g.semCartao!.has(x.ref)) { guardados.add(x.ref); g.indices ||= seguros.has(x.ref); }
    for (const [id, f] of fichas) {
      const dentro = new Set(p.montao[String(id)]?.itens?.map((x) => x.ref));
      mais.set(id, Math.max(mais.get(id) ?? 0, [...f.membros].filter((x) => seguros.has(x) && !dentro.has(x) && !guardados.has(x) && p.montao[String(x)]).length));
    }
  }
  for (const [id, f] of fichas) f.foraDela = Math.min(f.foraDela, mais.get(id) ?? 0);
}
/** Os objetos que alguma coleção de cartão mostra neste passo. */
export const nosGuardados = (gs: Guardados, p: Passo) => new Set([...new Set(gs.values())].flatMap((g) => (g.semCartao?.size ? itensDe(p.montao[String(colecaoDe(g, p))]).flatMap((x) => (ehRef(x) && g.semCartao!.has(x.ref) ? [x.ref] : [])) : [])));
/** As variáveis que aparecem embaixo de uma casa dela. */
export const nomesNoGuardado = (g: Guardado, p: Passo) => apontadosEm(g, p.desenhos.find((d) => d.id === colecaoDe(g, p)), p).filter((a) => !a.campo).map((a) => a.nome);

/** As casas da coleção, a partir do canto (`x0`, `y0`) do lugar dela no cartão. Responde onde está a casa de cada objeto que ela guarda. */
export function porGuardado(m: Atores, g: Guardado, t: Medida, e: Pick<Estado, 'passo' | 'pecas'>, x0: number, y0: number): Map<number, { x: number; k: number }> {
  const casas = new Map<number, { x: number; k: number }>();
  const p = e.passo;
  const id = colecaoDe(g, p);
  const o = p.montao[String(id)];
  if (!o) return casas;
  const escrita = escritaDe(p, g.porClasse);
  const d: Desenho = p.desenhos.find((x) => x.id === id) ?? { id, forma: o.entradas ? 'dicionário' : (o.tipo ?? 'vetor'), nomes: [] };
  const xs = itensDe(o);
  m.set(`bloco:${id}`, novo({ forma: 'texto', x: x0, y: y0 + (t.y ? 10 : ALTO / 2), z: -2, anc: 'e', texto: g.campo, tam: LETRA, apagado: 0.35, camada: 1 }));
  const cada = t.casa + (t.chave ? t.chave + 17 : VAO);
  const em = (k: number): [number, number] => [x0 + t.x + (k % t.porLinha) * cada + (t.chave ? t.chave + 3 : 0) + t.casa / 2, y0 + t.y + Math.floor(k / t.porLinha) * t.passo + ALTO / 2];
  const apontados = apontadosEm(g, d, p);
  const usada = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
  xs.slice(0, g.n).forEach((v, k) => {
    const [x, y] = em(k);
    if (ehRef(v) && !casas.has(v.ref)) casas.set(v.ref, { x, k });
    const chave = chaveDaCasa(d, p, e.pecas, 0, k);
    const fora = foraDoTrecho(d.trecho, k, apontados);
    if (o.entradas) m.set(`chave:${chave}`, novo({ x: x - t.casa / 2 - 3 - t.chave / 2, y, z: -3, w: t.chave, h: ALTO, esp: 10, texto: chaveEscrita(o.entradas[k][0], p), tam: LETRA, apagado: d.daVez === undefined || k > d.daVez ? 0.3 : 0, uso: k === d.daVez ? 1 : 0, usado: d.daVez !== undefined && k < d.daVez ? 1 : 0, camada: 1 }));
    m.set(chave, novo({ x, y, z: -3, w: t.casa, h: ALTO, esp: 12, texto: cortar(escrita(v), t.cabe), tam: 23, apagado: fora ? FORA : 0, usado: usada(k) && !fora ? 1 : 0, camada: 1, entra: [0, -50], sai: [0, -50] }));
  });
  if (!xs.length) m.set(`vazio:${id}`, novo({ x: x0 + t.x + 26, y: y0 + t.y + ALTO / 2, z: -3, w: 52, h: ALTO - 6, oco: 1, apagado: 0.45, camada: 1 }));
  if (comPosicao(g)) xs.slice(0, g.n).forEach((_, k) => m.set(`num:${id}:0:${k}`, novo({ forma: 'texto', x: em(k)[0], y: em(k)[1] + ALTO / 2 + 14, z: -3, texto: String(k), tam: 18, apagado: apontados.some((a) => a.valor === k) ? 0 : 0.6, camada: 1 })));
  // de um par, os nomes ficam embaixo do último
  if (g.par && !comPosicao(g)) return casas;
  const porCasa = new Map<number, string[]>();
  for (const a of apontados) porCasa.set(a.valor, [...(porCasa.get(a.valor) ?? []), a.nome]);
  for (const [k, ns] of porCasa) ns.forEach((n, i) => m.set(`indice:${id}:${n}`, novo({ forma: 'texto', x: em(k)[0] + (i - (ns.length - 1) / 2) * larguraDe(n.length + 1, 22), y: em(k)[1] + ALTO / 2 + (comPosicao(g) ? 36 : 16), z: -3, texto: n, tam: 22, peso: 700, apagado: apontados.some((a) => a.nome === n && a.longe) ? 0.55 : 0, camada: 3 })));
  return casas;
}
