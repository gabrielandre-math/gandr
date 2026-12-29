// Onde cada coisa fica na cena, para um estado do programa. O mundo tem três
// medidas: x para a direita, y para baixo e z para o fundo. O mesmo estado dá
// sempre o mesmo arranjo, e a peça leva a chave dela de um estado para o outro:
// é isso que deixa a cena andar para a frente e para trás.
import { alcance, cortar, filhosDe, valorDoObjeto, type Acontecimento, type Estado } from './acontecimentos';
import { soltosDe } from './cartoes';
import { arranjoGeral } from './geral';
import { chaoDe, letraDoMapa } from './casas';
import { emCasa } from './nome';
import { emEscala } from './planta';
import { arvoreDeChamadas, blocoDasChamadas } from './recursao';
import { anotarEspera, variaveisEmEspera } from './medidas';
import { ehRef, recebidas, recursaoEm, variaveisDe, ordemDe, type Desenho, type Passo, type Valor, type Variavel } from './rastro';

export type Forma = 'bloco' | 'disco' | 'texto' | 'aresta' | 'chao' | 'moldura';
export interface Ator {
  forma: Forma;
  x: number;
  y: number;
  z: number;
  w: number;
  h: number;
  /** Quanto o bloco tem de fundo. */
  esp: number;
  r: number;
  texto: string;
  tam: number;
  /** Onde o texto fica no bloco: no meio (0) ou no alto (1). */
  alto: number;
  peso: number;
  mono: boolean;
  anc: 'e' | 'c' | 'd';
  alfa: number;
  /** De 0 a 1: em uso agora, mudou agora, já usado, fora de cena. */
  uso: number;
  verde: number;
  usado: number;
  apagado: number;
  /** Só o contorno, tracejado. */
  oco: number;
  /** O chão de um mapa: quase da cor do fundo e sem altura. */
  raso: number;
  /** A outra ponta de uma aresta. */
  x2: number;
  y2: number;
  /** O caminho de uma ligação, quando ela não é uma reta entre dois pontos. */
  pontos: [number, number][] | null;
  seta: number;
  setaInicio: number;
  /** A cor da peça, quando ela quer dizer alguma coisa (a árvore rubro-negra). */
  cor: string;
  /** Por onde a moldura é aberta: a pilha em cima, a fila dos lados. */
  abre: '' | 'cima' | 'lados';
  /** De onde a peça chega e para onde vai quando sai. */
  entra: [number, number] | null;
  sai: [number, number] | null;
  camada: number;
  /** O texto cobre o traço que passa atrás dele. */
  tapa: number;
  /** Um cartão com textos em cima: aceso, muda a beira e só um pouco o fundo, para eles continuarem legíveis. */
  cartao: number;
  /** Um nome que pode ficar em mais de um lugar: do melhor para o pior. */
  lugares?: [number, number, Ator['anc']][];
}
export type Atores = Map<string, Ator>;
/** Peças que estão na cena com outro nome: a casa de um vetor que é uma linha de tabela é a casa da tabela. */
export const apelidos = new WeakMap<Atores, Map<string, string>>();
export interface Camera {
  x: number;
  y: number;
  z: number;
  /** O tamanho do mundo que tem de caber na tela. */
  w: number;
  h: number;
  /** A cena não cabe inteira, e a câmera anda por ela. */
  passeia?: boolean;
}
export type Cenario = 'matriz' | 'colunas' | 'arvore' | 'andares' | 'geral';
/** O espaço da cena na tela, já sem a barra de cima e a legenda. */
export interface Vista {
  w: number;
  h: number;
  estreita: boolean;
  /** Uma estrutura embaixo da outra. */
  emPe?: boolean;
  /** Variáveis que não ganham caixa. */
  semCaixa?: string[];
}
/** O que a faixa da conta ocupa além de uma linha. */
export const aMaisNaFaixa = (e: Estado, estreita: boolean) => ((e.placa?.[estreita ? 1 : 0] ?? 1) - 1) * (estreita ? 46 : 40);

export interface Arranjo {
  cenario: Cenario;
  /** Quanto o fundo desce na tela a cada unidade: mostra a lateral de baixo (ou, negativo, a de cima). */
  vies: number;
  /** Mostra em cima as chamadas abertas: a cena mesma não tem lugar para elas. */
  trilha?: boolean;
  atores(e: Estado): Atores;
  camera(e: Estado): Camera;
  /** Onde o ponto verde descansa. */
  ponto(e: Estado): { x: number; y: number; z: number };
  /** Onde a conta aparece. */
  mesa(e: Estado, ev: Acontecimento): { x: number; y: number; z: number };
}

const BASE: Ator = { forma: 'bloco', x: 0, y: 0, z: 0, w: 0, h: 0, esp: 0, r: 4, texto: '', tam: 28, alto: 0, peso: 500, mono: true, anc: 'c', alfa: 1, uso: 0, verde: 0, usado: 0, apagado: 0, oco: 0, raso: 0, x2: 0, y2: 0, pontos: null, seta: 0, setaInicio: 0, cor: '', abre: '', entra: null, sai: null, camada: 0, tapa: 0, cartao: 0 };
export const novo = (a: Partial<Ator>): Ator => ({ ...BASE, ...a });

const dentro = (trechos: number[][] | undefined, l: number, c: number) =>
  !!trechos?.some((t) => (t.length === 3 ? t[0] === l && c >= t[1] && c <= t[2] : l === 0 && c >= t[0] && c <= t[1]));

/** A tabela ou o vetor principal do passo. */
export const gradeDe = (p: Passo): Desenho | undefined => p.desenhos.find((d) => d.forma === 'matriz' && !d.espera) || p.desenhos.find((d) => d.forma === 'vetor' && !d.espera);

/** Os índices que apontam para uma casa que existe. Um que saiu dos limites volta a ser uma variável: é o que se quer ver. */
export function indicesNaCena(p: Passo): Set<string> {
  const s = new Set<string>();
  for (const d of p.desenhos) {
    // a chave de um dicionário continua sendo uma variável: o par não mostra o nome dela
    if (d.espera || !d.apontados?.length || p.montao[String(d.id)]?.entradas) continue;
    const linha = (id: number) => (p.montao[String(id)]?.itens || []).length;
    const cabem = (eixo: number) => (d.forma !== 'matriz' ? linha(d.id) : eixo ? Math.max(0, ...d.grade!.map(linha)) : d.grade!.length);
    // num vetor, o nome cabe também uma casa antes da primeira e uma depois da última
    const folga = d.forma === 'matriz' ? 0 : 1;
    for (const a of d.apontados) if (!a.campo && (d.cena || (a.valor >= -folga && a.valor < cabem(a.eixo) + folga))) s.add(a.nome);
  }
  return s;
}

/** As variáveis com valor simples que não são índice de nada: as que viram caixas. */
function soltas(e: Pick<Estado, 'passo'> & Partial<Estado>) {
  const p = e.passo;
  const indices = indicesNaCena(p);
  return [...variaveisDe(p), ...variaveisEmEspera(p)].filter((v) => !ehRef(v.valor) && !indices.has(v.nome) && v.nome !== e.troca?.nome && v.valor.tipo !== 'nulo');
}

/** Em que fileira cada nome fica embaixo das casas: dois que se encostariam ficam um embaixo do outro. */
export function fileiras(nomes: { nome: string; x: number }[], tam: number): number[] {
  const f: number[] = [];
  nomes.forEach((a, i) => {
    const ocupadas = new Set(nomes.slice(0, i).flatMap((b, k) => (Math.abs(a.x - b.x) < ((a.nome.length + b.nome.length) / 2) * tam * 0.6 + 16 ? [f[k]] : [])));
    let n = 0;
    while (ocupadas.has(n)) n++;
    f.push(n);
  });
  return f;
}

/** Está fora do trecho em que a função trabalha? */
const foraDe = (t: [number, number] | undefined, k: number, apontados: { valor: number; guarda?: boolean; longe?: boolean }[] = []) => !!t && (k < t[0] || k > t[1]) && !apontados.some((a) => a.valor === k && !a.guarda && !a.longe);

const CASA = 88;
const VAO_CASA = 8;

/** Uma caixa de variável: o nome em cima, o valor dentro. */
function caixaDeVariavel(m: Atores, nome: string, texto: string, x: number, y: number, larga = Infinity, mais: Partial<Ator> = {}) {
  // um valor comprido vem em letra menor, para não cobrir a caixa do lado
  const tam = Math.min(42, (larga - 34) / (texto.length * 0.6));
  const w = Math.max(96, texto.length * tam * 0.62 + 34);
  m.set(`var:${nome}`, novo({ x, y, w, h: 88, esp: 34, texto, tam, ...mais }));
  m.set(`nome:${nome}`, novo({ forma: 'texto', x, y: y - 64, texto: cortar(nome, Math.floor(larga / 14.4)), tam: 24, apagado: 0.4, ...mais }));
}

/** Uma linha da saída em pedaços de até `n` letras, cortada entre palavras quando dá. O resto entra recuado. */
function dobrar(l: string, n: number): string[] {
  if (l.length <= n) return [l];
  const quebra = l.lastIndexOf(' ', n);
  const k = quebra > n / 2 ? quebra : n;
  return [l.slice(0, k).trimEnd(), ...dobrar(`  ${l.slice(k).trimStart()}`, n)];
}

/**
 * As linhas da saída que cabem em `larg` por `alto`: a letra diminui um pouco,
 * a linha comprida continua na de baixo e, se ainda assim faltar lugar, ficam as
 * últimas inteiras e o título diz de quantas.
 */
export function saidaNoEspaco(saida: string, larg: number, alto: number, tam = 28): { linhas: string[]; tam: number; salto: number; titulo: string; larg: number } {
  // a linha em branco também é saída, e a tabulação leva até a próxima coluna
  const ls = saida.trimEnd().split('\n').map((l) => l.replace(/([^\t]*)\t/g, (_, x: string) => x.padEnd(Math.floor(x.length / 8 + 1) * 8)));
  if (ls.length === 1 && !ls[0]) ls.pop();
  let melhor = { linhas: [] as string[], tam, salto: 0, titulo: '', larg: 0 };
  for (const t of [1, 0.9, 0.8, 0.72].map((x) => x * tam)) {
    const letras = Math.max(8, Math.floor(larg / (t * 0.6)));
    const cabem = Math.max(1, Math.floor(alto / (t * 1.43)));
    const linhas: string[] = [];
    let ditas = 0;
    let dobrou = false;
    for (const l of ls.slice().reverse()) {
      const ps = dobrar(l, letras);
      if (linhas.length && linhas.length + ps.length > cabem) break;
      dobrou ||= ps.length > 1;
      // uma linha só, maior que o lugar todo: vai o começo dela
      linhas.unshift(...(ps.length > cabem ? [...ps.slice(0, cabem - 1), `${ps[cabem - 1].slice(0, letras - 1)}…`] : ps));
      ditas++;
    }
    const titulo = ditas < ls.length ? `${ditas === 1 ? 'a última linha' : 'as últimas linhas'} da saída, de ${ls.length.toLocaleString('pt-BR')}` : 'a saída do programa';
    melhor = { linhas, tam: t, salto: t * 1.43, titulo, larg: Math.max(0, ...linhas.map((l) => l.length)) * t * 0.6 };
    if (ditas === ls.length && !dobrou) break;
  }
  return melhor;
}

