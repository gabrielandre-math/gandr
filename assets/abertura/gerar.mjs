// Gera a abertura do README: a logo com os dez mascotes, em SVG que se mexe sozinho.
// Quem atua é o motor do editor (web/ui/src/explicar/mascotes). Ele roda aqui sem navegador, num canvas
// que só anota o contorno de cada quadro, e o que mudou vira animação do próprio SVG. O GitHub não roda
// script no README, mas toca essa animação.
//
//   node --experimental-transform-types assets/abertura/gerar.mjs
//
// Usa só o Node 22, sem outros pacotes. Faz oito arquivos: computador e celular, claro e escuro, e a versão
// parada de cada um, para quem pede menos movimento.
import { registerHooks } from 'node:module';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = join(aqui, '../..');

// ===== o que o motor espera de um navegador ==================================
registerHooks({
  resolve(nome, onde, segue) {
    if (nome.startsWith('.') && onde.parentURL) {
      const base = fileURLToPath(new URL(nome, onde.parentURL));
      for (const fim of ['.ts', '/index.ts']) if (existsSync(base + fim)) return segue(pathToFileURL(base + fim).href, onde);
    }
    return segue(nome, onde);
  },
});
let quadroDoMotor = null, sorte = 0;
globalThis.requestAnimationFrame = (f) => ((quadroDoMotor = f), 1);
globalThis.document = { hidden: false, addEventListener() {} };
globalThis.addEventListener = () => {};
globalThis.devicePixelRatio = 1;
globalThis.Path2D = class {};
Math.random = () => { sorte = (sorte * 1103515245 + 12345) % 2147483648; return sorte / 2147483648; }; // sempre a mesma gravação
await import(pathToFileURL(join(raiz, 'web/ui/src/explicar/mascotes/solto.ts')).href);
const { FICHAS, SALTO, trajeto, criar } = globalThis.Mascotes;

/** Um canvas que anota, na ordem em que o motor pinta: a folha da pasta, as bolinhas, o corpo e os olhos. */
function anotador(lado) {
  let caminho = [], partes = [], tudo;
  const ponto = (x, y) => { if (!partes.length) partes.push([]); partes.at(-1).push([x, y]); };
  const ctx = {
    fillStyle: '', strokeStyle: '', globalAlpha: 1,
    save() {}, restore() {}, clip() {}, rect() {}, ellipse() {}, closePath() {},
    clearRect() { tudo = cv.quadro = { corpo: null, dobra: 0, olhos: [], bolas: [], folha: null, riscos: [] }; },
    beginPath() { partes = []; caminho = null; },
    moveTo(x, y) { partes.push([[x, y]]); },
    lineTo: ponto,
    quadraticCurveTo(x, y) { if (caminho?.tipo !== 'curva') { caminho = { tipo: 'curva' }; partes = [[]]; } ponto(x, y); },
    arc(x, y, r) { caminho = { tipo: 'bola', x, y, r }; },
    fill() {
      if (caminho?.tipo === 'bola') tudo.bolas.push([caminho.x, caminho.y, caminho.r * ctx.globalAlpha ** 0.5]);
      else if (ctx.fillStyle === '#fff') tudo.olhos.push(partes[0]);
      else if (ctx.fillStyle === '#d3ecff') tudo.folha = partes[0];
      else tudo.corpo = partes;
    },
    stroke() {
      if (ctx.strokeStyle === '#9ccdf2') tudo.riscos.push(partes[0]);
      else if (tudo.corpo) tudo.dobra = ctx.lineWidth;
    },
  };
  const cv = { width: 0, height: 0, clientWidth: lado, clientHeight: lado, isConnected: true, style: {}, getContext: () => ctx, getBoundingClientRect: () => ({ left: 0, top: 0, width: lado, height: lado }) };
  return cv;
}

// ===== a cena ================================================================
const DURA = 12, FPS = 60, EMENDA = 0.7;
const LOGO = readFileSync(join(raiz, 'site/proposta/logo.js'), 'utf8').match(/letras: `(.*?)`/s)[1];
const LETRAS = [...LOGO.matchAll(/ d="([^"]+)"/g)].map((m) => m[1]);
const CORES = { claro: { tinta: '#161614', broto: '#1f9e66', fundo: '#ffffff' }, escuro: { tinta: '#f4f2ee', broto: '#34c27f', fundo: '#0d1117' } };

