// O que uma linha mudou numa estrutura feita de objetos ou de coleções, em
// palavras: `a.prox agora aponta para o 7`, `amigos de Lia ganhou Rui`. Sai da
// memória de antes e de depois, nunca do desenho: trocar uma seta por uma
// linha ou pôr um nó em outro lugar não é uma mudança do programa.
import { ehRef, mesmoValor, resumo, type Montao, type Valor } from './usosDaGrade';

interface PassoLido {
  montao: Montao;
  quadros: { variaveis: { nome: string; valor: Valor }[] }[];
  globais: { nome: string; valor: Valor }[];
  /** O nó que faz papel de nulo no programa, com o nome que ele tem lá. */
  ninguem?: Record<string, string>;
}
export interface Mudanca {
  frase: string;
  /** O objeto que mudou. */
  no: number;
  /** Quando foi um valor só, o lugar e o que ele era e é: `num de blog`, 0 e 1. */
  onde?: string;
  /** O lugar, também quando mudou mais do que um valor simples. */
  lugar?: string;
  era?: Valor;
  eh?: Valor;
}

const semAspas = (t: string) => t.replace(/^"([^"\s](?:[^"]*[^"\s])?)"(: .+)?$/, '$1').replace(/^`([^`])`$/, '$1');
/** Um texto vazio ou com espaço na ponta fica entre aspas, para dar para ver onde ele acaba. */
const aVista = (t: string) => (!t || /^\s|\s$/.test(t) ? `"${t}"` : semAspas(t).replace(/^"([^"]*…)$/, '$1'));
/** `a.viz` e `viz de 2`: o segundo pede o nome do que ele é. */
const noCampo = (onde: string) => (/^\S+ de /.test(onde) ? `o campo ${onde}` : '');
const em = (onde: string) => (noCampo(onde) ? `n${noCampo(onde)}` : `em ${onde}`);
const dele = (onde: string) => (noCampo(onde) ? `d${noCampo(onde)}` : `de ${onde}`);
const simples = (v: Valor) => !ehRef(v) && v.tipo !== 'nulo';
/** Os campos que costumam dizer quem o objeto é, antes dos outros. */
const DE_NOME = /^(nome|rotulo|titulo|valor|dado|info|chave|item|letra|id|cidade|numero)$/i;

