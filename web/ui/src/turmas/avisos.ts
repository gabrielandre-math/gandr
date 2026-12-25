// Tipos e chamadas das notificações, preferências, mensagens e do e-mail do
// servidor. Tudo passa pela API da conta (/conta/api/...).
import { conta } from './api';

export interface Notificacao {
  id: number;
  tipo: string;
  turma: string | null;
  turma_titulo: string | null;
  titulo: string;
  texto: string;
  link: string;
  autor: string | null;
  criada: number;
  lida: number | null;
  arquivada: number | null;
  quantos: number;
  essencial: boolean;
  precisa: boolean;
}

export interface ListaDeNotificacoes {
  itens: Notificacao[];
  nao_lidas: number;
  precisa: number;
  em_prova: boolean;
  ultima: number;
}

export type Aba = 'precisa' | 'tudo' | 'arquivadas';

export function notificacoes(aba: Aba, filtros: { turma?: string; tipo?: string; naoLidas?: boolean } = {}) {
  const q = new URLSearchParams({ aba });
  if (filtros.turma) q.set('turma', filtros.turma);
  if (filtros.tipo) q.set('tipo', filtros.tipo);
  if (filtros.naoLidas) q.set('nao_lidas', '1');
  return conta<ListaDeNotificacoes>('GET', `notificacoes?${q}`);
}

export const lerNotificacoes = (ids: number[], lida = true) => conta<{ mudaram: number }>('POST', 'notificacoes/ler', { ids, lida });
export const arquivarNotificacoes = (ids: number[], arquivada = true, lidas = false) =>
  conta<{ ids: number[] }>('POST', 'notificacoes/arquivar', { ids, arquivada, lidas });

export interface TipoDeAviso {
  id: string;
  nome: string;
  padrao: string;
  canal: string;
  essencial: boolean;
  porque: string;
}

export interface Preferencias {
  descanso_de: number;
  descanso_ate: number;
  descanso_ligado: boolean;
  resumo_hora: number;
  email_sempre: boolean;
  silenciadas: string[];
  tipos: TipoDeAviso[];
  por_turma: Record<string, string>;
  turmas: { id: string; titulo: string }[];
  email_ligado: boolean;
}

export const CANAIS: { id: string; rotulo: string; nota: string }[] = [
  { id: 'tudo', rotulo: 'Gandr e e-mail', nota: 'Aparece aqui e, se ficar sem ler por 10 minutos, vai por e-mail.' },
  { id: 'plataforma', rotulo: 'Só no Gandr', nota: 'Aparece no sino, sem e-mail.' },
  { id: 'resumo', rotulo: 'Resumo do dia', nota: 'Um e-mail só, no horário do resumo, com tudo junto.' },
  { id: 'nada', rotulo: 'Não avisar', nota: 'Não aparece em lugar nenhum.' },
];

// ----- mensagens --------------------------------------------------------------------------

export type Pedaco =
  | { t: 'texto'; v: string; b?: boolean; i?: boolean }
  | { t: 'link'; v: string; href: string }
  | { t: 'campo'; nome: string; reserva: string };

export type Bloco = { t: 'p'; c: Pedaco[] } | { t: 'lista'; itens: Pedaco[][] } | { t: 'codigo'; texto: string };

export interface Destino {
  tipo: string;
  valor?: number;
  codigo?: string;
  contas?: number[];
  tirados?: number[];
}

export interface Mensagem {
  id: number;
  turma: string;
  autor: number;
  autor_nome: string;
  tipo: 'aviso' | 'mensagem' | 'retorno' | 'conversa';
  assunto: string;
  pre: string;
  corpo: Bloco[];
  destino: Destino;
  atividade: number | null;
  estado: 'rascunho' | 'agendada' | 'enviando' | 'enviada' | 'cancelada';
  sai: number | null;
  criada: number;
  atualizada: number;
  enviada: number | null;
  fixada: boolean;
  entrega: number | null;
  nota_no_email: boolean;
  responder: boolean;
  resumo: string;
  regra?: string | null;
  para?: number;
  lidas?: number;
  falhas?: number;
  respostas?: number;
}

export interface Destinatario {
  conta: number;
  nome: string;
  email: string;
  sem_email: boolean;
}

export interface Acompanhado {
  conta: number;
  nome: string;
  email: string;
  lida: number | null;
  estado: 'faltou_dado' | 'sem_email' | 'so_plataforma' | 'enviado' | 'lido_antes' | 'falhou' | 'nova_tentativa' | 'na_fila';
  falta: string | null;
  quando: number | null;
  erro: string | null;
  respostas: number;
}

export interface Resposta {
  id: number;
  autor: number;
  nome: string;
  texto: string;
  criada: number;
}

export interface Modelo {
  id: string | number;
  nome: string;
  assunto: string;
  corpo: Bloco[];
  pronto: boolean;
  da_turma: boolean;
}

export interface Regra {
  id: string;
  nome: string;
  quando: string;
  ligada: boolean;
  assunto: string;
  corpo: Bloco[];
  enviadas: number;
  ultima: number | null;
}

export interface Previa {
  aluno: Destinatario;
  total: number;
  faltam: { conta: number; nome: string; campos: string }[];
  remetente: string;
  endereco_remetente: string;
  assunto?: string;
  pre?: string;
  html?: string;
  texto?: string;
  falta?: string;
}

