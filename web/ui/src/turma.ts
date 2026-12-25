// O editor aberto numa atividade da turma (`index.html?atividade=ID`): a entrega vai para o servidor das
// turmas com a nota da atividade, o que o aluno faz vira dado para o painel do professor (execuções, erros
// com o código e a linha), as dicas do professor chegam aqui, e a prova roda com janela de horário,
// questões em ordem sorteada, colar desligado e entrega automática no fim. Vale a sessão da conta da
// tela de turmas (o cookie); todo POST leva o token que `GET /conta/api/eu` devolve.
import { definir, ler, type AtividadeAberta, type ProvaDoAluno } from './estado';
import { bloquearAprender } from './aprender/estado';
import { ligarModoProva } from './ia';
import { recordar, lembrar } from './util';
import { lerGuardado } from './guarda';
import * as ed from './editor/editor';

const parametros = new URLSearchParams(location.search);
/** O número da atividade do link, quando o editor abriu por uma. */
export const atividade = /^\d+$/.test(parametros.get('atividade') || '') ? parametros.get('atividade') : null;

let aviso: (texto: string, ms?: number) => void = () => {};
let abrir: (dados: unknown, origem: string) => void = () => {};
let chaveAtual: () => string | null = () => null;
let salvar: () => void = () => {};
let csrf = '';

/** O controle passa as funções do editor que este módulo usa (assim os dois não se importam em círculo). */
export function ligarTurma(f: { aviso: typeof aviso; abrir: typeof abrir; chaveAtual: typeof chaveAtual; salvar: typeof salvar }) {
  aviso = f.aviso;
  abrir = f.abrir;
  chaveAtual = f.chaveAtual;
  salvar = f.salvar;
}

/** O endereço de uma rota da atividade (na prova, com a questão aberta). */
export function urlAtividade(rota: string, questao: string | null | undefined = ler().prova?.atual) {
  const url = new URL(`/atividade/api/${rota}`, location.origin);
  url.searchParams.set('atividade', atividade || '');
  if (questao) url.searchParams.set('questao', questao);
  return url.href;
}

class ErroDoServidor extends Error {
  constructor(
    mensagem: string,
    readonly status: number,
  ) {
    super(mensagem);
  }
}

/** Um pedido à API da atividade, com a sessão da conta. */
async function pedir(rota: string, init: { metodo?: 'GET' | 'POST'; corpo?: string; tipo?: string; questao?: string | null; keepalive?: boolean } = {}) {
  const metodo = init.metodo || 'GET';
  const cabecalhos: Record<string, string> = {};
  if (metodo === 'POST') {
    cabecalhos['Content-Type'] = init.tipo || 'application/json';
    cabecalhos['X-Gandr-Csrf'] = csrf;
  }
  const r = await fetch(urlAtividade(rota, init.questao), {
    method: metodo,
    headers: cabecalhos,
    body: init.corpo,
    credentials: 'same-origin',
    cache: 'no-store',
    keepalive: init.keepalive,
  });
  const j = await r.json().catch(() => ({}));
  if (!r.ok || j.erro) throw new ErroDoServidor(j.erro || `o servidor respondeu ${r.status}`, r.status);
  return j;
}

/** A sessão da conta: sem ela, o aluno vai para a tela de turmas entrar. */
async function lerSessao(): Promise<boolean> {
  try {
    const r = await fetch('/conta/api/eu', { credentials: 'same-origin', cache: 'no-store' });
    if (r.status === 401) {
      location.href = 'turmas.html';
      return false;
    }
    const j = await r.json();
    if (!r.ok) throw new Error(j.erro || `o servidor respondeu ${r.status}`);
    csrf = j.csrf || '';
    return true;
  } catch (e) {
    aviso(`Não foi possível conectar ao servidor das turmas: ${(e as Error).message}`, 9000);
    return false;
  }
}

