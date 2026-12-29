// De onde a cena tira os passos: a gravação que o núcleo já fez, pedida aos
// poucos. Um programa comprido vira trechos, um atrás do outro, sem nenhum
// passo de fora.
import { anotarDevolvidas } from './tabelaDevolvida';
import { anotarVertices, gradesEmOrdem, marcasDeCadaBusca, nomeNaLegenda, notasDeQuemUsa } from './anotar';
import { comIterador, indicesNosBaldes, semNomesNosNos } from './nomes';
import { arco, atras, noCaminho, pesoDe } from './desvio';
import { emRodas } from './roda';
import { porCaminhos } from './caminho';
import { anotarNomes, semClasseNosNos } from './nome';
import { comRegua, porCima } from './regua';
import { porPosicoes } from './posicoes';
import { prepararCasas } from './casas';
import { abrirConstrutores, dentroDasProntas, semSobras, semConstrutores, voltamDaPausa, vetoresDasPausadas } from './prontas';
import { deOutroEixo, ehRef, linhasDe, pedaco, type Apontado, type Conta, type Desenho, type OperandoLido, type Passo, type Peca, type Rastro, type Valor, variaveisDe } from './rastro';

export interface Trecho extends Rastro {
  /** O primeiro passo do trecho e o primeiro do seguinte, na execução inteira. */
  de: number;
  ate: number;
}
export interface Fonte {
  /** Quantos passos a execução inteira deu. */
  total: number;
  /** Como a execução acaba: com um erro, sem parar sozinha (a gravação é que parou) ou no fim do programa. */
  acaba?: 'pede' | 'erro' | 'sem parar' | 'cortada' | 'fim';
  pedir(de: number): Promise<Trecho>;
  /** Busca antes da hora o que o trecho que começa em `de` vai pedir: quando a cena chega nele, só falta montar. */
  adiantar?(de: number): Promise<void>;
  /** Quando o programa espera um `leia`: a mesma execução com mais uma resposta. */
  responder?(linha: string): Promise<Fonte | null>;
}
/** O que a gravação respondeu. */
export interface Gravado {
  total: number;
  saida: string;
  erro?: { linha: number; mensagem: string; codigo?: string } | null;
  truncado?: boolean;
}

const POR_PEDIDO = 256;
/** Passos do aluno num trecho: uns bons minutos de cena. */
const POR_TRECHO = 1200;
/** Valores de vetor que um trecho guarda na memória da página. */
const VALORES = 4_000_000;

/** Um vetor grande e a pilha de chamadas vêm inteiros só no primeiro passo do pedido; nos outros, vem o que mudou. */
function completar(passos: any[]): number {
  let valores = 0;
  passos.forEach((p, i) => {
    if (p.mesmos) p.quadros = [...passos[i - 1].quadros.slice(0, p.mesmos), ...p.quadros];
    for (const id in p.montao) {
      const { muda, tamanho } = p.montao[id];
      if (muda) {
        const velho = passos[i - 1].montao[id];
        if (!muda.length && velho.itens.length === tamanho) {
          p.montao[id] = velho;
          continue;
        }
        const itens = velho.itens.slice(0, tamanho);
        for (const [k, v] of muda) itens[k] = v;
        p.montao[id] = { tipo: 'vetor', itens };
      }
      valores += p.montao[id].itens?.length ?? 1;
    }
  });
  return valores;
}

/** `7.207276840888251` vira `7.2073`: a cena mostra até quatro casas, e o número inteiro fica na saída do programa. */
function arredondar(t: string): string {
  const n = Number(t);
  // o expoente é o que diz o tamanho do número: quem se arredonda é a parte da frente
  if (Math.abs(n) >= 1e15) return n.toExponential(4).replace(/\.?0+e/, 'e').replace('e+', 'e');
  const r = Math.abs(n) >= 0.001 || n === 0 ? n.toFixed(4) : n.toPrecision(2);
  return /e/.test(r) ? r : r.replace(/0+$/, '').replace(/\.$/, '.0');
}
const LONGO = /-?\d+\.\d{5,}(?:e-?\d+)?/g;
/** `"[\"corda\"]"`: a barra é só do jeito de escrever o texto no programa, e não faz parte dele. */
const semBarras = (t: string) => (t.includes('\\"') ? t.replaceAll('\\"', '"') : t);
const curtos = (t: string) => (/["`]/.test(t) ? semBarras(t) : t.replace(LONGO, arredondar));

/**
 * `0.6 + 0.6 - 1.2` dá `-2.2e-16` no computador: perto do que entrou na conta,
 * é zero, e quem confere no papel acha zero.
 */
const ehResto = (a: string, b: string, r: string) => /e-|\d\.0{8}/.test(r) && Math.abs(Number(r)) < 1e-12 * Math.max(Math.abs(Number(a)), Math.abs(Number(b)));

function arredondarReais(p: Passo, feitas: Set<object>, restos: Set<string>, anterior?: Passo) {
  const lido = (o: OperandoLido | undefined) => {
    if (!o) return;
    if (o.conta) {
      const { esq, op, dir } = o.conta;
      if (/^[+-]$/.test(op) && ehResto(esq.valor, dir.valor, o.valor)) restos.add(o.valor);
      [esq, dir].forEach(lido);
    }
    [...(o.args ?? []), ...(o.dentro ?? [])].forEach(lido);
    const curto = restos.has(o.valor) ? '0.0' : curtos(o.valor);
    if (curto !== o.valor) [o.exato, o.valor] = [o.valor, curto];
  };
  for (const c of p.contas ?? []) {
    for (const q of c.perguntas ?? []) [q.esq, q.dir, q.vale, ...(q.args ?? [])].forEach(lido);
    [...(c.calculos ?? []), c.olhado].forEach(lido);
    // a conta de uma linha `soma -= x` não vem aberta: os dois lados estão nas partes
    for (const x of c.partes) [x.valor, x.com] = [restos.has(x.valor) ? '0.0' : curtos(x.valor), x.com && curtos(x.com)];
    if (c.deu) c.deu = restos.has(c.deu) ? '0.0' : curtos(c.deu);
  }
  // `divida -= parte` não vem na conta: o valor de antes está no passo anterior
  if (anterior) {
    const comparar = (x: Valor | undefined, y: Valor | undefined) => x?.tipo === 'real' && y?.tipo === 'real' && y.exato === undefined && ehResto(x.exato ?? x.texto!, '0', y.texto!) && restos.add(y.texto!);
    const [q, r] = [p, anterior].map((z) => z.quadros[z.quadros.length - 1]?.variaveis ?? []);
    for (const [agora, antes] of [[q, r], [p.globais, anterior.globais]]) for (const v of agora) if (v.valor.tipo === 'real') comparar(antes.find((x) => x.nome === v.nome)?.valor, v.valor);
    for (const [id, c] of Object.entries(p.montao)) {
      const velha = anterior.montao[id];
      if (velha && velha !== c && c.itens?.length === velha.itens?.length) c.itens?.forEach((v, i) => comparar(velha.itens![i], v));
    }
  }
  const um = (v: Valor | undefined) => {
    if (v?.tipo === 'texto') v.texto = semBarras(v.texto!);
    if (v?.tipo === 'real' && v.exato === undefined && v.texto!.length > 6) {
      const curto = restos.has(v.texto!) ? '0.0' : v.texto!.replace(LONGO, arredondar);
      if (curto !== v.texto) [v.exato, v.texto] = [v.texto, curto];
    }
  };
  for (const v of [...p.globais, ...p.quadros.flatMap((q) => q.variaveis)]) um(v.valor);
  for (const c of Object.values(p.montao)) {
    // um vetor que não mudou é o mesmo do passo de antes
    if (feitas.has(c)) continue;
    feitas.add(c);
    c.itens?.forEach(um);
    c.entradas?.forEach((par) => par.forEach(um));
    if (c.campos) Object.values(c.campos).forEach(um);
  }
  for (const d of p.desenhos) for (const x of [d, d.rede]) for (const q of x?.cena?.pecas ?? []) if (q.texto) q.texto = curtos(q.texto);
}

/**
 * O objeto que comanda um `para cada` não tem nome, e entre uma volta e outra
 * nada do programa o alcança. Ele estava lá o tempo todo: o que some depois de
 * uma chamada dele e volta igual, na chamada seguinte, continua na cena.
 */
function iteradoresEmEspera(passos: Passo[]) {
  const [saiu, deles] = [new Map<number, number>(), new Set<number>()];
  passos.forEach((p, i) => {
    const antes = passos[i - 1];
    for (const id of deles) if (antes?.montao[String(id)] && !p.montao[String(id)]) saiu.set(id, i);
    const meu = p.quadros[p.quadros.length - 1]?.variaveis.find((v) => v.nome === 'isto')?.valor.ref;
    if (meu === undefined) return;
    deles.add(meu);
    const de = saiu.get(meu);
    if (de === undefined) return;
    saiu.delete(meu);
    const [era, agora] = [passos[de - 1].montao[String(meu)], p.montao[String(meu)]];
    if (era?.classe !== agora?.classe || JSON.stringify(era?.campos) !== JSON.stringify(agora?.campos)) return;
    for (const x of passos.slice(de, i)) x.montao = { ...x.montao, [String(meu)]: era };
  });
}

/** O último de uma corrente de classes diferentes pode não ter o campo que liga: ele não ganha a casa da seta nem o nulo. */
function semSetaDeQuemNaoLiga(passos: Passo[]) {
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!/^lista/.test(d.forma) || !d.cena?.pecas.some((q) => q.chave === 'nulo-depois')) continue;
      const nos = new Set(d.cena.pecas.flatMap((q) => (/^o\d+$/.test(q.chave ?? '') ? [q.chave!.slice(1)] : [])));
      const naoLigam = [...nos].filter((id) => {
        const cs = Object.values(p.montao[id]?.campos ?? { falta: { tipo: 'nulo' } as Valor });
        return !cs.some((v) => (ehRef(v) ? nos.has(String(v.ref)) : v.tipo === 'nulo'));
      });
      if (!naoLigam.length) continue;
      const fora = new Set(naoLigam.map((id) => `o${id}.p`));
      d.cena.pecas = d.cena.pecas.filter((q) => !fora.has(q.chave ?? '') && !/^nulo-depois/.test(q.chave ?? ''));
    }
}

