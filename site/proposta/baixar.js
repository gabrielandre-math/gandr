// A parte de baixar. Troque para true quando a etiqueta v1.0.0 estiver no ar com os instaladores:
// até lá, os arquivos aparecem sem link, para ninguém cair numa página que não existe.
const SAIU = false;

{
  const sec = document.getElementById('baixar');
  const lista = sec.querySelector('.sistemas');
  const saiu = SAIU || new URLSearchParams(location.search).has('saiu');
  sec.classList.toggle('saiu', saiu);
  if (saiu) for (const a of sec.querySelectorAll('[data-arquivo]')) a.href = a.dataset.arquivo;

  // o sistema de quem visita vem primeiro
  const onde = `${navigator.userAgentData?.platform || ''} ${navigator.platform || ''} ${navigator.userAgent}`;
  const celular = /Android|iPhone|iPad|iPod/.test(onde) || (/Mac/.test(onde) && navigator.maxTouchPoints > 1);
  const meu = /Win/.test(onde) ? 'windows' : /Mac/.test(onde) ? 'mac' : /Linux|X11|CrOS/.test(onde) ? 'linux' : 'windows';
  sec.classList.toggle('no-celular', celular);
  const mostrar = (nome) => { sec.querySelectorAll('.sistema').forEach((e) => { e.hidden = e.dataset.sistema !== nome; }); if (nome !== 'windows') escolher(nome === 'mac' ? 'mac' : sec.querySelector('[name="linux"]:checked').value); };

  // o terminal: o comando é digitado e a saída aparece, como na instalação gravada no Ubuntu e no Fedora
  const calmo = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let vez = 0, vista = false;
  const espera = (ms) => new Promise((ok) => setTimeout(ok, ms));
  // o comando só muda de linha depois de um espaço ou de uma barra; o que passa de `n` ainda não foi digitado
  function quebrar(comando, texto, n = texto.length) {
    let i = 0;
    comando.replaceChildren(...texto.match(/\.\/[^/ ]+|[^/ ]*(?:\/+| )|[^/ ]+$/g).flatMap((p) => {
      const e = document.createElement('span'), falta = document.createElement('span');
      e.className = 'peca'; falta.className = 'falta';
      const dentro = Math.max(0, Math.min(p.length, n - i));
      i += p.length;
      falta.textContent = p.slice(dentro);
      e.append(p.slice(0, dentro)); if (dentro < p.length) e.append(falta);
      return [e, document.createElement('wbr')];
    }));
  }
  async function digitar(c) {
    const minha = ++vez, comando = c.querySelector('.comando'), texto = comando.textContent, partes = [...c.querySelectorAll('.ln'), ...c.querySelectorAll('img')];
    if (calmo || !vista) return;
    for (const p of partes) p.classList.remove('saiu');
    c.classList.add('escrevendo');
    const acabou = () => { quebrar(comando, texto); c.classList.remove('escrevendo'); };
    for (let n = 0; n <= texto.length; n++) {
      quebrar(comando, texto, n);
      await espera(n ? 24 : 350);
      if (minha !== vez) return acabou();
    }
    await espera(320);
    for (const p of partes) {
      if (minha !== vez) return acabou();
      p.classList.add('saiu');
      await espera(p.matches('img') ? 700 : 170);
    }
    acabou();
  }
  function escolher(id) {
    const c = sec.querySelector(`[data-cola="${id}"]`);
    for (const o of c.parentNode.children) o.classList.toggle('mostra', o === c);
    for (const [q, some] of [['.com-editor', id === 'tar'], ['.com-menu', id === 'tar' || id === 'appimage'], ['.so-appimage', id !== 'appimage']]) c.closest('.sistema').querySelectorAll(q).forEach((e) => { e.hidden = some; });
    digitar(c);
  }
  for (const c of sec.querySelectorAll('.cola')) {
    const texto = c.querySelector('.comando').textContent, botao = c.querySelector('.copiar');
    quebrar(c.querySelector('.comando'), texto);
    botao.setAttribute('aria-live', 'polite');
    botao.addEventListener('click', async () => {
      try { await navigator.clipboard.writeText(texto); } catch {
        // sem permissão para a área de transferência, copia por uma caixa de texto
        const t = Object.assign(document.createElement('textarea'), { value: texto });
        t.style.cssText = 'position:fixed;opacity:0';
        document.body.append(t); t.select(); const foi = document.execCommand('copy'); t.remove(); botao.focus();
        if (!foi) return;
      }
      botao.textContent = 'Copiado';
      clearTimeout(botao.volta);
      botao.volta = setTimeout(() => { botao.textContent = 'Copiar'; }, 2000);
    });
  }
  new IntersectionObserver((e, o) => { if (!e.some((x) => x.isIntersecting)) return; o.disconnect(); vista = true; const c = sec.querySelector('.sistema:not([hidden]) .cola.mostra'); if (c) digitar(c); }, { rootMargin: '-45% 0px' }).observe(sec);
  const escolhido = celular ? 'windows' : meu;
  const campo = lista.querySelector(`[value="${escolhido}"]`);
  campo.checked = true;
  lista.querySelector('legend').after(campo.closest('label'));
  mostrar(escolhido);
  lista.addEventListener('change', (e) => mostrar(e.target.value));
  sec.querySelector('.opcoes').addEventListener('change', (e) => escolher(e.target.value));
}
