// Capítulos do livro (docs/livro), num pedaço separado do app.
import { lerTopico, type Topico } from './conteudo';

let fontes: Record<string, string> = {};
try {
  fontes = import.meta.glob('../../../../docs/livro/*.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
} catch {
  /* fora do Vite: sem capítulos */
}

export const CAPITULOS: Topico[] = Object.keys(fontes)
  .filter((c) => !c.endsWith('LEIA-ME.md'))
  .sort()
  .map((c) => {
    const id = c.split('/').pop()!.replace(/\.md$/, '');
    const t = lerTopico(`livro/${id}`, fontes[c]);
    t.parte = /^\d/.test(id) ? 'Livro' : 'Apêndices do livro';
    const n = id.match(/^(\d+|[A-H])-/)?.[1];
    if (n) t.titulo = `${/^\d/.test(n) ? Number(n) : n}. ${t.titulo}`;
    return t;
  });
