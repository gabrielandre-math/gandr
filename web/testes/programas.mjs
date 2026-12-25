// Digita programas inteiros no editor, tecla por tecla, e confere que o texto sai igual ao
// do formatador do Gandr sem nenhuma tecla gasta com espaço: nem Tab, nem apagar recuo.
// Os programas são os de exemplos/ e exercicios/, mais os de web/testes/digitar/.
//
//   node web/testes/programas.mjs [pasta ou arquivo...]      (sem servidor de linguagem)
//   TAB=1    aperta Tab depois de cada Enter, por hábito: também não pode estragar nada
//   MEIO=n   em vez do programa inteiro, apaga n trechos dele, um por vez, e escreve de novo
//   LISTA=1  com o servidor, esperando a lista de sugestões abrir em cada palavra: sem Esc, ela não
//            pode trocar nada do que a pessoa escreveu
//   RAPIDO=0 cada letra é uma tecla (sem isso, o miolo das palavras entra de uma vez)
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { montar, raiz } from './editor-de-teste.mjs';

const lista = !!process.env.LISTA;
let abertas = 0;
const esperarLista = async () => {
  await espera(130);
  if (T.completionStatus(v.state) === 'active') abertas++;
};
const { T, v, tecla, espera } = await montar({ servidor: lista });
const args = process.argv.slice(2);
const mostrar = Number(process.env.MOSTRAR || 12);

function arquivos(p) {
  if (statSync(p).isDirectory()) return readdirSync(p).sort().flatMap((f) => arquivos(join(p, f)));
  return p.endsWith('.gandr') ? [p] : [];
}

const rapido = process.env.RAPIDO !== '0';
const escrever = (t) => v.dispatch({ ...v.state.replaceSelection(t), userEvent: 'input.type' });

/** Digita o programa, ou só as linhas de `de` a `ate` no meio dele, e devolve o que saiu errado. */
async function digitar(programa, de = 0, ate = Infinity) {
  const linhas = programa.replace(/\n+$/, '').split('\n');
  T.trocarEstado(T.novoEstado(de ? [...linhas.slice(0, de), ...linhas.slice(ate + 1)].join('\n') : ''));
  if (de) v.dispatch({ selection: { anchor: v.state.doc.line(de).to } });
  const erros = [];
  let extras = 0;
  let emTres = false;
  for (const [k, linha] of linhas.entries()) {
    // os espaços de um texto de três aspas são escolha de quem escreve, não recuo
    const livre = emTres;
    if (linha.split('"""').length % 2 === 0) emTres = !emTres;
    if (k < de || k > ate) continue;
    if (k) tecla('Enter');
    const conteudo = linha.trimStart();
    const esperado = linha.length - conteudo.length;
    if (!conteudo) continue;
    if (k && process.env.TAB && esperado && !/^\*/.test(conteudo) && !/\*\/$/.test(conteudo)) tecla('Tab');
    const pos = v.state.selection.main.head;
    const antes = v.state.doc.lineAt(pos).text.slice(0, pos - v.state.doc.lineAt(pos).from).trimStart();
    // o editor já pôs `* ` ou `// `: a pessoa vê e continua dali
    const resto = antes && conteudo.startsWith(antes.trimEnd()) ? conteudo.slice(antes.trimEnd().length).replace(/^ /, antes.endsWith(' ') ? '' : ' ') : conteudo;
    // letra por letra; depois da primeira palavra, um trecho só de letras entra de uma vez (RAPIDO=0 desliga)
    const [inicio, fim] = rapido ? [/^\s*(?:\??\.)?[\p{L}\p{N}_]*[^]?/u.exec(resto)?.[0] ?? '', ''] : [resto, ''];
    for (const c of inicio) tecla(c);
    if (lista && /^\p{L}+$/u.test(inicio)) await esperarLista();
    for (const m of (resto.slice(inicio.length) + fim).matchAll(lista ? /[\p{L}\p{N}_]{2,}|[\s\S]/gu : /[\p{L}\p{N}_ ]{2,}|[\s\S]/gu)) {
      if (m[0].length === 1) tecla(m[0]);
      else {
        // a última letra é uma tecla de verdade: é ela que abre a lista
        escrever(m[0].slice(0, -1));
        tecla(m[0].slice(-1));
        if (lista && /\p{L}$/u.test(m[0])) await esperarLista();
      }
    }
    const l = v.state.doc.lineAt(v.state.selection.main.head);
    const recuo = l.text.length - l.text.trimStart().length;
    if (recuo !== esperado && livre) v.dispatch({ changes: { from: l.from, to: l.from + recuo, insert: ' '.repeat(esperado) } });
    else if (recuo !== esperado) {
      const n = Math.ceil(Math.abs(recuo - esperado) / 4);
      extras += n;
      erros.push({ linha: k + 1, recuo, esperado, texto: linha.trim().slice(0, 70), anterior: linhas[k - 1]?.trim().slice(0, 60) });
      v.dispatch({ changes: { from: l.from, to: l.from + recuo, insert: ' '.repeat(esperado) } });
    }
  }
  const saiu = v.state.doc.toString().replace(/[ \t]+$/gm, '').replace(/\n+$/, '');
  return { erros, extras, igual: saiu === linhas.join('\n'), saiu, linhas: linhas.length };
}

