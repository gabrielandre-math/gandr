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
const REALCE = /("(?:[^"\\]|\\.)*"?|\}"|^\$\{)|\b(\d+(?:\.\d+)?)\b|\b(public|class|static|void|new|for|foreach|in|var|print|para cada|para|em|escreva|classe|herda|construtor|protegido|novo|isto)\b|\b(double|String|texto|real|inteiro)\b|(#nivel \w+)/g;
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
    d.innerHTML = textos.map((t) => `<span>${nome === 'media' || nome === 'junta' ? `<span class="s">${esc(t)}</span>` : colorir(t)}</span>`).join('');
    const aqui = LUGAR[inicial][nome], lugar = aqui ?? LINGUAS.map((l) => LUGAR[l][nome]).find(Boolean);
    d.pos = { x: lugar.x, r: lugar.r, y: lugar.y };
    d.ini = { o: aqui ? 1 : 0 };
    [...d.children].forEach((s, i) => { s.ini = { o: textos[i] === lugar.texto ? 1 : 0, y: 0 }; s.style.opacity = s.ini.o; s.some = true; });
    d.style.opacity = d.ini.o;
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
  nums.forEach((n, i) => { n.ini = { o: i < total(inicial) ? 0.6 : 0 }; n.style.opacity = n.ini.o; });

  // Leva o texto de uma língua para outra dentro da linha do tempo tl
  function trocar(tl, de, para, quando, dura) {
    for (const nome of nomes) {
      const a = LUGAR[de][nome], b = LUGAR[para][nome], { d, textos } = pecas[nome];
      if (!a && !b) continue;
      if (a && !b) { mover(tl, d, quando, dura * 0.25, { o: 0 }, null, 'entra'); continue; }
      // quando o programa cresce, as linhas de baixo abrem espaço primeiro
      const ordem = total(para) > total(de) ? total(para) - 1 - b.y : b.y;
      const atraso = quando + dura * (0.2 + 0.045 * ordem), tempo = calmo ? 0.01 : dura * 0.42;
      const fica = d.children[textos.indexOf(b.texto)], la = { x: b.x, r: b.r, y: b.y };
      if (!a) {
        mover(tl, d.pos, atraso, 0, la);
        mover(tl, d, atraso + tempo * 0.7, dura * 0.25, { o: 1 });
        [...d.children].forEach((o) => mover(tl, o, atraso, 0, { o: o === fica ? 1 : 0, y: 0 }));
        continue;
      }
      mover(tl, d.pos, atraso, tempo, la, null, 'meio');
      if (a.texto !== b.texto) {
        const dy = calmo ? 0 : 0.7;
        mover(tl, d.children[textos.indexOf(a.texto)], atraso, tempo * 0.5, { o: 0, y: -dy }, null, 'entra');
        mover(tl, fica, atraso + tempo * 0.45, tempo * 0.5, { o: 1, y: 0 }, { o: 0, y: dy }, 'sai');
      }
    }
    const ta = total(de), tb = total(para);
    if (tb < ta) nums.slice(tb, ta).forEach((n) => mover(tl, n, quando, dura * 0.2, { o: 0 }));
    else if (tb > ta) nums.slice(ta, tb).forEach((n) => mover(tl, n, quando + dura * 0.6, dura * 0.2, { o: 0.6 }));
  }
  const faixa = $('.codigo-faixa', el);
  let vez = 0;
  function pintar() {
    let mudou = false;
    for (const { d } of Object.values(pecas)) {
      const p = d.pos, t = `translate(calc(${p.x.toFixed(2)}ch + ${p.r.toFixed(3)} * var(--rec)),calc(${p.y.toFixed(3)} * var(--lh) * 1em))`;
      if (d.dito !== t) { d.style.transform = d.dito = t; mudou = true; }
    }
    // o WebKit deixava na tela um pedaço que já tinha sumido: trocar o fundo, que não se vê, faz ele pintar o bloco inteiro
    if (mudou) el.style.backgroundColor = `rgba(244,242,238,${(vez = 1 - vez) ? 0.01 : 0.02})`;
  }
  pintar();
  const linha = (y) => {
    const r = nums[y].getBoundingClientRect(); // na tela, já com a câmera
    return estreita() ? { x: r.right - r.width * 0.3, y: r.top + r.height / 2 } : { x: r.left - r.width * 0.75, y: r.top + r.height / 2 };
  };
  return { el, pecas, nums, trocar, faixa, linha, pintar };
}

/* O que aparece e some na tela sai sempre da hora da cena, e nunca do que a animação deixou para trás: cada elemento tem
   uma trilha de mudanças, e a cada quadro ele recebe o valor daquela hora. Assim, rolar para trás, recarregar ou mudar a
   janela dá sempre no mesmo desenho. */
const JEITO = { reto: (k) => k, entra: (k) => k * k, sai: (k) => 1 - (1 - k) ** 4, meio: (k) => (k < 0.5 ? 4 * k ** 3 : 1 - (2 - 2 * k) ** 3 / 2) };
function mover(tl, el, quando, dura, para, de = null, jeito = 'reto') {
  let r = tl.trilhas.get(el);
  if (!r) tl.trilhas.set(el, (r = { ini: el.ini ?? { ...el }, passos: [] }));
  r.passos.push({ quando, dura, para, de, jeito });
}
function pintarTrilhas(tl) {
  const t = tl.time();
  let mudou = false;
  for (const [el, { ini, passos }] of tl.trilhas) {
    const v = { ...ini };
    for (const p of passos) {
      if (t < p.quando) break;
      const k = p.dura ? JEITO[p.jeito](Math.min(1, (t - p.quando) / p.dura)) : 1;
      for (const c in p.para) v[c] = entre(p.de?.[c] ?? v[c] ?? 0, p.para[c], k);
    }
    if (!el.style) { Object.assign(el, v); continue; }
    const css = `${v.o.toFixed(3)} ${(v.y ?? 0).toFixed(3)}`;
    if (el.pintado === css) continue;
    el.pintado = css; mudou = true;
    el.style.opacity = v.o.toFixed(3);
    if ('y' in v) el.style.transform = v.y ? `translateY(${v.y.toFixed(3)}${el.unidade ?? 'em'})` : '';
    if (el.some) el.style.visibility = v.o ? 'visible' : 'hidden';
  }
  return mudou;
}
// um elemento que entra subindo um pouco e, se tiver hora para isso, sai subindo; sem `de`, ele já começa na tela
const falar = (tl, el, de, ate) => {
  el.unidade = 'px'; el.ini = { o: de === null ? 1 : 0, y: 0 };
  if (de !== null) mover(tl, el, de, 0.24, { o: 1, y: 0 }, { o: 0, y: calmo ? 0 : 26 }, 'sai');
  if (ate) mover(tl, el, ate - 0.15, 0.15, { o: 0, y: calmo ? 0 : -18 }, null, 'entra');
};
function linhaDoTempo(sec, onUpdate) {
  const telas = parseFloat(sec.dataset.tempo ?? sec.style.getPropertyValue('--telas')) - 1; // data-tempo: a duração da cena, que a rolagem (--telas) pode percorrer mais depressa
  // o WebKit deixava na tela restos da frase que saiu: a tampa, da cor do fundo e quase transparente, muda junto e faz ele pintar o lugar de novo
  const tampas = $$('.falas, .erro-pe', sec).map((e) => { const i = document.createElement('i'); i.className = 'tampa'; e.prepend(i); return i; }), cor = sec.dataset.tom === 'papel' ? '244,242,238' : '22,22,20';
  let vez = 0;
  const pintar = () => { if (pintarTrilhas(tl)) for (const i of tampas) i.style.backgroundColor = `rgba(${cor},${(vez = 1 - vez) ? 0.01 : 0.02})`; onUpdate?.(); };
  // só a cena dos objetos anima valores medidos na janela, que são medidos de novo quando ela muda
  const tl = gsap.timeline({ defaults: { ease: 'none' }, onUpdate: pintar, scrollTrigger: { trigger: sec, start: 'top top', end: 'bottom bottom', scrub: calmo ? true : 0.5, invalidateOnRefresh: sec.id === 'objetos' } });
  tl.trilhas = new Map();
  tl.to({}, { duration: telas }, 0);
  ScrollTrigger.addEventListener('refresh', pintar);
  return tl;
}
/* ---------------------------------------------------------------- câmera
   Cada quadra vira uma lente, que a passagem de uma cena para outra aumenta e diminui. Dentro dela, o .mundo é o que a
   câmera filma: uma viagem é uma lista de poses, cada uma com a hora de sair, a duração e para onde olhar. Entre uma pose
   e a próxima a câmera continua chegando perto, devagar, para nada ficar parado na tela. */
for (const p of $$('.cena > .quadra')) {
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
  const mundo = $('.mundo', sec), quadra = $('.quadra', sec);
  let quadros = [], ult = '';
  if (comVeu) mundo.insertAdjacentHTML('afterend', '<div class="veu"></div>');
  // pose: [hora, duração, () => ({ x, y, z, em: [cx, cy] })], com x e y no mundo e em onde eles ficam na janela, de 0 a 1; firme: a câmera não continua andando depois dela
  function medir() {
    const W = quadra.clientWidth, H = quadra.clientHeight;
    quadros = poses.map(([t, d, olhar, firme]) => {
      const o = olhar?.(W, H);
      return { t, d, firme, v: o ? { z: o.z, x: o.em[0] * W - o.x * o.z, y: o.em[1] * H - o.y * o.z } : { z: 1, x: 0, y: 0 } };
    });
    pintar();
  }
  function pintar() {
    if (!quadros.length) return;
    const W = quadra.clientWidth, H = quadra.clientHeight, t = tl.time();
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
    const css = `translate(${W / 2}px,${H / 2}px) perspective(1500px) rotateX(${(-rato.y * 2.2).toFixed(3)}deg) rotateY(${(rato.x * 3).toFixed(3)}deg) translate(${(v.x - W / 2).toFixed(2)}px,${(v.y - H / 2).toFixed(2)}px) scale(${v.z.toFixed(4)})`;
    if (css !== ult) mundo.style.transform = ult = css;
  }
  const eu = { sec, medir, pintar, poses: () => quadros };
  viagens.push(eu);
  ScrollTrigger.addEventListener('refresh', medir);
  return eu;
}

const alvos = {}; // o que cada cena responde quando perguntam onde o ponto está

