// O editor aberto pelo Moodle (LTI 1.3): o que o aluno faz vira dado para o painel do professor
// (execuções, erros com o código e a linha), as dicas do professor chegam aqui, e a prova roda com
// janela de horário, questões em ordem sorteada, colar desligado e entrega automática no fim.
import { definir, ler, type ProvaDoAluno } from './estado';
import { bloquearAprender } from './aprender/estado';
import { ligarModoProva } from './ia';
import { recordar, lembrar } from './util';
import * as ed from './editor/editor';

const parametros = new URLSearchParams(location.search);
export const sessaoLti = parametros.get('lti');
const enderecoDaProva = parametros.get('prova');

let aviso: (texto: string, ms?: number) => void = () => {};
let abrir: (dados: unknown, origem: string) => void = () => {};
let chaveAtual: () => string | null = () => null;
let salvar: () => void = () => {};

/** O controle passa as funções do editor que este módulo usa (assim os dois não se importam em círculo). */
export function ligarLti(f: { aviso: typeof aviso; abrir: typeof abrir; chaveAtual: typeof chaveAtual; salvar: typeof salvar }) {
  aviso = f.aviso;
  abrir = f.abrir;
  chaveAtual = f.chaveAtual;
  salvar = f.salvar;
}

/** O endereço de uma rota do servidor LTI para esta sessão (na prova, com a questão aberta). */
export function urlLti(rota: string, questao: string | null | undefined = ler().prova?.atual) {
  const url = new URL(`../lti/${rota}`, location.href);
  url.searchParams.set('sessao', sessaoLti || '');
  if (questao) url.searchParams.set('questao', questao);
  return url.href;
}

// ===== eventos ===================================================================================

type TipoEvento = 'execucao' | 'teste' | 'erro' | 'colagem' | 'saida';

/** Conta um evento para o painel. Falhas não atrapalham o aluno: o evento só se perde. */
export function registrar(tipo: TipoEvento, erro?: string, linha?: number) {
  if (!sessaoLti || !ler().exercicio) return;
  const prova = ler().prova;
  if (prova && prova.situacao !== 'aberta') return;
  const corpo: Record<string, unknown> = { tipo };
  if (erro) corpo.erro = erro;
  if (linha) corpo.linha = linha;
  void fetch(urlLti('evento'), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(corpo), keepalive: true }).catch(() => {});
}

interface Diag {
  codigo?: string;
  linha?: number;
  severidade?: string;
}

/** Depois de Executar: o erro que parou o programa (ou o primeiro de compilação) com a linha. */
export function aposExecucao(r: { compilou?: boolean; erro?: Diag | null; diagnosticos?: Diag[] }) {
  if (!sessaoLti) return;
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
    const r = await fetch(urlLti('dicas'), { cache: 'no-store' });
    if (!r.ok) return;
    const novas = ((await r.json()).dicas || []).filter((d: { texto?: string }) => typeof d.texto === 'string' && d.texto.trim());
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
  if (!sessaoLti || dicasLigadas || ler().prova) return;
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
    return JSON.parse(recordar(`gandr.prova.${sessaoLti}`) || '{}');
  } catch {
    return {};
  }
}

function guardarChave(questao: string, chave: string) {
  lembrar(`gandr.prova.${sessaoLti}`, JSON.stringify({ ...chaves(), [questao]: chave }));
}

async function lerProva() {
  const url = new URL(enderecoDaProva!, location.href);
  if (url.origin !== location.origin) throw new Error('a prova precisa estar no mesmo site do editor');
  const r = await fetch(url.href, { cache: 'no-store' });
  const j = await r.json();
  if (!r.ok || j.erro) throw new Error(j.erro || `HTTP ${r.status}`);
  return j;
}

let terminarEm = 0;
let acompanhando = false;
let lendo = false;

/** Abre a prova do link (`?prova=...&lti=...`). Devolve verdadeiro quando abriu uma questão. */
export async function comecarProva(): Promise<boolean> {
  if (!enderecoDaProva || !sessaoLti) return false;
  if (lendo) return true;
  lendo = true;
  let j;
  try {
    j = await lerProva();
  } catch (e) {
    aviso(`Não consegui abrir a prova: ${(e as Error).message}`, 9000);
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
    const r = await fetch(urlLti('exercicio', id), { cache: 'no-store' });
    const j = await r.json();
    if (!r.ok || j.erro) throw new Error(j.erro || `HTTP ${r.status}`);
    mudarProva({ atual: id });
    abrir({ ...j, modo_prova: true }, urlLti('exercicio', id));
    const chave = chaveAtual();
    if (chave) guardarChave(id, chave);
  } catch (e) {
    aviso(`Não consegui abrir a questão: ${(e as Error).message}`, 7000);
  }
}

/** Marca a questão aberta como entregue (depois de uma entrega aceita). */
export function marcarEntregue(questao = ler().prova?.atual) {
  const p = ler().prova;
  if (!p || !questao) return;
  mudarProva({ questoes: p.questoes.map((q) => (q.id === questao ? { ...q, entregue: true } : q)) });
}

async function entregarQuestao(id: string, codigo: string) {
  const r = await fetch(urlLti('entregar', id), { method: 'POST', headers: { 'Content-Type': 'text/plain; charset=utf-8' }, body: codigo, keepalive: true });
  const j = await r.json().catch(() => ({}));
  if (!r.ok || j.erro) throw new Error(j.erro || `HTTP ${r.status}`);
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
    const codigo = q.id === p.atual ? ed.texto() : guardadas[q.id] ? recordar(guardadas[q.id]) : null;
    if (codigo === null || !codigo.trim()) continue;
    try {
      await entregarQuestao(q.id, codigo);
    } catch {
      falhas.push(q.titulo);
    }
  }
  try {
    await fetch(urlLti('prova/terminar', null), { method: 'POST', keepalive: true });
  } catch {
    // o fim do horário fecha a prova no servidor de qualquer jeito
  }
  mudarProva({ situacao: 'terminou', entregando: false });
  if (falhas.length) aviso(`Não consegui entregar: ${falhas.join(', ')}. Avise o professor.`, 12000);
  else aviso(automatico ? 'O tempo acabou e suas respostas foram entregues.' : 'Prova entregue.', 8000);
}
