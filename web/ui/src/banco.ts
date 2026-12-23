// O banco de exercícios dentro do editor: 123 exercícios na ordem do livro
// (web/exercicios.json, gerado de exercicios/), a correção na hora e o que o
// aluno já resolveu, guardado no navegador junto com as respostas.
import { create } from 'zustand';
import type { DadosExercicio } from './estado';
import { guardar, lerGuardado } from './guarda';
import { nomeDeArquivo } from './util';

export interface Capitulo {
  numero: number;
  titulo: string;
  disciplina: string;
  /** Nome do capítulo do livro, sem o .md ("01-variaveis"). */
  livro: string;
  exercicios: DadosExercicio[];
}

export type Andamento = 'feito' | 'comecou';

export const DISCIPLINAS: Record<string, string> = {
  algoritmos1: 'Algoritmos 1',
  algoritmos2: 'Algoritmos 2',
  poo: 'Orientação a objetos',
  estruturas: 'Estruturas de dados',
};

const CHAVE = 'gandr.progresso';

function lerProgresso(): Record<string, Andamento> {
  try {
    const p = JSON.parse(lerGuardado(CHAVE) || '{}');
    return p && typeof p === 'object' ? p : {};
  } catch {
    return {};
  }
}

export interface EstadoBanco {
  capitulos: Capitulo[] | null;
  erro: string;
  progresso: Record<string, Andamento>;
}

export const useBanco = create<EstadoBanco>(() => ({ capitulos: null, erro: '', progresso: lerProgresso() }));

window.addEventListener('storage', (e) => {
  if (e.key === CHAVE) useBanco.setState({ progresso: lerProgresso() });
});

let pedido: Promise<Capitulo[]> | null = null;

/** Baixa o banco na primeira vez que alguém precisa dele. */
export function carregarBanco(): Promise<Capitulo[]> {
  pedido ??= fetch('exercicios.json')
    .then((r) => {
      if (!r.ok) throw new Error(`HTTP ${r.status}`);
      return r.json();
    })
    .then((d: { capitulos: Capitulo[] }) => {
      useBanco.setState({ capitulos: d.capitulos, erro: '' });
      return d.capitulos;
    })
    .catch((e) => {
      pedido = null;
      useBanco.setState({ erro: `Os exercícios não carregaram (${(e as Error).message}). Confira a internet e tente de novo.` });
      throw e;
    });
  return pedido;
}

/** O nome do progresso e da resposta: o título, que não muda quando a ordem muda. */
export const nomeNoBanco = (d: { titulo: string }) => nomeDeArquivo(d.titulo);

export function marcar(d: DadosExercicio, como: Andamento) {
  const nome = nomeNoBanco(d);
  const antes = lerProgresso();
  if (antes[nome] === 'feito' || antes[nome] === como) return;
  const progresso = { ...antes, [nome]: como };
  guardar(CHAVE, JSON.stringify(progresso));
  useBanco.setState({ progresso });
}

export const andamentoDe = (progresso: Record<string, Andamento>, d: DadosExercicio): Andamento | undefined => progresso[nomeNoBanco(d)];

export const feitosEm = (progresso: Record<string, Andamento>, lista: DadosExercicio[]) => lista.filter((d) => andamentoDe(progresso, d) === 'feito').length;

export interface Lugar {
  capitulo: Capitulo;
  posicao: number;
  anterior: DadosExercicio | null;
  proximo: DadosExercicio | null;
  /** O capítulo do próximo, quando este é o último do dele. */
  proximoCapitulo: Capitulo | null;
}

/** Onde o exercício fica no banco e quais são os vizinhos. */
export function lugarDe(capitulos: Capitulo[] | null, id: string | undefined): Lugar | null {
  if (!capitulos || !id) return null;
  const c = capitulos.findIndex((x) => x.exercicios.some((e) => e.id === id));
  if (c < 0) return null;
  const capitulo = capitulos[c];
  const posicao = capitulo.exercicios.findIndex((e) => e.id === id);
  const ultimo = posicao === capitulo.exercicios.length - 1;
  return {
    capitulo,
    posicao,
    anterior: capitulo.exercicios[posicao - 1] ?? capitulos[c - 1]?.exercicios.at(-1) ?? null,
    proximo: capitulo.exercicios[posicao + 1] ?? capitulos[c + 1]?.exercicios[0] ?? null,
    proximoCapitulo: ultimo ? (capitulos[c + 1] ?? null) : null,
  };
}

/** O primeiro que falta, a partir do último capítulo em que o aluno mexeu. */
export function ondeParou(capitulos: Capitulo[], progresso: Record<string, Andamento>): DadosExercicio | null {
  let desde = 0;
  capitulos.forEach((c, i) => {
    if (c.exercicios.some((e) => andamentoDe(progresso, e))) desde = i;
  });
  const falta = (c: Capitulo) => c.exercicios.find((e) => andamentoDe(progresso, e) !== 'feito');
  for (const c of [...capitulos.slice(desde), ...capitulos.slice(0, desde)]) {
    const e = falta(c);
    if (e) return e;
  }
  return null;
}
