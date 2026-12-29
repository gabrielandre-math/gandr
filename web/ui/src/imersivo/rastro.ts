// O rastro que o editor já grava, visto pelo modo imersivo: cada passo com a
// pilha, as globais, o montão, o que a linha leu e escreveu e as contas dela.
// Nada aqui sabe o nome do algoritmo.
import type { Pronta } from './prontas';
import type { Regua } from './regua';
import { comTabela, type TabelaDevolvida } from './tabelaDevolvida';

export interface Valor {
  tipo?: string;
  texto?: string;
  /** O real inteiro, quando `texto` foi arredondado para a tela. */
  exato?: string;
  ref?: number;
}
export interface Variavel {
  nome: string;
  valor: Valor;
}
export interface Caixa {
  tipo: string;
  classe?: string;
  nome?: string;
  /** Vetor, tupla e conjunto. */
  itens?: Valor[];
  /** Dicionário: cada chave com o valor dela. */
  entradas?: [Valor, Valor][];
  campos?: Record<string, Valor>;
  /** O que se escreve no lugar dele: o corpo de uma função sem nome, com o que ela guarda. */
  curto?: string;
}
export type Montao = Record<string, Caixa>;
export interface Parte {
  texto: string;
  com?: string | null;
  valor: string;
}
/** Um valor da conta, como está no código e quanto valia. `conta`: ele mesmo é uma conta. */
export interface OperandoLido {
  texto: string;
  /** Com os valores nos índices: `v[3]`. */
  com?: string;
  valor: string;
  /** Quando o valor é um objeto, o que diz qual é: `Lia`, `Ponto(2, 3)`. */
  quem?: string;
  conta?: { esq: OperandoLido; op: string; dir: OperandoLido };
  /** Quando ele sai de uma função pronta de número: o nome dela e o que ela recebeu. */
  pronta?: string;
  args?: OperandoLido[];
  /** As contas que ficaram dentro dele: `q % base` em `DIGITOS[q % base]`. */
  dentro?: OperandoLido[];
  /** O valor com todas as casas, quando `valor` foi arredondado para a tela. */
  exato?: string;
}
/** Uma pergunta que a condição fez: uma comparação, uma chamada ou um lógico guardado. */
export interface PerguntaLida {
  junta?: string;
  nega?: boolean;
  sim: boolean;
  esq?: OperandoLido;
  op?: string;
  dir?: OperandoLido;
  vale?: OperandoLido;
  dono?: string | null;
  /** O valor do dono, quando ele não guarda itens: o texto de `letra.eNumero()`. */
  valor?: string | null;
  chama?: string;
  args?: OperandoLido[];
}
export interface Conta {
  arquivo?: string;
  linha: number;
  coluna: number;
  /** O passo que começou a linha. */
  passo: number;
  /** Em que altura da pilha está a linha (1: programa principal). */
  fundo: number;
  partes: Parte[];
  /** O que a linha é: `se`, `enquanto`, `ate`, `faz`, `escolha`, `retorna`, `guarda`, `chama`. */
  papel?: string;
  /** O `se` tem um `senao`. */
  senao?: boolean;
  /** As perguntas respondidas, na ordem: o que o `e` e o `ou` pularam não vem. */
  perguntas?: PerguntaLida[];
  /** Quanto deu a condição inteira. */
  vale?: boolean;
  pulou?: boolean;
  /** As contas da linha que não estão numa pergunta. */
  calculos?: OperandoLido[];
  /** Quantas comparações a linha fez. */
  comparacoes?: number;
  /** Quantas delas usaram um valor guardado em cada tipo de estrutura. */
  dosDados?: Record<string, number>;
  /** O valor inteiro do lado direito ou do `retorna`. */
  deu?: string;
  /** Num `escolha`, o que foi olhado e o caso em que entrou (vazio: nenhum). */
  olhado?: OperandoLido;
  caso?: string;
}
/** Uma peça que o núcleo já desenhou e posicionou: a mesma chave é a mesma coisa de um passo para o outro. */
export interface Peca {
  tipo: 'caixa' | 'circulo' | 'linha' | 'texto' | 'moldura';
  chave?: string;
  papel?: string;
  uso?: string;
  x?: number;
  y?: number;
  largura?: number;
  altura?: number;
  cx?: number;
  cy?: number;
  r?: number;
  pontos?: [number, number][];
  texto?: string;
  cor?: string;
  seta?: boolean;
  setaInicio?: boolean;
  ancora?: string;
  pequeno?: boolean;
  ativo?: boolean;
  abertura?: string;
}
export interface Cena {
  largura: number;
  altura: number;
  pecas: Peca[];
  /** Num grafo que não muda de lugar, o quanto os arcos dele chegam a subir acima dos vértices e a descer abaixo deles. */
  arcos?: [number, number];
  /** Algum valor de vértice foi para o lado dele, para não ficar na linha de uma ligação. */
  aoLado?: boolean;
}
/** Uma variável que diz uma posição: 0 é a posição (ou a linha), 1 é a coluna. */
export interface Apontado {
  nome: string;
  eixo: number;
  valor: number;
  /** Em `para cada x em v`, a casa do item que ela recebeu: o valor dela não é a posição. */
  item?: boolean;
  /** É um campo do objeto (`topo`), e não uma variável da função. */
  campo?: boolean;
  /** Só guarda uma posição por onde outra passou (`melhor = i`). */
  guarda?: boolean;
  /** Não indexa nada: só limita quem indexa. */
  limite?: boolean;
  /** É de quem chamou, ou de fora, e a função de agora não usa: continua à vista, mas não conta como casa em uso. */
  longe?: boolean;
  /** Diz a primeira casa que já não é do heap: ela não fica acesa por causa dele. */
  acaba?: boolean;
}
/** A lista escrita num `para cada` aberto, e em que item ele está. */
export interface ListaEscrita {
  laco: number;
  nome: string;
  itens: Valor[];
  onde: number;
  espera?: boolean;
}
/** Os limites de uma busca pela metade que não é num vetor, e o meio deles. */
export interface Intervalo {
  nomes: [string, string, string];
  valores: [Valor, Valor, Valor | null];
  espera?: boolean;
}
/** Um texto que a função de agora lê letra por letra. */
export interface TextoLido {
  nome: string;
  /** Quantas letras ele tem. */
  total: number;
  /** `lidas`, na ordem em que a linha leu. */
  marcas: { lidas: number[][]; passadas: number[][] };
  apontados: Apontado[];
  trecho?: [number, number];
  /** Depois da última vem a primeira: `t[(i + 1) % n]`. */
  circular?: boolean;
  /** O inteiro que o programa usa bit por bit; `total` é o de casas. */
  bits?: number;
}
export interface Desenho {
  id: number;
  forma: string;
  nomes: string[];
  titulo?: string;
  /** Em que o núcleo se baseou para escolher a forma. */
  porque?: string;
  /** As chaves dos nós na ordem da estrutura: as casas de um vetor, os nós de uma lista. */
  ordem?: string[];
  /** O item em que está o `para cada` que percorre o dicionário ou o conjunto. */
  daVez?: number;
  /** O mesmo num vetor, que já marca as casas lidas: diz só que parte dele fica à vista. */
  naVolta?: number;
  /** De uma chamada que espera: não é o que a função de agora vê. */
  espera?: boolean;
  /** Vetor, matriz, tupla, conjunto e dicionário. */
  grade?: number[];
  marcas?: { lidas: number[][]; escritas: number[][]; passadas: number[][]; linhas: number[] };
  apontados?: Apontado[];
  /** O trecho em que a função trabalha, do primeiro ao último: o resto fica apagado. */
  trecho?: [number, number];
  trechoColunas?: [number, number];
  /** O programa dá a volta nele: depois da última casa vem a primeira. */
  circular?: boolean;
  /** As casas vazias de uma fila que dá a volta no vetor. */
  vagas?: number[];
  /** As outras estruturas. */
  cena?: Cena;
  /** O grafo que uma matriz ou uma lista de arestas guarda. */
  rede?: Desenho;
  /** As caixas de uma lista ou árvore de nós feita no programa. */
  cobre?: number[];
  /** Uma lista para cada nó de outra estrutura (os recados de cada contato): quantos nós têm a sua, e o desenho só da que está em uso. */
  donos?: number;
  doDono?: Desenho;
  /** Tem um nó que uma chamada acabou de devolver e que ninguém guardou ainda. */
  devolvido?: boolean;
  /** Um vetor de listas num programa que não espalha nada: as casas dele são posições, e não baldes. */
  semResto?: boolean;
  /** Que nome aponta para que peça do desenho. */
  apontam?: [string, string][];
  inferida?: boolean;
  /** Numa árvore dentro de um vetor, quantas casas ainda são dela, quando a função de agora diz. */
  fim?: number;
  /** Num grafo, o que as outras estruturas do programa dizem dele: a chave de cada vértice, quem já foi visitado, a ligação escolhida e as variáveis que dizem um vértice. */
  pintura?: { chaves: string[]; ponteiros: string[]; andam: string[]; vistos?: string[]; escolhidas?: string[]; daLista?: boolean; anotados?: boolean; grupos?: number; apontam?: [string, string][]; deTodos?: boolean; nasLigacoes?: [string, string][] };
  /** Feito das classes e das coleções do programa, e não das da biblioteca: a frase sai da memória. */
  doPrograma?: boolean;
  /** O desenho como o núcleo mandou, para a frase do passo. */
  inteiro?: Desenho;
  /** O nome dele visto de fora do método: `altos.v` no lugar de `isto.v`. */
  deFora?: string;
  /** Nomes que ele só tem em chamadas mais de fora do que a de quem chamou: o título diz os outros. */
  deLonge?: string[];
  /** Os campos simples do objeto desenhado que o programa lê de fora dele: `quantos`. O valor vem da memória do momento. */
  notas?: string[];
  /** O iterador que anda por esta lista, enquanto um método dele roda. */
  anda?: number;
  /** O mesmo, também entre um método e outro: os campos dele que apontam para um nó têm nome no desenho. */
  iterador?: number;
  /** Numa tabela, as casas em que uma lista de casas do programa está agora. */
  porCima?: number[][];
  /** O nome no alto do bloco, quando não é o da variável. */
  rotulo?: string;
  /** Uma lista que dá a volta, em roda: a da tela deitada e a da tela em pé. */
  roda?: { deitada: Cena; emPe: Cena };
  /** Com que índices o programa lê o vetor, cada um pelo número dele. */
  indices?: number[];
  /** O programa lê o vetor como uma tabela, `v[l * 5 + c]`: quantas casas tem cada linha. */
  dobra?: number;
  /** O vetor de textos é um quadro de letras: `[linha, de, até]` do que a linha leu e do que já foi visitado. */
  letreiro?: { lidas: number[][]; passadas: number[][] };
  /** Um dicionário em que cada chave guarda um vetor: as linhas dele como uma tabela, com o que a linha do código fez em cada uma. */
  abre?: { grade: number[]; marcas: NonNullable<Desenho['marcas']>; apontados: Apontado[] };
  /** O que o passo fez dentro dos valores de um dicionário, pelo número de cada um. */
  dentro?: [number, NonNullable<Desenho['marcas']>][];
  /** Numa tabela que vem de um dicionário, a chave de cada linha e, se houver, a de cada coluna. */
  chavesDasLinhas?: string[];
  chavesDasColunas?: string[];
  /** Numa árvore, o nó aponta para o primeiro filho, e cada filho para o irmão seguinte. */
  irmaos?: boolean;
  /** Numa tabela, as casas em que um objeto do programa está agora: `sala[robo.lin][robo.col]`. */
  ocupadas?: [number, number][];
  /** Uma tabela em que cada casa tem o que um objeto guarda: os vetores que são as linhas dela. */
  fichas?: number[];
  /** Quem é cada linha e cada coluna de uma tabela, quando um vetor de textos do programa diz: `times[i]` ao lado de `gols[i][j]`. */
  nomesDasLinhas?: string[];
  nomesDasColunas?: string[];
  /** O vetor é de alturas, e o programa mede retângulos nele: os de agora, com o nome e o valor da maior área que ele já achou. */
  barras?: { de: number; ate: number; altura: number; entre: boolean; area?: string }[];
  /** A última casa ocupada de uma pilha escrita num vetor: o que sobrou depois dela não vale mais. */
  topo?: number;
  /** As variáveis que dizem onde eles começam e acabam. */
  pontas?: [string, number][];
  /** Uma função pronta ainda está enchendo este vetor: nenhuma variável o guarda. */
  enche?: boolean;
  /** Num grafo, de quem é o valor escrito embaixo de cada vértice, quando o nome é comprido demais para se repetir em todos. Vazio: agora não há nenhum. */
  embaixo?: string;
  /** Um grafo que é uma grade, com o 0 no alto à esquerda: ele não vira. */
  emOrdem?: boolean;
  /** A lista escrita no próprio laço, que nenhuma variável segura. */
  lista?: boolean;
}
export interface Quadro {
  funcao: string;
  linha: number;
  variaveis: Variavel[];
  /** Quantas das variáveis são dela: as outras são de quem escreveu a função ali no meio. */
  proprias?: number;
  /** Quantas das próprias ela não recebeu: lembra de quando foi criada. */
  lembra?: number;
}
export interface Passo {
  /** O número do passo na execução inteira. */
  passo: number;
  linha: number;
  coluna: number;
  arquivo?: string;
  explicacao: string;
  saida: string;
  quadros: Quadro[];
  globais: Variavel[];
  montao: Montao;
  desenhos: Desenho[];
  /** Os objetos do montão que algum desenho já mostra. */
  cobertas?: number[];
  /** Os objetos que guardam uma lista e para quem os nós dela também apontam: eles têm cartão, com o nome de cada nó que guardam. */
  donos?: Set<number>;
  /** A tabela que o `retorna` desta linha escreve na hora. */
  devolve?: TabelaDevolvida;
  /** O nó que o programa usa no lugar do nulo (`x != NADA`) e como ele o chama. */
  ninguem?: Record<string, string>;
  /** Os campos simples de `isto` que a função usa e o desenho dele não mostra: cada um ganha uma caixa. */
  semLugar?: string[];
  /** Desses, os que são peça de dentro de uma estrutura da biblioteca. */
  internos?: Set<number>;
  /** As contas das linhas que terminaram neste passo, da mais de dentro para a mais de fora. */
  contas: Conta[];
  objetos?: { lidas: number[]; escritas: number[]; passadas: number[] };
  comparou?: boolean;
  /** O número da função que roda em cada quadro, quando ela é um valor guardado. */
  valores?: (number | null)[];
  /** A chamada é de uma função pronta: `mapear`, `ordenar`. */
  pronta?: Pronta;
  /** Durante um construtor, o que a cena mostra: sem o objeto pela metade, com os que já ficaram prontos. */
  cena?: Passo;
  /** Os textos que a função de agora lê letra por letra. */
  letras?: TextoLido[];
  listas?: ListaEscrita[];
  reta?: Intervalo;
  /** Um número entre os de uma lista, ou andando até eles. */
  regua?: Regua;
  /** Num momento entre dois passos, o passo de quem está falando: é dele que a cena copia o que fica à vista. */
  molde?: Passo;
  /** Os nós que já saíram da estrutura: ninguém mais chega neles, e eles ainda apontam para quem ficou. */
  sairam?: Set<string>;
  /** Eles não foram tirados: o programa só passou por eles, e as ligações continuam. */
  soPassou?: boolean;
  /** Os campos (`Caixa.cliente`) que não dizem quem o objeto é, e as classes que vão junto do nome. */
  semNome?: Set<string>;
  comClasse?: Set<string>;
  /** As classes em que o primeiro texto se repete: o nome leva os dois primeiros. */
  comDois?: Set<string>;
  /** Os vetores de pares que o código abre como coordenadas: `var (ax, ay) = pts[a]`. */
  planos?: string[];
  /** As variáveis do bloco que a linha de antes fechou: a cena ainda mostra, mas a linha de agora já não vê. */
  saindo?: string[];
  /** Os nomes que a linha de agora usa. */
  daLinha?: string[];
  /** Desses, os de que a linha só quer saber quantos itens tem: `enquanto i < v.tamanho()`. */
  soTamanho?: string[];
  /** Em que linha (ou coluna) de cada tabela a primeira letra de um texto fica, quando o código diz: `len[i][j]` com `a[i]` é 0. */
  casam?: Record<string, number>;
  /** O que o código passa a cada nome, em `g.vizinhos(x)`, `m[x][y]` e `para x em g...`; em `m[][]`, só o segundo índice. */
  usos?: Record<string, string[]>;
  /** Os campos de objeto que o código lê ou muda em algum lugar, fora de um construtor: `r.falta`. */
  camposUsados?: Set<string>;
}
/** Um trecho da execução: ela inteira, quando cabe. */
export interface Rastro {
  codigo: string;
  /** Os outros arquivos do projeto, para a linha que roda neles. */
  arquivos?: Record<string, string>;
  saida: string;
  passos: Passo[];
  /** As contas que o fim do programa terminou. */
  fim: Conta[];
  /** A memória depois da última linha, quando o programa acabou sem erro. */
  depois?: Passo;
  /** O trecho começa no começo do programa e vai até o fim dele. */
  comeca: boolean;
  acaba: boolean;
  erro?: { linha: number; mensagem: string } | null;
  /** O programa parou para ler, e quem assiste pode responder. */
  pede?: boolean;
  /** A gravação parou antes do fim do programa. */
  truncado?: boolean;
}

