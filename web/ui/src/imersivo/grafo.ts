// O caminho de um programa por um grafo, tirado do rastro: os vértices por onde
// as variáveis já passaram, o de agora e a ligação que leva de um ao outro.
// Quem decide é o valor: uma variável anda no grafo quando tudo o que ela
// guarda é nome de vértice.
import { ehRef, type Desenho, type Passo, type Peca, type Valor } from './rastro';

export interface NoGrafo {
  /** As variáveis que estão num vértice agora, com a chave da peça dele. A que andou por último vem primeiro. */
  agora: { nome: string; em: string }[];
  /** A ligação entre os dois últimos. */
  ligacao: string | null;
  vistos: Set<string>;
  /** As ligações por onde cada vértice foi alcançado pela primeira vez. */
  andadas: Set<string>;
}

/** O que diz em que vértice a variável está: o texto dela, ou o objeto. */
const texto = (v: Valor) => (ehRef(v) ? `#${v.ref}` : v.tipo === 'nulo' || v.tipo === 'lógico' ? null : (v.texto ?? '').replace(/^"([\s\S]*)"$/, '$1'));
/** Um grafo maior do que isto não cabe na tela de um jeito que dê para seguir. */
const PECAS = 600;

/** De cada passo, pelo número dele, o que acontece em cada grafo. */
export function andarNosGrafos(passos: Passo[]): Map<number, Map<number, NoGrafo>> {
  const saida = new Map<number, Map<number, NoGrafo>>();
  const vertices = new Map<number, Set<string>>();
  const nomes = new Map<number, Set<string>>();
  /** Um vértice de nome comprido vem numa caixa. */
  const vertice = (q: Peca) => (q.tipo === 'circulo' || (q.tipo === 'caixa' && q.papel === 'valor')) && !!q.texto && !!q.chave;
  /** O texto do vértice e, quando ele é um objeto do programa, o número dele. */
  const deQuem = (q: Peca) => [q.texto!, ...(/^o\d+$/.test(q.chave!) ? [`#${q.chave!.slice(1)}`] : [])];
  const grafosDe = (p: Passo) => p.desenhos.filter((d) => d.forma === 'grafo' && d.cena && d.cena.pecas.length <= PECAS);
  for (const p of passos)
    for (const d of grafosDe(p)) {
      if (!vertices.has(d.id)) [vertices.set(d.id, new Set()), nomes.set(d.id, new Set())];
      for (const q of d.cena!.pecas) if (vertice(q)) for (const x of deQuem(q)) vertices.get(d.id)!.add(x);
      for (const n of d.nomes) nomes.get(d.id)!.add(n.split('.').pop()!);
    }
  if (!vertices.size) return saida;

  // que variáveis só guardam vértices, e quantos vértices diferentes
  const doPasso = (p: Passo) => [...p.quadros.map((q, i) => ({ fundo: i, funcao: q.funcao, vs: q.variaveis })), { fundo: 0, funcao: p.quadros[0]?.funcao ?? '', vs: p.globais }];
  const valores = new Map<string, Set<string>>();
  for (const p of passos)
    for (const q of doPasso(p))
      for (const v of q.vs) {
        const t = texto(v.valor);
        const k = `${q.funcao}/${v.nome}`;
        if (v.valor.tipo === 'nulo') continue;
        if (!valores.has(k)) valores.set(k, new Set());
        valores.get(k)!.add(t ?? '\0');
      }
  const anda = new Map<string, boolean>();
  const andaEm = (id: number, funcao: string, nome: string, usos: Record<string, string[]> | undefined) => {
    const k = `${id}/${funcao}/${nome}`;
    let r = anda.get(k);
    if (r === undefined) {
      const xs = [...(valores.get(`${funcao}/${nome}`) ?? [])];
      const so = xs.length > 1 && xs.every((x) => vertices.get(id)!.has(x));
      // um número pode ser só um contador: ele conta quando o código o usa no grafo
      const numero = xs.every((x) => /^-?\d+$/.test(x));
      anda.set(k, (r = so && (!numero || [...nomes.get(id)!].some((n) => usos?.[n]?.includes(nome)))));
    }
    return r;
  };

  interface Andamento { vistos: Set<string>; andadas: Set<string>; quando: Map<string, [string, number]>; base: number; acabou: boolean }
  const estados = new Map<number, Andamento>();
  passos.forEach((p, i) => {
    const m = new Map<number, NoGrafo>();
    for (const d of grafosDe(p)) {
      let s = estados.get(d.id);
      if (!s) estados.set(d.id, (s = { vistos: new Set(), andadas: new Set(), quando: new Map(), base: -1, acabou: false }));
      const peca = new Map(d.cena!.pecas.flatMap((q) => (vertice(q) ? deQuem(q).map((x) => [x, q.chave!] as const) : [])));
      const ligadas = new Map(d.cena!.pecas.flatMap((q) => (q.tipo === 'linha' && q.chave ? [[q.chave, !!q.seta] as const] : [])));
      const topo = p.quadros.length - 1;
      const agora: { nome: string; em: string; i: number }[] = [];
      const vivas = new Set<string>();
      let base = -1;
      for (const q of doPasso(p))
        for (const v of q.vs) {
          const t = texto(v.valor);
          if (t === null || !peca.has(t) || !andaEm(d.id, q.funcao, v.nome, p.usos)) continue;
          base = base < 0 ? q.fundo : Math.min(base, q.fundo);
          const k = `${q.fundo}/${v.nome}`;
          vivas.add(k);
          const antes = s.quando.get(k);
          if (!antes || antes[0] !== t) s.quando.set(k, [t, i]);
          if (q.fundo === topo || q.vs === p.globais) if (!agora.some((a) => a.nome === v.nome)) agora.push({ nome: v.nome, em: peca.get(t)!, i: s.quando.get(k)![1] });
        }
      for (const k of [...s.quando.keys()]) if (!vivas.has(k)) s.quando.delete(k);
      // uma busca que terminou, dentro de uma função, e outra que começa: as marcas são da nova
      if (base < 0 && s.base > 0) s.acabou = true;
      if (base >= 0 && s.acabou) [s.vistos, s.andadas, s.acabou] = [new Set(), new Set(), false];
      s.base = base;
      agora.sort((a, b) => b.i - a.i);
      const [ultima, ...outras] = agora;
      let ligacao: string | null = null;
      for (const o of outras) {
        const [ida, volta] = [`${o.em}>${ultima.em}`, `${ultima.em}>${o.em}`];
        ligacao = ligadas.has(ida) ? ida : ligadas.get(volta) === false ? volta : null;
        if (ligacao) break;
      }
      if (ultima && !s.vistos.has(ultima.em) && ligacao) s.andadas = new Set([...s.andadas, ligacao]);
      if (agora.some((a) => !s!.vistos.has(a.em))) s.vistos = new Set([...s.vistos, ...agora.map((a) => a.em)]);
      m.set(d.id, { agora: agora.map(({ nome, em }) => ({ nome, em })), ligacao, vistos: s.vistos, andadas: s.andadas });
    }
    if (m.size) saida.set(p.passo, m);
  });
  return saida;
}

/** Como o vértice e a ligação aparecem agora. */
export function noGrafo(g: NoGrafo | undefined, d: Desenho, chave: string | undefined): { verde?: number; uso?: number; usado?: number; apagado?: number } {
  if (!g || d.forma !== 'grafo' || !chave) return {};
  if (chave === g.ligacao) return { verde: 1, apagado: 0 };
  if (g.andadas.has(chave)) return { verde: 0.55, apagado: 0 };
  const [ultima, ...outras] = g.agora;
  if (g.ligacao) {
    // de onde o programa está para o vizinho que ele olha
    if (chave === ultima.em) return { uso: 1, usado: 0 };
    if (g.ligacao.split('>').includes(chave)) return { verde: 1 };
  } else if (ultima?.em === chave) return { verde: 1 };
  return g.vistos.has(chave) || outras.some((o) => o.em === chave) ? { usado: 1 } : {};
}
