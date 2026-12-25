// O passo em palavras, para as estruturas desenhadas com peças. Nas feitas de
// nós (lista, árvore): o que entrou e saiu, que ligação mudou, com quem a
// linha comparou e para onde a variável andou ("atual desceu para a esquerda,
// até 3"). Nas de vetor (pilha, fila, heap): o que entrou, saiu ou trocou de
// lugar, e em que posição. Sai das peças do desenho, das marcas de uso que o
// núcleo põe nelas e da memória deste passo e do anterior.
import { fraseDeRede } from './frasesDeRede';
import { DE_CARTOES, fraseDaFila, fraseDosCartoes } from './frasesDosCartoes';
import { mudancasDaCena } from './mudancasDaCena';
import { ehRef, mesmoValor, resumo, type Montao, type Valor } from './usosDaGrade';

interface Peca {
  tipo: string;
  chave?: string;
  texto?: string;
  uso?: string;
  papel?: string;
  x?: number;
  y?: number;
  cx?: number;
  cy?: number;
  largura?: number;
}

/** As formas em que cada peça é um objeto do programa. */
export const DE_NOS = new Set(['lista', 'lista_dupla', 'árvore', 'grafo', 'nós ligados', 'tabela_hash', 'união_busca', 'floresta']);
const DE_VETOR = new Set(['pilha', 'fila', 'deque', 'fila_circular', 'heap']);

const eNo = (p: Peca) => (p.tipo === 'circulo' || (p.tipo === 'caixa' && p.papel !== 'ponteiro' && p.papel !== 'etiqueta')) && !!p.chave;
const centro = (p?: Peca) => Number(p?.cx ?? Number(p?.x ?? 0) + Number(p?.largura ?? 0) / 2);
const juntar = (xs: string[]) => (xs.length > 1 ? `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}` : xs[0] || '');
/** Está no lugar de um nó de texto vazio, como a raiz de uma trie. */
const RAIZ = '\u0001';
/** Uma tupla ou um vetor guardado dentro de outro ganha um número novo a cada reexecução: vale o que ele tem. */
const igualEm = (a: Valor, ma: Montao, b: Valor, mb: Montao) => (ehRef(a) && ehRef(b) && !ma[String(a.ref)]?.classe ? resumo(a, ma) === resumo(b, mb) : mesmoValor(a, b));
const semAspas = (t: string) => t.replace(/^"([^"]+)"$/, '$1');

/** Duas frases no máximo. A que começa com um valor ou um nome do programa fica como ele está escrito. */
const fechar = (frases: string[]) =>
  frases.length ? `${frases.slice(0, 2).join('. ')}.`.replaceAll(`de ${RAIZ}`, 'da raiz').replaceAll(`em ${RAIZ}`, 'na raiz').replaceAll(`para ${RAIZ}`, 'para a raiz').replaceAll(RAIZ, 'a raiz') : '';

interface No {
  texto: string;
  uso?: string;
  x: number;
  /** Das chaves de uma página, as que a linha leu. */
  lidas?: string[];
}

function ler(d: any) {
  const pecas: Peca[] = d?.cena?.pecas || [];
  const nos = new Map<string, No>();
  const lidas = new Map<string, string[]>();
  for (const p of pecas) {
    if (!eNo(p)) continue;
    // a página da árvore B tem uma casa por chave: `o12:v5#0`
    const pagina = /^(o\d+):/.exec(p.chave!)?.[1];
    const velho = pagina && nos.get(pagina);
    if (pagina && p.uso === 'lida') lidas.set(pagina, [...(lidas.get(pagina) || []), semAspas(p.texto || '')]);
    if (velho) {
      velho.texto += `, ${p.texto}`;
      velho.uso = [velho.uso, p.uso].includes('escrita') ? 'escrita' : [velho.uso, p.uso].includes('lida') ? 'lida' : velho.uso || p.uso;
    } else nos.set(pagina || p.chave!, { texto: semAspas(p.texto || (p.papel === 'livre' ? '[]' : '')), uso: p.uso, x: centro(p) });
  }
  for (const [k, xs] of lidas) nos.get(k)!.lidas = xs;
  // as ligações têm a chave `de>para`; a do anterior da lista dupla, `para<de`
  const ligas = new Map<string, Peca>();
  const voltas = new Map<string, Peca>();
  for (const p of pecas) {
    if (p.tipo !== 'linha') continue;
    if (p.chave?.includes('>')) ligas.set(p.chave, p);
    else if (p.chave?.includes('<')) voltas.set(p.chave, p);
  }
  return { nos, ligas, voltas, nomes: new Map<string, string>((d?.apontam || []).filter(([n, k]: [string, string]) => n !== 'isto' && !k.includes(':'))), indices: new Map<string, string>((d?.apontam || []).filter(([, k]: [string, string]) => k.includes(':'))), isto: (d?.apontam || []).find(([n]: [string]) => n === 'isto')?.[1] as string | undefined, ordem: (d?.ordem || []) as string[], pecas };
}

