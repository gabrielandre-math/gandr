import { NATIVO, salvarComo } from './nativo';

export const semAcentos = (s: string) => String(s).normalize('NFD').replace(/[̀-ͯ]/g, '');

/**
 * Baixa o arquivo (no navegador) ou salva onde o aluno escolher (no app de
 * computador). Devolve o nome ou o caminho com que ficou, ou null se o aluno
 * cancelou a janela de salvar.
 */
export async function baixar(nome: string, conteudo: BlobPart, tipo = 'text/plain;charset=utf-8'): Promise<string | null> {
  if (NATIVO) return salvarComo(nome, conteudo);
  const url = URL.createObjectURL(new Blob([conteudo], { type: tipo }));
  const a = document.createElement('a');
  a.href = url;
  a.download = nome;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
  return nome;
}

export async function lerArquivo(arquivo: File): Promise<string> {
  return decodificar(new Uint8Array(await arquivo.arrayBuffer()));
}

/** Texto em UTF-8 ou, se não for, em Windows-1252 (o VisuAlg grava assim). */
export function decodificar(bytes: Uint8Array): string {
  let texto: string;
  try {
    texto = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    texto = new TextDecoder('windows-1252').decode(bytes);
  }
  return texto.replace(/\r\n?/g, '\n');
}

export function lembrar(chave: string, valor: string | null) {
  try {
    if (valor === null) localStorage.removeItem(chave);
    else localStorage.setItem(chave, valor);
  } catch {
    /* navegação privada ou sem espaço */
  }
}

export function recordar(chave: string): string | null {
  try {
    return localStorage.getItem(chave);
  } catch {
    return null;
  }
}

/** Nome de arquivo a partir do nome do aluno: "Ana Sousa" -> "ana-sousa". */
export function nomeDeArquivo(nome: string) {
  const s = semAcentos(nome).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
  return (s || 'aluno').slice(0, 80);
}

export function hash(texto: string) {
  let h = 0x811c9dc5;
  for (let i = 0; i < texto.length; i++) {
    h ^= texto.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, '0');
}

/** Parte final de um caminho: "util/listas.gandr" -> "listas.gandr". */
export const nomeBase = (caminho: string) => String(caminho).split('/').pop() || '';

export const plural = (n: number, um: string, varios: string) => `${n.toLocaleString('pt-BR')} ${n === 1 ? um : varios}`;

export const ehMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
export const teclaCtrl = ehMac ? '⌘' : 'Ctrl';

/** Abre o seletor de arquivos do sistema e devolve o arquivo escolhido. */
export function escolherArquivo(aceita: string): Promise<File | null> {
  return new Promise((resolver) => {
    const i = document.createElement('input');
    i.type = 'file';
    i.accept = aceita;
    i.onchange = () => resolver(i.files && i.files[0] ? i.files[0] : null);
    i.click();
  });
}

export async function copiar(texto: string) {
  try {
    await navigator.clipboard.writeText(texto);
    return true;
  } catch {
    const t = document.createElement('textarea');
    t.value = texto;
    document.body.appendChild(t);
    t.select();
    const ok = document.execCommand('copy');
    t.remove();
    return ok;
  }
}
