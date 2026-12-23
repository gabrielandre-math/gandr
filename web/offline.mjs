// Escreve em web/dist o offline.js com a versão e a lista de arquivos, e o
// versao.json que a página confere na rede. Chamado por web/montar.sh.
//
//   node web/offline.mjs [pasta]
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const dist = process.argv[2] || join(aqui, 'dist');
// a plataforma de turmas só funciona com o servidor dela, e estes dois são da própria troca de versão
const DE_FORA = /^(painel\.|turmas\.|assets\/painel-|offline\.js$|versao\.json$)/;

const arquivos = readdirSync(dist, { recursive: true, withFileTypes: true })
  .filter((d) => d.isFile())
  .map((d) => relative(dist, join(d.parentPath ?? d.path, d.name)).split(sep).join('/'))
  .filter((a) => !DE_FORA.test(a))
  .sort();

const modelo = readFileSync(join(aqui, 'offline.js'), 'utf8');
const soma = createHash('sha256').update(modelo);
for (const a of arquivos) soma.update(a).update('\0').update(readFileSync(join(dist, a)));
const versao = soma.digest('hex').slice(0, 16);

const pronto = modelo
  .replace("const VERSAO = 'desenvolvimento';", `const VERSAO = '${versao}';`)
  .replace('const ARQUIVOS = [];', `const ARQUIVOS = ${JSON.stringify(arquivos.map((a) => encodeURI(a)))};`);
if (!pronto.includes(versao) || pronto.includes('ARQUIVOS = [];')) throw new Error('web/offline.js mudou de forma: a versão não foi escrita');
writeFileSync(join(dist, 'offline.js'), pronto);
writeFileSync(join(dist, 'versao.json'), JSON.stringify({ versao }) + '\n');
console.log(`sem internet: ${arquivos.length} arquivos, versão ${versao}`);
