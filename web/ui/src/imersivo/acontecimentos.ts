// Do rastro para os acontecimentos: o que cada linha fez, em gestos. Um passo
// que não muda nada não vira cena; um passo em que várias chamadas voltam vira
// um acontecimento por volta. Só entra o que foi lido, escrito ou calculado:
// quando três atribuições formam uma troca, é porque os valores gravados
// mostram isso, e não por causa do nome do programa.
import { anotarRecursao } from './recursao';
import { fraseDaCena } from '../paineis/frasesDaCena';
import { mudancasDaMemoria, valoresDoNo } from '../paineis/frasesDaMemoria';
import { mudancasDaCena } from '../paineis/mudancasDaCena';
import { varianteSemDados } from '../paineis/valores';
import { chavesDasCasas, fraseDoPasso, mesmoValor, resumo, type DesenhoDeGrade } from '../paineis/usosDaGrade';
import { comoSeDiz, comoVariante, contaDaLinha, contasDe, ehDados, ehObjeto, emBits, emEtapas, facil, fraseDaConta, fraseDaPronta, mostrar, perguntado, ultimasQueCabem, type Feita, type Linha } from './contas';
import { asPontas, ehOpcao, emTexto, nomeDaChamada, nomeNaFrase, semDono, veioDepois } from './nome';
import { compara as comparaDois, prontaEmVolta } from './prontas';
import { comTabela, type TabelaDevolvida } from './tabelaDevolvida';
import { comNomesDeQuemVoltou, semNomesNosNos } from './nomes';
import { posicoesDosNos } from './acesos';
import { comOsNomesDe } from './quemAponta';
import { chamadaAnonima, dividir, ehRef, linhasDe, mesmo, passosCrus, pedaco, recebidas, variaveisDe, variaveisVivas, variavel, type Conta, type Desenho, type OperandoLido, type Passo, type Peca, type Rastro, type Valor, type Variavel } from './rastro';

export type Tipo = 'cria' | 'nasce' | 'indice' | 'compara' | 'decide' | 'conta' | 'guarda' | 'muda' | 'troca' | 'permuta' | 'anda' | 'chama' | 'devolve' | 'volta' | 'escreve' | 'pede' | 'erro' | 'fim';

/** De onde sai um valor que voa para a conta. */
export type Origem = { indice: string } | { casa: [number, number, number] } | { objeto: number } | { no: number } | { variavel: string } | { peca: string } | null;
export interface Operando {
  valor: string;
  /** Como está escrito no código: `v[j + 1]`. */
  nome: string;
  /** O nome cortado, quando ele tomaria o lugar dos números. */
  dito?: string;
  de: Origem;
}