export const SITUACOES: { id: string; rotulo: string; atividade: boolean; valor?: 'nota' | 'dias' }[] = [
  { id: 'turma', rotulo: 'Turma toda', atividade: false },
  { id: 'nao_entregou', rotulo: 'Não entregou', atividade: true },
  { id: 'atrasado', rotulo: 'Entregou atrasado', atividade: true },
  { id: 'sem_nota', rotulo: 'Ainda sem nota', atividade: true },
  { id: 'nota_abaixo', rotulo: 'Nota abaixo de', atividade: true, valor: 'nota' },
  { id: 'nota_acima', rotulo: 'Nota acima de', atividade: true, valor: 'nota' },
  { id: 'nao_abriu', rotulo: 'Não abriu a atividade', atividade: true },
  { id: 'tentativas', rotulo: 'Usou todas as tentativas', atividade: true },
  { id: 'sem_abrir', rotulo: 'Não abre o Gandr há', atividade: false, valor: 'dias' },
  { id: 'escolhidos', rotulo: 'Alunos escolhidos', atividade: false },
];

export const CAMPOS: { id: string; nome: string; exemplo: string }[] = [
  { id: 'primeiro_nome', nome: 'Primeiro nome', exemplo: 'Ana' },
  { id: 'nome', nome: 'Nome completo', exemplo: 'Ana Souza' },
  { id: 'turma', nome: 'Turma', exemplo: 'Algoritmos I' },
  { id: 'atividade', nome: 'Atividade', exemplo: 'Lista 2' },
  { id: 'prazo', nome: 'Prazo', exemplo: 'sexta, 28/12 às 22:49' },
  { id: 'link', nome: 'Link da atividade', exemplo: 'link' },
  { id: 'professor', nome: 'Professor', exemplo: 'Gabriel André' },
  { id: 'dias_sem_abrir', nome: 'Dias sem abrir', exemplo: '9' },
  { id: 'ultimo_erro', nome: 'Último erro', exemplo: 'E3002' },
  { id: 'tentativas', nome: 'Tentativas usadas', exemplo: '3' },
  { id: 'nota', nome: 'Nota', exemplo: '8,5' },
];

export const nomeDoCampo = (id: string) => CAMPOS.find((c) => c.id === id)?.nome ?? id;

/** O assunto com os campos escritos por extenso: "{atividade}" vira "[Atividade]". */
export const assuntoLegivel = (a: string, campos?: Record<string, string>) => a.replace(/\{(\w+)\}/g, (x, c: string) => campos?.[c] ?? (CAMPOS.some((k) => k.id === c) ? `[${nomeDoCampo(c)}]` : x));

/** O texto puro de um corpo, para resumo e contagem. Com `campos`, cada campo
 *  vira o valor de quem lê (ou o texto de reserva). */
export function textoDoCorpo(corpo: Bloco[], campos?: Record<string, string>) {
  const ped = (l: Pedaco[]) =>
    l.map((p) => (p.t === 'campo' ? (campos ? (p.nome === 'link' ? '' : campos[p.nome] ?? p.reserva) : `[${nomeDoCampo(p.nome)}]`) : p.v)).join('');
  return corpo
    .map((b) => (b.t === 'p' ? ped(b.c) : b.t === 'lista' ? b.itens.map(ped).join('\n') : b.texto))
    .join('\n')
    .trim();
}

/** Ações do professor nas mensagens da turma. */
export const acaoDaTurma = <T = any>(turma: string, acao: string, corpo: unknown) => conta<T>('POST', `turmas/${encodeURIComponent(turma)}/${acao}`, corpo);

export interface EmailDaTela {
  origem: 'toml' | 'tela' | 'nenhum';
  ligado: boolean;
  pasta_de_teste: string;
  situacao: { pendentes: number; falhas: number; enviados: number; ultimo_erro: string | null } | null;
  modo?: 'smtp' | 'arquivo';
  servidor?: string | null;
  porta?: number | null;
  seguranca?: string | null;
  usuario?: string | null;
  remetente?: string;
  responder_para?: string | null;
  ritmo?: number;
  senha_gravada?: number | null;
  atualizado?: number | null;
  por?: string | null;
}

/** "agora", "há 5 min", "ontem às 14:20", "12/12 às 09:10". */
export function haQuanto(s: number, agora = Date.now() / 1000) {
  const d = agora - s;
  if (d < 45) return 'agora';
  if (d < 3600) return `há ${Math.max(1, Math.round(d / 60))} min`;
  const data = new Date(s * 1000);
  const hoje = new Date();
  const hora = data.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
  if (data.toDateString() === hoje.toDateString()) return `hoje às ${hora}`;
  const ontem = new Date(hoje);
  ontem.setDate(hoje.getDate() - 1);
  if (data.toDateString() === ontem.toDateString()) return `ontem às ${hora}`;
  return `${data.toLocaleDateString('pt-BR', { day: '2-digit', month: '2-digit' })} às ${hora}`;
}

/** Em que grupo a notificação cai: hoje, ontem, nesta semana ou antes. */
export function grupoDoDia(s: number) {
  const data = new Date(s * 1000);
  const hoje = new Date();
  hoje.setHours(0, 0, 0, 0);
  const dia = 86_400_000;
  if (data.getTime() >= hoje.getTime()) return 'Hoje';
  if (data.getTime() >= hoje.getTime() - dia) return 'Ontem';
  if (data.getTime() >= hoje.getTime() - 6 * dia) return 'Nesta semana';
  return 'Antes';
}