interface InfoDaAtividade {
  id: number;
  tipo: 'exercicio' | 'prova';
  titulo: string;
  prazo: number | null;
  nota_maxima: number;
  tentativas: number;
  aceita_atraso: boolean;
  desconto: number;
  papel: 'aluno' | 'professor';
  momento: AtividadeAberta['momento'];
  agora: number;
  turma: { id: string; titulo: string; arquivada: boolean };
  restantes?: number | null;
  situacao?: { tentativas: number; nota: number | null };
}

function guardarInfo(j: InfoDaAtividade) {
  definir({
    atividade: {
      id: j.id,
      tipo: j.tipo,
      titulo: j.titulo,
      turma: j.turma.titulo,
      turmaId: j.turma.id,
      professor: j.papel === 'professor',
      momento: j.momento,
      prazo: j.prazo,
      desvio: Number(j.agora) - Date.now() / 1000,
      notaMaxima: Number(j.nota_maxima),
      tentativas: j.tentativas,
      restantes: j.restantes ?? null,
      aceitaAtraso: j.aceita_atraso,
      desconto: j.desconto,
      melhor: j.situacao?.nota ?? null,
    },
  });
}

/**
 * Abre a atividade do link: o exercício ou a prova. Devolve verdadeiro quando abriu um exercício no
 * editor (antes do início da prova o aluno fica no editor de sempre, com a faixa da prova no topo).
 */
export async function abrirAtividade(): Promise<boolean> {
  if (!atividade || !(await lerSessao())) return false;
  let info: InfoDaAtividade;
  try {
    info = await pedir('info');
  } catch (e) {
    aviso(`Não foi possível abrir a atividade: ${(e as Error).message}`, 9000);
    return false;
  }
  guardarInfo(info);
  if (info.tipo === 'prova') return comecarProva();
  if (info.momento === 'antes' && info.papel !== 'professor') {
    aviso('A atividade ainda não abriu.', 8000);
    return false;
  }
  try {
    const j = await pedir('exercicio');
    abrir(j, urlAtividade('exercicio'));
    return true;
  } catch (e) {
    aviso(`Não foi possível abrir o exercício: ${(e as Error).message}`, 7000);
    return false;
  }
}

/** A resposta do servidor a uma entrega. */
export interface Correcao {
  nota: number;
  maximo: number;
  resumo?: string;
  mensagem: string;
  guardada: boolean;
  atrasada?: boolean;
  restantes?: number | null;
  melhor?: number | null;
  ocultos?: { passaram: number; total: number };
}

/** Entrega a resposta da tela na atividade (no exercício; a prova entrega pela faixa). */
export async function entregar(codigo: string): Promise<Correcao> {
  const j: Correcao = await pedir('entregar', { metodo: 'POST', tipo: 'text/plain; charset=utf-8', corpo: codigo });
  const a = ler().atividade;
  if (a && j.guardada) {
    definir({
      atividade: {
        ...a,
        restantes: j.restantes ?? null,
        melhor: j.melhor ?? a.melhor,
      },
    });
  }
  return j;
}

// ===== eventos ===================================================================================

type TipoEvento = 'execucao' | 'teste' | 'erro' | 'colagem' | 'saida';

/** Conta um evento para o painel. Falhas não atrapalham o aluno: o evento só se perde. */
export function registrar(tipo: TipoEvento, erro?: string, linha?: number) {
  if (!atividade || ler().atividade?.professor || !ler().exercicio) return;
  const prova = ler().prova;
  if (prova && prova.situacao !== 'aberta') return;
  const corpo: Record<string, unknown> = { tipo };
  if (erro) corpo.erro = erro;
  if (linha) corpo.linha = linha;
  void pedir('evento', { metodo: 'POST', corpo: JSON.stringify(corpo), keepalive: true }).catch(() => {});
}

interface Diag {
  codigo?: string;
  linha?: number;
  severidade?: string;
}

