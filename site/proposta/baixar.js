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
  const mostrar = (nome) => sec.querySelectorAll('.sistema').forEach((e) => { e.hidden = e.dataset.sistema !== nome; });
  const escolhido = celular ? 'windows' : meu;
  const campo = lista.querySelector(`[value="${escolhido}"]`);
  campo.checked = true;
  lista.querySelector('legend').after(campo.closest('label'));
  mostrar(escolhido);
  lista.addEventListener('change', (e) => mostrar(e.target.value));
}
