#!/usr/bin/env node
// Junta a prévia do modo imersivo num arquivo só, sem instalar nada:
//   node web/imersivo/montar.mjs saida.html
// Os rastros em rastros/ são execuções reais dos programas em programas/.
import fs from 'node:fs';
import path from 'node:path';
import { stripTypeScriptTypes } from 'node:module';

const aqui = import.meta.dirname;
const fonte = path.join(aqui, '../ui/src/imersivo');
const ler = (f) => fs.readFileSync(f, 'utf8');
const modulos = ['rastro', 'acontecimentos', 'arranjo', 'pintor', 'cena', 'palco'].map((n) =>
  stripTypeScriptTypes(ler(`${fonte}/${n}.ts`)).replace(/^import[\s\S]*?from '[^']+';\n/gm, '').replace(/^export (?=(function|const|let|class|type|interface))/gm, '').replace(/[ \t]+$/gm, '').replace(/\n{3,}/g, '\n\n'));
const letras = path.join(aqui, '../../site/proposta/fontes');
const fonteCss = (nome, arquivo) => `@font-face { font-family: '${nome}'; font-weight: 100 900; font-display: block; src: url(data:font/woff2;base64,${fs.readFileSync(`${letras}/${arquivo}`).toString('base64')}) format('woff2'); }`;
const rastros = Object.fromEntries(fs.readdirSync(`${aqui}/rastros`).filter((f) => f.endsWith('.json')).map((f) => [f.slice(0, -5), JSON.parse(ler(`${aqui}/rastros/${f}`))]));
const trocas = {
  '/*FONTES*/': [fonteCss('Onest', 'Onest-wght-latin.woff2'), fonteCss('JetBrains Mono Variable', 'jetbrains-mono-latin-wght-normal.woff2')].join('\n'),
  '/*PALCO*/': ler(`${fonte}/palco.css`),
  '/*RASTROS*/': JSON.stringify(rastros).replaceAll('<', '\\u003c'),
  '/*MODULOS*/': modulos.join('\n'),
};
let html = ler(`${aqui}/previa.html`);
for (const [k, v] of Object.entries(trocas)) html = html.replace(k, () => v);
const saida = process.argv[2] || path.join(aqui, 'previa-montada.html');
fs.writeFileSync(saida, html);
console.log(`${saida}: ${Math.round(html.length / 1024)} KB`);
