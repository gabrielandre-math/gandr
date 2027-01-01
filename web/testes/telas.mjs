// As telas do editor num navegador de verdade (WebKitGTK), com o mouse de
// verdade: o alto da tela em várias larguras, Executar virando Parar sem
// empurrar ninguém, o que muda ao passar o mouse, e o que já apareceu
// duplicado ou por cima de outra coisa.
//
//   sh web/montar.sh
//   node web/testes/telas.mjs [pasta-das-capturas]
//
// Precisa do pacote webkit2gtk-driver (e do xvfb, sem tela).
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}
const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: Number(process.env.PORTA) || 8190, largura: 1440, altura: 900 });
const abrir = async (preferencias = {}, url = '/') => {
  await nav.abrir('/versao.json');
  await nav.rodar(`(p) => { localStorage.clear(); localStorage.setItem('gandr.preferencias', JSON.stringify(p)); }`, { guiaVisto: true, ...preferencias });
  await nav.abrir(url);
  await nav.ate(`() => document.querySelector('#btExecutar:not([disabled])')`, 'o editor abrir', 30000);
  await nav.ate(`() => document.querySelector('.seletor-nome')?.innerText`, 'o nome do projeto', 5000);
  await esperar(200);
};
const caixa = (s) => nav.rodar(`(s) => { const b = document.querySelector(s)?.getBoundingClientRect(); return b && { x: Math.round(b.x), l: Math.round(b.width), cx: b.x + b.width / 2, cy: b.y + b.height / 2 }; }`, s);
const programa = (t) => nav.rodar(`(t) => { document.querySelector('.cm-content').focus(); document.execCommand('selectAll'); document.execCommand('insertText', false, t); }`, t);
const atalho = (key) => nav.rodar(`(key) => { document.body.dispatchEvent(new KeyboardEvent('keydown', { key, ctrlKey: true, bubbles: true, cancelable: true })); }`, key);

/** O que se cobre, o que sai da tela e o que não tem nome no alto da página. */
const alto = () => nav.rodar(`() => {
  const bs = [...document.querySelectorAll('.topo button, .topo .logo')].filter((e) => e.getClientRects().length);
  const r = bs.map((e) => ({ nome: (e.innerText || e.getAttribute('aria-label') || e.id || '').trim(), b: e.getBoundingClientRect() }));
  const cobre = [];
  for (let i = 0; i < r.length; i++) for (let k = i + 1; k < r.length; k++) {
    const a = r[i].b, c = r[k].b;
    if (Math.min(a.right, c.right) - Math.max(a.left, c.left) > 1 && Math.min(a.bottom, c.bottom) - Math.max(a.top, c.top) > 1) cobre.push(r[i].nome + ' e ' + r[k].nome);
  }
  const nomes = r.map((x) => x.nome);
  return { cobre, fora: r.filter((x) => x.b.left < 0 || x.b.right > innerWidth + 1).map((x) => x.nome), repetidos: nomes.filter((n, i) => nomes.indexOf(n) !== i), projeto: (document.querySelector('.seletor-nome')?.getBoundingClientRect().width || 0) > 24 };
}`);

