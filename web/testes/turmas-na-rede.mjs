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

try {
  confere(site && !/localhost/.test(site), 'o endereço é o do computador na rede', site ?? saida);
  nav = await abrirNavegador({ capturas: process.argv[3] || '', porta: 8160, site: `${site}/` });

  await nav.abrir(link);
  await escrever('Senha, com', 'uma senha comprida 1');
  await escrever('Senha de novo', 'uma senha comprida 1');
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

  await nav.limparCookies();

  await nav.abrir('/editor/exemplos.js');
  await nav.abrir(`/editor/turmas.html#turma=${codigo}`);
  await escrever('Nome completo', 'Beto Reis');
  await escrever('E-mail', 'beto@aluno.br');
  await escrever('Senha, com', 'outra senha comprida 2');
  await apertar('Li e aceito').catch(() => {});
  await apertar('Criar a conta de aluno');
  await ver(titulo);
  await nav.foto('aluno-turma');
  confere(true, 'aluno criou a conta com o código e vê a atividade');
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
