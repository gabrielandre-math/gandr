// Testes do editor web no Node 22 (sem navegador).
//
//   node web/testes/testar.mjs                       lê web/dist/
//   node web/testes/testar.mjs --url http://localhost:8000/
//                                                    baixa o site servido
//
// Carrega o gandr.wasm, chama as exportações pela mesma ponte da página
// (nucleo.js) e confere saída, rastro, diagnósticos, formatação, diagramas,
// tradução, explicações, funções proibidas e o exercício de exemplo. Roda o
// Web Worker (trabalhador.js) num contexto simulado e passa a suíte de
// conformidade inteira pelo .wasm, comparando com as saídas esperadas (os
// programas com módulos rodam como projetos de vários arquivos). Também
// testa os projetos (projeto.js): nomes, exportar e importar em .json e .zip,
// e a guarda no navegador, o link compartilhado e os exemplos por nível.

import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { deflateRawSync } from 'node:zlib';
import { Worker } from 'node:worker_threads';
import { createRequire } from 'node:module';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const aqui = dirname(fileURLToPath(import.meta.url));
const web = join(aqui, '..');
const raiz = join(web, '..');
const require = createRequire(import.meta.url);

const iUrl = process.argv.indexOf('--url');
const base = iUrl > 0 ? process.argv[iUrl + 1] : null;

async function arquivoDoSite(nome) {
  if (base) {
    const r = await fetch(new URL(nome, base));
    if (!r.ok) throw new Error(`${nome}: HTTP ${r.status}`);
    return { bytes: new Uint8Array(await r.arrayBuffer()), tipo: r.headers.get('content-type') || '' };
  }
  return { bytes: readFileSync(join(web, 'dist', nome)), tipo: '' };
}

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log(typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe, null, 1).slice(0, 1500));
  }
}
const igual = (a, b, mensagem) => confere(a === b, `${mensagem}\n  esperado: ${JSON.stringify(b)}\n  obtido:   ${JSON.stringify(a)}`);

// ----- carregar ------------------------------------------------------------------------

const wasm = await arquivoDoSite('gandr.wasm');
if (base) confere(/application\/wasm/.test(wasm.tipo), `o servidor manda gandr.wasm como application/wasm (veio ${wasm.tipo})`);
for (const f of ['index.html', 'estilo.css', 'app.js', 'desenhos.js', 'markdown.js', 'realce.js', 'chamadas.js', 'nucleo.js', 'trabalhador.js', 'projeto.js', 'compartilhar.js', 'exemplos.js',
  'exemplos/indice.txt', 'exemplos/poo/escola/modelos/pessoa.gandr',
  'fontes/Onest-wght.ttf', 'fontes/OFL.txt', 'imagens/icone.svg', 'imagens/icone.png', 'exemplos/soma.json', 'exemplos/ola.gandr']) {
  try {
    const a = await arquivoDoSite(f);
    confere(a.bytes.length > 0, `${f} existe e não está vazio`);
  } catch (e) {
    confere(false, `${f}: ${e.message}`);
  }
}

const modulo = await WebAssembly.compile(wasm.bytes);
const nomesExportados = WebAssembly.Module.exports(modulo).map((e) => e.name);
for (const n of ['memory', 'alocar', 'liberar', 'verificar', 'executar', 'rastrear', 'formatar', 'diagrama_classes',
  'fluxograma', 'funcoes', 'traduzir', 'explicar', 'usos_proibidos', 'versao', 'definir_relogio', 'definir_semente',
  'verificar_projeto', 'executar_projeto', 'rastrear_projeto', 'testar_projeto', 'repl_avaliar', 'repl_reiniciar', 'executar_interativo', 'arvore_chamadas', 'traduzir_projeto']) {
  confere(nomesExportados.includes(n), `o .wasm exporta ${n}`);
}
{
  const imports = WebAssembly.Module.imports(modulo).map((i) => `${i.module}.${i.name}:${i.kind}`);
  igual(imports.slice().sort().join(), 'gandr.agora_ms:function,gandr.pedir_linha:function,gandr.transmitir:function', 'o .wasm só importa o leia interativo, a saída em fluxo e o relógio dela');
}

const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(modulo);
confere(/^\d+\.\d+\.\d+/.test(g.versao()), `versão: ${g.versao()}`);

// ----- verificar -------------------------------------------------------------------------

{
  const ds = g.verificar('var total = 3;\nescreva("Total: " + total);\n');
  igual(ds.length, 1, 'verificar acha um erro');
  igual(ds[0].codigo, 'E2001', 'código do erro');
  igual(ds[0].linha, 2, 'linha do erro');
  igual(ds[0].coluna, 9, 'coluna do erro');
  igual(ds[0].fim.linha, 2, 'linha do fim do erro');
  confere(ds[0].fim.coluna > 9, 'o fim do erro vem depois do começo');
  igual(ds[0].severidade, 'erro', 'severidade');
  confere(ds[0].mensagem && ds[0].sugestao, 'mensagem e sugestão', ds[0]);
  confere('explicacao' in ds[0], 'campo explicacao presente');
  igual(g.verificar('escreva(1);\n').length, 0, 'código certo não tem diagnósticos');
  // coluna em UTF-16: o emoji conta 2
  const e = g.verificar('var s = "😀" + 1;\n').filter((d) => d.severidade === 'erro');
  confere(e.length === 1 && e[0].coluna === 9 && e[0].fim.coluna === 13, 'colunas contam unidades UTF-16', e);
  const n = g.verificar('var total = 0;\npara i de 1 até 5 {\n    totl += i;\n}\n');
  confere(n.some((d) => d.codigo.startsWith('E2') && d.linha === 3 && d.coluna === 5), 'nome não definido na linha 3 coluna 5', n);
}

// ----- executar --------------------------------------------------------------------------

{
  const r = g.executar('escreva("Olá, mundo!");\n', '');
  igual(r.saida, 'Olá, mundo!\n', 'saída do olá');
  igual(r.erro, null, 'olá sem erro');
  igual(r.compilou, true, 'olá compilou');

  const soma = g.executar('var a = inteiro(leia());\nvar b = inteiro(leia());\nescreva(a + b);\n', '2\n3\n');
  igual(soma.saida, '5\n', 'leia lê a entrada linha a linha');

  const div = g.executar('var a = 10;\nvar b = 0;\nescreva("antes");\nescreva(a / b);\n', '');
  igual(div.saida, 'antes\n', 'saída antes do erro');
  igual(div.erro && div.erro.codigo, 'E3002', 'divisão por zero');
  igual(div.erro && div.erro.linha, 4, 'linha do erro de execução');
  confere(div.diagnosticos.some((d) => d.codigo === 'E3002' && d.linha === 4 && d.sugestao), 'diagnóstico do erro de execução com sugestão', div.diagnosticos);

  const pilha = g.executar('função f(n: inteiro): inteiro {\n    retorna 10 / n;\n}\nfunção g(n: inteiro): inteiro {\n    retorna f(n);\n}\nescreva(g(0));\n', '');
  const dp = pilha.diagnosticos.find((d) => d.codigo === pilha.erro?.codigo);
  confere(dp && dp.pilha.length >= 2 && dp.pilha.every((q) => q.linha > 0), 'erro dentro de função traz a pilha com linhas', pilha);

  const laco = g.executar('var i = 0;\nenquanto verdadeiro { i += 1; }\n', '', 100000);
  igual(laco.erro && laco.erro.codigo, 'E3021', 'limite de instruções');

  const comp = g.executar('escreva(naoExiste);\n', '');
  igual(comp.compilou, false, 'erro de compilação não executa');
  confere(comp.diagnosticos.length > 0 && comp.diagnosticos[0].linha === 1, 'diagnóstico de compilação', comp);

  // a semente vem do JavaScript: a mesma semente dá o mesmo sorteio
  const sorteio = 'importar aleatório;\nescreva(aleatório.inteiro(1, 1000000));\nescreva(aleatório.inteiro(1, 1000000));\n';
  const s1 = g.executar(sorteio, '', 0, 42);
  const s2 = g.executar(sorteio, '', 0, 42);
  const s3 = g.executar(sorteio, '', 0, 43);
  confere(s1.erro === null && s1.saida === s2.saida, 'mesma semente, mesmo sorteio', [s1, s2]);
  confere(s1.saida !== s3.saida, 'semente diferente, outro sorteio', [s1.saida, s3.saida]);

  // o relógio vem do JavaScript e tempo.dormir só adianta o relógio
  const tempo = g.executar('importar tempo;\nvar a = tempo.milissegundos();\ntempo.dormir(1500);\nescreva(tempo.milissegundos() - a);\nescreva(tempo.agora() > 1000000000);\nescreva(tamanho(tempo.data()));\n', '');
  confere(tempo.erro === null && tempo.saida === '1500\nverdadeiro\n10\n', 'tempo no navegador (relógio informado pela página)', tempo);

  const arq = g.executar('#nível poo\nimportar arquivos;\ntente {\n    escreva(arquivos.ler("x.txt"));\n} pegue (erro: ErroDeArquivo) {\n    escreva("sem arquivos");\n}\n', '');
  igual(arq.saida, 'sem arquivos\n', 'arquivos não existem no navegador, mas o erro é tratável');

  // recursão funda (a máquina não usa a pilha do Rust nas chamadas)
  const fundo = g.executar('função f(n: inteiro): inteiro {\n    se n == 0 { retorna 0; }\n    retorna 1 + f(n - 1);\n}\nescreva(f(5000));\n', '');
  igual(fundo.saida, '5000\n', 'recursão com 5000 chamadas');
  const infinita = g.executar('função f(n: inteiro): inteiro {\n    retorna f(n + 1);\n}\nescreva(f(0));\n', '');
  igual(infinita.erro && infinita.erro.codigo, 'E3020', 'recursão infinita dá estouro de pilha');
}

