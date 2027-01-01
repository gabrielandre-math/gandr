// Os mascotes fora da cena deles. O Broto é o ponto verde que atravessa a página: depois que a pessoa o conhece, o ponto
// abre os olhos quando para ao lado de um código. Os outros só aparecem onde têm o que fazer, e a maioria das cenas fica
// sem nenhum. Quem desenha é o mascotes.js do editor, baixado só quando a primeira dessas cenas está chegando.
window.COMPANHIA = (() => {
  const calmo = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let pedido = null, M = null;
  const motor = () => (pedido ??= import('./editor/mascotes.js').then(() => (M = { criar: (cv, op) => Mascotes.criar(cv, op).m, ficha: (q) => Mascotes.FICHAS[q], registrar: (q, f) => { Mascotes.FICHAS[q] = f; } })));

  /* ---- um ator: fica em pé num lugar de `pai`, com o chão, a altura e a inclinação que a cena pedir */
  function ator(pai, quem, { seguir = false, z = 3 } = {}) {
    const cv = document.createElement('canvas'), s = { x: 0, y: 0, h: 0, r: 0, vx: 0, vy: 0, vh: 0, vr: 0, am: 0, da: 0 };
    cv.className = 'acompanha'; cv.setAttribute('aria-hidden', 'true');
    cv.style.cssText = `position:absolute;left:0;top:0;pointer-events:none;visibility:hidden;z-index:${z}`;
    pai.append(cv);
    let m = null, lado = 0, papel = '', antes = 0, dentro = false, posou = '', trocou = false, medidas = {};
    const eu = {
      s, cv, get m() { return m; },
      /** alvo: { x, chao, h, r } em pixels de `pai`; null para sair. de: por onde ele entra. */
      andar(alvo, agora, de) {
        if (!M) { if (alvo) motor(); return; }
        if (!m) { if (!alvo) return; m = M.criar(cv, { quem, seguir, sombra: false, folga: 1.6 }); }
        const dt = Math.min(0.05, (agora - antes) / 1000 || 0.016);
        antes = agora;
        if (alvo && !dentro) { dentro = true; Object.assign(s, de ?? { x: alvo.x, y: alvo.chao, h: 0 }, { r: 0, vx: 0, vy: 0, vh: 0, vr: 0, am: 0, da: 0 }); }
        if (!dentro) return;
        const d = alvo ?? { x: s.x, chao: s.y, h: 0, r: 0 };
        if (calmo) Object.assign(s, { x: d.x, y: d.chao, h: d.h, r: d.r ?? 0 });
        else {
          const v0 = s.vy, n = Math.max(1, Math.ceil(dt / 0.008)), q = dt / n;
          for (let i = 0; i < n; i++) {
            s.vx += ((d.x - s.x) * 190 - s.vx * 20) * q; s.vy += ((d.chao - s.y) * 250 - s.vy * 20) * q; s.vh += ((d.h - s.h) * 260 - s.vh * 22) * q; s.vr += (((d.r ?? 0) + Math.max(-0.25, Math.min(0.25, s.vx / 2600)) - s.r) * 240 - s.vr * 18) * q;
            s.x += s.vx * q; s.y += s.vy * q; s.h = Math.max(0, s.h + s.vh * q); s.r += s.vr * q;
            s.da += ((-Math.min(0.15, Math.abs(s.vy) / 5000) - s.am) * 330 - s.da * 15) * q; s.am = Math.max(-0.18, Math.min(0.2, s.am + s.da * q));
          }
          if (v0 > 160 && s.vy < v0 * 0.55) s.da += 1.1;
        }
        if (!alvo && s.h < 2) { dentro = false; cv.style.visibility = 'hidden'; return; }
        const f = M.ficha(m.quem), e = Math.max(0.5, s.h / (f.alto - f.chao)), quer = Math.ceil(Math.max(d.h, s.h) * 2.5);
        const mudou = quer > lado || quer < lado * 0.6;
        if (mudou) { lado = quer; cv.style.width = cv.style.height = `${lado}px`; }
        m.op.folga = lado / (2.1 * e);
        if (calmo) { const p = `${m.expressao} ${s.h}`; if (mudou || p !== posou) { posou = p; m.posar(m.expressao); } } else if (mudou) m.desenhar();
        // o canvas gira e achata em volta dos pés
        cv.style.transformOrigin = `50% ${lado / 2 + s.h / 2}px`;
        cv.style.transform = `translate(${(s.x - lado / 2).toFixed(2)}px,${(s.y - s.h / 2 - lado / 2).toFixed(2)}px) rotate(${s.r.toFixed(4)}rad) scale(${(1 + s.am).toFixed(4)},${(1 - s.am).toFixed(4)})`;
        cv.style.visibility = 'visible';
      },
      /** Põe o ator direto numa pose, sem mola: { x, chao, h, r, cabe, acao: [nome, k, op] }. É a hora da cena que manda, e a
       *  mesma hora dá sempre o mesmo desenho. `cabe` é a maior altura que ele terá na cena, para o canvas não mudar de tamanho. */
      por(p) {
        if (!p) { if (dentro) { dentro = false; cv.style.visibility = 'hidden'; if (m) { m.acao(null); eu.fazendo = null; } } return false; }
        if (!M) { motor(); return false; }
        if (!m) m = M.criar(cv, { quem, seguir, sombra: false, folga: 1.6 });
        dentro = true;
        const f = M.ficha(m.quem), alto = (p.cabe ?? p.h) * 1.6, quer = Math.ceil(alto * 2.6), mudou = quer !== lado, z = (eu.z = p.h / alto);
        if (mudou) { lado = quer; cv.style.width = cv.style.height = `${lado}px`; }
        m.op.folga = lado / (2.1 * Math.max(0.5, alto / (f.alto - f.chao))); m.op.salto = 1;
        eu.pe = [lado / 2, lado / 2 + alto / 2]; eu.em = p;
        trocou = !!p.acao && p.acao[0] !== eu.fazendo;
        if (p.acao) { m.acao(...p.acao); eu.fazendo = p.acao[0]; } else if (eu.fazendo) { m.acao(null); eu.fazendo = null; }
        if (calmo) { const q = `${m.expressao} ${p.acao} ${p.h}`; if (mudou || q !== posou) { posou = q; if (!p.acao) m.posar(m.expressao); else m.desenhar(); } } else if (mudou) m.desenhar();
        cv.style.transformOrigin = `${eu.pe[0]}px ${eu.pe[1]}px`;
        cv.style.transform = `translate(${(p.x - eu.pe[0]).toFixed(2)}px,${(p.chao - eu.pe[1]).toFixed(2)}px) rotate(${(p.r ?? 0).toFixed(4)}rad) scale(${z.toFixed(4)})`;
        cv.style.visibility = p.h > 1 ? 'visible' : 'hidden';
        return true;
      },
      /** Onde estão o topo, a base e as mãos dele, em pixels de `pai`, na pose que `por` acabou de pôr ou na de uma ação qualquer.
       *  No quadro em que a ação troca vale a medida anterior: quem mede põe o corpo direto na pose nova, e ela chegaria de uma
       *  vez, sem a passagem que o motor faz de uma para a outra. */
      apoio(acao) {
        if (!m || !eu.em) return null;
        const qual = acao?.[0] ?? '';
        if (!trocou || calmo || !medidas[qual]) {
          if (acao) m.acao(...acao);
          medidas[qual] = m.apoios();
          if (acao && eu.em.acao) { m.acao(...eu.em.acao); medidas[''] = m.apoios(); } // e o corpo volta à pose em que estava
        }
        const a = medidas[qual], o = {}, { x, chao, r = 0 } = eu.em, c = Math.cos(r), s = Math.sin(r);
        for (const n in a) { const u = (a[n].x - eu.pe[0]) * eu.z, v = (a[n].y - eu.pe[1]) * eu.z; o[n] = { x: x + c * u - s * v, y: chao + s * u + c * v }; }
        return o;
      },
      /** O humor de agora e, na primeira vez em que esse momento chega, um gesto. */
      papel(nome, humor, gesto) { if (!m || nome === papel) return; papel = nome; m.humor(humor); if (gesto) m.gesto(gesto); },
      olha(alvo) { if (!m) return; if (!alvo) { if (eu.preso) m.olhar(); eu.preso = false; return; } eu.preso = true; m.olharPara(alvo.getBoundingClientRect?.() ?? { left: alvo.x, top: alvo.y, width: 0, height: 0 }); },
      get dentro() { return dentro; },
    };
    return eu;
  }

  /* ---- o Broto no lugar do ponto. Pequeno, ele é o ponto de sempre; desperto, cresce, ganha o rabinho e só então abre os olhos */
  const broto = (() => {
    const bola = document.getElementById('ponto'), cv = document.createElement('canvas'), LADO = 150;
    cv.className = 'acompanha'; cv.setAttribute('aria-hidden', 'true');
    cv.style.cssText = `position:fixed;left:0;top:0;width:${LADO}px;height:${LADO}px;margin:${-LADO / 2}px 0 0 ${-LADO / 2}px;pointer-events:none;visibility:hidden;z-index:13`;
    bola.after(cv);
    let m = null, h = 0, vh = 0, forma = '', desde = 0, humor = '', visto = false;
    function fichas() {
      const f = M.ficha('broto'), ps = Array.from({ length: 240 }, (_, i) => { const a = Math.PI / 2 - (i / 240) * Math.PI * 2; return [Math.cos(a), Math.sin(a)]; }), cego = f.olhos.map((o) => ({ ...o, c: 0, g: 0, k: 0 }));
      M.registrar('ponto', { ...f, tinta: [...f.tinta], pontos: ps, chao: -1, alto: 1, largo: 1, pe: [0, 0.3], mira: [0, 0], olhos: cego });
      M.registrar('ponto-virgula', { ...f, tinta: [...f.tinta], olhos: cego });
      M.registrar('ponto-broto', { ...f, tinta: [...f.tinta] });
    }
    const rgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
    let cor = [31, 158, 102];
    // p: onde o ponto está (x, y, d); alvo.broto: a altura dele desperto; alvo.humor, alvo.olha
    return (p, alvo, agora, dt) => {
      const quer = alvo?.broto && !document.documentElement.classList.contains('simples') ? alvo.broto : 0;
      if (quer && !M) { motor(); return; }
      if (!M || (!quer && h < 0.5)) { if (visto) { visto = false; cv.style.visibility = 'hidden'; bola.style.opacity = ''; } return; }
      if (!m) { fichas(); m = M.criar(cv, { quem: 'ponto', seguir: false, sombra: false, folga: 1.6 }); }
      const n = Math.max(1, Math.ceil(dt / 0.008)), q = dt / n, para = quer || 0;
      if (calmo) h = para; else for (let i = 0; i < n; i++) { vh += ((para - h) * 230 - vh * 19) * q; h = Math.max(0, h + vh * q); }
      const nova = !quer ? 'ponto' : h > quer * 0.8 && forma === 'ponto-virgula' && agora - desde > 170 ? 'ponto-broto' : forma === 'ponto-broto' ? 'ponto-broto' : 'ponto-virgula';
      if (nova !== forma) { forma = nova; desde = agora; m.trocar(nova); if (nova === 'ponto-broto') m.gesto('acorda'); if (nova === 'ponto') humor = ''; }
      if (forma === 'ponto-broto' && alvo.humor && alvo.humor !== humor) { const [a, g] = alvo.humor.split(' '); humor = alvo.humor; m.humor(a); if (g) m.gesto(g); }
      if (alvo?.cor && /^#/.test(alvo.cor)) { const c = rgb(alvo.cor); cor = cor.map((v, i) => v + (c[i] - v) * Math.min(1, dt * 14)); for (const q2 of ['ponto', 'ponto-virgula', 'ponto-broto']) M.ficha(q2).tinta = cor.map(Math.round); }
      const f = M.ficha(forma), alto = Math.max(p.d, h), e = Math.max(0.5, alto / (f.alto - f.chao));
      m.op.folga = LADO / (2.1 * e);
      const estica = calmo ? 0 : Math.min(0.16, Math.hypot(p.vx, p.vy) / 5000);
      cv.style.transform = `translate(${p.x.toFixed(1)}px,${(p.y - (alto - p.d) * 0.1).toFixed(1)}px) rotate(${calmo ? 0 : Math.max(-0.3, Math.min(0.3, p.vx / 2400)).toFixed(3)}rad) scale(${(1 - estica * 0.6).toFixed(3)},${(1 + estica).toFixed(3)})`;
      if (alvo?.olha) m.olharPara({ left: alvo.olha.x, top: alvo.olha.y, width: 0, height: 0 }); else m.olhar();
      if (!visto) { visto = true; cv.style.visibility = 'visible'; bola.style.opacity = 0; m.desenhar(); }
    };
  })();
  return { motor, ator, broto };
})();