try {
  for (const url of ['/', '/index.html?exercicio=algoritmos1/01_variaveis/02_retangulo']) {
    for (const largura of [1440, 1240, 1100, 980, 880, 760]) {
      await nav.tamanho(largura, 800);
      await abrir({}, url);
      const r = await alto();
      confere(!r.cobre.length && !r.fora.length, `${largura} px, ${url}: no alto nada cobre nada nem sai da tela`, r);
      confere(!r.repetidos.length, `${largura} px, ${url}: nenhum botão repetido no alto`, r.repetidos);
      confere(r.projeto, `${largura} px, ${url}: o nome do que está aberto aparece`);
    }
  }
  await nav.tamanho(1440, 900);

  // Executar e Parar: o mesmo lugar e o mesmo tamanho
  await abrir();
  const antes = { exec: await caixa('#btExecutar'), passo: await caixa('#btPasso'), assistir: await caixa('#btAssistir') };
  await programa('var i = 0;\nenquanto verdadeiro {\n    i += 1;\n}\n');
  await esperar(500);
  await nav.clicar('#btExecutar');
  await nav.ate(`() => document.querySelector('#btParar')`, 'o Parar', 5000);
  await esperar(250);
  const rodando = { exec: await caixa('#btParar'), passo: await caixa('#btPasso'), assistir: await caixa('#btAssistir') };
  for (const k of ['exec', 'passo', 'assistir']) confere(antes[k].x === rodando[k].x && antes[k].l === rodando[k].l, `rodando, ${k} fica no mesmo lugar`, [antes[k], rodando[k]]);
  confere(await nav.rodar(`() => !document.querySelector('#btExecutar') && document.querySelector('#btPasso').disabled`), 'rodando, só o Parar atende');
  await nav.clicar('#btParar');
  await nav.ate(`() => document.querySelector('#btExecutar:not([disabled])')`, 'o Executar voltar', 5000);

  // o fundo do grupo vai para baixo do mouse
  const estilo = (s) => nav.rodar(`(s) => { const e = document.querySelector(s), c = getComputedStyle(e), f = document.querySelector('.grupo-rastro'), b = f && f.getBoundingClientRect(); return { cor: c.color, fundo: c.backgroundColor, sombra: c.boxShadow, rastro: f && getComputedStyle(f).opacity !== '0' ? Math.round(b.x) : null }; }`, s);
  await nav.mouse([{ x: 700, y: 500, ms: 40 }]);
  await esperar(400);
  for (const s of ['#btPasso', '#btAssistir', '#btExecutar', '#btAprender', '#btMais']) {
    const parado = await estilo(s);
    const p = await caixa(s);
    await nav.mouse([{ x: p.cx, y: p.cy, ms: 40 }]);
    await esperar(450);
    const emCima = await estilo(s);
    confere(JSON.stringify(parado) !== JSON.stringify(emCima), `${s} muda com o mouse em cima`, emCima);
    if (s === '#btPasso' || s === '#btAssistir') confere(Math.abs((emCima.rastro ?? -99) - p.x) <= 2, `${s}: o fundo acompanha o mouse`, [emCima, p]);
    await nav.mouse([{ x: 700, y: 500, ms: 40 }]);
    await esperar(300);
  }

  // Aprender: o convite some enquanto ele está aberto, e o Esc fecha só o Aprender
  await abrir({ guiaVisto: false });
  await nav.ate(`() => document.querySelector('#guiaComecar')`, 'o convite', 8000);
  await nav.rodar(`() => { document.querySelector('#btAprender').click(); }`);
  await nav.ate(`() => document.querySelector('.aprender h1')`, 'o Aprender', 8000);
  await esperar(300);
  confere(!(await nav.rodar(`() => document.querySelector('#guiaComecar')`)), 'o convite do guia não fica por cima do Aprender');
  await nav.rodar(`() => { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); }`);
  await esperar(900);
  confere(await nav.rodar(`() => !document.querySelector('.aprender') && !!document.querySelector('#guiaComecar')`), 'o Esc fecha o Aprender e o convite volta');

  // Preferências: sem anel na janela, sem o convite por cima, e a seção pedida fica marcada
  await abrir({ guiaVisto: false });
  await nav.ate(`() => document.querySelector('#guiaComecar')`, 'o convite', 8000);
  await atalho(',');
  await nav.ate(`() => document.querySelector('#dialogoPreferencias, .janela-pref, .corpo-pref')`, 'as Preferências', 5000);
  await esperar(500);
  confere(!(await nav.rodar(`() => document.querySelector('#guiaComecar')`)), 'o convite do guia não fica por cima das Preferências');
  confere(await nav.rodar(`() => { const j = document.querySelector('.janela'), c = getComputedStyle(j); return c.outlineStyle === 'none' || parseFloat(c.outlineWidth) === 0; }`), 'a janela não ganha o anel de foco em volta');
  for (const nome of ['Digitação', 'Mascote', 'Ajuda da IA']) {
    await nav.rodar(`(n) => { [...document.querySelectorAll('.secao-pref-link')].find((b) => b.innerText.trim() === n).click(); }`, nome);
    await esperar(900);
    const marcada = await nav.rodar(`() => document.querySelector('.secao-pref-link[aria-current]')?.innerText.trim()`);
    confere(marcada === nome, `clicar em ${nome} deixa ${nome} marcada`, marcada);
  }

  // o exercício abre na primeira aba, e a Entrada só abre quando o programa lê
  await abrir();
  const alturaEntrada = () => nav.rodar(`() => document.querySelector('#caixaEntrada').getBoundingClientRect().height`);
  confere((await alturaEntrada()) < 60, 'sem leia, a Entrada fica recolhida', await alturaEntrada());
  await programa('var nome = leia("Seu nome: ");\nescreva(nome);\n');
  await esperar(900);
  confere((await alturaEntrada()) > 60, 'com leia, a Entrada abre', await alturaEntrada());
  await abrir({}, '/index.html?exercicio=algoritmos1/01_variaveis/02_retangulo');
  confere((await nav.rodar(`() => document.querySelector('.abas-paineis [role=tab], [role=tablist] .aba-painel')?.innerText.trim()`)) === 'Exercício', 'Exercício é a primeira aba do painel');
} catch (e) {
  confere(false, 'o roteiro das telas', String(e.message || e));
} finally {
  await nav.fechar();
}
console.log(`${total - falhas} de ${total} verificações passaram.`);
process.exit(falhas ? 1 : 0);
