// O que a mesa do professor lê do servidor: a grade com a situação de cada
// célula, os erros da turma juntados e a fila de correção.
import type { AlunoDoLivro, AtividadeDoLivro, Caso, CelulaDoLivro } from './api';

/** A situação de um aluno numa atividade, como a grade mostra. */
export type Estado = 'completa' | 'parcial' | 'avaliar' | 'travou' | 'abriu' | 'fazendo' | 'faltou' | 'nao_abriu' | 'fechada';

export interface ErroDaCelula {
  codigo?: string;
  titulo?: string;
  vezes?: number;
  linha?: number | null;
  quando?: number;
  colagens?: number;
  saidas?: number;
}

export interface EstadoDaCelula {
  estado: Estado;
  atrasada: boolean;
  erro: ErroDaCelula | null;
}

export interface AtividadeDaMesa extends AtividadeDoLivro {
  exercicio?: string | null;
  prova?: number | null;
  tentativas?: number;
  aceita_atraso?: boolean;
  desconto?: number;
}

export interface Mesa {
  /** As fotos que o professor vê, por conta. */
  fotos?: Record<string, string>;
  aparencia?: import('../turmas/Capa').Aparencia;
  atividades: AtividadeDaMesa[];
  alunos: AlunoDoLivro[];
  celulas: CelulaDoLivro[][];
  estados: EstadoDaCelula[][];
  media: number | null;
  agora: number;
  vistos: Record<string, number>;
  pendencias: {
    avaliar: { atividade: number; usuario: string; conta: number; nome: string; entrega: number; quando: number }[];
    travados: { atividade: number; usuario: string; nome: string; erro: ErroDaCelula | null }[];
    prazos: { atividade: number; prazo: number; sem_entrega: number }[];
    provas: { atividade: number; prova: number; fim: number; comecaram: number; terminaram: number }[];
  };
}

export interface AlunoNoErro {
  usuario: string;
  conta: number;
  nome: string;
  vezes: number;
  quando: number;
  linha: number | null;
  resolveu: boolean;
  onde: { atividade: number; exercicio: string; resolveu: boolean }[];
}

export interface GrupoDeErro {
  codigo: string;
  titulo: string;
  vezes: number;
  quando: number;
  sem_resolver: number;
  atividades: { atividade: number; titulo: string; exercicio: string; alunos: number }[];
  alunos: AlunoNoErro[];
}

export interface ErrosDaTurma {
  alunos: number;
  erros: GrupoDeErro[];
}

export interface AlunoNaFila {
  usuario: string;
  conta: number;
  nome: string;
  matricula: string | null;
  calculada: number | null;
  manual: { nota: number; motivo: string; autor: string; quando: number } | null;
  falta_avaliar: boolean;
  melhor: number | null;
  entregas: { id: number; quando: number; exercicio: string; falta_avaliar: boolean }[];
}

export interface FilaDeCorrecao {
  atividade: number;
  nota_maxima: number;
  alunos: AlunoNaFila[];
}

export interface EntregaParaCorrigir {
  id: number;
  usuario: string;
  exercicio: string;
  quando: number;
  codigo: string;
  nota: number | null;
  maximo: number | null;
  resumo: string | null;
  detalhes: {
    casos?: Caso[];
    diagnosticos?: string[];
    observacoes?: string[];
    erros?: { codigo: string; linha: number | null }[];
  } | null;
  prova: number | null;
  atividade: number | null;
  nota_final: number | null;
}

export interface ComentarioGuardado {
  id: number;
  texto: string;
  usos: number;
  usado: number | null;
}

/** As palavras de cada situação, na grade e na legenda. */
export const NOME_DO_ESTADO: Record<Estado, string> = {
  completa: 'nota máxima',
  parcial: 'entregou',
  avaliar: 'falta corrigir',
  travou: 'não conseguiu entregar',
  abriu: 'abriu e não entregou',
  fazendo: 'fazendo agora',
  faltou: 'não entregou',
  nao_abriu: 'não abriu',
  fechada: 'ainda fechada',
};

export const usuarioDe = (conta: number) => `conta:${conta}`;
