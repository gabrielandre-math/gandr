// Confere a comparação linha a linha e o histórico local dos arquivos (sem
// IndexedDB no Node, ele guarda na memória com as mesmas regras).
//
//   node web/testes/historico.mjs
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`, detalhe ?? '');
  }
}

async function carregar(arquivo) {
  const r = await build({ entryPoints: [join(web, 'ui', 'src', arquivo)], bundle: true, write: false, format: 'esm', platform: 'node' });
  return import(`data:text/javascript;base64,${Buffer.from(r.outputFiles[0].text).toString('base64')}`);
}

const dif = await carregar('diferenca.ts');
const hist = await carregar('historico.ts');

{
  const antes = 'a\nb\nc\nd\ne\n';
  const depois = 'a\nB\nc\ne\nf\n';
  const t = dif.comparar(antes, depois);
  const c = dif.contar(t);
  confere(c.postas === 2 && c.tiradas === 2, 'conta linhas postas e tiradas', c);
  const lados = dif.ladoALado(t);
  confere(lados[1].tipo === 'mudado' && lados[1].a.texto === 'b' && lados[1].b.texto === 'B', 'linha mudada fica lado a lado', lados[1]);
  confere(lados.some((l) => l.tipo === 'tirado' && l.a.texto === 'd'), 'linha tirada aparece só à esquerda');
  confere(lados[lados.length - 1].tipo === 'posto' && lados[lados.length - 1].b.n === 5, 'linha posta no fim com o número do arquivo novo', lados[lados.length - 1]);
  confere(dif.comparar('x\n', 'x\n').every((p) => p.tipo === 'igual'), 'textos iguais não têm mudança');
  confere(dif.contar(dif.comparar('', 'a\nb\n')).postas === 2, 'arquivo vazio para duas linhas');
  // reconstruir os dois lados a partir dos trechos
  const a2 = [];
  const b2 = [];
  for (const p of dif.comparar('1\n2\n3\n4\n5\n6\n', '0\n2\n4\n5\n7\n6\n8\n')) {
    if (p.tipo !== 'posto') a2.push(...p.linhas);
    if (p.tipo !== 'tirado') b2.push(...p.linhas);
  }
  confere(a2.join(',') === '1,2,3,4,5,6' && b2.join(',') === '0,2,4,5,7,6,8', 'os trechos remontam os dois textos', [a2, b2]);
}

{
  const t0 = 1_000_000;
  await hist.guardar('p', 'a.gandr', 'v1', undefined, t0);
  confere(!(await hist.guardar('p', 'a.gandr', 'v1', undefined, t0 + 5)), 'texto igual não vira versão');
  await hist.guardar('p', 'a.gandr', 'v2', undefined, t0 + 70_000);
  await hist.guardar('p', 'a.gandr', 'v3', undefined, t0 + 80_000);
  let v = await hist.listar('p', 'a.gandr');
  confere(v.length === 2 && v[0].texto === 'v3' && v[1].texto === 'v1', 'mudanças do mesmo minuto ficam juntas e a primeira fica', v.map((x) => x.texto));
  await hist.guardar('p', 'a.gandr', 'v3b', 'antes de restaurar', t0 + 81_000);
  await hist.guardar('p', 'a.gandr', 'v4', undefined, t0 + 82_000);
  v = await hist.listar('p', 'a.gandr');
  confere(v.length === 4 && v[1].rotulo === 'antes de restaurar', 'versão com rótulo não é juntada', v.map((x) => x.texto));
  for (let i = 0; i < hist.MAXIMO_POR_ARQUIVO + 20; i++) await hist.guardar('p', 'b.gandr', `t${i}`, undefined, t0 + i * 120_000);
  v = await hist.listar('p', 'b.gandr');
  confere(v.length === hist.MAXIMO_POR_ARQUIVO && v[0].texto === `t${hist.MAXIMO_POR_ARQUIVO + 19}`, 'guarda até o máximo e tira as mais antigas', v.length);
  await hist.apagar('p', 'b.gandr');
  confere((await hist.listar('p', 'b.gandr')).length === 0 && (await hist.listar('p', 'a.gandr')).length === 4, 'apagar um arquivo deixa os outros');
}

console.log(`${total - falhas} de ${total} verificações do histórico local passaram`);
process.exit(falhas ? 1 : 0);
