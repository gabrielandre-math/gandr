// Onde o programa está numa tabela, mesmo quando a linha de agora não a lê: o
// par que vai virar índice dela (`linha, coluna = nl, nc`), o objeto que guarda
// uma casa (`grade[atual.l][atual.c]`), a palavra que está sendo achada numa
// sopa de letras e a casa escrita como um número só (`l * largura + c`).
// Quem diz é o código, pelo jeito como os valores chegam aos índices.
import { ehRef, recebidas, variaveisDe, type Apontado, type Desenho, type OperandoLido, type Passo, type Valor } from './rastro';

const NOME = '[\\p{L}_][\\p{L}\\d_]*';
const inteiro = (v: Valor | undefined) => (v?.tipo === 'inteiro' ? Number(v.texto) : NaN);
/** Cada casa é uma letra só, ou um lógico: um lugar por onde se passa. */
const ehMapa = (d: Desenho, p: Passo, logico = false) => d.grade!.every((id) => (p.montao[String(id)]?.itens ?? []).every((v) => (logico && v.tipo === 'lógico') || v.tipo === 'caractere' || (v.tipo === 'texto' && [...(v.texto ?? '')].length < 4)));
const variavelSolta = (vs: { nome: string }[], nome: string) => vs.some((v) => v.nome === nome);
const doCodigo = (d: Desenho, nome: string) => d.nomes.some((n) => n === nome || n.endsWith(`.${nome}`));

interface Par {
  /** A função em que os dois nomes valem; vazia: fora de todas. */
  funcao: string;
  tabela: string;
  l: string;
  c: string;
  /** Não é o próprio índice: leva até ele. */
  leva: boolean;
}

/** O texto de cada função e, com o nome vazio, o que sobra fora delas. */
function pedacos(codigo: string): Map<string, { params: string[]; corpo: string }> {
  const m = new Map<string, { params: string[]; corpo: string }>();
  let fora = codigo;
  for (const x of codigo.matchAll(new RegExp(`(?:fun[cç][aã]o\\s+)?(${NOME})\\s*\\(([^()]*)\\)[^{};=]*\\{`, 'gu'))) {
    if (/^(se|enquanto|para|escolha|repita|faca|faça|senao|cada)$/.test(x[1])) continue;
    // `se livre(l, c) {` chama a função, e não a declara
    const antes = codigo.slice(codigo.lastIndexOf('\n', x.index) + 1, x.index).trim();
    if (!/^fun[cç][aã]o\b/.test(x[0]) && !/(^|[{};]|\b(publico|público|privado|protegido|estatico|estático|abstrato|sobrescreve))$/.test(antes)) continue;
    let i = x.index + x[0].length;
    for (let fundo = 1; i < codigo.length && fundo; i++) fundo += codigo[i] === '{' ? 1 : codigo[i] === '}' ? -1 : 0;
    const corpo = codigo.slice(x.index + x[0].length, i);
    m.set(x[1], { params: x[2].split(',').map((p) => p.split(':')[0].trim()).filter(Boolean), corpo });
    fora = fora.slice(0, x.index) + ' '.repeat(i - x.index) + fora.slice(i);
  }
  m.set('', { params: [], corpo: fora });
  return m;
}
/** `x + 1`, `x`, `x - dl * k`: o `x`. */
const primeiro = (t: string) => new RegExp(`^\\s*(${NOME})\\s*(?:[+-][^,]*)?$`, 'u').exec(t)?.[1];

