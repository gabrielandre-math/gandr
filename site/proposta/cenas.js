{
const { gsap, ScrollTrigger, LOGO, PROGRAMAS, DADOS, USO, PONTO } = window;
if (!ScrollTrigger) { // sem a biblioteca de animação, os textos e as telas do editor aparecem um embaixo do outro
  for (const el of document.querySelectorAll('#logo-heroi, .topo-logo, #logo-fim')) el.innerHTML = `<svg class="logo-svg" viewBox="${LOGO.caixa}" role="img" aria-label="gandr"><g class="letras">${LOGO.letras}</g><g class="bola">${LOGO.ponto}</g></svg>`;
  for (const i of document.querySelectorAll('.uso-parada')) i.src = i.dataset.src;
  throw new Error('a biblioteca de animação não carregou');
}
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
const carregar = () => $$('.tela img[data-src]').forEach((i) => { if (i.dataset.srcset) i.srcset = i.dataset.srcset; i.src = i.dataset.src.endsWith('.webp') ? i.dataset.src : `${i.dataset.src}-${grande}.webp`; });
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
    const r = nums[y].getBoundingClientRect(); // na tela, já com a câmera
    return estreita() ? { x: r.right - r.width * 0.3, y: r.top + r.height / 2 } : { x: r.left - r.width * 0.75, y: r.top + r.height / 2 };
  };
  return { el, pecas, nums, trocar, faixa, linha, pintar };
}

const falar = (tl, el, de, ate) => {
  tl.fromTo(el, { opacity: 0, y: calmo ? 0 : 26 }, { opacity: 1, y: 0, duration: 0.24, ease: 'power3.out', immediateRender: false }, de);
  if (ate) tl.to(el, { opacity: 0, y: calmo ? 0 : -18, duration: 0.15, ease: 'power1.in' }, ate - 0.15);
};
function linhaDoTempo(sec, onUpdate) {
  const telas = parseFloat(sec.dataset.tempo ?? sec.style.getPropertyValue('--telas')) - 1; // data-tempo: a duração da cena, que a rolagem (--telas) pode percorrer mais depressa
  const tl = gsap.timeline({ defaults: { ease: 'none' }, onUpdate, scrollTrigger: { trigger: sec, start: 'top top', end: 'bottom bottom', scrub: calmo ? true : 0.5, invalidateOnRefresh: true } });
  tl.to({}, { duration: telas }, 0);
  return tl;
}
/* ---------------------------------------------------------------- câmera
   Cada palco vira uma lente, que a passagem de uma cena para outra aumenta e diminui. Dentro dela, o .mundo é o que a
   câmera filma: uma viagem é uma lista de poses, cada uma com a hora de sair, a duração e para onde olhar. Entre uma pose
   e a próxima a câmera continua chegando perto, devagar, para nada ficar parado na tela. */
for (const p of $$('.cena > .palco')) {
  const l = document.createElement('div');
  l.className = 'lente';
  l.append(...p.childNodes);
  p.append(l);
  p.lente = l;
}
const rato = { x: 0, y: 0, ax: 0, ay: 0 }; // onde o rato está, de -1 a 1, e onde a câmera já chegou
if (!calmo && matchMedia('(hover: hover)').matches) addEventListener('pointermove', (e) => { rato.ax = (e.clientX / innerWidth) * 2 - 1; rato.ay = (e.clientY / innerHeight) * 2 - 1; }, { passive: true });
const lugarEm = (el, mundo) => { let x = 0, y = 0; const w = el.offsetWidth, h = el.offsetHeight; for (let e = el; e && e !== mundo; e = e.offsetParent) { x += e.offsetLeft; y += e.offsetTop; } return { x, y, w, h }; };
const viagens = [];
function viagem(sec, tl, poses, comVeu = true) {
  const mundo = $('.mundo', sec), palco = $('.palco', sec);
  let quadros = [], ult = '';
  if (comVeu) mundo.insertAdjacentHTML('afterend', '<div class="veu"></div>');
  // pose: [hora, duração, () => ({ x, y, z, em: [cx, cy] })], com x e y no mundo e em onde eles ficam na janela, de 0 a 1; firme: a câmera não continua andando depois dela
  function medir() {
    const W = palco.clientWidth, H = palco.clientHeight;
    quadros = poses.map(([t, d, olhar, firme]) => {
      const o = olhar?.(W, H);
      return { t, d, firme, v: o ? { z: o.z, x: o.em[0] * W - o.x * o.z, y: o.em[1] * H - o.y * o.z } : { z: 1, x: 0, y: 0 } };
    });
    pintar();
  }
  function pintar() {
    if (!quadros.length) return;
    const W = palco.clientWidth, H = palco.clientHeight, t = tl.time();
    let v = quadros[0].v;
    quadros.forEach((q, i) => {
      if (i) {
        const k = calmo ? +(t > q.t + q.d / 2) : suave(q.t, q.t + q.d, t);
        if (k <= 0) return;
        const z = v.z * (q.v.z / v.z) ** k, l = Math.abs(q.v.z - v.z) < 1e-3 ? k : (z - v.z) / (q.v.z - v.z);
        v = { z, x: entre(v.x, q.v.x, l), y: entre(v.y, q.v.y, l) };
      }
      const de = q.t + q.d, ate = quadros[i + 1]?.t ?? tl.duration() + 0.6, r = q.firme || calmo ? 1 : 1 + (estreita() ? 0.015 : 0.045) * Math.min(1, Math.max(0, (t - de) / (ate - de)));
      if (r > 1) v = { z: v.z * r, x: W / 2 + (v.x - W / 2) * r, y: H * 0.56 + (v.y - H * 0.56) * r };
    });
    const gira = sec.reta ? 0 : 1;
    const css = `translate(${W / 2}px,${H / 2}px) perspective(1500px) rotateX(${(-rato.y * 2.2 * gira).toFixed(3)}deg) rotateY(${(rato.x * 3 * gira).toFixed(3)}deg) translate(${(v.x - W / 2).toFixed(2)}px,${(v.y - H / 2).toFixed(2)}px) scale(${v.z.toFixed(4)})`;
    if (css !== ult) mundo.style.transform = ult = css;
  }
  const eu = { sec, medir, pintar, poses: () => quadros };
  viagens.push(eu);
  ScrollTrigger.addEventListener('refresh', medir);
  return eu;
}

const alvos = {}; // o que cada cena responde quando perguntam onde o ponto está

