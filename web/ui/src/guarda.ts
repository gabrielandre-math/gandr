// Onde o código do aluno fica guardado: o localStorage do navegador e, quando
// ele está cheio ou bloqueado, um espaço reserva no IndexedDB, que tem outra
// cota. Nada é gravado por cima sem conferir: cada projeto leva a marca da
// última gravação, e quem grava compara a marca que conhece com a que está lá.
import type { Armazem, ItemDoArmazem, Projeto } from './legado';

const BANCO = 'gandr-reserva';
const LOJA = 'itens';
const PREFIXO_PROJETO = 'gandr.projeto.';

/** Como está a última gravação do que o aluno escreve. */
export type SituacaoDaGuarda =
  | 'ok'
  /** O localStorage recusou, mas o espaço reserva guardou. */
  | 'reserva'
  /** Nada foi guardado: só existe na tela. */
  | 'perdendo';

export type Marcado = Projeto & { marca?: string };

let banco: Promise<IDBDatabase | null> | null = null;
/** O que está no espaço reserva: sempre mais novo que o localStorage, que recusou a gravação. */
const reservados = new Map<string, string>();
let aoMudarSituacao: (s: SituacaoDaGuarda, bloqueado: boolean) => void = () => {};
const situacoes = new Map<string, SituacaoDaGuarda>();

function abrirBanco(): Promise<IDBDatabase | null> {
  banco ??= new Promise((resolver) => {
    try {
      if (typeof indexedDB === 'undefined') return resolver(null);
      const p = indexedDB.open(BANCO, 1);
      p.onupgradeneeded = () => p.result.createObjectStore(LOJA);
      p.onsuccess = () => resolver(p.result);
      p.onerror = () => resolver(null);
      p.onblocked = () => resolver(null);
    } catch {
      resolver(null);
    }
  });
  return banco;
}

async function naReserva(fazer: (loja: IDBObjectStore) => void): Promise<boolean> {
  const db = await abrirBanco();
  if (!db) return false;
  return new Promise((resolver) => {
    try {
      const tx = db.transaction(LOJA, 'readwrite');
      fazer(tx.objectStore(LOJA));
      tx.oncomplete = () => resolver(true);
      tx.onerror = () => resolver(false);
      tx.onabort = () => resolver(false);
    } catch {
      resolver(false);
    }
  });
}

/** Lê o espaço reserva para a memória. Chamado uma vez, antes de abrir o primeiro projeto. */
export async function carregarReserva(limiteMs = 1500) {
  const ler = async () => {
    const db = await abrirBanco();
    if (!db) return;
    await new Promise<void>((resolver) => {
      const c = db.transaction(LOJA, 'readonly').objectStore(LOJA).openCursor();
      c.onsuccess = () => {
        if (!c.result) return resolver();
        if (!reservados.has(String(c.result.key))) reservados.set(String(c.result.key), String(c.result.value));
        c.result.continue();
      };
      c.onerror = () => resolver();
    });
  };
  await Promise.race([ler().catch(() => {}), new Promise((r) => setTimeout(r, limiteMs))]);
}

function mudar(chave: string, s: SituacaoDaGuarda) {
  if (s === 'ok') situacoes.delete(chave);
  else situacoes.set(chave, s);
  const todas = [...situacoes.values()];
  aoMudarSituacao(todas.includes('perdendo') ? 'perdendo' : todas.length ? 'reserva' : 'ok', bloqueado);
}

/** Avisa a tela quando a situação da guarda muda. */
export function aoMudarGuarda(f: typeof aoMudarSituacao) {
  aoMudarSituacao = f;
}

// ----- textos por chave -------------------------------------------------------------------------

let bloqueado = false;

function acharLocal(): Storage | null {
  try {
    const l = window.localStorage;
    l.getItem('gandr.projetos');
    return l;
  } catch {
    bloqueado = true;
    return null;
  }
}
const local = acharLocal();

