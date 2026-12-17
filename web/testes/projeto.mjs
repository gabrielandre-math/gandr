// O projeto inteiro no editor, como no Rider: ir para a implementação
// (Ctrl+Alt+B), hierarquia de tipos (Ctrl+H) e de chamadas (Ctrl+Alt+H) com
// itens que vão e voltam entre o editor e o servidor, e buscar e substituir em
// todos os arquivos (Ctrl+Shift+F e Ctrl+Shift+R). Usa o gandr.wasm de verdade
// e monta o editor de web/ui num DOM simulado (jsdom).
//
//   node web/testes/projeto.mjs      (depois de sh web/montar.sh)
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM } = requireUi('jsdom');

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log('  ' + (typeof detalhe === 'string' ? detalhe : JSON.stringify(detalhe)).slice(0, 600));
  }
}

const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(new WebAssembly.Module(readFileSync(join(web, 'dist', 'gandr.wasm'))));

const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
const entrada = `
  import { montarEditor, editor, ligarSemantica, irParaImplementacao, abrirHierarquia, buscarEmArquivos, substituirTexto } from './editor/editor';
  import { buscarNosArquivos, padraoDaBusca, textoDaTroca, trocasDosAchados, filhosDaResposta } from './editor/projeto';
  window.__t = { montarEditor, editor, ligarSemantica, irParaImplementacao, abrirHierarquia, buscarEmArquivos, substituirTexto, buscarNosArquivos, padraoDaBusca, textoDaTroca, trocasDosAchados, filhosDaResposta };
`;
const pacote = await build({
  stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'ts' },
  bundle: true,
  format: 'iife',
  write: false,
  absWorkingDir: join(web, 'ui'),
  logLevel: 'silent',
});
const dom = new JSDOM(`<!doctype html><html data-tema="claro"><head><style>${css}</style></head><body><div id="ed"></div></body></html>`,
  { runScripts: 'dangerously', pretendToBeVisual: true, url: 'http://localhost/' });
const w = dom.window;
w.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
w.document.createRange = () => {
  const r = new w.Range();
  r.getBoundingClientRect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
  r.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: [][Symbol.iterator] });
  return r;
};
w.eval(pacote.outputFiles[0].text);
const T = w.__t;
const esperar = (ms) => new Promise((ok) => setTimeout(ok, ms));

const formas = [
  'exportar interface Forma {',
  '    area(): real;',
  '}',
  '',
  'exportar função dobro(x: real): real {',
  '    retorna x * 2.0;',
  '}',
  '',
].join('\n');
const quadrado = [
  'importar { Forma, dobro } de "formas";',
  '',
  'exportar classe Quadrado implementa Forma {',
  '    lado: real;',
  '    construtor(lado: real) {',
  '        isto.lado = lado;',
  '    }',
  '    area(): real {',
  '        retorna dobro(isto.lado) * isto.lado / 2.0;',
  '    }',
  '}',
  '',
].join('\n');
const circulo = [
  'importar { Forma } de "formas";',
  '',
  'exportar classe Circulo implementa Forma {',
  '    raio: real;',
  '    construtor(raio: real) {',
  '        isto.raio = raio;',
  '    }',
  '    area(): real {',
  '        retorna 3.14 * isto.raio * isto.raio;',
  '    }',
  '}',
  '',
].join('\n');
const programa = [
  'importar { Forma, dobro } de "formas";',
  'importar { Quadrado } de "quadrado";',
  'importar { Circulo } de "circulo";',
  '',
  'função mostrar(f: Forma) {',
  '    escreva(f.area());',
  '}',
  '',
  'mostrar(novo Quadrado(2.0));',
  'mostrar(novo Circulo(1.0));',
  'escreva(dobro(3.0));',
  '',
].join('\n');
const cubo = [
  'importar { Quadrado } de "quadrado";',
  '',
  'exportar classe Cubo herda Quadrado {',
  '    faces(): inteiro {',
  '        retorna 6;',
  '    }',
  '}',
  '',
].join('\n');
const arquivos = { 'cubo.gandr': cubo, 'p.gandr': programa, 'formas.gandr': formas, 'quadrado.gandr': quadrado, 'circulo.gandr': circulo };
let ativo = 'formas.gandr';
const lsp = (texto, metodo, params) => g.lsp({ principal: 'p.gandr', arquivos: { ...arquivos, [ativo]: texto } }, ativo, metodo, params);

