// Quem são os dez, como cada um explica e os nomes que a tela sugere.
import type { Preferencias } from '../../estado';
import { QUEM, type Quem } from './formas';

/** O jeito vai no pedido, e o núcleo (gandr_cli::ia) escreve a instrução. */
export type Jeito = 'direto' | 'calmo' | 'pergunta' | 'teste' | 'detalhe';
export interface Pessoa { id: Quem; nome: string; jeito: Jeito; resumo: string; oQueE: string; nomes: string[] }

const RESUMO: Record<Jeito, string> = {
  direto: 'Explica direto, em poucas frases.',
  calmo: 'Explica devagar, uma parte de cada vez.',
  pergunta: 'Faz uma pergunta curta e depois responde.',
  teste: 'Explica e sugere uma mudança para você testar.',
  detalhe: 'Conta também a ordem das contas e os outros casos.',
};
const p = (id: Quem, nome: string, jeito: Jeito, oQueE: string, ...nomes: string[]): Pessoa => ({ id, nome, jeito, resumo: RESUMO[jeito], oQueE, nomes });
export const TURMA: Pessoa[] = [
  p('broto', 'Broto', 'direto', 'Uma vírgula verde', 'Kiwi', 'Tico', 'Limão'),
  p('balao', 'Balão', 'calmo', 'Um balão de fala laranja', 'Caju', 'Nina', 'Abóbora'),
  p('astro', 'Astro', 'pergunta', 'Um asterisco vermelho', 'Pimenta', 'Lola', 'Cereja'),
  p('seta', 'Seta', 'teste', 'Um ponteiro de mouse roxo', 'Uva', 'Pipa', 'Zuca'),
  p('zero', 'Zero', 'detalhe', 'Um zero vinho', 'Beto', 'Amora', 'Bit'),
  p('pilha', 'Pilha', 'teste', 'Três discos amarelos empilhados', 'Milho', 'Panqueca', 'Duda'),
  p('mais', 'Mais', 'detalhe', 'Um sinal de soma azul', 'Anil', 'Zeca', 'Tomé'),
  p('degrau', 'Degrau', 'calmo', 'Dois blocos em escada, verde-azulados', 'Tuca', 'Jade', 'Bloco'),
  p('gomo', 'Gomo', 'pergunta', 'Meia-lua cor-de-rosa', 'Chiclete', 'Rosita', 'Pudim'),
  p('pasta', 'Pasta', 'direto', 'Uma pasta de arquivos azul-clara', 'Céu', 'Nico', 'Dora'),
];
export const pessoaDe = (q: string): Pessoa => TURMA.find((t) => t.id === q) ?? TURMA[0];
export const ehMascote = (q: unknown): q is Quem => QUEM.includes(q as Quem);

export const MAX_NOME = 14;
export const arrumarNome = (t: string) => t.replace(/\s+/g, ' ').trim().slice(0, MAX_NOME).trim();
/** O nome precisa de uma letra, para dar para falar. Vazio vale: fica o nome de fábrica. */
export const nomeServe = (t: string) => !arrumarNome(t) || /\p{L}/u.test(t);

/** O mascote das preferências, ou '' enquanto ninguém escolheu. */
export const escolhido = (s: Pick<Preferencias, 'mascote'>): Quem | '' => (ehMascote(s.mascote) ? s.mascote : '');
export const nomeDe = (q: string, s: Pick<Preferencias, 'mascoteNomes'>) => {
  const n = s.mascoteNomes?.[q];
  return typeof n === 'string' && arrumarNome(n) && nomeServe(n) ? arrumarNome(n) : pessoaDe(q).nome;
};
