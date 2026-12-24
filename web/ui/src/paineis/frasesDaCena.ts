// O passo em palavras, para as estruturas feitas de nós: o que entrou e saiu,
// que ligação mudou, com quem a linha comparou e para onde a variável andou
// ("atual desceu para a esquerda, até 3"). Sai das peças do desenho, das
// marcas de uso que o núcleo põe nelas e do desenho do passo anterior.
import { DE_CARTOES, fraseDaFila, fraseDosCartoes } from './frasesDosCartoes';
import { mudancasDaCena } from './mudancasDaCena';

interface Peca {
  tipo: string;
  chave?: string;
  texto?: string;
  uso?: string;
  papel?: string;
  x?: number;
  cx?: number;
}

/** As formas em que cada peça é um objeto do programa. */
export const DE_NOS = new Set(['lista', 'lista_dupla', 'árvore', 'grafo', 'nós ligados']);

const eNo = (p: Peca) => (p.tipo === 'circulo' || (p.tipo === 'caixa' && p.papel !== 'ponteiro' && p.papel !== 'etiqueta')) && !!p.chave;
const centro = (p?: Peca) => Number(p?.cx ?? p?.x ?? 0);
const maiuscula = (s: string) => (s ? s[0].toUpperCase() + s.slice(1) : s);
const juntar = (xs: string[]) => (xs.length > 1 ? `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}` : xs[0] || '');

function ler(d: any) {
  const pecas: Peca[] = d?.cena?.pecas || [];
  const nos = new Map(pecas.filter(eNo).map((p) => [p.chave!, p]));
  // as ligações têm a chave `de>para`
  const ligas = new Map<string, Peca>();
  for (const p of pecas) if (p.tipo === 'linha' && p.chave?.includes('>')) ligas.set(p.chave, p);
  return { nos, ligas, nomes: new Map<string, string>(d?.apontam || []) };
}

export function fraseDaCena(d: any, antes: any | null, comparou: boolean, criada: boolean): string {
  if (DE_CARTOES.has(d.forma)) return fraseDosCartoes(d, antes, comparou, criada);
  if (d.forma === 'vetor') return fraseDaFila(d, antes, criada);
  if (!DE_NOS.has(d.forma)) return criada ? 'Criada neste passo.' : mudancasDaCena(d.cena, antes?.cena).resumo;
  if (criada) return 'Criada neste passo.';
  const agora = ler(d);
  const velho = antes ? ler(antes) : null;
  const texto = (k: string) => agora.nos.get(k)?.texto || velho?.nos.get(k)?.texto || '';
  const frases: string[] = [];
  const arvore = d.forma === 'árvore';
  if (velho) {
    const novos = [...agora.nos.keys()].filter((k) => k.startsWith('o') && !velho.nos.has(k));
    const sairam = [...velho.nos.keys()].filter((k) => k.startsWith('o') && !agora.nos.has(k));
    const novasLigas = [...agora.ligas.keys()].filter((k) => k.startsWith('o') && !velho.ligas.has(k) && !k.startsWith('nulo'));
    const ligou = novasLigas.map((k) => k.split('>')).filter(([a, b]) => agora.nos.has(a) && agora.nos.has(b) && !novos.includes(a));
    if (ligou.length && ligou.length <= 2) {
      frases.push(
        juntar(
          ligou.map(([a, b]) => {
            if (!arvore) return `${texto(a)} agora aponta para ${texto(b)}`;
            const lado = centro(agora.nos.get(b)) < centro(agora.nos.get(a)) ? 'à esquerda' : 'à direita';
            return `${texto(b)} ficou ${lado} de ${texto(a)}`;
          }),
        ),
      );
    } else if (novos.length) {
      frases.push(novos.length > 3 ? `entraram ${novos.length} nós` : `${novos.length > 1 ? 'entraram' : 'entrou'} ${juntar(novos.map(texto))}`);
    }
    if (sairam.length) frases.push(sairam.length > 3 ? `saíram ${sairam.length} nós` : `${sairam.length > 1 ? 'saíram' : 'saiu'} ${juntar(sairam.map(texto))}`);
    const viraram = [...agora.nos].filter(([k, p]) => velho.nos.has(k) && velho.nos.get(k)!.texto !== p.texto);
    if (viraram.length && viraram.length <= 2) frases.push(juntar(viraram.map(([k, p]) => `${velho.nos.get(k)!.texto} virou ${p.texto}`)));
  }
  const lidos = [...agora.nos.values()].filter((p) => p.uso === 'lida' && p.texto);
  if (!frases.length && lidos.length && lidos.length <= 3) frases.push(`${comparou ? 'comparou com' : 'leu'} ${juntar(lidos.map((p) => p.texto!))}`);
  if (velho) {
    for (const [nome, k] of agora.nomes) {
      const de = velho.nomes.get(nome);
      if (!de || de === k || !agora.nos.has(de) || frases.length >= 2) continue;
      if (agora.ligas.has(`${de}>${k}`) || agora.ligas.has(`${k}>${de}`)) {
        if (!arvore) frases.push(`${nome} andou de ${texto(de)} para ${texto(k)}`);
        else if (agora.ligas.has(`${de}>${k}`)) frases.push(`${nome} desceu para a ${centro(agora.nos.get(k)) < centro(agora.nos.get(de)) ? 'esquerda' : 'direita'}, até ${texto(k)}`);
        else frases.push(`${nome} voltou para ${texto(k)}`);
      }
    }
  }
  return frases.length ? `${frases.slice(0, 2).map(maiuscula).join('. ')}.` : '';
}
