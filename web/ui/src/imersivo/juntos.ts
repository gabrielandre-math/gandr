// O que vale para o trecho inteiro: os vetores lidos com o mesmo índice e as funções que se alternam.
import type { Passo } from './rastro';
import type { Fichas } from './ficha';

/** Os vetores do mesmo tamanho que o programa lê com o mesmo índice: um do lado do outro, eles são uma tabela. */
export function acharParalelos(passos: Passo[], fichas: Fichas): number[][] {
  const nomes = new Map<number, Set<string>>();
  const visto = new Map<number, { itens: number; antes: Passo['montao'][string] | null }>();
  const juntos = new Map<string, [number, number]>();
  const naoServe = new Set<number>();
  for (const p of passos) {
    const vs: [number, number][] = [];
    let mudou = false;
    for (const d of p.desenhos) {
      if (d.cena || d.forma !== 'vetor') naoServe.add(d.id);
      const o = p.montao[String(d.id)];
      if (naoServe.has(d.id) || fichas.has(d.id) || !o?.itens) continue;
      for (const n of d.nomes) (nomes.get(d.id) ?? nomes.set(d.id, new Set()).get(d.id)!).add(n.split('.').pop()!);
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
  const usos = passos[0]?.usos ?? {};
  const indicesDe = (id: number) => new Set([...(nomes.get(id) ?? [])].flatMap((n) => usos[n] ?? []).filter((x) => !['tamanho', 'inteiro', 'texto', 'real'].includes(x)));
  const grupoDe = new Map<number, number[]>();
  for (const [k, [sim, total]] of juntos) {
    const [a, b] = k.split('/').map(Number);
    if (naoServe.has(a) || naoServe.has(b) || visto.get(a)!.itens !== visto.get(b)!.itens || visto.get(a)!.itens < 2 || sim < total * 0.6) continue;
    const [ia, ib] = [indicesDe(a), indicesDe(b)];
    if (![...ia].some((x) => ib.has(x))) continue;
    // quem já tem par traz o grupo inteiro
    const g = [...new Set([...(grupoDe.get(a) ?? [a]), ...(grupoDe.get(b) ?? [b])])];
    for (const x of g) grupoDe.set(x, g);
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