/* ---------------------------------------------------------------- assistir
   O desenho dos algoritmos é o mesmo do botão Assistir do editor: a pasta editor/ traz o imersivo.js, e assistir/ traz a
   execução de cada programa já gravada pelo Gandr. Nada disso é baixado antes de a cena estar chegando. Numa cena, quem
   manda no tempo é a rolagem: a primeira vez de cada coisa ocupa mais espaço, e o que se repete passa mais depressa. */
let motor = null;
const pegarMotor = () => (motor ??= Promise.all([import('./editor/imersivo.js'), document.fonts?.load("16px 'JetBrains Mono Variable'"), document.fonts?.load('16px Onest')]).then(([m]) => m).catch((e) => { motor = null; throw e; }));
const gravacoes = {};
const pegarGravacao = (nome) => (gravacoes[nome] ??= fetch(`assistir/${nome}.json`).then((r) => { if (!r.ok) throw new Error(r.status); return r.json(); }).catch((e) => { delete gravacoes[nome]; throw e; }));
const EXEMPLO = Object.fromEntries(window.EXEMPLOS.map((e) => [e.arq, e]));

const REALCE_GANDR = /(\/\/.*)|(#nivel \w+)|("(?:[^"\\]|\\.)*"?|`[^`]*`?)|(\b\d+(?:\.\d+)?\b)|\b(var|constante|para|cada|em|de|ate|passo|enquanto|faca|se|senao|escolha|caso|sustar|continuar|funcao|retorna|classe|herda|interface|construtor|privado|protegido|novo|isto|importar|nulo|nao|e|ou|verdadeiro|falso)\b|\b(inteiro|real|texto|logico|caractere|dicionario)\b/g;
const colorirGandr = (t) => {
  let r = '', i = 0;
  for (const m of t.matchAll(REALCE_GANDR)) {
    r += `${esc(t.slice(i, m.index))}<span class="${m[1] || m[2] ? 'd' : m[3] ? 's' : m[4] ? 'n' : m[5] ? 'k' : 't'}">${esc(m[0])}</span>`;
    i = m.index + m[0].length;
  }
  return r + esc(t.slice(i));
};
const emLinhas = (codigo) => codigo.split('\n').map((l, i) => `<span class="l" data-n="${i + 1}">${colorirGandr(l) || ' '}</span>`).join('');

// no celular, a cena fica entre o título e a linha do código
const entreOsTextos = (el) => {
  const r = $('.assiste-cena', el).getBoundingClientRect(), k = r.height / $('.assiste-cena', el).clientHeight || 1;
  const topo = ($('h2', el).getBoundingClientRect().bottom - r.top) / k + 10;
  $('.assiste-cena', el).style.setProperty('--topo', `${topo}px`);
  return { topo, base: (r.bottom - $('.assiste-linha', el).getBoundingClientRect().top) / k + 12 };
};
const cenasDoMotor = [];
// quando(): de 0 a 1, onde a rolagem está na execução. comeca(acontecimento): o primeiro que entra na cena
const EDITOR_WEB = $('.sua-abrir').getAttribute('href');
const tocaveis = [];
function assistir(sec, el, nome, { tl, de: comecaEm, ate: acabaEm, origens, visivel = () => true, margens, aumento, esconder, emPe, comeca = () => true, fala }) {
  const canvas = $('.assiste-cena', el), linhaEl = $('.assiste-linha', el), fraseEl = $('.assiste-frase', el), titulo = $('h2', el), codigoEl = $('.assiste-codigo', el), tom = sec.dataset.tom;
  if (codigoEl) codigoEl.innerHTML = emLinhas(EXEMPLO[nome].codigo);
  const quando = () => (tl.time() - comecaEm()) / (acabaEm() - comecaEm());
  let hora = [0, Infinity], cena = null, pedida = false, fins = [], de = 0, ult = '', falada = -1, ponto = null;
  function preparar() {
    pedida = true;
    Promise.all([pegarMotor(), pegarGravacao(nome)]).then(([m, g]) => m.cenaDaGravacao(canvas, g, { tema: tom === 'papel' ? 'claro' : 'escuro', margens, aumento, esconder, emPe, origens, parado: calmo })).then((c) => {
      cena = c;
      const evs = cena.acontecimentos, vezes = {};
      de = Math.max(0, evs.findIndex(comeca));
      let total = 0;
      fins = evs.slice(de).map((e) => { const n = (vezes[`${e.linha}${e.tipo}`] = (vezes[`${e.linha}${e.tipo}`] ?? -1) + 1); return (total += e.dura ** 0.8 * Math.max(0.34, 0.78 ** n)); }).map((x) => x / total);
      // o título só aparece enquanto a cena mostra o que ele diz
      if (fala) hora = fala(evs);
      el.classList.add('pronta');
      tocaveis.push({ sec, nome, em: quando, fins, duras: evs.slice(de).map((e) => e.dura), rolagem: (x) => { const s = tl.scrollTrigger; return s.start + ((comecaEm() + x * (acabaEm() - comecaEm())) / tl.duration()) * (s.end - s.start); } });
      tocaveis.sort((a, b) => a.sec.offsetTop - b.sec.offsetTop);
      ult = '';
    }).catch(() => {
      // sem o desenho, fica o código
      el.classList.add('sem-desenho');
      if (!codigoEl) canvas.insertAdjacentHTML('afterend', `<pre class="assiste-codigo">${emLinhas(EXEMPLO[nome].codigo)}</pre>`);
    });
  }
  function pintar() {
    const p = Math.min(1, Math.max(0, quando())), k = Math.max(0, fins.findIndex((f) => p <= f)), antes = k ? fins[k - 1] : 0, x = (p - antes) / (fins[k] - antes || 1);
    const i = de + k, ev = cena.acontecimentos[i], u = calmo ? 1 : Math.min(1, x / 0.86), olhar = [rato.x * 0.5, rato.y * 0.5];
    const chave = `${i} ${u.toFixed(4)} ${olhar.map((v) => v.toFixed(3))}`;
    if (chave === ult) return;
    ult = chave;
    ponto = cena.mostrar(i, u, olhar);
    if (falada !== i) {
      falada = i;
      const [a, b] = ev.trecho, t = ev.codigo.trimEnd();
      // no celular, só o pedaço da linha que está rodando
      if (linhaEl) linhaEl.innerHTML = estreita() ? `<b>${esc(t.slice(a, b).trim() || t.trim())}</b>` : `${esc(t.slice(0, a))}<b>${esc(t.slice(a, b))}</b>${esc(t.slice(b))}`.trim();
      fraseEl.innerHTML = `${esc(ev.frase[0])}<span>${esc(ev.frase[1])}</span>`;
      titulo.classList.toggle('calada', i < hora[0] || i > hora[1]);
      if (codigoEl) for (const l of codigoEl.children) l.classList.toggle('viva', +l.dataset.n === ev.linha);
    }
    fraseEl.lastElementChild.style.opacity = suave(ev.resposta, ev.resposta + 0.1, u);
  }
  sec.pontoDaCena = () => { if (!cena || !visivel() || !ponto) return null; const r = canvas.getBoundingClientRect(); return { x: r.left + ponto.x, y: r.top + ponto.y, d: ponto.r * 2 }; };
  ScrollTrigger.addEventListener('refresh', () => { cena?.medir(); ult = ''; });
  cenasDoMotor.push(() => {
    if (!pedida) { if (scrollY > innerHeight * 0.4 && (visivel() || sec.getBoundingClientRect().top < innerHeight * 2.2) && sec.getBoundingClientRect().bottom > 0) preparar(); return; }
    if (cena && !sec.quadra.classList.contains('longe') && visivel()) pintar();
  });
}
gsap.ticker.add(() => { for (const f of cenasDoMotor) f(); });

/* ================================================================ a tomada */
{
  const sec = $('#tomada'), quadra = $('.quadra', sec);
  const filmada = $('.cena-filmada'), penumbra = $('.penumbra'), tela = $('.tela'), nitida = $('.nitida'), sobra = $('.sobra'), carrega = $('.carrega'), apaga = $('.apaga');
  // a cena filmada, 1920 por 1080: os cantos da tela do monitor, o meio dela e a largura
  const CENA = { w: 1920, h: 1080, cantos: [[36.5, 18.2], [1014.7, 178.6], [1027.2, 733.4], [21.1, 804.5]], cx: 525, cy: 434, larga: 985 };
  // a pilha de livros cobre esta ponta da tela (nas medidas da captura do editor)
  const LIVROS = [[190, 1080], [88, 1065], [0, 1051]];
  // a tela do monitor tem 1920 por 1080, e o editor capturado, 1200 por 675: nele, onde fica a matriz e o tamanho dela
  const EDITOR = { w: 1920, h: 1080, k: 1.6, x: 691.5, y: 277, lw: 242, lh: 212 };
  const REPOUSO = 0.46; // até onde a câmera recua quando a matriz sai da tela
  const est = { cam: 0, sobe: 0 };
  let m = {}, hora = () => 0;

  function medir() {
    const vw = innerWidth, vh = quadra.clientHeight, em = estreita();
    // deitada, a cena cobre a janela, com uma sobra para a câmera balançar; em pé, cabem a ponta do monitor, a bandeira, a caneca, a mão e o perfil inteiro dele
    const e = em ? Math.max(vw / 1560, (0.37 * vh) / CENA.h) : 1.04 * Math.max(vw / CENA.w, vh / CENA.h);
    const x = em ? vw - 1890 * e : -17, y = em ? vh * 0.28 : (vh - CENA.h * e) / 2;
    m = { vw, vh, e1: e, x1: x + CENA.cx * e, y1: y + CENA.cy * e };
    // a parte vazia da tela do monitor, embaixo do código, onde ficam os textos do quarto
    const lado = parseFloat(getComputedStyle($('.topo')).paddingLeft), mx = Math.max(lado, x + 60 * e), my = y + 344 * e;
    for (const [k, v] of Object.entries({ mx, my, mw: Math.min(x + 960 * e, vw - lado) - mx, mh: y + 782 * e - my })) quadra.style.setProperty(`--${k}`, `${v.toFixed(1)}px`);
    // o editor inteiro na janela
    m.s0 = Math.min(vw / EDITOR.w, vh / EDITOR.h);
    m.x0 = (vw - EDITOR.w * m.s0) / 2;
    m.y0 = (vh - EDITOR.h * m.s0) * (em ? 0.36 : 0.5);
    m.inteiro = { s0: m.s0, x0: m.x0, y0: m.y0 };
    // em pé, o editor inteiro ficaria pequeno demais: a câmera chega na aba Memória
    if (em) { m.s0 = vw / (512 * EDITOR.k); m.x0 = -677 * EDITOR.k * m.s0; m.y0 = Math.min(0, (vh - EDITOR.h * m.s0) * 0.42); }
    // a matriz fora da tela: o tamanho de cada unidade do desenho e o centro dela na janela
    m.u = em ? Math.min((vw - 2 * lado - 6) / EDITOR.lw, (0.385 * vh) / EDITOR.lh) : Math.min((0.51 * vh) / EDITOR.lh, (0.37 * vw) / EDITOR.lw);
    m.mx = em ? vw / 2 - 12 * m.u : vw * 0.735;
    m.my = em ? vh * (vh < 700 ? 0.478 : 0.5) : vh * 0.43;
    quadra.style.setProperty('--u', `${m.u.toFixed(3)}px`);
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
  let casa = null, cantos = null; // casa: a volta para o quarto, no fim da página; cantos: onde estão os da tela do editor, na janela
  function camera() {
    const cam = casa ? casa.u : est.cam, u = calmo ? (cam < 0.4 ? 0 : 1) : cam;
    const { s0, x0, y0 } = casa ? m.inteiro : m;
    // a câmera chega perto e dá a volta até ficar de frente para o monitor; a cena toda gira junto com a tela
    const e = m.e1 * ((EDITOR.w * s0) / CENA.larga / m.e1) ** u, f = suave(0, 1, u), reto = suave(0.12, 1, u);
    const agora = performance.now() / 1000, solta = calmo ? 0 : (1 - f) * (estreita() ? 0.4 : 1);
    const x = entre(m.x1, x0 + (EDITOR.w * s0) / 2, f) - (rato.x * 11 + Math.sin(agora * 0.5) * 3) * solta, y = entre(m.y1, y0 + (EDITOR.h * s0) / 2, f) - (rato.y * 7 + Math.sin(agora * 0.37 + 1) * 3) * solta;
    const a = x0, b = y0, c = x0 + EDITOR.w * s0, d = y0 + EDITOR.h * s0, fim = [[a, b], [c, b], [c, d], [a, d]];
    cantos = CENA.cantos.map(([cx, cy], i) => [entre(x + (cx - CENA.cx) * e, fim[i][0], reto), entre(y + (cy - CENA.cy) * e, fim[i][1], reto)]);
    const daTela = plano(EDITOR.w, EDITOR.h, cantos), some = suave(0.55, 0.85, u);
    filmada.style.transform = css3d(vezes(daTela, DA_CENA));
    tela.style.transform = u < 1 ? css3d(daTela) : `translate(${x0}px,${y0}px) scale(${s0})`;
    tela.style.clipPath = some < 1 ? `polygon(0 0,100% 0,100% 100%,${LIVROS.map(([lx, ly]) => `${entre(lx, 0, some)}px ${entre(ly, EDITOR.h, some)}px`).join(',')})` : '';
    penumbra.style.opacity = (casa ? 1 : suave(0.05, 0.4, hora())) * (1 - suave(0.1, 0.45, u)); // só atrás do topo da página, quando a logo aparece lá
    sobra.style.opacity = u < 0.4 ? 1 - suave(0.05, 0.36, u) : 0;
    // a tela do monitor escurece na aproximação, e acende com o mesmo programa no passo a passo
    carrega.style.opacity = casa ? 0 : suave(0.1, 0.27, u);
    nitida.style.opacity = casa ? suave(0.42, 0.72, u) : suave(0.23, 0.44, u);
    apaga.style.opacity = casa ? 0 : est.sobe;
    placaNoLugar();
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
        const passar = !document.hidden && !quadra.classList.contains('longe') && (casa ? casa.u < 0.8 : est.cam < 0.8 && est.sobe < 0.9);
        if (passar && video.paused) video.play().catch(() => {}); else if (!passar && !video.paused) video.pause();
      });
    };
    if (document.readyState === 'complete') comecar(); else addEventListener('load', comecar);
  }

  /* ---- a matriz: tudo o que ela mostra é um passo do gandr rastrear (veja gerar-dados.mjs) */
  const { codigo, m: valores, casos } = DADOS.diagonal, N = valores.length;
  const NO_EDITOR = /("[^"]*")|\b(var|para|de|ate|se)\b|\b(\d+)\b|\b(escreva)\b|(#nivel)|([[\](){}=<>+;,]+)/g;
  const pintar = (t) => {
    let r = '', i = 0;
    for (const p of t.matchAll(NO_EDITOR)) { r += esc(t.slice(i, p.index)); r += `<i class="e-${['s', 'k', 'n', 'f', 'c', 'p'][p.slice(1).findIndex(Boolean)]}">${esc(p[0])}</i>`; i = p.index + p[0].length; }
    return r + esc(t.slice(i));
  };
  const COND = casos[0].cond, linhaHtml = (t) => t.includes(`se ${COND} `) ? t.split(COND).map(pintar).join(`<span class="cond">${pintar(COND)}</span>`) : pintar(t);
  $('.ed-codigo').innerHTML = codigo.map((t, n) => `<div class="ed-linha" data-n="${n + 1}"><b>${n + 1}</b>${linhaHtml(t)}</div>`).join('');
  // no celular, só os dois laços, com a letra grande
  $('.trecho').innerHTML = codigo.map((t, n) => [t, n + 1]).slice(10, 15).map(([t, n]) => `<div class="ed-linha" data-n="${n}">${linhaHtml(t.replace(/^ +/, (r) => ' '.repeat(r.length / 2)))}</div>`).join('');
  const montar = (el) => {
    el.innerHTML = valores.map((_, i) => `<span class="g-indice" data-c="${i}" style="--i:${i}">${i}</span><span class="g-indice da-linha" data-l="${i}" style="--i:${i}">${i}</span>`).join('')
      + '<span class="g-nome g-j">j</span><span class="g-nome g-i">i</span>'
      + valores.map((l, i) => l.map((v, j) => `<span class="casa" style="--l:${i};--c:${j}">${v}</span>`).join('')).join('');
  };
  const grade = $('.placa .grade'), noPainel = $('.ed-grade'), vazio = $('.ed-vazio');
  montar(grade); montar(noPainel);
  const casas = $$('.casa', grade), nomeI = $('.g-i', grade), nomeJ = $('.g-j', grade), indices = $$('.g-indice', grade);
  const lugar = $('.lugar'), placa = $('.placa'), somaEl = $('.soma-valor'), parcelas = $('.parcelas'), passoEl = $('.ed-passo'), fraseEl = $('.ed-frase'), trilha = $('.ed-trilha'), faixa = $('.ed-faixa');
  const porLinha = {};
  for (const l of $$('.ed-linha', sec)) (porLinha[l.dataset.n] ??= []).push(l);
  let mostrado = '', linhaViva = null;
  // caso: qual das condições; k: até que passo o programa já andou
  function mostrar(caso, k) {
    const c = casos[caso], p = c.passos[Math.max(0, Math.min(c.passos.length - 1, k))], chave = `${caso}:${p[5]}`;
    if (chave === mostrado) return;
    mostrado = chave;
    const [linha, i, j, soma, leu, n] = p, lidas = c.lidas.filter((x) => x[2] <= n);
    casas.forEach((e, q) => {
      const l = Math.floor(q / N), o = q % N, foi = lidas.some((x) => x[0] === l && x[1] === o), agora = leu && l === i && o === j;
      e.className = `casa${agora ? ' lida' : foi ? ' passada' : ''}${!agora && l === i && o === j ? ' aqui' : ''}`;
    });
    nomeI.style.opacity = i === null ? 0 : 1; nomeJ.style.opacity = j === null ? 0 : 1;
    if (i !== null) nomeI.style.setProperty('--i', i);
    if (j !== null) nomeJ.style.setProperty('--i', j);
    for (const e of indices) e.classList.toggle('apontado', e.dataset.c === String(j) || e.dataset.l === String(i));
    somaEl.textContent = soma;
    parcelas.textContent = lidas.map((x) => valores[x[0]][x[1]]).join(' + ');
    parcelas.classList.toggle('longa', lidas.length > 5);
    linhaViva = linha;
    for (const n2 in porLinha) for (const l of porLinha[n2]) l.classList.toggle('viva', +n2 === linha);
    faixa.style.transform = `translateY(${(linha - 1) * 21}px)`;
    passoEl.textContent = `Passo ${n} de ${c.passos.length + 1}`;
    fraseEl.innerHTML = c.frase(p, c.passos);
    trilha.style.setProperty('--p', (n - 1) / c.passos.length);
  }
  // o gerar-dados grava cada passo como [linha, i, j, soma, leu]; a frase é a mesma do gandr rastrear
  for (const c of casos) {
    c.passos.forEach((p, n) => p.push(n + 2)); // o passo 1 é o começo do programa
    c.lidas = c.passos.filter((p) => p[4]).map((p) => [p[1], p[2], p[5]]);
    c.frase = (p, ps) => {
      const a = ps[p[5] - 3], de = `linha ${p[0]}: `;
      if (p[5] > ps.length) return 'o programa terminou';
      if (p[4] && a[3] !== p[3]) return `${de}a variável <b>soma</b> passou de ${a[3]} para ${p[3]}`;
      if (p[0] === 9) return `${de}criou a variável <b>soma</b> com 0`;
      if (p[0] === 11 && p[1] !== null) return `${de}criou a variável <b>i</b> com ${p[1]}`;
      if (p[0] === 12 && p[2] !== null) return `${de}criou a variável <b>j</b> com ${p[2]}`;
      return `${de}executada sem mudar a memória`;
    };
  }

  // a matriz na aba Memória e, fora da tela, de pé no quarto
  let subida = null;
  function placaNoLugar() {
    const l = casa ? 0 : calmo ? +(est.sobe > 0.5) : est.sobe;
    if ((l > 0) !== subida) { subida = l > 0; lugar.style.display = subida ? 'block' : 'none'; }
    // a que ficou some no instante em que a outra sai, senão as duas aparecem deslocadas
    noPainel.style.visibility = subida ? 'hidden' : '';
    vazio.style.opacity = suave(0, 0.25, l);
    if (!subida) return;
    const no = EDITOR.k * m.s0, agora = performance.now() / 1000, vivo = calmo ? 0 : suave(0.4, 1, l), em = estreita();
    const x = entre(m.x0 + (EDITOR.x + EDITOR.lw / 2) * no, m.mx, l), y = entre(m.y0 + (EDITOR.y + EDITOR.lh / 2) * no, m.my, l) - Math.sin(l * Math.PI) * m.vh * 0.03;
    const s = (no / m.u) ** (1 - l), gy = calmo ? 0 : (em ? -7 : -17) * l + (rato.x * 4 + Math.sin(agora * 0.45) * 1.1) * vivo, gx = calmo ? 0 : (em ? 9 : 7) * l + Math.sin(l * Math.PI) * 9 - (rato.y * 3 + Math.sin(agora * 0.33 + 2) * 0.8) * vivo;
    placa.style.transform = `translate(${x.toFixed(2)}px,${y.toFixed(2)}px) translate(-50%,-50%) rotateX(${gx.toFixed(3)}deg) rotateY(${gy.toFixed(3)}deg) scale(${s.toFixed(4)})`;
    placa.style.setProperty('--fora', l.toFixed(3));
  }

  /* o tempo da cena: a câmera entra no monitor, a matriz sai dele, i e j andam casa por casa e, no fim, ela dá lugar à ordenação, no mesmo quarto */
  const ANDA = 4.2, FIM = 7.4, CHAMA = 8.5, DENTRO = 10.35, CLIQUE = 12.4, ORDENA = 12.6, ORDENOU = 16.5;
  // cada passo ocupa um pedaço da rolagem: mais longo quando uma casa entra na soma e mais curto nas últimas linhas
  const pesos = casos[0].passos.map((p, n) => (n < 3 ? 0 : (p[4] ? 3.4 : p[0] === 12 && p[2] !== null ? 1 : p[0] === 13 ? 0.8 : 0.4) * [1.7, 1.25, 1, 0.85, 0.85][p[1] ?? 4]));
  const total = pesos.reduce((a, b) => a + b, 0), ate = [];
  pesos.reduce((a, b, n) => (ate[n] = a + b / total), 0);
  const passoEm = (t) => (t < ANDA ? 2 : Math.max(2, ate.findIndex((a) => (t - ANDA) / (FIM - ANDA) < a)) || 2);
  const agora = () => mostrar(0, tl.time() < FIM ? passoEm(tl.time()) : casos[0].passos.length - 1);

  const tl = linhaDoTempo(sec, () => {
    const t = tl.time();
    sec.classList.toggle('rodando', t > ANDA - 0.05);
    agora(); camera(); clicar(t);
  });
  hora = () => tl.time();
  // o clique no Assistir: a cena abre de dentro do botão, com os números saindo do código
  const abre = $('.abre', sec), palco = $('.assiste', sec), clique = $('.ed-clique', sec), seta = $('.ed-seta', sec);
  let saida = null;
  const meio = (e) => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; };
  function clicar(t) {
    const lugar = $(estreita() ? '.ed-celular' : '.ed-clique', sec), v = est.vai ?? 0;
    clique.style.opacity = suave(CLIQUE - 1.75, CLIQUE - 1.5, t);
    seta.style.transform = `translate(${entre(430, 512, v)}px,${entre(390, 27, v)}px) scale(${1 - 0.14 * suave(CLIQUE - 0.18, CLIQUE - 0.06, t)})`;
    sec.classList.toggle('no-botao', v > 0.96 && t < CLIQUE + 0.6);
    if (t > CLIQUE - 1 && t < CLIQUE + 0.44) saida = { de: meio($('.ed-alvo', lugar)), nums: $$('.ed-num', lugar).map(meio) };
    const p = suave(CLIQUE, CLIQUE + 0.42, t);
    abre.style.visibility = p > 0 && t < CLIQUE + 1.7 ? 'visible' : 'hidden';
    if (p > 0 && t < CLIQUE + 1.7) {
      const [x, y] = saida?.de ?? [innerWidth / 2, innerHeight / 2];
      abre.style.clipPath = palco.style.clipPath = `circle(${(p ** 1.8 * (Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y)) + 8)).toFixed(1)}px at ${x.toFixed(1)}px ${y.toFixed(1)}px)`;
      abre.style.opacity = 1 - suave(CLIQUE + 0.9, CLIQUE + 1.7, t);
    }
    if (p <= 0) palco.style.clipPath = 'circle(0)'; else if (p >= 1) palco.style.clipPath = '';
  }
  const doCodigo = () => saida?.nums ?? [];
  const leg = (n) => $(`[data-legenda="${n}"]`);
  const bola = $('.bola', heroi);
  bola.ini = { o: 1 };
  mover(tl, bola, 0.05, 0, { o: 0 });
  Object.assign($('.heroi'), { ini: { o: 1, y: 0 }, unidade: 'px', some: true });
  mover(tl, $('.heroi'), 0.1, 0.3, { o: 0, y: calmo ? 0 : -30 }, null, 'entra');
  falar(tl, leg('prova'), 0.4, 1.45);
  falar(tl, leg('depois'), 1.4, 2.4);
  tl.to(est, { cam: 1, duration: 1.1, ease: 'sine.inOut' }, 2.1);
  tl.to(est, { sobe: 1, duration: 0.85, ease: 'sine.inOut' }, 3.45);
  tl.to(est, { cam: REPOUSO, duration: 0.95, ease: 'sine.inOut' }, 3.5);
  for (const [el, de] of [[$('.trecho'), 3.8], [$('.conta'), 4.0]]) { el.some = true; falar(tl, el, de, el.matches('.trecho') ? FIM + 0.5 : 0); }
  // a matriz sai, o quarto escurece e as colunas da ordenação sobem no lugar dela
  Object.assign(lugar, { ini: { o: 1, y: 0 }, unidade: 'px' });
  mover(tl, lugar, FIM + 0.4, 0.45, { o: 0, y: calmo ? 0 : -70 }, null, 'entra');
  // a câmera recua, o editor se apaga e o quarto fica no escuro atrás das colunas
  const editor = $('.ed', sec);
  editor.ini = { o: 1 };
  mover(tl, editor, estreita() ? FIM + 0.35 : CLIQUE + 0.42, 0.1, { o: 0 }, null, 'meio');
  if (!estreita()) tl.to(est, { cam: 0, duration: 1.1, ease: 'sine.inOut' }, CLIQUE + 0.45);
  // o monitor passa a mostrar o programa da ordenação, e o ponteiro vai até o Assistir
  $('.ed-ordena').ini = { o: 0 };
  mover(tl, $('.ed-ordena'), FIM + 0.5, 0.35, { o: 1 }, null, 'meio');
  const folhaEd = $('.ed-celular');
  folhaEd.some = true;
  falar(tl, folhaEd, CHAMA, CLIQUE + 0.6);
  tl.to(est, { vai: 1, duration: 1.3, ease: 'power2.inOut' }, CLIQUE - 1.55);
  Object.assign($('.noitinha'), { ini: { o: 0 } });
  mover(tl, $('.noitinha'), estreita() ? FIM + 0.45 : CLIQUE + 0.4, estreita() ? 0.9 : 0.1, { o: 1 }, null, 'meio');
  falar(tl, leg('assistir'), CHAMA, DENTRO);
  falar(tl, leg('dentro'), DENTRO, estreita() ? CLIQUE + 0.1 : CLIQUE + 0.2);
  const ordena = $('.no-quarto', sec);
  ordena.some = true;
  falar(tl, ordena, ORDENA - 0.25);
  assistir(sec, ordena, 'ordenacao', { tl, de: () => ORDENA, ate: () => ORDENOU, origens: doCodigo, visivel: () => tl.time() > CLIQUE, margens: (w, h) => (estreita() ? entreOsTextos(ordena) : { topo: h * 0.12, base: h * 0.2 + 44 }), fala: (evs) => { const n = evs.findIndex((e) => e.tipo === 'compara'); return [n, evs.findIndex((e, i) => i > n && e.tipo === 'compara') - 2]; } });

  // o ponto sai da logo, pula para o cursor na tela do rapaz e depois acompanha a linha do programa que está rodando
  alvos.tomada = () => {
    const t = tl.time(), d = estreita() ? 9 : 13;
    if (t <= 0.05 || t > FIM + 0.6) return null;
    if (t < 3) { const r = $('.cursor', tela).getBoundingClientRect(); return { x: r.left + r.height * 0.5, y: r.top + r.height / 2, d: Math.max(5, Math.min(15, r.height * 0.6)), cor: VERDE }; }
    const l = porLinha[linhaViva].at(estreita() && t > 3.8 && porLinha[linhaViva][1] ? 1 : 0), r = l.getBoundingClientRect();
    if (estreita() && !porLinha[linhaViva][1]) return { x: 11, y: $('.trecho').getBoundingClientRect().top + 10, d: t > 3.8 ? d : 0, cor: VERDE };
    return { x: r.left - (estreita() ? 11 : r.height * 0.75), y: r.top + r.height / 2, d: Math.min(d, r.height * 0.55), cor: VERDE };
  };
  alvos.tomada.origem = () => { const r = $('circle', bola).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, d: r.width }; };
  // no quarto a imagem balança um pouco e acompanha o rato, então é pintada a cada quadro
  gsap.ticker.add(() => { if (((casa ? casa.u : est.cam) < 1 || est.sobe > 0) && !quadra.classList.contains('longe')) camera(); });
  sec.emCasa = (u, p, pagina) => {
    casa = u === null ? null : { u };
    quadra.classList.toggle('em-casa', !!casa);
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
  sec.monitorNoTopo = () => !!casa && casa.u > 0.15;
  sec.semTopo = () => est.cam > 0.2 && !(estreita() && est.sobe > 0.9) && tl.time() < ORDENA; // com o monitor na tela, o topo da página sai da frente
  medir(); agora(); camera();
  ScrollTrigger.addEventListener('refresh', () => { medir(); camera(); });
}

