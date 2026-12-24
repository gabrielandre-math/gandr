// Roda os trechos no Gandr e grava dados.js com o que ele respondeu. Uso: node gerar-dados.mjs [caminho do gandr]
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = path.dirname(fileURLToPath(import.meta.url));
const trechos = path.join(aqui, 'trechos');
const gandr = path.resolve(process.argv[2] ?? path.join(aqui, '../../target/release/gandr'));
const ler = (a) => fs.readFileSync(path.join(trechos, a), 'utf8');
const roda = (...args) => {
  try {
    return execFileSync(gandr, args, { cwd: trechos, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  } catch (e) {
    return (e.stdout ?? '') + (e.stderr ?? '');
  }
};

globalThis.window = {};
await import('./programas.js');
for (const [nome, arq] of [['java', 'Media.java'], ['gandr', 'media.gandr'], ['cs', 'Media.cs'], ['python', 'media.py']]) {
  const montado = window.PROGRAMAS[nome].map(([r, ps]) => '    '.repeat(r) + ps.map((p) => p[1]).join('')).join('\n') + '\n';
  if (montado !== ler(arq)) throw new Error(`programas.js não bate com trechos/${arq}`);
}

const passos = [];
for (const l of roda('rastrear', 'maior-errado.gandr').split('\n')) {
  const m = /^\d+\. linha (\d+): (.*)$/.exec(l);
  if (m) passos.push({ linha: +m[1], frase: m[2] });
}
if (ler('maior.gandr') !== ler('maior-errado.gandr').replace('nota < maior', 'nota > maior')) throw new Error('maior.gandr só pode mudar o sinal');

const dados = {
  passos,
  saidaErrada: roda('maior-errado.gandr').trim(),
  saidaCerta: roda('maior.gandr').trim(),
  aluno: ler('aluno.gandr').trimEnd(),
  classes: roda('diagrama', 'classes', 'aluno.gandr').trimEnd(),
  idade: ler('idade.gandr').trimEnd(),
  idadeErro: roda('idade.gandr').trimEnd(),
  idadeCerta: ler('idade-certa.gandr').trimEnd(),
  idadeSaida: roda('idade-certa.gandr').trim(),
};
fs.writeFileSync(path.join(aqui, 'dados.js'), `// Gerado por gerar-dados.mjs: respostas do próprio Gandr.\nwindow.DADOS = ${JSON.stringify(dados, null, 2)};\n`);
console.log(`${passos.length} passos, "${dados.saidaErrada}" e "${dados.saidaCerta}"`);
