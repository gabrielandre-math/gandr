// Compila o Gandr para WebAssembly (crate gandr_web, o mesmo do editor web) e
// copia o gandr.wasm para src/assets/, de onde o editor do topo o carrega.
//
// Uso: node scripts/preparar-wasm.mjs   (roda sozinho antes de npm run build)
// Precisa do alvo: rustup target add wasm32-unknown-unknown

import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, statSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const site = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const raiz = resolve(site, '..');
const alvoDir = process.env.CARGO_TARGET_DIR ?? resolve(raiz, 'target');
const wasm = resolve(alvoDir, 'wasm32-unknown-unknown', 'web', 'gandr_web.wasm');
const destino = resolve(site, 'src', 'assets', 'gandr.wasm');

try {
  execFileSync(
    'cargo',
    ['build', '--manifest-path', resolve(raiz, 'Cargo.toml'), '-p', 'gandr_web', '--target', 'wasm32-unknown-unknown', '--profile', 'web'],
    { stdio: 'inherit' },
  );
} catch {
  console.error('Não consegui compilar o gandr_web. Instale o alvo com "rustup target add wasm32-unknown-unknown".');
  process.exit(1);
}
if (!existsSync(wasm)) {
  console.error(`O cargo terminou, mas não achei ${wasm}.`);
  process.exit(1);
}
mkdirSync(dirname(destino), { recursive: true });
copyFileSync(wasm, destino);
console.log(`gandr.wasm copiado para src/assets/ (${statSync(destino).size} bytes)`);