/**
 * Um vetor que guarda as fichas de uma tabela de dispersão, com poucas ainda, parece outra tabela dessas: cada
 * ficha tem a corrente dela. Quando ele aparece depois como vetor, foi isso que ele sempre foi, e a forma é uma só.
 */
function vetorSempre(passos: Passo[]) {
  const formas = new Map<number, Set<string>>();
  for (const p of passos) for (const d of p.desenhos) if (d.forma === 'tabela_hash' || d.forma === 'vetor') (formas.get(d.id) ?? formas.set(d.id, new Set()).get(d.id)!).add(d.forma);
  // baldes que são listas continuam baldes, mesmo quando todos estão vazios ou iguais
  const soFichas = (p: Passo, id: number) => p.montao[String(id)]?.itens?.every((v) => ehRef(v) && !!p.montao[String(v.ref)]?.campos) ?? false;
  const vetores = new Set([...formas].flatMap(([id, s]) => (s.size > 1 && passos.every((p) => !p.montao[String(id)] || soFichas(p, id)) ? [id] : [])));
  if (!vetores.size) return;
  for (const p of passos) p.desenhos = p.desenhos.map((d) => (d.forma === 'tabela_hash' && vetores.has(d.id) && soFichas(p, d.id) ? { id: d.id, forma: 'vetor', nomes: d.nomes, espera: d.espera } as Desenho : d));
}
/** Uma função sem nome aparece pelo que faz: `x => x + n (n = 3)`. */
function mostrarFuncoes(p: Passo & { funcoes?: Record<string, { codigo?: string; guarda: [string, Valor][] }> }, antes?: Passo) {
  for (const [id, f] of Object.entries(p.funcoes ?? {})) {
    const c = p.montao[id];
    if (!c) continue;
    // no fim do programa, os nomes do que ela lembra já não estão na memória
    const velha = antes?.montao[id]?.curto;
    if (!f.guarda.length && velha?.endsWith(')')) {
      c.curto = velha;
      continue;
    }
    const simples = f.guarda.filter(([, v]) => v.texto !== undefined);
    const guarda = simples.length ? ` (${simples.slice(0, 3).map(([n, v]) => `${n} = ${curtos(v.texto!)}`).join(', ')})` : '';
    c.curto = f.codigo || guarda ? `${f.codigo ?? 'função'}${guarda}` : undefined;
  }
  // o que a função lembra também é variável dela enquanto ela roda
  p.valores?.forEach((id, i) => {
    const q = p.quadros[i];
    const lembra = (p.funcoes?.[String(id)]?.guarda ?? []).filter(([n]) => !q?.variaveis.some((v) => v.nome === n) && !p.globais.some((g) => g.nome === n));
    if (q && lembra.length) p.quadros = p.quadros.map((x, n) => (n === i ? { ...q, lembra: lembra.length, variaveis: [...q.variaveis, ...lembra.map(([nome, v]) => ({ nome, valor: { ...v } }))] } : x));
  });
}

/**
 * Quem é quem nos nomes embaixo das casas. Em `para cada x em v`, `x` está na
 * casa do item da vez, e não na posição que ele vale. E o índice de quem
 * chamou só vai para o texto que a função recebeu quando é ele que está na
 * chamada: `pal(pedaco)` não lê o `resto` de quem chamou, mesmo com as mesmas letras.
 */
