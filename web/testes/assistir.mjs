// O botão Assistir do editor, num navegador de verdade: a cena em tela cheia, o teclado, a volta para o código, o
// programa com erro, o comprido, o telefone, e a mesma cena dentro de outra página (dist/imersivo.js).
//
//   sh web/montar.sh
//   node web/testes/assistir.mjs [pasta-das-capturas]
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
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
const aqui = import.meta.dirname;
const programa = (nome) => readFileSync(join(aqui, `imersivo/${nome}.gandr`), 'utf8');
const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: 8191 });
const pagina = join(aqui, '../dist/teste-assistir.html');

let onde = 'window';
const no = (corpo, ...args) => nav.rodar(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, ...args);
const ate = (corpo, oQue, ms = 15000, ...args) => nav.ate(`(...a) => { const j = ${onde}, d = j.document; return (${corpo})(j, d, ...a); }`, oQue, ms, ...args);

/** Abre o editor com o programa. */
async function abrir(codigo, { telefone = false, tema = 'escuro', animado = true } = {}) {
  await nav.abrir('/versao.json');
  await nav.rodar(`(codigo, tema, animado) => {
    localStorage.clear();
    localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true, reduzirAnimacoes: !animado }));
    localStorage.setItem('gandr.tema', tema);
    sessionStorage.codigo = codigo;
  }`, codigo, tema, animado);
  await nav.abrir('/');
  const guardado = `() => Object.keys(localStorage).find((k) => k.startsWith('gandr.projeto.'))`;
  await nav.ate(guardado, 'o projeto aparecer', 30000);
  await nav.rodar(`() => {
    const k = (${guardado})();
    const p = JSON.parse(localStorage[k]);
    p.arquivos[0].texto = sessionStorage.codigo;
    sessionStorage.projeto = JSON.stringify([k, p]);
  }`);
  await nav.abrir('/versao.json');
  await nav.rodar(`() => { const [k, p] = JSON.parse(sessionStorage.projeto); localStorage[k] = JSON.stringify(p); }`);
  if (telefone) await nav.rodar(`() => { document.body.innerHTML = '<iframe id="telefone" src="index.html" style="border:0;width:390px;height:780px"></iframe>'; }`);
  else await nav.abrir('/');
  onde = telefone ? `document.getElementById('telefone').contentWindow` : 'window';
  await ate(`(j, d) => !!d.querySelector('#btAssistir:not([disabled])')`, 'o editor abrir', 30000);
  await esperar(200);
}
const assistir = async () => {
  await no(`(j, d) => { const b = d.querySelector('#btAssistir'); b.focus(); b.click(); }`);
  await ate(`(j, d) => d.querySelector('.palco.aberto') && d.querySelector('.palco-espera').hidden`, 'a cena abrir', 30000);
};
const tecla = (k, mais = {}) => no(`(j, d, k, mais) => { (d.activeElement || d.body).dispatchEvent(new j.KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true, ...mais })); }`, k, mais);
const fala = () => no(`(j, d) => d.querySelector('.palco-fala').textContent`);
const tempo = () => no(`(j, d) => Number(d.querySelector('.palco-tempo:not(.palco-onde)').value)`);
/** Leva a cena para um ponto, de 0 a 1. */
const levar = (p) => no(`(j, d, p) => { const t = d.querySelector('.palco-tempo:not(.palco-onde)'); t.value = p * t.max; t.dispatchEvent(new j.Event('input', { bubbles: true })); }`, p);
/** Quantas cores a cena tem no meio: uma tela vazia tem uma só. */
const cores = () => no(`(j, d) => {
  const c = d.querySelector('.palco-cena');
  const p = c.getContext('2d').getImageData(0, 0, c.width, Math.floor(c.height * 0.7)).data;
  const s = new Set();
  for (let i = 0; i < p.length; i += 4 * 97) s.add((p[i] << 16) | (p[i + 1] << 8) | p[i + 2]);
  return s.size;
}`);