/** Trechos de linhas inteiras, com os pares fechados dentro deles, apagados e escritos de novo. */
async function* noMeio(t, n) {
  const linhas = t.replace(/\n+$/, '').split('\n');
  const recuo = (k) => /^ */.exec(linhas[k])[0].length;
  let sorte = linhas.length * 7919;
  for (let i = 0; i < 48 && n > 0; i++) {
    sorte = (sorte * 1103515 + 12345) % 2147483648;
    const de = 1 + ((sorte >> 8) % Math.max(1, linhas.length - 1));
    let ate = de;
    if (!linhas[de]?.trim() || !linhas[de - 1].trim()) continue;
    // até a linha que volta ao recuo da primeira, com o fecho dela
    while (ate + 1 < linhas.length && (recuo(ate + 1) > recuo(de) || (recuo(ate + 1) === recuo(de) && /^\s*(?:[}\])]|fim|senao|ate )/.test(linhas[ate + 1])))) ate++;
    const trecho = linhas.slice(de, ate + 1).join('\n');
    if (/^\s*(?:[}\])]|fim|senao|ate |outrocaso|\*)/.test(linhas[de]) || /"""|\/\*/.test(t) || trecho.split(/[({[]/).length !== trecho.split(/[)}\]]/).length) continue;
    n--;
    yield { ...(await digitar(t, de, ate)), linhas: ate - de + 1 };
  }
}

/** Escritos de propósito fora da forma do formatador. */
const FORA_DA_FORMA = /poo\/banco\.gandr$|\/respostas\//;

let programas = 0;
let linhas = 0;
let extras = 0;
let diferentes = 0;
const todos = [];
for (const f of (args.length ? args : ['exemplos', 'exercicios', 'web/testes/digitar'].map((p) => join(raiz, p))).flatMap(arquivos)) {
  const t = readFileSync(f, 'utf8').replace(/\r\n/g, '\n');
  if (FORA_DA_FORMA.test(f)) continue;
  for await (const r of process.env.MEIO ? noMeio(t, Number(process.env.MEIO)) : [await digitar(t)]) {
    programas++;
    linhas += r.linhas;
    extras += r.extras;
    for (const e of r.erros) todos.push({ f, ...e });
    if (!r.igual) {
      diferentes++;
      const a = r.saiu.split('\n');
      const b = t.replace(/\n+$/, '').split('\n');
      const i = b.findIndex((l, k) => l !== a[k]);
      if (diferentes <= mostrar) console.log(`TEXTO DIFERENTE ${f}:${i + 1}\n  saiu:     ${JSON.stringify(a[i])}\n  esperado: ${JSON.stringify(b[i])}${i < 0 ? `\n  sobrou: ${JSON.stringify(a.slice(b.length).join('\n').slice(0, 80))}` : ''}`);
    }
  }
}
for (const e of todos.slice(0, mostrar)) console.log(`RECUO ${e.f}:${e.linha} ficou ${e.recuo}, certo ${e.esperado}: ${e.texto}   (depois de: ${e.anterior})`);
console.log(`${programas} programas, ${linhas} linhas: ${extras} teclas a mais com espaço, em ${todos.length} linhas; ${diferentes} programas com texto diferente${lista ? `; a lista abriu ${abertas} vezes` : ''}`);
process.exit(extras || diferentes ? 1 : 0);