/** A saída na cena, a partir de `y` para baixo. No fim do programa ela cresce até `noFim` linhas, para cima quando `sobe`. */
function saidaDoPrograma(m: Atores, e: Estado, x: number, y: number, larg: number, como: { anc?: Ator['anc']; linhas?: number; noFim?: number; sobe?: boolean } = {}) {
  const { anc = 'c', linhas = 3, sobe } = como;
  const s = saidaNoEspaco(e.saida, larg, (e.fim ? (como.noFim ?? linhas) : linhas) * 40.1);
  const base = sobe ? y + (linhas - s.linhas.length) * s.salto : y;
  // alinhadas pela esquerda, como no terminal
  const x0 = anc === 'c' ? x - s.larg / 2 : x;
  s.linhas.forEach((t, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: x0, y: base + i * s.salto, texto: t, tam: s.tam, anc: 'e' })));
  if (e.fim && s.linhas.length) m.set('saida', novo({ forma: 'texto', x: x0, y: base - s.salto, texto: s.titulo, tam: 20, mono: false, apagado: 0.45, anc: 'e' }));
}

/** O lugar da bolinha do lado do nome ou da caixa da variável que o acontecimento mudou. */
function nomeEmFoco(e: Estado, m: Atores): { x: number; y: number; z: number } | null {
  const nome = e.foco[0]?.startsWith('var:') ? e.foco[0].slice(4) : null;
  if (!nome) return null;
  const a = [...m].find(([k]) => k === `var:${nome}` || (k.startsWith('indice:') && k.endsWith(`:${nome}`)))?.[1];
  if (!a) return null;
  const [x, y] = cantoLivre(m, a);
  return { x, y, z: a.z - 30 };
}

function arranjoDaMatriz(estreita: boolean, ultimo: Passo, passos: Passo[]): Arranjo {
  const g = gradeDe(ultimo)!;
  const linhas = g.grade!.length;
  const colunas = Math.max(...g.grade!.map((l) => ultimo.montao[String(l)].itens!.length));
  const passo = CASA + VAO_CASA;
  const [lw, lh] = [colunas * passo, linhas * passo];
  const cx = (c: number) => (c - (colunas - 1) / 2) * passo;
  const cy = (l: number) => (l - (linhas - 1) / 2) * passo;
  // ao lado da tabela (numa tela em pé, embaixo) cada coisa tem o lugar dela, sem dividir com outra: a conta, as caixas e a saída
  const quantas = Math.max(0, ...passos.map((p) => soltas({ passo: p }).length));
  // um valor comprido (`verdadeiro`) pede caixas mais largas
  const longo = Math.max(0, ...passos.flatMap((p) => soltas({ passo: p }).map((v) => (v.valor.texto ?? '').length)));
  const porFila = estreita ? (longo > 6 ? 2 : 3) : quantas > 2 ? 2 : 1;
  const [FILA, LARGA] = [estreita ? 136 : 150, estreita ? Math.min(230, (lw + 60) / porFila) : 200];
  const filas = Math.ceil(quantas / porFila);
  const linhasDaSaida = passos.slice(0, -1).some((p) => p.saida.trim()) ? (estreita ? 2 : 3) : 0;
  /** O lugar da conta. No fim ele é da saída, que numa tela em pé empurra as caixas para baixo. */
  const daConta = (e: Estado) => (e.fim && estreita ? 290 : (estreita ? 112 : 124) + aMaisNaFaixa(e, estreita));
  const tudo = (e: Estado) => daConta(e) + filas * FILA + (linhasDaSaida ? linhasDaSaida * 40 + 26 : 0);
  const topoDoLado = (e: Estado) => (estreita ? lh / 2 + 66 : -tudo(e) / 2);
  const ladoX = estreita ? 0 : lw / 2 + 250;
  const caixa = (e: Estado, i: number) => {
    const l = Math.floor(i / porFila);
    const nela = Math.min(porFila, soltas(e).length - l * porFila);
    return { x: ladoX + ((i % porFila) - (nela - 1) / 2) * LARGA, y: topoDoLado(e) + daConta(e) + l * FILA + 96 };
  };
  const apontados = (e: Estado, eixo: number) => (gradeDe(e.passo)?.apontados ?? []).filter((a) => a.eixo === eixo && a.valor >= 0 && a.valor < (eixo ? colunas : linhas));
  const apontado = (e: Estado, eixo: number) => apontados(e, eixo)[0];
  return {
    cenario: 'matriz',
    vies: 0.3,
    trilha: true,
    atores(e) {
      const m: Atores = new Map();
      const d = gradeDe(e.passo);
      const [is, js] = [apontados(e, 0), apontados(e, 1)];
      const nesta = (xs: typeof is, k: number) => xs.some((a) => a.valor === k);
      if (d) {
        const chao = chaoDe(d, e.passo);
        for (let l = 0; l < linhas; l++) {
          const v = e.passo.montao[String(d.grade![l])]?.itens || [];
          for (let c = 0; c < v.length; c++) {
            const usada = d.marcas?.passadas.length ? dentro(d.marcas.passadas, l, c) : e.juntadas.has(`${d.id}:${l}:${c}`);
            const cruz = is.length === 1 && js.length === 1 && is[0].valor === l && js[0].valor === c;
            const fora = foraDe(d.trecho, l, is) || foraDe(d.trechoColunas, c, js);
            const texto = chao ? letraDoMapa(v[c]).trim() : emCasa(v[c], e.passo);
            m.set(`casa:${d.id}:${l}:${c}`, novo({ x: cx(c), y: cy(l), w: CASA, h: CASA, ...(chao?.has(letraDoMapa(v[c])) ? { esp: 0, raso: 1 } : { esp: 34 }), texto: texto === '␣' ? '' : texto, tam: 38, usado: usada && !fora ? 1 : 0, apagado: fora ? 0.72 : texto === '␣' ? 0.6 : 0, uso: cruz && !usada ? 0.12 : 0, z: cruz ? -14 : 0 }));
          }
        }
        for (let l = 0; l < linhas; l++) m.set(`num:0:${l}`, novo({ forma: 'texto', x: -lw / 2 - 34, y: cy(l), texto: String(l), tam: nesta(is, l) ? 30 : 22, apagado: nesta(is, l) ? 0 : 0.62 }));
        for (let c = 0; c < colunas; c++) m.set(`num:1:${c}`, novo({ forma: 'texto', x: cx(c), y: -lh / 2 - 40, texto: String(c), tam: nesta(js, c) ? 30 : 22, apagado: nesta(js, c) ? 0 : 0.62 }));
        // dois nomes na mesma linha ficam lado a lado; na mesma coluna, um em cima do outro
        is.forEach((a, k) => m.set(`indice:0:${a.nome}`, novo({ forma: 'texto', x: -lw / 2 - 62 - is.slice(0, k).reduce((s, b) => s + (b.valor === a.valor ? (b.nome.length + 1) * 19.2 : 0), 0), y: cy(a.valor), anc: 'd', texto: a.nome, tam: 32, peso: 700 })));
        const f = fileiras(js.map((a) => ({ nome: a.nome, x: cx(a.valor) })), 32);
        js.forEach((a, k) => m.set(`indice:1:${a.nome}`, novo({ forma: 'texto', x: cx(a.valor), y: -lh / 2 - 90 - f[k] * 36, texto: a.nome, tam: 32, peso: 700 })));
      }
      if (d?.nomes.length) m.set(`bloco:${d.id}`, novo({ forma: 'texto', x: 0, y: lh / 2 + (estreita ? 34 : 40), texto: cortar(d.nomes.join(' e '), 30), tam: 25, peso: 600, apagado: 0.2 }));
      soltas(e).forEach((v, n) => caixaDeVariavel(m, v.nome, v.valor.texto!, caixa(e, n).x, caixa(e, n).y, LARGA - 22));
      // no fim não há mais conta: a saída cresce para o lugar dela
      if (e.fim) saidaDoPrograma(m, e, ladoX, topoDoLado(e) + (estreita ? 56 : daConta(e) - 6 * 40 + 20), estreita ? lw : 440, { linhas: 6, sobe: !estreita });
      else if (linhasDaSaida) saidaDoPrograma(m, e, ladoX, topoDoLado(e) + daConta(e) + filas * FILA + 44, estreita ? lw : 440, { linhas: linhasDaSaida });
      return m;
    },
    camera(e) {
      if (estreita) return { x: -30, y: tudo(e) / 2 - 22, z: 0, w: lw + 130, h: lh + tudo(e) + 196 };
      return { x: ladoX / 2 - 30, y: -20, z: 0, w: lw + 430, h: Math.max(lh + 170, tudo(e) + 70) };
    },
    ponto(e) {
      // a variável que mudou agora: a bolinha vai para o nome dela
      const quem = nomeEmFoco(e, this.atores(e));
      if (quem) return quem;
      const [i, j] = [apontado(e, 0), apontado(e, 1)];
      if (i && j) return { x: cx(j.valor) + CASA / 2 - 14, y: cy(i.valor) - CASA / 2 + 14, z: -30 };
      if (i) return { x: -lw / 2 - 84, y: cy(i.valor) - 34, z: -30 };
      return { x: -lw / 2 - 34, y: -lh / 2 - 34, z: -30 };
    },
    mesa: (e) => ({ x: ladoX, y: topoDoLado(e) + daConta(e) / 2, z: 0 }),
  };
}

/** De onde as barras começam quando os valores são muito parecidos; nulo quando começam em zero. */
function pisoDasBarras(nums: number[]): number | null {
  const [a, b] = [Math.min(...nums), Math.max(...nums)];
  if (a <= 0 || b === a || b - a > b * 0.35) return null;
  const passo = 10 ** Math.floor(Math.log10((b - a) * 0.7));
  const piso = Math.floor((a - (b - a) * 0.35) / passo) * passo;
  return piso > 0 ? Number(piso.toPrecision(6)) : null;
}

