// Comparação entre o que um programa do Aprender fez e o que o texto promete, e o erro escrito como no
// terminal. Sem importações de tela nem do núcleo, para o teste (web/testes/aprender.mjs) usar a mesma
// regra que o botão Rodar.
import type { Trecho } from './conteudo';

export interface Diagnostico {
  codigo: string;
  severidade: string;
  mensagem: string;
  sugestao?: string | null;
  linha?: number;
  coluna?: number;
  fim?: { linha: number; coluna: number };
  arquivo?: string;
  rotulos?: { linha: number; coluna: number; fim?: { linha: number; coluna: number }; mensagem: string; principal: boolean }[];
}

export interface Rodada {
  saida: string;
  /** Erros e avisos já escritos como no terminal; vazio quando o programa terminou bem. */
  erros: string;
  codigos: string[];
  falhou: boolean;
}

export interface ErroBruto {
  codigo: string;
  mensagem: string;
  arquivo?: string;
  linha?: number;
  coluna?: number;
}

export interface Bruto {
  saida?: string;
  erro?: ErroBruto | null;
  compilou?: boolean;
  diagnosticos?: Diagnostico[];
}

export const PRINCIPAL = 'programa.gandr';

export function arquivosDo(t: Trecho): Record<string, string> {
  const a: Record<string, string> = { [PRINCIPAL]: t.codigo };
  for (const m of t.modulos) a[m.nome] = m.codigo;
  return a;
}

/** Um diagnóstico como o terminal mostra: título, posição, a linha com o sublinhado e a sugestão. */
export function escreverDiagnostico(d: Diagnostico, fontes: Record<string, string>) {
  const rotulo = d.severidade === 'erro' ? 'erro' : d.severidade === 'aviso' ? 'aviso' : 'dica';
  const saida: string[] = [`${rotulo}[${d.codigo}]: ${d.mensagem}`];
  if (d.linha) {
    const arquivo = d.arquivo || PRINCIPAL;
    const largura = String(d.linha).length;
    const vazio = ' '.repeat(largura);
    saida.push(`${vazio}--> ${arquivo}:${d.linha}:${d.coluna ?? 1}`);
    const linha = (fontes[arquivo] ?? '').split('\n')[d.linha - 1];
    if (linha !== undefined) {
      const principal = d.rotulos?.find((r) => r.principal) ?? null;
      const col = (principal?.coluna ?? d.coluna ?? 1) - 1;
      const fim = principal?.fim && principal.fim.linha === d.linha ? principal.fim.coluna - 1 : d.fim && d.fim.linha === d.linha ? d.fim.coluna - 1 : col + 1;
      saida.push(`${vazio} |`, `${d.linha} | ${linha}`, `${vazio} | ${' '.repeat(Math.max(0, col))}${'^'.repeat(Math.max(1, fim - col))}${principal?.mensagem ? ' ' + principal.mensagem : ''}`, `${vazio} |`);
    }
    if (d.sugestao) saida.push(`${vazio} = sugestão: ${d.sugestao}`);
  } else if (d.sugestao) saida.push(`  = sugestão: ${d.sugestao}`);
  return saida.join('\n');
}

/** Junta a resposta do núcleo numa rodada: saída, erros escritos e os códigos. */
export function montarRodada(bruto: Bruto, fontes: Record<string, string>): Rodada {
  const diags = (bruto.diagnosticos ?? []).filter((d) => d.severidade !== 'dica' || !bruto.compilou);
  const falhou = !bruto.compilou || !!bruto.erro;
  const lista = falhou ? diags : diags.filter((d) => d.severidade === 'erro');
  if (bruto.erro && !lista.some((d) => d.codigo === bruto.erro!.codigo)) {
    lista.push({ codigo: bruto.erro.codigo, mensagem: bruto.erro.mensagem, severidade: 'erro', linha: bruto.erro.linha, coluna: bruto.erro.coluna, arquivo: bruto.erro.arquivo });
  }
  return {
    saida: bruto.saida ?? '',
    erros: lista.map((d) => escreverDiagnostico(d, fontes)).join('\n\n'),
    codigos: lista.map((d) => d.codigo),
    falhou,
  };
}

/** Códigos citados num texto de erro esperado (erro[E2003], aviso[W0101]). */
export const codigosEm = (texto: string) => [...texto.matchAll(/\b(?:erro|aviso|dica)\[([EWD]\d{4})\]/g)].map((m) => m[1]);

/** Sem espaços no fim das linhas nem linha vazia no fim, como o teste do livro compara. */
const limpo = (s: string) => s.replace(/[ \t]+$/gm, '').replace(/\n+$/, '');

/** A rodada bate com o texto do Aprender? Na saída, o texto inteiro; no erro, os mesmos códigos. */
export function confere(t: Trecho, r: Rodada) {
  if (t.erro) {
    const esperados = codigosEm(t.erroEsperado ?? '').filter((c) => c.startsWith('E'));
    return r.falhou && esperados.every((c) => r.codigos.includes(c));
  }
  return !r.falhou && limpo(r.saida) === limpo(t.saida ?? '');
}