/** Os pares de nomes que dizem uma casa de uma tabela, e os que levam até eles. */
function acharPares(partes: Map<string, { params: string[]; corpo: string }>): Par[] {
  const pares: Par[] = [];
  const por = (p: Par) => {
    if (p.l !== p.c && !pares.some((o) => o.funcao === p.funcao && o.tabela === p.tabela && o.l === p.l && o.c === p.c)) pares.push(p);
  };
  for (const [funcao, { corpo }] of partes)
    for (const [, tabela, a, b] of corpo.matchAll(new RegExp(`(${NOME})\\[([^[\\]]+)\\]\\[([^[\\]]+)\\]`, 'gu'))) {
      const [l, c] = [primeiro(a), primeiro(b)];
      if (l && c) por({ funcao, tabela, l, c, leva: l !== a.trim() || c !== b.trim() });
    }
  // quem chama passa a casa a uma função que a lê
  for (let k = 0; k < pares.length && k < 60; k++) {
    const p = pares[k];
    const f = partes.get(p.funcao);
    const [i, j] = [f?.params.indexOf(p.l) ?? -1, f?.params.indexOf(p.c) ?? -1];
    if (!p.funcao || i < 0 || j < 0) continue;
    for (const [funcao, { corpo }] of partes)
      for (const [, args] of corpo.matchAll(new RegExp(`(?<![\\p{L}\\d_])${p.funcao}\\(([^()]*)\\)`, 'gu'))) {
        const xs = args.split(',');
        const [l, c] = [primeiro(xs[i] ?? ''), primeiro(xs[j] ?? '')];
        if (l && c && funcao !== p.funcao) por({ funcao, tabela: p.tabela, l, c, leva: true });
      }
  }
  // `linha, coluna = nl, nc`, `nl = linha + dl` ou `l == linha`: o par que dá os índices, ou que os recebe
  for (const p of pares.slice()) {
    const { corpo } = partes.get(p.funcao)!;
    const parentes = (x: string) => {
      const r = new Set<string>();
      for (const [, a, b] of corpo.matchAll(new RegExp(`(?<![\\p{L}\\d_.\\]]|,\\s*)(${NOME})\\s*={1,2}\\s*(${NOME})(?![\\p{L}\\d_(.[]|\\s*,)`, 'gu'))) if (a === x || b === x) r.add(a === x ? b : a);
      return r;
    };
    const [dl, dc] = [parentes(p.l), parentes(p.c)];
    for (const [, as, bs] of corpo.matchAll(new RegExp(`(?<![\\p{L}\\d_])(${NOME}(?:\\s*,\\s*${NOME})+)\\s*=\\s*([^;{}=]+);`, 'gu'))) {
      const [xs, ys] = [as.split(','), bs.split(',')].map((t) => t.map((x) => x.trim()));
      xs.forEach((x, i) => {
        if (ys[i] === p.l || (x === p.l && primeiro(ys[i] ?? ''))) dl.add(x === p.l ? primeiro(ys[i])! : x);
        if (ys[i] === p.c || (x === p.c && primeiro(ys[i] ?? ''))) dc.add(x === p.c ? primeiro(ys[i])! : x);
      });
    }
    // um par só: com mais de um parente, não se sabe quem anda com quem
    const livre = (s: Set<string>) => [...s].filter((x) => x !== p.l && x !== p.c && x !== 'verdadeiro' && x !== 'falso' && x !== 'nulo');
    const [ls, cs] = [livre(dl), livre(dc)];
    // `m[p][c]` com `p = c`: quem já é linha nesta tabela não vira coluna dela, nem o contrário
    const nela = pares.filter((x) => x.tabela === p.tabela && !x.leva);
    const trocado = (x: string, eixo: 'l' | 'c') => nela.some((o) => o[eixo === 'l' ? 'c' : 'l'] === x) && !nela.some((o) => o[eixo] === x);
    if (ls.length === 1 && cs.length === 1 && !trocado(ls[0], 'l') && !trocado(cs[0], 'c')) por({ funcao: p.funcao, tabela: p.tabela, l: ls[0], c: cs[0], leva: true });
  }
  return pares;
}

/** Os objetos que guardam uma casa: `grade[atual.l][atual.c]`. */
const comCampos = (codigo: string) => [...codigo.matchAll(new RegExp(`(${NOME})\\[(${NOME})[!?]?\\.(${NOME})\\]\\[(${NOME})[!?]?\\.(${NOME})\\]`, 'gu'))].filter((m) => m[2] === m[4]).map((m) => ({ tabela: m[1], de: m[2], l: m[3], c: m[5] }));

/**
 * O vetor lido por uma conta de dois números, `v[casa(i, j)]`: cada casa já
 * usada fica com o par dela escrito embaixo. Vale o par da última chamada, a
 * que fez a conta: `casa(0, 2)` que chama `casa(2, 0)` fala da casa 2,0.
 */
