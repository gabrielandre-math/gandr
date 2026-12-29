// A letra se lê em todas as cores do editor: contraste de 4,5 para 1 (WCAG AA) do texto e do código sobre as
// superfícies, em cada família, no claro e no escuro. Lê os valores de web/ui/src/estilo.css.
//
//   node web/testes/contraste.mjs
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const css = ['estilo.css', 'componentes/botoes.css'].map((f) => readFileSync(join(aqui, '../ui/src', f), 'utf8')).join('\n');
const temas = css.slice(css.indexOf(':root,'), css.indexOf('html,\nbody')).replace(/\/\*[\s\S]*?\*\//g, '');
const blocos = [...temas.matchAll(/([^{}]+)\{([^}]*)\}/g)].map((m) => ({ nome: m[1].trim().split('\n').at(-1), cores: Object.fromEntries([...m[2].matchAll(/--([\w-]+):\s*(#[0-9a-f]{6})/gi)].map((c) => [c[1], c[2]])) }));
const claro = blocos[0].cores;
const escuro = { ...claro, ...blocos[1].cores };

const luz = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)).reduce((s, c, i) => s + c * [0.2126, 0.7152, 0.0722][i], 0);
const contraste = (a, b) => (Math.max(luz(a), luz(b)) + 0.05) / (Math.min(luz(a), luz(b)) + 0.05);

const TEXTO = ['texto', 'texto-2', 'texto-3'];
const CODIGO = ['verde-forte', 'erro', 'aviso', 'dica', 'c-com', 'c-dir', 'c-txt', 'c-num', 'c-lit', 'c-tip', 'c-fun', 'c-cls', 'c-cam'];
let total = 0;
let falhas = 0;
for (const { nome, cores } of blocos) {
  const todas = { ...(nome.includes('escuro') ? escuro : claro), ...cores };
  for (const [letras, fundos] of [[TEXTO, ['superficie', 'superficie-2', 'superficie-3', 'cromado']], [CODIGO, ['superficie', 'superficie-2']]]) {
    for (const l of letras) for (const f of fundos) {
      if (!todas[l]) continue; // vem de outra variável
      total++;
      const r = contraste(todas[l], todas[f]);
      if (r >= 4.5) continue;
      falhas++;
      console.log(`FALHOU: ${nome}: --${l} sobre --${f} dá ${r.toFixed(2)}`);
    }
  }
}
// o Executar tem letra branca no claro e no escuro: parado, com o mouse em cima e apertado
for (const nome of ['rodar', 'rodar-2', 'rodar-3']) {
  const valores = [...css.matchAll(new RegExp(`--${nome}: (#[0-9a-f]{6});`, 'g'))].map((m) => m[1]);
  total++;
  if (valores.length && valores.every((v) => contraste(v, '#ffffff') >= 4.5)) continue;
  falhas++;
  console.log(`FALHOU: branco sobre --${nome} (${valores.join(', ') || 'não achei'})`);
}
console.log(`${total - falhas} de ${total} verificações passaram.`);
process.exit(falhas || blocos.length < 10 ? 1 : 0);
