// Confere o editor UML do painel Diagramas.
//
// 1. Desenho igual nos dois lados: para cada exemplo e cada um dos 14 diagramas, o SVG que
//    o núcleo (Rust) desenha tem de ser idêntico, byte a byte, ao que o editor (TypeScript)
//    desenha do mesmo JSON. Assim o que o aluno vê na tela é o que o gandr uml grava.
// 2. Saque do banco: o diagrama de sequência de um saque sai da execução, com as mensagens.
// 3. Editor: monta o painel num DOM simulado (jsdom) com um trabalhador falso que chama o
//    .wasm de verdade e confere pôr peças, mover, redimensionar, ligar, desfazer, apagar,
//    copiar e colar, o inspetor, gerar do código e da execução, e os arquivos baixados.
//
//   node web/testes/uml.mjs      (depois de sh web/montar.sh)
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const requireUi = createRequire(join(web, 'ui', 'package.json'));
const { build } = requireUi('esbuild');
const { JSDOM, VirtualConsole } = requireUi('jsdom');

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

const modulo = await WebAssembly.compile(readFileSync(join(web, 'dist', 'gandr.wasm')));
const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(modulo);
const banco = readFileSync(join(web, 'dist', 'exemplos', 'poo', 'banco.gandr'), 'utf8');

