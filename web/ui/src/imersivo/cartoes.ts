// Os objetos que ninguém desenha: cartões com os campos, ligados por setas.
import { cortar, filhosDe, valorDoObjeto, type Estado } from './acontecimentos';
import { novo, type Ator } from './arranjo';
import { ehRef, variaveisDe, type Passo } from './rastro';
import { emTexto, ehOpcao } from './nome';
import type { Bloco } from './planta';
import { larguraDe, nota, num } from './medidas';
import { daChamada } from './nucleo';

export interface Lugar {
  x: number;
  y: number;
  w: number;
  h: number;
  /** Só um valor e as ligações: um nó. Senão, um cartão com os campos. */
  no: boolean;
}
export interface Objetos {
  onde: Map<number, Lugar>;
  w: number;
  h: number;
  /** Quantos ficaram de fora do desenho. */
  fora: number;
  /** Um embaixo do outro, com os nomes do lado: numa tela em pé. */
  emPe: boolean;
  /** Os campos que levam a outro objeto (`No.prox`): vazios, eles não são um dado. */
  ligam: Set<string>;
  /** Cartões sem o nome da classe e com a letra dos campos menor: muitos iguais numa árvore. */
  curtos: boolean;
  /** Os que um vetor guarda. */
  doVetor: Set<number>;
  /** Cada lista ligada em linhas, na ordem dela. */
  emFilas?: boolean;
}

export const CAMPOS = 6;
/** Os campos com um valor só, contando a opção de uma enumeração. */
export const camposSimples = (p: Passo, id: number) => Object.entries(p.montao[String(id)]?.campos || {}).filter(([, v]) => !ehRef(v) || ehOpcao(p, v.ref));
/** Os objetos que nenhum desenho mostra. A opção de uma enumeração é um valor, escrito onde ele é usado. */
export const soltosDe = (p: Passo): number[] => {
  const c = new Set(p.cobertas || []);
  return Object.keys(p.montao).map(Number).filter((id) => p.montao[String(id)].campos && !c.has(id) && !ehOpcao(p, id));
};
export const ligacoes = (p: Passo, id: number, quem: { has(id: number): boolean }) => Object.entries(p.montao[String(id)]?.campos || {}).filter((x): x is [string, { ref: number }] => ehRef(x[1]) && quem.has(x[1].ref));