/** No fim, os índices que ainda existem continuam apontando para a casa deles. */
const comIndices = (fim: Passo, u: Passo): Desenho[] =>
  fim.desenhos.map((d) => {
    const antes = u.desenhos.find((x) => x.id === d.id)?.apontados;
    if (!antes) return d;
    const ja = d.apontados ?? [];
    const apontados = antes.filter((a) => !ja.some((b) => b.nome === a.nome && b.eixo === a.eixo)).flatMap((a) => {
      const v = fim.globais.find((g) => g.nome === a.nome)?.valor;
      return v?.tipo === 'inteiro' ? [{ ...a, valor: Number(v.texto) }] : [];
    });
    return { ...d, apontados: [...ja, ...apontados] };
  });

/**
 * O lugar de um passo na execução. Um momento do meio da linha tem uma memória
 * feita só para ele: o lugar é o do passo de onde ela saiu, e nada que vem
 * depois aparece nele.
 */
export function ordemDe(passos: Passo[]): { get(p: Passo): number | undefined } {
  const [deles, porNumero] = [new Map(passos.map((p, i) => [p, i])), new Map<number, number>()];
  passos.forEach((p, i) => porNumero.has(p.passo) || porNumero.set(p.passo, i));
  return { get: (p) => deles.get(p) ?? porNumero.get(p.passo) };
}

