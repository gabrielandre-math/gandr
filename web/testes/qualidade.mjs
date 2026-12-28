#!/usr/bin/env node
// O que atrapalha quem assiste, medido sem navegador: olha uns 40 momentos de cada programa do
// catálogo, no computador e no telefone, e conta em quantos programas e em quantos momentos
// aparece cada defeito. Falha quando um total passa do que está anotado em qualidade.json.
//   sh web/montar.sh && node web/testes/qualidade.mjs [familia ou pedaço do nome]
//   --quais=letra     os programas que têm esse defeito, com o primeiro momento de cada tela
//   --json=saida      todos os defeitos de todos os programas
//   --anotar          guarda os totais de agora como o novo teto
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { availableParallelism, tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads';

const web = join(import.meta.dirname, '..');
const catalogo = join(import.meta.dirname, 'catalogo');
const teto = join(import.meta.dirname, 'qualidade.json');
const MOMENTOS = 40;
const MEDIDAS = {
  letra: 'letra pequena com a cena quase vazia',
  seta: 'ligação que passa por dentro de outra peça',
  ponta: 'ponta de seta tapada',
  escondida: 'variável da linha que não está na cena',
  some: 'variável que some no passo que a usa',
  forma: 'estrutura que troca de forma sem crescer',
  lugar: 'estrutura que troca de lugar sem crescer',
  passa: 'variável que passa para outra estrutura e troca de lugar',
  cortado: 'texto cortado com espaço do lado',
  apertado: 'texto maior do que a caixa dele',
  voa: 'no meio do gesto, texto fora da tela',
  sobre: 'textos ou caixas um em cima do outro',
  quebrado: 'vetor de até 8 casas em mais de uma linha',
  texto: 'estrutura que a linha usa virou uma linha de texto',
  janela: 'casa lida ou escrita fora da parte à vista',
  miuda: 'letra miúda na estrutura que a linha usa',
  pulsa: 'estrutura que muda de tamanho sem crescer',
  menor: 'estrutura principal com letra menor que as outras e lugar vazio',
  cede: 'estrutura em uso recolhida ou miúda, e outra parada com mais área',
};

if (isMainThread) {
  const opcao = (n) => process.argv.find((a) => a.startsWith(`--${n}=`))?.split('=')[1];
  const quais = process.argv.slice(2).filter((a) => !a.startsWith('--'));
  const pasta = mkdtempSync(join(tmpdir(), 'qualidade-'));
  const motor = join(pasta, 'motor.mjs');
  await createRequire(join(web, 'ui/package.json'))('esbuild').build({
    stdin: { contents: ['acontecimentos', 'arranjo', 'cena', 'gravar', 'letras', 'rastro'].map((n) => `export * from './${n}';`).join(''), resolveDir: join(web, 'ui/src/imersivo'), loader: 'ts' },
    bundle: true, format: 'esm', outfile: motor, logLevel: 'error',
  });
  const fila = readdirSync(catalogo).flatMap((d) => readdirSync(join(catalogo, d)).filter((f) => f.endsWith('.gandr')).map((f) => `${d}/${f.slice(0, -6)}`)).filter((p) => !quais.length || quais.some((q) => p.includes(q)));
  const total = fila.length;
  const dos = {};
  await Promise.all(Array.from({ length: Math.min(4, availableParallelism(), total) }, () => new Promise((ok, erro) => {
    const w = new Worker(import.meta.filename, { workerData: { motor } });
    const proximo = () => (fila.length ? w.postMessage(fila.shift()) : w.terminate().then(ok));
    w.on('error', erro).on('message', (r) => {
      if (r) dos[r.p] = r;
      proximo();
    });
  })));
  rmSync(pasta, { recursive: true, force: true });
  const programas = Object.keys(dos).sort();
  const erros = programas.filter((p) => dos[p].erro);
  for (const p of erros) console.error(`FALHOU ${p}: ${dos[p].erro}`);
  // de cada medida e tela: em quantos programas e em quantos momentos
  const totais = Object.fromEntries(Object.keys(MEDIDAS).map((k) => [k, Object.fromEntries(['computador', 'telefone'].map((t) => {
    const ns = programas.map((p) => dos[p].achou?.[t]?.[k]?.[0] ?? 0);
    return [t, [ns.filter(Boolean).length, ns.reduce((a, b) => a + b, 0)]];
  }))]));
  const quer = opcao('quais');
  if (quer) for (const p of programas) {
    const xs = ['computador', 'telefone'].flatMap((t) => (dos[p].achou?.[t]?.[quer] ? [`${t} ${dos[p].achou[t][quer][0]}x, ${dos[p].achou[t][quer][1]}`] : []));
    if (xs.length) console.log(`${p}\n   ${xs.join('\n   ')}`);
  }
  if (opcao('json')) writeFileSync(opcao('json'), JSON.stringify(Object.fromEntries(programas.map((p) => [p, dos[p].achou])), null, 1));
  const antes = existsSync(teto) ? JSON.parse(readFileSync(teto, 'utf8')) : {};
  const inteiro = !quais.length;
  let piorou = 0;
  console.log(`${'programas (momentos)'.padEnd(66)}${'computador'.padEnd(26)}telefone`);
  for (const [k, nome] of Object.entries(MEDIDAS)) {
    const colunas = ['computador', 'telefone'].map((t) => {
      const [n, v] = totais[k][t];
      const [tn, tv] = antes[k]?.[t] ?? [Infinity, Infinity];
      const passou = inteiro && (n > tn || v > tv);
      if (passou) piorou++;
      return `${n} (${v})${inteiro && antes[k] && (n !== tn || v !== tv) ? `, era ${tn} (${tv})${passou ? ' !' : ''}` : ''}`.padEnd(26);
    });
    console.log(`${`${k}: ${nome}`.padEnd(66)}${colunas.join('')}`);
  }
  console.log(`${total} programas`);
  if (process.argv.includes('--anotar') && inteiro) writeFileSync(teto, `${JSON.stringify(totais).replace(/"(\w+)":\{"c/g, '\n"$1":{"c').replace(/\}\}$/, '}\n}')}\n`);
  else if (piorou) console.error(`FALHOU ${piorou} medidas passaram do teto (web/testes/qualidade.json)`);
  process.exit(erros.length || (piorou && !process.argv.includes('--anotar')) ? 1 : 0);
}

const m = await import(pathToFileURL(workerData.motor).href);
const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist/gandr.wasm'))));
const TELAS = { computador: [m.telaDoPalco(1440, 860), 13], telefone: [m.telaDoPalco(390, 780), 9] };

/** A letra que já se lê sem esforço em cada tela, pela menor que se aceita nela. */
const FOLGADA = { 13: 16, 9: 10.5 };

const medir = (s, t) => s.length * t * 0.55;
const temLetra = (a) => a.texto && a.alfa > 0.3;
const ehPeca = (a) => a.forma === 'bloco' || a.forma === 'disco';
/** Esquerda, direita, cima e baixo do que a peça ocupa. */
const cercoDe = (a) => {
  const [e, d, t, b] = m.espacoDe(a);
  // a letra não enche a linha dela inteira
  return a.forma === 'texto' ? [a.x - e, a.x + d, a.y - t * 0.72, a.y + b * 0.72] : [a.x - a.w / 2, a.x + a.w / 2, a.y - a.h / 2, a.y + a.h / 2];
};
/** O quanto dois cercos entram um no outro, no lado que entra menos. */
const entra = (a, b) => Math.min(Math.min(a[1], b[1]) - Math.max(a[0], b[0]), Math.min(a[3], b[3]) - Math.max(a[2], b[2]));

/** De que estrutura a peça é, e se ela é uma casa. */
function donoDe(k) {
  const x = /^(casa|peca|letra|cena|recolhida):([^:]+)/.exec(k) ?? /^(chave):(?:casa|peca|par):(\d+)/.exec(k);
  return x ? [x[2], x[1]] : null;
}

/** As estruturas à vista: quantas casas, em quantas linhas e colunas, e o lugar de cada uma na tela. */
function estruturasDe(at) {
  const es = new Map();
  for (const [k, a] of at) {
    const dono = donoDe(k);
    if (!dono || !ehPeca(a) || a.alfa < 0.3 || dono[1] === 'chave') continue;
    const e = es.get(dono[0]) ?? { tipo: dono[1], n: 0, xs: new Set(), ys: new Set(), letra: Infinity, cerco: [Infinity, -Infinity, Infinity, -Infinity] };
    es.set(dono[0], e);
    const c = cercoDe(a);
    e.n++;
    if (a.texto) e.letra = Math.min(e.letra, a.tam);
    e.xs.add(Math.round(a.x));
    // as barras têm alturas diferentes, com o pé na mesma linha
    e.ys.add(Math.round(a.y + a.h / 2));
    e.cerco = [Math.min(e.cerco[0], c[0]), Math.max(e.cerco[1], c[1]), Math.min(e.cerco[2], c[2]), Math.max(e.cerco[3], c[3])];
  }
  return es;
}

/** O que está escrito na tela no instante `u` e sai pela beira dela. */
function foraDaTela(ts, tela) {
  for (const t of ts) {
    if (t.o !== 'txt' || t.a < 0.4 || !t.s.trim()) continue;
    const w = t.s.length * t.t * (t.f === 'm' ? 0.6 : 0.5);
    const x = t.x - (t.al === 'c' ? w / 2 : t.al === 'd' ? w : 0);
    if (x < -2 || x + w > tela.w + 2) return `"${t.s}"`;
  }
  return null;
}

/** Uma ponta de seta com outra peça desenhada em cima do meio dela. */
function pontaTapada(ts) {
  for (const [i, t] of ts.entries()) {
    if (t.o !== 'pol' || t.p.length !== 3 || t.a < 0.5) continue;
    // o meio da ponta, que é o que se vê dela
    const [x, y] = [0, 1].map((e) => t.p[0][e] * 0.5 + (t.p[1][e] + t.p[2][e]) * 0.25);
    const quem = ts.slice(i + 1).find((o) => o.a > 0.5 && o.c && (o.o === 'ret' ? x > o.x && x < o.x + o.w && y > o.y && y < o.y + o.h : o.o === 'cir' ? Math.hypot(x - o.x, y - o.y) < o.r : false));
    if (quem) return `em ${Math.round(x)},${Math.round(y)}`;
  }
  return null;
}

/** O pedaço do segmento que passa por dentro do cerco. */
function porDentro([ax, ay], [bx, by], [x0, x1, y0, y1]) {
  let [de, ate] = [0, 1];
  for (const [p, d, min, max] of [[ax, bx - ax, x0, x1], [ay, by - ay, y0, y1]]) {
    if (Math.abs(d) < 1e-9) {
      if (p <= min || p >= max) return 0;
      continue;
    }
    const [a, b] = [(min - p) / d, (max - p) / d].sort((i, j) => i - j);
    [de, ate] = [Math.max(de, a), Math.min(ate, b)];
  }
  return Math.max(0, ate - de) * Math.hypot(bx - ax, by - ay);
}

/** Em que passos cada estrutura entra na linha, para saber quais estão paradas em volta de um momento. */
function usosDasEstruturas(passos) {
  const usos = new Map();
  const vez = new Map();
  passos.forEach((p, i) => {
    const nomes = new Set(p.daLinha?.filter((n) => !p.soTamanho?.includes(n)));
    for (const d of p.desenhos) {
      // enquanto o corpo do laço roda com o mesmo item, ninguém olha para a coleção
      const mudou = d.daVez !== undefined && vez.get(d.id) !== d.daVez;
      vez.set(d.id, d.daVez);
      const usa = mudou || d.naVolta !== undefined || d.marcas?.lidas.length || d.marcas?.escritas.length || d.nomes.some((n) => nomes.has(n.split('.').pop())) || d.apontam?.some(([n]) => nomes.has(n.split('.').pop()));
      if (usa) (usos.get(d.id % 1e9) ?? usos.set(d.id % 1e9, []).get(d.id % 1e9)).push(i);
    }
  });
  const ordem = new Map(passos.map((p, i) => [p.passo, i]));
  const volta = Math.max(6, Math.round(passos.length * 0.04));
  return (p, id) => {
    const i = ordem.get(p.passo) ?? 0;
    return !(usos.get(id % 1e9) ?? []).some((x) => Math.abs(x - i) <= volta);
  };
}

function olharMomento(arranjo, e, codigo, vista, tela, minimo, antes, achou, parada) {
  const at = arranjo.atores(e.para);
  const cam = arranjo.camera(e.para);
  const zoom = Math.min(vista.w / cam.w, vista.h / cam.h);
  const px = zoom * (tela.aumento ?? 1);
  const pecas = [];
  const textos = [];
  const arestas = [];
  for (const [k, a] of at) {
    if (a.alfa < 0.3) continue;
    if (a.forma === 'aresta') arestas.push([k, a]);
    else if (a.forma === 'texto') a.texto.trim() && textos.push([k, a, cercoDe(a)]);
    else if (ehPeca(a)) pecas.push([k, a, cercoDe(a)]);
  }
  const estruturas = estruturasDe(at);

  // a letra dos valores, quando sobra lugar
  const letras = pecas.filter(([k, a]) => temLetra(a) && !k.startsWith('var:') && !k.startsWith('chamada')).map(([k, a]) => [a.tam * px, k, a.texto]);
  for (const [k, a] of textos) if (k.startsWith('valor:')) letras.push([a.tam * px, k, a.texto]);
  const menor = letras.sort((a, b) => a[0] - b[0])[0];
  let livre = 0;
  {
    // o que as estruturas, as caixas e os nomes cercam, numa malha; o alto é da conta
    const [N, M] = [32, 24];
    const cheia = new Uint8Array(N * M);
    const cercos = [...[...estruturas.values()].map((x) => x.cerco), ...pecas.filter(([k]) => !donoDe(k)).map((x) => x[2]), ...textos.map((x) => x[2])];
    const [x0, y0, w, h] = [cam.x - vista.w / zoom / 2, cam.y - vista.h / zoom / 2, vista.w / zoom, vista.h / zoom];
    for (const [a, b, c, d] of cercos)
      for (let j = Math.max(0, Math.floor(((c - y0) / h) * M)); j < Math.min(M, Math.ceil(((d - y0) / h) * M)); j++)
        for (let i = Math.max(0, Math.floor(((a - x0) / w) * N)); i < Math.min(N, Math.ceil(((b - x0) / w) * N)); i++) cheia[j * N + i] = 1;
    const doAlto = Math.round((130 / h) * M);
    livre = 1 - cheia.subarray(doAlto * N).reduce((a, b) => a + b, 0) / (N * (M - doAlto));
    if (livre > 0.35 && menor?.[0] < minimo) achou('letra', `${menor[0].toFixed(1)} px em ${menor[1]} "${menor[2]}", ${Math.round(livre * 100)}% livre`);
  }

  // o que a linha usa está na tela, grande e com a casa da vez à vista
  if (!e.para.fim) {
    const p = e.para.passo;
    const daqui = new Set(codigo.slice(...e.trecho).replace(/"[^"]*"/g, '').match(/[\p{L}_][\p{L}\d_]*/gu) ?? []);
    const soTamanho = new Set(p.soTamanho);
    const seguros = new Set(m.variaveisDe(p).filter((v) => daqui.has(v.nome) && m.ehRef(v.valor)).map((v) => `o${v.valor.ref}`));
    const usa = (d) => d.daVez !== undefined || d.naVolta !== undefined || d.marcas?.lidas.length || d.marcas?.escritas.length || d.nomes.some((n) => daqui.has(n.split('.').pop())) || (d.cena && seguros.size > 0 && d.cena.pecas.some((q) => seguros.has(q.chave)));
    const tamanhoDe = new Map();
    for (const [z, k] of letras) {
      const dono = donoDe(k)?.[0];
      if (dono) tamanhoDe.set(dono, Math.min(tamanhoDe.get(dono) ?? Infinity, z));
    }
    for (const d of p.desenhos) {
      const casas = [...(d.marcas?.lidas ?? []), ...(d.marcas?.escritas ?? [])];
      if (d.espera || !usa(d)) continue;
      const linha = at.get(`recolhida:${d.id}`);
      if (linha) achou('texto', `${d.nomes[0] ?? d.forma} "${linha.texto}"`);
      const z = Math.min(...[d.id, d.id + 1e9].map((id) => tamanhoDe.get(String(id)) ?? Infinity));
      if (z < minimo) achou('miuda', `${z.toFixed(1)} px em ${d.nomes[0] ?? d.forma}`);
      // a que a linha usa não é a menor da tela enquanto sobra lugar
      const outra = Math.max(...[...tamanhoDe].map(([id, t]) => (Number(id) % 1e9 === d.id % 1e9 ? 0 : t)), ...pecas.map(([k, a]) => (k.startsWith('var:') && a.texto ? a.tam * px : 0)));
      if (z < FOLGADA[minimo] && z < outra * 0.83 && livre > 0.5) achou('menor', `${z.toFixed(1)} px em ${d.nomes[0] ?? d.forma}, e ${outra.toFixed(1)} em outra, ${Math.round(livre * 100)}% livre`);
      if ((linha || z < FOLGADA[minimo]) && !d.nomes.every((n) => soTamanho.has(n.split('.').pop()))) {
        const areaDe = (id) => { const x = estruturas.get(String(id)); return x && x.tipo !== 'recolhida' ? (x.cerco[1] - x.cerco[0]) * (x.cerco[3] - x.cerco[2]) : 0; };
        const minha = Math.max(areaDe(d.id), areaDe(d.id + 1e9), areaDe(d.id - 1e9));
        const outra = p.desenhos.filter((o) => o.id % 1e9 !== d.id % 1e9 && !d.grade?.includes(o.id) && !o.grade?.includes(d.id) && parada(p, o.id)).sort((x, y) => areaDe(y.id) - areaDe(x.id))[0];
        if (outra && (minha || linha) && areaDe(outra.id) > minha * 1.1) achou('cede', `${linha ? 'recolhida' : `${z.toFixed(1)} px`} em ${d.nomes[0] ?? d.forma}, e ${outra.nomes[0] ?? outra.forma} parada com ${minha ? `${(areaDe(outra.id) / minha).toFixed(1)}x a área` : 'desenho'}`);
      }
      if (d.cena || linha || !estruturas.has(String(d.id)) || p.montao[String(d.id)]?.entradas) continue;
      const some = casas.find((t) => (d.forma === 'matriz' ? t[0] < d.grade.length && t[1] < (p.montao[String(d.grade[t[0]])]?.itens?.length ?? 0) && !at.has(`casa:${d.id}:${t[0]}:${t[1]}`) : t[0] < (p.montao[String(d.id)]?.itens?.length ?? 0) && !at.has(m.chaveDaCasa(d, p, e.para.pecas, 0, t[0]))));
      if (some) achou('janela', `${d.nomes[0] ?? d.forma}[${some.slice(0, -1)}]`);
    }
  }

  // as ligações
  for (const [k, a] of arestas) {
    // o desenho de um plano e a régua passam mesmo por cima dos pontos
    if (/^(plano|reta):/.test(k)) continue;
    const ps = a.pontos ?? [[a.x, a.y], [a.x2, a.y2]];
    const [p, q] = [ps[0], ps[ps.length - 1]];
    const perto = ([x, y], [x0, x1, y0, y1], folga) => x > x0 - folga && x < x1 + folga && y > y0 - folga && y < y1 + folga;
    for (const [c, b, cerco] of pecas) {
      if (b.texto === '•' || c === 'guardado' || perto(p, cerco, 16) || perto(q, cerco, 16)) continue;
      const dentro = ps.slice(1).reduce((n, r, i) => n + porDentro(ps[i], r, [cerco[0] + 5, cerco[1] - 5, cerco[2] + 5, cerco[3] - 5]), 0);
      if (dentro > Math.min(24, b.w * 0.3)) {
        achou('seta', `${k} por dentro de ${c} "${b.texto}"`);
        break;
      }
    }
  }

  // o que a linha usa
  const nomes = new Set(textos.flatMap(([, a]) => a.texto.split(/ e |[\s=,()[\]:←?]+/)));
  const cortados = [...nomes].filter((n) => n.endsWith('…') && n.length > 2).map((n) => n.slice(0, -1));
  const daLinha = new Set((codigo.slice(...e.trecho).replace(/"[^"]*"/g, '').match(/(?<![\p{L}\d_.])[\p{L}_][\p{L}\d_]*(?!\s*\()/gu) ?? []));
  const naoEsta = (v) => daLinha.has(v.nome) && v.nome !== 'isto' && v.nome !== '_' && !nomes.has(v.nome) && !cortados.some((n) => v.nome.startsWith(n)) && e.para.troca?.nome !== v.nome;
  if (!e.para.fim) {
    const agora = m.variaveisDe(e.para.passo);
    const v = agora.find(naoEsta);
    if (v) achou('escondida', `${v.nome} = ${v.valor.texto ?? `objeto ${v.valor.ref}`}`);
    // a do laço que acabou de fechar já não existe, mas a frase ainda fala dela; numa chamada quem fala é outra função
    const foi = /^(chama|devolve|volta)$/.test(e.tipo) ? null : m.variaveisDe(e.de.passo).find((x) => naoEsta(x) && !agora.some((y) => y.nome === x.nome));
    if (foi) achou('some', `${foi.nome} = ${foi.valor.texto ?? `objeto ${foi.valor.ref}`}`);
  }

  // a mesma estrutura, do mesmo tamanho, arrumada de outro jeito
  // o lugar é da variável: quando o nome passa para outra estrutura, é o lugar do nome que não pode mudar
  const nomeDela = new Map(e.para.passo.desenhos.flatMap((d) => (!d.cena && d.nomes?.length ? [[String(d.id), d.nomes.join()]] : [])));
  const agora = { estruturas, zoom, cam, px, nomes: nomeDela, passo: e.para.passo };
  if (antes) {
    const naTela = (c, x) => [(((x[0] + x[1]) / 2 - c.cam.x) * c.zoom) / vista.w, (((x[2] + x[3]) / 2 - c.cam.y) * c.zoom) / vista.h];
    for (const [id, x] of estruturas) {
      const y = antes.estruturas.get(id);
      if (!y || (x.tipo === y.tipo && x.n !== y.n)) continue;
      const vetor = x.tipo !== 'cena' && x.tipo !== 'recolhida';
      if ((x.tipo === 'recolhida') !== (y.tipo === 'recolhida') || (vetor && y.tipo !== 'recolhida' && y.tipo !== 'cena' && (x.xs.size !== y.xs.size || x.ys.size !== y.ys.size))) {
        achou('forma', `${id}: ${y.tipo} ${y.ys.size}x${y.xs.size}, agora ${x.tipo} ${x.ys.size}x${x.xs.size}`);
        continue;
      }
      const vezes = (x.letra * px) / (y.letra * antes.px);
      if (vezes < 0.8 || vezes > 1.25) achou('pulsa', `${id}: letra de ${(y.letra * antes.px).toFixed(1)} px para ${(x.letra * px).toFixed(1)}`);
      if (cam.passeia || antes.cam.passeia) continue;
      const [p, q] = [naTela(agora, x.cerco), naTela(antes, y.cerco)];
      if (nomeDela.get(id) !== antes.nomes.get(id)) continue;
      if (Math.abs(p[0] - q[0]) > 0.25 || Math.abs(p[1] - q[1]) > 0.25) achou('lugar', `${id}: de ${q.map((n) => n.toFixed(2))} para ${p.map((n) => n.toFixed(2))}`);
    }
    // o que só tem um nome, dos dois lados: com dois nomes ao mesmo tempo ela já está no lugar do outro
    for (const [id, nome] of nomeDela) {
      const era = [...antes.nomes].find(([, n]) => n === nome)?.[0];
      const [x, y] = [estruturas.get(id), antes.estruturas.get(era)];
      if (era === undefined || era === id || !x || !y || x.tipo !== y.tipo || x.n !== y.n || cam.passeia || antes.cam.passeia) continue;
      const [p, q] = [naTela(agora, x.cerco), naTela(antes, y.cerco)];
      // `isto.itens` de outro objeto está no cartão dele: quem mudou foi o objeto
      const donoDaColecao = (id, p) => nome.includes('.') && Object.keys(p.montao).find((o) => Object.values(p.montao[o].campos ?? {}).some((v) => v.ref === Number(id)));
      if (nome.includes('.') && donoDaColecao(id, e.para.passo) !== donoDaColecao(era, antes.passo)) continue;
      if (Math.abs(p[0] - q[0]) > 0.25 || Math.abs(p[1] - q[1]) > 0.25) achou('passa', `${nome}: de ${q.map((n) => n.toFixed(2))} para ${p.map((n) => n.toFixed(2))}`);
    }
  }

  // textos cortados e apertados
  const todos = [...pecas, ...textos];
  const beira = [cam.x - vista.w / zoom / 2, cam.x + vista.w / zoom / 2];
  for (const [k, a, c] of todos) {
    if (!temLetra(a)) continue;
    const larg = Math.max(...a.texto.split('\n').map((t) => t.length)) * a.tam * (a.mono ? 0.6 : 0.52);
    if (ehPeca(a) && larg > a.w - (a.forma === 'disco' ? a.w * 0.04 : 5)) achou('apertado', `${k} "${a.texto}"`);
    if (!a.texto.includes('…') || /^(faixa|saida)/.test(k)) continue;
    // cabem mais quatro letras de algum lado?
    const falta = 4 * a.tam * 0.6;
    const livre = (x0, x1) => x0 >= beira[0] && x1 <= beira[1] && !todos.some(([o, , b]) => o !== k && entra([x0, x1, c[2] + 2, c[3] - 2], b) > 0);
    if (livre(c[1] + 6, c[1] + 6 + falta) || livre(c[0] - 6 - falta, c[0] - 6)) achou('cortado', `${k} "${a.texto}"`);
  }

  // uma coisa em cima da outra
  // nos andares, as variáveis de cada chamada também ficam escritas no cartão dela
  const andares = [...at.keys()].some((k) => k.startsWith('andar:'));
  const doCartao = (k) => /^(valor|campo|classe|coluna|devolveu|quadro|titulo|texto|andar):/.test(k) || (andares && /^(nome|var):/.test(k));
  busca: for (let i = 0; i < textos.length; i++) {
    const [k, a, c] = textos[i];
    if (k.startsWith('plano:')) continue;
    for (let j = 0; j < i; j++) if (entra(c, textos[j][2]) > a.tam * 0.12) {
      achou('sobre', `${k} "${a.texto}" e ${textos[j][0]} "${textos[j][1].texto}"`);
      break busca;
    }
    if (!doCartao(k)) for (const [o, b, d] of pecas) if (b.camada > -1 && entra(c, d) > a.tam * 0.2 && !(o.startsWith('no:') && !b.texto && c[0] >= d[0] && c[1] <= d[1] && c[2] >= d[2] && c[3] <= d[3])) {
      achou('sobre', `${k} "${a.texto}" e ${o} "${b.texto}"`);
      break busca;
    }
  }
  achar: for (let i = 0; i < pecas.length; i++)
    for (let j = 0; j < i; j++) if (entra(pecas[i][2], pecas[j][2]) > 6 && !/^(plano|reta)/.test(pecas[i][0] + pecas[j][0]) && ![pecas[i], pecas[j]].some(([k, b]) => k.startsWith('no:') && !b.texto)) {
      achou('sobre', `${pecas[i][0]} "${pecas[i][1].texto}" e ${pecas[j][0]} "${pecas[j][1].texto}"`);
      break achar;
    }

  // um vetor curto em mais de uma linha
  for (const [id, x] of estruturas) if ((x.tipo === 'casa' || x.tipo === 'peca' || x.tipo === 'letra') && x.n > 2 && x.n <= 8 && x.ys.size > 1 && x.xs.size > 1 && e.para.passo.desenhos.find((d) => String(d.id) === id)?.forma !== 'matriz' && !e.para.passo.montao[id]?.entradas) achou('quebrado', `${id}: ${x.ys.size}x${x.xs.size}`);
  return agora;
}

async function olhar(p) {
  const arquivo = join(catalogo, `${p}.gandr`);
  const codigo = readFileSync(arquivo, 'utf8');
  const entrada = arquivo.replace('.gandr', '.entrada');
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, existsSync(entrada) ? readFileSync(entrada, 'utf8') : '', 0, 7);
  if (!r.compilou || !r.total) return { p, erro: 'não compila' };
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const evs = m.acontecimentos(trecho);
  const linhas = m.linhasDe(trecho);
  const parada = usosDasEstruturas(m.passosComFim(trecho));
  const tudo = {};
  for (const [onde, [tela, minimo]] of Object.entries(TELAS)) {
    const vista = m.vistaDe(tela);
    const arranjo = m.arranjar(m.passosComFim(trecho), vista);
    const deles = (tudo[onde] = {});
    let antes = null;
    const quantos = Math.min(MOMENTOS, evs.length);
    for (let n = 0; n < quantos; n++) {
      const i = quantos < 2 ? 0 : Math.round((n * (evs.length - 1)) / (quantos - 1));
      const e = evs[i];
      const ja = new Set();
      antes = olharMomento(arranjo, e, linhas(e.arquivo)[e.linha - 1] ?? '', vista, tela, minimo, antes, (k, o) => {
        if (ja.has(k)) return;
        ja.add(k);
        (deles[k] ??= [0, `${i + 1}/${evs.length}: ${o}`])[0]++;
      }, parada);
      const tapada = pontaTapada(m.quadro(arranjo, e, 1, '', { tema: m.TEMAS.escuro, tela, medir, semLegenda: true }));
      if (tapada) (deles.ponta ??= [0, `${i + 1}/${evs.length}: ${tapada}`])[0]++;
      if (n % 3 !== 1 || arranjo.camera(e.para).passeia) continue;
      for (const u of [0.35, 0.62]) {
        const o = foraDaTela(m.quadro(arranjo, e, u, '', { tema: m.TEMAS.escuro, tela, medir, semLegenda: true }), tela);
        if (o) {
          (deles.voa ??= [0, `${i + 1}/${evs.length}, em ${u}: ${o}`])[0]++;
          break;
        }
      }
    }
  }
  return { p, achou: tudo };
}

parentPort.on('message', async (p) => parentPort.postMessage(await olhar(p).catch((e) => ({ p, erro: String(e.stack ?? e).split('\n').slice(0, 2).join(' ') }))));
parentPort.postMessage(null);