// de pé sobre as letras: [quem, letra, x e y na logo, tamanho]; os outros ficam no chão
const EM_CIMA = [['gomo', 0, 292, -535], ['astro', 1, 868, -537], ['degrau', 2, 1430, -537], ['seta', 3, 2126, -727], ['zero', 4, 2562, -537]];
const PALCOS = {
  computador: { logo: 0.176, x: 250, chao: 262, e: 37, chaoDe: { pasta: [80, 262, 47], pilha: [190, 262, 44], balao: [912, 262, 46], mais: [1026, 262, 46] } },
  celular: { logo: 0.158, x: 20, chao: 226, e: 34, chaoDe: { balao: [80, 412, 52], pasta: [222, 412, 52], pilha: [364, 412, 50], mais: [506, 412, 52] } },
};
/** Tudo no dobro do tamanho: os pontos caem mais perto do lugar certo quando viram números inteiros. */
const dobro = (p) => ({ logo: p.logo * 2, x: p.x * 2, chao: p.chao * 2, e: p.e * 2, chaoDe: Object.fromEntries(Object.entries(p.chaoDe).map(([q, v]) => [q, v.map((n) => n * 2)])) });
const BROTO = { x: 3034, y: 11, e: 346, fundo: 0.37 }; // o lugar do ponto, como na logo da página

/** Quem faz o quê e quando, em segundos. */
const ROTEIRO = [
  // cada um pula na sua vez, da esquerda para a direita, até o Broto
  [0.7, 'pasta', 'pulo'], [0.86, 'pilha', 'pulo'], [1.05, 'gomo', 'surpreso'], [1.2, 'astro', 'pulo'], [1.36, 'degrau', 'pulo'], [1.5, 'seta', 'pulo'], [1.66, 'zero', 'pulo'],
  // o Broto cai com peso, e as letras jogam todo mundo para cima
  [3.02, 'balao', 'surpreso'], [3.06, 'zero', 'surpreso'], [3.1, 'seta', 'surpreso'], [3.12, 'mais', 'surpreso'], [3.16, 'degrau', 'surpreso'], [3.22, 'astro', 'surpreso'], [3.3, 'pilha', 'surpreso'], [3.38, 'pasta', 'surpreso'],
  // ele cumprimenta, e cada um responde do seu jeito
  [4.5, 'broto', 'cumprimenta'], [4.9, 'astro', 'cumprimenta'], [5, 'pasta', 'ideia'], [5.1, 'mais', 'cumprimenta'], [5.2, 'degrau', 'aceno'], [5.5, 'balao', 'cumprimenta'], [5.6, 'pilha', 'ideia'], [5.7, 'gomo', 'aceno'], [5.8, 'zero', 'ideia'], [5.9, 'seta', 'cumprimenta'],
  [7.9, 'broto', 'comemora'], [8, 'astro', 'comemora'], [8.05, 'zero', 'comemora'], [8.1, 'gomo', 'orgulhoso'], [8.15, 'degrau', 'comemora'], [8.2, 'pilha', 'comemora'], [8.25, 'seta', 'comemora'], [8.3, 'mais', 'comemora'], [8.35, 'pasta', 'comemora'], [8.4, 'balao', 'ideia'], [10.3, 'balao', 'pulo'],
];
const PULO = { em: 2.1, dura: 1.18, alto: 1.5 }; // o do Broto: a altura é em tamanhos dele
const BATE = PULO.em + PULO.dura * SALTO.cai;
/** Quanto a letra desce ou sobe em `t`, em pixels: sente quem pula em cima dela e a queda do Broto. */
function letra(i, t, e) {
  const mola = (q, n) => (q > 0 && q < 1.1 ? n * Math.exp(-q * 5.5) * Math.sin(q * 17) : 0);
  const pulo = ROTEIRO.find((r) => r[1] === EM_CIMA[i][0] && r[2] === 'pulo');
  return (pulo ? mola(t - pulo[0] - 0.5, e * 0.12) : 0) - mola(t - BATE - (4 - i) * 0.05, e * (0.3 + i * 0.06));
}

