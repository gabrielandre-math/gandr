// Junta num texto só os avisos de direitos autorais e as licenças das
// bibliotecas de outros autores que vão dentro do que o Gandr distribui.
//
//   node licencas/gerar.mjs gandr ALVO saida.txt   o comando do terminal
//   node licencas/gerar.mjs app   ALVO saida.txt   o app de computador, com o comando e o editor
//   node licencas/gerar.mjs web   -    saida.txt   o editor web
//
// ALVO é o do Rust, como x86_64-pc-windows-msvc: cada sistema leva bibliotecas
// diferentes. A lista vem do Cargo e do package-lock.json na hora, e por isso
// está sempre certa; o arquivo gerado não fica no repositório.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const raiz = join(dirname(fileURLToPath(import.meta.url)), '..');
const [tipo, alvo, saida] = process.argv.slice(2);
if (!['gandr', 'app', 'web'].includes(tipo) || !saida) {
  console.error('uso: node licencas/gerar.mjs gandr|app|web ALVO saida.txt');
  process.exit(2);
}

/** Os arquivos de licença e de aviso que o pacote traz. */
function textos(pasta) {
  if (!existsSync(pasta)) return [];
  return readdirSync(pasta)
    .filter((n) => /^(licen[cs]e|copying|notice|unlicense|copyright)/i.test(n) && statSync(join(pasta, n)).isFile())
    .sort()
    .map((n) => readFileSync(join(pasta, n), 'utf8').replace(/\r\n/g, '\n').trim());
}

/** As bibliotecas Rust que entram no executável (nem as de teste, nem as de montagem). */
function doCargo(manifesto) {
  const m = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--filter-platform', alvo, '--manifest-path', join(raiz, manifesto)],
    { encoding: 'utf8', maxBuffer: 1 << 28 }));
  const pacotes = new Map(m.packages.map((p) => [p.id, p]));
  const nos = new Map(m.resolve.nodes.map((n) => [n.id, n]));
  const vistos = new Set();
  const fila = [m.packages.find((p) => p.name === (manifesto === 'Cargo.toml' ? 'gandr_cli' : 'gandr_desktop')).id];
  while (fila.length) {
    const id = fila.pop();
    if (vistos.has(id)) continue;
    vistos.add(id);
    for (const d of nos.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) fila.push(d.pkg);
  }
  return [...vistos].map((id) => pacotes.get(id)).filter((p) => p.source).map((p) => ({
    nome: `${p.name} ${p.version}`,
    licenca: p.license || 'ver o texto',
    autores: p.authors.map((a) => a.replace(/\s*<.*?>/, '')).join(', '),
    endereco: p.repository || p.homepage || `https://crates.io/crates/${p.name}`,
    textos: textos(dirname(p.manifest_path)),
  }));
}

/** As bibliotecas JavaScript que o editor leva. */
function doNpm() {
  const { packages } = JSON.parse(readFileSync(join(raiz, 'web/ui/package-lock.json'), 'utf8'));
  return Object.entries(packages).filter(([k, v]) => k && !v.dev).map(([k, v]) => {
    const pasta = join(raiz, 'web/ui', k);
    if (!existsSync(pasta)) {
      if (v.optional) return null;
      throw new Error(`falta ${k}: rode npm ci em web/ui`);
    }
    const p = JSON.parse(readFileSync(join(pasta, 'package.json'), 'utf8'));
    const repo = typeof p.repository === 'string' ? p.repository : p.repository?.url;
    return {
      nome: `${p.name} ${p.version}`,
      licenca: p.license || 'ver o texto',
      autores: typeof p.author === 'string' ? p.author.replace(/\s*<.*?>/, '') : p.author?.name || '',
      endereco: repo?.replace(/^git\+/, '').replace(/\.git$/, '') || `https://www.npmjs.com/package/${p.name}`,
      textos: textos(pasta),
    };
  }).filter(Boolean);
}

const lista = [];
if (tipo !== 'web') lista.push(...doCargo('Cargo.toml'));
if (tipo === 'app') lista.push(...doCargo('desktop/src-tauri/Cargo.toml'));
if (tipo !== 'gandr') {
  lista.push(...doNpm());
  lista.push({ nome: 'Onest', licenca: 'OFL-1.1', autores: 'The Onest Project Authors', endereco: 'https://github.com/googlefonts/onest', textos: textos(join(raiz, 'web/fontes')).concat(readFileSync(join(raiz, 'web/fontes/OFL.txt'), 'utf8').trim()) });
  lista.push({ nome: '@lobehub/icons-static-svg 1.101.0', licenca: 'MIT', autores: 'LobeHub', endereco: 'https://github.com/lobehub/lobe-icons', textos: [] });
}
const unicos = [...new Map(lista.map((p) => [p.nome, p])).values()].sort((a, b) => a.nome.localeCompare(b.nome, 'en'));

// O mesmo texto (a Apache 2.0 inteira, por exemplo) aparece uma vez, com um número.
const numeros = new Map();
const chave = (t) => t.replace(/\s+/g, ' ');
for (const p of unicos) for (const t of p.textos) if (!numeros.has(chave(t))) numeros.set(chave(t), { n: numeros.size + 1, t });

const linha = '='.repeat(78);
let s = `Gandr
Copyright (c) 2026 Gabriel André de Lima Silva

O código do Gandr está sob a Mozilla Public License 2.0, e está todo em
https://github.com/gabrielandre-math/gandr

Este programa leva dentro dele as ${unicos.length} bibliotecas abaixo, cada uma com a sua
licença. O código de cada uma está no endereço ao lado do nome. Os números
apontam para os textos no fim do arquivo.
${tipo === 'app' && alvo.includes('linux') ? `
O AppImage leva também bibliotecas do sistema, como a WebKitGTK e a GTK, sob a
LGPL 2.1. Elas ficam em arquivos separados, que podem ser trocados, e o código
está nos repositórios do Ubuntu 22.04 (packages.ubuntu.com).
` : ''}
${linha}
BIBLIOTECAS
${linha}

`;
for (const p of unicos) {
  s += `${p.nome}\n  Licença: ${p.licenca}\n`;
  if (p.autores) s += `  Autores: ${p.autores}\n`;
  s += `  ${p.endereco}\n`;
  if (p.textos.length) s += `  Textos: ${[...new Set(p.textos.map((t) => numeros.get(chave(t)).n))].join(', ')}\n`;
  s += '\n';
}
s += `${linha}\nTEXTOS\n${linha}\n\n[MPL 2.0, a licença do Gandr]\n\n${readFileSync(join(raiz, 'LICENSE'), 'utf8').trim()}\n`;
for (const { n, t } of numeros.values()) s += `\n${linha}\n[${n}]\n\n${t}\n`;
writeFileSync(saida, s);

const proibidas = unicos.filter((p) => /\b(A?GPL|SSPL|BUSL)/.test(p.licenca) && !/ OR |\//.test(p.licenca));
if (proibidas.length) {
  console.error(`licença que não combina com a MPL 2.0: ${proibidas.map((p) => `${p.nome} (${p.licenca})`).join(', ')}`);
  process.exit(1);
}
const sem = unicos.filter((p) => !p.textos.length);
console.log(`${saida}: ${unicos.length} bibliotecas, ${numeros.size} textos, ${Math.round(s.length / 1024)} KB${sem.length ? `; sem texto no pacote: ${sem.map((p) => p.nome).join(', ')}` : ''}`);