/* ================================================================ a tomada */
{
  const sec = $('#tomada'), palco = $('.palco', sec), ed = $('#codigo-maior');
  const filmada = $('.cena-filmada'), penumbra = $('.penumbra'), tela = $('.tela'), nitida = $('.nitida'), sobra = $('.sobra'), fundo = $('.fundo');
  // a cena filmada, 1920 por 1080: os cantos da tela do monitor, o meio dela e a largura
  const CENA = { w: 1920, h: 1080, cantos: [[36.5, 18.2], [1014.7, 178.6], [1027.2, 733.4], [21.1, 804.5]], cx: 525, cy: 434, larga: 985 };
  // a pilha de livros cobre esta ponta da tela (nas medidas da captura do editor)
  const LIVROS = [[190, 1080], [88, 1065], [0, 1051]];
  // na captura do editor: onde começa o código, o corpo e a largura da letra, e o quanto a dica ": inteiro" empurra a linha 3
  const EDITOR = { w: 1920, h: 1080, x: 109, y: 113, letra: 14, passo: 8, dica: 8.8 };
  const linhas = $$('.ed-linha', ed), palavra = $('.sinal', ed), est = { cam: 0, perto: 0, passo: -1 };
  let m = {}, veu = null, hora = () => 0;

  function medir() {
    const vw = innerWidth, vh = palco.clientHeight;
    // deitada, a cena cobre a janela, com uma sobra para a câmera balançar; em pé, cabem a ponta do monitor, a bandeira, a caneca, a mão e o perfil inteiro dele
    const e = estreita() ? Math.max(vw / 1560, (0.37 * vh) / CENA.h) : 1.04 * Math.max(vw / CENA.w, vh / CENA.h);
    const x = estreita() ? vw - 1890 * e : -17, y = estreita() ? vh * 0.28 : (vh - CENA.h * e) / 2;
    m = { vw, vh, e1: e, x1: x + CENA.cx * e, y1: y + CENA.cy * e };
    // a parte vazia da tela do monitor, embaixo do código, onde ficam os textos do quarto
    const lado = parseFloat(getComputedStyle($('.topo')).paddingLeft), mx = Math.max(lado, x + 60 * e), my = y + 296 * e;
    for (const [k, v] of Object.entries({ mx, my, mw: Math.min(x + 960 * e, vw - lado) - mx, mh: y + 782 * e - my })) palco.style.setProperty(`--${k}`, `${v.toFixed(1)}px`);
    // o editor inteiro na janela
    m.s0 = Math.min(vw / EDITOR.w, vh / EDITOR.h);
    m.x0 = (vw - EDITOR.w * m.s0) / 2;
    m.y0 = (vh - EDITOR.h * m.s0) * (estreita() ? 0.36 : 0.5);
    // e de perto, com o código no lugar do código da página
    m.s1 = parseFloat(getComputedStyle(ed).fontSize) / EDITOR.letra;
    // a letra da captura é um pouco mais estreita que a da página
    m.aperta = (EDITOR.passo * m.s1) / (palavra.offsetWidth / 1);
    m.cx = ed.offsetLeft; m.cy = ed.offsetTop;
    for (const f of $$('.fala-editor', sec)) {
      if (estreita()) Object.assign(f.style, { left: '', right: '', top: `${m.y0 + EDITOR.h * m.s0 + 28}px`, maxWidth: '' });
      else Object.assign(f.style, { left: `${m.x0 + EDITOR.x * m.s0}px`, top: `${m.y0 + 440 * m.s0}px`, maxWidth: `${880 * m.s0}px` });
    }
  }

  // matriz 3 por 3 que leva o retângulo 0,0,w,h aos quatro cantos dados
  function plano(w, h, [[x0, y0], [x1, y1], [x2, y2], [x3, y3]]) {
    const dx1 = x1 - x2, dx2 = x3 - x2, dx3 = x0 - x1 + x2 - x3, dy1 = y1 - y2, dy2 = y3 - y2, dy3 = y0 - y1 + y2 - y3;
    const det = dx1 * dy2 - dx2 * dy1, g = (dx3 * dy2 - dx2 * dy3) / det, k = (dx1 * dy3 - dx3 * dy1) / det;
    return [(x1 - x0 + g * x1) / w, (x3 - x0 + k * x3) / h, x0, (y1 - y0 + g * y1) / w, (y3 - y0 + k * y3) / h, y0, g / w, k / h, 1];
  }
  const vezes = (a, b) => a.map((_, i) => { const l = i - (i % 3), c = i % 3; return a[l] * b[c] + a[l + 1] * b[c + 3] + a[l + 2] * b[c + 6]; });
  const inversa = ([a, b, c, d, e, f, g, h, i]) => [e * i - f * h, c * h - b * i, b * f - c * e, f * g - d * i, a * i - c * g, c * d - a * f, d * h - e * g, b * g - a * h, a * e - b * d];
  const css3d = (n) => { const [a, b, c, d, e, f, g, h] = n.map((v) => v / n[8]); return `matrix3d(${a},${d},0,${g},${b},${e},0,${h},0,0,1,0,${c},${f},0,1)`; };
  const perspectiva = (w, h, quad) => css3d(plano(w, h, quad));
  const DA_CENA = inversa(plano(EDITOR.w, EDITOR.h, CENA.cantos)); // da cena filmada para a tela do editor
  const dica = $('.depois-da-dica', ed);
  let casa = null, cantos = null; // casa: a volta para o quarto, no fim da página; cantos: onde estão os da tela do editor, na janela
  function camera() {
    const cam = casa ? casa.u : est.cam, u = calmo ? (cam < 0.55 ? 0 : 1) : cam, p = casa ? 0 : calmo ? (est.perto < 0.5 ? 0 : 1) : est.perto;
    if (u < 1) {
      // a câmera chega perto e dá a volta até ficar de frente para o monitor; a cena toda gira junto com a tela
      const e = m.e1 * ((EDITOR.w * m.s0) / CENA.larga / m.e1) ** u, f = suave(0, 1, u), reto = suave(0.12, 1, u);
      const agora = performance.now() / 1000, solta = calmo ? 0 : (1 - f) * (estreita() ? 0.4 : 1);
      const x = entre(m.x1, m.x0 + (EDITOR.w * m.s0) / 2, f) - (rato.x * 11 + Math.sin(agora * 0.5) * 3) * solta, y = entre(m.y1, m.y0 + (EDITOR.h * m.s0) / 2, f) - (rato.y * 7 + Math.sin(agora * 0.37 + 1) * 3) * solta;
      const a = m.x0, b = m.y0, c = m.x0 + EDITOR.w * m.s0, d = m.y0 + EDITOR.h * m.s0, fim = [[a, b], [c, b], [c, d], [a, d]];
      cantos = CENA.cantos.map(([cx, cy], i) => [entre(x + (cx - CENA.cx) * e, fim[i][0], reto), entre(y + (cy - CENA.cy) * e, fim[i][1], reto)]);
      const daTela = plano(EDITOR.w, EDITOR.h, cantos), some = suave(0.55, 0.85, u);
      filmada.style.transform = css3d(vezes(daTela, DA_CENA));
      tela.style.transform = css3d(daTela);
      tela.style.clipPath = some < 1 ? `polygon(0 0,100% 0,100% 100%,${LIVROS.map(([lx, ly]) => `${entre(lx, 0, some)}px ${entre(ly, EDITOR.h, some)}px`).join(',')})` : '';
    } else {
      // do editor inteiro até o código: a escala cresce em proporção, e o canto do código anda junto
      const s = m.s0 * (m.s1 / m.s0) ** p, k = m.s1 === m.s0 ? p : (s - m.s0) / (m.s1 - m.s0);
      const x = entre(m.x0 + EDITOR.x * m.s0, m.cx, k), y = entre(m.y0 + EDITOR.y * m.s0, m.cy, k);
      tela.style.clipPath = '';
      tela.style.transform = `translate(${x - EDITOR.x * s}px,${y - EDITOR.y * s}px) scale(${s})`;
      ed.style.transform = p >= 1 ? 'none' : `translate(${x - m.cx}px,${y - m.cy}px) scale(${(s / m.s1) * entre(m.aperta, 1, suave(0.75, 1, p))},${s / m.s1})`;
    }
    const some = suave(0.7, 1, u);
    fundo.style.backgroundColor = p > 0 ? `rgb(${Math.round(entre(13, 22, suave(0.4, 0.95, p)))},${Math.round(entre(13, 22, suave(0.4, 0.95, p)))},${Math.round(entre(12, 20, suave(0.4, 0.95, p)))})` : '#0d0d0c';
    fundo.style.opacity = some;
    penumbra.style.opacity = (casa ? 1 : suave(0.05, 0.4, hora())) * (1 - suave(0.1, 0.45, u)); // só atrás do topo da página, quando a logo aparece lá
    sobra.style.opacity = u < 0.4 ? 1 - suave(0.05, 0.36, u) : 0;
    nitida.style.opacity = suave(0.42, 0.72, u); // até aqui quem aparece é o editor que está na própria filmagem
    tela.style.opacity = 1 - suave(0.52, 0.8, p);
    tela.style.visibility = p >= 0.96 ? 'hidden' : '';
    ed.style.opacity = suave(0.35, 0.55, p);
    if (veu) veu.style.opacity = suave(0.9, 1, p);
    sec.reta = p < 1;
    dica.style.transform = `translateX(${EDITOR.dica * (1 - suave(0.8, 1, p))}ch)`;
  }

  /* A foto é o primeiro quadro do vídeo, então um entra no lugar do outro sem pulo. Com economia de dados, internet
     lenta ou menos movimento, fica a foto. */
  const rede = navigator.connection;
  let video = null;
  if (!calmo && !rede?.saveData && !/2g|3g/.test(rede?.effectiveType ?? '')) {
    const comecar = () => {
      const nome = CENA.w * m.e1 * Math.min(devicePixelRatio, 2) > 1400 ? 'quarto-1080' : 'quarto-720';
      video = Object.assign(document.createElement('video'), { muted: true, loop: true, playsInline: true, preload: 'auto', src: `filme/${nome}.mp4` });
      video.addEventListener('playing', () => video.classList.add('pronto'));
      filmada.append(video);
      gsap.ticker.add(() => {
        const passar = !document.hidden && !palco.classList.contains('longe') && (casa ? casa.u : est.cam) < 0.8;
        if (passar && video.paused) video.play().catch(() => {}); else if (!passar && !video.paused) video.pause();
      });
    };
    if (document.readyState === 'complete') comecar(); else addEventListener('load', comecar);
  }

  /* o teste de mesa, montado das frases do gandr rastrear */
  const PASSOS = [...DADOS.passos, { linha: 11, frase: `o programa escreveu ${DADOS.saidaErrada}`, saida: DADOS.saidaErrada }];
  const quadro = PASSOS.map((_, i) => {
    const q = { x: [], topo: [], saida: [], notas: false };
    for (const p of PASSOS.slice(0, i + 1)) {
      const [, nome, valor] = /criou a variável `(\w+)` com (.+)/.exec(p.frase) ?? /`(\w+)` passou de \S+ para (\S+)/.exec(p.frase) ?? [];
      if (nome === 'notas') q.notas = true; else if (nome) q[nome].push(valor);
      if (p.saida) q.saida.push(p.saida);
    }
    return q;
  });
  // as mesmas mudanças que o gandr rastrear conta, ditas como um colega diria
  const dizer = (i) => {
    const p = PASSOS[i], q = quadro[i], x = q.x.at(-1), topo = q.topo.at(-1), passou = (k) => /passou de/.test(PASSOS[k]?.frase ?? '');
    if (p.saida) return `O programa escreve ${p.saida}.`;
    if (p.linha === 10) return 'A lista `notas` recebe as cinco notas.';
    if (p.linha === 11) return 'A função `maior` recebe a lista.';
    if (p.linha === 3) return `\`topo\` começa com a primeira nota, ${topo}.`;
    if (p.linha === 4) return /criou/.test(p.frase) ? `\`x\` agora vale ${x}.` : q.x.length ? 'As notas acabaram.' : 'O `para` vai passar por cada nota.';
    return passou(i) ? `\`topo\` passa a valer ${topo}.` : passou(i + 1) ? `${x} é menor que ${topo}, então \`topo\` vai mudar.` : `${x} não é menor que ${topo}, então \`topo\` continua ${topo}.`;
  };
  const VAZIO = { x: [], topo: [], saida: [], notas: false };
  // com o sinal certo, a variável guarda cada nota que passa da anterior
  const xs = quadro.at(-1).x, CERTO = { notas: true, x: xs, saida: [DADOS.saidaCerta], topo: xs.reduce((r, v) => (!r.length || +v > +r.at(-1) ? [...r, v] : r), []) };
  const lista = (n) => $(`.var[data-var="${n}"] .historico`), frase = $('.frase'), celulas = $$('.celulas b'), faixa = $('.codigo-faixa', ed);
  let ultimo = null;
  function voar(de, para, texto) {
    if (calmo || !de || !para) return;
    const a = de.getBoundingClientRect(), b = para.getBoundingClientRect(), v = document.createElement('div');
    v.className = 'voando'; v.textContent = texto; v.style.fontSize = getComputedStyle(para).fontSize;
    document.body.append(v);
    para.style.opacity = 0;
    const meio = `translate(${(a.left + b.left) / 2 + 26}px,${(a.top + b.top) / 2}px)`;
    v.animate([{ transform: `translate(${a.left}px,${a.top}px)`, easing: 'cubic-bezier(.33,0,.67,.33)' }, { transform: meio, easing: 'cubic-bezier(.33,.67,.67,1)' }, { transform: `translate(${b.left}px,${b.top}px)` }], { duration: 300, fill: 'both' }).onfinish = () => { v.remove(); para.style.opacity = ''; };
  }
  // i: passo do rastro; 'le' olha a linha 5; 'certo' é o programa já corrigido
  let linhaViva = 1;
  function mostrarPasso(i) {
    if (i === ultimo) return;
    const q = i === 'certo' ? CERTO : i === 'le' ? quadro.at(-1) : quadro[i] ?? VAZIO, antes = quadro[ultimo], avancou = i === ultimo + 1 && antes;
    ultimo = i;
    for (const n of ['x', 'topo', 'saida']) lista(n).innerHTML = q[n].map((v, k) => `<b${k < q[n].length - 1 ? ' class="velho"' : ''}>${esc(v)}</b>`).join('');
    $('.var[data-var="notas"]').classList.toggle('tem', q.notas);
    const p = PASSOS[i], lendo = p && /`x` com/.test(p.frase) ? q.x.length - 1 : -1;
    celulas.forEach((c, k) => c.classList.toggle('lida', k === lendo));
    frase.innerHTML = p ? `Linha ${p.linha}: ${crases(dizer(i))}` : '';
    linhaViva = p?.linha ?? (i === 'le' || i === 'certo' ? 5 : 1);
    faixa.style.opacity = p || linhaViva === 5 ? 1 : 0;
    faixa.style.setProperty('--y', linhaViva - 1);
    linhas.forEach((l, k) => l.classList.toggle('viva', k === linhaViva - 1));
    if (!avancou) return;
    if (q.x.length > antes.x.length) voar(celulas[q.x.length - 1], lista('x').lastChild, q.x.at(-1));
    else if (q.topo.length > antes.topo.length && q.x.length) voar(lista('x').lastChild, lista('topo').lastChild, q.topo.at(-1));
  }

  const tl = linhaDoTempo(sec, () => {
    camera();
    const t = tl.time();
    tela.classList.toggle('certa', t > 7);
    ed.classList.toggle('foco', t > 6.6 && t < 7.75);
    mostrarPasso(t >= 7.6 ? 'certo' : t >= 6.55 ? 'le' : Math.min(PASSOS.length - 1, Math.floor(est.passo)));
  });
  hora = () => tl.time();
  const leg = (n) => $(`[data-legenda="${n}"]`), fala = (n) => $(`[data-fala="${n}"]`, sec);
  const bola = $('.bola', heroi);
  tl.set(bola, { opacity: 0 }, 0.05);
  tl.to('.heroi', { opacity: 0, y: calmo ? 0 : -30, duration: 0.3, ease: 'power1.in' }, 0.1);
  tl.set('.heroi', { visibility: 'hidden' }, 0.42);
  falar(tl, leg('prova'), 0.4, 1.3);
  falar(tl, leg('ganho'), 1.25, 2.4);
  tl.to(est, { cam: 1, duration: 1.1, ease: 'sine.inOut' }, 2.1);
  falar(tl, fala('ed1'), 2.9, 3.7);
  tl.to(est, { perto: 1, duration: 0.6, ease: 'sine.inOut' }, 3.6);
  falar(tl, fala('regras'), 4.05, 4.95);
  tl.fromTo('.mesa-teste', { opacity: 0, y: calmo ? 0 : 24 }, { opacity: 1, y: 0, duration: 0.25, ease: 'power3.out', immediateRender: false }, 4.8);
  falar(tl, fala('passos'), 4.95, 6.55);
  tl.fromTo(est, { passo: -0.02 }, { passo: PASSOS.length - 0.5, duration: 1.45, immediateRender: false }, 5.02);
  falar(tl, fala('leia'), 6.55, 7.45);
  const [velho, novo] = $$('.sinal i', ed), some = calmo ? 0 : '0.7em';
  tl.fromTo(velho, { opacity: 1, y: 0 }, { opacity: 0, y: calmo ? 0 : '-0.7em', duration: 0.12, ease: 'power1.in', immediateRender: false }, 7.48);
  tl.fromTo(novo, { opacity: 0, y: some }, { opacity: 1, y: 0, duration: 0.16, ease: 'power2.out', immediateRender: false }, 7.57);
  falar(tl, fala('troca'), 7.45, 8.25);
  tl.to('.mesa-teste', { opacity: 0, duration: 0.15 }, 8.2);
  tl.to(est, { perto: 0, duration: 0.6, ease: 'sine.inOut' }, 8.25);
  falar(tl, fala('ed2'), 8.75);

  // o ponto sai da logo, pula para o cursor na tela do rapaz, vai até a saída do programa e depois acompanha as linhas
  alvos.tomada = () => {
    const t = tl.time(), d = estreita() ? 11 : 15;
    if (t <= 0.05) return null;
    if (est.perto > 0.3) {
      const c = t > 4.05 && t < 5.02 ? 4 : linhaViva, r = linhas[c - 1].getBoundingClientRect();
      return { x: r.left - (estreita() ? 12 : r.height * 0.85), y: r.top + r.height / 2, d, cor: VERDE };
    }
    const saida = t > 3, r = $(saida ? '.na-saida' : '.cursor', tela).getBoundingClientRect();
    return { x: r.left + r.height * (saida ? 0.7 : 0.5), y: r.top + r.height / 2, d: Math.max(5, Math.min(d, r.height * 0.6)), cor: VERDE };
  };
  alvos.tomada.origem = () => { const r = $('circle', bola).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, d: r.width }; };
  // a câmera dentro do código: chega nas linhas, abre para a tabela, fecha na linha 5 e abre de novo
  const se = $('.e-k', linhas[4]);
  const vista = viagem(sec, tl, [
    [0, 0, null, true],
    [4.15, 0.5, (W) => { const l = lugarEm(linhas[4], $('.mundo', sec)); return { x: l.x, y: l.y, z: estreita() ? 1 : 1.32, em: [l.x / W, 0.6] }; }],
    [4.72, 0.45],
    [6.45, 0.55, () => { const l = lugarEm(se, $('.mundo', sec)); return { x: l.x, y: l.y + l.h / 2, z: estreita() ? 1.55 : 2.7, em: [estreita() ? 0.08 : 0.1, 0.62] }; }],
    [7.75, 0.42, null, true],
  ]);
  veu = $('.veu', sec);
  // no quarto a imagem balança um pouco e acompanha o rato, então é pintada a cada quadro
  gsap.ticker.add(() => { if ((casa ? casa.u : est.cam) < 1 && !palco.classList.contains('longe')) camera(); });
  sec.emCasa = (u, p, pagina) => {
    casa = u === null ? null : { u };
    palco.classList.toggle('em-casa', !!casa);
    if (casa) tela.classList.add('certa');
    camera();
    if (!pagina) return;
    if (!casa) { pagina.style.transform = pagina.style.clipPath = pagina.style.opacity = ''; pagina.parentNode.classList.remove('saindo'); return; }
    // a última página some dentro do monitor enquanto a câmera se afasta
    pagina.style.transformOrigin = '0 0';
    const W = m.vw, H = m.vh, reto = 1 - suave(0, 0.5, p), alta = entre(Math.min(H, (W * 9) / 16), H, reto), de = (H - alta) / 2, cheia = [[0, 0], [W, 0], [W, H], [0, H]];
    pagina.style.transform = p > 0 && p < 1 && cantos ? `${perspectiva(W, alta, cantos.map(([x, y], i) => [entre(x, cheia[i][0], reto), entre(y, cheia[i][1], reto)]))} translateY(${-de}px)` : '';
    pagina.style.clipPath = p > 0 && p < 1 ? `inset(${de}px 0)` : '';
    pagina.style.opacity = 1 - suave(0.46, 0.64, p);
    pagina.parentNode.classList.toggle('saindo', p > 0);
  };
  sec.semTopo = () => est.cam > 0.2 && est.perto < 0.6; // com o editor inteiro na tela, o topo da página sai da frente
  medir(); camera();
  ScrollTrigger.addEventListener('refresh', () => { medir(); camera(); });
}

