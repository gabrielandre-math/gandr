// Um valor em palavras que cabem numa casa. O que não cabe diz o que é e
// quanto tem ("vetor de 40", "Aluno "Ana""), nunca o texto cru da memória.
import { ehRef, type Montao, type Valor } from './usosDaGrade';

/** Itens de uma coleção que saem casa por casa dentro de outra casa. */
export const CABEM = 8;

const quantos = (nome: string, n: number, vazio: string) => (n ? `${nome} de ${n.toLocaleString('pt-BR')}` : `${nome} ${vazio}`);

/** `Forma.Circulo` vira `Circulo`. */
export const semDono = (classe: string) => classe.split('.').pop() || classe;

/** A variante sem dados de uma enumeração é um valor só. */
export const varianteSemDados = (o: any) => !!o?.classe && o.classe.includes('.') && !Object.keys(o.campos || {}).length;

/** O objeto pela classe e pelo primeiro texto dele: `Aluno "Ana"`. */
export function nomeDoObjeto(o: any): string {
  const campos: Valor[] = Object.values(o.campos || {});
  const simples = campos.filter((v) => !ehRef(v) && v?.tipo !== 'nulo');
  const quem = simples.find((v) => v.tipo === 'texto') ?? simples[0];
  const nome = semDono(o.classe);
  if (!quem) return nome;
  const t = [...String(quem.texto)];
  return `${nome} ${t.length > 22 ? `${t.slice(0, 21).join('')}…` : t.join('')}`;
}

/** O que há do outro lado de uma referência, em poucas palavras. */
export function resumoDaCaixa(o: any): string {
  if (!o) return '?';
  if (o.classe) return varianteSemDados(o) ? o.classe : nomeDoObjeto(o);
  if (o.curto) return o.curto;
  if (o.tipo === 'vetor') return quantos('vetor', o.itens?.length ?? 0, 'vazio');
  if (o.tipo === 'tupla') return quantos('tupla', o.itens?.length ?? 0, 'vazia');
  if (o.tipo === 'conjunto') return quantos('conjunto', o.itens?.length ?? 0, 'vazio');
  if (Array.isArray(o.entradas)) return quantos('dicionário', o.entradas.length, 'vazio');
  return o.nome ? `função ${o.nome}` : o.tipo || '?';
}

/** O valor sozinho numa casa. */
export const emCasa = (v: Valor, montao: Montao): string => {
  if (!ehRef(v)) return v?.tipo === 'classe' ? `classe ${v.texto}` : (v?.texto ?? 'nulo');
  return resumoDaCaixa(montao[String(v.ref)]);
};

const sozinho = (v: Valor, montao: Montao) => !ehRef(v) || varianteSemDados(montao[String(v.ref)]) || !!montao[String(v.ref)]?.nome;

/** A coleção pequena que cabe casa por casa no lugar de um valor. */
export function cabeInteira(v: Valor, montao: Montao): any | null {
  const o = ehRef(v) ? montao[String(v.ref)] : null;
  if (!o || o.classe) return null;
  if (Array.isArray(o.itens)) return o.itens.length > 0 && o.itens.length <= CABEM && o.itens.every((x: Valor) => sozinho(x, montao)) ? o : null;
  if (Array.isArray(o.entradas)) return o.entradas.length > 0 && o.entradas.length <= 4 && o.entradas.every(([k, x]: [Valor, Valor]) => sozinho(k, montao) && sozinho(x, montao)) ? o : null;
  return null;
}
