// Os objetos que ninguém desenha: cartões com os campos, ligados por setas.
import { cortar, filhosDe, valorDoObjeto, type Estado } from './acontecimentos';
import { novo, type Ator } from './arranjo';
import { aoLongo, cantosMacios, cruzam, pelosVaos, noMesmoTraco } from './desvio';
import { ehRef, variaveisDe, type Passo, type Valor } from './rastro';
import { ehConstrutor } from './prontas';
import { emTexto, ehOpcao, nomeDeObjeto } from './nome';
import type { Bloco } from './planta';
import { larguraDe, nota, num } from './medidas';
import { colecaoDe, itensDe, medidaDoGuardado, nomesNoGuardado, porGuardado, type Guardado, type Guardados } from './guardados';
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
  nasLinhas: NasLinhas;
  /** Os nomes de quem aponta ficam primeiro em cima ou embaixo do cartão. */
  nomesEmPe?: boolean;
  /** Cartões sem o nome da classe e com a letra dos campos menor: muitos iguais numa árvore. */
  curtos: boolean;
  /** Só o que diz quem cada um é e o que muda: muitos cartões numa tela estreita. */
  enxuto?: boolean;
  /** Os que um vetor guarda. */
  doVetor: Set<number>;
  /** Cada lista ligada em linhas, na ordem dela. */
  emFilas?: boolean;
  /** Os nós de uma lista que dá a volta, em anel: cada seta vai para o vizinho. */
  noAnel?: Set<number>;
  /** As coleções que ficam dentro do cartão do dono, por dono, e a largura que elas podem ter. */
  guardados: Map<number, Guardado[]>;
  largo: number;
}

export const CAMPOS = 6;
/** Os campos com um valor só, contando a opção de uma enumeração. */
export const camposSimples = (p: Passo, id: number) => Object.entries(p.montao[String(id)]?.campos || {}).filter(([, v]) => !ehRef(v) || ehOpcao(p, v.ref));
/** Os objetos que nenhum desenho mostra. A opção de uma enumeração é um valor, escrito onde ele é usado. */
export const soltosDe = (p: Passo): number[] => {
  const c = new Set(p.cobertas || []);
  // o gerador que está rodando não guarda nada: as variáveis dele estão na tela
  return Object.keys(p.montao).map(Number).filter((id) => p.montao[String(id)].campos && !c.has(id) && !ehOpcao(p, id) && p.montao[String(id)].classe !== 'Gerador');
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
  nasLinhas: NasLinhas;
  /** As classes cujos objetos levam a outro da mesma: só eles são nós. Quem guarda a lista é um cartão. */
  deNos: Set<string>;
  /** As listas ligadas, cada uma na ordem das ligações. */
  filas: number[][] | null;
  /** Quase todos são da mesma classe: o nome dela não precisa estar em cada um. */
  umaClasse: boolean;
  /** Os que um vetor guarda, na ordem dele. */
  noVetor: Set<number>;
  passos: Passo[];
  /** O mais alto que os campos de cada um ficam. */
  altos: Map<number, number>;
  guardados: Map<number, Guardado[]>;
  /** As classes em que algum objeto tem mais de um valor: todos eles são cartões. */
  comCampos: Set<string>;
  /** Os lugares que quase nunca têm alguém, como o de um erro. */
  raros: Set<number>;
}
export const LIMITE = 40;
/** Mais setas do que isto numa cena só se cruzam sem dizer de quem é cada uma. */
const MUITAS_SETAS = 6;
/** O construtor deste objeto ainda está rodando? */
const emObra = (p: Passo, id: number) => p.quadros.some((q) => ehConstrutor(q.funcao) && q.variaveis.some((v) => v.nome === 'isto' && v.valor.ref === id));
/** Os objetos que aparecem como linhas de uma tabela em cada passo. */
export type NasLinhas = ((p: Passo) => Set<number>) & { parados?: Set<string> };
/** O campo leva a um objeto que já está numa tabela: em vez da seta, o cartão diz o nome dele. */
const peloNome = (p: Passo, id: number, v: Valor, linhas: NasLinhas) => ehRef(v) && (linhas(p).has(v.ref) || !!p.donos?.has(id)) && p.montao[String(v.ref)]?.classe !== p.montao[String(id)].classe && nomeDeObjeto(p, v.ref).startsWith('"');
/** O que um cartão escreve: os campos com um valor, sem a ligação de um nó que não leva a lugar nenhum nem o que o erro guarda para si. */
export const camposDoCartao = (p: Passo, id: number, ligam: Set<string>, linhas: NasLinhas) => {
  // no meio do construtor, um campo nulo é só um que ainda não foi preenchido
  const classe = p.montao[String(id)]?.classe;
  const todos = Object.entries(p.montao[String(id)]?.campos ?? {}).filter(([n, v]) => (!ehRef(v) || ehOpcao(p, v.ref) || peloNome(p, id, v, linhas)) && !linhas.parados?.has(`${classe}.${n}`));
  const cs = emObra(p, id) ? todos.filter(([, v]) => v.tipo !== 'nulo') : todos;
  const nomes = Object.keys(p.montao[String(id)]?.campos ?? {});
  const erro = nomes.includes('mensagem') && nomes.includes('pilha');
  return cs.filter(([n, v]) => (v.tipo !== 'nulo' || (!ligam.has(`${p.montao[String(id)].classe}.${n}`) && !(erro && n === 'causa'))) && !(erro && n === 'pilha'));
};