/** Os passos com o fim do programa como um passo a mais, quando o trecho chega lá. */
export function passosComFim(r: Rastro): Passo[] {
  let ps = comFim.get(r);
  if (ps) return ps;
  ps = passosCrus(r).map((p, k, todos) => {
    // a tabela que o `retorna` escreve tem lugar guardado na cena desta função e na de quem a chamou
    const t = p.devolve ?? todos[k - 1]?.devolve;
    return t ? comTabela(p.cena ?? p, t) : (p.cena ?? p);
  });
  comFim.set(r, ps);
  return ps;
}
const comFim = new WeakMap<Rastro, Passo[]>();
/** Como [`passosComFim`], com as chamadas dos construtores. */
export function passosCrus(r: Rastro): Passo[] {
  let ps = crus.get(r);
  if (!ps) crus.set(r, (ps = comODoFim(r)));
  return ps;
}
/** Guardados: o passo do fim é montado uma vez só, e o que a cena anota nele vale para quem o pede depois. */
const crus = new WeakMap<Rastro, Passo[]>();
function comODoFim(r: Rastro): Passo[] {
  const u = r.passos[r.passos.length - 1];
  if (!u || !r.acaba || r.erro) return r.passos;
  // o passo do fim é um só: o que a cena anota nele vale para quem o lê depois
  const pronto = fins.get(r);
  if (pronto) return [...r.passos, pronto];
  // cada passo mostra a memória antes da linha dele: o que a última linha mudou só aparece em `depois`
  const memoria = r.depois ? { ...r.depois, desenhos: comIndices(r.depois, u), quadros: u.quadros.slice(0, 1).map((q) => ({ ...q, variaveis: [] })) } : { quadros: u.quadros.slice(0, 1), desenhos: u.desenhos.filter((d) => !d.espera) };
  const fim: Passo = { ...u, cena: undefined, pronta: undefined, valores: undefined, ...memoria, passo: u.passo + 1, saida: r.saida, contas: r.fim, objetos: { lidas: [], escritas: [], passadas: [] } };
  comOResultado(fim, r.passos);
  fins.set(r, fim);
  return [...r.passos, fim];
}
const fins = new WeakMap<Rastro, Passo>();
/** Um desenho como ele estava, sem o que a linha fazia nele. Dos nomes, ficam os de quem no fim (`agora`) ainda aponta para o mesmo nó. */
const parado = (d: Desenho, agora: Desenho[]): Desenho => {
  const ficam = (d.apontam ?? []).filter(([n, no], i, xs) => xs.findIndex(([m]) => m === n) === i && agora.some((x) => x.apontam?.some(([m, la]) => m === n && la === no)));
  const nomes = new Set(ficam.flatMap(([n]) => [`nome:${n}`, `nome:${n}.l`]));
  return { ...d, marcas: undefined, apontados: undefined, apontam: ficam.length ? ficam : undefined, trecho: undefined, daVez: undefined, nomes: [], cena: { ...d.cena!, pecas: d.cena!.pecas.filter((q) => !q.chave?.startsWith('nome:') || nomes.has(q.chave)).map((q) => ({ ...q, uso: undefined, ativo: q.chave?.startsWith('nome:') ? q.ativo : undefined })) } };
};
const nosDe = (ds: Desenho[]) => new Set(ds.flatMap((d) => (d.cena?.pecas ?? []).flatMap((q) => (q.tipo !== 'linha' && /^o\d+$/.test(q.chave ?? '') ? [q.chave!] : []))));
/** A última cena guarda a estrutura que o programa montou, mesmo quando nenhuma variável chega mais nela inteira. */
function comOResultado(fim: Passo, passos: Passo[]) {
  const comCena = (p: Passo) => p.desenhos.filter((d) => d.cena && !d.espera);
  const trocar = (x: Passo, sairam?: Set<string>) => Object.assign(fim, { desenhos: [...fim.desenhos.filter((d) => !d.cena), ...comCena(x).map((d) => parado(d, fim.desenhos))], montao: { ...x.montao, ...fim.montao }, cobertas: [...new Set([...(x.cobertas ?? []), ...(fim.cobertas ?? [])])], ...(sairam ? { sairam, soPassou: true } : {}) });
  // `novo Torneio(...).realizar()`: nenhuma variável segura a árvore, e ela é o resultado
  if (!fim.desenhos.length && !fim.globais.some((v) => ehRef(v.valor))) {
    const x = passos.findLast((p) => comCena(p).length > 0);
    if (x) trocar(x);
    return;
  }
  // o laço que só percorre a lista passa pelos nós e os deixa para trás: eles continuam lá, apagados, porque nada mudou neles
  const ficam = nosDe(fim.desenhos);
  if (!ficam.size) return;
  const mudou = passos.findLastIndex((p) => !!p.objetos?.escritas.length) + 1;
  const x = passos[mudou];
  const eram = x ? nosDe(comCena(x)) : ficam;
  // uma lista de filhos que mudou depois diz que o programa refez as ligações: vale a de agora
  const liga = (p: Passo, id: string): string => Object.values(p.montao[id.slice(1)]?.campos ?? {}).flatMap((v) => (ehRef(v) ? [v.ref, ...(p.montao[String(v.ref)]?.itens ?? []).map((y) => y.ref ?? '')] : [])).join();
  /** `p = p.prox`, e ninguém mais segurava o nó: o laço passou por ele. Quem o programa tirou (`topo = p.abaixo`, `gaveta[i] = c.resto`) não volta. */
  const soPassaram = (k: string) => {
    const i = passos.findIndex((p, j) => j >= mudou && !p.montao[k.slice(1)]);
    const antes = passos[(i < 0 ? passos.length : i) - 1];
    return variaveisDe(antes).some((v) => ehRef(v.valor) && `o${v.valor.ref}` === k && (antes.daLinha ?? []).filter((n) => n === v.nome).length > 1);
  };
  const foram = [...eram].filter((k) => !ficam.has(k));
  if (foram.length && [...ficam].every((k) => eram.has(k) && liga(x, k) === liga(fim, k)) && foram.every(soPassaram)) trocar(x, new Set(foram));
}