function donosDosIndices(p: Passo, linhas: (arquivo?: string) => string[]) {
  const abertas = [p.globais, ...p.quadros.map((q) => q.variaveis)];
  for (const d of p.desenhos)
    for (const x of d.apontados ?? []) {
      const vs = x.campo ? [] : abertas.flatMap((q) => q.filter((y) => y.nome === x.nome && y.valor.tipo === 'inteiro'));
      if (vs.length && !vs.some((v) => Number(v.valor.texto) === x.valor)) x.item = true;
    }
  if (p.quadros.length < 2 || !p.letras?.some((x) => x.apontados?.some((a) => a.longe))) return;
  const nomes = new Set((linhas(p.arquivo)[p.quadros[p.quadros.length - 2].linha - 1] ?? '').replace(/"[^"]*"/g, '').match(/[\p{L}_][\p{L}\d_]*/gu) ?? []);
  p.letras = p.letras.map((x) => ({ ...x, apontados: x.apontados.filter((a) => !a.longe || Object.entries(p.usos ?? {}).some(([base, usam]) => nomes.has(base) && usam.includes(a.nome))) }));
}

/**
 * O que o programa lê de fora de um objeto, `fichas.quantos`, continua escrito
 * do lado do nome dele quando ele é uma lista ou uma árvore, que não tem
 * cartão: sem isso o número só existiria enquanto um método dele roda.
 */
function camposDeFora(passos: Passo[], codigos: string[]) {
  const lidos = new Set(codigos.flatMap((t) => [...t.replace(/"[^"\n]*"/g, '""').matchAll(/(?<![\p{L}\d_.])(?!isto\b)[\p{L}_][\p{L}\d_]*[!?]?(?:\[[^\]\n]*\][!?]?)?\.([\p{L}_][\p{L}\d_]*)(?![\p{L}\d_]|\s*\()/gu)].map((x) => x[1])));
  if (!lidos.size) return;
  // o campo que aponta para um nó é uma seta do desenho, também quando ele é nulo
  const setas = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => Object.entries((d.cena && p.montao[String(d.id)]?.campos) || {}).flatMap(([n, v]) => (ehRef(v) || v.tipo === 'nulo' ? [n] : [])))));
  for (const p of passos)
    for (const d of p.desenhos) {
      const o = d.cena && d.cobre?.includes(d.id) ? p.montao[String(d.id)] : undefined;
      if (!o?.campos || d.cena!.pecas.some((q) => q.chave === `o${d.id}`)) continue;
      const cs = Object.entries(o.campos).filter(([n, v]) => lidos.has(n) && !setas.has(n) && !ehRef(v) && !d.apontam?.some(([x]) => x.replace(/^isto\./, '') === n));
      if (cs.length) d.notas = cs.slice(0, 3).map(([n]) => n);
    }
}

/** O campo que só a máquina entende (`estado: <gerador>`) não diz nada na ficha do objeto. */
function semPorDentro(p: Passo) {
  for (const o of Object.values(p.montao))
    for (const [n, v] of Object.entries(o.campos ?? {})) if (!ehRef(v) && v.tipo !== 'texto' && /^<[^<>]+>$/.test(v.texto ?? '')) delete o.campos![n];
}

/** Os nós que uma estrutura da biblioteca guarda por dentro já aparecem no desenho dela. */
function cobrirInternos(p: Passo, doAluno: Set<string>) {
  const internos = new Set<number>();
  const fila = (p.cobertas || []).slice();
  for (const id of fila)
    for (const v of Object.values(p.montao[String(id)]?.campos || {})) {
      const o = v.ref === undefined || v.ref === null ? undefined : p.montao[String(v.ref)];
      if (!o?.campos || doAluno.has(o.classe || '') || internos.has(v.ref!) || p.cobertas!.includes(v.ref!)) continue;
      internos.add(v.ref!);
      fila.push(v.ref!);
    }
  if (internos.size) [p.cobertas, p.internos] = [[...p.cobertas!, ...internos], internos];
}

/** Um grafo sem os nomes das variáveis: quem mostra onde cada uma está é a cena. */
function semNomes(d: Desenho): Desenho {
  const ficam = d.cena!.pecas.filter((q) => !q.chave?.startsWith('nome:'));
  if (ficam.length === d.cena!.pecas.length || !ficam.length) return d;
  const cantos = ficam.flatMap((q) => (q.tipo === 'circulo' ? [[q.cx! + q.r!, q.cy! + q.r!]] : q.tipo === 'linha' ? (q.pontos ?? []) : q.tipo === 'texto' ? [[q.x!, q.y! + 6]] : [[q.x! + (q.largura ?? 0), q.y! + (q.altura ?? 0)]]));
  return { ...d, inteiro: d, cena: { largura: Math.max(...cantos.map(([x]) => x)) + 16, altura: Math.max(...cantos.map(([, y]) => y)) + 12, pecas: ficam } };
}

/**
 * Um grafo que ganha e perde ligações não muda de lugar: em todo passo do
 * trecho, cada vértice fica onde está no passo com mais ligações.
 */
function fixarGrafos(passos: Passo[]) {
  const eVertice = (q: Peca) => !!q.chave && (q.tipo === 'circulo' || (q.tipo === 'caixa' && q.papel !== 'etiqueta'));
  // quem tem os números embaixo dos vértices já guarda o lugar deles
  const linhas = (d: Desenho) => d.cena!.pecas.filter((q) => q.tipo === 'linha').length * 100 + Math.min(99, d.cena!.pecas.filter((q) => q.tipo === 'texto' && /\.r\d+$/.test(q.chave ?? '')).length);
  const vertices = (d: Desenho) => d.cena!.pecas.filter(eVertice);
  const deles = new Map<number, { modelo: Desenho; nota: number; todos: Set<string> }>();
  const vistos = new Map<unknown, Desenho>();
  // entre dois passos com tantas ligações, vale a forma em que o trecho fica mais tempo
  const formaDe = new Map<unknown, string>();
  const tempo = new Map<string, number>();
  const forma = (d: Desenho) => {
    let f = formaDe.get(d.cena);
    if (f === undefined) formaDe.set(d.cena, (f = `${d.id}/${d.cena!.pecas.flatMap((q) => (q.tipo === 'linha' ? [q.chave] : [])).sort().join()}`));
    return f;
  };
  for (const p of passos) for (const d of p.desenhos) if (d.forma === 'grafo' && d.cena) tempo.set(forma(d), (tempo.get(forma(d)) ?? 0) + 1);
  for (const p of passos)
    for (const d of p.desenhos) {
      if (d.forma !== 'grafo' || !d.cena) continue;
      const vs = vertices(d);
      const nota = vs.length * 1e6 + linhas(d) + tempo.get(forma(d))! / (passos.length + 1);
      const g = deles.get(d.id);
      if (!g) deles.set(d.id, { modelo: d, nota, todos: new Set(vs.map((q) => q.chave!)) });
      else {
        for (const q of vs) g.todos.add(q.chave!);
        if (nota > g.nota) [g.modelo, g.nota] = [d, nota];
      }
    }
  const moldes = new Map<number, { onde: Map<string, Peca>; tracos: Map<string, Peca>; cena: NonNullable<Desenho['cena']>; arcos: Map<string, [number, number][]> }>();
  for (const [id, { modelo, todos }] of deles) {
    const onde = new Map(vertices(modelo).map((q) => [q.chave!, q]));
    // um grafo que troca de vértices, ou que mostra um trecho por vez, segue o núcleo
    if ([...todos].some((k) => !onde.has(k)) || modelo.cena!.pecas.some((q) => q.chave === 'sobra')) continue;
    moldes.set(id, { onde, tracos: new Map(modelo.cena!.pecas.filter((q) => q.chave && !eVertice(q)).map((q) => [q.chave!, q])), cena: modelo.cena!, arcos: new Map() });
  }
  // dois grafos dos mesmos vértices ficam iguais: o de menos ligações usa o lugar do outro
  const notas = (id: number) => deles.get(id)!.modelo.cena!.pecas.filter((q) => q.tipo === 'texto' && /\.r\d+$/.test(q.chave ?? '')).length;
  const pares = (m: { tracos: Map<string, Peca> }) => new Set([...m.tracos].flatMap(([k, q]) => (q.tipo === 'linha' ? [k.split('>').sort().join('>')] : [])));
  const porTamanho = [...moldes.keys()].sort((a, b) => deles.get(b)!.nota - deles.get(a)!.nota);
  porTamanho.forEach((id, i) => {
    const m = moldes.get(id)!;
    const daqui = pares(m);
    const igual = porTamanho.slice(0, i).find((outro) => {
      const o = moldes.get(outro)!;
      if (o.onde.size !== m.onde.size || notas(outro) < notas(id)) return false;
      if ([...m.onde].some(([k, q]) => o.onde.get(k)?.texto !== q.texto || o.onde.get(k)?.tipo !== q.tipo)) return false;
      const la = pares(o);
      return [...daqui].every((k) => la.has(k));
    });
    if (igual !== undefined) moldes.set(id, moldes.get(igual)!);
  });
  const centro = (q: Peca): [number, number] => (q.tipo === 'circulo' ? [q.cx!, q.cy!] : [q.x! + q.largura! / 2, q.y! + q.altura! / 2]);
  /** Do centro de um vértice até a beira dele, para o lado do outro. */
  const beira = (q: Peca, dx: number, dy: number) => (q.tipo === 'circulo' ? q.r! : Math.min(q.largura! / 2 / Math.max(1e-6, Math.abs(dx)), q.altura! / 2 / Math.max(1e-6, Math.abs(dy))));
  const mudar = (d: Desenho): Desenho => {
    const m = moldes.get(d.id)!;
    if (d.cena === m.cena) return d;
    const daqui = d.cena!.pecas;
    const chaves = daqui.filter(eVertice).map((q) => q.chave!);
    const pontas = new Map(daqui.filter((q) => q.tipo === 'linha' && q.chave).map((q) => [q.chave!, chaves.flatMap((a) => (q.chave!.startsWith(`${a}>`) && m.onde.has(q.chave!.slice(a.length + 1)) ? [[a, q.chave!.slice(a.length + 1)]] : []))[0]]));
    const novas = new Map<string, [number, number][]>();
    const pecas = daqui.map((q): Peca => {
      const v = q.chave ? m.onde.get(q.chave) : undefined;
      if (v && eVertice(q)) return { ...q, tipo: v.tipo, papel: v.papel, x: v.x, y: v.y, largura: v.largura, altura: v.altura, cx: v.cx, cy: v.cy, r: v.r };
      const par = q.tipo === 'linha' && q.chave ? pontas.get(q.chave) : undefined;
      if (par) {
        const [a, b] = par;
        const outra = pontas.has(`${b}>${a}`);
        const noMolde = m.tracos.get(q.chave!);
        const aContrario = m.tracos.get(`${b}>${a}`);
        // as duas do mesmo par ficam lado a lado, como no molde quando ele tem as duas
        const juntas = !!noMolde && !!aContrario;
        let pontos = a === b || outra === juntas ? (noMolde?.pontos ?? (aContrario?.pontos ? [...aContrario.pontos].reverse() : undefined)) : undefined;
        if (!pontos) {
          const [va, vb] = [m.onde.get(a)!, m.onde.get(b)!];
          const [[ax, ay], [bx, by]] = [centro(va), centro(vb)];
          const dist = Math.hypot(bx - ax, by - ay) || 1;
          const [ux, uy] = [(bx - ax) / dist, (by - ay) / dist];
          const [i, f, lado] = [beira(va, ux, uy), beira(vb, ux, uy), outra ? 6 : 0];
          pontos = [[ax + ux * i - uy * lado, ay + uy * i + ux * lado], [bx - ux * f - uy * lado, by - uy * f + ux * lado]];
          // por cima de outro vértice, ela passa por fora, sempre pelo mesmo lado
          const doMolde = [...m.onde.values(), ...m.tracos.values()];
          if (atras(pontos, noCaminho([...m.onde.values()], a, b), -2) >= 8) {
            const jaFeito = m.arcos.get(q.chave!);
            pontos = jaFeito ?? arco(pesoDe(va), pesoDe(vb), noCaminho(doMolde, a, b), [...m.arcos.values()]);
            m.arcos.set(q.chave!, pontos);
          }
        }
        novas.set(q.chave!, pontos);
        return { ...q, pontos };
      }
      // o que está escrito embaixo de um vértice anda com ele
      const dono = q.tipo === 'texto' ? daqui.find((v) => eVertice(v) && q.chave?.startsWith(`${v.chave}.r`)) : undefined;
      if (dono) {
        const [[x0, y0], [x1, y1]] = [centro(dono), centro(m.onde.get(dono.chave!)!)];
        return { ...q, x: q.x! + x1 - x0, y: q.y! + y1 - y0 };
      }
      return q;
    });
    // o peso fica no meio da ligação dele
    const finais = pecas.map((q): Peca => {
      if (q.papel !== 'etiqueta' || !q.chave) return q;
      const linha = q.chave.replace(/\.w$/, '');
      const pontos = novas.get(linha);
      if (!pontos) return q;
      const [a, b] = pontas.get(linha)!;
      const molde = m.tracos.get(q.chave);
      if (molde && pontos === m.tracos.get(linha)?.pontos) return { ...q, x: molde.x! + (molde.largura! - q.largura!) / 2, y: molde.y };
      const k = Math.floor((pontos.length - 1) / 2);
      const [[x0, y0], [x1, y1]] = [pontos[k], pontos[k + 1]];
      const [meioX, meioY] = pontos.length % 2 ? pontos[(pontos.length - 1) / 2] : [(x0 + x1) / 2, (y0 + y1) / 2];
      const dist = Math.hypot(x1 - x0, y1 - y0) || 1;
      const lado = pontas.has(`${b}>${a}`) && a !== b ? 7 : 0;
      return { ...q, x: meioX - ((y1 - y0) / dist) * lado - q.largura! / 2, y: meioY + ((x1 - x0) / dist) * lado - q.altura! / 2 };
    });
    return { ...d, cena: { largura: m.cena.largura, altura: m.cena.altura, pecas: finais } };
  };
  /** De cada lista de ligações, os vértices que já apareceram: quem perde a última ligação continua no lugar dele, solto. */
  const jaVistos = new Map<number, Map<string, string>>();
  const comSoltos = new Map<Desenho, Map<string, Desenho>>();
  const comQuemFicouSo = (p: Passo, d: Desenho): Desenho => {
    if (!p.montao[String(d.id % 1e9)]?.itens?.length) return d;
    const [vs, ja] = [vertices(d), jaVistos.get(d.id) ?? jaVistos.set(d.id, new Map()).get(d.id)!];
    // o que está escrito nele pode ter mudado: `0` passou a ser `Centro`
    const [aqui, textos] = [new Set(vs.map((q) => q.chave!)), new Set(vs.map((q) => q.texto))];
    const faltam = [...ja].filter(([k, t]) => !aqui.has(k) && !textos.has(t)).map(([k]) => k);
    for (const q of vs) ja.set(q.chave!, q.texto ?? '');
    if (!faltam.length || vs.length + faltam.length > moldes.get(d.id)!.onde.size) return d;
    const feitas = comSoltos.get(d) ?? comSoltos.set(d, new Map()).get(d)!;
    const chave = faltam.join();
    let r = feitas.get(chave);
    if (!r) {
      const soltos = faltam.map((k): Peca => ({ ...moldes.get(d.id)!.onde.get(k)!, texto: ja.get(k), uso: undefined }));
      // com os números nos vértices, a ordem deles é a dos números
      const chaves = [...(d.pintura!.chaves ?? []), ...faltam];
      feitas.set(chave, (r = { ...d, pintura: { ...d.pintura!, chaves }, cena: { ...d.cena!, pecas: [...d.cena!.pecas, ...soltos] } }));
    }
    return r;
  };
  for (const p of passos)
    p.desenhos = p.desenhos.map((d) => {
      if (d.forma !== 'grafo' || !moldes.has(d.id)) return d;
      let r = vistos.get(d);
      if (!r) vistos.set(d, (r = mudar(d)));
      return d.pintura?.daLista ? comQuemFicouSo(p, r) : r;
    });
  // os arcos que passam por fora pedem lugar em todo passo, para os vértices não se mexerem quando um aparece
  const maiores = new Map([...moldes].flatMap(([id, m]) => {
    const ps = [...m.arcos.values()].flat();
    if (!ps.length) return [];
    const [xs, ys] = [0, 1].map((i) => ps.map((p) => p[i]));
    const vs = [...m.onde.values()].map(pesoDe);
    const arcos: [number, number] = [Math.max(0, Math.min(...vs.map((v) => v.y - v.h / 2)) - Math.min(...ys)), Math.max(0, Math.max(...ys) - Math.max(...vs.map((v) => v.y + v.h / 2)))];
    return [[id, { arcos, dx: Math.max(0, 5 - Math.min(...xs)), dy: Math.max(0, 5 - Math.min(...ys)), w: Math.max(...xs) + 6, h: Math.max(...ys) + 6 }] as const];
  }));
  const feitos = new Map<unknown, Desenho>();
  if (maiores.size)
    for (const p of passos)
      p.desenhos = p.desenhos.map((d) => {
        const x = d.forma === 'grafo' ? maiores.get(d.id) : undefined;
        if (!x) return d;
        let r = feitos.get(d);
        if (!r) {
          const { cena: c } = d;
          const pecas = c!.pecas.map((q): Peca => ({ ...q, ...(q.x === undefined ? {} : { x: q.x + x.dx, y: q.y! + x.dy }), ...(q.cx === undefined ? {} : { cx: q.cx + x.dx, cy: q.cy! + x.dy }), pontos: q.pontos?.map(([a, b]): [number, number] => [a + x.dx, b + x.dy]) }));
          feitos.set(d, (r = { ...d, cena: { ...c!, arcos: x.arcos, largura: Math.max(c!.largura, x.w) + x.dx, altura: Math.max(c!.altura, x.h) + x.dy, pecas } }));
        }
        return r;
      });
}

/** `grafo de m`, `árvore de heap` e, quando os vetores é que fazem os nós, `lista em prox`. */
const nomeDaRede = (d: Desenho) => {
  const { forma, titulo } = d.rede!;
  if (forma === 'árvore' && titulo === 'árvore no vetor') return `árvore de ${d.deFora ?? d.nomes[0] ?? ''}`;
  return forma === 'grafo' ? `grafo de ${/ e /.test(titulo ?? '') ? titulo : (d.deFora ?? d.nomes[0] ?? '')}` : `${forma === 'árvore' ? 'árvore' : 'lista'} em ${titulo ?? ''}`;
};

/**
 * O vetor que é um campo do objeto se chama `altos.v`, também dentro do
 * método, onde o código escreve `isto.v`: com dois objetos da mesma classe, o
 * nome de dentro serviria aos dois. Quem dá o nome é quem guarda a estrutura
 * naquele passo: dois campos podem trocar de vetor no meio do programa.
 */
function nomesDeFora(passos: Passo[]) {
  // `c` no laço de fora é a cartela, e dentro do método, a coluna: ali o nome de fora diria outra coisa
  const proprios = new Map<string, Set<string>>();
  for (const p of passos) {
    const q = p.quadros[p.quadros.length - 1];
    if (p.quadros.length < 2) continue;
    const s = proprios.get(q.funcao) ?? proprios.set(q.funcao, new Set()).get(q.funcao)!;
    for (const v of q.variaveis) s.add(v.nome);
  }
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!d.nomes.some((n) => n.startsWith('isto.'))) continue;
      const vs = [...p.globais, ...p.quadros.slice(0, -1).flatMap((q) => q.variaveis)].filter((v) => v.nome !== 'isto' && ehRef(v.valor) && !proprios.get(p.quadros[p.quadros.length - 1]?.funcao)?.has(v.nome));
      const deQuem = (campo: string) => vs.find((v) => p.montao[String(v.valor.ref)]?.campos?.[campo]?.ref === d.id)?.nome;
      const nomes = d.nomes.map((n) => {
        const campo = /^isto\.([^.]+)$/.exec(n)?.[1];
        const dono = campo && deQuem(campo);
        return dono ? `${dono}.${campo}` : n;
      });
      if (nomes.join() !== d.nomes.join()) d.deFora = [...new Set(nomes)].join(' e ');
    }
}

