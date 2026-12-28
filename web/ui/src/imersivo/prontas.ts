// O que acontece dentro de uma função pronta que chama uma do programa:
// `v.mapear((x) => x * 2)`, `v.filtrar(par)`, `v.ordenar(porAno)`. O núcleo
// só vê a do programa rodando. Aqui cada chamada ganha o item que a função
// pronta pegou, o que ela já juntou e o vetor como ele estava antes.
import { nomeDaChamada } from './nome';
import { ehRef, recebidas, type Caixa, type Conta, type Desenho, type Passo, type Valor } from './rastro';

/** Uma chamada feita por uma função pronta, no passo em que ela começa e nos seguintes. */
export interface Pronta {
  nome: string;
  /** Quantas chamadas havia antes: é a posição do item. */
  vez: number;
  /** Os nomes que a função recebeu, na ordem. */
  recebe: string[];
  /** O vetor de onde os itens saem e as posições dos que entraram agora. */
  fonte?: number;
  casas: number[];
  /** O que já está pronto. */
  resultado?: { id: number; nome: string; quantos: number };
  /** O que passa a estar pronto quando esta chamada acaba. */
  depois?: Valor[];
}

const JUNTA = /^(mapear|transformar|filtrar|filtrarPor|pegarEnquanto)$/;
const COMPARA = /^(ordenar|ordenado|ordenada)$/;
const PRONTAS = new Set(['mapear', 'filtrar', 'filtrarPor', 'reduzir', 'ordenar', 'ordenado', 'algum', 'todos', 'ordenarPor', 'ordenadoPor', 'ordenadoPorDecrescente', 'agrupar', 'agruparPor', 'distintosPor', 'pegarEnquanto', 'pularEnquanto', 'maximoPor', 'máximoPor', 'minimoPor', 'mínimoPor', 'contarQuando', 'mapearEAchatar', 'paraDicionario', 'paraDicionário', 'encontrar', 'encontrarIndice', 'encontrarÍndice', 'encontrarUltimo', 'encontrarÚltimo', 'encontrarUltimoIndice', 'encontrarÚltimoÍndice', 'paraCada']);
/** Dois itens por vez. Com `chave: (c) => c.preco` ela pega um só, e pede a chave dele. */
export const compara = (x: Pick<Pronta, 'nome' | 'recebe'>) => COMPARA.test(x.nome) && x.recebe.length > 1;
/** Um resultado maior que isto não cabe inteiro na cena enquanto enche. */
const MAIOR = 60;
/** Uma lista sem nome maior que isto tomaria a cena. */
const PERCORRIDA = 20;

interface Episodio extends Pronta {
  base: number;
  /** Onde está o `(` dela no código. */
  abre: number;
  de: number;
  ate: number;
  itens: Valor[];
  /** Quantos itens havia no fim de cada chamada. */
  porVez: number[];
  /** O que cada passo já via pronto. */
  prontos: Map<number, number>;
  guardados: Map<number, { caixa: Caixa; desenho?: Desenho }>;
  arg?: Valor;
  /** O que cada chamada recebeu e, em cada passo, em qual delas o programa está. */
  args: Valor[];
  vezEm: Map<number, number>;
}

/** O começo da linha `n` (a partir de 1) no texto inteiro. */
const comeco = (linhas: string[], n: number) => linhas.slice(0, n - 1).reduce((t, l) => t + l.length + 1, 0);

/** A função pronta que recebeu a função em `pos`: anda para trás até o parêntese que ainda está aberto. */
function emVoltaDe(t: string, pos: number): { abre: number; nome: string } | null {
  let fundo = 0;
  for (let i = pos - 1; i >= 0 && pos - i < 4000; i--) {
    const c = t[i];
    if (c === '"') {
      i = t.lastIndexOf('"', i - 1);
      if (i < 0) return null;
    } else if (c === ')' || c === ']' || c === '}') fundo++;
    else if (c === '(' || c === '[' || c === '{') {
      if (fundo) fundo--;
      else if (c === '(') return { abre: i, nome: /([\p{L}_][\p{L}\d_]*)$/u.exec(t.slice(Math.max(0, i - 40), i))?.[1] ?? '' };
      else if (c === '[') return null;
    }
    // o corpo com chaves da própria função fica para trás; outra instrução, não
    else if (c === ';' && !fundo && !/=>[^;]*$/.test(t.slice(Math.max(0, i - 400), i))) return null;
  }
  return null;
}