function porContaDeDois(passos: Passo[], codigo: string, partes: Map<string, { params: string[]; corpo: string }>) {
  const usos = [...codigo.matchAll(new RegExp(`(${NOME})\\[(${NOME})\\(([^()[\\]]*,[^()[\\]]*)\\)\\]`, 'gu'))].filter((m) => partes.get(m[2])?.params.length === 2);
  if (!usos.length) return;
  const pares = new Map<number, Map<number, string>>();
  let feita: { funcao: string; par: string } | null = null;
  for (const p of passos) {
    const topo = p.quadros[p.quadros.length - 1];
    const nome = p.quadros.length > 1 ? topo.funcao.split('.').pop()! : '';
    const params = usos.some((m) => m[2] === nome) ? partes.get(nome)!.params : null;
    if (params) {
      const ns = params.map((x) => inteiro(topo.variaveis.find((v) => v.nome === x)?.valor));
      feita = ns.every(Number.isInteger) ? { funcao: nome, par: ns.join(',') } : null;
    }
    p.desenhos = p.desenhos.map((d) => {
      if (d.forma !== 'vetor') return d;
      const uso = usos.find((m) => doCodigo(d, m[1]) && m[2] === feita?.funcao);
      const casas = [...(d.marcas?.lidas ?? []), ...(d.marcas?.escritas ?? [])];
      if (uso && !params && casas.length === 1 && casas[0][0] === casas[0][1]) (pares.get(d.id) ?? pares.set(d.id, new Map()).get(d.id)!).set(casas[0][0], feita!.par);
      const ps = pares.get(d.id);
      const n = p.montao[String(d.id)]?.itens?.length ?? 0;
      if (!ps) return d;
      const ja = d.apontados ?? [];
      const novos = [...ps].filter(([k, par]) => k < n && !ja.some((a) => a.nome.endsWith(`(${par.replace(',', ', ')})`)));
      return { ...d, apontados: [...ja, ...novos.map(([k, par]): Apontado => ({ nome: par, eixo: 0, valor: k, longe: true }))] };
    });
    // a leitura gasta a conta: a próxima casa é de outro par
    if (!params && p.desenhos.some((d) => usos.some((m) => doCodigo(d, m[1])) && (d.marcas?.lidas.length || d.marcas?.escritas.length))) feita = null;
  }
}

