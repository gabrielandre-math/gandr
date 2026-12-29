// O modo imersivo em programas que ele nunca viu: os de testes/imersivo foram escritos por quem não conhecia o motor
// das cenas, com nomes inventados. Cada um tem de virar cena do começo ao fim, no computador e no telefone, sem
// número quebrado nem tela vazia, e terminar mostrando os valores certos. Depois, os programas de exemplos/
// passam pela mesma cena, sem os valores finais.
//
//   sh web/montar.sh
//   node web/testes/cenas.mjs [nome-do-programa]
import { readdirSync, readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const web = join(import.meta.dirname, '..');
const pedir = createRequire(join(web, 'ui/package.json'));
const pasta = mkdtempSync(join(tmpdir(), 'cenas-'));
await pedir('esbuild').build({
  stdin: { contents: ['acontecimentos', 'arranjo', 'cena', 'gravar', 'letras', 'rastro'].map((n) => `export * from './${n}';`).join('') + `export { atras, pelosVaos } from './desvio'; export { resumo } from '../paineis/usosDaGrade';`, resolveDir: join(web, 'ui/src/imersivo'), loader: 'ts' },
  bundle: true, format: 'esm', outfile: join(pasta, 'motor.mjs'), logLevel: 'error',
});
const m = await import(pathToFileURL(join(pasta, 'motor.mjs')).href);
rmSync(pasta, { recursive: true });
const { criarGandr } = createRequire(import.meta.url)(join(web, 'nucleo.js'));
const gandr = criarGandr(await WebAssembly.compile(readFileSync(join(web, 'dist/gandr.wasm'))));

let falhas = 0;
let total = 0;
function confere(cond, mensagem, detalhe) {
  total++;
  if (cond) return;
  falhas++;
  console.log(`FALHOU: ${mensagem}${detalhe === undefined ? '' : `\n  ${JSON.stringify(detalhe)}`}`);
}

const medir = (s, tam) => s.length * tam * 0.55;
const TELAS = { computador: m.telaDoPalco(1440, 860), telefone: m.telaDoPalco(390, 780) };
const semAspas = (s) => s.replace(/["`]/g, '');
/** Um número que virou NaN ou infinito num traço some da tela sem avisar. */
const quebrado = (tracos) => tracos.some((t) => Object.values(t).some((v) => (typeof v === 'number' && !Number.isFinite(v)) || (Array.isArray(v) && v.flat(3).some((x) => typeof x === 'number' && !Number.isFinite(x)))));

/** Dois nomes em negrito (índices, ponteiros e vértices) que ficaram um em cima do outro. */
function encostados(tracos) {
  const ns = tracos.filter((t) => t.o === 'txt' && t.f === 'm' && t.w === 700 && t.a > 0.3).map((t) => {
    const w = t.s.length * t.t * 0.6;
    return { s: t.s, x: t.x - (t.al === 'c' ? w / 2 : t.al === 'd' ? w : 0), w, y: t.y, h: t.t * 0.72 };
  });
  for (let i = 0; i < ns.length; i++)
    for (const b of ns.slice(i + 1)) {
      const a = ns[i];
      if (a.x < b.x + b.w - 1 && b.x < a.x + a.w - 1 && Math.abs(a.y - b.y) < Math.min(a.h, b.h)) return [a, b];
    }
  return null;
}

/** Um texto parado na cena que sai da tela, tem outro em cima ou some atrás de uma peça pintada depois dele. */
function cortado(tracos, tela) {
  const vistos = [];
  for (const t of tracos) {
    if (t.o === 'txt') {
      if (t.a < 0.3 || !t.s.trim()) continue;
      const w = t.f === 'm' ? t.s.length * t.t * 0.6 : medir(t.s, t.t);
      const c = { s: t.s, x: t.x - (t.al === 'c' ? w / 2 : t.al === 'd' ? w : 0), w, y: t.y - t.t * 0.72, h: t.t * 0.72 };
      if (c.x < -2 || c.x + c.w > tela.w + 2 || c.y < 0 || c.y + c.h > tela.h - tela.controles) return ['fora da tela', c];
      const b = vistos.find((b) => c.x < b.x + b.w - 2 && b.x < c.x + c.w - 2 && c.y < b.y + b.h - 1 && b.y < c.y + c.h - 1);
      if (b) return ['um em cima do outro', c, b];
      vistos.push(c);
    } else if (t.o === 'ret' || t.o === 'cir') {
      if (!t.c || t.tr || t.a < 0.3) continue;
      const q = t.o === 'ret' ? t : { x: t.x - t.r, y: t.y - t.r, w: 2 * t.r, h: 2 * t.r };
      const b = vistos.find((b) => q.x < b.x + b.w - 2 && b.x < q.x + q.w - 2 && q.y < b.y + b.h - 1 && b.y < q.y + q.h - 1);
      if (b) return ['atrás de uma peça', b, q];
    }
  }
  return null;
}

/** O nome de um objeto ou de um vértice atrás de uma peça, no meio do movimento. A placa da conta pode passar por cima. */
function encoberto(tracos) {
  const nomes = [];
  for (const t of tracos) {
    if (t.o === 'txt' && t.f === 'm' && t.w === 700 && t.a > 0.5) nomes.push({ s: t.s, x: t.x - (t.al === 'c' ? t.s.length * t.t * 0.3 : t.al === 'd' ? t.s.length * t.t * 0.6 : 0), w: t.s.length * t.t * 0.6, y: t.y - t.t * 0.6, h: t.t * 0.5 });
    if ((t.o !== 'ret' && t.o !== 'cir') || !t.c || t.a < 0.5 || t.r === 14 || t.r === 0) continue;
    const q = t.o === 'ret' ? t : { x: t.x - t.r, y: t.y - t.r, w: 2 * t.r, h: 2 * t.r };
    const n = nomes.find((n) => q.x < n.x + n.w - 2 && n.x < q.x + q.w - 2 && q.y < n.y + n.h && n.y < q.y + q.h);
    if (n) return [n, q];
  }
  return null;
}

/** Passa a execução inteira (ou `trechos` pedaços dela) pela cena, nas duas telas. `noFim` confere o último acontecimento. */
async function assistir(nome, codigo, entrada, trechos, noFim) {
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, entrada, 0, 7);
  if (!r.compilou || !r.total) return r;
  const fonte = m.fonteDe((de, quantos) => gandr.viagemCenas(de, quantos), r, codigo);
  let trecho = { ate: 0 };
  for (let n = 0; n < trechos && !trecho.acaba; n++) {
    const de = trecho.ate;
    trecho = await fonte.pedir(de);
    confere(trecho.de === de && trecho.ate > de, `${nome}: o trecho anda`, [trecho.de, trecho.ate]);
    const passos = m.passosComFim(trecho);
    const dobrada = passos.find((p) => p.quadros.some((q) => new Set(q.variaveis.map((v) => v.nome)).size < q.variaveis.length));
    confere(!dobrada, `${nome}: nenhuma variável aparece duas vezes`, dobrada?.linha);
    // um trecho inteiro dentro da biblioteca não tem linha do aluno
    if (!passos.length && n) continue;
    confere(passos.length > 0 && passos[0].passo >= de, `${nome}: nenhum passo de fora`, passos[0]?.passo);
    const evs = m.acontecimentos(trecho);
    const estranha = evs.find((e) => !(e.dura > 0) || !e.frase[0].trim() || /undefined|NaN|\[object/.test(e.frase.join('')));
    confere(evs.length > 0 && !estranha, `${nome}: toda frase diz alguma coisa`, estranha?.frase);
    const linhas = m.linhasDe(trecho);
    for (const [onde, tela] of Object.entries(TELAS)) {
      const arranjo = m.arranjar(passos, m.vistaDe(tela));
      const salto = Math.max(1, Math.floor(evs.length / 120));
      let vazia = null;
      for (let i = 0; i < evs.length; i += salto) {
        const e = evs[i];
        for (const u of [0, 0.25, 0.5, 0.75, 1]) {
          const t = m.quadro(arranjo, e, u, linhas(e.arquivo)[e.linha - 1] ?? '', { tema: m.TEMAS.escuro, tela, medir });
          if (quebrado(t)) confere(false, `${nome} (${onde}): número quebrado no acontecimento ${i}, em ${u}`, e.frase);
          const par = encostados(t);
          // (numa cena maior que a tela, os que estão fora dela não contam)
          const apagado = u === 1 && !arranjo.camera(e.de).passeia && !arranjo.camera(e.para).passeia && t.find((x) => x.o === 'txt' && x.f === 'm' && x.w === 700 && x.a < 0.5);
          if (apagado) confere(false, `${nome} (${onde}): o nome ${apagado.s} ficou escondido no acontecimento ${i}`, e.frase);
          const atras = encoberto(t);
          if (atras) confere(false, `${nome} (${onde}): nome atrás de uma peça no acontecimento ${i}, em ${u}`, [e.frase, atras]);
          const corte = u === 1 && cortado(t, tela);
          if (corte) confere(false, `${nome} (${onde}): texto cortado no acontecimento ${i}`, [e.frase, ...corte]);
          if (par) confere(false, `${nome} (${onde}): dois nomes um em cima do outro no acontecimento ${i}, em ${u}`, [e.frase, par]);
        }
        if (!arranjo.atores(e.para).size) vazia ??= [i, e.tipo, e.frase];
      }
      confere(!vazia, `${nome} (${onde}): a cena ficou vazia`, vazia);
      if (trecho.acaba) noFim?.(onde, arranjo, evs[evs.length - 1]);
    }
  }
  return { ...r, acaba: trecho.acaba };
}

// num grafo, o vértice em que o programa está acende, o que já passou fica marcado e a ligação aparece
{
  const codigo = `importar { Grafo, Fila } de estruturas;
var mapa = novo Grafo<inteiro>();
mapa.adicionarAresta(1, 2);
mapa.adicionarAresta(2, 3);
var esperando = novo Fila<inteiro>();
var ja = conjunto([1]);
var contador = 0;
esperando.enfileirar(1);
enquanto nao esperando.vazio() {
    var bairro = esperando.desenfileirar();
    contador += 1;
    para cada perto em mapa.vizinhos(bairro) {
        se nao ja.contem(perto) { ja.adicionar(perto); esperando.enfileirar(perto); }
    }
}
escreva(contador);
`;
  await assistir('grafo', codigo, '', 1, (onde, arranjo, fim) => {
    const discos = [...arranjo.atores(fim.para).values()].filter((a) => a.forma === 'disco');
    confere(discos.length === 3 && discos.every((a) => a.usado === 1 && !a.verde), `grafo (${onde}): no fim, os três vértices estão marcados`, discos.map((a) => [a.texto, a.usado, a.verde]));
  });
  const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, '', 0, 7);
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const arranjo = m.arranjar(m.passosComFim(trecho), m.vistaDe(TELAS.computador));
  const ev = m.acontecimentos(trecho).find((e) => e.frase[0].startsWith('perto recebe') && e.frase[0].includes('3'));
  const atores = [...arranjo.atores(ev.para)];
  const de = (t) => atores.find(([, a]) => a.forma === 'disco' && a.texto === t)?.[1];
  confere(de('2')?.verde === 1 && de('3')?.uso === 1 && de('1')?.usado === 1, 'grafo: acende o 2, aponta o 3 e o 1 fica marcado', atores.filter(([, a]) => a.forma === 'disco').map(([k, a]) => [k, a.verde, a.uso, a.usado]));
  confere(atores.some(([k, a]) => a.forma === 'aresta' && a.verde === 1 && /2.*>.*3|3.*>.*2/.test(k)), 'grafo: a ligação entre o 2 e o 3 acende');
  confere(atores.some(([k]) => /^vertice:\d+:bairro$/.test(k)) && !atores.some(([k]) => /^vertice:\d+:contador$/.test(k)), 'grafo: um contador não é tomado por vértice');
}

// a tabela que guarda vizinhos ganha o grafo ao lado, e os vértices não mudam de lugar quando uma ligação entra
{
  const codigo = `var ponte = [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
funcao liga(a: inteiro, b: inteiro) {
    ponte[a][b] = 1;
    ponte[b][a] = 1;
}
liga(0, 1);
liga(1, 2);
liga(2, 3);
var fui = [falso, falso, falso, falso];
funcao anda(ilha: inteiro) {
    fui[ilha] = verdadeiro;
    para outra em 0..4 {
        se ponte[ilha][outra] == 1 e nao fui[outra] { anda(outra); }
    }
}
anda(0);
escreva(fui);
`;
  const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, '', 0, 7);
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const lugares = trecho.passos.flatMap((p) => p.desenhos.filter((d) => d.rotulo === 'grafo de ponte').map((d) => d.cena.pecas.filter((q) => q.tipo === 'circulo').map((q) => `${q.chave} ${q.cx} ${q.cy}`).sort().join(' | ')));
  confere(lugares.length > 10 && new Set(lugares).size === 1, 'ilhas: cada vértice fica no mesmo lugar do começo ao fim', [...new Set(lugares)].slice(0, 2));
  await assistir('ilhas', codigo, '', 1, (onde, arranjo, fim) => {
    const discos = [...arranjo.atores(fim.para).values()].filter((a) => a.forma === 'disco');
    confere(discos.length === 4 && discos.every((a) => a.usado === 1), `ilhas (${onde}): no fim, as quatro estão marcadas`, discos.map((a) => [a.texto, a.usado]));
  });
}

// as frases de uma estrutura dizem o que a linha mudou na memória, e não o que mudou no desenho
{
  const codigo = `classe Elo {
    letra: texto;
    antes: Elo? = nulo;
    depois: Elo? = nulo;
    construtor(letra: texto) { isto.letra = letra; }
}
classe Fio {
    ponta: Elo? = nulo;
    rabo: Elo? = nulo;
    prender(letra: texto) {
        var e_ = novo Elo(letra);
        se isto.rabo == nulo { isto.ponta = e_; isto.rabo = e_; retorna; }
        e_.antes = isto.rabo;
        isto.rabo!.depois = e_;
        isto.rabo = e_;
    }
}
classe Vaga { linha: inteiro; preco: inteiro; construtor(linha: inteiro, preco: inteiro) { isto.linha = linha; isto.preco = preco; } }
var fio = novo Fio();
fio.prender("a");
fio.prender("b");
fio.prender("c");
var vagas = [novo Vaga(1, 9), novo Vaga(2, 4)];
var guarda_ = vagas[0];
vagas[0] = vagas[1];
vagas[1] = guarda_;
escreva(vagas[0].preco);
vagas[0] = vagas[1];
para _ em 0..2 { fio.prender("d"); }
`;
  const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, '', 0, 7);
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const frases = m.acontecimentos(trecho).map((e) => e.frase.join('').trim());
  confere(frases.includes('e_.antes agora aponta para Elo "b".') && frases.includes('depois de b agora aponta para Elo "c".') && frases.includes('rabo agora aponta para Elo "c".'), 'fio: cada linha diz o campo que mudou', frases.slice(0, 40));
  confere(frases.includes('Guarda em guarda_ Vaga(1, 9) da posição 0.') && frases.includes('vagas[0] agora guarda Vaga(1, 9).'), 'vagas: a frase diz qual objeto foi para a casa', frases.filter((f) => /vaga/i.test(f)));
  const falsas = frases.filter((f) => /trocaram|trocam de|desfez|mesmo grupo|raiz da árvore|^_ |entrou no (começo|fim)|continuou|continua/.test(f));
  confere(!falsas.length, 'fio: nenhuma frase sobre o desenho', falsas);
}

// cada volta de um laço é um lugar para onde se pode pular, em qualquer tipo de laço
{
  const codigo = `var n = 5;
enquanto n > 2 { n = n - 1; }
para i em 0..3 { n += i; }
repita { n = n - 1; } ate n < 3;
para cada x em [4, 5] { n += x; }
`;
  const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, '', 0, 7);
  const evs = m.acontecimentos(await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0));
  const porLinha = [2, 3, 4, 5].map((l) => evs.filter((e) => e.volta && e.linha === l).length);
  // a primeira volta do `repita` não tem pergunta antes dela
  confere(porLinha.join() === '3,3,2,2', 'as voltas de cada laço são contadas', porLinha);
}

// quem aponta para uma casa, o trecho que ainda conta e as letras lidas
{
  const atoresDe = async (codigo, quem, onde = 'computador') => {
    const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, '', 0, 7);
    const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
    const arranjo = m.arranjar(m.passosComFim(trecho), m.vistaDe(TELAS[onde]));
    return m.acontecimentos(trecho).filter(quem).map((e) => ({ e, atores: [...arranjo.atores(e.para)], arranjo }));
  };
  const nomes = (atores) => atores.filter(([k]) => k.startsWith('indice:')).map(([k]) => k.split(':').at(-1)).sort();
  const soltas = (atores) => atores.filter(([k]) => k.startsWith('var:')).map(([k]) => k.slice(4));
  const procurar = `funcao procurar(gavetas, chave) {
    var de = 0;
    var fora = tamanho(gavetas);
    enquanto de < fora {
        var m = (de + fora) / 2;
        se gavetas[m] < chave { de = m + 1; } senao { fora = m; }
    }
    retorna de;
}
var movel = ["anil", "bege", "cinza", "preto", "verde"];
escreva(procurar(movel, "vinho"));
`;
  const voltas = await atoresDe(procurar, (e) => e.linha === 4);
  confere(voltas.length >= 3 && voltas.every((v) => ['de', 'fora'].every((n) => nomes(v.atores).includes(n) && !soltas(v.atores).includes(n))), 'limites: apontam em toda volta, sem virar caixa', voltas.map((v) => nomes(v.atores)));
  const apagadas = (atores) => atores.filter(([k, a]) => k.startsWith('peca:') && a.apagado > 0.5).length;
  confere(apagadas(voltas[0].atores) === 0 && voltas.some((v) => apagadas(v.atores) >= 3), 'limites: o que saiu do trecho fica apagado', voltas.map((v) => apagadas(v.atores)));

  const letras = await atoresDe('var fruta = "uva";\nvar n = 0;\npara cada letra em fruta {\n    se letra == `v` { n += 1; }\n}\n', (e) => e.linha === 4);
  confere(letras.length >= 3 && letras.every((v) => nomes(v.atores).includes('letra') && v.atores.filter(([k]) => k.startsWith('letra:fruta:')).length === 3), 'letras: o texto abre e a letra da volta aponta', letras.map((v) => v.atores.map(([k]) => k)));

  const ultima = await atoresDe('funcao girar(copos, a, b) {\n    var mao = copos[a];\n    copos[a] = copos[b];\n    copos[b] = mao;\n}\nvar mesa = ["rum", "cha", "mel"];\ngirar(mesa, 0, 2);\n', (e) => e.linha === 4 && e.tipo !== 'volta');
  confere(ultima.length > 0 && ultima.every((v) => nomes(v.atores).join() === 'a,b' && soltas(v.atores).join() === 'mao'), 'última linha da função: quem apontava continua apontando', ultima.map((v) => v.atores.map(([k]) => k)));

  const [conta] = await atoresDe('classe Piso {\n    publico lajes = [[1, 2], [3, 4]];\n    publico olhar(k: inteiro) { se isto.lajes[k / 2][k % 2] == 2 { escreva("dois"); } }\n}\nvar sala = novo Piso();\nsala.olhar(1);\n', (e) => e.tipo === 'compara');
  const meio = (e) => JSON.stringify(m.quadro(conta.arranjo, e, 0.4, '', { tema: m.TEMAS.escuro, tela: TELAS.computador, medir }));
  confere(conta.e.usa?.length === 1 && meio(conta.e) !== meio({ ...conta.e, usa: [] }), 'conta: a casa de posição calculada foi lida e acende', conta.e.usa);
}

// a condição se responde uma pergunta por vez, com os valores; a conta aparece aberta; e a linha é a de quem recebe
{
  const contar = async (codigo, entrada = '') => {
    const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, entrada, 0, 7);
    if (!r.compilou) confere(false, 'os programas das contas compilam', [codigo, r.diagnosticos]);
    const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
    const evs = m.acontecimentos(trecho);
    for (const [onde, tela] of Object.entries(TELAS)) {
      const arranjo = m.arranjar(m.passosComFim(trecho), m.vistaDe(tela));
      for (const e of evs)
        for (const u of [0.8, 1]) {
          const t = m.quadro(arranjo, e, u, '', { tema: m.TEMAS.escuro, tela, medir });
          const corte = cortado(t.filter((x) => x.o === 'txt'), tela);
          // a linha de cada pergunta fica legível, também no telefone
          const miuda = u === 0.8 && t.find((x) => x.o === 'txt' && x.s === 'Sim' && x.t * (tela.aumento ?? 1) < 11);
          confere(!corte && !quebrado(t) && !miuda, `contas (${onde}): a faixa cabe e ninguém fica em cima de ninguém, em ${u}`, [e.frase, corte ?? miuda]);
        }
    }
    return { evs, frases: evs.map((e) => e.frase.join('')) };
  };
  const tem = (frases, s) => confere(frases.some((f) => f.includes(s)), `a cena diz "${s}"`, frases);
  {
    const { evs, frases } = await contar(`var potes = [4, 9, 2];
var aberto = [falso, verdadeiro, falso];
var bola = -1;
enquanto bola + 1 < 3 e (bola < 0 ou potes[bola] > 3) {
    bola++;
    se nao aberto[bola] e potes.contem(bola + 2) { escreva("abre", bola); }
}
se potes[2] % 2 == 0 { escreva("par"); }
`);
    tem(frases, '0 é menor que 3? Sim. E -1 é menor que 0? Sim. O resto da condição não é testado. Então o laço continua.');
    tem(frases, 'aberto[1] é falso? Não. O resto da condição não é testado. Então não entra no se.');
    tem(frases, 'aberto[2] é falso? Sim. E 4 está em potes? Sim. Então entra no se.');
    tem(frases, '2 dividido por 2 deixa resto 0? Sim.');
    // quatro olhadas no enquanto (2, 3, 3 e 1 comparações) e a do resto
    // (três delas com `potes[bola]`)
    tem(frases, 'Foram 10 comparações (3 com itens de vetor).');
    confere(!frases.some((f) => /potes\[bola|\be nao\b/.test(f)), 'a pergunta não vem em código', frases);
    const e = evs.find((x) => x.linhas?.length === 2 && x.linhas[0].texto === 'nao aberto[2]');
    confere(e?.linhas[0].fecho === 'Sim' && e.linhas[1].junta === 'e' && e.linhas[1].fecho === 'Sim', 'a faixa tem uma linha por pergunta', e?.linhas);
  }
  {
    const { evs, frases } = await contar(`funcao caixa(lado: inteiro, alto: inteiro): inteiro { retorna lado * alto; }
var gotas = 0;
repita { gotas += 2; } ate gotas > 3;
var volumes: inteiro[] = [];
var maior = 0;
maior = caixa(gotas, 5);
volumes.adicionar(maior + gotas);
var chave = 6 & 3;
escolha chave { caso 2: escreva("dois"); padrao: escreva("outro"); }
volumes[0] = 24;
escreva(" ".repetir(3), fim: "");
`);
    tem(frases, '2 é maior que 3? Não. Então o laço continua.');
    tem(frases, '4 é maior que 3? Sim. Então o laço termina.');
    tem(frases, '4 vezes 5 dá 20.');
    tem(frases, '20 mais 4 dá 24.');
    tem(frases, 'volumes[0] continua com o valor 24.');
    tem(frases, 'Entra no caso 2.');
    tem(frases, 'O programa escreve 3 espaços.');
    const bits = evs.find((x) => x.linhas?.[0]?.bits)?.linhas[0].bits;
    confere(bits?.join() === '0110,0011,0010', 'a conta de bits vem em binário, alinhada', bits);
    const guarda = evs.find((x) => x.frase[0].includes('recebe o resultado 20 e guarda em maior'));
    confere(guarda?.linha === 6, 'quem recebe o valor de uma chamada é a linha de quem chamou', [guarda?.linha, guarda?.frase]);
  }
  {
    // um nome curto não é trocado no meio de outro, e só troca quem foi comparado
    const { frases } = await contar(`var caderno = {"n": 1};
var n = 3;
se caderno.contem("n") { n = 4; }
var fichas = [8, 5, 6];
var limite = 7;
se fichas[1] < limite { fichas[0], fichas[1] = fichas[1], fichas[0]; }
se fichas[1] > fichas[2] { fichas[1], fichas[2] = fichas[2], fichas[1]; }
var perto = 2.0 / 3.0;
`);
    tem(frases, '5 é menor que 7? Sim. Então as posições 0 e 1 trocam de valor.');
    tem(frases, '8 é maior que 6? Sim. Então eles trocam de lugar.');
    tem(frases, '0.6667');
    confere(!frases.some((f) => /cader\d/.test(f) || /\d\.\d{5,}/.test(f)), 'nenhum nome partido e nenhum número com muitas casas', frases);
  }
}

// a frase diz o que aconteceu, e nunca outra coisa: um programa pequeno para cada regra
{
  const contar = async (codigo, entrada = '') => {
    const r = gandr.viagemGravar({ arquivos: { 'programa.gandr': codigo }, principal: 'programa.gandr' }, entrada, 0, 7);
    if (!r.compilou) confere(false, 'os programas das frases compilam', [codigo, r.diagnosticos]);
    const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
    const evs = m.acontecimentos(trecho);
    return { evs, trecho, frases: evs.map((e) => e.frase.join('').replace(/\s+/g, ' ').trim()) };
  };
  const tem = (frases, f, como = f) => confere(frases.some((x) => x.includes(f)), `frases: ${como}`, frases);
  const nao = (frases, re, como) => confere(!frases.some((x) => re.test(x)), `frases: ${como}`, frases.filter((x) => re.test(x)));
  {
    // cada chamada diz em que objeto roda, a classe abstrata tem o nome dela, e o que a função escreve vem antes de ela voltar
    const { frases, evs } = await contar(`classe abstrata Peca {
    nome: texto;
    construtor(nome: texto) { isto.nome = nome; }
    monta() { isto.encaixa(); }
    abstrato encaixa();
    abstrato quanto(): inteiro;
}
classe Parafuso herda Peca {
    g: inteiro;
    construtor(nome: texto, g: inteiro) { super.construtor(nome); isto.g = g; }
    encaixa() { escreva("gira", isto.nome); }
    quanto(): inteiro { retorna isto.g; }
}
classe Kit herda Peca {
    partes: Peca[] = [];
    construtor(nome: texto) { super.construtor(nome); }
    poe(x: Peca): Kit { isto.partes.adicionar(x); retorna isto; }
    encaixa() { escreva("abre", isto.nome); }
    quanto(): inteiro {
        var t = 0;
        para cada x em isto.partes { t += x.quanto(); }
        retorna t;
    }
}
var caixa = novo Kit("caixa");
caixa.poe(novo Parafuso("fino", 2)).poe(novo Parafuso("grosso", 5));
caixa.monta();
escreva(caixa.quanto());
`);
    nao(frases, /abstrata|construtor/, 'nem a palavra abstrata nem o construtor aparecem como quem chama');
    tem(frases, 'O programa chama caixa.poe("grosso").');
    tem(frases, 'caixa.monta() chama Kit.encaixa().');
    tem(frases, 'Kit "caixa".quanto() chama Parafuso "grosso".quanto(). Quando terminar, volta para Kit "caixa".quanto().');
    const [escreveu, voltou] = [/escreve: abre caixa/, /^Kit\.encaixa\(\) terminou/].map((re) => frases.findIndex((f) => re.test(f)));
    confere(escreveu >= 0 && escreveu < voltou, 'frases: o que a função escreve vem antes de ela terminar', frases);
    confere(!evs.some((e) => e.para.andares.some((a) => /^devolve/.test(a.texto) && /monta/.test(a.titulo))), 'frases: uma chamada sozinha na linha não devolve nada', evs.flatMap((e) => e.para.andares.map((a) => a.texto)));
  }
  {
    // listas e nós pelo valor, a variável de dentro com o nome de uma de fora, e o outro nome de um objeto sem texto
    const { frases } = await contar(`classe Vao { valor: inteiro; seg: Vao? = nulo; construtor(valor: inteiro) { isto.valor = valor; } }
classe Rolo { peso: texto = ""; dentro: inteiro[] = []; }
funcao soma(v: Vao?): inteiro { se v == nulo { retorna 0; } retorna v!.valor + soma(v!.seg); }
funcao outra(): Vao { var v = novo Vao(8); retorna v; }
var v = novo Vao(6);
v.seg = novo Vao(3);
escreva(soma(v));
var u = outra();
var vazio = novo Rolo();
var copia = vazio;
var roda: inteiro[][] = [[], []];
`);
    tem(frases, 'O programa chama soma(6 → 3).');
    tem(frases, 'soma(6 → 3) chama soma(Vao 3).');
    nao(frases, /v apontava para/, 'a variável de dentro da função não é a de fora');
    tem(frases, 'roda é um vetor com 2 vetores vazios.');
  }
  {
    // o lado escolhido do `se ... senao` com o vão, a função guardada pelo corpo, e a que a função pronta chama
    const { evs, frases, trecho } = await contar(`funcao tracos(n: inteiro): texto {
    retorna se n < 3 { texto(n) } senao { tracos(n / 3) + texto(n % 3) };
}
funcao pares(v: inteiro[]): inteiro[] { retorna v.filtrar(x => x % 2 == 0); }
var regra = funcao(a: inteiro, b: inteiro): inteiro { var d = a - b; retorna d * d; };
escreva(tracos(5));
escreva(pares([1, 4]).mapear(x => x + 1), regra(2, 5));
escreva("(".tamanho() + tracos(1).tamanho());
`);
    const textos = evs.flatMap((e) => e.para.andares.map((a) => a.texto));
    confere(textos.includes('\u25a2 + "2"'), 'frases: quem espera mostra o lado escolhido, com o vão', [...new Set(textos)]);
    nao(frases, /O programa principal recebe o resultado [45]\b/, 'o item de mapear vai para o mapear');
    const curtos = trecho.passos.flatMap((p) => Object.values(p.montao).map((c) => c.curto).filter(Boolean));
    confere(curtos.some((c) => c === '(a, b) => { var d = a - b; retorna d * d; }'), 'frases: a função guardada mostra o corpo inteiro', [...new Set(curtos)]);
  }
  {
    // o nó que só guarda uma lista se diz por ela, e o dicionário de vetores continua dicionário na frase
    const { frases } = await contar(`classe Trecho { nums: inteiro[] = []; depois: Trecho? = nulo; }
var cabeca = novo Trecho();
cabeca.nums.adicionar(4);
var outro = novo Trecho();
outro.nums.adicionar(9);
cabeca.depois = outro;
var t: Trecho? = cabeca;
enquanto t != nulo { t = t!.depois; }
var turmas: dicionario<texto, inteiro[]> = {};
turmas["sala A"] = [];
var s = turmas["sala A"];
s.adicionar(7);
turmas["sala B"] = [1, 2];
`);
    tem(frases, 't apontava para Trecho [4] e agora aponta para Trecho [9].');
    tem(frases, 'turmas é um dicionário vazio.');
    nao(frases, /um objeto Trecho|vetores vazios|aponta para \[\]/, 'o nó de lista e o dicionário de vetores não perdem o nome');
  }
  {
    // o que se anota embaixo do vértice vem de um dicionário: a frase é a dele, e o grafo não "mudou"
    const { frases } = await contar(`importar { Grafo } de estruturas;
var bairro = novo Grafo<texto>();
bairro.adicionarAresta("praca", "feira", 2);
bairro.adicionarAresta("feira", "porto", 3);
var passos: dicionario<texto, inteiro> = {"praca": 0};
passos["feira"] = 1;
passos["porto"] = 2;
escreva(passos["porto"]);
`);
    tem(frases, 'passos["feira"] começa com o valor 1.');
    nao(frases, / mudou\.$/, 'nenhuma frase diz só que o desenho mudou');
  }
  {
    // com o bloco na linha do laço, só a instrução que chama espera; e os nomes do item não viram o valor do item de antes
    const { evs } = await contar(`funcao dobra(x: inteiro): inteiro { retorna x * 2; }
funcao pares(n: inteiro): (inteiro, inteiro)[] { retorna [(n, 1), (n, 2)]; }
var s = 0;
para i em 1..3 { s = dobra(i); }
para cada (p, q) em pares(5) { s += p * q; }
para cada (p, q) em pares(6) { s += p * q; }
`);
    const textos = [...new Set(evs.flatMap((e) => e.para.andares.map((a) => a.texto)))];
    confere(textos.includes('s = \u25a2'), 'frases: na linha do laço, só a instrução que chama', textos);
    confere(textos.includes('para cada (p, q) em \u25a2') && !textos.some((t) => /^para (?:i|cada \(\d)/.test(t)), 'frases: o nome do item não é trocado pelo valor', textos);
  }
  {
    // o método que outra classe também escreve leva a classe, mesmo chamado de dentro do próprio objeto
    const { frases } = await contar(`classe abstrata Lanche {
    monta() { isto.junta(); se isto.temMolho() { escreva("molho"); } }
    junta() { escreva("junta"); }
    temMolho(): logico { retorna verdadeiro; }
}
classe Tapioca herda Lanche { }
classe Misto herda Lanche {
    @sobrescreve
    temMolho(): logico { retorna falso; }
}
var ls: Lanche[] = [novo Tapioca(), novo Misto()];
para i em 0..2 { ls[i].monta(); }
`);
    tem(frases, 'Lanche.monta() chama Lanche.temMolho().');
    tem(frases, 'Lanche.monta() chama Misto.temMolho().');
    tem(frases, 'Lanche.monta() chama junta().');
  }
  {
    // `escolha` com dados diz o valor, e o número enorme não perde o expoente
    const { frases } = await contar(`enumeracao Sinal { Pisca(vezes: inteiro), Apaga }
var s = Sinal.Pisca(3);
escolha s {
    caso Pisca(n): escreva(n);
    caso Apaga: escreva("nada");
}
var grande = 1234.5678;
para _ em 0..4 { grande *= grande; }
`);
    tem(frases, 's é Pisca(3).');
    confere(frases.some((f) => /dá \d(\.\d{1,4})?e\d+\./.test(f)) && !frases.some((f) => /\d\.\d{5,}e/.test(f)), 'frases: o número enorme arredonda a parte da frente', frases);
  }
  {
    const { frases } = await contar(`para lata de 5 ate 3 passo -1 { escreva(lata); }
para fora em 0..2 { para dentro em 0..2 { escreva(fora, dentro); } }
`);
    const doLaco = (n) => frases.filter((f) => f.startsWith(`${n} `));
    confere(doLaco('lata').join('|') === 'lata começa com o valor 5.|lata passa a valer 4.|lata passa a valer 3.', 'frases: o laço que desce começa uma vez só', doLaco('lata'));
    confere(doLaco('dentro').map((f) => /primeiro/.test(f)).join() === 'true,false,true,false', 'frases: o laço de dentro recomeça a cada volta do de fora', doLaco('dentro'));
  }
  {
    const { frases, evs } = await contar(`var balde = 7;
var pote = 2;
balde, pote = pote, balde;
balde, pote = pote, balde % pote;
var (peso, altura) = (61, 170);
`);
    tem(frases, 'balde e pote trocam de valor.');
    tem(frases, 'Agora balde vale 7 e pote vale 2.');
    const [p, q] = ['peso', 'altura'].map((n) => evs.findIndex((e) => e.frase[0].startsWith(`${n} começa`)));
    confere(p >= 0 && q === p + 1 && !evs[p].para.passo.globais.concat(evs[p].para.passo.quadros.flatMap((x) => x.variaveis)).some((v) => v.nome === 'altura'), 'frases: as partes desmontadas aparecem uma a uma', frases);
  }
  {
    const { frases } = await contar(`classe Fatia {
    publico cima: inteiro;
    publico baixo: inteiro;
    construtor(cima: inteiro, baixo: inteiro) { isto.cima = cima; isto.baixo = baixo; }
}
funcao partir(n: inteiro): Fatia { retorna novo Fatia(n, n * 2); }
funcao pontas(v: inteiro[]): (inteiro, inteiro) { retorna (v[0], v[tamanho(v) - 1]); }
var metade = partir(3);
var (a1, b1) = pontas([4, 8, 6]);
`);
    tem(frases, 'pontas([4, 8, 6]) devolve (4, 6).', 'a tupla devolvida aparece inteira');
    nao(frases, /<|#\d/, 'nenhum número interno de objeto');
    confere(frases.filter((f) => f.startsWith('Cria um objeto Fatia')).length === 1, 'frases: um objeto nasce uma vez', frases);
  }
  {
    const { frases } = await contar(`enumeracao Cor { Azul, Verde }
classe Peca { publico cor: Cor; publico lado: inteiro; construtor(cor: Cor, lado: inteiro) { isto.cor = cor; isto.lado = lado; } }
classe Caixa { publico pecas: Peca[] = []; construtor() { para k de 1 ate 2 { isto.pecas.adicionar(novo Peca(Cor.Azul, k)); } } }
var brinquedo = novo Caixa();
`);
    const nasce = frases.filter((f) => f.startsWith('Cria um objeto'));
    confere(nasce.length === 3 && nasce[0].includes('cor = Azul e lado = 1') && nasce[2].includes('Caixa'), 'frases: quem constrói outros nasce depois deles, uma vez só', nasce);
  }
  {
    const { frases, evs } = await contar(`var palpite = 0;
palpite = leia.inteiro("quanto? ");
`, '44\n');
    const [p, q] = [frases.findIndex((f) => f.includes('escreve: quanto?')), frases.findIndex((f) => f === 'palpite recebe a resposta: 44.')];
    confere(p >= 0 && q === p + 1 && evs[p].para.passo.globais.concat(evs[p].para.passo.quadros[0].variaveis).find((v) => v.nome === 'palpite').valor.texto === '0', 'frases: o leia pergunta antes de receber', frases);
  }
  {
    // a volta de uma função guardada não faz a de quem chamou começar de novo
    const { frases } = await contar(`funcao separar(v: inteiro[], serve: funcao(inteiro): logico): inteiro[] {
    var r: inteiro[] = [];
    para cada x em v { se serve(x) { r.adicionar(x); } }
    retorna r;
}
var grandes = separar([4, 12, 30], n => n > 9);
`);
    confere(frases.filter((f) => /^O programa chama separar/.test(f)).length === 1 && frases.filter((f) => /chama serve\(/.test(f)).length === 3, 'frases: cada chamada é contada uma vez', frases);
    confere(!frases.some((f) => /, \[\]\)/.test(f)), 'frases: a variável de dentro não vira argumento', frases);
  }
  {
    const { frases } = await contar(`var dobro = (x: inteiro) => x * 2;
var saltos = [3, 5];
var maiores = saltos.mapear(s => s + 10);
var alto = maximo(saltos[0], 4);
var quase = 1.2 - 0.4 * 3;
escreva(dobro(6), maiores, alto);
`);
    tem(frases, 'chama dobro(6)', 'a função guardada atende pelo nome da variável');
    tem(frases, '6 vezes 2 dá 12.');
    tem(frases, '3 mais 10 dá 13. 13 entra no resultado.');
    tem(frases, '5 mais 10 dá 15. 15 entra no resultado.');
    nao(frases, /^(Adiciona|Acrescenta) .* maiores/, 'o que mapear juntou não entra de novo');
    tem(frases, 'O maior entre 3 e 4 é 4.');
    nao(frases, /anônima|e-1\d/, 'nem função anônima nem resto de conta com vírgula');
  }
  {
    const { frases, evs } = await contar(`var vizinhos: dicionario<texto, texto[]> = {"p1": ["q", "r"], "z1": ["p"]};
var agora = "p";
para cada ir em vizinhos.obter(agora + texto(1), []) { escreva(ir); }
var ida = [10, 20];
var volta = [7];
para cada km em ida.concatenar(volta) { escreva(km); }
`);
    tem(frases, 'ir recebe o primeiro valor de vizinhos["p1"]: "q".');
    tem(frases, 'km recebe o próximo valor de ida: 20.');
    tem(frases, 'km recebe o próximo valor de volta: 7.');
    const e = evs.find((x) => x.frase[0].includes('de vizinhos["p1"]'));
    confere(e.usa.length === 1 && e.usa[0].includes('"p1"'), 'frases: a linha do dicionário de onde o valor saiu acende', e.usa);
  }
  {
    const { frases } = await contar(`registro Time { nome: texto; pontos: inteiro; }
funcao ganha(a: Time, b: Time): logico { retorna a.pontos > b.pontos; }
var tabela = [Time("Leste", 4), Time("Oeste", 9)];
var j = 0;
var fora = Time("Norte", 6);
se j >= 0 e ganha(fora, tabela[j]) { escreva("sobe"); }
`).catch((e) => ({ frases: [String(e)] }));
    tem(frases, 'O programa chama ganha(fora, "Leste").', 'o objeto numa pergunta aparece pelo nome, e não com todos os campos');
  }
  {
    // quem usa `produzir` entrega um valor e espera: não termina, e o que tem por dentro não é argumento
    const { frases } = await contar(`funcao tresEmTres(ate1: inteiro): Iteravel<inteiro> {
    var passo1 = 3;
    enquanto passo1 <= ate1 { produzir passo1; passo1 += 3; }
}
para cada bloco em tresEmTres(6) { escreva(bloco); }
`);
    tem(frases, 'O programa pede o primeiro valor de tresEmTres(6).');
    tem(frases, 'tresEmTres(6) produz 3. A função para neste ponto');
    tem(frases, 'pede o próximo valor de tresEmTres(6). A função continua de onde parou.');
    tem(frases, 'tresEmTres(6) terminou e não produz mais valores.');
    tem(frases, '1 chamada.', 'pedir o próximo não é chamar de novo');
  }
  {
    const { frases } = await contar(`classe Fruta { publico nome: texto; construtor(nome: texto) { isto.nome = nome; } }
var pera = novo Fruta("pera");
var cesta = [novo Fruta("uva"), pera];
para i em 0..2 { se cesta[i] == pera { escreva(i); } }
var recado = "bom dia, turma";
recado += " da tarde";
`);
    tem(frases, '"uva" é igual a "pera"?', 'o objeto lido de uma casa aparece pelo nome');
    nao(frases, /^recado era/, 'o texto que cresceu não é repetido inteiro');
  }
  {
    // a troca com o vetor em casas: acende quem recebe
    const codigo = `var fila = ["dado", "bola", "anel"];
var i = 0;
var guarda = fila[i];
fila[i] = fila[i + 1];
fila[i + 1] = guarda;
escreva(fila);
`;
    const { evs, trecho } = await contar(codigo);
    const e = evs.find((x) => x.frase[0].startsWith('A posição 0 recebe'));
    for (const [onde, tela] of Object.entries(TELAS)) {
      const t = m.quadro(m.arranjar(m.passosComFim(trecho), m.vistaDe(tela)), e, 0.5, '', { tema: m.TEMAS.escuro, tela, medir });
      const verde = t.filter((x) => x.o === 'ret' && x.c === m.TEMAS.escuro.verde);
      const casas = t.filter((x) => x.o === 'txt' && x.s === '"bola"').map((x) => x.x);
      confere(verde.length && Math.abs(verde[0].x + verde[0].w / 2 - Math.min(...casas)) < verde[0].w, `troca em casas (${onde}): acende a casa que recebe o valor`, [verde, casas]);
    }
  }
}

// o que a última linha do programa muda aparece no quadro final
for (const [nome, codigo, espera] of [
  ['vetor', 'var notas = [5, 6, 7];\nnotas[1] = 42;\n', '42'],
  ['variável', 'var total = 5;\ntotal = total + 32;\n', '37'],
  ['objeto', 'classe Conta {\n    publico saldo: inteiro = 10;\n    publico depositar(x: inteiro) { isto.saldo = isto.saldo + x; }\n}\nvar ana = novo Conta();\nana.depositar(33);\n', '43'],
  ['lista ligada', 'classe No {\n    publico valor: inteiro;\n    publico proximo: No? = nulo;\n    construtor(valor: inteiro) { isto.valor = valor; }\n}\nvar inicio = novo No(3);\ninicio.proximo = novo No(58);\n', '58'],
  ['fila', 'importar { Fila } de estruturas;\nvar gente = novo Fila<inteiro>();\ngente.enfileirar(61);\n', '61'],
]) {
  const r = await assistir(`fim: ${nome}`, codigo, '', 1, (onde, arranjo, fim) => {
    const naTela = [...arranjo.atores(fim.para).values()].map((a) => a.texto);
    confere(naTela.some((t) => t?.includes(espera)), `fim (${onde}): a última linha muda ${nome}, e o quadro final mostra ${espera}`, naTela);
  });
  confere(r.compilou, `fim: ${nome} compila`, r.diagnosticos);
}

/** Os acontecimentos de um programa com o que está na cena depois de cada um, nas duas telas. */
async function cenasDe(codigo) {
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, '', 0, 7);
  if (!r.total) throw new Error(JSON.stringify(r.diagnosticos));
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const [passos, evs] = [m.passosComFim(trecho), m.acontecimentos(trecho)];
  return Object.entries(TELAS).map(([onde, tela]) => {
    const arranjo = m.arranjar(passos, m.vistaDe(tela));
    return { onde, tela, arranjo, cenas: evs.map((ev) => ({ ev, atores: arranjo.atores(ev.para), camera: arranjo.camera(ev.para) })) };
  });
}
const perto = (a, b) => Math.abs(a - b) < 1;

// uma estrutura que o programa ainda usa não vira linha de texto e volta, nem a câmera corta uma peça
{
  const codigo = `var sala: inteiro[][] = [[1, 0, 1, 0], [0, 1, 1, 0], [1, 1, 0, 1], [0, 0, 1, 1]];
var lotacao = [0, 0, 0, 0];
var nomesDasFilas = ["frente", "meio", "fundo", "sacada"];
var ordem: inteiro[] = [];
var cheias = conjunto(["nenhuma"]);
funcao contar(f: inteiro): inteiro {
    var soma = 0;
    para c em 0..4 { se sala[f][c] == 1 { soma += 1; } }
    retorna soma;
}
para f em 0..4 {
    lotacao[f] = contar(f);
    ordem.inserir(0, f);
    se lotacao[f] > 2 { cheias.adicionar(nomesDasFilas[f]); }
}
escreva(ordem, cheias);
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    let trocas = 0;
    let antes = '';
    for (const { ev, atores } of cenas) {
      const agora = [...atores.keys()].filter((k) => /^recolhida:[^:]*$/.test(k)).join();
      if (agora !== antes && ev.k) trocas++;
      antes = agora;
    }
    confere(trocas < 2, `estruturas (${onde}): elas não entram e saem da tela`, trocas);
    confere(cenas.every((c) => !c.camera.passeia), `estruturas (${onde}): a cena cabe inteira`);
  }
}

// o objeto se chama pelo que o identifica; dois vetores lidos com o mesmo índice são uma tabela só
{
  const codigo = `enumeracao Tom { Claro, Escuro }
classe Tinta {
    litros: inteiro;
    tom: Tom;
    construtor(litros: inteiro, tom: Tom) { isto.litros = litros; isto.tom = tom; }
}
var latas = [novo Tinta(3, Tom.Claro), novo Tinta(8, Tom.Escuro)];
var quem = ["Ivo", "Lena", "Caio"];
var idade = [31, 24, 40];
var maior = 0;
para k em 0..3 { se idade[k] > idade[maior] { maior = k; } escreva(quem[k], idade[k]); }
escreva(latas[0].litros);
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const fim = cenas[cenas.length - 1].atores;
    const textos = [...fim.values()].map((a) => a.texto);
    confere(textos.includes('3 Claro') && textos.includes('8 Escuro') && ![...fim.keys()].some((k) => k.startsWith('no:') && fim.get(k).texto === 'Claro'), `objeto sem nome (${onde}): os valores dizem quem ele é`, textos);
    const { atores } = cenas.find((c) => c.ev.frase[0].startsWith('k recebe') && c.ev.frase.join('').includes('1'));
    const em = (t) => [...atores.values()].find((a) => a.texto === t);
    confere(['Ivo', 'Lena', 'Caio'].every((n, i) => perto(em(`"${n}"`).x, em(['31', '24', '40'][i]).x)), `vetores paralelos (${onde}): cada idade embaixo do nome dela`);
    confere([...atores].filter(([k, a]) => /^num:\d+:0:1$/.test(k) && a.alfa > 0 && a.x === em('"Lena"').x).length === 1, `vetores paralelos (${onde}): a posição aparece uma vez`);
  }
}

// as palavras que formam os lados de uma tabela são o cabeçalho dela
{
  const codigo = `var um = "GATO";
var dois = "RATO";
var iguais: inteiro[][] = [];
para i em 0..5 { iguais.adicionar(vetor(5, 0)); }
para i de 1 ate 4 {
    para j de 1 ate 4 {
        se um[i - 1] == dois[j - 1] { iguais[i][j] = iguais[i - 1][j - 1] + 1; }
    }
}
escreva(iguais[4][4]);
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const { atores } = cenas[Math.floor(cenas.length / 2)];
    const casa = (l, c) => [...atores].find(([k]) => new RegExp(`^casa:\\d+:${l}:${c}$`).test(k))[1];
    const [t, r] = [atores.get('letra:um:2'), atores.get('letra:dois:0')];
    confere(t?.texto === 'T' && perto(t.y, casa(3, 0).y) && t.x < casa(3, 0).x, `tabela de palavras (${onde}): a letra de uma fica na linha dela`, t);
    confere(r?.texto === 'R' && perto(r.x, casa(0, 1).x) && r.y < casa(0, 1).y, `tabela de palavras (${onde}): a letra da outra fica na coluna dela`, r);
  }
}

// barras: o vetor tem nome, valores parecidos têm alturas diferentes e a cena diz de onde elas começam
{
  const codigo = `var alturas = [172, 168, 175, 170];
var alvo = 170;
var onde = -1;
para i em 0..4 { se alturas[i] == alvo { onde = i; } }
escreva(onde);
`;
  for (const { onde, arranjo, cenas } of await cenasDe(codigo)) {
    const { ev, atores } = cenas.find((c) => c.ev.tipo === 'compara');
    const nome = [...atores.values()].find((a) => /^alturas/.test(a.texto));
    const hs = [...atores].filter(([k]) => k.startsWith('peca:')).map(([, a]) => a.h);
    confere(arranjo.cenario === 'colunas' && /a partir de 1\d\d/.test(nome?.texto ?? ''), `barras (${onde}): o nome do vetor e o começo delas`, nome?.texto);
    confere(Math.max(...hs) > 1.8 * Math.min(...hs), `barras (${onde}): a diferença se vê`, hs);
    confere(atores.get('var:alvo')?.texto === '170' && atores.get('var:alvo').tam >= 30 && [...atores.values()].some((a) => a.texto === 'alvo'), `barras (${onde}): o valor procurado em letra de ler`);
    const p = arranjo.ponto(ev.para);
    const i = [...atores].find(([k]) => /^indice:\d+:i$/.test(k))?.[1];
    confere(Math.abs(p.y - i.y) > i.tam * 0.8, `barras (${onde}): a bolinha não tapa o nome do índice`, [p, i.y]);
  }
}

// quem entra num campo depois que outro saiu de cena fica no lugar dele
{
  const codigo = `classe Motor { hp: inteiro; construtor(hp: inteiro) { isto.hp = hp; } }
classe Carro {
    motor: Motor;
    construtor(m: Motor) { isto.motor = m; }
    trocar(m: Motor) { isto.motor = m; }
}
var fusca = novo Carro(novo Motor(46));
fusca.trocar(novo Motor(90));
fusca.trocar(novo Motor(130));
escreva(fusca.motor.hp);
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const lugares = new Set(cenas.flatMap(({ atores }) => {
      const carro = [...atores.values()].find((a) => a.texto === 'Carro');
      return carro ? [...atores].filter(([k]) => /^valor:\d+:hp$/.test(k)).map(([, a]) => [a.x - carro.x, a.y - carro.y].map(Math.round).join()) : [];
    }));
    const vistos = new Set(cenas.flatMap(({ atores }) => [...atores].filter(([k]) => /^valor:\d+:hp$/.test(k)).map(([, a]) => a.texto)));
    confere(vistos.has('130') && lugares.size === 2, `objeto trocado (${onde}): o novo fica no lugar de um que saiu`, [...lugares]);
  }
}

// dois números usados como coordenadas também aparecem no plano, com o par em uso ligado
{
  const codigo = `classe Poste {
    x: inteiro; y: inteiro;
    construtor(x: inteiro, y: inteiro) { isto.x = x; isto.y = y; }
}
funcao fio(a: Poste, b: Poste): inteiro {
    var largo = a.x - b.x;
    var alto = a.y - b.y;
    retorna largo * largo + alto * alto;
}
var rua = [novo Poste(1, 2), novo Poste(4, 6), novo Poste(9, 3)];
escreva(fio(rua[0], rua[2]));
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const { atores } = cenas.find((c) => c.ev.frase.join('').includes('largo'));
    const ps = [...atores].filter(([k, a]) => /^plano:-?\d+:o\d+$/.test(k) && a.forma === 'disco').map(([, a]) => a).sort((a, b) => a.x - b.x);
    confere(ps.length === 3 && ps[1].y < ps[2].y && ps[2].y < ps[0].y, `plano (${onde}): cada poste no lugar dele, com y para cima`, ps.map((a) => [a.x, a.y]));
    confere([...atores].some(([k, a]) => /^plano:-?\d+:par:/.test(k) && a.forma === 'aresta'), `plano (${onde}): os dois em uso estão ligados`);
  }
}

// o nome de uma chamada perde primeiro o nome comprido do vetor, e os valores ficam
{
  const c = m.cortarChamada('procurar(listaDeTemperaturas, 12, 87)', 26);
  confere(c.length <= 26 && c.startsWith('procurar(lista') && c.endsWith(', 12, 87)'), 'chamada comprida: os valores ficam', c);
  confere(m.cortarChamada('soma(3, 4)', 26) === 'soma(3, 4)', 'chamada curta: fica inteira');
}

const dir = join(web, 'testes/imersivo');
const so = (n) => !process.argv[2] || n.includes(process.argv[2]);
const nomes = readdirSync(dir).filter((f) => f.endsWith('.gandr')).map((f) => f.slice(0, -6)).filter(so);
for (const nome of nomes) {
  const certo = JSON.parse(readFileSync(join(dir, `${nome}.json`), 'utf8'));
  try {
    const r = await assistir(nome, readFileSync(join(dir, `${nome}.gandr`), 'utf8'), certo.entrada, Infinity, (onde, arranjo, fim) => {
      const naTela = [...arranjo.atores(fim.para).values()].map((a) => semAspas(a.texto));
      if (certo.erro) confere(fim.tipo === 'erro' && fim.frase.join('').toLowerCase().includes(certo.erro.toLowerCase()), `${nome} (${onde}): conta o erro`, fim.frase);
      else confere(fim.tipo === 'fim', `${nome} (${onde}): chega ao fim`, fim.tipo);
      for (const [v, valor] of Object.entries(certo.finais)) {
        const x = m.variavel(fim.para.passo, v);
        const tem = x && semAspas(m.ehRef(x) ? m.resumo(x, fim.para.passo.montao) : x.texto);
        confere(tem !== undefined && (tem === semAspas(valor) || m.ehRef(x)), `${nome}: ${v} termina em ${valor}`, tem);
        // os pedaços do valor, cada um na tela
        for (const p of semAspas(valor).split(/[[\](){},:]\s*/).map((s) => s.trim()).filter(Boolean))
          confere(naTela.some((t) => t.includes(p) || (t.endsWith('…') && p.startsWith(t.slice(0, -1)))), `${nome} (${onde}): ${v} mostra ${p} no fim`, naTela.slice(0, 40));
      }
    });
    confere(r.compilou && r.saida === certo.saida, `${nome}: a saída`, [r.saida, certo.saida, r.diagnosticos]);
    confere(r.acaba, `${nome}: vai até o fim do programa`);
  } catch (e) {
    confere(false, `${nome}: vira cena`, String(e.stack || e).slice(0, 600));
  }
}

// O que o passo a passo desenha com forma própria (lista, árvore, tabela hash, grafo...) o Assistir desenha também:
// com a mesma forma, ou com os objetos ligados, quando é uma lista ou árvore sem nada além dos nós.
const DE_COLECAO = new Set(['vetor', 'matriz', 'tupla', 'conjunto', 'dicionário']);
const DE_CARTAO = new Set(['objeto', 'registro', 'função', 'enumeração', 'texto']);
async function mesmasFormas(nome, codigo, entrada = '') {
  const r = gandr.viagemGravar({ principal: 'programa.gandr', arquivos: { 'programa.gandr': codigo } }, entrada, 0, 7);
  if (!r.total) return confere(false, `${nome}: compila`, r.diagnosticos);
  const trecho = await m.fonteDe((a, b) => gandr.viagemCenas(a, b), r, codigo).pedir(0);
  const formas = new Set();
  let falta = null;
  const doPasso = new Map(trecho.passos.map((p) => [p.passo, p]));
  const ate = Math.min(r.total, 600);
  for (let de = 0; de < ate; de += 100)
    gandr.viagemPassos(de, 100).passos.forEach((p, i) => {
      const c = doPasso.get(de + i);
      if (!c) return;
      for (const d of p.desenhos ?? []) {
        if (d.rede && !c.desenhos.some((x) => x.forma === 'grafo')) falta ??= [de + i, 'o grafo de', d.nomes];
        if (d.rede) formas.add('rede');
        if (!d.cena || DE_COLECAO.has(d.forma) || DE_CARTAO.has(d.forma) || d.forma === 'nós ligados') continue;
        formas.add(d.forma);
        const nos = d.cena.pecas.map((q) => /^o(\d+)$/.exec(q.chave ?? '')?.[1]).filter(Boolean).map(Number);
        const solta = (d.forma === 'lista' || d.forma === 'árvore') && [...nos, ...(nos.length ? [] : [d.id])].every((id) => !c.cobertas.includes(id));
        if (!solta && !c.desenhos.some((x) => x.forma === d.forma && x.id === d.id)) falta ??= [de + i, d.forma, d.titulo, d.nomes];
      }
    });
  confere(!falta, `${nome}: o Assistir desenha a mesma forma que o passo a passo`, falta);
  return formas;
}

const comForma = join(web, 'testes/formas');
const vistas = new Set();
let deForma = 0;
for (const f of readdirSync(comForma).sort().filter(so)) {
  const codigo = readFileSync(join(comForma, f), 'utf8');
  for (const x of (await mesmasFormas(`formas/${f}`, codigo)) ?? []) vistas.add(x);
  const r = await assistir(`formas/${f}`, codigo, '', 1, (onde, arranjo, fim) => confere(fim.tipo === 'fim', `formas/${f} (${onde}): chega ao fim`, fim.frase));
  if (r.total) deForma++;
}
if (!process.argv[2]) for (const x of ['lista', 'lista_dupla', 'árvore', 'heap', 'pilha', 'fila', 'tabela_hash', 'união_busca', 'grafo', 'rede']) confere(vistas.has(x), `algum programa tem ${x}`, [...vistas]);

const exemplos = join(web, '../exemplos');
let outros = 0;
for (const f of readdirSync(exemplos, { recursive: true }).filter((f) => f.endsWith('.gandr')).sort().filter(so)) {
  try {
    if (/estruturas/.test(f)) await mesmasFormas(`exemplos/${f}`, readFileSync(join(exemplos, f), 'utf8'), '3\n5\n8\n2\n');
    if ((await assistir(`exemplos/${f}`, readFileSync(join(exemplos, f), 'utf8'), '3\n5\n8\n2\n', 1)).total) outros++;
  } catch (e) {
    confere(false, `exemplos/${f}: vira cena`, String(e.stack || e).slice(0, 600));
  }
}
// no telefone: a árvore larga vira lista recuada, a letra não fica miúda com muitas estruturas, e a árvore vazia mostra a variável
{
  const doTelefone = async (codigo) => (await cenasDe(codigo)).find((x) => x.onde === 'telefone').cenas;
  const setor = await doTelefone(`classe Setor {
    titulo: texto;
    gente: inteiro;
    partes: Setor[] = [];
    construtor(titulo: texto, gente: inteiro) { isto.titulo = titulo; isto.gente = gente; }
    abrir(titulo: texto, gente: inteiro): Setor { var s = novo Setor(titulo, gente); isto.partes.adicionar(s); retorna s; }
}
var tudo = novo Setor("empresa inteira", 1);
var x = tudo.abrir("producao geral", 2);
var y = tudo.abrir("vendas externas", 3);
x.abrir("montagem fina", 4);
x.abrir("pintura e forno", 5);
y.abrir("lojas do centro", 6);
y.abrir("feiras e festas", 7);
y.abrir("loja na internet", 8);
x.abrir("estoque central", 9);
escreva(tamanho(tudo.partes));
`);
  const nos = [...setor.at(-1).atores].filter(([k]) => /^cena:\d+:o\d+$/.test(k)).map(([, a]) => a);
  confere(nos.length === 9 && new Set(nos.map((a) => Math.round(a.y))).size === 9 && new Set(nos.map((a) => Math.round(a.x - a.w / 2))).size === 3, 'árvore larga no telefone: um nó por linha, os filhos recuados', nos.map((a) => [a.texto, a.x, a.y]));

  const vazia = await doTelefone(`classe Galho { v: inteiro; a: Galho? = nulo; b: Galho? = nulo; construtor(v: inteiro) { isto.v = v; } }
funcao por(g: Galho?, v: inteiro): Galho {
    se g == nulo { retorna novo Galho(v); }
    se v < g!.v { g!.a = por(g!.a, v); } senao { g!.b = por(g!.b, v); }
    retorna g!;
}
var copa: Galho? = nulo;
para cada v em [5, 2, 8] { copa = por(copa, v); }
`);
  confere([...vazia[0].atores.values()].some((a) => a.texto === 'copa') && [...vazia[0].atores.values()].some((a) => a.texto === 'nulo'), 'árvore antes do primeiro nó: a variável aparece, vazia', [...vazia[0].atores.keys()]);

  // o corpo de uma função guardada cabe na caixa dela, sem uma chave sozinha na última linha
  const corpos = await doTelefone(`var feitos: texto[] = [];
var guarda = funcao(b: texto) { feitos.adicionar(b); };
var conta = funcao(p: texto): inteiro { retorna 7 - inteiro(p.fatiar(3, 7)) % 7; };
guarda("a");
escreva(conta("abc1050"));
`);
  for (const nome of ['guarda', 'conta']) {
    const c = corpos.at(-1).atores;
    const caixa = c.get(`var:${nome}`);
    const linhas = [...c].filter(([k]) => k.startsWith(`valor:corpo.${nome}:`)).map(([, x]) => x);
    confere(linhas.length > 1 && linhas.every((l) => l.texto.length > 2), `função guardada no telefone: ${nome} em linhas inteiras`, linhas.map((l) => l.texto));
    confere(linhas.every((l) => Math.abs(l.y - caixa.y) + l.tam / 2 <= caixa.h / 2 + 1), `função guardada no telefone: as linhas de ${nome} cabem na caixa`, linhas.map((l) => [l.y, l.tam, caixa.y, caixa.h]));
  }

  const cheia = await doTelefone(`var bairros = ["Centro", "Lapa", "Gloria", "Catete", "Tijuca"];
var ruas = [(0, 1), (1, 2), (2, 3), (3, 4)];
var chegam = [0, 0, 0, 0, 0];
para cada (de_, ate_) em ruas { chegam[ate_] += 1; }
var prontos: inteiro[] = [];
para i em 0..5 { se chegam[i] == 0 { prontos.adicionar(i); } }
var ordem: texto[] = [];
enquanto nao prontos.vazio() {
    var b = prontos.remover(0);
    ordem.adicionar(bairros[b]);
    para cada (de_, ate_) em ruas { se de_ == b { chegam[ate_] -= 1; se chegam[ate_] == 0 { prontos.adicionar(ate_); } } }
}
escreva(ordem);
`);
  const v = m.vistaDe(TELAS.telefone);
  const letras = cheia.map((c) => {
    const cam = c.camera;
    return Math.min(...[...c.atores.values()].filter((a) => a.texto && a.alfa > 0.3 && a.forma !== 'texto').map((a) => a.tam)) * Math.min(v.w / cam.w, v.h / cam.h) * (TELAS.telefone.aumento ?? 1);
  }).sort((a, b) => a - b);
  confere(letras[Math.floor(letras.length / 10)] >= 9, 'muitas estruturas no telefone: a letra dos valores não passa de miúda', letras.slice(0, 5));
}

// numa tabela de objetos, o índice que passa do começo continua escrito, com a posição
{
  for (const { onde, cenas } of await cenasDe(`classe Livro { nome: texto; ano: inteiro; construtor(nome: texto, ano: inteiro) { isto.nome = nome; isto.ano = ano; } }
var estante = [novo Livro("Iracema", 1865), novo Livro("Helena", 1876), novo Livro("Senhora", 1875), novo Livro("Til", 1872), novo Livro("Lucio", 1862)];
para i em 1..5 {
    var pego = estante[i];
    var j = i - 1;
    enquanto j >= 0 e estante[j].ano > pego.ano { estante[j + 1] = estante[j]; j -= 1; }
    estante[j + 1] = pego;
}
`)) {
    const menos = cenas.filter((c) => c.ev.para.passo.desenhos.some((d) => d.apontados?.some((a) => a.nome === 'j' && a.valor === -1)));
    confere(menos.length > 0 && menos.every((c) => [...c.atores.values()].some((a) => a.texto === 'j') && [...c.atores.values()].some((a) => a.texto === '-1')), `tabela de objetos (${onde}): j em -1 aparece`, menos.length);
  }
}

// a posição que uma variável aponta não se apaga, mesmo fora do trecho em que a volta anda
{
  for (const { onde, cenas } of await cenasDe(`funcao separa(v: inteiro[], ini: inteiro, ult: inteiro): inteiro {
    var k = ini;
    para j em ini..ult { se v[j] < v[ult] { v[k], v[j] = v[j], v[k]; k += 1; } }
    v[k], v[ult] = v[ult], v[k];
    retorna k;
}
var notas = [6, 9, 2, 7, 4];
separa(notas, 0, 4);
`)) {
    const comUlt = cenas.map((c) => [...c.atores]).filter((at) => at.some(([k]) => /^indice:\d+:ult$/.test(k)));
    const apagada = comUlt.filter((at) => {
      const i = at.find(([k]) => /^indice:\d+:ult$/.test(k))[1];
      return at.some(([k, a]) => /^(peca|casa):/.test(k) && Math.abs(a.x - i.x) < 5 && a.apagado > 0.5);
    });
    confere(comUlt.length > 5 && !apagada.length, `trecho (${onde}): a casa apontada fica à vista`, [comUlt.length, apagada.length]);
  }
}

// uma lista que dá a volta é uma roda: cada nó tem o lugar dele e quem anda é o ponteiro
{
  for (const { onde, cenas } of await cenasDe(`classe Mesa { quem: texto; vizinha: Mesa? = nulo; construtor(quem: texto) { isto.quem = quem; } }
var m1 = novo Mesa("Lia");
var m2 = novo Mesa("Otto");
var m3 = novo Mesa("Rute");
m1.vizinha = m2;
m2.vizinha = m3;
m3.vizinha = m1;
var vez = m1;
para k em 0..4 { vez = vez.vizinha!; }
escreva(vez.quem);
`)) {
    const fechada = cenas.filter((c) => c.ev.para.passo.quadros.at(-1).variaveis.concat(c.ev.para.passo.globais).some((v) => v.nome === 'vez'));
    const lugar = (c, t) => [...c.atores.values()].find((a) => a.texto === `"${t}"` && (a.forma ?? 'caixa') !== 'texto');
    for (const t of ['Lia', 'Otto', 'Rute']) {
      const ls = new Set(fechada.map((c) => lugar(c, t)).filter(Boolean).map((a) => `${Math.round(a.x)} ${Math.round(a.y)}`));
      confere(fechada.length > 5 && ls.size === 1, `roda (${onde}): ${t} não muda de lugar`, [...ls].slice(0, 3));
    }
    const ys = fechada.length ? ['Lia', 'Otto', 'Rute'].map((t) => Math.round(lugar(fechada.at(-1), t)?.y ?? 0)) : [];
    confere(new Set(ys).size > 1, `roda (${onde}): os três não ficam numa fila`, ys);
  }
}

// o vetor em que o programa dá a volta tem a seta do fim ao começo; o que só guarda baldes, não
{
  const comVolta = async (codigo) => (await cenasDe(codigo)).map(({ cenas }) => cenas.some((c) => [...c.atores.keys()].some((k) => k.startsWith('volta:'))));
  confere((await comVolta(`var turma = ["Bia", "Leo", "Nei"];
var i = 0;
para k em 0..5 { escreva(turma[i]); i = (i + 1) % tamanho(turma); }
`)).every(Boolean), 'volta: o vetor circular mostra que dá a volta');
  confere(!(await comVolta(`var conta = [0, 0, 0];
para cada x em [5, 9, 13] { conta[x % 3] += 1; }
escreva(conta);
`)).some(Boolean), 'volta: a casa escolhida pelo resto de um valor não é uma volta');
}

// numa recursão que desfaz o caminho, o verde do grafo volta atrás com ela
{
  for (const { onde, cenas } of await cenasDe(`var trilhas = [[1, 2], [3], [3], []];
var achados = 0;
funcao segue(lugar: inteiro) {
    se lugar == 3 { achados += 1; retorna; }
    para cada perto em trilhas[lugar] { segue(perto); }
}
segue(0);
escreva(achados);
`)) {
    const marcados = (c) => [...c.atores.values()].filter((a) => a.forma === 'disco' && (a.usado || a.verde === 1)).map((a) => a.texto).sort().join('');
    const pelo2 = cenas.filter((c) => c.ev.para.passo.quadros.length === 4 && c.ev.para.passo.quadros[2].variaveis.some((v) => v.nome === 'lugar' && v.valor.texto === '2'));
    confere(pelo2.length > 0 && pelo2.every((c) => !marcados(c).includes('1')), `caminho (${onde}): ao entrar pelo 2, o 1 já não está marcado`, pelo2.map(marcados).slice(0, 3));
  }
}

// quem já saiu do heap fica fora da árvore até o fim, e o par comparado acende nela
{
  for (const { onde, tela, arranjo, cenas } of await cenasDe(`funcao afunda(v: inteiro[], i: inteiro, fim: inteiro) {
    var p = i;
    enquanto 2 * p + 1 < fim {
        var c = 2 * p + 1;
        se c + 1 < fim e v[c + 1] > v[c] { c += 1; }
        se v[p] >= v[c] { retorna; }
        v[p], v[c] = v[c], v[p];
        p = c;
    }
}
var gols = [9, 7, 8, 2, 4];
para f de 4 ate 1 passo -1 {
    gols[0], gols[f] = gols[f], gols[0];
    afunda(gols, 0, f);
}
escreva(gols);
`)) {
    const discos = (c) => [...c.atores.values()].filter((a) => a.forma === 'disco');
    const fim = discos(cenas.at(-1));
    confere(fim.length === 5 && fim.filter((a) => a.oco).length === 4, `heap (${onde}): no fim só a raiz ainda está nele`, fim.map((a) => [a.texto, a.oco]));
    // no próprio passo da comparação, e não no seguinte
    const brancos = (c) => m.quadro(arranjo, c.ev, 0.3, '', { tema: m.TEMAS.escuro, tela, medir, semLegenda: true }).filter((t) => t.o === 'cir' && t.b === m.TEMAS.escuro.tinta && t.c === m.TEMAS.escuro.tinta).length;
    const pares = cenas.filter((c) => c.ev.tipo === 'compara' && c.ev.usa?.length === 2 && c.ev.usa.every((k) => k.startsWith('peca:')));
    confere(pares.length > 2 && pares.every((c) => brancos(c) === 2), `heap (${onde}): os dois comparados acendem na árvore`, pares.map(brancos));
  }
}

// um número negativo de verdade aparece embaixo do vértice; o que ainda não tem valor é que é `?`
{
  for (const { onde, cenas } of await cenasDe(`var ruas = [(0, 1, -4), (1, 2, 3)];
var custo = [0, 99, 99];
para volta em 0..2 {
    para cada (de, ate_, w) em ruas {
        se custo[de] + w < custo[ate_] { custo[ate_] = custo[de] + w; }
    }
}
escreva(custo);
`)) {
    const textos = [...cenas.at(-1).atores.values()].map((a) => a.texto);
    confere(textos.includes('custo -4') && !textos.some((t) => t === 'custo ?'), `custo (${onde}): o negativo aparece como ele é`, textos.filter((t) => /custo/.test(t ?? '')));
  }
}

// um inteiro usado como conjunto tem uma casa por bit, sempre as mesmas
{
  for (const { onde, cenas } of await cenasDe(`var luzes = 0;
para cada k em [1, 4, 0] { luzes = luzes | (1 << k); }
escreva((luzes & (1 << 3)) != 0);
`)) {
    const casas = (c) => [...c.atores].filter(([k]) => /^letra:luzes:\d+$/.test(k)).map(([, a]) => a.texto).join('');
    confere(casas(cenas.at(-1)) === '11001' && new Set(cenas.map((c) => casas(c).length).filter(Boolean)).size === 1, `bits (${onde}): as casas dizem quem está dentro`, casas(cenas.at(-1)));
  }
}

// a ligação que junta dois grupos fica acesa; a que o programa só olhou, não
{
  for (const { onde, cenas } of await cenasDe(`var canos = [(0, 1, 2), (1, 2, 3), (0, 2, 9)];
var bairro = [0, 1, 2];
para i em 0..3 {
    var (a, b, metros) = canos[i];
    se bairro[a] != bairro[b] {
        var sai = bairro[b];
        para x em 0..3 { se bairro[x] == sai { bairro[x] = bairro[a]; } }
    }
}
escreva(bairro);
`)) {
    const verdes = [...cenas.at(-1).atores].filter(([, a]) => a.forma === 'aresta' && a.verde).map(([k]) => k.replace(/^cena:\d+:/, '').replace(/gv(\d+)#0/g, '$1')).sort();
    confere(verdes.join() === '0>1,1>2', `juntar (${onde}): só as duas que juntaram bairros ficam acesas`, verdes);
  }
}

// `x = f(x)`: os valores formam um caminho, e o que se repete fecha a volta
{
  for (const { onde, cenas } of await cenasDe(`funcao pula(n: inteiro): inteiro {
    retorna (n * 3) % 10;
}
var sapo = 2;
para k em 0..6 { sapo = pula(sapo); }
escreva(sapo);
var conta = 1;
para k em 0..3 { conta = conta + 1; }
`)) {
    const fim = [...cenas.at(-1).atores];
    const bolas = fim.filter(([, a]) => a.forma === 'disco');
    confere(bolas.map(([, a]) => a.texto).sort().join() === '2,4,6,8', `sequência (${onde}): cada valor aparece uma vez`, bolas.map(([, a]) => a.texto));
    confere(fim.filter(([k, a]) => a.forma === 'aresta' && /t\d>t\d$/.test(k)).length === 4 && fim.some(([k]) => /:t4>t2$/.test(k)), `sequência (${onde}): a volta fecha no 2`);
    confere(fim.some(([k]) => /^vertice:\d+:sapo$/.test(k)) && !fim.some(([k]) => /^vertice:\d+:conta$/.test(k)), `sequência (${onde}): só quem anda por ela fica em cima dela`);
  }
  // sem repetir valor, ou andando para mais de um lado, não há roda
  for (const { onde, cenas } of await cenasDe(`funcao metade(n: inteiro): inteiro { retorna n / 2; }
var x = 40;
para k em 0..3 { x = metade(x); }
escreva(x);
`)) confere(!cenas.some((c) => [...c.atores.values()].some((a) => a.forma === 'disco')), `sequência (${onde}): sem repetição não vira roda`);
}

// a posição que soma um e volta ao zero anda em volta das chaves do dicionário
{
  for (const { onde, cenas } of await cenasDe(`var paradas = {3: "praca", 9: "escola"};
funcao proxima(h: inteiro): texto {
    enquanto nao paradas.contem(h) { h = (h + 1) % 12; }
    retorna paradas[h];
}
escreva(proxima(10));
`)) {
    const bolas = cenas.map((c) => [...c.atores.values()].filter((a) => a.forma === 'disco'));
    const [tres, nove] = ['3', '9'].map((t) => bolas.find((b) => b.length)?.find((a) => a.texto === t));
    confere(tres && nove && Math.abs(tres.y - nove.y) < 1 && tres.x > nove.x, `em volta (${onde}): o 3 fica à direita e o 9 à esquerda, como num relógio`);
    confere(['10', '11', '0', '1', '2'].every((t) => bolas.some((b) => b.some((a) => a.texto === t))), `em volta (${onde}): a posição passa pelo zero`);
  }
}

// casas, índices e textos: cada nome só na casa que ele diz, e o que o programa ainda usa continua à vista
{
  const de = (c, re) => [...c.atores].filter(([k]) => re.test(k));
  const textos = (c, re) => de(c, re).map(([, a]) => a.texto).join('');
  const linha = (c) => c.ev.linha;

  // o índice que é uma conta aponta a casa da conta; o nome sozinho, não
  for (const { onde, cenas } of await cenasDe(`var chuva = [3, 0, 7, 2];
var soma = 0;
para dia de 1 ate 4 {
    soma += chuva[dia - 1];
}
escreva(soma);
`)) {
    const nomes = new Set(cenas.flatMap((c) => de(c, /^indice:/).map(([, a]) => a.texto)));
    confere(nomes.has('dia - 1') && !nomes.has('dia'), `conta no índice (${onde}): só a conta aponta`, [...nomes]);
  }

  // um mapa feito de textos é um quadro de letras, e a linha trocada inteira acende inteira
  for (const { onde, cenas } of await cenasDe(`var horta = ["..x.", ".xx.", "...."];
var pes = 0;
para l em 0..3 {
    para c em 0..4 {
        se horta[l][c] == \`x\` { pes += 1; }
    }
}
horta[1] = "oooo";
escreva(pes);
`)) {
    const com = cenas.filter((c) => c.ev.para.passo.desenhos.length);
    confere(com.every((c) => textos(c, /^casa:/).length === 12), `mapa de textos (${onde}): 12 letras em todos os passos`, com.map((c) => textos(c, /^casa:/).length));
    const lendo = cenas.find((c) => linha(c) === 5 && c.ev.usa?.length === 1);
    confere(lendo && /^casa:\d+:0:0$/.test(lendo.ev.usa[0]), `mapa de textos (${onde}): a letra lida acende na linha e na coluna dela`, lendo?.ev.usa);
    const muda = cenas.find((c) => linha(c) === 8 && c.ev.tipo === 'guarda');
    confere(muda?.ev.alvo.pecas.length === 4 && muda.ev.frase[0].startsWith('horta[1] era'), `mapa de textos (${onde}): a linha guardada muda inteira`, [muda?.ev.alvo, muda?.ev.frase]);
  }

  // a lista escrita no próprio laço e o texto que ele lê ficam na tela, também dentro da função chamada
  for (const { onde, cenas } of await cenasDe(`funcao vogal(c: caractere): logico { retorna c == \`a\` ou c == \`o\`; }
funcao vogais(t: texto): inteiro {
    var n = 0;
    para i em 0..tamanho(t) { se vogal(t[i]) { n += 1; } }
    retorna n;
}
para cada fruta em ["caju", "coco"] { escreva(vogais(fruta)); }
`)) {
    const dentro = cenas.filter((c) => c.ev.para.passo.quadros.at(-1)?.funcao === 'vogal' && c.ev.de.passo.quadros.at(-1)?.funcao === 'vogal');
    confere(dentro.length > 4 && dentro.every((c) => ['caju', 'coco'].includes(textos(c, /^letra:/))), `texto aberto (${onde}): continua aberto na função auxiliar`, dentro.map((c) => textos(c, /^letra:/)));
    confere(dentro.every((c) => de(c, /^indice:|^nome:/).some(([, a]) => a.texto === 'i')), `texto aberto (${onde}): o índice de quem chamou continua no lugar`);
  }
  for (const { onde, cenas } of await cenasDe(`var maior = 0;
para cada peso em [4, 11, 6] {
    se peso > maior { maior = peso; }
}
`)) {
    const volta = cenas.filter((c) => linha(c) === 3);
    confere(volta.length > 3 && volta.every((c) => [...c.atores.values()].filter((a) => ['4', '11', '6'].includes(a.texto) && a.forma !== 'texto').length >= 3), `lista do laço (${onde}): os itens ficam à vista`);
  }

  // dois limites que se apertam sem vetor nenhum: uma reta com o meio
  for (const { onde, cenas } of await cenasDe(`var baixo = 1;
var alto = 64;
var segredo = 23;
enquanto baixo < alto {
    var palpite = (baixo + alto) / 2;
    se palpite < segredo { baixo = palpite + 1; } senao { alto = palpite; }
}
escreva(baixo);
`)) {
    const x = (c, n) => [...c.atores].find(([k, a]) => /^(nome|reta:nome):/.test(k) && a.texto === n)?.[1].x;
    const nela = cenas.filter((c) => linha(c) === 6 && c.ev.tipo === 'compara' && x(c, 'palpite') !== undefined);
    confere(nela.length > 4 && nela.every((c) => x(c, 'baixo') <= x(c, 'palpite') && x(c, 'palpite') <= x(c, 'alto')), `reta da busca (${onde}): o meio fica entre os limites`, nela.length);
  }

  // quem espera uma conta continua à vista, e na volta a linha e os índices são os dele
  for (const { onde, cenas } of await cenasDe(`funcao dobro(x: inteiro): inteiro { var r = x * 2; retorna r; }
funcao junta(v: inteiro[]): inteiro {
    var total = 5;
    para j em 0..tamanho(v) { total += dobro(v[j]); }
    retorna total;
}
var caixas = [3, 8];
escreva(junta(caixas));
`)) {
    const dentro = cenas.filter((c) => linha(c) === 1 && c.ev.de.passo.quadros.at(-1)?.funcao === 'dobro');
    confere(dentro.length > 3 && dentro.every((c) => c.atores.has('var:total')), `quem espera (${onde}): total não some`);
    const volta = cenas.filter((c) => linha(c) === 4 && c.ev.para.passo.quadros.at(-1)?.funcao === 'junta');
    confere(volta.length > 3 && volta.every((c) => !c.ev.para.passo.desenhos.some((d) => d.apontados?.some((a) => a.nome === 'x'))), `volta de chamada (${onde}): os índices são de quem chamou`);
  }

  // a linha da tabela com nome próprio não aparece outra vez como vetor, e a que vem inteira acende inteira
  for (const { onde, cenas } of await cenasDe(`var salas = [[4, 1], [7, 9], [2, 6]];
var maior = 0;
para cada sala em salas {
    para k em 0..2 { se sala[k] > maior { maior = sala[k]; } }
}
`)) {
    const c4 = cenas.filter((c) => linha(c) === 4);
    confere(c4.length > 5 && c4.every((c) => c.ev.para.passo.desenhos.length === 1), `linha da tabela (${onde}): uma vez só`, c4.map((c) => c.ev.para.passo.desenhos.length));
    const pega = cenas.filter((c) => linha(c) === 3 && c.ev.usa?.length);
    confere(pega.length === 3 && pega.every((c) => c.ev.usa.length === 2), `linha da tabela (${onde}): a que o laço pega acende inteira`, pega.map((c) => c.ev.usa));
  }

  // um número que não é vértice não aponta nenhum
  for (const { onde, cenas } of await cenasDe(`var rua: dicionario<inteiro, inteiro[]> = { 1: [2], 2: [1, 3], 3: [2] };
funcao anda(casa: inteiro, veio: inteiro) {
    para cada outra em rua[casa] {
        se outra != veio { anda(outra, casa); }
    }
}
anda(1, 0);
`)) {
    const zero = cenas.filter((c) => c.ev.para.passo.quadros.at(-1)?.variaveis.some((v) => v.nome === 'veio' && v.valor.texto === '0'));
    confere(zero.length > 2 && zero.every((c) => ![...c.atores.keys()].some((k) => /^vertice:.*:veio$/.test(k))), `vértice que não existe (${onde}): o 0 não aponta`, zero.length);
  }
}

// a coleção que é campo fica dentro do cartão do dono, na ordem dela, com uma seta para cada objeto guardado
{
  for (const { onde, cenas } of await cenasDe(`classe Musica {
    nome: texto;
    segundos: inteiro;
    construtor(nome: texto, segundos: inteiro) { isto.nome = nome; isto.segundos = segundos; }
}
classe Disco {
    titulo: texto;
    faixas: Musica[] = [];
    notas: inteiro[] = [];
    construtor(titulo: texto) { isto.titulo = titulo; }
    por(f: Musica) { isto.faixas.adicionar(f); isto.notas.adicionar(f.segundos / 60); }
}
var d = novo Disco("Verao");
d.por(novo Musica("Mar", 180));
d.por(novo Musica("Sol", 240));
escreva(tamanho(d.faixas));
`)) {
    const at = [...cenas.at(-2).atores];
    const dono = at.find(([k, a]) => /^no:\d+$/.test(k) && at.some(([q, b]) => q === `valor:${k.slice(3)}:titulo` && b.texto.includes('Verao')))?.[1];
    const casas = at.filter(([k]) => /^peca:\d+:\d+$/.test(k)).map(([, a]) => a);
    const dentro = casas.filter((a) => dono && Math.abs(a.x - dono.x) < dono.w / 2 && Math.abs(a.y - dono.y) < dono.h / 2);
    confere(dono && casas.length === 4 && dentro.length === 4, `coleção do dono (${onde}): as duas ficam dentro do cartão`, [casas.length, dentro.length]);
    const setas = at.filter(([k, a]) => a.forma === 'aresta' && /^liga:/.test(k));
    confere(setas.length === 2, `coleção do dono (${onde}): uma seta para cada objeto guardado`, setas.map(([k]) => k));
  }
}

// dois vetores só dividem a régua quando a mesma variável anda nos dois; a ordem de visita não é um deles
{
  for (const { onde, cenas } of await cenasDe(`var custo = [4, 2, 7, 1, 5];
var livre = [0, 0, 0, 0, 0];
var saida: inteiro[] = [];
para rodada em 0..5 {
    var qual = -1;
    para k em 0..5 { se livre[k] == 0 e (qual < 0 ou custo[k] < custo[qual]) { qual = k; } }
    livre[qual] = 1;
    saida.adicionar(qual);
}
escreva(saida);
`)) {
    const { atores } = cenas.at(-2);
    const nome = (x) => [...atores].find(([k, a]) => k.startsWith('bloco:') && a.texto === x);
    const id = nome('saida')?.[0].slice(6);
    confere(id && [...atores.keys()].some((k) => k.startsWith(`num:${id}:0:`)), `régua (${onde}): a ordem de saída tem as posições dela`, [...atores.keys()].filter((k) => k.startsWith('num:')).slice(0, 12));
  }
}

// números que não são coordenadas não viram pontos no plano; o que a conta trata como lugar, sim
{
  const noPlano = (cenas) => cenas.some(({ atores }) => [...atores.values()].some((a) => /no plano$/.test(a.texto)));
  for (const { onde, cenas } of await cenasDe(`var ruas = [(0, 1), (1, 3), (0, 2), (2, 3)];
var grau = [0, 0, 0, 0];
para cada (a, b) em ruas { grau[a] += 1; grau[b] += 1; }
escreva(grau);
`)) confere(!noPlano(cenas), `plano (${onde}): pares de vértices não são pontos`);
  for (const { onde, cenas } of await cenasDe(`classe Praca {
    x: inteiro;
    y: inteiro;
    construtor(x: inteiro, y: inteiro) { isto.x = x; isto.y = y; }
    longe(o: Praca): inteiro { retorna (isto.x - o.x) * (isto.x - o.x) + (isto.y - o.y) * (isto.y - o.y); }
}
var a = novo Praca(1, 2);
var b = novo Praca(5, 5);
escreva(a.longe(b));
`)) confere(noPlano(cenas), `plano (${onde}): os dois pontos de uma distância aparecem nele`);
}

// barras são para grandezas: com um número negativo, ou sem comparação de ordem, ficam as casas
{
  for (const [codigo, porque] of [
    [`var saldo = [12, -5, 30, -8];\nvar menor = saldo[0];\npara k em 1..4 { se saldo[k] < menor { menor = saldo[k]; } }\nescreva(menor);\n`, 'com negativo'],
    [`var letra = [1, 0, 2, 1];\nvar uns = 0;\npara k em 0..4 { se letra[k] == 1 { uns += 1; } }\nescreva(uns);\n`, 'códigos'],
  ]) for (const { onde, arranjo } of await cenasDe(codigo)) confere(arranjo.cenario !== 'colunas', `barras (${onde}): ${porque} fica em casas`, arranjo.cenario);
}

// linhas de texto do mesmo tamanho são um desenho: uma embaixo da outra, em letra igual
{
  for (const { onde, cenas } of await cenasDe(`var quadro: texto[] = [];
para l em 0..4 {
    var linha = "";
    para c em 0..6 { linha += se (l + c) % 2 == 0 { "#" } senao { "." }; }
    quadro.adicionar(linha);
}
para cada q em quadro { escreva(q); }
`)) {
    // aberto em quadro de letras, vale a primeira letra de cada linha
    const ls = [...cenas.at(-2).atores].filter(([k, a]) => /^peca:|^casa:/.test(k) && (/^"?[#.]{6}"?$/.test(a.texto) || /^casa:\d+:\d+:0$/.test(k))).map(([, a]) => a);
    confere(ls.length === 4 && ls.every((a) => perto(a.x, ls[0].x)) && new Set(ls.map((a) => Math.round(a.y))).size === 4, `desenho em texto (${onde}): uma linha embaixo da outra`, ls.map((a) => [a.texto, Math.round(a.x), Math.round(a.y)]));
  }
}

// uma lista de listas comprida segue ao lado, inteira, em vez de encolher ou perder as últimas linhas
{
  for (const { onde, cenas } of await cenasDe(`var times: texto[][] = [];
var gente = ["Lia", "Rui", "Bia", "Caio"];
para m em 0..16 {
    var time: texto[] = [];
    para b em 0..4 { se m & (1 << b) != 0 { time.adicionar(gente[b]); } }
    times.adicionar(time);
}
escreva(tamanho(times));
`)) {
    const linhas = new Set([...cenas.at(-2).atores.keys()].flatMap((k) => /^(?:casa|vazia):\d+:(\d+)(?::\d+)?$/.exec(k)?.[1] ?? []));
    confere(linhas.size === 16, `lista de listas (${onde}): as 16 linhas à vista`, linhas.size);
  }
}

// o segundo vetor de um objeto que o passo a passo desenha com forma própria também aparece quando o programa mexe nele
{
  for (const { onde, cenas } of await cenasDe(`classe PilhaDoMaior {
    dados: inteiro[] = [];
    maiores: inteiro[] = [];
    empilhar(x: inteiro) {
        isto.dados.adicionar(x);
        se tamanho(isto.maiores) == 0 ou x >= isto.maiores[tamanho(isto.maiores) - 1] { isto.maiores.adicionar(x); }
    }
    desempilhar(): inteiro {
        var x = isto.dados.removerUltimo();
        se x == isto.maiores[tamanho(isto.maiores) - 1] { isto.maiores.removerUltimo(); }
        retorna x;
    }
}
var g = novo PilhaDoMaior();
para cada x em [4, 9, 2, 9] { g.empilhar(x); }
escreva(g.desempilhar(), g.desempilhar());
`)) confere(cenas.slice(8).filter(({ atores }) => [...atores.values()].some((a) => /maiores/.test(a.texto))).length > cenas.length / 2, `segundo vetor (${onde}): maiores à vista`);
}

// no telefone, várias árvores ao mesmo tempo descem a tela, e a cena cabe na tela
{
  const [, { cenas, onde }] = await cenasDe(`classe Galho {
    v: inteiro;
    a: Galho? = nulo;
    b: Galho? = nulo;
    construtor(v: inteiro) { isto.v = v; }
}
funcao copa(v: inteiro): Galho { var g = novo Galho(v); g.a = novo Galho(v - 1); g.b = novo Galho(v + 1); retorna g; }
var um = copa(20);
var dois = copa(40);
var tres = copa(60);
var quatro = copa(80);
var soma = um.v + dois.v + tres.v + quatro.v;
escreva(soma);
`);
  const { atores, camera } = cenas.at(-2);
  const y = (v) => [...atores.values()].find((a) => a.texto === String(v) && a.forma !== 'texto')?.y;
  confere(y(20) === y(40) && y(40) < y(60) && y(60) === y(80), `árvores (${onde}): quatro ficam em duas linhas`, [y(20), y(40), y(60), y(80)]);
  confere(!cenas.some((c) => c.camera.passeia) && camera.w > 0, `árvores (${onde}): a cena cabe`);
}

// um texto comprido quebra em linhas; o que nem assim cabe perde o meio: o fim, onde ele cresce, continua à vista
{
  for (const { onde, cenas } of await cenasDe(`var frase = "comeco";
para k em 0..12 { frase += " parte" + texto(k); }
escreva(tamanho(frase));
`)) {
    const { atores } = cenas.at(-2);
    const lido = [...atores].filter(([k]) => k.startsWith('valor:corpo.frase:')).map(([, a]) => a.texto).join(' ') || atores.get('var:frase')?.texto;
    confere(/^"comeco/.test(lido) && /parte11"$/.test(lido), `texto comprido (${onde}): o começo e o fim`, lido);
  }
}

// a recursão que se divide mostra o desenho de todas as chamadas, com o que cada uma devolveu
{
  const [{ cenas, onde }] = await cenasDe(`funcao escadas(degraus: inteiro): inteiro {
    se degraus <= 1 { retorna 1; }
    retorna escadas(degraus - 1) + escadas(degraus - 2);
}
escreva(escadas(4));
`);
  const nos = (c) => [...c.atores].filter(([k]) => k.startsWith('chamada:'));
  const valores = (c) => [...c.atores].filter(([k]) => k.startsWith('devolveu:')).sort((a, b) => a[0].split(':')[1] - b[0].split(':')[1]).map(([, a]) => a.texto);
  confere(nos(cenas.at(-1)).length === 9 && valores(cenas.at(-1)).join() === '5,3,2,1,1,1,2,1,1', `chamadas (${onde}): as nove, cada uma com o valor dela`, [nos(cenas.at(-1)).length, valores(cenas.at(-1))]);
  confere(cenas.slice(1, -3).every((c) => nos(c).filter(([, a]) => a.uso > 0).length === 1), `chamadas (${onde}): só a de agora fica acesa`);
  const onde1 = new Map(cenas.flatMap(nos).map(([k, a]) => [k, a.texto]));
  confere([...onde1.values()].join() === '4,3,2,1,0,1,2,1,0', `chamadas (${onde}): na ordem em que foram feitas`, [...onde1.values()]);
}
{
  for (const { onde, cenas } of await cenasDe(`funcao conta(n: inteiro): inteiro { se n == 0 { retorna 0; } retorna 1 + conta(n - 1); }
escreva(conta(4));
`)) confere(!cenas.some((c) => [...c.atores.keys()].some((k) => k.startsWith('chamada:'))), `chamadas (${onde}): uma fila de chamadas já se lê nos andares`);
}

// numa recursão, o que a chamada guarda fica escrito no cartão dela, também enquanto ela espera
{
  for (const { onde, cenas } of await cenasDe(`funcao peca(largura: inteiro): inteiro {
    se largura < 2 { retorna 1; }
    var metade = largura / 2;
    var sobra = largura % 2;
    retorna peca(metade) + sobra;
}
escreva(peca(13));
`)) {
    const comConta = cenas.filter((c) => c.atores.has('var:metade') && c.atores.has('var:sobra'));
    confere(comConta.length > 2, `guardadas (${onde}): metade e sobra no cartão`, comConta.length);
    const espera = cenas.find((c) => c.atores.get('var:1:metade')?.texto === '6' && c.atores.get('var:1:sobra')?.texto === '1');
    confere(espera, `guardadas (${onde}): quem espera continua mostrando 6 e 1`);
    // o que a chamada recebeu já está no título
    confere(!cenas.some((c) => c.atores.has('var:largura')), `guardadas (${onde}): o parâmetro não aparece duas vezes`);
  }
  for (const { onde, cenas } of await cenasDe(`funcao riscos(n: inteiro): texto {
    retorna se n == 0 { "." } senao { riscos(n - 1) + "|" };
}
escreva(riscos(3));
`)) confere(cenas.some((c) => c.atores.get('texto:1')?.texto === '\u25a2 + "|"'), `ramo (${onde}): quem espera mostra a conta do senao`, cenas.map((c) => c.atores.get('texto:1')?.texto).join(' / '));
}

// o campo que o desenho do objeto não mostra ganha uma caixa enquanto o método o usa
{
  for (const { onde, cenas } of await cenasDe(`classe Vagao {
    carga: texto;
    atras: Vagao?;
    construtor(carga: texto, atras: Vagao?) { isto.carga = carga; isto.atras = atras; }
}
classe Trem {
    frente: Vagao? = nulo;
    engatados: inteiro = 0;
    engata(carga: texto) {
        isto.frente = novo Vagao(carga, isto.frente);
        isto.engatados += 1;
    }
}
var trem = novo Trem();
trem.engata("milho");
trem.engata("soja");
trem.engata("areia");
`)) {
    const valores = [...new Set(cenas.flatMap((c) => c.atores.get('var:isto.engatados')?.texto ?? []))];
    confere(valores.join() === '0,1,2,3', `campo solto (${onde}): engatados aparece e muda`, valores);
  }
}

// o índice do vetor que virou grafo marca o vértice
{
  for (const { onde, cenas } of await cenasDe(`var acima = [0, 0, 0, 1, 1, 3];
var degraus = vetor(6, 0);
para x em 1..6 { degraus[x] = degraus[acima[x]] + 1; }
funcao sobe(p: inteiro): inteiro {
    var aqui = p;
    enquanto degraus[aqui] > 1 { aqui = acima[aqui]; }
    retorna aqui;
}
escreva(sobe(5));
`)) {
    const marcas = [...new Set(cenas.flatMap((c) => [...c.atores.keys()].filter((k) => k.startsWith('vertice:') && k.endsWith(':aqui'))))];
    confere(marcas.length > 0, `grafo de um vetor (${onde}): aqui aparece no vértice`, marcas);
  }
  // o valor da casa não é um vértice, mesmo parecendo
  for (const { onde, cenas } of await cenasDe(`var estrada = [[0, 1, 1], [1, 0, 0], [1, 0, 0]];
funcao saidas(casa: inteiro): inteiro {
    var total = 0;
    para cada ha em estrada[casa] { total += ha; }
    retorna total;
}
funcao anda(de: inteiro, foi: logico[]) {
    foi[de] = verdadeiro;
    para vai em 0..3 { se estrada[de][vai] == 1 e nao foi[vai] { anda(vai, foi); } }
}
anda(0, [falso, falso, falso]);
escreva(saidas(0), saidas(1));
`)) confere(!cenas.some((c) => [...c.atores.keys()].some((k) => k.startsWith('vertice:') && k.endsWith(':ha'))), `grafo de uma matriz (${onde}): o valor lido não marca vértice`);
}

// o texto de fora que a função não lê continua uma caixa
{
  for (const { onde, cenas } of await cenasDe(`var bilhete = "volto logo";
funcao vogais(t: texto): inteiro {
    var n = 0;
    para i em 0..tamanho(t) { se t[i] == \`o\` { n += 1; } }
    retorna n;
}
var antes = vogais(bilhete);
var depois = vogais("boa noite");
escreva(antes, depois);
`)) {
    const segunda = cenas.filter((c) => [...c.atores.keys()].some((k) => k.startsWith('letra:t:')));
    confere(segunda.length > 4 && !segunda.some((c) => [...c.atores.keys()].some((k) => k.startsWith('letra:bilhete:'))), `texto de fora (${onde}): não abre em letras`, segunda.length);
  }
}
// a forma dos dados: o que o programa guarda decide o desenho, e nada aparece duas vezes
{
  // dividir e juntar: cada chamada mostra o pedaço que recebeu e, no fim, o que devolveu
  const [{ cenas, onde }] = await cenasDe(`funcao arruma(parte: inteiro[]): inteiro[] {
    se tamanho(parte) < 2 { retorna parte; }
    var corte = tamanho(parte) / 2;
    var a = arruma(parte.fatiar(0, corte));
    var b = arruma(parte.fatiar(corte, tamanho(parte)));
    var pronto: inteiro[] = [];
    enquanto tamanho(a) > 0 e tamanho(b) > 0 {
        se a[0] < b[0] { pronto.adicionar(a.removerPrimeiro()); } senao { pronto.adicionar(b.removerPrimeiro()); }
    }
    retorna pronto + a + b;
}
escreva(arruma([6, 2, 9, 4]));
`);
  const nos = (c) => [...c.atores].filter(([k]) => k.startsWith('chamada:')).map(([, a]) => a.texto);
  const primeiro = new Map(cenas.flatMap((c) => [...c.atores].filter(([k]) => k.startsWith('chamada:')).map(([k, a]) => [k, a.texto])).reverse());
  confere([...primeiro.values()].includes('9 4') && [...primeiro.values()].includes('6 2 9 4'), `dividir e juntar (${onde}): o pedaço de cada chamada`, [...primeiro.values()]);
  confere(nos(cenas.at(-1)).includes('2 4 6 9') && nos(cenas.at(-1)).includes('4 9'), `dividir e juntar (${onde}): o que cada uma devolveu`, nos(cenas.at(-1)));
}
{
  // uma função que chama outra que a chama de volta também é recursão
  for (const { onde, cenas } of await cenasDe(`funcao sobe(n: inteiro): inteiro { se n > 6 { retorna n; } retorna desce(n + 3); }
funcao desce(n: inteiro): inteiro { retorna sobe(n - 1); }
var inicios = [1, 4];
para cada x em inicios { escreva(sobe(x)); }
`)) {
    const altura = (c) => [...c.atores.keys()].filter((k) => /^pilha:\d+$/.test(k)).length;
    confere(Math.max(...cenas.map(altura)) === 6, `recursão entre duas funções (${onde}): a pilha das chamadas`, Math.max(...cenas.map(altura)));
    confere(altura(cenas.at(-1)) === 0, `recursão entre duas funções (${onde}): no fim não sobra chamada`);
  }
}
{
  // o texto que as chamadas leem com um índice fica aberto, com o índice embaixo
  for (const { onde, cenas } of await cenasDe(`funcao conta(palavra: texto, k: inteiro): inteiro {
    se k == tamanho(palavra) { retorna 0; }
    retorna (se palavra[k] == \`a\` { 1 } senao { 0 }) + conta(palavra, k + 1);
}
escreva(conta("casa", 0));
`)) {
    const meio = cenas.filter((c) => c.atores.has('pilha:1'));
    confere(meio.length > 0 && meio.every((c) => [...c.atores.keys()].some((k) => k.startsWith('letra:'))), `recursão num texto (${onde}): as letras à vista`);
  }
}
{
  // dois objetos da mesma classe: a árvore de cada um tem o nome de quem a guarda, dentro e fora do método
  const [{ cenas, onde }] = await cenasDe(`classe Monte {
    v: inteiro[] = [];
    poe(x: inteiro) {
        isto.v.adicionar(x);
        var i = tamanho(isto.v) - 1;
        enquanto i > 0 e isto.v[(i - 1) / 2] > isto.v[i] {
            isto.v.trocar(i, (i - 1) / 2);
            i = (i - 1) / 2;
        }
    }
}
var claro = novo Monte();
var escuro = novo Monte();
para cada x em [5, 3, 8, 1] { claro.poe(x); escuro.poe(10 - x); }
escreva(claro.v, escuro.v);
`);
  const nomes = new Set(cenas.flatMap((c) => [...c.atores].filter(([k, a]) => k.startsWith('bloco:') && /^árvore/.test(a.texto)).map(([, a]) => a.texto)));
  confere([...nomes].sort().join() === 'árvore de claro.v,árvore de escuro.v', `nome da estrutura (${onde}): o da variável, sempre`, [...nomes]);
}
{
  // duas listas no meio da mesma linha não têm o mesmo nome
  const [{ cenas, onde }] = await cenasDe('var pares = [1, 2, 3, 4].filtrar((x) => x % 2 == 0).mapear((x) => x * 10);\nescreva(pares);\n');
  const repetem = cenas.filter((c) => [...c.atores].filter(([k, a]) => k.startsWith('bloco:') && a.texto === 'resultado').length > 1);
  confere(!repetem.length, `resultados do meio (${onde}): cada um com o seu nome`, repetem.length);
}
{
  // um número que cai entre os de uma lista em ordem: a reta mostra entre quais
  for (const { onde, cenas } of await cenasDe(`var faixas = [(10, "leve"), (25, "medio"), (60, "pesado")];
funcao classe1(peso: inteiro): texto {
    para cada (ate1, nome) em faixas {
        se peso <= ate1 { retorna nome; }
    }
    retorna "fora";
}
escreva(classe1(18), classe1(40));
`)) {
    const c = cenas.filter((x) => x.atores.get('regua:agora')?.texto === 'peso 18').at(-1)?.atores;
    confere(c && c.get('regua:10').x < c.get('regua:agora').x && c.get('regua:agora').x < c.get('regua:25').x && c.get('regua:nome:25').texto === 'medio', `número na reta (${onde}): entre os dois vizinhos`);
  }
}
{
  // uma lista de casas posta em cima de uma tabela aparece nela, deslocada
  const [{ cenas, onde }] = await cenasDe(`var piso = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
var movel = [(0, 0), (0, 1)];
var baixo = 0;
enquanto baixo < 2 { baixo += 1; }
para cada (l, c) em movel { piso[l + baixo][c] = 5; }
escreva(piso);
`);
  const tracejadas = (c) => [...c.atores].filter(([k, a]) => /^casa:/.test(k) && a.oco).map(([k]) => k.split(':').slice(2).join()).join(' ');
  const vistas = [...new Set(cenas.map(tracejadas))].filter(Boolean);
  confere(vistas.join('|') === '0,0 0,1|1,0 1,1|2,0 2,1' && !tracejadas(cenas.at(-1)), `lista em cima da tabela (${onde}): onde ela está agora`, vistas);
}
{
  // a parede de um mapa tem fundo próprio; o chão fica raso
  const [{ cenas, onde }] = await cenasDe(`var mapa = [['#', '#', '#'], ['#', ' ', '#'], ['#', ' ', '#']];
var l = 1;
enquanto l < 3 e mapa[l][1] == ' ' { mapa[l][1] = '.'; l += 1; }
escreva(l);
`.replaceAll("'", '`'));
  const c = cenas[1].atores;
  const casas = [...c].filter(([k]) => /^(casa|peca):/.test(k)).map(([, a]) => a);
  confere(casas.some((a) => a.texto === '#' && !a.raso) && casas.some((a) => a.raso), `mapa (${onde}): parede de um jeito, chão de outro`, casas.map((a) => [a.texto, a.raso]));
}
{
  // vetor de objetos ainda vazio tem o lugar dele, e com mais de uma classe cada linha diz a sua
  const [{ cenas, onde }] = await cenasDe(`classe Forma { nome: texto; construtor(nome: texto) { isto.nome = nome; } }
classe Roda herda Forma { raio: inteiro; construtor(r: inteiro) { super.construtor("roda"); isto.raio = r; } }
classe Placa herda Forma { lado: inteiro; construtor(x: inteiro) { super.construtor("placa"); isto.lado = x; } }
var formas: Forma[] = [];
formas.adicionar(novo Roda(2));
formas.adicionar(novo Placa(5));
formas.adicionar(novo Roda(7));
para cada f em formas { escreva(f.nome); }
`);
  confere(cenas.some((c) => [...c.atores].some(([k, a]) => k.startsWith('vazio:') && a.oco)), `vetor de objetos (${onde}): vazio, ele tem uma caixa`);
  const escritos = [...cenas.at(-2).atores.values()].map((a) => a.texto);
  confere(['Roda', 'Placa'].every((n) => escritos.some((t) => t === n)), `vetor de objetos (${onde}): a classe de cada um`, escritos);
}

// cada estrutura e cada variável tem um lugar só, do começo ao fim, e um vetor curto fica numa linha
{
  const codigo = `funcao maiorAte(notas: inteiro[], fim: inteiro): inteiro {
    var alto = notas[0];
    para q em 1..fim { se notas[q] > alto { alto = notas[q]; } }
    retorna alto;
}
var notas = [31, 8, 45, 12, 60, 27, 19, 50];
var nomes = ["Lia", "Beto", "Nara", "Ciro", "Duda", "Edu", "Gil", "Hana"];
var recordes: inteiro[] = [];
var soma = 0;
para vez de 2 ate 8 passo 2 {
    var r = maiorAte(notas, vez);
    recordes.adicionar(r);
    soma += r;
    escreva(nomes[vez - 1], soma);
}
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const lugares = new Map();
    for (const c of cenas.filter((x) => !x.ev.para.fim)) for (const [k, a] of c.atores) if (/^(peca|var):/.test(k)) lugares.set(k, new Set([...(lugares.get(k) ?? []), `${Math.round(a.x)},${Math.round(a.y)}`]));
    const andam = [...lugares].filter(([, s]) => s.size > 1);
    confere(!andam.length, `lugar fixo (${onde}): casas e caixas não andam pela cena`, andam.map(([k, s]) => [k, ...s]).slice(0, 5));
    const vetores = new Map();
    for (const [k, a] of cenas.at(-3).atores) if (k.startsWith('peca:')) vetores.set(k.split(':')[1], [...(vetores.get(k.split(':')[1]) ?? []), a]);
    // no telefone, casas largas podem vir numa lista, uma embaixo da outra
    confere(vetores.size === 3 && [...vetores.values()].every((xs) => ['x', 'y'].some((e) => new Set(xs.map((a) => Math.round(a[e]))).size === 1)), `lugar fixo (${onde}): vetor de oito casas não quebra em duas linhas`, [...vetores].map(([k, xs]) => [k, ...xs.map((a) => `${Math.round(a.x)},${Math.round(a.y)}`)]));
  }
}

// uma grade feita de textos do mesmo tamanho fica em pé, com as letras alinhadas
for (const { onde, cenas } of await cenasDe(`var chave = "LUAR";
var segredo = "TENDADOSNOVEFRIO";
var faixas: texto[] = [];
para p em 0..4 { faixas.adicionar(segredo.fatiar(p * 4, p * 4 + 4)); }
para c em 0..4 {
    var coluna = "";
    para cada f em faixas { coluna += texto(f[c]); }
    escreva(chave[c], coluna);
}
`)) {
  const casas = [...cenas.at(-3).atores].filter(([k, a]) => k.startsWith('peca:') && a.texto.length === 4).map(([, a]) => a);
  confere(casas.length === 4 && new Set(casas.map((a) => Math.round(a.x))).size === 1 && !casas.some((a) => a.texto.includes('"')), `grade de textos (${onde}): uma linha embaixo da outra`, casas.map((a) => [a.texto, a.x, a.y]));
}

// uma medida só não liga dois pontos no plano
for (const { onde, cenas } of await cenasDe(`var px = [1, 4, 9, 6];
var py = [2, 7, 3, 8];
var melhor = 0;
para u em 0..4 { para w em 0..4 {
    var vao = px[u] - px[w];
    se vao > melhor e py[u] > 2 { melhor = vao; }
} }
escreva(melhor);
`)) confere(!cenas.some((c) => [...c.atores.keys()].some((k) => /^plano:.*:par:/.test(k))), `plano (${onde}): sem reta entre dois pontos que a conta não liga`);

// a saída aparece como no terminal: a linha em branco conta, e a tabulação alinha as colunas
for (const { onde, cenas } of await cenasDe(`escreva("cha\\t3");
escreva();
escreva("biscoito\\t5");
`)) {
  const ls = [...cenas.at(-1).atores].filter(([k]) => k.startsWith('saida:')).map(([, a]) => a.texto);
  confere(ls.length === 3 && ls[1] === '' && ls[0] === 'cha     3' && ls[2] === 'biscoito        5', `saída (${onde}): linha em branco e tabulação`, ls);
}

// nas barras, a bolinha vai para o nome que mudou
for (const { onde, cenas, arranjo } of await cenasDe(`var alturas = [52, 17, 38, 24];
var a = 0;
var b = 3;
enquanto a < b {
    se alturas[a] > alturas[b] { a += 1; } senao { b -= 1; }
}
escreva(alturas[a]);
`)) {
  const errada = cenas.find((c) => {
    const nome = /^(\S+) era \d/.exec(c.ev.frase.join(''))?.[1];
    const q = nome && [...c.atores].find(([k]) => k.startsWith('indice:') && k.endsWith(`:${nome}`))?.[1];
    if (!q) return false;
    const onde = arranjo.ponto(c.ev.para);
    return Math.hypot(onde.x - q.x, onde.y - q.y) > 60;
  });
  confere(!errada, `barras (${onde}): a bolinha fica do lado do nome que mudou`, errada?.ev.frase);
}

// ----- setas, nós e nomes -----
/** De cada seta à vista: a ponta desenhada e se outra peça fica em cima do meio dela. */
const pontas = (ts) => ts.flatMap((t, i) => {
  if (t.o !== 'pol' || t.p.length !== 3 || t.a < 0.5) return [];
  const [x, y] = [0, 1].map((e) => t.p[0][e] * 0.5 + (t.p[1][e] + t.p[2][e]) * 0.25);
  return [ts.slice(i + 1).some((o) => o.a > 0.5 && o.c && (o.o === 'ret' ? x > o.x && x < o.x + o.w && y > o.y && y < o.y + o.h : o.o === 'cir' && Math.hypot(x - o.x, y - o.y) < o.r))];
});
/** Por dentro de quais outros nós passa a linha `k`. */
const porTras = (atores, k) => {
  const [base, a, b] = /^(cena:\d+:)(.+?)[<>](.+)$/.exec(k)?.slice(1) ?? [];
  const ps = atores.get(k)?.pontos;
  if (!ps || !b) return [];
  const passa = (c) => ps.slice(1).some(([x, y], i) => Array.from({ length: 21 }, (_, n) => n / 20).some((t) => Math.abs(ps[i][0] + (x - ps[i][0]) * t - c.x) < c.w / 2 - 4 && Math.abs(ps[i][1] + (y - ps[i][1]) * t - c.y) < c.h / 2 - 4));
  return [...atores].filter(([n, c]) => n.startsWith(base) && !/[<>:.]/.test(n.slice(base.length)) && n !== base + a && n !== base + b && c.w && (c.forma === 'disco' || c.forma === 'bloco') && passa(c)).map(([n]) => n);
};
const comTexto = (c, t) => [...c.atores].find(([k, a]) => /^cena:\d+:o\d+$/.test(k) && semAspas(a.texto) === t)?.[1];

// lista encadeada em que uma seta passa a pular o nó do meio, e ele sai da corrente
const VAGOES = `classe Vagao { carga: texto; atras: Vagao? = nulo; seguinte: Vagao? = nulo; construtor(carga: texto) { isto.carga = carga; } }
var trem = novo Vagao("milho");
var v2 = novo Vagao("soja");
var v3 = novo Vagao("arroz");
trem.seguinte = v2;
v2.atras = trem;
v2.seguinte = v3;
v3.atras = v2;
escreva("engatado");
trem.seguinte = v3;
v3.atras = trem;
var p: Vagao? = trem;
enquanto p != nulo { escreva(p!.carga); p = p!.seguinte; }
`;
for (const { onde, tela, arranjo, cenas } of await cenasDe(VAGOES)) {
  for (const [i, c] of cenas.entries()) {
    const ps = pontas(m.quadro(arranjo, c.ev, 1, '', { tema: m.TEMAS.escuro, tela, medir, semLegenda: true }));
    confere(!ps.includes(true), `setas (${onde}): a ponta aparece inteira, passo ${i + 1}`, c.ev.frase);
    const presas = [...c.atores.keys()].filter((k) => /^cena:\d+:o\d+[<>]o\d+$/.test(k)).flatMap((k) => porTras(c.atores, k).map((n) => `${k} por trás de ${n}`));
    confere(!presas.length, `setas (${onde}): nenhuma passa por trás de outro nó, passo ${i + 1}`, presas);
  }
  const cheia = cenas.find((c) => c.ev.frase[0].includes('engatado'));
  const linhas = [...cheia.atores].filter(([k]) => /:o\d+[<>]o\d+$/.test(k)).map(([, a]) => a);
  confere(linhas.length === 4 && linhas.every((a) => a.seta + a.setaInicio === 1), `lista dupla (${onde}): a ida e a volta são duas setas`, linhas.length);
  const solto = cenas.at(3);
  const [a, b] = ['milho', 'soja'].map((t) => comTexto(cenas.find((c) => comTexto(c, 'soja')) ?? solto, t));
  confere(a && b && Math.max(Math.abs(a.x - b.x) - (a.w + b.w) / 2, Math.abs(a.y - b.y) - (a.h + b.h) / 2) > 20, `nó solto (${onde}): fica separado da corrente`, [a?.x, b?.x]);
  const fim = cenas.at(-2);
  confere(comTexto(fim, 'soja')?.apagado > 0.5 && !(comTexto(fim, 'arroz')?.apagado > 0.5), `nó que saiu (${onde}): fica apagado, e a corrente não`, [comTexto(fim, 'soja')?.apagado, comTexto(fim, 'arroz')?.apagado]);
}

// `volta` ao lado de outra ligação é a de trás: a lista vai na ordem em que o programa a monta
for (const { onde, cenas } of await cenasDe(`classe Cena { titulo: texto; volta: Cena? = nulo; vai: Cena? = nulo; construtor(titulo: texto) { isto.titulo = titulo; } }
var c1 = novo Cena("rua");
var c2 = novo Cena("praia");
c1.vai = c2;
c2.volta = c1;
var c3 = novo Cena("trem");
c2.vai = c3;
c3.volta = c2;
escreva(c1.vai!.titulo);
`)) {
  const xs = ['rua', 'praia', 'trem'].map((t) => comTexto(cenas.at(-2), t)?.[onde === 'telefone' ? 'y' : 'x']);
  confere(xs[0] < xs[1] && xs[1] < xs[2], `lista dupla (${onde}): \`volta\` aponta para trás`, xs);
}

// a chamada que volta a rodar leva os nomes dela de volta para os nós dela
for (const { onde, cenas } of await cenasDe(`classe Caixa { peso: inteiro; dentro: Caixa?; construtor(peso: inteiro, dentro: Caixa?) { isto.peso = peso; isto.dentro = dentro; }
    total(): inteiro { se isto.dentro == nulo { retorna isto.peso; } retorna isto.dentro!.total() + isto.peso; } }
var fora = novo Caixa(7, novo Caixa(4, novo Caixa(2, nulo)));
escreva(fora.total());
`)) {
  const volta = cenas.filter((c) => /recebe o resultado|terminou\. Volta/.test(c.ev.frase.join(' ')));
  const no = (c, nome) => Object.entries(Object.fromEntries(c.atores)).find(([k]) => k.endsWith(`:nome:${nome}`))?.[1];
  const certo = volta.slice(0, 2).map((c, i) => {
    const [n, alvo] = [no(c, 'isto'), comTexto(c, ['4', '7'][i]) ?? [...c.atores].find(([k, a]) => /:o\d+$/.test(k) && a.texto === ['4', '7'][i])?.[1]];
    return n && alvo ? (onde === 'telefone' ? Math.abs(n.y - alvo.y) : Math.abs(n.x - alvo.x)) : 999;
  });
  confere(certo.length === 2 && certo.every((d) => d < 40), `chamada que volta (${onde}): \`isto\` está no nó da chamada que voltou a rodar`, certo);
}

// dois nomes iguais em chamadas diferentes: só o da chamada de agora fica forte
for (const { onde, cenas } of await cenasDe(`classe Degrau { altura: inteiro; seguinte: Degrau?; construtor(altura: inteiro, seguinte: Degrau?) { isto.altura = altura; isto.seguinte = seguinte; } }
var d: Degrau? = novo Degrau(1, novo Degrau(5, novo Degrau(8, nulo)));
funcao topo(base: Degrau): inteiro {
    var d = base;
    enquanto d.seguinte != nulo { d = d.seguinte!; }
    retorna d.altura;
}
escreva(topo(d!));
escreva(d!.altura);
`)) {
  const dois = cenas.filter((c) => [...c.atores.keys()].some((k) => k.endsWith(':nome:d~1')));
  const fortes = dois.map((c) => [...c.atores].filter(([k, a]) => /:nome:d(~\d+)?$/.test(k) && a.apagado < 0.4).length);
  confere(dois.length > 2 && fortes.every((n) => n === 1), `nome repetido (${onde}): só o da chamada de agora fica forte`, fortes);
}

// a tabela de listas: o índice fica do lado do número, e a entrada mostra o dado que a chave guarda
for (const { onde, cenas } of await cenasDe(`classe Aluno { nome: texto; nota: inteiro; outro: Aluno?; construtor(nome: texto, nota: inteiro, outro: Aluno?) { isto.nome = nome; isto.nota = nota; isto.outro = outro; } }
var salas: (Aluno?)[] = vetor(3, nulo);
para cada (quem, nota) em [("Rui", 8), ("Isa", 6), ("Davi", 9), ("Lia", 7)] {
    var sala = nota % 3;
    salas[sala] = novo Aluno(quem, nota, salas[sala]);
}
salas[0]!.nota = 10;
escreva(salas[0]!.nome);
`)) {
  const comIndice = cenas.filter((c) => [...c.atores.keys()].some((k) => k.endsWith(':nome:sala')));
  const errado = comIndice.find((c) => {
    const n = [...c.atores].find(([k]) => k.endsWith(':nome:sala'))[1];
    return [...c.atores].some(([k, a]) => /:b\d+$/.test(k) && a.x - a.w / 2 < n.x);
  });
  confere(comIndice.length > 3 && !errado, `tabela de listas (${onde}): o nome do índice fica antes da casa`, [comIndice.length, errado?.ev.frase]);
  confere([...cenas.at(-2).atores.values()].some((a) => /Davi"?: 10$/.test(a.texto)), `tabela de listas (${onde}): a entrada mostra o dado que mudou`);
}

// quem saiu da roda fica do lado de fora, e a seta dele não corta a roda
for (const { onde, cenas } of await cenasDe(`classe Mesa { quem: texto; depois: Mesa? = nulo; construtor(quem: texto) { isto.quem = quem; } }
var m1 = novo Mesa("Gil");
var m2 = novo Mesa("Rosa");
var m3 = novo Mesa("Tom");
var m4 = novo Mesa("Vera");
m1.depois = m2; m2.depois = m3; m3.depois = m4; m4.depois = m1;
m3.depois = m1;
escreva(m1.depois!.quem, m4.quem);
`)) {
  const c = cenas.at(-2);
  const [g, v, ...na] = ['Gil', 'Vera', 'Rosa', 'Tom'].map((t) => comTexto(c, t));
  const roda = [g, ...na];
  const dentro = v.x > Math.min(...roda.map((a) => a.x)) && v.x < Math.max(...roda.map((a) => a.x)) && v.y > Math.min(...roda.map((a) => a.y)) && v.y < Math.max(...roda.map((a) => a.y));
  const linha = [...c.atores].filter(([k]) => /:o\d+>o\d+$/.test(k)).flatMap(([k]) => porTras(c.atores, k));
  confere(!dentro && !linha.length, `roda (${onde}): quem saiu fica do lado de fora`, [v.x, v.y, linha]);
}

// o que o programa guarda de cada vértice aparece nele, e só a ligação percorrida acende
for (const { onde, cenas } of await cenasDe(`var trilhas = { "vale": ["pico", "lago"], "pico": ["mata"], "lago": ["mata"], "mata": [] };
var horas = { "vale": 0, "pico": 99, "lago": 99, "mata": 99 };
var visto: texto[] = ["vale"];
var i = 0;
enquanto i < visto.tamanho() {
    var aqui = visto[i];
    para cada ali em trilhas[aqui] {
        se horas[ali] == 99 { horas[ali] = horas[aqui] + 1; visto.adicionar(ali); }
    }
    i += 1;
}
escreva(horas["mata"]);
`)) {
  const notas = [...cenas.at(-2).atores].filter(([k]) => /:.*\.r\d*$/.test(k)).map(([, a]) => a.texto).sort();
  confere(notas.join() === 'horas 0,horas 1,horas 1,horas 2', `grafo (${onde}): o dado de cada vértice fica escrito nele`, notas);
  const acesas = cenas.map((c) => [...c.atores].filter(([k, a]) => /^cena:\d+:[^:]+>[^:]+$/.test(k) && a.verde > 0.6).length);
  confere(Math.max(...acesas) === 1, `grafo (${onde}): só uma ligação acende por vez`, acesas);
}

// a cor que é dado do nó nunca é coberta pela marca do passo
for (const { onde, cenas } of await cenasDe(`enumeracao Tinta { Vermelha, Preta }
classe Ramo { n: inteiro; tinta: Tinta; esq: Ramo? = nulo; dir: Ramo? = nulo; construtor(n: inteiro, tinta: Tinta) { isto.n = n; isto.tinta = tinta; } }
var tronco = novo Ramo(20, Tinta.Preta);
tronco.esq = novo Ramo(11, Tinta.Vermelha);
tronco.dir = novo Ramo(35, Tinta.Vermelha);
var r: Ramo? = tronco;
enquanto r != nulo {
    se r!.n == 11 { r!.tinta = Tinta.Preta; }
    r = r!.esq;
}
escreva(tronco.n);
`)) {
  const nos = cenas.slice(5).flatMap((c) => [...c.atores].filter(([k, a]) => /^cena:\d+:o\d+$/.test(k) && /^\d+$/.test(a.texto)).map(([, a]) => [a.texto, a.cor]));
  confere(nos.length && nos.every(([, cor]) => cor), `cor do nó (${onde}): a tinta da enumeração pinta o nó em todos os passos`, nos.filter(([, cor]) => !cor).slice(0, 3));
}

// a lista que o laço percorre continua à vista enquanto roda a função chamada dentro dele
for (const { onde, cenas } of await cenasDe(`funcao dobro(n: inteiro): inteiro {
    var r = n + n;
    retorna r;
}
var soma = 0;
para cada peso em [4, 9, 6] { soma += dobro(peso); }
escreva(soma);
`)) {
  const dentro = cenas.filter((c) => c.ev.para.passo.quadros.length > 1);
  const some = dentro.filter((c) => ['4', '9', '6'].some((t) => ![...c.atores].some(([k, a]) => /^(casa|peca):/.test(k) && a.texto === t)));
  confere(dentro.length > 3 && !some.length, `lista do laço (${onde}): não some durante a chamada`, some.length);
}

// o gerador que só o laço segura: parado, ele é um cartão com o que guarda
for (const { onde, cenas } of await cenasDe(`funcao degraus(topo: inteiro): Iteravel<inteiro> {
    var pe = 1;
    enquanto pe <= topo { produzir pe; pe += 2; }
}
var alto = 0;
para cada d em degraus(5) { alto += d; }
escreva(alto);
`)) {
  const fora = cenas.filter((c) => c.ev.para.passo.quadros.length < 2 && c.ev.para.passo.daLinha?.includes('alto') && c.ev.para.passo.daLinha.includes('d'));
  confere(fora.length && fora.every((c) => [...c.atores].some(([k, a]) => k.startsWith('classe:') && a.texto === 'degraus()')), `gerador parado (${onde}): o cartão dele fica à vista`, fora.length);
}

// um dicionário que ora parece um grafo, ora não, tem um desenho só
for (const { onde, cenas } of await cenasDe(`var falta: dicionario<texto, conjunto<texto>> = { "bolo": #{"massa"}, "massa": #{"ovo"}, "ovo": conjunto([]) };
enquanto nao falta.vazio() {
    var livres = [k para cada (k, v) em falta se v.tamanho() == 0];
    para cada k em livres { falta.remover(k); }
    para cada v em falta.valores() { para cada k em livres { v.remover(k); } }
}
escreva("pronto");
`)) {
  const formas = new Map();
  for (const c of cenas) for (const d of c.ev.para.passo.desenhos) if (d.nomes.includes('falta')) formas.set(d.forma, (formas.get(d.forma) ?? 0) + 1);
  confere(formas.size === 1, `uma leitura só (${onde}): o dicionário não vai e volta entre pares e grafo`, [...formas]);
}

// uma árvore de muitos andares cresce para o lado na tela larga, com o primeiro filho em cima
{
  const { cenas } = (await cenasDe(`classe Galho { n: inteiro; esq: Galho? = nulo; dir: Galho? = nulo; construtor(n: inteiro) { isto.n = n; } }
funcao planta(g: Galho?, n: inteiro): Galho {
    se g == nulo { retorna novo Galho(n); }
    se n < g!.n { g!.esq = planta(g!.esq, n); } senao { g!.dir = planta(g!.dir, n); }
    retorna g!;
}
var pe: Galho? = nulo;
var mudas = [50, 40, 60, 30, 25, 20, 15, 10];
para cada n em mudas { pe = planta(pe, n); }
escreva(pe!.n);
`)).find((x) => x.onde === 'computador');
  const [raiz, menor, maior, fundo] = ['50', '40', '60', '10'].map((t) => comTexto(cenas.at(-2), t));
  confere(raiz.x < menor.x && Math.abs(menor.x - maior.x) < 1 && menor.y < maior.y && fundo.x > menor.x + 200, 'árvore funda no computador: a raiz à esquerda e os andares para o lado', [raiz.x, menor.x, maior.x, fundo.x]);
}

// a tabela escrita linha por linha fica na cena enquanto cresce
for (const { onde, cenas } of await cenasDe(`para i de 1 ate 4 {
    var linha = "";
    para j de 1 ate 3 { linha += "{:>4}".formatar(i * j); }
    escreva(linha);
}
`)) {
  const c = cenas.find((x) => x.ev.para.saida.split('\n').length === 3 && !x.ev.para.fim);
  const ls = c && [...c.atores].filter(([k]) => /^saida:\d+$/.test(k)).map(([, a]) => a.texto);
  confere(ls?.join('|') === '   1   2   3|   2   4   6', `saída que cresce (${onde}): as linhas já escritas ficam à vista`, ls);
  const noFim = [...cenas.at(-1).atores].filter(([k, a]) => k.startsWith('saida:') && a.texto === '   4   8  12').length;
  confere(noFim === 1, `saída que cresce (${onde}): no fim ela aparece uma vez só`, noFim);
}

// o vetor em que a árvore de um heap mora não some no telefone
{
  const { cenas } = (await cenasDe(`funcao afunda(v: inteiro[], k: inteiro, n: inteiro) {
    var i = k;
    enquanto 2 * i + 1 < n {
        var f = 2 * i + 1;
        se f + 1 < n e v[f + 1] > v[f] { f += 1; }
        se v[i] >= v[f] { sustar; }
        v[i], v[f] = v[f], v[i];
        i = f;
    }
}
var fila = [12, 45, 7, 88, 31, 60, 23, 5];
para k de 3 ate 0 passo -1 { afunda(fila, k, 8); }
escreva(fila);
`)).find((x) => x.onde === 'telefone');
  const comArvore = cenas.filter((c) => c.ev.para.passo.desenhos.some((d) => d.cena));
  const sem = comArvore.filter((c) => [...c.atores].filter(([k]) => /^(casa|peca):\d+:/.test(k)).length < 8);
  confere(comArvore.length && !sem.length, 'heap no telefone: o vetor fica junto da árvore', [comArvore.length, sem.length]);
}

// as duas metades de uma recursão ficam cada uma no lugar dela, em todas as chamadas
for (const { onde, cenas } of await cenasDe(`funcao junta(xs: inteiro[]): inteiro[] {
    se xs.tamanho() < 2 { retorna xs; }
    var m = xs.tamanho() / 2;
    var a = junta(xs.fatiar(0, m));
    var b = junta(xs.fatiar(m, xs.tamanho()));
    var r: inteiro[] = [];
    enquanto nao a.vazio() e nao b.vazio() {
        se a[0] <= b[0] { r.adicionar(a.remover(0)); } senao { r.adicionar(b.remover(0)); }
    }
    retorna r + a + b;
}
escreva(junta([31, 8, 54, 12]));
`)) {
  const lados = cenas.flatMap((c) => {
    const [a, b] = ['a', 'b'].map((n) => c.ev.para.passo.desenhos.find((d) => !d.espera && d.nomes.length === 1 && d.nomes[0] === n)).map((d) => d && c.atores.get(`bloco:${d.id}`));
    return a && b ? [`${Math.sign(Math.round(a.x - b.x))} ${Math.sign(Math.round(a.y - b.y))}`] : [];
  });
  confere(lados.length > 10 && new Set(lados).size === 1, `metades (${onde}): cada uma no lugar dela em todas as chamadas`, [...new Set(lados)]);
}

// a seta sai da casa quase embaixo de um corredor: com um cartão no meio, ela dá a volta
for (const sai of [39.3, 40, 40.4]) {
  const cartao = ([x, y, w, h]) => ({ x, y, w, h });
  const [de, ate, ...noMeio] = [[96, -437, 692, 453], [431, 604, 213, 96], [335, 15, 689, 283], [335, 318, 367, 156], [-298, 634, 620, 156], [-273, -11, 427, 232], [-112, 356, 427, 232]].map(cartao);
  const n = m.atras(m.pelosVaos(de, ate, noMeio, [], sai), noMeio, -2);
  confere(n < 1, `setas: a que sai de ${sai} não passa por dentro do cartão`, n);
}

// o mesmo nome em dois laços: o índice aponta só para o vetor que a volta de agora percorre
for (const { onde, cenas } of await cenasDe(`var copos = [4, 1, 7];
var pratos = [2, 9];
var mesa: inteiro[] = [];
var i = 0;
enquanto i < tamanho(copos) { mesa.adicionar(copos[i]); i += 1; }
para i em 0..tamanho(mesa) { escreva(mesa[i]); }
para (i = 0; i < tamanho(pratos); i += 1) { escreva(pratos[i]); }
`)) {
  const donos = (c) => {
    const p = c.ev.para.passo;
    return p.desenhos.filter((d) => c.atores.has(`indice:${d.id}:i`) && c.atores.get(`indice:${d.id}:i`).alfa > 0.3).flatMap((d) => d.nomes).join();
  };
  const na = (l) => [...new Set(cenas.filter((c) => c.ev.linha === l && c.ev.tipo === 'escreve').map(donos))].join('|');
  confere(na(6) === 'mesa' && na(7) === 'pratos', `índice (${onde}): o mesmo nome em outro laço aponta só para o vetor dele`, [na(6), na(7)]);
}

// no telefone, vetores do mesmo índice com casas de larguras diferentes ficam lado a lado, linha com linha
for (const { onde, cenas } of await cenasDe(`var pecas = ["parafuso", "porca", "arruela", "rebite", "chaveta", "mola"];
var estoque = [12, 0, 7, 3, 9, 1];
var pedir = [falso, falso, falso, falso, falso, falso];
para k em 0..tamanho(pecas) {
    se estoque[k] < 5 { pedir[k] = verdadeiro; escreva(pecas[k]); }
}
`)) {
  const c = cenas.at(-3);
  const deles = c.ev.para.passo.desenhos.map((d) => [...c.atores].filter(([k, a]) => k.startsWith(`peca:${d.id}:`) && a.alfa > 0.3).map(([, a]) => a));
  const eixo = onde === 'telefone' ? 'y' : 'x';
  const alinhadas = deles.length === 3 && deles.every((xs) => xs.length === 6 && xs.every((a, i) => perto(a[eixo], deles[0][i][eixo])));
  confere(alinhadas, `paralelos (${onde}): as casas da mesma posição ficam alinhadas`, deles.map((xs) => xs.map((a) => [Math.round(a.x), Math.round(a.y)])));
}

// no heap que vem sem o vetor, cada nó diz a posição dele, e o par comparado acende
for (const { onde, tela, arranjo, cenas } of await cenasDe(`var pesos = [30, 12, 25, 40, 8, 19, 33];
funcao desce(v: inteiro[], n: inteiro, k: inteiro) {
    var dono = k;
    enquanto 2 * dono + 1 < n {
        var menor = 2 * dono + 1;
        se menor + 1 < n e v[menor + 1] < v[menor] { menor += 1; }
        se v[dono] <= v[menor] { retorna; }
        var guarda = v[dono];
        v[dono] = v[menor];
        v[menor] = guarda;
        dono = menor;
    }
}
para k de 2 ate 0 passo -1 { desce(pesos, 7, k); }
escreva(pesos);
`)) {
  const c = cenas.filter((x) => x.ev.tipo === 'compara' && x.ev.usa?.length === 2)[1];
  const nos = [...c.atores].filter(([k, a]) => a.forma === 'disco' && k.startsWith('cena:'));
  const numeros = [...c.atores].filter(([k, a]) => k.startsWith('num:') && a.alfa > 0.3);
  confere(nos.length === 7 && numeros.length === 7, `posições do heap (${onde}): cada casa diz a posição uma vez`, [nos.length, numeros.map(([k]) => k)]);
  const bola = (x) => m.quadro(arranjo, c.ev, x, '', { tema: m.TEMAS.escuro, tela, medir, semLegenda: true }).filter((t) => t.o === 'cir' && t.c === m.TEMAS.escuro.tinta).length;
  confere(bola(0.3) === 2, `posições do heap (${onde}): os dois que a linha compara acendem`, bola(0.3));
}

// objeto que aponta para si mesmo, e setas em pé que não riscam os nomes
for (const { onde, cenas } of await cenasDe(`classe Barco { nome: texto; carga: inteiro = 0; segue: Barco? = nulo; construtor(nome: texto) { isto.nome = nome; } }
var garca = novo Barco("Garca");
var pinta = novo Barco("Pinta");
var norte = novo Barco("Norte");
garca.segue = pinta;
pinta.segue = pinta;
norte.segue = garca;
var frota = [garca, pinta, norte];
para cada b em frota { b.carga += 5; }
escreva(pinta.carga);
`)) {
  const c = cenas.at(-3);
  const dono = (n) => c.ev.para.passo.globais.find((v) => v.nome === n)?.valor.ref;
  const volta = c.atores.get(`liga:${dono('pinta')}:segue`)?.pontos ?? [];
  const cartao = c.atores.get(`no:${dono('pinta')}`);
  confere(cartao && volta.some(([x, y]) => Math.abs(x - cartao.x) > cartao.w / 2 + 15 || Math.abs(y - cartao.y) > cartao.h / 2 + 15), `setas (${onde}): quem aponta para si mesmo tem a volta por fora do cartão`, volta);
  const nomes = [...c.atores].filter(([k, a]) => k.startsWith('nome:') && a.alfa > 0.3).map(([k, a]) => {
    const w = a.texto.length * a.tam * 0.6;
    const x0 = a.x - (a.anc === 'c' ? w / 2 : a.anc === 'd' ? w : 0);
    return { k, x0, x1: x0 + w, y0: a.y - a.tam * 0.35, y1: a.y + a.tam * 0.35 };
  });
  const riscados = [...c.atores].filter(([k]) => k.startsWith('liga:')).flatMap(([k, a]) => nomes.filter((n) => a.pontos.slice(1).some((q, i) => Array.from({ length: 20 }, (_, j) => a.pontos[i].map((v, e) => v + ((q[e] - v) * j) / 19)).some(([x, y]) => x > n.x0 && x < n.x1 && y > n.y0 && y < n.y1))).map((n) => `${k} em ${n.k}`));
  confere(!riscados.length, `setas (${onde}): nenhuma passa por cima de um nome`, riscados);
}

// dois objetos da mesma classe: o campo solto diz de quem é
for (const { onde, cenas } of await cenasDe(`classe Elo { cor: texto; preso: Elo?; construtor(cor: texto, preso: Elo?) { isto.cor = cor; isto.preso = preso; } }
classe Corrente { ponta: Elo? = nulo; elos: inteiro = 0; prende(cor: texto) { isto.ponta = novo Elo(cor, isto.ponta); isto.elos += 1; } }
var ouro = novo Corrente();
var prata = novo Corrente();
ouro.prende("sol");
prata.prende("lua");
prata.prende("gelo");
escreva(ouro.elos, prata.elos);
`)) {
  const rotulos = new Set(cenas.flatMap((c) => [...c.atores].filter(([k]) => k === 'nome:isto.elos').map(([, a]) => a.texto)));
  confere(rotulos.has('ouro.elos') && rotulos.has('prata.elos') && !rotulos.has('isto.elos'), `dono do campo (${onde}): com dois objetos da classe, o nome diz de qual é`, [...rotulos]);
}

// uma lista comprida que cresce mostra o fim, também nas linhas que não mexem nela
for (const { onde, cenas } of await cenasDe(`var visitas: texto[] = [];
var dia = 0;
enquanto dia < 60 {
    visitas.adicionar("dia " + texto(dia * 7));
    dia += 1;
}
escreva(tamanho(visitas));
`)) {
  const depois = cenas.filter((c) => c.ev.linha === 5).slice(-3);
  const ultima = depois.map((c) => [...c.atores].some(([k, a]) => k.startsWith('peca:') && a.alfa > 0.3 && semAspas(a.texto) === `dia ${(c.ev.para.passo.globais.find((v) => v.nome === 'dia').valor.texto - 1) * 7}`));
  confere(ultima.every(Boolean), `lista comprida (${onde}): a janela continua no fim, onde o programa mexeu`, ultima);
}

// ----- a cena e a frase só dizem o que é verdade naquele momento -----
const frasesDe = (cenas) => cenas.map((c) => c.ev.frase.join(' '));
const titulos = (c) => [...c.atores].filter(([k]) => /^bloco:/.test(k)).map(([, a]) => a.texto).sort();

// dois campos trocam de vetor: o nome vai com o campo, e a variável da função fica até a função acabar
for (const { onde, cenas } of await cenasDe(`classe Mesa {
    fora: inteiro[] = [4, 6];
    dentro: inteiro[] = [];
    virar() {
        var mao = isto.fora;
        isto.fora = isto.dentro;
        isto.dentro = mao;
    }
}
var mesa = novo Mesa();
mesa.virar();
mesa.dentro.adicionar(9);
`)) {
  const da = (c, texto) => [...c.atores].filter(([k, a]) => /^peca:/.test(k) && a.texto === texto).map(([k]) => c.atores.get(`bloco:${k.split(':')[1]}`)?.texto)[0];
  const ultima = cenas.find((c) => c.ev.linha === 7);
  confere(da(cenas.at(-2), '9') === 'mesa.dentro' && da(cenas.at(-2), '4') === 'mesa.dentro', `nomes trocados (${onde}): o 4 e o 9 estão em mesa.dentro`, titulos(cenas.at(-2)));
  confere(/mesa\.dentro/.test(da(ultima, '4')) && /mao/.test(da(ultima, '4')), `nomes trocados (${onde}): na última linha, o vetor ainda é também o da variável mao`, titulos(ultima));
}

// o construtor que soma num laço roda linha por linha, e o campo que já nasce com zero não "começa" outra vez
for (const { onde, cenas } of await cenasDe(`classe Sacola {
    peso: inteiro = 0;
    maior: inteiro = 0;
    construtor(itens: inteiro[]) {
        para cada x em itens {
            isto.peso += x;
            se x > isto.maior { isto.maior = x; }
        }
    }
}
var s = novo Sacola([3, 8]);
escreva(s.peso, s.maior);
`)) {
  const fs = frasesDe(cenas);
  confere(fs.some((f) => f.includes('3 mais 8 dá 11')), `construtor com laço (${onde}): a soma de cada volta aparece`, fs);
  confere(fs.some((f) => f.includes('maior era 0 e agora é 3')) && !fs.some((f) => /maior começa/.test(f)), `construtor com laço (${onde}): maior era 0`, fs);
  confere(fs.some((f) => /O objeto Sacola.* está pronto/.test(f)), `construtor com laço (${onde}): diz quando o objeto fica pronto`, fs);
}

// quem liga dois objetos se chama pelos dois; o que é preenchido depois não dá nome a ninguém
for (const { onde, cenas } of await cenasDe(`classe Porto { nome: texto; construtor(nome: texto) { isto.nome = nome; } }
classe Piloto { nome: texto; construtor(nome: texto) { isto.nome = nome; } }
classe Rota {
    de_: Porto;
    ate_: Porto;
    milhas: inteiro;
    piloto: Piloto? = nulo;
    construtor(a: Porto, b: Porto, milhas: inteiro) { isto.de_ = a; isto.ate_ = b; isto.milhas = milhas; }
}
var rio = novo Porto("Rio");
var ita = novo Porto("Ita");
var rotas = [novo Rota(rio, ita, 7), novo Rota(ita, rio, 9)];
para cada r em rotas { escreva(r.milhas); }
rotas[0].piloto = novo Piloto("Nina");
var primeira = rotas[0];
escreva(primeira.milhas);
`)) {
  const fs = frasesDe(cenas);
  confere(fs.some((f) => f.startsWith('r aponta para Rota Rio - Ita: 7')), `ligação (${onde}): a rota se chama pelos dois portos`, fs);
  confere(fs.some((f) => f.startsWith('primeira aponta para Rota Rio - Ita: 7')), `ligação (${onde}): com o piloto, o nome da rota é o mesmo`, fs);
  confere(!fs.some((f) => /nulo["”: -]/.test(f)), `ligação (${onde}): nulo não entra no nome`, fs);
}

// o campo que recebe o objeto na mesma linha é dito na frase
for (const { onde, cenas } of await cenasDe(`classe Vagao { carga: inteiro; atras: Vagao? = nulo; construtor(carga: inteiro) { isto.carga = carga; } }
var trem = novo Vagao(5);
trem.atras = novo Vagao(6);
escreva(trem.carga);
`)) {
  const fs = frasesDe(cenas);
  confere(fs.some((f) => f.includes('trem.atras aponta para ele')), `objeto novo (${onde}): diz qual campo aponta para ele`, fs);
}

// um número que muda não faz parte do nome de quem tem um número fixo, e o cartão diz quem está na tabela
for (const { onde, cenas } of await cenasDe(`classe Aluno { nome: texto; idade: inteiro; construtor(nome: texto, idade: inteiro) { isto.nome = nome; isto.idade = idade; } }
classe Armario { numero: inteiro; usos: inteiro = 0; dono: Aluno? = nulo; construtor(numero: inteiro) { isto.numero = numero; } }
funcao guardar(turma: Aluno[], armarios: Armario[]) {
    para i em 0..2 {
        armarios[i].dono = turma[i];
        armarios[i].usos += 1;
    }
}
guardar([novo Aluno("Ravi", 12), novo Aluno("Lena", 13)], [novo Armario(31), novo Armario(32)]);
escreva("fim");
`)) {
  const fs = frasesDe(cenas);
  confere(!fs.some((f) => /\b31, [01]\b/.test(f)), `número fixo (${onde}): o armário é o 31, com qualquer uso`, fs);
  const ultima = cenas.filter((c) => c.ev.linha === 6).at(-1);
  confere([...ultima.atores.values()].some((a) => a.texto === '"Lena"'), `número fixo (${onde}): dá para ver quem é o dono`);
}

// dois vetores trocados nas mesmas posições contam uma troca
for (const { onde, cenas } of await cenasDe(`var idades = [30, 12, 21];
var gente = ["Ivo", "Lia", "Noa"];
para i de 0 ate 1 {
    para j de 0 ate 1 - i {
        se idades[j] > idades[j + 1] {
            idades[j], idades[j + 1] = idades[j + 1], idades[j];
            gente[j], gente[j + 1] = gente[j + 1], gente[j];
        }
    }
}
escreva(gente);
`)) confere(frasesDe(cenas).at(-1).includes('2 trocas'), `trocas juntas (${onde}): são duas, e não quatro`, frasesDe(cenas).at(-1));

// o heap vazio tem um aviso só, e o texto aparece sem as barras de quem o escreveu
for (const { onde, cenas } of await cenasDe(`importar { FilaDePrioridade } de estruturas;
var fila = novo FilaDePrioridade<texto>();
fila.enfileirar("dia", 1);
var saiu = fila.desenfileirar();
var frase = "um \\"bom\\" " + saiu;
escreva(frase);
`)) {
  for (const c of [cenas[0], cenas.at(-2)]) {
    const avisos = [...c.atores.values()].filter((a) => /vazio\)$/.test(a.texto ?? '')).map((a) => a.texto);
    confere(avisos.length === 1, `heap vazio (${onde}): um aviso só`, avisos);
  }
  const textos = [...cenas.flatMap((c) => [...c.atores.values()].map((a) => a.texto ?? '')), ...frasesDe(cenas)];
  confere(!textos.some((t) => t.includes('\\"')) && textos.some((t) => t.includes('"um "bom" dia"')), `aspas dentro do texto (${onde}): sem as barras`, textos.filter((t) => t.includes('bom')).slice(0, 3));
}

// o último de uma corrente que não tem o campo não aponta para nulo
for (const { onde, cenas } of await cenasDe(`interface Som { toca(): inteiro; }
classe Nota implementa Som { toca(): inteiro { retorna 2; } }
classe Eco implementa Som { base: Som; construtor(base: Som) { isto.base = base; } toca(): inteiro { retorna isto.base.toca() + 1; } }
var som: Som = novo Nota();
som = novo Eco(som);
som = novo Eco(som);
escreva(som.toca());
`)) confere(!cenas.some((c) => [...c.atores.values()].some((a) => a.texto === 'nulo')), `corrente (${onde}): a Nota não tem seta para nulo`);

// funções que se chamam em roda: no telefone, um quadro diz quem espera e com quais valores
{
  const [, tel] = await cenasDe(`classe Frase {
    letras: texto;
    vez: inteiro = 0;
    construtor(letras: texto) { isto.letras = letras; }
    grupo(): inteiro {
        var soma = isto.item();
        enquanto isto.vez < tamanho(isto.letras) e isto.letras[isto.vez] != \`]\` {
            var mais = isto.item();
            soma += mais;
        }
        retorna soma;
    }
    item(): inteiro {
        var c = isto.letras[isto.vez];
        isto.vez += 1;
        se c == \`[\` {
            var dentro = isto.grupo();
            isto.vez += 1;
            retorna dentro;
        }
        retorna 1;
    }
}
escreva(novo Frase("a[bc]").grupo());
`);
  const textos = tel.cenas.map((c) => [...c.atores].filter(([k]) => /^(titulo|texto):pilha:/.test(k)).map(([, a]) => a.texto));
  confere(textos.some((t) => t.includes('Frase.grupo()') && t.includes('soma = 1') && t.includes('item()')), 'chamadas em roda (telefone): quem espera diz o que já tem', textos.slice(10, 14));
  // a conta que espera fica do lado do nome da chamada, e nunca em cima dele
  const porCima = tel.cenas.flatMap((c) => [...c.atores].filter(([k]) => k.startsWith('titulo:pilha:')).flatMap(([k, a]) => {
    const t = c.atores.get(k.replace('titulo', 'texto'));
    return t && a.x + a.texto.length * a.tam * 0.6 > t.x - t.texto.length * t.tam * 0.6 ? [[a.texto, t.texto]] : [];
  }));
  confere(!porCima.length, 'chamadas em roda (telefone): nada em cima do nome da chamada', porCima.slice(0, 2));
}

// a posição tem uma conta, e o valor tem outra
for (const { onde, cenas } of await cenasDe(`var resto = [0, 0, 0, 0];
var x = 5;
para j de 0 ate 2 {
    resto[j + 1] = x;
}
var a = [1, 2];
var b = [7, 8, 9];
a = a + b[1:];
escreva(a);
`)) {
  const fs = frasesDe(cenas);
  confere(!fs.some((f) => /mais 1 dá/.test(f) && /resto/.test(f)), `conta da posição (${onde}): não passa pela conta do valor`, fs);
  confere(fs.some((f) => f.includes('1, 2, 8 e 9')), `pedaço de vetor (${onde}): a frase diz os valores`, fs);
}

// ----- a forma dos dados, escrita de um jeito que o catálogo não tem -----
const chavesDe = (c, re) => [...c.atores].filter(([k]) => re.test(k));

// a recursão que se divide mostra as chamadas nas duas telas, com o nome que guarda cada resposta
for (const { onde, cenas } of await cenasDe(`var pesos = [3, 1, 2];
funcao leva(k: inteiro, livre: inteiro): inteiro {
    se k == tamanho(pesos) { retorna 0; }
    var fica = leva(k + 1, livre);
    se pesos[k] > livre { retorna fica; }
    var entra = pesos[k] + leva(k + 1, livre - pesos[k]);
    retorna maximo(fica, entra);
}
escreva(leva(0, 4));
`)) {
  const meio = cenas.slice(8, -4);
  const com = meio.filter((c) => chavesDe(c, /^chamada:\d+$/).length > 1).length;
  confere(com > meio.length * 0.9, `chamadas (${onde}): a árvore está à vista durante a execução`, [com, meio.length]);
  const galhos = new Set(meio.flatMap((c) => chavesDe(c, /^galho:chamada/).map(([, a]) => a.texto)));
  confere(galhos.has('fica') && galhos.has('entra'), `chamadas (${onde}): cada galho diz que resposta ele dá`, [...galhos]);
}

// irmãs que recebem a mesma coisa: o nó diz também qual volta do laço chamou
for (const { onde, cenas } of await cenasDe(`var usado = [falso, falso, falso];
funcao conta(quem: texto): inteiro {
    var n = 0;
    var livres = 0;
    para vaga em 0..3 {
        se nao usado[vaga] {
            livres += 1;
            usado[vaga] = verdadeiro;
            n += conta(se quem == "A" { "B" } senao { "A" });
            usado[vaga] = falso;
        }
    }
    retorna se livres == 0 { 1 } senao { n };
}
escreva(conta("A"));
`)) {
  const nos = new Set(cenas.flatMap((c) => chavesDe(c, /^chamada:\d+$/).map(([, a]) => a.texto)));
  confere(['0, "B"', '1, "B"', '2, "B"'].every((x) => nos.has(x)), `chamadas (${onde}): a volta do laço está escrita no nó`, [...nos]);
}

// `v[lugar(i, j)]`: a casa usada fica com o par dela embaixo
for (const { onde, cenas } of await cenasDe(`var gols = [0, 0, 0, 0, 0, 0];
funcao lugar(a: inteiro, b: inteiro): inteiro { retorna a * 3 + b; }
gols[lugar(1, 2)] = 4;
gols[lugar(0, 1)] = 7;
escreva(gols);
`)) {
  const pares = chavesDe(cenas.at(-2), /^indice:.*:\d+,\d+$/).map(([k]) => k.split(':').at(-1)).sort();
  confere(pares.join(' ') === '0,1 1,2', `par de índices (${onde}): escrito embaixo da casa`, pares);
}

// a posição que ainda vai ser usada, e a que mora num objeto, ficam na borda do mapa
for (const { onde, cenas } of await cenasDe(`classe Barco { y: inteiro; x: inteiro; construtor(y: inteiro, x: inteiro) { isto.y = y; isto.x = x; } }
var mar = ["~~#", "~#~", "~~~"];
var b = novo Barco(2, 0);
funcao livre(ly: inteiro, lx: inteiro): logico { retorna mar[ly][lx] == \`~\`; }
var ny = b.y;
var nx = b.x + 1;
se livre(ny, nx) { b.x = nx; }
escreva(mar[b.y][b.x]);
`)) {
  const nomes = new Set(cenas.flatMap((c) => chavesDe(c, /^indice:\d+:[01]:/).map(([k]) => k.split(':').at(-1))));
  confere(['ny', 'nx', 'ly', 'lx'].every((n) => nomes.has(n)), `mapa (${onde}): os pares que levam aos índices apontam a borda`, [...nomes]);
}

// dois grafos parecidos: só acende o que a função recebeu
for (const { onde, cenas } of await cenasDe(`var ruas = {"a": ["b"], "b": ["a", "c"], "c": ["b"]};
var rios = {"a": ["c"], "c": ["a", "b"], "b": ["c"]};
funcao soma(liga: dicionario<texto, texto[]>, de_: texto): inteiro {
    var n = 0;
    para cada viz em liga[de_] { n += tamanho(liga[viz]); }
    retorna n;
}
escreva(soma(ruas, "b"));
escreva(soma(rios, "c"));
`)) {
  const deles = cenas.map((c) => new Set(chavesDe(c, /^(vertice|cena):\d+:/).filter(([k, a]) => k.startsWith('vertice:') || a.verde > 0.6).map(([k]) => k.split(':')[1])).size);
  confere(Math.max(...deles) <= 1, `dois grafos (${onde}): só um deles acende por vez`, deles);
}

// um nome comprido embaixo de cada vértice vai uma vez só para a legenda
for (const { onde, cenas } of await cenasDe(`var vizinhos = [[1, 2], [0, 2], [0, 1, 3], [2]];
var distanciaAte = [99, 99, 99, 99];
distanciaAte[0] = 0;
var fila = [0];
enquanto tamanho(fila) > 0 {
    var v = fila.removerPrimeiro();
    para cada w em vizinhos[v] {
        se distanciaAte[w] == 99 { distanciaAte[w] = distanciaAte[v] + 1; fila.adicionar(w); }
    }
}
escreva(distanciaAte);
`)) {
  const c = cenas.at(-3);
  const notas = chavesDe(c, /^cena:\d+:.*\.r\d*$/).map(([, a]) => a.texto);
  const legenda = chavesDe(c, /^legenda:/).map(([, a]) => a.texto);
  confere(notas.length === 4 && notas.every((t) => /^\d+$/.test(t)) && legenda.includes('embaixo: distanciaAte'), `nota comprida (${onde}): o valor embaixo e o nome na legenda`, [notas, legenda]);
}

// a peça que falta aparece ligada por uma linha tracejada
for (const { onde, cenas } of await cenasDe(`classe Galho { n: inteiro; a: Galho?; b: Galho?; construtor(n: inteiro, a: Galho?, b: Galho?) { isto.n = n; isto.a = a; isto.b = b; } }
funcao planta(de_: inteiro, fim: inteiro): Galho? {
    se de_ > fim { retorna nulo; }
    var m = (de_ + fim) / 2;
    retorna novo Galho(m, planta(de_, m - 1), planta(m + 1, fim));
}
var g = planta(1, 5);
escreva(g!.n);
`)) {
  const quantos = cenas.map((c) => chavesDe(c, /^cena:\d+:o\d+$/).length);
  const primeiro = quantos.findIndex((n) => n > 0);
  confere(primeiro >= 0 && primeiro < cenas.length / 2 && quantos.at(-2) === 5, `em construção (${onde}): os pedaços aparecem enquanto a árvore cresce`, quantos);
}

// ----- tamanho, janela e lugar -----
/** Em que ponto da tela está o ator, de 0 a 1. */
const pontoDe = (c, tela, a) => { const v = m.vistaDe(tela); const z = Math.min(v.w / c.camera.w, v.h / c.camera.h); return [0.5 + ((a.x - c.camera.x) * z) / v.w, 0.5 + ((a.y - c.camera.y) * z) / v.h, z]; };
const acharNome = (c, texto) => [...c.atores].find(([k, a]) => /^(bloco|recolhida):/.test(k) && a.texto === texto)?.[1];

// duas variáveis que se revezam: o lugar é de cada nome, e não do vetor que ele tem na mão
for (const { onde, tela, cenas } of await cenasDe(`var linha = [1, 0, 1, 1, 0];
var proxima: inteiro[] = [];
para volta em 0..3 {
    proxima = [0, 0, 0, 0, 0];
    para i em 0..4 { proxima[i] = (linha[i] + linha[i + 1]) % 2; }
    linha = proxima;
}
escreva(linha);
`)) {
  const lugares = ['linha', 'proxima'].map((n) => cenas.filter((c) => !c.ev.para.fim).flatMap((c) => { const a = acharNome(c, n); return a ? [pontoDe(c, tela, a)] : []; }));
  const andou = lugares.map((ps) => Math.max(0, ...ps.map((p) => Math.max(Math.abs(p[0] - ps[0][0]), Math.abs(p[1] - ps[0][1])))));
  confere(lugares.every((x) => x.length > 5) && andou.every((n) => n < 0.22), `variáveis que se revezam (${onde}): cada nome fica no lugar dele`, andou);
}

// vetores lidos na mesma linha, casa a casa, ficam um embaixo do outro
for (const { onde, cenas } of await cenasDe(`funcao junta(esq: inteiro[], dir: inteiro[]): inteiro[] {
    var pronto: inteiro[] = [];
    var i = 0;
    var j = 0;
    enquanto i < tamanho(esq) e j < tamanho(dir) {
        se esq[i] <= dir[j] { pronto.adicionar(esq[i]); i++; } senao { pronto.adicionar(dir[j]); j++; }
    }
    enquanto i < tamanho(esq) { pronto.adicionar(esq[i]); i++; }
    enquanto j < tamanho(dir) { pronto.adicionar(dir[j]); j++; }
    retorna pronto;
}
var filaA = [150, 162, 171, 180];
var filaB = [148, 165, 168, 190];
escreva(junta(filaA, filaB));
`)) {
  const c = cenas.filter((x) => x.ev.para.passo.quadros.length > 1).at(-4);
  const [a, b, d] = ['esq e filaA', 'dir e filaB', 'pronto'].map((n) => acharNome(c, n));
  confere(a && b && d && Math.abs(a.x - b.x) < 9 && Math.abs(b.x - d.x) < 9 && new Set([a, b, d].map((x) => Math.round(x.y))).size === 3, `vetores comparados (${onde}): ficam empilhados`, [a, b, d].map((x) => x && [x.texto, x.x, x.y]));
}

// na fila de prioridade, a tupla de dentro também abre, e o número que decide está à vista
for (const { onde, cenas } of await cenasDe(`importar { FilaDePrioridade } de estruturas;
var obras = novo FilaDePrioridade<(texto, texto, inteiro)>();
obras.enfileirar(("Cais", "Largo", 6), 6.0);
obras.enfileirar(("Largo", "Horto", 2), 2.0);
obras.enfileirar(("Cais", "Horto", 9), 9.0);
enquanto nao obras.vazio() { escreva(obras.desenfileirar()); }
`)) {
  const textos = cenas.flatMap((c) => [...c.atores.values()].map((a) => a.texto ?? ''));
  confere(!textos.some((t) => t.includes('(…')) && textos.some((t) => t === '2: Largo, Horto, 2'), `fila de prioridade (${onde}): a tupla de dentro aparece aberta`, [...new Set(textos.filter((t) => t.includes('Horto')))].slice(0, 4));
}

// um caminho cortado guarda o começo e o fim, e uma tupla cortada guarda os números
confere(m.cortar('["Porto", "Centro", "Lapa", "Horto"]', 24) === '["Porto", …, "Horto"]', 'corte: o fim do caminho fica', m.cortar('["Porto", "Centro", "Lapa", "Horto"]', 24));
confere(/^\("b.*…", 5, 25\)$/.test(m.cortar('("biblioteca", 5, 25)', 17)), 'corte: a tupla perde letras do nome, e não os números', m.cortar('("biblioteca", 5, 25)', 17));

// no fim, o resultado que está num vetor continua à vista, junto com a saída
for (const { onde, tela, cenas } of await cenasDe(`var medidas = [12, 7, 30, 18];
var passou: inteiro[] = [];
para cada x em medidas { se x > 10 { passou.adicionar(x); } }
escreva("passaram", tamanho(passou));
`)) {
  const [antes, fim] = [cenas.at(-2), cenas.at(-1)];
  const [a, b] = [acharNome(antes, 'passou'), acharNome(fim, 'passou')];
  confere(a && b && fim.atores.has('saida'), `fim (${onde}): o resultado e a saída estão na última cena`, [!!a, !!b, fim.atores.has('saida')]);
  const [p, q] = [a && pontoDe(antes, tela, a), b && pontoDe(fim, tela, b)];
  confere(p && q && q[2] > p[2] * 0.75, `fim (${onde}): a cena não encolhe para a saída caber`, [p, q]);
}

// o valor do vértice não fica em cima da ligação que sai dele por baixo, nem tapa a ponta de uma seta
for (const { onde, cenas } of await cenasDe(`var pontes = [(0, 1, 5), (1, 2, 7), (2, 3, 4)];
var gasto = [0, 90, 90, 90];
para cada (sai, chega, w) em pontes {
    se gasto[sai] + w < gasto[chega] { gasto[chega] = gasto[sai] + w; }
}
escreva(gasto);
`)) {
  const c = cenas.at(-3);
  const linhas = [...c.atores.values()].filter((a) => a.forma === 'aresta' && a.pontos?.length);
  const notas = [...c.atores].filter(([k, a]) => /^cena:.*\.r\d*$/.test(k) && a.texto);
  const caixa = (a) => { const w = a.texto.length * a.tam * 0.6; const x = a.anc === 'e' ? a.x : a.anc === 'd' ? a.x - w : a.x - w / 2; return [x, x + w, a.y - a.tam * 0.4, a.y + a.tam * 0.4]; };
  const tapadas = notas.filter(([, a]) => { const [x0, x1, y0, y1] = caixa(a); return linhas.some((l) => l.pontos.slice(1).some((q, i) => Array.from({ length: 21 }, (_, k) => [l.pontos[i][0] + ((q[0] - l.pontos[i][0]) * k) / 20, l.pontos[i][1] + ((q[1] - l.pontos[i][1]) * k) / 20]).some(([x, y]) => x > x0 && x < x1 && y > y0 && y < y1))); });
  confere(notas.length >= 4 && !tapadas.length, `valor do vértice (${onde}): fora da linha da ligação`, tapadas.map(([k, a]) => [k, a.texto]));
}

// uma lista de palavras que se renova não vira um quadro de letras, e a letra dela não encolhe na vaga de outra
for (const { onde, tela, cenas } of await cenasDe(`var fila = [["mesa"]];
var palavras = ["meta", "mata", "pata"];
var achado: texto[] = [];
para cada p em palavras {
    var rota = fila.remover(0);
    var maior = rota.copiar();
    maior.adicionar(p);
    fila.adicionar(maior);
    achado = maior;
}
escreva(achado);
`)) {
  const px = cenas.flatMap((c) => c.ev.para.passo.desenhos.filter((d) => d.nomes?.includes('maior') && !d.cena && d.forma === 'vetor').flatMap((d) => [...c.atores].filter(([k, a]) => k.startsWith(`peca:${d.id}:`) && a.texto).map(([, a]) => a.tam * pontoDe(c, tela, a)[2])));
  confere(px.length > 5 && Math.min(...px) >= (onde === 'telefone' ? 9 : 13), `lista de palavras (${onde}): a letra não encolhe`, Math.min(...px));
}

// um vetor que cresce fica deitado, ou em pé, do começo ao fim
for (const { onde, cenas } of await cenasDe(`var visitas: texto[] = [];
var pilha = ["portaria"];
var ruas = { "portaria": ["jardim", "garagem"], "jardim": ["piscina"], "garagem": ["oficina"], "piscina": ["quadra"], "oficina": ["horta"], "quadra": ["horta"], "horta": ["horta"] };
enquanto tamanho(pilha) > 0 {
    var aqui = pilha.remover(tamanho(pilha) - 1);
    visitas.adicionar(aqui);
    para cada p em ruas[aqui] { se nao visitas.contem(p) e nao pilha.contem(p) { pilha.adicionar(p); } }
}
escreva(visitas);
`)) {
  const jeitos = new Set(cenas.flatMap((c) => c.ev.para.passo.desenhos.filter((d) => d.nomes?.includes('visitas') && !d.cena).flatMap((d) => { const xs = [...c.atores].filter(([k]) => k.startsWith(`peca:${d.id}:`)).map(([, a]) => a); return xs.length > 1 && !c.ev.troca ? [Math.abs(xs[0].x - xs[1].x) < 2 ? 'em pé' : 'deitado'] : []; })));
  confere(jeitos.size === 1, `deitado ou em pé (${onde}): do mesmo jeito até o fim`, [...jeitos]);
}

// a seta que repete o que a casa já diz não passa por dentro de outra estrutura
for (const { onde, cenas } of await cenasDe(`classe Barco { nome: texto; lugares: inteiro; construtor(nome: texto, lugares: inteiro) { isto.nome = nome; isto.lugares = lugares; } }
var cais = [novo Barco("Lua", 4), novo Barco("Sol", 0), novo Barco("Mar", 7)];
var livres = cais.filtrar(b => b.lugares > 0);
para cada b em livres { escreva(b.nome); }
`)) {
  const ruins = cenas.flatMap((c, i) => [...c.atores].filter(([k, a]) => k.startsWith('liga:peca:') && a.pontos).flatMap(([k, a]) => {
    const dona = k.slice(5);
    const alvo = a.pontos.at(-1);
    return [...c.atores].filter(([q, b]) => q.startsWith('peca:') && q !== dona && b.forma === 'bloco' && !(Math.abs(alvo[0] - b.x) < b.w / 2 + 4 && Math.abs(alvo[1] - b.y) < b.h / 2 + 4) && a.pontos.slice(1).some((q2, j) => Array.from({ length: 21 }, (_, n) => [a.pontos[j][0] + ((q2[0] - a.pontos[j][0]) * n) / 20, a.pontos[j][1] + ((q2[1] - a.pontos[j][1]) * n) / 20]).some(([x, y]) => Math.abs(x - b.x) < b.w / 2 - 6 && Math.abs(y - b.y) < b.h / 2 - 6))).map(([q]) => [i, k, q]);
  }));
  confere(!ruins.length, `seta repetida (${onde}): não atravessa outra casa`, ruins.slice(0, 3));
}

/** O que está escrito numa cena, sem os cantos quase apagados. */
const escritos = (c) => [...c.atores].filter(([, a]) => a.texto && a.alfa > 0.3).map(([, a]) => a.texto);
const temGrafo = (c) => c.atores.size && [...c.atores.values()].some((a) => a.forma === 'aresta' || a.forma === 'linha');

// a tabela cruzada com um vetor de nomes leva os nomes na borda, e comparar pares não faz dela um grafo
for (const { onde, cenas } of await cenasDe(`var times = ["Azul", "Coral", "Verde"];
var placar = [[0, 2, 1], [1, 0, 3], [0, 2, 0]];
var pontos = vetor(3, 0);
para a em 0..3 {
    para b em 0..3 {
        se a != b e placar[a][b] > placar[b][a] { pontos[a] += 3; }
    }
}
para t em 0..3 { escreva(times[t], pontos[t]); }
`)) {
  const bordas = chavesDe(cenas.at(-3), /^num:\d+:[01]:\d$/).map(([, a]) => a.texto);
  confere(!cenas.some(temGrafo), `placar (${onde}): é tabela, não grafo`);
  for (const t of ['Azul', 'Coral', 'Verde']) confere(bordas.filter((x) => x.includes(t)).length === 2, `placar (${onde}): ${t} na linha e na coluna`, bordas);
}

// três vetores de sai, chega e tempo são um grafo com os nomes nos vértices, e o índice da ligação não marca vértice
for (const { onde, cenas } of await cenasDe(`var ilha = ["Paqueta", "Fundao", "Boa", "Rasa"];
var parte = [0, 1, 0];
var chega = [1, 2, 3];
var horas = [4, 6, 9];
var melhor = vetor(4, 999);
melhor[0] = 0;
para volta em 0..3 {
    para q em 0..3 {
        se melhor[parte[q]] + horas[q] < melhor[chega[q]] { melhor[chega[q]] = melhor[parte[q]] + horas[q]; }
    }
}
para i em 0..4 { escreva(ilha[i], melhor[i]); }
`)) {
  const c = cenas.at(-3);
  confere(cenas.some(temGrafo) && ['Paqueta', 'Fundao', 'Boa', 'Rasa'].every((t) => escritos(c).includes(t)), `barcas (${onde}): grafo com os nomes das ilhas`, escritos(c));
  confere(!cenas.some((x) => chavesDe(x, /^cena:.*:q$|^vertice:.*:q$/).length), `barcas (${onde}): q não aparece em cima de vértice`);
}

// altura vira altura: cada peça cresce com o valor, em cima da mesma linha, e a área medida ganha um retângulo
for (const { onde, cenas } of await cenasDe(`var predios = [2, 5, 4, 6, 1];
var melhor = 0;
para c em 0..tamanho(predios) {
    var menor = predios[c];
    para f em c..tamanho(predios) {
        se predios[f] < menor { menor = predios[f]; }
        var area = menor * (f - c + 1);
        se area > melhor { melhor = area; }
    }
}
escreva(melhor);
`)) {
  const pecas = chavesDe(cenas.at(-3), /^peca:\d+:\d$/).map(([, a]) => a);
  const [menor, maior] = [pecas.find((a) => a.texto === '1'), pecas.find((a) => a.texto === '6')];
  confere(pecas.length === 5 && maior.h > menor.h * 2, `prédios (${onde}): a peça cresce com o valor`, pecas.map((a) => a.h));
  confere(pecas.every((a) => perto(a.y + a.h / 2, pecas[0].y + pecas[0].h / 2)), `prédios (${onde}): todas no mesmo chão`);
  confere(cenas.some((c) => chavesDe(c, /^retangulo:/).length), `prédios (${onde}): o retângulo medido aparece`);
}

// primeiro filho e próximo irmão: os irmãos ficam na mesma linha no computador, e recuados iguais no telefone
for (const { onde, cenas } of await cenasDe(`classe Pasta { nome: texto; dentro: Pasta?; aoLado: Pasta?; construtor(nome: texto) { isto.nome = nome; isto.dentro = nulo; isto.aoLado = nulo; } }
funcao guarda(mae: Pasta, nova: Pasta) {
    se mae.dentro == nulo { mae.dentro = nova; retorna; }
    var p = mae.dentro!;
    enquanto p.aoLado != nulo { p = p.aoLado!; }
    p.aoLado = nova;
}
funcao conta(p: Pasta?): inteiro {
    se p == nulo { retorna 0; }
    retorna 1 + conta(p!.dentro) + conta(p!.aoLado);
}
var topo = novo Pasta("casa");
var fotos = novo Pasta("fotos");
guarda(topo, fotos);
guarda(topo, novo Pasta("notas"));
guarda(topo, novo Pasta("jogos"));
guarda(fotos, novo Pasta("praia"));
escreva(conta(topo));
`)) {
  const de = Object.fromEntries(chavesDe(cenas.at(-3), /^cena:\d+:o\d+$/).map(([, a]) => [semAspas(a.texto), a]));
  // sem largura para a fila, os irmãos descem um embaixo do outro, com o mesmo recuo
  const emFila = de.fotos && de.notas && perto(de.fotos.y, de.notas.y);
  const eixo = emFila ? 'y' : 'x';
  const borda = (a) => (emFila ? a.y : a.x - a.w / 2);
  confere(['fotos', 'notas', 'jogos'].every((n) => de[n] && Math.abs(borda(de[n]) - borda(de.fotos)) < 20), `pastas (${onde}): irmãs alinhadas`, de);
  confere(de.praia?.[eixo] > de.fotos?.[eixo] && de.fotos?.[eixo] > de.casa?.[eixo], `pastas (${onde}): cada geração um passo adiante`);
}

// numa busca com volta, as casas das chamadas abertas formam o caminho, e a que voltou se apaga
for (const { onde, cenas } of await cenasDe(`var horta: texto[][] = [["a", ".", "#"], ["#", ".", "."], [".", ".", "f"]];
var foi = [[falso, falso, falso], [falso, falso, falso], [falso, falso, falso]];
funcao anda(l: inteiro, c: inteiro): logico {
    se l < 0 ou c < 0 ou l > 2 ou c > 2 { retorna falso; }
    se horta[l][c] == "#" ou foi[l][c] { retorna falso; }
    foi[l][c] = verdadeiro;
    se horta[l][c] == "f" { retorna verdadeiro; }
    retorna anda(l + 1, c) ou anda(l, c + 1);
}
escreva(anda(0, 0));
`)) {
  const abertas = (c) => (c.ev ? chavesDe(c, /^chamada:\d+$/).filter(([, a]) => !a.usado).map(([, a]) => a.texto.replace(', ', ':')).filter((k) => /^[012]:[012]$/.test(k)) : []);
  const acesas = (c) => { const [k] = chavesDe(c, /^casa:\d+:0:0$/)[0] ?? ['']; return new Set(chavesDe(c, new RegExp(`^${k.split(':').slice(0, 2).join(':')}:`)).filter(([, a]) => a.usado || a.verde || a.uso).map(([x]) => x.split(':').slice(2).join(':'))); };
  const meio = cenas.filter((c) => abertas(c).length > 2);
  confere(meio.length > 3 && meio.every((c) => abertas(c).every((k) => acesas(c).has(k))), `horta (${onde}): toda chamada aberta tem a casa acesa`, meio.map((c) => [abertas(c), [...acesas(c)]]).find(([a, b]) => !a.every((k) => b.includes(k))));
}

// a posição guardada num objeto acende a casa onde ele está
for (const { onde, cenas } of await cenasDe(`classe Robo { linha: inteiro; coluna: inteiro; construtor() { isto.linha = 0; isto.coluna = 0; } }
var piso: caractere[][] = [[\`d\`, \`b\`, \`x\`], [\`x\`, \`d\`, \`b\`], [\`x\`, \`x\`, \`x\`]];
var r = novo Robo();
enquanto piso[r.linha][r.coluna] != \`x\` {
    se piso[r.linha][r.coluna] == \`d\` { r.coluna += 1; } senao { r.linha += 1; }
}
escreva(r.linha, r.coluna);
`)) {
  const casas = chavesDe(cenas.at(-2), /^casa:\d+:\d:\d$/);
  const acesas = casas.filter(([, a]) => a.usado || a.verde || a.uso).map(([k]) => k.split(':').slice(2).join(':'));
  confere(acesas.join() === '2:2', `robô (${onde}): só a casa dele acesa no fim`, acesas);
}

// um dicionário de listas de objetos vira uma fileira por chave, com o que cada ficha guarda
for (const { onde, cenas } of await cenasDe(`classe Aula { sala: texto; hora: inteiro; construtor(sala: texto, hora: inteiro) { isto.sala = sala; isto.hora = hora; } }
var semana: dicionario<texto, Aula[]> = {};
funcao marca(dia: texto, a: Aula) { semana.definirSeAusente(dia, []); semana[dia].adicionar(a); }
marca("seg", novo Aula("B2", 8));
marca("ter", novo Aula("C1", 10));
marca("seg", novo Aula("A4", 14));
para cada (dia, aulas) em semana { para cada a em aulas { escreva(dia, a.sala, a.hora); } }
`)) {
  const c = cenas.at(-3);
  const casas = chavesDe(c, /^casa:\d+:\d+:\d+$/).map(([k, a]) => [k.split(':').slice(2).join(':'), a.texto]);
  const chaves = chavesDe(c, /^num:\d+:0:\d$/).map(([, a]) => a.texto);
  confere(chaves.join() === 'seg,ter' && casas.length === 3 && casas.some(([k, t]) => k === '0:1' && t.includes('A4') && t.includes('14')), `semana (${onde}): uma fileira por dia, com sala e hora`, [chaves, casas]);
}

// numa árvore de nomes, o nome cabe na peça e a variável que aponta para ela aparece
for (const { onde, cenas } of await cenasDe(`classe Bicho { nome: texto; pai: Bicho?; mae: Bicho?; construtor(nome: texto, pai: Bicho?, mae: Bicho?) { isto.nome = nome; isto.pai = pai; isto.mae = mae; } }
var trovao = novo Bicho("Trovao", nulo, nulo);
var nuvem = novo Bicho("Nuvem", nulo, nulo);
var faisca = novo Bicho("Faisca", trovao, nuvem);
funcao quantos(b: Bicho?): inteiro {
    se b == nulo { retorna 0; }
    retorna 1 + quantos(b!.pai) + quantos(b!.mae);
}
escreva(quantos(faisca));
`)) {
  const c = cenas.at(-3);
  const nos = [...c.atores.values()].filter((a) => /^"?(Trovao|Nuvem|Faisca)"?$/.test(a.texto ?? ''));
  confere(nos.length === 3 && nos.every((a) => a.texto.length * a.tam * 0.6 <= a.w), `bichos (${onde}): o nome cabe no nó`, nos.map((a) => [a.texto, a.tam, a.w]));
  confere(['trovao', 'nuvem', 'faisca'].every((n) => escritos(c).includes(n)), `bichos (${onde}): as variáveis aparecem`, escritos(c));
}

// um nó que guarda várias chaves atende por elas: a frase diz as chaves, e não o nome da classe
for (const { onde, cenas } of await cenasDe(`classe Gaveta {
    chaves: inteiro[];
    seguinte: Gaveta?;
    construtor(chaves: inteiro[]) { isto.chaves = chaves; isto.seguinte = nulo; }
}
var a = novo Gaveta([5, 10]);
var b = novo Gaveta([20, 25, 30]);
a.seguinte = b;
var g: Gaveta? = a;
var soma = 0;
enquanto g != nulo {
    para cada x em g!.chaves { soma += x; }
    g = g!.seguinte;
}
escreva(soma);
`)) {
  const andou = cenas.filter((c) => c.ev.frase && /seguinte/.test(JSON.stringify(c.ev.frase)));
  confere(andou.some((c) => /20, 25, 30/.test(JSON.stringify(c.ev.frase))), `gavetas (${onde}): a frase chama o nó pelas chaves`, andou.map((c) => c.ev.frase));
}

// a frase, a conta, o ponteiro e o destaque são os do momento, e não os de antes, de depois ou de outra chamada
const falas = async (codigo) => {
  const telas = await cenasDe(codigo);
  return { telas, evs: telas[0].cenas.map((c) => c.ev), frases: telas[0].cenas.map((c) => c.ev.frase.join('')) };
};
const doAto = (cenas, re) => cenas.filter((c) => re.test(c.ev.frase.join('')));

{
  // `nao` na frente de uma comparação, e a contagem no singular
  const { evs, frases } = await falas('var lado = 18;\nse nao (lado % 2 == 1) { escreva("par"); }\n');
  confere(frases.some((f) => f.startsWith('18 dividido por 2 não deixa resto 1? Sim')), 'nao: a pergunta leva o não', frases);
  confere(evs.some((e) => e.linhas?.some((l) => l.nega && l.bom)), 'nao: a faixa também');
  confere(frases.at(-1).includes('Foi 1 comparação'), 'uma comparação: no singular', frases.at(-1));
}
{
  // as contas de dentro de uma expressão aparecem uma por uma, depois do valor que a chamada trouxe
  const { frases } = await falas('var nivel = [104, 50];\nfuncao le(): inteiro { retorna nivel.remover(0); }\nfuncao grau(): inteiro { retorna (le() - 32) * 5 / 9; }\nvar g = grau();\nescreva(g);\n');
  const [sai, conta] = [frases.findIndex((f) => /^Remove 104/.test(f)), frases.findIndex((f) => f.includes('104 menos 32 dá 72') && f.includes('72 vezes 5 dá 360') && f.includes('360 dividido por 9 dá 40'))];
  confere(sai >= 0 && sai < frases.findIndex((f) => /devolve 104/.test(f)) && conta > sai, 'conta com chamada no meio: o item sai, a função devolve e cada etapa aparece', frases);
}
{
  // a conta do argumento vem antes da chamada, e nunca como se fosse a resposta dela
  const { frases } = await falas('var p = [3, 1];\nfuncao soma(i: inteiro, t: inteiro): inteiro {\n    se i == tamanho(p) { retorna t; }\n    retorna soma(i + 1, t + p[i]);\n}\nescreva(soma(0, 0));\n');
  confere(!frases.some((f) => /recebe o resultado/.test(f) && / mais /.test(f)), 'argumento: a conta dele não volta com o resultado', frases);
}
{
  // a coleção que mora dentro de outra não muda em silêncio
  const { frases } = await falas('var pinos = [[3, 2, 1], []];\npinos[1].adicionar(pinos[0].removerUltimo());\nvar gente: dicionario<texto, texto[]> = {"b": ["Bia"]};\ngente["b"].adicionar("Beto");\nescreva(pinos, gente);\n');
  confere(frases.includes('Remove 1 do fim de pinos[0]. Adiciona 1 no fim de pinos[1].'), 'pinos: um item sai de uma e entra na outra', frases);
  confere(frases.includes('Adiciona "Beto" no fim de gente["b"].'), 'dicionário de vetores: a frase diz a chave', frases);
}
// em `para cada`, o nome fica embaixo da casa do item, e não na posição que ele vale; no segundo índice, só quem o programa usa ali
for (const { onde, cenas } of await cenasDe(`funcao dobra(z: inteiro): inteiro { var r = z * 2; retorna r; }
funcao junta(ps: texto[], k: inteiro): inteiro {
    var g: dicionario<caractere, texto[]> = {};
    para cada p em ps {
        se nao g.contem(p[k]) { g[p[k]] = []; }
        g[p[k]].adicionar(p);
    }
    para cada c em g.chaves() { escreva(c, g[c]); }
    retorna k;
}
para cada w em [4, 0, 3, 1] { escreva(dobra(w)); }
escreva(junta(["pato", "pena", "gato"], 0));
`)) {
  const valores = [4, 0, 3, 1];
  const errada = cenas.flatMap((c) => c.ev.para.passo.desenhos.filter((d) => d.lista).flatMap((d) => d.apontados.filter((a) => valores[a.valor] !== Number(c.ev.para.passo.globais.concat(...c.ev.para.passo.quadros.map((q) => q.variaveis)).find((v) => v.nome === 'w')?.valor.texto ?? valores[a.valor]))));
  confere(!errada.length, `para cada (${onde}): o nome está na casa do item`, errada);
  confere(!cenas.some((c) => c.ev.para.passo.desenhos.some((d) => d.nomes.includes('g') && d.apontados?.some((a) => a.nome === 'k'))), `g[p[k]] (${onde}): k é a letra de p, e não uma coluna de g`);
}
// a lista percorrida por um iterador do aluno fica na tela, com o ponteiro dele
for (const { onde, cenas } of await cenasDe(`classe Elo { n: inteiro; depois: Elo? = nulo; construtor(n: inteiro) { isto.n = n; } }
classe Dedo implementa Iterador<inteiro> {
    aqui: Elo?;
    construtor(aqui: Elo?) { isto.aqui = aqui; }
    temProximo(): logico { retorna isto.aqui != nulo; }
    proximo(): inteiro { var q = isto.aqui!; isto.aqui = q.depois; retorna q.n; }
}
classe Corrente implementa Iteravel<inteiro> {
    primeiro: Elo? = nulo;
    ultimo: Elo? = nulo;
    poe(n: inteiro) { var q = novo Elo(n); se isto.ultimo == nulo { isto.primeiro = q; } senao { isto.ultimo!.depois = q; } isto.ultimo = q; }
    iterador(): Iterador<inteiro> { retorna novo Dedo(isto.primeiro); }
}
var c = novo Corrente();
c.poe(5); c.poe(8); c.poe(2);
var t = 0;
para cada n em c { t += n; }
escreva(t);
`)) {
  const volta = doAto(cenas, /^(Soma|n recebe)/);
  const ds = volta.map((x) => x.ev.para.passo.desenhos.find((d) => d.ordem?.length));
  confere(volta.length >= 3 && ds.every((d) => d?.ordem.length === 3) && ds[0].apontam.some(([n]) => n === 'aqui'), `iterador (${onde}): a lista inteira e o ponteiro dele durante a volta`, ds.map((d) => d?.apontam));
}
// duas ligações que saem do mesmo lugar têm nomes diferentes
{
  const { frases } = await falas('registro Via { de_: texto; ate_: texto; km: inteiro; }\nvar vias = [Via(de_: "BH", ate_: "SP", km: 5), Via(de_: "BH", ate_: "RJ", km: 4)];\nvar km = 0;\npara cada v em vias { km += v.km; }\nescreva(km);\n');
  confere(['Via BH - SP', 'Via BH - RJ'].every((n) => frases.some((f) => f.includes(n))), 'objeto com o primeiro texto repetido: os dois textos', frases);
}
// a função que parou e continua guarda o vetor dela na tela
for (const { onde, cenas } of await cenasDe(`funcao pares(): Iteravel<inteiro> { var idos: inteiro[] = []; var n = 0; enquanto verdadeiro { n += 2; idos.adicionar(n); produzir n; } }
funcao dobros(f: Iteravel<inteiro>): Iteravel<inteiro> { para cada x em f { produzir x * 2; } }
var s = 0;
para cada d em dobros(pares()) { se d > 12 { sustar; } s += d; }
escreva(s);
`)) {
  const semEle = doAto(cenas, /^(Soma \d+ em s\b|Adiciona \d+ no fim de idos)/).filter((c) => !chavesDe(c, /^peca:\d+:\d+$/).length);
  confere(!semEle.length, `função pausada (${onde}): o vetor dela continua à vista`, semEle.map((c) => c.ev.frase[0]));
}
// o que ainda não nasceu não aparece, nem num momento do meio da linha
for (const { onde, cenas } of await cenasDe(`classe Ramo { v: inteiro; a: Ramo? = nulo; d: Ramo? = nulo;
    construtor(v: inteiro) { isto.v = v; }
    poe(v: inteiro) {
        se v < isto.v { se isto.a == nulo { isto.a = novo Ramo(v); } senao { isto.a!.poe(v); } }
        senao { se isto.d == nulo { isto.d = novo Ramo(v); } senao { isto.d!.poe(v); } }
    }
}
var r = novo Ramo(8);
para cada v em [3, 12, 1, 6, 14] { r.poe(v); }
escreva(r.v);
`)) {
  const quantos = cenas.filter((c) => c.ev.tipo === 'nasce').map((c) => chavesDe(c, /^(no:\d+|cena:\d+:o\d+)$/).length);
  confere(quantos.every((n, i) => !i || n >= quantos[i - 1]) && quantos[0] <= 2 && Math.max(...quantos) === quantos.at(-1), `árvore que cresce (${onde}): cada nó aparece quando nasce`, quantos);
}
// a ligação acesa é a do par que a linha lê, e uma busca nova apaga as marcas da outra
for (const { onde, cenas } of await cenasDe(`var liga = [[0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], [0, 1, 0, 0]];
funcao visita(u: inteiro, foi: logico[]) {
    foi[u] = verdadeiro;
    para w em 0..4 { se liga[u][w] == 1 e nao foi[w] { visita(w, foi); } }
}
var dono = 0;
var foi = vetor(4, falso);
visita(dono, foi);
escreva(foi);
`)) {
  const errados = cenas.filter((c) => c.ev.tipo === 'compara' && /liga\[u\]/.test(c.ev.linhas?.[0]?.esq?.nome ?? c.ev.conta?.esq.nome ?? '')).filter((c) => {
    const p = c.ev.para.passo;
    const [u, w] = ['u', 'w'].map((n) => p.quadros.at(-1).variaveis.find((v) => v.nome === n)?.valor.texto);
    return chavesDe(c, /^cena:\d+:gv\d#0>gv\d#0$/).some(([k, a]) => a.verde > 0.9 && !k.endsWith(`gv${u}#0>gv${w}#0`));
  });
  confere(!errados.length, `matriz de ligações (${onde}): acende só o par que a linha lê`, errados.map((c) => c.ev.frase[0]));
}
// a bolinha fica no nó da chamada de agora: `n.r` é um campo, e não a variável `r` de fora
for (const { onde, arranjo, cenas } of await cenasDe(`classe Nota { k: inteiro; l: Nota?; r: Nota?; construtor(k: inteiro, l: Nota?, r: Nota?) { isto.k = k; isto.l = l; isto.r = r; } }
funcao diz(n: Nota?): texto { se n == nulo { retorna "."; } retorna texto(n!.k) + diz(n!.l) + diz(n!.r); }
var pauta = [5, 2, 9];
var r = novo Nota(pauta[0], novo Nota(pauta[1], nulo, nulo), novo Nota(pauta[2], nulo, nulo));
escreva(diz(r));
`)) {
  const longe = doAto(cenas, /^diz\(Nota [29]\) recebe/).filter((c) => {
    const id = c.ev.para.passo.quadros.at(-1).variaveis.find((v) => v.nome === 'n').valor.ref;
    const no = [...c.atores].find(([k]) => k.endsWith(`:o${id}`) || k === `no:${id}`)?.[1];
    const p = arranjo.ponto(c.ev.para);
    return !no || Math.hypot(p.x - no.x, p.y - no.y) > 90;
  });
  confere(!longe.length, `bolinha (${onde}): no nó da chamada`, longe.map((c) => c.ev.frase[0]));
}
// na árvore de chamadas, cada nó diz o que muda; o texto que passa inteiro de uma para a outra não
for (const { onde, cenas } of await cenasDe(`funcao acha(f: texto, i: inteiro, s: texto, j: inteiro): inteiro {
    se j == tamanho(s) { retorna 1; }
    se i == tamanho(f) { retorna 0; }
    var pula = acha(f, i + 1, s, j);
    se f[i] != s[j] { retorna pula; }
    var usa = acha(f, i + 1, s, j + 1);
    retorna pula + usa;
}
para cada (f, s) em [("aba", "a"), ("oco", "o")] { escreva(acha(f, 0, s, 0)); }
`)) {
  const nos = new Set(cenas.flatMap((c) => [...c.atores.values()].map((a) => a.texto)).filter((t) => /^\d, \d$/.test(t ?? '')));
  confere(nos.has('0, 0') && nos.has('1, 1') && nos.size > 4, `árvore de chamadas (${onde}): i e j em cada nó`, [...nos]);
}
// o campo que o programa lê de fora fica do lado do nome da lista, também fora dos métodos
for (const { onde, cenas } of await cenasDe(`classe Folha { t: texto; sob: Folha?; construtor(t: texto, sob: Folha?) { isto.t = t; isto.sob = sob; } }
classe Pilha { cima: Folha? = nulo; altura: inteiro = 0; poe(t: texto) { isto.cima = novo Folha(t, isto.cima); isto.altura += 1; } }
var a = novo Pilha();
var b = novo Pilha();
a.poe("x"); a.poe("y"); b.poe("z");
escreva(a.altura, b.altura);
`)) {
  const notas = chavesDe(cenas.at(-1), /^legenda:/).map(([, x]) => x.texto).sort();
  confere(notas.join() === 'altura 1,altura 2', `campo lido de fora (${onde}): do lado do nome até o fim`, notas);
}

// correntes em fileiras: cada uma reta, e quem desce de uma para a outra na mesma coluna
const noDe = (c, id) => [...c.atores].find(([k]) => k.endsWith(`:o${id}`))?.[1];
const refDe = (p, nome) => [...p.globais, ...p.quadros.flatMap((q) => q.variaveis)].find((v) => v.nome === nome)?.valor.ref;
for (const { onde, cenas } of await cenasDe(`classe Degrau { n: inteiro; segue: Degrau? = nulo; cai: Degrau? = nulo; construtor(n: inteiro) { isto.n = n; } }
var chao = novo Degrau(1);
var fim = chao;
var alto = novo Degrau(1);
alto.cai = chao;
var ponta = alto;
para k em [4, 6, 8, 11] {
    fim.segue = novo Degrau(k);
    fim = fim.segue!;
    se k % 4 == 0 { ponta.segue = novo Degrau(k); ponta = ponta.segue!; ponta.cai = fim; }
}
escreva(alto.segue!.cai!.n);
`)) {
  const c = cenas.at(-1);
  const p = c.ev.para.passo;
  const anda = (id, campo) => { const r = []; for (let x = id; x !== undefined && x !== null; x = p.montao[String(x)].campos[campo]?.ref) r.push(x); return r; };
  const [cima, baixo] = [anda(refDe(p, 'alto'), 'segue'), anda(refDe(p, 'chao'), 'segue')].map((v) => v.map((id) => ({ id, a: noDe(c, id) })));
  const eixo = onde === 'computador' ? ['y', 'x'] : ['x', 'y'];
  const reta = (v) => v.length > 1 && v.every(({ a }) => a && perto(a[eixo[0]], v[0].a[eixo[0]]));
  confere(reta(cima) && reta(baixo) && !perto(cima[0].a[eixo[0]], baixo[0].a[eixo[0]]), `duas correntes (${onde}): cada uma numa fileira`, [cima, baixo].map((v) => v.map(({ a }) => a && [a.x, a.y])));
  confere(cima.every(({ id, a }) => perto(a[eixo[1]], noDe(c, p.montao[String(id)].campos.cai.ref)[eixo[1]])), `duas correntes (${onde}): quem desce fica na mesma coluna`);
}
// `antes` e `depois` numa árvore são o lado de quem vem antes e o de quem vem depois
for (const { onde, cenas } of await cenasDe(`classe Aluno { nome: texto; antes: Aluno? = nulo; depois: Aluno? = nulo; construtor(nome: texto) { isto.nome = nome; }
    por(x: Aluno) {
        se x.nome < isto.nome { se isto.antes == nulo { isto.antes = x; } senao { isto.antes!.por(x); } }
        senao { se isto.depois == nulo { isto.depois = x; } senao { isto.depois!.por(x); } }
    }
}
var turma = novo Aluno("Leo");
para cada n em ["Caio", "Rosa", "Davi", "Olga", "Bia"] { turma.por(novo Aluno(n)); }
escreva(turma.nome);
`)) {
  const c = cenas.at(-1);
  const p = c.ev.para.passo;
  const errados = Object.entries(p.montao).flatMap(([id, o]) => [['antes', -1], ['depois', 1]].flatMap(([campo, lado]) => {
    const f = o.campos?.[campo]?.ref;
    const [a, b] = [noDe(c, id), f ? noDe(c, f) : null];
    return f && !(a && b && Math.sign(b.x - a.x) === lado && b.y > a.y) ? [`${o.campos.nome.texto}.${campo}`] : [];
  }));
  confere(!errados.length, `árvore de antes e depois (${onde}): cada um do seu lado, embaixo`, errados);
}
// a lista de ligações que o programa põe em ordem fica à vista, com o grafo dela
for (const { onde, cenas } of await cenasDe(`classe Ponte { a: inteiro; b: inteiro; custo: inteiro; construtor(a: inteiro, b: inteiro, custo: inteiro) { isto.a = a; isto.b = b; isto.custo = custo; } }
var pontes = [novo Ponte(0, 1, 9), novo Ponte(1, 2, 3), novo Ponte(2, 3, 7), novo Ponte(3, 0, 1), novo Ponte(0, 2, 5)];
para i em 0..tamanho(pontes) - 1 {
    var m = i;
    para j em i + 1..tamanho(pontes) { se pontes[j].custo < pontes[m].custo { m = j; } }
    pontes.trocar(i, m);
}
var peso = [0, 0, 0, 0];
para cada p em pontes { peso[p.a] += p.custo; peso[p.b] += p.custo; }
escreva(peso);
`)) {
  const sem = cenas.filter((c) => c.ev.para.passo.globais.some((v) => v.nome === 'pontes') && !titulos(c).includes('pontes'));
  confere(!sem.length && cenas.some((c) => chavesDe(c, /^cena:\d+:gv/).length), `ligações em ordem (${onde}): a lista fica junto do grafo`, sem.map((c) => c.ev.frase[0]).slice(0, 4));
}
// a ida e a volta são duas linhas, também no grafo que virou para caber melhor
for (const { onde, cenas } of await cenasDe(`var sobra = [[0, 3, 0, 0, 2], [4, 0, 6, 0, 0], [0, 5, 0, 7, 0], [0, 0, 1, 0, 8], [9, 0, 0, 2, 0]];
var visto = [falso, falso, falso, falso, falso];
funcao passeia(u: inteiro) {
    visto[u] = verdadeiro;
    para v em 0..5 { se sobra[u][v] > 0 e nao visto[v] { passeia(v); } }
}
passeia(0);
escreva(visto);
`)) {
  const juntas = cenas.flatMap((c) => {
    const ls = new Map([...c.atores].flatMap(([k, a]) => { const x = /^cena:\d+:gv(\d)#0>gv(\d)#0$/.exec(k); return x && a.pontos ? [[`${x[1]}${x[2]}`, a.pontos]] : []; }));
    return [...ls].filter(([k, ps]) => { const o = ls.get(k[1] + k[0]); return o && Math.hypot(ps[0][0] - o.at(-1)[0], ps[0][1] - o.at(-1)[1]) < 8; }).map(([k]) => k);
  });
  confere(!juntas.length, `ida e volta (${onde}): duas linhas separadas`, [...new Set(juntas)]);
}
// o objeto que comanda o `para cada` não some entre uma volta e outra
for (const { onde, cenas } of await cenasDe(`classe Fila { nomes: texto[]; construtor(nomes: texto[]) { isto.nomes = nomes; } iterador(): Chamador { retorna novo Chamador(isto); } }
classe Chamador { privado fila: Fila; privado vez: inteiro = 0; construtor(fila: Fila) { isto.fila = fila; }
    temProximo(): logico { retorna isto.vez < isto.fila.nomes.tamanho(); }
    proximo(): texto { isto.vez += 1; retorna isto.fila.nomes[isto.vez - 1]; }
}
var balcao = novo Fila(["Ana", "Rui", "Lia"]);
var letras = 0;
para cada quem em balcao { letras += quem.tamanho(); }
escreva(letras);
`)) {
  const tem = cenas.map((c) => Object.values(c.ev.para.passo.montao).some((o) => o.classe === 'Chamador'));
  const [um, ultimo] = [tem.indexOf(true), tem.lastIndexOf(true)];
  confere(um > 0 && tem.slice(um, ultimo).every(Boolean), `iterador (${onde}): fica até o laço acabar`, tem.map(Number).join(''));
}
// uma frase numa variável quebra em linhas, e nenhuma palavra some
for (const { onde, cenas } of await cenasDe(`var aviso = "a feira de livros";
aviso += " fica aberta ate sabado";
aviso += " no patio da escola";
escreva(aviso.tamanho());
`)) {
  const linhas = [...cenas.at(-1).atores].filter(([k]) => k.startsWith('valor:corpo.aviso:')).map(([, a]) => a.texto);
  confere(linhas.length > 1 && linhas.join(' ') === '"a feira de livros fica aberta ate sabado no patio da escola"', `frase comprida (${onde}): em linhas, inteira`, linhas);
}
// o número que muda não é o nome de quem guarda uma coleção
for (const { onde, cenas } of await cenasDe(`classe Caixote { privado livre: inteiro = 0; privado vagas: inteiro[]; construtor() { isto.vagas = [0, 0, 0, 0]; } guarda(x: inteiro) { isto.vagas[isto.livre] = x; isto.livre += 1; } }
var galpao = [novo Caixote(), novo Caixote()];
galpao[0].guarda(7);
galpao[0].guarda(5);
galpao[1].guarda(8);
escreva(tamanho(galpao));
`)) {
  const casas = [...cenas.at(-1).atores].filter(([k, a]) => /^(casa|peca|num):|^bloco/.test(k) && a.texto).map(([, a]) => a.texto);
  confere(casas.includes('Caixote') && !casas.includes('2'), `vetor de caixotes (${onde}): a casa não mostra só um contador`, casas);
}
// a rota percorrida de dois em dois aparece ligada no plano
for (const { onde, cenas } of await cenasDe(`registro Parada { nome: texto; x: inteiro; y: inteiro; }
funcao falta(p: Parada, q: Parada): inteiro { retorna absoluto(p.x - q.x) + absoluto(p.y - q.y); }
var volta = [Parada("a", 0, 0), Parada("b", 6, 1), Parada("c", 2, 5), Parada("d", -3, 4), Parada("e", 5, 6)];
var soma = 0;
para i em 1..volta.tamanho() { soma += falta(volta[i - 1], volta[i]); }
escreva(soma);
`)) {
  const rota = [...cenas.at(-1).atores].find(([k]) => k.endsWith(':rota'))?.[1];
  confere(rota?.pontos.length === 5, `rota no plano (${onde}): os pontos ligados na ordem do vetor`, rota?.pontos.length);
}
// o que a última linha de uma função muda aparece nela, e só depois a função acaba
for (const { onde, cenas } of await cenasDe(`classe Vaga { dono: texto; antes: Vaga?; construtor(dono: texto, antes: Vaga?) { isto.dono = dono; isto.antes = antes; } }
var portao: Vaga? = nulo;
var entradas = 0;
funcao chega(quem: texto) {
    entradas++;
    portao = novo Vaga(quem, portao);
}
funcao limite(n: inteiro) {
    se entradas > n {
        entradas = n;
    }
}
funcao abre() {
    se portao != nulo { portao = portao!.antes; }
}
chega("Ana");
chega("Beto");
abre();
limite(5);
escreva(entradas, portao!.dono);
`)) {
  const linha = (re) => cenas.findIndex((c) => re.test(c.ev.frase.join('')));
  const [muda, acaba] = [linha(/^portao .*agora aponta para .*Ana/), linha(/^abre\(\) terminou/)];
  confere(muda >= 0 && muda < acaba && cenas[muda].ev.linha === 14, `última linha (${onde}): a troca vem antes do fim da função, na linha dela`, [muda, acaba, cenas[muda]?.ev.linha]);
  const responde = linha(/^2 é maior que 5\? Não/);
  confere(responde >= 0 && responde < linha(/^limite\(5\) terminou/), `última linha (${onde}): a pergunta que manda pular tudo aparece`, responde);
}
// o item que sai dentro da pergunta ou do argumento tem a frase dele
for (const { onde, cenas } of await cenasDe(`var senhas = [7, 4, 9];
funcao chama(n: inteiro) { escreva("senha", n); }
se senhas.removerUltimo() > 5 { escreva("alta"); }
chama(senhas.removerPrimeiro());
`)) {
  const fs = frasesDe(cenas);
  const antes = (x, y) => fs.findIndex((f) => x.test(f)) >= 0 && fs.findIndex((f) => x.test(f)) < fs.findIndex((f) => y.test(f));
  confere(antes(/^Remove 9 do fim de senhas/, /^9 é maior que 5/), `item tirado na pergunta (${onde}): sai antes da resposta`, fs);
  confere(antes(/^Remove 7 do começo de senhas/, /chama chama\(7\)/), `item tirado no argumento (${onde}): sai antes da chamada`, fs);
}
// a mesma lista em dois desenhos nunca mostra dois valores
for (const { onde, cenas } of await cenasDe(`var grupos: inteiro[][] = [];
para g em 0..3 { grupos.adicionar([]); }
para cada n in_ [12, 3, 25, 17, 8] { grupos[n / 10].adicionar(n); }
para cada grupo em grupos {
    para i em 0..tamanho(grupo) { grupo[i] = grupo[i] * 2; }
}
escreva(grupos);
`.replace('in_', 'em'))) {
  const dobra = doAto(cenas, /vezes 2 dá|era \d+ e agora é/);
  confere(dobra.length && !doAto(cenas, /^Em grupos, .*virou/).length, `lista em dois desenhos (${onde}): uma frase só, com o nome da linha`, dobra.length);
}
// o que a função devolveu não some enquanto a linha que o recebe não acaba
for (const { onde, cenas } of await cenasDe(`funcao extremos(v: inteiro[]): (inteiro, inteiro) {
    var par = (v[0], v[0]);
    para cada x em v { se x > par.1 { par = (par.0, x); } }
    retorna par;
}
var (menor, maior) = extremos([3, 8, 5]);
escreva(menor, maior);
`)) {
  const [volta] = doAto(cenas, /^O programa principal recebe o resultado \(3, 8\)/);
  confere(volta && [...volta.atores.values()].some((a) => a.texto === '8' && a.alfa !== 0), `valor devolvido (${onde}): continua na tela na volta`, volta && [...volta.atores.keys()]);
}
// `p = se c { p.esq } senao { p.dir }`: o campo da frase é o do lado que rodou, e a lista de dois andares não tem raiz de árvore
for (const { onde, cenas } of await cenasDe(`classe Galho { n: inteiro; esq: Galho? = nulo; dir: Galho? = nulo; construtor(n: inteiro) { isto.n = n; } }
var topo = novo Galho(6);
topo.esq = novo Galho(2);
funcao procura(alvo: inteiro) {
    var g: Galho? = topo;
    enquanto g != nulo { g = se alvo < g.n { g.esq } senao { g.dir }; }
}
procura(9);
`)) {
  const fs = frasesDe(cenas).filter((f) => /^g agora é nulo/.test(f));
  confere(fs.length === 1 && /o campo dir do 6 é nulo/.test(fs[0]), `campo escolhido (${onde}): o lado que a pergunta escolheu`, fs);
}
// um índice só aparece no eixo em que o código o usa naquela tabela
for (const { onde, cenas } of await cenasDe(`var conta = [[4, 2, 6], [1, 3, 5], [7, 8, 9]];
para c em 0..3 {
    var p = c;
    enquanto conta[p][c] % 2 == 0 e p < 2 { p += 1; }
    para j em 0..3 { conta[c][j] = conta[c][j] + conta[p][j]; }
}
escreva(conta);
`)) {
  const errados = cenas.flatMap((c) => c.ev.para.passo.desenhos.filter((d) => d.forma === 'matriz').flatMap((d) => (d.apontados ?? []).filter((a) => (a.nome === 'p' && a.eixo === 1) || (a.nome === 'j' && a.eixo === 0)).map((a) => `${c.ev.frase[0]} ${a.nome}`)));
  confere(!errados.length, `índice na tabela (${onde}): p é linha e j é coluna`, errados.slice(0, 3));
}
// uma função escrita dentro de outra usa o vetor dela: ele acende e tem os índices
for (const { onde, cenas } of await cenasDe(`funcao somas(moedas: inteiro[]): inteiro {
    var na_mao: inteiro[] = [];
    var jeitos = 0;
    funcao pega(i: inteiro) {
        se i == tamanho(moedas) { jeitos++; retorna; }
        na_mao.adicionar(moedas[i]);
        pega(i + 1);
        na_mao.removerUltimo();
    }
    pega(0);
    retorna jeitos;
}
escreva(somas([5, 10]));
`)) {
  const [poe] = doAto(cenas, /^Adiciona 5 no fim de na_mao/);
  confere(poe && poe.ev.para.passo.desenhos.some((d) => d.nomes.includes('moedas') && !d.espera && d.apontados?.some((a) => a.nome === 'i')), `vetor da função de fora (${onde}): acende, com o índice`, frasesDe(cenas));
}
// `para cada x em v + [fim]`: a lista da soma fica à vista, com o lugar da volta
for (const { onde, cenas } of await cenasDe(`var pontos = [3, 7];
var antes = 0;
para cada p em pontos + [10] { escreva(p - antes); antes = p; }
`)) {
  const [ultimo] = doAto(cenas, /^p recebe o próximo valor: 10/);
  confere(ultimo && ultimo.ev.para.passo.desenhos.some((d) => d.rotulo === 'para cada p' && d.apontados?.[0].valor === 2), `lista de uma soma (${onde}): com o lugar da volta`, ultimo?.ev.para.passo.desenhos.map((d) => d.rotulo));
}
// quem só guarda o destino não está verde de visitado
for (const { onde, cenas } of await cenasDe(`var ruas = { "praca": ["igreja", "feira"], "igreja": ["praca", "escola"], "feira": ["praca"], "escola": ["igreja"] };
funcao chega(de_: texto, destino: texto): logico {
    var vistas = [de_];
    var fila = [de_];
    enquanto nao fila.vazio() {
        var aqui = fila.removerPrimeiro();
        se aqui == destino { retorna verdadeiro; }
        para cada viz em ruas[aqui] {
            se nao vistas.inclui(viz) { vistas.adicionar(viz); fila.adicionar(viz); }
        }
    }
    retorna falso;
}
escreva(chega("feira", "escola"));
`)) {
  const cedo = cenas.filter((c) => c.ev.para.passo.quadros.length > 1 && !c.ev.para.passo.quadros.at(-1).variaveis.some((v) => ['aqui', 'viz'].includes(v.nome) && v.valor.texto === '"escola"') && ![...Object.values(c.ev.para.passo.montao)].some((o) => o.itens?.some((v) => v.texto === '"escola"') && o.itens.length > 2));
  const verdes = cedo.filter((c) => [...c.atores].some(([k, a]) => /^cena:\d+:/.test(k) && semAspas(a.texto ?? '') === 'escola' && (a.usado || a.verde)));
  confere(cedo.length > 4 && !verdes.length, `destino no grafo (${onde}): só fica verde quando a busca passa`, verdes.map((c) => c.ev.frase[0]).slice(0, 3));
}
// no caminho aberto, a chamada fica embaixo de quem a fez, e nunca de uma irmã que já respondeu
for (const { onde, cenas } of await cenasDe(`var ouro = [6, 2, 9, 4, 7, 1];
funcao melhor(i: inteiro, cabe: inteiro): inteiro {
    se i == tamanho(ouro) { retorna 0; }
    var sem = melhor(i + 1, cabe);
    se ouro[i] > cabe { retorna sem; }
    var com = melhor(i + 1, cabe - ouro[i]);
    retorna maximo(sem, com + ouro[i]);
}
escreva(melhor(0, 10));
`)) {
  const errados = cenas.slice(0, -1).filter((c) => {
    const nos = new Map(chavesDe(c, /^chamada:\d+$/));
    return [...nos].some(([k, a]) => {
      const liga = c.atores.get(`liga:${k}`);
      return liga && [...nos.values()].some((o) => o !== a && a.y - o.y > 1 && a.y - o.y < 100 && Math.abs(o.x - a.x) < 1 && Math.abs(o.x - liga.pontos[0][0]) > 1);
    });
  });
  confere(!errados.length && cenas.some((c) => chavesDe(c, /^chamada:/).length > 3), `caminho aberto (${onde}): a filha embaixo de quem chamou`, errados.map((c) => c.ev.frase[0]).slice(0, 3));
}
// um nome comprido na primeira casa não chega na estrutura do lado, mesmo com outro na mesma fileira
for (const { onde, cenas } of await cenasDe(`var frase = "banana";
var fim = 3;
var recuo = 3;
para t em 0..3 {
    se frase[fim - recuo + t] == frase[fim + t] { escreva("igual"); }
}
`)) {
  const longe = cenas.filter((c) => {
    const casas = chavesDe(c, /^letra:frase:\d+$/).map(([, a]) => a.x - a.w / 2);
    const [nome] = chavesDe(c, /^indice:frase:fim - recuo \+ t$/).map(([, a]) => a);
    return nome && casas.length && nome.x - (nome.texto.length * nome.tam * 0.6) / 2 < Math.min(...casas) - 40;
  });
  confere(!longe.length && cenas.some((c) => chavesDe(c, /^indice:frase:fim - recuo \+ t$/).length), `nome comprido (${onde}): dentro do bloco`, longe.map((c) => c.ev.frase[0]));
}

// ----- quem está marcado a cada passo -----
const disco = (c, n) => [...c.atores].find(([k]) => new RegExp(`^cena:\\d+:gv${n}#0$`).test(k))?.[1];
// na volta de uma chamada, o nome e o verde voltam para o vértice de quem chamou
for (const { onde, cenas } of await cenasDe(`var portas = [[1, 2], [3], [4], [], []];
var entrei = [falso, falso, falso, falso, falso];
funcao entra(sala: inteiro) {
    entrei[sala] = verdadeiro;
    para cada outra em portas[sala] {
        se nao entrei[outra] { entra(outra); }
    }
}
entra(0);
escreva(entrei);
`)) {
  const voltas = cenas.filter((c) => /terminou\. Volta para entra/.test(c.ev.frase.join(' ')));
  const longe = voltas.filter((c) => {
    const sala = c.ev.para.passo.quadros.at(-1).variaveis.find((v) => v.nome === 'sala').valor.texto;
    const nome = chavesDe(c, /^vertice:\d+:sala$/)[0]?.[1];
    return !nome || Math.hypot(nome.x - disco(c, sala).x, nome.y - disco(c, sala).y) > 70 || disco(c, sala).verde !== 1;
  });
  confere(voltas.length === 4 && !longe.length, `volta da chamada (${onde}): o vértice aceso é o de quem chamou`, longe.map((c) => c.ev.frase[0]));
}
// a segunda andada usa outro vetor de marcas: os vértices da primeira voltam a ser novos
for (const { onde, cenas } of await cenasDe(`var portas = [[1, 2], [3], [4], [], []];
funcao anda(marca: logico[], sala: inteiro) {
    marca[sala] = verdadeiro;
    para cada outra em portas[sala] { se nao marca[outra] { anda(marca, outra); } }
}
var ida = [falso, falso, falso, falso, falso];
anda(ida, 0);
var volta = [falso, falso, falso, falso, falso];
anda(volta, 1);
`)) {
  const depois = cenas.slice(cenas.findIndex((c) => /O programa chama anda\(volta/.test(c.ev.frase.join(' '))));
  const errados = depois.slice(0, -1).filter((c) => [0, 2, 4].some((n) => disco(c, n)?.usado || disco(c, n)?.verde));
  const antes = cenas.filter((c) => /terminou\. Volta para anda/.test(c.ev.frase.join(' ')));
  confere(depois.length > 5 && !errados.length && antes.some((c) => disco(c, 3).usado > 0), `segunda andada (${onde}): só as marcas do vetor de agora`, errados.map((c) => c.ev.frase[0]).slice(0, 3));
}
// numa volta de vetores (quem vem depois de quem), a chamada que responde devolve o nome a quem a fez
for (const { onde, cenas } of await cenasDe(`var time = ["Gil", "Ivo", "Lia", "Rui"];
var segue = [2, 3, 1, 0];
funcao junta(vez: inteiro, faltam: inteiro): texto {
    se faltam == 0 { retorna ""; }
    retorna time[vez] + junta(segue[vez], faltam - 1);
}
escreva(junta(0, 5));
`)) {
  const voltas = cenas.filter((c) => /recebe o resultado/.test(c.ev.frase.join(' ')) && c.ev.para.passo.quadros.length > 1);
  const longe = voltas.filter((c) => {
    const vez = ['Gil', 'Ivo', 'Lia', 'Rui'][c.ev.para.passo.quadros.at(-1).variaveis.find((v) => v.nome === 'vez').valor.texto];
    const nome = chavesDe(c, /^vertice:\d+:vez$/)[0]?.[1];
    const longeDe = (t) => Math.hypot(nome.x - disco(c, t).x, nome.y - disco(c, t).y);
    return nome && ['Gil', 'Ivo', 'Lia', 'Rui'].some((t) => longeDe(t) < longeDe(vez));
  });
  confere(voltas.length > 3 && !longe.length && voltas.some((c) => chavesDe(c, /^vertice:\d+:vez$/).length), `volta num grafo de vetor (${onde}): o nome está em quem recebeu`, [voltas.length, longe.map((c) => c.ev.frase[0])]);
}
// a segunda busca marca num vetor de números, e a primeira num de sim e não: na segunda, só contam as marcas dela
for (const { onde, cenas } of await cenasDe(`var sai: inteiro[][] = [[1], [2], [0, 3], [4], []];
var chega: inteiro[][] = [[2], [0], [1], [2], [3]];
var passei = [falso, falso, falso, falso, falso];
var cor = [-1, -1, -1, -1, -1];
funcao vai(u: inteiro) {
    passei[u] = verdadeiro;
    para cada w em sai[u] { se nao passei[w] { vai(w); } }
}
funcao volta(u: inteiro, c: inteiro) {
    cor[u] = c;
    para cada w em chega[u] { se cor[w] == -1 { volta(w, c); } }
}
vai(0);
volta(3, 0);
escreva(cor);
`)) {
  const segunda = cenas.filter((c) => c.ev.para.passo.quadros.at(-1)?.funcao === 'volta' && c.ev.para.passo.quadros.length === 2);
  const errados = segunda.filter((c) => {
    const p = c.ev.para.passo;
    const cor = p.montao[String(refDe(p, 'cor'))].itens;
    return cor.some((v, n) => v.texto === '-1' && [...c.atores].some(([k, a]) => new RegExp(`^cena:\\d+:gv${n}#0$`).test(k) && a.usado > 0 && !a.verde));
  });
  confere(segunda.length > 3 && !errados.length, `segunda busca (${onde}): as marcas são as dela`, [segunda.length, errados.map((c) => c.ev.frase[0]).slice(0, 3)]);
}
// a escolha numa linha conta o lado que foi lido, e só ele
{
  const { frases } = await falas(`classe Galho { v: inteiro; a: Galho?; b: Galho?; construtor(v: inteiro, a: Galho?, b: Galho?) { isto.v = v; isto.a = a; isto.b = b; } }
var topo: Galho? = novo Galho(5, novo Galho(2, nulo, nulo), nulo);
var alvo = 9;
var passos = 0;
enquanto topo != nulo { passos++; topo = se alvo < topo.v { topo.a } senao { topo.b }; }
escreva(passos);
`);
  confere(!frases.some((f) => /campo a\b/.test(f)), 'escolha numa linha: não cita o lado que não foi lido', frases.filter((f) => /campo a\b/.test(f)));
}
// a troca feita na última linha da função é contada uma vez, ali
{
  const { frases } = await falas(`funcao troca(xs: inteiro[], a: inteiro, b: inteiro) {
    xs[a], xs[b] = xs[b], xs[a];
}
var notas = [7, 4, 1];
troca(notas, 0, 2);
escreva(notas);
`);
  const trocas = frases.filter((f) => /[Tt]roca/.test(f) && /7/.test(f) && /1/.test(f) && !/chama/.test(f));
  confere(trocas.length === 1, 'troca na última linha da função: contada uma vez', trocas.length ? trocas : frases);
}

// ----- quem fica com o espaço -----
// a posição -1 tem a vaga dela, longe da caixa de quem espera ao lado
for (const [codigo, tem] of [[`var dado = [5, 8, 2, 9];
funcao separa(v: inteiro[], a: inteiro, b: inteiro): inteiro {
    var corte = v[b];
    var i = a - 1;
    para j em a..b { se v[j] <= corte { i++; var t = v[i]; v[i] = v[j]; v[j] = t; } }
    retorna i + 1;
}
escreva(separa(dado, 0, 3));
`, true], [`var dado = [5, 8, 2, 9];
var menor = 0;
para j em 1..4 { se dado[j] < dado[menor] { menor = j; } }
escreva(dado[menor]);
`, false]])
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const vagas = cenas.filter((c) => c.atores.has('vaga:antes'));
    const perto = vagas.filter((c) => { const v = c.atores.get('vaga:antes'); return chavesDe(c, /^(var|peca):/).some(([, a]) => Math.abs(a.x - v.x) < (a.w + v.w) / 2 + 20 && Math.abs(a.y - v.y) < (a.h + v.h) / 2); });
    confere(tem ? vagas.length && !perto.length : !vagas.length, `índice -1 (${onde}): ${tem ? 'numa vaga só dele' : 'sem vaga quando ninguém passa por ali'}`, [vagas.length, perto.length]);
  }
// o objeto novo de uma posição fica embaixo dela: nenhuma seta cruza a de outra casa
for (const { onde, cenas } of await cenasDe(`enumeracao Copo { Cheio(ml: inteiro), Meio(ml: inteiro, gelo: logico) }
var mesa = [Copo.Cheio(300), Copo.Meio(150, falso), Copo.Cheio(280)];
funcao gole(c: Copo): Copo {
    escolha c {
        caso Cheio(ml): retorna Copo.Meio(ml - 50, verdadeiro);
        caso Meio(ml, g): retorna Copo.Meio(ml - 30, g);
    }
}
para vez em 0..2 {
    para i em 0..3 { var novo1 = gole(mesa[i]); mesa[i] = novo1; }
}
escreva(mesa);
`)) {
  const onde0 = (c) => { const p = c.ev.para.passo; const xs = p.montao[String(refDe(p, 'mesa'))]?.itens ?? []; return xs.map((x) => c.atores.get(`no:${x.ref}`)); };
  const trocados = cenas.filter((c) => { const xs = onde0(c); return xs.length === 3 && xs.every(Boolean) && xs.some((a, i) => i && a.y - xs[i - 1].y < 1 && xs[i - 1].y - a.y < 1 && a.x < xs[i - 1].x); });
  confere(cenas.some((c) => onde0(c).every(Boolean)) && !trocados.length, `objeto novo na posição do velho (${onde}): a ordem dos cartões é a da lista`, trocados.map((c) => c.ev.frase[0]).slice(0, 3));
}
// o ponto que está no plano não ganha um cartão só dele, e a distância que se mede é tracejada
for (const { onde, cenas } of await cenasDe(`classe Barraca { nome: texto; x: inteiro; y: inteiro; construtor(nome: texto, x: inteiro, y: inteiro) { isto.nome = nome; isto.x = x; isto.y = y; } }
funcao longe(a: Barraca, b: Barraca): inteiro { retorna absoluto(a.x - b.x) + absoluto(a.y - b.y); }
var feira = [novo Barraca("Pastel", 1, 6), novo Barraca("Fruta", 4, 2), novo Barraca("Queijo", 7, 5), novo Barraca("Flor", 2, 3)];
var portao = novo Barraca("Portao", 0, 0);
var perto1 = feira[0];
para cada b em feira { se longe(portao, b) < longe(portao, perto1) { perto1 = b; } }
escreva(perto1.nome);
`)) {
  const com = cenas.filter((c) => chavesDe(c, /^plano:-\d+:titulo$/).length);
  const solto = com.filter((c) => { const id = refDe(c.ev.para.passo, 'portao'); return id && [...c.atores.keys()].some((k) => new RegExp(`^no:${id}$`).test(k)) || c.atores.has('var:portao'); });
  const pares = com.flatMap((c) => chavesDe(c, /^plano:-\d+:par:/).map(([, a]) => a));
  confere(com.length > 10 && !solto.length, `ponto no plano (${onde}): sem cartão solto`, [com.length, solto.length]);
  confere(pares.length && pares.every((a) => a.oco === 1), `distância no plano (${onde}): tracejada`, pares.length);
  confere(com.some((c) => [...c.atores.values()].some((a) => /portao \(0, 0\)/.test(a.texto))), `ponto no plano (${onde}): com as coordenadas, que não estão em outro lugar`);
}
// o vetor de quem espera uma chamada voltar não sai do lugar
for (const { onde, cenas } of await cenasDe(`funcao difere(a: texto, b: texto): inteiro {
    var n = 0;
    para i em 0..tamanho(a) { se a[i] != b[i] { n += 1; } }
    retorna n;
}
var palavras = ["bola", "bota", "mola", "mota"];
var fila = [["bola"]];
var ditas = conjunto(["bola"]);
enquanto nao fila.vazio() {
    var trilha = fila.remover(0);
    para cada p em palavras {
        se nao ditas.contem(p) e difere(trilha.ultimo(), p) == 1 {
            ditas.adicionar(p);
            var maior = trilha.copiar();
            maior.adicionar(p);
            fila.adicionar(maior);
        }
    }
}
escreva(ditas);
`)) {
  let antes = null;
  const saiu = cenas.filter((c) => {
    const p = c.ev.para.passo;
    const id = refDe(p, 'trilha');
    const casa = chavesDe(c, new RegExp(`^peca:${id}:0$`))[0]?.[1];
    const era = antes;
    antes = casa ? { id, n: p.quadros.length, x: casa.x, y: casa.y } : null;
    return era && antes && era.id === id && era.n !== antes.n && Math.hypot(casa.x - era.x, casa.y - era.y) > 60;
  });
  confere(!saiu.length, `quem espera a chamada (${onde}): o vetor fica onde estava`, saiu.map((c) => c.ev.frase[0]).slice(0, 3));
}
// uma roda de cartões que se ligam fica em anel, com cada seta do lado dela; a corrente que termina em nulo continua reta
for (const fecha of [true, false])
  for (const { onde, cenas } of await cenasDe(`classe Turno { quem: texto; horasRestantes: inteiro; proximoTurno: Turno? = nulo; construtor(quem: texto, horasRestantes: inteiro) { isto.quem = quem; isto.horasRestantes = horasRestantes; } }
var ultimo: Turno? = nulo;
${fecha ? '' : 'var inicio: Turno? = nulo;'}
funcao entra(quem: texto, horasRestantes: inteiro) {
    var novo1 = novo Turno(quem, horasRestantes);
    ${fecha ? 'se ultimo == nulo { novo1.proximoTurno = novo1; } senao { novo1.proximoTurno = ultimo!.proximoTurno; ultimo!.proximoTurno = novo1; }' : 'se ultimo == nulo { inicio = novo1; } senao { ultimo!.proximoTurno = novo1; }'}
    ultimo = novo1;
}
funcao trabalha() {
    var soma = 0;
    ${fecha ? `enquanto ultimo != nulo {
        var agora = ultimo!.proximoTurno!;
        var usa = minimo(5, agora.horasRestantes);
        soma += usa;
        agora.horasRestantes -= usa;
        se agora.horasRestantes > 0 { ultimo = agora; } senao {
            escreva(agora.quem, soma);
            se agora.proximoTurno == agora { ultimo = nulo; } senao { ultimo!.proximoTurno = agora.proximoTurno; }
        }
    }` : `var agora = inicio;
    enquanto agora != nulo { soma += agora!.horasRestantes; agora = agora!.proximoTurno; }
    escreva(soma);`}
}
entra("Ana", 7);
entra("Bia", 3);
entra("Caio", 5);
entra("Davi", 8);
trabalha();
`)) {
    const c = cenas.findLast((x) => chavesDe(x, /^(no:|cena:\d+:o)\d+$/).length === 4);
    const nos = chavesDe(c, /^(no:|cena:\d+:o)\d+$/).map(([, a]) => a);
    const lados = [new Set(nos.map((a) => Math.round(a.x / 30))).size, new Set(nos.map((a) => Math.round(a.y / 30))).size];
    confere(nos.length === 4 && (fecha ? lados[0] > 1 && lados[1] > 1 : Math.min(...lados) < 3), `cartões (${onde}): ${fecha ? 'a roda em anel' : 'a corrente reta'}`, [lados, nos.map((a) => [Math.round(a.x), Math.round(a.y)])]);
    const setas = chavesDe(c, /^(liga:|cena:\d+:o\d+>)/).map(([, a]) => a.pontos).filter((ps) => ps?.length > 1);
    const iguais = setas.filter((a, i) => setas.some((b, j) => j > i && a.slice(1).some(([x, y], n) => b.slice(1).some(([u, v], k) => Math.abs(x - u) < 3 && Math.abs(a[n][0] - x) < 3 && Math.abs(b[k][0] - u) < 3 && Math.min(Math.max(y, a[n][1]), Math.max(v, b[k][1])) - Math.max(Math.min(y, a[n][1]), Math.min(v, b[k][1])) > 30))));
    confere(!iguais.length, `cartões (${onde}): duas setas nunca no mesmo traço`, iguais.length);
  }
// no telefone, a tabela que o programa já largou vira uma linha enquanto ele usa outra; a que ele ainda vai ler fica
for (const largada of [true, false])
  for (const { onde, cenas } of (await cenasDe(`var pedidos = [("seg", 14, 16, "aula"), ("ter", 9, 10, "banco"), ("seg", 9, 11, "medico"), ("qua", 12, 13, "almoco"), ("seg", 18, 19, "treino"), ("ter", 15, 17, "prova"), ("qua", 8, 9, "corrida")];
var semana: dicionario<texto, (inteiro, inteiro, texto)[]> = {"seg": [], "ter": [], "qua": []};
para cada (d, ini, fim, oque) em pedidos { semana[d].adicionar((ini, fim, oque)); }
funcao livres(d: texto): inteiro {
    var total = 10;
    var usadas: inteiro[] = [];
    para cada (ini, fim, _) em semana[d] { total -= fim - ini; para h em ini..fim { usadas.adicionar(h); }${largada ? '' : ' se pedidos[0].1 == ini { total += 0; }'} }
    retorna total;
}
var soma = 0;
para cada (d, coisas) em semana { soma += livres(d); }
escreva(soma);
`)).filter((x) => x.onde === 'telefone')) {
    const depois = cenas.filter((c) => c.ev.para.passo.quadros.at(-1)?.funcao === 'livres');
    const id = refDe(depois[0].ev.para.passo, 'pedidos');
    const naLinha = depois.filter((c) => chavesDe(c, new RegExp(`^(recolhida|linha):${id}(:|$)`)).length && !chavesDe(c, new RegExp(`^casa:${id}:`)).length);
    const daSemana = refDe(depois[0].ev.para.passo, 'semana');
    confere(depois.length > 5 && (largada ? naLinha.length === depois.length : !naLinha.length) && depois.every((c) => !c.atores.has(`recolhida:${daSemana}`)), `tabela ${largada ? 'largada vira uma linha' : 'ainda em uso continua'} (${onde})`, [depois.length, naLinha.length, [...depois[3].atores.keys()].filter((k) => new RegExp(`:(${id}|${daSemana})(:|$)`).test(k)).slice(0, 8)]);
  }
// no meio de uma rotação, com o que cada nó guarda escrito embaixo dele, a ligação sai logo depois do que está escrito
for (const { onde, cenas } of await cenasDe(`classe Ramo { n: inteiro; dono: texto; alt: inteiro = 1; esq: Ramo?; dir: Ramo?; construtor(n: inteiro, dono: texto, esq: Ramo?, dir: Ramo?) { isto.n = n; isto.dono = dono; isto.esq = esq; isto.dir = dir; } }
funcao alto(r: Ramo?): inteiro { retorna r?.alt ?? 0; }
funcao mede(r: Ramo) { r.alt = 1 + maximo(alto(r.esq), alto(r.dir)); }
funcao gira(r: Ramo): Ramo {
    var sobe = r.esq!;
    r.esq = sobe.dir;
    sobe.dir = r;
    mede(r);
    mede(sobe);
    retorna sobe;
}
var tronco = novo Ramo(60, "Copa", novo Ramo(40, "Horta", novo Ramo(20, "Sala", nulo, nulo), novo Ramo(50, "Rua", nulo, nulo)), novo Ramo(80, "Patio", nulo, nulo));
tronco = gira(tronco);
escreva(tronco.n);
`)) {
  const soltas = cenas.filter((c) => {
    const notas = chavesDe(c, /^cena:\d+:o\d+\.r\d*$/);
    return chavesDe(c, /^cena:\d+:o\d+>o\d+$/).some(([k, a]) => {
      const de = c.atores.get(k.split('>')[0]);
      const [x, y] = a.pontos?.[0] ?? [];
      if (!de || y === undefined || y < de.y) return false;
      const dele = notas.filter(([n, q]) => n.startsWith(`${k.split('>')[0]}.`) && q.y > de.y + de.h / 2 && Math.abs(q.x - de.x) < 30).map(([, q]) => q.y + q.tam);
      return y - Math.max(de.y + de.h / 2, ...dele) > 26 && Math.abs(x - de.x) < de.w;
    });
  });
  confere(cenas.length > 20 && !soltas.length, `rotação (${onde}): nenhuma ligação solta do nó`, soltas.map((c) => c.ev.frase[0]).slice(0, 4));
}

// os nomes que um `caso` abre aparecem um a um, cada um com o valor dele, também dentro de outra chamada da mesma função
for (const { onde, cenas } of await cenasDe(`enumeracao Mala { Vazia(cor: texto), Cheia(cor: texto, dentro: Mala, peso: inteiro) }
funcao pesa(m: Mala): inteiro {
    escolha m {
        caso Vazia(_): retorna 0;
        caso Cheia(c, d, p): retorna p + pesa(d);
    }
}
escreva(pesa(Mala.Cheia("azul", Mala.Cheia("preta", Mala.Vazia("rosa"), 3), 5)));
`)) {
  const abre = cenas.filter((c) => /^c (começa com|era|passa)/.test(c.ev.frase[0]));
  const errados = abre.filter((c) => c.ev.para.passo.quadros.at(-1).variaveis.find((v) => v.nome === 'c')?.valor.texto !== /"[^"]+"(?=\.$)/.exec(c.ev.frase[0].trim())?.[0]);
  confere(abre.length === 2 && !errados.length, `nomes do caso (${onde}): cada um já tem o valor que a frase diz`, [abre.length, errados.map((c) => c.ev.frase[0])]);
}
// na volta da chamada, o nome que diz uma posição vai para o nó que está nela agora
for (const { onde, cenas } of await cenasDe(`registro Nota { quem: texto; pts: inteiro; }
var topo: Nota[] = [Nota("Ana", 9), Nota("Bia", 7), Nota("Caio", 5), Nota("Davi", 20)];
funcao sobe(i: inteiro) {
    se i == 0 { retorna; }
    var acima = (i - 1) / 2;
    se topo[acima].pts < topo[i].pts {
        var t = topo[acima];
        topo[acima] = topo[i];
        topo[i] = t;
        sobe(acima);
    }
}
sobe(3);
escreva(topo[0].quem);
`)) {
  const voltas = cenas.filter((c) => /terminou\. Volta para sobe/.test(c.ev.frase.join(' ')));
  const errados = voltas.filter((c) => {
    const p = c.ev.para.passo;
    const d = p.desenhos.find((x) => x.apontam?.some(([n]) => n === 'acima'));
    const onde1 = p.quadros.at(-1).variaveis.find((v) => v.nome === 'acima')?.valor.texto;
    return d && onde1 !== undefined && d.apontam.find(([n]) => n === 'acima')[1] !== `o${p.montao[String(refDe(p, 'topo'))].itens[Number(onde1)].ref}`;
  });
  confere(voltas.length > 1 && !errados.length, `posição na volta (${onde}): o nome está no nó dela`, errados.map((c) => c.ev.frase[0]));
}

// a ligação que passa a chegar no próprio nó no meio do programa aparece dando a volta nele
for (const { onde, cenas } of await cenasDe(`var time = ["Gil", "Ivo", "Lia", "Rui"];
var segue = [2, 3, 1, 0];
funcao junta(vez: inteiro, faltam: inteiro): texto {
    se faltam == 0 { retorna ""; }
    retorna time[vez] + junta(segue[vez], faltam - 1);
}
escreva(junta(0, 3));
segue[0], segue[3] = segue[3], segue[0];
escreva(junta(1, 3));
`)) {
  const voltas = cenas.flatMap((c) => chavesDe(c, /^cena:\d+:gvGil#0>gvGil#0$/).map(([, a]) => ({ ps: a.pontos, no: disco(c, 'Gil') })));
  const sumidas = voltas.filter(({ ps, no }) => Math.max(...ps.map(([x, y]) => Math.hypot(x - no.x, y - no.y))) < no.w * 0.7);
  confere(voltas.length > 3 && !sumidas.length, `ligação para o próprio nó (${onde}): dá a volta por fora`, [voltas.length, sumidas.length]);
}
// o caso de uma enumeração com dados é um valor: a casa da tabela o escreve inteiro, sem cartão
for (const { onde, cenas } of await cenasDe(`enumeracao Terra { Seca, Plantada(dias: inteiro), Colhida }
var horta: Terra[][] = [[Terra.Plantada(3), Terra.Seca], [Terra.Colhida, Terra.Plantada(1)]];
var hoje = horta[0][0];
horta[0][1] = Terra.Plantada(5);
escreva(hoje);
`)) {
  const fim = cenas.at(-1);
  const escritos = chavesDe(fim, /./).map(([, a]) => a.texto);
  confere(escritos.includes('Plantada 3') && escritos.includes('Plantada 5') && !chavesDe(fim, /^no:/).length, `enumeração na tabela (${onde}): a casa diz o caso e o dado`, escritos);
}
for (const { onde, cenas } of await cenasDe(`enumeracao Cor { Azul, Rosa, Verde, Cinza }
para cada c em [Cor.Azul, Cor.Rosa, Cor.Verde, Cor.Cinza] { escreva(c); }
`)) confere(!cenas.some((c) => chavesDe(c, /^coluna:/).length), `opções de enumeração (${onde}): cada uma é uma casa, sem coluna`);

// a tabela que o `retorna` escreve enche casa por casa e fica à vista na volta
for (const { onde, cenas } of await cenasDe(`funcao cruza(a: inteiro, b: inteiro): inteiro[][] {
    retorna [
        [a + b, a - b, 0],
        [a * b, 7, b - 1]
    ];
}
escreva(cruza(6, 2));
`)) {
  const casas = cenas.map((c) => chavesDe(c, /^casa:/).map(([, a]) => a.texto).join());
  const frases = cenas.map((c) => c.ev.frase[0]);
  confere(['8', '8,4', '8,4,0,12', '8,4,0,12,7,1'].every((x) => casas.includes(x)), `tabela do retorna (${onde}): enche casa por casa`, casas);
  confere(casas.at(-1) === '8,4,0,12,7,1' && frases.some((f) => f.startsWith('Casa [1][2] do resultado: ')), `tabela do retorna (${onde}): fica na volta`, [casas.at(-1), ...frases]);
}

// o resultado do filtro cresce quando a função escrita ali chama outra
for (const { onde, cenas } of await cenasDe(`funcao cabe(n: inteiro): logico { retorna n % 3 == 0; }
var senhas = [3, 4, 9, 6];
var boas = senhas.filtrar((s) => cabe(s));
escreva(boas);
`)) {
  const quantos = cenas.map((c) => chavesDe(c, /^bloco:/).filter(([, a]) => a.texto === 'resultado').length);
  confere(quantos.filter(Boolean).length > 2, `filtro (${onde}): o resultado aparece enquanto enche`, quantos);
}

// o nó usado no lugar do nulo tem nome nas frases, e cada lista de um dicionário tem o nome da chave dela
{
  const [{ cenas }] = await cenasDe(`classe Placa {
    v: inteiro;
    esq: Placa?;
    dir: Placa?;
    construtor(v: inteiro) { isto.v = v; }
}
var VAZIA = novo Placa(0);
var topo = VAZIA;
para cada v em [5, 2, 8] {
    var nova = novo Placa(v);
    nova.esq = VAZIA;
    nova.dir = VAZIA;
    var pai = VAZIA;
    var x = topo;
    enquanto x != VAZIA { pai = x; x = v < x.v ? x.esq! : x.dir!; }
    se pai == VAZIA { topo = nova; } senao se v < pai.v { pai.esq = nova; } senao { pai.dir = nova; }
}
`);
  const frases = cenas.map((c) => c.ev.frase.join(''));
  confere(frases.some((f) => f.includes('VAZIA')) && !frases.some((f) => /Placa 0/.test(f.replace(/^Cria .*/, ''))), 'nó no lugar do nulo: a frase usa o nome dele', frases.slice(0, 30));
}
for (const { onde, cenas } of await cenasDe(`classe Bilhete { quem: texto; prox: Bilhete? = nulo; construtor(quem: texto) { isto.quem = quem; } }
classe Mural {
    topo: Bilhete? = nulo;
    prega(quem: texto) { var b = novo Bilhete(quem); b.prox = isto.topo; isto.topo = b; }
}
var murais = {"sala": novo Mural(), "patio": novo Mural()};
murais["patio"].prega("bia");
murais["sala"].prega("davi");
murais["patio"].prega("leo");
`)) {
  const escritos = chavesDe(cenas.at(-1), /./).map(([, a]) => a.texto ?? '');
  confere(['murais["sala"]', 'murais["patio"]'].every((n) => escritos.some((t) => t.includes(n))), `listas num dicionário (${onde}): cada uma com a chave dela`, escritos);
}

// o vetor de uma árvore enche de zeros antes: a raiz sozinha com zero não é uma árvore ainda
{
  const [{ cenas }] = await cenasDe(`var v = [3, 1, 4, 2];
var soma: inteiro[] = [];
para i em 0..8 { soma.adicionar(0); }
para i em 0..4 { soma[4 + i] = v[i]; }
para i de 3 ate 1 passo -1 { soma[i] = soma[2 * i] + soma[2 * i + 1]; }
escreva(soma[1]);
`);
  const arvore = (c) => c.ev.para.passo.desenhos.some((d) => d.forma === 'árvore');
  const crescem = cenas.filter((c) => /Adiciona 0 /.test(c.ev.frase[0]));
  confere(crescem.length > 5 && !crescem.slice(0, -1).some(arvore) && arvore(cenas.at(-1)), 'árvore num vetor: só depois de ele crescer', crescem.map(arvore));
}

// duas regras de classes diferentes com o mesmo nome não são uma função que chama a si mesma
{
  const [{ cenas }] = await cenasDe(`classe Zero { vale(n: inteiro): logico { retorna n > 0; } }
classe Dupla {
    a: Zero;
    construtor(a: Zero) { isto.a = a; }
    vale(n: inteiro): logico { retorna isto.a.vale(n) e isto.a.vale(n - 5); }
}
var d = novo Dupla(novo Zero());
escreva(d.vale(9), d.vale(3));
`);
  confere(!cenas.some((c) => chavesDe(c, /^chamada:/).length), 'mesmo nome em duas classes: sem árvore de chamadas', cenas.flatMap((c) => chavesDe(c, /^chamada/).map(([k]) => k)).slice(0, 5));
}

// quem espera mostra o que ainda vai usar na volta; o que não vai usar mais não aparece
{
  const [{ cenas }] = await cenasDe(`var total = 0;
funcao desce(n: inteiro) {
    se n == 0 { retorna; }
    var digito = n % 10;
    var sobra = n / 10;
    desce(sobra);
    total += digito;
}
desce(5273);
escreva(total);
`);
  const fundo = cenas.map((c) => c.ev.para.andares).reduce((a, b) => (b.length > a.length ? b : a));
  confere(fundo[2].volta === 'digito = 7' && fundo[2].tem.includes('sobra'), 'na volta: só o que ainda vai ser usado', fundo[2]);
  const naPilha = (cs) => new Set(cs.flatMap((c) => chavesDe(c, /^texto:pilha:/).map(([, a]) => a.texto)));
  const [{ cenas: viradas }] = await cenasDe(`funcao embaixo(v: inteiro[], x: inteiro) {
    se v.vazio() { v.empilhar(x); retorna; }
    var segura = v.removerUltimo();
    embaixo(v, x);
    v.empilhar(segura);
}
funcao vira(v: inteiro[]) {
    se v.vazio() { retorna; }
    var topo = v.removerUltimo();
    vira(v);
    embaixo(v, topo);
}
var mesa = [4, 8, 1, 6, 3];
vira(mesa);
escreva(mesa);
`);
  confere(['topo = 3', 'segura = 4'].every((t) => naPilha(viradas).has(t)), 'na volta: a pilha escreve o que ela ainda vai usar', [...naPilha(viradas)]);
  const [{ cenas: outras }] = await cenasDe(`funcao gasta(v: inteiro[]) {
    se v.vazio() { retorna; }
    var metade = v.removerUltimo() / 2;
    escreva(metade);
    gasta(v);
}
gasta([8, 6, 4, 2]);
`);
  const esperam = outras.flatMap((c) => c.ev.para.andares.slice(1, -1));
  confere(esperam.length && esperam.every((a) => a.tem.includes('metade') && !a.volta), 'na volta: o que não vai ser mais usado fica de fora', esperam.slice(0, 3));
}

// cada chamada recebe um vetor pequeno só dela: o que há nele diz qual é qual, e o mesmo vetor em todas continua com o nome
for (const { onde, cenas } of await cenasDe(`funcao rapida(xs: inteiro[]): inteiro[] {
    se xs.tamanho() < 2 { retorna xs; }
    const meio = xs[0];
    var menores = xs[1:].filtrar((x) => x < meio);
    var outros = xs[1:].filtrar((x) => x >= meio);
    retorna rapida(menores) + [meio] + rapida(outros);
}
escreva(rapida([5, 2, 8, 1, 6]));
`)) {
  const frases = cenas.map((c) => c.ev.frase.join(''));
  confere(frases.some((f) => f.includes('rapida([5, 2, 8, 1, 6]) chama rapida([2, 1])')), `vetor da chamada (${onde}): a frase diz o que há nele`, frases.filter((f) => / chama /.test(f)));
}
{
  const [{ cenas }] = await cenasDe(`funcao maior(v: inteiro[], de: inteiro): inteiro {
    se de == v.tamanho() - 1 { retorna v[de]; }
    var resto = maior(v, de + 1);
    retorna v[de] > resto ? v[de] : resto;
}
escreva(maior([3, 9, 4, 7], 0));
`);
  const chamam = cenas.map((c) => c.ev.frase.join('')).filter((f) => /^maior.* chama /.test(f)).slice(1);
  confere(chamam.length && chamam.every((f) => !f.includes('[')), 'o mesmo vetor em todas as chamadas: os números dele não se repetem', chamam);
}

// árvore de chamadas que não cabe inteira: o título diz quantas ficaram de fora
for (const { onde, cenas } of await cenasDe(`var mapa = [
    ["A", ".", ".", "."],
    ["B", ".", "A", "."],
    [".", "D", "B", "."],
    [".", ".", ".", "B"]
];
funcao livre(l: inteiro, c: inteiro, cor: texto): logico {
    para i em 0..4 {
        se mapa[l][i] == cor ou mapa[i][c] == cor { retorna falso; }
    }
    retorna verdadeiro;
}
funcao pinta(casa: inteiro): logico {
    se casa == 16 { retorna verdadeiro; }
    var l, c = casa / 4, casa % 4;
    se mapa[l][c] != "." { retorna pinta(casa + 1); }
    para cada cor em "ABCD" {
        se livre(l, c, texto(cor)) {
            mapa[l][c] = texto(cor);
            se pinta(casa + 1) { retorna verdadeiro; }
            mapa[l][c] = ".";
        }
    }
    retorna falso;
}
escreva(pinta(0));
`)) {
  let feitas = 0;
  const mudas = [];
  let ditas = 0;
  for (const c of cenas) {
    if (/ chama pinta\(/.test(c.ev.frase[0])) feitas++;
    const titulo = chavesDe(c, /^chamadas$/)[0]?.[1].texto;
    if (!titulo) continue;
    const vistas = chavesDe(c, /^chamada:\d+$/).length;
    const fora = Number(/mais (\d+)/.exec(titulo)?.[1] ?? 0);
    if (fora) ditas++;
    if (Math.abs(feitas - vistas - fora) > 1) mudas.push([feitas, vistas, titulo]);
  }
  confere(ditas > 20 && !mudas.length, `chamadas de fora (${onde}): o desenho diz quantas são`, [ditas, mudas.slice(0, 4)]);
}

// o vértice de agora num campo de objeto marca o nó, e a enumeração de cada nó vai do lado dele
for (const { onde, cenas } of await cenasDe(`enumeracao Marca { Nova, Vista }
classe Robo { casa: inteiro = 0; passos: inteiro = 0; }
var ruas = [[1, 3], [2], [4], [4], []];
var marcas = [Marca.Nova para cada _r em ruas];
var bot = novo Robo();
var pilha = [0];
enquanto pilha.tamanho() > 0 {
    bot.casa = pilha.removerUltimo();
    se marcas[bot.casa] == Marca.Vista { continua; }
    marcas[bot.casa] = Marca.Vista;
    bot.passos += 1;
    para cada v em ruas[bot.casa] { pilha.adicionar(v); }
}
escreva(bot.passos);
`)) {
  const marcados = new Set(cenas.flatMap((c) => chavesDe(c, /^vertice:.*bot\.casa$/).map(([, a]) => `${Math.round(a.x)},${Math.round(a.y)}`)));
  confere(marcados.size > 3, `campo que guarda o vértice (${onde}): o nome dele anda pelos nós`, [...marcados]);
  const vistos = cenas.at(-1).ev.para.passo.desenhos.find((d) => d.forma === 'grafo')?.pintura?.vistos ?? [];
  confere(vistos.length === 5, `enumeração por vértice (${onde}): o nó que mudou de valor muda de cor`, vistos);
}

// o maior e o menor inteiro da linguagem são ditos pelo nome, e o número vizinho continua inteiro
for (const { onde, cenas } of await cenasDe(`var menor = [inteiro.maximo, inteiro.minimo, 9223372036854775806];
menor[0] = 4;
escreva(menor[0]);
`)) {
  const escritos = chavesDe(cenas[0], /^(peca|valor)/).map(([, a]) => a.texto ?? '');
  confere(['máximo', 'mínimo'].every((t) => escritos.includes(t)) && escritos.some((t) => t.startsWith('92')), `inteiro.maximo (${onde}): escrito curto na casa`, escritos);
}

// vértices numerados por linhas de um tabuleiro: o zero fica no alto à esquerda; numa roda, nada muda
{
  const grade = `var perto: inteiro[][] = [];
para c em 0..9 {
    var vs: inteiro[] = [];
    se c % 3 > 0 { vs.adicionar(c - 1); }
    se c % 3 < 2 { vs.adicionar(c + 1); }
    se c >= 3 { vs.adicionar(c - 3); }
    se c < 6 { vs.adicionar(c + 3); }
    perto.adicionar(vs);
}
var visto = vetor(9, falso);
var fila = [4];
visto[4] = verdadeiro;
enquanto fila.tamanho() > 0 {
    var u = fila.remover(0);
    para cada w em perto[u] { se nao visto[w] { visto[w] = verdadeiro; fila.adicionar(w); } }
}
escreva(visto);
`;
  for (const { onde, cenas } of await cenasDe(grade)) {
    const nos = Object.fromEntries(chavesDe(cenas.at(-3), /^cena:\d+:gv\d+#0$/).map(([, a]) => [a.texto, a]));
    const certo = Object.keys(nos).length === 9 && [0, 1, 2, 3, 4, 5, 6, 7, 8].every((i) => (i % 3 === 0 || nos[i].x > nos[i - 1].x + 10) && (i < 3 || nos[i].y > nos[i - 3].y + 10) && (i % 3 === 0 || perto(nos[i].y, nos[i - 1].y)));
    confere(certo, `grade numerada (${onde}): as casas em ordem de leitura`, Object.entries(nos).map(([k, a]) => [k, Math.round(a.x), Math.round(a.y)]));
  }
  const [{ cenas }] = await cenasDe(`var roda = [[1, 5], [0, 2], [1, 3], [2, 4], [3, 5], [4, 0]];
var visto = vetor(6, falso);
funcao anda(u: inteiro) { visto[u] = verdadeiro; para cada w em roda[u] { se nao visto[w] { anda(w); } } }
anda(0);
escreva(visto);
`);
  confere(!cenas.some((c) => c.ev.para.passo.desenhos.some((d) => d.emOrdem)), 'roda de vértices: não é uma grade');
}

// nome com par de números vira ponto, e a ligação entre os dois comparados aparece; começo e fim de uma aula não são lugar
for (const { onde, cenas } of await cenasDe(`funcao longe(p: (inteiro, inteiro), q: (inteiro, inteiro)): inteiro {
    var dx, dy = p.0 - q.0, p.1 - q.1;
    retorna dx * dx + dy * dy;
}
var bases = {"farol": (0, 3), "porto": (4, 0), "ilha": (7, 5), "praia": (2, 6)};
var perto_ = 999;
para cada nome em ["farol", "ilha", "praia"] {
    var d = longe(bases["porto"], bases[nome]);
    se d < perto_ { perto_ = d; }
}
escreva(perto_);
`)) {
  const planos = cenas.filter((c) => c.ev.para.passo.desenhos.length && chavesDe(c, /^plano/).length);
  const nomes = new Set(planos.flatMap((c) => chavesDe(c, /^plano/).map(([, a]) => a.texto ?? '')));
  confere(['farol', 'porto', 'ilha', 'praia'].every((n) => [...nomes].some((t) => t.includes(n))), `lugares num dicionário (${onde}): cada nome é um ponto`, [...nomes]);
}
{
  const [{ cenas }] = await cenasDe(`var aulas = {"arte": (8, 10), "canto": (9, 12), "judo": (13, 14)};
var total = 0;
para cada (nome, h) em aulas { total += h.1 - h.0; }
escreva(total);
`);
  confere(!cenas.some((c) => chavesDe(c, /^plano/).length), 'começo e fim num dicionário: não viram ponto');
}

// chave de dicionário feita de um par: escrita inteira, separada do valor
for (const { onde, cenas } of await cenasDe(`var custo: dicionario<(inteiro, inteiro), inteiro> = {};
para i em 0..3 { para j em i..3 { custo[(i, j)] = i * 10 + j; } }
custo[(2, 2)] = 100;
escreva(custo[(1, 2)]);
`)) {
  const textos = chavesDe(cenas.at(-1), /./).map(([, a]) => a.texto ?? '');
  const faltam = ['(0, 0)', '(1, 2)', '(2, 2)'].filter((t) => !textos.some((x) => x === t));
  confere(!faltam.length, `chave com dois valores (${onde}): nenhuma cortada`, textos);
}

// muitos cartões no telefone: sai o que nunca muda, e o que muda e o nome ficam; com poucos, nada sai
for (const [quantos, saem] of [[9, true], [4, false]]) {
  const nomes = ['ana', 'bia', 'caio', 'davi', 'eva', 'ivo', 'lia', 'noe', 'rui'].slice(0, quantos);
  const [, { cenas }] = await cenasDe(`classe Vaga { local: texto; andar: inteiro; construtor(local: texto, andar: inteiro) { isto.local = local; isto.andar = andar; } }
classe Carro { dono: texto; placa: inteiro; cor: texto; voltas: inteiro = 0; onde: Vaga; construtor(dono: texto, placa: inteiro, cor: texto, onde: Vaga) { isto.dono = dono; isto.placa = placa; isto.cor = cor; isto.onde = onde; } }
var fundo = novo Vaga("fundo", 2);
${nomes.map((n, i) => `var ${n} = novo Carro("${n}", ${700 + i}, "azul", fundo);`).join('\n')}
${nomes.map((n) => `${n}.voltas += 1;`).join('\n')}
escreva(ana.voltas);
`);
  const textos = chavesDe(cenas.at(-1), /./).map(([, a]) => a.texto ?? '');
  confere(textos.includes('placa') !== saem && textos.includes('voltas') && textos.includes('dono'), `${quantos} cartões no telefone: ${saem ? 'só o que muda e o nome' : 'todos os campos'}`, textos.slice(0, 40));
}

// o número ao lado do vértice é o do vetor na casa daquele vértice, mesmo quando o dicionário o conheceu por último
for (const [veio, codigo] of [['de trás para a frente', `var folego = [12, 7, 30, 9, 21];
var antes: dicionario<inteiro, inteiro> = {:};
funcao desce(degrau: inteiro): inteiro {
    se degrau == 0 { antes[0] = 0; retorna folego[0]; }
    antes[degrau] = degrau - 1;
    retorna folego[degrau] + desce(degrau - 1);
}
escreva(desce(4));
var onde = 4;
enquanto onde > 0 { onde = antes[onde]; escreva(folego[onde]); }
`], ['com vizinhos', `var viz: dicionario<inteiro, inteiro[]> = {2: [0, 3], 0: [2, 1], 3: [2], 1: [0]};
var altura = [5, 80, 41, 17];
var fila = [2];
var visto = [falso, falso, verdadeiro, falso];
enquanto fila.tamanho() > 0 {
    var c = fila.removerPrimeiro();
    altura[c] += 1;
    para cada v em viz[c] { se nao visto[v] { visto[v] = verdadeiro; fila.adicionar(v); } }
}
escreva(altura);
`]]) for (const { onde, cenas } of await cenasDe(codigo)) {
  const errados = cenas.flatMap((c) => {
    const s = c.ev.para.passo;
    return [...c.atores].flatMap(([k, a]) => {
      const no = /\.r\d+$/.test(k) && c.atores.get(k.replace(/\.r\d+$/, ''));
      const [, nome, t] = no ? (/^(folego|altura) (-?\d+)$/.exec(a.texto) ?? []) : [];
      return nome && s.montao[refDe(s, nome)].itens[Number(no.texto)].texto !== t ? [`${no.texto}: ${a.texto}`] : [];
    });
  });
  confere(!errados.length, `nota do vértice (${veio}, ${onde}): é a casa daquele número`, errados.slice(0, 5));
}

// na volta de uma função, o nome continua no nó da posição que a variável diz, também quando a raiz é a casa 1
for (const [base, codigo] of [[1, `var m = [0, 3, 9, 8, 5, 2, 7];
funcao poe(onde: inteiro, quanto: inteiro) { m[onde] = quanto; }
funcao desce(k: inteiro, ate_: inteiro) {
    var x = m[k];
    enquanto 2 * k <= ate_ {
        var g = 2 * k;
        se g < ate_ e m[g + 1] > m[g] { g += 1; }
        se x >= m[g] { sustar; }
        poe(k, m[g]);
        k = g;
    }
    poe(k, x);
}
desce(1, 6);
m[1] = 1;
desce(1, 6);
escreva(m[1]);
`], [0, `var m = [9, 8, 5, 2, 7];
funcao troca(a: inteiro, b: inteiro) { var t = m[a]; m[a] = m[b]; m[b] = t; }
funcao sobe(k: inteiro) {
    enquanto k > 0 e m[(k - 1) / 2] < m[k] {
        troca(k, (k - 1) / 2);
        k = (k - 1) / 2;
    }
}
m.adicionar(6);
sobe(5);
m.adicionar(10);
sobe(6);
escreva(m[0]);
`]]) {
  const [{ cenas }] = await cenasDe(codigo);
  const errados = cenas.flatMap((c, i) => {
    const s = c.ev.para.passo;
    const d = s.desenhos.find((x) => x.forma === 'árvore' && x.cena);
    return (d?.apontam ?? []).flatMap(([nome, no]) => {
      const v = s.quadros.at(-1).variaveis.find((x) => x.nome === nome)?.valor;
      const [certo, la] = [v?.tipo === 'inteiro' && s.montao[refDe(s, 'm')].itens[Number(v.texto)]?.texto, d.cena.pecas.find((q) => q.chave === no)?.texto];
      return certo && certo !== la ? [`${i + 1} ${nome}=${v.texto} em ${la}, e ali há ${certo}`] : [];
    });
  });
  confere(cenas.some((c) => c.ev.para.passo.desenhos.some((d) => d.apontam?.some(([n]) => n === 'k'))) && !errados.length, `monte com a raiz na casa ${base}: cada nome no nó da posição dele`, errados.slice(0, 5));
}

// a corrente de um balde no telefone: o nome fica embaixo do objeto que ele guarda, e entre dois objetos há uma seta
{
  const cenas = (await cenasDe(`classe Peca { cor: texto; n: inteiro; outra: Peca? = nulo; construtor(cor: texto, n: inteiro) { isto.cor = cor; isto.n = n; } }
var caixas: (Peca?)[] = vetor(3, nulo);
funcao guarda(cor: texto, n: inteiro) {
    var nova = novo Peca(cor, n);
    nova.outra = caixas[n % 3];
    caixas[n % 3] = nova;
}
funcao busca(cor: texto, n: inteiro): inteiro {
    var anda = caixas[n % 3];
    enquanto anda != nulo {
        se anda!.cor == cor { retorna anda!.n; }
        anda = anda!.outra;
    }
    retorna -1;
}
guarda("vermelha", 3);
guarda("amarela", 6);
guarda("laranja", 9);
guarda("violeta", 12);
guarda("branca", 4);
escreva(busca("vermelha", 3));
escreva(busca("branca", 4));
`)).at(-1).cenas;
  const errados = cenas.flatMap((c, i) => {
    const nome = [...c.atores].find(([k]) => /^cena:\d+:nome:anda$/.test(k))?.[1];
    const ref = refDe(c.ev.para.passo, 'anda');
    const nos = chavesDe(c, /^cena:\d+:o\d+$/);
    if (!nome || ref === undefined || !nos.length) return [];
    const perto = nos.sort(([, a], [, b]) => Math.hypot(a.x - nome.x, a.y - nome.y) - Math.hypot(b.x - nome.x, b.y - nome.y))[0][0];
    return perto.endsWith(`:o${ref}`) ? [] : [`${i + 1}: ${perto}, e é o${ref}`];
  });
  const u = cenas.at(-1);
  confere(!errados.length, 'corrente de um balde no telefone: o nome fica embaixo do objeto dele', errados.slice(0, 5));
  confere(chavesDe(u, /^cena:\d+:o\d+\.l$/).filter(([, a]) => a.seta).length >= 3, 'corrente de um balde no telefone: uma seta entre os objetos', chavesDe(u, /\.l$/).map(([k]) => k));
}

// o vértice que perde a última ligação continua no grafo da lista, e o grafo acaba quando a lista esvazia
for (const { onde, cenas } of await cenasDe(`var ligacoes = [[0, 1], [1, 2], [2, 3], [3, 4]];
funcao pontas(xs: inteiro[][]): inteiro { var s = 0; para cada x em xs { s += x[0] + x[1]; } retorna s; }
enquanto ligacoes.tamanho() > 0 {
    escreva(pontas(ligacoes));
    ligacoes.removerUltimo();
}
`)) {
  const quantos = cenas.map((c) => [c.ev.para.passo.montao[refDe(c.ev.para.passo, 'ligacoes')]?.itens.length ?? 0, chavesDe(c, /^cena:\d+:gv\d+#0$/).length]);
  const com = quantos.filter(([, n]) => n);
  confere(!com.length || (com.every(([, n]) => n === 5) && !quantos.some(([l, n]) => !l && n)), `lista de ligações que encolhe (${onde}): os cinco vértices continuam enquanto há ligação`, quantos);
}

// na linha que tira da fila, a variável ainda está no vértice de antes
for (const { onde, cenas } of await cenasDe(`var rua = [[1, 2], [0, 3], [0], [1]];
funcao longe(ini: inteiro): inteiro {
    var visto = vetor(4, falso);
    visto[ini] = verdadeiro;
    var espera = [ini];
    var casa = ini;
    enquanto espera.tamanho() > 0 {
        casa = espera.removerPrimeiro();
        para cada w em rua[casa] { se nao visto[w] { visto[w] = verdadeiro; espera.adicionar(w); } }
    }
    retorna casa;
}
escreva(longe(2));
`)) {
  const errados = cenas.flatMap((c, i) => {
    const s = c.ev.para.passo;
    const v = s.quadros.at(-1).variaveis.find((x) => x.nome === 'casa')?.valor.texto;
    const nome = [...c.atores].find(([k]) => /^vertice:\d+:casa$/.test(k))?.[1];
    const la = nome && chavesDe(c, /^cena:\d+:gv\d+#0$/).map(([, a]) => a).sort((a, b) => Math.hypot(a.x - nome.x, a.y - nome.y) - Math.hypot(b.x - nome.x, b.y - nome.y))[0];
    return la && v !== undefined && la.texto !== v ? [`${i + 1}: casa=${v} junto do ${la.texto}`] : [];
  });
  confere(cenas.some((c) => chavesDe(c, /^vertice:\d+:casa$/).length) && !errados.length, `variável num vértice (${onde}): no meio da linha, ainda no de antes`, errados.slice(0, 5));
}

// quem o programa tirou não volta no fim, e o nome de quem ainda aponta continua; por quem o laço só passou, sim
for (const [volta, codigo] of [[false, `classe Prato { cor: texto; baixo: Prato?; construtor(cor: texto, baixo: Prato?) { isto.cor = cor; isto.baixo = baixo; } }
var topo: Prato? = nulo;
para cada c em ["azul", "bege", "roxo"] { topo = novo Prato(c, topo); }
funcao lava() { se var t = topo { topo = t.baixo; escreva(t.cor); } }
lava();
escreva("fim");
`], [true, `classe Vagao { carga: texto; atras: Vagao?; construtor(carga: texto, atras: Vagao?) { isto.carga = carga; isto.atras = atras; } }
var trem: Vagao? = nulo;
para cada c em ["soja", "milho", "ferro"] { trem = novo Vagao(c, trem); }
var cauda = trem!.atras!.atras;
enquanto trem != nulo { escreva(trem!.carga); trem = trem!.atras; }
`]]) for (const { onde, cenas } of await cenasDe(codigo)) {
  const nos = (c) => chavesDe(c, /^(cena:\d+:o\d+|no:\d+)$/).length;
  const u = cenas.at(-1);
  confere(nos(u) === (volta ? 3 : 2), `cena do fim (${onde}): ${volta ? 'o laço só passou pelos nós, e eles continuam' : 'o nó que saiu não volta'}`, nos(u));
  confere(volta || chavesDe(u, /nome:topo$/).length === 1, `cena do fim (${onde}): quem ainda aponta continua com o nome`, chavesDe(u, /nome:/).map(([k]) => k));
}

// o cartão aceso traz com ele as casas do vetor que mora nele
{
  const codigo = `enumeracao Canteiro { Vaso(agua: inteiro), Horta(filas: inteiro[]) }
funcao pior(c: Canteiro): inteiro {
    escolha c { caso Vaso(a): retorna a; caso Horta(fs): retorna fs.minimo(); }
}
var h = Canteiro.Horta([4, 1, 6]);
escreva(pior(h));
escreva(pior(Canteiro.Vaso(3)));
`;
  for (const { onde, tela, arranjo, cenas } of await cenasDe(codigo)) {
    const c = cenas.find((x) => /^c é Horta/.test(x.ev.frase.join('')));
    const t = c ? m.quadro(arranjo, c.ev, 0.8, codigo.split('\n')[c.ev.linha - 1], { tema: m.TEMAS.escuro, tela, medir }) : [];
    const tapados = t.flatMap((x, i) => (x.o === 'txt' && /^[416]$/.test(x.s) && t.slice(i).some((r) => r.o === 'ret' && r.a > 0.5 && x.x > r.x && x.x < r.x + r.w && x.y > r.y && x.y < r.y + r.h) ? [x.s] : []));
    confere(c && !tapados.length, `cartão aceso (${onde}): as casas dele continuam à vista`, tapados);
  }
}

// uma estrutura dentro de outra, com os dados em campos de objetos: o que decide fica à vista, ligado ao dono
{
  const textos = (c, re) => chavesDe(c, re).filter(([, a]) => a.alfa > 0.05).map(([, a]) => a.texto).filter(Boolean);
  const nosDe = (c) => chavesDe(c, /^cena:\d+:o\d+$/);
  // o nó que guarda um objeto escreve o campo que o programa compara ao andar pela lista
  for (const { onde, cenas } of await cenasDe(`classe Cliente { nome: texto; idade: inteiro; construtor(nome: texto, idade: inteiro) { isto.nome = nome; isto.idade = idade; } }
classe Vez { quem: Cliente; depois: Vez?; construtor(quem: Cliente) { isto.quem = quem; } }
var comeco: Vez? = nulo;
funcao chega(c: Cliente) {
    var n = novo Vez(c);
    se comeco == nulo ou comeco!.quem.idade < c.idade { n.depois = comeco; comeco = n; retorna; }
    var v = comeco!;
    enquanto v.depois != nulo e v.depois!.quem.idade >= c.idade { v = v.depois!; }
    n.depois = v.depois;
    v.depois = n;
}
chega(novo Cliente("Lia", 40));
chega(novo Cliente("Davi", 71));
chega(novo Cliente("Noa", 55));
escreva(comeco!.quem.nome);
`)) {
    const c = cenas.find((x) => /menor que 55|40 é maior ou igual a 55/.test(x.ev.frase.join('')));
    confere(c && textos(c, /^cena:/).some((t) => /idade 40/.test(t)), `objeto num nó de lista (${onde}): a idade que decide o lugar aparece no nó`, c && textos(c, /^cena:/));
  }
  // a lista que mora num nó da árvore é desenhada desde a cabeça, com o nome do dono, e fica até o fim
  for (const { onde, cenas } of await cenasDe(`classe Nota { dia: inteiro; antes: Nota?; construtor(dia: inteiro, antes: Nota?) { isto.dia = dia; isto.antes = antes; } }
classe Livro {
    titulo: texto; menor: Livro?; maior: Livro?; saidas: Nota?;
    construtor(titulo: texto) { isto.titulo = titulo; }
}
var estante: Livro? = nulo;
funcao guarda(n: Livro?, titulo: texto): Livro {
    se n == nulo { retorna novo Livro(titulo); }
    se titulo < n!.titulo { n!.menor = guarda(n!.menor, titulo); }
    senao { n!.maior = guarda(n!.maior, titulo); }
    retorna n!;
}
funcao acha(titulo: texto): Livro? {
    var n = estante;
    enquanto n != nulo e n!.titulo != titulo { n = se titulo < n!.titulo { n!.menor } senao { n!.maior }; }
    retorna n;
}
funcao empresta(titulo: texto, dia: inteiro) {
    var l = acha(titulo)!;
    l.saidas = novo Nota(dia, l.saidas);
}
para cada t em ["iara", "dom", "sagarana"] { estante = guarda(estante, t); }
empresta("dom", 3);
empresta("dom", 9);
empresta("sagarana", 12);
var s = acha("dom")!.saidas;
enquanto s != nulo { escreva(s!.dia); s = s!.antes; }
`)) {
    const u = cenas.at(-1);
    confere(textos(u, /./).includes('dom.saidas') && ['9', '3'].every((t) => nosDe(u).some(([, a]) => a.texto === t)), `lista presa a um nó da árvore (${onde}): com o dono e inteira`, textos(u, /nome:|^cena:/));
  }
  // o objeto que guarda um vértice num campo está nele, e a porta diz o rumo de cada lado
  for (const { onde, cenas } of await cenasDe(`classe Comodo { nome: texto; saidas: Passagem[] = []; construtor(nome: texto) { isto.nome = nome; } }
classe Passagem { rumo: texto; leva: Comodo; construtor(rumo: texto, leva: Comodo) { isto.rumo = rumo; isto.leva = leva; } }
classe Robo {
    aqui: Comodo;
    construtor(aqui: Comodo) { isto.aqui = aqui; }
    anda(rumo: texto) {
        para cada s em isto.aqui.saidas {
            se s.rumo == rumo { isto.aqui = s.leva; retorna; }
        }
        escreva("parede");
    }
}
const sala = novo Comodo("sala");
const copa = novo Comodo("copa");
const quarto = novo Comodo("quarto");
sala.saidas.adicionar(novo Passagem("direita", copa));
copa.saidas.adicionar(novo Passagem("esquerda", sala));
sala.saidas.adicionar(novo Passagem("frente", quarto));
quarto.saidas.adicionar(novo Passagem("tras", sala));
var r = novo Robo(sala);
r.anda("direita");
r.anda("frente");
r.anda("esquerda");
r.anda("frente");
escreva(r.aqui.nome);
`)) {
    const u = cenas.at(-1);
    const nome = chavesDe(u, /^vertice:\d+:r\.aqui$/)[0]?.[1];
    const la = nome && nosDe(u).map(([, a]) => a).sort((a, b) => Math.hypot(a.x - nome.x, a.y - nome.y) - Math.hypot(b.x - nome.x, b.y - nome.y))[0];
    confere(la?.texto === 'quarto', `campo que aponta para um vértice (${onde}): o nome está no vértice`, la?.texto);
    const rumos = textos(u, /^cena:\d+:o\d+>o\d+\.[ab]$/).sort();
    confere(rumos.join() === 'direita,esquerda,frente,tras', `objeto no meio da ligação (${onde}): o rumo de cada lado está escrito`, rumos);
  }
  // com um número só na ligação, continua o peso no meio dela
  for (const { onde, cenas } of await cenasDe(`classe Cidade { nome: texto; rotas: Rota[] = []; construtor(nome: texto) { isto.nome = nome; } }
classe Rota { para_: Cidade; km: inteiro; construtor(para_: Cidade, km: inteiro) { isto.para_ = para_; isto.km = km; } }
const a = novo Cidade("Apodi");
const b = novo Cidade("Bacabal");
const c = novo Cidade("Caico");
a.rotas.adicionar(novo Rota(b, 40));
b.rotas.adicionar(novo Rota(c, 15));
a.rotas.adicionar(novo Rota(c, 70));
var total = 0;
var onde = a;
enquanto nao onde.rotas.vazio() {
    var r = onde.rotas[0];
    total += r.km;
    onde = r.para_;
}
escreva(total);
`)) {
    const u = cenas.at(-1);
    confere(textos(u, /\.w$/).sort().join() === '15,40,70' && !chavesDe(u, /^cena:\d+:o\d+>o\d+\.[ab]$/).length, `peso da ligação (${onde}): só o número, no meio`, textos(u, /\.w$/));
  }
  // dividir e juntar com registros: cada cartão da árvore de chamadas diz quem está no pedaço
  for (const { onde, cenas } of await cenasDe(`registro Jogo { nome: texto; ano: inteiro; }
funcao une(a: Jogo[], b: Jogo[]): Jogo[] {
    var r: Jogo[] = [];
    enquanto nao a.vazio() e nao b.vazio() {
        se a[0].ano <= b[0].ano { r.adicionar(a.remover(0)); } senao { r.adicionar(b.remover(0)); }
    }
    retorna r + a + b;
}
funcao porAno(xs: Jogo[]): Jogo[] {
    se xs.tamanho() < 2 { retorna xs; }
    var k = xs.tamanho() / 2;
    retorna une(porAno(xs.fatiar(0, k)), porAno(xs.fatiar(k, xs.tamanho())));
}
var js = [Jogo("Pong", 1972), Jogo("Doom", 1993), Jogo("Zelda", 1986), Jogo("Tetris", 1984)];
para cada j em porAno(js) { escreva(j.nome); }
`)) {
    const u = cenas.at(-1);
    const ditos = textos(u, /^(texto:)?chamada:/);
    confere(ditos.includes('Tetris Zelda') && ditos.includes('Pong Doom'), `árvore de chamadas com registros (${onde}): os nomes de cada pedaço`, ditos);
  }
  // o nó montado na volta da recursão aparece antes de alguém guardar a lista
  for (const { onde, cenas } of await cenasDe(`classe Elo { v: inteiro; prox: Elo?; construtor(v: inteiro, prox: Elo? = nulo) { isto.v = v; isto.prox = prox; } }
funcao costura(a: Elo?, b: Elo?): Elo? {
    se a == nulo { retorna b; }
    retorna novo Elo(a!.v, costura(b, a!.prox));
}
var x = novo Elo(1, novo Elo(3));
var y = novo Elo(2, novo Elo(4));
var t = costura(x, y);
enquanto t != nulo { escreva(t!.v); t = t!.prox; }
`)) {
    const c = cenas.find((x) => /recebe o resultado Elo 2/.test(x.ev.frase.join('')));
    confere(c && nosDe(c).length > 4, `nó devolvido na volta (${onde}): já está na cena, com o que vem depois dele`, c && nosDe(c).map(([, a]) => a.texto));
  }
  // o objeto que saiu da estrutura e está numa variável mostra o campo que o programa muda nele
  for (const { onde, cenas } of await cenasDe(`classe Massa {
    nome: texto; peso: inteiro; resta: inteiro;
    construtor(nome: texto, peso: inteiro, resta: inteiro) { isto.nome = nome; isto.peso = peso; isto.resta = resta; }
}
classe Balcao {
    v: Massa[] = [];
    poe(m: Massa) {
        isto.v.adicionar(m);
        var i = isto.v.tamanho() - 1;
        enquanto i > 0 e isto.v[i].peso > isto.v[(i - 1) / 2].peso { isto.v.trocar(i, (i - 1) / 2); i = (i - 1) / 2; }
    }
    pega(): Massa {
        isto.v.trocar(0, isto.v.tamanho() - 1);
        var m = isto.v.removerUltimo();
        var i = 0;
        enquanto 2 * i + 1 < isto.v.tamanho() {
            var f = 2 * i + 1;
            se f + 1 < isto.v.tamanho() e isto.v[f + 1].peso > isto.v[f].peso { f += 1; }
            se isto.v[f].peso <= isto.v[i].peso { retorna m; }
            isto.v.trocar(i, f);
            i = f;
        }
        retorna m;
    }
}
var b = novo Balcao();
b.poe(novo Massa("broa", 4, 2));
b.poe(novo Massa("sonho", 9, 1));
b.poe(novo Massa("rosca", 6, 2));
enquanto nao b.v.vazio() {
    var agora = b.pega();
    agora.resta -= 1;
    se agora.resta > 0 { b.poe(agora); } senao { escreva(agora.nome); }
}
`)) {
    const c = cenas.find((x) => /^agora\.resta (muda|passa|agora)|resta/.test(x.ev.frase.join('')) && textos(x, /./).some((t) => /^peso \d+, resta \d+$/.test(t)));
    confere(c, `variável com um objeto (${onde}): os campos que o programa usa aparecem`, textos(cenas[Math.floor(cenas.length / 2)], /caixa|texto/));
  }
  // somada dentro da conta do índice, a variável é um número à parte, e não um ponteiro
  for (const { onde, cenas } of await cenasDe(`var casas: texto[] = ["", "", "", "", "", "", ""];
funcao poe(c: texto) {
    var h = c.tamanho() * 3 % casas.tamanho();
    var tenta = 0;
    enquanto casas[(h + tenta) % casas.tamanho()] != "" { tenta += 1; }
    casas[(h + tenta) % casas.tamanho()] = c;
}
para cada c em ["uva", "figo", "kiwi", "caju", "lima"] { poe(c); }
escreva(casas);
`)) confere(cenas.every((c) => !chavesDe(c, /^indice:.*:tenta$/).length) && cenas.some((c) => chavesDe(c, /^indice:.*:h$/).length), `variável dentro da conta do índice (${onde}): não aponta para casa nenhuma`);
  // cada caso da enumeração diz o nome dele na pilha
  for (const { onde, cenas } of await cenasDe(`enumeracao Gesto { Pinta(cor: texto), Apaga(quantos: inteiro), Gira }
var feitos: Gesto[] = [];
feitos.empilhar(Gesto.Pinta("azul"));
feitos.empilhar(Gesto.Gira);
feitos.empilhar(Gesto.Apaga(2));
enquanto nao feitos.vazio() {
    escolha feitos.removerUltimo() {
        caso Pinta(c): escreva("tira", c);
        caso Apaga(q): escreva("volta", q);
        caso Gira: escreva("desvira");
    }
}
`)) {
    const c = cenas.find((x) => /Apaga/.test(x.ev.frase.join('')));
    confere(c && ['Pinta azul', 'Gira'].every((t) => textos(c, /./).some((x) => x.startsWith(t))), `enumeração numa pilha (${onde}): o nome do caso fica inteiro`, c && textos(c, /./));
  }
}

// quando falta espaço, encurta a ligação, não a letra; e o que tem espaço de sobra fica como estava
/** O tamanho, em px da tela, de uma letra deste tamanho na cena. */
const naTelaDe = ({ tela, tam, camera }) => { const v = m.vistaDe(tela); return tam * Math.min(v.w / camera.w, v.h / camera.h) * tela.aumento; };
/** O vão entre dois vértices vizinhos, em tamanhos de vértice. */
const soltura = (c) => {
  const nos = chavesDe(c, /^cena:\d+:(gv\d+#0|o\d+)$/).map(([, a]) => a);
  const vaos = nos.map((a) => Math.min(...nos.filter((b) => b !== a).map((b) => Math.hypot(a.x - b.x, a.y - b.y))) / a.h);
  return vaos.sort((a, b) => a - b)[vaos.length >> 1];
};
{
  const cheia = await cenasDe(`var ruas: vetor<(inteiro, inteiro)[]> = [[(1, 14), (2, 25)], [(3, 31), (4, 12)], [(4, 18), (5, 27)], [(6, 11)], [(6, 16), (7, 22)], [(7, 19)], [(8, 33)], [(8, 15)], []];
var zona = ["norte", "norte", "sul", "leste", "sul", "oeste", "leste", "sul", "norte"];
var chegou = vetor(9, 999);
var veio = vetor(9, -1);
chegou[0] = 0;
var vez = [0];
var passei = vetor(9, falso);
enquanto vez.tamanho() > 0 {
    var r = vez.removerPrimeiro();
    passei[r] = verdadeiro;
    escreva(zona[r], chegou[r]);
    para cada (w, metros) em ruas[r] {
        se chegou[r] + metros < chegou[w] { chegou[w] = chegou[r] + metros; veio[w] = r; vez.adicionar(w); }
    }
}
escreva(chegou[8]);
`);
  const sozinha = await cenasDe(`var ruas: vetor<(inteiro, inteiro)[]> = [[(1, 14), (2, 25)], [(3, 31), (4, 12)], [(4, 18), (5, 27)], [(6, 11)], [(6, 16), (7, 22)], [(7, 19)], [(8, 33)], [(8, 15)], []];
var passei = vetor(9, falso);
funcao anda(r: inteiro) { passei[r] = verdadeiro; para cada (w, metros) em ruas[r] { se nao passei[w] { anda(w); } } }
anda(0);
`);
  const medidas = (xs, onde) => {
    const { tela, cenas } = xs.find((x) => x.onde === onde);
    const c = cenas[cenas.length >> 1];
    return { solta: soltura(c), letra: Math.min(...chavesDe(c, /^cena:\d+:gv\d+#0$/).map(([, a]) => naTelaDe({ tela, tam: a.tam, camera: c.camera }))) };
  };
  for (const [onde, minimo] of [['telefone', 9], ['computador', 15]]) {
    const { letra } = medidas(cheia, onde);
    confere(letra >= minimo, `grafo com a tela cheia (${onde}): as ligações encurtam antes da letra`, letra);
  }
  const [apertada, larga] = [cheia, sozinha].map((xs) => medidas(xs, 'computador').solta);
  confere(apertada < larga * 0.9 && larga > 2.2, 'grafo sozinho no computador: as ligações continuam compridas', [apertada, larga]);
}

// um dicionário de funções só diz as chaves, que é por onde se escolhe; um de contas continua com os valores
for (const [funcoes, codigo] of [[true, `var tarifas = {
    "meia": (v: inteiro) => { var x = v / 2; se x < 3 { x = 3; } retorna x; },
    "idoso": (v: inteiro) => { var x = v; enquanto x > 4 { x -= 2; } retorna x - 4; },
    "cheia": (v: inteiro) => { var x = v; se x > 90 { x = 90; } retorna x; }
};
para cada t em ["meia", "cheia", "idoso"] { escreva(t, tarifas[t](11)); }
`], [false, `var tarifas = {"meia": 5, "idoso": 0, "cheia": 11};
para cada t em ["meia", "cheia", "idoso"] { escreva(t, tarifas[t]); }
`]]) for (const { onde, cenas } of await cenasDe(codigo)) {
  const textos = cenas.at(-2).atores;
  const dela = [...textos].filter(([k, a]) => /^(casa|peca|par|valor):/.test(k) && a.texto).map(([, a]) => a.texto);
  confere(dela.some((s) => s.includes('idoso')) && !dela.some((s) => s.includes('=>')), `dicionário ${funcoes ? 'de funções' : 'de contas'} (${onde}): as chaves, e nenhum corpo de função`, dela);
  confere(funcoes || dela.includes('11'), `dicionário de contas (${onde}): os valores continuam`, dela);
}

// a função que outra recebeu diz, no telefone, o que ela guarda, sem reticências; a curta aparece inteira
{
  const codigo = `tipo Antes = funcao(inteiro[], inteiro[]): inteiro;
funcao pela(faixa: inteiro): Antes { retorna (x: inteiro[], y: inteiro[]) => x[faixa] * 10 - y[faixa] * 10; }
funcao juntas(partes: Antes[]): Antes {
    retorna funcao(x: inteiro[], y: inteiro[]): inteiro {
        var t = 0;
        para cada f em partes { t += f(x, y); }
        retorna t;
    };
}
funcao primeiro(notas: inteiro[][], f: Antes): inteiro[] {
    var fica = notas[0];
    para cada linha em notas { se f(linha, fica) < 0 { fica = linha; } }
    retorna fica;
}
var turma = [[4, 7, 1], [9, 2, 5], [6, 8, 3]];
escreva(primeiro(turma, juntas([pela(1), pela(2)])));
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const vistos = new Set(cenas.flatMap((c) => [...c.atores].filter(([k]) => /:(corpo\.)?f(:\d+)?$/.test(k) || k === 'var:f').map(([, a]) => a.texto).filter(Boolean)));
    confere(onde !== 'telefone' || ([...vistos].some((s) => s.includes('faixa = 1')) && ![...vistos].some((s) => s.includes('…'))), `função recebida (${onde}): o que ela guarda, inteiro`, [...vistos]);
  }
}

// a lista de um laço que virou uma tira no telefone: dois itens inteiros em vez de três cortados
{
  const { cenas } = (await cenasDe(`classe Ponto { nome: texto; x: inteiro; antes: Ponto?; depois: Ponto?; construtor(nome: texto, x: inteiro) { isto.nome = nome; isto.x = x; isto.antes = nulo; isto.depois = nulo; } }
funcao poe(p: Ponto?, q: Ponto): Ponto {
    se p == nulo { retorna q; }
    se q.x < p!.x { p!.antes = poe(p!.antes, q); } senao { p!.depois = poe(p!.depois, q); }
    retorna p!;
}
var topo: Ponto? = nulo;
para cada (nome, x) em [("mirante", 50), ("ladeira", 20), ("coreto", 70), ("chafariz", 60), ("capela", 90), ("ponte", 10), ("moinho", 95)] { topo = poe(topo, novo Ponto(nome, x)); }
funcao fundo(p: Ponto?): inteiro { se p == nulo { retorna 0; } retorna 1 + maximo(fundo(p!.antes), fundo(p!.depois)); }
escreva(fundo(topo));
`)).find((x) => x.onde === 'telefone');
  const cortados = new Set(cenas.flatMap((c) => (chavesDe(c, /^recolhida:.*:nome$/).length ? chavesDe(c, /^peca:\d+:\d+$/).filter(([, a]) => a.texto.includes('…')).map(([, a]) => a.texto) : [])));
  confere(!cortados.size, 'tira da lista do laço no telefone: os pares aparecem inteiros', [...cortados]);
}

// um vetor de fichas tem uma forma só do começo ao fim, e o de listas continua com os baldes
for (const [fichas, codigo] of [[true, `classe Peca { nome: texto; prox: Peca?; construtor(nome: texto, prox: Peca?) { isto.nome = nome; isto.prox = prox; } }
var gavetas: vetor<Peca?> = vetor(4, nulo);
funcao poe(nome: texto) { var g = nome.tamanho() % 4; gavetas[g] = novo Peca(nome, gavetas[g]); }
para cada n em ["porca", "arruela", "prego", "bucha", "mola", "trinco"] { poe(n); }
escreva(gavetas[1]!.nome);
`], [false, `var gavetas: inteiro[][] = [[] para cada k em 0..4];
para cada n em [13, 4, 22, 9, 17, 30] { gavetas[n % 4].adicionar(n); }
para cada g em gavetas { escreva(g); }
`]]) for (const { onde, cenas } of await cenasDe(codigo)) {
  const formas = new Set(cenas.flatMap(({ ev: { para: { passo: p } } }) => p.desenhos.filter((d) => d.id === refDe(p, 'gavetas')).map((d) => d.forma)));
  confere(fichas ? formas.size === 1 : [...formas].some((f) => f !== 'vetor'), `gavetas de ${fichas ? 'fichas' : 'listas'} (${onde}): ${fichas ? 'uma forma só' : 'não viram um vetor comum'}`, [...formas]);
}

// a seta de uma casa até o cartão passa por fora da árvore, e não por dentro dela
{
  const codigo = `registro Senha { hora: inteiro; mesas: inteiro; }
classe Guiche {
    senhas: Senha[] = [];
    pega(s: Senha) {
        isto.senhas.adicionar(s);
        var k = isto.senhas.tamanho() - 1;
        enquanto k > 0 e isto.senhas[(k - 1) / 2].hora > isto.senhas[k].hora {
            isto.senhas[(k - 1) / 2], isto.senhas[k] = isto.senhas[k], isto.senhas[(k - 1) / 2];
            k = (k - 1) / 2;
        }
    }
}
classe Multa { quem: texto; valor: inteiro; construtor(quem: texto, valor: inteiro) { isto.quem = quem; isto.valor = valor; } }
var guiches: dicionario<texto, Guiche> = {:};
var multas: Multa[] = [];
para cada (nome, hora) em [("caixa", 9), ("gerente", 7), ("caixa", 4), ("caixa", 6), ("gerente", 3), ("caixa", 2)] {
    se nao guiches.contem(nome) { guiches[nome] = novo Guiche(); }
    guiches[nome].pega(Senha(hora, hora % 3));
    se hora % 2 == 1 { multas.adicionar(novo Multa(nome, hora * 5)); }
}
escreva(multas.tamanho());
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const passam = new Set();
    let vistas = 0;
    for (const c of cenas) {
      const nos = chavesDe(c, /^cena:\d+:(o\d+|hn?\d+|av\d+)/).filter(([, a]) => a.forma === 'disco' || a.forma === 'bloco').map(([, a]) => a);
      const setas = [...c.atores].filter(([k, a]) => a.forma === 'aresta' && a.pontos && !k.startsWith('cena:') && !k.startsWith('chamada'));
      if (!nos.length || !setas.length) continue;
      vistas++;
      for (const [k, a] of setas) if (a.pontos.slice(1).some(([x, y], i) => [0.2, 0.4, 0.6, 0.8].some((u) => nos.some((n) => Math.hypot(a.pontos[i][0] + (x - a.pontos[i][0]) * u - n.x, a.pontos[i][1] + (y - a.pontos[i][1]) * u - n.y) < n.w / 2)))) passam.add(k);
    }
    confere(vistas && !passam.size, `seta entre caixas (${onde}): por fora da árvore`, [vistas, [...passam]]);
  }
}

// o que entra enquanto a câmera ainda abre não aparece pela metade na beira da tela
{
  const codigo = `var a = 1;
var nomes = ["abacateiro", "bananeira", "cajueiro", "dendezeiro", "embaubeira", "figueira", "goiabeira"];
escreva(nomes[a]);
`;
  for (const { onde, tela, arranjo, cenas } of await cenasDe(codigo)) {
    const fora = cenas.flatMap(({ ev }) => [0.3, 0.5, 0.7].flatMap((u) => m.quadro(arranjo, ev, u, '', { tema: m.TEMAS.escuro, tela, medir, semLegenda: true }).filter((t) => t.o === 'txt' && t.a > 0.4 && t.al === 'c' && t.s.trim() && (t.x < 0 || t.x > tela.w)).map((t) => `${ev.tipo} ${u} ${t.s}`)));
    confere(!fora.length, `câmera que abre (${onde}): nada fora da tela`, fora.slice(0, 5));
  }
}

// os vetores do mesmo objeto lidos com o mesmo índice formam colunas, com a posição embaixo; dois que não andam juntos ficam cada um do seu jeito
for (const [juntos, codigo] of [[true, `classe Boletim {
    alunos: texto[] = ["Bia", "Leonardo", "Cris"];
    faltas: inteiro[] = [2, 11, 0];
    pior(): inteiro {
        var p = 0;
        para i em 1..3 { se isto.faltas[i] > isto.faltas[p] e isto.alunos[i] != "Cris" { p = i; } }
        retorna p;
    }
}
var b = novo Boletim();
escreva(b.alunos[b.pior()]);
`], [false, `classe Mural {
    avisos: texto[] = ["sem aula", "prova", "feira"];
    salas: inteiro[] = [4, 7, 9];
    soma(): inteiro { var t = 0; para cada s em isto.salas { t += s; } retorna t; }
    dito(q: inteiro): texto { retorna isto.avisos[q]; }
}
var q = novo Mural();
escreva(q.soma(), q.dito(1));
`]]) for (const { onde, cenas } of await cenasDe(codigo)) {
  const [quem, dois] = juntos ? ['b', ['alunos', 'faltas']] : ['q', ['avisos', 'salas']];
  const c = cenas.at(-2);
  const p = c.ev.para.passo;
  const campos = p.montao[String(refDe(p, quem))].campos;
  const [xs, ys] = dois.map((n) => chavesDe(c, new RegExp(`^peca:${campos[n].ref}:`)).map(([, a]) => a).sort((a, b) => a.y - b.y || a.x - b.x));
  confere(xs.length === 3 && ys.length === 3 && xs.every((a, k) => Math.abs(a.x - ys[k].x) < 1) === juntos, `vetores do objeto ${juntos ? 'lidos juntos' : 'sem relação'} (${onde}): ${juntos ? 'uma coluna para cada posição' : 'cada um com a casa dele'}`, [xs.map((a) => Math.round(a.x)), ys.map((a) => Math.round(a.x))]);
  confere(chavesDe(c, new RegExp(`^num:${campos[dois[1]].ref}:0:`)).length === (juntos ? 3 : 0), `vetores do objeto ${juntos ? 'lidos juntos' : 'sem relação'} (${onde}): a posição`, juntos);
}

// dentro do método, a grade não leva o nome de fora que ali é outra variável; sem outra com esse nome, o de fora continua
for (const c1 of ['c', 'col']) {
  const codigo = `classe Cartela {
    marcas: inteiro[][] = [[3, 8], [5, 2]];
    acha(n: inteiro): logico {
        para l em 0..2 { para ${c1} em 0..2 { se isto.marcas[l][${c1}] == n { retorna verdadeiro; } } }
        retorna falso;
    }
}
var c = novo Cartela();
escreva(c.acha(2));
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const titulos = new Set(cenas.filter((x) => x.ev.para.passo.quadros.length > 1).flatMap((x) => chavesDe(x, /^bloco:/).map(([, a]) => a.texto)));
    confere(titulos.has(c1 === 'c' ? 'isto.marcas' : 'c.marcas') && titulos.has('c.marcas') === (c1 !== 'c'), `título da grade com ${c1} no método (${onde})`, [...titulos]);
  }
}

// cada vetor só leva os nomes da chamada de agora e da que a chamou: dois rótulos iguais seriam dois vetores com o mesmo nome
{
  const codigo = `funcao maior(v: inteiro[]): inteiro[] {
    se v.tamanho() < 2 { retorna v; }
    var x = v.fatiar(0, v.tamanho() / 2);
    var y = v.fatiar(v.tamanho() / 2, v.tamanho());
    retorna escolhe(maior(x), maior(y));
}
funcao escolhe(p: inteiro[], q: inteiro[]): inteiro[] {
    var r: inteiro[] = [];
    enquanto p.tamanho() > 0 e q.tamanho() > 0 { se p[0] > q[0] { r.adicionar(p.remover(0)); } senao { r.adicionar(q.remover(0)); } }
    retorna r + p + q;
}
escreva(maior([4, 9, 1, 7, 3, 8]));
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const ruins = new Set();
    for (const c of cenas) {
      const p = c.ev.para.passo;
      if (p.quadros.at(-1)?.funcao !== 'escolhe' || p.quadros.length < 4) continue;
      const ts = chavesDe(c, /^bloco:/).map(([, a]) => a.texto);
      const nomes = ts.flatMap((t) => t.split(' e '));
      for (const t of nomes) if (nomes.filter((o) => o === t).length > 1) ruins.add(ts.join(' | '));
    }
    confere(!ruins.size, `chamadas em espera (${onde}): nenhum nome em dois vetores`, [...ruins].slice(0, 3));
  }
}

// a lista desenhada do lado da árvore: a ligação que muda nela é dita uma vez só, com o foco no nó dela
{
  const codigo = `classe Foto { hora: inteiro; seguinte: Foto? = nulo; construtor(hora: inteiro) { isto.hora = hora; } }
classe Pasta { nome: texto; fotos: Foto? = nulo; menor: Pasta? = nulo; maior: Pasta? = nulo; construtor(nome: texto) { isto.nome = nome; }
    guarda(hora: inteiro) {
        var f = novo Foto(hora);
        var x = isto.fotos;
        se x == nulo { isto.fotos = f; retorna; }
        enquanto x!.seguinte != nulo { x = x!.seguinte; }
        x!.seguinte = f;
    }
}
classe Album { topo: Pasta? = nulo;
    abre(nome: texto): Pasta {
        se isto.topo == nulo { isto.topo = novo Pasta(nome); retorna isto.topo!; }
        var p = isto.topo!;
        enquanto p.nome != nome {
            se nome < p.nome { se p.menor == nulo { p.menor = novo Pasta(nome); } p = p.menor!; } senao { se p.maior == nulo { p.maior = novo Pasta(nome); } p = p.maior!; }
        }
        retorna p;
    }
}
var album = novo Album();
para cada (nome, hora) em [("mar", 8), ("casa", 9), ("mar", 11), ("rio", 7), ("mar", 15)] { album.abre(nome).guarda(hora); }
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const ditas = cenas.filter((c) => /^x!?\.seguinte agora aponta/.test(c.ev.frase[0] ?? c.ev.frase));
    confere(ditas.length === 2, `ligação da lista ao lado da árvore (${onde}): dita uma vez por mudança`, ditas.map((c) => c.ev.frase));
    confere(ditas.every((c) => c.ev.para.foco.length && c.ev.para.foco.every((k) => c.atores.has(k))), `ligação da lista ao lado da árvore (${onde}): o foco está no nó que mudou`, ditas.map((c) => c.ev.para.foco));
  }
}

// o nó que a chamada de agora acabou de criar entra na estrutura nova, com os que as outras chamadas já criaram, e não na velha
{
  const codigo = `classe No { v: inteiro; esq: No? = nulo; dir: No? = nulo; construtor(v: inteiro) { isto.v = v; } }
classe Arvore {
    raiz: No? = nulo;
    entra(v: inteiro) {
        se isto.raiz == nulo { isto.raiz = novo No(v); retorna; }
        var a = isto.raiz!;
        enquanto verdadeiro {
            se v < a.v { se a.esq == nulo { a.esq = novo No(v); retorna; } a = a.esq!; } senao { se a.dir == nulo { a.dir = novo No(v); retorna; } a = a.dir!; }
        }
    }
    espelho(n: No?): No? {
        se n == nulo { retorna nulo; }
        var copia = novo No(n!.v);
        copia.esq = isto.espelho(n!.dir);
        copia.dir = isto.espelho(n!.esq);
        retorna copia;
    }
}
var t = novo Arvore();
para cada v em [5, 2, 8, 6] { t.entra(v); }
var outra = t.espelho(t.raiz);
escreva(outra!.v);
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    const quantos = new Set(cenas.flatMap((c) => {
      const p = c.ev.para.passo;
      if (p.quadros.filter((q) => /espelho/.test(q.funcao)).length < 2) return [];
      return [p.desenhos.find((d) => d.id === refDe(p, 't'))?.cena?.pecas.filter((q) => /^o\d+$/.test(q.chave ?? '') && q.tipo === 'circulo').length];
    }));
    confere(quantos.size === 1 && quantos.has(4), `cópia de uma árvore (${onde}): a velha continua com os nós dela`, [...quantos]);
  }
}

// a seta de um nó solto passa a uma folga dos nós que ela contorna
{
  const codigo = `classe No { v: inteiro; esq: No? = nulo; dir: No? = nulo; construtor(v: inteiro) { isto.v = v; } }
var topo = novo No(20);
topo.esq = novo No(10);
topo.dir = novo No(30);
topo.esq!.esq = novo No(5);
var gira = novo No(7);
gira.esq = topo.esq!.esq;
topo.esq!.esq = nulo;
gira.dir = topo.esq;
topo.esq = gira;
escreva(topo.esq!.v);
`;
  for (const { onde, cenas } of await cenasDe(codigo)) {
    let [perto, vistas] = [Infinity, 0];
    for (const c of cenas) for (const [k, a] of c.atores) {
      const m1 = /^cena:(\d+):o(\d+)>o(\d+)$/.exec(k);
      if (!m1 || !a.pontos || a.pontos.length < 3) continue;
      vistas++;
      for (const [q, n] of c.atores) {
        const m2 = /^cena:(\d+):o(\d+)$/.exec(q);
        if (m2 && m2[1] === m1[1] && m2[2] !== m1[2] && m2[2] !== m1[3]) for (const [x, y] of a.pontos) perto = Math.min(perto, (Math.hypot(x - n.x, y - n.y) - n.w / 2) / n.w);
      }
    }
    confere(vistas && perto > 0.1, `seta de um nó solto (${onde}): contorna com folga`, [vistas, perto]);
  }
}

// no telefone, o mapa pequeno no meio de outras estruturas tem casa que se vê
{
  const codigo = `classe Passo { l: inteiro; c: inteiro; antes: Passo?; construtor(l: inteiro, c: inteiro, antes: Passo?) { isto.l = l; isto.c = c; isto.antes = antes; } }
var gruta = [['.', '.', '#', '.', '.'], ['#', '.', '#', '.', '#'], ['.', '.', '.', '.', '.'], ['.', '#', '#', '#', '.'], ['.', '.', '.', '#', '.']];
var fila = [novo Passo(0, 0, nulo)];
var visto = vetor(5, vetor(5, falso));
var andou = 0;
enquanto nao fila.vazio() {
    var p = fila.remover(0);
    visto[p.l][p.c] = verdadeiro;
    andou += 1;
    para cada (dl, dc) em [(0, 1), (1, 0), (0, -1)] {
        var (l, c) = (p.l + dl, p.c + dc);
        se l >= 0 e l < 5 e c >= 0 e c < 5 e gruta[l][c] == '.' { gruta[l][c] = 'x'; fila.adicionar(novo Passo(l, c, p)); }
    }
}
escreva(andou);
`.replaceAll("'", '`');
  const { tela, cenas } = (await cenasDe(codigo)).find((x) => x.onde === 'telefone');
  const px = cenas.flatMap((c) => chavesDe(c, /^casa:\d+:0:0$/).map(([, a]) => naTelaDe({ tela, tam: a.w, camera: c.camera })));
  confere(px.length && Math.min(...px) > 15.5, 'mapa pequeno no telefone: a casa se vê', Math.min(...px));
}

// a fila recolhida no telefone sempre mostra quem é o próximo a sair
{
  const { cenas } = (await cenasDe(`var linhas = {
    "Lapa": ["Gavea", "Urca", "Botafogo"], "Gavea": ["Lapa", "Ipanema"], "Ipanema": ["Gavea", "Urca"],
    "Urca": ["Lapa", "Ipanema", "Tijuca"], "Botafogo": ["Lapa", "Madureira"], "Madureira": ["Botafogo"], "Tijuca": ["Urca", "Catumbi"], "Catumbi": ["Tijuca"]
};
funcao rota(g: dicionario<texto, texto[]>, de: texto, fim_: texto): texto[] {
    var espera = [[de]];
    var vistos = #{de};
    enquanto nao espera.vazio() {
        var feito = espera.removerPrimeiro();
        var agora = feito.ultimo();
        se agora == fim_ { retorna feito; }
        para cada viz em g[agora] { se viz nao em vistos { vistos.adicionar(viz); espera.adicionar(feito + [viz]); } }
    }
    retorna [];
}
escreva(rota(linhas, "Madureira", "Catumbi").juntar(" > "));
`)).find((x) => x.onde === 'telefone');
  let recolhida = 0;
  const somem = cenas.filter((c) => {
    const id = refDe(c.ev.para.passo, 'espera');
    if (!id || !c.atores.has(`recolhida:${id}:nome`) || (c.ev.para.passo.montao[String(id)]?.itens?.length ?? 0) < 1) return false;
    recolhida++;
    return !c.atores.has(`linha:${id}:0`);
  });
  confere(!somem.length, 'fila de caminhos no telefone: o primeiro da fila à vista', [recolhida, somem.length]);
}

// dividir e juntar no telefone: a árvore de chamadas acompanha a divisão, e não aparece só no fim
{
  const { cenas } = (await cenasDe(`funcao casa(a: (texto, inteiro)[], b: (texto, inteiro)[]): (texto, inteiro)[] {
    var r: (texto, inteiro)[] = [];
    var i, j = 0, 0;
    enquanto i < a.tamanho() ou j < b.tamanho() {
        se j == b.tamanho() ou (i < a.tamanho() e a[i].1 <= b[j].1) { r.adicionar(a[i]); i += 1; } senao { r.adicionar(b[j]); j += 1; }
    }
    retorna r;
}
funcao parte(v: (texto, inteiro)[]): (texto, inteiro)[] {
    se v.tamanho() < 2 { retorna v; }
    var m = v.tamanho() / 2;
    retorna casa(parte(v.fatiar(0, m)), parte(v.fatiar(m, v.tamanho())));
}
var fila: (texto, inteiro)[] = [("Iara", 31), ("Joel", 12), ("Lia", 45), ("Nilo", 28), ("Olga", 19), ("Rui", 8)];
para cada (nome, idade) em parte(fila) { escreva(nome, idade); }
`)).find((x) => x.onde === 'telefone');
  const dividindo = cenas.filter((c) => c.ev.para.passo.quadros.at(-1)?.funcao === 'parte');
  const com = dividindo.filter((c) => chavesDe(c, /^chamada/).length);
  confere(com.length > dividindo.length * 0.8, 'divisão no telefone: com a árvore de chamadas', [com.length, dividindo.length]);
}

// a lista que um laço percorre fica aberta enquanto a variável anda nela, mesmo com muita coisa em volta
{
  const { cenas } = (await cenasDe(`var bairros = ["sp1", "sp2", "sp3", "ba", "minas", "rio", "goias"];
var lider: dicionario<texto, texto> = {:};
var casas: dicionario<texto, inteiro> = {:};
para cada n em bairros {
    lider[n] = n;
    casas[n] = 1;
}
classe Obra {
    a: texto;
    b: texto;
    anterior: Obra?;
    construtor(a: texto, b: texto, anterior: Obra?) {
        isto.a = a;
        isto.b = b;
        isto.anterior = anterior;
    }
}
var obras: Obra? = nulo;
var sobra = 0;
funcao quem(x: texto): texto {
    se lider[x] != x { lider[x] = quem(lider[x]); }
    retorna lider[x];
}
funcao ligar(a: texto, b: texto) {
    var ca = quem(a);
    var cb = quem(b);
    se ca == cb {
        escreva("cabo", a, "-", b, "nao precisa");
        sobra += 1;
        retorna;
    }
    se casas[ca] < casas[cb] { ca, cb = cb, ca; }
    lider[cb] = ca;
    casas[ca] += casas[cb];
    obras = novo Obra(a, b, obras);
}
funcao perguntar(a: texto, b: texto) {
    escreva(a, b, quem(a) == quem(b));
}
var recados = [
    "liga sp1 sp2", "liga ba rio", "liga sp2 sp3", "fala sp1 ba", "liga sp1 sp3",
    "liga rio sp3", "fala ba sp1", "liga minas goias", "fala goias rio"
];
enquanto recados.tamanho() > 0 {
    var p = recados.remover(0).dividir(" ");
    escolha p {
        caso ["liga", a, b]: ligar(a, b);
        caso ["fala", a, b]: perguntar(a, b);
        padrao: escreva("nao entendi");
    }
}
var grupos: dicionario<texto, texto[]> = {:};
para cada n em bairros {
    var c = quem(n);
    se nao grupos.contem(c) { grupos[c] = []; }
    grupos[c].adicionar(n);
}
para cada (c, juntos) em grupos { escreva("rede de", c + ":", juntos.juntar(", ")); }
escreva("obras usados, do ultimo ao primeiro:");
var passo = obras;
enquanto passo != nulo {
    escreva(passo.a, passo.b);
    passo = passo.anterior;
}
escreva("faltam", grupos.tamanho() - 1, sobra);
`)).find((x) => x.onde === 'telefone');
  const andando = cenas.filter((c) => /passo = passo\.anterior/.test(c.linha ?? '') || /^passo (apontava|segue|agora)/.test(c.ev.frase[0]));
  const fechada = andando.filter((c) => !chavesDe(c, /^cena:\d+:o\d+$/).length);
  confere(andando.length > 3 && !fechada.length, 'lista percorrida no telefone: aberta enquanto a variável anda nela', [andando.length, fechada.length]);
}

// a opção de uma enumeração é um valor na frase, e não um objeto com nome
{
  const [{ cenas }] = await cenasDe(`enumeracao Luz { Verde, Amarela, Vermelha }
classe Sinal { rua: texto; luz: Luz = Luz.Verde; construtor(rua: texto) { isto.rua = rua; } }
var s = novo Sinal("Norte");
s.luz = Luz.Amarela;
se s.luz == Luz.Vermelha { escreva("para"); } senao { escreva("anda"); }
`);
  const frases = cenas.map(({ ev }) => ev.frase.join('').trim());
  confere(frases.some((f) => /luz.* era Verde e agora é Amarela\.$/.test(f)) && !frases.some((f) => /objeto (Verde|Amarela)|aponta para (Verde|Amarela)/.test(f)), 'enumeração: a frase diz a opção de antes e a de agora', frases);
}

// num dicionário de listas de listas, cada lista de dentro aparece com o que ela guarda
for (const { onde, cenas } of await cenasDe(`var guias = {"Lia": [["porto", "museu", "praca"], ["farol", "praia", "duna"]], "Ravi": [["feira", "teatro", "parque"]]};
para cada (g, passeios) em guias { para cada p em passeios { escreva(g, "sai de", p[0]); } }
`)) {
  const escritos = new Set(cenas.flatMap((c) => [...c.atores.values()].filter((a) => a.alfa > 0.5).map((a) => a.texto)));
  confere([...escritos].some((t) => t === 'porto museu praca') && ![...escritos].some((t) => /^\[3\]$|3 itens/.test(t ?? '')), `listas de listas (${onde}): os itens escritos`, [...escritos].slice(0, 40));
}

// o nome escrito no meio de uma ligação cabe entre os dois vértices
for (const { onde, cenas } of await cenasDe(`classe Comodo { visto: logico = falso; portas: dicionario<texto, texto> = {:}; }
var casa: dicionario<texto, Comodo> = {:};
para cada n em ["sala", "cozinha", "porao", "quarto"] { casa[n] = novo Comodo(); }
casa["sala"].portas["norte"] = "cozinha";
casa["sala"].portas["leste"] = "quarto";
casa["cozinha"].portas["desce"] = "porao";
var aqui = "sala";
para cada passo em ["norte", "desce"] { casa[aqui].visto = verdadeiro; aqui = casa[aqui].portas[passo]; }
escreva(aqui);
`)) {
  const { atores } = cenas.at(-2);
  const pesos = [...atores.values()].filter((a) => ['norte', 'leste', 'desce'].includes(a.texto) && a.alfa > 0.5);
  const nos = chavesDe({ atores }, /^cena:\d+:o\d+$/).map(([, a]) => a).filter((a) => a.forma !== 'texto' && a.w > 20);
  const tapados = pesos.filter((p) => nos.some((n) => Math.abs(n.x - p.x) < n.w / 2 + p.texto.length * 2 && Math.abs(n.y - p.y) < n.h / 2));
  confere(pesos.length >= 3 && nos.length === 4 && !tapados.length, `grafo de objetos (${onde}): o nome da porta fora dos cômodos`, [pesos.length, nos.length, tapados.map((a) => a.texto)]);
}

// a rua é um objeto numa corrente: a variável que anda por ela tem o nome escrito na ligação que ela é
for (const { onde, cenas } of await cenasDe(`classe Trilho { vai: inteiro; km: inteiro; mais: Trilho?; construtor(vai: inteiro, km: inteiro, mais: Trilho?) { isto.vai = vai; isto.km = km; isto.mais = mais; } }
var saem: (Trilho?)[] = vetor(4, nulo);
funcao liga(a: inteiro, b: inteiro, km: inteiro) { saem[a] = novo Trilho(b, km, saem[a]); }
liga(0, 1, 7); liga(0, 2, 3); liga(2, 3, 5); liga(1, 3, 1);
var longe = [0, 99, 99, 99];
var fila = [0];
enquanto fila.tamanho() > 0 {
    var u = fila.removerPrimeiro();
    var t = saem[u];
    enquanto t != nulo {
        se longe[u] + t.km < longe[t.vai] { longe[t.vai] = longe[u] + t.km; fila.adicionar(t.vai); }
        t = t.mais;
    }
}
escreva(longe);
`)) {
  const andam = cenas.filter(({ ev }) => ev.para.passo.desenhos.some((d) => d.pintura?.nasLigacoes?.some(([n]) => n === 't')));
  const semNome = andam.filter((c) => ![...c.atores.values()].some((a) => a.alfa > 0.5 && /^t(\.|$| )/.test(a.texto)));
  confere(andam.length > 5 && semNome.length <= 1, `corrente de objetos (${onde}): o nome na ligação`, [andam.length, semNome.length]);
}

// o objeto que está na tabela e na lista acende nas duas
{
  const [{ cenas }] = await cenasDe(`classe Aluno { mat: inteiro; media: real; colide: Aluno? = nulo; atras: Aluno? = nulo; construtor(mat: inteiro, media: real) { isto.mat = mat; isto.media = media; } }
var tab: (Aluno?)[] = vetor(3, nulo);
var primeiro: Aluno? = nulo;
funcao poe(a: Aluno) {
    var i = a.mat % 3;
    a.colide = tab[i];
    tab[i] = a;
    a.atras = primeiro;
    primeiro = a;
}
poe(novo Aluno(10, 7.5));
poe(novo Aluno(4, 9.0));
poe(novo Aluno(3, 6.0));
var x = primeiro;
enquanto x != nulo { escreva(x.mat); x = x.atras; }
`);
  const duas = cenas.filter(({ ev }) => ev.para.passo.desenhos.filter((d) => d.cena?.pecas.some((q) => q.chave === 'o2')).length === 2);
  confere(duas.length > 5, 'objeto em duas estruturas: desenhado nas duas', duas.length);
}

// a landing escreve a linha e a frase em HTML: as letras têm de sair do tamanho que o Assistir desenha
{
  const css = readFileSync(join(web, '../site/proposta/estilo.css'), 'utf8');
  const letra = (classe, qual) => [...css.matchAll(new RegExp(`^ *\\.${classe} \\{[^}]*?clamp\\(([\\d.]+)px, ([\\d.]+)vw, ([\\d.]+)px\\)`, 'gm'))].at(qual)?.slice(1).map(Number);
  const certo = ([a, x, b], w) => Math.max(a, Math.min(b, (w * x) / 100));
  for (const [w, h, qual] of [[1280, 800, 0], [1500, 924, 0], [1920, 1080, 0], [390, 780, -1]]) {
    const l = m.letrasDaCena(w, h);
    for (const [classe, tam] of [['assiste-linha', l.codigo], ['assiste-frase', l.frase]]) {
      const c = letra(classe, qual);
      confere(c && Math.abs(certo(c, w) - tam) < 0.5, `landing: .${classe} do tamanho do Assistir em ${w}`, [c, tam]);
    }
  }
}
console.log(`${total - falhas} de ${total} conferências em ${nomes.length} programas novos, ${deForma} de formas conhecidas e ${outros} exemplos`);
process.exit(falhas ? 1 : 0);
