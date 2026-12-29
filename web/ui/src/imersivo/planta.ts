// A planta da cena: dadas as estruturas, com as formas que cada uma pode ter
// (um vetor numa linha só ou em duas, um dicionário em uma ou duas colunas),
// escolhe a forma, o tamanho e o lugar de cada uma para a letra ficar a maior
// possível, sem nada para fora da tela.
import { novo, type Atores, type Vista } from './arranjo';

export interface Bloco {
  /** O nome desta forma, o mesmo em todos os passos. */
  id?: string;
  w: number;
  h: number;
  /** O tamanho da letra nesta forma, quando ela não é a de sempre (1). */
  k?: number;
  /** O tamanho da letra dos valores, na medida de uma casa comum (1): um texto comprido vem em letra menor. */
  letra?: number;
  /** O mesmo, quando o que se lê é o tamanho da casa e não o da letra (um mapa pequeno). Só vale para arrumar o que já se escolheu mostrar. */
  casa?: number;
  /** O que a leitura perde nesta forma: um vetor curto quebrado em duas linhas. */
  perde?: number;
  /** As variáveis cujo nome o bloco escreve. */
  nomes?: Set<string>;
  por(m: Atores, x: number, y: number): void;
}
type Medida = Pick<Bloco, 'w' | 'h' | 'k' | 'letra' | 'casa' | 'perde'>;
/** Uma estrutura e as formas dela, da preferida para as outras. */
export interface Peca<B extends Medida = Bloco> {
  formas: B[];
  /** O quanto o programa usa a estrutura, de 0 a 1. */
  peso?: number;
  /** As estruturas do programa que estão nela. */
  ids?: number[];
  /** Já vem com a letra pequena: não encolhe para outra crescer. */
  fixa?: boolean;
}
/** Onde fica a peça `i`, em que forma e em que tamanho. */
export interface Lugar {
  i: number;
  forma: number;
  escala: number;
  x: number;
  y: number;
}
/** A ordem em que as estruturas entram na planta: a dada, as mais altas primeiro, a mais alta seguida das mais largas ou a principal na frente. */
export type Ordem = 'dada' | 'altas' | 'largas' | 'principal';
export interface Planta {
  lugares: Lugar[];
  w: number;
  h: number;
  /** O tamanho da letra da estrutura que ficou menor, na mesma conta do zoom da câmera. Das que o programa pouco usa se cobra menos. */
  menor: number;
  /** O quanto a planta agrada: letra grande no que o programa mais usa, sem quebrar nem apertar. */
  nota: number;
  /** Em que ordem elas vieram. */
  ordem: Ordem;
}

/** O bloco inteiro maior ou menor. */
export function emEscala(b: Bloco, k: number): Bloco {
  if (k === 1) return b;
  return {
    w: b.w * k,
    h: b.h * k,
    letra: b.letra,
    casa: b.casa,
    nomes: b.nomes,
    por(m, x, y) {
      const n: Atores = new Map();
      b.por(n, 0, 0);
      const vai = ([a, c]: [number, number]): [number, number] => [a * k, c * k];
      for (const [c, a] of n)
        m.set(c, novo({
          ...a, x: x + a.x * k, y: y + a.y * k, z: a.z * k, w: a.forma === 'aresta' ? a.w * Math.sqrt(k) : a.w * k, h: a.h * k, esp: a.esp * k, tam: a.tam * k, r: a.r * k,
          pontos: a.pontos && a.pontos.map(([px, py]): [number, number] => [x + px * k, y + py * k]),
          entra: a.entra && vai(a.entra), sai: a.sai && vai(a.sai),
          lugares: a.lugares?.map(([px, py, anc]) => [x + px * k, y + py * k, anc]),
        }));
    },
  };
}

