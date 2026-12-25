// Como a cena chama um valor quando só cabe uma palavra ou duas. O mesmo
// objeto tem o mesmo nome numa casa, numa ficha, num cartão e numa frase.
import { ehRef, variaveisDe, type Passo, type Valor } from './rastro';

/** `Forma.Circulo` vira `Circulo`. */
export const semDono = (classe = 'objeto') => classe.split('.').pop() || classe;
type Olhar = Pick<Passo, 'montao'> & Partial<Pick<Passo, 'desenhos'>>;

/** Uma opção de enumeração sem dados é um valor, e não um objeto. */
export const ehOpcao = (p: Olhar, id: number) => {
  const o = p.montao[String(id)];
  return !!o?.classe?.includes('.') && !!o.campos && !Object.keys(o.campos).length;
};

/** Por que nome a função de um quadro foi chamada: a que foi guardada numa variável atende pelo nome da variável. */
export function nomeDaChamada(p: Passo, i: number): string {
  const q = p.quadros[i];
  if (q.funcao !== 'anônima') return q.funcao;
  const id = p.valores?.[i];
  if (id === null || id === undefined) return 'função';
  const fora = { ...p, quadros: p.quadros.slice(0, i) };
  const vs = variaveisDe(fora);
  const eEla = (v: Valor) => ehRef(v) && v.ref === id;
  const direto = vs.find((v) => eEla(v.valor))?.nome;
  if (direto) return direto;
  for (const v of vs) {
    const c = ehRef(v.valor) ? p.montao[String(v.valor.ref)] : undefined;
    const campo = Object.entries(c?.campos ?? {}).find(([, x]) => eEla(x))?.[0];
    if (campo) return `${v.nome}.${campo}`;
    const k = c?.itens?.findIndex(eEla) ?? -1;
    if (k >= 0) return `${v.nome}[${k}]`;
    const par = c?.entradas?.find(([, x]) => eEla(x));
    if (par) return `${v.nome}[${par[0].texto ?? ''}]`;
  }
  return 'função';
}

/** Um número com muitas casas mostra as quatro primeiras e avisa que tem mais. */
export function numeroCurto(t: string): string {
  const [, inteira, casas] = /^(-?\d+)\.(\d+)$/.exec(t) ?? [];
  if (!casas || casas.length <= 5) return t;
  const n = Number(t);
  if (n && Math.abs(n) < 0.001) return `${n.toExponential(2)}`;
  return `${inteira}.${casas.slice(0, 4)}…`;
}

/** O que o desenho do núcleo escreve em cada objeto: a letra de um nó de trie, que ele mesmo não guarda. */
const escritos = new WeakMap<object, Map<string, string>>();
function escritoNoNo(id: number, p: Olhar): string | undefined {
  let m = escritos.get(p);
  if (!m) escritos.set(p, (m = new Map((p.desenhos ?? []).flatMap((d) => d.cena?.pecas ?? []).flatMap((q) => (/^o\d+$/.test(q.chave ?? '') && q.texto ? [[q.chave!, q.texto] as [string, string]] : [])))));
  return m.get(`o${id}`);
}

/** Um objeto que liga dois da mesma classe, que não é a dele (`Aresta` com `origem` e `destino`): quem são os dois. */
export function asPontas(p: Olhar, id: number): [number, number] | null {
  const o = p.montao[String(id)];
  const refs = Object.values(o?.campos ?? {}).filter(ehRef).filter((v) => p.montao[String(v.ref)]?.campos && !ehOpcao(p, v.ref));
  if (refs.length !== 2) return null;
  const [a, b] = refs.map((v) => p.montao[String(v.ref)].classe);
  return a && a === b && a !== o!.classe ? [refs[0].ref, refs[1].ref] : null;
}

const COMPRIDOS = 12;
/** Mais letras do que isso os valores de um objeto não dizem quem ele é. */
const CURTO = 16;
/**
 * O que identifica um objeto: o texto que ele guarda; sem texto, o do objeto
 * que ele leva; senão, os valores simples (`3, 4`, `1 Paus`). Sem nada disso, o que o
 * desenho escreve nele, ou a classe.
 */
