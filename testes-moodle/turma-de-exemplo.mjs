// Uma turma de exemplo no Moodle de teste, para olhar o painel com dados que
// parecem os de uma aula: dez alunos abrem as três atividades pelo Moodle,
// erram e acertam como alunos de verdade (erros de compilação, testes que
// falham, um índice fora do vetor) e entregam. Cada tentativa passa antes pelo
// `gandr verificar` e pelo `gandr executar`, e os erros que eles dão viram os
// eventos que o editor mandaria. No fim a professora abre o painel, manda uma
// dica e marca duas provas (uma aberta, com quatro alunos dentro, e outra para
// amanhã). Os endereços do painel e de dois editores de aluno saem no fim.
//
//   node testes-moodle/turma-de-exemplo.mjs contas.json http://localhost http://localhost:8040 caminho/do/gandr
//
// O rodar.sh chama este arquivo com GANDR_EXEMPLO=1.

import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { spawnSync, execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { moodleDeTeste } from './moodle.mjs';

const [arquivoContas, moodle = 'http://localhost', gandr = 'http://localhost:8040', binario = 'gandr'] = process.argv.slice(2);
const dados = JSON.parse(readFileSync(arquivoContas, 'utf8'));

let falhas = 0;
function conferir(ok, mensagem) {
  if (!ok) {
    console.log(`FALHOU ${mensagem}`);
    falhas++;
  }
  return ok;
}
const { conta, entrarNoMoodle, abrirAtividade } = moodleDeTeste(dados, moodle, conferir);

// ----- as tentativas -----------------------------------------------------------------------

const exercicios = new URL('../exercicios/algoritmos1/05_lacos/', import.meta.url);
const ler = (caminho) => readFileSync(new URL(caminho, exercicios), 'utf8').replace(/^\/\/ espera:.*\n/, '');

const CODIGOS = {
  soma: {
    certo: ler('01_soma_1_a_n/professor/gabarito.gandr'),
    menosUm: ler('01_soma_1_a_n/professor/erradas/comeca_errado.gandr'),
    texto: 'var n = leia.inteiro()\nvar soma = 0\npara i de 1 até n {\n    soma += i\n}\nescreva("total: " + soma)\n',
    nome: 'var n = leia.inteiro()\nvar soma = 0\npara i de 1 até n {\n    soma += j\n}\nescreva(soma)\n',
  },
  fatorial: {
    certo: ler('02_fatorial/professor/gabarito.gandr'),
    zero: ler('02_fatorial/professor/erradas/comeca_zero.gandr'),
    nome: 'var n = leia.inteiro()\nvar f = 1\npara i de 2 até n {\n    f *= i\n}\nescreva(fat)\n',
  },
  primo: {
    certo: ler('03_primo/professor/gabarito.gandr'),
    um: ler('03_primo/professor/erradas/um_e_primo.gandr'),
    par: 'var n = leia.inteiro()\nse n % 2 == 1 {\n    escreva("primo")\n} senão {\n    escreva("não primo")\n}\n',
    vetor:
      'var n = leia.inteiro()\nvar divisores = [0, 0]\nvar k = 0\npara d de 1 até n {\n    se n % d == 0 {\n        divisores[k] = d\n        k += 1\n    }\n}\n' +
      'se k == 2 {\n    escreva("primo")\n} senão {\n    escreva("não primo")\n}\n',
  },
};

// aluno => exercício => tentativas, na ordem
const PLANO = {
  'aluno.bruno': { soma: ['certo'], fatorial: ['certo'], primo: ['certo'] },
  'aluna.carla': { soma: ['menosUm', 'certo'], fatorial: ['zero', 'certo'], primo: ['par'] },
  'aluno.diego': { soma: ['texto', 'certo'], fatorial: ['nome', 'zero'], primo: ['vetor', 'vetor', 'um'] },
  'aluna.erica': { soma: ['certo'], fatorial: ['certo'], primo: ['um', 'certo'] },
  'aluno.felipe': { soma: ['nome', 'menosUm'] },
  'aluna.iara': { soma: ['certo'], fatorial: ['certo'], primo: ['vetor', 'certo'] },
  'aluno.joao': { soma: ['texto', 'texto', 'certo'], fatorial: ['zero'], primo: ['par', 'um'] },
  'aluna.lara': { soma: ['certo'], fatorial: ['certo'], primo: ['certo'] },
  'aluno.marcos': { soma: ['menosUm'], primo: ['vetor'] },
  'aluna.nina': { soma: ['certo'], fatorial: ['zero', 'certo'], primo: ['um'] },
};

const pasta = mkdtempSync(join(tmpdir(), 'gandr-turma-'));

/** Os erros (código e linha) que o gandr dá para o programa: os da verificação e, sem eles, os da execução. */
function errosDe(codigo, entrada) {
  const arquivo = join(pasta, 'tentativa.gandr');
  writeFileSync(arquivo, codigo);
  const achar = (saida) => [...saida.matchAll(/erro\[(E\d{4})\][^\n]*\n\s*--> [^\n]*?:(\d+):/g)].map((m) => ({ erro: m[1], linha: Number(m[2]) }));
  const v = spawnSync(binario, ['verificar', arquivo], { encoding: 'utf8' });
  const deVerificar = achar(`${v.stdout}\n${v.stderr}`);
  if (deVerificar.length) return deVerificar;
  const e = spawnSync(binario, ['executar', arquivo], { encoding: 'utf8', input: entrada });
  return achar(`${e.stdout}\n${e.stderr}`);
}

async function postar(n, rota, sessao, corpo, tipo = 'application/json', questao = '') {
  return n.pedir(`${gandr}/lti/${rota}?sessao=${sessao}${questao ? `&questao=${questao}` : ''}`, {
    method: 'POST',
    body: typeof corpo === 'string' ? corpo : JSON.stringify(corpo),
    headers: { 'content-type': tipo },
  });
}

const ENTRADA = { soma: '10\n', fatorial: '5\n', primo: '12\n' };

for (const [login, porExercicio] of Object.entries(PLANO)) {
  const n = await entrarNoMoodle(login);
  for (const [exercicio, tentativas] of Object.entries(porExercicio)) {
    const editor = await abrirAtividade(n, exercicio);
    const sessao = new URL(editor.url).searchParams.get('lti');
    if (!conferir(Boolean(sessao), `${conta(login).nome} abriu ${exercicio}`)) continue;
    for (const nome of tentativas) {
      const codigo = CODIGOS[exercicio][nome];
      await postar(n, 'evento', sessao, { tipo: 'execucao' });
      for (const e of errosDe(codigo, ENTRADA[exercicio])) await postar(n, 'evento', sessao, { tipo: 'erro', ...e });
      const r = await postar(n, 'entregar', sessao, codigo, 'text/plain; charset=utf-8');
      conferir(r.status === 200, `entrega de ${conta(login).nome} em ${exercicio}: HTTP ${r.status}`);
    }
  }
  console.log(`${conta(login).nome}: ${Object.values(porExercicio).flat().length} entregas`);
}
rmSync(pasta, { recursive: true, force: true });

// ----- a professora ------------------------------------------------------------------------

const n = await entrarNoMoodle('prof.helena');
const painel = await abrirAtividade(n, 'primo');
const sessao = new URL(painel.url).searchParams.get('painel');
conferir(Boolean(sessao), 'a professora caiu no painel');
const api = async (metodo, rota, corpo) => {
  const r = await n.pedir(`${gandr}/painel/api/${rota}`, {
    method: metodo,
    body: corpo === undefined ? undefined : JSON.stringify(corpo),
    headers: { authorization: `Painel ${sessao}`, 'content-type': 'application/json' },
  });
  conferir(r.status === 200, `${metodo} ${rota}: HTTP ${r.status} ${r.texto.slice(0, 200)}`);
  return JSON.parse(r.texto);
};
// a nota de cada célula do painel é a que está no livro de notas do Moodle
const notasNoMoodle = (atividade) =>
  JSON.parse(
    execFileSync('docker', ['exec', '-u', 'www-data', 'gandr-moodle', 'php', '/gandr-testes/notas.php', String(dados.atividades[atividade].lti)], {
      encoding: 'utf8',
    }),
  );
const naTurma = await api('GET', 'turma');
for (const exercicio of ['primo', 'fatorial', 'soma']) {
  const doMoodle = notasNoMoodle(exercicio);
  for (const c of naTurma.celulas.filter((x) => x.exercicio === exercicio && x.nota !== null)) {
    const m = doMoodle.find((x) => String(x.usuario) === c.usuario);
    const nome = naTurma.alunos.find((a) => a.usuario === c.usuario)?.nome;
    conferir(
      m !== undefined && Math.abs(m.nota / m.maximo - c.nota / c.maximo) < 0.001,
      `${nome} em ${exercicio}: painel ${c.nota} de ${c.maximo}, Moodle ${m?.nota} de ${m?.maximo}`,
    );
  }
}
const travas = await api('GET', 'travas?exercicio=primo');
const travados = [...new Set(travas.erros.flatMap((e) => e.travados.map((t) => t.usuario)))];
if (travados.length) {
  await api('POST', 'dica', {
    exercicio: 'primo',
    texto: 'Antes de escrever o laço, liste à mão os divisores de 12 e de 7. Quantos números você precisa guardar para decidir?',
    usuarios: travados,
  });
}
// Prova 1 (a atividade Prova 1 do Moodle abre a primeira prova): começou há dez minutos e vai até daqui
// a uma hora e vinte. Carla e João entregam a soma quase igual (só o nome da variável muda), Carla cola
// duas vezes e João sai da janela; Carla e Nina terminam. Lara abre e fica com a prova aberta.
const agora = Math.floor(Date.now() / 1000);
await api('POST', 'prova', {
  titulo: 'Prova 1: laços',
  inicio: agora - 10 * 60,
  fim: agora + 80 * 60,
  exercicios: ['soma', 'fatorial', 'primo'],
  aleatoria: true,
  bloquear_colar: true,
});
// Um caminho que foge da solução de referência (contando de trás para frente), para a cópia do João
// aparecer nos casos para olhar; a resposta da Nina, igual à de referência, não entra.
const SOMA_DA_CARLA = 'var n = leia.inteiro()\nvar total = 0\nvar i = n\nenquanto i > 0 {\n    total = total + i\n    i = i - 1\n}\nescreva(total)\n';
const NA_PROVA = {
  'aluna.carla': { soma: SOMA_DA_CARLA, primo: CODIGOS.primo.um, eventos: ['colagem', 'colagem'], terminar: true },
  'aluno.joao': { soma: SOMA_DA_CARLA.replaceAll('total', 'acumulado'), fatorial: CODIGOS.fatorial.zero, eventos: ['saida'] },
  'aluna.nina': { soma: CODIGOS.soma.certo, fatorial: CODIGOS.fatorial.certo, primo: CODIGOS.primo.certo, terminar: true },
  'aluna.lara': {},
};
let editorNaProva = '';
for (const [login, plano] of Object.entries(NA_PROVA)) {
  const na = await entrarNoMoodle(login);
  const editor = await abrirAtividade(na, 'prova:1');
  const s = new URL(editor.url).searchParams.get('lti');
  if (!conferir(Boolean(s), `${conta(login).nome} abriu a prova`)) continue;
  await na.pedir(`${gandr}/lti/prova?sessao=${s}`);
  for (const ev of plano.eventos || []) await postar(na, 'evento', s, { tipo: ev }, 'application/json', 'soma');
  for (const q of ['soma', 'fatorial', 'primo']) {
    if (!plano[q]) continue;
    const r = await postar(na, 'entregar', s, plano[q], 'text/plain; charset=utf-8', q);
    conferir(r.status === 200, `prova de ${conta(login).nome} em ${q}: HTTP ${r.status}`);
  }
  if (plano.terminar) await postar(na, 'prova/terminar', s, '');
  if (login === 'aluna.lara') editorNaProva = editor.url;
}
// a prova vai para a coluna da Prova 1 no Moodle, e as colunas das atividades ficam como estavam
const daProva = notasNoMoodle('prova:1');
const deNina = daProva.find((x) => x.usuario === conta('aluna.nina').id);
conferir(deNina !== undefined && deNina.nota / deNina.maximo === 1, `Prova 1 de Nina no Moodle: ${deNina?.nota}`);
for (const exercicio of ['primo', 'fatorial', 'soma']) {
  const antes = naTurma.celulas.filter((x) => x.exercicio === exercicio && x.nota !== null);
  const depois = notasNoMoodle(exercicio);
  for (const c of antes) {
    const m = depois.find((x) => String(x.usuario) === c.usuario);
    conferir(m !== undefined && Math.abs(m.nota / m.maximo - c.nota / c.maximo) < 0.001, `${exercicio} de ${c.usuario} mudou no Moodle depois da prova`);
  }
}
const amanha = agora - (agora % 3600) + 26 * 3600;
await api('POST', 'prova', {
  titulo: 'Prova 2: recuperação',
  inicio: amanha,
  fim: amanha + 100 * 60,
  exercicios: ['primo', 'fatorial'],
  aleatoria: true,
  bloquear_colar: true,
});

// o editor de Diego no primo, com a dica da professora esperando por ele
const deDiego = await abrirAtividade(await entrarNoMoodle('aluno.diego'), 'primo');

if (falhas) {
  console.log(`\n${falhas} passo(s) falharam`);
  process.exit(1);
}
console.log(`\neditor de Lara na prova: ${editorNaProva}`);
console.log(`editor de Diego com a dica: ${deDiego.url}`);
console.log(`painel da professora: ${painel.url}`);
