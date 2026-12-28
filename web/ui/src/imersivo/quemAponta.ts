// Os nomes que apontam para as peças de um desenho do núcleo, levados de um
// passo para o outro: a função acabou, mas a linha que se vê ainda é dela.
import { donosDosTextos, noDoNome, semBaterEmOutro } from './nomes';
import type { Desenho, Peca } from './rastro';

const centro = (q: Peca): [number, number] => (q.tipo === 'circulo' ? [q.cx!, q.cy!] : [q.x! + (q.largura ?? 0) / 2, q.y! + (q.altura ?? 0) / 2]);
const doNome = (nome: string) => (q: Peca) => q.chave === `nome:${nome}` || q.chave === `nome:${nome}.l`;
const andar = (q: Peca, dx: number, dy: number): Peca => ({
  ...q,
  ...(q.x === undefined ? {} : { x: q.x + dx, y: q.y! + dy }),
  ...(q.cx === undefined ? {} : { cx: q.cx + dx, cy: q.cy! + dy }),
  ...(q.pontos ? { pontos: q.pontos.map(([x, y]): [number, number] => [x + dx, y + dy]) } : {}),
});

/**
 * O desenho `d` com os nomes que `antes` tinha e ele já não tem, cada um do
 * mesmo lado da peça a que aponta. Os que dizem uma posição (`j` na árvore de
 * um vetor) ficam no lugar, mesmo quando é outro o valor que está nele:
 * `posicao` diz a chave de quem está lá, ou vazio quando só o lugar se sabe.
 */
export function comOsNomesDe(d: Desenho, antes: Desenho, posicao: (nome: string) => string | null = () => null): Desenho {
  const faltam = (antes.apontam ?? []).filter(([nome]) => !d.apontam?.some(([n]) => n === nome));
  if (!d.cena || !antes.cena || !faltam.length || d.cena === antes.cena) return d;
  let pecas = d.cena.pecas;
  const ficam: [string, string][] = [];
  for (const [nome, chave] of faltam) {
    const mais = antes.cena.pecas.filter(doNome(nome));
    const texto = mais.find((q) => q.tipo === 'texto');
    const la = noDoNome(antes.cena.pecas, chave, texto);
    const lugar = posicao(nome);
    const noLugar = pecas.find((q) => lugar && q.chave === lugar) ?? (la && lugar !== null ? pecas.find((q) => q.tipo === la.tipo && q.chave && Math.hypot(centro(q)[0] - centro(la)[0], centro(q)[1] - centro(la)[1]) < 1) : undefined);
    const aqui = noLugar ?? pecas.find((q) => q.chave === chave);
    if (!la || !aqui || !texto) continue;
    const [[x0, y0], [x1, y1]] = [centro(la), centro(aqui)];
    const reto = andar(texto, x1 - x0, y1 - y0);
    const aoLado = semBaterEmOutro(reto, pecas, aqui.chave!, donosDosTextos({ apontam: [...(d.apontam ?? []), ...ficam] }), [x1, y1]);
    const novo = aoLado ?? reto;
    // no lugar dele há uma peça: escrito em cima dela, ninguém o leria
    const meia = novo.texto!.length * 3.8;
    const [cx, cy] = [novo.x! + (novo.ancora === 'start' ? meia : novo.ancora === 'end' ? -meia : 0), novo.y!];
    const tapa = (q: Peca) => (q.tipo === 'caixa' ? [q.largura! / 2, q.altura! / 2] : q.tipo === 'circulo' ? [q.r!, q.r!] : [0, 0]);
    if (pecas.some((q) => tapa(q)[0] && Math.abs(centro(q)[0] - cx) < tapa(q)[0] + meia && Math.abs(centro(q)[1] - cy) < tapa(q)[1] + 2)) continue;
    // outros nomes já estão ali: vai para fora da fila deles, sem mais uma seta
    const nomes = pecas.filter((q) => q.tipo === 'texto' && q.chave?.startsWith('nome:') && Math.abs(q.x! - novo.x!) < Math.max(40, (q.texto!.length + novo.texto!.length) * 3.8 + 4));
    const sentido = novo.y! < y1 ? -1 : 1;
    let y = novo.y!;
    for (let ja = aoLado ? undefined : nomes.find((q) => Math.abs(q.y! - y) < 14); ja; ja = nomes.find((q) => Math.abs(q.y! - y) < 14)) y = ja.y! + 15 * sentido;
    pecas = aoLado || y !== novo.y ? [...pecas, { ...novo, y }] : [...pecas, novo, ...mais.filter((q) => q !== texto).map((q) => andar(q, x1 - x0, y1 - y0))];
    ficam.push([nome, aqui.chave!]);
  }
  if (!ficam.length) return d;
  const ys = pecas.flatMap((q) => (q.tipo === 'texto' && q.chave?.startsWith('nome:') ? [q.y!] : []));
  // o que ficaria para fora de cima empurra o desenho inteiro para baixo
  const falta = Math.max(0, 14 - Math.min(...ys));
  if (falta) pecas = pecas.map((q) => andar(q, 0, falta));
  return { ...d, apontam: [...(d.apontam ?? []), ...ficam], cena: { largura: d.cena.largura, altura: Math.max(d.cena.altura + falta, Math.max(...ys) + falta + 6), pecas } };
}