/** As variáveis da função que está rodando. */
const variaveis = (p: any): Map<string, Valor> => new Map((p?.quadros?.at(-1)?.variaveis || p?.globais || []).concat(p?.quadros?.length === 1 ? p?.globais || [] : []).map((v: any) => [v.nome, v.valor]));

/**
 * A frase do passo para o desenho `d`. `p` e `ant` são o passo inteiro e o
 * anterior: a memória deles diz que campo mudou de valor.
 */
export function fraseDaCena(d: any, antes: any | null, comparou: boolean, criada: boolean, p: any = null, ant: any = null): string {
  const daRede = fraseDeRede(d, antes, criada);
  if (daRede !== null) return daRede;
  if (DE_CARTOES.has(d.forma)) return fraseDosCartoes(d, antes, comparou, criada);
  if (d.forma === 'vetor') return fraseDaFila(d, antes, criada);
  if (DE_NOS.has(d.forma)) return fraseDosNos(d, antes, comparou, criada, p, ant);
  if (criada) return 'Criada neste passo.';
  if (DE_VETOR.has(d.forma) && antes) return fraseDoVetor(d, comparou, p, ant) ?? mudancasDaCena(d.cena, antes?.cena).resumo;
  return mudancasDaCena(d.cena, antes?.cena).resumo;
}

// ----- listas, árvores e nós ligados ----------------------------------------------------

