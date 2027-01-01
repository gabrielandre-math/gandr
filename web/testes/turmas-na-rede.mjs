// Uma aula inteira pelo pacote de turmas, num navegador de verdade e pelo
// endereço da rede (http://192.168...), que é como os alunos entram: o
// professor escolhe a senha, cria a turma e publica um exercício; o aluno cria
// a conta com o código, resolve no editor, entrega e vê a nota.
//
//   sh crates/gandr_turmas/pacote/montar.sh target/release/gandr gandr-turmas-linux-x86_64.tar.gz
//   node web/testes/turmas-na-rede.mjs target/pacote-turmas/gandr-turmas-linux-x86_64.tar.gz [pasta-das-capturas]
import { execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

const pacote = process.argv[2];
if (!pacote) {
  console.error('uso: node web/testes/turmas-na-rede.mjs <pacote.tar.gz> [pasta-das-capturas]');
  process.exit(64);
}
const pasta = mkdtempSync(join(tmpdir(), 'gandr-turmas-'));
execFileSync('tar', ['-xzf', resolve(pacote), '-C', pasta]);
const servidor = spawn(join(pasta, 'gandr-turmas', 'gandr'), ['turmas', 'iniciar', '--porta', '8161', '--nome', 'Ana Lima', '--email', 'ana@escola.br'], { stdio: ['ignore', 'pipe', 'inherit'] });
let saida = '';
servidor.stdout.on('data', (d) => (saida += d));
for (let i = 0; i < 100 && !/Deixe esta janela/.test(saida); i++) await esperar(100);
const site = /Endereço dos alunos: (\S+)/.exec(saida)?.[1];
const link = /Escolher a senha de Ana Lima: (\S+)/.exec(saida)?.[1];

let falhas = 0;
let nav;
function confere(cond, mensagem, detalhe) {
  if (cond) return console.log(`ok: ${mensagem}`);
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}

/** Escreve num campo achado pelo texto do rótulo, como quem digita. Um campo que
 * acabou de nascer pode voltar ao vazio: só conta quando o texto fica. */
const escrever = (rotulo, valor) => nav.ate(`async (rotulo, valor) => {
  const l = [...document.querySelectorAll('label')].find((x) => x.textContent.trim().startsWith(rotulo));
  // o rótulo pode ter o campo dentro ou apontar para ele pelo for
  const i = l && (l.querySelector('input') || (l.htmlFor && document.getElementById(l.htmlFor)));
  if (!i) return false;
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, valor);
  i.dispatchEvent(new Event('input', { bubbles: true }));
  await new Promise((r) => setTimeout(r, 80));
  return i.isConnected && i.value === valor;
}`, `o campo ${rotulo}`, 10000, rotulo, valor);
const apertar = (texto) => nav.ate(`(texto) => {
  const b = [...document.querySelectorAll('button, a, label')].find((x) => x.textContent.trim().startsWith(texto) && !x.disabled);
  if (b) b.click();
  return !!b;
}`, `o botão ${texto}`, 10000, texto);
const ver = (texto, ms = 15000) => nav.ate(`(t) => document.body.innerText.includes(t)`, `aparecer ${texto}`, ms, texto);


/** Nada cobre o painel ou menu aberto: os pontos de dentro dele são dele. */
const naoCoberto = (sel) =>
  nav.rodar(`(sel) => {
    const el = document.querySelector(sel);
    if (!el) return 'não abriu';
    const r = el.getBoundingClientRect();
    const pontos = [[0.5, 0.5], [0.15, 0.15], [0.85, 0.15], [0.15, 0.85], [0.85, 0.85]];
    for (const [x, y] of pontos) {
      const alvo = document.elementFromPoint(r.left + r.width * x, r.top + r.height * y);
      if (!alvo || !el.contains(alvo)) return 'coberto por ' + (alvo ? alvo.className || alvo.tagName : 'nada');
    }
    return 'ok';
  }`, sel);

try {
  confere(site && !/localhost/.test(site), 'o endereço é o do computador na rede', site ?? saida);
  nav = await abrirNavegador({ capturas: process.argv[3] || '', porta: 8160, site: `${site}/` });

  await nav.abrir(link);
  await escrever('Senha, com', 'uma senha comprida 1');
  await escrever('Confirme a senha', 'uma senha comprida 1');
  await apertar('Criar a senha e entrar');
  await apertar('Nova turma');
  await escrever('Nome da turma', 'Algoritmos da noite');
  await apertar('Criar a turma');
  const codigo = await nav.ate(`() => (document.querySelector('.tm-codigo-turma strong')?.textContent.match(/[A-Z0-9]{6}/) || [])[0]`, 'o código da turma');
  await nav.foto('professor-turma');
  confere(true, `professor entrou e criou a turma, código ${codigo}`);
  // a turma nova abre no painel, nas configurações, com o código à vista
  await nav.clicar('.tm-codigo-turma .bt-primario');
  await ver('Copiado').then(() => confere(true, 'o botão de copiar funciona sem HTTPS'), (e) => confere(false, 'copiar sem HTTPS', e.message));

  await apertar('Atividades');
  await apertar('Nova atividade');
  await nav.ate(`() => document.querySelector('.tm-atv-lista [role=radio]')`, 'os exercícios do banco');
  const quantos = await nav.rodar(`() => document.querySelectorAll('.tm-atv-lista [role=radio]').length`);
  await nav.rodar(`() => document.querySelector('.tm-atv-lista [role=radio]').click()`);
  const titulo = await nav.rodar(`() => document.querySelector('.tm-atv-lista .marcado .tm-escolha-titulo')?.textContent ?? document.querySelector('.tm-atv-lista .tm-escolha-titulo').textContent`);
  await nav.foto('professor-atividade');
  await apertar('Publicar');
  await nav.ate(`() => !document.querySelector('.tm-atv-lista')`, 'a atividade ser publicada');
  confere(quantos > 0, `professor publicou ${titulo}`);

  // a mesa já conta a atividade nova, sem recarregar a página
  await apertar('Visão geral');
  await ver('0 alunos, 1 atividade').then(() => confere(true, 'a visão geral conta a atividade publicada'), (e) => confere(false, 'a visão geral conta a atividade publicada', e.message));

  // a lista do banco é comprida e não pode apertar o botão de cima
  await apertar('Exercícios');
  const altura = await nav.ate(`() => document.querySelector('.pt-novo')?.offsetHeight`, 'o botão Novo exercício');
  confere(altura >= 30, 'o botão Novo exercício tem a altura dos outros', altura);
  await apertar('Visão geral');

  // o sino da mesa abre por cima de tudo e leva às notificações
  await nav.ate(`() => document.querySelector('.ms-lado .nt-sino-botao')`, 'o sino da mesa');
  const mesa = await nav.rodar(`() => location.pathname + location.search`);
  await nav.rodar(`() => { document.querySelector('.ms-lado .nt-sino-botao').click(); return true; }`);
  await esperar(500);
  confere((await naoCoberto('.nt-painel')) === 'ok', 'nada cobre o painel do sino na mesa', await naoCoberto('.nt-painel'));
  await nav.foto('professor-sino');
  await nav.rodar(`() => { document.querySelector('.nt-painel-pe').click(); return true; }`);
  await ver('Notificações');
  confere(true, 'o painel do sino leva à página de notificações');
  await nav.abrir(mesa);
  // mensagens: o editor abre e o menu de modelos fica por cima
  await nav.ate(`() => document.querySelector('.ms-nav')`, 'a mesa de novo', 15000);
  await apertar('Mensagens');
  await apertar('Nova mensagem');
  await nav.ate(`() => document.querySelector('.ed-area')`, 'o editor da mensagem');
  // o menu abre no aperto do ponteiro, como com o mouse de verdade
  await nav.rodar(`() => { const b = [...document.querySelectorAll('button')].find((x) => x.textContent.trim() === 'Usar modelo'); b.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, button: 0, pointerType: 'mouse' })); return true; }`);
  await nav.ate(`() => document.querySelector('[role=menu]')`, 'o menu de modelos');
  await esperar(300);
  confere((await naoCoberto('[role=menu]')) === 'ok', 'nada cobre o menu de modelos', await naoCoberto('[role=menu]'));
  await nav.rodar(`() => { document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true; }`);

  await nav.limparCookies();

  await nav.abrir('/editor/exemplos.js');
  await nav.abrir(`/editor/turmas.html#turma=${codigo}`);
  await escrever('Nome completo', 'Beto Reis');
  await escrever('E-mail', 'beto@aluno.br');
  await escrever('Senha, com', 'outra senha comprida 2');
  await apertar('Li e aceito').catch(() => {});
  await apertar('Criar a conta e entrar');
  await ver(titulo);
  await nav.foto('aluno-turma');
  confere(true, 'aluno criou a conta com o código e vê a atividade');
  // o aluno também tem o sino, e nada cobre o painel
  await nav.rodar(`() => { document.querySelector('.nt-sino-botao').click(); return true; }`);
  await esperar(500);
  confere((await naoCoberto('.nt-painel')) === 'ok', 'nada cobre o painel do sino do aluno', await naoCoberto('.nt-painel'));
  await nav.rodar(`() => { document.querySelector('.nt-sino-botao').click(); return true; }`);
  await nav.ate(`() => { const a = document.querySelector('a[href*="atividade="]'); a?.click(); return !!a; }`, 'o link da atividade');
  await nav.ate(`() => document.querySelector('#btEntregar')`, 'o editor abrir na atividade', 30000);
  await nav.ate(`() => document.querySelector('.cm-content')`, 'o editor');
  await nav.clicar('#btEntregar');
  await ver('nota', 30000);
  await esperar(600);
  await nav.foto('aluno-entrega');
  confere(true, 'aluno entregou pelo editor e recebeu a nota');
} catch (e) {
  confere(false, 'a aula pela rede', String(e.message || e));
  await nav?.foto('falhou').catch(() => {});
  if (nav) console.log((await nav.rodar(`() => document.body.innerText`).catch(() => '')).slice(0, 1500));
} finally {
  await nav?.fechar();
  servidor.kill();
  rmSync(pasta, { recursive: true, force: true });
}
console.log(falhas ? `${falhas} falha(s)` : 'turmas pela rede: tudo certo');
process.exit(falhas ? 1 : 0);
