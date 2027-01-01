// O editor no tamanho de um telefone, num navegador de verdade: da primeira visita ao exercício resolvido, com o
// teclado aberto, as teclas de código e o relato de problema. O telefone é um quadro de 390 por 740 dentro da
// janela, porque o WebKitGTK não encolhe a janela tanto assim.
//
//   sh web/montar.sh
//   node web/testes/telefone.mjs [pasta-das-capturas]
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}
async function cenario(nome, f) {
  try {
    await f();
  } catch (e) {
    confere(false, nome, String(e.message || e));
  }
}

const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: 8170, largura: 900, altura: 900 });
const quadro = `const j = document.getElementById('telefone').contentWindow, d = j.document;`;
const no = (corpo, ...args) => nav.rodar(`(...a) => { ${quadro} return (${corpo})(j, d, ...a); }`, ...args);
const ate = (corpo, oQue, ...args) => nav.ate(`(...a) => { ${quadro} return (${corpo})(j, d, ...a); }`, oQue, 15000, ...args);
/** Um toque de verdade: só vale no que está na tela e sem nada em cima. */
const tocar = async (seletor) => {
  await ate(`(j, d, s) => !!d.querySelector(s)`, seletor, seletor);
  const r = await no(`(j, d, s) => {
    const e = d.querySelector(s), b = e.getBoundingClientRect(), x = b.left + b.width / 2, y = b.top + Math.min(b.height / 2, 30);
    const t = d.elementFromPoint(x, y);
    if (!t || !(e.contains(t) || t.contains(e))) return 'coberto por ' + (t ? t.className : 'nada, fora da tela');
    const o = { bubbles: true, cancelable: true, view: j, clientX: x, clientY: y, pointerType: 'touch', pointerId: 1, isPrimary: true, button: 0 };
    t.dispatchEvent(new j.PointerEvent('pointerdown', o));
    if (t.dispatchEvent(new j.MouseEvent('mousedown', o))) t.closest('button, input, textarea, [contenteditable=true]')?.focus();
    t.dispatchEvent(new j.PointerEvent('pointerup', o));
    t.dispatchEvent(new j.MouseEvent('mouseup', o));
    t.dispatchEvent(new j.MouseEvent('click', o));
    return '';
  }`, seletor);
  if (r) throw new Error(`não dá para tocar em ${seletor}: ${r}`);
};
const altura = (h) => nav.rodar(`(h) => { document.getElementById('telefone').style.height = h + 'px'; }`, h);
const visivel = (seletor) => no(`(j, d, s) => { const e = d.querySelector(s); return !!e && e.getClientRects().length > 0; }`, seletor);
const codigo = () => no(`(j, d) => [...d.querySelectorAll('.cm-line')].map((l) => l.textContent).join('\\n')`);
const abrir = async (preferencias) => {
  await nav.abrir('/versao.json');
  await nav.rodar(`(p) => {
    if (p) localStorage.setItem('gandr.preferencias', JSON.stringify(p));
    document.body.innerHTML = '<iframe id="telefone" src="index.html" style="border:0;width:390px;height:740px"></iframe>';
  }`, preferencias);
  await ate(`(j, d) => !!d.querySelector('#btExecutar:not([disabled])')`, 'o editor abrir');
};
/** Nada passa da largura da tela, e o que se toca no alto e embaixo tem 40 px. */
const conferirTela = async (onde) => {
  const r = await no(`(j, d) => ({
    sobra: d.documentElement.scrollWidth - j.innerWidth,
    fora: [...d.querySelectorAll('.topo button, .barra-telefone button')].filter((e) => { const b = e.getBoundingClientRect(); return b.left < 0 || b.right > j.innerWidth + 1; }).length,
    pequenos: [...d.querySelectorAll('.topo button, .barra-telefone button, .teclas-codigo button')].filter((e) => e.getClientRects().length && e.getBoundingClientRect().height < 40).map((e) => e.id),
    semNome: [...d.querySelectorAll('button, input, textarea, [role=switch]')].filter((e) => e.getClientRects().length && !(e.innerText || e.getAttribute('aria-label') || e.labels?.length || e.placeholder)).map((e) => e.outerHTML.slice(0, 80)),
  })`);
  confere(r.sobra <= 0 && !r.fora, `${onde}: nada passa da largura`, r);
  confere(!r.pequenos.length, `${onde}: botões com 40 px ou mais`, r.pequenos);
  confere(!r.semNome.length, `${onde}: todo controle tem nome para o leitor de tela`, r.semNome);
};