function fraseDosNos(d: any, antes: any | null, comparou: boolean, criada: boolean, p: any, ant: any): string {
  const agora = ler(d);
  const lista = d.forma === 'lista' || d.forma === 'lista_dupla';
  const arvore = d.forma === 'árvore';
  if (criada) {
    if (agora.nos.size === 1 && agora.isto) return 'Criou um nó, ainda sem valor.';
    return agora.nos.size ? 'Criada neste passo.' : 'Criada neste passo, ainda vazia.';
  }
  const velho = antes ? ler(antes) : null;
  const texto = (k: string) => {
    const t = agora.nos.get(k)?.texto ?? velho?.nos.get(k)?.texto;
    return t || (arvore && (agora.ordem[0] === k || velho?.ordem[0] === k) ? RAIZ : 'nó sem valor');
  };
  // numa árvore com qualquer número de filhos, esquerda e direita não dizem nada
  const direto = (a: string, b: string) => Object.values(p?.montao?.[a.slice(1)]?.campos || {}).some((v: any) => ehRef(v) && `o${v.ref}` === b);
  // a pilha e a fila feitas de nós têm o nome que o aluno espera ler
  const daDona = Object.keys(p?.montao?.[String(d.id)]?.campos || {});
  const como = !lista ? 'árvore' : daDona.some((n) => /^(topo|top)$/i.test(n)) ? 'pilha' : daDona.some((n) => /^(frente|front)$/i.test(n)) ? 'fila' : 'lista';
  const frases: string[] = [];
  if (velho) {
    const dentro = new Set(agora.ordem);
    const eram = new Set(velho.ordem);
    // de uma estrutura grande o desenho mostra uma parte: um nó que aparece ou
    // some da vista não entrou nem saiu, a não ser pela ligação que a linha escreveu
    const recorte = [agora, velho].some((l) => l.pecas.some((x) => /^l?mais\d/.test(x.chave || '')));
    const escrita = (k: string) => [...agora.ligas].some(([l, x]) => l.endsWith(`>${k}`) && x.uso === 'escrita');
    const novos = [...agora.nos.keys()].filter((k) => k.startsWith('o') && !velho.nos.has(k) && (!recorte || k === agora.isto));
    const sairam = recorte ? [] : [...velho.nos.keys()].filter((k) => k.startsWith('o') && !agora.nos.has(k));
    const mudou = camposQueMudaram(p, ant, agora, velho);
    const deLado = (a: string, b: string) => {
      if (!agora.nos.has(a) || !agora.nos.has(b)) return '';
      const dif = agora.nos.get(b)!.x - agora.nos.get(a)!.x;
      return Math.abs(dif) < 3 || !direto(a, b) ? `embaixo de ${texto(a)}` : `${dif < 0 ? 'à esquerda' : 'à direita'} de ${texto(a)}`;
    };
    const paiDe = (l: ReturnType<typeof ler>, k: string) => [...l.ligas.keys()].find((x) => x.endsWith(`>${k}`))?.split('>')[0];

    // um nó que acaba de ser criado ou que o construtor preenche
    const soltos = novos.filter((k) => !dentro.has(k) || agora.ordem.length === 1);
    const campos = Object.values(p?.montao?.[String(d.id)]?.campos || {});
    if (novos.length === 1 && !velho.ordem.length && agora.isto !== novos[0] && campos.some((v: any) => ehRef(v) && `o${v.ref}` === novos[0])) {
      frases.push(arvore ? `Entrou ${texto(novos[0])}, que é a raiz` : `Entrou ${texto(novos[0])}, ${como === 'pilha' ? 'no topo' : `o primeiro da ${como}`}`);
    } else if (novos.length === 1 && soltos.length === 1 && !novasLigas(agora, velho).filter(([, b]) => !recorte || escrita(b)).length) {
      const onde = agora.ordem.length > 1 || !dentro.has(novos[0]) ? `, ainda fora da ${como}` : '';
      if (agora.isto === novos[0]) frases.push(`Criou um nó${onde}`);
      else frases.push(texto(novos[0]) === '[]' ? `Criou um nó vazio${onde}` : `Criou o nó ${texto(novos[0])}${onde}`);
    }
    // a página da árvore B: a chave que entrou, saiu ou subiu
    const paginas = mudou.filter((m) => m.ganhou || m.perdeu);
    for (const m of paginas) {
      const subiu = m.perdeu?.find((c) => paginas.concat(novos.map((no) => ({ no, ganhou: chavesDe(agora, no) }) as Mudou)).some((o) => o.no !== m.no && o.ganhou?.includes(c) && paiDe(agora, m.no) === o.no));
      if (subiu && !frases.length) frases.push(`O nó ficou cheio e foi dividido: ${subiu} subiu`);
    }
    if (paginas.length && !frases.length) {
      const [m] = paginas;
      if (m.ganhou?.length) frases.push(`${juntar(m.ganhou)} ${m.ganhou.length > 1 ? 'entraram' : 'entrou'} no nó ${texto(m.no)}`);
      else if (m.perdeu?.length) frases.push(`${juntar(m.perdeu)} ${m.perdeu.length > 1 ? 'saíram' : 'saiu'} do nó${chavesDe(agora, m.no).length ? ` ${texto(m.no)}` : ''}`);
    }
    const viraram = mudou.filter((m) => m.valor);
    if (viraram.length === 1) {
      const [v] = viraram;
      frases.push(agora.isto === v.no || velho.isto === v.no ? `O nó novo guardou ${v.para}` : `O nó ${v.de} agora guarda ${v.para}`);
    } else if (viraram.length) frases.push(`${viraram.length} nós mudaram de valor`);

    // ligações e quem entrou ou saiu por causa delas
    const ligou = novasLigas(agora, velho).filter(([a, b]) => agora.nos.has(a) && agora.nos.has(b) && b.startsWith('o') && (!recorte || escrita(b)));
    const entraram = agora.ordem.filter((k) => !eram.has(k) && (!recorte || velho.nos.has(k)));
    const foram = velho.ordem.filter((k) => !dentro.has(k) && (!recorte || agora.nos.has(k)));
    if (arvore) {
      if (paginas.length && frases.length) ligou.length = 0;
      const giros = ligou.filter(([a, b]) => paiDe(velho, a) === b);
      if (giros.length) {
        const [a, b] = giros[0];
        frases.push(`Rotação: ${texto(a)} subiu e ${texto(b)} desceu para a ${agora.nos.get(b)!.x < agora.nos.get(a)!.x ? 'esquerda' : 'direita'}`);
      }
      // no meio dela, os dois apontam um para o outro
      const volta = giros.length ? undefined : mudou.find((m) => m.liga && m.alvo && paiDe(velho, m.no) === m.alvo && !ehPai(m.campo));
      if (volta) frases.push(`Rotação pela metade: ${texto(volta.no)} já aponta para ${volta.para}, e ${volta.para} ainda aponta para ${texto(volta.no)}`);
      const novas = ligou.filter(([a, b]) => entraram.includes(b) || (!giros.length && paiDe(velho, b) !== a));
      const quem = novas.filter(([, b]) => entraram.includes(b));
      if (quem.length === 1 && !giros.length) {
        // um galho inteiro que volta (o fim de uma rotação) toma o lugar de outro nó
        const [a, b] = quem[0];
        const era = entraram.length > 1 && mudou.find((m) => m.no === a && m.alvo === b)?.de;
        frases.push(`${texto(b)} ${entraram.length > 1 ? 'ficou' : 'entrou'} ${deLado(a, b)}${era && era !== 'nulo' ? `, no lugar de ${era}` : ''}`);
      }
      else if (quem.length > 1) frases.push(`${quem.length > 3 ? `Entraram ${quem.length} nós` : `Entraram ${juntar(quem.map(([, b]) => texto(b)))}`}`);
      else if (quem.length === 1) frases.unshift(`Entrou ${texto(quem[0][1])}`);
      else if (novas.length && novas.length <= 2 && !giros.length) frases.push(juntar(novas.map(([a, b]) => `${texto(b)} ficou ${deLado(a, b)}`)));
      else if (entraram.length === 1 && !frases.length && !paginas.length) frases.push(agora.ordem.length === 1 ? `${texto(entraram[0])} virou a raiz` : `Entrou ${texto(entraram[0])}`);
    } else if (lista && eram.size > 1 && agora.ordem.length === eram.size && [...velho.ordem].reverse().every((k, i) => agora.ordem[i] === k)) {
      frases.push(`A lista foi invertida e agora começa em ${texto(agora.ordem[0])}`);
      mudou.length = 0;
    } else {
      for (const [a, b] of ligou.slice(0, 1)) {
        const virou = velho.ligas.has(`${b}>${a}`) && !agora.ligas.has(`${b}>${a}`);
        frases.push(virou ? `A ligação foi invertida: agora ${texto(a)} aponta para ${texto(b)}` : `${texto(a)} agora aponta para ${a === b ? 'o próprio nó' : texto(b)}`);
      }
      if (lista) {
        const comeco = [...agora.nomes].find(([n, k]) => k === agora.ordem[0] && velho.nomes.get(n) !== k && velho.ordem[0] === velho.nomes.get(n));
        if (comeco && !ligou.length) frases.push(`${comeco[0]} agora é ${texto(comeco[1])}`);
        if (entraram.length === 1 && agora.ordem.length > 1) {
          const i = agora.ordem.indexOf(entraram[0]);
          const onde = i === 0 ? (como === 'pilha' ? 'no topo' : 'no começo') : i === agora.ordem.length - 1 ? 'no fim' : `entre ${texto(agora.ordem[i - 1])} e ${texto(agora.ordem[i + 1])}`;
          frases.push(`${texto(entraram[0])} entrou ${onde}`);
        } else if (entraram.length > 1 && comeco) frases.push(`A ${como} agora tem ${agora.ordem.length} nós a partir dele`);
        else if (entraram.length > 1) frases.push(entraram.length > 3 ? `Entraram ${entraram.length} nós` : `Entraram ${juntar(entraram.map(texto))}`);
        else if (entraram.length === 1 && !frases.length) frases.push(`${texto(entraram[0])} é o primeiro da ${como}`);
      }
    }
    // uma ligação que passou a nulo, o anterior da lista dupla, o pai
    for (const m of mudou.filter((m) => m.liga)) {
      if (ligou.some(([a, b]) => a === m.no && texto(b) === m.para) || frases.length >= 2) continue;
      if (m.alvo && paiDe(velho, m.no) === m.alvo && !ehPai(m.campo) && arvore) continue;
      frases.push(`${m.campo} de ${texto(m.no)} agora é ${m.para}`);
    }
    if (foram.length && frases.length < 2) {
      const aqui = foram.filter((k) => agora.nos.has(k));
      const mais = foram.length > 3;
      if (aqui.length === foram.length && lista) frases.push(mais ? `${foram.length} nós ficaram fora da ${como}` : `${juntar(foram.map(texto))} ${foram.length > 1 ? 'ficaram' : 'ficou'} fora da ${como}`);
      else if (!aqui.length) frases.push(mais ? `Saíram ${foram.length} nós` : `${foram.length > 1 ? 'Saíram' : 'Saiu'} ${juntar(foram.map(texto))}`);
    } else if (sairam.length && !frases.length) {
      frases.push(sairam.length > 3 ? `Nada mais aponta para ${sairam.length} nós` : `Nada mais aponta para ${juntar(sairam.map(texto))}`);
    }
    // altura, cor e outros campos simples do nó
    const simples = mudou.filter((m) => !m.liga && !m.valor && !m.ganhou && !novos.includes(m.no));
    if (simples.length && frases.length < 2) {
      const [m] = simples;
      const numero = /^-?[\d.,]+$/.test(m.de) && /^-?[\d.,]+$/.test(m.para);
      if (simples.length === 1) frases.push(numero ? `${m.campo} de ${texto(m.no)} foi de ${m.de} para ${m.para}` : `${m.campo} de ${texto(m.no)} agora é ${m.para}`);
      else if (simples.length <= 3 && simples.every((x) => x.campo === m.campo && x.para === m.para)) frases.push(`${m.campo} de ${juntar(simples.map((x) => texto(x.no)))} agora é ${m.para}`);
      else if (simples.length <= 3 && simples.every((m) => m.campo === simples[0].campo)) frases.push(`${simples[0].campo} mudou: ${juntar(simples.map((m) => `${texto(m.no)} ficou com ${m.para}`))}`);
    }
  }
  // o que a linha leu, e a ligação escrita com o mesmo valor
  if (!frases.length) {
    const lidos = [...agora.nos.entries()].flatMap(([k, n]) => (n.lidas ? n.lidas.map((t) => [k, { ...n, texto: t }] as [string, No]) : n.uso === 'lida' && n.texto ? [[k, n] as [string, No]] : []));
    const recursao = (p?.quadros || []).filter((q: any) => q.funcao === p.quadros.at(-1)?.funcao).length > 1;
    const percorre = recursao || [...agora.nos.values(), ...(velho?.nos.values() || [])].some((n) => n.uso === 'passada');
    if (lidos.length === 1) frases.push(`${comparou ? 'Comparou com' : percorre ? 'Visitou' : 'Leu'} ${lidos[0][1].texto}`);
    else if (lidos.length && lidos.length <= 6) frases.push(comparou && lidos.length === 2 ? `Comparou ${juntar(lidos.map(([, n]) => n.texto))}` : `Passou por ${juntar(lidos.map(([, n]) => n.texto))}`);
    else if (lidos.length) frases.push(`Passou por ${lidos.length} nós`);
  }
  // o que a própria estrutura guarda: `cabeca agora é 3`, `frente agora é nulo`
  const [da, db] = [ant?.montao?.[String(d.id)]?.campos || {}, p?.montao?.[String(d.id)]?.campos || {}];
  const dela: string[] = [];
  for (const c of Object.keys(db)) {
    if (!velho || frases.length + dela.length >= 2 || da[c] === undefined || mesmoValor(da[c], db[c]) || frases.some((f) => f.startsWith(`${c} `) || f.startsWith('A lista foi invertida'))) continue;
    const alvo = ehRef(db[c]) ? `o${db[c].ref}` : '';
    if (alvo && frases.some((f) => f.startsWith(`Entrou ${texto(alvo)},`))) continue;
    if (alvo ? agora.nos.has(alvo) : db[c]?.tipo === 'nulo' && ehRef(da[c])) dela.push(`${c} agora é ${alvo ? texto(alvo) : 'nulo'}`);
  }
  frases.unshift(...dela);
  if (velho && frases.length < 2) for (const f of andancas(agora, velho, texto, arvore, direto, p, ant)) if (frases.length < 2 && !frases.some((x) => x.startsWith(f.split(' ')[0] + ' '))) frases.push(f);
  if (!frases.length) {
    // uma ligação que a linha só olhou: `esq de 8 é nulo`
    const olhou = (d.leu || [])
      .map(([id, c]: [number, string]) => ({ no: `o${id}`, c, v: p?.montao?.[String(id)]?.campos?.[c] }))
      .filter((x: any) => agora.nos.has(x.no) && (x.v?.tipo === 'nulo' || (ehRef(x.v) && agora.nos.has(`o${x.v.ref}`))));
    if (olhou.length && olhou.length <= 2) frases.push(juntar(olhou.map((x: any) => `${x.c} de ${texto(x.no)} é ${ehRef(x.v) ? texto(`o${x.v.ref}`) : 'nulo'}`)));
  }
  if (!frases.length && velho) {
    // o índice que percorre as chaves de uma página
    for (const [nome, k] of agora.indices) {
      if (velho.indices.get(nome) !== k && !frases.length) frases.push(`${nome} ${velho.indices.has(nome) ? 'foi para' : 'está em'} ${semAspas(agora.pecas.find((x) => x.chave === k)?.texto || '')}`);
    }
  }
  if (!frases.length && velho) {
    // o que a estrutura guarda ao lado dos nós: `tamanho foi de 2 para 3`
    const eram = new Map<string, string>(antes.campos || []);
    const foi = (d.campos || []).find(([n, v]: [string, string]) => eram.has(n) && eram.get(n) !== v);
    if (foi) frases.push(`${foi[0]} foi de ${eram.get(foi[0])} para ${foi[1]}`);
  }
  if (!frases.length) {
    const igual = [...agora.ligas].find(([k, l]) => l.uso === 'escrita' && velho?.ligas.has(k));
    if (igual) {
      const [a, b] = igual[0].split('>');
      if (agora.nos.has(a) && agora.nos.has(b)) frases.push(`${texto(a)} continuou ligado a ${texto(b)}`);
    }
  }
  return fechar(frases);
}