/* ================================================================= objetos */
{
  const sec = $('#objetos'), palco = $('.mundo', sec), pre = $('#codigo-aluno'), uml = $('#uml');
  const linhas = DADOS.aluno.split('\n');
  pre.innerHTML = linhas.map((l) => `<span class="l">${colorir(l) || ' '}</span>`).join('');
  const spans = $$('.l', pre), caixas = [];
  for (const l of DADOS.classes.split('\n')) {
    const abre = /class (\w+)\[/.exec(l), m = /^\s+([+#-])(.+)$/.exec(l);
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
    const s = spans[it.n], l = lugarEm(s, palco), fs = parseFloat(getComputedStyle(s).fontSize);
    return { x: l.x + /^\s*/.exec(linhas[it.n])[0].length * fs * 0.6, y: l.y, fs, h: l.h };
  };
  const doDestino = (it) => {
    const l = lugarEm(it.el, palco), cs = getComputedStyle(it.el), fs = parseFloat(cs.fontSize), larga = it.el.textContent.length * fs * 0.6;
    return { x: l.x + (cs.textAlign === 'center' ? (l.w - larga) / 2 : 0), y: l.y + parseFloat(cs.paddingTop), h: l.h - 2 * parseFloat(cs.paddingTop), fs };
  };
  let atual = null;
  const est = { i: -1 };
  const tl = linhaDoTempo(sec, () => {
    const i = Math.floor(est.i);
    atual = itens[i] ?? null;
    spans.forEach((s, k) => s.classList.toggle('foi', itens.slice(0, i + 1).some((it) => it.n === k) ));
  });
  const passo = 0.25, t0 = 0.12;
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
  const chega = (n, z, cy) => () => { const l = lugarEm(spans[n], palco); return { x: 0.5 * palco.offsetWidth, y: l.y, z: estreita() ? 1 : z, em: [0.5, estreita() ? l.y / palco.offsetHeight : cy] }; };
  viagem(sec, tl, [
    [0, 0, chega(2, 1.05, 0.42)],
    [t0 + passo * 2.6, 0.5, chega(9, 1.05, 0.52)],
    [t0 + passo * itens.length - 0.1, 0.45],
  ]);
  alvos.objetos = () => {
    if (!atual || atual.copia.style.opacity === '0' || tl.time() < t0) {
      if (!atual) return null;
      const r = atual.el.getBoundingClientRect();
      return { x: r.left + (atual.caixa ? 14 : -14), y: r.top + r.height / 2, d: 11, cor: VERDE_ESCURO };
    }
    const r = atual.copia.getBoundingClientRect();
    return { x: r.left - 14, y: r.top + r.height / 2, d: 11, cor: VERDE_ESCURO };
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
  p('msg').innerHTML = `${crases(/erro\[E2001\]: (.+)/.exec(DADOS.idadeErro)[1]).replace(/^o/, 'O')}. O programa não foi executado.`;
  p('dica').innerHTML = `Sugestão do Gandr: ${crases(/sugestão: (.+)/.exec(DADOS.idadeErro)[1])}.`;
  p('saida').textContent = DADOS.idadeSaida;
  const tl = linhaDoTempo(sec);
  tl.to($$('.risco', cx), { scaleX: 1, duration: 0.22, stagger: 0.08, ease: 'power2.out' }, 0.72);
  tl.fromTo($$('.rotulo', cx), { opacity: 0, y: calmo ? 0 : -8 }, { opacity: 1, y: 0, duration: 0.18, stagger: 0.1 }, 0.82);
  falar(tl, p('msg'), 0.85, 1.4);
  falar(tl, p('dica'), 1.4, 2.0);
  tl.to($('.errada', cx), { opacity: 0, y: calmo ? 0 : '-0.4em', duration: 0.16, ease: 'power1.in' }, 1.62);
  tl.fromTo($('.erro-certa', cx), { opacity: 0, y: calmo ? 0 : '0.4em' }, { opacity: 1, y: 0, duration: 0.22, ease: 'power3.out', immediateRender: false }, 1.76);
  falar(tl, p('saida'), 2.1);
  const mais = $('.mais', cx), mundo = $('.mundo', sec), perto = (z, cy) => (W) => { const l = lugarEm(cx, mundo), fs = parseFloat(getComputedStyle(cx).fontSize); return { x: l.x, y: l.y + fs * 2.85, z: estreita() ? 1 : z, em: [l.x / W, cy] }; };
  viagem(sec, tl, [[0, 0], [0.45, 0.5, perto(1.42, 0.56)], [2.0, 0.5]]);
  alvos.erro = () => {
    const t = tl.time(), r = cx.getBoundingClientRect(), fs = parseFloat(getComputedStyle(cx).fontSize), d = estreita() ? 11 : 16;
    if (t > 2.1) { const s = p('saida').getBoundingClientRect(); return { x: s.left + Math.min(s.width, p('saida').textContent.length * 0.6 * parseFloat(getComputedStyle(p('saida')).fontSize)) + d * 1.6, y: s.top + s.height / 2, d, cor: VERDE }; }
    if (t > 0.5 && t < 1.7) { const a = mais.getBoundingClientRect(); return { x: a.left + a.width / 2, y: a.top + a.height * (estreita() ? 0.02 : 0.16), d, cor: t > 0.68 ? CORAL : VERDE }; }
    return { x: r.left - (estreita() ? 11 : 26), y: r.top + r.height * (t < 0.25 ? 0.25 : 0.75), d, cor: VERDE };
  };
}

/* =================================================================== volta */
{
  const sec = $('#volta'), cod = montarCodigo($('#codigo-volta'), 'gandr'), tl = linhaDoTempo(sec, () => cod.pintar()), f = (n) => $(`[data-fala="${n}"]`, sec);
  gsap.set(f('volta1'), { opacity: 1 });
  tl.to(f('volta1'), { opacity: 0, y: calmo ? 0 : -18, duration: 0.15 }, 0.75);
  cod.trocar(tl, 'gandr', 'java', 0.6, 1.0);
  falar(tl, f('volta2'), 0.95, 2.05);
  tl.fromTo(['casca1', 'casca2', 'casca3', 'casca4'].map((n) => cod.pecas[n].d), { opacity: 1 }, { opacity: 0.28, duration: 0.2, immediateRender: false }, 1.6);
  falar(tl, f('volta3'), 2.05, 3.35);
  cod.trocar(tl, 'java', 'cs', 3.2, 0.7);
  falar(tl, f('volta4'), 3.35);
  // ao lado fica o programa em Gandr, com a mesma linha acesa
  const antigo = $('#lembra'), IGUAL = { 2: 0, 3: 1, 4: 2, 5: 3, 7: 5 };
  antigo.innerHTML = PROGRAMAS.gandr.map(([r, ps]) => `<span class="l">${'    '.repeat(r)}${colorir(ps.map((p) => p[1]).join(''))}</span>`).join('');
  tl.fromTo('.lembra', { opacity: 0, y: calmo ? 0 : 20 }, { opacity: 1, y: 0, duration: 0.25, ease: 'power3.out', immediateRender: false }, 1.3);
  const naLinha = (y, x, z, cy = 0.56) => (W) => { const el = cod.el, fs = parseFloat(getComputedStyle(el).fontSize); return { x: el.offsetLeft + x * fs * 0.6, y: el.offsetTop + (y + 0.5) * fs * 1.72, z: estreita() ? 1 : z, em: estreita() ? [(el.offsetLeft + x * fs * 0.6) / W, (el.offsetTop + (y + 0.5) * fs * 1.72) / $('.palco', sec).clientHeight] : [x ? 0.15 : 0.1, cy] }; };
  viagem(sec, tl, [[0, 0, naLinha(2, 0, 1.3)], [0.55, 0.6], [2.0, 0.55, naLinha(4, 8, 1.14, 0.6)], [2.65, 0.4, naLinha(7, 8, 1.14, 0.76)], [3.25, 0.55]]);
  alvos.volta = () => {
    const t = tl.time(), d = estreita() ? 11 : 15, y = t < 0.9 ? 0 : t < 1.6 ? 2 : t < 1.8 ? 3 : t < 2.05 ? 5 : t < 2.7 ? 4 : t < 3.3 ? 7 : t < 3.95 ? 4 : 7;
    [...antigo.children].forEach((l, i) => l.classList.toggle('viva', i === IGUAL[y]));
    return { ...cod.linha(y), d, cor: VERDE_ESCURO };
  };
}

/* =================================================================== tempo */
{
  const N = 3410, sec = $('#tempo'), cv = $('#pontos'), ct = cv.getContext('2d'), num = $('#conta-pontos'), est = { n: 0, k: 0 };
  let g = null;
  function medir() {
    const w = cv.clientWidth, h = cv.clientHeight * 0.9, dpr = Math.min(2, devicePixelRatio), lado = parseFloat(getComputedStyle($('.topo')).paddingLeft);
    cv.width = w * dpr; cv.height = cv.clientHeight * dpr;
    const larg = w - 2 * lado;
    let cols = Math.ceil(Math.sqrt((N * larg) / h));
    while (Math.ceil(N / cols) * (larg / cols) > h) cols++;
    g = { w, h, dpr, lado, cols, c: larg / cols };
    pintar();
  }
  const lugar = (i) => ({ x: g.lado + ((i % g.cols) + 0.5) * g.c, y: (Math.floor(i / g.cols) + 0.5) * g.c });
  // a câmera começa em cima do primeiro ponto, que é a vez do VisuAlg, e se afasta até caberem todos
  const lente = () => {
    const z = calmo ? 1 : 15 ** (1 - est.k), l = calmo ? 1 : (15 - z) / 14, a = lugar(0);
    return { z, x: entre(g.w * 0.5 - a.x * 15, 0, l), y: entre(g.h * 0.5 - a.y * 15, 0, l) };
  };
  function pintar() {
    const n = Math.round(est.n);
    const v = lente(), D = g.dpr;
    ct.setTransform(D, 0, 0, D, 0, 0);
    ct.clearRect(0, 0, g.w, g.h * 1.2);
    ct.setTransform(D * v.z, 0, 0, D * v.z, D * v.x, D * v.y);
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
  tl.fromTo(est, { k: 0 }, { k: 1, duration: 1.7, ease: 'sine.inOut' }, 0.15);
  ScrollTrigger.addEventListener('refresh', medir);
  medir();
  alvos.tempo = () => {
    const r = cv.getBoundingClientRect(), p = lugar(Math.min(N - 1, Math.max(0, Math.round(est.n) - 1))), v = lente();
    return { x: r.left + v.x + p.x * v.z, y: r.top + v.y + p.y * v.z, d: Math.max(12, g.c * 0.72 * v.z), cor: VERDE };
  };
}

/* ================================================================== editor */
{
  /* Os quadros foram gravados no editor de verdade. A rolagem passa um por um, para a frente e para trás, e o ponto verde
     acompanha a linha, a caixa ou o botão em uso. */
  const sec = $('#editor'), cv = $('#uso'), ct = cv.getContext('2d'), est = { q: 0 };
  let tipo = '', fotos = [], pintado = null;
  function preparar() {
    const novo = estreita() ? 'c' : 'd';
    if (novo === tipo) return;
    tipo = novo; pintado = null;
    [cv.width, cv.height] = tipo === 'd' ? [1920, 1080] : [750, 1290];
    fotos = USO[tipo].quadros.map(([nome]) => Object.assign(new Image(), { onload: pintar, src: `uso/${tipo}-${nome}.webp` }));
  }
  const atual = () => Math.min(fotos.length - 1, Math.max(0, Math.floor(est.q)));
  function pintar() {
    let k = atual();
    while (k > 0 && !fotos[k]?.naturalWidth) k--; // enquanto um quadro não chega, fica o anterior
    const f = fotos[k];
    if (f?.naturalWidth && pintado !== f) { ct.drawImage(f, 0, 0, cv.width, cv.height); pintado = f; }
  }
  // os quadros só são baixados quando a cena está chegando
  new IntersectionObserver((es, eu) => { if (es.some((e) => e.isIntersecting)) { preparar(); eu.disconnect(); ScrollTrigger.addEventListener('refresh', preparar); } }, { rootMargin: '350% 0px' }).observe(sec);
  const tl = linhaDoTempo(sec, pintar), f = (n) => $(`[data-fala="${n}"]`, sec);
  const I = ['a', 'b', 'c'].map((a) => USO.d.quadros.findIndex(([n]) => n[0] === a)), n = USO.d.quadros.length;
  gsap.set(f('uso0'), { opacity: 1 });
  tl.to(f('uso0'), { opacity: 0, y: calmo ? 0 : -18, duration: 0.15, ease: 'power1.in' }, 0.55);
  falar(tl, f('uso1'), 0.7, 2.05);
  tl.fromTo(est, { q: 0 }, { q: I[1] - 0.01, duration: 1.3, immediateRender: false }, 0.65);
  falar(tl, f('uso2'), 2.05, 3.4);
  tl.fromTo(est, { q: I[1] }, { q: I[2] - 0.01, duration: 1.2, immediateRender: false }, 2.12);
  falar(tl, f('uso3'), 3.4);
  tl.fromTo(est, { q: I[2] }, { q: n - 0.01, duration: 0.95, immediateRender: false }, 3.45);
  // a câmera chega perto do painel em uso
  const mundo = $('.mundo', sec), em = (x, y, z) => () => { const l = lugarEm(cv, mundo), W = mundo.offsetWidth, H = mundo.offsetHeight; return { x: W / 2 + (x - 0.5) * l.w, y: l.y + y * l.h, z: estreita() ? 1 : z, em: estreita() ? [0.5 + ((x - 0.5) * l.w) / W, (l.y + y * l.h) / H] : [0.5, 0.6] }; };
  viagem(sec, tl, [[0, 0, null, true], [0.55, 0.5, em(0.52, 0.42, 1.17)], [1.95, 0.4, em(0.5, 0.42, 1.17)], [3.3, 0.35, em(0.49, 0.42, 1.17)], [4.0, 0.35, em(0.52, 0.42, 1.17)]]);
  alvos.editor = () => {
    const p = USO[tipo || 'd'].quadros[atual()], r = cv.getBoundingClientRect(), k = r.width / USO[tipo || 'd'].L[0];
    if (!p || p.length < 3) return null;
    return { x: r.left + (p[4] <= 3 ? p[1] + 11 : p[1] - 9) * k, y: r.top + p[2] * k, d: estreita() ? 9 : 13, cor: VERDE_ESCURO };
  };
}

/* =============================================================== para quem */
if (!calmo) $$('.quem h2, .quem li').forEach((el) => gsap.from(el, { y: 34, opacity: 0, duration: 0.7, ease: 'power3.out', scrollTrigger: { trigger: el, start: 'top 88%' } }));

/* ==================================================== de uma cena para outra
   A rolagem que ficava entre o fim de uma cena e o começo da próxima (uma tela) é a passagem: a câmera entra no ponto
   verde, que se abre até tomar a janela, e a próxima cena está dentro dele. Da última, ela sai de volta para o quarto. */
const secoes = $$('main > section'), cenas = $$('main > .cena'), topo = $('.topo'), tomada = $('#tomada');
document.documentElement.classList.add('voo');
const disco = document.createElement('div');
disco.id = 'portal';
$('main').append(disco);
cenas.forEach((s, i) => { s.palco = $('.palco', s) ?? tomada.palco; if (s.palco && s.id !== 'casa') s.palco.style.zIndex = i + 1; });
let S = scrollY, H = innerHeight, faixas = [], indo = null, origem = null, relogio = 0, enchendo = false;
function medirPagina() {
  H = tomada.palco.clientHeight;
  faixas = secoes.map((s) => { const r = s.getBoundingClientRect(); return { s, de: r.top + scrollY, ate: r.bottom + scrollY }; });
}
// girar o celular ou mudar a janela muda a altura das cenas: a rolagem volta para o mesmo ponto da mesma cena
let janela = [innerWidth, innerHeight], volta = null;
ScrollTrigger.addEventListener('refreshInit', () => {
  if (!faixas.length || (janela[0] === innerWidth && Math.abs(janela[1] - innerHeight) < 120)) return;
  const i = faixas.findLastIndex((f) => S >= f.de), f = faixas[i];
  volta = f && S > 4 ? { i, p: (S - f.de) / Math.max(1, f.ate - f.de - H) } : null;
  janela = [innerWidth, innerHeight];
});
ScrollTrigger.addEventListener('refresh', () => {
  medirPagina(); indo = null;
  if (!volta) return;
  const f = faixas[volta.i], y = f.de + volta.p * Math.max(1, f.ate - f.de - H);
  volta = null;
  requestAnimationFrame(() => { scrollTo(0, y); S = scrollY; });
});
medirPagina();

{
  const sec = $('#casa'), tl = linhaDoTempo(sec);
  tl.set('.casa-texto', { visibility: 'visible' }, 0.55);
  falar(tl, '.casa-texto', 0.6);
  sec.anda = (p) => {
    const t = tl.time();
    if (p <= 0) return tomada.emCasa(null, 0, $('#volta').palco.lente);
    tomada.emCasa(p < 1 ? entre(1, 0.55, suave(0, 1, p)) : entre(0.55, 0, suave(0, 0.95, t)), p, $('#volta').palco.lente);
  };
  alvos.casa = () => {
    if (tl.time() < 0.7) return null;
    const r = document.createRange(), c = $('.casa-texto .fim-codigo');
    r.selectNodeContents(c);
    const b = r.getBoundingClientRect(), d = estreita() ? 11 : 16;
    return { x: b.right + d * 1.3, y: b.top + b.height * 0.55, d, cor: VERDE };
  };
}

function passar(de, para, p) {
  const l0 = de.palco.lente, l1 = para.palco.lente;
  if (indo !== para) {
    // o buraco se abre onde o ponto estava
    indo = para;
    l0.style.transform = '';
    origem = alvos[de.id]?.() ?? { x: innerWidth / 2, y: H / 2, d: 14 };
  }
  if (calmo) { para.palco.style.clipPath = 'none'; para.palco.style.opacity = suave(0.3, 0.7, p); return; }
  const { x, y } = origem, longe = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, H - y)) + 10;
  const verde = entre(origem.d / 2, longe, suave(0, 0.8, p) ** 2.2), dentro = longe * suave(0.16, 1, p) ** 2.4;
  l0.style.transformOrigin = l1.style.transformOrigin = `${x}px ${y}px`;
  l0.style.transform = `scale(${(1 + 1.9 * p * p).toFixed(4)})`;
  l1.style.transform = `scale(${entre(0.62, 1, 1 - (1 - p) ** 2.2).toFixed(4)})`;
  disco.style.zIndex = de.palco.style.zIndex;
  disco.style.transform = `translate(${x}px,${y}px) scale(${verde / 100})`;
  para.palco.style.clipPath = `circle(${dentro.toFixed(1)}px at ${x}px ${y}px)`;
}

gsap.ticker.add(() => {
  const agora = performance.now(), dt = Math.min(0.25, (agora - relogio) / 1000 || 0.016), k = calmo ? 1 : 1 - Math.exp(-dt * 9);
  relogio = agora;
  const falta = Math.abs(scrollY - S); // num salto grande, como o de um link, a câmera corta em vez de atravessar tudo
  S = falta < 0.3 || falta > H * 2.5 ? scrollY : entre(S, scrollY, k);
  rato.x = entre(rato.x, rato.ax, k * 0.5); rato.y = entre(rato.y, rato.ay, k * 0.5);

  let passando = false, quanto = 0, casaP = 0;
  const vistos = new Set();
  faixas.forEach((f, i) => {
    if (!cenas.includes(f.s)) return;
    const chega = i ? (S - f.de + H) / H : 1, perto = chega > 0 && S < f.ate;
    if (f.s.id === 'casa') { casaP = Math.min(1, Math.max(0, chega)); if (perto) vistos.add(tomada.palco); return; }
    if (!perto) return;
    vistos.add(f.s.palco);
    if (chega < 1) { passando = true; quanto = chega; passar(faixas[i - 1].s, f.s, chega); }
    else if (f.s.palco.style.clipPath) { f.s.palco.style.clipPath = f.s.palco.style.opacity = f.s.palco.lente.style.transform = ''; }
  });
  if (!passando && indo) { indo = null; disco.style.transform = 'scale(0)'; cenas.forEach((s) => { if (s.palco.lente && s.id !== 'casa') s.palco.lente.style.transform = ''; }); }
  for (const s of cenas) if (s.id !== 'casa') s.palco.classList.toggle('longe', !vistos.has(s.palco));
  // no fim da volta ao quarto, o ponto depois do "Olá, mundo!" cresce até virar o fundo verde da parte seguinte
  const fc = faixas.find((f) => f.s.id === 'casa'), abre = calmo ? 0 : suave(0, 1, (S - (fc.ate - H * 1.46)) / (H * 0.5));
  if (abre > 0 && S < fc.ate) {
    const o = alvos.casa() ?? { x: 0, y: H, d: 14 };
    disco.style.zIndex = 13;
    disco.style.transform = `translate(${o.x}px,${o.y}px) scale(${entre(o.d / 2, Math.hypot(Math.max(o.x, innerWidth - o.x), Math.max(o.y, H - o.y)) + 10, abre ** 2.2) / 100})`;
  } else if (enchendo) disco.style.transform = 'scale(0)';
  enchendo = abre > 0 && S < fc.ate;
  document.documentElement.classList.toggle('enchendo', enchendo);
  // de volta ao quarto, o palco da tomada passa para baixo do último
  if (casaP > 0 || $('#casa').andou) { $('#casa').anda(casaP); $('#casa').andou = casaP > 0; tomada.palco.style.zIndex = casaP > 0 ? cenas.length - 2 : 1; }
  for (const v of viagens) if (vistos.has(v.sec.palco)) v.pintar();

  const presa = faixas.find((f) => cenas.includes(f.s) && S >= f.de - 2 && S <= f.ate - H + 2)?.s;
  const cena = presa ? alvos[presa.id] : null;
  PONTO.andar(cena ? cena() : null, agora, cena?.origem);
  const cima = faixas.findLast((f) => S >= f.de - (cenas.includes(f.s) ? H * 0.3 : 34))?.s ?? secoes[0];
  const tom = abre > 0.93 ? 'verde' : cima.dataset.tom, 
    naLista = cima.id === 'quem' && $('h2', cima).getBoundingClientRect().top < 76 && cima.lastElementChild.getBoundingClientRect().bottom > 40; // a lista passa por baixo do topo
  if (topo.dataset.tom !== tom) topo.dataset.tom = tom;
  topo.classList.toggle('fora', !!cima.semTopo?.() || (passando && quanto > 0.04 && quanto < 0.8) || (casaP > 0.04 && casaP < 1) || (abre > 0.05 && abre < 0.95) || naLista);
  topo.classList.toggle('rolou', S > H * 0.5);
});
// quem anda com o teclado vai junto com o link que recebeu o foco
addEventListener('focusin', (e) => {
  const s = cenas.find((c) => c.palco?.contains(e.target)), f = s && faixas.find((x) => x.s === (e.target.closest('.casa-texto') ? $('#casa') : s));
  if (f && (S < f.de - 2 || S > f.ate - H + 2)) scrollTo(0, e.target.closest('.heroi') ? 0 : f.ate - H);
});
document.fonts?.ready.then(() => ScrollTrigger.refresh());
}
