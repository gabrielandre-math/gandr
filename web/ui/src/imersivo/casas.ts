// O que a cena abre em casas além do que o programa guarda num vetor: o mapa
// feito de textos, que vira um quadro de letras, e a lista escrita no próprio
// `para cada`, que nenhuma variável segura.
import { soltosDe } from './cartoes';
import type { Desenho, Passo, Valor } from './rastro';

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

/** Os números do que só existe na cena começam longe dos do programa. */
const DAS_LINHAS = 6e8;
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
  const recursao = passos.some((p) => p.quadros.some((q, i) => i > 1 && q.funcao === p.quadros[i - 1].funcao));
  if (recursao && !passos.some((p) => p.desenhos.length || soltosDe(p).length)) return;
  const topo = (p: Passo) => p.quadros[p.quadros.length - 1];
  // enquanto espera por uma função que tem as próprias estruturas, a lista de quem chamou só tomaria o lugar delas
  const cheias = new Set(passos.filter((p) => p.quadros.length > 1 && (p.letras?.length || p.reta || p.desenhos.some((d) => !d.espera))).map((p) => topo(p).funcao));
  const guardadas = new Map<string, Caixa>();
  for (const p of passos)
    for (const x of p.listas ?? []) {
      if (x.espera && cheias.has(topo(p)?.funcao)) continue;
      const id = DAS_LISTAS + x.laco;
      const chave = `${id}/${x.itens.map((v) => v.texto).join()}`;
      if (!guardadas.has(chave)) guardadas.set(chave, { tipo: 'vetor', itens: x.itens } as Caixa);
      p.montao[String(id)] = guardadas.get(chave)!;
      p.desenhos = [
        ...p.desenhos,
        { id, forma: 'vetor', nomes: [], rotulo: `para cada ${x.nome}`, lista: true, grade: [], espera: x.espera, marcas: { lidas: [], escritas: [], passadas: x.onde ? [[0, x.onde - 1]] : [], linhas: [] }, apontados: [{ nome: x.nome, eixo: 0, valor: x.onde }] },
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

/** `acima = tab[k]`: a linha da tabela que já está à vista, com os mesmos índices, não aparece outra vez como um vetor solto. */
function soUmaVez(passos: Passo[]) {
  for (const p of passos) {
    const tabelas = p.desenhos.filter((d) => d.forma === 'matriz' && !d.espera && !d.letreiro);
    if (!tabelas.length) continue;
    const some = new Set<number>();
    for (const m of tabelas) {
      const linhas = p.desenhos.filter((d) => {
        const l = d.forma === 'vetor' && !d.lista && !d.trecho ? m.grade!.indexOf(d.id) : -1;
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
  soUmaVez(passos);
  abrirListas(passos);
  soQuemCabe(passos);
}
