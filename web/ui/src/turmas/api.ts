// A API das contas (`/conta/api/...`). A sessão vai num cookie HttpOnly que
// esta página não lê; os POSTs com sessão levam o token anti-CSRF.

import type { Aparencia } from './Capa';

export interface Conta {
  id: number;
  nome: string;
  email: string;
  papel: 'professor' | 'aluno';
}

export interface Sessao {
  conta: Conta;
  csrf: string;
  /** A minha foto, se houver, e se os colegas podem vê-la. */
  foto?: string | null;
  foto_colegas?: boolean;
  /** `GET eu`: o nome da instituição (ou do servidor) e se há termos novos para aceitar. */
  instituicao?: string;
  termos_pendentes?: boolean;
  /** A conta ainda não aceitou nenhuma versão dos termos. */
  termos_nunca?: boolean;
}

/** `GET servidor`: o que a tela de entrada precisa saber antes da conta. */
export interface InfoDoServidor {
  nome: string;
  /** Se o servidor manda e-mail (convites, senha nova, avisos de prazo). */
  email: boolean;
  termos_versao: string;
  contato: string | null;
}

/** `GET termos`: os termos de uso e a política de privacidade em texto. */
export interface Termos {
  versao: string;
  termos: string;
  politica: string;
  contato: string | null;
}

export interface Convite {
  papel: string;
  convidado_por: string;
  expira: number;
  /** Convite de turma: a turma em que a pessoa entra. */
  turma: string | null;
  turma_titulo: string | null;
  /** Convite da lista de alunos: o e-mail e o nome da lista. */
  email: string | null;
  nome: string | null;
}

export interface Turma {
  id: string;
  titulo: string;
  disciplina: string | null;
  periodo: string | null;
  criada: number;
  arquivada: number | null;
  /** Logo, capa e cor da turma (nas listas, na turma e na tela de entrada). */
  aparencia?: Aparencia;
}

/** Uma linha de `GET turmas`. */
export interface TurmaDaConta extends Turma {
  papel: 'professor' | 'aluno';
  alunos: number;
}

export interface Membro {
  conta: number;
  nome: string;
  email: string;
  papel: 'professor' | 'aluno';
  matricula: string | null;
  visto: number;
}

export interface CodigoDaTurma {
  codigo: string;
  expira: number;
  ativo: boolean;
  link: string;
}

export interface ConviteDaTurma {
  papel: 'professor' | 'aluno';
  email: string | null;
  nome: string | null;
  matricula: string | null;
  criado: number;
  expira: number;
}

export interface ChaveDoApp {
  id: string;
  criada: number;
}

/** O que o aluno já fez numa atividade. */
export interface SituacaoNaAtividade {
  tentativas: number;
  nota: number | null;
  ultima: number | null;
  terminou: boolean;
}

/** Uma atividade da turma: um exercício com prazo ou uma prova. */
export interface Atividade {
  id: number;
  tipo: 'exercicio' | 'prova';
  titulo: string;
  abre: number | null;
  prazo: number | null;
  nota_maxima: number;
  /** 0 é sem limite. */
  tentativas: number;
  aceita_atraso: boolean;
  /** Desconto da entrega atrasada, em porcentagem. */
  desconto: number;
  /** Peso na média da turma; 0 deixa a atividade fora da média. */
  peso: number;
  criada: number;
  exercicio: string | null;
  prova: number | null;
  momento: 'antes' | 'no_prazo' | 'atrasada' | 'encerrada';
  titulo_do_exercicio?: string;
  questoes?: number;
  /** Só para o aluno. */
  restantes?: number | null;
  situacao?: SituacaoNaAtividade;
}

/** `GET turmas/{id}/catalogo`: os exercícios que a turma pode usar. */
export interface Catalogo {
  exercicios: { id: string; titulo: string; da_turma: boolean }[];
  pasta: string;
}

/** `GET turmas/{id}`: o professor recebe tudo, o aluno só o básico. */
export interface DetalhesDaTurma extends Turma {
  papel: 'professor' | 'aluno';
  atividades: Atividade[];
  /** A hora do servidor, em segundos. */
  agora: number;
  membros?: Membro[];
  codigo?: CodigoDaTurma | null;
  convites?: ConviteDaTurma[];
  chaves?: ChaveDoApp[];
  professores?: string[];
  alunos?: number;
  matricula?: string | null;
  /** As fotos que quem pede pode ver, por conta. */
  fotos?: Record<string, string>;
  minha_foto?: { endereco: string | null; colegas_veem: boolean };
}

/** `GET turma/codigo`: a turma de um código de entrada. */
export interface TurmaDoCodigo {
  turma: Turma;
  professor: string;
  conta: Conta | null;
}

/** Uma chamada à turma com a rota relativa a ela (`atividades`, `alunos/senha`...).
 *  Na página de turmas vai para `turmas/{id}/...`; no painel, para a API do painel. */
export type ChamarTurma = <T = unknown>(metodo: 'GET' | 'POST', rota: string, corpo?: unknown) => Promise<T>;

