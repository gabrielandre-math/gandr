// Pontos no plano: quando o programa usa dois números de cada item como
// coordenadas, a cena mostra também onde eles ficam, com o par em uso ligado.
// Quem diz que são coordenadas é a conta, e nunca o nome: a distância de um par
// a outro, o par que cada posição de dois vetores forma, o passo de uma casa
// para a do lado. Dois números que só dizem linha e coluna de uma tabela, ou
// dois vértices, não vão para o plano.
import { novo, type Ator, type Atores } from './arranjo';
import { numeroCurto } from './nome';
import { emEscala, type Bloco } from './planta';
import { ehRef, variaveisDe, ordemDe, type Desenho, type Passo, type Valor } from './rastro';

interface Ponto {
  /** Quem é: a posição no vetor, ou o número do objeto. */
  k: string;
  x: number;
  y: number;
  nomes: string[];
  usado: boolean;
  /** O nome que ele tem no programa: sem ele, aparecem as coordenadas. */
  rotulo?: string;
  /** De uma segunda lista, ou o ponto procurado: um quadrado. */
  quadrado?: boolean;
  apagado?: number;
  /** O nome dele é o que o programa usa para achar o par: fica à vista também quando uma variável o aponta. */
  comRotulo?: boolean;
  /** Só aparece aqui: o nome vem com as coordenadas. */
  sozinho?: boolean;
  /** O que se lê dentro da marca: o número do centro, ou o do grupo do ponto. */
  numero?: string;
}
interface Traco {
  k: string;
  pontos: [number, number][];
  verde?: number;
  apagado?: number;
}
export interface Plano {
  id: number;
  titulo: string;
  /** Os objetos desta classe são os pontos. */
  classe?: string;
  pontos(p: Passo): Ponto[];
  tracos?(p: Passo): Traco[];
  /** O menor x, o maior x, o menor y e o maior y do trecho inteiro. */
  limites: [number, number, number, number];
  /** Linhas crescem para baixo; num plano, y cresce para cima. */
  paraBaixo: boolean;
  /** O ponto a que os que têm nome se ligam agora: a conta mede a distância até ele. */
  liga?(p: Passo): string | null;
  /** Um tabuleiro: cada posição é uma casa. */
  casas?: boolean;
  /** Os nomes que uma conta usa juntos, um menos o outro, nas duas medidas (`a/b`), e em que passos. */
  pares: Map<string, number[]>;
  /** O número de cada passo no trecho. */
  quando: ReturnType<typeof ordemDe>;
}
type Candidato = Omit<Plano, 'limites' | 'pares' | 'quando'> & { cantos?: [number, number][]; minimo?: number };

const PARES = [['x', 'y'], ['px', 'py'], ['posx', 'posy'], ['linha', 'coluna'], ['lin', 'col']];
const numero = (v: Valor | undefined) => (v && (v.tipo === 'inteiro' || v.tipo === 'real') ? Number(v.texto) : NaN);
const finito = (q: { x: number; y: number }) => Number.isFinite(q.x) && Number.isFinite(q.y);
/** Menos pontos do que isso não formam uma figura. */
const POUCOS = 3;
const MUITOS = 60;
const NOME = '[\\p{L}_][\\p{L}\\d_]*';

/** O par que `v` guarda: uma tupla ou um vetor de dois números. */
const parDe = (v: Valor | undefined, p: Passo): [number, number] => {
  const xs = ehRef(v) ? p.montao[String(v.ref)]?.itens : undefined;
  return xs?.length === 2 ? [numero(xs[0]), numero(xs[1])] : [NaN, NaN];
};
/** O texto que diz quem é o objeto, sem as aspas. */
const rotuloDe = (o: Passo['montao'][string]) => Object.values(o.campos ?? {}).find((v) => v.tipo === 'texto' && v.texto && v.texto !== '""' && v.texto.length < 16)?.texto?.replace(/^"|"$/g, '');
const indicesEm = (d: Desenho | undefined, k: number) => (d?.apontados ?? []).filter((a) => a.eixo === 0 && a.valor === k).map((a) => a.nome);

/** `a[i] * b[i]`: os dois na mesma posição. */
const vezes = (t: string, a: string, b: string) => {
  const m = /^(.+?)\[(.+)\] \* (.+?)\[(.+)\]$/.exec(t);
  return !!m && m[1] === a && m[3] === b && m[2] === m[4];
};

/** O texto de cada conta feita, com o passo em que ela terminou. */
const contasDe = (passos: Passo[]) => passos.map((p, i) => [i, p.contas.flatMap((c) => c.partes.map((x) => x.texto))] as const);
/** O passo está perto de um destes: a conta está sendo feita, ou acabou de dar o valor que a linha usa. */
const perto = (i: number, feitas: number[]) => {
  let [a, b] = [0, feitas.length];
  while (a < b) {
    const m = (a + b) >> 1;
    if (feitas[m] < i - 4) a = m + 1;
    else b = m;
  }
  return a < feitas.length && feitas[a] <= i + 6;
};

/**
 * Os pontos que o programa liga: `a.x - b.x` e `a.y - b.y`, ou `bx - ax` quando
 * `bx` saiu de `pts[b]`. Uma medida só (`xs[i] - xs[j]`) não liga dois pontos.
 */
function paresDaConta(passos: Passo[], todas: string[], vetores: Map<string, Desenho>): Map<string, number[]> {
  // `var (bx, by) = pts[b]`: de que índice saiu cada nome
  const saiu = new Map<string, string>();
  for (const p of passos) {
    const da = p.daLinha ?? [];
    const v = da.findIndex((n) => vetores.has(n));
    if (v < 2 || da.length !== v + 2) continue;
    for (const n of da.slice(0, v)) if (n !== 'var' && n !== 'const') saiu.set(n, da[v + 1]);
  }
  const medidas = new Map<string, Set<string>>();
  const daConta = new Map<string, string[]>();
  for (const t of todas) {
    const m = /^([^-+*/]+) - ([^-+*/]+)$/.exec(t);
    if (!m) continue;
    const [xs, ys] = [m[1], m[2]].map((e) => [...e.matchAll(/(?<![\p{L}\d_.])[\p{L}_][\p{L}\d_]*/gu)].map((x) => x[0]).filter((n) => !vetores.has(n)));
    for (const a of xs) for (const b of ys) {
      const [x, y] = [saiu.get(a) ?? a, saiu.get(b) ?? b];
      if (x === y) continue;
      const k = [x, y].sort().join('/');
      (medidas.get(k) ?? medidas.set(k, new Set()).get(k)!).add(saiu.has(a) ? a : m[1].replace(a, '#'));
      daConta.set(t, [...(daConta.get(t) ?? []), k]);
    }
  }
  const r = new Map<string, number[]>([...medidas].filter(([, s]) => s.size > 1).map(([k]) => [k, []]));
  for (const [i, ts] of contasDe(passos)) for (const t of ts) for (const k of daConta.get(t) ?? []) r.get(k)?.push(i);
  return r;
}