/** Depois de Executar: o erro que parou o programa (ou o primeiro de compilação) com a linha. */
export function aposExecucao(r: { compilou?: boolean; erro?: Diag | null; diagnosticos?: Diag[] }) {
  if (!atividade) return;
  if (!r.compilou) {
    const d = (r.diagnosticos || []).find((x) => x.severidade === 'erro' && /^E\d{4}$/.test(x.codigo || ''));
    if (d) return registrar('erro', d.codigo, d.linha);
  } else if (r.erro && /^E\d{4}$/.test(r.erro.codigo || '')) {
    const d = (r.diagnosticos || []).find((x) => x.codigo === r.erro!.codigo && x.linha);
    return registrar('erro', r.erro.codigo, r.erro.linha || d?.linha);
  }
  registrar('execucao');
}

// ===== dicas do professor ========================================================================

let dicasLigadas = false;

async function buscarDicas() {
  if (!ler().exercicio || document.visibilityState === 'hidden') return;
  try {
    const j = await pedir('dicas');
    const novas = (j.dicas || []).filter((d: { texto?: string }) => typeof d.texto === 'string' && d.texto.trim());
    if (!novas.length) return;
    definir((s) => ({ exDicas: [...s.exDicas, ...novas] }));
    aviso(
      novas.length === 1 ? 'O professor mandou uma dica. Ela está na aba Exercício.' : `O professor mandou ${novas.length} dicas. Elas estão na aba Exercício.`,
      8000,
    );
  } catch {
    // sem conexão: tenta de novo na próxima volta
  }
}

/** Procura dicas novas a cada 30 s e quando o aluno volta para a aba. */
export function acompanharDicas() {
  if (!atividade || dicasLigadas || ler().prova || ler().atividade?.professor) return;
  dicasLigadas = true;
  void buscarDicas();
  window.setInterval(() => void buscarDicas(), 30_000);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') void buscarDicas();
  });
}

// ===== prova =====================================================================================

const agoraNoServidor = (p: Pick<ProvaDoAluno, 'desvio'>) => Date.now() / 1000 + p.desvio;
const mudarProva = (m: Partial<ProvaDoAluno>) => definir((s) => (s.prova ? { prova: { ...s.prova, ...m } } : {}));

/** As chaves (no armazenamento do navegador) das respostas de cada questão já aberta. */
function chaves(): Record<string, string> {
  try {
    return JSON.parse(recordar(`gandr.prova.${atividade}`) || '{}');
  } catch {
    return {};
  }
}

function guardarChave(questao: string, chave: string) {
  lembrar(`gandr.prova.${atividade}`, JSON.stringify({ ...chaves(), [questao]: chave }));
}

let terminarEm = 0;
let acompanhando = false;
let lendo = false;

/** Abre a prova da atividade. Devolve verdadeiro quando abriu uma questão. */
async function comecarProva(): Promise<boolean> {
  if (!atividade) return false;
  if (lendo) return true;
  lendo = true;
  let j;
  try {
    j = await pedir('prova');
  } catch (e) {
    aviso(`Não foi possível abrir a prova: ${(e as Error).message}`, 9000);
    return false;
  } finally {
    lendo = false;
  }
  ligarModoProva(j.titulo);
  bloquearAprender(true);
  const desvio = Number(j.agora) - Date.now() / 1000;
  const situacao: ProvaDoAluno['situacao'] = j.terminou || (!j.aberta && Number(j.agora) > Number(j.fim)) ? 'terminou' : j.aberta ? 'aberta' : 'espera';
  const antiga = ler().prova;
  definir({
    prova: {
      titulo: j.titulo,
      inicio: Number(j.inicio),
      fim: Number(j.fim),
      desvio,
      bloquearColar: !!j.bloquear_colar,
      situacao,
      questoes: (j.questoes || []).map((q: { id: string; titulo: string }) => ({
        id: q.id,
        titulo: q.titulo,
        entregue: !!antiga?.questoes.find((a) => a.id === q.id)?.entregue,
      })),
      atual: antiga?.atual || null,
      entregando: false,
    },
  });
  acompanhar();
  if (situacao === 'aberta' && !ler().prova!.atual && ler().prova!.questoes.length) await abrirQuestao(ler().prova!.questoes[0].id);
  // antes do início e depois do fim o aluno fica no editor de sempre, com a faixa da prova no topo
  return !!ler().exercicio;
}

