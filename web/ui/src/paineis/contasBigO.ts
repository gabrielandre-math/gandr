// As contas da análise do Big O: o expoente medido (a inclinação na escala
// logarítmica), o R² da ordem ajustada, quanto as operações crescem quando n
// cresce 10 vezes, onde duas curvas se cruzam e a projeção para um n maior.
// Sem React: o teste roda estas funções direto.
import type { MedidaBigO, PontoBigO } from '../estado';

/** f(n) de cada ordem, na mesma numeração do núcleo. */
export function valorDaOrdem(k: number, n: number) {
  const lg = Math.max(1, Math.log2(n));
  return [1, lg, n, n * Math.log2(Math.max(2, n)), n * n, n * n * n, 2 ** n][k] ?? n;
}

const ln = Math.log;

/**
 * O expoente k de operações ≈ c × nᵏ: a inclinação da reta de mínimos quadrados
 * de log(operações) contra log(n), na metade de cima dos tamanhos (é o
 * crescimento para n grande que interessa). Precisa de dois tamanhos.
 */
export function expoente(pontos: PontoBigO[]): number | null {
  const bons = pontos.filter((p) => p.n > 0 && p.operacoes > 0);
  if (bons.length < 2) return null;
  const usados = bons.length >= 6 ? bons.slice(Math.floor(bons.length / 2)) : bons.length >= 4 ? bons.slice(-3) : bons;
  const xs = usados.map((p) => ln(p.n));
  const ys = usados.map((p) => ln(p.operacoes));
  const mx = xs.reduce((a, b) => a + b, 0) / xs.length;
  const my = ys.reduce((a, b) => a + b, 0) / ys.length;
  let num = 0;
  let den = 0;
  for (let i = 0; i < xs.length; i++) {
    num += (xs[i] - mx) * (ys[i] - my);
    den += (xs[i] - mx) ** 2;
  }
  return den > 0 ? num / den : null;
}

/** A curva ajustada no ponto n (null sem ajuste ou para O(2ⁿ), que estoura). */
export function ajustado(m: MedidaBigO, n: number): number | null {
  const a = m.ajuste;
  if (!a || a.indice > 5) return null;
  return a.a * valorDaOrdem(a.indice, n) + a.b;
}

/**
 * R² da ordem ajustada, medido na escala logarítmica: 1 quer dizer que a
 * curva passa por todos os pontos. Na escala linear o maior n decide tudo e o
 * R² dá quase 1 para qualquer curva; no log cada tamanho pesa igual.
 */
export function r2(m: MedidaBigO): number | null {
  if (!m.ajuste || m.pontos.length < 3) return null;
  const pares = m.pontos
    .map((p) => [p.operacoes, ajustado(m, p.n)] as const)
    .filter(([y, f]) => y > 0 && f !== null && f > 0) as [number, number][];
  if (pares.length < 3) return null;
  const ys = pares.map(([y]) => ln(y));
  const media = ys.reduce((a, b) => a + b, 0) / ys.length;
  const total = ys.reduce((a, y) => a + (y - media) ** 2, 0);
  const resto = pares.reduce((a, [y, f]) => a + (ln(y) - ln(f)) ** 2, 0);
  if (total < 1e-12) return resto < 1e-9 ? 1 : 0;
  return Math.max(0, 1 - resto / total);
}

/** Quanto as operações crescem quando n cresce 10 vezes, no maior par medido (n e 10n). */
export function fatorDez(pontos: PontoBigO[]): { de: number; ate: number; fator: number } | null {
  for (let i = pontos.length - 1; i >= 0; i--) {
    const alto = pontos[i];
    const baixo = pontos.find((p) => p.n * 10 === alto.n);
    if (baixo && baixo.operacoes > 0) return { de: baixo.n, ate: alto.n, fator: alto.operacoes / baixo.operacoes };
  }
  return null;
}

/** Arredonda para dois algarismos significativos (55, 1.300, 0,031). */
export function arredondar(v: number) {
  if (!isFinite(v) || v === 0) return v;
  const p = 10 ** (Math.floor(Math.log10(Math.abs(v))) - 1);
  return Math.round(v / p) * p;
}

/** Um ponto onde duas curvas trocam de lugar: até n, `antes` faz menos operações. */
export interface Cruzamento {
  n: number;
  operacoes: number;
  antes: string;
  depois: string;
}

/**
 * Onde duas medidas trocam de lugar, nos tamanhos que as duas mediram. Entre
 * dois tamanhos vizinhos a troca é interpolada na escala logarítmica, que é
 * onde as curvas ficam quase retas.
 */
export function cruzamentos(a: MedidaBigO, b: MedidaBigO, ka: string, kb: string): Cruzamento[] {
  const comuns = a.pontos
    .map((p) => [p, b.pontos.find((q) => q.n === p.n)] as const)
    .filter(([p, q]) => q && p.operacoes > 0 && q.operacoes > 0) as [PontoBigO, PontoBigO][];
  const lista: Cruzamento[] = [];
  for (let i = 1; i < comuns.length; i++) {
    const [pa, qa] = comuns[i - 1];
    const [pb, qb] = comuns[i];
    const r0 = ln(pa.operacoes / qa.operacoes);
    const r1 = ln(pb.operacoes / qb.operacoes);
    if (r0 === 0 || r1 === 0 || Math.sign(r0) === Math.sign(r1)) continue;
    const t = r0 / (r0 - r1);
    const n = Math.exp(ln(pa.n) + (ln(pb.n) - ln(pa.n)) * t);
    const operacoes = Math.exp(ln(pa.operacoes) + (ln(pb.operacoes) - ln(pa.operacoes)) * t);
    // r0 < 0: antes do cruzamento a faz menos
    lista.push(r0 < 0 ? { n, operacoes, antes: ka, depois: kb } : { n, operacoes, antes: kb, depois: ka });
  }
  return lista;
}

/** Projeção das operações em n pela curva ajustada. */
export const projecao = ajustado;

/** Tempo estimado nesta máquina para fazer tantas operações, pelo último ponto medido. */
export function tempoEstimado(m: MedidaBigO, operacoes: number): number | null {
  const u = m.pontos[m.pontos.length - 1];
  if (!u || u.operacoes <= 0 || u.ms <= 0) return null;
  return (operacoes * u.ms) / u.operacoes;
}

const compactoLongo = new Intl.NumberFormat('pt-BR', { notation: 'compact', compactDisplay: 'long', maximumSignificantDigits: 2 });

/** 1,8 trilhão; 290 milhões; 4.500. */
export function grandeza(v: number) {
  if (v < 10_000) return Math.round(v).toLocaleString('pt-BR');
  return compactoLongo.format(v);
}

/** Uma duração em palavras: menos de 1 ms, 3,2 s, 4 min, 2 h, 3 dias, 120 anos. */
export function duracao(ms: number) {
  const f = (v: number) => v.toLocaleString('pt-BR', { maximumSignificantDigits: 2 });
  if (ms < 1) return 'menos de 1 ms';
  if (ms < 1000) return `${f(ms)} ms`;
  const s = ms / 1000;
  if (s < 60) return `${f(s)} s`;
  if (s < 3600) return `${f(s / 60)} min`;
  if (s < 86400) return `${f(s / 3600)} h`;
  if (s < 86400 * 365) return `${f(s / 86400)} dias`;
  return `${grandeza(s / (86400 * 365))} anos`;
}

/** Posição de cada ordem, da que cresce mais devagar para a mais rápida. */
export const ORDENS = ['O(1)', 'O(log n)', 'O(n)', 'O(n log n)', 'O(n²)', 'O(n³)', 'O(2ⁿ)'];