/** Uma linha de `GET turmas/{id}/minhas`: a nota do aluno numa atividade. */
export interface MinhaNota {
  atividade: number;
  titulo: string;
  tipo: 'exercicio' | 'prova';
  nota_maxima: number;
  peso: number;
  prazo: number | null;
  momento: Atividade['momento'];
  nota: number | null;
  calculada: number | null;
  /** Quando o professor mudou a nota à mão, o motivo que ele escreveu. */
  motivo: string | null;
  tentativas: number;
  na_media: boolean;
}

export interface MinhaEntrega {
  id: number;
  exercicio: string;
  titulo_do_exercicio: string;
  quando: number;
  nota: number | null;
  maximo: number | null;
  resumo: string | null;
  atividade: number | null;
  nota_final: number | null;
  /** O título e a nota máxima da atividade, quando a entrega foi por uma. */
  titulo: string | null;
  nota_maxima: number | null;
  prova: number | null;
}

export interface DicaRecebida {
  id: number;
  exercicio: string;
  texto: string;
  autor: string;
  quando: number;
  lida: number | null;
}

/** `GET turmas/{id}/minhas`. */
export interface MinhasNotas {
  media: number | null;
  notas: MinhaNota[];
  entregas: MinhaEntrega[];
  dicas: DicaRecebida[];
}

/** `GET turmas/{id}/entregas/{n}`: a entrega com o código. */
export interface EntregaComCodigo {
  id: number;
  exercicio: string;
  quando: number;
  codigo: string;
  nota: number | null;
  maximo: number | null;
  resumo: string | null;
  atividade: number | null;
}

/** Uma linha de `GET prazos`. */
export interface Prazo extends Atividade {
  turma: string;
  turma_titulo: string;
}

export interface Importacao {
  pessoas: { linha: number; nome: string; email: string; situacao: 'convite' | 'entrou' | 'ja_estava'; link: string | null; enviado?: boolean }[];
  erros: { linha: number; erro: string }[];
}

export interface LinkDeSenha {
  nome: string;
  email: string;
  motivo: 'primeiro' | 'redefinir';
  expira: number;
}

export interface ConviteAberto {
  papel: string;
  criado: number;
  expira: number;
}

export class ErroDaConta extends Error {
  constructor(
    mensagem: string,
    readonly status: number,
  ) {
    super(mensagem);
  }
}

let csrf = '';

export async function conta<T>(metodo: 'GET' | 'POST', rota: string, corpo?: unknown): Promise<T> {
  const cabecalhos: Record<string, string> = {};
  if (metodo === 'POST') {
    cabecalhos['Content-Type'] = 'application/json';
    // numa página que ainda não pediu `eu` (o painel, por exemplo), busca o token antes
    if (!csrf && rota !== 'entrar' && !rota.startsWith('senha/') && rota !== 'turma/criar-conta' && rota !== 'convite/aceitar')
      await fetch('/conta/api/eu', { credentials: 'same-origin', cache: 'no-store' })
        .then((r) => (r.ok ? r.json() : null))
        .then((j) => {
          if (j && typeof j.csrf === 'string') csrf = j.csrf;
        })
        .catch(() => {});
    if (csrf) cabecalhos['X-Gandr-Csrf'] = csrf;
  }
  let r: Response;
  try {
    r = await fetch(`/conta/api/${rota}`, {
      method: metodo,
      headers: cabecalhos,
      credentials: 'same-origin',
      body: metodo === 'POST' ? JSON.stringify(corpo ?? {}) : undefined,
    });
  } catch {
    throw new ErroDaConta('Sem conexão com o servidor. Confira a internet e tente de novo.', 0);
  }
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new ErroDaConta(j.erro || `O servidor respondeu ${r.status}.`, r.status);
  if (typeof j.csrf === 'string') csrf = j.csrf;
  return j as T;
}

let servidor: Promise<InfoDoServidor> | null = null;

/** `GET servidor`, pedido uma vez só por página. Sem resposta, vale como
 *  servidor sem e-mail. */
export function infoDoServidor(): Promise<InfoDoServidor> {
  servidor ??= conta<InfoDoServidor>('GET', 'servidor').catch(() => ({ nome: '', email: false, termos_versao: '', contato: null }));
  return servidor;
}

export const esquecerSessao = () => {
  csrf = '';
};

export type TipoDeLink = 'senha' | 'convite' | 'turma';

/** O código do link (`#senha=...`, `#convite=...` ou `#turma=...`), tirado do
 *  endereço para não ficar no histórico nem ir parar numa captura de tela. */
export function codigoDoLink(): { tipo: TipoDeLink; codigo: string } | null {
  const h = new URLSearchParams(location.hash.slice(1));
  for (const tipo of ['senha', 'convite', 'turma'] as const) {
    const codigo = h.get(tipo);
    if (codigo) {
      history.replaceState(null, '', location.pathname + location.search);
      return { tipo, codigo };
    }
  }
  return null;
}

/** O código de entrada como o aluno digita: maiúsculas, sem espaço nem traço. */
export const limparCodigo = (t: string) =>
  t
    .toUpperCase()
    .replace(/[^A-Z0-9]/g, '')
    .slice(0, 6);

export const data = (s: number) => new Date(s * 1000).toLocaleDateString('pt-BR', { day: '2-digit', month: 'long' });
export const dataHora = (s: number) => new Date(s * 1000).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' });