/* ============================================== algoritmos com a rolagem */
{
  const pegar = (id) => { const sec = $(id), tl = linhaDoTempo(sec); return { sec, el: $('.assiste', sec), faixa: (de, ate) => ({ tl, de: () => de, ate: () => tl.duration() - ate }) }; };
  const r = pegar('#recursao');
  assistir(r.sec, r.el, 'fatorial', { ...r.faixa(0.1, 0.15), margens: (w, h) => (estreita() ? { topo: 10, base: 6 } : { topo: h * 0.11, base: h * 0.06 + 60 }), fala: (evs) => { const n = evs.findIndex((e) => /fatorial\(4\) chama fatorial\(3\)/.test(e.frase[0])); return [n, evs.findIndex((e) => /sobe para fatorial\(4\)/.test(e.frase[0])) - 1]; } });
  const a = pegar('#arvore');
  assistir(a.sec, a.el, 'arvore', { ...a.faixa(0.1, 0.15), comeca: (e) => e.tipo !== 'nasce', margens: (w, h) => (estreita() ? entreOsTextos(a.el) : { topo: h * 0.08, base: h * 0.3 + 40 }), fala: (evs) => [evs.findIndex((e) => /^60 é menor que 50/.test(e.frase[0])), Infinity] });
  const g = pegar('#grafo');
  assistir(g.sec, g.el, 'grafo', { ...g.faixa(0.1, 0.15), comeca: (e) => e.linha >= 12, esconder: ['visitados', 'lugar', 'vizinho'], emPe: true, margens: () => (estreita() ? { topo: 6, base: 22 } : { topo: 6, base: 6 }) });
}

