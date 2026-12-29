// No telefone, uma lista ligada desce a tela: cada nó embaixo do anterior, com
// os nomes à esquerda. O núcleo desenha a lista deitada; aqui as mesmas peças,
// com as mesmas chaves, mudam de lugar.
import { desviar, desviarSoLinhas } from './desvio';
import { donosDosTextos, nomesDosNos, type Donos } from './nomes';
import { ehRef, type Cena, type Desenho, type Passo, type Peca } from './rastro';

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
  if (c.pecas.some((q) => q.tipo === 'linha' && q.pontos?.length === 2 && /^o\d+>o\d+$/.test(q.chave ?? ''))) return virarCorrentes(c, apontam);
  // um bloco com várias casas anda como um nó só
  const doBloco = (q: Peca) => /^(o\d+):./.exec(q.chave ?? '')?.[1];
  const blocos = new Map<string, Peca>();
  for (const q of c.pecas) {
    const dono = q.tipo === 'caixa' ? doBloco(q) : undefined;
    if (!dono) continue;
    const b = blocos.get(dono);
    blocos.set(dono, b ? { ...b, x: Math.min(b.x!, q.x!), largura: Math.max(b.x! + b.largura!, q.x! + q.largura!) - Math.min(b.x!, q.x!) } : { ...q, chave: dono });
  }
  const nos = [...c.pecas.filter((q) => q.tipo === 'caixa' && q.papel !== 'ponteiro' && !!q.chave && !doBloco(q)), ...blocos.values()];
  if (!nos.length) return c;
  const alto = Math.min(...nos.map((q) => q.y!));
  const daFila = nos.filter((q) => q.y! < alto + 4).sort((a, b) => a.x! - b.x!);
  const soltos = nos.filter((q) => q.y! >= alto + 4).sort((a, b) => a.y! - b.y! || a.x! - b.x!);
  const nomes = new Map<string, string[]>();
  // o texto de cada nome: o segundo `p` da cena tem a chave dele
  for (const { no, texto } of nomesDosNos({ apontam })) nomes.set(no, [...(nomes.get(no) ?? []), texto.slice(5)]);

  const largura = Math.max(...nos.map((q) => q.largura!));
  const altura = nos[0].altura!;
  const margem = Math.max(24, ...daFila.map((q) => Math.max(0, ...(nomes.get(q.chave!) ?? []).map((n) => n.length)) * LETRA + 14));
  const centro = margem + largura / 2;
  const passo = altura + VAO;
  const onde = new Map<string, { x: number; y: number; w: number; coluna: number; i: number }>();

  // ligações: `a>b` é o próximo de a, e `b<a` o anterior de a
  const ligas = c.pecas.flatMap((q) => {
    const m = q.tipo === 'linha' ? /^([^<>]+)([<>])([^<>]+)$/.exec(q.chave ?? '') : null;
    return m ? [{ q, de: m[2] === '>' ? m[1] : m[3], para: m[2] === '>' ? m[3] : m[1], volta: m[2] === '<' }] : [];
  });
  // cada `nulo`: de quem é e para que lado ele fica. Uma lista virada, que sobe, acaba em cima
  const nulos = c.pecas.flatMap((q) => {
    const linha = q.tipo === 'texto' && q.texto === 'nulo' ? c.pecas.find((x) => x.chave === `${q.chave}.l` || x.chave === (q.chave ?? '').replace(/(~\d+)$/, '.l$1')) : undefined;
    const [ini, fim] = [linha?.pontos?.[0], linha?.pontos?.at(-1)];
    if (!linha || !ini || !fim) return [];
    const dono = nos.find((n) => ini[1] > n.y! - 2 && ini[1] < n.y! + n.altura! + 2 && ini[0] > n.x! - 24 && ini[0] < n.x! + n.largura! + 24);
    return dono ? [{ q, linha, dono: dono.chave!, s: fim[0] < ini[0] - 1 || /antes/.test(q.chave ?? '') ? -1 : 1 }] : [];
  });
  const ligados = (a: string, b: string) => ligas.some((l) => (l.de === a && l.para === b) || (l.para === a && l.de === b));
  /** O vão até o de baixo: sem ligação, cabem nele os `nulo` dos dois. */
  const vaoAte = (a: string, b: string) => (ligados(a, b) ? passo : passo + 8 + 14 * nulos.filter((n) => (n.dono === a && n.s > 0) || (n.dono === b && n.s < 0)).length);
  let desce = 26 + altura / 2;
  daFila.forEach((q, i) => {
    onde.set(q.chave!, { x: centro, y: desce, w: q.largura!, coluna: 0, i });
    if (daFila[i + 1]) desce += vaoAte(q.chave!, daFila[i + 1].chave!);
  });
  // quem não está na fila fica ao lado, na altura de quem ele aponta
  const lado = centro + largura + 46;
  let livre = 26 + altura / 2;
  soltos.forEach((q, i) => {
    const alvo = ligas.find((l) => l.de === q.chave && onde.has(l.para) && onde.get(l.para)!.coluna === 0);
    const y = Math.max(livre, alvo ? onde.get(alvo.para)!.y : 0);
    onde.set(q.chave!, { x: lado, y, w: q.largura!, coluna: 1, i });
    livre = y + (soltos[i + 1] ? vaoAte(q.chave!, soltos[i + 1].chave!) : passo);
  });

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
    if (a.coluna === b.coluna && Math.abs(a.i - b.i) === 1 && Math.abs(a.y - b.y) <= passo + 15 && !(deDois && b.y < a.y)) {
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
    const bloco = doBloco(q);
    if (bloco && q.tipo === 'caixa') {
      const [b, em] = [blocos.get(bloco)!, onde.get(bloco)!];
      pecas.push({ ...q, x: em.x - em.w / 2 + q.x! - b.x!, y: em.y - altura / 2 });
      direita = Math.max(direita, em.x + em.w / 2);
      continue;
    }
    const o = onde.get(k);
    if (o) {
      pecas.push({ ...q, x: o.x - o.w / 2, y: o.y - altura / 2 });
      direita = Math.max(direita, o.x + o.w / 2);
    }
  }
  for (const { q, linha, dono, s } of nulos) {
    const p = onde.get(dono)!;
    // o próximo de um nó no meio da fila é nulo: a seta para no vão
    const x = p.x + (dupla ? 8 * -s : 0);
    const y = p.y + (s * altura) / 2;
    const aoLado = [...onde].some(([k, z]) => z.coluna === p.coluna && z.i === p.i + s && ligados(k, dono));
    pecas.push({ ...linha, pontos: [[x, y], [x, y + s * (aoLado ? 7 : 12)]] });
    pecas.push({ ...q, x: aoLado ? x - s * 12 : p.x, y: aoLado ? y + s * 17 + 4 : y + s * 20 + 4, ancora: aoLado ? (s < 0 ? 'start' : 'end') : 'middle' });
    if (s > 0) fundo = Math.max(fundo, y + 26);
  }
  for (const [chave, quais] of nomes) {
    // o índice de uma casa do bloco fica embaixo dela
    const daCasa = blocos.size ? pecas.find((q) => q.chave === chave && doBloco(q)) : undefined;
    if (daCasa) {
      quais.forEach((nome, i) => {
        const q = c.pecas.find((x) => x.tipo === 'texto' && x.chave === `nome:${nome}`);
        if (q) pecas.push({ ...q, x: daCasa.x! + daCasa.largura! / 2, y: daCasa.y! + altura + 12 + i * 15.5, ancora: 'middle' });
      });
      continue;
    }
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

/** Correntes em fileiras: cada uma desce a tela na sua coluna, e quem se liga de uma para a outra fica na mesma altura. */
function virarCorrentes(c: Cena, apontam: [string, string][]): Cena {
  const nos = c.pecas.filter((q) => q.tipo === 'caixa' && /^o\d+$/.test(q.chave ?? ''));
  const [w, h] = [Math.max(...nos.map((q) => q.largura!)), nos[0].altura!];
  const [xs, ys] = [(q: Peca) => q.x!, (q: Peca) => q.y!].map((de) => [...new Set(nos.map(de))].sort((a, b) => a - b));
  const nomes = nomesDosNos({ apontam }).map(({ no, texto }) => ({ no, nome: texto.slice(5) }));
  const primeiros = new Set(nos.filter((q) => q.y === ys[0]).map((q) => q.chave!));
  const largo = (em: boolean) => Math.max(0, ...nomes.filter((n) => primeiros.has(n.no) === em).map((n) => n.nome.length * LETRA + 14));
  const margem = Math.max(24, largo(true));
  const onde = new Map(nos.map((q) => [q.chave!, { x: margem + w / 2 + ys.indexOf(q.y!) * (w + 46), y: 26 + h / 2 + xs.indexOf(q.x!) * (h + VAO - 6) }]));
  const pecas = c.pecas.flatMap((q): Peca[] => {
    const o = onde.get(q.chave ?? '');
    if (o) return [{ ...q, x: o.x - w / 2, y: o.y - h / 2, largura: w }];
    const [, de, para] = q.tipo === 'linha' ? (/^(o\d+)>(o\d+)$/.exec(q.chave ?? '') ?? []) : [];
    const [a, b] = [onde.get(de), onde.get(para)];
    if (!a || !b) return [];
    return [{ ...q, pontos: a.x === b.x ? [[a.x, a.y + h / 2], [b.x, b.y - h / 2]] : [[a.x + w / 2, a.y], [b.x - w / 2, b.y]] }];
  });
  const postos = new Map<string, number>();
  for (const { no, nome } of nomes) {
    const [o, q] = [onde.get(no), c.pecas.find((x) => x.tipo === 'texto' && x.chave === `nome:${nome}`)];
    if (!o || !q) continue;
    const quantos = nomes.filter((n) => n.no === no).length;
    const i = postos.get(no) ?? 0;
    postos.set(no, i + 1);
    // a ligação que vai para a outra coluna já ocupa o lado do nó
    const sai = !primeiros.has(no) && pecas.some((x) => x.tipo === 'linha' && x.chave!.startsWith(`${no}>`) && x.pontos![1][0] > o.x);
    const y = o.y + 4 + (sai ? -12 - (quantos - 1 - i) * 15.5 : (i - (quantos - 1) / 2) * 15.5);
    pecas.push(primeiros.has(no) ? { ...q, x: o.x - w / 2 - 8, y, ancora: 'end' } : { ...q, x: o.x + w / 2 + 8, y, ancora: 'start' });
  }
  const postosDosNos = [...onde.values()];
  return { ...c, largura: Math.max(...postosDosNos.map((o) => o.x)) + w / 2 + Math.max(10, largo(false)), altura: Math.max(...postosDosNos.map((o) => o.y)) + h / 2 + 12, pecas };
}

/** `deUm`: algum filho sozinho fica de um lado do pai. `poucos`: com menos de quatro nós, ela só é lista se mais tarde for. */
type Recuada = Cena & { deUm?: boolean; deDois?: boolean; poucos?: boolean };
const deLadoProntas = new WeakMap<Cena, Recuada | null>();
/**
 * Uma árvore larga, numa tela em pé, vira uma lista recuada, como as pastas de
 * um computador: cada nó numa linha, os filhos embaixo dele e mais para dentro,
 * o que ele guarda e quem aponta para ele à direita.
 */
export function deLado(d: Desenho, p?: Pick<Passo, 'montao'>): Recuada | null {
  const c = d.cena!;
  let r = deLadoProntas.get(c);
  if (r === undefined) deLadoProntas.set(c, (r = semGemeos(c, d.apontam ?? [], (c, apontam) => recuar(c, apontam, !!d.irmaos, (pai, filho) => Object.entries(p?.montao[pai.slice(1)]?.campos ?? {}).find(([, v]) => ehRef(v) && `o${v.ref}` === filho)?.[0]))));
  return r;
}
/** A ligação de um irmão para o seguinte corre deitada, com os dois na mesma linha. */
export const deIrmao = (q: Peca) => q.tipo === 'linha' && !q.seta && /^o\d+>o\d+$/.test(q.chave ?? '') && q.pontos?.length === 2 && Math.abs(q.pontos[0][1] - q.pontos[1][1]) < 1;
/** Quanto cada geração entra para a direita. */
/** No meio de uma troca o mesmo objeto está em duas casas: cada nó ganha um número só dele enquanto a árvore se arruma. */
function semGemeos(c: Cena, apontam: [string, string][], arrumar: (c: Cena, apontam: [string, string][]) => Recuada | null): Recuada | null {
  const repetidos = c.pecas.filter((q) => /^o\d+~\d+$/.test(q.chave ?? ''));
  if (!repetidos.length) return arrumar(c, apontam);
  const outro = (k: string) => k.replace(/^o(\d+)((?:\.r\d*)?)~(\d+)$/, (_, id, nota, n) => `o${id}${String(n).padStart(9, '0')}${nota}`);
  const nos = c.pecas.filter((q) => /^o\d+(~\d+)?$/.test(q.chave ?? '')).map((q) => ({ k: outro(q.chave!), id: q.chave!.replace(/~.*/, ''), x: q.cx ?? q.x! + q.largura! / 2, y: q.cy ?? q.y! + q.altura! / 2 }));
  const perto = (id: string, [x, y]: [number, number]) => nos.filter((n) => n.id === id).reduce((a, b) => (Math.hypot(b.x - x, b.y - y) < Math.hypot(a.x - x, a.y - y) ? b : a)).k;
  const eram = new Map<string, string>();
  const pecas = c.pecas.map((q) => {
    const liga = q.tipo === 'linha' ? /^(o\d+)>(o\d+)/.exec(q.chave ?? '') : null;
    const sabidos = liga && nos.some((n) => n.id === liga[1]) && nos.some((n) => n.id === liga[2]);
    const chave = sabidos ? `${perto(liga[1], q.pontos![0])}>${perto(liga[2], q.pontos!.at(-1)!)}` : outro(q.chave ?? '');
    if (chave !== q.chave) eram.set(chave, q.chave!);
    return chave === q.chave ? q : { ...q, chave };
  });
  const r = arrumar({ ...c, pecas }, apontam.map(([nome, no]) => {
    const q = c.pecas.find((x) => x.chave === `nome:${nome}`);
    return [nome, q && nos.some((n) => n.id === no) ? perto(no, [q.x!, q.y!]) : no];
  }));
  return r && { ...r, pecas: r.pecas.map((q) => (eram.has(q.chave ?? '') ? { ...q, chave: eram.get(q.chave!)! } : q)) };
}

const RECUO = 34;

function recuar(c: Cena, apontam: [string, string][], irmaos: boolean, campoDe: (pai: string, filho: string) => string | undefined): Recuada | null {
  const nos = new Map(c.pecas.filter((q) => /^o\d+$/.test(q.chave ?? '') && (q.tipo === 'circulo' || q.tipo === 'caixa')).map((q) => [q.chave!, q]));
  if (!nos.size) return null;
  const meio = (q: Peca) => (q.tipo === 'circulo' ? q.cx! : q.x! + q.largura! / 2);
  const larguraDe = (q: Peca) => (q.tipo === 'circulo' ? q.r! * 2 : q.largura!);
  const filhos = new Map<string, string[]>();
  const temPai = new Set<string>();
  const linhas = new Map<string, Peca>();
  const voltas: [string, string, Peca][] = [];
  const beiras = new Map<string, [number, number]>();
  /** De cada nó, o irmão que ele aponta. */
  const irmao = new Map<string, string>();
  for (const q of c.pecas) {
    if (q.tipo !== 'linha') continue;
    const [, a, b] = /^(o\d+)>(o\d+)$/.exec(q.chave ?? '') ?? [];
    if (!nos.has(a) || !nos.has(b)) return null;
    // quem mais aponta para um nó que já tem lugar chega nele por fora
    if (q.seta) {
      voltas.push([a, b, q]);
      continue;
    }
    if (temPai.has(b)) return null;
    temPai.add(b);
    linhas.set(b, q);
    if (deIrmao(q)) {
      irmao.set(a, b);
      continue;
    }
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
  // dois filhos no máximo: um é o da esquerda e o outro o da direita, e na lista quem diz isso é o nome do campo
  const deDois = !irmaos && [...filhos.values()].every((fs) => fs.length < 3);
  const campos = new Map(deDois ? [...filhos].flatMap(([pai, fs]) => fs.flatMap((f) => { const nome = campoDe(pai, f); return nome && nome.length < 9 ? [[f, nome] as const] : []; })) : []);
  const recuo = Math.max(RECUO, 24 + Math.max(0, ...[...campos.values()].map((n) => n.length)) * 5.6);
  const pecas: Peca[] = [];
  const altura = Math.max(...[...nos.values()].map((q) => (q.tipo === 'circulo' ? q.r! * 2 : q.altura!)));
  let [y, largura, feitos] = [24, 0, 0];
  const por = (k: string, x: number) => {
    const q = nos.get(k)!;
    const w = larguraDe(q);
    const cy = y + altura / 2;
    pecas.push(q.tipo === 'circulo' ? { ...q, cx: x + w / 2, cy } : { ...q, x, y: cy - q.altura! / 2 });
    let dir = x + w + 7;
    // em cima da ligação que chega nele
    const campo = campos.get(k);
    if (campo) pecas.push({ tipo: 'texto', x: x - 5, y: cy - 3, texto: campo, ancora: 'end', pequeno: true, chave: `campo:${k}` });
    // as notas primeiro: os nomes vão e vêm, e elas ficam no lugar
    for (const n of (notas.get(k) ?? []).sort((a, b) => Number(!!a.ativo) - Number(!!b.ativo))) {
      pecas.push({ ...n, x: dir, y: cy + 4, ancora: 'start' });
      dir += n.texto!.length * (n.ativo ? LETRA : 6.8) + 9;
    }
    largura = Math.max(largura, dir);
    beiras.set(k, [dir, cy]);
    y += altura + 6;
    feitos++;
    const desce = x + Math.min(16, w / 2);
    for (const f of daEsquerda(filhos.get(k) ?? [])) {
      const alvo = y + altura / 2;
      pecas.push({ ...linhas.get(f)!, pontos: [[desce, cy + altura / 2], [desce, alvo], [x + recuo, alvo]] });
      por(f, x + recuo);
      // os irmãos em fila: cada um desce até o seguinte, no mesmo recuo
      for (let k = f, s = irmao.get(k); s; [k, s] = [s, irmao.get(s)]) {
        const [de, ate, fora] = [beiras.get(k)![1], y + altura / 2, x + recuo - 9];
        // por fora, à esquerda: por dentro desce a ligação para os filhos
        pecas.push({ ...linhas.get(s)!, pontos: [[x + recuo, de + 4], [fora, de + 4], [fora, ate], [x + recuo, ate]] });
        por(s, x + recuo);
      }
    }
  };
  for (const r of daEsquerda([...nos.keys()].filter((k) => !temPai.has(k)))) por(r, 10);
  for (const [a, b, q] of voltas) {
    const [de, para] = [beiras.get(a), beiras.get(b)];
    if (!de || !para) return null;
    largura += 12;
    pecas.push({ ...q, pontos: [de, [largura, de[1]], [largura, para[1]], para] });
  }
  // um filho sozinho e de lado: a posição dele quer dizer alguma coisa
  const deUm = !irmaos && [...filhos].some(([a, fs]) => fs.length === 1 && Math.abs(meio(nos.get(a)!) - meio(nos.get(fs[0])!)) > 6);
  return feitos === nos.size ? { ...c, largura: largura + 6, altura: y + 4, pecas, ...(deUm ? { deUm } : {}), ...(deDois ? { deDois } : {}), ...(nos.size < 4 ? { poucos: true } : {}) } : null;
}

const comNotasEmbaixo = new WeakMap<Cena, Cena | null>();
/** No telefone, o que está escrito do lado de cada nó da árvore vai para baixo dele: ela fica mais estreita, e a letra, maior. */
export function notasEmbaixo(d: Desenho): Cena | null {
  if (d.forma !== 'árvore' || d.irmaos) return null;
  const c = d.cena!;
  let r = comNotasEmbaixo.get(c);
  if (r === undefined) {
    const nova = descerNotas(c, d.apontam ?? []);
    comNotasEmbaixo.set(c, (r = nova && desviarSoLinhas(nova)));
  }
  return r;
}
function descerNotas(c: Cena, apontam: [string, string][]): Cena | null {
  const nos = new Map<string, { q: Peca; x: number; y: number; w: number; h: number; notas: Peca[]; nomes: Peca[] }>();
  for (const q of c.pecas) if (/^o\d+$/.test(q.chave ?? '') && (q.tipo === 'circulo' || q.tipo === 'caixa')) nos.set(q.chave!, { q, x: q.cx ?? q.x! + q.largura! / 2, y: q.cy ?? q.y! + q.altura! / 2, w: q.largura ?? q.r! * 2, h: q.altura ?? q.r! * 2, notas: [], nomes: [] });
  const ligas: [Peca, string, string][] = [];
  for (const q of c.pecas) {
    if (nos.has(q.chave ?? '')) continue;
    const liga = q.tipo === 'linha' ? /^(o\d+)>(o\d+)$/.exec(q.chave ?? '') : null;
    const [nota, nome] = [/^(o\d+)\.r\d*$/.exec(q.chave ?? '')?.[1], apontam.find(([n]) => q.chave === `nome:${n}`)?.[1]];
    if (liga && nos.has(liga[1]) && nos.has(liga[2])) ligas.push([q, liga[1], liga[2]]);
    else if (q.tipo === 'texto' && nota && nos.has(nota)) nos.get(nota)!.notas.push(q);
    else if (q.tipo === 'texto' && nome && nos.has(nome)) nos.get(nome)!.nomes.push(q);
    else return null;
  }
  const xs = [...nos.values()];
  const linhas = Math.max(0, ...xs.map((o) => o.notas.length));
  if (!linhas) return null;
  const pede = (o: (typeof xs)[number]) => Math.max(o.w, ...o.notas.map((q) => q.texto!.length * 6.8), ...o.nomes.map((q) => q.texto!.length * LETRA));
  const andares = [...new Set(xs.map((o) => Math.round(o.y)))].sort((a, b) => a - b);
  let k = 0.3;
  for (const y of andares) {
    const daqui = xs.filter((o) => Math.round(o.y) === y).sort((a, b) => a.x - b.x);
    daqui.slice(1).forEach((o, i) => { k = Math.max(k, ((pede(o) + pede(daqui[i])) / 2 + 12) / Math.max(1, o.x - daqui[i].x)); });
  }
  // duas árvores ao mesmo tempo, no meio de uma rotação: a da direita encosta na outra, e a letra fica maior
  const pais = new Map<string, string>();
  for (const [, a, b] of ligas) if (!pais.has(b) && nos.get(b)!.y > nos.get(a)!.y) pais.set(b, a);
  const raizDe = (n: string): string => (pais.has(n) ? raizDe(pais.get(n)!) : n);
  const arvores = new Map<string, typeof xs>();
  for (const [n, o] of nos) { const r = raizDe(n); arvores.set(r, [...(arvores.get(r) ?? []), o]); }
  const postos: typeof xs = [];
  for (const os of [...arvores.values()].sort((a, b) => Math.min(...a.map((o) => o.x)) - Math.min(...b.map((o) => o.x)))) {
    if (postos.length) {
      const sobra = Math.min(...os.map((o) => Math.min(...postos.map((q) => o.x * k - pede(o) / 2 - (q.x * k + pede(q) / 2)))));
      if (sobra > 30) for (const o of os) o.x -= (sobra - 30) / k;
    }
    postos.push(...os);
  }
  const alto = Math.max(...xs.map((o) => o.h));
  const topo = 26 + 15 * Math.max(0, ...xs.map((o) => o.nomes.length));
  const passo = alto + 13 * linhas + 38;
  const esq = Math.min(...xs.map((o) => o.x * k - pede(o) / 2)) - 8;
  for (const o of xs) [o.x, o.y] = [o.x * k - esq, topo + alto / 2 + andares.indexOf(Math.round(o.y)) * passo];
  const pecas: Peca[] = ligas.map(([q, a, b]) => {
    const [de, ate] = [nos.get(a)!, nos.get(b)!];
    // no meio de uma rotação, um nó aponta para o do lado ou para um de cima
    if (Math.abs(ate.y - de.y) < 1) { const lado = Math.sign(ate.x - de.x); return { ...q, pontos: [[de.x + (lado * de.w) / 2, de.y], [ate.x - (lado * ate.w) / 2, ate.y]] }; }
    if (ate.y < de.y) return { ...q, pontos: [[de.x, de.y - de.h / 2], [ate.x, ate.y + ate.h / 2 + 13 * ate.notas.length + 5]] };
    return { ...q, pontos: [[de.x, de.y + de.h / 2 + 13 * de.notas.length + (de.notas.length ? 5 : 0)], [ate.x, ate.y - ate.h / 2]] };
  });
  for (const o of xs) {
    pecas.push(o.q.tipo === 'circulo' ? { ...o.q, cx: o.x, cy: o.y } : { ...o.q, x: o.x - o.w / 2, y: o.y - o.h / 2 });
    o.notas.sort((a, b) => a.y! - b.y!).forEach((q, i) => pecas.push({ ...q, x: o.x, y: o.y + o.h / 2 + 13 + i * 13, ancora: 'middle' }));
    o.nomes.sort((a, b) => b.y! - a.y!).forEach((q, i) => pecas.push({ ...q, x: o.x, y: o.y - o.h / 2 - 7 - i * 15.5, ancora: 'middle' }));
  }
  return { ...c, largura: Math.max(...xs.map((o) => o.x + pede(o) / 2)) + 8, altura: topo + (andares.length - 1) * passo + alto + 13 * linhas + 12, pecas };
}

const florestas = new WeakMap<Cena, Cena | null>();
/** Várias árvores lado a lado, numa tela em pé: uma embaixo da outra. Nada quando a árvore é uma só. */
export function arvoresEmPe(d: Desenho): Cena | null {
  const c = d.cena!;
  let r = florestas.get(c);
  if (r === undefined) florestas.set(c, (r = d.forma === 'árvore' ? empilhar(c, d.apontam ?? []) : null));
  return r;
}
function empilhar(c: Cena, apontam: [string, string][]): Cena | null {
  const nos = c.pecas.filter((q) => q.chave && (q.tipo === 'circulo' || q.tipo === 'caixa'));
  const chefe = new Map(nos.map((q) => [q.chave!, q.chave!]));
  const raiz = (k: string): string => (chefe.get(k) === k ? k : raiz(chefe.get(k)!));
  const donoDe = (q: Peca): string | undefined => {
    const k = q.chave ?? '';
    if (chefe.has(k)) return k;
    if (q.tipo === 'linha') return [...chefe.keys()].find((n) => k.startsWith(`${n}>`));
    const dono = /^(o\d+)\.r\d*$/.exec(k)?.[1] ?? apontam.find(([nome]) => k === `nome:${nome}`)?.[1];
    return dono && chefe.has(dono) ? dono : undefined;
  };
  for (const q of c.pecas) {
    const a = donoDe(q);
    if (!a) return null;
    if (q.tipo !== 'linha') continue;
    const b = q.chave!.slice(a.length + 1);
    if (!chefe.has(b)) return null;
    chefe.set(raiz(b), raiz(a));
  }
  const grupos = new Map<string, { pecas: Peca[]; x0: number; x1: number; y0: number; y1: number }>();
  for (const q of c.pecas) {
    const k = raiz(donoDe(q)!);
    const g = grupos.get(k) ?? { pecas: [], x0: Infinity, x1: 0, y0: Infinity, y1: 0 };
    grupos.set(k, g);
    g.pecas.push(q);
    const letras = (q.texto ?? '').length * LETRA;
    const [x, y, w, h] = q.tipo === 'circulo' ? [q.cx! - q.r!, q.cy! - q.r!, q.r! * 2, q.r! * 2]
      : q.tipo === 'texto' ? [q.x! - (q.ancora === 'end' ? letras : q.ancora === 'middle' ? letras / 2 : 0), q.y! - 12, letras, 16]
        : q.tipo === 'caixa' ? [q.x!, q.y!, q.largura!, q.altura!] : [q.pontos![0][0], q.pontos![0][1], 0, 0];
    [g.x0, g.x1, g.y0, g.y1] = [Math.min(g.x0, x), Math.max(g.x1, x + w), Math.min(g.y0, y), Math.max(g.y1, y + h)];
  }
  if (grupos.size < 2) return null;
  const gs = [...grupos.values()].sort((a, b) => a.x0 - b.x0);
  // quatro ou mais já não cabem numa coluna só: duas por linha
  const porLinha = gs.length > 3 ? 2 : 1;
  const coluna = Math.max(...gs.map((g) => g.x1 - g.x0)) + 20;
  let y = 12;
  const pecas: Peca[] = [];
  for (let l = 0; l < gs.length; l += porLinha) {
    const fila = gs.slice(l, l + porLinha);
    fila.forEach((g, k) => {
      const [dx, dy] = [coluna * (k + 0.5 + (porLinha - fila.length) / 2) - (g.x1 + g.x0) / 2, y - g.y0];
      for (const q of g.pecas) pecas.push({ ...q, ...(q.cx === undefined ? {} : { cx: q.cx + dx, cy: q.cy! + dy }), ...(q.x === undefined ? {} : { x: q.x + dx, y: q.y! + dy }), pontos: q.pontos?.map(([a, b]): [number, number] => [a + dx, b + dy]) });
    });
    y += Math.max(...fila.map((g) => g.y1 - g.y0)) + 20;
  }
  const largura = coluna * porLinha;
  return { ...c, largura, altura: y, pecas };
}

const [grafosEmPe, grafosDeitados] = [new WeakMap<Cena, Cena | null>(), new WeakMap<Cena, Cena | null>()];
/**
 * Um grafo deitado, numa tela em pé: as linhas de vértices viram colunas, com
 * os textos em pé como estavam. Nada quando ele já não é largo.
 */
export const grafoEmPe = (d: Desenho) => grafoVirado(d, grafosEmPe, d.cena!.largura > d.cena!.altura * 1.15);
/** Um grafo mais alto do que largo, numa tela deitada: as colunas de vértices viram linhas, e a tela, que é larga, mostra o grafo maior. */
export const grafoDeitado = (d: Desenho) => grafoVirado(d, grafosDeitados, d.cena!.altura > 250 && d.cena!.altura > d.cena!.largura * 0.95, true);
function grafoVirado(d: Desenho, prontos: WeakMap<Cena, Cena | null>, serve: boolean, deitada = false): Cena | null {
  if (d.roda || d.emOrdem) return null;
  const c = d.cena!;
  let r = prontos.get(c);
  if (r === undefined) {
    const virado = serve ? virarGrafo(c, 2, donosDosTextos(d), deitada) : null;
    prontos.set(c, (r = virado && desviar(virado)));
  }
  return r;
}

const deitadas = new WeakMap<Cena, Cena | null>();
/** Uma árvore de muitos andares, numa tela deitada: a raiz fica à esquerda e os filhos à direita do pai, o primeiro em cima. */
export function arvoreDeitada(d: Desenho): Cena | null {
  const c = d.cena!;
  let r = deitadas.get(c);
  if (r === undefined) {
    const serve = d.forma === 'árvore' && !d.roda;
    deitadas.set(c, (r = serve ? virarGrafo(comTextosEmbaixo(c, donosDosTextos(d)), 1, donosDosTextos(d)) : null));
  }
  return r;
}
/** Os nós de um desenho pelo centro: um nome comprido faz do círculo uma caixa. */
const nosDaArvore = (c: Cena) => c.pecas.flatMap((q) => (q.tipo === 'circulo' ? [{ q, x: q.cx!, y: q.cy!, alto: q.r!, largo: q.r! }] : q.tipo === 'caixa' && q.papel !== 'etiqueta' && q.chave ? [{ q, x: q.x! + q.largura! / 2, y: q.y! + q.altura! / 2, alto: q.altura! / 2, largo: q.largura! / 2 }] : []));
/** Em quantos andares os nós estão. */
export const andaresDe = (c: Cena) => new Set(nosDaArvore(c).map((o) => Math.round(o.y))).size;
/** O que se escreve do lado de um nó vai para baixo dele: do lado passa a ligação. */
function comTextosEmbaixo(c: Cena, donos: Donos): Cena {
  const nos = nosDaArvore(c);
  const usados = new Map<unknown, number>();
  return {
    ...c,
    pecas: c.pecas.map((q) => {
      if (q.tipo !== 'texto' || q.x === undefined || !nos.length) return q;
      const longe = (o: { x: number; y: number; largo: number }) => Math.hypot(Math.max(0, Math.abs(o.x - q.x!) - o.largo), o.y - q.y!);
      const sabido = donos.get(q);
      const dono = nos.find((o) => o.q.chave === sabido) ?? nos.reduce((a, b) => (longe(b) < longe(a) ? b : a));
      if (Math.abs(q.x - dono.x) < dono.largo * 0.8) return q;
      const n = usados.get(dono) ?? 0;
      usados.set(dono, n + 1);
      return { ...q, x: dono.x, y: dono.y + dono.alto + 10 + n * 12, ancora: 'middle' };
    }),
  };
}

interface No {
  x: number;
  y: number;
  w: number;
  h: number;
  redondo: boolean;
}
function virarGrafo(c: Cena, minimo: number, donos: Donos, deitada = false): Cena | null {
  const nos = new Map<string, No>();
  for (const q of c.pecas) {
    if (!q.chave || q.papel === 'etiqueta') continue;
    if (q.tipo === 'circulo') nos.set(q.chave, { x: q.cx!, y: q.cy!, w: q.r! * 2, h: q.r! * 2, redondo: true });
    else if (q.tipo === 'caixa') nos.set(q.chave, { x: q.x! + q.largura! / 2, y: q.y! + q.altura! / 2, w: q.largura!, h: q.altura!, redondo: false });
  }
  if (nos.size < minimo) return null;
  // o que fica escrito embaixo de um vértice também precisa de lugar
  const linhas = Math.max(0, ...c.pecas.map((q) => {
    const m = q.tipo === 'texto' ? /\.r(\d*)$/.exec(q.chave ?? '') : null;
    return m ? Number(m[1] || 0) + 1 : 0;
  }));
  const fundo = linhas ? Math.min(38, 12 * linhas - 4) : minimo < 2 && c.pecas.some((q) => q.tipo === 'texto') ? 14 : 0;
  const xs = [...nos.values()];
  const escrito = new Map<No, number>();
  for (const q of c.pecas) {
    const no = q.tipo === 'texto' ? nos.get((q.chave ?? '').replace(/\.r\d*$/, '')) : undefined;
    if (no) escrito.set(no, Math.max(escrito.get(no) ?? 0, (q.texto?.length ?? 0) * 6.8 - 22));
  }
  const larguraDo = (o: No) => Math.max(o.w, escrito.get(o) ?? 0);
  const pares = xs.flatMap((a, i) => xs.slice(i + 1).map((b) => ({ dx: Math.abs(a.y - b.y), dy: Math.abs(a.x - b.x), w: (larguraDo(a) + larguraDo(b)) / 2, h: (a.h + b.h) / 2 + fundo })));
  // sem peso no meio da ligação nem texto embaixo, os vértices chegam mais perto
  const vao = linhas || c.pecas.some((q) => q.papel === 'etiqueta' && q.texto) ? 34 : 28;
  // o que a ligação diz de cada lado cabe no comprimento dela, e, na tela deitada, o nome escrito no meio dela também
  const deLado = Math.max(30, ...c.pecas.map((q) => (q.tipo === 'texto' && /^[^<>]+>[^<>]+\.[ab]$/.test(q.chave ?? '') ? (q.texto ?? '').length * 7.2 + 16 : deitada && q.papel === 'etiqueta' && /\p{L}{3}/u.test(q.texto ?? '') ? q.largura! + 30 : 0)));
  let [kx, ky] = [0.5, minimo < 2 || linhas ? 0.62 : 0.4];
  for (const p of pares) if (p.dy * ky < p.h + 18 && p.dx > 4) kx = Math.max(kx, (p.w + deLado) / p.dx);
  for (const p of pares) if (p.dx * kx < p.w + 14) ky = Math.max(ky, (p.h + vao) / Math.max(1, p.dy));
  if (kx > 3 || ky > 3) return null;
  const vira = (o: { x: number; y: number }) => ({ x: o.y * kx, y: o.x * ky });
  const novos = new Map([...nos].map(([k, o]) => [k, { ...o, ...vira(o) }]));
  // o que passava por cima, virado, passa pela esquerda
  const esq = Math.min(...[...novos.values()].map((o) => o.x - o.w / 2)) - Math.max(26, (c.arcos?.[0] ?? 0) * Math.max(1, kx) + 8);
  const cima = Math.min(...[...novos.values()].map((o) => o.y - o.h / 2)) - 30;
  for (const o of novos.values()) [o.x, o.y] = [o.x - esq, o.y - cima];
  const pontasDe = (chave = '') => {
    const m = /^([^<>]+)[<>-]+([^<>.]+)/.exec(chave.replace(/\.w$/, ''));
    return m && nos.has(m[1]) && nos.has(m[2]) && m[1] !== m[2] ? [m[1], m[2]] : null;
  };
  /** Um ponto perto da reta entre dois vértices, na mesma altura dela e do mesmo lado. */
  const naReta = ([x, y]: [number, number], [ka, kb]: string[]): [number, number] => {
    const [a, b, na, nb] = [nos.get(ka)!, nos.get(kb)!, novos.get(ka)!, novos.get(kb)!];
    const [dx, dy] = [b.x - a.x, b.y - a.y];
    const l2 = dx * dx + dy * dy || 1;
    const t = ((x - a.x) * dx + (y - a.y) * dy) / l2;
    const s = ((x - a.x) * dy - (y - a.y) * dx) / Math.sqrt(l2);
    const [ex, ey] = [nb.x - na.x, nb.y - na.y];
    const l = Math.hypot(ex, ey) || 1;
    // virado, o lado se inverte
    return [na.x + ex * t - (ey / l) * s, na.y + ey * t + (ex / l) * s];
  };
  /** Onde a reta que chega em `o` por (x, y) toca a beira dele. */
  const beira = (o: No, [x, y]: [number, number], folga: number): [number, number] => {
    const [dx, dy] = [x - o.x, y - o.y];
    const l = Math.hypot(dx, dy) || 1;
    const k = o.redondo ? o.w / 2 / l : Math.min(dx ? o.w / 2 / Math.abs(dx) : Infinity, dy ? o.h / 2 / Math.abs(dy) : Infinity);
    return [o.x + dx * (k + folga / l), o.y + dy * (k + folga / l)];
  };
  const pecas: Peca[] = [];
  for (const q of c.pecas) {
    const o = q.chave ? novos.get(q.chave) : undefined;
    if (o && q.papel !== 'etiqueta') {
      pecas.push(q.tipo === 'circulo' ? { ...q, cx: o.x, cy: o.y } : { ...q, x: o.x - o.w / 2, y: o.y - o.h / 2 });
      continue;
    }
    const pontas = pontasDe(q.chave);
    if (q.tipo === 'linha') {
      if (!pontas || !q.pontos?.length) return null;
      const meio = q.pontos.map((p) => naReta(p, pontas));
      const [a, b] = pontas.map((k) => novos.get(k)!);
      const ps = q.pontos.length > 2 ? meio.slice(1, -1) : [];
      // ida e volta são duas setas, uma de cada lado do meio
      const [m, volta] = [/^([^<>]+)>([^<>]+)$/.exec(q.chave ?? ''), c.pecas.some((x) => x.tipo === 'linha' && x.chave === `${pontas[1]}>${pontas[0]}`)];
      if (!ps.length && m && volta) {
        const [ex, ey] = [b.x - a.x, b.y - a.y];
        const l = Math.hypot(ex, ey) || 1;
        const s = Math.max(-6, Math.min(6, ((meio[0][1] - a.y) * ex - (meio[0][0] - a.x) * ey) / l));
        const sai = ([x, y]: [number, number]): [number, number] => [x - (ey / l) * s, y + (ex / l) * s];
        pecas.push({ ...q, pontos: [sai(beira(a, [b.x, b.y], 1)), sai(beira(b, [a.x, a.y], 1))] });
        continue;
      }
      const alvoA: [number, number] = ps[0] ?? [b.x + meio[0][0] - naReta([nos.get(pontas[0])!.x, nos.get(pontas[0])!.y], pontas)[0], b.y];
      pecas.push({ ...q, pontos: [beira(a, alvoA, 1), ...ps, beira(b, ps[ps.length - 1] ?? [a.x, a.y], 1)] });
    } else if (q.papel === 'etiqueta' && pontas) {
      const [x, y] = naReta([q.x! + q.largura! / 2, q.y! + q.altura! / 2], pontas);
      pecas.push({ ...q, x: x - q.largura! / 2, y: y - q.altura! / 2 });
    } else if (q.tipo === 'texto') {
      const sabido = donos.get(q);
      const dono = sabido && nos.has(sabido) ? sabido : [...nos].map(([k, n]) => [k, Math.hypot(n.x - q.x!, n.y - q.y!)] as const).sort((a, b) => a[1] - b[1])[0][0];
      pecas.push({ ...q, x: novos.get(dono)!.x + q.x! - nos.get(dono)!.x, y: novos.get(dono)!.y + q.y! - nos.get(dono)!.y });
    } else return null;
  }
  const todos = [...novos.values()];
  return { largura: Math.max(...todos.map((o) => o.x + o.w / 2)) + Math.max(26, (c.arcos?.[1] ?? 0) * Math.max(1, kx) + 8), altura: Math.max(...todos.map((o) => o.y + o.h / 2)) + 24 + fundo, pecas };
}

/** O vão entre um nó e o próximo: cabe a seta. */
const SETA = 24;
const apertadas = new WeakMap<Cena, Cena>();
/** Uma lista deitada, com o vão entre os nós do tamanho da seta. O resto continua igual. */
export function apertar(d: Desenho): Cena {
  const c = d.cena!;
  // numa roda, o vão é a própria roda
  if (d.roda || (d.forma !== 'lista' && d.forma !== 'lista_dupla')) return c;
  let r = apertadas.get(c);
  if (!r) apertadas.set(c, (r = semVaos(c)));
  return r;
}
function semVaos(c: Cena): Cena {
  const caixas = c.pecas.filter((q) => q.tipo === 'caixa' && q.papel !== 'etiqueta').map((q): [number, number] => [q.x!, q.x! + q.largura!]).sort((a, b) => a[0] - b[0]);
  /** Cada vão largo: onde começa, onde acaba e quanto sai dele. */
  const vaos: [number, number, number][] = [];
  // com um `nulo` no meio, o vão tem lugar para ele inteiro
  const comNulo = (a: number, b: number) => c.pecas.some((q) => q.tipo === 'texto' && q.texto === 'nulo' && q.x! > a && q.x! < b);
  let fim = caixas[0]?.[1] ?? 0;
  for (const [a, b] of caixas) {
    const cabe = comNulo(fim, a) ? SETA + 40 : SETA;
    if (a - fim > cabe + 2) vaos.push([fim, a, a - fim - cabe]);
    fim = Math.max(fim, b);
  }
  // a seta do último nó até o `nulo` também encurta
  const nulos = c.pecas.filter((q) => q.tipo === 'texto' && q.texto === 'nulo' && q.x! > fim);
  if (nulos.length) {
    const x = Math.min(...nulos.map((q) => q.x!));
    if (x - fim > SETA + 2) vaos.push([fim, x, x - fim - SETA]);
  }
  if (!vaos.length) return c;
  const em = (x: number) => vaos.reduce((s, [a, b, sai]) => s - (x >= b ? sai : x > a ? (sai * (x - a)) / (b - a) : 0), x);
  return { ...c, largura: em(c.largura), pecas: c.pecas.map((q) => ({ ...q, ...(q.x === undefined ? {} : { x: em(q.x) }), pontos: q.pontos?.map(([x, y]): [number, number] => [em(x), y]) })) };
}

const colunasProntas = new WeakMap<Cena, Cena | null>();
/** Várias listas curtas, uma embaixo da outra, numa tela deitada: duas por linha. Nada quando são menos de três. */
export function emDuasColunas(d: Desenho): Cena | null {
  const c = apertar(d);
  let r = colunasProntas.get(c);
  if (r === undefined) colunasProntas.set(c, (r = d.forma === 'lista' && !d.roda ? lado(c, donosDosTextos(d)) : null));
  return r;
}
function lado(c: Cena, donos: Donos): Cena | null {
  const nos = c.pecas.filter((q) => q.tipo === 'caixa' && /^o\d+$/.test(q.chave ?? ''));
  const ys = [...new Set(nos.map((q) => Math.round(q.y! + q.altura! / 2)))].sort((a, b) => a - b);
  if (ys.length < 3) return null;
  /** Onde cada lista começa e acaba, com os nomes dela. */
  const faixas = ys.map((y, i): [number, number] => [i ? (ys[i - 1] + y) / 2 : 0, i < ys.length - 1 ? (y + ys[i + 1]) / 2 : c.altura]);
  const qual = (y: number) => Math.max(0, faixas.findIndex(([, b]) => y <= b));
  /** A lista de quem o texto é, mesmo quando ele está no vão entre duas. */
  const doDono = (q: Peca) => { const no = nos.find((o) => o.chave === donos.get(q)); return no && qual(no.y! + no.altura! / 2); };
  const larguras = [0, 0];
  for (const q of c.pecas) {
    const x = q.tipo === 'texto' ? q.x! + (q.texto ?? '').length * (q.ancora === 'middle' ? 3.7 : 7.4) : Math.max(q.x! + (q.largura ?? 0) || 0, ...(q.pontos ?? []).map((p) => p[0]));
    const k = (doDono(q) ?? qual(q.y ?? q.pontos?.[0][1] ?? 0)) % 2;
    larguras[k] = Math.max(larguras[k], x);
  }
  // os nós das duas listas de uma linha ficam na mesma altura
  const [acima, abaixo] = [0, 1].map((k) => Array.from({ length: Math.ceil(ys.length / 2) }, (_, l) => Math.max(...ys.slice(l * 2, l * 2 + 2).map((y, i) => Math.abs(faixas[l * 2 + i][k] - y)))));
  const linhas = acima.map((a, l) => a + abaixo[l]);
  const cima = (r: number) => linhas.slice(0, Math.floor(r / 2)).reduce((a, b) => a + b, 0);
  const vai = ([x, y]: [number, number], r = qual(y)): [number, number] => [x + (r % 2 ? larguras[0] + 26 : 0), cima(r) + acima[Math.floor(r / 2)] + y - ys[r]];
  const pecas = c.pecas.map((q): Peca => {
    if (q.pontos?.length) {
      const [a, b] = [q.pontos[0], q.pontos[q.pontos.length - 1]];
      const [ra, rb] = [doDono(q) ?? qual(a[1]), doDono(q) ?? qual(b[1])];
      return { ...q, pontos: ra === rb ? q.pontos.map((p) => vai(p, ra)) : [vai(a, ra), vai(b, rb)] };
    }
    if (q.x === undefined || q.y === undefined) return q;
    const r = doDono(q) ?? qual(q.y + (q.altura ?? 0) / 2);
    const [x, y] = vai([q.x, q.y], r);
    return { ...q, x, y };
  });
  return { largura: larguras[0] + 26 + larguras[1] + 8, altura: linhas.reduce((a, b) => a + b, 0), pecas };
}

const baldes = new WeakMap<Cena, Cena | null>();
/**
 * Baldes com listas compridas, na tela em pé: os itens de cada um quase encostados, como a linha de uma
 * tabela, porque a fileira de setas deixaria a letra miúda. Entre dois objetos ligados fica uma seta curta.
 */
export function baldesJuntos(d: Desenho): Cena | null {
  const c = d.cena!;
  let r = baldes.get(c);
  if (r === undefined) baldes.set(c, (r = d.forma === 'tabela_hash' ? encostar(c, donosDosTextos(d)) : null));
  return r;
}
function encostar(c: Cena, donos: Donos): Cena | null {
  const cabecas = c.pecas.filter((q) => q.tipo === 'caixa' && /^b\d+$/.test(q.chave ?? ''));
  const itens = c.pecas.filter((q) => q.tipo === 'caixa' && !cabecas.includes(q) && q.x !== undefined);
  // o par de chave e valor, em duas casas coladas, continua com a seta: sem ela, a chave de um pareceria o valor do outro
  if (!cabecas.length || itens.some((q) => q.papel && q.papel !== 'valor')) return null;
  const daLinha = (q: Peca) => cabecas.find((b) => Math.abs(b.y! + (b.altura ?? 0) / 2 - (q.tipo === 'texto' ? q.y! - 5 : q.y! + (q.altura ?? 0) / 2)) < 12);
  const semAspas = itens.length > 0 && itens.every((q) => /^".+"$/.test(q.texto ?? ''));
  const novos = new Map<Peca, Peca>();
  const [CURTA, curtas]: [number, Peca[]] = [13, []];
  /** De cada balde, até onde a fileira ia e até onde ela vai agora. */
  const pontas = new Map<Peca, [number, number]>();
  let largura = 0;
  for (const b of cabecas) {
    const deles = itens.filter((q) => daLinha(q) === b).sort((p, q) => p.x! - q.x!);
    if (deles.some((q, i) => i > 0 && q.x! - deles[i - 1].x! - (deles[i - 1].largura ?? 0) < 6)) return null;
    let x = b.x!;
    for (const q of deles) {
      const texto = semAspas ? q.texto!.slice(1, -1) : (q.texto ?? '');
      const w = Math.min(q.largura ?? 0, Math.max(26, texto.length * 8.2 + 4));
      const anterior = deles[deles.indexOf(q) - 1];
      if (anterior && [anterior, q].every((o) => /^o\d+$/.test(o.chave ?? ''))) {
        x += CURTA - 4;
        curtas.push({ tipo: 'linha', chave: `${anterior.chave}.l`, seta: true, pontos: [[x - CURTA, q.y! + (q.altura ?? 0) / 2], [x - 1, q.y! + (q.altura ?? 0) / 2]] } as Peca);
      }
      novos.set(q, { ...q, texto, x, largura: w });
      x += w + 4;
    }
    const u = deles[deles.length - 1];
    pontas.set(b, [u ? u.x! + u.largura! : b.x! + (b.largura ?? 0), deles.length ? x - 4 : b.x! + (b.largura ?? 0)]);
  }
  const pecas = c.pecas.flatMap((q): Peca[] => {
    if (novos.has(q)) return [novos.get(q)!];
    // a casa que segurava a primeira seta só fica no balde vazio
    if (cabecas.includes(q)) return itens.some((o) => daLinha(o) === q) ? [] : [q];
    if (q.tipo === 'linha') return [];
    const b = daLinha(q);
    // o nome embaixo de uma ficha anda com ela
    const ficha = !b && itens.find((o) => o.chave === donos.get(q));
    if (ficha) return [{ ...q, x: novos.get(ficha)!.x! + novos.get(ficha)!.largura! / 2 + (q.x! - ficha.x! - ficha.largura! / 2) }];
    const [era, agora] = (b && pontas.get(b)) ?? [0, 0];
    return [b && q.x! > era ? { ...q, x: q.x! - era + agora } : q];
  });
  pecas.push(...curtas);
  for (const q of pecas) if (q.tipo !== 'linha') largura = Math.max(largura, q.tipo === 'texto' ? q.x! + (q.texto ?? '').length * 7.4 : q.x! + (q.largura ?? 0));
  return { ...c, largura: largura + 8, pecas };
}
/** O outro jeito de um desenho que não é um grafo, na tela em pé. */
export const deOutroJeito = (d: Desenho): Cena | null => arvoresEmPe(d) ?? baldesJuntos(d);