/** As linhas do arquivo em que o passo está. */
export function linhasDe(r: Pick<Rastro, 'codigo' | 'arquivos'>): (arquivo?: string) => string[] {
  const guardadas = new Map<string, string[]>();
  const principal = r.codigo.split('\n');
  return (arquivo) => {
    const t = arquivo === undefined ? undefined : r.arquivos?.[arquivo];
    if (t === undefined) return principal;
    let v = guardadas.get(arquivo!);
    if (!v) guardadas.set(arquivo!, (v = t.split('\n')));
    return v;
  };
}

export const ehRef = (v: Valor | undefined): v is Valor & { ref: number } => !!v && v.ref !== undefined && v.ref !== null;
export const mesmo = (a?: Valor, b?: Valor) => !!a && !!b && (ehRef(a) || ehRef(b) ? a.ref === b.ref : (a.exato ?? a.texto) === (b.exato ?? b.texto));

/** As variáveis que a função que está rodando enxerga, as dela primeiro. */
export function variaveisDe(p: Passo): Variavel[] {
  const q = p.quadros[p.quadros.length - 1];
  const daqui = q ? q.variaveis : [];
  return [...daqui, ...p.globais.filter((g) => !daqui.some((v) => v.nome === g.nome))];
}
/** O que a chamada recebeu, sem o que a função já lembrava. */
export const recebidas = (q: Quadro): Variavel[] => q.variaveis.slice(0, (q.proprias ?? q.variaveis.length) - (q.lembra ?? 0));
/** As que a linha de agora vê: sem as que saíram com a de antes. */
export const variaveisVivas = (p: Passo) => (p.saindo ? variaveisDe(p).filter((v) => !p.saindo!.includes(v.nome)) : variaveisDe(p));
export const variavel = (p: Passo, nome: string) => variaveisDe(p).find((v) => v.nome === nome)?.valor;

