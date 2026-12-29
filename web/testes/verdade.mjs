#!/usr/bin/env node
// O que a cena mostra é o que o programa gravou: em todo passo de todo programa do catálogo,
// cada nome em cima de uma estrutura é o de quem guarda aquela referência, e cada valor de
// variável, campo e casa é o da memória daquele passo. E o que a frase diz também: os números e os
// nomes de cada pergunta e de cada conta são os da memória, a conta fecha, e a resposta é a da condição.
//   sh web/montar.sh && node web/testes/verdade.mjs [familia ou pedaço do nome]
//   --quais=titulo    todos os programas com esse defeito (ou --quais=todas)
//   --todos           todos os momentos, também na cena arrumada (sem isso, até 90 de cada programa)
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
const VISTA = m.vistaDe(m.telaDoPalco(1440, 860));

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
    const [a, b] = t.split('…');
    return real.startsWith(a) && real.endsWith(b ?? '');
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
    for (const [n, c] of Object.entries((v.campos && o.campos) ?? {})) if (v.campos[n] && !igual(v.campos[n], c)) r.push([n, `o campo ${n} do ${id} passa a ser ${c.texto ?? `#${c.ref}`}`, new RegExp(`(?<![\\p{L}\\d_])${n}(?![\\p{L}\\d_])[^=<>!]*${RECEBE}|\\bnovo\\b`, 'u')]);
    const [de, para] = [v.itens ?? v.entradas, o.itens ?? o.entradas];
    if (de && para && JSON.stringify(porDentro(x, id)) !== JSON.stringify(porDentro(y, id))) r.push([id, `o ${o.tipo} ${id} muda`, new RegExp(String.raw`[\])]!?\s*${RECEBE}|\.(?:remover|adicionar|inserir|limpar|ordenar|inverter|desempilhar|desenfileirar|empilhar|enfileirar|trocar|embaralhar|unir|juntar|definir|combinar|somar|girar)[\p{L}]*\(`, 'u')]);
  }
  return r;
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
  const arranjo = m.arranjar(m.passosComFim(trecho), VISTA);
  const salto = workerData.tudo ? 1 : Math.max(1, Math.floor(evs.length / MOMENTOS));
  evs.forEach((e, i) => {
    const falhou = (regra, diz) => {
      const f = (falhas[regra] ??= [0, `${i + 1}/${evs.length} (${e.frase.join('').slice(0, 60)}): ${diz}`]);
      f[0]++;
    };
    const s = e.para.passo;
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
    const atores = arranjo.atores(e.para);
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
        if (!peloLugar && ![...refs, ...campos, ...naObra].some((v) => v.ref === Number(alvo))) falhou('aponta', `${n} no nó ${alvo}, e ${n} é ${refs.map((v) => v.ref ?? 'nulo').join(' ou ') || 'ninguém'}`);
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
