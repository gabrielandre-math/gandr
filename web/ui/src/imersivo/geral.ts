// O cenário para qualquer programa: cada estrutura do passo é um bloco, com o
// nome que tem no código, e as variáveis ficam em caixas embaixo. As que o
// núcleo já desenha (pilha, fila, lista, árvore, grafo, tabela...) chegam com
// as peças no lugar; vetor, tupla, conjunto e dicionário são casas; e os
// objetos que ninguém desenha viram cartões ligados por setas.
import { chaveDaCasa, cortar, filhosDe, valorDoObjeto, type Estado } from './acontecimentos';
import { aMaisNaFaixa, acomodarNomes, cantoLivre, fileiras, indicesNaCena, novo, saidaNoEspaco, type Arranjo, type Ator, type Atores, type Camera, type Vista } from './arranjo';
import { deLado, emPe as emPeNaTela } from './emPe';
import { andarNosGrafos, noGrafo, type NoGrafo } from './grafo';
import { acharPlanos, blocoDoPlano } from './plano';
import { ehRef, variaveisDe, type Apontado, type Desenho, type Passo, type Peca, type Valor, type Variavel } from './rastro';
import { letrasDe } from './casas';
import { emCasa, emTexto, ehOpcao, nomeDeObjeto, nomeDaChamada } from './nome';
import { doLado, emCimaDe, emEscala, fazerPlanta, type Bloco, type Peca as Montavel, type Planta } from './planta';
import { acharRetas, blocoDaReta } from './reta';
import { resumo } from '../paineis/usosDaGrade';

const CASA = 78;
const VAO = 7;
/** Quanto a peça do núcleo, feita para o painel, cresce na tela cheia. */
const CRESCE = 2.15;
/** O mais que uma casa cresce para caber o valor. */
const LARGA = 210;

/** Num vetor com objetos de classes diferentes e sem nome, a classe diz mais do que os números. */
const pelaClasse = (xs: Valor[], p: Passo) => {
  const os = xs.slice(0, 60).flatMap((x) => (ehRef(x) && p.montao[String(x.ref)]?.campos ? [x.ref] : []));
  return new Set(os.map((id) => p.montao[String(id)].classe)).size > 1 && os.some((id) => /^[-\d]/.test(nomeDeObjeto(p, id)));
};
/** Como cada casa se escreve. */
const escritaDe = (p: Passo, porClasse: boolean) => (v: Valor) => (porClasse && ehRef(v) ? (p.montao[String(v.ref)]?.classe ?? emCasa(v, p)) : emCasa(v, p));
const larguraDe = (letras: number, tam: number) => letras * tam * 0.6;
const num = (n: number) => n.toLocaleString('pt-BR');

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
  /** As letras dos nomes que param juntos numa casa. */
  maisNome: Map<number, number>;
  /** As dobras de uma fila de nós comprida: quantos nós por linha e o maior que ela fica assim. */
  dobradas: Map<number, { porLinha: number; w: number; h: number }[]>;
  /** Os vetores em que cada objeto é escrito pela classe dele, do começo ao fim. */
  pelaClasse: Set<number>;
  /** As letras do nome da estrutura. */
  titulo: Map<number, number>;
  /** O tamanho da árvore de um heap sem o vetor dele embaixo. */
  soArvore: Map<number, [number, number]>;
  /** As árvores que podem virar uma lista recuada, e o maior que ela fica assim. */
  recuada: Map<number, { w: number; h: number; vezes: number; contra: number }>;
  /** O mais de linhas e de colunas que cada tabela chega a ter. */
  tabela: Map<number, [number, number]>;
  /** Os vetores que guardam uma tabela, com o tanto de casas de cada linha dela. */
  dobra: Map<number, number>;
  /** As variáveis que já apontaram para uma linha e para uma coluna de cada tabela. */
  eixos: Map<number, [Set<string>, Set<string>]>;
}

/** Em que fileira o nome de cada índice fica, com `naLinha` casas por linha. */
const fileirasEm = (xs: { nome: string; valor: number }[], naLinha: number, passoX: number, total = Infinity) =>
  fileiras(xs.map((a) => ({ nome: a.nome, x: emQueCasa(a.valor, naLinha, total)[0] * passoX + emQueCasa(a.valor, naLinha, total)[1] * 1e5 })), 26);
/** A coluna e a linha de uma posição. A que passa da última casa fica do lado dela, e não na linha de baixo. */
const emQueCasa = (k: number, naLinha: number, total: number): [number, number] =>
  k < 0 ? [k, 0] : k > 0 && k === total && k % naLinha === 0 ? [naLinha, k / naLinha - 1] : [k % naLinha, Math.floor(k / naLinha)];
/** O tamanho de cada casa de um vetor. */
function medidaDaCasa(t: Tamanhos, id: number, estreita: boolean) {
  const maximo = t.itens.get(id) || 1;
  return tamanhoDaCasa(t.letras.get(id) || 1, estreita ? 60 : maximo > 12 ? 64 : CASA, 26);
}
/** Em quantas casas por linha `n` casas podem ser divididas: numa linha só, em duas, em três... */
const divisoes = (n: number, linhas = 6) => [...new Set(Array.from({ length: Math.min(linhas, Math.ceil(n / 2)) || 1 }, (_, i) => Math.ceil(Math.max(1, n) / (i + 1))))];
/** Um vetor com mais casas do que isto mostra uma parte de cada vez: menos quando as casas são largas. */
const casasAVista = (estreita: boolean, w: number) => Math.max(16, Math.floor((estreita ? 2700 : 4300) / (w + VAO)));
/** Até este tanto de casas, o vetor fica numa linha só enquanto der para ler. */
const CURTO = { pc: 16, telefone: 10 };

/** A casa de uma letra. */
const LETRA = 60;
/** Quantas letras de um texto ficam à vista de uma vez. */
const LETRAS = 48;
interface EmLetras {
  nome: string;
  /** As letras à vista, a partir da posição `de`. */
  letras: string[];
  de: number;
  /** Quantas letras o texto inteiro tem. */
  total: number;
  indices: { nome: string; valor: number; campo?: boolean; guarda?: boolean }[];
  passadas: number[][];
  trecho?: [number, number];
}
/** O que quem chamou a função de agora deixou à vista enquanto espera por ela. */
const moldeDe = (p: Passo) => p.molde ?? p;
const daEspera = new WeakMap<Passo, { letras: EmLetras[]; desenhos: Set<number>; variaveis: Variavel[] }>();
/** As variáveis de quem chamou a função de agora que a linha que espera ainda vai usar. */
export const variaveisEmEspera = (p: Passo): Variavel[] => daEspera.get(moldeDe(p))?.variaveis ?? [];
/** Os textos que já apareceram abertos em letras e que a função de agora ainda segura, sem ler nenhuma. */
const paradas = new WeakMap<Passo, EmLetras[]>();
/** Os textos que a função de agora lê letra por letra, os de quem espera por ela e os que só continuam abertos. */
const emLetras = (p: Passo): EmLetras[] => [...letrasDaFuncao(p), ...(daEspera.get(moldeDe(p))?.letras ?? []), ...(paradas.get(moldeDe(p)) ?? [])];

/**
 * Numa função que só faz uma conta, a tabela e os textos de quem espera o
 * resultado continuam na tela, com os índices no lugar. Numa recursão vale só a
 * chamada de agora, senão as metades de cada andar se amontoam.
 */
export function anotarEspera(passos: Passo[]) {
  const viam: { letras: EmLetras[]; desenhos: Map<number, Desenho>; daLinha: string[]; recebidos: Set<string | undefined> }[] = [];
  for (const p of passos) {
    const n = p.quadros.length;
    viam.length = Math.min(viam.length, n);
    // o que chegou inteiro num parâmetro já está na tela com o nome dele
    const entrou = !viam[n - 1];
    const recebidos = entrou ? new Set(p.quadros[n - 1]?.variaveis.map((v) => v.valor.texto)) : viam[n - 1].recebidos;
    viam[n - 1] = { letras: letrasDaFuncao(p), desenhos: new Map(p.desenhos.filter((d) => !d.espera).map((d) => [d.id, d])), daLinha: p.daLinha ?? [], recebidos };
    if (n < 2) continue;
    const nomes = new Set(p.quadros[n - 1].variaveis.map((v) => v.nome));
    const [daqui, globais] = [new Set(nomes), new Set(p.globais.map((v) => v.nome))];
    const funcoes = new Set([p.quadros[n - 1].funcao]);
    const [letras, quais, variaveis]: [EmLetras[], Map<number, Desenho>, Variavel[]] = [[], new Map(), []];
    for (let k = n - 2; k >= 0; k--) {
      if (funcoes.has(p.quadros[k].funcao)) continue;
      funcoes.add(p.quadros[k].funcao);
      for (const x of viam[k]?.letras ?? [])
        if (!nomes.has(x.nome) && !viam[n - 1].letras.some((y) => y.nome === x.nome)) {
          letras.push({ ...x, indices: x.indices.filter((i) => !nomes.has(i.nome)) });
          nomes.add(x.nome);
        }
      for (const [id, d] of viam[k]?.desenhos ?? []) if (!quais.has(id)) quais.set(id, d);
      // as contas de quem chamou: a linha que espera ainda vai usar estas variáveis
      for (const v of p.quadros[k].variaveis)
        if (viam[k]?.daLinha.includes(v.nome) && !viam[k + 1]?.recebidos.has(v.valor.texto) && !ehRef(v.valor) && v.valor.tipo !== 'nulo' && !daqui.has(v.nome) && !globais.has(v.nome)) {
          daqui.add(v.nome);
          variaveis.push(v);
        }
    }
    for (const [i, d] of p.desenhos.entries()) {
      const antes = d.espera ? quais.get(d.id) : undefined;
      if (antes && !d.apontados?.length) p.desenhos[i] = { ...d, apontados: antes.apontados?.filter((a) => !nomes.has(a.nome)) };
    }
    daEspera.set(p, { letras, desenhos: new Set(quais.keys()), variaveis });
  }
}

