// Cores do código do Gandr para ler entregas fora do editor: as mesmas
// variáveis de cor do editor (--c-pal, --c-txt, --c-num, --c-com, --c-fun).
import type { ReactNode } from 'react';

const PALAVRAS = new Set(
  'var const funcao função retorna retorne se senao senão para de ate até passo enquanto faca faça repita quebre continue classe novo nova este esta isto herda publico público privado verdadeiro falso nulo e ou nao não escolha caso padrao padrão tente pegue lance importe'.split(
    ' ',
  ),
);
const TIPOS = new Set('inteiro real texto logico lógico caractere vazio'.split(' '));
const PECAS = /(\/\/[^\n]*|"(?:[^"\\\n]|\\.)*"?|'(?:[^'\\\n]|\\.)*'?|\b\d+(?:[.,]\d+)?\b|[A-Za-zÀ-ÿ_][\wÀ-ÿ]*)/g;

/** Uma linha de código com as cores do editor. */
export function linhaColorida(linha: string): ReactNode[] {
  const out: ReactNode[] = [];
  let ultimo = 0;
  let k = 0;
  for (const m of linha.matchAll(PECAS)) {
    const t = m[0];
    const i = m.index ?? 0;
    if (i > ultimo) out.push(linha.slice(ultimo, i));
    let cls = '';
    if (t.startsWith('//')) cls = 'c-com';
    else if (t.startsWith('"') || t.startsWith("'")) cls = 'c-txt';
    else if (/^\d/.test(t)) cls = 'c-num';
    else if (PALAVRAS.has(t)) cls = 'c-pal';
    else if (TIPOS.has(t)) cls = 'c-tip';
    else if (linha[i + t.length] === '(') cls = 'c-fun';
    out.push(cls ? <span key={k++} className={cls}>{t}</span> : t);
    ultimo = i + t.length;
  }
  if (ultimo < linha.length) out.push(linha.slice(ultimo));
  return out;
}
