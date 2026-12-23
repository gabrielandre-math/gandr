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

const compactoUm = new Intl.NumberFormat('pt-BR', { notation: 'compact', compactDisplay: 'long', maximumSignificantDigits: 1 });

/** Um número redondo para ler numa frase: 140; 3 mil; 300 milhões; 2 trilhões. */
export function redondo(v: number) {
  if (!isFinite(v)) return '';
  if (v < 1000) return arredondar(Math.round(v)).toLocaleString('pt-BR');
  return compactoUm.format(v);
}

/** "2 trilhões de operações", "3 mil operações", "140 operações". */
export function operacoesRedondas(v: number) {
  const t = redondo(v);
  return `${t}${/ (milh|bilh|trilh|quatrilh)/.test(t) ? ' de' : ''} ${t === '1' ? 'operação' : 'operações'}`;
}

/** Uma duração por extenso, arredondada: menos de 1 milissegundo, 130 milissegundos, 10 segundos, 15 horas. */
export function duracaoPorExtenso(ms: number) {
  const n = (v: number, um: string, varios: string) => {
    const r = v < 10 ? Math.round(v) : arredondar(Math.round(v));
    return `${r.toLocaleString('pt-BR')} ${r === 1 ? um : varios}`;
  };
  if (!isFinite(ms)) return '';
  if (ms < 1) return 'menos de 1 milissegundo';
  if (ms < 1000) return n(ms, 'milissegundo', 'milissegundos');
  const s = ms / 1000;
  if (s < 60) return n(s, 'segundo', 'segundos');
  if (s < 3600) return n(s / 60, 'minuto', 'minutos');
  if (s < 86400) return n(s / 3600, 'hora', 'horas');
  if (s < 86400 * 365) return n(s / 86400, 'dia', 'dias');
  const anos = s / (86400 * 365);
  if (anos < 1000) return n(anos, 'ano', 'anos');
  const t = redondo(anos);
  return `${t}${/ (milh|bilh|trilh|quatrilh)/.test(t) ? ' de' : ''} anos`;
}

/**
 * Um gerador de exemplo, entradaNome(n, ordem), para uma função que o editor
 * não sabe medir sozinho. Monta os vetores de inteiros conforme a ordem e dá
 * aos inteiros um valor pelo nome (ini 0, meio no meio, fim n - 1, o resto n).
 * Com parâmetros de outros tipos devolve um esqueleto para o aluno completar.
 */
export function geradorDeExemplo(nome: string, parametros: { nome: string; tipo: string }[]) {
  const gerador = `entrada${nome[0].toUpperCase()}${nome.slice(1)}`;
  const cabeca = [
    `// Devolve a entrada de ${nome} para o tamanho n.`,
    '// ordem vem como "aleatória", "ordenada" ou "invertida".',
    `funcao ${gerador}(n: inteiro, ordem: texto) {`,
  ];
  const tipo = (t: string) => t.replace(/\s/g, '');
  const conhecidos = parametros.length > 0 && parametros.every((p) => tipo(p.tipo) === 'inteiro[]' || tipo(p.tipo) === 'inteiro');
  if (!conhecidos) {
    return [...cabeca, '    // monte aqui os argumentos para o tamanho n', `    retorna ${parametros.length > 1 ? `(${parametros.map((p) => p.nome).join(', ')})` : parametros[0]?.nome ?? '0'};`, '}'].join('\n');
  }
  const corpo: string[] = [];
  let primeiroVetor = true;
  const valores = parametros.map((p) => {
    if (tipo(p.tipo) === 'inteiro[]') {
      corpo.push(`    var ${p.nome}: inteiro[] = [];`);
      if (primeiroVetor) {
        corpo.push(
          '    para i de 0 ate n - 1 {',
          `        se ordem == "ordenada" { ${p.nome}.adicionar(i); }`,
          `        senao se ordem == "invertida" { ${p.nome}.adicionar(n - i); }`,
          `        senao { ${p.nome}.adicionar((i * 7919) % n); }`,
          '    }',
        );
        primeiroVetor = false;
      } else {
        corpo.push(`    para i de 0 ate n - 1 { ${p.nome}.adicionar(0); }`);
      }
      return p.nome;
    }
    const k = p.nome.toLowerCase();
    if (/^(ini|inicio|início|esq|esquerda|baixo|lo|de)$/.test(k)) return '0';
    if (/^(fim|dir|direita|alto|hi|ate|até)$/.test(k)) return 'n - 1';
    if (/^(meio|m)$/.test(k)) return '(n - 1) / 2';
    return 'n';
  });
  return [...cabeca, ...corpo, `    retorna ${valores.length > 1 ? `(${valores.join(', ')})` : valores[0]};`, '}'].join('\n');
}
