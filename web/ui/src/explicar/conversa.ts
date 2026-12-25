// As perguntas e as respostas de cada passo. Ficam na memória da página: quem
// volta a um passo encontra o que já leu, sem pedir de novo.
import { useSyncExternalStore } from 'react';
import type { NivelIa } from '../estado';
import { perguntarDaExecucao } from '../ia';
import type { Quem } from './mascotes/formas';
import type { Jeito } from './mascotes/turma';
import { conferir, type Conferencia } from './conferir';

export interface Fala {
  id: number;
  /** O que o aluno escreveu ou escolheu. Vazio na primeira explicação. */
  pergunta: string;
  estado: 'pensando' | 'pronto' | 'erro';
  texto: string;
  origem: string;
  nivel?: NivelIa;
  conferencia?: Conferencia;
  /** O código do erro, para a tela saber o que oferecer. */
  codigo?: string;
  desde: number;
  /** Qual mascote respondeu. */
  quem: Quem;
}
export interface Pedido {
  tipo: 'passo' | 'marcos';
  /** O que identifica o passo: os fatos dele. */
  chave: string;
  fatos: string;
  codigo: string;
  arquivo: string;
  /** O enunciado e os testes, quando há um exercício aberto. */
  exercicio: Record<string, unknown>;
  valores: Map<string, Set<string>>;
}

export const DE_OUTRO_JEITO = 'Explicar de outro jeito';
const NENHUMA: Fala[] = [];
/** Conversas guardadas, no máximo: as mais antigas saem. */
const GUARDA = 300;

let conversas = new Map<string, Fala[]>();
let esperando: { chave: string; id: number; parar: AbortController } | null = null;
let seq = 0;
const ouvintes = new Set<() => void>();
const avisar = () => ouvintes.forEach((f) => f());
const ouvir = (f: () => void) => {
  ouvintes.add(f);
  return () => void ouvintes.delete(f);
};

const trocar = (chave: string, falas: Fala[]) => {
  conversas = new Map(conversas);
  conversas.delete(chave);
  if (falas.length) conversas.set(chave, falas);
  while (conversas.size > GUARDA) conversas.delete(conversas.keys().next().value!);
  avisar();
};
const mudar = (chave: string, id: number, m: Partial<Fala>) => trocar(chave, (conversas.get(chave) ?? NENHUMA).map((f) => (f.id === id ? { ...f, ...m } : f)));

export const falasDe = (chave: string): Fala[] => conversas.get(chave) ?? NENHUMA;
export const useFalas = (chave: string) => useSyncExternalStore(ouvir, () => falasDe(chave));
/** A chave do passo que espera resposta agora: vai um pedido por vez. */
export const useEsperando = () => useSyncExternalStore(ouvir, () => esperando?.chave ?? null);

export async function perguntar(p: Pedido, pergunta = '', de: { quem: Quem; jeito: Jeito } = { quem: 'broto', jeito: 'direto' }) {
  if (esperando) return;
  const id = ++seq;
  const parar = new AbortController();
  esperando = { chave: p.chave, id, parar };
  const antes = falasDe(p.chave).filter((f) => f.estado === 'pronto');
  trocar(p.chave, [...antes, { id, pergunta, estado: 'pensando', texto: '', origem: '', desde: Date.now(), quem: de.quem }]);
  const lido = antes.map((f) => f.texto).slice(-2).join('\n\n');
  const outroJeito = pergunta === DE_OUTRO_JEITO;
  try {
    const r = await perguntarDaExecucao(p.tipo, { arquivo: p.arquivo, codigo: p.codigo, fatos: p.fatos, anterior: pergunta ? lido : '', pergunta: outroJeito ? '' : pergunta, jeito: de.jeito, ...p.exercicio }, parar.signal);
    const sabido = [p.fatos, p.codigo, pergunta].join('\n');
    mudar(p.chave, id, { estado: 'pronto', texto: r.texto, origem: r.origem, nivel: r.nivel, conferencia: conferir(r.texto, sabido, p.valores, p.codigo.split('\n').length) });
  } catch (e) {
    const erro = (e as { erro?: { codigo: string; mensagem: string } })?.erro;
    if (erro?.codigo === 'cancelado') trocar(p.chave, falasDe(p.chave).filter((f) => f.id !== id));
    else mudar(p.chave, id, { estado: 'erro', codigo: erro?.codigo ?? '', texto: erro?.mensagem || (e as Error)?.message || String(e) });
  } finally {
    if (esperando?.id === id) esperando = null;
    avisar();
  }
}

export const desistir = () => esperando?.parar.abort();

/** Só para os testes: começa sem nenhuma conversa. */
export function esquecerTudo() {
  desistir();
  conversas = new Map();
  esperando = null;
  avisar();
}
