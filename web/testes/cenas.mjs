// O modo imersivo em programas que ele nunca viu: os de testes/imersivo foram escritos por quem não conhecia o motor
// das cenas, com nomes inventados. Cada um tem de virar cena do começo ao fim, no computador e no telefone, sem
// número quebrado nem tela vazia, e terminar mostrando os valores certos. Depois, os programas de exemplos/
// passam pela mesma cena, sem os valores finais.
//
//   sh web/montar.sh
//   node web/testes/cenas.mjs [nome-do-programa]
import { readdirSync, readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const web = join(import.meta.dirname, '..');
const pedir = createRequire(join(web, 'ui/package.json'));
const pasta = mkdtempSync(join(tmpdir(), 'cenas-'));
await pedir('esbuild').build({
  stdin: { contents: ['acontecimentos', 'arranjo', 'cena', 'gravar', 'rastro'].map((n) => `export * from './${n}';`).join('') + `export { resumo } from '../paineis/usosDaGrade';`, resolveDir: join(web, 'ui/src/imersivo'), loader: 'ts' },
  bundle: true, format: 'esm', outfile: join(pasta, 'motor.mjs'), logLevel: 'error',
});
const m = await import(pathToFileURL(join(pasta, 'motor.mjs')).href);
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

const medir = (s, tam) => s.length * tam * 0.55;
const TELAS = { computador: { w: 1440, h: 860, topo: 64, base: 212, controles: 84 }, telefone: { w: 390, h: 780, topo: 56, base: 258, controles: 128 } };
const semAspas = (s) => s.replace(/["`]/g, '');
/** Um número que virou NaN ou infinito num traço some da tela sem avisar. */
const quebrado = (tracos) => tracos.some((t) => Object.values(t).some((v) => (typeof v === 'number' && !Number.isFinite(v)) || (Array.isArray(v) && v.flat(3).some((x) => typeof x === 'number' && !Number.isFinite(x)))));

/** Passa a execução inteira (ou `trechos` pedaços dela) pela cena, nas duas telas. `noFim` confere o último acontecimento. */
async function assistir(nome, codigo, entrada, trechos, noFim) {
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, entrada, 0, 7);
  if (!r.compilou || !r.total) return r;
  const fonte = m.fonteDe((de, quantos) => gandr.viagemCenas(de, quantos), r, codigo);
  let trecho = { ate: 0 };
  for (let n = 0; n < trechos && !trecho.acaba; n++) {
    const de = trecho.ate;
    trecho = await fonte.pedir(de);
    confere(trecho.de === de && trecho.ate > de, `${nome}: o trecho anda`, [trecho.de, trecho.ate]);
    const passos = m.passosComFim(trecho);
    // um trecho inteiro dentro da biblioteca não tem linha do aluno
    if (!passos.length && n) continue;
    confere(passos.length > 0 && passos[0].passo >= de, `${nome}: nenhum passo de fora`, passos[0]?.passo);
    const evs = m.acontecimentos(trecho);
    const estranha = evs.find((e) => !(e.dura > 0) || !e.frase[0].trim() || /undefined|NaN|\[object/.test(e.frase.join('')));
    confere(evs.length > 0 && !estranha, `${nome}: toda frase diz alguma coisa`, estranha?.frase);
    const linhas = m.linhasDe(trecho);
    for (const [onde, tela] of Object.entries(TELAS)) {
      const arranjo = m.arranjar(passos, m.vistaDe(tela));
      const salto = Math.max(1, Math.floor(evs.length / 120));
      let vazia = null;
      for (let i = 0; i < evs.length; i += salto) {
        const e = evs[i];
        for (const u of [0, 0.5, 1]) {
          const t = m.quadro(arranjo, e, u, linhas(e.arquivo)[e.linha - 1] ?? '', { tema: m.TEMAS.escuro, tela, medir });
          if (quebrado(t)) confere(false, `${nome} (${onde}): número quebrado no acontecimento ${i}, em ${u}`, e.frase);
        }
        if (!arranjo.atores(e.para).size) vazia ??= [i, e.tipo, e.frase];
      }
      confere(!vazia, `${nome} (${onde}): a cena ficou vazia`, vazia);
      if (trecho.acaba) noFim?.(onde, arranjo, evs[evs.length - 1]);
    }
  }
  return { ...r, acaba: trecho.acaba };
}

const dir = join(web, 'testes/imersivo');
const so = (n) => !process.argv[2] || n.includes(process.argv[2]);
const nomes = readdirSync(dir).filter((f) => f.endsWith('.gandr')).map((f) => f.slice(0, -6)).filter(so);
for (const nome of nomes) {
  const certo = JSON.parse(readFileSync(join(dir, `${nome}.json`), 'utf8'));
  try {
    const r = await assistir(nome, readFileSync(join(dir, `${nome}.gandr`), 'utf8'), certo.entrada, Infinity, (onde, arranjo, fim) => {
      const naTela = [...arranjo.atores(fim.para).values()].map((a) => semAspas(a.texto));
      if (certo.erro) confere(fim.tipo === 'erro' && fim.frase.join('').toLowerCase().includes(certo.erro.toLowerCase()), `${nome} (${onde}): conta o erro`, fim.frase);
      else confere(fim.tipo === 'fim', `${nome} (${onde}): chega ao fim`, fim.tipo);
      for (const [v, valor] of Object.entries(certo.finais)) {
        const x = m.variavel(fim.para.passo, v);
        const tem = x && semAspas(m.ehRef(x) ? m.resumo(x, fim.para.passo.montao) : x.texto);
        confere(tem !== undefined && (tem === semAspas(valor) || m.ehRef(x)), `${nome}: ${v} termina em ${valor}`, tem);
        // os pedaços do valor, cada um na tela
        for (const p of semAspas(valor).split(/[[\](){},:]\s*/).map((s) => s.trim()).filter(Boolean))
          confere(naTela.some((t) => t.includes(p) || (t.endsWith('…') && p.startsWith(t.slice(0, -1)))), `${nome} (${onde}): ${v} mostra ${p} no fim`, naTela.slice(0, 40));
      }
    });
    confere(r.compilou && r.saida === certo.saida, `${nome}: a saída`, [r.saida, certo.saida, r.diagnosticos]);
    confere(r.acaba, `${nome}: vai até o fim do programa`);
  } catch (e) {
    confere(false, `${nome}: vira cena`, String(e.stack || e).slice(0, 600));
  }
}

const exemplos = join(web, '../exemplos');
let outros = 0;
for (const f of readdirSync(exemplos, { recursive: true }).filter((f) => f.endsWith('.gandr')).sort().filter(so)) {
  try {
    if ((await assistir(`exemplos/${f}`, readFileSync(join(exemplos, f), 'utf8'), '3\n5\n8\n2\n', 1)).total) outros++;
  } catch (e) {
    confere(false, `exemplos/${f}: vira cena`, String(e.stack || e).slice(0, 600));
  }
}
console.log(`${total - falhas} de ${total} conferências em ${nomes.length} programas novos e ${outros} exemplos`);
process.exit(falhas ? 1 : 0);