// ----- partes puras da busca ---------------------------------------------------------------------
{
  const arqs = [{ nome: 'a.gandr', texto: 'var nome = 1;\nnomes = nome + Nome;\n' }, { nome: 'b.gandr', texto: 'escreva(nome);\n' }];
  const op = { maiusculas: false, palavra: false, regex: false };
  const r = T.buscarNosArquivos(arqs, 'nome', op);
  confere(Array.isArray(r) && r.length === 5, 'sem opções, a busca acha nome dentro de nomes e Nome', r);
  const so = T.buscarNosArquivos(arqs, 'nome', { ...op, palavra: true, maiusculas: true });
  confere(so.length === 3 && so.every((a) => a.achado === 'nome'), 'palavra inteira e maiúsculas deixam só nome', so);
  confere(so[1].linha === 2 && so[1].coluna === 9 && so[1].trecho.start.line === 1 && so[1].trecho.start.character === 8, 'o achado traz linha, coluna e o trecho do protocolo', so[1]);
  confere(so[2].arquivo === 'b.gandr' && so[2].antes === 'escreva(' && so[2].depois === ');', 'o achado traz o que vem antes e depois na linha', so[2]);
  const erro = T.buscarNosArquivos(arqs, '(', { ...op, regex: true });
  confere(typeof erro === 'string' && erro.length > 0, 'uma expressão regular inválida volta como mensagem', erro);
  confere(T.buscarNosArquivos(arqs, '(', op).length === 1, 'sem expressão regular, o parêntese é só texto');
  const ex = T.buscarNosArquivos([{ nome: 'x', texto: 'soma(1, 2)\nsoma(3, 4)\n' }], 'soma\\((\\d), (\\d)\\)', { ...op, regex: true });
  const trocas = T.trocasDosAchados('soma(1, 2)\nsoma(3, 4)\n', ex, 'soma\\((\\d), (\\d)\\)', 'somar($2, $1)', { ...op, regex: true });
  confere(trocas.map((t) => t.newText).join() === 'somar(2, 1),somar(4, 3)', 'com expressão regular, $1 e $2 valem na troca', trocas);
  confere(T.textoDaTroca('a', { de: 0 }, 'a', '$1', op) === '$1', 'sem expressão regular, a troca vai como está');
  const acento = T.buscarNosArquivos([{ nome: 'x', texto: 'função funçãoX função\n' }], 'função', { ...op, palavra: true });
  confere(acento.length === 2, 'palavra inteira respeita letras acentuadas', acento);
}

// ----- os itens das hierarquias vão e voltam com os nomes dos arquivos ---------------------------
{
  const pos = { line: 0, character: 20 };
  const prep = lsp(formas, 'textDocument/prepareTypeHierarchy', { position: pos }).resultado;
  confere(Array.isArray(prep) && prep[0]?.name === 'Forma' && prep[0].uri === 'formas.gandr', 'preparar a hierarquia de tipos traz Forma com o nome do arquivo', prep);
  const sub = lsp(formas, 'typeHierarchy/subtypes', { item: prep?.[0] }).resultado;
  const nomes = (sub || []).map((i) => `${i.name}@${i.uri}`).sort();
  confere(nomes.join() === 'Circulo@circulo.gandr,Quadrado@quadrado.gandr', 'os subtipos de Forma são Circulo e Quadrado, cada um no seu arquivo', sub);
  const nos = T.filhosDaResposta('tipos', 'abaixo', prep[0], sub);
  confere(nos.map((n) => n.item.name).join() === 'Circulo,Quadrado', 'os filhos ficam em ordem de arquivo', nos);
  const chamadas = lsp(formas, 'textDocument/prepareCallHierarchy', { position: { line: 4, character: 18 } }).resultado;
  confere(chamadas?.[0]?.name === 'dobro', 'preparar a hierarquia de chamadas no nome da função', chamadas);
  const quem = lsp(formas, 'callHierarchy/incomingCalls', { item: chamadas?.[0] }).resultado;
  const lidos = T.filhosDaResposta('chamadas', 'acima', chamadas[0], quem);
  confere(lidos.some((n) => n.item.name === 'area' && n.chamadas.arquivo === 'quadrado.gandr' && n.chamadas.trechos.length === 1), 'quem chama dobro: area de Quadrado, com o trecho da chamada', lidos);
  confere(lidos.some((n) => n.item.uri === 'p.gandr'), 'quem chama dobro: também o topo de p.gandr', lidos);
}