try {
  await cenario('a cena abre, toca, obedece ao teclado e volta para a linha', async () => {
    await abrir(programa('13-discos-de-vinil'));
    confere(!(await nav.rodar(`() => performance.getEntriesByType('resource').some((r) => /abrir-/.test(r.name))`)), 'nada do modo baixa antes do clique');
    await nav.foto('editor');
    await assistir();
    const r = await no(`(j, d) => { const p = d.querySelector('.palco'); return { papel: p.getAttribute('role'), modal: p.getAttribute('aria-modal'), nome: p.getAttribute('aria-label'), dentro: p.contains(d.activeElement), cobre: d.elementFromPoint(20, 20)?.closest('.palco') === p && d.elementFromPoint(j.innerWidth - 20, j.innerHeight - 20)?.closest('.palco') === p, letra: d.fonts.check('16px Onest') && d.fonts.check("16px 'JetBrains Mono Variable'") }; }`);
    confere(r.papel === 'dialog' && r.modal === 'true' && /tela cheia/.test(r.nome) && r.dentro, 'o leitor de tela sabe que abriu, e o foco está dentro', r);
    confere(r.cobre, 'cobre o editor inteiro');
    confere(r.letra, 'com as letras do editor');
    const antes = await tempo();
    await esperar(900);
    confere((await tempo()) > antes, 'começa tocando');
    await tecla(' ');
    const parado = await tempo();
    await esperar(300);
    confere(Math.abs((await tempo()) - parado) < 40, 'espaço pausa', [parado, await tempo()]);
    await levar(0.4);
    await esperar(200);
    confere((await cores()) > 6, 'tem cena desenhada', await cores());
    await nav.foto('cena-escuro');
    await tecla('ArrowRight');
    await ate(`(j, d) => d.querySelector('.palco-fala').textContent.length > 5`, 'a frase do passo para o leitor de tela');
    const f1 = await fala();
    await tecla('ArrowRight');
    await ate(`(j, d, f) => d.querySelector('.palco-fala').textContent !== f`, 'a frase mudar', 8000, f1);
    // o Tab não sai da cena
    await no(`(j, d) => [...d.querySelectorAll('.palco button, .palco select, .palco input')].filter((x) => x.offsetParent && !x.disabled).pop().focus()`);
    await tecla('Tab');
    confere(await no(`(j, d) => d.querySelector('.palco').contains(d.activeElement) && d.activeElement.textContent === 'Voltar ao código'`), 'o Tab dá a volta dentro da cena');
    // os atalhos do editor não passam
    await tecla('Enter', { ctrlKey: true });
    confere(await no(`(j, d) => !!d.querySelector('.palco')`), 'Ctrl Enter não roda por trás');
    await tecla('Escape');
    await ate(`(j, d) => !d.querySelector('.palco')`, 'Esc fechar a cena');
    confere(await no(`(j, d) => d.activeElement?.id === 'btAssistir'`), 'o foco volta para o botão');
    await ate(`(j, d) => !!d.querySelector('.cm-line.linha-atual, .cm-line[class*="destac"], .linha-destacada, .cm-destacada, .cm-passo') || [...d.querySelectorAll('.cm-line')].some((l) => l.classList.length > 1)`, 'a linha em que parou marcada no código');
    await nav.foto('volta');
    await tecla('F7');
    await ate(`(j, d) => !!d.querySelector('.palco.aberto')`, 'F7 abrir de novo', 20000);
    await tecla('Escape');
  });

  await cenario('o programa que não compila mostra os erros', async () => {
    await abrir('var x = ;\nescreva(x);\n');
    await no(`(j, d) => d.querySelector('#btAssistir').click()`);
    await ate(`(j, d) => /erro/i.test(d.querySelector('.caixa-erro, #painelSaida, .painel-saida, main')?.textContent || d.body.textContent)`, 'o erro aparecer');
    confere(await no(`(j, d) => !d.querySelector('.palco')`), 'a cena não abre');
  });

  await cenario('o erro no meio é o fim da cena', async () => {
    await abrir(programa('20-pulo-do-sapo'), { tema: 'claro' });
    await assistir();
    await levar(1);
    await ate(`(j, d) => /parou na linha/.test(d.querySelector('.palco-fala').textContent)`, 'a cena contar o erro');
    await nav.foto('erro-claro');
  });

  await cenario('o programa comprido vai em trechos, e diz qual é', async () => {
    await abrir(programa('21-goteira-da-noite'));
    await assistir();
    const q = () => no(`(j, d) => [d.querySelector('.palco-trechos').hidden, d.querySelector('.palco-quais').textContent]`);
    const [escondido, texto] = await q();
    confere(!escondido && /^Passos 1 a [\d.]+ de [\d.]+$/.test(texto), 'diz em que pedaço está', texto);
    await no(`(j, d) => [...d.querySelectorAll('.palco-trechos button')].pop().click()`);
    await ate(`(j, d, t) => d.querySelector('.palco-quais').textContent !== t`, 'o próximo trecho', 15000, texto);
    // o fim do trecho emenda no seguinte sozinho
    const segundo = (await q())[1];
    await levar(0.999);
    await tecla(' ');
    await ate(`(j, d, t) => d.querySelector('.palco-quais').textContent !== t`, 'o trecho seguinte entrar sozinho', 20000, segundo);
    // o último pedaço chega ao fim do programa
    await no(`(j, d) => { const o = d.querySelector('.palco-onde'); o.value = o.max - 50; o.dispatchEvent(new j.Event('change', { bubbles: true })); }`);
    await ate(`(j, d) => [...d.querySelectorAll('.palco-trechos button')].pop().disabled`, 'o último trecho');
    await levar(1);
    await ate(`(j, d) => /Fim do programa/.test(d.querySelector('.palco-fala').textContent)`, 'o fim do programa', 8000);
    await nav.foto('comprido');
  });

  await cenario('com menos animação, e perguntas', async () => {
    await abrir(programa('18-azulejo-sem-corte'), { animado: false });
    await assistir();
    await tecla('q');
    confere(await no(`(j, d) => d.querySelector('.palco-chave').getAttribute('aria-checked') === 'true'`), 'Q liga as perguntas');
    await ate(`(j, d) => !d.querySelector('.palco-pergunta').hidden && d.querySelectorAll('.palco-pergunta button').length > 1`, 'uma pergunta', 60000);
    await nav.foto('pergunta');
    await tecla('1');
    await ate(`(j, d) => d.querySelector('.palco-pergunta').hidden`, 'a cena seguir depois da resposta', 8000);
  });

  await cenario('o telefone', async () => {
    await abrir(programa('08-trem-de-carga'), { telefone: true, tema: 'claro' });
    await nav.foto('telefone-editor');
    const b = await no(`(j, d) => { const xs = [...d.querySelectorAll('.topo-telefone button')].map((x) => x.getBoundingClientRect()); return { cabe: xs.every((r) => r.right <= j.innerWidth + 1 && r.left >= 0), alvo: Math.min(...xs.map((r) => Math.min(r.width, r.height))), sobra: d.documentElement.scrollWidth - j.innerWidth }; }`);
    confere(b.cabe && b.alvo >= 40 && b.sobra <= 0, 'a barra de cima cabe com o botão novo', b);
    await assistir();
    await levar(0.6);
    await esperar(300);
    const c = await no(`(j, d) => { const xs = [...d.querySelectorAll('.palco button, .palco select, .palco input')].filter((x) => x.offsetParent).map((x) => [x.textContent || x.getAttribute('aria-label'), x.getBoundingClientRect()]); return xs.filter(([, r]) => r.right > j.innerWidth + 1 || r.left < -1 || r.bottom > j.innerHeight + 1 || r.height < 40).map(([n, r]) => [n, Math.round(r.left), Math.round(r.right), Math.round(r.height)]); }`);
    confere(!c.length, 'os controles cabem e têm tamanho de dedo', c);
    await nav.foto('telefone-cena');
  });

  await cenario('a mesma cena dentro de outra página', async () => {
    onde = 'window';
    writeFileSync(pagina, `<!doctype html><html lang="pt-BR"><meta charset="utf-8"><link rel="stylesheet" href="imersivo.css"><body style="margin:0;background:#ddd"><h1>Página</h1><div id="cena" style="width:900px;height:560px;position:relative"></div><pre id="codigo"></pre></body></html>`);
    await nav.abrir('/teste-assistir.html');
    await nav.rodar(`async (codigo) => {
      const { assistir } = await import('/imersivo.js');
      window.cena = await assistir(document.getElementById('cena'), codigo, { nome: 'Discos', tema: 'claro' });
      window.erro = await assistir(document.getElementById('cena'), 'var x = ;').catch((e) => e.message);
    }`, programa('13-discos-de-vinil'));
    await ate(`(j, d) => d.querySelector('#cena .palco.aberto') && d.querySelector('.palco-espera').hidden`, 'a cena na página', 30000);
    const r = await no(`(j, d) => { const p = d.querySelector('#cena .palco').getBoundingClientRect(); return { w: Math.round(p.width), h: Math.round(p.height), foco: d.activeElement === d.body, erro: j.erro }; }`);
    confere(r.w === 900 && r.h === 560 && r.foco, 'fica no lugar dela e não rouba o foco', r);
    confere(/^Linha 1: /.test(r.erro), 'o erro no código chega com a linha', r.erro);
    await levar(0.3);
    await esperar(300);
    confere((await cores()) > 6, 'tem cena desenhada na página', await cores());
    await nav.foto('pagina');
    await nav.rodar(`() => window.cena.fechar()`);
    await ate(`(j, d) => !d.querySelector('.palco')`, 'fechar tira a cena da página');
  });
} finally {
  rmSync(pagina, { force: true });
  await nav.fechar();
}
console.log(`${total - falhas} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
