// O que a cena abre em casas além do que o programa guarda num vetor: o mapa
// feito de textos, que vira um quadro de letras, e a lista escrita no próprio
// `para cada`, que nenhuma variável segura.
import { soltosDe } from './cartoes';
import { resumo } from '../paineis/usosDaGrade';
import { recursaoEm, ehRef, variaveisDe, type Apontado, type Desenho, type Passo, type Valor } from './rastro';

const separar = new Intl.Segmenter('pt-BR', { granularity: 'grapheme' });
const separados = new Map<string, string[]>();
/** As letras de um texto, como o programa as conta. */
export function letrasDe(t: string): string[] {
  let xs = separados.get(t);
  if (!xs) {
    if (separados.size > 500) separados.clear();
    // eslint-disable-next-line no-control-regex
    separados.set(t, (xs = /^[\x20-\x7e]*$/.test(t) ? [...t] : [...separar.segment(t)].map((x) => x.segment)));
  }
  return xs;
}

const semAspas = (t: string) => t.replace(/^"([\s\S]*)"$/, '$1');

/** Os números do que só existe na cena começam longe dos do programa. */
const DAS_LINHAS = 6e8;
const DOS_REGISTROS = 7e8;
const DAS_LISTAS = 5e8;
type Caixa = Passo['montao'][string];

/** As linhas do quadro, quando os textos ainda têm todos o mesmo tamanho. */
function linhasDoQuadro(o: Caixa | undefined): string[] | null {
  const ts = (o?.itens ?? []).map((v) => (v.tipo === 'texto' ? /^"([^"\\]*)"$/.exec(v.texto ?? '')?.[1] : undefined));
  if (!ts.length || ts.some((t) => t === undefined)) return null;
  const n = letrasDe(ts[0]!).length;
  return n > 1 && ts.length <= 60 && ts.every((t) => letrasDe(t!).length === n) ? (ts as string[]) : null;
}

/** Um vetor de textos lido como linha e coluna é um quadro de letras do começo ao fim, com as linhas uma embaixo da outra. */
function abrirQuadros(passos: Passo[]) {
  const quadros = new Set(passos.flatMap((p) => p.desenhos.filter((d) => d.letreiro).map((d) => d.id)));
  if (!quadros.size) return;
  const guardadas = new Map<string, Caixa>();
  const linha = (t: string): Caixa => {
    let o = guardadas.get(t);
    if (!o) guardadas.set(t, (o = { tipo: 'vetor', itens: letrasDe(t).map((l): Valor => ({ tipo: 'texto', texto: l })) } as Caixa));
    return o;
  };
  for (const p of passos)
    p.desenhos = p.desenhos.map((d): Desenho => {
      const ts = quadros.has(d.id) && d.forma === 'vetor' ? linhasDoQuadro(p.montao[String(d.id)]) : null;
      if (!ts) return d;
      const grade = ts.map((t, l) => {
        const id = DAS_LINHAS + d.id * 100 + l;
        p.montao[String(id)] = linha(t);
        return id;
      });
      const inteiras = (xs: number[][] | undefined) => (xs ?? []).flatMap(([de, ate]) => Array.from({ length: ate - de + 1 }, (_, i) => [de + i, 0, letrasDe(ts[de + i] ?? '').length - 1]));
      // a linha comparada inteira acende inteira; a de que se leu uma letra, só na letra
      const letras = d.letreiro?.lidas ?? [];
      const lidas = [...letras, ...inteiras(d.marcas?.lidas).filter(([l]) => !letras.some((x) => x[0] === l))];
      return { ...d, forma: 'matriz', grade, trecho: undefined, marcas: { lidas, escritas: inteiras(d.marcas?.escritas), passadas: d.letreiro?.passadas ?? [], linhas: [] }, letreiro: d.letreiro ?? { lidas: [], passadas: [] } };
    });
}

/** `para cada x em [3, 1, 2]`: a lista fica na tela enquanto o laço roda. */
function abrirListas(passos: Passo[]) {
  if (!passos.some((p) => p.listas)) return;
  // numa recursão sem mais nada na tela, quem conta a história são os andares das chamadas
  const recursao = passos.some(recursaoEm);
  if (recursao && !passos.some((p) => p.desenhos.length || soltosDe(p).length)) return;
  const guardadas = new Map<string, Caixa>();
  for (const p of passos)
    for (const [i, x] of (p.listas ?? []).entries()) {
      // numa recursão o mesmo laço está aberto em várias chamadas, e a lista é uma só: vale a de dentro
      if (p.listas!.some((o, k) => k > i && o.laco === x.laco)) continue;
      const id = DAS_LISTAS + x.laco;
      const chave = `${id}/${x.itens.map((v) => v.texto).join()}`;
      if (!guardadas.has(chave)) guardadas.set(chave, { tipo: 'vetor', itens: x.itens } as Caixa);
      p.montao[String(id)] = guardadas.get(chave)!;
      p.desenhos = [
        ...p.desenhos,
        { id, forma: 'vetor', nomes: [], rotulo: `para cada ${x.nome}`, lista: true, grade: [], espera: x.espera, marcas: { lidas: [], escritas: [], passadas: x.onde ? [[0, x.onde - 1]] : [], linhas: [] }, apontados: [{ nome: x.nome, eixo: 0, valor: x.onde, item: true }] },
      ];
    }
}

