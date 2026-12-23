// Encaixe do diagrama gerado de novo no que já estava na lousa.
//
// Quem já existia fica onde estava. Quem é novo vem do gerador com a posição de um
// desenho feito do zero, que pode cair em cima de outra caixa: aqui ele vai para um
// lugar livre, abaixo da classe mãe quando ela existe. Uma caixa que cresceu (um
// método a mais) empurra só as que passaria a cobrir.
import type { Diagrama, Ligacao, No } from './modelo';

export interface Caixa { x: number; y: number; l: number; a: number }

/** Espaço mínimo entre duas caixas e a distância da filha até a mãe (a mesma do gerador). */
const FOLGA = 24;
const ENTRE_CAMADAS = 64;

/** Nestes a posição é tempo: a linha de vida e a altura vêm da execução. */
const COM_TEMPO = new Set(['sequencia', 'tempo']);
/** Da ligação que mais manda no lugar da filha para a que menos manda. */
const HERANCA = ['heranca', 'generalizacao_uc', 'realizacao'];

const cobre = (a: Caixa, b: Caixa, folga = 0) =>
  a.x < b.x + b.l + folga && b.x < a.x + a.l + folga && a.y < b.y + b.a + folga && b.y < a.y + a.a + folga;

function mover(d: Diagrama, n: No, dx: number, dy: number) {
  if (!dx && !dy) return;
  n.x += dx;
  n.y += dy;
  for (const f of d.nos) if (f.pai === n.id && f !== n) mover(d, f, dx, dy);
}

/** O lugar livre mais perto de `alvo`, na mesma altura e sem passar da borda esquerda. */
function lugarLivre(alvo: Caixa, ocupados: Caixa[], borda: number): number {
  const livre = (x: number) => !ocupados.some((o) => cobre({ ...alvo, x }, o, FOLGA));
  if (livre(alvo.x)) return alvo.x;
  let melhor = Infinity;
  for (const o of ocupados) {
    for (const x of [o.x + o.l + FOLGA, o.x - alvo.l - FOLGA]) {
      if (x >= borda && Math.abs(x - alvo.x) < Math.abs(melhor - alvo.x) && livre(x)) melhor = x;
    }
  }
  return melhor;
}

/** As caixas que cresceram afastam, para a direita ou para baixo, as que não cobriam antes. */
function afastar(d: Diagrama, nos: No[], antes: Map<string, Caixa>) {
  for (let volta = 0; volta < nos.length; volta++) {
    let mudou = false;
    for (const a of nos) {
      for (const b of nos) {
        const va = antes.get(a.id)!;
        const vb = antes.get(b.id)!;
        if (a === b || !cobre(a, b) || cobre(va, vb)) continue;
        const direita = vb.x - (va.x + va.l);
        const baixo = vb.y - (va.y + va.a);
        if (baixo >= 0) mover(d, b, 0, a.y + a.a + Math.min(FOLGA, baixo) - b.y);
        else if (direita >= 0) mover(d, b, a.x + a.l + Math.min(FOLGA, direita) - b.x, 0);
        else continue;
        mudou = true;
      }
    }
    if (!mudou) return;
  }
}

/**
 * Põe em lugar livre os nós de `d` que não estão em `antes` (as caixas de quem já
 * estava na lousa, pelo id em `d`), mudando `d`.
 */
export function encaixar(d: Diagrama, antes: Map<string, Caixa>) {
  if (COM_TEMPO.has(d.tipo) || !antes.size) return;
  const irmaos = d.nos.filter((n) => !n.pai);
  const ficam = irmaos.filter((n) => antes.has(n.id));
  if (!ficam.length) return;
  afastar(d, ficam, antes);

  const borda = Math.min(...ficam.map((n) => n.x));
  const topo = Math.min(...ficam.map((n) => n.y));
  const postos = new Map(ficam.map((n) => [n.id, n]));
  const novos = irmaos.filter((n) => !antes.has(n.id)).sort((a, b) => a.y - b.y || a.x - b.x);
  for (const n of novos) {
    const alvo: Caixa = { x: n.x, y: n.y, l: n.l, a: n.a };
    const daMae = HERANCA.map((tipo) => d.ligacoes.find((g) => g.tipo === tipo && g.de === n.id && g.para !== n.id && postos.has(g.para))).find(Boolean);
    if (daMae) {
      const m = postos.get(daMae.para)!;
      alvo.x = m.x + (m.l - n.l) / 2;
      alvo.y = m.y + m.a + ENTRE_CAMADAS;
    }
    alvo.x = Math.max(borda, alvo.x);
    alvo.y = Math.max(topo, alvo.y);
    const x = lugarLivre(alvo, [...postos.values()], borda);
    mover(d, n, Math.round(x) - n.x, Math.round(alvo.y) - n.y);
    postos.set(n.id, n);
  }
}

/**
 * Acerta as dobras das ligações depois de encaixar. As do gerador só valem se as duas
 * pontas andaram juntas; entre caixas que já estavam ligadas ficam as dobras de antes.
 * `gerado` é onde o gerador pôs cada nó e `chave` identifica um nó nos dois diagramas.
 */
export function religar(d: Diagrama, antigo: Diagrama, gerado: Map<string, { x: number; y: number }>, chave: (n: No) => string) {
  if (COM_TEMPO.has(d.tipo)) return;
  const porPar = (x: Diagrama) => {
    const nos = new Map(x.nos.map((n) => [n.id, chave(n)]));
    const vezes = new Map<string, number>();
    return x.ligacoes.map((g): [string, Ligacao] => {
      const par = [g.tipo, nos.get(g.de), nos.get(g.para)].join('\u0000');
      const vez = vezes.get(par) ?? 0;
      vezes.set(par, vez + 1);
      return [`${par}\u0000${vez}`, g];
    });
  };
  const antes = new Map(porPar(antigo));
  const nos = new Map(d.nos.map((n) => [n.id, n]));
  const andou = (id: string) => {
    const n = nos.get(id);
    const g = gerado.get(id);
    return n && g ? [n.x - g.x, n.y - g.y] : [0, 0];
  };
  for (const [par, g] of porPar(d)) {
    const velha = antes.get(par);
    const [ax, ay] = andou(g.de) as [number, number];
    const [bx, by] = andou(g.para) as [number, number];
    if (velha) {
      if (velha.pontos) g.pontos = structuredClone(velha.pontos);
      else delete g.pontos;
    } else if (g.pontos && (ax !== bx || ay !== by)) delete g.pontos;
    else if (g.pontos) g.pontos = g.pontos.map(([x, y]) => [x + ax, y + ay]);
  }
}