/** O passo está no corpo de uma função anônima de uma expressão só, `(x) => x + 1`: cada passo ali é uma chamada nova. */
export function chamadaAnonima(p: Passo, linha: string): boolean {
  return p.quadros[p.quadros.length - 1]?.funcao === 'anônima' && p.quadros.length > 1 && /=>\s*$/.test(linha.slice(0, p.coluna - 1)) && linha[p.coluna - 1] !== '{';
}

const PARES: Record<string, string> = { '(': ')', '[': ']', '{': '}' };

/** Percorre um texto de código pulando aspas, com a profundidade de parênteses. */
function fora(texto: string, f: (i: number, fundo: number) => boolean | void) {
  let fundo = 0;
  let aspas = '';
  for (let i = 0; i < texto.length; i++) {
    const c = texto[i];
    if (aspas) {
      if (c === aspas) aspas = '';
      continue;
    }
    if (c === '"' || c === "'") {
      aspas = c;
      continue;
    }
    if (PARES[c]) fundo++;
    else if (c === ')' || c === ']' || c === '}') fundo--;
    if (f(i, fundo)) return;
  }
}

const COMPARACOES = ['==', '!=', '<=', '>=', '<', '>'];
/** Do que se calcula por último para o que se calcula primeiro. */
const CONTAS = [[' + ', ' - '], [' * ', ' / ', ' % ']];