/** Os objetos da classe que o vetor `id` guarda, quando ele não guarda mais nada. */
const osDaClasse = (id: number, classe: string, p: Passo): number[] | null => {
  const o = p.montao[String(id)];
  return o?.tipo === 'vetor' && o.itens!.length > 1 && o.itens!.length <= MUITOS && o.itens!.every((v) => ehRef(v) && p.montao[String(v.ref)]?.classe === classe) ? o.itens!.map((v) => v.ref!) : null;
};
const todasDe = (p: Passo) => [...p.globais, ...p.quadros.flatMap((q) => q.variaveis)];
/**
 * Os nomes dos vetores que são uma rota: uma função recebe o primeiro ponto com
 * o segundo, o segundo com o terceiro, e assim até o último.
 */
function nomesDasRotas(passos: Passo[], classe: string): Set<string> {
  const nomes = new Set<string>();
  const seguidos = new Map<number, number>();
  let antes = '';
  for (const p of passos) {
    const [a, b, mais] = (p.quadros[p.quadros.length - 1]?.variaveis ?? []).flatMap((v) => (ehRef(v.valor) && p.montao[String(v.valor.ref)]?.classe === classe ? [v.valor.ref] : []));
    if (a === undefined || b === undefined || mais !== undefined) { antes = ''; continue; }
    const par = `${p.quadros.length}/${a}/${b}`;
    if (par === antes) continue;
    antes = par;
    const vistos = new Set<number>();
    for (const v of todasDe(p)) {
      const ids = ehRef(v.valor) && !vistos.has(v.valor.ref) ? osDaClasse(v.valor.ref, classe, p) : null;
      if (!ids || ids.length < POUCOS + 1 || nomes.has(v.nome)) continue;
      vistos.add(v.valor.ref!);
      const vai = (k: number) => (ids[k] === a && ids[k + 1] === b) || (ids[k] === b && ids[k + 1] === a);
      const n = seguidos.get(v.valor.ref!) ?? 0;
      const k = vai(n) ? n + 1 : vai(0) ? 1 : 0;
      seguidos.set(v.valor.ref!, k);
      if (k === ids.length - 1) for (const x of todasDe(p)) if (x.valor.ref === v.valor.ref) nomes.add(x.nome);
    }
  }
  return nomes;
}
const rotaDe = (p: Passo, classe: string, nomes: Set<string>): number[][] => {
  const ids = todasDe(p).reverse().flatMap((v) => (nomes.has(v.nome) && ehRef(v.valor) ? [osDaClasse(v.valor.ref, classe, p)] : [])).find((x) => x);
  return ids ? [ids] : [];
};

