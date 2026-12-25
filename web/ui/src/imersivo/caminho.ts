// Dois caminhos que o programa anda sem guardar em estrutura nenhuma, e que
// dão a volta: a sequência `x = f(x)`, em que um valor que se repete fecha o
// ciclo, e a posição que soma um e volta ao zero até cair numa das chaves de um
// dicionário. A cena mostra os dois em roda, com as variáveis em cima.
import { aparar, cantos, laco, type Caixa, type Ponto } from './roda';
import { ehRef, type Cena, type Conta, type Desenho, type Passo, type Peca, type Valor, type Variavel } from './rastro';

/** Um caminho maior do que isto não cabe com a letra legível. */
const VALORES = 18;
const [ANTES_DE_TODOS, DA_ROLETA] = [2e9, 3e9];
const NOME = '[\\p{L}_][\\p{L}\\d_]*';

const simples = (v: Valor | undefined): string | null => (!v || ehRef(v) || !['inteiro', 'texto', 'caractere'].includes(v.tipo ?? '') ? null : (v.texto ?? '').replace(/^"([\s\S]*)"$/, '$1'));
const nomesDe = (p: Passo): Variavel[] => [...[...p.quadros].reverse().flatMap((q) => q.variaveis), ...p.globais];
const raio = (t: string) => Math.max(18, t.length * 3.9 + 8);
const bola = (t: string, [x, y]: Ponto): Peca => ({ tipo: 'circulo', papel: 'valor', chave: `t${t}`, cx: x, cy: y, r: raio(t), texto: t });
const caixa = (t: string, [x, y]: Ponto): Caixa => ({ x, y, w: raio(t) * 1.75, h: raio(t) * 1.75 });

/** As peças de todos os passos com o mesmo canto, para nada mudar de lugar. */
function moldura(todas: Peca[]): (ps: Peca[]) => Cena {
  const cs = todas.flatMap(cantos);
  const [x0, y0] = [0, 1].map((i) => Math.min(...cs.map((c) => c[i])) - 12);
  const [largura, altura] = [Math.max(...cs.map((c) => c[0])) + 12 - x0, Math.max(...cs.map((c) => c[1])) + 12 - y0];
  return (ps) => ({
    largura, altura,
    pecas: ps.map((q) => (q.tipo === 'linha' ? { ...q, pontos: q.pontos!.map(([a, b]): Ponto => [a - x0, b - y0]) } : q.tipo === 'circulo' ? { ...q, cx: q.cx! - x0, cy: q.cy! - y0 } : { ...q, x: q.x! - x0, y: q.y! - y0 })),
  });
}

/** O valor que cada volta de `f` recebeu e devolveu, no passo em que ela terminou. */
function voltasDaFuncao(passos: Passo[], f: string): Map<Passo, [string, string]> {
  const m = new Map<Passo, [string, string]>();
  const porNumero = new Map(passos.map((p) => [p.passo, p]));
  for (const p of passos)
    for (const c of p.contas ?? ([] as Conta[])) {
      const q = c.papel === 'retorna' ? porNumero.get(c.passo)?.quadros[c.fundo - 1] : undefined;
      const [de, para] = [simples(q?.variaveis[0]?.valor), c.partes[c.partes.length - 1]?.valor];
      if (q?.funcao === f && de !== null && para !== undefined) m.set(p, [de, para.replace(/^"([\s\S]*)"$/, '$1')]);
    }
  return m;
}

/** A fila de valores, com a volta que ela faz no fim: onde a volta começa. Nulo quando ela não é um caminho só. */
function filaDe(voltas: Iterable<[string, string]>): { fila: string[]; entra: number } | null {
  const vai = new Map<string, string>();
  for (const [a, b] of voltas) {
    if ((vai.get(a) ?? b) !== b) return null;
    vai.set(a, b);
  }
  const chegam = new Set(vai.values());
  const comecos = [...vai.keys()].filter((k) => !chegam.has(k));
  if (comecos.length > 1 || !vai.size) return null;
  const fila: string[] = [];
  let x: string | undefined = comecos[0] ?? vai.keys().next().value;
  while (x !== undefined && !fila.includes(x) && fila.length <= VALORES) {
    fila.push(x);
    x = vai.get(x);
  }
  if (x === undefined || fila.length > VALORES || [...vai.keys()].some((k) => !fila.includes(k))) return null;
  return { fila, entra: fila.indexOf(x) };
}

