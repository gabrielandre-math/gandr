// O editor sem internet, num navegador de verdade: abre com o site fora do ar
// depois da primeira visita e passa para a versão nova sem prender ninguém na
// velha nem perder o código.
//
//   sh web/montar.sh
//   node web/testes/offline.mjs [pasta-das-capturas]
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const pasta = join(mkdtempSync(join(tmpdir(), 'gandr-offline-')), 'site');
cpSync(join(web, 'dist'), pasta, { recursive: true });

// com `teste.preso`, a página se comporta como no WebKit com a fila de registros presa
const PRESO = `<script>if (localStorage.getItem('teste.preso')) {
  const nunca = () => new Promise(() => undefined);
  ServiceWorkerContainer.prototype.register = nunca;
  ServiceWorkerRegistration.prototype.update = nunca;
  ServiceWorkerRegistration.prototype.unregister = nunca;
}</script>`;
const inicial = join(pasta, 'index.html');
writeFileSync(inicial, readFileSync(inicial, 'utf8').replace('<title>', () => `${PRESO}<title>`));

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

/** Uma versão nova no ar: o título muda, e com ele a soma dos arquivos. */
function publicar(nome) {
  const pagina = join(pasta, 'index.html');
  writeFileSync(pagina, readFileSync(pagina, 'utf8').replace(/<title>[^<]*<\/title>/, `<title>${nome}</title>`));
  execFileSync(process.execPath, [join(web, 'offline.mjs'), pasta]);
  return JSON.parse(readFileSync(join(pasta, 'versao.json'), 'utf8')).versao;
}

const nav = await abrirNavegador({ capturas: process.argv[2] || '', porta: 8150, pasta });
const pronto = () => nav.ate(`() => document.querySelector('.versao:last-child') && document.querySelector('.cm-content')`, 'o editor abrir', 30000);
const titulo = () => nav.rodar(`() => document.title`);
const naTela = () => nav.rodar(`() => [...document.querySelectorAll('.cm-line')].map((l) => l.textContent).join('\\n')`);
const guardada = (v) => nav.ate(`async (v) => { const c = await caches.open('gandr-editor-' + v); return (await c.keys()).length > 50 && !!navigator.serviceWorker.controller; }`, 'a cópia do editor ficar pronta', 30000, v);

try {
  const primeira = publicar('versão 1');
  await nav.abrir('/?offline');
  await nav.rodar(`() => localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true }))`);
  await nav.abrir('/?offline');
  await pronto();
  await guardada(primeira);

  await cenario('sem internet', async () => {
    await nav.clicar('.cm-content');
    await nav.acorde('\uE009', 'a');
    await nav.teclar('escreva(6 * 7);');
    await esperar(800);
    nav.derrubarSite();
    await nav.abrir('/?offline');
    await pronto();
    confere((await naTela()).includes('6 * 7'), 'o código está lá');
    await nav.clicar('#btExecutar');
    await nav.ate(`() => document.body.innerText.includes('42')`, 'o programa rodar sem internet');
    await nav.clicar('#btExercicios');
    await nav.ate(`() => document.querySelector('.ap-exercicio')`, 'os exercícios abrirem sem internet');
    await nav.foto('sem-internet');
    confere(true, 'editor, execução e exercícios sem internet');
  });

  await cenario('versão nova ao abrir', async () => {
    const segunda = publicar('versão 2');
    await nav.subirSite();
    await nav.abrir('/?offline');
    await nav.ate(`() => document.title === 'versão 2'`, 'a página trocar sozinha para a versão nova', 30000);
    await pronto();
    await guardada(segunda);
    confere((await naTela()).includes('6 * 7'), 'o código continua depois da troca');
  });

  await cenario('versão nova com a pessoa digitando', async () => {
    await nav.clicar('.cm-content');
    await nav.teclar(' ');
    const terceira = publicar('versão 3');
    await nav.rodar(`async () => { await (await navigator.serviceWorker.getRegistration()).update(); }`);
    await nav.ate(`() => document.querySelector('#faixaVersao')`, 'o aviso da versão nova', 30000);
    confere((await titulo()) === 'versão 2', 'ninguém recarrega a página de quem está digitando');
    await esperar(400);
    await nav.foto('versao-nova');
    await nav.clicar('#btAtualizarEditor');
    await nav.ate(`() => document.title === 'versão 3'`, 'trocar de versão pelo botão', 30000);
    await pronto();
    await guardada(terceira);
    await nav.ate(`async () => (await caches.keys()).length === 1`, 'a cópia velha sair');
    confere((await naTela()).includes('6 * 7'), 'o código continua');
  });

  await cenario('registro preso no navegador não prende ninguém na versão antiga', async () => {
    const quarta = publicar('versão 4');
    await nav.rodar(`() => localStorage.setItem('teste.preso', '1')`);
    await nav.abrir('/?offline');
    confere((await titulo()) === 'versão 3', 'a cópia antiga responde primeiro');
    await nav.ate(`() => document.title === 'versão 4'`, 'a página vir da rede com o registro preso', 60000);
    await pronto();
    confere((await naTela()).includes('6 * 7'), 'o código continua');
    await nav.rodar(`() => localStorage.removeItem('teste.preso')`);
    await nav.abrir('/?offline');
    await pronto();
    await guardada(quarta);
    confere(true, 'com o registro solto, a cópia volta');
  });

  await cenario('offline.js com defeito não prende ninguém', async () => {
    publicar('versão 5');
    writeFileSync(join(pasta, 'offline.js'), 'isto não é um programa(');
    await nav.abrir('/?offline');
    await nav.ate(`() => document.title === 'versão 5'`, 'a página sair da cópia e vir da rede', 30000);
    await pronto();
    confere((await naTela()).includes('6 * 7'), 'o código continua');
  });
} finally {
  await nav.fechar();
  rmSync(dirname(pasta), { recursive: true, force: true });
}
console.log(falhas ? `${falhas} de ${total} conferências falharam` : `offline: ${total} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
