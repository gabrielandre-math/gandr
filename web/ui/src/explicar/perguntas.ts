// As perguntas prontas de cada passo, conforme o que a linha fez.
import type { Acontecimento } from '../imersivo/acontecimentos';

export function perguntasDo(evs: Acontecimento[], i: number): string[] {
  const e = evs[i];
  const xs: string[] = [];
  const sim = e.vale ?? e.conta?.valor === 'verdadeiro';
  if (e.tipo === 'compara' || e.tipo === 'decide') {
    if (!sim && /^\s*(?:Não|.*\bNão\b)/.test(e.frase[1]) && evs.some((x) => x.marco === 'troca')) xs.push('Por que não trocou?');
    else xs.push(sim ? 'Por que deu sim?' : 'Por que deu não?');
    xs.push('O que acontece com essa resposta?');
  } else if (e.tipo === 'troca' || e.tipo === 'permuta') xs.push('Por que esses dois trocaram?');
  else if (e.tipo === 'chama') xs.push('Para que serve essa chamada?', 'Quem fica esperando?');
  else if (e.tipo === 'devolve' || e.tipo === 'volta') xs.push('Para onde vai esse valor?');
  else if (e.alvo?.variavel) xs.push(`Para que serve ${e.alvo.variavel}?`, 'Por que mudou agora?');
  else if (e.tipo === 'erro') xs.push('Por que parou aqui?');
  else xs.push('Para que serve esta linha?');
  return xs.slice(0, 2);
}