/** Os planos do trecho. Com uma tabela na tela, linha e coluna já têm onde aparecer. `juntos`: os vetores lidos com o mesmo índice. */
export function acharPlanos(passos: Passo[], juntos: Map<number, number[]> = new Map(), sozinhos: Set<number> = new Set()): Plano[] {
  const candidatos: Candidato[] = [];
  const temTabela = passos.some((p) => p.desenhos.some((d) => d.forma === 'matriz'));
  const vetores = new Map<string, Desenho>();
  const dicionarios = new Map<string, Desenho>();
  const classes = new Map<string, [string, string]>();
  /** Tudo o que o programa calculou, como está no código. */
  const contas = new Set<string>();
  for (const p of passos) {
    for (const c of p.contas) for (const x of c.partes) contas.add(x.texto);
    for (const d of p.desenhos) if (d.forma === 'vetor' && !d.cena) for (const n of d.nomes) if (!vetores.has(n)) vetores.set(n, d);
    for (const d of p.desenhos) if (!d.cena && p.montao[String(d.id)]?.entradas?.length) for (const n of d.nomes) if (!dicionarios.has(n)) dicionarios.set(n, d);
    for (const o of Object.values(p.montao)) {
      if (!o.campos || !o.classe || classes.has(o.classe)) continue;
      const cs = Object.keys(o.campos);
      const par = PARES.find(([a, b]) => [a, b].every((c) => cs.some((x) => x.toLowerCase() === c)));
      const nomes = par?.map((c) => cs.find((x) => x.toLowerCase() === c)!) as [string, string] | undefined;
      const outros = Object.entries(o.campos).filter(([n, v]) => !nomes?.includes(n) && (ehRef(v) || v.tipo === 'inteiro' || v.tipo === 'real'));
      classes.set(o.classe, nomes && !outros.length && (par![0] !== 'linha' && par![0] !== 'lin' || !temTabela) ? nomes : ['', '']);
    }
  }
  const todas = [...contas];
  const quando = ordemDe(passos);
  const vetorEm = (nome: string, p: Passo) => p.desenhos.find((x) => x.id === vetores.get(nome)!.id);

  // ----- objetos -----
  /** `(f.peso - peso) ** 2 + (f.doce - doce) ** 2`: que campos entram na distância, e as variáveis do outro lado dela. */
  const distancia = new Map<string, [string, string]>();
  const deCampo = new RegExp(`(?<![\\w.\\]])${NOME}\\.(${NOME}|${NOME}\\[[01]\\]) - (${NOME}(?:\\.${NOME})*)`, 'gu');
  for (const t of todas) {
    const m = [...t.matchAll(deCampo)].map((x) => [x[1], x[2]] as const);
    const campos = [...new Set(m.map((x) => x[0]))];
    if (campos.length === 2) distancia.set(campos.join('/'), campos.map((c) => m.find((x) => x[0] === c)![1]) as [string, string]);
  }
  for (const [classe, xy] of [...classes]) {
    if (xy[0]) continue;
    const o = passos.flatMap((p) => Object.values(p.montao)).find((x) => x.classe === classe);
    for (const k of distancia.keys()) {
      const [a, b] = k.split('/');
      const temOsDois = [a, b].every((c) => o?.campos && c.replace(/\[[01]\]$/, '') in o.campos);
      if (temOsDois) classes.set(classe, [a, b]);
    }
  }
  /** O valor de `peso` ou de `c[0]` no objeto. */
  const noCampo = (o: Passo['montao'][string], campo: string, p: Passo): number => {
    const m = /^(.*)\[([01])\]$/.exec(campo);
    if (!m) return numero(o.campos?.[campo]);
    const v = o.campos?.[m[1]];
    return parDe(v, p)[Number(m[2])];
  };
  for (const [classe, [cx, cy]] of classes) {
    if (!cx) continue;
    const deLinha = /^lin/i.test(cx);
    // o ponto de que se mede a distância, quando ele são duas variáveis
    const alvo = distancia.get(`${cx}/${cy}`)?.every((n) => !n.includes('.')) ? distancia.get(`${cx}/${cy}`)! : null;
    // `isto.canto.x + isto.largura`: um retângulo a partir de um ponto
    const lados = [cx, cy].map((c) => {
      const r = new RegExp(`^(${NOME})\\.(${NOME})\\.${c.replace(/[[\]]/g, '\\$&')} \\+ (${NOME})\\.(${NOME})$`, 'u');
      return todas.map((t) => r.exec(t)).find((m) => m && m[1] === m[3]);
    });
    const comAlvo = alvo ? contasDe(passos).flatMap(([i, ts]) => (ts.some((t) => alvo.some((n) => t.endsWith(`- ${n}`) || t.includes(`- ${n})`))) ? [i] : [])) : [];
    const quadro = lados[0] && lados[1] && lados[0][2] === lados[1][2] ? { canto: lados[0][2], w: lados[0][4], h: lados[1][4] } : null;
    const rotas = nomesDasRotas(passos, classe);
    candidatos.push({
      id: -10 - candidatos.length, titulo: `${classe} no plano`, classe, paraBaixo: deLinha,
      // a distância entre dois pontos já é uma figura
      minimo: distancia.has(`${cx}/${cy}`) ? 2 : POUCOS,
      pontos: (p) => {
        const nomes = new Map<number, string[]>();
        const q = p.quadros[p.quadros.length - 1];
        for (const v of [...(q?.variaveis ?? []), ...variaveisDe(p)]) if (ehRef(v.valor) && !nomes.get(v.valor.ref)?.includes(v.nome)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) ?? []), v.nome]);
        const andou = new Set(p.objetos?.passadas ?? []);
        const ps: Ponto[] = Object.entries(p.montao).filter(([, o]) => o.classe === classe).map(([id, o]) => {
          const [a, b] = [noCampo(o, cx, p), noCampo(o, cy, p)];
          return { k: `o${id}`, x: deLinha ? b : a, y: deLinha ? a : b, nomes: nomes.get(Number(id)) ?? [], usado: andou.has(Number(id)), rotulo: rotuloDe(o), sozinho: sozinhos.has(Number(id)) };
        });
        if (alvo) {
          const [x, y] = alvo.map((n) => numero(q?.variaveis.find((v) => v.nome === n)?.valor));
          ps.push({ k: 'alvo', x, y, nomes: [], usado: true, quadrado: true });
        }
        return ps;
      },
      liga: alvo ? (p) => (perto(quando.get(p) ?? -99, comAlvo) ? 'alvo' : null) : undefined,
      tracos: quadro
        ? (p) => Object.entries(p.montao).flatMap(([id, o]) => {
            const canto = o.campos?.[quadro.canto];
            const c = ehRef(canto) ? p.montao[String(canto.ref)] : undefined;
            const [w, h] = [numero(o.campos?.[quadro.w]), numero(o.campos?.[quadro.h])];
            if (!c || c.classe !== classe || !(w > 0) || !(h > 0)) return [];
            const [x, y] = [noCampo(c, cx, p), noCampo(c, cy, p)];
            return [{ k: `quadro${id}`, pontos: [[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]] as [number, number][], apagado: 0.1 }];
          })
        : rotas.size
          ? (p) => rotaDe(p, classe, rotas).map((ids) => ({ k: 'rota', apagado: 0.35, pontos: ids.map((id): [number, number] => { const o = p.montao[String(id)]; const [a, b] = [noCampo(o, cx, p), noCampo(o, cy, p)]; return deLinha ? [b, a] : [a, b]; }) }))
          : undefined,
    });
  }

  // ----- listas de pares -----
  const subtrai = todas.some((t) => new RegExp(`^${NOME} - ${NOME}$`, 'u').test(t));
  const lista = (nome: string, p: Passo, quadrado = false, chave = ''): Ponto[] => {
    const v = vetores.get(nome)!;
    const d = vetorEm(nome, p);
    const usadas = d?.marcas?.lidas.length ? d.marcas.lidas : [];
    return (p.montao[String(v.id)]?.itens ?? []).map((x, k) => {
      const [a, b] = parDe(x, p);
      return { k: `${chave}${k}`, x: a, y: b, nomes: indicesEm(d, k), usado: usadas.some(([i, j]) => k >= i && k <= j), quadrado };
    });
  };
  /** O caminho por onde passou cada item de uma lista que troca de lugar no plano. */
  const rastros = (nome: string) => {
    const v = vetores.get(nome)!;
    const onde = new Map<number, { i: number; ponto: [number, number] }[]>();
    passos.forEach((p, i) => (p.montao[String(v.id)]?.itens ?? []).forEach((x, k) => {
      const [a, b] = parDe(x, p);
      if (!Number.isFinite(a) || !Number.isFinite(b)) return;
      const ps = onde.get(k) ?? onde.set(k, []).get(k)!;
      const u = ps[ps.length - 1]?.ponto;
      if (!u || u[0] !== a || u[1] !== b) ps.push({ i, ponto: [a, b] });
    }));
    return onde;
  };
  // `pontos[i].0 - centros[c].0`
  const pares = new Map<string, string[]>();
  for (const t of todas) {
    const m = new RegExp(`^(${NOME})\\[.+?\\]\\.0 - (${NOME})\\[.+?\\]\\.0$`, 'u').exec(t);
    if (m && vetores.has(m[1]) && vetores.has(m[2]) && todas.some((x) => x.startsWith(`${m[1]}[`) && x.includes(`.1 - ${m[2]}[`))) pares.set(m[1], [...new Set([...(pares.get(m[1]) ?? [m[1]]), m[2]])]);
  }
  for (const [a, [, b]] of pares) {
    const donos = b ? [...(juntos.get(vetores.get(a)!.id) ?? [])].filter((id) => id !== vetores.get(a)!.id) : [];
    const caminhos = b ? rastros(b) : null;
    // o vetor do lado que diz de qual centro cada ponto é
    const donoEm = (p: Passo, xs: Ponto[], ys: Ponto[]) => donos.map((id) => p.montao[String(id)]?.itens).find((v) => v?.length === xs.length && v.every((x) => x.tipo === 'inteiro' && Number(x.texto) >= -1 && Number(x.texto) < ys.length));
    candidatos.push({
      id: vetores.get(a)!.id, titulo: `${a}${b ? ` e ${b}` : ''} no plano`, paraBaixo: false,
      pontos: (p) => {
        const [xs, ys] = [lista(a, p), b ? lista(b, p, true, 'b') : []];
        const dono = donoEm(p, xs, ys);
        return [...xs.map((q, k) => ({ ...q, numero: dono && Number(dono[k].texto) >= 0 ? dono[k].texto : undefined })), ...ys.map((q, k) => ({ ...q, numero: ys.length > 1 ? String(k) : undefined }))];
      },
      tracos: b
        ? (p) => {
            const [xs, ys] = [lista(a, p), lista(b, p)];
            // de cada ponto até o centro que o vetor do lado diz que é o dele
            const donoDe = donoEm(p, xs, ys);
            const i = quando.get(p) ?? Infinity;
            return [
              ...(donoDe ?? []).flatMap((v, k): Traco[] => (ys[Number(v.texto)] ? [{ k: `dono${k}`, pontos: [[xs[k].x, xs[k].y], [ys[Number(v.texto)].x, ys[Number(v.texto)].y]], apagado: 0.55 }] : [])),
              ...[...caminhos!].flatMap(([k, ps]): Traco[] => {
                const ate = ps.filter((x) => x.i <= i).map((x) => x.ponto);
                // de onde ele acabou de vir, mais fraco do que a ligação em uso, e só por um tempo
                const u = ps.filter((x) => x.i <= i).pop();
                return ate.length > 1 && i - u!.i < 4 ? [{ k: `rastro${k}`, pontos: ate.slice(-2), apagado: 0.45 }] : [];
              }),
            ];
          }
        : undefined,
    });
  }
  // ----- um par para cada nome: `lugares["sede"]` é `(0, 0)` -----
  for (const [nome, d] of dicionarios) {
    const entradas = (p: Passo) => p.montao[String(d.id)]?.entradas ?? [];
    const [de, ate] = [new RegExp(`^(${NOME})(\\[.+?\\])?\\.0 - (${NOME})(?:\\[.+?\\])?\\.0$`, 'u'), (a: string, b: string) => todas.some((t) => t.includes('.1 - ') && t.startsWith(a) && t.includes(` - ${b}`))];
    const medidos = todas.flatMap((t) => { const m = de.exec(t); return m && ate(m[1], m[3]) ? [m] : []; });
    const seus = new Set(passos.flatMap((p) => entradas(p).map(([, v]) => v.ref)));
    const guarda = (n: string) => n === nome || passos.some((p) => variaveisDe(p).some((v) => v.nome === n && ehRef(v.valor) && seus.has(v.valor.ref)));
    // é a conta que diz que são coordenadas: um par menos o outro, nas duas medidas
    if (!medidos.some((m) => guarda(m[1]) && guarda(m[3])) && !(passos[0]?.planos?.includes(nome) && subtrai)) continue;
    if (!passos.every((p) => entradas(p).every(([k, v]) => k.tipo === 'texto' && parDe(v, p).every(Number.isFinite)))) continue;
    candidatos.push({
      id: d.id, titulo: `${nome} no plano`, paraBaixo: false,
      pontos: (p) => {
        const daqui = p.quadros[p.quadros.length - 1]?.variaveis ?? [];
        const vs = daqui.some((v) => ehRef(v.valor) && seus.has(v.valor.ref)) ? daqui : variaveisDe(p);
        return entradas(p).map(([k, v], i): Ponto => {
          const [x, y] = parDe(v, p);
          return { k: `${i}`, x, y, nomes: vs.filter((o) => (ehRef(o.valor) ? o.valor.ref === v.ref : o.valor.tipo === 'texto' && o.valor.texto === k.texto)).map((o) => o.nome), usado: false, rotulo: (k.texto ?? '').replace(/^"|"$/g, ''), comRotulo: true };
        });
      },
    });
  }
  // `var (ax, ay) = pts[a]`, com a diferença de dois deles numa conta
  for (const nome of passos[0]?.planos ?? []) {
    if (!vetores.has(nome) || !subtrai || pares.has(nome)) continue;
    candidatos.push({ id: vetores.get(nome)!.id, titulo: `${nome} no plano`, paraBaixo: false, pontos: (p) => lista(nome, p).map((q) => ({ ...q, usado: false })) });
  }

  // ----- dois vetores -----
  const naMesma = (a: Desenho, b: Desenho) => a.id !== b.id && !!juntos.get(a.id)?.includes(b.id);
  const deDois = (a: string, b: string, tracos?: Candidato['tracos']) => {
    const [dx, dy] = [vetores.get(a)!, vetores.get(b)!];
    candidatos.push({
      id: dx.id, titulo: `${a} e ${b} no plano`, paraBaixo: false, tracos,
      pontos: (p) => {
        const [xs, ys] = [p.montao[String(dx.id)]?.itens ?? [], p.montao[String(dy.id)]?.itens ?? []];
        const ds = [dx, dy].map((d) => p.desenhos.find((x) => x.id === d.id));
        return xs.slice(0, ys.length).map((v, k): Ponto => ({ k: `${k}`, x: numero(v), y: numero(ys[k]), nomes: [...new Set(ds.flatMap((d) => indicesEm(d, k)))], usado: false }));
      },
    });
  };
  /** `xs[i] * ys[prox]`: de que ponto a que ponto vai cada lado que a conta usa, e quando. */
  const ladosDaConta = (nx: string, ny: string) => {
    const cruz = new RegExp(`^(${nx}|${ny})\\[(${NOME})\\] \\* (${nx}|${ny})\\[(${NOME})\\]$`, 'u');
    const r: { i: number; a: number; b: number }[] = [];
    for (const [i, ts] of contasDe(passos))
      for (const t of ts) {
        const m = cruz.exec(t);
        if (!m || m[1] === m[3] || m[2] === m[4]) continue;
        const [a, b] = [m[2], m[4]].map((n) => numero(variaveisDe(passos[i - 1] ?? passos[i]).find((v) => v.nome === n)?.valor)).sort((x, y) => x - y);
        if (Number.isInteger(a) && Number.isInteger(b) && !(r[r.length - 1]?.a === a && r[r.length - 1]?.b === b && i - r[r.length - 1].i < 3)) r.push({ i, a, b });
      }
    return r;
  };
  for (const [nome, dx] of vetores) {
    // `xs[i]` com `ys[i]`
    const par = /^(.*)x(s?)$/i.exec(nome);
    const outro = par && nome.replace(/x(s?)$/i, (t) => (t[0] === 'x' ? 'y' : 'Y') + t.slice(1));
    const dy = outro ? vetores.get(outro) : undefined;
    if (dy && naMesma(dx, dy)) {
      const lados = ladosDaConta(nome, outro!);
      deDois(nome, outro!, lados.length ? (p) => {
        const i = quando.get(p) ?? Infinity;
        const xs = [dx, dy].map((d) => p.montao[String(d.id)]?.itens ?? []);
        const em = (k: number): [number, number] => [numero(xs[0][k]), numero(xs[1][k])];
        // o lado da conta de agora, e os que já entraram nela mais fracos: no fim fica a figura
        const feitos = lados.filter((l) => l.i - 3 <= i);
        return feitos.filter((l, n) => feitos.findIndex((o) => o.a === l.a && o.b === l.b) === n).map((l): Traco => ({ k: `lado${l.a}:${l.b}`, pontos: [em(l.a), em(l.b)], apagado: feitos.some((o) => o.a === l.a && o.b === l.b && i <= o.i + 1) ? 0 : 0.35 }));
      } : undefined);
    }
    // `horas[i] * notas[i]` e `horas[i] ** 2`: a conta da reta que passa perto dos pontos
    for (const [b, d] of vetores) {
      if (b === outro || !naMesma(dx, d) || !contas.has(`${nome}[i] ** 2`) && !todas.some((t) => new RegExp(`^${nome}\\[.+\\] \\*\\* 2$`, 'u').test(t) || vezes(t, nome, nome))) continue;
      if (!todas.some((t) => vezes(t, nome, b))) continue;
      const reta = todas.map((t) => new RegExp(`^(${NOME}) \\* ${nome}\\[.+\\] \\+ (${NOME})$`, 'u').exec(t) ?? new RegExp(`^(${NOME}) \\+ (${NOME}) \\* ${nome}\\[.+\\]$`, 'u').exec(t)?.slice().toSpliced(1, 2, ...(new RegExp(`^(${NOME}) \\+ (${NOME}) `, 'u').exec(t) ?? []).slice(1).reverse())).find(Boolean);
      deDois(nome, b, reta ? (p) => {
        const [m, n] = [reta[1], reta[2]].map((x) => numero(variaveisDe(p).find((v) => v.nome === x)?.valor));
        const xs = (p.montao[String(dx.id)]?.itens ?? []).map(numero);
        if (!Number.isFinite(m) || !Number.isFinite(n) || !xs.length) return [];
        return [{ k: 'reta', pontos: [Math.min(...xs), Math.max(...xs)].map((x): [number, number] => [x, m * x + n]), verde: 0.8 }];
      } : undefined);
    }
  }

  // ----- uma lista de casas que anda: `cobra[0].0 + dl` -----
  const anda = [...vetores.keys()].find((n) => [0, 1].every((k) => todas.some((t) => t.startsWith(`${n}[`) && t.includes(`].${k} + `))));
  if (anda) {
    const dePares = (n: string) => {
      let algum = false;
      return passos.every((p) => (p.montao[String(vetores.get(n)!.id)]?.itens ?? []).every((v) => {
        const [a, b] = parDe(v, p);
        algum = true;
        return Number.isInteger(a) && Number.isInteger(b) && a >= 0 && b >= 0 && a < 20 && b < 20;
      })) && algum;
    };
    const listas = [anda, ...[...vetores.keys()].filter((n) => n !== anda && dePares(n))].slice(0, 2);
    const vez = (p: Passo) => variaveisDe(p).flatMap((v) => (ehRef(v.valor) && p.montao[String(v.valor.ref)]?.tipo === 'tupla' ? [{ nome: v.nome, par: parDe(v.valor, p) }] : [])).filter((v) => v.par.every(Number.isInteger));
    if (dePares(anda))
      candidatos.push({
        id: vetores.get(anda)!.id, titulo: listas.join(' e '), paraBaixo: true, casas: true, minimo: 1,
        pontos: (p) => {
          const virar = (q: Ponto): Ponto => ({ ...q, x: q.y, y: q.x });
          const ps = [...lista(anda, p, true).map(virar), ...(listas[1] ? lista(listas[1], p, false, 'b').map(virar) : [])];
          return [...ps, ...vez(p).filter((v) => !ps.some((q) => q.y === v.par[0] && q.x === v.par[1])).slice(0, 1).map((v): Ponto => ({ k: 'vez', x: v.par[1], y: v.par[0], nomes: [v.nome], usado: false, apagado: 1 }))];
        },
      });
  }

  // ----- duas variáveis: `x * x + y * y <= 1` -----
  const roda = todas.map((t) => new RegExp(`^(${NOME}) \\* (${NOME}) \\+ (${NOME}) \\* (${NOME}) <=? ([\\d.]+)$`, 'u').exec(t)).find((m) => m && m[1] === m[2] && m[3] === m[4]);
  if (roda) {
    const [texto, nx, , ny, , limite] = roda;
    const jogados: { i: number; x: number; y: number }[] = [];
    passos.forEach((p, i) => {
      if (!p.contas.some((c) => c.partes.some((x) => x.texto === texto))) return;
      // a conta terminou neste passo, com os valores que o passo de antes já tinha
      const [x, y] = [nx, ny].map((n) => numero(variaveisDe(passos[i - 1] ?? p).find((v) => v.nome === n)?.valor));
      if (Number.isFinite(x) && Number.isFinite(y)) jogados.push({ i, x, y });
    });
    const raio = Math.sqrt(Number(limite));
    const negativo = jogados.some((q) => q.x < 0 || q.y < 0);
    if (jogados.length > 3)
      candidatos.push({
        id: -5, titulo: `${nx} e ${ny} no plano`, paraBaixo: false, minimo: 0,
        cantos: negativo ? [[-raio, -raio], [raio, raio]] : [[0, 0], [raio, raio]],
        pontos: (p) => {
          const i = quando.get(p) ?? Infinity;
          const feitos = jogados.filter((q) => q.i <= i);
          const [x, y] = [nx, ny].map((n) => numero(variaveisDe(p).find((v) => v.nome === n)?.valor));
          const u = feitos[feitos.length - 1];
          const agora = Number.isFinite(x) && Number.isFinite(y) && !(u && u.x === x && u.y === y);
          // no passo da pergunta, o dardo ainda tem o nome, e a cor dele só vem com a resposta
          const testa = !agora && !!u && u.x === x && u.y === y;
          return [...feitos.map((q, k): Ponto => ({ k: `${k}`, x: q.x, y: q.y, nomes: testa && q === u ? [`${nx}, ${ny}`] : [], usado: q.i < i && q.x * q.x + q.y * q.y <= raio * raio, rotulo: '' })), ...(agora ? [{ k: `${feitos.length}`, x, y, nomes: [`${nx}, ${ny}`], usado: false }] : [])];
        },
        tracos: () => [{ k: 'arco', pontos: Array.from({ length: negativo ? 49 : 25 }, (_, k) => (k * Math.PI) / (negativo ? 24 : 48)).map((a): [number, number] => [raio * Math.cos(a), raio * Math.sin(a)]), apagado: 0.2 }],
      });
  }

  // ----- a ordem dos pontos numa lista: um caminho -----
  const ordens = [...vetores].filter(([, d]) => {
    let antes = 0;
    let cresce = true;
    let mais = 0;
    for (const p of passos) {
      const xs = p.montao[String(d.id)]?.itens;
      if (!xs) continue;
      if (xs.length < antes || xs.length > antes + 1 || xs.some((x) => x.tipo !== 'inteiro')) cresce = false;
      antes = xs.length;
      mais = Math.max(mais, xs.length);
    }
    return cresce && mais > 2;
  });
  /** De cada lista, as variáveis que tinham cada valor dela quando ele entrou: `atual`. */
  const geram = new Map(ordens.map(([, d]) => {
    let nomes: string[] | null = null;
    let antes = 0;
    let ultimo = 0;
    passos.forEach((p, i) => {
      const xs = p.montao[String(d.id)]?.itens ?? [];
      if (xs.length === antes) return;
      const novo = xs[xs.length - 1]?.texto;
      [antes, ultimo] = [xs.length, i];
      const daqui = variaveisDe(passos[i - 1] ?? p).filter((v) => !ehRef(v.valor) && v.valor.texto === novo).map((v) => v.nome);
      nomes = nomes ? nomes.filter((n) => daqui.includes(n)) : daqui;
    });
    return [d.id, { nomes: nomes ?? [], ultimo }] as const;
  }));
  const comCaminho = (c: Candidato): Candidato => {
    const usam = ordens.filter(([nome, d]) => vetores.get(nome) === d && !juntos.get(c.id)?.includes(d.id) && passos[0]?.usos && Object.values(vetores.get(c.titulo.split(' ')[0])?.nomes ?? []).some((n) => passos[0].usos![n]?.length));
    if (c.casas || c.id < 0 || !usam.length) return c;
    const antes = c.tracos;
    return {
      ...c,
      tracos: (p) => {
        const ps = c.pontos(p);
        return [...(antes?.(p) ?? []), ...usam.flatMap(([, d]): Traco[] => {
          const ks = (p.montao[String(d.id)]?.itens ?? []).map((x) => Number(x.texto));
          if (ks.length < 2 || ks.some((k) => !ps[k]) || new Set(ks).size < ks.length) return [];
          // quem enche a lista voltou ao primeiro dela, e ela não cresce mais: a figura fecha
          const g = geram.get(d.id)!;
          const fecha = ks.length > 2 && (quando.get(p) ?? 0) > g.ultimo && g.nomes.some((n) => variaveisDe(p).find((v) => v.nome === n)?.valor.texto === String(ks[0]));
          return [{ k: `caminho${d.id}`, pontos: (fecha ? [...ks, ks[0]] : ks).map((k): [number, number] => [ps[k].x, ps[k].y]), verde: 0.8 }];
        })];
      },
    };
  };

  const comPar = paresDaConta(passos, todas, new Map([...dicionarios, ...vetores]));
  const feitos = new Set<number>();
  return candidatos.flatMap((q) => {
    if (feitos.has(q.id)) return [];
    const c = comCaminho(q);
    const lim: Plano['limites'] = [Infinity, -Infinity, Infinity, -Infinity];
    const cabe = (x: number, y: number) => ([lim[0], lim[1], lim[2], lim[3]] = [Math.min(lim[0], x), Math.max(lim[1], x), Math.min(lim[2], y), Math.max(lim[3], y)]);
    for (const [x, y] of c.cantos ?? []) cabe(x, y);
    if (c.casas) cabe(0, 0);
    let mais = 0;
    let antes = '';
    for (const p of passos) {
      const ps = c.pontos(p).filter(finito);
      const chave = ps.map((x) => `${x.x},${x.y}`).join();
      if (chave === antes) continue;
      antes = chave;
      mais = Math.max(mais, ps.length);
      if (mais > MUITOS) return [];
      // num tabuleiro, um passo para fora não aumenta o tabuleiro
      for (const x of ps) if (!c.casas || (x.x >= 0 && x.y >= 0 && x.k !== 'vez')) cabe(x.x, x.y);
      for (const t of c.tracos?.(p) ?? []) for (const [x, y] of t.pontos) cabe(x, y);
    }
    if (mais < (c.minimo ?? POUCOS) || !(lim[1] > lim[0] || lim[3] > lim[2])) return [];
    feitos.add(q.id);
    return [{ ...c, limites: lim, pares: comPar, quando }];
  });
}