/** Um valor mais comprido do que isto continua embaixo do nome do campo, em linhas. */
const NA_LINHA = 18;
const POR_LINHA = 28;
const LINHAS = 4;
const [ALTO_DO_CAMPO, ALTO_DA_LINHA] = [38, 29];
/** O valor em linhas, cortado entre palavras quando dá. De um texto enorme fica o fim: é ali que ele cresce. */
function linhasDoValor(t: string): string[] {
  if (t.length <= NA_LINHA) return [t];
  const linhas: string[] = [];
  let resto = t.replace(/\n/g, ' ');
  while (resto.length > POR_LINHA) {
    const quebra = resto.lastIndexOf(' ', POR_LINHA);
    const k = quebra > POR_LINHA * 0.45 ? quebra + 1 : POR_LINHA;
    linhas.push(resto.slice(0, k).trimEnd());
    resto = resto.slice(k);
  }
  linhas.push(resto);
  return linhas.length <= LINHAS ? linhas : [`…${linhas[linhas.length - LINHAS].slice(1)}`, ...linhas.slice(1 - LINHAS)];
}
/** Cada campo do cartão, com o alto dele a partir do primeiro. */
function linhasDoCartao(p: Passo, id: number, ligam: Set<string>, linhasDe: NasLinhas): { campos: { nome: string; linhas: string[]; y: number }[]; h: number; mais: number } {
  const cs = camposDoCartao(p, id, ligam, linhasDe);
  let h = 0;
  const campos = cs.slice(0, CAMPOS).map(([nome, v]) => {
    const linhas = linhasDoValor(emTexto(v, p));
    const y = h;
    h += ALTO_DO_CAMPO + (linhas.length > 1 || linhas[0].length > NA_LINHA ? linhas.length * ALTO_DA_LINHA : 0);
    return { nome, linhas, y };
  });
  return { campos, h, mais: cs.length - campos.length };
}
/**
 * Os campos (`Livro.codigo`) que o programa nunca muda depois de criar o objeto. O primeiro texto diz
 * quem ele é, e por isso não conta; e nenhum cartão fica sem campo nenhum.
 */
