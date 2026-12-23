{
const { gsap, ScrollTrigger, LOGO, PROGRAMAS, DADOS, PONTO } = window;
gsap.registerPlugin(ScrollTrigger);
ScrollTrigger.config({ ignoreMobileResize: true });

const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const calmo = matchMedia('(prefers-reduced-motion: reduce)').matches;
const estreita = () => innerWidth <= 860;
const VERDE = '#34c27f', VERDE_ESCURO = '#1f9e66', CORAL = '#f2806f';
const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const crases = (t) => esc(t).replace(/`([^`]+)`/g, '<code>$1</code>');
const entre = (a, b, t) => a + (b - a) * t;
const suave = (a, b, t) => { const k = Math.min(1, Math.max(0, (t - a) / (b - a))); return k * k * (3 - 2 * k); };

/* ------------------------------------------------------------------ logo */
const logoParada = `<svg class="logo-svg" viewBox="${LOGO.caixa}" aria-hidden="true"><g class="letras">${LOGO.letras}</g><g class="bola">${LOGO.ponto}</g></svg>`;
function porLogo(el, animada) {
  el.innerHTML = logoParada;
  if (animada && !calmo) $('svg', el).insertAdjacentHTML('afterbegin', `<style>${LOGO.css}</style>`);
  // sem a folha de animação dentro, as classes não fazem nada e a logo aparece pronta
}
const heroi = $('#logo-heroi');
heroi.innerHTML = logoParada;
$('svg', heroi).setAttribute('role', 'img');
$('svg', heroi).setAttribute('aria-label', 'gandr');
$('svg', heroi).removeAttribute('aria-hidden');
$('.topo-logo').innerHTML = logoParada;
if (!calmo) document.head.insertAdjacentHTML('beforeend', `<style>${LOGO.css.replace(/(^|\})(\.(?:l\d?|x|y|p)\{)/g, '$1.tocando $2')}</style>`);
heroi.classList.add('tocando');
const fim = $('#logo-fim');
fim.innerHTML = logoParada;
new IntersectionObserver((es) => es.forEach((e) => fim.classList.toggle('tocando', e.isIntersecting)), { threshold: 0.35 }).observe(fim);

/* ----------------------------------------------------- imagens sob demanda */
const grande = innerWidth * Math.min(devicePixelRatio, 2) > 1000 ? 2048 : 1100;
const carregar = () => $$('img[data-src]').forEach((i) => { i.src = i.dataset.src.endsWith('.webp') ? i.dataset.src : `${i.dataset.src}-${grande}.webp`; });
if (document.readyState === 'complete') carregar(); else addEventListener('load', carregar);

/* ------------------------------------------------ código que troca de língua */
const REALCE = /("(?:[^"\\]|\\.)*"?|\}"|^\$\{)|\b(\d+(?:\.\d+)?)\b|\b(public|class|static|void|new|for|foreach|in|var|para cada|para|em|escreva|classe|herda|construtor|protegido|novo|isto)\b|\b(double|String|texto|real|inteiro)\b|(#nivel \w+)/g;
const colorir = (t) => {
  let r = '', i = 0;
  for (const m of t.matchAll(REALCE)) {
    r += esc(t.slice(i, m.index));
    const c = m[1] ? 's' : m[2] ? 'n' : m[3] ? 'k' : m[4] ? 't' : 'd';
    r += `<span class="${c}">${esc(m[0])}</span>`;
    i = m.index + m[0].length;
  }
  return r + esc(t.slice(i));
};
function posicoes(programa) {
  const r = {};
  programa.forEach(([rec, pecas], y) => {
    let x = 0;
    for (const [nome, texto] of pecas) { r[nome] = { x, r: rec, y, texto }; x += texto.length; }
  });
  return r;
}
const LUGAR = Object.fromEntries(Object.entries(PROGRAMAS).map(([k, v]) => [k, posicoes(v)]));
const LINGUAS = Object.keys(PROGRAMAS);

function montarCodigo(el, inicial) {
  el.innerHTML = '<div class="codigo-faixa" style="--y:0"></div>';
  const nomes = [...new Set(LINGUAS.flatMap((l) => Object.keys(LUGAR[l])))];
  const pecas = {};
  for (const nome of nomes) {
    const d = document.createElement('div');
    d.className = 'codigo-peca';
    const textos = [...new Set(LINGUAS.map((l) => LUGAR[l][nome]?.texto).filter(Boolean))];
    d.innerHTML = textos.map((t) => `<span>${colorir(t)}</span>`).join('');
    const aqui = LUGAR[inicial][nome], lugar = aqui ?? LINGUAS.map((l) => LUGAR[l][nome]).find(Boolean);
    d.pos = { x: lugar.x, r: lugar.r, y: lugar.y };
    gsap.set(d, { opacity: aqui ? 1 : 0 });
    [...d.children].forEach((s, i) => gsap.set(s, { opacity: textos[i] === lugar.texto ? 1 : 0 }));
    d.ult = { ...d.pos };
    el.append(d);
    pecas[nome] = { d, textos };
  }
  const nums = Array.from({ length: 10 }, (_, i) => {
    const n = document.createElement('div');
    n.className = 'codigo-num';
    n.style.setProperty('--y', i);
    n.textContent = String(i + 1).padStart(2);
    el.append(n);
    return n;
  });
  const total = (l) => PROGRAMAS[l].length;
  gsap.set(nums.slice(total(inicial)), { opacity: 0 });

  // Leva o texto de uma língua para outra dentro da linha do tempo tl
  function trocar(tl, de, para, quando, dura) {
    for (const nome of nomes) {
      const a = LUGAR[de][nome], b = LUGAR[para][nome], { d, textos } = pecas[nome];
      if (!a && !b) continue;
      if (a && !b) { tl.to(d, { opacity: 0, duration: dura * 0.25, ease: 'power1.in' }, quando); continue; }
      // quando o programa cresce, as linhas de baixo abrem espaço primeiro
      const ordem = total(para) > total(de) ? total(para) - 1 - b.y : b.y;
      const atraso = quando + dura * (0.2 + 0.045 * ordem), tempo = calmo ? 0.01 : dura * 0.42;
      if (!a) {
        tl.fromTo(d.pos, { ...d.ult }, { x: b.x, r: b.r, y: b.y, duration: 0.001, immediateRender: false }, atraso);
        d.ult = { x: b.x, r: b.r, y: b.y };
        tl.fromTo(d, { opacity: 0 }, { opacity: 1, duration: dura * 0.25, immediateRender: false }, atraso + tempo * 0.7);
        const s = d.children[textos.indexOf(b.texto)];
        [...d.children].forEach((o) => tl.set(o, { opacity: o === s ? 1 : 0, y: 0 }, atraso));
        continue;
      }
      d.ult = { x: b.x, r: b.r, y: b.y };
      tl.fromTo(d.pos, { x: a.x, r: a.r, y: a.y }, { ...d.ult, duration: tempo, ease: 'power2.inOut', immediateRender: false }, atraso);
      if (a.texto !== b.texto) {
        const sai = d.children[textos.indexOf(a.texto)], entra = d.children[textos.indexOf(b.texto)], dy = calmo ? 0 : 0.7;
        tl.fromTo(sai, { opacity: 1, y: 0 }, { opacity: 0, y: `${-dy}em`, duration: tempo * 0.5, ease: 'power1.in', immediateRender: false }, atraso);
        tl.fromTo(entra, { opacity: 0, y: `${dy}em` }, { opacity: 1, y: 0, duration: tempo * 0.5, ease: 'power2.out', immediateRender: false }, atraso + tempo * 0.45);
      }
    }
    const ta = total(de), tb = total(para);
    if (tb < ta) tl.to(nums.slice(tb, ta), { opacity: 0, duration: dura * 0.2 }, quando);
    else if (tb > ta) tl.to(nums.slice(ta, tb), { opacity: 0.6, duration: dura * 0.2 }, quando + dura * 0.6);
  }
  const faixa = $('.codigo-faixa', el);
  function pintar() {
    for (const { d } of Object.values(pecas)) {
      const p = d.pos, t = `translate(calc(${p.x.toFixed(2)}ch + ${p.r.toFixed(3)} * var(--rec)),calc(${p.y.toFixed(3)} * var(--lh) * 1em))`;
      if (d.dito !== t) d.style.transform = d.dito = t;
    }
  }
  pintar();
  const linha = (y) => {
    const r = el.getBoundingClientRect(), fs = parseFloat(getComputedStyle(el).fontSize);
    return { x: r.left - (estreita() ? 13 : fs * 1.8 + 24), y: r.top + (y + 0.5) * fs * 1.72 };
  };
  return { el, pecas, nums, trocar, faixa, linha, pintar };
}

const falar = (tl, el, de, ate) => {
  tl.fromTo(el, { opacity: 0, y: calmo ? 0 : 26 }, { opacity: 1, y: 0, duration: 0.24, ease: 'power3.out', immediateRender: false }, de);
  if (ate) tl.to(el, { opacity: 0, y: calmo ? 0 : -18, duration: 0.15, ease: 'power1.in' }, ate - 0.15);
};
function linhaDoTempo(sec, onUpdate) {
  const telas = parseFloat(sec.style.getPropertyValue('--telas')) - 1;
  const tl = gsap.timeline({ defaults: { ease: 'none' }, onUpdate, scrollTrigger: { trigger: sec, start: 'top top', end: 'bottom bottom', scrub: calmo ? true : 0.5, invalidateOnRefresh: true } });
  tl.to({}, { duration: telas }, 0);
  return tl;
}
const alvos = {}; // o que cada cena responde quando perguntam onde o ponto está

/* ================================================================ a tomada */
{
  const sec = $('#tomada');
  let pessoa = $('.pessoa');
  const quarto = $('.quarto'), monitor = $('.monitor');
  // Vídeo do quarto em loop: <html data-filme="filme/quarto.mp4">. Sem o atributo, a página usa a foto. O rapaz não pode
  // passar na frente da tela além do ombro, porque o código é desenhado por cima dela.
  const FILME = document.documentElement.dataset.filme;
  // cantos da tela do monitor na foto, em pixels do original de 2048 por 1152
  const TELA = { cx: 1146.8, cy: 672, w: 633, cantos: [[830, 506.5], [1462.5, 498.5], [1463.5, 843.5], [830, 840]] };
  const est = { cam: 0, passo: -1 };
  let medida = {};

  function medir() {
    const vw = innerWidth, vh = $('.palco', sec).clientHeight, cobre = Math.max(vw / 2048, vh / 1152);
    const palco = $('.palco', sec).getBoundingClientRect(), bola = $('.bola circle', heroi).getBoundingClientRect();
    const m = { vw, vh, x: bola.left + bola.width / 2 - palco.left, y: bola.top + bola.height / 2 - palco.top, r: bola.width / 2 };
    // em pé, cabem o rapaz, o monitor e a bandeira; deitada, a foto cobre tudo
    const e = estreita() ? Math.max(vw / 1390, (0.38 * vh) / 1152) : cobre;
    Object.assign(m, estreita() ? { w1: TELA.w * e, x1: (TELA.cx - 405) * e, y1: vh * 0.29 + TELA.cy * e } : { w1: TELA.w * e, x1: vw / 2 + (TELA.cx - 1024) * e, y1: vh / 2 + (TELA.cy - 576) * e });
    const cod6 = $('#codigo-media'), fs = parseFloat(getComputedStyle(cod6).fontSize);
    m.faixa = Math.min(vh, vw / 1.835);
    m.topoFaixa = Math.max(0, Math.min(vh - m.faixa, cod6.offsetTop + fs * 1.72 * 3.4 - m.faixa / 2));
    medida = m;
  }

  // matriz que leva o retângulo 0,0,w,h aos quatro cantos dados
  function perspectiva(w, h, [[x0, y0], [x1, y1], [x2, y2], [x3, y3]]) {
    const dx1 = x1 - x2, dx2 = x3 - x2, dx3 = x0 - x1 + x2 - x3, dy1 = y1 - y2, dy2 = y3 - y2, dy3 = y0 - y1 + y2 - y3;
    const det = dx1 * dy2 - dx2 * dy1, g = (dx3 * dy2 - dx2 * dy3) / det, k = (dx1 * dy3 - dx3 * dy1) / det;
    const a = x1 - x0 + g * x1, b = x3 - x0 + k * x3, d = y1 - y0 + g * y1, e = y3 - y0 + k * y3;
    return `matrix3d(${a / w},${d / w},0,${g / w},${b / h},${e / h},0,${k / h},0,0,1,0,${x0},${y0},0,1)`;
  }
  function camera() {
    const m = medida, u = calmo ? (est.cam < 0.55 ? 0 : 1) : est.cam;
    const w = m.w1 * ((m.vw * 1.04) / m.w1) ** u, f = suave(0, 1, u), reto = suave(0.45, 1, u), e = w / TELA.w;
    const x = entre(m.x1, m.vw / 2, f), y = entre(m.y1, m.vh / 2, f);
    quarto.style.transform = `translate(${x - TELA.cx * e}px,${y - TELA.cy * e}px) scale(${e})`;
    if (video) video.style.transform = quarto.style.transform;
    pessoa.style.transform = `translate(${x + (560 - TELA.cx) * e}px,${y + (720 - TELA.cy) * e}px) scale(${e})`;
    pessoa.style.opacity = 1 - suave(0.66, 0.9, u);
    // no monitor cabe só a faixa da cena que tem a proporção da tela, com o código no meio; ela abre até a cena toda
    const alta = entre(m.faixa, m.vh, reto), topoFaixa = entre(m.topoFaixa, 0, reto);
    const tela = [[0, 0], [m.vw, 0], [m.vw, m.vh], [0, m.vh]];
    const cantos = TELA.cantos.map(([cx, cy], i) => [entre(x + (cx - TELA.cx) * e, tela[i][0], reto), entre(y + (cy - TELA.cy) * e, tela[i][1], reto)]);
    monitor.style.transform = u >= 1 ? 'none' : `${perspectiva(m.vw, alta, cantos)} translateY(${-topoFaixa}px)`;
    monitor.style.clipPath = u >= 1 ? 'none' : `inset(${topoFaixa}px 0 ${m.vh - topoFaixa - alta}px 0)`;
  }

  /* o vídeo só entra em tela grande, com internet boa e sem pedido de menos movimento */
  let video = null;
  const rede = navigator.connection;
  if (FILME && !calmo && !estreita() && !rede?.saveData && !/2g|3g/.test(rede?.effectiveType ?? '')) addEventListener('load', () => {
    video = Object.assign(document.createElement('video'), { muted: true, loop: true, playsInline: true, src: FILME });
    quarto.after(video);
    // o ombro passa a sair do próprio vídeo, recortado no mesmo contorno da foto
    const tela = document.createElement('canvas'), ct = tela.getContext('2d');
    tela.width = 540; tela.height = 280;
    const recorte = new Path2D('M-5 18L140 23L175 21L230 24L300 25L330 29L355 40L375 55L395 77.5L412.5 102.5L427.5 125L440 147.5L460 180L485 217.5L501 240L493 260L485 285L-5 285Z');
    const quadro = () => {
      const k = video.videoWidth / 2048;
      ct.clearRect(0, 0, 540, 280); ct.save(); ct.clip(recorte);
      ct.drawImage(video, 560 * k, 720 * k, 540 * k, 280 * k, 0, 0, 540, 280); ct.restore();
      video.requestVideoFrameCallback?.(quadro);
    };
    video.addEventListener('playing', () => { video.classList.add('pronto'); tela.className = 'pessoa'; tela.style.cssText = pessoa.style.cssText; pessoa.replaceWith(tela); pessoa = tela; quadro(); camera(); }, { once: true });
    new IntersectionObserver(([e]) => (e.isIntersecting && est.cam < 1 ? video.play().catch(() => {}) : video.pause())).observe(sec);
    camera();
  });

  /* o teste de mesa, montado das frases do gandr rastrear */
  const cod = montarCodigo($('#codigo-media'), 'gandr');
  const PASSOS = [...DADOS.passos, { linha: 6, frase: `o programa escreveu ${DADOS.saida}`, saida: DADOS.saida }];
  const quadro = PASSOS.map((_, i) => {
    const q = { nota: [], soma: [], saida: [], notas: false };
    for (const p of PASSOS.slice(0, i + 1)) {
      const cria = /criou a variável `(\w+)` com (.+)/.exec(p.frase), muda = /`(\w+)` passou de \S+ para (\S+)/.exec(p.frase);
      const [, nome, valor] = cria ?? muda ?? [];
      if (nome === 'notas') q.notas = true; else if (nome) q[nome].push(valor);
      if (p.saida) q.saida.push(p.saida);
    }
    return q;
  });
  const lista = (n) => $(`.var[data-var="${n}"] .historico`), frase = $('.frase'), celulas = $$('.celulas b');
  let ultimo = -1;
  function voar(de, para, texto) {
    if (calmo || !de || !para) return;
    const a = de.getBoundingClientRect(), b = para.getBoundingClientRect(), v = document.createElement('div');
    v.className = 'voando'; v.textContent = texto; v.style.fontSize = getComputedStyle(para).fontSize;
    document.body.append(v);
    para.style.opacity = 0;
    const meio = `translate(${(a.left + b.left) / 2 + 26}px,${(a.top + b.top) / 2}px)`;
    v.animate([{ transform: `translate(${a.left}px,${a.top}px)`, easing: 'cubic-bezier(.33,0,.67,.33)' }, { transform: meio, easing: 'cubic-bezier(.33,.67,.67,1)' }, { transform: `translate(${b.left}px,${b.top}px)` }], { duration: 300, fill: 'both' }).onfinish = () => { v.remove(); para.style.opacity = ''; };
  }
  function mostrarPasso(i) {
    if (i === ultimo) return;
    const q = quadro[i] ?? { nota: [], soma: [], saida: [], notas: false }, avancou = i === ultimo + 1 && i > 0;
    const antes = quadro[ultimo];
    ultimo = i;
    for (const n of ['nota', 'soma', 'saida']) lista(n).innerHTML = q[n].map((v, k) => `<b${k < q[n].length - 1 ? ' class="velho"' : ''}>${esc(v)}</b>`).join('');
    $('.var[data-var="notas"]').classList.toggle('tem', q.notas);
    const p = PASSOS[i];
    const lendo = p && /`nota`/.test(p.frase) ? q.nota.length - 1 : -1;
    celulas.forEach((c, k) => c.classList.toggle('lida', k === lendo));
    frase.innerHTML = p ? `Linha ${p.linha}: ${crases(p.frase)}.` : '';
    cod.faixa.style.opacity = p ? 1 : 0;
    if (p) cod.faixa.style.setProperty('--y', p.linha - 1);
    if (avancou && antes) {
      if (q.nota.length > antes.nota.length) voar(celulas[q.nota.length - 1], lista('nota').lastChild, q.nota.at(-1));
      else if (q.soma.length > antes.soma.length && q.nota.length) voar(lista('nota').lastChild, lista('soma').lastChild, q.nota.at(-1));
      else if (p.saida) voar(lista('soma').lastChild, lista('saida').lastChild, DADOS.saida.split(' ')[1]);
    }
  }

  /* ele digitando: enquanto a pessoa não rola, o programa se escreve, espera e começa de novo */
  const caneta = document.createElement('div');
  caneta.className = 'caneta';
  cod.el.append(caneta);
  const ordem = PROGRAMAS.gandr.flatMap(([r, ps], y) => ps.map(([nome, texto], i) => ({ nome, texto, y, r, fim: i === ps.length - 1 })));
  let comeco = 0;
  for (const o of ordem) { o.de = comeco; comeco += o.texto.length + (o.fim ? 5 : 0); }
  const TOTAL = comeco, LETRA = 95, ciclo = TOTAL * LETRA + 5200;
  let escrito = -1;
  function digitar(t) {
    const ms = performance.now() % ciclo, n = calmo || t > 0.12 ? TOTAL : Math.min(TOTAL, Math.floor(ms / LETRA));
    if (n === escrito) return;
    escrito = n;
    let fim = { y: 0, r: 0, x: 0 };
    for (const o of ordem) {
      const v = Math.max(0, Math.min(o.texto.length, n - o.de)), { d, textos } = cod.pecas[o.nome], s = d.children[textos.indexOf(o.texto)];
      s.style.clipPath = v >= o.texto.length ? '' : `inset(-.4em ${o.texto.length - v}ch -.4em 0)`;
      if (n >= o.de) fim = { y: o.y, r: o.r, x: LUGAR.gandr[o.nome].x + v };
    }
    caneta.style.transform = `translate(calc(${fim.x}ch + ${fim.r} * var(--rec)),calc(${fim.y} * var(--lh) * 1em))`;
  }
  gsap.ticker.add(() => { if (scrollY < innerHeight * 0.4) digitar(tl.time()); });

  let claro = false;
  const tl = linhaDoTempo(sec, () => {
    camera(); cod.pintar(); digitar(tl.time());
    mostrarPasso(Math.min(PASSOS.length - 1, Math.floor(est.passo)));
    const agora = tl.time() > 5.7;
    if (agora !== claro) { claro = agora; monitor.classList.toggle('claro', claro); }
  });
  const leg = (n) => $(`[data-legenda="${n}"]`), fala = (n) => $(`#tomada [data-fala="${n}"]`);

  const bola = $('.bola', heroi);
  tl.set(bola, { opacity: 0 }, 0.05);
  tl.to('.heroi', { opacity: 0, y: calmo ? 0 : -30, duration: 0.3, ease: 'power1.in' }, 0.1);
  tl.set('.heroi', { visibility: 'hidden' }, 0.42);
  falar(tl, leg('nota'), 0.45, 1.05);
  falar(tl, leg('falta'), 1.05, 1.85);
  tl.to(est, { cam: 1, duration: 1.7, ease: 'sine.inOut' }, 1.45);
  tl.to(caneta, { opacity: 0, duration: 0.1 }, 2.9);
  tl.to(monitor, { backgroundColor: '#0c0c0b', duration: 0.5 }, 2.6);

  falar(tl, fala('gandr0'), 3.15, 3.95);
  cod.trocar(tl, 'gandr', 'java', 3.9, 0.85);
  falar(tl, fala('java1'), 4.1, 4.75);
  const casca = ['casca1', 'casca2', 'casca3', 'casca4'].map((n) => cod.pecas[n].d);
  tl.fromTo(casca, { opacity: 1 }, { opacity: 0.28, duration: 0.2, immediateRender: false }, 4.8);
  falar(tl, fala('java2'), 4.75, 5.65);
  cod.trocar(tl, 'java', 'gandr', 5.6, 0.95);
  tl.to(monitor, { backgroundColor: '#f4f2ee', duration: 0.35 }, 5.6);
  falar(tl, fala('gandr1'), 5.8, 6.65);
  falar(tl, fala('gandr2'), 6.65, 9.35);
  tl.fromTo('.mesa-teste', { opacity: 0, y: calmo ? 0 : 24 }, { opacity: 1, y: 0, duration: 0.25, ease: 'power3.out', immediateRender: false }, 6.5);
  tl.fromTo(est, { passo: -0.02 }, { passo: PASSOS.length - 0.6, duration: 2.6, immediateRender: false }, 6.7);
  falar(tl, fala('gandr3'), 9.35);

  // o ponto sai da logo, pula na tela do rapaz e espera no fim do programa até a câmera entrar
  const linhasJava = [2, 3, 4, 5, 7];
  alvos.tomada = () => {
    const t = tl.time(), d = estreita() ? 11 : 15;
    if (t <= 0.05) return null;
    if (t < 3.1) { const r = caneta.getBoundingClientRect(); return { x: r.left + r.height * 0.7, y: r.top + r.height / 2, d: Math.max(6, Math.min(d, r.height * 0.6)), cor: VERDE }; }
    if (t < 4.75) return { ...cod.linha(0), d, cor: VERDE };
    if (t < 5.6) { const k = Math.floor(suave(4.8, 5.5, t) * 4.99); return { ...cod.linha(linhasJava[k]), d, cor: VERDE }; }
    return { ...cod.linha(ultimo < 0 ? 0 : PASSOS[ultimo].linha - 1), d, cor: VERDE_ESCURO };
  };
  alvos.tomada.origem = () => { const r = $('circle', bola).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, d: r.width }; };
  sec.tom = () => (claro ? 'papel' : 'noite');
  medir(); camera(); digitar(0);
  ScrollTrigger.addEventListener('refresh', () => { medir(); camera(); });
}