function novasLigas(agora: ReturnType<typeof ler>, velho: ReturnType<typeof ler>): [string, string][] {
  return [...agora.ligas.keys()].filter((k) => k.startsWith('o') && !velho.ligas.has(k)).map((k) => k.split('>') as [string, string]);
}

/** O campo que sobe para o pai não é um filho. */
const ehPai = (campo: string) => /^(pai|parent|acima)$/i.test(campo);

interface Mudou {
  no: string;
  campo: string;
  de: string;
  para: string;
  /** O campo guarda outro nó. */
  liga: boolean;
  /** A chave do nó que o campo guarda agora. */
  alvo?: string;
  /** É o que aparece dentro do nó. */
  valor: boolean;
  /** As chaves que entraram e saíram de um nó que guarda várias. */
  ganhou?: string[];
  perdeu?: string[];
}

/** As chaves de um nó da árvore B, na ordem. */
const chavesDe = (l: ReturnType<typeof ler>, k: string) => l.pecas.filter((x) => x.chave?.startsWith(`${k}:`)).map((x) => semAspas(x.texto || ''));

/** Os campos dos nós desenhados que têm outro valor neste passo. */
function camposQueMudaram(p: any, ant: any, agora: ReturnType<typeof ler>, velho: ReturnType<typeof ler>): Mudou[] {
  const r: Mudou[] = [];
  const [ma, mb]: [Montao, Montao] = [ant?.montao || {}, p?.montao || {}];
  for (const [k, n] of agora.nos) {
    if (!/^o\d+$/.test(k) || !velho.nos.has(k)) continue;
    const [a, b] = [ma[k.slice(1)]?.campos, mb[k.slice(1)]?.campos];
    if (!a || !b) continue;
    const noDe = (v: Valor) => ehRef(v) && (agora.nos.has(`o${v.ref}`) || velho.nos.has(`o${v.ref}`));
    const mostrar = (v: Valor, m: Montao) => (noDe(v) ? (agora.nos.get(`o${v.ref}`) || velho.nos.get(`o${v.ref}`))!.texto || 'nó sem valor' : semAspas(resumo(v, m)));
    let valores = 0;
    const [ca, cb] = [chavesDe(velho, k), chavesDe(agora, k)];
    if (ca.join() !== cb.join()) r.push({ no: k, campo: '', de: '', para: '', liga: false, valor: false, ganhou: cb.filter((x) => !ca.includes(x)), perdeu: ca.filter((x) => !cb.includes(x)) });
    for (const campo of Object.keys(b)) {
      if (a[campo] === undefined || igualEm(a[campo], ma, b[campo], mb)) continue;
      const liga = noDe(a[campo]) || noDe(b[campo]);
      // uma coleção de filhos ou de chaves já aparece no desenho
      if (!liga && (ehRef(a[campo]) || ehRef(b[campo]))) continue;
      const para = mostrar(b[campo], mb);
      const valor = !liga && !valores && velho.nos.get(k)!.texto !== n.texto && para === n.texto;
      if (valor) valores++;
      r.push({ no: k, campo, de: mostrar(a[campo], ma), para, liga, valor, alvo: noDe(b[campo]) ? `o${b[campo].ref}` : undefined });
    }
  }
  return r;
}

