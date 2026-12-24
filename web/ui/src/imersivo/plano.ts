// Pontos no plano: quando o programa usa dois números de cada item como
// coordenadas (`p.x` e `p.y`, `var (ax, ay) = pts[a]`, `xs[i]` com `ys[i]`),
// a cena mostra também onde eles ficam, com o par em uso ligado.
import { novo, type Ator, type Atores } from './arranjo';
import { numeroCurto } from './nome';
import type { Bloco } from './planta';
import { ehRef, variaveisDe, type Desenho, type Passo, type Valor } from './rastro';

interface Ponto {
  /** Quem é: a posição no vetor, ou o número do objeto. */
  k: string;
  x: number;
  y: number;
  nomes: string[];
  usado: boolean;
}
export interface Plano {
  id: number;
  titulo: string;
  pontos(p: Passo): Ponto[];
  /** O menor x, o maior x, o menor y e o maior y do trecho inteiro. */
  limites: [number, number, number, number];
  /** Linhas crescem para baixo; num plano, y cresce para cima. */
  paraBaixo: boolean;
}

const PARES = [['x', 'y'], ['px', 'py'], ['posx', 'posy'], ['linha', 'coluna'], ['lin', 'col']];
const numero = (v: Valor | undefined) => (v && (v.tipo === 'inteiro' || v.tipo === 'real') ? Number(v.texto) : NaN);
/** Menos pontos do que isso não formam uma figura. */
const POUCOS = 3;
const MUITOS = 40;

/** Os planos do trecho. Com uma tabela na tela, linha e coluna já têm onde aparecer. */
export function acharPlanos(passos: Passo[]): Plano[] {
  const candidatos: Omit<Plano, 'limites'>[] = [];
  const temTabela = passos.some((p) => p.desenhos.some((d) => d.forma === 'matriz'));
  const vetores = new Map<string, Desenho>();
  const classes = new Map<string, [string, string]>();
  for (const p of passos) {
    for (const d of p.desenhos) if (d.forma === 'vetor' && !d.cena) for (const n of d.nomes) if (!vetores.has(n)) vetores.set(n, d);
    for (const o of Object.values(p.montao)) {
      if (!o.campos || !o.classe || classes.has(o.classe)) continue;
      const cs = Object.keys(o.campos);
      const par = PARES.find(([a, b]) => [a, b].every((c) => cs.some((x) => x.toLowerCase() === c)));
      const nomes = par?.map((c) => cs.find((x) => x.toLowerCase() === c)!) as [string, string] | undefined;
      const outros = Object.entries(o.campos).filter(([n, v]) => !nomes?.includes(n) && (ehRef(v) || v.tipo === 'inteiro' || v.tipo === 'real'));
      classes.set(o.classe, nomes && !outros.length && (par![0] !== 'linha' && par![0] !== 'lin' || !temTabela) ? nomes : ['', '']);
    }
  }
  for (const [classe, [cx, cy]] of classes) {
    if (!cx) continue;
    const deLinha = /^lin/i.test(cx);
    candidatos.push({
      id: -10 - candidatos.length, titulo: `${classe} no plano`, paraBaixo: deLinha,
      pontos: (p) => {
        const nomes = new Map<number, string[]>();
        const q = p.quadros[p.quadros.length - 1];
        for (const v of [...(q?.variaveis ?? []), ...variaveisDe(p)]) if (ehRef(v.valor) && !nomes.get(v.valor.ref)?.includes(v.nome)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) ?? []), v.nome]);
        const andou = new Set(p.objetos?.passadas ?? []);
        return Object.entries(p.montao).filter(([, o]) => o.classe === classe).map(([id, o]) => {
          const [a, b] = [numero(o.campos?.[cx]), numero(o.campos?.[cy])];
          return { k: `o${id}`, x: deLinha ? b : a, y: deLinha ? a : b, nomes: nomes.get(Number(id)) ?? [], usado: andou.has(Number(id)) };
        });
      },
    });
  }
  const indicesEm = (d: Desenho | undefined, k: number) => (d?.apontados ?? []).filter((a) => a.eixo === 0 && a.valor === k).map((a) => a.nome);
  // `var (ax, ay) = pts[a]`
  for (const nome of passos[0]?.planos ?? []) {
    if (!vetores.has(nome)) continue;
    candidatos.push({
      id: vetores.get(nome)!.id, titulo: `${nome} no plano`, paraBaixo: false,
      pontos: (p) => {
        const d = p.desenhos.find((x) => x.id === vetores.get(nome)!.id);
        return (p.montao[String(vetores.get(nome)!.id)]?.itens ?? []).map((v, k) => {
          const xs = ehRef(v) ? p.montao[String(v.ref)]?.itens : undefined;
          return { k: `${k}`, x: numero(xs?.[0]), y: xs?.length === 2 ? numero(xs[1]) : NaN, nomes: indicesEm(d, k), usado: false };
        });
      },
    });
  }
  // `xs[i]` com `ys[i]`
  for (const [nome, dx] of vetores) {
    const par = /^(.*)x(s?)$/i.exec(nome);
    const outro = par && nome.replace(/x(s?)$/i, (t) => (t[0] === 'x' ? 'y' : 'Y') + t.slice(1));
    const dy = outro ? vetores.get(outro) : undefined;
    if (!dy) continue;
    candidatos.push({
      id: dx.id, titulo: `${nome} e ${outro} no plano`, paraBaixo: false,
      pontos: (p) => {
        const [a, b] = [p.montao[String(dx.id)]?.itens ?? [], p.montao[String(dy.id)]?.itens ?? []];
        const ds = [dx, dy].map((d) => p.desenhos.find((x) => x.id === d.id));
        return a.slice(0, b.length).map((v, k) => ({ k: `${k}`, x: numero(v), y: numero(b[k]), nomes: [...new Set(ds.flatMap((d) => indicesEm(d, k)))], usado: false }));
      },
    });
  }
  return candidatos.flatMap((c) => {
    const lim: Plano['limites'] = [Infinity, -Infinity, Infinity, -Infinity];
    let mais = 0;
    let antes = '';
    for (const p of passos) {
      const chave = Object.keys(p.montao).join();
      const ps = c.pontos(p).filter((q) => Number.isFinite(q.x) && Number.isFinite(q.y));
      if (chave === antes && ps.length === mais) continue;
      antes = chave;
      mais = Math.max(mais, ps.length);
      if (mais > MUITOS) return [];
      for (const q of ps) [lim[0], lim[1], lim[2], lim[3]] = [Math.min(lim[0], q.x), Math.max(lim[1], q.x), Math.min(lim[2], q.y), Math.max(lim[3], q.y)];
    }
    return mais >= POUCOS && (lim[1] > lim[0] || lim[3] > lim[2]) ? [{ ...c, limites: lim }] : [];
  });
}

