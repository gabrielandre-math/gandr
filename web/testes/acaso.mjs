// Teclas ao acaso no editor, a partir de programas inteiros ou pela metade, com as regras
// que nunca podem falhar conferidas depois de cada uma:
//
//   - a tecla só mexe onde o cursor está: nada some, dobra ou muda longe dele;
//   - a letra digitada aparece logo antes do cursor;
//   - Tab, Shift+Tab e mover linhas não mudam uma letra do código;
//   - desfazer volta a um texto que já esteve na tela, e refazer devolve o de antes;
//   - aceitar uma sugestão troca só a palavra do cursor, e desfazer uma vez devolve a palavra;
//   - nenhuma tecla dá erro.
//
//   node web/testes/acaso.mjs [rodadas] [semente]        SO=n repete só a rodada n
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { montar, web } from './editor-de-teste.mjs';

const rodadas = Number(process.argv[2] || 400);
const semente = Number(process.argv[3] || 1);
const { T, v, w, tecla, espera } = await montar({ servidor: !process.env.SO });
let quebrou = null;
w.console.error = (...a) => (quebrou = a.map((x) => x?.stack || String(x)).join(' ').slice(0, 600));
w.addEventListener('error', (e) => (quebrou = String(e.error?.stack || e.message).slice(0, 600)));

const pasta = join(web, 'testes', 'digitar');
const programas = readdirSync(pasta).filter((f) => f.endsWith('.gandr')).map((f) => readFileSync(join(pasta, f), 'utf8'));

/** Um sorteio que se repete com a mesma semente. */
function sorteador(n) {
  let a = n * 2654435761;
  return (max) => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) % max;
  };
}

const LETRAS = [...'abeio x1 5', ...'(){}[]"\'`;:.,=+-*/<>?!$#\\ ', ...'(){};" ', 'ã', 'é'];
const PEDACOS = ['se a {', 'senao', 'fimse', 'para i de 1 ate 3 {', 'retorna ', '${', '/*', '*/', '//', '"""', '=> ', 'caso 1:', 'escreva("oi");', '.mapear('];
const COLAR = ['x', 'a + b', 'se a {\nb();\n}', '    c();\n        d();\n', '\n', '"texto"', '/* a\nb */', '1,\n2,'];
const MOVER = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'];
const FECHO = { '(': ')', '[': ']', '{': '}', '"': '"', "'": "'", '`': '`' };

const semBranco = (t) => t.replace(/\s+/g, '');
const mostrar = (t, a, b = a) => JSON.stringify(a === b ? `${t.slice(0, a)}‸${t.slice(a)}` : `${t.slice(0, a)}‸${t.slice(a, b)}‸${t.slice(b)}`);

/** O que mudou de `a` para `b`: o começo igual, o que saiu e o que entrou. */
function diferenca(a, b) {
  let i = 0;
  while (i < a.length && i < b.length && a[i] === b[i]) i++;
  let j = 0;
  while (j < a.length - i && j < b.length - i && a[a.length - 1 - j] === b[b.length - 1 - j]) j++;
  return { em: i, saiu: a.slice(i, a.length - j), entrou: b.slice(i, b.length - j) };
}