const comoUm = (a: Bloco, b: Bloco, w: number, h: number, pa: [number, number], pb: [number, number]): Bloco => ({
  w,
  h,
  letra: Math.min(a.letra ?? 1, b.letra ?? 1),
  perde: (a.perde ?? 0) + (b.perde ?? 0),
  nomes: new Set([...(a.nomes ?? []), ...(b.nomes ?? [])]),
  por(m, x, y) {
    a.por(m, x + pa[0], y + pa[1]);
    b.por(m, x + pb[0], y + pb[1]);
  },
});
/** Dois blocos num só: `b` à direita de `a`. */
export function doLado(a: Bloco, b: Bloco, vao = 90): Bloco {
  const w = a.w + vao + b.w;
  return comoUm(a, b, w, Math.max(a.h, b.h), [(a.w - w) / 2, 0], [(w - b.w) / 2, 0]);
}
/** Dois blocos num só: `a` em cima de `b`. */
export function emCimaDe(a: Bloco, b: Bloco, vao = 56): Bloco {
  const h = a.h + vao + b.h;
  return comoUm(a, b, Math.max(a.w, b.w), h, [0, (a.h - h) / 2], [0, (h - b.h) / 2]);
}

/** O vão entre duas colunas (x), entre duas fileiras (y) e entre dois blocos da mesma coluna (p). No telefone cada um tira letra. */
interface Vaos {
  x: number;
  y: number;
  p: number;
}
const VAOS: Record<'pc' | 'telefone', Vaos> = { pc: { x: 64, y: 40, p: 34 }, telefone: { x: 46, y: 38, p: 34 } };
/** Os menores vãos do telefone, em que ainda se vê onde uma estrutura acaba e a outra começa. */
const JUSTOS: Vaos = { x: 34, y: 26, p: 24 };

/** Quantas vezes mais largo do que o de cima um bloco pode ser, do lado de um bem mais alto. */
const MAIS_LARGO = 2.4;

interface Medido {
  /** A forma, na lista da peça. */
  f: number;
  w: number;
  h: number;
  /** O tamanho da letra. */
  k: number;
  letra: number;
  perde: number;
}
interface Coluna {
  w: number;
  h: number;
  xs: { i: number; b: Medido }[];
}
interface Fileira {
  h: number;
  w: number;
  colunas: Coluna[];
}

/** Uma fileira com os blocos de `de` a `ate`, de altura `h`: um baixo cabe em cima do outro. Nada quando passa da largura. */
function fileira(formas: Medido[][], de: number, ate: number, h: number, W: number, vaos: Vaos): Fileira | null {
  const colunas: Coluna[] = [];
  let w = 0;
  for (let i = de; i <= ate; i++) {
    const u = colunas[colunas.length - 1];
    // do lado de uma alta sobra altura: ali um mais largo também cabe embaixo do outro
    const sobra = colunas.length > 1 && Math.max(...colunas.map((c) => c.h)) > u.h * 1.6 ? MAIS_LARGO : 1.08;
    const embaixo = u && formas[i].find((b) => u.h + vaos.p + b.h <= h && b.w <= u.w * sobra && b.w >= u.w * 0.25 && w + Math.max(0, b.w - u.w) <= W);
    if (embaixo) {
      w += Math.max(0, embaixo.w - u.w);
      [u.w, u.h] = [Math.max(u.w, embaixo.w), u.h + vaos.p + embaixo.h];
      u.xs.push({ i, b: embaixo });
    } else {
      let b: Medido | null = null;
      for (const f of formas[i]) if (f.h <= h && (!b || f.w < b.w)) b = f;
      if (!b) return null;
      w += b.w + (colunas.length ? vaos.x : 0);
      colunas.push({ w: b.w, h: b.h, xs: [{ i, b }] });
    }
    if (w > W) return null;
  }
  // onde sobra largura, cada um volta para a forma preferida
  for (const c of colunas)
    for (const x of c.xs)
      for (const b of formas[x.i]) {
        if (b === x.b) break;
        const [nw, nh] = [Math.max(b.w, ...c.xs.map((o) => (o === x ? 0 : o.b.w))), c.h - x.b.h + b.h];
        if (nh > h || w - c.w + nw > W) continue;
        w += nw - c.w;
        [x.b, c.w, c.h] = [b, nw, nh];
        break;
      }
  return { h: Math.max(...colunas.map((c) => c.h)), w, colunas };
}