/** Roda a cena no motor e devolve, quadro a quadro, onde está cada coisa. */
function gravar(p) {
  sorte = 7;
  const u = p.logo, na = (x, y) => [p.x + (x - 38) * u, p.chao + y * u];
  const atores = [
    ...Object.entries(p.chaoDe).map(([quem, [x, y, e]]) => ({ quem, x, y, e })),
    ...EM_CIMA.map(([quem, i, x, y]) => ({ quem, i, e: p.e, x: na(x, y)[0], y: na(x, y)[1] + 1 })),
    { quem: 'broto', x: na(BROTO.x)[0], y: na(0, BROTO.y)[1] + BROTO.fundo * BROTO.e * u, e: BROTO.e * u },
  ];
  for (const a of atores) {
    const lado = a.e * 2.64, f = FICHAS[a.quem];
    a.cv = anotador(lado);
    a.eu = criar(a.cv, { quem: a.quem, sombra: false, folga: 1.2, seguir: false });
    a.dx = a.x - lado / 2; a.dy = a.y - (lado / 2 + ((f.alto - f.chao) / 2) * a.e);
    a.quadros = [];
  }
  let relogio = 0;
  const antes = 3, feitos = new Set(), pousos = LETRAS.map(() => []);
  for (let n = -antes * FPS; n < DURA * FPS; n++) {
    const t = n / FPS;
    ROTEIRO.forEach((r, i) => { if (t >= r[0] && !feitos.has(i)) { feitos.add(i); atores.find((a) => a.quem === r[1]).eu.estado(r[2]); } });
    const broto = atores.at(-1), k = (t - PULO.em) / PULO.dura;
    if (k >= 0 && k < 1) broto.eu.acao('saltar', k, { lado: 1, forca: 1, cara: 'feliz' });
    else if (k >= 1 && !feitos.has('caiu')) { feitos.add('caiu'); broto.eu.acao(null); }
    for (const a of atores) { a.eu.m.proxima = Infinity; if (t < 0.3) a.eu.m.pisca = 1.4; } // parado, sem as graças ao acaso; e o primeiro quadro, de olhos abertos
    relogio += 1000 / FPS;
    const f = quadroDoMotor; quadroDoMotor = null; f?.(relogio);
    if (n < -EMENDA * FPS) continue;
    LETRAS.forEach((_, i) => pousos[i].push(letra(i, t, p.e)));
    for (const a of atores) {
      const sobe = a.i !== undefined ? letra(a.i, t, p.e) : a === broto && k >= 0 && k < 1 ? -trajeto(k).y * PULO.alto * a.e : 0;
      a.quadros.push(medida(a.cv.quadro, a, sobe));
    }
  }
  for (const a of atores) a.eu.destruir();
  let [x0, y0, x1, y1] = [1e9, 1e9, -1e9, -1e9];
  for (const a of atores) for (const q of a.quadros) for (const n in q) if (n !== 'dobra' && q[n]) for (let i = 0; i + 1 < q[n].length; i += 2) { x0 = Math.min(x0, q[n][i]); x1 = Math.max(x1, q[n][i]); y0 = Math.min(y0, q[n][i + 1]); y1 = Math.max(y1, q[n][i + 1]); }
  y1 = Math.max(y1, (p.chao + 242 * u) * 10); // a perna do g
  const m = 80, vista = [x0 - m, y0 - m, x1 - x0 + 2 * m, y1 - y0 + 2 * m].map(Math.round); // o quadro é o tamanho exato do que eles ocupam
  return { atores, pousos, vista };
}

