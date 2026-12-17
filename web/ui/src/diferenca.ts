// Comparação linha a linha de dois textos (algoritmo de Myers, O(ND)), para o
// histórico local de arquivos. Devolve os trechos iguais, tirados e postos, e
// as linhas lado a lado para a vista em duas colunas.

export type Trecho = { tipo: 'igual' | 'tirado' | 'posto'; linhas: string[] };

/** Linha da vista lado a lado: número e texto de cada lado (vazio quando falta). */
export interface LinhaLado {
  tipo: 'igual' | 'tirado' | 'posto' | 'mudado';
  a?: { n: number; texto: string };
  b?: { n: number; texto: string };
}

function linhasDe(t: string): string[] {
  if (t === '') return [];
  const v = t.split('\n');
  if (v[v.length - 1] === '') v.pop();
  return v;
}

/** Caminho mais curto de edição entre `a` e `b` (Myers), em trechos. */
export function comparar(antes: string, depois: string): Trecho[] {
  const a = linhasDe(antes);
  const b = linhasDe(depois);
  // começo e fim iguais saem antes do algoritmo (o caso comum é uma mudança pequena)
  let ini = 0;
  while (ini < a.length && ini < b.length && a[ini] === b[ini]) ini++;
  let fa = a.length;
  let fb = b.length;
  while (fa > ini && fb > ini && a[fa - 1] === b[fb - 1]) {
    fa--;
    fb--;
  }
  const A = a.slice(ini, fa);
  const B = b.slice(ini, fb);
  const n = A.length;
  const m = B.length;
  const max = n + m;
  const v = new Int32Array(2 * max + 2);
  const rastro: Int32Array[] = [];
  let fim = -1;
  for (let d = 0; d <= max && fim < 0; d++) {
    rastro.push(v.slice());
    for (let k = -d; k <= d; k += 2) {
      let x = k === -d || (k !== d && v[max + k - 1] < v[max + k + 1]) ? v[max + k + 1] : v[max + k - 1] + 1;
      let y = x - k;
      while (x < n && y < m && A[x] === B[y]) {
        x++;
        y++;
      }
      v[max + k] = x;
      if (x >= n && y >= m) {
        fim = d;
        break;
      }
    }
  }
  // volta pelo rastro montando as operações de trás para a frente
  const ops: ('=' | '-' | '+')[] = [];
  let x = n;
  let y = m;
  for (let d = fim; d > 0; d--) {
    const vv = rastro[d];
    const k = x - y;
    const anterior = k === -d || (k !== d && vv[max + k - 1] < vv[max + k + 1]) ? k + 1 : k - 1;
    const px = vv[max + anterior];
    const py = px - anterior;
    while (x > px && y > py) {
      ops.push('=');
      x--;
      y--;
    }
    if (x === px) {
      ops.push('+');
      y--;
    } else {
      ops.push('-');
      x--;
    }
  }
  while (x > 0 && y > 0) {
    ops.push('=');
    x--;
    y--;
  }
  ops.reverse();
  const trechos: Trecho[] = [];
  const por = (tipo: Trecho['tipo'], linha: string) => {
    const u = trechos[trechos.length - 1];
    if (u && u.tipo === tipo) u.linhas.push(linha);
    else trechos.push({ tipo, linhas: [linha] });
  };
  for (let i = 0; i < ini; i++) por('igual', a[i]);
  let ia = 0;
  let ib = 0;
  for (const o of ops) {
    if (o === '=') {
      por('igual', A[ia++]);
      ib++;
    } else if (o === '-') por('tirado', A[ia++]);
    else por('posto', B[ib++]);
  }
  for (let i = fa; i < a.length; i++) por('igual', a[i]);
  return trechos;
}

/** Quantas linhas entraram e saíram. */
export function contar(trechos: Trecho[]) {
  let postas = 0;
  let tiradas = 0;
  for (const t of trechos) {
    if (t.tipo === 'posto') postas += t.linhas.length;
    else if (t.tipo === 'tirado') tiradas += t.linhas.length;
  }
  return { postas, tiradas };
}

/** Linhas lado a lado: um trecho tirado seguido de um posto vira linhas mudadas. */
export function ladoALado(trechos: Trecho[]): LinhaLado[] {
  const saida: LinhaLado[] = [];
  let na = 1;
  let nb = 1;
  for (let i = 0; i < trechos.length; i++) {
    const t = trechos[i];
    if (t.tipo === 'igual') {
      for (const l of t.linhas) saida.push({ tipo: 'igual', a: { n: na++, texto: l }, b: { n: nb++, texto: l } });
    } else if (t.tipo === 'tirado' && trechos[i + 1]?.tipo === 'posto') {
      const p = trechos[++i];
      const k = Math.max(t.linhas.length, p.linhas.length);
      for (let j = 0; j < k; j++) {
        const a = j < t.linhas.length ? { n: na++, texto: t.linhas[j] } : undefined;
        const b = j < p.linhas.length ? { n: nb++, texto: p.linhas[j] } : undefined;
        saida.push({ tipo: a && b ? 'mudado' : a ? 'tirado' : 'posto', a, b });
      }
    } else if (t.tipo === 'tirado') {
      for (const l of t.linhas) saida.push({ tipo: 'tirado', a: { n: na++, texto: l } });
    } else {
      for (const l of t.linhas) saida.push({ tipo: 'posto', b: { n: nb++, texto: l } });
    }
  }
  return saida;
}
