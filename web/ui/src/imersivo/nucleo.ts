// As estruturas que o núcleo já desenha (pilha, fila, lista, árvore, grafo): as mesmas peças, maiores.
import { cortar, filhosDe } from './acontecimentos';
import { novo, type Ator } from './arranjo';
import { arvoreDeitada, deLado, deOutroJeito, emDuasColunas, grafoDeitado, grafoEmPe, notasEmbaixo } from './emPe';
import { noGrafo, type NoGrafo } from './grafo';
import { ehRef, type Desenho, type Passo, type Peca } from './rastro';
import { donosDosTextos, nomesDeFora, type Donos } from './nomes';
import { chegarPerto } from './perto';
import { emEscala, type Bloco } from './planta';
import { cenasDe, comPares, CRESCE, estaPronta, larguraDe, naTela, type Tamanhos, titulo } from './medidas';

export const ANCORA: Record<string, Ator['anc']> = { middle: 'c', end: 'd' };

/** Uma estrutura que o núcleo já desenhou: as mesmas peças, maiores e com volume. */
/** De cada passo dentro de uma recursão, o objeto em que a chamada de agora está: `isto`, ou o parâmetro que é um nó. */
export const daChamada = new WeakMap<Passo, number>();
export function anotarChamadas(passos: Passo[]) {
  const recursivas = new Set<string>();
  for (const p of passos) p.quadros.forEach((q, i) => i > 1 && p.quadros[i - 1].funcao === q.funcao && recursivas.add(q.funcao));
  for (const p of passos) {
    const q = p.quadros[p.quadros.length - 1];
    if (p.quadros.length < 2 || !recursivas.has(q.funcao)) continue;
    const nos = q.variaveis.filter((v) => ehRef(v.valor) && filhosDe(p, v.valor.ref).length > 0);
    const v = nos.find((x) => x.nome === 'isto') ?? nos[0];
    if (v) daChamada.set(p, v.valor.ref!);
  }
}