// ----- rastrear --------------------------------------------------------------------------

{
  const codigo = 'var v = [3, 1, 2];\nvar soma = 0;\npara cada x em v {\n    soma += x;\n}\nescreva(soma);\n';
  const r = g.rastrear(codigo, '', 0);
  igual(r.compilou, true, 'rastro compilou');
  igual(r.saida, '6\n', 'saída do rastro');
  igual(r.erro, null, 'rastro sem erro');
  confere(r.passos.length > 5, `rastro com vários passos (${r.passos.length})`);
  igual(r.passos[0].linha, 1, 'o primeiro passo está na linha 1');
  confere(/começa/.test(r.passos[0].explicacao), 'explicação do primeiro passo', r.passos[0].explicacao);
  const p = r.passos.find((x) => x.globais.some((v) => v.nome === 'v' && v.valor.ref !== undefined));
  confere(p && p.montao[String(p.globais.find((v) => v.nome === 'v').valor.ref)].tipo === 'vetor', 'v aponta para um vetor no montão', p);
  confere(r.passos.some((x) => /`soma` passou de/.test(x.explicacao)), 'explicação fala da soma mudando');
  for (const k of ['linha', 'coluna', 'arquivo', 'explicacao', 'saida', 'quadros', 'globais', 'montao']) {
    confere(k in r.passos[0], `passo tem o campo ${k}`);
  }
  for (const k of ['arquivo', 'saida', 'erro', 'truncado', 'contadores', 'passos', 'diagnosticos']) confere(k in r, `rastro tem o campo ${k}`);
  igual(r.passos[0].quadros[0].funcao, 'programa principal', 'nome do quadro principal');

  const f = g.rastrear('função dobro(x: inteiro): inteiro {\n    var y = x * 2;\n    retorna y;\n}\nescreva(dobro(4));\n', '', 0);
  const dentro = f.passos.find((x) => x.quadros.length === 2);
  confere(dentro && dentro.quadros[1].funcao === 'dobro' && dentro.quadros[1].variaveis.some((v) => v.nome === 'x' && v.valor.texto === '4'),
    'quadro da função com o parâmetro', dentro);
  confere(f.passos.some((x) => /chamou `dobro` com x = 4/.test(x.explicacao)), 'explicação da chamada');

  const obj = g.rastrear('classe Conta {\n    saldo: real = 0;\n}\nvar c = novo Conta();\nc.saldo = 10;\nescreva(c.saldo);\n', '', 0);
  confere(obj.passos.some((x) => Object.values(x.montao).some((c) => c.classe === 'Conta' && c.campos.saldo)), 'objeto com campos no montão', obj.passos.at(-1));

  const dic = g.rastrear('var d = {"a": 1};\nd["b"] = 2;\nescreva(d);\n', '', 0);
  confere(dic.passos.some((x) => Object.values(x.montao).some((c) => c.tipo === 'dicionario' && c.entradas.length === 2)), 'dicionário com entradas');

  const curto = g.rastrear('var i = 0;\nenquanto i < 1000 { i += 1; }\n', '', 50);
  igual(curto.passos.length, 50, 'máximo de passos respeitado');
  igual(curto.truncado, true, 'rastro truncado');

  const erro = g.rastrear('var v = [1];\nescreva(v[3]);\n', '', 0);
  igual(erro.erro && erro.erro.codigo, 'E3007', 'erro de execução no rastro');
  igual(erro.erro && erro.erro.linha, 2, 'linha do erro no rastro');

  const quebrado = g.rastrear('var x = \n', '', 0);
  igual(quebrado.compilou, false, 'rastro de código com erro');
  igual(quebrado.passos.length, 0, 'sem passos quando não compila');

  const entrada = g.rastrear('var nome = leia();\nescreva("Oi, ${nome}");\n', 'Ana\n', 0);
  igual(entrada.saida, 'Oi, Ana\n', 'rastro lê a entrada');
}

// ----- formatar, diagramas, funções, tradução, explicar -----------------------------------

{
  igual(g.formatar('se verdadeiro {\nescreva(1);\n}\n').codigo, 'se verdadeiro {\n    escreva(1);\n}\n', 'formatar');
  const f = g.formatar('se {\n');
  confere(f.codigo === null && f.diagnosticos.length > 0, 'formatar com erro de sintaxe', f);
  const deslocado = g.formatar('var a = 1\nvar b = 2\nescreva(a)😀\n').diagnosticos[0];
  confere(deslocado?.linha === 3 && deslocado.coluna === 11, 'formatar: o erro fica na coluna do que a pessoa escreveu, mesmo faltando `;` antes dele', deslocado);

  const classes = g.diagramaClasses('classe Animal {\n    nome: texto = "";\n    falar() { escreva(isto.nome); }\n}\nclasse Cão herda Animal {\n}\n');
  confere(classes.svg && classes.svg.startsWith('<svg') && classes.svg.includes('Animal') && classes.svg.includes('Cão'), 'diagrama de classes em SVG', classes);
  const fluxo = g.fluxograma('função f(n: inteiro): inteiro {\n    se n < 2 { retorna 1; }\n    retorna n * f(n - 1);\n}\nescreva(f(3));\n', 'f');
  confere(fluxo.svg && fluxo.svg.startsWith('<svg'), 'fluxograma de função', fluxo);
  confere(g.fluxograma('escreva(1);\n', '').svg, 'fluxograma do programa principal');
  const semFuncao = g.fluxograma('escreva(1);\n', 'naoTem');
  confere(semFuncao.svg === null && semFuncao.erro, 'fluxograma de função inexistente', semFuncao);
  confere(JSON.stringify(g.funcoes('função a() {}\nclasse C {\n    m() {}\n}\n')) === '["a","C.m"]', 'lista de funções');
  const comAbstrato = 'classe abstrata Animal {\n    abstrato som(): texto;\n    falar() { escreva(isto.som()); }\n}\n';
  const comCorpo = g.funcoes(comAbstrato);
  confere(JSON.stringify(comCorpo) === '["Animal.falar"]' && comCorpo.every((n) => g.fluxograma(comAbstrato, n).svg), 'a lista de fluxogramas só tem o que dá para desenhar', comCorpo);

  const tiposUml = g.umlTipos().tipos;
  confere(tiposUml.length === 14 && tiposUml[0].id === 'classes' && tiposUml.filter((t) => t.execucao).length === 5, 'os 14 diagramas da UML, cinco pela execução', tiposUml);
  const uml = g.umlGerar({ arquivos: { 'a.gandr': 'classe Animal {\n    nome: texto = "";\n}\nclasse Cão herda Animal {\n}\n' } }, 'classes', '', '');
  const dUml = uml.diagrama && JSON.parse(uml.diagrama);
  confere(uml.compilou && dUml.formato === 'gandr-uml' && dUml.nos.length === 2 && dUml.ligacoes[0].tipo === 'heranca' && uml.svg.startsWith('<svg'), 'UML de classes com herança', uml);
  const umlErro = g.umlGerar({ arquivos: { 'a.gandr': 'var x = \n' } }, 'classes', '', '');
  confere(umlErro.compilou === false && umlErro.diagnosticos.length > 0 && !umlErro.diagrama, 'UML de programa com erro devolve os diagnósticos', umlErro);
  const umlTipo = g.umlGerar({ arquivos: { 'a.gandr': 'escreva(1);\n' } }, 'naoExiste', '', '');
  confere(umlTipo.erro && !umlTipo.diagrama, 'UML de tipo desconhecido', umlTipo);

  const alg = 'algoritmo "soma"\nvar\n   a, b: inteiro\ninicio\n   a <- 2\n   b <- 3\n   escreval(a + b)\nfimalgoritmo\n';
  const t = g.traduzir('visualg', alg);
  igual(t.dialeto, 'VisuAlg', 'dialeto traduzido');
  confere(t.codigo && g.executar(t.codigo, '').saida === '5\n', 'VisuAlg traduzido roda', t);
  const por = g.traduzir('portugol', 'programa {\n  funcao inicio() {\n    escreva("oi")\n  }\n}\n');
  confere(por.codigo && g.executar(por.codigo, '').saida.includes('oi'), 'Portugol Studio traduzido roda', por);
  confere(g.traduzir('cobol', 'x').codigo === null, 'dialeto desconhecido');
  const projPy = { principal: 'programa.gandr', arquivos: { 'programa.gandr': 'escreva(7 / 2);\n' } };
  for (const alvo of ['python', 'javascript']) {
    const tr = g.traduzirProjeto(projPy, alvo);
    confere(tr.erro === null && tr.arquivos.length >= 2 && tr.arquivos[0].conteudo.includes('gandr.escreva'), `tradução para ${alvo}`, tr);
  }
  {
    const tr = g.traduzirProjeto(projPy, 'java');
    const nomes = tr.arquivos.map((a) => a.caminho).join();
    confere(tr.erro === null && nomes === 'Programa.java,Gandr.java' && tr.arquivos[0].conteudo.includes('System.out.println(7L / 2)'), 'tradução para java', nomes);
  }
  const recusada = g.traduzirProjeto({ principal: 'programa.gandr', arquivos: { 'programa.gandr': 'pausar()\n' } }, 'python');
  confere(recusada.erro && recusada.arquivos.length === 0, 'tradução recusada com diagnóstico', recusada);

  const ex = g.explicar('e3002');
  confere(ex.codigo === 'E3002' && ex.titulo && ex.explicacao, 'explicar E3002', ex);
  igual(g.explicar('X0000').explicacao, null, 'código inexistente');

  const usos = g.usosProibidos('var v = [3, 1];\nordenar(v);\nv.ordenar();\nescreva("ordenar(v)");\n// ordenar(v)\n', ['ordenar']);
  igual(JSON.stringify(usos.map((u) => [u.linha, u.coluna])), '[[2,1],[3,3]]', 'funções proibidas (fora de textos e comentários)');
}

