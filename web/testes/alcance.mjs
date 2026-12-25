#!/usr/bin/env node
// Até onde o Assistir vai: roda o catálogo de algoritmos (web/testes/catalogo, escritos do jeito
// que aluno escreve) e confere que cada um vira uma cena inteira no computador e no telefone.
//   sh web/montar.sh && node web/testes/alcance.mjs [familia ou pedaço do nome] [--tudo]
// Sem `--tudo`, olha até 60 momentos de cada programa.
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { availableParallelism, tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads';

const web = join(import.meta.dirname, '..');
const catalogo = join(import.meta.dirname, 'catalogo');

if (isMainThread) {
  const quais = process.argv.slice(2).filter((a) => !a.startsWith('--'));
  const pasta = mkdtempSync(join(tmpdir(), 'alcance-'));
  const motor = join(pasta, 'motor.mjs');
  await createRequire(join(web, 'ui/package.json'))('esbuild').build({
    stdin: { contents: ['acontecimentos', 'arranjo', 'cena', 'gravar', 'letras', 'rastro'].map((n) => `export * from './${n}';`).join(''), resolveDir: join(web, 'ui/src/imersivo'), loader: 'ts' },
    bundle: true, format: 'esm', outfile: motor, logLevel: 'error',
  });
  const fila = readdirSync(catalogo).flatMap((d) => readdirSync(join(catalogo, d)).filter((f) => f.endsWith('.gandr')).map((f) => `${d}/${f.slice(0, -6)}`)).filter((p) => !quais.length || quais.some((q) => p.includes(q)));
  const total = fila.length;
  const falhas = [];
  await Promise.all(Array.from({ length: Math.min(4, availableParallelism(), total) }, () => new Promise((ok, erro) => {
    const w = new Worker(import.meta.filename, { workerData: { motor, tudo: process.argv.includes('--tudo') } });
    const proximo = () => (fila.length ? w.postMessage(fila.shift()) : w.terminate().then(ok));
    w.on('error', erro).on('message', (r) => {
      if (r) {
        for (const x of r.falhas) falhas.push(`${r.p}: ${x}`);
      }
      proximo();
    });
  })));
  rmSync(pasta, { recursive: true, force: true });
  for (const f of falhas) console.error(`FALHOU ${f}`);
  console.log(`${total} programas do catálogo viram cena; ${falhas.length} falhas`);
  process.exit(falhas.length ? 1 : 0);
}

const m = await import(pathToFileURL(workerData.motor).href);
const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist/gandr.wasm'))));
const medir = (s, t) => s.length * t * 0.55;
const TELAS = { computador: m.telaDoPalco(1440, 860), telefone: m.telaDoPalco(390, 780) };
const quebrado = (ts) => ts.some((t) => Object.values(t).some((v) => typeof v === 'number' && !Number.isFinite(v)));

async function olhar(p) {
  const falhas = new Map();
  const falhou = (o) => (f) => falhas.has(o) || falhas.set(o, `${o}: ${f}`);
  const arquivo = join(catalogo, `${p}.gandr`);
  const codigo = readFileSync(arquivo, 'utf8');
  const entrada = arquivo.replace('.gandr', '.entrada');
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, existsSync(entrada) ? readFileSync(entrada, 'utf8') : '', 0, 7);
  if (!r.compilou || !r.total) return { p, falhas: ['não compila'] };
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const evs = m.acontecimentos(trecho);
  const linhas = m.linhasDe(trecho);
  for (const e of evs) {
    const frase = e.frase.join('').trim();
    if (!frase || /undefined|NaN|\[object|<\S+ #\d+>/.test(frase)) falhou('frase')(JSON.stringify(e.frase));
    // o mesmo valor antes e depois não é mudança
    const era = /era (\S+) e agora é (\S+)\.$/.exec(frase);
    if (era && era[1] === era[2]) falhou('frase')(frase);
  }
  const salto = workerData.tudo ? 1 : Math.max(1, Math.floor(evs.length / 60));
  for (const [onde, tela] of Object.entries(TELAS)) {
    const vista = m.vistaDe(tela);
    const arranjo = m.arranjar(m.passosComFim(trecho), vista);
    for (let i = 0; i < evs.length; i += salto) {
      const e = evs[i];
      const aqui = `acontecimento ${i + 1}, ${e.frase[0]}`;
      const atores = arranjo.atores(e.para);
      if (!atores.size) falhou(`${onde}, tela vazia`)(aqui);
      if (onde === 'computador' && arranjo.camera(e.para).passeia) falhou(`${onde}, a cena não cabe`)(aqui);
      if (quebrado(m.quadro(arranjo, e, 0.7, linhas(e.arquivo)[e.linha - 1] ?? '', { tema: m.TEMAS.escuro, tela, medir }))) falhou(`${onde}, posição sem número`)(aqui);
    }
  }
  return { p, falhas: [...falhas.values()] };
}

parentPort.on('message', async (p) => parentPort.postMessage(await olhar(p).catch((e) => ({ p, falhas: [String(e.stack ?? e).split('\n').slice(0, 2).join(' ')] }))));
parentPort.postMessage(null);