/** As fileiras mais baixas que cabem na largura `W`, na ordem dada. */
function empilhar(formas: Medido[][], W: number, porFileira: number, vaos: Vaos): { fs: Fileira[]; h: number } | null {
  const n = formas.length;
  const estreito = formas.map((xs) => Math.min(...xs.map((b) => b.w)));
  const melhor: ({ h: number; f: Fileira | null; de: number } | null)[] = [{ h: -vaos.y, f: null, de: 0 }];
  for (let j = 1; j <= n; j++) {
    melhor[j] = null;
    const alturas = new Set<number>();
    for (let i = j; i > 0 && j - i < porFileira; i--) {
      if (estreito[i - 1] > W) break;
      for (const b of formas[i - 1]) alturas.add(b.h);
      const antes = melhor[i - 1];
      if (!antes) continue;
      for (const h of [...alturas].sort((a, b) => a - b)) {
        if (melhor[j] && antes.h + vaos.y + h >= melhor[j]!.h) break;
        const f = fileira(formas, i - 1, j - 1, h, W, vaos);
        if (!f) continue;
        melhor[j] = { h: antes.h + vaos.y + f.h, f, de: i - 1 };
        break;
      }
    }
    if (!melhor[j]) return null;
  }
  const fs: Fileira[] = [];
  for (let j = n; j > 0; j = melhor[j]!.de) fs.unshift(melhor[j]!.f!);
  return { fs, h: melhor[n]!.h };
}

/** Todas as ordens de `n` coisas, a dada primeiro. */
const trocasDe = (n: number): number[][] => (n < 2 ? [Array.from({ length: n }, (_, i) => i)] : trocasDe(n - 1).flatMap((xs) => Array.from({ length: n }, (_, k) => [...xs.slice(0, n - 1 - k), n - 1, ...xs.slice(n - 1 - k)])));
/** As mesmas fileiras, na ordem em que cada estrutura sai menos do lugar em que já estava. */
function comoEstava(fs: Fileira[], onde: (i: number) => [number, number] | undefined, vaos: Vaos): Fileira[] {
  /** A ordem que menos mexe, num eixo: `medida` é o tamanho de cada parte nele. */
  const menosMexe = <X,>(xs: X[], medida: (x: X) => number, vao: number, dentro: (x: X) => number[], eixo: 0 | 1): X[] => {
    if (xs.length < 2 || xs.length > 5 || !xs.some((x) => dentro(x).some((i) => onde(i)))) return xs;
    const tudo = xs.reduce((n, x) => n + medida(x) + vao, -vao);
    let [melhor, menos] = [xs, Infinity];
    for (const troca of trocasDe(xs.length)) {
      let [a, mexe] = [-tudo / 2, 0];
      for (const k of troca) {
        const c = (a + medida(xs[k]) / 2) / (tudo || 1);
        for (const i of dentro(xs[k])) { const antes = onde(i); if (antes) mexe += Math.max(0, Math.abs(c - antes[eixo]) - 0.08); }
        a += medida(xs[k]) + vao;
      }
      if (mexe < menos - 0.12) [melhor, menos] = [troca.map((k) => xs[k]), mexe];
    }
    return melhor;
  };
  const deFora = (f: Fileira) => f.colunas.flatMap((c) => c.xs.map((x) => x.i));
  return menosMexe(fs, (f) => f.h, vaos.y, deFora, 1).map((f) => ({ ...f, colunas: menosMexe(f.colunas, (c) => c.w, vaos.x, (c) => c.xs.map((x) => x.i), 0) }));
}