function arranjoDasColunas(estreita: boolean, passos: Passo[]): Arranjo {
  const g = gradeDe(passos[passos.length - 1])!;
  const n = Math.max(...passos.map((p) => p.montao[String(g.id)]?.itens?.length || 0));
  const nums = passos.flatMap((p) => (p.montao[String(g.id)]?.itens || []).map((v) => Number(v.texto)));
  const maior = Math.max(...nums, Math.min(...nums) < 0 ? 0 : -Infinity);
  // valores quase iguais dariam barras quase iguais: elas começam num número redondo perto do menor, e a cena diz qual
  const comRetangulos = passos.some((p) => gradeDe(p)?.barras?.length);
  // um retângulo medido vai do chão até a altura dele: o chão tem de valer zero
  const piso = comRetangulos ? null : pisoDasBarras(nums);
  const menor = piso ?? Math.min(0, ...nums);
  const [larg, passo] = estreita ? [104, 124] : [120, 146];
  const alto = estreita ? 380 : 310;
  // erguida para a comparação, a barra chega mais perto: os algarismos da vizinha têm de caber longe da beira
  const LETRA_DA_BARRA = Math.min(44, (larg - 34) / (Math.max(1, ...nums.map((x) => String(x).length)) * 0.6));
  const altura = (t: string) => 74 + ((Number(t) - menor) / (maior - menor || 1)) * (alto - 74);
  // a posição -1 não é do vetor: ela tem uma vaga só dela, fora do chão das barras
  const temMenosUm = passos.some((p) => gradeDe(p)?.apontados?.some((a) => a.valor === -1));
  const VAGA = estreita ? 56 : 70;
  const cx = (k: number) => (k < 0 ? -(n * passo) / 2 - 48 - VAGA / 2 : (k - (n - 1) / 2) * passo);
  const doMenosUm = temMenosUm ? VAGA + (estreita ? 20 : 80) : 0;
  const teto = -alto - 172;
  // os índices que param na mesma coluna ficam um embaixo do outro
  const naTela = (p: Passo) => (gradeDe(p)?.apontados ?? []).filter((a) => a.valor >= -1 && a.valor <= n);
  const naFila = (js: { nome: string; valor: number }[]) => fileiras(js.map((a) => ({ nome: a.nome, x: cx(a.valor) })), 32);
  const juntos = Math.max(1, ...passos.map((p) => 1 + Math.max(0, ...naFila(naTela(p)))));
  const base = (juntos - 1) * 36;
  // embaixo dos índices, a bolinha, o nome do vetor e a última linha escrita
  const legenda = 82 + base + 62;
  const nome = passos.map((p) => gradeDe(p)?.nomes[0]).find(Boolean) ?? '';
  /** A letra das variáveis simples. */
  const LETRA = estreita ? 34 : 38;
  // o lugar das variáveis, do lado esquerdo
  /** A caixa de cada variável, com o nome do lado esquerdo. */
  const NOME = 26;
  const larguraDaCaixa = (v: Variavel) => Math.max(66, (v.valor.texto ?? '').length * LETRA * 0.6 + 34);
  const doNome = (v: Variavel) => v.nome.length * NOME * 0.6 + 14;
  const larg0 = estreita ? 0 : Math.max(0, ...passos.flatMap((p) => soltas({ passo: p }).map((v) => larguraDaCaixa(v) + doNome(v))));
  const lado = (larg0 ? larg0 + 70 : 60) + doMenosUm;
  const meio = estreita ? -doMenosUm / 2 : (60 - lado) / 2;
  /** Do chão até embaixo da última linha escrita. */
  const EMBAIXO = 245;
  const larga = n * passo + (estreita ? 64 + doMenosUm : lado + 90 + n * passo * 0.08);
  return {
    cenario: 'colunas',
    vies: -0.34,
    trilha: true,
    atores(e) {
      const m: Atores = new Map();
      const d = gradeDe(e.passo);
      m.set('chao', novo({ forma: 'chao', x: 0, y: 0, w: n * passo + 60, h: 0, camada: -1 }));
      if (d) {
        const v = e.passo.montao[String(d.id)]?.itens || [];
        const pecas = e.pecas[d.id] || v.map((_, i) => i);
        const t = e.troca;
        v.forEach((_, k) => {
          // na troca, a coluna tirada espera erguida, e a outra já passou para o lugar dela
          let onde = k;
          let texto = v[k].texto!;
          let fora = false;
          if (t && k === t.p) {
            fora = true;
            if (t.fase === 2) onde = t.q;
            texto = t.fase === 2 ? variaveisDe(e.passo).find((x) => x.nome === t.nome)?.valor.texto || texto : texto;
          } else if (t && t.fase === 2 && k === t.q) onde = t.p;
          const h = altura(texto);
          const ergue = fora ? altura(v[t!.fase === 1 ? t!.q : t!.p].texto!) + 26 : 0;
          const longe = !fora && foraDe(d.trecho, onde, d.apontados);
          m.set(`peca:${d.id}:${pecas[k]}`, novo({ x: cx(onde), y: -h / 2 - ergue, z: fora ? -50 : 0, w: larg, h, esp: 60, r: 5, texto, tam: LETRA_DA_BARRA, alto: 1, uso: fora ? 1 : 0, apagado: longe ? 0.72 : 0, usado: !fora && !longe && dentro(d.marcas?.passadas, 0, onde) ? 1 : 0, camada: fora ? 2 : 0 }));
          if (fora) m.set('guardado', novo({ forma: 'texto', x: cx(onde), y: -h - ergue - 30, z: -50, texto: t!.nome, tam: 26, peso: 600, camada: 3 }));
        });
        for (const r of d.barras ?? []) {
          const h = altura(String(r.altura));
          const [a, b] = [cx(r.de), cx(r.ate)];
          m.set(`retangulo:${d.id}:${r.area ? 'maior' : 'agora'}`, novo({ x: (a + b) / 2, y: -h / 2, w: b - a + (r.entre ? 0 : larg + 10), h: h + 10, r: 7, oco: 1, camada: 2, uso: r.area ? 0 : 1 }));
          if (r.area) m.set(`area:${d.id}`, novo({ forma: 'texto', x: (a + b) / 2, y: -alto - 34, texto: r.area, tam: 30, peso: 600, camada: 3 }));
        }
        if (t) {
          const h = altura(v[t.fase === 1 ? t.p : t.q].texto!);
          m.set('vaga', novo({ x: cx(t.fase === 1 ? t.p : t.q), y: -h / 2, w: larg, h, r: 5, oco: 1, apagado: 0.4, camada: -0.5 }));
        }
        const j = (d.apontados ?? []).filter((a) => a.valor >= -1 && a.valor <= v.length);
        [-1, ...v.keys(), v.length].filter((k) => v[k] || j.some((a) => a.valor === k)).forEach((k) => m.set(`num:0:${k}`, novo({ forma: 'texto', x: cx(k), y: 36, texto: String(k), tam: j.some((a) => a.valor === k) ? 30 : 23, apagado: j.some((a) => a.valor === k) ? 0 : 0.62 })));
        if (j.some((a) => a.valor === -1)) m.set('vaga:antes', novo({ x: cx(-1), y: -46, w: VAGA, h: VAGA * 0.8, r: 5, oco: 1, apagado: 0.4, camada: -0.5 }));
        const f = naFila(j);
        j.forEach((a, i) => m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: cx(a.valor), y: 82 + f[i] * 36, texto: a.nome, tam: 32, peso: 700, apagado: a.longe ? 0.55 : 0 })));
      }
      // as variáveis simples: o valor procurado, a volta do laço de fora
      const simples = soltas(e);
      const esperam = new Set(variaveisEmEspera(e.passo));
      const largas = simples.map((v) => doNome(v) + larguraDaCaixa(v));
      const k0 = estreita ? Math.min(1, (Math.max(n * passo, 420) - 26 * simples.length) / Math.max(1, largas.reduce((a, b) => a + b, 0))) : 1;
      // a coluna erguida na troca sobe até perto delas, com o nome de quem a segura em cima
      const xs = e.passo.montao[String(g.id)]?.itens;
      const emCima = e.troca && xs ? Math.min(teto - 34, -altura(xs[e.troca.p].texto!) - altura(xs[e.troca.q].texto!) - 130) : teto - 34;
      const larga1 = Math.max(0, ...simples.map(larguraDaCaixa));
      simples.forEach((v, k) => {
        const w = larguraDaCaixa(v) * k0;
        // no computador, uma embaixo da outra, com os nomes alinhados na caixa; no telefone, lado a lado em cima
        const [x, y] = estreita
          ? [-Math.max(n * passo, 420) / 2 + 10 + largas.slice(0, k).reduce((s, l) => s + l * k0 + 26, 0) + doNome(v) * k0 + w / 2, e.fim ? -alto - 40 : emCima + (e.troca ? -6 : 24)]
          : [-(n * passo) / 2 - 40 - doMenosUm - larga1 / 2, -34 - (simples.length - 1 - k) * 78];
        m.set(`var:${v.nome}`, novo({ x, y, w: estreita ? w : larga1, h: 62 * (estreita ? Math.max(0.8, k0) : 1), esp: 20, texto: v.valor.texto ?? '', tam: LETRA * k0 * 0.94, apagado: esperam.has(v) ? 0.55 : 0 }));
        m.set(`nome:${v.nome}`, novo({ forma: 'texto', x: x - (estreita ? w : larga1) / 2 - 10, y, anc: 'd', texto: v.nome, tam: NOME * k0, apagado: esperam.has(v) ? 0.6 : 0.3 }));
      });
      if (d) m.set(`bloco:${d.id}`, novo({ forma: 'texto', x: 0, y: legenda, texto: (d.nomes[0] ?? nome) + (piso === null ? '' : `, com as barras a partir de ${piso}`), mono: piso === null, tam: 27, peso: 600, apagado: 0.2 }));
      // no fim, o lugar da conta fica livre para as últimas linhas da saída
      if (e.fim) saidaDoPrograma(m, e, 0, -alto - 158 - (estreita && simples.length ? 20 : 0), Math.max(420, n * passo + 40), { noFim: 8, sobe: true });
      else if (e.saida.trim()) {
        // com o nome dela, para não parecer o valor do vetor
        m.set('saida', novo({ forma: 'texto', x: 0, y: legenda + 40, texto: 'última linha escrita', tam: 20, mono: false, apagado: 0.5 }));
        saidaDoPrograma(m, e, 0, legenda + 72, n * passo + 40, { linhas: 1 });
      }
      return m;
    },
    camera(e) {
      const j = gradeDe(e.passo)?.apontados?.[0]?.valor;
      const k = j === undefined ? 0 : cx(Math.min(n - 1, j)) + passo / 2;
      // na troca, a câmera abre para caber uma coluna por cima da outra
      const t = e.troca;
      const v = e.passo.montao[String(g.id)]?.itens;
      if (t && v) {
        const par = t.fase === 1 ? [v[t.p], v[t.q]].map((x) => altura(x.texto!)) : [altura(v[t.p].texto!), altura(variaveisDe(e.passo).find((x) => x.nome === t.nome)?.valor.texto ?? '0')];
        const cima = Math.max(-teto + (estreita ? 72 : -40), par[0] + par[1] + 100);
        return { x: estreita ? meio : k * 0.04 + meio, y: (EMBAIXO + base - cima) / 2, z: 0, w: larga, h: cima + EMBAIXO + base };
      }
      const cima = -teto + (estreita ? 85 : 20) + aMaisNaFaixa(e, estreita);
      return { x: estreita ? meio : k * 0.04 + meio, y: (EMBAIXO + base - cima) / 2, z: 0, w: larga, h: cima + EMBAIXO + base };
    },
    ponto(e) {
      const quem = nomeEmFoco(e, this.atores(e));
      if (quem) return quem;
      const js = gradeDe(e.passo)?.apontados?.filter((x) => x.valor >= 0 && x.valor < n) ?? [];
      if (!js.length) return { x: -(n * passo) / 2, y: 82, z: 0 };
      // embaixo do último nome da coluna, sem tapar nenhum
      const f = naFila(js);
      const x = cx(js[0].valor);
      const fundo = Math.max(...js.map((a, i) => (Math.abs(cx(a.valor) - x) < (a.nome.length * 32 * 0.6) / 2 + 16 ? f[i] : 0)));
      return { x, y: 82 + fundo * 36 + 32, z: 0 };
    },
    mesa(e, ev) {
      const cs = [ev.conta?.esq.de, ev.conta?.dir.de].filter((o): o is { casa: [number, number, number] } => !!o && 'casa' in o).map((o) => o.casa[2]);
      const v = gradeDe(e.passo) ? e.passo.montao[String(g.id)]?.itens || [] : [];
      const x = cs.length ? cs.reduce((s, c) => s + cx(c), 0) / cs.length : 0;
      // em cima das colunas que a faixa cobriria
      const h = Math.max(0, ...v.map((c, k) => (Math.abs(cx(k) - x) < 330 ? altura(c.texto || '0') : 0)));
      return { x, y: -h - 112, z: -90 };
    },
  };
}

