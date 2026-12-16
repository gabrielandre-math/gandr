// O caminho inteiro num Moodle de verdade, pelo HTTP, como o navegador faria:
// login no Moodle, abrir a atividade, o login OIDC entre o Moodle e o Gandr, o
// lançamento assinado, o exercício no editor, a entrega corrigida e a nota no
// livro de notas do Moodle. Também confere que a professora cai no painel e
// vê a turma. Uso (o rodar.sh prepara tudo e chama este arquivo):
//
//   node testes-moodle/caminho.mjs contas.json http://localhost http://localhost:8040
//
// Sem dependências: só o fetch do Node 22 (o navegador mínimo está em moodle.mjs).

import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { moodleDeTeste } from './moodle.mjs';

const [arquivoContas, moodle = 'http://localhost', gandr = 'http://localhost:8040'] = process.argv.slice(2);
const dados = JSON.parse(readFileSync(arquivoContas, 'utf8'));
const conta = (login) => dados.contas.find((c) => c.login === login);

let falhas = 0;
function conferir(ok, mensagem) {
  console.log(`${ok ? 'ok  ' : 'FALHOU'} ${mensagem}`);
  if (!ok) falhas++;
  return ok;
}

const { entrarNoMoodle, abrirAtividade } = moodleDeTeste(dados, moodle, conferir);

const GABARITO = readFileSync(new URL('../exercicios/algoritmos1/05_lacos/03_primo/professor/gabarito.gandr', import.meta.url), 'utf8');
const ERRADA = 'var n = leia.inteiro()\nse n % 2 == 1 {\n    escreva("primo")\n} senão {\n    escreva("não primo")\n}\n';

async function aluno(login, codigo, esperado) {
  const n = await entrarNoMoodle(login);
  const editor = await abrirAtividade(n);
  const sessao = new URL(editor.url).searchParams.get('lti');
  conferir(editor.url.startsWith(`${gandr}/editor/`) && Boolean(sessao), `${conta(login).nome} caiu no editor do Gandr`);
  const ex = JSON.parse((await n.pedir(`${gandr}/lti/exercicio?sessao=${sessao}`)).texto);
  conferir(ex.titulo === 'Número primo' && !JSON.stringify(ex).includes('"oculto 1"'), 'o editor recebe o exercício sem os testes ocultos');
  for (const tipo of ['execucao', 'erro']) {
    await n.pedir(`${gandr}/lti/evento?sessao=${sessao}`, {
      method: 'POST',
      body: JSON.stringify(tipo === 'erro' ? { tipo, erro: 'E3007', linha: 2 } : { tipo }),
      headers: { 'content-type': 'application/json' },
    });
  }
  const r = await n.pedir(`${gandr}/lti/entregar?sessao=${sessao}`, {
    method: 'POST',
    body: `// exercício: Número primo\n// aluno: ${conta(login).nome}\n${codigo}`,
    headers: { 'content-type': 'text/plain; charset=utf-8' },
  });
  const nota = JSON.parse(r.texto);
  conferir(esperado(nota.nota) && nota.enviada === true, `entrega de ${conta(login).nome}: nota ${nota.nota} de ${nota.maximo}, ${nota.mensagem}`);
  return sessao;
}

function notasNoMoodle() {
  const saida = execFileSync('docker', ['exec', '-u', 'www-data', 'gandr-moodle', 'php', '/gandr-testes/notas.php', String(dados.lti)], { encoding: 'utf8' });
  return JSON.parse(saida);
}

async function professora() {
  const n = await entrarNoMoodle('prof.helena');
  const painel = await abrirAtividade(n);
  const sessao = new URL(painel.url).searchParams.get('painel');
  conferir(painel.url.startsWith(`${gandr}/editor/painel.html`) && Boolean(sessao), 'a professora caiu no painel do Gandr');
  const pedir = async (rota) => JSON.parse((await n.pedir(`${gandr}/painel/api/${rota}`, { headers: { authorization: `Painel ${sessao}` } })).texto);
  const inicio = await pedir('inicio');
  conferir(inicio.turma?.titulo === 'Algoritmos 1 (teste do Gandr)', `o painel mostra a turma ${inicio.turma?.titulo}`);
  const turma = await pedir('turma');
  const nomes = turma.alunos.map((a) => a.nome).sort();
  conferir(nomes.join(',') === 'Bruno Teixeira,Carla Moreira', `a turma tem quem abriu a atividade: ${nomes.join(', ')}`);
  const bruno = turma.alunos.find((a) => a.nome === 'Bruno Teixeira');
  const celula = turma.celulas.find((c) => c.usuario === bruno.usuario && c.exercicio === 'primo');
  conferir(celula?.nota === 10 && celula?.tentativas === 1, `a célula de Bruno em primo tem nota ${celula?.nota} em ${celula?.tentativas} tentativa`);
  const detalhe = await pedir(`aluno?usuario=${encodeURIComponent(bruno.usuario)}`);
  conferir(detalhe.entregas.length === 1 && detalhe.entregas[0].codigo.includes('leia.inteiro()'), 'a entrega de Bruno abre com o código');
  const travas = await pedir('travas?exercicio=primo');
  conferir(travas.erros.some((e) => e.codigo === 'E3007'), 'o painel conta o erro E3007 onde a turma trava');
  const aluna = await n.pedir(`${gandr}/editor/painel.html?painel=${sessao}`);
  conferir(aluna.status === 200, 'a página do painel abre');
}

