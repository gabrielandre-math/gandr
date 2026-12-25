// Roda os trechos no Gandr e grava dados.js com o que ele respondeu. Uso: node gerar-dados.mjs [caminho do gandr]
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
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

// a diagonal, passo a passo. Cada passo vira [linha, i, j, soma, leu uma casa],
// e a frase que a página monta com isso tem de ser igual à do gandr rastrear
const { fragmentoDoProjeto } = createRequire(import.meta.url)('../../web/compartilhar.js');
const base = ler('diagonal.gandr').trimEnd(), COND = 'i == j', valores = [...base.matchAll(/^ +\[([\d, ]+)\]/gm)].map((l) => l[1].split(', ').map(Number));
const casos = [];
for (const cond of [COND]) {
  const texto = base.replace(`se ${COND} `, `se ${cond} `), arq = path.join(os.tmpdir(), 'diagonal.gandr');
  fs.writeFileSync(arq, `${texto}\n`);
  let i = null, j = null, soma = 0;
  // as casas que entram na soma, ditas pelo próprio Gandr: uma casa com 0 entra, mas não muda a soma
  const espia = path.join(os.tmpdir(), 'espia.gandr');
  fs.writeFileSync(espia, `${texto.replace('soma += m[i][j];', 'escreva(i, j);')}\n`);
  const entram = roda(espia).trim().split('\n').slice(0, -1);
  const passos = [];
  for (const l of roda('rastrear', arq).trim().split('\n').slice(1)) {
    const [, n, frase] = /^\d+\. linha (\d+): (.*)$/.exec(l) ?? [], linha = n ? +n : 16;
    const criou = /^criou a variável `(\w+)` com (\d+)$/.exec(frase), mudou = /^a variável `soma` passou de (\d+) para (\d+)$/.exec(frase);
    if (criou?.[1] === 'i') { i = +criou[2]; j = null; } else if (criou?.[1] === 'j') j = +criou[2];
    else if (mudou) { if (+mudou[1] !== soma || +mudou[2] - soma !== valores[i][j]) throw new Error(l); soma = +mudou[2]; }
    else if (linha === 12) j = null; else if (linha === 11 || linha === 16) i = j = null;
    else if (linha !== 13 && !/^criou a variável `(m|soma)`/.test(frase)) throw new Error(`passo sem tradução: ${l}`);
    // a linha 13 dá um passo para comparar e outro para somar
    const antes = passos.at(-1), leu = linha === 13 && antes[0] === 13;
    if (mudou && !leu) throw new Error(l);
    passos.push([linha, i, j, soma, leu ? 1 : 0]);
  }
  const lidas = passos.filter((p) => p[4]).map((p) => `${p[1]} ${p[2]}`);
  if (lidas.join() !== entram.join()) throw new Error(`${cond}: ${lidas} e ${entram}`);
  const saida = roda(arq).trim();
  if (saida !== `Soma: ${soma}`) throw new Error(`${cond}: ${saida}, mas os passos somam ${soma}`);
  casos.push({ cond, passos });
}

const dados = {
  aluno: ler('aluno.gandr').trimEnd(),
  classes: roda('diagrama', 'classes', 'aluno.gandr').trimEnd(),
  idade: ler('idade.gandr').trimEnd(),
  idadeErro: roda('idade.gandr').trimEnd(),
  idadeCerta: ler('idade-certa.gandr').trimEnd(),
  idadeSaida: roda('idade-certa.gandr').trim(),
};
// o programa da cena dos mascotes: rodando até o fim e com o `ate` um a mais
const ponderada = ler('ponderada.gandr').trimEnd(), passou = path.join(os.tmpdir(), 'ponderada.gandr');
fs.writeFileSync(passou, `${ponderada.replace('0 ate 2', '0 ate 3')}\n`);
const mascotes = { codigo: ponderada.split('\n'), saida: roda('ponderada.gandr').trim(), erro: /erro\[E3007\]: (.+)/.exec(roda(passou))?.[1], soma: [] };
for (const l of roda('rastrear', 'ponderada.gandr').split('\n')) { const m = /^\d+\. linha 7: .*`soma` passou de (\S+) para (\S+)$/.exec(l.trim()); if (m) mascotes.soma.push(m[2]); }
if (mascotes.saida !== 'Média: 6.6' || mascotes.soma.join() !== '7.0,25.0,33.0' || !/posição 3 fora dos limites/.test(mascotes.erro)) throw new Error(`a cena dos mascotes não bate com o Gandr: ${JSON.stringify(mascotes)}`);
const diagonal = JSON.stringify({ codigo: base.split('\n'), m: valores, casos });
fs.writeFileSync(path.join(aqui, 'dados.js'), `// Gerado por gerar-dados.mjs: respostas do próprio Gandr.\nwindow.DADOS = ${JSON.stringify(dados, null, 2)};\nwindow.DADOS.diagonal = ${diagonal};\nwindow.DADOS.mascotes = ${JSON.stringify(mascotes)};\n`);
console.log(casos.map((c) => `${c.cond}: ${c.passos.at(-1)[3]}, ${c.passos.filter((p) => p[4]).length} casas, ${c.passos.length} passos`).join('; '));

// os programas da parte de assistir: exemplos.js leva o código, e cada .json, a execução gravada pelo motor do editor
// (precisa de web/dist, feito por web/montar.sh)
const EXEMPLOS = [['ordenacao', 'Ordenação por troca'], ['busca', 'Busca binária'], ['fatorial', 'Recursão'], ['arvore', 'Árvore de busca'], ['grafo', 'Grafo com fila'], ['pilha', 'Pilha'], ['objetos', 'Objetos']];
const exemplos = [];
for (const [arq, nome] of EXEMPLOS) {
  const de = path.join(aqui, 'assistir', `${arq}.gandr`), codigo = fs.readFileSync(de, 'utf8').trimEnd();
  execFileSync(process.execPath, [path.join(aqui, '../../web/imersivo/gravar.mjs'), de, path.join(aqui, 'assistir', `${arq}.json`)]);
  const link = await fragmentoDoProjeto({ nome, principal: `${arq}.gandr`, arquivos: [{ nome: `${arq}.gandr`, texto: `${codigo}\n` }] });
  exemplos.push({ arq, nome, codigo, link: `#${String(link).replace(/^#/, '')}` });
}
fs.writeFileSync(path.join(aqui, 'exemplos.js'), `// Gerado por gerar-dados.mjs: os programas da parte de assistir.\nwindow.EXEMPLOS = ${JSON.stringify(exemplos, null, 1)};\n`);