/* ==================================================== a barra do Assistir */
{
  const barra = $('.barra'), linha = $('input', barra), frase = $('.barra-frase a', barra), tocar = $('[data-barra="tocar"]', barra), TOCAR = $('path', tocar).getAttribute('d');
  let tocando = false, vel = 1, atual = null, x = 0, indo = null, antes = 0;
  const parar = () => { tocando = false; indo = null; };
  const daPagina = (c) => { const a = c.rolagem(0), b = c.rolagem(1); return (scrollY - a) / (b - a); };
  const ir = (n) => scrollTo(0, atual.rolagem(n));
  // em cada acontecimento a rolagem anda no ritmo em que o editor toca a cena
  function andar(ms) {
    let i = Math.max(0, atual.fins.findIndex((f) => x < f - 1e-6)), resta = ms * vel;
    while (resta > 0 && i < atual.fins.length) {
      const de = i ? atual.fins[i - 1] : 0, falta = ((atual.fins[i] - x) / (atual.fins[i] - de)) * atual.duras[i];
      if (resta < falta) { x += (resta / atual.duras[i]) * (atual.fins[i] - de); return; }
      resta -= falta; x = atual.fins[i++];
    }
    if (i >= atual.fins.length) parar();
  }
  tocar.addEventListener('click', () => { if (tocando) { parar(); return; } indo = null; tocando = true; x = daPagina(atual); if (x > 0.995) x = 0; if (x < 0) x = 0; });
  const passo = (sentido) => { parar(); x = daPagina(atual); const f = [0, ...atual.fins]; indo = sentido > 0 ? f.find((v) => v > x + 0.004) ?? 1 : f.findLast((v) => v < x - 0.004) ?? 0; };
  $('[data-barra="voltar"]', barra).addEventListener('click', () => passo(-1));
  $('[data-barra="avancar"]', barra).addEventListener('click', () => passo(1));
  linha.addEventListener('input', () => { parar(); ir(linha.value / 1000); });
  const vels = $$('[data-vel]', barra);
  const mudar = (v) => { vel = v; for (const o of vels) o.setAttribute('aria-pressed', +o.dataset.vel === v); };
  // no celular aparece só a velocidade de agora, e o toque passa para a próxima
  vels.forEach((b, i) => b.addEventListener('click', () => mudar(+(estreita() ? vels[(i + 1) % vels.length] : b).dataset.vel)));
  for (const e of ['wheel', 'touchmove']) addEventListener(e, parar, { passive: true });
  addEventListener('keydown', (e) => { if (!barra.contains(e.target)) parar(); });
  cenasDoMotor.push(() => {
    const agora = performance.now(), dt = Math.min(250, agora - antes);
    antes = agora;
    const c = tocaveis.findLast((o) => scrollY >= o.rolagem(0) - 2 && o.em() >= (o.sec.id === 'tomada' ? 0.06 : -1)) ?? null; // na ordenação, só depois que a cena cobriu o editor
    if (c !== atual) { parar(); atual = c; if (c) frase.href = EDITOR_WEB + EXEMPLO[c.nome].link; }
    const p = c ? daPagina(c) : 2, visivel = p < 1.06 || (c && c !== tocaveis.at(-1));
    if (barra.hidden === visivel) barra.hidden = !visivel;
    if (!visivel) { parar(); return; }
    const tom = $('.topo').dataset.tom;
    if (barra.dataset.tom !== tom) barra.dataset.tom = tom;
    if (tocando) { andar(dt); ir(x); }
    else if (indo !== null) { const d = indo - daPagina(c); if (calmo || Math.abs(d) < 0.0006) { ir(indo); indo = null; } else { x = daPagina(c) + d * (1 - Math.exp(-dt / 110)); scrollTo(0, d > 0 ? Math.ceil(c.rolagem(x)) : Math.floor(c.rolagem(x))); } }
    const n = Math.round(Math.min(1, Math.max(0, p)) * 1000);
    if (+linha.value !== n) linha.value = n;
    linha.style.setProperty('--foi', `${n / 10}%`);
    if (tocar.tocando !== tocando) { tocar.tocando = tocando; $('path', tocar).setAttribute('d', tocando ? 'M6 4.5h4.2v15H6zM13.8 4.5H18v15h-4.2z' : TOCAR); tocar.setAttribute('aria-label', tocando ? 'Pausar' : 'Tocar'); }
  });
}

