// O editor no navegador usando as contas de IA pelo Gandr aberto neste computador. Quem faz o login, guarda a conta e
// envia o pedido é o app (desktop/src-tauri/src/navegador.rs); aqui chegam só o estado da conta e a resposta. A chave
// guardada nesta página serve apenas para o Gandr reconhecer este navegador, e só depois de a pessoa permitir na janela dele.
import { create } from 'zustand';
import { NATIVO } from './nativo';
import { lembrar, recordar } from './util';

const PORTAS = [47821, 47822, 47823];
const CHAVE = 'gandr.computador';

export type EstadoDaPonte =
  | 'parada'
  | 'procurando'
  /** Ninguém respondeu: o Gandr não está aberto, ou é uma versão sem esta parte. */
  | 'fechado'
  /** A pessoa, ou uma regra do navegador, não deixou a página falar com este computador. */
  | 'bloqueado'
  /** A pergunta está na janela do Gandr. */
  | 'perguntando'
  | 'recusado'
  | 'prova'
  | 'ligada';

export const usePonte = create<{ estado: EstadoDaPonte; codigo: string }>(() => ({ estado: 'parada', codigo: '' }));
export const ponteLigada = () => usePonte.getState().estado === 'ligada';
export const temPermissao = () => !NATIVO && !!recordar(CHAVE);

/** O Safari recusa qualquer chamada de uma página https a este computador. */
export const SEM_PONTE = !NATIVO && location.protocol === 'https:' && /Safari\//.test(navigator.userAgent) && !/Chrom(e|ium)\/|Edg\//.test(navigator.userAgent);

interface Erro {
  erro: { codigo: string; mensagem: string };
}
const erro = (codigo: string, mensagem: string): Erro => ({ erro: { codigo, mensagem } });
const FECHADO = () => erro('gandr_fechado', 'O Gandr não está aberto neste computador. Abra o app e tente de novo.');

let porta = 0;

async function chamarPorta<T>(p: number, metodo: 'GET' | 'POST', caminho: string, corpo?: unknown, sinal?: AbortSignal): Promise<{ status: number; dados: T & Partial<Erro> }> {
  const chave = recordar(CHAVE);
  const r = await fetch(`http://127.0.0.1:${p}${caminho}`, {
    method: metodo,
    headers: chave ? { authorization: `Bearer ${chave}` } : {},
    body: metodo === 'POST' ? JSON.stringify(corpo ?? {}) : undefined,
    signal: sinal,
    credentials: 'omit',
    // o Chrome pede para dizer que o destino é este computador; os outros ignoram
    ...({ targetAddressSpace: 'loopback' } as RequestInit),
  });
  return { status: r.status, dados: await r.json() };
}

/** `granted`, `prompt` ou `denied`; vazio no navegador que não tem essa permissão. */
async function permissao(): Promise<string> {
  try {
    return (await navigator.permissions.query({ name: 'loopback-network' as PermissionName })).state;
  } catch {
    return '';
  }
}

/** Acha a porta do Gandr. Lança se ninguém responde. */
async function achar(sinal?: AbortSignal): Promise<{ ligado: boolean }> {
  for (const p of porta ? [porta, ...PORTAS.filter((x) => x !== porta)] : PORTAS) {
    try {
      const { status, dados } = await chamarPorta<{ gandr?: string; ligado?: boolean }>(p, 'GET', '/gandr', undefined, sinal);
      if (dados.erro?.codigo === 'modo_prova') {
        usePonte.setState({ estado: 'prova' });
        throw dados;
      }
      if (status === 200 && dados.gandr) {
        porta = p;
        return { ligado: !!dados.ligado };
      }
    } catch (e) {
      if ((e as Erro).erro || sinal?.aborted) throw e;
    }
  }
  porta = 0;
  throw FECHADO();
}

let tentativa: AbortController | null = null;