// A prova: a professora marca uma janela que já começou, Bruno abre a atividade Prova 1, recebe as
// questões em ordem sorteada, entrega uma, cola uma vez (o editor avisa o servidor), termina e não
// consegue mais entregar. O painel mostra a linha dele e o relatório em CSV.
async function prova() {
  const prof = await entrarNoMoodle('prof.helena');
  const painel = await abrirAtividade(prof);
  const chave = new URL(painel.url).searchParams.get('painel');
  const api = async (metodo, rota, corpo) => {
    const r = await prof.pedir(`${gandr}/painel/api/${rota}`, {
      method: metodo,
      body: corpo === undefined ? undefined : JSON.stringify(corpo),
      headers: { authorization: `Painel ${chave}`, 'content-type': 'application/json' },
    });
    return { status: r.status, texto: r.texto, json: () => JSON.parse(r.texto) };
  };
  const agora = Math.floor(Date.now() / 1000);
  const criada = (await api('POST', 'prova', { titulo: 'Prova 1', inicio: agora - 60, fim: agora + 3600, exercicios: ['soma', 'primo'], aleatoria: true, bloquear_colar: true })).json();
  conferir(criada.atividade === 'prova:1', `a professora marcou a prova (${criada.atividade})`);

  const n = await entrarNoMoodle('aluno.bruno');
  const editor = await abrirAtividade(n, 'prova:1');
  const url = new URL(editor.url);
  const sessao = url.searchParams.get('lti');
  conferir(Boolean(sessao) && url.searchParams.get('prova')?.includes('lti/prova'), 'a atividade Prova 1 abre o editor no modo prova');
  const pv = JSON.parse((await n.pedir(`${gandr}/lti/prova?sessao=${sessao}`)).texto);
  const ids = (pv.questoes || []).map((q) => q.id).sort().join(',');
  conferir(pv.aberta === true && ids === 'primo,soma' && pv.ia === false && pv.bloquear_colar === true, `a prova está aberta, sem IA, com as questões ${ids}`);
  const ex = JSON.parse((await n.pedir(`${gandr}/lti/exercicio?sessao=${sessao}&questao=soma`)).texto);
  conferir(ex.titulo === 'Soma de 1 a n', `a questão abre: ${ex.titulo}`);
  const fora = await n.pedir(`${gandr}/lti/exercicio?sessao=${sessao}&questao=fatorial`);
  conferir(fora.status === 404, `questão fora da prova é recusada (HTTP ${fora.status})`);
  await n.pedir(`${gandr}/lti/evento?sessao=${sessao}&questao=soma`, { method: 'POST', body: '{"tipo":"colagem"}', headers: { 'content-type': 'application/json' } });
  const soma = readFileSync(new URL('../exercicios/algoritmos1/05_lacos/01_soma_1_a_n/professor/gabarito.gandr', import.meta.url), 'utf8');
  const entregar = (questao) =>
    n.pedir(`${gandr}/lti/entregar?sessao=${sessao}&questao=${questao}`, { method: 'POST', body: soma, headers: { 'content-type': 'text/plain; charset=utf-8' } });
  const nota = JSON.parse((await entregar('soma')).texto);
  conferir(nota.nota === 10, `Bruno entregou a soma na prova: nota ${nota.nota}`);
  const fim = JSON.parse((await n.pedir(`${gandr}/lti/prova/terminar?sessao=${sessao}`, { method: 'POST' })).texto);
  conferir(fim.terminou === true, 'Bruno terminou a prova');
  const depois = await entregar('primo');
  conferir(depois.status >= 400, `entrega depois de terminar é recusada (HTTP ${depois.status})`);

  const detalhe = (await api('GET', 'prova?id=1')).json();
  const linha = detalhe.alunos?.find((a) => a.nome === 'Bruno Teixeira');
  conferir(Boolean(linha) && linha.colagens === 1 && linha.terminou, `o painel mostra a prova de Bruno: ${JSON.stringify(linha)?.slice(0, 160)}`);
  const csv = await api('GET', 'prova/relatorio.csv?id=1');
  conferir(csv.status === 200 && csv.texto.includes('Bruno Teixeira'), 'o relatório da prova sai em CSV');
}

async function semPainel() {
  const n = await entrarNoMoodle('aluno.diego');
  const editor = await abrirAtividade(n);
  const sessao = new URL(editor.url).searchParams.get('lti');
  const r = await n.pedir(`${gandr}/painel/api/turma`, { headers: { authorization: `Painel ${sessao}` } });
  conferir(r.status === 403, `aluno não abre o painel (HTTP ${r.status})`);
}

await aluno('aluno.bruno', GABARITO, (x) => x === 10);
await aluno('aluna.carla', ERRADA, (x) => x > 0 && x < 10);
const notas = notasNoMoodle();
const deBruno = notas.find((x) => x.usuario === conta('aluno.bruno').id);
const deCarla = notas.find((x) => x.usuario === conta('aluna.carla').id);
conferir(deBruno?.nota === 10, `livro de notas do Moodle: Bruno com ${deBruno?.nota}`);
conferir(deCarla !== undefined && deCarla.nota < 10, `livro de notas do Moodle: Carla com ${deCarla?.nota}`);
await professora();
await semPainel();
await prova();

console.log(falhas ? `\n${falhas} conferência(s) falharam` : '\ncaminho inteiro conferido');
process.exit(falhas ? 1 : 0);