// ----- projetos de vários arquivos no .wasm --------------------------------------------------

{
  const util = 'exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n\nexportar função dividir(a: inteiro, b: inteiro): inteiro {\n    retorna a / b;\n}\n';
  const proj = {
    principal: 'programa.gandr',
    arquivos: { 'programa.gandr': 'importar { dobro, dividir } de "util/contas";\nescreva(dobro(21));\nescreva(dividir(1, 0));\n', 'util/contas.gandr': util },
  };
  const r = g.executarProjeto(proj, '');
  igual(r.saida, '42\n', 'projeto: importar entre arquivos');
  igual(r.erro && r.erro.arquivo, 'util/contas.gandr', 'projeto: o erro de execução diz o arquivo');
  igual(r.erro && r.erro.linha, 6, 'projeto: linha do erro no arquivo importado');
  const dp = r.diagnosticos.find((d) => d.severidade === 'erro');
  confere(dp && dp.pilha.some((q) => q.arquivo === 'programa.gandr' && q.linha === 3), 'projeto: a pilha diz arquivo e linha de cada chamada', dp);
  igual(g.verificarProjeto(JSON.stringify(proj)).length, 0, 'projeto: verificar aceita o projeto em texto');
  const quebrado = g.verificarProjeto({ principal: 'a.gandr', arquivos: { 'a.gandr': 'importar { f } de "b";\nescreva(f());\n', 'b.gandr': 'exportar função f(): inteiro {\n    retorna "x";\n}\n' } });
  confere(quebrado.length && quebrado[0].arquivo === 'b.gandr' && quebrado[0].linha === 2, 'projeto: erro de compilação no arquivo importado', quebrado);
  const comoPrincipal = g.verificarProjeto({ principal: 'b.gandr', arquivos: { 'a.gandr': 'escreva(1);\n', 'b.gandr': 'escreva(y);\n' } });
  confere(comoPrincipal.length === 1 && comoPrincipal[0].arquivo === 'b.gandr', 'projeto: verificar o arquivo aberto como principal', comoPrincipal);
  const rastro = g.rastrearProjeto(proj, '', 0);
  confere(rastro.passos.some((p) => p.arquivo === 'util/contas.gandr'), 'projeto: o rastro passa pelo arquivo importado');
  let lancou = false;
  try {
    g.verificarProjeto('{');
  } catch (e) {
    lancou = /projeto inválido/.test(e.message);
  }
  confere(lancou, 'projeto inválido vira exceção no JavaScript');
}

// ----- linha do tempo aos pedaços e teste de mesa -----------------------------------------

{
  const prog = { arquivos: { 'p.gandr': 'var v = [3, 1, 2];\nvar t = v[0];\nv[0] = v[1];\nv[1] = t;\nescreva(v);\n' } };
  const r = g.viagemGravar(prog, '', 0);
  igual(r.total, 5, 'viagem: total de passos gravados');
  confere(r.compilou && !r.passos, 'viagem: a gravação não manda os passos', r);
  const ps = g.viagemPassos(4, 10).passos;
  confere(ps.length === 1 && ps[0].passo === 4 && ps[0].linha === 5, 'viagem: um passo pedido pelo número', ps);
  const m = g.viagemMesa(0, 0);
  igual(m.proximo, null, 'mesa: tudo num pedido');
  igual(m.linhas.map((l) => l.linha).join(','), '1,2,3,4,5', 'mesa: uma linha por mudança');
  const v3 = m.linhas[2].valores[0];
  confere(v3.coluna === 'v' && v3.texto === '[1, 1, 2]' && v3.grade.tipo === 'vetor' && v3.grade.itens.join() === '1,1,2', 'mesa: vetor como grade', v3);
  igual(m.linhas[4].saida, '[1, 3, 2]\n', 'mesa: a última linha traz a saída');
  confere(g.viagemCsv().csv.startsWith('passo,linha,v,t,saída\n'), 'mesa: cabeçalho do CSV');
  const fx = g.viagemFluxo(0, '', '');
  confere(fx.chave === 'p.gandr:' && fx.svg.startsWith('<svg') && fx.nos.length > 0 && fx.atual !== null, 'fluxo vivo: desenho, contagens e caixa atual', fx);
  confere(!('svg' in g.viagemFluxo(4, '', fx.chave)), 'fluxo vivo: mesma chave volta sem desenho');
  const qf = g.viagemFluxos(0, []);
  confere(qf.ativa === 'p.gandr:' && qf.pilha.length === 1 && qf.fluxos.length === 1 && qf.fluxos[0].svg.startsWith('<svg') && qf.fluxos[0].atual !== null, 'quadro de fluxogramas: o programa principal aceso', qf);
  confere(!('svg' in g.viagemFluxos(4, ['p.gandr:']).fluxos[0]), 'quadro de fluxogramas: desenho que a página tem volta sem svg');
  const pr = g.viagemProcurar(0, false, [{ linha: 3, arquivo: 'p.gandr' }]);
  confere(pr.passo === 2 && pr.motivo === 'linha', 'próxima parada: linha marcada', pr);
  const pc = g.viagemProcurar(0, false, [{ linha: 4, arquivo: 'p.gandr', condicao: 't == 3' }, { linha: 2, arquivo: 'p.gandr', registro: 'v0 = {v[0]}' }]);
  confere(pc.passo === 3 && pc.motivo === 'linha' && pc.registros.length === 1 && pc.registros[0].texto === 'v0 = 3', 'próxima parada: condição e registro', pc);
  const av = g.viagemAvaliar(3, ['t', 'v[0] + v[1]', 'nada']);
  confere(av.valores[0].valor === '3' && av.valores[1].valor === '2' && av.valores[2].erro, 'observação: valores no passo', av);
  const pt = g.viagemProcurar(4, true, []);
  confere(pt.passo === 0 && pt.motivo === 'inicio', 'próxima parada para trás sem marcas: o começo', pt);
  g.viagemFechar();
  let lancou = false;
  try {
    g.viagemPassos(0, 1);
  } catch (e) {
    lancou = /não há gravação/.test(e.message);
  }
  confere(lancou, 'viagem: sem gravação vira exceção');
}

// ----- aba Big O: palpite pela leitura e medida por caso -----------------------------------

{
  const prog = { arquivos: { 'p.gandr': 'função ordenarPorInsercao(v: inteiro[]) {\n    para i de 1 até tamanho(v) - 1 {\n        var chave = v[i];\n        var j = i - 1;\n        enquanto j >= 0 e v[j] > chave {\n            v[j + 1] = v[j];\n            j -= 1;\n        }\n        v[j + 1] = chave;\n    }\n}\n' } };
  const fs = g.complexidadeFuncoes(prog).funcoes;
  igual(fs.length, 1, 'big o: uma função');
  igual(fs[0].palpite.notacao, 'O(n²)', 'big o: palpite pelos laços');
  igual(fs[0].casos.map((c) => c.chave).join(','), 'aleatoria,ordenada,invertida', 'big o: três casos para vetor de inteiro');
  const ordenada = g.complexidadeMedir(prog, 'ordenarPorInsercao', 'ordenada');
  igual(ordenada.ajuste.notacao, 'O(n)', 'big o: inserção num vetor já ordenado é linear');
  igual(ordenada.pontos.at(-1).n, 100000, 'big o: mede até 100.000');
  const invertida = g.complexidadeMedir(prog, 'ordenarPorInsercao', 'invertida');
  igual(invertida.ajuste.notacao, 'O(n²)', 'big o: inserção num vetor invertido é quadrática');
  confere(invertida.parada && invertida.parada.tipo === 'orcamento' && /passos/.test(invertida.parada.texto), 'big o: diz por que parou antes de 100.000', invertida.parada);
  igual(invertida.funcoes[0].nome, 'ordenarPorInsercao', 'big o: operações por função');
}

// ----- aba Testes: *.teste.gandr do projeto -------------------------------------------------