interface LugaresDaArvore {
  m: Map<number, { x: number; y: number }>;
  w: number;
  h: number;
  px: number;
  py: number;
}
/**
 * O lugar de cada objeto de uma árvore, um andar por geração. No computador,
 * em ordem da esquerda para a direita; numa tela estreita, as folhas lado a
 * lado e cada pai no meio dos filhos, que ocupa metade da largura.
 */
function lugaresDaArvore(p: Passo, raiz: number, estreita: boolean): LugaresDaArvore {
  const m = new Map<number, { x: number; y: number }>();
  let n = 0;
  let fundo = 0;
  /** Até onde cada geração já foi, da esquerda para a direita. */
  const borda: number[] = [];
  const empurrar = (id: number, quanto: number) => {
    const o = m.get(id)!;
    o.x += quanto;
    borda[o.y] = o.x;
    for (const f of filhosDe(p, id)) if (f !== null && (m.get(f)?.y ?? 0) > o.y) empurrar(f, quanto);
  };
  const visitar = (id: number, nivel: number): number => {
    m.set(id, { x: 0, y: nivel });
    fundo = Math.max(fundo, nivel);
    const [e, d] = filhosDe(p, id).map((f) => (f !== null && m.has(f) ? null : f));
    let x: number;
    if (estreita) {
      const [a, b] = [e != null ? visitar(e, nivel + 1) : null, d != null ? visitar(d, nivel + 1) : null];
      // um filho só fica do lado dele
      if (a !== null && b !== null) x = (a + b) / 2;
      else if (a !== null) n = Math.max(n, (x = a + 0.5) + 0.5);
      else if (b !== null) x = b - 0.5;
      else x = n++;
    } else {
      if (e != null) visitar(e, nivel + 1);
      x = n++;
      if (d != null) visitar(d, nivel + 1);
    }
    m.get(id)!.x = x!;
    // dois nós da mesma geração não se encostam: o de agora vai para o lado com tudo o que tem embaixo
    const falta = estreita && borda[nivel] !== undefined ? borda[nivel] + 0.95 - x : 0;
    borda[nivel] = x;
    if (falta > 0) {
      empurrar(id, falta);
      n += falta;
      x += falta;
    }
    return x;
  };
  visitar(raiz, 0);
  const [px, py] = estreita ? [104, 138] : [118, 158];
  const xs = [...m.values()].map((v) => v.x);
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  for (const v of m.values()) {
    v.x = (v.x - (x0 + x1) / 2) * px;
    v.y = (v.y - fundo / 2) * py;
  }
  return { m, w: (x1 - x0 + 1) * px, h: (fundo + 1) * py, px, py };
}

/** Quem liga a quem, com os lados. */
const ligacoesDe = (p: Passo) => {
  const m = new Map<string, number>();
  for (const id of Object.keys(p.montao)) filhosDe(p, Number(id)).forEach((f, i) => f !== null && m.set(`${id}:${i}`, f));
  return m;
};
/** A árvore só ganha nós: cada um já pode ficar no lugar em que vai terminar. */
function soCresce(passos: Passo[]): boolean {
  const fim = ligacoesDe(passos[passos.length - 1]);
  let antes: string | null = null;
  for (const p of passos) {
    const l = ligacoesDe(p);
    const chave = JSON.stringify([...l]);
    if (chave === antes) continue;
    antes = chave;
    for (const [k, f] of l) if (fim.get(k) !== f) return false;
  }
  return true;
}

/** O objeto da árvore de onde se chega a mais nós. */
export function raizDe(passos: Passo[], minimo = 2): number | null {
  let melhor: { id: number; n: number } | null = null;
  const p = passos[passos.length - 1];
  for (const id of Object.keys(p.montao).map(Number)) {
    if (filhosDe(p, id).length !== 2) continue;
    const n = alcance(p, id).size;
    if (!melhor || n > melhor.n) melhor = { id, n };
  }
  return melhor && melhor.n >= minimo ? melhor.id : null;
}