/** O que o trecho faz com os objetos: quem aparece, quem ocupa o lugar de quem e em que ordem. */
export interface Elenco {
  /** O passo que diz a forma. */
  ref: Passo;
  /** O último passo de cada objeto. */
  depois: Map<number, Passo>;
  letras: Map<number, number>;
  /** Um objeto por lugar. */
  usados: number[];
  /** Quem entra no mesmo campo depois que o outro saiu de cena fica no lugar dele. */
  lugarDe: Map<number, number>;
  /** Ligações que só existem depois do passo `ref`: `dono` para o lugar. */
  extras: Map<number, number[]>;
  fora: number;
  ligam: Set<string>;
  /** As classes cujos objetos levam a outro da mesma: só eles são nós. Quem guarda a lista é um cartão. */
  deNos: Set<string>;
  /** As listas ligadas, cada uma na ordem das ligações. */
  filas: number[][] | null;
  /** Quase todos são da mesma classe: o nome dela não precisa estar em cada um. */
  umaClasse: boolean;
  /** Os que um vetor guarda, na ordem dele. */
  noVetor: Set<number>;
  passos: Passo[];
}
export const LIMITE = 40;
/** O que um cartão escreve: os campos com um valor, sem a ligação que não leva a lugar nenhum. */
export const camposDoCartao = (p: Passo, id: number, ligam: Set<string>) => camposSimples(p, id).filter(([n, v]) => v.tipo !== 'nulo' || !ligam.has(`${p.montao[String(id)].classe}.${n}`));
export function reunirObjetos(passos: Passo[], soltos: (p: Passo) => number[]): Elenco | null {
  const pesos: [Passo, number][] = [];
  const nasce = new Map<number, number>();
  const morre = new Map<number, number>();
  const depois = new Map<number, Passo>();
  const letras = new Map<number, number>();
  const dono = new Map<number, string>();
  const ligam = new Set<string>();
  const deNos = new Set<string>();
  const vistos = new Set<unknown>();
  passos.forEach((p, i) => {
    const ids = soltos(p);
    if (!ids.length) return;
    const quem = new Set(ids);
    let n = ids.length;
    for (const id of ids) {
      if (!nasce.has(id)) nasce.set(id, i);
      morre.set(id, i);
      depois.set(id, p);
      const ls = ligacoes(p, id, quem);
      n += ls.length * 100;
      const o = p.montao[String(id)];
      if (vistos.has(o)) continue;
      vistos.add(o);
      if (ls.some(([, v]) => p.montao[String(v.ref)]?.classe === o.classe)) deNos.add(o.classe ?? '');
      for (const [campo, v] of ls) if (ligam.add(`${o.classe}.${campo}`) && !dono.has(v.ref) && v.ref !== id) dono.set(v.ref, `${id}.${campo}`);
      letras.set(id, Math.max(letras.get(id) ?? 0, ...camposSimples(p, id).slice(0, CAMPOS).map(([n, v]) => n.length + Math.min(16, emTexto(v, p).length) + 3)));
    }
    if (pesos[pesos.length - 1]?.[1] !== n) pesos.push([p, n]);
  });
  // o passo com mais ligações; em listas, o primeiro com quase todas: duas que vão se juntar ainda são duas
  const mais = Math.max(0, ...pesos.map(([, n]) => n));
  const cheio = pesos.findLast(([, n]) => n >= mais)?.[0];
  if (!cheio) return null;
  const quemSao = new Set(soltos(cheio));
  const soListas = [...quemSao].every((id) => ligacoes(cheio, id, quemSao).length < 2);
  const ref = soListas ? pesos.find(([, n]) => n >= mais * 0.85)![0] : cheio;
  const doRef = new Set(soltos(ref));
  // um vetor que guarda os objetos diz a ordem deles
  const ordem = new Map<number, number>();
  const olhados = new Set<unknown>();
  for (const p of passos)
    for (const o of Object.values(p.montao)) {
      if (!o.itens || olhados.has(o)) continue;
      olhados.add(o);
      for (const x of o.itens) if (ehRef(x) && nasce.has(x.ref) && !ordem.has(x.ref)) ordem.set(x.ref, ordem.size);
    }
  const doVetor = [...nasce.keys()].filter((id) => ordem.has(id)).sort((a, b) => ordem.get(a)! - ordem.get(b)!);
  const ids = [...doVetor, ...[...doRef, ...[...nasce.keys()].filter((id) => !doRef.has(id))].filter((id) => !ordem.has(id))];
  const lugarDe = new Map<number, number>();
  const extras = new Map<number, number[]>();
  const noCampo = new Map<string, { id: number; ate: number }[]>();
  for (const id of [...nasce.keys()]) {
    const k = dono.get(id);
    if (!k) continue;
    const lugares = noCampo.get(k) ?? [];
    noCampo.set(k, lugares);
    const vago = lugares.find((l) => l.ate < nasce.get(id)!);
    if (vago) {
      lugarDe.set(id, vago.id);
      vago.ate = morre.get(id)!;
      if (doRef.has(id) && !doRef.has(vago.id)) {
        // o lugar é de quem está no passo que diz a forma
        for (const [a, b] of lugarDe) if (b === vago.id) lugarDe.set(a, id);
        lugarDe.set(vago.id, id);
        lugarDe.delete(id);
        vago.id = id;
      }
    } else lugares.push({ id, ate: morre.get(id)! });
  }
  for (const [k, lugares] of noCampo) for (const { id } of lugares) if (!doRef.has(id)) extras.set(Number(k.split('.')[0]), [...(extras.get(Number(k.split('.')[0])) ?? []), id]);
  const filas = doVetor.length ? null : acharFilas(passos, soltos, ref, deNos, nasce, morre);
  // numa fila, quem divide o mesmo degrau já está resolvido
  if (filas) {
    const naFila = new Set(filas.flat(2));
    for (const id of [...lugarDe.keys()]) if (naFila.has(id)) lugarDe.delete(id);
    for (const f of filas) for (const [primeiro, ...outros] of f) for (const id of outros) lugarDe.set(id, primeiro);
  }
  for (const [a, b] of lugarDe) letras.set(b, Math.max(letras.get(b) ?? 0, letras.get(a) ?? 0));
  const usados = ids.filter((id) => !lugarDe.has(id));
  const classes = new Map<string, number>();
  for (const id of usados) classes.set(depois.get(id)!.montao[String(id)].classe ?? '', (classes.get(depois.get(id)!.montao[String(id)].classe ?? '') ?? 0) + 1);
  return { filas: filas?.map((f) => f.map(([id]) => id)) ?? null, deNos, umaClasse: classes.size === 1, noVetor: new Set(doVetor), ref, depois, letras, usados: usados.slice(0, LIMITE), lugarDe, extras, fora: Math.max(0, usados.length - LIMITE), ligam, passos };
}