/** Quem só limita outro índice e às vezes passa longe do vetor (`i` como número da linha, com `v[j]`) não aponta nunca: melhor uma caixa parada do que um nome que entra e sai. */
function soQuemCabe(passos: Passo[]) {
  const longe = new Set<string>();
  const passaDe = (p: Passo, d: Desenho) => (d.apontados ?? []).filter((a) => a.limite && a.eixo === 0 && d.forma !== 'dicionário' && (a.valor < -1 || a.valor > (d.forma === 'matriz' ? d.grade!.length : (p.montao[String(d.id)]?.itens?.length ?? Infinity))));
  for (const p of passos) for (const d of p.desenhos) for (const a of passaDe(p, d)) longe.add(`${d.id}/${a.nome}`);
  if (longe.size) for (const p of passos) p.desenhos = p.desenhos.map((d) => (d.apontados?.some((a) => longe.has(`${d.id}/${a.nome}`)) ? { ...d, apontados: d.apontados.filter((a) => !longe.has(`${d.id}/${a.nome}`)) } : d));
}

/** O que um mapa desenhado com letras usa para dizer que ali não há nada. */
const VAZIOS = new Set(['', ' ', '.', '-', '_', '·', '~']);
const chaos = new WeakMap<Desenho, Set<string> | null>();
/**
 * Num mapa feito de letras, o que é chão: ele fica raso, e as paredes ou as
 * peças ficam de pé. Quem diz é a beira do mapa: se ela é quase toda de um
 * sinal (`#`), ele é a parede e o resto é chão; se ela está vazia, o vazio é o
 * chão. Uma sopa de letras não tem nem um nem outro.
 */
export function chaoDe(d: Desenho, p: Passo): Set<string> | null {
  let r = chaos.get(d);
  if (r !== undefined) return r;
  r = null;
  const linhas = (d.grade ?? []).map((l) => (p.montao[String(l)]?.itens ?? []).map((v) => (v.tipo === 'caractere' ? (v.texto ?? '').slice(1, -1) : v.tipo === 'texto' ? semAspas(v.texto ?? '') : '\0')));
  const colunas = linhas[0]?.length ?? 0;
  if (d.forma === 'matriz' && linhas.length > 2 && colunas > 2 && linhas.every((l) => l.length === colunas && l.every((x) => x !== '\0' && [...x].length < 2))) {
    const todas = new Set(linhas.flat());
    const vezes = new Map<string, number>();
    linhas.forEach((l, i) => l.forEach((x, j) => (i % (linhas.length - 1) === 0 || j % (colunas - 1) === 0) && vezes.set(x, (vezes.get(x) ?? 0) + 1)));
    const [beira, quantas] = [...vezes].sort((a, b) => b[1] - a[1])[0];
    const total = 2 * (linhas.length + colunas) - 4;
    const temVazio = [...todas].some((x) => VAZIOS.has(x));
    if (VAZIOS.has(beira)) r = new Set([beira]);
    else if (temVazio && quantas > total / 2 && !/[\p{L}\d]/u.test(beira)) r = new Set([...todas].filter((x) => x !== beira));
  }
  chaos.set(d, r);
  return r;
}
/** O valor de uma casa do mapa, como `chaoDe` o conhece. */
export const letraDoMapa = (v: Valor) => (v.tipo === 'caractere' ? (v.texto ?? '').slice(1, -1) : semAspas(v.texto ?? ''));

type Marcas = NonNullable<Desenho['marcas']>;
/** Mais do que isto não cabe na tela com letra que se leia. */
const [LINHAS, COLUNAS] = [24, 12];
const semMarcas = (): Marcas => ({ lidas: [], escritas: [], passadas: [], linhas: [] });
/** As linhas `[de, até]` de uma coleção, uma por uma. */
const cadaUma = (xs: number[][] | undefined) => (xs ?? []).flatMap(([de, ate]) => Array.from({ length: ate - de + 1 }, (_, i) => de + i));

