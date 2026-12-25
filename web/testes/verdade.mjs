#!/usr/bin/env node
// O que a cena mostra é o que o programa gravou: em todo passo de todo programa do catálogo,
// cada nome em cima de uma estrutura é o de quem guarda aquela referência, e cada valor de
// variável, campo e casa é o da memória daquele passo.
//   sh web/montar.sh && node web/testes/verdade.mjs [familia ou pedaço do nome]
//   --quais=nome      todos os programas com esse defeito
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
    for (const r of com.slice(0, opcao('quais') === regra ? Infinity : 5)) console.error(`   ${r.p}: ${r.falhas[regra][0]}x, ${r.falhas[regra][1]}`);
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
  if (t.includes('…')) {
    const [a, b] = t.split('…');
    return real.startsWith(a) && real.endsWith(b ?? '');
  }
  const [x, y] = [Number(t), Number(real)];
  return t !== '' && Number.isFinite(x) && Number.isFinite(y) && Math.abs(x - y) <= Math.max(0.006, Math.abs(y) * 0.006);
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
  const ps = m.passosCrus(trecho);
  const arranjo = m.arranjar(m.passosComFim(trecho), VISTA);
  const salto = workerData.tudo ? 1 : Math.max(1, Math.floor(evs.length / MOMENTOS));
  evs.forEach((e, i) => {
    const falhou = (regra, diz) => {
      const f = (falhas[regra] ??= [0, `${i + 1}/${evs.length} (${e.frase.join('').slice(0, 60)}): ${diz}`]);
      f[0]++;
    };
    const s = e.para.passo;
    const [a, b] = [ps[e.k], ps[e.k + 1]].map((x) => x?.cena ?? x);
    if (!b) return;
    for (const d of s.desenhos) {
      const id = d.id >= 1e9 ? d.id - 1e9 : d.id;
      const nomes = d.deFora ? [d.deFora] : d.rotulo ? [] : d.nomes;
      for (const n of nomes) {
        const vs = caminho(s, n);
        if (vs && !vs.some((v) => v.ref === id)) falhou('titulo', `${n} em cima do ${id}, e ${n} é ${vs.map((v) => v.ref ?? v.texto).join(' ou ') || 'ninguém'}`);
      }
      // na lista escrita no próprio laço, o nome diz o item da vez
      for (const x of d.lista ? [] : (d.apontados ?? [])) {
        if (x.valor < 0 || s.montao[id]?.entradas) continue;
        if (s.montao[id]?.itens?.[x.valor] && daqui(s).some((v) => v.nome === x.nome && igual(v.valor, s.montao[id].itens[x.valor])) && !d.grade) continue;
        const v = daqui(s).find((y) => y.nome === x.nome)?.valor;
        const vs = v && !d.espera && !x.campo ? [v] : valoresDe(s, x.nome.replace(/^isto\./, ''));
        const inteiros = vs.filter((y) => y.tipo === 'inteiro');
        if (inteiros.length && !inteiros.some((y) => Number(y.texto) === x.valor)) falhou('indice', `${x.nome} na posição ${x.valor}, e vale ${inteiros.map((y) => y.texto).join(' ou ')}`);
      }
      for (const [n, chave] of d.apontam ?? []) {
        const alvo = /^o(\d+)$/.exec(chave)?.[1];
        // (o nó de uma lista feita com vetores não é um objeto)
        if (!alvo || !s.montao[alvo]) continue;
        const refs = valoresDe(s, n.replace(/^isto\./, '')).filter((v) => ehRef(v) || v.tipo === 'nulo');
        const campos = Object.values(s.montao).flatMap((o) => o.campos?.[n] ?? []);
        if (![...refs, ...campos].some((v) => v.ref === Number(alvo))) falhou('aponta', `${n} no nó ${alvo}, e ${n} é ${refs.map((v) => v.ref ?? 'nulo').join(' ou ') || 'ninguém'}`);
      }
    }
    // a memória do momento é a de antes ou a de depois da linha
    for (const v of daqui(s)) {
      const antes = valoresDe(a, v.nome);
      const depois = valoresDe(b, v.nome);
      if ((antes.length || depois.length) && ![...antes, ...depois].some((x) => igual(x, v.valor))) falhou('veio', `${v.nome} vale ${v.valor.texto ?? `#${v.valor.ref}`}`);
    }
    const ultimo = evs[i + 1]?.k !== e.k;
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
    for (const [chave, ator] of atores) {
      const [tipo, id, ...resto] = chave.split(':');
      const texto = ator.texto ?? '';
      if (tipo === 'bloco' && s.montao[Number(id) % 1e9] && Number(id) < 1e9) {
        for (const n of texto.replace(/, com as barras.*/, '').split(' e ')) {
          if (!/^[\p{L}_][\p{L}\d_]*([.[].*)?$/u.test(n)) continue;
          const vs = caminho(s, n);
          const conhecido = /[.[]/.test(n) || s.desenhos.some((d) => d.id === Number(id) && d.nomes.includes(n));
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
        const [, x, y] = /^o(\d+)>o(\d+)/.exec(resto[0]);
        const o = s.montao[x];
        const dentro = (v, n) => ehRef(v) && (v.ref === Number(y) || (n < 3 && [...(s.montao[v.ref]?.itens ?? []), ...(s.montao[v.ref]?.entradas ?? []).flat()].some((z) => dentro(z, n + 1))));
        // um objeto que guarda os dois também é uma ligação entre eles
        const liga = (z) => [x, y].every((n) => Object.values(z.campos ?? {}).some((v) => v.ref === Number(n)));
        if (o && ![...Object.values(o.campos ?? {}), ...(o.itens ?? [])].some((v) => dentro(v, 0) || (ehRef(v) && Object.values(s.montao[v.ref]?.campos ?? {}).some((z) => dentro(z, 1)))) && !Object.values(s.montao).some(liga)) falhou('seta', `do ${x} para o ${y}`);
      } else if (tipo === 'liga' && s.montao[id]?.campos && resto.length === 1) {
        if (!/^\d+$/.test(resto[0]) && !ehRef(s.montao[id].campos[resto[0]])) falhou('seta', `${resto[0]} do ${id} não leva a ninguém`);
      }
    }
  });
  return { p, momentos: evs.length, falhas };
}

parentPort.on('message', async (p) => parentPort.postMessage(await olhar(p).catch((e) => ({ p, erro: String(e.stack ?? e).split('\n').slice(0, 2).join(' ') }))));
parentPort.postMessage(null);