export interface Dividida {
  esq: string;
  op: string;
  dir: string;
  compara: boolean;
}

/**
 * `v[j] > v[j + 1]` em `v[j]`, `>`, `v[j + 1]`, e `a + b * c` em `a`, `+`,
 * `b * c`: a operação que se calcula por último. Nada quando há `e` ou `ou`
 * de fora, ou mais de uma comparação.
 */
export function dividir(texto: string): Dividida | null {
  const achadas: { i: number; op: string; nivel: number }[] = [];
  let ate = 0;
  let logica = false;
  fora(texto, (i, fundo) => {
    if (fundo !== 0 || i < ate) return;
    if (/^ (e|ou) /.test(texto.slice(i, i + 4))) return (logica = true);
    const c = COMPARACOES.find((o) => texto.startsWith(o, i));
    const n = CONTAS.findIndex((ops) => ops.some((o) => texto.startsWith(o, i)));
    if (!c && n < 0) return;
    const op = c || CONTAS[n].find((o) => texto.startsWith(o, i))!;
    ate = i + op.length - (c ? 0 : 1);
    achadas.push({ i, op, nivel: c ? 0 : n + 1 });
  });
  if (logica || !achadas.length) return null;
  const nivel = Math.min(...achadas.map((x) => x.nivel));
  const deste = achadas.filter((x) => x.nivel === nivel);
  if (nivel === 0 && deste.length > 1) return null;
  const { i, op } = deste[deste.length - 1];
  return { esq: semParenteses(texto.slice(0, i).trim()), op: op.trim(), dir: semParenteses(texto.slice(i + op.length).trim()), compara: nivel === 0 };
}