/** O texto guardado: o do espaço reserva, se houver (é o mais novo), ou o do localStorage. */
export function lerGuardado(chave: string): string | null {
  const r = reservados.get(chave);
  if (r !== undefined) return r;
  try {
    return local?.getItem(chave) ?? null;
  } catch {
    return null;
  }
}

/** Guarda um texto; o que o localStorage recusa vai para o espaço reserva. */
export function guardar(chave: string, valor: string | null) {
  try {
    if (!local) throw new Error('bloqueado');
    if (valor === null) local.removeItem(chave);
    else local.setItem(chave, valor);
    if (reservados.delete(chave)) void naReserva((l) => l.delete(chave));
    if (situacoes.has(chave)) mudar(chave, 'ok');
    return;
  } catch {
    /* sem espaço ou bloqueado */
  }
  if (valor === null) {
    reservados.delete(chave);
    void naReserva((l) => l.delete(chave));
    return mudar(chave, 'ok');
  }
  reservados.set(chave, valor);
  void naReserva((l) => l.put(valor, chave)).then((ok) => {
    if (reservados.get(chave) === valor) mudar(chave, ok ? 'reserva' : 'perdendo');
  });
}

// ----- projetos ---------------------------------------------------------------------------------

/** O `localStorage` que o projeto.js usa, com o espaço reserva por trás. */
export const armazenamento: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> = {
  getItem: lerGuardado,
  setItem: (k, v) => guardar(k, v),
  removeItem: (k) => guardar(k, null),
};

export const novaMarca = () => `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;

/** A lista de projetos: a do armazém e os que só estão no espaço reserva. */
export function listarTodos(armazem: Armazem): ItemDoArmazem[] {
  const lista = armazem.listar();
  for (const [chave] of reservados) {
    const id = chave.startsWith(PREFIXO_PROJETO) ? chave.slice(PREFIXO_PROJETO.length) : '';
    if (!id || lista.some((x) => x.id === id)) continue;
    const p = armazem.carregar(id);
    if (p) lista.push({ id, nome: p.nome, alterado: p.alterado });
  }
  return lista;
}

export const chaveDoProjeto = (id: string) => PREFIXO_PROJETO + id;

export interface Juncao {
  arquivos: { nome: string; texto: string }[];
  /** Arquivos que mudaram dos dois lados, cada um de um jeito. */
  conflitos: string[];
}

/**
 * Junta a versão desta aba com a da outra, arquivo por arquivo, a partir da
 * última versão comum: o que só um lado mudou fica como ele deixou.
 */
export function juntar(base: Map<string, string>, minha: Projeto, outra: Projeto): Juncao {
  const de = (p: Projeto) => new Map(p.arquivos.map((a) => [a.nome, a.texto]));
  const m = de(minha);
  const o = de(outra);
  const arquivos: Juncao['arquivos'] = [];
  const conflitos: string[] = [];
  for (const nome of new Set([...m.keys(), ...o.keys()])) {
    const [b, x, y] = [base.get(nome), m.get(nome), o.get(nome)];
    const texto = x === y || y === b ? x : x === b ? y : undefined;
    if (x !== y && y !== b && x !== b) conflitos.push(nome);
    if (texto !== undefined) arquivos.push({ nome, texto });
  }
  return { arquivos, conflitos };
}

// ----- navegador que apaga o que ficou parado -----------------------------------------------------

/** Pede ao navegador para não apagar o que está guardado. Devolve se ele aceitou. */
export async function pedirPersistencia(): Promise<boolean | null> {
  try {
    const s = navigator.storage;
    if (!s?.persisted) return null;
    return (await s.persisted()) || (s.persist ? await s.persist() : false);
  } catch {
    return null;
  }
}

/** Se o navegador já prometeu não apagar (`null`: ele não diz). */
export async function estaPersistente(): Promise<boolean | null> {
  try {
    return navigator.storage?.persisted ? await navigator.storage.persisted() : null;
  } catch {
    return null;
  }
}
