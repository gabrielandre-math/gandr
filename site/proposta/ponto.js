// O ponto verde que atravessa a página. Cada cena diz onde ele deve estar; aqui ele só vai até lá, com mola, e estica na
// direção em que anda (largura vezes altura sempre dá o mesmo).
window.PONTO = (() => {
  const el = document.getElementById('ponto');
  const calmo = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const RIGIDEZ = 210, AMORTECE = 26;
  const p = { x: 0, y: 0, d: 0, vx: 0, vy: 0, vd: 0 };
  let cor = '', anterior = 0;

  // origem: de onde ele nasce quando estava sumido (na abertura, o ponto da logo)
  // alvo: { x, y, d, cor } em pixels da janela, ou null para sumir
  function andar(alvo, agora, origem) {
    const dt = Math.min(0.12, (agora - anterior) / 1000 || 0.016), passos = Math.max(2, Math.ceil(dt / 0.012));
    anterior = agora;
    if (alvo && (calmo || p.d < 1)) Object.assign(p, { x: alvo.x, y: alvo.y, vx: 0, vy: 0 }, !calmo && origem ? origem() : null);
    const tx = alvo ? alvo.x : p.x, ty = alvo ? alvo.y : p.y, td = alvo ? alvo.d : 0;
    if (calmo) p.d = td;
    for (let i = 0; i < passos; i++) {
      const h = dt / passos;
      p.vx += ((tx - p.x) * RIGIDEZ - p.vx * AMORTECE) * h;
      p.vy += ((ty - p.y) * RIGIDEZ - p.vy * AMORTECE) * h;
      p.vd += ((td - p.d) * RIGIDEZ - p.vd * AMORTECE) * h;
      p.x += p.vx * h; p.y += p.vy * h; p.d = Math.max(0, p.d + p.vd * h);
    }
    const estica = calmo ? 1 : 1 + Math.min(0.35, Math.hypot(p.vx, p.vy) / 3200);
    const ang = Math.atan2(p.vy, p.vx), e = p.d / 100;
    el.style.transform = `translate(${p.x.toFixed(1)}px,${p.y.toFixed(1)}px) rotate(${ang.toFixed(3)}rad) scale(${(e * estica).toFixed(4)},${(e / estica).toFixed(4)})`;
    const nova = alvo?.cor ?? cor;
    if (nova !== cor) el.style.backgroundColor = cor = nova;
  }
  return { andar, p };
})();
