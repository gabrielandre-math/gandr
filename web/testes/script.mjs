// Teste do gandr-script.js no Node 22 (sem navegador): uma página falsa com
// <script type="text/gandr">, um DOM mínimo e o gandr.wasm de web/dist/.
//
//   node web/testes/script.mjs
//
// Confere a saída no lugar, data-entrada, data-saida, data-botao,
// data-mostrar-codigo, os erros didáticos (de compilação e de execução),
// Gandr.executar e os programas da página web/exemplos/script.html.

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const aqui = dirname(fileURLToPath(import.meta.url));
const web = join(aqui, '..');

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (!cond) {
    falhas++;
    console.log(`FALHOU: ${mensagem}`);
    if (detalhe !== undefined) console.log(String(detalhe).slice(0, 1500));
  }
}

// ----- DOM mínimo ---------------------------------------------------------------------

class Texto {
  constructor(t) {
    this.nodeType = 3;
    this.data = String(t);
    this.parentNode = null;
  }
  get textContent() {
    return this.data;
  }
}

class Elemento {
  constructor(tag) {
    this.nodeType = 1;
    this.tagName = tag.toUpperCase();
    this.childNodes = [];
    this.parentNode = null;
    this.atributos = {};
    this.ouvintes = {};
    this.disabled = false;
  }
  get firstChild() {
    return this.childNodes[0] || null;
  }
  get nextSibling() {
    if (!this.parentNode) return null;
    const irmaos = this.parentNode.childNodes;
    return irmaos[irmaos.indexOf(this) + 1] || null;
  }
  get id() {
    return this.atributos.id || '';
  }
  set id(v) {
    this.atributos.id = v;
  }
  get className() {
    return this.atributos.class || '';
  }
  set className(v) {
    this.atributos.class = v;
  }
  get src() {
    return this.atributos.src || '';
  }
  get textContent() {
    return this.childNodes.map((c) => c.textContent).join('');
  }
  set textContent(t) {
    for (const c of this.childNodes) c.parentNode = null;
    this.childNodes = [];
    if (t !== '') this.appendChild(new Texto(t));
  }
  getAttribute(k) {
    return Object.prototype.hasOwnProperty.call(this.atributos, k) ? this.atributos[k] : null;
  }
  setAttribute(k, v) {
    this.atributos[k] = String(v);
  }
  appendChild(c) {
    return this.insertBefore(c, null);
  }
  insertBefore(c, ref) {
    if (c.parentNode) c.parentNode.removeChild(c);
    const i = ref ? this.childNodes.indexOf(ref) : -1;
    if (i < 0) this.childNodes.push(c);
    else this.childNodes.splice(i, 0, c);
    c.parentNode = this;
    return c;
  }
  removeChild(c) {
    this.childNodes = this.childNodes.filter((x) => x !== c);
    c.parentNode = null;
    return c;
  }
  addEventListener(nome, f) {
    (this.ouvintes[nome] = this.ouvintes[nome] || []).push(f);
  }
  click() {
    return Promise.all((this.ouvintes.click || []).map((f) => f()));
  }
  *descendentes() {
    for (const c of this.childNodes) {
      if (c.nodeType !== 1) continue;
      yield c;
      yield* c.descendentes();
    }
  }
  combina(sel) {
    let m = sel.match(/^script\[type="([^"]+)"\]$/);
    if (m) return this.tagName === 'SCRIPT' && this.getAttribute('type') === m[1];
    m = sel.match(/^\.([\w-]+)$/);
    if (m) return this.className.split(/\s+/).includes(m[1]);
    m = sel.match(/^#([\w-]+)$/);
    if (m) return this.id === m[1];
    m = sel.match(/^([a-z]+)$/);
    if (m) return this.tagName === m[1].toUpperCase();
    throw new Error(`seletor não suportado no DOM de teste: ${sel}`);
  }
  querySelectorAll(sel) {
    return [...this.descendentes()].filter((e) => e.combina(sel));
  }
  querySelector(sel) {
    return this.querySelectorAll(sel)[0] || null;
  }
}

function script(atributos, texto) {
  const s = new Elemento('script');
  for (const [k, v] of Object.entries(atributos)) s.setAttribute(k, v);
  s.textContent = texto;
  return s;
}

function pagina(scripts) {
  const html = new Elemento('html');
  const head = html.appendChild(new Elemento('head'));
  const body = html.appendChild(new Elemento('body'));
  for (const s of scripts) body.appendChild(s);
  const atual = script({ src: 'http://exemplo.test/gandr/gandr-script.js' }, '');
  const documento = {
    documentElement: html,
    head,
    body,
    baseURI: 'http://exemplo.test/aulas/pagina.html',
    readyState: 'complete',
    currentScript: atual,
    createElement: (t) => new Elemento(t),
    createTextNode: (t) => new Texto(t),
    getElementById: (id) => html.querySelector(`#${id}`),
    querySelector: (s) => html.querySelector(s),
    querySelectorAll: (s) => html.querySelectorAll(s),
    addEventListener: () => {},
  };
  return documento;
}

const wasm = readFileSync(join(web, 'dist', 'gandr.wasm'));
const codigoDoScript = readFileSync(join(web, 'gandr-script.js'), 'utf8');
const pedidos = [];

function carregarNaPagina(documento) {
  const contexto = {
    document: documento,
    console,
    URL,
    TextEncoder,
    TextDecoder,
    WebAssembly,
    fetch: async (url) => {
      pedidos.push(url);
      if (url !== 'http://exemplo.test/gandr/gandr.wasm') return { ok: false, status: 404 };
      return { ok: true, status: 200, arrayBuffer: async () => wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength) };
    },
  };
  contexto.self = contexto;
  vm.createContext(contexto);
  vm.runInContext(codigoDoScript, contexto, { filename: 'gandr-script.js' });
  return contexto;
}

