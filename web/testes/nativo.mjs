// Os dois transportes do editor respondem igual: o gandr.wasm (navegador) e
// o núcleo nativo do app de computador (desktop/, aqui pelo gandr-ponte, que
// faz a mesma chamada sem a janela).
//
//   cargo build -p gandr_ponte && web/montar.sh
//   node web/testes/nativo.mjs [caminho/do/gandr-ponte]
//
// As chamadas são montadas por web/chamadas.js, a mesma tabela que a página
// usa nos dois transportes. Cada caso roda nos dois e as respostas JSON
// precisam ser idênticas; depois a suíte de conformidade inteira passa pelos
// dois com a mesma semente.

import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { createRequire } from 'node:module';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const web = join(aqui, '..');
const raiz = join(web, '..');
const require = createRequire(import.meta.url);
const Chamadas = require(join(web, 'chamadas.js'));
const { criarGandr } = require(join(web, 'nucleo.js'));

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log(typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe, null, 1).slice(0, 2000));
  }
}

// ----- os dois transportes ---------------------------------------------------------------------

const g = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm'))));

const exe = process.platform === 'win32' ? 'gandr-ponte.exe' : 'gandr-ponte';
const caminhoPonte =
  process.argv[2] || [join(raiz, 'target', 'debug', exe), join(raiz, 'target', 'release', exe)].find((p) => existsSync(p));
if (!caminhoPonte || !existsSync(caminhoPonte)) {
  console.log('gandr-ponte não encontrado: rode `cargo build -p gandr_ponte` antes');
  process.exit(1);
}
const ponte = spawn(caminhoPonte, [], { stdio: ['pipe', 'pipe', 'inherit'] });
const linhas = createInterface({ input: ponte.stdout })[Symbol.asyncIterator]();
const enviar = (j) => ponte.stdin.write(JSON.stringify(j) + '\n');

let fila = Promise.resolve();
function transporteNativo(c, pedirLinha) {
  const vez = fila.then(async () => {
    enviar({ nome: c.nome, textos: c.textos, numeros: c.numeros, semente: c.semente, perguntar: c.perguntar });
    for (;;) {
      const { value, done } = await linhas.next();
      if (done) throw new Error('o gandr-ponte terminou');
      const m = JSON.parse(value);
      if ('resposta' in m) return m.resposta;
      const r = pedirLinha ? pedirLinha(m.pedir) : null;
      enviar(r === undefined ? { falta: true } : r === null ? { fim: true } : { linha: String(r) });
    }
  });
  fila = vez.catch(() => {});
  return vez;
}
const n = Chamadas.criarApi(transporteNativo);

/** Roda a operação nos dois e confere que as respostas são iguais. */
async function igualNosDois(op, args, rotulo) {
  let a;
  let b;
  try {
    a = JSON.stringify(g[op](...args));
  } catch (e) {
    a = `exceção: ${e.message}`;
  }
  try {
    b = JSON.stringify(await n[op](...args));
  } catch (e) {
    b = `exceção: ${e.message}`;
  }
  confere(a === b, `${rotulo || op}: o app de computador responde igual ao navegador`, `navegador: ${a.slice(0, 900)}\napp:       ${b.slice(0, 900)}`);
  return a === b;
}

// ----- operações, uma a uma --------------------------------------------------------------------

const SEMENTE = 42;
const ola = 'escreva("Olá, mundo!");\n';
const classes =
  'classe Conta {\n    saldo: real = 0\n    função depositar(v: real) {\n        este.saldo += v\n    }\n}\nvar c = novo Conta()\nc.depositar(10)\nescreva(c.saldo)\n';
const ordenar =
  'função ordenar(v: inteiro[]) {\n    para i de 1 até v.tamanho() - 1 {\n        var j = i;\n        enquanto j > 0 e v[j - 1] > v[j] {\n            var t = v[j];\n            v[j] = v[j - 1];\n            v[j - 1] = t;\n            j -= 1;\n        }\n    }\n}\nvar v = [5, 2, 9, 1];\nordenar(v);\nescreva(v);\n';
const alg = 'algoritmo "soma"\nvar\n   a: inteiro\ninicio\n   a <- 2\n   escreval(a +)\nfimalgoritmo\n';
const algCerto = 'algoritmo "dobro"\nvar\n   x: inteiro\ninicio\n   leia(x)\n   escreval(x * 2)\nfimalgoritmo\n';
const projeto = {
  principal: 'main.gandr',
  arquivos: {
    'main.gandr': 'importar { dobro } de "util";\nescreva(dobro(21));\n',
    'util.gandr': 'função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n',
    'util.teste.gandr': 'importar { dobro } de "util"\nteste "dobro" {\n    afirmar(dobro(2) == 4)\n}\nteste "errado" {\n    afirmar(dobro(2) == 5)\n}\n',
  },
};
const fib = { principal: 'f.gandr', arquivos: { 'f.gandr': 'função fib(n: inteiro): inteiro {\n    se n < 2 { retorna n; }\n    retorna fib(n - 1) + fib(n - 2);\n}\nescreva(fib(5));\n' } };

