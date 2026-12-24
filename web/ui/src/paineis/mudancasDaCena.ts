// O que mudou numa estrutura de um passo para o seguinte, pelas chaves das
// peças: o núcleo dá a cada valor uma chave que o segue de um passo para o
// outro (o objeto pelo número, o valor solto pela ordem em que aparece).
// Daqui saem as marcas do desenho (o que entrou, o que mudou) e a frase que
// diz o passo em palavras: "Entrou 7.", "4 virou 5.", "3 e 8 trocaram de lugar."

export interface PecaDaCena {
  tipo: string;
  chave?: string;
  x?: number;
  y?: number;
  cx?: number;
  cy?: number;
  texto?: string;
  papel?: string;
  uso?: string;
}

export interface CenaDoPasso {
  largura?: number;
  altura?: number;
  pecas?: PecaDaCena[];
}

export interface Mudancas {
  /** Chaves das peças que entraram neste passo. */
  novas: Set<string>;
  /** Chaves das peças que mudaram de valor ou de lugar. */
  mudaram: Set<string>;
  /** O passo em palavras, vazio quando nada mudou. */
  resumo: string;
}

const NADA: Mudancas = { novas: new Set(), mudaram: new Set(), resumo: '' };

/** A chave do aviso de quantos ficaram de fora do desenho. */
const DE_FORA = /^(hv|l)?mais\d/;

/** As peças que mostram um valor e têm chave própria (as de chave pela posição não seguem nada). */
function valores(cena: CenaDoPasso | null | undefined) {
  const mapa = new Map<string, PecaDaCena>();
  for (const p of cena?.pecas || []) {
    if (p.tipo !== 'caixa' && p.tipo !== 'circulo') continue;
    if (p.papel === 'etiqueta' || p.papel === 'ponteiro') continue;
    if (!p.chave || /^p\d+$/.test(p.chave) || !p.texto) continue;
    // o aviso do que ficou de fora do desenho não é um valor da estrutura
    if (DE_FORA.test(p.chave)) continue;
    mapa.set(p.chave, p);
  }
  return mapa;
}

const lugar = (p: PecaDaCena) => (p.tipo === 'circulo' ? `${Math.round(Number(p.cx) || 0)},${Math.round(Number(p.cy) || 0)}` : `${Math.round(Number(p.x) || 0)},${Math.round(Number(p.y) || 0)}`);

/** "7", "7 e 9", "7, 9 e 2", "7, 9, 2 e mais 4". */
function lista(itens: string[]) {
  if (itens.length <= 1) return itens.join('');
  if (itens.length > 3) return `${itens.slice(0, 3).join(', ')} e mais ${itens.length - 3}`;
  return `${itens.slice(0, -1).join(', ')} e ${itens[itens.length - 1]}`;
}

/**
 * Com `deNos` (listas, árvores e grafos de objetos), o lugar de um nó na tela
 * não diz nada do programa: só valem o nó que entrou e o valor que mudou.
 */
export function mudancasDaCena(cena: CenaDoPasso | null | undefined, antes: CenaDoPasso | null | undefined, deNos = false): Mudancas {
  if (!cena || !antes) return NADA;
  const agora = valores(cena);
  const ontem = valores(antes);
  // numa estrutura grande, o que aparece agora podia já existir fora do desenho
  const cortada = (antes.pecas || []).some((p) => p.chave && DE_FORA.test(p.chave));
  // (nas pontas da pilha, da fila e da lista não: elas estão sempre à vista)
  const casas = (c: CenaDoPasso) => (c.pecas || []).filter((p) => p.tipo === 'caixa' && p.papel !== 'ponteiro' && !p.chave?.startsWith('hv'));
  const pontas = new Set<string | undefined>();
  if (cortada) {
    const [a, b] = [casas(antes), casas(cena)];
    if (a[0]?.texto !== b[0]?.texto) pontas.add(b[0]?.chave);
    if (a[a.length - 1]?.texto !== b[b.length - 1]?.texto) pontas.add(b[b.length - 1]?.chave);
  }
  const novas = new Set<string>();
  const mudaram = new Set<string>();
  const entraram: string[] = [];
  const viraram: string[] = [];
  // o que saiu, pelo lugar: um valor novo no mesmo lugar de um que saiu é uma troca de valor
  const sairam = new Map<string, PecaDaCena[]>();
  for (const [k, p] of ontem) {
    if (agora.has(k)) continue;
    const l = lugar(p);
    sairam.set(l, [...(sairam.get(l) || []), p]);
  }
  for (const [k, p] of agora) {
    const velha = ontem.get(k);
    if (velha) {
      if (velha.texto !== p.texto) {
        mudaram.add(k);
        viraram.push(`${velha.texto} virou ${p.texto}`);
      }
      continue;
    }
    // `o`: um objeto; `gv` e `ev`: um vértice ou uma entrada de tabela hash, pelo texto
    if (deNos && !/^(o|gv|ev)/.test(k)) continue;
    if (cortada && p.uso !== 'escrita' && !pontas.has(k)) continue;
    const mesmoLugar = deNos ? undefined : sairam.get(lugar(p));
    if (mesmoLugar && mesmoLugar.length) {
      const v = mesmoLugar.shift()!;
      mudaram.add(k);
      viraram.push(`${v.texto} virou ${p.texto}`);
    } else {
      novas.add(k);
      entraram.push(p.texto!);
    }
  }
  const saiu = [...sairam.values()].flat().map((p) => p.texto!);
  const partes: string[] = [];
  if (entraram.length) partes.push(`${entraram.length > 1 ? 'entraram' : 'entrou'} ${lista(entraram)}`);
  if (saiu.length) partes.push(`${saiu.length > 1 ? 'saíram' : 'saiu'} ${lista(saiu)}`);
  if (viraram.length) partes.push(viraram.length > 3 ? `${viraram.length} valores mudaram` : viraram.join(', '));
  if (!partes.length && !deNos) {
    // nada entrou nem saiu: os que mudaram de lugar (uma troca na ordenação, por exemplo)
    const moveram = [...agora].filter(([k, p]) => ontem.has(k) && lugar(ontem.get(k)!) !== lugar(p));
    for (const [k] of moveram) mudaram.add(k);
    if (moveram.length === 2) partes.push(`${moveram[0][1].texto} e ${moveram[1][1].texto} trocaram de lugar`);
    else if (moveram.length === 1) partes.push(`${moveram[0][1].texto} mudou de lugar`);
    else if (moveram.length > 2) partes.push(`${moveram.length} valores mudaram de lugar`);
  }
  if (!partes.length) return { novas, mudaram, resumo: '' };
  const frase = partes.join('; ');
  return { novas, mudaram, resumo: `${frase[0].toUpperCase()}${frase.slice(1)}.` };
}