// ----- a página ---------------------------------------------------------------------

const ola = script({ type: 'text/gandr', 'data-mostrar-codigo': '' }, `
    escreva("Olá, mundo!");
    para i de 1 até 2 {
        escreva(i);
    }
`);
const comEntrada = script({ type: 'text/gandr', 'data-entrada': 'Ana\\n7' }, `
    var nome = leia();
    var n = inteiro(leia());
    escreva(nome + " tem " + texto(n * 2));
`);
const destino = new Elemento('pre');
destino.id = 'aqui';
const comDestino = script({ type: 'text/gandr', 'data-saida': '#aqui' }, 'escreva("no destino");');
const comBotao = script({ type: 'text/gandr', 'data-botao': 'Rodar' }, 'escreva("clicou");');
const errado = script({ type: 'text/gandr' }, `
    var total = 10;
    escreva(totl);
`);
const divisao = script({ type: 'text/gandr' }, `
    var zero = 0;
    escreva("antes");
    escreva(1 / zero);
`);
const outroTipo = script({ type: 'text/javascript' }, 'escreva("não sou Gandr");');
const doc = pagina([ola, comEntrada, comDestino, destino, comBotao, errado, divisao, outroTipo]);
const ctx = carregarNaPagina(doc);
const resultados = await ctx.Gandr.pronto;

const blocoDe = (s) => s.nextSibling;
const saidaDe = (s) => blocoDe(s).querySelector('.gandr-saida');
const erroDe = (s) => blocoDe(s).querySelector('.gandr-erro');

confere(pedidos[0] === 'http://exemplo.test/gandr/gandr.wasm', 'o .wasm vem de perto do gandr-script.js', pedidos);
confere(resultados.length === 6, 'seis scripts Gandr encontrados (o de JavaScript fica de fora)', resultados.length);
confere(saidaDe(ola).textContent === 'Olá, mundo!\n1\n2\n', 'saída no lugar, sem o recuo do HTML', saidaDe(ola).textContent);
confere(blocoDe(ola).querySelector('.gandr-codigo').textContent.startsWith('escreva("Olá, mundo!");\npara i'), 'data-mostrar-codigo mostra o código sem recuo');
confere(saidaDe(comEntrada).textContent === 'Ana tem 14\n', 'data-entrada com \\n entre as linhas', saidaDe(comEntrada).textContent);
confere(destino.textContent === 'no destino\n', 'data-saida escreve no elemento indicado', destino.textContent);
confere(saidaDe(comDestino) === null, 'com data-saida nenhum <pre> é criado');
confere(outroTipo.nextSibling === null, 'scripts de outro tipo ficam como estão');

