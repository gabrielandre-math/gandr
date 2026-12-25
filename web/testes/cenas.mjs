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
  stdin: { contents: ['acontecimentos', 'arranjo', 'cena', 'gravar', 'letras', 'rastro'].map((n) => `export * from './${n}';`).join('') + `export { resumo } from '../paineis/usosDaGrade';`, resolveDir: join(web, 'ui/src/imersivo'), loader: 'ts' },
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
  const ev = m.acontecimentos(trecho).find((e) => e.frase[0].startsWith('perto pega') && e.frase[0].includes('3'));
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
  confere(frases.includes('e_.antes agora aponta para b.') && frases.includes('depois de b agora aponta para c.') && frases.includes('rabo agora aponta para c.'), 'fio: cada linha diz o campo que mudou', frases.slice(0, 40));
  confere(frases.includes('Tira Vaga(1, 9) do lugar e guarda em guarda_.') && frases.includes('vagas[0] agora guarda Vaga(1, 9).'), 'vagas: a frase diz qual objeto foi para a casa', frases.filter((f) => /vaga/i.test(f)));
  const falsas = frases.filter((f) => /trocaram|desfez|mesmo grupo|alto da árvore|^_ |entrou no (começo|fim)|continuou/.test(f));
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
    tem(frases, '0 é menor que 3? Sim. E -1 é menor que 0? Sim. O resto nem precisa ser olhado. Então dá mais uma volta.');
    tem(frases, 'aberto[1]? Sim. O resto nem precisa ser olhado. Então não entra no se.');
    tem(frases, 'aberto[2]? Não. E 4 já está em potes? Sim. Então entra no se.');
    tem(frases, '2 dividido por 2 deixa resto 0? Sim.');
    // quatro olhadas no enquanto (2, 3, 3 e 1 comparações) e a do resto
    tem(frases, 'Foram 10 comparações.');
    confere(!frases.some((f) => /potes\[bola|\be nao\b/.test(f)), 'a pergunta não vem em código', frases);
    const e = evs.find((x) => x.linhas?.length === 2 && x.linhas[0].texto === 'aberto[2]');
    confere(e?.linhas[0].fecho === 'Não' && e.linhas[1].junta === 'e' && e.linhas[1].fecho === 'Sim', 'a faixa tem uma linha por pergunta', e?.linhas);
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
    tem(frases, '2 é maior que 3? Não. Então repete.');
    tem(frases, '4 é maior que 3? Sim. Então o laço termina.');
    tem(frases, '4 vezes 5 dá 20.');
    tem(frases, '20 mais 4 dá 24.');
    tem(frases, 'volumes[0] continua 24.');
    tem(frases, 'Entra no caso 2.');
    tem(frases, 'O programa escreve 3 espaços.');
    const bits = evs.find((x) => x.linhas?.[0]?.bits)?.linhas[0].bits;
    confere(bits?.join() === '0110,0011,0010', 'a conta de bits vem em binário, alinhada', bits);
    const guarda = evs.find((x) => x.frase[0].includes('recebe 20 e guarda em maior'));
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
    tem(frases, '5 é menor que 7? Sim. Então a posição 0 troca com a 1.');
    tem(frases, '8 é maior que 6? Sim. Então eles trocam de lugar.');
    tem(frases, '0.6667');
    confere(!frases.some((f) => /cader\d/.test(f) || /\d\.\d{5,}/.test(f)), 'nenhum nome partido e nenhum número com muitas casas', frases);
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
    const { atores } = cenas.find((c) => c.ev.frase[0].startsWith('k pega') && c.ev.frase.join('').includes('1'));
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
    confere([...atores.values()].some((a) => a.texto === 'alvo = 170' && a.tam >= 30), `barras (${onde}): o valor procurado em letra de ler`);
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
  for (const { onde, cenas } of await cenasDe(`funcao afunda(v: inteiro[], i: inteiro, fim: inteiro) {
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
    confere(cenas.some((c) => /v\[c \+ 1\]|v\[p\] >=/.test(c.ev.codigo ?? '') || discos(c).filter((a) => a.uso === 1).length === 2), `heap (${onde}): os dois comparados acendem na árvore`);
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