/**
 * As listas ligadas do trecho, cada uma como uma sequência de degraus na ordem
 * das ligações. Um degrau tem mais de um nó quando um só entra depois que o
 * outro saiu de cena (a pilha que tira um e põe outro). Nada quando os nós
 * formam outra coisa, como uma árvore.
 */
export function acharFilas(passos: Passo[], soltos: (p: Passo) => number[], ref: Passo, deNos: Set<string>, nasce: Map<number, number>, morre: Map<number, number>): number[][][] | null {
  if (!deNos.size) return null;
  const segue = new Map<number, Set<number>>();
  const daClasse = new Map<number, boolean>();
  const chega = (de: number, ate: number): boolean => {
    const fila = [de];
    const vistos = new Set(fila);
    for (const x of fila) {
      if (x === ate) return true;
      for (const y of segue.get(x) ?? []) if (!vistos.has(y)) vistos.add(y) && fila.push(y);
    }
    return false;
  };
  const grupo = new Map<number, number>();
  const raiz = (x: number): number => (grupo.get(x) === undefined || grupo.get(x) === x ? x : raiz(grupo.get(x)!));
  const vistos = new Set<unknown>();
  let passouRef = false;
  for (const p of passos) {
    const ids = soltos(p);
    const quem = new Set(ids);
    for (const id of ids) {
      const o = p.montao[String(id)];
      if (vistos.has(o)) continue;
      vistos.add(o);
      daClasse.set(id, deNos.has(o.classe ?? ''));
      const ls = ligacoes(p, id, quem);
      const iguais = ls.filter(([, v]) => p.montao[String(v.ref)].classe === o.classe);
      if (iguais.length > 1 || (iguais.length && ls.length > iguais.length)) return null;
      // quem guarda a lista só leva a nós
      if (!daClasse.get(id) && ls.some(([, v]) => !deNos.has(p.montao[String(v.ref)].classe ?? ''))) return null;
      for (const [, { ref: b }] of iguais) {
        // a ligação que inverte a ordem (virar a lista) só muda a seta
        if (b === id || chega(b, id)) continue;
        (segue.get(id) ?? segue.set(id, new Set()).get(id)!).add(b);
        // depois da forma decidida, duas listas que se juntam continuam em linhas diferentes
        if (!passouRef || grupo.get(id) === undefined || grupo.get(b) === undefined) {
          for (const x of [id, b]) if (grupo.get(x) === undefined) grupo.set(x, x);
          grupo.set(raiz(id), raiz(b));
        }
      }
    }
    passouRef ||= p === ref;
  }
  const nos = [...daClasse].filter(([, sim]) => sim).map(([id]) => id);
  if (nos.length < 3 || nos.length > LIMITE) return null;
  const listas = new Map<number, number[]>();
  for (const id of nos) (listas.get(raiz(id)) ?? listas.set(raiz(id), []).get(raiz(id))!).push(id);
  const sozinhos = [...listas].filter(([, xs]) => xs.length === 1);
  if (sozinhos.length > 2) return null;
  return [...listas.values()].sort((a, b) => Math.min(...a.map((x) => nasce.get(x)!)) - Math.min(...b.map((x) => nasce.get(x)!))).map((xs) => {
    const dentro = new Set(xs);
    const altura = new Map<number, number>();
    // quantos vêm depois, no caminho mais comprido
    const medir = (x: number): number => {
      if (!altura.has(x)) altura.set(x, 0) && altura.set(x, Math.max(0, ...[...(segue.get(x) ?? [])].filter((y) => dentro.has(y)).map((y) => 1 + medir(y))));
      return altura.get(x)!;
    };
    xs.forEach(medir);
    const degraus: number[][] = [];
    for (const x of xs) (degraus[altura.get(x)!] ??= []).push(x);
    const cheios = degraus.filter(Boolean).reverse();
    // dois que existem ao mesmo tempo não dividem um degrau
    return cheios.flatMap((d) => {
      const os = d.sort((a, b) => nasce.get(a)! - nasce.get(b)!);
      return os.some((x, i) => i > 0 && morre.get(os[i - 1])! >= nasce.get(x)!) ? os.map((x) => [x]) : [os];
    });
  });
}