/** A cauda reta e a volta em roda: deitada ela entra pela esquerda; em pé, por cima. */
function lugares({ fila, entra }: { fila: string[]; entra: number }, deitada: boolean): Map<string, Caixa> {
  const n = fila.length - entra;
  const maior = Math.max(...fila.map(raio));
  const vao = 2 * maior + 38;
  const R = n < 2 ? 0 : Math.max(vao / 2 / Math.sin(Math.PI / n), n === 2 ? vao * 0.6 : 0);
  return new Map(fila.map((t, i) => {
    if (i < entra) return [t, caixa(t, deitada ? [-R - (entra - i) * vao, 0] : [0, -R - (entra - i) * (2 * maior + 30)])];
    const a = (2 * Math.PI * (i - entra)) / n + (deitada ? Math.PI : -Math.PI / 2);
    return [t, caixa(t, [R * Math.cos(a), R * Math.sin(a)])];
  }));
}

function seta(a: string, b: string, onde: Map<string, Caixa>, daRoda: string[]): Peca {
  const [ca, cb] = [onde.get(a)!, onde.get(b)!];
  let pontos: Ponto[];
  if (a === b) pontos = laco(ca, 1);
  else if (daRoda.includes(a) && daRoda.includes(b)) {
    const [de, R] = [Math.atan2(ca.y, ca.x), Math.hypot(ca.x, ca.y)];
    const f = (k: number): Ponto => [R * Math.cos(de + (2 * Math.PI * k) / daRoda.length), R * Math.sin(de + (2 * Math.PI * k) / daRoda.length)];
    pontos = aparar(f, ca, cb);
  } else pontos = aparar((k) => [ca.x + (cb.x - ca.x) * k, ca.y + (cb.y - ca.y) * k], ca, cb);
  return { tipo: 'linha', chave: `t${a}>t${b}`, pontos, seta: true };
}

function porSequencia(passos: Passo[], f: string, vars: string[], k: number) {
  const voltas = voltasDaFuncao(passos, f);
  const c = filaDe(voltas.values());
  if (!c || c.fila.length < 3) return;
  const daRoda = c.fila.slice(c.entra);
  const telas = [true, false].map((deitada) => {
    const onde = lugares(c, deitada);
    const setas = new Map([...voltas.values()].map(([a, b]) => [`${a}>${b}`, seta(a, b, onde, daRoda)]));
    const bolas = new Map(c.fila.map((t) => [t, bola(t, [onde.get(t)!.x, onde.get(t)!.y])]));
    return { setas, bolas, cena: moldura([...setas.values(), ...bolas.values()]) };
  });
  const [vistos, ligadas] = [new Set<string>(), new Set<string>()];
  for (const p of passos) {
    const daqui = nomesDe(p).filter((v, i, xs) => (vars.includes(v.nome) || (v === p.quadros[p.quadros.length - 1]?.variaveis[0] && p.quadros[p.quadros.length - 1].funcao === f)) && xs.findIndex((o) => o.nome === v.nome) === i);
    const estao = daqui.flatMap((v) => (c.fila.includes(simples(v.valor) ?? '\0') ? [[v.nome, simples(v.valor)!] as const] : []));
    const agora = voltas.get(p);
    estao.forEach(([, t]) => vistos.add(t));
    if (agora) {
      agora.forEach((t) => vistos.add(t));
      ligadas.add(agora.join('>'));
    }
    if (!vistos.size) continue;
    const [deitada, emPe] = telas.map((x) => x.cena([...[...x.setas].filter(([l]) => ligadas.has(l)).map(([, q]) => q), ...[...x.bolas].filter(([t]) => vistos.has(t)).map(([, q]) => q)]));
    p.desenhos.push(novo(ANTES_DE_TODOS + k, f, `caminho de ${f}`, deitada, emPe, estao.map(([n, t]) => [n, `t${t}`]), agora ? [`t${agora[0]}>t${agora[1]}`] : []));
  }
}

const novo = (id: number, nome: string, rotulo: string, deitada: Cena, emPe: Cena, apontam: [string, string][], escolhidas: string[]): Desenho => ({
  id, forma: 'grafo', titulo: 'grafo', nomes: [nome], rotulo, doPrograma: true, inferida: true, cena: deitada, roda: { deitada, emPe },
  pintura: { chaves: [], ponteiros: [], andam: [], vistos: [], escolhidas, apontam, deTodos: true },
});