/**
 * O vetor que espera, com o nome que ele tem para quem chamou a função de agora. `a` de uma chamada
 * mais de fora é outro nome para o mesmo vetor, e aqui ele se confundiria com o `a` de quem chamou.
 */
function nomesDeQuemChamou(passos: Passo[]) {
  for (const p of passos) {
    if (p.quadros.length < 4) continue;
    for (const d of p.desenhos) {
      if (!d.espera || d.nomes.length < 2) continue;
      const tem = (vs: Passo['globais']) => d.nomes.filter((n) => vs.some((v) => v.nome === n && v.valor.ref === d.id));
      const deFora = new Set([...p.quadros.slice(1, -2).flatMap((q) => tem(q.variaveis))]);
      const valem = new Set([...tem(p.globais), ...tem(p.quadros[0].variaveis), ...tem(p.quadros[p.quadros.length - 2].variaveis)]);
      // o nome que na função de agora é o de outro vetor só fica quando não há outro
      const deOutro = new Set(p.quadros[p.quadros.length - 1].variaveis.flatMap((v) => (v.valor.ref === d.id ? [] : [v.nome])));
      const perto = d.nomes.filter((n) => valem.has(n) || !deFora.has(n));
      const nomes = [perto, d.nomes].map((ns) => ns.filter((n) => !deOutro.has(n))).find((ns) => ns.length) ?? perto;
      if (nomes.length && nomes.length < d.nomes.length) d.deLonge = d.nomes.filter((n) => !nomes.includes(n));
    }
  }
}

