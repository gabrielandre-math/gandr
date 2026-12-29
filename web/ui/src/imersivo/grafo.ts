// O caminho de um programa por um grafo, tirado do rastro: os vértices por onde
// as variáveis já passaram, o de agora e a ligação que leva de um ao outro.
// Quem decide é o valor: uma variável anda no grafo quando tudo o que ela
// guarda é nome de vértice.
import { asPontas } from './nome';
import { ehRef, recebidas, variavel, type Desenho, type Passo, type Peca, type Valor, type Variavel } from './rastro';
/** `p.sala`, e não uma conta como `letras.indice(c)`. */
export const CAMPO = /^[\p{L}_][\p{L}\d_]*(?:!?\.[\p{L}_][\p{L}\d_]*)+$/u;

export interface NoGrafo {
  /** As variáveis que estão num vértice agora, com a chave da peça dele. A que andou por último vem primeiro. `fora`: só guarda um vértice, fora da função que está andando. */
  agora: { nome: string; em: string; fora?: boolean; fundo?: number }[];
  /** A ligação entre os dois últimos. */
  ligacao: string | null;
  vistos: Set<string>;
  /** As ligações por onde cada vértice foi alcançado pela primeira vez. */
  andadas: Set<string>;
  /** As variáveis que guardam uma ligação, com a chave da linha dela. */
  naLigacao?: { nome: string; em: string }[];
  /** O programa anda em outro grafo: neste não há marca nenhuma. */
  parado?: boolean;
}
/** O que acontece em cada grafo no momento `p`. */
export interface NosGrafos {
  get(p: Passo): Map<number, NoGrafo> | undefined;
}

/** O que diz em que vértice a variável está: o texto dela, ou o objeto. */
const texto = (v: Valor) => (ehRef(v) ? `#${v.ref}` : v.tipo === 'nulo' || v.tipo === 'lógico' ? null : (v.texto ?? '').replace(/^"([\s\S]*)"$/, '$1'));
/** Um grafo maior do que isto não cabe na tela de um jeito que dê para seguir. */
const PECAS = 600;
/** As variáveis que a função de agora vê. */
const daqui = (p: Passo) => [...(p.quadros[p.quadros.length - 1]?.variaveis ?? []), ...p.globais];