/** `(a + b)` sem os parênteses de fora. */
function semParenteses(t: string): string {
  if (t[0] !== '(') return t;
  let fecha = -1;
  fora(t, (i, fundo) => {
    if (fundo === 0) {
      fecha = i;
      return true;
    }
  });
  return fecha === t.length - 1 ? t.slice(1, -1).trim() : t;
}

/** O pedaço da linha que está rodando, a partir da coluna do passo: `se i == j`, `soma += m[i][j];`. */
export function pedaco(linha: string, coluna: number): [number, number] {
  const de = Math.max(0, coluna - 1);
  let ate = linha.length;
  const anonima = /=>\s*$/.test(linha.slice(0, de));
  fora(linha.slice(de), (i, fundo) => {
    const c = linha[de + i];
    // o corpo de uma função anônima acaba no parêntese da chamada, ou na vírgula antes do outro argumento
    if ((fundo < 0 && (c === ')' || c === ']')) || (anonima && fundo === 0 && c === ',')) {
      ate = de + i;
      return true;
    }
    if ((c === ';' && fundo <= 0) || (c === '{' && fundo === 1)) {
      ate = de + i + (c === ';' ? 1 : 0);
      return true;
    }
  });
  return [de, ate];
}

/** Uma função aberta duas vezes ao mesmo tempo: ela chama a si mesma, direto ou por outra que a chama de volta. */
export const recursaoEm = (p: Passo) => new Set(p.quadros.slice(1).map((q) => q.funcao)).size < p.quadros.length - 1;

/** `tri[l - 1][c]`: nesta tabela o código só usa `l` como linha, e ele nunca fica em cima de uma coluna (nem o contrário). */
export const deOutroEixo = (d: Desenho, p: Passo, nome: string, eixo: number): boolean =>
  d.nomes.some((n) => {
    const base = n.split('.').pop()!;
    const [aqui, la] = [p.usos?.[`${base}${eixo ? '[][]' : '[]'}`], p.usos?.[`${base}${eixo ? '[]' : '[][]'}`]];
    return !!la?.includes(nome) && !aqui?.includes(nome);
  });