/** Um texto que o programa já abriu em letras continua aberto, no lugar dele, enquanto alguma variável à vista o segura. */
function anotarParadas(passos: Passo[]) {
  const [abertos, nomes] = [new Set<string>(), new Set<string>()];
  const abertosEm = (p: Passo) => (p.letras ?? []).flatMap((x) => (x.total > 1 ? [[x.nome, textoDe(p, x.nome) ?? '']] : [])).filter(([, t]) => t);
  for (const p of passos) for (const [nome, t] of abertosEm(p)) [abertos.add(t), nomes.add(nome)];
  if (!abertos.size) return;
  const jaAbriram = new Set<string>();
  for (const p of passos) {
    for (const [, t] of abertosEm(p)) jaAbriram.add(t);
    const ja = new Set([...letrasDaFuncao(p), ...(daEspera.get(p)?.letras ?? [])].map((x) => x.nome));
    const dentro = new Set([...ja].map((n) => textoDe(p, n)));
    // o de quem espera pode não ter mais nome aqui: vale o que está escrito nele
    for (const x of daEspera.get(p)?.letras ?? []) if (x.letras.length === x.total) dentro.add(x.letras.join(''));
    const isto = variaveisDe(p).find((v) => v.nome === 'isto')?.valor;
    const campos = ehRef(isto) ? Object.keys(p.montao[String(isto.ref)]?.campos ?? {}).map((c) => `isto.${c}`) : [];
    const mais: EmLetras[] = [];
    for (const nome of [...variaveisDe(p).map((v) => v.nome), ...campos]) {
      const t = ja.has(nome) ? null : textoDe(p, nome);
      // com o mesmo nome, já desde o começo; com outro (o parâmetro que o recebeu), depois de abrir
      if (!t || !(jaAbriram.has(t) || (abertos.has(t) && nomes.has(nome))) || dentro.has(t)) continue;
      dentro.add(t);
      const todas = letrasDe(t);
      mais.push({ nome, letras: todas.slice(0, LETRAS), de: 0, total: todas.length, indices: [], passadas: [] });
    }
    if (mais.length) paradas.set(p, mais);
  }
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
/** Está fora do trecho em que a função trabalha? A posição que uma variável aponta (o pivô, no fim do trecho) está em jogo. */
const foraDoTrecho = (t: [number, number] | undefined, k: number, apontados: Pick<Apontado, 'valor' | 'guarda'>[] = []) => !!t && (k < t[0] || k > t[1]) && !apontados.some((a) => a.valor === k && !a.guarda);
const FORA = 0.72;

function medir(passos: Passo[], estreita: boolean): Tamanhos {
  const t: Tamanhos = { itens: new Map(), letras: new Map(), chaves: new Map(), cena: new Map(), ordem: new Map(), nomes: new Map(), textos: new Map(), linha: new Map(), maisNome: new Map(), dobradas: new Map(), pelaClasse: new Set(), titulo: new Map(), eixos: new Map(), tabela: new Map(), soArvore: new Map(), recuada: new Map(), antes: new Set(), depois: new Set(), dobra: new Map() };
  const maior = (m: Map<number, number>, id: number, n: number) => m.set(id, Math.max(m.get(id) ?? 0, n));
  const vistos = new Set<unknown>();
  const emFila = new Map<number, number>();
  const maisCheio = new Map<number, number>();
  const medidos = new Map<number, Set<unknown>>();
  for (const p of passos) {
    for (const x of emLetras(p)) {
      const [n, c] = t.textos.get(x.nome) ?? [0, 0];
      t.textos.set(x.nome, [Math.max(n, x.letras.length), c]);
      for (const i of x.indices) if (i.valor < 0 || i.valor >= x.total) (i.valor < 0 ? t.antes : t.depois).add(x.nome);
    }
    for (const d of p.desenhos) {
      if (!t.ordem.has(d.id)) t.ordem.set(d.id, t.ordem.size);
      if (d.dobra) t.dobra.set(d.id, d.dobra);
      maior(t.titulo, d.id, textoDoTitulo(d).length);
      if (d.cena) {
        const c = t.cena.get(d.id) || [0, 0];
        const agora = estreita ? emPeNaTela(d) : d.cena;
        if (d.forma === 'grafo') {
          // enquanto é montado, um grafo é uma fileira de vértices soltos, bem mais larga: vale a forma com mais ligações
          const cheio = d.cena.pecas.reduce((n, q) => n + (q.tipo === 'linha' ? 1 : ehNo(q) ? 1e3 : 0), 0);
          if (cheio >= (maisCheio.get(d.id) ?? 0)) t.cena.set(d.id, cheio > (maisCheio.get(d.id) ?? 0) ? [agora.largura, agora.altura] : [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
          maisCheio.set(d.id, Math.max(cheio, maisCheio.get(d.id) ?? 0));
        } else t.cena.set(d.id, [Math.max(c[0], agora.largura), Math.max(c[1], agora.altura)]);
        if (estreita && d.forma === 'árvore') {
          const r = deLado(d);
          const m = t.recuada.get(d.id) ?? { w: 0, h: 0, vezes: 0, contra: 0 };
          m.vezes++;
          // um filho sozinho, de um lado do pai, diz se é o esquerdo ou o direito: só passa enquanto a árvore é montada
          if (!r || r.deUm) m.contra++;
          if (r) [m.w, m.h] = [Math.max(m.w, r.largura), Math.max(m.h, r.altura)];
          t.recuada.set(d.id, m);
        }
        const so = soArvore(d.cena);
        if (so) t.soArvore.set(d.id, [Math.max(t.soArvore.get(d.id)?.[0] ?? 0, so.largura), Math.max(t.soArvore.get(d.id)?.[1] ?? 0, so.altura)]);
        // o que é sempre uma fila, com no máximo um ou outro nó solto, pode dobrar
        const { fs, maior: m } = fileirasDeNos(d.cena);
        const soltos = fs.reduce((n, f, i) => n + (i === m ? 0 : f.nos.length), 0);
        emFila.set(d.id, soltos > 2 || fs.length > 2 || emFila.get(d.id) === 0 ? 0 : Math.max(emFila.get(d.id) ?? 1, fs[m]?.nos.length ?? 1));
        continue;
      }
      const naLinha = new Map<number, number>();
      for (const a of d.apontados ?? []) if (a.eixo === 0) naLinha.set(a.valor, (naLinha.get(a.valor) ?? -1) + a.nome.length + 1);
      for (const n of naLinha.values()) maior(t.linha, d.id, n);
      if (d.forma !== 'matriz') {
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        for (const a of d.apontados ?? []) if (cabeNoVetor(a, n) && (a.valor < 0 || a.valor >= n)) (a.valor < 0 ? t.antes : t.depois).add(d.id);
      } else {
        const eixos = t.eixos.get(d.id) ?? [new Set(), new Set()];
        for (const a of d.apontados ?? []) eixos[a.eixo].add(a.nome);
        t.eixos.set(d.id, eixos);
      }
      if (d.forma === 'matriz') {
        const [l, c] = t.tabela.get(d.id) ?? [1, 1];
        t.tabela.set(d.id, [Math.max(l, d.grade!.length), Math.max(c, ...d.grade!.map((x) => p.montao[String(x)]?.itens?.length ?? 0))]);
      }
      const ids = d.forma === 'matriz' ? d.grade! : [d.id];
      for (const id of ids) {
        const o = p.montao[String(id)];
        if (!o || medidos.get(d.id)?.has(o)) continue;
        // o mesmo vetor pode ser a linha de uma tabela e ter o nome dele também
        (medidos.get(d.id) ?? medidos.set(d.id, new Set()).get(d.id)!).add(o);
        const xs = o.itens || (o.entradas || []).map((e) => e[1]);
        maior(t.itens, d.id, xs.length);
        if (pelaClasse(xs, p)) t.pelaClasse.add(d.id);
        const escrita = escritaDe(p, t.pelaClasse.has(d.id));
        for (const x of xs.slice(0, 300)) maior(t.letras, d.id, escrita(x).length);
        for (const e of (o.entradas || []).slice(0, 300)) maior(t.chaves, d.id, resumo(e[0], p.montao).length);
      }
    }
  }
  for (const [id, n] of emFila) if (n > 3) t.dobradas.set(id, [2, 3, 4].filter((k) => n / k >= 1.5).map((k) => ({ porLinha: Math.ceil(n / k), w: 0, h: 0 })));
  // com o tamanho das casas decidido, quantas fileiras de nomes cabem embaixo delas
  const quantas = (xs: { nome: string; valor: number }[], passoX: number) => 1 + Math.max(-1, ...fileirasEm(xs, 1e6, passoX));
  for (const p of passos) {
    for (const x of emLetras(p)) {
      const [n, c] = t.textos.get(x.nome)!;
      t.textos.set(x.nome, [n, Math.max(c, quantas(x.indices.map((i) => ({ ...i, valor: i.valor - x.de })), LETRA + VAO))]);
    }
    for (const d of p.desenhos) {
      if (d.cena && !vistos.has(d.cena)) {
        vistos.add(d.cena);
        for (const x of t.dobradas.get(d.id) ?? []) {
          const c = dobrar(d.cena, x.porLinha);
          [x.w, x.h] = [Math.max(x.w, c.largura), Math.max(x.h, c.altura)];
        }
      }
      if (d.apontados?.length && !d.cena && d.forma !== 'matriz') {
        const juntos = new Map<number, number>();
        const n = p.montao[String(d.id)]?.itens?.length ?? 0;
        const cabem = d.apontados.filter((a) => cabeNoVetor(a, n));
        for (const a of cabem) juntos.set(a.valor, (juntos.get(a.valor) ?? -1) + a.nome.length + 1);
        maior(t.maisNome, d.id, Math.max(0, ...juntos.values()));
        maior(t.nomes, d.id, quantas(cabem, medidaDaCasa(t, d.id, estreita).w + VAO));
      } else if (d.apontados?.length && !d.cena) {
        // na tabela de casas juntas, a mais apertada
        maior(t.nomes, d.id, quantas(d.apontados.filter((a) => a.eixo === 1), tamanhoDaCasa(t.letras.get(d.id) || 1, 46, 14).w + VAO));
      }
    }
  }
  return t;
}

const tamanhoDaCasa = (letras: number, casa = CASA, folga = 30) => {
  // um texto comprido vem em letra um pouco menor, e a casa cresce até um limite
  const tam = letras > 10 ? 24 : 30;
  const w = Math.min(tam < 30 ? LARGA + 120 : LARGA, Math.max(casa, larguraDe(letras, tam) + folga));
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

/**
 * Vetor, tupla e conjunto: casas em linha, com a posição embaixo. Vetores
 * paralelos, lidos com o mesmo índice, ficam um embaixo do outro com as mesmas
 * colunas, e a posição aparece uma vez só.
 */
function blocosDeCasas(ds: Desenho[], e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean, emPe = false): Bloco[] {
  const p = e.passo;
  const vs = ds.map((d) => p.montao[String(d.id)]?.itens || []);
  const escritas = ds.map((d) => escritaDe(p, t.pelaClasse.has(d.id)));
  const tamanho = Math.max(...vs.map((xs) => xs.length));
  const maximo = Math.max(1, ...ds.map((d, i) => t.itens.get(d.id) || vs[i].length));
  const { w, cabe, tam } = ds.map((d) => medidaDaCasa(t, d.id, estreita)).reduce((a, b) => (b.w > a.w ? b : a));
  const comPosicao = ds[0].forma !== 'conjunto';
  const cabem = Math.min(maximo, casasAVista(estreita, w));
  const quem = ds.find((d) => d.marcas?.escritas.length || d.marcas?.lidas.length) ?? ds.find((d) => d.apontados?.length) ?? ds[0];
  const [de, ate] = janela(quem, 0, tamanho, cabem);
  const nomes = comPosicao ? Math.max(...ds.map((d) => t.nomes.get(d.id) || 0)) : 0;
  const indices: Apontado[] = [];
  if (comPosicao) for (const d of ds) for (const a of d.apontados || []) if (cabeNoVetor(a, tamanho) && (a.valor >= de || !de) && (a.valor < ate || ate === tamanho) && !indices.some((i) => i.nome === a.nome)) indices.push(a);
  const escritos = new Set(indices.filter((a) => !a.campo).map((a) => a.nome));
  // o lugar de um índice que passa do começo ou do fim
  const [antes, depois] = [t.antes, t.depois].map((q) => comPosicao && ds.some((d) => q.has(d.id)));
  const junto = ds.length > 1;
  const alto = junto ? 64 : CASA;
  const letrasDoTitulo = Math.max(...ds.map((d) => t.titulo.get(d.id) ?? 0));
  const pequeno = maximo <= CURTO[estreita ? 'telefone' : 'pc'];
  /** O nome de cada vetor do lado dele, ou em cima. */
  const forma = (naLinha: number, linhas: number, doLado: boolean): Bloco => {
    const margem = doLado ? larguraDe(letrasDoTitulo, 25) + 34 : 0;
    const casas = Math.min(cabem, naLinha) * (w + VAO) - VAO;
    const [fa, fd] = [antes, depois].map((q) => (q ? Math.min(w + VAO, 60) : 0));
    // de uma casa até a do vetor de baixo, e de uma linha até a outra
    const passo = alto + (doLado ? VAO : 48);
    const passoY = (ds.length - 1) * passo + alto + (comPosicao ? 46 : VAO) + nomes * 32;
    const W = Math.max(casas + margem, doLado ? 0 : larguraDe(letrasDoTitulo, 25), 180) + fa + fd;
    const topoDoTitulo = doLado ? 0 : 44;
    const H = topoDoTitulo + linhas * passoY + (linhas - 1) * (doLado ? 12 : junto ? 40 : 0) + (cortada ? 34 : 0);
    return {
      w: W,
      h: H,
      letra: tam / 30,
      // nomes compridos: quebrar em duas linhas custa menos do que encolher a letra
      perde: linhas < 2 ? 0 : pequeno ? (w > 110 ? 0.1 : 0.34) + 0.08 * linhas : 0.04 * linhas,
      nomes: escritos,
      por(m, x, y) {
        const esq = x - W / 2 + margem + fa;
        const topo = y - H / 2 + topoDoTitulo + alto / 2;
        const f = fileirasEm(indices.map((a) => ({ ...a, valor: a.valor - de })), naLinha, w + VAO, tamanho - de);
        const emX = (k: number) => esq + w / 2 + ((k - de) % naLinha) * (w + VAO);
        const emY = (k: number, i: number) => topo + Math.floor((k - de) / naLinha) * (passoY + (doLado ? 12 : junto ? 40 : 0)) + i * passo;
        ds.forEach((d, i) => {
          const xs = vs[i];
          if (doLado) m.set(`bloco:${d.id}`, novo({ forma: 'texto', x: esq - fa - 34, y: emY(de, i), anc: 'd', texto: textoDoTitulo(d), tam: 25, peso: 600, apagado: 0.2 }));
          else titulo(m, d, esq, emY(de, i) - alto / 2 - (junto ? 24 : 32), 'e', W - fa - fd);
          const usadas = new Set((d.marcas?.passadas || []).flatMap(([a, b]) => Array.from({ length: Math.max(0, Math.min(b, ate) - Math.max(a, de) + 1) }, (_, j) => Math.max(a, de) + j)));
          for (let k = de; k < Math.min(ate, xs.length); k++) {
            const fora = foraDoTrecho(d.trecho, k, indices);
            m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: emX(k), y: emY(k, i), w, h: alto, esp: 28, texto: cortar(escritas[i](xs[k]), cabe), tam, apagado: fora ? FORA : xs[k].texto === 'falso' && xs[k].tipo === 'lógico' ? 0.5 : 0, usado: usadas.has(k) && !fora ? 1 : 0, entra: [0, -70], sai: [0, -70] }));
          }
          if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: emX(de), y: emY(de, i), w, h: alto, oco: 1, apagado: 0.4, texto: '', tam: 20 }));
        });
        const numero = (k: number, cx: number, cy: number) => {
          const aqui = indices.filter((a) => a.valor === k);
          // a posição é uma só, mas quem procura a de cada vetor acha o lugar dela
          ds.forEach((d, i) => m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: cx, y: cy + 24, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6, alfa: i ? 0 : 1 })));
          aqui.forEach((a) => m.set(`indice:${ds[0].id}:${a.nome}`, novo({ forma: 'texto', x: cx, y: cy + 54 + f[indices.indexOf(a)] * 32, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
        };
        if (comPosicao) {
          for (let k = de; k < ate; k++) numero(k, emX(k), emY(k, ds.length - 1) + alto / 2);
          // `topo` numa pilha cheia, `fim` depois da última casa, `j` antes da primeira: não tem casa ali, e o nome diz a posição
          for (const k of [-1, tamanho])
            if (indices.some((a) => a.valor === k)) {
              const [c, l] = emQueCasa(k < 0 ? k : k - de, naLinha, tamanho - de);
              const cx = c < 0 ? esq - fa / 2 : c >= Math.min(cabem, naLinha) ? esq + casas + fd / 2 : esq + w / 2 + c * (w + VAO);
              numero(k, cx, emY(de + l * naLinha, ds.length - 1) + alto / 2);
            }
        }
        if (cortada && ate - de < tamanho) nota(m, `faixa:${ds[0].id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(tamanho)}`, x, y + H / 2 - 12);
      },
    };
  };
  const cortada = maximo > cabem;
  // as casas de quem guarda objetos ficam uma embaixo da outra, cada uma do lado do cartão dela
  const deCima = (): Bloco => {
    const [d, xs] = [ds[0], vs[0]];
    const [passo, margem] = [alto + VAO, 44 + larguraDe(t.maisNome.get(d.id) ?? 0, 26) + 16];
    const [W, H] = [Math.max(w, larguraDe(letrasDoTitulo, 25)) + margem, 44 + (antes ? 44 : 0) + cabem * passo + (depois ? 44 : 0) + (cortada ? 34 : 0)];
    return {
      w: W,
      h: H,
      letra: tam / 30,
      nomes: escritos,
      por(m, x, y) {
        titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
        const cx = x - W / 2 + margem + w / 2;
        const usadas = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
        const topo = y - H / 2 + 44 + (antes ? 44 : 0) + alto / 2;
        for (let k = antes && !de ? -1 : de; k <= Math.min(ate, xs.length); k++) {
          const casa = k >= 0 && k < Math.min(ate, xs.length);
          const aqui = indices.filter((a) => a.valor === k);
          if (!casa && !aqui.length) continue;
          const cy = topo + (k < 0 ? -alto / 2 - 24 : casa ? (k - de) * passo : (k - de) * passo - alto / 2 + 18);
          const fora = foraDoTrecho(d.trecho, k, indices);
          if (casa) m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: cx, y: cy, w, h: alto, esp: 28, texto: cortar(escritas[0](xs[k]), cabe), tam, apagado: fora ? FORA : 0, usado: usadas(k) && !fora ? 1 : 0, entra: [0, 60], sai: [0, 60] }));
          m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: cx - w / 2 - 22, y: cy, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
          let ox = cx - w / 2 - 40;
          for (const a of aqui) {
            m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 26, peso: 700, camada: 3 }));
            ox -= larguraDe(a.nome.length + 1, 26);
          }
        }
        if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: cx, y: topo, w, h: alto, oco: 1, apagado: 0.4 }));
        if (cortada && ate - de < tamanho) nota(m, `faixa:${d.id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(tamanho)}`, x, y + H / 2 - 12);
      },
    };
  };
  // `v[l * 5 + c]`: cada linha da tabela é uma linha de casas
  const daTabela = junto ? undefined : t.dobra.get(ds[0].id);
  if (daTabela && !cortada && cabem % daTabela === 0) return [{ ...forma(daTabela, cabem / daTabela, false), perde: 0 }];
  if (emPe && !junto) return [deCima(), ...divisoes(cabem).map((n) => forma(n, Math.ceil(cabem / n), false))];
  return divisoes(cabem).flatMap((n) => {
    const linhas = Math.ceil(cabem / n);
    return junto ? [forma(n, linhas, true), forma(n, linhas, false)] : [forma(n, linhas, false)];
  });
}