/** Regras de uma tecla que escreve ou apaga com um cursor só; devolve o que falhou. */
function conferir(k, a, b, sel, depois) {
  const antesDoCursor = semBranco(a.slice(0, sel.from));
  const depoisDoCursor = semBranco(a.slice(sel.to));
  const na = antesDoCursor;
  const agora = semBranco(b.slice(0, depois.head));
  const resto = semBranco(b.slice(depois.head));
  const d = diferenca(a, b);
  const linhas = (t) => t.split('\n').length - 1;
  if (k.length === 1) {
    if (b[depois.head - 1] !== k && !(sel.from !== sel.to && FECHO[k])) return 'a letra não ficou antes do cursor';
    if (sel.from !== sel.to) return FECHO[k] ? null : agora === na + k.trim() && resto === depoisDoCursor ? null : 'trocar a seleção mudou outra coisa';
    const entrou = agora === na + k.trim() && (resto === depoisDoCursor || resto === (FECHO[k] ?? '') + depoisDoCursor || (/["']/.test(k) && resto === k + k + k + depoisDoCursor));
    const porCima = semBranco(a) === semBranco(b) && agora.length > na.length;
    const ponto = k === ';' && agora.length > na.length && semBranco(b).length === semBranco(a).length + 1 && semBranco(b).replaceAll(';', '') === semBranco(a).replaceAll(';', '');
    const fimDeComentario = k === '/' && na.endsWith('*');
    if (!entrou && !porCima && !ponto && !fimDeComentario) return 'mudou mais do que a letra';
    if (linhas(b) > linhas(a)) return 'uma letra abriu uma linha';
    if (linhas(b) < linhas(a) && !porCima && !fimDeComentario) return 'uma letra juntou linhas';
    return null;
  }
  if (sel.from !== sel.to && !/Tab/.test(k)) return agora === na && resto === depoisDoCursor ? null : `${k} com seleção mudou outra coisa`;
  if (k === 'Enter') {
    if (linhas(b) - linhas(a) < 1 || linhas(b) - linhas(a) > 2) return 'Enter não abriu uma linha';
    if (!b.slice(0, depois.head).split('\n').pop().match(/^\s*(?:\/\/\/? |\* |["'])?$/)) return 'Enter deixou o cursor longe do começo da linha';
    if (semBranco(a) !== semBranco(b) && !/^(?:\/\/\/?|\*\/?|\*\*\/|(["'])\+\1)$/.test(semBranco(d.entrou)) && !/^["']?\+["']?|^["'] \+/.test(d.entrou.trim())) return 'Enter mudou o código';
    return null;
  }
  if (k === 'Tab' || k === 'Shift-Tab') return semBranco(a) !== semBranco(b) ? `${k} mudou o código` : linhas(a) !== linhas(b) ? `${k} mudou as linhas` : null;
  const menos = semBranco(a).length - semBranco(b).length;
  const lado = a.length - b.length;
  const apagou = (x, y) => b === a.slice(0, sel.from - x) + a.slice(sel.from + y);
  if (!apagou(lado, 0) && !apagou(0, lado) && !apagou(1, 1)) return `${k} apagou longe do cursor`;
  if (menos > 2 || d.saiu.length > 4 && menos) return `${k} apagou demais`;
  if (menos === 2 && !/^(?:\(\)|\[\]|\{\}|""|''|``)$/.test(d.saiu)) return `${k} apagou duas letras`;
  if (linhas(a) - linhas(b) > 1) return `${k} juntou mais de uma linha`;
  return null;
}

let falhas = 0;
let teclasDadas = 0;
let maisLenta = 0;
const tipos = new Map();
for (let r = 0; r < rodadas; r++) {
  if (process.env.SO && Number(process.env.SO) !== r) continue;
  const sorte = sorteador(semente * 100003 + r);
  const um = (l) => l[sorte(l.length)];
  let inicial = um(programas);
  if (sorte(3) === 0) inicial = inicial.slice(0, sorte(inicial.length));
  T.trocarEstado(T.novoEstado(inicial));
  v.dispatch({ selection: { anchor: sorte(inicial.length + 1) } });
  const vistos = new Set([inicial]);
  const passos = [];
  const falhou = (porque, a, sel, k) => {
    falhas++;
    const n = (tipos.get(porque) || 0) + 1;
    tipos.set(porque, n);
    if (n > 3) return;
    const l = Math.max(0, sel.from - 60);
    console.log(`FALHOU (rodada ${r}, tecla ${passos.length}): ${porque}: ${k}\n  antes:  ${mostrar(a.slice(l, sel.to + 60), sel.from - l, sel.to - l)}\n  depois: ${mostrar(v.state.doc.toString().slice(l, v.state.selection.main.head + 60), Math.max(0, v.state.selection.main.head - l))}`);
  };
  for (let n = 0; n < 60; n++) {
    T.closeCompletion(v);
    const a = v.state.doc.toString();
    const sel = v.state.selection.main;
    const varios = v.state.selection.ranges.length > 1;
    const que = sorte(100);
    let k;
    quebrou = null;
    const t0 = performance.now();
    try {
      if (que < 40) tecla((k = um(LETRAS)));
      else if (que < 45) {
        k = um(PEDACOS);
        for (const c of k) {
          const x = v.state.doc.toString();
          const s = v.state.selection.main;
          tecla(c);
          vistos.add(v.state.doc.toString());
          const erro = !varios && conferir(c, x, v.state.doc.toString(), s, v.state.selection.main);
          if (erro) falhou(erro, x, s, c);
        }
        k = null;
      } else if (que < 53) tecla((k = 'Enter'));
      else if (que < 59) tecla((k = 'Tab'));
      else if (que < 62) {
        tecla('Tab', { shiftKey: true });
        k = 'Shift-Tab';
      } else if (que < 69) tecla((k = 'Backspace'));
      else if (que < 72) tecla((k = 'Delete'));
      else if (que < 78) tecla(um(MOVER));
      else if (que < 81) tecla(um(MOVER), { shiftKey: true });
      else if (que < 83) v.dispatch({ selection: { anchor: sorte(a.length + 1) } });
      else if (que < 85) v.dispatch({ selection: { anchor: sorte(a.length + 1), head: sorte(a.length + 1) } });
      else if (que < 86) tecla('ArrowDown', { ctrlKey: true, altKey: true });
      else if (que < 87) tecla('Escape');
      else if (que < 89) {
        const t = um(COLAR);
        v.dispatch({ ...v.state.replaceSelection(T.limparColado(t)), userEvent: 'input.paste' });
        if (!varios && semBranco(v.state.doc.toString()) !== semBranco(a.slice(0, sel.from) + t + a.slice(sel.to))) falhou('colar mudou outra coisa', a, sel, t);
      } else if (que < 91) {
        tecla(um(['ArrowUp', 'ArrowDown']), { altKey: true });
        const ordem = (t) => [...semBranco(t)].sort().join('');
        if (ordem(a) !== ordem(v.state.doc.toString())) falhou('mover a linha mudou o código', a, sel, 'Alt+seta');
      } else if (que < 92) tecla('ArrowDown', { altKey: true, shiftKey: true });
      else if (que < 94) {
        tecla('/', { ctrlKey: true });
        const limpo = (t) => semBranco(t).replaceAll('//', '');
        if (limpo(a) !== limpo(v.state.doc.toString())) falhou('comentar mudou o código', a, sel, 'Ctrl+/');
      } else {
        T.undo(v);
        const voltou = v.state.doc.toString();
        // o `;` que pulou para o fim da instrução volta primeiro para onde foi digitado
        if (!vistos.has(voltou) && diferenca(voltou, a).saiu !== ';' && !/^;[)\]]+$/.test(diferenca(voltou, a).saiu)) falhou('desfazer parou num texto que nunca apareceu', a, sel, 'Ctrl+Z');
        if (voltou !== a) {
          T.redo(v);
          if (v.state.doc.toString() !== a) falhou('refazer não devolveu o texto', a, sel, 'Ctrl+Y');
          if (sorte(2)) T.undo(v);
        }
      }
    } catch (e) {
      falhou(`erro: ${String(e?.stack || e).slice(0, 300)}`, a, sel, k);
    }
    maisLenta = Math.max(maisLenta, performance.now() - t0);
    teclasDadas++;
    const b = v.state.doc.toString();
    const s = v.state.selection.main;
    passos.push(k ?? '');
    vistos.add(b);
    if (quebrou) falhou(`erro no editor: ${quebrou}`, a, sel, `${k} (${que})`);
    if (k && !varios) {
      const erro = conferir(k, a, b, sel, s);
      if (erro) falhou(erro, a, sel, k);
    }
    if (process.env.SO && process.env.VER) console.log(n, que, k, mostrar(b, s.from, s.to));
  }
  // desfazer tudo devolve o programa do começo; refazer tudo, o do fim
  const fim = v.state.doc.toString();
  const s = v.state.selection.main;
  let voltas = 0;
  while (voltas < 500 && T.undo(v)) voltas++;
  if (v.state.doc.toString() !== inicial) falhou('desfazer tudo não voltou ao começo', fim, s, 'Ctrl+Z');
  // o que já estava desfeito no fim também volta, então basta passar por ele
  while (v.state.doc.toString() !== fim && T.redo(v));
  if (v.state.doc.toString() !== fim) falhou('refazer tudo não voltou ao fim', fim, s, 'Ctrl+Y');
}
// sugestões: em lugares sorteados, com uma a três letras e uma opção qualquer da lista
let aceitas = 0;
for (let r = 0; r < Math.min(rodadas, 120) && !process.env.SO; r++) {
  const sorte = sorteador(semente * 7 + r);
  const linhas = programas[sorte(programas.length)].split('\n');
  const n = 1 + sorte(linhas.length);
  const recuo = /^ */.exec(linhas[n - 1])[0];
  const palavra = ['es', 'se', 'par', 'x', 'no', 'ret', 'cla', 'v', 'fu', 'to', 'le', 'ma', 'c'][sorte(13)];
  linhas.splice(n, 0, recuo);
  T.trocarEstado(T.novoEstado(linhas.join('\n')));
  const pos = linhas.slice(0, n + 1).join('\n').length;
  v.dispatch({ selection: { anchor: pos } });
  for (const c of palavra) tecla(c);
  await espera(140);
  if (T.completionStatus(v.state) !== 'active') continue;
  const a = v.state.doc.toString();
  const opcao = sorte(Math.min(8, T.currentCompletions(v.state).length));
  for (let k = 0; k < opcao; k++) tecla('ArrowDown');
  const nome = T.currentCompletions(v.state)[opcao].label;
  tecla('Tab');
  const b = v.state.doc.toString();
  if (b === a) continue;
  aceitas++;
  const queixa = (t) => (falhas++, tipos.set(t, (tipos.get(t) || 0) + 1), console.log(`FALHOU (sugestão ${r}, ${palavra} -> ${nome}): ${t}\n  antes:  ${mostrar(a.slice(pos - 40, pos + 40), 40 + palavra.length)}\n  depois: ${JSON.stringify(b.slice(pos - 40, pos + 80))}`));
  if (!b.includes(a.slice(0, pos)) || !b.endsWith(a.slice(pos + palavra.length))) queixa('a sugestão mexeu fora da palavra');
  T.undo(v);
  if (v.state.doc.toString() !== a) queixa('desfazer a sugestão não devolveu a palavra');
}

for (const [t, n] of [...tipos].sort((a, b) => b[1] - a[1])) console.log(`${n} vezes: ${t.split('\n')[0].slice(0, 160)}`);
console.log(`${teclasDadas} teclas em ${rodadas} rodadas e ${aceitas} sugestões aceitas: ${falhas} surpresas; a mais lenta levou ${maisLenta.toFixed(0)} ms`);
process.exit(falhas ? 1 : 0);