// erro de compilação: código, trecho com ^^^ e sugestão
const e1 = erroDe(errado) ? erroDe(errado).textContent : '';
confere(/^erro\[E2101\]: .*totl/.test(e1), 'erro de compilação com o código do catálogo', e1);
confere(e1.includes('--> linha 2, coluna 9') && e1.includes('2 | escreva(totl);') && e1.includes('  |         ^^^^'), 'erro mostra o trecho com ^^^', e1);
confere(e1.includes('total'), 'erro sugere o nome parecido', e1);
confere(e1.includes('gandr explicar E2101'), 'erro aponta o gandr explicar', e1);

// erro de execução: a saída até ali e o erro
confere(saidaDe(divisao).textContent === 'antes\n', 'saída antes do erro de execução', saidaDe(divisao).textContent);
const e2 = erroDe(divisao) ? erroDe(divisao).textContent : '';
confere(/^erro\[E3002\]/.test(e2) && e2.includes('linha 3'), 'divisão por zero formatada', e2);

// botão: nada antes do clique, saída depois
const botao = blocoDe(comBotao).querySelector('button');
confere(botao && botao.textContent === 'Rodar', 'data-botao cria o botão com o texto dado');
confere(saidaDe(comBotao) === null, 'com botão o programa espera o clique');
await botao.click();
confere(saidaDe(comBotao) && saidaDe(comBotao).textContent === 'clicou\n', 'o clique executa', saidaDe(comBotao) && saidaDe(comBotao).textContent);
await botao.click();
confere(blocoDe(comBotao).querySelectorAll('.gandr-saida').length === 1 && saidaDe(comBotao).textContent === 'clicou\n', 'clicar de novo troca a saída');

// rodar de novo não duplica nada
await ctx.Gandr.rodarScripts();
confere(doc.body.querySelectorAll('.gandr-bloco').length === 6, 'rodarScripts de novo não repete os blocos', doc.body.querySelectorAll('.gandr-bloco').length);
confere(doc.head.querySelectorAll('style').length === 1, 'o estilo entra uma vez');

// a função global
const r = await ctx.Gandr.executar('escreva(leia() + "!");', 'oi\n');
confere(r.saida === 'oi!\n' && r.compilou === true, 'Gandr.executar devolve a saída', JSON.stringify(r));

// os programas da página de exemplo rodam sem erro
const html = readFileSync(join(web, 'exemplos', 'script.html'), 'utf8');
const achados = [...html.matchAll(/<script type="text\/gandr"([^>]*)>([\s\S]*?)<\/script>/g)];
confere(achados.length >= 4, 'a página de exemplo tem os scripts Gandr', achados.length);
for (const [, atributos, corpo] of achados) {
  const entrada = (atributos.match(/data-entrada="([^"]*)"/) || [, ''])[1].replace(/\\n/g, '\n');
  const res = await ctx.Gandr.executar(ctx.Gandr.semRecuo(corpo), entrada ? `${entrada}\n` : '');
  const erros = (res.diagnosticos || []).filter((d) => d.severidade === 'erro');
  const esperaErro = corpo.includes('totl');
  confere(esperaErro ? erros.length === 1 : erros.length === 0 && res.saida.length > 0, `exemplo da página roda como esperado: ${corpo.trim().split('\n')[0]}`, JSON.stringify(res).slice(0, 600));
}

console.log(`${total - falhas} de ${total} verificações do gandr-script.js passaram`);
process.exit(falhas ? 1 : 0);
