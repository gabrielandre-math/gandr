// Um número que cai entre os de uma lista, ou que anda até eles: o servidor de
// uma chave, a faixa de um salário, o elevador entre as chamadas. Numa reta se
// vê quem vem antes, quem vem depois e quanto falta; em casas, não.
import { novo, type Atores } from './arranjo';
import type { Bloco } from './planta';
import { cortar } from './acontecimentos';
import { ehRef, type Passo, type Valor } from './rastro';

const LARGO = { pc: 680, telefone: 470 };
const [LINHA, ALTO] = [30, 58];
const NOME = '[\\p{L}_][\\p{L}\\d_]*';

/** O que um passo mostra na reta. */
export interface Regua {
  toda: DoTrecho;
  itens: { n: number; texto: string }[];
  /** O número que se procura na reta, quando a função de agora o conhece. */
  agora?: number;
  /** O item da lista que o laço está olhando. */
  vez?: number;
}
export interface DoTrecho {
  nome: string;
  lista: string;
  /** A lista, quando tudo o que ela guarda está escrito na reta. */
  id?: number;
  de: number;
  ate: number;
}
interface Achada {
  nome: string;
  lista: string;
  id?: number;
  em: Map<Passo, Omit<Regua, 'toda'>>;
}

const numero = (v?: Valor) => (v && (v.tipo === 'inteiro' || v.tipo === 'real') ? Number(v.exato ?? v.texto) : NaN);
const daqui = (p: Passo, nome: string) => [...(p.quadros[p.quadros.length - 1]?.variaveis ?? []), ...p.globais].find((v) => v.nome === nome)?.valor;

/** `para cada (pos, nome) em anel { se p <= pos`: o número comparado com o de cada par de uma lista em ordem. */
function pelosPares(codigo: string, passos: Passo[]): Achada | undefined {
  for (const m of codigo.matchAll(new RegExp(`para\\s+cada\\s*\\(\\s*(${NOME})\\s*,\\s*(${NOME})\\s*\\)\\s*em\\s+(?:isto\\.)?(${NOME})\\s*\\{([\\s\\S]{0,160})`, 'gu'))) {
    const [, a, , lista, corpo] = m;
    const x = new RegExp(`(?<![\\p{L}\\d_.])(${NOME})\\s*<=?\\s*${a}(?![\\p{L}\\d_.\\[(])`, 'u').exec(corpo)?.[1] ?? new RegExp(`(?<![\\p{L}\\d_.])${a}\\s*>=?\\s*(${NOME})(?![\\p{L}\\d_.\\[(])`, 'u').exec(corpo)?.[1];
    if (!x) continue;
    const em = new Map<Passo, Omit<Regua, 'toda'>>();
    let certos = true;
    let maior = 0;
    let qual: string | undefined;
    for (const p of passos) {
      const d = p.desenhos.find((d) => d.nomes.some((n) => n === lista || n.endsWith(`.${lista}`)) && p.montao[String(d.id)]?.itens);
      // num passo que não mexe nele o desenho pode faltar, e a reta continua
      if (d) qual = String(d.id);
      const itens = ((qual && p.montao[qual]?.itens) || []).map((v) => (ehRef(v) ? (p.montao[String(v.ref)]?.itens ?? []) : []));
      if (!itens.length) continue;
      const ns = itens.map((ps) => numero(ps[0]));
      if (ns.some((n, i) => !Number.isFinite(n) || (i && n <= ns[i - 1])) || itens.some((ps) => ps.length !== 2 || ehRef(ps[1]))) {
        certos = false;
        break;
      }
      maior = Math.max(maior, ns.length);
      const agora = numero(daqui(p, x));
      const vez = numero(daqui(p, a));
      em.set(p, { itens: ns.map((n, i) => ({ n, texto: cortar((itens[i][1].texto ?? '').replace(/^"(.*)"$/, '$1'), 12) })), ...(Number.isFinite(agora) && { agora }), ...(Number.isFinite(agora) && Number.isFinite(vez) && { vez }) });
    }
    if (certos && maior > 2 && [...em.values()].some((r) => r.agora !== undefined)) return { nome: x, lista, id: [...em.values()].some((r) => r.itens.some((i) => i.texto.endsWith('…'))) ? undefined : Number(qual), em };
  }
}

