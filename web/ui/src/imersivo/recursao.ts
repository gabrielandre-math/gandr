// A recursão que se divide: quando cada chamada faz duas ou mais, a pilha de
// chamadas mostra só um galho de cada vez. Aqui fica o desenho de todas elas,
// com a de agora acesa e, do lado de cada uma, o que ela devolveu.
import type { Acontecimento, Andar, Estado } from './acontecimentos';
import { novo, type Atores } from './arranjo';
import { larguraDe, nota } from './medidas';
import { cortar, VAO } from './acontecimentos';
import type { Bloco } from './planta';
import { ehRef, recursaoEm, type Montao, type Passo, type Valor } from './rastro';

interface Chamada {
  pai: Chamada | null;
  filhas: Chamada[];
  funcao: string;
  /** Qual função guardada numa variável rodou: duas podem se chamar `r`, cada uma na vez dela. */
  corpo?: number | null;
  /** Os parâmetros que são um valor simples, com o que cada um recebeu. */
  recebeu: Map<string, string>;
  /** Os que são um vetor pequeno de valores simples: qual vetor e o que havia nele. */
  vetores: Map<string, { ref: number; texto: string; nomes: string[] }>;
  comObjeto: boolean;
  /** Em que momento ela começou, quando terminou e o que devolveu. */
  nasce: number;
  acaba: number;
  valor?: string;
  /** As variáveis simples de quem chamou, na hora da chamada. */
  deQuem: Map<string, string>;
  /** A variável que guarda o que ela devolve: `var com = melhor(…)`. */
  guardaEm?: string;
}
export interface ArvoreDeChamadas {
  raizes: Chamada[];
  /** Os vetores que o programa entregou às primeiras chamadas, escritos no cartão delas. */
  daRaiz: number[];
  /** As que entram no desenho. */
  dela: Set<Chamada>;
  /** O desenho com todas cabe num quadro. Sem isso, só existe o do caminho aberto. */
  inteira: boolean;
  /** Por que nome sai cada galho, quando quem chamou guarda cada resposta numa variável diferente. */
  galho: (c: Chamada) => string | undefined;
  /** O desenho só do caminho aberto: de cada andar, as irmãs que já responderam. */
  caminho: { h: number; passo: number; linhas: number; beira: number; colunas: { caminho: number; largo: number } };
  /** A largura dele com tantas colunas. */
  larguraDoCaminho: (colunas: number) => number;
  titulo: string;
  escrito: (c: Chamada, acabou: boolean) => string;
  /** O que ela devolveu fica escrito nela mesma, e não do lado. */
  dentro: (c: Chamada) => boolean;
  /** A largura de cada uma: um pedaço do vetor pede mais do que um número. */
  largura: (c: Chamada) => number;
  /** O lugar de cada chamada, a partir do canto da árvore dela. */
  lugares: Map<Chamada, { x: number; y: number }>;
  w: number;
  h: number;
  /** As raízes estão todas no mesmo desenho, lado a lado. */
  juntas: boolean;
}

/** O que um estado mostra da árvore: em que momento ele está e qual chamada está rodando. */
const quando = new WeakMap<Estado, { agora: number; aberta: Chamada | null }>();
const doTrecho = new WeakMap<Passo, ArvoreDeChamadas>();
export const arvoreDeChamadas = (passos: Passo[]) => (passos.length ? doTrecho.get(passos[0]) : undefined);

const ALTO = 50;
const DESCE = 88;
/** Mais chamadas do que isso não se leem num desenho pequeno. */
const MUITAS = { total: 34, folhas: 12, andares: 7 };
/** No desenho do caminho aberto: as irmãs lado a lado e os andares, os últimos quando há mais. */
const NO_CAMINHO = { irmas: 5, linhas: 6, desce: 80 };