/** Um texto que o programa lê letra por letra: uma casa para cada letra. */
function blocosDeLetras(x: EmLetras, t: Tamanhos, estreita: boolean): Bloco[] {
  const [maximo, nomes] = t.textos.get(x.nome)!;
  const w = LETRA;
  const passoY = 72 + 44 + nomes * 32;
  const cortado = x.letras.length < x.total;
  const [antes, depois] = [t.antes, t.depois].map((q) => (q.has(x.nome) ? 52 : 0));
  return divisoes(maximo, 4).map((naLinha) => {
    const linhas = Math.ceil(maximo / naLinha);
    const [W, H] = [naLinha * (w + VAO) - VAO, 44 + linhas * passoY + (cortado ? 30 : 0)];
    return {
      w: Math.max(W, 180) + antes + depois,
      h: H,
      perde: linhas < 2 ? 0 : maximo <= CURTO[estreita ? 'telefone' : 'pc'] ? 0.34 + 0.08 * linhas : 0.04 * linhas,
      nomes: new Set([x.nome, ...x.indices.filter((i) => !i.campo).map((i) => i.nome)]),
      por(m, cx, cy) {
        const [x0, y0] = [cx - W / 2 + (antes - depois) / 2, cy - H / 2 + 44];
        m.set(`nome:${x.nome}`, novo({ forma: 'texto', x: x0, y: cy - H / 2 + 12, anc: 'e', texto: x.nome, tam: 25, peso: 600, apagado: 0.2 }));
        const f = fileirasEm(x.indices.map((i) => ({ ...i, valor: i.valor - x.de })), naLinha, w + VAO, x.letras.length);
        const numero = (k: number, px: number, py: number) => {
          const aqui = x.indices.filter((i) => i.valor === k);
          m.set(`num:${x.nome}:${k}`, novo({ forma: 'texto', x: px, y: py + 58, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
          aqui.forEach((a) => m.set(`indice:${x.nome}:${a.nome}`, novo({ forma: 'texto', x: px, y: py + 88 + f[x.indices.indexOf(a)] * 32, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
        };
        x.letras.forEach((l, i) => {
          const k = x.de + i;
          const [px, py] = [x0 + (i % naLinha) * (w + VAO) + w / 2, y0 + Math.floor(i / naLinha) * passoY + 36];
          const fora = foraDoTrecho(x.trecho, k, x.indices);
          m.set(`letra:${x.nome}:${k}`, novo({ x: px, y: py, w, h: 72, esp: 24, texto: l === ' ' ? '␣' : l, tam: 34, apagado: fora ? FORA : l === ' ' ? 0.5 : 0, usado: !fora && x.passadas.some(([a, b]) => k >= a && k <= b) ? 1 : 0, entra: [0, -60] }));
          numero(k, px, py);
        });
        for (const k of [-1, x.total])
          if (x.indices.some((i) => i.valor === k)) {
            const [c, l] = emQueCasa(k < 0 ? k : k - x.de, naLinha, x.letras.length);
            numero(k, c < 0 ? x0 - antes / 2 : c >= naLinha ? x0 + W + depois / 2 : x0 + c * (w + VAO) + w / 2, y0 + l * passoY + 36);
          }
        if (cortado) nota(m, `faixa:${x.nome}`, `letras ${num(x.de)} a ${num(x.de + x.letras.length - 1)} de ${num(x.total)}`, x0 + W / 2, cy + H / 2 - 12);
      },
    };
  });
}

/** Dicionário: a chave e o valor, um par ao lado do outro. */
function blocosDePares(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean): Bloco[] {
  const p = e.passo;
  const xs = p.montao[String(d.id)]?.entradas || [];
  const maximo = t.itens.get(d.id) || xs.length;
  const [wc, wv] = [tamanhoDaCasa(t.chaves.get(d.id) || 1), tamanhoDaCasa(t.letras.get(d.id) || 1)];
  const w = wc.w + 5 + wv.w;
  const cabem = Math.min(Math.max(1, maximo), estreita ? 20 : 30);
  const [de, ate] = janela(d, 0, xs.length, cabem);
  return [1, 2, 3, 4].filter((c) => c === 1 || Math.ceil(cabem / c) > 1).map((colunas) => {
    const linhas = Math.ceil(cabem / colunas);
    const [passoX, passoY, h] = [w + 40, 70, 62];
    const W = colunas * passoX - 40;
    const H = 44 + linhas * passoY + (maximo > cabem ? 34 : 0);
    return {
      w: Math.max(W, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180),
      h: H,
      letra: (Math.min(wc.tam - 1, wv.tam) - 1) / 30,
      por(m, x, y) {
        titulo(m, d, x - W / 2, y - H / 2 + 12, 'e', W);
        for (let k = de; k < ate; k++) {
          const x0 = x - W / 2 + Math.floor((k - de) / linhas) * passoX;
          const cy = y - H / 2 + 44 + h / 2 + ((k - de) % linhas) * passoY;
          const chave = chaveDaCasa(d, p, e.pecas, 0, k);
          m.set(`chave:${chave}`, novo({ x: x0 + wc.w / 2, y: cy, w: wc.w, h, esp: 20, texto: cortar(resumo(xs[k][0], p.montao), wc.cabe), tam: wc.tam - 2, apagado: 0.3, entra: [-60, 0] }));
          m.set(chave, novo({ x: x0 + wc.w + 5 + wv.w / 2, y: cy, w: wv.w, h, esp: 26, texto: cortar(emCasa(xs[k][1], p), wv.cabe), tam: wv.tam - 1, entra: [60, 0] }));
        }
        if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: x - W / 2 + w / 2, y: y - H / 2 + 44 + h / 2, w, h, oco: 1, apagado: 0.4 }));
        if (ate - de < xs.length) nota(m, `faixa:${d.id}`, `${num(de + 1)} a ${num(ate)} de ${num(xs.length)} chaves`, x, y + H / 2 - 12);
      },
    };
  });
}

/** As palavras que dão nome às linhas e às colunas de uma tabela. */
type Lados = [EmLetras | null, EmLetras | null];
/** `a[i - 1]` comparado com `b[j - 1]` para preencher `m[i][j]`: as letras de `a` são as linhas de `m`, e as de `b`, as colunas. */
function ladosDe(d: Desenho, p: Passo, t: Tamanhos, letras: EmLetras[]): Lados {
  const eixos = t.eixos.get(d.id);
  if (!eixos || !d.grade) return [null, null];
  const tamanhos = [d.grade.length, Math.max(0, ...d.grade.map((l) => p.montao[String(l)]?.itens?.length ?? 0))];
  const [l, c] = [0, 1].map((eixo) => letras.find((x) => {
    const sobra = tamanhos[eixo] - x.total;
    return x.letras.length === x.total && tamanhos[eixo] > 1 && (sobra === 0 || sobra === 1) && p.usos?.[x.nome]?.some((i) => eixos[eixo].has(i) && !eixos[1 - eixo].has(i));
  }) ?? null);
  return l && c && l.nome === c.nome ? [null, null] : [l, c];
}

/** Uma tabela dentro de uma cena com outras estruturas. */
function blocosDeTabela(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean, [daLinha, daColuna]: Lados = [null, null]): Bloco[] {
  const p = e.passo;
  const linhasDela = (d.grade ?? []).map((l) => p.montao[String(l)]?.itens || []);
  const colunas = Math.max(1, ...linhasDela.map((l) => l.length));
  // o lugar é o da maior que ela fica: as outras estruturas não andam enquanto ela cresce
  const [maisLinhas, maisColunas] = t.tabela.get(d.id) ?? [linhasDela.length, colunas];
  const LADO = 50;
  return [false, true].map((junta) => {
    // muitas colunas ou linhas: casas menores, com a mesma letra
    const { w, cabe, tam } = tamanhoDaCasa(t.letras.get(d.id) || 1, junta ? 46 : 64, junta ? 14 : 30);
    const alto = junta ? 48 : 64;
    const cabemL = estreita ? 16 : 14;
    const cabemC = Math.max(3, Math.floor((estreita ? 860 : 1500) / (w + VAO)));
    const [l0, l1] = janela(d, 0, linhasDela.length, cabemL);
    const [c0, c1] = janela(d, 1, colunas, cabemC);
    const [passoX, passoY] = [w + VAO, alto + VAO];
    // o nome do índice da linha fica à esquerda do número dela
    const margem = 54 + larguraDe(Math.max(2, t.linha.get(d.id) ?? 0), 26) + (daLinha ? LADO : 0);
    // dois nomes na mesma coluna ficam um em cima do outro
    const cabeca = 44 + 76 + Math.max(0, (t.nomes.get(d.id) ?? 1) - 1) * 30 + (daColuna ? LADO : 0);
    const parte = l1 - l0 < linhasDela.length || c1 - c0 < colunas;
    const [W, H] = [Math.min(cabemC, maisColunas) * passoX + margem, cabeca + Math.min(cabemL, maisLinhas) * passoY + (cabemL < maisLinhas || cabemC < maisColunas ? 34 : 0) + (daLinha ? 30 : 0)];
    const [is, js] = [0, 1].map((eixo) => (d.apontados ?? []).filter((a) => a.eixo === eixo && a.valor >= (eixo ? c0 : l0) && a.valor < (eixo ? c1 : l1)));
    return {
      w: W,
      h: H,
      letra: (tam - 2) / 30,
      perde: junta ? 0.06 : 0,
      nomes: new Set([...[...is, ...js].filter((a) => !a.campo).map((a) => a.nome), ...[daLinha, daColuna].flatMap((x) => (x ? [x.nome] : []))]),
      por(m, x, y) {
        titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
        const x0 = x - W / 2 + margem + w / 2;
        const y0 = y - H / 2 + cabeca + alto / 2;
        const doLado = x0 - w / 2 - 26 - (daLinha ? LADO : 0);
        const emCima = y0 - alto / 2 - 26 - (daColuna ? LADO : 0);
        const usada = (l: number, c: number) => !!d.marcas?.passadas.some((t) => t[0] === l && c >= t[1] && c <= t[2]);
        for (let l = l0; l < l1; l++) {
          const cy = y0 + (l - l0) * passoY;
          const deles = is.filter((a) => a.valor === l);
          const aqui = deles.length > 0;
          m.set(`num:${d.id}:0:${l}`, novo({ forma: 'texto', x: doLado, y: cy, texto: String(l), tam: aqui ? 25 : 20, apagado: aqui ? 0 : 0.6 }));
          let ox = doLado - 20;
          for (const a of deles) {
            m.set(`indice:${d.id}:0:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 26, peso: 700, camada: 3 }));
            ox -= larguraDe(a.nome.length + 1, 26);
          }
          for (let c = c0; c < Math.min(c1, linhasDela[l].length); c++) {
            const fora = foraDoTrecho(d.trecho, l, is) || foraDoTrecho(d.trechoColunas, c, js);
            m.set(`casa:${d.id}:${l}:${c}`, novo({ x: x0 + (c - c0) * passoX, y: cy, w, h: alto, esp: 24, texto: cortar(emCasa(linhasDela[l][c], p), cabe), tam: tam - 2, apagado: fora ? FORA : linhasDela[l][c].texto === 'falso' && linhasDela[l][c].tipo === 'lógico' ? 0.5 : 0, usado: usada(l, c) && !fora ? 1 : 0, z: aqui && js.some((a) => a.valor === c) ? -12 : 0 }));
          }
          // uma linha sem nenhuma casa ainda é uma linha
          if (!linhasDela[l].length) m.set(`vazia:${d.id}:${l}`, novo({ x: x0, y: cy, w, h: alto, oco: 1, apagado: 0.45 }));
        }
        const f = fileiras(js.map((a) => ({ nome: a.nome, x: a.valor * passoX })), 26);
        for (let c = c0; c < c1 && linhasDela.length; c++) {
          const aqui = js.some((a) => a.valor === c);
          m.set(`num:${d.id}:1:${c}`, novo({ forma: 'texto', x: x0 + (c - c0) * passoX, y: emCima, texto: String(c), tam: aqui ? 25 : 20, apagado: aqui ? 0 : 0.6 }));
          js.forEach((a, i) => a.valor === c && m.set(`indice:${d.id}:1:${a.nome}`, novo({ forma: 'texto', x: x0 + (c - c0) * passoX, y: emCima - 32 - f[i] * 30, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
        }
        if (!linhasDela.length) m.set(`vazio:${d.id}`, novo({ x: x0, y: y0, w, h: alto, oco: 1, apagado: 0.4 }));
        for (const [eixo, q] of [daLinha, daColuna].entries()) {
          if (!q) continue;
          const letras = q.letras;
          const sobra = (eixo ? colunas : linhasDela.length) - letras.length;
          const [de, ate, aqui] = eixo ? [c0, c1, js] : [l0, l1, is];
          letras.forEach((l, k) => {
            const n = k + sobra;
            if (n < de || n >= ate) return;
            const [lx, ly] = eixo ? [x0 + (n - c0) * passoX, y0 - alto / 2 - 30] : [x0 - w / 2 - 30, y0 + (n - l0) * passoY];
            m.set(`letra:${q.nome}:${k}`, novo({ x: lx, y: ly, w: 42, h: 42, esp: 12, texto: l === ' ' ? '␣' : l, tam: 28, peso: 600, apagado: aqui.some((a) => a.valor === n) ? 0 : 0.25 }));
          });
          m.set(`nome:${q.nome}`, novo({ forma: 'texto', ...(eixo ? { x: x0 - w / 2 - 12, y: y0 - alto / 2 - 30, anc: 'd' as const } : { x: x0 - w / 2 - 8, y: y0 + (l1 - l0 - 0.5) * passoY + 10, anc: 'd' as const }), texto: q.nome, tam: 22, apagado: 0.3 }));
        }
        if (parte) nota(m, `faixa:${d.id}`, `linhas ${l0} a ${l1 - 1} de ${num(linhasDela.length)}, colunas ${c0} a ${c1 - 1} de ${num(colunas)}`, x, y + H / 2 - 12);
      },
    };
  });
}

const ANCORA: Record<string, Ator['anc']> = { middle: 'c', end: 'd' };

/** Uma estrutura que o núcleo já desenhou: as mesmas peças, maiores e com volume. */
/** De cada passo dentro de uma recursão, o objeto em que a chamada de agora está: `isto`, ou o parâmetro que é um nó. */
const daChamada = new WeakMap<Passo, number>();
function anotarChamadas(passos: Passo[]) {
  const recursivas = new Set<string>();
  for (const p of passos) p.quadros.forEach((q, i) => i > 1 && p.quadros[i - 1].funcao === q.funcao && recursivas.add(q.funcao));
  for (const p of passos) {
    const q = p.quadros[p.quadros.length - 1];
    if (p.quadros.length < 2 || !recursivas.has(q.funcao)) continue;
    const nos = q.variaveis.filter((v) => ehRef(v.valor) && filhosDe(p, v.valor.ref).length > 0);
    const v = nos.find((x) => x.nome === 'isto') ?? nos[0];
    if (v) daChamada.set(p, v.valor.ref!);
  }
}

type CenaDoNucleo = NonNullable<Desenho['cena']>;
const ehNo = (q: Peca) => (q.tipo === 'caixa' || q.tipo === 'circulo') && /^o\d+$/.test(q.chave ?? '');
const meioDe = (q: Peca) => (q.tipo === 'circulo' ? { x: q.cx!, y: q.cy! } : { x: q.x! + (q.largura ?? 0) / 2, y: q.y! + (q.altura ?? 0) / 2 });
/** Os nós em fileiras, da de cima para a de baixo, e qual delas é a mais comprida. */
function fileirasDeNos(c: CenaDoNucleo) {
  const fs: { y: number; nos: Peca[] }[] = [];
  for (const q of c.pecas.filter(ehNo)) {
    const y = meioDe(q).y;
    const f = fs.find((x) => Math.abs(x.y - y) < 3);
    if (f) f.nos.push(q);
    else fs.push({ y, nos: [q] });
  }
  fs.sort((a, b) => a.y - b.y);
  return { fs, maior: fs.reduce((m, f, i) => (f.nos.length > (fs[m]?.nos.length ?? 0) ? i : m), 0) };
}
/**
 * Uma fila de nós mais larga do que a tela continua na linha de baixo, com
 * `porLinha` nós em cada uma e a ligação pela margem.
 */
function dobrar(c: CenaDoNucleo, porLinha: number): CenaDoNucleo {
  const { fs, maior } = fileirasDeNos(c);
  const nos = fs[maior]?.nos.sort((a, b) => meioDe(a).x - meioDe(b).x) ?? [];
  const dobras = Math.ceil(nos.length / porLinha);
  if (dobras < 2) return c;
  // o corte fica no meio do vão entre dois nós
  const cortes = Array.from({ length: dobras - 1 }, (_, i) => (meioDe(nos[(i + 1) * porLinha - 1]).x + meioDe(nos[(i + 1) * porLinha]).x) / 2);
  const linhaDe = (x: number) => cortes.filter((k) => x > k).length;
  // o que fica em cima e embaixo da fila comprida: um nó que ainda não entrou nela
  const [cima, baixo] = [maior ? (fs[maior - 1].y + fs[maior].y) / 2 : -Infinity, fs[maior + 1] ? (fs[maior].y + fs[maior + 1].y) / 2 : Infinity];
  const alto = Math.min(baixo, c.altura) - Math.max(cima, 0) + 26;
  const comeca = [0, ...cortes.map((k) => k - 28)];
  const vai = ([x, y]: [number, number], l: number): [number, number] => [x - comeca[l], y > cima && y < baixo ? y + l * alto : y >= baixo ? y + (dobras - 1) * alto : y];
  const largura = Math.max(...[...cortes, c.largura].map((fim, i) => fim - comeca[i])) + 20;
  const pecas = c.pecas.map((q): Peca => {
    if (q.tipo !== 'linha') {
      const l = linhaDe(q.tipo === 'texto' ? q.x! : meioDe(q).x);
      const [x, y] = vai(q.tipo === 'circulo' ? [q.cx!, q.cy!] : [q.x!, q.y!], l);
      return q.tipo === 'circulo' ? { ...q, cx: x, cy: y } : { ...q, x, y };
    }
    const ps = q.pontos ?? [];
    if (!ps.length) return q;
    const [a, b] = [ps[0], ps[ps.length - 1]];
    const [la, lb] = [linhaDe(a[0]), linhaDe(b[0])];
    if (la === lb) return { ...q, pontos: ps.map((x) => vai(x, la)) };
    // a ligação dobra pela margem: sai pela direita, desce entre as linhas e entra pela esquerda
    const [p, r] = [vai(a, la), vai(b, lb)];
    const [desce, sobe] = lb > la ? [p, r] : [r, p];
    const chao = Math.max(cima, 0);
    if (lb < la && Math.abs(b[0] - a[0]) > (cortes[0] ?? 0) * 0.5 && !/<o\d+$/.test(q.chave ?? '')) {
      // a ligação do último com um dos primeiros volta por baixo de tudo e pela esquerda
      const [fundo, entrada] = [chao + (la + 1) * alto - 30, chao + (lb + 1) * alto - 24];
      return { ...q, pontos: [p, [p[0], fundo], [2, fundo], [2, entrada], [r[0], entrada], r] };
    }
    const vao = chao + Math.max(la, lb) * alto - 13;
    const [dir, esq] = [desce[0] + 14, Math.max(4, sobe[0] - 14)];
    const caminho: [number, number][] = [desce, [dir, desce[1]], [dir, vao], [esq, vao], [esq, sobe[1]], sobe];
    return { ...q, pontos: lb > la ? caminho : caminho.reverse() };
  });
  return { largura, altura: c.altura + (dobras - 1) * alto, pecas };
}

/** A árvore de um heap sem o vetor que o núcleo desenha embaixo dela. Nada quando a estrutura é outra. */
function soArvore(c: CenaDoNucleo): CenaDoNucleo | null {
  const doVetor = (q: Peca) => /^hv[vi]/.test(q.chave ?? '');
  const ys = c.pecas.filter(doVetor).map((q) => q.y ?? 0);
  if (!ys.length || !c.pecas.some((q) => q.tipo === 'caixa' && !doVetor(q))) return null;
  const pecas = c.pecas.filter((q) => !doVetor(q) && !(q.tipo === 'texto' && (q.y ?? 0) > Math.min(...ys) - 24));
  const lado = pecas.flatMap((q) => (q.tipo === 'caixa' ? [q.x!, q.x! + q.largura!] : []));
  const sobra = Math.min(...lado) - 12;
  const largura = Math.max(...lado) + 12 - sobra;
  const andar = (q: Peca): Peca => ({ ...q, x: q.x === undefined ? q.x : q.x - sobra, pontos: q.pontos?.map(([x, y]): [number, number] => [x - sobra, y]) });
  return { largura, altura: Math.min(...ys) - 30, pecas: pecas.map(andar) };
}

function blocosDaCena(d: Desenho, p: Passo, t: Tamanhos, estreita: boolean, g?: NoGrafo): Bloco[] {
  const inteira = estreita ? emPeNaTela(d) : d.cena!;
  const maior = t.cena.get(d.id) ?? [0, 0];
  const cheia: [number, number] = [Math.max(maior[0], inteira.largura), Math.max(maior[1], inteira.altura)];
  const formas = [blocoDaCena(d, inteira, cheia, t, g, paresInteiros(d, p), daChamada.get(p))];
  // uma árvore que também mostra o vetor em que ela mora: quando falta lugar, fica só a árvore
  const so = soArvore(d.cena!);
  const lugarSo = t.soArvore.get(d.id);
  // vazio, o heap não tem árvore, mas guarda o mesmo lugar
  if (lugarSo) formas.push({ ...blocoDaCena(d, so ?? d.cena!, lugarSo, t, g, paresInteiros(d, p), daChamada.get(p)), perde: 0.12 });
  // uma árvore larga demais para a tela em pé: os filhos embaixo do pai, recuados
  const recuada = t.recuada.get(d.id);
  const lista = recuada && recuada.contra < recuada.vezes * 0.4 && cheia[0] > 420 ? deLado(d) : null;
  if (lista) formas.push({ ...blocoDaCena(d, lista, [recuada!.w, recuada!.h], t, g, null, daChamada.get(p)), perde: 0.2 });
  t.dobradas.get(d.id)?.forEach(({ porLinha, w, h }, i) => formas.push({ ...blocoDaCena(d, dobrar(d.cena!, porLinha), [w, h], t, g, null, daChamada.get(p)), perde: 0.05 * (i + 1) }));
  // a que não se quebra pode vir com a letra menor, para as outras não encolherem junto
  return [...formas, ...(formas[0].w > (estreita ? 560 : 1200) || formas[0].h > (estreita ? 800 : 560) ? [0.8, 0.64, 0.5].map((k) => ({ ...emEscala(formas[0], k), k })) : [])];
}

/** Um par numa fila de prioridade chega cortado bem antes do número que decide: aqui ele volta inteiro. */
function paresInteiros(d: Desenho, p: Passo): Map<string, string> | null {
  if (!d.cena?.pecas.some((q) => q.texto?.startsWith('(') && q.texto.endsWith('…'))) return null;
  const o = p.montao[String(d.id)];
  const itens = o?.itens ?? Object.values(o?.campos ?? {}).flatMap((v) => (ehRef(v) ? [p.montao[String(v.ref)]?.itens ?? []] : [])).find((xs) => xs.length) ?? [];
  const m = new Map<string, string>();
  const vezes = new Map<string, number>();
  for (const x of itens) {
    const t = emTexto(x, p);
    const letras = [...t];
    const corte = letras.length > 16 ? `${letras.slice(0, 15).join('')}…` : t;
    const n = vezes.get(corte) ?? 0;
    vezes.set(corte, n + 1);
    if (corte === t) continue;
    // o que passa do lugar sai do primeiro valor, nunca do que decide
    const vs = p.montao[String(x.ref)]?.itens?.map((v) => emTexto(v, p)) ?? [t];
    const sobra = letras.length - 20;
    const curto = sobra > 0 && vs.length > 1 ? `(${[cortar(vs[0], Math.max(4, vs[0].length - sobra)), ...vs.slice(1)].join(', ')})` : t;
    for (const k of ['hv', 'hvv']) m.set(`${k}${corte}#${n}`, curto);
  }
  return m;
}
/** `ini` e `isto.ini` no mesmo nó são o mesmo ponteiro: fica o nome curto, no lugar mais perto do nó. */
function semRepetir(pecas: Peca[]): Peca[] {
  const colunas = new Map<string, Peca[]>();
  for (const q of pecas) if (q.tipo === 'texto' && q.ancora === 'middle' && q.chave?.startsWith('nome:') && q.texto) colunas.set(`${q.x}`, [...(colunas.get(`${q.x}`) ?? []), q]);
  const troca = new Map<Peca, Peca | null>();
  for (const qs of colunas.values()) {
    const curto = (q: Peca) => q.texto!.split('.').pop()!;
    const ficam = qs.filter((q) => !(q.texto!.includes('.') && qs.some((o) => o !== q && o.texto === curto(q))));
    if (ficam.length === qs.length) continue;
    // as linhas continuam as mesmas, a partir da do nó
    const ys = qs.map((q) => q.y!);
    for (const q of qs) troca.set(q, null);
    ficam.forEach((q) => troca.set(q, { ...q, y: ys[ficam.indexOf(q)] }));
  }
  return troca.size ? pecas.flatMap((q) => (troca.has(q) ? (troca.get(q) ?? []) : [q])) : pecas;
}

/** A letra de uma peça do núcleo, para o texto caber nela. */
const letraDaPeca = (q: Peca) => (q.tipo === 'circulo' ? Math.min(31, ((q.r || 17) * CRESCE * 1.75) / Math.max(1, (q.texto || '').length * 0.6)) : Math.min(30, ((q.largura || 0) * CRESCE * 0.86) / Math.max(1, (q.texto || '').length * 0.6)));
const letraDaCena = (c: CenaDoNucleo) => {
  const ls = c.pecas.filter((q) => q.texto && (q.tipo === 'circulo' || (q.tipo === 'caixa' && (!q.papel || q.papel === 'valor')))).map(letraDaPeca);
  return ls.length ? Math.max(0.7, Math.min(1, ls.reduce((a, b) => a + b, 0) / ls.length / 30)) : 1;
};

function blocoDaCena(d: Desenho, c: NonNullable<Desenho['cena']>, [lw, lh]: [number, number], t: Tamanhos, g?: NoGrafo, inteiros?: Map<string, string> | null, chamada?: number): Bloco {
  const K = CRESCE;
  const [w, h] = [lw * K, lh * K];
  const pilha = c.pecas.some((p) => p.tipo === 'moldura' && p.abertura === 'cima');
  const fila = c.pecas.some((p) => p.tipo === 'moldura' && p.abertura === 'lados');
  // a pilha cresce para cima e a fila para o lado: o que já estava não sai do lugar
  const entra: [number, number] = pilha ? [0, -150] : fila ? [150, 0] : [0, -60];
  const sai: [number, number] = pilha ? [0, -150] : fila ? [-150, 0] : [0, -60];
  return {
    w: Math.max(w, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180),
    h: h + 34,
    letra: letraDaCena(c),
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
      const noCaminho = (p: Peca) => (d.forma === 'grafo' ? {} : { ...(p.uso === 'passada' ? { usado: 1 } : {}), ...(chamada !== undefined && p.chave === `o${chamada}` ? { uso: 0.16 } : {}) });
      // que variáveis estão neste vértice
      const nomesEm = (p: Peca, cx: number, cy: number, rx: number, ry: number) =>
        g?.agora.filter((a) => a.em === p.chave).forEach((a) => {
          const lugares: Ator['lugares'] = [[cx, cy - ry - 22, 'c'], [cx + rx + 14, cy, 'e'], [cx - rx - 14, cy, 'd'], [cx, cy + ry + 34, 'c'], [cx, cy - ry - 49, 'c'], [cx + rx + 14, cy + 27, 'e'], [cx - rx - 14, cy + 27, 'd'], [cx, cy + ry + 61, 'c'], [cx, cy - ry - 76, 'c']];
          m.set(`vertice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: cx, y: lugares[0][1], texto: a.nome, tam: 23, peso: 700, camada: 5, tapa: 1, lugares }));
        });
      semRepetir(c.pecas).forEach((q: Peca, i) => {
        const p = inteiros?.has(q.chave ?? '') ? { ...q, texto: inteiros.get(q.chave!) } : /^`[^`]`$/u.test(q.texto ?? '') ? { ...q, texto: q.texto!.replace(/`/g, '').replace(' ', '␣') } : q;
        const chave = `cena:${d.id}:${p.chave || `p${i}`}`;
        if (p.tipo === 'linha') {
          const pontos = (p.pontos || []).map(([a, b]) => em(a, b));
          if (pontos.length > 1) m.set(chave, novo({ forma: 'aresta', pontos, x: pontos[0][0], y: pontos[0][1], w: 3.4, seta: p.seta ? 1 : 0, setaInicio: p.setaInicio ? 1 : 0, apagado: 0.25, camada: -1, ...noGrafo(g, d, p.chave) }));
        } else if (p.tipo === 'circulo') {
          const [cx, cy] = em(p.cx || 0, p.cy || 0);
          const r = (p.r || 17) * K;
          m.set(chave, novo({ forma: 'disco', x: cx, y: cy, w: r * 2, h: r * 2, esp: 26, texto: p.texto || '', tam: letraDaPeca(p), cor: p.cor === 'vermelho' ? '#c4463d' : p.cor === 'preto' ? '#3b3934' : '', entra, ...noCaminho(p), ...noGrafo(g, d, p.chave) }));
          nomesEm(p, cx, cy, r, r);
        } else if (p.tipo === 'texto') {
          const [tx, ty] = em(p.x || 0, p.y || 0);
          // o que o programa anota num nó (`nivel 2`) é para ler
          const nota = /\.r\d*$/.test(p.chave ?? '');
          m.set(chave, novo({ forma: 'texto', x: tx + (nota ? (p.ancora === 'end' ? -7 : p.ancora === 'start' ? 7 : 0) : 0), y: ty - (p.pequeno ? 7 : 9), texto: p.texto || '', tam: ((nota ? 24 : p.pequeno ? 20 : 26) * K) / CRESCE, peso: p.ativo ? 700 : 500, apagado: p.ativo ? 0 : nota ? 0.15 : 0.45, tapa: nota ? 1 : 0, anc: ANCORA[p.ancora || ''] ?? 'e', camada: p.ativo ? 5 : 0 }));
        } else {
          const [bw, bh] = [(p.largura || 0) * K, (p.altura || 0) * K];
          const [bx, by] = em(p.x || 0, p.y || 0);
          const base = { x: bx + bw / 2, y: by + bh / 2, w: bw, h: bh };
          if (p.tipo === 'moldura') m.set(chave, novo({ forma: 'moldura', ...base, abre: p.abertura === 'cima' ? 'cima' : p.abertura === 'lados' ? 'lados' : '', apagado: 0.2, camada: -2 }));
          else if (p.papel === 'etiqueta') m.set(chave, novo({ forma: 'texto', x: base.x, y: base.y, texto: p.texto || '', tam: 20, mono: false, apagado: 0.35, camada: 1, tapa: 1 }));
          else if (p.papel === 'ponteiro') m.set(chave, novo({ ...base, esp: 18, texto: '•', tam: 30, apagado: 0.2 }));
          else {
            const livre = p.papel === 'livre';
            m.set(chave, novo({ ...base, esp: livre ? 0 : 28, oco: livre ? 1 : 0, apagado: livre ? 0.3 : 0, r: 6, texto: p.texto || '', tam: letraDaPeca(p), entra, sai, ...noCaminho(p), ...noGrafo(g, d, p.chave) }));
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

const textoDoCampo = (v: Valor | undefined, p: Passo) => (v ? cortar(emCasa(v, p), 18) : '');

/**
 * Os vetores que viram ficha: quatro objetos ou mais, com poucos campos e sem
 * levar a outros objetos. `comLigacoes`: também os que levam, quando são tantos
 * que os cartões não caberiam na tela; a ligação vira o nome do outro.
 */
function acharFichas(passos: Passo[], estreita: boolean, comLigacoes = false): Fichas {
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
        return comLigacoes || Object.values(c.campos).every((v) => !ehRef(v) || !p.montao[String(v.ref)]?.campos || ehOpcao(p, v.ref));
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
    const cabem = f.campos.findIndex((_, k) => (w += larguraDe(f.letras[k], 24) + 34) > (estreita ? 700 : 1100));
    if (cabem === 0 || !f.campos.length) fs.delete(id);
    else if (cabem > 0) [f.campos, f.letras] = [f.campos.slice(0, cabem), f.letras.slice(0, cabem)];
  }
  return fs;
}
/** Os objetos que aparecem numa ficha neste passo. */
const nasFichas = (p: Passo, fs: Fichas) => new Set([...fs].flatMap(([id, f]) => (p.montao[String(id)] ? [...f.membros] : [])));

function blocoDeFicha(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, f: Ficha, t: Tamanhos, maximo: number): Bloco {
  const p = e.passo;
  const xs = p.montao[String(d.id)]?.itens ?? [];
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
  const ladoE = 72 + larguraDe(Math.max(0, ...(d.apontados ?? []).map((a) => a.nome.length), t.linha.get(d.id) ?? 0), 25);
  const ladoD = 20 + larguraDe(Math.max(3, ...[...nomes.values()].map((ns) => ns.join(', ').length)), 24);
  const linhas = cabem + Math.min(2, f.foraDela);
  const [W, H] = [ladoE + 60 + larga + ladoD, 44 + 40 + linhas * (LINHA + 6) + (f.foraDela ? 14 : 0) + (t.depois.has(d.id) ? 30 : 0) + (f.linhas > cabem ? 34 : 0)];
  const naPosicao = (d.apontados ?? []).filter((a) => cabeNoVetor(a, xs.length) && (a.valor >= de || !de) && (a.valor < ate || ate === xs.length));
  const andou = new Set(p.objetos?.passadas ?? []);
  const usadas = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
  const aVista = new Set([...xs.slice(de, ate).map((x) => x.ref!), ...fora]);
  return {
    w: W,
    h: H,
    letra: 0.8,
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
        m.set(`no:${id}${copia}`, novo({ x: x0 + 60 + larga / 2, y: cy, w: larga, h: LINHA, esp: 20, r: 6, cartao: 1, usado: passou, entra: [0, 50] }));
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
        let ox = x0 - 26;
        for (const a of aqui) {
          m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 25, peso: 700, camada: 3 }));
          ox -= larguraDe(a.nome.length + 1, 25);
        }
        const id = xs[k].ref;
        // no meio de uma troca, o mesmo objeto fica em duas posições
        if (id !== undefined && p.montao[String(id)]) linha(id, cy, xs.findLastIndex((x) => x.ref === id) === k ? '' : `~${k}`);
      }
      // o índice uma posição antes da primeira ou depois da última: não tem linha ali, e o nome vem com o número
      for (const k of [-1, xs.length]) {
        const aqui = naPosicao.filter((a) => a.valor === k);
        if (!aqui.length) continue;
        const cy = k < 0 ? topo + 60 : xs.length ? altura(ate - de - 1) + LINHA / 2 + 20 : altura(0);
        m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: x0 + 24, y: cy, texto: num(k), tam: 24 }));
        aqui.forEach((a, i) => m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: x0 - 26 - larguraDe(aqui.slice(0, i).reduce((s, b) => s + b.nome.length + 1, 0), 25), y: cy, anc: 'd', texto: a.nome, tam: 25, peso: 700, camada: 3 })));
      }
      fora.forEach((id, i) => linha(id, altura(cabem + i) + 14 + (t.depois.has(d.id) ? 30 : 0), ''));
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
  /** Os campos que levam a outro objeto (`No.prox`): vazios, eles não são um dado. */
  ligam: Set<string>;
  /** Cartões sem o nome da classe e com a letra dos campos menor: muitos iguais numa árvore. */
  curtos: boolean;
  /** Os que um vetor guarda. */
  doVetor: Set<number>;
  /** Cada lista ligada em linhas, na ordem dela. */
  emFilas?: boolean;
}

const CAMPOS = 6;
/** Os campos com um valor só, contando a opção de uma enumeração. */
const camposSimples = (p: Passo, id: number) => Object.entries(p.montao[String(id)]?.campos || {}).filter(([, v]) => !ehRef(v) || ehOpcao(p, v.ref));
/** Os objetos que nenhum desenho mostra. A opção de uma enumeração é um valor, escrito onde ele é usado. */
export const soltosDe = (p: Passo): number[] => {
  const c = new Set(p.cobertas || []);
  return Object.keys(p.montao).map(Number).filter((id) => p.montao[String(id)].campos && !c.has(id) && !ehOpcao(p, id));
};
const ligacoes = (p: Passo, id: number, quem: { has(id: number): boolean }) => Object.entries(p.montao[String(id)]?.campos || {}).filter((x): x is [string, { ref: number }] => ehRef(x[1]) && quem.has(x[1].ref));

/** O que o trecho faz com os objetos: quem aparece, quem ocupa o lugar de quem e em que ordem. */
interface Elenco {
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
  /** As classes cujos objetos levam a outro da mesma: só eles são nós. Quem guarda a lista é um cartão. */
  deNos: Set<string>;
  /** As listas ligadas, cada uma na ordem das ligações. */
  filas: number[][] | null;
  /** Quase todos são da mesma classe: o nome dela não precisa estar em cada um. */
  umaClasse: boolean;
  /** Os que um vetor guarda, na ordem dele. */
  noVetor: Set<number>;
  passos: Passo[];
}
const LIMITE = 40;
/** O que um cartão escreve: os campos com um valor, sem a ligação que não leva a lugar nenhum. */
const camposDoCartao = (p: Passo, id: number, ligam: Set<string>) => camposSimples(p, id).filter(([n, v]) => v.tipo !== 'nulo' || !ligam.has(`${p.montao[String(id)].classe}.${n}`));
function reunirObjetos(passos: Passo[], soltos: (p: Passo) => number[]): Elenco | null {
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
      letras.set(id, Math.max(letras.get(id) ?? 0, ...camposSimples(p, id).slice(0, CAMPOS).map(([n, v]) => n.length + Math.min(16, emTexto(v, p).length) + 3)));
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
  const doVetor = [...nasce.keys()].filter((id) => ordem.has(id)).sort((a, b) => ordem.get(a)! - ordem.get(b)!);
  const ids = [...doVetor, ...[...doRef, ...[...nasce.keys()].filter((id) => !doRef.has(id))].filter((id) => !ordem.has(id))];
  const lugarDe = new Map<number, number>();
  const extras = new Map<number, number[]>();
  const noCampo = new Map<string, { id: number; ate: number }[]>();
  for (const id of [...nasce.keys()]) {
    const k = dono.get(id);
    if (!k) continue;
    const lugares = noCampo.get(k) ?? [];
    noCampo.set(k, lugares);
    const vago = lugares.find((l) => l.ate < nasce.get(id)!);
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
  for (const [k, lugares] of noCampo) for (const { id } of lugares) if (!doRef.has(id)) extras.set(Number(k.split('.')[0]), [...(extras.get(Number(k.split('.')[0])) ?? []), id]);
  const filas = doVetor.length ? null : acharFilas(passos, soltos, ref, deNos, nasce, morre);
  // numa fila, quem divide o mesmo degrau já está resolvido
  if (filas) {
    const naFila = new Set(filas.flat(2));
    for (const id of [...lugarDe.keys()]) if (naFila.has(id)) lugarDe.delete(id);
    for (const f of filas) for (const [primeiro, ...outros] of f) for (const id of outros) lugarDe.set(id, primeiro);
  }
  for (const [a, b] of lugarDe) letras.set(b, Math.max(letras.get(b) ?? 0, letras.get(a) ?? 0));
  const usados = ids.filter((id) => !lugarDe.has(id));
  const classes = new Map<string, number>();
  for (const id of usados) classes.set(depois.get(id)!.montao[String(id)].classe ?? '', (classes.get(depois.get(id)!.montao[String(id)].classe ?? '') ?? 0) + 1);
  return { filas: filas?.map((f) => f.map(([id]) => id)) ?? null, deNos, umaClasse: classes.size === 1, noVetor: new Set(doVetor), ref, depois, letras, usados: usados.slice(0, LIMITE), lugarDe, extras, fora: Math.max(0, usados.length - LIMITE), ligam, passos };
}

/**
 * As listas ligadas do trecho, cada uma como uma sequência de degraus na ordem
 * das ligações. Um degrau tem mais de um nó quando um só entra depois que o
 * outro saiu de cena (a pilha que tira um e põe outro). Nada quando os nós
 * formam outra coisa, como uma árvore.
 */
function acharFilas(passos: Passo[], soltos: (p: Passo) => number[], ref: Passo, deNos: Set<string>, nasce: Map<number, number>, morre: Map<number, number>): number[][][] | null {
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

/** Quem guarda as listas em cima, e cada lista em linhas, da esquerda para a direita. */
function emFilas(filas: number[][], usados: number[], tam: Map<number, Omit<Lugar, 'x' | 'y'>>, maximo: number): Pick<Objetos, 'onde' | 'w' | 'h'> | null {
  const naFila = new Set(filas.flat());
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
  return { onde, w: largura, h: altura };
}

/** Onde cada objeto do trecho fica, do começo ao fim, numa cena com `maximo` de largura: quando uma ligação muda, só a seta se mexe. */
function arrumarObjetos({ ref: p, depois, letras, usados, lugarDe, extras, fora, ligam, noVetor, deNos, filas, passos }: Elenco, maximo: number, descendo: boolean, curtos: boolean, umPorLinha = false): Objetos {
  const quem = new Set(usados);
  // de quem é apontado, e as classes que guardam objetos de outra classe
  const alvos = new Set<number>();
  const donos = new Set<string>();
  for (const [id, q] of depois) if (quem.has(id)) for (const [, v] of ligacoes(q, id, quem)) alvos.add(v.ref);
  for (const k of ligam) donos.add(k.slice(0, k.lastIndexOf('.')));
  const caixa = (id: number): Omit<Lugar, 'x' | 'y'> => {
    // o objeto já montado: no meio do construtor faltam campos
    const de = depois.get(id)!;
    const s = camposSimples(de, id).filter(([, v]) => v.tipo !== 'nulo');
    // um nó de classe que nunca liga a outro da mesma ainda é nó quando é um valor só com lugar para o próximo
    const mesma = filhosDe(de, id).length > 0 && (deNos.has(de.montao[String(id)].classe ?? '') || alvos.has(id) || !ligacoes(de, id, quem).length && !donos.has(de.montao[String(id)].classe ?? ''));
    if (s.length <= 1 && mesma) return { w: Math.max(84, larguraDe(Math.min(12, valorDoObjeto(de, id).length), 33) + 30), h: 84, no: true };
    if (curtos) {
      const cs = camposDoCartao(de, id, ligam).slice(0, CAMPOS);
      return { w: Math.max(84, ...cs.map(([n, v]) => n.length * 10.8 + Math.max(3, Math.min(16, emTexto(v, de).length)) * 15 + 34)), h: 18 + Math.max(1, cs.length) * 31, no: false };
    }
    const largo = Math.max((de.montao[String(id)].classe || '').length + 2, letras.get(id) ?? 0);
    return { w: Math.max(170, larguraDe(largo, 24) + 40), h: 58 + Math.min(CAMPOS, camposDoCartao(de, id, ligam).length) * 38, no: false };
  };
  const tam = new Map(usados.map((id) => [id, caixa(id)]));
  // o lugar tem o tamanho do maior dos que passam por ele
  for (const [a, b] of lugarDe) {
    const [x, y] = [tam.get(b), caixa(a)];
    if (x) [x.w, x.h, x.no] = [Math.max(x.w, y.w), Math.max(x.h, y.h), x.no && y.no];
  }
  const pronto = filas && emFilas(filas, usados, tam, maximo);
  if (pronto) {
    for (const [a, b] of lugarDe) if (pronto.onde.has(b)) pronto.onde.set(a, pronto.onde.get(b)!);
    return { ...pronto, fora, emPe: false, ligam, curtos, doVetor: noVetor, emFilas: true };
  }
  const saem = new Map(usados.map((id) => [id, [...new Set([...ligacoes(p, id, quem).map(([, v]) => v.ref), ...(extras.get(id) ?? [])].filter((x) => quem.has(x)))]]));
  const entram = new Map<number, number>();
  for (const xs of saem.values()) for (const x of xs) entram.set(x, (entram.get(x) || 0) + 1);
  const onde = new Map<number, Lugar>();
  const raizes = [...usados.filter((id) => !entram.get(id)), ...usados];
  let base = 0;
  let largura = 0;
  /** O último da linha de objetos sem ligação, enquanto ela é a de baixo. */
  let vizinho: number | null = null;
  // numa tela em pé, o que é ligado e não é árvore desce em vez de quebrar a linha
  const emPe = descendo && usados.some((id) => saem.get(id)!.length) && !usados.some((id) => new Set(saem.get(id)).size > 1 && !saem.get(id)!.some((f) => saem.get(f)?.includes(id)));
  const margem = emPe ? 24 + larguraDe(Math.max(0, ...passos.flatMap((q) => variaveisDe(q).filter((v) => ehRef(v.valor) && quem.has(v.valor.ref)).map((v) => v.nome.length))), 25) : 0;
  for (const r of raizes) {
    if (onde.has(r)) continue;
    // cada grupo ligado, da raiz para a frente, em colunas
    const coluna = new Map<number, number>([[r, 0]]);
    const fila = [r];
    for (const id of fila) for (const f of saem.get(id) || []) if (!coluna.has(f) && !onde.has(f)) coluna.set(f, coluna.get(id)! + 1) && fila.push(f);
    const arvore = fila.length > 2 && fila.every((id) => (entram.get(id) || 0) <= 1) && fila.some((id) => (saem.get(id) || []).length > 1);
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
    const o = fila.length === 1 && vizinho !== null && !(umPorLinha && noVetor.has(r)) ? onde.get(vizinho)! : null;
    if (o) {
      const t = tam.get(r)!;
      const nx = o.x + o.w / 2 + 46 + t.w / 2;
      if (nx + t.w / 2 <= maximo) {
        onde.set(r, { ...t, x: nx, y: o.y - o.h / 2 + t.h / 2 });
        largura = Math.max(largura, nx + t.w / 2);
        base = Math.max(y, o.y - o.h / 2 + t.h + 66);
      }
    }
    vizinho = fila.length === 1 && !(umPorLinha && noVetor.has(r)) ? r : null;
  }
  const h = Math.max(...[...onde.values()].map((o) => o.y + o.h / 2)) + 14;
  for (const o of onde.values()) [o.x, o.y] = [o.x - largura / 2, o.y - h / 2];
  for (const [a, b] of lugarDe) if (onde.has(b)) onde.set(a, onde.get(b)!);
  return { onde, w: largura, h, fora, emPe, ligam, curtos, doVetor: noVetor };
}

/** De uma fileira para a outra pelo vão entre elas: desce, anda de lado e entra por cima. Nada quando não há vão. */
function peloVao(a: Lugar, b: Lugar): [number, number][] | null {
  const s = Math.sign(b.y - a.y);
  const [ya, yb] = [a.y + (s * a.h) / 2, b.y - (s * b.h) / 2];
  if ((yb - ya) * s < 24) return null;
  const meio = (ya + yb) / 2;
  return [[a.x, ya + 5 * s], [a.x, meio], ...[0.2, 0.4, 0.6, 0.8].map((t): [number, number] => [a.x + (b.x - a.x) * t, meio]), [b.x, meio], [b.x, (meio + yb) / 2], [b.x, yb - 9 * s]];
}
/** Quanto de um caminho passa por dentro de outras caixas. */
function atravessa(pontos: [number, number][], caixas: Lugar[]): number {
  let n = 0;
  for (let k = 1; k < pontos.length; k++)
    for (const t of [0.33, 0.66, 1]) {
      const [x, y] = [pontos[k - 1][0] + (pontos[k][0] - pontos[k - 1][0]) * t, pontos[k - 1][1] + (pontos[k][1] - pontos[k - 1][1]) * t];
      for (const c of caixas) if (Math.abs(x - c.x) < c.w / 2 + 6 && Math.abs(y - c.y) < c.h / 2 + 6) n++;
    }
  return n;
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

function blocoDeObjetos(e: Pick<Estado, 'passo'>, o: Objetos, ultimo: Passo, soltos: (p: Passo) => number[]): Bloco {
  const p = e.passo;
  const H = o.h + (o.fora ? 34 : 0);
  return {
    w: Math.max(200, o.w),
    h: H,
    por(m, x, y) {
      const [x0, y0] = [x, y - (H - o.h) / 2];
      const vivos = new Set(soltos(p).filter((id) => o.onde.has(id)));
      const nomes = new Map<number, string[]>();
      for (const v of variaveisDe(p)) if (ehRef(v.valor) && vivos.has(v.valor.ref)) nomes.set(v.valor.ref, [...(nomes.get(v.valor.ref) || []), v.nome]);
      const andou = new Set(p.objetos?.passadas || []);
      for (const id of vivos) {
        const l = o.onde.get(id)!;
        const [cx, cy] = [x + l.x, y0 + l.y];
        const de = p.montao[String(id)] ? p : ultimo;
        if (l.no) m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, texto: cortar(valorDoObjeto(de, id), 12), tam: 33, usado: andou.has(id) ? 1 : 0, uso: daChamada.get(p) === id ? 0.16 : 0, entra: [0, -70] }));
        else {
          m.set(`no:${id}`, novo({ x: cx, y: cy, w: l.w, h: l.h, esp: 28, r: 8, cartao: 1, uso: daChamada.get(p) === id ? 0.6 : 0, entra: [0, -70] }));
          if (!o.curtos) m.set(`classe:${id}`, novo({ forma: 'texto', x: cx - l.w / 2 + 18, y: cy - l.h / 2 + 28, z: -2, anc: 'e', texto: de.montao[String(id)].classe || '', tam: 21, apagado: 0.45, camada: 1 }));
          const campos = camposDoCartao(de, id, o.ligam);
          campos.slice(0, CAMPOS).forEach(([n, v], i) => {
            const [fy, dx] = o.curtos ? [cy - l.h / 2 + 24 + i * 31, 10] : [cy - l.h / 2 + 66 + i * 38, 18];
            m.set(`campo:${id}:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 + dx, y: fy, z: -2, anc: 'e', texto: n, tam: o.curtos ? 18 : 22, apagado: 0.35, camada: 1 }));
            m.set(`valor:${id}:${n}`, novo({ forma: 'texto', x: cx + l.w / 2 - dx, y: fy, z: -2, anc: 'd', texto: cortar(emTexto(v, de), 16), tam: 24, peso: 600, camada: 1 }));
          });
          if (campos.length > CAMPOS) nota(m, `mais:${id}`, `mais ${campos.length - CAMPOS} campos`, cx, cy + l.h / 2 + 16);
        }
        // quem aponta para ele, um nome em cima do outro
        const quemAponta = nomes.get(id) || [];
        if (o.emPe) quemAponta.forEach((n, i) => m.set(`nome:${n}`, novo({ forma: 'texto', x: cx - l.w / 2 - 14, y: cy + (i - (quemAponta.length - 1) / 2) * 29, anc: 'd', texto: n, tam: 25, peso: 700, camada: 5.1 })));
        else
          quemAponta.forEach((n) => {
            const [topo, lado] = [cy - l.h / 2 - 24, l.w / 2 + 16];
            const lugares: Ator['lugares'] = [[cx, topo, 'c'], [cx, topo - 30, 'c'], ...(o.emFilas ? [[cx - lado, cy, 'd']] as NonNullable<Ator['lugares']> : []), [cx + lado, cy, 'e'], [cx - lado, cy, 'd'], [cx, cy + l.h / 2 + 30, 'c'], [cx + lado, cy + 29, 'e'], [cx - lado, cy + 29, 'd'], [cx, topo - 58, 'c']];
            m.set(`nome:${n}`, novo({ forma: 'texto', x: cx, y: topo, texto: n, tam: 25, peso: 700, camada: 5, tapa: 1, lugares }));
          });
        const la = { ...l, x: cx, y: cy };
        for (const [campo, v] of ligacoes(p, id, vivos)) {
          const b = o.onde.get(v.ref)!;
          const lb = { ...b, x: x + b.x, y: y0 + b.y };
          const volta = ligacoes(p, v.ref, vivos).some(([, z]) => z.ref === id);
          const longe = Math.abs(l.y - b.y) < 4 && Math.abs(l.x - b.x) > (l.w + b.w) / 2 + 100 || (o.emPe && Math.abs(l.x - b.x) < 4 && Math.abs(l.y - b.y) > (l.h + b.h) / 2 + 100);
          // pelo lado livre: a primeira curva que não passa por dentro de outra caixa
          const daLista = o.emFilas && p.montao[String(id)]?.classe === p.montao[String(v.ref)]?.classe && Math.abs(l.y - b.y) > 10;
          const outras = [...vivos].filter((x) => x !== id && x !== v.ref).map((x) => ({ ...o.onde.get(x)!, x: x0 + o.onde.get(x)!.x, y: y0 + o.onde.get(x)!.y }));
          let [pontos, pior] = [v.ref === id ? curva(la, { ...la, x: la.x + 1 }, 60) : curva(la, lb, longe ? 74 : volta ? 15 : 0), 0];
          // de uma linha da lista para a outra, pelo vão entre elas
          const vao = daLista ? peloVao(la, lb) : null;
          if (vao && !atravessa(vao, outras)) pontos = vao;
          else if (v.ref !== id && outras.length && (pior = atravessa(pontos, outras)))
            for (const c of [40, -40, 'vao', 90, -90, 150, -150, 220, -220, 300, -300]) {
              const outra = typeof c === 'number' ? curva(la, lb, c) : peloVao(la, lb);
              if (!outra) continue;
              const n = atravessa(outra, outras);
              if (n < pior) [pontos, pior] = [outra, n];
              if (!pior) break;
            }
          m.set(`liga:${id}:${campo}`, novo({ forma: 'aresta', pontos, x: cx, y: cy, w: 3.4, seta: 1, apagado: andou.has(id) && andou.has(v.ref) ? 0 : 0.28, verde: andou.has(id) && andou.has(v.ref) ? 1 : 0, camada: -1 }));
          // numa árvore de cartões curtos, o lado já diz de que campo é a ligação
          if (!l.no && !o.curtos) {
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
  /** De quem chamou a função de agora, e ainda vai ser usada na linha que espera. */
  espera?: boolean;
}
/** As variáveis da função que está rodando que não aparecem em nenhum bloco. */
function caixasDe(p: Passo, mostrado: (id: number) => boolean, estreita: boolean, ordem?: Map<string, number>, nomesNaCena?: Set<string>): CaixaDeVariavel[] {
  const indices = nomesNaCena ?? new Set([...indicesNaCena(p), ...emLetras(p).flatMap((x) => [x.nome, ...x.indices.filter((i) => !i.campo).map((i) => i.nome)])]);
  const esperam = new Set<Variavel>(variaveisEmEspera(p));
  return [...variaveisDe(p), ...esperam]
    // `_` diz que o valor não interessa
    .filter((v) => v.nome !== '_')
    .sort((a, b) => (ordem?.get(a.nome) ?? 0) - (ordem?.get(b.nome) ?? 0))
    .filter((v) => {
      if (indices.has(v.nome)) return false;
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
      const texto = cortar(emTexto(v.valor, p), estreita ? 32 : 46);
      // um texto comprido vem em letra menor, para caber inteiro
      const tam = texto.length > 20 ? 25 : 34;
      return { nome: v.nome, texto, tam, nulo: v.valor.tipo === 'nulo', espera: esperam.has(v), w: Math.max(92, larguraDe(texto.length, tam) + 34, larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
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
/** As larguras em que as caixas podem ser arrumadas: numa linha só ou em várias, ao lado de uma estrutura. */
const LARGURAS = { pc: [1300, 900, 620, 340, 150], telefone: [1000, 700, 520, 340, 150] };
/** As caixas com o nome em cima, no espaço que as variáveis ocupam no trecho. */
function blocoDeVariaveis(vs: CaixaDeVariavel[], maximo: number, lugar: { w: number; h: number }, escondidas = 0): Bloco {
  const { linhas, h } = emLinhas(vs, maximo);
  return {
    ...lugar,
    por(m, x, y) {
      linhas.forEach((l, i) => {
        let cx = x - l.reduce((s, c) => s + c.w + 26, -26) / 2;
        const cy = y - h / 2 + i * PASSO_DA_CAIXA + 42 + 36;
        for (const c of l) {
          m.set(`var:${c.nome}`, novo({ x: cx + c.w / 2, y: cy, w: c.w, h: 72, esp: c.nulo ? 0 : 26, oco: c.nulo ? 1 : 0, apagado: c.nulo ? 0.35 : c.espera ? 0.55 : 0, texto: c.texto, tam: c.nulo ? 24 : c.tam }));
          m.set(`nome:${c.nome}`, novo({ forma: 'texto', x: cx + c.w / 2, y: cy - 58, texto: cortar(c.nome, Math.floor((c.w - 6) / 13.8)), tam: 23, apagado: c.espera ? 0.6 : 0.3 }));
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
  return new Set(q?.funcao === 'anônima' ? q.variaveis.slice(0, q.proprias).map((v) => v.nome) : []);
};
function blocoDaAnonima(cs: CaixaDeVariavel[], maximo: number, nome: string): Bloco {
  const { w, h } = emLinhas(cs, maximo);
  const b = blocoDeVariaveis(cs, maximo, { w, h });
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
/** Uma lista que não cabe em `n` letras mostra o primeiro e os últimos: é no fim que o programa costuma pôr. */
function semOMeio(itens: Valor[], p: Passo, n: number, conjunto: boolean): string {
  const [abre, fecha] = conjunto ? ['{', '}'] : ['[', ']'];
  const ts = itens.slice(0, 1).concat(itens.slice(1).slice(-12)).map((v) => emTexto(v, p, 1));
  const inteiro = `${abre}${ts.join(', ')}${fecha}`;
  if (ts.length === itens.length && inteiro.length <= n) return inteiro;
  for (let k = 1; k < ts.length; k++) {
    const t = `${abre}${ts[0]}, …, ${ts.slice(k + (k === 1 && ts.length === itens.length ? 1 : 0)).join(', ')}${fecha}`;
    if (t.length <= n && !t.includes('…, }') && !t.includes('…, ]')) return t;
  }
  return cortar(inteiro, n);
}
function recolher(d: Desenho, p: Passo, estreita: boolean): Recolhida {
  const o = p.montao[String(d.id)];
  const letras = estreita ? 30 : 38;
  const pecas = d.cena?.pecas.filter((q) => (q.tipo === 'circulo' || (q.tipo === 'caixa' && (!q.papel || q.papel === 'valor'))) && q.texto).map((q) => q.texto!) ?? [];
  const texto = d.forma === 'matriz' ? `${d.grade!.length} linhas` : d.cena && !o?.itens ? [...new Set(pecas)].join(', ') || 'sem itens' : o?.itens && o.tipo !== 'tupla' ? semOMeio(o.itens, p, letras, o.tipo === 'conjunto') : o ? emTexto({ ref: d.id }, p) : '';
  return { id: d.id, nome: d.rotulo ?? (d.nomes[0] ? cortar(d.nomes[0], 18) : (d.titulo || d.forma).replace(/\s*#\d+$/, '')), texto: cortar(texto, letras) };
}
/** Quantas ficam à vista recolhidas; das outras fica a conta. */
const RECOLHIDAS = 10;
function blocoDeRecolhidas(rs: Recolhida[], maximo: number, tam: number): Bloco {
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
  const H = linhas.length * 42 + (rs.length > RECOLHIDAS ? 34 : 0) + 16;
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
      if (rs.length > RECOLHIDAS) nota(m, 'maisRecolhidas', `mais ${rs.length - RECOLHIDAS} estruturas`, cx, cy + H / 2 - 28);
    },
  };
}

/** Os vetores do mesmo tamanho que o programa lê com o mesmo índice: um do lado do outro, eles são uma tabela. */
function acharParalelos(passos: Passo[], fichas: Fichas): number[][] {
  const indices = new Map<number, Set<number>>();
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
    if (naoServe.has(a) || naoServe.has(b) || visto.get(a)!.itens !== visto.get(b)!.itens || visto.get(a)!.itens < 2 || sim < total * 0.6) continue;
    if (![...(indices.get(a) ?? [])].some((x) => indices.get(b)?.has(x))) continue;
    // quem já tem par traz o grupo inteiro
    const g = [...new Set([...(grupoDe.get(a) ?? [a]), ...(grupoDe.get(b) ?? [b])])];
    for (const x of g) grupoDe.set(x, g);
  }
  const grupos = [...new Set(grupoDe.values())];
  return grupos;
}

/** Um grupo de funções que se chamam o tempo todo: o espaço das variáveis é o mesmo, para a cena não andar a cada chamada. */
function classesDeFuncao(passos: Passo[]): (p: Passo) => string {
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

const OBJETOS = -1;

export function arranjoGeral(vista: Vista, passos: Passo[]): Arranjo {
  const { estreita } = vista;
  anotarEspera(passos);
  anotarParadas(passos);
  anotarChamadas(passos);
  const t = medir(passos, estreita);
  let fichas = acharFichas(passos, estreita);
  let jaSoltos = new WeakMap<Passo, number[]>();
  /** Os objetos em cartões: os que nenhum desenho nem ficha mostra. */
  const soltos = (p: Passo) => {
    let ids = jaSoltos.get(p);
    if (!ids) {
      const f = nasFichas(p, fichas);
      jaSoltos.set(p, (ids = f.size ? soltosDe(p).filter((id) => !f.has(id)) : soltosDe(p)));
    }
    return ids;
  };
  /** As arrumações dos cartões, da mais larga para a mais estreita. */
  const arrumacoes = (): Objetos[] => {
    const elenco = reunirObjetos(passos, soltos);
    const os: Objetos[] = [];
    if (!elenco) return os;
    // cada objeto do vetor na sua linha, do lado da casa que o guarda
    if (elenco.noVetor.size > 1 && elenco.noVetor.size < 8) os.push(arrumarObjetos(elenco, estreita ? 600 : 1000, false, false, true));
    const larguras: [number, boolean][] = estreita ? [[600, true], [900, true], [1100, false], [760, false], [480, false]] : [[1500, false], [1050, false], [700, false], [420, false]];
    for (const curtos of elenco.usados.length > 6 && elenco.umaClasse ? [false, true] : [false])
      for (const [larg, descendo] of larguras) {
        const o = arrumarObjetos(elenco, larg, descendo, curtos);
        if (!os.some((x) => Math.abs(x.w - o.w) < 4 && Math.abs(x.h - o.h) < 4)) os.push(o);
      }
    return os;
  };
  let objetos = arrumacoes();
  // cartões demais para a tela: os que estão num vetor viram uma tabela
  if (objetos.length && objetos[0].onde.size > 8 && Math.max(...objetos.map((o) => Math.min(vista.w / (o.w + 60), vista.h / (o.h + 160)))) < (estreita ? 0.42 : 0.5)) {
    const mais = acharFichas(passos, estreita, true);
    if (mais.size > fichas.size) {
      fichas = mais;
      jaSoltos = new WeakMap();
      objetos = arrumacoes();
    }
  }
  const paralelos = new Map(acharParalelos(passos, fichas).flatMap((g) => g.map((id) => [id, g] as const)));
  const comLugar = objetos[0]?.onde;
  const grafos = andarNosGrafos(passos);
  const ultimo = passos[passos.length - 1];
  const MAXIMO = estreita ? MAXIMO_DE_CAIXAS.telefone : MAXIMO_DE_CAIXAS.pc;
  const LARGS = LARGURAS[estreita ? 'telefone' : 'pc'];
  const maximo = estreita ? 600 : 1300;
  const classeDe = classesDeFuncao(passos);
  /** O espaço das variáveis em cada largura é o do passo que tem mais: a cena não se mexe quando uma aparece. */
  const espacos = new Map<string, { w: number; h: number }[]>();
  /** Uma função que passa um bom tempo sem nenhuma caixa não guarda o lugar delas: a estrutura fica no meio da tela. */
  const semCaixas = new Set<Passo>();
  const ordem = new Map<string, number>();
  /** As variáveis que já estão escritas num vértice à vista: não repetem o valor numa caixa. */
  const nosVertices = (p: Passo, quais?: Set<number>) => new Set([...(grafos.get(p.passo) ?? [])].flatMap(([id, g]) => (!quais || quais.has(id) ? g.agora.map((a) => a.nome) : [])));
  {
    for (const p of passos) for (const v of daEspera.get(p)?.variaveis ?? []) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
    const feitas = new Set<string>();
    const vazios = new Map<string, { passos: Passo[]; vezes: number; vazio: boolean | null }>();
    for (const p of passos) {
      for (const v of variaveisDe(p)) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
      const noVertice = nosVertices(p);
      const daAnonima = nomesDaAnonima(p);
      const naFicha = nasFichas(p, fichas);
      const cs = caixasDe(p, (id) => naFicha.has(id) || !!comLugar?.has(id), estreita, ordem).filter((c) => !daAnonima.has(c.nome) && !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome)).slice(0, MAXIMO);
      const classe = classeDe(p);
      const v = vazios.get(classe) ?? { passos: [], vezes: 0, vazio: null };
      vazios.set(classe, v);
      if (v.vazio !== !cs.length) [v.vazio, v.vezes] = [!cs.length, v.vezes + 1];
      if (!cs.length) v.passos.push(p);
      const e = espacos.get(classe) ?? LARGS.map(() => ({ w: 0, h: 0 }));
      espacos.set(classe, e);
      const chave = `${classe}/${cs.map((c) => c.w).join()}`;
      if (feitas.has(chave)) continue;
      feitas.add(chave);
      LARGS.forEach((m, i) => {
        const { w, h } = emLinhas(cs, m);
        e[i] = { w: Math.max(e[i].w, w), h: Math.max(e[i].h, h) };
      });
    }
    // só quando as caixas não vão e voltam a toda hora
    for (const v of vazios.values()) if (v.vezes <= 5) for (const p of v.passos) semCaixas.add(p);
  }
  const espacoEm = (p: Passo) => (semCaixas.has(moldeDe(p)) ? [] : (espacos.get(classeDe(p)) ?? []));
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
      // `_` diz que o valor não interessa
      desenhosDe.set(p, [...p.desenhos.filter((d) => !(d.nomes.length && d.nomes.every((n) => n === '_'))).filter((d) => !d.espera || valem?.has(d.id) || fichas.has(d.id)), ...faltam].sort((a, b) => t.ordem.get(a.id)! - t.ordem.get(b.id)!));
    }
  }
  const aVista = (p: Passo) => {
    const ds = p.molde && desenhosDe.get(p.molde);
    if (!ds) return desenhosDe.get(p) ?? p.desenhos.filter((d) => !d.espera);
    // entre dois passos: as mesmas estruturas de quem está falando, com o conteúdo de agora
    return ds.map((d) => p.desenhos.find((x) => x.id === d.id && x.forma === d.forma) ?? d).filter((d) => p.montao[String(d.id % 1e9)] || d.cena);
  };
  const temObjetos = (p: Passo) => !!comLugar && soltos(p).some((id) => comLugar.has(id));

  // ----- o quanto cada estrutura é usada, e quando -----
  const usadas = (p: Passo) => {
    const nomes = new Set(p.daLinha);
    const s = new Set<number>();
    // os objetos que as variáveis da linha seguram, como peças de um desenho
    const seguros = new Set(variaveisDe(p).filter((v) => nomes.has(v.nome) && ehRef(v.valor)).map((v) => `o${v.valor.ref}`));
    for (const d of aVista(p)) if ((seguros.size && d.cena?.pecas.some((q) => seguros.has(q.chave ?? ''))) || d.marcas?.lidas.length || d.marcas?.escritas.length || d.nomes.some((n) => nomes.has(n.split('.').pop()!)) || grafos.get(p.passo)?.get(d.id)?.agora.some((a) => nomes.has(a.nome))) s.add(d.id);
    for (const [id, f] of fichas) if (aVista(p).some((d) => d.id === id) && ([...(p.objetos?.escritas ?? []), ...(p.objetos?.lidas ?? [])].some((x) => f.membros.has(x)) || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && f.membros.has(v.valor.ref)))) s.add(id);
    if (temObjetos(p) && (p.objetos?.escritas.length || p.objetos?.lidas.length || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && comLugar!.has(v.valor.ref)))) s.add(OBJETOS);
    return s;
  };
  const daLinhaDe = passos.map(usadas);
  // na tela, um passo mostra o que a linha anterior acabou de fazer e o que a de agora vai usar
  const usosEm = daLinhaDe.map((s, i) => (i ? new Set([...s, ...[...daLinhaDe[i - 1]].filter((id) => id === OBJETOS || passos[i].montao[String(id % 1e9)])]) : s));
  /** Em que passos cada estrutura entra na linha. */
  const quandoUsa = new Map<number, number[]>();
  daLinhaDe.forEach((s, i) => s.forEach((id) => (quandoUsa.get(id) ?? quandoUsa.set(id, []).get(id)!).push(i)));
  const maisUsada = Math.max(1, ...[...quandoUsa.values()].map((xs) => xs.length));
  const pesoDe = (id: number) => (quandoUsa.get(id)?.length ?? 0) / maisUsada;

  /** Os vetores que guardam os objetos dos cartões. */
  const guardam = new Set<number>();
  if (comLugar) for (const p of passos) for (const d of p.desenhos) if (d.forma === 'vetor' && !d.cena && !guardam.has(d.id) && p.montao[String(d.id)]?.itens?.some((v) => ehRef(v) && comLugar.has(v.ref))) guardam.add(d.id);

  /** Em que arrumações os objetos do vetor ficam cada um na sua linha. */
  const emColuna = objetos.map((o) => {
    const ys = [...o.doVetor].flatMap((id) => (o.onde.has(id) ? [Math.round(o.onde.get(id)!.y)] : []));
    return new Set(ys).size === ys.length;
  });

  const planos = acharPlanos(passos);
  const retas = acharRetas(passos);

  // ----- as peças de um passo -----
  type Montagem = Pick<Estado, 'passo' | 'pecas'>;
  /** As estruturas do passo que ficam grandes, cada uma com as formas que pode ter. */
  const montagens = (e: Montagem, quais: Set<number> | undefined): Montavel[] => {
    const p = e.passo;
    const ds = aVista(p).filter((d) => !quais || quais.has(d.id));
    const letras = emLetras(p);
    const usados = new Set<number>();
    const naTabela = new Set<string>();
    const ms: Montavel[] = [];
    const g = grafos.get(p.passo);
    for (const d of ds) {
      if (usados.has(d.id)) continue;
      const juntos = paralelos.has(d.id) ? ds.filter((x) => !usados.has(x.id) && paralelos.get(d.id) === paralelos.get(x.id)).slice(0, 6) : [d];
      for (const x of juntos) usados.add(x.id);
      const peso = Math.max(...juntos.map((x) => pesoDe(x.id)));
      let formas: Bloco[];
      if (fichas.has(d.id)) formas = (fichas.get(d.id)!.linhas > 8 ? [12, 8] : [12]).map((n) => ({ ...blocoDeFicha(d, e, fichas.get(d.id)!, t, n), perde: n < 12 ? 0.1 : 0 }));
      else if (d.cena) formas = blocosDaCena(d, p, t, estreita, g?.get(d.id));
      else if (d.forma === 'matriz' || (t.tabela.has(d.id) && !p.montao[String(d.id)]?.itens?.length)) {
        const lados = ladosDe(d, p, t, letras.filter((x) => !naTabela.has(x.nome)));
        for (const x of lados) if (x) naTabela.add(x.nome);
        formas = blocosDeTabela(d, e, t, estreita, lados);
      } else formas = p.montao[String(d.id)]?.entradas ? blocosDePares(d, e, t, estreita) : blocosDeCasas(juntos, e, t, estreita, guardam.has(d.id));
      ms.push({ formas, peso, ids: juntos.map((x) => x.id) });
    }
    for (const x of planos) {
      const b = blocoDoPlano(x, p);
      if (b) ms.push({ formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.5 });
    }
    const reta = p.reta && retas.get(p.reta);
    if (reta) {
      const b = blocoDaReta(reta, p, estreita);
      ms.push({ formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.8 });
    }
    for (const x of letras) if (!naTabela.has(x.nome)) ms.push({ formas: blocosDeLetras(x, t, estreita), peso: 0.6 });
    return ms;
  };
  /**
   * Os cartões e o vetor que guarda os objetos são uma coisa só: com os cartões
   * um embaixo do outro, o vetor fica em pé do lado deles; com os cartões lado a
   * lado, o vetor fica deitado em cima. Assim cada seta sai da casa e chega livre.
   */
  const comObjetos = (ms: Montavel[], formas: Bloco[]) => {
    const k = ms.findIndex((m) => m.ids?.some((id) => guardam.has(id)));
    if (k < 0) {
      ms.push({ formas, peso: pesoDe(OBJETOS) });
      return;
    }
    const [emPe, ...deitados] = ms[k].formas;
    const juntas = formas.flatMap((o, i) => (emColuna[i] ? [doLado(emPe, o)] : deitados.slice(0, 3).map((v) => emCimaDe(v, o))));
    ms[k] = { formas: juntas, peso: Math.max(ms[k].peso ?? 0, pesoDe(OBJETOS)), ids: ms[k].ids };
  };
  /** Que fichas existem: os objetos que passaram a ser linha de uma tabela não guardam mais o lugar do cartão. */
  const faseDe = (p: Passo) => [...fichas.keys()].filter((id) => p.montao[String(id)]).join();
  const recortes = new Map<string, { x: number; y: number; w: number; h: number }>();
  if (fichas.size && objetos.length) {
    const vivos = new Map<string, Set<number>>();
    for (const p of passos) {
      const f = faseDe(p);
      const s = vivos.get(f) ?? vivos.set(f, new Set()).get(f)!;
      for (const id of soltos(p)) s.add(id);
    }
    for (const [f, ids] of vivos)
      objetos.forEach((o, i) => {
        const ls = [...ids].flatMap((id) => o.onde.get(id) ?? []);
        if (!ls.length) return;
        const [x0, x1] = [o.emPe ? -o.w / 2 : Math.min(...ls.map((l) => l.x - l.w / 2)), Math.max(...ls.map((l) => l.x + l.w / 2))];
        const [y0, y1] = [Math.max(-o.h / 2, Math.min(...ls.map((l) => l.y - l.h / 2)) - 62), Math.min(o.h / 2, Math.max(...ls.map((l) => l.y + l.h / 2)) + 14)];
        recortes.set(`${f}/${i}`, { x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 });
      });
  }
  const noRecorte = (b: Bloco, p: Passo, i: number): Bloco => {
    const r = recortes.get(`${faseDe(p)}/${i}`);
    return r ? { ...b, w: Math.max(200, r.w), h: r.h + (b.h - objetos[i].h), por: (m, x, y) => b.por(m, x - r.x, y - r.y) } : b;
  };
  const formasDosObjetos = (e: Montagem) => objetos.map((o, i) => ({ ...noRecorte(blocoDeObjetos(e, o, ultimo, soltos), e.passo, i), perde: (i ? 0.03 : 0) + (o.curtos ? 0.12 : 0) }));
  /** As caixas e as estruturas recolhidas, cada uma em mais de uma largura. */
  const formasDasCaixas = (cs: CaixaDeVariavel[], p: Passo, escondidas: number): Bloco[] => {
    const e = espacoEm(p);
    return LARGS.flatMap((m, i) => {
      const { w, h } = emLinhas(cs, m);
      const lugar = { w: Math.max(e[i]?.w ?? 0, w), h: Math.max(e[i]?.h ?? 0, h) };
      return i && lugar.w >= Math.max(e[i - 1]?.w ?? 0, emLinhas(cs, LARGS[i - 1]).w) ? [] : [blocoDeVariaveis(cs, m, lugar, escondidas)];
    });
  };
  const formasDasRecolhidas = (rs: Recolhida[]) => (estreita ? [780, 520] : [1300, 800, 500]).map((m) => blocoDeRecolhidas(rs, m, estreita ? 30 : 25));
  /** A faixa da conta, em cima de tudo. */
  const MESA = estreita ? 132 : 146;
  const folgas = { lados: estreita ? 36 : 110, alto: MESA + 16, maximo: estreita ? 0.95 : 1 };
  const plantas = new Map<string, Planta>();
  /** O mesmo conjunto, do mesmo tamanho, tem sempre a mesma planta. */
  const plantaDe = (ms: Montavel[], ordem: 'melhor' | 'altas' | 'dada' = 'melhor'): Planta => {
    const chave = ordem + ms.map((m) => `${Math.round((m.peso ?? 0) * 20)}:${m.formas.map((f) => `${Math.round(f.w)}x${Math.round(f.h)}`).join()}`).join('|');
    let r = plantas.get(chave);
    if (!r) plantas.set(chave, (r = fazerPlanta(ms, vista, folgas, ordem)));
    return r;
  };

  let ordemDaCena: 'altas' | 'dada' = 'dada';
  /** De cada passo, as estruturas que ficam grandes. As outras viram uma linha com o nome e os valores. */
  const grandes = new Map<number, Set<number>>();
  {
    const contas = new Map<string, number>();
    const idsDe = (p: Passo) => [...aVista(p).map((d) => d.id), ...(temObjetos(p) ? [OBJETOS] : [])];
    const chaveCom = (p: Passo, ids: number[], quais: Set<number>) => `${classeDe(p)}${semCaixas.has(p) ? '-' : ''}/${fichas.size ? faseDe(p) : ''}/${ids.map((id) => `${quais.has(id) ? '+' : ''}${id}`)}/${emLetras(p).map((x) => x.nome)}`;
    const montadas = (p: Passo, quais: Set<number>) => {
      const e = { passo: p, pecas: {} };
      const ms = montagens(e, quais);
      if (quais.has(OBJETOS) && temObjetos(p)) comObjetos(ms, formasDosObjetos(e));
      const rs = aVista(p).filter((d) => !quais.has(d.id)).map((d) => recolher(d, p, estreita));
      if (rs.length) ms.push({ formas: formasDasRecolhidas(rs), peso: 0.4 });
      const cs = formasDasCaixas([], p, 0).filter((f) => f.w);
      if (cs.length) ms.push({ formas: cs, peso: 0.6 });
      return ms;
    };
    const letraCom = (p: Passo, ids: number[], quais: Set<number>) => {
      const chave = chaveCom(p, ids, quais);
      let r = contas.get(chave);
      if (r === undefined) contas.set(chave, (r = plantaDe(montadas(p, quais)).menor));
      return r;
    };
    const proximo = new Map<number, number>();
    /** Quando a linha usa a estrutura de novo, a partir do passo `i`. */
    const proximoUso = (id: number, i: number) => {
      const xs = quandoUsa.get(id) ?? [];
      let k = proximo.get(id) ?? 0;
      while (k < xs.length && xs[k] < i) k++;
      proximo.set(id, k);
      return xs[k] ?? Infinity;
    };
    /** O que fica grande em cada passo. Para juntar o que o programa usa, a letra desce até `minimo`; para mostrar o resto, até `bom`. */
    const escolher = (bom: number, minimo: number, fora: Set<number> = new Set()) => {
      let quais = new Set<number>();
      let antes = '';
      const conhecidas = new Set<number>();
      proximo.clear();
      const doPasso: { ids: number[]; quais: Set<number> }[] = [];
      passos.forEach((p, i) => {
        const ids = idsDe(p);
        const agora = usosEm[i];
        const chave = ids.join();
        const faltam = ids.filter((id) => !quais.has(id) && !fora.has(id) && (agora.has(id) || !conhecidas.has(id)));
        if (chave !== antes || faltam.length) {
          antes = chave;
          for (const id of faltam) conhecidas.add(id);
          let novas = new Set([...quais, ...faltam]);
          // quando não cabe, sai primeiro a que o programa vai demorar mais para usar de novo
          for (;;) {
            const letra = letraCom(p, ids, novas);
            if (letra >= bom) break;
            // uma estrutura sozinha nunca vira uma linha de texto
            if (ids.filter((id) => novas.has(id)).length < 2) break;
            const saem = ids.filter((id) => novas.has(id) && !agora.has(id)).map((id) => [id, proximoUso(id, i)]).sort((a, b) => b[1] - a[1] || pesoDe(a[0]) - pesoDe(b[0]));
            if (!saem.length) break;
            // a que ainda vai ser usada só sai quando a letra fica pequena demais
            if (saem[0][1] < Infinity && letra >= minimo) break;
            const sem = new Set(novas);
            sem.delete(saem[0][0]);
            // tirar uma que não faz diferença só esconde
            if (saem[0][1] === Infinity && letra >= minimo && letraCom(p, ids, sem) < letra * 1.12) break;
            novas = sem;
          }
          quais = novas;
        }
        doPasso.push({ ids, quais });
      });
      // o que ficou de fora volta quando cabe no trecho inteiro em que estaria escondido
      const todas = new Set(doPasso.flatMap((x) => x.ids));
      for (const id of [...todas].sort((a, b) => pesoDe(b) - pesoDe(a))) {
        for (let i = 0; i < doPasso.length; ) {
          const fora = (k: number) => k < doPasso.length && doPasso[k].ids.includes(id) && !doPasso[k].quais.has(id);
          if (!fora(i)) {
            i++;
            continue;
          }
          let ate = i;
          let cabe = true;
          let ja = '';
          while (fora(ate)) {
            const { ids, quais } = doPasso[ate];
            const chave = `${ids}/${[...quais]}`;
            if (cabe && chave !== ja) cabe = letraCom(passos[ate], ids, new Set([...quais, id])) >= bom;
            ja = chave;
            ate++;
          }
          if (cabe) {
            const mais = new Map<Set<number>, Set<number>>();
            for (let k = i; k < ate; k++) {
              const x = doPasso[k];
              if (!mais.has(x.quais)) mais.set(x.quais, new Set([...x.quais, id]));
              x.quais = mais.get(x.quais)!;
            }
          }
          i = ate;
        }
      }
      let trocas = 0;
      doPasso.forEach((x, i) => {
        const antes = doPasso[i - 1];
        if (antes && antes.quais !== x.quais && x.ids.some((id) => antes.ids.includes(id) && antes.quais.has(id) !== x.quais.has(id))) trocas++;
      });
      return { doPasso, trocas };
    };
    // uma letra um pouco menor o tempo todo incomoda menos do que estruturas que entram e saem
    let melhor: ReturnType<typeof escolher> | null = null;
    for (const [bom, minimo] of estreita ? [[0.38, 0.33], [0.34, 0.31], [0.32, 0.29]] : [[0.38, 0.3], [0.32, 0.27]]) {
      const e = escolher(bom, minimo);
      if (!melhor || e.trocas < melhor.trocas * 0.6) melhor = e;
      if (melhor.trocas < 3) break;
    }
    // ainda entram e saem demais, ou a letra fica miúda no telefone: as menos usadas ficam numa linha de texto do começo ao fim, com os valores
    /** O quanto a letra fica abaixo da de ler, somando os passos. */
    const miudos = (e: ReturnType<typeof escolher>) => (estreita ? e.doPasso.reduce((s, x, i) => s + Math.min(1, 3 * Math.max(0, 1 - letraCom(passos[i], x.ids, x.quais) / 0.31)), 0) / passos.length : 0);
    const defeito = (e: ReturnType<typeof escolher>) => e.trocas * 1.5 + miudos(e) * 40;
    const fora = new Set<number>();
    // uma que passa pela tela e some não é a que ocupa o lugar, e uma tabela, uma fila ou uma árvore em texto não diz nada
    const presente = new Map<number, number>();
    for (const x of melhor!.doPasso) for (const id of x.ids) presente.set(id, (presente.get(id) ?? 0) + 1);
    const pouco = [...presente.keys()].filter((id) => id !== OBJETOS && !t.tabela.has(id) && !t.cena.has(id) && pesoDe(id) < 0.6 && presente.get(id)! > passos.length * 0.2).sort((a, b) => pesoDe(a) - pesoDe(b));
    let atual = defeito(melhor!);
    while (atual > Math.max(4, passos.length / 30) && pouco.length && fora.size < 4) {
      fora.add(pouco.shift()!);
      const e = escolher(estreita ? 0.32 : 0.34, estreita ? 0.29 : 0.3, fora);
      const d = defeito(e);
      if (d < atual * 0.9 && e.trocas <= Math.max(3, melhor!.trocas)) [melhor, atual] = [e, d];
    }
    melhor!.doPasso.forEach((x, i) => grandes.set(passos[i].passo, x.quais));
    // a ordem das estruturas é uma só, do começo ao fim: a que soma mais nos conjuntos que aparecem
    const quantos = new Map<string, [number, number]>();
    melhor!.doPasso.forEach((x, i) => {
      const chave = chaveCom(passos[i], x.ids, x.quais);
      const [n, k] = quantos.get(chave) ?? [0, i];
      quantos.set(chave, [n + 1, k]);
    });
    let sobra = 0;
    for (const [n, i] of [...quantos.values()].sort((a, b) => b[0] - a[0]).slice(0, 12)) {
      const ms = montadas(passos[i], melhor!.doPasso[i].quais);
      if (ms.length > 2) sobra += n * (plantaDe(ms, 'altas').nota - plantaDe(ms, 'dada').nota);
    }
    ordemDaCena = sobra > 0 ? 'altas' : 'dada';
  }

  const guardados = new WeakMap<Estado, { m: Atores; w: number; h: number }>();
  const montar = (e: Estado) => {
    let g = guardados.get(e);
    if (g) return g;
    const p = e.passo;
    const quais = grandes.get(moldeDe(p).passo);
    const ds = aVista(p).filter((d) => !quais || quais.has(d.id));
    const recolhidas = aVista(p).filter((d) => !ds.includes(d)).map((d) => recolher(d, p, estreita));
    const ms = montagens(e, quais);
    const tem = temObjetos(p) && (!quais || quais.has(OBJETOS));
    if (tem) comObjetos(ms, formasDosObjetos(e));
    else if (temObjetos(p)) recolhidas.push({ id: 'objetos', nome: 'objetos', texto: cortar([...new Set(soltos(p).map((id) => nomeDeObjeto(p, id)))].join(', '), estreita ? 30 : 38) });
    const daAnonima = nomesDaAnonima(p);
    const noVertice = nosVertices(p, quais);
    // o que já tem o nome escrito em algum bloco à vista não ganha caixa
    const comNome = new Set([...ms.flatMap((m) => [...(m.formas[0].nomes ?? [])].filter((n) => m.formas.every((f) => !f.nomes || f.nomes.has(n)))), ...ds.flatMap((d) => (d.cena ? (d.apontados ?? []).filter((a) => !a.campo).map((a) => a.nome) : []))]);
    const seguros = new Set(variaveisDe(p).flatMap((v) => (ehRef(v.valor) && comNome.has(v.nome) ? [v.valor.ref] : [])));
    const caixas = caixasDe(p, (id) => seguros.has(id) || (tem && !!comLugar?.has(id)), estreita, ordem, comNome).filter((c) => !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome));
    const soltas = caixas.filter((c) => !daAnonima.has(c.nome));
    const cs = asQueCabem(soltas, p);
    if (soltas.length < caixas.length) ms.push({ formas: [blocoDaAnonima([...daAnonima].flatMap((n) => caixas.filter((c) => c.nome === n)), maximo, cortar(p.pronta?.nome ?? nomeDaChamada(p, p.quadros.length - 1), 24))] });
    if (recolhidas.length) ms.push({ formas: formasDasRecolhidas(recolhidas), peso: 0.4 });
    const dasCaixas = formasDasCaixas(cs, p, soltas.length - cs.length).filter((f) => f.w);
    if (dasCaixas.length) ms.push({ formas: dasCaixas, peso: 0.6 });
    const planta = plantaDe(ms, ordemDaCena);
    const melhor = { W: planta.w, H: planta.h };
    const m: Atores = new Map();
    for (const l of planta.lugares) emEscala(ms[l.i].formas[l.forma], l.escala).por(m, l.x, l.y);
    // a casa que guarda um objeto aponta para o cartão dele
    if (tem)
      for (const d of ds.filter((d) => !fichas.has(d.id))) {
        const pares = (p.montao[String(d.id)]?.itens ?? p.montao[String(d.id)]?.entradas?.map((x) => x[1]) ?? []).slice(0, 300).flatMap((v, k) => {
          const chave = chaveDaCasa(d, p, e.pecas, 0, k);
          const [a, b] = [m.get(chave), ehRef(v) ? m.get(`no:${v.ref}`) : undefined];
          return a && b ? [{ chave, a, b }] : [];
        });
        const caminhos = pares.map(({ chave, a, b }) => ({ chave, a, b, pontos: curva({ ...a, y: a.y + (b.y >= a.y + 100 && Math.abs(b.x - a.x) < (b.y - a.y) * 2 ? 24 : 0), no: true }, { ...b, no: true }, 0) }));
        // só quando todas descem livres, sem passar por dentro de outra peça nem cruzar outra seta
        const outras = [...m].flatMap(([k, a]) => (a.forma === 'aresta' || a.forma === 'moldura' || /^(num|indice|nome|classe|valor|campo|rotulo):/.test(k) ? [] : [{ ...a, w: Math.max(a.w, a.texto.length * a.tam * 0.5), h: Math.max(a.h, a.tam), no: true }]));
        const desce = caminhos.every(({ a, b }) => b.y >= a.y + 100);
        if (caminhos.some(({ a, b, pontos }, i) => (!desce && b.x - b.w / 2 < a.x + a.w / 2 + 30) || atravessa(pontos.slice(1, -1), outras.filter((c) => (c.x !== b.x || c.y !== b.y) && (c.x !== a.x || c.y !== a.y))) || caminhos.slice(0, i).some((o) => (desce ? (o.a.x - a.x) * (o.b.x - b.x) : (o.a.y - a.y) * (o.b.y - b.y)) < 0))) continue;
        for (const { chave, a, pontos } of caminhos) m.set(`liga:${chave}`, novo({ forma: 'aresta', pontos, x: a.x, y: a.y, w: 3, seta: 1, apagado: 0.45, camada: -1 }));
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
      if (n) m.set('saida', novo({ forma: 'texto', x: 0, y: -melhor.H / 2 - 38 - (n + 1) * s.salto, texto: s.titulo, tam: Math.max(20, s.tam * 0.72), mono: false, apagado: 0.45 }));
    }
    acomodarNomes(m);
    guardados.set(e, (g = { m, w: melhor.W, h: melhor.H }));
    return g;
  };
  /** A saída no fim: o alto que sobra na tela depois de a cena ocupar a largura, com lugar para pelo menos quatro linhas. */
  const saidaDoFim = (e: Estado, w: number, h: number) => {
    const larg = Math.max(w + (estreita ? 36 : 110), estreita ? 400 : 700);
    // numa cena grande, vista de longe, a letra da saída cresce para continuar legível
    const k = Math.max(1, Math.min(1.7, 0.46 / Math.min(vista.w / larg, vista.h / (h + 260))));
    const sobra = (vista.h * larg) / vista.w - h - 150;
    return saidaNoEspaco(e.saida, larg - 30, Math.max((estreita ? 200 : 162) * k, Math.min((estreita ? 560 : 400) * k, sobra)), 28 * k);
  };
  const daFaixa = (e: Estado) => MESA + aMaisNaFaixa(e, estreita);
  /** O alto que fica livre: para a conta e, no fim, para as linhas da saída. */
  const alto = (e: Estado, w: number, h: number) => {
    if (!e.fim) return daFaixa(e);
    const s = saidaDoFim(e, w, h);
    return Math.max(MESA, 90 + (s.linhas.length + 1) * s.salto);
  };
  const focoDe = (e: Estado) => {
    const { m } = montar(e);
    for (const q of e.foco) {
      // o campo de um cartão: a bolinha fica no cartão, sem tapar o valor
      const k = q.replace(/^valor:(\d+):.*$/, 'no:$1');
      // a variável que virou índice ou está num vértice não tem caixa: vale o nome dela
      const nome = k.startsWith('var:') ? k.slice(4) : '';
      const a = m.get(k) ?? (k.startsWith('no:') ? [...m].find(([c]) => c.endsWith(`:o${k.slice(3)}`))?.[1] : nome ? [...m].find(([c]) => /^(indice|vertice):/.test(c) && c.endsWith(`:${nome}`))?.[1] : undefined)
        // numa estrutura que virou uma linha de texto, a bolinha fica na linha dela
        ?? m.get(`recolhida:${/^(?:casa|cena|bloco|num|peca|par):(\d+)/.exec(k)?.[1]}:nome`);
      if (a) return a;
    }
    return null;
  };
  const pontos = new WeakMap<Estado, { x: number; y: number; z: number }>();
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
      const legivel = estreita ? 0.25 : 0.27;
      // sem nada em uso numa cena grande, a câmera mostra o começo dela
      const a = focoDe(e) ?? [...g.m.values()].find((x) => x.forma !== 'aresta' && x.forma !== 'moldura');
      if (zoom >= legivel || !a || e.fim) return { x: 0, y, z: 0, w, h };
      // não cabe com letra legível: a câmera chega no que está em uso
      const [vw, vh] = [vista.w / legivel, vista.h / legivel];
      const meio = (alvo: number, tudo: number, ve: number) => (ve >= tudo ? 0 : Math.max(-(tudo - ve) / 2, Math.min((tudo - ve) / 2, alvo)));
      return { x: meio(a.x, w, vw), y: y + meio(a.y - 40 - y, h, vh), z: 0, w: vw, h: vh, passeia: true };
    },
    ponto(e) {
      let p = pontos.get(e);
      if (p) return p;
      const g = montar(e);
      const a = focoDe(e);
      // em cima de um objeto ficam os nomes de quem aponta para ele
      const onde = a ? cantoLivre(g.m, a, (e.foco[0] ?? '').startsWith('no:') && a.forma === 'bloco') : [-g.w / 2, -g.h / 2 - 20];
      pontos.set(e, (p = { x: onde[0], y: onde[1], z: a ? -30 : -20 }));
      return p;
    },
    mesa(e) {
      const c = this.camera(e);
      return { x: c.x, y: c.y - c.h / 2 + 74, z: 0 };
    },
  };
}