/** Para onde as variáveis foram. */
function andancas(agora: ReturnType<typeof ler>, velho: ReturnType<typeof ler>, texto: (k: string) => string, arvore: boolean, direto: (a: string, b: string) => boolean, p: any, ant: any): string[] {
  const r: string[] = [];
  const [qa, qb] = [ant?.quadros || [], p?.quadros || []];
  const [fa, fb] = [qa.at(-1)?.funcao, qb.at(-1)?.funcao];
  const mesma = qa.length === qb.length && fa === fb;
  const desceu = qb.length > qa.length;
  const recursao = fa === fb && !mesma;
  const agoraVale = variaveis(p);
  // uma chamada de outra função: o nó que ela recebeu
  if (fa !== fb) {
    if (!desceu) return r;
    const recebeu = [...agora.nomes].filter(([n]) => (qb.at(-1)?.variaveis || []).some((v: any) => v.nome === n)).map(([, k]) => texto(k));
    if (recebeu.length) r.push(`${fb} recebeu ${juntar([...new Set(recebeu)])}`);
    return r;
  }
  for (const [nome, k] of agora.nomes) {
    const de = velho.nomes.get(nome);
    if (de === k || !agoraVale.has(nome)) continue;
    if (!de) {
      if (mesma) r.push(`${nome} começou em ${texto(k)}`);
      else if (recursao && !desceu) r.push(`Voltou para ${texto(k)}`);
      continue;
    }
    const desce = agora.ligas.has(`${de}>${k}`) || velho.ligas.has(`${de}>${k}`);
    const sobe = agora.ligas.has(`${k}>${de}`) || velho.ligas.has(`${k}>${de}`);
    if (recursao && !desceu) r.push(`Voltou para ${texto(k)}`);
    else if (arvore && desce && agora.nos.has(de)) {
      const dif = agora.nos.get(k)!.x - agora.nos.get(de)!.x;
      r.push(Math.abs(dif) < 3 || !direto(de, k) ? `${nome} desceu até ${texto(k)}` : `${nome} desceu para a ${dif < 0 ? 'esquerda' : 'direita'}, até ${texto(k)}`);
    } else if (arvore && sobe) r.push(`${nome} subiu para ${texto(k)}`);
    else if (!arvore && (desce || sobe)) r.push(`${nome} andou de ${texto(de)} para ${texto(k)}`);
    else r.push(`${nome} agora é ${texto(k)}`);
  }
  // o que era um nó e agora é nulo
  for (const [nome, k] of velho.nomes) {
    if (agora.nomes.has(nome) || agoraVale.get(nome)?.tipo !== 'nulo') continue;
    if (mesma) r.push(`${nome} agora é nulo${arvore ? '' : ': a lista acabou'}`);
    else if (desceu) r.push(`${nome} é nulo: ${texto(k)} não tem mais nada ${arvore ? 'deste lado' : 'depois dele'}`);
  }
  return r;
}