/* ================================================================ sua vez */
{
  const { EXEMPLOS } = window;
  const sec = $('#sua'), nomes = $('.sua-nomes', sec), area = $('textarea', sec), folha = $('.sua-codigo pre', sec), botao = $('.sua-rodar', sec), aviso = $('.sua-aviso', sec), abrir = $('.sua-abrir', sec), frase = $('.sua-frase a', sec), canvas = $('.sua-cena', sec);
  linhaDoTempo(sec);
  let atual = 1, cena = null, vez = 0, t = 0, total = 0, inicios = [], anterior = 0, ult = '', rodando = false, baixou = false, andando = true, vel = 1;
  nomes.innerHTML = EXEMPLOS.map((e, i) => `<label><input type="radio" name="exemplo" value="${i}"${i === atual ? ' checked' : ''} /><span>${e.nome}</span></label>`).join('');
  const original = () => area.value.trimEnd() === EXEMPLOS[atual].codigo;
  function pintarCodigo() {
    folha.innerHTML = emLinhas(area.value);
    // um cursor piscando no primeiro número mostra que dá para mexer
    if (original()) $$('.l', folha).find((l) => /^var /.test(l.textContent) && $('.n', l))?.querySelector('.n').classList.add('mexa');
    ligar(); beiras();
    sec.classList.toggle('outro-codigo', !original());
  }
  // o link leva para o editor o que estiver escrito aqui
  let pedido = 0, compartilhar = null;
  async function ligar() {
    const eu = ++pedido, e = EXEMPLOS[atual];
    if (original()) { abrir.href = frase.href = EDITOR_WEB + e.link; return; }
    try {
      await (compartilhar ??= new Promise((ok, erro) => document.head.append(Object.assign(document.createElement('script'), { src: 'editor/compartilhar.js', onload: ok, onerror: erro }))));
      const f = await window.GandrCompartilhar.fragmentoDoProjeto({ nome: 'Meu programa', principal: 'programa.gandr', arquivos: [{ nome: 'programa.gandr', texto: area.value }] });
      if (eu === pedido) abrir.href = frase.href = `${EDITOR_WEB}#${f}`;
    } catch { compartilhar = null; }
  }
  // o código que não cabe esmaece no lado para onde ainda dá para rolar
  function beiras() {
    area.parentNode.classList.toggle('mais-lado', area.scrollLeft + area.clientWidth < area.scrollWidth - 4);
    area.parentNode.classList.toggle('mais-baixo', area.scrollTop + area.clientHeight < area.scrollHeight - 4);
  }
  function errar(texto) {
    aviso.textContent = texto;
    aviso.classList.toggle('erro', !!texto);
    const n = /^Linha (\d+)/.exec(texto)?.[1];
    for (const l of folha.children) l.classList.toggle('errada', l.dataset.n === n);
  }
  function mostrar() {
    const eu = ++vez, e = EXEMPLOS[atual];
    Promise.all([pegarMotor(), pegarGravacao(e.arq)]).then(([m, g]) => m.cenaDaGravacao(canvas, g, { tema: 'escuro', cores: { fundo: '#161614' }, parado: calmo, margens: (w, h) => (estreita() ? { topo: h * -0.13, base: h * -0.04 } : { topo: h * 0.06, base: h * 0.06 }) })).then((c) => {
      if (eu !== vez) return;
      const evs = c.acontecimentos;
      total = 0; inicios = evs.map((x) => { const i = total; total += x.dura; return i; });
      // a volta começa com a cena já montada
      const de = Math.max(0, e.arq === 'grafo' ? evs.findIndex((x) => x.linha >= 11) : e.arq === 'pilha' ? evs.findIndex((x) => x.linha >= 8) : evs.findIndex((x) => !['cria', 'nasce'].includes(x.tipo)));
      cena = c; cena.de = inicios[de]; t = calmo ? total * 0.55 : cena.de; ult = '';
    }).catch(() => { cena = null; });
  }
  function escolher(i) {
    if (area.value) EXEMPLOS[atual].meu = area.value;
    atual = i;
    area.value = EXEMPLOS[i].meu ?? EXEMPLOS[i].codigo;
    area.scrollTop = area.scrollLeft = folha.scrollTop = 0;
    errar(''); pintarCodigo();
    if (cena || vez) mostrar();
  }
  nomes.addEventListener('change', (e) => {
    escolher(+e.target.value);
    const r = e.target.parentNode;
    nomes.scrollTo({ left: r.offsetLeft - (nomes.clientWidth - r.offsetWidth) / 2, behavior: calmo ? 'auto' : 'smooth' });
  });
  area.addEventListener('scroll', () => { folha.scrollTop = area.scrollTop; folha.scrollLeft = area.scrollLeft; beiras(); });
  area.addEventListener('input', () => {
    errar(''); pintarCodigo();
    // quem mexe no código vai precisar do Gandr inteiro: ele já começa a baixar
    if (!baixou && !navigator.connection?.saveData) { baixou = true; fetch('editor/gandr.wasm').catch(() => {}); }
  });
  area.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); rodar(); return; }
    if (e.key !== 'Enter' || e.isComposing) return;
    // a linha nova começa embaixo da anterior, com mais um recuo depois de {
    const antes = area.value.slice(0, area.selectionStart).split('\n').at(-1), recuo = /^ */.exec(antes)[0] + (/\{\s*$/.test(antes) ? '    ' : '');
    if (!recuo) return;
    e.preventDefault();
    area.setRangeText(`\n${recuo}`, area.selectionStart, area.selectionEnd, 'end');
    area.dispatchEvent(new Event('input'));
  });
  // no celular, tocar num número ou num sinal já deixa ele selecionado, pronto para trocar
  area.addEventListener('click', () => {
    if (!matchMedia('(pointer: coarse)').matches || area.selectionStart !== area.selectionEnd) return;
    const p = area.selectionStart, m = [...area.value.matchAll(/\d+|[<>!=]=?/g)].find((x) => x.index <= p && p <= x.index + x[0].length);
    if (m) area.setSelectionRange(m.index, m.index + m[0].length);
  });

  async function rodar() {
    if (rodando) return;
    if (/\bleia\w*\s*\(/.test(area.value.replace(/\/\/.*/g, ''))) { errar('O leia() espera alguém digitar, e aqui não tem onde. Abra no editor para rodar este programa.'); return; }
    rodando = true; errar('');
    const nome = original() ? EXEMPLOS[atual].nome : 'Seu programa';
    const r = $('i', botao).getBoundingClientRect(), raiz = document.documentElement;
    raiz.style.setProperty('--px', `${r.left + r.width / 2}px`); raiz.style.setProperty('--py', `${r.top + r.height / 2}px`);
    const opcoes = { telaCheia: true, nome, tema: 'escuro', base: 'editor/', limite: 20000, aoSair: () => { raiz.classList.remove('assistindo'); botao.focus({ preventScroll: true }); } };
    const demora = setTimeout(() => { aviso.textContent = original() ? 'Abrindo...' : 'Baixando o Gandr, uns 2 MB. É só na primeira vez.'; }, 350);
    try {
      if (!$('#folha-do-motor')) await new Promise((ok, erro) => document.head.append(Object.assign(document.createElement('link'), { id: 'folha-do-motor', rel: 'stylesheet', href: 'editor/imersivo.css', onload: ok, onerror: () => { $('#folha-do-motor').remove(); erro(new Error('A cena não carregou. Confira a internet e tente de novo.')); } })));
      const m = await pegarMotor();
      if (original()) m.assistirGravacao(document.body, await pegarGravacao(EXEMPLOS[atual].arq), opcoes);
      else await m.assistir(document.body, area.value, opcoes);
      raiz.classList.add('assistindo');
      clearTimeout(demora); errar('');
    } catch (e) {
      clearTimeout(demora);
      errar(/^(Linha|O programa|A cena)/.test(e.message) ? e.message : 'A cena não carregou. Confira a internet e tente de novo.');
    }
    rodando = false;
  }
  botao.addEventListener('click', rodar);

  cenasDoMotor.push(() => {
    if (!vez) { if (scrollY > innerHeight && sec.getBoundingClientRect().top < innerHeight * 2.2) mostrar(); return; }
    const agora = performance.now(), dt = Math.min(64, agora - anterior);
    anterior = agora;
    if (!cena || sec.quadra.classList.contains('longe') || document.hidden || document.documentElement.classList.contains('assistindo') || !canvas.clientWidth) return;
    if (andando && original()) t += dt * vel;
    if (t > total + 1400) t = cena.de;
    const x = Math.min(t, total - 1), i = Math.max(0, inicios.findLastIndex((v) => v <= x)), u = Math.min(1, (x - inicios[i]) / cena.acontecimentos[i].dura), chave = `${i} ${u.toFixed(4)} ${rato.x.toFixed(3)} ${rato.y.toFixed(3)}`;
    if (chave !== ult) { ult = chave; cena.mostrar(i, u, [rato.x * 0.5, rato.y * 0.5]); }
  });
  ScrollTrigger.addEventListener('refresh', () => { cena?.medir(); ult = ''; beiras(); });
  // os botões da cena ao lado do código
  const pausa = $('.sua-pausa', sec), desenhoDaPausa = $('path', pausa), PAUSAR = desenhoDaPausa.getAttribute('d');
  function andar(sim) { andando = sim; desenhoDaPausa.setAttribute('d', sim ? PAUSAR : 'M7 4.5v15l12-7.5z'); pausa.setAttribute('aria-label', sim ? 'Pausar' : 'Continuar'); }
  andar(!calmo);
  pausa.addEventListener('click', () => andar(!andando));
  $('.sua-volta', sec).addEventListener('click', () => {
    if (!cena) return;
    andar(false);
    const x = Math.min(t, total - 1), n = Math.max(0, inicios.findLastIndex((v) => v <= x) - 1);
    t = inicios[n] + cena.acontecimentos[n].dura - 1;
  });
  for (const b of $$('[data-vel]', sec)) b.addEventListener('click', () => { vel = +b.dataset.vel; for (const o of $$('[data-vel]', sec)) o.setAttribute('aria-pressed', o === b); });
  // o ponto verde é o ícone do botão
  alvos.sua = () => { const r = $('i', botao).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, d: r.width, cor: VERDE_ESCURO }; };
  escolher(atual);
}