/** Quem guarda as listas em cima, e cada lista em linhas, da esquerda para a direita. */
export function emFilas(filas: number[][], usados: number[], tam: Map<number, Omit<Lugar, 'x' | 'y'>>, maximo: number): Pick<Objetos, 'onde' | 'w' | 'h'> | null {
  const naFila = new Set(filas.flat());
  if (filas.flat().some((id) => !tam.has(id))) return null;
  const onde = new Map<number, Lugar>();
  const NOMES = 76;
  let [y, largura] = [0, 0];
  let x = 0;
  let alto = 0;
  for (const id of usados.filter((id) => !naFila.has(id))) {
    const t = tam.get(id)!;
    if (x && x + t.w > maximo) [x, y, alto] = [0, y + alto + NOMES, 0];
    onde.set(id, { ...t, x: x + t.w / 2, y: y + NOMES + t.h / 2 });
    x += t.w + 90;
    largura = Math.max(largura, x - 90);
    alto = Math.max(alto, t.h);
  }
  if (alto) y += NOMES + alto + 14;
  for (const f of filas) {
    const [w, h] = [Math.max(...f.map((id) => tam.get(id)!.w)), Math.max(...f.map((id) => tam.get(id)!.h))];
    const porLinha = Math.max(2, Math.floor((maximo + 58) / (w + 58)));
    // a última linha não fica com um nó só
    const n = f.length > porLinha ? Math.ceil(f.length / Math.ceil(f.length / porLinha)) : f.length;
    f.forEach((id, k) => {
      const t = tam.get(id)!;
      onde.set(id, { ...t, x: (k % n) * (w + 58) + w / 2, y: y + Math.floor(k / n) * (h + NOMES) + NOMES + h / 2 });
    });
    largura = Math.max(largura, n * (w + 58) - 58);
    y += Math.ceil(f.length / n) * (h + NOMES) + 10;
  }
  const altura = y + 4;
  for (const l of onde.values()) [l.x, l.y] = [l.x - largura / 2, l.y - altura / 2];
  return { onde, w: largura, h: altura };
}