function arranjoDaArvore(estreita: boolean, passos: Passo[], raiz: number): Arranjo {
  // um nó que já nasceu pode ficar um tempo sem nenhuma variável que o segure
  const ordem = ordemDe(passos);
  const nascimentos = new Map<number, number>();
  passos.forEach((p, i) => {
    for (const id of Object.keys(p.montao).map(Number)) if (!nascimentos.has(id)) nascimentos.set(id, i);
  });
  const jaNasceu = (e: Estado, id: number) => (nascimentos.get(id) ?? Infinity) <= (ordem.get(e.passo) ?? Infinity);
  const ultimo = passos[passos.length - 1];
  const fixa = soCresce(passos) ? lugaresDaArvore(ultimo, raiz, estreita) : null;
  const porPasso = new WeakMap<Passo, LugaresDaArvore>();
  /** Os lugares no passo: numa árvore que gira ou perde nós, cada um anda até o lugar novo. */
  const em = (e: Estado): LugaresDaArvore => {
    if (fixa) return fixa;
    let g = porPasso.get(e.passo);
    if (!g) {
      const r = raizDe([e.passo], 1) ?? raiz;
      porPasso.set(e.passo, (g = lugaresDaArvore(e.passo.montao[String(r)] ? e.passo : ultimo, r, estreita)));
    }
    return g;
  };
  const R = estreita ? 42 : 44;
  /** A variável que anda pela árvore, e onde ela está (no vazio, embaixo do último nó). */
  const andando = (e: Estado) => {
    const onde = em(e).m;
    const q = e.passo.quadros[e.passo.quadros.length - 1];
    if (!q || q.funcao === 'construtor' || e.passo.quadros.length < 2) return null;
    const v = q.variaveis.slice().reverse().find((x) => (ehRef(x.valor) && onde.has(x.valor.ref)) || (x.valor.tipo === 'nulo' && x.nome !== 'isto'));
    return v && q.variaveis.filter((x) => ehRef(x.valor) || x.valor.tipo === 'nulo').length > 1 ? v : null;
  };
  const visitados = (e: Estado) => e.caminho.filter((id) => em(e).m.has(id));
  const vazio = (e: Estado) => {
    const { m: onde, px, py } = em(e);
    const u = visitados(e).map((id) => ({ id, ...onde.get(id)! })).sort((a, b) => b.y - a.y)[0];
    if (!u) return null;
    const lado = filhosDe(e.passo, u.id)[0] === null ? -1 : 1;
    return { x: u.x + lado * px * 0.62, y: u.y + py * 0.86 };
  };
  const lugarDe = (e: Estado) => {
    const v = andando(e);
    if (!v) return null;
    return ehRef(v.valor) ? em(e).m.get(v.valor.ref)! : vazio(e);
  };
  /** O nó em que a chamada de agora está. Quando ela recebeu nulo, vale o de quem a chamou. */
  const daChamada = (e: Estado): number | null => {
    const qs = e.passo.quadros;
    if (qs.length < 2 || qs[qs.length - 1].funcao === 'construtor') return null;
    const onde = em(e).m;
    for (let i = qs.length - 1; i > 0; i--) {
      const nos = qs[i].variaveis.filter((x) => ehRef(x.valor) && onde.has(x.valor.ref));
      const v = nos.find((x) => x.nome === 'isto') ?? nos[0];
      if (v) return v.valor.ref!;
    }
    return null;
  };
  /** A caixa de uma variável do lado do nó: a mesma para todas, larga o bastante para o maior valor do programa. */
  const CAIXA = Math.max(78, Math.max(0, ...passos.flatMap((p) => (p.quadros.length > 1 ? soltas({ passo: p }).map((x) => (x.valor.texto ?? '').length) : []))) * 34 * 0.6 + 24);
  /** O lado de um lugar da árvore em que `n` caixas não cobrem nenhum nó. À esquerda pode já ter um nome, de largura `nome`. */
  const ladoLivre = (e: Estado, o: { x: number; y: number }, n: number, nome = 0): 1 | -1 | 0 => {
    const outros = [...em(e).m.values()].filter((q) => q !== o && Math.abs(q.y - o.y) < R + 40);
    for (const s of [1, -1] as const) {
      const larg = R + 20 + n * (CAIXA + 12) + (s < 0 ? nome : 0);
      // no telefone a árvore já ocupa a largura toda: do lado de um nó da beira elas sairiam da tela
      if (estreita && Math.abs(o.x + s * larg) > em(e).w / 2 + 40) continue;
      if (!outros.some((q) => (q.x - o.x) * s > 0 && (q.x - o.x) * s < larg + R)) return s;
    }
    return 0;
  };
  /** O nome de quem está no nó cabe à esquerda dele, sem cobrir o vizinho? */
  const nomeCabe = (e: Estado, l: { x: number; y: number }, nome: string) => ![...em(e).m.values()].some((q) => q !== l && Math.abs(q.y - l.y) < R && q.x < l.x && l.x - q.x < R * 2 + 20 + nome.length * 15.6);
  return {
    cenario: 'arvore',
    vies: 0.3,
    trilha: true,
    atores(e) {
      const { m: onde, h } = em(e);
      const m: Atores = new Map();
      const p = e.passo;
      const v = andando(e);
      const alcanca = v ? alcance(p, ehRef(v.valor) ? v.valor.ref : undefined) : null;
      const vistos = new Set(visitados(e));
      const q = p.quadros[p.quadros.length - 1];
      const fazendo = q?.funcao === 'construtor' ? q.variaveis.find((x) => x.nome === 'isto')?.valor.ref : undefined;
      const nascidos = [...onde.keys()].filter((id) => id !== fazendo && (fixa ? true : !!p.montao[String(id)]) && (p.montao[String(id)] || jaNasceu(e, id)));
      const daqui = daChamada(e);
      for (const id of nascidos) {
        const o = onde.get(id)!;
        const fora = !!alcanca && !alcanca.has(id) && !vistos.has(id);
        for (const f of filhosDe(p.montao[String(id)] ? p : ultimo, id)) {
          if (f === null || !onde.has(f)) continue;
          const d = onde.get(f)!;
          const caminho = vistos.has(id) && (vistos.has(f) || (v && ehRef(v.valor) && v.valor.ref === f));
          m.set(`liga:${id}:${f}`, novo({ forma: 'aresta', x: o.x, y: o.y, x2: d.x, y2: d.y, w: 4, verde: caminho ? 1 : 0, apagado: caminho ? 0 : alcanca && !(alcanca.has(id) && alcanca.has(f)) ? 0.86 : 0.3, camada: -1 }));
        }
        m.set(`no:${id}`, novo({ forma: 'disco', x: o.x, y: o.y, z: fora ? 60 : 0, w: R * 2, h: R * 2, esp: 34, texto: p.montao[String(id)] ? valorDoObjeto(p, id) : valorDoObjeto(ultimo, id), tam: 34, usado: vistos.has(id) ? 1 : 0, uso: !v && daqui === id ? 0.16 : 0, apagado: fora ? 0.8 : 0 }));
      }
      const l = lugarDe(e);
      if (v && l) {
        if (!ehRef(v.valor)) m.set('vazio', novo({ forma: 'disco', x: l.x, y: l.y, w: R * 1.6, h: R * 1.6, oco: 1, texto: 'nulo', tam: 20, apagado: 0.3 }));
        m.set(`indice:${v.nome}`, novo({ forma: 'texto', ...(nomeCabe(e, l, v.nome) ? { x: l.x - R - 14, y: l.y, anc: 'd' as const } : { x: l.x, y: l.y + R + 26 }), texto: v.nome, tam: 26, peso: 700, camada: 2 }));
      }
      const principal = p.quadros.length < 2;
      const alvo = e.fim || (!principal && p.quadros[p.quadros.length - 1].funcao === 'construtor') ? [] : soltas(e).slice(0, 5);
      const dono = l ?? onde.get(daqui ?? raiz);
      const nome = v && l && nomeCabe(e, l, v.nome) ? v.nome.length * 15.6 + 14 : 0;
      const lado = principal ? 0 : dono ? ladoLivre(e, dono, alvo.length, nome) : 1;
      // sem lado livre, elas vão para baixo da árvore: do lado de outro nó pareceriam ser dele
      const a = !lado ? { x: -R - 19 - CAIXA / 2 - ((alvo.length - 1) * (CAIXA + 12)) / 2, y: h / 2 + (v && l && !nome ? 66 : 34) } : dono ? { x: dono.x - (lado < 0 ? nome : 0), y: dono.y } : { x: 0, y: 0 };
      alvo.forEach((x, k) => {
        const [ax, ay] = [a.x + (lado < 0 ? -(R + 19 + CAIXA / 2 + (alvo.length - 1 - k) * (CAIXA + 12)) : R + 19 + CAIXA / 2 + k * (CAIXA + 12)), a.y];
        m.set(`var:${x.nome}`, novo({ x: ax, y: ay, z: -40, w: CAIXA, h: 62, esp: 18, texto: x.valor.texto!, tam: 34, camada: 2 }));
        m.set(`nome:${x.nome}`, novo({ forma: 'texto', x: ax, y: ay + 52, z: -40, texto: x.nome, tam: 21, apagado: 0.35, camada: 2 }));
      });
      // antes do primeiro nó, a árvore é só uma variável que ainda não aponta para nada
      if (!nascidos.length && !v) variaveisDe(p).filter((x) => x.valor.tipo === 'nulo').slice(0, 3).forEach((x, k, xs) => caixaDeVariavel(m, x.nome, 'nulo', (k - (xs.length - 1) / 2) * 190, 0, Infinity, { oco: 1, esp: 0, apagado: 0.3 }));
      const n = e.saida.trimEnd().split('\n').filter(Boolean).length;
      if (n && p.quadros.length < 2) saidaDoPrograma(m, e, 0, h / 2 + (e.fim ? 64 : alvo.length ? 134 : 34), Math.max(em(e).w, 420), { noFim: 7 });
      return m;
    },
    camera(e) {
      const { m: onde, w, h } = em(e);
      const l = lugarDe(e);
      const mostra = e.saida && e.passo.quadros.length < 2;
      // em cima da raiz fica o lugar da conta, para uma função que só passa pelos nós
      const toda = { x: 0, y: mostra ? 1 : -41, z: 0, w: w + 70, h: h + (mostra ? 350 : 260) };
      if (!l) return toda;
      // o que a busca ainda pode olhar: a câmera fecha junto com ela
      const v = andando(e)!;
      const restam = [l, ...[...alcance(e.passo, ehRef(v.valor) ? v.valor.ref : undefined)].map((id) => onde.get(id)!).filter(Boolean)];
      const xs = restam.map((o) => o.x);
      const ys = restam.map((o) => o.y);
      const veio = visitados(e).map((id) => onde.get(id)!).filter((o) => o.y < l.y - 10).sort((a, b) => b.y - a.y)[0];
      const folha = restam.length < 3;
      const [x0, x1] = [Math.min(...xs, l.x - 90, veio?.x ?? 0) - 70, Math.max(...xs, l.x + (estreita ? 110 : folha ? 260 : 510), veio?.x ?? 0) + 50];
      const [y0, y1] = [Math.min(...ys, veio?.y ?? 0) - (folha ? 70 : estreita ? 320 : 110), Math.max(...ys) + (folha ? 210 : 80)];
      const lw = Math.max(x1 - x0, estreita ? 430 : 560);
      const lh = Math.max(y1 - y0, 430);
      return { x: (x0 + x1) / 2, y: (y0 + y1) / 2, z: 0, w: lw, h: lh };
    },
    ponto(e) {
      const { m: onde } = em(e);
      const l = lugarDe(e);
      if (l) return { x: l.x, y: l.y - R - 16, z: -20 };
      const daqui = daChamada(e);
      if (daqui !== null) return { x: onde.get(daqui)!.x, y: onde.get(daqui)!.y - R - 16, z: -20 };
      const k = ordem.get(e.passo) ?? Infinity;
      const feitos = [...nascimentos].filter(([id, i]) => onde.has(id) && i < k).sort((a, b) => b[1] - a[1]);
      const o = onde.get(feitos[0]?.[0] ?? raiz) ?? { x: 0, y: 0 };
      return { x: o.x, y: o.y - R - 16, z: -20 };
    },
    mesa(e) {
      const l = lugarDe(e);
      const v = andando(e);
      if (!l) return { x: 0, y: -em(e).h / 2 - 62, z: 0 };
      // embaixo de uma folha não tem nada: a conta cabe ali
      if (!v || !ehRef(v.valor) || alcance(e.passo, v.valor.ref).size < 2) return { x: l.x + 60, y: l.y + 136, z: -60 };
      return estreita ? { x: l.x + 20, y: l.y - 210, z: -60 } : { x: l.x + 338, y: l.y - 6, z: -60 };
    },
  };
}

/** Quantos andares que esperam cabem com letra legível. */
const ANDARES = 6;

/** De cada função, as variáveis que ela cria e os parâmetros que ela muda: o título da chamada só diz o que ela recebeu. */
function guardadasPorFuncao(passos: Passo[]): Map<string, Set<string>> {
  const saida = new Map<string, Set<string>>();
  const recebeu: Map<string, string | undefined>[] = [];
  let antes = 0;
  for (const p of passos) {
    const n = p.quadros.length;
    for (let d = antes; d < n; d++) recebeu[d] = new Map(d ? recebidas(p.quadros[d]).map((v) => [v.nome, v.valor.texto]) : []);
    antes = n;
    const q = p.quadros[n - 1];
    if (!q) continue;
    let quais = saida.get(q.funcao);
    if (!quais) saida.set(q.funcao, (quais = new Set()));
    for (const v of n > 1 ? q.variaveis : variaveisDe(p)) if (!recebeu[n - 1].has(v.nome) || recebeu[n - 1].get(v.nome) !== v.valor.texto) quais.add(v.nome);
  }
  return saida;
}

const cortarNoFim = (t: string, n: number) => (t.length > n ? `${t.slice(0, n - 1)}…` : t);