/** `chamadas.contem(andar)`, com o andar indo e voltando de um em um: quem anda e aonde ele tem de chegar. */
function peloCaminho(codigo: string, passos: Passo[]): Achada | undefined {
  for (const [, lista, x] of codigo.matchAll(new RegExp(`((?:isto\\.)?${NOME})\\.(?:contem|inclui)\\(\\s*((?:isto\\.)?${NOME})\\s*\\)`, 'gu'))) {
    if (!new RegExp(`(?<![\\p{L}\\d_.])${x.replace('.', '\\.')}\\s*[+-]=`, 'u').test(codigo) || lista.startsWith('isto.') !== x.startsWith('isto.')) continue;
    const em = new Map<Passo, Omit<Regua, 'toda'>>();
    const [la, xa] = [lista, x].map((n) => n.replace('isto.', ''));
    let dono: string | undefined;
    let [antes, vai, volta, saltos] = [NaN, 0, 0, 0];
    for (const p of passos) {
      let [onde, quem] = [daqui(p, la), daqui(p, xa)];
      if (x !== xa) {
        const donos = Object.keys(p.montao).filter((id) => p.montao[id].campos && la in p.montao[id].campos! && xa in p.montao[id].campos!);
        if (donos.length > 1 || (dono && donos[0] && donos[0] !== dono)) return;
        dono ??= donos[0];
        const cs = p.montao[donos[0]]?.campos;
        [onde, quem] = [cs?.[la], cs?.[xa]];
      }
      const xs = ehRef(onde) ? p.montao[String(onde.ref)]?.itens : undefined;
      const agora = numero(quem);
      if (!xs || !Number.isFinite(agora)) continue;
      const ns = xs.map(numero);
      if (xs.length > 30 || ns.some((n) => !Number.isInteger(n))) return;
      if (agora > antes) vai++;
      if (agora < antes) volta++;
      if (Math.abs(agora - antes) > 2) saltos++;
      antes = agora;
      em.set(p, { itens: [...ns].sort((a, b) => a - b).map((n) => ({ n, texto: '' })), agora });
    }
    if (vai > 1 && volta > 1 && saltos * 4 <= vai + volta && [...em.values()].some((r) => r.itens.length > 1)) return { nome: xa, lista: la, em };
  }
}

/** Acha a reta de números do programa e guarda o que cada passo mostra nela. */
export function comRegua(passos: Passo[], codigo: string) {
  if (!passos.length) return;
  const limpo = codigo.replace(/"(?:[^"\\]|\\.)*"/g, '""').replace(/\/\/.*$/gm, '');
  const r = pelosPares(limpo, passos) ?? peloCaminho(limpo, passos);
  if (!r) return;
  const ns = [...r.em.values()].flatMap((x) => [...x.itens.map((i) => i.n), ...(x.agora === undefined ? [] : [x.agora])]);
  const toda: DoTrecho = { nome: r.nome, lista: r.lista, id: r.id, de: ns.reduce((a, b) => Math.min(a, b)), ate: ns.reduce((a, b) => Math.max(a, b)) };
  // com um número muito longe dos outros, todos os outros ficariam no mesmo ponto
  const unicos = [...new Set(ns)].sort((a, b) => a - b);
  const vaos = unicos.slice(1).map((n, i) => n - unicos[i]).sort((a, b) => a - b);
  if (toda.ate > toda.de && toda.ate - toda.de <= 80 * vaos[vaos.length >> 1]) for (const [p, x] of r.em) p.regua = { toda, ...x };
}