/** O que os nós do programa dizem deles, igual do começo ao fim: por que campo sai cada filho e o que é cada número escrito no nó. */
interface DosNos {
  /** De cada classe com três ou mais campos que levam a outro nó, esses campos. */
  ramos: Map<string, string[]>;
  /** De cada desenho com `2: 3` nos nós, os dois campos. */
  legenda: Map<number, string>;
}
const dosNos = new WeakMap<Passo, DosNos>();
const semAspas = (t = '') => t.replace(/^["`]([\s\S]*)["`]$/, '$1');
export function anotarNos(passos: Passo[]) {
  const campos = new Map<string, Set<string>>();
  const pares = new Map<number, Map<string, number>>();
  const feitas = new Set<unknown>();
  for (const p of passos) {
    for (const d of p.desenhos) {
      // numa tabela de listas, só quando os dois são números: `1: 5` não diz qual é a coluna
      const deListas = d.forma === 'tabela_hash';
      if (!d.cena || (!d.doPrograma && !deListas) || feitas.has(d.cena)) continue;
      feitas.add(d.cena);
      for (const q of d.cena.pecas) {
        // só os campos por onde a árvore desce: o que volta para o pai não é um ramo
        const [, a, b] = (d.forma === 'árvore' && q.tipo === 'linha' && /^o(\d+)>o(\d+)$/.exec(q.chave ?? '')) || [];
        const pai = a ? p.montao[a] : undefined;
        if (pai?.classe) for (const [n, v] of Object.entries(pai.campos ?? {})) if (ehRef(v) && String(v.ref) === b) (campos.get(pai.classe) ?? campos.set(pai.classe, new Set()).get(pai.classe)!).add(n);
        const m = q.tipo === 'caixa' && /^o\d+$/.test(q.chave ?? '') ? (deListas ? /^(-?\d+): (-?\d+)$/ : /^(.+): (.+)$/).exec(q.texto ?? '') : null;
        const o = m && p.montao[q.chave!.slice(1)];
        if (!o?.campos) continue;
        const quem = (t: string) => Object.entries(o.campos!).filter(([, v]) => !ehRef(v) && v.tipo !== 'nulo' && semAspas(v.texto) === semAspas(t)).map(([n]) => n);
        const votos = pares.get(d.id) ?? pares.set(d.id, new Map()).get(d.id)!;
        for (const a of quem(m![1])) for (const b of quem(m![2])) if (a !== b) votos.set(`${a}: ${b}`, (votos.get(`${a}: ${b}`) ?? 0) + 1);
      }
    }
  }
  const r: DosNos = {
    ramos: new Map([...campos].filter(([, s]) => s.size > 2).map(([c, s]) => [c, [...s]])),
    legenda: new Map([...pares].flatMap(([id, v]) => (v.size ? [[id, [...v].sort((a, b) => b[1] - a[1])[0][0]] as const] : []))),
  };
  if (r.ramos.size || r.legenda.size) for (const p of passos) dosNos.set(p, r);
}
/** De cada ligação de uma árvore de três ou mais ramos, o campo que leva ao filho. */
function ramosDe(d: Desenho, c: CenaDoNucleo, p: Passo): Map<string, string> | null {
  if (d.forma !== 'árvore') return null;
  const ramos = dosNos.get(p)?.ramos;
  const emFila = !!d.irmaos;
  if (!ramos?.size && !emFila) return null;
  return new Map(c.pecas.flatMap((q) => {
    const [, a, b] = q.tipo === 'linha' ? (/^o(\d+)>o(\d+)$/.exec(q.chave ?? '') ?? []) : [];
    const o = p.montao[a];
    // filho e irmão: sem o nome, um irmão pareceria mais um filho
    const campo = emFila ? Object.keys(o?.campos ?? {}).find((n) => String(o.campos![n].ref) === b) : o?.classe ? ramos!.get(o.classe)?.find((n) => String(o.campos?.[n]?.ref) === b) : undefined;
    return campo ? [[q.chave!, campo] as const] : [];
  }));
}

/**
 * De cada passo, os nós que já saíram da estrutura: só se chega neles por uma
 * variável do programa que nenhuma linha usa mais, e eles ainda apontam para
 * quem ficou (a raiz tirada de um monte). Eles continuam na cena, apagados.
 * Percorrer não tira ninguém: a estrutura que acaba com as mesmas ligações que
 * tinha na última vez em que a variável dela foi usada continua inteira.
 */
export function anotarForaDeUso(passos: Passo[]) {
  const ultima = new Map<string, number>();
  // a linha que espera por uma chamada ainda está usando as variáveis dela
  const linhas: (string[] | undefined)[] = [];
  passos.forEach((p, i) => {
    linhas.length = Math.min(linhas.length, p.quadros.length + 1);
    linhas[p.quadros.length] = p.daLinha;
    // de uma pilha enorme, bastam as de baixo e a de cima
    for (const ns of linhas.length > 40 ? [...linhas.slice(0, 4), p.daLinha] : linhas) ns?.forEach((n) => ultima.set(n, i));
  });
  const chegar = (p: Passo, de: number[]) => {
    const vistos = new Set(de);
    for (const id of vistos) {
      const o = p.montao[String(id)];
      for (const v of [...Object.values(o?.campos ?? {}), ...(o?.itens ?? []), ...(o?.entradas ?? []).flat()]) if (ehRef(v)) vistos.add(v.ref);
    }
    return vistos;
  };
  const fim = passos[passos.length - 1];
  const inteiras = new Map<string, boolean>();
  /** O que a variável guarda acaba o programa ligado como estava na última vez em que ela foi usada. */
  const soPercorreram = (nome: string) => {
    let r = inteiras.get(nome);
    if (r === undefined) {
      const p = passos[ultima.get(nome) ?? 0];
      const v = p.globais.find((x) => x.nome === nome)?.valor;
      const liga = (q: Passo, id: number) => Object.entries(q.montao[String(id)]?.campos ?? {}).map(([n, x]) => (ehRef(x) || x.tipo === 'nulo' ? `${n}>${x.ref ?? ''}` : '')).join();
      inteiras.set(nome, (r = ehRef(v) && [...chegar(p, [v.ref])].every((id) => !!fim.montao[String(id)] && liga(p, id) === liga(fim, id))));
    }
    return r;
  };
  /** As que já guardaram um objeto: a estrutura do programa é uma delas. */
  const deObjeto = new Set(passos.flatMap((p) => p.globais.flatMap((v) => (ehRef(v.valor) && p.montao[String(v.valor.ref)]?.campos ? [v.nome] : []))));
  const fora = new Set<number>();
  let guardado: Set<string> | null = null;
  let anterior = '';
  passos.forEach((p, i) => {
    if (p.soPassou) return;
    const comObjeto = p.globais.filter((v) => ehRef(v.valor) && p.montao[String(v.valor.ref)]?.campos);
    // no fim, vale o que se sabia na última vez em que uma delas foi usada
    const ate = Math.min(i, Math.max(-1, ...p.globais.flatMap((v) => (deObjeto.has(v.nome) ? [ultima.get(v.nome) ?? -1] : []))));
    const mortas = comObjeto.filter((v) => (ultima.get(v.nome) ?? -1) < ate && !soPercorreram(v.nome));
    if (!mortas.length || Object.keys(p.montao).length > 300) return;
    const refs = (vs: typeof comObjeto) => vs.flatMap((v) => (ehRef(v.valor) ? [v.valor.ref] : []));
    const vivos = chegar(p, [...refs(p.globais.filter((v) => !mortas.includes(v))), ...p.quadros.flatMap((q) => refs(q.variaveis))]);
    // o laço chegou ao fim e ninguém segura mais nada: a corrente continua como estava
    if (!vivos.size) {
      if (guardado) p.sairam = guardado;
      return;
    }
    const sos = [...chegar(p, refs(mortas))].filter((id) => !vivos.has(id));
    for (const id of [...fora]) if (!sos.includes(id)) fora.delete(id);
    for (let mudou = true; mudou; ) {
      mudou = false;
      for (const id of sos) {
        if (fora.has(id)) continue;
        const irmaos = filhosDe(p, id).filter((f): f is number => f !== null);
        if (irmaos.some((f) => vivos.has(f) || fora.has(f)) || [...fora].some((f) => filhosDe(p, f).includes(id))) mudou = !!fora.add(id);
      }
    }
    // o último nó também saiu: ninguém ficou para se separar dos outros
    if (!fora.size || (fora.size === sos.length && !vivos.size)) return;
    const chave = [...fora].join();
    if (chave !== anterior || !guardado) [anterior, guardado] = [chave, new Set([...fora].map((id) => `o${id}`))];
    p.sairam = guardado;
  });
}

export type CenaDoNucleo = NonNullable<Desenho['cena']>;
export const ehNo = (q: Peca) => (q.tipo === 'caixa' || q.tipo === 'circulo') && /^o\d+$/.test(q.chave ?? '');
export const meioDe = (q: Peca) => (q.tipo === 'circulo' ? { x: q.cx!, y: q.cy! } : { x: q.x! + (q.largura ?? 0) / 2, y: q.y! + (q.altura ?? 0) / 2 });
/** Os nós em fileiras, da de cima para a de baixo, e qual delas é a mais comprida. */
export function fileirasDeNos(c: CenaDoNucleo) {
  const fs: { y: number; nos: Peca[] }[] = [];
  for (const q of c.pecas.filter(ehNo)) {
    const y = meioDe(q).y;
    const f = fs.find((x) => Math.abs(x.y - y) < 3);
    if (f) f.nos.push(q);
    else fs.push({ y, nos: [q] });
  }
  fs.sort((a, b) => a.y - b.y);
  return { fs, maior: fs.reduce((m, f, i) => (f.nos.length > (fs[m]?.nos.length ?? 0) ? i : m), 0) };
}
/**
 * Uma fila de nós mais larga do que a tela continua na linha de baixo, com
 * `porLinha` nós em cada uma e a ligação pela margem.
 */
export function dobrar(c: CenaDoNucleo, porLinha: number, donos?: Donos): CenaDoNucleo {
  const { fs, maior } = fileirasDeNos(c);
  const nos = fs[maior]?.nos.sort((a, b) => meioDe(a).x - meioDe(b).x) ?? [];
  const dobras = Math.ceil(nos.length / porLinha);
  if (dobras < 2) return c;
  // o corte fica no meio do vão entre dois nós
  const cortes = Array.from({ length: dobras - 1 }, (_, i) => (meioDe(nos[(i + 1) * porLinha - 1]).x + meioDe(nos[(i + 1) * porLinha]).x) / 2);
  const linhaDe = (x: number) => cortes.filter((k) => x > k).length;
  // o que fica em cima e embaixo da fila comprida: um nó que ainda não entrou nela
  const [cima, baixo] = [maior ? (fs[maior - 1].y + fs[maior].y) / 2 : -Infinity, fs[maior + 1] ? (fs[maior].y + fs[maior + 1].y) / 2 : Infinity];
  // numa lista de saltos, a ligação de cada andar dobra no trilho dela
  const andarDe = (q: Peca) => Number(/\.(\d+)$/.exec(q.tipo === 'linha' ? (q.chave ?? '') : '')?.[1] ?? 0);
  const comAndares = c.pecas.some((q) => /\.p\d+$/.test(q.chave ?? ''));
  const alto = Math.min(baixo, c.altura) - Math.max(cima, 0) + 26 + (comAndares ? 7 * Math.max(...c.pecas.map(andarDe)) + 8 : 0);
  const comeca = [0, ...cortes.map((k) => k - 28)];
  const vai = ([x, y]: [number, number], l: number, dela = y): [number, number] => [x - comeca[l], dela > cima && dela < baixo ? y + l * alto : dela >= baixo ? y + (dobras - 1) * alto : y];
  /** O nome que está no vão entre duas fileiras vai com o nó dele, e não com a fileira mais perto. */
  const doDono = (q: Peca) => { const no = donos?.get(q); const o = no && c.pecas.find((x) => ehNo(x) && x.chave === no); return o ? meioDe(o) : undefined; };
  const largura = Math.max(...[...cortes, c.largura].map((fim, i) => fim - comeca[i])) + 20;
  const pecas = c.pecas.map((q): Peca => {
    const dono = doDono(q);
    if (dono && q.tipo === 'texto') {
      const [x, y] = vai([q.x!, q.y!], linhaDe(dono.x), dono.y);
      return { ...q, x, y };
    }
    if (dono && q.tipo === 'linha') return { ...q, pontos: q.pontos?.map((p) => vai(p, linhaDe(dono.x), dono.y)) };
    if (q.tipo !== 'linha') {
      const l = linhaDe(q.tipo === 'texto' ? q.x! : meioDe(q).x);
      const [x, y] = vai(q.tipo === 'circulo' ? [q.cx!, q.cy!] : [q.x!, q.y!], l);
      return q.tipo === 'circulo' ? { ...q, cx: x, cy: y } : { ...q, x, y };
    }
    const ps = q.pontos ?? [];
    if (!ps.length) return q;
    const [a, b] = [ps[0], ps[ps.length - 1]];
    const [la, lb] = [linhaDe(a[0]), linhaDe(b[0])];
    if (la === lb) return { ...q, pontos: ps.map((x) => vai(x, la)) };
    // a ligação dobra pela margem: sai pela direita, desce entre as linhas e entra pela esquerda
    const [p, r] = [vai(a, la), vai(b, lb)];
    const [desce, sobe] = lb > la ? [p, r] : [r, p];
    const chao = Math.max(cima, 0);
    if (lb < la && Math.abs(b[0] - a[0]) > (cortes[0] ?? 0) * 0.5 && !/<o\d+$/.test(q.chave ?? '')) {
      // a ligação do último com um dos primeiros volta por baixo de tudo e pela esquerda
      const [fundo, entrada] = [chao + (la + 1) * alto - 30, chao + (lb + 1) * alto - 24];
      return { ...q, pontos: [p, [p[0], fundo], [2, fundo], [2, entrada], [r[0], entrada], r] };
    }
    const k = comAndares ? andarDe(q) : 0;
    const vao = chao + Math.max(la, lb) * alto - 13 - 7 * k;
    const [dir, esq] = [desce[0] + (comAndares ? 24 + 5 * k : 14), Math.max(3, sobe[0] - (comAndares ? 10 + 6 * k : 14))];
    const caminho: [number, number][] = [desce, [dir, desce[1]], [dir, vao], [esq, vao], [esq, sobe[1]], sobe];
    return { ...q, pontos: lb > la ? caminho : caminho.reverse() };
  });
  return { largura, altura: c.altura + (dobras - 1) * alto, pecas };
}

/** Uma árvore de muitos andares com menos espaço entre um e outro: o tamanho dos nós não muda. */
export function achatar(c: CenaDoNucleo, estreita: boolean): CenaDoNucleo | null {
  const ys = fileirasDeNos(c).fs.map((f) => f.y);
  // no telefone a altura é dividida com todo o resto, e já com três andares isso conta
  if (ys.length < (estreita ? 3 : 5)) return null;
  const novos = ys.map((_, i) => ys[0] + ys.slice(1, i + 1).reduce((s, y, k) => s + Math.max(50, (y - ys[k]) * 0.76), 0));
  const vai = (y: number) => {
    const i = ys.reduce((m, r, k) => (Math.abs(r - y) < Math.abs(ys[m] - y) ? k : m), 0);
    // o que está junto do nó anda com ele, e o que está no meio do caminho se aperta
    if (Math.abs(y - ys[i]) <= 20 || y < ys[0] || y > ys[ys.length - 1]) return novos[i] + y - ys[i];
    const k = y > ys[i] ? i : i - 1;
    return novos[k] + 20 + ((y - ys[k] - 20) / Math.max(1, ys[k + 1] - ys[k] - 40)) * (novos[k + 1] - novos[k] - 40);
  };
  const sobra = ys[ys.length - 1] - novos[novos.length - 1];
  if (sobra < 30) return null;
  // sem altura para dois nomes empilhados no mesmo nó, o de cima vai para o lado do outro
  const nomes = c.pecas.filter((q) => q.tipo === 'texto' && q.ancora === 'start' && q.chave?.startsWith('nome:')).sort((a, b) => b.y! - a.y!);
  const vaiPara = new Map<Peca, { x: number; y: number }>();
  for (const [i, q] of nomes.entries()) {
    const deBaixo = nomes.slice(0, i).filter((o) => o.x === q.x && o.y! - q.y! < 20 && !ys.some((y) => y > q.y! && y < o.y!)).pop();
    if (deBaixo) vaiPara.set(q, { x: (vaiPara.get(deBaixo)?.x ?? deBaixo.x!) + ((deBaixo.texto ?? '').length + 1) * 7.4, y: vaiPara.get(deBaixo)?.y ?? deBaixo.y! });
  }
  const pecas = vaiPara.size ? c.pecas.map((q) => (vaiPara.has(q) ? { ...q, ...vaiPara.get(q)! } : q)) : c.pecas;
  return { largura: c.largura, altura: c.altura - sobra, pecas: pecas.map((q) => (q.tipo === 'circulo' ? { ...q, cy: vai(q.cy!) } : q.tipo === 'linha' ? { ...q, pontos: q.pontos?.map(([x, y]): [number, number] => [x, vai(y)]) } : q.tipo === 'texto' ? { ...q, y: vai(q.y!) } : { ...q, y: vai(q.y! + (q.altura ?? 0) / 2) - (q.altura ?? 0) / 2 })) };
}

/** A árvore de um heap sem o vetor que o núcleo desenha embaixo dela. Nada quando a estrutura é outra. */
export function soArvore(c: CenaDoNucleo): CenaDoNucleo | null {
  const doVetor = (q: Peca) => /^hv[vi]/.test(q.chave ?? '');
  const ys = c.pecas.filter(doVetor).map((q) => q.y ?? 0);
  if (!ys.length || !c.pecas.some((q) => q.tipo === 'caixa' && !doVetor(q))) return null;
  const pecas = c.pecas.filter((q) => !doVetor(q) && !(q.tipo === 'texto' && (q.y ?? 0) > Math.min(...ys) - 24));
  const lado = pecas.flatMap((q) => (q.tipo === 'caixa' ? [q.x!, q.x! + q.largura!] : []));
  const sobra = Math.min(...lado) - 12;
  const largura = Math.max(...lado) + 12 - sobra;
  const andar = (q: Peca): Peca => ({ ...q, x: q.x === undefined ? q.x : q.x - sobra, pontos: q.pontos?.map(([x, y]): [number, number] => [x - sobra, y]) });
  return { largura, altura: Math.min(...ys) - 30, pecas: pecas.map(andar) };
}

/** O que o programa anota num nó vem com o nome do campo cortado: `salario 15.0` era `salarioBase`. Aqui ele volta inteiro. */
function comNomesInteiros(c: CenaDoNucleo, p: Passo): CenaDoNucleo {
  let mudou = false;
  const pecas = c.pecas.map((q) => {
    const m = q.tipo === 'texto' ? /^o(\d+)\.r\d*$/.exec(q.chave ?? '') : null;
    const [, nome, valor] = m ? (/^([\p{L}\d_]+)…? (.*)$/u.exec(q.texto ?? '') ?? []) : [];
    const campos = Object.keys((m && nome && p.montao[m[1]]?.campos) || {});
    const inteiro = nome && !campos.includes(nome) ? campos.find((x) => x.startsWith(nome)) : undefined;
    if (!inteiro) return q;
    mudou = true;
    return { ...q, texto: `${cortar(inteiro, 16)} ${valor}` };
  });
  return mudou ? { ...c, pecas } : c;
}
/** Numa fileira de baldes, o nome de quem segura um deles (`balde`) fica no fim da linha dele, do começo ao fim do laço. */
function comBaldeNaMao(c: CenaDoNucleo, d: Desenho, p: Passo): CenaDoNucleo {
  const linhas = p.montao[String(d.id)]?.itens;
  if (!linhas || !c.pecas.some((q) => q.chave === 'bi0')) return c;
  const mais = p.desenhos.flatMap((x): Peca[] => {
    const l = x.id === d.id || x.cena ? -1 : linhas.findIndex((v) => v.ref === x.id);
    const dono = l < 0 ? undefined : c.pecas.find((q) => q.chave === `b${l}`);
    if (!dono) return [];
    const daLinha = c.pecas.filter((q) => q.tipo === 'caixa' && Math.abs(q.y! - dono.y!) < 3);
    const ja = c.pecas.find((q) => q.tipo === 'texto' && q.texto?.startsWith('←') && Math.abs(q.y! - 21 - dono.y!) < 6);
    const fim = Math.max(...daLinha.map((q) => q.x! + q.largura!), ja ? ja.x! + ja.texto!.length * 7.4 : 0) + 10;
    const nomes = x.nomes.filter((n) => !/[.[]/.test(n) && !c.pecas.some((q) => q.chave === `nome:${n}`));
    return nomes.length ? [{ tipo: 'texto', x: fim, y: dono.y! + 21, texto: `${ja ? '' : '← '}${nomes.join(', ')}`, ancora: 'start', ativo: true, chave: `nome:${nomes[0]}` }] : [];
  });
  return mais.length ? { ...c, pecas: [...c.pecas, ...mais] } : c;
}

const ehNota = (q: Peca) => q.tipo === 'texto' && /\.r\d+$/.test(q.chave ?? '');
const enxutas = new WeakMap<object, { cena: CenaDoNucleo; legenda: string } | null>();
/**
 * `distancia 4` embaixo de cada vértice: quando o nome, repetido em todos, taparia outra nota, um
 * vértice ou o peso de uma aresta, cada um fica só com o valor, e o nome é dito uma vez, embaixo do título.
 * A conta usa um valor de três letras, para o desenho não trocar de jeito no meio do programa.
 */
function comLegenda(c: CenaDoNucleo): { cena: CenaDoNucleo; legenda: string } | null {
  const ja = enxutas.get(c);
  if (ja !== undefined) return ja;
  const conta = () => {
    const notas = c.pecas.filter(ehNota);
    const nomes = new Set(notas.map((q) => /^([\p{L}\d_]+…?) \S+$/u.exec(q.texto ?? '')?.[1]));
    const [nome] = nomes;
    if (nomes.size !== 1 || !nome || !notas.length) return null;
    // aqui a letra da nota tem 24, e a medida do núcleo é a da tela dividida por CRESCE
    const meia = larguraDe(nome.length + 4, 24) / CRESCE / 2;
    const larga = meia * 2 > 34 * 2.6;
    // conta como se todos já tivessem a nota: ela chega aos poucos
    const donos = c.pecas.filter((q) => q.tipo === 'circulo' && q.chave);
    // a que já foi para um lado livre do nó não bate em nada
    const aoLado = new Set(notas.filter((q) => { const o = donos.find((x) => x.chave === q.chave!.replace(/\.r\d*$/, '')); return o && (q.ancora !== 'middle' || q.y! < o.cy!); }).map((q) => q.chave!.replace(/\.r\d*$/, '')));
    const batem = donos.filter((q) => !aoLado.has(q.chave!)).map((q) => ({ x: q.cx!, y: q.cy! + q.r! + 13, dono: q })).some((q) =>
      [...c.pecas.filter((o) => !ehNota(o)), ...donos.map((o): Peca => ({ tipo: 'texto', chave: '.r0', x: o.cx!, y: o.cy! + o.r! + 13 }))].some((o) => {
        const peso = o.papel === 'etiqueta';
        if (o === q.dono || (ehNota(o) && o.x === q.x && o.y === q.y) || /^nome:/.test(o.chave ?? '') || !(peso || o.tipo === 'texto' || o.tipo === 'circulo')) return false;
        const [ox, oy, om, oa] = peso ? [o.x! + o.largura! / 2, o.y! + o.altura! / 2 + 4, o.largura! / 2, o.altura! / 2 + 5] : o.tipo === 'circulo' ? [o.cx!, o.cy!, o.r!, o.r! + 6] : [o.x!, o.y!, ehNota(o) ? meia : ((o.texto ?? '').length * 7.4) / 2, 11];
        return Math.abs(oy - q.y! + (o.tipo === 'circulo' ? 5 : 0)) < oa && Math.abs(ox - q.x!) < om + meia + 2;
      }),
    );
    return larga || batem ? { cena: { ...c, pecas: c.pecas.map((q) => (ehNota(q) ? { ...q, texto: q.texto!.slice(nome.length + 1) } : q)) }, legenda: `embaixo: ${nome}` } : null;
  };
  const r = conta();
  enxutas.set(c, r);
  return r;
}

/** O heap vazio avisa duas vezes, na árvore e no vetor em que ela mora: basta uma. */
function umAvisoSo(d: Desenho): Desenho {
  const ps = d.cena!.pecas;
  return ps.length > 1 && ps.every((q) => q.tipo === 'texto' && /^\(.*vazi[ao]\)$/.test(q.texto ?? '')) ? { ...d, cena: { ...d.cena!, pecas: [{ ...ps[0], texto: '(vazio)' }] } } : d;
}

export function blocosDaCena(desenho: Desenho, p: Passo, t: Tamanhos, estreita: boolean, g?: NoGrafo): Bloco[] {
  const d = umAvisoSo(comPares(desenho, p, estreita));
  const todas = comNomesInteiros(comBaldeNaMao(naTela(d, estreita), d, p), p);
  // muitos nós que já saíram, cada um ainda ligado a quem ficou, cobririam de setas a estrutura em uso
  const soltas = (p.sairam?.size ?? 0) > 1 && !p.soPassou ? new Set(todas.pecas.flatMap((q) => (q.tipo === 'linha' && p.sairam!.has(/^(o\d+)[<>]/.exec(q.chave ?? '')?.[1] ?? '') ? [q] : []))) : null;
  const inteira = soltas?.size ? { ...todas, pecas: todas.pecas.filter((q) => !soltas.has(q)) } : todas;
  const deFora = nomesDeFora(d, p);
  const apagadas = deFora.length ? new Set([...(p.sairam ?? []), ...deFora]) : p.sairam;
  const c = cenasDe(t, p);
  const pronta = estaPronta(t, d.id, p);
  const maior = pronta ? [pronta.w, pronta.h] : (c.cena.get(d.id) ?? [0, 0]);
  const cheia: [number, number] = [Math.max(maior[0], inteira.largura), Math.max(maior[1], inteira.altura)];
  const formas: Bloco[] = [blocoDaCena(d, inteira, cheia, t, p, g, daChamada.get(p), apagadas)];
  // uma árvore que também mostra o vetor em que ela mora: quando falta lugar, fica só a árvore
  const so = soArvore(d.cena!);
  const lugarSo = c.soArvore.get(d.id);
  // vazio, o heap não tem árvore, mas guarda o mesmo lugar
  if (lugarSo) formas.push({ ...blocoDaCena(d, so ?? d.cena!, lugarSo, t, p, g, daChamada.get(p), apagadas), id: 'so', perde: 0.12 });
  const lugarDasNotas = c.comNotas.get(d.id);
  if (lugarDasNotas) formas.push({ ...blocoDaCena(d, notasEmbaixo(d) ?? inteira, lugarDasNotas, t, p, g, daChamada.get(p), apagadas), id: 'notas', perde: 0.14 });
  // andares demais: eles se aproximam, para os nós não encolherem
  const lugarBaixo = c.achatada.get(d.id);
  if (lugarBaixo) formas.push({ ...blocoDaCena(d, achatar(inteira, estreita) ?? inteira, lugarBaixo, t, p, g, daChamada.get(p), apagadas), id: t.rasas.has(d.id) ? 'baixa' : 'achatada', perde: 0.05 });
  const [curto, lugarCurto] = [t.encurta.get(d.id), c.perto.get(d.id)];
  const junta = curto && lugarCurto ? chegarPerto(d, curto) : null;
  if (junta) formas.push({ ...blocoDaCena(d, junta, [Math.max(lugarCurto![0], junta.largura), Math.max(lugarCurto![1], junta.altura)], t, p, g, daChamada.get(p), apagadas), id: 'perto', perde: 0.05 });
  // uma árvore larga demais para a tela em pé: os filhos embaixo do pai, recuados
  const daFase = c.recuada.get(d.id);
  const recuada = daFase?.serve ? daFase : undefined;
  // com um filho sozinho o lado dele se perde: só quando de outro jeito a letra não se leria
  const seguro = !!recuada && recuada.contra < recuada.vezes * 0.4;
  // vale a maior largura do programa inteiro: a árvore não pode ter esta forma só em uma parte dele
  const larga = recuada ? Math.max(...t.fases.map((f) => f.cena.get(d.id)?.[0] ?? 0)) : 0;
  const lista = recuada && larga > (seguro ? 420 : 620) ? deLado(d, p) : null;
  if (lista) formas.push({ ...blocoDaCena(d, lista, [recuada!.w, recuada!.h], t, p, g, daChamada.get(p), apagadas), id: 'recuada', perde: d.irmaos ? 0.05 : !seguro ? 0.6 : recuada!.varios ? 0.2 : 0.4 });
  c.dobradas.get(d.id)?.forEach(({ porLinha, w, h }, i) => formas.push({ ...blocoDaCena(d, dobrar(naTela(d, false), porLinha, donosDosTextos(d)), [w, h], t, p, g, daChamada.get(p), apagadas), id: `dobra${i}`, perde: 0.05 * (i + 1) }));
  // a que não se quebra pode vir com a letra menor, para as outras não encolherem junto
  const menores = (b: Bloco) => [0.8, 0.64, 0.5].map((k) => ({ ...emEscala(b, k), id: `${b.id ?? 0}/${k}`, k }));
  const lugarVirado = c.virados.get(d.id);
  const virado = lugarVirado ? (estreita ? (/^(árvore|tabela_hash)$/.test(d.forma) ? (deOutroJeito(d) ?? inteira) : (grafoEmPe(d) ?? inteira)) : d.forma === 'grafo' ? (grafoDeitado(d) ?? inteira) : d.forma === 'árvore' ? (arvoreDeitada(d) ?? inteira) : (emDuasColunas(d) ?? inteira)) : null;
  const outro = virado ? { ...blocoDaCena(d, virado, lugarVirado!, t, p, g, daChamada.get(p), apagadas), id: 'virado' } : null;
  return [...formas, ...(outro ? [outro] : []), ...menores(formas[0]), ...(outro ? menores(outro) : [])];
}

/** `ini` e `isto.ini` no mesmo nó são o mesmo ponteiro: fica o nome curto, no lugar mais perto do nó. */
export function semRepetir(pecas: Peca[]): Peca[] {
  const colunas = new Map<string, Peca[]>();
  for (const q of pecas) if (q.tipo === 'texto' && q.ancora === 'middle' && q.chave?.startsWith('nome:') && q.texto) colunas.set(`${q.x}`, [...(colunas.get(`${q.x}`) ?? []), q]);
  const troca = new Map<Peca, Peca | null>();
  for (const qs of colunas.values()) {
    const curto = (q: Peca) => q.texto!.split('.').pop()!;
    const ficam = qs.filter((q) => !(q.texto!.includes('.') && qs.some((o) => o !== q && o.texto === curto(q))));
    if (ficam.length === qs.length) continue;
    // as linhas continuam as mesmas, a partir da do nó
    const ys = qs.map((q) => q.y!);
    for (const q of qs) troca.set(q, null);
    ficam.forEach((q) => troca.set(q, { ...q, y: ys[ficam.indexOf(q)] }));
  }
  return troca.size ? pecas.flatMap((q) => (troca.has(q) ? (troca.get(q) ?? []) : [q])) : pecas;
}

/** A letra de uma peça do núcleo, para o texto caber nela. */
export const letraDaPeca = (q: Peca) => (q.tipo === 'circulo' ? Math.min(31, ((q.r || 17) * CRESCE * 1.75) / Math.max(1, (q.texto || '').length * 0.6)) : Math.min(30, ((q.largura || 0) * CRESCE * 0.86) / Math.max(1, Math.max(...(q.texto || '').split('\n').map((t) => t.length)) * 0.6)));
export const letraDaCena = (c: CenaDoNucleo) => {
  const ls = c.pecas.filter((q) => q.texto && (q.tipo === 'circulo' || (q.tipo === 'caixa' && (!q.papel || q.papel === 'valor')))).map(letraDaPeca);
  return ls.length ? Math.max(0.7, Math.min(1, ls.reduce((a, b) => a + b, 0) / ls.length / 30)) : 1;
};

export function blocoDaCena(d: Desenho, inteira: NonNullable<Desenho['cena']>, [lw, lh]: [number, number], t: Tamanhos, passo: Passo, g?: NoGrafo, chamada?: number, saiu?: Set<string>): Bloco {
  const K = CRESCE;
  const jaDita = dosNos.get(passo)?.legenda.get(d.id) ?? (d.embaixo ? `embaixo: ${d.embaixo}` : d.embaixo);
  const enxuta = d.forma === 'grafo' && jaDita === undefined ? comLegenda(inteira) : null;
  const c = enxuta?.cena ?? inteira;
  const doNo = jaDita ?? enxuta?.legenda;
  const campos = passo.montao[String(d.id)]?.campos;
  const seus = d.notas?.flatMap((n) => (campos?.[n] && campos[n].tipo !== 'nulo' && (campos[n].texto ?? '').length < 16 ? [`${n} ${campos[n].texto}`] : [])).join(', ');
  const dita = seus === undefined ? doNo : [doNo, seus].filter(Boolean).join('   ');
  const legenda = inteira.aoLado ? dita?.replace(/^embaixo/, 'junto do nó') : dita;
  // a legenda dos nós tem uma linha só dela, embaixo do nome
  const alto = legenda !== undefined ? 64 : 34;
  const [w, h] = [lw * K, lh * K];
  const ramos = ramosDe(d, c, passo);
  const pilha = c.pecas.some((p) => p.tipo === 'moldura' && p.abertura === 'cima');
  const fila = c.pecas.some((p) => p.tipo === 'moldura' && p.abertura === 'lados');
  // a pilha cresce para cima e a fila para o lado: o que já estava não sai do lugar
  const entra: [number, number] = pilha ? [0, -150] : fila ? [150, 0] : [0, -60];
  const sai: [number, number] = pilha ? [0, -150] : fila ? [-150, 0] : [0, -60];
  return {
    w: Math.max(w, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180, legenda ? larguraDe(legenda.length, 23) : 0),
    h: h + alto,
    letra: letraDaCena(c),
    por(m, x, y) {
      const x0 = fila ? x - w / 2 : x - (c.largura * K) / 2;
      const y0 = pilha ? y + (h + alto) / 2 - c.altura * K : y - (h + alto) / 2 + alto;
      const em = (px: number, py: number): [number, number] => [x0 + px * K, y0 + py * K];
      // o nome fica em cima do que a estrutura mostra agora
      const lados = c.pecas.flatMap((p) => (p.tipo === 'circulo' ? [p.cx! - p.r!, p.cx! + p.r!] : p.tipo === 'caixa' || p.tipo === 'moldura' ? [p.x!, p.x! + (p.largura || 0)] : []));
      const so = c.pecas.find((p) => p.tipo === 'texto');
      if (lados.length) titulo(m, d, em((Math.min(...lados) + Math.max(...lados)) / 2, 0)[0], y - (h + alto) / 2 + 12, 'c');
      else titulo(m, d, em(so?.x || 0, 0)[0], y - (h + alto) / 2 + 12, ANCORA[so?.ancora || ''] ?? 'e');
      const nome = m.get(`bloco:${d.id}`);
      if (legenda && nome && (lados.length || seus)) m.set(`legenda:${d.id}`, novo({ forma: 'texto', x: nome.x, y: nome.y + 29, texto: legenda, tam: 24, mono: false, apagado: 0.25, anc: nome.anc }));
      // o caminho que a linha fez pela estrutura
      const noCaminho = (p: Peca) => (d.forma === 'grafo' ? {} : { ...(p.uso === 'passada' ? { usado: 1 } : {}), ...(chamada !== undefined && p.chave === `o${chamada}` ? { uso: 0.16 } : {}) });
      // que variáveis estão neste vértice
      const nomesEm = (p: Peca, cx: number, cy: number, rx: number, ry: number) =>
        g?.agora.filter((a) => a.em === p.chave && a.nome !== '_').forEach((a) => {
          const lugares: Ator['lugares'] = [[cx, cy - ry - 22, 'c'], [cx + rx + 14, cy, 'e'], [cx - rx - 14, cy, 'd'], [cx, cy + ry + 34, 'c'], [cx, cy - ry - 49, 'c'], [cx + rx + 14, cy + 27, 'e'], [cx - rx - 14, cy + 27, 'd'], [cx, cy + ry + 61, 'c'], [cx, cy - ry - 76, 'c'], [cx + 12, cy - ry - 18, 'e'], [cx - 12, cy - ry - 18, 'd']];
          m.set(`vertice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: cx, y: lugares[0][1], texto: a.nome, tam: 23, peso: 700, camada: 5, tapa: 1, lugares }));
        });
      /** Que variáveis guardam esta ligação e, com três ou mais filhos diferentes, por que campo ela sai. */
      const nomesNaLigacao = (p: Peca, ps: [number, number][]) => {
        const k = Math.floor((ps.length - 1) / 2);
        const [[ax, ay], [bx, by]] = [ps[k], ps[k + 1]];
        const [mx, my] = ps.length % 2 ? ps[(ps.length - 1) / 2] : [(ax + bx) / 2, (ay + by) / 2];
        const dist = Math.hypot(bx - ax, by - ay) || 1;
        const [nx, ny] = [-(by - ay) / dist, (bx - ax) / dist];
        g?.naLigacao?.filter((a) => a.em === p.chave).forEach((a, i) => {
          const lugares: Ator['lugares'] = [1, -1].map((s) => [mx + nx * 26 * s, my + ny * 26 * s + i * 26, nx * s > 0.3 ? 'e' : nx * s < -0.3 ? 'd' : 'c']);
          m.set(`vertice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], anc: lugares[0][2], texto: a.nome, tam: 23, peso: 700, camada: 5, tapa: 1, lugares }));
        });
        // `leste` de um lado da porta e `oeste` do outro: cada um encostado no lado de quem sai por ali
        for (const [lado, ini, prox] of [['a', ps[0], ps[1]], ['b', ps[ps.length - 1], ps[ps.length - 2]]] as const) {
          const dito = c.pecas.find((q) => q.tipo === 'texto' && q.chave === `${p.chave}.${lado}`)?.texto;
          if (!dito) continue;
          const longe = Math.hypot(prox[0] - ini[0], prox[1] - ini[1]) || 1;
          const [ux, uy] = [(prox[0] - ini[0]) / longe, (prox[1] - ini[1]) / longe];
          const meia = larguraDe(dito.length, 19) / 2 + 4;
          // de pé, o texto fica do lado da linha; deitada, em cima ou embaixo dela
          const perto = (anda: number, s: number): [number, number, Ator['anc']] => (Math.abs(ux) < 0.35 ? [ini[0] + ux * anda + 9 * s, ini[1] + uy * anda, s > 0 ? 'e' : 'd'] : [ini[0] + ux * (meia + anda - 14) - uy * 15 * s * Math.sign(ux), ini[1] + uy * (meia + anda - 14) + (Math.abs(ux) > 0.9 ? 15 : 15 + meia * Math.abs(uy) * 0.6) * s, 'c']);
          const lugares: Ator['lugares'] = [16, 34, 52, 2].flatMap((anda) => [perto(anda, Math.abs(ux) < 0.35 ? 1 : -1), perto(anda, Math.abs(ux) < 0.35 ? -1 : 1)]);
          m.set(`cena:${d.id}:${p.chave}.${lado}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], anc: lugares[0][2], texto: dito, tam: 19, apagado: 0.4, camada: 1, lugares }));
        }
        const ramo = ramos?.get(p.chave ?? '');
        // no meio da linha ou, se ali já tem um nome, mais perto do pai ou do lado
        const lugares: Ator['lugares'] = [[mx, my, 'c'], [mx + (ax - mx) * 0.4, my + (ay - my) * 0.4, 'c'], ...[1, -1].map((s): [number, number, Ator['anc']] => [mx + nx * 16 * s, my + ny * 16 * s, nx * s > 0 ? 'e' : 'd'])];
        // na lista recuada quem entra para a direita já é filho, e o nome que falta é o do irmão, do lado de fora da linha dele
        if (ramo && d.irmaos && ps.length > 2) {
          if (ps.length > 3) m.set(`ramo:${d.id}:${p.chave}`, novo({ forma: 'texto', x: mx - 8, y: my, anc: 'd', texto: ramo, tam: 19, apagado: 0.4, camada: 1 }));
        } else if (ramo) m.set(`ramo:${d.id}:${p.chave}`, novo({ forma: 'texto', x: mx, y: my, texto: ramo, tam: 19, apagado: 0.4, camada: 1, tapa: 1, lugares }));
      };
      /** O nó que já saiu da estrutura, a ligação dele e o que está escrito nele. */
      const longe = (k = '') => (saiu && [...saiu].some((o) => k === o || k.startsWith(`${o}.`) || k.startsWith(`${o}>`) || k.startsWith(`${o}<`)) ? { apagado: 0.72 } : {});
      semRepetir(c.pecas).forEach((q: Peca, i) => {
        const p = /^`[^`]`$/u.test(q.texto ?? '') ? { ...q, texto: q.texto!.replace(/`/g, '').replace(' ', '␣') } : q;
        const chave = `cena:${d.id}:${p.chave || `p${i}`}`;
        if (p.tipo === 'linha') {
          const pontos = (p.pontos || []).map(([a, b]) => em(a, b));
          const espera = p.uso === 'espera';
          if (pontos.length > 1) nomesNaLigacao(p, pontos);
          if (pontos.length > 1) m.set(chave, novo({ forma: 'aresta', pontos, x: pontos[0][0], y: pontos[0][1], w: 3.4, seta: p.seta ? 1 : 0, setaInicio: p.setaInicio ? 1 : 0, apagado: espera ? 0.4 : 0.25, oco: espera ? 1 : 0, camada: -1, ...noGrafo(g, d, p.chave), ...longe(p.chave) }));
        } else if (p.tipo === 'circulo') {
          const [cx, cy] = em(p.cx || 0, p.cy || 0);
          const r = (p.r || 17) * K;
          const fora = p.papel === 'livre';
          m.set(chave, novo({ forma: 'disco', x: cx, y: cy, w: r * 2, h: r * 2, esp: fora ? 0 : 26, oco: fora ? 1 : 0, apagado: fora ? 0.55 : 0, texto: p.texto || '', tam: letraDaPeca(p), cor: p.cor === 'vermelho' ? '#c4463d' : p.cor === 'preto' ? '#3b3934' : '', entra, ...noCaminho(p), ...noGrafo(g, d, p.chave), ...longe(p.chave) }));
          nomesEm(p, cx, cy, r, r);
        } else if (p.tipo === 'texto' && m.has(chave)) {
          // o texto de uma ponta da ligação já foi escrito com ela
        } else if (p.tipo === 'texto') {
          const [tx, ty] = em(p.x || 0, p.y || 0);
          // o que o programa anota num nó (`nivel 2`) é para ler
          const nota = /\.r\d*$/.test(p.chave ?? '');
          m.set(chave, novo({ forma: 'texto', x: tx + (nota ? (p.ancora === 'end' ? -7 : p.ancora === 'start' ? 7 : 0) : 0), y: ty - (p.pequeno ? 7 : 9), texto: p.texto || '', tam: ((nota ? 24 : p.pequeno ? 20 : 26) * K) / CRESCE, peso: p.ativo ? 700 : 500, apagado: p.ativo ? 0 : nota ? 0.15 : 0.45, tapa: nota ? 1 : 0, anc: ANCORA[p.ancora || ''] ?? 'e', camada: p.ativo ? 5 : 0, ...longe(p.chave), ...(p.ativo && saiu?.has(p.chave ?? '') ? { apagado: 0.6 } : {}) }));
        } else {
          const [bw, bh] = [(p.largura || 0) * K, (p.altura || 0) * K];
          const [bx, by] = em(p.x || 0, p.y || 0);
          const base = { x: bx + bw / 2, y: by + bh / 2, w: bw, h: bh };
          if (p.tipo === 'moldura') m.set(chave, novo({ forma: 'moldura', ...base, abre: p.abertura === 'cima' ? 'cima' : p.abertura === 'lados' ? 'lados' : '', apagado: 0.2, camada: -2 }));
          else if (p.papel === 'etiqueta') m.set(chave, novo({ forma: 'texto', x: base.x, y: base.y, texto: (p.texto || '').replace(/^`(.)`$/u, '$1'), tam: /^`?\p{L}`?$/u.test(p.texto || '') ? 31 : /^(.|`.`)$/u.test(p.texto || '') ? 24 : (p.texto || '').length < 4 ? 21 : 20, mono: false, apagado: 0.35, camada: 1, tapa: 1 }));
          else if (p.papel === 'ponteiro') m.set(chave, novo({ ...base, esp: 18, texto: '•', tam: 30, apagado: 0.2, ...longe(p.chave) }));
          else {
            const livre = p.papel === 'livre';
            m.set(chave, novo({ ...base, esp: livre ? 0 : 28, oco: livre ? 1 : 0, apagado: livre ? 0.3 : 0, r: 6, texto: p.texto || '', tam: letraDaPeca(p), entra, sai, ...noCaminho(p), ...noGrafo(g, d, p.chave), ...longe(p.chave) }));
            nomesEm(p, base.x, base.y, bw / 2, bh / 2);
          }
        }
      });
      // na lista recuada, o nome de uma fila de irmãos de dentro cairia em cima da linha da fila de fora, que já diz o mesmo
      if (d.irmaos) {
        const linhas = [...m.values()].flatMap((x) => (x.forma === 'aresta' && x.pontos && x.pontos.length > 3 ? [x.pontos] : []));
        for (const [k, r] of [...m]) {
          if (!k.startsWith('ramo:') || r.anc !== 'd') continue;
          const esq = r.x - larguraDe((r.texto ?? '').length, r.tam);
          const [cima, baixo] = [r.y - r.tam / 2, r.y + r.tam / 2];
          if (linhas.some((ps) => ps.slice(1).some(([x, y], i) => x === ps[i][0] && x > esq && x < r.x && Math.max(y, ps[i][1]) > cima && Math.min(y, ps[i][1]) < baixo))) m.delete(k);
        }
      }
    },
  };
}