/** O lado do plano, e o dele no telefone quando falta lugar: os pontos chegam perto, e os nomes continuam do mesmo tamanho. */
const [LADO, LADO_CURTO] = [420, 330];
const CASA_DO_TABULEIRO = 76;
export function blocosDoPlano(plano: Plano, p: Passo, estreita: boolean): Bloco[] {
  const b = blocoDoPlano(plano, p);
  if (!b) return [];
  const curto = estreita && !plano.casas ? blocoDoPlano(plano, p, LADO_CURTO) : null;
  return [b, ...(curto ? [{ ...curto, id: 'curto', perde: 0.05 }] : []), ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))];
}
export function blocoDoPlano(plano: Plano, p: Passo, lado = LADO): Bloco | null {
  const ps = plano.pontos(p).filter(finito);
  // o lugar é dele do começo ao fim, enquanto o que ele mostra existe
  if (!ps.length && !plano.tracos?.(p).length) return null;
  return plano.casas ? tabuleiro(plano, ps) : noPlano(plano, ps, p, lado);
}

/** Cada par numa casa de um quadriculado, a linha de cima para baixo. */
function tabuleiro(plano: Plano, ps: Ponto[]): Bloco {
  const [cs, ls] = [plano.limites[1] + 1, plano.limites[3] + 1];
  const u = Math.max(46, Math.min(CASA_DO_TABULEIRO, 560 / Math.max(cs, ls)));
  const [W, H] = [cs * u + 90, ls * u + 100];
  return {
    w: W,
    h: H,
    letra: 0.8,
    por(m, cx, cy) {
      const c = `plano:${plano.id}`;
      const em = (x: number, y: number): [number, number] => [cx + 20 + (x - (cs - 1) / 2) * u, cy + 34 + (y - (ls - 1) / 2) * u];
      m.set(`${c}:titulo`, novo({ forma: 'texto', x: cx + 20, y: cy - H / 2 + 12, texto: plano.titulo, tam: 25, peso: 600, apagado: 0.2 }));
      for (let l = 0; l < ls; l++) m.set(`${c}:y${l}`, novo({ forma: 'texto', x: em(-0.5, l)[0] - 18, y: em(0, l)[1], texto: String(l), tam: 20, apagado: 0.6 }));
      for (let k = 0; k < cs; k++) m.set(`${c}:x${k}`, novo({ forma: 'texto', x: em(k, 0)[0], y: em(0, -0.5)[1] - 16, texto: String(k), tam: 20, apagado: 0.6 }));
      for (let l = 0; l < ls; l++) for (let k = 0; k < cs; k++) m.set(`${c}:casa${l}:${k}`, novo({ x: em(k, l)[0], y: em(k, l)[1], w: u - 5, h: u - 5, esp: 6, apagado: 0.62, camada: -1 }));
      for (const q of ps) {
        if (q.x < 0 || q.y < 0 || q.x >= cs || q.y >= ls) continue;
        const [x, y] = em(q.x, q.y);
        if (q.k === 'vez') m.set(`${c}:vez`, novo({ x, y, w: u - 8, h: u - 8, oco: 1, texto: q.nomes[0].length < 5 ? q.nomes[0] : '', tam: 18, camada: 1 }));
        else if (q.quadrado) m.set(`${c}:${q.k}`, novo({ x, y, w: u - 8, h: u - 8, esp: 22, r: 6, usado: 1, texto: q.k, tam: 26, camada: 2 }));
        else m.set(`${c}:${q.k}`, novo({ forma: 'disco', x, y, w: u * 0.5, h: u * 0.5, esp: 12, camada: 1 }));
      }
    },
  };
}