export function nomeDeObjeto(p: Olhar, id: number): string {
  const o = p.montao[String(id)];
  if (!o?.campos) return '';
  const classe = semDono(o.classe);
  // a função que produz e está parada: ela é a chamada, e não o que guarda
  if (/\(\)$/.test(classe)) return classe;
  const campos = Object.values(o.campos);
  const liga = asPontas(p, id);
  if (liga) {
    const numeros = campos.filter((v) => !ehRef(v) && (v.tipo === 'inteiro' || v.tipo === 'real'));
    const [a, b] = liga.map((x) => nomeDeObjeto(p, x).replace(/^"(.*)"$/, '$1'));
    // dois nomes compridos não cabem numa casa: cada um vira as primeiras letras, `Bibl. - Secr.: 3`
    const curto = (t: string) => (a.length + b.length > COMPRIDOS && t.length > 6 ? `${t.slice(0, 4)}.` : t);
    return `${curto(a)} - ${curto(b)}${numeros.length === 1 ? `: ${numeroCurto(numeros[0].texto ?? '')}` : ''}`;
  }
  const textoDe = (cs: Valor[]) => cs.find((v) => v.tipo === 'texto' && v.texto !== '""')?.texto;
  const seu = textoDe(campos);
  if (seu) return seu;
  for (const v of campos) {
    const dentro = ehRef(v) ? p.montao[String(v.ref)] : undefined;
    const t = dentro?.campos && dentro.classe !== o.classe ? textoDe(Object.values(dentro.campos)) : undefined;
    if (t) return t;
  }
  const simples = campos.filter((v) => !ehRef(v) && ['inteiro', 'real', 'caractere'].includes(v.tipo ?? '')).map((v) => numeroCurto(v.texto ?? '').replace(/^`([^`])`$/u, '$1'));
  const opcoes = campos.flatMap((v) => (ehRef(v) && ehOpcao(p, v.ref) ? [semDono(p.montao[String(v.ref)].classe!)] : []));
  // um nó com dois números, `2: 3`: a frase diz o mesmo que está escrito nele
  const noNo = simples.length > 1 ? escritoNoNo(id, p) : undefined;
  if (noNo && /^-?[\d.]+: -?[\d.]+$/.test(noNo)) return noNo;
  const junto = [simples.join(', '), ...opcoes].filter(Boolean).join(' ');
  if (junto && junto.length <= CURTO) return junto;
  return [simples[0], opcoes[0]].filter(Boolean).join(' ') || (escritoNoNo(id, p) ?? classe);
}

/** O mesmo nome dentro de uma frase: dois números juntos vêm entre parênteses, para não parecerem dois valores soltos. */
export const nomeNaFrase = (p: Olhar, id: number) => nomeDeObjeto(p, id).replace(/^-?[\d.…]+(, -?[\d.…]+)+/, '($&)');

/** Um valor por extenso, com os objetos pelo nome: `[Ana, Beto]`, `(3, 4)`. */
export function emTexto(v: Valor | undefined, p: Olhar, nivel = 0): string {
  if (!v) return 'nulo';
  if (!ehRef(v)) return v.tipo === 'real' ? numeroCurto(v.texto ?? '') : (v.texto ?? 'nulo');
  const o = p.montao[String(v.ref)] as (Passo['montao'][string] & { curto?: string }) | undefined;
  if (!o) return `#${v.ref}`;
  if (o.campos) return ehOpcao(p, v.ref) ? semDono(o.classe!) : nomeDeObjeto(p, v.ref);
  if (o.curto) return o.curto;
  if (nivel > 1) return '…';
  const itens = (xs: Valor[]) => xs.slice(0, 6).map((x) => emTexto(x, p, nivel + 1)).join(', ') + (xs.length > 6 ? ', …' : '');
  if (o.tipo === 'vetor') return `[${itens(o.itens ?? [])}]`;
  if (o.tipo === 'tupla') return `(${itens(o.itens ?? [])})`;
  if (o.tipo === 'conjunto') return `{${itens(o.itens ?? [])}}`;
  if (o.entradas) return `{${o.entradas.slice(0, 4).map(([k, x]) => `${emTexto(k, p, nivel + 1)}: ${emTexto(x, p, nivel + 1)}`).join(', ')}${o.entradas.length > 4 ? ', …' : ''}}`;
  return o.nome ? `função ${o.nome}` : (o.classe ? semDono(o.classe) : `#${v.ref}`);
}

/** O valor numa casa: verdadeiro e falso são V e F, e a letra vem sem as crases. */
export function emCasa(v: Valor, p: Olhar): string {
  if (v.tipo === 'lógico') return v.texto === 'verdadeiro' ? 'V' : 'F';
  if (v.tipo === 'caractere') return (v.texto ?? '').replace(/^`([^])`$/u, '$1').replace(' ', '␣');
  // numa casa a função cabe quando é curta; o corpo inteiro fica na caixa da variável
  const curto = ehRef(v) ? (p.montao[String(v.ref)] as { curto?: string } | undefined)?.curto : undefined;
  if (curto && curto.length > 34) return `${curto.slice(0, 33)}…`;
  const o = v.ref === undefined || v.ref === null ? undefined : p.montao[String(v.ref)];
  // três valores ou mais: a casa já os separa do resto, e sem os parênteses e as aspas a letra fica maior
  if (o?.tipo === 'tupla' && o.itens!.length > 2 && o.itens!.every((x) => !ehRef(x))) {
    const inteiro = emTexto(v, p);
    return inteiro.length > 8 ? o.itens!.map((x) => emCasa(x, p).replace(/^"(.+)"$/, '$1')).join(', ') : inteiro;
  }
  // numa tupla, `verdadeiro` por extenso empurra os outros valores para fora da casa
  if (o?.tipo === 'tupla' && o.itens?.some((x) => x.tipo === 'lógico')) return `(${o.itens.map((x) => emCasa(x, p)).join(', ')})`;
  return emTexto(v, p);
}
