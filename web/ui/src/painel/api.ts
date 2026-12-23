// Conversa com a API do painel (/painel/api/...). No navegador o painel abre
// pela página da turma (`painel.html?turma=ID`) com a sessão da conta da tela
// de turmas: o cookie vai sozinho e cada POST leva o token da sessão. No app
// de computador a chamada sai pelo Rust, com a chave do app guardada no cofre
// do sistema.

import { invoke } from '@tauri-apps/api/core';

/** Rodando no app de computador (Tauri). Fica aqui, sem importar o nativo.ts do editor, para o painel não puxar o editor junto. */
const NATIVO = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

const q = new URLSearchParams(location.search);
/** A turma do painel (o id que a página da turma passa). */
export const TURMA = q.get('turma') || '';
/** O que abrir primeiro: o id de um exercício ou `prova:ID`. */
export const ABRIR = q.get('abrir') || '';
/** No app sem turma no endereço: o painel fala com o servidor pela chave do app. */
export const PELO_APP = NATIVO && !TURMA;

export class ErroDoPainel extends Error {
  constructor(
    mensagem: string,
    public status = 0,
  ) {
    super(mensagem);
  }
}

function ler(status: number, texto: string) {
  let j: any = null;
  try {
    j = JSON.parse(texto);
  } catch {
    /* corpo que não é JSON */
  }
  if (status >= 400) {
    throw new ErroDoPainel((j && j.erro) || `o servidor respondeu ${status}`, status);
  }
  return j;
}

/** O endereço de uma rota do painel, com a turma. */
function enderecoDaApi(rota: string) {
  const url = new URL(`/painel/api/${rota}`, location.origin);
  url.searchParams.set('turma', TURMA);
  return url;
}

let token: Promise<string> | null = null;

/** O token da sessão da conta (`GET /conta/api/eu`), lido uma vez. */
function tokenDaSessao(): Promise<string> {
  token ??= fetch('/conta/api/eu', { credentials: 'same-origin', cache: 'no-store' })
    .then(async (r) => {
      if (r.status === 401) location.href = 'turmas.html';
      const j = await r.json().catch(() => ({}));
      if (!r.ok) throw new ErroDoPainel(j.erro || `o servidor respondeu ${r.status}`, r.status);
      return String(j.csrf || '');
    })
    .catch((e) => {
      token = null;
      throw e instanceof ErroDoPainel ? e : new ErroDoPainel('sem conexão com o servidor do Gandr');
    });
  return token;
}

export async function api<T = any>(metodo: 'GET' | 'POST', rota: string, corpo?: unknown): Promise<T> {
  const texto = corpo === undefined ? undefined : JSON.stringify(corpo);
  if (PELO_APP) {
    const r = await invoke<{ status: number; corpo: string }>('painel_chamar', {
      metodo,
      rota,
      corpo: texto ?? null,
    }).catch((e) => {
      throw new ErroDoPainel(String(e));
    });
    return ler(r.status, r.corpo);
  }
  const cabecalhos: Record<string, string> = { 'X-Gandr-Turma': TURMA };
  if (texto) cabecalhos['Content-Type'] = 'application/json; charset=utf-8';
  if (metodo === 'POST') cabecalhos['X-Gandr-Csrf'] = await tokenDaSessao();
  let r: Response;
  try {
    r = await fetch(enderecoDaApi(rota), { method: metodo, headers: cabecalhos, body: texto, credentials: 'same-origin' });
  } catch {
    throw new ErroDoPainel('sem conexão com o servidor do Gandr');
  }
  if (r.status === 401) location.href = 'turmas.html';
  return ler(r.status, await r.text());
}

/** Baixa um relatório (CSV ou PDF) com o nome dado. */
export async function baixar(rota: string, nome: string) {
  if (PELO_APP) {
    const bytes = await invoke<number[]>('painel_baixar', { rota });
    return invoke<string | null>('salvar_como', { nome, conteudo: bytes });
  }
  const url = enderecoDaApi(rota);
  const a = document.createElement('a');
  a.href = url.href;
  a.download = nome;
  document.body.appendChild(a);
  a.click();
  a.remove();
  return nome;
}

export async function estadoDoApp(): Promise<{
  conectado: boolean;
  endereco?: string;
}> {
  return JSON.parse(await invoke<string>('painel_estado'));
}

export async function ligarApp(endereco: string, chave: string) {
  try {
    return JSON.parse(await invoke<string>('painel_conectar', { endereco, chave }));
  } catch (e) {
    throw new ErroDoPainel(String(e));
  }
}

export const desligarApp = () => invoke('painel_desconectar');

/** Rascunho de exercício pela IA do app (também pela conta do plano). */
export async function iaDoApp(pedido: Record<string, unknown>) {
  const r = JSON.parse(
    await invoke<string>('painel_ia_exercicio', {
      pedido: JSON.stringify(pedido),
    }),
  );
  if (r.erro) throw new ErroDoPainel(r.erro.mensagem || 'a IA não respondeu');
  return r.rascunho as Rascunho;
}

// ===== tipos das respostas ===================================================

export interface ExercicioDoBanco {
  id: string;
  titulo: string;
  da_turma: boolean;
}

export interface Prova {
  id: number;
  titulo: string;
  inicio: number;
  fim: number;
  exercicios: string[];
  aleatoria: boolean;
  bloquear_colar: boolean;
  atividade?: string;
}

export interface Inicio {
  turma: { titulo: string; pasta: string };
  professor: string;
  exercicios: ExercicioDoBanco[];
  provas: Prova[];
  ia: { provedor: string; nome: string; modelo: string } | null;
  agora: number;
}