/** O relógio da prova: abre na hora do início e entrega sozinha no fim. */
function acompanhar() {
  if (acompanhando) return;
  acompanhando = true;
  window.setInterval(() => {
    const p = ler().prova;
    if (!p) return;
    const agora = agoraNoServidor(p);
    if (p.situacao === 'espera' && agora >= p.inicio) void comecarProva();
    // dez segundos de folga para a entrega chegar antes do fim (o servidor aceita até um minuto depois)
    if (p.situacao === 'aberta' && agora >= p.fim - 10 && !terminarEm) {
      terminarEm = Date.now();
      void terminarProva(true);
    }
  }, 1000);
  document.addEventListener(
    'paste',
    (e) => {
      if (ler().prova?.situacao !== 'aberta' || !ler().prova?.bloquearColar) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      registrar('colagem');
      aviso('Colar está desligado nesta prova.', 4000);
    },
    true,
  );
  document.addEventListener(
    'drop',
    (e) => {
      if (ler().prova?.situacao !== 'aberta' || !ler().prova?.bloquearColar) return;
      e.preventDefault();
      e.stopImmediatePropagation();
    },
    true,
  );
  let ultimaSaida = 0;
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState !== 'hidden' || ler().prova?.situacao !== 'aberta') return;
    if (Date.now() - ultimaSaida < 30_000) return;
    ultimaSaida = Date.now();
    registrar('saida');
  });
}

/** Troca de questão: a resposta da anterior fica guardada no navegador. */
export async function abrirQuestao(id: string) {
  const p = ler().prova;
  if (!p || p.situacao !== 'aberta' || p.atual === id) return;
  salvar();
  try {
    const j = await pedir('exercicio', { questao: id });
    mudarProva({ atual: id });
    abrir({ ...j, modo_prova: true }, urlAtividade('exercicio', id));
    const chave = chaveAtual();
    if (chave) guardarChave(id, chave);
  } catch (e) {
    aviso(`Não foi possível abrir a questão: ${(e as Error).message}`, 7000);
  }
}

/** Marca a questão aberta como entregue (depois de uma entrega aceita). */
export function marcarEntregue(questao = ler().prova?.atual) {
  const p = ler().prova;
  if (!p || !questao) return;
  mudarProva({ questoes: p.questoes.map((q) => (q.id === questao ? { ...q, entregue: true } : q)) });
}

async function entregarQuestao(id: string, codigo: string) {
  await pedir('entregar', { metodo: 'POST', tipo: 'text/plain; charset=utf-8', corpo: codigo, questao: id, keepalive: true });
  marcarEntregue(id);
}

/**
 * Termina a prova: entrega a resposta de cada questão aberta (a da tela e as guardadas no navegador) e
 * avisa o servidor. No fim do horário isso acontece sozinho.
 */
export async function terminarProva(automatico = false) {
  const p = ler().prova;
  if (!p || p.situacao !== 'aberta' || p.entregando) return;
  salvar();
  mudarProva({ entregando: true });
  const guardadas = chaves();
  const falhas: string[] = [];
  for (const q of p.questoes) {
    const codigo = q.id === p.atual ? ed.texto() : guardadas[q.id] ? lerGuardado(guardadas[q.id]) : null;
    if (codigo === null || !codigo.trim()) continue;
    try {
      await entregarQuestao(q.id, codigo);
    } catch {
      falhas.push(q.titulo);
    }
  }
  try {
    await pedir('prova/terminar', { metodo: 'POST', corpo: '{}', questao: null, keepalive: true });
  } catch {
    // o fim do horário fecha a prova no servidor de qualquer jeito
  }
  mudarProva({ situacao: 'terminou', entregando: false });
  if (falhas.length) aviso(`Não foi possível entregar: ${falhas.join(', ')}. Avise o professor.`, 12000);
  else aviso(automatico ? 'O tempo acabou e suas respostas foram entregues.' : 'Prova entregue.', 8000);
}
