// Desenho dos diagramas do site a partir da saída de `gandr diagrama`.
//
// O texto de cada diagrama vem dos arquivos .mmd em trechos/, gerados pelo
// próprio Gandr (scripts/verificar-trechos.mjs confere que continuam iguais).
// Aqui só se decide a posição de cada caixa e o traço.

import { escapar } from './realce';

export interface Membro {
  texto: string; // "+ titular: texto"
}
export interface ClasseUml {
  nome: string;
  atributos: Membro[];
  metodos: Membro[];
}
export interface DiagramaClasses {
  classes: ClasseUml[];
  herancas: [string, string][]; // [mãe, filha]
}

/** Lê um classDiagram do Mermaid como o Gandr escreve. */
export function lerClasses(mmd: string): DiagramaClasses {
  const classes: ClasseUml[] = [];
  const herancas: [string, string][] = [];
  let atual: ClasseUml | null = null;
  for (const bruta of mmd.split('\n')) {
    const l = bruta.trim();
    const abre = /^class (\w+)\[.*\] \{$/.exec(l);
    if (abre) {
      atual = { nome: abre[1], atributos: [], metodos: [] };
      classes.push(atual);
      continue;
    }
    if (l === '}') {
      atual = null;
      continue;
    }
    const her = /^(\w+) <\|-- (\w+)$/.exec(l);
    if (her) {
      herancas.push([her[1], her[2]]);
      continue;
    }
    if (atual && l) {
      const vis = l[0];
      const resto = l.slice(1);
      const texto = `${vis} ${resto}`;
      const metodo = resto.includes('(') || resto.startsWith('obter ') || resto.startsWith('definir ');
      (metodo ? atual.metodos : atual.atributos).push({ texto });
    }
  }
  return { classes, herancas };
}

export interface NoFluxo {
  id: string;
  forma: 'terminal' | 'acao' | 'decisao' | 'es';
  linhas: string[];
}
export interface ArestaFluxo {
  de: string;
  para: string;
  rotulo?: string;
}

/** Lê um flowchart do Mermaid como o Gandr escreve. */
export function lerFluxo(mmd: string): { nos: Map<string, NoFluxo>; arestas: ArestaFluxo[] } {
  const nos = new Map<string, NoFluxo>();
  const arestas: ArestaFluxo[] = [];
  const limpar = (s: string) =>
    s
      .replace(/#lt;/g, '<')
      .replace(/#gt;/g, '>')
      .split('<br/>');
  for (const bruta of mmd.split('\n')) {
    const l = bruta.trim();
    let m = /^(n\d+)\(\["(.*)"\]\)$/.exec(l);
    if (m) {
      nos.set(m[1], { id: m[1], forma: 'terminal', linhas: limpar(m[2]) });
      continue;
    }
    m = /^(n\d+)\{"(.*)"\}$/.exec(l);
    if (m) {
      nos.set(m[1], { id: m[1], forma: 'decisao', linhas: limpar(m[2]) });
      continue;
    }
    m = /^(n\d+)\[\/"(.*)"\/\]$/.exec(l);
    if (m) {
      nos.set(m[1], { id: m[1], forma: 'es', linhas: limpar(m[2]) });
      continue;
    }
    m = /^(n\d+)\["(.*)"\]$/.exec(l);
    if (m) {
      nos.set(m[1], { id: m[1], forma: 'acao', linhas: limpar(m[2]) });
      continue;
    }
    m = /^(n\d+) -->(?:\|"(.*)"\|)? (n\d+)$/.exec(l);
    if (m) arestas.push({ de: m[1], para: m[3], rotulo: m[2] });
  }
  return { nos, arestas };
}

// ---------------------------------------------------------------- classes

const LH = 22; // altura de uma linha de membro
const CAB = 38; // altura do cabeçalho
const PAD = 10;

export function alturaDaClasse(c: ClasseUml): number {
  return CAB + PAD * 2 + c.atributos.length * LH + PAD * 2 + c.metodos.length * LH;
}

/**
 * SVG do diagrama de classes, com a mãe em cima e a filha embaixo.
 * Cada parte tem data-parte para a animação do herói e da história:
 * "Conta", "Conta.a0", "Conta.m1", "heranca".
 */
export function svgClasses(d: DiagramaClasses, largura = 360): string {
  const x = 20;
  const gap = 74;
  let y = 16;
  const caixas: { c: ClasseUml; y: number; h: number }[] = [];
  for (const c of d.classes) {
    const h = alturaDaClasse(c);
    caixas.push({ c, y, h });
    y += h + gap;
  }
  const alturaTotal = y - gap + 16;
  const partes: string[] = [];
  for (const { c, y: y0, h } of caixas) {
    const linhas: string[] = [];
    let yy = y0 + CAB + PAD;
    const sep1 = y0 + CAB;
    c.atributos.forEach((a, i) => {
      linhas.push(
        `<text class="d-membro" data-parte="${c.nome}.a${i}" x="${x + 16}" y="${yy + 15}">${escapar(a.texto)}</text>`,
      );
      yy += LH;
    });
    yy += PAD;
    const sep2 = yy;
    yy += PAD;
    c.metodos.forEach((m, i) => {
      linhas.push(
        `<text class="d-membro" data-parte="${c.nome}.m${i}" x="${x + 16}" y="${yy + 15}">${escapar(m.texto)}</text>`,
      );
      yy += LH;
    });
    partes.push(`
      <g class="d-classe" data-parte="${c.nome}">
        <rect class="d-caixa" x="${x}" y="${y0}" width="${largura}" height="${h}" rx="10" />
        <rect class="d-cab" x="${x}" y="${y0}" width="${largura}" height="${CAB}" rx="10" />
        <rect class="d-cab" x="${x}" y="${y0 + CAB - 10}" width="${largura}" height="10" />
        <text class="d-nome" x="${x + largura / 2}" y="${y0 + 25}" text-anchor="middle">${escapar(c.nome)}</text>
        <line class="d-sep" x1="${x}" x2="${x + largura}" y1="${sep1}" y2="${sep1}" />
        <line class="d-sep" x1="${x}" x2="${x + largura}" y1="${sep2}" y2="${sep2}" />
      </g>
      ${linhas.join('')}`);
  }
  for (const [mae, filha] of d.herancas) {
    const a = caixas.find((k) => k.c.nome === mae);
    const b = caixas.find((k) => k.c.nome === filha);
    if (!a || !b) continue;
    const cx = x + largura / 2;
    const yTopo = a.y + a.h;
    const yBase = b.y;
    partes.push(`
      <g class="d-heranca" data-parte="heranca">
        <path class="d-traco" pathLength="1" d="M${cx} ${yBase} V${yTopo + 14}" />
        <path class="d-seta-oca" d="M${cx} ${yTopo} l-9 15 h18 z" />
        <text class="d-rotulo" x="${cx + 16}" y="${(yTopo + yBase) / 2 + 5}">herda</text>
      </g>`);
  }
  return `<svg class="diagrama diagrama-classes" viewBox="0 0 ${largura + 40} ${alturaTotal}" role="img" aria-label="Diagrama de classes: ${d.classes
    .map((c) => c.nome)
    .join(', ')}">${partes.join('')}</svg>`;
}

// ---------------------------------------------------------------- fluxo

interface Pos {
  cx: number;
  cy: number;
  w: number;
  h: number;
}

// Posições do fluxograma da busca binária (busca.fluxo.mmd).
const POS_BUSCA: Record<string, Pos> = {
  n0: { cx: 250, cy: 30, w: 280, h: 38 },
  n1: { cx: 250, cy: 100, w: 280, h: 54 },
  n2: { cx: 250, cy: 184, w: 220, h: 64 },
  n3: { cx: 250, cy: 268, w: 280, h: 38 },
  n4: { cx: 250, cy: 344, w: 220, h: 62 },
  n6: { cx: 250, cy: 444, w: 220, h: 62 },
  n7: { cx: 120, cy: 532, w: 190, h: 38 },
  n8: { cx: 384, cy: 532, w: 170, h: 38 },
  n5: { cx: 510, cy: 344, w: 150, h: 38 },
  n9: { cx: 510, cy: 184, w: 150, h: 38 },
  n10: { cx: 510, cy: 616, w: 120, h: 38 },
};

// Caminho de cada aresta, na ordem em que o Mermaid as lista.
const CAMINHOS_BUSCA: Record<string, { d: string; rx?: number; ry?: number }> = {
  'n0-n1': { d: 'M250 49 V73' },
  'n1-n2': { d: 'M250 127 V152' },
  'n2-n3': { d: 'M250 216 V249', rx: 262, ry: 238 },
  'n3-n4': { d: 'M250 287 V313' },
  'n4-n5': { d: 'M360 344 H435', rx: 384, ry: 336 },
  'n4-n6': { d: 'M250 375 V413', rx: 262, ry: 400 },
  'n6-n7': { d: 'M140 444 H120 V513', rx: 96, ry: 470 },
  'n6-n8': { d: 'M360 444 H384 V513', rx: 396, ry: 470 },
  'n7-n2': { d: 'M120 551 V584 H40 V184 H140' },
  'n8-n2': { d: 'M384 551 V584 H120' },
  'n2-n9': { d: 'M360 184 H435', rx: 384, ry: 176 },
  'n5-n10': { d: 'M510 363 V597' },
  'n9-n10': { d: 'M585 184 H598 V616 H570' },
};

function formaFluxo(n: NoFluxo, p: Pos): string {
  const { cx, cy, w, h } = p;
  if (n.forma === 'terminal') {
    return `<rect class="d-term" x="${cx - w / 2}" y="${cy - h / 2}" width="${w}" height="${h}" rx="${h / 2}" />`;
  }
  if (n.forma === 'decisao') {
    return `<path class="d-dec" d="M${cx} ${cy - h / 2} L${cx + w / 2} ${cy} L${cx} ${cy + h / 2} L${cx - w / 2} ${cy} Z" />`;
  }
  return `<rect class="d-acao" x="${cx - w / 2}" y="${cy - h / 2}" width="${w}" height="${h}" rx="6" />`;
}

export function svgFluxoBusca(mmd: string): string {
  const { nos, arestas } = lerFluxo(mmd);
  const partes: string[] = [];
  // arestas primeiro, para ficarem por baixo das caixas
  arestas.forEach((a, i) => {
    const c = CAMINHOS_BUSCA[`${a.de}-${a.para}`];
    if (!c) return;
    const juncao = a.de === 'n8' && a.para === 'n2';
    partes.push(`<g class="d-aresta" data-ordem="${i}">
      <path class="d-traco" pathLength="1" d="${c.d}" ${juncao ? '' : 'marker-end="url(#seta-fluxo)"'} />
      ${a.rotulo && c.rx ? `<text class="d-rotulo" x="${c.rx}" y="${c.ry}">${escapar(a.rotulo)}</text>` : ''}
    </g>`);
  });
  const ordem = ['n0', 'n1', 'n2', 'n3', 'n4', 'n5', 'n6', 'n7', 'n8', 'n9', 'n10'];
  for (const id of ordem) {
    const n = nos.get(id);
    const p = POS_BUSCA[id];
    if (!n || !p) continue;
    const textos = n.linhas
      .map((t, k) => {
        const dy = (k - (n.linhas.length - 1) / 2) * 18;
        return `<text class="d-no-texto${n.forma === 'terminal' ? ' d-no-term' : ''}" x="${p.cx}" y="${p.cy + dy + 4.5}" text-anchor="middle">${escapar(t)}</text>`;
      })
      .join('');
    partes.push(`<g class="d-no" data-no="${id}">${formaFluxo(n, p)}${textos}</g>`);
  }
  return `<svg class="diagrama diagrama-fluxo" viewBox="0 0 620 650" role="img" aria-label="Fluxograma da função buscaBinaria">
    <defs><marker id="seta-fluxo" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 z" class="d-ponta" /></marker></defs>
    ${partes.join('')}</svg>`;
}

// ---------------------------------------------------------------- sequência

export interface MensagemSeq {
  de: string;
  para: string;
  texto: string;
  retorno: boolean;
}

interface Participante {
  id: string;
  nome: string;
  criado: boolean;
}

type PassoSeq = { tipo: 'msg'; m: MensagemSeq } | { tipo: 'ativa' | 'desativa'; id: string };

/** Lê um sequenceDiagram do Mermaid como o Gandr escreve. */
export function lerSequencia(mmd: string): { participantes: Participante[]; passos: PassoSeq[] } {
  const participantes: Participante[] = [];
  const passos: PassoSeq[] = [];
  for (const bruta of mmd.split('\n')) {
    const l = bruta.trim();
    let m = /^(create )?participant (\w+) as (.+)$/.exec(l);
    if (m) {
      participantes.push({ id: m[2], nome: m[3], criado: !!m[1] });
      continue;
    }
    m = /^(\w+)(-->>|->>)(\w+): (.*)$/.exec(l);
    if (m) {
      passos.push({ tipo: 'msg', m: { de: m[1], para: m[3], texto: m[4], retorno: m[2] === '-->>' } });
      continue;
    }
    m = /^(activate|deactivate) (\w+)$/.exec(l);
    if (m) passos.push({ tipo: m[1] === 'activate' ? 'ativa' : 'desativa', id: m[2] });
  }
  return { participantes, passos };
}

/**
 * SVG do diagrama de sequência. Cada mensagem tem data-msg (na ordem do
 * arquivo) e cada barra de ativação data-ativa com a mensagem que a abriu.
 * O participante criado durante a execução nasce na altura da mensagem que o
 * cria, como na UML.
 */
export function svgSequencia(mmd: string): string {
  const { participantes, passos } = lerSequencia(mmd);
  const largura = 560;
  const colX = new Map<string, number>();
  participantes.forEach((p, i) => colX.set(p.id, 110 + i * 300));
  const cabH = 40;
  const topo = 24;
  const topoCriado = new Map<string, number>();
  const pilhas = new Map<string, { y: number; msg: number }[]>();
  const barras: { id: string; y0: number; y1: number; nivel: number; msg: number }[] = [];
  const msgs: { m: MensagemSeq; y: number; i: number }[] = [];
  let y = topo + cabH + 26;
  let ultima = -1;
  const criados = new Set<number>();
  for (const passo of passos) {
    if (passo.tipo === 'msg') {
      const p = participantes.find((k) => k.id === passo.m.para);
      const propria = passo.m.de === passo.m.para;
      y += propria ? 30 : 44;
      ultima = msgs.length;
      msgs.push({ m: passo.m, y, i: ultima });
      if (p?.criado && !topoCriado.has(p.id)) {
        topoCriado.set(p.id, y - cabH / 2);
        criados.add(ultima);
        y += cabH / 2;
      }
      if (propria) y += 18;
    } else if (passo.tipo === 'ativa') {
      const pilha = pilhas.get(passo.id) ?? [];
      const base = msgs[ultima]?.y ?? y;
      const caixa = topoCriado.has(passo.id) ? topoCriado.get(passo.id)! + cabH : 0;
      const ehPropria = msgs[ultima]?.m.de === msgs[ultima]?.m.para;
      pilha.push({ y: Math.max(ehPropria ? base + 18 : base, caixa), msg: ultima });
      pilhas.set(passo.id, pilha);
    } else {
      const pilha = pilhas.get(passo.id) ?? [];
      const ab = pilha.pop();
      if (!ab) continue;
      const fim = Math.max(ab.y + 22, y + 10);
      barras.push({ id: passo.id, y0: ab.y, y1: fim, nivel: pilha.length, msg: ab.msg });
      y = fim;
    }
  }
  const altura = y + 40;
  const partes: string[] = [];
  for (const p of participantes) {
    const x = colX.get(p.id)!;
    const yc = topoCriado.get(p.id) ?? topo;
    const w = Math.max(120, p.nome.length * 8.6 + 32);
    partes.push(`<g class="s-part" data-part="${p.id}">
      <rect class="d-caixa" x="${x - w / 2}" y="${yc}" width="${w}" height="${cabH}" rx="8" />
      <text class="d-nome s-nome" x="${x}" y="${yc + 25}" text-anchor="middle">${escapar(p.nome)}</text>
      <path class="s-vida" pathLength="1" d="M${x} ${yc + cabH} V${altura - 16}" />
    </g>`);
  }
  for (const b of barras) {
    const x = colX.get(b.id)! - 6 + b.nivel * 8;
    partes.push(`<rect class="s-ativa" data-ativa="${b.msg}" x="${x}" y="${b.y0}" width="12" height="${b.y1 - b.y0}" rx="2" />`);
  }
  for (const { m, y: ym, i } of msgs) {
    const x1 = colX.get(m.de)!;
    const x2 = colX.get(m.para)!;
    const texto = escapar(m.texto);
    if (m.de === m.para) {
      const x = x1 + 6;
      partes.push(`<g class="s-msg" data-msg="${i}">
        <path class="d-traco" pathLength="1" d="M${x} ${ym} h34 v18 h-26" marker-end="url(#seta-seq)" />
        <text class="s-texto" x="${x + 42}" y="${ym + 13}">${texto}</text>
      </g>`);
      continue;
    }
    const dir = x2 > x1 ? 1 : -1;
    const ini = x1 + dir * 6;
    const alvo = participantes.find((k) => k.id === m.para)!;
    const meiaCaixa = criados.has(i) ? Math.max(120, alvo.nome.length * 8.6 + 32) / 2 : 6;
    const fim = x2 - dir * meiaCaixa;
    partes.push(`<g class="s-msg${m.retorno ? ' s-retorno' : ''}" data-msg="${i}">
      <path class="d-traco${m.retorno ? ' s-tracejado' : ''}" pathLength="1" d="M${ini} ${ym} H${fim}" marker-end="url(#seta-seq${m.retorno ? '-aberta' : ''})" />
      <text class="s-texto" x="${(ini + fim) / 2}" y="${ym - 8}" text-anchor="middle">${texto}</text>
    </g>`);
  }
  return `<svg class="diagrama diagrama-sequencia" viewBox="0 0 ${largura} ${altura}" role="img" aria-label="Diagrama de sequência: ${participantes
    .map((p) => p.nome)
    .join(', ')}">
    <defs>
      <marker id="seta-seq" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 z" class="d-ponta" /></marker>
      <marker id="seta-seq-aberta" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M1 1 L9 5 L1 9" class="s-ponta-aberta" /></marker>
    </defs>
    ${partes.join('')}</svg>`;
}