/** Mais letras do que isso não cabem no cartão de uma chamada. */
const NO_CARTAO = 31;
/** `Rita`: por que nome cada item se reconhece, quando ele é uma tupla, um registro ou um texto. */
function nomeDoItem(v: Valor, montao: Montao): string | null {
  const o = ehRef(v) ? montao[String(v.ref)] : undefined;
  const dentro = !o ? [v] : o.tipo === 'tupla' ? o.itens : o.campos ? Object.values(o.campos) : undefined;
  if (!dentro || (o && dentro.some(ehRef))) return null;
  return (dentro.find((x) => x.tipo === 'texto') ?? dentro[0])?.texto?.replace(/^["`]|["`]$/gu, '') || null;
}
/** Os nomes numa linha só; sem lugar, cada um fica com as primeiras letras. */
function emLinha(nomes: string[]): string | null {
  if (nomes.some((n) => !n || /\s/.test(n))) return null;
  const cabem = Math.floor((NO_CARTAO + 1) / nomes.length) - 1;
  const inteiro = nomes.join(' ');
  if (inteiro.length <= NO_CARTAO) return inteiro;
  return cabem < 3 ? null : nomes.map((n) => (n.length > cabem ? `${n.slice(0, cabem - 1)}.` : n)).join(' ');
}
/** `8 3 5`: o que há num vetor pequeno, sem os colchetes. */
function emCasas(v: Valor, montao: Montao): string | null {
  const c = ehRef(v) ? montao[String(v.ref)] : undefined;
  if (!c?.itens || c.tipo !== 'vetor' || c.itens.length > 8) return null;
  if (c.itens.some((x) => ehRef(x) || (x.texto ?? '').length > 4)) return emLinha(c.itens.map((x) => nomeDoItem(x, montao) ?? ''));
  return c.itens.map((x) => x.texto ?? '').join(' ') || '[]';
}
/** `[("Beto", 9), Jogo(nome: "Pong", ano: 1972)]` são Beto e Pong. O texto da conta pode vir cortado; aí a memória tem o vetor inteiro. */
function devolvidoEmNomes(todo: string, ps: Passo[], recebido: { ref: number; nomes: string[] }): string | undefined {
  const itens: string[] = [''];
  let [fundura, aspas] = [0, false];
  for (const c of todo.slice(1)) {
    if (c === '"') aspas = !aspas;
    if (!aspas && /[([{]/.test(c)) fundura++;
    if (!aspas && /[)\]}]/.test(c) && --fundura < 0) break;
    if (!aspas && !fundura && c === ',') itens.push('');
    else itens[itens.length - 1] += c;
  }
  const cortado = /(?:…|\.{3})\]?$/.test(todo);
  if (cortado && !/"[^"]*"/.test(itens[itens.length - 1])) itens.pop();
  // um objeto se escreve pelo nome da classe e o que há nele
  if (!itens.length || !itens.every((t) => /^\s*(?:"|\(|\p{Lu}[\p{L}\d_]*[ (])/u.test(t))) return undefined;
  const nomes = itens.map((t) => /"([^"]*)"/.exec(t)?.[1] ?? /(?:[(:]\s*)([^\s,)]+)/.exec(t)?.[1] ?? '');
  const fecha = (xs: string[]) => { const r = emLinha(xs); return r && `[${r}]`; };
  if (!cortado || nomes.length === recebido.nomes.length) return fecha(nomes) ?? undefined;
  // falta um só: é o que o pedaço tinha e ainda não apareceu
  const faltam = recebido.nomes.slice();
  for (const n of nomes) if (faltam.includes(n)) faltam.splice(faltam.indexOf(n), 1);
  if (faltam.length === 1) return fecha([...nomes, faltam[0]]) ?? undefined;
  for (const p of ps)
    // o último que nasceu do tamanho do pedaço
    for (const [id, o] of Object.entries(p.montao).sort((a, b) => Number(b[0]) - Number(a[0]))) {
      if (o.tipo !== 'vetor' || o.itens?.length !== recebido.nomes.length || Number(id) === recebido.ref) continue;
      const xs = o.itens.map((x) => nomeDoItem(x, p.montao) ?? '');
      if (nomes.every((n, i) => n === xs[i])) return fecha(xs) ?? undefined;
    }
  return fecha([...nomes, '…']) ?? undefined;
}
const semColchetes = (t: string) => /^\[(.*)\]$/.exec(t)?.[1].replaceAll(', ', ' ') || t;

/** A pilha das chamadas abertas, para a recursão que faz uma chamada de cada vez. */
export interface Pilha {
  linhas: number;
  titulo: number;
  texto: number;
  /** As funções que devolvem um valor. As outras só esperam e terminam. */
  devolvem: Set<string>;
}
const pilhas = new WeakMap<Passo, Pilha>();
const [LINHA_DA_PILHA, NA_PILHA] = [54, 6];
/** Só quando as chamadas não mexem em nenhuma estrutura, a não ser ler as letras de um texto: aí o assunto do programa são elas. */
export function pilhaDe(passos: Passo[]): Pilha | undefined {
  const mexe = (p: Passo) => p.quadros.length > 1 && (!!p.reta || p.desenhos.some((d) => d.marcas?.lidas.length || d.marcas?.escritas.length));
  return passos.some(recursaoEm) && !passos.some(mexe) ? pilhas.get(passos[0]) : undefined;
}
function medirPilha(passos: Passo[], evs: Acontecimento[]) {
  const r: Pilha = { linhas: 0, titulo: 0, texto: 0, devolvem: new Set() };
  for (const { de, marco, valor } of evs) if (marco === 'retorno' && valor !== undefined) r.devolvem.add(de.andares[de.andares.length - 1].funcao);
  for (const { para } of evs)
    for (const [i, a] of para.andares.entries()) {
      if (!i) continue;
      r.linhas = Math.max(r.linhas, Math.min(i, NA_PILHA));
      [r.titulo, r.texto] = [Math.max(r.titulo, Math.min(a.titulo.length, 30)), Math.max(r.texto, Math.min(textoDaChamada(a.texto, true, a).length, 24))];
    }
  if (r.linhas > 2) pilhas.set(passos[0], r);
}
/** `t = "aab"  i = 0  p = …`: o que a chamada recebeu já está no nome dela. */
const textoDaChamada = (t: string, devolve: boolean, c?: Andar) => (c && t.endsWith(` = ${VAO}`) && (c.volta || c.tem) ? cortar(c.volta || c.tem!, 24) : t === VAO || t === `devolve ${VAO}` ? cortar(c?.volta || 'espera', 24) : (t.length > 24 && / = /.test(t)) || (!devolve && !/ = /.test(t)) ? '' : cortar(t, 24));
export function blocoDaPilha(a: Pilha, e: Estado): Bloco {
  const w = (a.titulo + a.texto + 1) * 24 * 0.6 + 62;
  const alto = LINHA_DA_PILHA + 6;
  return {
    w,
    h: a.linhas * alto + 40,
    letra: 0.8,
    por(m, x, y) {
      const abertas = e.andares.slice(1);
      const fora = abertas.length - a.linhas;
      const y0 = y - (a.linhas * alto + 40) / 2;
      nota(m, 'chamadas', fora > 0 ? `chamadas abertas, e mais ${fora} antes destas` : 'chamadas abertas', x, y0 + 10);
      if (!abertas.length) m.set('pilha:vazia', novo({ x, y: y0 + 40 + LINHA_DA_PILHA / 2, w, h: LINHA_DA_PILHA, oco: 1, apagado: 0.4 }));
      abertas.slice(-a.linhas).forEach((c, k) => {
        const d = Math.max(0, fora) + k;
        const em = d === abertas.length - 1;
        const cy = y0 + 40 + k * alto + LINHA_DA_PILHA / 2;
        m.set(`pilha:${d}`, novo({ x, y: cy, w, h: LINHA_DA_PILHA, esp: em ? 26 : 14, r: 6, apagado: em ? 0 : 0.3 }));
        m.set(`titulo:pilha:${d}`, novo({ forma: 'texto', x: x - w / 2 + 20, y: cy, anc: 'e', texto: cortar(c.titulo, 30), tam: 24, peso: em ? 600 : 400, apagado: em ? 0 : 0.3, camada: 2 }));
        // a conta que espera fica no que sobra da linha, e nunca em cima do fim da chamada
        const sobra = Math.floor((w - 60) / (24 * 0.6)) - Math.min(c.titulo.length, 30) - 1;
        const texto = sobra < 4 ? '' : cortar(textoDaChamada(c.texto, a.devolvem.has(c.funcao), em ? undefined : c), sobra);
        if (texto) m.set(`texto:pilha:${d}`, novo({ forma: 'texto', x: x + w / 2 - 20, y: cy, anc: 'd', texto, tam: 24, peso: 600, apagado: em ? 0 : 0.3, camada: 2 }));
      });
    },
  };
}

/** Acha as chamadas nos acontecimentos do trecho inteiro. */
export function anotarRecursao(passos: Passo[], evs: Acontecimento[], linhaDo: (p: Passo) => string) {
  const todas: Chamada[] = [];
  const pilha: Chamada[] = [];
  let agora = 0;
  const doLaco = new Set(passos.flatMap((p) => /^\s*para\s+(?:cada\s+)?([\p{L}_][\p{L}\d_]*)\s+(?:em|de)\b/u.exec(linhaDo(p))?.[1] ?? []));
  const estados = new Map<Estado, { agora: number; aberta: Chamada[] }>();
  for (const ev of evs) {
    if (!estados.has(ev.de)) estados.set(ev.de, { agora, aberta: pilha.slice() });
    const n = ev.para.andares.length - 1;
    if (ev.marco === 'chamada') {
      agora++;
      while (pilha.length >= n && pilha.length) pilha.pop()!.acaba ||= agora;
      const q = ev.para.passo.quadros[n];
      const vs = (q?.variaveis ?? []).filter((v) => v.nome !== 'isto');
      const montao = ev.para.passo.montao;
      const c: Chamada = {
        pai: pilha[pilha.length - 1] ?? null, filhas: [], funcao: ev.para.andares[n]?.funcao ?? '', corpo: ev.para.passo.valores?.[n], nasce: agora, acaba: 0,
        recebeu: new Map(vs.filter((v) => !ehRef(v.valor) && v.valor.tipo !== 'nulo').map((v) => [v.nome, v.valor.texto ?? ''])),
        vetores: new Map(vs.flatMap((v) => {
          const texto = emCasas(v.valor, montao);
          return texto === null ? [] : [[v.nome, { ref: v.valor.ref!, texto, nomes: montao[String(v.valor.ref)].itens!.map((x) => nomeDoItem(x, montao) ?? '') }]];
        })),
        deQuem: new Map([...(ev.para.passo.quadros[n - 1]?.variaveis ?? []), ...(n === 1 ? ev.para.passo.globais : [])].filter((v) => !ehRef(v.valor) && v.valor.tipo !== 'nulo').map((v) => [v.nome, v.valor.texto ?? ''])),
        guardaEm: quemGuarda(linhaDo(ev.de.passo), ev.para.andares[n]?.funcao ?? ''),
        comObjeto: (q?.variaveis ?? []).some((v) => ehRef(v.valor) && !!montao[String(v.valor.ref)]?.classe),
      };
      c.pai?.filhas.push(c);
      todas.push(c);
      pilha.push(c);
    } else if (ev.marco === 'retorno') {
      agora++;
      const c = pilha[pilha.length - 1];
      const lista = !!c?.vetores.size && /^\[/.test(ev.todo ?? '');
      const v = lista ? (devolvidoEmNomes(ev.todo!, [ev.de.passo, ev.para.passo], [...c.vetores.values()][0]) ?? ev.todo) : ev.valor;
      if (c && v !== undefined) c.valor ??= v === 'verdadeiro' ? 'V' : v === 'falso' ? 'F' : v;
      if (c) c.acaba ||= agora;
      while (pilha.length > Math.max(0, n)) pilha.pop()!.acaba ||= agora;
    }
    estados.set(ev.para, { agora, aberta: pilha.slice() });
  }
  medirPilha(passos, evs);
  const a = montar(todas, doLaco);
  if (!a) return;
  doTrecho.set(passos[0], a);
  for (const [e, { agora, aberta }] of estados) quando.set(e, { agora, aberta: aberta.findLast((c) => a.dela.has(c)) ?? null });
}
/** O nome que recebe a resposta, quando a linha faz uma chamada só: `var com = melhor(…)`. */
function quemGuarda(linha: string, funcao: string): string | undefined {
  const nome = funcao.split('.').pop()!;
  const antes = /^\s*(?:var|const)?\s*([\p{L}_][\p{L}\d_]*)\s*(?::[^=]+)?=(?!=)(.*)$/u.exec(linha);
  return antes && antes[2].split(`${nome}(`).length === 2 ? antes[1] : undefined;
}

/**
 * Irmãs que receberam a mesma coisa não se distinguem. Se uma variável de quem
 * chamou tem um valor diferente em cada uma, e só cresce, é ela que diz qual é
 * qual: a casa que o laço está experimentando.
 */
function deQualVolta(dela: Chamada[], irmas: Chamada[][], mostra: string[], doLaco: Set<string>): string | undefined {
  const igual = (c: Chamada) => mostra.map((n) => c.recebeu.get(n)).join();
  const grupos = irmas.filter((xs) => xs.length > 1);
  if (!grupos.some((xs) => new Set(xs.map(igual)).size < xs.length)) return undefined;
  const cresce = (n: string) => grupos.every((xs) => xs.every((c, i) => /^-?\d+$/.test(c.deQuem.get(n) ?? '') && (!i || Number(c.deQuem.get(n)) > Number(xs[i - 1].deQuem.get(n)))));
  // a primeira de todas pode ter saído de fora do laço
  const filhas = dela.filter((c) => c.pai?.funcao === c.funcao);
  const nomes = [...(filhas[0]?.deQuem.keys() ?? [])].filter((n) => !mostra.includes(n) && filhas.every((c) => (c.deQuem.get(n)?.length ?? 9) < 5) && cresce(n));
  // um contador também só cresce: na dúvida, vale a variável do laço
  const certos = nomes.length > 1 ? nomes.filter((n) => doLaco.has(n)) : nomes;
  return certos.length === 1 ? certos[0] : undefined;
}

/** A função que mais se divide, quando as chamadas dela cabem num desenho. */
function montar(todas: Chamada[], doLaco: Set<string>): ArvoreDeChamadas | null {
  const divide = new Map<string, number>();
  const chamaASi = (c: Chamada, f: Chamada) => f.funcao === c.funcao && f.corpo === c.corpo;
  for (const c of todas) if (c.filhas.filter((f) => chamaASi(c, f)).length > 1) divide.set(c.funcao, (divide.get(c.funcao) ?? 0) + 1);
  const funcao = [...divide].sort((x, y) => y[1] - x[1])[0]?.[0];
  if (!funcao) return null;
  const dela = todas.filter((c) => c.funcao === funcao);
  // dentro de outra que também se divide, este seria só um galho do desenho
  if (funcao === 'anônima' || dela.some((c) => todasAcima(c).some((x) => x.funcao !== funcao && divide.has(x.funcao)))) return null;
  // a regra `r` que chama outra regra, também `r`, não chama a si mesma
  if (dela.some((c) => c.pai?.funcao === funcao && !chamaASi(c.pai, c))) return null;
  // uma função que anda por objetos já tem o desenho deles
  if (dela.some((c) => c.comObjeto || (c.pai && c.pai.funcao !== funcao && todasAcima(c).some((x) => x.funcao === funcao)))) return null;
  const nomes = [...(dela[0]?.recebeu.keys() ?? [])];
  // o texto que o programa passa inteiro de uma chamada para a outra é o mesmo na árvore toda: não diz qual é qual
  const mudam = nomes.filter((n) => dela.some((c) => c.pai?.funcao === funcao && c.pai.recebeu.get(n) !== c.recebeu.get(n)));
  const variam = mudam.length ? mudam : nomes.filter((n) => new Set(dela.map((c) => c.recebeu.get(n))).size > 1);
  const cabe = (ns: string[]) => ns.length > 0 && dela.every((c) => ns.map((n) => c.recebeu.get(n) ?? '').join(', ').length <= 9);
  // dividir e juntar: cada chamada fica com um vetor só dela, e mostra o pedaço que recebeu e depois o que devolveu
  const pedaco = variam.length ? undefined : [...(dela[0]?.vetores.keys() ?? [])].find((n) => dela.every((c) => c.vetores.has(n)) && new Set(dela.map((c) => c.vetores.get(n)!.ref)).size === dela.length);
  const mostra = pedaco ? [pedaco] : [variam, variam.slice(0, 2), variam.slice(0, 1)].find(cabe);
  if (!mostra || (!pedaco && new Set(dela.map((c) => mostra.map((n) => c.recebeu.get(n)).join())).size < 2)) return null;
  const devolveu = (c: Chamada) => (pedaco && /^\[/.test(c.valor ?? '') ? semColchetes(c.valor!) : undefined);
  const raizes = dela.filter((c) => c.pai?.funcao !== funcao);
  // `[5, 10]` do lado de uma chamada é `5 10`: o vazio continua com os colchetes
  if (!pedaco) for (const c of dela) if (/^\[/.test(c.valor ?? '')) c.valor = semColchetes(c.valor!) || '[]';
  const filhasDe = (c: Chamada) => c.filhas.filter((f) => f.funcao === funcao);
  const irmas = [raizes.every((r) => !r.pai) ? raizes : [], ...dela.map(filhasDe)];
  const volta = pedaco ? undefined : deQualVolta(dela, irmas, mostra, doLaco);
  const escreve = volta ? [volta, ...mostra] : mostra;
  const grupos = irmas.slice(1).filter((xs) => xs.length > 1);
  const comNome = grupos.every((xs) => new Set(xs.map((c) => c.guardaEm)).size === xs.length && xs.every((c) => c.guardaEm && c.guardaEm.length > 1));
  const escrito = (c: Chamada, acabou: boolean) => (pedaco ? (acabou ? devolveu(c) : undefined) ?? c.vetores.get(pedaco)!.texto : escreve.flatMap((n) => (n === volta ? (c.deQuem.get(n) ?? []) : [c.recebeu.get(n) ?? ''])).join(', '));
  const letrasDe = (c: Chamada) => Math.max(escrito(c, false).length, escrito(c, true).length);
  const letras = Math.max(...dela.map(letrasDe));
  const largura = (c: Chamada) => Math.max(50, (pedaco ? letrasDe(c) : letras) * 24 * 0.6 + 24);
  const valor = Math.max(0, ...dela.map((c) => (devolveu(c) === undefined ? (c.valor ?? '').length : 0)));
  if (valor > 11 || letras > NO_CARTAO) return null;
  const aoLado = (valor ? valor * 22 * 0.6 + 14 : 0) + 20;
  const lugares: ArvoreDeChamadas['lugares'] = new Map();
  let [w, h, folhas, total, andares, inteira] = [0, 0, 0, 0, 0, valor <= 8];
  const vaos = new Map<Chamada, number>();
  const mede = (c: Chamada, d: number): number => {
    total++;
    andares = Math.max(andares, d + 1);
    const fs = filhasDe(c);
    if (!fs.length) folhas++;
    const toda = Math.max(largura(c) + aoLado, fs.reduce((t, f) => t + mede(f, d + 1), 0));
    vaos.set(c, toda);
    return toda;
  };
  const por = (c: Chamada, d: number, x0: number): number => {
    const fs = filhasDe(c);
    let x = x0 + (vaos.get(c)! - fs.reduce((t, f) => t + vaos.get(f)!, 0)) / 2;
    const xs = fs.map((f) => {
      const meio = por(f, d + 1, x);
      x += vaos.get(f)!;
      return meio;
    });
    const [de, ate] = [x0 + largura(c) / 2, x0 + vaos.get(c)! - aoLado - largura(c) / 2];
    const meio = xs.length ? Math.max(de, Math.min(ate, (xs[0] + xs[xs.length - 1]) / 2)) : de;
    lugares.set(c, { x: meio, y: d * DESCE });
    return meio;
  };
  const cabeInteira = () => total <= MUITAS.total && folhas <= MUITAS.folhas && andares <= MUITAS.andares;
  // as que o programa principal fez ficam lado a lado, quando todas cabem juntas
  for (const r of raizes) mede(r, 0);
  const juntas = raizes.length > 1 && raizes.length < 5 && cabeInteira();
  for (const r of raizes) {
    [folhas, total] = [0, 0];
    const larga = mede(r, 0);
    inteira &&= cabeInteira();
    por(r, 0, juntas ? w : 0);
    w = juntas ? w + larga + 26 : Math.max(w, larga - 20);
  }
  if (juntas) w -= 46;
  h = (andares - 1) * DESCE + ALTO;
  const maisIrmas = Math.min(NO_CAMINHO.irmas, Math.max(...irmas.map((xs) => xs.length)));
  // com lugar, uma coluna a mais para as que saem de quem não é a primeira da fila
  const coluna = new Map<Chamada, number>();
  for (const xs of irmas) xs.forEach((c, j) => coluna.set(c, (coluna.get(c.pai!) ?? 0) + j));
  const lado = maisIrmas;
  const largo = Math.min(maisIrmas + 1, 1 + Math.max(...coluna.values()));
  // o nome do galho cabe do lado de fora da linha dele, dos dois lados
  const nomeDoGalho = comNome && grupos.length ? Math.max(...grupos.flat().map((c) => c.guardaEm!.length)) * 19 * 0.6 + 14 : 0;
  const larga = Math.max(...dela.map(largura));
  const passo = Math.max(larga + aoLado, larga / 2 + nomeDoGalho) + 8;
  const beira = Math.max(0, nomeDoGalho - Math.min(...dela.map(largura)) / 2);
  const linhas = Math.min(NO_CAMINHO.linhas, andares);
  const simples = funcao.split('.').pop()!;
  const titulo = !volta && mostra.length === (pedaco ? dela[0].vetores.size + nomes.length : nomes.length) ? `chamadas de ${simples}(${mostra.join(', ')})` : `chamadas de ${simples}: ${escreve.join(', ')}`;
  return {
    raizes, daRaiz: pedaco ? raizes.map((c) => c.vetores.get(pedaco)!.ref) : [], dela: new Set(dela), inteira, juntas, escrito, dentro: (c) => devolveu(c) !== undefined, largura, lugares, w, h: h + 44,
    galho: (c) => (comNome && grupos.length && (c.pai?.funcao === funcao) ? c.guardaEm : undefined),
    caminho: { passo, linhas, beira, colunas: { caminho: lado, largo }, h: (linhas - 1) * NO_CAMINHO.desce + ALTO + 44 },
    larguraDoCaminho: (colunas) => Math.max(beira + colunas * passo - 28, larguraDe(titulo.length + (andares > linhas ? 22 : inteira ? 0 : 10), 20)),
    titulo,
  };
}
const todasAcima = (c: Chamada): Chamada[] => (c.pai ? [c.pai, ...todasAcima(c.pai)] : []);

/** O cartão de uma chamada, o que ela devolveu e a linha até quem a chamou. */
function porChamada(m: Atores, a: ArvoreDeChamadas, c: Chamada, q: { agora: number; aberta: Chamada | null }, [x, y]: [number, number], pai?: [number, number], pertoDela = false) {
  const k = c.nasce;
  const acesa = c === q.aberta;
  const acabou = c.acaba > 0 && c.acaba <= q.agora;
  m.set(`chamada:${k}`, novo({ x, y, w: a.largura(c), h: ALTO, esp: 18, r: 6, texto: a.escrito(c, acabou), tam: 24, uso: acesa ? 0.85 : 0, usado: acabou && !acesa ? 1 : 0, apagado: 0 }));
  if (acabou && c.valor !== undefined && !a.dentro(c)) m.set(`devolveu:${k}`, novo({ forma: 'texto', x: x + a.largura(c) / 2 + 8, y, anc: 'e', texto: c.valor, tam: 22, peso: 650, verde: 1, camada: 2 }));
  if (!pai) return;
  const [de, ate]: [number, number][] = [[pai[0], pai[1] + ALTO / 2], [x, y - ALTO / 2]];
  const meio: [number, number] = [(de[0] + ate[0]) / 2, (de[1] + ate[1]) / 2];
  m.set(`liga:chamada:${k}`, novo({ forma: 'aresta', pontos: [de, meio, ate], x: de[0], y: de[1], w: 2.4, apagado: acesa ? 0.1 : 0.5, camada: -1 }));
  const nome = a.galho(c);
  // no desenho do caminho as linhas se inclinam muito: o nome fica junto da chamada, do lado de fora da linha
  if (nome && pertoDela) m.set(`galho:chamada:${k}`, novo({ forma: 'texto', x: x + (ate[0] < de[0] - 8 ? -10 : 10), y: ate[1] - 13, anc: ate[0] < de[0] - 8 ? 'd' : 'e', texto: nome, tam: 19, apagado: 0.35, camada: 2 }));
  else if (nome) m.set(`galho:chamada:${k}`, novo({ forma: 'texto', x: meio[0] + (ate[0] < de[0] ? -10 : 10), y: meio[1], anc: ate[0] < de[0] ? 'd' : 'e', texto: nome, tam: 19, apagado: 0.35, camada: 2 }));
}

/** O desenho das chamadas já feitas num estado. Nada antes da primeira. */
/** Num andar em que os nomes dos galhos não cabem um do lado do outro, nenhum aparece: os de cima já dizem qual é qual. */
function semNomesEncostados(m: Atores) {
  const andares = new Map<number, { k: string; de: number; ate: number }[]>();
  for (const [k, a] of m) {
    if (!k.startsWith('galho:chamada:')) continue;
    const w = larguraDe(a.texto.length, a.tam);
    const y = Math.round(a.y);
    andares.set(y, [...(andares.get(y) ?? []), { k, de: a.anc === 'd' ? a.x - w : a.x, ate: a.anc === 'd' ? a.x : a.x + w }]);
  }
  for (const xs of andares.values()) {
    xs.sort((a, b) => a.de - b.de);
    if (xs.some((x, i) => i && x.de < xs[i - 1].ate + 4)) for (const x of xs) m.delete(x.k);
  }
}

export function blocoDasChamadas(a: ArvoreDeChamadas, e: Estado): Bloco | null {
  const q = quando.get(e);
  const raiz = q && a.raizes.findLast((r) => r.nasce <= q.agora);
  if (!raiz) return null;
  return {
    w: a.w,
    h: a.h,
    letra: 0.8,
    por(m, x, y) {
      // cada árvore no meio do lugar da maior
      const dentro = [...a.lugares].filter(([c]) => a.juntas || c === raiz || todasAcima(c).includes(raiz));
      const larga = Math.max(...dentro.map(([c, l]) => l.x + a.largura(c) / 2));
      const [x0, y0] = [x - larga / 2, y - a.h / 2 + 44 + ALTO / 2];
      nota(m, 'chamadas', a.titulo, x, y - a.h / 2 + 10);
      dentro.forEach(([c, l]) => {
        if (c.nasce > q.agora) return;
        const pai = a.raizes.includes(c) ? undefined : c.pai && a.lugares.get(c.pai);
        porChamada(m, a, c, q, [x0 + l.x, y0 + l.y], pai ? [x0 + pai.x, y0 + pai.y] : undefined);
      });
      semNomesEncostados(m);
    },
  };
}

/** Só o caminho aberto: de cada andar, a chamada que espera e as irmãs que já responderam, cada uma com o que devolveu. */
export function blocoDoCaminho(a: ArvoreDeChamadas, e: Estado, lado: number): Bloco | null {
  const q = quando.get(e);
  const raiz = q && a.raizes.findLast((r) => r.nasce <= q.agora);
  if (!raiz) return null;
  const { h, passo, linhas, beira } = a.caminho;
  const w = a.larguraDoCaminho(lado);
  return {
    w,
    h,
    letra: 0.8,
    por(m, x, y) {
      const fim = q.aberta ?? raiz;
      const caminho = [...todasAcima(fim).filter((c) => a.dela.has(c)).reverse(), fim];
      const feitas = (xs: Chamada[]) => xs.filter((c) => a.dela.has(c) && c.nasce <= q.agora);
      const andares = [feitas(a.raizes), ...caminho.map((c) => feitas(c.filhas))].filter((xs) => xs.length);
      const pula = Math.max(0, andares.length - linhas);
      const y0 = y - h / 2 + 44 + ALTO / 2;
      // quem espera é a última da fila dela, e as que ela fez começam embaixo dela e seguem para a direita: nada fica embaixo de uma irmã
      const onde = new Map<Chamada, [number, number]>();
      const coluna = new Map<Chamada, number>();
      for (const xs of andares) {
        const inicio = coluna.get(xs[0].pai!) ?? 0;
        xs.forEach((c, j) => coluna.set(c, inicio + j));
      }
      // quando não cabe, saem as primeiras que já responderam: quem espera continua à vista, encostada na beira
      const fora = Math.max(0, ...andares.slice(pula).map((xs) => coluna.get(xs[xs.length - 1])! + 1 - lado));
      andares.slice(pula).forEach((xs, i) => {
        for (const c of xs) {
          const j = coluna.get(c)! - fora;
          if (j >= 0 || caminho.includes(c)) onde.set(c, [x - w / 2 + beira + a.largura(c) / 2 + Math.max(0, j) * passo, y0 + i * NO_CAMINHO.desce]);
        }
      });
      // o que ficou de fora é dito sempre: quem lê não pode achar que foram só estas
      const faltam = [...a.dela].filter((c) => c.nasce <= q.agora).length - onde.size;
const conta = faltam > pula ? `, e mais ${faltam}${pula ? `, ${pula} em cima` : ''}` : pula ? `, com mais ${pula} em cima` : '';
      const feitasAntes = conta && !pula ? (faltam > 1 ? ' já feitas' : ' já feita') : '';
      nota(m, 'chamadas', a.titulo + conta + (larguraDe((a.titulo + conta + feitasAntes).length, 20) <= w - beira ? feitasAntes : ''), x - w / 2 + beira, y - h / 2 + 10, 'e');
      for (const [c, em] of onde) porChamada(m, a, c, q, em, a.raizes.includes(c) ? undefined : onde.get(c.pai!), true);
    },
  };
}
