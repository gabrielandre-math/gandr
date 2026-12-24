#!/usr/bin/env node
// Grava a execução de um programa num JSON, para uma página mostrar a cena sem baixar o Gandr:
//   sh web/montar.sh
//   node web/imersivo/gravar.mjs programa.gandr gravacao.json [arquivo-com-a-entrada]
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';

const web = join(import.meta.dirname, '..');
const [programa, saida, entrada] = process.argv.slice(2);
if (!saida) {
  console.error('uso: node web/imersivo/gravar.mjs programa.gandr gravacao.json [entrada.txt]');
  process.exit(2);
}
const { guardar } = await import(join(web, 'dist/imersivo.js'));
const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist/gandr.wasm'))));
const codigo = readFileSync(programa, 'utf8');
const r = gandr.viagemGravar({ principal: 'principal.gandr', arquivos: { 'principal.gandr': codigo } }, entrada ? readFileSync(entrada, 'utf8') : '', 0, 7);
if (!r.compilou) {
  for (const d of r.diagnosticos) console.error(`linha ${d.linha}: ${d.mensagem}`);
  process.exit(1);
}
const texto = JSON.stringify(await guardar((de, quantos) => gandr.viagemCenas(de, quantos), r, codigo));
writeFileSync(saida, texto);
console.log(`${saida}: ${r.total} passos, ${Math.round(texto.length / 1024)} KB`);