const LADO = 400;
export function blocoDoPlano(plano: Plano, p: Passo): Bloco | null {
  const ps = plano.pontos(p).filter((q) => Number.isFinite(q.x) && Number.isFinite(q.y));
  if (ps.length < 2) return null;
  const [x0, x1, y0, y1] = plano.limites;
  const k = LADO / Math.max(x1 - x0, y1 - y0);
  const [w, h] = [Math.max(160, (x1 - x0) * k), Math.max(160, (y1 - y0) * k)];
  const [W, H] = [w + 190, h + 170];
  return {
    w: W,
    h: H,
    por(m: Atores, cx, cy) {
      const [ex, ey] = [cx - w / 2 + 10, cy + 20];
      const em = (q: { x: number; y: number }): [number, number] => [ex + (q.x - x0) * k + (w - (x1 - x0) * k) / 2, ey + (plano.paraBaixo ? 1 : -1) * ((q.y - y0) * k - ((y1 - y0) * k) / 2)];
      const c = `plano:${plano.id}`;
      m.set(`${c}:titulo`, novo({ forma: 'texto', x: cx, y: cy - H / 2 + 12, texto: plano.titulo, tam: 23, mono: false, apagado: 0.3 }));
      // os dois eixos, com o menor e o maior valor de cada um
      const [esq, dir, cima, baixo] = [ex - 46, ex + w + 40, ey - h / 2 - 46, ey + h / 2 + 40];
      const pe = plano.paraBaixo ? cima : baixo;
      m.set(`${c}:eixos`, novo({ forma: 'aresta', pontos: [[esq, plano.paraBaixo ? baixo : cima], [esq, pe], [dir, pe]], x: esq, y: pe, w: 2, apagado: 0.5, camada: -2 }));
      const marca = (n: string, texto: number, x: number, y: number, anc: Ator['anc'] = 'c') => m.set(`${c}:${n}`, novo({ forma: 'texto', x, y, texto: numeroCurto(String(texto)), tam: 19, apagado: 0.55, anc }));
      const fora = plano.paraBaixo ? -18 : 20;
      marca('x0', x0, em({ x: x0, y: y0 })[0], pe + fora);
      if (x1 > x0) marca('x1', x1, em({ x: x1, y: y0 })[0], pe + fora);
      marca('y0', y0, esq - 10, em({ x: x0, y: y0 })[1], 'd');
      if (y1 > y0) marca('y1', y1, esq - 10, em({ x: x0, y: y1 })[1], 'd');
      // o caminho entre os pontos que a função de agora tem na mão
      const daqui = p.quadros[p.quadros.length - 1]?.variaveis.map((v) => v.nome) ?? [];
      const naMao = daqui.flatMap((n) => ps.find((q) => q.nomes.includes(n)) ?? []).filter((q, i, xs) => xs.indexOf(q) === i);
      if (naMao.length > 1 && naMao.length < 4)
        for (let i = 1; i < naMao.length; i++) {
          const [a, b] = [em(naMao[i - 1]), em(naMao[i])];
          m.set(`${c}:par:${i}`, novo({ forma: 'aresta', pontos: [a, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], b], x: a[0], y: a[1], w: 3.4, verde: 0.8, camada: -1 }));
        }
      for (const q of ps) {
        const [px, py] = em(q);
        const usa = q.nomes.length > 0;
        m.set(`${c}:${q.k}`, novo({ forma: 'disco', x: px, y: py, w: 26, h: 26, esp: 10, usado: usa ? 1 : q.usado ? 0.6 : 0 }));
        const lugares: [number, number, Ator['anc']][] = [[px + 22, py - 14, 'e'], [px - 22, py - 14, 'd'], [px + 22, py + 16, 'e'], [px - 22, py + 16, 'd'], [px, py - 32, 'c'], [px, py + 34, 'c'], [px + 22, py - 38, 'e'], [px - 22, py + 40, 'd']];
        const nome = usa ? q.nomes.slice(0, 2).join(', ') : `(${numeroCurto(String(plano.paraBaixo ? q.y : q.x))}, ${numeroCurto(String(plano.paraBaixo ? q.x : q.y))})`;
        m.set(`${c}:${q.k}:${usa ? 'nome' : 'valor'}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], anc: lugares[0][2], texto: nome, tam: usa ? 24 : 19, peso: usa ? 700 : 500, apagado: usa ? 0 : 0.45, camada: usa ? 5 : 1, tapa: 1, lugares }));
      }
    },
  };
}