export function blocoDaRegua(r: Regua, estreita: boolean): Bloco {
  const t = r.toda;
  const largo = LARGO[estreita ? 'telefone' : 'pc'];
  const andares = 3;
  const H = 96 + andares * ALTO;
  return {
    w: largo + 110,
    h: H,
    letra: 0.8,
    por(m: Atores, x, y) {
      const cy = y - H / 2 + 104;
      const em = (n: number) => x + ((n - t.de) / (t.ate - t.de) - 0.5) * largo;
      const risco = (chave: string, pontos: [number, number][], mais = {}) => m.set(chave, novo({ forma: 'aresta', pontos, x: pontos[0][0], y: pontos[0][1], w: 2.4, apagado: 0.6, camada: -2, ...mais }));
      const [e, d] = [x - largo / 2 - 30, x + largo / 2 + 30];
      m.set('regua:titulo', novo({ forma: 'texto', x: e, y: y - H / 2 + 12, anc: 'e', texto: `${t.lista} na reta`, tam: 25, peso: 600, apagado: 0.2 }));
      // a reta para na beira de cada ponto e continua do outro lado
      const pontos = [...new Set(r.itens.map((i) => i.n))].map(em);
      [e - 11, ...pontos].forEach((de, k) => {
        const [de1, ate1] = [de + 11, (pontos[k] ?? d + 11) - 11];
        if (ate1 > de1) risco(`regua:toda:${k}`, [[de1, cy], [(de1 + ate1) / 2, cy], [ate1, cy]]);
      });
      // o nome de um item que encostaria no do vizinho desce um degrau
      const fim = Array(andares).fill(-Infinity);
      for (const { n, texto } of r.itens) {
        const px = em(n);
        const meia = (Math.max(String(n).length, texto.length) * 24 * 0.6) / 2;
        const livre = fim.findIndex((f) => px - meia > f);
        const k = livre < 0 ? fim.indexOf(Math.min(...fim)) : livre;
        fim[k] = px + meia + 12;
        const agora = r.vez === n || r.agora === n;
        const ly = cy + 30 + k * ALTO;
        if (k) risco(`regua:fio:${n}`, [[px, cy + 12], [px, (cy + ly) / 2], [px, ly - 14]], { w: 1.4 });
        m.set(`regua:${n}`, novo({ forma: 'disco', x: px, y: cy, w: 22, h: 22, esp: 10, usado: agora ? 1 : 0, camada: 1 }));
        m.set(`regua:n:${n}`, novo({ forma: 'texto', x: px, y: ly, texto: String(n), tam: 24, peso: 600, apagado: 0.1, camada: 2 }));
        if (texto) m.set(`regua:nome:${n}`, novo({ forma: 'texto', x: px, y: ly + LINHA - 4, texto, tam: 22, apagado: 0.35, camada: 2 }));
      }
      if (r.agora !== undefined) {
        const px = em(r.agora);
        risco('regua:haste', [[px, cy - 34], [px, cy - 24], [px, cy - 14]], { w: 2.4, apagado: 0.1, camada: 2, seta: 1 });
        m.set('regua:agora', novo({ forma: 'texto', x: px, y: cy - 50, texto: `${t.nome} ${r.agora}`, tam: 25, peso: 700, apagado: 0.05, camada: 3 }));
      }
    },
  };
}

const nomeEm = (d: Passo['desenhos'][number], nome: string) => d.nomes.some((n) => n === nome || n.endsWith(`.${nome}`));

/**
 * `para cada (l, c) em peca { … campo[l + y][c]`: uma lista de casas que se põe
 * em cima de uma tabela, deslocada. A lista sozinha não diz onde ela cai; na
 * tabela, as casas em que ela está agora ficam tracejadas.
 */
export function porCima(passos: Passo[], codigo: string) {
  const limpo = codigo.replace(/"(?:[^"\\]|\\.)*"/g, '""').replace(/\/\/.*$/gm, '');
  const jeitos = [...limpo.matchAll(new RegExp(`para\\s+cada\\s*\\(\\s*(${NOME})\\s*,\\s*(${NOME})\\s*\\)\\s*em\\s+(?:isto\\.)?(${NOME})\\s*\\{(?=([\\s\\S]{0,240}))`, 'gu'))].flatMap((x) => {
    const [abre, a, b, lista, corpo] = x;
    const conta = (x: string) => `${x}(?:\\s*\\+\\s*(${NOME}))?`;
    const m = new RegExp(`(?<![\\p{L}\\d_])(${NOME})\\[\\s*${conta(a)}\\s*\\]\\[\\s*${conta(b)}\\s*\\]`, 'u').exec(corpo);
    if (!m || !(m[2] || m[3])) return [];
    // depois da última vez que o programa põe a lista ali, ela não está mais em lugar nenhum
    const linha = limpo.slice(0, x.index + abre.length + m.index).split('\n').length;
    const ate = passos.findLastIndex((p) => p.linha === linha);
    return [{ lista, tabela: m[1], desce: m[2], anda: m[3], ate: ate < 0 ? passos.length : ate }];
  });
  if (!jeitos.length) return;
  passos.forEach((p, k) => {
    for (const j of jeitos) {
      if (k > j.ate) continue;
      const [dl, dc] = [j.desce, j.anda].map((n) => (n ? numero(daqui(p, n)) : 0));
      const d = p.desenhos.find((x) => x.forma === 'matriz' && x.grade && nomeEm(x, j.tabela));
      const lista = p.desenhos.find((x) => nomeEm(x, j.lista));
      if (!d || !lista || d.porCima || !Number.isInteger(dl) || !Number.isInteger(dc)) continue;
      const pares = (p.montao[String(lista.id)]?.itens ?? []).map((v) => (ehRef(v) ? (p.montao[String(v.ref)]?.itens ?? []).map(numero) : []));
      if (pares.length && pares.every((x) => x.length === 2 && x.every(Number.isInteger))) d.porCima = pares.map(([l, c]) => [l + dl, c + dc]);
    }
  });
}