/* ================================================================= objetos */
{
  const sec = $('#objetos'), palco = $('.palco', sec), pre = $('#codigo-conta'), uml = $('#uml');
  const linhas = DADOS.conta.split('\n');
  pre.innerHTML = linhas.map((l) => `<span class="l">${colorir(l) || ' '}</span>`).join('');
  const spans = $$('.l', pre), caixas = [];
  for (const l of DADOS.classes.split('\n')) {
    const abre = /class (\w+)\[/.exec(l), m = /^\s+([+#])(.+)$/.exec(l);
    if (abre) caixas.push({ nome: abre[1], campos: [], metodos: [] });
    else if (m) caixas.at(-1)[m[2].includes('(') ? 'metodos' : 'campos'].push(`${m[1]} ${m[2]}`);
  }
  uml.innerHTML = caixas.map((c) => `<div class="classe"><b>${c.nome}</b><div>${c.campos.map((t) => `<span>${esc(t)}</span>`).join('')}</div><div>${c.metodos.map((t) => `<span>${esc(t)}</span>`).join('')}</div></div>`).join('')
    + '<svg aria-hidden="true"><path class="haste" fill="none"/><path class="ponta"/></svg>';
  const seta = $('svg', uml), haste = $('.haste', uml), ponta = $('.ponta', uml);
  const [mae, filha] = $$('.classe', uml);
  function porSeta() {
    const a = mae.offsetHeight, h = filha.offsetTop - a;
    seta.style.top = `${a}px`; seta.setAttribute('height', h);
    haste.setAttribute('d', `M12 ${h}V16`); ponta.setAttribute('d', 'M12 1L22 17H2Z');
    haste.style.strokeDasharray = h;
    return h;
  }
  porSeta();

  const itens = $$('.classe', uml).flatMap((c, ci) => {
    const inicio = linhas.findIndex((l) => l.startsWith(`classe ${caixas[ci].nome} `));
    return [...$$('b, span', c)].map((el, k) => {
      const chave = k === 0 ? `classe ${caixas[ci].nome} ` : el.textContent.slice(2).split(/[:(]/)[0].trim();
      const n = linhas.findIndex((l, i) => i >= inicio && (k === 0 ? l.startsWith(chave) : new RegExp(`(^|\\s)${chave}[:(]`).test(l)));
      const copia = document.createElement('div');
      copia.className = 'copia'; copia.textContent = el.textContent;
      palco.append(copia);
      return { el, n, copia, caixa: k === 0 ? c : null, filha: ci === 1 && k === 0 };
    });
  });
  const daLinha = (it) => {
    const p = palco.getBoundingClientRect(), s = spans[it.n], r = s.getBoundingClientRect(), fs = parseFloat(getComputedStyle(s).fontSize);
    return { x: r.left - p.left + /^\s*/.exec(linhas[it.n])[0].length * fs * 0.6, y: r.top - p.top, fs, h: r.height };
  };
  const doDestino = (it) => {
    const p = palco.getBoundingClientRect(), faixa = document.createRange();
    faixa.selectNodeContents(it.el);
    const r = faixa.getBoundingClientRect();
    return { x: r.left - p.left, y: r.top - p.top, h: r.height, fs: parseFloat(getComputedStyle(it.el).fontSize) };
  };
  let atual = null;
  const est = { i: -1 };
  const tl = linhaDoTempo(sec, () => {
    const i = Math.floor(est.i);
    atual = itens[i] ?? null;
    spans.forEach((s, k) => s.classList.toggle('foi', itens.slice(0, i + 1).some((it) => it.n === k)));
  });
  const passo = 0.29, t0 = 0.12;
  tl.fromTo(est, { i: 0 }, { i: itens.length + 0.01, duration: passo * itens.length, immediateRender: false }, t0);
  gsap.set($$('.classe', uml), { opacity: 0 });
  gsap.set(itens.filter((i) => !i.caixa).map((i) => i.el), { opacity: 0 });
  gsap.set([seta], { opacity: 0 });
  itens.forEach((it, i) => {
    const t = t0 + i * passo, dur = calmo ? 0.01 : passo * 0.72;
    tl.set(it.copia, { opacity: 1, fontSize: () => doDestino(it).fs }, t);
    tl.fromTo(it.copia, { x: () => daLinha(it).x, y: () => daLinha(it).y, scale: () => daLinha(it).fs / doDestino(it).fs }, { x: () => doDestino(it).x, y: () => doDestino(it).y, scale: 1, duration: dur, ease: 'power2.inOut', immediateRender: false }, t);
    tl.set(it.copia, { opacity: 0 }, t + dur);
    tl.to(it.caixa ?? it.el, { opacity: 1, duration: 0.05 }, t + dur - 0.02);
    if (it.filha) {
      tl.set(seta, { opacity: 1 }, t + dur);
      tl.fromTo(haste, { strokeDashoffset: () => porSeta() }, { strokeDashoffset: 0, duration: passo * 0.8 }, t + dur);
      tl.fromTo(ponta, { opacity: 0 }, { opacity: 1, duration: 0.05 }, t + dur + passo * 0.75);
    }
  });
  alvos.objetos = () => {
    if (!atual || atual.copia.style.opacity === '0' || tl.time() < t0) {
      if (!atual) return null;
      const p = palco.getBoundingClientRect(), d = doDestino(atual);
      return { x: p.left + d.x - 14, y: p.top + d.y + d.h / 2, d: 11, cor: VERDE };
    }
    const r = atual.copia.getBoundingClientRect();
    return { x: r.left - 14, y: r.top + r.height / 2, d: 11, cor: VERDE };
  };
}

/* ==================================================================== erro */
{
  const sec = $('#erro'), cx = $('#erro-codigo');
  const [l1, l2] = DADOS.idade.split('\n'), certa = DADOS.idadeCerta.split('\n')[1];
  const m = /^(escreva\()("[^"]*")( )(\+)( )(\w+)(\);)$/.exec(l2);
  const isto = [...DADOS.idadeErro.matchAll(/isto é \w+/g)].map((x) => x[0]); // na ordem em que o Gandr escreve: o da direita, o da esquerda
  cx.innerHTML = `<div class="erro-linha" data-l="1">${colorir(l1)}</div><div class="erro-linha" data-l="2"><span class="errada">${colorir(m[1])}<span class="trecho">${colorir(m[2])}<i class="risco"></i><i class="rotulo">${isto[1]}</i></span> <span class="mais">+</span> <span class="trecho">${esc(m[6])}<i class="risco"></i><i class="rotulo">${isto[0]}</i></span>${esc(m[7])}</span></div><div class="erro-certa">${colorir(certa)}</div>`;
  $$('.rotulo, .risco', cx).forEach((e) => { e.style.fontStyle = 'normal'; });
  const p = (n) => $(`[data-erro="${n}"]`, sec);
  p('msg').innerHTML = `${crases(/erro\[E2001\]: (.+)/.exec(DADOS.idadeErro)[1]).replace(/^o/, 'O')}. O programa nem chega a rodar.`;
  p('dica').innerHTML = `Embaixo vem a sugestão: ${crases(/sugestão: (.+)/.exec(DADOS.idadeErro)[1])}.`;
  p('saida').textContent = DADOS.idadeSaida;
  const tl = linhaDoTempo(sec);
  tl.to($$('.risco', cx), { scaleX: 1, duration: 0.22, stagger: 0.08, ease: 'power2.out' }, 0.72);
  tl.fromTo($$('.rotulo', cx), { opacity: 0, y: calmo ? 0 : -8 }, { opacity: 1, y: 0, duration: 0.18, stagger: 0.1 }, 0.82);
  falar(tl, p('msg'), 0.85, 1.4);
  falar(tl, p('dica'), 1.4, 2.0);
  tl.to($('.errada', cx), { opacity: 0, y: calmo ? 0 : '-0.4em', duration: 0.16, ease: 'power1.in' }, 1.62);
  tl.fromTo($('.erro-certa', cx), { opacity: 0, y: calmo ? 0 : '0.4em' }, { opacity: 1, y: 0, duration: 0.22, ease: 'power3.out', immediateRender: false }, 1.76);
  falar(tl, p('saida'), 2.1);
  alvos.erro = () => {
    const t = tl.time(), r = cx.getBoundingClientRect(), fs = parseFloat(getComputedStyle(cx).fontSize), d = estreita() ? 11 : 16;
    if (t > 2.1) { const s = p('saida').getBoundingClientRect(); return { x: s.left + Math.min(s.width, p('saida').textContent.length * 0.6 * parseFloat(getComputedStyle(p('saida')).fontSize)) + d * 1.6, y: s.top + s.height / 2, d, cor: VERDE }; }
    if (t > 0.5 && t < 1.7) { const a = $('.mais', cx).getBoundingClientRect(); return { x: a.left + a.width / 2, y: a.top + a.height * (estreita() ? 0.02 : 0.16), d, cor: t > 0.68 ? CORAL : VERDE }; }
    return { x: r.left - (estreita() ? 11 : 26), y: r.top + fs * 1.9 * (t < 0.25 ? 0.5 : 1.5), d, cor: VERDE };
  };
}

/* =================================================================== volta */
{
  const sec = $('#volta'), cod = montarCodigo($('#codigo-volta'), 'gandr'), tl = linhaDoTempo(sec, () => cod.pintar()), f = (n) => $(`[data-fala="${n}"]`, sec);
  gsap.set(f('volta1'), { opacity: 1 });
  tl.to(f('volta1'), { opacity: 0, y: calmo ? 0 : -18, duration: 0.15 }, 0.6);
  cod.trocar(tl, 'gandr', 'java', 0.35, 1.0);
  falar(tl, f('volta2'), 0.75, 1.85);
  cod.trocar(tl, 'java', 'cs', 1.75, 0.7);
  falar(tl, f('volta3'), 1.85);
  // ao lado fica o programa em Gandr, com a mesma linha acesa
  const antigo = $('#lembra'), IGUAL = { 2: 0, 3: 1, 4: 2, 5: 3, 7: 5 };
  antigo.innerHTML = PROGRAMAS.gandr.map(([r, ps]) => `<span class="l">${'    '.repeat(r)}${colorir(ps.map((p) => p[1]).join(''))}</span>`).join('');
  tl.fromTo('.lembra', { opacity: 0, y: calmo ? 0 : 20 }, { opacity: 1, y: 0, duration: 0.25, ease: 'power3.out', immediateRender: false }, 0.95);
  alvos.volta = () => {
    const t = tl.time(), d = estreita() ? 11 : 15, y = t < 0.6 ? 0 : t < 0.95 ? 2 : t < 1.2 ? 3 : t < 1.5 ? 4 : t < 1.75 ? 7 : t < 2.35 ? 4 : 7;
    [...antigo.children].forEach((l, i) => l.classList.toggle('viva', i === IGUAL[y]));
    return { ...cod.linha(y), d, cor: VERDE_ESCURO };
  };
}

/* =================================================================== tempo */
{
  const N = 3410, sec = $('#tempo'), cv = $('#pontos'), ct = cv.getContext('2d'), num = $('#conta-pontos'), est = { n: 0 };
  let g = null;
  function medir() {
    const w = cv.clientWidth, h = cv.clientHeight, dpr = Math.min(2, devicePixelRatio), lado = parseFloat(getComputedStyle($('.topo')).paddingLeft);
    cv.width = w * dpr; cv.height = h * dpr;
    const larg = w - 2 * lado;
    let cols = Math.ceil(Math.sqrt((N * larg) / h));
    while (Math.ceil(N / cols) * (larg / cols) > h) cols++;
    g = { w, h, dpr, lado, cols, c: larg / cols };
    pintar();
  }
  const lugar = (i) => ({ x: g.lado + ((i % g.cols) + 0.5) * g.c, y: (Math.floor(i / g.cols) + 0.5) * g.c });
  function pintar() {
    const n = Math.round(est.n);
    ct.setTransform(g.dpr, 0, 0, g.dpr, 0, 0);
    ct.clearRect(0, 0, g.w, g.h);
    const r = g.c * 0.3;
    for (const [de, ate, cor] of [[0, n, '#f4f2ee'], [n, N, 'rgba(244,242,238,.13)']]) {
      ct.beginPath();
      for (let i = de; i < ate; i++) { const p = lugar(i); ct.moveTo(p.x + r, p.y); ct.arc(p.x, p.y, r, 0, 6.2832); }
      ct.fillStyle = cor; ct.fill();
    }
    num.textContent = n.toLocaleString('pt-BR');
  }
  const tl = linhaDoTempo(sec, () => g && pintar());
  tl.fromTo(est, { n: 1 }, { n: N, duration: 1.7, ease: 'power2.in' }, 0.15);
  ScrollTrigger.addEventListener('refresh', medir);
  medir();
  alvos.tempo = () => {
    const r = cv.getBoundingClientRect(), p = lugar(Math.min(N - 1, Math.round(est.n)));
    return { x: r.left + p.x, y: r.top + p.y, d: Math.max(12, g.c * 1.1), cor: VERDE };
  };
}

/* ================================================================== editor */
{
  const sec = $('#editor'), figs = $$('.telas figure'), est = { c: -0.35 };
  const desvio = [[0, 0], [0.75, -0.16], [-0.8, 0.12], [0.7, 0.2], [-0.62, -0.1]];
  function pintar() {
    figs.forEach((f, i) => {
      const d = i - est.c; // 0 na frente, positivo longe, negativo já passou
      let o = d >= 0 ? 1 - suave(1.5, 2.6, d) : 1 - suave(0.1, 0.55, -d);
      const cap = 1 - suave(0.08, 0.4, Math.abs(d));
      if (calmo) o = Math.abs(d) < 0.5 ? 1 : 0;
      const z = calmo ? 0 : d >= 0 ? -d * 1500 : -d * 900, k = calmo ? 0 : Math.max(0, d);
      f.style.transform = `translate3d(${desvio[i][0] * k * innerWidth * 0.62}px,${desvio[i][1] * k * innerHeight}px,${z}px) rotateY(${-desvio[i][0] * Math.min(1, k) * 16}deg)`;
      f.style.opacity = o;
      f.style.visibility = o <= 0.01 ? 'hidden' : 'visible';
      f.style.zIndex = 50 - Math.round(d * 10);
      $('figcaption', f).style.opacity = cap;
    });
  }
  const tl = linhaDoTempo(sec, pintar);
  tl.to(est, { c: 0, duration: 0.45, ease: 'power2.out' }, 0);
  for (let i = 1; i < figs.length; i++) tl.to(est, { c: i, duration: 0.6, ease: 'power2.inOut' }, 0.9 * i);
  pintar();
}

/* =============================================================== para quem */
if (!calmo) $$('.quem h2, .quem li').forEach((el) => gsap.from(el, { y: 34, opacity: 0, duration: 0.7, ease: 'power3.out', scrollTrigger: { trigger: el, start: 'top 88%' } }));

/* ======================================================== ponto e topo */
const secoes = $$('main > section'), topo = $('.topo');
gsap.ticker.add(() => {
  const meio = innerHeight / 2;
  let dona = null, cima = null;
  for (const s of secoes) {
    const r = s.getBoundingClientRect();
    if (r.top <= meio && r.bottom > meio) dona = s;
    if (r.top <= 34 && r.bottom > 34) cima = s;
  }
  const r = dona?.getBoundingClientRect();
  const presa = r && r.top <= 2 && r.bottom >= innerHeight - 2;
  const cena = presa ? alvos[dona.id] : null;
  PONTO.andar(cena ? cena() : null, performance.now(), cena?.origem);
  const tom = cima?.tom ? cima.tom() : cima?.dataset.tom ?? 'noite';
  if (topo.dataset.tom !== tom) topo.dataset.tom = tom;
  topo.classList.toggle('rolou', scrollY > innerHeight * 0.5);
});
document.fonts?.ready.then(() => ScrollTrigger.refresh());
}
