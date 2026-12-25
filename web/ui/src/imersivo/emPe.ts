// No telefone, uma lista ligada desce a tela: cada nó embaixo do anterior, com
// os nomes à esquerda. O núcleo desenha a lista deitada; aqui as mesmas peças,
// com as mesmas chaves, mudam de lugar.
import type { Cena, Desenho, Peca } from './rastro';

const VAO = 24;
/** Uma letra de um nome, no tamanho em que o núcleo o mede. */
const LETRA = 7.4;
const prontas = new WeakMap<Cena, Cena>();

export function emPe(d: Desenho): Cena {
  if (d.roda) return d.roda.emPe;
  const c = d.cena!;
  if (d.forma !== 'lista' && d.forma !== 'lista_dupla') return c;
  let r = prontas.get(c);
  if (!r) prontas.set(c, (r = virar(c, d.apontam ?? [])));
  return r;
}

function virar(c: Cena, apontam: [string, string][]): Cena {
  // os andares de uma lista de saltos só se entendem deitados
  if (c.pecas.some((q) => /\.p\d+$/.test(q.chave ?? ''))) return c;
  const nos = c.pecas.filter((q) => q.tipo === 'caixa' && q.papel !== 'ponteiro' && !!q.chave);
  if (!nos.length) return c;
  const alto = Math.min(...nos.map((q) => q.y!));
  const daFila = nos.filter((q) => q.y! < alto + 4).sort((a, b) => a.x! - b.x!);
  const soltos = nos.filter((q) => q.y! >= alto + 4).sort((a, b) => a.y! - b.y! || a.x! - b.x!);
  const nomes = new Map<string, string[]>();
  for (const [nome, chave] of apontam) nomes.set(chave, [...(nomes.get(chave) ?? []), nome]);

  const largura = Math.max(...nos.map((q) => q.largura!));
  const altura = nos[0].altura!;
  const margem = Math.max(24, ...daFila.map((q) => Math.max(0, ...(nomes.get(q.chave!) ?? []).map((n) => n.length)) * LETRA + 14));
  const centro = margem + largura / 2;
  const passo = altura + VAO;
  const onde = new Map<string, { x: number; y: number; w: number; coluna: number; i: number }>();
  daFila.forEach((q, i) => onde.set(q.chave!, { x: centro, y: 26 + altura / 2 + i * passo, w: q.largura!, coluna: 0, i }));

  // ligações: `a>b` é o próximo de a, e `b<a` o anterior de a
  const ligas = c.pecas.flatMap((q) => {
    const m = q.tipo === 'linha' ? /^([^<>]+)([<>])([^<>]+)$/.exec(q.chave ?? '') : null;
    return m ? [{ q, de: m[2] === '>' ? m[1] : m[3], para: m[2] === '>' ? m[3] : m[1], volta: m[2] === '<' }] : [];
  });
  // quem não está na fila fica ao lado, na altura de quem ele aponta
  const lado = centro + largura + 46;
  let livre = 26 + altura / 2;
  for (const q of soltos) {
    const alvo = ligas.find((l) => l.de === q.chave && onde.has(l.para) && onde.get(l.para)!.coluna === 0);
    const y = Math.max(livre, alvo ? onde.get(alvo.para)!.y : 0);
    onde.set(q.chave!, { x: lado, y, w: q.largura!, coluna: 1, i: Math.round(y) });
    livre = y + passo;
  }

  const dupla = ligas.some((l) => l.volta) || c.pecas.some((q) => /\.a$/.test(q.chave ?? ''));
  const pecas: Peca[] = [];
  let direita = centro + largura / 2;
  let fundo = Math.max(...[...onde.values()].map((o) => o.y)) + altura / 2;
  let desvios = 0;
  for (const { q, de, para, volta } of ligas) {
    const [a, b] = [onde.get(de), onde.get(para)];
    if (!a || !b) continue;
    // uma roda de dois: a volta não corre por cima da ida
    const deDois = !dupla && ligas.some((l) => l.de === para && l.para === de);
    const dx = dupla ? (volta ? 8 : -8) : 0;
    let pontos: [number, number][];
    if (a.coluna === b.coluna && Math.abs(a.y - b.y) <= passo + 1 && a !== b && !(deDois && b.y < a.y)) {
      const desce = Math.sign(b.y - a.y);
      pontos = [[a.x + dx, a.y + (desce * altura) / 2], [b.x + dx, b.y - (desce * altura) / 2]];
    } else if (a.coluna !== b.coluna) {
      const vai = Math.sign(b.x - a.x);
      pontos = [[a.x + (vai * a.w) / 2, a.y - dx / 2], [b.x - (vai * b.w) / 2, b.y - dx / 2]];
    } else {
      // a volta de uma roda, ou um nó pulado, passa por fora
      const fora = Math.max(a.x + a.w / 2, b.x + b.w / 2) + 14 + 9 * desvios++;
      pontos = [[a.x + a.w / 2, a.y], [fora, a.y], [fora, a === b ? a.y + altura : b.y - 5], [b.x + b.w / 2, a === b ? a.y + altura / 2 + 6 : b.y - 5]];
      direita = Math.max(direita, fora + 6);
    }
    pecas.push({ ...q, pontos: pontos.length === 2 ? [pontos[0], pontos[0], pontos[1], pontos[1]] : pontos });
  }
  for (const q of c.pecas) {
    const k = q.chave ?? '';
    const o = onde.get(k);
    if (o) {
      pecas.push({ ...q, x: o.x - o.w / 2, y: o.y - altura / 2 });
      direita = Math.max(direita, o.x + o.w / 2);
    } else if (q.tipo === 'texto' && q.texto === 'nulo') {
      // o fim da fila, embaixo; o começo de uma lista dupla, em cima; o de um solto, do lado dele
      const antes = /antes$/.test(k);
      const dono = k === 'nulo-depois' ? daFila.at(-1)! : k === 'nulo-antes' ? daFila[0] : nos.find((n) => k.startsWith(`${n.chave}.`));
      const p = dono && onde.get(dono.chave!);
      const linha = c.pecas.find((x) => x.chave === `${k}.l`);
      if (!p || !linha) continue;
      // o próximo de um nó no meio da fila é nulo: a seta para no vão
      const s = antes ? -1 : 1;
      const x = p.x + (dupla ? (antes ? 8 : -8) : 0);
      const y = p.y + (s * altura) / 2;
      const seguinte = [...onde.values()].some((z) => z !== p && z.coluna === p.coluna && Math.sign(z.y - p.y) === s && Math.abs(z.y - p.y) < passo + 1);
      pecas.push({ ...linha, pontos: [[x, y], [x, y + s * (seguinte ? 7 : 12)]] });
      pecas.push({ ...q, x: seguinte ? x + (antes ? 12 : -12) : p.x, y: seguinte ? y + s * 12 + 4 : y + s * 20 + 4, ancora: seguinte ? (antes ? 'start' : 'end') : 'middle' });
      if (!antes) fundo = Math.max(fundo, y + 26);
    }
  }
  for (const [chave, quais] of nomes) {
    const o = onde.get(chave);
    if (!o) continue;
    quais.forEach((nome, i) => {
      const q = c.pecas.find((x) => x.tipo === 'texto' && x.chave === `nome:${nome}`);
      if (!q) return;
      const y = o.y + 4 + (i - (quais.length - 1) / 2) * 15.5;
      pecas.push(o.coluna ? { ...q, x: o.x + o.w / 2 + 8, y, ancora: 'start' } : { ...q, x: o.x - o.w / 2 - 8, y, ancora: 'end' });
      if (o.coluna) direita = Math.max(direita, o.x + o.w / 2 + 12 + nome.length * LETRA);
    });
  }
  return { ...c, largura: direita + 10, altura: fundo + 12, pecas };
}