export function andarNosGrafos(passos: Passo[]): NosGrafos {
  const saida = new Map<number, Map<number, NoGrafo>>();
  const naRecursao = new Set<number>();
  /**
   * De volta a quem chamou, a memória é a do passo de agora e as variáveis são as de bem antes: quem
   * está em cada vértice é da chamada que voltou, e quem já foi visitado é o que o programa anotou até aqui.
   */
  const voltas = new WeakMap<Passo, Map<number, NoGrafo>>();
  const inteiros = new Map(passos.map((p, i) => [p.passo, i]));
  /** No meio de uma linha (`x = fila.remover()`, e o item só saiu da fila) a variável ainda está onde estava. */
  const meios = new WeakMap<Passo, Map<number, NoGrafo>>();
  const noMeio = (p: Passo, agora: Map<number, NoGrafo>): Map<number, NoGrafo> => {
    let m = meios.get(p);
    if (m) return m;
    const i = inteiros.get(p.passo) ?? 0;
    const vale = (q: Passo, nome: string) => { const v = daqui(q).find((x) => x.nome === nome)?.valor; return v && texto(v); };
    const mesma = (q: Passo, g: NoGrafo) => g.agora.every((a) => vale(p, a.nome) === undefined || vale(p, a.nome) === vale(q, a.nome));
    m = new Map([...agora].map(([id, g]) => {
      const d = p.desenhos.find((x) => x.id === id && x.cena);
      if (!d || mesma(passos[i], g)) return [id, g] as const;
      const antes = i > 0 && passos[i - 1].quadros.length === p.quadros.length ? saida.get(passos[i - 1].passo)?.get(id) : undefined;
      if (antes && mesma(passos[i - 1], antes)) return [id, antes] as const;
      const peca = pecasDe(d);
      const ficam = g.agora.flatMap((a) => {
        const t = vale(p, a.nome);
        if (t === undefined || t === vale(passos[i], a.nome)) return [a];
        const em = t !== null ? peca.get(t) : undefined;
        return em ? [{ ...a, em }] : [];
      });
      return [id, { ...g, agora: ficam, ligacao: null }] as const;
    }));
    meios.set(p, m);
    return m;
  };
  const get = (p: Passo) => {
    const agora = saida.get(p.passo);
    if (agora && (p.molde?.passo ?? p.passo) === p.passo && passos[inteiros.get(p.passo) ?? 0] !== p) return noMeio(p, agora);
    const antes = p.molde && p.molde.passo < p.passo ? saida.get(p.molde.passo) : undefined;
    if (!agora || !antes) return agora;
    let m = voltas.get(p);
    if (!m) voltas.set(p, (m = new Map([...agora].map(([id, g]) => {
      const quem = antes.get(id);
      const deFora = g.agora.filter((a) => !a.fundo);
      if (!quem) return [id, { ...g, agora: deFora, ligacao: null }] as const;
      if (quem.parado) return [id, quem] as const;
      // o vértice que a chamada apagou não segura mais o nome: ele volta a ser uma variável comum
      const pecas = p.desenhos.find((d) => d.id === id)?.cena?.pecas;
      const existe = (a: { em: string }) => !pecas || pecas.some((q) => q.chave === a.em);
      const marcas = g.parado || naRecursao.has(id) ? quem : g;
      return [id, { ...marcas, agora: [...quem.agora.filter((a) => a.fundo && existe(a)), ...deFora], ligacao: quem.ligacao, naLigacao: quem.naLigacao }] as const;
    }))));
    return m;
  };
  const vertices = new Map<number, Set<string>>();
  const nomes = new Map<number, Set<string>>();
  /** Um vértice de nome comprido vem numa caixa. */
  const vertice = (q: Peca) => (q.tipo === 'circulo' || (q.tipo === 'caixa' && q.papel === 'valor')) && !!q.texto && !!q.chave;
  /** O texto do vértice e, quando ele é um objeto do programa, o número dele. */
  const deQuem = (q: Peca) => [q.texto!, ...(/^o\d+$/.test(q.chave!) ? [`#${q.chave!.slice(1)}`] : [])];
  /** Onde está cada vértice: pelo que está escrito nele e, num grafo de números com nomes, pelo número. */
  const pecasDe = (d: Desenho): Map<string, string> => {
    const m = new Map(d.cena!.pecas.flatMap((q) => (vertice(q) ? deQuem(q).map((x) => [x, q.chave!] as const) : [])));
    // com os vértices já escritos em números, o que não está entre eles não é nenhum: `pai = 0`
    if (![...m.keys()].every((x) => /^-?\d+$/.test(x))) d.pintura?.chaves.forEach((c, i) => m.has(String(i)) || m.set(String(i), c));
    return m;
  };
  /** As variáveis que o núcleo sabe que dizem um vértice deste grafo. */
  const ponteiros = new Map<number, Set<string>>();
  const grafosDe = (p: Passo) => p.desenhos.filter((d) => d.forma === 'grafo' && d.cena && d.cena.pecas.length <= PECAS);
  for (const p of passos)
    for (const d of grafosDe(p)) {
      if (!vertices.has(d.id)) [vertices.set(d.id, new Set()), nomes.set(d.id, new Set())];
      for (const x of pecasDe(d).keys()) vertices.get(d.id)!.add(x);
      for (const n of d.pintura?.ponteiros ?? []) {
        if (!ponteiros.has(d.id)) ponteiros.set(d.id, new Set());
        ponteiros.get(d.id)!.add(`${p.quadros[p.quadros.length - 1]?.funcao ?? ''}/${n}`);
      }
      for (const n of d.nomes) nomes.get(d.id)!.add(n.split('.').pop()!);
    }
  if (!vertices.size) return { get };
  /** `portas[p.sala]`: o campo que é índice do próprio grafo diz um vértice, como uma variável solta. */
  const camposDe = new Map<Passo, Variavel[]>();
  const doGrafo = new Set<string>();
  for (const p of passos) {
    const vs = new Map<string, Variavel>();
    const f = p.quadros[p.quadros.length - 1]?.funcao ?? '';
    for (const x of p.desenhos)
      for (const a of x.apontados ?? []) {
        if (a.eixo || a.item || a.guarda || a.limite || a.longe || !CAMPO.test(a.nome) || variavel(p, a.nome)) continue;
        vs.set(a.nome, { nome: a.nome, valor: { tipo: 'inteiro', texto: String(a.valor) } });
        for (const d of grafosDe(p)) if (d.id !== x.id && d.id % 1e9 === x.id && !d.pintura?.daLista) {
          doGrafo.add(`${f}/${a.nome}`);
          (ponteiros.get(d.id) ?? ponteiros.set(d.id, new Set()).get(d.id)!).add(`${f}/${a.nome}`);
        }
      }
    if (vs.size) camposDe.set(p, [...vs.values()]);
  }
  for (const [p, vs] of camposDe) {
    const f = p.quadros[p.quadros.length - 1]?.funcao ?? '';
    const ficam = vs.filter((v) => doGrafo.has(`${f}/${v.nome}`));
    if (ficam.length) camposDe.set(p, ficam); else camposDe.delete(p);
  }
  // de cada grafo, as coleções em que o programa entra com um vértice: `ordem[p]` tem uma casa para
  // cada um, mas `p` é a vez dele na ordem, e o vértice é o que está guardado ali
  const porVertice = new Map<number, Set<string>>();
  const chamam = (x: Desenho) => [`#${x.id}`, ...x.nomes.map((n) => n.split('.').pop()!)];
  for (const p of passos)
    for (const d of grafosDe(p)) {
      const daqui = ponteiros.get(d.id);
      if (!daqui) continue;
      const s = porVertice.get(d.id) ?? porVertice.set(d.id, new Set()).get(d.id)!;
      const f = p.quadros[p.quadros.length - 1]?.funcao ?? '';
      for (const x of p.desenhos) if (x.apontados?.some((a) => daqui.has(`${f}/${a.nome}`))) for (const n of chamam(x)) s.add(n);
    }

  // que variáveis só guardam vértices, e quantos vértices diferentes
  const doPasso = (p: Passo) => [...p.quadros.map((q, i) => ({ fundo: i, funcao: q.funcao, vs: i === p.quadros.length - 1 && camposDe.has(p) ? [...q.variaveis, ...camposDe.get(p)!] : q.variaveis })), { fundo: 0, funcao: p.quadros[0]?.funcao ?? '', vs: p.globais }];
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
  /** Os grafos de uma lista de ligações: um número ali é o da ligação. */
  const deLista = new Set(passos.flatMap((p) => grafosDe(p).filter((d) => d.pintura?.daLista).map((d) => d.id)));
  const andaEm = (id: number, funcao: string, nome: string, usos: Record<string, string[]> | undefined) => {
    const k = `${id}/${funcao}/${nome}`;
    let r = anda.get(k);
    if (r === undefined) {
      const xs = [...(valores.get(`${funcao}/${nome}`) ?? [])];
      // a que o código usa como vértice pode começar sem nenhum: `-1`
      if (ponteiros.get(id)?.has(`${funcao}/${nome}`)) return anda.set(k, xs.some((x) => vertices.get(id)!.has(x))), anda.get(k)!;
      // um número que o código não usa como vértice não está em nenhum
      if ((ponteiros.has(id) || deLista.has(id)) && xs.every((x) => /^-?\d+$/.test(x))) return anda.set(k, false), false;
      const so = xs.length > 1 && xs.every((x) => vertices.get(id)!.has(x));
      // um número pode ser só um contador: ele conta quando o código o usa no grafo
      const numero = xs.every((x) => /^-?\d+$/.test(x));
      anda.set(k, (r = so && (!numero || [...nomes.get(id)!].some((n) => usos?.[n]?.includes(nome)))));
    }
    return r;
  };

  interface Andamento { vistos: Set<string>; andadas: Set<string>; quando: Map<string, [string, number, string | null]>; base: number; acabou: boolean; anotados?: Set<string>; escolhidas?: Set<string>; ligacoes: Set<string>; aceitas: Set<string>; grupos?: number; naMao: string | null; busca?: string; agora: { nome: string; em: string; i: number; veio: string | null }[] }
  /** As funções que se chamam de novo antes de terminar. */
  const recursivas = new Set<string>();
  for (const p of passos) p.quadros.forEach((q, i) => p.quadros.findIndex((o) => o.funcao === q.funcao) < i && recursivas.add(q.funcao));
  /** Numa recursão que não anota quem já visitou, o caminho são as chamadas abertas: ele encolhe quando uma volta. */
  const caminhoAberto = (p: Passo, id: number, peca: Map<string, string>, ligadas: Map<string, boolean>) => {
    const abertas = p.quadros.flatMap((q) => {
      if (!recursivas.has(q.funcao)) return [];
      const quem = q.variaveis.find((v) => peca.has(texto(v.valor) ?? '') && andaEm(id, q.funcao, v.nome, p.usos));
      return quem ? [peca.get(texto(quem.valor)!)!] : [];
    });
    const andadas = abertas.slice(1).flatMap((b, i) => [`${abertas[i]}>${b}`, `${b}>${abertas[i]}`].filter((k, volta) => (volta ? ligadas.get(k) === false : ligadas.has(k))));
    return { vistos: new Set(abertas), andadas: new Set(andadas) };
  };
  /** Cada vértice começa no grupo dele, com o próprio número (`grupo[v] = v`): quando dois ficam iguais, eles se juntaram. Uma conta que por acaso é diferente em cada um não diz grupo nenhum. */
  const porGrupo = new Set<number>();
  const gruposDe = (d: Desenho): number | undefined => {
    const notas = d.cena!.pecas.filter((q) => q.tipo === 'texto' && /\.r0?$/.test(q.chave ?? '')).map((q) => q.texto!);
    if (notas.length < 3 || notas.length !== d.cena!.pecas.filter(vertice).length) return undefined;
    const n = new Set(notas).size;
    const numeros = notas.map((t) => Number(/-?\d+$/.exec(t)?.[0] ?? NaN)).sort((a, b) => a - b);
    const nomes = new Set(d.cena!.pecas.filter(vertice).map((q) => q.texto!));
    const cadaUm = notas.every((t) => nomes.has(t.slice(t.indexOf(' ') + 1))) || (numeros[0] >= 0 && numeros[0] < 2 && numeros.every((x, i) => x === numeros[0] + i));
    if (n === notas.length && cadaUm) porGrupo.add(d.id);
    return porGrupo.has(d.id) ? n : undefined;
  };
  /** Os nomes que cada função usa: de dois grafos dos mesmos vértices, anda-se só no que a função de agora lê. */
  const usa = new Map<string, Set<string>>();
  const funcaoDe = (p: Passo) => p.quadros[p.quadros.length - 1]?.funcao ?? '';
  for (const p of passos) for (const n of p.daLinha ?? []) (usa.get(funcaoDe(p)) ?? usa.set(funcaoDe(p), new Set()).get(funcaoDe(p))!).add(n);
  const seus = new Map<string, Set<string>>();
  for (const p of passos) for (const v of p.quadros.length > 1 ? p.quadros[p.quadros.length - 1].variaveis : []) (seus.get(funcaoDe(p)) ?? seus.set(funcaoDe(p), new Set()).get(funcaoDe(p))!).add(v.nome);
  const parado = (p: Passo, d: Desenho): boolean => {
    const le = (x: Desenho) => x.nomes.some((n) => usa.get(funcaoDe(p))?.has(n.split('.').pop()!));
    if (p.quadros.length < 2) return false;
    // `isto.m` e `g.m`, dois grafos da mesma classe: o método anda no do objeto dele
    const donos = d.nomes.map((n) => n.split('.'));
    // o `g` de dentro do método pode ser outra coisa: um contador
    const locais = p.quadros[p.quadros.length - 1].variaveis;
    const naMao = (n: string) => (seus.get(funcaoDe(p))?.has(n) ? locais.some((v) => v.nome === n && ehRef(v.valor)) : usa.get(funcaoDe(p))?.has(n));
    const campo = donos.every((n) => n.length === 2 && n[0] !== 'isto' && !naMao(n[0])) ? donos.map((n) => n[1]) : [];
    if (grafosDe(p).some((o) => o !== d && o.nomes.some((n) => campo.some((c) => n === `isto.${c}`)))) return true;
    if (le(d)) return false;
    const vs = (x: Desenho) => new Set(x.cena!.pecas.filter(vertice).map((q) => q.texto));
    const daqui = vs(d);
    return grafosDe(p).some((o) => {
      if (o === d || !le(o)) return false;
      const la = vs(o);
      const [menor, maior] = la.size < daqui.size ? [la, daqui] : [daqui, la];
      return [...menor].every((t) => maior.has(t));
    });
  };
  /** De cada conjunto de vértices com mais de um grafo, os que a última linha que leu algum deles usou. */
  const emUso = new Map<string, Set<number>>();
  const verticesDe = (d: Desenho) => d.cena!.pecas.filter(vertice).map((q) => q.texto).sort().join('|');
  const outroEmUso = (p: Passo, d: Desenho) => {
    const irmaos = grafosDe(p).filter((o) => verticesDe(o) === verticesDe(d));
    if (irmaos.length < 2) return false;
    const lidos = irmaos.filter((o) => o.nomes.some((n) => p.daLinha?.includes(n.split('.').pop()!)));
    if (lidos.length) emUso.set(verticesDe(d), new Set(lidos.map((o) => o.id)));
    const u = emUso.get(verticesDe(d));
    return !!u && !u.has(d.id) && irmaos.some((o) => u.has(o.id));
  };
  /** A ligação que a linha leu numa casa da matriz do grafo: nula quando ela leu e não há ligação ali. */
  const lidaNaMatriz = (p: Passo, d: Desenho, ligadas: Map<string, boolean>): string | null | undefined => {
    const m = p.desenhos.find((x) => x.id === d.id - 1e9 && x.forma === 'matriz');
    const casas = (m?.marcas?.lidas ?? []).filter((t) => t.length === 3 && t[1] === t[2]);
    const chaves = d.pintura?.chaves;
    if (!casas.length || !chaves?.length) return undefined;
    for (const [l, c] of casas.reverse()) {
      const [ida, volta] = [`${chaves[l]}>${chaves[c]}`, `${chaves[c]}>${chaves[l]}`];
      if (ligadas.has(ida)) return ida;
      if (ligadas.get(volta) === false) return volta;
    }
    return null;
  };
  /** Os objetos que são uma ligação do grafo (`Aresta` com origem e destino), nas variáveis e nas listas que o programa enche com eles. */
  const comLigacoes = (p: Passo, ligadas: Map<string, boolean>, guardadas: [string, string][] = []) => {
    const linha = (v: Valor) => {
      const pontas = ehRef(v) ? asPontas(p, v.ref) : null;
      const [ida, volta] = pontas ? [`o${pontas[0]}>o${pontas[1]}`, `o${pontas[1]}>o${pontas[0]}`] : ['', ''];
      return ligadas.has(ida) ? ida : ligadas.get(volta) === false ? volta : null;
    };
    const vs = [...(p.quadros[p.quadros.length - 1]?.variaveis ?? []), ...p.globais];
    const uma = vs.flatMap((v) => {
      const em = linha(v.valor);
      return em ? [{ nome: v.nome, em }] : [];
    });
    // `r = ruas[u]`: a rua é um objeto à parte, e o núcleo diz qual ligação ela é
    for (const [nome, em] of guardadas) {
      const volta = em.split('>').reverse().join('>');
      if (!uma.some((x) => x.nome === nome)) uma.push(...(ligadas.has(em) ? [{ nome, em }] : ligadas.get(volta) === false ? [{ nome, em: volta }] : []));
    }
    // uma lista com todas não escolheu nenhuma
    const listas = vs.flatMap((v) => (ehRef(v.valor) ? [p.montao[String(v.valor.ref)]?.itens ?? []] : [])).map((xs) => xs.map(linha)).filter((ls) => ls.length && ls.every(Boolean) && new Set(ls).size < ligadas.size);
    return { uma, escolhidas: listas.length === 1 ? (listas[0] as string[]) : [] };
  };
  const estados = new Map<number, Andamento>();
  /** De cada altura da pilha, quantas chamadas já passaram por ela, e o que a de agora recebeu. */
  const chamadas: { vez: number; dados: Variavel[] }[] = [];
  /** A chamada que faz uma busca inteira: ela cria a própria fila, já com o vértice que recebeu, `fila = [origem]`. */
  const buscaDe = (p: Passo, peca: Map<string, string>): string | undefined => {
    for (let f = 1; f < p.quadros.length; f++) {
      const { vez, dados } = chamadas[f];
      const saem = new Set(dados.flatMap((v) => (peca.has(texto(v.valor) ?? '') ? [texto(v.valor)] : [])));
      if (saem.size && p.quadros[f].variaveis.some((v) => !dados.some((x) => x.nome === v.nome) && ehRef(v.valor) && p.montao[String(v.valor.ref)]?.itens?.some((x) => saem.has(texto(x))))) return `${f}/${vez}`;
    }
  };
  passos.forEach((p, i) => {
    for (let f = passos[i - 1]?.quadros.length ?? 0; f < p.quadros.length; f++) chamadas[f] = { vez: (chamadas[f]?.vez ?? 0) + 1, dados: recebidas(p.quadros[f]) };
    const m = new Map<number, NoGrafo>();
    for (const d of grafosDe(p)) {
      let s = estados.get(d.id);
      if (!s) estados.set(d.id, (s = { vistos: new Set(), andadas: new Set(), quando: new Map(), base: -1, acabou: false, ligacoes: new Set(), aceitas: new Set(), naMao: null, agora: [] }));
      const peca = pecasDe(d);
      const ligadas = new Map(d.cena!.pecas.flatMap((q) => (q.tipo === 'linha' && q.chave ? [[q.chave, !!q.seta] as const] : [])));
      // montar o grafo não é andar por ele: cada ligação que nasce apaga as marcas
      if ([...ligadas.keys()].some((k) => !s!.ligacoes.has(k))) {
        s.ligacoes = new Set([...s.ligacoes, ...ligadas.keys()]);
        [s.vistos, s.andadas] = [new Set(), new Set()];
      }
      const topo = p.quadros.length - 1;
      const agora: { nome: string; em: string; i: number; veio: string | null; daqui?: boolean; fundo?: number }[] = [];
      const vivas = new Set<string>();
      const apontam = d.pintura?.apontam && new Map(d.pintura.apontam);
      // o grafo que sai de um vetor: o índice dele marca o vértice, sem contar como visita
      // (o valor lido de uma casa, `para cada r em m[p]`, pode ser só um número parecido)
      // só vale o índice de quem tem uma casa para cada vértice: a linha de um mapa não é vértice nenhum
      const quantos = d.pintura?.chaves.length || new Set(peca.values()).size;
      const casas = (x: Desenho, eixo: number) => (eixo && x.grade?.length ? p.montao[String(x.grade[0])]?.itens : (x.grade?.length ? x.grade : (p.montao[String(x.id)]?.itens ?? p.montao[String(x.id)]?.entradas)))?.length;
      const indexam = new Set(p.desenhos.flatMap((x) => (x.apontados ?? []).filter((a) => x.id % 1e9 === d.id % 1e9 || (casas(x, a.eixo) === quantos && (!porVertice.has(d.id) || chamam(x).some((n) => porVertice.get(d.id)!.has(n))))).map((a) => a.nome)));
      // numa lista de ligações o índice dela diz uma ligação: `k` = 1 não está no vértice 1
      const marcam = new Map((d.pintura?.daLista ? [] : (d.apontam ?? [])).filter(([nome]) => indexam.has(nome)));
      const soMarcam = new Set<string>();
      let base = -1;
      for (const q of doPasso(p))
        for (const v of q.vs) {
          const t = texto(v.valor);
          // nos dois lados há um vértice 0: o núcleo diz qual é o da variável
          const ali = apontam?.get(v.nome);
          if (t === null || (apontam ? !ali || (q.fundo !== topo && q.vs !== p.globais && !d.pintura?.deTodos) : !peca.has(t) || !(andaEm(d.id, q.funcao, v.nome, p.usos) || (marcam.get(v.nome) === peca.get(t) && soMarcam.add(v.nome))))) continue;
          base = base < 0 ? q.fundo : Math.min(base, q.fundo);
          const k = `${q.fundo}/${v.nome}`;
          vivas.add(k);
          const antes = s.quando.get(k);
          // em `p = prox[p]` ela anda sozinha: a ligação é a do lugar de antes para o de agora
          const anda = antes && (passos[i - 1]?.daLinha ?? []).filter((n) => n === v.nome).length > 1 ? (peca.get(antes[0]) ?? null) : null;
          if (!antes || antes[0] !== t) s.quando.set(k, [t, i, anda]);
          if (q.fundo === topo || q.vs === p.globais || d.pintura?.deTodos) if (!agora.some((a) => a.nome === v.nome)) agora.push({ nome: v.nome, em: ali ?? peca.get(t)!, i: s.quando.get(k)![1], veio: s.quando.get(k)![2], daqui: q.fundo === topo, fundo: q.vs === p.globais ? 0 : q.fundo });
        }
      // a variável do laço que a linha acabou de olhar continua no vértice, mesmo quando a resposta tira o programa dali
      const daAnterior = new Set(passos[i - 1]?.quadros.length === p.quadros.length ? passos[i - 1].daLinha : []);
      for (const [nome, em] of apontam || d.pintura?.daLista ? [] : (d.apontam ?? [])) {
        const antes = s.agora.find((a) => a.nome === nome && a.em === em);
        if (antes && daAnterior.has(nome) && !agora.some((a) => a.nome === nome)) agora.push({ ...antes });
      }
      s.agora = [...agora];
      for (const k of [...s.quando.keys()]) if (!vivas.has(k)) s.quando.delete(k);
      // uma busca que terminou, dentro de uma função, e outra que começa: as marcas são da nova
      if (base < 0 && s.base > 0) s.acabou = true;
      if (base >= 0 && s.acabou) [s.vistos, s.andadas, s.acabou] = [new Set(), new Set(), false];
      s.base = base;
      // outra chamada da mesma busca: o que a de antes visitou não conta mais
      const busca = buscaDe(p, peca);
      if (busca && busca !== s.busca) [s.vistos, s.andadas] = [new Set(), new Set()];
      s.busca = busca ?? s.busca;
      // `fim` só guarda o destino: o código compara com ele e nunca o usa no grafo, e ninguém passou por lá ainda
      const soGuarda = (a: { nome: string; daqui?: boolean }) =>
        !apontam && !d.pintura?.daLista && valores.get(`${a.daqui ? funcaoDe(p) : (p.quadros[0]?.funcao ?? '')}/${a.nome}`)?.size === 1 && !d.nomes.some((n) => p.usos?.[n.split('.').pop()!]?.includes(a.nome)) && d.nomes.some((n) => p.usos?.[n.split('.').pop()!]?.length);
      agora.sort((a, b) => Number(soGuarda(a)) - Number(soGuarda(b)) || b.i - a.i);
      const [ultima, ...outras] = agora.filter((a, i) => !i || !soGuarda(a));
      let ligacao: string | null = null;
      // numa lista de ligações, quem está em jogo é a que o programa tem na mão
      const { daLista, anotados } = d.pintura ?? {};
      // com direção, a ligação não junta grupos: o número de cada vértice é outra coisa
      const grupos = d.pintura?.grupos ?? (daLista && ![...ligadas.values()].includes(true) ? gruposDe(d) : undefined);
      // `se m[p][q] == 1`, `para cada w em g[v]`: o par é o que a linha usa quando ela lê o grafo.
      // Fora disso, uma variável de fora da função não faz par com a de dentro
      const leem = [p.daLinha, ultima?.i === i ? passos[i - 1]?.daLinha : undefined].find((ns) => ultima && ns?.includes(ultima.nome) && d.nomes.some((n) => ns.includes(n.split('.').pop()!)));
      const naLinha = leem ? outras.filter((o) => o.em !== ultima.em && leem.includes(o.nome)) : [];
      const daqui = ultima?.daqui && topo > 0 ? outras.filter((o) => o.daqui) : [];
      const pares = naLinha.length ? naLinha : daqui.length ? daqui : outras;
      for (const de of daLista || !ultima ? [] : [...(ultima.veio && ultima.veio !== ultima.em ? [ultima.veio] : []), ...pares.map((o) => o.em)]) {
        const [ida, volta] = [`${de}>${ultima.em}`, `${ultima.em}>${de}`];
        ligacao = ligadas.has(ida) ? ida : ligadas.get(volta) === false ? volta : null;
        if (ligacao) break;
      }
      // a ligação que a linha leu na lista delas
      const lidas = ultima && !daLista ? [] : d.cena!.pecas.filter((q) => q.tipo === 'linha' && q.uso === 'lida' && q.chave);
      if (lidas.length === 1) ligacao = lidas[0].chave!;
      const naMatriz = lidaNaMatriz(p, d, ligadas);
      if (naMatriz !== undefined) ligacao = naMatriz;
      const objetos = comLigacoes(p, ligadas, d.pintura?.nasLigacoes);
      if (daLista) {
        // juntou dois grupos com ela na mão: foi aceita, e fica
        const juntou = grupos !== undefined && s.grupos !== undefined && grupos < s.grupos;
        if (grupos !== undefined && s.grupos !== undefined && grupos > s.grupos) s.aceitas = new Set();
        const qual = ligacao ?? s.naMao;
        if (juntou && qual) s.aceitas = new Set([...s.aceitas, qual]);
        if (grupos !== undefined) s.grupos = grupos;
        s.naMao = ligacao ?? s.naMao;
      }
      if (ultima && !s.vistos.has(ultima.em) && ligacao) s.andadas = new Set([...s.andadas, ligacao]);
      // olhar um vizinho, ou todos num laço, não é estar nele
      const vivos = topo > 0 && agora.some((a) => a.daqui) ? agora.filter((a) => a.daqui) : agora;
      const anda = vivos.filter((a) => !soGuarda(a));
      const estao = daLista || apontam ? [] : d.pintura?.ponteiros.length ? anda.filter((a) => d.pintura!.andam.includes(a.nome) || doGrafo.has(`${funcaoDe(p)}/${a.nome}`)) : anda.filter((a) => !soMarcam.has(a.nome));
      if (estao.some((a) => !s!.vistos.has(a.em))) s.vistos = new Set([...s.vistos, ...estao.map((a) => a.em)]);
      // quando o programa anota quem já visitou, vale o que ele anotou, e fica até ele começar outra vez
      const { vistos, escolhidas } = d.pintura ?? {};
      if (vistos) s.anotados = new Set(vistos);
      if (escolhidas) s.escolhidas = new Set(escolhidas);
      // com um número por vértice à vista, a cor de quem já passou se leria como o número dele
      if (!s.anotados && !anotados && !daLista && !apontam) {
        const aberto = caminhoAberto(p, d.id, peca, ligadas);
        if (aberto.vistos.size) naRecursao.add(d.id);
        if (naRecursao.has(d.id)) [s.vistos, s.andadas] = [aberto.vistos, aberto.andadas];
      }
      const vistosAgora = s.anotados ?? (anotados ? new Set<string>() : s.vistos);
      const andadas = objetos.escolhidas.length ? new Set(objetos.escolhidas) : s.escolhidas ?? (daLista ? s.aceitas : s.anotados || anotados || apontam ? new Set<string>() : s.andadas);
      if (outroEmUso(p, d) || parado(p, d)) {
        m.set(d.id, { agora: noCampo(p, d), ligacao: null, vistos: new Set(), andadas: new Set(), parado: true });
        continue;
      }
      m.set(d.id, { agora: [...agora.map((a) => ({ nome: a.nome, em: a.em, fundo: a.fundo, ...(anda.includes(a) ? {} : { fora: true }) })), ...noCampo(p, d)], ligacao, vistos: vistosAgora, andadas, naLigacao: objetos.uma });
    }
    if (m.size) saida.set(p.passo, m);
  });
  return { get };
}