/** O que um nó sem texto nem número próprio guarda: `[20, 50]`, a primeira lista dele, se ela só tem valores soltos. */
export function valoresDoNo(id: number, m: Montao): string | undefined {
  const campos = Object.values((m[String(id)]?.campos ?? {}) as Record<string, Valor>);
  if (campos.some((v) => simples(v) && v.tipo !== 'lógico')) return undefined;
  const dela = campos.find((v) => ehRef(v) && m[String(v.ref)]?.itens);
  return dela && ehRef(dela) && m[String(dela.ref)]!.itens!.every((x: Valor) => !ehRef(x)) ? resumo(dela, m) : undefined;
}
/** Como um objeto se chama na frase: o que o desenho escreve nele, ou o texto ou número que ele guarda. */
export function quemE(id: number, m: Montao, noDesenho: Map<number, string>): string {
  const escrito = noDesenho.get(id);
  // o par `5: "corte"` que o desenho escreve no nó: quem diz qual ele é é o texto
  if (escrito) return aVista(/^[^"]+: ("[^"]+")$/.exec(escrito)?.[1] ?? escrito);
  const o = m[String(id)];
  if (!o?.campos) return o ? resumo({ ref: id } as Valor, m) : '';
  const cs = Object.entries(o.campos as Record<string, Valor>).filter(([, v]) => simples(v) && v.tipo !== 'lógico');
  const c = cs.find(([n]) => DE_NOME.test(n)) ?? cs.find(([, v]) => v.tipo === 'texto') ?? cs[0];
  // um objeto que liga dois outros se chama pelo que alcança: `Ligacao para trem, peso 4`
  // (um nó que liga outros nós não: ele é um deles, e se chama pelo valor que guarda)
  const alcanca = Object.values(o.campos as Record<string, Valor>).find((v) => ehRef(v) && noDesenho.has(v.ref) && m[String(v.ref)]?.classe !== o.classe);
  if (alcanca && ehRef(alcanca)) return [`${o.classe} para ${aVista(noDesenho.get(alcanca.ref)!)}`, ...cs.slice(0, 1).map(([n, v]) => `${n} ${semAspas(v.texto ?? '')}`)].join(', ');
  // sem texto, o outro número que ele guarda diz qual é: `Corda com peso 8`
  if (c && c[1].texto === '""') {
    const outro = cs.find(([, v]) => /^(inteiro|real)$/.test(v.tipo ?? '') && Number(v.texto) !== 0);
    return outro ? `${o.classe} com ${outro[0]} ${outro[1].texto}` : `${o.classe} sem ${c[0]}`;
  }
  const guarda = c ? undefined : valoresDoNo(id, m);
  if (guarda) return `${o.classe} ${guarda === '[]' ? 'vazio' : guarda}`;
  return c ? semAspas(c[1].texto ?? '') : (o.classe ?? 'objeto');
}

/** As mudanças dos objetos e das coleções da estrutura, na ordem dos campos. `quais` são os números dela no montão. */
export function mudancasDaMemoria(quais: Iterable<number>, raiz: { id: number; nome: string }, b: PassoLido, a: PassoLido, trecho: string, noDesenho: Map<number, string>, falamPorSi: Set<number> = new Set()): Mudanca[] {
  const saida: Mudanca[] = [];
  const topo = [...(a.quadros.at(-1)?.variaveis ?? []), ...a.globais];
  const alvo = /^(?:var\s+)?([\p{L}_][\p{L}\d_]*)[!?]?\./u.exec(trecho)?.[1];
  const escrito = alvo && alvo !== 'isto' ? topo.find((v) => v.nome === alvo)?.valor : undefined;
  const visto = new Set<number>();

  const valor = (v: Valor, m: Montao): string => {
    if (v.tipo === 'nulo') return 'nulo';
    if (!ehRef(v)) return v.tipo === 'texto' ? (v.texto ?? '') : semAspas(v.texto ?? '');
    if (b.ninguem?.[v.ref]) return b.ninguem[v.ref];
    const o = m[String(v.ref)];
    if (o?.campos) return quemE(v.ref, m, noDesenho);
    return resumo(v, m);
  };
  const numero = (t: string) => /^-?[\d.,]+$/.test(t);
  const para = (v: Valor, m: Montao) => {
    const t = valor(v, m);
    const o = ehRef(v) ? m[String(v.ref)] : undefined;
    // um objeto de nome próprio vem com a classe, como nas outras frases: `Pedido "corte"`
    if (o?.classe && Object.values(o.campos as Record<string, Valor>).some((x) => x.tipo === 'texto' && x.texto === `"${t}"`)) return `${o.classe.split('.').pop()} "${t}"`;
    return t === (m[String((v as any).ref)]?.classe ?? '\0') ? `outro ${t}` : numero(t) ? `o ${t}` : t;
  };

  /** `onde` é como a frase chama o lugar: `a.prox`, `prox de 5`, `viz[2]`. */
  const comparar = (onde: string, x: Valor | undefined, y: Valor | undefined, no: number, fundo: number): void => {
    if (!x || !y || (mesmoValor(x, y) && !ehRef(y))) return;
    const [ox, oy] = [ehRef(x) ? a.montao[String(x.ref)] : undefined, ehRef(y) ? b.montao[String(y.ref)] : undefined];
    // a opção de uma enumeração é um valor: `cor era Cinza e agora é Preto`
    const opcao = (o: any): string | undefined => (o?.classe?.includes('.') && o.campos && !Object.keys(o.campos).length ? o.classe.split('.').pop() : undefined);
    if (opcao(oy)) {
      if (opcao(ox) !== opcao(oy)) saida.push({ lugar: onde, frase: opcao(ox) ? `${onde} era ${opcao(ox)} e agora é ${opcao(oy)}` : `${onde} agora é ${opcao(oy)}`, no });
      return;
    }
    if (ehRef(y) && oy?.campos) {
      if (!ehRef(x) || x.ref !== y.ref) saida.push({ lugar: onde, frase: `${onde} agora aponta para ${ehRef(y) && y.ref === no ? 'ele mesmo' : para(y, b.montao)}`, no });
      return;
    }
    if (y.tipo === 'nulo' && ox?.campos) {
      saida.push({ lugar: onde, frase: `${onde} agora é nulo`, no });
      return;
    }
    if (oy && ox && (oy.itens || oy.entradas) && (ox.itens || ox.entradas)) {
      // `a.viz = [b, d]`: o campo recebeu outra coleção, e ninguém adicionou um item na antiga
      const inteira = fundo === 0 && ehRef(x) && ehRef(y) && x.ref !== y.ref && (ox.itens ?? ox.entradas).length !== (oy.itens ?? oy.entradas).length ? resumo(y, b.montao) : '';
      if (inteira && inteira.length <= 44 && !inteira.includes('…')) saida.push({ lugar: onde, frase: `${onde} agora é ${inteira === '[]' ? 'um vetor vazio' : inteira === '{}' ? 'um dicionário vazio' : inteira}`, no });
      else colecao(onde, ox, oy, no, fundo);
      return;
    }
    const [tx, ty] = [valor(x, a.montao), valor(y, b.montao)];
    if (tx === ty) return;
    saida.push({ lugar: onde, frase: x.tipo === 'nulo' || y.tipo === 'nulo' || y.tipo === 'lógico' ? `${onde} agora é ${ty}` : `${onde} era ${tx} e agora é ${ty}`, no, ...(ehRef(x) || ehRef(y) ? {} : { onde, era: x, eh: y }) });
  };

  const colecao = (onde: string, ox: any, oy: any, no: number, fundo: number): void => {
    if (fundo > 3 || ox === oy) return;
    if (oy.entradas && ox.entradas) {
      const chave = (e: [Valor, Valor], m: Montao) => (ehRef(e[0]) && m[String(e[0].ref)]?.campos ? `#${e[0].ref}` : resumo(e[0], m));
      const velhas = new Map<string, Valor>(ox.entradas.map((e: [Valor, Valor]) => [chave(e, a.montao), e[1]]));
      const novas = new Set<string>();
      for (const e of oy.entradas as [Valor, Valor][]) {
        const k = chave(e, b.montao);
        novas.add(k);
        const dita = ehRef(e[0]) ? valor(e[0], b.montao) : resumo(e[0], b.montao);
        const era = velhas.get(k);
        if (era) comparar(`${onde}[${dita}]`, era, e[1], no, fundo + 1);
        else saida.push({ lugar: onde, frase: `Adiciona a chave ${dita} ${em(onde)}`, no });
      }
      for (const [k, v] of velhas) if (!novas.has(k)) saida.push({ lugar: onde, frase: `Remove a chave ${k[0] === '#' ? valor(v, a.montao) : k} ${dele(onde)}`, no });
      return;
    }
    const [xs, ys]: [Valor[], Valor[]] = [ox.itens ?? [], oy.itens ?? []];
    const igual = (x: Valor, y: Valor) => mesmoValor(x, y) || (ehRef(x) && ehRef(y) && !a.montao[String(x.ref)]?.campos && resumo(x, a.montao) === resumo(y, b.montao));
    if (ys.length === xs.length) {
      const difere = ys.flatMap((y, i) => (igual(xs[i], y) && !(ehRef(y) && b.montao[String(y.ref)]?.itens) ? [] : [i]));
      if (difere.length === 2 && !igual(xs[difere[0]], ys[difere[0]]) && igual(xs[difere[0]], ys[difere[1]]) && igual(xs[difere[1]], ys[difere[0]])) saida.push({ lugar: onde, frase: `${em(onde).replace(/^./, (x) => x.toUpperCase())}, ${valor(ys[difere[0]], b.montao)} e ${valor(ys[difere[1]], b.montao)} trocam de lugar`, no });
      else if (oy.tipo !== 'conjunto') for (const i of difere.slice(0, 40)) comparar(`${onde}[${i}]`, xs[i], ys[i], no, fundo + 1);
      return;
    }
    const cresceu = ys.length > xs.length;
    const [mais, menos] = cresceu ? [ys, xs] : [xs, ys];
    const m = cresceu ? b.montao : a.montao;
    // quem sobra, casando os iguais na ordem
    const sobram: Valor[] = [];
    let j = 0;
    for (const x of mais) {
      if (j < menos.length && (cresceu ? igual(menos[j], x) : igual(x, menos[j]))) j++;
      else sobram.push(x);
    }
    const quem = sobram.length === mais.length - menos.length && sobram.length <= 3 ? sobram.map((x) => valor(x, m)) : null;
    const dito = quem ? (quem.length > 1 ? `${quem.slice(0, -1).join(', ')} e ${quem.at(-1)}` : quem[0]) : `${Math.abs(ys.length - xs.length)} ${Math.abs(ys.length - xs.length) === 1 ? 'item' : 'itens'}`;
    saida.push({ lugar: onde, frase: `${cresceu ? 'Adiciona' : 'Remove'} ${dito} ${cresceu ? em(onde) : dele(onde)}`, no });
  };

  for (const id of quais) {
    if (visto.has(id)) continue;
    visto.add(id);
    const [x, y] = [a.montao[String(id)], b.montao[String(id)]];
    if (!x || !y || x === y) continue;
    if (!y.campos) {
      // a lista de dentro de um objeto já fala pelo campo dele
      if (id !== raiz.id) continue;
      colecao(raiz.nome, x, y, id, 0);
      continue;
    }
    const pelaLinha = escrito && ehRef(escrito) && escrito.ref === id;
    const dono = id === raiz.id && !noDesenho.has(id);
    const dela = dono ? '' : quemE(id, b.montao, noDesenho);
    for (const [campo, v] of Object.entries(y.campos as Record<string, Valor>)) {
      const era = (x.campos as Record<string, Valor>)[campo];
      // a coleção com desenho próprio diz ela mesma o que mudou
      if (era && ehRef(v) && ehRef(era) && v.ref === era.ref && falamPorSi.has(v.ref)) continue;
      // `9: 7` é o número da máquina e o recado que acabou de chegar: quem ela é não inclui o que mudou
      const par = /^(.+): (-?[\d.]+)$/.exec(dela);
      const dela1 = par && !ehRef(v) && v.texto === par[2] && era?.texto !== v.texto ? par[1] : dela;
      const onde = pelaLinha ? `${alvo}.${campo}` : dela1 && dela1 !== y.classe ? `${campo} de ${dela1}` : campo;
      comparar(onde, era, v, id, 0);
    }
  }
  return saida;
}