await igualNosDois('versao', []);
await igualNosDois('verificar', ['var total = 3;\nescreva("Total: " + total);\n']);
await igualNosDois('verificar', ['var s = "😀" + 1;\n'], 'verificar com colunas UTF-16');
await igualNosDois('executar', [ola, '', 0, SEMENTE]);
await igualNosDois('executar', ['var a = inteiro(leia());\nvar b = inteiro(leia());\nescreva(a + b);\n', '2\n3\n', 0, SEMENTE], 'executar com entrada');
await igualNosDois('executar', ['var a = 10;\nvar b = 0;\nescreva(a / b);\n', '', 0, SEMENTE], 'executar com erro de execução');
await igualNosDois('executar', ['var i = 0;\nenquanto verdadeiro { i += 1; }\n', '', 100000, SEMENTE], 'executar até o limite');
await igualNosDois('executar', ['importar aleatório;\nescreva(aleatório.inteiro(1, 1000000));\n', '', 0, SEMENTE], 'executar com a mesma semente');
await igualNosDois('rastrear', [ordenar, '', 5000, SEMENTE]);
await igualNosDois('formatar', ['var   x=1;\nse x>0{escreva(x);}\n']);
await igualNosDois('diagramaClasses', [classes]);
await igualNosDois('fluxograma', [ordenar, 'ordenar']);
await igualNosDois('funcoes', [ordenar]);
await igualNosDois('traduzir', ['visualg', alg], 'traduzir VisuAlg com erro');
await igualNosDois('traduzir', ['visualg', algCerto], 'traduzir VisuAlg');
await igualNosDois('explicar', ['E3002']);
await igualNosDois('usosProibidos', [ordenar, ['ordenar', 'escreva']]);
await igualNosDois('iaProvedores', []);
await igualNosDois('iaRequisicao', [{ tipo: 'erro', nivel: 'pistas', provedor: 'openai', endereco: '', modelo: 'm', arquivo: 'a.gandr', codigo: 'var total = 3;\nescreva("Total: " + total);\n', erro: { codigo: 'E2001', mensagem: 'tipos', linha: 2 } }]);
await igualNosDois('iaRequisicao', [{ tipo: 'dica', nivel: 'medio', provedor: 'compativel', endereco: 'http://servidor.exemplo/v1', modelo: 'm', codigo: '' }], 'iaRequisicao com endereço recusado');
await igualNosDois('iaResposta', ['anthropic', 'pistas', JSON.stringify({ content: [{ type: 'text', text: 'Olhe a linha 2.\n\n```gandr\nescreva(1)\n```' }] }), 200, false]);
await igualNosDois('iaModelosRequisicao', ['ollama', '']);
await igualNosDois('iaModelosResposta', ['openai', JSON.stringify({ data: [{ id: 'gpt-4o' }, { id: 'whisper-1' }] }), 200]);
await igualNosDois('iaSemConexao', ['ollama', '', false]);
await igualNosDois('verificarProjeto', [projeto]);
await igualNosDois('executarProjeto', [projeto, '', 0, SEMENTE]);
await igualNosDois('rastrearProjeto', [projeto, '', 2000, SEMENTE]);
await igualNosDois('traduzirProjeto', [projeto, 'python']);
await igualNosDois('testarProjeto', [projeto, '', '', 0, SEMENTE]);
await igualNosDois('arvoreChamadas', [fib, '', 0, SEMENTE]);
{
  const banco = { principal: 'banco.gandr', arquivos: { 'banco.gandr': readFileSync(join(web, '..', 'exemplos', 'poo', 'banco.gandr'), 'utf8') } };
  await igualNosDois('umlTipos', []);
  await igualNosDois('umlGerar', [banco, 'classes', '', '', SEMENTE], 'UML de classes do banco');
  await igualNosDois('umlGerar', [banco, 'sequencia', 'sacar', '', SEMENTE], 'UML do saque em sequência');
  await igualNosDois('umlGerar', [{ principal: 'x.gandr', arquivos: { 'x.gandr': 'var x = \n' } }, 'classes', '', '', SEMENTE], 'UML de programa com erro');
}
await igualNosDois('verificarProjeto', ['{'], 'projeto ilegível');
{
  const lspProj = {
    principal: 'p.gandr',
    arquivos: {
      'p.gandr': 'importar { dobro } de "util"\nvar t = "oi"\nt.\nescreva(dobro(3))\n',
      'util.gandr': 'exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n',
    },
  };
  await igualNosDois('lsp', [lspProj, 'p.gandr', 'textDocument/completion', { position: { line: 2, character: 2 } }], 'servidor de linguagem: completar depois do ponto');
  await igualNosDois('lsp', [lspProj, 'p.gandr', 'textDocument/definition', { position: { line: 3, character: 10 } }], 'servidor de linguagem: ir para a definição');
  const r = await n.lsp(lspProj, 'p.gandr', 'textDocument/definition', { position: { line: 3, character: 10 } });
  const alvo = JSON.stringify(r);
  confere(alvo.includes('"util.gandr"') && !alvo.includes('file://'), 'servidor de linguagem no app: a definição aponta para util.gandr', alvo.slice(0, 300));
  const itens = ((await n.lsp(lspProj, 'p.gandr', 'textDocument/completion', { position: { line: 2, character: 2 } })).resultado?.items || []).map((i) => i.label);
  confere(itens.includes('maiúsculo'), 'servidor de linguagem no app: métodos de texto depois do ponto', itens.slice(0, 20));
}