// ----- 1. o mesmo desenho nos dois lados ---------------------------------------------------------
{
  const pacote = await build({
    stdin: { contents: "export { arquivo } from './uml/desenho'; export { ler, TIPOS, juntar, juntarAuto, chaveDoNo } from './uml/modelo';", resolveDir: join(web, 'ui', 'src'), loader: 'ts' },
    bundle: true,
    format: 'cjs',
    platform: 'node',
    write: false,
    logLevel: 'silent',
  });
  const m = { exports: {} };
  new Function('module', 'exports', 'require', pacote.outputFiles[0].text)(m, m.exports, require);
  const { arquivo, ler, TIPOS, juntar, juntarAuto, chaveDoNo } = m.exports;

  const tipos = g.umlTipos().tipos;
  confere(tipos.length === 14, 'o núcleo lista os 14 diagramas da UML 2.5', tipos.map((t) => t.id));
  confere(TIPOS.length === 14 && TIPOS.every((t, i) => t.id === tipos[i]?.id && t.execucao === tipos[i]?.execucao), 'editor e núcleo têm a mesma lista, na mesma ordem', TIPOS.map((t) => t.id));

  const exemplos = [];
  (function andar(d) {
    for (const f of readdirSync(d).sort()) {
      const c = join(d, f);
      if (statSync(c).isDirectory()) andar(c);
      else if (f.endsWith('.gandr') && !f.includes('.teste.')) exemplos.push(c);
    }
  })(join(web, 'dist', 'exemplos'));
  let iguais = 0;
  let gerados = 0;
  for (const caminho of exemplos) {
    const texto = readFileSync(caminho, 'utf8');
    const nome = caminho.split('exemplos/')[1];
    for (const t of TIPOS) {
      const r = g.umlGerar({ arquivos: { 'x.gandr': texto } }, t.id, '', '');
      if (!r.compilou || !r.diagrama) continue;
      gerados++;
      const ts = arquivo(ler(r.diagrama), null, true);
      if (ts === r.svg) {
        iguais++;
        continue;
      }
      let i = 0;
      while (ts[i] === r.svg[i]) i++;
      confere(false, `${nome}, ${t.id}: o editor desenha igual ao núcleo`, `núcleo ${r.svg.slice(Math.max(0, i - 60), i + 40)} | editor ${ts.slice(Math.max(0, i - 60), i + 40)}`);
    }
  }
  confere(gerados > 400, `os exemplos geram diagramas (${gerados})`, gerados);
  confere(iguais === gerados, `${iguais} de ${gerados} desenhos iguais nos dois lados`);
  // um membro comprido perde o meio dos parâmetros no desenho, igual nos dois lados, e fica inteiro na dica
  {
    const longo = 'classe Caixa {\n    pagar(valor: real, dataDoPagamentoCombinado: texto, observacaoDoCaixa: texto): logico { retorna valor > 0; }\n}\n';
    const r = g.umlGerar({ arquivos: { 'x.gandr': longo } }, 'classes', '', '');
    const ts = arquivo(ler(r.diagrama), null, true);
    confere(ts === r.svg, 'membro comprido: o editor desenha igual ao núcleo');
    const escrito = (r.svg.match(/<text[^>]*>\+ pagar[^<]*/) || [''])[0].replace(/<text[^>]*>/, '');
    confere(escrito.length === 52 && escrito.endsWith('…): logico'), 'membro comprido: aparece o nome e o tipo devolvido', escrito);
    confere(r.svg.includes('observacaoDoCaixa: texto): logico</title>'), 'membro comprido: o texto inteiro fica na dica');
  }
  // banco: todos os 14 saem
  for (const t of TIPOS) {
    const r = g.umlGerar({ arquivos: { 'banco.gandr': banco } }, t.id, '', '');
    confere(r.compilou && typeof r.diagrama === 'string' && r.svg.startsWith('<svg'), `banco: ${t.id} sai`, r.erro);
  }

  // ----- gerar de novo: quem é novo entra num lugar livre --------------------------------------
  const gerar = (texto) => {
    const r = g.umlGerar({ arquivos: { 'x.gandr': texto } }, 'classes', '', '');
    if (!r.diagrama) throw new Error(r.texto || JSON.stringify(r).slice(0, 800));
    return ler(r.diagrama);
  };
  const no = (d, nome) => d.nos.find((n) => n.nome === nome);
  const cobertos = (d) => {
    const nos = d.nos.filter((n) => !n.pai);
    const pares = [];
    nos.forEach((a, i) => nos.slice(i + 1).forEach((b) => {
      if (a.x < b.x + b.l && b.x < a.x + a.l && a.y < b.y + b.a && b.y < a.y + a.a) pares.push(`${a.nome} e ${b.nome}`);
    }));
    return pares;
  };
  const lugar = (n) => n && [n.x, n.y];
  const mesmoLugar = (a, b, nomes) => nomes.every((n) => String(lugar(no(a, n))) === String(lugar(no(b, n))));
  const CONTA = 'classe Conta {\n    saldo: real = 0.0;\n    depositar(v: real) { isto.saldo += v; }\n}\n';
  const FILHAS = 'classe Poupanca herda Conta {\n    taxa: real = 0.5;\n}\nclasse Corrente herda Conta {\n    limite: real = 100.0;\n}\n';
  const BANCO = 'classe Banco {\n    contas: Conta[] = [];\n    abrir(c: Conta) { isto.contas.adicionar(c); }\n}\n';
  const antes = gerar(CONTA + FILHAS);
  for (const [como, junta] of [['Gerar', juntar], ['automático', (a, n) => juntarAuto(a, n, new Set(a.nos.map(chaveDoNo)))]]) {
    const comBanco = junta(antes, gerar(CONTA + FILHAS + BANCO));
    confere(no(comBanco, 'Banco') && !cobertos(comBanco).length, `${como}: a classe nova não sai em cima de outra`, cobertos(comBanco));
    confere(mesmoLugar(antes, comBanco, ['Conta', 'Poupanca', 'Corrente']), `${como}: as classes que já estavam não saem do lugar`);
    const comNeta = junta(antes, gerar(CONTA + FILHAS + 'classe Salario herda Conta {\n    empresa: texto = "";\n}\n'));
    confere(!cobertos(comNeta).length && no(comNeta, 'Salario').y >= no(comNeta, 'Conta').y + no(comNeta, 'Conta').a, `${como}: a filha nova entra abaixo da classe mãe`, comNeta.nos.map((n) => [n.nome, n.x, n.y, n.l, n.a]));
    // a mãe arrumada à mão longe dali: a filha nova vai para baixo dela
    const arrumado = structuredClone(antes);
    no(arrumado, 'Conta').x += 900;
    no(arrumado, 'Conta').y += 300;
    const longe = junta(arrumado, gerar(CONTA + FILHAS + 'classe Salario herda Conta {\n    empresa: texto = "";\n}\n'));
    const [mae, filha] = [no(longe, 'Conta'), no(longe, 'Salario')];
    confere(mesmoLugar(arrumado, longe, ['Conta', 'Poupanca', 'Corrente']) && filha.y >= mae.y + mae.a && Math.abs(filha.x + filha.l / 2 - mae.x - mae.l / 2) <= 1, `${como}: a filha nova acompanha a mãe que o aluno mudou de lugar`, [mae, filha]);
    // a mãe que ganha métodos cresce e afasta só quem ficaria coberto
    const metodos = Array.from({ length: 9 }, (_, i) => `    metodo${i}() { escreva(${i}); }\n`).join('');
    const cresceu = junta(antes, gerar(CONTA.replace(/}\n$/, `${metodos}}\n`) + FILHAS));
    confere(!cobertos(cresceu).length && mesmoLugar(antes, cresceu, ['Conta']) && no(cresceu, 'Poupanca').x === no(antes, 'Poupanca').x, `${como}: a classe que cresce não cobre as de baixo`, cobertos(cresceu));
    // gerar outra vez sem mudar nada não mexe em nada
    const outra = junta(cresceu, gerar(CONTA.replace(/}\n$/, `${metodos}}\n`) + FILHAS));
    confere(JSON.stringify(outra) === JSON.stringify(cresceu), `${como}: gerar sem mudar o código não mexe no diagrama`);
  }
  {
    // a classe desenhada à mão também conta como ocupada
    const comMao = structuredClone(antes);
    const livre = no(juntar(antes, gerar(CONTA + FILHAS + BANCO)), 'Banco');
    comMao.nos.push({ ...structuredClone(livre), id: 'mao', nome: 'Rascunho', secoes: [[], []] });
    const r = juntarAuto(comMao, gerar(CONTA + FILHAS + BANCO), new Set(antes.nos.map(chaveDoNo)));
    confere(no(r, 'Rascunho') && no(r, 'Banco') && !cobertos(r).length, 'automático: a classe nova não cobre a desenhada à mão', cobertos(r));
  }
  // nos exemplos: tira uma classe, põe outra no lugar dela e gera de novo
  let trocas = 0;
  const ruins = [];
  for (const caminho of exemplos) {
    const r = g.umlGerar({ arquivos: { 'x.gandr': readFileSync(caminho, 'utf8') } }, 'classes', '', '');
    if (!r.compilou || !r.diagrama) continue;
    const todo = ler(r.diagrama);
    if (todo.nos.length < 2 || new Set(todo.nos.map(chaveDoNo)).size !== todo.nos.length) continue;
    todo.nos.forEach((fora, i) => {
      const velho = structuredClone(todo);
      velho.nos = velho.nos.filter((n) => n.id !== fora.id);
      velho.ligacoes = velho.ligacoes.filter((l) => l.de !== fora.id && l.para !== fora.id);
      const vizinho = velho.nos[i % velho.nos.length];
      Object.assign(vizinho, { x: fora.x, y: fora.y });
      const deAntes = cobertos(velho);
      const novo = juntar(velho, todo);
      trocas++;
      const passou = cobertos(novo).filter((c) => !deAntes.includes(c));
      if (passou.length || novo.nos.length !== todo.nos.length || !mesmoLugar(velho, novo, velho.nos.map((n) => n.nome))) ruins.push(`${caminho.split('exemplos/')[1]}: ${fora.nome}, ${passou}; ${velho.nos.filter((n) => String(lugar(n)) !== String(lugar(no(novo, n.nome)))).map((n) => `${n.nome} ${lugar(n)} para ${lugar(no(novo, n.nome))}`)}`);
    });
  }
  confere(trocas > 50 && !ruins.length, `gerar de novo em ${trocas} trocas de classe dos exemplos, sem cobrir nem mexer nas outras`, [trocas, ...ruins]);
}

