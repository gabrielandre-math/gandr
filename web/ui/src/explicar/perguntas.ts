// As perguntas prontas de cada passo, conforme o que a linha fez.
import type { Acontecimento } from '../imersivo/acontecimentos';

export function perguntasDo(evs: Acontecimento[], i: number): string[] {
  const e = evs[i];
  const xs: string[] = [];
  const sim = e.vale ?? e.conta?.valor === 'verdadeiro';
  if (e.tipo === 'compara' || e.tipo === 'decide') {
    if (!sim && /^\s*(?:Não|.*\bNão\b)/.test(e.frase[1]) && evs.some((x) => x.marco === 'troca')) xs.push('Por que os valores não trocaram?');
    else xs.push(sim ? 'Por que a resposta é Sim?' : 'Por que a resposta é Não?');
    xs.push('O que o programa faz depois?');
  } else if (e.tipo === 'troca' || e.tipo === 'permuta') xs.push('Por que esses valores trocaram?');
  else if (e.tipo === 'chama') xs.push('Para que serve essa chamada?', 'Para onde o programa volta depois?');
  else if (e.tipo === 'devolve' || e.tipo === 'volta') xs.push('Onde esse valor é usado?');
  else if (e.alvo?.variavel) xs.push(`Para que serve ${e.alvo.variavel}?`, `Por que ${e.alvo.variavel} mudou?`);
  else if (e.tipo === 'erro') xs.push('Por que o programa parou?');
  else xs.push('O que esta linha faz?');
  return xs.slice(0, 2);
}