/** Onde cada objeto do trecho fica, do começo ao fim, numa cena com `maximo` de largura: quando uma ligação muda, só a seta se mexe. */
export function arrumarObjetos({ ref: p, depois, letras, usados, lugarDe, extras, fora, ligam, noVetor, deNos, filas, passos }: Elenco, maximo: number, descendo: boolean, curtos: boolean, umPorLinha = false): Objetos {
  const quem = new Set(usados);
  // de quem é apontado, e as classes que guardam objetos de outra classe
  const alvos = new Set<number>();
  const donos = new Set<string>();
  for (const [id, q] of depois) if (quem.has(id)) for (const [, v] of ligacoes(q, id, quem)) alvos.add(v.ref);
  for (const k of ligam) donos.add(k.slice(0, k.lastIndexOf('.')));
  const caixa = (id: number): Omit<Lugar, 'x' | 'y'> => {
    // o objeto já montado: no meio do construtor faltam campos
    const de = depois.get(id)!;
    const s = camposSimples(de, id).filter(([, v]) => v.tipo !== 'nulo');
    // um nó de classe que nunca liga a outro da mesma ainda é nó quando é um valor só com lugar para o próximo
    const mesma = filhosDe(de, id).length > 0 && (deNos.has(de.montao[String(id)].classe ?? '') || alvos.has(id) || !ligacoes(de, id, quem).length && !donos.has(de.montao[String(id)].classe ?? ''));
    if (s.length <= 1 && mesma) return { w: Math.max(84, larguraDe(Math.min(12, valorDoObjeto(de, id).length), 33) + 30), h: 84, no: true };
    if (curtos) {
      const cs = camposDoCartao(de, id, ligam).slice(0, CAMPOS);
      return { w: Math.max(84, ...cs.map(([n, v]) => n.length * 10.8 + Math.max(3, Math.min(16, emTexto(v, de).length)) * 15 + 34)), h: 18 + Math.max(1, cs.length) * 31, no: false };
    }
    const largo = Math.max((de.montao[String(id)].classe || '').length + 2, letras.get(id) ?? 0);
    return { w: Math.max(170, larguraDe(largo, 24) + 40), h: 58 + Math.min(CAMPOS, camposDoCartao(de, id, ligam).length) * 38, no: false };
  };
  const tam = new Map(usados.map((id) => [id, caixa(id)]));
  // o lugar tem o tamanho do maior dos que passam por ele
  for (const [a, b] of lugarDe) {
    const [x, y] = [tam.get(b), caixa(a)];
    if (x) [x.w, x.h, x.no] = [Math.max(x.w, y.w), Math.max(x.h, y.h), x.no && y.no];
  }
  const pronto = filas && emFilas(filas, usados, tam, maximo);
  if (pronto) {
    for (const [a, b] of lugarDe) if (pronto.onde.has(b)) pronto.onde.set(a, pronto.onde.get(b)!);
    return { ...pronto, fora, emPe: false, ligam, curtos, doVetor: noVetor, emFilas: true };
  }
  const saem = new Map(usados.map((id) => [id, [...new Set([...ligacoes(p, id, quem).map(([, v]) => v.ref), ...(extras.get(id) ?? [])].filter((x) => quem.has(x)))]]));
  const entram = new Map<number, number>();
  for (const xs of saem.values()) for (const x of xs) entram.set(x, (entram.get(x) || 0) + 1);
  const onde = new Map<number, Lugar>();
  const raizes = [...usados.filter((id) => !entram.get(id)), ...usados];
  let base = 0;
  let largura = 0;
  /** O último da linha de objetos sem ligação, enquanto ela é a de baixo. */
  let vizinho: number | null = null;
  // numa tela em pé, o que é ligado e não é árvore desce em vez de quebrar a linha
  const emPe = descendo && usados.some((id) => saem.get(id)!.length) && !usados.some((id) => new Set(saem.get(id)).size > 1 && !saem.get(id)!.some((f) => saem.get(f)?.includes(id)));
  const margem = emPe ? 24 + larguraDe(Math.max(0, ...passos.flatMap((q) => variaveisDe(q).filter((v) => ehRef(v.valor) && quem.has(v.valor.ref)).map((v) => v.nome.length))), 25) : 0;
  for (const r of raizes) {
    if (onde.has(r)) continue;
    // cada grupo ligado, da raiz para a frente, em colunas
    const coluna = new Map<number, number>([[r, 0]]);
    const fila = [r];
    for (const id of fila) for (const f of saem.get(id) || []) if (!coluna.has(f) && !onde.has(f)) coluna.set(f, coluna.get(id)! + 1) && fila.push(f);
    const arvore = fila.length > 2 && fila.every((id) => (entram.get(id) || 0) <= 1) && fila.some((id) => (saem.get(id) || []).length > 1);
    if (arvore) {
      const vaoX = curtos ? 18 : 34;
      let folha = 0;
      // cada geração embaixo da ficha mais alta da de cima, com espaço para a seta
      const altos: number[] = [];
      for (const id of fila) altos[coluna.get(id)!] = Math.max(altos[coluna.get(id)!] ?? 0, tam.get(id)!.h);
      const desce = altos.map((_, i) => altos.slice(0, i).reduce((s, h) => s + h + 76, 0));
      const por = (id: number, nivel: number): number => {
        const t = tam.get(id)!;
        const fs = (saem.get(id) || []).filter((f) => coluna.has(f));
        const xs = fs.map((f) => por(f, nivel + 1));
        const x = xs.length ? (xs[0] + xs[xs.length - 1]) / 2 : ((folha += t.w + vaoX), folha - t.w / 2 - vaoX);
        onde.set(id, { ...t, x, y: base + desce[nivel] + t.h / 2 + 62 });
        return x;
      };
      por(r, 0);
      largura = Math.max(largura, folha - vaoX);
      base = Math.max(...fila.map((id) => onde.get(id)!.y + tam.get(id)!.h / 2)) + 50;
      vizinho = null;
      continue;
    }
    const cols: number[][] = [];
    for (const id of fila) (cols[coluna.get(id)!] ||= []).push(id);
    if (emPe) {
      // uma lista desce a tela: a seta vai sempre para o de baixo
      let cy = base + 14;
      for (const col of cols) {
        const alto = Math.max(...col.map((id) => tam.get(id)!.h));
        let x = margem;
        for (const id of col) {
          const t = tam.get(id)!;
          if (x > margem && x + t.w > maximo) [x, cy] = [margem, cy + alto + 58];
          onde.set(id, { ...t, x: x + t.w / 2, y: cy + alto / 2 });
          x += t.w + 46;
        }
        largura = Math.max(largura, x - 46);
        cy += alto + 58;
      }
      base = cy;
      vizinho = null;
      continue;
    }
    let [x, y, alto] = [0, base, 0];
    for (const col of cols) {
      const w = Math.max(...col.map((id) => tam.get(id)!.w));
      const h = col.reduce((s, id) => s + tam.get(id)!.h + 66, 0);
      if (x && x + w > maximo) [x, y, alto] = [0, y + alto + 20, 0];
      let cy = y + 62;
      for (const id of col) {
        const t = tam.get(id)!;
        onde.set(id, { ...t, x: x + w / 2, y: cy + t.h / 2 });
        cy += t.h + 66;
      }
      x += w + 86;
      alto = Math.max(alto, h);
      largura = Math.max(largura, x - 86);
    }
    base = y + alto;
    // grupos de uma coisa só ficam lado a lado
    const o = fila.length === 1 && vizinho !== null && !(umPorLinha && noVetor.has(r)) ? onde.get(vizinho)! : null;
    if (o) {
      const t = tam.get(r)!;
      const nx = o.x + o.w / 2 + 46 + t.w / 2;
      if (nx + t.w / 2 <= maximo) {
        onde.set(r, { ...t, x: nx, y: o.y - o.h / 2 + t.h / 2 });
        largura = Math.max(largura, nx + t.w / 2);
        base = Math.max(y, o.y - o.h / 2 + t.h + 66);
      }
    }
    vizinho = fila.length === 1 && !(umPorLinha && noVetor.has(r)) ? r : null;
  }
  const h = Math.max(...[...onde.values()].map((o) => o.y + o.h / 2)) + 14;
  for (const o of onde.values()) [o.x, o.y] = [o.x - largura / 2, o.y - h / 2];
  for (const [a, b] of lugarDe) if (onde.has(b)) onde.set(a, onde.get(b)!);
  return { onde, w: largura, h, fora, emPe, ligam, curtos, doVetor: noVetor };
}

