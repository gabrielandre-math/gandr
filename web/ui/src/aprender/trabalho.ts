// Roda os programas do Aprender num trabalhador próprio (o do editor fica livre) e escreve os erros no
// mesmo formato do `gandr executar`, para comparar com o texto esperado.
import { Trabalhador } from '../nucleo';
import type { Trecho } from './conteudo';
import { arquivosDo, montarRodada, PRINCIPAL, type Bruto, type Rodada } from './comparar';

export { PRINCIPAL, confere, type Rodada } from './comparar';

let unico: Trabalhador | null = null;
/** Criado na primeira vez que alguém roda ou desenha algo no Aprender. */
export const trabalhador = () => (unico ??= new Trabalhador('aprender'));

/** A mesma semente dos testes (`--semente 7`): `aleatório` dá sempre o mesmo resultado. */
export const SEMENTE = 7;

export async function rodar(t: Trecho): Promise<Rodada> {
  const w = trabalhador();
  const r = await w.carregado;
  if (!r.ok) throw new Error(r.erro || 'o Gandr não carregou');
  const fontes = arquivosDo(t);
  const bruto: Bruto = t.modulos.length
    ? await w.chamar('executarProjeto', { principal: PRINCIPAL, arquivos: fontes }, t.entrada ?? '', 0, SEMENTE)
    : await w.chamar('executar', t.codigo, t.entrada ?? '', 0, SEMENTE);
  return montarRodada(bruto, fontes);
}

const memoDesenho = new Map<string, Promise<string>>();

/** SVG do diagrama do trecho (classes, fluxo, chamadas), guardado para não desenhar duas vezes. */
export function desenhar(t: Trecho): Promise<string> {
  const chave = `${t.diagrama}:${t.funcao ?? ''}:${t.codigo}`;
  let p = memoDesenho.get(chave);
  if (!p) {
    p = (async () => {
      const w = trabalhador();
      const ok = await w.carregado;
      if (!ok.ok) throw new Error(ok.erro || 'o Gandr não carregou');
      let r: { svg?: string; erro?: string };
      if (t.diagrama === 'classes') r = await w.chamar('diagramaClasses', t.codigo);
      else if (t.diagrama === 'fluxo') r = await w.chamar('fluxograma', t.codigo, t.funcao ?? '');
      else r = await w.chamar('arvoreChamadas', { principal: PRINCIPAL, arquivos: arquivosDo(t) }, t.entrada ?? '', 0, SEMENTE);
      if (!r.svg) throw new Error(r.erro || 'não foi possível desenhar');
      return limparSvg(r.svg);
    })();
    p.catch(() => memoDesenho.delete(chave));
    memoDesenho.set(chave, p);
  }
  return p;
}

/** Tira scripts e atributos de evento antes de pôr o SVG na página. */
export function limparSvg(svg: string) {
  const doc = new DOMParser().parseFromString(svg, 'image/svg+xml');
  const raiz = doc.documentElement;
  if (!raiz || raiz.nodeName !== 'svg' || doc.querySelector('parsererror')) throw new Error('SVG inválido');
  for (const n of raiz.querySelectorAll('script, foreignObject')) n.remove();
  for (const n of [raiz, ...raiz.querySelectorAll('*')]) {
    for (const a of [...n.attributes]) if (/^on/i.test(a.name) || /^\s*javascript:/i.test(a.value)) n.removeAttribute(a.name);
  }
  return new XMLSerializer().serializeToString(raiz);
}

export interface Valor {
  ref?: number;
  tipo?: string;
  texto?: string;
}
export interface Objeto {
  tipo: string;
  classe?: string;
  campos?: Record<string, Valor>;
  itens?: Valor[];
}
export interface Retrato {
  globais: { nome: string; valor: Valor }[];
  quadros: { funcao: string; linha: number; variaveis: { nome: string; valor: Valor }[] }[];
  montao: Record<string, Objeto>;
}

/**
 * A memória no fim do programa: grava a execução e pega o último passo. Uma linha vazia no fim faz o
 * gravador registrar o estado depois da última instrução.
 */
export async function retratoFinal(t: Trecho): Promise<Retrato> {
  const w = trabalhador();
  const ok = await w.carregado;
  if (!ok.ok) throw new Error(ok.erro || 'o Gandr não carregou');
  const r = await w.chamar('rastrear', `${t.codigo}\nescreva("");\n`, t.entrada ?? '', 0, SEMENTE);
  const ultimo = r.passos?.[r.passos.length - 1];
  if (!ultimo) throw new Error(r.erro?.mensagem || 'o programa não rodou');
  return { globais: ultimo.globais ?? [], quadros: ultimo.quadros ?? [], montao: ultimo.montao ?? {} };
}