/** Os objetos de um vetor que já é uma árvore estão nos nós dela, com o nome e o campo que decide a ordem: o cartão de cada um seria a mesma coisa de novo. */
function soNaArvore(passos: Passo[]) {
  const dela = new Set<number>();
  for (const p of passos)
    for (const d of p.desenhos) {
      if (d.id < 1e9 || d.forma !== 'árvore' || !d.nomes.some((n) => n.includes('.'))) continue;
      for (const v of p.montao[String(d.id - 1e9)]?.itens ?? []) {
        const cs = ehRef(v) ? Object.values(p.montao[String(v.ref)]?.campos ?? {}) : [];
        if (cs.length && cs.length <= 3 && !cs.some(ehRef)) dela.add(v.ref!);
      }
    }
  if (!dela.size) return;
  for (const p of passos) {
    const aqui = [...dela].filter((id) => p.montao[String(id)] && !p.cobertas?.includes(id));
    if (aqui.length) [p.cobertas, p.internos] = [[...(p.cobertas ?? []), ...aqui], new Set([...(p.internos ?? []), ...aqui])];
  }
}

/**
 * Um dicionário que ora se lê como grafo, ora não (enquanto o programa tira e
 * põe chaves) trocaria de desenho a toda hora: ele fica dicionário do começo ao fim.
 */
function umaLeituraSo(passos: Passo[]) {
  const vistos = new Map<number, { forma: string; vezes: number }>();
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!p.montao[String(d.id)]?.entradas) continue;
      const v = vistos.get(d.id) ?? vistos.set(d.id, { forma: d.forma, vezes: 0 }).get(d.id)!;
      if (v.forma !== d.forma) [v.forma, v.vezes] = [d.forma, v.vezes + 1];
    }
  const variam = new Set([...vistos].filter(([, v]) => v.vezes > 1).map(([id]) => id));
  if (!variam.size) return;
  for (const p of passos) {
    const viram = p.desenhos.filter((d) => variam.has(d.id) && d.forma === 'grafo');
    if (!viram.length) continue;
    const semMarcas = () => ({ grade: [], marcas: { lidas: [], escritas: [], passadas: [], linhas: [] }, apontados: [] });
    const deDentro = new Set(viram.flatMap((d) => p.montao[String(d.id)].entradas!.flatMap(([, v]) => (ehRef(v) ? [v.ref] : []))));
    p.cobertas = p.cobertas?.filter((id) => !deDentro.has(id));
    p.desenhos = p.desenhos.map((d) => (viram.includes(d) ? ({ ...semMarcas(), id: d.id, forma: 'dicionário', nomes: d.nomes, espera: d.espera, deFora: d.deFora } as unknown as Desenho) : d));
    // o valor que uma variável de agora segura também aparece, como nos outros passos
    for (const v of p.quadros[p.quadros.length - 1]?.variaveis ?? p.globais) {
      const c = ehRef(v.valor) && deDentro.has(v.valor.ref) ? p.montao[String(v.valor.ref)] : undefined;
      if (c && !p.desenhos.some((d) => d.id === v.valor.ref)) p.desenhos.push({ ...semMarcas(), id: v.valor.ref, forma: c.tipo, nomes: [v.nome] } as unknown as Desenho);
    }
  }
}

/**
 * O dono de uma lista para quem os nós também apontam (`j.time = grande`) tem
 * dados dele e troca de lista: ele é um cartão, e não um pedaço do desenho dela.
 */
function donosEmCartao(passos: Passo[], doAluno: Set<string>) {
  const donos = new Set<string>();
  const classeDe = (p: Passo, v: Valor) => (ehRef(v) ? (p.montao[String(v.ref)]?.classe ?? '') : '');
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!d.cobre || !/^lista/.test(d.forma)) continue;
      const nos = new Set(d.cena?.pecas.flatMap((q) => (/^o\d+$/.test(q.chave ?? '') ? [Number(q.chave!.slice(1))] : [])));
      for (const id of d.cobre) {
        const o = p.montao[String(id)];
        if (nos.has(id) || id === d.id || !doAluno.has(o?.classe ?? '') || donos.has(o!.classe!)) continue;
        const leva = Object.values(o!.campos ?? {}).some((v) => ehRef(v) && nos.has(v.ref));
        const eDeles = [...nos].some((n) => Object.values(p.montao[String(n)]?.campos ?? {}).some((v) => ehRef(v) && v.ref === id));
        // sem uma variável com ele na mão, o programa não fala dele
        if (leva && eDeles && variaveisDe(p).some((v) => ehRef(v.valor) && v.valor.ref === id)) donos.add(o!.classe!);
      }
    }
  if (!donos.size) return;
  for (const p of passos) {
    const saem = new Set(Object.keys(p.montao).map(Number).filter((id) => donos.has(classeDe(p, { ref: id } as Valor))));
    if (!saem.size) continue;
    p.donos = saem;
    p.cobertas = p.cobertas?.filter((id) => !saem.has(id));
    p.desenhos = p.desenhos.map((d) => (d.cobre?.some((id) => saem.has(id)) ? { ...d, cobre: d.cobre.filter((id) => !saem.has(id)) } : d));
  }
}