// ----- 2. o saque do banco em sequência ------------------------------------------------------------
{
  const r = g.umlGerar({ arquivos: { 'banco.gandr': banco } }, 'sequencia', 'sacar', '');
  const d = JSON.parse(r.diagrama);
  confere(d.origem === 'execucao', 'saque: o diagrama vem da execução', d.origem);
  const vidas = d.nos.filter((n) => n.forma === 'linha_vida').map((n) => n.nome);
  confere(vidas.includes(':programa') && vidas.some((v) => /ContaCorrente/.test(v)), 'saque: linhas de vida do programa e da conta', vidas);
  const rotulos = d.ligacoes.map((l) => l.rotulo || '');
  confere(rotulos.some((t) => t.startsWith('sacar(')), 'saque: a mensagem sacar(...)', rotulos);
  confere(d.ligacoes.some((l) => l.tipo === 'resposta'), 'saque: tem resposta', d.ligacoes.map((l) => l.tipo));
  confere(r.svg.includes('sacar(') && r.svg.includes('uml-seta-cheia'), 'saque: o SVG traz a mensagem com a seta cheia');
  const nenhum = g.umlGerar({ arquivos: { 'banco.gandr': banco } }, 'sequencia', 'naoExiste', '');
  confere(nenhum.compilou && (nenhum.erro || (nenhum.diagrama && JSON.parse(nenhum.diagrama).avisos.length)), 'saque: foco que não foi chamado avisa', nenhum.erro);
}

