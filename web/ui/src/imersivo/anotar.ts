// O que o programa sabe de cada vértice de um grafo, escrito embaixo dele: o
// dicionário que tem os vértices como chaves (`cor["RJ"]`), o vetor de sim e
// não com uma casa por vértice (`critico[v]`) e, num grafo de números, a medida
// que cada um tem (`altura[i]`).
import { ehRef, type Desenho, type Passo, type Peca, type Valor } from './rastro';

const LINHAS = 3;
/** Um nome destes embaixo de cada vértice encosta no do vizinho: ele vai uma vez só para a legenda. */
const COMPRIDO = 8;
const ALTO = 13;
const limpo = (v: Valor | undefined) => (v?.texto ?? '').replace(/^["`]([\s\S]*)["`]$/, '$1');
const ehVertice = (q: Peca) => !!q.chave && (q.tipo === 'circulo' || (q.tipo === 'caixa' && q.papel === 'valor')) && !/^o\d+$/.test(q.chave);
const ehNota = (q: Peca) => q.tipo === 'texto' && /\.r\d+$/.test(q.chave ?? '');

/** As coleções que a função de agora alcança por um nome: as variáveis dela, as do programa e os campos dos objetos na mão. */
function colecoes(p: Passo): Map<number, string> {
  const m = new Map<number, string>();
  // de dois com o mesmo nome, vale o da chamada de agora
  const usados = new Set<string>();
  const por = (id: number, nome: string) => {
    if (m.has(id) || usados.has(nome)) return;
    usados.add(nome);
    m.set(id, nome);
  };
  const vs = [...(p.quadros[p.quadros.length - 1]?.variaveis ?? []), ...p.globais];
  for (const { nome, valor } of vs) {
    if (!ehRef(valor)) continue;
    const c = p.montao[String(valor.ref)];
    if (c?.itens || c?.entradas) por(valor.ref, nome);
    else for (const [campo, v] of Object.entries(c?.campos ?? {})) if (ehRef(v)) por(v.ref, campo);
  }
  return m;
}

/**
 * A chave do vértice que cada casa de um vetor paralelo ao grafo diz. Com números nos vértices quem casa os
 * dois é o número: num dicionário o 0 pode ter entrado por último. Nada quando os números não são as casas.
 */
function verticeDaCasa(d: Desenho): string[] | null {
  const chaves = d.pintura?.chaves ?? [];
  const texto = new Map(d.cena!.pecas.flatMap((q) => (ehVertice(q) ? [[q.chave!, q.texto ?? ''] as const] : [])));
  if (!chaves.every((c) => /^-?\d+$/.test(texto.get(c) ?? ''))) return chaves;
  const porNumero = new Map(chaves.map((c) => [Number(texto.get(c)), c]));
  const r = chaves.map((_, i) => porNumero.get(i));
  return r.every((c) => c !== undefined) ? (r as string[]) : null;
}

/** O que a coleção diz de cada vértice, pela chave da peça dele. Nada quando ela não fala dos vértices. */
function doVertice(p: Passo, d: Desenho, id: number, nome: string, vertices: Peca[], ponteiros: Set<string>): { tipo: 'sim' | 'medida'; de: Map<string, string>; cheio: boolean } | null {
  const c = p.montao[String(id)];
  if (c?.entradas?.length) {
    const porTexto = new Map(vertices.map((q) => [q.texto!, q.chave!]));
    const de = new Map<string, string>();
    let sins = 0;
    for (const [k, v] of c.entradas) {
      const onde = porTexto.get(limpo(k));
      const t = limpo(v);
      // o que leva a outro vértice é uma ligação, e ela já está desenhada
      if (!onde || ehRef(v) || !v.texto || (v.tipo !== 'lógico' && t.length > 8) || porTexto.has(t)) return null;
      de.set(onde, t);
      if (v.tipo === 'lógico') sins++;
    }
    return { tipo: sins === c.entradas.length ? 'sim' : 'medida', de, cheio: de.size === vertices.length && [...de.values()].every((t) => t === 'verdadeiro') };
  }
  const xs = c?.itens;
  if (!xs || xs.length !== vertices.length || xs.length < 3 || !d.pintura?.chaves.length) return null;
  if (!p.usos?.[nome]?.some((x) => ponteiros.has(x))) return null;
  const sim = xs.every((v) => v.tipo === 'lógico');
  // com nomes nos vértices, só o sim e não: o número de cada um o núcleo já escreve quando ele muda
  if (!sim && !(xs.every((v) => v.tipo === 'inteiro') && vertices.every((q) => /^\d+$/.test(q.texto ?? '')))) return null;
  // `pai[v]`: o número é o de outro vértice, e isso é uma ligação
  if (!sim && xs.every((v) => Number(v.texto) >= -1 && Number(v.texto) < xs.length)) return null;
  const casas = verticeDaCasa(d);
  if (!casas) return null;
  return { tipo: sim ? 'sim' : 'medida', de: new Map(xs.map((v, i) => [casas[i], limpo(v)])), cheio: sim && xs.every((v) => v.texto === 'verdadeiro') };
}

/** Escreve embaixo dos vértices o que as coleções do programa dizem deles, com o mesmo conteúdo do começo ao fim. */
export function anotarVertices(passos: Passo[]): void {
  /** De cada grafo, as coleções que falam dos vértices dele em todo passo em que têm alguma coisa. */
  const servem = new Map<number, Map<number, { nome: string; tipo: 'sim' | 'medida'; variam: Set<string>; muda: boolean; cheio: boolean; antes?: unknown }>>();
  const recusadas = new Set<string>();
  /** As variáveis que em algum passo dizem um vértice de cada grafo. */
  const ponteiros = new Map<number, Set<string>>();
  /** Os grafos em que o núcleo já sabe quem foi visitado. */
  const comVistos = new Set<number>();
  for (const p of passos)
    for (const d of p.desenhos)
      if (d.forma === 'grafo' && d.cena) {
        const s = ponteiros.get(d.id) ?? ponteiros.set(d.id, new Set()).get(d.id)!;
        for (const n of d.pintura?.ponteiros ?? []) s.add(n);
        if (d.pintura?.vistos) comVistos.add(d.id);
      }
  const doPasso = new Map<Passo, Map<number, string>>();
  for (const p of passos) {
    const grafos = p.desenhos.filter((d) => d.forma === 'grafo' && d.cena);
    if (!grafos.length) continue;
    const nomes = colecoes(p);
    doPasso.set(p, nomes);
    for (const d of grafos) {
      const vertices = d.cena!.pecas.filter(ehVertice);
      if (vertices.length < 3 || vertices.length > 24) continue;
      for (const [id, nome] of nomes) {
        const k = `${d.id}/${nome}`;
        if (id === d.id || id + 1e9 === d.id || recusadas.has(k)) continue;
        const c = p.montao[String(id)];
        if (!c || !(c.itens?.length || c.entradas?.length)) continue;
        // o que o núcleo já escreveu
        if (d.cena!.pecas.some((q) => ehNota(q) && q.texto!.startsWith(`${nome} `))) {
          recusadas.add(k);
          continue;
        }
        const m = servem.get(d.id) ?? servem.set(d.id, new Map()).get(d.id)!;
        const ja = m.get(id);
        if (ja && ja.antes === c) continue;
        const x = doVertice(p, d, id, nome, vertices, ponteiros.get(d.id)!);
        if (!x) {
          if (c.entradas || c.itens!.length === vertices.length) recusadas.add(k);
          continue;
        }
        const r = ja ?? { nome, tipo: x.tipo, variam: new Set<string>(), muda: false, cheio: false };
        if (ja && ja.antes !== c) r.muda = true;
        r.antes = c;
        r.cheio ||= x.cheio;
        for (const v of x.de.values()) r.variam.add(v);
        m.set(id, r);
      }
    }
  }
  if (!servem.size) return;
  const feitos = new Map<unknown, Map<string, Desenho>>();
  /** Os nomes que cada função usa. */
  const usa = new Map<string, Set<string>>();
  const funcaoDe = (p: Passo) => p.quadros[p.quadros.length - 1]?.funcao ?? '';
  for (const p of passos) for (const n of p.daLinha ?? []) (usa.get(funcaoDe(p)) ?? usa.set(funcaoDe(p), new Set()).get(funcaoDe(p))!).add(n);
  /** `recado(p, sabe)` e depois `recado(cand, teste)`: a mesma função, com outro vetor de marcas em cada busca. */
  const trocam = new Map<string, Set<number>>();
  const marcas = (p: Passo) => {
    const q = p.quadros.length > 1 ? p.quadros[p.quadros.length - 1] : undefined;
    return (q?.variaveis ?? []).flatMap((v) => (ehRef(v.valor) && (p.montao[String(v.valor.ref)]?.itens ?? []).length > 2 && p.montao[String(v.valor.ref)]!.itens!.every((x) => x.tipo === 'lógico') ? [{ k: `${q!.funcao}/${v.nome}`, nome: v.nome, id: v.valor.ref }] : []));
  };
  for (const p of passos) for (const x of marcas(p)) (trocam.get(x.k) ?? trocam.set(x.k, new Set()).get(x.k)!).add(x.id);
  const emUso = new Map<number, { nome: string; id: number }>();
  for (const p of passos) {
    const nomes = doPasso.get(p);
    if (!nomes) continue;
    p.desenhos = p.desenhos.map((original) => {
      let d = original;
      const m = servem.get(d.id);
      if (d.forma !== 'grafo' || !d.cena || !m) return d;
      const vertices = d.cena.pecas.filter(ehVertice);
      const linhas = new Map<string, number>();
      for (const q of d.cena.pecas) if (ehNota(q)) linhas.set(q.chave!.replace(/\.r\d+$/, ''), Math.max(linhas.get(q.chave!.replace(/\.r\d+$/, '')) ?? 0, Number(/\d+$/.exec(q.chave!)![0]) + 1));
      const jaTem = Math.max(0, ...linhas.values());
      // quem já foi visitado é a cor do vértice: um sim que chega a todos não separa ninguém
      const todas = [...m].filter(([id, x]) => nomes.has(id) && !recusadas.has(`${d.id}/${x.nome}`) && (x.tipo === 'sim' ? x.variam.has('verdadeiro') && !x.cheio : x.variam.size > 1 || x.muda));
      // numa função, o que ela não usa é de outra parte do programa
      const daqui = todas.filter(([id]) => usa.get(funcaoDe(p))?.has(nomes.get(id)!));
      const quais = p.quadros.length > 1 && daqui.length ? daqui : todas;
      const notas: Peca[] = [];
      let k = jaTem;
      for (const [id, x] of quais.sort((a, b) => Number(b[1].muda) - Number(a[1].muda) || a[0] - b[0])) {
        // uma medida que nunca muda só entra quando o vértice ainda não diz mais nada
        if (k >= LINHAS || (x.tipo === 'medida' && !x.muda && k > 1)) continue;
        const r = doVertice(p, d, id, x.nome, vertices, ponteiros.get(d.id)!);
        if (!r) continue;
        // o nome é o de agora: na função, `times` se chama `time`
        const nome = nomes.get(id)!;
        for (const q of vertices) {
          const t = r.de.get(q.chave!);
          if (t === undefined || (x.tipo === 'sim' && t !== 'verdadeiro')) continue;
          const [cx, fundo] = q.tipo === 'circulo' ? [q.cx!, q.cy! + q.r!] : [q.x! + q.largura! / 2, q.y! + q.altura!];
          notas.push({ tipo: 'texto', chave: `${q.chave}.r${k}`, x: cx, y: fundo + 13 + k * ALTO, texto: x.tipo === 'sim' ? nome : `${nome} ${t}`, ancora: 'middle', pequeno: true } as Peca);
        }
        k++;
      }
      const [daChamada] = marcas(p).filter((x) => trocam.get(x.k)!.size > 1 && doVertice(p, d, x.id, x.nome, vertices, ponteiros.get(d.id)!));
      if (daChamada) emUso.set(d.id, daChamada);
      const desta = emUso.get(d.id);
      const dela = desta && doVertice(p, d, desta.id, desta.nome, vertices, ponteiros.get(d.id)!);
      if (dela) d = { ...d, pintura: { chaves: [], ponteiros: [], andam: [], ...d.pintura, vistos: [...dela.de].filter(([, t]) => t === 'verdadeiro').map(([c]) => c) } };
      else if (!comVistos.has(d.id)) {
        // o sim que o programa anota em cada um diz quem já foi visitado
        const marca = [...m].find(([id, x]) => x.tipo === 'sim' && x.cheio && nomes.has(id) && !recusadas.has(`${d.id}/${x.nome}`));
        const r = marca && doVertice(p, d, marca[0], marca[1].nome, vertices, ponteiros.get(d.id)!);
        if (r) d = { ...d, pintura: { chaves: [], ponteiros: [], andam: [], ...d.pintura, vistos: [...r.de].filter(([, t]) => t === 'verdadeiro').map(([c]) => c) } };
      }
      if (!notas.length) return d;
      const chave = notas.map((q) => `${q.chave}=${q.texto}`).join('|');
      const doDesenho = feitos.get(original.cena) ?? feitos.set(original.cena, new Map()).get(original.cena)!;
      let r = doDesenho.get(chave);
      if (!r || r.pintura !== d.pintura || r.apontam !== d.apontam) doDesenho.set(chave, (r = { ...d, cena: { ...original.cena!, altura: original.cena!.altura + (k - jaTem) * ALTO + (jaTem ? 0 : 6), pecas: [...original.cena!.pecas, ...notas] } }));
      return r;
    });
  }
}

/** `longe` é da busca que roda em `isto.liga`: no grafo de `balsas.liga`, que é o do outro objeto, ela não diz nada. */
export function notasDeQuemUsa(passos: Passo[]): void {
  const feitas = new Map<unknown, Map<string, Desenho['cena']>>();
  for (const p of passos) {
    if (p.quadros.length < 2) continue;
    const campos = new Set(p.desenhos.flatMap((d) => (d.forma === 'grafo' && d.cena ? d.nomes.flatMap((n) => (n.startsWith('isto.') ? [n.slice(5)] : [])) : [])));
    if (!campos.size) continue;
    const locais = p.quadros[p.quadros.length - 1].variaveis.flatMap((v) => (ehRef(v.valor) ? [v.nome] : []));
    p.desenhos = p.desenhos.map((d) => {
      if (d.forma !== 'grafo' || !d.cena || !d.nomes.length || !d.nomes.every((n) => !n.startsWith('isto.') && campos.has(n.slice(n.indexOf('.') + 1)))) return d;
      const minha = (q: Peca) => ehNota(q) && locais.some((n) => q.texto!.startsWith(`${n} `) || q.texto === n);
      if (!d.cena.pecas.some(minha)) return d;
      const porNome = feitas.get(d.cena) ?? feitas.set(d.cena, new Map()).get(d.cena)!;
      const chave = locais.join();
      if (!porNome.has(chave)) porNome.set(chave, { ...d.cena, pecas: d.cena.pecas.filter((q) => !minha(q)) });
      return { ...d, cena: porNome.get(chave) };
    });
  }
}

/** Quando a única nota dos vértices tem um nome comprido, o nome sai de baixo de cada um e vai para a legenda do grafo; embaixo fica só o valor. */
export function nomeNaLegenda(passos: Passo[]): void {
  const parte = (q: Peca) => /^([\p{L}_][\p{L}\d_]*) (.+)$/u.exec(q.texto ?? '');
  const notasDe = (d: Desenho) => d.cena!.pecas.filter((q) => ehNota(q) && !/^o\d/.test(q.chave!));
  const servem = new Map<number, boolean>();
  const vistas = new Map<unknown, string | null>();
  const grafos = (p: Passo) => p.desenhos.filter((d) => d.forma === 'grafo' && d.cena);
  for (const p of passos)
    for (const d of grafos(p)) {
      if (servem.get(d.id) === false || vistas.has(d.cena)) continue;
      const nomes = new Set(notasDe(d).map((q) => (/\.r0$/.test(q.chave!) ? parte(q)?.[1] : undefined)));
      const [nome] = nomes;
      vistas.set(d.cena, nome ?? null);
      if (nomes.size) servem.set(d.id, nomes.size === 1 && !!nome && (servem.get(d.id) || nome.length >= COMPRIDO));
    }
  if (![...servem.values()].some(Boolean)) return;
  const feitos = new Map<unknown, Desenho['cena']>();
  for (const p of passos)
    p.desenhos = p.desenhos.map((d) => {
      if (!servem.get(d.id) || d.forma !== 'grafo' || !d.cena) return d;
      // o lugar da legenda fica guardado do começo ao fim
      const embaixo = vistas.get(d.cena) ?? '';
      if (!embaixo) return { ...d, embaixo };
      const cena = feitos.get(d.cena) ?? { ...d.cena, pecas: d.cena.pecas.map((q) => (ehNota(q) ? { ...q, texto: parte(q)![2] } : q)) };
      feitos.set(d.cena, cena);
      return { ...d, embaixo, cena };
    });
}

/**
 * Duas buscas no mesmo grafo, cada uma com o seu vetor de marcas (`visto` na ida, `grupo` na volta): a
 * cor de quem já foi visitado é a do vetor que a busca de agora lê e escreve, e não a da que já acabou.
 * Marca é o vetor com uma casa por vértice em que cada casa sai uma vez de "ainda não" (falso, -1, 0).
 */
export function marcasDeCadaBusca(passos: Passo[]): void {
  const grafos = (p: Passo) => p.desenhos.filter((d) => d.forma === 'grafo' && d.cena && !d.pintura?.daLista && (d.pintura?.chaves.length ?? 0) > 2);
  const tamanhos = new Set(passos.flatMap((p) => grafos(p).map((d) => d.pintura!.chaves.length)));
  if (!tamanhos.size) return;
  /** De cada vetor, o que quer dizer "ainda não" nele. Nulo quando ele não é de marcas. */
  const vazio = new Map<number, string | null>();
  const antes = new Map<number, Valor[]>();
  const usos = new Map<string, Map<number, { le?: boolean; escreve?: boolean }>>();
  const funcaoDe = (p: Passo) => p.quadros[p.quadros.length - 1]?.funcao ?? '';
  const uso = (f: string, id: number) => {
    const m = usos.get(f) ?? usos.set(f, new Map()).get(f)!;
    return m.get(id) ?? m.set(id, {}).get(id)!;
  };
  passos.forEach((p, i) => {
    for (const d of p.desenhos) {
      if (d.forma !== 'vetor') continue;
      const xs = p.montao[String(d.id)]?.itens;
      if (!xs || !tamanhos.has(xs.length) || vazio.get(d.id) === null) continue;
      if (d.marcas?.lidas.length) uso(funcaoDe(p), d.id).le = true;
      const era = antes.get(d.id);
      if (era === xs) continue;
      antes.set(d.id, xs);
      if (!era) {
        const [t] = new Set(xs.map((v) => v.texto));
        vazio.set(d.id, /^(falso|-1|0)$/.test(t ?? '') ? t! : null);
        continue;
      }
      const mudou = xs.some((v, k) => v.texto !== era[k]?.texto);
      // a volta que começa tudo de novo limpa todas de uma vez
      if (xs.some((v, k) => v.texto !== era[k]?.texto && era[k]?.texto !== vazio.get(d.id))) vazio.set(d.id, null);
      else if (mudou && i) uso(funcaoDe(passos[i - 1]), d.id).escreve = true;
    }
  });
  const logico = (id: number) => vazio.get(id) === 'falso';
  const deCada = [...usos.values()].flatMap((m) => {
    const ids = [...m].filter(([id, u]) => u.le && u.escreve && vazio.get(id) != null).map(([id]) => id);
    const sins = ids.filter(logico);
    return ids.length ? [new Set(sins.length ? sins : ids)] : [];
  });
  if (deCada.length < 2 || deCada.every((s) => [...s].every((id) => deCada[0].has(id)))) return;
  let agora: Set<number> | undefined;
  for (const p of passos) {
    const mexe = p.desenhos.filter((d) => d.forma === 'vetor' && (d.marcas?.lidas.length || d.marcas?.escritas.length)).map((d) => d.id);
    if (!agora || !mexe.some((id) => agora!.has(id))) agora = deCada.find((s) => mexe.some((id) => s.has(id))) ?? agora;
    if (!agora || !grafos(p).length) continue;
    const vetores = [...agora].flatMap((id) => (p.montao[String(id)]?.itens ? [[id, p.montao[String(id)]!.itens!] as const] : []));
    p.desenhos = p.desenhos.map((d) => {
      const chaves = d.forma === 'grafo' && d.cena && d.pintura?.chaves.length ? verticeDaCasa(d) : null;
      const deles = vetores.filter(([, xs]) => xs.length === chaves?.length);
      if (d.forma !== 'grafo' || !chaves || d.pintura!.daLista || !deles.length) return d;
      return { ...d, pintura: { ...d.pintura!, vistos: chaves.filter((_, k) => deles.some(([id, xs]) => xs[k].texto !== vazio.get(id))) } };
    });
  }
}