/** Os objetos ligados sem forma conhecida a cena desenha ela mesma, com os campos; as listas, árvores e grafos vêm do núcleo. */
function escolherFormas(passos: Passo[], doAluno: Set<string>) {
  const outras = new Set(passos.flatMap((p) => p.desenhos.filter((d) => d.cobre && (!doAluno.has(d.titulo ?? '') || d.forma !== 'nós ligados')).map((d) => d.titulo)));
  // listas que se juntam (cada nó com um valor e uma seta só): o núcleo põe cada uma na sua linha, e o que é das duas aparece uma vez
  const setas = (d: Desenho) => (d.cena?.pecas ?? []).flatMap((q) => {
    const m = q.tipo === 'linha' ? /^(o\d+)>(o\d+)$/.exec(q.chave ?? '') : null;
    return m ? [[m[1], m[2]]] : [];
  });
  const repete = (xs: string[]) => new Set(xs).size < xs.length;
  const umValor = (p: Passo, d: Desenho) => d.cobre!.every((id) => Object.values(p.montao[String(id)]?.campos ?? {}).filter((v) => !ehRef(v) && v.tipo !== 'nulo').length <= 1);
  const [juntam, outros] = [new Set<string | undefined>(), new Set<string | undefined>()];
  for (const p of passos)
    for (const d of p.desenhos) {
      if (!d.cobre || outras.has(d.titulo) || outros.has(d.titulo)) continue;
      const xs = setas(d);
      if (repete(xs.map(([de]) => de)) || !umValor(p, d)) outros.add(d.titulo);
      else if (repete(xs.map(([, para]) => para))) juntam.add(d.titulo);
    }
  for (const t of juntam) if (!outros.has(t)) outras.add(t);
  for (const p of passos) {
    const saem = p.desenhos.filter((d) => d.cobre && !outras.has(d.titulo));
    if (saem.length) {
      const livres = new Set(saem.flatMap((d) => d.cobre!));
      p.desenhos = p.desenhos.filter((d) => !saem.includes(d));
      p.cobertas = p.cobertas!.filter((id) => !livres.has(id));
    }
    p.desenhos = p.desenhos.flatMap((d) => {
      const daClasse = (q: Peca) => /^o\d+$/.test(q.chave ?? '') && doAluno.has(p.montao[q.chave!.slice(1)]?.classe ?? '');
      if (/^(lista|lista_dupla|árvore|grafo|nós ligados)$/.test(d.forma) && (d.titulo === 'grafo' || doAluno.has(d.titulo ?? '') || d.cena?.pecas.some(daClasse))) d.doPrograma = true;
      if (d.topo !== undefined) d.trecho ??= [0, d.topo];
      // o que já saiu do heap fica apagado no vetor, como na árvore dele
      if (d.forma === 'vetor' && d.rede?.fim !== undefined && d.rede.fim < (p.montao[String(d.id)]?.itens?.length ?? 0)) {
        const { fim } = d.rede;
        d.trecho ??= [0, fim - 1];
        // `n` diz onde o heap acaba: a casa que ele aponta já é a primeira de fora
        d.apontados = d.apontados?.map((a) => (a.valor === fim ? { ...a, acaba: true } : a));
      }
      if (d.pontas?.length) {
        const tem = new Set(d.apontados?.map((a) => a.nome));
        d.apontados = [...(d.apontados ?? []), ...d.pontas.filter(([n]) => !tem.has(n)).map(([nome, valor]) => ({ nome, eixo: 0, valor }))];
      }
      // a matriz de adjacência e a lista de arestas aparecem com o grafo delas; o vetor de um heap, com a árvore
      if (d.rede?.cena) {
        // o núcleo ainda escreve na árvore o índice de um bloco que já fechou
        const existe = (n: string) => [p.globais, ...p.quadros.map((q) => q.variaveis)].some((vs) => vs.some((v) => v.nome === n || (v.nome === 'isto' && ehRef(v.valor) && !!p.montao[String(v.valor.ref)]?.campos?.[n.replace(/^isto\./, '')])));
        // `cabeca[1]`: a casa de um vetor (ou de um campo) que guarda o começo de uma lista
        const deCasa = (n: string) => {
          const dono = /^(.+?)\[.+\]$/.exec(n)?.[1];
          return !!dono && (existe(dono) || Object.values(p.montao).some((o) => !!o.campos?.[dono]));
        };
        const saiu = new Set((d.rede.apontam ?? []).flatMap(([n]) => (existe(n) || deCasa(n) ? [] : [n])));
        const ao = { ...(saiu.size ? semNomesNosNos(d.rede, saiu, () => undefined) : d.rede), id: d.id + 1e9, nomes: d.nomes, deFora: d.deFora, espera: d.espera, rotulo: nomeDaRede(d) };
        return [d, d.rede.forma === 'grafo' ? semNomes(ao) : ao];
      }
      return [d.cena && d.forma === 'grafo' ? semNomes(d) : d];
    });
  }
}

/**
 * `baldes` na função que os enche é `t` para quem a chamou: a mesma lista de listas, desenhada como baldes
 * num lugar e como tabela no outro. Onde um índice anda por ela só a tabela o mostra, e ela vale do começo ao fim.
 */
function umaFormaSo(passos: Passo[]) {
  const formas = new Map<number, Set<string>>();
  for (const p of passos) for (const d of p.desenhos) if (/^(tabela_hash|matriz)$/.test(d.forma)) (formas.get(d.id) ?? formas.set(d.id, new Set()).get(d.id)!).add(d.forma);
  const duas = new Set([...formas].filter(([, s]) => s.size > 1).map(([id]) => id));
  if (!duas.size) return;
  passos.forEach((p, i) => {
    p.desenhos = p.desenhos.map((d) => {
      const listas = duas.has(d.id) && d.forma === 'tabela_hash' ? p.montao[String(d.id)]?.itens : undefined;
      if (!listas?.every((v) => ehRef(v) && p.montao[String(v.ref)]?.itens)) return d;
      const escritas = listas.flatMap((v, l) => {
        const [era, agora] = [passos[i - 1]?.montao[String(v.ref)]?.itens, p.montao[String(v.ref)]!.itens!];
        return !era || era === agora ? [] : agora.flatMap((x, c) => (era[c]?.texto === x.texto && era[c]?.ref === x.ref ? [] : [[l, c, c]]));
      });
      return { id: d.id, forma: 'matriz', nomes: d.nomes, deFora: d.deFora, espera: d.espera, grade: listas.map((v) => v.ref!), apontados: [], marcas: { lidas: [], escritas, passadas: [], linhas: [] } } as Desenho;
    });
  });
}

/** Mais listas do que isso, uma de cada dono, deixariam todas miúdas. */
const DONOS_A_VISTA = 3;
/**
 * Uma lista de linhas para cada palavra de um índice: com muitas palavras, só a
 * da palavra em uso fica na cena, até o programa passar para outra.
 */
function umDonoSo(passos: Passo[]) {
  const muitos = new Set(passos.flatMap((p) => p.desenhos.filter((d) => (d.donos ?? 0) > DONOS_A_VISTA).map((d) => d.id)));
  if (!muitos.size) return;
  const ultimo = new Map<number, Desenho>();
  for (const p of passos)
    p.desenhos = p.desenhos.map((d) => {
      if (!muitos.has(d.id) || !d.cena) return d;
      // sem ninguém em uso fica a de antes, sem os nomes de variáveis que já acabaram
      const antes = ultimo.get(d.id);
      const de = d.doDono ?? (antes && semNomesNosNos(antes, new Set((antes.apontam ?? []).flatMap(([n]) => (variaveisDe(p).some((v) => v.nome === n) || /^o\d+$/.test(n) ? [n] : []))), () => undefined));
      if (d.doDono) ultimo.set(d.id, d.doDono);
      return de?.cena ? { ...d, cena: de.cena, apontam: de.apontam, ordem: de.ordem } : d;
    });
}

/** Um conjunto de bits tem sempre as mesmas casas: as do maior número que ele guarda e as que o programa olha. */
function casasDosBits(passos: Passo[]) {
  let maior = 4;
  const de = (p: Passo) => (p.letras ?? []).filter((x) => x.bits !== undefined);
  for (const p of passos) for (const x of de(p)) maior = Math.max(maior, x.total, ...x.apontados.map((a) => a.valor + 1));
  for (const p of passos) for (const x of de(p)) x.total = Math.min(maior, 32);
}

