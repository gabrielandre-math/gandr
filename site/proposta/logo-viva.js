// A logo do Gandr com o ponto que acorda. Parada, é o desenho aprovado, sem nada por cima: letras e ponto em SVG. Quando
// acorda, o ponto se abaixa, pula, ganha o rabinho da vírgula no ar e só abre os olhos depois de pousar, já como o Broto.
// O elemento já tem a logo dentro (.letras e .bola). l.acordar() baixa os mascotes na primeira vez; l.apagar() volta na hora.
window.LogoViva = (() => {
  const calmo = matchMedia('(prefers-reduced-motion: reduce)').matches, vivas = new Set();
  const PONTO = { x: 2767, y: -68, r: 79 }, CHAO = 11, BROTO = { x: 3034, e: 346 }; // em unidades da logo; o corpo pousa na linha de base e o rabinho desce, como o de uma vírgula
  const suave = (a, b, t) => { const k = Math.min(1, Math.max(0, (t - a) / (b - a))); return k * k * (3 - 2 * k); }, entre = (a, b, k) => a + (b - a) * k;
  const rgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
  let vez = 0;
  function fichas(cor) {
    const n = `logo${cor}`;
    if (!fichas[n]) {
      const f = Mascotes.FICHAS.broto, tinta = rgb(cor), cego = f.olhos.map((o) => ({ ...o, c: 0, g: 0, k: 0 }));
      const roda = Array.from({ length: 240 }, (_, i) => { const a = Math.PI / 2 - (i / 240) * Math.PI * 2; return [Math.cos(a), Math.sin(a)]; });
      Mascotes.FICHAS[`${n}-ponto`] = { ...f, tinta, pontos: roda, chao: -1, alto: 1, largo: 1, pe: [0, 0.3], mira: [0, 0], olhos: cego };
      Mascotes.FICHAS[`${n}-virgula`] = { ...f, tinta, olhos: cego, mira: [0, 0] };
      Mascotes.FICHAS[`${n}-broto`] = { ...f, tinta };
      fichas[n] = true;
    }
    return n;
  }
  return (el, { cor = '#1f9e66', aoAcordar } = {}) => {
    const svg = el.querySelector('svg'), bola = svg.querySelector('.bola'), letras = [...svg.querySelectorAll('.letras path')], cv = document.createElement('canvas');
    el.style.position ||= getComputedStyle(el).position === 'static' ? 'relative' : '';
    cv.setAttribute('aria-hidden', 'true'); cv.style.cssText = 'position:absolute;left:0;top:0;pointer-events:none;visibility:hidden';
    el.append(cv);
    let nome = '', m = null, pedido = 0;
    let modo = 'dorme', desde = 0, fase = '', lado = 0, lx = null, ly = 0;
    const eu = {
      el, m, get acordado() { return modo === 'vivo' || modo === 'acorda'; },
      acordar() {
        const vez2 = ++pedido;
        COMPANHIA.motor().then(() => {
          if (vez2 !== pedido || modo !== 'dorme') return;
          if (!m) { nome = fichas(cor); m = Mascotes.criar(cv, { quem: `${nome}-ponto`, seguir: false, sombra: false, folga: 1.6 }).m; m.op.salto = 0.55; } // perto das letras ele pula baixo
          m.op.quieto = false; modo = 'acorda'; desde = performance.now(); fase = ''; bola.style.visibility = 'hidden'; cv.style.visibility = 'visible'; ligar();
        }).catch(() => {}); // sem os mascotes, a logo continua com o ponto
        return eu;
      },
      dormir() { pedido++; if (modo !== 'vivo') return eu; modo = 'deita'; desde = performance.now(); fase = ''; ligar(); return eu; },
      apagar() { pedido++; if (modo !== 'dorme') terminar(); return eu; },
      gesto(g) { if (modo === 'vivo') m.gesto(g); return eu; },
      /** Onde o corpo dele está na janela, para o ponto da página nascer dali. */
      get lugar() { const r = svg.getBoundingClientRect(), u = r.width / 2808; return { x: r.left + (BROTO.x - 38) * u, y: r.top + (CHAO - 0.7 * BROTO.e + 712) * u, d: BROTO.e * 1.7 * u }; },
      olharPara(x, y) { lx = x; ly = y; },
    };
    // s: segundos desde o começo do ato. Devolve o centro, o tamanho (px da logo por unidade do corpo), a forma e o achatamento
    function cena(s) {
      const F = Mascotes.FICHAS, meio = (f, e) => ((f.alto + f.chao) / 2) * e, vir = F[`${nome}-virgula`], pouso = { x: BROTO.x, y: CHAO - 0.7 * BROTO.e, e: BROTO.e };
      const dorme = { x: PONTO.x, y: PONTO.y, e: PONTO.r, a: 0, f: 'ponto' };
      if (modo === 'vivo') return { ...pouso, y: pouso.y - meio(vir, pouso.e), a: 0, f: 'broto' };
      if (modo === 'acorda') {
        // 0 a 0,34: percebe e se mexe duas vezes; 0,34 a 0,5: junta força; 0,5 a 0,98: pulo; depois pousa e abre os olhos
        if (s < 0.34) return { ...dorme, x: PONTO.x + Math.sin(s * 37) * 14 * Math.sin((s / 0.34) * Math.PI), a: -0.06 * Math.sin((s / 0.34) * Math.PI) };
        if (s < 0.5) { const a = 0.34 * suave(0.34, 0.47, s); return { ...dorme, a }; }
        const k = Math.min(1, (s - 0.5) / 0.48), g = suave(0.08, 0.9, k), e = entre(PONTO.r, BROTO.e, g), f = k > 0.14 ? (s > 1.08 ? 'broto' : 'virgula') : 'ponto';
        const y = entre(PONTO.y, pouso.y - meio(vir, e) * g, k) - 4 * k * (1 - k) * 430, q = s - 0.98, molas = q > 0 ? 0.3 * Math.exp(-q * 7) * Math.cos(q * 17) : -0.2 * Math.sin(k * Math.PI) * (1 - k * 0.5);
        return { x: entre(PONTO.x, BROTO.x, suave(0, 1, k)), y, e, f, a: molas, r: q > 0 ? 0 : 0.16 * Math.sin(k * Math.PI * 2) };
      }
      // deita: cabeceia de sono, encolhe no pulo e volta a ser o ponto, que quica uma vez
      if (s < 1.28) return { ...pouso, y: pouso.y - meio(vir, pouso.e), a: 0, f: 'broto' };
      if (s < 1.66) return { ...pouso, y: pouso.y - meio(vir, pouso.e), a: 0.2 * suave(1.44, 1.64, s), f: 'virgula' };
      const k = Math.min(1, (s - 1.66) / 0.42), g = suave(0.1, 0.85, k), e = entre(BROTO.e, PONTO.r, g), q = s - 2.08;
      const quica = q > 0 && q < 0.24 ? 4 * (q / 0.24) * (1 - q / 0.24) * 70 : 0;
      return { x: entre(BROTO.x, PONTO.x, suave(0, 1, k)), y: entre(pouso.y - meio(vir, BROTO.e), PONTO.y, k) - 4 * k * (1 - k) * 300 - quica, e, f: k > 0.35 ? 'ponto' : 'virgula', a: q > 0 ? (q < 0.24 ? 0.26 * Math.exp(-q * 16) : 0.14 * Math.exp(-(q - 0.24) * 18)) : -0.16 * Math.sin(k * Math.PI), fim: q > 0.42 };
    }
    eu.quadro = (agora) => {
      if (modo === 'dorme') return false;
      const s = (agora - desde) / 1000;
      if (modo === 'acorda' && s > 1.9) { modo = 'vivo'; desde = agora; }
      if (calmo) { if (modo === 'acorda') modo = 'vivo'; if (modo === 'deita') { terminar(); return false; } }
      const c = cena(s), u = svg.clientWidth / 2808, quer = Math.ceil(BROTO.e * 2 * u * 2.3);
      if (c.fim) { terminar(); return false; }
      if (quer !== lado) { lado = quer; cv.style.width = cv.style.height = `${lado}px`; }
      if (c.f !== fase) { fase = c.f; m.trocar(`${nome}-${c.f}`); if (c.f === 'broto' && modo === 'acorda') { m.humor('parado'); m.gesto('acorda'); setTimeout(() => modo === 'vivo' && m.gesto('aceno'), 1100); aoAcordar?.(eu); } }
      if (modo === 'deita') m.humor(s < 1.28 ? 'dormindo' : 'parado'); // os olhos somem antes de ele encolher
      m.op.folga = lado / (2.1 * c.e * u);
      const F = Mascotes.FICHAS[`${nome}-${c.f}`], pe = ((F.alto - F.chao) / 2) * c.e * u;
      if (modo !== 'vivo' || s < 0.1) m.desenhar();
      cv.style.transformOrigin = `50% ${lado / 2 + pe}px`;
      cv.style.transform = `translate(${((c.x - 38) * u - lado / 2).toFixed(2)}px,${((c.y + 712) * u - lado / 2).toFixed(2)}px) rotate(${(c.r ?? 0).toFixed(3)}rad) scale(${(1 + c.a * 0.8).toFixed(4)},${(1 - c.a).toFixed(4)})`;
      // as letras sentem o pouso: a mais perto primeiro
      const q = modo === 'acorda' ? s - 0.98 : modo === 'deita' ? s - 2.08 : 9, forca = modo === 'acorda' ? 30 : 7;
      letras.forEach((l, i) => { const t = q - (4 - i) * 0.045, y = t > 0 && t < 0.9 ? -forca * Math.exp(-t * 6) * Math.sin(t * 19) * (0.45 + i * 0.14) : eu.peso?.[i] ?? 0, r = i === 4 && modo === 'acorda' && t > 0 && t < 0.9 ? -2.4 * Math.exp(-t * 6) * Math.sin(t * 15) : 0; l.style.transform = y || r ? `translateY(${y.toFixed(2)}px) rotate(${r.toFixed(2)}deg)` : ''; l.style.transformOrigin = '2330px 0px'; });
      if (modo === 'vivo' && fase === 'broto') { if (s < 1.1) m.olhar(-0.7, 0.05); else if (lx !== null) m.olharPara({ left: lx, top: ly, width: 0, height: 0 }); else m.olhar(); }
      return true;
    };
    function terminar() { modo = 'dorme'; cv.style.visibility = 'hidden'; bola.style.visibility = ''; m.humor('parado'); m.op.quieto = true; letras.forEach((l) => (l.style.transform = '')); }
    vivas.add(eu);
    return eu;
  };
  function ligar() { if (!vez) vez = requestAnimationFrame(passo); }
  function passo() { vez = 0; let algum = false; for (const v of vivas) if (v.quadro(performance.now())) algum = true; if (algum) ligar(); }
})();
