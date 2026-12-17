// Histórico local dos arquivos: a cada vez que o projeto é salvo, guarda uma
// versão de cada arquivo que mudou, no IndexedDB do navegador (ou do app). As
// mudanças seguidas de um mesmo arquivo dentro de um minuto viram uma versão
// só, para a lista ficar legível; uma versão com rótulo nunca é juntada.

export interface Versao {
  id?: number;
  /** Projeto e arquivo, separados por NUL. */
  chave: string;
  quando: number;
  texto: string;
  /** Por que foi guardada fora do comum: "antes de restaurar", "antes de apagar". */
  rotulo?: string;
}

const BANCO = 'gandr-historico';
const LOJA = 'versoes';
const JUNTAR_MS = 60_000;
/** Versões guardadas por arquivo; as mais antigas saem primeiro. */
export const MAXIMO_POR_ARQUIVO = 400;

let banco: Promise<IDBDatabase | null> | null = null;
const memoria = new Map<string, Versao[]>();
let proximoId = 1;

function abrir(): Promise<IDBDatabase | null> {
  if (banco) return banco;
  banco = new Promise((resolver) => {
    try {
      if (typeof indexedDB === 'undefined') return resolver(null);
      const p = indexedDB.open(BANCO, 1);
      p.onupgradeneeded = () => {
        const loja = p.result.createObjectStore(LOJA, { keyPath: 'id', autoIncrement: true });
        loja.createIndex('chave', 'chave');
      };
      p.onsuccess = () => resolver(p.result);
      p.onerror = () => resolver(null);
    } catch {
      resolver(null);
    }
  });
  return banco;
}

export const chaveDe = (projeto: string, arquivo: string) => `${projeto}\u0000${arquivo}`;

function pedido<T>(r: IDBRequest<T>): Promise<T> {
  return new Promise((ok, erro) => {
    r.onsuccess = () => ok(r.result);
    r.onerror = () => erro(r.error);
  });
}

/** Versões de um arquivo, da mais nova para a mais antiga. */
export async function listar(projeto: string, arquivo: string): Promise<Versao[]> {
  const chave = chaveDe(projeto, arquivo);
  const db = await abrir();
  if (!db) return [...(memoria.get(chave) ?? [])].reverse();
  const tx = db.transaction(LOJA, 'readonly');
  const v = await pedido(tx.objectStore(LOJA).index('chave').getAll(chave) as IDBRequest<Versao[]>);
  return v.sort((x, y) => y.quando - x.quando || (y.id ?? 0) - (x.id ?? 0));
}

/**
 * Guarda o texto se ele mudou desde a última versão. Dentro de um minuto da
 * última versão sem rótulo, troca aquela em vez de criar outra.
 */
export async function guardar(projeto: string, arquivo: string, texto: string, rotulo?: string, agora = Date.now()) {
  const chave = chaveDe(projeto, arquivo);
  const db = await abrir();
  if (!db) {
    const lista = memoria.get(chave) ?? [];
    const ultima = lista[lista.length - 1];
    if (ultima && ultima.texto === texto && !rotulo) return false;
    if (ultima && !rotulo && !ultima.rotulo && agora - ultima.quando < JUNTAR_MS && lista.length > 1) {
      ultima.texto = texto;
      ultima.quando = agora;
    } else lista.push({ id: proximoId++, chave, quando: agora, texto, rotulo });
    while (lista.length > MAXIMO_POR_ARQUIVO) lista.shift();
    memoria.set(chave, lista);
    return true;
  }
  const versoes = await listar(projeto, arquivo);
  const ultima = versoes[0];
  if (ultima && ultima.texto === texto && !rotulo) return false;
  const tx = db.transaction(LOJA, 'readwrite');
  const loja = tx.objectStore(LOJA);
  // a primeira versão fica sempre: é o arquivo como estava ao abrir
  if (ultima && !rotulo && !ultima.rotulo && agora - ultima.quando < JUNTAR_MS && versoes.length > 1) {
    loja.put({ ...ultima, texto, quando: agora });
  } else {
    loja.add({ chave, quando: agora, texto, ...(rotulo ? { rotulo } : {}) });
  }
  for (const velha of versoes.slice(MAXIMO_POR_ARQUIVO - 1)) if (velha.id != null) loja.delete(velha.id);
  await new Promise<void>((ok) => {
    tx.oncomplete = () => ok();
    tx.onerror = () => ok();
    tx.onabort = () => ok();
  });
  return true;
}

/** Esquece as versões de um arquivo (ou de todos os do projeto, sem arquivo). */
export async function apagar(projeto: string, arquivo?: string) {
  const prefixo = arquivo == null ? `${projeto}\u0000` : chaveDe(projeto, arquivo);
  const db = await abrir();
  if (!db) {
    for (const k of [...memoria.keys()]) if (arquivo == null ? k.startsWith(prefixo) : k === prefixo) memoria.delete(k);
    return;
  }
  const tx = db.transaction(LOJA, 'readwrite');
  const loja = tx.objectStore(LOJA);
  const todas = await pedido(loja.getAll() as IDBRequest<Versao[]>);
  for (const v of todas) if ((arquivo == null ? v.chave.startsWith(prefixo) : v.chave === prefixo) && v.id != null) loja.delete(v.id);
}