// ----- no editor ---------------------------------------------------------------------------------
const abertos = [];
T.ligarSemantica({
  consultar: async (metodo, params, texto) => {
    const r = lsp(texto, metodo, params);
    if (typeof r?.erro === 'string') throw new Error(r.erro);
    return r?.resultado ?? null;
  },
  ativo: () => ativo,
  abrirEm: (nome, trecho) => abertos.push([nome, trecho.start.line]),
  editarArquivo: (nome, trocas) => {
    const linhas = arquivos[nome].split('\n');
    const desl = (p) => linhas.slice(0, p.line).reduce((n, l) => n + l.length + 1, 0) + p.character;
    let t = arquivos[nome];
    for (const tr of [...trocas].sort((a, b) => desl(b.range.start) - desl(a.range.start))) t = t.slice(0, desl(tr.range.start)) + tr.newText + t.slice(desl(tr.range.end));
    arquivos[nome] = t;
  },
  textoDe: (nome) => arquivos[nome] ?? null,
  arquivos: () => Object.keys(arquivos),
});
T.montarEditor(w.document.getElementById('ed'), { aoMudar() {}, aoMoverCursor() {}, explicar() {} });
const v = T.editor();
T.substituirTexto(formas, 0);
await esperar(150);
const selecionar = (marca, desloc = 0) => {
  const i = v.state.doc.toString().indexOf(marca) + desloc;
  v.dispatch({ selection: { anchor: i } });
};
const tecla = (alvo, key, extra = {}) => alvo.dispatchEvent(new w.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra }));

// Ctrl+Alt+B em Forma: duas implementações, no painel de baixo
selecionar('Forma', 2);
T.irParaImplementacao();
await esperar(150);
let painel = v.dom.querySelector('.sem-usos:not(.sem-hier):not(.sem-busca)');
confere(painel && /3 implementações de Forma em 3 arquivos/.test(painel.querySelector('h3')?.textContent || ''), 'Ctrl+Alt+B em Forma lista as 3 implementações (Cubo herda Quadrado)', painel?.textContent);
tecla(painel?.querySelector('.sem-usos-lista'), 'Escape');
// em area() do Quadrado: um só lugar, abre direto
ativo = 'p.gandr';
T.substituirTexto(programa, 0);
await esperar(150);
abertos.length = 0;
selecionar('Quadrado(2.0)', 2);
T.irParaImplementacao();
await esperar(150);
confere(abertos.length === 1 && abertos[0][0] === 'cubo.gandr', 'uma só implementação (Cubo para Quadrado) abre o arquivo direto', abertos);

// Ctrl+H em Forma: árvore com Subtipos e Supertipos
ativo = 'formas.gandr';
T.substituirTexto(formas, 0);
await esperar(150);
selecionar('Forma', 2);
T.abrirHierarquia('tipos');
await esperar(200);
painel = v.dom.querySelector('.sem-hier');
const abas = () => [...(painel?.querySelectorAll('.sem-hier-aba') || [])].map((b) => `${b.textContent}${b.getAttribute('aria-selected') === 'true' ? '*' : ''}`);
confere(painel && /Hierarquia de tipos de Forma/.test(painel.querySelector('h3')?.textContent || ''), 'Ctrl+H abre a hierarquia de tipos de Forma', painel?.textContent);
confere(abas().join() === 'Supertipos,Subtipos*', 'as abas são Supertipos e Subtipos, Subtipos escolhida', abas());
const nomesDaArvore = () => [...(painel?.querySelectorAll('.sem-hier-nome') || [])].map((n) => n.textContent);
confere(nomesDaArvore().join() === 'Forma,Circulo,Quadrado', 'a raiz abre sozinha com os subtipos', nomesDaArvore());
const arvore = painel.querySelector('.sem-hier-arvore');
tecla(arvore, 'ArrowDown');
tecla(arvore, 'ArrowDown');
abertos.length = 0;
tecla(arvore, 'Enter');
confere(abertos.length === 1 && abertos[0][0] === 'quadrado.gandr' && abertos[0][1] === 2, 'setas e Enter abrem Quadrado no arquivo dele', abertos);
tecla(arvore, 'ArrowRight');
await esperar(150);
confere(nomesDaArvore().join() === 'Forma,Circulo,Quadrado,Cubo', 'seta para a direita abre Quadrado e traz Cubo', nomesDaArvore());
tecla(arvore, 'ArrowDown');
tecla(arvore, 'ArrowRight');
await esperar(150);
confere(painel.querySelector('.sem-hier-linha[aria-selected="true"]')?.classList.contains('folha'), 'Cubo não tem subtipos e vira folha');
// trocar de arquivo mantém o painel
ativo = 'quadrado.gandr';
T.substituirTexto(quadrado, 0);
await esperar(150);
painel = v.dom.querySelector('.sem-hier');
confere(!!painel, 'o painel segue aberto ao trocar de arquivo');
selecionar('Quadrado implementa', 2);
T.abrirHierarquia('tipos');
await esperar(150);
painel = v.dom.querySelector('.sem-hier');
painel.querySelectorAll('.sem-hier-aba')[0].dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
await esperar(200);
painel = v.dom.querySelector('.sem-hier');
confere(nomesDaArvore().join() === 'Quadrado,Forma', 'Supertipos de Quadrado mostra Forma', nomesDaArvore());
tecla(painel.querySelector('.sem-hier-arvore'), 'Escape');
confere(!v.dom.querySelector('.sem-hier'), 'Esc fecha a hierarquia');