// ----- 3. o editor ------------------------------------------------------------------------------------
{
  const entrada = `
    import { createRoot } from 'react-dom/client';
    import * as Tooltip from '@radix-ui/react-tooltip';
    import { useEstado } from './estado';
    import * as c from './controle';
    import { Diagramas } from './paineis/Diagramas';
    window.__estado = useEstado;
    window.__c = c;
    window.__montar = () => createRoot(document.getElementById('raiz')).render(<Tooltip.Provider><Diagramas /></Tooltip.Provider>);
  `;
  const pacote = await build({
    stdin: { contents: entrada, resolveDir: join(web, 'ui', 'src'), loader: 'tsx' },
    bundle: true,
    format: 'iife',
    write: false,
    jsx: 'automatic',
    absWorkingDir: join(web, 'ui'),
    loader: { '.css': 'empty', '.woff2': 'empty', '.ttf': 'empty' },
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
  });
  const css = readFileSync(join(web, 'dist', 'estilo.css'), 'utf8');
  const erros = [];
  const vc = new VirtualConsole();
  vc.on('error', (...a) => erros.push(a.map(String).join(' ')));
  vc.on('jsdomError', (e) => {
    if (!/Not implemented/.test(e.message)) erros.push(e.message);
  });
  const dom = new JSDOM(`<!doctype html><html data-tema="claro"><head><style>${css}</style></head><body><div id="raiz"></div></body></html>`, {
    runScripts: 'dangerously',
    pretendToBeVisual: true,
    url: 'http://localhost/',
    virtualConsole: vc,
  });
  const w = dom.window;
  const nada = () => {};
  w.matchMedia = () => ({ matches: false, addEventListener: nada, removeEventListener: nada, addListener: nada, removeListener: nada });
  w.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.IntersectionObserver = class { observe() {} unobserve() {} disconnect() {} };
  w.structuredClone = structuredClone;
  w.Element.prototype.setPointerCapture = nada;
  w.Element.prototype.releasePointerCapture = nada;
  w.Element.prototype.hasPointerCapture = () => false;
  w.Element.prototype.scrollIntoView = nada;
  w.fetch = async () => ({ ok: false, status: 404, text: async () => '', json: async () => ({}), arrayBuffer: async () => new ArrayBuffer(0) });
  // trabalhador falso: mesmo protocolo do trabalhador.js, com o .wasm de verdade
  w.Worker = class {
    postMessage(m) {
      setTimeout(() => {
        if (m.tipo === 'iniciar') return this.onmessage?.({ data: { tipo: 'pronto', versao: g.versao() } });
        try {
          this.onmessage?.({ data: { id: m.id, ok: true, resultado: g[m.op](...m.args) } });
        } catch (e) {
          this.onmessage?.({ data: { id: m.id, ok: false, erro: String(e.message || e) } });
        }
      }, 0);
    }
    terminate() {}
  };
  const baixados = [];
  w.Blob = class { constructor(partes, op) { this.partes = partes; this.type = op?.type; } };
  w.URL.createObjectURL = (b) => { baixados.push({ texto: b.partes.join(''), tipo: b.type }); return 'blob:teste'; };
  w.URL.revokeObjectURL = nada;
  w.HTMLAnchorElement.prototype.click = nada;
  for (const f of ['projeto.js', 'compartilhar.js', 'exemplos.js', 'markdown.js', 'desenhos.js', 'realce.js']) {
    try {
      w.eval(readFileSync(join(web, 'dist', f), 'utf8'));
    } catch { /* opcional aqui */ }
  }
  w.eval(pacote.outputFiles[0].text);
  const espera = (ms) => new Promise((r) => setTimeout(r, ms));
  const est = w.__estado;
  const c = w.__c;
  try {
    await c.comecar();
  } catch (e) {
    confere(false, 'o controle começa sem erro', String(e));
  }
  confere(!!c.atual(), 'há um projeto aberto para guardar os diagramas');
  est.setState({ diagramaEscolha: 'uml:classes' });
  w.__montar();
  await espera(200);
  const doc = w.document;
  const lousa = () => doc.getElementById('lousaUml');
  confere(!!doc.querySelector('.editor-uml') && !!lousa(), 'o painel abre no editor UML');
  confere(!!doc.querySelector('.uml-vazio'), 'diagrama vazio mostra o convite para gerar ou desenhar');
  const pecas = [...doc.querySelectorAll('.uml-ferramenta[data-peca]')].map((b) => b.getAttribute('data-peca'));
  confere(pecas.includes('classe') && pecas.includes('interface') && pecas.includes('enumeracao'), 'a barra de peças do diagrama de classes', pecas);

  const ponteiro = (alvo, tipo, x, y, extra = {}) => {
    const e = new w.MouseEvent(tipo, { clientX: x, clientY: y, button: 0, buttons: tipo === 'pointerup' ? 0 : 1, bubbles: true, cancelable: true, ...extra });
    Object.defineProperty(e, 'pointerId', { value: 1 });
    Object.defineProperty(e, 'pointerType', { value: 'mouse' });
    alvo.dispatchEvent(e);
  };
  const clicar = async (alvo, x, y, extra) => {
    ponteiro(alvo, 'pointerdown', x, y, extra);
    await espera(10);
    ponteiro(lousa(), 'pointerup', x, y, extra);
    await espera(30);
  };
  const arrastar = async (alvo, x0, y0, x1, y1, extra) => {
    ponteiro(alvo, 'pointerdown', x0, y0, extra);
    await espera(10);
    ponteiro(lousa(), 'pointermove', (x0 + x1) / 2, (y0 + y1) / 2, extra);
    await espera(10);
    ponteiro(lousa(), 'pointermove', x1, y1, extra);
    await espera(10);
    ponteiro(lousa(), 'pointerup', x1, y1, extra);
    await espera(40);
  };
  const tecla = async (key, extra = {}, alvo = lousa()) => {
    alvo.dispatchEvent(new w.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra }));
    await espera(30);
  };
  const escrever = async (el, valor) => {
    const proto = el.tagName === 'TEXTAREA' ? w.HTMLTextAreaElement.prototype : el.tagName === 'SELECT' ? w.HTMLSelectElement.prototype : w.HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, valor);
    el.dispatchEvent(new w.Event(el.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true }));
    await espera(30);
  };
  const ferramenta = (forma) => doc.querySelector(`.uml-ferramenta[data-peca="${forma}"]`);
  // a pinça do trackpad no WebKit do macOS (gesto com a escala acumulada) e o Ctrl com a roda
  {
    const zoomTela = () => parseInt(doc.querySelector('.uml-zoom .zoom-valor')?.textContent || '0', 10);
    const gesto = (tipo, scale) => {
      const e = new w.Event(tipo, { bubbles: true, cancelable: true });
      Object.assign(e, { scale, clientX: 300, clientY: 200 });
      lousa().dispatchEvent(e);
      return e;
    };
    const z0 = zoomTela();
    const ini = gesto('gesturestart', 1);
    gesto('gesturechange', 1.5);
    gesto('gesturechange', 2);
    await espera(30);
    confere(ini.defaultPrevented && zoomTela() === z0 * 2, 'pinça do macOS amplia o editor UML pela escala do gesto', { z0, z: zoomTela() });
    gesto('gesturechange', 1);
    gesto('gestureend', 1);
    await espera(30);
    confere(zoomTela() === z0, 'pinça do macOS volta ao zoom de partida', zoomTela());
    lousa().dispatchEvent(new w.WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX: 300, clientY: 200, bubbles: true, cancelable: true }));
    await espera(30);
    confere(zoomTela() > z0, 'o Ctrl com a roda continua ampliando o editor UML', zoomTela());
    await tecla('0');
  }
  const elementos = () => [...doc.querySelectorAll('.uml-conteudo > g[data-id]')];
  const elemento = (id) => doc.querySelector(`.uml-conteudo > g[data-id="${id}"]`);
  // o que ficou gravado no projeto (o editor grava 350 ms depois da última mudança)
  const guardado = async () => {
    await espera(420);
    const t = c.textoUml('classes');
    return t ? JSON.parse(t) : null;
  };

  // pôr duas classes
  ferramenta('classe').click();
  await espera(30);
  confere(ferramenta('classe').getAttribute('aria-pressed') === 'true', 'a peça escolhida fica marcada');
  await clicar(lousa(), 160, 120);
  confere(elementos().length === 1, 'clicar na lousa põe a classe', elementos().length);
  confere(!doc.querySelector('.uml-vazio'), 'o convite sai quando há desenho');
  confere(doc.querySelector('[aria-pressed="true"][aria-label="Selecionar"]'), 'depois de pôr, volta para Selecionar');
  confere(!!doc.querySelector('.uml-sel'), 'a peça nova fica selecionada');
  const nome = doc.getElementById('umlNome');
  confere(!!nome, 'o inspetor mostra o nome da peça selecionada');
  await escrever(nome, 'Conta');
  confere(elementos()[0]?.textContent.includes('Conta'), 'o nome escrito no inspetor aparece no desenho', elementos()[0]?.textContent);
  let d = await guardado();
  confere(d && d.formato === 'gandr-uml' && d.nos.length === 1 && d.nos[0].nome === 'Conta', 'o diagrama fica guardado no projeto, em diagramas/classes.uml.json', d);
  confere(c.atual().arquivos.some((a) => a.nome === 'diagramas/classes.uml.json'), 'o arquivo do diagrama está no projeto');
  const c1 = d.nos[0];

  ferramenta('classe').click();
  await espera(30);
  await clicar(lousa(), 520, 120);
  await escrever(doc.getElementById('umlNome'), 'Cliente');
  d = await guardado();
  confere(d.nos.length === 2, 'segunda classe', d.nos.length);
  const c2 = d.nos.find((n) => n.nome === 'Cliente');

  // seções: atributos e operações
  const linhas = [...doc.querySelectorAll('.uml-inspetor input.insp-linha, .uml-inspetor .insp-linha input')];
  const botoesMais = [...doc.querySelectorAll('.uml-inspetor button')].filter((b) => /^Nova linha em/.test(b.getAttribute('aria-label') || ''));
  confere(botoesMais.length >= 2, 'o inspetor tem botões para pôr atributos e operações', botoesMais.map((b) => b.getAttribute('aria-label') || b.textContent));
  if (botoesMais[0]) {
    botoesMais[0].click();
    await espera(60);
    const campo = doc.activeElement;
    confere(campo && campo.tagName === 'TEXTAREA', 'pôr um atributo leva o foco para a linha nova', campo?.tagName);
    if (campo?.tagName === 'TEXTAREA') await escrever(campo, '- nome: texto');
    confere(elemento(c2.id)?.textContent.includes('- nome: texto'), 'o atributo aparece na caixa', elemento(c2.id)?.textContent);
  }
  void linhas;
  const abstrata = [...doc.querySelectorAll('.uml-inspetor .pc-marcar')].find((l) => /Abstrata/.test(l.textContent))?.querySelector('button');
  confere(!!abstrata, 'classe tem a opção Abstrata');
  if (abstrata) {
    abstrata.click();
    await espera(30);
    confere(elemento(c2.id)?.querySelector('.uml-italico'), 'classe abstrata fica com o nome em itálico');
    abstrata.click();
    await espera(30);
  }

  // mover a primeira
  const g1 = elemento(c1.id);
  const alvo1 = g1.querySelector('rect,text');
  await arrastar(alvo1, c1.x + 20, c1.y + 10, c1.x + 80, c1.y + 40);
  d = await guardado();
  let m1 = d.nos.find((n) => n.id === c1.id);
  confere(Math.abs(m1.x - (c1.x + 60)) <= 6 && Math.abs(m1.y - (c1.y + 30)) <= 6, 'arrastar move a classe (com o encaixe de 6)', { antes: [c1.x, c1.y], depois: [m1.x, m1.y] });
  confere(m1.x % 6 === 0 || Math.abs(m1.x - Math.round(m1.x / 6) * 6) < 1e-9, 'a classe movida cai na grade', m1.x);

  await tecla('z', { ctrlKey: true });
  d = await guardado();
  m1 = d.nos.find((n) => n.id === c1.id);
  confere(m1.x === c1.x && m1.y === c1.y, 'Ctrl+Z desfaz o movimento', [m1.x, m1.y]);
  await tecla('z', { ctrlKey: true, shiftKey: true });
  d = await guardado();
  m1 = d.nos.find((n) => n.id === c1.id);
  confere(m1.x !== c1.x, 'Ctrl+Shift+Z refaz', [m1.x, m1.y]);
  const posMovida = { x: m1.x, y: m1.y };

  // setas
  await clicar(elemento(c1.id).querySelector('rect,text'), m1.x + 10, m1.y + 10);
  await tecla('ArrowRight');
  await tecla('ArrowDown', { shiftKey: true });
  d = await guardado();
  m1 = d.nos.find((n) => n.id === c1.id);
  confere(m1.x === posMovida.x + 1 && m1.y === posMovida.y + 10, 'setas movem 1, e com Shift 10', { antes: posMovida, depois: [m1.x, m1.y] });

  // redimensionar
  const cabo = doc.querySelector('[data-alca="redim"]');
  confere(!!cabo, 'a peça selecionada mostra o cabo de redimensionar');
  const l0 = m1.l;
  const a0 = m1.a;
  await arrastar(cabo, m1.x + m1.l + 3, m1.y + m1.a + 3, m1.x + m1.l + 63, m1.y + m1.a + 43);
  d = await guardado();
  m1 = d.nos.find((n) => n.id === c1.id);
  confere(m1.l > l0 + 40 && m1.a > a0 + 20, 'o cabo aumenta a caixa', { antes: [l0, a0], depois: [m1.l, m1.a] });

  // ligar pela porta: da primeira para a segunda
  const portas = [...doc.querySelectorAll('[data-alca="porta"]')];
  confere(portas.length === 4, 'a peça selecionada mostra as quatro portas de ligar', portas.length);
  const m2 = d.nos.find((n) => n.id === c2.id);
  await arrastar(portas[1], m1.x + m1.l + 12, m1.y + m1.a / 2, m2.x + m2.l / 2, m2.y + m2.a / 2);
  d = await guardado();
  confere(d.ligacoes.length === 1 && d.ligacoes[0].de === c1.id && d.ligacoes[0].para === c2.id, 'arrastar da porta até outra classe cria a ligação', d.ligacoes);
  const lig = d.ligacoes[0];
  confere(!!elemento(lig.id)?.querySelector('path'), 'a ligação aparece no desenho');
  confere(doc.querySelector('.uml-inspetor .pc-selecao'), 'a ligação nova fica selecionada no inspetor');
  // trocar o tipo para herança pelo inspetor
  const tipoSel = doc.querySelector('.uml-inspetor .pc-selecao');
  if (tipoSel) {
    const enter = (el) => el.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    enter(tipoSel);
    await espera(80);
    const opcoes = [...doc.querySelectorAll('[role=option]')];
    const opcao = opcoes.find((o) => /Herança|Generaliza/i.test(o.textContent));
    confere(!!opcao, 'o tipo de ligação tem Generalização', opcoes.map((o) => o.textContent));
    if (opcao) {
      enter(opcao);
      await espera(80);
      d = await guardado();
      confere(d.ligacoes[0].tipo === 'heranca', 'trocar o tipo da ligação no inspetor', d.ligacoes[0].tipo);
      confere(elemento(lig.id)?.querySelector('path')?.getAttribute('marker-end')?.includes('triangulo'), 'generalização com o triângulo vazado');
    }
  }
  // dobra pelo meio
  const meio = doc.querySelector('[data-alca="meio:0"]');
  confere(!!meio, 'a ligação selecionada mostra o ponto do meio para dobrar');
  if (meio) {
    const cx = +meio.getAttribute('cx');
    const cy = +meio.getAttribute('cy');
    await arrastar(meio, cx, cy, cx, cy + 90);
    d = await guardado();
    confere((d.ligacoes[0].pontos || []).length === 1, 'arrastar o meio cria uma dobra', d.ligacoes[0].pontos);
  }

  // copiar e colar
  await clicar(elemento(c2.id).querySelector('rect,text'), m2.x + 10, m2.y + 10);
  await tecla('c', { ctrlKey: true });
  await tecla('v', { ctrlKey: true });
  d = await guardado();
  confere(d.nos.length === 3 && d.nos.filter((n) => n.nome === 'Cliente').length === 2, 'Ctrl+C e Ctrl+V duplicam a classe', d.nos.map((n) => n.nome));
  await tecla('Delete');
  d = await guardado();
  confere(d.nos.length === 2, 'Delete apaga a cópia', d.nos.length);

  // seleção por área pega as duas e a ligação
  await arrastar(lousa(), 0, 0, 2000, 2000);
  confere(doc.querySelectorAll('.uml-sel').length === 2 && doc.querySelector('.uml-sel-ligacao'), 'arrastar no fundo seleciona tudo dentro da área', doc.querySelectorAll('.uml-sel').length);
  confere(/2 elementos|3 elementos|selecionad/.test(doc.querySelector('.uml-inspetor')?.textContent || ''), 'o inspetor conta a seleção', doc.querySelector('.uml-inspetor')?.textContent.slice(0, 80));
  await tecla('Escape');
  confere(!doc.querySelector('.uml-sel'), 'Esc limpa a seleção');

  // apagar uma classe leva a ligação junto
  await clicar(elemento(c1.id).querySelector('rect,text'), m1.x + 10, m1.y + 10);
  await tecla('Delete');
  d = await guardado();
  confere(d.nos.length === 1 && d.ligacoes.length === 0, 'apagar a classe leva a ligação junto', d);
  await tecla('z', { ctrlKey: true });
  d = await guardado();
  confere(d.nos.length === 2 && d.ligacoes.length === 1, 'Ctrl+Z traz as duas de volta', d);

  // arquivos: menu Arquivo
  const abrirMenu = async () => {
    const bt = doc.getElementById('btArquivoUml');
    if (bt.getAttribute('aria-expanded') === 'true') return [...doc.querySelectorAll('[role="menuitem"]')];
    bt.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    await espera(60);
    return [...doc.querySelectorAll('[role="menuitem"]')];
  };
  let itens = await abrirMenu();
  confere(itens.length >= 5, 'o menu Arquivo abre', itens.map((i) => i.textContent));
  const escolher = async (texto) => {
    const item = (await abrirMenu()).find((i) => i.textContent.includes(texto));
    if (!item) return false;
    item.click();
    await espera(60);
    return true;
  };
  baixados.length = 0;
  confere(await escolher('SVG claro'), 'menu tem Baixar SVG claro');
  const svgClaro = baixados.at(-1)?.texto || '';
  confere(svgClaro.startsWith('<svg') && svgClaro.includes('Conta') && svgClaro.includes('Cliente') && svgClaro.includes('--uml-fundo:#'), 'o SVG baixado traz o desenho e as cores claras', svgClaro.slice(0, 300));
  confere(!svgClaro.includes('uml-sel') && !svgClaro.includes('data-alca'), 'o SVG baixado não leva a seleção nem os cabos');
  baixados.length = 0;
  confere(await escolher('.uml.json'), 'menu tem Baixar o diagrama');
  const json = baixados.at(-1)?.texto || '';
  let lido = null;
  try { lido = JSON.parse(json); } catch { /* vazio */ }
  confere(lido && lido.formato === 'gandr-uml' && lido.tipo === 'classes' && lido.nos.length === 2, 'o .uml.json baixado é o diagrama', json.slice(0, 200));

  // gerar do código: o programa do banco
  const p = c.atual();
  const principal = p.arquivos.find((a) => a.nome === p.principal) || p.arquivos.find((a) => a.nome.endsWith('.gandr'));
  principal.texto = banco;
  doc.getElementById('btGerarUml').click();
  await espera(400);
  d = await guardado();
  const nomes = d.nos.map((n) => n.nome);
  confere(nomes.includes('Conta') && nomes.includes('ContaCorrente') && nomes.includes('Dinheiro'), 'Gerar do código traz as classes do banco', nomes);
  confere(d.origem === 'codigo', 'o diagrama gerado diz que veio do código', d.origem);
  confere(!nomes.includes('Cliente'), 'a classe que não está no código sai ao gerar', nomes);
  confere(/1 elemento que não está no código saiu; Ctrl\+Z traz de volta/.test(doc.getElementById('notaUml')?.textContent || ''), 'o aviso conta o que saiu e lembra do Ctrl+Z', doc.getElementById('notaUml')?.textContent);
  const posConta = d.nos.find((n) => n.nome === 'Conta');
  confere(posConta && posConta.x === m1.x && posConta.y === m1.y && posConta.l >= m1.l, 'Conta fica onde o aluno deixou e cresce para caber os membros', { conta: posConta, antes: m1 });
  confere(!!doc.querySelector('.uml-conteudo .uml-italico'), 'Conta abstrata sai em itálico');

  // diagrama de classes automático (ao executar, salvar e abrir a aba)
  principal.texto = banco + '\nclasse Agencia {\n    nome: texto;\n}\n';
  await c.atualizarClasses();
  d = await guardado();
  confere(d.nos.some((n) => n.nome === 'Agencia'), 'automático: a classe nova do código aparece sem apertar Gerar', d.nos.map((n) => n.nome));
  const contaAuto = d.nos.find((n) => n.nome === 'Conta');
  confere(contaAuto && contaAuto.x === posConta.x && contaAuto.y === posConta.y, 'automático: as posições arrumadas à mão ficam', contaAuto);
  ferramenta('classe').click();
  await espera(30);
  await clicar(lousa(), 40, 900);
  d = await guardado();
  const aMao = d.nos.find((n) => n.forma === 'classe' && !['Agencia', 'Conta', 'ContaCorrente', 'ContaPoupanca', 'Dinheiro', 'Banco'].includes(n.nome) && !banco.includes(`classe ${n.nome}`));
  confere(!!aMao, 'automático: pôr uma classe à mão', d.nos.map((n) => n.nome));
  principal.texto = banco + '\nclasse Agencia {\n    nome: texto;\n';
  await c.atualizarClasses();
  const comErro = await guardado();
  confere(comErro.nos.some((n) => n.nome === 'Agencia') && comErro.nos.length === d.nos.length, 'automático: com erro de sintaxe o último diagrama fica', comErro.nos.map((n) => n.nome));
  confere(!doc.querySelector('.erro-diagrama'), 'automático: o erro não abre aviso na aba');
  principal.texto = banco;
  await c.atualizarClasses();
  d = await guardado();
  confere(!d.nos.some((n) => n.nome === 'Agencia'), 'automático: a classe que saiu do código sai do diagrama', d.nos.map((n) => n.nome));
  confere(aMao && d.nos.some((n) => n.nome === aMao.nome), 'automático: a classe desenhada à mão fica', d.nos.map((n) => n.nome));
  // com a aba fechada o diagrama também acompanha
  est.setState({ diagramaEscolha: 'uml:sequencia' });
  await espera(150);
  principal.texto = banco + '\nclasse Agencia {\n    nome: texto;\n}\n';
  await c.atualizarClasses();
  confere((c.textoUml('classes') || '').includes('"Agencia"'), 'automático: com a aba fechada o diagrama de classes também acompanha');
  principal.texto = banco;

  // diagrama de sequência pela execução, com foco no saque
  est.setState({ diagramaEscolha: 'uml:sequencia' });
  await espera(150);
  confere(doc.querySelector('.uml-ferramenta[data-peca="linha_vida"]'), 'sequência: peças próprias (linha de vida)');
  const foco = doc.getElementById('umlFoco');
  confere(!!foco, 'sequência: campo de foco');
  await escrever(foco, 'sacar');
  doc.getElementById('btGerarUml').click();
  await espera(600);
  const seq = c.textoUml('sequencia') ? JSON.parse(c.textoUml('sequencia')) : await (async () => { await espera(400); return JSON.parse(c.textoUml('sequencia') || 'null'); })();
  confere(seq && seq.origem === 'execucao' && seq.ligacoes.some((l) => (l.rotulo || '').startsWith('sacar(')), 'Gerar da execução desenha o saque', seq && seq.ligacoes.map((l) => l.rotulo));
  confere([...doc.querySelectorAll('.uml-conteudo text')].some((t) => t.textContent.startsWith('sacar(')), 'sequência: a mensagem do saque aparece na lousa');

  // sequência à mão: duas linhas de vida e uma mensagem
  est.setState({ diagramaEscolha: 'uml:comunicacao' });
  await espera(150);
  confere(!!doc.querySelector('.uml-ferramenta[data-peca="linha_vida"], .uml-ferramenta[data-peca="objeto"]'), 'comunicação: peças próprias');

  // claro e escuro: as cores do arquivo seguem a tela
  est.setState({ diagramaEscolha: 'uml:classes' });
  await espera(150);
  baixados.length = 0;
  await escolher('cores da tela');
  const daTela = baixados.at(-1)?.texto || '';
  confere(daTela.startsWith('<svg') && daTela.includes('--uml-caixa:'), 'baixar com as cores da tela', daTela.slice(0, 200));

  // apagar o diagrama tira o arquivo do projeto
  await escolher('Apagar o diagrama');
  await espera(450);
  confere(c.textoUml('classes') === null && !c.atual().arquivos.some((a) => a.nome === 'diagramas/classes.uml.json'), 'apagar o diagrama tira o arquivo do projeto', c.textoUml('classes')?.slice(0, 80));
  await tecla('z', { ctrlKey: true });
  await espera(450);
  confere(!!c.textoUml('classes'), 'Ctrl+Z desfaz o apagar o diagrama');

  // um programa sem campo de enumeração não tem estados: a tela diz isso em vez de não fazer nada
  principal.texto = 'classe Porta {\n    aberta: logico = falso;\n    abrir() { isto.aberta = verdadeiro; }\n}\nvar p = novo Porta();\np.abrir();\n';
  for (const tipo of ['estados', 'tempo']) {
    est.setState({ diagramaEscolha: `uml:${tipo}` });
    await espera(150);
    doc.getElementById('btGerarUml').click();
    await espera(400);
    const nota = doc.getElementById('notaUml')?.textContent || '';
    confere(/^Nenhum objeto teve um campo de enumeração.*\.$/.test(nota), `${tipo}: o diagrama que sai vazio explica por quê`, nota);
    confere(/não há o que desenhar neste diagrama/.test(est.getState().situacao?.texto || ''), `${tipo}: o rodapé não diz que gerou um diagrama`, est.getState().situacao);
  }
  principal.texto = banco;

  // máquina de estados à mão: inicial, dois estados, transições e um laço
  est.setState({ diagramaEscolha: 'uml:estados' });
  await espera(150);
  const ler = async (tipo) => { await espera(420); const t = c.textoUml(tipo); return t ? JSON.parse(t) : null; };
  const atuais = async (tipo) => (await ler(tipo))?.nos ?? [];
  if ((await atuais('estados')).length) { await escolher('Apagar o diagrama'); await espera(60); }
  const por = async (forma, x, y) => { if (ferramenta(forma).getAttribute('aria-pressed') !== 'true') ferramenta(forma).click(); await espera(30); await clicar(lousa(), x, y); };
  await por('inicial', 100, 100);
  await por('estado', 260, 100);
  await por('estado', 520, 100);
  let e = await ler('estados');
  confere(e && e.nos.length === 3, 'estados: três peças postas', e && e.nos.map((n) => n.forma));
  const [ini, ea, eb] = e.nos;
  const centroDe = (n) => [n.x + n.l / 2, n.y + n.a / 2];
  await tecla('l');
  confere(doc.querySelector('[aria-pressed="true"][aria-label="Ligar"]'), 'a tecla L escolhe Ligar');
  confere(doc.querySelector('.uml-tipos-ligacao'), 'com Ligar aparecem os tipos de ligação');
  await arrastar(elemento(ini.id).firstElementChild, ...centroDe(ini), ...centroDe(ea));
  await tecla('l');
  await arrastar(elemento(ea.id).firstElementChild, ...centroDe(ea), ...centroDe(eb));
  await tecla('l');
  await arrastar(elemento(eb.id).firstElementChild, ...centroDe(eb), eb.x + eb.l - 4, eb.y + 4);
  e = await ler('estados');
  const pares = e.ligacoes.map((l) => `${l.de}>${l.para}:${l.tipo}`);
  confere(pares.includes(`${ini.id}>${ea.id}:transicao`) && pares.includes(`${ea.id}>${eb.id}:transicao`), 'estados: transições com a ferramenta Ligar', pares);
  confere(pares.includes(`${eb.id}>${eb.id}:transicao`), 'estados: transição de um estado para ele mesmo', pares);
  const laco = e.ligacoes.find((l) => l.de === eb.id && l.para === eb.id);
  confere(laco && elemento(laco.id)?.querySelector('path'), 'o laço aparece desenhado');
  // rótulo da transição pelo inspetor (a última criada fica selecionada)
  const rot = doc.getElementById('umlNome');
  confere(!!rot, 'a transição selecionada mostra o rótulo no inspetor');
  if (rot) {
    await escrever(rot, 'sacar [saldo >= valor]');
    confere(elemento(laco.id)?.textContent.includes('sacar [saldo >= valor]'), 'o rótulo da transição aparece no desenho', elemento(laco.id)?.textContent);
  }
  // duplo clique no estado abre o nome para editar
  ponteiro(elemento(ea.id).firstElementChild, 'pointerdown', ...centroDe(ea));
  ponteiro(lousa(), 'pointerup', ...centroDe(ea));
  elemento(ea.id).firstElementChild.dispatchEvent(new w.MouseEvent('dblclick', { clientX: centroDe(ea)[0], clientY: centroDe(ea)[1], bubbles: true }));
  await espera(80);
  confere(doc.activeElement?.id === 'umlNome', 'dois cliques num estado levam ao campo do nome', doc.activeElement?.id);

  // sequência à mão: duas linhas de vida e uma mensagem entre elas
  est.setState({ diagramaEscolha: 'uml:sequencia' });
  await espera(150);
  await escolher('Apagar o diagrama');
  await espera(60);
  await por('linha_vida', 160, 80);
  await por('linha_vida', 440, 300);
  let s = await ler('sequencia');
  confere(s && s.nos.length === 2 && s.nos[0].y === s.nos[1].y && s.nos[0].a === s.nos[1].a, 'sequência: a segunda linha de vida fica alinhada pelo topo com a primeira', s && s.nos.map((n) => [n.y, n.a]));
  const [va, vb] = s.nos;
  await tecla('l');
  const ym = va.y + 120;
  await arrastar(elemento(va.id).firstElementChild, va.x + va.l / 2, ym, vb.x + vb.l / 2, ym + 30);
  s = await ler('sequencia');
  const msg = s.ligacoes[0];
  confere(msg && msg.de === va.id && msg.para === vb.id && msg.tipo === 'mensagem' && msg.rotulo === 'mensagem()', 'sequência: arrastar de uma linha de vida para outra cria a mensagem', s.ligacoes);
  confere(msg && Math.abs(msg.y - ym) <= 6, 'sequência: a mensagem fica na altura em que começou', msg && [msg.y, ym]);
  // ativação só sobre a linha de vida
  await por('ativacao', 20, 20);
  s = await ler('sequencia');
  confere(s.nos.length === 2, 'sequência: ativação fora de uma linha de vida é recusada', s.nos.length);
  confere(ferramenta('ativacao').getAttribute('aria-pressed') === 'true', 'sequência: a ferramenta continua escolhida para tentar de novo');
  await por('ativacao', va.x + va.l / 2, va.y + 140);
  s = await ler('sequencia');
  const at = s.nos.find((n) => n.forma === 'ativacao');
  confere(at && at.pai === va.id && Math.abs(at.x + at.l / 2 - (va.x + va.l / 2)) <= 1, 'sequência: a ativação fica centrada na linha de vida', at);
  // arrastar a mensagem muda só a altura
  await clicar(elemento(msg.id).querySelector('path,line'), va.x + va.l / 2 + 40, msg.y);
  const caboMsg = doc.querySelector('[data-alca="msg"]');
  confere(!!caboMsg, 'a mensagem selecionada mostra o cabo de altura');
  if (caboMsg) {
    const cx = +caboMsg.getAttribute('x') + +caboMsg.getAttribute('width') / 2;
    await arrastar(caboMsg, cx, msg.y, cx + 50, msg.y + 60);
    s = await ler('sequencia');
    confere(Math.abs(s.ligacoes[0].y - (msg.y + 60)) <= 6 && s.ligacoes[0].de === va.id, 'arrastar o cabo muda só a altura da mensagem', s.ligacoes[0]);
  }

  confere(!erros.length, 'o editor roda sem erros no console', erros.slice(0, 5));
}

console.log(`${total - falhas}/${total} verificações do editor UML passaram`);
process.exit(falhas ? 1 : 0);
