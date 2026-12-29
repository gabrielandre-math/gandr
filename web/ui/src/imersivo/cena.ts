// A cena num instante: função pura do acontecimento e de quanto dele já passou.
// O mesmo instante dá sempre os mesmos traços, então voltar é só correr o
// tempo para trás, e um quadro pode ser conferido fora do navegador.
import { cortar, soONome, VAO, type Acontecimento, type Operando, type Origem } from './acontecimentos';
import type { Linha } from './contas';
import { letrasDaCena } from './letras';
import { variavel } from './rastro';
import { campoLido, nosDasCasas, pecasDoMesmo, semAsPosicoes } from './acesos';
import { apelidos, aMaisNaFaixa, espacoDe, novo, type Arranjo, type Ator, type Atores, type Camera, type Vista } from './arranjo';
import type { Medir, Traco } from './pintor';

export interface Tema {
  fundo: string;
  bloco: string;
  lado: string;
  borda: string;
  tinta: string;
  fraca: string;
  verde: string;
  /** O texto sobre a tinta cheia e sobre o verde. */
  noTinta: string;
  noVerde: string;
}
export const TEMAS: Record<'escuro' | 'claro', Tema> = {
  escuro: { fundo: '#0c0c0b', bloco: '#24241f', lado: '#151512', borda: '#45433c', tinta: '#f4f2ee', fraca: '#a29c92', verde: '#34c27f', noTinta: '#161614', noVerde: '#0c0c0b' },
  claro: { fundo: '#f4f2ee', bloco: '#fffefb', lado: '#d9d4c9', borda: '#cfcabf', tinta: '#161614', fraca: '#6b665d', verde: '#1f9e66', noTinta: '#fffefb', noVerde: '#0c0c0b' },
};

export interface Tela {
  w: number;
  h: number;
  /** O que a barra de cima e a legenda com os controles ocupam. */
  topo: number;
  base: number;
  /** A altura só dos controles, dentro da base. */
  controles: number;
  /** Quanto a cena foi aumentada: as medidas de cima já vêm divididas por isto, e a linha e a frase não aumentam junto. */
  aumento?: number;
}
export interface Opcoes {
  tema: Tema;
  tela: Tela;
  medir: Medir;
  /** O desvio da câmera com o ponteiro, de -1 a 1. */
  olhar?: [number, number];
  /** Onde cada valor estava escrito no código do editor, na tela. */
  origens?: [number, number][];
  /** Sem deslocamentos: as coisas aparecem no lugar. */
  parado?: boolean;
  /** A página escreve a linha e a frase no lugar dela. */
  semLegenda?: boolean;
}