/**
 * O dicionário em que cada chave guarda um vetor, ou outro dicionário com quase
 * as mesmas chaves, é uma tabela: a chave dá nome à linha, e cada valor tem a
 * casa dele. Vale para o programa inteiro ou para nenhum passo.
 */
function abrirDicionarios(passos: Passo[]) {
  interface Visto { listas: boolean; pares: boolean; fichas: boolean; linhas: number; colunas: number; cheias: number; chaves: string[] }
  const vistos = new Map<number, Visto>();
  const olhados = new Set<string>();
  for (const p of passos)
    for (const d of p.desenhos) {
      const xs = d.forma === 'dicionário' && !d.cena && !d.rede ? p.montao[String(d.id)]?.entradas : undefined;
      if (!xs) continue;
      const v = vistos.get(d.id) ?? { listas: true, pares: true, fichas: false, linhas: 0, colunas: 0, cheias: 0, chaves: [] };
      vistos.set(d.id, v);
      if (!xs.length || (!v.listas && !v.pares)) continue;
      v.listas &&= !!d.abre;
      const dentro = xs.map(([, x]) => (ehRef(x) ? p.montao[String(x.ref)] : undefined));
      v.pares &&= dentro.every((o) => !!o?.entradas && o.entradas.every(([k, x]) => !ehRef(k) && !ehRef(x)));
      v.linhas = Math.max(v.linhas, xs.length);
      v.fichas ||= dentro.some((o) => o?.itens?.some((x) => ehRef(x) && (p.montao[String(x.ref)]?.campos || p.montao[String(x.ref)]?.tipo === 'vetor')));
      if (v.listas) v.colunas = Math.max(v.colunas, ...dentro.map((o) => o?.itens?.length ?? 0));
      if (!v.pares) continue;
      const assim = `${d.id}/${dentro.map((o) => o!.entradas!.map(([k]) => k.texto).join()).join('/')}`;
      if (olhados.has(assim)) continue;
      olhados.add(assim);
      for (const o of dentro) for (const [k] of o!.entradas!) if (!v.chaves.includes(k.texto!)) v.chaves.push(k.texto!);
      v.cheias = Math.max(v.cheias, dentro.reduce((n, o) => n + o!.entradas!.length, 0) / (xs.length * v.chaves.length));
    }
  const abertos = new Map<number, 'listas' | 'pares'>();
  for (const [id, v] of vistos) {
    if (!v.linhas || v.linhas > LINHAS) continue;
    if (v.listas && (v.colunas > 1 || (v.fichas && v.colunas)) && v.colunas <= (v.fichas ? 6 : COLUNAS)) abertos.set(id, 'listas');
    else if (v.pares && !v.listas && v.linhas > 1 && v.chaves.length > 1 && v.chaves.length <= 8 && v.cheias > 0.5) abertos.set(id, 'pares');
  }
  if (!abertos.size) return;
  const nada: Valor = { tipo: 'vazio', texto: '' };
  for (const p of passos) {
    const naMao = new Set<number>();
    p.desenhos = p.desenhos.map((d): Desenho => {
      const como = d.forma === 'dicionário' && !d.cena ? abertos.get(d.id) : undefined;
      const xs = p.montao[String(d.id)]?.entradas;
      if (!como || !xs) return d;
      const chavesDasLinhas = xs.map(([k]) => semAspas(resumo(k, p.montao)));
      const daChave: Apontado[] = (d.apontados ?? []).filter((a) => a.valor >= 0);
      const inteiras = cadaUma(d.marcas?.lidas);
      if (como === 'listas') {
        const { grade: guardadas, marcas, apontados } = d.abre ?? { grade: [], marcas: semMarcas(), apontados: [] };
        const grade = vistos.get(d.id)!.fichas ? guardadas.map((l, i) => linhaDeFichas(p, l, DOS_REGISTROS + d.id * 100 + i)) : guardadas;
        const mexidas = new Set([...marcas.lidas, ...marcas.escritas].map(([l]) => l));
        const todos = [...daChave, ...apontados.filter((a) => a.eixo || !daChave.some((b) => b.nome === a.nome))];
        // `para cada c em pagina`: a variável que segura um objeto da tabela diz a casa dele
        if (vistos.get(d.id)!.fichas)
          for (const v of variaveisDe(p)) {
            const l = ehRef(v.valor) ? guardadas.findIndex((g) => p.montao[String(g)]?.itens?.some((x) => x.ref === v.valor.ref)) : -1;
            if (l < 0 || todos.some((a) => a.nome === v.nome)) continue;
            todos.push({ nome: v.nome, eixo: 0, valor: l }, { nome: v.nome, eixo: 1, valor: p.montao[String(guardadas[l])].itens!.findIndex((x) => x.ref === v.valor.ref) });
          }
        // `baldes[b][i]`: com a linha sabida, o outro índice diz a casa dela
        const naLinha = daChave.length === 1 ? (p.montao[String(grade[daChave[0].valor])]?.itens?.length ?? -1) : -1;
        const daqui = new Set((d.nomes[0] && p.usos?.[`${d.nomes[0].split('.').pop()}[][]`]) || []);
        for (const v of naLinha < 0 ? [] : variaveisDe(p)) {
          const n = v.valor.tipo === 'inteiro' ? Number(v.valor.texto) : -1;
          if (n >= 0 && n <= naLinha && daqui.has(v.nome) && !todos.some((a) => a.nome === v.nome)) todos.push({ nome: v.nome, eixo: 1, valor: n });
        }
        return { ...d, forma: 'matriz', inteiro: d, grade, chavesDasLinhas, fichas: vistos.get(d.id)!.fichas ? guardadas : undefined, marcas: { ...marcas, linhas: inteiras.filter((l) => !mexidas.has(l)) }, apontados: todos };
      }
      const { chaves } = vistos.get(d.id)!;
      const marcas = semMarcas();
      const grade = xs.map(([, x], l) => {
        const deles = p.montao[String(x.ref)]?.entradas ?? [];
        const id = DOS_REGISTROS + d.id * 100 + l;
        p.montao[String(id)] = { tipo: 'vetor', itens: chaves.map((c) => deles.find(([k]) => k.texto === c)?.[1] ?? nada) } as Caixa;
        const feito = d.dentro?.find(([i]) => i === x.ref)?.[1];
        for (const q of ['lidas', 'escritas', 'passadas'] as const) for (const i of cadaUma(feito?.[q])) if (deles[i]) marcas[q].push([l, chaves.indexOf(deles[i][0].texto!), chaves.indexOf(deles[i][0].texto!)]);
        return id;
      });
      // `materias = notas[aluno]`: a linha que tem nome não aparece outra vez como um dicionário solto
      const apontados = [...daChave];
      for (const x of p.desenhos) {
        const l = x.forma === 'dicionário' && !x.cena ? xs.findIndex(([, v]) => v.ref === x.id) : -1;
        if (l < 0) continue;
        naMao.add(x.id);
        for (const nome of x.nomes) if (!/[.[]/.test(nome) && !apontados.some((a) => a.nome === nome)) apontados.push({ nome, eixo: 0, valor: l });
        const deles = p.montao[String(x.id)]?.entradas ?? [];
        for (const a of x.apontados ?? []) if (deles[a.valor]) apontados.push({ ...a, eixo: 1, valor: chaves.indexOf(deles[a.valor][0].texto!) });
      }
      const mexidas = new Set([...marcas.lidas, ...marcas.escritas].map(([l]) => l));
      marcas.linhas = inteiras.filter((l) => !mexidas.has(l));
      return { ...d, forma: 'matriz', inteiro: d, grade, chavesDasLinhas, chavesDasColunas: chaves.map(semAspas), marcas, apontados };
    });
    if (naMao.size) p.desenhos = p.desenhos.filter((d) => !naMao.has(d.id));
  }
}

/** A linha de uma tabela que guarda objetos: cada casa tem o que ele guarda, `Ana 5550-2000`. O objeto já está ali, e não ganha outro cartão. */
function linhaDeFichas(p: Passo, linha: number, id: number): number {
  const itens = (p.montao[String(linha)]?.itens ?? []).map((v): Valor => {
    const dentro = ehRef(v) ? p.montao[String(v.ref)] : undefined;
    // uma lista dentro da lista é um item só: `Iris Joca Kely`
    if (dentro?.tipo === 'vetor') return { tipo: 'ficha', texto: dentro.itens!.map((x) => semAspas(x.texto ?? '')).join(' ') || '[]' };
    const campos = dentro?.campos;
    if (!campos) return v;
    p.cobertas = [...(p.cobertas ?? []), v.ref!];
    const texto = Object.values(campos).flatMap((x) => (ehRef(x) ? (p.montao[String(x.ref)]?.itens ?? []) : [x])).filter((x) => x.tipo !== 'nulo').map((x) => semAspas(x.texto ?? '')).join(' ');
    return { tipo: 'ficha', texto };
  });
  p.montao[String(id)] = { tipo: 'vetor', itens } as Caixa;
  return id;
}

/** As partes de uma tupla, com as de outra que estiver dentro dela no lugar: `("seg", (9, 10))` tem três. */
function partesDe(p: Passo, x: Valor): Valor[] | null {
  const o = ehRef(x) ? p.montao[String(x.ref)] : undefined;
  if (o?.tipo !== 'tupla') return null;
  const r: Valor[] = [];
  for (const y of o.itens!) {
    const dentro = ehRef(y) ? p.montao[String(y.ref)] : undefined;
    if (!ehRef(y)) r.push(y);
    else if (dentro?.tipo === 'tupla' && dentro.itens!.every((z) => !ehRef(z))) r.push(...dentro.itens!);
    else return null;
  }
  return r;
}
/** Um vetor de tuplas compridas, todas com as mesmas partes, é uma tabela: uma linha para cada uma. */
function abrirTuplas(passos: Passo[]) {
  const tamanhos = new Map<number, number>();
  const compridas = new Set<number>();
  for (const p of passos)
    for (const d of p.desenhos) {
      const xs = d.forma === 'vetor' && !d.cena && !d.lista && !d.dobra ? p.montao[String(d.id)]?.itens : undefined;
      if (!xs?.length || tamanhos.get(d.id) === 0) continue;
      const partes = xs.map((x) => partesDe(p, x));
      const n = tamanhos.get(d.id) ?? partes[0]?.length ?? 0;
      const serve = n > 2 && n <= COLUNAS && xs.length <= LINHAS && !d.rede && partes.every((ys) => ys?.length === n);
      tamanhos.set(d.id, serve ? n : 0);
      if (serve && partes.some((ys) => ys!.map((y) => y.texto).join(', ').length > 14)) compridas.add(d.id);
    }
  for (const p of passos)
    p.desenhos = p.desenhos.map((d): Desenho => {
      if (d.forma !== 'vetor' || !tamanhos.get(d.id) || !compridas.has(d.id)) return d;
      const itens = p.montao[String(d.id)]?.itens ?? [];
      const largas = (xs: number[][] | undefined) => cadaUma(xs).map((l) => [l, 0, tamanhos.get(d.id)! - 1]);
      const grade = itens.map((x, l) => {
        if (p.montao[String(x.ref)].itens!.every((y) => !ehRef(y))) return x.ref!;
        const id = DOS_REGISTROS + d.id * 100 + l;
        p.montao[String(id)] = { tipo: 'vetor', itens: partesDe(p, x)! } as Caixa;
        return id;
      });
      return { ...d, forma: 'matriz', inteiro: d, grade, marcas: { lidas: [], escritas: largas(d.marcas?.escritas), passadas: largas(d.marcas?.passadas), linhas: cadaUma(d.marcas?.lidas) } };
    });
}

/** `acima = tab[k]`: a linha da tabela que já está à vista, com os mesmos índices, não aparece outra vez como um vetor solto. */
function soUmaVez(passos: Passo[]) {
  for (const p of passos) {
    const tabelas = p.desenhos.filter((d) => d.forma === 'matriz' && !d.espera && !d.letreiro);
    if (!tabelas.length) continue;
    const some = new Set<number>();
    for (const m of tabelas) {
      const linhas = p.desenhos.filter((d) => {
        const l = d.forma === 'vetor' && !d.lista && !d.trecho ? (m.fichas ?? m.grade)!.indexOf(d.id) : -1;
        return l >= 0 && m.apontados?.some((a) => a.eixo === 0 && a.valor === l && d.nomes.includes(a.nome)) && (d.apontados ?? []).every((a) => m.apontados!.some((b) => b.eixo === 1 && b.nome === a.nome && b.valor === a.valor));
      });
      // duas linhas com um índice cada uma (`a[i]` e `b[j]`): em cima da tabela não se vê de quem é cada um, e eles ficam só nos vetores
      const quem = new Set(linhas.map((d) => (d.apontados ?? []).map((a) => a.nome).sort().join()));
      if (quem.size === 1) for (const d of linhas) some.add(d.id);
      if (quem.size > 1) {
        const deles = new Set(linhas.flatMap((d) => (d.apontados ?? []).map((a) => a.nome)));
        p.desenhos[p.desenhos.indexOf(m)] = { ...m, apontados: m.apontados!.filter((a) => a.eixo === 0 || !deles.has(a.nome)) };
      }
    }
    if (some.size) p.desenhos = p.desenhos.filter((d) => !some.has(d.id));
  }
}

export function prepararCasas(passos: Passo[]) {
  abrirQuadros(passos);
  abrirDicionarios(passos);
  abrirTuplas(passos);
  soUmaVez(passos);
  abrirListas(passos);
  soQuemCabe(passos);
}