/** `deUm`: algum filho sozinho fica de um lado do pai. */
type Recuada = Cena & { deUm?: boolean };
const deLadoProntas = new WeakMap<Cena, Recuada | null>();
/**
 * Uma árvore larga, numa tela em pé, vira uma lista recuada, como as pastas de
 * um computador: cada nó numa linha, os filhos embaixo dele e mais para dentro,
 * o que ele guarda e quem aponta para ele à direita.
 */
export function deLado(d: Desenho): Recuada | null {
  const c = d.cena!;
  let r = deLadoProntas.get(c);
  if (r === undefined) deLadoProntas.set(c, (r = recuar(c, d.apontam ?? [])));
  return r;
}
/** Quanto cada geração entra para a direita. */
const RECUO = 34;

function recuar(c: Cena, apontam: [string, string][]): Recuada | null {
  const nos = new Map(c.pecas.filter((q) => /^o\d+$/.test(q.chave ?? '') && (q.tipo === 'circulo' || q.tipo === 'caixa')).map((q) => [q.chave!, q]));
  if (nos.size < 4) return null;
  const meio = (q: Peca) => (q.tipo === 'circulo' ? q.cx! : q.x! + q.largura! / 2);
  const filhos = new Map<string, string[]>();
  const temPai = new Set<string>();
  const linhas = new Map<string, Peca>();
  for (const q of c.pecas) {
    if (q.tipo !== 'linha') continue;
    const [, a, b] = /^(o\d+)>(o\d+)$/.exec(q.chave ?? '') ?? [];
    if (!nos.has(a) || !nos.has(b) || temPai.has(b)) return null;
    temPai.add(b);
    linhas.set(b, q);
    filhos.set(a, [...(filhos.get(a) ?? []), b]);
  }
  const notas = new Map<string, Peca[]>();
  for (const q of c.pecas) {
    if (q.tipo === 'linha' || nos.has(q.chave ?? '')) continue;
    const dono = /^(o\d+)\.r\d*$/.exec(q.chave ?? '')?.[1] ?? apontam.find(([nome]) => q.chave === `nome:${nome}`)?.[1];
    if (q.tipo !== 'texto' || !dono || !nos.has(dono)) return null;
    notas.set(dono, [...(notas.get(dono) ?? []), q]);
  }
  const daEsquerda = (xs: string[]) => xs.sort((a, b) => meio(nos.get(a)!) - meio(nos.get(b)!));
  const pecas: Peca[] = [];
  const altura = Math.max(...[...nos.values()].map((q) => (q.tipo === 'circulo' ? q.r! * 2 : q.altura!)));
  let [y, largura, feitos] = [24, 0, 0];
  const por = (k: string, x: number) => {
    const q = nos.get(k)!;
    const w = q.tipo === 'circulo' ? q.r! * 2 : q.largura!;
    const cy = y + altura / 2;
    pecas.push(q.tipo === 'circulo' ? { ...q, cx: x + w / 2, cy } : { ...q, x, y: cy - q.altura! / 2 });
    let dir = x + w + 7;
    // as notas primeiro: os nomes vão e vêm, e elas ficam no lugar
    for (const n of (notas.get(k) ?? []).sort((a, b) => Number(!!a.ativo) - Number(!!b.ativo))) {
      pecas.push({ ...n, x: dir, y: cy + 4, ancora: 'start' });
      dir += n.texto!.length * (n.ativo ? LETRA : 6.8) + 9;
    }
    largura = Math.max(largura, dir);
    y += altura + 6;
    feitos++;
    const desce = x + Math.min(16, w / 2);
    for (const f of daEsquerda(filhos.get(k) ?? [])) {
      const alvo = y + altura / 2;
      pecas.push({ ...linhas.get(f)!, pontos: [[desce, cy + altura / 2], [desce, alvo], [x + RECUO, alvo]] });
      por(f, x + RECUO);
    }
  };
  for (const r of daEsquerda([...nos.keys()].filter((k) => !temPai.has(k)))) por(r, 10);
  // um filho sozinho e de lado: a posição dele quer dizer alguma coisa
  const deUm = [...filhos].some(([a, fs]) => fs.length === 1 && Math.abs(meio(nos.get(a)!) - meio(nos.get(fs[0])!)) > 6);
  return feitos === nos.size ? { ...c, largura: largura + 6, altura: y + 4, pecas, ...(deUm ? { deUm } : {}) } : null;
}