function arranjoDosAndares(estreita: boolean, passos: Passo[]): Arranjo {
  // as variáveis de fora que as chamadas mudam, como um contador
  const contam = new Set<string>();
  passos.forEach((p, i) => {
    const antes = passos[i - 1];
    if (!antes || antes.quadros.length < 2) return;
    for (const g of p.globais) if (!ehRef(g.valor) && antes.globais.some((a) => a.nome === g.nome && a.valor.texto !== g.valor.texto)) contam.add(g.nome);
  });
  const guardadas = guardadasPorFuncao(passos);
  /** O que a chamada `d` guarda além do que recebeu: `result = 9`, `bits = 2`. */
  const guardaEm = (e: Estado, d: number) => {
    const q = e.passo.quadros[d];
    if (!q || (d && q.funcao !== e.andares[d].funcao.replace(/^.*\./, ''))) return [];
    const quais = guardadas.get(q.funcao);
    // o parâmetro que ainda vale o que a chamada recebeu já está no título
    const args = d ? /\((.*)\)$/.exec(e.andares[d].titulo)?.[1].split(', ') ?? [] : [];
    const noTitulo = new Set(d ? recebidas(q).filter((v, i) => v.valor.texto === args[i]).map((v) => v.nome) : []);
    const vs = d ? q.variaveis.filter((v) => !noTitulo.has(v.nome)) : [...e.passo.globais.filter((g) => !contam.has(g.nome)), ...q.variaveis];
    return vs.flatMap((v) => (quais?.has(v.nome) && !ehRef(v.valor) ? [{ nome: v.nome, valor: cortarNoFim(v.valor.texto ?? 'nulo', 16) }] : []));
  };
  const [w, h] = [estreita ? 520 : 660, [...guardadas.values()].some((x) => x.size) ? 214 : 190];
  // o contador de fora fica do lado esquerdo no computador
  const aEsquerda = estreita || !contam.size ? 0 : Math.max(0, Math.max(...[...contam].map((n) => n.length + 9)) * 18 - 20);
  // a recursão que se divide mostra do lado o desenho de todas as chamadas; numa tela em pé ele só tem lugar no fim
  const recursao = arvoreDeChamadas(passos);
  const [mw, mh] = estreita ? [w, 420] : [780, 480];
  const k0 = recursao ? Math.min(1.1, mw / recursao.w, mh / recursao.h) : 0;
  const vale = recursao?.inteira && k0 >= (estreita ? 0.6 : 0.58) ? recursao : undefined;
  const chamadasDe = (e: Estado) => (vale && (!estreita || e.fim) ? blocoDasChamadas(vale, e) : null);
  const aoLado = vale && !estreita ? vale.w * k0 + 70 : 0;
  // o andar que espera fica baixo: a chamada de um lado, a conta do outro
  const [hb, passoY, dz] = [104, 122, estreita ? 150 : 170];
  const solo = (d: number, n: number) => ({ y: d === n - 1 ? d * passoY + (d ? h / 2 - hb / 2 + 18 : 0) : d * passoY, z: -d * dz });
  return {
    cenario: 'andares',
    vies: 0,
    atores(e) {
      const m: Atores = new Map();
      const n = e.andares.length;
      // os de muito longe não aparecem: numa recursão sem fim seriam milhares
      e.andares.slice(-ANDARES - 3).forEach((a, k, perto) => {
        const d = n - perto.length + k;
        const { y, z } = solo(d, n);
        const em = d === n - 1;
        const longe = n - 1 - d > ANDARES;
        const base = { alfa: longe ? 0 : 1 };
        m.set(`andar:${d}`, novo({ x: 0, y, z, w, h: em ? h : hb, esp: 70, r: 6, apagado: em ? 0 : 0.25, camada: d, ...base }));
        m.set(`titulo:${d}`, novo({ forma: 'texto', x: -w / 2 + 26, y: em ? y - h / 2 + 34 : y, z: z - 1, anc: 'e', texto: a.titulo, tam: Math.min(em ? 25 : 27, (w * (em ? 0.9 : 0.42)) / (a.titulo.length * 0.6)), apagado: em ? 0.25 : 0.35, camada: d + 0.1, ...base }));
        const cabe = em ? w - 60 : w * 0.44;
        // lá no fundo, o cartão da frente cobre a parte de baixo
        const suas = n - 1 - d <= 3 ? guardaEm(e, d) : [];
        // o que o cartão escreve quando não faz conta são as mesmas variáveis: elas já estão embaixo
        const texto = suas.length && !a.texto.includes('\u25a2') && /^[\p{L}_][\p{L}\d_]* = [^ ]+( {2}[\p{L}_][\p{L}\d_]* = [^ ]+)*$/u.test(a.texto) ? '' : a.texto;
        if (suas.length) {
          const letras = (xs: typeof suas) => xs.reduce((n, v) => n + v.nome.length + v.valor.length + 3, 0) + 3 * (xs.length - 1);
          const [maior, menor] = em ? [28, 20] : [22, 18];
          // as mais novas ficam quando não cabem todas
          while (suas.length > 1 && letras(suas) * menor * 0.6 > w - 60) suas.shift();
          const tam = Math.min(maior, (w - 60) / (letras(suas) * 0.6));
          let x = em ? (-letras(suas) * tam * 0.6) / 2 : -w / 2 + 26;
          const vy = em ? y + h / 2 - 30 : y + 24;
          for (const v of suas) {
            m.set(em ? `nome:${v.nome}` : `nome:${d}:${v.nome}`, novo({ forma: 'texto', x, y: vy, z: z - 1, anc: 'e', texto: `${v.nome} =`, tam, apagado: em ? 0.35 : 0.5, camada: d + 0.2, ...base }));
            x += (v.nome.length + 3) * tam * 0.6;
            m.set(em ? `var:${v.nome}` : `var:${d}:${v.nome}`, novo({ forma: 'texto', x, y: vy, z: z - 1, anc: 'e', texto: v.valor, tam, peso: 600, apagado: em ? 0 : 0.25, camada: d + 0.2, ...base }));
            x += (v.valor.length + 3) * tam * 0.6;
          }
          if (!em) m.set(`titulo:${d}`, { ...m.get(`titulo:${d}`)!, y: y - 20 });
        }
        m.set(`texto:${d}`, novo({ forma: 'texto', x: em ? 0 : w * 0.25, y: em ? y + (suas.length ? 4 : 16) : suas.length ? y - 20 : y, z: z - 1, texto, tam: Math.min(em ? 58 : 44, cabe / (Math.max(1, texto.length + (texto.includes('\u25a2') ? 1.4 : 0)) * 0.6)), peso: 600, apagado: em ? 0 : 0.15, camada: d + 0.2, ...base }));
      });
      if (n - 1 > ANDARES) {
        const { y, z } = solo(n - 1 - ANDARES, n);
        m.set('maisAndares', novo({ forma: 'texto', x: 0, y: y - hb / 2 - 38, z, texto: `mais ${n - 1 - ANDARES} ${n - 1 - ANDARES === 1 ? 'chamada aberta' : 'chamadas abertas'}`, mono: false, tam: 44, apagado: 0.4 }));
      }
      const { y, z } = solo(n - 1, n);
      const fora = e.passo.globais.filter((g) => contam.has(g.nome)).slice(-4);
      fora.forEach((g, i) => {
        const [nome, valor] = [`${g.nome} = `, g.valor.texto ?? 'nulo'];
        // no computador, do lado esquerdo; no telefone, embaixo
        const [x, gy] = estreita ? [0, y + h / 2 + 50 + i * 42] : [-w / 2 - 60, y + (i - (fora.length - 1) / 2) * 50];
        const inicio = estreita ? -((nome.length + valor.length) * 18) / 2 : x - (nome.length + valor.length) * 18;
        m.set(`nome:${g.nome}`, novo({ forma: 'texto', x: inicio, y: gy, z, anc: 'e', texto: nome.trimEnd(), tam: 30, apagado: 0.35, camada: 50 }));
        m.set(`var:${g.nome}`, novo({ forma: 'texto', x: inicio + nome.length * 18, y: gy, z, anc: 'e', texto: valor, tam: 30, peso: 600, camada: 50 }));
      });
      const desce = estreita ? fora.length * 42 : 0;
      const sai = saidaNoEspaco(e.saida, w + 60, e.fim ? 176 : 88, 34);
      const ls = sai.linhas;
      const faltam = e.fim && sai.titulo !== 'a saída do programa';
      if (faltam) m.set('saida', novo({ forma: 'texto', x: 0, y: y + h / 2 + 44 + desce, z, texto: sai.titulo, tam: 20, mono: false, apagado: 0.45, camada: 50 }));
      ls.forEach((t, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: -sai.larg / 2, y: y + h / 2 + 74 + desce + (faltam ? 10 : 0) + i * sai.salto, z, anc: 'e', texto: t, tam: sai.tam, peso: 600, camada: 50 })));
      // no fim, o que cada chamada devolveu
      const chamadas = chamadasDe(e);
      if (chamadas) {
        const n: Atores = new Map();
        emEscala(chamadas, k0).por(n, estreita ? 0 : w / 2 + aoLado / 2 + 24, estreita ? y + h / 2 + 120 + desce + ls.length * sai.salto + (vale!.h * k0) / 2 : y - 20);
        for (const [k, a] of n) m.set(k, { ...a, z: a.z + z, pontos: a.pontos, camada: a.camada + 50 });
      }
      if (e.fim && e.devolvidos.length && !chamadas) {
        const n = Math.min(8, e.devolvidos.length);
        const [x, yy] = estreita ? [-w / 2 + 40, y + h / 2 + 140 + desce + (ls.length - 1) * sai.salto] : [w / 2 + 70, y - ((n - 1) / 2) * 50 - 58];
        m.set('devolvidos', novo({ forma: 'texto', x, y: yy, z, anc: 'e', texto: e.devolvidos.length > 8 ? 'Valores devolvidos pelas últimas 8 chamadas' : 'Valor devolvido por cada chamada', mono: false, tam: 24, apagado: 0.35 }));
        e.devolvidos.slice(-8).forEach((t, i, xs) => {
          const dy = estreita ? yy + 48 + i * 40 : y + (i - (xs.length - 1) / 2) * 50;
          m.set(`devolvido:${i}`, novo({ forma: 'texto', x, y: dy, z, anc: 'e', texto: t, tam: 30, apagado: 0.15 }));
        });
      }
      return m;
    },
    camera(e) {
      const n = e.andares.length;
      const { y, z } = solo(n - 1, n);
      const sai = saidaNoEspaco(e.saida, w + 60, e.fim ? 176 : 88, 34);
      const baixo = h / 2 + (sai.linhas.length ? 86 + sai.linhas.length * sai.salto : 60);
      let sobe = 0;
      for (let k = 1; k <= Math.min(ANDARES, n - 1); k++) {
        const s = 1150 / (1150 + k * dz);
        const acima = y - solo(n - 1 - k, n).y;
        sobe = Math.min(sobe, (baixo - (acima + hb / 2 + (k === ANDARES && n - 1 > ANDARES ? 84 : 26)) * s) / (1 + s));
      }
      const desenho = !!chamadasDe(e);
      const lista = e.fim && !estreita && e.devolvidos.length > 0 && !desenho;
      const mais = e.fim && estreita ? (desenho ? vale!.h * k0 + 50 : Math.min(8, e.devolvidos.length) * 40 + 84) : 0;
      return { x: (lista ? (e.devolvidos.length > 8 ? 270 : 190) : aoLado / 2) - aEsquerda / 2, y: y + sobe + mais / 2, z, w: w + (estreita ? 40 : 160) + aoLado + aEsquerda + (lista ? (e.devolvidos.length > 8 ? 570 : 420) : 0), h: 2 * (baixo - sobe) + mais };
    },
    ponto(e) {
      const { y, z } = solo(e.andares.length - 1, e.andares.length);
      return { x: w / 2 - 30, y: y - h / 2 + 32, z: z - 8 };
    },
    mesa(e) {
      const { y, z } = solo(e.andares.length - 1, e.andares.length);
      return { x: 0, y: y + 16, z: z - 2 };
    },
  };
}