// ===== de quadros a números ==================================================
/** Reparte um contorno em `n` pontos, sempre os mesmos. */
const escolher = (ps, n) => Array.from({ length: n }, (_, i) => ps[Math.floor((i * ps.length) / n)]);
/** O olho tem dois lados e duas pontas redondas, com mais ou menos pontos conforme o tamanho. */
function olho(ps) {
  const meia = ps.length / 2, volta = meia - 14, r = [];
  for (const lado of [0, meia]) { for (const i of [0, 4, 9, 13]) r.push(ps[lado + i]); for (let i = 1; i <= 7; i++) r.push(ps[lado + 13 + Math.round((i * volta) / 8)]); }
  return r;
}
const BOLAS = 7;
function medida(q, a, sobe) {
  const em = ([x, y]) => [(x + a.dx) * 10, (y + a.dy + sobe) * 10], r = {};
  if (a.quem === 'pilha') q.corpo.forEach((c, i) => { r[`corpo${i}`] = escolher(c, 20).flatMap(em); }); else r.corpo = escolher(q.corpo[0], 80).flatMap(em);
  r.dobra = [q.dobra * 10];
  [0, 1].forEach((i) => { r[`olho${i}`] = q.olhos[i] ? olho(q.olhos[i]).flatMap(em) : null; });
  if (a.quem === 'pasta') { const m = [0, 1].map((j) => q.corpo[0].reduce((n, c) => n + c[j] / q.corpo[0].length, 0)), guardada = (n) => Array(n).fill(em(m)).flat(); r.folha = q.folha ? q.folha.flatMap(em) : guardada(4); [0, 1, 2].forEach((i) => { r[`risco${i}`] = q.riscos[i] ? q.riscos[i].flatMap(em) : guardada(2); }); } // sem aparecer, a folha fica atrás do corpo
  for (let i = 0; i < BOLAS; i++) r[`bola${i}`] = q.bolas[i] ? [...em(q.bolas[i]), q.bolas[i][2] * 10] : null;
  return r;
}
/** Junta uma parte em todos os quadros, preenche onde ela não aparece e emenda o fim com o começo. */
function trilha(quadros, nome) {
  let vs = quadros.map((q) => q[nome]);
  if (!vs.some((v) => v && Math.max(...v.map(Math.abs)) > 0)) return null;
  const some = (v) => { if (v.length === 3) return [v[0], v[1], 0]; const n = v.length / 2; let x = 0, y = 0; v.forEach((q, i) => (i % 2 ? (y += q / n) : (x += q / n))); return v.map((_, i) => (i % 2 ? y : x)); };
  const cheio = vs.map((v, i) => v ?? some(vs.slice(i).find(Boolean) ?? vs.slice(0, i).findLast(Boolean)));
  const E = Math.round(EMENDA * FPS), antes = cheio.slice(0, E), cena = cheio.slice(E);
  antes.forEach((v, i) => { const w = (i + 1) / E, k = w * w * (3 - 2 * w), j = cena.length - E + i; cena[j] = cena[j].map((q, m) => q + (v[m] - q) * k); });
  cena.push(cena[0]);
  return cena;
}
/** Fica só com os quadros que fazem falta: entre um e outro, o SVG anda em linha reta. */
function enxugar(vs, erro) {
  const fica = new Set([0, vs.length - 1]), fila = [[0, vs.length - 1]];
  while (fila.length) {
    const [a, b] = fila.pop();
    let pior = erro, onde = -1;
    for (let i = a + 1; i < b; i++) { const w = (i - a) / (b - a); let d = 0; for (let j = 0; j < vs[i].length; j++) d = Math.max(d, Math.abs(vs[i][j] - vs[a][j] - (vs[b][j] - vs[a][j]) * w)); if (d > pior) { pior = d; onde = i; } }
    if (onde > 0) { fica.add(onde); fila.push([a, onde], [onde, b]); }
  }
  return [...fica].sort((a, b) => a - b);
}

// ===== de números a SVG ======================================================
const junto = (ns) => ns.map((n, i) => (i && n >= 0 ? ` ${n}` : `${n}`)).join('');
/** Um contorno macio que passa pelo meio de cada lado. Os pontos são pares, e os meios saem inteiros. */
function macio(v) {
  const p = v.map((q) => Math.round(q / 2) * 2), n = p.length / 2, x = (i) => p[(i % n) * 2], y = (i) => p[(i % n) * 2 + 1], mx = (i) => (x(i) + x(i + 1)) / 2, my = (i) => (y(i) + y(i + 1)) / 2;
  let d = `M${junto([mx(n - 1), my(n - 1)])}q${junto([x(0) - mx(n - 1), y(0) - my(n - 1), mx(0) - mx(n - 1), my(0) - my(n - 1)])}t`;
  const r = [];
  for (let i = 1; i < n; i++) r.push(mx(i) - mx(i - 1), my(i) - my(i - 1));
  return `${d}${junto(r)}z`;
}
const reto = (v, fecha) => { const p = v.map(Math.round); let d = `M${junto(p.slice(0, 2))}l`; const r = []; for (let i = 2; i < p.length; i += 2) r.push(p[i] - p[i - 2], p[i + 1] - p[i - 1]); return d + junto(r) + (fecha ? 'z' : ''); };

let conta = 0;
function anima(attr, vs, escreve, erro, parado) {
  const fixo = escreve(vs[0]);
  if (parado) return [fixo, ''];
  const ks = enxugar(vs, erro), valores = ks.map((k) => escreve(vs[k]));
  if (valores.every((v) => v === fixo)) return [fixo, ''];
  conta += ks.length;
  return [fixo, `<animate attributeName="${attr}" dur="${DURA}s" repeatCount="indefinite" keyTimes="${ks.map((k) => +(k / (vs.length - 1)).toFixed(4)).join(';')}" values="${valores.join(';')}"/>`];
}
const ERRO = 8; // em décimos de pixel
function forma(vs, escreve, resto, parado) { const [d, a] = anima('d', vs, escreve, ERRO, parado); return `<path${resto} d="${d}"${a ? `>${a}</path>` : '/>'}`; }