// linha do tempo aos pedaços: a gravação fica em cada transporte
await igualNosDois('viagemPassos', [0, 2], 'passos sem gravação');
await igualNosDois('viagemGravar', [{ principal: 'o.gandr', arquivos: { 'o.gandr': ordenar } }, '', 0, SEMENTE]);
await igualNosDois('viagemPassos', [0, 8]);
await igualNosDois('viagemPassos', [40, 64], 'passos do meio');
await igualNosDois('viagemMesa', [0, 30]);
await igualNosDois('viagemMesa', [20, 5], 'teste de mesa do meio');
await igualNosDois('viagemCsv', []);
await igualNosDois('viagemFluxo', [30, '', ''], 'fluxograma vivo');
await igualNosDois('viagemFluxo', [30, 'o.gandr:ordenar', ''], 'fluxograma vivo de uma função fixada');
await igualNosDois('viagemFluxos', [30, []], 'quadro de fluxogramas');
await igualNosDois('viagemFluxos', [30, ['o.gandr:', 'o.gandr:ordenar']], 'quadro de fluxogramas sem os desenhos que a página tem');
await igualNosDois('viagemProcurar', [0, false, [{ linha: 3, arquivo: 'o.gandr' }]], 'próxima linha marcada');
await igualNosDois('viagemProcurar', [40, true, []], 'próxima parada para trás');
await igualNosDois('viagemFechar', []);

// aba Big O: o tempo em ms depende da máquina; o resto tem de ser igual
{
  const busca = { principal: 'b.gandr', arquivos: { 'b.gandr': 'função buscaLinear(v: inteiro[], alvo: inteiro): inteiro {\n    para i de 0 até tamanho(v) - 1 {\n        se v[i] == alvo { retorna i; }\n    }\n    retorna -1;\n}\n' } };
  await igualNosDois('complexidadeFuncoes', [busca]);
  const semMs = (r) => JSON.stringify(r, (k, v) => (k === 'ms' ? 0 : v));
  const a = semMs(g.complexidadeMedir(busca, 'buscaLinear', 'aleatoria'));
  const b = semMs(await n.complexidadeMedir(busca, 'buscaLinear', 'aleatoria'));
  confere(a === b, 'complexidadeMedir: o app de computador responde igual ao navegador', `navegador: ${a.slice(0, 900)}\napp:       ${b.slice(0, 900)}`);
}

// terminal: a sessão continua entre as chamadas e recomeça com replReiniciar
for (const [i, t] of ['var x = 20;', 'x + 1', 'função f(a: inteiro): inteiro { retorna a * x; }', 'f(2)', 'naoExiste'].entries()) {
  await igualNosDois('replAvaliar', [t, 0], `terminal, linha ${i + 1}`);
}
await igualNosDois('replReiniciar', []);
await igualNosDois('replAvaliar', ['x'], 'terminal depois de reiniciar');

// leia interativo: a página responde na hora, encerra a entrada ou ainda não tem resposta
const soma = { arquivos: { 'p.gandr': 'var a = leia.inteiro("a? ");\nvar b = leia.inteiro("b? ");\nescreva("soma: ${a + b}");\n' } };
{
  const pedidosA = [];
  const pedidosB = [];
  const a = g.executarInterativo(soma, '2\n', 0, { semente: SEMENTE, pedirLinha: (x) => (pedidosA.push(x), '5') });
  const b = await n.executarInterativo(soma, '2\n', 0, { semente: SEMENTE, pedirLinha: (x) => (pedidosB.push(x), '5') });
  confere(JSON.stringify(a) === JSON.stringify(b), 'leia interativo respondido na hora: igual nos dois', [a, b]);
  confere(JSON.stringify(pedidosA) === JSON.stringify(pedidosB) && pedidosB.length === 1, 'os pedidos de linha são os mesmos', [pedidosA, pedidosB]);
}
await igualNosDois('executarInterativo', [soma, '', 0, { semente: SEMENTE, pedirLinha: () => null }], 'leia interativo com fim da entrada');
await igualNosDois('executarInterativo', [soma, '', 0, { semente: SEMENTE, pedirLinha: () => undefined, respostas: ['3'] }], 'leia interativo em reexecução');