/**
 * Procura o Gandr e, na primeira vez, espera a pessoa permitir na janela dele. Precisa vir de um clique: o Chrome pode
 * perguntar se a página pode acessar este computador.
 */
export async function ligarPonte(): Promise<boolean> {
  tentativa?.abort();
  const eu = (tentativa = new AbortController());
  const por = (estado: EstadoDaPonte, codigo = '') => {
    if (tentativa === eu) usePonte.setState({ estado, codigo });
  };
  por('procurando');
  let pergunta = '';
  try {
    const { ligado } = await achar(eu.signal);
    if (ligado) {
      por('ligada');
      return tentativa === eu;
    }
    const { dados } = await chamarPorta<{ pergunta: string; codigo: string }>(porta, 'POST', '/ligar', {}, eu.signal);
    if (dados.erro) throw dados;
    pergunta = dados.pergunta;
    por('perguntando', dados.codigo);
    for (;;) {
      const { dados: r } = await chamarPorta<{ estado: string; chave?: string }>(porta, 'GET', `/ligar/${pergunta}`, undefined, eu.signal);
      if (r.erro) throw r;
      if (r.estado === 'esperando') continue;
      if (r.estado !== 'permitido' || !r.chave) {
        por(r.estado === 'recusado' ? 'recusado' : 'parada');
        return false;
      }
      lembrar(CHAVE, r.chave);
      por('ligada');
      return tentativa === eu;
    }
  } catch (e) {
    if (eu.signal.aborted) {
      if (pergunta && porta) void chamarPorta(porta, 'POST', `/ligar/${pergunta}`).catch(() => {});
      return false;
    }
    const codigo = (e as Erro).erro?.codigo;
    por(codigo === 'modo_prova' ? 'prova' : (await permissao()) === 'denied' ? 'bloqueado' : 'fechado');
    return false;
  }
}

export function pararDeLigar() {
  tentativa?.abort();
  tentativa = null;
  usePonte.setState({ estado: 'parada', codigo: '' });
}

/** Ao abrir o editor, volta a falar com o Gandr sem perguntar nada, se este navegador já foi permitido. */
export async function religarPonte(): Promise<boolean> {
  if (!temPermissao() || SEM_PONTE) return false;
  // sem a permissão do navegador ainda, a pergunta dele apareceria do nada
  if ((await permissao()) === 'prompt') return false;
  try {
    const { ligado } = await achar();
    if (!ligado) lembrar(CHAVE, null);
    usePonte.setState({ estado: ligado ? 'ligada' : 'parada', codigo: '' });
    return ligado;
  } catch (e) {
    if ((e as Erro).erro?.codigo !== 'modo_prova') usePonte.setState({ estado: 'fechado', codigo: '' });
    return false;
  }
}

/** Uma chamada ao Gandr já permitido. Lança `{erro}` quando ele fechou ou a permissão saiu. */
export async function pedirAoGandr<T>(metodo: 'GET' | 'POST', caminho: string, corpo?: unknown, sinal?: AbortSignal): Promise<T> {
  if (!porta && !(await religarPonte())) throw FECHADO();
  let r: { status: number; dados: T & Partial<Erro> };
  try {
    r = await chamarPorta<T>(porta, metodo, caminho, corpo, sinal);
  } catch (e) {
    if (sinal?.aborted) throw e;
    porta = 0;
    usePonte.setState({ estado: 'fechado', codigo: '' });
    throw FECHADO();
  }
  if (r.status === 401) {
    lembrar(CHAVE, null);
    usePonte.setState({ estado: 'parada', codigo: '' });
  }
  if (r.dados.erro?.codigo === 'modo_prova') usePonte.setState({ estado: 'prova', codigo: '' });
  return r.dados;
}

export async function desligarPonte() {
  await pedirAoGandr('POST', '/desligar').catch(() => {});
  lembrar(CHAVE, null);
  usePonte.setState({ estado: 'parada', codigo: '' });
}
