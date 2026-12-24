// A cena num instante: função pura do acontecimento e de quanto dele já passou.
// O mesmo instante dá sempre os mesmos traços, então voltar é só correr o
// tempo para trás, e um quadro pode ser conferido fora do navegador.
import { VAO, type Acontecimento, type Origem } from './acontecimentos';
import type { Arranjo, Ator, Atores, Camera } from './arranjo';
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
}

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
  return '#' + x.map((v, i) => Math.round(entre(v, y[i], u)).toString(16).padStart(2, '0')).join('');
}

const claridade = (c: string) => {
  const [r, g, b] = rgb(c).map((v) => (v / 255 <= 0.04 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
function contraste(a: string, b: string) {
  const [x, y] = [claridade(a) + 0.05, claridade(b) + 0.05];
  return Math.max(x / y, y / x);
}

/** Quando o resultado aparece, em cada tipo: antes disso dá para perguntar. */
const RESULTADO: Partial<Record<Acontecimento['tipo'], number>> = { compara: 0.58, conta: 0.56, volta: 0.62, chama: 0.4, anda: 0.55, fim: 0.3 };
export const instanteDaPergunta = (ev: Acontecimento) => (RESULTADO[ev.tipo] ?? 0.5) - 0.03;

/** Em que parte do acontecimento as peças vão do lugar de antes para o de depois. */
const MUDANCA: Partial<Record<Acontecimento['tipo'], [number, number]>> = {
  cria: [0.0, 0.3], nasce: [0, 0.8], indice: [0, 0.85], compara: [0.86, 1], conta: [0.8, 0.95], guarda: [0.05, 0.6], troca: [0.05, 0.85],
  anda: [0.08, 0.72], chama: [0.32, 0.9], devolve: [0.1, 0.6], volta: [0.02, 0.5], escreve: [0.05, 0.6], fim: [0, 0.6],
};

const NUMEROS = ['x', 'y', 'z', 'w', 'h', 'esp', 'r', 'tam', 'alto', 'alfa', 'uso', 'verde', 'usado', 'apagado', 'oco', 'x2', 'y2', 'camada'] as const;

function misturaDeAtores(a: Atores, b: Atores, u: number, parado: boolean): Atores {
  const m: Atores = new Map();
  for (const [k, x] of a) {
    const y = b.get(k);
    if (!y) {
      const some = prender(u * 1.8);
      if (some < 1) m.set(k, { ...x, alfa: x.alfa * (1 - some) });
      continue;
    }
    const n = { ...(u < 0.5 ? x : y) };
    for (const c of NUMEROS) n[c] = entre(x[c], y[c], parado && 'xyzwh'.includes(c[0]) ? (u < 0.5 ? 0 : 1) : u);
    if (x.texto !== y.texto) n.texto = u < 0.5 ? x.texto : y.texto;
    m.set(k, n);
  }
  for (const [k, y] of b) {
    if (a.has(k)) continue;
    const v = prender(u * 1.6 - 0.6);
    if (v > 0) m.set(k, { ...y, alfa: y.alfa * v });
  }
  return m;
}

type Ponto = { x: number; y: number; z: number };
const noMeio = (a: Ponto, b: Ponto, u: number, arco = 0): Ponto => ({ x: entre(a.x, b.x, u), y: entre(a.y, b.y, u) - Math.sin(Math.PI * u) * arco, z: entre(a.z, b.z, u) });

/** Quebra em linhas que cabem na largura. */
function quebrar(texto: string, tam: number, peso: number, larg: number, medir: Medir) {
  const linhas: { texto: string; w: number }[] = [];
  let atual = '';
  for (const p of texto.split(' ')) {
    const t = atual ? `${atual} ${p}` : p;
    if (atual && medir(t, tam, peso) > larg) {
      linhas.push({ texto: atual, w: medir(atual, tam, peso) });
      atual = p;
    } else atual = t;
  }
  if (atual) linhas.push({ texto: atual, w: medir(atual, tam, peso) });
  return linhas;
}

const cache = new WeakMap<Acontecimento, { arranjo: Arranjo; a: Atores; b: Atores; ca: Camera; cb: Camera }>();

export function quadro(arranjo: Arranjo, ev: Acontecimento, u: number, linhaDoCodigo: string, o: Opcoes): Traco[] {
  const { tema, tela, medir } = o;
  const parado = !!o.parado;
  let g = cache.get(ev);
  if (!g || g.arranjo !== arranjo) cache.set(ev, (g = { arranjo, a: arranjo.atores(ev.de), b: arranjo.atores(ev.para), ca: arranjo.camera(ev.de), cb: arranjo.camera(ev.para) }));
  const [m0, m1] = MUDANCA[ev.tipo] || [0, 1];
  const v = anda(parte(u, m0, m1));
  const at = misturaDeAtores(g.a, g.b, v, parado);
  const mesa = { ...arranjo.mesa(ev.de, ev) };
  const estreita = tela.w < 700;
  const quando = RESULTADO[ev.tipo] ?? 0.5;
  const soltos: Ator[] = [];
  const andares = arranjo.cenario === 'andares';

  // câmera
  const vc = parado ? (v < 0.5 ? 0 : 1) : v;
  const cam: Camera = { x: entre(g.ca.x, g.cb.x, vc), y: entre(g.ca.y, g.cb.y, vc), z: entre(g.ca.z, g.cb.z, vc), w: entre(g.ca.w, g.cb.w, vc), h: entre(g.ca.h, g.cb.h, vc) };
  /** Chega perto de um lugar enquanto o gesto acontece. */
  const chegarPerto = (p: Ponto, quanto: number, forca: number) => {
    if (parado || estreita) return;
    const k = quanto * forca;
    cam.x = entre(cam.x, p.x, k);
    cam.y = entre(cam.y, p.y, k);
    cam.w *= 1 - k * 0.8;
    cam.h *= 1 - k * 0.8;
  };

  // de onde sai cada operando
  const doOperando = (de: Origem): string | null => {
    if (!de) return null;
    if ('indice' in de) {
      const a = ev.de.passo.desenhos.flatMap((d) => d.apontados || []).find((x) => x.nome === de.indice);
      return a ? `num:${a.eixo}:${a.valor}` : null;
    }
    if ('variavel' in de) return `var:${de.variavel}`;
    if ('objeto' in de) return `no:${de.objeto}`;
    const [id, l, c] = de.casa;
    return arranjo.cenario === 'colunas' ? `peca:${id}:${ev.de.pecas[id]?.[c] ?? c}` : `casa:${id}:${l}:${c}`;
  };
  const texto = (s: string, p: Ponto, tam: number, mais: Partial<Ator> = {}): Ator => ({ forma: 'texto', x: p.x, y: p.y, z: p.z, w: 0, h: 0, esp: 0, r: 0, texto: s, tam, alto: 0, peso: 600, mono: true, anc: 'c', alfa: 1, uso: 0, verde: 0, usado: 0, apagado: 0, oco: 0, x2: 0, y2: 0, camada: 90, ...mais });

  /** Traz uma peça para a frente; a coluna vem sem sair do chão. */
  const trazer = (a: Ator, quanto: number) => {
    const sobe = chega(quanto);
    a.z -= (arranjo.cenario === 'matriz' ? 42 : 80) * sobe;
    if (arranjo.cenario === 'colunas') a.y -= (30 + a.h * 0.036) * sobe;
  };

  let pontoNoMeio: { em: number; p: Ponto }[] = [];

  // a conta: os valores saem de onde moram e se encontram
  const contar = (fecho: string, positivo: boolean, voo: boolean) => {
    const c = ev.conta!;
    const T = andares ? 56 : arranjo.cenario === 'arvore' ? 34 : arranjo.cenario === 'matriz' && estreita ? 38 : 46;
    const tn = T * (arranjo.cenario === 'arvore' ? 0.5 : 0.42);
    // o nome de cada valor em cima dele, quando ele não é o próprio número
    const nome = (q: { valor: string; nome: string } | null) => (q && q.nome !== q.valor ? q.nome : '');
    const larg = (s: string, n = '') => Math.max(s.length * T * 0.6, n.length * tn * 0.6 + (n ? tn * 0.5 : 0));
    const conta = fecho[0] === '=';
    const Tf = conta ? T * 1.06 : T * 0.86;
    const wf = medir(fecho, Tf, 650);
    const total = larg(c.esq.valor, nome(c.esq)) + larg(c.op) + larg(c.dir.valor, nome(c.dir)) + T * 0.9 + (fecho ? T * 0.55 + wf : 0);
    const placaW = total + T * 1.1;
    const some = 1 - parte(u, 0.88, andares ? 0.94 : 0.98);
    if (!andares) {
      // a placa não sai da tela
      const meia = tela.w / 2 / projetor(cam, tela, 0).ver(mesa).s - placaW / 2 - 14;
      mesa.x = Math.max(cam.x - meia, Math.min(cam.x + meia, mesa.x));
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
      const chave = q && doOperando(q.de);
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
            if (nome) nome.z -= 42 * sobe;
            if (arranjo.cenario === 'colunas') a.x += (i ? -1 : 1) * 9 * chega(acende) * Math.sign((g!.a.get(doOperando(c.dir.de) || '')?.x ?? 0) - (g!.a.get(doOperando(c.esq.de) || '')?.x ?? 0));
          }
          if (a.forma !== 'texto') a.camada = Math.max(a.camada, 3);
        }
      }
    });
    if (fecho) {
      const t = parte(u, quando, quando + 0.1);
      soltos.push(texto(fecho, { x: x + T * 0.1 + wf / 2, y: base, z: mesa.z }, Tf * (parado ? 1 : entre(0.7, 1, pousa(t))), { mono: false, peso: 650, alfa: t * some, verde: positivo ? 1 : 0, camada: 92 }));
    }
    const canto = andares ? { x: mesa.x + total / 2 + 40, y: mesa.y, z: mesa.z - 2 } : { x: mesa.x + (placaW / 2) * (arranjo.cenario === 'arvore' ? 1 : -1), y: mesa.y - T * 1.1, z: mesa.z - 2 };
    pontoNoMeio = [{ em: 0.42, p: canto }, { em: 0.85, p: canto }];
    return { x, T, some, placaW };
  };

  const d = ev.de.andares.length - 1;
  if (ev.tipo === 'compara') {
    const sim = ev.conta!.valor === 'verdadeiro';
    contar(sim ? 'Sim' : 'Não', sim, true);
    const t = at.get(`texto:${d}`);
    if (andares && t) t.alfa *= 1 - Math.min(parte(u, 0.04, 0.1), 1 - parte(u, 0.95, 1));
    if (arranjo.cenario === 'matriz' && sim) {
      const [i, j] = [ev.conta!.esq, ev.conta!.dir].map((x) => Number(x.valor));
      const casa = [...at.keys()].find((k) => k.startsWith('casa:') && k.endsWith(`:${i}:${j}`));
      if (casa) at.get(casa)!.uso = Math.max(at.get(casa)!.uso, 0.9 * parte(u, quando, quando + 0.1));
    }
    if (arranjo.cenario === 'colunas') chegarPerto({ x: mesa.x, y: mesa.y + 160, z: 0 }, anda(Math.min(parte(u, 0, 0.3), 1 - parte(u, 0.85, 1))), 0.12);
  }

  if (ev.tipo === 'conta') {
    const r = contar(`= ${ev.conta!.valor}`, true, true);
    const chave = doOperando(ev.conta!.dir.de);
    const casa = chave ? g.a.get(chave) : null;
    const caixa = g.b.get(`var:${ev.alvo?.variavel}`);
    if (casa) {
      chegarPerto(casa, anda(Math.min(parte(u, 0, 0.25), 1 - parte(u, 0.6, 1))), 0.16);
      const c = at.get(chave!)!;
      c.usado = Math.max(c.usado, parte(u, 0.4, 0.6));
      c.uso *= 1 - parte(u, 0.45, 0.62);
    }
    if (caixa) {
      const t = anda(parte(u, 0.7, 0.86));
      const ini = { x: r.x + r.T * 0.4, y: mesa.y, z: mesa.z };
      if (t > 0 && t < 1 && !parado) soltos.push(texto(ev.conta!.valor, noMeio(ini, caixa, t, 0), entre(r.T, caixa.tam, t), { verde: 1, camada: 95 }));
      const b = at.get(`var:${ev.alvo?.variavel}`);
      if (b) {
        b.texto = u < 0.85 ? ev.conta!.esq.valor : ev.conta!.valor;
        b.verde = parte(u, 0.83, 0.87) * (1 - 0.85 * parte(u, 0.93, 1));
        b.uso *= 1 - parte(u, 0.4, 0.5);
      }
      pontoNoMeio = [{ em: 0.14, p: casa ? { ...casa, y: casa.y - casa.h / 2 } : caixa }, { em: 0.42, p: pontoNoMeio[0].p }, { em: 0.7, p: pontoNoMeio[0].p }, { em: 0.86, p: { x: caixa.x - caixa.w / 2, y: caixa.y - caixa.h / 2, z: -30 } }];
    }
  }

  if (ev.tipo === 'guarda' || ev.tipo === 'indice') {
    const b = ev.alvo?.variavel ? at.get(`var:${ev.alvo.variavel}`) : null;
    if (b && ev.tipo === 'guarda') b.verde = parte(u, 0.3, 0.45) * (1 - parte(u, 0.7, 1));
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
    const n = at.get(`no:${ev.alvo?.objeto}`);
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
    const [p, q] = [ev.de.pecas[t.id][t.p], ev.de.pecas[t.id][t.q]].map((x) => at.get(`peca:${t.id}:${x}`)!);
    if (!ev.de.troca) {
      const solta = 1 - anda(parte(u, 0, 0.4));
      p.uso = 1;
      q.uso = 1 - parte(u, 0, 0.3);
      if (!parado) for (const a of [p, q]) trazer(a, solta);
    } else if (ev.de.troca.fase === 1) q.verde = Math.min(parte(u, 0, 0.12), 1 - parte(u, 0.88, 1));
    else {
      p.uso = 1 - parte(u, 0, 0.3);
      p.verde = Math.min(parte(u, 0, 0.3), 1 - parte(u, 0.82, 1));
    }
  }

  if (ev.tipo === 'chama' && andares) {
    const de = g.a.get(`texto:${d}`)!;
    const andar = ev.para.andares[d];
    const chamada = ev.para.andares[d + 1].titulo;
    const T = andar.texto.replace(VAO, chamada).length > 16 ? 33 : 58;
    const tit = g.b.get(`titulo:${d + 1}`)!;
    const cx = T * 0.6;
    const cheio = andar.texto.replace(VAO, chamada);
    const x0 = -(cheio.length * cx) / 2;
    const i = andar.texto.indexOf(VAO);
    const cimaV = at.get(`texto:${d}`)!;
    const aparece = parte(u, 0.06, 0.13);
    // a conta aparece inteira, com a chamada dentro; depois a chamada desce
    const vai = anda(parte(u, 0.32, 0.8));
    const abre = anda(parte(u, 0.4, 0.75));
    cimaV.alfa = 1 - parte(u, 0, 0.05);
    cimaV.texto = de.texto;
    if (aparece >= 1) cimaV.alfa = 0;
    const pre = andar.texto.slice(0, i);
    const pos = andar.texto.slice(i + 1);
    const z = de.z;
    const larguraVao = entre(chamada.length, LARGURA_DO_VAO, abre) * cx;
    const totalW = pre.length * cx + larguraVao + pos.length * cx;
    const xa = entre(x0, -totalW / 2, 1);
    if (pre) soltos.push(texto(pre, { x: xa, y: de.y, z }, T, { anc: 'e', alfa: aparece, camada: d + 0.3, apagado: 0.2 * v }));
    if (pos) soltos.push(texto(pos, { x: xa + pre.length * cx + larguraVao, y: de.y, z }, T, { anc: 'e', alfa: aparece, camada: d + 0.3, apagado: 0.2 * v }));
    const xv = xa + pre.length * cx + larguraVao / 2;
    soltos.push({ ...texto('', { x: xv, y: de.y - T * 0.02, z }, 0), forma: 'bloco', w: T * 0.92, h: T * 0.92, r: 4, oco: 1, alfa: abre, camada: d + 0.3 });
    const ini = { x: xv, y: de.y, z };
    const fim = { x: tit.x + (chamada.length * tit.tam * 0.6) / 2, y: tit.y, z: tit.z };
    const p = parado ? (vai < 0.5 ? ini : fim) : noMeio(ini, fim, vai);
    if (vai < 1) soltos.push(texto(chamada, p, entre(T, tit.tam, vai), { alfa: aparece, camada: 70, verde: 0.9 * Math.min(1, aparece) * (1 - parte(u, 0.7, 0.8)) }));
    const tn = at.get(`titulo:${d + 1}`);
    if (tn) tn.alfa = vai >= 1 ? 1 : 0;
    const xn = at.get(`texto:${d + 1}`);
    if (xn) xn.alfa = parte(u, 0.78, 0.9);
    pontoNoMeio = [{ em: 0.3, p: { x: xv, y: de.y - T * 0.8, z: z - 4 } }];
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
    const s = ev.para.andares[ev.para.andares.length - 1].texto;
    if (andares) {
      const t = at.get(`texto:${d}`)!;
      t.verde = parte(u, 0.35, 0.5);
      if (!parado) t.tam *= entre(0.8, 1, pousa(parte(u, 0.35, 0.6)));
    } else {
      const bom = s === 'verdadeiro';
      const T = 36;
      const a = parte(u, 0.1, 0.25);
      soltos.push({ ...texto('', mesa, 0), forma: 'bloco', w: s.length * T * 0.6 + 44, h: 68, r: 14, alfa: a, verde: bom ? 1 : 0, camada: 80 });
      soltos.push(texto(s, mesa, T, { alfa: a, camada: 91, ...(bom ? { verde: 2 } : {}) }));
    }
  }

  if (ev.tipo === 'volta' && andares) {
    // o valor sobe para o vão da conta que esperava
    const saiu = g.a.get(`texto:${d}`)!;
    const cima = g.a.get(`texto:${d - 1}`)!;
    const molde = ev.de.andares[d - 1].texto;
    const valor = ev.de.andares[d].texto;
    const c = at.get(`texto:${d - 1}`)!;
    const i = molde.indexOf(VAO);
    const cheio = molde.replace(VAO, valor);
    const T = cima.tam;
    const cx = T * 0.6;
    const sobe = anda(parte(u, 0.02, 0.46));
    const vaoW = entre(LARGURA_DO_VAO, valor.length, parte(u, 0.36, 0.48)) * cx;
    const W = (molde.length - 1) * cx + vaoW;
    const xa = -W / 2;
    const vira = parte(u, quando + 0.04, quando + 0.12);
    const resultado = ev.conta ? ev.conta.valor : null;
    const some = resultado === null ? 1 : 1 - parte(u, quando, quando + 0.04);
    const brilho = 1 - v;
    soltos.push(texto(molde.slice(0, i), { x: xa, y: cima.y, z: cima.z }, T, { anc: 'e', alfa: some, camada: d - 0.7, apagado: 0.2 * brilho }));
    if (molde.slice(i + 1)) soltos.push(texto(molde.slice(i + 1), { x: xa + i * cx + vaoW, y: cima.y, z: cima.z }, T, { anc: 'e', alfa: some, camada: d - 0.7, apagado: 0.2 * brilho }));
    const alvo = { x: xa + i * cx + vaoW / 2, y: cima.y, z: cima.z };
    if (sobe < 1) soltos.push({ ...texto('', { ...alvo, y: alvo.y - T * 0.02 }, 0), forma: 'bloco', w: T * 0.86, h: T * 0.86, r: 4, oco: 1, alfa: 1 - parte(u, 0.36, 0.46), apagado: 0.2, camada: d - 0.7 });
    soltos.push(texto(valor, parado ? (sobe < 0.5 ? saiu : alvo) : noMeio(saiu, alvo, sobe), entre(saiu.tam, T, sobe), { alfa: some, verde: 1 - parte(u, 0.5, 0.58), camada: 70 }));
    c.alfa = resultado === null ? parte(u, 0.98, 1) : vira;
    if (resultado !== null) {
      c.texto = resultado;
      c.verde = 1;
      if (!parado) c.tam = c.tam * entre(0.75, 1, pousa(vira));
    } else {
      c.texto = cheio;
      if (c.alfa > 0) for (const s of soltos) if (s.camada === 70 || s.camada === d - 0.7) s.alfa *= 1 - c.alfa;
    }
    // o andar que terminou cai
    for (const k of [`andar:${d}`, `titulo:${d}`]) {
      const a = at.get(k);
      if (a && !parado) a.y += 120 * v;
    }
    const t = at.get(`texto:${d}`);
    if (t) t.alfa = 0;
    pontoNoMeio = [{ em: 0.46, p: { x: Math.min(W / 2 + 44, 240), y: cima.y, z: cima.z - 4 } }, { em: 0.8, p: { x: Math.min(W / 2 + 44, 240), y: cima.y, z: cima.z - 4 } }];
  }

  // fora dos andares, o que a chamada devolveu vai para a linha da saída
  if (ev.tipo === 'volta' && !andares) {
    const s = ev.de.andares[d].texto;
    const t = anda(parte(u, 0.1, 0.6));
    const fim = { x: 0, y: g.cb.y + g.cb.h / 2 - 60, z: 0 };
    const p = parado ? mesa : noMeio(mesa, fim, t);
    const bom = s === 'verdadeiro';
    const alfa = 1 - parte(u, 0.62, 0.8);
    soltos.push({ ...texto('', p, 0), forma: 'bloco', w: s.length * 36 * 0.6 + 44, h: 68, r: 14, alfa, verde: bom ? 1 : 0, camada: 80 });
    soltos.push(texto(s, p, 36, { alfa, camada: 91, ...(bom ? { verde: 2 } : {}) }));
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

  // projeção e desenho
  const proj = projetor(cam, tela, arranjo.vies, parado ? undefined : o.olhar);
  const tracos: Traco[] = [];
  const todos = [...at.values(), ...soltos].sort((a, b) => a.camada - b.camada || b.z - a.z);
  for (const a of todos) if (a.alfa > 0.004) desenhar(a, proj, tema, arranjo.vies, tracos, tela);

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

  legenda(ev, u, quando, linhaDoCodigo, o, tracos);
  return tracos;
}