// testes de exercício: semente 12345 nos dois
{
  const testes = [
    { nome: 'dobro de 3', entrada: '3\n', saida: '6\n' },
    { nome: 'dobro de 0', entrada: '0\n', saida: '0\n' },
    { nome: 'errado', entrada: '1\n', saida: '3\n' },
  ];
  const codigo = 'var x = inteiro(leia());\nescreva(x * 2);\n';
  const rodar = async (api) =>
    Promise.all(testes.map(async (t, i) => Chamadas.resultadoDoTeste(t, i, await api.executar(codigo, t.entrada, 0, Chamadas.SEMENTE_DOS_TESTES))));
  const a = await rodar(g);
  const b = await rodar(n);
  confere(JSON.stringify(a) === JSON.stringify(b), 'testes de exercício: igual nos dois', [a, b]);
  confere(b.map((t) => t.passou).join() === 'true,true,false', 'testes de exercício: passou, passou, falhou', b);
}

// ----- conformidade pelos dois transportes ---------------------------------------------------

function programas(dir, lista) {
  for (const nome of readdirSync(dir).sort()) {
    const p = join(dir, nome);
    if (statSync(p).isDirectory()) {
      if (!nome.startsWith('_')) programas(p, lista);
    } else if (nome.endsWith('.gandr')) lista.push(p);
  }
  return lista;
}
const ler = (p) => (existsSync(p) ? readFileSync(p, 'utf8').replace(/\r\n/g, '\n') : null);
// Os mesmos pulos de testar.mjs (disco, sistema, processos), mais o relógio:
// no navegador a hora vem da página, no app vem do sistema.
const PULAR = /arquivos\.|\.salvar\("[^"]*\.(png|svg)"|imagens\.ler\(|dados\.ler(Csv|Json)\(|sistema\.|tempo_medicao|niveis_da_turma|tempo\.|importar tempo|medir\(|cronometr/;
const IMPORTA_ARQUIVO = /importar[^\n]*de\s+"|importar\("/;
function projetoDaPasta(principal) {
  const dir = dirname(principal);
  const arquivos = {};
  const juntar = (d) => {
    for (const nome of readdirSync(d)) {
      const p = join(d, nome);
      if (statSync(p).isDirectory()) juntar(p);
      else if (nome.endsWith('.gandr')) arquivos[relative(dir, p).split('\\').join('/')] = ler(p);
    }
  };
  juntar(dir);
  return { principal: relative(dir, principal), arquivos };
}
{
  const lista = programas(join(raiz, 'conformidade'), []);
  let iguais = 0;
  let pulados = 0;
  const diferentes = [];
  const inicio = Date.now();
  for (const p of lista) {
    const texto = ler(p);
    const rel = relative(join(raiz, 'conformidade'), p);
    if (PULAR.test(texto) || PULAR.test(rel) || existsSync(join(dirname(p), 'pacote.toml'))) {
      pulados++;
      continue;
    }
    const entrada = ler(p.replace(/\.gandr$/, '.entrada')) || '';
    const passos = Number((texto.split('\n')[0].match(/^\/\/ passos:\s*(\d+)/) || [])[1]) || 200000000;
    const [op, args] = IMPORTA_ARQUIVO.test(texto)
      ? ['executarProjeto', [projetoDaPasta(p), entrada, passos, SEMENTE]]
      : ['executar', [texto, entrada, passos, SEMENTE]];
    let a;
    let b;
    try {
      a = JSON.stringify(g[op](...args));
    } catch (e) {
      a = `exceção: ${e.message}`;
    }
    try {
      b = JSON.stringify(await n[op](...args));
    } catch (e) {
      b = `exceção: ${e.message}`;
    }
    if (a === b) iguais++;
    else diferentes.push(`${rel}\n  navegador: ${a.slice(0, 300)}\n  app:       ${b.slice(0, 300)}`);
  }
  console.log(`conformidade nos dois transportes: ${iguais} iguais, ${diferentes.length} diferentes, ${pulados} pulados (de ${lista.length}) em ${Date.now() - inicio} ms`);
  confere(diferentes.length === 0, 'toda a conformidade responde igual no navegador e no app', diferentes.slice(0, 8).join('\n'));
  confere(iguais >= 300, `pelo menos 300 programas conferidos nos dois (${iguais})`);
}

ponte.stdin.end();
console.log(`${total - falhas} de ${total} verificações do app de computador passaram`);
process.exit(falhas ? 1 : 0);
