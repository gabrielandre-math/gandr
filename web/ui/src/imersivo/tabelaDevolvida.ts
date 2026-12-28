// `retorna [[a + b, a - b], [c, d]]`: a tabela nasce na própria linha e nenhuma
// variável a guarda. Ela enche casa por casa, com a conta de cada uma, e
// continua à vista enquanto quem chamou usa o resultado.
import { valorDe } from './prontas';
import { ehRef, type Conta, type Desenho, type Passo, type Valor } from './rastro';

export interface TabelaDevolvida {
  id: number;
  linhas: Valor[][];
  /** As contas de cada casa, na ordem em que a linha as fez. */
  contas: NonNullable<Conta['calculos']>[];
}
/** Mais linhas ou colunas do que isto tomariam a cena. */
const MAIOR = 6;

/** As partes separadas por vírgula entre os colchetes de fora: `[a, [b, c]]` tem duas. */
function partesDe(t: string): string[] | null {
  t = t.trim();
  if (t[0] !== '[') return null;
  const partes: string[] = [];
  let [fundo, de, texto] = [0, 1, false];
  for (let i = 0; i < t.length; i++) {
    const c = t[i];
    if (c === '"') texto = !texto;
    if (texto) continue;
    if ('([{'.includes(c)) fundo++;
    else if (')]}'.includes(c)) fundo--;
    if (fundo === 0 || (fundo === 1 && c === ',')) {
      partes.push(t.slice(de, i).trim());
      de = i + 1;
      if (!fundo) return partes.filter((x, k) => x || k < partes.length - 1);
    }
  }
  return null;
}
const casasDe = (t: string): string[][] | null => {
  const linhas = partesDe(t)?.map(partesDe);
  return linhas && linhas.length > 1 && linhas.length <= MAIOR && linhas.every((l) => l && l.length > 1 && l.length <= MAIOR && l.length === linhas[0]!.length) ? (linhas as string[][]) : null;
};
const semVaos = (t: string) => t.replace(/\s+/g, '');

/** A tabela escrita no `retorna` da linha, ou nada: `fonte` é o código dali para baixo. */
function tabelaDevolvida(c: Conta, fonte: string, p: Passo): TabelaDevolvida | null {
  if (!c.calculos?.length || !c.deu?.startsWith('[[') || !/^retorna\s*\[\s*\[/.test(fonte)) return null;
  const [escritas, valores] = [casasDe(fonte.slice(7)), casasDe(c.deu)];
  if (!escritas || !valores || escritas.length !== valores.length || escritas[0].length !== valores[0].length) return null;
  let n = 0;
  const contas = escritas.flat().map((t) => {
    const suas: NonNullable<Conta['calculos']> = [];
    while (n < c.calculos!.length && semVaos(t).includes(semVaos(c.calculos![n].texto))) suas.push(c.calculos![n++]);
    return suas;
  });
  return n === c.calculos.length ? { id: 4e9 + c.passo * (MAIOR + 1), linhas: valores.map((l) => l.map((t) => valorDe(t, p))), contas } : null;
}

/** O passo com as primeiras `prontas` casas da tabela. Uma tabela igual que já tem nome na cena fica no lugar dela. */
export function comTabela(p: Passo, t: TabelaDevolvida, prontas = Infinity): Passo {
  const [largura, igual] = [t.linhas[0].length, (a: Valor, b?: Valor) => a.texto === b?.texto];
  const jaTem = p.desenhos.some((d) => d.id !== t.id && d.forma === 'matriz' && d.grade?.length === t.linhas.length && t.linhas.every((l, i) => l.every((v, j) => igual(v, p.montao[String(d.grade![i])]?.itens?.[j]))));
  if (jaTem || prontas < 1) return p;
  const linhas = t.linhas.map((l, i) => l.slice(0, Math.max(0, prontas - i * largura))).filter((l) => l.length);
  const grade = linhas.map((_, i) => t.id + 1 + i);
  const montao = { ...p.montao, [String(t.id)]: { tipo: 'vetor', itens: grade.map((ref) => ({ ref })) } };
  linhas.forEach((itens, i) => (montao[String(grade[i])] = { tipo: 'vetor', itens }));
  const d: Desenho = { id: t.id, forma: 'matriz', grade, nomes: ['resultado'], marcas: { lidas: [], escritas: [], passadas: [], linhas: [] }, apontados: [] };
  return { ...p, montao, desenhos: [...p.desenhos.filter((x) => x.id !== t.id), d], cobertas: [...(p.cobertas ?? []), t.id, ...grade] };
}
/** Marca o passo em que cada tabela dessas é escrita. */
export function anotarDevolvidas(passos: Passo[], linhas: (arquivo?: string) => string[]) {
  for (let k = 0; k + 1 < passos.length; k++) {
    const a = passos[k];
    const c = passos[k + 1].contas.find((x) => x.passo === a.passo && x.papel === 'retorna' && x.deu?.startsWith('[['));
    if (!c) continue;
    const fonte = linhas(c.arquivo).slice(c.linha - 1, c.linha + 30).map((x) => x.replace(/\/\/[^"]*$/, '')).join('\n').slice(c.coluna - 1);
    const t = tabelaDevolvida(c, fonte, a);
    // um objeto na tabela já tem o desenho dele
    if (t?.linhas.every((l) => l.every((v) => !ehRef(v) && v.tipo !== 'composto'))) a.devolve = t;
  }
}