/** Quem saiu do heap continua fora dele quando a função que sabe onde ele acaba termina. */
function foraDoHeap(passos: Passo[]) {
  const fora = new Map<number, Set<string>>();
  for (const p of passos)
    p.desenhos = p.desenhos.map((d) => {
      if (d.id < 1e9 || d.forma !== 'árvore' || !d.cena) return d;
      if (d.fim !== undefined) fora.set(d.id, new Set(d.cena.pecas.filter((q) => q.papel === 'livre').map((q) => q.chave!)));
      const dele = fora.get(d.id);
      if (d.fim !== undefined || !dele?.size) return d;
      return { ...d, cena: { ...d.cena, pecas: d.cena.pecas.map((q) => (dele.has(q.chave!) ? { ...q, papel: 'livre' } : q)) } };
    });
}

/** `t.adicionar(0)` num laço, antes da árvore: enquanto o vetor cresce só com zeros, ela seria uma raiz sozinha que não quer dizer nada. */
function semArvoreDeZeros(passos: Passo[]) {
  const tamanho = new Map<number, number>();
  const daArvore = (d: Desenho) => d.id >= 1e9 && d.forma === 'árvore';
  const itens = (p: Passo, d: Desenho) => p.montao[String(d.id - 1e9)]?.itens ?? [];
  for (const p of passos) for (const d of p.desenhos) if (daArvore(d)) tamanho.set(d.id, Math.max(tamanho.get(d.id) ?? 0, itens(p, d).length));
  if (!tamanho.size) return;
  const vazio = (v: Valor) => !ehRef(v) && /^(0|0\.0|nulo|-1|"")$/.test(v.texto ?? 'nulo');
  for (const p of passos) if (p.desenhos.some(daArvore)) p.desenhos = p.desenhos.filter((d) => !daArvore(d) || itens(p, d).length === tamanho.get(d.id) || !itens(p, d).every(vazio));
}

/** A fila que dá a volta continua com as mesmas casas vazias enquanto uma função mexe nela, menos as que ela acabou de escrever. */
function vagasDosAneis(passos: Passo[]) {
  const antes = new Map<number, number[]>();
  for (const p of passos)
    p.desenhos = p.desenhos.map((d) => {
      if (d.vagas) antes.set(d.id, d.vagas);
      const vs = d.vagas ?? antes.get(d.id);
      if (!vs || d.vagas) return d;
      const ficam = vs.filter((k) => !d.marcas?.escritas.some(([de, ate]) => k >= de && k <= ate));
      antes.set(d.id, ficam);
      return { ...d, vagas: ficam };
    });
}

/**
 * Onde as letras de um texto ficam na borda da tabela que o programa enche com
 * elas: `m[i][j]` escrito junto de `a[i - 1]` põe a primeira letra na linha 1,
 * e junto de `a[i]`, na linha 0.
 */
