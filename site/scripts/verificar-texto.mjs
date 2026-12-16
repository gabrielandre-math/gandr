// Confere o texto do site: sem travessão, meia-risca, ponto médio ou emoji,
// e sem as frases de efeito que fazem um texto parecer gerado.
//
// Uso: node scripts/verificar-texto.mjs

import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const raiz = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const alvos = ['index.html', 'LEIA-ME.md'];
const varrer = (pasta) =>
  readdirSync(pasta).flatMap((n) => {
    const p = join(pasta, n);
    if (statSync(p).isDirectory()) return n === 'trechos' || n === 'assets' ? [] : varrer(p);
    return /\.(ts|css)$/.test(n) ? [p] : [];
  });
const arquivos = [...alvos.map((a) => join(raiz, a)), ...varrer(join(raiz, 'src'))];

const proibidos = [
  [/—/, 'travessão'],
  [/–/, 'meia-risca'],
  [/·/, 'ponto médio'],
  [/\p{Extended_Pictographic}/u, 'emoji'],
  [/revolucion/i, 'revolucionar'],
  [/não é (só|apenas)/i, 'não é só X'],
  [/mergulh/i, 'mergulhar'],
  [/jornada/i, 'jornada'],
  [/desbloque/i, 'desbloquear'],
  [/potencializ/i, 'potencializar'],
  [/incrível|incríveis/i, 'incrível'],
  [/poderos[oa]/i, 'poderoso'],
  [/sem esforço/i, 'sem esforço'],
  [/do futuro/i, 'do futuro'],
  [/de ponta a ponta/i, 'de ponta a ponta'],
  [/não apenas|mais do que (um|uma)/i, 'não apenas X, mas Y'],
  [/pensad[oa]s? para/i, 'pensado para'],
  [/no coração d/i, 'no coração de'],
  [/fundamental|crucial|essencial/i, 'palavra de ênfase'],
  [/experiência (única|completa|incrível)/i, 'experiência única'],
  [/serve como|se destaca/i, 'serve como'],
  [/aprenda a pensar|vem depois\./i, 'frase de efeito'],
  [/elevar|transformar a forma/i, 'elevar'],
  [/de verdade\b/i, 'de verdade'],
  [/\bIA\b/, 'IA'],
  [/inteligência artificial/i, 'inteligência artificial'],
  [/open[ -]?source|código aberto|software livre/i, 'licença ainda não definida'],
];

let achados = 0;
for (const arq of arquivos) {
  let texto;
  try {
    texto = readFileSync(arq, 'utf8');
  } catch {
    continue;
  }
  texto.split('\n').forEach((linha, i) => {
    for (const [re, nome] of proibidos) {
      if (!nome) continue;
      if (re.test(linha)) {
        achados++;
        console.error(`${relative(raiz, arq)}:${i + 1}: ${nome}: ${linha.trim().slice(0, 100)}`);
      }
    }
  });
}
console.log(`${arquivos.length} arquivos lidos, ${achados} achados.`);
process.exit(achados ? 1 : 0);
