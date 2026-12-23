// O editor num navegador de verdade (WebKitGTK): o que o DOM simulado não
// mostra. O código do aluno não some com duas abas, com o navegador cheio nem
// com o armazenamento apagado; o programa grava arquivos no projeto; a falta
// de memória vira mensagem; e um exercício vai do enunciado ao próximo.
//
//   sh web/montar.sh
//   node web/testes/navegador.mjs [pasta-das-capturas]
//
// Precisa do pacote webkit2gtk-driver (e do xvfb, sem tela).
import { abrirNavegador, esperar } from './navegador-webkit.mjs';

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}`);
  if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)));
}

const CTRL = '\uE009';
const nav = await abrirNavegador({ capturas: process.argv[2] || '' });
const pronto = () => nav.ate(`() => document.querySelector('.versao') && document.querySelector('.cm-content')`, 'o editor abrir', 30000);
/** Troca o texto do editor como quem digita. */
async function escrever(texto) {
  await nav.clicar('.cm-content');
  await nav.acorde(CTRL, 'a');
  await nav.teclar(texto);
}
const naTela = () => nav.rodar(`() => [...document.querySelectorAll('.cm-line')].map((l) => l.textContent).join('\\n')`);
const guardados = () => nav.rodar(`() => Object.keys(localStorage).filter((k) => k.startsWith('gandr.projeto.')).map((k) => JSON.parse(localStorage[k])).map((p) => ({ id: p.id, nome: p.nome, texto: p.arquivos[0].texto }))`);
const recarregar = async () => {
  await nav.abrir('/');
  await pronto();
};
const texto = (seletor) => nav.rodar(`(s) => document.querySelector(s)?.innerText || ''`, seletor);

async function cenario(nome, f) {
  try {
    await f();
  } catch (e) {
    confere(false, nome, String(e.message || e));
  }
}

try {
  await nav.abrir('/');
  await nav.rodar(`() => { localStorage.setItem('gandr.preferencias', JSON.stringify({ guiaVisto: true })); }`);
  await recarregar();
  const primeira = await nav.aba();

  await cenario('o programa grava um arquivo e lê de novo', async () => {
    await nav.rodar(`() => {
      const k = Object.keys(localStorage).find((k) => k.startsWith('gandr.projeto.'));
      const p = JSON.parse(localStorage[k]);
      p.arquivos[0].texto = \`importar arquivos;
var vezes = 0;
se arquivos.existe("vezes.txt") { vezes = inteiro(arquivos.ler("vezes.txt")); }
vezes += 1;
arquivos.escrever("vezes.txt", texto(vezes));
escreva("vez", vezes);
\`;
      p.marca = 'dados';
      sessionStorage.projeto = JSON.stringify([k, p]);
    }`);
    await nav.abrir('/exercicios.json');
    await nav.rodar(`() => { const [k, p] = JSON.parse(sessionStorage.projeto); localStorage[k] = JSON.stringify(p); }`);
    await recarregar();
    for (const n of [1, 2]) {
      await nav.clicar('#btExecutar');
      await nav.ate(`(n) => document.querySelector('.tela-saida, #painelSaida, main')?.innerText.includes('vez ' + n)`, `a execução ${n}`, 15000, n);
    }
    await nav.clicar('[data-nome="vezes.txt"]');
    confere((await naTela()).trim() === '2', 'o arquivo abre numa aba com o que o programa gravou', await naTela());
    await nav.foto('arquivo-de-dados');
    await recarregar();
    confere(await nav.rodar(`() => !!document.querySelector('[data-nome="vezes.txt"]')`), 'o arquivo continua no projeto depois de recarregar');
    await nav.clicar('[data-nome="programa.gandr"]');
  });

  await cenario('falta de memória vira mensagem', async () => {
    await escrever('var s = "gandr";\nenquanto verdadeiro { s = s + s; }');
    await nav.clicar('#btExecutar');
    await nav.ate(`() => document.body.innerText.includes('E3023')`, 'o erro E3023', 40000);
    confere(await nav.rodar(`() => !!document.querySelector('.cm-content')`), 'o editor continua de pé');
  });

  await cenario('exercício: errar, acertar e ir para o próximo', async () => {
    await nav.clicar('#btExercicios');
    await nav.ate(`() => document.querySelector('.ap-exercicio')`, 'a lista de exercícios');
    await nav.clicar('#btContinuarExercicio');
    await nav.ate(`() => document.querySelector('#exLugar')`, 'o exercício abrir');
    const primeiro = await texto('#exLugar');
    await nav.clicar('#btTestar');
    await nav.ate(`() => document.querySelector('#exTestes .falhou')`, 'o código inicial não passar');
    await escrever('var a = leia.inteiro();\nvar b = leia.inteiro();\na, b = b, a;\nescreva(a, b);');
    await nav.clicar('#btTestar');
    await nav.ate(`() => document.querySelector('#exResolvido')`, 'a resposta certa passar');
    await nav.foto('exercicio-resolvido');
    await nav.clicar('#btProximoExercicio');
    await nav.ate(`(p) => document.querySelector('#exLugar') && document.querySelector('#exLugar').innerText !== p`, 'o próximo exercício abrir', 15000, primeiro);
    await recarregar();
    confere(await nav.rodar(`() => Object.keys(localStorage).some((k) => k === 'gandr.progresso')`), 'o andamento fica guardado');
    await nav.clicar('#btFecharExercicio');
    await nav.ate(`() => !document.querySelector('#exLugar')`, 'o exercício fechar');
  });

  await cenario('duas abas: uma acompanha a outra', async () => {
    await escrever('escreva(1);');
    await nav.ate(`() => Object.keys(localStorage).some((k) => k.startsWith('gandr.projeto.') && localStorage[k].includes('escreva(1);'))`, 'guardar o texto');
    const segunda = await nav.novaAba();
    await nav.irPara(segunda);
    await recarregar();
    confere((await naTela()).includes('escreva(1);'), 'a segunda aba abre com o texto da primeira');
    await escrever('escreva(2);');
    await nav.ate(`() => Object.keys(localStorage).some((k) => k.startsWith('gandr.projeto.') && localStorage[k].includes('escreva(2);'))`, 'guardar o texto da segunda aba');
    await nav.irPara(primeira);
    await nav.ate(`() => document.querySelector('.cm-content').textContent.includes('escreva(2);')`, 'a primeira aba mostrar o que veio da segunda');
    confere((await guardados()).length === 1, 'sem mudança dos dois lados não nasce cópia');

    // as duas mudam o mesmo arquivo sem uma saber da outra (a segunda aba grava por fora)
    await nav.rodar(`() => {
      const k = Object.keys(localStorage).find((k) => k.startsWith('gandr.projeto.'));
      const p = JSON.parse(localStorage[k]);
      p.arquivos[0].texto = 'escreva("texto da outra aba");';
      p.marca = 'outra';
      localStorage[k] = JSON.stringify(p);
    }`);
    await escrever('escreva("texto daqui");');
    await nav.ate(`() => document.querySelector('#faixaDuasAbas')`, 'o aviso das duas versões');
    await esperar(900);
    await nav.foto('duas-abas');
    const g = await guardados();
    confere(g.length === 2, 'as duas versões ficam guardadas', g);
    confere(g.some((p) => p.texto.includes('texto da outra aba')) && g.some((p) => p.texto.includes('texto daqui')), 'nenhum dos dois textos some', g);
    confere((await naTela()).includes('texto daqui'), 'a aba segue com o texto dela');
    await nav.clicar('#btOutraVersao');
    await nav.ate(`() => document.querySelector('.cm-content').textContent.includes('texto da outra aba')`, 'abrir a outra versão');
    await nav.irPara(segunda);
    await nav.fecharAba();
    await nav.irPara(primeira);
  });

  await cenario('armazenamento apagado com o editor aberto', async () => {
    await escrever('escreva("continuo aqui");');
    await esperar(800);
    await nav.rodar(`() => localStorage.clear()`);
    await nav.teclar(' ');
    await nav.ate(`() => Object.keys(localStorage).some((k) => k.startsWith('gandr.projeto.') && localStorage[k].includes('continuo aqui'))`, 'guardar de novo o que sumiu');
    confere(true, 'o projeto aberto volta a ser guardado');
  });

  await cenario('navegador sem espaço', async () => {
    await nav.rodar(`() => {
      for (let tam = 1 << 20; tam >= 1; tam >>= 1) for (let i = 0; ; i++) {
        try { localStorage.setItem('lixo.' + tam + '.' + i, 'x'.repeat(tam)); } catch { break; }
      }
    }`);
    const grande = 'escreva("cabe na reserva' + 'a'.repeat(60) + '");';
    await escrever(grande);
    await nav.ate(`() => document.querySelector('#faixaGuarda')`, 'a faixa de falta de espaço');
    await esperar(500);
    await nav.foto('sem-espaco');
    confere(/sem espaço/.test(await texto('#faixaGuarda')), 'a faixa diz que falta espaço', await texto('#faixaGuarda'));
    confere(!(await guardados()).some((p) => p.texto.includes('cabe na reserva')), 'o localStorage recusou mesmo');
    await recarregar();
    confere((await naTela()).includes('cabe na reserva'), 'ao reabrir, o texto volta do espaço reserva', await naTela());
    await nav.rodar(`() => { for (const k of Object.keys(localStorage)) if (k.startsWith('lixo.')) localStorage.removeItem(k); }`);
    await nav.clicar('.cm-content');
    await nav.teclar(' ');
    await nav.ate(`() => !document.querySelector('#faixaGuarda') && Object.keys(localStorage).some((k) => k.startsWith('gandr.projeto.') && localStorage[k].includes('cabe na reserva'))`, 'voltar ao normal quando sobra espaço');
    confere(true, 'com espaço de novo, a faixa some');
  });
} finally {
  await nav.fechar();
}
console.log(falhas ? `${falhas} de ${total} conferências falharam` : `navegador: ${total} de ${total} conferências`);
process.exit(falhas ? 1 : 0);
