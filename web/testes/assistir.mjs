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
/** O ponteiro de verdade, no meio (ou em outra parte) de uma peça. */
const em = async (q, fx = 0.5, fy = 0.5) => {
  const r = await no(`(j, d, q) => { const r = d.querySelector(q).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; }`, q);
  return { x: r[0] + r[2] * fx, y: r[1] + r[3] * fy };
};
const clicar = async (q, ...onde) => nav.mouse([await em(q, ...onde), { aperta: true }, { solta: true }]);
const BARRA = '.palco-controles .palco-barra';
const ouvido = () => no(`(j, d) => d.querySelector('.palco-tempo:not(.palco-onde)').getAttribute('aria-valuetext')`);
const passoAgora = async () => Number((await ouvido()).split(' ')[0]);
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

  await cenario('a lista de saltos, pelo ponteiro e pelo teclado', async () => {
    await abrir(programa('13-discos-de-vinil'));
    await assistir();
    await clicar('.palco-tocar');
    confere(await no(`(j, d) => !d.querySelector('.palco select, .palco [title]')`), 'nenhuma lista nem dica do navegador');
    const lista = () => no(`(j, d) => {
      const l = d.querySelector('.palco-lista:not([hidden]):not(.fechando)');
      if (!l) return null;
      const r = l.getBoundingClientRect(), b = d.querySelector('.palco-pular').getBoundingClientRect();
      return { papel: l.getAttribute('role'), itens: [...l.querySelectorAll('[role=menuitemradio]')].map((x) => [x.children[1].textContent, x.getAttribute('aria-checked') === 'true', x.hasAttribute('aria-disabled')]), foco: d.activeElement.children[1]?.textContent, acima: r.bottom <= b.top, inteira: l.scrollHeight - l.clientHeight <= 1, dentro: r.top >= 0 && r.left >= 0 && r.right <= j.innerWidth, aberto: d.querySelector('.palco-qual').getAttribute('aria-expanded') };
    }`);
    await clicar('.palco-qual');
    await esperar(300);
    await clicar('.palco-item[data-valor="comparação"]');
    await ate(`(j, d) => !d.querySelector('.palco-lista:not([hidden])')`, 'o clique no item fechar a lista');
    await esperar(4500);
    await tecla(' ');
    const escolheu = await no(`(j, d) => [d.activeElement === d.querySelector('.palco-qual'), j.getComputedStyle(d.activeElement).outlineStyle, d.querySelector('.palco-tocar').dataset.estado]`);
    confere(escolheu.join() === 'true,none,pausar', 'depois de escolher com o ponteiro, o espaço toca a cena', escolheu);
    await tecla(' ');
    await clicar('.palco-qual');
    await esperar(300);
    const a = await lista();
    confere(a?.papel === 'menu' && a.acima && a.inteira && a.dentro && a.aberto === 'true' && a.foco === 'Comparação', 'abre para cima, dentro da tela, no item escolhido', a);
    confere(a?.itens.filter((x) => x[1]).length === 1 && a.itens.some(([n, , d]) => n === 'Chamada' && d) && a.itens.some(([n, , d]) => n === 'Escrita' && !d), 'um item marcado, e o que o programa não tem fica desligado', a?.itens);
    await nav.foto('lista');
    const parado = await tempo();
    await nav.mouse([{ x: 300, y: 200 }, { aperta: true }, { solta: true }]);
    await esperar(250);
    confere(!(await lista()) && Math.abs((await tempo()) - parado) < 2, 'o clique fora só fecha a lista', [await lista(), parado, await tempo()]);
    // o teclado: as setas dão a volta e pulam o que está desligado
    await no(`(j, d) => d.querySelector('.palco-qual').focus()`);
    await tecla('ArrowDown');
    const passeio = [(await lista()).foco];
    for (const k of ['ArrowDown', 'ArrowDown', 'End', 'ArrowDown', 'ArrowUp', 'Home', 'e', 'c', 'c']) {
      await tecla(k);
      passeio.push((await lista()).foco);
    }
    confere(passeio.join() === 'Comparação,Mudança de valor,Volta do laço,Criação,Comparação,Criação,Comparação,Escrita,Criação,Comparação', 'setas, Home, End e a letra', passeio);
    await tecla('Escape');
    confere(await no(`(j, d) => !!d.querySelector('.palco') && d.activeElement === d.querySelector('.palco-qual') && d.activeElement.getAttribute('aria-expanded') === 'false'`), 'Esc fecha a lista, e não a cena, e o foco volta ao botão');
    await tecla('ArrowUp');
    await tecla('e');
    await tecla('Enter');
    await ate(`(j, d) => /escreve/.test(d.querySelector('.palco-fala').textContent)`, 'escolher pula até lá', 10000);
    confere(await no(`(j, d) => d.querySelector('.palco-proxima').getAttribute('aria-label') === 'Próxima escrita' && d.querySelector('.palco-nomes .e-vale').textContent === 'Próxima escrita'`), 'o botão passa a dizer o novo salto');
  });

  await cenario('as velocidades', async () => {
    await abrir(programa('13-discos-de-vinil'));
    await assistir();
    const v = () => no(`(j, d) => { const x = d.querySelector('.palco-velocidade'), s = x.querySelector('[aria-checked=true] span').getBoundingClientRect(), i = x.lastElementChild.getBoundingClientRect(); return { qual: x.querySelector('[aria-checked=true]').dataset.v, traco: Math.abs(s.left - i.left) < 1.5 && Math.abs(s.width - i.width) < 1.5, botoes: [...x.querySelectorAll('button')].map((b) => b.textContent).join(' ') }; }`);
    confere((await v()).botoes === '0,1x 0,25x 0,5x 1x 2x 4x', 'são seis', await v());
    await clicar('.palco-velocidade [data-v="0.25"]');
    await esperar(600);
    let r = await v();
    confere(r.qual === '0.25' && r.traco, 'o traço para embaixo da escolhida, do tamanho dela', r);
    await tecla('-');
    await tecla('-');
    await esperar(600);
    r = await v();
    confere(r.qual === '0.1' && r.traco, 'a tecla menos chega em 0,1x e para', r);
    // o gesto anda, e o resto do tempo é parada para ler, com o aro do botão contando
    const amostras = [];
    for (let k = 0; k < 40; k++) {
      amostras.push(await no(`(j, d) => [Number(d.querySelector('.palco-tempo:not(.palco-onde)').value), d.querySelector('.palco-tocar').classList.contains('e-lendo')]`));
      await esperar(180);
    }
    const lendo = amostras.filter(([, l]) => l).length;
    const parada = amostras.slice(1).filter(([t, l], k) => l && amostras[k][1] && t !== amostras[k][0]).length;
    confere(lendo > 5 && parada === 0, 'em 0,1x a cena para para ler entre um passo e outro', [lendo, parada, amostras.length]);
    await tecla('Escape');
    await ate(`(j, d) => !d.querySelector('.palco')`, 'fechar');
    await assistir();
    confere((await v()).qual === '0.1', 'a escolha fica guardada', await v());
    for (let k = 0; k < 6; k++) await tecla('+');
    confere((await v()).qual === '4', 'a tecla mais chega em 4x');
  });

  await cenario('tocar, avançar, segurar e os atalhos', async () => {
    await abrir(programa('13-discos-de-vinil'));
    await assistir();
    const forma = () => no(`(j, d) => [d.querySelector('.palco-tocar').dataset.estado, d.querySelector('.palco-forma path').getAttribute('d')]`);
    await esperar(300);
    const [e1, f1] = await forma();
    await clicar('.palco-tocar');
    await esperar(400);
    const [e2, f2] = await forma();
    confere(e1 === 'pausar' && e2 === 'tocar' && f1 !== f2 && f1.length > 20 && f1.split(' ').length === f2.split(' ').length, 'a mesma forma vira a outra', [e1, e2, f1, f2]);
    // o clique não prende o foco no botão: o espaço continua sendo o de tocar
    await tecla(' ');
    confere((await forma())[0] === 'pausar', 'depois do clique o espaço ainda toca');
    await tecla(' ');
    await levar(0);
    await esperar(150);
    confere(await no(`(j, d) => d.querySelector('.palco-voltar').getAttribute('aria-disabled') === 'true'`), 'no começo não há para onde voltar');
    await tecla('ArrowRight');
    confere(await no(`(j, d) => d.querySelector('.palco-avancar').classList.contains('e-apertado')`), 'o atalho acende o botão');
    await esperar(100);
    await levar(0);
    await esperar(150);
    const antes = await passoAgora();
    await nav.mouse([await em('.palco-avancar'), { aperta: true }, { espera: 2200 }, { solta: true }]);
    await esperar(400);
    const depois = await passoAgora();
    confere(depois - antes > 6, 'segurar avança vários, cada vez mais depressa', [antes, depois]);
    await esperar(700);
    confere((await passoAgora()) - depois <= 1, 'e para ao soltar', [depois, await passoAgora()]);
    await tecla('End');
    await ate(`(j, d) => d.querySelector('.palco-avancar').getAttribute('aria-disabled') === 'true' && d.querySelector('.palco-tocar').dataset.estado === 'repetir'`, 'End levar ao fim');
    await tecla('Home');
    await esperar(150);
    confere((await tempo()) === 0, 'Home volta ao começo', await tempo());
  });

  await cenario('a barra: as marcas, a prévia e o arrastar', async () => {
    await abrir(programa('13-discos-de-vinil'));
    await assistir();
    await clicar('.palco-tocar');
    await levar(0.1);
    await esperar(200);
    const aqui = await tempo();
    confere(await no(`(j, d) => { const p = d.querySelector('.palco-controles .palco-marcas path'); return !p.classList.contains('e-relevo') && p.getAttribute('d').split('M').length > 10; }`), 'poucas marcas são riscos');
    await nav.mouse([{ x: 700, y: 300 }, { ...(await em(BARRA, 0.6)), ms: 60 }]);
    await ate(`(j, d) => !!d.querySelector('.palco-previa.a-vista')`, 'a prévia aparecer');
    await esperar(300);
    const p = await no(`(j, d) => { const p = d.querySelector('.palco-previa'), c = p.querySelector('canvas'), r = p.getBoundingClientRect(); const x = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; const s = new Set(); for (let i = 0; i < x.length; i += 4 * 13) s.add((x[i] << 16) | (x[i + 1] << 8) | x[i + 2]); return { linha: p.querySelector('b').textContent, frase: p.querySelector('.palco-previa-frase').textContent, cores: s.size, dentro: r.left >= 0 && r.right <= j.innerWidth && r.bottom <= d.querySelector('${BARRA}').getBoundingClientRect().top + 4 }; }`);
    confere(/^Linha \d+$/.test(p.linha) && p.frase.length > 5 && p.cores > 4 && p.dentro, 'ela diz a linha e a frase e desenha o passo', p);
    confere((await tempo()) === aqui, 'e a cena não sai do lugar');
    await nav.foto('previa');
    await nav.mouse([{ aperta: true }, { ...(await em(BARRA, 0.8)), ms: 250 }]);
    await esperar(200);
    const arrasta = await no(`(j, d) => { const t = d.querySelector('.palco-tempo:not(.palco-onde)'); return [t.value / t.max, d.querySelector('${BARRA}').classList.contains('e-arrastando')]; }`);
    confere(Math.abs(arrasta[0] - 0.8) < 0.03 && arrasta[1], 'arrastar leva a cena junto', arrasta);
    await nav.mouse([{ solta: true }, { x: 700, y: 300 }]);
    await esperar(300);
    confere(await no(`(j, d) => !d.querySelector('.e-arrastando, .palco-previa.a-vista')`), 'soltar e sair esconde a prévia');
    // muitas marcas viram um relevo, e não um pente
    await abrir(programa('21-goteira-da-noite'));
    await assistir();
    confere(await no(`(j, d) => d.querySelector('.palco-controles .palco-marcas path').classList.contains('e-relevo')`), 'muitas marcas viram relevo');
  });

  await cenario('a resposta do leia', async () => {
    const pergunta = 'var nome = leia("Seu nome? ");\nescreva("oi", nome);\n';
    for (const telefone of [false, true]) {
      await abrir(pergunta, { telefone, tema: telefone ? 'claro' : 'escuro' });
      await assistir();
      await ate(`(j, d) => !!d.querySelector('.palco-resposta input')`, 'a cena perguntar');
      await esperar(300);
      const r = await no(`(j, d) => { const c = (q) => d.querySelector(q).getBoundingClientRect(); const [f, p, b] = [c('.palco-resposta'), c('.palco-pergunta p'), c('${BARRA}')]; return { foco: d.activeElement === d.querySelector('.palco-resposta input'), alvo: c('.palco-resposta button').height, cabe: f.left >= 0 && f.right <= j.innerWidth && f.bottom <= b.top + 1, solto: p.bottom <= f.top + 1 || p.right <= f.left, texto: d.querySelector('.palco-pergunta p').textContent }; }`);
      confere(r.foco && r.alvo >= 43 && r.cabe && r.solto && r.texto === 'Seu nome?', `o campo cabe, com o foco nele (${telefone ? 'telefone' : 'computador'})`, r);
      await nav.foto(`resposta-${telefone ? 'telefone' : 'computador'}`);
      // as letras são letras: o Q não liga as perguntas
      await tecla('q');
      confere(await no(`(j, d) => d.querySelector('.palco-chave').getAttribute('aria-checked') === 'false'`), 'quem escreve não aperta atalho');
      await no(`(j, d) => { const i = d.querySelector('.palco-resposta input'); i.value = 'Quitéria'; d.querySelector('.palco-resposta button').click(); }`);
      await ate(`(j, d) => /Quitéria/.test(d.querySelector('.palco-fala').textContent + d.querySelector('.palco-cena').getAttribute('aria-label'))`, 'a cena seguir com a resposta', 15000);
    }
    onde = 'window';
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
    await ate(`(j, d) => /parou com um erro na linha/.test(d.querySelector('.palco-fala').textContent)`, 'a cena contar o erro');
    await nav.foto('erro-claro');
  });

  await cenario('o programa que não cabe num trecho segue sozinho até o fim, sem ninguém tocar em Próximo', async () => {
    await abrir('var caixas: inteiro[] = [];\npara i em 0..450 {\n    caixas.adicionar((i * 37) % 451);\n}\nvar maior = 0;\npara i em 0..450 {\n    se caixas[i] > maior {\n        maior = caixas[i];\n    }\n}\nescreva(maior);\n');
    await assistir();
    // quem olha a página vê o aviso entre um trecho e outro
    await no(`(j, d) => { j.avisos = []; const e = d.querySelector('.palco-espera'); new j.MutationObserver(() => e.hidden || j.avisos.push(e.textContent)).observe(e, { attributes: true, childList: true }); }`);
    const quais = () => no(`(j, d) => d.querySelector('.palco-quais').textContent`);
    const vistos = [await quais()];
    for (let n = 0; n < 6 && !(await no(`(j, d) => d.querySelector('.palco-depois').disabled`)); n++) {
      await levar(0.999);
      if (!(await no(`(j, d) => /[Pp]ausar/.test(d.querySelector('.palco-tocar')?.getAttribute('aria-label') ?? '')`))) await tecla(' ');
      await ate(`(j, d, t) => d.querySelector('.palco-quais').textContent !== t`, 'o trecho seguinte entrar sozinho', 20000, vistos[vistos.length - 1]);
      vistos.push(await quais());
    }
    confere(vistos.length > 1, 'o programa tem mais de um trecho', vistos);
    confere((await no(`(j) => j.avisos`)).filter((x) => x === 'Preparando o próximo trecho...').length >= vistos.length - 1, 'entre os trechos a tela diz que está preparando', await no(`(j) => j.avisos`));
    // cada trecho começa onde o outro acabou
    const lados = vistos.map((x) => x.match(/[\d.]+/g).slice(0, 2).map((n) => Number(n.replace('.', ''))));
    confere(lados.every(([a], i) => !i || a <= lados[i - 1][1] + 1), 'nenhum passo fica de fora', vistos);
    await levar(0.999);
    await tecla(' ');
    await ate(`(j, d) => /Fim do programa/.test(d.querySelector('.palco-fala').textContent)`, 'o fim do programa', 20000);
  });

  await cenario('o programa comprido vai em trechos, e diz qual é', async () => {
    await abrir(programa('21-goteira-da-noite'));
    await assistir();
    const q = () => no(`(j, d) => [d.querySelector('.palco-trechos').hidden, d.querySelector('.palco-quais').textContent]`);
    const [escondido, texto] = await q();
    confere(!escondido && /^Passos 1 a [\d.]+ de [\d.]+$/.test(texto), 'diz em que pedaço está', texto);
    await no(`(j, d) => d.querySelector('.palco-depois').click()`);
    await ate(`(j, d, t) => d.querySelector('.palco-quais').textContent !== t`, 'o próximo trecho', 15000, texto);
    // o fim do trecho emenda no seguinte sozinho
    const segundo = (await q())[1];
    await levar(0.999);
    await tecla(' ');
    await ate(`(j, d, t) => d.querySelector('.palco-quais').textContent !== t`, 'o trecho seguinte entrar sozinho', 20000, segundo);
    // o último pedaço chega ao fim do programa
    await no(`(j, d) => { const o = d.querySelector('.palco-onde'); o.value = o.max - 50; o.dispatchEvent(new j.Event('change', { bubbles: true })); }`);
    await ate(`(j, d) => d.querySelector('.palco-depois').disabled && d.querySelector('.palco-ultimo').disabled`, 'o último trecho');
    await levar(1);
    await ate(`(j, d) => /Fim do programa/.test(d.querySelector('.palco-fala').textContent)`, 'o fim do programa', 8000);
    await nav.foto('comprido');
    confere(await no(`(j, d) => { const [f, b] = ['.palco-foi', '.palco-fio'].map((q) => d.querySelector('.palco-trechos ' + q).getBoundingClientRect()); return Math.abs(f.right - b.right) < 2 && f.width >= 9; }`), 'o pedaço mostrado encosta no fim da barra');
    // voltar passa para o trecho de antes, e o botão do fim leva ao fim de uma vez
    await no(`(j, d) => d.querySelector('.palco-antes').click()`);
    await ate(`(j, d) => !d.querySelector('.palco-ultimo').disabled`, 'o trecho anterior');
    await clicar('.palco-ultimo');
    await ate(`(j, d) => d.querySelector('.palco-ultimo').disabled`, 'Ver o fim');
    const [, fim] = await q();
    confere(/ a ([\d.]+) de \1$/.test(fim), 'Ver o fim mostra os últimos passos', fim);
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
    // as duas listas abrem dentro da tela, com alvo de dedo
    for (const [botao, quantos] of [['.palco-qual', 5], ['.palco-ciclo', 6]]) {
      await no(`(j, d, q) => d.querySelector(q).click()`, botao);
      await esperar(300);
      const l = await no(`(j, d) => { const l = d.querySelector('.palco-lista:not([hidden]):not(.fechando)'); if (!l) return null; const r = l.getBoundingClientRect(), xs = [...l.querySelectorAll('.palco-item')]; return { n: xs.length, alvo: Math.min(...xs.map((x) => x.getBoundingClientRect().height)), cabe: r.left >= 0 && r.top >= 0 && r.right <= j.innerWidth && r.bottom <= j.innerHeight, rola: l.scrollHeight - l.clientHeight }; }`);
      confere(l && l.n >= quantos && l.alvo >= 44 && l.cabe && l.rola <= 1, `a lista de ${botao} cabe no telefone`, l);
      await nav.foto(`telefone-lista${botao.slice(6)}`);
      await tecla('Escape');
      await esperar(200);
    }
    // o programa comprido, com a barra dos trechos em duas linhas
    await abrir(programa('21-goteira-da-noite'), { telefone: true });
    await assistir();
    const t = await no(`(j, d) => { const xs = [...d.querySelectorAll('.palco-trechos > *')].map((x) => [x.className, x.getBoundingClientRect()]); const bate = xs.flatMap(([a, p], i) => xs.slice(i + 1).filter(([, q]) => p.left < q.right - 1 && q.left < p.right - 1 && p.top < q.bottom - 1 && q.top < p.bottom - 1).map(([b]) => a + ' x ' + b)); return { bate, fora: xs.filter(([, r]) => r.left < 0 || r.right > j.innerWidth).map(([n]) => n), alvo: Math.min(...[...d.querySelectorAll('.palco-trechos button')].map((x) => Math.min(x.offsetHeight, x.offsetWidth))) }; }`);
    confere(!t.bate.length && !t.fora.length && t.alvo >= 44, 'a barra dos trechos cabe no telefone', t);
    await nav.foto('telefone-comprido');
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