/* ================================================================= objetos */
{
  const sec = $('#objetos'), quadra = $('.mundo', sec), pre = $('#codigo-aluno'), uml = $('#uml');
  const linhas = DADOS.aluno.split('\n');
  const uso = linhas.findIndex((l) => l.startsWith('var ')) - 1; // daqui para baixo o programa só usa as classes
  pre.innerHTML = linhas.map((l, i) => `<span class="l${i >= uso ? ' resto' : ''}">${colorir(l) || ' '}</span>`).join('');
  const spans = $$('.l', pre), caixas = [];
  for (const l of DADOS.classes.split('\n')) {
    const abre = /class (\w+)\[/.exec(l), m = /^\s+([+#-])(.+)$/.exec(l);
    if (abre) caixas.push({ nome: abre[1], campos: [], metodos: [] });
    else if (m) caixas.at(-1)[m[2].includes('(') ? 'metodos' : 'campos'].push(`${m[1]} ${m[2].replace(/\) (?=\S)/, '): ')}`);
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
      quadra.append(copia);
      return { el, n, copia, caixa: k === 0 ? c : null, filha: ci === 1 && k === 0 };
    });
  });
  const daLinha = (it) => {
    const s = spans[it.n], l = lugarEm(s, quadra), fs = parseFloat(getComputedStyle(s).fontSize);
    return { x: l.x + /^\s*/.exec(linhas[it.n])[0].length * fs * 0.6, y: l.y, fs, h: l.h };
  };
  const doDestino = (it) => {
    const l = lugarEm(it.el, quadra), cs = getComputedStyle(it.el), fs = parseFloat(cs.fontSize), larga = it.el.textContent.length * fs * 0.6;
    return { x: l.x + (cs.textAlign === 'center' ? (l.w - larga) / 2 : 0), y: l.y + parseFloat(cs.paddingTop), h: l.h - 2 * parseFloat(cs.paddingTop), fs };
  };
  let atual = null;
  const passo = 0.25, t0 = 0.12;
  const tl = linhaDoTempo(sec, () => {
    const i = Math.min(itens.length, Math.max(0, Math.floor((tl.time() - t0) / passo)));
    atual = itens[i] ?? null;
    spans.forEach((s, k) => s.classList.toggle('foi', itens.slice(0, i + 1).some((it) => it.n === k) ));
  });
  for (const e of [...itens.flatMap((i) => [i.caixa ?? i.el, i.copia]), seta, ponta]) { e.ini = { o: 0 }; e.style.opacity = 0; }
  itens.forEach((it, i) => {
    const t = t0 + i * passo, dur = calmo ? 0.01 : passo * 0.72;
    tl.set(it.copia, { fontSize: () => doDestino(it).fs }, t);
    mover(tl, it.copia, t, 0, { o: 1 });
    tl.fromTo(it.copia, { x: () => daLinha(it).x, y: () => daLinha(it).y, scale: () => daLinha(it).fs / doDestino(it).fs }, { x: () => doDestino(it).x, y: () => doDestino(it).y, scale: 1, duration: dur, ease: 'power2.inOut', immediateRender: false }, t);
    mover(tl, it.copia, t + dur, 0, { o: 0 });
    mover(tl, it.caixa ?? it.el, t + dur - 0.02, 0.05, { o: 1 });
    if (it.filha) {
      mover(tl, seta, t + dur, 0, { o: 1 });
      tl.fromTo(haste, { strokeDashoffset: () => porSeta() }, { strokeDashoffset: 0, duration: passo * 0.8 }, t + dur);
      mover(tl, ponta, t + dur + passo * 0.75, 0.05, { o: 1 });
    }
  });
  const chega = (n, z, cy) => () => { const l = lugarEm(spans[n], quadra); return { x: 0.5 * quadra.offsetWidth, y: l.y, z: estreita() ? 1 : z, em: [0.5, estreita() ? l.y / quadra.offsetHeight : cy] }; };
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
  cx.innerHTML = `<div class="erro-linha" data-l="1"><b>1</b>${colorir(l1)}</div><div class="erro-linha" data-l="2"><b>2</b><span class="errada">${colorir(m[1])}<span class="trecho">${colorir(m[2])}<i class="risco"></i><i class="rotulo">${isto[1]}</i></span> <span class="mais">+</span> <span class="trecho">${esc(m[6])}<i class="risco"></i><i class="rotulo">${isto[0]}</i></span>${esc(m[7])}</span></div><div class="erro-certa">${colorir(certa)}</div>`;
  $$('.rotulo, .risco', cx).forEach((e) => { e.style.fontStyle = 'normal'; });
  const p = (n) => $(`[data-erro="${n}"]`, sec);
  p('msg').innerHTML = `${crases(/erro\[E2001\]: (.+)/.exec(DADOS.idadeErro)[1]).replace(/^o/, 'O')}. O programa não foi executado.`;
  p('dica').innerHTML = `Sugestão do Gandr: ${crases(/sugestão: (.+)/.exec(DADOS.idadeErro)[1])}.`;
  p('saida').textContent = DADOS.idadeSaida;
  const tl = linhaDoTempo(sec, () => cx.classList.toggle('arrumado', tl.time() > 1.66));
  tl.to($$('.risco', cx), { scaleX: 1, duration: 0.22, stagger: 0.08, ease: 'power2.out' }, 0.72);
  $$('.rotulo', cx).forEach((e, i) => { e.ini = { o: 0, y: 0 }; e.unidade = 'px'; mover(tl, e, 0.82 + i * 0.1, 0.18, { o: 1, y: 0 }, { o: 0, y: calmo ? 0 : -8 }); });
  falar(tl, p('msg'), 0.85, 1.4);
  falar(tl, p('dica'), 1.4, 2.0);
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
  // as três linguagens ficam na tela pelo mesmo tempo
  falar(tl, f('volta1'), null, 0.7);
  cod.trocar(tl, 'gandr', 'java', 0.5, 0.75);
  falar(tl, f('volta2'), 0.75, 1.95);
  cod.trocar(tl, 'java', 'cs', 1.8, 0.5);
  falar(tl, f('volta3'), 1.98, 3.05);
  cod.trocar(tl, 'cs', 'python', 2.9, 0.6);
  falar(tl, f('volta4'), 3.08);
  // ao lado fica o programa em Gandr, com a mesma linha acesa
  const antigo = $('#lembra'), IGUAL = { 2: 0, 3: 1, 4: 2, 5: 3, 7: 5 }, NO_PYTHON = { 2: 2, 4: 5 };
  antigo.innerHTML = PROGRAMAS.gandr.map(([r, ps]) => `<span class="l">${'    '.repeat(r)}${colorir(ps.map((p) => p[1]).join(''))}</span>`).join('');
  falar(tl, $('.lembra'), 1.2);
  const naLinha = (y, x, z, cy = 0.56) => (W) => { const el = cod.el, fs = parseFloat(getComputedStyle(el).fontSize); return { x: el.offsetLeft + x * fs * 0.6, y: el.offsetTop + (y + 0.5) * fs * 1.72, z: estreita() ? 1 : z, em: estreita() ? [(el.offsetLeft + x * fs * 0.6) / W, (el.offsetTop + (y + 0.5) * fs * 1.72) / $('.quadra', sec).clientHeight] : [x ? 0.19 : 0.1, cy] }; };
  viagem(sec, tl, [[0, 0, naLinha(2, 0, 1.3)], [0.45, 0.55], [1.35, 0.4, naLinha(5, 8, 1.14, 0.66)], [2.3, 0.4, naLinha(5, 8, 1.2, 0.66)], [2.9, 0.6, naLinha(2, 0, 1.24)]]);
  alvos.volta = () => {
    const t = tl.time(), d = estreita() ? 11 : 15, python = t > 3.15, y = t < 1.15 ? 0 : t < 1.45 ? 1 : t < 1.7 ? 4 : t < 1.9 ? 7 : t < 2.6 ? 4 : t < 3.15 ? 7 : t < 3.75 ? 2 : 4;
    [...antigo.children].forEach((l, i) => l.classList.toggle('viva', i === (python ? NO_PYTHON : IGUAL)[y]));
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
  const sec = $('#editor'), cv = $('#uso'), ct = cv.getContext('2d');
  let tipo = '', fotos = [], pintado = null;
  function preparar() {
    const novo = estreita() ? 'c' : 'd';
    if (novo === tipo) return;
    tipo = novo; pintado = null;
    [cv.width, cv.height] = tipo === 'd' ? [2160, 1215] : [750, 1290];
    fotos = USO[tipo].quadros.map(([nome]) => Object.assign(new Image(), { onload: pintar, src: `uso/${tipo}-${nome}.webp` }));
  }
  const atual = () => Math.min(fotos.length - 1, Math.max(0, Math.floor(quadro())));
  function pintar() {
    let k = atual();
    while (k > 0 && !fotos[k]?.naturalWidth) k--; // enquanto um quadro não chega, fica o anterior
    const f = fotos[k];
    if (f?.naturalWidth && pintado !== f) { ct.drawImage(f, 0, 0, cv.width, cv.height); pintado = f; }
  }
  // os quadros só são baixados quando a cena está chegando
  new IntersectionObserver((es, eu) => { if (es.some((e) => e.isIntersecting)) { preparar(); eu.disconnect(); ScrollTrigger.addEventListener('refresh', preparar); } }, { rootMargin: '350% 0px' }).observe(sec);
  let quadro = () => 0;
  const tl = linhaDoTempo(sec, pintar), f = (n) => $(`[data-fala="${n}"]`, sec);
  const I = ['b', 'c'].map((a) => USO.d.quadros.findIndex(([n]) => n[0] === a)), n = USO.d.quadros.length;
  falar(tl, f('uso0'), null, 0.7);
  falar(tl, f('uso2'), 0.7, 2.05);
  falar(tl, f('uso3'), 2.05);
  // cada parte da gravação anda no seu pedaço da cena: [hora, duração, primeiro quadro, o que vem depois do último]
  const PARTES = [[0.72, 1.25, 0, I[1]], [2.15, 0.95, I[1], n]];
  quadro = () => { const t = tl.time(), [de, dura, a, b] = PARTES.findLast((p) => t >= p[0]) ?? PARTES[0]; return entre(a, b - 0.01, Math.min(1, Math.max(0, (t - de) / dura))); };
  // a câmera chega perto do painel em uso
  const mundo = $('.mundo', sec), em = (x, y, z) => () => { const l = lugarEm(cv, mundo), W = mundo.offsetWidth, H = mundo.offsetHeight; return { x: W / 2 + (x - 0.5) * l.w, y: l.y + y * l.h, z: estreita() ? 1 : z, em: estreita() ? [0.5 + ((x - 0.5) * l.w) / W, (l.y + y * l.h) / H] : [0.5, 0.6] }; };
  viagem(sec, tl, [[0, 0, null, true], [0.55, 0.5, em(0.5, 0.42, 1.17)], [1.95, 0.35, em(0.49, 0.42, 1.17)], [2.7, 0.35, em(0.52, 0.42, 1.17)]]);
  alvos.editor = () => {
    const p = USO[tipo || 'd'].quadros[atual()], r = cv.getBoundingClientRect(), k = r.width / USO[tipo || 'd'].L[0];
    if (!p || p.length < 3) return null;
    return { x: r.left + (p[4] <= 3 ? p[1] + 11 : p[1] - 9) * k, y: r.top + p[2] * k, d: estreita() ? 9 : 13, cor: VERDE_ESCURO };
  };
}

/* ===================================================== a mesa do professor */
{
  /* Gravado na plataforma de turmas, com a turma de demonstração. A câmera anda dentro da foto: cada quadro diz que parte
     dela aparece, e quando a professora troca a cor da turma o fundo da cena troca junto. */
  const sec = $('#turma'), cv = $('#mesa'), ct = cv.getContext('2d'), quadra = $('.quadra', sec);
  let tipo = '', D = null, fotos = {}, horas = [], sujo = true;
  // quanto da rolagem cada quadro ocupa: digitar é rápido, ler e trocar de tela pede mais tempo
  const PESO = { v: 1.25, c: 0.95, k: 0.62, e: 1.5 }, ATOS = { v: [0, 1.75], c: [1.75, 4.15], k: [4.15, 5.35], e: [5.35, 6] };
  // o canvas tem o tamanho exato em que aparece, para a letra miúda da foto não serrilhar
  function medir() {
    const w = Math.round(cv.clientWidth * Math.min(3, devicePixelRatio || 1)), h = Math.round((w * cv.clientHeight) / cv.clientWidth);
    if (w && (cv.width !== w || cv.height !== h)) { cv.width = w; cv.height = h; ct.imageSmoothingQuality = 'high'; sujo = true; }
  }
  function preparar() {
    const novo = estreita() ? 'c' : 'd';
    medir();
    if (novo === tipo) return pintar();
    tipo = novo; D = TURMA[tipo]; sujo = true; pintada = antes = null;
    fotos = Object.fromEntries(Object.keys(D.fotos).map((n) => [n, Object.assign(new Image(), { onload: () => { sujo = true; pintar(); }, src: `turma/${tipo}-${n}.webp` })]));
    marcar();
  }
  function marcar() {
    const q = TURMA[tipo || 'd'].quadros, digita = (i) => (q[i][0][0] === 'c' && q[i - 1]?.[0][0] === 'c' && q[i][1] && q[i - 1][1] && Math.abs(q[i][1][1] - q[i - 1][1][1]) < 6 && q[i][1][2] === q[i - 1][1][2] ? 0.42 : 1);
    horas = [];
    for (const a in ATOS) {
      const dele = q.map((x, i) => [x, i]).filter(([x]) => x[0][0] === a), pesos = dele.map(([, i]) => PESO[a] * digita(i)), soma = pesos.reduce((s, p) => s + p, 0);
      let t = ATOS[a][0];
      dele.forEach(([, i], n) => { horas[i] = t; t += (pesos[n] / soma) * (ATOS[a][1] - ATOS[a][0]); });
    }
  }
  marcar();
  const qual = (t) => Math.max(0, horas.findLastIndex((h) => t >= h));
  // a parte da foto que aparece, sempre com a proporção da janela da cena
  const parte = (i) => { const d = TURMA[tipo || 'd'], [W, A] = d.L, r = d.quadros[i][2]; return r ? [r[0], r[1], r[2], (r[2] * cv.height) / cv.width] : [0, 0, W, Math.min(A, (W * cv.height) / cv.width)]; };
  function vista(t) {
    const i = qual(t), b = parte(i);
    if (!i) return b;
    const a = parte(i - 1), dura = Math.min(0.3, ((horas[i + 1] ?? tl.duration()) - horas[i]) * 0.8), p = calmo ? 1 : suave(0, dura, t - horas[i]);
    return a.map((v, n) => entre(v, b[n], p));
  }
  const pronta = (n) => { const base = D.fotos[n][0]; return fotos[n]?.naturalWidth && (!base || fotos[base]?.naturalWidth); };
  // reduzir a foto a menos da metade de uma vez serrilha o texto: nesse caso ela passa antes por uma cópia com metade do tamanho
  const metades = new Map();
  function metade(img) {
    let m = metades.get(img);
    if (!m) {
      m = Object.assign(document.createElement('canvas'), { width: Math.ceil(img.naturalWidth / 2), height: Math.ceil(img.naturalHeight / 2) });
      const c = m.getContext('2d');
      c.imageSmoothingQuality = 'high';
      c.drawImage(img, 0, 0, img.naturalWidth / 2, img.naturalHeight / 2);
    }
    metades.delete(img); metades.set(img, m);
    if (metades.size > 6) metades.delete(metades.keys().next().value);
    return m;
  }
  function foto(n, [x, y, w, h], alfa) {
    const kx = cv.width / w, ky = cv.height / h, base = D.fotos[n][0];
    ct.globalAlpha = alfa;
    const por = (img, dx, dy) => { const f = kx < 1.2 ? metade(img) : img, [lw, lh] = f === img ? [img.naturalWidth / 2, img.naturalHeight / 2] : [f.width, f.height]; ct.drawImage(f, (dx - x) * kx, (dy - y) * ky, lw * kx, lh * ky); };
    por(fotos[base ?? n], 0, 0);
    if (base) por(fotos[n], D.fotos[n][1], D.fotos[n][2]);
    ct.globalAlpha = 1;
  }
  let ult = '', pintada = null, antes = null, trocou = 0;
  function pintar() {
    if (!D) return;
    const t = tl.time(), i = qual(t), v = vista(t);
    let k = i;
    while (k > 0 && !pronta(D.quadros[k][0])) k--; // enquanto uma foto não chega, fica a anterior
    const n = D.quadros[k][0];
    if (!pronta(n)) return;
    // a troca de foto leva um quinto de segundo no relógio, e não na rolagem: quem para no meio não vê duas fotos misturadas
    if (n !== pintada) { antes = calmo || !pintada ? null : pintada; pintada = n; trocou = performance.now(); }
    const p = antes ? Math.min(1, (performance.now() - trocou) / 200) : 1, chave = [n, p, ...v].join();
    if (chave !== ult || sujo) {
      if (p < 1) foto(antes, v, 1);
      foto(n, v, p);
      ult = chave; sujo = false;
      if (p >= 1) antes = null;
    }
    quadra.style.setProperty('--turma', D.quadros[i][3] ? `color-mix(in srgb, ${D.quadros[i][3]} 62%, #0c0c0b)` : '#0c0c0b');
  }
  new IntersectionObserver((es, eu) => { if (es.some((e) => e.isIntersecting)) { preparar(); eu.disconnect(); ScrollTrigger.addEventListener('refresh', preparar); } }, { rootMargin: '350% 0px' }).observe(sec);
  const tl = linhaDoTempo(sec, pintar), f = (n) => $(`[data-fala="${n}"]`, sec);
  falar(tl, f('turma0'), null, ATOS.c[0]);
  falar(tl, f('turma1'), ATOS.c[0], ATOS.k[0]);
  falar(tl, f('turma2'), ATOS.k[0]);
  gsap.ticker.add(() => { if (antes) pintar(); });
  alvos.turma = () => {
    const t = tl.time(), a = TURMA[tipo || 'd'].quadros[qual(t)][1];
    if (!a || !D) return null;
    const r = cv.getBoundingClientRect(), [x, y, w, h] = vista(t), px = r.left + ((a[0] - x) / w) * r.width - (estreita() ? 4 : 6), py = r.top + ((a[1] + a[3] / 2 - y) / h) * r.height;
    if (px < r.left - 10 || px > r.right || py < r.top || py > r.bottom) return null;
    return { x: px, y: py, d: estreita() ? 9 : 13, cor: VERDE_ESCURO };
  };
}

/* =============================================================== para quem */
if (!calmo) $$('.quem h2, .quem li, .baixar h2, .sistemas label').forEach((el) => gsap.from(el, { y: 34, opacity: 0, duration: 0.7, ease: 'power3.out', scrollTrigger: { trigger: el, start: 'top 88%' } }));

/* ==================================================== de uma cena para outra
   A rolagem que ficava entre o fim de uma cena e o começo da próxima (uma tela) é a passagem: a câmera entra no ponto
   verde, que se abre até tomar a janela, e a próxima cena está dentro dele. Da última, ela sai de volta para o quarto. */
const secoes = $$('main > section'), cenas = $$('main > .cena'), topo = $('.topo'), tomada = $('#tomada');
document.documentElement.classList.add('voo');
const disco = document.createElement('div');
disco.id = 'portal';
$('main').append(disco);
cenas.forEach((s, i) => { s.quadra = $('.quadra', s) ?? tomada.quadra; if (s.quadra && s.id !== 'casa') s.quadra.style.zIndex = i + 1; });
let S = scrollY, H = innerHeight, faixas = [], indo = null, origem = null, relogio = 0, enchendo = false;
function medirPagina() {
  H = tomada.quadra.clientHeight;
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
  $('.casa-texto').some = true;
  falar(tl, $('.casa-texto'), 0.6);
  sec.anda = (p) => {
    const t = tl.time();
    if (p <= 0) return tomada.emCasa(null, 0, $('#volta').quadra.lente);
    tomada.emCasa(p < 1 ? entre(1, 0.55, suave(0, 1, p)) : entre(0.55, 0, suave(0, 0.95, t)), p, $('#volta').quadra.lente);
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
  const l0 = de.quadra.lente, l1 = para.quadra.lente;
  if (indo !== para) {
    // o buraco se abre onde o ponto estava
    indo = para;
    l0.style.transform = '';
    origem = de.pontoDaCena?.() ?? alvos[de.id]?.() ?? { x: innerWidth / 2, y: H / 2, d: 14 };
  }
  if (calmo) { para.quadra.style.clipPath = 'none'; para.quadra.style.opacity = suave(0.3, 0.7, p); return; }
  const { x, y } = origem, longe = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, H - y)) + 10;
  const verde = entre(origem.d / 2, longe, suave(0, 0.8, p) ** 2.2), dentro = longe * suave(0.16, 1, p) ** 2.4;
  l0.style.transformOrigin = l1.style.transformOrigin = `${x}px ${y}px`;
  l0.style.transform = `scale(${(1 + 1.9 * p * p).toFixed(4)})`;
  l1.style.transform = `scale(${entre(0.62, 1, 1 - (1 - p) ** 2.2).toFixed(4)})`;
  disco.style.zIndex = de.quadra.style.zIndex;
  disco.style.transform = `translate(${x}px,${y}px) scale(${verde / 100})`;
  para.quadra.style.clipPath = `circle(${dentro.toFixed(1)}px at ${x}px ${y}px)`;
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
    if (f.s.id === 'casa') { casaP = Math.min(1, Math.max(0, chega)); if (perto) vistos.add(tomada.quadra); return; }
    if (!perto) { if (f.s.quadra.style.clipPath) f.s.quadra.style.clipPath = f.s.quadra.style.opacity = ''; return; } // num salto para trás, o buraco por onde a cena entrava ficava aberto
    vistos.add(f.s.quadra);
    if (chega < 1) { passando = true; quanto = chega; passar(faixas[i - 1].s, f.s, chega); }
    else if (f.s.quadra.style.clipPath) { f.s.quadra.style.clipPath = f.s.quadra.style.opacity = f.s.quadra.lente.style.transform = ''; }
  });
  if (!passando && indo) { indo = null; disco.style.transform = 'scale(0)'; cenas.forEach((s) => { if (s.quadra.lente && s.id !== 'casa') s.quadra.lente.style.transform = ''; }); }
  for (const s of cenas) if (s.id !== 'casa') s.quadra.classList.toggle('longe', !vistos.has(s.quadra));
  // no fim da volta ao quarto, o ponto depois do "Olá, mundo!" cresce até virar o fundo verde da parte seguinte
  const fc = faixas.find((f) => f.s.id === 'casa'), abre = calmo ? 0 : suave(0, 1, (S - (fc.ate - H * 1.46)) / (H * 0.5));
  if (abre > 0 && S < fc.ate) {
    const o = alvos.casa() ?? { x: 0, y: H, d: 14 };
    disco.style.zIndex = 13;
    disco.style.transform = `translate(${o.x}px,${o.y}px) scale(${entre(o.d / 2, Math.hypot(Math.max(o.x, innerWidth - o.x), Math.max(o.y, H - o.y)) + 10, abre ** 2.2) / 100})`;
  } else if (enchendo) disco.style.transform = 'scale(0)';
  enchendo = abre > 0 && S < fc.ate;
  document.documentElement.classList.toggle('enchendo', enchendo);
  // de volta ao quarto, o quadra da tomada passa para baixo do último
  if (casaP > 0 || $('#casa').andou) { $('#casa').anda(casaP); $('#casa').andou = casaP > 0; tomada.quadra.style.zIndex = casaP > 0 ? cenas.length - 2 : 1; }
  for (const v of viagens) if (vistos.has(v.sec.quadra)) v.pintar();

  const presa = faixas.find((f) => cenas.includes(f.s) && S >= f.de - 2 && S <= f.ate - H + 2)?.s;
  const cena = presa ? alvos[presa.id] : null;
  PONTO.andar(cena ? cena() : null, agora, cena?.origem);
  const cima = faixas.findLast((f) => S >= f.de - (cenas.includes(f.s) ? H * 0.3 : 34))?.s ?? secoes[0];
  const tom = abre > 0.93 ? 'verde' : cima.dataset.tom, 
    naLista = ['quem', 'baixar'].includes(cima.id) && $('h2', cima).getBoundingClientRect().top < 76 && cima.getBoundingClientRect().bottom > 120; // a lista passa por baixo do topo
  if (topo.dataset.tom !== tom) topo.dataset.tom = tom;
  topo.classList.toggle('fora', !!cima.semTopo?.() || (passando && quanto > 0.04 && quanto < 0.8) || (casaP > 0.04 && (casaP < 1 || tomada.monitorNoTopo())) || (abre > 0.05 && abre < 0.95) || naLista);
  topo.classList.toggle('rolou', S > H * 0.5 && (estreita() || cima.id !== 'casa')); // no quarto a logo que aparece é a do monitor
});
// quem anda com o teclado vai junto com o link que recebeu o foco
addEventListener('focusin', (e) => {
  const s = cenas.find((c) => c.quadra?.contains(e.target)), f = s && faixas.find((x) => x.s === (e.target.closest('.casa-texto') ? $('#casa') : s));
  if (f && (S < f.de - 2 || S > f.ate - H + 2)) scrollTo(0, e.target.closest('.heroi') ? 0 : f.ate - H);
});
document.fonts?.ready.then(() => ScrollTrigger.refresh());
}