{
  const contas = 'exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n';
  const testes = 'importar { teste, afirmar } de testes;\nimportar { dobro } de "contas";\n' +
    'teste("certo", função() { afirmar.igual(dobro(2), 4); });\nteste("errado", função() {\n    afirmar.igual(dobro(2), 5);\n});\n';
  const p = { principal: 'contas.gandr', arquivos: { 'contas.gandr': contas, 'contas.teste.gandr': testes } };
  const r = g.testarProjeto(p, '', '', 0);
  confere(r.passou === 1 && r.falhou === 1 && r.com_erro === 0, 'testar_projeto conta os testes', r);
  const errado = r.arquivos[0].testes.find((t) => t.nome === 'errado');
  confere(errado && errado.situacao === 'falhou' && errado.linha === 5 && errado.arquivo === 'contas.teste.gandr', 'teste que falhou diz arquivo e linha', errado);
  igual(g.testarProjeto(p, '', 'certo', 0).falhou, 0, 'filtro de testes');
  igual(errado.local_linha, 4, 'teste diz a linha onde está escrito');
  igual(r.arquivos[0].testes.find((t) => t.nome === 'certo').local_linha, 3, 'teste de uma linha diz a própria linha');
  const repetido = g.testarProjeto(p, 'contas.teste.gandr', '=errado\n=outro', 0);
  confere(repetido.falhou === 1 && repetido.passou === 0 && repetido.arquivos[0].testes.length === 1, 'filtro com nomes exatos repete só as falhas', repetido);
  igual(g.testarProjeto(p, '', '=err', 0).arquivos[0].testes.length, 0, 'nome exato não aceita pedaço');
  igual(g.testarProjeto({ arquivos: { 'a.gandr': 'escreva(1);\n' } }, '', '', 0).arquivos.length, 0, 'projeto sem testes');
}

// ----- árvore de chamadas --------------------------------------------------------------------

{
  const fib = { arquivos: { 'f.gandr': 'função fib(n: inteiro): inteiro {\n    se n < 2 { retorna n; }\n    retorna fib(n - 1) + fib(n - 2);\n}\nescreva(fib(leia.inteiro()));\n' } };
  const r = g.arvoreChamadas(fib, '5\n', 0);
  confere(r.svg && r.svg.startsWith('<svg') && r.svg.includes('fib(5) = 5') && r.chamadas === 15, 'árvore de chamadas em SVG', r);
  confere(!g.arvoreChamadas({ arquivos: { 'a.gandr': 'escreva(x);\n' } }, '', 0).svg, 'sem árvore quando o programa tem erros');
}

// ----- terminal (REPL) ------------------------------------------------------------------------

{
  g.replReiniciar();
  igual(g.replAvaliar('var x = 40;', 0).valor, null, 'declaração no terminal não mostra valor');
  igual(g.replAvaliar('x + 2', 0).valor, '42', 'o terminal lembra as declarações');
  igual(g.replAvaliar('"oi"', 0).valor, '"oi"', 'texto aparece entre aspas no terminal');
  igual(g.replAvaliar('se verdadeiro {', 0).incompleto, true, 'bloco aberto pede mais linhas');
  igual(g.replAvaliar('escreva(x);', 0).saida, '40\n', 'saída do terminal');
  const r = g.replAvaliar('enquanto verdadeiro {}', 10000);
  igual(r.erro && r.erro.codigo, 'E3021', 'laço infinito no terminal para pelo limite');
  igual(g.replAvaliar('x', 0).valor, '40', 'a sessão continua depois de um erro');
  g.replReiniciar();
  confere(g.replAvaliar('x', 0).diagnosticos.some((d) => d.severidade === 'erro'), 'recomeçar esquece as declarações');
}

// ----- projeto.js: nomes, exportar, importar e guardar -------------------------------------