try {
  await cenario('primeira visita e guia', async () => {
    await abrir();
    await ate(`(j, d) => !!d.querySelector('#guiaComecar')`, 'o convite do guia');
    await conferirTela('primeira visita');
    confere((await visivel('.area-editor')) && !(await visivel('.paineis')), 'a tela abre só no código');
    confere(!/Ctrl/.test(await codigo()), 'o programa de boas-vindas não fala de Ctrl no telefone');
    await tocar('[aria-label="Mais opções"]');
    await ate(`(j, d) => !!d.querySelector('.menu[data-state="open"]')`, 'o menu Mais opções');
    await new Promise((ok) => setTimeout(ok, 400));
    const tapados = await no(`(j, d) => [...d.querySelectorAll('.menu .menu-item')].filter((e) => { const b = e.getBoundingClientRect(); return !e.contains(d.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2)); }).map((e) => e.innerText.trim())`);
    confere(!tapados.length, 'o convite do guia não tapa os itens do menu', tapados);
    await no(`(j, d) => { d.activeElement.dispatchEvent(new j.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); }`);
    await ate(`(j, d) => !d.querySelector('.menu') && !!d.querySelector('#guiaComecar')`, 'o Esc fechar só o menu');
    await tocar('#guiaComecar');
    await tocar('#btExecutar');
    await ate(`(j, d) => /5! = 120/.test(d.querySelector('#saida')?.innerText || '')`, 'a saída aparecer');
    confere((await visivel('.paineis')) && !(await visivel('.area-editor')), 'executar leva para a Saída');
    await nav.foto('1-saida');
  });

  await abrir({ guiaVisto: true });
  await cenario('teclado aberto', async () => {
    await no(`(j, d) => d.querySelector('.cm-content').focus()`);
    await altura(440);
    await ate(`(j, d) => !!d.querySelector('.teclas-codigo')`, 'as teclas de código');
    await conferirTela('teclado aberto');
    const linhas = await no(`(j, d) => { const c = d.querySelector('.codigo').getBoundingClientRect(); return Math.floor(c.height / d.querySelector('.cm-line').getBoundingClientRect().height); }`);
    const livre = await no(`(j, d) => d.querySelector('.codigo').getBoundingClientRect().height`);
    confere(livre > 300, 'com o teclado aberto sobram mais de 300 px de código', { livre, linhas });
    confere(!(await visivel('.barra-telefone')) && !(await visivel('.rodape')), 'a barra e o rodapé dão lugar ao código');
    await nav.foto('2-teclado');
    const antes = await codigo();
    await tocar('[aria-label="Abre chaves"]');
    confere((await codigo()).startsWith('{'), 'a tecla { escreve no cursor', await codigo());
    confere(await no(`(j, d) => d.activeElement.classList.contains('cm-content')`), 'a tecla não tira o cursor do código');
    await tocar('#teclaDesfazer');
    confere((await codigo()) === antes, 'desfazer volta o texto');
    await tocar('#teclaTab');
    confere((await codigo()) === antes, 'Tab numa linha já no recuo certo não a tira do lugar', await codigo());
    await tocar('#teclaTab');
    confere((await codigo()) === `    ${antes}`, 'Tab de novo passa um nível', await codigo());
    await tocar('#teclaDesfazer');
    await tocar('#teclaFechar');
    await altura(740);
    await ate(`(j, d) => !d.querySelector('.teclas-codigo')`, 'as teclas saírem');
  });

  await cenario('passo a passo', async () => {
    await tocar('#btPasso');
    await ate(`(j, d) => !!d.querySelector('.cm-linha-passo') && !!d.querySelector('#memoriaConteudo')`, 'a memória');
    confere((await visivel('.area-editor')) && (await visivel('.paineis')), 'no passo a passo o código e a memória aparecem juntos');
    await conferirTela('passo a passo');
    await nav.foto('3-passos');
  });

  await cenario('um exercício até o fim', async () => {
    await tocar('#irExercicios');
    await ate(`(j, d) => [...d.querySelectorAll('button')].some((b) => b.innerText.includes('Começar pelo primeiro'))`, 'a lista de exercícios');
    await no(`(j, d) => [...d.querySelectorAll('button')].find((b) => b.innerText.includes('Começar pelo primeiro')).click()`);
    await ate(`(j, d) => !!d.querySelector('#exEnunciado')`, 'o enunciado');
    confere(!(await visivel('.area-editor')), 'o exercício abre no enunciado');
    confere(!(await visivel('.teclas-codigo')), 'abrir o exercício não abre o teclado');
    await conferirTela('exercício');
    await tocar('#irCodigo');
    await no(`(j, d) => d.querySelector('.cm-content').focus()`);
    await no(`(j, d) => { d.execCommand('selectAll'); d.execCommand('insertText', false, 'var a = leia.inteiro();\\nvar b = leia.inteiro();\\nescreva(b, a);'); }`);
    await esperar(300);
    await no(`(j, d) => d.activeElement.blur()`);
    await tocar('#btTestar');
    await ate(`(j, d) => !!d.querySelector('#exResolvido')`, 'o exercício resolvido');
    const r = await no(`(j, d) => { const e = d.querySelector('#exResolvido'), b = e.getBoundingClientRect(); return b.top >= 0 && b.bottom <= j.innerHeight && /todos os testes passaram/.test(e.innerText) && !!e.querySelector('#btProximoExercicio'); }`);
    confere(r, 'depois de acertar, o resultado e o próximo exercício ficam à vista');
    await nav.foto('4-exercicio');
  });

  await cenario('relatar um problema', async () => {
    await no(`(j) => { j.__abriu = ''; j.open = (e) => { j.__abriu = e; return null; }; }`);
    await tocar('#btMaisOpcoes');
    await no(`(j, d) => [...d.querySelectorAll('[role=menuitem]')].find((m) => m.innerText.includes('Relatar')).click()`);
    await ate(`(j, d) => !!d.querySelector('#textoProblema')`, 'a janela do relato');
    confere(await no(`(j, d) => d.querySelector('#btAbrirRelato').disabled`), 'sem escrever nada não dá para mandar');
    await no(`(j, d) => { d.querySelector('#textoProblema').focus(); d.execCommand('insertText', false, 'A saída & os acentos'); }`);
    const previa = await no(`(j, d) => d.querySelector('#previaProblema').value`);
    confere(/A saída & os acentos/.test(previa) && /Gandr \d/.test(previa) && /escreva\(b, a\)/.test(previa), 'a prévia mostra o texto, a versão e o código', previa);
    await conferirTela('relato');
    await nav.foto('5-relato');
    await tocar('#btAbrirRelato');
    const u = new URL(await no(`(j) => j.__abriu`));
    confere(u.origin + u.pathname === 'https://github.com/gabrielandre-math/gandr/issues/new', 'abre a página de relatos', u.href.slice(0, 80));
    confere(u.searchParams.get('body') === previa && u.searchParams.get('title') === 'A saída & os acentos', 'vai exatamente o que a prévia mostrou');
    await tocar('#problemaComCodigo');
    confere(!/escreva\(b, a\)/.test(await no(`(j, d) => d.querySelector('#previaProblema').value`)), 'sem a chave o código não vai');
  });
  await cenario('o link que o professor manda', async () => {
    await nav.rodar(`() => { localStorage.setItem('gandr.preferencias', '{}'); document.getElementById('telefone').src = 'index.html?exercicio=algoritmos1/01_variaveis/02_retangulo'; }`);
    await ate(`(j, d) => /Área e perímetro/.test(d.querySelector('#exTitulo')?.innerText || '')`, 'o exercício do link');
    confere(!(await visivel('#guiaComecar')), 'o link vai direto ao exercício, sem o guia na frente');
    await nav.foto('6-link');
  });
} finally {
  await nav.fechar();
}
console.log(`${total - falhas} de ${total} verificações passaram.`);
process.exit(falhas ? 1 : 0);
