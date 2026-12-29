#!/usr/bin/env node
// O que a cena mostra é o que o programa gravou: em todo passo de todo programa do catálogo,
// cada nome em cima de uma estrutura é o de quem guarda aquela referência, e cada valor de
// variável, campo e casa é o da memória daquele passo. E o que a frase diz também: os números e os
// nomes de cada pergunta e de cada conta são os da memória, a conta fecha, e a resposta é a da condição.
//   sh web/montar.sh && node web/testes/verdade.mjs [familia ou pedaço do nome]
//   --quais=titulo    todos os programas com esse defeito (ou --quais=todas)
//   --todos           todos os momentos, também na cena arrumada (sem isso, até 90 de cada programa)
// A cena arrumada é conferida nas duas telas, pelo lugar final de cada peça: um nome vale para a casa,
// o nó ou o cartão de que ele está mais perto, e uma nota vale para o nó dela.
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { availableParallelism, tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads';

const web = join(import.meta.dirname, '..');
const catalogo = join(import.meta.dirname, 'catalogo');
const MOMENTOS = 90;
const REGRAS = {
  titulo: 'o nome de uma estrutura é o de quem a guarda',
  aponta: 'um nome em cima de um nó aponta para onde a variável aponta',
  indice: 'um índice está na posição que a variável vale',
  variavel: 'a caixa de uma variável mostra o valor dela',
  campo: 'o campo de um cartão mostra o valor dele',
  casa: 'cada casa mostra o valor guardado nela',
  seta: 'uma seta existe na memória',
  lugar: 'cada nome está desenhado junto da casa, do nó ou do cartão que a memória diz',
  nota: 'o que está escrito junto de um nó é o valor daquele nó agora',
  vertice: 'o vértice de uma lista de ligações continua na cena enquanto ela existe',
  posicao: 'o número de posição de um nó é a posição dele agora',
  estado: 'depois do último momento de uma linha, a memória é a de depois dela',
  cedo: 'o valor novo só aparece no momento em que é guardado',
  veio: 'um valor é o de antes ou o de depois da linha',
  resposta: 'a resposta de uma pergunta da frase é a dos números dela',
  condicao: 'o que a frase diz que o programa faz depois é o que a condição decidiu',
  soma: 'a conta da frase fecha',
  operando: 'cada lado de uma conta ou pergunta é o valor que aquele nome tem na cena',
  mudou: 'o valor que a frase diz que uma variável tinha ou passou a ter é o da memória',
  devolve: 'o valor que a frase diz que voltou é o que a função devolveu',
  colecao: 'o item que a frase diz que entrou ou saiu entrou ou saiu daquela coleção',
  linha: 'uma mudança aparece na linha que a fez',
  escrita: 'a frase está inteira e concorda com o número',
};

if (isMainThread) {
  const opcao = (n) => process.argv.find((a) => a.startsWith(`--${n}=`))?.split('=')[1];
  const quais = process.argv.slice(2).filter((a) => !a.startsWith('--'));
  const pasta = mkdtempSync(join(tmpdir(), 'verdade-'));
  const motor = join(pasta, 'motor.mjs');
  await createRequire(join(web, 'ui/package.json'))('esbuild').build({
    stdin: { contents: ['acontecimentos', 'arranjo', 'cena', 'gravar', 'letras', 'rastro'].map((n) => `export * from './${n}';`).join(''), resolveDir: join(web, 'ui/src/imersivo'), loader: 'ts' },
    bundle: true, format: 'esm', outfile: motor, logLevel: 'error',
  });
  const fila = readdirSync(catalogo).flatMap((d) => readdirSync(join(catalogo, d)).filter((f) => f.endsWith('.gandr')).map((f) => `${d}/${f.slice(0, -6)}`)).filter((p) => !quais.length || quais.some((q) => p.includes(q)));
  const total = fila.length;
  const dos = [];
  await Promise.all(Array.from({ length: Math.min(4, availableParallelism(), total) }, () => new Promise((ok, erro) => {
    const w = new Worker(import.meta.filename, { workerData: { motor, tudo: process.argv.includes('--todos') } });
    const proximo = () => (fila.length ? w.postMessage(fila.shift()) : w.terminate().then(ok));
    w.on('error', erro).on('message', (r) => {
      if (r) dos.push(r);
      proximo();
    });
  })));
  rmSync(pasta, { recursive: true, force: true });
  dos.sort((a, b) => a.p.localeCompare(b.p));
  let ruins = 0;
  for (const r of dos) if (r.erro) ruins++, console.error(`FALHOU ${r.p}: ${r.erro}`);
  for (const [regra, diz] of Object.entries(REGRAS)) {
    const com = dos.filter((r) => r.falhas?.[regra]);
    if (!com.length) continue;
    ruins += com.length;
    console.error(`FALHOU ${diz}: ${com.length} programas, ${com.reduce((s, r) => s + r.falhas[regra][0], 0)} momentos`);
    for (const r of com.slice(0, [regra, 'todas'].includes(opcao('quais')) ? Infinity : 5)) console.error(`   ${r.p}: ${r.falhas[regra][0]}x, ${r.falhas[regra][1]}`);
  }
  console.log(`${total} programas, ${dos.reduce((s, r) => s + (r.momentos ?? 0), 0)} momentos conferidos com a memória gravada`);
  process.exit(ruins ? 1 : 0);
}

const m = await import(pathToFileURL(workerData.motor).href);
const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist/gandr.wasm'))));
const VISTAS = [m.vistaDe(m.telaDoPalco(1440, 860)), m.vistaDe(m.telaDoPalco(390, 780))];

const ehRef = (v) => !!v && v.ref !== undefined && v.ref !== null;
const igual = (a, b) => (ehRef(a) || ehRef(b) ? a?.ref === b?.ref : (a?.exato ?? a?.texto) === (b?.exato ?? b?.texto));
const daqui = (p) => {
  const q = p.quadros.at(-1)?.variaveis ?? [];
  return [...q, ...p.globais.filter((g) => !q.some((v) => v.nome === g.nome))];
};
/** Todos os valores que um nome pode ter à vista: o da função de agora, o de fora, o de quem espera, o campo de `isto`. */
function valoresDe(p, nome) {
  const pilha = [daqui(p), ...p.quadros.map((q) => q.variaveis).reverse(), p.globais];
  return pilha.flatMap((vs) => {
    const direto = vs.filter((v) => v.nome === nome).map((v) => v.valor);
    const isto = vs.find((v) => v.nome === 'isto')?.valor;
    const campo = ehRef(isto) ? p.montao[isto.ref]?.campos?.[nome] : undefined;
    return campo ? [...direto, campo] : direto;
  });
}
/** `livros.principal`, `m[2]`, `d["a"]`: para onde o caminho leva, em cada função aberta. */
function caminho(p, texto) {
  const partes = [...texto.matchAll(/^([\p{L}_][\p{L}\d_]*)|\.([\p{L}_][\p{L}\d_]*)|\[([^\]]*)\]/gu)];
  if (!partes.length || partes.map((x) => x[0]).join('') !== texto) return null;
  let vs = valoresDe(p, partes[0][1]);
  for (const x of partes.slice(1)) {
    vs = vs.flatMap((v) => {
      const o = ehRef(v) ? p.montao[v.ref] : undefined;
      if (x[2]) return o?.campos?.[x[2]] ?? [];
      const i = /^\d+$/.test(x[3]) ? x[3] : valoresDe(p, x[3])[0]?.texto ?? x[3];
      return o?.itens?.[Number(i)] ?? o?.entradas?.find(([c]) => c.texto === i)?.[1] ?? [];
    });
  }
  return vs;
}
/** O que está escrito pode ser este valor? Um texto cortado vale pelo começo, e um real pelas casas que cabem. */
function escrito(texto, v) {
  if (ehRef(v) || !v) return true;
  const limpo = (t) => t.replace(/["`]/g, '').replace(/␣/g, ' ').trim();
  const [t, real] = [limpo(texto), limpo(v.texto ?? 'nulo')];
  if (t === real || (v.tipo === 'lógico' && t === (real === 'verdadeiro' ? 'V' : 'F'))) return true;
  // `inteiro.maximo` e `inteiro.minimo` são ditos pelo nome, e só eles
  if (v.tipo === 'inteiro' && t === { '9223372036854775807': 'máximo', '-9223372036854775808': 'mínimo' }[real]) return true;
  if (t.includes('…')) {
    // cada pedaço escrito está lá, na ordem: `(tris…, aleg…)`
    let de = 0;
    return t.split('…').every((x, i, xs) => {
      const k = i && i === xs.length - 1 ? real.lastIndexOf(x) : real.indexOf(x, de);
      if (k < de || (!i && k)) return false;
      de = k + x.length;
      return i < xs.length - 1 || de === real.length;
    });
  }
  const [x, y] = [Number(t), Number(real)];
  return t !== '' && Number.isFinite(x) && Number.isFinite(y) && Math.abs(x - y) <= Math.max(0.006, Math.abs(y) * 0.006);
}

const NOME = String.raw`(?:[\p{L}_][\p{L}\d_]*(?:\.[\p{L}_][\p{L}\d_]*|\[[^\]]*\])*)`;
const VALOR = String.raw`("[^"]*"(?=[ .,?]|$)|\x60[^\x60]\x60|-?\d+(?:\.\d+)?(?:e[-+]?\d+)?|verdadeiro|falso|nulo)`;
/** O valor de `v[j + 1]`, `isto.topo`, `p!.dado`: o caminho com as contas dos índices feitas naquela memória. */
function valorDe(p, nome) {
  const partes = [...nome.replace(/[!?]/g, '').matchAll(/^([\p{L}_][\p{L}\d_]*)|\.([\p{L}_][\p{L}\d_]*)|\[([^[\]]*(?:\[[^[\]]*\][^[\]]*)*)\]/gu)];
  if (!partes.length || partes.map((x) => x[0]).join('') !== nome.replace(/[!?]/g, '')) return null;
  const direto = daqui(p).find((v) => v.nome === partes[0][1])?.valor ?? valoresDe(p, partes[0][1])[0];
  let v = direto;
  for (const x of partes.slice(1)) {
    const o = ehRef(v) ? p.montao[v.ref] : undefined;
    if (!o) return null;
    if (x[2]) v = o.campos?.[x[2]];
    else {
      const i = indiceDe(p, x[3]);
      if (i === null) return null;
      v = o.itens ? o.itens[i < 0 ? o.itens.length + Number(i) : Number(i)] : o.entradas?.find(([c]) => c.texto === i)?.[1];
    }
    if (!v) return null;
  }
  return v ?? null;
}
/** Quanto dá o que está escrito entre os colchetes. */
function indiceDe(p, t) {
  if (/^"[^"]*"$|^-?\d+$/.test(t.trim())) return t.trim();
  let falta = false;
  const s = t.replace(new RegExp(NOME, 'gu'), (n) => {
    const v = valorDe(p, n);
    if (!v || ehRef(v)) falta = true;
    return v?.texto ?? '';
  });
  if (falta) return null;
  if (!/^[-+*/% \d()]+$/.test(s)) return /^("[^"]*"|\`.\`)$/.test(s) ? s : null;
  // a divisão do Gandr entre inteiros joga fora o resto
  const f = (x) => {
    let y = x;
    while (/\(([^()]*)\)/.test(y)) y = y.replace(/\(([^()]*)\)/, (_, d) => f(d));
    for (const ops of ['*/%', '+-']) {
      const e = new RegExp(`(-?\\d+)\\s*([${ops.replace('-', '\\-')}])\\s*(-?\\d+)`);
      while (e.test(y)) y = y.replace(e, (_, a, o, b) => String(o === '*' ? a * b : o === '/' ? Math.trunc(a / b) : o === '%' ? a % b : o === '+' ? Number(a) + Number(b) : a - b));
    }
    return y.trim();
  };
  const r = f(s);
  return /^-?\d+$/.test(r) ? r : null;
}
/** O número da frase é este valor? Um real aparece com quatro casas. */
const perto = (a, b) => a === b || (a !== '' && b !== '' && Number.isFinite(Number(a)) && Number.isFinite(Number(b)) && Math.abs(Number(a) - Number(b)) <= Math.max(0.00011, Math.abs(Number(b)) * 1e-4));
const semCrase = (t) => t.replace(/^`(.)`$/u, '"$1"');
const mesmoTexto = (dito, v) => {
  if (!v || ehRef(v) || dito.includes('…')) return true;
  const [a, b] = [semCrase(dito), semCrase(v.texto ?? 'nulo')];
  return a === b || perto(a, b) || (v.exato !== undefined && perto(a, String(v.exato)));
};
const COMPARA = { 'é igual a': (a, b) => a === b, 'é diferente de': (a, b) => a !== b, 'é menor que': (a, b) => a < b, 'é maior que': (a, b) => a > b, 'é menor ou igual a': (a, b) => a <= b, 'é maior ou igual a': (a, b) => a >= b };
const FAZ = { mais: (a, b) => a + b, menos: (a, b) => a - b, vezes: (a, b) => a * b, 'dividido por': (a, b) => a / b, 'elevado a': (a, b) => a ** b };

/** O que a frase de um momento diz, conferido com a memória dele. `falhou(regra, o que está errado)`. */
function conferirFrase(e, b, falhou) {
  const frase = e.frase.join('');
  const [antes, s] = [e.de.passo, e.para.passo];
  if (/undefined|NaN|\[object| null\b/.test(frase.replace(/"[^"]*"/g, ''))) falhou('escrita', 'um valor que não existe');
  if (/Foram 1 |Foi (?!1 )\d/.test(frase)) falhou('escrita', 'o verbo não concorda com o número');
  // `3 é maior que 5? Não.`
  for (const [, x, nega, op, y, sim] of frase.matchAll(new RegExp(`(?:^|[ .])${VALOR} (não )?(${Object.keys(COMPARA).sort((a, b) => b.length - a.length).join('|')}) ${VALOR}\\? (Sim|Não)`, 'gu'))) {
    const [m, n] = [x, y].map((t) => (/^-?[\d.]/.test(t) ? Number(t) : semCrase(t)));
    if (typeof m !== typeof n || (typeof m === 'string' && !/^é (igual|diferente)/.test(op))) continue;
    // dois reais que só diferem depois da quarta casa aparecem iguais
    if (typeof m === 'number' && m === n && /\.\d{4}/.test(x)) continue;
    if ((COMPARA[op](m, n) !== !!nega) !== (sim === 'Sim')) falhou('resposta', `${x} ${nega ?? ''}${op} ${y}? ${sim}`);
  }
  for (const [, x, y, nega, op, z, sim] of frase.matchAll(new RegExp(`(-?\\d+) dividido por (-?\\d+) (não )?deixa resto (?:(${Object.keys(COMPARA).map((t) => t.slice(3).trim()).sort((a, b) => b.length - a.length).join('|')}) )?(-?\\d+)\\? (Sim|Não)`, 'gu')))
    if ((COMPARA[`é ${op ?? 'igual a'}`](x % y, Number(z)) !== !!nega) !== (sim === 'Sim')) falhou('resposta', `${x} % ${y} ${nega ?? ''}${op ?? '=='} ${z}? ${sim}`);
  // `3 vezes 4 dá 12`
  for (const [, x, op, y, z, sobra] of frase.matchAll(/(-?\d+(?:\.\d+)?) (mais|menos|vezes|dividido por|elevado a) (-?\d+(?:\.\d+)?) dá (-?\d+(?:\.\d+)?)(?![\d.e]*e)(?:, e sobram? (\d+))?/g)) {
    const certo = FAZ[op](Number(x), Number(y));
    const inteira = op === 'dividido por' && [x, y, z].every((t) => !t.includes('.'));
    if (!inteira && [x, y, z].some((t) => /\.\d{4}/.test(t))) continue;
    if (inteira ? Math.trunc(certo) !== Number(z) && Math.floor(certo) !== Number(z) : Math.abs(certo - Number(z)) > Math.max(0.001, Math.abs(certo) * 1e-3)) falhou('soma', `${x} ${op} ${y} dá ${z}`);
    if (sobra && Number(x) - Number(y) * Number(z) !== Number(sobra)) falhou('soma', `${x} ${op} ${y} deixa ${sobra}`);
  }
  for (const [, x, y, z] of frase.matchAll(/(-?\d+) dividido por (-?\d+) deixa resto (-?\d+)\./g)) if (x % y !== Number(z) && ((x % y) + Number(y)) % y !== Number(z)) falhou('soma', `${x} % ${y} dá ${z}`);
  for (const [, qual, xs, r] of frase.matchAll(/O (maior|menor) entre ([-\d., e]+?) é (-?[\d.]+)\.(?!\d)/g)) {
    const ns = xs.split(/, | e /).map(Number);
    if (ns.every(Number.isFinite) && !perto(String(Math[qual === 'maior' ? 'max' : 'min'](...ns)), r)) falhou('soma', `o ${qual} entre ${xs} é ${r}`);
  }
  // cada lado com um nome: o valor é o que a cena mostra naquele nome
  const pergunta = /^(compara|decide)$/.test(e.tipo);
  const lados = [...(e.linhas ?? []), ...(e.conta && !e.linhas ? [e.conta] : [])].flatMap((l) => [l.esq, l.dir, ...(l.chama?.args ?? [])]).filter((o) => o?.nome && o.nome !== o.valor && new RegExp(`^${VALOR}$`, 'u').test(o.valor));
  for (const o of lados) {
    const p = pergunta ? s : antes;
    const v = valorDe(p, o.nome);
    if (v && !mesmoTexto(o.valor, v) && !(p !== s && mesmoTexto(o.valor, valorDe(s, o.nome) ?? { ref: 0 }))) falhou('operando', `${o.nome} aparece como ${o.valor} e na cena é ${v.texto}`);
  }
  // o que o programa faz depois
  const vai = / Então (entra no se|não entra no se|vai para o senao|o laço continua|o laço termina)\./.exec(frase)?.[1];
  const c = b.contas.find((x) => x.vale !== undefined && x.linha === e.linha && /^(se|enquanto|faz|ate)$/.test(x.papel ?? ''));
  if (vai && c && (/^(entra no se|o laço continua)$/.test(vai) ? c.vale !== (c.papel !== 'ate') : c.vale === (c.papel !== 'ate'))) falhou('condicao', `${vai}, e a condição é ${c.vale ? 'verdadeira' : 'falsa'}`);
  if (pergunta && c && c.perguntas?.length === 1 && c.papel !== 'ate' && /(Sim|Não)\./.test(e.frase[1]) && e.frase[1].startsWith('Sim') !== c.vale) falhou('condicao', `a resposta é ${e.frase[1].slice(0, 3)}, e a condição é ${c.vale ? 'verdadeira' : 'falsa'}`);
  // `x era 3 e agora é 5`, `x começa com o valor 3`
  const diz = (re, ks) => {
    const x = new RegExp(`^${re}\\.?`, 'u').exec(frase);
    if (!x) return;
    const nome = x[1];
    if (ks.era && !mesmoTexto(x[ks.era], valorDe(antes, nome) ?? { ref: 0 })) falhou('mudou', `${nome} era ${x[ks.era]}, e na cena de antes é ${valorDe(antes, nome).texto}`);
    if (!mesmoTexto(x[ks.eh], valorDe(s, nome) ?? { ref: 0 })) falhou('mudou', `${nome} é ${x[ks.eh]}, e na cena é ${valorDe(s, nome).texto}`);
  };
  diz(`(${NOME}) era ${VALOR} e agora é ${VALOR}`, { era: 2, eh: 3 });
  diz(`(${NOME}) (?:começa com o valor|passa a valer|continua com o valor|continua|agora é) ${VALOR}`, { eh: 2 });
  diz(`(${NOME}) recebe o (?:primeiro|próximo) valor[^:]*: ${VALOR}`, { eh: 2 });
  const [, campo, dela, , fica] = new RegExp(`^([\\p{L}_][\\p{L}\\d_]*) de (.+?) era ${VALOR} e agora é ${VALOR}\\.`, 'u').exec(frase) ?? [];
  if (campo) {
    const eEle = (o) => o.campos?.[campo] && mesmoTexto(fica, o.campos[campo]);
    if (!Object.values(s.montao).some(eEle)) falhou('mudou', `nenhum ${campo} é ${fica}`);
    // quem ele é não pode ser dito com o valor que acabou de mudar
    if (new RegExp(`: ${fica.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}$`).test(dela)) falhou('mudou', `${dela} já tem o valor novo no nome`);
  }
  // o que voltou
  const deu = b.contas.filter((x) => x.papel === 'retorna' && x.deu !== undefined).map((x) => x.deu);
  const voltou = new RegExp(`devolve ${VALOR}\\.$`, 'u').exec(frase)?.[1];
  if (e.tipo === 'devolve' && voltou && !voltou.includes('…') && deu.length && !deu.some((t) => semCrase(t) === semCrase(voltou) || perto(voltou, t))) falhou('devolve', `devolve ${voltou}, e a linha deu ${deu.join(' ou ')}`);
  // quem recebe a resposta de um operador é quem escreveu o operador
  const operou = e.de.andares?.at(-1)?.funcao;
  const sinal = /^operador\s*(\S+)$/.exec(operou ?? '')?.[1];
  if (e.tipo === 'volta' && sinal && /^O programa principal recebe/.test(frase) && !e.codigo.replace(/"[^"]*"|=>/g, '').includes(sinal)) falhou('devolve', `quem recebe o resultado de ${sinal} é a função pronta, e não o programa`);
  // `Adiciona 3 no fim de v`, `Remove 7 do começo de fila`
  const [, faz, item, ponta, dono] = new RegExp(`^(Adiciona|Remove) ${VALOR} (no fim de|do fim de|do começo de|em|de) (${NOME})\\.$`, 'u').exec(frase) ?? [];
  const onde = dono && valorDe(s, dono);
  const eram = dono && valorDe(antes, dono);
  if (faz && ehRef(onde) && ehRef(eram) && s.montao[onde.ref]?.itens && antes.montao[eram.ref]?.itens) {
    const [xs, ys] = [antes.montao[eram.ref].itens, s.montao[onde.ref].itens];
    const cresce = faz === 'Adiciona';
    const lista = cresce ? ys : xs;
    const quem = ponta === 'do começo de' ? [lista[0]] : /fim/.test(ponta) ? [lista.at(-1)] : lista;
    if (cresce ? ys.length !== xs.length + 1 : ys.length !== xs.length - 1) falhou('colecao', `${dono} tinha ${xs.length} itens e tem ${ys.length}`);
    else if (!quem.some((v) => v && mesmoTexto(item, v))) falhou('colecao', `${item} não está ${ponta === 'do começo de' ? 'no começo' : /fim/.test(ponta) ? 'no fim' : 'em'} ${dono}`);
  }
}

/** O que um valor guarda, até o fundo: dois vetores com os mesmos números são iguais para quem assiste. */
const porDentro = (p, ref, fundo = 0) => {
  const o = p.montao[ref];
  const de = (v) => (v?.ref === undefined ? v?.texto : fundo > 3 ? v.ref : porDentro(p, v.ref, fundo + 1));
  return !o || o.campos ? `#${ref}` : (o.itens ?? o.entradas ?? []).map((z) => (Array.isArray(z) ? z.map(de) : de(z)));
};
/** O que ficou diferente na memória de um momento para o outro, com o jeito de uma linha mudar aquilo. */
function mudancasEntre(x, y) {
  const r = [];
  const RECEBE = String.raw`(?:(?:[-+*/%&|^]|\*\*|<<|>>)?=(?!=)|<-|\+\+|--)`;
  for (const g of y.globais) {
    const era = x.globais.find((v) => v.nome === g.nome);
    if (era && !igual(era.valor, g.valor)) r.push([g.nome, `${g.nome} passa a ser ${g.valor.texto ?? `#${g.valor.ref}`}`, new RegExp(`(?<![\\p{L}\\d_])${g.nome.replace('.', '\\.')}(?![\\p{L}\\d_])[^=<>!]*${RECEBE}|\\bpara\\b[^{]*(?<![\\p{L}\\d_])${g.nome}(?![\\p{L}\\d_])`, 'u')]);
  }
  if (x.montao === y.montao) return r;
  for (const [id, o] of Object.entries(y.montao)) {
    const v = x.montao[id];
    if (!v || v === o || Number(id) >= 1e9) continue;
    for (const [n, c] of Object.entries((v.campos && o.campos) ?? {})) if (v.campos[n] && !igual(v.campos[n], c)) r.push([n, `o campo ${n} do ${id} passa a ser ${c.texto ?? `#${c.ref}`}`, new RegExp(`(?<![\\p{L}\\d_])${n}(?![\\p{L}\\d_])[^=<>!]*${RECEBE}|\\bnovo\\b|\\bsuper\\.construtor\\b`, 'u')]);
    const [de, para] = [v.itens ?? v.entradas, o.itens ?? o.entradas];
    if (de && para && JSON.stringify(porDentro(x, id)) !== JSON.stringify(porDentro(y, id))) r.push([id, `o ${o.tipo} ${id} muda`, new RegExp(String.raw`[\])]!?\s*${RECEBE}|\.(?:remover|adicionar|inserir|limpar|ordenar|inverter|desempilhar|desenfileirar|empilhar|enfileirar|trocar|embaralhar|unir|juntar|definir|combinar|somar|girar)[\p{L}]*\(`, 'u')]);
  }
  return r;
}

/** O que uma peça ocupa: esquerda, direita, cima e baixo. */
function cerco(a) {
  if (a.forma !== 'texto') return [a.x - a.w / 2, a.x + a.w / 2, a.y - a.h / 2, a.y + a.h / 2];
  const w = a.texto.length * a.tam * 0.6;
  const x = a.anc === 'e' ? a.x : a.anc === 'd' ? a.x - w : a.x - w / 2;
  return [x, x + w, a.y - a.tam / 2, a.y + a.tam / 2];
}
/** O vão entre duas peças. */
function vao(a, b) {
  const [p, q] = [cerco(a), cerco(b)];
  // a quina de um círculo é vazia
  if (b.forma === 'disco') return Math.max(0, Math.hypot(Math.max(0, p[0] - b.x, b.x - p[1]), Math.max(0, p[2] - b.y, b.y - p[3])) - b.w / 2);
  return Math.hypot(Math.max(0, p[0] - q[1], q[0] - p[1]), Math.max(0, p[2] - q[3], q[2] - p[3]));
}
/** A peça de que o nome está mais perto, quando não é `alvo`, o dono dele. `doDono`: os outros nomes do mesmo dono, que podem formar uma fila. */
function quemEstaMaisPerto(rotulo, alvo, certa, todas, doDono) {
  const deles = [alvo];
  for (let mais = [...doDono]; mais.length; ) {
    const k = mais.findIndex((a) => a !== rotulo && deles.some((x) => vao(a, x) < (x === alvo ? 45 : 14)));
    if (k < 0) break;
    deles.push(...mais.splice(k, 1));
  }
  // na mesma linha dele, sem ninguém no meio (a lista recuada do telefone)
  const entre = (a) => (a.x - alvo.x) * (a.x - cerco(rotulo)[0]) < 0 && Math.abs(a.y - rotulo.y) < a.h / 2;
  if (alvo.forma !== 'texto' && Math.abs(rotulo.y - alvo.y) < 4 && !todas.some(([, a]) => a !== alvo && entre(a))) return null;
  // no meio de cima ou de baixo dele, encostado
  const [e, r] = cerco(rotulo);
  if (Math.abs((e + r) / 2 - alvo.x) < 8 && vao(rotulo, alvo) < 30 && !todas.some(([, a]) => a !== alvo && Math.abs((e + r) / 2 - a.x) < 8 && vao(rotulo, a) < vao(rotulo, alvo))) return null;
  const d = Math.min(...deles.map((x) => vao(rotulo, x)));
  const outra = todas.map(([k, a]) => [vao(rotulo, a), k]).sort((a, b) => a[0] - b[0])[0];
  return outra[0] + 8 < d && outra[1].replace(/~\d+$/, '') !== certa ? outra[1] : null;
}
/** A casa de um vetor a que o nó de uma árvore feita com vetores corresponde. */
const DAS_CASAS = 2 ** 42;
/** O texto de um valor como ele aparece num nó. */
const semAspas = (t) => (t ?? '').replace(/^["`]([\s\S]*)["`]$/, '$1');

/**
 * O lugar final de cada nome, nota e número, conferido com a memória: um nome em cima da casa vizinha
 * diz uma coisa falsa mesmo quando o dado que chegou à cena está certo.
 */
function conferirLugares(e, atores, obra, falhou) {
  const s = e.passo;
  const perto = [...atores].filter(([, a]) => a.alfa > 0.3);
  /**
   * Está junto de outra peça da mesma estrutura, e não da que devia? Um nome em cima de outro do mesmo
   * dono (`doDono`) é da fila dele, que começa no que está mais perto.
   */
  const junto = (nome, rotulo, certa, todas, onde, doDono = []) => {
    // no meio de uma troca o mesmo objeto está em duas casas: vale qualquer uma
    const alvos = todas.filter(([k]) => k.replace(/~\d+$/, '') === certa).map(([, a]) => a);
    const outras = alvos.map((alvo) => quemEstaMaisPerto(rotulo, alvo, certa, todas, doDono));
    if (alvos.length && outras.every(Boolean)) falhou('lugar', `${nome} é de ${certa} e está junto de ${outras[0]} (${onde})`);
  };
  const valor = (n) => [...valoresDe(s, n.replace(/^isto\./, '')), ...obra.flatMap((x) => valoresDe(x, n.replace(/^isto\./, '')))];
  for (const d of s.desenhos) {
    const vista = perto.filter(([k, a]) => k.startsWith(`cena:${d.id + 1e9}:`) && (a.forma === 'disco' || a.forma === 'bloco'));
    // o nome de um índice e a casa em que ele está
    for (const a of d.apontados ?? []) {
      const nome = atores.get(`indice:${d.id}:${a.nome}`) ?? atores.get(`indice:${d.id}:${a.eixo}:${a.nome}`);
      if (!nome || a.valor < 0 || nome.alfa < 0.3) continue;
      // com o vetor visto como árvore, o nome fica no nó, e quem o confere é a posição dele
      if (vista.some(([, no]) => vao(nome, no) < 45)) continue;
      const pecas = e.pecas[d.id];
      const casa = (k) => (pecas?.length ? pecas[k] : k);
      if (d.grade?.length) {
        // o nome de uma linha está na altura dela, e o de uma coluna, em cima ou embaixo dela
        const num = atores.get(`num:${d.id}:${a.eixo}:${a.valor}`);
        if (num && Math.abs(num.y - nome.y) > 8 && Math.abs((cerco(num)[0] + cerco(num)[1]) / 2 - nome.x) > 40) junto(a.nome, nome, `num:${d.id}:${a.eixo}:${a.valor}`, perto.filter(([k]) => k.startsWith(`num:${d.id}:${a.eixo}:`)), 'tabela');
        continue;
      }
      const casas = perto.filter(([k, x]) => x.forma === 'bloco' && (k.startsWith(`peca:${d.id}:`) || k.startsWith(`par:${d.id}:`) || k.startsWith(`chave:peca:${d.id}:`)));
      // entre a casa e o nome fica o número dela: com o vetor em várias fileiras, a de baixo está mais perto do que a certa
      const numeros = perto.filter(([k, x]) => (k.startsWith(`num:${d.id}:0:`) && !vista.some(([, no]) => vao(x, no) < 45)) || /^num:0:-?\d+$/.test(k));
      const aoLado = (d.apontados ?? []).filter((x) => x.valor === a.valor).flatMap((x) => atores.get(`indice:${d.id}:${x.nome}`) ?? []);
      const numero = [`num:${d.id}:0:${a.valor}`, `num:0:${a.valor}`].find((k) => numeros.some(([x]) => x === k));
      if (numero) junto(a.nome, nome, numero, numeros, 'vetor', aoLado);
      else if (casas.length) junto(a.nome, nome, `peca:${d.id}:${casa(a.valor)}`, casas, 'vetor', aoLado);
    }
    if (!d.cena) continue;
    const nos = perto.filter(([k, a]) => k.startsWith(`cena:${d.id}:`) && (a.forma === 'disco' || a.forma === 'bloco') && !/\.p\d*$/.test(k));
    if (!nos.length) continue;
    const vetor = d.id >= 1e9 && d.id < 2e9 ? d.id - 1e9 : d.id;
    const xs = s.montao[vetor]?.itens;
    const vezes = new Map();
    // (o mesmo nome em dois nós, o da função e o de quem espera por ela, leva o número da vez)
    const nomes = (d.apontam ?? []).map(([n, chave]) => {
      const vez = vezes.get(n) ?? 0;
      vezes.set(n, vez + 1);
      return [n, chave, atores.get(`cena:${d.id}:nome:${n}${vez ? `~${vez}` : ''}`)];
    });
    for (const [n, chave, nome] of nomes) {
      if (!nome || nome.alfa < 0.3) continue;
      junto(n, nome, `cena:${d.id}:${chave}`, nos, d.forma, nomes.flatMap(([, c, x]) => (c === chave && x ? [x] : [])));
      // num vetor visto como árvore, o nome diz uma posição: o nó é o que está nela
      const no = /^av/.test(chave) && atores.get(`cena:${d.id}:${chave}`);
      const ks = valor(n).filter((v) => v.tipo === 'inteiro').map((v) => Number(v.texto));
      if (no && xs && ks.length && !ks.some((k) => xs[k] && escrito(no.texto, xs[k]))) falhou('lugar', `${n} vale ${ks.join(' ou ')} e está no nó ${no.texto}, e ali há ${ks.map((k) => xs[k]?.texto).join(' ou ')}`);
    }
    for (const [k, nome] of perto) {
      const [tipo, id, ...resto] = k.split(':');
      // a variável que diz um vértice está nele
      if (tipo === 'vertice' && Number(id) === d.id) {
        const quem = nos.map(([c, a]) => [vao(nome, a), c, a]).sort((a, b) => a[0] - b[0]);
        const vs = valor(resto[0]).filter((v) => v.tipo !== 'nulo');
        const ehDela = ([, c, a]) => vs.some((v) => (ehRef(v) ? c === `cena:${d.id}:o${v.ref}` : semAspas(v.texto) === a.texto || (v.tipo === 'inteiro' && (!/^-?\d+$/.test(a.texto) || d.pintura?.apontam || d.pintura?.daLista))));
        const minha = quem.find(ehDela);
        const fila = minha && perto.some(([c, a]) => a !== nome && c.startsWith(`vertice:${d.id}:`) && vao(a, nome) < 24 && vao(a, minha[2]) < 24);
        if (minha && !fila && quem[0][0] + 8 < minha[0] && !ehDela(quem[0])) falhou('lugar', `${resto[0]} vale ${vs.map((v) => v.texto ?? `#${v.ref}`).join(' ou ')} e está no vértice ${quem[0][2].texto}`);
      }
      if (tipo !== 'cena' || Number(id) !== d.id || !/\.r\d*$/.test(k)) continue;
      const dono = k.replace(/\.r\d*$/, '');
      const no = atores.get(dono);
      if (!no) continue;
      const [, ref] = /:o(\d+)$/.exec(dono) ?? [];
      const o = ref && s.montao[ref];
      const legenda = atores.get(`legenda:${d.id}`)?.texto;
      let [, n, t] = /^([\p{L}_][\p{L}\d_]*…?) (.+)$/u.exec(nome.texto) ?? [];
      if (!n && legenda) [n, t] = [/: ([\p{L}\d_…]+)/u.exec(legenda)?.[1], nome.texto];
      if (!n) continue;
      // `?` é o que ainda não tem valor: -1 ou o maior inteiro
      if (t === '?') continue;
      const eEle = (x) => x === n || (n.endsWith('…') && x.startsWith(n.slice(0, -1)));
      if (o?.campos) {
        const campos = Object.entries(o.campos).filter(([c]) => eEle(c));
        if (campos.length && !campos.some(([, v]) => ehRef(v) || escrito(t, v))) falhou('nota', `${nome.texto} no nó ${no.texto}, e ${n} é ${campos[0][1].texto}`);
        continue;
      }
      const colecoes = [...daqui(s), ...s.quadros.flatMap((q) => q.variaveis), ...s.globais, ...Object.values(s.montao).flatMap((x) => Object.entries(x.campos ?? {}).map(([nome, valor]) => ({ nome, valor })))].filter((v) => eEle(v.nome) && ehRef(v.valor)).map((v) => s.montao[v.valor.ref]).filter((c) => c?.itens || c?.entradas);
      const naCasa = ref >= DAS_CASAS ? (Number(ref) - DAS_CASAS) % 1024 : undefined;
      const dela = colecoes.flatMap((c) => {
        if (c.entradas) return c.entradas.filter(([q]) => semAspas(q.texto) === no.texto || escrito(no.texto, q)).map(([, v]) => v);
        if (naCasa !== undefined) return c.itens[naCasa] ?? [];
        if (/^\d+$/.test(no.texto)) return c.itens[Number(no.texto)] ?? [];
        // com nome no vértice, a casa é a do nome no vetor de nomes
        return Object.values(s.montao).flatMap((z) => (z.itens ?? []).flatMap((x, i) => (x.tipo === 'texto' && semAspas(x.texto) === no.texto && c.itens[i] ? [c.itens[i]] : [])));
      });
      if (dela.length && !dela.some((v) => ehRef(v) || escrito(t, v))) falhou('nota', `${nome.texto} no nó ${no.texto}, e o valor é ${[...new Set(dela.map((v) => v.texto))].join(' ou ')}`);
    }
    // a posição escrita no nó de um vetor visto como árvore, e os índices que ficam nele
    if (d.id < 1e9 || d.forma !== 'árvore' || !xs) continue;
    const casas = perto.filter(([k]) => k.startsWith(`peca:${vetor}:`));
    const vaoDosNos = (a) => Math.min(...nos.map(([, no]) => vao(a, no)));
    const doNo = (a) => nos.map(([c, no]) => [vao(a, no), c, no]).sort((x, y) => x[0] - y[0])[0];
    for (const [k, a] of perto) {
      const [tipo, dela, ...resto] = k.split(':');
      if (Number(dela) !== vetor || !/^(num|indice)$/.test(tipo) || casas.some(([, c]) => vao(a, c) < 45) || vaoDosNos(a) > 45) continue;
      const pos = tipo === 'num' ? Number(resto.at(-1)) : s.desenhos.find((x) => x.id === vetor)?.apontados?.find((x) => x.nome === resto.at(-1))?.valor;
      const v = xs[pos];
      const [, c, no] = doNo(a);
      const id = Number(/:o(\d+)(~\d+)?$/.exec(c)?.[1]);
      if (v && (id >= DAS_CASAS ? (id - DAS_CASAS) % 1024 !== pos : ehRef(v) ? id !== v.ref : !escrito(no.texto, v))) falhou('posicao', `${a.texto} está no nó ${no.texto}, e na posição ${pos} há ${v.texto ?? `#${v.ref}`}`);
    }
    const numerados = nos.filter(([, no]) => perto.some(([k, a]) => k.startsWith(`num:${vetor}:0:`) && !casas.some(([, c]) => vao(a, c) < 45) && vaoDosNos(a) < 45 && doNo(a)[2] === no)).length;
    if (numerados && numerados < nos.length) falhou('posicao', `só ${numerados} de ${nos.length} nós com o número da posição`);
  }
  // o nome de um objeto, junto do cartão ou da linha dele
  const cartoes = perto.filter(([k]) => /^no:\d+$/.test(k));
  if (cartoes.length) for (const [k, a] of perto) {
    if (!k.startsWith('nome:') || a.camada < 5) continue;
    const refs = daqui(s).filter((v) => v.nome === k.slice(5) && ehRef(v.valor)).map((v) => `no:${v.valor.ref}`);
    if (refs.length && atores.has(refs[0])) junto(k.slice(5), a, refs[0], cartoes, 'cartões', daqui(s).filter((v) => `no:${v.valor.ref}` === refs[0]).flatMap((v) => atores.get(`nome:${v.nome}`) ?? []));
  }
  // o índice de um texto, embaixo da letra dele
  for (const [k, a] of perto) {
    const [tipo, texto, nome] = k.split(':');
    if (tipo !== 'indice' || !nome || /^\d+$/.test(texto)) continue;
    const numeros = perto.filter(([c]) => c.startsWith(`num:${texto}:`));
    const vs = valor(nome).filter((v) => v.tipo === 'inteiro').map((v) => `num:${texto}:${v.texto}`).filter((c) => atores.has(c));
    if (vs.length) junto(nome, a, vs[0], numeros, 'texto', perto.flatMap(([c, x]) => (c.startsWith(`indice:${texto}:`) && Math.abs(x.x - a.x) < 40 ? [x] : [])));
  }
}

async function olhar(p) {
  const falhas = {};
  const arquivo = join(catalogo, `${p}.gandr`);
  const codigo = readFileSync(arquivo, 'utf8');
  const entrada = arquivo.replace('.gandr', '.entrada');
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, existsSync(entrada) ? readFileSync(entrada, 'utf8') : '', 0, 7);
  if (!r.compilou || !r.total) return { p, erro: 'não compila' };
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const evs = m.acontecimentos(trecho);
  const linhas = codigo.split('\n');
  const ps = m.passosCrus(trecho);
  const arranjos = VISTAS.map((v) => m.arranjar(m.passosComFim(trecho), v));
  const salto = workerData.tudo ? 1 : Math.max(1, Math.floor(evs.length / MOMENTOS));
  /** De cada lista de ligações, os vértices que o grafo dela já mostrou. */
  const vertices = new Map();
  evs.forEach((e, i) => {
    const falhou = (regra, diz) => {
      const f = (falhas[regra] ??= [0, `${i + 1}/${evs.length} (${e.frase.join('').slice(0, 60)}): ${diz}`]);
      f[0]++;
    };
    const s = e.para.passo;
    for (const d of s.desenhos) {
      if (!d.cena || !d.pintura?.daLista || !s.montao[d.id % 1e9]?.itens?.length) continue;
      const ja = vertices.get(d.id) ?? vertices.set(d.id, new Map()).get(d.id);
      const agora = new Set(d.cena.pecas.map((q) => q.chave));
      const deles = d.cena.pecas.filter((q) => q.chave && q.texto && (q.tipo === 'circulo' || q.papel === 'valor'));
      // (com um nome no lugar do número, a peça é outra, e o vértice continua lá)
      const sumiu = deles.length < ja.size && [...ja].find(([k]) => !agora.has(k));
      if (sumiu) falhou('vertice', `o vértice ${sumiu[1]} sumiu`);
      if (deles.length >= ja.size) ja.clear();
      for (const q of deles) ja.set(q.chave, q.texto);
    }
    // um objeto aparece pronto, e o que mapear e filtrar juntam aparece item por item
    if (i && e.tipo !== 'nasce' && !e.para.passo.pronta && !ps[e.k + 1]?.pronta && !ps[e.k]?.pronta) for (const [, diz, faz] of mudancasEntre(evs[i - 1].para.passo, s)) if (!faz.test(linhas[e.linha - 1] ?? '')) falhou('linha', `${diz} na linha ${e.linha}: ${(linhas[e.linha - 1] ?? '').trim().slice(0, 50)}`);
    const crus = [ps[e.k], ps[e.k + 1]].filter(Boolean);
    const [a, b] = crus.map((x) => x.cena ?? x);
    if (!b) return;
    conferirFrase({ ...e, codigo: linhas[e.linha - 1] ?? '' }, crus.at(-1), falhou);
    // um objeto que as duas memórias conhecem não aparece com um valor de outro passo
    for (const [id, o] of Object.entries(s.montao)) {
      const dos = [a, b, ...crus.filter((x) => x.cena)].map((x) => x.montao[id]).filter((x) => x?.campos);
      if (!o.campos || !dos.length || dos.includes(o) || b.montao[id] === o) continue;
      for (const [n, v] of Object.entries(o.campos)) if (!ehRef(v) && !dos.some((x) => !x.campos[n] || igual(x.campos[n], v))) falhou('veio', `${n} do ${id} vale ${v.texto}`);
    }
    // a cena esconde o construtor que está rodando: o que ele guarda se confere na memória inteira
    const obra = crus.filter((x) => x.cena);
    // a memória do momento é a de antes ou a de depois da linha
    for (const v of daqui(s)) {
      const antes = valoresDe(a, v.nome);
      const depois = valoresDe(b, v.nome);
      if ((antes.length || depois.length) && ![...antes, ...depois].some((x) => igual(x, v.valor))) falhou('veio', `${v.nome} vale ${v.valor.texto ?? `#${v.valor.ref}`}`);
    }
    // (a função que acaba junto com um construtor ainda está à vista)
    const ultimo = evs[i + 1]?.k !== e.k && s.quadros.length === b.quadros.length;
    if (ultimo) for (const v of daqui(b)) {
      const x = daqui(s).find((y) => y.nome === v.nome)?.valor;
      if (!x || !igual(x, v.valor)) falhou('estado', `${v.nome} é ${v.valor.texto ?? `#${v.valor.ref}`} e a cena tem ${x ? (x.texto ?? `#${x.ref}`) : 'nada'}`);
    }
    const nova = e.alvo?.variavel;
    if (nova && !/^(chama|volta|devolve)$/.test(e.tipo)) {
      const [era, eh] = [daqui(a), daqui(s)].map((vs) => vs.find((y) => y.nome === nova)?.valor);
      if (eh && !igual(era, eh)) for (let j = i - 1; j >= 0 && evs[j].k === e.k; j--) {
        const la = evs[j].para.passo;
        const x = la.quadros.length === s.quadros.length ? daqui(la).find((y) => y.nome === nova)?.valor : la.quadros.length > s.quadros.length ? [...(s.quadros.length > 1 ? la.quadros[s.quadros.length - 1].variaveis : la.globais)].find((y) => y.nome === nova)?.valor : undefined;
        if (x && igual(x, eh)) {
          falhou('cedo', `${nova} já é ${eh.texto ?? `#${eh.ref}`} em "${evs[j].frase.join('').slice(0, 50)}"`);
          break;
        }
      }
    }
    if (i % salto && i !== evs.length - 1) return;
    for (const [qual, arranjo] of arranjos.entries()) conferirLugares(e.para, arranjo.atores(e.para), obra, (regra, diz) => falhou(regra, `${qual ? 'telefone' : 'computador'}, ${diz}`));
    const atores = arranjos[0].atores(e.para);
    const aVista = new Set([...atores.keys()].flatMap((c) => /^(?:bloco|cena|peca|casa):(\d+)/.exec(c)?.slice(1, 2).map(Number) ?? []));
    for (const d of s.desenhos) {
      const id = d.id >= 1e9 ? d.id - 1e9 : d.id;
      // (o que a função pronta está juntando ainda não é de ninguém)
      if (!aVista.has(d.id) || id >= 2e9) continue;
      // na lista escrita no próprio laço, o nome diz o item da vez
      for (const x of d.lista || d.forma === 'conjunto' ? [] : (d.apontados ?? [])) {
        if (x.valor < 0 || s.montao[id]?.entradas) continue;
        if (s.montao[id]?.itens?.[x.valor] && daqui(s).some((v) => v.nome === x.nome && igual(v.valor, s.montao[id].itens[x.valor])) && !d.grade) continue;
        const v = daqui(s).find((y) => y.nome === x.nome)?.valor;
        const vs = v && !d.espera && !x.campo ? [v] : valoresDe(s, x.nome.replace(/^isto\./, ''));
        const inteiros = [...vs, ...obra.flatMap((y) => valoresDe(y, x.nome))].filter((y) => y.tipo === 'inteiro');
        if (inteiros.length && !inteiros.some((y) => Number(y.texto) === x.valor)) falhou('indice', `${x.nome} na posição ${x.valor}, e vale ${inteiros.map((y) => y.texto).join(' ou ')}`);
      }
      for (const [n, chave] of d.apontam ?? []) {
        if (!atores.has(`cena:${d.id}:nome:${n}`)) continue;
        const alvo = /^o(\d+)$/.exec(chave)?.[1];
        // (o nó de uma lista feita com vetores não é um objeto)
        if (!alvo || !s.montao[alvo]) continue;
        const refs = valoresDe(s, n.replace(/^isto\./, '')).filter((v) => ehRef(v) || v.tipo === 'nulo');
        const campos = Object.values(s.montao).flatMap((o) => o.campos?.[n] ?? []);
        const naObra = obra.flatMap((x) => valoresDe(x, n.replace(/^isto\./, '')));
        // num monte, a variável diz a posição, e o nó é o item que está nela
        const peloLugar = valoresDe(s, n).some((v) => v.tipo === 'inteiro' && s.montao[id]?.itens?.[Number(v.texto)]?.ref === Number(alvo));
        // `a.carro`: o carro do aluguel que está em `a`
        const peloCaminho = n.includes('.') ? (caminho(s, n) ?? []) : [];
        if (!peloLugar && ![...refs, ...campos, ...naObra, ...peloCaminho].some((v) => v.ref === Number(alvo))) falhou('aponta', `${n} no nó ${alvo}, e ${n} é ${refs.map((v) => v.ref ?? 'nulo').join(' ou ') || 'ninguém'}`);
      }
    }
    for (const [chave, ator] of atores) {
      const [tipo, id, ...resto] = chave.split(':');
      const texto = ator.texto ?? '';
      if (tipo === 'bloco' && s.montao[id] && Number(id) < 2e9) {
        // `a.principal e apoio`: os dois são de `a`
        const dono = /^([\p{L}_][\p{L}\d_]*\.)/u.exec(texto)?.[1];
        for (const n of texto.replace(/, com as barras.*/, '').split(' e ').map((x, k) => (k && dono && caminho(s, dono + x)?.length ? dono + x : x))) {
          if (!/^[\p{L}_][\p{L}\d_]*([.[].*)?$/u.test(n)) continue;
          const vs = caminho(s, n) && [s, ...obra].flatMap((x) => caminho(x, n) ?? []);
          const conhecido = !n.startsWith('resultado') && (/[.[]/.test(n) || s.desenhos.some((d) => d.id === Number(id) && d.nomes.includes(n)));
          if (vs && conhecido && !vs.some((v) => v.ref === Number(id))) falhou('titulo', `escrito ${n} em cima do ${id}, e ${n} é ${vs.map((v) => v.ref ?? v.texto).join(' ou ') || 'ninguém'}`);
        }
      } else if (tipo === 'var' && resto.length === 0 && texto) {
        const vs = id.startsWith('isto.') ? valoresDe(s, id.slice(5)) : valoresDe(s, id);
        if (vs.length && !vs.some((v) => escrito(texto, v))) falhou('variavel', `${id} mostra ${texto} e vale ${vs.map((v) => v.texto).join(' ou ')}`);
      } else if (tipo === 'valor' && resto.length === 1 && s.montao[id]?.campos) {
        const v = s.montao[id].campos[resto[0].replace(/~\d+$/, '')];
        if (!v && resto[0] !== 'classe') falhou('campo', `${resto[0]} não é campo do ${id}`);
        else if (v && !escrito(texto, v) && !atores.has(`${chave}:0`)) falhou('campo', `${resto[0]} mostra ${texto} e vale ${v.texto}`);
      } else if (tipo === 'peca' && resto.length === 1 && s.montao[id]?.itens && s.desenhos.some((d) => d.id === Number(id) && d.forma === 'vetor' && !d.cena)) {
        const k = e.para.pecas[id]?.length ? e.para.pecas[id].indexOf(Number(resto[0])) : Number(resto[0]);
        const v = s.montao[id].itens[k];
        if (v && !escrito(texto, v) && !e.para.troca) falhou('casa', `a casa ${k} do ${id} mostra ${texto} e guarda ${v.texto}`);
      } else if (tipo === 'casa' && resto.length === 2) {
        const v = s.montao[s.desenhos.find((d) => d.id === Number(id))?.grade?.[resto[0]]]?.itens?.[resto[1]];
        if (v && texto && !escrito(texto, v)) falhou('casa', `a casa ${resto} do ${id} mostra ${texto} e guarda ${v.texto}`);
      } else if (tipo === 'cena' && /^o\d+>o\d+(\.\d+)?$/.test(resto[0] ?? '') && resto.length === 1) {
        // a tracejada é a que a chamada ainda vai fazer
        if (ator.oco) continue;
        const [, x, y] = /^o(\d+)>o(\d+)/.exec(resto[0]);
        const o = s.montao[x];
        // a ligação pode passar por um vetor e por um objeto que a representa, e a de um monte vem da posição no vetor
        const alcanca = (id, n) => id === y || (n < 4 && !!s.montao[id] && [...Object.values(s.montao[id].campos ?? {}), ...(s.montao[id].itens ?? []), ...(s.montao[id].entradas ?? []).flat()].some((v) => ehRef(v) && alcanca(String(v.ref), n + 1)));
        const liga = (z) => [x, y].every((n) => Object.values(z.campos ?? {}).some((v) => v.ref === Number(n)));
        // num dicionário de objetos, cada um diz pela chave, ou pela posição num vetor, de quem ele precisa
        const chaves = (s.montao[id]?.entradas ?? []).flatMap(([k, v]) => (String(v.ref) === y ? [k.texto] : [])).concat((s.montao[id]?.itens ?? []).flatMap((v, k) => (String(v.ref) === y ? [String(k)] : [])));
        const diz = (id, n) => n < 4 && !!s.montao[id] && [...Object.values(s.montao[id].campos ?? {}), ...(s.montao[id].itens ?? []), ...(s.montao[id].entradas ?? []).map((q) => q[1])].some((v) => (ehRef(v) ? diz(String(v.ref), n + 1) : chaves.includes(v.texto)));
        if (chaves.length && diz(x, 0)) continue;
        if (o && !(Number(id) >= 1e9 && s.montao[Number(id) - 1e9]?.itens) && !alcanca(x, 0) && !Object.values(s.montao).some(liga)) falhou('seta', `do ${x} para o ${y}`);
      } else if (tipo === 'liga' && s.montao[id]?.campos && resto.length === 1) {
        if (!/^\d+$/.test(resto[0]) && !ehRef(s.montao[id].campos[resto[0]])) falhou('seta', `${resto[0]} do ${id} não leva a ninguém`);
      }
    }
  });
  return { p, momentos: evs.length, falhas };
}

parentPort.on('message', async (p) => parentPort.postMessage(await olhar(p).catch((e) => ({ p, erro: String(e.stack ?? e).split('\n').slice(0, 2).join(' ') }))));
parentPort.postMessage(null);