/** A função pronta em que está escrita a função anônima que roda agora: `mapear`, em `f(v).mapear(x => x + 1)`. */
export function prontaEmVolta(p: Passo, linhas: (arquivo?: string) => string[]): string | null {
  const [dela, q] = p.quadros.slice(-2);
  if (q?.funcao !== 'anônima') return null;
  const t = linhas(p.arquivo);
  const onde = emVoltaDe(t.join('\n'), comeco(t, p.linha) + p.coluna - 1);
  return onde && onde.abre >= comeco(t, dela.linha) && PRONTAS.has(onde.nome) ? onde.nome : null;
}

function caminho(p: Passo, fundo: number, t: string): Valor | undefined {
  const [raiz, ...campos] = t.split('.');
  let v = [...(p.quadros[fundo - 1]?.variaveis ?? []), ...p.globais].find((x) => x.nome === raiz)?.valor;
  for (const c of campos) v = ehRef(v) ? p.montao[String(v.ref)]?.campos?.[c] : undefined;
  return v;
}

/** `3`, `"a"`, `<No #4>` escritos numa conta, de volta num valor. */
export function valorDe(t: string, p: Passo): Valor {
  const id = /^<[^<>]* #(\d+)>$/.exec(t)?.[1];
  if (id && p.montao[id]) return { ref: Number(id) };
  const tipo = /^-?\d+$/.test(t) ? 'inteiro' : /^-?[\d.]+(e-?\d+)?$/.test(t) ? 'real' : t[0] === '"' ? 'texto' : /^(verdadeiro|falso)$/.test(t) ? 'lógico' : t === 'nulo' ? 'nulo' : 'composto';
  return { tipo, texto: t.replace(/<([^<>#]*[^<># ]) #\d+>/g, '$1') };
}
/** O valor inteiro, do jeito que uma conta o escreve: `(1, "a")`. */
const porExtenso = (v: Valor, p: Passo): string => {
  const o = ehRef(v) ? p.montao[String(v.ref)] : undefined;
  if (!o) return v.texto ?? 'nulo';
  const dentro = (o.itens ?? []).map((x) => porExtenso(x, p)).join(', ');
  return o.tipo === 'vetor' ? `[${dentro}]` : o.tipo === 'tupla' ? `(${dentro})` : (o.classe ?? '');
};
const igual = (a: Valor | undefined, b: Valor | undefined) => !!a && !!b && (ehRef(a) || ehRef(b) ? a.ref === b.ref : a.texto === b.texto);

export function dentroDasProntas(passos: Passo[], linhas: (arquivo?: string) => string[]) {
  if (!passos.some((p) => p.quadros.length > 1)) return;
  const abertos: Episodio[] = [];
  const todos: Episodio[] = [];
  /** Os da linha que ainda não terminou: o que eles juntaram continua à vista até o fim dela. */
  let daLinha: Episodio[] = [];
  const devolvido = (cs: Conta[], fundo: number) => cs.find((c) => c.fundo === fundo && c.papel === 'retorna')?.deu;
  const receber = (e: Episodio, k: number) => {
    const deu = devolvido(passos[k].contas, e.base + 1);
    if (deu === undefined || !JUNTA.test(e.nome) || e.itens.length > MAIOR) return;
    if (/^(mapear|transformar)$/.test(e.nome)) e.itens.push(valorDe(deu, passos[k]));
    else if (deu === 'verdadeiro' && e.arg) e.itens.push(e.arg);
    e.porVez[e.vez] = e.itens.length;
  };
  for (let k = 1; k < passos.length; k++) {
    const [a, b] = [passos[k - 1], passos[k]];
    const B = b.quadros.length;
    let e = abertos[abertos.length - 1];
    while (e && B <= e.base) {
      receber(e, k);
      abertos.pop();
      const fim = e.ate = k;
      // a linha que chamou acabou: agora se sabe em que vetor foi parar o que ela juntou
      if (!abertos.length || abertos[abertos.length - 1].base < e.base) {
        for (const x of daLinha) x.ate = fim;
        nomear(daLinha.filter((x) => x.base === e.base), passos, k);
        daLinha = daLinha.filter((x) => x.base !== e.base);
      }
      e = abertos[abertos.length - 1];
    }
    if (B < 2) continue;
    // a chamada nova: um quadro a mais, ou o mesmo quadro depois de a anterior devolver
    // (`f(v).mapear(x => x + 1)`: a primeira começa no passo em que `f` devolve)
    const outra = b.quadros[B - 1].funcao === 'anônima' && a.quadros.length >= B && a.quadros[B - 1].funcao !== 'anônima';
    // (`filtrar(x => serve(x))`: no mesmo passo `serve` devolve, a deste item também, e a do próximo começa)
    const nova = B === a.quadros.length + 1 || outra || (!!e && B === e.base + 1 && a.quadros.length >= B && (devolvido(b.contas, B) !== undefined || recomecou(a, b)));
    if (nova) {
      const f = b.quadros[B - 1].funcao;
      const t = linhas(b.arquivo);
      const texto = t.join('\n');
      let onde: { abre: number; nome: string } | null = null;
      if (f === 'anônima') {
        onde = emVoltaDe(texto, comeco(t, b.linha) + b.coluna - 1);
        // guardada numa variável e chamada depois, ela não está dentro da função pronta
        const dela = b.quadros[B - 2];
        const de = comeco(t, dela.linha);
        if (onde && (onde.abre < de || /;\s*\n/.test(texto.slice(de, onde.abre).replace(/\{[^{}]*\}/g, '')))) onde = null;
      }
      const chamada = nomeDaChamada(b, B - 1);
      if (!onde && /^[\p{L}_][\p{L}\d_]*$/u.test(chamada) && chamada !== 'função') {
        const l = B > a.quadros.length ? a.linha : b.quadros[B - 2].linha;
        const nome = chamada.replace(/^.*\./, '');
        const linha = linhas(a.arquivo)[l - 1] ?? '';
        const m = new RegExp(`([\\p{L}_][\\p{L}\\d_]*)\\((?:[^()]*,\\s*)?${nome}\\s*[,)]`, 'u').exec(linha);
        if (m) onde = { abre: comeco(linhas(a.arquivo), l) + m.index + m[1].length, nome: m[1] };
      }
      const mesma = !!e && !!onde && e.base === B - 1 && e.abre === onde.abre;
      if (mesma) receber(e, k);
      else if (e && e.base === B - 1) {
        receber(e, k);
        abertos.pop();
      }
      if (onde && PRONTAS.has(onde.nome)) {
        if (!mesma) {
          e = novo(onde, B - 1, k, a, b, texto);
          abertos.push(e);
          todos.push(e);
          daLinha.push(e);
        } else e.vez++;
        const params = recebidas(b.quadros[B - 1]);
        e.recebe = params.slice(0, COMPARA.test(e.nome) || e.nome === 'reduzir' ? 2 : 1).map((v) => v.nome);
        const itens = e.fonte === undefined ? undefined : (e.guardados.get(e.fonte)?.caixa ?? b.montao[String(e.fonte)])?.itens;
        e.casas = [];
        if (itens && compara(e)) {
          const i = itens.findIndex((x) => igual(x, params[0]?.valor));
          const j = itens.findIndex((x, n) => n !== i && igual(x, params[1]?.valor));
          e.casas = [i, j].filter((n) => n >= 0);
        } else if (itens) {
          const alvo = params[e.nome === 'reduzir' ? 1 : 0]?.valor;
          const i = igual(itens[e.vez], alvo) ? e.vez : itens.findIndex((x) => igual(x, alvo));
          if (i >= 0) e.casas = [i];
        }
        e.arg = params[0]?.valor;
        if (e.arg) e.args[e.vez] = e.arg;
      } else e = abertos[abertos.length - 1];
    }
    for (const x of daLinha) x.prontos.set(k, x.itens.length);
    for (const x of abertos) x.vezEm.set(k, x.vez);
    if (!e) continue;
    if (B === e.base + 1) {
      b.pronta = { nome: e.nome, vez: e.vez, recebe: e.recebe, fonte: e.fonte, casas: e.casas };
      // uma função escrita ali mesmo enxerga o que está em volta: as caixas de quem chamou não somem
      const q = b.quadros[B - 1];
      if (q.funcao === 'anônima') {
        const fora = b.quadros[B - 2].variaveis.filter((v) => !q.variaveis.some((x) => x.nome === v.nome));
        if (fora.length) b.quadros = [...b.quadros.slice(0, -1), { ...q, proprias: q.variaveis.length, variaveis: [...q.variaveis, ...fora] }];
        const antes = passos[e.de - 1];
        b.desenhos = b.desenhos.map((d) => (d.espera && !antes.desenhos.find((x) => x.id === d.id)?.espera ? { ...d, espera: undefined } : d));
      }
    }
    if (e.fonte !== undefined) b.desenhos = b.desenhos.map((d) => (d.id === e.fonte && d.espera ? { ...d, espera: undefined } : d));
    for (const x of abertos)
      for (const [id, { caixa, desenho }] of x.guardados) {
        b.montao[String(id)] = caixa;
        // com os objetos que ele guarda
        const antes = passos[x.de - 1].montao;
        const fila = [...(caixa.itens ?? [])];
        for (let v = fila.pop(); v; v = fila.pop()) {
          const o = ehRef(v) ? antes[String(v.ref)] : undefined;
          if (!o || b.montao[String(v.ref)]) continue;
          b.montao[String(v.ref)] = o;
          fila.push(...(o.itens ?? []), ...Object.values(o.campos ?? {}));
        }
        if (!desenho) continue;
        const limpo = { ...desenho, marcas: desenho.marcas && { lidas: [], escritas: [], passadas: [], linhas: [] } };
        b.desenhos = b.desenhos.some((d) => d.id === id) ? b.desenhos.map((d) => (d.id === id ? limpo : d)) : [...b.desenhos, limpo];
      }
  }
  // `f(v).mapear(x => x + 1)`: a lista que `f` devolveu não tem nome, e continua à vista enquanto é percorrida
  for (const e of todos) {
    if (e.fonte !== undefined || !JUNTA.test(e.nome) || e.nome === 'pegarEnquanto' || e.args.length < 2 || e.args.length > PERCORRIDA || e.args.includes(undefined as never)) continue;
    const id = 35e8 + e.de;
    const caixa: Caixa = { tipo: 'vetor', itens: e.args };
    for (const [k, vez] of e.vezEm) {
      const p = passos[k];
      if (e.args.some((v) => ehRef(v) && !p.montao[String(v.ref)])) continue;
      p.montao[String(id)] = caixa;
      p.desenhos = [...p.desenhos, { id, forma: 'vetor', grade: [], nomes: [], rotulo: `itens de ${e.nome}`, daVez: vez, marcas: { lidas: [], escritas: [], passadas: vez ? [[0, vez - 1]] : [], linhas: [] }, apontados: [] }];
      p.cobertas = [...(p.cobertas ?? []), id];
    }
  }
  const juntam = todos.filter((e) => JUNTA.test(e.nome) && e.itens.length);
  for (const e of todos) {
    if (!JUNTA.test(e.nome) || !e.itens.length || e.itens.length > MAIOR) continue;
    const nome = juntam.some((x) => x.nome !== e.nome && passos[x.de].linha === passos[e.de].linha) ? `resultado de ${e.nome}` : 'resultado';
    const r = { id: e.resultado?.id ?? 3e9 + e.de, nome, quantos: 0 };
    for (const [k, n] of e.prontos) {
      if (k >= e.ate) continue;
      const p = passos[k];
      p.montao[String(r.id)] = { tipo: 'vetor', itens: e.itens.slice(0, n) };
      p.desenhos = [...p.desenhos.filter((d) => d.id !== r.id), { id: r.id, forma: 'vetor', grade: [], nomes: [r.nome], enche: true, marcas: { lidas: [], escritas: [], passadas: [], linhas: [] }, apontados: [] }];
      p.cobertas = [...(p.cobertas ?? []), r.id];
      if (p.pronta && p.pronta.nome === e.nome) [p.pronta.resultado, p.pronta.depois] = [{ ...r, quantos: n }, e.itens.slice(0, e.porVez[p.pronta.vez] ?? n)];
    }
  }
}

/** O mesmo quadro, no começo de novo: outra chamada da mesma função. */
const recomecou = (a: Passo, b: Passo) => a.quadros.length === b.quadros.length && b.quadros[b.quadros.length - 1].funcao === 'anônima' && a.linha === b.linha && a.coluna === b.coluna;

function novo(onde: { abre: number; nome: string }, base: number, k: number, a: Passo, b: Passo, texto: string): Episodio {
  // `lista.mapear(` e `mapear(lista,`
  const antes = texto.slice(Math.max(0, onde.abre - 120), onde.abre);
  const dono = /((?:[\p{L}_][\p{L}\d_]*\.)*[\p{L}_][\p{L}\d_]*)\.[\p{L}_][\p{L}\d_]*$/u.exec(antes);
  const inteiro = dono && !/[\p{L}\d_)\].]$/u.test(antes.slice(0, dono.index));
  const nome = inteiro ? dono![1] : dono ? undefined : /^\(\s*((?:[\p{L}_][\p{L}\d_]*\.)*[\p{L}_][\p{L}\d_]*)\s*,/u.exec(texto.slice(onde.abre, onde.abre + 120))?.[1];
  const v = nome ? caminho({ ...a, quadros: b.quadros }, base, nome) : undefined;
  const guardados = new Map<number, { caixa: Caixa; desenho?: Desenho }>();
  // enquanto ordena, o vetor sai do lugar dele: na cena ele fica como estava
  for (const [id, c] of Object.entries(b.montao)) {
    const velha = a.montao[id];
    if (c.itens && !c.itens.length && velha?.itens?.length) guardados.set(Number(id), { caixa: velha, desenho: a.desenhos.find((d) => d.id === Number(id)) });
  }
  const caixa = ehRef(v) ? (guardados.get(v.ref)?.caixa ?? b.montao[String(v.ref)]) : undefined;
  return { nome: onde.nome, vez: 0, recebe: [], fonte: caixa?.itens ? v!.ref! : undefined, casas: [], base, abre: onde.abre, de: k, ate: Infinity, itens: [], porVez: [], prontos: new Map(), guardados, args: [], vezEm: new Map() };
}

/** O vetor novo que tem exatamente o que uma delas juntou é o resultado dela: ele enche já no lugar dele. */
function nomear(es: Episodio[], passos: Passo[], k: number) {
  const b = passos[k];
  for (const e of es) {
    if (!JUNTA.test(e.nome) || !e.itens.length) continue;
    const antes = passos[e.de - 1];
    const id = Object.keys(b.montao).find((x) => !antes.montao[x] && b.montao[x].tipo === 'vetor' && b.montao[x].itens!.length === e.itens.length && b.montao[x].itens!.every((v, i) => igual(v, e.itens[i]) || (e.itens[i].tipo === 'composto' && porExtenso(v, b) === e.itens[i].texto)));
    // enquanto enche, nenhuma variável o guarda: o nome dela só aparece depois
    if (id && [...(b.quadros[b.quadros.length - 1]?.variaveis ?? []), ...b.globais].some((v) => v.valor.ref === Number(id))) e.resultado = { id: Number(id), nome: 'resultado', quantos: 0 };
  }
}

/** Num `escolha`, a máquina guarda lugar para os nomes de todos os casos: só os do caso que entrou têm valor. */
export function semSobras(passos: Passo[]) {
  for (let k = 1; k < passos.length; k++) {
    const [a, b] = [passos[k - 1], passos[k]];
    const c = b.contas.find((x) => x.papel === 'escolha' && x.passo === a.passo);
    const i = b.quadros.length - 1;
    if (!c || c.caso === undefined || i < 0 || a.quadros.length - 1 !== i) continue;
    const nomes = new Set(c.caso.match(/[\p{L}_][\p{L}\d_]*/gu) ?? []);
    const novas = b.quadros[i].variaveis.filter((v) => !a.quadros[i].variaveis.some((x) => x.nome === v.nome));
    // dois casos com o mesmo nome (`v` em cada um): vale o lugar que recebeu valor
    const vazia = (v: { nome: string; valor: Valor }) => v.valor.tipo === 'nulo' && novas.some((x) => x !== v && x.nome === v.nome && x.valor.tipo !== 'nulo');
    const sobra = novas.filter((v) => !nomes.has(v.nome) || vazia(v));
    if (!sobra.length) continue;
    const eSobra = (v: { nome: string; valor: Valor }) => sobra.some((x) => x.nome === v.nome && igual(x.valor, v.valor));
    for (let j = k; j < passos.length; j++) {
      const p = passos[j];
      if (!p.quadros[i]?.variaveis.some(eSobra)) break;
      p.quadros = p.quadros.map((q, n) => (n === i ? { ...q, variaveis: q.variaveis.filter((v) => !eSobra(v)) } : q));
    }
  }
}

/** Um construtor, fechado ou passo a passo. */
export const ehConstrutor = (funcao: string | undefined) => funcao === 'construtor' || /^novo /.test(funcao ?? '');
/** Quantos objetos de cada classe se vê montar por dentro. */
const [MONTADOS, CONTADOS] = [3, 6];
/**
 * O construtor que só guarda o que recebeu é um momento só: o objeto aparece
 * pronto. O que decide quanto rodar, faz conta ou muda algo que não é do
 * objeto tem o que mostrar: alguns rodam linha por linha, como uma função
 * chamada `novo Fr`.
 */
export function abrirConstrutores(passos: Passo[], linhas: (arquivo?: string) => string[]) {
  const de = new Map<string | undefined, { classe: string; ini: number; fim: number; quantos: number }[]>();
  const abertos = (arquivo?: string) => {
    let xs = de.get(arquivo);
    if (xs) return xs;
    de.set(arquivo, (xs = []));
    const t = linhas(arquivo).map((l) => l.replace(/"[^"]*"/g, (x) => '"'.repeat(x.length)).replace(/\/\/.*$/, '')).join('\n');
    const linhaDe = (i: number) => t.slice(0, i).split('\n').length;
    for (const m of t.matchAll(/\bconstrutor\s*\(/g)) {
      const classe = [...t.slice(0, m.index).matchAll(/\bclasse\s+(?:(?:abstrata|selada|final)\s+)?([\p{L}_][\p{L}\d_]*)/gu)].at(-1)?.[1];
      const abre = t.indexOf('{', m.index);
      if (!classe || abre < 0) continue;
      let [fundo, i] = [0, abre];
      do fundo += t[i] === '{' ? 1 : t[i] === '}' ? -1 : 0;
      while (fundo && ++i < t.length);
      const corpo = t.slice(abre + 1, i);
      // quem monta outros por dentro (os nós de uma árvore) já aparece pelos objetos que nascem
      if (/\bnovo\s/.test(corpo)) continue;
      const seus = new Set(['isto', ...[...corpo.matchAll(/\b(?:var|const)\s+([\p{L}_][\p{L}\d_]*)/gu)].map((x) => x[1])]);
      const escreve = [...corpo.matchAll(/(?:^|[;{}\n])\s*([\p{L}_][\p{L}\d_]*)[\p{L}\d_.[\]!]*\s*(?:[-+*/%]|\*\*)?=(?![=>])/gu)].some((x) => !seus.has(x[1]));
      const decide = /\b(?:enquanto|repita|fazer)\b/.test(corpo);
      // `isto.total += x`, ou a soma numa variável dele, é uma conta em cada volta
      const conta = /[\p{L}\d_\]]\s*(?:[-+*/%]|\*\*)=(?!=)/u.test(corpo) || /\bisto\.[\p{L}_][\p{L}\d_]*\s*=(?!=)[^;\n]*[\p{L}\d_)\]]\s*[-+*/%]\s*[\p{L}\d_(]/u.test(corpo.replace(/\([^()]*\)/g, '()'));
      if (escreve || decide || conta) xs.push({ classe, ini: linhaDe(m.index), fim: linhaDe(i), quantos: escreve ? CONTADOS : MONTADOS });
    }
    return xs;
  };
  /** De cada classe, os objetos na ordem em que nasceram, e quantos passos cada um levou. */
  const vistos = new Map<string, Map<number, number>>();
  const deQuem = (p: Passo, q: Passo['quadros'][number]) => {
    const x = abertos(p.arquivo).find((y) => q.linha >= y.ini && q.linha <= y.fim);
    const id = q.variaveis.find((v) => v.nome === 'isto')?.valor.ref;
    return x && id !== undefined && id !== null && p.montao[String(id)]?.classe === x.classe ? { x, id } : null;
  };
  for (const p of passos)
    for (const q of p.quadros) {
      const y = q.funcao === 'construtor' ? deQuem(p, q) : null;
      if (!y) continue;
      const ids = vistos.get(y.x.classe) ?? vistos.set(y.x.classe, new Map()).get(y.x.classe)!;
      ids.set(y.id, (ids.get(y.id) ?? 0) + 1);
    }
  /** Os que se vê montar: os primeiros, e o que mais deu trabalho no lugar do último deles. */
  const escolhidos = new Map([...vistos].map(([classe, ids]) => {
    const quantos = [...de.values()].flat().find((x) => x.classe === classe)!.quantos;
    const maior = [...ids].reduce((m, y) => (y[1] > m[1] ? y : m));
    return [classe, new Set(ids.size <= quantos ? ids.keys() : [...[...ids.keys()].slice(0, quantos - 1), maior[0]])] as const;
  }));
  if (!escolhidos.size) return;
  for (const p of passos) {
    if (!p.quadros.some((q) => q.funcao === 'construtor')) continue;
    let fechado = false;
    p.quadros = p.quadros.map((q) => {
      if (q.funcao !== 'construtor') return q;
      const y = fechado ? null : deQuem(p, q);
      fechado ||= !y || !escolhidos.get(y.x.classe)?.has(y.id);
      return fechado ? q : { ...q, funcao: `novo ${y!.x.classe}` };
    });
  }
}

/** Enquanto um construtor roda, a cena é a de quem o chamou: o objeto só aparece pronto, e o que ficou pronto antes dele não some. */
export function semConstrutores(passos: Passo[]) {
  /** Os objetos prontos que a linha ainda não guardou em lugar nenhum, e a altura da pilha dela. */
  let prontos: { id: string; caixa: Caixa }[] = [];
  let base = 0;
  for (let k = 0; k < passos.length; k++) {
    const p = passos[k];
    let n = p.quadros.length;
    while (n > 1 && p.quadros[n - 1].funcao === 'construtor') n--;
    if (k) {
      const a = passos[k - 1];
      const u = a.quadros.length;
      const deste = u > 1 && ehConstrutor(a.quadros[u - 1].funcao) ? a.quadros[u - 1].variaveis.find((v) => v.nome === 'isto')?.valor.ref : undefined;
      const agora = p.quadros[p.quadros.length - 1]?.variaveis.find((v) => v.nome === 'isto')?.valor.ref;
      if (deste !== undefined && deste !== null && agora !== deste && p.quadros.length <= u) {
        if (!prontos.length) {
          base = u;
          while (base > 1 && ehConstrutor(a.quadros[base - 1].funcao)) base--;
        }
        const id = String(deste);
        const onde = [p, ...passos.slice(k + 1, k + 40), passos[passos.length - 1], a].find((x) => x.montao[id]) ?? a;
        // o que se viu montar continua na memória, para a última linha dele aparecer
        if (!p.montao[id] && onde.montao[id] && a.quadros[u - 1].funcao !== 'construtor') p.montao = { ...p.montao, [id]: onde.montao[id] };
        // o que vai morar no desenho de uma lista ou de uma árvore já nasce lá
        if (onde.montao[id] && !(onde.cobertas ?? []).includes(deste)) prontos.push({ id, caixa: onde.montao[id] });
      }
    }
    if (n === p.quadros.length) {
      // a linha acabou: quem não foi guardado não existe mais
      if (p.quadros.length <= base) prontos = [];
      if (!prontos.some((x) => !p.montao[x.id])) continue;
    }
    const fora = new Set(p.quadros.slice(n).flatMap((q) => q.variaveis.filter((v) => v.nome === 'isto').map((v) => String(v.valor.ref))));
    const montao = Object.fromEntries([...Object.entries(p.montao).filter(([id]) => !fora.has(id)), ...prontos.filter((x) => !fora.has(x.id)).map((x) => [x.id, p.montao[x.id]?.campos ? p.montao[x.id] : x.caixa])]);
    p.cena = { ...p, quadros: p.quadros.slice(0, n), montao };
  }
}

/**
 * O vetor que uma função parada guarda não some quando quem está rodando não
 * chega nele por um nome: ela continua dele na próxima vez.
 */
export function vetoresDasPausadas(passos: Passo[]) {
  const vistos = new Map<number, Desenho>();
  for (const p of passos) {
    for (const d of p.desenhos) if (d.forma === 'vetor' && d.grade) vistos.set(d.id, d);
    if (!vistos.size) continue;
    const daqui = new Set([...p.desenhos.map((d) => d.id), ...p.desenhos.flatMap((d) => d.cobre ?? [])]);
    const faltam = Object.values(p.montao).flatMap((o) => (o.campos && o.classe?.endsWith('()') ? Object.entries(o.campos).flatMap(([n, v]) => (ehRef(v) && vistos.has(v.ref) && !daqui.has(v.ref) ? [[v.ref, `${n} de ${o.classe}`] as [number, string]] : [])) : []));
    if (!faltam.length) continue;
    p.desenhos = [...p.desenhos, ...[...new Map(faltam)].map(([id, rotulo]) => ({ ...vistos.get(id)!, nomes: [], deFora: undefined, rotulo, apontados: [], marcas: { lidas: [], escritas: [], passadas: [], linhas: [] } }))];
    p.cobertas = [...new Set([...(p.cobertas ?? []), ...faltam.map(([id]) => id)])];
  }
}

/**
 * Uma função que produz aos poucos volta a rodar no começo do laço em que
 * parou: enquanto ele não pega o próximo valor, as variáveis de dentro dele
 * ainda são as do cartão que ela tinha enquanto esperava.
 */
export function voltamDaPausa(passos: Passo[]) {
  for (let k = 1; k < passos.length; k++) {
    const [a, b] = [passos[k - 1], passos[k]];
    const q = b.quadros[b.quadros.length - 1];
    if (b.quadros.length !== a.quadros.length + 1 || !q) continue;
    const parada = Object.values(a.montao).find((o) => o.campos && o.classe?.endsWith('()') && `${q.funcao}()`.endsWith(o.classe) && q.variaveis.every((v) => !o.campos![v.nome] || igual(o.campos![v.nome], v.valor)));
    const voltam = Object.entries(parada?.campos ?? {}).filter(([n, v]) => !(ehRef(v) && !b.montao[String(v.ref)]) && !q.variaveis.some((x) => x.nome === n)).map(([nome, valor]) => ({ nome, valor }));
    if (!voltam.length) continue;
    b.quadros = [...b.quadros.slice(0, -1), { ...q, variaveis: [...q.variaveis, ...voltam] }];
    b.saindo = [...(b.saindo ?? []), ...voltam.map((v) => v.nome)];
  }
}