function bordasDe(codigos: string[]): Record<string, number> {
  const m: Record<string, number> = Object.create(null);
  const conta = (t: string): [string, number] | null => {
    const x = /^\s*([\p{L}_][\p{L}\d_]*)\s*(?:([+-])\s*(\d+))?\s*$/u.exec(t);
    return x ? [x[1], x[3] ? (x[2] === '-' ? -1 : 1) * Number(x[3]) : 0] : null;
  };
  for (const t of codigos) {
    const lidas = [...t.matchAll(/([\p{L}_][\p{L}\d_]*)\[([^[\]]+)\](?!\s*\[)/gu)].flatMap((x) => {
      const c = t[x.index! - 1] === ']' ? null : conta(x[2]);
      return c ? [{ texto: x[1], nome: c[0], k: c[1], onde: x.index! }] : [];
    });
    for (const w of t.matchAll(/([\p{L}_][\p{L}\d_]*)\[([^[\]]+)\]\[([^[\]]+)\]\s*=(?!=)/gu))
      [w[2], w[3]].forEach((i, eixo) => {
        const c = conta(i);
        // as letras lidas mais perto da escrita, com o mesmo índice
        for (const l of c ? lidas.filter((x) => x.nome === c[0] && x.texto !== w[1]).sort((a, b) => Math.abs(a.onde - w.index!) - Math.abs(b.onde - w.index!)) : []) m[`${w[1]}/${l.texto}/${eixo}`] ??= c![1] - l.k;
      });
  }
  return m;
}

/** Com que variáveis o código mexe em cada nome: `g.vizinhos(x)`, `m[x][y]`, `para v em g.vizinhos(x)`. */
function usosDe(codigos: string[]): Record<string, string[]> {
  const m: Record<string, string[]> = Object.create(null);
  const por = (nome: string, t: string) => {
    for (const [x] of t.matchAll(/[\p{L}_][\p{L}\d_]*/gu)) if (!(m[nome] ||= []).includes(x)) m[nome].push(x);
  };
  for (const t of codigos) {
    for (const [, nome, campo, a, b, c] of t.matchAll(/([\p{L}_][\p{L}\d_]*)(\.[\p{L}_][\p{L}\d_]*)?(?:\(([^()]*)\)|\[([^[\]]*)\](?:\[([^[\]]*)\])?)/gu)) {
      por(nome, [a, b, c].join(' '));
      if (campo) por(campo.slice(1), [a, b, c].join(' '));
    }
    // só o segundo índice, que é o que anda pelas colunas: em `grupos[p[k]]`, o `k` é a letra de `p`
    for (const [, nome, x] of t.matchAll(/([\p{L}_][\p{L}\d_]*)\[(?:[^[\]]|\[[^[\]]*\])*\]\[([^[\]]*)\]/gu)) por(`${nome}[][]`, x);
    // e só o primeiro, que é o da linha
    for (const [, nome, x] of t.matchAll(/([\p{L}_][\p{L}\d_]*)\[((?:[^[\]]|\[[^[\]]*\])*)\](?=\[)/gu)) por(`${nome}[]`, x);
    // `v[k]` dentro dos parênteses de uma chamada: `escreva(v[k], w[k])`
    for (const [, nome, x] of t.matchAll(/([\p{L}_][\p{L}\d_]*)\[([^[\]]+)\]/gu)) por(nome, x);
    for (const [, x, nome] of t.matchAll(/\bpara\s+(?:cada\s+)?(\([^)]*\)|[\p{L}_][\p{L}\d_]*)\s+em\s+(?:isto\.)?([\p{L}_][\p{L}\d_]*)/gu)) por(nome, x);
  }
  return m;
}

/** Onde a saída pula de linha porque alguém respondeu um `leia`: a pergunta e o que vem depois não ficam grudados. */
function comRespostas(saida: string, onde: number[]): string {
  let s = '';
  let de = 0;
  for (const k of onde) {
    if (k >= saida.length) break;
    if (k <= de || saida[k - 1] === '\n') continue;
    s += `${saida.slice(de, k)}\n`;
    de = k;
  }
  return de ? s + saida.slice(de) : saida;
}

/** Os trechos de uma gravação. `pedir` é o `viagemCenas` do núcleo. */
export function fonteDe(pedir: (de: number, quantos: number) => Promise<any> | any, g: Gravado, codigo: string, arquivos?: Record<string, string>, responder?: (linha: string) => Promise<Fonte | null>): Fonte {
  const doAluno = new Set([codigo, ...Object.values(arquivos || {})].flatMap((t) => [...t.matchAll(/\bclasse\s+(?:abstrata\s+)?([\p{L}_][\p{L}\d_]*)/gu)].map((x) => x[1])));
  const usos = usosDe([codigo, ...Object.values(arquivos || {})]);
  // `isto.falta = falta` só guarda o que o construtor recebeu
  const camposUsados = new Set([codigo, ...Object.values(arquivos || {})].flatMap((t) => [...t.replace(/"[^"\n]*"/g, (x) => [...x.matchAll(/\$\{([^}]*)\}/g)].map((y) => y[1]).join(' ')).replace(/\bisto\.([\p{L}_][\p{L}\d_]*)\s*=\s*\1\b/gu, '').matchAll(/\.([\p{L}_][\p{L}\d_]*)(?![\p{L}\d_]|\s*\()/gu)].map((x) => x[1])));
  const casam = bordasDe([codigo, ...Object.values(arquivos || {})]);
  // `(ax, ay)` e `(x, y)`: o mesmo nome com x e com y
  const planos = [...new Set([codigo, ...Object.values(arquivos || {})].flatMap((t) => [...t.matchAll(/\(\s*([\p{L}\d_]*?)x([\d_]*)\s*,\s*([\p{L}\d_]*?)y([\d_]*)\s*\)\s*(?:=|em)\s*(?:isto\.)?([\p{L}_][\p{L}\d_]*)/giu)].filter(([, a, b, c, d]) => a === c && b === d).map((x) => x[5])))];
  const linhas = linhasDe({ codigo, arquivos });
  // `chave % tamanho`, `chave & mascara` ou uma função que se diz de espalhamento
  const espalha = [codigo, ...Object.values(arquivos || {})].some((t) => /%|\bresto\b|&|hash|espalh|dispers|balde|bucket/i.test(t.replace(/"[^"\n]*"/g, '""').replace(/\/\/.*$/gm, '')));
  // os pedidos que o trecho seguinte vai fazer; só os de um trecho, para não guardar o programa inteiro
  let adiantados = new Map<number, Promise<any>>();
  const buscar = (de: number) => {
    const ja = adiantados.get(de);
    // quem usa a resposta mexe nela: cada uma serve uma vez só
    adiantados.delete(de);
    return ja ?? pedir(de, POR_PEDIDO);
  };
  const respondidos: number[] = [];
  const daLinha = new Map<string, { nomes: string[]; soTamanho: string[] }>();
  const nomesDaLinha = (p: Passo) => {
    const k = `${p.arquivo}:${p.linha}:${p.coluna}`;
    let r = daLinha.get(k);
    if (!r) {
      const l = linhas(p.arquivo)[p.linha - 1] || '';
      const t = l.slice(...pedaco(l, p.coluna)).replace(/"[^"]*"/g, '');
      const nomes = (x: string): string[] => x.match(/[\p{L}_][\p{L}\d_]*/gu) || [];
      const semConta = t.replace(/([\p{L}_][\p{L}\d_.]*)[!?]?\.tamanho(?:\(\))?|(?<![\p{L}\d_.])tamanho\(\s*[\p{L}_][\p{L}\d_.]*\s*\)/gu, '');
      daLinha.set(k, (r = { nomes: nomes(t), soTamanho: [...new Set(nomes(t))].filter((n) => !nomes(semConta).includes(n)) }));
    }
    return r;
  };
  return {
    total: g.total,
    responder,
    acaba: g.erro?.codigo === 'E3030' && responder ? 'pede' : g.truncado ? (g.erro ? 'sem parar' : 'cortada') : g.erro ? 'erro' : 'fim',
    async adiantar(inicio) {
      if (adiantados.has(inicio)) return;
      const daqui = (adiantados = new Map<number, Promise<any>>());
      for (let [de, n] = [inicio, 0]; de < g.total && n < POR_TRECHO && daqui === adiantados; ) {
        const resposta = Promise.resolve(pedir(de, POR_PEDIDO));
        daqui.set(de, resposta);
        const j = await resposta;
        if (j.ate <= de) return;
        [de, n] = [j.ate, n + j.passos.length];
      }
    },
    async pedir(inicio) {
      const passos: Passo[] = [];
      let resto: Conta[] = [];
      let de = inicio;
      let valores = 0;
      let depois: Passo | undefined;
      while (de < g.total && passos.length < POR_TRECHO && valores < VALORES) {
        const j = await buscar(de);
        depois = j.depois;
        const vieram: Passo[] = depois ? [...j.passos, depois] : j.passos;
        valores += completar(vieram);
        for (const p of vieram) {
          const antes = passos[passos.length - 1];
          if (antes?.daLinha?.includes('leia') && p.quadros.length <= antes.quadros.length && !respondidos.includes(p.saida.length)) respondidos.push(p.saida.length);
          if (p !== depois) {
            if (resto.length) p.contas = [...resto, ...p.contas];
            resto = [];
          }
          p.usos = usos;
          p.camposUsados = camposUsados;
          p.casam = casam;
          p.planos = planos;
          const daqui = nomesDaLinha(p);
          p.daLinha = daqui.nomes;
          if (daqui.soTamanho.length) p.soTamanho = daqui.soTamanho;
          donosDosIndices(p, linhas);
          // o que já vem desenhado (um grafo guardado numa matriz) não é uma tabela de casas
          for (const d of p.desenhos) if (d.forma === 'matriz' && !d.grade) d.forma = 'desenho';
          for (const d of p.desenhos) if (d.forma === 'matriz' && d.apontados?.some((x) => deOutroEixo(d, p, x.nome, x.eixo))) d.apontados = d.apontados.filter((x) => !deOutroEixo(d, p, x.nome, x.eixo));
          // `A[i][(d + i) % 3]` e `A[i][(d + 2 - i + 3) % 3]`: duas contas mais largas do que a coluna, uma em cima da outra, não dizem de quem são. A conta aparece quando roda, com a casa acesa
          for (const d of p.desenhos) {
            const larga = (x: Apontado) => x.eixo === 1 && x.nome.length > 8 && / [-+*/%] /.test(x.nome);
            if (d.forma === 'matriz' && (d.apontados ?? []).filter(larga).length > 1) d.apontados = d.apontados!.filter((x) => !larga(x));
          }
          if (p !== depois) passos.push(p);
        }
        resto.push(...(j.resto || []), ...(j.fim || []));
        // muitos passos seguidos dentro da biblioteca: o trecho anda, mesmo sem cena
        if (j.ate <= de) break;
        de = j.ate;
      }
      const todos = depois ? [...passos, depois] : passos;
      if (!espalha) for (const p of todos) for (const d of p.desenhos) if (d.forma === 'tabela_hash') d.semResto = true;
      if (depois) depois.contas = resto;
      const restos = new Set<string>();
      umaLeituraSo(todos);
      prepararCasas(todos);
      nomesDeQuemChamou(todos);
      nomesDeFora(todos);
      camposDeFora(todos, [codigo, ...Object.values(arquivos || {})]);
      comIterador(todos, linhas);
      escolherFormas(todos, doAluno);
      umaFormaSo(todos);
      umDonoSo(todos);
      donosEmCartao(todos, doAluno);
      soNaArvore(todos);
      foraDoHeap(todos);
      semArvoreDeZeros(todos);
      vetorSempre(todos);
      vagasDosAneis(todos);
      casasDosBits(todos);
      anotarVertices(todos);
      marcasDeCadaBusca(todos);
      notasDeQuemUsa(todos);
      nomeNaLegenda(todos);
      fixarGrafos(todos);
      gradesEmOrdem(todos);
      indicesNosBaldes(todos);
      emRodas(todos);
      porCaminhos(todos, [codigo, ...Object.values(arquivos || {})].join('\n'));
      comRegua(todos, [codigo, ...Object.values(arquivos || {})].join('\n'));
      porCima(todos, [codigo, ...Object.values(arquivos || {})].join('\n'));
      porPosicoes(todos, [codigo, ...Object.values(arquivos || {})].join('\n'));
      todos.forEach((p, i) => mostrarFuncoes(p, todos[i - 1]));
      todos.forEach(semPorDentro);
      semSetaDeQuemNaoLiga(todos);
      semSobras(todos);
      voltamDaPausa(todos);
      vetoresDasPausadas(todos);
      abrirConstrutores(todos, linhas);
      iteradoresEmEspera(todos);
      dentroDasProntas(todos, linhas);
      anotarDevolvidas(todos, linhas);
      semClasseNosNos(todos);
      anotarNomes(todos);
      semConstrutores(todos);
      if (!depois && resto.length) arredondarReais({ globais: [], quadros: [], montao: {}, desenhos: [], contas: resto } as unknown as Passo, new Set(), restos);
      respondidos.sort((a, b) => a - b);
      const feitas = new Set<object>();
      let anterior: Passo | undefined;
      for (const p of todos) {
        arredondarReais(p, feitas, restos, anterior);
        anterior = p;
        cobrirInternos(p, doAluno);
        if (respondidos.length) p.saida = comRespostas(p.saida, respondidos);
      }
      const acaba = de >= g.total;
      // o último passo de um trecho é também o primeiro do outro: a linha dele termina lá
      const ultimo = passos[passos.length - 1];
      const ate = !acaba && passos.length > 1 && ultimo ? ultimo.passo : de;
      return { codigo, arquivos, saida: comRespostas(g.saida, respondidos), passos, depois, fim: resto, comeca: inicio === 0, acaba, erro: acaba ? g.erro : null, pede: acaba && !!responder && g.erro?.codigo === 'E3030', truncado: g.truncado, de: inicio, ate };
    },
  };
}
