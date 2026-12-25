// Do rastro para os acontecimentos: o que cada linha fez, em gestos. Um passo
// que não muda nada não vira cena; um passo em que várias chamadas voltam vira
// um acontecimento por volta. Só entra o que foi lido, escrito ou calculado:
// quando três atribuições formam uma troca, é porque os valores gravados
// mostram isso, e não por causa do nome do programa.
import { anotarRecursao } from './recursao';
import { fraseDaCena } from '../paineis/frasesDaCena';
import { mudancasDaMemoria } from '../paineis/frasesDaMemoria';
import { mudancasDaCena } from '../paineis/mudancasDaCena';
import { varianteSemDados } from '../paineis/valores';
import { chavesDasCasas, fraseDoPasso, mesmoValor, resumo, type DesenhoDeGrade } from '../paineis/usosDaGrade';
import { comoSeDiz, contasDe, ehObjeto, facil, emBits, fraseDaConta, mostrar, perguntado, EM_PALAVRAS, type Linha } from './contas';
import { nomeNaFrase, semDono } from './nome';
import { chamadaAnonima, dividir, ehRef, linhasDe, mesmo, passosComFim, pedaco, variaveisDe, variavel, type Conta, type Desenho, type OperandoLido, type Passo, type Rastro, type Valor } from './rastro';

export type Tipo = 'cria' | 'nasce' | 'indice' | 'compara' | 'decide' | 'conta' | 'guarda' | 'muda' | 'troca' | 'permuta' | 'anda' | 'chama' | 'devolve' | 'volta' | 'escreve' | 'pede' | 'erro' | 'fim';

/** De onde sai um valor que voa para a conta. */
export type Origem = { indice: string } | { casa: [number, number, number] } | { objeto: number } | { variavel: string } | { peca: string } | null;
export interface Operando {
  valor: string;
  /** Como está escrito no código: `v[j + 1]`. */
  nome: string;
  de: Origem;
}

/** Uma chamada aberta, do jeito que o andar dela aparece. */
export interface Andar {
  funcao: string;
  /** `fatorial(4)` */
  titulo: string;
  /** O que está escrito no andar. `VAO` é o lugar do valor que ainda não chegou. */
  texto: string;
}
export const VAO = '\u25a2';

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
  alvo?: { variavel?: string; objeto?: number; pecas?: string[]; era?: string };
  /** O que a chamada devolveu, na saída e na chegada. */
  valor?: string;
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

/** Mais letras do que isso não cabem numa conta na tela. */
const CABE = 34;
/** Quantas linhas de conta a faixa do alto mostra de uma vez. */
const LINHAS = 4;

const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
const minuscula = (s: string) => s && s[0].toLowerCase() + s.slice(1);
const semAspas = (s: string) => s.replace(/"/g, '');
const maiuscula = (s: string) => s && s[0].toUpperCase() + s.slice(1);
export const cortar = (s: string, n: number) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);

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
      const vazios = d.cobre && d.forma === 'árvore' ? d.cena!.pecas.filter((q) => q.tipo === 'circulo' && !q.texto && /^o\d+$/.test(q.chave ?? '')) : [];
      if (vazios.length === 1) m.set(Number(vazios[0].chave!.slice(1)), RAIZ);
      for (const q of d.cobre || d.doPrograma ? (d.cena?.pecas ?? []) : []) if (/^o\d+$/.test(q.chave ?? '') && q.texto && q.papel !== 'livre' && !q.texto.includes(': ')) m.set(Number(q.chave!.slice(1)), q.texto);
    }
  }
  return m.get(id);
}

