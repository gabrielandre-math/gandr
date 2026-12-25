// Colar e formatar programas inteiros e pedaços deles, como quem copia de outro arquivo, de um
// slide ou da internet: o recuo tem que sair certo, nada pode mudar no código, o cursor fica
// onde a pessoa espera e um Ctrl+Z desfaz tudo.
//
//   node web/testes/colar.mjs        (precisa do web/dist, por causa do formatador)
import { readFileSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { montar, web } from './editor-de-teste.mjs';

const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const g = criarGandr(new WebAssembly.Module(readFileSync(join(web, 'dist', 'gandr.wasm'))));
const { T, v } = await montar();
const pasta = join(web, 'testes', 'digitar');
const programas = readdirSync(pasta).filter((f) => f.endsWith('.gandr')).map((f) => [f, readFileSync(join(pasta, f), 'utf8').replace(/\n+$/, '\n')]);

let certas = 0;
let falhas = 0;
function confere(ok, nome, saiu, certo) {
  if (ok) return void certas++;
  if (++falhas > 12) return;
  const a = String(saiu).split('\n');
  const b = String(certo).split('\n');
  const i = b.findIndex((l, k) => l !== a[k]);
  console.log(`FALHOU: ${nome}\n  linha ${i + 1} ficou: ${JSON.stringify(a[i])}\n  esperado:      ${JSON.stringify(b[i])}`);
}

function abrir(texto, de, ate = de) {
  T.trocarEstado(T.novoEstado(texto));
  v.dispatch({ selection: { anchor: de, head: ate } });
}
/** O mesmo caminho do Ctrl+V: limpa o texto e põe no lugar da seleção. */
function colar(texto) {
  v.dispatch({ ...v.state.replaceSelection(T.limparColado(texto)), userEvent: 'input.paste', scrollIntoView: true });
}
const doc = () => v.state.doc.toString();

/** De onde o trecho pode ter vindo. */
const ORIGENS = {
  'como está': (t) => t,
  'sem recuo nenhum': (t) => t.replace(/^ +/gm, ''),
  'com o recuo de outro lugar': (t) => t.replace(/^(?=.)/gm, '      '),
  'copiado a partir do meio da primeira linha': (t) => t.trimStart(),
  'com tabulação': (t) => t.replace(/^(?: {4})+/gm, (r) => '\t'.repeat(r.length / 4)),
  'com dois espaços por nível': (t) => t.replace(/^ +/gm, (r) => ' '.repeat(r.length / 2)),
  'do Windows': (t) => t.replace(/\n/g, '\r\n'),
  'de uma página, com espaço que não quebra': (t) => t.replace(/^ +/gm, (r) => '\u00a0'.repeat(r.length)),
};

// ----- colar ----------------------------------------------------------------------------------------
const recuoDe = (l) => /^ */.exec(l)[0].length;
for (const [f, t] of programas) {
  // o texto de três aspas guarda os espaços de quem escreveu, e a chave na linha de baixo não é da forma
  if (/"""|\/\*/.test(t) || f === 'chave-embaixo.gandr') continue;
  const linhas = t.replace(/\n$/, '').split('\n');
  for (const [origem, mudar] of Object.entries(ORIGENS)) {
    abrir('', 0);
    colar(mudar(t));
    confere(doc() === t, `${f} inteiro, ${origem}`, doc(), t);
  }
  for (let de = 1; de < linhas.length; de++) {
    if (!linhas[de].trim() || /^\s*(?:[}\])]|fim|senao|ate |outrocaso|\.)/.test(linhas[de])) continue;
    let ate = de;
    while (ate + 1 < linhas.length && (recuoDe(linhas[ate + 1]) > recuoDe(linhas[de]) || (recuoDe(linhas[ate + 1]) === recuoDe(linhas[de]) && /^\s*(?:[}\])]|fim|senao|ate )/.test(linhas[ate + 1])))) ate++;
    const trecho = linhas.slice(de, ate + 1).join('\n');
    if (trecho.split(/[({[]/).length !== trecho.split(/[)}\]]/).length) continue;
    const antes = linhas.slice(0, de).join('\n') + '\n';
    const depois = '\n' + linhas.slice(ate + 1).join('\n');
    const certo = antes + trecho + depois;
    for (const [origem, mudar] of Object.entries(ORIGENS)) {
      // numa linha vazia, no recuo que o Enter deixou, ou no lugar do trecho selecionado
      for (const [onde, meio, a, b] of [['na coluna zero', '', 0, 0], ['no recuo da linha', ' '.repeat(recuoDe(linhas[de])), recuoDe(linhas[de]), recuoDe(linhas[de])], ['por cima da seleção', trecho, 0, trecho.length]]) {
        const ini = antes + meio + depois;
        abrir(ini, antes.length + a, antes.length + b);
        colar(mudar(trecho));
        confere(doc() === certo, `${f}:${de + 1} ${origem}, ${onde}`, doc(), certo);
        const cursor = v.state.selection.main.head;
        confere(cursor === antes.length + trecho.length, `${f}:${de + 1} ${origem}, ${onde}: o cursor fica no fim do que foi colado`, cursor, antes.length + trecho.length);
        T.undo(v);
        confere(doc() === ini, `${f}:${de + 1} ${origem}, ${onde}: um Ctrl+Z desfaz`, doc(), ini);
      }
    }
  }
}
// num texto, num comentário e no meio da linha entra do jeito que veio
for (const [nome, antes, colado, certo] of [
  ['uma palavra no meio da linha', 'escreva(‸);', 'nota + 1', 'escreva(nota + 1);'],
  ['um texto com aspas curvas num texto', 'escreva("‸");', 'copo d’água', 'escreva("copo d’água");'],
  ['linhas num comentário de bloco', '/*\n   ‸\n*/', 'um\n  dois', '/*\n   um\n  dois\n*/'],
  ['linhas num texto de três aspas', 'var t = """\n‸\n""";', '<a>\n  <b>\n</a>', 'var t = """\n<a>\n  <b>\n</a>\n""";'],
  ['uma linha inteira, com a quebra', 'se a {\n    ‸b();\n}', 'c();\n', 'se a {\n    c();\n    b();\n}'],
  ['o resto de uma chamada', 'f(‸)', '1,\n2', 'f(1,\n    2)'],
  ['casos de um escolha', 'escolha x {\n    ‸\n}', 'caso 1:\na();\ncaso 2: b();', 'escolha x {\n    caso 1:\n        a();\n    caso 2: b();\n}'],
  ['código com um } a mais', 'se a {\n    ‸\n}', 'b();\n}\nc();', 'se a {\n    b();\n}\nc();\n}'],
]) {
  const i = antes.indexOf('‸');
  abrir(antes.replace('‸', ''), i);
  colar(colado);
  confere(doc() === certo, nome, doc(), certo);
}

// ----- formatar -------------------------------------------------------------------------------------
let semente = 7;
const sorte = (n) => ((semente = (semente * 1103515 + 12345) % 2147483648) >> 8) % n;
const baguncas = {
  'sem recuo': (t) => t.replace(/^ +/gm, ''),
  'com recuo torto': (t) => t.replace(/^ */gm, () => ' '.repeat(sorte(9))),
  'com espaços sobrando': (t) => t.replace(/ ([=+*<>]) /g, '   $1  ').replace(/, /g, ' ,  ').replace(/;$/gm, ' ;  '),
  'sem espaço nas contas': (t) => t.replace(/ ([=+*<>]) /g, '$1').replace(/, /g, ','),
  'com linhas vazias de mais': (t) => t.replace(/\n/g, () => '\n'.repeat(1 + sorte(4))),
};
const sinais = (t) => t.replace(/\s+/g, '');
for (const [f, t] of programas) {
  if (/chave-embaixo|"""/.test(f + t)) continue;
  for (const [jeito, mudar] of Object.entries(baguncas)) {
    const torto = mudar(t);
    const r = g.formatar(torto);
    if (r.codigo === null || r.codigo === torto) continue;
    for (let k = 0; k < 4; k++) {
      const pos = sorte(torto.length + 1);
      abrir(torto, pos);
      T.aplicarFormato(r.codigo);
      const onde = v.state.selection.main.head;
      confere(doc() === r.codigo, `formatar ${f} ${jeito}`, doc(), r.codigo);
      // o cursor continua entre os mesmos dois sinais do código
      confere(sinais(torto.slice(0, pos)).replace(/;/g, '') === sinais(r.codigo.slice(0, onde)).replace(/;/g, ''), `formatar ${f} ${jeito}: o cursor fica no lugar (${pos} foi para ${onde})`, r.codigo.slice(onde - 20, onde), torto.slice(pos - 20, pos));
      T.undo(v);
      confere(doc() === torto && v.state.selection.main.head === pos, `formatar ${f} ${jeito}: um Ctrl+Z desfaz`, doc(), torto);
      T.redo(v);
      confere(doc() === r.codigo, `formatar ${f} ${jeito}: refazer`, doc(), r.codigo);
    }
    confere(g.formatar(r.codigo).codigo === r.codigo, `formatar de novo não muda nada: ${f} ${jeito}`, g.formatar(r.codigo).codigo, r.codigo);
  }
}
console.log(`${certas} de ${certas + falhas} conferências de colar e formatar`);
process.exit(falhas ? 1 : 0);