export function porPosicoes(passos: Passo[], codigo: string) {
  const semTextos = codigo.replace(/"(?:[^"\\]|\\.)*"/g, '""').replace(/\/\/.*$/gm, '');
  if (/\[[^[\]]*\([^()]*,[^()]*\)\]/.test(semTextos)) porContaDeDois(passos, semTextos, pedacos(semTextos));
  if (!passos.some((p) => p.desenhos.some((d) => d.forma === 'matriz' && d.grade))) return;
  const limpo = semTextos;
  const partes = pedacos(limpo);
  const todos = acharPares(partes);
  const pares = todos.filter((p) => p.leva);
  // `anda(l + 1, c)` dentro de `anda`, que lê `mapa[l][c]`: cada chamada aberta está numa casa
  const descem = todos.filter((x) => {
    const f = partes.get(x.funcao);
    return !!x.funcao && !!f?.params.includes(x.l) && f.params.includes(x.c) && new RegExp(`(?<![\\p{L}\\d_])${x.funcao}\\s*\\(`, 'u').test(f.corpo);
  });
  const objetos = comCampos(limpo);
  // `casa = l * largura + c`, com a linha e a coluna lidas na tabela
  const inteiros = [...limpo.matchAll(new RegExp(`(${NOME})\\s*=\\s*(${NOME})\\s*\\*\\s*(${NOME}|\\d+)\\s*\\+\\s*(${NOME})\\s*;`, 'gu'))].map((m) => ({ nome: m[1], l: m[2], larg: m[3], c: m[4] }));
  const deNumero = acharPares(partes).flatMap((p) => inteiros.filter((x) => x.l === p.l && x.c === p.c).map((x) => ({ tabela: p.tabela, nome: x.nome })));
  const usam = (t: string, nome: string) => new RegExp(`(?<![\\p{L}\\d_])(${NOME})(?:\\[\\s*${nome}\\s*\\]|\\.cont[eé]m(?:Chave)?\\(\\s*${nome}\\s*\\))`, 'gu')[Symbol.matchAll](t);
  const chaves = new Map(deNumero.map((x) => [x.tabela, new Set([...usam(limpo, x.nome)].map((m) => m[1]))]));
  const andam = new Set([...limpo.matchAll(new RegExp(`(?<![\\p{L}\\d_.])(${NOME})\\s*=\\s*(${NOME})[!?]?\\.${NOME}[!?]?\\s*;`, 'gu'))].filter((m) => m[1] === m[2]).map((m) => m[1]));
  const letras = new Map<number, { de: string; casas: Map<number, [number, number]> }>();
  const rotas = new Map<string, { casas: [number, number][]; antes?: number }>();

  let anterior: Passo | undefined;
  for (const p of passos) {
    const topo = p.quadros[p.quadros.length - 1];
    const funcao = p.quadros.length > 1 ? (topo?.funcao.split('.').pop() ?? '') : '';
    const deles = p.quadros.length > 1 ? new Set(recebidas(topo).map((v) => v.nome)) : new Set<string>();
    const vs = variaveisDe(p);
    const valor = (n: string) => vs.find((v) => v.nome === n)?.valor;
    p.desenhos = p.desenhos.map((d) => {
      if (d.forma !== 'matriz' || !d.grade || d.espera) return d;
      const linhas = d.grade.map((id) => p.montao[String(id)]?.itens?.length ?? 0);
      const cabe = (l: number, c: number) => Number.isInteger(l) && Number.isInteger(c) && l >= 0 && l < linhas.length && c >= 0 && c < linhas[l];
      const apontados: Apontado[] = [];
      const por = (nl: string, nc: string, l: number, c: number) => {
        const ja = [...(d.apontados ?? []), ...apontados];
        if (!cabe(l, c) || ja.some((a) => a.nome === nl && a.eixo === 0) || ja.some((a) => a.nome === nc && a.eixo === 1)) return;
        apontados.push({ nome: nl, eixo: 0, valor: l, longe: true }, { nome: nc, eixo: 1, valor: c, longe: true });
      };
      for (const x of pares) {
        if (!doCodigo(d, x.tabela)) continue;
        // o de fora das funções também vale dentro delas, se nenhuma variável de lá tem o nome dele
        if (x.funcao !== funcao && (x.funcao || deles.has(x.l) || deles.has(x.c))) continue;
        por(x.l, x.c, inteiro(valor(x.l)), inteiro(valor(x.c)));
      }
      const passadas: number[][] = [];
      /** Os objetos que estão numa casa, com um nome só para cada um. */
      const ocupam = new Map<number, { nome: string; l: number; c: number }>();
      let ditos = d.apontados ?? [];
      const com = objetos.filter((x) => doCodigo(d, x.tabela));
      if (com.length)
        for (const v of [...vs].sort((a, b) => Number(a.nome === 'isto') - Number(b.nome === 'isto'))) {
          const o = ehRef(v.valor) ? p.montao[String(v.valor.ref)] : undefined;
          const x = o?.campos && com.find((y) => y.l in o.campos! && y.c in o.campos!);
          if (!x) continue;
          const [l, c] = [inteiro(o!.campos![x.l]), inteiro(o!.campos![x.c])];
          // `isto` e os campos dele são outros nomes de quem já está ali
          // `barco.y` já está na borda: `barco` diria a mesma coisa outra vez, e só a casa acende
          if (cabe(l, c) && d.apontados?.some((a) => a.nome.startsWith(`${v.nome}.`))) ocupam.set(v.valor.ref!, { nome: '', l, c });
          else if (cabe(l, c) && (ocupam.get(v.valor.ref!)?.nome ?? 'isto') === 'isto') {
            ocupam.set(v.valor.ref!, { nome: v.nome, l, c });
            const dele = (a: Apontado) => a.nome === (a.eixo ? x.c : x.l) && a.valor === (a.eixo ? c : l) && !variavelSolta(vs, a.nome);
            ditos = ditos.filter((a) => a.nome !== 'isto' && !dele(a));
          }
          // quem volta pelas ligações (`x = x.pai`) deixa o caminho aceso
          if (!andam.has(v.nome) || !cabe(l, c)) continue;
          const k = `${d.id}/${v.nome}`;
          const rota = rotas.get(k) ?? { casas: [] };
          rotas.set(k, rota);
          if (rota.antes !== v.valor.ref) rota.casas = [...rota.casas, [l, c]];
          rota.antes = v.valor.ref!;
        }
      // o caminho das chamadas abertas, num mapa: numa tabela de contas a casa acesa quer dizer que já tem valor
      const aberta = (x: Desenho) => descem.find((y) => doCodigo(x, y.tabela) && p.quadros.some((q) => q.funcao.split('.').pop() === y.funcao));
      const serve = ehMapa(d, p) || (ehMapa(d, p, true) && !p.desenhos.some((x) => x.forma === 'matriz' && x.grade && ehMapa(x, p) && aberta(x)));
      const desce = !passadas.length && serve ? aberta(d) : undefined;
      if (desce)
        for (const q of p.quadros) {
          if (q.funcao.split('.').pop() !== desce.funcao) continue;
          const [l, c] = [desce.l, desce.c].map((n) => inteiro(q.variaveis.find((v) => v.nome === n)?.valor));
          if (cabe(l, c)) passadas.push([l, c, c]);
        }
      for (const { nome, l, c } of ocupam.values()) if (nome) por(nome, nome, l, c);
      for (const [k, rota] of rotas) if (k.startsWith(`${d.id}/`) && rota.casas.length > 1) passadas.push(...rota.casas.map(([l, c]) => [l, c, c]));
      // as casas que o programa guarda como um número só: as que já viu e, no fim, as do caminho
      const larg = linhas[0];
      const guardam = [...chaves].filter(([t]) => doCodigo(d, t)).flatMap(([, s]) => [...s]);
      if (guardam.length && linhas.every((n) => n === larg)) {
        const numeros = (xs: Valor[]) => xs.map(inteiro).filter((n) => n >= 0 && n < linhas.length * larg);
        const daBusca = vs.flatMap((v) => {
          const o = ehRef(v.valor) ? p.montao[String(v.valor.ref)] : undefined;
          return o && guardam.includes(v.nome) ? (o.entradas ? numeros(o.entradas.map(([k]) => k)) : o.tipo === 'conjunto' ? numeros(o.itens!) : (o.itens ?? []).flatMap((x, k) => (x.texto === 'verdadeiro' ? [k] : []))) : [];
        });
        // um vetor de casas vizinhas, uma do lado da outra
        const caminho = vs.map((v) => (ehRef(v.valor) && p.montao[String(v.valor.ref)]?.tipo === 'vetor' ? p.montao[String(v.valor.ref)].itens! : [])).find((xs) => {
          const ns = numeros(xs);
          return xs.length > 2 && ns.length === xs.length && ns.every((n, k) => !k || Math.abs(Math.floor(n / larg) - Math.floor(ns[k - 1] / larg)) + Math.abs((n % larg) - (ns[k - 1] % larg)) === 1);
        });
        for (const n of caminho ? numeros(caminho) : daBusca) passadas.push([Math.floor(n / larg), n % larg, n % larg]);
      }
      // a palavra que casa com as casas: a letra `k` dela fica acesa junto com a casa em que foi achada
      const achadas = palavraEm(p, anterior, d, letras);
      for (const [l, c] of achadas) passadas.push([l, c, c]);
      if (!apontados.length && !passadas.length && !ocupam.size) return d;
      const daLinha = d.marcas ?? { lidas: [], escritas: [], passadas: [], linhas: [] };
      // com o caminho na tela, uma casa só olhada pareceria parte dele
      const marcas = desce ? { ...daLinha, passadas: [] } : daLinha;
      return { ...d, ...(ocupam.size ? { ocupadas: [...ocupam.values()].map(({ l, c }): [number, number] => [l, c]) } : {}), ...(apontados.length || ditos !== d.apontados ? { apontados: [...ditos, ...apontados] } : {}), ...(passadas.length ? { marcas: { ...marcas, passadas: [...marcas.passadas, ...passadas] } } : {}) };
    });
    anterior = p;
  }
}