/** As chaves do dicionário nos lugares delas, de 0 a n - 1, e a posição que anda, por dentro, até cair numa. */
function naRoleta(passos: Passo[], nome: string, limite: string, dic: string, k: number) {
  const lidos = passos.flatMap((p) => {
    const vs = nomesDe(p);
    const v = vs.find((x) => x.nome === dic)?.valor;
    const chaves = ehRef(v) ? p.montao[String(v.ref)]?.entradas?.map((e) => simples(e[0]) ?? '') : undefined;
    const n = Number(/^\d+$/.test(limite) ? limite : simples(vs.find((x) => x.nome === limite)?.valor));
    return chaves && n ? [{ p, chaves, n, em: simples(p.quadros[p.quadros.length - 1]?.variaveis.find((x) => x.nome === nome)?.valor) }] : [];
  });
  const n = lidos[0]?.n;
  const todas = [...new Set(lidos.flatMap((l) => l.chaves))].sort((a, b) => Number(a) - Number(b));
  const serve = (t: string) => /^\d+$/.test(t) && Number(t) < n;
  if (!n || n < 6 || lidos.some((l) => l.n !== n) || todas.length < 2 || todas.length > 10 || !todas.every(serve) || !lidos.some((l) => l.em)) return;
  const R = 120;
  const em = (t: number, r = R): Ponto => [r * Math.sin((2 * Math.PI * t) / n), -r * Math.cos((2 * Math.PI * t) / n)];
  const arco = (a: number, b: number): Peca => {
    const d = (b - a + n) % n || n;
    return { tipo: 'linha', chave: `t${a}>t${b}`, pontos: aparar((x) => em(a + d * x), caixa(String(a), em(a)), caixa(String(b), em(b)), Math.max(14, Math.ceil((48 * d) / n))), seta: true };
  };
  const zero: Peca = { tipo: 'texto', chave: 'zero', x: 0, y: -R - 10, texto: `0 = ${n}`, ancora: 'middle', pequeno: true };
  const cena = moldura([zero, ...[0, 0.25, 0.5, 0.75].map((x) => bola('000', em(x * n)))]);
  for (const l of lidos) {
    const cs = l.chaves.map(Number).sort((a, b) => a - b);
    if (cs.length < 2) continue;
    const anda = l.em !== null && serve(l.em) && !l.chaves.includes(l.em) ? bola(l.em, em(Number(l.em), R - 42)) : null;
    const pecas = [...cs.map((a, i) => arco(a, cs[(i + 1) % cs.length])), zero, ...cs.map((a) => bola(String(a), em(a))), ...(anda ? [{ ...anda, chave: 'anda' }] : [])];
    const c = cena(pecas);
    l.p.desenhos.push(novo(DA_ROLETA + k, dic, `${dic} em volta`, c, c, l.em && serve(l.em) ? [[nome, anda ? 'anda' : `t${l.em}`]] : [], []));
  }
}

export function porCaminhos(passos: Passo[], codigo: string): void {
  const limpo = codigo.replace(/"(?:[^"\\]|\\.)*"/g, '""').replace(/\/\/.*$/gm, '');
  const porFuncao = new Map<string, Set<string>>();
  for (const [, v, f, dentro, w] of limpo.matchAll(new RegExp(`(?<![\\p{L}\\d_.])(${NOME})\\s*=\\s*(${NOME})\\(\\s*(?:(${NOME})\\(\\s*)?(${NOME})\\s*\\)`, 'gu'))) {
    if (dentro && dentro !== f) continue;
    if (!new RegExp(`fun[cç][aã]o\\s+${f}\\(\\s*${NOME}(?:\\s*:\\s*(?:inteiro|texto))?\\s*\\)`, 'u').test(limpo)) continue;
    if (!porFuncao.has(f)) porFuncao.set(f, new Set());
    // `x = f(x)` anda; `y = f(x)` só começa em outro lugar do mesmo caminho
    porFuncao.get(f)!.add(v === w ? v : `?${v}`);
  }
  let k = 0;
  for (const [f, vs] of porFuncao) {
    const andam = [...vs].filter((v) => !v.startsWith('?'));
    if (andam.length) porSequencia(passos, f, andam, k++);
  }
  for (const [, v, w, n] of limpo.matchAll(new RegExp(`(?<![\\p{L}\\d_.])(${NOME})\\s*=\\s*\\(\\s*(${NOME})\\s*\\+\\s*1\\s*\\)\\s*%\\s*(${NOME}|\\d+)\\s*;`, 'gu'))) {
    if (v !== w) continue;
    const dic = new RegExp(`(?<![\\p{L}\\d_.])(${NOME})(?:\\.cont[eé]m(?:Chave)?\\(\\s*${v}\\s*\\)|\\[\\s*${v}\\s*\\])`, 'u').exec(limpo)?.[1];
    if (dic) naRoleta(passos, v, n, dic, k++);
  }
}