const semAspas = (t: string) => t.replace(/^["`]|["`]$/g, '');
const F = 1150;
/** Quantas letras o vão ocupa na conta que espera. */
const LARGURA_DO_VAO = 2.4;
const prender = (x: number) => Math.min(1, Math.max(0, x));
/** Quanto do trecho [a, b] já passou. */
const parte = (u: number, a: number, b: number) => prender((u - a) / (b - a));
const anda = (x: number) => (x < 0.5 ? 4 * x ** 3 : 1 - (-2 * x + 2) ** 3 / 2);
const chega = (x: number) => 1 - (1 - x) ** 4;
const pousa = (x: number) => 1 + 2.2 * (x - 1) ** 3 + 1.2 * (x - 1) ** 2;
const entre = (a: number, b: number, u: number) => a + (b - a) * u;

const canais = new Map<string, [number, number, number]>();
function rgb(c: string) {
  let v = canais.get(c);
  if (!v) canais.set(c, (v = [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)) as [number, number, number]));
  return v;
}
export function misturar(a: string, b: string, u: number) {
  if (u <= 0) return a;
  if (u >= 1) return b;
  const [x, y] = [rgb(a), rgb(b)];
  // sem listas no meio do caminho: numa grade de 900 casas isto roda milhares de vezes por quadro
  return '#' + ((1 << 24) | (Math.round(entre(x[0], y[0], u)) << 16) | (Math.round(entre(x[1], y[1], u)) << 8) | Math.round(entre(x[2], y[2], u))).toString(16).slice(1);
}

const LUZ = Array.from({ length: 256 }, (_, v) => (v / 255 <= 0.04 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
const claridade = (c: string) => {
  const v = rgb(c);
  return 0.2126 * LUZ[v[0]] + 0.7152 * LUZ[v[1]] + 0.0722 * LUZ[v[2]];
};
function contraste(a: string, b: string) {
  const x = claridade(a) + 0.05;
  const y = claridade(b) + 0.05;
  return x > y ? x / y : y / x;
}

/** Quando o resultado aparece, em cada tipo: antes disso dá para perguntar. */
const RESULTADO: Partial<Record<Acontecimento['tipo'], number>> = { compara: 0.58, decide: 0.5, conta: 0.56, permuta: 0.6, erro: 0.35, volta: 0.62, chama: 0.4, anda: 0.55, fim: 0.3 };
export const instanteDaPergunta = (ev: Acontecimento) => (RESULTADO[ev.tipo] ?? 0.5) - 0.03;

/** Em que parte do acontecimento as peças vão do lugar de antes para o de depois. */
const MUDANCA: Partial<Record<Acontecimento['tipo'], [number, number]>> = {
  cria: [0.0, 0.3], nasce: [0, 0.8], indice: [0, 0.85], compara: [0.86, 1], conta: [0.86, 0.98], guarda: [0.05, 0.6], troca: [0.05, 0.85],
  muda: [0.12, 0.7], permuta: [0.06, 0.8], decide: [0.3, 0.6], erro: [0, 0.3],
  anda: [0.08, 0.72], chama: [0.32, 0.9], devolve: [0.1, 0.6], volta: [0.02, 0.5], escreve: [0.05, 0.6], fim: [0, 0.6],
};

const NUMEROS = ['x', 'y', 'z', 'w', 'h', 'esp', 'r', 'tam', 'alto', 'alfa', 'uso', 'verde', 'usado', 'apagado', 'oco', 'raso', 'x2', 'y2', 'seta', 'setaInicio', 'camada'] as const;

type Numero = (typeof NUMEROS)[number];
/** O que muda numa peça entre dois estados. A lista é a mesma em todos os quadros do mesmo momento. */
const mudancas = new WeakMap<Ator, { y: Ator; quais: Numero[] }>();
function oQueMuda(x: Ator, y: Ator): Numero[] {
  let r = mudancas.get(x);
  if (r?.y !== y) mudancas.set(x, (r = { y, quais: NUMEROS.filter((c) => x[c] !== y[c]) }));
  return r!.quais;
}

function misturaDeAtores(a: Atores, b: Atores, u: number, parado: boolean): Atores {
  const m: Atores = new Map();
  for (const [k, x] of a) {
    const y = b.get(k);
    if (!y) {
      const some = prender(u * 1.8);
      if (some < 1) {
        const [dx, dy] = x.sai && !parado ? x.sai : [0, 0];
        m.set(k, { ...x, x: x.x + dx * some ** 2, y: x.y + dy * some ** 2, alfa: x.alfa * (1 - some ** 1.6) });
      }
      continue;
    }
    const n = { ...(u < 0.5 ? x : y) };
    for (const c of oQueMuda(x, y)) n[c] = entre(x[c], y[c], parado && 'xyzwh'.includes(c[0]) ? (u < 0.5 ? 0 : 1) : u);
    if (x.texto !== y.texto) n.texto = u < 0.5 ? x.texto : y.texto;
    if (x.pontos && y.pontos) n.pontos = parado || x.pontos.length !== y.pontos.length ? (u < 0.5 ? x.pontos : y.pontos) : x.pontos.map(([a, b], i) => [entre(a, y.pontos![i][0], u), entre(b, y.pontos![i][1], u)]);
    m.set(k, n);
  }
  for (const [k, y] of b) {
    if (a.has(k)) continue;
    // só depois de as outras abrirem espaço
    const v = prender((u - 0.8) / 0.2);
    if (!y.entra || parado) {
      if (v > 0) m.set(k, { ...y, alfa: y.alfa * v });
      continue;
    }
    // a peça chega de fora e assenta
    const t = prender(u * 1.25 - 0.1);
    const falta = 1 - pousa(t);
    if (t > 0) m.set(k, { ...y, x: y.x + y.entra[0] * falta, y: y.y + y.entra[1] * falta, alfa: y.alfa * prender(t * 3) });
  }
  return m;
}

/** Nomes que se encontram no caminho: um desce (ou sobe) para o outro passar, sem nunca se encostar. */
function desencostar(at: Atores, de: Atores, para: Atores) {
  const grupos: [Ator[], number][] = [[[], 1], [[], -1]];
  for (const [k, a] of at) if (a.alfa > 0.02 && a.forma === 'texto') (k.startsWith('indice:') ? grupos[0][0] : k.startsWith('nome:') && a.camada === 5 ? grupos[1][0] : null)?.push(a);
  const largo = (a: Ator) => a.texto.length * a.tam * 0.6;
  const meio = (a: Ator) => a.x + (a.anc === 'c' ? 0 : a.anc === 'd' ? -largo(a) / 2 : largo(a) / 2);
  for (const [xs, lado] of grupos) {
    xs.sort((a, b) => (a.y - b.y) * lado);
    xs.forEach((a, i) => {
      for (const b of xs.slice(0, i)) {
        const alto = Math.max(a.tam, b.tam) * 1.1;
        const perto = Math.abs(meio(a) - meio(b)) - (largo(a) + largo(b)) / 2;
        const falta = alto * prender(1 - (perto - 4) / 12) - (a.y - b.y) * lado;
        if (falta > 0 && (a.y - b.y) * lado > -alto) a.y += falta * lado;
      }
    });
  }
  // o que ainda passaria por cima de outro nome some enquanto passa
  const nomes = [...at].filter(([, a]) => a.forma === 'texto' && a.peso === 700 && a.alfa > 0.02).map(([k, a]) => {
    const w = a.texto.length * a.tam * 0.6;
    const [x, y] = [de.get(k), para.get(k)];
    return { a, x: a.x - (a.anc === 'c' ? w / 2 : a.anc === 'd' ? w : 0), w, anda: !x || !y ? 2 : Math.hypot(x.x - y.x, x.y - y.y) > 1 ? 1 : 0 };
  });
  nomes.sort((a, b) => a.anda - b.anda);
  nomes.forEach((n, i) => {
    for (const o of nomes.slice(0, i)) {
      if (o.a.alfa < 0.02) continue;
      const [ex, ey] = [Math.min(n.x + n.w, o.x + o.w) - Math.max(n.x, o.x) + 6, Math.max(n.a.tam, o.a.tam) * 0.95 - Math.abs(n.a.y - o.a.y)];
      if (ex > 0 && ey > 0) n.a.alfa *= 1 - prender(Math.min(ex / 8, ey / 5));
    }
  });
}

type Ponto = { x: number; y: number; z: number };
const noMeio = (a: Ponto, b: Ponto, u: number, arco = 0): Ponto => ({ x: entre(a.x, b.x, u), y: entre(a.y, b.y, u) - Math.sin(Math.PI * u) * arco, z: entre(a.z, b.z, u) });

/** Um resultado que é texto vem na letra do código, em que cada espaço tem o tamanho de uma letra. */
const ehTexto = (fecho: string) => /^= ["`]/.test(fecho);

/**
 * Por onde o resultado vai da faixa até o destino sem passar por cima de outra
 * caixa: desce por um vão entre elas, anda por cima do nome do destino e pousa.
 */
function caminhoLivre(ini: Ponto, fim: Ponto, meia: number, alvo: Ator, m: Atores, chave: string, nome: string | undefined, baixo: number): (k: number) => Ponto & { alfa: number } {
  const outros = [...m].flatMap(([k, a]) => {
    if (a.alfa < 0.3 || k === chave || a.camada < 0 || a.forma === 'aresta' || a.forma === 'moldura' || (a.forma === 'texto' && !a.texto) || k === `nome:${nome}`) return [];
    if (a.forma === 'texto') {
      const [e, d, t, b] = espacoDe(a);
      return [{ x0: a.x - e, x1: a.x + d, y0: a.y - t, y1: a.y + b }];
    }
    return [{ x0: a.x - a.w / 2, x1: a.x + a.w / 2, y0: a.y - a.h / 2, y1: a.y + a.h / 2 }];
  });
  const alto = alvo.tam * 0.36;
  const chegada = Math.min(fim.y, fim.y - (alvo.forma === 'texto' ? 0 : alvo.h / 2) - (nome ? 34 : 4) - alto - 4);
  const descida = Math.min(Math.max(ini.y, baixo + alto + 4), Math.max(ini.y, chegada));
  const bate = (p: [number, number], q: [number, number]) => {
    const n = Math.max(1, Math.ceil(Math.hypot(q[0] - p[0], q[1] - p[1]) / 14));
    let t = 0;
    for (let i = 1; i <= n; i++) {
      const [x, y] = [p[0] + ((q[0] - p[0]) * i) / n, p[1] + ((q[1] - p[1]) * i) / n];
      if (outros.some((o) => x + meia > o.x0 && x - meia < o.x1 && y + alto > o.y0 && y - alto < o.y1)) t++;
    }
    return t;
  };
  const vaos = new Set([ini.x, fim.x]);
  if (outros.length < 90) for (const o of outros) if (o.y0 < chegada && o.y1 > descida) for (const x of [o.x0 - meia - 3, o.x1 + meia + 3]) vaos.add(x);
  let melhor: { nota: number; ps: [number, number][] } | null = null;
  for (const x of vaos) {
    const ps: [number, number][] = [[ini.x, ini.y], [ini.x, descida], [x, descida], [x, chegada], [fim.x, chegada], [fim.x, fim.y]];
    let [nota, comprido] = [0, 0];
    for (let i = 1; i < ps.length; i++) {
      nota += bate(ps[i - 1], ps[i]);
      comprido += Math.hypot(ps[i][0] - ps[i - 1][0], ps[i][1] - ps[i - 1][1]);
    }
    nota += comprido / 4000;
    if (!melhor || nota < melhor.nota) melhor = { nota, ps };
  }
  const ps = melhor!.ps.filter((p, i, xs) => !i || Math.hypot(p[0] - xs[i - 1][0], p[1] - xs[i - 1][1]) > 0.5);
  const ate = ps.map((_, i) => ps.slice(1, i + 1).reduce((n, p, j) => n + Math.hypot(p[0] - ps[j][0], p[1] - ps[j][1]), 0));
  const tudo = ate[ate.length - 1] || 1;
  return (k) => {
    const d = k * tudo;
    const i = Math.max(1, ate.findIndex((x) => x >= d));
    const v = ps.length < 2 ? 1 : (d - ate[i - 1]) / Math.max(0.01, ate[i] - ate[i - 1]);
    const [p, q] = [ps[i - 1], ps[i] ?? ps[i - 1]];
    const [x, y] = [entre(p[0], q[0], v), entre(p[1], q[1], v)];
    // sem vão por onde passar, ele some atrás de quem está no caminho e reaparece do outro lado
    const vao = Math.min(12, ...outros.map((o) => Math.max(o.x0 - x - meia, x - meia - o.x1, o.y0 - y - alto, y - alto - o.y1)));
    return { x, y, z: entre(ini.z, fim.z, k), alfa: prender((vao + 2) / 6) };
  };
}

/** Quebra em linhas que cabem na largura. */
function quebrar(texto: string, tam: number, peso: number, larg: number, medir: Medir) {
  const linhas: { texto: string; w: number }[] = [];
  let atual = '';
  // uma palavra que não cabe na linha (`item.titulo.minusculo()`) quebra no meio
  const letras = Math.max(4, Math.floor(larg / Math.max(1, medir('n', tam, peso))));
  for (const p of texto.split(' ').flatMap((q) => (medir(q, tam, peso) > larg ? (q.match(new RegExp(`.{1,${letras}}`, 'gu')) ?? []) : [q]))) {
    const t = atual ? `${atual} ${p}` : p;
    if (atual && medir(t, tam, peso) > larg) {
      linhas.push({ texto: atual, w: medir(atual, tam, peso) });
      atual = p;
    } else atual = t;
  }
  if (atual) linhas.push({ texto: atual, w: medir(atual, tam, peso) });
  return linhas;
}

const cache = new WeakMap<Acontecimento, { arranjo: Arranjo; a: Atores; b: Atores; ca: Camera; cb: Camera; vai?: (k: number) => Ponto & { alfa: number } }>();

export function quadro(arranjo: Arranjo, ev: Acontecimento, u: number, linhaDoCodigo: string, o: Opcoes): Traco[] {
  const { tema, tela, medir } = o;
  const parado = !!o.parado;
  let g = cache.get(ev);
  if (!g || g.arranjo !== arranjo) cache.set(ev, (g = { arranjo, a: arranjo.atores(ev.de), b: arranjo.atores(ev.para), ca: arranjo.camera(ev.de), cb: arranjo.camera(ev.para) }));
  // a conta que cria uma variável abre o lugar dela antes de o resultado chegar
  const nova = ev.tipo === 'conta' && !!ev.alvo?.variavel && !g.a.has(`var:${ev.alvo.variavel}`) && g.b.has(`var:${ev.alvo.variavel}`);
  const [m0, m1] = nova ? [0.4, 0.58] : MUDANCA[ev.tipo] || [0, 1];
  const v = anda(parte(u, m0, m1));
  const at = misturaDeAtores(g.a, g.b, v, parado);
  desencostar(at, g.a, g.b);
  const mesa = { ...arranjo.mesa(ev.de, ev) };
  const estreita = tela.w < 700;
  const quando = RESULTADO[ev.tipo] ?? 0.5;
  const soltos: Ator[] = [];
  const andares = arranjo.cenario === 'andares';

  // câmera
  const vc = parado ? (v < 0.5 ? 0 : 1) : v;
  const cam: Camera = { x: entre(g.ca.x, g.cb.x, vc), y: entre(g.ca.y, g.cb.y, vc), z: entre(g.ca.z, g.cb.z, vc), w: entre(g.ca.w, g.cb.w, vc), h: entre(g.ca.h, g.cb.h, vc) };
  // o que entra na cena enquanto a câmera ainda abre só aparece quando já cabe na tela
  if (g.cb.w > g.ca.w * 1.05) for (const [k, a] of at) if (!g.a.has(k)) {
    const passa = Math.abs(a.x - cam.x) + Math.max(a.w, a.anc === 'c' ? a.texto.length * a.tam * 0.6 : 0) / 2 - cam.w / 2;
    if (passa > -40) a.alfa *= prender(-passa / 40);
  }
  // no cenário geral, a faixa da conta fica presa no alto da tela
  if (arranjo.cenario === 'geral') [mesa.x, mesa.y] = [cam.x, cam.y - cam.h / 2 + 74];
  /** Metade da largura da faixa da conta, quando ela está na tela. */
  let meiaPlaca = 0;
  /** Chega perto de um lugar enquanto o gesto acontece. */
  const chegarPerto = (p: Ponto, quanto: number, forca: number) => {
    if (parado || estreita || arranjo.cenario === 'geral') return;
    const k = quanto * forca;
    cam.x = entre(cam.x, p.x, k);
    cam.y = entre(cam.y, p.y, k);
    cam.w *= 1 - k * 0.8;
    cam.h *= 1 - k * 0.8;
    // sem empurrar a faixa da conta para fora da tela
    if (!meiaPlaca) return;
    const { x, s } = projetor(cam, tela, 0).ver(mesa);
    const passa = x + meiaPlaca * s - (tela.w - 14);
    if (passa > 0) cam.x += passa / s;
  };

  /** A chave de uma peça, do jeito que este cenário a conhece. */
  const chaveEm = (m: Atores, k: string): string | null => {
    if (m.has(k)) return k;
    if (k.startsWith('var:') && m.has(`var:isto.${k.slice(4)}`)) return `var:isto.${k.slice(4)}`;
    for (const x of m === g!.b ? [g!.b, g!.a] : [g!.a, g!.b]) {
      const outro = apelidos.get(x)?.get(k);
      if (outro && m.has(outro)) return outro;
    }
    // a variável que está escrita num vértice do grafo
    if (k.startsWith('var:')) for (const c of m.keys()) if (c.startsWith('vertice:') && c.endsWith(`:${k.slice(4)}`)) return c;
    // o campo de `isto` que ganhou uma caixa
    const campo = /^valor:(\d+):([^:]+)$/.exec(k);
    if (campo && Number(campo[1]) === variavel(ev.de.passo, 'isto')?.ref && m.has(`var:isto.${campo[2]}`)) return `var:isto.${campo[2]}`;
    if (!k.startsWith('no:')) return null;
    // um objeto que o núcleo desenhou: `o7` numa das estruturas
    for (const c of m.keys()) if (c.startsWith('cena:') && c.endsWith(`:o${k.slice(3)}`)) return c;
    return null;
  };
  /** O campo de um nó que o núcleo desenhou está escrito do lado dele (`alt 2`): é ali que ele muda. */
  const campoDoAlvo = /\.([\p{L}_][\p{L}\d_]*)$/u.exec(ev.alvo?.onde ?? '')?.[1] ?? /^([\p{L}_][\p{L}\d_]*) de /u.exec(ev.alvo?.onde ?? '')?.[1];
  const notaDoCampo = (m: Atores, k: string): string | null => {
    const no = /^(?:cena:\d+:o|valor:|no:)(\d+)(?::.*)?$/.exec(k)?.[1];
    if (!no || !campoDoAlvo) return null;
    for (const [c, a] of m) if (c.startsWith('cena:') && c.includes(`:o${no}.r`) && a.texto.startsWith(`${campoDoAlvo} `)) return c;
    return null;
  };
  /** `m[l / 2][c + k]`: quando a posição é uma conta, a casa é a que a linha leu, se foi uma só daquela estrutura. */
  const casaLida = (nome: string): string | null => {
    const raiz = /^([\p{L}_][\p{L}\d_.]*)\[/u.exec(nome)?.[1]?.split('.');
    if (!raiz) return null;
    let v = variavel(ev.de.passo, raiz[0]);
    for (const campo of raiz.slice(1)) v = v?.ref === undefined || v.ref === null ? undefined : ev.de.passo.montao[String(v.ref)]?.campos?.[campo];
    const lidas = (ev.usa ?? []).filter((k) => k.startsWith(`peca:${v?.ref}:`) || k.startsWith(`casa:${v?.ref}:`));
    return lidas.length === 1 ? chaveEm(g!.a, lidas[0]) : null;
  };
  // de onde sai cada operando
  const doOperando = (de: Origem, nome = ''): string | null => campoEm(nome) ?? quemE(de, nome) ?? casaLida(nome);
  /** `processos[i].falta`: é o campo daquele objeto, quando ele está escrito na cena. */
  const campoEm = (nome: string): string | null => {
    const x = nome.includes('].') ? campoLido(nome, ev.de.passo) : null;
    return x && chaveEm(g!.a, `valor:${x.id}:${x.campo}`);
  };
  const usa = ev.usa && semAsPosicoes(ev.usa, ev);
  const quemE = (de: Origem, nome: string): string | null => {
    if (!de) {
      // uma letra de um texto: `palavra[i]`, `palavra[n - 1]`
      const l = /^([\p{L}_][\p{L}\d_]*)\[\s*(?:([\p{L}_][\p{L}\d_]*)\s*([+-])?\s*)?(\d+)?\s*\]$/u.exec(nome);
      // o que a linha leu do texto diz qual foi, mesmo quando o índice é uma conta: `s[i + z[i]]`
      const t = /^([\p{L}_][\p{L}\d_.]*)\[/u.exec(nome)?.[1];
      const quais = ev.para.passo.letras?.find((x) => x.nome === t)?.marcas.lidas.flatMap(([a, b]) => Array.from({ length: Math.min(4, b - a + 1) }, (_, i) => a + i));
      const lados = ev.conta ? [ev.conta.esq.nome, ev.conta.dir.nome].filter((n) => n.startsWith(`${t}[`)) : [];
      const lida = quais && quais.length <= 2 ? quais[Math.min(quais.length - 1, Math.max(0, lados.indexOf(nome)))] : undefined;
      if (lida !== undefined) return chaveEm(g!.a, `letra:${t}:${lida}`);
      if (!l) return null;
      const i = (l[2] ? Number(variavel(ev.de.passo, l[2])?.texto) : 0) + (l[3] === '-' ? -1 : 1) * Number(l[4] ?? 0);
      return chaveEm(g!.a, `letra:${l[1]}:${i}`);
    }
    if ('indice' in de) {
      for (const d of ev.de.passo.desenhos) {
        const a = d.espera ? undefined : d.apontados?.find((x) => x.nome === de.indice);
        const k = a && (chaveEm(g!.a, `num:${d.id}:${a.eixo}:${a.valor}`) ?? chaveEm(g!.a, `num:${a.eixo}:${a.valor}`));
        if (k) return k;
      }
      for (const x of ev.de.passo.letras ?? []) {
        const a = x.apontados.find((y) => y.nome === de.indice);
        const k = a && chaveEm(g!.a, `num:${x.nome}:${a.valor}`);
        if (k) return k;
      }
      return chaveEm(g!.a, `var:${de.indice}`);
    }
    if ('peca' in de) return chaveEm(g!.a, de.peca);
    if ('variavel' in de) return chaveEm(g!.a, `var:${de.variavel}`);
    if ('no' in de) return chaveEm(g!.a, `no:${de.no}`) ?? (/^[\p{L}_][\p{L}\d_]*$/u.test(nome) ? chaveEm(g!.a, `var:${nome}`) : null);
    if ('objeto' in de) return chaveEm(g!.a, `valor:${de.objeto}:${nome.replace(/^.*\./, '')}`) ?? chaveEm(g!.a, `no:${de.objeto}`);
    const [id, l, c] = de.casa;
    return arranjo.cenario === 'matriz' ? `casa:${id}:${l}:${c}` : (chaveEm(g!.a, `peca:${id}:${ev.de.pecas[id]?.[c] ?? c}`) ?? chaveEm(g!.a, `casa:${id}:${l}:${c}`));
  };
  /** As peças do acontecimento que estão na cena. */
  const pecasDo = (ks: string[] | undefined) => (ks || []).flatMap((k) => {
    const c = chaveEm(at, k);
    return c ? [at.get(c)!] : [];
  });
  /** O tamanho da letra de uma placa no alto da cena, para ela caber na largura da tela. */
  const naPlaca = (s: string, tam: number) => Math.min(tam, (tela.w / projetor(cam, tela, 0).ver(mesa).s - 84) / (Math.max(1, s.length) * 0.6));
  const texto = (s: string, p: Ponto, tam: number, mais: Partial<Ator> = {}): Ator => novo({ forma: 'texto', x: p.x, y: p.y, z: p.z, r: 0, texto: s, tam, peso: 600, camada: 90, ...mais });

  /** Traz para mais perto sem sair do lugar na tela: só cresce, e não empurra a vizinha. */
  const aproximar = (a: Ator, z: number) => {
    const k = (F + z - cam.z) / (F + a.z - cam.z);
    a.x = cam.x + (a.x - cam.x) * k;
    if (arranjo.cenario !== 'colunas') a.y = cam.y + (a.y - cam.y) * k;
    a.z = z;
  };
  /** Os nomes em volta de uma peça vêm com ela, sem ficar por trás. */
  const comNomes = (a: Ator, quanto: number) => {
    // chegar perto também afasta do meio da tela: a peça volta para cima do lugar dela, e quem vem junto anda o mesmo tanto
    const k = -quanto / (F + a.z - cam.z);
    const [dx, dy] = [(a.x - cam.x) * k, arranjo.cenario === 'colunas' ? 0 : (a.y - cam.y) * k];
    const vir = (n: Ator, z: number) => {
      if (n.z > z) [n.x, n.y] = [n.x + dx, n.y + dy];
      n.z = Math.min(n.z, z);
    };
    // os campos escritos num cartão sobem com ele, e também as casas da coleção que mora nele
    if (a.cartao) for (const n of at.values()) if (n !== a && ((n.forma === 'texto' && (n.camada === 1 || n.camada === 3)) || (n.forma === 'bloco' && n.camada === 1)) && Math.abs(n.x - a.x) < a.w / 2 && Math.abs(n.y - a.y) < a.h / 2) {
      vir(n, -quanto - 2);
      n.camada = 3.1;
    }
    const nomes = [...at.values()].filter((n) => n.camada >= 5 && n.camada < 6 && n.forma === 'texto');
    const vem = nomes.filter((n) => Math.abs(n.x - a.x) < a.w / 2 + 30 && Math.abs(n.y - a.y) < a.h / 2 + 60);
    // um nome em cima do outro: a pilha vem inteira
    for (const n of vem) for (const o of nomes) if (!vem.includes(o) && Math.abs(o.x - n.x) < 90 && Math.abs(o.y - n.y) > 8 && Math.abs(o.y - n.y) < Math.max(36, n.tam * 1.5)) vem.push(o);
    // o nome da estrutura, logo em cima da casa, sobe junto e continua à vista
    for (const [k, n] of at) if (/^(bloco|nome):/.test(k) && n.camada < 5 && n.y < a.y && a.y - a.h / 2 - n.y < 46 && a.forma === 'bloco') {
      const [e, d] = espacoDe(n);
      if (n.x - e < a.x + a.w / 2 + 14 && n.x + d > a.x - a.w / 2 - 14) vem.push(n);
    }
    for (const n of vem) vir(n, -quanto);
  };
  /** Numa grade, com outra casa ou um número logo em cima, ela sobe só um pouco: mais do que isso taparia a de cima. */
  const altura = (a: Ator) => {
    if (a.forma !== 'bloco' || a.cartao) return 42;
    const topo = a.y - a.h / 2;
    for (const [k, n] of at) {
      if (n === a || n.alfa < 0.3 || Math.abs(n.x - a.x) > (n.w + a.w) / 2 - 4) continue;
      const fundo = n.forma === 'bloco' ? n.y + n.h / 2 : /^(num|indice):/.test(k) ? n.y + n.tam * 0.5 : Infinity;
      if (fundo <= topo + 2 && fundo > topo - 13) return 15;
    }
    return 42;
  };
  /** Traz uma peça para a frente; a coluna vem sem sair do chão. */
  const trazer = (a: Ator, quanto: number) => {
    const sobe = chega(quanto);
    const alto = arranjo.cenario === 'geral' ? altura(a) : 42;
    comNomes(a, alto * sobe);
    // a mesma peça nos dois lados da conta sobe uma vez só
    const z = -(arranjo.cenario === 'matriz' || arranjo.cenario === 'geral' ? alto : 80) * sobe;
    if (a.z <= z) return;
    aproximar(a, z);
    if (arranjo.cenario === 'colunas') a.y -= (30 + a.h * 0.036) * sobe;
  };

  const c0Letras = (c: NonNullable<Acontecimento['conta']>) => [c.esq, c.dir].reduce((n, q) => n + Math.max(q.valor.length, (q.nome === q.valor ? 0 : (q.dito ?? q.nome).length) * 0.46 + 0.4), c.op.length);

  let pontoNoMeio: { em: number; p: Ponto }[] = [];

  /** Nas barras, a faixa fica por cima da mais alta que ela cobriria, já com a barra levantada. */
  const porCima = (w: number, h: number) => {
    if (arranjo.cenario !== 'colunas') return;
    const alta = Math.max(0, ...[...at.values()].map((a) => (a.alto && Math.abs(a.x - mesa.x) < w / 2 + a.w ? a.h * 1.13 + 58 : 0)));
    const teto = cam.y - cam.h / 2 + 12;
    mesa.y = Math.min(mesa.y, -alta - h / 2 - 6);
    // no telefone as variáveis ficam escritas em cima das barras: a faixa fica ao lado delas ou por cima
    const proj0 = projetor(cam, tela, 0);
    const direita = cam.x + tela.w / 2 / proj0.ver(mesa).s - w / 2 - 14;
    // a faixa está mais perto de quem olha do que o texto: os dois se medem na distância dela
    const k = proj0.ver({ x: 0, y: 0, z: 0 }).s / proj0.ver(mesa).s;
    const dela = proj0.ver({ x: 0, y: 0, z: mesa.z });
    const [emX, emY] = [(x: number) => cam.x + (x - cam.x) * k, (y: number) => (proj0.ver({ x: 0, y, z: 0 }).y - dela.y) / dela.s];
    const cobre = (a: Ator) => {
      const [e, d, t, p] = espacoDe(a);
      return emX(a.x - e) < mesa.x + w / 2 && emX(a.x + d) > mesa.x - w / 2 && emY(a.y - t) < mesa.y + h / 2 + 6 && emY(a.y + p) > mesa.y - h / 2 - 6;
    };
    const textos = [...at].filter(([k, a]) => /^(var|nome):/.test(k) && a.alfa > 0).map(([, a]) => a);
    const cobertos = textos.filter(cobre);
    if (cobertos.length) {
      const ao = Math.max(...cobertos.map((a) => emX(a.x + espacoDe(a)[1]))) + 16 + w / 2;
      const acima = Math.min(...textos.map((a) => emY(a.y - espacoDe(a)[2]))) - h / 2 - 8;
      if (ao <= direita) mesa.x = ao;
      // a caixa que a conta usa se ergue: havendo lugar, a faixa fica mais longe dela
      else if (acima - h / 2 >= teto) mesa.y = Math.max(teto + h / 2, acima - 56);
      else for (const a of cobertos) a.alfa *= 1 - parte(u, 0.1, 0.2) + parte(u, 0.9, 1);
    }
    mesa.y = Math.max(teto + h / 2, mesa.y);
  };
  /** Ao lado de uma tabela, a faixa começa depois da última coluna. */
  const beiraDaTabela = () => 16 + Math.max(...[...g!.a].map(([k, a]) => (k.startsWith('casa:') ? a.x + a.w / 2 : -Infinity)));
  const foraDaTabela = (w: number) => {
    if (arranjo.cenario === 'matriz' && !estreita) mesa.x = Math.max(mesa.x, beiraDaTabela() + w / 2);
  };
  /** Até onde a conta pode ir: a largura da tela ou, na pilha de chamadas, a do andar. */
  const larguraDaFaixa = (s: number) => (andares ? Math.min(g!.a.get(`andar:${ev.de.andares.length - 1}`)?.w ?? 520, tela.w / s) : arranjo.cenario === 'matriz' && !estreita ? cam.x + tela.w / 2 / s - 14 - beiraDaTabela() : tela.w / s);

  // a conta: os valores saem de onde moram e se encontram
  const contar = (fecho: string, positivo: boolean, voo: boolean): ReturnType<typeof contarLinhas> => {
    let c = ev.conta!;
    const escala = projetor(cam, tela, 0).ver(mesa).s;
    // quem encurta é o nome em cima do valor, e nunca os números
    const dizLetras = [c.esq, c.dir].map((q) => (q.nome === q.valor ? '' : cortar(q.nome, Math.max(10, Math.ceil(q.valor.length * 2.2)))));
    if ([c.esq, c.dir].some((q, i) => dizLetras[i] && dizLetras[i] !== q.nome) && (c0Letras(c) * 0.6 + 2.6) * 30 > larguraDaFaixa(escala) - 40) c = { ...c, esq: { ...c.esq, dito: dizLetras[0] || undefined }, dir: { ...c.dir, dito: dizLetras[1] || undefined } } as typeof c;
    let T = andares ? 56 : arranjo.cenario === 'arvore' ? 34 : arranjo.cenario === 'matriz' && estreita ? 38 : 46;
    // uma conta comprida diminui até caber na tela
    const letras = c0Letras(c) + fecho.length * (ehTexto(fecho) ? 1.08 : 0.8);
    T = Math.min(T, (larguraDaFaixa(escala) - 40) / (letras * 0.6 + 2.6));
    // nem assim ela se lê numa linha só: os dois lados e o resultado vão um embaixo do outro
    if (!andares && T * escala * (tela.aumento ?? 1) < (estreita ? 16 : 18)) return contarLinhas([{ esq: c.esq, op: c.op, dir: c.dir, fecho, bom: positivo }]);
    const tn = T * (arranjo.cenario === 'arvore' ? 0.5 : 0.42);
    // o nome de cada valor em cima dele, quando ele não é o próprio número
    const nome = (q: Operando | null) => (q && q.nome !== q.valor ? (q.dito ?? q.nome) : '');
    const larg = (s: string, n = '') => Math.max(s.length * T * 0.6, n.length * tn * 0.6 + (n ? tn * 0.5 : 0));
    const conta = fecho[0] === '=';
    const Tf = conta ? T * 1.06 : T * 0.86;
    const wf = ehTexto(fecho) ? fecho.length * Tf * 0.6 : medir(fecho, Tf, 650);
    const total = larg(c.esq.valor, nome(c.esq)) + larg(c.op) + larg(c.dir.valor, nome(c.dir)) + T * 0.9 + (fecho ? T * 0.55 + wf : 0);
    const placaW = total + T * 1.1;
    if (!andares) meiaPlaca = placaW / 2;
    const some = 1 - parte(u, 0.88, andares ? 0.94 : 0.98);
    if (!andares) {
      // a placa não sai da tela
      const meia = tela.w / 2 / projetor(cam, tela, 0).ver(mesa).s - placaW / 2 - 14;
      mesa.x = Math.max(cam.x - meia, Math.min(cam.x + meia, mesa.x));
      porCima(placaW, T * 2.2);
      foraDaTabela(placaW);
    }
    let x = mesa.x - total / 2;
    const base = mesa.y + (andares ? 0 : T * 0.3);
    const lugar = (s: string, n: string) => {
      const p = { x: x + larg(s, n) / 2, y: base, z: mesa.z };
      x += larg(s, n) + T * 0.45;
      return p;
    };
    if (!andares) soltos.push({ ...texto('', mesa, 0), forma: 'bloco', w: placaW, h: T * 2.2, r: 14, esp: 0, alfa: prender(parte(u, 0.1, 0.22)) * some, camada: 80, uso: 0 });
    [c.esq, null, c.dir].forEach((q, i) => {
      const s = q ? q.valor : c.op;
      const fim = lugar(s, nome(q));
      if (nome(q)) soltos.push(texto(nome(q), { ...fim, y: base - T * 0.86 }, tn, { alfa: parte(u, 0.2, 0.32) * some, camada: 91, peso: 500, apagado: 0.34 }));
      const t = chega(parte(u, 0.12 + i * 0.05, 0.4 + i * 0.05));
      const chave = q && doOperando(q.de, q.nome);
      let deOnde = chave ? g!.a.get(chave) : null;
      // no andar, o valor sai de onde está escrito: `n = 4`
      const escrito = andares && q?.de && 'variavel' in q.de ? g!.a.get(`texto:${ev.de.andares.length - 1}`) : null;
      if (escrito) deOnde = { ...escrito, x: escrito.x + ((escrito.texto.length - s.length) / 2) * escrito.tam * 0.6 };
      const ini = deOnde && voo && !parado ? { x: deOnde.x, y: deOnde.y - (deOnde.alto ? deOnde.h / 2 - 40 : 0), z: deOnde.z - 40 } : fim;
      soltos.push(texto(s, noMeio(ini, fim, t, deOnde && !escrito ? (i ? 74 : 26) : 0), entre(deOnde?.tam ?? T, T, t), { alfa: (deOnde ? prender(t * 6) : prender(t * 1.4)) * some, camada: 91, apagado: q ? 0 : 0.3 }));
      if (q && chave) {
        const a = at.get(chave);
        const acende = Math.min(parte(u, 0.02, 0.14), ev.segue ? 1 : 1 - parte(u, 0.86, 0.98));
        if (a) {
          a.uso = Math.max(a.uso, acende);
          a.apagado *= 1 - acende;
          if (a.forma !== 'texto' && !parado) {
            const sobe = chega(acende);
            trazer(a, acende);
            const nome = chave.startsWith('var:') ? at.get(`nome:${chave.slice(4)}`) : null;
            if (nome && nome.z > -42 * sobe) aproximar(nome, -42 * sobe);
            if (arranjo.cenario === 'colunas') a.x += (i ? -1 : 1) * 9 * chega(acende) * Math.sign((g!.a.get(doOperando(c.dir.de, c.dir.nome) || '')?.x ?? 0) - (g!.a.get(doOperando(c.esq.de, c.esq.nome) || '')?.x ?? 0));
          }
          if (a.forma !== 'texto') a.camada = Math.max(a.camada, 3);
        }
      }
    });
    if (fecho) {
      const t = parte(u, quando, quando + 0.1);
      soltos.push(texto(fecho, { x: x + T * 0.1 + wf / 2, y: base, z: mesa.z }, Tf * (parado ? 1 : entre(0.7, 1, pousa(t))), { mono: ehTexto(fecho), peso: 650, alfa: t * some, verde: positivo ? 1 : 0, camada: 92 }));
    }
    const canto = andares ? { x: mesa.x + total / 2 + 40, y: mesa.y, z: mesa.z - 2 } : { x: mesa.x + (placaW / 2) * (arranjo.cenario === 'arvore' ? 1 : -1), y: mesa.y - T * 1.1, z: mesa.z - 2 };
    pontoNoMeio = [{ em: 0.42, p: canto }, { em: 0.85, p: canto }];
    return { resultado: { x: x + T * 0.1 + wf / 2, y: base }, T, baixo: mesa.y + T * 1.1 };
  };

  /** Uma parte da linha: o que está escrito, com que largura (em letras de tamanho 1) e com que nome em cima. */
  interface Pedaco {
    s: string;
    w: number;
    q?: Operando;
    fraco?: boolean;
  }
  /**
   * As perguntas de uma condição ou as contas de uma linha, uma embaixo da outra
   * (ou lado a lado, quando sobra largura). Cada uma chega e é respondida antes da seguinte.
   */
  const contarLinhas = (ls: Linha[]) => {
    const s0 = projetor(cam, tela, 0).ver(mesa).s;
    const cabeW = larguraDaFaixa(s0) - 28;
    const larguraDoFecho = (f: string) => (ehTexto(f) ? f.length * 0.6 : medir(f, 100, 650) / 100);
    /** Quantas letras cabem numa linha sem ela ficar miúda. */
    const letrasNaLinha = Math.max(12, Math.floor(cabeW / (((estreita ? 15 : 17) / (s0 * (tela.aumento ?? 1))) * 0.6)) - 8);
    type Fila = { pedacos: Pedaco[]; l: Linha; i: number; fecha: boolean; nomes: boolean; w: number; bits?: string; nome?: string; r?: boolean };
    const filas: Fila[] = [];
    ls.forEach((l, i) => {
      const junta: Pedaco[] = [i ? l.junta : '', l.nega ? 'nao' : ''].flatMap((s) => (s ? [{ s, w: s.length * 0.6, fraco: true }] : []));
      const por = (pedacos: Pedaco[], fecha: boolean, mais: Partial<Fila> = {}) =>
        filas.push({ pedacos, l, i, fecha, nomes: pedacos.some((p) => p.q && p.q.nome !== p.q.valor), w: pedacos.reduce((n, p) => n + p.w, 0) + Math.max(0, pedacos.length - 1) * 0.4 + (fecha && l.fecho ? 0.55 + larguraDoFecho(l.fecho) * 0.92 : 0), ...mais });
      if (l.bits) {
        // os três números um embaixo do outro, cada casa de bit na mesma coluna
        const [a, b, c] = [l.esq!.valor, l.dir!.valor, l.fecho.slice(2)];
        const dez = Math.max(a.length, b.length, c.length);
        const casas = Math.max(...l.bits.map((x) => x.length));
        const nomes = [l.esq!, l.dir!].map((q) => (q.nome === q.valor ? '' : cortar(q.nome, 14)));
        const doNome = Math.max(...nomes.map((x) => x.length)) * 0.25;
        [a, b, c].forEach((v, j) => {
          const op = j === 1 ? l.op! : j === 2 ? '=' : '';
          filas.push({ pedacos: [{ s: op.padStart(2), w: 1.2, fraco: true }, { s: v.padStart(dez), w: dez * 0.6 }], l, i, fecha: false, nomes: false, w: 1.2 + 0.4 + dez * 0.6 + 0.8 + casas * 0.72 + (doNome ? 0.4 + doNome : 0), bits: l.bits![j], nome: nomes[j], r: j === 2 });
        });
        return;
      }
      if (l.op) {
        const lado = (q: Operando): Pedaco => ({ s: q.valor, q, w: Math.max(q.valor.length * 0.6, q.nome === q.valor ? 0 : Math.min((q.dito ?? q.nome).length, 24) * 0.25 + 0.2) });
        const op: Pedaco = { s: l.op, w: l.op.length * 0.6, fraco: true };
        const [a, b] = [lado(l.esq!), lado(l.dir!)];
        const [cabem, fecho] = [letrasNaLinha * 0.6, larguraDoFecho(l.fecho) * 0.92 + 0.55];
        const daJunta = junta.reduce((n, p) => n + p.w + 0.4, 0);
        // comprida demais para uma linha: o resultado desce, e, se ainda não couber, o segundo valor também
        if (daJunta + a.w + b.w + op.w + 0.8 + fecho <= cabem) por([...junta, a, op, b], true);
        else if (daJunta + a.w + b.w + op.w + 0.8 <= cabem) (por([...junta, a, op, b], false), por([], true));
        else if (b.w + op.w + 0.4 + fecho <= cabem) (por([...junta, a], false), por([op, b], true));
        else (por([...junta, a], false), por([op, b], false), por([], true));
        return;
      }
      if (l.chama) {
        const lado = (q: Operando): Pedaco => ({ s: q.valor, q, w: Math.max(q.valor.length * 0.6, q.nome === q.valor ? 0 : Math.min((q.dito ?? q.nome).length, 24) * 0.25 + 0.2) });
        const solto = (s: string): Pedaco => ({ s, w: s.length * 0.6, fraco: true });
        por([...junta, solto(`${l.chama.nome}(`), ...l.chama.args.flatMap((q, j) => (j ? [solto(','), lado(q)] : [lado(q)])), solto(')')], true);
        return;
      }
      // um nome ou uma chamada comprida quebra em vez de encolher
      const t = l.texto ?? l.esq!.valor;
      const partes: string[] = [];
      for (const x of t.length > letrasNaLinha ? (t.match(/[^.([ ]+[.([ ]?|[.([ ]/gu) ?? [t]) : [t]) {
        const u = partes[partes.length - 1];
        if (u !== undefined && u.length + x.length <= letrasNaLinha) partes[partes.length - 1] += x;
        else partes.push(x);
      }
      partes.forEach((x, j) => por([...(j ? [] : junta), { s: x, w: x.length * 0.6, q: l.texto === undefined && !j ? { ...l.esq!, valor: x } : undefined }], j === partes.length - 1));
    });
    // lado a lado ou empilhadas: o arranjo que deixa a letra maior
    // (com mais de uma linha, sobra um vão para o nome da peça que sobe não encostar nela)
    const mais = aMaisNaFaixa(ev.para, estreita);
    const cabeH = andares ? 150 : (mais ? 106 : 118) + mais;
    const juntas = filas.every((f) => !f.bits) && filas.length === ls.length;
    let melhor = { T: 0, cols: 1, wc: [] as number[], altos: [] as number[] };
    for (let cols = 1; cols <= (juntas ? filas.length : 1); cols++) {
      // uma linha com nomes em cima dos valores é mais alta
      const altos = Array.from({ length: Math.ceil(filas.length / cols) }, (_, r) => (filas.slice(r * cols, (r + 1) * cols).some((f) => f.nomes) ? 1.9 : 1.3));
      const wc = Array.from({ length: cols }, (_, c) => Math.max(...filas.filter((_, i) => i % cols === c).map((f) => f.w)));
      const W = wc.reduce((x, y) => x + y, 0) + (cols - 1) * 1.1 + 1.1;
      const T = Math.min(46, cabeW / W, cabeH / (altos.reduce((x, y) => x + y, 0) + 0.45));
      if (T > melhor.T + 0.5) melhor = { T, cols, wc, altos };
    }
    const { T, cols, wc, altos } = melhor;
    const ate = (r: number) => altos.slice(0, r).reduce((x, y) => x + y, 0);
    const W = (wc.reduce((x, y) => x + y, 0) + (cols - 1) * 1.1) * T;
    const [placaW, placaH] = [W + T * 1.1, (ate(altos.length) + 0.45) * T];
    if (!andares) {
      meiaPlaca = placaW / 2;
      const meia = Math.max(0, tela.w / 2 / s0 - placaW / 2 - 14);
      mesa.x = Math.max(cam.x - meia, Math.min(cam.x + meia, mesa.x));
      porCima(placaW, placaH);
      foraDaTabela(placaW);
    }
    // a faixa cresce para baixo: em cima dela está a barra
    const topo = arranjo.cenario === 'geral' ? mesa.y - 60 : mesa.y - placaH / 2;
    const some = 1 - parte(u, 0.88, andares ? 0.94 : 0.98);
    if (!andares) soltos.push({ ...texto('', { ...mesa, y: topo + placaH / 2 }, 0), forma: 'bloco', w: placaW, h: placaH, r: 14, esp: 0, alfa: parte(u, 0.06, 0.16) * some, camada: 80, uso: 0 });
    /** Quando a linha `i` é respondida: a última, na hora do resultado. */
    const responde = (i: number) => (ls.length === 1 ? quando : entre(0.26, quando, i / (ls.length - 1)));
    const tn = T * 0.42;
    let resultado = { x: mesa.x, y: topo + placaH / 2 };
    filas.forEach((f, k) => {
      const col = k % cols;
      const x0 = mesa.x - W / 2 + (wc.slice(0, col).reduce((a, b) => a + b, 0) + col * 1.1) * T;
      const y = topo + (ate(Math.floor(k / cols) + 1) - 0.4) * T;
      const fala = responde(f.i);
      const [t0, t1] = [Math.max(0.08, fala - 0.2), Math.max(0.2, fala - 0.06)];
      const aparece = parte(u, t0, t1) * some;
      let x = x0;
      f.pedacos.forEach((p, j) => {
        const fim = { x: x + (p.w * T) / 2, y, z: mesa.z };
        x += (p.w + 0.4) * T;
        if (f.r && j === 1) resultado = { x: fim.x, y };
        const nome = p.q && p.q.nome !== p.q.valor ? cortar(p.q.dito ?? p.q.nome, 24) : '';
        if (nome) soltos.push(texto(nome, { ...fim, y: y - T * 0.84 }, tn, { alfa: parte(u, t0 + 0.04, t1) * some, camada: 91, peso: 500, apagado: 0.34 }));
        const chave = p.q ? doOperando(p.q.de, p.q.nome) : null;
        const casa = chave ? g!.a.get(chave) : null;
        const t = chega(parte(u, t0, t1));
        const ini = casa && !parado && !andares ? { x: casa.x, y: casa.y, z: casa.z - 40 } : fim;
        soltos.push(texto(p.s, noMeio(ini, fim, t, casa ? (j ? 60 : 26) : 0), entre(casa?.tam ?? T, T, t), { alfa: f.r ? parte(u, fala, fala + 0.08) * some : casa ? prender(t * 6) * some : aparece, camada: 91, peso: p.fraco ? 500 : 600, apagado: p.fraco ? 0.3 : 0 }));
        if (chave) {
          const a = at.get(chave);
          const acende = Math.min(parte(u, t0, t0 + 0.1), 1 - parte(u, 0.86, 0.98));
          if (a) {
            a.uso = Math.max(a.uso, acende);
            a.apagado *= 1 - acende;
            if (a.forma !== 'texto' && !parado) trazer(a, acende);
            if (a.forma !== 'texto' && acende > 0) a.camada = Math.max(a.camada, 3);
          }
        }
      });
      if (f.bits !== undefined) {
        const xb = x + T * 0.4;
        const mostra = f.r ? parte(u, fala, fala + 0.08) * some : aparece;
        if (f.nome) soltos.push(texto(f.nome, { x: xb + (Math.max(...ls.map((l) => l.bits?.[0].length ?? 0)) * 0.72 + 0.4) * T, y, z: mesa.z }, tn, { anc: 'e', alfa: mostra, camada: 91, peso: 500, apagado: 0.34 }));
        [...f.bits].forEach((c, j) => soltos.push(texto(c, { x: xb + (j + 0.5) * T * 0.72, y, z: mesa.z }, T, { alfa: mostra, camada: 92, peso: c === '1' ? 700 : 400, apagado: c === '1' ? 0 : 0.55, verde: f.r && c === '1' ? 1 : 0 })));
      }
      if (f.fecha && f.l.fecho) {
        const Tf = T * 0.92;
        const t = parte(u, fala, fala + 0.08);
        resultado = { x: x + T * 0.15 + (larguraDoFecho(f.l.fecho) * Tf) / 2, y };
        soltos.push(texto(f.l.fecho, { x: x + T * 0.15 + (larguraDoFecho(f.l.fecho) * Tf) / 2, y, z: mesa.z }, Tf * (parado ? 1 : entre(0.7, 1, pousa(t))), { mono: ehTexto(f.l.fecho), peso: 650, alfa: t * some, verde: f.l.bom ? 1 : 0, camada: 92 }));
      }
    });
    const canto = { x: mesa.x - placaW / 2, y: topo, z: mesa.z - 2 };
    if (!andares) pontoNoMeio = [{ em: 0.3, p: canto }, { em: 0.85, p: canto }];
    // uma conta de duas linhas usa o lugar das variáveis do cartão
    else if (placaH > 112) for (const [k, a] of at) if (/^(nome|var):[^:]+$/.test(k) && Math.abs(a.y - mesa.y) < 110 && Math.abs(a.x - mesa.x) < 330) a.alfa *= 1 - Math.min(parte(u, 0.02, 0.08), 1 - parte(u, 0.95, 1));
    return { resultado, T, baixo: topo + placaH };
  };
  /** O que está escrito no andar dá lugar à conta enquanto ela aparece. */
  const esconderDoAndar = () => {
    const t = at.get(`texto:${ev.de.andares.length - 1}`);
    if (andares && t) t.alfa *= 1 - Math.min(parte(u, 0.02, 0.08), 1 - parte(u, 0.95, 1));
  };

  const d = ev.de.andares.length - 1;
  if (ev.tipo === 'compara') {
    const sim = ev.conta!.valor === 'verdadeiro';
    contar(sim ? 'Sim' : 'Não', sim, true);
    esconderDoAndar();
    // `linha == coluna`: a casa das duas; de outra comparação qualquer não sai casa nenhuma
    const eixoDe = (de: Origem) => (de && 'indice' in de ? ev.de.passo.desenhos.flatMap((x) => x.apontados ?? []).find((x) => x.nome === de.indice)?.eixo : undefined);
    if (arranjo.cenario === 'matriz' && sim && eixoDe(ev.conta!.esq.de) === 0 && eixoDe(ev.conta!.dir.de) === 1) {
      const [i, j] = [ev.conta!.esq, ev.conta!.dir].map((x) => Number(x.valor));
      const casa = [...at.keys()].find((k) => k.startsWith('casa:') && k.endsWith(`:${i}:${j}`));
      if (casa) at.get(casa)!.uso = Math.max(at.get(casa)!.uso, 0.9 * parte(u, quando, quando + 0.1));
    }
    if (arranjo.cenario === 'colunas') chegarPerto({ x: mesa.x, y: mesa.y + 160, z: 0 }, anda(Math.min(parte(u, 0, 0.3), 1 - parte(u, 0.85, 1))), 0.05);
  }

  if (ev.tipo === 'decide') {
    contarLinhas(ev.linhas!);
    esconderDoAndar();
  }

  // o que a linha leu, sem conta nenhuma, só acende
  if (usa?.length && ev.tipo !== 'conta' && ev.tipo !== 'compara' && !parado)
    for (const a of pecasDo(usa)) {
      const acende = Math.min(parte(u, 0.02, 0.16), 1 - parte(u, 0.7, 0.92));
      a.uso = Math.max(a.uso, acende);
      const alto = Math.min(30, arranjo.cenario === 'geral' ? altura(a) : 30);
      if (a.forma !== 'texto') comNomes(a, alto * chega(acende));
      aproximar(a, a.z - alto * chega(acende));
    }
  else if (usa?.length && ev.conta && !parado) {
    // numa conta, as outras casas que a linha leu acendem sem sair do lugar
    const nela = new Set([ev.conta.esq, ev.conta.dir].map((q) => doOperando(q.de, q.nome)));
    const acende = Math.min(parte(u, 0.02, 0.16), 1 - parte(u, 0.86, 0.98));
    for (const k of usa) if (!nela.has(k) && at.has(k)) at.get(k)!.uso = Math.max(at.get(k)!.uso, acende * 0.6);
  } else if (usa?.length && parado) for (const a of pecasDo(usa)) a.uso = 1 - parte(u, 0.9, 1);

  // de um `para x em v`: o valor sai da casa e vai para a variável
  if (ev.tipo === 'indice' && ev.usa?.length === 1 && ev.alvo?.variavel && !parado) {
    const [de, para] = [pecasDo(ev.usa)[0], g.b.get(`var:${ev.alvo.variavel}`)];
    const caixa = at.get(`var:${ev.alvo.variavel}`);
    if (de && para) {
      const t = anda(parte(u, 0.16, 0.62));
      if (t > 0 && t < 1) soltos.push(texto(para.texto, noMeio(de, para, t, 40), entre(de.tam, para.tam, t), { verde: 1, camada: 95 }));
      if (caixa) {
        caixa.alfa = Math.max(g.a.has(`var:${ev.alvo.variavel}`) ? 1 : 0, parte(u, 0.3, 0.5));
        if (u < 0.6) caixa.texto = g.a.get(`var:${ev.alvo.variavel}`)?.texto ?? '';
        else caixa.texto = para.texto;
        caixa.verde = parte(u, 0.6, 0.66) * (1 - parte(u, 0.86, 1));
      }
    }
  }

  if (ev.tipo === 'muda' || ev.tipo === 'nasce' || ev.tipo === 'cria')
    for (const a of pecasDo(ev.alvo?.pecas)) {
      const t = Math.min(parte(u, 0.25, 0.4), 1 - parte(u, 0.8, 1));
      if (a.forma === 'aresta' || a.forma === 'texto' || a.w) a.verde = Math.max(a.verde, ev.tipo === 'muda' ? t : 0);
    }

  if (ev.tipo === 'permuta') {
    const [x, y] = pecasDo(ev.alvo?.pecas);
    const t = Math.sin(Math.PI * v);
    if (x && y) {
      // uma passa na frente e a outra por trás
      if (!parado) {
        x.z -= 110 * t;
        x.y -= (arranjo.cenario === 'colunas' ? 90 : 64) * t;
        y.z += 40 * t;
        y.y += (arranjo.cenario === 'colunas' ? 0 : 40) * t;
      }
      x.camada = 4;
      x.uso = Math.min(parte(u, 0, 0.12), 1 - parte(u, 0.84, 1));
      y.verde = x.uso;
    }
  }

  if (ev.tipo === 'conta') {
    const r = ev.linhas ? contarLinhas(ev.linhas) : contar(`= ${ev.conta!.valor}`, true, true);
    esconderDoAndar();
    const chave = doOperando(ev.conta!.dir.de, ev.conta!.dir.nome);
    const casa = chave ? g.a.get(chave) : null;
    const doAlvo = ev.alvo?.variavel ? [`var:${ev.alvo.variavel}`] : ev.alvo?.pecas || [];
    const chaveAlvo = doAlvo.map((k) => notaDoCampo(g!.b, k) ?? chaveEm(g!.b, k)).find(Boolean) ?? null;
    // a caixa que já existe só se ajeita depois de o valor pousar: ele voa para onde ela está agora
    const cenaDoVoo = chaveAlvo && !nova && g.a.has(chaveAlvo) ? g.a : g.b;
    const caixa = chaveAlvo ? { ...cenaDoVoo.get(chaveAlvo)!, texto: g.b.get(chaveAlvo)!.texto } : undefined;
    if (casa) {
      chegarPerto(casa, anda(Math.min(parte(u, 0, 0.25), 1 - parte(u, 0.6, 1))), 0.16);
      // no fim do gesto, o índice que andou já saiu da casa antiga
      const c = at.get(chave!);
      if (c && (arranjo.cenario === 'matriz' || arranjo.cenario === 'colunas')) c.usado = Math.max(c.usado, parte(u, 0.4, 0.6));
      // duas casas na mesma conta, `minimo(v[a], v[b])`: as duas ficam acesas até o resultado
      const outra = doOperando(ev.conta!.esq.de, ev.conta!.esq.nome);
      if (c && !(outra && outra !== chave && /^(peca|casa|cena|par):/.test(outra))) c.uso *= 1 - parte(u, 0.45, 0.62);
    }
    if (caixa) {
      const t = anda(parte(u, 0.7, 0.86));
      const ini = { ...r.resultado, z: mesa.z };
      // em `perto = 0.67`, escrito sem caixa, o valor chega no lugar dele, depois do nome
      const chega = caixa.forma === 'texto' && caixa.anc === 'e' ? { ...caixa, x: caixa.x + (caixa.texto.length - ev.conta!.valor.length / 2) * caixa.tam * 0.6 } : caixa;
      const vai = (g!.vai ??= caminhoLivre(ini, chega, ev.conta!.valor.length * Math.min(27, caixa.tam) * 0.32, caixa, cenaDoVoo, chaveAlvo!, ev.alvo?.variavel, r.baixo));
      if (t > 0 && t < 1 && !parado) soltos.push(texto(ev.conta!.valor, vai(t), t < 0.8 ? entre(r.T, Math.min(27, caixa.tam), Math.min(1, t * 3)) : entre(Math.min(27, caixa.tam), caixa.tam, (t - 0.8) * 5), { verde: 1, camada: 95, alfa: t < 0.85 ? vai(t).alfa : Math.max(vai(t).alfa, (t - 0.85) * 7) }));
      // o destino tem nome o tempo todo: ele só clareia no instante em que o valor passa por cima
      const nome = ev.alvo?.variavel ? at.get(`nome:${ev.alvo.variavel}`) : undefined;
      if (nome && t > 0 && t < 1 && !parado) {
        if (!g.a.has(`nome:${ev.alvo!.variavel}`)) nome.alfa = Math.max(nome.alfa, parte(u, 0.6, 0.72));
        const p = vai(t);
        const longe = Math.max(Math.abs(p.x - nome.x) - (ev.conta!.valor.length * caixa.tam + nome.texto.length * nome.tam) * 0.3, Math.abs(p.y - nome.y) - (caixa.tam + nome.tam) * 0.36);
        nome.alfa *= 0.15 + 0.85 * prender((longe - 4) / 6);
      }
      const b = at.get(chaveAlvo!);
      if (b) {
        const antes = g.a.get(chaveAlvo!)?.texto;
        // o valor de um campo que o nó não mostra nunca entra no lugar do nome dele
        const semLugar = !!campoDoAlvo && /^cena:\d+:o\d+$/.test(chaveAlvo!) && caixa.forma !== 'texto' && semAspas(antes ?? '') !== semAspas(ev.alvo?.era ?? '');
        b.texto = u >= 0.85 || semLugar ? caixa.texto : b.forma === 'texto' ? (antes ?? '') : (ev.alvo?.era ?? '');
        // o valor velho sai de baixo do novo quando os dois se encostam
        if (t > 0 && t < 1 && !parado && b.forma !== 'texto' && !semLugar && Math.abs(vai(t).y - b.y) < b.tam * 1.6 && Math.abs(vai(t).x - b.x) < (b.w + ev.conta!.valor.length * b.tam * 0.6) / 2) b.texto = '';
        if (!g.a.has(chaveAlvo!)) b.alfa = parte(u, 0.6, 0.72);
        b.verde = parte(u, 0.83, 0.87) * (1 - 0.85 * parte(u, 0.93, 1));
        if (chaveAlvo !== chave) b.uso *= 1 - parte(u, 0.4, 0.5);
      }
      const parada = pontoNoMeio[0]?.p ?? caixa;
      pontoNoMeio = [{ em: 0.14, p: casa ? { ...casa, y: casa.y - casa.h / 2 } : caixa }, { em: 0.42, p: parada }, { em: 0.7, p: parada }, { em: 0.86, p: { x: caixa.x - caixa.w / 2 - 4, y: caixa.y - caixa.h / 2 + 14, z: -30 } }];
    }
  }

  if (ev.tipo === 'guarda' || ev.tipo === 'indice') {
    const guardou = ev.tipo !== 'guarda' ? [] : ev.alvo?.variavel ? [at.get(`var:${ev.alvo.variavel}`)] : pecasDo(ev.alvo?.pecas);
    for (const b of guardou) if (b) b.verde = parte(u, 0.3, 0.45) * (1 - parte(u, 0.7, 1));
  }

  if (ev.tipo === 'cria') {
    const cam0 = projetor(cam, tela, arranjo.vies, o.olhar);
    const casas = [...at.entries()].filter(([k]) => /^(casa|peca):/.test(k));
    const doCodigo = cam0.voltar(tela.w / 2, tela.h - tela.base + 24, 0);
    casas.forEach(([, a], i) => {
      const t = anda(parte(u, 0.04 + (i / casas.length) * 0.4, 0.42 + (i / casas.length) * 0.4));
      const de = o.origens?.[i] ? cam0.voltar(o.origens[i][0], o.origens[i][1], 0) : doCodigo;
      const para = { x: a.x, y: a.y - (a.alto ? a.h / 2 - 40 : 0), z: a.z };
      a.alfa = parado ? parte(u, 0, 0.3) : parte(t, 0.72, 1);
      if (a.alto && !parado) {
        a.y += (a.h * (1 - pousa(parte(t, 0.6, 1)))) / 2;
        a.h *= Math.max(0.05, pousa(parte(t, 0.6, 1)));
      }
      if (t < 1 && !parado) {
        soltos.push(texto(a.texto, noMeio(de, para, t, 60), entre(16 / cam0.zoom, a.tam, t), { alfa: parte(u, 0, 0.06), camada: 60 }));
        a.texto = '';
      }
    });
  }

  if (ev.tipo === 'nasce') {
    const n = pecasDo([`no:${ev.alvo?.objeto}`])[0];
    if (n && !parado) {
      const t = parte(u, 0.05, 0.6);
      n.alfa = parte(t, 0, 0.35);
      n.y -= 46 * (1 - pousa(t));
      n.z -= 160 * (1 - chega(t));
    }
    if (n) {
      n.uso = 1 - parte(u, 0.6, 1);
      pontoNoMeio = [{ em: 0.5, p: { x: n.x, y: n.y - n.h / 2 - 16, z: -20 } }];
    }
  }

  if (ev.tipo === 'troca') {
    const t = ev.para.troca || ev.de.troca!;
    // branco: a que saiu do lugar; verde: a que está sendo escrita no lugar novo
    // na árvore sem o vetor, o valor novo de uma posição pode ser outro nó: vale o que está nela depois
    const noDepois = (c: number) => at.get(apelidos.get(g.b)?.get(`peca:${t.id}:${ev.para.pecas[t.id]?.[c] ?? c}`) ?? '');
    const [p, q] = [t.p, t.q].map((c) => at.get(chaveEm(at, `peca:${t.id}:${ev.de.pecas[t.id]?.[c] ?? c}`) ?? '') ?? noDepois(c));
    if (!p || !q) {
      // uma das casas está fora da parte visível de um vetor enorme
    } else if (!ev.de.troca) {
      const solta = 1 - anda(parte(u, 0, 0.4));
      p.uso = 1;
      q.uso = 1 - parte(u, 0, 0.3);
      if (!parado) for (const a of [p, q]) trazer(a, solta);
    } else if (ev.de.troca.fase === 1) {
      // com o vetor em casas nada sai do lugar: quem acende é a casa que recebe o valor
      const [de, para] = [t.q, t.p].map((c) => `peca:${t.id}:${ev.de.pecas[t.id]?.[c] ?? c}`);
      const anda = Math.abs((g.a.get(de)?.x ?? 0) - (g.b.get(de)?.x ?? 0)) > 1;
      (anda ? q : (at.get(para) ?? noDepois(t.p) ?? q)).verde = Math.min(parte(u, 0, 0.12), 1 - parte(u, 0.88, 1));
    } else {
      p.uso = 1 - parte(u, 0, 0.3);
      (at.has(`peca:${t.id}:${ev.de.pecas[t.id]?.[t.p] ?? t.p}`) ? p : (noDepois(t.q) ?? p)).verde = Math.min(parte(u, 0, 0.3), 1 - parte(u, 0.82, 1));
    }
  }

  if (ev.tipo === 'chama' && andares) {
    const de = g.a.get(`texto:${d}`)!;
    const andar = ev.para.andares[d];
    const chamada = ev.para.andares[d + 1].titulo;
    const tit = g.b.get(`titulo:${d + 1}`)!;
    const cimaV = at.get(`texto:${d}`)!;
    const cheio = andar.texto.replace(VAO, chamada);
    const larguraDoAndar = g.a.get(`andar:${d}`)!.w - 60;
    // a conta aparece inteira, com a chamada dentro; depois a chamada desce, e o andar encolhe
    const T = entre(Math.min(58, larguraDoAndar / (Math.max(1, cheio.length) * 0.6)), g.b.get(`texto:${d}`)!.tam, v);
    const cx = T * 0.6;
    const i = andar.texto.indexOf(VAO);
    const aparece = parte(u, 0.06, 0.13);
    const vai = anda(parte(u, 0.32, 0.8));
    const abre = anda(parte(u, 0.4, 0.75));
    cimaV.alfa = aparece >= 1 ? 0 : 1 - parte(u, 0, 0.05);
    cimaV.texto = de.texto;
    const pre = andar.texto.slice(0, i);
    const pos = andar.texto.slice(i + 1);
    const [ax, ay, z] = [cimaV.x, cimaV.y, cimaV.z];
    const larguraVao = entre(chamada.length, LARGURA_DO_VAO, abre) * cx;
    const xa = ax - (pre.length * cx + larguraVao + pos.length * cx) / 2;
    if (pre) soltos.push(texto(pre, { x: xa, y: ay, z }, T, { anc: 'e', alfa: aparece, camada: d + 0.3, apagado: 0.2 * v }));
    if (pos) soltos.push(texto(pos, { x: xa + pre.length * cx + larguraVao, y: ay, z }, T, { anc: 'e', alfa: aparece, camada: d + 0.3, apagado: 0.2 * v }));
    const xv = xa + pre.length * cx + larguraVao / 2;
    soltos.push({ ...texto('', { x: xv, y: ay - T * 0.02, z }, 0), forma: 'bloco', w: T * 0.92, h: T * 0.92, r: 4, oco: 1, alfa: abre, camada: d + 0.3 });
    const ini = { x: xv, y: ay, z };
    const fim = { x: tit.x + (chamada.length * tit.tam * 0.6) / 2, y: tit.y, z: tit.z };
    const p = parado ? (vai < 0.5 ? ini : fim) : noMeio(ini, fim, vai);
    if (vai < 1) soltos.push(texto(chamada, p, entre(T, tit.tam, vai), { alfa: aparece, camada: 70, verde: 0.9 * Math.min(1, aparece) * (1 - parte(u, 0.7, 0.8)) }));
    const tn = at.get(`titulo:${d + 1}`);
    if (tn) tn.alfa = vai >= 1 ? 1 : 0;
    const xn = at.get(`texto:${d + 1}`);
    if (xn) xn.alfa = parte(u, 0.78, 0.9);
    pontoNoMeio = [{ em: 0.3, p: { x: xv, y: ay - T * 0.8, z: z - 4 } }];
  }
  // o vão de cada andar que espera
  if (andares) {
    for (const [k, a] of at) {
      if (!k.startsWith('texto:') || !a.texto.includes(VAO)) continue;
      const cx = a.tam * 0.6;
      const [pre, pos] = a.texto.split(VAO);
      const x0 = a.x - ((pre.length + LARGURA_DO_VAO + pos.length) * cx) / 2;
      const x = x0 + (pre.length + LARGURA_DO_VAO / 2) * cx;
      soltos.push({ ...a, texto: pre, x: x0, anc: 'e' }, { ...a, texto: pos, x: x + (LARGURA_DO_VAO / 2) * cx, anc: 'e' });
      soltos.push({ ...texto('', { x, y: a.y - a.tam * 0.02, z: a.z }, 0), forma: 'bloco', w: a.tam * 0.86, h: a.tam * 0.86, r: 4, oco: 1, alfa: a.alfa, apagado: a.apagado, camada: a.camada });
      a.alfa = 0;
    }
  }

  if (ev.tipo === 'devolve') {
    const s = ev.valor ?? '';
    if (andares) {
      const t = at.get(`texto:${d}`)!;
      t.verde = parte(u, 0.35, 0.5);
      if (!parado) t.tam *= entre(0.8, 1, pousa(parte(u, 0.35, 0.6)));
    } else {
      const bom = s === 'verdadeiro';
      const T = naPlaca(s, 36);
      const a = parte(u, 0.1, 0.25);
      soltos.push({ ...texto('', mesa, 0), forma: 'bloco', w: s.length * T * 0.6 + 44, h: 68, r: 14, alfa: a, verde: bom ? 1 : 0, camada: 80 });
      soltos.push(texto(s, mesa, T, { alfa: a, camada: 91, ...(bom ? { verde: 2 } : {}) }));
    }
  }

  // na árvore e no grafo, o nome e o valor que vão em diagonal somem na saída e voltam na chegada, para não passar por cima dos outros
  if (ev.tipo === 'anda' && !andares && !parado)
    for (const [k, x] of at) {
      const [antes, depois] = [g.a, g.b].map((m) => m.get(k));
      if (!/^(nome|var|indice):/.test(k) || !antes || !depois || Math.abs(antes.x - depois.x) < 30 || Math.abs(antes.y - depois.y) < 30) continue;
      x.alfa *= prender((Math.abs(2 * v - 1) - 0.8) / 0.2);
    }

  // outra chamada da mesma função: os valores da anterior saem, e os desta entram
  if (ev.tipo === 'chama' && !andares && !parado)
    for (const x of ev.para.passo.quadros[ev.para.passo.quadros.length - 1]?.variaveis ?? []) {
      const [b, antes, depois] = [at, g.a, g.b].map((m) => m.get(`var:${x.nome}`));
      if (!b || !antes || !depois || antes.texto === depois.texto) continue;
      b.alfa *= Math.abs(1 - 2 * v);
      b.y += v < 0.5 ? 70 * v : -70 * (1 - v);
    }

  // quem foi chamado, em cima, antes de ir para a linha das chamadas
  if (ev.tipo === 'chama' && !andares && arranjo.cenario === 'geral') {
    const s = cortarChamada(ev.para.andares[ev.para.andares.length - 1]?.titulo ?? '', tela.w < 700 ? 26 : 44);
    const T = naPlaca(s, tela.w < 700 ? 30 : 36);
    const a = parte(u, 0.06, 0.2) * (1 - parte(u, 0.8, 0.94));
    const p = { ...mesa, y: mesa.y - (parado ? 0 : 46 * anda(parte(u, 0.72, 0.94))) };
    soltos.push({ ...texto('', p, 0), forma: 'bloco', w: s.length * T * 0.6 + 44, h: 68, r: 14, alfa: a, camada: 80 });
    soltos.push(texto(s, p, T, { alfa: a, camada: 91 }));
  }

  if (ev.tipo === 'volta' && andares) {
    // o valor sobe para o vão da conta que esperava
    const saiu = g.a.get(`texto:${d}`)!;
    const cima = g.a.get(`texto:${d - 1}`)!;
    const molde = ev.de.andares[d - 1].texto;
    const valor = ev.valor ?? '';
    const c = at.get(`texto:${d - 1}`)!;
    const i = molde.indexOf(VAO);
    const cheio = molde.replace(VAO, valor);
    // `resto = 6` acabou de ser escrito no meio do cartão: só depois ele desce para junto das outras
    const chegou = /^([\p{L}_][\p{L}\d_]*) = \u25a2$/u.exec(molde)?.[1];
    for (const k of chegou ? [`nome:${chegou}`, `var:${chegou}`] : []) if (at.has(k)) at.get(k)!.alfa *= parte(u, 0.92, 1);
    // o andar de cima abre enquanto o valor sobe
    const T = entre(cima.tam, Math.min(58, (g.b.get(`andar:${d - 1}`)!.w - 60) / (Math.max(1, cheio.length) * 0.6)), v);
    const cx = T * 0.6;
    const [ax, ay, az] = [c.x, c.y, c.z];
    const sobe = anda(parte(u, 0.02, 0.46));
    const tem = i >= 0 && !!valor;
    const vaoW = entre(LARGURA_DO_VAO, valor.length, parte(u, 0.36, 0.48)) * cx;
    const W = i < 0 ? 0 : (molde.length - 1) * cx + vaoW;
    const xa = ax - W / 2;
    const vira = parte(u, quando + 0.04, quando + 0.12);
    const resultado = ev.conta && tem ? ev.conta.valor : null;
    const some = resultado === null ? 1 : 1 - parte(u, quando, quando + 0.04);
    const brilho = 1 - v;
    if (tem) {
      soltos.push(texto(molde.slice(0, i), { x: xa, y: ay, z: az }, T, { anc: 'e', alfa: some, camada: d - 0.7, apagado: 0.2 * brilho }));
      if (molde.slice(i + 1)) soltos.push(texto(molde.slice(i + 1), { x: xa + i * cx + vaoW, y: ay, z: az }, T, { anc: 'e', alfa: some, camada: d - 0.7, apagado: 0.2 * brilho }));
      const alvo = { x: xa + i * cx + vaoW / 2, y: ay, z: az };
      if (sobe < 1) soltos.push({ ...texto('', { ...alvo, y: alvo.y - T * 0.02 }, 0), forma: 'bloco', w: T * 0.86, h: T * 0.86, r: 4, oco: 1, alfa: 1 - parte(u, 0.36, 0.46), apagado: 0.2, camada: d - 0.7 });
      soltos.push(texto(valor, parado ? (sobe < 0.5 ? saiu : alvo) : noMeio(saiu, alvo, sobe), entre(saiu.tam, T, sobe), { alfa: some, verde: 1 - parte(u, 0.5, 0.58), camada: 70 }));
      c.alfa = resultado === null ? parte(u, 0.98, 1) : vira;
      if (resultado !== null) {
        c.texto = g.b.get(`texto:${d - 1}`)?.texto || resultado;
        c.verde = 1;
        if (!parado) c.tam = c.tam * entre(0.75, 1, pousa(vira));
      } else {
        c.texto = g.b.get(`texto:${d - 1}`)!.texto;
        if (c.alfa > 0) for (const s of soltos) if (s.camada === 70 || s.camada === d - 0.7) s.alfa *= 1 - c.alfa;
      }
    } else c.texto = g.b.get(`texto:${d - 1}`)?.texto ?? '';
    // o andar que terminou cai
    for (const k of [`andar:${d}`, `titulo:${d}`]) {
      const a = at.get(k);
      if (a && !parado) a.y += 120 * v;
    }
    const t = at.get(`texto:${d}`);
    if (t) t.alfa = 0;
    // ao lado do que foi escrito ou, se ele ocupa o cartão todo, no canto de cima
    const meio = g.b.get(`andar:${d - 1}`)!;
    const p = W / 2 + 44 <= meio.w / 2 - 24 ? { x: W / 2 + 44, y: ay, z: az - 4 } : { x: meio.x + meio.w / 2 - 30, y: meio.y - meio.h / 2 + 32, z: az - 4 };
    pontoNoMeio = [{ em: 0.46, p }, { em: 0.8, p }];
  }

  // fora dos andares, o que a chamada devolveu vai para a linha da saída
  if (ev.tipo === 'volta' && !andares && ev.conta) contar(`= ${ev.conta.valor}`, true, true);
  else if (ev.tipo === 'volta' && !andares && ev.valor !== undefined) {
    const s = ev.valor;
    const T = naPlaca(s, 36);
    const t = anda(parte(u, 0.1, 0.6));
    const fim = { x: 0, y: g.cb.y + g.cb.h / 2 - 60, z: 0 };
    const p = parado ? mesa : noMeio(mesa, fim, t);
    const bom = s === 'verdadeiro';
    const alfa = 1 - parte(u, 0.62, 0.8);
    soltos.push({ ...texto('', p, 0), forma: 'bloco', w: s.length * T * 0.6 + 44, h: 68, r: 14, alfa, verde: bom ? 1 : 0, camada: 80 });
    soltos.push(texto(s, p, T, { alfa, camada: 91, ...(bom ? { verde: 2 } : {}) }));
  }

  if (ev.tipo === 'fim') for (const [k, a] of at) if (k.startsWith('devolvid')) a.alfa *= parte(u, 0.42, 0.6);

  if (ev.tipo === 'escreve') {
    const n = ev.para.saida.trimEnd().split('\n').length;
    const a = [...at.entries()].filter(([k]) => k.startsWith('saida:')).slice(-1)[0]?.[1];
    if (a && n) {
      const cheio = [...g.b.entries()].filter(([k]) => k.startsWith('saida:')).slice(-1)[0][1];
      a.alfa = 1;
      a.verde = 1 - parte(u, 0.8, 1);
      a.texto = parado ? cheio.texto : cheio.texto.slice(0, Math.ceil(cheio.texto.length * parte(u, 0.12, 0.6)));
      if (cheio.anc === 'c') {
        a.x = cheio.x - (cheio.texto.length * cheio.tam * 0.6) / 2;
        a.anc = 'e';
      }
    }
  }

  if (ev.tipo === 'escreve' && arranjo.cenario === 'geral' && ![...g.b.keys()].some((k) => k.startsWith('saida:'))) {
    const s = cortar(ev.para.saida.slice(ev.de.saida.length).trim().split('\n').pop() ?? '', tela.w < 700 ? 34 : 70);
    const T = naPlaca(s, 30);
    const a = parte(u, 0.05, 0.16) * (1 - parte(u, 0.9, 1));
    const w = s.length * T * 0.6;
    if (s) {
      soltos.push({ ...texto('', mesa, 0), forma: 'moldura', abre: '', w: w + 48, h: 66, alfa: a * 0.7, camada: 80 });
      soltos.push(texto(parado ? s : s.slice(0, Math.ceil(s.length * parte(u, 0.12, 0.5))), { ...mesa, x: mesa.x - w / 2 }, T, { anc: 'e', alfa: a, camada: 91, peso: 500 }));
    }
  }

  // a árvore que mora num vetor mostra as mesmas marcas que ele, no mesmo instante
  for (const [no, casa] of nosDasCasas(ev.para.passo, ev.para.pecas)) {
    const [a, b] = [at.get(no), at.get(casa)];
    if (a && b) [a.uso, a.verde, a.usado] = [b.uso, b.verde, b.usado];
  }
  // e o objeto que está em duas estruturas acende nas duas
  for (const chaves of pecasDoMesmo(ev.para.passo)) {
    const xs = chaves.flatMap((k) => at.get(k) ?? []);
    const [uso, verde] = [Math.max(0, ...xs.map((a) => a.uso)), Math.max(0, ...xs.map((a) => a.verde))];
    for (const a of xs) [a.uso, a.verde] = [uso, verde];
  }
  // o campo em uso, no cartão ou na tabela, acende como uma casa
  for (const [k, a] of at) if (a.uso > 0 && a.forma === 'texto' && k.startsWith('valor:')) a.tapa = 2;

  // projeção e desenho
  const proj = projetor(cam, tela, arranjo.vies, parado ? undefined : o.olhar);
  const tracos: Traco[] = [];
  // o que voa e o que a faixa mostra ficam sempre inteiros na tela
  for (const a of soltos) {
    if (a.camada < 60 || a.anc !== 'c' || a.alfa < 0.01) continue;
    const p = proj.ver(a);
    const meia = ((a.forma === 'texto' ? (a.mono ? a.texto.length * a.tam * 0.6 : medir(a.texto, a.tam, a.peso)) : a.w) * p.s) / 2;
    if (!meia || meia * 2 > tela.w - 12) continue;
    a.x += (Math.max(0, 6 + meia - p.x) - Math.max(0, p.x + meia - (tela.w - 6))) / p.s;
  }
  const todos = [...at.values(), ...soltos].sort((a, b) => a.camada - b.camada || b.z - a.z);
  // quando a cena passa por baixo da faixa da conta, um fundo separa as duas
  const passeia = g.ca.passeia || g.cb.passeia;
  let faixa = passeia ? 0 : 1;
  // até onde essa faixa e a de cima cobrem a cena
  const daFaixa = passeia ? Math.max(0, ...todos.filter((x) => x.camada >= 80).map((x) => x.alfa)) : 0;
  const teto = Math.max(tela.topo + 14, entre(0, proj.ver({ x: cam.x, y: mesa.y + 74, z: 0 }).y + 28, prender(daFaixa * 3)));
  let tapam: Tapa[] | undefined;
  for (const a of todos) {
    if (!faixa && a.camada >= 80) {
      const alfa = 0.92 * Math.max(...todos.filter((x) => x.camada >= 80).map((x) => x.alfa));
      const y = proj.ver({ x: cam.x, y: mesa.y + 74, z: 0 }).y;
      tracos.push({ o: 'ret', x: 0, y: 0, w: tela.w, h: y, r: 0, c: tema.fundo, a: alfa });
      for (let i = 0; i < 6; i++) tracos.push({ o: 'ret', x: 0, y: y + i * 4, w: tela.w, h: 4, r: 0, c: tema.fundo, a: alfa * (1 - (i + 1) / 7) });
      faixa = 1;
    }
    // quando a câmera passeia por uma cena grande, o nome que ficaria cortado na beira some
    if (passeia && a.forma === 'texto') a.alfa *= naBeira(a, proj.ver(a), tela, teto);
    if (a.alfa > 0.004) desenhar(a, proj, tema, arranjo.vies, tracos, tela, passeia ? teto : 0, a.seta > 0 || a.setaInicio > 0 ? (tapam ??= quemTapa(todos, proj)) : undefined);
  }

  // o ponto verde: onde o programa está
  const trilha = [{ em: 0, p: arranjo.ponto(ev.de) }, ...pontoNoMeio, { em: Math.max(m1, 0.9), p: arranjo.ponto(ev.para) }];
  const lugar = (x: number) => {
    for (let i = 1; i < trilha.length; i++) {
      if (x > trilha[i].em && i < trilha.length - 1) continue;
      const [p, q] = [trilha[i - 1], trilha[i]];
      const longe = Math.hypot(q.p.x - p.p.x, q.p.y - p.p.y);
      return proj.ver(noMeio(p.p, q.p, anda(parte(x, p.em, q.em)), Math.min(46, longe * 0.22)));
    }
    return proj.ver(trilha[0].p);
  };
  if (ev.tipo !== 'fim' || u < 0.4) {
    const p = lugar(parado ? (u < 0.5 ? 0 : 1) : u);
    const q = lugar(Math.max(0, u - 28 / ev.dura));
    const [dx, dy] = parado ? [0, 0] : [p.x - q.x, p.y - q.y];
    const estica = 1 + Math.min(0.35, Math.hypot(dx, dy) / 60);
    const r = Math.max(5.5, 10 * p.s);
    tracos.push({ o: 'eli', x: p.x, y: p.y, rx: r * estica, ry: r / estica, g: Math.atan2(dy, dx), c: tema.verde, a: ev.tipo === 'fim' ? 1 - u / 0.4 : 1 });
  }

  if (!o.semLegenda) legenda(ev, u, quando, linhaDoCodigo, o, tracos);
  if (arranjo.trilha && !o.semLegenda) trilhaDeChamadas(ev, v, o, tracos);
  return tracos;
}

/** Em cima: as chamadas abertas, da primeira até a que está rodando. */
function trilhaDeChamadas(ev: Acontecimento, v: number, o: Opcoes, saida: Traco[]) {
  if (ev.de.andares.length < 2 && ev.para.andares.length < 2) return;
  const { tela, tema } = o;
  const tam = tela.w < 700 ? 14 : 17;
  const cw = tam * 0.6;
  const dispor = (as: Acontecimento['de']['andares']) => {
    const ts = as.slice(1).map((a) => cortarChamada(a.titulo, tela.w < 700 ? 30 : 46));
    const larg = tela.w - 40;
    const escondidas = (n: number) => `mais ${n} ${n === 1 ? 'chamada' : 'chamadas'}`;
    // o lugar de dizer quantas ficaram de fora
    const aviso = ts.length > 1 ? (escondidas(ts.length - 1).length + 3) * cw : 0;
    // a de agora aparece sempre, nem que seja cortada
    if (ts.length) ts[ts.length - 1] = cortarChamada(ts[ts.length - 1], Math.max(12, Math.floor((larg - aviso) / cw)));
    let de = ts.length;
    let w = 0;
    while (de > 0 && w + (ts[de - 1].length + (de === ts.length ? 0 : 3)) * cw <= larg - (de > 1 ? aviso : 0)) w += (ts[--de].length + 3) * cw;
    // quem espera mostra a conta que ficou aberta, com o vão, enquanto couber: a de quem chamou primeiro
    let curto = false;
    for (let i = ts.length - 2; i >= Math.max(0, ts.length - 4); i--) {
      let conta = as[i + 1].texto.replace(/^[^=<>!()]+ = (?=.*\u25a2)/, '');
      // sem conta nenhuma em volta da chamada, o que ela já tinha guardado: `v = 2  op = "+"`
      if (/^(devolve )?\u25a2$/.test(conta)) conta = as[i + 1].tem ?? '';
      else if (!conta.includes(VAO)) break;
      if (!conta) continue;
      const t = `${ts[i]}: ${conta}`;
      // para ela caber, as chamadas mais de fora viram um número
      const usam = [...ts.slice(i + 1), t].reduce((n, x) => n + (x.length + 3) * cw, -3 * cw);
      if (usam + (i > 0 ? 6 * cw : 0) > larg) break;
      const fica = usam + (de < i ? ts.slice(de, i).reduce((n, x) => n + (x.length + 3) * cw, 0) : 0);
      ts[i] = t;
      if (de < i && fica + aviso <= larg) w = fica + 3 * cw;
      else [de, w, curto] = [i, usam + 3 * cw, true];
    }
    let x = (tela.w - w + 3 * cw) / 2;
    const m = new Map<string, { t: string; x: number; em: number }>();
    if (de > 0) {
      const t = curto ? `+${de}` : escondidas(de);
      x += ((t.length + 3) * cw) / 2;
      m.set('mais', { t, x: x - (t.length + 3) * cw, em: 0 });
    }
    ts.forEach((t, i) => {
      if (i < de) return;
      m.set(`${i}`, { t, x, em: i === ts.length - 1 ? 1 : 0 });
      x += (t.length + 3) * cw;
    });
    return m;
  };
  const [a, b] = [dispor(ev.de.andares), dispor(ev.para.andares)];
  const y = tela.topo - 12;
  const tem = Math.max(a.size ? 1 - v : 0, b.size ? v : 0, a.size && b.size ? 1 : 0);
  saida.push({ o: 'ret', x: 0, y: 0, w: tela.w, h: y + 8, r: 0, c: tema.fundo, a: tem });
  for (let i = 0; i < 5; i++) saida.push({ o: 'ret', x: 0, y: y + 8 + i * 3, w: tela.w, h: 3, r: 0, c: tema.fundo, a: tem * (1 - (i + 1) / 6) });
  for (const k of new Set([...a.keys(), ...b.keys()])) {
    const [p, q] = [a.get(k), b.get(k)];
    const x = p && q ? entre(p.x, q.x, o.parado ? (v < 0.5 ? 0 : 1) : v) : (p ?? q)!.x + (o.parado ? 0 : (p ? v : 1 - v) * 24);
    const alfa = p && q ? 1 : p ? 1 - v : v;
    const t = (v < 0.5 && p ? p : (q ?? p)!).t;
    const em = entre(p?.em ?? 0, q?.em ?? 0, v);
    if (k !== '0' && k !== 'mais') saida.push({ o: 'txt', s: '›', x: x - 2 * cw, y, t: tam, f: 'm', w: 500, c: tema.fraca, a: alfa * 0.8, al: 'e' });
    const c = misturar(tema.fraca, tema.tinta, em);
    // o vão da conta que espera, no lugar da letra: o que vem antes e o que vem depois são escritos cada um no seu lugar,
    // porque em letra pequena o navegador arredonda a largura de cada letra, e o vão cairia em cima da vírgula
    const vao = t.indexOf(VAO);
    const escrever = (s: string, onde: number) => s && saida.push({ o: 'txt', s, x: onde, y, t: tam, f: 'm', w: em > 0.5 ? 650 : 450, c, a: alfa, al: 'e' });
    escrever(vao < 0 ? t : t.slice(0, vao), x);
    if (vao >= 0) escrever(t.slice(vao + 1), x + (vao + 1) * cw);
    if (vao >= 0) saida.push({ o: 'ret', x: x + (vao + 0.04) * cw, y: y - tam * 0.7, w: cw * 0.92, h: cw * 1.15, r: 2, c: null, a: alfa, b: tema.tinta, bw: 1.4 });
  }
}

/** O nome de uma chamada em até `n` letras: encurta primeiro o nome comprido de um argumento, e só depois os valores. */
export function cortarChamada(titulo: string, n: number): string {
  if (titulo.length <= n) return titulo;
  // `Trecho(3, 3, 16).pergunta(1, 5)`: saem primeiro os dados do objeto, e o nome do método fica
  const [, dono, metodo] = /^([\p{L}_][\p{L}\d_.]*)\([^()]*\)\.([\p{L}_][\p{L}\d_]*\(.*\))$/u.exec(titulo) ?? [];
  if (metodo) return dono.length + metodo.length + 4 <= n ? `${dono}(…).${metodo}` : cortarChamada(metodo, n);
  const m = /^(.*?)\((.*)\)$/.exec(titulo);
  if (!m) return cortar(titulo, n);
  // `Galho "Vila Isabel".altura()`: o nome do objeto e o do método dizem mais do que a classe
  if (soONome(titulo) !== titulo) return cortarChamada(soONome(titulo), n);
  // vírgula dentro de aspas ou de outro valor não separa argumentos
  const args = m[2].match(/(?:"[^"]*"?|`[^`]*`?|\([^()]*\)|\[[^\]]*\]|[^,])+/g)?.map((x) => x.trim()) ?? [];
  const junto = () => `${m[1]}(${args.join(', ')})`;
  const ehNome = (x: string) => /^[\p{L}_][\p{L}\d_.]*…?$/u.test(x) && !/^(verdadeiro|falso|nulo)$/.test(x);
  const comprido = (x: string) => /^["`(\[]/.test(x) || / /.test(x);
  // `casa(…, 5, …, 4)`: numa recursão são os números que dizem qual chamada é
  for (const [serve, fica] of [[ehNome, 3], [ehNome, 0], [comprido, 5], [(x: string) => comprido(x) || ehNome(x), 0]] as [(x: string) => boolean, number][])
    for (;;) {
      const sobra = junto().length - n;
      if (sobra <= 0) return junto();
      const quem = args.map((x, i) => [x.length, i]).filter(([k, i]) => serve(args[i]) && k > fica + 1).sort((a, b) => b[0] - a[0])[0];
      if (!quem) break;
      const x = args[quem[1]].replace(/…$/, '');
      // uma lista cortada continua fechada: `[3, 5…]`
      const fim = { '[': ']', '(': ')' }[x[0]] ?? '';
      args[quem[1]] = `${x.replace(/…?[\])]$/, fim ? '' : '$&').slice(0, Math.max(fica, x.length - sobra - 1 - fim.length))}…${fim}`;
      // só a aspa de abrir não diz nada
      args[quem[1]] = args[quem[1]].replace(/^["`(\[]…[\])]?$/, '…');
      if (args[quem[1]].length >= quem[0]) break;
    }
  // um número pela metade diria outro valor: sem lugar para eles, fica só o nome
  return junto().length > n && m[1].length + 3 <= n ? `${m[1]}(…)` : cortar(junto(), n);
}

/** O espaço da cena, entre a barra de cima e a legenda. */
export const vistaDe = (tela: Tela): Vista => ({ w: tela.w, h: tela.h - tela.topo - tela.base - 18, estreita: tela.w < 700 });

function projetor(cam: Camera, tela: Tela, vies: number, olhar?: [number, number]) {
  const alto = vistaDe(tela).h;
  const zoom = Math.min(tela.w / cam.w, alto / cam.h);
  const [mx, my] = [tela.w / 2, tela.topo + alto / 2];
  const [cx, cy] = [cam.x + (olhar?.[0] ?? 0) * 26, cam.y + (olhar?.[1] ?? 0) * 16];
  const escala = (z: number) => (zoom * F) / Math.max(120, F + z - cam.z);
  return {
    zoom,
    ver(p: Ponto) {
      const s = escala(p.z);
      return { x: mx + (p.x - cx) * s, y: my + (p.y - cy + (p.z - cam.z) * vies) * s, s };
    },
    voltar(x: number, y: number, z: number): Ponto {
      const s = escala(z);
      return { x: cx + (x - mx) / s, y: cy + (y - my) / s, z };
    },
  };
}

/** O contorno que junta a frente e o fundo de um bloco: é a lateral que aparece. */
function contorno(ps: [number, number][]) {
  const o = ps.slice().sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const meia = (xs: [number, number][]) => {
    const h: [number, number][] = [];
    for (const p of xs) {
      while (h.length > 1) {
        const [a, b] = [h[h.length - 2], h[h.length - 1]];
        if ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 0) break;
        h.pop();
      }
      h.push(p);
    }
    return h.slice(0, -1);
  };
  return [...meia(o), ...meia(o.reverse())];
}

/** De 0 (cortado pela beira da cena) a 1 (inteiro). As peças vão até a beira; só os textos somem. */
function naBeira(a: Ator, f: { x: number; y: number; s: number }, tela: Tela, teto: number) {
  if (a.camada >= 80) return 1;
  const [e, d, t, b] = espacoDe(a);
  const folga = Math.min(f.x - e * f.s, tela.w - f.x - d * f.s, f.y - t * f.s - teto, tela.h - tela.base - 30 - f.y - b * f.s);
  return prender((folga + 4) / 10);
}

/** Na tela, o que uma ponta de seta não pode ter por cima: a caixa com a lateral, a bola, o texto de um nó. */
interface Tapa {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
  /** As bolas da frente e do fundo. */
  bolas?: [number, number, number][];
}
function quemTapa(todos: Ator[], proj: ReturnType<typeof projetor>): Tapa[] {
  const ts: Tapa[] = [];
  for (const a of todos) {
    if (a.alfa < 0.35 || a.camada >= 60) continue;
    const f = proj.ver(a);
    if (a.forma === 'texto') {
      if (!a.tapa || !a.texto) continue;
      const w = (a.texto.length * (a.mono ? 0.6 : 0.52) + 0.4) * a.tam * f.s;
      const x0 = f.x - (a.anc === 'c' ? w / 2 : a.anc === 'd' ? w : 0);
      ts.push({ x0, x1: x0 + w, y0: f.y - a.tam * 0.55 * f.s, y1: f.y + a.tam * 0.5 * f.s });
    } else if (a.forma === 'bloco' || a.forma === 'disco') {
      const g = a.esp > 0 && a.oco < 0.5 ? proj.ver({ x: a.x, y: a.y, z: a.z + a.esp }) : f;
      const [w, h] = [a.w / 2, (a.forma === 'disco' ? a.w : a.h) / 2];
      ts.push({
        x0: Math.min(f.x - w * f.s, g.x - w * g.s), x1: Math.max(f.x + w * f.s, g.x + w * g.s), y0: Math.min(f.y - h * f.s, g.y - h * g.s), y1: Math.max(f.y + h * f.s, g.y + h * g.s),
        ...(a.forma === 'disco' ? { bolas: [[f.x, f.y, w * f.s], [g.x, g.y, w * g.s]] } : {}),
      });
    }
  }
  return ts;
}
const tapado = (ts: Tapa[], x: number, y: number, folga: number) => ts.some((t) => x > t.x0 - folga && x < t.x1 + folga && y > t.y0 - folga && y < t.y1 + folga && (!t.bolas || t.bolas.some(([cx, cy, r]) => Math.hypot(x - cx, y - cy) < r + folga)));
/** O caminho até onde a ponta fica inteira à vista. Quando só o bico cabe, até ele; sem lugar para nada, volta o caminho todo. */
function atePonta(ps: [number, number][], ts: Tapa[], s: number): [number, number][] {
  const livres = ps.filter((p, i) => !i || Math.hypot(p[0] - ps[i - 1][0], p[1] - ps[i - 1][1]) > 0.3);
  if (livres.length < 2) return ps;
  const tudo = livres.slice(1).reduce((n, p, i) => n + Math.hypot(p[0] - livres[i][0], p[1] - livres[i][1]), 0);
  const [fim, folga] = [livres[livres.length - 1], 2.5 * s];
  const alcance = Math.min(tudo - 14 * s, tudo * 0.8);
  const perto = ts.filter((t) => fim[0] > t.x0 - alcance - 24 * s && fim[0] < t.x1 + alcance + 24 * s && fim[1] > t.y0 - alcance - 24 * s && fim[1] < t.y1 + alcance + 24 * s);
  if (!perto.length) return livres;
  const cada = Math.max(1, 2 * s);
  let andou = 0;
  let bico: [number, number][] | null = null;
  for (let i = livres.length - 1; i > 0; i--) {
    const [a, b] = [livres[i], livres[i - 1]];
    const d = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const [ux, uy] = [(b[0] - a[0]) / d, (b[1] - a[1]) / d];
    for (let k = 0; k < d; k += cada) {
      if (andou + k > alcance) return bico ?? livres;
      const p: [number, number] = [a[0] + ux * k, a[1] + uy * k];
      if (tapado(perto, p[0], p[1], folga)) continue;
      const [mx, my, l] = [p[0] + ux * 9 * s, p[1] + uy * 9 * s, 4 * s];
      if (!tapado(perto, mx + uy * l, my - ux * l, 0) && !tapado(perto, mx - uy * l, my + ux * l, 0)) return [...livres.slice(0, i), p];
      bico ??= [...livres.slice(0, i), p];
    }
    andou += d;
  }
  return bico ?? livres;
}

function desenhar(a: Ator, proj: ReturnType<typeof projetor>, tema: Tema, vies: number, saida: Traco[], tela: Tela, teto = 0, tapam?: Tapa[]) {
  const f = proj.ver(a);
  // a face de cima pega luz; a de baixo fica na sombra
  const t = vies < 0 ? { ...tema, lado: misturar(tema.bloco, tema.tinta, 0.16) } : tema;
  // a peça em uso não fica apagada, mesmo fora do trecho
  const longe = (c: string) => misturar(c, t.fundo, a.apagado * 0.92 * (1 - Math.min(1, Math.max(a.uso, a.verde))));
  if (a.forma === 'chao') {
    saida.push({ o: 'lin', p: [[0, f.y], [tela.w, f.y]], c: t.borda, a: a.alfa, l: 1 });
    return;
  }
  if (a.forma === 'aresta') {
    let pontos = (a.pontos ?? [[a.x, a.y], [a.x2, a.y2]]).map(([x, y]): [number, number] => {
      const p = proj.ver({ x, y, z: a.pontos ? a.z : 0 });
      return [p.x, p.y];
    });
    if (tapam) {
      if (a.seta > 0) pontos = atePonta(pontos, tapam, f.s);
      if (a.setaInicio > 0) pontos = atePonta(pontos.slice().reverse(), tapam, f.s).reverse();
    }
    const cor = misturar(misturar(t.fraca, t.fundo, a.apagado * 0.95), t.verde, a.verde);
    const ponta = (p: [number, number], de: [number, number], alfa: number) => {
      const g = Math.atan2(p[1] - de[1], p[0] - de[0]);
      const r = 17 * f.s;
      saida.push({ o: 'pol', p: [p, [p[0] - r * Math.cos(g - 0.42), p[1] - r * Math.sin(g - 0.42)], [p[0] - r * Math.cos(g + 0.42), p[1] - r * Math.sin(g + 0.42)]], c: cor, a: a.alfa * alfa });
    };
    if (a.seta > 0) ponta(pontos[pontos.length - 1], pontos[pontos.length - 2], a.seta);
    if (a.setaInicio > 0) ponta(pontos[0], pontos[1], a.setaInicio);
    // o traço para antes da ponta
    if (a.seta > 0) {
      const [p, q] = [pontos[pontos.length - 2], pontos[pontos.length - 1]];
      const d = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1;
      const r = Math.min(d, 12 * f.s) / d;
      pontos[pontos.length - 1] = [q[0] + (p[0] - q[0]) * r, q[1] + (p[1] - q[1]) * r];
    }
    saida.push({ o: 'lin', p: pontos, c: misturar(misturar(t.fraca, t.fundo, a.apagado * 0.95), t.verde, a.verde), a: a.alfa, l: Math.max(1.2, (a.w + 3 * a.verde) * f.s), ...(a.oco > 0.5 ? { tr: true } : {}) });
    return;
  }
  if (a.forma === 'texto') {
    // sobre verde cheio o texto escurece (verde > 1)
    const c = a.verde > 1 ? t.noVerde : a.tapa > 1 && a.uso > 0.5 ? t.fundo : misturar(misturar(t.tinta, t.fundo, a.apagado * 0.72), t.verde, Math.min(1, a.verde));
    if (a.tapa) {
      const [w, h] = [(a.texto.length * (a.mono ? 0.6 : 0.52) + 0.7) * a.tam * f.s, a.tam * 1.25 * f.s];
      const sobra = a.tam * 0.35 * f.s;
      saida.push({ o: 'ret', x: a.anc === 'c' ? f.x - w / 2 : a.anc === 'e' ? f.x - sobra : f.x + sobra - w, y: f.y - h / 2, w, h, r: a.tapa > 1 ? 4 : 0, c: a.tapa > 1 ? t.tinta : t.fundo, a: a.alfa * (a.tapa > 1 ? a.uso : 1) });
    }
    saida.push({ o: 'txt', s: a.texto, x: f.x, y: f.y + a.tam * f.s * 0.35, t: a.tam * f.s, f: a.mono ? 'm' : 'o', w: a.peso, c, a: a.alfa, al: a.anc });
    return;
  }
  if (a.forma === 'moldura') {
    const [w, h] = [a.w * f.s, a.h * f.s];
    const [x, y] = [f.x - w / 2, f.y - h / 2];
    const caminhos: [number, number][][] = a.abre === 'cima' ? [[[x, y], [x, y + h], [x + w, y + h], [x + w, y]]] : a.abre === 'lados' ? [[[x, y], [x + w, y]], [[x, y + h], [x + w, y + h]]] : [[[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]]];
    for (const p of caminhos) saida.push({ o: 'lin', p, c: longe(t.fraca), a: a.alfa, l: Math.max(1.2, 2.6 * f.s) });
    return;
  }
  const s = f.s;
  const cheio = a.cartao ? 0.22 : 1;
  // a cor que é um dado (rubro ou negro) não muda com a marca: quem acende é só o contorno
  const chao = misturar(a.cor || t.bloco, t.fundo, 0.72 * a.raso);
  const frente = a.cor ? chao : misturar(misturar(misturar(chao, t.verde, 0.26 * a.usado), t.tinta, a.uso * cheio), t.verde, Math.min(1, a.verde) * cheio);
  const marcado = a.cor ? Math.max(a.uso, Math.min(1, a.verde), a.usado * 0.4) : 0;
  const tinta = a.oco > 0.5 || contraste(frente, t.tinta) >= contraste(frente, t.noTinta) ? t.tinta : t.noTinta;
  const borda = misturar(misturar(t.borda, t.verde, Math.max(a.usado, a.verde)), t.tinta, a.uso);
  if (a.forma === 'disco') {
    const r = (a.w / 2) * s;
    if (a.oco > 0.5) saida.push({ o: 'cir', x: f.x, y: f.y, r, c: null, a: a.alfa, b: misturar(longe(t.fraca), t.tinta, a.uso), bw: 1.6, tr: true });
    else {
      const lado = longe(a.cor ? misturar(a.cor, t.fundo, 0.55) : misturar(misturar(t.lado, t.verde, 0.2 * a.usado), t.fraca, a.uso * 0.7));
      for (let i = 5; i > 0; i--) {
        const q = proj.ver({ x: a.x, y: a.y, z: a.z + (a.esp * i) / 5 });
        saida.push({ o: 'cir', x: q.x, y: q.y, r: (a.w / 2) * q.s, c: lado, a: a.alfa });
      }
      saida.push({ o: 'cir', x: f.x, y: f.y, r, c: longe(frente), a: a.alfa, b: longe(borda), bw: Math.max(1, (1.5 + a.usado + 4 * marcado) * s) });
    }
  } else {
    const [w, h] = [a.w * s, a.h * s];
    const [x, y] = [f.x - w / 2, f.y - h / 2];
    if (a.oco > 0.5) saida.push({ o: 'ret', x, y, w, h, r: a.r, c: null, a: a.alfa, b: misturar(longe(t.fraca), t.tinta, a.uso), bw: 1.6, tr: true });
    else {
      if (a.esp > 0) {
        const q = proj.ver({ x: a.x, y: a.y, z: a.z + a.esp });
        const [bw, bh] = [a.w * q.s, a.h * q.s];
        const [bx, by] = [q.x - bw / 2, q.y - bh / 2];
        const lado = longe(misturar(misturar(misturar(t.lado, t.verde, 0.2 * a.usado), t.fraca, a.uso * 0.7), misturar(t.verde, '#000000', 0.45), Math.min(1, a.verde)));
        saida.push({ o: 'pol', p: contorno([[x + 1, y + 1], [x + w - 1, y + 1], [x + 1, y + h - 1], [x + w - 1, y + h - 1], [bx, by], [bx + bw, by], [bx, by + bh], [bx + bw, by + bh]]), c: lado, a: a.alfa });
      }
      saida.push({ o: 'ret', x, y, w, h, r: a.r, c: longe(frente), a: a.alfa, b: longe(borda), bw: Math.max(1, (1 + a.usado) * Math.min(1, s)) });
    }
  }
  if (a.texto) {
    const y = a.alto ? f.y - (a.h * s) / 2 + 40 * s : f.y;
    const inteiro = teto ? naBeira({ ...a, forma: 'texto', anc: 'c' }, { ...f, y }, tela, teto) : 1;
    // o nome do nó e, na linha de baixo, os números dele
    const linhas = a.texto.split('\n');
    if (linhas.length > 1) for (const [i, t] of linhas.entries()) saida.push({ o: 'txt', s: t, x: f.x, y: y + (i - (linhas.length - 1) / 2) * a.tam * s * 0.98 + a.tam * s * (i ? 0.26 : 0.32), t: a.tam * s * (i ? 0.84 : 0.96), f: a.mono ? 'm' : 'o', w: a.peso, c: longe(tinta), a: a.alfa * inteiro, al: 'c' });
    else saida.push({ o: 'txt', s: a.texto, x: f.x, y: y + a.tam * s * 0.35, t: a.tam * s, f: a.mono ? 'm' : 'o', w: a.peso, c: longe(tinta), a: a.alfa * inteiro, al: 'c' });
  }
}

/** Embaixo: a linha que está rodando e o que ela fez, em português. */
function legenda(ev: Acontecimento, u: number, quando: number, linha: string, o: Opcoes, saida: Traco[]) {
  const { tela, tema, medir } = o;
  const z = tela.aumento ?? 1;
  const estreita = tela.w * z < 700;
  // a legenda não disputa com a cena
  const beira = tela.h - tela.base - 8;
  for (let i = 0; i < 8; i++) saida.push({ o: 'ret', x: 0, y: beira - 28 + i * 3.5, w: tela.w, h: 3.5, r: 0, c: tema.fundo, a: (i + 1) / 9 });
  saida.push({ o: 'ret', x: 0, y: beira, w: tela.w, h: tela.h - beira, r: 0, c: tema.fundo, a: 1 });
  const letras = letrasDaCena(tela.w * z, tela.h * z);
  const esq = letras.lado / z;
  const larg = tela.w - 2 * esq;
  // a linha do código, com o pedaço que roda em destaque
  const recuo = linha.length - linha.trimStart().length;
  let [de, ate] = [Math.max(ev.trecho[0], recuo), Math.max(ev.trecho[1], recuo + 1)];
  let t = linha.trimEnd();
  const cod = letras.codigo / z;
  let tam = cod;
  const cabe = Math.floor(larg / (tam * 0.6));
  let ini = recuo;
  if (t.length - recuo > cabe) {
    tam = Math.max((estreita ? 13 : 14) / z, larg / ((t.length - recuo) * 0.6));
    const n = Math.floor(larg / (tam * 0.6));
    if (t.length - recuo > n) {
      // do começo da linha, sempre que o pedaço que roda couber junto
      ini = Math.min(ate, t.length) - recuo < n ? recuo : Math.max(recuo, Math.min(de - 1, t.length - n));
      t = t.slice(0, ini + n - 1) + (t.length > ini + n - 1 ? '…' : '');
      if (ini > recuo) t = `${t.slice(0, ini)}…${t.slice(ini + 1)}`;
    }
  }
  de = Math.max(ini, de);
  ate = Math.min(t.length, ate);
  const cw = tam * 0.6;
  const x0 = esq;
  const y0 = tela.h - tela.base + 8 / z + cod;
  const por = (a: number, b: number, c: string, w: number) => {
    // palavra por palavra: cada uma fica na coluna dela, mesmo que o navegador arredonde a largura da letra
    for (const x of t.slice(a, Math.max(a, b)).matchAll(/\S+/g)) saida.push({ o: 'txt', s: x[0], x: x0 + (a + x.index - ini) * cw, y: y0, t: tam, f: 'm', w, c, a: 1, al: 'e' });
  };
  por(ini, de, tema.fraca, 400);
  por(de, ate, tema.tinta, 600);
  por(ate, t.length, tema.fraca, 400);
  // a frase
  let T = letras.frase / z;
  // um texto curto do programa não quebra no meio: `"  20"` perderia as aspas do começo
  const cheia = (ev.frase[0] + ev.frase[1]).trim().replace(/"[^"]{1,24}"/g, (x) => x.replaceAll(' ', '\u00a0'));
  let linhas = quebrar(cheia, T, letras.peso, larg, medir);
  // o lugar é de duas linhas: uma frase mais comprida diminui até caber
  while (linhas.length * T > (2 * letras.frase) / z + 0.1 && T > 13 / z) linhas = quebrar(cheia, (T *= 0.95), letras.peso, larg, medir);
  let lidos = 0;
  const corte = ev.frase[1] ? ev.frase[0].trimEnd().length : Infinity;
  const entra = 0.4 + 0.6 * parte(u, 0, 0.05);
  const depois = parte(u, quando, quando + 0.08);
  linhas.forEach((l, i) => {
    const x = esq;
    const y = y0 + cod * 0.5 + T * (1.15 + i * letras.salto);
    const k = Math.min(l.texto.length, Math.max(0, corte - lidos));
    const [a, b] = [l.texto.slice(0, k), l.texto.slice(k)];
    if (a) saida.push({ o: 'txt', s: a, x, y, t: T, f: 'o', w: letras.peso, c: tema.tinta, a: entra, al: 'e' });
    if (b.trim()) saida.push({ o: 'txt', s: b.trimStart(), x: x + medir(a + b.slice(0, b.length - b.trimStart().length), T, letras.peso), y, t: T, f: 'o', w: letras.peso, c: tema.tinta, a: depois, al: 'e' });
    lidos += l.texto.length + 1;
  });
}