/** De uma fileira para a outra pelo vão entre elas: desce, anda de lado e entra por cima. Nada quando não há vão. */
export function peloVao(a: Lugar, b: Lugar): [number, number][] | null {
  const s = Math.sign(b.y - a.y);
  const [ya, yb] = [a.y + (s * a.h) / 2, b.y - (s * b.h) / 2];
  if ((yb - ya) * s < 24) return null;
  const meio = (ya + yb) / 2;
  return [[a.x, ya + 5 * s], [a.x, meio], ...[0.2, 0.4, 0.6, 0.8].map((t): [number, number] => [a.x + (b.x - a.x) * t, meio]), [b.x, meio], [b.x, (meio + yb) / 2], [b.x, yb - 9 * s]];
}
/** Quanto de um caminho passa por dentro de outras caixas. */
export function atravessa(pontos: [number, number][], caixas: Lugar[]): number {
  let n = 0;
  for (let k = 1; k < pontos.length; k++)
    for (const t of [0.33, 0.66, 1]) {
      const [x, y] = [pontos[k - 1][0] + (pontos[k][0] - pontos[k - 1][0]) * t, pontos[k - 1][1] + (pontos[k][1] - pontos[k - 1][1]) * t];
      for (const c of caixas) if (Math.abs(x - c.x) < c.w / 2 + 6 && Math.abs(y - c.y) < c.h / 2 + 6) n++;
    }
  return n;
}
/** Uma ligação em nove pontos: assim a ponta anda de um objeto para o outro sem quebrar. */
export function curva(a: Lugar, b: Lugar, curvar: number): [number, number][] {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const d = Math.hypot(dx, dy) || 1;
  const borda = (o: Lugar, sx: number, sy: number) => Math.min(sx ? o.w / 2 / Math.abs(sx) : Infinity, sy ? o.h / 2 / Math.abs(sy) : Infinity);
  const [ux, uy] = [dx / d, dy / d];
  const [i, f] = [borda(a, ux, uy) + 5, d - borda(b, ux, uy) - 9];
  const p: [number, number][] = [];
  for (let k = 0; k <= 8; k++) {
    const t = k / 8;
    const s = i + (f - i) * t;
    const arco = Math.sin(Math.PI * t) * curvar;
    p.push([a.x + ux * s + uy * arco, a.y + uy * s - ux * arco]);
  }
  return p;
}