function desenhar(p, { atores, pousos, vista }, tema, parado) {
  const cor = CORES[tema], u = p.logo * 10, partes = [];
  // Em volta das letras vai um fio da cor do fundo do GitHub. No tema certo ele não aparece; se a página
  // estiver num tema e o navegador pedir o outro, as letras continuam legíveis.
  for (const fio of [true, false]) LETRAS.forEach((d, i) => {
    const vs = trilha(pousos[i].map((y) => ({ y: [y * 10] })), 'y'), ks = parado || !vs ? [] : enxugar(vs, 2);
    const move = ks.length ? `<animateTransform attributeName="transform" type="translate" dur="${DURA}s" repeatCount="indefinite" keyTimes="${ks.map((k) => +(k / (vs.length - 1)).toFixed(4)).join(';')}" values="${ks.map((k) => `0 ${Math.round(vs[k][0])}`).join(';')}"/>` : '';
    partes.push(`<g ${fio ? `stroke="${cor.fundo}" stroke-width="${Math.round(120 / u)}" stroke-linejoin="round"` : `fill="${cor.tinta}"`}>${move}<path transform="translate(${((p.x - 38 * p.logo) * 10).toFixed(0)} ${p.chao * 10})scale(${u.toFixed(3)})" d="${d}"/></g>`);
  });
  for (const a of atores) {
    const tr = (nome) => trilha(a.quadros, nome), corpo = a.quem === 'broto' ? cor.broto : FICHAS[a.quem].cor, r = [];
    const folha = tr('folha');
    if (folha) {
      r.push(forma(folha, (v) => reto(v, true), ` fill="#d3ecff" stroke="#d3ecff" stroke-linejoin="round" stroke-width="${(a.e * 1.2).toFixed(0)}"`, parado));
      for (const i of [0, 1, 2]) { const v = tr(`risco${i}`); if (v) r.push(forma(v, (w) => reto(w), ` stroke="#9ccdf2" stroke-linecap="round" stroke-width="${(a.e * 0.55).toFixed(0)}"`, parado)); }
    }
    if (!parado) for (let i = 0; i < BOLAS; i++) {
      const vs = tr(`bola${i}`); if (!vs) continue;
      const [x, ax] = anima('cx', vs.map((v) => [v[0]]), (v) => `${Math.round(v[0])}`, 6), [y, ay] = anima('cy', vs.map((v) => [v[1]]), (v) => `${Math.round(v[0])}`, 6), [q, ar] = anima('r', vs.map((v) => [v[2]]), (v) => `${Math.round(v[0])}`, 1.8);
      r.push(`<circle cx="${x}" cy="${y}" r="${q}">${ax}${ay}${ar}</circle>`);
    }
    const dobra = tr('dobra'), [w, aw] = dobra ? anima('stroke-width', dobra, (v) => `${Math.round(v[0])}`, 4, parado) : ['0', ''];
    for (const nome of a.quem === 'pilha' ? ['corpo0', 'corpo1', 'corpo2'] : ['corpo']) { const s = forma(tr(nome), macio, dobra ? ` stroke="${corpo}" stroke-linejoin="round" stroke-width="${w}"` : '', parado); r.push((aw ? s.replace('</path>', `${aw}</path>`) : s).replace('<path', `<path id="${a.quem}${nome.slice(5)}"`)); }
    // o olho que chega na beira é cortado pelo corpo
    r.push(`<clipPath id="c-${a.quem}">${(a.quem === 'pilha' ? [0, 1, 2] : ['']).map((i) => `<use href="#${a.quem}${i}"/>`).join('')}</clipPath><g clip-path="url(#c-${a.quem})" fill="#fff">`);
    for (const i of [0, 1]) { const v = tr(`olho${i}`); if (v) r.push(forma(v, macio, '', parado)); }
    r.push('</g>');
    partes.push(`<g fill="${corpo}">${r.join('')}</g>`);
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vista.join(' ')}" width="${vista[2] / 20}" height="${vista[3] / 20}" fill="none"><title>gandr, com os dez mascotes</title>${partes.join('\n')}</svg>\n`;
}

const destino = process.argv[2] || aqui;
for (const [nome, base] of Object.entries(PALCOS)) {
  const p = dobro(base), cena = gravar(p);
  for (const tema of Object.keys(CORES)) for (const parado of [false, true]) {
    conta = 0;
    const svg = desenhar(p, cena, tema, parado), arquivo = `${nome}-${tema}${parado ? '-parada' : ''}.svg`;
    writeFileSync(join(destino, arquivo), svg);
    console.log(`${arquivo}: ${(svg.length / 1000).toFixed(0)} kB${parado ? '' : `, ${conta} poses`}`);
  }
}