/** Uma chamada aberta, do jeito que o andar dela aparece. */
export interface Andar {
  funcao: string;
  /** `fatorial(4)` */
  titulo: string;
  /** O que está escrito no andar. `VAO` é o lugar do valor que ainda não chegou. */
  texto: string;
  /** O mesmo, sem o corte. */
  inteiro?: string;
  /** O que ela já guardou quando chamou a de baixo: `v = 2  op = "+"`. */
  tem?: string;
  /** Desses, os que ela ainda vai usar quando a de baixo voltar. */
  volta?: string;
  /** Os nomes do que ela recebeu. */
  recebeu?: string[];
}
export const VAO = '\u25a2';
/** `Galho "Bangu".altura()` sem a classe, para quando falta lugar: `"Bangu".altura()`. */
export const soONome = (titulo: string) => titulo.replace(/^\p{Lu}[\p{L}\d_]* (?=["\d-])/u, '');

/** A troca em andamento: o valor de `p` está guardado fora, em `nome`. */
export interface Troca {
  id: number;
  p: number;
  q: number;
  nome: string;
  /** 1: tirou `p`; 2: `q` foi para o lugar de `p`. */
  fase: 1 | 2;
}

export interface Estado {
  passo: Passo;
  andares: Andar[];
  troca: Troca | null;
  /** Para cada vetor, qual peça está em cada posição: a peça segue o valor numa troca. */
  pecas: Record<string, number[]>;
  /** As casas cujo valor já entrou numa conta: `vetor:linha:coluna`. */
  juntadas: Set<string>;
  saida: string;
  /** O que cada chamada devolveu, em ordem: `fatorial(1) = 1`. */
  devolvidos: string[];
  /** Os objetos por onde a última função andou, até a próxima chamada. */
  caminho: number[];
  /** As peças em uso agora: é para elas que a câmera olha quando nem tudo cabe. */
  foco: string[];
  /** O programa terminou. */
  fim?: boolean;
  /** Quantas linhas tem a maior faixa de conta da execução, no computador e no telefone: a cena guarda esse lugar no alto. */
  placa?: [number, number];
}

export interface Pergunta {
  texto: string;
  opcoes: string[];
  certa: number;
}

export interface Acontecimento {
  tipo: Tipo;
  /** O passo do trecho que rodou. */
  k: number;
  linha: number;
  arquivo?: string;
  /** O pedaço da linha que rodou, em colunas a partir de 0. */
  trecho: [number, number];
  de: Estado;
  para: Estado;
  conta?: { esq: Operando; op: string; dir: Operando; valor: string };
  /** As linhas da faixa, quando não é uma conta só: as perguntas da condição, uma por uma, ou as contas de dentro para fora. */
  linhas?: Linha[];
  /** A resposta da condição. */
  vale?: boolean;
  /** O que mudou: a variável, o objeto, as peças. */
  alvo?: { variavel?: string; objeto?: number; pecas?: string[]; era?: string; /** O lugar que mudou, como a frase o chama: `dist[3]`, `a.prox`. */ onde?: string };
  /** O que a chamada devolveu, na saída e na chegada. */
  valor?: string;
  /** O mesmo valor, sem cortar. */
  todo?: string;
  /** As peças que a linha leu. */
  usa?: string[];
  /** Em português: a parte que vem antes do resultado e a que vem com ele. */
  frase: [string, string];
  pergunta?: Pergunta;
  /** Milissegundos na velocidade normal. */
  dura: number;
  /** A volta do laço de dentro, a troca, a chamada: para pular até a próxima. */
  marco: string | null;
  /** Aqui começa mais uma volta de um laço. */
  volta?: boolean;
  /** A comparação leva direto a uma troca: as duas peças continuam em destaque. */
  segue?: boolean;
}

/** Estes se dizem sozinhos: `ok continua falso`. */
const SECO = /^(verdadeiro|falso|nulo)$/;
const MESMO: Record<string, string> = { objeto: 'o mesmo objeto', vetor: 'o mesmo vetor', tupla: 'a mesma tupla', conjunto: 'o mesmo conjunto', dicionario: 'o mesmo dicionário' };
/** Mais letras do que isso não cabem numa conta na tela. */
const CABE = 34;

const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
const minuscula = (s: string) => s && s[0].toLowerCase() + s.slice(1);
const semAspas = (s: string) => s.replace(/"/g, '');
const maiuscula = (s: string) => s && s[0].toUpperCase() + s.slice(1);
export const cortar = (s: string, n: number) => (s.length <= n ? s : semOMeio(s, n) ?? (/^[^"]*"[^"]*"$/.test(s) && s.indexOf('"') < n - 4 ? `${s.slice(0, n - 2)}…"` : `${s.slice(0, n - 1)}…`));
/** Uma lista ou uma tupla escrita que não cabe perde o meio: o começo diz de quem é, e o fim é o que muda de uma para a outra. */
function semOMeio(s: string, n: number): string | null {
  const fecha = { '[': ']', '(': ')' }[s[0]];
  if (!fecha || !s.endsWith(fecha) || s.length > 400) return null;
  const itens: string[] = [];
  let [fundo, aspas, de] = [0, false, 1];
  for (let i = 1; i < s.length; i++) {
    if (s[i] === '"') aspas = !aspas;
    if (aspas) continue;
    if (/[[({]/.test(s[i])) fundo++;
    else if ((s[i] === ',' && !fundo) || i === s.length - 1) { itens.push(s.slice(de, i).trim()); de = i + 1; }
    else if (/[\])}]/.test(s[i])) fundo--;
  }
  if (fundo || itens.length < 2 || itens.some((x) => !x)) return null;
  const [primeiro, ultimo] = [itens[0], itens[itens.length - 1]];
  // numa tupla cada lugar tem um significado: quem perde letras são os textos compridos, e os números ficam
  if (fecha === ')') {
    const curto = (x: string, k: number) => (x.length > k ? `${x.slice(0, k - 2)}…"` : x);
    for (let k = Math.max(...itens.map((x) => x.length)) - 1; k > 3; k--) {
      const t = `(${itens.map((x) => (/^"[^"]*"$/.test(x) ? curto(x, k) : x)).join(', ')})`;
      if (t.length <= n) return t;
    }
  }
  // quantos do fim cabem, sempre com o primeiro
  for (let k = 2; k < itens.length; k++) {
    const t = `${s[0]}${primeiro}, …, ${itens.slice(k).join(', ')}${fecha}`;
    if (t.length <= n) return t;
  }
  // só dois, ou os dois compridos: o primeiro perde letras, e o último fica inteiro
  const meio = itens.length > 2 ? ', …, ' : ', ';
  const sobra = n - 2 - meio.length - ultimo.length;
  const curto = primeiro.startsWith('"') ? `${primeiro.slice(0, Math.max(0, sobra - 2))}…"` : `${primeiro.slice(0, Math.max(0, sobra - 1))}…`;
  if (sobra >= 4) return `${s[0]}${curto}${meio}${ultimo}${fecha}`;
  return itens.length > 2 && ultimo.length + 5 <= n ? `${s[0]}…, ${ultimo}${fecha}` : null;
}
/** Um valor comprido em até `n` letras: uma lista perde os últimos itens, e não meio item. */
export function encurtar(t: string, n: number): string {
  const inteiro = !/\.\.\.$/.test(t);
  const s = inteiro ? t : t.slice(0, -3);
  if (inteiro && s.length <= n) return s;
  const fecha = { '[': ']', '(': ')', '{': '}' }[s[0]];
  if (!fecha) return cortar(s, inteiro ? n : Math.min(n, s.length - 1));
  let fundo = 0;
  let aspas = false;
  let ate = 0;
  for (let i = 0; i < Math.min(s.length, n - 3); i++) {
    if (s[i] === '"') aspas = !aspas;
    if (aspas) continue;
    if (/[[({]/.test(s[i])) fundo++;
    else if (/[\])}]/.test(s[i])) fundo--;
    else if (s[i] === ',' && fundo === 1) ate = i;
  }
  return ate ? `${s.slice(0, ate)}, …${fecha}` : cortar(s, Math.min(n, s.length - 1));
}
/** O nome de uma função dentro de uma expressão regular. */
const literalmente = (t: string) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** O nó de cima, quando nada dele diz qual é. */
const RAIZ = 'raiz';
const escritos = new WeakMap<Passo, Map<number, string>>();
/** O que o desenho escreve em cada nó: a letra que leva a ele, o par de campos que o separa dos irmãos. */
function escritoNo(p: Passo, id: number): string | undefined {
  let m = escritos.get(p);
  if (!m) {
    escritos.set(p, (m = new Map()));
    for (const d of p.desenhos) {
      // numa árvore em que a letra está em quem aponta, só a raiz não tem nenhuma
      const vazios = d.cobre && d.forma === 'árvore' ? d.cena!.pecas.filter((q) => /^o\d+$/.test(q.chave ?? '') && (q.tipo === 'circulo' ? !q.texto : q.tipo === 'caixa' && q.texto === semDono(p.montao[q.chave!.slice(1)]?.classe))) : [];
      if (vazios.length === 1) m.set(Number(vazios[0].chave!.slice(1)), RAIZ);
      for (const q of d.cobre || d.doPrograma ? (d.cena?.pecas ?? []) : []) if (/^o\d+$/.test(q.chave ?? '') && q.texto && q.texto !== 'nulo' && q.papel !== 'livre' && !/: |\n/.test(q.texto) && !vazios.includes(q)) m.set(Number(q.chave!.slice(1)), q.texto);
    }
  }
  return m.get(id);
}

/** O valor que um objeto mostra: o primeiro campo que não é outro objeto. */
const literal = (v: Valor | undefined, p: Passo): string => {
  if (!v) return '';
  if (!ehRef(v)) return v.texto ?? 'nulo';
  if (p.ninguem?.[v.ref!]) return p.ninguem[v.ref!];
  const c = p.montao[String(v.ref)];
  if (/\(\)$/.test(c?.classe ?? '')) return c!.classe!;
  const escrito = c?.campos ? escritoNo(p, v.ref!) : undefined;
  const noDesenho = escrito && !veioDepois(p, v.ref!, escrito) ? escrito : undefined;
  // `Inseriu "feijao"` já tem o nome do caso e as aspas dele
  if (noDesenho && /^\p{Lu}[\p{L}\d_]* "/u.test(noDesenho)) return `(${noDesenho})`;
  if (noDesenho && filhosDe(p, v.ref!).length + Object.values(c!.campos!).filter((x) => ehRef(x)).length) {
    // o mesmo texto que o campo guarda sai como o programa o escreve, com as aspas
    const [seu, corte] = [noDesenho.replace(/^["`]|["`]$/gu, ''), /…["`]?$/u.test(noDesenho)];
    const campo = Object.values(c!.campos!).find((x) => !ehRef(x) && x.texto && ((t) => t === seu || (corte && t.startsWith(seu.replace(/…$/u, ''))))(x.texto.replace(/^["`]|["`]$/gu, '')));
    return campo?.texto ?? (noDesenho === RAIZ || /^(-?[\d.]+|\(.*\)|\d+ a \d+)$/.test(noDesenho) || noDesenho === semDono(c!.classe ?? '') || c!.campos![noDesenho] !== undefined ? noDesenho : `"${seu}"`);
  }
  if (!c?.campos) return cortar(resumo(v, p.montao), 24);
  // um nó que só guarda uma lista de valores se diz por ela
  const eNo = filhosDe(p, v.ref!).length > 0 && !asPontas(p, v.ref!);
  const guarda = noDesenho || !eNo ? undefined : valoresDoNo(v.ref!, p.montao);
  if (guarda) return cortar(guarda, 34);
  // a lista ainda vazia, com `frente` e `cauda` nulos, não se chama pelo contador dela;
  // um nó se chama pelo valor que guarda; os outros objetos, pelo que identifica cada um
  const campo = eNo ? Object.entries(c.campos).find(([n, x]) => !ehRef(x) && x.tipo !== 'nulo' && x.tipo !== 'lógico' && !(x.tipo === 'inteiro' && p.semNome?.has(`${c.classe}.${n}`)))?.[1] : undefined;
  return campo ? campo.texto! : nomeNaFrase(p, v.ref!);
};
/** O objeto que uma conta escreve como `<No #4>`: o número é só do programa, então fica a classe. */
const dito = (t: string) => t.replace(/<([^<>#]*[^<># ]) #\d+>/g, '$1');
/** `<Carta #5>` dito pelo que identifica a carta, quando ela está na memória de um dos passos. */
const comNome = (t: string, ps: Passo[]) => t.replace(/<([^<>#]*[^<># ]) #(\d+)>/g, (tudo, classe: string, id: string) => {
  const p = ps.find((x) => x.montao[id]?.classe === classe);
  return p ? falar({ ref: Number(id) }, p) : tudo;
});
/** Uma frase sem o que é só da escrita do programa: o número do objeto e a crase em volta de uma letra. */
const limpar = (t: string) => dito(t).replace(/<função anônima>/g, 'uma função').replace(/<função ([^<>]+)>/g, 'a função $1').replace(/`([^`])`/g, '"$1"').replace(/\bno raiz\b/g, 'na raiz').replace(/\boutro raiz\b/g, 'outra raiz').replace(/(^|\s)o raiz\b/g, '$1a raiz').replace(/\bao raiz\b/g, 'à raiz').replace(/\bdo raiz\b/g, 'da raiz');
/** Um objeto sem nenhum texto que diga qual é se apresenta pelos valores: `Ponto(2, 3)`. */
const pelosCampos = (id: number, p: Passo): string | null => {
  const c = p.montao[String(id)];
  const simples = Object.entries(c?.campos ?? {}).flatMap(([n, v]) => (p.semNome?.has(`${c!.classe}.${n}`) ? [] : [v])).filter((v) => !ehRef(v) && v.tipo !== 'nulo' && !/^(verdadeiro|falso|<.*>)$/.test(v.texto ?? '')).slice(0, 3);
  return c?.classe && simples.length ? `${c.classe}(${simples.map((v) => cortar(v.texto!, 12)).join(', ')})` : null;
};
/** Um nó cujo texto está vazio se diz por outro campo: `Corda com peso 8`, `Galho sem simbolo`. */
const semTexto = (id: number, p: Passo): string => {
  const c = p.montao[String(id)];
  const cs = Object.entries(c?.campos ?? {}).filter(([, v]) => !ehRef(v));
  const outro = cs.find(([, v]) => /^(inteiro|real)$/.test(v.tipo ?? '') && Number(v.texto) !== 0);
  const vazio = cs.find(([, v]) => v.texto === '""')?.[0];
  return `${semDono(c?.classe)}${outro ? ` com ${outro[0]} ${outro[1].texto}` : vazio ? ` sem ${vazio}` : ''}`;
};
/** Um valor dito por inteiro: `3`, `No 9`, `Ponto(2, 3)`. */
const falar = (v: Valor, p: Passo): string => {
  if (ehRef(v) && p.ninguem?.[v.ref!]) return p.ninguem[v.ref!];
  const caixa = ehRef(v) ? p.montao[String(v.ref)] : undefined;
  const classe = caixa?.classe;
  // uma coleção com objetos: cada um pelo mesmo nome que tem fora dela
  if (caixa?.itens?.length && caixa.itens.slice(0, 6).some((x) => ehRef(x) && p.montao[String(x.ref)]?.campos)) {
    const [abre, fecha] = caixa.tipo === 'tupla' ? '()' : caixa.tipo === 'conjunto' ? '{}' : '[]';
    return `${abre}${caixa.itens.slice(0, 6).map((x) => falar(x, p)).join(', ')}${caixa.itens.length > 6 ? ', …' : ''}${fecha}`;
  }
  const quem = classe && literal(v, p);
  if (!classe) return resumo(v, p.montao);
  const curta = semDono(classe);
  // (um nó que tem um texto, e ele está vazio, tem outro jeito de se dizer)
  const comTexto = Object.values(caixa!.campos ?? {}).some((x) => x.texto === '""');
  if (quem === RAIZ && !comTexto) return 'a raiz';
  if (quem === '""' || quem === RAIZ) return semTexto(v.ref!, p);
  if (ehOpcao(p, v.ref!)) return curta;
  if (quem === '[]' && filhosDe(p, v.ref!).length) return `${curta} vazio`;
  // um número solto não diz o que é: vai com o nome do campo
  const campo = /^-?[\d.]+$/.test(quem!) && !p.desenhos.some((d) => d.cobre?.includes(v.ref!)) ? Object.entries(p.montao[String(v.ref)]!.campos!).find(([, x]) => x.texto === quem)?.[0] : undefined;
  if (campo && !/^(valor|chave|id|num|numero|n|v|x|dado|info|codigo|cod)_?$/i.test(campo)) return (/,/.test(pelosCampos(v.ref!, p) ?? '') && pelosCampos(v.ref!, p)) || `${curta} com ${campo} ${quem}`;
  if (quem === curta) return pelosCampos(v.ref!, p) ?? curta;
  return quem!.startsWith('(') ? `${curta}${quem}` : quem!.startsWith(`${curta} `) ? quem! : `${curta} ${quem}`;
};
/** `o 9`, `Leitor "Iara"`, `Ponto(2, 3)`: um número sozinho leva artigo, e um objeto leva a classe dele. */
const oValor = (v: Valor, p: Passo): string => {
  const quem = literal(v, p);
  const c = ehRef(v) ? p.montao[String(v.ref)]?.classe : undefined;
  return c && !(/^-?[\d.]+$/.test(quem) && filhosDe(p, v.ref!).length) ? falar(v, p) : /^[[{]/.test(quem) ? quem : `o ${quem}`;
};
/** Um nó: `o 9`, `Letra "c"`, `Galho sem simbolo`. */
const oNo = (v: Valor, p: Passo) => {
  if (ehRef(v) && p.ninguem?.[v.ref!]) return p.ninguem[v.ref!];
  const quem = literal(v, p);
  if (/^"?\[\]"?$/.test(quem)) return 'um nó vazio';
  // o `3` de `Casa(3, 1)` é só a linha dela: sem o desenho para dizer qual é, o objeto vai pelos campos
  const inteiro = /^-?[\d.]+$/.test(quem) && ehRef(v) ? falar(v, p) : '';
  return /^["[]| - |^\(\p{Lu}/u.test(quem) ? falar(v, p) : /\(.*,|\bcom\b/.test(inteiro) ? inteiro : `o ${quem}`;
};
/** Outro nome do mesmo objeto, na função que está rodando: uma variável ou um campo de `isto`. */
const outroNome = (id: number, p: Passo, menos: string): string | null => {
  const v = variaveisDe(p).find((x) => x.valor.ref === id && x.nome !== menos && x.nome !== 'isto');
  if (v) return v.nome;
  const isto = variavel(p, 'isto');
  const campo = ehRef(isto) ? Object.entries(p.montao[String(isto.ref)]?.campos ?? {}).find(([n, x]) => x.ref === id && n !== menos && `isto.${n}` !== menos)?.[0] : undefined;
  return campo ? `isto.${campo}` : null;
};
/** Para onde `nome` passou a apontar. Um objeto em que nada diz qual é se diz pelo outro nome que ele tem. */
const paraOnde = (v: Valor & { ref: number }, p: Passo, nome: string): string => {
  const dito = filhosDe(p, v.ref).length && literal(v, p) !== semDono(p.montao[String(v.ref)]?.classe) ? oNo(v, p) : oValor(v, p);
  if (dito !== semDono(p.montao[String(v.ref)]?.classe)) return dito;
  const outro = outroNome(v.ref, p, nome);
  return outro ? `o mesmo objeto que ${outro}` : `um objeto ${dito}`;
};
export const valorDoObjeto = (p: Passo, id: number) => literal({ ref: id }, p);

/** Os campos de um objeto que levam a outros da mesma classe, na ordem da classe. */
export function filhosDe(p: Passo, id: number): (number | null)[] {
  const c = p.montao[String(id)];
  if (!c?.campos) return [];
  return Object.entries(c.campos)
    .filter(([, v]) => v.tipo === 'nulo' || (ehRef(v) && p.montao[String(v.ref)]?.classe === c.classe))
    .map(([, v]) => (ehRef(v) ? v.ref : null));
}

/** Os objetos a que se chega partindo de `id`. */
export function alcance(p: Passo, id: number | undefined): Set<number> {
  const vistos = new Set<number>();
  const fila = id === undefined ? [] : [id];
  while (fila.length) {
    const x = fila.pop()!;
    if (vistos.has(x)) continue;
    vistos.add(x);
    for (const f of filhosDe(p, x)) if (f !== null) fila.push(f);
  }
  return vistos;
}

/** A cada nó se chega por um caminho só. Numa lista de dois andares, `seguinte` e `abaixo` levam ao mesmo nó. */
const semAtalho = (p: Passo, id: number) => {
  const chegam = [...alcance(p, id)].flatMap((x) => filhosDe(p, x).filter((f) => f !== null));
  return new Set(chegam).size === chegam.length;
};
/** `atual` parado num nó de árvore: o vocabulário é outro. */
const noDesenho = (p: Passo, id: number) => p.desenhos.find((d) => d.cobre?.includes(id));
const naArvore = (p: Passo, id: number | null) => id !== null && (noDesenho(p, id)?.forma ?? 'árvore') === 'árvore' && filhosDe(p, id).length === 2 && !filhosDe(p, id).some((f) => f !== null && filhosDe(p, f).includes(id));

/** A peça de uma casa: a chave que ela tem na cena. */
/** Dois registros que começam igual, `Lance(casa, 1)` e `Lance(casa, 2)`, são duas chaves. */
const daChave = (v: Valor | undefined, montao: Passo['montao']) => `${resumo(v!, montao)}${ehRef(v) && montao[String(v.ref)]?.campos ? `#${v.ref}` : ''}`;
export function chaveDaCasa(d: Desenho, p: Passo, pecas: Record<string, number[]>, l: number, c: number): string {
  if (d.forma === 'matriz') return `casa:${d.id}:${l}:${c}`;
  const o = p.montao[String(d.id)];
  if (o?.entradas) return `par:${d.id}:${daChave(o.entradas[c]?.[0], p.montao)}`;
  if (d.forma === 'conjunto') return `peca:${d.id}:${daChave(o?.itens?.[c], p.montao)}`;
  return `peca:${d.id}:${pecas[d.id]?.[c] ?? c}`;
}

/**
 * O objeto de que a linha fala: o da primeira variável escrita nela que guarda
 * um. Em `x.r`, o `r` é um campo, e não a variável de fora com o mesmo nome.
 * Sem linha (a chamada acabou de começar), o que a função recebeu.
 */
function objetoDaLinha(p: Passo, linha: string): number | undefined {
  const objeto = (v: Valor | undefined) => (ehRef(v) && p.montao[String(v.ref)]?.campos ? v.ref : undefined);
  for (const [n] of linha.replace(/"[^"]*"/g, '""').matchAll(/(?<![\p{L}\d_.])[\p{L}_][\p{L}\d_]*/gu)) {
    const id = objeto(variavel(p, n));
    if (id !== undefined) return id;
  }
  if (p.quadros.length < 2) return undefined;
  const daqui = recebidas(p.quadros[p.quadros.length - 1]);
  return objeto((daqui.find((v) => v.nome !== 'isto' && objeto(v.valor) !== undefined) ?? daqui.find((v) => v.nome === 'isto'))?.valor);
}

/** As peças de uns trechos de casas, até um tanto que dá para acender. */
function pecasDos(d: Desenho, p: Passo, pecas: Record<string, number[]>, trechos: number[][] | undefined): string[] {
  const xs: string[] = [];
  for (const t of trechos || []) {
    const [l, de, ate] = t.length === 3 ? t : [0, t[0], t[1]];
    for (let c = de; c <= ate && xs.length < 60; c++) xs.push(chaveDaCasa(d, p, pecas, l, c));
  }
  return xs;
}

/** De onde vem o operando `texto` da conta: índice, casa, campo de objeto ou variável. */
function origem(texto: string, p: Passo, partes: Conta['partes'], pecas: Record<string, number[]>): Origem {
  // `no`, `cauda!.prox`: o que se compara é o objeto para onde ele leva, não o de onde o campo foi lido
  if (/^[\p{L}_][\p{L}\d_]*[!?]?(\.[\p{L}_][\p{L}\d_]*[!?]?)*$/u.test(texto)) {
    const [raiz, ...campos] = texto.replace(/[!?]/g, '').split('.');
    let v = variavel(p, raiz);
    for (const c of campos) v = ehRef(v) ? p.montao[String(v.ref)]?.campos?.[c] : undefined;
    if (ehRef(v) && p.montao[String(v.ref)]?.campos) return { no: v.ref };
  }
  if (/^[\p{L}_][\p{L}\d_]*$/u.test(texto)) {
    const v = variavel(p, texto);
    if (!v) return null;
    return p.desenhos.some((d) => !d.espera && d.apontados?.some((a) => a.nome === texto)) || p.letras?.some((x) => x.apontados.some((a) => a.nome === texto)) ? { indice: texto } : { variavel: texto };
  }
  const campo = /^([\p{L}\d_]+)[!?]?\.[\p{L}\d_]+$/u.exec(texto);
  if (campo) {
    const v = variavel(p, campo[1]);
    return ehRef(v) ? { objeto: v.ref } : null;
  }
  // `a[i:]` é um pedaço, e não uma casa
  const casa = /\[[^\]]*:[^\]]*\]$/.test(texto.replace(/"[^"]*"/g, '')) ? null : /^([\p{L}\d_]+)\[/u.exec(texto);
  if (casa) {
    const v = variavel(p, casa[1]);
    if (!ehRef(v)) return null;
    const com = partes.find((x) => x.texto === texto)?.com ?? texto;
    const o = p.montao[String(v.ref)];
    const d = p.desenhos.find((x) => x.id === v.ref);
    if (o?.entradas && d) {
      const chave = /\[(.+)\]$/.exec(com)?.[1];
      const i = o.entradas.findIndex(([c]) => resumo(c, p.montao) === chave);
      return i < 0 ? null : { peca: chaveDaCasa(d, p, pecas, 0, i) };
    }
    const is = [...com.matchAll(/\[(\d+)\]/g)].map((m) => Number(m[1]));
    // uma linha inteira de uma tabela não sai de nenhuma casa
    const [m, l] = d ? [] : p.desenhos.flatMap((x) => (x.forma === 'matriz' && x.grade!.includes(v.ref) ? [[x.id, x.grade!.indexOf(v.ref)]] : []))[0] ?? [];
    if (is.length === 1 && m !== undefined) return { casa: [m, l!, is[0]] };
    if (is.length === 1) return d?.forma === 'matriz' ? null : { casa: [v.ref, 0, is[0]] };
    if (is.length === 2) return { casa: [v.ref, is[0], is[1]] };
  }
  return null;
}

/**
 * Num `para cada` sobre o que uma chamada pronta devolve, de que casa à vista o
 * valor da volta `n` saiu: `d.obter(k)` e `d.chaves()` são do dicionário, e
 * `a.concatenar(b)` e `a.inverter()` percorrem os próprios vetores.
 */
function deOndeSai(trecho: string, n: number, p: Passo, pecas: Record<string, number[]>): { de: string; pecas: string[] } | null {
  const [, dono, nome, args] = /\bem\s+([\p{L}_][\p{L}\d_]*)\.(concatenar|obter|chaves|inverter)\((.*)\)\s*(?:\{|faca)?\s*$/u.exec(trecho) ?? [];
  if (!dono) return null;
  const casaDe = (quem: string, acha: (o: Passo['montao'][string]) => number) => {
    const v = variavel(p, quem);
    const [o, d] = ehRef(v) ? [p.montao[String(v.ref)], p.desenhos.find((x) => x.id === v.ref)] : [];
    const c = o ? acha(o) : -1;
    // num dicionário de vetores a chave é uma linha: `d.obter(k)` leva à casa da volta nessa linha
    if (c >= 0 && d?.forma === 'matriz') return { pecas: [nome === 'obter' ? `casa:${d.id}:${c}:${n}` : `num:${d.id}:0:${c}`] };
    return c >= 0 ? { pecas: d ? [chaveDaCasa(d, p, pecas, 0, c)] : [] } : null;
  };
  if (nome === 'chaves') return ((x) => x && { de: dono, pecas: x.pecas })(casaDe(dono, (o) => (o.entradas && n < o.entradas.length ? n : -1)));
  if (nome === 'inverter') return ((x) => x && { de: dono, pecas: x.pecas })(casaDe(dono, (o) => (o.itens?.length ?? 0) - 1 - n));
  if (nome === 'concatenar') {
    const v = variavel(p, dono);
    const antes = ehRef(v) ? (p.montao[String(v.ref)]?.itens?.length ?? -1) : -1;
    if (antes < 0 || !/^[\p{L}_][\p{L}\d_]*$/u.test(args)) return null;
    const quem = n < antes ? dono : args;
    return ((x) => x && { de: quem, pecas: x.pecas })(casaDe(quem, (o) => (n - (n < antes ? 0 : antes) < (o.itens?.length ?? 0) ? n - (n < antes ? 0 : antes) : -1)));
  }
  const chave = textoPronto(/^(?:[^,()]|\([^()]*\))*/.exec(args)![0].trim(), p);
  return chave === null ? null : ((x) => x && { de: `${dono}[${chave}]`, pecas: x.pecas })(casaDe(dono, (o) => o.entradas?.findIndex(([c]) => resumo(c, p.montao) === chave) ?? -1));
}

/** O valor de uma chave escrita no código: um nome, um valor ou textos emendados com `+`. */
function textoPronto(t: string, p: Passo): string | null {
  const xs = t.split(/\s+\+\s+/).map((y) => {
    const x = /^texto\((.*)\)$/.exec(y)?.[1] ?? y;
    const nome = /^[\p{L}_][\p{L}\d_]*$/u.exec(x)?.[0];
    const v = nome ? variavel(p, nome) : undefined;
    return nome ? (v && !ehRef(v) ? (v.texto ?? null) : null) : /^("[^"]*"|-?\d+)$/.test(x) ? x : null;
  });
  if (xs.some((x) => x === null)) return null;
  if (xs.length === 1) return xs[0];
  return xs.some((x) => x![0] === '"') ? `"${xs.map((x) => x!.replace(/^["`]|["`]$/g, '')).join('')}"` : null;
}

/** Onde fecha a primeira chave aberta depois de `ini`. */
function fimDasChaves(t: string, ini: number): number {
  let fundo = 0;
  let aspas = false;
  let i = ini;
  for (; i < t.length; i++) {
    if (t[i] === '"') aspas = !aspas;
    if (aspas) continue;
    if (t[i] === '{') fundo++;
    else if (t[i] === '}' && --fundo <= 0) break;
  }
  return i;
}

/** Um objeto que a linha comparou ou passou adiante aparece pelo que diz qual é: `Lia`, e não `dele`. */
function nomearObjetos(c: Conta, p: Passo) {
  const um = (o: OperandoLido | undefined) => {
    if (!o) return;
    if (ehObjeto(o.valor) && o.quem === undefined) {
      const [nome, ...campos] = o.texto.replace(/[!?]/g, '').split('.');
      let v = variavel(p, nome);
      for (const x of campos) v = ehRef(v) ? p.montao[String(v.ref)]?.campos?.[x] : undefined;
      // `itens[i].produto`: o valor traz o número do objeto
      const numero = / #(\d+)>$/.exec(o.valor)?.[1];
      if (!ehRef(v) && numero && o.valor.startsWith(`<${p.montao[numero]?.classe} #`)) v = { ref: Number(numero) };
      const classe = ehRef(v) ? p.montao[String(v.ref)]?.classe : undefined;
      if (classe) {
        const quem = literal(v, p);
        const diz = quem !== classe ? quem : pelosCampos(v!.ref!, p);
        if (diz) o.quem = diz;
      }
    }
    if (o.conta) [o.conta.esq, o.conta.dir].forEach(um);
  };
  for (const q of c.perguntas ?? []) [q.esq, q.dir, ...(q.args ?? [])].forEach(um);
}

/** A conta que a linha faz por último, com os dois lados, ou a comparação, quando ela é a única. */
function contaDe(c: Conta, p: Passo, pecas: Record<string, number[]>) {
  const { partes } = c;
  const inteira = partes[partes.length - 1];
  // o que dois objetos somam é outro objeto: quem mostra é a chamada do operador
  if (!inteira || ehObjeto(inteira.valor)) return null;
  const lado = (texto: string, valor: string): Operando => ({ valor, nome: texto, de: origem(texto, p, partes, pecas) });
  const cabe = (esq: string, dir: string) => esq.length + dir.length + inteira.valor.length <= CABE;
  // o núcleo leu a linha pela árvore dela
  const q = c.perguntas?.length === 1 ? c.perguntas[0] : undefined;
  const raiz = q?.op ? { esq: q.esq!, op: q.op, dir: q.dir!, compara: true } : c.calculos?.[c.calculos.length - 1]?.conta ? { ...c.calculos[c.calculos.length - 1].conta!, compara: false } : null;
  if (raiz && (raiz.compara || c.calculos![c.calculos!.length - 1].texto === inteira.texto)) {
    const u = raiz.compara ? undefined : contasDe(c.calculos![c.calculos!.length - 1], () => null).linhas.at(-1);
    const [esq, dir] = u ? [u.esq!.valor, u.dir!.valor] : [mostrar(raiz.esq), mostrar(raiz.dir)];
    if (!cabe(esq, dir)) return null;
    const valor = raiz.compara ? (q!.sim ? 'verdadeiro' : 'falso') : inteira.valor;
    return { compara: raiz.compara, conta: { esq: lado(raiz.esq.texto, esq), op: raiz.op, dir: lado(raiz.dir.texto, dir), valor } };
  }
  const a = dividir(inteira.texto);
  const b = dividir(inteira.com || inteira.texto);
  if (!a || !b || a.op !== b.op) return null;
  const valor = (com: string, texto: string) => {
    const v = partes.find((x) => x.texto === texto)?.valor ?? com;
    // dois objetos se comparam pelo nome de quem os segura
    return ehObjeto(v) ? texto : v;
  };
  const [esq, dir] = [valor(b.esq, a.esq), valor(b.dir, a.dir)];
  if (!cabe(esq, dir)) return null;
  return { compara: a.compara, conta: { esq: lado(a.esq, esq), op: a.op, dir: lado(a.dir, dir), valor: inteira.valor } };
}

/** Os valores de um vetor do montão. */
const itens = (p: Passo, id: number) => p.montao[String(id)]?.itens;

const variavelViva = (p: Passo, nome: string) => variaveisVivas(p).find((x) => x.nome === nome)?.valor;

/**
 * Três passos seguidos que formam uma troca: `x = v[p]`, `v[p] = v[q]`,
 * `v[q] = x`. Quem diz são as leituras e escritas gravadas e os valores.
 */
function trocaEm(ps: Passo[], k: number): Troca | null {
  const [a, b, c, d] = [ps[k], ps[k + 1], ps[k + 2], ps[k + 3]];
  if (!d || [b, c, d].some((x) => x.quadros.length !== a.quadros.length)) return null;
  const uma = (xs?: number[][]) => (xs && xs.length === 1 && xs[0].length === 2 && xs[0][0] === xs[0][1] ? xs[0][0] : null);
  for (const g of b.desenhos) {
    if (g.forma !== 'vetor') continue;
    const p = uma(g.marcas?.lidas);
    const m2 = c.desenhos.find((x) => x.id === g.id)?.marcas;
    const m3 = d.desenhos.find((x) => x.id === g.id)?.marcas;
    const q = uma(m2?.lidas);
    if (p === null || q === null || p === q || uma(m2?.escritas) !== p || uma(m3?.escritas) !== q) continue;
    const [v0, v3] = [itens(a, g.id), itens(d, g.id)];
    if (!v0 || !v3 || !mesmo(v0[p], v3[q]) || !mesmo(v0[q], v3[p])) continue;
    const novo = variaveisDe(b).find((x) => mesmo(x.valor, v0[p]) && !mesmo(variavelViva(a, x.nome), x.valor));
    if (novo) return { id: g.id, p, q, nome: novo.nome, fase: 1 };
  }
  return null;
}

const umaCasa = (xs?: number[][]) => (xs && xs.length === 1 && xs[0].length === 2 && xs[0][0] === xs[0][1] ? xs[0][0] : null);
/** `v[p] = v[q]`, `v[q] = pivo`, com o valor de `v[p]` guardado em `pivo` há mais tempo. */
function trocaGuardada(ps: Passo[], k: number, linha: string): Troca | null {
  const [a, b, c] = [ps[k], ps[k + 1], ps[k + 2]];
  if (!c || b.quadros.length !== a.quadros.length || c.quadros.length !== a.quadros.length) return null;
  for (const g of b.desenhos) {
    if (g.forma !== 'vetor') continue;
    const [p, q] = [umaCasa(g.marcas?.escritas), umaCasa(g.marcas?.lidas)];
    if (p === null || q === null || p === q) continue;
    const m = c.desenhos.find((x) => x.id === g.id)?.marcas;
    const [v0, v2] = [itens(a, g.id), itens(c, g.id)];
    if (umaCasa(m?.escritas) !== q || m?.lidas.length || !v0 || !v2 || mesmo(v0[p], v0[q]) || !mesmo(v0[p], v2[q]) || !mesmo(v0[q], v2[p])) continue;
    const nome = /=\s*([\p{L}_][\p{L}\d_]*)\s*;?\s*$/u.exec(linha)?.[1];
    if (nome && mesmo(variavel(a, nome), v0[p])) return { id: g.id, p, q, nome, fase: 1 };
  }
  return null;
}
/** `x = v[p]`, `v[p] = v[p]`, `v[p] = x`: a casa troca com ela mesma. */
function trocaParada(ps: Passo[], k: number): { id: number; p: number } | null {
  const [a, b, c, d] = [ps[k], ps[k + 1], ps[k + 2], ps[k + 3]];
  if (!d || [b, c, d].some((x) => x.quadros.length !== a.quadros.length)) return null;
  for (const g of b.desenhos) {
    if (g.forma !== 'vetor' || g.marcas?.escritas.length) continue;
    const p = umaCasa(g.marcas?.lidas);
    const [m2, m3] = [c, d].map((x) => x.desenhos.find((y) => y.id === g.id)?.marcas);
    if (p !== null && umaCasa(m2?.lidas) === p && umaCasa(m2?.escritas) === p && umaCasa(m3?.escritas) === p && variaveisDe(b).some((x) => mesmo(x.valor, itens(a, g.id)?.[p]) && !mesmo(variavelViva(a, x.nome), x.valor))) return { id: g.id, p };
  }
  return null;
}

/** Uma troca numa linha só: `v[p], v[q] = v[q], v[p]`. */
function permutaEm(a: Passo, b: Passo): { id: number; p: number; q: number; nome: string } | null {
  for (const g of b.desenhos) {
    const e = g.marcas?.escritas;
    if (g.forma !== 'vetor' || g.espera || !e) continue;
    const xs = e.flatMap(([x, y]) => (y - x > 2 ? [] : Array.from({ length: y - x + 1 }, (_, i) => x + i)));
    const [v0, v1] = [itens(a, g.id), itens(b, g.id)];
    if (xs.length !== 2 || !v0 || !v1 || v0 === v1) continue;
    const [p, q] = xs;
    if (mesmo(v0[p], v1[q]) && mesmo(v0[q], v1[p]) && !mesmo(v0[p], v0[q])) return { id: g.id, p, q, nome: g.nomes[0] };
  }
  return null;
}

/** Os textos que não são código: `"a(b"`. */
const TEXTO_OU_NOME = /"[^"]*"|`[^`]*`|[\p{L}_][\p{L}\d_]*(?!\s*[\p{L}\d_(.])/gu;

/**
 * A linha inteira, com o lado escolhido no lugar de cada `se c { a } senao { b }`: é o que tem a
 * chamada a `funcao`. Nulo quando os dois lados a têm, ou quando a expressão continua na linha de baixo.
 */
function ladoEscolhido(linha: string, de: number, funcao: string): string | null {
  let t = linha.slice(de);
  const fecha = (i: number, abre: string, f: string) => {
    let [fundo, aspas] = [0, ''];
    for (; i < t.length; i++) {
      if (aspas) aspas = t[i] === aspas ? '' : aspas;
      else if (/["`]/.test(t[i])) aspas = t[i];
      else if (t[i] === abre) fundo++;
      else if (t[i] === f && --fundo === 0) return i;
    }
    return -1;
  };
  const tem = (x: string) => escritosEm(x, funcao).length > 0;
  for (let n = 0; n < 6; n++) {
    const m = /(^|[=(,+*/[\-]\s*|\bretorna\s+|\bsenao\s*\{\s*)se\s/.exec(t);
    if (!m) return t.replace(/;.*$/, '').trim();
    const ini = m.index + m[1].length;
    const a = t.indexOf('{', ini);
    const fa = a < 0 ? -1 : fecha(a, '{', '}');
    const meio = fa < 0 ? null : /^\s*senao\s*/.exec(t.slice(fa + 1));
    if (!meio) return null;
    const b = fa + 1 + meio[0].length;
    // `senao se d { x } senao { y }`: o lado de baixo é outra escolha, que vai até o fim dela
    let fim = b;
    if (t[b] !== '{') {
      for (let p = b; ; ) {
        const fp = fecha(t.indexOf('{', p), '{', '}');
        if (fp < 0) return null;
        fim = fp;
        const mais = /^\s*senao\s*/.exec(t.slice(fp + 1));
        if (!mais) break;
        p = fp + 1 + mais[0].length;
      }
    } else fim = fecha(b, '{', '}');
    if (fim < 0) return null;
    const [pergunta, x, y] = [t.slice(ini, a), t.slice(a + 1, fa).trim(), t[b] === '{' ? t.slice(b + 1, fim).trim() : t.slice(b, fim + 1)];
    if (tem(pergunta) || tem(x) === tem(y)) return null;
    t = t.slice(0, ini) + (tem(x) ? x : y) + t.slice(fim + 1);
  }
  return null;
}

/** `para cada v em xs { m = junta(m, v); }`: de uma linha com o bloco dentro, só a instrução que chama. */
function instrucaoCom(t: string, funcao: string): string {
  if (!/^(para|enquanto|se|senao)\b/.test(t)) return t;
  const m = new RegExp(`(?:^|[^\\p{L}\\d_])${literalmente(funcao)}\\(`, 'u').exec(t);
  if (!m) return t;
  const la = m.index + 1;
  let [de, ate, aspas] = [-1, t.length, ''];
  const abertas: number[] = [];
  for (let i = 0; i < t.length; i++) {
    if (aspas) aspas = t[i] === aspas ? '' : aspas;
    else if (/["`]/.test(t[i])) aspas = t[i];
    else if (t[i] === '{') abertas.push(i);
    else if (t[i] === '}' || t[i] === ';') {
      if (i > la) {
        ate = i;
        break;
      }
      if (t[i] === '}') abertas.pop();
      de = i;
    }
    if (i === la) de = abertas.length ? Math.max(de, abertas[abertas.length - 1]) : -1;
  }
  return de < 0 ? t : t.slice(de + 1, ate).trim();
}

/** A expressão `t` com os valores no lugar dos nomes e um vão no lugar da primeira chamada a `funcao`. */
function abrirVao(t: string, funcao: string, p: Passo): { antes: string; vao: string } {
  const m = new RegExp(`(?:^|[^\\p{L}\\d_.!?])((?:[\\p{L}\\d_!?]+\\.)*${literalmente(funcao)}\\()`, 'u').exec(t);
  if (!m) return { antes: '\u0000', vao: VAO };
  let i = m.index + m[0].length;
  const comeca = i - m[1].length;
  for (let [fundo, aspas] = [1, '']; i < t.length && fundo; i++) {
    if (aspas) aspas = t[i] === aspas ? '' : aspas;
    else if (/["`]/.test(t[i])) aspas = t[i];
    else fundo += t[i] === '(' ? 1 : t[i] === ')' ? -1 : 0;
  }
  const trocar = (s: string) =>
    s.replace(/\b([\p{L}_][\p{L}\d_]*)[!?]?\.([\p{L}_][\p{L}\d_]*)\b(?!\s*\()/gu, (n, v, campo) => {
      const x = variavel(p, v);
      const c = ehRef(x) ? p.montao[String(x.ref)]?.campos?.[campo] : undefined;
      return c && !ehRef(c) && c.tipo !== 'nulo' ? c.texto! : n;
    }).replace(TEXTO_OU_NOME, (n) => {
      const v = /^["`]/.test(n) ? undefined : variavel(p, n);
      return v && !ehRef(v) ? v.texto! : n;
    });
  // `▢ + texto(9 % 2)` já se lê `▢ + "1"`
  const pronto = (s: string) => s.replace(/(^|[^\p{L}\d_.])texto\((\d{1,6})(?: ([%+*]) (\d{1,6}))?\)/gu, (tudo, antes: string, x: string, op?: string, y?: string) => (op === '%' && !Number(y) ? tudo : `${antes}"${!op ? x : op === '%' ? Number(x) % Number(y) : op === '+' ? Number(x) + Number(y) : Number(x) * Number(y)}"`));
  const [a, z] = [trocar(t.slice(0, comeca)), pronto(trocar(t.slice(i)))];
  // `x = f(3)`: quem recebe é o nome, e não o valor que ele tinha
  // (e o nome que o `para` dá a cada item também não é o valor que o item de antes tinha)
  const [guarda] = /^para\s+(?:cada\s+)?(?:\([^()]*\)|[\p{L}_][\p{L}\d_]*)\s+em\s+/u.exec(t.slice(0, comeca)) ?? /^(?:(?:var|const)\s+)?[\p{L}_](?:[^=<>"'(]*?[^=<>"'(!+*/%-])?=(?!=)\s*/u.exec(t.slice(0, comeca)) ?? [''];
  const nome = guarda.replace(/^(var|const)\s+/, '').replace(/\s*:[^=]*=/, ' =');
  const so = guarda ? `${nome}${trocar(t.slice(guarda.length, comeca))}` : a;
  return { antes: `${so}\u0000${z}`, vao: `${so}${VAO}${z}` };
}

/** Uma conta aberta em até `n` letras, sem perder o vão de vista. */
const comOVao = (t: string, n: number) => {
  const i = t.indexOf(VAO);
  return t.length <= n || i < n - 2 ? cortar(t, n) : cortar(`…${t.slice(Math.min(i - 8, t.length - n + 1))}`, n);
};

/** Outra resposta possível, que não seja a certa: valores que estão na tela. */
function alternativas(certa: string, outras: string[]): { opcoes: string[]; certa: number } | null {
  const o = [...new Set(outras.filter((x) => x && x !== 'NaN' && x !== certa))].slice(0, 2);
  if (!o.length) return null;
  const todas = [certa, ...o].sort((a, b) => Number(a) - Number(b) || a.localeCompare(b));
  return { opcoes: todas, certa: todas.indexOf(certa) };
}

const nomeDe = (p: Passo, v: Valor) => variaveisDe(p).find((x) => mesmo(x.valor, v))?.nome;
/** Uma lista de nós ligados numa chamada, pelos valores dela: `26 → 9 → 4`. */
const emFila = (id: number, p: Passo): string | null => {
  const c = p.montao[String(id)];
  const liga = Object.entries(c?.campos ?? {}).filter(([, v]) => v.tipo === 'nulo' || (ehRef(v) && p.montao[String(v.ref)]?.classe === c!.classe));
  if (liga.length !== 1 || Object.values(c!.campos!).some((v) => ehRef(v) && v !== liga[0][1])) return null;
  const [xs, vistos] = [[] as string[], new Set<number>()];
  for (let v: Valor | undefined = { ref: id }; ehRef(v) && xs.length < 4; v = p.montao[String(v.ref)]?.campos?.[liga[0][0]]) {
    if (vistos.has(v.ref)) return null;
    vistos.add(v.ref);
    xs.push(cortar(literal(v, p), 8));
  }
  return xs.length < 2 || xs.some((x) => x === c!.classe || x === '""') ? null : `${xs.slice(0, 3).join(' → ')}${xs.length > 3 ? ' → …' : ''}`;
};
/** Numa função que se chama, um objeto vai pelo que diz qual é: `No 30`, e não `no` em todo andar. Nulo quando nada nele diz. */
const identidade = (id: number, p: Passo): string | null => {
  const quem = literal({ ref: id }, p);
  const classe = p.montao[String(id)]?.classe;
  const comTexto = Object.values(p.montao[String(id)]?.campos ?? {}).some((x) => x.texto === '""');
  if (quem === RAIZ && !comTexto) return RAIZ;
  if (quem === '""' || quem === RAIZ) return semTexto(id, p) === semDono(classe) ? null : semTexto(id, p);
  if (quem === semDono(classe)) {
    // uma página de árvore se chama pelas chaves que guarda: `Pagina [30, 50]`
    const chaves = Object.values(p.montao[String(id)]?.campos ?? {}).map((v) => (ehRef(v) ? p.montao[String(v.ref)]?.itens : undefined)).find((xs) => xs?.length && xs.length < 5 && xs.every((x) => !ehRef(x) && x.tipo !== 'nulo'));
    return chaves ? `${quem} [${chaves.map((x) => x.texto).join(', ')}]` : null;
  }
  // dois com o mesmo valor: os outros campos dizem qual dos dois é
  const outro = Object.entries(p.montao).some(([o, c]) => c.classe === classe && Number(o) !== id && literal({ ref: Number(o) }, p) === quem);
  const inteiro = outro ? pelosCampos(id, p) : null;
  return inteiro && /,/.test(inteiro) && inteiro.length <= 22 ? inteiro : falar({ ref: id }, p);
};
/** Um objeto sem nome de variável, no meio de outros da mesma classe: `Data(7, 9)`, `Leitor "Iara"`. Nulo quando a classe já basta. */
const entreVarios = (id: number, p: Passo, escrita?: string): string | null => {
  const classe = p.montao[String(id)]?.classe;
  // um método herdado: quem diz qual versão roda é a classe em que ele está escrito
  if (!classe || classe !== escrita || !Object.entries(p.montao).some(([o, c]) => c.classe === classe && Number(o) !== id)) return null;
  const quem = falar({ ref: id }, p);
  return /["(]/.test(quem) && quem.length <= 26 ? quem : null;
};
/** O que está escrito entre os parênteses de cada chamada a `nome` na linha. */
function escritosEm(linha: string, nome: string): { dono: string; args: string[] }[] {
  const saem: { dono: string; args: string[] }[] = [];
  for (const m of linha.matchAll(new RegExp(`((?:[\\p{L}_][\\p{L}\\d_]*(?:\\[[^\\]]*\\])?[!?]?\\.)*)${literalmente(nome)}\\(`, 'gu'))) {
    if (/[\p{L}\d_]/u.test(linha[m.index - 1] ?? '')) continue;
    const args = [''];
    let [fundo, aspas] = [1, false];
    for (let i = m.index + m[0].length; i < linha.length && fundo; i++) {
      const c = linha[i];
      if (c === '"') aspas = !aspas;
      else if (!aspas && /[([{]/.test(c)) fundo++;
      else if (!aspas && /[)\]}]/.test(c)) fundo--;
      if (!fundo) break;
      if (c === ',' && fundo === 1 && !aspas) args.push('');
      else args[args.length - 1] += c;
    }
    saem.push({ dono: m[1].replace(/[!?]?\.$/, ''), args: args.map((x) => x.trim().replace(/!/g, '')) });
  }
  return saem;
}
/** O que se passou a uma função: o nome que está escrito na chamada, ou o valor. */
const argumento = (v: Variavel, fora: Passo, p: Passo, seChama: boolean, escrito?: string) => {
  const o = p.montao[String(v.valor.ref)];
  const nome = nomeDe(fora, v.valor);
  const eNome = !!escrito && /^[\p{L}_][\p{L}\d_]*$/u.test(escrito);
  // a função escrita ali mesmo atende pelo nome do parâmetro: a caixa dele mostra o que ela faz
  if (o?.tipo === 'funcao' || o?.curto) return cortar(eNome ? escrito! : (nome ?? (o.nome && o.nome !== 'anônima' ? o.nome : v.nome)), 14);
  if (!o?.classe) {
    // `f(v)` e `f(isto.itens)` vão pelo nome; `f(ordena(v))` e `f(v[0..3])`, pelo que tem dentro
    const escritoNome = escrito === undefined ? nome : /^(?:[\p{L}_][\p{L}\d_]*\.)*([\p{L}_][\p{L}\d_]*)$/u.exec(escrito)?.[1];
    return escritoNome ? cortar(escritoNome, 14) : encurtar(falar(v.valor, p), 16);
  }
  if (!seChama && eNome) return cortar(escrito!, 14);
  // a função que produz aos poucos continua a mesma enquanto anda: o que ela já guardou não é o nome dela
  if (/\(\)$/.test(o.classe)) return cortar(escrito && escrito.length <= 22 ? escrito : o.classe, 22);
  const fila = seChama ? emFila(v.valor.ref!, p) : null;
  if (fila) return fila;
  const quem = identidade(v.valor.ref!, p);
  // um nome próprio já basta: `visitar("loja")`
  if (quem && /^["`](?!["`]$)/.test(literal(v.valor, p))) return cortar(literal(v.valor, p), 16);
  return cortar(quem ?? (escrito && escrito.length <= 14 ? escrito : (nome ?? falar(v.valor, p))), 22);
};

/** Um vetor com poucos valores simples, que cabe escrito no nome da chamada. */
const curtoSoDela = (p: Passo, v: Valor) => {
  const o = ehRef(v) ? p.montao[String(v.ref)] : undefined;
  return o?.tipo === 'vetor' && !!o.itens && o.itens.length < 7 && o.itens.every((x) => !ehRef(x)) && o.itens.reduce((n, x) => n + (x.texto ?? '').length + 2, 0) <= 26;
};
/** `saldo 30.0`, `n = 3`: as variáveis simples de uma função, para o andar dela. */
const resumoDoQuadro = (vs: { nome: string; valor: Valor }[]) =>
  vs.filter((v) => !ehRef(v.valor) && v.nome !== 'isto' && v.valor.tipo !== 'nulo').slice(0, 3).map((v) => `${v.nome} = ${cortar(v.valor.texto!, 12)}`).join('  ');

export function acontecimentos(r: Rastro): Acontecimento[] {
  const ps = passosCrus(r);
  const de = linhasDe(r);
  const saida: Acontecimento[] = [];
  if (!ps.length) return saida;

  /** A classe em que o método está escrito: numa herança, é ela que diz qual versão roda. */
  const classesDe = new Map<string, (string | undefined)[]>();
  const classeNaLinha = (arquivo: string | undefined, linha: number): string | undefined => {
    let cs = classesDe.get(arquivo ?? '');
    if (!cs) {
      let fundo = 0;
      let dentro: { nome: string; fundo: number } | null = null;
      cs = de(arquivo).map((l) => {
        const t = l.replace(/"[^"]*"|\/\/.*$/g, '');
        const nome = /\bclasse\s+(?:(?:abstrata|selada|final)\s+(?=[\p{L}_]))?([\p{L}_][\p{L}\d_]*)/u.exec(t)?.[1];
        if (nome && !dentro) dentro = { nome, fundo };
        const daqui = dentro?.nome;
        fundo += (t.match(/\{/g)?.length ?? 0) - (t.match(/\}/g)?.length ?? 0);
        if (dentro && fundo <= dentro.fundo && (!nome || t.includes('}'))) dentro = null;
        return daqui;
      });
      classesDe.set(arquivo ?? '', cs);
    }
    return cs[linha - 1];
  };
  /** `obter temperatura`: lida sem parênteses, como um campo. */
  const ehPropriedade = (linha: string, nome: string) => new RegExp(`\\.${literalmente(nome)}(?![\\p{L}\\d_]|\\s*\\()`, 'u').test(linha) && !new RegExp(`(?:^|[^\\p{L}\\d_])${literalmente(nome)}\\s*\\(`, 'u').test(linha);
  const entregam = new Map<string, string[] | null>();
  /** O que recebe a função que entrega valores aos poucos, com `produzir`; nulo para as outras. */
  const geradora = (p: Passo, nome: string): string[] | null => {
    const chave = `${p.arquivo}:${nome}`;
    let recebe = entregam.get(chave);
    if (recebe === undefined) {
      const t = de(p.arquivo).join('\n');
      const ini = t.includes('produzir') ? t.search(new RegExp(`(^|\\s)${literalmente(nome)}\\s*\\([^)]*\\)[^{;=]*\\{`, 'u')) : -1;
      const corpo = ini < 0 ? '' : t.slice(ini, fimDasChaves(t, ini));
      recebe = /\bproduzir\b/.test(corpo) ? (/\(([^)]*)\)/.exec(corpo)?.[1] ?? '').split(',').map((x) => x.split(':')[0].trim()).filter(Boolean) : null;
      entregam.set(chave, recebe);
    }
    return recebe;
  };

  const seChamam = new Map<string, { sozinha: boolean; porOutro: boolean }>();
  /** A função se chama de dentro dela mesma? E, sendo um método, por outro objeto: `isto.esq.soma()`? */
  const recursao = (p: Passo, nome: string) => {
    const chave = `${p.arquivo}:${nome}`;
    let r = seChamam.get(chave);
    if (!r) {
      const t = de(p.arquivo).join('\n');
      const corpos = /^[\p{L}_][\p{L}\d_]*$/u.test(nome) ? [...t.matchAll(new RegExp(`^[ \\t]*(?!(?:se|senao|enquanto|para|retorna|ate|escolha)\\b)(?:[\\p{L}_@][\\p{L}\\d_]*[ \\t]+)*${nome}\\s*\\([^\\n]*\\{`, 'gmu'))].map((m) => t.slice(m.index + m[0].length, fimDasChaves(t, m.index))) : [];
      const donos = corpos.flatMap((c) => c.split('\n').flatMap((l) => escritosEm(l, nome).map((x) => x.dono)));
      seChamam.set(chave, (r = { sozinha: donos.length > 0, porOutro: donos.some((d) => d && !/^(isto|super)$/.test(d)) }));
    }
    return r;
  };

  /** O método está escrito em mais de uma classe? Aí o nome sozinho não diz qual versão roda. */
  const varias = new Map<string, boolean>();
  const emVarias = (arquivo: string | undefined, metodo: string): boolean => {
    const chave = `${arquivo} ${metodo}`;
    let r = varias.get(chave);
    if (r === undefined) {
      const escreve = new RegExp(`(?:^|[{};]|\\s)${literalmente(metodo)}\\s*\\([^()]*\\)\\s*(?::[^{};]*)?\\{`, 'u');
      const classes = de(arquivo).flatMap((l, i) => (escreve.test(l) && !/^\s*(se|enquanto|para|senao)\b/.test(l) ? [classeNaLinha(arquivo, i + 1)] : []));
      varias.set(chave, (r = new Set(classes.filter(Boolean)).size > 1));
    }
    return r;
  };
  /** O que ainda roda da função depois da linha de uma chamada: do fim dela até o fim da função, e o laço inteiro quando ela está num. */
  const restos = new Map<string, string>();
  const depoisDe = (arquivo: string | undefined, linha: number): string => {
    const chave = `${arquivo}:${linha}`;
    let r = restos.get(chave);
    if (r === undefined) {
      const ls = de(arquivo).map((l) => l.replace(/\/\/.*$/, ''));
      const chavesDe = (l: string) => [...l.replace(/"[^"]*"/g, '')].filter((c) => c === '{' || c === '}');
      const nome = /([\p{L}_][\p{L}\d_]*)\s*(?:<[^>]*>)?\([^{]*\)[^{]*\{/u;
      const abreFuncao = (l: string) => /\bfuncao\b/.test(l) || (!!nome.exec(l) && !/^\s*(?:\}\s*)?(?:se|senao|enquanto|para|escolha|caso|faz)\b/.test(l));
      const daqui = chavesDe(ls[linha - 1] ?? '');
      const fecham = daqui.findIndex((c) => c === '{') < 0 ? daqui.length : daqui.indexOf('{');
      // quantos `}` ainda procuram o `{` deles, e quantos blocos estão abertos em volta da linha
      let [ini, falta, abertos] = [linha, fecham, 0];
      for (let i = linha - 2; i >= 0 && !abreFuncao(ls[linha - 1] ?? ''); i--) {
        let abriu = false;
        for (const c of chavesDe(ls[i]).reverse()) if (c === '}') falta++; else if (falta) falta--; else abriu = !!++abertos;
        if (!abriu) continue;
        if (abreFuncao(ls[i])) break;
        if (/^\s*(?:enquanto|para|faz)\b/.test(ls[i])) ini = i;
      }
      let fundo = abertos + fecham + daqui.reduce((n, c) => n + (c === '{' ? 1 : -1), 0);
      const saem: string[] = [];
      for (let i = linha; i < ls.length && fundo > 0; i++) {
        for (const c of chavesDe(ls[i])) fundo += c === '{' ? 1 : -1;
        saem.push(ls[i]);
      }
      restos.set(chave, (r = [...ls.slice(ini, linha), ...saem].join('\n')));
    }
    return r;
  };
  const usaEm = (texto: string, nome: string) => new RegExp(`(?:^|[^\\p{L}\\d_.])${literalmente(nome)}(?![\\p{L}\\d_]|\\s*=(?!=))`, 'u').test(texto);

  // `ordena(a)` chama `ordena(a)`: quando cada chamada recebe um vetor pequeno só dela, o que há nele é que diz qual é qual
  const peloQueTem = new Set<string>();
  for (const p of ps) {
    const [q, quem] = [p.quadros[p.quadros.length - 1], p.quadros[p.quadros.length - 2]];
    if (p.quadros.length < 3 || q.funcao !== quem.funcao || q.funcao === 'anônima' || peloQueTem.has(q.funcao)) continue;
    const [eu, ela] = [recebidas(q), recebidas(quem)];
    if (eu.some((v, i) => v.nome !== 'isto' && !ehRef(v.valor) && v.valor.texto !== ela[i]?.valor.texto)) continue;
    if (eu.some((v, i) => curtoSoDela(p, v.valor) && ehRef(ela[i]?.valor) && ela[i].valor.ref !== v.valor.ref)) peloQueTem.add(q.funcao);
  }
  const tituloDe = (p: Passo, i: number, params?: Variavel[]) => {
    const q = p.quadros[i];
    const isto = q.variaveis.find((v) => v.nome === 'isto')?.valor;
    const fora = i > 0 ? { ...p, quadros: p.quadros.slice(0, i) } : p;
    const dono = ehRef(isto) ? nomeDe(fora, isto) : undefined;
    const aosPoucos = geradora(p, q.funcao);
    const nome = q.funcao === 'anônima' ? nomeDaChamada(p, i) : q.funcao;
    const deCima = i ? p.quadros[i - 1] : undefined;
    const chamadas = deCima ? escritosEm(de(p.arquivo)[deCima.linha - 1] || '', nome.replace(/^.*\./, '')) : [];
    const { sozinha, porOutro } = recursao(p, nome);
    const args = (params || []).filter((v) => v.nome !== 'isto' && (!aosPoucos || aosPoucos.includes(v.nome))).map((v, n) => {
      if (!ehRef(v.valor)) return cortar(v.valor.texto!, 14);
      if (i > 1 && peloQueTem.has(q.funcao) && curtoSoDela(p, v.valor)) return encurtar(falar(v.valor, p), 26);
      // com duas chamadas na linha, só vale o que as duas têm igual
      const escrito = chamadas.length && chamadas.every((c) => c.args[n] === chamadas[0].args[n]) ? chamadas[0].args[n] : undefined;
      return argumento(v, fora, p, sozinha, escrito);
    });
    if (/^novo /.test(nome)) return `${nome}(${params ? args.join(', ') : '…'})`;
    const operador = /^operador\s*(\S+)$/.exec(nome)?.[1];
    if (operador && params) {
      const dele = dono && dono !== 'isto' ? dono : ehRef(isto) ? falar(isto, p) : (dono ?? '');
      return args.length ? `${dele} ${operador} ${args[0]}` : `${operador}${dele}`;
    }
    // sem uma variável que diga de quem é, a classe diz qual versão do método está rodando
    const escrita = ehRef(isto) ? classeNaLinha(p.arquivo, q.linha) : undefined;
    const mesmoDono = ehRef(isto) && deCima?.variaveis.some((v) => v.nome === 'isto' && v.valor.ref === isto.ref);
    // num método que passa de um objeto para outro, o nome da variável seria o mesmo em todas as chamadas
    const doSuper = mesmoDono && deCima?.funcao === nome && !!escrita && new RegExp(`\\bsuper\\.${literalmente(nome)}\\s*\\(`, 'u').test(de(p.arquivo)[deCima.linha - 1] || '');
    if (doSuper) return `${escrita}.${nome}(${params ? args.join(', ') : '…'})`;
    const deQuem = !ehRef(isto) ? null : porOutro ? identidade(isto.ref, p) : dono || mesmoDono ? null : entreVarios(isto.ref, p, escrita);
    const quem = deQuem ?? (dono && dono !== 'isto' ? dono : mesmoDono && deCima?.funcao !== nome && !emVarias(p.arquivo, nome) && (!deCima!.linha || classeNaLinha(p.arquivo, deCima!.linha) === escrita) ? '' : (escrita ?? ''));
    const lida = !args.length && ehRef(isto) && deCima && ehPropriedade(de(p.arquivo)[deCima.linha - 1] || '', nome);
    return `${quem ? `${quem}.` : ''}${nome}${lida ? '' : `(${params ? args.join(', ') : '…'})`}`;
  };

  // um trecho do meio da execução já começa com as chamadas abertas
  let andares: Andar[] = ps[0].quadros.map((q, i) => (i ? { funcao: q.funcao, titulo: tituloDe(ps[0], i), texto: resumoDoQuadro(q.variaveis) } : { funcao: q.funcao, titulo: 'programa principal', texto: '' }));
  if (!andares.length) andares = [{ funcao: '', titulo: 'programa principal', texto: '' }];
  let pecas: Record<string, number[]> = {};
  let proxima = 0;
  let juntadas = new Set<string>();
  let caminho: number[] = [];
  let foco: string[] = [];
  let devolvidos: string[] = [];
  let troca = null as Troca | null;
  const repetiu = new Map<string, number>();
  const jaNasceCom = new Map<string, boolean>();
  /** `maior: inteiro = 0;` numa classe do arquivo. */
  const nasceCom = (arquivo: string | undefined, campo: string) => {
    const k = `${arquivo ?? ''}|${campo}`;
    if (!jaNasceCom.has(k)) jaNasceCom.set(k, de(arquivo).some((l) => new RegExp(`(?:^|\\s)${literalmente(campo)}\\s*:[^;=(){}]*=`, 'u').test(l) && !/^\s*(?:var|const)\b/.test(l)));
    return jaNasceCom.get(k)!;
  };
  const contagem = { compara: 0, troca: 0, chama: 0 };
  /** A última troca: em que vetores ela aconteceu, com quais posições e em que momento terminou. */
  let ultimaTroca = { ids: new Set<number>(), par: '', fim: -1 };
  /** `alturas` e `nomes` trocados nas mesmas duas posições, um logo depois do outro, são uma troca só. */
  const contarTroca = ({ id, p, q }: { id: number; p: number; q: number }) => {
    const par = [Math.min(p, q), Math.max(p, q)].join();
    const mesma = ultimaTroca.par === par && !ultimaTroca.ids.has(id) && saida.slice(ultimaTroca.fim).every((e) => e.tipo === 'troca');
    if (!mesma) contagem.troca++;
    ultimaTroca = { ids: new Set([...(mesma ? ultimaTroca.ids : []), id]), par, fim: saida.length };
  };
  /** Das comparações, as que usaram um valor guardado numa estrutura: são as que o algoritmo costuma contar. */
  const dosDados = new Map<string, number>();
  const contarComparacoes = (cs: Conta[]) => {
    for (const c of cs) {
      contagem.compara += c.comparacoes ?? 0;
      for (const [tipo, n] of Object.entries(c.dosDados ?? {})) dosDados.set(tipo, (dosDados.get(tipo) ?? 0) + n);
    }
  };
  /** De quem é a linha que está mudando as coisas, quando uma chamada acabou de voltar: a de quem recebe. */
  let recebe: { linha: number; trecho: [number, number] } | null = null;

  /** Cada posição ganha uma peça, que segue o valor quando ele muda de lugar. */
  /** As peças de antes deste passo: as que não estavam aqui são as que entraram. */
  let pecasAntes = pecas;
  const seguirPecas = (a: Passo | null, b: Passo) => {
    pecasAntes = pecas;
    for (const d of b.desenhos) {
      if (d.forma !== 'vetor' && d.forma !== 'tupla') continue;
      const v = itens(b, d.id);
      if (!v) continue;
      const velho = a && itens(a, d.id);
      const tem = pecas[d.id];
      if (tem && (velho === v || (troca && troca.id === d.id))) continue;
      // num vetor enorme a peça é a própria posição
      if (v.length > 400) {
        if (tem) pecas = { ...pecas, [d.id]: [] };
        continue;
      }
      const textos = (xs: Valor[]) => xs.map((x) => (ehRef(x) ? `#${x.ref}` : x.texto!));
      const novas = chavesDasCasas(textos(v), tem && velho && tem.length === velho.length ? { textos: textos(velho), chaves: tem } : null, () => proxima++);
      if (!tem || novas !== tem) pecas = { ...pecas, [d.id]: novas };
    }
  };
  seguirPecas(null, ps[0]);
  let estado: Estado = { passo: ps[0].cena ?? ps[0], andares, troca: null, pecas, juntadas, saida: r.comeca ? '' : ps[0].saida, devolvidos: [], caminho: [], foco: [] };

  /** O laço continuou sem parar para mostrar a pergunta: a volta começa no acontecimento seguinte. */
  let novaVolta = false;
  // o nó de uma lista de classes diferentes escreve também os números dele; na frase, basta o nome
  const comNumeros = new Map(ps.flatMap((p) => p.desenhos.flatMap((d) => (/^lista/.test(d.forma) ? (d.cena?.pecas ?? []) : []).flatMap((q) => (/^o\d+$/.test(q.chave ?? '') && q.texto?.includes('\n') ? [[q.texto, q.texto.split('\n')[0]] as const] : [])))));
  const semNumeros = (t: string) => { if (comNumeros.size) for (const [cheio, nome] of comNumeros) t = t.replaceAll(cheio, nome); return t; };
  /** A tabela que o `retorna` escreveu, quantas casas já estão prontas e o passo em que isso foi. */
  let naHora: { t: TabelaDevolvida; prontas: number; k: number } | null = null;
  const por = (k: number, tipo: Tipo, para: Estado, base: number, frase: [string, string], extra: Partial<Acontecimento> = {}) => {
    if (naHora) {
      if (naHora.k !== k) naHora = null;
      else {
        para = { ...para, passo: comTabela(para.passo, naHora.t, naHora.prontas) };
        const colunas = naHora.t.linhas[0].length;
        if (tipo === 'conta') frase = [`Casa [${Math.floor((naHora.prontas - 1) / colunas)}][${(naHora.prontas - 1) % colunas}] do resultado: ${frase[0].replace(/^Faz a conta\. $/, '')}`, frase[1]];
      }
    }
    frase = [limpar(semNumeros(frase[0])), limpar(semNumeros(frase[1]))];
    const p = ps[k];
    const trecho = pedaco(de(p.arquivo)[p.linha - 1] || '', p.coluna);
    // a primeira vez é devagar; o que se repete igual anda mais depressa
    const chave = `${p.arquivo}:${p.linha}:${p.coluna}:${tipo}:${extra.conta?.valor === 'verdadeiro' || extra.conta?.valor === 'falso' ? extra.conta.valor : ''}`;
    const n = repetiu.get(chave) || 0;
    repetiu.set(chave, n + 1);
    const novas = [...(extra.alvo?.pecas || []), ...(extra.usa || [])];
    if (!novas.length && extra.alvo?.variavel) novas.push(`var:${extra.alvo.variavel}`);
    // sem peça nenhuma em uso, a atenção vai para o objeto da linha: na chamada nova, o que ela recebeu
    const objeto = novas.length || tipo === 'fim' ? undefined : objetoDaLinha(para.passo, trecho.length && tipo !== 'chama' ? (de(p.arquivo)[p.linha - 1] || '').slice(...trecho) : '');
    if (objeto !== undefined) novas.push(`no:${objeto}`);
    if (novas.length) para = { ...para, foco: (foco = novas.slice(0, 12)) };
    const ler = Math.min(4200, (frase[0].length + frase[1].length) * 34 + 500);
    saida.push({ k, tipo, linha: p.linha, arquivo: p.arquivo, trecho, de: estado, para, frase, dura: Math.max(Math.max(base, ler) * 0.8 ** n, base * 0.45), marco: null, ...recebe, ...extra, ...(novaVolta || extra.marco === 'volta' || extra.volta ? { volta: true } : {}) });
    novaVolta = false;
    estado = para;
  };
  const em = (k: number, mais: Partial<Estado> = {}): Estado => {
    const vistos = ps[k].objetos?.passadas || [];
    if (vistos.length) caminho = vistos;
    return { passo: ps[k].cena ?? ps[k], andares, troca, pecas, juntadas, saida: ps[k].saida, devolvidos, caminho, foco, ...mais };
  };
  /** As perguntas de uma condição, como a execução respondeu. Falso quando a linha não perguntou nada. */
  const perguntar = (k: number, c: Conta, p: Passo, para: Estado, extra: Partial<Acontecimento> = {}): boolean => {
    const q = perguntado(c, (t) => origem(t, p, c.partes, pecas));
    if (!q) return false;
    const certa = q.sim ? 0 : 1;
    // `a.forca >= b.forca`, com `a` e `b` escritos na árvore só pelo nome: sem dizer de quem é cada número, ele não está em lugar nenhum da cena
    const cena = (p.cena ?? p).desenhos.filter((d) => d.doPrograma && d.cobre && !d.espera).flatMap((d) => d.cena!.pecas);
    const quem = (c.perguntas!.length === 1 ? [c.perguntas![0].esq, c.perguntas![0].dir] : []).map((o) => {
      const [, nome, campo] = /^([\p{L}_][\p{L}\d_]*)[!?]?\.([\p{L}_][\p{L}\d_]*)$/u.exec(o?.texto ?? '') ?? [];
      const v = nome && nome !== 'isto' ? variavel(p, nome) : undefined;
      const campos = ehRef(v) ? p.montao[String(v.ref)]?.campos : undefined;
      if (!campos?.[campo] || ehRef(campos[campo]) || !(p.cobertas ?? []).includes(v!.ref!) || cena.some((x) => x.chave === `o${v!.ref}`)) return null;
      const dele = nomeNaFrase(p, v!.ref!);
      return cena.some((x) => x.texto === dele) && dele !== campos[campo].texto ? `${semAspas(dele)} tem ${campo} ${campos[campo].texto}` : null;
    });
    const deQuem = quem.length === 2 && quem[0] && quem[1] && quem[0] !== quem[1] ? `${quem[0]} e ${quem[1]}. ` : '';
    // no `enquanto`, o sim já é a volta; no fim de um `repita`, ela começa na linha de cima
    if (c.papel === 'enquanto' && q.sim) extra = { ...extra, volta: true };
    const f = c.perguntas!.length === 1 && c.perguntas![0].op && !q.composta ? contaDe(c, p, pecas) : null;
    const nulo = !!f && [f.conta.esq, f.conta.dir].some((x) => x.valor === 'nulo');
    if (nulo) {
      // `enquanto atual != nulo` com objeto: só vale parar para olhar quando acaba
      if (q.sim === (f!.conta.op === '!=')) {
        novaVolta ||= !!extra.volta;
        return false;
      }
      por(k, 'compara', para, 1500, [`${q.ultima} `, `${q.sim ? 'Sim' : 'Não'}.${c.papel === 'enquanto' ? (q.sim ? ' Então o laço continua.' : ' Então o laço termina.') : ''}`], { conta: f!.conta, marco: 'comparação', ...extra });
      return true;
    }
    if (f) {
      // (a faixa e a frase dizem a mesma coisa: `12 % 2`, e não o resto já pronto)
      const { esq, dir } = q.linhas[0];
      const conta = { ...f.conta, esq: { ...f.conta.esq, valor: esq!.valor }, dir: { ...f.conta.dir, valor: dir!.valor } };
      const depois = q.depois || (extra.linha === undefined ? depoisDaComparacao(ps, k, q.sim, conta, de) : '');
      por(k, 'compara', para, deQuem ? 2100 : 1500, [`${deQuem}${q.ultima} `, `${q.sim ? 'Sim' : 'Não'}.${depois}`], { conta, marco: 'comparação', pergunta: { texto: q.ultima, opcoes: ['Sim', 'Não'], certa }, ...extra });
    } else por(k, 'decide', para, 1200 + 450 * (q.linhas.length - 1) + (deQuem ? 600 : 0), [`${deQuem}${q.frase[0]}`, q.frase[1]], { linhas: q.linhas, vale: q.sim, marco: 'comparação', pergunta: { texto: q.ultima, opcoes: ['Sim', 'Não'], certa }, ...extra });
    if (c.papel === 'faz' ? q.sim : c.papel === 'ate' && !q.sim) novaVolta = true;
    return true;
  };
  /** Umas linhas de conta, com os números. `alvo`: quem recebe o resultado da última. */
  const mostrarConta = (k: number, f: Feita, para: Estado, frase: (contas: string[]) => [string, string], extra: Partial<Acontecimento> = {}) => {
    const u = f.linhas[f.linhas.length - 1];
    por(k, 'conta', para, 1500 + 500 * (f.linhas.length - 1), frase(ultimasQueCabem(f.frases.map(([x]) => x))), { conta: contaDaLinha(u), ...(f.linhas.length > 1 || u.bits || u.chama ? { linhas: f.linhas } : {}), marco: 'conta', ...extra });
  };
  const emFrases = (xs: string[]): [string, string] => [xs.length > 1 ? `${xs.slice(0, -1).join(' ')} ` : / forma "/.test(xs[0]) ? 'Junta os textos. ' : 'Faz a conta. ', xs[xs.length - 1]];
  /** Em que linha do código está cada conta de uma instrução que ocupa mais de uma. */
  const emQueLinha = (c: Conta, quais: OperandoLido[]): number[] => {
    const t = de(c.arquivo);
    let [l, coluna] = [c.linha - 1, c.coluna - 1];
    return quais.map((o) => {
      const texto = o.texto.split('\n')[0];
      for (let i = l; i < Math.min(t.length, l + 40); i++) {
        const j = t[i].indexOf(texto, i === l ? coluna : 0);
        if (j < 0) continue;
        [l, coluna] = [i, j + texto.length];
        break;
      }
      return l + 1;
    });
  };
  /** As contas de uma linha abertas com os números, de dentro para fora: as que não cabem de uma vez vêm em etapas. */
  const calcular = (k: number, c: Conta, quais: OperandoLido[], p: Passo, para: Estado, extra: Partial<Acontecimento> = {}): boolean => {
    // `retorna [` com uma conta em cada linha de baixo: a linha à vista é a que está fazendo a conta
    const linhas = emQueLinha(c, quais);
    if (linhas.some((l) => l !== linhas[0] || l !== c.linha)) {
      const t = (l: number) => de(c.arquivo)[l - 1];
      return [...new Set(linhas)].map((l) => {
        const daqui = quais.filter((_, i) => linhas[i] === l);
        const onde = l === c.linha ? {} : { linha: l, trecho: [t(l).length - t(l).trimStart().length, t(l).trimEnd().length] as [number, number] };
        const etapas = emEtapas(daqui.map((o) => contasDe(o, (t) => origem(t, p, c.partes, pecas))));
        etapas.forEach((f) => mostrarConta(k, f, para, emFrases, { ...extra, ...onde }));
        return !!etapas.length;
      }).some(Boolean);
    }
    const etapas = emEtapas(quais.map((o) => contasDe(o, (t) => origem(t, p, c.partes, pecas))));
    etapas.forEach((f) => mostrarConta(k, f, para, emFrases, extra));
    return !!etapas.length;
  };
  /** O que uma conta devolveu, do jeito que se fala: `Fr(5, 6)`, `(2, 0, 1)`, `a função x => x + 3`. */
  const valorDito = (deu: string | undefined, fonte: string, a: Passo, b: Passo): string | undefined => {
    const v = /^[\p{L}_][\p{L}\d_]*$/u.test(fonte) ? variavel(a, fonte) : undefined;
    const funcao = (x: Valor) => (ehRef(x) && a.montao[String(x.ref)]?.tipo === 'funcao' ? `a função ${resumo(x, a.montao).replace(/^função\s*/, '')}` : null);
    if (v) return funcao(v) ?? falar(v, a);
    if (deu === undefined) return /^(-?[\d.]+|"[^"]*"|verdadeiro|falso|nulo)$/.test(fonte) ? fonte : undefined;
    if (deu === '<função anônima>') {
      // a que nada guarda (`compor(f, g)(10)`) não está na memória: quem diz o que ela faz é a linha
      const [, recebe, corpo] = /^\(?([^()]*)\)?\s*(?::[^=]*)?=>\s*([^{].*)$/.exec(fonte) ?? [];
      const nomes = recebe?.split(',').map((x) => x.split(':')[0].trim()) ?? [];
      // `[somador(1), somador(-4)]`: das que nasceram na linha, a que prendeu os valores desta chamada
      const novas = Object.entries(b.montao).flatMap(([id, c]) => (c.curto && !a.montao[id] ? [c.curto] : []));
      const presos = (t: string) => [...(/\(([^()]*)\)$/.exec(t)?.[1] ?? '').matchAll(/([\p{L}_][\p{L}\d_]*) = ([^,]+)/gu)];
      const nova = (novas.length > 1 ? novas.find((t) => presos(t).every(([, n, valor]) => variavel(a, n)?.texto === valor)) : novas[0]) ?? (corpo ? `${nomes.length === 1 && nomes[0] ? nomes[0] : `(${nomes.join(', ')})`} => ${corpo}` : undefined);
      return nova ? `a função ${nova}` : 'uma função';
    }
    return dito(comNome(deu, [b.cena ?? b, a.cena ?? a, b, a]).replace(/\b(nulo|verdadeiro|falso)\b/g, '$1'));
  };
  /** O que a função pronta faz com a resposta de cada item: `4 fica.`, `Entra "001" no resultado.` */
  const fraseDoItem = (x: NonNullable<Passo['pronta']>, p: Passo, deu: string | undefined): [string, string] => {
    const vs = p.quadros[p.quadros.length - 1].variaveis;
    const [um, dois] = x.recebe.map((n) => {
      const v = vs.find((y) => y.nome === n)?.valor;
      return v ? cortar(falar(v, p), 24) : '';
    });
    const v = encurtar(deu ?? '', 40);
    if (comparaDois(x)) {
      const n = Number(v);
      return [`${v}. `, n < 0 ? `Menor que zero: ${um} vem antes de ${dois}.` : n > 0 ? `Maior que zero: ${dois} vem antes de ${um}.` : `Zero: ${um} e ${dois} empatam.`];
    }
    const sim = v === 'verdadeiro';
    if (/^filtrar/.test(x.nome)) return [`${um} passa no filtro? `, sim ? `Sim, ${um} entra no resultado.` : `Não, ${um} fica de fora do resultado.`];
    if (/^(mapear|transformar|mapearEAchatar)$/.test(x.nome)) return [`${um} vira ${v}. `, `${v} entra no resultado.`];
    if (x.nome === 'algum') return [`${um} atende à condição? `, sim ? 'Sim, então a função algum devolve verdadeiro sem testar o resto.' : 'Não.'];
    if (x.nome === 'todos') return [`${um} atende à condição? `, sim ? 'Sim.' : 'Não, então a função todos devolve falso sem testar o resto.'];
    if (/^encontrar/.test(x.nome)) return [`${um} atende à condição? `, sim ? `Sim, a busca encontrou ${um}.` : 'Não.'];
    if (x.nome === 'contarQuando') return [`${um} atende à condição? `, sim ? 'Sim, a contagem aumenta 1.' : 'Não.'];
    if (/Enquanto$/.test(x.nome)) return [`${um} atende à condição? `, sim ? 'Sim, a função continua.' : 'Não, a função para aqui.'];
    if (x.nome === 'reduzir') return [`Com ${um} e ${dois}, o resultado é ${v}. `, ''];
    if (/Por|^agrupar|^paraDicion|^ordena/.test(x.nome)) return [`A chave de ${um} é ${v}. `, ''];
    return [v ? `Com ${um}, o resultado é ${v}. ` : `A função terminou com ${um}. `, ''];
  };
  /** A função pronta pega o próximo item da estrutura dela. */
  const pegarItem = (k: number, b: Passo) => {
    const x = b.pronta!;
    const vs = b.quadros[b.quadros.length - 1].variaveis;
    const [um, dois] = x.recebe.map((n) => {
      const v = vs.find((y) => y.nome === n)?.valor;
      return v ? cortar(falar(v, b), 28) : '';
    });
    const d = x.fonte === undefined ? undefined : b.desenhos.find((y) => y.id === x.fonte);
    const usa = d ? x.casas.map((c) => chaveDaCasa(d, b, pecas, 0, c)) : [];
    const frase = comparaDois(x) ? `${x.nome} compara ${um} com ${dois}.` : x.nome === 'reduzir' ? `reduzir usa o ${x.vez ? 'próximo' : 'primeiro'} item: ${x.recebe[1]} é ${dois} e ${x.recebe[0]} é ${um}.` : `${x.nome} usa o ${x.vez ? 'próximo' : 'primeiro'} item: ${um}.`;
    contagem.chama++;
    caminho = [];
    por(k, 'indice', em(k + 1), 900, [frase, ''], { alvo: { variavel: x.recebe[x.nome === 'reduzir' ? 1 : 0] }, usa, marco: 'volta' });
  };
  /** Em que linha está um quadro que espera. */
  const linhaDaConta = (c: Conta, a: Passo) => ({ linha: c.linha, trecho: pedaco(de(a.arquivo)[c.linha - 1] || '', c.coluna) });

  /** As variáveis que já foram de um nó a outro. */
  const andam = new Set<string>();
  /** Onde estava o passo anterior de cada altura da pilha, no texto inteiro. */
  const anteriores: (number | undefined)[] = [];
  const comecos = new Map<string, number[]>();
  const lugarNoTexto = (p: Passo) => {
    let cs = comecos.get(p.arquivo ?? '');
    if (!cs) {
      let n = 0;
      comecos.set(p.arquivo ?? '', (cs = de(p.arquivo).map((l) => (n += l.length + 1) - l.length - 1)));
    }
    return (cs[p.linha - 1] ?? 0) + p.coluna - 1;
  };
  const fins = new Map<string, number>();
  /** Até este passo, um acontecimento só já contou tudo. */
  let quieto = -1;
  /** Onde parou cada função que produz aos poucos, pelo que ela recebeu. */
  const pausas = new Map<string, number>();
  const aPausada = (p: Passo) => {
    const q = p.quadros[p.quadros.length - 1];
    const recebe = q && p.quadros.length > 1 ? geradora(p, q.funcao) : null;
    return recebe ? `${p.arquivo}:${q.funcao}:${recebe.map((n) => q.variaveis.find((v) => v.nome === n)?.valor).map((v) => v?.texto ?? `#${v?.ref}`).join()}` : '';
  };
  /** Os laços que já deram a primeira volta. */
  const deram = new Set<string>();
  const dadas = new Map<string, number>();
  /** Onde acaba o corpo do laço que começa em `ini`. */
  const fimDoCorpo = (p: Passo, ini: number) => {
    const chave = `${p.arquivo}:${ini}`;
    let fim = fins.get(chave);
    if (fim !== undefined) return fim;
    const t = de(p.arquivo).join('\n');
    fins.set(chave, (fim = fimDasChaves(t, ini)));
    return fim;
  };

  /** A conta de cada linha pelo passo que a começou: a de uma linha que chama só fica pronta depois da volta. */
  // (o que dois objetos somam é outro objeto: quem mostra é a chamada do operador)
  for (const p of ps) for (const c of p.contas) if (c.calculos?.some((x) => ehObjeto(x.valor) || ehDados(x))) c.calculos = c.calculos.filter((x) => !ehObjeto(x.valor) && !ehDados(x));
  const daqueleComeco = new Map(ps.flatMap((p) => p.contas.map((c): [number, Conta] => [c.passo, c])));
  /** Quantas perguntas de cada linha já apareceram antes de ela chamar. */
  const perguntadas = new Map<Conta, number>();
  /** As contas que já apareceram, ou que foram para dentro de uma chamada: na volta elas não são o resultado. */
  const usadas = new Set<OperandoLido>();
  /** A linha com só as perguntas que faltam. */
  const oQueFalta = (c: Conta): Conta => (perguntadas.get(c) ? { ...c, perguntas: c.perguntas!.slice(perguntadas.get(c)) } : c);
  /** As contas da linha que são o que `f` acabou de receber: `f(a * b)`. O valor diz qual das chamadas da linha é esta. */
  const paraReceber = (c: Conta, texto: string, f: string, recebeu: Variavel[]): OperandoLido[] => {
    const abertas = (c.calculos ?? []).filter((x) => !usadas.has(x));
    if (!abertas.length) return [];
    for (const { args } of escritosEm(texto, f)) {
      const deles = args.flatMap((arg, n) => {
        const [, nome, resto] = /^([\p{L}_][\p{L}\d_]*):\s*(.*)$/u.exec(arg) ?? [undefined, undefined, arg];
        const x = abertas.find((o) => resto.includes(o.texto.replace(/!/g, '')));
        const v = (nome ? recebeu.find((y) => y.nome === nome) : recebeu[n])?.valor;
        return !x ? [] : [{ x, serve: x.texto.replace(/!/g, '') !== resto || !v || ehRef(v) || v.texto === x.valor }];
      });
      if (deles.length && deles.every((y) => y.serve)) return [...new Set(deles.map((y) => y.x))];
    }
    return [];
  };
  /** O último passo de cada chamada aberta, pela altura dela na pilha. */
  const porAltura: Passo[] = [];
  for (let k = 0; k + 1 < ps.length; k++) {
    let a = ps[k];
    porAltura.length = Math.min(porAltura.length, a.quadros.length);
    porAltura[a.quadros.length] = a;
    const b = ps[k + 1];
    const ondeEsta = lugarNoTexto(a);
    // (a que produz aos poucos e já tem mais do que recebeu estava parada no meio)
    const pausada = aPausada(a);
    const q0 = a.quadros[a.quadros.length - 1];
    const ondeEstava = anteriores[a.quadros.length] ?? (pausada && q0.variaveis.length > geradora(a, q0.funcao)!.length ? pausas.get(pausada) : undefined);
    if (pausada && b.quadros.length < a.quadros.length) pausas.set(pausada, ondeEsta);
    /** O laço desta linha ainda não deu nenhuma volta desde que se entrou nele. */
    // (o laço passa duas vezes pelo cabeçalho antes da primeira volta: uma para preparar, outra para pegar o valor)
    const laco = `${a.quadros.length}:${a.arquivo}:${ondeEsta}`;
    if (!/^\s*para\b/.test((de(a.arquivo)[a.linha - 1] || '').slice(a.coluna - 1))) {
      // só um laço tem primeira volta
    } else if (ondeEstava === undefined ? r.comeca || a.quadros.length > 1 : ondeEstava < ondeEsta || ondeEstava > fimDoCorpo(a, ondeEsta)) deram.delete(laco);
    else if (ondeEstava === undefined) deram.add(laco);
    const primeira = () => !deram.has(laco);
    /** Quantas voltas ele já deu desta vez. */
    const voltaDe = () => (primeira() ? 0 : (dadas.get(laco) ?? 0));
    anteriores.length = a.quadros.length;
    anteriores[a.quadros.length] = ondeEsta;
    const antesDaqui = saida.length;
    /** O que a linha mudou, com o último acontecimento que diz isso: nos de antes, cada coisa ainda vale o que valia. */
    const ditos: { em: number; nomes: string[]; ids: number[] }[] = [];
    /** Dois campos do mesmo objeto numa linha só: cada um muda no acontecimento que fala dele. */
    const camposDitos: { em: number; id: number; campo: string; valor: Valor }[] = [];
    const disse = (nomes: string[], ids: number[] = []) => ditos.push({ em: saida.length - 1, nomes, ids });
    /** As contas que já apareceram nesta passagem, e os objetos que acabaram de ser montados. */
    const feitas = new Set<Conta>();
    const prontos = new Set<number>();
    const l = de(a.arquivo)[a.linha - 1] || '';
    let trecho = l.slice(...pedaco(l, a.coluna));
    recebe = null;
    if (k <= quieto) {
      contarComparacoes(b.contas);
      seguirPecas(a, b);
      estado = em(k + 1);
      continue;
    }
    contarComparacoes(b.contas);
    for (const c of b.contas) if (c.perguntas) nomearObjetos(c, c.fundo < a.quadros.length ? { ...a, quadros: a.quadros.slice(0, c.fundo) } : a);
    seguirPecas(a, b);

    let A = a.quadros.length;
    const B = b.quadros.length;
    const topo = b.quadros[B - 1];
    let dentro = a.quadros[A - 1];
    const isto = (q: Passo['quadros'][number] | undefined) => q?.variaveis.find((v) => v.nome === 'isto')?.valor.ref;
    const classe = (p: Passo, id?: number) => (id === undefined ? undefined : p.montao[String(id)]?.classe);

    // o construtor inteiro vira um acontecimento só: o objeto aparece pronto, já ligado aos outros
    const fazendo = dentro?.funcao === 'construtor' ? isto(dentro) : undefined;
    if (fazendo !== undefined) {
      /** O passo ainda tem o que mostrar depois do objeto pronto. */
      let passou = false;
      // (o construtor que chama outro ainda não acabou)
      const segue = b.quadros[A - 1]?.funcao === 'construtor' && isto(b.quadros[A - 1]) === fazendo;
      if (!segue && (topo?.funcao !== 'construtor' || isto(topo) !== fazendo)) {
        // o construtor da classe de cima, chamado com `super`, acaba junto com o de baixo
        while (a.quadros[A - 2]?.funcao === 'construtor' && isto(a.quadros[A - 2]) === fazendo) A--;
        const quem = a.quadros[A - 2];
        // enquanto nenhuma variável o segura, o objeto só reaparece no rastro mais adiante
        const onde = [b, ...ps.slice(k + 2, k + 40), ps[ps.length - 1], a].find((p) => p.montao[String(fazendo)]) ?? a;
        // (na árvore de uma expressão, `Numero` também é filho de `Soma`: quem está ligado é quem o desenho liga)
        const naCena = onde.desenhos.find((d) => d.doPrograma && d.cobre?.includes(fazendo))?.cobre;
        const outros = Object.values(onde.montao[String(fazendo)]?.campos ?? {}).flatMap((v) => (ehRef(v) && naCena?.includes(v.ref) && onde.montao[String(v.ref)]?.campos && !ehOpcao(onde, v.ref) ? [v.ref] : []));
        const misturados = outros.some((x) => onde.montao[String(x)].classe !== onde.montao[String(fazendo)]?.classe);
        const ligado = [...new Set([...(outros.length ? outros : filhosDe(onde, fazendo).filter((x) => x !== null))].map((x) => {
          const quem = literal({ ref: x! }, onde);
          // `2 - 5` é o que o desenho escreve num nó sem valor: numa frase, parece uma conta
          if (/ - /.test(quem)) return `a ${semDono(onde.montao[String(x)]?.classe)}`;
          return misturados ? `a ${falar({ ref: x! }, onde)}` : `ao ${quem}`;
        }))];
        // (a pilha de um erro é a lista de chamadas que a máquina anotou nele, e não um campo do aluno)
        const simples = Object.entries(onde.montao[String(fazendo)]?.campos || {}).flatMap(([n, v], _, cs) => (n === 'pilha' && cs.some(([x]) => x === 'mensagem') ? [] : ehRef(v) ? (ehOpcao(onde, v.ref) ? [[n, { texto: semDono(onde.montao[String(v.ref)].classe) }] as [string, Valor]] : []) : v.tipo === 'nulo' ? [] : [[n, v] as [string, Valor]]));
        const valor = lista(simples.slice(0, 3).map(([n, v]) => `${n} = ${cortar(v.texto!, 20)}`));
        const c = classe(onde, fazendo) ?? 'objeto';
        // `retorna novo No(3)`: com o objeto pronto, a função que o criou também acabou
        const acabou = B <= A - 1 && quem && /^\s*retorna\b/.test((de(a.arquivo)[quem.linha - 1] || '').replace(/^.*?\b(?=retorna\b)/, '')) && andares.length >= A - 1;
        if (!acabou) andares = andares.slice(0, Math.max(1, Math.min(andares.length, B)));
        // `ult.seg = novo No(3)`: quem passa a apontar para ele é o campo escrito na linha
        const noCampo = quem ? /^\s*(?:se\b.*\{\s*)?((?:[\p{L}_][\p{L}\d_]*!?\.)+[\p{L}_][\p{L}\d_]*)\s*=\s*novo\s/u.exec(de(a.arquivo)[quem.linha - 1] || '')?.[1].replaceAll('!', '').split('.') : undefined;
        const chega = noCampo?.slice(1).reduce<Valor | undefined>((v, campo) => (ehRef(v) ? b.montao[String(v.ref)]?.campos?.[campo] : undefined), quem!.variaveis.find((v) => v.nome === noCampo[0])?.valor ?? a.globais.find((v) => v.nome === noCampo[0])?.valor);
        const guardou = B < A && !acabou ? (nomeDe(b, { ref: fazendo }) ?? (chega?.ref === fazendo ? noCampo!.filter((n) => n !== 'isto').join('.') : undefined)) : undefined;
        // `novo Fr(a * d, b * d)`: a conta do que o construtor recebeu vem antes do objeto
        const daLinha = b.contas.find((x) => x.fundo === A - 1 && x.passo !== a.passo && x.papel !== 'se' && x.papel !== 'enquanto');
        const antesDele = quem ? { ...a, quadros: a.quadros.slice(0, A - 1) } : a;
        if (daLinha && quem) {
          const abertas = (daLinha.calculos ?? []).filter((x) => !facil(x) && !usadas.has(x));
          for (const x of daLinha.calculos ?? []) usadas.add(x);
          if (abertas.length) calcular(k, daLinha, abertas, antesDele, estado, linhaDaConta(daLinha, a));
          feitas.add(daLinha);
        }
        prontos.add(fazendo);
        /** De volta a quem o criou, o objeto já tem o que a última linha do construtor guardou nele. */
        const comPronto = (p: Passo): Passo => ({ ...p, quadros: p.quadros.slice(0, A), linha: quem!.linha, montao: onde.montao[String(fazendo)] ? { ...p.montao, [fazendo]: onde.montao[String(fazendo)] } : p.montao });
        por(k, 'nasce', quem && quem.funcao !== 'construtor' && (B < A - 1 || acabou) ? em(k + 1, { passo: comQuemCriou(acabou ? semQuemRecebe(a, b.cena ?? b, fazendo) : (b.cena ?? b), a, A - 1, porAltura[A - 1]) }) : acabou ? em(k + 1, { passo: semQuemRecebe(a, b.cena ?? b, fazendo) }) : em(k + 1), 620, [`Cria um objeto ${c}${valor ? ` com ${valor}` : ''}${ligado.length ? `, ligado ${lista(ligado)}` : ''}. `, guardou && guardou !== 'isto' ? `${guardou} aponta para ele.` : ''], {
          alvo: { objeto: fazendo, pecas: [`no:${fazendo}`] },
          marco: 'criação',
          ...(quem ? { linha: quem.linha, trecho: [0, 999] as [number, number] } : {}),
        });
        if (acabou) {
          passou = true;
          A--;
          a = comPronto(a);
          dentro = a.quadros[A - 1];
          trecho = (de(a.arquivo)[quem.linha - 1] || '').replace(/^.*?\b(?=retorna\b)/, '');
          recebe = { linha: quem.linha, trecho: [0, 999] };
        } else {
          estado = em(k + 1);
          // `juntar(m, novo Monte(v))`: com o objeto pronto, a chamada que esperava por ele começa
          if (quem && topo.funcao !== 'construtor' && B >= A) {
            passou = true;
            A--;
            a = comPronto(a);
            dentro = a.quadros[A - 1];
            trecho = (de(a.arquivo)[quem.linha - 1] || '').trim().replace(/^.*?\b(?=retorna\b)/, '');
          }
        }
      }
      if (!passou) continue;
    }
    if (topo?.funcao === 'construtor' && B > A) {
      estado = em(k + 1);
      continue;
    }

    // uma função que terminou para outra começar na mesma linha: `fib(3) + fib(2)`
    // (a linha do quadro era `retorna`: depois dela ele não dá mais nenhum passo)
    const seta = chamadaAnonima(a, l) && a.quadros.length === ps[k].quadros.length;
    const devolve = seta ? ['', trecho.trim()] : /^retorna\b\s*([^;]*)/.exec(trecho);
    const doQuadro = (d: number) => {
      const c = b.contas.find((x) => x.fundo === d && x.passo !== a.passo);
      const linha = c?.linha ?? a.quadros[d - 1]?.linha ?? 0;
      const t = de(a.arquivo)[linha - 1] || '';
      return c ? t.slice(...pedaco(t, c.coluna)) : t;
    };
    const anonima = B > 1 && chamadaAnonima(b, de(b.arquivo)[b.linha - 1] || '');
    /** Uma função escrita dentro de `mapear`, `filtrar`, `ordenar`: cada chamada é um item, e não um andar a mais. */
    const item = a.pronta && dentro?.funcao === 'anônima' && B <= A ? a.pronta : undefined;
    if (item && seta) {
      const dela = b.contas.find((x) => x.passo === a.passo);
      const [antes, fim] = fraseDoItem(item, a, valorDito(dela?.deu, trecho.trim(), a, b));
      const p = a.cena ?? a;
      const r = item.resultado;
      const passo = r && item.depois ? { ...p, montao: { ...p.montao, [r.id]: { tipo: 'vetor', itens: item.depois } } } : p;
      const cresceu = !!r && item.depois!.length > r.quantos;
      if (r) seguirPecas(a, passo);
      const alvo = cresceu ? { pecas: [`peca:${r!.id}:${pecas[r!.id]?.[item.depois!.length - 1] ?? item.depois!.length - 1}`] } : undefined;
      const para = { ...estado, passo, andares, pecas };
      const q = dela && perguntado(dela, (t) => origem(t, a, dela.partes, pecas));
      const f = dela ? contaDe(dela, a, pecas) : null;
      const etapas = dela?.calculos?.length ? emEtapas(dela.calculos.map((o) => contasDe(o, (t) => origem(t, a, dela.partes, pecas)))) : [];
      if (q) por(k, 'decide', para, 1200 + 450 * (q.linhas.length - 1), [q.frase[0], `${q.sim ? 'Sim' : 'Não'}. ${maiuscula(fim.replace(/^(Sim|Não)[,.]\s*/, ''))}`], { linhas: q.linhas, vale: q.sim, alvo, marco: 'comparação' });
      else if (etapas.length) etapas.forEach((e, i) => mostrarConta(k, e, i < etapas.length - 1 ? estado : para, (xs) => [`${xs.join(' ')} `, i < etapas.length - 1 ? '' : fim], { alvo: i < etapas.length - 1 ? undefined : alvo }));
      else if (f && !f.compara) por(k, 'conta', para, 1500, [`${fraseDaConta(f.conta)} `, fim], { conta: f.conta, alvo, marco: 'conta' });
      else por(k, alvo ? 'guarda' : 'devolve', para, 900, [`${antes} `, fim], { alvo, marco: 'retorno', valor: encurtar(valorDito(dela?.deu, trecho.trim(), a, b) ?? '', 22) });
    }
    if (item && A === B && b.pronta && topo.funcao === 'anônima') {
      if (!seta) por(k, 'devolve', { ...estado, andares }, 900, fraseDoItem(item, a, valorDito(b.contas.find((x) => x.passo === a.passo)?.deu, devolve?.[1] ?? '', a, b)), { marco: 'retorno', valor: encurtar(valorDito(b.contas.find((x) => x.passo === a.passo)?.deu, devolve?.[1] ?? '', a, b) ?? '', 22) });
      andares = [...andares.slice(0, -1), { funcao: topo.funcao, titulo: b.pronta.nome, texto: '' }];
      pegarItem(k, b);
      continue;
    }
    /** O quadro `d` roda o corpo de uma função de seta: o valor da linha dele é o que ele devolve. */
    const deSeta = (d: number) => {
      const c = a.quadros[d - 1]?.funcao === 'anônima' ? b.contas.find((x) => x.fundo === d && x.passo !== a.passo) : undefined;
      return !!c && /=>\s*$/.test((de(a.arquivo)[c.linha - 1] || '').slice(0, c.coluna - 1));
    };
    // `[novo Fr(1, 2), novo Fr(1, 3)]`, `x * novo Fr(2, 1)`: o construtor acabou, e o que vem na mesma linha já começou
    const obra = /^novo /.test(dentro?.funcao ?? '') ? isto(dentro) : undefined;
    const outraObra = obra !== undefined && (topo?.funcao !== dentro.funcao || isto(topo) !== obra);
    const emenda = B > 1 && ((anonima && B <= A) || (A === B ? !!devolve || outraObra : B < A && (/\bretorna\b/.test(doQuadro(B)) || (!!a.quadros[B - 1] && (a.quadros[B - 1].funcao !== b.quadros[B - 1].funcao || (b.valores?.[B - 1] ?? null) !== (a.valores?.[B - 1] ?? null))))));
    const voltou = B < A || emenda;
    const chamou = B > A || emenda;
    // a conta da linha que terminou: a daqui e, depois de uma volta, a de quem recebeu o valor
    let minha = b.contas.find((x) => (A < ps[k].quadros.length ? x.fundo === A : x.passo === a.passo));
    let feita = minha ? contaDe(minha, a, pecas) : null;
    /** Quem vê as variáveis da linha: o quadro dela, antes de ela rodar. */
    let daqui = a;
    // o que o construtor recebeu já foi calculado
    if (minha && feitas.has(minha)) minha = { ...minha, calculos: undefined };
    /** A conta já apareceu inteira quando o valor voltou. */
    let mostrada = false;
    /** A variável que recebeu o que a chamada devolveu, dita na própria volta. */
    let jaGuardou = '';
    // a linha que saiu inteira da tabela (`para cada [a, b] em pares`) acende inteira
    const inteiras = (d: Desenho) => (d.forma === 'matriz' && !d.letreiro && d.marcas?.linhas.length === 1 && !d.marcas.lidas.length ? d.marcas.linhas : []).map((l) => [l, 0, (b.montao[String(d.grade![l])]?.itens?.length ?? 0) - 1]);
    const lidas = (espera: boolean) => b.desenhos.filter((d) => (espera || !d.espera) && d.grade).flatMap((d) => pecasDos(d, b, pecas, [...(d.marcas?.lidas ?? []), ...inteiras(d)]));
    // a chave que a linha usou e a que ela achou com `s em placar`
    const chavesDitas = a.desenhos.flatMap((d) => {
      if (d.espera || !a.montao[String(d.id)]?.entradas) return [];
      const m = b.desenhos.find((x) => x.id === d.id)?.marcas;
      const usou = (k: number) => [...(m?.lidas ?? []), ...(m?.escritas ?? [])].some(([de, ate]) => k >= de && k <= ate);
      const procurou = (nome: string) => d.nomes.some((n) => trecho.includes(`${nome} em ${n}`) || trecho.includes(`${n}.contem(${nome})`));
      return (d.apontados ?? []).filter((x) => x.valor >= 0 && a.daLinha?.includes(x.nome) && (usou(x.valor) || procurou(x.nome))).map((x) => `chave:${chaveDaCasa(d, a, pecas, 0, x.valor)}`);
    });
    const usa = [...lidas(false), ...new Set(chavesDitas), ...(b.letras ?? []).flatMap((x) => x.marcas.lidas.flatMap(([de, ate]) => Array.from({ length: Math.min(20, ate - de + 1) }, (_, i) => `letra:${x.nome}:${de + i}`)))];
    const feitos = new Set<number>();
    // o que mapear e filtrar juntaram já encheu item por item
    const juntou = ps[k].pronta?.resultado?.id ?? ps[k].desenhos.findLast((d) => d.enche)?.id;
    if (juntou !== undefined && b.pronta?.resultado?.id !== juntou && !b.desenhos.some((d) => d.id === juntou && d.enche)) feitos.add(juntou);
    const ehFuncao = (v: Valor) => ehRef(v) && b.montao[String(v.ref)]?.tipo === 'funcao';
    // o fim de um procedimento: o que ele mudou aparece antes de ele voltar
    const noFim = voltou && !devolve;
    /** A linha acabou num erro que alguém pegou. */
    const caiu = !devolve && falhaDe(a, b, trecho) !== null;
    let voltando = noFim;
    /** Em `var (g, x, y) = f()`, os nomes que ainda não ganharam o valor deles. */
    let porVir = new Set<string>();
    const agora = (): Estado => {
      const e = voltando ? { ...em(k + 1), passo: aindaDentro(a, b), saida: a.saida } : em(k + 1);
      return porVir.size ? { ...e, passo: aindaSem(e.passo, porVir, new Set(), a.cena ?? a, B) } : e;
    };
    // o que a linha guardou: numa variável, numa casa ou num campo
    let operador: string | undefined;
    let fonte = '';
    const lerLinha = () => {
      operador = /^(?:[^=<>!"]|<<|>>)*?(\*\*|<<|>>|[+*/%&|^\\-])=(?!=)/.exec(trecho)?.[1];
      fonte = /[^=<>!]=\s*([^=].*?);?$/.exec(trecho)?.[1] ?? '';
    };
    lerLinha();
    const guardar = (nome: string, velho: Valor | undefined, valor: Valor, alvo: NonNullable<Acontecimento['alvo']>, extra: Partial<Acontecimento>): void => {
      const novo = valor.texto ?? 'nulo';
      const era = velho && !ehRef(velho) ? velho.texto : undefined;
      // em `v[j + 1] = x`, a conta diz a casa, e não o valor guardado
      const ultima = minha?.partes[minha.partes.length - 1]?.texto ?? '';
      const ehDela = fonte.includes(ultima) || !trecho.slice(0, trecho.lastIndexOf(fonte)).includes(ultima);
      let conta = operador || mostrada ? undefined : feita && !feita.compara && ehDela && feita.conta.valor === novo ? feita.conta : undefined;
      let linhas: Linha[] = [];
      const raiz = minha?.calculos?.find((x) => x.texto === fonte || x.texto === fonte.replace(/^\((.*)\)$/, '$1'));
      const abrir = (o: OperandoLido) => contasDe(o, (t) => origem(t, daqui, minha?.partes ?? [], pecas)).linhas;
      if ((conta || (raiz && !operador && !mostrada)) && raiz && raiz.valor === novo) linhas = abrir(raiz);
      if (linhas.length) conta = contaDaLinha(linhas[linhas.length - 1]);
      if (operador && era !== undefined) {
        const parte = raiz ? undefined : minha?.partes.find((x) => x.texto === fonte);
        const dir: Operando = /^se\b/.test(fonte) && minha?.deu ? { valor: minha.deu, nome: minha.deu, de: null } : { valor: parte?.valor ?? raiz?.valor ?? variavel(daqui, fonte)?.texto ?? fonte, nome: fonte, de: origem(fonte, daqui, minha?.partes ?? [], pecas) };
        const esq: Operando = { valor: era, nome, de: alvo.variavel ? { variavel: alvo.variavel } : alvo.pecas ? { peca: alvo.pecas[0] } : null };
        if (era.length + dir.valor.length + novo.length <= CABE) conta = { esq, op: operador, dir, valor: novo };
        if (conta) linhas = [...(raiz && !mostrada ? abrir(raiz) : []), { esq, op: operador, dir, fecho: `= ${novo}`, bom: true, bits: emBits(operador, era, dir.valor, novo) }];
        if (dir.de && 'casa' in dir.de) juntadas = new Set([...juntadas, dir.de.casa.join(':')]);
      }
      if (!conta) {
        // `var p = isto.topo`: de onde veio o valor já está escrito na linha
        const mesmoValor = era !== undefined && era === novo;
        const pouco = mesmoValor && velho!.exato !== valor.exato;
        const respondeu = /^leia\b[^()]*\([^()]*\)$/.test(fonte);
        por(k, 'guarda', agora(), 900, [respondeu ? `${nome} recebe a resposta: ${cortar(novo, 40)}.` : pouco ? `${nome} muda muito pouco e, arredondado, continua ${cortar(novo, 40)}.` : mesmoValor ? `${nome} continua ${SECO.test(novo) ? '' : 'com o valor '}${cortar(novo, 40)}.` : era !== undefined && era.length > 12 && novo.startsWith(era.slice(0, -1)) ? `Acrescenta ${encurtar(`"${novo.slice(era.length - 1)}`, 40)} no fim de ${nome}.` : era !== undefined ? `${nome} era ${cortar(era, 40)} e agora é ${cortar(novo, 40)}.` : `${nome} ${velho ? 'agora é' : 'começa com o valor'} ${cortar(novo, 60)}.`, ''], { alvo: { ...alvo, era, onde: nome }, usa, marco: velho ? 'mudança' : null, ...extra });
        return;
      }
      const alt = alternativas(conta.valor, [conta.dir.valor, conta.esq.valor, String(Number(conta.valor) + 1)]);
      const faz = linhas.length ? fraseDaLinha(linhas[linhas.length - 1]) : fraseDaConta(conta);
      const soma = operador === '+';
      const texto = novo[0] === '"';
      // as contas que não cabem de uma vez vêm antes, com a memória ainda como estava
      const etapas = emEtapas([{ linhas, frases: linhas.map((x) => [fraseDaLinha(x), '']) }]);
      if (etapas.length > 1) for (const f of etapas.slice(0, -1)) mostrarConta(k, f, { ...estado, andares }, (xs) => [f === etapas[0] ? `A conta de ${nome}, por partes: ` : '', f === etapas[0] ? minuscula(xs.join(' ')) : xs.join(' ')], { usa });
      linhas = etapas[etapas.length - 1]?.linhas ?? [];
      const abertas = linhas.length > 1 || linhas[0]?.bits || linhas[0]?.chama;
      const antes = linhas.slice(0, -1).map((x) => `${fraseDaLinha(x)} `).join('');
      const pronta = linhas[linhas.length - 1]?.chama;
      por(k, 'conta', agora(), 1900 + 500 * Math.max(0, linhas.length - 1), [`${antes && !soma ? `A conta de ${nome}: ` : ''}${antes ? (soma ? antes : minuscula(antes)) : ''}${soma ? (texto ? `Acrescenta ${conta.dir.valor} no fim de ${nome}. ` : `Soma ${conta.dir.valor} em ${nome}. `) : antes ? '' : pronta ? `Calcula o valor de ${nome}. ` : `${texto && conta.op === '+' ? 'Junta os textos' : 'Faz a conta'} e guarda em ${nome}. `}`, faz], {
        conta,
        ...(abertas ? { linhas } : {}),
        usa,
        alvo: { ...alvo, era, onde: nome },
        marco: 'mudança',
        pergunta: alt ? { texto: `Quanto ${nome} vai valer?`, ...alt } : undefined,
        ...extra,
      });
    };

    /** As estruturas e os objetos que mudaram por dentro. */
    /** A coleção dentro de outra, `pinos[2]` ou `grupos["p"]`, que mudou e que nenhum desenho contou: a linha não passa em branco. */
    const asDeDentro = (serve: (id: number) => boolean) => {
      if (a.pronta || a.montao === b.montao) return;
      const mudaram = Object.entries(b.montao).flatMap(([id, o]) => {
        const v = a.montao[id];
        const [xs, ys] = [v?.itens ?? v?.entradas, o.itens ?? o.entradas];
        if (!v || v === o || o.campos || !xs || !ys || !serve(Number(id)) || feitos.has(Number(id))) return [];
        const igual = xs.length === ys.length && xs.every((x, i) => (o.entradas ? mesmoValor((x as [Valor, Valor])[0], (ys[i] as [Valor, Valor])[0]) && mesmoValor((x as [Valor, Valor])[1], (ys[i] as [Valor, Valor])[1]) : mesmoValor(x as Valor, ys[i] as Valor)));
        // outro vetor com o mesmo conteúdo: para quem assiste, nada mudou
        const onde = igual || (xs.length === ys.length && falar({ ref: Number(id) } as Valor, a) === falar({ ref: Number(id) } as Valor, b)) ? undefined : caminhoAte(b, Number(id));
        return onde ? [{ id: Number(id), onde, xs, ys, o }] : [];
      });
      if (!mudaram.length || mudaram.length > 2) return;
      // sai de uma e entra na outra: a que perdeu fala primeiro
      mudaram.sort((x, y) => x.ys.length - x.xs.length - (y.ys.length - y.xs.length));
      const casasDe = (id: number, posicoes: number[]) => {
        const d = b.desenhos.find((x) => x.id === id && !x.cena) ?? b.desenhos.find((x) => x.grade?.includes(id));
        return d ? posicoes.map((c) => chaveDaCasa(d, b, pecas, d.id === id ? 0 : d.grade!.indexOf(id), c)) : [];
      };
      const alvos: string[] = [];
      const frases = mudaram.map(({ id, onde, xs, ys, o }) => {
        const mexidas = xs.length === ys.length ? ys.flatMap((y, i) => (o.entradas ? (mesmoValor((xs[i] as [Valor, Valor])[1], (y as [Valor, Valor])[1]) ? [] : [i]) : mesmoValor(xs[i] as Valor, y as Valor) ? [] : [i])) : [];
        const i = xs.length === ys.length || o.entradas ? -1 : (ys.length > xs.length ? ys : xs).findIndex((x, k) => !(ys.length > xs.length ? xs : ys)[k] || !mesmoValor(x as Valor, (ys.length > xs.length ? xs : ys)[k] as Valor));
        alvos.push(...casasDe(id, mexidas.length ? mexidas.slice(0, 12) : ys.length > xs.length ? [i < 0 ? ys.length - 1 : i] : []));
        const forma = o.tipo === 'conjunto' ? 'conjunto' : o.entradas ? 'dicionário' : 'vetor';
        const d = { id, forma, nomes: [onde], grade: [], marcas: { lidas: [], escritas: mexidas.map((c) => [c, c]), passadas: [], linhas: [] } } as unknown as DesenhoDeGrade;
        const frase = fraseDoPasso(d, b.montao, a.montao, false, true, (v, m) => falar(v, m === a.montao ? a : b)) || `${onde} mudou.`;
        // um item só, na ponta: a frase diz em qual
        const ponta = o.tipo !== 'vetor' || Math.abs(ys.length - xs.length) !== 1 || Math.min(xs.length, ys.length) === 0 ? '' : i === Math.max(xs.length, ys.length) - 1 ? 'fim' : i === 0 ? 'começo' : '';
        return !ponta ? frase : frase.replace(` em ${onde}.`, ` no ${ponta} de ${onde}.`).replace(new RegExp(`^(Remove .*) de ${literalmente(onde)}\\.$`), (tudo, x: string) => (/ (fim|começo)$/.test(x) ? tudo : `${x} do ${ponta} de ${onde}.`));
      });
      por(k, 'muda', agora(), 1000, [`${frases[0]}${frases[1] ? ' ' : ''}`, frases[1] ?? ''], { alvo: { onde: mudaram[mudaram.length - 1].onde, pecas: alvos }, usa, marco: 'mudança' });
      disse([], mudaram.map((x) => x.id));
    };
    /** Os objetos que mudaram na linha de outro andar da volta: agora não é a vez deles. */
    let semFalar = new Set<number>();
    const porDentro = (serve: (id: number) => boolean = () => true) => {
      const comecou = saida.length;
      const velhos = new Map(a.desenhos.map((d) => [d.id, d]));
      let ate = saida.length;
      let de: number[] = [];
      const contou = (ids: number[]) => {
        if (saida.length > ate) disse([], de);
        [ate, de] = [saida.length, ids];
      };
      // quem perdeu um item vem antes de quem ganhou: ele sai de um e entra no outro
      const cheio = (p: Passo, d: Desenho | undefined) => (d?.grade ? (p.montao[String(d.id)]?.itens ?? p.montao[String(d.id)]?.entradas ?? []).length : (d?.cena?.pecas ?? []).filter((q) => q.texto && (q.tipo === 'caixa' || q.tipo === 'circulo')).length);
      const cresceu = new Map(b.desenhos.map((d) => [d, velhos.has(d.id) ? Math.sign(cheio(b, d) - cheio(a, velhos.get(d.id))) : 0]));
      const mudouPorDentro = (id: number) => {
        const [m, n] = [a.montao[String(id)], b.montao[String(id)]].map((o) => o?.itens ?? o?.entradas?.flat());
        return !!m && !!n && m !== n && (m.length !== n.length || m.some((x, i) => !mesmoValor(x, n[i])));
      };
      const emOrdem = ![...cresceu.values()].includes(-1) ? b.desenhos : [...b.desenhos].sort((x, y) => Math.min(0, cresceu.get(x)!) - Math.min(0, cresceu.get(y)!));
      for (const d of emOrdem) {
        contou([d.id, ...(d.grade ?? []), ...(d.cobre ?? [])]);
        // o grafo de uma matriz e a árvore de um vetor mudam com eles: quem fala é a matriz, é o vetor
        if (d.espera || d.rotulo || feitos.has(d.id) || !serve(d.id)) continue;
        // `balde[j] = x` com `balde` dentro de `baldes`: a mesma lista em dois desenhos muda uma vez só, com o nome que a linha usa
        const dentroDela = a.montao[String(d.id)] === b.montao[String(d.id)] && !d.doPrograma ? (b.montao[String(d.id)]?.itens ?? []).flatMap((v) => (ehRef(v) && mudouPorDentro(v.ref) ? [v.ref] : [])) : [];
        if (dentroDela.length && dentroDela.every((id) => b.desenhos.some((x) => x.id === id && x.grade && !x.espera && !feitos.has(id) && serve(id) && velhos.has(id) && x.nomes.some((n) => new RegExp(`(?:^|[^\\p{L}\\d_.])${literalmente(n)}[[.]`, 'u').test(trecho))))) continue;
        const velho = velhos.get(d.id);
        if (d.grade) {
          if (!a.montao[String(d.id)]) continue;
          const [m, n] = [a.montao[String(d.id)], b.montao[String(d.id)]];
          const tam = (o: typeof m) => (o?.itens || o?.entradas || []).length;
          const mudou = d.marcas?.escritas.length || tam(m) !== tam(n) || (m !== n && !!m.itens && !!n.itens && d.forma !== 'matriz' && m.itens.some((x, i) => !mesmoValor(x, n.itens![i])));
          if (!mudou) continue;
          const escritas = pecasDos(d, b, pecas, d.marcas?.escritas);
          // num quadro de letras, o que o programa guarda é uma linha inteira
          const daLinha = d.letreiro && d.forma === 'matriz' ? [...new Set(d.marcas!.escritas.map((t) => t[0]))] : [];
          const [eram, sao] = [m?.itens ?? [], n.itens ?? []];
          if (daLinha.length === 1 && eram.length === sao.length) {
            guardar(`${d.nomes[0]}[${daLinha[0]}]`, eram[daLinha[0]], sao[daLinha[0]], { pecas: escritas }, {});
            continue;
          }
          if (d.letreiro && sao.length === eram.length + 1 && eram.every((x, i) => mesmoValor(x, sao[i]))) {
            const l = eram.length;
            por(k, 'muda', agora(), 1000, [`${d.nomes[0] ?? 'O quadro'} ganha a linha ${l}: ${falar(sao[l], b)}.`, ''], { alvo: { pecas: d.forma === 'matriz' ? pecasDos(d, b, pecas, [[l, 0, 59]]).filter((q) => Number(q.split(':')[3]) < (b.montao[String(d.grade![l])]?.itens?.length ?? 0)) : [] }, usa, marco: 'mudança' });
            continue;
          }
          if (escritas.length === 1 && d.forma !== 'conjunto') {
            // uma casa só: dá para mostrar a conta que levou a ela
            const [t0, t1] = [d.marcas!.escritas[0], n];
            const [linha, c] = t0.length === 3 ? [t0[0], t0[1]] : [-1, t0[0]];
            const doMontao = (p: Passo, o: typeof m): Valor | undefined => (o?.entradas ? o.entradas.find(([x]) => mesmoValor(x, t1!.entradas![c]?.[0]))?.[1] : linha < 0 ? o?.itens?.[c] : p.montao[String(o?.itens?.[linha]?.ref)]?.itens?.[c]);
            const daTabela = (p: Passo, z: Desenho | undefined) => p.montao[String(z?.grade?.[linha])]?.itens?.[c];
            const daqui = d.chavesDasLinhas && linha >= 0;
            const antes = daqui ? daTabela(a, velho) : undefined;
            const [v0, v1] = daqui ? [antes?.tipo === 'vazio' ? undefined : antes, daTabela(b, d)] : [doMontao(a, m), doMontao(b, n)];
            if (v1 && !ehRef(v1)) {
              const chave = (xs: string[] | undefined, i: number) => (xs?.[i] === undefined ? String(i) : /^-?\d/.test(xs[i]) ? xs[i] : `"${xs[i]}"`);
              const nome = daqui ? `${d.nomes[0]}[${chave(d.chavesDasLinhas, linha)}][${chave(d.chavesDasColunas, c)}]` : n.entradas ? `${d.nomes[0]}[${resumo(n.entradas[c][0], b.montao)}]` : `${d.nomes[0]}${linha < 0 ? '' : `[${linha}]`}[${c}]`;
              guardar(nome, v0, v1, { pecas: escritas }, {});
              continue;
            }
          }
          // com valores iguais lado a lado, quem diz se foi no fim ou no começo é a linha
          const pelaLinha = (f: string) => {
            const v = d.nomes[0];
            if (!v || d.forma === 'conjunto') return f;
            if (trecho.includes(`${v}.adicionar(`)) return f.replace(/^(Adiciona .*) em (\S+)\.$/, (x, y, z) => (z === v ? `${y} no fim de ${v}.` : x));
            const ponta = trecho.includes(`${v}.removerUltimo(`) ? 'do fim' : trecho.includes(`${v}.removerPrimeiro(`) ? 'do começo' : '';
            return ponta ? f.replace(/^(Remove .*) de (\S+)\.$/, (x, y, z) => (z === v && !/ (fim|começo)$/.test(y) ? `${y} ${ponta} de ${v}.` : x)) : f;
          };
          const frase = pelaLinha(fraseDoPasso((d.chavesDasLinhas ? d.inteiro : d) as DesenhoDeGrade, b.montao, a.montao, !!b.comparou, true, (v, m) => falar(v, m === b.montao ? b : m === a.montao ? a : { ...b, montao: m })));
          const entraram = pecasNovas(d, a, b, pecas, pecasAntes);
          por(k, 'muda', agora(), 1000, [frase || `${d.nomes[0] ?? d.titulo ?? d.forma} mudou.`, ''], { alvo: { onde: d.nomes[0], pecas: escritas.length && !(entraram.length && tam(n) > tam(m)) ? escritas : entraram }, usa, marco: 'mudança' });
        } else if (velho?.cena && d.cena) {
          // só o que é da estrutura: um nome que andou não é uma mudança nela
          const so = (z: Desenho) => JSON.stringify(z.cena!.pecas.filter((q) => !q.chave?.startsWith('nome:')).map(({ uso: _, ...q }) => q));
          if (!d.doPrograma && so(d) === so(velho)) continue;
          const x = mudancasDaCena(d.cena, velho.cena);
          const textos = new Map(velho.cena.pecas.map((q) => [q.chave, q.texto]));
          const mexidas = d.cena.pecas.filter((q) => q.chave && !q.chave.startsWith('nome:') && (x.novas.has(q.chave) || (x.mudaram.has(q.chave) && textos.get(q.chave) !== q.texto) || q.uso === 'escrita')).map((q) => q.chave!);
          if (d.doPrograma) {
            const doNo = (z: Desenho) => z.cena!.pecas.flatMap((q) => (/^o\d+$/.test(q.chave ?? '') ? [[Number(q.chave!.slice(1)), q.texto ?? ''] as [number, string]] : []));
            const escritos = new Map([...doNo(velho), ...doNo(d)].filter(([n, t]) => t !== 'nulo' && !veioDepois(b, n, t)));
            // o recado que está na lista desenhada ao lado muda lá, onde se vê a ligação dele, e não na árvore dos contatos
            const temNo = (z: Desenho | undefined, no?: number) => !!z?.cena?.pecas.some((q) => q.chave === `o${no}`);
            const deOutro = (no?: number) => no !== undefined && !temNo(d, no) && !temNo(velho, no) && b.desenhos.some((z) => z !== d && z.doPrograma && !z.espera && !z.rotulo && !feitos.has(z.id) && serve(z.id) && temNo(z, no) && !!velhos.get(z.id)?.cena);
            const ms = mudancasDaMemoria([...escritos.keys(), ...(velho.cobre ?? []), ...(d.cobre ?? []), d.id], { id: d.anda ?? d.id, nome: d.anda ? 'isto' : (d.nomes[0] ?? d.titulo ?? '') }, b, prontos.size || semFalar.size ? { ...a, montao: { ...a.montao, ...Object.fromEntries([...prontos, ...semFalar].flatMap((id) => (b.montao[String(id)] ? [[String(id), b.montao[String(id)]]] : []))) }, ...(voltou && recebe && !voltando ? { quadros: b.quadros } : {}) } : voltou && recebe && !voltando ? { ...a, quadros: b.quadros } : a, trecho, escritos, new Set(b.desenhos.filter((z) => z.id !== d.id && a.desenhos.some((y) => y.id === z.id)).map((z) => z.id))).filter((m) => !deOutro(m.no));
            const alvo = { onde: ms[0]?.lugar, pecas: [...new Set([...ms.map((m) => `cena:${d.id}:o${m.no}`), ...mexidas.map((c) => `cena:${d.id}:${c}`)])] };
            if (ms.length === 1 && ms[0].onde && ms[0].eh) guardar(ms[0].onde, ms[0].era, ms[0].eh, alvo, {});
            else if (ms.length) por(k, 'muda', agora(), 1200, [`${ms.slice(0, 2).map((m) => m.frase).join('. ')}.`, ''], { alvo, marco: 'mudança' });
            continue;
          }
          // o heap mostra o mesmo valor na árvore e no vetor
          const curto = x.resumo.replace(/^(Entraram|Saíram) (.+)\.$/u, (tudo, verbo: string, xs: string) => {
            const meio = (xs.length - 3) / 2;
            return xs.slice(meio) === ` e ${xs.slice(0, meio)}` ? `${verbo === 'Entraram' ? 'Entrou' : 'Saiu'} ${xs.slice(0, meio)}.` : tudo;
          });
          // na raiz de um grupo o vetor guarda um número, e não um pai: a linha fez uma conta com ele
          const [eram, sao] = [itens(a, d.id) ?? [], itens(b, d.id) ?? []];
          const mexeu = d.forma === 'floresta' && eram.length === sao.length ? sao.flatMap((x, i) => (mesmoValor(x, eram[i]) ? [] : [i])) : [];
          if (mexeu.length === 1 && Number(sao[mexeu[0]].texto) < 0) {
            guardar(`${d.nomes[0]}[${mexeu[0]}]`, eram[mexeu[0]], sao[mexeu[0]], { pecas: mexidas.map((c) => `cena:${d.id}:${c}`) }, {});
            continue;
          }
          const [agora1, antes1] = [d.inteiro ?? d, velho.inteiro ?? velho];
          const frase = fraseDaCena(agora1, antes1, !!b.comparou, false, b, a) || curto;
          // o dado escrito embaixo do vértice vem de outra variável, e é ela que tem a frase
          const semNotas = (z: Desenho) => z.cena!.pecas.filter((q) => !/^nome:|\.r\d+$/.test(q.chave ?? '')).map((q) => `${q.chave} ${q.texto ?? ''}`).join('\n');
          if (!frase && semNotas(d) === semNotas(velho)) continue;
          const nome = d.rotulo ?? (d.nomes[0]?.startsWith('isto.') ? d.deFora : undefined) ?? d.nomes[0] ?? d.titulo ?? d.forma;
          por(k, 'muda', agora(), 1200, [!frase ? `${nome} mudou.` : nome === 'isto' || frase.startsWith(nome) ? frase : `Em ${nome}, ${d.cena.pecas.some((q) => q.texto && semAspas(frase).startsWith(semAspas(q.texto))) ? frase : minuscula(frase)}`, ''], { alvo: { onde: nome, pecas: mexidas.map((c) => `cena:${d.id}:${c}`) }, marco: 'mudança' });
        }
      }

      // os objetos que nenhum desenho mostra: o campo que mudou
      const cobertas = new Set([...(a.cobertas || []), ...(b.cobertas || [])]);
      for (const [id, o] of Object.entries(b.montao)) {
        contou([Number(id)]);
        const v = a.montao[id];
        if (!o.campos || !v?.campos || (v === o && obra !== Number(id)) || prontos.has(Number(id)) || !serve(Number(id)) || o.classe !== v.classe || /\(\)$/.test(o.classe ?? '')) continue;
        // o desenho que mostra o objeto já falou por ele, a não ser que a linha só tenha mudado um número que ali é a posição de um nome
        const calado = cobertas.has(Number(id));
        if (calado && saida.length > comecou) continue;
        const escrito = /^([\p{L}\d_]+)[!?]?\./u.exec(trecho)?.[1];
        const quem = escrito && variavel(agora().passo, escrito)?.ref === Number(id) ? escrito : nomeDe(agora().passo, { ref: Number(id) });
        const nome = quem && quem !== 'isto' ? quem : o.classe && valorDoObjeto(a, Number(id)) !== o.classe ? `${o.classe} ${valorDoObjeto(a, Number(id))}` : (o.classe ?? 'objeto');
        const dele = (campo: string) => (quem && quem !== 'isto' ? `${quem}.${campo}` : quem ? campo : `${campo} de ${nome}`);
        for (const [campo, x] of Object.entries(o.campos)) {
          // no construtor, `isto.x = x` é a primeira vez que o campo recebe alguma coisa, a não ser que a classe já diga com quanto ele nasce
          const primeiro = !nasceCom(b.arquivo, campo) && obra === Number(id) && /^(nulo|0|0\.0|falso|"")$/.test(v.campos[campo]?.texto ?? 'nulo') && !ehRef(v.campos[campo]) && new RegExp(`^isto\\.${literalmente(campo)}\\s*=(?!=)`).test(trecho.trim());
          const antes = primeiro ? undefined : v.campos[campo];
          if (mesmo(antes, x) || (!ehRef(x) && !ehRef(antes) && antes?.texto === x.texto)) continue;
          if (calado && !new RegExp(`(?:^|[.,\\s])${literalmente(campo)}[!?]?\\s*(?:[-+*/%&|^]*=(?!=)|<-|\\+\\+|--)`, 'u').test(trecho)) continue;
          const alvo = { objeto: Number(id), pecas: [`valor:${id}:${campo}`, `no:${id}`], onde: dele(campo) };
          if (ehRef(x) && ehOpcao(b, x.ref)) por(k, 'muda', agora(), 1200, [antes && ehRef(antes) && ehOpcao(a, antes.ref) ? `${dele(campo)} era ${emTexto(antes, a)} e agora é ${emTexto(x, b)}.` : `${dele(campo)} ${antes && !primeiro ? 'agora é' : 'começa como'} ${emTexto(x, b)}.`, ''], { alvo, marco: 'mudança' });
          else if (ehRef(x) || (ehRef(antes) && x.tipo === 'nulo')) por(k, 'muda', agora(), 1200, [`${dele(campo)} agora ${!ehRef(x) ? 'é nulo' : b.montao[String(x.ref)]?.tipo === 'função' || /^função/.test(literal(x, b)) ? 'guarda uma função' : `aponta para ${paraOnde(x as Valor & { ref: number }, agora().passo, dele(campo))}`}.`, ''], { alvo, marco: 'mudança' });
          else guardar(dele(campo), antes, x, alvo, {});
          camposDitos.push({ em: saida.length - 1, id: Number(id), campo, valor: x });
        }
      }
      contou([]);
      if (saida.length === comecou && !saida.some((e) => e.k === k && /^(muda|guarda|conta|troca|permuta|nasce|cria)$/.test(e.tipo))) asDeDentro(serve);
    };
    /** Uma variável que segura uma estrutura ou um objeto passou a segurar outra coisa. Falso quando ela guarda um valor simples. */
    const apontar = (x: Variavel, velha: Variavel | undefined, doLaco: boolean): boolean => {
      const grade = ehRef(x.valor) ? b.desenhos.find((d) => d.id === x.valor.ref) : undefined;
      if (grade && !(a.montao[String(grade.id)] && a.desenhos.some((d) => d.id === grade.id))) {
        feitos.add(grade.id);
        por(k, 'cria', agora(), 1500, [`${x.nome} ${dizer(grade, b)}`, ''], { alvo: { pecas: [`bloco:${grade.id}`] }, marco: 'criação' });
      } else if (ehRef(x.valor) || (velha && ehRef(velha.valor))) {
        const indo = ehRef(x.valor) ? x.valor.ref : null;
        const deLa = velha && ehRef(velha.valor) ? velha.valor.ref : null;
        if (deLa !== null && indo !== deLa && filhosDe(a, deLa).length) andam.add(x.nome);
        const arvore = naArvore(b, deLa) || naArvore(b, indo);
        const obj = indo === null || !!b.montao[String(indo)]?.campos;
        const alvo = { variavel: x.nome, objeto: indo ?? undefined, pecas: indo === null ? [] : [`no:${indo}`] };
        // o nome de quem já segura o mesmo valor aqui, e não na função que acabou
        const outro = ehRef(x.valor) ? variaveisDe(daqui).find((z) => z.nome !== x.nome && mesmo(z.valor, x.valor))?.nome : undefined;
        const [nomeDela, nomeDele] = [deLa === null ? '' : literal({ ref: deLa }, b.montao[String(deLa)] ? b : a), indo === null ? '' : literal(x.valor, b)];
        // `it` passa por um vetor de objetos: cada um é o próximo, e não um lugar de onde se sai
        if (!obj || (doLaco && !arvore && indo !== null && deLa !== null)) por(k, 'anda', agora(), 900, [ehFuncao(x.valor) ? `${x.nome} guarda a função ${resumo(x.valor, b.montao).replace(/^função\s*/, '')}.` : doLaco ? `${x.nome} recebe o ${primeira() ? 'primeiro' : 'próximo'} item: ${encurtar(emTexto(x.valor, b), 40)}.` : outro ? `${x.nome} aponta para ${MESMO[b.montao[String(x.valor.ref)]?.tipo ?? ''] ?? 'o mesmo valor'} que ${outro}.` : `${x.nome} ${voltou && !voltando ? 'recebe' : 'aponta para'} ${{ '[]': 'um vetor vazio', '{}': 'um dicionário vazio' }[emTexto(x.valor, b)] ?? encurtar(emTexto(x.valor, b), 40)}.`, ''], { alvo, usa, volta: doLaco });
        // uma cor, um dia da semana: é um valor, e não um lugar aonde se vai
        else if (varianteSemDados(b.montao[String(indo)])) por(k, 'anda', agora(), 900, [deLa === null ? `${x.nome} começa com o valor ${nomeDele}.` : `${x.nome} era ${nomeDela} e agora é ${nomeDele}.`, ''], { alvo, usa });
        else if (deLa === null) {
          const raiz = arvore && indo !== null && filhosDe(b, indo).some((f) => f !== null) && semAtalho(b, indo) && !Object.keys(b.montao).some((o) => filhosDe(b, Number(o)).includes(indo));
          const novo = indo !== null && !a.montao[String(indo)];
          por(k, 'anda', agora(), 900, [indo === null ? `${x.nome} começa com o valor nulo.` : b.montao[String(indo)]?.campos?.mensagem && /^"/.test(nomeDele) && caiu ? `O erro fica guardado em ${x.nome}.` : novo && saida[saida.length - 1]?.tipo === 'nasce' ? `${x.nome} aponta para esse objeto.` : !velha && nomeDele === b.montao[String(indo)]?.classe ? `${x.nome} aponta para ${pelosCampos(indo!, b) ?? `um objeto ${nomeDele}`}.` : !velha && !filhosDe(b, indo!).length ? `${x.nome} aponta para ${falar(x.valor, b)}.` : `${x.nome} ${velha ? 'agora ' : ''}aponta para ${oNo(x.valor, b)}${raiz && literal(x.valor, b) !== RAIZ ? ', a raiz da árvore' : ''}.`, ''], { alvo });
        } else if (!arvore) {
          por(k, 'anda', agora(), 1000, [indo === null ? `${x.nome} agora é nulo.` : nomeDela === nomeDele ? (falar(x.valor, b) !== falar({ ref: deLa }, b) ? `${x.nome} agora aponta para ${falar(x.valor, b)}.` : `${x.nome} agora aponta para outro ${nomeDele === RAIZ || /^\p{Lu}/u.test(nomeDele) ? '' : 'objeto com o valor '}${nomeDele}.`) : filhosDe(b, indo).length ? `${x.nome} apontava para ${oNo({ ref: deLa! }, b.montao[String(deLa)] ? b : a)} e agora aponta para ${oNo(x.valor, b)}.` : `${x.nome} apontava para ${falar({ ref: deLa }, b.montao[String(deLa)] ? b : a)} e agora aponta para ${falar(x.valor, b)}.`, ''], { alvo, marco: 'descida' });
        } else {
          const lado = filhosDe(b, deLa).indexOf(indo);
          const campos = Object.entries(b.montao[String(deLa)]?.campos || {}).filter(([, v]) => v.tipo === 'nulo' || ehRef(v));
          // `p = se c { p.esq } senao { p.dir }`: vale o campo do lado que a pergunta escolheu
          // o trecho do passo para na chave: os dois lados estão no resto da linha
          const comeca = l.indexOf(trecho.trim());
          const inteira = comeca < 0 ? trecho : l.slice(comeca).replace(/\/\/[^"]*$/, '').trim();
          const lidos = /^[^={}]*=\s*se\b[^{]*\{([^{}]*)\}\s*senao\s*\{([^{}]*)\}/u.exec(inteira);
          const sim = minha?.vale ?? (minha?.perguntas?.length === 1 ? minha.perguntas[0].sim : undefined);
          const escrito = lidos && sim === undefined ? undefined : /\.([\p{L}\d_]+)[!?]?\s*;?$/u.exec(lidos ? lidos[sim ? 1 : 2].trim() : trecho)?.[1];
          // um nulo não diz de que campo veio: só o código diz qual deles foi lido
          const pelo = campos.some(([n]) => n === escrito) ? escrito! : ((indo !== null ? campos[lado]?.[0] : undefined) ?? '');
          const fora = alcance(b, deLa).size - 1 - alcance(b, indo ?? undefined).size;
          const lados = /^(esq|esquerda)$/i.test(pelo) ? 'vai para a esquerda' : /^(dir|direita)$/i.test(pelo) ? 'vai para a direita' : '';
          // só uma busca joga fora o outro lado: ela acabou de comparar o valor deste nó, e ninguém guardou o caminho de volta
          const antes = saida[saida.length - 1];
          const deste = (o?: Operando) => !!o?.de && 'objeto' in o.de && o.de.objeto === deLa;
          const comparou = !!antes?.conta && antes.tipo === 'compara' && /^([<>]=?|==|!=)$/.test(antes.conta.op) && (deste(antes.conta.esq) || deste(antes.conta.dir)) && antes.conta.dir.valor !== 'nulo';
          const guardado = Object.values(b.montao).some((o) => o.itens?.some((v) => v.ref === deLa));
          por(k, 'anda', agora(), 1300, [
            indo === null ? `${x.nome} agora é nulo${pelo && nomeDela !== RAIZ && !(lidos && !escrito) ? `: o campo ${pelo} do ${nomeDela} é nulo` : ''}.` : lados && nomeDele !== pelo ? `${x.nome} ${lados} e agora aponta para ${oNo(x.valor, b)}. ` : nomeDele === pelo ? `${x.nome} ${lados || `segue pelo campo ${pelo}`}. ` : `${pelo ? `Pelo campo ${pelo}, ` : ''}${x.nome} agora aponta para ${oNo(x.valor, b)}. `,
            indo !== null && fora > 0 && comparou && !guardado ? (fora === 1 ? '1 nó fica fora da busca.' : `${fora} nós ficam fora da busca.`) : '',
          ], { alvo, marco: 'descida' });
        }
      } else return false;
      return true;
    };
    const escrever = (para: Estado, dela = false) => {
      const veio = b.saida.slice(a.saida.length);
      const t = veio.trim();
      const pulou = veio.split('\n').length - 1;
      const c = voltou && !dela ? b.contas.find((x) => x.fundo === B && x.passo !== a.passo) : undefined;
      por(k, 'escreve', para, 1300, [t ? `O programa escreve: ${cortar(t.replace(/\n+/g, ' / '), 90)}` : pulou ? 'O programa pula uma linha.' : `O programa escreve ${veio.length === 1 ? 'um espaço' : `${veio.length} espaços`}.`, ''], { usa, marco: 'escrita', ...(c ? linhaDaConta(c, a) : {}) });
    };
    /** A função escreveu na última linha dela: isso aparece antes de ela voltar. */
    let jaEscreveu = false;
    /** As variáveis de fora que a última linha da função mudou. */
    const deFora = new Set<string>();
    /** Os objetos que a linha de quem chamou mudou no mesmo passo em que a última linha da função acabou. */
    let esperam = new Set<number>();
    /** A última linha de uma função que não devolve nada: o que ela mudou aparece nela, antes de a função acabar. */
    let permutou = false;
    /** `v[i], v[j] = v[j], v[i]`: os dois trocam de lugar de uma vez. Na última linha de uma função, antes de ela voltar. */
    const permutar = () => {
      const permuta = permutou || troca ? null : permutaEm(a, b);
      if (!permuta) return;
      permutou = true;
      const v = itens(b, permuta.id)!;
      const [x, y] = [oValor(v[permuta.q], b), oValor(v[permuta.p], b)];
      const d = b.desenhos.find((z) => z.id === permuta.id)!;
      contarTroca(permuta);
      feitos.add(permuta.id);
      por(k, 'permuta', agora(), 1200, [`${maiuscula(x)} e ${y} trocam de lugar. `, `Agora ${y} está na posição ${permuta.p} e ${x} na ${permuta.q}.`], { alvo: { pecas: [chaveDaCasa(d, b, pecas, 0, permuta.p), chaveDaCasa(d, b, pecas, 0, permuta.q)] }, marco: 'troca' });
      ultimaTroca.fim = saida.length;
    };
    const contarOFim = (dele: number | undefined) => {
      voltando = true;
      if (dele === undefined) permutar();
      // o construtor não devolve nada, e o que muda fora do objeto é da linha que o recebe: `fila.adicionar(novo Senha(x))`
      const mudou = (id: string) => Object.entries(b.montao[id].campos ?? {}).flatMap(([n, v]) => (a.montao[id]?.campos && !mesmo(a.montao[id].campos![n], v) ? [n] : []));
      if (A - B > 1) esperam = new Set(Object.keys(b.montao).filter((id) => a.montao[id] !== b.montao[id] && ((ns) => ns.length && !ns.some((n) => new RegExp(`(?:^|[^\\p{L}\\d_])${literalmente(n)}(?![\\p{L}\\d_])`, 'u').test(trecho)))(mudou(id))).map(Number));
      semFalar = esperam;
      porDentro(dele === undefined ? undefined : (id) => id === dele);
      if (esperam.size) disse([], [...esperam]);
      semFalar = new Set();
      const escritas = /^((?:[^=<>!"(]|\([^()]*\))+?)(?:(?:[-+*/%&|^]|\*\*|<<|>>)?=(?!=)|<-|\+\+|--)/.exec(trecho.trim().replace(/^caso\b[^:]*:\s*/, ''))?.[1].split(',').map((x) => x.trim()) ?? [];
      const daFuncao = a.quadros[a.quadros.length - 1].variaveis;
      for (const g of b.globais) {
        const velha = a.globais.find((v) => v.nome === g.nome);
        if (!escritas.includes(g.nome) || !velha || mesmo(velha.valor, g.valor) || daFuncao.some((v) => v.nome === g.nome)) continue;
        if (!apontar(g, velha, false)) guardar(g.nome, velha.valor, g.valor, { variavel: g.nome }, {});
        disse([g.nome]);
        deFora.add(g.nome);
      }
      voltando = false;
      if (b.saida.length > a.saida.length && !caiu && /^escreva\w*\(/i.test(trecho.trim())) {
        escrever({ ...estado, andares, saida: b.saida }, true);
        jaEscreveu = true;
      }
    };
    // `se x > maior { … }` no fim da função: a resposta aparece mesmo quando ela manda pular tudo
    if (noFim && minha?.perguntas?.length) perguntar(k, minha, a, { ...estado, andares }, { usa });
    if (noFim) contarOFim(obra);
    /** Quem mudou coisas numa linha do meio da volta, `isto.fim = isto.avanca(isto.fim)`, já contou tudo: quem está fora dela só espera. */
    let contouOFim = noFim;
    let doMeio = obra;
    /** A memória de antes da linha, quando a do meio da volta já mudou. */
    let comoEra: Passo | undefined;
    /** O que a função devolveu, enquanto a linha que o recebe não acaba, e o momento em que ele chegou. */
    let devolvido: { ref: number; em: number; fundo: number } | undefined;

    if (voltou) {
      const ate = emenda ? B - 1 : B;
      let valor: string | undefined;
      // `retorna a * b` e `retorna a > 0 e b > 0`: a conta aparece com os números antes de o valor sair
      const calado = !!item && seta;
      // `retorna fila.remover(0)`: o item sai antes de a função devolver, e não na linha de quem chamou
      const tirou = devolve && !calado ? mudadosNaLinha(a, b, trecho) : null;
      if (tirou) {
        voltando = true;
        porDentro((id) => tirou.has(id));
        voltando = false;
        for (const id of tirou) feitos.add(id);
        a = jaMudou(a, b, tirou);
      }
      const oDevolvido = devolve && /^[\p{L}_][\p{L}\d_.!]*$/u.test(devolve[1].trim()) ? devolve[1].trim().replace(/!/g, '').split('.').reduce<Valor | undefined>((v, campo, i) => (i ? (ehRef(v) ? a.montao[String(v.ref)]?.campos?.[campo] : undefined) : variavel(a, campo)), undefined) : undefined;
      const falhou = !devolve ? falhaDe(a, b, trecho) : null;
      if (calado) {
        // o item já apareceu com a resposta dele
      } else if (devolve && minha?.perguntas?.length) perguntar(k, minha, a, { ...estado, andares }, { usa });
      else if (devolve && minha?.calculos?.length) {
        const t = ps[k].devolve;
        if (t && t.contas.flat().length === minha.calculos.length) {
          t.contas.forEach((contas, i) => {
            naHora = { t, prontas: i + 1, k };
            if (contas.length) calcular(k, minha!, contas, a, { ...estado, andares }, { usa });
          });
        } else calcular(k, minha, minha.calculos, a, { ...estado, andares }, { usa });
      }
      if (devolve?.[1]) {
        valor = valorDito(minha?.deu, devolve[1].trim(), a, b);
      }
      /** Os nós que as chamadas desta volta já devolveram. */
      const montados: number[] = [];
      for (let d = A - 1; d >= ate && andares.length > 1; d--) {
        const c = b.contas.find((x) => x.fundo === d && x.passo !== a.passo);
        const saiu = andares[andares.length - 1];
        const doOutro = c?.partes.find((x) => new RegExp(`(^|[.])${literalmente(saiu.funcao)}\\(`).test(x.texto) && !dividir(x.texto))?.valor;
        const v = (valor ?? doOutro) === undefined ? undefined : dito(comNome((valor ?? doOutro)!, [b, a]));
        if (v !== undefined && d === A - 1) {
          const curto = encurtar(v, 22);
          andares = [...andares.slice(0, -1), { ...saiu, texto: curto, inteiro: undefined }];
          // `(x) => x + n`: a conta acabou de dizer quanto deu
          if (!item && !(seta && (minha?.calculos?.length || minha?.perguntas?.length))) por(k, 'devolve', { ...estado, andares }, 900, [`${saiu.titulo} devolve ${encurtar(v, 60)}.`, ''], { marco: 'retorno', valor: curto, todo: v, usa: lidas(true) });
        }
        const deCima = andares[andares.length - 2];
        if (v !== undefined) devolvidos = [...devolvidos.slice(-40), `${saiu.titulo} = ${encurtar(v, 22)}`];
        const aberto = deCima.inteiro ?? deCima.texto;
        const cheio = aberto.includes(VAO) ? aberto.replace(VAO, encurtar((v ?? '').replace(/^(?:a|uma) função\b.*$/, 'função'), 22)) : aberto;
        const deVolta = comOsPedacos(deVoltaA(devolve || falhou !== null ? a : jaMudou(a, b), d, porAltura[d]), d === ate ? b : a);
        // `retorna novo No(v, copia(no.prox))`: o que cada chamada devolve já está pronto, e a de fora ainda vai ligar um nó nele
        const montado = d > ate && devolve ? nodoDevolvido(d === A - 1 ? minha?.deu : c?.partes.find((x) => new RegExp(`(^|[.])${literalmente(saiu.funcao)}\\(`).test(x.texto) && !dividir(x.texto))?.valor, a, b, montados.at(-1)) : null;
        if (montado !== null) montados.push(montado);
        const antigo = montado === null ? deVolta : comODevolvidoDe(deVolta, b, montado);
        // `(f(x) - 32) * 5`: a conta com o que voltou, de dentro para fora. A do argumento já apareceu na ida
        const daVolta = c && contaDe(c, antigo, pecas);
        const comEla = (t: string) => saiu.funcao === 'função' || new RegExp(`(?:^|[^\\p{L}\\d_])${literalmente(saiu.funcao.replace(/^.*\./, ''))}(?:\\(|(?![\\p{L}\\d_]))`, 'u').test(t);
        const arvore = c?.calculos?.findLast((x) => !usadas.has(x) && comEla(x.texto));
        const usaEla = arvore ? arvore === c!.calculos!.at(-1) : !c?.calculos?.some((x) => !usadas.has(x)) && comEla(c?.partes.at(-1)?.texto ?? '');
        const conta = daVolta && usaEla && !daVolta.compara && !/ operador |^operador /.test(` ${saiu.funcao}`) ? daVolta.conta : undefined;
        const etapas = conta && arvore ? emEtapas([contasDe(arvore, (t) => origem(t, antigo, c!.partes, pecas))]) : [];
        if (conta && arvore) usadas.add(arvore);
        const ultima = d === ate && !emenda;
        // `x = 3 + f(2)` vira `x = 7`
        const guarda = /^[^=<>!]+ = /.exec(deCima.texto)?.[0] ?? '';
        andares = [...andares.slice(0, -2), { ...deCima, ...(conta && deCima.texto.includes(VAO) ? { texto: `${guarda}${conta.valor}`, inteiro: undefined } : { texto: comOVao(cheio, 40), inteiro: cheio }) }];
        const alt = conta && etapas.length < 2 && alternativas(conta.valor, [v ?? '', conta.esq.valor, String(Number(conta.esq.valor) + Number(conta.dir.valor))]);
        const para = ultima ? em(k + 1, { saida: jaEscreveu ? b.saida : a.saida }) : { ...estado, passo: antigo, andares, devolvidos };
        const principal = deCima.titulo === 'programa principal';
        const quem = principal ? 'o programa principal' : deCima.titulo;
        const lugar = c ? linhaDaConta(c, a) : a.quadros[d - 1] ? { linha: a.quadros[d - 1].linha, trecho: [0, 999] as [number, number] } : { linha: 0 };
        // quem chamou pode ser uma função pronta, que recebe o valor antes da linha: `nomes.ordenar(porAno)`
        const pronta = a.pronta && d === A - 1 ? a.pronta.nome : (d === A - 1 ? prontaEmVolta(a, de) : null) ?? funcaoPronta(de(a.arquivo)[lugar.linha - 1] || '', saiu.funcao);
        // `x = f(3)`: receber e guardar são o mesmo gesto
        const nova = ultima && !conta && c?.papel === 'guarda' ? /^(?:(?:var|const)\s+)?([\p{L}_][\p{L}\d_]*)\s*(?::[^=]*)?=\s*[\p{L}\d_.!?]+\(/u.exec((de(a.arquivo)[c.linha - 1] || '').slice(c.coluna - 1))?.[1] : undefined;
        const guardado = nova && variavel(b, nova) && (variavel(b, nova)!.texto ?? falar(variavel(b, nova)!, b)) === v ? nova : undefined;
        if (guardado) jaGuardou = guardado;
        // `filtrar((a) => combina(molde, a))`: a função escrita ali só passa a resposta adiante, e quem a usa é a pronta
        const adiante = (n: number) => (n > 0 && a.quadros[n - 1]?.funcao === 'anônima' && a.quadros.length > n ? porAltura[n]?.pronta : undefined);
        const doItem = !item && v !== undefined ? adiante(d + 1) : undefined;
        if ((calado && d === A - 1) || (d === A - 1 && d > ate && v !== undefined && !etapas.length && adiante(d))) {
          // quem chamou é a função pronta, que ainda tem o que fazer com a resposta
        } else if (doItem) por(k, 'volta', para, 1100, fraseDoItem(doItem, porAltura[d + 1], v), { valor: encurtar(v!, 22), marco: 'retorno', ...lugar });
        else if (item && d === A - 1) por(k, 'volta', para, 1100, fraseDoItem(item, a, v), { valor: v === undefined ? undefined : encurtar(v, 22), marco: 'retorno', ...lugar });
        else if (a.pronta && d === A - 1 && v !== undefined) {
          const [diz, fim] = fraseDoItem(a.pronta, a, v);
          por(k, 'volta', para, 1300, [comparaDois(a.pronta) ? `${a.pronta.nome} recebe ${diz}` : diz, fim], { valor: encurtar(v, 22), todo: v, marco: 'retorno', ...lugar });
        } else if (falhou !== null) por(k, 'volta', para, 1300, d === A - 1 ? [`${saiu.titulo} falhou${falhou.diz ? `: ${falhou.diz}` : ''}. `, d === ate ? falhou.pegue : ''] : [`${saiu.titulo} também termina por causa do erro. `, d === ate ? falhou.pegue : ''], { marco: 'retorno', ...lugar });
        else if (v === undefined && d === A - 1 && geradora(a, a.quadros[A - 1].funcao)) {
          const oque = /^\s*produzir\s+(.*?)\s*;?$/.exec(trecho)?.[1];
          const partes = oque?.replace(/^\((.*)\)$/, '$1').split(/\s*,\s*/).map((x) => variavel(a, x)?.texto ?? (/^-?[\d.]+$|^"[^"]*"$/.test(x) ? x : undefined)) ?? [];
          const vale = partes.length && partes.every((x) => x !== undefined) ? (oque![0] === '(' ? `(${partes.join(', ')})` : partes[0]!) : null;
          por(k, 'volta', para, 1300, oque ? [`${saiu.titulo} produz ${vale === null ? 'mais um valor' : encurtar(vale, 40)}. `, 'A função para neste ponto e continua na próxima chamada.'] : [`${saiu.titulo} terminou e não produz mais valores.`, ''], { marco: 'retorno', ...lugar });
        } else if (v === undefined && /^novo /.test(saiu.funcao) && ehRef(variavel({ ...a, quadros: a.quadros.slice(0, d + 1) }, 'isto'))) {
          const novo = variavel({ ...a, quadros: a.quadros.slice(0, d + 1) }, 'isto')!;
          prontos.add(novo.ref!);
          por(k, 'volta', para, 900, [`O objeto ${falar(novo, para.passo.montao[String(novo.ref)] ? para.passo : jaMudou(a, b))} está pronto. Volta para ${quem}.`, ''], { alvo: { objeto: novo.ref!, pecas: [`no:${novo.ref}`] }, marco: 'retorno', ...lugar });
        } else if (v === undefined) por(k, 'volta', para, 620, [`${saiu.titulo} terminou. Volta para ${quem}.`, ''], { marco: 'retorno', ...lugar });
        else {
          const [primeira] = etapas;
          const ditas = primeira?.linhas.map(fraseDaLinha) ?? [];
          por(k, 'volta', para, 1500 + 500 * Math.max(0, ditas.length - 1), conta
            ? [`${principal ? 'O programa principal' : quem} recebe o resultado ${encurtar(v, 22)}. ${ultimasQueCabem(ditas).slice(0, -1).map((x) => `${x} `).join('')}`, ditas.at(-1) ?? fraseDaConta(conta)]
            : [`${pronta ?? (principal ? 'O programa principal' : quem)} recebe ${/^(?:(?:a|uma) função|a raiz)\b/.test(v) ? '' : 'o resultado '}${encurtar(v, 60)}${guardado ? ` e guarda em ${guardado}` : ''}.`, ''],
          { conta: primeira ? contaDaLinha(primeira.linhas.at(-1)!) : conta, ...((ditas.length > 1 || primeira?.linhas[0]?.bits || primeira?.linhas[0]?.chama) && { linhas: primeira.linhas }), valor: encurtar(v, 22), todo: v, ...lugar, marco: 'retorno', pergunta: alt ? { texto: `Quanto dá ${conta!.esq.valor} ${comoSeDiz(conta!.op)} ${conta!.dir.valor}?`, ...alt } : undefined });
          for (const f of etapas.slice(1)) mostrarConta(k, f, para, emFrases, lugar);
        }
        // `retorna [f(x), a * b]`: a linha de quem esperava também acabou, e ela tinha outras contas
        const sobram = ultima ? [] : (c?.calculos ?? []).filter((x) => !usadas.has(x) && !facil(x));
        for (const x of sobram) usadas.add(x);
        if (sobram.length && v !== undefined) calcular(k, c!, sobram, antigo, { ...estado, andares }, lugar);
        // `se f(a) * f(b) <= 0`: com o valor em mãos, a pergunta. Só `se ehPrimo(n)` a volta já respondeu
        if (d === A - 1 && ehRef(oDevolvido)) {
          devolvido = { ref: oDevolvido.ref, em: saida.length - 1, fundo: d };
          const { para: naVolta } = saida[saida.length - 1];
          if (emenda && naVolta.passo.quadros.length === d) naVolta.passo = comODevolvido(naVolta.passo, a, oDevolvido.ref);
        }
        const falta = c?.perguntas?.length ? oQueFalta(c) : undefined;
        const so = falta?.perguntas!.length === 1 && !!falta.perguntas![0].chama && !falta.perguntas![0].nega;
        if (falta?.perguntas!.length && !so && v !== undefined) perguntar(k, falta, antigo, { ...para, andares }, lugar);
        else if (so && falta!.papel === 'enquanto' && falta!.vale) novaVolta = true;
        // a linha de quem recebeu era a última de uma função que não devolve nada: o que ela mudou aparece nela
        if (d > ate && !contouOFim && falhou === null && !/\bretorna\b/.test(doQuadro(d)) && !deSeta(d)) {
          const [deTodos, dela, contaDela, linhaDela] = [a, trecho, minha, feita];
          const quadro = a.quadros[d - 1];
          a = antigo;
          recebe = lugar.linha ? (lugar as { linha: number; trecho: [number, number] }) : null;
          trecho = doQuadro(d).trim().replace(/^.*\}\s*/, '');
          [minha, feita, daqui, mostrada] = [c, daVolta && !daVolta.compara ? daVolta : null, antigo, !!conta];
          lerLinha();
          doMeio = /^(novo |construtor$)/.test(quadro.funcao) ? isto(quadro) : undefined;
          contarOFim(doMeio);
          contouOFim = true;
          comoEra = deTodos.cena ?? deTodos;
          [a, trecho, minha, feita, daqui, mostrada, recebe] = [jaMudou(deTodos, b), dela, contaDela, linhaDela, deTodos, false, null];
          lerLinha();
        }
        if (ultima) [minha, feita, daqui, mostrada, recebe] = [c, daVolta && !daVolta.compara ? daVolta : null, antigo, !!conta && !(calado && d === A - 1), lugar.linha ? (lugar as { linha: number; trecho: [number, number] }) : null];
        // o que o quadro de cima devolve, se a linha dele era `retorna`
        valor = /\bretorna\b/.test(doQuadro(d)) || deSeta(d) ? (valorDito(c?.deu, '', antigo, b) ?? c?.partes[c.partes.length - 1]?.valor ?? v) : undefined;
      }
      if (calado && saida.length > antesDaqui) estado = { ...estado, andares, passo: em(k + 1).passo };
      if (!emenda) andares = andares.slice(0, Math.max(1, B));
      // dali em diante quem fala é a linha que recebeu
      if (!recebe && !emenda && saida.length > antesDaqui && a.quadros[B - 1]?.linha) recebe = { linha: a.quadros[B - 1].linha, trecho: [0, 999] };
      if (recebe) {
        const t = de(a.arquivo)[recebe.linha - 1] || '';
        trecho = t.slice(...recebe.trecho).trim().replace(/^.*\}\s*/, '');
        lerLinha();
      }
    }

    // `atende(fila.remover(0))` e `se pilha.removerUltimo() != 0`: o item sai antes de a chamada começar e de a pergunta ser respondida
    const pergunta = /^(?:\}\s*)?(?:senao\s+)?(?:se|enquanto)\b[^{]*/.exec(trecho)?.[0];
    const sai = !voltou && !caiu && (chamou || pergunta) ? mudadosNaLinha(a, b, pergunta ?? trecho) : null;
    if (sai && [...sai].some((id) => (b.montao[String(id)]?.itens ?? b.montao[String(id)]?.entradas ?? []).length < (a.montao[String(id)]?.itens ?? a.montao[String(id)]?.entradas ?? []).length)) {
      voltando = true;
      porDentro((id) => sai.has(id));
      voltando = false;
      for (const id of sai) feitos.add(id);
      a = jaMudou(a, b, sai);
      estado = { ...estado, passo: jaMudou(estado.passo, b, sai) };
    }

    if (chamou) {
      const fora = emenda ? { ...a, quadros: a.quadros.slice(0, B - 1) } : a;
      const q = fora.quadros[fora.quadros.length - 1];
      for (let i = fora.quadros.length; i < B; i++) {
        const novo = b.quadros[i];
        // `f().guardar(novo No(3))`: o objeto que a chamada vai receber ainda está sendo feito
        if (novo.funcao === 'construtor') {
          estado = { ...em(k + 1), andares };
          break;
        }
        const titulo = tituloDe(b, i, recebidas(novo));
        const semVao = andares;
        const deCima = andares[andares.length - 1];
        const nomeDela = nomeDaChamada(b, i);
        const deQual = nomeDela.replace(/^.*\./, '');
        const inteira = emenda || !/(^retorna|[=(,+*/[-])\s*se\s/.test(trecho) ? null : ladoEscolhido(l, Math.max(0, l.indexOf(trecho.trim())), deQual);
        const base = emenda ? (deCima.inteiro ?? deCima.texto) : instrucaoCom((inteira ?? trecho).trim(), deQual).replace(/;$/, '').replace(/^(retorna|se|enquanto|senao se)\s+/, '');
        if (b.pronta && novo.funcao === 'anônima' && i === B - 1) {
          andares = [...andares, { funcao: novo.funcao, titulo: b.pronta.nome, texto: '' }];
          pegarItem(k, b);
          continue;
        }
        const e = abrirVao(base, deQual, fora);
        const simples = recebidas(novo).filter((v) => !ehRef(v.valor));
        // o que a chamada devolver é o que esta devolve
        const conta = e.vao === VAO && /^retorna\b/.test(emenda ? doQuadro(i) : trecho) ? `devolve ${VAO}` : e.vao;
        const guardou = q?.variaveis.filter((v) => !deCima.recebeu?.includes(v.nome) && !new RegExp(`^${literalmente(v.nome)}\\s*=`, 'u').test(conta)) ?? [];
        andares = [...andares.slice(0, -1), { ...deCima, texto: comOVao(conta, 40), inteiro: conta, ...(i === fora.quadros.length && q && { tem: resumoDoQuadro(guardou), volta: resumoDoQuadro(guardou.filter((v) => usaEm(depoisDe(a.arquivo, q.linha), v.nome))) }) }, { funcao: nomeDela, titulo, texto: resumoDoQuadro(novo.variaveis), recebeu: recebidas(novo).map((v) => v.nome) }];
        if (i < B - 1) continue;
        const recursiva = q?.funcao === novo.funcao && deCima.titulo !== 'programa principal' && novo.funcao !== 'anônima';
        const naLinha = (q && q.linha ? de(a.arquivo)[q.linha - 1] : l) || '';
        const pronta = b.pronta?.nome ?? prontaEmVolta(b, de) ?? funcaoPronta(naLinha, novo.funcao);
        // `se n < 2 { … } senao { f(n / 2) }`: a pergunta que levou à chamada vem antes dela
        const linhaDela = daqueleComeco.get((emenda ? porAltura[i] : a)?.passo ?? -1);
        const escolhe = /(?:^retorna|[=(,+*/[-])\s*se\s/.exec(emenda ? doQuadro(i) : trecho)?.index;
        const chama = (emenda ? doQuadro(i) : trecho).search(new RegExp(`(?:^|[^\\p{L}\\d_])${literalmente(deQual)}\\(`, 'u'));
        if (linhaDela?.fundo === i) {
          const deFora = emenda ? (porAltura[i] ?? fora) : a;
          const la = emenda || a !== ps[k] ? linhaDaConta(linhaDela, a) : {};
          const antesDela = { ...estado, andares: semVao };
          const feitas = perguntadas.get(linhaDela) ?? 0;
          const ps1 = linhaDela.perguntas ?? [];
          // `se m[i] == 0 e visita(i)`: o que veio antes da chamada foi respondido com a memória de antes dela
          const nela = ps1.findIndex((x, n) => n >= feitas && (x.chama === deQual || JSON.stringify(x).includes(`${deQual}(`)));
          const ate = nela >= 0 ? nela : escolhe !== undefined && (chama < 0 || escolhe < chama) ? ps1.length : feitas;
          if (ate > feitas) {
            nomearObjetos(linhaDela, deFora);
            const todas = ate === ps1.length;
            perguntar(k, { ...linhaDela, perguntas: ps1.slice(feitas, ate), ...(!todas && { papel: undefined, vale: undefined, pulou: false }) }, deFora, antesDela, la);
          }
          // a chamada que é a própria pergunta responde por ela
          if (ate > feitas || nela >= 0) perguntadas.set(linhaDela, ate);
          const recebidos = paraReceber(linhaDela, emenda || a !== ps[k] ? doQuadro(i) : trecho, deQual, recebidas(novo).filter((v) => v.nome !== 'isto'));
          const abrem = recebidos.filter((x) => x.valor[0] !== '[' && (!facil(x) || x.texto.includes('(')));
          for (const x of recebidos) usadas.add(x);
          if (abrem.length) calcular(k, linhaDela, abrem, deFora, { ...estado, andares: semVao }, la);
        }
        const verbo = !titulo.endsWith(')') && ehPropriedade(naLinha, novo.funcao) ? 'lê' : /^operador /.test(novo.funcao) ? 'calcula' : /^novo /.test(novo.funcao) ? 'cria um objeto com' : 'chama';
        const com = lista(simples.slice(0, 4).map((v) => `${v.nome} = ${cortar(v.valor.texto!, 18)}`));
        const aosPoucos = !!geradora(b, novo.funcao);
        // quem entrega aos poucos já rodou um pedaço quando tem mais variáveis do que recebeu
        const segue = aosPoucos && recebidas(novo).some((v) => v.nome !== 'isto' && !geradora(b, novo.funcao)!.includes(v.nome));
        if (!segue && !/^novo /.test(novo.funcao)) contagem.chama++;
        caminho = [];
        // numa recursão de nomes compridos a frase cita três chamadas: a classe já está na cena
        const longa = recursiva && deCima.titulo.length * 2 + titulo.length > 72;
        const diz = (t: string) => (longa && /"/.test(t) ? soONome(t) : t);
        por(k, 'chama', em(k + 1), 1500, [
          `${pronta ?? (deCima.titulo === 'programa principal' ? 'O programa' : diz(deCima.titulo))} ${aosPoucos ? `pede ${segue ? 'o próximo' : 'o primeiro'} valor de` : verbo} ${diz(titulo)}. `,
          segue ? 'A função continua de onde parou.' : recursiva && new RegExp(`\\bsuper\\.${literalmente(novo.funcao)}\\s*\\(`, 'u').test(naLinha) ? `Esse método está escrito na classe ${classeNaLinha(b.arquivo, b.linha) ?? 'mãe'}.` : recursiva ? `Quando terminar, volta para ${diz(deCima.titulo)}.` : com ? `${simples.length > 1 ? 'Parâmetros' : 'Parâmetro'}: ${com}.` : '',
        ], { marco: 'chamada', usa: emenda ? undefined : lidas(true), ...((emenda || a !== ps[k]) && q ? { linha: q.linha, trecho: [0, 999] as [number, number] } : {}) });
      }
      continue;
    }

    if (minha && !voltou && /^(se|enquanto|ate|faz)$/.test(minha.papel ?? '')) {
      const segue = !!minha.vale && (!!trocaEm(ps, k + 1) || (!!ps[k + 2] && !!permutaEm(b, ps[k + 2])));
      if (!perguntar(k, minha, a, em(k + 1), { usa, segue })) estado = em(k + 1);
      continue;
    }
    if (minha?.papel === 'escolha' && minha.caso) {
      const o = minha.olhado!;
      const v = cortar(ehDados(o) ? comoVariante(o.valor) : mostrar(o), 40);
      por(k, 'decide', em(k + 1), 1300, [`${o.texto === v ? 'O valor' : o.texto} é ${v}. `, minha.caso === 'padrao' ? 'Nenhum caso é igual, então entra no padrao.' : `Entra no caso ${minha.caso}.`], { usa, vale: true, linhas: [{ esq: { valor: v, nome: o.texto, de: origem(o.texto, daqui, minha.partes, pecas) }, fecho: minha.caso === 'padrao' ? 'padrao' : `caso ${minha.caso}`, bom: true }], marco: 'comparação' });
    }
    // o que a linha pergunta e calcula antes de guardar: `v.adicionar(a + b)`, `maior = a > b`
    if (minha && !mostrada && !devolve) {
      if (!voltou && minha.perguntas?.length) perguntar(k, minha, daqui, { ...estado, andares });
      const abertas = (minha.calculos ?? []).filter((x) => !usadas.has(x) && !(minha!.papel === 'guarda' && (x.texto === fonte || x.texto === fonte.replace(/^\((.*)\)$/, '$1'))) && !facil(x));
      if (abertas.length) calcular(k, minha, abertas, daqui, { ...estado, andares }, { usa });
    }
    const falha = !voltou ? falhaDe(a, b, trecho) : null;
    if (falha !== null) por(k, 'guarda', { ...estado, andares }, 1200, [`Falhou${falha.diz ? `: ${falha.diz}` : ''}. `, falha.pegue], { marco: 'mudança' });

    // uma troca: tira um, passa o outro, põe o que ficou fora
    if (!troca) {
      const parada = trocaParada(ps, k);
      if (parada) {
        const d = b.desenhos.find((x) => x.id === parada.id)!;
        por(k, 'guarda', em(k + 1), 1000, [`A posição ${parada.p} troca com ela mesma: nada muda.`, ''], { alvo: { pecas: [chaveDaCasa(d, b, pecas, 0, parada.p)] } });
        quieto = k + 2;
        continue;
      }
      const t2 = trocaGuardada(ps, k, de(b.arquivo)[b.linha - 1] || '');
      if (t2) {
        contarTroca(t2);
        troca = t2;
        por(k, 'troca', { ...estado, troca }, 700, [`${maiuscula(oValor(itens(a, t2.id)![t2.p], a))} da posição ${t2.p} já está guardado em ${t2.nome}.`, ''], { marco: 'troca' });
      }
    }
    if (!troca) {
      const t = trocaEm(ps, k);
      if (t) {
        contarTroca(t);
        troca = t;
        por(k, 'troca', em(k + 1), 800, [`Guarda em ${t.nome} ${oValor(itens(a, t.id)![t.p], a)} da posição ${t.p}.`, ''], { marco: 'troca' });
        continue;
      }
    } else {
      const v = itens(b, troca.id)!;
      if (troca.fase === 1) {
        troca = { ...troca, fase: 2 };
        por(k, 'troca', em(k + 1), 800, [`A posição ${troca.p} recebe ${oValor(v[troca.p], b)}.`, '']);
      } else {
        const t = troca;
        const atual = pecas[t.id].slice();
        if (atual.length) [atual[t.p], atual[t.q]] = [atual[t.q], atual[t.p]];
        pecas = { ...pecas, [t.id]: atual };
        troca = null;
        por(k, 'troca', em(k + 1), 900, [`A posição ${t.q} recebe ${oValor(v[t.q], b)} que estava em ${t.nome}. A troca terminou.`, '']);
        ultimaTroca.fim = saida.length;
      }
      continue;
    }
    permutar();

    // `var x = fila.remover(0)`: o item sai da fila, e só depois a variável o recebe
    const saem = !voltou && fonte ? mudadosNaLinha(a, b, fonte) : null;
    const itensDe = (p: Passo, id: number) => (p.montao[String(id)]?.itens ?? p.montao[String(id)]?.entradas ?? []).length;
    if (saem && [...saem].some((id) => itensDe(b, id) < itensDe(a, id))) {
      porDentro((id) => saem.has(id));
      for (const id of saem) feitos.add(id);
    }

    // `var p` dentro de uma função é outra variável, mesmo quando fora dela existe uma com esse nome
    const minhas = (p: Passo) => new Set(B > 1 ? p.quadros[B - 1]?.variaveis.map((v) => v.nome) : []);
    const [antesDela, depoisDela] = [minhas(a), minhas(b)];
    const va = variaveisDe(B < A ? { ...a, quadros: a.quadros.slice(0, B) } : a).filter((v) => B < A || !a.saindo?.includes(v.nome)).filter((v) => antesDela.has(v.nome) || !depoisDela.has(v.nome));
    // num `escolha`, a máquina guarda lugar para os nomes de todos os casos: `cena` traz só os do caso que entrou
    let mudaram = variaveisDe(b).filter((x) => {
      const velha = va.find((v) => v.nome === x.nome);
      // `para _ em 0..3`: o nome diz que o valor não interessa
      return !((velha && mesmo(velha.valor, x.valor)) || /^_+$/.test(x.nome) || x.nome === jaGuardou || deFora.has(x.nome));
    });
    const eraDe = (nome: string) => va.find((v) => v.nome === nome)?.valor;
    // o `leia` pergunta antes de receber: a variável só muda depois
    const perguntou = !voltou && !chamou && b.saida.length > a.saida.length && /\bleia\b/.test(trecho);
    if (perguntou) escrever({ ...estado, saida: b.saida });
    // `a, b = b, a % b`: as contas usam os valores de antes, e as duas mudam juntas
    if (mudaram.length > 1 && !/^(para|var|const)\b/.test(trecho) && /^[^=<>!"(]+,[^=<>!"]+=(?!=)/.test(trecho) && mudaram.every((x) => eraDe(x.nome))) {
      const [x, y] = mudaram;
      const diz = (v: Valor) => encurtar(falar(v, b), 26);
      const trocaram = mudaram.length === 2 && mesmo(eraDe(x.nome), y.valor) && mesmo(eraDe(y.nome), x.valor);
      const agoraSao = lista(mudaram.slice(0, 4).map((v) => `${v.nome} ${ehRef(v.valor) ? 'aponta para' : 'vale'} ${diz(v.valor)}`));
      por(k, 'guarda', em(k + 1), 1200, trocaram ? [`${x.nome} e ${y.nome} trocam de valor. `, `Agora ${agoraSao}.`] : [`As ${mudaram.length === 2 ? 'duas' : mudaram.length} variáveis mudam ao mesmo tempo. `, `Agora ${agoraSao}.`], { alvo: { pecas: mudaram.map((v) => (ehRef(v.valor) ? `no:${v.valor.ref}` : `var:${v.nome}`)) }, marco: 'mudança' });
      for (const v of mudaram) if (ehRef(v.valor)) feitos.add(v.valor.ref);
      disse(mudaram.map((v) => v.nome));
      mudaram = [];
    }
    const desmonta = mudaram.length > 1 && /^(var|const|para(\s+cada)?)\s*\(/.test(trecho);
    // as partes de um par que já tinham valor mudam juntas: uma nova ao lado de uma velha seria um par que não existe
    if (desmonta && (/^para\b/.test(trecho) || mudaram.some((x) => variavel(a, x.nome)))) {
      const nomes = mudaram.map((v) => v.nome);
      const valores = lista(mudaram.map((v) => encurtar(falar(v.valor, b), mudaram.length > 2 ? 18 : 28)));
      const vez = /^para\b/.test(trecho) ? ` ${primeira() ? 'os primeiros' : 'os próximos'} valores:` : '';
      const alvo = { pecas: mudaram.flatMap((v) => (ehRef(v.valor) ? [`no:${v.valor.ref}`, `bloco:${v.valor.ref}`] : [`var:${v.nome}`])) };
      por(k, vez ? 'indice' : 'guarda', em(k + 1), 1200, [`${lista(nomes)} recebem${vez} ${valores}.`, ''], { alvo, usa, marco: vez ? 'volta' : 'mudança' });
      for (const v of mudaram) if (ehRef(v.valor)) feitos.add(v.valor.ref);
      disse(nomes);
      deram.add(laco);
      dadas.set(laco, voltaDe() + 1);
      mudaram = [];
    }
    for (const [indiceDela, x] of mudaram.entries()) {
      const velha = va.find((v) => v.nome === x.nome);
      porVir = new Set(desmonta ? mudaram.slice(indiceDela + 1).map((v) => v.nome) : []);
      const doLaco = new RegExp(`^para\\s+(?:cada\\s+)?${x.nome}\\s+em\\b`, 'u').test(trecho);
      if (apontar(x, velha, doLaco)) {
        // a frase dela já saiu
      } else if (/^para\b/.test(trecho) && !doLaco) {
        const aponta = b.desenhos.some((d) => d.apontados?.some((z) => z.nome === x.nome));
        por(k, 'indice', agora(), aponta ? 520 : 760, [`${x.nome} ${primeira() ? 'começa com o valor' : 'passa a valer'} ${encurtar(x.valor.texto!, 40)}.`, ''], { alvo: { variavel: x.nome }, ...(b.desenhos.some((d) => !d.espera && inteiras(d).length) && { usa }), marco: 'volta' });
      } else if (doLaco) {
        const saiu = deOndeSai(trecho, voltaDe(), a, pecas);
        por(k, 'indice', agora(), 900, [`${x.nome} recebe o ${primeira() ? 'primeiro' : 'próximo'} valor${saiu ? ` de ${encurtar(saiu.de, 24)}` : ''}: ${cortar(x.valor.texto!, 40)}.`, ''], { alvo: { variavel: x.nome }, usa: saiu?.pecas.length ? saiu.pecas : usa, marco: 'volta' });
      } else guardar(x.nome, velha?.valor, x.valor, { variavel: x.nome }, {});
      disse([x.nome]);
    }

    porVir = new Set();
    if (mudaram.length) {
      deram.add(laco);
      dadas.set(laco, voltaDe() + 1);
    }
    if (!contouOFim) porDentro();
    else if (doMeio !== undefined) porDentro((id) => id !== doMeio);
    else if (esperam.size) {
      semFalar = new Set(Object.keys(b.montao).map(Number).filter((id) => !esperam.has(id)));
      porDentro((id) => esperam.has(id) || b.desenhos.some((d) => d.id === id && d.doPrograma && d.cobre?.some((x) => esperam.has(x))));
    }

    if (b.saida.length > a.saida.length && !perguntou && !jaEscreveu) escrever(em(k + 1));
    if (B > 1 && andares.length === B && saida.length > antesDaqui && !voltou) {
      const texto = resumoDoQuadro(topo.variaveis);
      if (texto && texto !== andares[B - 1].texto) {
        andares = [...andares.slice(0, -1), { ...andares[B - 1], texto, inteiro: undefined }];
        const u = saida[saida.length - 1];
        u.para = { ...u.para, andares };
      }
    }
    // `t = fila.tira()`: quando a variável recebe o valor, ele já saiu da fila
    const daVariavel = ditos.find((x) => x.nomes.some((n) => !deFora.has(n)))?.em ?? Infinity;
    for (const x of ditos) if (x.ids.length) x.em = Math.min(x.em, daVariavel);
    let vistos = new Map<Passo, Passo>();
    let faltavam = 0;
    for (let i = antesDaqui; i < saida.length - 1 && ditos.length; i++) {
      const { para } = saida[i];
      const faltam = ditos.filter((x) => x.em > i);
      // `caso Pergunte(q, s, n)`: cada variável aparece quando a frase dela chega
      if (faltam.length !== faltavam) vistos = new Map();
      faltavam = faltam.length;
      const [nomes, ids] = [new Set(faltam.flatMap((x) => x.nomes)), new Set(faltam.flatMap((x) => x.ids))];
      if (!nomes.size && !ids.size) continue;
      const chave = para.passo;
      let passo = vistos.get(chave);
      if (!passo) vistos.set(chave, (passo = aindaSem(chave, nomes, ids, comoEra ?? a.cena ?? a, B)));
      if (passo === chave) continue;
      const jaDitos = camposDitos.filter((x) => x.em <= i && ids.has(x.id) && passo!.montao[String(x.id)]?.campos);
      if (jaDitos.length) {
        passo = { ...passo, montao: { ...passo.montao } };
        for (const { id, campo, valor } of jaDitos) passo.montao[String(id)] = { ...passo.montao[String(id)], campos: { ...passo.montao[String(id)].campos, [campo]: valor } };
      }
      // cada valor continua na peça em que estava
      const voltam = [...ids].filter((id) => pecasAntes[id] && passo!.montao[String(id)] !== chave.montao[String(id)]);
      [para.passo, para.pecas] = [passo, voltam.length ? { ...para.pecas, ...Object.fromEntries(voltam.map((id) => [id, pecasAntes[id]])) } : para.pecas];
    }
    if (devolvido) {
      const vistos = new Map<Passo, Passo>();
      for (const { para } of saida.slice(devolvido.em)) {
        if (para.passo.quadros.length !== devolvido.fundo) break;
        const chave = para.passo;
        if (!vistos.has(chave)) vistos.set(chave, comODevolvido(chave, a, devolvido.ref));
        para.passo = vistos.get(chave)!;
      }
    }
    if (saida.length === antesDaqui) estado = em(k + 1);
    else estado = { ...saida[saida.length - 1].para, passo: b, andares, troca, pecas, juntadas, saida: b.saida, devolvidos };
  }

  const u = ps.length - 1;
  if (r.acaba && r.truncado) {
    // um laço sem fim: o erro do limite não é de nenhuma linha que a cena mostrou
    por(Math.max(0, u - 1), 'fim', em(u, { fim: true, saida: ps[u].saida }), 2400, [r.erro ? 'O programa não termina. ' : 'A gravação termina aqui, antes do fim do programa. ', r.erro ? 'Confira a condição de parada.' : ''], { marco: 'fim', linha: 0, trecho: [0, 0] });
  } else if (r.acaba && r.pede) {
    const pergunta = r.saida.trimEnd().split('\n').pop()?.trim() ?? '';
    por(u, 'pede', { ...em(u), saida: r.saida }, 900, ['O programa espera uma resposta. ', pergunta && !r.saida.endsWith('\n') ? cortar(pergunta, 70) : ''], { marco: 'fim' });
  } else if (r.acaba && r.erro) {
    const linha = r.erro.linha || ps[u].linha;
    por(u, 'erro', { ...em(u), saida: r.saida }, 2400, [`O programa parou com um erro na linha ${linha}. `, `${maiuscula(cortar(r.erro.mensagem, 150))}.`], { marco: 'erro', linha, trecho: [0, 999] });
  } else if (r.acaba) {
    const um = (n: number, s: string, p: string) => (n ? [`${n.toLocaleString('pt-BR')} ${n === 1 ? s : p}`] : []);
    const QUE: Record<string, string> = { vetor: 'itens de vetor', texto: 'letras de texto', objeto: 'campos de objeto', dicionario: 'valores de dicionário' };
    const guardados = [...dosDados.values()].reduce((n, x) => n + x, 0);
    // o programa que conta as próprias comparações conta as dos dados, e não as do laço
    const deQue = guardados && guardados < contagem.compara ? ` (${guardados.toLocaleString('pt-BR')} com ${lista([...dosDados.keys()].map((t) => QUE[t]))})` : '';
    const contas = r.comeca ? [...um(contagem.compara, 'comparação', 'comparações').map((x) => x + deQue), ...um(contagem.troca, 'troca', 'trocas'), ...um(contagem.chama, 'chamada', 'chamadas')] : [];
    por(Math.max(0, u - 1), 'fim', em(u, { fim: true, saida: r.saida }), 1800, [`Fim do programa. `, contas.length ? `${contas[0].startsWith('1 ') ? 'Foi' : 'Foram'} ${lista(contas)}.` : ''], { marco: 'fim', linha: 0, trecho: [0, 0] });
  }
  // o lugar que a maior faixa pede fica guardado do começo ao fim: a cena não pula quando ela aparece
  // (no computador, duas perguntas ficam lado a lado; as casas de bits, sempre uma embaixo da outra)
  const placa: [number, number] = [1, 1];
  for (const { linhas } of saida) {
    if (!linhas) continue;
    const n = linhas.reduce((t, x) => t + (x.bits ? 3 : 1), 0);
    [placa[0], placa[1]] = [Math.max(placa[0], Math.min(4, n > linhas.length ? n : Math.ceil(n / 2))), Math.max(placa[1], Math.min(4, n))];
  }
  if (placa[1] > 1) for (const e of saida) [e.de.placa, e.para.placa] = [placa, placa];
  if (!saida.length) por(u, 'guarda', em(u), 1200, [ps[u].explicacao ? `${maiuscula(ps[u].explicacao)}.` : `O programa está na linha ${ps[u].linha}.`, '']);
  // com o trecho inteiro na mão, as chamadas de uma recursão que se divide
  if (r.comeca && r.acaba) anotarRecursao(ps, saida, (p) => de(p.arquivo)[p.linha - 1] ?? '');
  return saida;
}

/** `é uma tabela de 5 linhas e 5 colunas.`, `é um dicionário vazio.` */
function dizer(d: Desenho, p: Passo): string {
  const o = p.montao[String(d.id)];
  const n = (o?.itens || o?.entradas || []).length;
  if (d.forma === 'matriz') {
    // cada linha da tabela é uma chave: para o programa, ele é um dicionário
    if (d.chavesDasLinhas) return dizer({ ...d, forma: 'dicionário', chavesDasLinhas: undefined }, p);
    const cols = d.grade!.map((l) => p.montao[String(l)]?.itens?.length ?? 0);
    const col = Math.max(0, ...cols);
    if (!col) return n === 1 ? 'é um vetor com um vetor vazio.' : `é um vetor com ${n.toLocaleString('pt-BR')} vetores vazios.`;
    return cols.every((c) => c === col) ? `é uma tabela de ${n} ${n === 1 ? 'linha' : 'linhas'} e ${col} ${col === 1 ? 'coluna' : 'colunas'}.` : `é uma tabela de ${n} ${n === 1 ? 'linha' : 'linhas'}.`;
  }
  if (d.forma === 'vetor') {
    const numeros = o?.itens?.every((x) => x.tipo === 'inteiro' || x.tipo === 'real');
    // poucos valores: dizer quais é melhor do que dizer quantos
    const quais = (o?.itens ?? []).map((x) => falar(x, p));
    if (n > 2 && quais.every((x) => x === quais[0])) return `é um vetor com ${cortar(quais[0], 30)} nas ${n.toLocaleString('pt-BR')} posições.`;
    if (n === 1 && quais[0].length <= 44) return `é um vetor com ${quais[0]}.`;
    if (n > 1 && n <= 5 && quais.join(', ').length <= 44) return `é um vetor com ${lista(quais)}.`;
    return n ? `é um vetor com ${n.toLocaleString('pt-BR')} ${n === 1 ? 'valor' : numeros ? 'números' : 'valores'}.` : 'é um vetor vazio.';
  }
  if (d.forma === 'tupla' && n > 1 && o!.itens!.map((x) => falar(x, p)).join(', ').length <= 44) return `é a tupla (${o!.itens!.map((x) => falar(x, p)).join(', ')}).`;
  if (d.forma === 'tupla') return `é uma tupla com ${n} ${n === 1 ? 'valor' : 'valores'}.`;
  if (d.forma === 'conjunto') return n ? `é um conjunto com ${n} ${n === 1 ? 'valor' : 'valores'}.` : 'é um conjunto vazio.';
  if (d.forma === 'dicionário') return n ? `é um dicionário com ${n} ${n === 1 ? 'chave' : 'chaves'}.` : 'é um dicionário vazio.';
  const nome = (d.titulo || d.forma).replace(/\s*#\d+$/, '');
  const fem = /^(fila|pilha|lista|[aá]rvore|tabela|trie)/i.test(nome);
  return `é ${fem ? 'uma' : 'um'} ${nome}${d.cena?.pecas.some((x) => /^(caixa|circulo)$/.test(x.tipo) && x.texto) ? '' : `, ainda ${fem ? 'vazia' : 'vazio'}`}.`;
}

/** As casas que entraram numa grade que cresceu: num vetor, as peças que não estavam nele. */
/** Por que nome se chega a uma coleção guardada em outra, ou num campo: `pinos[2]`, `grupos["p"]`, `isto.votos`. */
function caminhoAte(p: Passo, id: number): string | undefined {
  const linha = new Set(p.daLinha);
  const vs = [...variaveisDe(p)].sort((x, y) => Number(linha.has(y.nome)) - Number(linha.has(x.nome)));
  const vistos = new Set<number>();
  let fila = vs.flatMap((v) => (ehRef(v.valor) ? [{ nome: v.nome === 'isto' ? '' : v.nome, ref: v.valor.ref }] : []));
  for (let fundo = 0; fundo < 4 && fila.length; fundo++) {
    const achou = fila.find((x) => x.ref === id);
    if (achou) return achou.nome || undefined;
    fila = fila.flatMap(({ nome, ref }) => {
      const o = p.montao[String(ref)];
      if (!o || vistos.has(ref) || vistos.size > 400) return [];
      vistos.add(ref);
      const ligados: [string, Valor][] = o.campos
        ? Object.entries(o.campos).map(([n, v]) => [nome ? `${nome}.${n}` : n, v])
        : o.entradas ? o.entradas.map(([c, v]) => [`${nome}[${(c.texto ?? '…').replace(/^`(.*)`$/, '"$1"')}]`, v]) : o.tipo === 'vetor' ? (o.itens ?? []).map((v, i) => [`${nome}[${i}]`, v]) : [];
      return ligados.flatMap(([n, v]) => (ehRef(v) ? [{ nome: n, ref: v.ref }] : []));
    });
  }
  return undefined;
}

function pecasNovas(d: Desenho, a: Passo, b: Passo, pecas: Record<string, number[]>, antes: Record<string, number[]>): string[] {
  const n = (b.montao[String(d.id)]?.itens || b.montao[String(d.id)]?.entradas || []).length;
  const eram = (a.montao[String(d.id)]?.itens || a.montao[String(d.id)]?.entradas || []).length;
  if (n <= eram || d.forma === 'matriz') return [];
  const [agora, velhas] = [pecas[d.id], new Set(antes[d.id])];
  if (d.forma === 'vetor' && agora?.length === n && velhas.size === eram) {
    const novas = agora.flatMap((x, i) => (velhas.has(x) ? [] : [i]));
    if (novas.length === n - eram) return novas.slice(0, 20).map((i) => chaveDaCasa(d, b, pecas, 0, i));
  }
  return Array.from({ length: Math.min(20, n - eram) }, (_, i) => chaveDaCasa(d, b, pecas, 0, n - 1 - i));
}

/** `v.ordenar(porAno)` e `v.mapear((x) => ...)`: quem chama a função é a função pronta, `ordenar`. */
function funcaoPronta(linha: string, funcao: string): string | undefined {
  // `minimo(horas)` usa o `<` da classe: a linha não tem nenhum
  const sinal = /^operador\s*(\S+)$/.exec(funcao)?.[1];
  if (sinal) {
    const semTextos = linha.replace(/"[^"]*"|=>/g, '');
    return new RegExp(`(^|[^<>=!+*/%-])${literalmente(sinal)}($|[^<>=+*/-])`).test(semTextos) ? undefined : /([\p{L}_][\p{L}\d_]*)\s*\([^()]*\)?/gu.exec(semTextos.replace(/^.*?(?=(?:minimo|mínimo|maximo|máximo|ordenar|ordenado|ordenada|contem|contém|inclui|indiceDe|índiceDe|remover|contar)\s*\()/u, ''))?.[1];
  }
  const nome = funcao.replace(/^.*\./, '');
  if (nome !== 'anônima' && new RegExp(`(?:^|[^\\p{L}\\d_])${nome}\\s*\\(`, 'u').test(linha)) return undefined;
  const alvo = nome === 'anônima' ? '\\([^()]*\\)\\s*(?::[^=]*)?=>' : `${nome}(?![\\p{L}\\d_])`;
  if (new RegExp(`\\.${nome}(?![\\p{L}\\d_])`, 'u').test(linha)) return undefined;
  return new RegExp(`([\\p{L}_][\\p{L}\\d_]*)\\((?:[^()]|\\([^()]*\\))*?${alvo}`, 'u').exec(linha)?.[1];
}

/** Uma conta da faixa numa frase. */
const fraseDaLinha = (l: Linha) => (l.chama ? fraseDaPronta(l.chama.nome, l.chama.args.map((x) => x.valor), l.fecho.slice(2)) : fraseDaConta({ esq: l.esq!, op: l.op!, dir: l.dir!, valor: l.fecho.slice(2) }));

/** A linha acabou num erro: o que ele diz, e para onde o programa vai. */
function falhaDe(a: Passo, b: Passo, trecho: string): { diz: string; pegue: string } | null {
  const [antes, agora] = [a, b].map((p) => variaveisDe(p));
  const pego = agora.find((v) => ehRef(v.valor) && b.montao[String(v.valor.ref)]?.campos?.mensagem && !a.montao[String(v.valor.ref)] && !antes.some((x) => x.nome === v.nome && mesmo(x.valor, v.valor)));
  if (!pego && !/^falhar\b/.test(trecho)) return null;
  // `var e = novo ErroDeValor("...")` não é uma falha
  if (pego && !/^falhar\b/.test(trecho) && new RegExp(`\\b${literalmente(pego.nome)}\\s*(:[^=]*)?=`, 'u').test(trecho)) return null;
  const erro = pego ? b.montao[String(pego.valor.ref)] : Object.entries(b.montao).find(([id, o]) => o.campos?.mensagem && !a.montao[id])?.[1];
  const diz = erro?.campos?.mensagem.texto?.replace(/^"|"$/g, '') ?? /^falhar\b[^"]*"([^"$]*)"/.exec(trecho)?.[1] ?? '';
  return { diz: cortar(diz.replace(/\.$/, ''), 90), pegue: pego ? 'O programa continua no pegue.' : '' };
}

/**
 * Põe em `p` os objetos que umas variáveis ainda guardam e que a memória de
 * depois da linha já não tem. Responde os desenhos deles, como em `antes`.
 */
function comOQueGuardam(p: Passo, antes: Passo, vs: Variavel[]): Desenho[] {
  const fila = vs.flatMap((v) => (ehRef(v.valor) ? [v.valor.ref] : []));
  const faltam = new Set<number>();
  for (const id of fila) {
    const o = p.montao[String(id)] ? undefined : antes.montao[String(id)];
    if (!o) continue;
    p.montao = { ...p.montao, [id]: o };
    faltam.add(id);
    fila.push(...[...Object.values(o.campos ?? {}), ...(o.itens ?? []), ...(o.entradas ?? []).flat()].flatMap((v) => (ehRef(v) ? [v.ref] : [])));
  }
  if (!faltam.size) return [];
  const [cobertas, internos] = [antes.cobertas ?? [], [...(antes.internos ?? [])]].map((xs) => xs.filter((id) => faltam.has(id)));
  [p.cobertas, p.internos] = [[...(p.cobertas ?? []), ...cobertas], new Set([...(p.internos ?? []), ...internos])];
  return antes.desenhos.filter((d) => faltam.has(d.id % 1e9) && !p.desenhos.some((x) => x.id === d.id)).map((d) => ({ ...d, apontados: indicesDe(p, d, d.apontados), marcas: d.marcas && { ...d.marcas, lidas: [], escritas: [] } }));
}

/**
 * A memória de um momento que vem antes de a linha mudar umas coisas: as
 * variáveis `nomes`, do quadro `fundo`, e os objetos `ids` como em `antes`.
 */
function aindaSem(p: Passo, nomes: Set<string>, ids: Set<number>, antes: Passo, fundo: number): Passo {
  // `topo = no` dentro de uma função muda a variável de fora, que não é do quadro dela
  const doQuadro = new Set((p.quadros[fundo - 1]?.variaveis ?? []).flatMap((v) => (nomes.has(v.nome) ? [v.nome] : [])));
  const onde = (x: Passo, n: string) => (doQuadro.has(n) ? (x.quadros[fundo - 1]?.variaveis ?? []) : x.globais).filter((v) => v.nome === n && !(doQuadro.has(n) && x === antes && antes.quadros.length === fundo && antes.saindo?.includes(n)));
  const velhas = [...nomes].flatMap((n) => onde(antes, n));
  const mudou = [...nomes].some((n) => onde(p, n).some((v) => !velhas.some((x) => x.nome === n && mesmo(x.valor, v.valor))));
  const voltam = [...ids].filter((id) => antes.montao[String(id)] && p.montao[String(id)] && antes.montao[String(id)] !== p.montao[String(id)] && !p.desenhos.some((d) => d.id === id && antes.desenhos.some((x) => x.id === id && x.forma !== d.forma)));
  if (!mudou && !voltam.length) return p;
  const como = (vs: Variavel[], quais: (n: string) => boolean) => vs.flatMap((v) => (nomes.has(v.nome) && quais(v.nome) ? velhas.filter((x) => x.nome === v.nome) : [v]));
  const r: Passo = {
    ...p,
    globais: mudou ? como(p.globais, (n) => !doQuadro.has(n)) : p.globais,
    quadros: mudou && doQuadro.size ? p.quadros.map((q, i) => (i === fundo - 1 ? { ...q, variaveis: como(q.variaveis, () => true) } : q)) : p.quadros,
    montao: voltam.length ? { ...p.montao, ...Object.fromEntries(voltam.map((id) => [id, antes.montao[String(id)]])) } : p.montao,
    molde: p.molde ?? p,
  };
  // o índice que ainda não andou continua na letra em que estava
  if (mudou && p.letras?.some((l) => l.apontados?.some((y) => nomes.has(y.nome)))) r.letras = p.letras.map((l) => ({ ...l, apontados: l.apontados?.flatMap((y) => (nomes.has(y.nome) ? (antes.letras?.find((x) => x.nome === l.nome)?.apontados?.filter((z) => z.nome === y.nome) ?? []) : [y])) }));
  const deles = comOQueGuardam(r, antes, velhas);
  const aponta = (nome: string) => velhas.find((v) => v.nome === nome)?.valor;
  r.desenhos = [...p.desenhos, ...deles].map((d) => {
    const [dono, era] = [d.id % 1e9, antes.desenhos.find((x) => x.id === d.id)];
    const muda = [dono, ...(d.grade ?? []), ...(d.cobre ?? [])].some((id) => voltam.includes(id));
    let x: Desenho = muda && era ? { ...comNomesDeQuemVoltou(era, d, r), nomes: d.nomes, deFora: d.deFora, espera: d.espera, apontados: d.apontados, marcas: era.marcas && { ...era.marcas, lidas: [], escritas: [] } } : d;
    if (voltam.length) x = { ...x, apontados: indicesDe(r, x, x.apontados) };
    if (!mudou) return x;
    // o nome fica com quem ainda é o dono dele, e `s.itens` espera por `s`
    const raiz = (n: string) => /^[\p{L}_][\p{L}\d_]*/u.exec(n)?.[0] ?? n;
    const seus = [...x.nomes.filter((n) => !nomes.has(raiz(n)) || (nomes.has(n) && aponta(n)?.ref === dono) || era?.nomes.includes(n)), ...velhas.filter((v) => v.valor.ref === dono && !x.nomes.includes(v.nome)).map((v) => v.nome)];
    if (seus.join() !== x.nomes.join()) x = { ...x, nomes: seus };
    if (x.deFora && era?.deFora !== x.deFora && x.deFora.split(' e ').some((n) => nomes.has(raiz(n)))) x = { ...x, deFora: x.deFora.split(' e ').filter((n) => !nomes.has(raiz(n))).join(' e ') || era?.deFora };
    if (x.apontados?.some((y) => nomes.has(y.nome))) {
      const juntos = x.apontados.flatMap((y) => {
        const v = nomes.has(y.nome) ? aponta(y.nome) : undefined;
        const la = era?.apontados?.find((z) => z.nome === y.nome && z.eixo === y.eixo);
        return !nomes.has(y.nome) ? [y] : la ? [la] : v?.tipo === 'inteiro' && x.grade ? [{ ...y, valor: Number(v.texto) }] : [];
      });
      x = { ...x, apontados: juntos };
    }
    if (x.apontam?.some(([n]) => nomes.has(n))) x = semNomesNosNos(x, nomes, aponta);
    return x;
  });
  return r;
}

/** O nó da árvore de um vetor em que está a posição que a variável diz. */
const dizPosicao = (p: Passo, d: Desenho) => (nome: string) => {
  const v = variavel(p, nome);
  if (v?.tipo !== 'inteiro') return null;
  const item = itens(p, d.id - 1e9)?.[Number(v.texto)];
  return ehRef(item) ? `o${item.ref}` : (posicoesDosNos(d, p).find((x) => x.k === Number(v.texto))?.no ?? '');
};

/** Os nomes de uma estrutura na última linha da função: o campo que a guarda agora e as variáveis da função que ainda apontam para ela. */
const comAsDela = (novo: Desenho, antes: Desenho, p: Passo) => {
  const isto = variavel(p, 'isto')?.ref;
  // de volta a quem chamou, `mesa.dentro` já é o nome que ela tem: vale o mesmo aqui, onde `mesa` é o `isto`
  const doCampo = novo.deFora?.split(' e ') ?? (isto === undefined ? [] : novo.nomes.filter((n) => n.includes('.') && !n.startsWith('isto.') && p.globais.concat(...p.quadros.map((q) => q.variaveis)).some((v) => v.nome === n.split('.')[0] && v.valor.ref === isto)));
  if (!doCampo.length) return novo.deFora;
  return [...new Set([...doCampo, ...antes.nomes.filter((n) => variavel(p, n)?.ref === novo.id)])].join(' e ');
};

/** A última linha de uma função já mudou a memória, mas quem apontava lá dentro ainda está no lugar. */
function aindaDentro(a: Passo, b: Passo): Passo {
  const p: Passo = { ...b, quadros: a.quadros };
  const desenhos = b.desenhos.map((d) => {
    const antes = a.desenhos.find((x) => x.id === d.id && x.forma === d.forma);
    return antes ? { ...comOsNomesDe(d, antes, dizPosicao(p, d)), nomes: antes.nomes, deFora: comAsDela(d, antes, p), apontados: indicesDe(p, antes, antes.apontados), trecho: antes.trecho, trechoColunas: antes.trechoColunas } : d;
  });
  const deles = comOQueGuardam(p, a, a.quadros[a.quadros.length - 1]?.variaveis ?? []);
  return { ...p, desenhos: [...desenhos, ...deles], letras: a.letras?.map((x) => ({ ...x, apontados: indicesDe(p, undefined, x.apontados) ?? x.apontados })), reta: a.reta, molde: a };
}

/** A função que criou o objeto também acabou na mesma linha: as variáveis dela, que a linha usou, ainda estão à vista. */
function comQuemCriou(b: Passo, a: Passo, fundo: number, quem: Passo | undefined): Passo {
  if (!quem || fundo < 2) return b;
  const p: Passo = { ...b, quadros: a.quadros.slice(0, fundo) };
  const desenhos = b.desenhos.map((d) => {
    const antes = quem.desenhos.find((x) => x.id === d.id && x.forma === d.forma);
    // `retorna novo N(v[m], monta(v, i, m - 1), …)`: `b` já é a chamada seguinte, e os índices são os de quem criou
    return !antes ? d : d.grade ? { ...d, nomes: antes.nomes, espera: antes.espera, apontados: indicesDe(p, antes, antes.apontados), trecho: antes.trecho, trechoColunas: antes.trechoColunas } : comOsNomesDe(d, antes);
  });
  const deles = comOQueGuardam(p, a, p.quadros[fundo - 1]?.variaveis ?? []);
  return { ...p, desenhos: [...desenhos, ...deles], molde: b };
}

/** O que uma função devolveu continua à vista até a linha que o recebe acabar, mesmo sem nenhuma variável que o segure. */
function comODevolvido(p: Passo, a: Passo, ref: number): Passo {
  const tem = (d: Desenho) => d.id === ref || d.id % 1e9 === ref || !!d.cobre?.includes(ref);
  const la = p.desenhos.filter(tem);
  if (la.some((d) => !d.espera)) return p;
  const daqui = la.length ? undefined : a.desenhos.find((d) => tem(d) && !d.espera);
  if (!la.length && (!daqui || p.desenhos.some((d) => d.id === daqui.id))) return p;
  // as variáveis da função que acabou já saíram: quem não tem nome aqui fica sem nenhum
  const existe = (nome: string) => variavel(p, nome.split(/[.[]/)[0]) !== undefined;
  const foram = new Set((a.quadros[a.quadros.length - 1]?.variaveis ?? []).flatMap((v) => (existe(v.nome) ? [] : [v.nome])));
  const semDona = (d: Desenho): Desenho => ({ ...(d.cena ? semNomesNosNos(d, foram, () => undefined) : d), nomes: d.nomes.filter(existe), deFora: undefined, espera: undefined });
  if (la.length) return { ...p, desenhos: p.desenhos.map((d) => (d === la[0] ? semDona(d) : d)), molde: p.molde ?? p };
  return { ...p, montao: { ...a.montao, ...p.montao }, desenhos: [...p.desenhos, { ...semDona(daqui!), apontados: undefined, marcas: daqui!.marcas && { ...daqui!.marcas, lidas: [], escritas: [] } }], molde: p.molde ?? p };
}

/** Um caso de enumeração como a conta o escreve: `Cons(x: 7, resto: Vazia)`. */
function porExtensoDe(id: number, p: Passo, letras: number): string {
  const o = p.montao[String(id)];
  const nome = semDono(o?.classe);
  const cs = Object.entries(o?.campos ?? {});
  if (!cs.length || letras <= 0) return nome;
  let t = `${nome}(`;
  for (const [i, [n, v]] of cs.entries()) {
    if (t.length > letras) break;
    t += `${i ? ', ' : ''}${n}: ${ehRef(v) ? (p.montao[String(v.ref)]?.classe?.includes('.') ? porExtensoDe(v.ref, p, letras - t.length) : `<${p.montao[String(v.ref)]?.classe ?? ''} #${v.ref}>`) : v.texto}`;
  }
  return `${t})`;
}
/** O nó novo que uma chamada devolveu, pelo valor que a conta escreve e pelo que a chamada de dentro já tinha devolvido (`antes`). */
function nodoDevolvido(deu: string | undefined, a: Passo, b: Passo, antes: number | undefined): number | null {
  const id = /^<[^<>]* #(\d+)>$/.exec(deu ?? '')?.[1];
  if (id) return b.montao[id]?.campos && !a.montao[id] ? Number(id) : null;
  const caso = /^(\p{Lu}[\p{L}\d_]*)\(/u.exec(deu ?? '')?.[1];
  if (!caso) return null;
  const [comeco, inteiro] = [deu!.replace(/\.\.\.$/, ''), !deu!.endsWith('...')];
  const servem = Object.keys(b.montao).map(Number).filter((id) => {
    if (a.montao[String(id)] || !b.montao[String(id)].classe?.endsWith(`.${caso}`)) return false;
    const t = porExtensoDe(id, b, comeco.length + 1);
    return inteiro ? t === comeco : t.startsWith(comeco);
  });
  return servem.find((id) => id !== antes && Object.values(b.montao[String(id)].campos ?? {}).some((v) => ehRef(v) && v.ref === antes)) ?? servem.find((id) => id === antes) ?? servem[0] ?? null;
}
/** O nó devolvido com o que vem depois dele, nos lugares que terão quando alguém guardar tudo. */
function comODevolvidoDe(p: Passo, b: Passo, ref: number): Passo {
  const chave = `o${ref}`;
  const tem = (d: Desenho) => !!d.cena?.pecas.some((q) => q.chave === chave);
  const d = b.desenhos.find((x) => !!x.cobre && tem(x));
  if (!d || p.desenhos.some((x) => !x.espera && tem(x))) return p;
  const dela = new Set(d.cobre);
  const fila = [ref];
  const alcanca = new Set(fila);
  for (const id of fila) for (const v of Object.values(b.montao[String(id)]?.campos ?? {}).flatMap((v) => (ehRef(v) ? [v, ...(b.montao[String(v.ref)]?.itens ?? [])] : []))) if (ehRef(v) && dela.has(v.ref) && !alcanca.has(v.ref)) { alcanca.add(v.ref); fila.push(v.ref); }
  const antes = p.desenhos.find((x) => x.id === d.id && x.cena);
  const ficam = new Set([...[...alcanca].map((id) => `o${id}`), ...(antes?.cena!.pecas ?? []).flatMap((q) => (/^o\d+$/.test(q.chave ?? '') ? [q.chave!] : []))]);
  const no = d.cena!.pecas.find((q) => q.chave === chave)!;
  const [x, y] = no.tipo === 'circulo' ? [no.cx!, no.cy! - no.r!] : [no.x! + no.largura! / 2, no.y!];
  const deNos = (k: string) => (k.match(/(?<![\p{L}\d_])o\d+/gu) ?? []).every((n) => ficam.has(n));
  const pecas = d.cena!.pecas.filter((q) => !q.chave?.startsWith('nome:') && deNos(q.chave ?? '')).map((q): Peca => ({ ...q, uso: undefined }));
  const limpo: Desenho = { ...d, nomes: antes?.nomes ?? [], deFora: antes?.deFora, espera: undefined, apontam: undefined, cena: { ...d.cena!, pecas } };
  const comNomes = antes ? comNomesDeQuemVoltou(limpo, antes, p) : limpo;
  const nome: Peca[] = [{ tipo: 'texto', x, y: y - 18, texto: 'devolvido', ancora: 'middle', ativo: true, chave: 'nome:devolvido' }, { tipo: 'linha', pontos: [[x, y - 14], [x, y - 2]], seta: true, chave: 'nome:devolvido.l' }];
  const novo: Desenho = { ...comNomes, devolvido: true, apontam: [...(comNomes.apontam ?? []), ['devolvido', chave]], cena: { ...comNomes.cena!, pecas: [...comNomes.cena!.pecas, ...nome] } };
  const montao = { ...p.montao, ...Object.fromEntries([...alcanca].map((id) => [String(id), b.montao[String(id)]])) };
  return { ...p, montao, desenhos: [...p.desenhos.filter((x) => x.id !== d.id), novo], cobertas: [...new Set([...(p.cobertas ?? []), ...alcanca])], molde: p.molde ?? p };
}

/** `versoes.adicionar(poe(...))`: enquanto a função só criou o objeto, o vetor de quem chamou ainda não o tem. */
function semQuemRecebe(a: Passo, b: Passo, novo: number): Passo {
  const cedo = Object.keys(b.montao).filter((id) => b.montao[id].itens?.some((v) => ehRef(v) && v.ref === novo) && a.montao[id]?.itens);
  if (!cedo.length) return b;
  const desenhos = b.desenhos.map((d) => (cedo.includes(String(d.id)) && a.desenhos.find((x) => x.id === d.id && x.forma === d.forma)) || d);
  return { ...b, montao: { ...b.montao, ...Object.fromEntries(cedo.map((id) => [id, a.montao[id]])) }, desenhos };
}

/** Os métodos da linguagem que tiram, põem ou trocam itens da coleção em que são chamados. */
const MEXEM = /((?:[\p{L}_][\p{L}\d_]*!?\.)+)(?:remover[\p{L}]*|adicionar[\p{L}]*|inserir|limpar|ordenar|inverter|desempilhar|desenfileirar|empilhar|enfileirar)\(/gu;
/** As coleções que a linha mexeu com um método da linguagem: `isto.itens.removerUltimo()`. */
function mudadosNaLinha(a: Passo, b: Passo, trecho: string): Set<number> | null {
  const ids = new Set<number>();
  for (const [, dono] of trecho.matchAll(MEXEM)) {
    const [nome, ...campos] = dono.replace(/!/g, '').split('.').filter(Boolean);
    let v = variavel(a, nome);
    for (const c of campos) v = ehRef(v) ? a.montao[String(v.ref)]?.campos?.[c] : undefined;
    const [m, n] = ehRef(v) ? [a.montao[String(v.ref)], b.montao[String(v.ref)]] : [];
    if (ehRef(v) && m !== n && (m?.itens || m?.entradas) && (n?.itens || n?.entradas)) ids.add(v.ref);
  }
  if (!ids.size) return null;
  // a estrutura desenhada em volta dela conta a mudança pelo campo
  for (const d of b.desenhos) if (!d.grade && [d.id, ...(d.cobre ?? [])].some((id) => Object.values(a.montao[String(id)]?.campos ?? {}).some((v) => ehRef(v) && ids.has(v.ref)))) ids.add(d.id);
  return ids;
}

/** Uma função que não devolve nada termina com a última linha dela feita: o que essa linha mudou já aparece mudado. */
function jaMudou(a: Passo, b: Passo, so?: Set<number>): Passo {
  const p: Passo = so ? { ...a, montao: { ...a.montao, ...Object.fromEntries([...so].flatMap((id) => (b.montao[String(id)] ? [[id, b.montao[String(id)]]] : []))) } } : { ...a, montao: { ...a.montao, ...b.montao }, globais: b.globais };
  const desenhos = a.desenhos.map((d) => {
    const novo = so && !so.has(d.id) && !so.has(d.id % 1e9) ? undefined : b.desenhos.find((x) => x.id === d.id && x.forma === d.forma);
    return novo ? { ...comOsNomesDe(novo, d, dizPosicao(p, d)), nomes: d.nomes, deFora: comAsDela(novo, d, p), espera: d.espera, apontados: indicesDe(p, d, d.apontados), trecho: d.trecho, trechoColunas: d.trechoColunas } : d;
  });
  return { ...p, desenhos };
}

/**
 * Os índices de um desenho com o valor que a variável ou o campo tem em `p`:
 * o que a linha acabou de mudar já aponta para o lugar novo. Num dicionário e
 * num conjunto, a posição não é o valor da variável.
 */
function indicesDe<T extends { nome: string; valor: number; item?: boolean }>(p: Passo, d: Desenho | undefined, xs: T[] | undefined): T[] | undefined {
  if (!xs?.length || (d && !/^(vetor|matriz|tupla)$/.test(d.forma)) || (d && p.montao[String(d.id)]?.entradas)) return xs;
  const isto = variavel(p, 'isto');
  const campos = ehRef(isto) ? p.montao[String(isto.ref)]?.campos : undefined;
  return xs.map((x) => {
    if (x.item) return x;
    const v = variavel(p, x.nome) ?? campos?.[x.nome.replace(/^isto\./, '')];
    return v?.tipo === 'inteiro' && x.valor >= 0 && Number(v.texto) !== x.valor ? { ...x, valor: Number(v.texto) } : x;
  });
}

/** Uma chamada acabou e quem esperava recebe o valor: a memória é a de agora, e os índices e o trecho são os de quem voltou a rodar. */
function deVoltaA(a: Passo, fundo: number, quem: Passo | undefined): Passo {
  const p: Passo = { ...a, quadros: a.quadros.slice(0, fundo) };
  if (!quem) return p;
  const desenhos = a.desenhos.map((d) => {
    const dele = quem.desenhos.find((x) => x.id === d.id && x.forma === d.forma);
    if (!dele) return d.espera ? d : { ...d, espera: true, apontados: [], trecho: undefined, trechoColunas: undefined };
    return { ...comNomesDeQuemVoltou(d, dele, p), nomes: dele.nomes, espera: dele.espera, apontados: indicesDe(p, dele, dele.apontados), trecho: dele.trecho, trechoColunas: dele.trechoColunas, marcas: d.marcas && { ...d.marcas, passadas: dele.marcas?.passadas ?? [] } };
  });
  return { ...p, desenhos, letras: quem.letras?.map((x) => ({ ...x, apontados: indicesDe(p, undefined, x.apontados)! })), reta: quem.reta, molde: quem };
}

/** Os nós já prontos que esperam a linha de quem chamou não têm nome: o que a chamada acabou de devolver entra no meio deles. */
function comOsPedacos(p: Passo, b: Passo): Passo {
  const tinha = new Set(p.desenhos.flatMap((d) => d.cobre ?? []));
  const soltos = b.desenhos.filter((d) => d.cobre?.some((id) => !tinha.has(id)) && !d.nomes.length && !d.espera);
  if (!soltos.length) return p;
  const desenhos = [...p.desenhos.filter((d) => !soltos.some((x) => x.id === d.id)), ...soltos.map((d) => semNomesDe(d, p))];
  const montao = { ...p.montao, ...Object.fromEntries(soltos.flatMap((d) => d.cobre!).flatMap((id) => (b.montao[String(id)] ? [[String(id), b.montao[String(id)]]] : []))) };
  return { ...p, montao, desenhos, cobertas: [...new Set([...(p.cobertas ?? []), ...soltos.flatMap((d) => d.cobre!)])] };
}
/** O desenho sem os nomes de variáveis que o passo `p` não vê. */
function semNomesDe(d: Desenho, p: Passo): Desenho {
  const ha = new Set(variaveisDe(p).map((v) => v.nome));
  const saem = (d.apontam ?? []).filter(([nome]) => !nome.includes('.') && !ha.has(nome)).map(([nome]) => `nome:${nome}`);
  return saem.length ? { ...d, apontam: d.apontam!.filter(([nome]) => !saem.includes(`nome:${nome}`)), cena: { ...d.cena!, pecas: d.cena!.pecas.filter((q) => !saem.includes(q.chave ?? '')) } } : d;
}

/** O que a resposta quer dizer, quando os passos seguintes mostram. */
function depoisDaComparacao(ps: Passo[], k: number, sim: boolean, conta: { esq: Operando; dir: Operando }, de: (arquivo?: string) => string[]): string {
  // a linha seguinte já anda para um dos lados
  const [antes, depois] = [ps[k + 1], ps[k + 2]];
  // (sem `\1` na expressão: o WebKit 2.50 deixa de achar o nome repetido depois de algumas vezes)
  const pelo = depois && antes.quadros.length === depois.quadros.length ? /^\s*([\p{L}\d_]+)\s*=\s*([\p{L}\d_]+)[!?]?\.([\p{L}\d_]+)\s*;/u.exec((de(antes.arquivo)[antes.linha - 1] || '').slice(antes.coluna - 1)) : null;
  if (pelo && pelo[1] === pelo[2] && filhosDe(antes, variavel(antes, pelo[1])?.ref ?? -1).length === 2) return ` Então ${pelo[1]} vai para ${pelo[1]}.${pelo[3]}.`;
  if (!sim) return '';
  const [a, b, c] = [ps[k], ps[k + 1], ps[k + 2]];
  const { esq, dir } = conta;
  const t = trocaEm(ps, k + 1) || (depois && permutaEm(antes, depois));
  if (t) {
    // os dois comparados são os que trocam, ou só um deles, ou nenhum
    const casas = [esq, dir].map((o) => (o.de && 'casa' in o.de && o.de.casa[0] === t.id ? o.de.casa[2] : -1));
    if (casas.includes(t.p) && casas.includes(t.q)) return ' Então eles trocam de lugar.';
    return ` Então as posições ${Math.min(t.p, t.q)} e ${Math.max(t.p, t.q)} trocam de valor.`;
  }
  // os dois lados são a linha e a coluna da mesma tabela
  if (esq.de && 'indice' in esq.de && dir.de && 'indice' in dir.de) {
    const [i, j] = [esq.de.indice, dir.de.indice];
    const eixo = (n: string) => a.desenhos.find((d) => d.forma === 'matriz')?.apontados?.find((x) => x.nome === n)?.eixo;
    if (esq.valor === dir.valor && eixo(i) !== undefined && eixo(j) !== undefined && eixo(i) !== eixo(j)) return ' A linha e a coluna têm o mesmo número.';
  }
  // numa função que se chama, esta chamada termina sem chamar de novo
  const n = a.quadros.length;
  const nome = a.quadros[n - 1]?.funcao;
  if (n > 2 && a.quadros[n - 2].funcao === nome && b.quadros.length === n && c && c.quadros.length < n) return ' Esta chamada termina sem chamar de novo.';
  return '';
}
