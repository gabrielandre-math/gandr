// O cenário para qualquer programa: cada estrutura do passo é um bloco, com o
// nome que tem no código, e as variáveis ficam em caixas embaixo. As que o
// núcleo já desenha (pilha, fila, lista, árvore, grafo, tabela...) chegam com
// as peças no lugar; vetor, tupla, conjunto e dicionário são casas; e os
// objetos que ninguém desenha viram cartões ligados por setas.
import { chaveDaCasa, cortar, filhosDe, valorDoObjeto, type Estado } from './acontecimentos';
import { aMaisNaFaixa, saidaNoEspaco, acomodarNomes, fileiras, indicesNaCena, novo, type Arranjo, type Ator, type Atores, type Camera, type Vista } from './arranjo';
import { emPe } from './emPe';
import { andarNosGrafos, noGrafo, type NoGrafo } from './grafo';
import { ehRef, variaveisDe, type Apontado, type Desenho, type Passo, type Peca, type Valor } from './rastro';
import { resumo } from '../paineis/usosDaGrade';

const CASA = 78;
const VAO = 7;
/** Quanto a peça do núcleo, feita para o painel, cresce na tela cheia. */
const CRESCE = 2.15;
/** O mais que uma casa cresce para caber o valor. */
const LARGA = 210;

/** Numa casa, verdadeiro e falso são V e F, a letra vem sem as crases e um objeto se chama pelo texto que guarda (ou pela classe). */
/** O que o desenho do núcleo escreve em cada objeto: a casa que guarda um nó diz qual ele é. */
const nosEscritos = new WeakMap<Passo, Map<string, string>>();
const escritoNoNo = (ref: number, p: Passo) => {
  let m = nosEscritos.get(p);
  if (!m) nosEscritos.set(p, (m = new Map(p.desenhos.flatMap((d) => d.cena?.pecas ?? []).flatMap((q) => (/^o\d+$/.test(q.chave ?? '') && q.texto ? [[q.chave!, q.texto] as [string, string]] : [])))));
  return m.get(`o${ref}`);
};
const naCasa = (v: Valor, p: Passo) => {
  if (v.tipo === 'lógico') return v.texto === 'verdadeiro' ? 'V' : 'F';
  if (v.tipo === 'caractere') return (v.texto ?? '').replace(/^`([^])`$/u, '$1').replace(' ', '␣');
  const o = ehRef(v) ? p.montao[String(v.ref)] : undefined;
  if (!o?.classe || !o.campos) return resumo(v, p.montao);
  const texto = (c: typeof o) => Object.values(c.campos ?? {}).find((x) => x.tipo === 'texto')?.texto;
  // sem um texto dele, vale o do objeto que ele leva: o item se chama pelo produto
  return texto(o) ?? Object.values(o.campos).map((x) => ehRef(x) ? p.montao[String(x.ref)] : undefined).map((c) => (c?.campos ? texto(c) : undefined)).find(Boolean) ?? (ehRef(v) ? escritoNoNo(v.ref, p) : undefined) ?? o.classe.split('.').pop()!;
};
const larguraDe = (letras: number, tam: number) => letras * tam * 0.6;
const num = (n: number) => n.toLocaleString('pt-BR');

interface Bloco {
  w: number;
  h: number;
  /** As variáveis cujo nome o bloco escreve. */
  nomes?: Set<string>;
  por(m: Atores, x: number, y: number): void;
}

/** O maior que cada estrutura fica no trecho: o lugar dela não muda enquanto ela cresce. */
interface Tamanhos {
  itens: Map<number, number>;
  letras: Map<number, number>;
  chaves: Map<number, number>;
  cena: Map<number, [number, number]>;
  ordem: Map<number, number>;
  /** Quantos índices param na mesma casa de uma vez (numa tabela, na mesma coluna). */
  nomes: Map<number, number>;
  /** Os vetores em que algum índice fica uma casa antes da primeira, e os em que fica uma depois da última. */
  antes: Set<number | string>;
  depois: Set<number | string>;
  /** O texto mais comprido de cada variável que se lê letra por letra, e os índices na mesma letra. */
  textos: Map<string, [number, number]>;
  /** As letras do nome mais comprido que anda pelas linhas de uma tabela. */
  linha: Map<number, number>;
  /** As letras do nome da estrutura. */
  titulo: Map<number, number>;
}

/** Em que fileira o nome de cada índice fica, com `naLinha` casas por linha. */
const fileirasEm = (xs: { nome: string; valor: number }[], naLinha: number, passoX: number, total = Infinity) =>
  fileiras(xs.map((a) => ({ nome: a.nome, x: emQueCasa(a.valor, naLinha, total)[0] * passoX + emQueCasa(a.valor, naLinha, total)[1] * 1e5 })), 26);
/** A coluna e a linha de uma posição. A que passa da última casa fica do lado dela, e não na linha de baixo. */
const emQueCasa = (k: number, naLinha: number, total: number): [number, number] =>
  k < 0 ? [k, 0] : k > 0 && k === total && k % naLinha === 0 ? [naLinha, k / naLinha - 1] : [k % naLinha, Math.floor(k / naLinha)];
/** Quantas casas cabem numa linha de vetor. */
function linhaDeCasas(t: Tamanhos, id: number, estreita: boolean) {
  const maximo = t.itens.get(id) || 1;
  const { w, cabe, tam } = tamanhoDaCasa(t.letras.get(id) || 1, estreita ? (maximo > 14 ? 56 : 68) : CASA);
  if (!estreita) return { w, cabe, tam, naLinha: Math.max(2, Math.min(maximo <= 16 ? 16 : 12, Math.floor(1500 / (w + VAO)))) };
  // no telefone, um pouco mais larga quando isso poupa uma linha
  const [a, b] = [560, 650].map((x) => Math.max(2, Math.floor((x + VAO) / (w + VAO))));
  return { w, cabe, tam, naLinha: Math.ceil(maximo / b) < Math.ceil(maximo / a) ? b : a };
}
const letrasNaLinha = (maximo: number, estreita: boolean) => Math.min(maximo, Math.floor((estreita ? 560 : 1300) / 67));

/** Quantas letras de um texto ficam à vista de uma vez. */
const LETRAS = 48;
interface EmLetras {
  nome: string;
  /** As letras à vista, a partir da posição `de`. */
  letras: string[];
  de: number;
  /** Quantas letras o texto inteiro tem. */
  total: number;
  indices: { nome: string; valor: number }[];
  passadas: number[][];
  trecho?: [number, number];
}
/** O que quem chamou a função de agora deixou à vista enquanto espera por ela. */
const daEspera = new WeakMap<Passo, { letras: EmLetras[]; desenhos: Set<number> }>();
/** Os textos que a função de agora lê letra por letra, e os de quem espera por ela. */
const emLetras = (p: Passo): EmLetras[] => [...letrasDaFuncao(p), ...(daEspera.get(p)?.letras ?? [])];

/**
 * Numa função que só faz uma conta, a tabela e os textos de quem espera o
 * resultado continuam na tela, com os índices no lugar. Numa recursão vale só a
 * chamada de agora, senão as metades de cada andar se amontoam.
 */
function anotarEspera(passos: Passo[]) {
  const viam: { letras: EmLetras[]; desenhos: Map<number, Desenho> }[] = [];
  for (const p of passos) {
    const n = p.quadros.length;
    viam.length = Math.min(viam.length, n);
    viam[n - 1] = { letras: letrasDaFuncao(p), desenhos: new Map(p.desenhos.filter((d) => !d.espera).map((d) => [d.id, d])) };
    if (n < 2) continue;
    const nomes = new Set(variaveisDe(p).map((v) => v.nome));
    const funcoes = new Set([p.quadros[n - 1].funcao]);
    const [letras, quais]: [EmLetras[], Map<number, Desenho>] = [[], new Map()];
    for (let k = n - 2; k >= 0; k--) {
      if (funcoes.has(p.quadros[k].funcao)) continue;
      funcoes.add(p.quadros[k].funcao);
      for (const x of viam[k]?.letras ?? [])
        if (!nomes.has(x.nome)) {
          letras.push({ ...x, indices: x.indices.filter((i) => !nomes.has(i.nome)) });
          nomes.add(x.nome);
        }
      for (const [id, d] of viam[k]?.desenhos ?? []) if (!quais.has(id)) quais.set(id, d);
    }
    for (const [i, d] of p.desenhos.entries()) {
      const antes = d.espera ? quais.get(d.id) : undefined;
      if (antes && !d.apontados?.length) p.desenhos[i] = { ...d, apontados: antes.apontados?.filter((a) => !nomes.has(a.nome)) };
    }
    daEspera.set(p, { letras, desenhos: new Set(quais.keys()) });
  }
}

const separar = new Intl.Segmenter('pt-BR', { granularity: 'grapheme' });
const separados = new Map<string, string[]>();
/** As letras de um texto, como o programa as conta. */
function letrasDe(t: string): string[] {
  let xs = separados.get(t);
  if (!xs) {
    if (separados.size > 500) separados.clear();
    // eslint-disable-next-line no-control-regex
    separados.set(t, (xs = /^[\x20-\x7e]*$/.test(t) ? [...t] : [...separar.segment(t)].map((x) => x.segment)));
  }
  return xs;
}
/** O texto que `nome` guarda no passo: `t`, `isto.frase`. */
function textoDe(p: Passo, nome: string): string | null {
  const [raiz, ...campos] = nome.split('.');
  let v: Valor | undefined = variaveisDe(p).find((x) => x.nome === raiz)?.valor;
  for (const c of campos) v = ehRef(v) ? p.montao[String(v.ref)]?.campos?.[c] : undefined;
  return v?.tipo === 'texto' ? (v.texto ?? '').replace(/^"([\s\S]*)"$/, '$1') : null;
}

/** Os textos que a função de agora lê letra por letra. */
function letrasDaFuncao(p: Passo): EmLetras[] {
  return (p.letras ?? []).flatMap((x) => {
    const todas = letrasDe(textoDe(p, x.nome) ?? '');
    // um texto cortado ou com sinais escritos de outro jeito não tem as posições certas
    if (!todas.length || todas.length !== x.total) return [];
    const [de, ate] = janela({ marcas: { escritas: [], linhas: [], ...x.marcas }, apontados: x.apontados }, 0, todas.length, LETRAS);
    return [{ nome: x.nome, letras: todas.slice(de, ate), de, total: todas.length, indices: x.apontados.filter((a) => a.valor >= Math.max(de, 0) - (de ? 0 : 1) && a.valor < ate + (ate === todas.length ? 1 : 0)), passadas: x.marcas.passadas, trecho: x.trecho }];
  });
}

/** Um índice à vista: em cima de uma casa ou uma antes da primeira ou depois da última. */
const cabeNoVetor = (a: Apontado, n: number) => a.eixo === 0 && a.valor >= -1 && a.valor <= n;
/** Está fora do trecho em que a função trabalha? */
const foraDoTrecho = (t: [number, number] | undefined, k: number) => !!t && (k < t[0] || k > t[1]);
const FORA = 0.72;

