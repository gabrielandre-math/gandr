// A recursão que se divide: quando cada chamada faz duas ou mais, a pilha de
// chamadas mostra só um galho de cada vez. Aqui fica o desenho de todas elas,
// com a de agora acesa e, do lado de cada uma, o que ela devolveu.
import type { Acontecimento, Estado } from './acontecimentos';
import { novo } from './arranjo';
import { nota } from './medidas';
import { cortar, VAO } from './acontecimentos';
import type { Bloco } from './planta';
import { ehRef, recursaoEm, type Montao, type Passo, type Valor } from './rastro';

interface Chamada {
  pai: Chamada | null;
  filhas: Chamada[];
  funcao: string;
  /** Os parâmetros que são um valor simples, com o que cada um recebeu. */
  recebeu: Map<string, string>;
  /** Os que são um vetor pequeno de valores simples: qual vetor e o que havia nele. */
  vetores: Map<string, { ref: number; texto: string }>;
  comObjeto: boolean;
  /** Em que momento ela começou, quando terminou e o que devolveu. */
  nasce: number;
  acaba: number;
  valor?: string;
}
export interface ArvoreDeChamadas {
  raizes: Chamada[];
  titulo: string;
  escrito: (c: Chamada, acabou: boolean) => string;
  /** O que ela devolveu fica escrito nela mesma, e não do lado. */
  dentro: (c: Chamada) => boolean;
  /** A largura de cada uma: um pedaço do vetor pede mais do que um número. */
  largura: (c: Chamada) => number;
  /** O lugar de cada chamada, a partir do canto da árvore dela. */
  lugares: Map<Chamada, { x: number; y: number }>;
  w: number;
  h: number;
}

/** O que um estado mostra da árvore: em que momento ele está e qual chamada está rodando. */
const quando = new WeakMap<Estado, { agora: number; aberta: Chamada | null }>();
const doTrecho = new WeakMap<Passo, ArvoreDeChamadas>();
export const arvoreDeChamadas = (passos: Passo[]) => (passos.length ? doTrecho.get(passos[0]) : undefined);

const ALTO = 50;
const DESCE = 88;
/** Mais chamadas do que isso não se leem num desenho pequeno. */
const MUITAS = { total: 34, folhas: 12, andares: 7 };

/** `8 3 5`: o que há num vetor pequeno, sem os colchetes. */
function emCasas(v: Valor, montao: Montao): string | null {
  const c = ehRef(v) ? montao[String(v.ref)] : undefined;
  if (!c?.itens || c.tipo !== 'vetor' || c.itens.length > 8 || c.itens.some((x) => ehRef(x) || (x.texto ?? '').length > 4)) return null;
  return c.itens.map((x) => x.texto ?? '').join(' ') || '[]';
}
const semColchetes = (t: string) => /^\[(.*)\]$/.exec(t)?.[1].replaceAll(', ', ' ') || t;

