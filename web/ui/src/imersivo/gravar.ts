// De onde a cena tira os passos: a gravação que o núcleo já fez, pedida aos
// poucos. Um programa comprido vira trechos, um atrás do outro, sem nenhum
// passo de fora.
import { linhasDe, pedaco, type Conta, type Desenho, type OperandoLido, type Passo, type Rastro, type Valor } from './rastro';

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
  const r = Math.abs(n) >= 0.001 || n === 0 ? n.toFixed(4) : n.toPrecision(2);
  return /e/.test(r) ? r : r.replace(/0+$/, '').replace(/\.$/, '.0');
}
const LONGO = /-?\d+\.\d{5,}(?:e-?\d+)?/g;
const curtos = (t: string) => (/["`]/.test(t) ? t : t.replace(LONGO, arredondar));

function arredondarReais(p: Passo, feitas: Set<object>) {
  const um = (v: Valor | undefined) => {
    if (v?.tipo === 'real' && v.exato === undefined && v.texto!.length > 6) {
      const curto = v.texto!.replace(LONGO, arredondar);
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
  const lido = (o: OperandoLido | undefined) => {
    if (!o) return;
    o.valor = curtos(o.valor);
    if (o.conta) [o.conta.esq, o.conta.dir].forEach(lido);
  };
  for (const c of p.contas ?? []) {
    for (const x of c.partes) [x.valor, x.com] = [curtos(x.valor), x.com && curtos(x.com)];
    for (const q of c.perguntas ?? []) [q.esq, q.dir, q.vale, ...(q.args ?? [])].forEach(lido);
    [...(c.calculos ?? []), c.olhado].forEach(lido);
  }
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

/** Uma lista simples ou uma árvore binária, sem nada além dos nós e das ligações. */
function plana(d: Desenho): boolean {
  if (d.forma === 'nós ligados') return true;
  if (d.forma !== 'lista' && d.forma !== 'árvore') return false;
  const sai = new Map<string, string[]>();
  for (const q of d.cena!.pecas) {
    const k = q.chave ?? '';
    if (/mais|^o\d+(:|\.(?!p$|nulo))/.test(k) || q.cor || (q.tipo === 'caixa' && d.forma === 'árvore')) return false;
    const [, de, para] = /^(o\d+)>(o\d+)/.exec(k) ?? [];
    if (de) sai.set(de, [...(sai.get(de) ?? []), para]);
  }
  // cada nó tem uma ligação só (duas, na árvore), e nenhuma volta
  const visto = new Map<string, number>();
  const volta = (n: string): boolean => {
    if (visto.get(n)) return visto.get(n) === 1;
    visto.set(n, 1);
    const r = (sai.get(n) ?? []).some(volta);
    visto.set(n, 2);
    return r;
  };
  return ![...sai].some(([n, xs]) => xs.length > (d.forma === 'lista' ? 1 : 2) || volta(n));
}

/** As listas e árvores planas que o programa montou a cena desenha com os próprios objetos; as outras formas vêm do núcleo. */
function escolherFormas(passos: Passo[], doAluno: Set<string>) {
  const outras = new Set(passos.flatMap((p) => p.desenhos.filter((d) => d.cobre && (!doAluno.has(d.titulo ?? '') || !plana(d))).map((d) => d.titulo)));
  for (const p of passos) {
    const saem = p.desenhos.filter((d) => d.cobre && !outras.has(d.titulo));
    if (saem.length) {
      const livres = new Set(saem.flatMap((d) => d.cobre!));
      p.desenhos = p.desenhos.filter((d) => !saem.includes(d));
      p.cobertas = p.cobertas!.filter((id) => !livres.has(id));
    }
    p.desenhos = p.desenhos.flatMap((d) => {
      // a matriz de adjacência e a lista de arestas aparecem com o grafo delas
      if (d.rede?.cena) return [d, semNomes({ ...d.rede, id: d.id + 1e9, nomes: d.nomes, espera: d.espera, rotulo: `grafo de ${d.nomes[0] ?? ''}` })];
      return [d.cena && d.forma === 'grafo' ? semNomes(d) : d];
    });
  }
}

/** `palavra[i]` no código: o texto `palavra` aparece aberto em letras, com o `i` embaixo. */
function letrasDe(codigos: string[]): Record<string, string[]> {
  const m: Record<string, string[]> = Object.create(null);
  for (const t of codigos)
    for (const [, nome, indice] of t.matchAll(/([\p{L}_][\p{L}\d_]*)\[([^[\]]+)\]/gu)) {
      const xs = (m[nome] ||= []);
      const so = /^\s*([\p{L}_][\p{L}\d_]*)\s*$/u.exec(indice)?.[1];
      if (so && !xs.includes(so)) xs.push(so);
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
  const doAluno = new Set([codigo, ...Object.values(arquivos || {})].flatMap((t) => [...t.matchAll(/\bclasse\s+([\p{L}_][\p{L}\d_]*)/gu)].map((x) => x[1])));
  const letras = letrasDe([codigo, ...Object.values(arquivos || {})]);
  const usos = usosDe([codigo, ...Object.values(arquivos || {})]);
  const linhas = linhasDe({ codigo, arquivos });
  const respondidos: number[] = [];
  const daLinha = new Map<string, string[]>();
  const nomesDaLinha = (p: Passo) => {
    const k = `${p.arquivo}:${p.linha}:${p.coluna}`;
    if (!daLinha.has(k)) {
      const l = linhas(p.arquivo)[p.linha - 1] || '';
      daLinha.set(k, l.slice(...pedaco(l, p.coluna)).replace(/"[^"]*"/g, '').match(/[\p{L}_][\p{L}\d_]*/gu) || []);
    }
    return daLinha.get(k);
  };
  return {
    total: g.total,
    responder,
    acaba: g.erro?.codigo === 'E3030' && responder ? 'pede' : g.truncado ? (g.erro ? 'sem parar' : 'cortada') : g.erro ? 'erro' : 'fim',
    async pedir(inicio) {
      const passos: Passo[] = [];
      let resto: Conta[] = [];
      let de = inicio;
      let valores = 0;
      let depois: Passo | undefined;
      while (de < g.total && passos.length < POR_TRECHO && valores < VALORES) {
        const j = await pedir(de, POR_PEDIDO);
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
          p.letras = letras;
          p.usos = usos;
          p.daLinha = nomesDaLinha(p);
          // o que já vem desenhado (um grafo guardado numa matriz) não é uma tabela de casas
          for (const d of p.desenhos) if (d.forma === 'matriz' && !d.grade) d.forma = 'desenho';
          if (p !== depois) passos.push(p);
        }
        resto.push(...(j.resto || []), ...(j.fim || []));
        // muitos passos seguidos dentro da biblioteca: o trecho anda, mesmo sem cena
        if (j.ate <= de) break;
        de = j.ate;
      }
      const todos = depois ? [...passos, depois] : passos;
      if (resto.length) arredondarReais({ globais: [], quadros: [], montao: {}, desenhos: [], contas: resto } as unknown as Passo, new Set());
      escolherFormas(todos, doAluno);
      respondidos.sort((a, b) => a - b);
      const feitas = new Set<object>();
      for (const p of todos) {
        arredondarReais(p, feitas);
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