// ----- pilha, fila e heap num vetor -------------------------------------------------------

/** O vetor da estrutura e os inteiros que ela guarda ao lado dele. */
function partes(id: number, montao: Montao) {
  const campos = montao[String(id)]?.campos || {};
  const vetor = Object.values(campos).find((v: any) => ehRef(v) && Array.isArray(montao[String(v.ref)]?.itens) && montao[String(v.ref)].tipo === 'vetor') as any;
  const inteiros = Object.entries(campos).filter(([, v]: [string, any]) => v?.tipo === 'inteiro') as [string, any][];
  return { itens: (vetor ? montao[String(vetor.ref)].itens : []) as Valor[], tem: !!vetor, inteiros: new Map(inteiros.map(([n, v]) => [n, Number(v.texto)])) };
}

function fraseDoVetor(d: any, comparou: boolean, p: any, ant: any): string | null {
  if (!p?.montao || !ant?.montao) return null;
  const [a, b] = [partes(d.id, ant.montao), partes(d.id, p.montao)];
  if (!a.tem || !b.tem) return null;
  const era = (i: number) => resumo(a.itens[i], ant.montao);
  const eh = (i: number) => resumo(b.itens[i], p.montao);
  // o valor que estava em `i` é o que está em `j` agora
  const igual = (i: number, j: number) => igualEm(a.itens[i], ant.montao, b.itens[j], p.montao);
  const [na, nb] = [a.itens.length, b.itens.length];
  const frases: string[] = [];
  const heap = d.forma === 'heap';
  const pai = (i: number) => (i - 1) >> 1;

  // os que têm outro valor na mesma posição
  const diferentes: number[] = [];
  for (let i = 0; i < Math.min(na, nb) && diferentes.length < 5000; i++) if (!igual(i, i)) diferentes.push(i);
  const saiu = (i: number) => a.itens[i] && !b.itens.some((_, j) => igual(i, j));

  if (d.forma === 'fila_circular') {
    const ini = b.inteiros.get('inicio');
    const [ka, kb] = [a.inteiros.get('quantidade'), b.inteiros.get('quantidade')];
    if (ini !== undefined && ka !== undefined && kb !== undefined && nb) {
      if (kb === ka + 1) {
        const i = (ini + kb - 1) % nb;
        return `Entrou ${eh(i)} na posição ${i}${i < ini ? ', de volta ao começo do vetor' : ''}.`;
      }
      if (kb === ka - 1) {
        const i = a.inteiros.get('inicio')!;
        return `Saiu ${era(i)} da posição ${i}${kb ? `; agora a frente é ${eh(ini)}` : '; a fila ficou vazia'}.`;
      }
    }
  }

  if (nb === na + 1 && !diferentes.length && posicoes(d).size && d.forma !== 'heap') {
    // o construtor enche o vetor: são lugares, ainda não são itens
    frases.push(`O vetor agora tem a posição ${na}`);
  } else if (nb === na + 1 && !diferentes.length) {
    if (heap) frases.push(`Entrou ${eh(na)} no fim, na posição ${na}`);
    else frases.push(`Entrou ${eh(na)} no ${d.forma === 'pilha' ? 'topo' : 'fim'}`);
  } else if (nb === na - 1 && !diferentes.length) {
    const resta = nb ? '' : `; ${d.forma === 'pilha' ? 'a pilha' : d.forma === 'heap' ? 'o heap' : 'a fila'} ficou ${heap ? 'vazio' : 'vazia'}`;
    if (heap) frases.push(`Saiu ${era(nb)} do fim do vetor${resta}`);
    else if (d.forma === 'pilha') frases.push(`Saiu ${era(nb)} do topo${nb ? `; agora o topo é ${eh(nb - 1)}` : resta}`);
    else frases.push(`Saiu ${era(nb)} ${d.forma === 'fila' && na === 1 ? 'da frente' : 'do fim'}${resta}`);
  } else if (nb === na - 1 && !heap && b.itens.every((_, i) => igual(i + 1, i))) {
    frases.push(`Saiu ${era(0)} ${d.forma === 'fila' ? 'da frente' : 'do começo'}${nb ? `; agora ${d.forma === 'fila' ? 'a frente' : 'o primeiro'} é ${eh(0)}` : ''}`);
  } else if (nb === na + 1 && !heap && a.itens.every((_, i) => igual(i, i + 1))) {
    frases.push(`Entrou ${eh(0)} no começo`);
  } else if (heap && nb === na + 1) {
    // a inserção inteira num passo: quem entrou subiu trocando com os pais
    let i = nb - 1;
    while (i > 0 && !(a.itens[i] && igual(i, i)) && igual(pai(i), i)) i = pai(i);
    frases.push(`Entrou ${eh(i)} e subiu até a posição ${i}`);
  } else if (heap && nb === na - 1 && saiu(0)) {
    frases.push(`Saiu ${era(0)}, que estava no topo`, nb ? `Agora o topo é ${eh(0)}` : 'O heap ficou vazio');
  } else if (diferentes.length === 2) {
    const [i, j] = diferentes;
    if (igual(i, j) && igual(j, i)) {
      frases.push(heap && pai(j) === i ? `Trocou o pai ${era(i)} com o filho ${era(j)}` : `Trocou ${era(i)} e ${era(j)} de lugar`);
    }
  } else if (diferentes.length === 1 && na === nb) {
    const [i] = diferentes;
    const oTopo = [...b.inteiros].find(([n, v]) => v === i && /^(topo|top|fim)$/i.test(n));
    if (heap) frases.push(i === 0 ? `${eh(0)} foi para o topo` : `A posição ${i} foi de ${era(i)} para ${eh(i)}`);
    else frases.push(`A posição ${i}${oTopo ? `, o ${oTopo[0]},` : ''} recebeu ${eh(i)}`);
  } else if (nb > na && !diferentes.length) {
    const novos = Array.from({ length: Math.min(4, nb - na) }, (_, k) => eh(na + k));
    frases.push(novos.length > 3 ? `Entraram ${nb - na} itens` : `Entraram ${juntar(novos)}`);
  } else if (diferentes.length || na !== nb) return null;

  // os inteiros que dizem as pontas
  for (const [n, v] of b.inteiros) {
    const v0 = a.inteiros.get(n);
    if (v0 === undefined || v0 === v || frases.length >= 2) continue;
    const pontas = /^(topo|top|inicio|fim|frente|tras|cauda|head|tail|front|rear)$/i.test(n);
    if (pontas && v0 === nb - 1 && v === 0 && nb > 2 && d.forma !== 'pilha') frases.push(`${n} voltou ao começo: foi de ${v0} para 0`);
    else if (d.forma === 'pilha' && /^top/i.test(n) && v === v0 - 1) {
      // quem saiu é o do topo de antes ou, quando o topo é a próxima casa livre, o que está nela agora
      const vago = (i: number) => d.cena?.pecas.some((q: { chave?: string; papel?: string }) => q.chave === `c${i}` && q.papel === 'livre');
      const i = vago(v) ? v : v0;
      frases.push(b.itens[i] && vago(i) ? `${n} foi de ${v0} para ${v}: ${eh(i)} saiu da pilha, mas continua no vetor, na posição ${i}` : `${n} foi de ${v0} para ${v}`);
    }
    else frases.push(`${n} foi de ${v0} para ${v}`);
  }
  if (frases.length) return fechar(frases);

  // o que a linha leu
  const lidas = posicoesLidas(d);
  if (lidas.length === 2 && heap && comparou) {
    const [i, j] = lidas;
    if (pai(j) === i) return `Comparou ${eh(j)} com o pai, ${eh(i)}.`;
    if (pai(i) === pai(j)) return `Comparou os irmãos ${eh(i)} e ${eh(j)}.`;
  }
  if (lidas.length === 1) {
    const [i] = lidas;
    const verbo = comparou ? 'Comparou com' : 'Leu';
    const lugar = heap ? (i === 0 ? ', no topo' : `, na posição ${i}`) : d.forma === 'pilha' && !posicoes(d).size && i === nb - 1 ? ', no topo' : d.forma === 'fila' && !posicoes(d).size && i === 0 ? ', na frente' : posicoes(d).size ? `, na posição ${i}` : '';
    return `${verbo} ${eh(i)}${lugar}.`;
  }
  if (lidas.length && lidas.length <= 4) return `${comparou ? 'Comparou' : 'Leu'} ${juntar(lidas.map(eh))}.`;
  if (lidas.length) return `Leu ${lidas.length} valores.`;

  // `i`, `pai`, `menor`: que posição a variável passou a dizer
  const [va, vb] = [variaveis(ant), variaveis(p)];
  if (ant.quadros?.length === p.quadros?.length) {
    for (const [n, v] of vb) {
      if (v?.tipo !== 'inteiro' || !(d.apontam || []).some((x: [string]) => x[0] === n)) continue;
      const antigo = va.get(n);
      if (antigo && antigo.texto === v.texto) continue;
      const i = Number(v.texto);
      if (b.itens[i]) return `${n} ${antigo ? 'foi para' : 'é'} a posição ${i}, onde está ${eh(i)}.`;
    }
  }
  return '';
}

