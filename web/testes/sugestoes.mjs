// Mede as sugestões de código como quem escreve: pega os programas certos do repositório
// (exemplos, exercícios, livro e os do Assistir), apaga cada palavra e vê em que posição ela
// volta na lista com 0, 1, 2 e 3 letras digitadas, pela mesma busca e a mesma ordem do editor.
//
// Três situações: o programa inteiro em volta (`completo`), nada depois do cursor (`cortado`)
// e um erro de sintaxe na linha de cima (`com erro`). Em nome novo, texto, comentário e número
// a lista não pode abrir.
//
//   node web/testes/sugestoes.mjs                   amostra fixa, com os limites do CI
//   node web/testes/sugestoes.mjs --amostra 9000    amostra maior (sem conferir os limites)
//   node web/testes/sugestoes.mjs --piores 40       os piores casos, agrupados
//   node web/testes/sugestoes.mjs --situacoes       só as situações escritas à mão
//   node web/testes/sugestoes.mjs --tempo           só o tempo de resposta em arquivos grandes
//   node web/testes/sugestoes.mjs --json saida.json grava os números
//   ... --pasta conformidade,benchmarks             outros programas (com --amostra)
//   ... --metade a                                  só metade deles (a ou b): numa se ajusta, na outra se confere
//   ... --fonte pasta --wasm arquivo                mede outra versão do editor, para comparar
//
// Precisa do web/dist (sh web/montar.sh).
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = join(dirname(fileURLToPath(import.meta.url)), '..');
const raiz = join(web, '..');
const require = createRequire(import.meta.url);
const { build } = createRequire(join(web, 'ui', 'package.json'))('esbuild');

const opcao = (nome, padrao) => {
  const i = process.argv.indexOf('--' + nome);
  return i < 0 ? padrao : (process.argv[i + 1] ?? '').startsWith('--') || process.argv[i + 1] === undefined ? true : process.argv[i + 1];
};
const AMOSTRA = Number(opcao('amostra', 0)) || 1500;
const CONFERE = !opcao('amostra', 0);
const PIORES = Number(opcao('piores', 0)) || 0;

// ----- o editor de verdade, sem a tela ------------------------------------------------------------

const antiga = !!opcao('fonte', false);
const pacote = await build({
  stdin: {
    contents: `
      ${antiga ? '' : "export * as ensino from './editor/ensino'; export { OPCOES_FIXAS, TRECHOS } from './editor/gandr';"}
      export { completarSemantico, ligarSemantica, classeDaOpcao } from './editor/semantica';
      export { EditorState } from '@codemirror/state';
      export { CompletionContext } from '@codemirror/autocomplete';`,
    resolveDir: opcao('fonte', join(web, 'ui', 'src')),
    loader: 'ts',
  },
  bundle: true,
  format: 'cjs',
  platform: 'node',
  write: false,
  absWorkingDir: join(web, 'ui'),
  logLevel: 'silent',
});
const M = { exports: {} };
new Function('module', 'exports', 'require', pacote.outputFiles[0].text)(M, M.exports, require);
const { completarSemantico, ligarSemantica, classeDaOpcao, EditorState, CompletionContext } = M.exports;

const { criarGandr } = require(join(web, 'nucleo.js'));
const g = criarGandr(new WebAssembly.Module(readFileSync(opcao('wasm', join(web, 'dist', 'gandr.wasm')))));

// cada situação é um arquivo novo: a análise de antes não pode contar a resposta
let vez = 0;
let nome = 'p.gandr';
const lsp = (texto, metodo, params) => g.lsp({ principal: nome, arquivos: { [nome]: texto } }, nome, metodo, params)?.resultado ?? null;
ligarSemantica({ consultar: async (metodo, params, texto) => lsp(texto, metodo, params), ativo: () => nome, abrirEm() {}, editarArquivo() {}, textoDe: () => null });

/** O documento com o cursor em `pos`, do jeito que o completar pede. */
const contexto = (texto, pos, explicito) => new CompletionContext(EditorState.create({ doc: texto, selection: { anchor: pos } }), pos, explicito);

// ----- os programas ----------------------------------------------------------------------------------