/** `h.onde`: o objeto que guarda um vértice num campo está nele. A ligação, que também guarda um, já é uma linha do desenho. */
function noCampo(p: Passo, d: Desenho): NoGrafo['agora'] {
  if (d.pintura?.apontam || d.pintura?.daLista) return [];
  const vs = [...(p.quadros[p.quadros.length - 1]?.variaveis ?? []), ...p.globais];
  const ligacoes = new Set(d.cena!.pecas.flatMap((q) => {
    const campos = Object.values((/^o\d+$/.test(q.chave ?? '') && p.montao[q.chave!.slice(1)]?.campos) || {});
    return campos.flatMap((v) => (ehRef(v) ? (p.montao[String(v.ref)]?.itens ?? []).flatMap((x) => (ehRef(x) ? [x.ref] : [])) : []));
  }));
  return (d.apontam ?? []).flatMap(([nome, em]) => {
    const [dono, campo, mais] = nome.split('.');
    const v = campo && !mais ? vs.find((x) => x.nome === dono)?.valor : undefined;
    return v && ehRef(v) && !ligacoes.has(v.ref) && p.montao[String(v.ref)]?.campos ? [{ nome, em, fora: true as const }] : [];
  });
}

/** Como o vértice e a ligação aparecem agora. */
export function noGrafo(g: NoGrafo | undefined, d: Desenho, chave: string | undefined): { verde?: number; uso?: number; usado?: number; apagado?: number } {
  if (!g || d.forma !== 'grafo' || !chave) return {};
  if (chave === g.ligacao) return { verde: 1, apagado: 0 };
  if (g.andadas.has(chave)) return { verde: 0.55, apagado: 0 };
  const [ultima, ...outras] = g.agora;
  if (g.ligacao) {
    // de onde o programa está para o vizinho que ele olha
    if (chave === ultima?.em) return { uso: 1, usado: 0 };
    if (g.ligacao.split('>').includes(chave)) return { verde: 1 };
  } else if (ultima?.em === chave) return { verde: 1 };
  return g.vistos.has(chave) || outras.some((o) => !o.fora && o.em === chave) ? { usado: 1 } : {};
}
