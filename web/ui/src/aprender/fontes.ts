// Os textos do Aprender e os capítulos do livro, lidos pelo Vite na montagem (docs/ fica fora de web/ui).
// Este módulo só é carregado quando o Aprender abre; o livro vem num pedaço à parte, quando a pessoa
// abre um capítulo.
import { lerTopico, type Topico } from './conteudo';

const nomeDe = (caminho: string) => caminho.split('/').pop()!.replace(/\.md$/, '');

let aprender: Record<string, string> = {};
try {
  aprender = import.meta.glob('../../../../docs/aprender/*.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
} catch {
  /* fora do Vite (testes que montam o app com o esbuild): sem textos */
}

export const TOPICOS: Topico[] = Object.keys(aprender)
  .sort()
  .map((c) => lerTopico(nomeDe(c), aprender[c]));

/** Capítulos do livro, com o leitor já aplicado. O LEIA-ME fica de fora (é o índice). */
export async function carregarLivro(): Promise<Topico[]> {
  const m = await import('./livro');
  return m.CAPITULOS;
}