export function blocoDeObjetos(e: Pick<Estado, 'passo'>, o: Objetos, ultimo: Passo, soltos: (p: Passo) => number[]): Bloco {
  const p = e.passo;
  const H = o.h + (o.fora ? 34 : 0);
  return {
    w: Math.max(200, o.w),
    h: H,
    por(m, x, y) {
      const [x0, y0] = [x, y - (H - o.h) / 2];
      const vivos = new Set(soltos(p).filter((id) => o.onde.has(id)));
      const nomes = new Map<number, string[]>();
      for (const v of variaveisDe(p)) if (ehRef(v.valor) && vivos.has(v.valor.ref)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) || []), v.nome]);
      const andou = new Set(p.objetos?.passadas || []);
      for (const id of vivos) {
        const l = o.onde.get(id)!;
        const [cx, cy] = [x + l.x, y0 + l.y];
        const de = p.montao[String(id)] ? p : ultimo;
        if (l.no) m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, texto: cortar(valorDoObjeto(de, id), 12), tam: 33, usado: andou.has(id) ? 1 : 0, uso: daChamada.get(p) === id ? 0.16 : 0, entra: [0, -70] }));
        else {
          m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, cartao: 1, uso: daChamada.get(p) === id ? 0.6 : 0, entra: [0, -70] }));
          if (!o.curtos) m.set(`classe:${id}`, novo({ forma: 'texto', x: cx - l.w / 2 + 18, y: cy - l.h / 2 + 28, z: -2, anc: 'e', texto: de.montao[String(id)].classe || '', tam: 21, apagado: 0.45, camada: 1 }));
          const campos = camposDoCartao(de, id, o.ligam);
          campos.slice(0, CAMPOS).forEach(([n, v], i) => {
            const [fy, dx] = o.curtos ? [cy - l.h / 2 + 24 + i * 31, 10] : [cy - l.h / 2 + 66 + i * 38, 18];
            m.set(`campo:${id}:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 + dx, y: fy, z: -2, anc: 'e', texto: n, tam: o.curtos ? 18 : 22, apagado: 0.35, camada: 1 }));
            m.set(`valor:${id}:${n}`, novo({ forma: 'texto', x: cx + l.w / 2 - dx, y: fy, z: -2, anc: 'd', texto: cortar(emTexto(v, de), 16), tam: 24, peso: 600, camada: 1 }));
          });
          if (campos.length > CAMPOS) nota(m, `mais:${id}`, `mais ${campos.length - CAMPOS} campos`, cx, cy + l.h / 2 + 16);
        }
        // quem aponta para ele, um nome em cima do outro
        const quemAponta = nomes.get(id) || [];
        if (o.emPe) quemAponta.forEach((n, i) => m.set(`nome:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 - 14, y: cy + (i - (quemAponta.length - 1) / 2) * 29, anc: 'd', texto: n, tam: 25, peso: 700, camada: 5.1 })));
        else
          quemAponta.forEach((n) => {
            const [topo, lado] = [cy - l.h / 2 - 24, l.w / 2 + 16];
            const lugares: Ator['lugares'] = [[cx, topo, 'c'], [cx, topo - 30, 'c'], ...(o.emFilas ? [[cx - lado, cy, 'd']] as NonNullable<Ator['lugares']> : []), [cx + lado, cy, 'e'], [cx - lado, cy, 'd'], [cx, cy + l.h / 2 + 30, 'c'], [cx + lado, cy + 29, 'e'], [cx - lado, cy + 29, 'd'], [cx, topo - 58, 'c']];
            m.set(`nome:${n}`, novo({ forma: 'texto', x: cx, y: topo, texto: n, tam: 25, peso: 700, camada: 5, tapa: 1, lugares }));
          });
        const la = { ...l, x: cx, y: cy };
        for (const [campo, v] of ligacoes(p, id, vivos)) {
          const b = o.onde.get(v.ref)!;
          const lb = { ...b, x: x + b.x, y: y0 + b.y };
          const volta = ligacoes(p, v.ref, vivos).some(([, z]) => z.ref === id);
          const longe = Math.abs(l.y - b.y) < 4 && Math.abs(l.x - b.x) > (l.w + b.w) / 2 + 100 || (o.emPe && Math.abs(l.x - b.x) < 4 && Math.abs(l.y - b.y) > (l.h + b.h) / 2 + 100);
          // pelo lado livre: a primeira curva que não passa por dentro de outra caixa
          const daLista = o.emFilas && p.montao[String(id)]?.classe === p.montao[String(v.ref)]?.classe && Math.abs(l.y - b.y) > 10;
          const outras = [...vivos].filter((x) => x !== id && x !== v.ref).map((x) => ({ ...o.onde.get(x)!, x: x0 + o.onde.get(x)!.x, y: y0 + o.onde.get(x)!.y }));
          let [pontos, pior] = [v.ref === id ? curva(la, { ...la, x: la.x + 1 }, 60) : curva(la, lb, longe ? 74 : volta ? 15 : 0), 0];
          // de uma linha da lista para a outra, pelo vão entre elas
          const vao = daLista ? peloVao(la, lb) : null;
          if (vao && !atravessa(vao, outras)) pontos = vao;
          else if (v.ref !== id && outras.length && (pior = atravessa(pontos, outras)))
            for (const c of [40, -40, 'vao', 90, -90, 150, -150, 220, -220, 300, -300]) {
              const outra = typeof c === 'number' ? curva(la, lb, c) : peloVao(la, lb);
              if (!outra) continue;
              const n = atravessa(outra, outras);
              if (n < pior) [pontos, pior] = [outra, n];
              if (!pior) break;
            }
          m.set(`liga:${id}:${campo}`, novo({ forma: 'aresta', pontos, x: cx, y: cy, w: 3.4, seta: 1, apagado: andou.has(id) && andou.has(v.ref) ? 0 : 0.28, verde: andou.has(id) && andou.has(v.ref) ? 1 : 0, camada: -1 }));
          // numa árvore de cartões curtos, o lado já diz de que campo é a ligação
          if (!l.no && !o.curtos) {
            const lugares = [4, 3, 5, 2, 6].flatMap((k): NonNullable<Ator['lugares']> => {
              const [px, py] = pontos[k];
              return [[px, py - 16, 'c'], [px + 12, py, 'e'], [px - 12, py, 'd'], [px, py + 16, 'c']];
            });
            for (const longe of [58, 100, 150]) lugares.push([pontos[4][0] + longe, pontos[4][1], 'e'], [pontos[4][0] - longe, pontos[4][1], 'd']);
            m.set(`rotulo:${id}:${campo}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], texto: campo, tam: 18, apagado: 0.45, camada: 1, lugares }));
          }
        }
      }
      if (o.fora) nota(m, 'objetosFora', `mais ${num(o.fora)} objetos que não cabem aqui`, x, y + H / 2 - 12);
    },
  };
}