{
  const P = require(join(web, 'projeto.js'));
  igual(P.normalizarNome('./a/../b\\c.gandr'), 'b/c.gandr', 'normalizar nome');
  igual(P.validarNomeArquivo('util', []).nome, 'util.gandr', 'nome sem extensão ganha .gandr');
  confere(P.validarNomeArquivo('Util.gandr', ['util.gandr']).erro, 'nome repetido (sem diferenciar maiúsculas)');
  igual(P.validarNomeArquivo('notas.csv', []).nome, 'notas.csv', 'arquivo de dados');
  confere(P.validarNomeArquivo('foto.png', []).erro, 'só código e arquivos de texto');
  const comDados = P.novoProjeto('dados', [{ nome: 'recorde', texto: '7' }, { nome: 'p.gandr', texto: 'escreva(1);' }]);
  igual(comDados.principal, 'p.gandr', 'o principal é sempre um programa');
  igual(JSON.parse(P.paraVm(comDados, 'recorde')).principal, 'p.gandr', 'com os dados abertos, vale o programa principal');
  igual(P.importarJson(P.exportarJson(comDados)).arquivos.map((a) => a.nome).join(), 'recorde,p.gandr', 'os dados vão e voltam no .json');
  confere(P.validarNomeArquivo('../fora.gandr', []).erro, 'nome não sobe de pasta');
  igual(P.validarNomeArquivo('a.gandr', ['a.gandr'], 'a.gandr').nome, 'a.gandr', 'renomear para o mesmo nome');
  igual(P.textoInicial('algoritmos1'), '#nível algoritmos1\n\n', 'texto inicial com o nível padrão');
  igual(P.textoInicial('completo'), '', 'nível completo não escreve diretiva');

  const p = P.novoProjeto('Teste', [{ nome: 'programa.gandr', texto: 'escreva(1);\n' }]);
  P.criarArquivo(p, 'util/listas', 'exportar const N = 3;\n');
  igual(p.ativo, 'util/listas.gandr', 'arquivo criado vira a aba ativa');
  P.renomearArquivo(p, 'programa.gandr', 'principal.gandr');
  igual(p.principal, 'principal.gandr', 'renomear o principal atualiza o principal');
  let erro = '';
  try {
    P.renomearArquivo(p, 'principal.gandr', 'util/listas.gandr');
  } catch (e) {
    erro = e.message;
  }
  confere(/Já existe/.test(erro), 'renomear para um nome que já existe', erro);
  igual(JSON.parse(P.paraVm(p)).principal, 'principal.gandr', 'paraVm usa o principal');
  igual(JSON.parse(P.paraVm(p, 'util/listas.gandr')).principal, 'util/listas.gandr', 'paraVm com outro principal');
  P.apagarArquivo(p, 'util/listas.gandr');
  igual(p.arquivos.length, 1, 'apagar arquivo');
  erro = '';
  try {
    P.apagarArquivo(p, 'principal.gandr');
  } catch (e) {
    erro = e.message;
  }
  confere(/pelo menos um/.test(erro), 'não apaga o último arquivo');

  const completo = P.novoProjeto('Escola São José', [
    { nome: 'principal.gandr', texto: 'importar { Turma } de "turma";\nescreva(Turma);\n' },
    { nome: 'turma.gandr', texto: 'exportar const Turma = "POO ção 😀";\n' },
    { nome: 'modelos/pessoa.gandr', texto: '// vazio\n' },
  ], 'principal.gandr');
  const json = P.exportarJson(completo);
  const devolta = P.importarJson(json);
  confere(devolta.nome === 'Escola São José' && devolta.principal === 'principal.gandr' && devolta.arquivos.length === 3
    && devolta.arquivos[1].texto.includes('😀'), 'exportar e importar em JSON', devolta);
  confere(devolta.id !== completo.id, 'projeto importado ganha id novo');
  erro = '';
  try {
    P.importarJson('{"formato":"outro"}');
  } catch (e) {
    erro = e.message;
  }
  confere(/formato desconhecido/.test(erro), 'JSON de outro formato é recusado', erro);
  igual(g.executarProjeto(P.paraVm(devolta), '').saida, 'POO ção 😀\n', 'o projeto importado roda');

  const zip = P.criarZip(completo, new Date(2026, 0, 2, 3, 4, 6));
  igual(zip[0] + zip[1] * 256, 0x4b50, 'o .zip começa com PK');
  const entradas = await P.lerEntradasZip(zip);
  igual(entradas.map((e) => e.nome).join(','), 'principal.gandr,turma.gandr,modelos/pessoa.gandr,projeto.json', 'arquivos no .zip');
  const doZip = await P.importarZip(zip);
  confere(doZip.nome === 'Escola São José' && doZip.principal === 'principal.gandr' && doZip.arquivos.length === 3
    && doZip.arquivos[1].texto === completo.arquivos[1].texto, 'exportar e importar em .zip', doZip);
  igual(P.crc32(new TextEncoder().encode('123456789')).toString(16), 'cbf43926', 'CRC-32 de referência');

  // .zip comprimido (deflate) de uma pasta, como os que o sistema operacional gera
  function zipDeflate(arquivos) {
    const cod = new TextEncoder();
    const partes = [];
    const central = [];
    let desl = 0;
    for (const [nome, texto] of arquivos) {
      const n = cod.encode(nome);
      const dados = cod.encode(texto);
      const comp = new Uint8Array(deflateRawSync(dados));
      const l = Buffer.alloc(30);
      l.writeUInt32LE(0x04034b50, 0); l.writeUInt16LE(20, 4); l.writeUInt16LE(0x0800, 6); l.writeUInt16LE(8, 8);
      l.writeUInt32LE(P.crc32(dados), 14); l.writeUInt32LE(comp.length, 18); l.writeUInt32LE(dados.length, 22); l.writeUInt16LE(n.length, 26);
      partes.push(l, n, comp);
      const c = Buffer.alloc(46);
      c.writeUInt32LE(0x02014b50, 0); c.writeUInt16LE(20, 4); c.writeUInt16LE(20, 6); c.writeUInt16LE(0x0800, 8); c.writeUInt16LE(8, 10);
      c.writeUInt32LE(P.crc32(dados), 16); c.writeUInt32LE(comp.length, 20); c.writeUInt32LE(dados.length, 24); c.writeUInt16LE(n.length, 28);
      c.writeUInt32LE(desl, 42);
      central.push(c, n);
      desl += 30 + n.length + comp.length;
    }
    const tam = central.reduce((s, b) => s + b.length, 0);
    const f = Buffer.alloc(22);
    f.writeUInt32LE(0x06054b50, 0); f.writeUInt16LE(arquivos.length, 8); f.writeUInt16LE(arquivos.length, 10); f.writeUInt32LE(tam, 12); f.writeUInt32LE(desl, 16);
    return new Uint8Array(Buffer.concat([...partes, ...central, f]));
  }
  const pasta = zipDeflate([['meu-trabalho/programa.gandr', 'importar { x } de "lib/x";\r\nescreva(x);\r\n'], ['meu-trabalho/lib/x.gandr', 'exportar const x = 5;\n'], ['meu-trabalho/notas.txt', '8.5'], ['meu-trabalho/foto.png', 'ignorar']]);
  const daPasta = await P.importarZip(pasta);
  confere(daPasta.nome === 'meu-trabalho' && daPasta.arquivos.length === 3 && daPasta.arquivos[0].nome === 'programa.gandr'
    && !daPasta.arquivos[0].texto.includes('\r'), 'importar .zip comprimido de uma pasta', daPasta);
  igual(g.executarProjeto(P.paraVm(daPasta), '').saida, '5\n', 'o projeto do .zip comprimido roda');

  // guarda no navegador
  const m = new Map();
  const ls = { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
  m.set('gandr.codigo', 'escreva("antigo");\n');
  const arm = P.criarArmazem(ls);
  const migrado = arm.migrarAntigo();
  confere(migrado && migrado.arquivos[0].texto === 'escreva("antigo");\n' && arm.listar().length === 1, 'o código do editor antigo vira um projeto');
  igual(arm.migrarAntigo(), null, 'a migração acontece uma vez só');
  const aberto = completo.arquivos[0];
  arm.salvar(completo);
  confere(completo.arquivos[0] === aberto, 'salvar mantém os objetos dos arquivos (o editor guarda referência ao aberto)');
  igual(arm.listar()[0].id, completo.id, 'o projeto salvo por último vem primeiro na lista');
  igual(arm.carregar(completo.id).arquivos.length, 3, 'carregar projeto guardado');
  arm.apagar(completo.id);
  confere(arm.carregar(completo.id) === null && arm.listar().length === 1, 'apagar projeto guardado');
  const quebrado = P.criarArmazem({ getItem: () => { throw new Error('bloqueado'); }, setItem: () => { throw new Error('cheio'); }, removeItem() {} });
  confere(quebrado.listar().length === 0 && quebrado.salvar(P.novoProjeto('x')) === false, 'sem localStorage o editor continua funcionando');
}

// ----- compartilhar por link -------------------------------------------------------------

{
  const C = require(join(web, 'compartilhar.js'));
  const P = require(join(web, 'projeto.js'));
  const bytes = new Uint8Array(256).map((_, i) => i);
  for (const n of [0, 1, 2, 3, 4, 5, 255, 256]) {
    const b = bytes.subarray(0, n);
    const t = C.paraBase64Url(b);
    confere(/^[A-Za-z0-9_-]*$/.test(t) && C.deBase64Url(t).join() === b.join(), `base64url ida e volta com ${n} bytes`);
  }
  igual(C.paraBase64Url(new TextEncoder().encode('Olá?>')), 'T2zDoT8-', 'base64url usa - e _ e não tem =');

  const repetido = 'escreva("olá, mundo");\n'.repeat(200) + 'ção 😀 \u0000 fim';
  const cru = new TextEncoder().encode(repetido);
  const lz = C.lzComprimir(cru);
  confere(lz.length < cru.length / 5, `LZ comprime texto repetitivo (${cru.length} -> ${lz.length} bytes)`);
  igual(new TextDecoder().decode(C.lzDescomprimir(lz)), repetido, 'LZ ida e volta');
  const aleatorio = new Uint8Array(5000).map(() => Math.floor(Math.random() * 256));
  igual(C.lzDescomprimir(C.lzComprimir(aleatorio)).join(), aleatorio.join(), 'LZ ida e volta com bytes aleatórios');
  igual(C.lzDescomprimir(C.lzComprimir(new Uint8Array(0))).length, 0, 'LZ de nada');
  let erro = '';
  try {
    C.lzDescomprimir(Uint8Array.from([1, 9, 0, 0]));
  } catch (e) {
    erro = e.message;
  }
  confere(/corrompido/.test(erro), 'LZ recusa cópia antes do começo', erro);
  erro = '';
  try {
    C.lzDescomprimir(C.lzComprimir(new Uint8Array(100000)), 1000);
  } catch (e) {
    erro = e.message;
  }
  confere(/grande/.test(erro), 'LZ tem limite de tamanho', erro);

  const p = P.novoProjeto('Escola São José', [
    { nome: 'principal.gandr', texto: 'importar { x } de "lib/x";\nescreva(x);\n' },
    { nome: 'lib/x.gandr', texto: 'exportar const x = "ção 😀";\n' },
  ]);
  for (const lzForcado of [false, true]) {
    const frag = await C.fragmentoDoProjeto(p, { entrada: '7\n', lz: lzForcado });
    confere(frag.startsWith(lzForcado ? 'p=l' : 'p=d') && /^p=[A-Za-z0-9_-]+$/.test(frag), `fragmento ${lzForcado ? 'LZ' : 'deflate'} só com caracteres de URL`, frag);
    const d = await C.projetoDoFragmento('#' + frag);
    confere(d.nome === 'Escola São José' && d.principal === 'principal.gandr' && d.arquivos.length === 2 && d.entrada === '7\n'
      && d.arquivos[1].texto === 'exportar const x = "ção 😀";\n', `link ${lzForcado ? 'LZ' : 'deflate'} ida e volta`, d);
    igual(g.executarProjeto({ principal: d.principal, arquivos: Object.fromEntries(d.arquivos.map((a) => [a.nome, a.texto])) }, '').saida, 'ção 😀\n', 'o projeto do link roda');
  }
  const so = await C.projetoDoFragmento(await C.fragmentoDoProjeto(p, { arquivo: 'lib/x.gandr' }));
  confere(so.arquivos.length === 1 && so.principal === 'lib/x.gandr' && so.entrada === '', 'link de um arquivo só', so);
  igual(await C.projetoDoFragmento('#outra=coisa'), null, 'fragmento que não é de projeto');
  for (const ruim of ['#p=dAAAA', '#p=lQQ', '#p=x123', '#p=d' + C.paraBase64Url(new TextEncoder().encode('lixo'))]) {
    erro = '';
    try {
      await C.projetoDoFragmento(ruim);
    } catch (e) {
      erro = e.message;
    }
    confere(erro.length > 0, `link quebrado dá mensagem de erro (${ruim})`, erro);
  }
  const grande = 'var x = 1;\n'.repeat(5000);
  const fg = await C.fragmentoDoProjeto(P.novoProjeto('g', [{ nome: 'a.gandr', texto: grande }]));
  confere(fg.length < grande.length / 20, `link de código repetitivo fica curto (${grande.length} -> ${fg.length})`);
}

// ----- exemplos por nível ------------------------------------------------------------------

{
  const X = require(join(web, 'exemplos.js'));
  const P = require(join(web, 'projeto.js'));
  const indice = X.lerIndice(new TextDecoder().decode((await arquivoDoSite('exemplos/indice.txt')).bytes));
  confere(indice.some((i) => i.caminho === 'media.gandr' && i.nivel === 'algoritmos1'), 'o índice dos exemplos traz o nível', indice.slice(0, 3));
  const grupos = X.grupos(indice);
  const titulos = grupos.map((gr) => gr.titulo);
  confere(['Algoritmos 1', 'Algoritmos 2', 'POO', 'Testes'].every((t) => titulos.includes(t)), 'menu de exemplos agrupado por nível', titulos);
  confere(titulos.includes('Estruturas de dados'), 'o curso de estruturas aparece no menu', titulos);
  confere(!titulos.includes('Outros'), 'grupos vazios não aparecem', titulos);
  const citados = new Set(grupos.flatMap((gr) => gr.exemplos.flatMap((ex) => ex.arquivos)));
  const soltos = indice.filter((i) => !citados.has(i.caminho) && !/\.teste\.gandr$/.test(i.caminho));
  igual(soltos.length, 0, 'todo programa de exemplos/ aparece no menu');
  // um exemplo novo de estruturas aparece sem mexer no catálogo
  const comNovo = X.grupos([...indice, { caminho: 'estruturas/pilha_de_pratos.gandr', nivel: 'estruturas' }]);
  const est = comNovo.find((gr) => gr.id === 'estruturas');
  confere(est && est.exemplos.some((ex) => ex.titulo === 'Pilha de pratos'), 'exemplo novo entra no grupo do seu nível', est);
  confere(X.grupos(indice.filter((i) => i.caminho !== 'poo/escola/turma.gandr')).every((gr) => gr.exemplos.every((ex) => !/Escola/.test(ex.titulo))),
    'exemplo com arquivo faltando sai do menu');
  const ids = new Set();
  for (const gr of grupos) {
    for (const ex of gr.exemplos) {
      confere(!ids.has(ex.id), `id único: ${ex.id}`);
      ids.add(ex.id);
      const arquivos = X.nomesNoProjeto(ex).map(({ caminho, nome }) => ({ nome, texto: readFileSync(join(raiz, 'exemplos', caminho), 'utf8') }));
      const p = P.novoProjeto(ex.titulo, arquivos);
      const ds = g.verificarProjeto(P.paraVm(p));
      const erros = ds.filter((d) => d.severidade === 'erro');
      if (ex.comErro) confere(erros.length > 0, `o exemplo "${ex.titulo}" tem o erro de propósito`);
      else igual(erros.length, 0, `o exemplo "${ex.titulo}" compila sem erros (${erros.map((d) => d.codigo).join(', ')})`);
      // a diretiva do arquivo (ou a falta dela) cabe no nível do grupo
      if (!ex.comErro && gr.nivel !== 'completo') {
        const comNivel = P.novoProjeto(ex.titulo, arquivos.map((a) => ({ nome: a.nome, texto: /^#n[ií]vel/m.test(a.texto) ? a.texto : `#nível ${gr.nivel}\n${a.texto}` })));
        const dsNivel = g.verificarProjeto(P.paraVm(comNivel)).filter((d) => d.severidade === 'erro');
        igual(dsNivel.length, 0, `o exemplo "${ex.titulo}" cabe no nível ${gr.nivel} (${dsNivel.map((d) => d.codigo).join(', ')})`);
      }
      if (!ex.comErro) {
        const r = g.executarProjeto(P.paraVm(p), ex.entrada || '');
        confere(!r.erro, `o exemplo "${ex.titulo}" roda sem erro`, r.erro);
      }
    }
  }
  const escola = X.nomesNoProjeto(grupos.flatMap((gr) => gr.exemplos).find((ex) => /Escola/.test(ex.titulo))).map((a) => a.nome);
  igual(escola.join(), 'principal.gandr,turma.gandr,modelos/pessoa.gandr', 'o exemplo de vários arquivos tira a pasta do começo dos nomes');
}

// ----- trabalhador.js num contexto simulado -----------------------------------------------

async function trabalhadorSimulado() {
  const mensagens = [];
  const contexto = {
    console,
    TextEncoder,
    TextDecoder,
    WebAssembly,
    Date,
    Math,
    JSON,
    Promise,
    fetch: () => Promise.reject(new Error('sem rede no teste')),
    postMessage: (m) => mensagens.push(m),
  };
  contexto.self = contexto;
  contexto.importScripts = (...arquivos) => {
    for (const arquivo of arquivos) vm.runInContext(readFileSync(join(web, arquivo), 'utf8'), contexto, { filename: arquivo });
  };
  vm.createContext(contexto);
  vm.runInContext(readFileSync(join(web, 'trabalhador.js'), 'utf8'), contexto, { filename: 'trabalhador.js' });
  const esperar = async (cond) => {
    for (let i = 0; i < 200 && !cond(); i++) await new Promise((r) => setTimeout(r, 5));
  };
  const enviar = async (m) => {
    const antes = mensagens.length;
    contexto.onmessage({ data: m });
    await esperar(() => mensagens.length > antes);
    return mensagens[mensagens.length - 1];
  };
  contexto.onmessage({ data: { tipo: 'iniciar', modulo } });
  await esperar(() => mensagens.length > 0);
  return { mensagens, enviar };
}

const exercicio = JSON.parse(readFileSync(join(web, 'exemplos', 'soma.json'), 'utf8'));
{
  const w = await trabalhadorSimulado();
  igual(w.mensagens[0] && w.mensagens[0].tipo, 'pronto', 'o trabalhador avisa que carregou');
  const r = await w.enviar({ id: 1, op: 'executar', args: ['escreva(2 + 2);\n', '', 0] });
  confere(r.id === 1 && r.ok && r.resultado.saida === '4\n', 'o trabalhador executa', r);

  // exercício de exemplo
  igual(exercicio.formato, 'gandr-exercicio-1', 'formato do exercício de exemplo');
  const certo = '#nível algoritmos1\nvar a = inteiro(leia());\nvar b = inteiro(leia());\nescreva(a + b);\n';
  const t1 = await w.enviar({ id: 2, op: 'testar', args: [certo, exercicio.testes, exercicio.limite_passos] });
  confere(t1.ok && t1.resultado.length === 3 && t1.resultado.every((x) => x.passou), 'solução certa passa nos testes públicos', t1);
  const errado = '#nível algoritmos1\nvar a = inteiro(leia());\nvar b = inteiro(leia());\nescreva("Soma: ${a + b}");\n';
  const t2 = await w.enviar({ id: 3, op: 'testar', args: [errado, exercicio.testes, exercicio.limite_passos] });
  confere(t2.ok && t2.resultado.every((x) => !x.passou && x.obtido.startsWith('Soma: ')), 'saída diferente não passa', t2);
  const lento = 'var i = 0;\nenquanto verdadeiro { i += 1; }\n';
  const t3 = await w.enviar({ id: 4, op: 'testar', args: [lento, exercicio.testes.slice(0, 1), exercicio.limite_passos] });
  confere(t3.ok && !t3.resultado[0].passou && t3.resultado[0].erro.codigo === 'E3021', 'laço infinito para no limite do exercício', t3);
  const inicial = g.verificar(exercicio.arquivo_inicial);
  confere(!inicial.some((d) => d.severidade === 'erro'), 'o arquivo inicial do exercício compila', inicial);
  const proibida = g.usosProibidos('var v = [1, 2];\nescreva(v.somar());\n', exercicio.funcoes_proibidas);
  igual(proibida.length, 1, 'uso da função proibida do exercício');
  const op = await w.enviar({ id: 5, op: 'naoExiste', args: [] });
  confere(op.ok === false && /desconhecida/.test(op.erro), 'operação desconhecida dá erro', op);
}

// ----- leia interativo ------------------------------------------------------------------------

{
  const soma = { arquivos: { 'p.gandr': 'var a = leia.inteiro("a? ");\nvar b = leia.inteiro("b? ");\nescreva("soma: ${a + b}");\n' } };
  // a página responde na hora (como o modo que espera no trabalhador)
  const pedidos = [];
  const r = g.executarInterativo(soma, '2\n', 0, { pedirLinha: (novo) => (pedidos.push(novo), '5') });
  igual(r.saida, 'a? b? soma: 7\n', 'leia pergunta à página quando a entrada prévia acaba');
  igual(JSON.stringify(pedidos), JSON.stringify(['a? b? ']), 'a página recebe o que foi escrito até o pedido');
  igual(r.trechos.map((t) => `${t.tipo}:${t.texto}`).join('|'), 'saida:a? b? |entrada:5|saida:soma: 7\n', 'transcrição com a resposta no meio');
  igual(g.executarInterativo(soma, '', 0, { pedirLinha: () => null }).erro.codigo, 'E3030', 'fim da entrada dá o erro de sempre');
  // reexecução: para no pedido, roda de novo com as respostas
  const opcoes = { semente: 7, relogio: 1700000000000, pedirLinha: () => undefined };
  const r1 = g.executarInterativo(soma, '', 0, { ...opcoes, respostas: [] });
  confere(r1.falta_entrada && r1.saida === 'a? ' && !r1.erro, 'reexecução para no primeiro pedido', r1);
  const r2 = g.executarInterativo(soma, '', 0, { ...opcoes, respostas: ['3'] });
  confere(r2.falta_entrada && r2.saida === 'a? b? ', 'reexecução com uma resposta', r2);
  const r3 = g.executarInterativo(soma, '', 0, { ...opcoes, respostas: ['3', '4'] });
  confere(!r3.falta_entrada && r3.saida === 'a? b? soma: 7\n' && !r3.erro, 'reexecução até o fim', r3);
  // mesma semente e mesmo relógio: a saída até o pedido se repete
  const sorteio = { arquivos: { 's.gandr': 'importar tempo;\nescreva(aleatorio.inteiro(1, 1000000));\nescreva(tempo.milissegundos());\nvar x = leia();\nescreva(x);\n' } };
  const s1 = g.executarInterativo(sorteio, '', 0, { ...opcoes, respostas: [] });
  const s2 = g.executarInterativo(sorteio, '', 0, { ...opcoes, respostas: ['fim'] });
  confere(s1.compilou && s2.saida.startsWith(s1.saida) && s2.saida.endsWith('fim\n'), 'reexecução repete a saída com a mesma semente e o mesmo relógio', [s1, s2]);
}

// O modo que espera de verdade: trabalhador.js num worker_threads, parado em
// Atomics.wait até a "página" escrever a resposta no SharedArrayBuffer.
{
  const ponte = `
    const { parentPort, workerData } = require('node:worker_threads');
    const fs = require('node:fs');
    const vm = require('node:vm');
    const ctx = { console, TextEncoder, TextDecoder, WebAssembly, Date, Math, JSON, Promise, Atomics, SharedArrayBuffer,
      Int32Array, Uint8Array, setTimeout, fetch: () => Promise.reject(new Error('sem rede')),
      postMessage: (m) => parentPort.postMessage(m) };
    ctx.self = ctx;
    ctx.importScripts = (...as) => { for (const a of as) vm.runInContext(fs.readFileSync(workerData.web + '/' + a, 'utf8'), ctx, { filename: a }); };
    vm.createContext(ctx);
    vm.runInContext(fs.readFileSync(workerData.web + '/trabalhador.js', 'utf8'), ctx, { filename: 'trabalhador.js' });
    parentPort.on('message', (m) => ctx.onmessage({ data: m }));
  `;
  const w = new Worker(ponte, { eval: true, workerData: { web } });
  const canal = new SharedArrayBuffer(8 + 64 * 1024);
  const ctl = new Int32Array(canal, 0, 2);
  const responder = (linha) => {
    if (linha === null) Atomics.store(ctl, 0, 2);
    else {
      const b = new TextEncoder().encode(linha);
      new Uint8Array(canal, 8, b.length).set(b);
      Atomics.store(ctl, 1, b.length);
      Atomics.store(ctl, 0, 1);
    }
    Atomics.notify(ctl, 0);
  };
  const pedidos = [];
  const final = new Promise((resolver, rejeitar) => {
    const respostas = ['20', '22'];
    w.on('message', (m) => {
      if (m.tipo === 'pedirEntrada') {
        pedidos.push(m.saida);
        setTimeout(() => responder(respostas.shift() ?? null), 20); // o aluno demora um pouco
      } else if (m.id === 1) resolver(m);
    });
    w.on('error', rejeitar);
    setTimeout(() => rejeitar(new Error('tempo esgotado')), 10000);
  });
  w.postMessage({ tipo: 'iniciar', modulo, canal });
  const soma = { arquivos: { 'p.gandr': 'var a = leia.inteiro("a? ");\nvar b = leia.inteiro("b? ");\nescreva("soma: ${a + b}");\n' } };
  w.postMessage({ id: 1, op: 'executarInterativo', args: [soma, '', 0, { modo: 'bloquear' }] });
  try {
    const m = await final;
    confere(m.ok && m.resultado.saida === 'a? b? soma: 42\n', 'leia espera a resposta no trabalhador (Atomics.wait)', m);
    igual(JSON.stringify(pedidos), JSON.stringify(['a? ', 'b? ']), 'cada pedido traz só o que é novo');
  } catch (e) {
    confere(false, `leia interativo no worker: ${e.message}`);
  }
  await w.terminate();
}

// ----- preferências ---------------------------------------------------------------------------

{
  // Sem navegador não dá para abrir o diálogo; confere que os componentes do
  // editor (web/ui/src) e o app.js montado concordam nos campos e que tudo
  // fica guardado na mesma chave.
  const pagina = new TextDecoder().decode((await arquivoDoSite('index.html')).bytes);
  const app = new TextDecoder().decode((await arquivoDoSite('app.js')).bytes);
  const fontesUi = [];
  (function juntar(pasta) {
    for (const n of readdirSync(pasta)) {
      const c = join(pasta, n);
      if (statSync(c).isDirectory()) juntar(c);
      else if (/\.tsx?$/.test(n)) fontesUi.push(readFileSync(c, 'utf8'));
    }
  })(join(web, 'ui', 'src'));
  const ui = fontesUi.join('\n');
  confere(/<script type="module"[^>]*src="\.?\/?app\.js"/.test(pagina) && pagina.includes('estilo.css'), 'index.html carrega app.js como módulo e estilo.css');
  for (const id of ['dialogoPreferencias', 'prefTamanho', 'prefNivel', 'prefEntradaInterativa',
    'prefMostrarEntrada', 'prefLembrarPainel', 'btPreferenciasPadrao', 'caixaEntrada']) {
    confere(ui.includes(`id="${id}"`), `os componentes têm #${id}`);
    confere(new RegExp(`[\`'"]${id}[\`'"]`).test(app), `app.js usa #${id}`);
  }
  for (const chave of ['tamanhoFonte', 'nivelPadrao', 'entradaInterativa', 'mostrarEntrada', 'lembrarPainel', 'painel', 'ultimoProjeto']) {
    confere(new RegExp(`\\b${chave}:`).test(ui), `preferência ${chave} tem valor padrão`);
  }
  confere(ui.includes("'gandr.preferencias'") && app.includes('gandr.preferencias'), 'preferências guardadas em gandr.preferencias');
}

// ----- realce e markdown --------------------------------------------------------------------

{
  const { realcar } = require(join(web, 'realce.js'));
  const codigo = 'função f() { // <b>\n    escreva("a ${x + 1} b");\n}\n/* bloco /* aninhado */ fim */\nvar n = 3.5;\n';
  const h = realcar(codigo);
  const semTags = h.replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');
  igual(semTags, codigo, 'o realce preserva cada caractere');
  confere(!h.includes('<b>'), 'o realce escapa HTML do código');
  confere(h.includes('<span class="t-pal">função</span>') && h.includes('<span class="t-int">${</span>') && h.includes('<span class="t-num">3.5</span>'),
    'o realce marca palavras, interpolação e números', h);
  confere(h.includes('<span class="t-com">/* bloco /* aninhado */ fim */</span>'), 'comentário de bloco aninhado', h);

  const { renderizarMarkdown } = require(join(web, 'markdown.js'));
  const m = renderizarMarkdown('# Título\n\nTexto com **negrito**, *itálico* e `código`.\n\n- um\n- dois\n\n1. a\n2. b\n\n```\nvar x = 1 < 2\n```\n\n<script>alert(1)</script>\n');
  confere(m.includes('<h2>Título</h2>'), 'markdown: título', m);
  confere(m.includes('<strong>negrito</strong>') && m.includes('<em>itálico</em>') && m.includes('<code>código</code>'), 'markdown: ênfase e código', m);
  confere(m.includes('<ul><li>um</li><li>dois</li></ul>') && m.includes('<ol><li>a</li><li>b</li></ol>'), 'markdown: listas', m);
  confere(m.includes('<pre><code>var x = 1 &lt; 2</code></pre>'), 'markdown: bloco de código', m);
  confere(!m.includes('<script>') && m.includes('&lt;script&gt;'), 'markdown: HTML do texto é escapado', m);
  const e = renderizarMarkdown(exercicio.enunciado);
  confere(e.includes('<h2>O que fazer</h2>') && e.includes('<li>'), 'markdown do exercício de exemplo', e);
  confere(!renderizarMarkdown('soma_total e nome_completo').includes('<em>'), 'markdown: sublinhado dentro de nome não vira itálico');
}

// ----- figuras na saída de gráficos e imagens (web/desenhos.js) -------------------------------

{
  const D = require(join(web, 'desenhos.js'));
  // mostrar() segue o caminho do desenhar: a saída é o texto, e a figura diz qual trecho ela troca
  const prog = 'importar gráfico;\ngráfico.barras(["a", "b"], [1, 2]).mostrar();\nescreva("fim");\n';
  for (const [nome, r] of [
    ['executarProjeto', g.executarProjeto({ principal: 'p.gandr', arquivos: { 'p.gandr': prog } }, '', 0)],
    ['executar', g.executar(prog, '', 0)],
  ]) {
    confere(!r.saida.includes('\x1b') && r.saida.includes('│') && r.saida.endsWith('fim\n'), `figuras: ${nome} deixa o gráfico em texto na saída`, r.saida);
    const fig = r.figuras || [];
    confere(fig.length === 1 && fig[0].formato === 'svg' && fig[0].conteudo.startsWith('<svg') && fig[0].conteudo.endsWith('</svg>'), `figuras: ${nome} devolve o SVG do gráfico`, fig);
    igual(D.pedacosDaSaida(r.saida, fig).map((x) => x.tipo).join(), 'figura,saida', `figuras: ${nome} troca o trecho do gráfico pela figura`);
  }
  const it = g.executarInterativo({ principal: 'p.gandr', arquivos: { 'p.gandr': prog } }, '', 0, {});
  igual((it.trechos || []).map((t) => t.tipo).join(), 'figura,saida', 'figuras: a transcrição interativa traz o gráfico como figura');
}

// ----- conformidade pelo .wasm ------------------------------------------------------------------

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
// Diferenças esperadas no navegador: disco, sistema operacional, processos
// externos, níveis da turma (vêm do pacote.toml no disco) e relógio de
// verdade. Programas que importam outros arquivos (também com
// `importar("nome")`) rodam como projetos com todos os .gandr da mesma pasta
// (e subpastas). Gravar e ler imagens, gráficos e tabelas também usa o disco.
const PULAR_NO_NAVEGADOR = /arquivos\.|\.salvar\("[^"]*\.(png|svg)"|imagens\.ler\(|dados\.ler(Csv|Json)\(|sistema\.plataforma|sistema\.ambiente|sistema\.executar|tempo_medicao|niveis_da_turma/;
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
  let comoProjeto = 0;
  const diferentes = [];
  const inicio = Date.now();
  for (const p of lista) {
    const texto = ler(p);
    const rel = relative(join(raiz, 'conformidade'), p);
    // pacotes vêm do pacote.toml e da pasta de pacotes no disco
    const comPacotes = existsSync(join(dirname(p), 'pacote.toml'));
    if (PULAR_NO_NAVEGADOR.test(texto) || PULAR_NO_NAVEGADOR.test(rel) || comPacotes) {
      pulados++;
      continue;
    }
    const entrada = ler(p.replace(/\.gandr$/, '.entrada')) || '';
    const esperado = ler(p.replace(/\.gandr$/, '.saida')) || '';
    const errosEsperados = ler(p.replace(/\.gandr$/, '.erros')) || '';
    const passos = Number((texto.split('\n')[0].match(/^\/\/ passos:\s*(\d+)/) || [])[1]) || 200000000;
    let r;
    if (IMPORTA_ARQUIVO.test(texto)) {
      comoProjeto++;
      r = g.executarProjeto(projetoDaPasta(p), entrada, passos);
    } else r = g.executar(texto, entrada, passos);
    const codigosEsperados = [...errosEsperados.matchAll(/^erro\[(\w+)\]/gm)].map((m) => m[1]);
    const codigos = r.diagnosticos.filter((d) => d.severidade === 'erro').map((d) => d.codigo);
    if (r.saida === esperado && JSON.stringify(codigos) === JSON.stringify(codigosEsperados)) iguais++;
    else diferentes.push(`${rel}: saída ${r.saida === esperado ? 'igual' : 'diferente'}, erros ${JSON.stringify(codigos)} (esperado ${JSON.stringify(codigosEsperados)})`);
  }
  console.log(`conformidade pelo .wasm: ${iguais} iguais (${comoProjeto} como projeto), ${diferentes.length} diferentes, ${pulados} pulados (de ${lista.length}) em ${Date.now() - inicio} ms`);
  confere(comoProjeto >= 10, `programas com módulos rodaram como projeto (${comoProjeto})`);
  confere(diferentes.length === 0, 'toda a conformidade roda igual no .wasm', diferentes.join('\n'));
  confere(iguais >= 300, `pelo menos 300 programas de conformidade conferidos (${iguais})`);
}

// ----- desenhos (@visualizar, desenhar) ------------------------------------------------------

{
  const D = require(join(web, 'desenhos.js'));
  const pilha = '@visualizar(como: "pilha")\nclasse Pilha {\n    itens: inteiro[] = [];\n}\nvar p = novo Pilha();\np.itens.adicionar(4);\ndestacar(p, "topo", 0);\nescreva("é");\ndesenhar(p);\nescreva("fim");\n';
  const r = g.executar(pilha, '');
  igual(r.erro, null, 'desenhar roda sem erro');
  confere(r.saida.includes('│ ●4 │ ← topo'), 'a saída em texto traz o desenho com o destaque', r.saida);
  igual((r.figuras || []).length, 1, 'executar devolve uma figura');
  const f = r.figuras[0];
  igual(f.formato, 'svg', 'a figura é SVG');
  confere(f.conteudo.startsWith('<svg'), 'conteúdo da figura', f.conteudo.slice(0, 80));
  igual(r.saida.slice(0, f.inicio), 'é\n', 'início da figura em unidades UTF-16');
  igual(r.saida.slice(f.fim), 'fim\n', 'fim da figura em unidades UTF-16');
  const pedacos = D.pedacosDaSaida(r.saida, r.figuras);
  igual(pedacos.map((x) => x.tipo).join(), 'saida,figura,saida', 'a saída vira texto, figura, texto');
  confere(pedacos[1].texto.includes('← topo'), 'a figura guarda o texto dela', pedacos[1]);
  igual(D.pedacosDaSaida('abc', [{ inicio: 5, fim: 9, formato: 'svg', conteudo: '' }]).length, 1, 'figura fora da saída é ignorada');

  const it = g.executarInterativo({ principal: 'principal.gandr', arquivos: { 'principal.gandr': pilha } }, '', 0, {});
  igual((it.trechos || []).map((t) => t.tipo).join(), 'saida,figura,saida', 'a transcrição traz a figura no meio');

  const rastro = g.rastrear(pilha, '', 0);
  const comDesenho = rastro.passos.filter((p) => Array.isArray(p.desenhos));
  confere(comDesenho.length > 0, 'passos do rastro trazem desenhos');
  const d = comDesenho.at(-1).desenhos[0];
  igual(d.forma, 'pilha', 'forma do desenho no rastro');
  igual(d.titulo, 'Pilha #1', 'título do desenho no rastro');
  for (const k of ['id', 'titulo', 'forma', 'texto', 'cena']) confere(k in d, `desenho tem o campo ${k}`);
  confere(d.cena.largura > 0 && d.cena.pecas.some((x) => x.tipo === 'caixa' && x.texto.includes('4')), 'a cena tem a caixa do item', d.cena);
  const svg = D.cenaParaSvg(d.cena, d.titulo);
  confere(svg.startsWith('<svg') && /class="d-(ativo|destaque)/.test(svg) && svg.includes('class="d-moldura') && svg.includes('>4<'), 'a cena vira SVG com classes do tema (o copo da pilha e o topo)', svg.slice(0, 300));
  confere(D.cenaParaSvg({ largura: 10, altura: 10, pecas: [{ tipo: 'texto', x: 0, y: 0, texto: '<b>', ancora: 'x' }] }).includes('&lt;b&gt;'), 'o texto da cena é escapado');
}

// ----- servidor de linguagem (autocompletar, assinatura, hover, definição) ----------------

{
  const util = 'exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n';
  const p = 'importar { dobro } de "util"\nclasse Conta {\n    saldo: real = 0.0\n    depositar(valor: real) {\n        isto.saldo = isto.saldo + valor\n    }\n}\nvar c = novo Conta()\nc.\nescreva(dobro(3))\n';
  const proj = { principal: 'p.gandr', arquivos: { 'p.gandr': p, 'util.gandr': util } };
  const pos = (marca) => {
    const antes = p.slice(0, p.indexOf(marca) + marca.length);
    const linhas = antes.split('\n');
    return { position: { line: linhas.length - 1, character: linhas.at(-1).length } };
  };
  const membros = g.lsp(proj, 'p.gandr', 'textDocument/completion', pos('\nc.'));
  const rotulos = (membros.resultado?.items || []).map((i) => i.label);
  confere(rotulos.includes('saldo') && rotulos.includes('depositar'), 'completar depois do ponto traz os membros da classe do programa', rotulos);
  confere(!rotulos.includes('enquanto'), 'depois do ponto não vêm palavras-chave', rotulos);
  const assin = g.lsp(proj, 'p.gandr', 'textDocument/signatureHelp', pos('dobro('));
  confere((assin.resultado?.signatures?.[0]?.label || '').includes('x: inteiro'), 'ajuda de assinatura de uma função de outro arquivo', assin);
  const def = g.lsp(proj, 'p.gandr', 'textDocument/definition', pos('escreva(dob'));
  confere(JSON.stringify(def).includes('"util.gandr"') && !JSON.stringify(def).includes('file://'), 'ir para a definição devolve o nome do arquivo do projeto', def);
  const hover = g.lsp(proj, 'p.gandr', 'textDocument/hover', pos('escreva(dob'));
  confere(JSON.stringify(hover).includes('dobro'), 'hover mostra a função', hover);
  const erro = g.lsp(proj, 'falta.gandr', 'textDocument/hover', pos('c.'));
  confere(typeof erro.erro === 'string', 'arquivo que não está no projeto responde com erro', erro);
}

// ----- sobrecarga no servidor de linguagem ---------------------------------------------------

{
  const p = 'classe Calc {\n    construtor() { }\n    construtor(x: inteiro) { }\n    soma(a: inteiro): inteiro { retorna a; }\n    soma(a: inteiro, b: inteiro): inteiro { retorna a + b; }\n}\nvar c = novo Calc(1);\nescreva(c.soma(1, 2));\nc.soma(2);\n';
  const proj = { principal: 'p.gandr', arquivos: { 'p.gandr': p } };
  const em = (linha, coluna) => ({ position: { line: linha, character: coluna } });
  const met = g.lsp(proj, 'p.gandr', 'textDocument/signatureHelp', em(7, 18)).resultado;
  igual((met?.signatures || []).map((s) => s.label).join(' | '), 'soma(a: inteiro): inteiro | soma(a: inteiro, b: inteiro): inteiro', 'a ajuda de assinatura lista as duas versões');
  igual(met?.activeSignature, 1, 'com dois argumentos, a versão ativa é a de dois parâmetros');
  const cons = g.lsp(proj, 'p.gandr', 'textDocument/signatureHelp', em(6, 18)).resultado;
  igual(cons?.signatures?.length, 2, 'a ajuda de assinatura de novo Calc( lista os dois construtores');
  const itens = (g.lsp(proj, 'p.gandr', 'textDocument/completion', em(8, 2)).resultado?.items || []).filter((i) => i.label === 'soma');
  igual(itens.length, 1, 'o completar traz um item só para as duas versões');
  confere((itens[0]?.detail || '').includes('+1 versão'), 'o detalhe do item conta as versões', itens[0]);
  const linhaDef = (r) => (Array.isArray(r) ? r[0] : r)?.range?.start?.line;
  igual(linhaDef(g.lsp(proj, 'p.gandr', 'textDocument/definition', em(7, 11)).resultado), 4, 'soma(1, 2) leva à versão de dois parâmetros');
  igual(linhaDef(g.lsp(proj, 'p.gandr', 'textDocument/definition', em(8, 3)).resultado), 3, 'soma(2) leva à versão de um parâmetro');
  const r = g.executar(p, '');
  igual(r.saida, '3\n', 'o programa com sobrecarga roda no .wasm');
}

// ----- desempenho ----------------------------------------------------------------------------

{
  const t0 = Date.now();
  const r = g.executar('var s = 0;\npara i de 1 até 2000000 {\n    s += i % 7;\n}\nescreva(s);\n', '');
  const ms = Date.now() - t0;
  console.log(`laço de 2 milhões de voltas no .wasm: ${ms} ms (saída ${r.saida.trim()})`);
  confere(r.erro === null, 'laço longo sem erro', r);
}

console.log(`${total - falhas} de ${total} verificações passaram`);
process.exit(falhas ? 1 : 0);