function noPlano(plano: Plano, ps: Ponto[], p: Passo, lado: number): Bloco {
  const [x0, x1, y0, y1] = plano.limites;
  // com medidas muito diferentes nos dois eixos, cada um tem a escala dele
  const [dx, dy] = [x1 - x0 || 1, y1 - y0 || 1];
  const iguais = Math.max(dx, dy) < Math.min(dx, dy) * 4 || x1 === x0 || y1 === y0;
  const [kx, ky] = iguais ? [lado / Math.max(x1 - x0, y1 - y0), lado / Math.max(x1 - x0, y1 - y0)] : [lado / dx, (lado * 0.75) / dy];
  const [w, h] = [Math.max(170, (x1 - x0) * kx), Math.max(170, (y1 - y0) * ky)];
  const [W, H] = [w + 190, h + 170];
  const muitos = ps.length > 14;
  return {
    w: W,
    h: H,
    letra: 0.78,
    por(m: Atores, cx, cy) {
      const [ex, ey] = [cx - w / 2 + 10, cy + 20];
      const em = (q: { x: number; y: number }): [number, number] => [ex + (q.x - x0) * kx + (w - (x1 - x0) * kx) / 2, ey + (plano.paraBaixo ? 1 : -1) * ((q.y - y0) * ky - ((y1 - y0) * ky) / 2)];
      const c = `plano:${plano.id}`;
      m.set(`${c}:titulo`, novo({ forma: 'texto', x: cx, y: cy - H / 2 + 12, texto: plano.titulo, tam: 24, mono: false, apagado: 0.3 }));
      // os dois eixos, com o menor e o maior valor de cada um
      const [esq, dir, cima, baixo] = [ex - 46, ex + w + 40, ey - h / 2 - 46, ey + h / 2 + 40];
      const pe = plano.paraBaixo ? cima : baixo;
      m.set(`${c}:eixos`, novo({ forma: 'aresta', pontos: [[esq, plano.paraBaixo ? baixo : cima], [esq, pe], [dir, pe]], x: esq, y: pe, w: 2, apagado: 0.5, camada: -2 }));
      const marca = (n: string, texto: number, x: number, y: number, anc: Ator['anc'] = 'c') => m.set(`${c}:${n}`, novo({ forma: 'texto', x, y, texto: numeroCurto(String(texto)), tam: 22, apagado: 0.45, anc }));
      const fora = plano.paraBaixo ? -20 : 22;
      marca('x0', x0, em({ x: x0, y: y0 })[0], pe + fora);
      if (x1 > x0) marca('x1', x1, em({ x: x1, y: y0 })[0], pe + fora);
      marca('y0', y0, esq - 10, em({ x: x0, y: y0 })[1], 'd');
      if (y1 > y0) marca('y1', y1, esq - 10, em({ x: x0, y: y1 })[1], 'd');
      for (const t of plano.tracos?.(p) ?? []) {
        const pontos = t.pontos.map(([x, y]) => em({ x, y }));
        if (pontos.length > 1) m.set(`${c}:${t.k}`, novo({ forma: 'aresta', pontos, x: pontos[0][0], y: pontos[0][1], w: 3.2, verde: t.verde ?? 0, apagado: t.apagado ?? 0, camada: -1 }));
      }
      // o caminho entre os pontos que a função de agora tem na mão, quando uma conta tira um do outro
      const daqui = p.quadros[p.quadros.length - 1]?.variaveis.map((v) => v.nome) ?? [];
      const naMao = daqui.flatMap((n) => ps.find((q) => q.nomes.includes(n)) ?? []).filter((q, i, xs) => xs.indexOf(q) === i);
      const i = plano.quando.get(p.molde ?? p) ?? plano.quando.get(p) ?? -99;
      const fazConta = (x: string, y: string) => perto(i, plano.pares.get(`${x}/${y}`) ?? plano.pares.get(`${y}/${x}`) ?? []);
      const alvo = plano.liga?.(p.molde ?? p) ?? null;
      const doAlvo = ps.find((q) => q.k === alvo);
      const ligados = naMao.length > 4 ? [] : [
        ...naMao.flatMap((a, k) => naMao.slice(k + 1).map((b) => [a, b] as const)).filter(([a, b]) => a.nomes.some((x) => b.nomes.some((y) => fazConta(x, y)))),
        ...(doAlvo ? naMao.map((a) => [a, doAlvo] as const) : []),
      ];
      ligados.forEach(([q, r], i) => {
        const [a, b] = [em(q), em(r)];
        // o que está sendo medido vem tracejado, para não parecer mais um trecho do caminho: verde é só o que o programa guardou
        m.set(`${c}:par:${i + 1}`, novo({ forma: 'aresta', pontos: [a, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], b], x: a[0], y: a[1], w: 3, oco: 1, camada: -1 }));
      });
      const meio = [ps.reduce((s, q) => s + em(q)[0], 0) / Math.max(1, ps.length), 0][0];
      for (const q of ps) {
        const [px, py] = em(q);
        const usa = q.nomes.length > 0;
        const largo = q.quadrado && q.numero ? 40 : muitos ? 18 : 28;
        m.set(`${c}:${q.k}`, novo({ forma: q.quadrado ? 'bloco' : 'disco', x: px, y: py, w: largo, h: largo, esp: 10, r: 5, usado: usa ? 1 : q.usado ? 0.7 : 0, camada: q.quadrado ? 1 : 0, ...(q.numero && largo > 18 ? { texto: q.numero, tam: q.quadrado ? 26 : 24 } : {}) }));
        if (muitos && !usa) continue;
        // o nome fica do lado de fora do desenho primeiro, longe das ligações
        const s = px >= meio ? 1 : -1;
        const [e, d]: [Ator['anc'], Ator['anc']] = s > 0 ? ['e', 'd'] : ['d', 'e'];
        const lugares: [number, number, Ator['anc']][] = [[px + s * 24, py - 15, e], [px + s * 24, py + 17, e], [px, py - 34, 'c'], [px, py + 36, 'c'], [px - s * 24, py - 15, d], [px - s * 24, py + 17, d], [px + s * 24, py - 40, e], [px - s * 24, py + 42, d]];
        const coordenadas = `(${numeroCurto(String(plano.paraBaixo ? q.y : q.x))}, ${numeroCurto(String(plano.paraBaixo ? q.x : q.y))})`;
        const dito = usa ? `${q.nomes.slice(0, 2).join(', ')}${q.comRotulo && q.rotulo ? `: ${q.rotulo}` : ''}` : (q.rotulo ?? coordenadas);
        const nome = q.sozinho && dito !== coordenadas ? `${dito} ${coordenadas}` : dito;
        if (nome) m.set(`${c}:${q.k}:${usa ? 'nome' : 'valor'}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], anc: lugares[0][2], texto: nome, tam: usa ? 26 : 22, peso: usa ? 700 : 500, apagado: usa ? 0 : 0.35, camada: usa ? 5 : 1, tapa: 1, lugares }));
      }
    },
  };
}

/** Os objetos que só o plano mostra: soltos, com nome, e da mesma classe dos que já são as linhas de uma tabela. */
export function acharSoNoPlano(passos: Passo[], fichas: Map<number, { membros: Set<number>; classes: Set<string> }>): Set<number> {
  const classes = new Set([...fichas.values()].flatMap((f) => [...f.classes]));
  const nasLinhas = new Set([...fichas.values()].flatMap((f) => [...f.membros]));
  const soltos = new Map<number, string>();
  const vistos = new Set<unknown>();
  if (classes.size)
    for (const p of passos) for (const [id, o] of Object.entries(p.montao)) {
      if (vistos.has(o)) continue;
      vistos.add(o);
      if (o.campos && classes.has(o.classe ?? '') && !nasLinhas.has(Number(id)) && Object.keys(o.campos).length < 4 && rotuloDe(o)) soltos.set(Number(id), o.classe!);
    }
  if (!soltos.size) return new Set();
  const noPlano = new Set(acharPlanos(passos).map((x) => x.classe));
  return new Set([...soltos].flatMap(([id, c]) => (noPlano.has(c) ? [id] : [])));
}
