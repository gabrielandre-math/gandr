// Um leitor curto do Gandr, só para saber onde o cursor está: código, texto entre
// aspas, `${}` dentro de um texto ou comentário. Segue as regras do realce
// (gandr.ts): só o texto de três aspas atravessa a linha e o comentário de bloco
// se aninha. Um caractere entre crases conta como texto.
//
// O que vem de antes da linha é um número: quantos comentários de bloco estão
// abertos, ou `DE_TRES` (e `DE_TRES_SIMPLES`) dentro de um texto de três aspas.
import type { EditorState } from '@codemirror/state';

export interface Situacao {
  em: 'codigo' | 'texto' | 'comentario';
  /** Comentário de `//` (senão, de bloco). */
  linha?: boolean;
  /** A aspa que abriu o texto (três, no de várias linhas; a crase, num caractere) e a coluna dela. */
  aspa?: string;
  inicio?: number;
  /** O texto tem a aspa de fecho mais adiante na linha. */
  fechado?: boolean;
  /** Dentro de um `${}`. */
  interpolado?: boolean;
}

const DE_TRES = -1;
const DE_TRES_SIMPLES = -2;

type Passo = (i: number, c: string, s: Leitor) => boolean | void;

interface Leitor {
  /** Aspas e interpolações abertas, de fora para dentro. */
  pilha: { tipo: string; em: number; chaves: number }[];
  comentario: number;
  deLinha: boolean;
}

/** Anda pelo texto; `aoVer` recebe cada caractere de código e devolve true para parar. */
function ler(t: string, ate: number, comentario: number, aoVer?: Passo): Leitor {
  const s: Leitor = { pilha: [], comentario: Math.max(0, comentario), deLinha: false };
  if (comentario < 0) s.pilha.push({ tipo: comentario === DE_TRES ? '"""' : "'''", em: 0, chaves: 0 });
  for (let i = 0; i < ate; i++) {
    const c = t[i];
    if (c === '\n') {
      s.pilha = s.pilha.slice(0, s.pilha.findIndex((p) => p.tipo.length === 3) + 1);
      s.deLinha = false;
      continue;
    }
    if (s.deLinha) continue;
    if (s.comentario) {
      if (c === '*' && t[i + 1] === '/' && i + 1 < ate) {
        s.comentario--;
        i++;
      } else if (c === '/' && t[i + 1] === '*' && i + 1 < ate) {
        s.comentario++;
        i++;
      }
      continue;
    }
    const topo = s.pilha[s.pilha.length - 1];
    if (topo && topo.tipo !== '$') {
      const fim = topo.tipo === 'c"' ? '"' : topo.tipo;
      if (c === '\\' && topo.tipo !== 'c"') i++;
      else if (t.startsWith(fim, i) && i + fim.length <= ate) {
        s.pilha.pop();
        i += fim.length - 1;
      } else if (c === '$' && topo.tipo !== '`' && topo.tipo !== 'c"' && t[i + 1] === '{' && i + 1 < ate) {
        s.pilha.push({ tipo: '$', em: i, chaves: 0 });
        i++;
      }
      continue;
    }
    if (c === '"' || c === "'" || c === '`') {
      const tres = c !== '`' && t.startsWith(c + c + c, i) && i + 3 <= ate;
      const cru = c === '"' && t[i - 1] === 'c' && !/[\p{L}\p{N}_]/u.test(t[i - 2] ?? '');
      s.pilha.push({ tipo: tres ? c + c + c : cru ? 'c"' : c, em: i, chaves: 0 });
      if (tres) i += 2;
    } else if (c === '/' && t[i + 1] === '/' && i + 1 < ate) {
      s.deLinha = true;
      i++;
    } else if (c === '/' && t[i + 1] === '*' && i + 1 < ate) {
      s.comentario = 1;
      i++;
    } else {
      if (topo) {
        if (c === '{') topo.chaves++;
        else if (c === '}' && topo.chaves-- === 0) {
          s.pilha.pop();
          continue;
        }
      }
      if (aoVer?.(i, c, s)) return s;
    }
  }
  return s;
}

/** A situação na coluna `col` da linha; `comentario`: níveis de comentário de bloco abertos antes dela. */
export function situacaoNaLinha(texto: string, col: number, comentario = 0): Situacao {
  const s = ler(texto, col, comentario);
  if (s.deLinha) return { em: 'comentario', linha: true };
  if (s.comentario) return { em: 'comentario' };
  const interpolado = s.pilha.some((p) => p.tipo === '$');
  const topo = s.pilha[s.pilha.length - 1];
  if (topo && topo.tipo !== '$') {
    const aspa = topo.tipo === 'c"' ? '"' : topo.tipo;
    let fechado = false;
    for (let i = col; i < texto.length && !fechado; i++) {
      if (texto[i] === '\\') i++;
      else fechado = texto.startsWith(aspa, i);
    }
    return { em: 'texto', aspa, inicio: topo.em, fechado, interpolado };
  }
  return { em: 'codigo', interpolado };
}

/** Quantos `abre` sobram sem `fecha` no código (negativo: sobram fechos). */
export function contarPares(texto: string, abre: string, fecha: string, comentario = 0): number {
  let n = 0;
  ler(texto, texto.length, comentario, (_i, c) => {
    if (c === abre) n++;
    else if (c === fecha) n--;
  });
  return n;
}

/** O que está aberto antes de `pos`: a posição de cada `(`, `[` e `{` sem fecho, de fora para dentro. */
export function abertosEm(texto: string, pos: number): { c: string; em: number }[] {
  const v: { c: string; em: number }[] = [];
  ler(texto, pos, 0, (i, c) => {
    if (c === '(' || c === '[' || c === '{') v.push({ c, em: i });
    else if (c === ')' || c === ']' || c === '}') v.pop();
  });
  return v;
}

/** O que vem aberto de antes da linha que começa em `inicio`: comentários de bloco ou um texto de três aspas. */
export function estadoAntesDaLinha(st: EditorState, inicio: number): number {
  const antes = trechoAntes(st, inicio, 20000);
  if (!/\/\*|"{3}|'{3}/.test(antes)) return 0;
  const s = ler(antes, antes.length, 0);
  const texto = s.pilha.find((p) => p.tipo.length === 3)?.tipo;
  return texto ? (texto[0] === '"' ? DE_TRES : DE_TRES_SIMPLES) : s.comentario;
}

/** O texto antes de `pos`, no máximo `n` caracteres, a partir do começo de uma linha. */
export function trechoAntes(st: EditorState, pos: number, n: number) {
  return st.doc.sliceString(pos > n ? st.doc.lineAt(pos - n).to + 1 : 0, pos);
}

/** Onde o cursor está: no código, num texto entre aspas ou num comentário. */
export function situacaoEm(st: EditorState, pos: number): Situacao {
  const l = st.doc.lineAt(pos);
  return situacaoNaLinha(l.text, pos - l.from, estadoAntesDaLinha(st, l.from));
}