function projetor(cam: Camera, tela: Tela, vies: number, olhar?: [number, number]) {
  const alto = tela.h - tela.topo - tela.base - 18;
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

function desenhar(a: Ator, proj: ReturnType<typeof projetor>, tema: Tema, vies: number, saida: Traco[], tela: Tela) {
  const f = proj.ver(a);
  // a face de cima pega luz; a de baixo fica na sombra
  const t = vies < 0 ? { ...tema, lado: misturar(tema.bloco, tema.tinta, 0.16) } : tema;
  const longe = (c: string) => misturar(c, t.fundo, a.apagado * 0.92);
  if (a.forma === 'chao') {
    saida.push({ o: 'lin', p: [[0, f.y], [tela.w, f.y]], c: t.borda, a: a.alfa, l: 1 });
    return;
  }
  if (a.forma === 'aresta') {
    const g = proj.ver({ x: a.x2, y: a.y2, z: 0 });
    saida.push({ o: 'lin', p: [[f.x, f.y], [g.x, g.y]], c: misturar(misturar(t.fraca, t.fundo, a.apagado * 0.95), t.verde, a.verde), a: a.alfa, l: Math.max(1.2, (a.w + 3 * a.verde) * f.s) });
    return;
  }
  if (a.forma === 'texto') {
    // sobre verde cheio o texto escurece (verde > 1)
    const c = a.verde > 1 ? t.noVerde : misturar(misturar(t.tinta, t.fundo, a.apagado * 0.72), t.verde, Math.min(1, a.verde));
    saida.push({ o: 'txt', s: a.texto, x: f.x, y: f.y + a.tam * f.s * 0.35, t: a.tam * f.s, f: a.mono ? 'm' : 'o', w: a.peso, c, a: a.alfa, al: a.anc });
    return;
  }
  const s = f.s;
  const frente = misturar(misturar(misturar(t.bloco, t.verde, 0.26 * a.usado), t.tinta, a.uso), t.verde, Math.min(1, a.verde));
  const tinta = contraste(frente, t.tinta) >= contraste(frente, t.noTinta) ? t.tinta : t.noTinta;
  const borda = misturar(misturar(t.borda, t.verde, Math.max(a.usado, a.verde)), t.tinta, a.uso);
  if (a.forma === 'disco') {
    const r = (a.w / 2) * s;
    if (a.oco > 0.5) saida.push({ o: 'cir', x: f.x, y: f.y, r, c: null, a: a.alfa, b: longe(t.fraca), bw: 1.6, tr: true });
    else {
      const lado = longe(misturar(misturar(t.lado, t.verde, 0.2 * a.usado), t.fraca, a.uso * 0.7));
      for (let i = 5; i > 0; i--) {
        const q = proj.ver({ ...a, z: a.z + (a.esp * i) / 5 });
        saida.push({ o: 'cir', x: q.x, y: q.y, r: (a.w / 2) * q.s, c: lado, a: a.alfa });
      }
      saida.push({ o: 'cir', x: f.x, y: f.y, r, c: longe(frente), a: a.alfa, b: longe(borda), bw: Math.max(1, (1.5 + a.usado) * s) });
    }
  } else {
    const [w, h] = [a.w * s, a.h * s];
    const [x, y] = [f.x - w / 2, f.y - h / 2];
    if (a.oco > 0.5) saida.push({ o: 'ret', x, y, w, h, r: a.r, c: null, a: a.alfa, b: longe(t.fraca), bw: 1.6, tr: true });
    else {
      if (a.esp > 0) {
        const q = proj.ver({ ...a, z: a.z + a.esp });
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
    saida.push({ o: 'txt', s: a.texto, x: f.x, y: y + a.tam * s * 0.35, t: a.tam * s, f: a.mono ? 'm' : 'o', w: a.peso, c: longe(tinta), a: a.alfa, al: 'c' });
  }
}

/** Embaixo: a linha que está rodando e o que ela fez, em português. */
function legenda(ev: Acontecimento, u: number, quando: number, linha: string, o: Opcoes, saida: Traco[]) {
  const { tela, tema, medir } = o;
  const estreita = tela.w < 700;
  // a legenda não disputa com a cena
  const beira = tela.h - tela.base - 8;
  for (let i = 0; i < 8; i++) saida.push({ o: 'ret', x: 0, y: beira - 28 + i * 3.5, w: tela.w, h: 3.5, r: 0, c: tema.fundo, a: (i + 1) / 9 });
  saida.push({ o: 'ret', x: 0, y: beira, w: tela.w, h: tela.h - beira, r: 0, c: tema.fundo, a: 1 });
  const larg = Math.min(820, tela.w - (estreita ? 36 : 80));
  const esq = (tela.w - larg) / 2;
  // a linha do código, com o pedaço que roda em destaque
  const recuo = linha.length - linha.trimStart().length;
  let [de, ate] = [Math.max(ev.trecho[0], recuo), Math.max(ev.trecho[1], recuo + 1)];
  let t = linha.trimEnd();
  let tam = estreita ? 16 : 19;
  const cabe = Math.floor(larg / (tam * 0.6));
  let ini = recuo;
  if (t.length - recuo > cabe) {
    tam = Math.max(estreita ? 13 : 15, larg / ((t.length - recuo) * 0.6));
    const n = Math.floor(larg / (tam * 0.6));
    if (t.length - recuo > n) {
      ini = Math.max(recuo, Math.min(de, t.length - n));
      t = t.slice(0, ini + n - 1) + (t.length > ini + n - 1 ? '…' : '');
    }
  }
  de = Math.max(ini, de);
  ate = Math.min(t.length, ate);
  const cw = tam * 0.6;
  const x0 = esq;
  const y0 = tela.h - tela.base + (estreita ? 22 : 28);
  const por = (a: number, b: number, c: string, w: number) => {
    if (b > a) saida.push({ o: 'txt', s: t.slice(a, b), x: x0 + (a - ini) * cw, y: y0, t: tam, f: 'm', w, c, a: 1, al: 'e' });
  };
  por(ini, de, tema.fraca, 400);
  por(de, ate, tema.tinta, 600);
  por(ate, t.length, tema.fraca, 400);
  // a frase
  const T = estreita ? 20 : 25;
  const cheia = (ev.frase[0] + ev.frase[1]).trim();
  const linhas = quebrar(cheia, T, 500, larg, medir);
  let lidos = 0;
  const corte = ev.frase[1] ? ev.frase[0].trimEnd().length : Infinity;
  const entra = 0.4 + 0.6 * parte(u, 0, 0.05);
  const depois = parte(u, quando, quando + 0.08);
  linhas.forEach((l, i) => {
    const x = esq;
    const y = y0 + (estreita ? 34 : 44) + i * T * 1.32;
    const k = Math.min(l.texto.length, Math.max(0, corte - lidos));
    const [a, b] = [l.texto.slice(0, k), l.texto.slice(k)];
    if (a) saida.push({ o: 'txt', s: a, x, y, t: T, f: 'o', w: 500, c: tema.tinta, a: entra, al: 'e' });
    if (b.trim()) saida.push({ o: 'txt', s: b.trimStart(), x: x + medir(a + b.slice(0, b.length - b.trimStart().length), T, 500), y, t: T, f: 'o', w: 500, c: tema.tinta, a: depois, al: 'e' });
    lidos += l.texto.length + 1;
  });
}