function medir(passos: Passo[], estreita: boolean): Tamanhos {
  const t: Tamanhos = { itens: new Map(), letras: new Map(), chaves: new Map(), cena: new Map(), ordem: new Map(), nomes: new Map(), textos: new Map(), linha: new Map(), titulo: new Map(), antes: new Set(), depois: new Set() };
  const maior = (m: Map<number, number>, id: number, n: number) => m.set(id, Math.max(m.get(id) ?? 0, n));
  const vistos = new Set<unknown>();
  for (const p of passos) {
    for (const x of emLetras(p)) {
      const [n, c] = t.textos.get(x.nome) ?? [0, 0];
      t.textos.set(x.nome, [Math.max(n, x.letras.length), c]);
      for (const i of x.indices) if (i.valor < 0 || i.valor >= x.total) (i.valor < 0 ? t.antes : t.depois).add(x.nome);
    }
    for (const d of p.desenhos) {
      if (!t.ordem.has(d.id)) t.ordem.set(d.id, t.ordem.size);
      maior(t.titulo, d.id, textoDoTitulo(d).length);
      if (d.cena) {
        const c = t.cena.get(d.id) || [0, 0];
        const agora = estreita ? emPe(d) : d.cena;
        t.cena.set(d.id, [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
        continue;
      }
      const naLinha = new Map<number, number>();
      for (const a of d.apontados ?? []) if (a.eixo === 0) naLinha.set(a.valor, (naLinha.get(a.valor) ?? -1) + a.nome.length + 1);
      for (const n of naLinha.values()) maior(t.linha, d.id, n);
      if (d.forma !== 'matriz') {
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        for (const a of d.apontados ?? []) if (cabeNoVetor(a, n) && (a.valor < 0 || a.valor >= n)) (a.valor < 0 ? t.antes : t.depois).add(d.id);
      }
      const ids = d.forma === 'matriz' ? d.grade! : [d.id];
      for (const id of ids) {
        const o = p.montao[String(id)];
        if (!o || vistos.has(o)) continue;
        vistos.add(o);
        const xs = o.itens || (o.entradas || []).map((e) => e[1]);
        maior(t.itens, d.id, xs.length);
        for (const x of xs.slice(0, 300)) maior(t.letras, d.id, naCasa(x, p).length);
        for (const e of (o.entradas || []).slice(0, 300)) maior(t.chaves, d.id, resumo(e[0], p.montao).length);
      }
    }
  }
  // com o tamanho das casas decidido, quantas fileiras de nomes cabem embaixo delas
  const quantas = (xs: { nome: string; valor: number }[], naLinha: number, passoX: number) => 1 + Math.max(-1, ...fileirasEm(xs, naLinha, passoX));
  for (const p of passos) {
    for (const x of emLetras(p)) {
      const [n, c] = t.textos.get(x.nome)!;
      t.textos.set(x.nome, [n, Math.max(c, quantas(x.indices.map((i) => ({ ...i, valor: i.valor - x.de })), letrasNaLinha(n, estreita), 67))]);
    }
    for (const d of p.desenhos)
      if (d.apontados?.length && !d.cena && d.forma !== 'matriz') {
        const { w, naLinha } = linhaDeCasas(t, d.id, estreita);
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        maior(t.nomes, d.id, quantas(d.apontados.filter((a) => cabeNoVetor(a, n)), naLinha, w + VAO));
      } else if (d.apontados?.length && !d.cena) {
        const { w } = medidasDaTabela(d, p, t, estreita);
        maior(t.nomes, d.id, 1 + Math.max(-1, ...fileiras(d.apontados.filter((a) => a.eixo === 1).map((a) => ({ nome: a.nome, x: a.valor * (w + VAO) })), 26)));
      }
  }
  return t;
}

const tamanhoDaCasa = (letras: number, casa = CASA, folga = 30) => {
  // um texto comprido vem em letra um pouco menor, e a casa cresce até um limite
  const tam = letras > 10 ? 24 : 30;
  const w = Math.min(tam < 30 ? LARGA + 50 : LARGA, Math.max(casa, larguraDe(letras, tam) + folga));
  return { w, tam, cabe: Math.floor((w - Math.min(18, folga - 2)) / (tam * 0.6)) };
};

/** Em que parte de uma estrutura enorme a linha está mexendo. */
function janela(d: Pick<Desenho, 'marcas' | 'apontados'> & { forma?: string }, eixo: 0 | 1, total: number, cabem: number): [number, number] {
  if (total <= cabem) return [0, total];
  const m = d.marcas;
  const t = [...(m?.escritas || []), ...(m?.lidas || [])][0];
  const doTrecho = t && (d.forma === 'matriz' ? t[eixo] : t[0]);
  const alvo = doTrecho ?? d.apontados?.find((a) => a.eixo === eixo && a.valor >= 0 && a.valor < total)?.valor ?? 0;
  // anda aos pulos, para a cena não deslizar a cada passo
  const pulo = Math.max(1, Math.floor(cabem / 2));
  const de = Math.min(total - cabem, Math.max(0, Math.floor(alvo / pulo) * pulo - Math.floor(pulo / 2)));
  return [de, de + cabem];
}

const nota = (m: Atores, chave: string, texto: string, x: number, y: number, anc: Ator['anc'] = 'c') => m.set(chave, novo({ forma: 'texto', x, y, texto, tam: 20, mono: false, apagado: 0.45, anc }));

const textoDoTitulo = (d: Desenho) => (d.rotulo ? cortar(d.rotulo, 30) : d.nomes.length ? cortar(d.nomes.join(' e '), 30) : (d.titulo || d.forma).replace(/\s*#\d+$/, ''));
/** O nome da estrutura, como está no código. `W` é a largura do que fica embaixo: um nome mais largo do que isso fica no meio. */
function titulo(m: Atores, d: Desenho, x: number, y: number, anc: Ator['anc'] = 'e', W = Infinity) {
  const t = textoDoTitulo(d);
  if (larguraDe(t.length, 25) > W) [x, anc] = [x + W / 2, 'c'];
  m.set(`bloco:${d.id}`, novo({ forma: 'texto', x, y, anc, texto: t, tam: 25, peso: 600, apagado: 0.2 }));
}

/** Vetor, tupla e conjunto: casas em linha, com a posição embaixo. */
function blocoDeCasas(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean): Bloco {
  const p = e.passo;
  const xs = p.montao[String(d.id)]?.itens || [];
  const maximo = t.itens.get(d.id) || xs.length;
  const { w, cabe, tam, naLinha } = linhaDeCasas(t, d.id, estreita);
  const comPosicao = d.forma !== 'conjunto';
  const [de, ate] = janela(d, 0, xs.length, naLinha * (estreita ? 5 : 4));
  const cabem = Math.min(maximo, naLinha * (estreita ? 5 : 4));
  const linhas = Math.max(1, Math.ceil(cabem / naLinha));
  const nomes = comPosicao ? t.nomes.get(d.id) || 0 : 0;
  const passoY = CASA + (comPosicao ? 46 : VAO) + nomes * 32;
  const cortada = maximo > naLinha * (estreita ? 5 : 4);
  const W = Math.min(cabem || 1, naLinha) * (w + VAO) - VAO;
  const H = 44 + linhas * passoY + (cortada ? 34 : 0) ;
  const indices = comPosicao ? (d.apontados || []).filter((a) => cabeNoVetor(a, xs.length) && (a.valor >= de || !de) && (a.valor < ate || ate === xs.length)) : [];
  // o lugar de um índice que passa do começo ou do fim
  const [antes, depois] = [t.antes, t.depois].map((q) => (comPosicao && q.has(d.id) ? Math.min(w + VAO, 60) : 0));
  return {
    w: Math.max(W, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180) + antes + depois,
    h: H,
    nomes: new Set(indices.filter((a) => !a.campo).map((a) => a.nome)),
    por(m, cx0, y) {
      const x = cx0 + (antes - depois) / 2;
      titulo(m, d, x - W / 2, y - H / 2 + 12, 'e', W);
      const topo = y - H / 2 + 44 + CASA / 2;
      const x0 = x - W / 2 + w / 2;
      const usadas = new Set((d.marcas?.passadas || []).flatMap(([a, b]) => Array.from({ length: Math.max(0, Math.min(b, ate) - Math.max(a, de) + 1) }, (_, i) => Math.max(a, de) + i)));
      const f = fileirasEm(indices.map((a) => ({ ...a, valor: a.valor - de })), naLinha, w + VAO, xs.length - de);
      const numero = (k: number, cx: number, cy: number) => {
        const aqui = indices.filter((a) => a.valor === k);
        m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: cx, y: cy + CASA / 2 + 24, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
        aqui.forEach((a) => m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: cx, y: cy + CASA / 2 + 54 + f[indices.indexOf(a)] * 32, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
      };
      for (let k = de; k < ate; k++) {
        const [cx, cy] = [x0 + ((k - de) % naLinha) * (w + VAO), topo + Math.floor((k - de) / naLinha) * passoY];
        const fora = foraDoTrecho(d.trecho, k);
        m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: cx, y: cy, w, h: CASA, esp: 28, texto: cortar(naCasa(xs[k], p), cabe), tam, apagado: fora ? FORA : xs[k].texto === 'falso' && xs[k].tipo === 'lógico' ? 0.5 : 0, usado: usadas.has(k) && !fora ? 1 : 0, entra: [0, -70], sai: [0, -70] }));
        if (comPosicao) numero(k, cx, cy);
      }
      // `topo` numa pilha cheia, `fim` depois da última casa, `j` antes da primeira: não tem casa ali, e o nome diz a posição
      for (const k of [-1, xs.length])
        if (indices.some((a) => a.valor === k)) {
          const [c, l] = emQueCasa(k < 0 ? k : k - de, naLinha, xs.length - de);
          numero(k, c < 0 ? x0 - w / 2 - antes / 2 : c >= Math.min(cabem || 1, naLinha) ? x0 - w / 2 + W + depois / 2 : x0 + c * (w + VAO), topo + l * passoY);
        }
      if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: x0, y: topo, w, h: CASA, oco: 1, apagado: 0.4, texto: '', tam: 20 }));
      if (cortada && ate - de < xs.length) nota(m, `faixa:${d.id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(xs.length)}`, x, y + H / 2 - 12);
    },
  };
}