/** A pilha das chamadas abertas, para a recursão que faz uma chamada de cada vez. */
export interface Pilha {
  linhas: number;
  titulo: number;
  texto: number;
  /** As funções que devolvem um valor. As outras só esperam e terminam. */
  devolvem: Set<string>;
}
const pilhas = new WeakMap<Passo, Pilha>();
const [LINHA_DA_PILHA, NA_PILHA] = [54, 6];
/** Só quando as chamadas não mexem em nenhuma estrutura, a não ser ler as letras de um texto: aí o assunto do programa são elas. */
export function pilhaDe(passos: Passo[]): Pilha | undefined {
  const mexe = (p: Passo) => p.quadros.length > 1 && (!!p.reta || p.desenhos.some((d) => d.marcas?.lidas.length || d.marcas?.escritas.length));
  return passos.some(recursaoEm) && !passos.some(mexe) ? pilhas.get(passos[0]) : undefined;
}
function medirPilha(passos: Passo[], evs: Acontecimento[]) {
  const r: Pilha = { linhas: 0, titulo: 0, texto: 0, devolvem: new Set() };
  for (const { de, marco, valor } of evs) if (marco === 'retorno' && valor !== undefined) r.devolvem.add(de.andares[de.andares.length - 1].funcao);
  for (const { para } of evs)
    for (const [i, a] of para.andares.entries()) {
      if (!i) continue;
      r.linhas = Math.max(r.linhas, Math.min(i, NA_PILHA));
      [r.titulo, r.texto] = [Math.max(r.titulo, Math.min(a.titulo.length, 30)), Math.max(r.texto, Math.min(textoDaChamada(a.texto, true, a.tem).length, 24))];
    }
  if (r.linhas > 2) pilhas.set(passos[0], r);
}
/** `t = "aab"  i = 0  p = …`: o que a chamada recebeu já está no nome dela. */
const textoDaChamada = (t: string, devolve: boolean, tem?: string) => (tem && t.endsWith(` = ${VAO}`) ? cortar(tem, 24) : t === VAO || t === `devolve ${VAO}` ? 'espera' : (t.length > 24 && / = /.test(t)) || (!devolve && !/ = /.test(t)) ? '' : cortar(t, 24));
export function blocoDaPilha(a: Pilha, e: Estado): Bloco {
  const w = (a.titulo + a.texto) * 24 * 0.6 + 72;
  const alto = LINHA_DA_PILHA + 6;
  return {
    w,
    h: a.linhas * alto + 40,
    letra: 0.8,
    por(m, x, y) {
      const abertas = e.andares.slice(1);
      const fora = abertas.length - a.linhas;
      const y0 = y - (a.linhas * alto + 40) / 2;
      nota(m, 'chamadas', fora > 0 ? `chamadas abertas, e mais ${fora} antes destas` : 'chamadas abertas', x, y0 + 10);
      if (!abertas.length) m.set('pilha:vazia', novo({ x, y: y0 + 40 + LINHA_DA_PILHA / 2, w, h: LINHA_DA_PILHA, oco: 1, apagado: 0.4 }));
      abertas.slice(-a.linhas).forEach((c, k) => {
        const d = Math.max(0, fora) + k;
        const em = d === abertas.length - 1;
        const cy = y0 + 40 + k * alto + LINHA_DA_PILHA / 2;
        m.set(`pilha:${d}`, novo({ x, y: cy, w, h: LINHA_DA_PILHA, esp: em ? 26 : 14, r: 6, apagado: em ? 0 : 0.3 }));
        m.set(`titulo:pilha:${d}`, novo({ forma: 'texto', x: x - w / 2 + 20, y: cy, anc: 'e', texto: cortar(c.titulo, 30), tam: 24, peso: em ? 600 : 400, apagado: em ? 0 : 0.3, camada: 2 }));
        // a conta que espera fica no que sobra da linha, e nunca em cima do fim da chamada
        const sobra = Math.floor((w - 60) / (24 * 0.6 * 1.12)) - Math.min(c.titulo.length, 30) - 1;
        const texto = sobra < 4 ? '' : cortar(textoDaChamada(c.texto, a.devolvem.has(c.funcao), em ? undefined : c.tem), sobra);
        if (texto) m.set(`texto:pilha:${d}`, novo({ forma: 'texto', x: x + w / 2 - 20, y: cy, anc: 'd', texto, tam: 24, peso: 600, apagado: em ? 0 : 0.3, camada: 2 }));
      });
    },
  };
}