export interface Aluno {
  usuario: string;
  nome: string;
  visto: number | null;
}

export interface Celula {
  usuario: string;
  exercicio: string;
  nota: number | null;
  maximo: number | null;
  tentativas: number;
  ate_entregar: number | null;
  ultima: number | null;
  execucoes: number;
}

export interface Turma {
  alunos: Aluno[];
  /** `so_prova`: o exercício só apareceu como questão de prova, e as notas dele ficam na aba Provas. */
  exercicios: { id: string; titulo: string; so_prova?: boolean }[];
  celulas: Celula[];
}

export interface Caso {
  nome: string;
  oculto: boolean;
  passou: boolean;
  tolerado?: boolean;
  peso?: number;
  entrada: string;
  esperado: string;
  obtido: string;
  motivo: string;
  ms?: number;
}

export interface Entrega {
  id: number;
  exercicio: string;
  quando: number;
  codigo: string;
  nota: number;
  maximo: number;
  resumo: string;
  detalhes: {
    casos?: Caso[];
    diagnosticos?: string[];
    observacoes?: string[];
    erros?: { codigo: string; linha: number }[];
  } | null;
  enviada: boolean;
  prova: number | null;
}

export interface Evento {
  exercicio: string;
  quando: number;
  tipo: string;
  erro: string | null;
  linha: number | null;
}

export interface DoAluno {
  aluno: Aluno;
  entregas: Entrega[];
  eventos: Evento[];
}

export interface Travas {
  exercicio: { id: string; titulo: string };
  erros: {
    codigo: string;
    titulo: string;
    alunos: number;
    vezes: number;
    travados: { usuario: string; nome: string }[];
  }[];
  ocultos: { nome: string; falharam: number; entregas: number }[];
  linhas: { linha: number; alunos: number; vezes: number }[];
  codigo: string;
  dicas: { texto: string; quando: number; alunos: number; lidas: number }[];
}

export interface TesteDoRascunho {
  nome: string;
  entrada: string;
  saida: string;
  peso?: number;
  oculto: boolean;
}

export interface Rascunho {
  id?: string;
  titulo: string;
  nivel?: string;
  enunciado: string;
  arquivo_inicial: string;
  gabarito: string;
  funcoes_proibidas: string[];
  ia: string;
  testes: TesteDoRascunho[];
  editavel?: boolean;
  limite_tempo_ms?: number;
  limite_memoria_mb?: number;
  limite_passos?: number;
  desconto_funcao_proibida?: number;
  testes_gandr?: string;
}

export interface Validacao {
  ok: boolean;
  nota?: number;
  maximo?: number;
  casos?: Caso[];
  erros?: string[];
  avisos?: string[];
  erro?: string;
}

export interface LinhaDaProva {
  usuario: string;
  nome: string;
  notas: ({ nota: number; maximo: number } | null)[];
  total: number;
  comecou: number | null;
  terminou: number | null;
  colagens: number;
  saidas: number;
  semelhanca: number;
  parecido_com: string;
  suspeitas: string[];
}

export interface DetalheDaProva {
  prova: Prova;
  questoes: { id: string; titulo: string }[];
  alunos: LinhaDaProva[];
}

export interface Trecho {
  inicio_a: number;
  fim_a: number;
  inicio_b: number;
  fim_b: number;
  linha_a: number;
  ate_a: number;
  linha_b: number;
  ate_b: number;
  tokens: number;
}

export interface Par {
  a: { usuario: string; nome: string; codigo: string };
  b: { usuario: string; nome: string; codigo: string };
  semelhanca: number;
  /** As duas se parecem com a solução de referência tanto quanto uma com a outra. */
  como_gabarito: boolean;
  trechos: Trecho[];
}

// ===== livro de notas ========================================================

/** Uma atividade no livro de notas, com a média de quem tem nota nela (na escala da atividade). */
export interface AtividadeDoLivro {
  id: number;
  tipo: 'exercicio' | 'prova';
  titulo: string;
  abre: number | null;
  prazo: number | null;
  nota_maxima: number;
  peso: number;
  momento: 'antes' | 'no_prazo' | 'atrasada' | 'encerrada';
  media: number | null;
}

export interface AlunoDoLivro {
  conta: number;
  nome: string;
  email: string;
  matricula: string | null;
  media: number | null;
}

export interface CelulaDoLivro {
  /** A nota que vale: a dada à mão, se houver, senão a do corretor. */
  nota: number | null;
  calculada: number | null;
  manual: { nota: number; motivo: string; autor: string; quando: number } | null;
  tentativas: number;
  ultima: number | null;
  /** A entrega que deu a nota do corretor, para abrir no teste de mesa. */
  entrega: number | null;
}

export interface NotaAlterada {
  atividade: number;
  titulo: string;
  usuario: string;
  aluno: string;
  antes: number | null;
  depois: number | null;
  motivo: string;
  autor: string;
  quando: number;
}

/** `GET notas`: alunos nas linhas, atividades nas colunas. */
export interface LivroDeNotas {
  atividades: AtividadeDoLivro[];
  alunos: AlunoDoLivro[];
  celulas: CelulaDoLivro[][];
  media: number | null;
  agora: number;
  alteracoes: NotaAlterada[];
}

/** `GET entrega?id=N`: uma entrega com o código. */
export interface EntregaDoLivro {
  id: number;
  usuario: string;
  exercicio: string;
  quando: number;
  codigo: string;
  nota: number | null;
  maximo: number | null;
  resumo: string | null;
  atividade: number | null;
}