/** `sopa[y][x] == w[k]`: as casas do quadro que já casaram com as letras 0 a `k` do texto. */
function palavraEm(p: Passo, antes: Passo | undefined, d: Desenho, letras: Map<number, { de: string; casas: Map<number, [number, number]> }>): [number, number][] {
  const nomes = d.nomes.map((n) => n.split('.').pop()!);
  const daqui = (o?: OperandoLido) => (o && nomes.some((n) => o.texto.startsWith(`${n}[`)) ? /\[(\d+)\]\[(\d+)\]$/.exec(o.com ?? o.texto) : null);
  const doTexto = (o?: OperandoLido) => {
    const m = o && !daqui(o) ? /^([^[\]]+)\[(\d+)\]$/.exec(o.com ?? o.texto) : null;
    const v = m && [antes, p].flatMap((x) => (x ? variaveisDe(x) : [])).find((x) => x.nome === m[1])?.valor;
    return m && v?.tipo === 'texto' ? { de: `${m[1]}=${v.texto}`, k: Number(m[2]) } : null;
  };
  for (const c of p.contas ?? [])
    for (const q of c.perguntas ?? []) {
      if (q.op !== '==' && q.op !== '!=') continue;
      const [casa, letra] = daqui(q.esq) ? [daqui(q.esq), doTexto(q.dir)] : [daqui(q.dir), doTexto(q.esq)];
      if (!casa || !letra) continue;
      let s = letras.get(d.id);
      if (!s || s.de !== letra.de) letras.set(d.id, (s = { de: letra.de, casas: new Map() }));
      const igual = q.op === '==' ? q.sim : !q.sim;
      s.casas = new Map([...s.casas].filter(([k]) => k < letra.k));
      if (igual) s.casas.set(letra.k, [Number(casa[1]), Number(casa[2])]);
    }
  const s = letras.get(d.id);
  // a palavra mudou, ou a função que a procurava acabou
  if (!s || !variaveisDe(p).some((v) => v.valor.tipo === 'texto' && s.de === `${v.nome}=${v.valor.texto}`)) return [];
  return [...s.casas.values()];
}
