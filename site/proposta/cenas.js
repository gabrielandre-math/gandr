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
const SAFARI = /AppleWebKit/.test(navigator.userAgent) && !/Chrom|Edg/.test(navigator.userAgent);
const VERDE = '#34c27f', VERDE_ESCURO = '#1f9e66', CORAL = '#f2806f';
const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const crases = (t) => esc(t).replace(/`([^`]+)`/g, '<code>$1</code>');
const entre = (a, b, t) => a + (b - a) * t;
const suave = (a, b, t) => { const k = Math.min(1, Math.max(0, (t - a) / (b - a))); return k * k * (3 - 2 * k); };

// as contas de tempo das cenas com mascotes: o quanto já passou de um trecho, a entrada macia, o arco de um salto, e por onde a página leva quem salta
const pixel = (v) => Math.round(v * devicePixelRatio) / devicePixelRatio; // um canvas parado no meio de um pixel sai com a borda dentada
const vai = (t, a, b) => Math.min(1, Math.max(0, (t - a) / (b - a))), mole = (k) => k * k * (3 - 2 * k), arco = (k) => 4 * k * (1 - k), trajeto = (k) => { const u = vai(k, 0.24, 0.76); return { x: u, y: arco(u) }; };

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
// depois de se montar, a logo grande acorda: o ponto vira o Broto. Na do começo ele volta a ser o ponto quando a rolagem anda
const vivaHeroi = window.LogoViva?.(heroi, { cor: '#34c27f' }), vivaFim = window.LogoViva?.(fim, { cor: '#34c27f' });
let horaHeroi = 0, horaFim = 0;
const acordarHeroi = (espera) => { clearTimeout(horaHeroi); horaHeroi = setTimeout(() => { if (scrollY > 4) return; if (+getComputedStyle($('.bola', heroi)).opacity < 0.5) return acordarHeroi(250); heroi.classList.remove('tocando'); vivaHeroi?.acordar(); }, espera); };
if (document.readyState === 'complete') acordarHeroi(2300); else addEventListener('load', () => acordarHeroi(2300));
addEventListener('scroll', () => { if (scrollY > 4) { clearTimeout(horaHeroi); horaHeroi = 0; } else if (!horaHeroi) acordarHeroi(500); }, { passive: true });
addEventListener('pointermove', (e) => { vivaHeroi?.olharPara(e.clientX, e.clientY); vivaFim?.olharPara(e.clientX, e.clientY); }, { passive: true });
new IntersectionObserver((es) => es.forEach((e) => {
  fim.classList.toggle('tocando', e.isIntersecting);
  clearTimeout(horaFim);
  if (e.isIntersecting) horaFim = setTimeout(() => { fim.classList.remove('tocando'); vivaFim?.acordar(); }, calmo ? 0 : 1900); else vivaFim?.apagar();
}), { threshold: 0.35 }).observe(fim);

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
      const atraso = quando + dura * (0.2 + 0.045 * ordem), tempo = calmo ? 0.01 : dura * 0.36;
      const fica = d.children[textos.indexOf(b.texto)], la = { x: b.x, r: b.r, y: b.y };
      if (!a) {
        mover(tl, d.pos, atraso, 0, la);
        mover(tl, d, atraso + tempo, dura * 0.2, { o: 1 });
        [...d.children].forEach((o) => mover(tl, o, atraso, 0, { o: o === fica ? 1 : 0, y: 0 }));
        continue;
      }
      mover(tl, d.pos, atraso, tempo, la, null, 'meio');
      if (a.texto !== b.texto) {
        const dy = calmo ? 0 : 0.7;
        mover(tl, d.children[textos.indexOf(a.texto)], Math.max(quando, atraso - dura * 0.16), dura * 0.16, { o: 0, y: -dy }, null, 'entra');
        mover(tl, fica, atraso + tempo * 0.95, dura * 0.2, { o: 1, y: 0 }, { o: 0, y: dy }, 'sai');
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
    // numa camada em perspectiva o WebKit desenha na resolução de antes do aumento, e as letras saem borradas: nele o rato só desloca a cena
    const vira = SAFARI ? `translate(${(rato.x * -14).toFixed(2)}px,${(rato.y * -10).toFixed(2)}px) ` : Math.abs(rato.x) + Math.abs(rato.y) > 0.002 ? `perspective(1500px) rotateX(${(-rato.y * 2.2).toFixed(3)}deg) rotateY(${(rato.x * 3).toFixed(3)}deg) ` : '';
    const css = `translate(${W / 2}px,${H / 2}px) ${vira}translate(${(v.x - W / 2).toFixed(2)}px,${(v.y - H / 2).toFixed(2)}px) scale(${v.z.toFixed(4)})`;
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
  let doBroto = null;
  gsap.ticker.add(() => { if (tl.time() > 0.05 && vivaHeroi?.acordado) { doBroto = vivaHeroi.lugar; vivaHeroi.apagar(); } });
  alvos.tomada.origem = () => { if (doBroto) { const o = doBroto; doBroto = null; return o; } const r = $('circle', bola).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, d: r.width }; };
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

/* =============================================================== mascotes
   Os dez mascotes do Explicar. Quem desenha é o mascotes.js do editor; aqui fica só o que eles fazem na cena. Cada um
   nasce de um pedaço do programa: o contorno da letra vira uma forma a mais do motor, e ele mesmo faz a passagem para o
   corpo do mascote. A rolagem diz onde cada um deve estar, e uma mola leva cada um até lá. */
{
  const sec = $('#mascotes'), quadra = $('.quadra', sec), bloco = $('.masc-codigo', sec), mundo = $('.mundo', sec), turma = $('.masc-turma', sec), mancha = $('.masc-cor', sec), tinteiro = mancha.getContext('2d');
  let Mascotes = null;
  const conversa = $('.masc-conversa', sec), caixaNome = $('.masc-nome', sec), campo = $('input', caixaNome), ideias = $('.masc-ideias', sec), ouvir = $('.masc-ouvir', sec), final = $('.masc-fim', sec);
  const { codigo, soma, saida } = DADOS.mascotes;
  const PASTA = 'M2 4.6Q2 3 3.6 3H8.4L10.8 5.6H20.4Q22 5.6 22 7.2V18.4Q22 20 20.4 20H3.6Q2 20 2 18.4Z', PONTEIRO = 'M4 2V19.6L8.6 15.4L11.6 22L15 20.4L12 14H18.2Z';
  bloco.innerHTML = `<div class="masc-aba"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${PASTA}"/></svg>media.gandr</div><i class="masc-faixa"></i>${codigo.map(() => '<div class="masc-l"></div>').join('')}<div class="masc-saida">${esc(saida)}</div><svg class="masc-ponteiro" viewBox="0 0 24 24" aria-hidden="true"><path d="${PONTEIRO}"/></svg>`;
  const faixa = $('.masc-faixa', bloco), dita = $('.masc-saida', bloco), aba = $('.masc-aba svg', bloco), ponteiro = $('.masc-ponteiro', bloco);

  // contornos das letras da JetBrains Mono, em milésimos do corpo, com a linha de base em 0
  const LETRA = {
    ',': 'M158 160 238 -151H382L252 160Z',
    '*': 'M186 -90 104 -148 151 -216Q165 -236 185 -256Q205 -276 226 -293Q246 -311 262 -323L259 -329Q239 -330 213 -332Q186 -335 159 -340Q132 -345 110 -353L33 -381L67 -476L144 -448Q167 -440 191 -426Q215 -412 237 -396Q260 -381 275 -368L280 -372Q275 -392 267 -418Q260 -445 255 -473Q250 -502 250 -527V-610H350V-527Q350 -502 345 -473Q340 -445 333 -418Q326 -392 319 -372L324 -368Q340 -381 362 -397Q384 -412 408 -426Q432 -440 455 -448L533 -476L567 -381L489 -353Q468 -345 441 -340Q414 -335 388 -332Q361 -330 341 -329L338 -322Q354 -310 374 -293Q395 -275 415 -255Q435 -236 448 -216L496 -148L414 -90L365 -159Q352 -178 340 -204Q328 -230 318 -255Q309 -281 303 -300H296Q291 -281 281 -255Q271 -230 259 -204Q247 -178 233 -159Z',
    '0': 'M300 10Q231 10 180 -17Q130 -44 102 -92Q74 -141 74 -206V-524Q74 -590 102 -638Q129 -686 180 -713Q231 -740 300 -740Q370 -740 420 -713Q471 -686 498 -638Q526 -590 526 -524V-206Q526 -141 498 -92Q470 -44 420 -17Q369 10 300 10Z',
    '+': 'M247 -94V-281H62V-379H247V-566H353V-379H538V-281H353V-94Z',
    e: 'M300 10Q233 10 183 -16Q132 -43 105 -91Q78 -139 78 -203V-347Q78 -412 105 -459Q132 -507 183 -534Q233 -560 300 -560Q368 -560 418 -534Q468 -507 495 -459Q522 -412 522 -347V-249H182V-203Q182 -142 213 -110Q243 -78 301 -78Q348 -78 377 -94Q406 -111 413 -143H520Q508 -73 448 -32Q388 10 300 10Z',
  };
  const trecho = (n) => `M60 -820H${n * 600 - 60}Q${n * 600} -820 ${n * 600} -760V200Q${n * 600} 260 ${n * 600 - 60} 260H60Q0 260 0 200V-760Q0 -820 60 -820Z`;
  const onde = (y, t, mais = 0) => ({ y, x: codigo[y].indexOf(t) + mais });
  const conta = codigo.findIndex((l) => l.includes('soma = soma')), laco = codigo.findIndex((l) => l.startsWith('para')), se = conta - 1, fala = codigo.length - 1;
  const texto = (y, de, ate) => { const x = codigo[y].indexOf(de), n = codigo[y].lastIndexOf(ate) - x + 1; return { y, x, n, d: trecho(n) }; };
  // de onde cada um sai do código; no fim, [x, altura, na frente], e no celular [x, chão, altura, na frente]
  const TURMA = [
    { q: 'broto', peso: 1, ...onde(1, ','), d: LETRA[','], nomes: ['Kiwi', 'Tico', 'Limão'], grupo: [0.5, 0.35, 5], grupoCel: [0.5, 0.955, 0.17, 5] },
    { q: 'astro', sai: 'gira', dura: 0.4, peso: 0.8, ...onde(conta, '*'), d: LETRA['*'], nomes: ['Pimenta', 'Lola', 'Cereja'], grupo: [0.385, 0.2, 4], grupoCel: [0.71, 1.03, 0.1, 6] },
    { q: 'zero', sai: 'quica', dura: 0.44, peso: 1.25, ...onde(laco, '0'), d: LETRA['0'], nomes: ['Beto', 'Amora', 'Bit'], grupo: [0.69, 0.37, 3], grupoCel: [0.53, 0.79, 0.15, 3] },
    { q: 'mais', sai: 'tomba', dura: 0.44, peso: 0.9, ...onde(conta, '+'), d: LETRA['+'], nomes: ['Anil', 'Zeca', 'Cruzeta'], grupo: [0.225, 0.17, 4], grupoCel: [0.29, 1.02, 0.085, 6] },
    { q: 'gomo', sai: 'pula2', dura: 0.42, peso: 0.7, ...onde(se, ' e ', 1), d: LETRA.e, nomes: ['Chiclete', 'Rosita', 'Pudim'], grupo: [0.785, 0.15, 4], grupoCel: [0.92, 1.03, 0.075, 6] },
    { q: 'degrau', sai: 'desce', dura: 0.46, peso: 1, y: conta, x: 0, n: 7, d: trecho(7.4), nomes: ['Tuca', 'Jade', 'Bloco'], grupo: [0.315, 0.35, 3], grupoCel: [0.2, 0.8, 0.13, 3] },
    { q: 'pilha', sai: 'cai', dura: 0.42, peso: 1.7, ...texto(2, '[', ']'), nomes: ['Milho', 'Panqueca', 'Duda'], grupo: [0.12, 0.31, 3], grupoCel: [0.13, 0.92, 0.125, 4] },
    { q: 'balao', sai: 'flutua', dura: 0.5, peso: 0.55, ...texto(fala, '"', '"'), nomes: ['Caju', 'Nina', 'Abóbora'], grupo: [0.89, 0.3, 3], grupoCel: [0.84, 0.81, 0.12, 3] },
    { q: 'pasta', sai: 'contorna', dura: 0.42, peso: 1.5, el: aba, d: PASTA, nomes: ['Céu', 'Nico', 'Dora'], grupo: [0.62, 0.18, 4], grupoCel: [0.87, 0.94, 0.11, 4] },
    { q: 'seta', sai: 'dispara', dura: 0.3, peso: 0.8, el: ponteiro, d: PONTEIRO, nomes: ['Uva', 'Pipa', 'Zuca'], grupo: [0.055, 0.2, 4], grupoCel: [0.08, 1.02, 0.1, 5] },
  ];
  // o pedaço de cada um fica com a cor dele depois que ele sai
  $$('.masc-l', bloco).forEach((el, y) => {
    const donos = TURMA.filter((a) => a.y === y && !a.el).sort((a, b) => a.x - b.x);
    let i = 0, h = '';
    for (const a of donos) { h += `${colorirGandr(codigo[y].slice(i, a.x))}<span class="masc-marca${a.n ? ' larga' : ''}" data-q="${a.q}">${colorirGandr(codigo[y].slice(a.x, a.x + (a.n ?? 1)))}</span>`; i = a.x + (a.n ?? 1); }
    el.innerHTML = h + colorirGandr(codigo[y].slice(i)) + (y === 3 ? '<em class="masc-soma"></em>' : '');
    for (const a of donos) a.marca = $(`[data-q="${a.q}"]`, el);
  });
  const valor = $('.masc-soma', bloco);
  // a hora de cada coisa
  const NASCE = 0.5, SAI = 1.2, OUTROS = 1.95, RODA = 3.15, VOLTAS = [[RODA + 0.22, 1.05], [RODA + 1.27, 0.68], [RODA + 1.95, 0.46]], DITA = RODA + 2.42, PAROU = DITA + 0.45, NOME = PAROU + 0.05, ENTRA = PAROU + 1.3, CONTA = PAROU + 1.8, ERRO = PAROU + 3, ARRUMA = PAROU + 3.8, VOLTA = PAROU + 4.4;
  TURMA.forEach((a, i) => { a.nasce = i ? OUTROS + 0.06 + (i - 1) * 0.085 : NASCE; });
  const JUNTA = 0.13; // antes de sair, o símbolo se abaixa e junta força

  /* ---- os passos do programa: a linha que está rodando */
  const PASSOS = [1, 2, 3, laco, se, conta, laco, se, conta, laco, se, conta, fala].map((y) => [y]);
  // em que volta do `para` o programa está, e quanto dela já passou
  const voltaEm = (t) => { const n = VOLTAS.findLastIndex(([de]) => t >= de); return { n, u: n < 0 ? 0 : Math.min(1, (t - VOLTAS[n][0]) / VOLTAS[n][1]) }; };
  const passoEm = (t) => {
    if (t < RODA || t >= PAROU) return -1;
    if (t >= DITA) return PASSOS.length - 1;
    const { n, u } = voltaEm(t);
    return n < 0 ? Math.min(2, Math.floor((t - RODA) / 0.075)) : 3 + n * 3 + (u < 0.15 ? 0 : u < 0.44 ? 1 : 2);
  };
  const somaEm = (t) => { const { n, u } = voltaEm(t); return t < RODA || t >= PAROU || n < 0 || (!n && u < 0.92) ? '' : soma[u < 0.92 ? n - 1 : n]; };

  /* ---- os contornos viram formas do motor */
  const medida = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  function contorno(d) {
    medida.setAttribute('d', d);
    const l = medida.getTotalLength(), n = 240;
    let ps = Array.from({ length: n }, (_, i) => { const p = medida.getPointAtLength((l * i) / n); return [p.x, -p.y]; });
    const xs = ps.map((p) => p[0]), ys = ps.map((p) => p[1]), cx = (Math.min(...xs) + Math.max(...xs)) / 2, cy = (Math.min(...ys) + Math.max(...ys)) / 2, u = Math.max(Math.max(...xs) - cx, Math.max(...ys) - cy);
    let area = 0;
    ps.forEach(([a, b], i) => { const [c, e] = ps[(i + 1) % n]; area += a * e - c * b; });
    if (area > 0) ps.reverse();
    ps = ps.map(([x, y]) => [(x - cx) / u, (y - cy) / u]);
    let k = 0;
    ps.forEach((p, i) => { if (p[1] - Math.abs(p[0]) * 0.25 > ps[k][1] - Math.abs(ps[k][0]) * 0.25) k = i; });
    return { ps: [...ps.slice(k), ...ps.slice(0, k)], cx, cy: -cy, u, alt: (Math.max(...ys) - Math.min(...ys)) / 2 / u };
  }
  const TINTA = [22, 22, 20];
  function registrar(a) {
    const dele = (a.f = Mascotes.ficha(a.q)), { ps } = a.forma, ys = ps.map((p) => p[1]);
    a.letra = `letra-${a.q}`;
    // a letra sai com a cor que tem no código e pega a do mascote no caminho
    const noCodigo = a.marca && !a.n && a.q !== 'broto' ? (getComputedStyle(a.marca.querySelector('*') ?? a.marca).color.match(/\d+/g) ?? TINTA).slice(0, 3).map(Number) : TINTA;
    Mascotes.registrar(a.letra, { ...dele, pedacos: undefined, tinta: a.n ? dele.tinta : noCodigo, pontos: ps, chao: Math.min(...ys), alto: Math.max(...ys), largo: Math.max(...ps.map((p) => Math.abs(p[0]))), pe: [0, 0.3], mira: [0, 0], olhos: dele.olhos.map((o) => ({ ...o, c: 0, g: 0, k: 0 })) });
  }

  /* ---- a turma na página */
  let W = 0, H = 0, fs = 20, lh = 38, cx0 = 0, cy0 = 0, z0 = 14, escolhido = TURMA[0], meuNome = null, motorPronto = false, pedido = false, ratoEm = -1e9, rx = 0, ry = 0;
  for (const a of TURMA) {
    a.forma = contorno(a.d);
    a.el2 = document.createElement('button');
    a.el2.type = 'button'; a.el2.className = 'ator'; a.el2.tabIndex = -1;
    a.el2.setAttribute('aria-label', `Escolher ${{ balao: 'Balão' }[a.q] ?? a.q[0].toUpperCase() + a.q.slice(1)}`);
    a.cv = document.createElement('canvas');
    turma.append(a.cv, a.el2);
    a.s = { x: 0, y: 0, e: 0, r: 0, vx: 0, vy: 0, ve: 0, vr: 0, am: 0, da: 0, solto: false };
    a.papel = ''; a.fala = 0;
    a.el2.addEventListener('click', () => { if (tl.time() > PAROU && tl.time() < ENTRA) escolher(a); a.m?.gesto('cumprimenta'); });
    a.el2.addEventListener('pointerenter', (ev) => { if (ev.pointerType === 'mouse' && a.m && !(a === escolhido && tl.time() > ENTRA)) { a.m.gesto('surpreso'); if (!calmo) a.s.vy -= a.s.e * 6; } });
  }
  const claro = (h) => { const [r, g, b] = [1, 3, 5].map((i) => { const c = parseInt(h.slice(i, i + 2), 16) / 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  function escolher(a) {
    escolhido = a;
    const cor = motorPronto ? a.f.cor : VERDE_ESCURO;
    quadra.style.setProperty('--mc', cor);
    quadra.style.setProperty('--mt', claro(cor) > 0.19 ? '#161614' : '#ffffff');
    ideias.innerHTML = a.nomes.map((n) => `<button type="button">${n}</button>`).join('');
    $$('button', ideias).forEach((b) => b.addEventListener('click', () => { meuNome = b.textContent; a.m?.gesto('cumprimenta'); nomear(); }));
    meuNome = null; nomear();
    if (motorPronto) medir();
  }
  function nomear() {
    const n = meuNome ?? escolhido.nomes[0], t = tl?.time() ?? 0, letras = calmo ? n.length : Math.round(n.length * suave(NOME + 0.42, NOME + 0.8, t));
    const mostra = meuNome === null ? n.slice(0, letras) : meuNome;
    if (document.activeElement !== campo && campo.value !== mostra) campo.value = mostra;
    campo.style.width = `${Math.max(2, (campo.value || '').length + 1)}ch`;
    $('.masc-quem', conversa).textContent = (meuNome ?? n).trim() || escolhido.nomes[0];
  }
  campo.addEventListener('input', () => { meuNome = campo.value; nomear(); });
  campo.addEventListener('blur', () => { if (!campo.value.trim()) meuNome = null; nomear(); });
  campo.addEventListener('keydown', (e) => { if (e.key === 'Enter') campo.blur(); });

  /* ---- a conversa: a linha explicada, com os valores daquela volta */
  const linhaConta = $('[data-linha="conta"]', sec), linhaLaco = $('[data-linha="laco"]', sec);
  const peca = (t, v) => `<span class="masc-p">${esc(t)}<b>${v}</b></span>`;
  linhaConta.innerHTML = `${peca('soma', soma[1])} = ${peca('soma', soma[0])} + ${peca('notas[i]', '9.0')} * ${peca('pesos[i]', '2')};`;
  linhaLaco.innerHTML = `${esc(codigo[laco].replace('2 {', ''))}<span class="masc-troca"><b>3</b><b>2</b></span> {`;
  conversa.insertAdjacentHTML('afterbegin', '<p class="masc-quem"></p>');
  const [pNova, pSoma, pNota, pPeso] = $$('.masc-p', linhaConta), [tres, dois] = $$('.masc-troca b', linhaLaco);

  const f = (n) => $(`[data-fala="${n}"]`, sec);
  let tl = null;
  // o WebKit deixa na tela restos do texto que saiu: a tampa, quase transparente, faz ele pintar o lugar de novo
  const tampas = [$('.masc-ditos', sec), $('.masc-falas', sec)].map((el) => { const i = document.createElement('i'); i.className = 'tampa'; el.prepend(i); return i; });
  let vez = 0;
  tl = linhaDoTempo(sec, () => { vez = 1 - vez; for (const i of tampas) i.style.opacity = vez ? 0.01 : 0.02; });
  const some = (el, de, ate) => { el.some = true; el.ini = { o: 0 }; mover(tl, el, de, 0.18, { o: 1 }); if (ate) mover(tl, el, ate - 0.14, 0.14, { o: 0 }); };
  falar(tl, f('m0'), NASCE + 0.12, calmo ? SAI - 0.12 : SAI + 0.2);
  falar(tl, f('m1'), OUTROS - 0.08, RODA - 0.02);
  falar(tl, f('m2'), RODA + 0.02, PAROU);
  falar(tl, f('m3'), NOME + 0.12, ENTRA);
  some(caixaNome, NOME + 0.3, ENTRA - 0.02);
  some(conversa, CONTA - 0.05, VOLTA);
  some(linhaConta, CONTA - 0.05, ERRO); some(linhaLaco, ERRO, VOLTA);
  for (const [el, t] of [[pNota, CONTA + 0.25], [pPeso, CONTA + 0.36], [pSoma, CONTA + 0.68], [pNova, CONTA + 0.86]]) { const v = $('b', el); v.ini = { o: 0, y: 0 }; mover(tl, v, t, 0.14, { o: 1, y: 0 }, { o: 0, y: calmo ? 0 : -0.5 }, 'sai'); }
  tres.ini = { o: 1, y: 0 }; dois.ini = { o: 0, y: 0 };
  mover(tl, tres, ARRUMA, 0.12, { o: 0, y: calmo ? 0 : -0.7 }, null, 'entra'); mover(tl, dois, ARRUMA + 0.06, 0.16, { o: 1, y: 0 }, { o: 0, y: calmo ? 0 : 0.7 }, 'sai');
  falar(tl, f('d0'), CONTA + 0.12, CONTA + 0.66); falar(tl, f('d1'), CONTA + 0.66, ERRO); falar(tl, f('d2'), ERRO + 0.1, ARRUMA + 0.08); falar(tl, f('d3'), ARRUMA + 0.12, VOLTA);
  some(final, VOLTA + 0.42);
  if (calmo) f('m2').textContent = 'Cada um saiu de uma parte do programa.';
  escolher(TURMA[0]);

  /* ---- o serviço: seis ficam no chão, embaixo do programa, e fazem as contas dele. O Broto traz a nota pulando por cima do Gomo, a Pilha
     entrega o peso, o Astro multiplica, o Mais junta na soma e o Balão diz a média. Os outros quatro ficam no código. */
  const notas = ['7.0', '9.0', '4.0'], pesos = ['1', '2', '2'], produtos = ['7.0', '18.0', '8.0'];
  const risca = document.createElement('i'); risca.className = 'masc-chao'; turma.before(risca);
  const ficha = (cls = '') => { const e = document.createElement('b'); e.className = `masc-ficha ${cls}`; e.setAttribute('aria-hidden', 'true'); turma.append(e); return e; };
  const fNota = ficha(), fPeso = ficha(), fProduto = ficha('verde'), fSoma = ficha('verde'), fVez = ficha();
  const chaoDaCena = () => H * (estreita() ? 0.9 : 0.94);
  const POSTO = { broto: [0.075, 0.07], gomo: [0.235, 0.237], astro: [0.475, 0.51], pilha: [0.61, 0.635], mais: [0.755, 0.785], balao: [0.905, 0.918] }, ENTREGA = [0.375, 0.396];
  function casaDe(q, em) {
    const i = +em, chao = chaoDaCena(), h = em ? W * 0.112 : Math.min(H * 0.118, W * 0.08);
    if (POSTO[q]) return { x: POSTO[q][i] * W, chao, h: h * { broto: em ? 0.72 : 0.78, gomo: 1.04, astro: 1.04, pilha: 1.06, mais: 1.04, balao: 1.04 }[q] };
    const cw = fs * 0.6;
    if (q === 'zero') return { x: cx0 + (em ? 23 : 22.6) * cw, chao: cy0 + (laco + 1) * lh, h: lh * (em ? 1.1 : 1.25) };
    if (q === 'degrau') return { x: cx0 + 1.9 * cw, chao: cy0 + (se + 0.88) * lh, h: Math.min(lh * 0.8, cw * 3.5) };
    if (q === 'seta') return { x: em ? W - 15 : cx0 - lh * 0.62, chao: cy0 + 1.92 * lh, h: em ? 22 : lh * 0.84 };
    // no celular o título termina logo acima: ela fica à direita dele, e a folha sobe sem encostar nas letras
    return { x: em ? W * 0.82 : cx0 + fs * 10.4, chao: cy0 - lh * 0.06, h: lh * (em ? 1.35 : 1.5) };
  }
  /** Onde estão as mãos e o topo de quem acabou de ser desenhado, em pixels da cena. */
  const apoioDe = (a) => { const p = a.m.apoios(), o = {}; for (const n in p) o[n] = { x: a.s.x - a.w / 2 + p[n].x, y: a.s.y - a.h / 2 + p[n].y }; return o; };
  const porFicha = (el, txt, p, z = 1, r = 0) => {
    if (el.txt !== txt) el.textContent = el.txt = txt;
    const v = p && z > 0.02 ? 1 : 0; if (el.v !== v) { el.v = v; el.style.visibility = v ? 'visible' : 'hidden'; }
    if (v) el.style.transform = `translate(${p.x.toFixed(1)}px,${p.y.toFixed(1)}px) translate(-50%,-50%) rotate(${r.toFixed(3)}rad) scale(${z.toFixed(3)})`;
  };
  const voa = (a, b, k, alto) => ({ x: entre(a.x, b.x, k), y: entre(a.y, b.y, k) - alto * arco(k) });
  /* o caminho do Broto até o Astro e de volta: ele anda, pula em cima do Gomo, que afunda e o joga para a frente, e anda o resto.
     Os tempos vão de 0 a 1: SOBE é o primeiro pulo, FUNDO é a hora em que o Gomo está mais baixo e DESCE é o fim do segundo. */
  const SOBE = 0.17, FUNDO = 0.5, DESCE = 0.83, macio = (k) => Math.sin(Math.min(1, k) * Math.PI);
  const pulo1 = (q) => vai(q, SOBE, FUNDO) * 0.82, pulo2 = (q) => entre(0.168, 1, vai(q, FUNDO, DESCE)), TOCA = entre(SOBE, FUNDO, 0.76 / 0.82);
  /** O Gomo recebe o Broto: do toque até ele assentar de novo. */
  const molejo = (q) => (q < TOCA ? 0 : q < FUNDO ? 0.168 * vai(q, TOCA, FUNDO) : pulo2(q));
  function travessia(p, c, de, ate, q, l, passada) {
    const g = casaDe('gomo', estreita()), d = Math.min(g.h * 1.4, Math.abs(g.x - de), Math.abs(ate - g.x)), a = g.x - l * d, b = g.x + l * d, alto = g.h, k = molejo(q);
    const anda = (x0, x1, u) => { const n = Math.max(1, Math.round(Math.abs(x1 - x0) / passada)); p.x = entre(x0, x1, u); p.acao = ['andar', (u * n) % 1, { lado: l, passo: Math.abs(x1 - x0) / n / (c.h / 2) }]; };
    if (q < SOBE) anda(de, a, vai(q, 0, SOBE));
    else if (q >= DESCE) anda(b, ate, vai(q, DESCE, 1));
    else {
      const j = trajeto(q < FUNDO ? pulo1(q) : pulo2(q)), afunda = k > 0 && k < 0.24 ? 0.05 * macio(k / 0.24) : 0;
      p.x = q < FUNDO ? entre(a, g.x, j.x) : entre(g.x, b, j.x);
      p.chao = c.chao - alto * (q < FUNDO ? j.x : 1 - j.x) * (1 - afunda) - g.h * 0.62 * j.y;
      p.acao = ['saltar', q < FUNDO ? pulo1(q) : pulo2(q), { lado: l }];
    }
  }
  /** O que cada um faz nesta hora: o lugar, a ação e quanto dela já passou. A mesma hora dá sempre o mesmo desenho. */
  function servico(a, t) {
    const { n, u } = voltaEm(t), em = estreita(), c = a.casa, fim = t >= DITA, p = { x: c.x, chao: c.chao, h: c.h, acao: null }, v = Math.max(0, n);
    if (a.q === 'broto') {
      const x1 = ENTREGA[+em] * W, passo = a.passada || c.h;
      if (n < 0 || fim) return p;
      if (u >= 0.16 && u < 0.42) travessia(p, c, c.x, x1, vai(u, 0.16, 0.42), 1, passo);
      else if (u >= 0.55 && u < 0.9) travessia(p, c, x1, c.x, vai(u, 0.55, 0.9), -1, passo);
      else {
        p.x = u >= 0.42 && u < 0.55 ? x1 : c.x;
        p.acao = u < 0.16 ? ['pegar', vai(u, 0.03, 0.16), { peso: 0.3, lado: 1 }] : u < 0.49 ? ['largar', vai(u, 0.42, 0.49), { peso: 0.3, lado: 1 }] : u < 0.55 ? ['virar', vai(u, 0.49, 0.55), { lado: -1 }] : ['virar', vai(u, 0.9, 1), { lado: 1 }];
      }
    } else if (a.q === 'gomo') {
      if (n < 0 || fim) return p;
      const k = molejo(u < 0.5 ? vai(u, 0.16, 0.42) : vai(u, 0.55, 0.9));
      if (k > 0 && k < 1) p.acao = ['saltar', k, { cara: 'calmo', forca: 0.5 }];
    } else if (a.q === 'pilha') {
      if (fim) { const k = vai(t, DITA + 0.04, DITA + 0.3); if (k < 1) p.acao = ['surgir', k, { cara: 'feliz' }]; return p; }
      if (n >= 0) p.acao = ['tirar', vai(u, 0.34, 0.52), { de: 3 - n, para: 2 - n, lado: -1 }];
    } else if (a.q === 'astro') { if (n >= 0 && u > 0.5 && u < 0.82) p.acao = ['multiplicar', vai(u, 0.5, 0.82), { cara: 'feliz' }]; }
    else if (a.q === 'mais') { if (n >= 0 && !fim && u > 0.76) p.acao = ['juntar', vai(u, 0.76, 1), { cara: 'feliz' }]; }
    else if (a.q === 'balao') { if (fim) p.acao = ['falar', vai(t, DITA + 0.12, PAROU), { cara: 'feliz' }]; }
    else if (a.q === 'zero') { const k = n >= 0 && !fim ? vai(u, 0, 0.17) : 0; if (k > 0 && k < 1) { p.acao = ['saltar', k, { cara: 'feliz' }]; p.chao -= c.h * 0.42 * trajeto(k).y; } }
    else if (a.q === 'degrau') { const k = n >= 0 && !fim ? vai(u, 0.1, 0.24) : 0; if (k > 0 && k < 1) { p.acao = ['pousar', k, { forca: 0.9 }]; } }
    else if (a.q === 'seta') {
      const i = passoEm(t), y = PASSOS[Math.max(0, i)][0], antes = PASSOS[Math.max(0, i - 1)][0], de = n < 0 ? RODA + i * 0.075 : fim ? DITA : VOLTAS[n][0] + [0, 0.15, 0.44][(i - 3) % 3] * VOLTAS[n][1], k = mole(vai(t, de, de + (n < 0 ? 0.06 : 0.09)));
      p.chao = cy0 + (entre(antes, y, k) + 0.92) * lh; p.acao = ['apontar', vai(t, RODA - 0.02, RODA + 0.06), { angulo: em ? 180 : 0 }];
      p.x += (em ? -1 : 1) * c.h * 0.16 * Math.sin(vai(t, de + 0.05, de + 0.14) * Math.PI);
    } else { const k = vai(t, RODA - 0.0, RODA + 0.2); if (k < 1) p.acao = ['abrir', arco(k), { folhas: k < 0.45 ? 1 : 0 }]; }
    return p;
  }
  let emJogo = null; // o número que está no ar, para quem está no chão olhar para ele
  function fichas(t) {
    const no = t >= RODA && t < PAROU && !calmo && motorPronto;
    risca.style.opacity = calmo ? 0 : suave(OUTROS + 0.1, OUTROS + 0.4, t) * (1 - suave(PAROU - 0.05, PAROU + 0.05, t)); risca.style.scale = `${suave(OUTROS + 0.1, OUTROS + 0.75, t)} 1`;
    emJogo = null;
    if (!no) { for (const e of [fNota, fPeso, fProduto, fSoma, fVez]) porFicha(e, e.txt ?? '', null); return; }
    const { n, u } = voltaEm(t), v = Math.max(0, n), fim = t >= DITA, [broto, astro, zero, mais, , , pilha, balao] = TURMA, tb = fs * 0.95;
    const noCodigo = (y, txt, i = 0) => { let x = -1; for (let j = 0; j <= i; j++) x = codigo[y].indexOf(txt[j], x + 1); return { x: cx0 + (x + txt[i].length / 2) * fs * 0.6, y: cy0 + (y + 0.5) * lh }; };
    // ao lado da mão, sem encostar no corpo; no celular, onde eles ficam juntos, por cima dos vizinhos
    const perto = (a, lado, q = 1.25) => { const m = apoioDe(a)[lado], l = lado === 'direita' ? 1 : -1; const cima = estreita() || a === astro; return { x: m.x + l * tb * (cima ? 0.3 : q), y: cima ? a.casa.chao - a.casa.h * 1.42 : m.y }; }; // o Broto ainda está ao lado do Astro: ali os números ficam por cima
    const embaixo = cy0 + (codigo.length + 0.9) * lh; // onde nasce o número que não tem por onde passar ao lado do programa: assim ele não cruza as linhas
    // a nota sai da lista para o lado, desce entre o título e o programa e chega na cabeça do Broto (no celular ela nasce embaixo do programa), atravessa com ele e vai para a mão do Astro
    if (n >= 0 && !fim && u < 0.7) {
      const cabeca = apoioDe(broto).topo, mao = perto(astro, 'esquerda');
      const nota = { x: cabeca.x, y: Math.min(cabeca.y, broto.s.y - broto.casa.h * (0.52 + 0.38 * mole(vai(u, 0.13, 0.17) - vai(u, 0.41, 0.44)))) - tb };
      const l = noCodigo(1, notas, n), vao = cx0 - fs * 2, p = u < 0.13 ? estreita() ? { x: nota.x, y: entre(embaixo, nota.y, vai(u, 0.045, 0.13) ** 1.6) } : { x: entre(entre(l.x, vao, mole(vai(u, 0, 0.05))), nota.x, mole(vai(u, 0.075, 0.13))), y: entre(l.y, nota.y, vai(u, 0.035, 0.13) ** 1.5) } : u < 0.44 ? nota : voa(nota, mao, mole(vai(u, 0.44, 0.56)), lh * 0.9);
      porFicha(fNota, notas[n], p, u > 0.58 ? 1 - vai(u, 0.6, 0.69) : estreita() ? vai(u, 0, 0.045) : 1); emJogo = p;
    } else porFicha(fNota, '', null);
    // o peso sai da Pilha e vai para a outra mão
    if (n >= 0 && !fim && u > 0.36 && u < 0.7) {
      const topo = apoioDe(pilha).topo, mao = perto(astro, 'direita', 0.75), p = voa({ x: topo.x, y: topo.y - tb * 0.4 }, mao, mole(vai(u, 0.41, 0.56)), lh * 0.9);
      porFicha(fPeso, pesos[n], p, Math.min(vai(u, 0.36, 0.42), 1 - vai(u, 0.6, 0.69)));
    } else porFicha(fPeso, '', null);
    // o produto sai do alto do Astro para a mão do Mais
    const BATEU = 0.5 + 0.32 * 0.78, JUNTOU = 0.76 + 0.24 * 0.6;
    if (n >= 0 && !fim && u > BATEU && u < JUNTOU) {
      const ta = apoioDe(astro).topo, mao = perto(mais, 'esquerda'), p = voa({ x: ta.x, y: ta.y - tb }, mao, mole(vai(u, BATEU + 0.015, 0.835)), lh * 1.5);
      porFicha(fProduto, produtos[n], p, entre(0.5, 1, vai(u, BATEU, BATEU + 0.03))); emJogo = p;
    } else porFicha(fProduto, '', null);
    // a soma nasce na linha dela, fica em cima do Mais e no fim vai para o Balão
    {
      const am = apoioDe(mais), casa = { x: mais.casa.x, y: mais.casa.chao - mais.casa.h * 1.02 - tb }, mao = perto(mais, 'direita'), junto = { x: am.topo.x, y: am.topo.y - tb };
      let p = casa, z = 1, txt = n < 0 ? '0.0' : u < JUNTOU ? (n ? soma[n - 1] : '0.0') : soma[n];
      if (n < 0) { const k = vai(t, RODA + 0.15, VOLTAS[0][0]); p = { x: casa.x, y: entre(embaixo, casa.y, vai(k, 0.3, 1) ** 1.6) }; z = vai(k, 0, 0.3); }
      else if (fim) { const k = vai(t, DITA, DITA + 0.14); p = voa(casa, { x: balao.casa.x, y: balao.casa.chao - balao.casa.h * 1.25 }, mole(k), lh * 0.6); z = 1 - vai(k, 0.6, 1); }
      else if (u > 0.76) p = u < JUNTOU ? voa(casa, mao, mole(vai(u, 0.76, 0.825)), 0) : voa(junto, casa, vai(u, JUNTOU + 0.06, 1), 0);
      if (u >= JUNTOU && !fim) z = 1 + 0.45 * Math.sin(vai(u, JUNTOU, JUNTOU + 0.06) * Math.PI);
      porFicha(fSoma, txt, p, z); if (n < 0 || fim || u > JUNTOU) emJogo = p;
    }
    const zc = zero.casa, kz = fim || n < 0 ? 1 : vai(u, 0.04, 0.12);
    porFicha(fVez, n < 0 ? '' : `${v}`, n < 0 ? null : { x: zc.x + zc.h * 0.95, y: zc.chao - zc.h * 0.44 - lh * 0.3 * Math.sin(kz * Math.PI) }, 1.1);
  }

  /* ---- onde cada um deve estar */
  const altura = (a) => a.f.alto - a.f.chao;
  const lugar = (col, linha) => [cx0 + col * fs * 0.6, cy0 + linha * lh];
  function medir() {
    W = quadra.clientWidth; H = quadra.clientHeight;
    const em = estreita(), lado = parseFloat(getComputedStyle($('.topo')).paddingLeft);
    fs = em ? Math.min((W - 2 * lado) / 26, H * 0.0205) : Math.min(W * 0.0172, H * 0.0285);
    lh = fs * (em ? 2.45 : 1.95);
    cx0 = em ? lado - fs * 0.2 : W * 0.4; cy0 = em ? H * 0.275 : Math.max(H * 0.2, (H - codigo.length * lh) * 0.42);
    z0 = (em ? W * 0.5 : W * 0.4) / (fs * 0.6 * 3); // na abertura, cabem uns poucos números na janela
    bloco.style.cssText = `left:${cx0}px;top:${cy0}px;--mf:${fs}px;--ml:${lh}px`; turma.style.setProperty("--mfx", `${fs}px`);
    const p = ponteiro.style; p.left = `${fs * 0.6 * (em ? 20 : 41)}px`; p.top = `${-lh * (em ? 0.2 : 0.7)}px`;
    for (const a of TURMA) {
      const base = a.el ? (() => { const l = lugarEm2(a.el); return { x: l.x, y: l.y, u: l.w / 24 }; })() : { x: cx0 + a.x * fs * 0.6, y: cy0 + a.y * lh + (lh - fs * 1.32) / 2 + fs * 1.02, u: fs / 1000 };
      a.origem = { x: base.x + a.forma.cx * base.u, y: base.y + a.forma.cy * base.u, e: a.forma.u * base.u };
      if (!motorPronto) continue;
      const b = (a.casa = casaDe(a.q, em)), hb = b.h;
      a.banco2 = { x: b.x, y: b.chao - hb / 2, e: hb / altura(a) };
      // o escolhido fica no meio do grupo, no lugar do Broto
      const g = a === escolhido ? TURMA[0] : a === TURMA[0] ? escolhido : a, [gx, chao, gh, gz] = em ? g.grupoCel : [g.grupo[0], 1.035, g.grupo[1], g.grupo[2]], hg = gh * H;
      a.grupo2 = { x: gx * W, y: H * chao - hg / 2, e: hg / altura(a), z: gz };
      a.C = Math.ceil(Math.max(a.banco2.e, a.grupo2.e, ((a === TURMA[0] ? 0.42 : 0.2) * H) / altura(a)) * 5.2);
      a.modo = null;
    }
    risca.style.top = `${chaoDaCena()}px`;
    if (motorPronto) fila(TURMA.filter((a) => a !== escolhido));
  }
  // svg não tem offsetLeft: o lugar dele sai do elemento html em volta
  const lugarEm2 = (svg) => { const r = svg.getBoundingClientRect(), b = bloco.getBoundingClientRect(), k = b.width / bloco.offsetWidth || 1; return { x: cx0 + (r.left - b.left) / k, y: cy0 + (r.top - b.top) / k, w: r.width / k }; };
  function fila(fora) {
    const em = estreita();
    fora.forEach((a, i) => {
      a.vaga = i;
      const linha2 = em && i > 4, n = em ? (linha2 ? 4 : 5) : 9, j = linha2 ? i - 5 : i, h = em ? W * 0.155 : H * 0.17;
      a.fila = { x: em ? W * ((j + 0.5 + (linha2 ? 0.5 : 0)) / 5) : W * (0.5 + ((j - (n - 1) / 2) / n) * 0.92), y: em ? H * (linha2 ? 0.945 : 0.845) : H * (Math.abs(j - 4) < 2 ? 1 : 0.955 + Math.abs(j - 4) * 0.004), e: h / altura(a) };
    });
  }
  const camera = (t) => {
    const o = TURMA[0].origem, k = calmo ? +(t > SAI) : suave(SAI, OUTROS - 0.05, t), z = z0 ** (1 - k), l = k === 1 ? 1 : (z - z0) / (1 - z0), some = suave(PAROU - 0.04, PAROU + 0.08, t);
    const x0 = W * 0.5 - o.x * z0, y0 = H * (estreita() ? 0.5 : 0.53) - o.y * z0, solta = calmo ? 0 : k * (1 - some);
    return { z, x: entre(x0, 0, l) - rato.x * 7 * solta * +(k < 1), y: entre(y0, 0, l) - rato.y * 5 * solta * +(k < 1), some };
  };
  const pela = (c, p) => ({ x: p.x * c.z + c.x, y: p.y * c.z + c.y, e: p.e * c.z });
  const meio = (a, b, k) => ({ x: entre(a.x, b.x, k), y: entre(a.y, b.y, k), e: a.e * (b.e / a.e) ** k });
  /* ---- como cada um sai do código: o caminho, o giro e o tamanho, de u = 0 a 1 */
  const VOLTA_INTEIRA = Math.PI * 2, arco = (u) => 4 * u * (1 - u), solta = (a, u, letra, fim, k) => (a.n || a.q === 'pasta' ? entre(entre(letra.e, Math.min(letra.e, lh * 0.75), suave(0, 0.25, u)), fim.e, suave(0.4, 1, u)) : letra.e * (fim.e / letra.e) ** k);
  const SAIDAS = {
    // o asterisco sai girando e desacelera até parar em pé
    gira: (u, l, f, a) => { const k = suave(0, 1, u); return { x: entre(l.x, f.x, k), y: entre(l.y, f.y, k) - arco(u) * H * 0.17, e: solta(a, u, l, f, k) * (1 + arco(u) * 0.25), r: -VOLTA_INTEIRA * (1 - u) ** 2 }; },
    // o zero sobe, cai com peso e quica uma vez
    quica: (u, l, f, a) => { const k = suave(0, 0.7, u), q = u < 0.7 ? arco(u / 0.7) * H * 0.2 : arco((u - 0.7) / 0.3) * H * 0.045; return { x: entre(l.x, f.x, suave(0, 0.95, u)), y: entre(l.y, f.y, k) - q, e: solta(a, u, l, f, suave(0, 0.6, u)), r: 0.35 * Math.sin(u * Math.PI * 2) * (1 - u) }; },
    // o sinal de soma vai tombando de quarto em quarto de volta
    tomba: (u, l, f, a) => { const n = 4, q = u * n, i = Math.min(n - 1, Math.floor(q)), v = suave(0.15, 0.95, q - i), k = (i + v) / n; return { x: entre(l.x, f.x, k), y: entre(l.y, f.y, k) - Math.sin(v * Math.PI) * H * 0.035, e: solta(a, u, l, f, k), r: -(VOLTA_INTEIRA / 4) * (n - i - v) }; },
    // o gomo vai em dois pulos moles
    pula2: (u, l, f, a) => { const k = suave(0, 1, u), h = u < 0.55 ? arco(u / 0.55) * 0.13 : arco((u - 0.55) / 0.45) * 0.07; return { x: entre(l.x, f.x, u), y: entre(l.y, f.y, k) - h * H, e: solta(a, u, l, f, k), r: Math.sin(u * 9) * 0.14 * (1 - u) }; },
    // o degrau desce como quem usa uma escada: um passo para o lado, um para baixo
    desce: (u, l, f, a) => { const n = 3, q = u * n, i = Math.min(n - 1, Math.floor(q)), v = q - i; return { x: entre(l.x, f.x, (i + suave(0, 0.5, v)) / n), y: entre(l.y, f.y, (i + suave(0.45, 0.9, v) ** 1.6) / n) - Math.sin(Math.min(1, v * 2) * Math.PI) * H * 0.02, e: solta(a, u, l, f, u), r: 0 }; },
    // a pilha pesa: sobe pouco e cai de uma vez
    cai: (u, l, f, a) => { const k = suave(0, 0.32, u) * 0.12 + Math.max(0, (u - 0.32) / 0.68) ** 2.4 * 0.88; return { x: entre(l.x, f.x, suave(0.1, 0.95, u)), y: entre(l.y, f.y, k) - arco(Math.min(1, u / 0.7)) * H * 0.07, e: solta(a, u, l, f, k), r: (f.x > l.x ? 0.22 : -0.22) * Math.sin(u * Math.PI) }; },
    // a pasta passa por cima do programa até a margem e só então cai
    contorna: (u, l, f, a) => { const k = Math.max(0, (u - 0.36) / 0.64) ** 2.2; return { x: entre(l.x, f.x, suave(0, 0.62, u)), y: entre(l.y, f.y, k) - Math.sin(Math.min(1, u / 0.62) * Math.PI) * H * (estreita() ? 0.027 : 0.07), e: solta(a, u, l, f, k), r: 0.2 * Math.sin(u * Math.PI) }; },
    // o balão enche de ar e vai balançando, sem pressa
    flutua: (u, l, f, a) => { const k = suave(0, 1, u); return { x: entre(l.x, f.x, k) + Math.sin(u * 8) * W * 0.018 * (1 - u), y: entre(l.y, f.y, suave(0, 0.42, u)) - arco(u) * H * 0.012, e: solta(a, u, l, f, k) * (1 + arco(suave(0.35, 1, u)) * 0.16), r: Math.sin(u * 8 + 0.8) * 0.16 * (1 - u) }; },
    // a seta dispara em linha reta e passa um pouco do lugar
    dispara: (u, l, f, a) => { const k = 1 - (1 - u) ** 3.4 + Math.sin(Math.min(1, u * 1.15) * Math.PI) * 0.09; return { x: entre(l.x, f.x, k), y: entre(l.y, f.y, k), e: solta(a, u, l, f, Math.min(1, k)), r: Math.sin(u * 16) * 0.1 * (1 - u) }; },
  };
  function destino(a, t, c) {
    const sentado = { x: a.banco2.x, y: a.banco2.y, e: a.banco2.e };
    if (t < PAROU) {
      const letra = pela(c, a.origem);
      if (t < a.nasce) return { ...letra, preso: true };
      if (a === TURMA[0]) {
        const cheio = { x: W * 0.5, y: H * (estreita() ? 0.64 : 0.74), e: ((estreita() ? 0.25 : 0.4) * H) / altura(a) }, k = suave(SAI + 0.1, OUTROS, t);
        const p = meio(meio(letra, cheio, suave(NASCE, NASCE + 0.3, t)), sentado, k);
        p.y -= Math.sin(Math.PI * k) * H * 0.1; p.r = -Math.sin(Math.PI * k) * 0.22; return p;
      }
      const p = SAIDAS[a.sai](Math.min(1, (t - a.nasce) / a.dura), letra, sentado, a);
      return p;
    }
    const em = estreita(), h = altura(a), dele = a === escolhido;
    const centro = { x: W * 0.5, y: H * (em ? 0.385 : 0.46), e: ((em ? 0.22 : 0.33) * H) / h };
    const k = suave(PAROU + 0.05, PAROU + 0.38, t);
    let p = meio(sentado, dele ? centro : a.fila, k);
    if (t > ENTRA) {
      const j = suave(ENTRA, CONTA, t), rosto = { x: W * 0.5, y: H * (em ? 0.28 : 0.28), e: (em ? Math.min(H * 0.24, W * 0.5) : H * 0.42) };
      // o escolhido recua, junta força e vem para a frente; a cor dele empurra os outros para fora
      if (dele) { p = meio(p, rosto, j); p.e *= 1 - 0.16 * Math.sin(Math.PI * Math.min(1, j / 0.3)) * +(j < 0.3); }
      else {
        const dx = p.x - escolhido.s.x, dy = p.y - escolhido.s.y, longe = Math.hypot(dx, dy) || 1, v = suave(0, 1, (raioDaCor - longe * 0.8) / (H * 0.5));
        p = { ...p, x: p.x + (dx / longe) * v * W * 0.35, y: p.y + v * H * 0.6, r: Math.sign(dx) * v * 1.1 };
      }
    }
    if (t > VOLTA) p = meio(p, a.grupo2, suave(VOLTA + (dele ? 0 : 0.06 + a.grupo[0] * 0.16), VOLTA + (dele ? 0.4 : 0.36 + a.grupo[0] * 0.16), t));
    return p;
  }
  /* ---- o que cada um faz e para onde olha */
  // [nome do momento, humor que fica, gesto que toca uma vez na entrada]
  function papelDe(a, t) {
    const dele = a === escolhido;
    if (t < a.nasce) return ['letra', 'parado'];
    if (t < a.nasce + (a.dura ?? 0.2)) return ['sai', 'curioso', a === TURMA[0] ? 'acorda' : 'surpreso'];
    if (t < RODA) return ['chega', 'parado', a === TURMA[0] ? null : 'cumprimenta'];
    if (t < PAROU) return ['roda', 'ouvindo'];
    if (t > VOLTA) return t < VOLTA + 0.4 ? ['volta', 'parado', dele ? null : 'surpreso'] : ['fim', 'parado', 'comemora'];
    if (!dele) return t < NOME + 0.9 + ((a.vaga ?? 0) % 5) * 0.03 ? ['olha', 'curioso'] : ['gostou', 'ouvindo', 'pulo'];
    if (t < NOME + 0.35) return ['vem', 'parado', 'surpreso'];
    if (t < NOME + 0.86) return ['ouve', 'curioso'];
    if (t < CONTA) return ['nome', 'parado', 'cumprimenta'];
    if (t < CONTA + 0.86) return ['explica', 'falando'];
    if (t < ERRO + 0.04) return ['certo', 'falando', 'aceno'];
    if (t < ARRUMA + 0.05) return ['erro', 'preocupado'];
    return ['arrumou', 'falando', 'aceno']; // aqui o rosto enche a janela: num gesto que vira ou levanta muito a cabeça, os olhos sairiam dela
  }
  function reger(a, t, agora) {
    const [nome, humor, gesto] = papelDe(a, t);
    if (nome !== a.papel) {
      a.papel = nome;
      a.m.humor(humor);
      if (gesto) a.m.gesto(gesto);
    }
    if (a !== escolhido || t < CONTA || t > VOLTA || falando) return;
    const d = t < CONTA + 0.66 ? 0 : t < ERRO ? 1 : t < ARRUMA + 0.1 ? 2 : 3;
    if (d !== a.dito) { a.dito = d; a.fala = agora + 1500; } // os olhos acompanham a frase nova, como quem fala
    const q = agora / 1000, som = agora < a.fala ? Math.max(0, Math.sin(q * 15) * Math.sin(q * 4.3 + d)) * 0.24 : 0;
    a.m.falar(som, som > 0.17);
  }
  const meioDe = (el) => { const r = el.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; };
  function mira(a, t, agora) {
    if (a === TURMA[0] && t < SAI) { const v = (t - NASCE) / (SAI - NASCE); return v < 0.42 ? [a.s.x, a.s.y] : v < 0.62 ? [a.s.x - W * 0.4, a.s.y] : v < 0.82 ? [a.s.x + W * 0.4, a.s.y] : [a.s.x, a.s.y]; }
    if (t > CONTA && t < VOLTA && a === escolhido) return meioDe(t > ERRO ? $('.masc-troca', linhaLaco) : t < CONTA + 0.3 ? linhaConta : t < CONTA + 0.6 ? (t < CONTA + 0.4 ? pNota : pPeso) : t < CONTA + 0.86 ? pSoma : pNova);
    if (agora - ratoEm < 1400) return [rx, ry];
    const n = passoEm(t);
    if (n >= 0 && emJogo && POSTO[a.q]) return [emJogo.x, emJogo.y];
    if (n >= 0) return lugar(codigo[PASSOS[n][0]].length * 0.55, PASSOS[n][0] + 0.5);
    if (t > PAROU && t < ENTRA) return a === escolhido ? (t > NOME + 0.35 && t < NOME + 0.86 ? meioDe(campo) : null) : [escolhido.s.x, escolhido.s.y];
    return null;
  }

  /* ---- desenhar */
  function vestir(a, inteiro) {
    if (a.modo === inteiro) return;
    a.modo = inteiro;
    const w = inteiro ? W : a.C, h = inteiro ? H : a.C;
    a.cv.style.width = `${w}px`; a.cv.style.height = `${h}px`;
    a.w = w; a.h = h;
  }
  function por(a, opaco) {
    const { x, y, e, am } = a.s, inteiro = a === escolhido && tl.time() >= PAROU;
    const mudou = a.modo !== inteiro;
    vestir(a, inteiro);
    // o motor desenha já no tamanho certo, e a página só leva o desenho para o lugar
    a.m.op.folga = inteiro && H / (2.1 * e) <= 1.2 ? Math.min(H / 2.1, W / 2.2) / e : a.h / (2.1 * e);
    if (calmo && (mudou || a.ultimo !== e)) a.m.posar(a.m.expressao); else if (mudou) a.m.desenhar();
    a.ultimo = e;
    a.cv.style.transform = `translate(${pixel(x - a.w / 2)}px,${pixel(y - a.h / 2)}px) rotate(${a.s.r.toFixed(4)}rad) scale(${(1 + am).toFixed(4)},${(1 - am).toFixed(4)})`;
    if (a.op !== opaco) { a.op = opaco; a.cv.style.opacity = opaco; a.cv.style.visibility = opaco ? 'visible' : 'hidden'; }
    const r = e * 1.7;
    a.el2.style.transform = `translate(${(x - r / 2).toFixed(1)}px,${(y - r / 2).toFixed(1)}px)`; a.el2.style.width = a.el2.style.height = `${r.toFixed(1)}px`;
  }
  // com menos movimento, cada parte da cena é uma pose parada, e só o texto e a linha acesa mudam
  const pose = (t) => (t < NASCE ? 0 : t < SAI ? SAI - 0.05 : t < RODA ? RODA - 0.01 : t < PAROU ? t : t < ENTRA ? ENTRA - 0.05 : t < VOLTA ? Math.max(t, CONTA) : tl.duration());
  /* ---- a cor sai com o contorno do mascote e vai arredondando, com a beira mole, até cobrir a janela */
  let raioDaCor = 0, pintado = false;
  function pintar(k, s, seg) {
    const raio = (raioDaCor = k <= 0 ? 0 : entre(s.e * 0.6, Math.hypot(Math.max(s.x, W - s.x), Math.max(s.y, H - s.y)) * 1.12, k ** 1.7));
    if (!raio && !pintado) return;
    const d = Math.min(devicePixelRatio || 1, 2), w = Math.round(W * d), h = Math.round(H * d), cor = escolhido.f.cor;
    if (mancha.width !== w || mancha.height !== h) { mancha.width = w; mancha.height = h; }
    pintado = raio > 0;
    if (k >= 1) { tinteiro.fillStyle = cor; tinteiro.fillRect(0, 0, w, h); return; }
    tinteiro.clearRect(0, 0, w, h);
    if (!raio) return;
    const ps = escolhido.f.pontos, n = ps.length, redondo = suave(0.15, 0.75, k), mole = 0.05 * (1 - k) * suave(0, 0.2, k);
    tinteiro.fillStyle = cor; tinteiro.beginPath();
    for (let i = 0; i < n; i++) {
      const [x, y] = ps[i], g = Math.hypot(x, y) || 1, an = Math.atan2(y, x), v = entre(g, 1, redondo) * (1 + mole * (Math.sin(an * 3 + seg * 7) + Math.sin(an * 5 - seg * 9) * 0.6));
      tinteiro[i ? 'lineTo' : 'moveTo']((s.x + (x / g) * v * raio) * d, (s.y - (y / g) * v * raio) * d);
    }
    tinteiro.closePath(); tinteiro.fill();
  }
  /* ---- quem pesa faz os vizinhos tremerem quando cai */
  function tremer(a, v) {
    for (const o of TURMA) if (o !== a && o.s.solto) { const perto = 1 - Math.hypot(o.s.x - a.s.x, o.s.y - a.s.y) / (W * 0.4); if (perto > 0) { o.s.vy -= Math.min(260, v * 0.16) * perto / o.peso; o.s.da += 0.6 * perto; } }
  }
  /* ---- no fim, um encosta no outro, o outro devolve, e às vezes passa para o terceiro */
  let proximo = 0;
  const esbarra = (a, b, forca) => { const l = Math.sign(b.s.x - a.s.x) || 1; b.s.vx += (l * forca * W * 0.42) / b.peso; b.s.vr += l * 3.2 * forca; b.s.da += 1.4 * forca; b.m.gesto(forca > 0.8 ? 'surpreso' : 'pulo'); };
  function empurrar(agora) {
    if (agora < proximo) return;
    proximo = agora + 1500 + Math.random() * 1300;
    const fila = TURMA.filter((a) => a.s.solto).sort((a, b) => a.s.x - b.s.x), i = Math.floor(Math.random() * (fila.length - 1)), [a, b] = Math.random() < 0.5 ? [fila[i], fila[i + 1]] : [fila[i + 1], fila[i]], l = Math.sign(b.s.x - a.s.x) || 1;
    a.s.vx -= l * W * 0.1; a.s.vr -= l * 1.6; // toma distância
    setTimeout(() => { if (tl.time() < VOLTA + 0.5 || saiu()) return; a.s.vx += (l * W * 0.42) / a.peso; a.s.vr += l * 2.6; }, 170);
    setTimeout(() => { if (tl.time() < VOLTA + 0.5 || saiu()) return; esbarra(a, b, 1); }, 270);
    if (Math.random() < 0.6) setTimeout(() => { if (tl.time() < VOLTA + 0.5 || saiu()) return; esbarra(b, a, 0.7); b.s.vx -= l * W * 0.12; }, 760);
  }
  const saiu = () => quadra.classList.contains('longe');
  let antes = 0, atoAntes = -1, somaDita = '', linhaDita = -1, longe = true;
  function quadro() {
    const fora = quadra.classList.contains('longe');
    if (!pedido) { if (sec.getBoundingClientRect().top < innerHeight * 2.4 && scrollY > innerHeight * 0.4) pedir(); }
    if (fora !== longe) { longe = fora; turma.style.display = fora ? 'none' : ''; if (!fora && motorPronto) medir(); if (fora) calar(); }
    if (fora || !W || sec.classList.contains('sem-turma')) return;
    const agora = performance.now(), dt = Math.min(0.05, (agora - antes) / 1000 || 0.016), t = calmo ? pose(tl.time()) : tl.time(), c = camera(t);
    antes = agora;
    mundo.style.transform = `translate(${c.x.toFixed(2)}px,${c.y.toFixed(2)}px) scale(${c.z.toFixed(4)})`;
    mundo.style.zIndex = c.z < 4 && t < PAROU ? 4 : ''; // enquanto se lê o programa, quem passa voando passa por trás das letras
    mundo.style.opacity = 1 - c.some; mundo.style.visibility = c.some === 1 ? 'hidden' : 'visible';
    bloco.classList.toggle('de-perto', c.z > 3);
    const n = passoEm(t);
    if (n !== linhaDita) {
      linhaDita = n; faixa.style.opacity = n < 0 ? 0 : 1;
      if (n >= 0) { faixa.style.transform = `translateY(${PASSOS[n][0] * lh}px)`; faixa.style.width = `calc(${codigo[PASSOS[n][0]].length}ch + 1.4em)`; }
    }
    const somaAgora = somaEm(t), disse = t >= DITA + (calmo ? 0 : 0.17) && t < PAROU;
    if (somaAgora !== somaDita) { valor.textContent = somaDita = somaAgora; valor.classList.remove('mudou'); void valor.offsetWidth; valor.classList.add('mudou'); }
    if (disse !== dita.disse) { dita.disse = disse; dita.classList.toggle('saiu', disse); }
    nomear();
    const nomeando = t > NOME && t < ENTRA;
    if (nomeando !== turma.nomeando) { turma.nomeando = nomeando; for (const a of TURMA) a.el2.tabIndex = nomeando ? 0 : -1; }
    if (!motorPronto) return;
    bloco.classList.toggle('sem-virgula', t >= NASCE - JUNTA && t < OUTROS);
    aba.style.opacity = t >= TURMA[8].nasce ? 0 : 1; ponteiro.style.opacity = t >= TURMA[9].nasce ? 0 : 1;
    if (turma.dono !== escolhido) { turma.dono = escolhido; fila(TURMA.filter((a) => a !== escolhido)); }
    const ato = [NASCE, SAI, OUTROS, RODA, PAROU, NOME + 0.5, ENTRA, CONTA, ERRO, ARRUMA, VOLTA].findLastIndex((x) => t >= x), trocouAto = ato !== atoAntes;
    atoAntes = ato;
    for (const a of TURMA) {
      const d = destino(a, t, c), s = a.s, nasceu = t >= a.nasce, junta = calmo || nasceu || a.n || a.el ? 0 : suave(a.nasce - JUNTA, a.nasce, t);
      a.m.trocar(nasceu ? a.q : a.letra);
      const faz = !calmo && t >= RODA && t < PAROU ? servico(a, t) : null;
      if (faz?.acao) { a.m.acao(...faz.acao); a.agindo = true; } else if (a.agindo) { a.m.acao(null); a.agindo = false; }
      if (faz) { Object.assign(s, { x: faz.x, y: faz.chao - faz.h / 2, e: faz.h / altura(a), r: 0, vx: 0, vy: 0, ve: 0, vr: 0, am: 0, da: 0, solto: true }); if (a === TURMA[0]) a.passada = a.m.passada; }
      else if (d.preso || calmo || !s.solto) {
        Object.assign(s, { x: d.x, y: d.y, e: d.e, r: 0, vx: 0, vy: 0, ve: 0, vr: 0, am: junta * 0.3, da: 0, solto: !d.preso });
        s.y += junta * a.forma.alt * d.e * 0.3; // abaixa sem sair do chão
        if (junta) s.r = Math.sin(agora / 26) * 0.05 * junta;
      } else {
        const v0 = s.vy, passos = Math.max(1, Math.ceil(dt / 0.008)), q = dt / passos, forca = 230 / a.peso ** 0.5, freio = 21 / a.peso ** 0.4, giro = (d.r ?? 0) + Math.max(-0.2, Math.min(0.2, s.vx / 7000));
        if (Math.abs(giro - s.r) > Math.PI) s.r += Math.sign(giro - s.r) * VOLTA_INTEIRA;
        for (let i = 0; i < passos; i++) {
          s.vx += ((d.x - s.x) * forca - s.vx * freio) * q; s.vy += ((d.y - s.y) * forca - s.vy * freio) * q; s.ve += (Math.log(d.e / s.e) * 210 - s.ve * 20) * q; s.vr += ((giro - s.r) * 300 - s.vr * 22) * q;
          s.x += s.vx * q; s.y += s.vy * q; s.e *= Math.exp(s.ve * q); s.r += s.vr * q;
          s.da += ((-Math.min(0.16, Math.abs(s.vy) / 9000) - s.am) * 340 - s.da * 15) * q; s.am = Math.max(-0.2, Math.min(0.24, s.am + s.da * q)); // estica no caminho e amassa quando chega
        }
        if (v0 > 420 && s.vy < v0 * 0.55) { s.da += 0.95 * Math.min(1.25, a.peso); if (a.peso > 1.2) tremer(a, v0); }
      }
      a.m.op.salto = t < PAROU ? 1 : t > VOLTA + 0.4 ? 0.5 : a !== escolhido || t > VOLTA ? 0.3 : t > ENTRA ? 0.14 : 0.12; // aqui há texto em cima deles
      reger(a, t, agora);
      if (!calmo || trocouAto) {
        const p = mira(a, t, agora);
        if (p) a.m.olhar(Math.max(-0.52, Math.min(0.52, (p[0] - s.x) / (W * (a === escolhido && t > ENTRA ? 0.62 : 0.24)))), Math.max(a === escolhido && t > ENTRA ? -0.3 : -0.42, Math.min(0.7, (s.y - p[1]) / (H * 0.36)))); else if (a.preso) a.m.olhar(); a.preso = !!p;
      }
      // a letra de verdade fica no texto até a hora de nascer; um trecho inteiro acende antes de pular
      por(a, nasceu || junta ? 1 : 0);
      if (a.marca && !a.n && a.junta !== !!junta) { a.junta = !!junta; a.marca.style.color = junta ? 'transparent' : ''; }
      if (a.marca && a.pintou !== nasceu) { a.pintou = nasceu; a.marca.classList.toggle('saiu', nasceu); }
      a.cv.style.zIndex = a === escolhido && t > PAROU ? 6 : nasceu && t < a.nasce + 0.4 ? 5 : t > VOLTA ? a.grupo2.z : a.banco2.e > H * 0.075 ? 4 : 3;
    }
    fichas(t);
    // a cor do escolhido enche a janela, e depois volta para dentro dele
    const k = suave(ENTRA + 0.1, CONTA, t) * (1 - suave(VOLTA, VOLTA + 0.34, t)), s = escolhido.s;
    pintar(k, s, agora / 1000);
    if (!calmo && t > VOLTA + 0.75) empurrar(agora);
    sec.cheia = k > 0.9;
    quadra.classList.toggle('colorida', k > 0);
  }
  gsap.ticker.add(quadro);
  sec.tomDaCena = () => (sec.cheia ? (quadra.style.getPropertyValue('--mt') === '#ffffff' ? 'noite' : 'verde') : 'papel');
  // o ponto verde da página cai em cima da vírgula, e é a cor dele que o Broto usa
  const BATE = NASCE - 0.12;
  alvos.mascotes = () => {
    const t = tl.time();
    if (t >= BATE || !W) return null;
    const v = pela(camera(t), TURMA[0].origem), u = calmo ? 0 : Math.max(0, (t - BATE + 0.3) / 0.3), cima = H * (estreita() ? 0.3 : 0.25);
    return { x: v.x + v.e * 0.2, y: entre(cima, v.y - v.e * 0.7, u * u), d: estreita() ? 16 : 24, cor: VERDE_ESCURO };
  };
  sec.pontoDaCena = () => (motorPronto ? { x: escolhido.s.x, y: escolhido.s.y, d: 14 } : null);
  addEventListener('pointermove', (e) => { if (e.pointerType !== 'touch') { ratoEm = performance.now(); rx = e.clientX; ry = e.clientY; } }, { passive: true });
  ScrollTrigger.addEventListener('refresh', medir);

  function pedir() {
    pedido = true;
    COMPANHIA.motor().then((m) => {
      Mascotes = m;
      for (const a of TURMA) { registrar(a); a.m = Mascotes.criar(a.cv, { quem: a.letra, seguir: false, sombra: false, folga: 1.6 }); }
      for (const a of TURMA) a.marca?.style.setProperty('--d', a.f.cor);
      motorPronto = true; escolher(escolhido); medir();
    }).catch(() => sec.classList.add('sem-turma'));
  }

  /* ---- em voz alta, com a voz do aparelho e só quando a pessoa toca */
  let falando = false, boca = 0;
  const voz = () => speechSynthesis.getVoices().filter((v) => /^pt/i.test(v.lang)).sort((a, b) => /br/i.test(b.lang) - /br/i.test(a.lang))[0];
  const calar = () => { if (falando) speechSynthesis.cancel(); falando = false; clearInterval(boca); ouvir.textContent = 'Ouvir'; };
  if ('speechSynthesis' in window) {
    const ver = () => { ouvir.hidden = !voz(); };
    ver(); speechSynthesis.addEventListener?.('voiceschanged', ver);
    ouvir.addEventListener('click', () => {
      if (falando) { calar(); return; }
      const t = tl.time(), texto = f(t < CONTA + 0.66 ? 'd0' : t < ERRO ? 'd1' : t < ARRUMA + 0.1 ? 'd2' : 'd3').textContent.replace(/(\d)\.(\d)/g, '$1,$2');
      const u = new SpeechSynthesisUtterance(texto); u.voice = voz(); u.lang = u.voice.lang; u.onend = u.onerror = calar;
      speechSynthesis.cancel(); speechSynthesis.speak(u); falando = true; ouvir.textContent = 'Parar';
      boca = setInterval(() => { const s = performance.now() / 1000, a = Math.max(0, Math.sin(s * 9) * Math.sin(s * 3.1)); escolhido.m?.falar(a * 0.27, a > 0.6); }, 60);
    });
  }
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
  /* O Broto leva cada membro da classe na cabeça: pega na linha do código, salta até a parede do diagrama, encosta, e o
     membro entra no lugar dele. No celular o diagrama fica embaixo, e a parede é a da direita. O Degrau sai de `herda`, sobe
     com a linha da herança e senta em cima da caixa. */
  const passo = 0.3, t0 = 0.16, fimDosItens = t0 + passo * itens.length, daFilha = itens.findIndex((it) => it.filha), HERDA = t0 + passo * (daFilha + 0.62);
  const PEGA = 0.24, BATE = 0.5, SOLTA = 0.62, VOLTA = 0.9;
  const tl = linhaDoTempo(sec, () => {
    const i = Math.min(itens.length, Math.max(0, Math.floor((tl.time() - t0) / passo)));
    spans.forEach((s, k) => s.classList.toggle('foi', itens.slice(0, i + 1).some((it) => it.n === k) && tl.time() > t0));
  });
  for (const e of [...itens.flatMap((i) => [i.caixa ?? i.el, i.copia]), seta, ponta]) { e.ini = { o: 0 }; e.style.opacity = 0; }
  itens.forEach((it, i) => {
    const t = t0 + (i + (calmo ? 0 : SOLTA)) * passo;
    mover(tl, it.caixa ?? it.el, it.caixa && !calmo ? t - 0.02 : t, it.caixa ? 0.03 : 0, { o: 1 });
    if (it.filha) mover(tl, seta, t, 0, { o: 1 });
  });
  const chega = (n, z, cy) => () => { const l = lugarEm(spans[n], quadra); return { x: 0.5 * quadra.offsetWidth, y: l.y, z: estreita() ? 1 : z, em: [0.5, estreita() ? l.y / quadra.offsetHeight : cy] }; };
  viagem(sec, tl, [
    [0, 0, chega(2, 1.05, 0.42)],
    [t0 + passo * 2.6, 0.5, chega(9, 1.05, 0.52)],
    [fimDosItens - 0.1, 0.45],
  ]);

  const broto = COMPANHIA.ator(quadra, 'broto', { z: 5 }), degrau = COMPANHIA.ator(quadra, 'degrau', { z: 4 });
  let onde = null;
  gsap.ticker.add(() => {
    const t = tl.time();
    if ($('.quadra', sec).classList.contains('longe')) { broto.por(null); degrau.por(null); onde = null; return; }
    COMPANHIA.motor();
    const cel = estreita(), fs = daLinha(itens[0]).fs, alto = cel ? 38 : Math.min(74, fs * 4), dir = cel ? -1 : 1, larg = quadra.offsetWidth;
    const rua = (n) => { // o fim da linha n, sem encostar nas linhas de cima, que ele cobre com o corpo
      const s = lugarEm(spans[n], quadra);
      let letras = 0;
      for (let k = Math.max(0, n - Math.ceil(alto / s.h)); k <= n; k++) letras = Math.max(letras, linhas[k].length);
      return { x: cel ? larg - alto * 0.56 : Math.min(larg - alto * 0.55, s.x + letras * fs * 0.6 + alto * 0.62), y: s.y + s.h * 0.86 };
    };
    const parede = (it, i) => { const c = lugarEm(i < daFilha ? mae : filha, quadra), d = doDestino(it); return { x: dir > 0 ? c.x - alto * 0.5 : c.x + c.w + alto * 0.5, y: d.y + d.h / 2 + alto * 0.5 }; };
    const c2 = lugarEm(filha, quadra), c1 = lugarEm(mae, quadra), chaoFilha = c2.y + 1, meio = c2.x + c2.w / 2, vao = c2.y - c1.y - c1.h, altoD = Math.min(cel ? 26 : 50, vao * 0.62);
    const poltrona = { x: c2.x + c2.w * (cel ? 0.86 : 0.8), y: chaoFilha }, altoFim = Math.min(alto, vao * 0.9);

    // o Broto e o que ele leva
    const v = (t - t0) / passo, i = Math.min(itens.length - 1, Math.max(0, Math.floor(v))), u = Math.min(1, Math.max(0, v - i)), it = itens[i], acabou = v >= itens.length, ultimo = i === itens.length - 1;
    let p = null, empurra = 0;
    if (calmo) { if (acabou) p = { ...poltrona, h: altoFim, acao: ['sentar', 1, { cara: 'feliz' }] }; }
    else if (acabou) p = { ...poltrona, h: altoFim, acao: ['sentar', vai(t, fimDosItens, fimDosItens + 0.12), { lado: -1, cara: 'feliz' }] };
    else if (t > 0.02) {
      const A = rua(it.n), W = parede(it, i), B = ultimo ? poltrona : rua(itens[i + 1].n);
      if (u < PEGA) p = { ...A, acao: v < 0 ? ['pousar', 1, {}] : ['pegar', u / PEGA, { peso: 0.4 }] };
      else if (u < BATE) { const k = (u - PEGA) / (BATE - PEGA), q = 1 - (1 - k) ** 1.4; p = { x: entre(A.x, W.x, q), y: entre(A.y, W.y, q) - alto * (cel ? 0.5 : 0.9) * arco(k), acao: ['saltar', 0.25 + 0.42 * k, { lado: dir }] }; }
      else if (u < SOLTA) { const k = (u - BATE) / (SOLTA - BATE); empurra = Math.sin(k * Math.PI); p = { x: W.x + dir * alto * 0.05 * empurra, y: W.y, acao: ['empurrar', 0.2 + 0.25 * k, { lado: dir, forca: 0.9 }] }; }
      else if (u < VOLTA) { const k = (u - SOLTA) / (VOLTA - SOLTA); p = { x: entre(W.x, B.x, ultimo && !cel ? k ** 2.4 : k), y: entre(W.y, B.y, ultimo ? 1 - (1 - k) ** 2 : k) - alto * (cel ? 0.6 : 0.8) * arco(k), acao: ['saltar', 0.27 + 0.48 * k, { lado: B.x < W.x ? -1 : 1, cara: 'feliz' }] }; }
      else p = { ...B, acao: ['pousar', ((u - VOLTA) / (1 - VOLTA)) * 0.6, { forca: 0.8 }] };
      p.h = alto * (0.25 + 0.75 * (1 - (1 - vai(t, 0.02, t0)) ** 3));
      if (ultimo) p.h = entre(p.h, altoFim, vai(u, SOLTA, VOLTA));
    }
    const ok = broto.por(p && { x: p.x, chao: p.y, h: p.h, cabe: alto, acao: p.acao });
    onde = ok ? { x: p.x, y: p.y - p.h / 2 } : null;
    broto.olha(!ok ? null : acabou ? mae : u < SOLTA ? it.el : null);
    const topo = ok && !calmo ? broto.apoio().topo : null;
    itens.forEach((o, n) => { // cada membro: na linha, na cabeça dele ou já no diagrama
      const q = v - n;
      if (!topo || q <= 0.02 || q >= SOLTA + (o.caixa ? 0.02 : 0)) { if (o.visto !== 0) o.copia.style.opacity = o.visto = 0; return; }
      const a = daLinha(o), b = doDestino(o), w = o.copia.textContent.length * b.fs * 0.6, sobe = mole(vai(q, 0.04, PEGA - 0.04)), entra = mole(vai(q, BATE - 0.04, SOLTA - 0.01)), z = cel ? 1 : 0.92;
      const cab = { x: Math.min(larg - w * z - 6, topo.x - (w * z) / 2), y: topo.y - b.h * 0.86 };
      const x = entre(entre(a.x, cab.x, sobe), b.x, entra), y = entre(entre(a.y + (a.h - b.h) / 2, cab.y, sobe) - alto * 0.3 * arco(sobe), b.y, entra), e = entre(entre(a.fs / b.fs, z, sobe), 1, entra);
      if (o.fonte !== b.fs) o.copia.style.fontSize = `${(o.fonte = b.fs)}px`;
      o.copia.style.transform = `translate(${x.toFixed(2)}px,${y.toFixed(2)}px) scale(${e.toFixed(4)})`;
      o.copia.style.opacity = o.visto = 1;
    });
    // a caixa sente a batida, e a de cima sente a cabeça do Degrau
    [mae, filha].forEach((c, n) => {
      const minha = (i < daFilha ? 0 : 1) === n, m = minha && !calmo && !acabou && t > t0 ? empurra * alto * 0.07 * dir : 0, s = n === 0 && !calmo ? -Math.sin(vai(t, HERDA + 0.4, HERDA + 0.52) * Math.PI) * 5 : 0;
      const css = m || s ? `translate(${m.toFixed(2)}px,${s.toFixed(2)}px)` : '';
      if (c.dito !== css) c.style.transform = c.dito = css;
    });

    // o Degrau: do `herda` até a caixa, um salto com a linha, e senta
    const T = [0, 0.2, 0.3, 0.44, 0.58, 0.7].map((x) => HERDA + x), h = porSeta(), sl = lugarEm(spans[itens[daFilha].n], quadra), coluna = linhas[itens[daFilha].n].indexOf('herda');
    const de = cel ? { x: meio, y: chaoFilha } : { x: sl.x + (coluna + 2.5) * fs * 0.6, y: sl.y + sl.h * 0.86 }, lado = { x: meio - altoD * 1.15, y: chaoFilha }, sobeAte = Math.max(0, h - 16 - altoD * 0.86);
    let g = null;
    const puxa = calmo ? +(t >= T[1]) : vai(t, T[2] + 0.03, T[3]);
    if (calmo) { if (t >= T[1]) g = { ...lado, h: altoD, acao: ['sentar', 1, { cara: 'feliz' }] }; }
    else if (t >= T[0] && t < T[1]) { const k = vai(t, T[0], T[1]); g = { x: entre(de.x, meio, k), y: entre(de.y, chaoFilha, k) - alto * 0.22 * arco(k), h: altoD * (0.35 + 0.65 * mole(Math.min(1, k * 1.8))), acao: ['saltar', 0.24 + 0.52 * k, { lado: 1 }] }; }
    else if (t >= T[1] && t < T[2]) g = { x: meio, y: chaoFilha, h: altoD, acao: ['pousar', vai(t, T[1], T[2]) * 0.8, {}] };
    else if (t >= T[2] && t < T[3]) { const k = vai(t, T[2], T[3]); g = { x: meio, y: chaoFilha - sobeAte * (1 - (1 - vai(k, 0.24, 1)) ** 2), h: altoD, acao: ['saltar', 0.5 * k, { forca: 1.1 }] }; }
    else if (t >= T[3] && t < T[4]) { const k = vai(t, T[3], T[4]); g = { x: entre(meio, lado.x, k), y: chaoFilha - sobeAte * (1 - k * k), h: altoD, acao: ['saltar', 0.5 + 0.5 * k, { lado: -1, cara: 'feliz' }] }; }
    else if (t >= T[4]) g = { ...lado, h: altoD, acao: ['sentar', vai(t, T[4], T[5]), { lado: 1, cara: 'feliz' }] };
    degrau.por(g && { x: g.x, chao: g.y, h: g.h, cabe: altoD, acao: g.acao });
    haste.style.strokeDashoffset = (h * (1 - puxa)).toFixed(1); ponta.style.opacity = puxa >= 0.97 ? 1 : 0;
    degrau.olha(g && t > T[4] && !acabou ? itens[i].el : null);
  });
  alvos.objetos = () => {
    if (!onde) return null;
    const m = quadra.getBoundingClientRect(), k = m.width / quadra.offsetWidth; // enquanto o Broto está de corpo inteiro na cena, o ponto fica escondido atrás dele
    return { x: m.left + onde.x * k, y: m.top + onde.y * k, d: 0, cor: VERDE_ESCURO };
  };
}

/* ==================================================================== erro
   O Mais fica no lugar do sinal de + e tenta juntar o texto com o número. Puxa os dois e eles escapam; puxa só o número,
   com mais força, e é jogado para trás. Depois faz o que o Gandr sugere: tira a aspa que fechava o texto, abre as chaves,
   salta para o outro lado e empurra `idade` para dentro delas. Tudo sai da hora da cena: rolar para trás desfaz na ordem
   contrária. */
{
  const sec = $('#erro'), quadra = $('.quadra', sec), cx = $('#erro-codigo'), mundo = $('.mundo', sec);
  const [l1, l2] = DADOS.idade.split('\n'), certa = DADOS.idadeCerta.split('\n')[1];
  const m = /^(escreva\()("[^"]*)(")( )(\+)( )(\w+)(\);)$/.exec(l2), c = /^(escreva\()("[^$]*)(\$\{)(\w+)(\})(")(\);)$/.exec(certa);
  const isto = [...DADOS.idadeErro.matchAll(/isto é \w+/g)].map((x) => x[0]); // na ordem em que o Gandr escreve: o da direita, o da esquerda
  const sob = (i) => `<i class="risco"></i><i class="rotulo">${i}</i>`;
  cx.innerHTML = `<div class="erro-linha" data-l="1"><b>1</b>${colorir(l1)}</div><div class="erro-linha" data-l="2"><b>2</b><span class="naco p-chama">${colorir(m[1])}</span><span class="naco p-texto"><span class="s">${m[2]}</span></span><span class="naco p-aspa s">"</span> <span class="mais">+</span> <span class="naco p-numero">${esc(m[7])}</span><span class="naco p-fecha">${esc(m[8])}</span><span class="naco nota p-nota-texto">${esc(m[2])}"${sob(isto[1])}</span><span class="naco nota p-nota-numero">${esc(m[7])}${sob(isto[0])}</span><span class="naco chave p-abre s">${c[3]}</span><span class="naco chave p-fim s">${c[5]}</span></div>`;
  $$('.rotulo, .risco', cx).forEach((e) => { e.style.fontStyle = 'normal'; });
  for (const [n, k] of [['nota-texto', m[1].length], ['nota-numero', l2.lastIndexOf(m[7])], ['abre', m[1].length], ['fim', m[1].length]]) $(`.p-${n}`, cx).style.setProperty('--em', k);
  const pc = Object.fromEntries(['chama', 'texto', 'aspa', 'numero', 'fecha', 'nota-texto', 'nota-numero', 'abre', 'fim'].map((n) => [n, $(`.p-${n}`, cx)])), sinal = $('.mais', cx);
  // as colunas: onde cada pedaço está na linha errada e na linha certa
  const A = { texto: m[1].length, aspa: m[1].length + m[2].length, mais: l2.indexOf('+'), numero: l2.lastIndexOf(m[7]), fecha: l2.length - 2 };
  const C = { abre: certa.indexOf('${'), numero: certa.indexOf('${') + 2, fim: certa.indexOf('}'), aspa: certa.lastIndexOf('"') };
  const p = (n) => $(`[data-erro="${n}"]`, sec);
  p('msg').innerHTML = `${crases(/erro\[E2001\]: (.+)/.exec(DADOS.idadeErro)[1]).replace(/^o/, 'O')}. O programa não foi executado.`;
  p('dica').innerHTML = `Sugestão do Gandr: ${crases(/sugestão: (.+)/.exec(DADOS.idadeErro)[1])}.`;
  p('saida').textContent = DADOS.idadeSaida;

  /* as horas da cena */
  const H = { nasce: 0.58, junta: [0.84, 1.36], puxa: [1.42, 1.86], voa: 1.807, cai: 1.95, cansa: 2.03, levanta: 2.32, pega: [2.34, 2.48], abre: [2.48, 2.66], salta: [2.66, 2.92], empurra: [2.92, 3.24], volta: [3.24, 3.5], pronto: 3.47, senta: [3.72, 3.86] };
  const escapa = H.junta[0] + 0.6 * (H.junta[1] - H.junta[0]);
  const mola = (k, n = 4.4, w = 13) => (k <= 0 || k >= 1 ? 0 : Math.exp(-n * k) * Math.sin(w * k));
  const tl = linhaDoTempo(sec);
  for (const [q, d] of [[escapa + 0.02, 1], [H.levanta, 0]]) tl.to($$('.risco', cx), { scaleX: d, duration: d ? 0.14 : 0.08, stagger: d ? 0.05 : 0, ease: 'power2.out' }, q);
  $$('.rotulo', cx).forEach((e, i) => { e.ini = { o: 0, y: 0 }; e.unidade = 'px'; mover(tl, e, escapa + 0.05 + i * 0.05, 0.12, { o: 1, y: 0 }, { o: 0, y: calmo ? 0 : -8 }); mover(tl, e, H.levanta, 0.06, { o: 0 }); });
  falar(tl, p('msg'), H.voa - 0.06, H.levanta - 0.02);
  falar(tl, p('dica'), H.levanta - 0.02, H.pronto - 0.02);
  falar(tl, p('saida'), H.pronto + 0.01);
  // no celular a câmera chega mais perto da conta, e a linha inteira aparece antes e depois
  const olhar = (coluna, z, cy) => (W) => { const l = lugarEm(cx, mundo), fs = parseFloat(getComputedStyle(cx).fontSize); return estreita() ? { x: l.x + coluna * fs * 0.6, y: l.y + fs * 2.85, z: Math.min(1.5, (W * 0.94) / (fs * 0.6 * 20)), em: [0.5, 0.52] } : { x: l.x, y: l.y + fs * 2.85, z: Math.min(z, (W * 0.975 - l.x) / (fs * 0.6 * (l2.length + 5))), em: [l.x / W, cy] }; }; // com o fim da linha afastado, ela ainda cabe na janela
  viagem(sec, tl, [[0, 0], [0.4, 0.4, olhar(A.mais - 0.6, 1.42, 0.64)], [H.salta[0], 0.2, olhar(A.mais + 2.2, 1.42, 0.64)], [H.pronto - 0.16, 0.36]]);
  alvos.erro = () => {
    const t = tl.time(), r = cx.getBoundingClientRect(), fs = parseFloat(getComputedStyle(cx).fontSize), d = estreita() ? 11 : 16;
    if (t > H.pronto) { const s = p('saida').getBoundingClientRect(); return { x: s.left + Math.min(s.width, p('saida').textContent.length * 0.6 * parseFloat(getComputedStyle(p('saida')).fontSize)) + d * 1.6, y: s.top + s.height / 2, d, cor: VERDE }; }
    if (estreita() && t > 0.44) return null;
    const aperta = t > H.junta[0] && t < H.cai + 0.1 && !calmo; // com a linha puxada não sobra lugar entre o número e ela: o ponto some e volta depois
    return { x: r.left - (estreita() ? 6.5 : 26), y: r.top + r.height * (t < 0.25 ? 0.25 : 0.75), d: aperta ? 0 : estreita() ? 8 : d, cor: VERDE };
  };

  const quem = COMPANHIA.ator(mundo, 'mais', { z: 6 }); // no mesmo plano do código, para a câmera levar os dois; o código fica por cima (z-index 7)
  const poe = (e, x, y = 0, o = 1, r = 0) => { const css = `translate(${x.toFixed(2)}px,${y.toFixed(2)}px)${r ? ` rotate(${r.toFixed(3)}rad)` : ''}`; if (e.dito !== css) e.style.transform = e.dito = css; if (e.opaco !== o) e.style.opacity = e.opaco = o; };
  gsap.ticker.add(() => {
    const t = tl.time();
    if (quadra.classList.contains('longe')) { quem.por(null); return; }
    COMPANHIA.motor();
    const fs = parseFloat(getComputedStyle(cx).fontSize), ch = fs * 0.6, L = lugarEm(cx, mundo), base = (n) => L.y + fs * (1.9 * n + 1.29), col = (n) => L.x + n * ch, alto = fs * 2.2;
    const casa = { x: col(A.mais + 0.5), y: base(1) - fs * 0.16 }, fora = { x: col(A.fecha + 2.9), y: casa.y }, dentro = { x: fora.x + (C.numero - A.numero) * ch, y: casa.y }, banco = { x: col(l1.length) + alto * 0.62, y: base(0) };
    // o que se mexe na linha, em pixels a partir do lugar de cada pedaço na linha errada
    const d = { chama: 0, texto: 0, aspa: [0, 0], numero: 0, fecha: 0, abre: [(C.abre - A.texto) * ch, 0, 0], fim: [0, 0, 0, 0] };
    const pronto = t >= H.pronto - 0.02;
    let pose = null, r = 0, h = alto, x = casa.x, y = casa.y, some = false;

    if (calmo) {
      if (t >= H.nasce) { some = true; if (t >= H.levanta) { x = banco.x; y = banco.y; pose = ['sentar', 1, { cara: 'feliz' }]; } else { y -= fs * 0.1; pose = t < escapa ? ['juntar', 0, {}] : ['cansar', 0, { cara: 'medo' }]; } }
      if (t >= H.levanta) { d.numero = (C.numero - A.numero) * ch; d.aspa = [(C.aspa - A.aspa) * ch, 0]; d.abre[2] = 1; d.fim = [(C.fim - A.texto) * ch, 0, 1, 0]; }
    } else if (t >= H.nasce) {
      some = true;
      const n = vai(t, H.nasce, H.nasce + 0.2);
      h = alto * (n < 1 ? 0.27 + 0.73 * (1 - Math.exp(-5.5 * n) * Math.cos(n * 10)) : 1);
      const quando = (a, b) => t >= a && t < b, passo = ([a, b]) => vai(t, a, b);
      if (t < H.junta[0]) pose = ['pousar', 0.3 + 0.7 * vai(t, H.nasce + 0.04, H.junta[0]), {}];
      else if (quando(H.junta[0], H.puxa[0])) pose = ['juntar', passo(H.junta), { forca: 1 }];
      else if (quando(H.puxa[0], H.voa)) { const k = passo(H.puxa); pose = ['puxar', k, { lado: 1, forca: 1.25 }]; x -= fs * 0.16 * mole(vai(k, 0.2, 0.8)); }
      else if (quando(H.voa, H.cai)) { // solta de uma vez e dá uma volta no ar
        const k = vai(t, H.voa, H.cai); y -= fs * 1.0 * arco(k); x -= fs * 0.16 * (1 - k); r = -Math.PI * 2 * (1 - (1 - k) ** 1.6); pose = ['saltar', 0.26 + 0.48 * k, { cara: 'medo' }];
      } else if (quando(H.cai, H.cansa)) pose = ['pousar', vai(t, H.cai, H.cansa) * 0.7, { forca: 1.2, cara: 'medo' }];
      else if (quando(H.cansa, H.levanta)) { const k = vai(t, H.cansa, H.cansa + 0.16); pose = ['cansar', k, { lado: -1 }]; y -= fs * 0.2 * mole(k); }
      else if (quando(H.levanta, H.abre[0])) pose = ['pegar', vai(t, H.levanta, H.pega[1]), { peso: 0.3 }];
      else if (quando(H.abre[0], H.salta[0])) pose = ['juntar', 0.34 * mole(vai(t, H.abre[0], H.abre[1] - 0.04)), { cara: 'feliz' }];
      else if (quando(H.salta[0], H.empurra[0])) { const k = passo(H.salta), j = trajeto(k); x = entre(casa.x, fora.x, j.x); y = casa.y - fs * 1.15 * j.y; pose = ['saltar', k, { lado: 1 }]; }
      else if (quando(H.empurra[0], H.volta[0])) { const k = passo(H.empurra), f = (mole(vai(k, 0.2, 0.36)) * 0.3 + mole(vai(k, 0.45, 0.6)) * 0.32 + mole(vai(k, 0.69, 0.88)) * 0.38); x = entre(fora.x, dentro.x, f); pose = ['empurrar', k, { lado: -1, forca: 1.1 }]; }
      else if (quando(H.volta[0], H.volta[1])) { const k = passo(H.volta), j = trajeto(k); x = entre(dentro.x, banco.x, j.x); y = entre(dentro.y, banco.y, j.x) - fs * 0.5 * j.y; pose = ['saltar', k, { lado: -1, cara: 'feliz' }]; }
      else { const q = vai(t, H.volta[1] + 0.04, H.senta[0]); x = banco.x; y = banco.y; pose = t < H.senta[0] ? ['saltar', q, { cara: 'feliz', forca: 0.8 }] : ['sentar', passo(H.senta), { lado: 1, cara: 'feliz' }]; if (t < H.senta[0]) y -= fs * 0.42 * trajeto(q).y; }
    }

    if (r) { x -= Math.sin(r) * h / 2; y += (Math.cos(r) - 1) * h / 2; } // gira em volta do meio do corpo
    const ok = some && quem.por({ x, chao: y, h, cabe: alto, r, acao: pose });
    if (!some) quem.por(null);
    sinal.style.opacity = ok ? 0 : 1;
    if (ok && !calmo) {
      const mao = quem.apoio();
      if (t >= H.junta[0] && t < H.puxa[0]) {
        const k = vai(t, ...H.junta), pega = quem.apoio(['juntar', 0.34, { forca: 1 }]);
        if (k > 0.3 && k < 0.6) { d.texto = Math.max(0, mao.esquerda.x - pega.esquerda.x) * 0.86; d.numero = Math.min(0, mao.direita.x - pega.direita.x) * 0.86; }
        else if (k >= 0.6) { const f = vai(k, 0.6, 1), q = mola(f), i = Math.max(0, 1 - f / 0.07) * fs * 0.42; d.texto = i - q * fs * 1.05; d.numero = -i + q * fs * 1.05; }
        d.chama = Math.min(0, d.texto); d.fecha = Math.max(0, d.numero);
      } else if (t >= H.puxa[0] && t < H.levanta) {
        const k = vai(t, ...H.puxa);
        if (t < H.voa) { const f = mole(vai(k, 0.16, 0.28)) * 0.5 - mole(vai(k, 0.28, 0.4)) * 0.22 + mole(vai(k, 0.4, 0.5)) * 0.5 - mole(vai(k, 0.5, 0.63)) * 0.26 + mole(vai(k, 0.63, 0.72)) * 0.6; d.numero = -fs * 0.52 * f + Math.sin(t * 900) * fs * 0.012 * vai(k, 0.6, 0.75); } // três arrancos, cada um um pouco mais longe
        else { const f = vai(t, H.voa, H.voa + 0.3), q = mola(f, 3.6, 15); d.numero = d.fecha = q * fs * 1.7; d.texto = d.chama = -mola(vai(t, H.voa + 0.03, H.voa + 0.3), 4.6, 15) * fs * 0.7; }
      }
      d.aspa[0] = d.texto;
      if (t >= H.pega[0]) { // a aspa vai para a cabeça dele, e fica na linha quando ele salta de volta
        const k = vai(t, H.pega[0] + 0.02, H.pega[1] - 0.02), topo = quem.apoio(t < H.abre[0] ? ['pegar', 1, { peso: 0.3 }] : undefined).topo, cab = [topo.x - col(A.aspa + 0.5), topo.y - (base(1) - fs * 0.38)], s = vai(t, H.volta[0] + 0.05, H.volta[0] + 0.16), fim = (C.aspa - A.aspa) * ch;
        d.aspa = [entre(cab[0] * k * k, fim, mole(s)), entre(cab[1] * (1 - (1 - k) ** 2), 0, s * s)];
      }
      // as chaves saem das mãos dele; a da direita se levanta, `idade` passa por baixo e ela fecha
      const a = vai(t, H.abre[0] + 0.02, H.abre[1] - 0.04), o = mole(vai(a, 0, 0.35)), sai = 1 - (1 - a) ** 3;
      d.abre = [entre(casa.x - col(A.texto + 1), (C.abre - A.texto) * ch, sai), -fs * 0.3 * arco(a), o];
      const sobe = mole(vai(t, H.salta[1] - 0.05, H.empurra[0] + 0.06)), k = vai(t, ...H.empurra), corre = mole(vai(k, 0.3, 0.86)), cai = vai(t, H.volta[0] + 0.03, H.volta[0] + 0.1), alt = sobe * (1 - cai * cai), aberta = A.mais + 0.25;
      d.fim = [entre(casa.x - col(A.texto + 0.5), (entre(aberta, C.fim, corre) - A.texto) * ch, sai), -fs * (0.3 * arco(a) + 0.95 * alt) , o, 0.42 * alt];
      if (t >= H.empurra[0]) { d.numero = Math.max((C.numero - A.numero) * ch, Math.min(0, x - fora.x)); }
      if (t >= H.salta[0]) { const abre = mole(vai(t, H.salta[0] + 0.05, H.salta[1] - 0.06)), junta = vai(t, H.volta[0] + 0.07, H.volta[0] + 0.19); d.fecha = ch * 4.9 * abre * (1 - mole(junta)) - mola(vai(t, H.volta[0] + 0.19, H.volta[0] + 0.33)) * ch * 0.25; }
    }
    if (pronto && !calmo) { d.numero = (C.numero - A.numero) * ch; d.aspa = [(C.aspa - A.aspa) * ch, 0]; d.abre = [(C.abre - A.texto) * ch, 0, 1]; d.fim = [(C.fim - A.texto) * ch, 0, 1, 0]; }
    poe(pc.chama, d.chama); poe(pc.texto, d.texto); poe(pc['nota-texto'], d.texto); poe(pc.aspa, ...d.aspa); poe(pc.numero, d.numero); poe(pc['nota-numero'], d.numero); poe(pc.fecha, d.fecha); poe(pc.abre, ...d.abre); poe(pc.fim, ...d.fim);
    pc.numero.classList.toggle('s', t >= H.volta[0]);
    quem.olha(!ok ? null : t < H.junta[0] ? cx : t < H.cansa ? null : t < H.levanta ? p('msg') : t < H.abre[0] ? pc.aspa : t < H.salta[0] ? pc.abre : t < H.volta[0] ? pc.numero : t < H.pronto ? null : p('saida'));
  });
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
  const naLinha = (y, x, z, cy = 0.56, perto = 1) => (W, A) => { const el = cod.el; if (estreita()) return { x: el.offsetLeft, y: el.offsetTop, z: perto, em: [el.offsetLeft / W, el.offsetTop / A] }; const fs = parseFloat(getComputedStyle(el).fontSize); return { x: el.offsetLeft + x * fs * 0.6, y: el.offsetTop + (y + 0.5) * fs * 1.72, z: estreita() ? 1 : z, em: estreita() ? [(el.offsetLeft + x * fs * 0.6) / W, (el.offsetTop + (y + 0.5) * fs * 1.72) / $('.quadra', sec).clientHeight] : [x ? 0.205 : 0.105, cy] }; };
  viagem(sec, tl, [[0, 0, naLinha(2, 0, 1.3, 0.56, 1.55)], [0.45, 0.55], [1.35, 0.4, naLinha(5, 8, 1.1, 0.66)], [2.3, 0.4, naLinha(5, 8, 1.14, 0.66)], [2.9, 0.6, naLinha(2, 0, 1.24, 0.56, 1.55)]]);
  alvos.volta = () => {
    const t = tl.time(), d = estreita() ? 11 : 15, python = t > 3.15, y = t < 1.15 ? 0 : t < 1.45 ? 1 : t < 1.7 ? 4 : t < 1.9 ? 7 : t < 2.6 ? 4 : t < 3.15 ? 7 : t < 3.75 ? 2 : 4;
    [...antigo.children].forEach((l, i) => l.classList.toggle('viva', i === (python ? NO_PYTHON : IGUAL)[y]));
    const l = cod.linha(y);
    return { ...l, x: estreita() ? l.x : Math.max(26, cod.nums[y].getBoundingClientRect().left - 34), d, cor: VERDE_ESCURO, broto: estreita() ? 0 : 42, olha: { x: l.x + innerWidth * 0.2, y: l.y }, humor: t > 1.9 && t < 2.35 ? 'curioso' : t > 3.4 ? 'parado cumprimenta' : 'parado' };
  };
  /* O Degrau é o recuo: sai do espaço que havia no começo da linha 4, empurra a conta para a direita quando o Java chega, e em
     Python puxa tudo de volta e vira recuo de novo. O Zero é o último algarismo de `0.0`: desce, rola até a linha do laço e
     bate nela na hora em que o `for` vira `foreach`. */
  const mundo = $('.mundo', sec), degrau = COMPANHIA.ator(mundo, 'degrau', { z: 4 }), zero = COMPANHIA.ator(mundo, 'zero', { z: 4 });
  const ponta = (linha) => { let c = 0; for (const { d } of Object.values(cod.pecas)) if (Math.abs(d.pos.y - linha) < 0.45 && +d.style.opacity > 0.4) { const s = [...d.children].find((e) => +e.style.opacity > 0.5) ?? d.children[0]; c = Math.max(c, d.pos.x + s.textContent.length + d.pos.r * recuo); } return c; };
  let recuo = 4;
  gsap.ticker.add(() => {
    const t = tl.time();
    if ($('.quadra', sec).classList.contains('longe')) { degrau.por(null); zero.por(null); return; }
    COMPANHIA.motor();
    const cs = getComputedStyle(cod.el), fs = parseFloat(cs.fontSize), regua = cod.pecas.casca2.d.children[0], ch = regua.offsetWidth / regua.textContent.length, L = lugarEm(cod.el, mundo), base = (y) => L.y + (y * 1.72 + 1.2) * fs, col = (c) => L.x + c * ch;
    recuo = parseFloat(cs.getPropertyValue('--rec')) || 4;
    const c = cod.pecas.c.d.pos, h = fs * 1.56, esq = col(c.x + c.r * recuo), chao = base(c.y);
    let g = null;
    if (calmo) { if (t > 0.9 && t < 3.1) g = { x: esq - h * 0.85, y: chao, acao: ['sentar', 1, { cara: 'feliz' }] }; }
    else if (t < 0.12) g = null;
    else if (t < 0.4) g = { x: esq - h * 0.72, y: chao, acao: ['encaixar', 1 - mole(vai(t, 0.14, 0.38)), {}], h: h * (0.3 + 0.7 * mole(vai(t, 0.12, 0.24))) };
    else if (t < 1.12) { const k = vai(t, 0.42, 1.12); g = { x: esq - h * (0.72 + 0.06 * Math.sin(k * 20)), y: chao, acao: ['empurrar', k, { lado: 1, forca: 1.15 }] }; }
    else if (t < 2.86) { const k = vai(t, 1.14, 1.34); g = { x: esq - h * 0.85, y: chao, acao: t > 1.9 && t < 2.2 ? ['levar', vai(t, 1.92, 2.2), { lado: 1, forca: 0.7 }] : ['sentar', t < 1.9 ? k : 1, { lado: 1, cara: 'feliz' }] }; }
    else if (t < 3.42) { const k = vai(t, 2.86, 3.42); g = { x: esq - h * 0.78, y: chao, acao: ['puxar', k, { lado: 1, forca: 1.1 }] }; }
    else g = { x: esq - h * 0.72, y: chao, acao: ['encaixar', mole(vai(t, 3.46, 3.7)), { cara: 'feliz' }] };
    degrau.por(g && { x: g.x, chao: g.y, h: g.h ?? h, cabe: h, acao: g.acao });
    degrau.olha(t > 1.3 && t < 2.86 ? cod.pecas.para.d : null);

    // o Zero
    const b = cod.pecas.b.d.pos, laco = cod.pecas.para.d.pos.y, hz = fs * 1.9, raio = hz / 2, nasce = { x: col(b.x + b.r * recuo + 9.5), y: base(b.y) }, fim = () => col(ponta(Math.round(laco))) + raio * 1.25;
    let z = null;
    if (calmo) { if (t > 1.9) z = { x: fim(), y: base(laco), h: hz, acao: ['pousar', 1, { cara: 'feliz' }] }; }
    else if (t >= 1.2) {
      const longe = 5.2 * ch, x0 = fim();
      if (t < 1.36) z = { ...nasce, h: hz * (0.42 + 0.2 * mole(vai(t, 1.2, 1.3))), acao: ['pousar', 0.3 + 0.7 * vai(t, 1.2, 1.36), {}] };
      else if (t < 1.56) { const k = vai(t, 1.36, 1.56), j = trajeto(k); z = { x: entre(nasce.x, x0 + longe, j.x), y: entre(nasce.y, base(laco), mole(vai(j.x, 0.3, 1))) - fs * 0.25 * j.y, h: hz * (0.62 + 0.38 * mole(vai(k, 0.62, 1))), acao: ['saltar', k, { lado: 1 }] }; }
      else if (t < 1.96) { const k = vai(t, 1.62, 1.96), q = k * k, x = x0 + longe * (1 - q); z = { x, y: base(laco), h: hz, acao: k > 0 ? ['rolar', q, { lado: -1 }] : ['pousar', vai(t, 1.56, 1.62), {}], gira: longe }; }
      else if (t < 2.2) { const k = vai(t, 1.96, 2.2); z = { x: x0 + ch * 1.1 * arco(Math.min(1, k * 1.2)), y: base(laco) - fs * 0.5 * arco(Math.min(1, k * 1.6)), h: hz, acao: ['levar', k, { lado: -1, forca: 1.2 }] }; }
      else if (t < 2.86 || t > 3.5) z = { x: x0, y: base(laco), h: hz, acao: t > 3.5 && t < 3.8 ? ['saltar', vai(t, 3.5, 3.8), { cara: 'feliz', forca: 0.8 }] : ['pousar', 1, { cara: 'feliz' }] };
      else z = { x: x0, y: base(laco), h: hz, acao: ['rolar', (vai(t, 2.86, 3.5) * -1 + 1) % 1, { lado: -1, cara: 'feliz' }] };
      if (t > 3.5 && t < 3.8) z.y -= fs * 0.8 * trajeto(vai(t, 3.5, 3.8)).y;
    }
    zero.por(z && { x: z.x, chao: z.y, h: z.h, cabe: hz, acao: z.acao });
    zero.olha(z && t > 2.2 && t < 2.86 ? cod.pecas.para.d : null);
  });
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
  const lugar = (i) => { const y = Math.floor(i / g.cols), x = i % g.cols; return { x: g.lado + ((y % 2 ? g.cols - 1 - x : x) + 0.5) * g.c, y: (y + 0.5) * g.c }; }; // uma fileira para lá e a outra para cá, como quem corre por elas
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
    const texto = n.toLocaleString('pt-BR');
    if (num.dito !== texto) { num.dito = texto; num.replaceChildren(texto.slice(0, -1), Object.assign(document.createElement('i'), { textContent: texto.slice(-1) })); }
  }
  const tl = linhaDoTempo(sec, () => g && pintar());
  tl.fromTo(est, { n: 1 }, { n: N, duration: 1.7, ease: 'power2.in' }, 0.15);
  tl.fromTo(est, { k: 0 }, { k: 1, duration: 1.7, ease: 'sine.inOut' }, 0.15);
  ScrollTrigger.addEventListener('refresh', medir);
  medir();
  /* O Gomo atravessa o número a pé: é o VisuAlg rodando o programa uma vez. No mesmo tempo a Seta corre pelas fileiras e acende
     cada ponto: são as 3.410 vezes do Gandr. Quando os dois terminam, o último algarismo abre os olhos com o Gomo em cima. */
  const quadra = $('.quadra', sec), numero = $('.tempo-numero', sec), lente1 = quadra.lente, INI = 0.15, FIM = 1.85;
  const gomo = COMPANHIA.ator(lente1, 'gomo', { z: 5 }), seta = COMPANHIA.ator(lente1, 'seta', { z: 4 }), zero = COMPANHIA.ator(lente1, 'zero', { z: 4 });
  const nome = (t) => { const e = document.createElement('span'); e.className = 'quem-roda'; e.textContent = t; e.setAttribute('aria-hidden', 'true'); lente1.append(e); return e; }, doGomo = nome('VisuAlg'), daSeta = nome('Gandr');
  const poeNome = (e, x, y, o) => { e.style.opacity = o; if (o) e.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px) translate(-50%,-100%)`; };
  gsap.ticker.add(() => {
    const t = tl.time();
    if (quadra.classList.contains('longe')) { gomo.por(null); seta.por(null); zero.por(null); poeNome(doGomo, 0, 0, 0); poeNome(daSeta, 0, 0, 0); return; }
    COMPANHIA.motor();
    const cel = estreita(), l = lugarEm(numero, lente1), fs = parseFloat(getComputedStyle(numero).fontSize), h = Math.min(fs * 0.34, 64) * (cel ? 1.05 : 1), alto = l.y + l.h * 0.055;
    const andou = vai(t, INI, FIM), larg = fs * 2.44, x0 = l.x + larg * 0.07, x1 = l.x + larg * 0.905, chegou = t >= FIM;
    if (!gomo.dentro) gomo.passo = 0;
    const gx = entre(x0, x1, calmo ? 1 : andou), sobe = calmo ? 0 : fs * 0.035 * mole(vai(t, FIM, FIM + 0.12));
    gomo.por({ x: gx, chao: alto - sobe, h, cabe: h, acao: calmo ? ['sentar', 1, {}] : chegou ? ['sentar', vai(t, FIM, FIM + 0.2), { lado: 1, cara: 'calmo' }] : andou > 0 ? ['andar', ((gx - x0) / (gomo.passada || h)) % 1, { lado: 1, pressa: 0 }] : ['virar', vai(t, 0, INI), { lado: 1 }] });
    if (gomo.m) gomo.passada = gomo.m.passada * gomo.z;
    poeNome(doGomo, gx, alto - sobe - h * 1.16, gomo.dentro ? +(t < FIM + 0.02 || calmo) : 0);
    gomo.olha(chegou && !calmo ? cv : null);

    // a Seta anda na frente de luz; quando ela já passa várias fileiras de uma vez, o corpo vai e volta mais devagar que os pontos
    const n = Math.max(0, est.n - 1), v = lente(), linha = n / g.cols, cedo = 3, s = linha < cedo ? linha : cedo + (linha - cedo) / 6, f = s % 1, ida = Math.floor(s) % 2 === 0, px = (ida ? f : 1 - f) * (g.cols - 1) + 0.5, hs = cel ? 30 : 46;
    const perto = Math.min(g.w - hs * 0.8, Math.max(hs * 0.8, v.x + (g.lado + px * g.c) * v.z)), sy = v.y + (Math.floor(linha) + 0.5) * g.c * v.z, cvl = lugarEm(cv, lente1), termina = vai(t, FIM, FIM + 0.16);
    const ultimo = lugar(N - 1), sx = chegou || calmo ? ultimo.x + hs * 0.9 * (Math.floor((N - 1) / g.cols) % 2 ? -1 : 1) : perto, cy = chegou || calmo ? ultimo.y : sy;
    seta.por({ x: cvl.x + sx, chao: cvl.y + Math.min(g.h * 1.06, cy + hs * 0.5), h: hs, cabe: hs, acao: calmo || chegou ? ['sentar', calmo ? 1 : termina, { cara: 'feliz' }] : t < INI ? ['virar', vai(t, 0, INI), { lado: 1 }] : ['disparar', 0.34 + 0.22 * (0.5 + 0.5 * Math.sin(s * 9)), { angulo: ida ? 0 : 180 }] });
    // o nome começa em cima da bolinha dela; quando a segunda fileira acende, passa para baixo, onde os pontos ainda estão apagados
    const raio = g.c * 0.3 * v.z, desceu = calmo || chegou ? 1 : vai(linha, 0.5, 1.1);
    poeNome(daSeta, cvl.x + sx, cvl.y + cy + (desceu < 0.5 ? -Math.max(hs * 0.72, raio + 7) : Math.max(hs * 0.56, raio) + 24), seta.dentro ? Math.abs(desceu * 2 - 1) : 0);

    // o último zero do número acorda
    const zp = { x: l.x + larg * 0.897, y: l.y + l.h * 0.94 }, hz = fs * 0.735, dorme = vai(t, FIM + 0.36, FIM + 0.46), acorda = chegou && !calmo && dorme < 1, folga = hz * 0.15 * mole(vai(t, FIM, FIM + 0.06)) * (1 - mole(vai(t, FIM + 0.2, FIM + 0.32)));
    // ele acorda com o peso do Gomo, segura, e volta a ser o algarismo: parado, o número se lê inteiro
    zero.por(acorda ? { x: zp.x + folga, chao: zp.y - 0, h: hz, cabe: hz, acao: calmo ? ['pousar', 1, { cara: 'feliz' }] : t < FIM + 0.22 ? ['carregar', vai(t, FIM, FIM + 0.22), { peso: 0.35 }] : ['pousar', 0.5 + 0.5 * vai(t, FIM + 0.22, FIM + 0.34), { cara: 'feliz' }] } : null);
    const some = zero.dentro && dorme <= 0; zero.cv.style.opacity = 1 - dorme; if (some !== zero.some) { zero.some = some; num.classList.toggle('acordou', some); }
    zero.olha(some && !calmo ? gomo.cv : null);
  });
  alvos.tempo = () => {
    const r = cv.getBoundingClientRect(), p = lugar(Math.min(N - 1, Math.max(0, Math.round(est.n) - 1))), v = lente();
    return { x: r.left + v.x + p.x * v.z, y: r.top + v.y + p.y * v.z, d: 0, cor: VERDE }; // quem vai na frente é a Seta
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
  /* A Pasta fica em pé na beira de cima da tela da plataforma. Quando uma prova é corrigida, a folha com a nota sai da tela e
     cai dentro dela; quando a turma troca de cor, ela troca junto. */
  const NOTAS = [9, 0, 0, 6]; // as notas que a professora salva na gravação: Breno, Diego, Elisa e Fábio
  const pasta = COMPANHIA.ator(quadra.lente, 'pasta', { z: 6 });
  const folhas = NOTAS.map((n) => { const e = document.createElement('div'); e.className = 'acompanha folha-nota'; e.setAttribute('aria-hidden', 'true'); e.innerHTML = `<b>${n}</b><i></i><i></i>`; quadra.lente.append(e); return e; });
  const salvas = () => { const q = TURMA[tipo || 'd'].quadros, r = []; q.forEach(([n], i) => { if (n[0] === 'c' && i && q[i - 1][0] !== n && !q[i][1] === (tipo === 'c') && (tipo === 'c' ? !q[i][1] : q[i][1]?.[1] === 122)) r.push(horas[i]); }); return r.slice(-4); };
  let corAtual = null;
  gsap.ticker.add(() => {
    const t = tl.time();
    if (quadra.classList.contains('longe')) { pasta.por(null); folhas.forEach((e) => { e.style.opacity = 0; }); return; }
    COMPANHIA.motor();
    const cel = estreita(), c = lugarEm(cv, quadra.lente), x0 = cel ? c.x - c.w / 2 : c.x - c.w / 2, w = cv.clientWidth, h = cel ? 40 : 84, x = x0 + w - h * (cel ? 0.85 : 1), chao = c.y + 1, hs = salvas(), v = vista(t);
    let abre = 0, dentro = 0, cai = 0;
    hs.forEach((q, i) => {
      const a = vai(t, q - 0.1, q), b = vai(t, q + 0.2, q + 0.27), k = vai(t, q - 0.02, q + 0.17), e = folhas[i];
      abre = Math.max(abre, mole(a) * (1 - mole(b))); if (t >= q + 0.17) dentro = i + 1;
      cai = Math.max(cai, Math.sin(vai(t, q + 0.16, q + 0.3) * Math.PI));
      if (calmo || k <= 0 || k >= 1 || !pasta.dentro) { e.style.opacity = 0; return; }
      const de = { x: x0 + ((((cel ? 60 : 1140) - v[0]) / v[2]) * w), y: c.y + ((((cel ? 540 : 240) - v[1]) / v[3]) * cv.clientHeight) }, para = { x: x + h * 0.02, y: chao - h * 0.72 }, j = 1 - (1 - k) ** 1.6;
      // sobe pelo lado de fora da pasta, longe do título, e entra por cima
      const m = mole(vai(k, 0, 0.62)), d = mole(vai(k, 0.56, 1)), px = entre(entre(de.x, x + h * 0.8, m), para.x, d), py = entre(entre(de.y, chao - h * 1.42, m), para.y, d * d), z = entre(0.7, cel ? 0.62 : 1, Math.min(1, k * 4)) * (1 - 0.35 * vai(k, 0.8, 1));
      e.style.opacity = Math.min(1, k * 8); e.style.transform = `translate(${px.toFixed(1)}px,${py.toFixed(1)}px) translate(-50%,-50%) rotate(${((1 - j) * -0.5 + 0.12 * Math.sin(k * 9)).toFixed(3)}rad) scale(${z.toFixed(3)})`;
    });
    if (calmo) dentro = t > ATOS.k[0] ? 4 : 0;
    const troca = D?.quadros[qual(t)][3] ?? null, chega = vai(t, 0.1, 0.4), sai = vai(t, ATOS.e[0] + 0.05, ATOS.e[0] + 0.3);
    if (pasta.m && troca !== corAtual) { corAtual = troca; pasta.m.cor(troca ? `#${[1, 3, 5].map((i) => Math.round(entre(parseInt(troca.slice(i, i + 2), 16), 255, 0.34)).toString(16).padStart(2, '0')).join('')}` : undefined); pasta.trocou = t; }
    const pulo = troca && !calmo ? vai(t, pasta.trocou, pasta.trocou + 0.16) : 1;
    const acao = calmo ? ['abrir', 0, { folhas: dentro }] : chega < 1 ? ['surgir', chega, {}] : sai > 0 ? ['sentar', sai, { lado: -1, cara: 'feliz' }] : abre > 0 || cai > 0 ? ['abrir', abre, { folhas: dentro }] : pulo < 1 ? ['saltar', pulo, { cara: 'feliz', forca: 0.8 }] : ['abrir', 0, { folhas: dentro }];
    if (calmo || chega > 0) pasta.por({ x, chao: chao - (pulo < 1 && acao[0] === 'saltar' ? h * 0.3 * trajeto(pulo).y : 0), h: h * (1 - 0.06 * cai), cabe: h, acao }); else pasta.por(null);
    const a = alvos.turma(), proxima = hs.findIndex((q) => t < q + 0.18 && t > q - 0.06);
    pasta.olha(proxima >= 0 ? folhas[proxima] : a ?? cv);
  });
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

/* Baixar: a Pasta fica em pé na beira do terminal ou da tela do instalador, e guarda o nome do arquivo do sistema escolhido */
{
  const sec = $('#baixar'), pasta = COMPANHIA.ator(sec, 'pasta', { z: 5 }), nota = document.createElement('div');
  nota.className = 'acompanha nome-arquivo'; nota.setAttribute('aria-hidden', 'true'); sec.append(nota);
  let desde = 0, de = null, onde = null, festa = 0;
  // a borda em que ela pisa, e o nome que ela guarda
  const palco = () => {
    if (sec.classList.contains('no-celular')) return { borda: $('.baixar-celular .botao', sec), nome: null, lado: true };
    const s = $$('.sistema', sec).find((e) => !e.hidden), cola = $$('.cola', s).find((e) => e.classList.contains('mostra')), marcado = $('.opcoes input:checked', s);
    return { borda: cola ? $('.janela', cola) : $('.telas-dele img', s), nome: (marcado ? marcado.closest('label') : s).querySelector('small') ?? (cola && $$('.ln', cola).find((l) => /\.dmg|\.tar/.test(l.textContent))) };
  };
  const recomecar = () => { desde = 0; };
  sec.addEventListener('change', () => { recomecar(); });
  sec.addEventListener('click', (e) => { if (e.target.closest('.copiar')) festa = performance.now(); });
  gsap.ticker.add(() => {
    const r = sec.getBoundingClientRect(), perto = r.top < innerHeight * 1.5 && r.bottom > -100, agora = performance.now();
    if (!perto) { pasta.por(null); nota.style.opacity = 0; desde = 0; return; }
    COMPANHIA.motor();
    const p = palco(), b = p.borda?.getBoundingClientRect();
    if (!b || !b.width) { pasta.por(null); nota.style.opacity = 0; return; }
    const cel = estreita(), h = p.lado ? 46 : cel ? 48 : 88, pulo = cel && !p.lado ? 0.06 : 0.34, x = p.lado ? b.right - r.left + h * 0.9 : b.left - r.left + b.width - h * (cel ? 0.9 : 1.15), chao = (p.lado ? b.bottom : b.top) - r.top + 1;
    if (!desde) { if (b.top < innerHeight * 0.82 && b.bottom > 0) { desde = agora; const q = p.nome?.getBoundingClientRect(); de = q?.width ? { x: q.left - r.left, y: q.top - r.top, t: (/Gandr[^\s,]+|gandr-[^\s,]+/.exec(p.nome.textContent) ?? [''])[0], fs: parseFloat(getComputedStyle(p.nome).fontSize) } : null; onde = p.borda; } else { pasta.por(null); nota.style.opacity = 0; return; } }
    const s = calmo ? 99 : (agora - desde) / 1000, ts = de ? { abre: 0.75, vai: 0.8, entra: 1.55, fecha: 1.75 } : null;
    let acao = null, y = chao;
    if (s < 0.6) acao = ['surgir', vai(s, 0, 0.6), {}];
    else if (ts && s < 2.05) acao = ['abrir', mole(vai(s, ts.abre, ts.abre + 0.3)) * (1 - mole(vai(s, ts.fecha, ts.fecha + 0.25))), { folhas: s > ts.entra ? 1 : 0 }];
    else if (ts && s < 2.75) { const k = vai(s, 2.05, 2.75); acao = ['saltar', k, { cara: 'feliz', forca: 0.9 }]; y -= h * pulo * trajeto(k).y; }
    else { const k = (agora - festa) / 700; if (!calmo && festa && k < 1) { acao = ['saltar', k, { cara: 'feliz' }]; y -= h * pulo * 1.5 * trajeto(k).y; } else if (calmo) acao = ['pousar', 1, { cara: 'feliz' }]; }
    pasta.por({ x, chao: y, h, cabe: h, acao });
    if (pasta.m) pasta.m.op.salto = cel && !p.lado ? 0.08 : 0.3; // no celular há uma frase logo acima do terminal
    if (ts && !calmo && de.t && s > ts.vai && s < ts.entra) {
      const k = vai(s, ts.vai, ts.entra), j = mole(k), rente = chao - (cel ? de.fs * 1.7 : h * 0.26), yn = entre(entre(entre(cel ? rente : de.y, rente, mole(vai(k, 0, 0.42))), chao - h * 1.3, mole(cel ? vai(k, 0.42, 0.68) : vai(k, 0.66, 0.84))), chao - h * 0.75, vai(k, 0.86, 1)), larg = de.t.length * de.fs * 0.5, z = 1 - 0.72 * vai(k, 0.5, 1);
      if (nota.textContent !== de.t) nota.textContent = de.t; nota.style.fontSize = `${de.fs}px`;
      nota.style.opacity = Math.min(1, k * 10) * (1 - vai(k, 0.93, 1)); // no celular a lista fica no meio do caminho, e o nome já nasce na beira do terminal
      nota.style.transform = `translate(${entre(de.x + larg / 2, x, j).toFixed(1)}px,${yn.toFixed(1)}px) translate(-50%,0) scale(${z.toFixed(3)})`;
    } else nota.style.opacity = 0;
  });
}

/* No fim da página, a logo se monta, o Broto acorda, e os outros nove caem em cima das letras. Cada letra cede com o peso e volta
   ao desenho exato. Um toque num deles faz ele pular, e os vizinhos sentem. */
{
  const sec = $('#fim'), svg = $('svg', fim), letras = $$('.letras path', svg), pe = $('footer', sec);
  const QUEM = [['pilha', 0, 0.27, 1], ['astro', 0, 0.78, 0.98], ['balao', 1, 0.28, 1], ['zero', 1, 0.8, 1.1], ['gomo', 2, 0.24, 0.72], ['seta', 2, 0.8, 0.94], ['degrau', 3, 0.3, 0.84], ['mais', 3, 0.87, 0.86], ['pasta', 4, 0.5, 0.8]];
  const NAS_LETRAS = { pilha: [0, 0.5], balao: [1, 0.5], gomo: [2, 0.5], degrau: [3, 0.3], pasta: [4, 0.55] }; // no celular, cinco nas letras e quatro na linha de baixo
  const ORDEM = ['balao', 'mais', 'pilha', 'seta', 'gomo', 'pasta', 'astro', 'degrau', 'zero'];
  const turma = QUEM.map(([quem, letra, em, alt]) => ({ quem, letra, em, alt, eu: COMPANHIA.ator(sec, quem, { z: 3 }), vez: ORDEM.indexOf(quem), pulo: 0, tranco: 0, lado: 1 }));
  const topos = new Map(); // a altura do desenho da letra num ponto dela, em unidades da logo
  const topo = (i, em) => {
    const n = `${i} ${em}`;
    if (!topos.has(n)) {
      const b = letras[i].getBBox(), p = svg.createSVGPoint();
      let y = b.y + b.height;
      for (const d of [-0.06, 0, 0.06]) { p.x = b.x + b.width * (em + d); for (p.y = b.y; p.y < y; p.y += 6) if (letras[i].isPointInFill(p)) { y = p.y; break; } }
      topos.set(n, { x: b.x + b.width * em, y });
    }
    return topos.get(n);
  };
  let chegou = 0, vivo = false;
  sec.addEventListener('click', (e) => {
    const r = sec.getBoundingClientRect(), a = turma.find((q) => q.onde && Math.hypot(e.clientX - r.left - q.onde.x, e.clientY - r.top - q.onde.y + q.onde.h / 2) < q.onde.h * 0.7);
    if (!a || e.target.closest('a')) return;
    const agora = performance.now();
    a.pulo = agora; turma.forEach((q) => { if (q !== a && q.onde && Math.abs(q.onde.x - a.onde.x) < a.onde.h * 2.2 && Math.abs(q.onde.y - a.onde.y) < a.onde.h * 2) { q.tranco = agora + 420; q.lado = a.onde.x < q.onde.x ? -1 : 1; } });
  });
  gsap.ticker.add(() => {
    const r = sec.getBoundingClientRect(), agora = performance.now(), aqui = r.top < innerHeight && r.bottom > 0;
    if (r.top < innerHeight * 1.6) COMPANHIA.motor();
    if (!aqui) { if (vivo) { vivo = false; turma.forEach((a) => { a.eu.por(null); a.onde = null; a.solto = false; }); } chegou = 0; return; }
    if (!chegou && (vivaFim?.acordado || calmo)) chegou = agora + (calmo ? 0 : 1150);
    if (!chegou || agora < chegou) { if (!vivaFim?.acordado) chegou = calmo ? chegou : 0; if (vivaFim) vivaFim.peso = null; return; }
    vivo = true;
    const cel = estreita(), sr = svg.getBoundingClientRect(), u = sr.width / 2808, h0 = cel ? 40 : 232 * u, ox = sr.left - r.left, oy = sr.top - r.top, peso = [0, 0, 0, 0, 0], f = lugarEm(pe, sec);
    let baixo = 0, ultimo = null;
    for (const a of turma) {
      const h = h0 * a.alt, em = cel ? NAS_LETRAS[a.quem] : [a.letra, a.em], q = em && topo(...em), s = calmo ? 99 : (agora - chegou) / 1000 - a.vez * 0.17;
      const x = q ? ox + (q.x - 38) * u : f.x + f.w * (0.14 + 0.24 * baixo++), y = q ? oy + (q.y + 712) * u + 1 : f.y + 1;
      a.onde = null;
      if (s < 0) { a.eu.por(null); continue; }
      const cai = 0.5, k = Math.min(1, s / cai), bate = s - cai;
      if (q && bate > 0) peso[em[0]] += 26 * a.alt * Math.exp(-bate * 5) * Math.cos(bate * 15) * Math.min(1, bate * 30) + 0;
      let acao = null, yy = y;
      const pk = (agora - a.pulo) / 650, tk = (agora - a.tranco) / 600;
      if (!q && s < 0.55 && !calmo) acao = ['surgir', s / 0.55, {}]; // no celular, os da linha de baixo saem dela
      else if (q && k < 1) { yy = entre(-h * 0.2, y, k * k); acao = ['saltar', 0.52 + 0.23 * k, { lado: 0 }]; }
      else if (q && bate < 0.5 && !calmo) acao = ['pousar', bate / 0.5, { forca: 1.15 }];
      else if (calmo) acao = ['pousar', 1, { cara: 'feliz' }];
      else if (pk < 1) { acao = ['saltar', pk, { cara: 'feliz' }]; yy -= h * 0.7 * trajeto(pk).y; if (pk > 0.76 && q) peso[em[0]] += 16 * Math.sin(vai(pk, 0.76, 1) * Math.PI); }
      else if (tk > 0 && tk < 1) acao = ['levar', tk, { lado: a.lado }];
      else { const viz = turma.find((o) => o !== a && Math.abs(o.vez - a.vez) && o.letra === a.letra), sv = viz ? s + (a.vez - viz.vez) * 0.17 - cai : -1; if (viz && !cel && viz.vez > a.vez && sv > 0 && sv < 0.5) acao = ['levar', sv / 0.5, { lado: viz.em < a.em ? -1 : 1, forca: 0.9 }]; }
      const dy = q ? peso[em[0]] * u : 0;
      a.eu.por({ x, chao: yy + (k < 1 ? 0 : dy), h, cabe: h, acao });
      if (a.eu.m && !acao) a.eu.m.op.salto = 0.25;
      a.onde = { x, y: yy, h };
      if (k < 1) ultimo = a; else if (!a.solto) { a.solto = true; setTimeout(() => { if (a.onde) a.eu.m?.gesto(a.vez % 3 ? 'comemora' : 'cumprimenta'); }, 700 + (8 - a.vez) * 170); }
    }
    if (vivaFim) { vivaFim.peso = peso; if (ultimo) vivaFim.olharPara(r.left + ultimo.onde.x, r.top + ultimo.onde.y - ultimo.onde.h / 2); }
  });
}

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
  const fc = faixas.find((f) => f.s.id === 'casa'), abre = calmo ? 0 : suave(0, 1, (S - (fc.ate - H * 1.5)) / (H * 0.54)), sobe = !calmo && Math.max(S, scrollY) > fc.ate - H * 1.5 && S < fc.ate;
  if (sobe) { // vale desde o primeiro pixel da parte seguinte, senão o fundo dela pisca embaixo da janela
    const o = alvos.casa() ?? { x: 0, y: H, d: 14 };
    disco.style.zIndex = 13;
    disco.style.transform = `translate(${o.x}px,${o.y}px) scale(${entre(o.d / 2, Math.hypot(Math.max(o.x, innerWidth - o.x), Math.max(o.y, H - o.y)) + 10, abre ** 2.2) / 100})`;
  } else if (enchendo) disco.style.transform = 'scale(0)';
  enchendo = sobe;
  document.documentElement.classList.toggle('enchendo', enchendo);
  // de volta ao quarto, o quadra da tomada passa para baixo do último
  if (casaP > 0 || $('#casa').andou) { $('#casa').anda(casaP); $('#casa').andou = casaP > 0; tomada.quadra.style.zIndex = casaP > 0 ? cenas.length - 2 : 1; }
  for (const v of viagens) if (vistos.has(v.sec.quadra)) v.pintar();

  const presa = faixas.find((f) => cenas.includes(f.s) && S >= f.de - 2 && S <= f.ate - H + 2)?.s;
  const cena = presa ? alvos[presa.id] : null;
  const alvoDoPonto = cena ? cena() : null;
  PONTO.andar(alvoDoPonto, agora, cena?.origem);
  COMPANHIA.broto(PONTO.p, alvoDoPonto, agora, Math.min(0.05, dt));
  const cima = faixas.findLast((f) => S >= f.de - (cenas.includes(f.s) ? H * 0.3 : 34))?.s ?? secoes[0];
  const tom = abre > 0.93 ? 'verde' : cima.tomDaCena?.() ?? cima.dataset.tom, 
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