/**
 * O cenário que serve ao programa: pelas estruturas que ele guarda, nunca pelo
 * nome dele. Uma tabela, um vetor de números, uma árvore ou uma recursão
 * sozinhos têm a cena inteira para eles; todo o resto usa o cenário geral.
 */
export function arranjar(passos: Passo[], vista: Vista): Arranjo {
  const a = escolher(passos, vista);
  const camera = a.camera.bind(a);
  const vistas = new WeakMap<Estado, Camera>();
  a.camera = (e) => {
    let c = vistas.get(e);
    if (!c) vistas.set(e, (c = abrirPara(camera(e), a.atores(e), vista)));
    return c;
  };
  return a;
}

/** O espaço que uma peça ocupa em volta do centro dela: esquerda, direita, cima e baixo. */
export function espacoDe(a: Ator): [number, number, number, number] {
  if (a.forma !== 'texto') return [a.w / 2, a.w / 2, a.h / 2, a.h / 2 + a.esp * 0.3];
  const w = a.texto.length * a.tam * (a.mono ? 0.6 : 0.54);
  return [a.anc === 'e' ? 0 : a.anc === 'd' ? w : w / 2, a.anc === 'd' ? 0 : a.anc === 'e' ? w : w / 2, a.tam * 0.5, a.tam * 0.5];
}

/** O raio da bolinha verde, com uma folga. */
const RAIO = 16;
/** O canto de uma peça onde a bolinha não tapa nenhum texto. `embaixo`: os cantos de baixo primeiro. */
export function cantoLivre(m: Atores, a: Ator, embaixo = false): [number, number] {
  const [e, d, t, b] = espacoDe(a);
  const [w, h] = [a.w / 2, a.h / 2];
  const lados: [number, number][] = a.forma === 'texto' ? [[-e - RAIO - 2, 0], [d + RAIO + 2, 0], [(d - e) / 2, b + RAIO], [(d - e) / 2, -t - RAIO]]
    : a.forma === 'disco' ? [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]): [number, number] => [x * Math.max(w * 0.74, Math.min(w, 30) * 0.6 + RAIO * 0.7), y * Math.max(h * 0.74, Math.min(h, 30) * 0.6 + RAIO * 0.7)])
      : embaixo ? [[-w + 2, h], [w - 2, h], [-w + 2, -h], [w - 2, -h], [-w - 4, 0]] : [[-w + 2, -h], [w - 2, -h], [-w + 2, h], [w - 2, h], [-w - 4, 0]];
  const textos: [number, number, number, number][] = [];
  for (const q of m.values()) {
    if (!q.texto || q.alfa < 0.1 || Math.abs(q.x - a.x) > w + 400 || Math.abs(q.y - a.y) > h + 120) continue;
    if (q.forma === 'texto') {
      const [qe, qd, qt, qb] = espacoDe(q);
      textos.push([q.x - qe, q.x + qd, q.y - qt * 0.8, q.y + qb * 0.8]);
    } else textos.push([q.x - q.texto.length * q.tam * 0.3, q.x + q.texto.length * q.tam * 0.3, q.y - q.tam * 0.36, q.y + q.tam * 0.36]);
  }
  let melhor: [number, number] = [a.x + lados[0][0], a.y + lados[0][1]];
  let menos = Infinity;
  for (const [dx, dy] of lados) {
    const [x, y] = [a.x + dx, a.y + dy];
    const tapa = textos.reduce((s, q) => s + Math.max(0, Math.min(x + RAIO, q[1]) - Math.max(x - RAIO, q[0])) * Math.max(0, Math.min(y + RAIO, q[3]) - Math.max(y - RAIO, q[2])), 0);
    if (tapa < menos - 1) [menos, melhor] = [tapa, [x, y]];
    if (!tapa) break;
  }
  return melhor;
}

/** Cada nome que tem escolha vai para o primeiro lugar em que não encosta em outro texto nem cobre uma peça. */
export function acomodarNomes(m: Atores) {
  // dois nomes do mesmo nó, num desenho apertado, ficariam um em cima do outro: o de cima sobe
  const nomes = [...m].flatMap(([k, a]) => (a.forma === 'texto' && !a.lugares && /^cena:\d+:nome:[^:]+$/.test(k) ? [a] : [])).sort((a, b) => b.y - a.y);
  nomes.forEach((a, i) => {
    for (const b of nomes.slice(0, i)) if (a.anc === b.anc && Math.abs(a.x - b.x) < 6 && b.y - a.y < a.tam * 0.95) a.y = b.y - a.tam * 1.1;
  });
  const ocupado: [number, number, number, number][] = [];
  const caixa = (a: Ator, mais = 0): [number, number, number, number] => {
    const [e, d, t, b] = espacoDe(a);
    const folga = mais + (a.tapa ? a.tam * 0.36 : 0);
    return [a.x - e - folga, a.x + d + folga, a.y - t - folga / 5, a.y + b + folga / 5];
  };
  const soltos: Ator[] = [];
  for (const a of m.values()) {
    if (a.lugares) soltos.push(a);
    else if (a.forma !== 'aresta' && a.forma !== 'chao' && a.forma !== 'moldura') ocupado.push(caixa(a));
  }
  const tracos = [...m.values()].flatMap((a) => (a.forma === 'aresta' && a.pontos && a.alfa > 0.1 ? [a.pontos] : []));
  const pontas = [...m.values()].flatMap((a) => (a.forma === 'aresta' && a.pontos?.length && a.alfa > 0.1 && a.seta ? [a.pontos[a.pontos.length - 1]] : []));
  /** Quanto dos traços o texto taparia. */
  const tapa = (x0: number, x1: number, y0: number, y1: number) => {
    let n = 0;
    for (const ps of tracos)
      for (let i = 1; i < ps.length; i++) {
        const [[ax, ay], [bx, by]] = [ps[i - 1], ps[i]];
        if (Math.max(ax, bx) < x0 || Math.min(ax, bx) > x1 || Math.max(ay, by) < y0 || Math.min(ay, by) > y1) continue;
        const d = Math.hypot(bx - ax, by - ay);
        const k = Math.max(1, Math.ceil(d / 6));
        for (let j = 0; j < k; j++) {
          const [x, y] = [ax + ((bx - ax) * (j + 0.5)) / k, ay + ((by - ay) * (j + 0.5)) / k];
          if (x > x0 && x < x1 && y > y0 && y < y1) n += d / k;
        }
      }
    return n;
  };
  const nos = [...m].flatMap(([k, a]) => ((a.forma === 'bloco' || a.forma === 'disco') && /^(no|cena):/.test(k) && a.alfa > 0.1 && a.texto !== '•' ? [caixa(a)] : []));
  const ate = (a: [number, number, number, number], b: [number, number, number, number]) => Math.hypot(Math.max(0, a[0] - b[1], b[0] - a[1]), Math.max(0, a[2] - b[3], b[2] - a[3]));
  const emDuvida = (aqui: (typeof nos)[number], junto: typeof nos, dele: (typeof nos)[number]) => {
    const perto = Math.min(...junto.map((q) => ate(aqui, q)));
    return nos.some((q) => q !== dele && ate(aqui, q) < perto + (perto < 60 ? 12 : 0));
  };
  const postos: { a: Ator; dele: (typeof nos)[number] | null }[] = [];
  // primeiro os nomes das variáveis, depois os das ligações
  for (const a of soltos.sort((a, b) => b.peso - a.peso)) {
    let melhor = Infinity;
    let onde = a.lugares![0];
    let bate = 0;
    const [px, py, panc] = a.lugares![0];
    const primeira = caixa({ ...a, x: px, y: py, anc: panc });
    // só o nome de quem aponta para um nó: `dele` é o nó que o primeiro lugar encosta
    // (os lugares dos dois lados dizem onde o nó está, mesmo quando a fileira de cima encosta no primeiro)
    const [e, d] = ['e', 'd'].map((x) => a.lugares!.find((l) => l[2] === x));
    const meio = e && d && Math.abs(e[1] - d[1]) < 1 ? nos.find((q) => (e[0] + d[0]) / 2 > q[0] && (e[0] + d[0]) / 2 < q[1] && e[1] > q[2] && e[1] < q[3]) : undefined;
    const dele = a.peso >= 700 && nos.length > 1 ? meio ?? nos.reduce((x, y) => (ate(primeira, y) + (y[2] > primeira[2] ? 0 : 6) < ate(primeira, x) + (x[2] > primeira[2] ? 0 : 6) ? y : x)) : null;
    // encostado em outro nome do mesmo nó, ele se lê junto com o outro
    const vizinhos = dele ? postos.filter((q) => q.dele === dele && q.a.anc === 'c').map((q) => caixa(q.a)) : [];
    a.lugares!.forEach((l, i) => {
      if (!melhor) return;
      const [x0, x1, y0, y1] = caixa({ ...a, x: l[0], y: l[1], anc: l[2] }, 4);
      const pior = ocupado.reduce((s, q) => s + Math.max(0, Math.min(x1, q[1]) - Math.max(x0, q[0])) * Math.max(0, Math.min(y1, q[3]) - Math.max(y0, q[2])), 0);
      // por cima de uma seta ele esconde para onde ela vai, mas o lugar de sempre vale um cruzamento
      // entre dois nós, à mesma distância dos dois, não se sabe de qual ele é
      const duvida = dele && emDuvida(caixa({ ...a, x: l[0], y: l[1], anc: l[2] }), [dele, ...vizinhos], dele) ? 500 : 0;
      const ponta = pontas.some(([x, y]) => x > x0 - 6 && x < x1 + 6 && y > y0 - 16 && y < y1 + 16) ? 160 : 0;
      const nota = pior + ponta + Math.max(0, tapa(x0 + 3, x1 - 3, y0, y1) * 4 - (i ? 0 : 60)) + duvida;
      if (nota < melhor - 1) [melhor, onde, bate] = [nota, l, pior];
    });
    [a.x, a.y, a.anc] = onde;
    // o nome de uma ligação que não acha lugar livre sai; a seta continua
    if (bate > 12 && a.peso < 700) {
      a.alfa = 0;
      continue;
    }
    ocupado.push(caixa(a));
    postos.push({ a, dele });
  }
}

