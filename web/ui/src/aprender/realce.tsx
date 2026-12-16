// Realce dos programas do Aprender com o mesmo leitor do editor (editor/gandr.ts) e as mesmas cores
// (--c-*), sem abrir um CodeMirror por trecho.
import { highlightTree, tagHighlighter, tags as t } from '@lezer/highlight';
import type { ReactNode } from 'react';
import { gandrStream, interpolacao } from '../editor/gandr';

const marcador = tagHighlighter([
  { tag: t.comment, class: 'r-com' },
  { tag: t.string, class: 'r-txt' },
  { tag: interpolacao, class: 'r-int' },
  { tag: t.number, class: 'r-num' },
  { tag: t.keyword, class: 'r-pal' },
  { tag: t.atom, class: 'r-lit' },
  { tag: t.typeName, class: 'r-tip' },
  { tag: t.function(t.variableName), class: 'r-fun' },
  { tag: t.className, class: 'r-cls' },
  { tag: t.meta, class: 'r-dir' },
  { tag: t.operator, class: 'r-op' },
  { tag: t.bracket, class: 'r-op' },
]);

/** Cada linha do programa como uma lista de pedaços com a classe da cor. */
export function linhasRealcadas(codigo: string): ReactNode[][] {
  const linhas: ReactNode[][] = [[]];
  const por = (de: number, ate: number, classe: string) => {
    const partes = codigo.slice(de, ate).split('\n');
    partes.forEach((p, i) => {
      if (i > 0) linhas.push([]);
      if (!p) return;
      const atual = linhas[linhas.length - 1];
      atual.push(classe ? <span key={atual.length} className={classe}>{p}</span> : p);
    });
  };
  let pos = 0;
  try {
    const arvore = gandrStream.parser.parse(codigo);
    highlightTree(arvore, marcador, (de, ate, classe) => {
      if (de > pos) por(pos, de, '');
      por(de, ate, classe);
      pos = ate;
    });
  } catch {
    /* sem realce: o texto puro */
  }
  if (pos < codigo.length) por(pos, codigo.length, '');
  return linhas;
}
