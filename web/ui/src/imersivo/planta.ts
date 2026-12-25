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
  /** O que a leitura perde nesta forma: um vetor curto quebrado em duas linhas. */
  perde?: number;
  /** As variáveis cujo nome o bloco escreve. */
  nomes?: Set<string>;
  por(m: Atores, x: number, y: number): void;
}
type Medida = Pick<Bloco, 'w' | 'h' | 'k' | 'letra' | 'perde'>;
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
export interface Planta {
  lugares: Lugar[];
  w: number;
  h: number;
  /** O tamanho da letra da estrutura que ficou menor, na mesma conta do zoom da câmera. Das que o programa pouco usa se cobra menos. */
  menor: number;
  /** O quanto a planta agrada: letra grande no que o programa mais usa, sem quebrar nem apertar. */
  nota: number;
  /** As mais altas vieram primeiro, fora da ordem dada. */
  altas?: boolean;
}

/** O bloco inteiro maior ou menor. */
export function emEscala(b: Bloco, k: number): Bloco {
  if (k === 1) return b;
  return {
    w: b.w * k,
    h: b.h * k,
    letra: b.letra,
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

export interface Folgas {
  /** O que sobra dos lados. */
  lados: number;
  /** O que sobra em cima e embaixo: o lugar da conta. */
  alto: number;
  /** O mais perto que a cena chega: uma casa sozinha não enche a tela. */
  maximo: number;
}
/** Uma estrutura menos usada do que isso pode ficar menor do que as outras. */
const POUCO_USO = 0.34;
/** Com a letra deste tamanho já se lê sem esforço. */
const FOLGADA = 0.6;

/** Menor do que isto a letra passa a ser difícil: nenhuma estrutura encolhe para outra crescer. */
const LEGIVEL = { pc: 0.36, telefone: 0.335 };

/** O mais que uma estrutura cresce no espaço que sobra. */
const MAIOR = 1.75;

/** A planta em que as letras ficam maiores, com peso para o que o programa mais usa. `crescer`: o espaço que sobra vai para elas. */
export function fazerPlanta(pecas: Peca<Medida>[], vista: Vista, folga: Folgas, qual: 'melhor' | 'altas' | 'na ordem' | 'dada' = 'melhor', crescer = false): Planta {
  if (!pecas.length) return { lugares: [], w: 0, h: 0, menor: folga.maximo, nota: 0 };
  const vaos = VAOS[vista.estreita ? 'telefone' : 'pc'];
  const porFileira = vista.emPe ? 1 : 9;
  const legivel = LEGIVEL[vista.estreita ? 'telefone' : 'pc'];
  const tentar = (formas: Medido[][]) => {
    const cabe = (z: number) => {
      const r = empilhar(formas, vista.w / z - folga.lados, porFileira, vaos);
      return r && r.h <= vista.h / z - folga.alto ? r : null;
    };
    let [ruim, bom] = [folga.maximo, 0.005];
    let r = cabe(ruim);
    if (r) return { ...r, zoom: ruim };
    r = cabe(bom);
    if (!r) return null;
    for (let k = 0; k < (qual === 'dada' ? 6 : 8); k++) {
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
  // para só comparar divisões do trecho, uma conta mais curta basta
  const depressa = qual === 'dada';
  const escalas = [(_: number) => 1, ...[fraco, deLado].flatMap((quem, j) => (quem.some(Boolean) && quem.some((x) => !x) && (!j || quem.some((x, i) => x !== fraco[i])) ? (depressa ? [0.7] : [0.8, 0.66, ...(j ? [0.54] : [])]).map((k) => (i: number) => (quem[i] ? k : 1)) : []))];
  const ordens = [pecas.map((_, i) => i)];
  if (!vista.emPe && pecas.length > 2 && qual !== 'dada' && qual !== 'na ordem') {
    // outra ordem (as altas juntas) só quando a cena fica bem maior
    const altas = [...ordens[0]].sort((a, b) => medidas[b][0].h - medidas[a][0].h);
    if (qual === 'altas') ordens[0] = altas;
    else if (altas.some((x, i) => x !== i)) ordens.push(altas);
  }
  let melhor: { nota: number; fs: Fileira[]; h: number; zoom: number; menor: number; ordem: number[]; escala: (i: number) => number } | null = null;
  for (const quais of modos.filter((m, i) => !i || quantas(m) > quantas(modos[i - 1])))
    for (const [o, ordem] of ordens.entries())
      for (const escala of escalas) {
        const r = tentar(ordem.map((i) => quais[i].map((b) => ({ ...b, w: b.w * escala(i), h: b.h * escala(i), k: b.k * escala(i) }))));
        if (!r) continue;
        const letras = r.fs.flatMap((f) => f.colunas.flatMap((c) => c.xs.map((x) => [pesos[ordem[x.i]], r.zoom * x.b.k * x.b.letra, x.b.perde])));
        // letra maior do que a de ler com folga não vale o aperto das outras, e a menor de todas conta mais
        const menor = Math.min(...letras.map(([, z]) => z));
        // nenhuma outra com a letra maior do que a da principal
        const principal = Math.max(...letras.map(([p, z]) => (p >= mais - 1e-9 ? z : 0)));
        const sombra = letras.reduce((s, [p, z]) => s + (z > principal * 1.05 ? p * Math.log(z / principal) : 0), 0) / soma;
        const nota = letras.reduce((s, [p, z, perde]) => s + p * (Math.log(Math.min(z, FOLGADA)) + 0.15 * Math.log(z) + 9 * Math.min(0, Math.log(z / legivel)) - perde), 0) / soma + 0.35 * Math.log(Math.min(menor, FOLGADA)) + 4 * Math.min(0, Math.log(menor / legivel)) - (o || qual === 'altas' ? 0.1 : 0) - (principal < FOLGADA * 0.8 ? 2 * sombra : 0);
        if (!melhor || nota > melhor.nota + 1e-6) melhor = { nota, fs: r.fs, h: r.h, zoom: r.zoom, menor: Math.min(...letras.map(([, z], k) => (escala(ordem[k]) < 1 ? z / (vista.estreita ? 0.9 : 0.75) : z))), ordem, escala };
      }
  if (!melhor) return { lugares: pecas.map((_, i) => ({ i, forma: 0, escala: 1, x: 0, y: 0 })), w: 0, h: 0, menor: 0, nota: -99 };
  const { zoom, menor, ordem } = melhor;
  let { fs } = melhor;
  const escalas1 = pecas.map((_, i) => melhor!.escala(i));
  if (crescer) {
    // o que sobra da tela vai para as mais usadas primeiro, sem mudar o tamanho das outras
    const formaDe = new Map(fs.flatMap((f) => f.colunas.flatMap((c) => c.xs.map((x) => [ordem[x.i], x.b.f] as const))));
    const parados = new Set<number>();
    const porUso = pecas.map((_, i) => i).sort((a, b) => pesos[b] - pesos[a]);
    while (parados.size < pecas.length)
      for (const i of porUso) {
        if (parados.has(i)) continue;
        const b = medidas[i][formaDe.get(i)!];
        const nova = escalas1[i] * 1.1;
        const tenta = escalas1.map((k, j) => (j === i ? nova : k));
        // a principal cresce primeiro, e as outras não passam dela
        const limite = i === porUso[0] ? FOLGADA : Math.min(FOLGADA, 1.02 * zoom * escalas1[porUso[0]] * medidas[porUso[0]][formaDe.get(porUso[0])!].k * medidas[porUso[0]][formaDe.get(porUso[0])!].letra);
        const r = nova > MAIOR || zoom * b.k * b.letra * nova > limite ? null
          : empilhar(ordem.map((j) => [medidas[j][formaDe.get(j)!]].map((m) => ({ ...m, w: m.w * tenta[j], h: m.h * tenta[j], k: m.k * tenta[j] }))), vista.w / zoom - folga.lados, porFileira, vaos);
        if (r && r.h <= vista.h / zoom - folga.alto) [escalas1[i], fs, melhor.h] = [nova, r.fs, r.h];
        else parados.add(i);
      }
  }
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
  return { lugares, w: W, h: H, menor, nota: melhor.nota, altas: ordem.some((x, i) => x !== i) };
}