export function camposParados(passos: Passo[], soltos: (p: Passo) => number[]): Set<string> {
  const eram = new Map<string, string>();
  const [todos, mudam, titulo] = [new Map<string, Set<string>>(), new Set<string>(), new Map<string, string>()];
  const vistos = new Map<number, unknown[]>();
  for (const p of passos)
    for (const id of soltos(p)) {
      const o = p.montao[String(id)];
      if (!o?.campos || !o.classe || emObra(p, id)) continue;
      const dentro = Object.values(o.campos).map((v) => (ehRef(v) ? p.montao[String(v.ref)] : undefined));
      const antes = vistos.get(id);
      if (antes && antes[0] === o && dentro.every((x, k) => antes[k + 1] === x)) continue;
      vistos.set(id, [o, ...dentro]);
      const deles = todos.get(o.classe) ?? todos.set(o.classe, new Set()).get(o.classe)!;
      for (const [n, v] of Object.entries(o.campos)) {
        const c = ehRef(v) ? p.montao[String(v.ref)] : undefined;
        // o que leva a outro objeto é uma seta, e a coleção de objetos, várias
        if (c && (c.campos ? !ehOpcao(p, v.ref!) : !c.itens?.length && !c.entradas || [...(c.itens ?? []), ...(c.entradas ?? []).flat()].some(ehRef))) { mudam.add(`${o.classe}.${n}`); continue; }
        const vale = c?.itens ? c.itens.map((x) => x.texto).join() : c?.entradas ? c.entradas.map(([a, b]) => `${a.texto}:${b.texto}`).join() : c ? (c.classe ?? '') : (v.texto ?? '');
        if (v.tipo === 'texto' && !titulo.has(o.classe)) titulo.set(o.classe, n);
        const k = `${id}.${n}`;
        if (eram.has(k) && eram.get(k) !== vale) mudam.add(`${o.classe}.${n}`);
        eram.set(k, vale);
        deles.add(n);
      }
    }
  return new Set([...todos].flatMap(([classe, ns]) => {
    const saem = [...ns].filter((n) => !mudam.has(`${classe}.${n}`) && titulo.get(classe) !== n);
    return saem.length === ns.size ? [] : saem.map((n) => `${classe}.${n}`);
  }));
}
export function reunirObjetos(passos: Passo[], soltos: (p: Passo) => number[], gs: Guardados, nasLinhas: NasLinhas): Elenco | null {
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
      letras.set(id, Math.max(letras.get(id) ?? 0, ...camposDoCartao(p, id, new Set(), nasLinhas).slice(0, CAMPOS).map(([n, v]) => {
        const t = emTexto(v, p).length;
        return t > NA_LINHA ? Math.max(n.length, Math.min(POR_LINHA, t) + 1) : n.length + t + 3;
      })));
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
  // o objeto novo que entra na posição de outro fica embaixo da mesma casa: no lugar do velho, ou ao lado enquanto ele ainda está à vista
  const raiz = new Map<number, number>();
  const antes = new Map<string, Valor[]>();
  for (const p of passos)
    for (const [v, o] of Object.entries(p.montao)) {
      const [xs, ys] = [antes.get(v), o.itens];
      if (!ys || xs === ys) continue;
      antes.set(v, ys);
      if (xs?.length !== ys.length) continue;
      const k = ys.findIndex((y, i) => y.ref !== xs[i].ref);
      const [a, b] = [xs[k]?.ref, ys[k]?.ref];
      if (a === undefined || b === undefined || a === b || !ordem.has(a) || !ordem.has(b) || xs.some((x) => x.ref === b) || ys.some((y) => y.ref === a) || raiz.has(b) || morre.get(a)! > nasce.get(b)! + 12 || nasce.get(b)! < nasce.get(a)!) continue;
      raiz.set(b, raiz.get(a) ?? a);
    }
  const doVetor = [...nasce.keys()].filter((id) => ordem.has(id)).sort((a, b) => ordem.get(a)! - ordem.get(b)!);
  const ids = [...doVetor, ...[...doRef, ...[...nasce.keys()].filter((id) => !doRef.has(id))].filter((id) => !ordem.has(id))];
  const lugarDe = new Map<number, number>();
  /** Quem saiu até este passo já não está à vista quando o objeto nasce: o que uma chamada devolve ainda encontra o velho, até a linha guardar o novo. */
  const jaSaiu = (ate: number, id: number) => {
    const i = nasce.get(id)!;
    return ate < i - (i && passos[i].quadros.length < passos[i - 1].quadros.length ? 1 : 0);
  };
  const extras = new Map<number, number[]>();
  const noCampo = new Map<string, { id: number; ate: number }[]>();
  for (const id of [...nasce.keys()]) {
    const k = dono.get(id);
    if (!k) continue;
    const lugares = noCampo.get(k) ?? [];
    noCampo.set(k, lugares);
    const vago = lugares.find((l) => jaSaiu(l.ate, id));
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
  // quem não é de ninguém e nasce depois que outro igual sumiu fica no lugar dele
  const vagas = new Map<string, { id: number; ate: number }[]>();
  for (const id of nasce.keys()) {
    if (dono.has(id) || ordem.has(id) || lugarDe.has(id)) continue;
    const classe = depois.get(id)!.montao[String(id)].classe ?? '';
    if (deNos.has(classe)) continue;
    const vs = vagas.get(classe) ?? vagas.set(classe, []).get(classe)!;
    const vaga = vs.find((l) => jaSaiu(l.ate, id));
    if (!vaga) vs.push({ id, ate: morre.get(id)! });
    else {
      lugarDe.set(id, vaga.id);
      vaga.ate = morre.get(id)!;
    }
  }
  const daCasa = new Map<number, { id: number; ate: number }[]>();
  for (const id of nasce.keys()) {
    const r = raiz.get(id);
    if (r === undefined || lugarDe.has(id)) continue;
    const vs = daCasa.get(r) ?? daCasa.set(r, [{ id: r, ate: morre.get(r)! }]).get(r)!;
    const vaga = vs.find((l) => jaSaiu(l.ate, id));
    if (vaga) {
      lugarDe.set(id, vaga.id);
      vaga.ate = morre.get(id)!;
    } else vs.push({ id, ate: morre.get(id)! });
  }
  if (daCasa.size) {
    const segundos = new Set([...daCasa.values()].flatMap((vs) => vs.slice(1).map((l) => l.id)));
    ids.splice(0, ids.length, ...ids.flatMap((id) => (segundos.has(id) ? [] : [id, ...(daCasa.get(id)?.slice(1).map((l) => l.id) ?? [])])));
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
  const lugares = ids.filter((id) => !lugarDe.has(id));
  const presenca = new Map<number, number>();
  for (const p of passos) for (const l of new Set(soltos(p).map((id) => lugarDe.get(id) ?? id))) presenca.set(l, (presenca.get(l) ?? 0) + 1);
  const raros = new Set(passos.length < 20 ? [] : lugares.filter((id) => presenca.get(id)! < passos.length * 0.12 && !dono.has(id) && !ordem.has(id)));
  // eles ficam por último: enquanto não aparecem, o lugar deles é das outras coisas
  const usados = [...lugares.filter((id) => !raros.has(id)), ...lugares.filter((id) => raros.has(id))];
  // só a ligação que falta num nó não se escreve; a de um objeto comum aparece como `nulo`
  const semValor = new Set([...ligam].filter((k) => deNos.has(k.slice(0, k.lastIndexOf('.')))));
  const altos = new Map<number, number>();
  const comCampos = new Set<string>();
  const medidos = new Set<unknown>();
  for (const p of passos)
    for (const id of soltos(p)) {
      if (medidos.has(p.montao[String(id)])) continue;
      medidos.add(p.montao[String(id)]);
      const lugar = lugarDe.get(id) ?? id;
      if (camposSimples(p, id).filter(([, v]) => v.tipo !== 'nulo').length > 1) comCampos.add(p.montao[String(id)].classe ?? '');
      altos.set(lugar, Math.max(altos.get(lugar) ?? 0, linhasDoCartao(p, id, semValor, nasLinhas).h));
    }
  const guardados = new Map<number, Guardado[]>();
  for (const g of new Set(gs.values())) guardados.set(g.dono, [...(guardados.get(g.dono) ?? []), g]);
  const classes = new Map<string, number>();
  for (const id of usados) classes.set(depois.get(id)!.montao[String(id)].classe ?? '', (classes.get(depois.get(id)!.montao[String(id)].classe ?? '') ?? 0) + 1);
  return { filas: filas?.map((f) => f.map(([id]) => id)) ?? null, deNos, umaClasse: classes.size === 1, noVetor: new Set(doVetor), ref, depois, letras, usados: usados.slice(0, LIMITE), lugarDe, extras, fora: Math.max(0, usados.length - LIMITE), ligam: semValor, nasLinhas, passos, altos, guardados, comCampos, raros };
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

/** Os nós da lista na ordem da volta, quando em algum passo o último leva de novo ao primeiro. */
function naVolta(f: number[], passos: Passo[]): boolean {
  const quem = new Set(f);
  const salto = Math.max(1, Math.floor(passos.length / 60));
  for (let i = passos.length - 1; i >= 0; i -= salto) {
    const p = passos[i];
    const de = f.find((id) => p.montao[String(id)]);
    if (de === undefined) continue;
    const vistos: number[] = [];
    for (let x: number | undefined = de; x !== undefined && !vistos.includes(x); ) {
      vistos.push(x);
      x = ligacoes(p, x, quem)[0]?.[1].ref;
      if (x === de && vistos.length > 2) return true;
    }
  }
  return false;
}
/** Quem guarda as listas em cima, e cada lista em linhas, da esquerda para a direita. */
export function emFilas(filas: number[][], usados: number[], tam: Map<number, Omit<Lugar, 'x' | 'y'>>, maximo: number, passos: Passo[] = []): Pick<Objetos, 'onde' | 'w' | 'h' | 'noAnel'> | null {
  const naFila = new Set(filas.flat());
  const noAnel = new Set<number>();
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
    const emCima = Math.ceil(f.length / 2);
    if (f.length > 2 && emCima <= porLinha && naVolta(f, passos)) {
      // uma volta: a fileira de cima vai para a direita e a de baixo volta para a esquerda
      const VAO = w > 200 ? 74 : 58;
      const L = emCima * (w + VAO) - VAO;
      const embaixo = (f.length - emCima) * (w + VAO) - VAO;
      f.forEach((id, k) => {
        const t = tam.get(id)!;
        const desce = k >= emCima;
        onde.set(id, { ...t, x: desce ? (L + embaixo) / 2 - (k - emCima) * (w + VAO) - w / 2 : k * (w + VAO) + w / 2, y: y + (desce ? h + NOMES + 14 : 0) + NOMES + h / 2 });
        noAnel.add(id);
      });
      largura = Math.max(largura, L);
      y += 2 * (h + NOMES) + 24;
      continue;
    }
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
  return { onde, w: largura, h: altura, ...(noAnel.size ? { noAnel } : {}) };
}

/** Onde cada objeto do trecho fica, do começo ao fim, numa cena com `maximo` de largura: quando uma ligação muda, só a seta se mexe. */
export function arrumarObjetos({ ref: p, depois, letras, usados, lugarDe, extras, fora, ligam, nasLinhas, noVetor, deNos, filas, passos, altos, guardados, comCampos }: Elenco, maximo: number, descendo: boolean, curtos: boolean, umPorLinha = false): Objetos {
  const quem = new Set(usados);
  const largoDoGuardado = Math.max(420, Math.min(680, maximo - 60));
  // de quem é apontado, e as classes que guardam objetos de outra classe
  const alvos = new Set<number>();
  const donos = new Set<string>();
  for (const [id, q] of depois) if (quem.has(id)) for (const [, v] of ligacoes(q, id, quem)) {
    alvos.add(v.ref);
    donos.add(q.montao[String(id)].classe ?? '');
  }
  const caixa = (id: number): Omit<Lugar, 'x' | 'y'> => {
    // o objeto já montado: no meio do construtor faltam campos
    const de = depois.get(id)!;
    const s = camposSimples(de, id).filter(([, v]) => v.tipo !== 'nulo');
    // um nó de classe que nunca liga a outro da mesma ainda é nó quando é um valor só com lugar para o próximo
    const mesma = filhosDe(de, id).length > 0 && (deNos.has(de.montao[String(id)].classe ?? '') || alvos.has(id) || !ligacoes(de, id, quem).length && !donos.has(de.montao[String(id)].classe ?? ''));
    const dele = guardados.get(id) ?? [];
    if (s.length <= 1 && mesma && !dele.length && !comCampos.has(de.montao[String(id)].classe ?? '') && (deNos.has(de.montao[String(id)].classe ?? '') || Object.keys(de.montao[String(id)].campos ?? {}).length > 1)) return { w: Math.max(84, larguraDe(Math.min(12, valorDoObjeto(de, id).length), 33) + 30), h: 84, no: true };
    if (curtos) {
      const cs = camposDoCartao(de, id, ligam, nasLinhas).slice(0, CAMPOS);
      return { w: Math.max(84, ...cs.map(([n, v]) => n.length * 10.8 + Math.max(3, Math.min(16, emTexto(v, de).length)) * 15 + 34)), h: 18 + Math.max(1, cs.length) * 31, no: false };
    }
    const largo = Math.max((de.montao[String(id)].classe || '').length + 2, letras.get(id) ?? 0);
    const cs = dele.map((g) => medidaDoGuardado(g, largoDoGuardado));
    return { w: Math.max(170, larguraDe(largo, 24) + 40, ...cs.map((c) => c.w + 36)), h: 58 + (altos.get(lugarDe.get(id) ?? id) ?? 0) + cs.reduce((a, c) => a + c.h + 4, 0), no: false };
  };
  const tam = new Map(usados.map((id) => [id, caixa(id)]));
  // o lugar tem o tamanho do maior dos que passam por ele
  for (const [a, b] of lugarDe) {
    const [x, y] = [tam.get(b), caixa(a)];
    if (x) [x.w, x.h, x.no] = [Math.max(x.w, y.w), Math.max(x.h, y.h), x.no && y.no];
  }
  const pronto = filas && emFilas(filas, usados, tam, maximo, passos);
  if (pronto) {
    for (const [a, b] of lugarDe) if (pronto.onde.has(b)) pronto.onde.set(a, pronto.onde.get(b)!);
    return { ...pronto, fora, emPe: false, ligam, nasLinhas, curtos, doVetor: noVetor, emFilas: true, guardados, largo: largoDoGuardado };
  }
  const saem = new Map(usados.map((id) => [id, [...new Set([...ligacoes(p, id, quem).map(([, v]) => v.ref), ...(extras.get(id) ?? []), ...(guardados.get(id) ?? []).flatMap((g) => [...g.itens]).map((x) => lugarDe.get(x) ?? x)].filter((x) => x !== id && quem.has(x)))]]));
  const entram = new Map<number, number>();
  for (const xs of saem.values()) for (const x of xs) entram.set(x, (entram.get(x) || 0) + 1);
  const onde = new Map<number, Lugar>();
  const raizes = [...usados.filter((id) => !entram.get(id)), ...usados];
  let base = 0;
  let largura = 0;
  /** A linha de grupos que está sendo preenchida: onde entra o próximo, o alto dela e até onde ela desce. */
  let linha: { x: number; y: number; ate: number } | null = null;
  /** O grupo que acabou de ser posto embaixo de tudo sobe para a linha de cima quando cabe nela. */
  const encostar = (ids: number[], topo: number, sozinho: boolean) => {
    const ls = ids.map((id) => onde.get(id)!);
    const [esq, dir] = [Math.min(...ls.map((l) => l.x - l.w / 2)), Math.max(...ls.map((l) => l.x + l.w / 2))];
    const fundo = Math.max(...ls.map((l) => l.y + l.h / 2)) + (ids.length > 1 ? 50 : 66);
    const cabe = linha && !sozinho && linha.x + dir - esq <= maximo;
    const [dx, dy] = cabe ? [linha!.x - esq, linha!.y - topo] : [-esq, 0];
    for (const l of ls) [l.x, l.y] = [l.x + dx, l.y + dy];
    linha = sozinho ? null : { x: (cabe ? linha!.x : 0) + dir - esq + 46, y: cabe ? linha!.y : topo, ate: cabe ? Math.max(linha!.ate, fundo + dy) : fundo };
    largura = Math.max(largura, dir + dx);
    base = linha?.ate ?? fundo;
  };
  // numa tela em pé, o que é ligado e não é árvore desce em vez de quebrar a linha
  const emPe = descendo && !guardados.size && usados.some((id) => saem.get(id)!.length) && !usados.some((id) => new Set(saem.get(id)).size > 1 && !saem.get(id)!.some((f) => saem.get(f)?.includes(id)));
  const margem = emPe ? 24 + larguraDe(Math.max(0, ...passos.flatMap((q) => variaveisDe(q).filter((v) => ehRef(v.valor) && quem.has(v.valor.ref)).map((v) => v.nome.length))), 25) : 0;
  for (const r of raizes) {
    if (onde.has(r)) continue;
    // cada grupo ligado, da raiz para a frente, em colunas
    const coluna = new Map<number, number>([[r, 0]]);
    const fila = [r];
    for (const id of fila) for (const f of saem.get(id) || []) if (!coluna.has(f) && !onde.has(f)) coluna.set(f, coluna.get(id)! + 1) && fila.push(f);
    const arvore = fila.length > 2 && fila.every((id) => (entram.get(id) || 0) <= 1) && fila.some((id) => (saem.get(id) || []).length > 1)
      // os itens de uma coleção que não cabem lado a lado descem em coluna
      && (!fila.some((id) => guardados.has(id)) || fila.filter((id) => !(saem.get(id) || []).some((f) => coluna.has(f))).reduce((n, id) => n + tam.get(id)!.w + 34, 0) <= maximo * 1.15);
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
      encostar(fila, base, false);
      continue;
    }
    const cols: number[][] = [];
    for (const id of fila) (cols[coluna.get(id)!] ||= []).push(id);
    if (descendo && guardados.size && cols.length > 1) {
      // quem guarda em cima, e os objetos guardados embaixo, lado a lado
      const linhas = cols.flatMap((col) => {
        const ls: number[][] = [[]];
        let w = 0;
        for (const id of col) {
          if (w && w + tam.get(id)!.w > maximo) [w] = [0, ls.push([])];
          ls[ls.length - 1].push(id);
          w += tam.get(id)!.w + 50;
        }
        return ls;
      });
      let cy = base + 62;
      for (const l of linhas) {
        let x = -l.reduce((s, id) => s + tam.get(id)!.w + 50, -50) / 2;
        for (const id of l) {
          const t = tam.get(id)!;
          onde.set(id, { ...t, x: x + t.w / 2, y: cy + t.h / 2 });
          x += t.w + 50;
        }
        cy += Math.max(...l.map((id) => tam.get(id)!.h)) + 84;
      }
      encostar(fila, base, false);
      continue;
    }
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
      linha = null;
      continue;
    }
    let [x, y, alto] = [0, base, 0];
    // uma coluna bem mais alta do que a tela continua ao lado, os de cada classe juntos
    const altoDe = (col: number[]) => col.reduce((s, id) => s + tam.get(id)!.h + 66, 0);
    const limite = Math.max(maximo / 2.4, ...fila.map((id) => tam.get(id)!.h + 67));
    const classeDe = (id: number) => depois.get(id)?.montao[String(id)]?.classe ?? '';
    const emPartes = umPorLinha || descendo ? cols : cols.flatMap((col) => {
      if (altoDe(col) <= limite * 1.15) return [col];
      const classes = [...new Set(col.map(classeDe))];
      const partes: number[][] = [];
      for (const c of classes)
        for (const [i, id] of col.filter((x) => classeDe(x) === c).entries()) {
          const u = partes[partes.length - 1];
          if (!u || !i || altoDe([...u, id]) > limite) partes.push([id]);
          else u.push(id);
        }
      return partes;
    });
    for (const col of emPartes) {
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
    }
    encostar(fila, base, umPorLinha && fila.some((id) => noVetor.has(id)));
  }
  const h = Math.max(...[...onde.values()].map((o) => o.y + o.h / 2)) + 14;
  for (const o of onde.values()) [o.x, o.y] = [o.x - largura / 2, o.y - h / 2];
  for (const [a, b] of lugarDe) if (onde.has(b)) onde.set(a, onde.get(b)!);
  return { onde, w: largura, h, fora, emPe, ligam, nasLinhas, curtos, doVetor: noVetor, guardados, largo: largoDoGuardado };
}

/** De uma fileira para a outra pelo vão entre elas: desce, anda de lado e entra por cima. Nada quando não há vão. `faixa`: a pista dela, quando outra seta já anda pelo meio. */
export function peloVao(a: Lugar, b: Lugar, faixa = 0): [number, number][] | null {
  const s = Math.sign(b.y - a.y);
  const [ya, yb] = [a.y + (s * a.h) / 2, b.y - (s * b.h) / 2];
  if ((yb - ya) * s < 24) return null;
  const meio = (ya + yb) / 2 + faixa * 12;
  if ((meio - ya) * s < 8 || (yb - meio) * s < 14) return null;
  const [ax, bx] = [a.x + faixa * 18, b.x + faixa * 18];
  return [[ax, ya + 5 * s], [ax, meio], ...[0.2, 0.4, 0.6, 0.8].map((t): [number, number] => [ax + (bx - ax) * t, meio]), [bx, meio], [bx, (meio + yb) / 2], [bx, yb - 9 * s]];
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

/** O cartão que aponta para si mesmo: a seta sai de um lado, dá a volta por fora e entra por baixo. */
function alca(a: Lugar): [number, number][] {
  const [dx, dy] = [a.x + a.w / 2, a.y + a.h / 2];
  const [fora, entra, sai] = [dx + 16, a.x + a.w * 0.24, dy - Math.min(26, a.h * 0.3)];
  return cantosMacios([[dx + 5, sai], [fora, sai], [fora, dy + 36], [entra, dy + 36], [entra, dy + 9]]);
}
/** Da casa que guarda o objeto, em `x`, até ele, numa reta que sai por baixo ou por cima do cartão. */
export function daCasa(a: Lugar, b: Lugar, x: number): [number, number][] {
  const s = Math.sign(b.y - a.y);
  const ini: [number, number] = [x, a.y + s * (a.h / 2 + 5)];
  const alvo = Math.max(b.x - b.w / 2 + 14, Math.min(b.x + b.w / 2 - 14, b.x + (x - b.x) * 0.5));
  const fim: [number, number] = [alvo, b.y - s * (b.h / 2 + 9)];
  return Array.from({ length: 9 }, (_, k): [number, number] => [ini[0] + ((fim[0] - ini[0]) * k) / 8, ini[1] + ((fim[1] - ini[1]) * k) / 8]);
}

export function blocoDeObjetos(e: Pick<Estado, 'passo' | 'pecas'>, o: Objetos, ultimo: Passo, soltos: (p: Passo) => number[]): Bloco {
  const p = e.passo;
  const H = o.h + (o.fora ? 34 : 0);
  return {
    w: Math.max(200, o.w),
    h: H,
    letra: 0.82,
    nomes: new Set([...o.guardados.values()].flatMap((gs) => gs.flatMap((g) => nomesNoGuardado(g, p)))),
    por(m, x, y) {
      const [x0, y0] = [x, y - (H - o.h) / 2];
      const vivos = new Set(soltos(p).filter((id) => o.onde.has(id)));
      const nomes = new Map<number, string[]>();
      for (const v of variaveisDe(p)) if (ehRef(v.valor) && vivos.has(v.valor.ref)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) || []), v.nome]);
      const andou = new Set(p.objetos?.passadas || []);
      const tocados = new Set([...(p.objetos?.lidas ?? []), ...(p.objetos?.escritas ?? [])]);
      const quantas = [...vivos].reduce((n, id) => n + ligacoes(p, id, vivos).length + (o.guardados.get(id) ?? []).reduce((k, g) => k + itensDe(p.montao[String(colecaoDe(g, p))]).filter((v) => ehRef(v) && vivos.has(v.ref)).length, 0), 0);
      /** Onde está, no cartão do dono, a casa que guarda cada objeto. */
      const casaDe = new Map<string, number>();
      const feitas: { de: number; pontos: [number, number][] }[] = [];
      for (const id of vivos) {
        const l = o.onde.get(id)!;
        const [cx, cy] = [x + l.x, y0 + l.y];
        const de = p.montao[String(id)] ? p : ultimo;
        if (l.no) m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, texto: cortar(valorDoObjeto(de, id), 12), tam: 33, usado: andou.has(id) ? 1 : 0, uso: daChamada.get(p) === id ? 0.16 : 0, entra: [0, -70] }));
        else {
          m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, cartao: 1, uso: daChamada.get(p) === id ? 0.6 : 0, entra: [0, -70] }));
          if (!o.curtos) m.set(`classe:${id}`, novo({ forma: 'texto', x: cx - l.w / 2 + 18, y: cy - l.h / 2 + 28, z: -2, anc: 'e', texto: de.montao[String(id)].classe || '', tam: 21, apagado: 0.45, camada: 1 }));
          const [esq, dir, topo] = [cx - l.w / 2, cx + l.w / 2, cy - l.h / 2];
          if (o.curtos)
            camposDoCartao(de, id, o.ligam, o.nasLinhas).slice(0, CAMPOS).forEach(([n, v], i) => {
              m.set(`campo:${id}:${n}`, novo({ forma: 'texto', x: esq + 10, y: topo + 24 + i * 31, z: -2, anc: 'e', texto: n, tam: 18, apagado: 0.35, camada: 1 }));
              m.set(`valor:${id}:${n}`, novo({ forma: 'texto', x: dir - 10, y: topo + 24 + i * 31, z: -2, anc: 'd', texto: cortar(emTexto(v, de), 16), tam: 24, peso: 600, camada: 1 }));
            });
          else {
            const { campos, h: alto, mais } = linhasDoCartao(de, id, o.ligam, o.nasLinhas);
            for (const { nome, linhas, y: dy } of campos) {
              const fy = topo + 66 + dy;
              m.set(`campo:${id}:${nome}`, novo({ forma: 'texto', x: esq + 18, y: fy, z: -2, anc: 'e', texto: nome, tam: 22, apagado: 0.35, camada: 1 }));
              if (linhas.length === 1 && linhas[0].length <= NA_LINHA) m.set(`valor:${id}:${nome}`, novo({ forma: 'texto', x: dir - 18, y: fy, z: -2, anc: 'd', texto: linhas[0], tam: 24, peso: 600, camada: 1 }));
              else linhas.forEach((t, i) => m.set(`valor:${id}:${nome}${i < linhas.length - 1 ? `:${i}` : ''}`, novo({ forma: 'texto', x: esq + 18, y: fy + (i + 1) * ALTO_DA_LINHA, z: -2, anc: 'e', texto: t, tam: 23, peso: 600, camada: 1 })));
            }
            let base = topo + 50 + alto;
            for (const g of o.guardados.get(id) ?? []) {
              const t = medidaDoGuardado(g, o.largo);
              for (const [ref, { x: cx }] of porGuardado(m, g, t, e, esq + 18, base)) casaDe.set(`${id}.${g.campo}:${ref}`, cx);
              base += t.h + 4;
            }
            if (mais > 0) nota(m, `mais:${id}`, `mais ${mais} campos`, cx, cy + l.h / 2 + 16);
          }
        }
        // quem aponta para ele, um nome em cima do outro
        const quemAponta = nomes.get(id) || [];
        if (o.emPe && !o.nomesEmPe) quemAponta.forEach((n, i) => m.set(`nome:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 - 14, y: cy + (i - (quemAponta.length - 1) / 2) * 29, anc: 'd', texto: n, tam: 25, peso: 700, camada: 5.1 })));
        else
          quemAponta.forEach((n) => {
            const [topo, lado] = [cy - l.h / 2 - 24, l.w / 2 + 16];
            // embaixo dele, um nome parece do cartão de baixo: antes disso, em cima e encostado num canto
            const cantos: NonNullable<Ator['lugares']> = [[cx - l.w / 2 + 8, topo, 'e'], [cx + l.w / 2 - 8, topo, 'd']];
            const lugares: Ator['lugares'] = [[cx, topo, 'c'], [cx, topo - 30, 'c'], ...(o.emFilas ? [] : [[cx, topo - 58, 'c']] as NonNullable<Ator['lugares']>), ...(o.emFilas ? [[cx - lado, cy, 'd']] as NonNullable<Ator['lugares']> : []), [cx + lado, cy, 'e'], [cx - lado, cy, 'd'], ...cantos, [cx, cy + l.h / 2 + 30, 'c'], [cx + lado, cy + 29, 'e'], [cx - lado, cy + 29, 'd'], [cx, topo - 58, 'c']];
            // no telefone, um nome do lado do cartão tomaria a largura dos cartões: só em último caso
            m.set(`nome:${n}`, novo({ forma: 'texto', x: cx, y: topo, texto: n, tam: 25, peso: 700, camada: 5, tapa: 1, lugares: o.nomesEmPe ? [...lugares, [cx, cy + l.h / 2 + 58, 'c'] as [number, number, 'c']].sort((a, b) => Number(Math.abs(a[0] - cx) >= lado) - Number(Math.abs(b[0] - cx) >= lado)) : lugares }));
          });
        const la = { ...l, x: cx, y: cy };
        // os objetos da coleção que está neste cartão também são ligações dele
        const daColecao = (o.guardados.get(id) ?? []).flatMap((g) => [...new Set(itensDe(p.montao[String(colecaoDe(g, p))]).flatMap((v) => (ehRef(v) && vivos.has(v.ref) && v.ref !== id ? [v.ref] : [])))].map((ref): [string, { ref: number }] => [`${g.campo}:${ref}`, { ref }]));
        for (const [campo, v] of [...ligacoes(p, id, vivos), ...daColecao]) {
          const daCasaDele = campo.includes(':');
          const b = o.onde.get(v.ref)!;
          const lb = { ...b, x: x + b.x, y: y0 + b.y };
          const volta = ligacoes(p, v.ref, vivos).some(([, z]) => z.ref === id);
          const longe = Math.abs(l.y - b.y) < 4 && Math.abs(l.x - b.x) > (l.w + b.w) / 2 + 100 || (o.emPe && Math.abs(l.x - b.x) < 4 && Math.abs(l.y - b.y) > (l.h + b.h) / 2 + 100);
          // pelo lado livre: a primeira curva que não passa por dentro de outra caixa
          const doAnel = !!o.noAnel?.has(id) && o.noAnel.has(v.ref);
          const daLista = o.emFilas && !doAnel && p.montao[String(id)]?.classe === p.montao[String(v.ref)]?.classe && Math.abs(l.y - b.y) > 10;
          const outras = [...vivos].filter((x) => x !== id && x !== v.ref).map((x) => ({ ...o.onde.get(x)!, x: x0 + o.onde.get(x)!.x, y: y0 + o.onde.get(x)!.y }));
          // em pé, os nomes ficam do lado esquerdo dos cartões: uma seta que passasse ali riscaria todos
          if (o.emPe && !o.nomesEmPe) for (const [x, ns] of nomes) {
            const n = o.onde.get(x)!;
            const w = larguraDe(Math.max(...ns.map((t) => t.length)), 25);
            // com o vetor deles do lado esquerdo, o vão é das setas que vêm dele
            const vao = o.doVetor.size ? 90 : 8;
            outras.push({ ...n, x: x0 + n.x - n.w / 2 - 14 - (w + vao) / 2 + 4, y: y0 + n.y, w: w + vao, h: ns.length * 29, no: true });
          }
          const casa = casaDe.get(`${id}.${campo}`);
          const deOutros = feitas.flatMap((f) => (f.de === id ? [] : [f.pontos]));
          const livre = (ps: [number, number][]) => !atravessa(ps, outras);
          let pontos: [number, number][] | null = v.ref === id ? alca(la) : null;
          // de uma linha da lista para a outra, pelo vão entre elas
          if (!pontos && daLista) {
            const pistas = [0, 1, -1, 2, -2].flatMap((k) => { const ps = peloVao(la, lb, k); return ps ? [ps] : []; });
            pontos = pistas.find((ps) => noMesmoTraco(ps, deOutros) < 8) ?? pistas[0] ?? null;
          }
          if (!pontos && casa !== undefined && Math.abs(la.y - lb.y) > (la.h + lb.h) / 2 + 16) pontos = daCasa(la, lb, casa);
          if (!pontos || !livre(pontos)) {
            const mais = longe ? 74 : volta ? 15 : 0;
            pontos = (casa !== undefined && pontos ? [] : [mais, mais + 40, mais - 40]).map((c) => curva(la, lb, c)).find((ps) => livre(ps) && noMesmoTraco(ps, deOutros) < 24) ?? pelosVaos(la, lb, outras, deOutros, casa);
            // sem corredor livre rente aos cartões, um mais para fora
            if (o.emPe && (!livre(pontos) || deOutros.some((f) => cruzam(pontos!, f)))) pontos = pelosVaos(la, lb, outras, deOutros, casa, [18, 28, 38]);
          }
          feitas.push({ de: id, pontos });
          // muitas setas ao mesmo tempo não se seguem com os olhos: as de quem a linha não usa ficam ao fundo
          const emUso = (andou.has(id) && andou.has(v.ref)) || tocados.has(v.ref) || nomes.has(v.ref);
          m.set(`liga:${id}:${campo}`, novo({ forma: 'aresta', pontos, x: cx, y: cy, w: 3.4, seta: 1, apagado: andou.has(id) && andou.has(v.ref) ? 0 : daCasaDele && quantas > MUITAS_SETAS && !emUso ? 0.74 : 0.28, verde: andou.has(id) && andou.has(v.ref) ? 1 : 0, camada: -1 }));
          // numa árvore de cartões curtos, o lado já diz de que campo é a ligação
          if (!l.no && !o.curtos && !campo.includes(':')) {
            const caminho = pontos;
            const lugares = [0.5, 0.4, 0.6, 0.3, 0.7].flatMap((k): NonNullable<Ator['lugares']> => {
              const [px, py] = aoLongo(caminho, k);
              return [[px, py - 16, 'c'], [px + 12, py, 'e'], [px - 12, py, 'd'], [px, py + 16, 'c']];
            });
            const [mx, my] = aoLongo(caminho, 0.5);
            for (const longe of [58, 100, 150]) lugares.push([mx + longe, my, 'e'], [mx - longe, my, 'd']);
            m.set(`rotulo:${id}:${campo}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], texto: campo, tam: 18, apagado: 0.45, camada: 1, lugares }));
          }
        }
      }
      if (o.fora) nota(m, 'objetosFora', `mais ${num(o.fora)} objetos fora da tela`, x, y + H / 2 - 12);
    },
  };
}