/** O valor que um objeto mostra: o primeiro campo que não é outro objeto. */
const literal = (v: Valor | undefined, p: Passo): string => {
  if (!v) return '';
  if (!ehRef(v)) return v.texto ?? 'nulo';
  const c = p.montao[String(v.ref)];
  const noDesenho = c?.campos ? escritoNo(p, v.ref!) : undefined;
  if (noDesenho && filhosDe(p, v.ref!).length + Object.values(c!.campos!).filter((x) => ehRef(x)).length) {
    // o mesmo texto que o campo guarda sai como o programa o escreve, com as aspas
    const campo = Object.values(c!.campos!).find((x) => !ehRef(x) && x.texto && x.texto.replace(/^["`](.*)["`]$/u, '$1') === noDesenho.replace(/^["`](.*)["`]$/u, '$1'));
    return campo?.texto ?? (noDesenho === RAIZ || /^(-?[\d.]+|\(.*\)|\d+ a \d+)$/.test(noDesenho) || noDesenho === semDono(c!.classe ?? '') || c!.campos![noDesenho] !== undefined ? noDesenho : `"${noDesenho.replace(/^["`](.*)["`]$/u, '$1')}"`);
  }
  if (!c?.campos) return cortar(resumo(v, p.montao), 24);
  // um nó se chama pelo valor que guarda; os outros objetos, pelo que identifica cada um
  const campo = filhosDe(p, v.ref!).length ? Object.values(c.campos).find((x) => !ehRef(x) && x.tipo !== 'nulo' && x.tipo !== 'lógico') : undefined;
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
const limpar = (t: string) => dito(t).replace(/<função anônima>/g, 'uma função anônima').replace(/<função ([^<>]+)>/g, 'a função $1').replace(/`([^`])`/g, '"$1"').replace(/\bno raiz\b/g, 'na raiz').replace(/(^|\s)o raiz\b/g, '$1a raiz').replace(/\bao raiz\b/g, 'à raiz').replace(/\bdo raiz\b/g, 'da raiz');
/** Um objeto sem nenhum texto que diga qual é se apresenta pelos valores: `Ponto(2, 3)`. */
const pelosCampos = (id: number, p: Passo): string | null => {
  const c = p.montao[String(id)];
  const simples = Object.values(c?.campos ?? {}).filter((v) => !ehRef(v) && v.tipo !== 'nulo' && !/^(verdadeiro|falso)$/.test(v.texto ?? '')).slice(0, 3);
  return c?.classe && simples.length ? `${c.classe}(${simples.map((v) => cortar(v.texto!, 12)).join(', ')})` : null;
};
/** Um valor dito por inteiro: `3`, `No 9`, `Ponto(2, 3)`. */
const falar = (v: Valor, p: Passo): string => {
  const classe = ehRef(v) ? p.montao[String(v.ref)]?.classe : undefined;
  const quem = classe && literal(v, p);
  if (!classe) return resumo(v, p.montao);
  const curta = semDono(classe);
  if (quem === RAIZ) return 'a raiz';
  // um número solto não diz o que é: vai com o nome do campo
  const campo = /^-?[\d.]+$/.test(quem!) && !p.desenhos.some((d) => d.cobre?.includes(v.ref!)) ? Object.entries(p.montao[String(v.ref)]!.campos!).find(([, x]) => x.texto === quem)?.[0] : undefined;
  if (campo && !/^(valor|chave|id|num|numero|n|v|x|dado|info|codigo|cod)_?$/i.test(campo)) return `${curta} com ${campo} ${quem}`;
  if (quem === curta) return pelosCampos(v.ref!, p) ?? curta;
  return quem!.startsWith('(') ? `${curta}${quem}` : `${curta} ${quem}`;
};
/** `o 9`, `o "Dom Casmurro"`, `Ponto(2, 3)`: com artigo só quando o objeto tem um nome próprio. */
const oValor = (v: Valor, p: Passo): string => {
  const quem = literal(v, p);
  const c = ehRef(v) ? p.montao[String(v.ref)]?.classe : undefined;
  return c && (quem === semDono(c) || quem.startsWith('(')) ? falar(v, p) : `o ${quem}`;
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

/** `atual` parado num nó de árvore: o vocabulário é outro. */
const noDesenho = (p: Passo, id: number) => p.desenhos.find((d) => d.cobre?.includes(id));
const naArvore = (p: Passo, id: number | null) => id !== null && (noDesenho(p, id)?.forma ?? 'árvore') === 'árvore' && filhosDe(p, id).length === 2 && !filhosDe(p, id).some((f) => f !== null && filhosDe(p, f).includes(id));

/** A peça de uma casa: a chave que ela tem na cena. */
export function chaveDaCasa(d: Desenho, p: Passo, pecas: Record<string, number[]>, l: number, c: number): string {
  if (d.forma === 'matriz') return `casa:${d.id}:${l}:${c}`;
  const o = p.montao[String(d.id)];
  if (o?.entradas) return `par:${d.id}:${resumo(o.entradas[c]?.[0], p.montao)}`;
  if (d.forma === 'conjunto') return `peca:${d.id}:${resumo(o?.itens?.[c], p.montao)}`;
  return `peca:${d.id}:${pecas[d.id]?.[c] ?? c}`;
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
  const casa = /^([\p{L}\d_]+)\[/u.exec(texto);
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

/** Um objeto que a linha comparou ou passou adiante aparece pelo que diz qual é: `Lia`, e não `dele`. */
function nomearObjetos(c: Conta, p: Passo) {
  const um = (o: OperandoLido | undefined) => {
    if (!o) return;
    if (ehObjeto(o.valor) && o.quem === undefined) {
      const [nome, ...campos] = o.texto.replace(/[!?]/g, '').split('.');
      let v = variavel(p, nome);
      for (const x of campos) v = ehRef(v) ? p.montao[String(v.ref)]?.campos?.[x] : undefined;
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
  if (!inteira) return null;
  const lado = (texto: string, valor: string): Operando => ({ valor, nome: texto, de: origem(texto, p, partes, pecas) });
  const cabe = (esq: string, dir: string) => esq.length + dir.length + inteira.valor.length <= CABE;
  // o núcleo leu a linha pela árvore dela
  const q = c.perguntas?.length === 1 ? c.perguntas[0] : undefined;
  const raiz = q?.op ? { esq: q.esq!, op: q.op, dir: q.dir!, compara: true } : c.calculos?.length ? { ...c.calculos[c.calculos.length - 1].conta!, compara: false } : null;
  if (raiz && (raiz.compara || c.calculos![c.calculos!.length - 1].texto === inteira.texto)) {
    const [esq, dir] = [mostrar(raiz.esq), mostrar(raiz.dir)];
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
    const novo = variaveisDe(b).find((x) => mesmo(x.valor, v0[p]) && !mesmo(variavel(a, x.nome), x.valor));
    if (novo) return { id: g.id, p, q, nome: novo.nome, fase: 1 };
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
const TEXTO_OU_NOME = /"[^"]*"|[\p{L}_][\p{L}\d_]*(?!\s*[\p{L}\d_(.])/gu;

/** A expressão `t` com os valores no lugar dos nomes e um vão no lugar da primeira chamada a `funcao`. */
function abrirVao(t: string, funcao: string, p: Passo): { antes: string; vao: string } {
  const m = new RegExp(`(?:^|[^\\p{L}\\d_.!?])((?:[\\p{L}\\d_!?]+\\.)*${funcao}\\()`, 'u').exec(t);
  if (!m) return { antes: '\u0000', vao: VAO };
  let i = m.index + m[0].length;
  const comeca = i - m[1].length;
  for (let fundo = 1; i < t.length && fundo; i++) fundo += t[i] === '(' ? 1 : t[i] === ')' ? -1 : 0;
  const trocar = (s: string) =>
    s.replace(/\b([\p{L}_][\p{L}\d_]*)[!?]?\.([\p{L}_][\p{L}\d_]*)\b(?!\s*\()/gu, (n, v, campo) => {
      const x = variavel(p, v);
      const c = ehRef(x) ? p.montao[String(x.ref)]?.campos?.[campo] : undefined;
      return c && !ehRef(c) && c.tipo !== 'nulo' ? c.texto! : n;
    }).replace(TEXTO_OU_NOME, (n) => {
      const v = n[0] === '"' ? undefined : variavel(p, n);
      return v && !ehRef(v) ? v.texto! : n;
    });
  const [a, z] = [trocar(t.slice(0, comeca)), trocar(t.slice(i))];
  // `x = f(3)`: quem recebe é o nome, e não o valor que ele tinha
  const [guarda] = /^(?:(?:var|const)\s+)?[\p{L}_](?:[^=<>"'(]*?[^=<>"'(!+*/%-])?=(?!=)\s*/u.exec(t.slice(0, comeca)) ?? [''];
  const nome = guarda.replace(/^(var|const)\s+/, '').replace(/\s*:[^=]*=/, ' =');
  const so = guarda ? `${nome}${trocar(t.slice(guarda.length, comeca))}` : a;
  return { antes: `${so}\u0000${z}`, vao: so || z ? `${so}${VAO}${z}` : `devolve ${VAO}` };
}

/** Outra resposta possível, que não seja a certa: valores que estão na tela. */
function alternativas(certa: string, outras: string[]): { opcoes: string[]; certa: number } | null {
  const o = [...new Set(outras.filter((x) => x && x !== 'NaN' && x !== certa))].slice(0, 2);
  if (!o.length) return null;
  const todas = [certa, ...o].sort((a, b) => Number(a) - Number(b) || a.localeCompare(b));
  return { opcoes: todas, certa: todas.indexOf(certa) };
}

const nomeDe = (p: Passo, v: Valor) => variaveisDe(p).find((x) => mesmo(x.valor, v))?.nome;
/** O que se passou a uma função vai pelo nome. Numa função que se chama, um objeto vai pelo que diz qual é: `visitar(No 30)`, e não `visitar(no)` em todo andar. */
const argumento = (v: Valor, fora: Passo, p: Passo, funcao: string) => {
  const o = p.montao[String(v.ref)];
  const nome = nomeDe(fora, v);
  const quem = o?.classe && (!nome || fora.quadros[fora.quadros.length - 1]?.funcao === funcao) ? falar(v, p) : null;
  // um nome próprio já basta: `visitar("loja")`
  if (quem && literal(v, p)[0] === '"') return cortar(literal(v, p), 16);
  return cortar(quem && (quem !== o!.classe || !nome) ? quem : (nome ?? falar(v, p)), 14);
};

/** `saldo 30.0`, `n = 3`: as variáveis simples de uma função, para o andar dela. */
const resumoDoQuadro = (vs: { nome: string; valor: Valor }[]) =>
  vs.filter((v) => !ehRef(v.valor) && v.nome !== 'isto' && v.valor.tipo !== 'nulo').slice(0, 3).map((v) => `${v.nome} = ${cortar(v.valor.texto!, 12)}`).join('  ');

export function acontecimentos(r: Rastro): Acontecimento[] {
  const ps = passosComFim(r);
  const de = linhasDe(r);
  const saida: Acontecimento[] = [];
  if (!ps.length) return saida;

  const tituloDe = (p: Passo, i: number, params?: { nome: string; valor: Valor }[]) => {
    const q = p.quadros[i];
    const isto = q.variaveis.find((v) => v.nome === 'isto')?.valor;
    const fora = i > 0 ? { ...p, quadros: p.quadros.slice(0, i) } : p;
    const dono = ehRef(isto) ? nomeDe(fora, isto) : undefined;
    const args = (params || []).filter((v) => v.nome !== 'isto').map((v) => (ehRef(v.valor) ? argumento(v.valor, fora, p, q.funcao) : cortar(v.valor.texto!, 14)));
    return `${dono && dono !== 'isto' ? `${dono}.` : ''}${q.funcao}(${params ? args.join(', ') : '…'})`;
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
  const contagem = { compara: 0, troca: 0, chama: 0 };
  /** De quem é a linha que está mudando as coisas, quando uma chamada acabou de voltar: a de quem recebe. */
  let recebe: { linha: number; trecho: [number, number] } | null = null;

  /** Cada posição ganha uma peça, que segue o valor quando ele muda de lugar. */
  const seguirPecas = (a: Passo | null, b: Passo) => {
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
  let estado: Estado = { passo: ps[0], andares, troca: null, pecas, juntadas, saida: r.comeca ? '' : ps[0].saida, devolvidos: [], caminho: [], foco: [] };

  /** O laço continuou sem parar para mostrar a pergunta: a volta começa no acontecimento seguinte. */
  let novaVolta = false;
  const por = (k: number, tipo: Tipo, para: Estado, base: number, frase: [string, string], extra: Partial<Acontecimento> = {}) => {
    frase = [limpar(frase[0]), limpar(frase[1])];
    const p = ps[k];
    const trecho = pedaco(de(p.arquivo)[p.linha - 1] || '', p.coluna);
    // a primeira vez é devagar; o que se repete igual anda mais depressa
    const chave = `${p.arquivo}:${p.linha}:${p.coluna}:${tipo}:${extra.conta?.valor === 'verdadeiro' || extra.conta?.valor === 'falso' ? extra.conta.valor : ''}`;
    const n = repetiu.get(chave) || 0;
    repetiu.set(chave, n + 1);
    const novas = [...(extra.alvo?.pecas || []), ...(extra.usa || [])];
    if (!novas.length && extra.alvo?.variavel) novas.push(`var:${extra.alvo.variavel}`);
    if (novas.length) para = { ...para, foco: (foco = novas.slice(0, 12)) };
    const ler = Math.min(4200, (frase[0].length + frase[1].length) * 34 + 500);
    saida.push({ k, tipo, linha: p.linha, arquivo: p.arquivo, trecho, de: estado, para, frase, dura: Math.max(Math.max(base, ler) * 0.8 ** n, base * 0.45), marco: null, ...recebe, ...extra, ...(novaVolta || extra.marco === 'volta' || extra.volta ? { volta: true } : {}) });
    novaVolta = false;
    estado = para;
  };
  const em = (k: number, mais: Partial<Estado> = {}): Estado => {
    const vistos = ps[k].objetos?.passadas || [];
    if (vistos.length) caminho = vistos;
    return { passo: ps[k], andares, troca, pecas, juntadas, saida: ps[k].saida, devolvidos, caminho, foco, ...mais };
  };
  /** As perguntas de uma condição, como a execução respondeu. Falso quando a linha não perguntou nada. */
  const perguntar = (k: number, c: Conta, p: Passo, para: Estado, extra: Partial<Acontecimento> = {}): boolean => {
    const q = perguntado(c, (t) => origem(t, p, c.partes, pecas));
    if (!q) return false;
    const certa = q.sim ? 0 : 1;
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
      const acabou = c.papel === 'enquanto';
      por(k, 'compara', para, 1500, acabou ? ['Ainda tem para onde ir? ', 'Não. O caminho acabou.'] : [`${q.ultima} `, `${q.sim ? 'Sim' : 'Não'}.`], { conta: f!.conta, marco: 'comparação', ...extra });
      return true;
    }
    if (f) {
      // (a faixa e a frase dizem a mesma coisa: `12 % 2`, e não o resto já pronto)
      const { esq, dir } = q.linhas[0];
      const conta = { ...f.conta, esq: { ...f.conta.esq, valor: esq!.valor }, dir: { ...f.conta.dir, valor: dir!.valor } };
      const depois = q.depois || (extra.linha === undefined ? depoisDaComparacao(ps, k, q.sim, conta, de) : '');
      por(k, 'compara', para, 1500, [`${q.ultima} `, `${q.sim ? 'Sim' : 'Não'}.${depois}`], { conta, marco: 'comparação', pergunta: { texto: q.ultima, opcoes: ['Sim', 'Não'], certa }, ...extra });
    } else por(k, 'decide', para, 1200 + 450 * (q.linhas.length - 1), q.frase, { linhas: q.linhas, vale: q.sim, marco: 'comparação', pergunta: { texto: q.ultima, opcoes: ['Sim', 'Não'], certa }, ...extra });
    if (c.papel === 'faz' ? q.sim : c.papel === 'ate' && !q.sim) novaVolta = true;
    return true;
  };
  /** As contas de uma linha abertas com os números, de dentro para fora. */
  const calcular = (k: number, c: Conta, quais: OperandoLido[], p: Passo, para: Estado, extra: Partial<Acontecimento> = {}): boolean => {
    const fs = quais.map((o) => contasDe(o, (t) => origem(t, p, c.partes, pecas)));
    const linhas = fs.flatMap((f) => f.linhas).slice(-LINHAS);
    const frases = fs.flatMap((f) => f.frases).slice(-LINHAS).map(([x]) => x);
    if (!linhas.length) return false;
    const u = linhas[linhas.length - 1];
    const conta = { esq: u.esq!, op: u.op!, dir: u.dir!, valor: u.fecho.slice(2) };
    por(k, 'conta', para, 1500 + 500 * (linhas.length - 1), [linhas.length > 1 ? `${frases.slice(0, -1).join(' ')} ` : 'Faz a conta. ', frases[frases.length - 1]], { conta, ...(linhas.length > 1 || u.bits ? { linhas } : {}), marco: 'conta', ...extra });
    return true;
  };
  /** Em que linha está um quadro que espera. */
  const linhaDaConta = (c: Conta, a: Passo) => ({ linha: c.linha, trecho: pedaco(de(a.arquivo)[c.linha - 1] || '', c.coluna) });

  /** O último passo de cada chamada aberta, pela altura dela na pilha. */
  const porAltura: Passo[] = [];
  for (let k = 0; k + 1 < ps.length; k++) {
    let a = ps[k];
    porAltura.length = Math.min(porAltura.length, a.quadros.length);
    porAltura[a.quadros.length] = a;
    const b = ps[k + 1];
    const antesDaqui = saida.length;
    const l = de(a.arquivo)[a.linha - 1] || '';
    let trecho = l.slice(...pedaco(l, a.coluna));
    recebe = null;
    for (const c of b.contas) contagem.compara += c.comparacoes ?? 0;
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
      if (topo?.funcao !== 'construtor' || isto(topo) !== fazendo) {
        const quem = a.quadros[A - 2];
        // enquanto nenhuma variável o segura, o objeto só reaparece no rastro mais adiante
        const onde = [b, ...ps.slice(k + 2, k + 40), ps[ps.length - 1], a].find((p) => p.montao[String(fazendo)]) ?? a;
        const ligado = filhosDe(onde, fazendo).filter((x) => x !== null).map((x) => literal({ ref: x! }, onde));
        const simples = Object.entries(onde.montao[String(fazendo)]?.campos || {}).filter(([, v]) => !ehRef(v) && v.tipo !== 'nulo');
        const valor = simples.length === 1 ? simples[0][1].texto! : lista(simples.slice(0, 3).map(([n, v]) => `${n} ${cortar(v.texto!, 20)}`));
        const c = classe(onde, fazendo) ?? 'objeto';
        // `retorna novo No(3)`: com o objeto pronto, a função que o criou também acabou
        const acabou = B <= A - 1 && quem && /^\s*retorna\b/.test((de(a.arquivo)[quem.linha - 1] || '').replace(/^.*?\b(?=retorna\b)/, '')) && andares.length >= A - 1;
        if (!acabou) andares = andares.slice(0, Math.max(1, Math.min(andares.length, B)));
        const guardou = nomeDe(b, { ref: fazendo });
        por(k, 'nasce', em(k + 1), 620, [`Nasce um objeto ${c}${valor ? ` com ${valor}` : ''}${ligado.length ? `, ligado ao ${lista(ligado).replace(' e ', ' e ao ')}` : ''}. `, guardou && guardou !== 'isto' ? `${guardou} aponta para ele.` : ''], {
          alvo: { objeto: fazendo, pecas: [`no:${fazendo}`] },
          marco: 'criação',
          ...(quem ? { linha: quem.linha, trecho: [0, 999] as [number, number] } : {}),
        });
        if (acabou) {
          A--;
          a = { ...a, quadros: a.quadros.slice(0, A), linha: quem.linha };
          dentro = a.quadros[A - 1];
          trecho = (de(a.arquivo)[quem.linha - 1] || '').replace(/^.*?\b(?=retorna\b)/, '');
          recebe = { linha: quem.linha, trecho: [0, 999] };
        } else estado = em(k + 1);
      }
      if (A === ps[k].quadros.length) continue;
    }
    if (topo?.funcao === 'construtor' && B > A) {
      estado = em(k + 1);
      continue;
    }

    // uma função que terminou para outra começar na mesma linha: `fib(3) + fib(2)`
    // (a linha do quadro era `retorna`: depois dela ele não dá mais nenhum passo)
    const devolve = /^retorna\b\s*([^;]*)/.exec(trecho);
    const doQuadro = (d: number) => {
      const c = b.contas.find((x) => x.fundo === d && x.passo !== a.passo);
      const linha = c?.linha ?? a.quadros[d - 1]?.linha ?? 0;
      const t = de(a.arquivo)[linha - 1] || '';
      return c ? t.slice(...pedaco(t, c.coluna)) : t;
    };
    const anonima = B > 1 && chamadaAnonima(b, de(b.arquivo)[b.linha - 1] || '');
    if (chamadaAnonima(a, l) && B <= A) {
      // `(p) => p + 3`: a conta desta chamada, e depois a próxima, com outro valor
      const dela = b.contas.find((x) => x.passo === a.passo);
      const partes = dela?.partes ?? [];
      const f = dela ? contaDe(dela, a, pecas) : null;
      const v = variavel(a, trecho.trim());
      const valor = cortar(partes[partes.length - 1]?.valor ?? (v ? falar(v, a) : trecho.trim()), 40);
      const com = lista(dentro!.variaveis.slice(0, 3).map((x) => `${x.nome} = ${cortar(falar(x.valor, a), 14)}`));
      if (dela && (dela.perguntas?.length ?? 0) > 1 && perguntar(k, dela, a, estado)) {
        // as perguntas já disseram a resposta
      } else if (f?.compara) {
        const { esq, op, dir } = f.conta;
        const sim = valor === 'verdadeiro';
        const texto = `${esq.valor} ${EM_PALAVRAS[op]} ${dir.valor}?`;
        por(k, 'compara', estado, 1500, [`${texto} `, `${sim ? 'Sim' : 'Não'}. A função anônima devolve ${valor}.`], { conta: f.conta, marco: 'comparação', pergunta: { texto, opcoes: ['Sim', 'Não'], certa: sim ? 0 : 1 } });
      } else if (f) por(k, 'conta', estado, 1500, [`Com ${com}, a função anônima devolve ${valor}.`, ''], { conta: f.conta, marco: 'retorno' });
      else por(k, 'devolve', estado, 900, [`Com ${com}, a função anônima devolve ${valor}.`, ''], { marco: 'retorno', valor: cortar(valor, 22) });
      if (A === B && anonima) {
        const titulo = tituloDe(b, B - 1, topo.variaveis);
        andares = [...andares.slice(0, -1), { funcao: topo.funcao, titulo, texto: resumoDoQuadro(topo.variaveis) }];
        contagem.chama++;
        por(k, 'chama', em(k + 1), 1100, [`Outra chamada, agora com ${lista(topo.variaveis.slice(0, 3).map((x) => `${x.nome} = ${cortar(falar(x.valor, b), 14)}`))}.`, ''], { marco: 'chamada' });
        continue;
      }
    }
    const emenda = B > 1 && ((anonima && B <= A) || (A === B ? !!devolve : B < A && /\bretorna\b/.test(doQuadro(B))));
    const voltou = B < A || emenda;
    const chamou = B > A || emenda;
    // a conta da linha que terminou: a daqui e, depois de uma volta, a de quem recebeu o valor
    let minha = b.contas.find((x) => (A < ps[k].quadros.length ? x.fundo === A : x.passo === a.passo));
    let feita = minha ? contaDe(minha, a, pecas) : null;
    /** Quem vê as variáveis da linha: o quadro dela, antes de ela rodar. */
    let daqui = a;
    /** A conta já apareceu inteira quando o valor voltou. */
    let mostrada = false;
    /** A variável que recebeu o que a chamada devolveu, dita na própria volta. */
    let jaGuardou = '';
    // a linha que saiu inteira da tabela (`para cada [a, b] em pares`) acende inteira
    const inteiras = (d: Desenho) => (d.forma === 'matriz' && !d.letreiro && d.marcas?.linhas.length === 1 && !d.marcas.lidas.length ? d.marcas.linhas : []).map((l) => [l, 0, (b.montao[String(d.grade![l])]?.itens?.length ?? 0) - 1]);
    const lidas = (espera: boolean) => b.desenhos.filter((d) => (espera || !d.espera) && d.grade).flatMap((d) => pecasDos(d, b, pecas, [...(d.marcas?.lidas ?? []), ...inteiras(d)]));
    const usa = [...lidas(false), ...(b.letras ?? []).flatMap((x) => x.marcas.lidas.flatMap(([de, ate]) => Array.from({ length: Math.min(20, ate - de + 1) }, (_, i) => `letra:${x.nome}:${de + i}`)))];
    const feitos = new Set<number>();
    // o fim de um procedimento: o que ele mudou aparece antes de ele voltar
    const noFim = voltou && !devolve;
    let voltando = noFim;
    const agora = () => (voltando ? { ...em(k + 1), passo: aindaDentro(a, b), saida: a.saida } : em(k + 1));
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
      let conta = operador || mostrada ? undefined : feita && !feita.compara && feita.conta.valor === novo ? feita.conta : undefined;
      let linhas: Linha[] = [];
      const raiz = minha?.calculos?.find((x) => x.texto === fonte || x.texto === fonte.replace(/^\((.*)\)$/, '$1'));
      const abrir = (o: OperandoLido) => contasDe(o, (t) => origem(t, daqui, minha?.partes ?? [], pecas)).linhas;
      if (conta && raiz) linhas = abrir(raiz);
      if (operador && era !== undefined) {
        const parte = minha?.partes.find((x) => x.texto === fonte);
        const dir: Operando = { valor: parte?.valor ?? raiz?.valor ?? variavel(daqui, fonte)?.texto ?? fonte, nome: fonte, de: origem(fonte, daqui, minha?.partes ?? [], pecas) };
        const esq: Operando = { valor: era, nome, de: alvo.variavel ? { variavel: alvo.variavel } : alvo.pecas ? { peca: alvo.pecas[0] } : null };
        if (era.length + dir.valor.length + novo.length <= CABE) conta = { esq, op: operador, dir, valor: novo };
        if (conta) linhas = [...(raiz && !mostrada ? abrir(raiz) : []), { esq, op: operador, dir, fecho: `= ${novo}`, bom: true, bits: emBits(operador, era, dir.valor, novo) }];
        if (dir.de && 'casa' in dir.de) juntadas = new Set([...juntadas, dir.de.casa.join(':')]);
      }
      if (!conta) {
        const mesmoValor = era !== undefined && era === novo;
        const pouco = mesmoValor && velho!.exato !== valor.exato;
        por(k, 'guarda', agora(), 900, [pouco ? `${nome} muda tão pouco que ainda é ${cortar(novo, 40)}, arredondando.` : mesmoValor ? `${nome} continua ${cortar(novo, 40)}.` : era !== undefined ? `${nome} era ${cortar(era, 40)} e agora é ${cortar(novo, 40)}.` : `${nome} ${velho ? 'agora é' : 'começa em'} ${cortar(novo, 60)}.`, ''], { alvo: { ...alvo, era }, usa, marco: velho ? 'mudança' : null, ...extra });
        return;
      }
      const alt = alternativas(conta.valor, [conta.dir.valor, conta.esq.valor, String(Number(conta.valor) + 1)]);
      const faz = fraseDaConta(conta);
      const soma = operador === '+';
      linhas = linhas.slice(-LINHAS);
      const abertas = linhas.length > 1 || linhas[0]?.bits;
      const antes = linhas.slice(0, -1).map((x) => `${fraseDaConta({ esq: x.esq!, op: x.op!, dir: x.dir!, valor: x.fecho.slice(2) })} `).join('');
      por(k, 'conta', agora(), 1900 + 500 * Math.max(0, linhas.length - 1), [`${antes && !soma ? `A conta de ${nome}: ` : ''}${antes ? (soma ? antes : minuscula(antes)) : ''}${soma ? `Pega o ${conta.dir.valor} e junta em ${nome}. ` : antes ? '' : `Faz a conta e guarda em ${nome}. `}`, faz], {
        conta,
        ...(abertas ? { linhas } : {}),
        usa,
        alvo: { ...alvo, era },
        marco: 'mudança',
        pergunta: alt ? { texto: `Quanto ${nome} vai valer?`, ...alt } : undefined,
        ...extra,
      });
    };

    /** As estruturas e os objetos que mudaram por dentro. */
    const porDentro = () => {
      const velhos = new Map(a.desenhos.map((d) => [d.id, d]));
      for (const d of b.desenhos) {
        // o grafo de uma matriz e a árvore de um vetor mudam com eles: quem fala é a matriz, é o vetor
        if (d.espera || d.rotulo || feitos.has(d.id)) continue;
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
            por(k, 'muda', agora(), 1000, [`${d.nomes[0] ?? 'o quadro'}: entrou a linha ${l}, ${falar(sao[l], b)}.`, ''], { alvo: { pecas: d.forma === 'matriz' ? pecasDos(d, b, pecas, [[l, 0, 59]]).filter((q) => Number(q.split(':')[3]) < (b.montao[String(d.grade![l])]?.itens?.length ?? 0)) : [] }, usa, marco: 'mudança' });
            continue;
          }
          if (escritas.length === 1 && d.forma !== 'conjunto') {
            // uma casa só: dá para mostrar a conta que levou a ela
            const [t0, t1] = [d.marcas!.escritas[0], n];
            const [linha, c] = t0.length === 3 ? [t0[0], t0[1]] : [-1, t0[0]];
            const doMontao = (p: Passo, o: typeof m): Valor | undefined => (o?.entradas ? o.entradas.find(([x]) => mesmoValor(x, t1!.entradas![c]?.[0]))?.[1] : linha < 0 ? o?.itens?.[c] : p.montao[String(o?.itens?.[linha]?.ref)]?.itens?.[c]);
            const [v0, v1] = [doMontao(a, m), doMontao(b, n)];
            if (v1 && !ehRef(v1)) {
              const nome = n.entradas ? `${d.nomes[0]}[${resumo(n.entradas[c][0], b.montao)}]` : `${d.nomes[0]}${linha < 0 ? '' : `[${linha}]`}[${c}]`;
              guardar(nome, v0, v1, { pecas: escritas }, {});
              continue;
            }
          }
          const frase = fraseDoPasso(d as DesenhoDeGrade, b.montao, a.montao, !!b.comparou, true);
          const entraram = pecasNovas(d, a, b, pecas);
          por(k, 'muda', agora(), 1000, [`${d.nomes.length && !frase.startsWith(d.nomes[0]) ? `${d.nomes[0]}: ${minuscula(frase || 'mudou.')}` : frase || 'mudou.'}`, ''], { alvo: { pecas: escritas.length ? escritas : entraram }, usa, marco: 'mudança' });
        } else if (velho?.cena && d.cena) {
          // só o que é da estrutura: um nome que andou não é uma mudança nela
          const so = (z: Desenho) => JSON.stringify(z.cena!.pecas.filter((q) => !q.chave?.startsWith('nome:')).map(({ uso: _, ...q }) => q));
          if (!d.doPrograma && so(d) === so(velho)) continue;
          const x = mudancasDaCena(d.cena, velho.cena);
          const textos = new Map(velho.cena.pecas.map((q) => [q.chave, q.texto]));
          const mexidas = d.cena.pecas.filter((q) => q.chave && !q.chave.startsWith('nome:') && (x.novas.has(q.chave) || (x.mudaram.has(q.chave) && textos.get(q.chave) !== q.texto) || q.uso === 'escrita')).map((q) => q.chave!);
          if (d.doPrograma) {
            const doNo = (z: Desenho) => z.cena!.pecas.flatMap((q) => (/^o\d+$/.test(q.chave ?? '') ? [[Number(q.chave!.slice(1)), q.texto ?? ''] as [number, string]] : []));
            const escritos = new Map([...doNo(velho), ...doNo(d)]);
            const ms = mudancasDaMemoria([...escritos.keys(), ...(velho.cobre ?? []), ...(d.cobre ?? []), d.id], { id: d.id, nome: d.nomes[0] ?? d.titulo ?? '' }, b, a, trecho, escritos, new Set(b.desenhos.filter((z) => z.id !== d.id && a.desenhos.some((y) => y.id === z.id)).map((z) => z.id)));
            const alvo = { pecas: [...new Set([...ms.map((m) => `cena:${d.id}:o${m.no}`), ...mexidas.map((c) => `cena:${d.id}:${c}`)])] };
            if (ms.length === 1 && ms[0].onde && ms[0].eh) guardar(ms[0].onde, ms[0].era, ms[0].eh, alvo, {});
            else if (ms.length) por(k, 'muda', agora(), 1200, [`${ms.slice(0, 2).map((m) => m.frase).join('. ')}.`, ''], { alvo, marco: 'mudança' });
            continue;
          }
          // o heap mostra o mesmo valor na árvore e no vetor
          const curto = x.resumo.replace(/^(Entraram|Saíram) (.+)\.$/u, (tudo, verbo: string, xs: string) => {
            const meio = (xs.length - 3) / 2;
            return xs.slice(meio) === ` e ${xs.slice(0, meio)}` ? `${verbo === 'Entraram' ? 'Entrou' : 'Saiu'} ${xs.slice(0, meio)}.` : tudo;
          });
          const [agora1, antes1] = [d.inteiro ?? d, velho.inteiro ?? velho];
          const frase = fraseDaCena(agora1, antes1, !!b.comparou, false, b, a) || curto || 'mudou de forma.';
          const nome = d.rotulo ?? d.nomes[0] ?? d.titulo ?? d.forma;
          por(k, 'muda', agora(), 1200, [frase.startsWith(nome) ? frase : `${nome}: ${d.cena.pecas.some((q) => q.texto && semAspas(frase).startsWith(semAspas(q.texto))) ? frase : minuscula(frase)}`, ''], { alvo: { pecas: mexidas.map((c) => `cena:${d.id}:${c}`) }, marco: 'mudança' });
        }
      }

      // os objetos que nenhum desenho mostra: o campo que mudou
      const cobertas = new Set([...(a.cobertas || []), ...(b.cobertas || [])]);
      for (const [id, o] of Object.entries(b.montao)) {
        const v = a.montao[id];
        if (!o.campos || !v?.campos || v === o || cobertas.has(Number(id))) continue;
        const escrito = /^([\p{L}\d_]+)[!?]?\./u.exec(trecho)?.[1];
        const quem = escrito && variavel(agora().passo, escrito)?.ref === Number(id) ? escrito : nomeDe(agora().passo, { ref: Number(id) });
        const nome = quem && quem !== 'isto' ? quem : o.classe && valorDoObjeto(a, Number(id)) !== o.classe ? `${o.classe} ${valorDoObjeto(a, Number(id))}` : (o.classe ?? 'objeto');
        const dele = (campo: string) => (quem && quem !== 'isto' ? `${quem}.${campo}` : quem ? campo : `${campo} de ${nome}`);
        for (const [campo, x] of Object.entries(o.campos)) {
          const antes = v.campos[campo];
          if (mesmo(antes, x) || (!ehRef(x) && !ehRef(antes) && antes?.texto === x.texto)) continue;
          const alvo = { objeto: Number(id), pecas: [`valor:${id}:${campo}`, `no:${id}`] };
          if (ehRef(x) || (ehRef(antes) && x.tipo === 'nulo')) por(k, 'muda', agora(), 1200, [`${dele(campo)} agora ${!ehRef(x) ? 'é nulo' : b.montao[String(x.ref)]?.tipo === 'função' || /^função/.test(literal(x, b)) ? 'guarda uma função' : `aponta para ${oValor(x, b)}`}.`, ''], { alvo, marco: 'mudança' });
          else guardar(dele(campo), antes, x, alvo, {});
        }
      }

    };
    if (noFim) {
      porDentro();
      voltando = false;
    }

    if (voltou) {
      const ate = emenda ? B - 1 : B;
      let valor: string | undefined;
      // `retorna a * b` e `retorna a > 0 e b > 0`: a conta aparece com os números antes de o valor sair
      if (devolve && minha?.perguntas?.length) perguntar(k, minha, a, { ...estado, andares }, { usa });
      else if (devolve && minha?.calculos?.length) calcular(k, minha, minha.calculos, a, { ...estado, andares }, { usa });
      if (devolve?.[1]) {
        const v = variavel(a, devolve[1].trim());
        valor = v ? falar(v, a) : (minha?.partes[minha.partes.length - 1]?.valor ?? (/^(-?[\d.]+|"[^"]*"|verdadeiro|falso|nulo)$/.test(devolve[1].trim()) ? devolve[1].trim() : undefined));
      }
      for (let d = A - 1; d >= ate && andares.length > 1; d--) {
        const c = b.contas.find((x) => x.fundo === d && x.passo !== a.passo);
        const saiu = andares[andares.length - 1];
        const doOutro = c?.partes.find((x) => new RegExp(`(^|[.])${saiu.funcao}\\(`).test(x.texto) && !dividir(x.texto))?.valor;
        const v = (valor ?? doOutro) === undefined ? undefined : dito(comNome((valor ?? doOutro)!, [b, a]));
        if (v !== undefined && d === A - 1) {
          const curto = cortar(v, 22);
          andares = [...andares.slice(0, -1), { ...saiu, texto: curto }];
          por(k, 'devolve', { ...estado, andares }, 900, [`${saiu.titulo} devolve ${curto}.`, ''], { marco: 'retorno', valor: curto });
        }
        const deCima = andares[andares.length - 2];
        if (v !== undefined) devolvidos = [...devolvidos.slice(-40), `${saiu.titulo} = ${cortar(v, 22)}`];
        const cheio = deCima.texto.includes(VAO) ? deCima.texto.replace(VAO, cortar(v ?? '', 22)) : deCima.texto;
        const antigo = deVoltaA(a, d, porAltura[d]);
        const daVolta = c && contaDe(c, antigo, pecas);
        const conta = daVolta && !daVolta.compara ? daVolta.conta : undefined;
        const ultima = d === ate && !emenda;
        // `x = 3 + f(2)` vira `x = 7`
        const guarda = /^[^=<>!]+ = /.exec(deCima.texto)?.[0] ?? '';
        andares = [...andares.slice(0, -2), { ...deCima, texto: conta && deCima.texto.includes(VAO) ? `${guarda}${conta.valor}` : cheio }];
        const alt = conta && alternativas(conta.valor, [v ?? '', conta.esq.valor, String(Number(conta.esq.valor) + Number(conta.dir.valor))]);
        const para = ultima ? em(k + 1, { saida: a.saida }) : { ...estado, passo: antigo, andares, devolvidos };
        const principal = deCima.titulo === 'programa principal';
        const quem = principal ? 'o programa principal' : deCima.titulo;
        const lugar = c ? linhaDaConta(c, a) : a.quadros[d - 1] ? { linha: a.quadros[d - 1].linha, trecho: [0, 999] as [number, number] } : { linha: 0 };
        // quem chamou pode ser uma função pronta, que recebe o valor antes da linha: `nomes.ordenar(porAno)`
        const pronta = funcaoPronta(de(a.arquivo)[lugar.linha - 1] || '', saiu.funcao);
        // `x = f(3)`: receber e guardar são o mesmo gesto
        const nova = ultima && !conta && c?.papel === 'guarda' ? /^(?:(?:var|const)\s+)?([\p{L}_][\p{L}\d_]*)\s*(?::[^=]*)?=\s*[\p{L}\d_.!?]+\(/u.exec((de(a.arquivo)[c.linha - 1] || '').slice(c.coluna - 1))?.[1] : undefined;
        const guardado = nova && variavel(b, nova)?.texto === v ? nova : undefined;
        if (guardado) jaGuardou = guardado;
        if (v === undefined) por(k, 'volta', para, 620, [`${saiu.titulo} terminou. Volta para ${quem}.`, ''], { marco: 'retorno', ...lugar });
        else
          por(k, 'volta', para, 1500, conta
            ? [`O ${cortar(v, 22)} sobe para ${quem}, que estava esperando. `, fraseDaConta(conta)]
            : [`${pronta ?? (principal ? 'O programa principal' : quem)} recebe ${cortar(v, 22)}${guardado ? ` e guarda em ${guardado}` : ''}.`, ''],
          { conta, valor: cortar(v, 22), ...lugar, marco: 'retorno', pergunta: alt ? { texto: `Quanto dá ${conta!.esq.valor} ${comoSeDiz(conta!.op)} ${conta!.dir.valor}?`, ...alt } : undefined });
        // `se f(a) * f(b) <= 0`: com o valor em mãos, a pergunta. Só `se ehPrimo(n)` a volta já respondeu
        const so = c?.perguntas?.length === 1 && !!c.perguntas[0].chama && !c.perguntas[0].nega;
        if (c?.perguntas?.length && !so && v !== undefined) perguntar(k, c, antigo, { ...para, andares }, lugar);
        if (ultima) [minha, feita, daqui, mostrada, recebe] = [c, daVolta && !daVolta.compara ? daVolta : null, antigo, !!conta, lugar.linha ? (lugar as { linha: number; trecho: [number, number] }) : null];
        // o que o quadro de cima devolve, se a linha dele era `retorna`
        valor = /\bretorna\b/.test(doQuadro(d)) ? (c?.partes[c.partes.length - 1]?.valor ?? v) : undefined;
      }
      if (!emenda) andares = andares.slice(0, Math.max(1, B));
      // dali em diante quem fala é a linha que recebeu
      if (recebe) {
        const t = de(a.arquivo)[recebe.linha - 1] || '';
        trecho = t.slice(...recebe.trecho).trim().replace(/^.*\}\s*/, '');
        lerLinha();
      }
    }

    if (chamou) {
      const fora = emenda ? { ...a, quadros: a.quadros.slice(0, B - 1) } : a;
      const q = fora.quadros[fora.quadros.length - 1];
      for (let i = fora.quadros.length; i < B; i++) {
        const novo = b.quadros[i];
        const titulo = tituloDe(b, i, novo.variaveis);
        const deCima = andares[andares.length - 1];
        const base = emenda ? deCima.texto : trecho.replace(/;$/, '').replace(/^(retorna|se|enquanto|senao se)\s+/, '');
        const e = abrirVao(base, novo.funcao.replace(/^.*\./, ''), fora);
        const simples = novo.variaveis.filter((v) => !ehRef(v.valor));
        andares = [...andares.slice(0, -1), { ...deCima, texto: cortar(e.vao, 40) }, { funcao: novo.funcao, titulo, texto: resumoDoQuadro(novo.variaveis) }];
        if (i < B - 1) continue;
        const recursiva = q?.funcao === novo.funcao;
        const pronta = funcaoPronta((emenda && q ? de(a.arquivo)[q.linha - 1] : l) || '', novo.funcao);
        const com = lista(simples.slice(0, 4).map((v) => `${v.nome} = ${cortar(v.valor.texto!, 18)}`));
        contagem.chama++;
        caminho = [];
        por(k, 'chama', em(k + 1), 1500, [
          recursiva ? `${deCima.titulo} chama ${titulo}. ` : `${pronta ?? (deCima.titulo === 'programa principal' ? 'O programa' : deCima.titulo)} chama ${titulo}. `,
          recursiva ? 'Desce um andar, e a conta de cima fica esperando.' : com ? `Começa com ${com}.` : '',
        ], { marco: 'chamada', usa: emenda ? undefined : lidas(true), ...(emenda && q ? { linha: q.linha, trecho: [0, 999] as [number, number] } : {}) });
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
      const v = mostrar(o);
      por(k, 'decide', em(k + 1), 1300, [`${o.texto === v ? 'O valor' : o.texto} é ${v}. `, minha.caso === 'padrao' ? 'Nenhum caso serve, então vai para o padrao.' : `Entra no caso ${minha.caso}.`], { usa, vale: true, linhas: [{ esq: { valor: v, nome: o.texto, de: origem(o.texto, daqui, minha.partes, pecas) }, fecho: minha.caso === 'padrao' ? 'padrao' : `caso ${minha.caso}`, bom: true }], marco: 'comparação' });
    }
    // o que a linha pergunta e calcula antes de guardar: `v.adicionar(a + b)`, `maior = a > b`
    if (minha && !mostrada && !devolve) {
      if (!voltou && minha.perguntas?.length) perguntar(k, minha, daqui, { ...estado, andares });
      const abertas = (minha.calculos ?? []).filter((x) => !(minha!.papel === 'guarda' && (x.texto === fonte || x.texto === fonte.replace(/^\((.*)\)$/, '$1'))) && !facil(x));
      if (abertas.length) calcular(k, minha, abertas, daqui, { ...estado, andares }, { usa });
    }

    // uma troca: tira um, passa o outro, põe o que ficou fora
    if (!troca) {
      const t = trocaEm(ps, k);
      if (t) {
        troca = t;
        por(k, 'troca', em(k + 1), 800, [`Tira ${oValor(itens(a, t.id)![t.p], a)} do lugar e guarda em ${t.nome}.`, ''], { marco: 'troca' });
        contagem.troca++;
        continue;
      }
    } else {
      const v = itens(b, troca.id)!;
      if (troca.fase === 1) {
        troca = { ...troca, fase: 2 };
        por(k, 'troca', em(k + 1), 800, [`${maiuscula(oValor(v[troca.p], b))} passa por baixo, para a posição ${troca.p}.`, '']);
      } else {
        const t = troca;
        const atual = pecas[t.id].slice();
        if (atual.length) [atual[t.p], atual[t.q]] = [atual[t.q], atual[t.p]];
        pecas = { ...pecas, [t.id]: atual };
        troca = null;
        por(k, 'troca', em(k + 1), 900, [`${maiuscula(oValor(v[t.q], b))} entra na posição ${t.q}. Trocados.`, '']);
      }
      continue;
    }
    const permuta = permutaEm(a, b);
    if (permuta) {
      const v = itens(b, permuta.id)!;
      const [x, y] = [oValor(v[permuta.q], b), oValor(v[permuta.p], b)];
      const d = b.desenhos.find((z) => z.id === permuta.id)!;
      contagem.troca++;
      feitos.add(permuta.id);
      por(k, 'permuta', em(k + 1), 1200, [`${maiuscula(x)} e ${y} trocam de lugar. `, `Agora ${y} está na posição ${permuta.p} e ${x} na ${permuta.q}.`], { alvo: { pecas: [chaveDaCasa(d, b, pecas, 0, permuta.p), chaveDaCasa(d, b, pecas, 0, permuta.q)] }, marco: 'troca' });
    }

    const va = variaveisDe(B < A ? { ...a, quadros: a.quadros.slice(0, B) } : a);
    for (const x of variaveisDe(b)) {
      const velha = va.find((v) => v.nome === x.nome);
      // `para _ em 0..3`: o nome diz que o valor não interessa
      if ((velha && mesmo(velha.valor, x.valor)) || /^_+$/.test(x.nome) || x.nome === jaGuardou) continue;
      const doLaco = new RegExp(`^para\\s+(?:cada\\s+)?${x.nome}\\s+em\\b`, 'u').test(trecho);
      const grade = ehRef(x.valor) ? b.desenhos.find((d) => d.id === x.valor.ref) : undefined;
      if (grade && !(a.montao[String(grade.id)] && a.desenhos.some((d) => d.id === grade.id))) {
        feitos.add(grade.id);
        por(k, 'cria', em(k + 1), 1500, [`${x.nome} ${dizer(grade, b)}`, ''], { alvo: { pecas: [`bloco:${grade.id}`] }, marco: 'criação' });
      } else if (ehRef(x.valor) || (velha && ehRef(velha.valor))) {
        const indo = ehRef(x.valor) ? x.valor.ref : null;
        const deLa = velha && ehRef(velha.valor) ? velha.valor.ref : null;
        const arvore = naArvore(b, deLa) || naArvore(b, indo);
        const obj = indo === null || !!b.montao[String(indo)]?.campos;
        const alvo = { variavel: x.nome, objeto: indo ?? undefined, pecas: indo === null ? [] : [`no:${indo}`] };
        // o nome de quem já segura o mesmo valor aqui, e não na função que acabou
        const outro = ehRef(x.valor) ? variaveisDe(daqui).find((z) => z.nome !== x.nome && mesmo(z.valor, x.valor))?.nome : undefined;
        const [nomeDela, nomeDele] = [deLa === null ? '' : literal({ ref: deLa }, b.montao[String(deLa)] ? b : a), indo === null ? '' : literal(x.valor, b)];
        // `it` passa por um vetor de objetos: cada um é o próximo, e não um lugar de onde se sai
        if (!obj || (doLaco && !arvore && indo !== null && deLa !== null)) por(k, 'anda', em(k + 1), 900, [doLaco ? `${x.nome} pega o próximo: ${cortar(resumo(x.valor, b.montao), 40)}.` : outro ? `${x.nome} aponta para o mesmo que ${outro}.` : `${x.nome} ${voltou ? 'recebe' : 'aponta para'} ${cortar(resumo(x.valor, b.montao), 40)}.`, ''], { alvo, usa, volta: doLaco });
        // uma cor, um dia da semana: é um valor, e não um lugar aonde se vai
        else if (varianteSemDados(b.montao[String(indo)])) por(k, 'anda', em(k + 1), 900, [deLa === null ? `${x.nome} começa em ${nomeDele}.` : `${x.nome} era ${nomeDela} e agora é ${nomeDele}.`, ''], { alvo, usa });
        else if (deLa === null) {
          const raiz = arvore && indo !== null && filhosDe(b, indo).some((f) => f !== null) && !Object.keys(b.montao).some((o) => filhosDe(b, Number(o)).includes(indo));
          const novo = indo !== null && !a.montao[String(indo)];
          por(k, 'anda', em(k + 1), 900, [indo === null ? `${x.nome} começa em nulo.` : novo && saida[saida.length - 1]?.tipo === 'nasce' ? `${x.nome} guarda esse objeto.` : !velha && nomeDele === b.montao[String(indo)]?.classe ? `${x.nome} é ${pelosCampos(indo!, b) ?? `um objeto ${nomeDele}`}.` : !velha && !filhosDe(b, indo!).length ? `${x.nome} é ${falar(x.valor, b)}.` : `${x.nome} ${velha ? 'vai para' : 'começa no'} ${literal(x.valor, b)}${raiz ? ', no alto da árvore' : ''}.`, ''], { alvo });
        } else if (!arvore) {
          por(k, 'anda', em(k + 1), 1000, [indo === null ? `${x.nome} vai para nulo: não tem mais ninguém.` : nomeDela === nomeDele ? (falar(x.valor, b) !== falar({ ref: deLa }, b) ? `${x.nome} agora é ${falar(x.valor, b)}.` : `${x.nome} agora é outro ${nomeDele}.`) : `${x.nome} estava no ${nomeDela} e agora está no ${nomeDele}.`, ''], { alvo, marco: 'descida' });
        } else {
          const lado = filhosDe(b, deLa).indexOf(indo);
          const campos = Object.entries(b.montao[String(deLa)]?.campos || {}).filter(([, v]) => v.tipo === 'nulo' || ehRef(v));
          const escrito = /\.([\p{L}\d_]+)[!?]?\s*;?$/u.exec(trecho)?.[1];
          const pelo = campos.some(([n]) => n === escrito) ? escrito! : (campos[lado]?.[0] ?? '');
          const fora = alcance(b, deLa).size - 1 - alcance(b, indo ?? undefined).size;
          const direcao = pelo ? `Vai pela ${pelo}` : 'Anda';
          por(k, 'anda', em(k + 1), 1300, [
            indo === null ? `${direcao} do ${nomeDela}, e lá não tem ninguém.` : `${direcao}${nomeDele === pelo ? '' : `, até o ${nomeDele}`}. `,
            indo !== null && fora > 0 ? (fora === 1 ? 'Um nó não precisa mais ser olhado.' : `${fora} nós não precisam mais ser olhados.`) : '',
          ], { alvo, marco: 'descida' });
        }
      } else if (/^para\b/.test(trecho) && !doLaco) {
        const aponta = b.desenhos.some((d) => d.apontados?.some((z) => z.nome === x.nome));
        por(k, 'indice', em(k + 1), aponta ? 520 : 760, [`${x.nome} ${velha || x.valor.texto !== '0' ? 'vai para' : 'começa em'} ${x.valor.texto}.`, ''], { alvo: { variavel: x.nome }, ...(b.desenhos.some((d) => !d.espera && inteiras(d).length) && { usa }), marco: 'volta' });
      } else if (doLaco) {
        por(k, 'indice', em(k + 1), 900, [`${x.nome} pega o próximo valor: ${cortar(x.valor.texto!, 40)}.`, ''], { alvo: { variavel: x.nome }, usa, marco: 'volta' });
      } else guardar(x.nome, velha?.valor, x.valor, { variavel: x.nome }, {});
    }

    if (!noFim) porDentro();

    if (b.saida.length > a.saida.length) {
      const veio = b.saida.slice(a.saida.length);
      const t = veio.trim();
      const pulou = veio.split('\n').length - 1;
      const c = voltou ? b.contas.find((x) => x.fundo === B && x.passo !== a.passo) : undefined;
      por(k, 'escreve', em(k + 1), 1300, [t ? `O programa escreve: ${cortar(t.replace(/\n+/g, ' / '), 90)}` : pulou ? 'O programa pula uma linha.' : `O programa escreve ${veio.length === 1 ? 'um espaço' : `${veio.length} espaços`}.`, ''], { usa, marco: 'escrita', ...(c ? linhaDaConta(c, a) : {}) });
    }
    if (B > 1 && andares.length === B && saida.length > antesDaqui && !voltou) {
      const texto = resumoDoQuadro(topo.variaveis);
      if (texto && texto !== andares[B - 1].texto) {
        andares = [...andares.slice(0, -1), { ...andares[B - 1], texto }];
        const u = saida[saida.length - 1];
        u.para = { ...u.para, andares };
      }
    }
    if (saida.length === antesDaqui) estado = em(k + 1);
    else estado = { ...saida[saida.length - 1].para, passo: b, andares, troca, pecas, juntadas, saida: b.saida, devolvidos };
  }

  const u = ps.length - 1;
  if (r.acaba && r.truncado) {
    // um laço sem fim: o erro do limite não é de nenhuma linha que a cena mostrou
    por(Math.max(0, u - 1), 'fim', em(u, { fim: true, saida: ps[u].saida }), 2400, [r.erro ? 'O programa não para sozinho. ' : 'A gravação para aqui, e o programa continuava. ', r.erro ? 'Confira o que faz o laço terminar.' : ''], { marco: 'fim', linha: 0, trecho: [0, 0] });
  } else if (r.acaba && r.pede) {
    const pergunta = r.saida.trimEnd().split('\n').pop()?.trim() ?? '';
    por(u, 'pede', { ...em(u), saida: r.saida }, 900, ['O programa espera uma resposta. ', pergunta && !r.saida.endsWith('\n') ? cortar(pergunta, 70) : ''], { marco: 'fim' });
  } else if (r.acaba && r.erro) {
    const linha = r.erro.linha || ps[u].linha;
    por(u, 'erro', { ...em(u), saida: r.saida }, 2400, [`O programa parou na linha ${linha}. `, `${maiuscula(cortar(r.erro.mensagem, 150))}.`], { marco: 'erro', linha, trecho: [0, 999] });
  } else if (r.acaba) {
    const um = (n: number, s: string, p: string) => (n ? [`${n.toLocaleString('pt-BR')} ${n === 1 ? s : p}`] : []);
    const contas = r.comeca ? [...um(contagem.compara, 'comparação', 'comparações'), ...um(contagem.troca, 'troca', 'trocas'), ...um(contagem.chama, 'chamada', 'chamadas')] : [];
    por(Math.max(0, u - 1), 'fim', em(u, { fim: true, saida: r.saida }), 1800, [`Fim do programa. `, contas.length ? `${contas.length === 1 && contas[0].startsWith('1 ') ? 'Foi' : 'Foram'} ${lista(contas)}.` : ''], { marco: 'fim', linha: 0, trecho: [0, 0] });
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
  if (!saida.length) por(u, 'guarda', em(u), 1200, [ps[u].explicacao ? `${maiuscula(ps[u].explicacao)}.` : 'O programa está aqui.', '']);
  // com o trecho inteiro na mão, as chamadas de uma recursão que se divide
  if (r.comeca && r.acaba) anotarRecursao(ps, saida);
  return saida;
}

/** `é uma tabela de 5 linhas e 5 colunas.`, `é um dicionário vazio.` */
function dizer(d: Desenho, p: Passo): string {
  const o = p.montao[String(d.id)];
  const n = (o?.itens || o?.entradas || []).length;
  if (d.forma === 'matriz') {
    const cols = d.grade!.map((l) => p.montao[String(l)]?.itens?.length ?? 0);
    const col = Math.max(0, ...cols);
    return cols.every((c) => c === col) ? `é uma tabela de ${n} linhas e ${col} colunas.` : `é uma tabela de ${n} linhas.`;
  }
  if (d.forma === 'vetor') {
    const numeros = o?.itens?.every((x) => x.tipo === 'inteiro' || x.tipo === 'real');
    // poucos valores: dizer quais é melhor do que dizer quantos
    const quais = (o?.itens ?? []).map((x) => falar(x, p));
    if (n > 2 && quais.every((x) => x === quais[0])) return `guarda ${cortar(quais[0], 30)} em todas as ${n.toLocaleString('pt-BR')} posições.`;
    if (n === 1 && quais[0].length <= 44) return `guarda ${quais[0]}.`;
    if (n > 1 && n <= 5 && quais.join(', ').length <= 44) return `guarda ${lista(quais)}.`;
    return n ? `guarda ${n.toLocaleString('pt-BR')} ${n === 1 ? 'valor' : numeros ? 'números' : 'valores'}${n > 1 ? ', um em cada posição' : ''}.` : 'é um vetor vazio.';
  }
  if (d.forma === 'tupla') return `é uma tupla de ${n} valores.`;
  if (d.forma === 'conjunto') return n ? `é um conjunto de ${n} ${n === 1 ? 'valor' : 'valores'}, sem repetir nenhum.` : 'é um conjunto vazio.';
  if (d.forma === 'dicionário') return n ? `é um dicionário com ${n} ${n === 1 ? 'chave' : 'chaves'}.` : 'é um dicionário vazio.';
  const nome = (d.titulo || d.forma).replace(/\s*#\d+$/, '');
  return `é ${/^(fila|pilha|lista|[aá]rvore|tabela|trie)/i.test(nome) ? 'uma' : 'um'} ${nome}${d.cena?.pecas.some((x) => /^(caixa|circulo)$/.test(x.tipo) && x.texto) ? '' : ', ainda sem nada dentro'}.`;
}

/** As casas que entraram numa grade que cresceu. */
function pecasNovas(d: Desenho, a: Passo, b: Passo, pecas: Record<string, number[]>): string[] {
  const n = (b.montao[String(d.id)]?.itens || b.montao[String(d.id)]?.entradas || []).length;
  const eram = (a.montao[String(d.id)]?.itens || a.montao[String(d.id)]?.entradas || []).length;
  return n > eram && d.forma !== 'matriz' ? Array.from({ length: Math.min(20, n - eram) }, (_, i) => chaveDaCasa(d, b, pecas, 0, n - 1 - i)) : [];
}

/** `v.ordenar(porAno)` e `v.mapear((x) => ...)`: quem chama a função é a função pronta, `ordenar`. */
function funcaoPronta(linha: string, funcao: string): string | undefined {
  const nome = funcao.replace(/^.*\./, '');
  if (nome !== 'anônima' && new RegExp(`(?:^|[^\\p{L}\\d_])${nome}\\s*\\(`, 'u').test(linha)) return undefined;
  const alvo = nome === 'anônima' ? '\\([^()]*\\)\\s*(?::[^=]*)?=>' : `${nome}(?![\\p{L}\\d_])`;
  return new RegExp(`([\\p{L}_][\\p{L}\\d_]*)\\((?:[^()]|\\([^()]*\\))*?${alvo}`, 'u').exec(linha)?.[1];
}

/** A última linha de uma função já mudou a memória, mas quem apontava lá dentro ainda está no lugar. */
function aindaDentro(a: Passo, b: Passo): Passo {
  const desenhos = b.desenhos.map((d) => {
    const antes = a.desenhos.find((x) => x.id === d.id && x.forma === d.forma);
    return antes ? { ...d, nomes: antes.nomes, apontados: antes.apontados, trecho: antes.trecho, trechoColunas: antes.trechoColunas } : d;
  });
  return { ...b, quadros: a.quadros, desenhos, letras: a.letras, reta: a.reta, molde: a };
}

/** Uma chamada acabou e quem esperava recebe o valor: a memória é a de agora, e os índices e o trecho são os de quem voltou a rodar. */
function deVoltaA(a: Passo, fundo: number, quem: Passo | undefined): Passo {
  const p: Passo = { ...a, quadros: a.quadros.slice(0, fundo) };
  if (!quem) return p;
  // o campo ou a variável de fora que a chamada mudou já aponta para o lugar novo
  const isto = variavel(p, 'isto');
  const campos = ehRef(isto) ? a.montao[String(isto.ref)]?.campos : undefined;
  const agora = <T extends { nome: string; valor: number }>(xs: T[] | undefined): T[] | undefined =>
    xs?.map((x) => {
      const v = variavel(p, x.nome) ?? campos?.[x.nome.replace(/^isto\./, '')];
      return v?.tipo === 'inteiro' && Number(v.texto) !== x.valor ? { ...x, valor: Number(v.texto) } : x;
    });
  const desenhos = a.desenhos.map((d) => {
    const dele = quem.desenhos.find((x) => x.id === d.id && x.forma === d.forma);
    if (!dele) return d.espera ? d : { ...d, espera: true, apontados: [], trecho: undefined, trechoColunas: undefined };
    return { ...d, nomes: dele.nomes, espera: dele.espera, apontados: agora(dele.apontados), trecho: dele.trecho, trechoColunas: dele.trechoColunas, marcas: d.marcas && { ...d.marcas, passadas: dele.marcas?.passadas ?? [] } };
  });
  return { ...p, desenhos, letras: quem.letras?.map((x) => ({ ...x, apontados: agora(x.apontados)! })), reta: quem.reta, molde: quem };
}

/** O que a resposta quer dizer, quando os passos seguintes mostram. */
function depoisDaComparacao(ps: Passo[], k: number, sim: boolean, conta: { esq: Operando; dir: Operando }, de: (arquivo?: string) => string[]): string {
  // a linha seguinte já anda para um dos lados
  const [antes, depois] = [ps[k + 1], ps[k + 2]];
  // (sem `\1` na expressão: o WebKit 2.50 deixa de achar o nome repetido depois de algumas vezes)
  const pelo = depois && antes.quadros.length === depois.quadros.length ? /^\s*([\p{L}\d_]+)\s*=\s*([\p{L}\d_]+)[!?]?\.([\p{L}\d_]+)\s*;/u.exec((de(antes.arquivo)[antes.linha - 1] || '').slice(antes.coluna - 1)) : null;
  if (pelo && pelo[1] === pelo[2] && filhosDe(antes, variavel(antes, pelo[1])?.ref ?? -1).length === 2) return ` Então vai pela ${pelo[3]}.`;
  if (!sim) return '';
  const [a, b, c] = [ps[k], ps[k + 1], ps[k + 2]];
  const { esq, dir } = conta;
  const t = trocaEm(ps, k + 1) || (depois && permutaEm(antes, depois));
  if (t) {
    // os dois comparados são os que trocam, ou só um deles, ou nenhum
    const casas = [esq, dir].map((o) => (o.de && 'casa' in o.de && o.de.casa[0] === t.id ? o.de.casa[2] : -1));
    if (casas.includes(t.p) && casas.includes(t.q)) return ' Então eles trocam de lugar.';
    return ` Então a posição ${Math.min(t.p, t.q)} troca com a ${Math.max(t.p, t.q)}.`;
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
  if (n > 2 && a.quadros[n - 2].funcao === nome && b.quadros.length === n && c && c.quadros.length < n) return ' Aqui não precisa chamar de novo.';
  return '';
}