export interface Folgas {
  /** O que sobra dos lados. */
  lados: number;
  /** O que sobra em cima e embaixo: o lugar da conta. */
  alto: number;
  /** O mais perto que a cena chega: uma casa sozinha não enche a tela. */
  maximo: number;
  /** Os vãos entre as estruturas e as ligações delas não cedem: é como se mede se ainda cabe mais uma. */
  soltas?: boolean;
}
/** Uma estrutura menos usada do que isso pode ficar menor do que as outras. */
const POUCO_USO = 0.34;
/** Com a letra deste tamanho já se lê sem esforço. */
const FOLGADA = 0.6;

/** Menor do que isto a letra passa a ser difícil: nenhuma estrutura encolhe para outra crescer. */
const LEGIVEL = { pc: 0.36, telefone: 0.335 };

/** O mais que uma estrutura cresce no espaço que sobra. */
const MAIOR = 1.75;

/** Num mapa pequeno, a casa que ainda se vê bem, na medida de `casa` (uns 17 pontos na tela). */
const CASA_VISTA = 0.22;
/** Os mapas pequenos do telefone só crescem quando as casas deles ficariam difíceis de ver, e as outras quase não perdem com isso. */
function comMapas(pecas: Peca<Medida>[], vista: Vista, folga: Folgas, crescer: boolean, planta: (ps: Peca<Medida>[]) => Planta): Planta {
  const mapa = (p: Peca<Medida>) => p.formas.some((b) => b.casa);
  if (!crescer || !pecas.some(mapa)) return planta(pecas);
  // sem as casas grandes, a não ser que a forma já venha escolhida
  const quais = pecas.map((p) => { const menores = p.formas.flatMap((b, f) => (b.casa && b.casa > 1 ? [] : [f])); return menores.length ? menores : p.formas.map((_, f) => f); });
  const r = planta(pecas.map((p, i) => ({ ...p, formas: quais[i].map((f) => p.formas[f]) })));
  const antes: Planta = { ...r, lugares: r.lugares.map((l) => ({ ...l, forma: quais[l.i][l.forma] })) };
  /** A menor casa dos mapas e a menor letra dos outros. */
  const medir = (x: Planta) => {
    const zoom = Math.min(folga.maximo, vista.w / (x.w + folga.lados), vista.h / (x.h + folga.alto));
    const de = (quem: boolean) => Math.min(...x.lugares.filter((l) => mapa(pecas[l.i]) === quem).map((l) => { const b = pecas[l.i].formas[l.forma]; return zoom * l.escala * (b.k ?? 1) * (quem ? b.casa! : (b.letra ?? 1)); }));
    return { casa: de(true), letra: de(false) };
  };
  const era = medir(antes);
  if (era.casa >= CASA_VISTA) return antes;
  const depois = planta(pecas.map((p) => (mapa(p) ? { ...p, formas: p.formas.map((b) => ({ ...b, letra: b.casa })) } : p)));
  const fica = medir(depois);
  return fica.casa > era.casa * 1.15 && (fica.letra >= era.letra * 0.92 || fica.letra >= 0.31) ? depois : antes;
}
/** A planta em que as letras ficam maiores, com peso para o que o programa mais usa. `crescer`: o espaço que sobra vai para elas. `onde`: em que ponto da tela a peça já estava, de -0,5 a 0,5. */
export function fazerPlanta(pecas: Peca<Medida>[], vista: Vista, folga: Folgas, qual: Ordem | 'melhor' | 'depressa' = 'melhor', crescer = false, onde?: (i: number) => [number, number] | undefined): Planta {
  return comMapas(pecas, vista, folga, crescer, (ps) => comVaosCertos(ps, vista, folga, qual, crescer, onde));
}
function comVaosCertos(pecas: Peca<Medida>[], vista: Vista, folga: Folgas, qual: Ordem | 'melhor' | 'depressa', crescer: boolean, onde?: (i: number) => [number, number] | undefined): Planta {
  const larga = comVaos(pecas, vista, folga, qual, crescer, onde, VAOS[vista.estreita ? 'telefone' : 'pc']);
  // no telefone, antes de a letra ficar difícil, os vãos entre as estruturas cedem (o que fica na cena foi escolhido com os de sempre)
  if (!vista.estreita || vista.emPe || !crescer || folga.soltas || pecas.length < 2 || larga.menor >= LEGIVEL.telefone * 1.06) return larga;
  const justa = comVaos(pecas, vista, folga, qual, crescer, onde, JUSTOS);
  return justa.nota > larga.nota ? justa : larga;
}
function comVaos(pecas: Peca<Medida>[], vista: Vista, folga: Folgas, qual: Ordem | 'melhor' | 'depressa', crescer: boolean, onde: ((i: number) => [number, number] | undefined) | undefined, vaos: Vaos): Planta {
  if (!pecas.length) return { lugares: [], w: 0, h: 0, menor: folga.maximo, nota: 0, ordem: 'dada' };
  // para só comparar divisões do trecho, uma conta mais curta basta
  const depressa = qual === 'depressa';
  const porFileira = vista.emPe ? 1 : 9;
  const legivel = LEGIVEL[vista.estreita ? 'telefone' : 'pc'];
  /** `perto`: o zoom que já serviu para uma planta quase igual. */
  const tentar = (formas: Medido[][], perto = 0) => {
    const cabe = (z: number) => {
      const r = empilhar(formas, vista.w / z - folga.lados, porFileira, vaos);
      return r && r.h <= vista.h / z - folga.alto ? r : null;
    };
    let [ruim, bom] = [perto ? Math.min(folga.maximo, perto * 1.25) : folga.maximo, perto ? perto * 0.8 : 0.005];
    let r = cabe(ruim);
    if (r) return { ...r, zoom: ruim };
    r = cabe(bom);
    if (!r) return null;
    for (let k = 0; k < (depressa ? 6 : perto ? 5 : 8); k++) {
      const z = Math.sqrt(ruim * bom);
      const x = cabe(z);
      if (x) [bom, r] = [z, x];
      else ruim = z;
    }
    return { ...r, zoom: bom };
  };
  const pesos = pecas.map((p) => 0.35 + (p.peso ?? 0.4));
  const soma = pesos.reduce((a, b) => a + b, 0);
  const fraco = pecas.map((p) => !p.fixa && (p.peso ?? 1) < POUCO_USO);
  const medidas = pecas.map((p) => p.formas.map((b, f): Medido => ({ f, w: b.w, h: b.h, k: b.k ?? 1, letra: b.letra ?? 1, perde: b.perde ?? 0 })));
  // primeiro só as formas que não perdem nada; depois as de casa baixa e as quebradas; por fim as de letra menor
  const ate = (perde: number) => (b: Medido) => b.k === 1 && b.perde <= perde;
  const modos = [ate(0), ate(0.05), ate(0.3), ate(9), () => true].map((serve) => medidas.map((xs) => (xs.some(serve) ? xs.filter(serve) : xs.slice(0, 1))));
  const quantas = (m: Medido[][]) => m.reduce((n, xs) => n + xs.length, 0);
  // a que o programa mais usa é a principal: para ela crescer, as outras encolhem
  const mais = Math.max(...pesos);
  const deLado = pesos.map((p, i) => !pecas[i].fixa && p < mais * 0.8);
  const escalas = [(_: number) => 1, ...[fraco, deLado].flatMap((quem, j) => (quem.some(Boolean) && quem.some((x) => !x) && (!j || quem.some((x, i) => x !== fraco[i])) ? (depressa ? [0.7] : [0.8, 0.66, ...(j ? [0.54] : [])]).map((k) => (i: number) => (quem[i] ? k : 1)) : []))];
  const dada = pecas.map((_, i) => i);
  const maiores = (de: (b: Medido) => number) => [...dada].sort((a, b) => de(medidas[b][0]) - de(medidas[a][0]));
  const deQue: Record<Ordem, () => number[]> = { dada: () => dada, altas: () => maiores((b) => b.h), largas: () => { const alta = maiores((b) => b.h)[0]; return [alta, ...maiores((b) => b.w).filter((i) => i !== alta)]; }, principal: () => [...dada].sort((a, b) => Number(pesos[b] >= mais - 1e-9) - Number(pesos[a] >= mais - 1e-9)) };
  // outra ordem só quando a cena fica bem maior
  const nomes: Ordem[] = vista.emPe || pecas.length < 3 || depressa ? ['dada'] : qual === 'melhor' ? ['dada', 'altas', 'largas', 'principal'] : [qual as Ordem];
  const ordens = nomes.map((nome) => ({ nome, ordem: deQue[nome]() })).filter((x, i, xs) => !xs.slice(0, i).some((y) => y.ordem.join() === x.ordem.join()));
  interface Achada { nota: number; fs: Fileira[]; h: number; zoom: number; menor: number; ordem: number[]; nome: Ordem; quais: Medido[][]; escalas: number[] }
  const avaliar = (quais: Medido[][], nome: Ordem, ordem: number[], escalas: number[], perto = 0): Achada | null => {
    const r = tentar(ordem.map((i) => (escalas[i] === 1 ? quais[i] : quais[i].map((b) => ({ ...b, w: b.w * escalas[i], h: b.h * escalas[i], k: b.k * escalas[i] })))), perto);
    if (!r) return null;
    const letras = r.fs.flatMap((f) => f.colunas.flatMap((c) => c.xs.map((x) => [pesos[ordem[x.i]], r.zoom * x.b.k * x.b.letra, x.b.perde, ordem[x.i]])));
    // letra maior do que a de ler com folga não vale o aperto das outras, e a menor de todas conta mais
    const menor = Math.min(...letras.map(([, z]) => z));
    // nenhuma outra com a letra maior do que a da principal
    const principal = Math.max(...letras.map(([p, z]) => (p >= mais - 1e-9 ? z : 0)));
    const sombra = letras.reduce((s, [p, z]) => s + (z > principal * 1.05 ? p * Math.log(z / principal) : 0), 0) / soma;
    // nem outra que o programa usa bem menor do que a maior de todas
    // (a que só recebe o resultado é pouco usada e é o que se quer ver: aqui todas as do programa contam igual)
    const maiorDeTodas = Math.max(...letras.map(([, z]) => z));
    const some = letras.reduce((s, [p, z, , i]) => s + (pecas[i].ids?.length ? mais : p) * Math.max(0, Math.log(Math.min(maiorDeTodas, FOLGADA) / z) - 0.12), 0) / soma;
    // as caixas das variáveis não passam das estruturas: depois disso, o tamanho delas não ensina mais nada
    const estrutura = Math.min(...letras.map(([, z, , i]) => (pecas[i].ids?.length ? z : Infinity)));
    const exagero = Number.isFinite(estrutura) ? letras.reduce((s, [p, z, , i]) => s + (pecas[i].ids?.length ? 0 : p * Math.max(0, Math.log(z / estrutura) - 0.15)), 0) / soma : 0;
    const nota = letras.reduce((s, [p, z, perde]) => s + p * (Math.log(Math.min(z, FOLGADA)) + 0.15 * Math.log(z) + 9 * Math.min(0, Math.log(z / legivel)) - perde), 0) / soma + 0.35 * Math.log(Math.min(menor, FOLGADA)) + 4 * Math.min(0, Math.log(menor / legivel)) - (nome !== 'dada' ? 0.1 : 0) - (principal < FOLGADA * 0.8 ? 2 * sombra : 0) - 1.2 * some - 1.5 * exagero;
    return { nota, fs: r.fs, h: r.h, zoom: r.zoom, menor: Math.min(...letras.map(([, z], k) => (escalas[ordem[k]] < 1 ? z / (vista.estreita ? 0.9 : 0.75) : z))), ordem, nome, quais, escalas };
  };
  let melhor: Achada | null = null;
  for (const quais of modos.filter((m, i) => !i || quantas(m) > quantas(modos[i - 1])))
    for (const { nome, ordem } of ordens)
      for (const escala of escalas) {
        const x = avaliar(quais, nome, ordem, pecas.map((_, i) => escala(i)));
        if (x && (!melhor || x.nota > melhor.nota + 1e-6)) melhor = x;
      }
  // cada uma um pouco maior ou menor, enquanto a planta melhora: a grande cede lugar para a que ficou pequena
  if (crescer && melhor && pecas.length > 1 && pecas.length < 10)
    for (let volta = 0; volta < 10; volta++) {
      const antes: Achada = melhor;
      for (const [i, p] of pecas.entries())
        for (const vezes of p.fixa ? [] : [0.86, 1 / 0.86]) {
          const nova = antes.escalas[i] * vezes;
          if (nova < 0.5 || nova > MAIOR) continue;
          const x = avaliar(antes.quais, antes.nome, antes.ordem, antes.escalas.map((k, j) => (j === i ? nova : k)), antes.zoom);
          if (x && x.nota > melhor.nota + 0.004) melhor = x;
        }
      if (melhor === antes) break;
    }
  if (!melhor) return { lugares: pecas.map((_, i) => ({ i, forma: 0, escala: 1, x: 0, y: 0 })), w: 0, h: 0, menor: 0, nota: -99, ordem: 'dada' };
  const { zoom, menor, ordem } = melhor;
  let { fs } = melhor;
  const escalas1 = [...melhor.escalas];
  if (crescer) {
    // o que sobra da tela vai sempre para a que está com a letra menor: nenhuma fica pequena do lado de outra grande
    const formaDe = new Map(fs.flatMap((f) => f.colunas.flatMap((c) => c.xs.map((x) => [ordem[x.i], medidas[ordem[x.i]][x.b.f]] as const))));
    const letraDe = (i: number) => zoom * formaDe.get(i)!.k * formaDe.get(i)!.letra * escalas1[i];
    // com a mesma letra, cresce primeiro a que o programa mais usa
    const vez = (i: number) => letraDe(i) * (1 + 0.25 * (1 - pesos[i] / mais));
    const podem = new Set(pecas.map((_, i) => i));
    while (podem.size) {
      const i = [...podem].reduce((a, b) => (vez(b) < vez(a) ? b : a));
      const nova = escalas1[i] * 1.06;
      // quem não é a principal não passa muito da que ficou menor
      const teto = pesos[i] >= mais - 1e-9 ? FOLGADA : Math.min(FOLGADA, 1.08 * Math.min(...pecas.map((p, j) => (p.fixa || j === i ? Infinity : letraDe(j)))));
      const r = nova > MAIOR || letraDe(i) * 1.06 > teto ? null
        : empilhar(ordem.map((j) => { const [m, k] = [formaDe.get(j)!, j === i ? nova : escalas1[j]]; return [{ ...m, w: m.w * k, h: m.h * k, k: m.k * k }]; }), vista.w / zoom - folga.lados, porFileira, vaos);
      if (r && r.h <= vista.h / zoom - folga.alto) [escalas1[i], fs, melhor.h] = [nova, r.fs, r.h];
      else podem.delete(i);
    }
  }
  if (onde) fs = comoEstava(fs, (i) => onde(ordem[i]), vaos);
  // o que sobra de altura vira espaço entre as fileiras
  const vy = vaos.y + Math.min(50, Math.max(0, vista.h / zoom - folga.alto - melhor.h) / (fs.length + 1));
  const lugares: Lugar[] = [];
  const W = Math.max(...fs.map((f) => f.w));
  const H = fs.reduce((s, f) => s + f.h + vy, -vy);
  let y = -H / 2;
  for (const f of fs) {
    let x = -f.w / 2;
    for (const c of f.colunas) {
      let cy = y + (f.h - c.h) / 2;
      for (const { i, b } of c.xs) {
        lugares.push({ i: ordem[i], forma: b.f, escala: escalas1[ordem[i]], x: x + c.w / 2, y: cy + b.h / 2 });
        cy += b.h + vaos.p;
      }
      x += c.w + vaos.x;
    }
    y += f.h + vy;
  }
  return { lugares, w: W, h: H, menor, nota: melhor.nota, ordem: melhor.nome };
}
