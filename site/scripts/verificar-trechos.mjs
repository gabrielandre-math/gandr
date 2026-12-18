// Confere que cada trecho do site ainda roda no Gandr com a saída mostrada.
//
// Para cada .gandr com um .saida ao lado, roda o Gandr na pasta do arquivo e
// compara. Para cada .classes.mmd e .fluxo.mmd, gera o diagrama de novo. O
// executável vem de GANDR ou de ../target/release/gandr (cargo build --release).
//
// Em src/trechos/comandos, cada .cmd tem os comandos de um cartão da seção
// Terminal (um por linha) e o .resultado ao lado guarda o que o terminal
// mostra. Os comandos rodam numa cópia da pasta, fora de src. Tempos em ms e
// tamanhos em KiB mudam de uma máquina para outra e não entram na comparação.
//
// Uso: node scripts/verificar-trechos.mjs [--gravar]
//   --gravar  regrava os .resultado com a saída de agora

import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, rmSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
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

const rodar = (args, cwd, programa = gandr) => {
  try {
    return execFileSync(programa, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  } catch (e) {
    return (e.stdout ?? '') + (e.stderr ?? '');
  }
};
const gravar = process.argv.includes('--gravar');
// No terminal aparecem as duas saídas, a normal e a de erro.
const terminal = (args, cwd, programa) => {
  const r = spawnSync(programa, args, { cwd, encoding: 'utf8' });
  return (r.stdout ?? '') + (r.stderr ?? '');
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
  const diag = /^(.*)\.(classes|fluxo|sequencia)\.mmd$/.exec(nome);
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

// Os cartões da seção Terminal
{
  const origem = join(trechos, 'comandos');
  const copia = mkdtempSync(join(tmpdir(), 'gandr-comandos-'));
  cpSync(origem, copia, { recursive: true });
  const variavel = (t) => t.replace(/\d+([.,]\d+)? ms\b/g, '? ms').replace(/\d+ KiB/g, '? KiB');
  for (const nome of readdirSync(origem).filter((n) => n.endsWith('.cmd')).sort()) {
    const comandos = readFileSync(join(origem, nome), 'utf8').trim().split('\n');
    const partes = comandos.map((linha) => {
      const [prog, ...args] = linha.trim().split(/\s+/);
      const saida = terminal(args, copia, prog === 'gandr' ? gandr : join(copia, prog));
      return `$ ${linha.trim()}\n${limpo(saida)}`;
    });
    const obtido = partes.join('\n\n');
    const arqResultado = join(origem, nome.replace(/\.cmd$/, '.resultado'));
    conferidos++;
    if (gravar) {
      writeFileSync(arqResultado, obtido + '\n');
      continue;
    }
    const esperado = existsSync(arqResultado) ? limpo(readFileSync(arqResultado, 'utf8')) : '';
    if (variavel(obtido) !== variavel(esperado)) falhou(arqResultado, esperado, obtido);
  }
  rmSync(copia, { recursive: true, force: true });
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
