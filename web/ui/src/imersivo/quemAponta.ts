// Os nomes que apontam para as peças de um desenho do núcleo, levados de um
// passo para o outro: a função acabou, mas a linha que se vê ainda é dela.
import type { Desenho, Peca } from './rastro';

const centro = (q: Peca): [number, number] => (q.tipo === 'circulo' ? [q.cx!, q.cy!] : [q.x! + (q.largura ?? 0) / 2, q.y! + (q.altura ?? 0) / 2]);
const doNome = (nome: string) => (q: Peca) => q.chave === `nome:${nome}` || q.chave === `nome:${nome}.l`;
const andar = (q: Peca, dx: number, dy: number): Peca => ({
  ...q,
  ...(q.x === undefined ? {} : { x: q.x + dx, y: q.y! + dy }),
  ...(q.cx === undefined ? {} : { cx: q.cx + dx, cy: q.cy! + dy }),
  ...(q.pontos ? { pontos: q.pontos.map(([x, y]): [number, number] => [x + dx, y + dy]) } : {}),
});

/** O desenho `d` com os nomes que `antes` tinha e ele já não tem, cada um do mesmo lado da peça a que aponta. */
export function comOsNomesDe(d: Desenho, antes: Desenho): Desenho {
  const faltam = (antes.apontam ?? []).filter(([nome]) => !d.apontam?.some(([n]) => n === nome));
  if (!d.cena || !antes.cena || !faltam.length || d.cena === antes.cena) return d;
  let pecas = d.cena.pecas;
  const ficam: [string, string][] = [];
  for (const [nome, chave] of faltam) {
    const [la, aqui] = [antes.cena.pecas, pecas].map((ps) => ps.find((q) => q.chave === chave));
    const mais = antes.cena.pecas.filter(doNome(nome));
    const texto = mais.find((q) => q.tipo === 'texto');
    if (!la || !aqui || !texto) continue;
    const [[x0, y0], [x1, y1]] = [centro(la), centro(aqui)];
    const novo = andar(texto, x1 - x0, y1 - y0);
    // no lugar dele nasceu uma peça: escrito em cima dela, ninguém o leria
    if (pecas.some((q) => q.tipo === 'caixa' && Math.abs(q.x! + q.largura! / 2 - novo.x!) < q.largura! / 2 + 4 + novo.texto!.length * 7 && Math.abs(q.y! + q.altura! / 2 - novo.y!) < q.altura! / 2)) continue;
    // outro nome já está ali: um em cima do outro, sem mais uma seta
    const ja = pecas.filter((q) => q.tipo === 'texto' && q.chave?.startsWith('nome:') && Math.abs(q.x! - novo.x!) < 40 && Math.abs(q.y! - novo.y!) < 14);
    const emCima = novo.y! < y1;
    pecas = ja.length ? [...pecas, { ...novo, y: emCima ? Math.min(...ja.map((q) => q.y!)) - 15 : Math.max(...ja.map((q) => q.y!)) + 15 }] : [...pecas, novo, ...mais.filter((q) => q !== texto).map((q) => andar(q, x1 - x0, y1 - y0))];
    ficam.push([nome, chave]);
  }
  if (!ficam.length) return d;
  const ys = pecas.flatMap((q) => (q.tipo === 'texto' && q.chave?.startsWith('nome:') ? [q.y!] : []));
  // o que ficaria para fora de cima empurra o desenho inteiro para baixo
  const falta = Math.max(0, 14 - Math.min(...ys));
  if (falta) pecas = pecas.map((q) => andar(q, 0, falta));
  return { ...d, apontam: [...(d.apontam ?? []), ...ficam], cena: { largura: d.cena.largura, altura: Math.max(d.cena.altura + falta, Math.max(...ys) + falta + 6), pecas } };
}