// Ctrl+Alt+H em dobro: quem chama
ativo = 'formas.gandr';
T.substituirTexto(formas, 0);
await esperar(150);
selecionar('dobro', 2);
T.abrirHierarquia('chamadas');
await esperar(250);
painel = v.dom.querySelector('.sem-hier');
confere(abas().join() === 'Quem chama*,O que chama', 'a hierarquia de chamadas começa em Quem chama', abas());
confere(nomesDaArvore().includes('area') && nomesDaArvore().includes('p.gandr'), 'quem chama dobro: area e o topo de p.gandr', nomesDaArvore());
tecla(painel.querySelector('.sem-hier-arvore'), 'Escape');

// Ctrl+Shift+R: substituir em todos os arquivos
selecionar('dobro', 1);
T.buscarEmArquivos(true);
await esperar(80);
painel = v.dom.querySelector('.sem-busca');
const campos = painel?.querySelectorAll('.sem-busca-campo') || [];
confere(campos[0]?.value === 'dobro', 'a busca começa com o nome sob o cursor', campos[0]?.value);
const resumo = () => painel.querySelector('.sem-busca-resumo').textContent;
confere(/^5 resultados em 3 arquivos$/.test(resumo()), 'dobro aparece 5 vezes em 3 arquivos', resumo());
painel.querySelectorAll('.sem-busca-opcao')[1].dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
confere(/^5 resultados/.test(resumo()), 'palavra inteira mantém os 5 de dobro', resumo());
campos[1].value = 'metade';
campos[1].dispatchEvent(new w.Event('input', { bubbles: true }));
[...painel.querySelectorAll('.sem-busca-acao')].find((b) => b.textContent === 'Substituir tudo').dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
await esperar(50);
confere(!v.state.doc.toString().includes('dobro') && v.state.doc.toString().includes('função metade('), 'substituir tudo troca no arquivo aberto', v.state.doc.toString());
confere(!arquivos['quadrado.gandr'].includes('dobro') && arquivos['p.gandr'].includes('escreva(metade(3.0));'), 'e nos outros arquivos do projeto', [arquivos['quadrado.gandr'], arquivos['p.gandr']]);
confere(/Nada encontrado/.test(resumo()), 'depois de trocar, a busca não acha mais nada', resumo());
campos[0].value = 'raio';
campos[0].dispatchEvent(new w.Event('input', { bubbles: true }));
await esperar(200);
confere(/^6 resultados em 1 arquivo$/.test(resumo()), 'digitar refaz a busca', resumo());
const grupos = [...painel.querySelectorAll('.sem-usos-arquivo')].map((g) => g.firstChild.textContent);
confere(grupos.join() === 'circulo.gandr', 'os resultados vêm agrupados por arquivo', grupos);
abertos.length = 0;
painel.querySelector('.sem-usos-item').dispatchEvent(new w.MouseEvent('mousedown', { bubbles: true }));
confere(abertos[0]?.[0] === 'circulo.gandr', 'clicar num resultado abre o arquivo', abertos);
tecla(campos[0], 'Escape');
confere(!v.dom.querySelector('.sem-busca'), 'Esc fecha a busca');

// ----- estilos -----------------------------------------------------------------------------------
const aba = css.match(/\.sem-hier-aba\[aria-selected=(?:'|")?true(?:'|")?\]\{[^}]*\}/)?.[0] || '';
confere(/border-bottom-color/.test(aba) && !/border-radius|background:/.test(aba), 'a aba escolhida é sublinhada, sem fundo de chip', aba);
const opcao = css.match(/\.sem-busca-opcao\[aria-pressed=(?:'|")?true(?:'|")?\]\{[^}]*\}/)?.[0] || '';
confere(/underline/.test(opcao) && !/background:/.test(opcao), 'a opção ligada da busca é sublinhada, sem fundo', opcao);

console.log(`${total - falhas} de ${total} verificações do projeto inteiro no editor passaram`);
if (falhas) process.exit(1);
