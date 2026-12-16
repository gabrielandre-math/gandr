export const semAcentos = (s: string) => String(s).normalize('NFD').replace(/[̀-ͯ]/g, '');

export function baixar(nome: string, conteudo: BlobPart, tipo = 'text/plain;charset=utf-8') {
  const url = URL.createObjectURL(new Blob([conteudo], { type: tipo }));
  const a = document.createElement('a');
  a.href = url;
  a.download = nome;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}

export function lerArquivo(arquivo: File): Promise<string> {
  return new Promise((resolver, rejeitar) => {
    const leitor = new FileReader();
    leitor.onload = () => resolver(String(leitor.result).replace(/\r\n?/g, '\n'));
    leitor.onerror = () => rejeitar(leitor.error);
    leitor.readAsText(arquivo, 'utf-8');
  });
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

export const plural = (n: number, um: string, varios: string) => `${n} ${n === 1 ? um : varios}`;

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
