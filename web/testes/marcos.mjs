// Os marcos e a conferência do painel Explicar, sem navegador: a execução dividida em poucos momentos com nome,
// tirados da gravação, e a resposta da IA comparada com ela. Os programas daqui são pequenos e de todo tipo.
//
//   sh web/montar.sh
//   node web/testes/marcos.mjs
import { readdirSync, readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const web = join(import.meta.dirname, '..');
const pasta = mkdtempSync(join(tmpdir(), 'marcos-'));
await createRequire(join(web, 'ui/package.json'))('esbuild').build({
  stdin: { contents: ['imersivo/acontecimentos', 'imersivo/gravar', 'imersivo/rastro', 'explicar/marcos', 'explicar/fatos', 'explicar/conferir', 'explicar/perguntas'].map((n) => `export * from './${n}';`).join(''), resolveDir: join(web, 'ui/src'), loader: 'ts' },
  bundle: true, format: 'esm', outfile: join(pasta, 'm.mjs'), logLevel: 'error',
});
const m = await import(pathToFileURL(join(pasta, 'm.mjs')).href);
rmSync(pasta, { recursive: true });
const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist/gandr.wasm'))));

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}

/** Roda o programa e devolve os acontecimentos e os marcos do primeiro trecho. */
async function rodar(codigo, entrada = '') {
  const r = gandr.viagemGravar({ principal: 'p.gandr', arquivos: { 'p.gandr': codigo } }, entrada, 0, 7);
  if (!r.total) throw new Error(`não rodou: ${JSON.stringify(r.diagnosticos)}`);
  const t = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const evs = m.acontecimentos(t);
  return { t, evs, marcos: m.marcosDe(evs, m.passosComFim(t), t), linhas: m.linhasDe(t) };
}
/** O que vale para qualquer programa: poucos, em ordem, sem buraco, e com nome curto. */
function inteiros(nome, { evs, marcos }, minimo = 3) {
  confere(marcos.length >= Math.min(minimo, evs.length) && marcos.length <= 9, `${nome}: de ${minimo} a 9 marcos`, marcos.map((x) => x.nome));
  confere(marcos[0].de === 0 && marcos.at(-1).ate === evs.length - 1 && marcos.every((x, i) => (!i || x.de === marcos[i - 1].ate + 1) && x.de <= x.em && x.em <= x.ate), `${nome}: um depois do outro, sem buraco`, marcos);
  confere(marcos.every((x) => x.nome.length > 2 && x.nome.length <= 125 && !/undefined|NaN|\u25a2|—|#\d/.test(x.nome)), `${nome}: nomes que dá para ler`, marcos.map((x) => x.nome));
}
const nomes = (r) => r.marcos.map((x) => x.nome);

const PROGRAMAS = {
  busca: `var gavetas = [12, 31, 47, 58, 63, 79, 90];
var de = 0;
var fim = 6;
var achei = -1;
enquanto de <= fim e achei == -1 {
    var meio = (de + fim) / 2;
    se gavetas[meio] == 79 { achei = meio; }
    senao se gavetas[meio] < 79 { de = meio + 1; }
    senao { fim = meio - 1; }
}
escreva("gaveta", achei);
`,
  maior: `var alturas = [150, 142, 171, 160, 188, 175];
var alta = alturas[0];
para i em 1..6 {
    se alturas[i] > alta { alta = alturas[i]; }
}
escreva(alta);
`,
  ordena: `var fichas = [4, 1, 7, 3];
para volta em 0..3 {
    para k em 0..(3 - volta) {
        se fichas[k] > fichas[k + 1] {
            var mao = fichas[k];
            fichas[k] = fichas[k + 1];
            fichas[k + 1] = mao;
        }
    }
}
escreva(fichas);
`,
  recursao: `funcao degraus(n: inteiro): inteiro {
    se n == 0 { retorna 0; }
    retorna n + degraus(n - 1);
}
escreva(degraus(6));
`,
  divide: `funcao soma(v: inteiro[], a: inteiro, b: inteiro): inteiro {
    se a == b { retorna v[a]; }
    var m = (a + b) / 2;
    retorna soma(v, a, m) + soma(v, m + 1, b);
}
escreva(soma([5, 2, 9, 4], 0, 3));
`,
  grafo: `var ruas = [[1, 2], [3], [3], []];
var visto = [falso, falso, falso, falso];
var fila: inteiro[] = [0];
visto[0] = verdadeiro;
var ordem: inteiro[] = [];
enquanto tamanho(fila) > 0 {
    var x = fila.remover(0);
    ordem.adicionar(x);
    para cada y em ruas[x] {
        se nao visto[y] { visto[y] = verdadeiro; fila.adicionar(y); }
    }
}
escreva(ordem);
`,
  classe: `classe Cofre {
    privado valor: inteiro = 0;
    por(x: inteiro) { isto.valor += x; }
    tirar(x: inteiro): logico {
        se x > isto.valor { retorna falso; }
        isto.valor -= x;
        retorna verdadeiro;
    }
}
var c = novo Cofre();
c.por(50);
c.por(20);
escreva(c.tirar(100));
escreva(c.tirar(30));
`,
  'sem estrutura': `var base = 7;
var altura = 4;
var area = base * altura / 2;
var cabe = area > 10;
se cabe { escreva("cabe", area); }
var sobra = area - 10;
escreva("sobra", sobra);
`,
  palavras: `var n = 5;
var fat = 1;
para i de 1 ate n faca
    fat = fat * i;
fimpara
enquanto n > 0 faca
    n = n - 2;
fimenquanto
escreva(fat, n);
`,
  repete: `var agua = 10;
var copos = 0;
repita {
    agua = agua - 3;
    copos = copos + 1;
} ate agua < 3;
escreva(copos, agua);
`,
  comprido: `var pilha = 0;
para i em 0..5000 { pilha = pilha + i % 7; }
escreva(pilha);
`,
  erro: `var v = [1, 2, 3];
para i em 0..5 { v[i] = v[i] * 2; }
`,
};
const feitos = {};
for (const [nome, codigo] of Object.entries(PROGRAMAS)) {
  feitos[nome] = await rodar(codigo);
  inteiros(nome, feitos[nome]);
}
const tem = (nome, ...exprs) => {
  const xs = nomes(feitos[nome]);
  for (const x of exprs) confere(xs.some((n) => x.test(n)), `${nome}: tem ${x}`, xs);
};
tem('busca', /^Primeira volta: de foi de 0 para 4$/, /achei foi de -1 para 5/);
tem('maior', /achou um valor maior: 171/, /achou um valor maior: 188/);
tem('ordena', /^Primeira volta: 1 e 7 já estão na posição final$/, /^Segunda volta: 3 e 4 já estão na posição final$/, /^Escreveu \[1, 3, 4, 7\]$/);
tem('recursao', /^Chamadas até chegar em degraus\(0\)$/, /^Caso base: degraus\(0\) devolveu 0$/, /^Retornos até degraus\(6\)$/);
tem('divide', /soma\(v, 0, 1\) devolveu 7/, /soma\(v, 2, 3\) devolveu 13/);
tem('grafo', /^Primeira volta: /);
tem('classe', /c\.tirar\(100\) devolveu falso/, /valor foi de 0 para 50/);
tem('palavras', /fat foi de 1 para 120$/, /^n foi de 5 para -1$|n foi de/);
tem('repete', /^(Primeira|Segunda) volta: agua foi de/);
tem('comprido', /^Voltas \d+ a \d+: pilha foi de \d+ para \d+$/);
tem('erro', /Parou com um erro na linha 2/);

// o nome das coisas não importa: o mesmo programa com outros nomes dá os mesmos marcos
{
  const troca = { fichas: 'xyz', volta: 'abc', k: 'q', mao: 'zzz' };
  const outro = await rodar(PROGRAMAS.ordena.replace(/\b(fichas|volta|k|mao)\b/g, (x) => troca[x]));
  const igual = (r) => r.marcos.map((x) => [x.de, x.em, x.ate, x.nome.replace(/\b(xyz|fichas)\b/g, 'V')]);
  confere(JSON.stringify(igual(outro)) === JSON.stringify(igual(feitos.ordena)), 'outros nomes, os mesmos marcos', [igual(outro), igual(feitos.ordena)]);
}
// "já está na posição final" é verdade: dali até o fim, o valor não sai mais da posição
{
  const { evs, marcos } = feitos.ordena;
  const vetor = (e) => m.variavel(e.para.passo, 'fichas');
  for (const x of marcos) {
    const n = /(\d+) (?:e (\d+) )?já est(?:á|ão) na posição final/.exec(x.nome)?.[1];
    if (!n) continue;
    const onde = (e) => e.para.passo.montao[vetor(e).ref].itens.findIndex((v) => v.texto === n);
    confere(evs.slice(x.ate).every((e) => onde(e) === onde(evs.at(-1))), `o ${n} não sai mais do lugar`);
  }
}
confere(m.marcoDe(feitos.maior.marcos, 0) === 0 && m.marcoDe(feitos.maior.marcos, feitos.maior.evs.length - 1) === feitos.maior.marcos.length - 1 && m.marcoDe([], 3) === -1, 'em que marco a cena está');

// os programas da suíte das cenas também se dividem
for (const f of readdirSync(join(web, 'testes/imersivo')).filter((x) => x.endsWith('.gandr'))) {
  const r = await rodar(readFileSync(join(web, 'testes/imersivo', f), 'utf8'));
  if (r.evs.length < 2) confere(!r.marcos.length, `${f}: sem nada para dividir ainda`);
  else inteiros(f, r, r.evs.length < 8 ? 2 : 3);
}
// um laço de 200 mil acontecimentos não existe num trecho, mas o maior trecho tem de sair num piscar
{
  const { evs, t } = feitos.comprido;
  const de = performance.now();
  m.marcosDe(evs, m.passosComFim(t), t);
  confere(performance.now() - de < 250, 'o trecho maior sai depressa', Math.round(performance.now() - de));
}

// ===== os fatos =================================================================================
{
  const { evs, marcos, linhas } = feitos.maior;
  const i = evs.findIndex((e) => e.alvo?.variavel === 'alta' && e.alvo.era === '150');
  const f = m.fatosDe(evs[i], linhas);
  confere(f.linha === 4 && f.mudou.length === 1 && f.mudou[0].nome === 'alta' && f.mudou[0].antes === '150' && f.mudou[0].depois === '171', 'o antes e o depois', f);
  const texto = m.textoDoPasso(evs, i, marcos, m.marcoDe(marcos, i), linhas);
  confere(/alta era 150 e agora é 171/.test(texto) && /Valores antes: .*alta = 150/.test(texto) && /Logo antes, na linha 4: 171 é maior que 150\? Sim/.test(texto), 'o texto do pedido', texto);
  const troca = feitos.ordena.evs.findIndex((e) => e.tipo === 'troca' && e.para.troca?.fase === 2);
  const g = m.fatosDe(feitos.ordena.evs[troca], feitos.ordena.linhas);
  confere(g.mudou.length === 1 && g.mudou[0].nome === 'fichas[0]' && g.mudou[0].antes === '4' && g.mudou[0].depois === '1', 'num vetor, só a casa que mudou', g);
  const chama = feitos.recursao.evs.findIndex((e) => e.tipo === 'chama');
  confere(m.fatosDe(feitos.recursao.evs[chama], feitos.recursao.linhas).mudou.some((x) => x.nome === 'n' && x.antes === undefined && x.depois === '6'), 'numa chamada, o que ela recebeu');
  confere(m.textoDosMarcos(evs, marcos, linhas).match(/^\[\d+\] /gm).length === marcos.length, 'um bloco por marco');
  confere(m.perguntasDo(feitos.ordena.evs, feitos.ordena.evs.findIndex((e) => e.tipo === 'compara' && e.conta.valor === 'falso')).includes('Por que os valores não trocaram?'), 'a pergunta pronta de quem não trocou');
}

// ===== a conferência ============================================================================
{
  const sabido = 'Linha 4: se v[i] > maior\nValores antes: maior = 3; i = 2; media = 7.5; v = [3, 1, 8]\nchama busca("Lia")';
  const valores = new Map([['maior', new Set(['3', '8'])], ['i', new Set(['2'])], ['a', new Set(['1'])]]);
  const c = (t) => m.conferir(t, sabido, valores, 12);
  const limpa = (t) => ((r) => !r.estranhos.length && !r.trocados.length)(c(t));
  confere(limpa('Na linha 4, `maior` valia 3 e passou a valer 8, porque 8 é maior que 3.') && c('`maior` valia 3').achados >= 2, 'o que está na execução passa');
  confere(limpa('A média é 7,5.'), 'a vírgula do português é o ponto do código');
  confere(limpa('1. Primeiro ele olha.\n2. Depois ele guarda na 2ª vez.'), 'os números de uma lista não são valores');
  confere(limpa('Porque 8 - 3 = 5, e 5 é positivo.') && !limpa('Porque 8 - 3 = 6.'), 'uma conta certa com números de lá vale, e a errada não', c('Porque 8 - 3 = 6.'));
  confere(limpa('Se `v[i]` for `verdadeiro`, `escreva` mostra.'), 'as palavras do Gandr existem');
  confere(c('Aqui `total` recebe 42.').estranhos.join() === 'total,42', 'nome e número inventados aparecem', c('Aqui `total` recebe 42.'));
  confere(c('Veja a linha 40.').estranhos.join() === 'linha 40', 'linha que o programa não tem');
  confere(c('Agora `i` vale 8.').trocados[0]?.vale.join() === '2' && c('Agora i é 8.').trocados.length === 1, 'o valor certo no nome errado', c('Agora `i` vale 8.'));
  confere(limpa('Para ele, a é 8 a resposta.'), 'um artigo não é uma variável');
  confere(c('Ele olhou e guardou.').achados === 0, 'sem nada para conferir, zero achados');
  const p = m.porMarco('[1] Começa.\n\n[2] **Troca.**\nDois lugares.\n\n[3]: Acaba.', 3);
  confere(p.join('|') === 'Começa.|**Troca.**\nDois lugares.|Acaba.', 'a resposta dividida pelos marcos', p);
  confere(m.porMarco('Uma explicação corrida, com v[1] no meio.', 5).length === 0, 'sem os números, ela fica inteira');
}

console.log(`${total - falhas} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