/** Acha as chamadas nos acontecimentos do trecho inteiro. */
export function anotarRecursao(passos: Passo[], evs: Acontecimento[]) {
  const todas: Chamada[] = [];
  const pilha: Chamada[] = [];
  let agora = 0;
  const estados = new Map<Estado, { agora: number; aberta: Chamada[] }>();
  for (const ev of evs) {
    if (!estados.has(ev.de)) estados.set(ev.de, { agora, aberta: pilha.slice() });
    const n = ev.para.andares.length - 1;
    if (ev.marco === 'chamada') {
      agora++;
      while (pilha.length >= n && pilha.length) pilha.pop()!.acaba ||= agora;
      const q = ev.para.passo.quadros[n];
      const vs = (q?.variaveis ?? []).filter((v) => v.nome !== 'isto');
      const montao = ev.para.passo.montao;
      const c: Chamada = {
        pai: pilha[pilha.length - 1] ?? null, filhas: [], funcao: ev.para.andares[n]?.funcao ?? '', nasce: agora, acaba: 0,
        recebeu: new Map(vs.filter((v) => !ehRef(v.valor) && v.valor.tipo !== 'nulo').map((v) => [v.nome, v.valor.texto ?? ''])),
        vetores: new Map(vs.flatMap((v) => {
          const texto = emCasas(v.valor, montao);
          return texto === null ? [] : [[v.nome, { ref: v.valor.ref!, texto }]];
        })),
        comObjeto: (q?.variaveis ?? []).some((v) => ehRef(v.valor) && !!montao[String(v.valor.ref)]?.classe),
      };
      c.pai?.filhas.push(c);
      todas.push(c);
      pilha.push(c);
    } else if (ev.marco === 'retorno') {
      agora++;
      const c = pilha[pilha.length - 1];
      const v = c?.vetores.size && /^\[/.test(ev.todo ?? '') ? ev.todo : ev.valor;
      if (c && v !== undefined) c.valor ??= v === 'verdadeiro' ? 'V' : v === 'falso' ? 'F' : v;
      if (c) c.acaba ||= agora;
      while (pilha.length > Math.max(0, n)) pilha.pop()!.acaba ||= agora;
    }
    estados.set(ev.para, { agora, aberta: pilha.slice() });
  }
  medirPilha(passos, evs);
  const a = montar(todas);
  if (!a) return;
  doTrecho.set(passos[0], a);
  for (const [e, { agora, aberta }] of estados) quando.set(e, { agora, aberta: aberta.findLast((c) => a.lugares.has(c)) ?? null });
}

/** A função que mais se divide, quando as chamadas dela cabem num desenho. */
function montar(todas: Chamada[]): ArvoreDeChamadas | null {
  const divide = new Map<string, number>();
  for (const c of todas) if (c.filhas.filter((f) => f.funcao === c.funcao).length > 1) divide.set(c.funcao, (divide.get(c.funcao) ?? 0) + 1);
  const funcao = [...divide].sort((x, y) => y[1] - x[1])[0]?.[0];
  if (!funcao) return null;
  const dela = todas.filter((c) => c.funcao === funcao);
  // dentro de outra que também se divide, este seria só um galho do desenho
  if (funcao === 'anônima' || dela.some((c) => todasAcima(c).some((x) => x.funcao !== funcao && divide.has(x.funcao)))) return null;
  // uma função que anda por objetos já tem o desenho deles
  if (dela.some((c) => c.comObjeto || (c.pai && c.pai.funcao !== funcao && todasAcima(c).some((x) => x.funcao === funcao)))) return null;
  const nomes = [...(dela[0]?.recebeu.keys() ?? [])];
  const variam = nomes.filter((n) => new Set(dela.map((c) => c.recebeu.get(n))).size > 1);
  const cabe = (ns: string[]) => ns.length > 0 && dela.every((c) => ns.map((n) => c.recebeu.get(n) ?? '').join(', ').length <= 9);
  // dividir e juntar: cada chamada fica com um vetor só dela, e mostra o pedaço que recebeu e depois o que devolveu
  const pedaco = variam.length ? undefined : [...(dela[0]?.vetores.keys() ?? [])].find((n) => dela.every((c) => c.vetores.has(n)) && new Set(dela.map((c) => c.vetores.get(n)!.ref)).size === dela.length);
  const mostra = pedaco ? [pedaco] : [variam, variam.slice(0, 2), variam.slice(0, 1)].find(cabe);
  if (!mostra || (!pedaco && new Set(dela.map((c) => mostra.map((n) => c.recebeu.get(n)).join())).size < 2)) return null;
  const devolveu = (c: Chamada) => (pedaco && /^\[/.test(c.valor ?? '') ? semColchetes(c.valor!) : undefined);
  const escrito = (c: Chamada, acabou: boolean) => (pedaco ? (acabou ? devolveu(c) : undefined) ?? c.vetores.get(pedaco)!.texto : mostra.map((n) => c.recebeu.get(n) ?? '').join(', '));
  const raizes = dela.filter((c) => c.pai?.funcao !== funcao);
  const letrasDe = (c: Chamada) => Math.max(escrito(c, false).length, escrito(c, true).length);
  const letras = Math.max(...dela.map(letrasDe));
  const largura = (c: Chamada) => Math.max(50, (pedaco ? letrasDe(c) : letras) * 24 * 0.6 + 24);
  const valor = Math.max(0, ...dela.map((c) => (devolveu(c) === undefined ? (c.valor ?? '').length : 0)));
  if (valor > 8 || letras > 31) return null;
  const aoLado = (valor ? valor * 22 * 0.6 + 14 : 0) + 20;
  const lugares: ArvoreDeChamadas['lugares'] = new Map();
  let [w, h] = [0, 0];
  for (const r of raizes) {
    let [folhas, total, andares] = [0, 0, 0];
    const mede = (c: Chamada, d: number): number => {
      total++;
      andares = Math.max(andares, d + 1);
      const fs = c.filhas.filter((f) => f.funcao === funcao);
      if (!fs.length) folhas++;
      const toda = Math.max(largura(c) + aoLado, fs.reduce((t, f) => t + mede(f, d + 1), 0));
      vaos.set(c, toda);
      return toda;
    };
    const vaos = new Map<Chamada, number>();
    const larga = mede(r, 0);
    if (total > MUITAS.total || folhas > MUITAS.folhas || andares > MUITAS.andares) return null;
    const por = (c: Chamada, d: number, x0: number): number => {
      const fs = c.filhas.filter((f) => f.funcao === funcao);
      let x = x0 + (vaos.get(c)! - fs.reduce((t, f) => t + vaos.get(f)!, 0)) / 2;
      const xs = fs.map((f) => {
        const meio = por(f, d + 1, x);
        x += vaos.get(f)!;
        return meio;
      });
      const [de, ate] = [x0 + largura(c) / 2, x0 + vaos.get(c)! - aoLado - largura(c) / 2];
      const meio = xs.length ? Math.max(de, Math.min(ate, (xs[0] + xs[xs.length - 1]) / 2)) : de;
      lugares.set(c, { x: meio, y: d * DESCE });
      return meio;
    };
    por(r, 0, 0);
    [w, h] = [Math.max(w, larga - 20), Math.max(h, (andares - 1) * DESCE + ALTO)];
  }
  const simples = funcao.split('.').pop()!;
  return { raizes, escrito, dentro: (c) => devolveu(c) !== undefined, largura, lugares, w, h: h + 44, titulo: mostra.length === (pedaco ? dela[0].vetores.size + nomes.length : nomes.length) ? `chamadas de ${simples}(${mostra.join(', ')})` : `chamadas de ${simples}: ${mostra.join(', ')}` };
}
const todasAcima = (c: Chamada): Chamada[] => (c.pai ? [c.pai, ...todasAcima(c.pai)] : []);

/** O desenho das chamadas já feitas num estado. Nada antes da primeira. */
export function blocoDasChamadas(a: ArvoreDeChamadas, e: Estado): Bloco | null {
  const q = quando.get(e);
  const raiz = q && a.raizes.findLast((r) => r.nasce <= q.agora);
  if (!raiz) return null;
  return {
    w: a.w,
    h: a.h,
    letra: 0.8,
    por(m, x, y) {
      // cada árvore no meio do lugar da maior
      const dentro = [...a.lugares].filter(([c]) => c === raiz || todasAcima(c).includes(raiz));
      const larga = Math.max(...dentro.map(([c, l]) => l.x + a.largura(c) / 2));
      const [x0, y0] = [x - larga / 2, y - a.h / 2 + 44 + ALTO / 2];
      nota(m, 'chamadas', a.titulo, x, y - a.h / 2 + 10);
      dentro.forEach(([c, l]) => {
        if (c.nasce > q.agora) return;
        const k = c.nasce;
        const acesa = c === q.aberta;
        const acabou = c.acaba > 0 && c.acaba <= q.agora;
        m.set(`chamada:${k}`, novo({ x: x0 + l.x, y: y0 + l.y, w: a.largura(c), h: ALTO, esp: 18, r: 6, texto: a.escrito(c, acabou), tam: 24, uso: acesa ? 0.85 : 0, usado: acabou && !acesa ? 1 : 0, apagado: 0 }));
        if (acabou && c.valor !== undefined && !a.dentro(c)) m.set(`devolveu:${k}`, novo({ forma: 'texto', x: x0 + l.x + a.largura(c) / 2 + 8, y: y0 + l.y, anc: 'e', texto: c.valor, tam: 22, peso: 650, verde: 1, camada: 2 }));
        const pai = c !== raiz && c.pai && a.lugares.get(c.pai);
        if (pai) {
          const [de, ate]: [number, number][] = [[x0 + pai.x, y0 + pai.y + ALTO / 2], [x0 + l.x, y0 + l.y - ALTO / 2]];
          m.set(`liga:chamada:${k}`, novo({ forma: 'aresta', pontos: [de, [(de[0] + ate[0]) / 2, (de[1] + ate[1]) / 2], ate], x: de[0], y: de[1], w: 2.4, apagado: acesa ? 0.1 : 0.5, camada: -1 }));
        }
      });
    },
  };
}
