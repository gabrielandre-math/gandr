// O que vale para o trecho inteiro: os vetores lidos com o mesmo índice e as funções que se alternam.
import type { Passo } from './rastro';
import type { Fichas } from './ficha';

/** Os vetores do mesmo tamanho que o programa lê com o mesmo índice: um do lado do outro, eles são uma tabela. */
export function acharParalelos(passos: Passo[], fichas: Fichas): number[][] {
  /** As variáveis que andam nele, cada uma pelo número da declaração. */
  const indices = new Map<number, Set<number>>();
  const visto = new Map<number, { itens: number; antes: Passo['montao'][string] | null }>();
  const juntos = new Map<string, [number, number]>();
  const naoServe = new Set<number>();
  /** Os pares em que a mesma variável já apontou para a mesma posição dos dois. Um valor tirado de um e usado como posição no outro não é isso. */
  const apontam = new Map<string, number>();
  const apontados = new Map<number, number>();
  /** Os que nascem vazios e só crescem, e em quantas posições cada um andou junto com cada variável. */
  const cresce = new Map<number, { antes: number; so: boolean; cresceu: number; com: Map<number, [number, number, Set<number>]> }>();
  for (const p of passos) {
    const onde = new Map<string, number[]>();
    for (const d of p.desenhos) if (d.forma === 'vetor' && !d.cena) for (const a of d.apontados ?? []) if (a.eixo === 0) onde.set(`${a.nome}=${a.valor}`, [...(onde.get(`${a.nome}=${a.valor}`) ?? []), d.id]);
    for (const id of new Set([...onde.values()].flat())) apontados.set(id, (apontados.get(id) ?? 0) + 1);
    const pares = new Set([...onde.values()].flatMap((ids) => ids.flatMap((a) => ids.flatMap((b) => (a < b ? [`${a}/${b}`] : [])))));
    for (const k of pares) apontam.set(k, (apontam.get(k) ?? 0) + 1);
    for (const d of p.desenhos) {
      if (d.forma !== 'vetor' || d.cena) continue;
      const n = p.montao[String(d.id)]?.itens?.length ?? 0;
      const c = cresce.get(d.id) ?? { antes: n, so: n === 0, cresceu: 0, com: new Map() };
      cresce.set(d.id, c);
      if (n < c.antes || n > c.antes + 1) c.so = false;
      // -1: também perde itens
      if (n < c.antes) c.cresceu = -1;
      else if (n > c.antes && c.cresceu >= 0) c.cresceu++;
      c.antes = n;
      if (c.so) for (const [k, ids] of onde) for (const id of ids) {
        const v = Number(k.split('=').pop());
        const m = c.com.get(id) ?? c.com.set(id, [0, 0, new Set()]).get(id)!;
        m[1]++;
        if (n === v || n === v + 1) m[0]++ && m[2].add(n);
      }
    }
    const vs: [number, number][] = [];
    let mudou = false;
    for (const d of p.desenhos) {
      if (d.cena || d.forma !== 'vetor') naoServe.add(d.id);
      const o = p.montao[String(d.id)];
      if (naoServe.has(d.id) || fichas.has(d.id) || !o?.itens) continue;
      for (const n of d.indices ?? []) (indices.get(d.id) ?? indices.set(d.id, new Set()).get(d.id)!).add(n);
      vs.push([d.id, o.itens.length]);
      if (visto.get(d.id)?.antes !== o) mudou = true;
      visto.set(d.id, { itens: Math.max(visto.get(d.id)?.itens ?? 0, o.itens.length), antes: o });
    }
    if (!mudou || vs.length > 12) continue;
    for (const [a, na] of vs)
      for (const [b, nb] of vs) {
        if (a >= b) continue;
        const k = `${a}/${b}`;
        const [sim, total] = juntos.get(k) ?? [0, 0];
        juntos.set(k, [sim + (na === nb ? 1 : 0), total + 1]);
      }
  }
  const grupoDe = new Map<number, number[]>();
  for (const [k, [sim, total]] of juntos) {
    const [a, b] = k.split('/').map(Number);
    if (naoServe.has(a) || naoServe.has(b) || visto.get(a)!.itens < 2) continue;
    // tamanhos diferentes também casam as colunas quando a mesma variável anda nos dois quase o tempo todo;
    // a lista de respostas, que só ganha itens no fim, não: a posição dela não é a dos outros
    const respostas = [a, b].some((x) => (cresce.get(x)?.cresceu ?? 0) > 2) && visto.get(a)!.itens !== visto.get(b)!.itens;
    const andam = !respostas && (apontam.get(k) ?? 0) > 7 && apontam.get(k)! >= 0.7 * Math.min(apontados.get(a)!, apontados.get(b)!);
    if ((visto.get(a)!.itens !== visto.get(b)!.itens || sim < total * 0.6) && !andam) continue;
    if (![...(indices.get(a) ?? [])].some((x) => indices.get(b)?.has(x)) || !apontam.has(k)) continue;
    // quem já tem par traz o grupo inteiro
    const g = [...new Set([...(grupoDe.get(a) ?? [a]), ...(grupoDe.get(b) ?? [b])])];
    for (const x of g) grupoDe.set(x, g);
  }
  // o resultado que ganha uma casa a cada volta fica embaixo delas, na mesma coluna
  for (const [id, { so, com }] of cresce) {
    if (!so || grupoDe.has(id) || naoServe.has(id)) continue;
    const g = [...com].find(([a, [sim, total, ns]]) => grupoDe.has(a) && ns.size > 3 && sim >= total * 0.85);
    if (!g) continue;
    const todos = [...grupoDe.get(g[0])!, id];
    for (const x of todos) grupoDe.set(x, todos);
  }
  const grupos = [...new Set(grupoDe.values())];
  return grupos;
}

/** Um grupo de funções que se chamam o tempo todo: o espaço das variáveis é o mesmo, para a cena não andar a cada chamada. */
export function classesDeFuncao(passos: Passo[]): (p: Passo) => string {
  const pai = new Map<string, string>();
  const raiz = (f: string): string => (pai.get(f) === undefined || pai.get(f) === f ? f : raiz(pai.get(f)!));
  const funcao = (p: Passo) => p.quadros[p.quadros.length - 1]?.funcao ?? '';
  const vezes = new Map<string, number>();
  for (let i = 1; i < passos.length; i++) {
    const [a, b] = [funcao(passos[i - 1]), funcao(passos[i])].sort();
    if (a === b) continue;
    const n = (vezes.get(`${a}\n${b}`) ?? 0) + 1;
    vezes.set(`${a}\n${b}`, n);
    if (n === 5) pai.set(raiz(a), raiz(b));
  }
  return (p) => raiz(funcao(p));
}