function* arquivosEm(pasta) {
  for (const e of readdirSync(pasta, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const c = join(pasta, e.name);
    if (e.isDirectory()) yield* arquivosEm(c);
    else yield c;
  }
}

function programas() {
  const v = [];
  const pastas = opcao('pasta', '');
  for (const p of pastas ? pastas.split(',') : ['exemplos', 'exercicios', 'web/testes/formas', 'web/testes/imersivo'])
    for (const c of arquivosEm(join(raiz, p))) if (c.endsWith('.gandr')) v.push([relative(raiz, c), readFileSync(c, 'utf8')]);
  for (const c of pastas ? [] : arquivosEm(join(raiz, 'docs', 'livro')))
    if (c.endsWith('.md'))
      [...readFileSync(c, 'utf8').matchAll(/^```gandr\n([\s\S]*?)^```/gm)].forEach((m, k) => v.push([`${relative(raiz, c)}#${k + 1}`, m[1]]));
  const metade = opcao('metade', '');
  if (metade) v.splice(0, v.length, ...v.filter((_, i) => i % 2 === (metade === 'a' ? 0 : 1)));
  // só os que compilam sozinhos: o livro também mostra erro de propósito
  return v.map(([n, t]) => [n, t.replace(/\r\n/g, '\n')]).filter(([, t]) => !g.verificar(t).some((d) => d.severidade === 'erro'));
}

const PALAVRAS = new Set(
  ('var variavel const constante fixo funcao retorna retornar se senao enquanto fazer faca repita repetir ate para em cada de passo escolha escolher caso padrao sustar continua ' +
    'continuar e ou nao contem assercao classe interface enumeracao registro extensao modulo novo isto super herda implementa mescla construtor publico privado protegido estatico ' +
    'abstrata abstrato operador estrangeira tente tentar pegue pegar finalmente falhar tendo importar exportar como tudo lanca lancar final obter definir entao fimse fimpara ' +
    'fimenquanto fimescolha outrocaso tarefa aguardar paralelo produzir verdadeiro falso nulo quando').split(' '),
);
const semAcento = (t) => t.normalize('NFD').replace(/\p{M}/gu, '');
const chave = (t) => semAcento(t).toLowerCase();
const TIPO_DE = { namespace: 'módulo', class: 'classe', enum: 'classe', interface: 'classe', struct: 'classe', parameter: 'variável', variable: 'variável', property: 'membro', enumMember: 'membro', function: 'função', method: 'membro' };
const LEGENDA = ['namespace', 'class', 'enum', 'interface', 'struct', 'parameter', 'variable', 'property', 'enumMember', 'function', 'method'];

/** As palavras de um programa: onde estão, de que tipo são e se são nome novo, texto, comentário ou número. */
function palavrasDe(texto) {
  const sem = new Map();
  const data = lsp(texto, 'textDocument/semanticTokens/full', {})?.data ?? [];
  const linhas = [0];
  for (let i = 0; i < texto.length; i++) if (texto[i] === '\n') linhas.push(i + 1);
  for (let i = 0, l = 0, c = 0; i < data.length; i += 5) {
    c = data[i] ? data[i + 1] : c + data[i + 1];
    l += data[i];
    sem.set(linhas[l] + c, { tipo: LEGENDA[data[i + 3]], novo: !!(data[i + 4] & 1), padrao: !!(data[i + 4] & 4) });
  }
  const v = [];
  // aspas e interpolações abertas, de fora para dentro
  const pilha = [];
  let bloco = 0;
  let deLinha = false;
  for (let i = 0; i < texto.length; ) {
    const c = texto[i];
    const topo = pilha[pilha.length - 1];
    const emTexto = topo && topo.tipo !== '$';
    if (c === '\n') {
      deLinha = false;
      pilha.length = 0;
      i++;
      continue;
    }
    if (bloco) {
      if (texto.startsWith('*/', i)) (bloco--, (i += 2));
      else if (texto.startsWith('/*', i)) (bloco++, (i += 2));
      else if (/[\p{L}_]/u.test(c)) i = palavra(i, 'comentário');
      else i++;
      continue;
    }
    if (deLinha) {
      if (/[\p{L}_]/u.test(c)) i = palavra(i, 'comentário');
      else i++;
      continue;
    }
    if (emTexto) {
      if (c === '\\') i += 2;
      else if (c === topo.tipo) (pilha.pop(), i++);
      else if (texto.startsWith('${', i)) (pilha.push({ tipo: '$', chaves: 0 }), (i += 2));
      else if (/[\p{L}_]/u.test(c)) i = palavra(i, 'texto');
      else i++;
      continue;
    }
    if (texto.startsWith('//', i)) (deLinha = true), (i += 2);
    else if (texto.startsWith('/*', i)) (bloco = 1), (i += 2);
    else if (c === '"' || c === "'") pilha.push({ tipo: c }), i++;
    else if (c === '#' || c === '@') i = /^.[\p{L}_][\p{L}\p{N}_]*(?: *[\p{L}\p{N}]+)?/u.exec(texto.slice(i, i + 80))?.[0].length + i || i + 1;
    else if (/\d/.test(c)) {
      const m = /^\d[\w.]*/.exec(texto.slice(i, i + 40))[0].replace(/\.+$/, '').replace(/\.\..*/, '');
      v.push({ de: i, palavra: m, classe: 'número' });
      i += m.length || 1;
    } else if (/[\p{L}_]/u.test(c)) i = palavra(i, null, pilha.length > 0);
    else {
      if (topo) {
        if (c === '{') topo.chaves++;
        else if (c === '}' && topo.chaves-- === 0) pilha.pop();
      }
      i++;
    }
  }
  function palavra(i, classe, interpolado) {
    const p = /^[\p{L}_][\p{L}\p{N}_]*/u.exec(texto.slice(i, i + 200))[0];
    if (classe) v.push({ de: i, palavra: p, classe });
    else {
      const s = sem.get(i);
      const depoisDoPonto = texto[i - 1] === '.' && texto[i - 2] !== '.';
      const ehPalavra = !s && !depoisDoPonto && PALAVRAS.has(chave(p));
      let tipo = s ? TIPO_DE[s.tipo] : ehPalavra ? 'palavra-chave' : depoisDoPonto ? 'membro' : /:\s*$/.test(texto.slice(Math.max(0, i - 4), i)) || /^(inteiro|real|texto|logico|caractere|vazio|qualquer|dicionario|conjunto|int|long|byte|float|double)$/.test(chave(p)) ? 'tipo' : 'outro';
      if (tipo === 'função' && s.padrao) tipo = 'biblioteca';
      // `isto` e `super` são palavras, mesmo com o tipo da classe
      if (PALAVRAS.has(chave(p)) && tipo !== 'membro' && !s?.novo) tipo = 'palavra-chave';
      // no corpo de uma classe, a lista com os modificadores (privado, estatico) pode abrir
      const deMembro = s?.novo && (s.tipo === 'property' || s.tipo === 'method' || s.tipo === 'enumMember');
      // quem deu o nome: o programa ou a linguagem
      const dono = s && !s.padrao && tipo !== 'palavra-chave' && tipo !== 'módulo' ? 'nomes do programa' : 'da linguagem';
      v.push({ de: i, palavra: p, dono, classe: deMembro ? 'nome de membro' : s?.novo ? 'nome novo' : 'uso', tipo, interpolado, depoisDoPonto });
    }
    return i + p.length;
  }
  return v;
}

// ----- medir ------------------------------------------------------------------------------------------

/** O código que sai ao escolher a opção: a palavra certa começa no mesmo lugar? */
function escreve(estado, de, ate, c, certa) {
  let st = estado;
  const visao = {
    get state() {
      return st;
    },
    dispatch(...specs) {
      for (const s of specs) {
        const tr = s.newDoc && s.state ? s : st.update(s);
        lugar = tr.changes.mapPos(lugar, -1);
        st = tr.state;
      }
    },
  };
  let lugar = de;
  if (typeof c.apply === 'function') c.apply(visao, c, de, ate);
  else visao.dispatch({ changes: { from: de, to: ate, insert: c.apply || c.label } });
  const saiu = /^(?:@sobrescreve\s+)?([\p{L}_][\p{L}\p{N}_]*)/u.exec(st.sliceDoc(lugar, lugar + 200))?.[1] ?? '';
  return PALAVRAS.has(chave(certa)) ? chave(saiu) === chave(certa) : semAcento(saiu) === semAcento(certa);
}

function posicaoDe(r, estado, certa) {
  if (!r) return -1;
  const alvo = chave(certa);
  for (let i = 0; i < r.options.length; i++) {
    const c = r.options[i];
    if (!chave(c.label).startsWith(alvo)) continue;
    if (escreve(estado, r.from, estado.selection.main.head, c, certa)) return i;
  }
  return -1;
}

/** Digita a palavra letra a letra: a posição da certa em cada passo, como no editor (a lista aberta só se filtra). */
async function digitar(antes, certa, depois, automatico0) {
  const pos = [];
  const primeiros = [];
  const total = antes.length;
  nome = `m${++vez % 2}.gandr`;
  {
    const cx = contexto(antes + depois, total, !automatico0);
    const r = await completarSemantico(cx);
    pos.push(posicaoDe(r, cx.state, certa));
    primeiros.push(r?.options[0]?.label);
  }
  let lista = null;
  for (let k = 1; k <= certa.length; k++) {
    const cx = contexto(antes + certa.slice(0, k) + depois, total + k, false);
    lista = lista?.update ? lista.update(lista, total, total + k, cx) : null;
    if (!lista) lista = await completarSemantico(cx);
    pos.push(posicaoDe(lista, cx.state, certa));
    primeiros.push(lista?.options[0]?.label);
    if (k === certa.length) {
      // com a palavra inteira escrita, o que o Enter faria: nada, ou trocar por outra
      const c = lista?.options[0];
      // (o palpite para um erro de digitação só entra com Tab)
      const troca = !!c && classeDaOpcao(c) < 4 && !escreve(cx.state, total, total + k, c, certa);
      return { pos, primeiros, troca };
    }
  }
}

/** Teclas para escrever a palavra: a melhor hora de aceitar (letras, setas e a tecla que aceita). */
function teclasDe(certa, pos, automatico0) {
  let menor = certa.length;
  for (let k = automatico0 ? 0 : 1; k < certa.length; k++) if (pos[k] >= 0) menor = Math.min(menor, k + pos[k] + 1);
  return menor;
}

const ERROS = ['var total = ', 'escreva("oi"', 'se x > 0', 'var 2lados = 3', 'x = (1 + ', 'para cada em lista {}'];

/** O programa com uma linha errada acima da linha do cursor. */
function comErro(antes, k) {
  const l = antes.lastIndexOf('\n') + 1;
  const recuo = /^\s*/.exec(antes.slice(l))[0];
  return antes.slice(0, l) + recuo + ERROS[k % ERROS.length] + '\n' + antes.slice(l);
}

const novoTotal = () => ({ n: 0, um: [0, 0, 0, 0], cinco: [0, 0, 0, 0], falta: [0, 0, 0, 0], letras: 0, teclas: 0, pulos: 0, trocas: 0 });
function somar(t, certa, m, automatico0) {
  t.n++;
  for (let k = 0; k < 4; k++) {
    // a palavra que já está escrita inteira não precisa mais da lista
    const p = k >= certa.length ? 0 : m.pos[k];
    if (p === 0) t.um[k]++;
    if (p >= 0 && p < 5) t.cinco[k]++;
    if (p < 0) t.falta[k]++;
  }
  t.letras += certa.length;
  t.teclas += teclasDe(certa, m.pos, automatico0);
  for (let k = automatico0 ? 0 : 1; k + 1 < certa.length; k++) if (m.pos[k] === 0 && m.pos[k + 1] > 0) t.pulos++;
  if (m.troca) t.trocas++;
}

const pct = (a, b) => (b ? ((100 * a) / b).toFixed(1).replace('.', ',') : '-').padStart(6);
function linhaDe(rotulo, t) {
  return `${rotulo.padEnd(24)}${String(t.n).padStart(6)} |${t.um.map((x) => pct(x, t.n)).join('')} |${t.cinco.map((x) => pct(x, t.n)).join('')} |${t.falta.map((x) => pct(x, t.n)).join('')} |${pct(t.letras - t.teclas, t.letras)} |${pct(t.pulos, t.n)}${pct(t.trocas, t.n)}`;
}

async function medir() {
  const progs = programas();
  const todas = [];
  for (const [n, t] of progs) {
    nome = `m${++vez % 2}.gandr`;
    for (const p of palavrasDe(t)) todas.push({ ...p, arquivo: n, texto: t });
  }
  const usos = todas.filter((p) => p.classe === 'uso' && p.palavra.length > 1);
  const fora = todas.filter((p) => p.classe !== 'uso');
  // amostra fixa: as palavras espalhadas por igual pelos programas
  const espalhar = (v, n) => {
    if (v.length <= n) return v;
    const passo = v.length / n;
    return Array.from({ length: n }, (_, k) => v[Math.floor(k * passo)]);
  };
  const nCortado = Math.round(AMOSTRA / 3);
  const situacoes = {
    completo: espalhar(usos, Math.round(AMOSTRA / 3)),
    cortado: espalhar(usos, nCortado),
    'com erro': espalhar(usos, Math.round(AMOSTRA / 3)),
  };
  const res = { programas: progs.length, palavras: usos.length };
  const piores = [];
  console.log(`${progs.length} programas, ${usos.length} palavras; amostra de ${situacoes.completo.length} por situação`);
  console.log(`${''.padEnd(24)}${'n'.padStart(6)} |${'em primeiro (%) com 0 1 2 3'.padEnd(24)} |${'entre as cinco'.padEnd(24)} |${'ausente'.padEnd(24)} |teclas| pulou trocou`);
  for (const [s, v] of Object.entries(situacoes)) {
    const total = novoTotal();
    const porTipo = {};
    const porDono = {};
    for (let k = 0; k < v.length; k++) {
      const p = v[k];
      const antes = s === 'com erro' ? comErro(p.texto.slice(0, p.de), k) : p.texto.slice(0, p.de);
      const depois = s === 'cortado' ? '' : p.texto.slice(p.de + p.palavra.length);
      const m = await digitar(antes, p.palavra, depois, p.depoisDoPonto);
      somar(total, p.palavra, m, p.depoisDoPonto);
      somar((porTipo[p.tipo] ??= novoTotal()), p.palavra, m, p.depoisDoPonto);
      somar((porDono[p.dono] ??= novoTotal()), p.palavra, m, p.depoisDoPonto);
      if (p.dono === 'nomes do programa') somar((porDono[`  ${p.tipo} do programa`] ??= novoTotal()), p.palavra, m, p.depoisDoPonto);
      piores.push({ s, p, m });
    }
    res[s] = { total, porTipo, porDono };
    console.log(linhaDe(s, total));
    for (const [t, x] of [...Object.entries(porDono).sort((a, b) => b[1].n - a[1].n), ...Object.entries(porTipo).sort((a, b) => b[1].n - a[1].n)]) console.log(linhaDe('  ' + t, x));
  }
  // onde a lista não pode abrir
  const toa = {};
  for (const classe of ['nome novo', 'nome de membro', 'texto', 'comentário', 'número']) {
    const v = espalhar(fora.filter((p) => p.classe === classe), Math.round(AMOSTRA / (classe.startsWith('nome') ? 5 : 15)));
    let abriu = 0;
    const casos = [];
    for (const p of v) {
      let achou = null;
      for (const depois of [p.texto.slice(p.de + p.palavra.length), '']) {
        nome = `m${++vez % 2}.gandr`;
        for (let k = 1; k <= Math.min(3, p.palavra.length) && !achou; k++) {
          const r = await completarSemantico(contexto(p.texto.slice(0, p.de) + p.palavra.slice(0, k) + depois, p.de + k, false));
          if (r?.options.length) achou = `${p.arquivo}: ${p.texto.slice(p.texto.lastIndexOf('\n', p.de - 1) + 1, p.de)}${p.palavra.slice(0, k)}‸ abriu com ${r.options.slice(0, 3).map((o) => o.label).join(', ')}`;
        }
      }
      if (achou) (abriu++, casos.push(achou));
    }
    toa[classe] = { n: v.length, abriu };
    console.log(`lista à toa em ${classe}: ${abriu} de ${v.length}`);
    if (PIORES) for (const c of casos.slice(0, PIORES)) console.log('    ' + c);
  }
  res.toa = toa;
  if (PIORES) {
    mostrarPiores(piores);
    // a certa estava em primeiro e deixou de estar com mais uma letra
    for (const { p, m } of piores)
      for (let k = 1; k + 1 < p.palavra.length; k++) if (m.pos[k] === 0 && m.pos[k + 1] > 0) console.log(`pulou: ${p.palavra.slice(0, k + 1)}‸${p.palavra.slice(k + 1)} perdeu para ${m.primeiros[k + 1]} (${p.arquivo})`);
  }
  return res;
}

/** Os casos que mais custam, agrupados pelo que vem antes do cursor. */
function mostrarPiores(v) {
  const filtro = String(opcao('tipo', '') || '');
  const situacao = String(opcao('situacao', '') || '');
  const w = v
    .filter((x) => (!filtro || x.p.tipo === filtro) && (!situacao || x.s === situacao))
    .map((x) => ({ ...x, custo: teclasDe(x.p.palavra, x.m.pos, x.p.depoisDoPonto) - 2 + (x.m.pos[1] < 0 ? 5 : Math.min(5, x.m.pos[1])) }))
    .filter((x) => x.m.pos[1] !== 0 || x.m.troca)
    .sort((a, b) => b.custo - a.custo);
  const grupos = new Map();
  for (const x of w) {
    const k = `${x.s} | ${x.p.tipo} | ${x.p.palavra}`;
    if (!grupos.has(k)) grupos.set(k, []);
    grupos.get(k).push(x);
  }
  for (const [k, xs] of [...grupos].sort((a, b) => b[1].reduce((s, x) => s + x.custo, 0) - a[1].reduce((s, x) => s + x.custo, 0)).slice(0, PIORES)) {
    const x = xs[0];
    const l = x.p.texto.slice(x.p.texto.lastIndexOf('\n', x.p.de - 1) + 1, x.p.de);
    console.log(`${k} (${xs.length}x) posições ${x.m.pos.slice(0, 5).join(' ')}${x.m.troca ? ' TROCA' : ''} primeiros ${x.m.primeiros.slice(0, 4).join(' / ')}\n      ${x.p.arquivo}: ${l}‸${x.p.palavra}`);
  }
}

// ----- situações -----------------------------------------------------------------------------------------

const CONTA = 'classe Conta {\n    privado saldo: real = 0.0;\n    titular: texto = "";\n    depositar(valor: real) { isto.saldo += valor; }\n    extrato(): texto { retorna "x"; }\n}\n';
const COR = 'enumeracao Cor { Vermelho, Verde, Azul }\nvar cor = Cor.Verde;\n';

/**
 * [situação, programa com o cursor em ‸, primeira opção (ou null: a lista não abre),
 *  outras que precisam estar entre as oito, as que não podem estar entre as oito]
 */
const SITUACOES = [
  // o que segue cada palavra
  ['em depois de para cada x', 'var v = [1];\npara cada x ‸', 'em', [], ['escreva', 'v']],
  ['em com uma letra', 'var v = [1];\npara cada x e‸', 'em'],
  ['ate depois de para i de 1', 'para i de 1 a‸', 'ate'],
  ['passo depois do ate', 'para i de 1 ate 10 p‸', 'passo'],
  ['ate depois do repita', 'var i = 0;\nrepita { i += 1; } a‸', 'ate'],
  ['senao depois do se', 'se 1 > 2 {\n} s‸', 'senao'],
  ['pegue depois do tente', 'tente {\n} p‸', 'pegue'],
  ['caso dentro do escolha', 'escolha 1 {\n    ‸\n}', 'caso', ['padrao'], ['var', 'escreva']],
  ['herda depois do nome da classe', 'classe A { }\nclasse B h‸', 'herda'],
  ['implementa depois do nome da classe', 'interface A { }\nclasse B ‸', 'herda', ['implementa'], ['A', 'escreva']],
  ['classe depois de herda', 'classe Animal { }\nclasse B herda ‸', 'Animal', [], ['escreva', 'se']],
  ['abstrata depois de classe', 'classe a‸', 'abstrata'],
  ['nome de classe novo', 'classe A‸', null],
  ['e depois de uma condição', 'var ok = verdadeiro;\nse ok e‸', 'e'],
  ['nada começa uma instrução com e', 'e‸', 'escreva', [], ['e', 'em']],
  ['faca no estilo do VisuAlg', 'para i de 1 ate 3 f‸', 'faca'],
  ['fimpara fecha o para', 'para i de 1 ate 3 faca\n    escreva(i);\nf‸', 'fimpara'],
  ['de no importar', 'importar { raiz } d‸', 'de'],
  ['para na compreensão', 'var v = [1, 2];\nvar d = [2 p‸]', 'para'],
  // o que cabe no lugar
  ['retorna só dentro de função', 'r‸', 'repita', [], ['retorna', 'isto']],
  ['retorna na função', 'funcao f(): inteiro {\n    r‸\n}', 'retorna'],
  ['sustar no laço', 'enquanto verdadeiro {\n    se 1 > 0 { su‸ }\n}', 'sustar'],
  ['sustar fora do laço não', 'sus‸', null],
  ['isto no método', CONTA.replace('retorna "x";', 'i‸'), 'isto'],
  ['novo depois do igual', CONTA + 'var c = n‸', 'novo'],
  ['só classes depois de novo', CONTA + 'var c = novo ‸', 'Conta', [], ['escreva', 'se', 'inteiro']],
  ['erros depois de falhar novo', 'falhar novo E‸', 'ErroDeValor', ['Erro']],
  ['tipos depois de dois pontos', 'var x: ‸', 'inteiro', ['texto', 'real', 'logico'], ['escreva', 'se']],
  ['tipo do retorno', CONTA + 'funcao f(): C‸ {\n}', 'Conta'],
  ['caso tem código depois do dois pontos', 'escolha 1 {\n    caso 1: e‸\n}', 'escreva'],
  ['argumento com nome não é tipo', 'funcao f(a: inteiro, liga: logico) { }\nf(1, liga: v‸)', 'verdadeiro'],
  // tipo esperado, perto e recente
  ['inteiro onde se espera inteiro', 'var nome = "a";\nvar idade: inteiro = 3;\nvar x: inteiro = ‸', 'idade'],
  ['variável do laço dentro dele', 'var total = 0;\nvar notas = [1, 2];\npara cada nota em notas {\n    total = total + n‸\n}', 'nota'],
  ['declaração múltipla', 'var linhas, colunas = 3, 4;\nescreva(linhas * c‸)', 'colunas'],
  ['a variável não aparece no próprio valor', 'var total = tot‸', null],
  // o nome que a frase pede
  ['o atributo recebe o parâmetro de mesmo nome', 'classe A {\n    numero: inteiro = 0;\n    nome: texto = "";\n    construtor(nome: texto, numero: inteiro) {\n        isto.numero = ‸\n    }\n}', 'numero'],
  ['no construtor falta guardar o outro parâmetro', 'classe A {\n    nome: texto = "";\n    idade: inteiro = 0;\n    construtor(nome: texto, idade: inteiro) {\n        isto.nome = nome;\n        isto.‸\n    }\n}', 'idade'],
  ['o argumento com o nome do parâmetro', 'funcao area(base: real, altura: real): real { retorna base * altura; }\nvar altura = 2.0;\nvar base = 3.0;\nescreva(area(base, ‸));', 'altura'],
  ['a próxima da fila na mesma conta', 'var prova1 = 7.0;\nvar prova2 = 8.0;\nvar prova3 = 9.0;\nvar media = prova1 + ‸', 'prova2'],
  ['o texto ao lado diz qual é', 'var total = 1;\nvar pares = 2;\nvar soma = 3;\nescreva("pares:", ‸);', 'pares'],
  ['a condição pede o mesmo nome', 'var maior = 0;\nvar soma = 0;\nvar v = 5;\nse v > maior {\n    m‸\n}', 'maior'],
  ['a variável que o laço vai somar', 'var soma = 0;\npara i de 1 ate 3 {\n    s‸\n}', 'soma'],
  ['interpolação', 'var nome = "Ana";\nescreva("oi ${n‸}");', 'nome'],
  ['variantes no caso', COR + 'escolha cor {\n    caso ‸\n}', 'Cor.Vermelho', ['Cor.Verde', 'Cor.Azul']],
  ['variante já usada não volta', COR + 'escolha cor {\n    caso Cor.Vermelho: escreva(1);\n    caso ‸\n}', 'Cor.Verde', ['Cor.Azul'], ['Cor.Vermelho']],
  ['variantes pelo nome', COR + 'escolha cor {\n    caso az‸\n}', 'Cor.Azul'],
  ['variante sem o nome da enumeração', COR + 'escolha cor {\n    caso Vermelho: escreva(1);\n    caso ‸\n}', 'Verde', ['Azul'], ['Cor.Verde']],
  ['código dentro de uma função passada', 'var v = [1];\nmapear(v, funcao(x: inteiro) {\n    r‸\n});', 'retorna'],
  ['laço com nome', 'linhas: para i de 1 a‸', 'ate'],
  // membros
  ['membro de resultado de função', CONTA + 'funcao nova(): Conta { retorna novo Conta(); }\nnova().e‸', 'extrato'],
  ['membro de item de vetor', CONTA + 'var cs = [novo Conta()];\ncs[0].d‸', 'depositar'],
  ['privado não aparece fora', CONTA + 'var c = novo Conta();\nc.‸', 'titular', ['depositar', 'extrato'], ['saldo']],
  ['privado aparece dentro', CONTA.replace('retorna "x";', 'isto.s‸'), 'saldo'],
  ['membro de opcional', CONTA + 'var c: Conta? = nulo;\nc.d‸', 'depositar'],
  ['membro de resultado de método da biblioteca', 'leia().dividir(" ").m‸', 'mapear'],
  ['membro de texto entre aspas', '"abc".ma‸', 'maiusculo'],
  ['super na filha', CONTA + 'classe Especial herda Conta {\n    @sobrescreve\n    extrato(): texto { retorna super.‸ }\n}', 'extrato', ['depositar']],
  ['construtor da mãe', 'classe A {\n    construtor(x: inteiro) { }\n}\nclasse B herda A {\n    construtor() {\n        super.‸\n    }\n}', 'construtor'],
  ['construtor do módulo de estruturas', 'importar { Pilha } de estruturas;\nvar p = novo P‸', 'Pilha'],
  ['nomes de um módulo', 'importar { P‸ } de estruturas;', 'Pilha'],
  // programa pela metade
  ['variável com erro na linha de cima', 'var total = 1;\nvar x = \nescreva(t‸', 'total'],
  ['membro com erro na linha de cima', CONTA + 'var c = novo Conta();\nse x > \nc.d‸', 'depositar'],
  ['membro num bloco sem fechar', CONTA + 'funcao f(c: Conta) {\n    se verdadeiro {\n        c.d‸', 'depositar'],
  ['isto numa classe sem fechar', 'classe A {\n    nome: texto = "";\n    f() {\n        isto.n‸', 'nome'],
  ['palavra com a linha de cima pela metade', 'escreva("oi"\nv‸', 'var'],
  // o que vem de outras linguagens
  ['print', 'print‸', 'escreva'],
  ['println', 'printl‸', 'escreva'],
  ['System.out', 'System‸', 'escreva'],
  ['Console.WriteLine', 'Console‸', 'escreva'],
  ['escreval', 'escreval‸', 'escreva'],
  ['input', 'var x = input‸', 'leia'],
  ['else', 'se 1 > 2 {\n} else‸', 'senao'],
  ['def', 'def‸', 'funcao'],
  ['return', 'funcao f(): inteiro {\n    ret‸\n}', 'retorna'],
  ['while', 'while‸', 'enquanto'],
  ['for', 'for‸', 'para de ate'],
  ['foreach', 'foreach‸', 'para cada'],
  ['switch', 'switch‸', 'escolha'],
  ['break no laço', 'enquanto verdadeiro {\n    break‸\n}', 'sustar'],
  ['true', 'var x = true‸', 'verdadeiro'],
  ['None', 'var x: texto? = None‸', 'nulo'],
  ['this', CONTA.replace('retorna "x";', 'this‸'), 'isto'],
  ['string', 'var x: string‸', 'texto'],
  ['bool', 'var x: bool‸', 'logico'],
  ['len', 'var x = len‸', 'tamanho'],
  ['append', 'var v = [1];\nv.append‸', 'adicionar'],
  ['length', 'var v = [1];\nescreva(v.len‸)', 'tamanho'],
  ['print que o programa declara', 'funcao print(x: texto) { }\nprint‸', 'print', [], ['escreva']],
  // nível
  ['classe não vem primeiro em algoritmos1', '#nivel algoritmos1\ncl‸', 'clonar'],
  ['novo não vem primeiro em algoritmos1', '#nivel algoritmos1\nvar nota = 7;\nvar x = n‸', 'nota'],
  ['dividir não vem primeiro em algoritmos1', '#nivel algoritmos1\nvar t = "a";\nt.‸', 'tamanho', ['maiusculo'], ['dividir', 'mapear']],
  // onde a lista não abre
  ['nome de variável', 'var no‸', null],
  ['nome de parâmetro', 'funcao f(no‸', null],
  ['nome depois da vírgula', 'var a, no‸', null],
  ['texto', 'escreva("no‸")', null],
  ['comentário', '// no‸', null],
  ['número', 'var x = 1e‸', null],
  ['nome do erro no pegue', 'tente {\n} pegue (e‸', null],
];

async function situacoes() {
  let ruins = 0;
  for (const [nomeDela, programa, primeira, juntas = [], fora = []] of SITUACOES) {
    const pos = programa.indexOf('‸');
    nome = `m${++vez % 2}.gandr`;
    const comLetra = /[\p{L}_]$/u.test(programa.slice(0, pos));
    const r = await completarSemantico(contexto(programa.replace('‸', ''), pos, !comLetra));
    const v = (r?.options ?? []).map((o) => o.label);
    const oito = v.slice(0, 8);
    const certa = primeira === null ? !v.length : v[0] === primeira || new RegExp('^' + primeira.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '[ (]').test(v[0] ?? '');
    if (certa && juntas.every((x) => oito.includes(x)) && !fora.some((x) => oito.includes(x))) continue;
    ruins++;
    console.log(`FALHOU: ${nomeDela}\n  esperava ${primeira ?? 'nenhuma lista'}${juntas.length ? ` com ${juntas.join(', ')}` : ''}${fora.length ? ` sem ${fora.join(', ')}` : ''}; veio ${oito.join(', ') || 'nada'}`);
  }
  console.log(`${SITUACOES.length - ruins} de ${SITUACOES.length} situações de sugestão certas`);
  return ruins;
}

// ----- o que a lista ensina ------------------------------------------------------------------------------

/** Todo exemplo compila, cabe numa linha e segue o jeito de escrever do Gandr. */
function ensinos() {
  const { ENSINO, ENSINO_MEMBROS, DE_FORA, MEMBROS_DE_FORA } = M.exports.ensino;
  let ruins = 0;
  const falhou = (t) => (ruins++, console.log('FALHOU: ' + t));
  const exemplos = [...Object.entries(ENSINO), ...Object.entries(ENSINO_MEMBROS)];
  for (const [n, { uso, exemplo }] of exemplos) {
    const erro = g.verificar(exemplo).find((d) => d.severidade === 'erro');
    if (erro) falhou(`o exemplo de ${n} não compila: ${erro.mensagem}\n  ${exemplo}`);
    if (exemplo.includes('\n') || exemplo.length > 110) falhou(`o exemplo de ${n} passa de uma linha`);
    if (!/^[A-ZÀ-Ú].*\.$/.test(uso) || uso.length > 90) falhou(`a frase de ${n}: ${uso}`);
    if (/[\u2013\u2014\u00b7]|\p{Extended_Pictographic}/u.test(uso + exemplo)) falhou(`sinal que não se usa nos textos, em ${n}`);
  }
  const rotulos = new Set([...M.exports.OPCOES_FIXAS, ...M.exports.TRECHOS].map((c) => c.label));
  const membros = new Set(exemplos.length ? [...lspItens('var v = [1];\nv.'), ...lspItens('var t = "";\nt.'), ...lspItens('var d = {"a": 1};\nd.'), ...lspItens('leia.'), ...lspItens('aleatorio.')] : []);
  for (const [de, , para] of DE_FORA) if (!rotulos.has(para)) falhou(`${de} leva a ${para}, que não está na lista`);
  for (const [de, , para] of MEMBROS_DE_FORA) if (!membros.has(para)) falhou(`${de} leva a ${para}, que não é um membro`);
  console.log(`${exemplos.length} exemplos e ${DE_FORA.length + MEMBROS_DE_FORA.length} palavras de outras linguagens conferidos`);
  return ruins;
}

/** Os rótulos que o servidor dá no fim do texto. */
function lspItens(texto) {
  const linhas = texto.split('\n');
  nome = `m${++vez % 2}.gandr`;
  const r = lsp(texto + '\n', 'textDocument/completion', { position: { line: linhas.length - 1, character: linhas.at(-1).length } });
  return (r?.items ?? []).map((i) => i.label);
}

// ----- limites do CI -------------------------------------------------------------------------------------

/** Em cada situação, o mínimo (em %) na amostra fixa. Subir quando a sugestão melhorar. */
const LIMITES = {
  completo: { primeira: [85, 94, 96], cinco: 97, ausente: 2, teclas: 60, nomes: [34, 82] },
  cortado: { primeira: [84, 93, 95], cinco: 96, ausente: 3, teclas: 59, nomes: [34, 81] },
  'com erro': { primeira: [82, 92, 95], cinco: 95, ausente: 4, teclas: 58, nomes: [32, 80] },
};

function limites(res) {
  let ruins = 0;
  const falhou = (t) => (ruins++, console.log('FALHOU: ' + t));
  const p = (a, b) => (100 * a) / b;
  for (const [s, l] of Object.entries(LIMITES)) {
    const t = res[s].total;
    l.primeira.forEach((x, k) => p(t.um[k + 1], t.n) < x && falhou(`${s}: a palavra certa em primeiro com ${k + 1} letra(s) em ${pct(t.um[k + 1], t.n).trim()}%, e o mínimo é ${x}%`));
    // os nomes que o próprio programa criou, sem nada digitado e com uma letra
    const d = res[s].porDono['nomes do programa'];
    l.nomes.forEach((x, k) => p(d.um[k], d.n) < x && falhou(`${s}: o nome do programa em primeiro com ${k} letra(s) em ${pct(d.um[k], d.n).trim()}%, e o mínimo é ${x}%`));
    if (p(t.cinco[1], t.n) < l.cinco) falhou(`${s}: entre as cinco com 1 letra em ${pct(t.cinco[1], t.n).trim()}%, e o mínimo é ${l.cinco}%`);
    if (p(t.falta[1], t.n) > l.ausente) falhou(`${s}: ausente em ${pct(t.falta[1], t.n).trim()}%, e o máximo é ${l.ausente}%`);
    if (p(t.letras - t.teclas, t.letras) < l.teclas) falhou(`${s}: teclas economizadas em ${pct(t.letras - t.teclas, t.letras).trim()}%, e o mínimo é ${l.teclas}%`);
    if (p(t.trocas, t.n) > 1) falhou(`${s}: o Enter troca a palavra já escrita em ${pct(t.trocas, t.n).trim()}%`);
  }
  for (const c of ['texto', 'comentário', 'número']) if (res.toa[c].abriu) falhou(`a lista abriu em ${c}`);
  if (p(res.toa['nome novo'].abriu, res.toa['nome novo'].n) > 6) falhou(`a lista abriu em nome novo ${res.toa['nome novo'].abriu} vezes de ${res.toa['nome novo'].n}`);
  return ruins;
}

// ----- tempo ------------------------------------------------------------------------------------------

function arquivoDe(linhas) {
  const bloco = (k) => `classe Conta${k} {
    saldo: real = 0.0;
    titular: texto;
    construtor(titular: texto) {
        isto.titular = titular;
    }
    depositar(valor: real): real {
        se valor > 0 {
            isto.saldo = isto.saldo + valor;
        }
        retorna isto.saldo;
    }
}
funcao somar${k}(valores: inteiro[]): inteiro {
    var total = 0;
    para cada v em valores {
        total = total + v;
    }
    retorna total;
}
var conta${k} = novo Conta${k}("ana");
escreva(conta${k}.depositar(10.0), somar${k}([1, 2, 3]));
`;
  let t = '';
  for (let k = 0; t.split('\n').length < linhas; k++) t += bloco(k);
  return t;
}

async function tempo() {
  const res = {};
  for (const linhas of String(opcao('linhas', '1000,13000')).split(',').map(Number)) {
    const base = arquivoDe(linhas);
    const fim = base.indexOf('escreva(', base.length / 2);
    for (const [situacao, digitado] of [['nome', 'con'], ['membro', 'conta3.de'], ['instrução', 'esc']]) {
      const ms = [];
      const vezes = linhas > 5000 ? 15 : 45;
      // as primeiras voltas são para o motor aquecer
      for (let k = -8; k < vezes; k++) {
        const antes = base.slice(0, fim) + `var z${k + 8} = 1;\n` + digitado;
        const cx = contexto(antes + '\n' + base.slice(fim), antes.length, false);
        const t0 = performance.now();
        await completarSemantico(cx);
        if (k >= 0) ms.push(performance.now() - t0);
      }
      ms.sort((a, b) => a - b);
      const meio = ms[ms.length >> 1];
      res[`${linhas} ${situacao}`] = meio;
      console.log(`${String(linhas).padStart(6)} linhas, ${situacao.padEnd(10)} ${meio.toFixed(1)} ms (mediana de ${vezes})`);
    }
  }
  return res;
}

// ----- rodar ------------------------------------------------------------------------------------------

const inicio = Date.now();
const saida = {};
let ruins = 0;
if (!opcao('tempo', false)) {
  if (!antiga) ruins += (await situacoes()) + ensinos();
  if (!opcao('situacoes', false)) {
    saida.medida = await medir();
    if (CONFERE && !antiga) ruins += limites(saida.medida);
  }
}
if (opcao('tempo', false) || opcao('json', false)) {
  nome = 'grande.gandr';
  saida.tempo = await tempo();
}
if (typeof opcao('json', false) === 'string') writeFileSync(opcao('json'), JSON.stringify(saida, null, 1));
console.log(`em ${((Date.now() - inicio) / 1000).toFixed(0)} s`);
if (ruins) process.exit(1);