/** Um texto que o programa lê letra por letra: uma casa para cada letra. */
function blocoDeLetras(x: EmLetras, t: Tamanhos, estreita: boolean): Bloco {
  const [maximo, nomes] = t.textos.get(x.nome)!;
  const w = 62;
  const naLinha = letrasNaLinha(maximo, estreita);
  const passoY = 72 + 44 + nomes * 32;
  const cortado = x.letras.length < x.total;
  const [W, H] = [naLinha * (w + 5) - 5, 44 + Math.ceil(maximo / naLinha) * passoY + (cortado ? 30 : 0)];
  const [antes, depois] = [t.antes, t.depois].map((q) => (q.has(x.nome) ? 52 : 0));
  return {
    w: Math.max(W, 180) + antes + depois,
    h: H,
    nomes: new Set(x.indices.map((i) => i.nome)),
    por(m, cx, cy) {
      const [x0, y0] = [cx - W / 2 + (antes - depois) / 2, cy - H / 2 + 44];
      m.set(`nome:${x.nome}`, novo({ forma: 'texto', x: x0, y: cy - H / 2 + 12, anc: 'e', texto: x.nome, tam: 25, peso: 600, apagado: 0.2 }));
      const f = fileirasEm(x.indices.map((i) => ({ ...i, valor: i.valor - x.de })), naLinha, w + 5, x.letras.length);
      const numero = (k: number, px: number, py: number) => {
        const aqui = x.indices.filter((i) => i.valor === k);
        m.set(`num:${x.nome}:${k}`, novo({ forma: 'texto', x: px, y: py + 58, texto: String(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
        aqui.forEach((a) => m.set(`indice:${x.nome}:${a.nome}`, novo({ forma: 'texto', x: px, y: py + 88 + f[x.indices.indexOf(a)] * 32, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
      };
      x.letras.forEach((l, i) => {
        const k = x.de + i;
        const [px, py] = [x0 + (i % naLinha) * (w + 5) + w / 2, y0 + Math.floor(i / naLinha) * passoY + 36];
        const fora = foraDoTrecho(x.trecho, k);
        m.set(`letra:${x.nome}:${k}`, novo({ x: px, y: py, w, h: 72, esp: 24, texto: l === ' ' ? '␣' : l, tam: 34, apagado: fora ? FORA : l === ' ' ? 0.5 : 0, usado: !fora && x.passadas.some(([a, b]) => k >= a && k <= b) ? 1 : 0, entra: [0, -60] }));
        numero(k, px, py);
      });
      for (const k of [-1, x.total])
        if (x.indices.some((i) => i.valor === k)) {
          const [c, l] = emQueCasa(k < 0 ? k : k - x.de, naLinha, x.letras.length);
          numero(k, c < 0 ? x0 - antes / 2 : c >= naLinha ? x0 + W + depois / 2 : x0 + c * (w + 5) + w / 2, y0 + l * passoY + 36);
        }
      if (cortado) nota(m, `faixa:${x.nome}`, `letras ${num(x.de)} a ${num(x.de + x.letras.length - 1)} de ${num(x.total)}`, x0 + W / 2, cy + H / 2 - 12);
    },
  };
}

/** Dicionário: a chave e o valor, um par ao lado do outro. */
function blocoDePares(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean): Bloco {
  const p = e.passo;
  const xs = p.montao[String(d.id)]?.entradas || [];
  const maximo = t.itens.get(d.id) || xs.length;
  const [wc, wv] = [tamanhoDaCasa(t.chaves.get(d.id) || 1), tamanhoDaCasa(t.letras.get(d.id) || 1)];
  const w = wc.w + 5 + wv.w;
  const colunas = Math.max(1, Math.min(maximo > 14 ? 3 : maximo > 7 ? 2 : 1, Math.floor((estreita ? 580 : 1300) / (w + 40))));
  const cabem = Math.min(Math.max(1, maximo), colunas * (maximo > colunas * 7 ? 9 : 7));
  const [de, ate] = janela(d, 0, xs.length, cabem);
  const linhas = Math.ceil(cabem / colunas);
  const [passoX, passoY, h] = [w + 40, 70, 62];
  const W = colunas * passoX - 40;
  const H = 44 + linhas * passoY + (maximo > cabem ? 34 : 0);
  return {
    w: Math.max(W, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180),
    h: H,
    por(m, x, y) {
      titulo(m, d, x - W / 2, y - H / 2 + 12, 'e', W);
      for (let k = de; k < ate; k++) {
        const x0 = x - W / 2 + Math.floor((k - de) / linhas) * passoX;
        const cy = y - H / 2 + 44 + h / 2 + ((k - de) % linhas) * passoY;
        const chave = chaveDaCasa(d, p, e.pecas, 0, k);
        m.set(`chave:${chave}`, novo({ x: x0 + wc.w / 2, y: cy, w: wc.w, h, esp: 20, texto: cortar(resumo(xs[k][0], p.montao), wc.cabe), tam: wc.tam - 2, apagado: 0.3, entra: [-60, 0] }));
        m.set(chave, novo({ x: x0 + wc.w + 5 + wv.w / 2, y: cy, w: wv.w, h, esp: 26, texto: cortar(naCasa(xs[k][1], p), wv.cabe), tam: wv.tam - 1, entra: [60, 0] }));
      }
      if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: x - W / 2 + w / 2, y: y - H / 2 + 44 + h / 2, w, h, oco: 1, apagado: 0.4 }));
      if (ate - de < xs.length) nota(m, `faixa:${d.id}`, `${num(de + 1)} a ${num(ate)} de ${num(xs.length)} chaves`, x, y + H / 2 - 12);
    },
  };
}

/** O tamanho das casas de uma tabela. */
function medidasDaTabela(d: Desenho, p: Passo, t: Tamanhos, estreita: boolean) {
  const linhasDela = d.grade!.map((l) => p.montao[String(l)]?.itens || []);
  const colunas = Math.max(1, ...linhasDela.map((l) => l.length));
  // muitas colunas ou linhas: casas menores, com a mesma letra
  const muitas = colunas > (estreita ? 6 : 10) || linhasDela.length > (estreita ? 9 : 8);
  return { linhasDela, colunas, muitas, ...tamanhoDaCasa(t.letras.get(d.id) || 1, muitas ? (estreita ? 44 : 52) : 64, muitas ? 14 : 30) };
}

/** Uma tabela dentro de uma cena com outras estruturas. */
function blocoDeTabela(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean): Bloco {
  const p = e.passo;
  const { linhasDela, colunas, muitas, w, cabe, tam } = medidasDaTabela(d, p, t, estreita);
  const alto = muitas ? 50 : 64;
  const cabemC = Math.max(3, Math.floor((estreita ? 600 : 1150) / (w + VAO)));
  const [l0, l1] = janela(d, 0, linhasDela.length, estreita ? 14 : 12);
  const [c0, c1] = janela(d, 1, colunas, cabemC);
  const [passoX, passoY] = [w + VAO, alto + VAO];
  // o nome do índice da linha fica à esquerda do número dela
  const margem = 54 + larguraDe(Math.max(2, t.linha.get(d.id) ?? 0), 26);
  // dois nomes na mesma coluna ficam um em cima do outro
  const cabeca = 76 + Math.max(0, (t.nomes.get(d.id) ?? 1) - 1) * 30;
  const [W, H] = [(c1 - c0) * passoX + margem, 44 + cabeca + (l1 - l0) * passoY + (l1 - l0 < linhasDela.length || c1 - c0 < colunas ? 34 : 0)];
  const [is, js] = [0, 1].map((eixo) => (d.apontados ?? []).filter((a) => a.eixo === eixo && a.valor >= (eixo ? c0 : l0) && a.valor < (eixo ? c1 : l1)));
  return {
    w: W,
    h: H,
    nomes: new Set([...is, ...js].filter((a) => !a.campo).map((a) => a.nome)),
    por(m, x, y) {
      titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
      const x0 = x - W / 2 + margem + w / 2;
      const y0 = y - H / 2 + 44 + cabeca + alto / 2;
      const usada = (l: number, c: number) => !!d.marcas?.passadas.some((t) => t[0] === l && c >= t[1] && c <= t[2]);
      for (let l = l0; l < l1; l++) {
        const cy = y0 + (l - l0) * passoY;
        const deles = is.filter((a) => a.valor === l);
        const aqui = deles.length > 0;
        m.set(`num:${d.id}:0:${l}`, novo({ forma: 'texto', x: x0 - w / 2 - 26, y: cy, texto: String(l), tam: aqui ? 25 : 20, apagado: aqui ? 0 : 0.6 }));
        let ox = x0 - w / 2 - 46;
        for (const a of deles) {
          m.set(`indice:${d.id}:0:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 26, peso: 700, camada: 3 }));
          ox -= larguraDe(a.nome.length + 1, 26);
        }
        for (let c = c0; c < Math.min(c1, linhasDela[l].length); c++)
          {
            const fora = foraDoTrecho(d.trecho, l) || foraDoTrecho(d.trechoColunas, c);
            m.set(`casa:${d.id}:${l}:${c}`, novo({ x: x0 + (c - c0) * passoX, y: cy, w, h: alto, esp: 24, texto: cortar(naCasa(linhasDela[l][c], p), cabe), tam: tam - 2, apagado: fora ? FORA : linhasDela[l][c].texto === 'falso' && linhasDela[l][c].tipo === 'lógico' ? 0.5 : 0, usado: usada(l, c) && !fora ? 1 : 0, z: aqui && js.some((a) => a.valor === c) ? -12 : 0 }));
          }
      }
      const f = fileiras(js.map((a) => ({ nome: a.nome, x: a.valor * passoX })), 26);
      for (let c = c0; c < c1; c++) {
        const aqui = js.some((a) => a.valor === c);
        m.set(`num:${d.id}:1:${c}`, novo({ forma: 'texto', x: x0 + (c - c0) * passoX, y: y0 - alto / 2 - 26, texto: String(c), tam: aqui ? 25 : 20, apagado: aqui ? 0 : 0.6 }));
        js.forEach((a, i) => a.valor === c && m.set(`indice:${d.id}:1:${a.nome}`, novo({ forma: 'texto', x: x0 + (c - c0) * passoX, y: y0 - alto / 2 - 58 - f[i] * 30, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
      }
      if (l1 - l0 < linhasDela.length || c1 - c0 < colunas) nota(m, `faixa:${d.id}`, `linhas ${l0} a ${l1 - 1} de ${num(linhasDela.length)}, colunas ${c0} a ${c1 - 1} de ${num(colunas)}`, x, y + H / 2 - 12);
    },
  };
}

const ANCORA: Record<string, Ator['anc']> = { middle: 'c', end: 'd' };

/** Uma estrutura que o núcleo já desenhou: as mesmas peças, maiores e com volume. */
function blocoDaCena(d: Desenho, t: Tamanhos, estreita: boolean, g?: NoGrafo): Bloco {
  const c = estreita ? emPe(d) : d.cena!;
  // um grafo muda de forma enquanto é montado: vale o tamanho de agora
  const [lw, lh] = (d.forma !== 'grafo' && t.cena.get(d.id)) || [c.largura, c.altura];
  // no telefone, uma larga cede espaço para o que está do lado; um grafo alto, para o que está embaixo
  const K = Math.max(1.5, Math.min(CRESCE, estreita ? 480 / lw : CRESCE, d.forma === 'grafo' ? 480 / lh : CRESCE));
  const [w, h] = [lw * K, lh * K];
  const pilha = c.pecas.some((p) => p.tipo === 'moldura' && p.abertura === 'cima');
  const fila = c.pecas.some((p) => p.tipo === 'moldura' && p.abertura === 'lados');
  // a pilha cresce para cima e a fila para o lado: o que já estava não sai do lugar
  const entra: [number, number] = pilha ? [0, -150] : fila ? [150, 0] : [0, -60];
  const sai: [number, number] = pilha ? [0, -150] : fila ? [-150, 0] : [0, -60];
  return {
    w: Math.max(w, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180),
    h: h + 34,
    por(m, x, y) {
      const x0 = fila ? x - w / 2 : x - (c.largura * K) / 2;
      const y0 = pilha ? y + (h + 34) / 2 - c.altura * K : y - (h + 34) / 2 + 34;
      const em = (px: number, py: number): [number, number] => [x0 + px * K, y0 + py * K];
      // o nome fica em cima do que a estrutura mostra agora
      const lados = c.pecas.flatMap((p) => (p.tipo === 'circulo' ? [p.cx! - p.r!, p.cx! + p.r!] : p.tipo === 'caixa' || p.tipo === 'moldura' ? [p.x!, p.x! + (p.largura || 0)] : []));
      const so = c.pecas.find((p) => p.tipo === 'texto');
      if (lados.length) titulo(m, d, em((Math.min(...lados) + Math.max(...lados)) / 2, 0)[0], y - (h + 34) / 2 + 12, 'c');
      else titulo(m, d, em(so?.x || 0, 0)[0], y - (h + 34) / 2 + 12, ANCORA[so?.ancora || ''] ?? 'e');
      // o caminho que a linha fez pela estrutura
      const noCaminho = (p: Peca) => (d.forma !== 'grafo' && p.uso === 'passada' ? { usado: 1 } : {});
      // que variáveis estão neste vértice
      const nomesEm = (p: Peca, cx: number, cy: number, rx: number, ry: number) =>
        g?.agora.filter((a) => a.em === p.chave).forEach((a) => {
          const lugares: Ator['lugares'] = [[cx, cy - ry - 22, 'c'], [cx + rx + 14, cy, 'e'], [cx - rx - 14, cy, 'd'], [cx, cy + ry + 34, 'c'], [cx, cy - ry - 49, 'c'], [cx + rx + 14, cy + 27, 'e'], [cx - rx - 14, cy + 27, 'd'], [cx, cy + ry + 61, 'c'], [cx, cy - ry - 76, 'c']];
          m.set(`vertice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: cx, y: lugares[0][1], texto: a.nome, tam: 23, peso: 700, camada: 5, tapa: 1, lugares }));
        });
      c.pecas.forEach((p: Peca, i) => {
        const chave = `cena:${d.id}:${p.chave || `p${i}`}`;
        if (p.tipo === 'linha') {
          const pontos = (p.pontos || []).map(([a, b]) => em(a, b));
          if (pontos.length > 1) m.set(chave, novo({ forma: 'aresta', pontos, x: pontos[0][0], y: pontos[0][1], w: 3.4, seta: p.seta ? 1 : 0, setaInicio: p.setaInicio ? 1 : 0, apagado: 0.25, camada: -1, ...noGrafo(g, d, p.chave) }));
        } else if (p.tipo === 'circulo') {
          const [cx, cy] = em(p.cx || 0, p.cy || 0);
          const r = (p.r || 17) * K;
          m.set(chave, novo({ forma: 'disco', x: cx, y: cy, w: r * 2, h: r * 2, esp: 26, texto: p.texto || '', tam: Math.min(31, (r * 1.75) / Math.max(1, (p.texto || '').length * 0.6)), cor: p.cor === 'vermelho' ? '#c4463d' : p.cor === 'preto' ? '#3b3934' : '', entra, ...noCaminho(p), ...noGrafo(g, d, p.chave) }));
          nomesEm(p, cx, cy, r, r);
        } else if (p.tipo === 'texto') {
          const [tx, ty] = em(p.x || 0, p.y || 0);
          // o que o programa anota num nó (`nivel 2`) é para ler
          const nota = /\.r\d*$/.test(p.chave ?? '');
          m.set(chave, novo({ forma: 'texto', x: tx, y: ty - (p.pequeno ? 7 : 9), texto: p.texto || '', tam: ((nota ? 24 : p.pequeno ? 20 : 26) * K) / CRESCE, peso: p.ativo ? 700 : 500, apagado: p.ativo ? 0 : nota ? 0.15 : 0.45, anc: ANCORA[p.ancora || ''] ?? 'e', camada: p.ativo ? 5 : 0 }));
        } else {
          const [bw, bh] = [(p.largura || 0) * K, (p.altura || 0) * K];
          const [bx, by] = em(p.x || 0, p.y || 0);
          const base = { x: bx + bw / 2, y: by + bh / 2, w: bw, h: bh };
          if (p.tipo === 'moldura') m.set(chave, novo({ forma: 'moldura', ...base, abre: p.abertura === 'cima' ? 'cima' : p.abertura === 'lados' ? 'lados' : '', apagado: 0.2, camada: -2 }));
          else if (p.papel === 'etiqueta') m.set(chave, novo({ forma: 'texto', x: base.x, y: base.y, texto: p.texto || '', tam: 20, mono: false, apagado: 0.35, camada: 1, tapa: 1 }));
          else if (p.papel === 'ponteiro') m.set(chave, novo({ ...base, esp: 18, texto: '•', tam: 30, apagado: 0.2 }));
          else {
            const livre = p.papel === 'livre';
            m.set(chave, novo({ ...base, esp: livre ? 0 : 28, oco: livre ? 1 : 0, apagado: livre ? 0.3 : 0, r: 6, texto: p.texto || '', tam: Math.min(30, (bw * 0.86) / Math.max(1, (p.texto || '').length * 0.6)), entra, sai, ...noCaminho(p), ...noGrafo(g, d, p.chave) }));
            nomesEm(p, base.x, base.y, bw / 2, bh / 2);
          }
        }
      });
    },
  };
}

// ===== vetor de objetos =========================================================================

/** Um vetor cheio de objetos simples: cada um é uma linha, e os campos são as colunas. */
interface Ficha {
  campos: string[];
  /** Os objetos que passam pelo vetor no trecho. */
  membros: Set<number>;
  /** Quantas letras cada coluna tem, com o nome dela. */
  letras: number[];
  /** O mais de linhas de uma vez, com os que esperam fora do vetor. */
  linhas: number;
  foraDela: number;
  classes: Set<string>;
}
type Fichas = Map<number, Ficha>;
/** Menos objetos do que isso ficam em cartões, com as setas. */
const POUCOS = 4;
const LINHA = 56;

const textoDoCampo = (v: Valor | undefined, p: Passo) => (v ? cortar(ehRef(v) ? resumo(v, p.montao) : v.tipo === 'nulo' ? 'nulo' : naCasa(v, p), 18) : '');

/** Os vetores que viram ficha: quatro objetos ou mais, com poucos campos e sem levar a outros objetos. */
function acharFichas(passos: Passo[], estreita: boolean): Fichas {
  const fs: Fichas = new Map();
  const naoServe = new Set<number>();
  const vistos = new Set<unknown>();
  // o que já é vértice de um grafo ou nó de uma árvore à vista não se repete numa tabela
  const nos = new Set<string>();
  for (const p of passos) for (const d of p.desenhos) for (const q of d.cena?.pecas ?? []) if (q.chave?.startsWith('o')) nos.add(q.chave);
  const donos = new Map<number, number>();
  const maximos = new Map<number, number>();
  for (const p of passos)
    for (const d of p.desenhos) {
      const o = p.montao[String(d.id)];
      if (d.forma !== 'vetor' || d.cena || naoServe.has(d.id) || !o?.itens?.length || vistos.has(o)) continue;
      vistos.add(o);
      const f = fs.get(d.id) ?? { campos: [], membros: new Set(), letras: [], linhas: 0, foraDela: 0, classes: new Set() };
      const serve = o.itens.every((x) => {
        const c = ehRef(x) ? p.montao[String(x.ref)] : undefined;
        if (!c?.campos || nos.has(`o${x.ref}`) || (donos.get(x.ref!) ?? d.id) !== d.id) return x.tipo === 'nulo';
        donos.set(x.ref!, d.id);
        return Object.values(c.campos).every((v) => !ehRef(v) || !p.montao[String(v.ref)]?.campos);
      });
      if (!serve) {
        naoServe.add(d.id);
        fs.delete(d.id);
        continue;
      }
      for (const x of o.itens) if (ehRef(x)) f.membros.add(x.ref) && f.classes.add(p.montao[String(x.ref)].classe ?? '');
      maximos.set(d.id, Math.max(maximos.get(d.id) ?? 0, o.itens.length));
      fs.set(d.id, f);
    }
  for (const [id, f] of fs) if (maximos.get(id)! < POUCOS || f.membros.size < POUCOS) fs.delete(id);
  if (!fs.size) return fs;
  const medidos = new Set<unknown>();
  for (const p of passos)
    for (const [id, f] of fs) {
      const no = p.montao[String(id)];
      if (!no) continue;
      const dentro = new Set((no.itens ?? []).map((x) => x.ref));
      let fora = 0;
      for (const m of f.membros) {
        const o = p.montao[String(m)];
        if (!o?.campos) continue;
        if (!dentro.has(m)) fora++;
        if (medidos.has(o)) continue;
        medidos.add(o);
        const cs: [string, Valor][] = [...(f.classes.size > 1 ? [['classe', { tipo: 'nome', texto: o.classe?.split('.').pop() ?? '' }] as [string, Valor]] : []), ...Object.entries(o.campos)];
        for (const [n, v] of cs) {
          let k = f.campos.indexOf(n);
          if (k < 0) k = f.campos.push(n) - 1;
          f.letras[k] = Math.max(f.letras[k] ?? n.length, textoDoCampo(v, p).length);
        }
      }
      f.foraDela = Math.max(f.foraDela, fora);
      f.linhas = Math.max(f.linhas, no.itens?.length ?? 0);
    }
  // o que passa da largura fica de fora, a não ser que o programa use mais do que o resto
  for (const [id, f] of fs) {
    let w = 0;
    const cabem = f.campos.findIndex((_, k) => (w += larguraDe(f.letras[k], 24) + 34) > (estreita ? 500 : 1000));
    if (cabem === 0 || !f.campos.length) fs.delete(id);
    else if (cabem > 0) [f.campos, f.letras] = [f.campos.slice(0, cabem), f.letras.slice(0, cabem)];
  }
  return fs;
}
/** Os objetos que aparecem numa ficha neste passo. */
const nasFichas = (p: Passo, fs: Fichas) => new Set([...fs].flatMap(([id, f]) => (p.montao[String(id)] ? [...f.membros] : [])));

function blocoDeFicha(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, f: Ficha, t: Tamanhos, estreita: boolean): Bloco {
  const p = e.passo;
  const xs = p.montao[String(d.id)]?.itens ?? [];
  const maximo = estreita ? 9 : 8;
  const cabem = Math.min(f.linhas, maximo);
  const dentro = new Set(xs.map((x) => x.ref));
  const nomes = new Map<number, string[]>();
  for (const v of variaveisDe(p)) if (ehRef(v.valor) && f.membros.has(v.valor.ref)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) ?? []), v.nome]);
  // sem índice, a janela segue o objeto que uma variável segura
  const naMao = xs.findIndex((x) => ehRef(x) && nomes.has(x.ref));
  const [de, ate] = janela(!d.apontados?.length && naMao >= 0 ? { ...d, marcas: undefined, apontados: [{ nome: '', eixo: 0, valor: naMao }] } : d, 0, xs.length, cabem);
  // um objeto que uma variável segura e o vetor não tem (ainda, ou no meio de uma troca) espera embaixo
  const fora = [...f.membros].filter((id) => p.montao[String(id)] && !dentro.has(id) && nomes.has(id)).slice(-2);
  const larguras = f.letras.map((n) => larguraDe(n, 24) + 34);
  const larga = larguras.reduce((a, b) => a + b, 0);
  // à esquerda, os índices; à direita, as variáveis que seguram cada objeto
  const ladoE = 60 + larguraDe(Math.max(0, ...(d.apontados ?? []).map((a) => a.nome.length), t.linha.get(d.id) ?? 0), 25);
  const ladoD = 20 + larguraDe(Math.max(3, ...[...nomes.values()].map((ns) => ns.join(', ').length)), 24);
  const linhas = cabem + Math.min(2, f.foraDela);
  const [W, H] = [ladoE + 60 + larga + ladoD, 44 + 40 + linhas * (LINHA + 6) + (f.foraDela ? 14 : 0) + (f.linhas > cabem ? 34 : 0)];
  const naPosicao = (d.apontados ?? []).filter((a) => a.eixo === 0 && a.valor >= de && a.valor < ate);
  const andou = new Set(p.objetos?.passadas ?? []);
  const usadas = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
  const aVista = new Set([...xs.slice(de, ate).map((x) => x.ref!), ...fora]);
  return {
    w: W,
    h: H,
    nomes: new Set([...naPosicao.map((a) => a.nome), ...[...nomes].flatMap(([id, ns]) => (aVista.has(id) ? ns : []))]),
    por(m, x, y) {
      const x0 = x - W / 2 + ladoE;
      const topo = y - H / 2;
      titulo(m, d, x0, topo + 12);
      const colunas = larguras.map((_, k) => x0 + 60 + larguras.slice(0, k).reduce((a, b) => a + b, 0) + 18);
      f.campos.forEach((c, k) => m.set(`coluna:${d.id}:${c}`, novo({ forma: 'texto', x: colunas[k], y: topo + 60, anc: 'e', texto: c, tam: 21, apagado: 0.35 })));
      const linha = (id: number, cy: number, copia: string) => {
        const o = p.montao[String(id)];
        const passou = andou.has(id) ? 1 : 0;
        m.set(`no:${id}${copia}`, novo({ x: x0 + 60 + larga / 2, y: cy, w: larga, h: LINHA, esp: 20, r: 6, usado: passou, entra: [0, 50] }));
        f.campos.forEach((c, k) => {
          const v = c === 'classe' && f.classes.size > 1 ? { tipo: 'nome', texto: o?.classe?.split('.').pop() } : o?.campos?.[c];
          if (v) m.set(`valor:${id}:${c}${copia}`, novo({ forma: 'texto', x: colunas[k], y: cy, z: -2, anc: 'e', texto: textoDoCampo(v, p), tam: 24, peso: 550, camada: 1 }));
        });
        if (!copia && nomes.has(id)) nomes.get(id)!.forEach((n, i, ns) => m.set(`nome:${n}`, novo({ forma: 'texto', x: x0 + 60 + larga + 16 + larguraDe(ns.slice(0, i).join(', ').length + (i ? 2 : 0), 24), y: cy, anc: 'e', texto: n, tam: 24, peso: 700, camada: 5 })));
      };
      const altura = (k: number) => topo + 84 + (k + 0.5) * (LINHA + 6);
      for (let k = de; k < ate; k++) {
        const cy = altura(k - de);
        const aqui = naPosicao.filter((a) => a.valor === k);
        m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: x0 + 24, y: cy, w: 48, h: LINHA, esp: 20, r: 6, texto: num(k), tam: 24, apagado: aqui.length ? 0 : 0.5, usado: usadas(k) ? 1 : 0 }));
        let ox = x0 - 14;
        for (const a of aqui) {
          m.set(`indice:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 25, peso: 700 }));
          ox -= larguraDe(a.nome.length + 1, 25);
        }
        const id = xs[k].ref;
        // no meio de uma troca, o mesmo objeto fica em duas posições
        if (id !== undefined && p.montao[String(id)]) linha(id, cy, xs.findLastIndex((x) => x.ref === id) === k ? '' : `~${k}`);
      }
      fora.forEach((id, i) => linha(id, altura(cabem + i) + 14, ''));
      if (ate - de < xs.length) nota(m, `faixa:${d.id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(xs.length)}`, x, y + H / 2 - 12);
    },
  };
}

// ===== objetos ==================================================================================

interface Lugar {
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
}

const CAMPOS = 6;
const camposSimples = (p: Passo, id: number) => Object.entries(p.montao[String(id)]?.campos || {}).filter(([, v]) => !ehRef(v));
/** Os objetos que nenhum desenho mostra. */
export const soltosDe = (p: Passo): number[] => {
  const c = new Set(p.cobertas || []);
  return Object.keys(p.montao).map(Number).filter((id) => p.montao[String(id)].campos && !c.has(id));
};
const ligacoes = (p: Passo, id: number, quem: { has(id: number): boolean }) => Object.entries(p.montao[String(id)]?.campos || {}).filter((x): x is [string, { ref: number }] => ehRef(x[1]) && quem.has(x[1].ref));

/** Onde cada objeto do trecho fica, do começo ao fim: quando uma ligação muda, só a seta se mexe. */
export function arrumarObjetos(passos: Passo[], estreita: boolean, limite = 40, soltos = soltosDe): Objetos | null {
  // o passo com mais ligações diz a forma; quem não está nele entra depois
  let ref: Passo | null = null;
  let mais = -1;
  const todos = new Map<number, Passo>();
  const depois = new Map<number, Passo>();
  const letras = new Map<number, number>();
  const vistos = new Set<unknown>();
  for (const p of passos) {
    const ids = soltos(p);
    if (!ids.length) continue;
    for (const id of ids) {
      if (!todos.has(id)) todos.set(id, p);
      depois.set(id, p);
      const o = p.montao[String(id)];
      if (vistos.has(o)) continue;
      vistos.add(o);
      letras.set(id, Math.max(letras.get(id) ?? 0, ...camposSimples(p, id).slice(0, CAMPOS).map(([n, v]) => n.length + Math.min(16, (v.texto || '').length) + 3)));
    }
    const quem = new Set(ids);
    const n = ids.reduce((s, id) => s + ligacoes(p, id, quem).length, 0) * 100 + ids.length;
    if (n >= mais) [ref, mais] = [p, n];
  }
  if (!ref) return null;
  const ids = [...soltos(ref), ...[...todos.keys()].filter((id) => !ref!.montao[String(id)] || !soltos(ref!).includes(id))];
  const usados = ids.slice(0, limite);
  const quem = new Set(usados);
  const p = ref;
  const caixa = (id: number): Omit<Lugar, 'x' | 'y'> => {
    // o objeto já montado: no meio do construtor faltam campos
    const de = depois.get(id)!;
    const s = camposSimples(de, id).filter(([, v]) => v.tipo !== 'nulo');
    const mesma = filhosDe(de, id).length > 0;
    if (s.length <= 1 && mesma) return { w: Math.max(84, larguraDe(Math.min(12, valorDoObjeto(de, id).length), 33) + 30), h: 84, no: true };
    const largo = Math.max((de.montao[String(id)].classe || '').length + 2, letras.get(id) ?? 0);
    return { w: Math.max(190, larguraDe(largo, 24) + 40), h: 58 + Math.min(CAMPOS, camposSimples(de, id).length) * 38, no: false };
  };
  const tam = new Map(usados.map((id) => [id, caixa(id)]));
  const saem = new Map(usados.map((id) => [id, ligacoes(p, id, quem).map(([, v]) => v.ref)]));
  const entram = new Map<number, number>();
  for (const xs of saem.values()) for (const x of xs) entram.set(x, (entram.get(x) || 0) + 1);
  const onde = new Map<number, Lugar>();
  const raizes = [...usados.filter((id) => !entram.get(id)), ...usados];
  let base = 0;
  let largura = 0;
  /** O último da linha de objetos sem ligação, enquanto ela é a de baixo. */
  let vizinho: number | null = null;
  const maximo = estreita ? 600 : 1500;
  // numa tela em pé, o que é ligado e não é árvore desce em vez de quebrar a linha
  const emPe = estreita && usados.some((id) => saem.get(id)!.length) && !usados.some((id) => new Set(saem.get(id)).size > 1 && !saem.get(id)!.some((f) => saem.get(f)?.includes(id)));
  const margem = emPe ? 24 + larguraDe(Math.max(0, ...passos.flatMap((q) => variaveisDe(q).filter((v) => ehRef(v.valor) && quem.has(v.valor.ref)).map((v) => v.nome.length))), 25) : 0;
  for (const r of raizes) {
    if (onde.has(r)) continue;
    // cada grupo ligado, da raiz para a frente, em colunas
    const coluna = new Map<number, number>([[r, 0]]);
    const fila = [r];
    for (const id of fila) for (const f of saem.get(id) || []) if (!coluna.has(f) && !onde.has(f)) coluna.set(f, coluna.get(id)! + 1) && fila.push(f);
    const arvore = fila.length > 2 && fila.every((id) => (entram.get(id) || 0) <= 1) && fila.some((id) => (saem.get(id) || []).length > 1);
    if (arvore) {
      const vaoX = 34;
      let folha = 0;
      const por = (id: number, nivel: number): number => {
        const t = tam.get(id)!;
        const fs = (saem.get(id) || []).filter((f) => coluna.has(f));
        const xs = fs.map((f) => por(f, nivel + 1));
        const x = xs.length ? (xs[0] + xs[xs.length - 1]) / 2 : ((folha += t.w + vaoX), folha - t.w / 2 - vaoX);
        onde.set(id, { ...t, x, y: base + nivel * 176 + t.h / 2 + 62 });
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
    const o = fila.length === 1 && vizinho !== null ? onde.get(vizinho)! : null;
    if (o) {
      const t = tam.get(r)!;
      const nx = o.x + o.w / 2 + 46 + t.w / 2;
      if (nx + t.w / 2 <= maximo) {
        onde.set(r, { ...t, x: nx, y: o.y - o.h / 2 + t.h / 2 });
        largura = Math.max(largura, nx + t.w / 2);
        base = Math.max(y, o.y - o.h / 2 + t.h + 66);
      }
    }
    vizinho = fila.length === 1 ? r : null;
  }
  const h = Math.max(...[...onde.values()].map((o) => o.y + o.h / 2)) + 14;
  for (const o of onde.values()) [o.x, o.y] = [o.x - largura / 2, o.y - h / 2];
  return { onde, w: largura, h, fora: ids.length - usados.length, emPe };
}

/** Uma ligação em nove pontos: assim a ponta anda de um objeto para o outro sem quebrar. */
function curva(a: Lugar, b: Lugar, curvar: number): [number, number][] {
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

function blocoDeObjetos(e: Estado, o: Objetos, ultimo: Passo, soltos: (p: Passo) => number[]): Bloco {
  const p = e.passo;
  const H = o.h + (o.fora ? 34 : 0);
  return {
    w: Math.max(200, o.w),
    h: H,
    por(m, x, y) {
      const y0 = y - (H - o.h) / 2;
      const vivos = new Set(soltos(p).filter((id) => o.onde.has(id)));
      const nomes = new Map<number, string[]>();
      for (const v of variaveisDe(p)) if (ehRef(v.valor) && vivos.has(v.valor.ref)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) || []), v.nome]);
      const andou = new Set(p.objetos?.passadas || []);
      for (const id of vivos) {
        const l = o.onde.get(id)!;
        const [cx, cy] = [x + l.x, y0 + l.y];
        const de = p.montao[String(id)] ? p : ultimo;
        if (l.no) m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, texto: cortar(valorDoObjeto(de, id), 12), tam: 33, usado: andou.has(id) ? 1 : 0, entra: [0, -70] }));
        else {
          m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, entra: [0, -70] }));
          m.set(`classe:${id}`, novo({ forma: 'texto', x: cx - l.w / 2 + 18, y: cy - l.h / 2 + 28, z: -2, anc: 'e', texto: de.montao[String(id)].classe || '', tam: 21, apagado: 0.45, camada: 1 }));
          const campos = camposSimples(de, id);
          campos.slice(0, CAMPOS).forEach(([n, v], i) => {
            const fy = cy - l.h / 2 + 66 + i * 38;
            m.set(`campo:${id}:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 + 18, y: fy, z: -2, anc: 'e', texto: n, tam: 22, apagado: 0.35, camada: 1 }));
            m.set(`valor:${id}:${n}`, novo({ forma: 'texto', x: cx + l.w / 2 - 18, y: fy, z: -2, anc: 'd', texto: cortar(v.texto || 'nulo', 16), tam: 24, peso: 600, camada: 1 }));
          });
          if (campos.length > CAMPOS) nota(m, `mais:${id}`, `mais ${campos.length - CAMPOS} campos`, cx, cy + l.h / 2 + 16);
        }
        // quem aponta para ele, um nome em cima do outro
        const quemAponta = nomes.get(id) || [];
        if (o.emPe) quemAponta.forEach((n, i) => m.set(`nome:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 - 14, y: cy + (i - (quemAponta.length - 1) / 2) * 29, anc: 'd', texto: n, tam: 25, peso: 700, camada: 5.1 })));
        else
          quemAponta.forEach((n) => {
            const [topo, lado] = [cy - l.h / 2 - 24, l.w / 2 + 16];
            const lugares: Ator['lugares'] = [[cx, topo, 'c'], [cx, topo - 29, 'c'], [cx + lado, cy, 'e'], [cx - lado, cy, 'd'], [cx, cy + l.h / 2 + 30, 'c'], [cx + lado, cy + 29, 'e'], [cx - lado, cy + 29, 'd'], [cx, topo - 58, 'c']];
            m.set(`nome:${n}`, novo({ forma: 'texto', x: cx, y: topo, texto: n, tam: 25, peso: 700, camada: 5, tapa: 1, lugares }));
          });
        const la = { ...l, x: cx, y: cy };
        for (const [campo, v] of ligacoes(p, id, vivos)) {
          const b = o.onde.get(v.ref)!;
          const lb = { ...b, x: x + b.x, y: y0 + b.y };
          const volta = ligacoes(p, v.ref, vivos).some(([, z]) => z.ref === id);
          const longe = Math.abs(l.y - b.y) < 4 && Math.abs(l.x - b.x) > (l.w + b.w) / 2 + 100 || (o.emPe && Math.abs(l.x - b.x) < 4 && Math.abs(l.y - b.y) > (l.h + b.h) / 2 + 100);
          const pontos = v.ref === id ? curva(la, { ...la, x: la.x + 1 }, 60) : curva(la, lb, longe ? 74 : volta ? 15 : 0);
          m.set(`liga:${id}:${campo}`, novo({ forma: 'aresta', pontos, x: cx, y: cy, w: 3.4, seta: 1, apagado: andou.has(id) && andou.has(v.ref) ? 0 : 0.28, verde: andou.has(id) && andou.has(v.ref) ? 1 : 0, camada: -1 }));
          if (!l.no) {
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

// ===== a cena ===================================================================================

/** Quantas variáveis soltas cabem com letra legível. */
const MAXIMO_DE_CAIXAS = { pc: 24, telefone: 18 };

interface CaixaDeVariavel {
  nome: string;
  texto: string;
  nulo: boolean;
  w: number;
  tam: number;
}
/** As variáveis da função que está rodando que não aparecem em nenhum bloco. */
function caixasDe(p: Passo, foraDaCena: string | undefined, mostrado: (id: number) => boolean, estreita: boolean, ordem?: Map<string, number>, nomesNaCena?: Set<string>): CaixaDeVariavel[] {
  const indices = new Set([...(nomesNaCena ?? indicesNaCena(p)), ...emLetras(p).flatMap((x) => [x.nome, ...x.indices.map((i) => i.nome)])]);
  return variaveisDe(p)
    .sort((a, b) => (ordem?.get(a.nome) ?? 0) - (ordem?.get(b.nome) ?? 0))
    .filter((v) => {
      if (indices.has(v.nome) || v.nome === foraDaCena) return false;
      if (!ehRef(v.valor)) return true;
      // o que já aparece num bloco não precisa de caixa
      const temDesenho = (id: number) => p.desenhos.some((d) => !d.espera && d.id === id);
      const o = p.montao[String(v.valor.ref)];
      if (!o || temDesenho(v.valor.ref) || mostrado(v.valor.ref)) return false;
      // um vetor de tabelas, cada uma no desenho dela
      if (o.itens?.length && o.itens.every((x) => ehRef(x) && temDesenho(x.ref))) return false;
      return !(p.cobertas || []).includes(v.valor.ref) || !!p.internos?.has(v.valor.ref);
    })
    .map((v) => {
      const texto = cortar(ehRef(v.valor) ? resumo(v.valor, p.montao) : (v.valor.texto ?? 'nulo'), estreita ? 32 : 46);
      // um texto comprido vem em letra menor, para caber inteiro
      const tam = texto.length > 20 ? 25 : 34;
      return { nome: v.nome, texto, tam, nulo: v.valor.tipo === 'nulo', w: Math.max(92, larguraDe(texto.length, tam) + 34, larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
    });
}
const PASSO_DA_CAIXA = 122;
/** As caixas em linhas de até `maximo` de largura. */
function emLinhas(cs: CaixaDeVariavel[], maximo: number): { linhas: CaixaDeVariavel[][]; w: number; h: number } {
  const linhas: CaixaDeVariavel[][] = [];
  let w = 0;
  let larga = 0;
  for (const c of cs) {
    if (!linhas.length || w + c.w > maximo) {
      linhas.push([]);
      w = 0;
    }
    linhas[linhas.length - 1].push(c);
    w += c.w + 26;
    larga = Math.max(larga, w - 26);
  }
  return { linhas, w: larga, h: linhas.length * PASSO_DA_CAIXA };
}
/** As caixas com o nome em cima, no espaço que as variáveis ocupam no trecho. */
function blocoDeVariaveis(vs: CaixaDeVariavel[], maximo: number, lugar: { w: number; h: number }, escondidas = 0): Bloco {
  const { linhas, h } = emLinhas(vs, maximo);
  return {
    ...lugar,
    por(m, x, y) {
      linhas.forEach((l, i) => {
        let cx = x - l.reduce((s, c) => s + c.w + 26, -26) / 2;
        const cy = y - Math.max(h, lugar.w > maximo ? lugar.h : h) / 2 + i * PASSO_DA_CAIXA + 42 + 36;
        for (const c of l) {
          m.set(`var:${c.nome}`, novo({ x: cx + c.w / 2, y: cy, w: c.w, h: 72, esp: c.nulo ? 0 : 26, oco: c.nulo ? 1 : 0, apagado: c.nulo ? 0.35 : 0, texto: c.texto, tam: c.nulo ? 24 : c.tam }));
          m.set(`nome:${c.nome}`, novo({ forma: 'texto', x: cx + c.w / 2, y: cy - 58, texto: cortar(c.nome, Math.floor((c.w - 6) / 13.8)), tam: 23, apagado: 0.3 }));
          cx += c.w + 26;
        }
      });
      if (escondidas) nota(m, 'maisVariaveis', `mais ${escondidas} ${escondidas === 1 ? 'variável' : 'variáveis'}`, x, y + h / 2 + 8);
    },
  };
}

/** Os parâmetros de uma função anônima só existem na chamada dela: ficam num quadro à parte. */
const nomesDaAnonima = (p: Passo) => {
  const q = p.quadros[p.quadros.length - 1];
  return new Set(q?.funcao === 'anônima' ? q.variaveis.map((v) => v.nome) : []);
};
function blocoDaAnonima(cs: CaixaDeVariavel[], maximo: number): Bloco {
  const { w, h } = emLinhas(cs, maximo);
  const b = blocoDeVariaveis(cs, maximo, { w, h });
  const nome = 'função anônima';
  const [W, H] = [Math.max(w + 56, larguraDe(nome.length, 20) + 40), h + 50];
  return {
    w: W,
    h: H,
    por(m, x, y) {
      m.set('quadro:anonima', novo({ forma: 'moldura', x, y: y + 12, w: W, h: H - 24, apagado: 0.45, camada: -2 }));
      m.set('quadro:nome', novo({ forma: 'texto', x, y: y - H / 2 + 12, texto: nome, tam: 20, mono: false, apagado: 0.35, tapa: 1, camada: -1 }));
      b.por(m, x, y + 16);
    },
  };
}

/** Uma estrutura que a linha de agora não usa, quando nem tudo cabe: o nome e os valores, numa linha só. */
interface Recolhida {
  id: number | string;
  nome: string;
  texto: string;
}
function recolher(d: Desenho, p: Passo, estreita: boolean): Recolhida {
  const o = p.montao[String(d.id)];
  const pecas = d.cena?.pecas.filter((q) => (q.tipo === 'circulo' || (q.tipo === 'caixa' && (!q.papel || q.papel === 'valor'))) && q.texto).map((q) => q.texto!) ?? [];
  const texto = d.forma === 'matriz' ? `${d.grade!.length} linhas` : d.cena ? [...new Set(pecas)].join(', ') || 'vazio' : o ? resumo({ ref: d.id }, p.montao) : '';
  return { id: d.id, nome: d.rotulo ?? (d.nomes[0] ? cortar(d.nomes[0], 18) : (d.titulo || d.forma).replace(/\s*#\d+$/, '')), texto: cortar(texto, estreita ? 30 : 38) };
}
/** Quantas ficam à vista recolhidas; das outras fica a conta. */
const RECOLHIDAS = 10;
function blocoDeRecolhidas(rs: Recolhida[], maximo: number): Bloco {
  const tam = 25;
  const linhas: { r: Recolhida; x: number }[][] = [];
  let x = 0;
  let larga = 0;
  for (const r of rs.slice(0, RECOLHIDAS)) {
    const w = larguraDe(r.nome.length + 1 + r.texto.length, tam);
    if (!linhas.length || x + w > maximo) {
      linhas.push([]);
      x = 0;
    }
    linhas[linhas.length - 1].push({ r, x });
    x += w + 48;
    larga = Math.max(larga, x - 48);
  }
  const H = linhas.length * 42 + (rs.length > RECOLHIDAS ? 34 : 0);
  return {
    w: larga,
    h: H,
    por(m, cx, cy) {
      linhas.forEach((l, i) => {
        const y = cy - H / 2 + 21 + i * 42;
        for (const { r, x } of l) {
          const x0 = cx - larga / 2 + x;
          m.set(`recolhida:${r.id}:nome`, novo({ forma: 'texto', x: x0, y, anc: 'e', texto: r.nome, tam, peso: 600, apagado: 0.2 }));
          m.set(`recolhida:${r.id}`, novo({ forma: 'texto', x: x0 + larguraDe(r.nome.length + 1, tam), y, anc: 'e', texto: r.texto, tam, apagado: 0.45 }));
        }
      });
      if (rs.length > RECOLHIDAS) nota(m, 'maisRecolhidas', `mais ${rs.length - RECOLHIDAS} estruturas`, cx, cy + H / 2 - 12);
    },
  };
}

export function arranjoGeral(vista: Vista, passos: Passo[]): Arranjo {
  const { estreita } = vista;
  anotarEspera(passos);
  const t = medir(passos, estreita);
  const fichas = acharFichas(passos, estreita);
  const jaSoltos = new WeakMap<Passo, number[]>();
  /** Os objetos em cartões: os que nenhum desenho nem ficha mostra. */
  const soltos = (p: Passo) => {
    let ids = jaSoltos.get(p);
    if (!ids) {
      const f = nasFichas(p, fichas);
      jaSoltos.set(p, (ids = f.size ? soltosDe(p).filter((id) => !f.has(id)) : soltosDe(p)));
    }
    return ids;
  };
  const objetos = arrumarObjetos(passos, estreita, 40, soltos);
  const grafos = andarNosGrafos(passos);
  const ultimo = passos[passos.length - 1];
  // o espaço das variáveis é o do passo que tem mais: a cena não se mexe quando uma aparece
  const maximo = estreita ? 600 : 1300;
  const deLado = 340;
  const MAXIMO = estreita ? MAXIMO_DE_CAIXAS.telefone : MAXIMO_DE_CAIXAS.pc;
  const espaco = { linha: { w: 0, h: 0 }, coluna: { w: 0, h: 0 } };
  const ordem = new Map<string, number>();
  /** As variáveis que já estão escritas num vértice à vista: não repetem o valor numa caixa. */
  const nosVertices = (p: Passo, quais?: Set<number>) => new Set([...(grafos.get(p.passo) ?? [])].flatMap(([id, g]) => (!quais || quais.has(id) ? g.agora.map((a) => a.nome) : [])));
  for (const p of passos) {
    for (const v of variaveisDe(p)) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
    const noVertice = nosVertices(p);
    const daAnonima = nomesDaAnonima(p);
    const naFicha = nasFichas(p, fichas);
    const cs = caixasDe(p, undefined, (id) => naFicha.has(id) || !!objetos?.onde.has(id), estreita, ordem).filter((c) => !daAnonima.has(c.nome) && !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome)).slice(0, MAXIMO);
    for (const [q, m] of [['linha', maximo], ['coluna', deLado]] as const) {
      const { w, h } = emLinhas(cs, m);
      espaco[q] = { w: Math.max(espaco[q].w, w), h: Math.max(espaco[q].h, h) };
    }
  }
  /** Em que passo cada variável mudou por último, para um programa com mais variáveis do que cabem. */
  const mudou = new Map<Passo, Map<string, number>>();
  if (ordem.size > MAXIMO) {
    const vale = new Map<string, string>();
    let quando = new Map<string, number>();
    passos.forEach((p, i) => {
      quando = new Map(quando);
      for (const v of variaveisDe(p)) {
        const t = ehRef(v.valor) ? `#${v.valor.ref}` : (v.valor.texto ?? '');
        if (vale.get(v.nome) !== t) quando.set(v.nome, i);
        vale.set(v.nome, t);
      }
      mudou.set(p, quando);
    });
  }
  /** As que cabem: as da linha de agora e as que mudaram por último, na ordem de sempre. */
  const asQueCabem = (cs: CaixaDeVariavel[], p: Passo) => {
    if (cs.length <= MAXIMO) return cs;
    const peso = (c: CaixaDeVariavel) => (p.daLinha?.includes(c.nome) ? 1e9 : 0) + (mudou.get(p)?.get(c.nome) ?? -1);
    const ficam = new Set([...cs].sort((a, b) => peso(b) - peso(a)).slice(0, MAXIMO));
    return cs.filter((c) => ficam.has(c));
  };
  /** O que a função de agora vê e o que ficou de quem espera por ela, mais as fichas dos objetos com que ela trabalha. */
  const desenhosDe = new Map<Passo, Desenho[]>();
  {
    const ultimos = new Map<number, Desenho>();
    for (const p of passos) {
      const valem = daEspera.get(p)?.desenhos;
      for (const d of p.desenhos) if (fichas.has(d.id)) ultimos.set(d.id, d);
      const faltam = [...ultimos.values()].filter((d) => p.montao[String(d.id)] && !p.desenhos.some((x) => x.id === d.id)).map((d) => ({ ...d, marcas: undefined, apontados: undefined, trecho: undefined }));
      desenhosDe.set(p, [...p.desenhos.filter((d) => !d.espera || valem?.has(d.id) || fichas.has(d.id)), ...faltam]);
    }
  }
  const aVista = (p: Passo) => desenhosDe.get(p) ?? p.desenhos.filter((d) => !d.espera);
  const temObjetos = (p: Passo) => !!objetos && soltos(p).some((id) => objetos.onde.has(id));
  const blocoDe = (d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>): Bloco => (fichas.has(d.id) ? blocoDeFicha(d, e, fichas.get(d.id)!, t, estreita) : d.cena ? blocoDaCena(d, t, estreita, grafos.get(e.passo.passo)?.get(d.id)) : d.forma === 'matriz' ? blocoDeTabela(d, e, t, estreita) : e.passo.montao[String(d.id)]?.entradas ? blocoDePares(d, e, t, estreita) : blocoDeCasas(d, e, t, estreita));
  const [VX, VY] = [64, 40];
  /** A faixa da conta, em cima de tudo. */
  const MESA = estreita ? 132 : 146;
  /** Os blocos em linhas, na divisão que deixa tudo maior na tela. */
  const repartir = (blocos: Bloco[], recolhidas: Recolhida[], cs: CaixaDeVariavel[], escondidas = 0) => {
    const vazio = !espaco.linha.w && !cs.length;
    const lugar = (q: 'linha' | 'coluna', m: number) => {
      const { w, h } = emLinhas(cs, m);
      return { w: Math.max(espaco[q].w, w), h: Math.max(espaco[q].h, h) };
    };
    const partir = (larg: number, ladoALado: boolean, blocos: Bloco[], menos: number) => {
      const todos = ladoALado && !vazio ? [...blocos, blocoDeVariaveis(cs, deLado, lugar('coluna', deLado), escondidas)] : blocos;
      const linhas: Bloco[][] = [];
      let w = 0;
      for (const b of todos) {
        if (!linhas.length || w + b.w > larg) {
          linhas.push([]);
          w = 0;
        }
        linhas[linhas.length - 1].push(b);
        w += b.w + VX;
      }
      if (recolhidas.length) linhas.push([blocoDeRecolhidas(recolhidas, estreita ? 780 : 1300)]);
      if (!ladoALado && !vazio) linhas.push([blocoDeVariaveis(cs, maximo, lugar('linha', maximo), escondidas)]);
      const W = Math.max(200, ...linhas.map((l) => l.reduce((s, b) => s + b.w + VX, -VX)));
      const H = linhas.reduce((s, l) => s + Math.max(...l.map((b) => b.h)) + VY, -VY);
      return { linhas, W, H, zoom: menos * Math.min(vista.w / (W + (estreita ? 36 : 110)), vista.h / (H + MESA + 16)) };
    };
    // na ordem em que o programa criou; outra ordem (as altas juntas) ou as variáveis do lado, só quando a cena fica bem maior
    const altas = [...blocos].sort((a, b) => b.h - a.h);
    const ordens: [Bloco[], number][] = altas.every((b, i) => b === blocos[i]) ? [[blocos, 1]] : [[blocos, 1], [altas, 0.9]];
    return ordens
      .flatMap(([bs, menos]) => {
        const larguras = vista.emPe ? [1] : [Infinity, ...bs.map((_, i) => bs.slice(0, i + 1).reduce((s, b) => s + b.w + VX, 1)), ...bs.map((b) => b.w + 1)];
        return larguras.flatMap((l) => (bs.length && !estreita ? [partir(l, false, bs, menos), partir(l, true, bs, menos * 0.92)] : [partir(l, false, bs, menos)]));
      })
      .sort((a, b) => b.zoom - a.zoom)[0];
  };

  /** De cada passo, as estruturas que ficam grandes. As outras viram uma linha com o nome e os valores. */
  const grandes = new Map<number, Set<number>>();
  {
    const OBJETOS = -1;
    // para juntar o que as linhas usam, a letra pode ficar um pouco menor; para mostrar o resto, não
    const [bom, minimo] = estreita ? [0.45, 0.38] : [0.6, 0.5];
    const vivos = aVista;
    const usadas = (p: Passo) => {
      const nomes = new Set(p.daLinha);
      const s = new Set<number>();
      // os objetos que as variáveis da linha seguram, como peças de um desenho
      const seguros = new Set(variaveisDe(p).filter((v) => nomes.has(v.nome) && ehRef(v.valor)).map((v) => `o${v.valor.ref}`));
      for (const d of vivos(p)) if (d.cena?.pecas.some((q) => seguros.has(q.chave ?? '')) || d.marcas?.lidas.length || d.marcas?.escritas.length || d.nomes.some((n) => nomes.has(n.split('.').pop()!)) || grafos.get(p.passo)?.get(d.id)?.agora.some((a) => nomes.has(a.nome))) s.add(d.id);
      for (const [id, f] of fichas) if (vivos(p).some((d) => d.id === id) && ([...(p.objetos?.escritas ?? []), ...(p.objetos?.lidas ?? [])].some((x) => f.membros.has(x)) || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && f.membros.has(v.valor.ref)))) s.add(id);
      if (temObjetos(p) && (p.objetos?.escritas.length || p.objetos?.lidas.length || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && objetos!.onde.has(v.valor.ref)))) s.add(OBJETOS);
      return s;
    };
    const contas = new Map<string, number>();
    const zoomCom = (p: Passo, quais: Set<number>) => {
      const ds = vivos(p);
      const chave = ds.map((d) => (quais.has(d.id) ? `+${d.forma === 'grafo' ? `${d.cena?.largura}x${d.cena?.altura}` : ''}` : '') + d.id).join() + (temObjetos(p) ? `/${quais.has(OBJETOS)}` : '') + emLetras(p).map((x) => x.nome);
      let r = contas.get(chave);
      if (r === undefined) {
        const e = { passo: p, pecas: {} };
        const blocos = [...ds.filter((d) => quais.has(d.id)).map((d) => blocoDe(d, e)), ...emLetras(p).map((x) => blocoDeLetras(x, t, estreita))];
        if (objetos && temObjetos(p) && quais.has(OBJETOS)) blocos.push({ w: Math.max(200, objetos.w), h: objetos.h, por() {} });
        contas.set(chave, (r = repartir(blocos, ds.filter((d) => !quais.has(d.id)).map((d) => recolher(d, p, estreita)), []).zoom));
      }
      return r;
    };
    const ultimo = new Map<number, number>();
    let de = 0;
    let quais = new Set<number>();
    /** As que estavam grandes até aqui. */
    let estavam = new Set<number>();
    const fechar = (ate: number) => {
      // onde sobra lugar, ficam também as que foram usadas há menos tempo
      const outras = new Map<number, Passo[]>();
      let antes = '';
      for (const p of passos.slice(de, ate)) {
        const ids = [...vivos(p).map((d) => d.id), ...(temObjetos(p) ? [OBJETOS] : [])];
        if (ids.join() === antes) continue;
        antes = ids.join();
        for (const id of ids) if (!quais.has(id)) outras.set(id, [...(outras.get(id) ?? []), p]);
      }
      for (const [id, ps] of [...outras].sort(([a], [b]) => (ultimo.get(b) ?? -1) - (ultimo.get(a) ?? -1))) {
        const mais = new Set([...quais, id]);
        // a última que o programa usou fica à vista mesmo menor: a tela não fica sem estrutura nenhuma
        // e a que já estava grande só encolhe se a letra ficar pequena demais
        const chega = estavam.has(id) ? minimo : bom;
        if (ps.every((p) => !quais.size || zoomCom(p, mais) >= chega)) quais = mais;
      }
      for (let i = de; i < ate; i++) grandes.set(passos[i].passo, quais);
      estavam = quais;
    };
    passos.forEach((p, i) => {
      const agora = usadas(p);
      const juntas = new Set([...quais, ...agora]);
      if (i > de && juntas.size > quais.size && zoomCom(p, juntas) < minimo) {
        fechar(i);
        [de, quais] = [i, agora];
      } else quais = juntas;
      for (const id of agora) ultimo.set(id, i);
    });
    if (passos.length) fechar(passos.length);
  }

  const guardados = new WeakMap<Estado, { m: Atores; w: number; h: number; blocos: { x: number; y: number; w: number; h: number }[] }>();
  const montar = (e: Estado) => {
    let g = guardados.get(e);
    if (g) return g;
    const p = e.passo;
    const quais = grandes.get(p.passo);
    const todos = [...aVista(p)].sort((a, b) => t.ordem.get(a.id)! - t.ordem.get(b.id)!);
    const ds = todos.filter((d) => !quais || quais.has(d.id));
    const recolhidas = todos.filter((d) => !ds.includes(d)).map((d) => recolher(d, p, estreita));
    const blocos: Bloco[] = ds.map((d) => blocoDe(d, e));
    for (const x of emLetras(p)) blocos.push(blocoDeLetras(x, t, estreita));
    const tem = temObjetos(p) && (!quais || quais.has(-1));
    if (tem) blocos.push(blocoDeObjetos(e, objetos!, ultimo, soltos));
    else if (temObjetos(p)) recolhidas.push({ id: 'objetos', nome: 'objetos', texto: num(soltos(p).length) });
    const daAnonima = nomesDaAnonima(p);
    const noVertice = nosVertices(p, quais);
    // o que já tem o nome escrito em algum bloco à vista não ganha caixa
    const comNome = new Set(ds.flatMap((d, i) => (blocos[i].nomes ? [...blocos[i].nomes!] : d.cena ? (d.apontados ?? []).filter((a) => !a.campo).map((a) => a.nome) : [])));
    const seguros = new Set(variaveisDe(p).flatMap((v) => (ehRef(v.valor) && comNome.has(v.nome) ? [v.valor.ref] : [])));
    const caixas = caixasDe(p, undefined, (id) => seguros.has(id) || (tem && !!objetos?.onde.has(id)), estreita, ordem, comNome).filter((c) => !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome));
    const soltas = caixas.filter((c) => !daAnonima.has(c.nome));
    const cs = asQueCabem(soltas, p);
    if (soltas.length < caixas.length) blocos.push(blocoDaAnonima([...daAnonima].flatMap((n) => caixas.filter((c) => c.nome === n)), maximo));
    const melhor = repartir(blocos, recolhidas, cs, soltas.length - cs.length);
    const m: Atores = new Map();
    const lugares: { x: number; y: number; w: number; h: number }[] = [];
    let y = -melhor.H / 2;
    for (const l of melhor.linhas) {
      const h = Math.max(...l.map((b) => b.h));
      let x = -l.reduce((s, b) => s + b.w + VX, -VX) / 2;
      for (const b of l) {
        b.por(m, x + b.w / 2, y + h / 2);
        lugares.push({ x: x + b.w / 2, y: y + h / 2, w: b.w, h: b.h });
        x += b.w + VX;
      }
      y += h + VY;
    }
    // a casa que guarda um objeto aponta para o cartão dele
    if (tem)
      for (const d of ds.filter((d) => !fichas.has(d.id)))
        {
          const pares = (p.montao[String(d.id)]?.itens || []).slice(0, 300).flatMap((v, k) => {
            const chave = chaveDaCasa(d, p, e.pecas, 0, k);
            const [a, b] = [m.get(chave), ehRef(v) ? m.get(`no:${v.ref}`) : undefined];
            return a && b ? [{ chave, a, b }] : [];
          });
          // só quando todas as setas descem livres; uma ou outra solta confunde
          if (pares.some(({ a, b }) => b.y < a.y + 100)) continue;
          for (const { chave, a, b } of pares) {
          const de = { ...a, y: a.y + 24, no: true };
          m.set(`liga:${chave}`, novo({ forma: 'aresta', pontos: curva(de, { ...b, no: true }, 0), x: a.x, y: a.y, w: 3, seta: 1, apagado: 0.45, camada: -1 }));
          }
        }
    // sem variável nem estrutura, o que aparece é a saída
    if (!m.size) {
      const s = saidaNoEspaco(e.saida, estreita ? 370 : 900, estreita ? 480 : 340, estreita ? 28 : 34);
      if (s.linhas.length) {
        s.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: -s.larg / 2, y: (i - (s.linhas.length - 1) / 2) * s.salto, anc: 'e', texto: l, tam: s.tam, peso: 500 })));
        nota(m, 'saida', s.titulo, 0, (-(s.linhas.length - 1) / 2) * s.salto - 58);
      } else nota(m, 'saida', variaveisDe(e.passo).length ? 'nada escrito por enquanto' : 'nenhuma variável por enquanto', 0, 0);
    } else if (e.fim) {
      // no fim, o que o programa escreveu
      const s = saidaDoFim(e, melhor.W, melhor.H);
      const n = s.linhas.length;
      s.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: -s.larg / 2, y: -melhor.H / 2 - 34 - (n - i) * s.salto, anc: 'e', texto: l, tam: s.tam, peso: 500 })));
      if (n) nota(m, 'saida', s.titulo, 0, -melhor.H / 2 - 38 - (n + 1) * s.salto);
    }
    acomodarNomes(m);
    guardados.set(e, (g = { m, w: melhor.W, h: melhor.H, blocos: lugares }));
    return g;
  };
  /** O alto que fica livre: para a conta e, no fim, para as linhas da saída. */
  /** A saída no fim: o alto que sobra na tela depois de a cena ocupar a largura, com lugar para pelo menos quatro linhas. */
  const saidaDoFim = (e: Estado, w: number, h: number) => {
    const larg = Math.max(w + (estreita ? 36 : 110), estreita ? 400 : 700);
    const sobra = (vista.h * larg) / vista.w - h - 150;
    return saidaNoEspaco(e.saida, larg - 30, Math.max(estreita ? 200 : 162, Math.min(estreita ? 560 : 400, sobra)));
  };
  const daFaixa = (e: Estado) => MESA + aMaisNaFaixa(e, estreita);
  const alto = (e: Estado, w: number, h: number) => {
    if (!e.fim) return daFaixa(e);
    const s = saidaDoFim(e, w, h);
    return Math.max(MESA, 90 + (s.linhas.length + 1) * s.salto);
  };
  const focoDe = (e: Estado) => {
    const { m } = montar(e);
    for (const k of e.foco) {
      const a = m.get(k) ?? (k.startsWith('no:') ? [...m].find(([c]) => c.endsWith(`:o${k.slice(3)}`))?.[1] : undefined);
      if (a) return a;
    }
    return null;
  };
  return {
    cenario: 'geral',
    vies: 0.3,
    trilha: true,
    atores: (e) => montar(e).m,
    camera(e): Camera {
      const g = montar(e);
      const [w, h] = [Math.max(g.w + (estreita ? 36 : 110), estreita ? 400 : 700), Math.max(g.h + alto(e, g.w, g.h) + 16, estreita ? 520 : 430)];
      const y = -alto(e, g.w, g.h) / 2;
      const zoom = Math.min(vista.w / w, vista.h / h);
      const legivel = estreita ? 0.38 : 0.44;
      // sem nada em uso numa cena grande, a câmera mostra o começo dela
      const a = focoDe(e) ?? [...g.m.values()].find((x) => x.forma !== 'aresta' && x.forma !== 'moldura');
      if (zoom >= legivel || !a || e.fim) return { x: 0, y, z: 0, w, h };
      // não cabe com letra legível: a câmera chega no que está em uso
      const [vw, vh] = [vista.w / legivel, vista.h / legivel];
      const meio = (alvo: number, tudo: number, ve: number) => (ve >= tudo ? 0 : Math.max(-(tudo - ve) / 2, Math.min((tudo - ve) / 2, alvo)));
      return { x: meio(a.x, w, vw), y: y + meio(a.y - 40 - y, h, vh), z: 0, w: vw, h: vh, passeia: true };
    },
    ponto(e) {
      const g = montar(e);
      const a = focoDe(e);
      // em cima de um objeto ficam os nomes de quem aponta para ele
      if (a) return { x: a.x - a.w / 2 + 4, y: a.y + ((e.foco[0] ?? '').startsWith('no:') && a.forma === 'bloco' ? 1 : -1) * ((a.h || a.tam) / 2 + 4), z: -30 };
      return { x: -g.w / 2, y: -g.h / 2 - 20, z: -20 };
    },
    mesa(e) {
      const c = this.camera(e);
      return { x: c.x, y: c.y - c.h / 2 + 74, z: 0 };
    },
  };
}
