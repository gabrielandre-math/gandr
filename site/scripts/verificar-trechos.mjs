// Confere que cada trecho do site ainda roda no Gandr com a saída mostrada.
//
// Para cada .gandr com um .saida ao lado, roda o Gandr na pasta do arquivo e
// compara. Para cada .classes.mmd e .fluxo.mmd, gera o diagrama de novo. O
// executável vem de GANDR ou de ../target/release/gandr (cargo build --release).
//
// Uso: node scripts/verificar-trechos.mjs

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '..');
const trechos = join(raiz, 'src', 'trechos');
const gandr = process.env.GANDR ?? resolve(raiz, '..', 'target', 'release', 'gandr');

if (!existsSync(gandr)) {
  console.error(`Não achei o Gandr em ${gandr}. Rode "cargo build --release" na raiz ou defina GANDR.`);
  process.exit(1);
}

const arquivos = (pasta) =>
  readdirSync(pasta).flatMap((n) => {
    const p = join(pasta, n);
    return statSync(p).isDirectory() ? arquivos(p) : [p];
  });

const rodar = (args, cwd) => {
  try {
    return execFileSync(gandr, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  } catch (e) {
    return (e.stdout ?? '') + (e.stderr ?? '');
  }
};
const limpo = (s) => s.replace(/\r\n/g, '\n').replace(/\s+$/, '');

let falhas = 0;
let conferidos = 0;
const falhou = (nome, esperado, obtido) => {
  falhas++;
  console.error(`\n[falhou] ${nome}\n--- esperado\n${esperado}\n--- obtido\n${obtido}`);
};

for (const arq of arquivos(trechos)) {
  const pasta = dirname(arq);
  const nome = basename(arq);
  if (nome.endsWith('.gandr')) {
    const saida = arq.replace(/\.gandr$/, '.saida');
    if (!existsSync(saida)) continue;
    const obtido = limpo(rodar([nome], pasta));
    const esperado = limpo(readFileSync(saida, 'utf8'));
    conferidos++;
    if (obtido !== esperado) falhou(arq, esperado, obtido);
  }
  const diag = /^(.*)\.(classes|fluxo)\.mmd$/.exec(nome);
  if (diag) {
    const fonte = `${diag[1]}.gandr`;
    const args = ['diagrama', diag[2], fonte];
    if (diag[2] === 'fluxo') args.push('buscaBinaria');
    const obtido = limpo(rodar(args, pasta));
    const esperado = limpo(readFileSync(arq, 'utf8'));
    conferidos++;
    if (obtido !== esperado) falhou(arq, esperado, obtido);
  }
}

// A demonstração do topo digita hero-erro/conta.gandr e troca só a última
// linha para chegar em hero/conta.gandr.
{
  const a = readFileSync(join(trechos, 'hero-erro', 'conta.gandr'), 'utf8').trimEnd().split('\n');
  const b = readFileSync(join(trechos, 'hero', 'conta.gandr'), 'utf8').trimEnd().split('\n');
  const iguais = a.length === b.length && a.slice(0, -1).every((l, i) => l === b[i]);
  conferidos++;
  if (!iguais) falhou('hero e hero-erro', 'só a última linha diferente', 'outras linhas mudaram');
}

console.log(`${conferidos} trechos conferidos, ${falhas} com diferença.`);
process.exit(falhas ? 1 : 0);
