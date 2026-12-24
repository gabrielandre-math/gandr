// Confere uma explicação com a execução: os números e os nomes que ela cita
// têm de estar no que a gravação mostrou, e `maior vale 9` tem de ser verdade
// ali. O que não se confere assim (o motivo, a comparação) a tela diz que é
// da IA e pode errar.

export interface Conferencia {
  /** Quantos números e nomes foram achados na execução. */
  achados: number;
  /** O que a explicação cita e a execução não tem. */
  estranhos: string[];
  /** Um nome com um valor que ele não tem ali. */
  trocados: { nome: string; disse: string; vale: string[] }[];
}

/** Palavras do Gandr e valores escritos assim em qualquer programa. */
const DO_GANDR = new Set(
  'var const funcao função retorna se senao senão entao então enquanto para cada em de ate até passo faca faça repita escolha caso padrao padrão e ou nao não verdadeiro falso nulo novo classe isto construtor escreva leia inteiro real texto logico lógico caractere vetor tamanho pare continue fimse fimpara fimenquanto gandr tente capture lance'.split(' '),
);
const NUMERO = /(?:^|[^\p{L}\d_.,])(-?\d+(?:[.,]\d+)*)(?![\p{L}\d_ªº°])/gu;

const canonico = (t: string): string[] => {
  const limpo = t.replace(/^-/, '');
  const formas = [limpo.replace(',', '.')];
  // 1.200 é mil e duzentos para quem lê
  if (/^\d{1,3}(\.\d{3})+(,\d+)?$/.test(limpo)) formas.push(limpo.replace(/\./g, '').replace(',', '.'));
  return formas.map((x) => String(Number(x))).filter((x) => x !== 'NaN');
};
const numerosDe = (t: string): Set<string> => new Set([...t.matchAll(/\d+(?:[.,]\d+)*/g)].flatMap((m) => [...canonico(m[0]), ...m[0].split(/[.,]/).map((x) => String(Number(x)))]));
const nomesDe = (t: string): Set<string> => new Set((t.match(/[\p{L}_][\p{L}\d_]*/gu) ?? []).map((x) => x.toLowerCase()));

const CONTA = /(-?\d+(?:[.,]\d+)?)\s*(\+|-|−|\*|×|x|\/|÷|%)\s*(-?\d+(?:[.,]\d+)?)\s*(?:=|é|dá|igual a)\s*(-?\d+(?:[.,]\d+)?)/gu;
const calcular = (a: number, op: string, b: number) => (op === '+' ? a + b : /[-−]/.test(op) ? a - b : /[*×x]/.test(op) ? a * b : op === '%' ? a % b : a / b);

const VALE = /(`?)([\p{L}_][\p{L}\d_]*)`?\s+(?:agora |já |ainda |só |também )?(?:vale|valia|é|era|está em|estava em|guarda|guardava|fica em|ficou em|fica|ficou|virou|vira|passa a (?:ser|valer)|passou a (?:ser|valer))\s+(?:o |a )?(?:valor |número )?(-?\d+(?:[.,]\d+)?)(?![\p{L}\d]|\s+(?:vezes|posiç|valor|número|passo|item|itens|letra))/gu;

/**
 * `sabido` é tudo o que foi no pedido: os fatos, o código e a pergunta.
 * `valores` diz o que cada variável valeu naquele pedaço da execução.
 */
export function conferir(resposta: string, sabido: string, valores: Map<string, Set<string>>, linhasDoCodigo: number): Conferencia {
  const r: Conferencia = { achados: 0, estranhos: [], trocados: [] };
  const [numeros, nomes] = [numerosDe(sabido), nomesDe(sabido)];
  // o número do marco e o de uma lista não são valores
  let texto = resposta.replace(/^\s*(?:\[\d+\]|\d+[.)])\s*/gm, '');
  // uma conta certa com números da execução vale, mesmo que o resultado não apareça lá
  for (const [, a, op, b, c] of texto.matchAll(CONTA)) {
    const [x, y, z] = [a, b, c].map((n) => Number(n.replace(',', '.')));
    if (Math.abs(calcular(x, op, y) - z) < 0.006 && [a, b].every((n) => canonico(n).some((k) => numeros.has(k)))) canonico(c).forEach((k) => numeros.add(k));
  }
  const estranho = (t: string) => {
    if (!r.estranhos.includes(t)) r.estranhos.push(t);
  };
  // `linha 7` só precisa existir
  texto = texto.replace(/\blinhas?\s+(\d+)(?:\s*(?:e|a|até)\s*(\d+))?/giu, (_, a, b) => {
    for (const n of [a, b]) if (n !== undefined) Number(n) >= 1 && Number(n) <= linhasDoCodigo ? r.achados++ : estranho(`linha ${n}`);
    return ' ';
  });
  const semCodigo = texto.replace(/```[\s\S]*?```/g, ' ');
  for (const [, dentro] of semCodigo.matchAll(/`([^`\n]+)`/g))
    for (const nome of dentro.replace(/"[^"]*"/g, ' ').match(/[\p{L}_][\p{L}\d_]*/gu) ?? []) nomes.has(nome.toLowerCase()) || DO_GANDR.has(nome.toLowerCase()) ? r.achados++ : estranho(nome);
  for (const [, n] of semCodigo.matchAll(NUMERO)) canonico(n).some((k) => numeros.has(k)) ? r.achados++ : estranho(n);
  for (const [, crase, nome, disse] of semCodigo.matchAll(VALE)) {
    const tem = valores.get(nome);
    // `a é 3`: sem as crases, pode ser só um artigo
    if (!tem?.size || (!crase && nome.length === 1 && /[aeo]/.test(nome))) continue;
    const vale = [...tem].filter((x) => /^-?\d/.test(x));
    const n = Number(disse.replace(',', '.'));
    if (vale.length && !vale.some((x) => Math.abs(Number(x) - n) < 0.006) && !r.trocados.some((x) => x.nome === nome && x.disse === disse)) r.trocados.push({ nome, disse, vale: vale.slice(0, 3) });
  }
  return r;
}

/** `[1] texto` por marco. Vazio quando a resposta não veio nesse formato. */
export function porMarco(resposta: string, quantos: number): string[] {
  const partes = [...resposta.matchAll(/^\s*(?:[*#_\-\s]*)\[(\d+)\](?:\*\*|__)?[:.\s]*([\s\S]*?)(?=^\s*[*#_\-\s]*\[\d+\]|$(?![\s\S]))/gm)];
  const xs: string[] = [];
  for (const [, n, t] of partes) {
    const i = Number(n) - 1;
    if (i >= 0 && i < quantos && t.trim()) xs[i] = xs[i] ? `${xs[i]}\n\n${t.trim()}` : t.trim();
  }
  const cheios = xs.filter(Boolean).length;
  return cheios >= Math.min(2, quantos) ? Array.from({ length: quantos }, (_, i) => xs[i] ?? '') : [];
}