/** O número de cada casa que tem a posição escrita: a chave da peça e a posição. */
function posicoes(d: any): Map<string, number> {
  const m = new Map<string, number>();
  for (const p of (d.cena?.pecas || []) as Peca[]) {
    const i = /^c(\d+)$/.exec(p.chave || '')?.[1];
    if (i) m.set(p.chave!, Number(i));
  }
  return m;
}

/** As posições do vetor que a linha leu, em ordem. */
function posicoesLidas(d: any): number[] {
  const pecas: Peca[] = d.cena?.pecas || [];
  const lidas = pecas.filter((p) => p.tipo === 'caixa' && p.uso === 'lida');
  const heap = d.forma === 'heap';
  const deLugar = posicoes(d);
  const r: number[] = [];
  const rotulos = pecas.filter((p) => p.tipo === 'texto' && /^hvi\d+$/.test(p.chave || ''));
  const casas = pecas.filter((p) => p.tipo === 'caixa' && p.papel !== 'ponteiro' && p.papel !== 'etiqueta');
  for (const p of lidas) {
    if (heap) {
      const t = p.chave?.startsWith('hv') && rotulos.find((t) => Math.abs(Number(t.x) - centro(p)) < 1);
      if (t) r.push(Number(t.texto));
    } else if (deLugar.has(p.chave!)) r.push(deLugar.get(p.chave!)!);
    else {
      // sem posição escrita e com tudo à vista, a ordem das casas é a do vetor
      if (casas.some((c) => /mais\d+$/.test(c.chave || ''))) return [];
      r.push(casas.indexOf(p));
    }
  }
  return r.sort((x, y) => x - y);
}