/** A câmera abre até caber tudo o que está na cena: nenhum nome fica cortado na beira da tela. */
function abrirPara(c: Camera, m: Atores, vista: Vista): Camera {
  if (c.passeia) return c;
  const F = 1150;
  const zoom = Math.min(vista.w / c.w, vista.h / c.h);
  const [mx, my] = [(vista.w / zoom) / 2, (vista.h / zoom) / 2];
  let [x0, x1, y0, y1] = [-mx, mx, -my, my];
  for (const a of m.values()) {
    if (a.forma === 'chao' || a.alfa < 0.05) continue;
    if (a.forma === 'aresta') {
      // uma seta que faz a volta por fora também cabe na tela
      for (const [x, y] of a.pontos ?? []) [x0, x1, y0, y1] = [Math.min(x0, x - c.x - 6), Math.max(x1, x - c.x + 6), Math.min(y0, y - c.y - 6), Math.max(y1, y - c.y + 6)];
      continue;
    }
    const s = F / Math.max(120, F + a.z - c.z);
    const [e, d, t, b] = espacoDe(a);
    const folga = 12 / zoom;
    x0 = Math.min(x0, (a.x - c.x - e) * s - folga);
    x1 = Math.max(x1, (a.x - c.x + d) * s + folga);
    y0 = Math.min(y0, (a.y - c.y - t) * s - 20 / zoom);
    y1 = Math.max(y1, (a.y - c.y + b) * s + folga);
  }
  if (x0 === -mx && x1 === mx && y0 === -my && y1 === my) return c;
  return { ...c, x: c.x + (x0 + x1) / 2, y: c.y + (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 };
}

function escolher(passos: Passo[], vista: Vista): Arranjo {
  anotarEspera(passos);
  const { estreita } = vista;
  const estruturas = new Map<number, Desenho>();
  let objetos = false;
  let fundo = 0;
  let recursao = false;
  for (const p of passos) {
    for (const d of p.desenhos) estruturas.set(d.id, d);
    objetos ||= soltosDe(p).length > 0;
    fundo = Math.max(fundo, p.quadros.length);
    recursao ||= recursaoEm(p);
  }
  // um texto lido letra por letra também é uma estrutura: ele aparece aberto em casas
  const comLetras = passos.some((p) => p.letras?.length);
  // a lista do laço que monta a árvore não tira dela a cena: o valor da vez continua à vista
  if (!passos.some((p) => p.reta) && passos.some((p) => p.desenhos.some((d) => d.lista))) {
    const sem = passos.map((p): Passo => {
      const ls = p.desenhos.filter((d) => d.lista).map((d) => String(d.id));
      return ls.length ? { ...p, desenhos: p.desenhos.filter((d) => !d.lista), montao: Object.fromEntries(Object.entries(p.montao).filter(([id]) => !ls.includes(id))) } : p;
    });
    if (arvoreSozinha(sem) !== null) {
      sem.forEach((q, i) => Object.assign(passos[i], { desenhos: q.desenhos, montao: q.montao }));
      return escolher(passos, vista);
    }
  }
  // a lista de um laço e a reta de uma busca só o cenário geral põe na tela
  if (passos.some((p) => p.reta || p.desenhos.some((d) => d.lista))) return arranjoGeral(vista, passos);
  const uma = estruturas.size === 1 && !objetos && !comLetras ? [...estruturas.values()][0] : null;
  if (uma?.forma === 'matriz' && !passos.some((p) => p.desenhos.some((d) => d.espera))) {
    const p = passos[passos.length - 1];
    const linhas = uma.grade!.map((l) => p.montao[String(l)]?.itens ?? []);
    const curtos = linhas.every((l) => l.length === linhas[0].length && l.length > 0 && l.every((x) => !ehRef(x) && (x.texto ?? '').length <= 4));
    if (curtos && linhas.length <= (estreita ? 7 : 9) && linhas[0].length <= (estreita ? 7 : 12) && simplesCabem(passos, 3) && gradeDe(p)) return arranjoDaMatriz(estreita, p, passos);
  }
  if (uma?.forma === 'vetor') {
    const vs = passos.flatMap((p) => (p.desenhos.some((d) => d.id === uma.id) ? [p.montao[String(uma.id)]?.itens ?? []] : []));
    const n = vs[0]?.length ?? 0;
    const numeros = vs.every((v) => v.length === n && v.every((x) => (x.tipo === 'inteiro' || x.tipo === 'real') && Math.abs(Number(x.texto)) < 1e6 && x.texto!.length <= 5));
    const parado = passos.every((p) => p.desenhos.every((d) => !d.espera));
    // só lido por uma recursão que se divide, o assunto são as chamadas, e nas barras elas não aparecem
    const deChamadas = !!arvoreDeChamadas(passos) && passos.every((p) => p.desenhos.every((d) => !d.marcas?.escritas.length));
    if (numeros && parado && !deChamadas && n > 1 && saoGrandezas(passos, uma, vs) && n <= (estreita ? 7 : 12) && gradeDe(passos[passos.length - 1]) && simplesCabem(passos, estreita ? 2 : 4)) return arranjoDasColunas(estreita, passos);
  }
  // o núcleo também desenha a árvore feita de nós; quando ela é a única coisa na cena, este cenário mostra melhor o caminho
  // aqui os nós são discos de um tamanho só: um nome comprido pede as caixas do núcleo
  const raiz = arvoreSozinha(passos);
  if (raiz !== null && passos.every((p) => Object.keys(p.montao).every((id) => valorDoObjeto(p, Number(id)).length <= 4))) return arranjoDaArvore(estreita, passos, raiz);
  // um texto que as chamadas leem com um índice fica à vista, com ele embaixo; a pilha vai do lado
  if (!estruturas.size && !objetos && recursao && !passos.some((p) => p.quadros.length > 1 && p.letras?.some((x) => x.apontados.length))) return arranjoDosAndares(estreita, passos);
  return arranjoGeral(vista, passos);
}

/**
 * As barras dizem que um valor é maior do que o outro. Elas só servem quando o
 * programa compara os valores do vetor pela ordem; um código, um algarismo ou o
 * resultado de uma conta fica em casas, e um número negativo também.
 */
function saoGrandezas(passos: Passo[], d: Desenho, vs: Valor[][]): boolean {
  if (vs.some((v) => v.some((x) => Number(x.texto) < 0))) return false;
  const nomes = new Set(passos.flatMap((p) => p.desenhos.flatMap((x) => (x.id === d.id ? x.nomes.map((n) => n.split('.').pop()!) : []))));
  const usos = passos[0]?.usos ?? {};
  /** `v[j]`, `isto.v[0]`, ou uma variável que já guardou um valor do vetor. */
  const guardam = new Set<string>();
  const valores = new Set(vs.flatMap((v) => v.map((x) => x.texto)));
  const indices = new Set(passos.flatMap((p) => p.desenhos.flatMap((x) => (x.apontados ?? []).map((a) => a.nome))));
  for (const p of passos) for (const v of variaveisDe(p)) if (!indices.has(v.nome) && !ehRef(v.valor) && valores.has(v.valor.texto)) guardam.add(v.nome);
  const doVetor = (t: string) => [...nomes].some((n) => new RegExp(`(^|\\.)${n}\\[`).test(t)) || (guardam.has(t) && ([...nomes].some((n) => usos[n]?.includes(t)) || passos.some((p) => p.contas.some((c) => c.partes.some((x) => x.texto.includes('[') && [...nomes].some((n) => x.texto.startsWith(`${n}[`)))))));
  // procurar um valor também compara medidas; com um algarismo só, o mais provável é um código
  const medidas = vs.some((v) => v.some((x) => Number(x.texto) >= 10));
  const procura = (q: { op?: string; esq?: { texto: string }; dir?: { texto: string } }) => medidas && q.op === '==' && [[q.esq, q.dir], [q.dir, q.esq]].some(([x, y]) => doVetor(x!.texto) && /^[\p{L}_][\p{L}\p{N}_]*$/u.test(y!.texto));
  return passos.some((p) => p.contas.some((c) => c.perguntas?.some((q) => q.op && q.esq && q.dir && (/[<>]/.test(q.op) ? doVetor(q.esq.texto) || doVetor(q.dir.texto) : procura(q)))
    // `(v[i] > v[k]) == sobe`: a comparação é um pedaço da pergunta
    || c.partes.some((x) => { const m = /^([^<>=]+) [<>]=? ([^<>=]+)$/.exec(x.texto); return !!m && (doVetor(m[1]) || doVetor(m[2])); })));
}

/** As variáveis simples cabem ao lado da estrutura, sem cobrir nada. */
const simplesCabem = (passos: Passo[], n: number) =>
  passos.every((p) => {
    const indices = new Set(p.desenhos.flatMap((d) => (d.apontados || []).map((a) => a.nome)));
    const vs = [...variaveisDe(p), ...variaveisEmEspera(p)].filter((v) => !ehRef(v.valor) && !indices.has(v.nome));
    return vs.length <= n && vs.every((v) => (v.valor.texto ?? '').length <= 10);
  });

/** A raiz da árvore de nós que é a única coisa na cena. */
function arvoreSozinha(passos: Passo[]): number | null {
  if (!passos.every((p) => p.desenhos.every((d) => d.forma === 'árvore' && d.inferida && !d.irmaos))) return null;
  const raiz = raizDe(passos);
  return raiz !== null && soArvore(passos, raiz) ? raiz : null;
}

/** Todos os objetos são nós de uma árvore só, sem volta nem nó com dois pais, e os nomes e valores cabem nos nós. */
function soArvore(passos: Passo[], raiz: number): boolean {
  const classe = passos.map((p) => p.montao[String(raiz)]?.classe).find(Boolean);
  let antes: string | null = null;
  for (const p of passos) {
    const pais = new Map<number, number>();
    const chave = Object.keys(p.montao).join();
    for (const [id, o] of Object.entries(p.montao)) {
      if (!o.campos) return false;
      if (o.classe !== classe || Object.values(o.campos).filter((v) => !ehRef(v) && v.tipo !== 'nulo').length > 1) return false;
      if (filhosDe(p, Number(id)).length !== 2) return false;
      for (const f of filhosDe(p, Number(id))) if (f !== null) pais.set(f, (pais.get(f) || 0) + 1);
    }
    if ([...pais.values()].some((n) => n > 1)) return false;
    // duas árvores ao mesmo tempo não cabem neste cenário
    if (chave !== antes && p.quadros[p.quadros.length - 1]?.funcao !== 'construtor') antes = chave;
  }
  const u = passos[passos.length - 1];
  return Object.keys(u.montao).every((id) => alcance(u, raiz).has(Number(id))) && valorDoObjeto(u, raiz).length <= 6 && passos.every((p) => variaveisDe(p).every((v) => (v.valor.texto ?? '').length <= 8));
}
