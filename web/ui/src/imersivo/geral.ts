// O cenário para qualquer programa: cada estrutura do passo é um bloco, com o
// nome que tem no código, e as variáveis ficam em caixas embaixo. As que o
// núcleo já desenha (pilha, fila, lista, árvore, grafo, tabela...) chegam com
// as peças no lugar; vetor, tupla, conjunto e dicionário são casas; e os
// objetos que ninguém desenha viram cartões ligados por setas.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { nosDasPosicoes } from './acesos';
import { aMaisNaFaixa, acomodarNomes, apelidos, cantoLivre, espacoDe, novo, saidaNoEspaco, type Arranjo, type Ator, type Atores, type Camera, type Vista } from './arranjo';
import { andarNosGrafos } from './grafo';
import { acharPlanos, acharSoNoPlano, blocoDoPlano, blocosDoPlano } from './plano';
import { ehRef, recebidas, variaveisDe, type Desenho, type Passo } from './rastro';
import { nomeDaChamada, nomeDeObjeto } from './nome';
import { grafoEmPe } from './emPe';
import { doLado, emCimaDe, emEscala, type Bloco, type Folgas, type Ordem } from './planta';
import { cercoDe, comPapeis, dividir, type Enquadre, enquadrar, type Fixas, juntar, type Montavel, naVaga, planejar, type Plano, quantasMexem, unir, type Vagas } from './vagas';
import { blocoDaAnonima, blocoDeRecolhidas, blocoDeVariaveis, type CaixaDeVariavel, type VagasDasCaixas, caixasDe, emLinhas, LARGURAS, MAXIMO_DE_CAIXAS, nomesDaAnonima, osQueCabem, recolher, type Recolhida } from './caixas';
import { atras, cruzam, pelosVaos } from './desvio';
import { arrumarObjetos, blocoDeObjetos, camposParados, curva, daCasa, type NasLinhas, type Objetos, reunirObjetos, soltosDe } from './cartoes';
import { acharGuardados, medidaDoGuardado, nosGuardados, repartir } from './guardados';
import { acharFichas, blocosDeFicha, nasFichas } from './ficha';
import { acharComparados, acharParalelos, classesDeFuncao } from './juntos';
import { blocoDaRegua } from './regua';
import { acharRetas, blocoDaReta } from './reta';
import { acharSaidaViva, blocoDaSaida, lugarDaSaida, type SaidaViva } from './saida';
import { arvoreDeChamadas, blocoDaPilha, blocoDasChamadas, blocoDoCaminho, pilhaDe } from './recursao';
import { anotarEspera, anotarEsquecidos, anotarParadas, daEspera, estaPronta, moldeDe, emLetras, linhasNaMao, medidaDaCasa, igualar, medir, momentoDe, naMetade, nota, tabelaInteira } from './medidas';
import { anotarChamadas, anotarForaDeUso, anotarNos, blocosDaCena } from './nucleo';
import { blocosDePares, blocosDeTabela, ladosDe } from './tabela';
import { blocosDeCasas, blocosDeLetras, EM_COLUNAS } from './vetor';

const OBJETOS = -1;
/** A largura de um grafo de blocos que ainda se lê ao lado da tabela dele, no telefone. */
const CABE_EM_PE = 330;
/** O quanto a planta pode piorar para uma estrutura não mudar de forma no meio do programa. */
const PERDA_PELA_FORMA = 0.3;
/** O que vem depois das estruturas, na ordem em que fica na cena. */
const NO_FIM = ['plano', 'reta', 'regua', 'letras', 'objetos', 'anonima', 'recolhidas', 'caixas', 'chamadas', 'saida'];
/** O peso de quem não é estrutura do programa. */
const PESOS: Record<string, number> = { caixas: 0.3, recolhidas: 0.2, chamadas: 0.55, plano: 0.75, reta: 0.8, regua: 0.75, anonima: 0.4, letras: 0, saida: 0.3 };

/** Os casos de enumeração só com dados simples, das enumerações que uma tabela guarda. */
function casosNaTabela(passos: Passo[]): Set<number> {
  const deQual = (c = '') => (c.includes('.') ? c.slice(0, c.lastIndexOf('.')) : '');
  const guardadas = new Set<string>();
  const vistas = new Set<unknown>();
  for (const p of passos)
    for (const d of p.desenhos) {
      if (d.forma !== 'matriz') continue;
      for (const l of p.montao[String(d.id)]?.itens ?? []) {
        const linha = ehRef(l) ? p.montao[String(l.ref)] : undefined;
        if (!linha?.itens || vistas.has(linha)) continue;
        vistas.add(linha);
        for (const v of linha.itens) if (ehRef(v)) guardadas.add(deQual(p.montao[String(v.ref)]?.classe));
      }
    }
  guardadas.delete('');
  if (!guardadas.size) return new Set();
  return new Set(passos.flatMap((p) => Object.entries(p.montao).flatMap(([id, o]) => (guardadas.has(deQual(o.classe)) && o.campos && Object.values(o.campos).every((v) => !ehRef(v)) ? [Number(id)] : []))));
}

export function arranjoGeral(vista: Vista, passos: Passo[]): Arranjo {
  const { estreita } = vista;
  anotarEsquecidos(passos);
  anotarEspera(passos);
  anotarParadas(passos, estreita);
  anotarChamadas(passos);
  anotarForaDeUso(passos);
  anotarNos(passos);
  const t = medir(passos, estreita);
  let fichas = acharFichas(passos, estreita);
  let jaSoltos = new WeakMap<Passo, number[]>();
  // `Cabo(0, 1, 4)` numa lista que já é um grafo na tela: a ligação é o objeto, e a casa dele diz os valores. O cartão e a seta repetiriam tudo
  const ligacoesDoGrafo = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => (d.forma === 'vetor' && !d.cena && p.desenhos.some((x) => x.id === d.id + 1e9 && x.forma === 'grafo') ? (p.montao[String(d.id)]?.itens ?? []).flatMap((x) => (ehRef(x) ? [x.ref] : [])) : []))));
  // o estado de uma busca, um registro só de valores, é um vértice do grafo de quem veio de quem: a casa que o guarda já o escreve inteiro
  const deEstado = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => (d.forma === 'dicionário' && p.desenhos.some((x) => x.id === d.id + 1e9 && x.forma === 'grafo') ? (p.montao[String(d.id)]?.entradas ?? []).flatMap(([k]) => (ehRef(k) ? [p.montao[String(k.ref)]?.classe ?? ''] : [])) : []))));
  deEstado.delete('');
  const estados = new Set(deEstado.size ? passos.flatMap((p) => Object.entries(p.montao).flatMap(([id, o]) => (deEstado.has(o.classe ?? '') && Object.values(o.campos ?? {}).every((v) => !ehRef(v)) ? [Number(id)] : []))) : []);
  for (const id of estados) ligacoesDoGrafo.add(id);
  // `Gripado(2)` guardado numa casa de uma tabela é um valor: a casa já o escreve, e um cartão por casa encheria a cena
  const casos = casosNaTabela(passos);
  for (const id of casos) ligacoesDoGrafo.add(id);
  // a pizzaria no plano com as casas da lista: ela já está desenhada ali, e um cartão só para ela sobraria
  const soNoPlano = acharSoNoPlano(passos, fichas);
  const emCartao = (p: Passo) => (ligacoesDoGrafo.size || soNoPlano.size ? soltosDe(p).filter((id) => !ligacoesDoGrafo.has(id) && !soNoPlano.has(id)) : soltosDe(p));
  /** Os objetos em cartões: os que nenhum desenho nem ficha mostra. */
  const soltos = (p: Passo) => {
    let ids = jaSoltos.get(p);
    if (!ids) {
      const f = nasFichas(p, fichas);
      jaSoltos.set(p, (ids = f.size ? emCartao(p).filter((id) => !f.has(id)) : emCartao(p)));
    }
    return ids;
  };
  let jaNasLinhas = new WeakMap<Passo, Set<number>>();
  const nasLinhas = (p: Passo) => jaNasLinhas.get(p) ?? jaNasLinhas.set(p, nasFichas(p, fichas)).get(p)!;
  let guardados = acharGuardados(passos, soltos, fichas);
  repartir(passos, fichas, guardados);
  /** A coleção que aparece dentro do cartão do objeto que a guarda. Quando o objeto vira uma lista ou uma árvore, não há mais cartão, e ela tem o bloco dela; num grafo, ela já está nas ligações. */
  const noCartao = (p: Passo, id: number) => guardados.has(id) && !p.desenhos.some((d) => !!d.cena && d.forma !== 'grafo' && d.id === guardados.get(id)!.dono);
  /** As arrumações dos cartões, da mais larga para a mais estreita. */
  let raros = new Set<number>();
  const arrumacoes = (): Objetos[] => {
    const elenco = reunirObjetos(passos, soltos, guardados, nasLinhas);
    raros = new Set(elenco && elenco.usados.length > elenco.raros.size ? [...elenco.raros, ...[...elenco.lugarDe].flatMap(([a, b]) => (elenco.raros.has(b) ? [a] : []))] : []);
    const os: Objetos[] = [];
    if (!elenco) return os;
    // cada objeto do vetor na sua linha, do lado da casa que o guarda
    if (elenco.noVetor.size > 1 && elenco.noVetor.size < 8) os.push(arrumarObjetos(elenco, estreita ? 600 : 1000, false, false, true));
    const larguras: [number, boolean][] = estreita ? [[600, true], [900, true], [1100, false], [760, false], [480, false], ...(elenco.usados.length > 8 ? ([[1500, true]] as [number, boolean][]) : [])] : [...(elenco.usados.length > 2 ? ([[2900, false], [2100, false]] as [number, boolean][]) : []), [1500, false], [1050, false], [700, false], [420, false], ...(guardados.size ? ([[1500, true], [1000, true]] as [number, boolean][]) : [])];
    for (const curtos of elenco.usados.length > 6 && elenco.umaClasse && !guardados.size ? [false, true] : [false])
      for (const [larg, descendo] of larguras) {
        const o = arrumarObjetos(elenco, larg, descendo, curtos);
        if (!os.some((x) => Math.abs(x.w - o.w) < 4 && Math.abs(x.h - o.h) < 4)) os.push(o);
      }
    // muitos cartões no telefone: o que o programa nunca muda sai deles antes de a letra diminuir
    const parados = estreita && !elenco.filas && !elenco.umaClasse && elenco.usados.length > 8 ? camposParados(passos, soltos) : new Set<string>();
    if (parados.size) {
      const linhas: NasLinhas = Object.assign((p: Passo) => nasLinhas(p), { parados });
      const classeDe = (id: number) => elenco.depois.get(id)?.montao[String(id)]?.classe;
      const enxuto = reunirObjetos(passos, soltos, new Map([...guardados].filter(([, g]) => !parados.has(`${classeDe(g.dono)}.${g.campo}`))), linhas);
if (enxuto)
        for (const descendo of [true, false])
          for (const larg of [600, 780, 920, 1060, 1240]) {
            const o = arrumarObjetos(enxuto, larg, descendo, false);
            if (!os.some((x) => x.enxuto && Math.abs(x.w - o.w) < 4 && Math.abs(x.h - o.h) < 4)) os.push({ ...o, enxuto: true });
          }
    }
    // um embaixo do outro, o nome fica do lado; lado a lado, a largura é dos cartões
    const ladoALado = (o: Objetos) => { const ys = [...new Set(o.onde.values())].map((l) => Math.round(l.y)); return new Set(ys).size < ys.length; };
    return estreita ? os.map((o) => ({ ...o, nomesEmPe: ladoALado(o) })) : os;
  };
  let objetos = arrumacoes();
  // cartões demais para a tela: os que estão num vetor viram uma tabela
  const comLugarNele = (id: number) => !!objetos[0]?.onde.has(id);
  // (com outras estruturas do lado, os cartões não têm a tela inteira para eles)
  const dividem = !estreita && passos.some((p) => p.desenhos.filter((d) => d.nomes.length && !p.montao[String(d.id)]?.itens?.some((x) => ehRef(x) && comLugarNele(x.ref))).length > 1) ? 0.7 : 1;
  if (objetos.length && objetos[0].onde.size > 8 && dividem * Math.max(...objetos.map((o) => Math.min(vista.w / (o.w + 60), vista.h / (o.h + 160)))) < (estreita ? 0.42 : 0.5)) {
    const mais = acharFichas(passos, estreita, true);
    if (mais.size > fichas.size) {
      fichas = mais;
      jaSoltos = new WeakMap();
      jaNasLinhas = new WeakMap();
      guardados = acharGuardados(passos, soltos, fichas);
      repartir(passos, fichas, guardados);
      objetos = arrumacoes();
    }
  }
  // casas bem mais largas do que as dos outros esticariam todas: esses ficam à parte
  const casaDe = (id: number) => medidaDaCasa(t, id, estreita).w;
  const andamJuntos = acharParalelos(passos, fichas);
  const separados = andamJuntos.flatMap((g) => {
    const fina = Math.min(...g.map(casaDe));
    const largos = g.filter((id) => casaDe(id) > fina * 2.4 && (t.itens.get(id) ?? 0) > 5);
    // no telefone, em pé, cada um tem a largura dele: eles continuam juntos, com as mesmas linhas
    const emPe = estreita && largos.length === 1 && g.length < 6 && g.every((id) => (t.itens.get(id) ?? 0) <= EM_COLUNAS) && g.reduce((n, id) => n + casaDe(id) + 14, 0) < 620;
    // no computador, seis nomes compridos ainda cabem numa linha só
    const deitados = !estreita && g.length < 6 && Math.max(...g.map((id) => t.itens.get(id) ?? 0)) * (Math.max(...g.map(casaDe)) + 4) < 1300;
    return largos.length && !emPe && !deitados ? [g.filter((id) => !largos.includes(id)), largos] : [g];
  });
  const paralelos = new Map(separados.flatMap((g) => g.map((id) => [id, g] as const)));
  const comLugar = objetos[0]?.onde;
  const grafos = andarNosGrafos(passos);
  const ultimo = passos[passos.length - 1];
  const MAXIMO = estreita ? MAXIMO_DE_CAIXAS.telefone : MAXIMO_DE_CAIXAS.pc;
  const LARGS = LARGURAS[estreita ? 'telefone' : 'pc'];
  const maximo = estreita ? 600 : 1300;
  const classeDe = classesDeFuncao(passos);
  /** O espaço das variáveis em cada largura é o do passo que tem mais: a cena não se mexe quando uma aparece. */
  const espacos = new Map<string, { w: number; h: number }[]>();
  /** As variáveis de cada passo que têm caixa. */
  const nomesDasCaixas = new Map<Passo, string[]>();
  /** A largura da caixa de cada variável das funções anônimas, a do maior valor que ela chega a ter. */
  const naAnonima = new Map<string, number>();
  const nomesNaAnonima = new Map<Passo, string>();
  /** Uma função que passa a maior parte do tempo sem nenhuma caixa não guarda o lugar delas: a estrutura fica no meio da tela. */
  const semCaixas = new Set<Passo>();
  const ordem = new Map<string, number>();
  /** As que já se leem inteiras no grafo ou na árvore delas: a mesma informação duas vezes só cabe numa cena folgada, e quem sai é a tabela, não o desenho. */
  const repetem = new Set<number>();
  /** Dessas, as de correntes de objetos: a variável que anda por uma já está escrita na ligação do grafo. */
  const correntes = new Set<number>();
  /** Um vetor curto ainda ensina onde cada nó mora: ele só sai quando a cena ganha com isso. */
  let comVetorCurto = false;
  {
    const comDesenho = new Map<number, [number, number]>();
    // `ligacoes[barata[g]]`: outro vetor guarda posições dela, e o grafo sozinho não diz que número é o de cada ligação
    const porPosicao = new Set<number>();
    for (const p of passos)
      for (const d of p.desenhos) {
        if (d.forma === 'vetor' && d.rede && d.apontados?.some((a) => /^[^[]+\[/.test(a.nome))) porPosicao.add(d.id);
      }
    // a lista de ligações que o programa ordena, ou de que tira uma do meio: o grafo não diz em que ordem elas estão
    const ordens = new Map<number, (string | number)[]>();
    // com um índice que anda nela: a que uma função pronta ordena, e o laço só percorre, já se vê no grafo
    const comIndice = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => (d.apontados?.some((a) => !a.item) ? [d.id] : []))));
    for (const p of passos)
      for (const d of p.desenhos) {
        if (d.forma !== 'vetor' || !comIndice.has(d.id) || d.id >= 1e9 || d.rede?.porque !== 'cada casa é uma ligação' || porPosicao.has(d.id)) continue;
        const agora = (p.montao[String(d.id)]?.itens ?? []).map((v) => v.ref ?? v.texto ?? '');
        const antes = ordens.get(d.id);
        if (antes && !antes.every((v, k) => k >= agora.length || v === agora[k])) porPosicao.add(d.id);
        ordens.set(d.id, agora);
      }
    for (const p of passos) {
      const ids = new Set(p.desenhos.map((d) => d.id));
      for (const d of p.desenhos) {
        if (d.id >= 1e9 || d.forma === 'matriz') continue;
        const [n, k] = comDesenho.get(d.id) ?? [0, 0];
        comDesenho.set(d.id, [n + 1, k + (ids.has(d.id + 1e9) ? 1 : 0)]);
      }
    }
    for (const [id, [n, k]] of comDesenho) if (k > n * 0.6 && !porPosicao.has(id)) repetem.add(id);
    // o de listas ou dicionários de vizinhos só repete as ligações
    comVetorCurto = passos.some((p) => p.desenhos.some((d) => d.forma === 'vetor' && repetem.has(d.id) && (p.montao[String(d.id)]?.itens?.length ?? 0) <= 12 && !p.montao[String(d.id)]?.itens?.some((v) => ehRef(v) && (p.montao[String(v.ref)]?.itens || p.montao[String(v.ref)]?.entradas))));
    for (const p of passos) if (p.regua?.toda.id !== undefined) repetem.add(p.regua.toda.id);
    for (const p of passos) for (const d of p.desenhos) if (d.forma === 'tabela_hash' && repetem.has(d.id)) correntes.add(d.id);
  }
  /** O que uma tabela dessas guarda: com ela fora da cena, a variável que aponta para lá ganha uma caixa. */
  const daRepetida = new Set([...estados, ...casos, ...passos.flatMap((p) => [...repetem].flatMap((id) => (p.montao[String(id)]?.itens ?? []).flatMap((v) => (ehRef(v) ? [v.ref] : []))))]);
  // na tela em pé, o grafo de um dicionário com muitas chaves compridas não cabe ao lado dele: ficam os pares
  const naoCabem = new Set(estreita ? passos.flatMap((p) => p.desenhos.filter((d) => d.id > 1e9 && d.id < 2e9 && d.forma === 'grafo' && (d.cena?.pecas ?? []).filter((q) => q.tipo === 'caixa' && q.papel === 'valor').length > 10 && (grafoEmPe(d) ?? d.cena!).largura > CABE_EM_PE).map((d) => d.id)) : []);
  // sem o grafo, a tabela dele não repete nada: ela é que conta quem leva a quem
  for (const id of naoCabem) repetem.delete(id - 1e9);
  /** De cada função, as vagas das variáveis e a largura que a caixa de cada uma tem do começo ao fim. */
  const vagasDasCaixas = new Map<string, VagasDasCaixas>();
  // e o dos pares que o programa só junta em grupos: a floresta já mostra quem está com quem, e com muitos nós os dois ficam miúdos
  if (estreita && passos.some((p) => p.desenhos.some((d) => /^(floresta|união_busca)$/.test(d.forma))))
    for (const p of passos)
      for (const d of p.desenhos) {
        const lista = p.montao[String(d.id - 1e9)]?.itens;
        if (d.forma === 'grafo' && lista?.length && lista.every((v) => ehRef(v) && p.montao[String(v.ref)]?.itens?.length === 2) && (d.cena?.pecas ?? []).filter((q) => q.papel === 'valor').length > 6) naoCabem.add(d.id);
      }
  // sem o grafo na tela, a tabela não repete ninguém
  for (const id of naoCabem) repetem.delete(id - 1e9);
  /** As variáveis que já estão escritas num vértice à vista: não repetem o valor numa caixa. */
  // na lista e na árvore guardadas em vetores, e nas casas de um nó, o nome já está no lugar que ele diz
  const nosEmVetores = (p: Passo, quais?: Set<number>) => p.desenhos.flatMap((d) => (!d.pintura && d.cena && !naoCabem.has(d.id) && (!quais || quais.has(d.id)) ? (d.apontam ?? []).flatMap(([nome, em]) => (/^o\d+:/.test(em) || (d.id > 1e9 && d.id < 2e9) ? [nome] : [])) : []));
  const nosVertices = (p: Passo, quais?: Set<number>) => new Set([...[...(grafos.get(p) ?? [])].flatMap(([id, g]) => (!naoCabem.has(id) && (!quais || quais.has(id)) ? g.agora.map((a) => a.nome) : [])), ...nosEmVetores(p, quais)]);
  {
    for (const p of passos) for (const v of daEspera.get(p)?.variaveis ?? []) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
    const feitas = new Set<string>();
    const grupos = new Map<string, CaixaDeVariavel[][]>();
    const larguras = new Map<string, Map<string, number>>();
    const vazios = new Map<string, { passos: Passo[]; vezes: number; vazio: boolean | null; total: number }>();
    for (const p of passos) {
      for (const v of variaveisDe(p)) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
      const noVertice = nosVertices(p);
      const daAnonima = nomesDaAnonima(p);
      const naFicha = nasFichas(p, fichas);
      const todas = caixasDe(p, (id) => !daRepetida.has(id) && (naFicha.has(id) || soNoPlano.has(id) || guardados.has(id) || !!comLugar?.has(id)), estreita, ordem, undefined, nasLinhas(p));
      for (const c of todas) if (estreita && daAnonima.has(c.nome)) naAnonima.set(c.nome, Math.max(naAnonima.get(c.nome) ?? 0, c.w));
      if (daAnonima.size) nomesNaAnonima.set(p, todas.flatMap((c) => (daAnonima.has(c.nome) ? [c.nome] : [])).join());
      const cs = todas.filter((c) => !daAnonima.has(c.nome) && !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome)).slice(0, MAXIMO);
      nomesDasCaixas.set(p, cs.map((c) => c.nome));
      const classe = classeDe(p);
      const v = vazios.get(classe) ?? { passos: [], vezes: 0, vazio: null, total: 0 };
      vazios.set(classe, v);
      v.total++;
      if (v.vazio !== !cs.length) [v.vazio, v.vezes] = [!cs.length, v.vezes + 1];
      if (!cs.length) v.passos.push(p);
      const l = larguras.get(classe) ?? larguras.set(classe, new Map()).get(classe)!;
      for (const c of cs) l.set(c.nome, Math.max(l.get(c.nome) ?? 0, c.w));
      const chave = `${classe}/${cs.map((c) => c.nome).join()}`;
      if (feitas.has(chave)) continue;
      feitas.add(chave);
      (grupos.get(classe) ?? grupos.set(classe, []).get(classe)!).push(cs);
    }
    // cada variável tem a vaga dela; duas que nunca aparecem juntas dividem a mesma
    for (const [classe, gs] of grupos) {
      const largura = larguras.get(classe)!;
      const vizinhas = new Map<string, Set<string>>();
      for (const g of gs) for (const c of g) for (const o of g) if (o !== c) (vizinhas.get(c.nome) ?? vizinhas.set(c.nome, new Set()).get(c.nome)!).add(o.nome);
      const vagas: { nomes: string[]; w: number }[] = [];
      for (const nome of [...largura.keys()].sort((a, b) => (ordem.get(a) ?? 1e6) - (ordem.get(b) ?? 1e6))) {
        const w = largura.get(nome)!;
        const v = vagas.find((x) => x.nomes.every((n) => !vizinhas.get(nome)?.has(n)));
        if (v) [v.nomes, v.w] = [[...v.nomes, nome], Math.max(v.w, w)];
        else vagas.push({ nomes: [nome], w });
      }
      if (vagas.length <= MAXIMO) vagasDasCaixas.set(classe, { vagas, largura });
      const molde = vagas.map((v) => ({ w: v.w }) as CaixaDeVariavel);
      espacos.set(classe, LARGS.map((m) => (vagas.length <= MAXIMO ? emLinhas(molde, m) : gs.map((g) => emLinhas(g, m)).reduce((a, b) => ({ w: Math.max(a.w, b.w), h: Math.max(a.h, b.h) }), { w: 0, h: 0 }))));
    }
    // só quando as caixas não vão e voltam a toda hora
    for (const v of vazios.values()) if (v.vezes <= 5 && v.passos.length * 3 > v.total * 2) for (const p of v.passos) semCaixas.add(p);
  }
  const espacoEm = (p: Passo) => (semCaixas.has(moldeDe(p)) ? [] : (espacos.get(classeDe(p)) ?? []));
  /** Em que passo cada variável mudou por último, para um programa com mais variáveis do que cabem. */
  const mudou = new Map<Passo, Map<string, number>>();
  if (ordem.size > MAXIMO) {
    const vale = new Map<string, string>();
    let quando = new Map<string, number>();
    passos.forEach((p, i) => {
      quando = new Map(quando);
      for (const v of variaveisDe(p)) {
        const t = ehRef(v.valor) ? `#${v.valor.ref}` : (v.valor.texto ?? '');
        if (vale.get(v.nome) !== t) quando.set(v.nome, i);
        vale.set(v.nome, t);
      }
      mudou.set(p, quando);
    });
  }
  /** As que cabem: as da linha de agora e as que mudaram por último, na ordem de sempre. */
  const asQueCabem = (cs: CaixaDeVariavel[], p: Passo) => {
    if (cs.length <= MAXIMO) return cs;
    const peso = (c: CaixaDeVariavel) => (p.daLinha?.includes(c.nome) ? 1e9 : 0) + (mudou.get(p)?.get(c.nome) ?? -1);
    const ficam = new Set([...cs].sort((a, b) => peso(b) - peso(a)).slice(0, MAXIMO));
    return cs.filter((c) => ficam.has(c));
  };
  /** O que a função de agora vê e o que ficou de quem espera por ela, mais as fichas dos objetos com que ela trabalha. */
  const desenhosDe = new Map<Passo, Desenho[]>();
  /** Os nomes que cada função cria para si: enquanto ela roda, o vetor de fora com o mesmo nome não é o que o código diz. */
  const proprios = new Map<string, Set<string>>();
  for (const p of passos) {
    const q = p.quadros[p.quadros.length - 1];
    if (p.quadros.length < 2) continue;
    const s = proprios.get(q.funcao) ?? proprios.set(q.funcao, new Set()).get(q.funcao)!;
    for (const v of recebidas(q)) s.add(v.nome);
  }
  const homonimo = (d: Desenho, p: Passo) => {
    const q = p.quadros[p.quadros.length - 1];
    const s = p.quadros.length > 1 ? proprios.get(q.funcao) : undefined;
    return !!s && !d.cobre && d.nomes.length > 0 && d.nomes.every((n) => n !== 'isto' && s.has(n)) && !q.variaveis.some((v) => ehRef(v.valor) && (v.valor.ref === d.id % 1e9 || (d.id > 1e10 && p.cobertas?.includes(v.valor.ref)) || d.cena?.pecas.some((x) => x.chave === `o${v.valor.ref}`)));
  };
  {
    const ultimos = new Map<number, Desenho>();
    for (const p of passos) {
      const valem = daEspera.get(p)?.desenhos;
      for (const d of p.desenhos) if (fichas.has(d.id)) ultimos.set(d.id, d);
      const faltam = [...ultimos.values()].filter((d) => p.montao[String(d.id)] && !p.desenhos.some((x) => x.id === d.id)).map((d) => ({ ...d, marcas: undefined, apontados: undefined, trecho: undefined }));
      // a árvore que ainda não tem nada não ocupa lugar do lado da que já está sendo montada
      const vazia = (d: Desenho) => d.forma === 'árvore' && !!d.cena && !d.cena.pecas.some((q) => q.tipo !== 'texto');
      const temOutra = p.desenhos.some((d) => d.cena && !vazia(d));
      // `_` diz que o valor não interessa
      desenhosDe.set(p, [...p.desenhos.filter((d) => !(temOutra && vazia(d)) && !naoCabem.has(d.id) && !noCartao(p, d.id) && !(d.nomes.length && d.nomes.every((n) => n === '_'))).filter((d) => !d.espera || valem?.has(d.id) || fichas.has(d.id)).filter((d) => !homonimo(d, p)), ...faltam].map((d) => tabelaInteira(d, p)).sort((a, b) => t.ordem.get(a.id)! - t.ordem.get(b.id)!));
    }
  }
  /** De cada vetor que é linha de uma tabela grande na tela, a tabela e a linha: ele não aparece de novo à parte. */
  const naTabela = (p: Passo, quais?: Set<number>) => new Map(aVista(p).filter((d) => d.forma === 'matriz' && (!quais || quais.has(d.id))).flatMap((d) => linhasNaMao(d, p).map(({ linha, l }) => [linha.id, { tabela: d, l }] as const)));
  const aVista = (p: Passo) => {
    const ds = p.molde && desenhosDe.get(p.molde);
    // quem volta a falar pode ter acabado de receber a primeira estrutura dele
    if (!ds?.length) return desenhosDe.get(p) ?? p.desenhos.filter((d) => !d.espera && !noCartao(p, d.id));
    // entre dois passos: as mesmas estruturas de quem está falando, com o conteúdo de agora
    const daVolta = p.desenhos.filter((d) => d.devolvido && !ds.some((x) => x.id === d.id));
    return [...ds.map((d) => tabelaInteira(p.desenhos.find((x) => x.id === d.id && x.forma === d.forma) ?? d, p)).filter((d) => p.montao[String(d.id % 1e9)] || d.cena), ...daVolta];
  };
  const temObjetos = (p: Passo) => !!comLugar && soltos(p).some((id) => comLugar.has(id));

  // ----- o quanto cada estrutura é usada, e quando -----
  /** O papel de cada estrutura: a que nasce de novo em outra chamada, com o mesmo nome, é a mesma peça da cena. */
  const papeis = new Map<number, string>([[OBJETOS, 'objetos']]);
  // o vetor que uma função devolve muda de nome: `tudo` lá dentro, `esquerda` para quem chamou. Vale o nome que ele tem por mais tempo
  {
    const vezes = new Map<number, Map<string, number>>();
    for (const p of passos)
      for (const d of p.desenhos) {
        // enquanto uma função pronta o enche, ele é só `resultado`: o papel é o da variável que o guarda depois
        if ((!d.rotulo && !d.nomes[0]) || d.enche) continue;
        const papel = `${d.cena ? 'd' : d.forma === 'matriz' ? 'm' : 'v'}:${d.rotulo ?? d.nomes[0].split('.').pop()}`;
        const deles = vezes.get(d.id) ?? vezes.set(d.id, new Map()).get(d.id)!;
        deles.set(papel, (deles.get(papel) ?? 0) + 1);
      }
    for (const p of passos) for (const d of p.desenhos) if (d.enche && !vezes.has(d.id)) papeis.set(d.id, `v:${d.rotulo ?? d.nomes[0] ?? ''}`);
    for (const [id, deles] of vezes) papeis.set(id, [...deles].reduce((a, b) => (b[1] > a[1] ? b : a))[0]);
  }
  // um desenho sem nome de variável é o dos objetos de uma classe
  for (const p of passos) for (const d of p.desenhos) if (d.cena && !papeis.has(d.id)) papeis.set(d.id, `d:${(d.titulo || d.forma).replace(/\s*#\d+$/, '')}`);
  // duas de mesmo nome à vista ao mesmo tempo (a de quem chamou e a da função) são papéis diferentes, e cada uma guarda o seu
  {
    const comQuem = new Map<number, Set<number>>();
    for (const p of passos) {
      const porPapel = new Map<string, number[]>();
      for (const d of aVista(p)) porPapel.set(papeis.get(d.id) ?? '', [...(porPapel.get(papeis.get(d.id) ?? '') ?? []), d.id]);
      for (const ids of porPapel.values()) if (ids.length > 1) for (const a of ids) for (const b of ids) if (a !== b) (comQuem.get(a) ?? comQuem.set(a, new Set()).get(a)!).add(b);
    }
    for (const id of [...comQuem.keys()].sort((a, b) => (t.ordem.get(a) ?? 0) - (t.ordem.get(b) ?? 0))) {
      const deles = new Set([...comQuem.get(id)!].map((x) => papeis.get(x)));
      if ([...comQuem.get(id)!].every((x) => (t.ordem.get(x) ?? 0) > (t.ordem.get(id) ?? 0))) continue;
      let papel = papeis.get(id) ?? 'v:';
      while (deles.has(papel)) papel += "'";
      papeis.set(id, papel);
    }
  }
  const papelDe = (id: number) => papeis.get(id) ?? 'v:';
  /** Duas variáveis que se revezam (`nota = nova`, e `nova` nasce de novo): o lugar é de cada nome, e não do vetor que ele tem na mão. */
  const lugarDoNome = new Map<string, string>();
  {
    const vetores = (p: Passo) => { const ids = new Set(p.desenhos.flatMap((d) => (d.cena || !/^(vetor|matriz)$/.test(d.forma) ? [] : [d.id]))); return new Map([...p.desenhos.flatMap((d) => (ids.has(d.id) && !d.espera ? d.nomes.filter((n) => n.includes('.')).map((n) => [n, d.id] as const) : [])), ...variaveisDe(p).flatMap((v) => (ehRef(v.valor) && ids.has(v.valor.ref) ? [[v.nome, v.valor.ref] as const] : []))]); };
    const tamanhoDele = (id: number) => t.tabela.get(id)?.join('x') ?? `${t.itens.get(id) ?? 0}`;
    let antes = new Map<string, number>();
    passos.forEach((p, i) => {
      const agora = vetores(p);
      // só numa atribuição, dentro da mesma função: numa chamada, o vetor muda de nome mas não de lugar
      if (i && p.quadros.length === passos[i - 1].quadros.length && p.quadros[p.quadros.length - 1]?.funcao === passos[i - 1].quadros[p.quadros.length - 1]?.funcao)
        for (const [nome, id] of agora) {
          const outro = antes.get(nome);
          if (outro === undefined || outro === id || lugarDoNome.has(nome)) continue;
          const era = [...antes].find(([n, x]) => x === id && n !== nome)?.[0];
          if (!era || lugarDoNome.has(era) || papelDe(outro) === papelDe(id) || tamanhoDele(outro) !== tamanhoDele(id)) continue;
          lugarDoNome.set(nome, papelDe(outro)).set(era, papelDe(id));
        }
      antes = agora;
    });
    // e eles só se alinham com outro vetor quando isso vale para a maior parte dos que passam por esses nomes
    const deles = new Set(lugarDoNome.size ? passos.flatMap((p) => p.desenhos.flatMap((d) => (d.nomes.some((n) => lugarDoNome.has(n)) ? [d.id] : []))) : []);
    const alinhados = [...deles].filter((id) => paralelos.has(id));
    if (alinhados.length * 2 < deles.size)
      for (const id of alinhados) {
        const ficam = paralelos.get(id)!.filter((x) => x !== id);
        paralelos.delete(id);
        for (const x of ficam) if (ficam.length > 1) paralelos.set(x, ficam); else paralelos.delete(x);
      }
  }
  /** Os nomes que passam por vários vetores, como o de um laço e os parâmetros de quem compara. */
  const porNome = new Map<string, Set<number>>();
  for (const p of passos) for (const d of p.desenhos) if (!d.cena && d.forma !== 'matriz' && d.nomes.length === 1 && !d.espera && !paralelos.has(d.id)) (porNome.get(d.nomes[0]) ?? porNome.set(d.nomes[0], new Set()).get(d.nomes[0])!).add(d.id);
  const passam = new Set([...porNome].filter(([, ids]) => ids.size > 2 && new Set([...ids].map(papelDe)).size > 1).map(([nome]) => nome));
  const doNome = (d: Desenho): string | undefined => {
    // com os dois nomes ao mesmo tempo, logo depois de `nota = nova`, vale o de quem recebeu
    const nome = lugarDoNome.size ? [...lugarDoNome.keys()].find((n) => d.nomes.includes(n)) : undefined;
    return nome !== undefined ? lugarDoNome.get(nome) : !d.cena && d.forma !== 'matriz' && d.nomes.length === 1 && !d.espera && passam.has(d.nomes[0]) ? `v:${d.nomes[0].split('.').pop()}` : undefined;
  };
  /** O papel do desenho neste passo. */
  const papelEm = (d: Desenho, p: Passo) => {
    // o de quem espera uma chamada voltar continua onde estava, se ninguém mais tem esse nome agora
    const papel = doNome(d) ?? (d.espera && !p.desenhos.some((x) => x !== d && x.nomes[0] === d.nomes[0]) ? doNome({ ...d, espera: undefined }) : undefined);
    return papel === undefined || p.desenhos.some((x) => x.id !== d.id && (doNome(x) ?? papelDe(x.id)) === papel) ? papelDe(d.id) : papel;
  };
  /** Os objetos que são nós de cada desenho: as casas de um nó com vários valores levam o número dele na chave. */
  const nosDe = new WeakMap<object, Set<number>>();
  const temObjeto = (d: Desenho, quais: Set<number>) => {
    if (!d.cena || !quais.size) return false;
    let ids = nosDe.get(d.cena);
    if (!ids) nosDe.set(d.cena, (ids = new Set(d.cena.pecas.flatMap((q) => { const o = /^o(\d+)(?![\d>])/.exec(q.chave ?? ''); return o ? [Number(o[1])] : []; }))));
    return [...quais].some((id) => ids.has(id));
  };
  /** Os desenhos por onde a função de agora anda: um parâmetro ou uma variável dela está num nó, mesmo que esta linha não o cite. */
  const naMao = (p: Passo) => {
    const q = p.quadros[p.quadros.length - 1];
    if (p.quadros.length < 2 || !q) return [];
    const seguros = new Set(q.variaveis.flatMap((v) => (ehRef(v.valor) ? [v.valor.ref] : [])));
    return aVista(p).filter((d) => d.cena && (seguros.has(d.id) || temObjeto(d, seguros))).map((d) => d.id);
  };
  /** Os papéis que em algum momento são um desenho ou uma tabela: recolhidos, eles perdem a forma. */
  const comForma = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => (d.cena || d.forma === 'matriz' || fichas.has(d.id) ? [papelDe(d.id)] : []))));
  // um vetor que se renova a cada volta fica sempre do mesmo jeito: ele só se alinha com outro quando os de mesmo nome também se alinham
  {
    const porPapel = new Map<string, number[]>();
    for (const [id, papel] of papeis) porPapel.set(papel, [...(porPapel.get(papel) ?? []), id]);
    const parceiros = (id: number) => new Set((paralelos.get(id) ?? []).filter((x) => x !== id).map((x) => papeis.get(x)));
    const saem = [...paralelos.keys()].filter((id) => {
      const iguais = porPapel.get(papeis.get(id) ?? '') ?? [];
      const meus = [...parceiros(id)];
      return iguais.length > 2 && iguais.filter((x) => { const s = parceiros(x); return meus.some((q) => s.has(q)); }).length * 2 < iguais.length;
    });
    for (const id of saem) {
      const g = paralelos.get(id)!;
      paralelos.delete(id);
      const ficam = g.filter((x) => x !== id);
      for (const x of ficam) if (ficam.length > 1) paralelos.set(x, ficam); else paralelos.delete(x);
    }
  }
  igualar(t, papeis);
  /** A ordem das estruturas na cena, a mesma no programa inteiro: a de quando cada uma apareceu, e por fim as variáveis. */
  const ordemDosPapeis = new Map<string, number>();
  for (const [id, papel] of papeis) ordemDosPapeis.set(papel, Math.min(ordemDosPapeis.get(papel) ?? Infinity, t.ordem.get(id) ?? Infinity));
  const lugarDoPapel = (papel: string) => {
    const k = NO_FIM.indexOf(papel.replace(/[:+].*$/, ''));
    if (k >= 0) return 1e9 + k;
    return Math.min(...papel.replace(/^v:(?=[vmd]:)/, '').replace(/\++$/, '').split(',').map((x) => ordemDosPapeis.get(x) ?? 1e8));
  };
  /** O item da vez que o laço já mostrava no passo de antes: enquanto o corpo dele roda, ninguém olha para a coleção. */
  const jaNaVez = new WeakSet<Desenho>();
  {
    const vez = new Map<number, number | undefined>();
    for (const p of passos) for (const d of aVista(p)) { if (d.daVez !== undefined && vez.get(d.id) === d.daVez) jaNaVez.add(d); vez.set(d.id, d.daVez); }
  }
  const usadas = (p: Passo) => {
    // quem só pergunta quantos itens a estrutura tem não olha para ela
    const nomes = new Set(p.daLinha?.filter((n) => !p.soTamanho?.includes(n)));
    const s = new Set<number>();
    // os objetos que as variáveis da linha seguram, e os que ela leu ou mudou, como peças de um desenho
    const seguros = new Set([...variaveisDe(p).filter((v) => nomes.has(v.nome) && ehRef(v.valor)).map((v) => v.valor.ref!), ...(p.objetos?.escritas ?? []), ...(p.objetos?.lidas ?? [])]);
    for (const d of aVista(p)) if (temObjeto(d, seguros) || d.apontam?.some(([n]) => nomes.has(n.split('.').pop()!)) || (d.daVez !== undefined && !jaNaVez.has(d)) || d.marcas?.lidas.length || d.marcas?.escritas.length || d.nomes.some((n) => nomes.has(n.split('.').pop()!)) || grafos.get(p)?.get(d.id)?.agora.some((a) => nomes.has(a.nome))) s.add(d.id);
    for (const [id, f] of fichas) if (aVista(p).some((d) => d.id === id) && ([...(p.objetos?.escritas ?? []), ...(p.objetos?.lidas ?? [])].some((x) => f.membros.has(x)) || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && f.membros.has(v.valor.ref)))) s.add(id);
    if (temObjetos(p) && (p.desenhos.some((d) => guardados.has(d.id) && (d.marcas?.lidas.length || d.marcas?.escritas.length)) || p.objetos?.escritas.length || p.objetos?.lidas.length || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && comLugar!.has(v.valor.ref)))) s.add(OBJETOS);
    return s;
  };
  const daLinhaDe = passos.map(usadas);
  const naMaoDe = passos.map(naMao);
  /** Em que passos cada estrutura entra na linha. */
  const quandoUsa = new Map<number, number[]>();
  daLinhaDe.forEach((s, i) => s.forEach((id) => (quandoUsa.get(id) ?? quandoUsa.set(id, []).get(id)!).push(i)));
  const maisUsada = Math.max(1, ...[...quandoUsa.values()].map((xs) => xs.length));
  /** As listas que só um laço segura. */
  const listas = new Set(passos.flatMap((p) => p.desenhos.flatMap((d) => (d.lista ? [d.id] : []))));
  const pesoDe = (id: number) => (quandoUsa.get(id)?.length ?? 0) / maisUsada;

  /** Os vetores que guardam os objetos dos cartões. */
  const guardam = new Set<number>();
  if (comLugar) for (const p of passos) for (const d of p.desenhos) if (d.forma === 'vetor' && !d.cena && !guardam.has(d.id) && !guardados.has(d.id) && p.montao[String(d.id)]?.itens?.some((v) => ehRef(v) && comLugar.has(v.ref))) guardam.add(d.id);

  /** Em que arrumações os objetos do vetor ficam cada um na sua linha. */
  const emColuna = objetos.map((o) => {
    const ys = [...o.doVetor].flatMap((id) => (o.onde.has(id) ? [Math.round(o.onde.get(id)!.y)] : []));
    return new Set(ys).size === ys.length;
  });

  const planos = acharPlanos(passos, new Map(andamJuntos.flatMap((g) => g.map((id) => [id, g] as const))), soNoPlano);
  /** Com as notas embaixo dos nós a árvore fica mais alta: só quando ela é o assunto, com pouca coisa em volta. */
  const descemNotas = !planos.length && passos.every((p) => aVista(p).length <= 3);
  const retas = acharRetas(passos);

  // ----- as peças de um passo -----
  type Montagem = Pick<Estado, 'passo' | 'pecas'>;
  /** Os vetores que a mesma linha compara ficam um embaixo do outro, e o que recebe as casas deles logo abaixo, cada um sempre no seu lugar. */
  const comparados = acharComparados(passos, (id) => !paralelos.has(id) && !guardam.has(id) && !fichas.has(id) && !lugarDoNome.size && (t.itens.get(id) ?? 99) <= (estreita ? 9 : 14));
  const membrosDe = (p: Passo) => {
    const q = p.quadros[p.quadros.length - 1];
    const nomes = q && comparados.get(q.funcao);
    if (!nomes) return null;
    const ids = nomes.map((n) => { const v = q.variaveis.find((x) => x.nome === n)?.valor; return ehRef(v) ? v.ref : -1; });
    return { chave: `${q.funcao}:${nomes}`, nomes, ids };
  };
  /** De cada grupo, o maior que cada vetor dele fica, em cada forma. */
  const lugaresJuntos = new Map<string, Map<string, [number, number]>[]>();
  if (comparados.size) {
    const deles = new Map<string, Map<number, number>>();
    for (const p of passos) { const g = membrosDe(p); g?.ids.forEach((id, i) => id >= 0 && (deles.get(g.chave) ?? deles.set(g.chave, new Map()).get(g.chave)!).set(id, i)); }
    for (const [, ids] of deles) for (const m of [t.titulo, t.letras]) { const maior = Math.max(...[...ids.keys()].map((id) => m.get(id) ?? 0)); if (maior) for (const id of ids.keys()) m.set(id, maior); }
    const feitos = new Set<string>();
    const comArvore = !estreita && !!arvoreDeChamadas(passos);
    for (const p of passos) {
      const g = membrosDe(p);
      for (const [i, id] of g?.ids.entries() ?? []) {
        const d = p.desenhos.find((x) => x.id === id && x.forma === 'vetor' && !x.cena);
        // o que cresce depois da metade tem dois tamanhos: do lado da árvore de chamadas, o lugar dele é o do maior
        const qual = `${g!.chave}/${i}/${id}/${comArvore && naMetade(t, id, p) ? 'metade' : ''}`;
        if (!d || feitos.has(qual)) continue;
        feitos.add(qual);
        const deCada = lugaresJuntos.get(g!.chave) ?? lugaresJuntos.set(g!.chave, g!.nomes.map(() => new Map())).get(g!.chave)!;
        for (const b of blocosDeCasas([d], { passo: p, pecas: {} }, t, estreita)) { const x = deCada[i].get(b.id!) ?? [0, 0]; deCada[i].set(b.id!, [Math.max(x[0], b.w), Math.max(x[1], b.h)]); }
      }
    }
  }
  const juntarComparados = (ms: Montavel[], p: Passo) => {
    const g = membrosDe(p);
    const lugares = g && lugaresJuntos.get(g.chave);
    if (!g || !lugares) return;
    const quais = g.ids.map((id) => ms.find((m) => m.ids?.length === 1 && m.ids[0] === id));
    if (!quais.some(Boolean)) return;
    const VAO_DELES = 24;
    const formas: Bloco[] = [];
    for (const id of ['1', '1l', '1f', '1lf']) {
      if (!lugares.every((x) => !x.size || x.has(id))) continue;
      const tams = lugares.map((x) => x.get(id) ?? ([0, 0] as [number, number]));
      const bs = quais.map((m) => m?.formas.find((b) => b.id === id));
      if (quais.some((m, i) => m && !bs[i])) continue;
      const [w, h] = [Math.max(...tams.map((x) => x[0])), tams.reduce((n, x) => n + x[1] + VAO_DELES, -VAO_DELES)];
      const um = bs.find(Boolean)!;
      formas.push({
        id: `j${id}`, w, h, letra: um.letra, perde: um.perde, nomes: new Set(bs.flatMap((b) => [...(b?.nomes ?? [])])),
        por(m, x, y) {
          let topo = y - h / 2;
          bs.forEach((b, i) => { b?.por(m, x - w / 2 + b.w / 2, topo + b.h / 2); topo += tams[i][1] + VAO_DELES; });
        },
      });
    }
    if (!formas.length) return;
    const nela = quais.filter((m) => !!m) as Montavel[];
    ms.splice(ms.indexOf(nela[0]), 1, { papel: `j:${g.chave}`, formas, peso: Math.max(...nela.map((m) => m.peso ?? 0)), ids: nela.flatMap((m) => m.ids ?? []) });
    for (const m of nela) if (ms.includes(m)) ms.splice(ms.indexOf(m), 1);
  };
  /** As estruturas do passo que ficam grandes, cada uma com as formas que pode ter. */
  const montagens = (e: Montagem, quais: Set<number> | undefined): Montavel[] => {
    const p = e.passo;
    const repetidas = naTabela(p, quais);
    const ds = aVista(p).filter((d) => (!quais || quais.has(d.id)) && !repetidas.has(d.id));
    const letras = emLetras(p);
    const usados = new Set<number>();
    const comTabela = new Set<string>();
    const ms: Montavel[] = [];
    const g = grafos.get(p);
    for (const d of ds) {
      if (usados.has(d.id)) continue;
      const juntos = paralelos.has(d.id) ? ds.filter((x) => !usados.has(x.id) && paralelos.get(d.id) === paralelos.get(x.id)).slice(0, 6) : [d];
      for (const x of juntos) usados.add(x.id);
      const peso = Math.max(...juntos.map((x) => pesoDe(x.id)));
      let formas: Bloco[];
      if (fichas.has(d.id)) formas = blocosDeFicha(d, e, fichas.get(d.id)!, t, estreita, nosGuardados(guardados, p));
      else if (d.cena) formas = blocosDaCena(d, p, t, estreita, g?.get(d.id)).filter((b) => descemNotas || b.id !== 'notas');
      else if (d.forma === 'matriz' || (t.tabela.has(d.id) && !p.montao[String(d.id)]?.itens?.length)) {
        const lados = ladosDe(d, p, t, letras.filter((x) => !comTabela.has(x.nome)));
        for (const x of lados) if (x) comTabela.add(x.nome);
        formas = blocosDeTabela(d, e, t, estreita, lados);
      } else formas = p.montao[String(d.id)]?.entradas ? blocosDePares(d, e, t, estreita) : blocosDeCasas(juntos, e, t, estreita, guardam.has(d.id), paralelos.get(d.id));
      ms.push({ papel: paralelos.has(d.id) ? `v:${paralelos.get(d.id)!.map(papelDe).join()}` : papelEm(d, p), formas, peso, ids: juntos.map((x) => x.id) });
    }
    for (const x of planos) {
      const formas = blocosDoPlano(x, p, estreita);
      if (formas.length) ms.push({ papel: 'plano', formas, peso: 0.75 });
    }
    const reta = p.reta && retas.get(p.reta);
    if (reta) {
      const b = blocoDaReta(reta, p, estreita);
      ms.push({ papel: 'reta', formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.8 });
    }
    const naReta = p.regua && blocoDaRegua(p.regua, estreita);
    if (naReta) ms.push({ papel: 'regua', formas: [naReta, ...[0.8, 0.64].map((k) => ({ ...emEscala(naReta, k), k }))], peso: 0.75 });
    for (const x of letras) if (!comTabela.has(x.nome)) ms.push({ papel: `letras:${x.nome}`, formas: blocosDeLetras(x, t, estreita), peso: 0.6 });
    juntarComparados(ms, p);
    return ms;
  };
  /**
   * Os cartões e o vetor que guarda os objetos são uma coisa só: com os cartões
   * um embaixo do outro, o vetor fica em pé do lado deles; com os cartões lado a
   * lado, o vetor fica deitado em cima. Assim cada seta sai da casa e chega livre.
   */
  const comObjetos = (ms: Montavel[], formas: Bloco[]) => {
    const k = ms.findIndex((m) => m.ids?.some((id) => guardam.has(id)));
    if (k < 0) {
      ms.push({ papel: 'objetos', formas, peso: pesoDe(OBJETOS), ids: [OBJETOS] });
      return;
    }
    // outro vetor que também guarda objetos fica deitado, como o que está em cima dos cartões: em pé ele pareceria outra coisa
    ms.forEach((m, i) => { if (i !== k && m.formas.length > 1 && m.formas[0].id === 'p' && m.ids?.some((id) => guardam.has(id) && !fichas.has(id))) m.formas = [...m.formas.slice(1), { ...m.formas[0], perde: (m.formas[0].perde ?? 0) + 0.4 }]; });
    const [emPe, ...deitados] = ms[k].formas;
    // a tabela de objetos também pode ficar em cima dos cartões que não são linha dela
    const ficha = ms[k].ids?.some((id) => fichas.has(id));
    const juntas = formas.flatMap((o, i) => (ficha ? [{ ...doLado(emPe, o), id: `l${i}` }, { ...emCimaDe(emPe, o), id: `c${i}` }] : emColuna[i] ? [{ ...doLado(emPe, o), id: `l${i}` }] : deitados.slice(0, 3).map((v, j) => ({ ...emCimaDe(v, o), id: `c${i}/${j}` }))));
    ms[k] = { papel: 'objetos', formas: juntas, peso: Math.max(ms[k].peso ?? 0, pesoDe(OBJETOS)), ids: [...ms[k].ids!, OBJETOS] };
  };
  /** Que fichas existem, e se há algum objeto passageiro: quem virou linha de uma tabela ou ainda não nasceu não guarda o lugar do cartão. */
  const faseDe = (p: Passo) => [...fichas.keys()].filter((id) => p.montao[String(id)]).join() + (raros.size && soltos(p).some((id) => raros.has(id)) ? '!' : '');
  const recortes = new Map<string, { x: number; y: number; w: number; h: number }>();
  if ((fichas.size || raros.size) && objetos.length) {
    const vivos = new Map<string, Set<number>>();
    for (const p of passos) {
      const f = faseDe(p);
      const s = vivos.get(f) ?? vivos.set(f, new Set()).get(f)!;
      for (const id of soltos(p)) s.add(id);
    }
    for (const [f, ids] of vivos)
      objetos.forEach((o, i) => {
        const ls = [...ids].flatMap((id) => o.onde.get(id) ?? []);
        if (!ls.length) return;
        const [x0, x1] = [o.emPe ? -o.w / 2 : Math.min(...ls.map((l) => l.x - l.w / 2)), Math.max(...ls.map((l) => l.x + l.w / 2))];
        const [y0, y1] = [Math.max(-o.h / 2, Math.min(...ls.map((l) => l.y - l.h / 2)) - 62), Math.min(o.h / 2, Math.max(...ls.map((l) => l.y + l.h / 2)) + 14)];
        recortes.set(`${f}/${i}`, { x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 });
      });
  }
  const noRecorte = (b: Bloco, p: Passo, i: number): Bloco => {
    const r = recortes.get(`${faseDe(p)}/${i}`);
    return r ? { ...b, w: Math.max(200, r.w), h: r.h + (b.h - objetos[i].h), por: (m, x, y) => b.por(m, x - r.x, y - r.y) } : b;
  };
  const formasDosObjetos = (e: Montagem) => objetos.map((o, i) => ({ ...noRecorte(blocoDeObjetos(e, o, ultimo, soltos), e.passo, i), perde: (i ? 0.03 : 0) + (o.curtos ? 0.12 : 0) + (o.enxuto ? 0.1 : 0) + ([...o.guardados.values()].flat().some((g) => g.n <= 8 && medidaDoGuardado(g, o.largo).linhas > 1) ? 0.3 : 0) }));
  /** As caixas e as estruturas recolhidas, cada uma em mais de uma largura. */
  const formasDasCaixas = (cs: CaixaDeVariavel[], p: Passo, escondidas: number): Bloco[] => {
    // uma variável que só ganha caixa quando a estrutura dela vira uma linha também precisa do lugar inteiro
    const e = cs.length ? (espacos.get(classeDe(p)) ?? []) : espacoEm(p);
    return LARGS.map((m, i) => {
      const { w, h } = emLinhas(cs, m);
      return blocoDeVariaveis(cs, m, { w: Math.max(e[i]?.w ?? 0, w), h: Math.max(e[i]?.h ?? 0, h) }, escondidas, vagasDasCaixas.get(classeDe(p)));
    });
  };
  const formasDasRecolhidas = (rs: Recolhida[]) => (estreita ? [780, 520] : [1300, 800, 500]).map((m) => blocoDeRecolhidas(rs, m, estreita ? 30 : 25));
  /** A faixa da conta, em cima de tudo. */
  const MESA = estreita ? 132 : 146;
  const folgas: Folgas = { lados: estreita ? 36 : 110, alto: MESA + 16, maximo: estreita ? 0.95 : 1 };
  /** Quem já tem um desenho por onde a recursão anda não precisa de outro. */
  // um objeto só, que é o `isto` de todas as chamadas, não diz nada de quem espera: no telefone, onde a trilha não cabe, elas vêm num quadro
  const oMesmo = new Set(passos.flatMap((p) => (p.quadros.length > 1 ? soltos(p) : [])));
  const soIsto = estreita && oMesmo.size > 0 && passos.every((p) => p.quadros.length < 2 || (soltos(p).length <= 1 && p.quadros.slice(1).every((q) => { const v = q.variaveis.find((x) => x.nome === 'isto')?.valor; return !!v && ehRef(v) && soltos(p).includes(v.ref); })));
  const andaPorNos = passos.some((p) => (!soIsto && temObjetos(p)) || p.desenhos.some((d) => d.cobre || /^(árvore|grafo|lista|lista_dupla|nós ligados)$/.test(d.forma)));
  const recursao = andaPorNos ? undefined : arvoreDeChamadas(passos);
  /** Como as chamadas aparecem: todas, só o caminho aberto, todas mas só no fim, ou nada. */
  let chamadasEm: 'todas' | 'largo' | 'caminho' | 'no fim' | null = null;
  const pilha = recursao || andaPorNos ? undefined : pilhaDe(passos);
  const formasDasChamadas = (b: Bloco, papel = 'chamadas'): Montavel => ({ papel, formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.55 });
  /** A saída que é o resultado, na cena enquanto cresce: só entra quando as estruturas continuam grandes. */
  let saidaViva: SaidaViva | null = null;
  const idsDe = (p: Passo) => [...aVista(p).map((d) => d.id), ...(temObjetos(p) ? [OBJETOS] : [])];
  /** O vetor curto em que uma árvore mora: sem lugar para ele grande, as casas continuam numa tira, porque é por elas que o código anda. */
  const vetorCurto = (d: Desenho, p: Passo) => {
    const xs = d.forma === 'vetor' && p.regua?.toda.id !== d.id ? p.montao[String(d.id)]?.itens : undefined;
    return !!xs && xs.length <= 12 && !xs.some(ehRef) && p.desenhos.some((x) => x.id === d.id + 1e9 && x.forma !== 'grafo');
  };
  /** Os vetores que saíram da cena e deixaram no lugar a árvore que mora neles. */
  const semOVetor = (p: Passo, ds: Desenho[]) => ds.flatMap((d) => (d.id < 1e9 || d.forma !== 'árvore' || ds.some((x) => x.id === d.id - 1e9) ? [] : p.desenhos.filter((x) => x.id === d.id - 1e9 && !x.cena)));
  /** Sem o vetor, cada nó mostra a posição dele, e os índices apontam para os nós. */
  const indicesNosNos = (m: Atores, ds: Desenho[], { passo: p, pecas }: Montagem) => {
    const casas: [string, string][] = [];
    for (const d of semOVetor(p, ds)) {
      const jaTem = new Set(ds.find((x) => x.id === d.id + 1e9)!.apontam?.map(([n]) => n));
      /** Os números que não acham lugar junto do nó deles: sem um, todos saem, porque o que falta parece um engano. */
      const numeros: { chave: string; no: Ator; x: Ator }[] = [];
      for (const { no, vetor, k: onde } of nosDasPosicoes(p)) {
        const a = m.get(no);
        if (!a || vetor.id !== d.id) continue;
        const casa = chaveDaCasa(d, p, pecas, 0, onde);
        const [rx, ry] = [a.w / 2, a.h / 2];
        const aqui = (d.apontados ?? []).filter((x) => x.eixo === 0 && x.valor === onde && !jaTem.has(x.nome));
        // do lado contrário ao da ligação que chega do pai
        const doPai = [...m].find(([k]) => k.startsWith(`cena:${d.id + 1e9}:`) && k.endsWith(`>${no.split(':').pop()}`))?.[1].pontos?.[0][0];
        casas.push([casa, no]);
        const letra = Math.min(1, a.w / 73);
        // numa folha, embaixo dela: do lado, o número bateria no da vizinha. Na árvore recuada, ali já é o lugar do nó seguinte
        const seguinte = [...m].some(([k, b]) => b !== a && k.startsWith(`cena:${d.id + 1e9}:`) && (b.forma === 'disco' || b.forma === 'bloco') && Math.abs(b.x - a.x) < rx + b.w / 2 && b.y > a.y && b.y - b.h / 2 - a.y - ry < 28 * letra);
        const folha = !seguinte && ![...m.keys()].some((k) => k.startsWith(`cena:${d.id + 1e9}:${no.split(':').pop()}>`));
        const doLado = (rx + (4 + 6 * `${onde}`.length) * letra) * (doPai !== undefined && doPai < a.x ? 1 : -1);
        // com o que o nó guarda escrito em volta dele, o número fica do lado livre, na metade de baixo
        const notas = [...m].filter(([k]) => k.startsWith(`${no}.r`)).map(([, x]) => x);
        const embaixo = notas.some((x) => x.y > a.y + ry * 0.9);
        const [nx, ny] = notas.length && (!folha || embaixo) ? [a.x + (rx + (4 + 6 * `${onde}`.length) * letra) * (notas.some((x) => x.x > a.x + rx * 0.9) ? -1 : 1), a.y + ry * 0.5] : folha ? [a.x, a.y + ry + 14 * letra] : [a.x + doLado, a.y - ry * 0.5];
        numeros.push({ chave: `num:${d.id}:0:${onde}`, no: a, x: novo({ forma: 'texto', x: nx, y: ny, texto: `${onde}`, tam: 20 * letra, apagado: aqui.length ? 0 : 0.45, camada: 1 }) });
        for (const x of aqui) {
          const lugares: NonNullable<Ator['lugares']> = [[a.x, a.y - ry - 27, 'c'], [a.x + rx + 12, a.y, 'e'], [a.x - rx - 12, a.y, 'd'], [a.x, a.y + ry + 32, 'c'], [a.x, a.y - ry - 49, 'c'], [a.x + rx + 12, a.y + 27, 'e'], [a.x - rx - 12, a.y + 27, 'd']];
          // com os andares juntos, o nome em cima do nó ficaria mais perto do pai dele: ele encosta mais, e esses lugares são os últimos
          const meia = (x.nome.length * 24 * 0.6 * Math.max(0.8, letra)) / 2;
          const vao = (q: [number, number, string], b: Ator) => Math.hypot(Math.max(0, Math.abs(q[0] + (q[2] === 'e' ? meia : q[2] === 'd' ? -meia : 0) - b.x) - meia), Math.max(0, Math.abs(q[1] - b.y) - 12)) - b.w / 2;
          const outros = [...m].flatMap(([k, b]) => (b !== a && k.startsWith(`cena:${d.id + 1e9}:`) && b.forma === 'disco' ? [b] : []));
          const deOutro = (q: [number, number, string]) => Number(outros.some((b) => vao(q, b) < vao(q, a)));
          if (deOutro(lugares[0])) lugares.unshift([a.x, a.y - ry - 17, 'c']);
          lugares.sort((q, r) => deOutro(q) - deOutro(r));
          m.set(`indice:${d.id}:${x.nome}`, novo({ forma: 'texto', x: lugares[0][0], y: lugares[0][1], anc: lugares[0][2], texto: x.nome, tam: 24 * Math.max(0.8, letra), peso: 700, apagado: x.longe ? 0.55 : 0, camada: 5, tapa: 1, lugares }));
        }
      }
      const daArvore = [...m].flatMap(([k, a]) => (k.startsWith(`cena:${d.id + 1e9}:`) && a.forma !== 'aresta' && !k.includes(':nome:') ? [a] : []));
      const comNotas = [...m.keys()].some((k) => k.startsWith(`cena:${d.id + 1e9}:`) && /\.r\d*(~\d+)?$/.test(k));
      const bate = ({ no, x }: (typeof numeros)[number]) => daArvore.some((o) => {
        const [e, dir, cima, baixo] = o.forma === 'texto' ? espacoDe(o) : [o.w / 2, o.w / 2, o.h / 2, o.h / 2];
        const meia = x.texto.length * x.tam * 0.3;
        // mais perto de outro nó do que do dele, o número é lido como o do outro
        const vao = (n: Ator) => Math.hypot(Math.max(0, Math.abs(n.x - x.x) - n.w / 2 - meia), Math.max(0, Math.abs(n.y - x.y) - n.h / 2 - x.tam * 0.4));
        if (o !== no && o.forma !== 'texto' && vao(o) < vao(no) + 6) return true;
        return o !== no && x.x + meia > o.x - e - 2 && x.x - meia < o.x + dir + 2 && x.y + x.tam * 0.4 > o.y - cima && x.y - x.tam * 0.4 < o.y + baixo;
      });
      if (!comNotas || !numeros.some(bate)) for (const { chave, x } of numeros) m.set(chave, x);
    }
    // o que a linha leu do vetor acende no nó
    if (casas.length) apelidos.set(m, new Map([...(apelidos.get(m) ?? []), ...casas]));
  };
  /** As peças de um passo, as que ficam grandes e as que viram uma linha. `soLugar`: só interessa o tamanho. */
  const pecasDe = (e: Montagem, fora: Set<string> | undefined, soLugar = false) => {
    const p = e.passo;
    const quais = fora?.size ? new Set(idsDe(p).filter((id) => !fora.has(papelDe(id)))) : undefined;
    const repetidas = naTabela(p, quais);
    const ds = aVista(p).filter((d) => (!quais || quais.has(d.id)) && !repetidas.has(d.id));
    const recolhidas = aVista(p).filter((d) => !ds.includes(d) && !(d.lista && d.espera) && !repetidas.has(d.id) && !(repetem.has(d.id) && !vetorCurto(d, p) && (p.regua?.toda.id === d.id || ds.some((x) => x.id === d.id + 1e9))) && !(d.cena && d.forma === 'grafo' && d.id > 1e9 && d.id < 2e9 && aVista(p).some((x) => x.id === d.id - 1e9 && !ds.includes(x)))).map((d) => recolher(d, e, t, estreita));
    const ms = montagens(e, quais);
    const tem = temObjetos(p) && (!quais || quais.has(OBJETOS));
    if (tem) comObjetos(ms, formasDosObjetos(e));
    else if (temObjetos(p)) recolhidas.push({ id: 'objetos', nome: 'objetos', texto: osQueCabem([...new Set(soltos(p).map((id) => nomeDeObjeto(p, id)))], estreita ? 30 : 38) });
    const daAnonima = nomesDaAnonima(p);
    const noVertice = nosVertices(p, quais);
    // o que já tem o nome escrito em algum bloco à vista não ganha caixa
    const comNome = new Set([...ms.flatMap((m) => [...(m.formas[0].nomes ?? [])].filter((n) => m.formas.every((f) => !f.nomes || f.nomes.has(n)))), ...ds.flatMap((d) => (d.cena ? (d.apontados ?? []).filter((a) => !a.campo).map((a) => a.nome) : []))]);
    const seguros = new Set(variaveisDe(p).flatMap((v) => (ehRef(v.valor) && comNome.has(v.nome) ? [v.valor.ref] : [])));
    const nosNos = new Set(semOVetor(p, ds).flatMap((d) => {
      // o índice que passou do fim não tem nó: ele fica na caixa dele
      const comNo = new Set(nosDasPosicoes(p).filter((x) => x.vetor.id === d.id).map((x) => x.k));
      return (d.apontados ?? []).filter((a) => a.eixo === 0 && comNo.has(a.valor)).map((a) => a.nome);
    }));
    const caixas = caixasDe(p, (id) => seguros.has(id) || soNoPlano.has(id) || (tem && guardados.has(id)) || (tem && !!comLugar?.has(id)), estreita, ordem, comNome, nasLinhas(p)).filter((c) => !noVertice.has(c.nome) && !nosNos.has(c.nome) && !vista.semCaixa?.includes(c.nome));
    const soltas = caixas.filter((c) => !daAnonima.has(c.nome));
    const cs = asQueCabem(soltas, p);
    if (soltas.length < caixas.length) ms.push({ papel: 'anonima', formas: (estreita ? [maximo, 620, 460] : [maximo]).map((m, i) => ({ ...blocoDaAnonima([...daAnonima].flatMap((n) => caixas.filter((c) => c.nome === n).map((c) => ({ ...c, w: Math.max(c.w, naAnonima.get(n) ?? 0) }))), m, cortar(p.pronta?.nome ?? nomeDaChamada(p, p.quadros.length - 1), 24)), ...(i && { id: `a${m}` }) })) });
    if (recolhidas.length) ms.push({ papel: 'recolhidas', formas: formasDasRecolhidas(recolhidas), peso: 0.4 });
    const dasCaixas = formasDasCaixas(cs, p, soltas.length - cs.length);
    if (dasCaixas[0].w) ms.push({ papel: 'caixas', formas: dasCaixas, peso: 0.6 });
    const fim = !soLugar && (e as Estado).fim;
    const chamadas = soLugar ? null : !recursao || (!fim && fora?.has('chamadas')) || (chamadasEm === 'no fim' && !fim) || !chamadasEm ? null : (chamadasEm === 'caminho' || chamadasEm === 'largo') && !(fim && recursao.inteira) ? blocoDoCaminho(recursao, e as Estado, recursao.caminho.colunas[chamadasEm]) : blocoDasChamadas(recursao, e as Estado);
    if (chamadas) ms.push(formasDasChamadas(chamadas, fim && recursao?.inteira && chamadasEm !== 'todas' ? 'chamadas:todas' : 'chamadas'));
    if (pilha && !fim) ms.push(formasDasChamadas(blocoDaPilha(pilha, e as Estado)));
    if (saidaViva && (!fim || saidaViva.inteira) && momentoDe(t, p).passo >= saidaViva.desde) ms.push({ papel: 'saida', formas: [soLugar ? { ...lugarDaSaida(saidaViva), por() {} } : blocoDaSaida(saidaViva, e as Estado)], peso: 0.3 });
    return { ms: comPapeis(ms), ds, tem, repetidas, cs, escondidas: soltas.length - cs.length };
  };

  /** O quanto o programa usa o que está numa vaga, de 0 a 1. */
  const pesoDoPapel = (papel: string, ids: Set<number>, usos: Map<string, number>, mais: number) =>
    (ids.size ? Math.max(...[...ids].map((id) => (usos.get(papelDe(id)) ?? 0) / mais)) : usos.has(papel) ? usos.get(papel)! / mais : (PESOS[papel.replace(/[:+].*$/, '')] ?? 0.6));

  // ----- os pedaços do trecho, cada um com o lugar de cada estrutura -----
  const planosDe = new Map<Passo, Plano>();
  /** O plano de uma função no pedaço de um passo, quando ela não estava ali. */
  const noPedaco = new Map<Passo, (classe: string) => Plano>();
  /** A parte da planta que cada passo põe na tela, quando não é ela toda. */
  const quadros = new Map<Passo, Enquadre>();
  const numeros = new Map<Plano, number>();
  const pedacoDe = (x: Plano) => numeros.get(x) ?? numeros.set(x, numeros.size).get(x)!;
  {
    const N = passos.length;
    const [BOM, MINIMO] = estreita ? [0.4, 0.31] : [0.44, 0.35];
    // onde uma estrutura nasce, some ou deixa de ser usada, a cena pode mudar
    const [nasce, some, usa] = [new Map<string, number>(), new Map<string, number>(), new Map<string, number>()];
    const papeisEm = passos.map((p) => new Set(idsDe(p).map(papelDe)));
    const usadosEm = daLinhaDe.map((s, i) => {
      const nomes = new Set(passos[i].daLinha);
      return new Set([...[...s].map(papelDe), ...emLetras(passos[i]).flatMap((x) => (nomes.has(x.nome.split('.').pop()!) || x.indices.some((a) => nomes.has(a.nome)) ? [`letras:${x.nome}`] : []))]);
    });
    papeisEm.forEach((s, i) => s.forEach((x) => {
      if (!nasce.has(x)) nasce.set(x, i);
      some.set(x, i + 1);
    }));
    usadosEm.forEach((s, i) => s.forEach((x) => usa.set(x, i + 1)));
    // perguntar quantos itens ela tem não é olhar para ela, mas ainda é falar dela: a cena não muda antes disso
    passos.forEach((p, i) => p.soTamanho?.length && aVista(p).forEach((d) => d.nomes.some((n) => p.soTamanho!.includes(n.split('.').pop()!)) && usa.set(papelDe(d.id), Math.max(usa.get(papelDe(d.id)) ?? 0, i + 1))));
    /** O primeiro passo que usa cada uma, fora o que a cria. */
    const comeca = new Map<string, number>();
    usadosEm.forEach((s, i) => s.forEach((x) => { if (!comeca.has(x) && i > (nasce.get(x) ?? 0) + 1) comeca.set(x, i); }));
    const quando = new Map<number, number>();
    for (const [m, vale] of [[nasce, 2], [some, 2], [usa, 1]] as const) for (const i of m.values()) if (i > 0 && i < N) quando.set(i, (quando.get(i) ?? 0) + vale);
    passos.forEach((p, i) => i && t.faseDe.get(p) !== t.faseDe.get(passos[i - 1]) && quando.set(i, (quando.get(i) ?? 0) + 3));
    // e onde uma que só cresce passa da metade: entre dois cortes vizinhos vale este, e a cena muda junto com ela
    for (const { ate } of [...t.metade.values(), ...[...t.prontas.values()].map((x) => ({ ate: x.de }))]) { const i = passos.findIndex((p) => p.passo >= ate); if (i > 0) quando.set(i, (quando.get(i) ?? 0) + 3); }
    // e onde começa a saída que é o resultado
    const viva = acharSaidaViva(passos, estreita);
    const primeira = viva ? passos.findIndex((p) => p.passo >= viva.desde) : 0;
    if (primeira > 0) quando.set(primeira, (quando.get(primeira) ?? 0) + 3);
    const cortes: number[] = [0, N];
    for (const [i] of [...quando].sort((a, b) => b[1] - a[1] || a[0] - b[0])) if (cortes.length < 11 && cortes.every((c) => Math.abs(c - i) >= Math.max(3, N * 0.03))) cortes.push(i);
    cortes.sort((a, b) => a - b);
    // a metade que acaba logo depois de um corte acaba nele: a cena muda uma vez só
    for (const m of t.metade.values()) {
      const i = passos.findIndex((p) => p.passo >= m.ate);
      const corte = [...cortes].reverse().find((c) => c <= i);
      if (corte && i - corte < Math.max(3, N * 0.03)) m.ate = Math.min(m.ate, passos[corte].passo);
    }
    /** Dois passos com a mesma chave mostram as mesmas peças. */
    const oQueMostra = (p: Passo) => `${t.faseDe.get(p)}/${classeDe(p)}${semCaixas.has(p) ? '-' : ''}/${faseDe(p)}/${temObjetos(p) ? 'o' : ''}/${aVista(p).map((d) => `${d.id}${d.forma}${d.cena ? 'c' : ''}${naMetade(t, d.id, p) ? 'm' : ''}${estaPronta(t, d.id, p) ? 'p' : ''}`)}/${emLetras(p).map((l) => l.nome)}/${p.reta && retas.has(p.reta) ? 1 : 0}/${planos.map((x) => (blocoDoPlano(x, p) ? 1 : 0))}/${nomesDasCaixas.get(p)?.length ?? 0}/${nomesNaAnonima.get(p) ?? ''}/${p.desenhos.reduce((n, d) => n + (d.apontados?.length ?? 0), 0)}`;
    interface Amostra {
      passos: Passo[];
      quantos: number;
      vagas: Map<string, Vagas>;
      usos: Map<string, number>;
      /** Em quantos passos a função de agora segura cada desenho. */
      maos: Map<string, number>;
    }
    // no telefone, a tabela ou o desenho que só existe num instante do programa não guarda lugar o resto do tempo: a cena se abre para ele e volta
    const passageiros = new Set(estreita ? [...nasce].flatMap(([x, i]) => (comForma.has(x) && some.get(x)! < N && some.get(x)! - i <= N * 0.04 ? [x] : [])) : []);
    const temPassageiro = papeisEm.map((s) => passageiros.size > 0 && [...s].some((x) => passageiros.has(x)));
    /** De cada pedaço sem corte e de cada função, os passos que mostram coisas diferentes. */
    const amostra = cortes.slice(1).map((ate, j) => {
      const m = new Map<string, Amostra>();
      const vistos = new Set<string>();
      const deFora = new Map<string, Passo[]>();
      for (let i = cortes[j]; i < ate; i++) {
        const p = passos[i];
        const c = classeDe(p);
        const x: Amostra = m.get(c) ?? { passos: [], quantos: 0, vagas: new Map(), usos: new Map(), maos: new Map() };
        m.set(c, x);
        x.quantos++;
        for (const u of usadosEm[i]) x.usos.set(u, (x.usos.get(u) ?? 0) + 1);
        for (const u of new Set(naMaoDe[i].map(papelDe))) x.maos.set(u, (x.maos.get(u) ?? 0) + 1);
        const chave = oQueMostra(p);
        if (vistos.has(chave)) continue;
        vistos.add(chave);
        if (temPassageiro[i]) (deFora.get(c) ?? deFora.set(c, []).get(c)!).push(p);
        else x.passos.push(p);
      }
      // a função que só aparece com ele é medida com ele
      for (const [c, ps] of deFora) if (!m.get(c)!.passos.length) m.get(c)!.passos.push(...ps);
      for (const x of m.values())
        if (x.passos.length > 24) {
          // um índice que saiu do vetor volta a ser uma caixa
          const quantas = (p: Passo) => variaveisDe(p).length - p.desenhos.reduce((n, d) => n + (d.apontados?.length ?? 0), 0);
          x.passos = [x.passos.reduce((a, b) => (quantas(b) > quantas(a) ? b : a)), ...Array.from({ length: 24 }, (_, k) => x.passos[Math.floor((k * x.passos.length) / 24)])];
        }
      return m;
    });
    const vagasDe = (x: { passos: Passo[]; vagas: Map<string, Vagas> }, fora: Set<string>) => {
      const chave = [...fora].join();
      let vs = x.vagas.get(chave);
      if (!vs) {
        x.vagas.set(chave, (vs = new Map()));
        for (const p of x.passos) juntar(vs, pecasDe({ passo: p, pecas: {} }, fora, true).ms);
      }
      return vs;
    };
    /** O plano dos passos de `a` a `b` (em cortes), só com as funções `de` quando elas vêm. */
    const feitos = new Map<string, { plano: Plano; custo: number; quantos: number }>();
    const planoDe = (a: number, b: number, de?: string) => {
      const chave = `${a}/${b}/${de ?? ''}`;
      const ja = feitos.get(chave);
      if (ja) return ja;
      const xs = amostra.slice(a, b).flatMap((m) => (de === undefined ? [...m.values()] : m.has(de) ? [m.get(de)!] : []));
      const quantos = xs.reduce((n, x) => n + x.quantos, 0);
      const usos = new Map<string, number>();
      for (const x of xs) for (const [k, n] of x.usos) usos.set(k, (usos.get(k) ?? 0) + n);
      const mais = Math.max(1, ...usos.values());
      const pesos = (vs: Vagas) => new Map([...vs].map(([papel, v]) => [papel, pesoDoPapel(papel, v.ids, usos, mais)]));
      const planoCom = (fora: Set<string>, folga = folgas) => {
        const vs = unir(xs.map((x) => vagasDe(x, fora)));
        return { ...planejar(vs, pesos(vs), vista, folga, false, lugarDoPapel), fora };
      };
      // no telefone a tabela de correntes sai do começo ao fim, e não só nos pedaços apertados: os outros não trocam de lugar
      const semCorrentes = estreita ? [...correntes].map(papelDe) : [];
      let plano = planoCom(new Set(semCorrentes));
      // (também a que anda junto com outro vetor da mesma linha: `filho` e `volta`)
      const daTabela = [...repetem].filter((id) => [...plano.vs.values()].some((v) => v.ids.has(id))).map(papelDe);
      // antes de as ligações do grafo encurtarem, sai a tabela que repete o que ele diz
      const comTudo = daTabela.length ? planoCom(new Set(semCorrentes), { ...folgas, soltas: true }).planta.menor : plano.planta.menor;
      if (daTabela.length && comTudo < (comVetorCurto ? (estreita ? 0.42 : 0.5) : 0.6)) {
        const sem = planoCom(new Set([...semCorrentes, ...daTabela]));
        const semEla = planoCom(new Set([...semCorrentes, ...daTabela]), { ...folgas, soltas: true }).planta.menor;
        if (semEla > comTudo * (comVetorCurto ? 1.1 : comTudo < (estreita ? 0.42 : 0.5) ? 1 : 1.08)) plano = sem;
      }
      // a lista de um laço que só espera a chamada de dentro é a primeira a ceder o lugar
      const deLaco = [...plano.vs].flatMap(([papel, v]) => ([...v.ids].some((id) => listas.has(id)) && !v.ids.has(OBJETOS) ? [papel] : []));
      if (deLaco.length && plano.planta.menor < BOM) {
        const sem = planoCom(new Set([...plano.fora, ...deLaco]));
        if (sem.planta.menor > plano.planta.menor * 1.02) plano = sem;
      }
      let perdido = 0;
      // o que não cabe com letra de ler: sai primeiro o que o programa não usa neste pedaço
      const doPedaco = new Set(xs.flatMap((x) => [...vagasDe(x, new Set())].flatMap(([, v]) => [...v.ids].map(papelDe))));
      const emUso = (x: string) => Math.max(usos.get(x) ?? 0, xs.reduce((n, y) => n + (y.maos.get(x) ?? 0), 0) * 0.5) / quantos;
      // o vetor recolhido ainda mostra as casas; o desenho e a tabela perdem a forma, e por isso ficam até o último caso
      const perdeForma = (x: string) => comForma.has(x);
      const podem = [...doPedaco].filter((x) => x !== papelDe(OBJETOS)).sort((x, y) => emUso(x) - emUso(y) || Number(perdeForma(x)) - Number(perdeForma(y)));
      /** O que o programa já largou quando o pedaço começa: nenhuma linha volta a falar dele. */
      const largados = podem.filter((x) => (usa.get(x) ?? 0) <= cortes[a] && !xs.some((y) => y.maos.has(x)));
      const custaPouco = (x: string) => (perdeForma(x) ? 0.05 : 0.03);
      // um só recolhido às vezes não basta para a letra crescer, mas dois ou três juntos sim
      let tentados: string[] = [];
      // a última cena nunca fica só com linhas de texto: o que sobra nela é o resultado
      const doFim = b === cortes.length - 1 && (de === undefined || de === classeDe(ultimo)) ? papeisEm[N - 1] : new Set<string>();
      // no telefone, o que a linha usa não fica miúdo ao lado do que já foi largado ou ainda nem começou: esses saem juntos, antes de tudo. O desenho que nasce agora fica: é dele que a linha fala
      if (estreita && plano.planta.menor < 0.36) {
        const parados = podem.filter((x) => !emUso(x) && !plano.fora.has(x));
        for (const [saem, vale] of [[parados.filter((x) => largados.includes(x)), 1.05], [parados.filter((x) => (comeca.get(x) ?? N) >= cortes[b] && !(perdeForma(x) && (nasce.get(x) ?? 0) >= cortes[a])), 1.1]] as [string[], number][]) {
          if (!saem.length || (doFim.size && [...doFim].every((y) => plano.fora.has(y) || saem.includes(y)))) continue;
          const sem = planoCom(new Set([...plano.fora, ...saem]));
          if (sem.planta.menor < plano.planta.menor * vale) continue;
          plano = sem;
          perdido += saem.reduce((n, y) => n + custaPouco(y), 0);
        }
      }
      for (const x of podem) {
        if (doFim.has(x) && [...doFim].every((y) => y === x || plano.fora.has(y) || tentados.includes(y))) continue;
        const parte = emUso(x);
        const { menor } = plano.planta;
        if (doPedaco.size - plano.fora.size < 2 || menor >= BOM) break;
        // o que a linha usa só vira uma linha de texto em último caso
        const limite = parte > 0 ? MINIMO * (perdeForma(x) ? 0.72 : parte < 0.06 ? 1 : parte < 0.15 ? 0.86 : 0.72) : perdeForma(x) ? MINIMO * 0.86 : BOM;
        if (menor >= limite || (usos.get(x) ?? 0) >= mais * 0.5) continue;
        const sem = planoCom(new Set([...plano.fora, ...tentados, x]));
        if (sem.planta.menor < menor * 1.08) {
          if (!parte && !perdeForma(x)) tentados.push(x);
          continue;
        }
        // antes do que a linha usa, sai o que ela já largou, mesmo quando é um desenho; e antes do que perde a forma, o que ela usa bem menos
        const jeitos = parte > 0 ? [largados, ...(perdeForma(x) ? [0.5, 0.75].map((k) => [...new Set([...largados, ...podem.filter((y) => !comForma.has(y) && emUso(y) < parte * k)])]) : [])].map((ys) => ys.filter((y) => y !== x && !plano.fora.has(y))) : [];
        let trocou = false;
        for (const saem of jeitos) {
          const semEles = saem.length && !([...doFim].every((y) => plano.fora.has(y) || saem.includes(y)) && doFim.size) ? planoCom(new Set([...plano.fora, ...saem])) : null;
          if (semEles && semEles.planta.menor >= Math.min(limite, sem.planta.menor * 0.92) && semEles.planta.menor > menor) {
            plano = semEles;
            perdido += saem.reduce((n, y) => n + custaPouco(y) + emUso(y) * 2, 0);
            tentados = [];
            trocou = true;
            break;
          }
        }
        if (trocou) continue;
        plano = sem;
        perdido += (perdeForma(x) ? 0.12 : 0.06) * (1 + tentados.length) + parte * 2;
        tentados = [];
      }
      // uma grade de uma letra por casa é uma figura: ela diz o que tem para dizer mesmo pequena
      const figuras = new Set([...t.tabela.keys()].filter((id) => (t.letras.get(id) ?? 9) < 2).map(papelDe));
      // quem saiu primeiro volta se, com as outras recolhidas, a letra já não perde com ele: antes de todos, o que a linha usa e o que perde a forma
      for (const x of [...plano.fora].filter((x) => podem.includes(x)).sort((x, y) => Number(perdeForma(y)) - Number(perdeForma(x)) || emUso(y) - emUso(x))) {
        const { menor } = plano.planta;
        const volta = new Set([...plano.fora].filter((y) => y !== x));
        const com = planoCom(volta);
        // a tabela que repete o desenho não volta à custa das ligações dele
        const cabe = daTabela.includes(x) ? planoCom(volta, { ...folgas, soltas: true }).planta.menor : com.planta.menor;
        if (cabe < Math.min(BOM, menor * (figuras.has(x) ? 0.84 : emUso(x) > 0.15 ? 0.9 : 0.97)) || (!figuras.has(x) && cabe < Math.min(menor, MINIMO))) continue;
        plano = com;
        perdido = Math.max(0, perdido - (perdeForma(x) ? 0.12 : 0.06) - emUso(x) * 2);
      }
      // o lugar guardado para quem só aparece em outra parte deste pedaço é um buraco na cena
      const area = (papel: string) => plano.vs.get(papel)?.maior.area ?? 0;
      const tudo = [...plano.vs.keys()].reduce((n, x) => n + area(x), 0) || 1;
      const buraco = xs.reduce((n, x) => n + x.quantos * (1 - [...vagasDe(x, plano.fora).keys()].reduce((k, y) => k + area(y), 0) / tudo), 0);
      const r = { plano, custo: (perdido - plano.planta.nota) * quantos + buraco * 0.6, quantos };
      feitos.set(chave, r);
      return r;
    };
    /** Quantas vezes, de um corte a outro, uma função passa a vez para a outra. */
    const trocas = cortes.slice(1).map((ate, j) => passos.slice(cortes[j], ate).reduce((n, p, i) => n + (i && classeDe(p) !== classeDe(passos[cortes[j] + i - 1]) ? 1 : 0), 0));
    const preco = Math.max(6, N * 0.16);
    /** Uma cena só para todas as funções, ou uma para cada uma quando elas quase não se alternam. */
    const doPrograma = (papel: string) => !['caixas', 'recolhidas', 'chamadas', 'anonima'].includes(papel.replace(/\++$/, ''));
    const melhorDe = (a: number, b: number) => {
      const junta = planoDe(a, b);
      const classes = [...new Set(amostra.slice(a, b).flatMap((m) => [...m.keys()]))];
      const vezes = trocas.slice(a, b).reduce((x, y) => x + y, 0) * Math.max(2, N * 0.03);
      if (classes.length < 2 || classes.length > 6 || vezes > junta.custo) return { custo: junta.custo, planos: new Map<string, Plano>(), junta };
      const cada = classes.map((c) => [c, planoDe(a, b, c)] as const);
      // a mesma estrutura em outra forma a cada chamada confunde mais do que a letra um pouco menor, e no telefone a que vira uma linha de texto e volta também
      const formas = new Map<string, Set<string>>();
      for (const [, x] of cada) for (const [papel, forma] of [...[...x.plano.lugares].map(([papel, l]) => [papel, l.id]), ...(estreita ? [...x.plano.fora] : []).map((papel) => [papel, 'recolhida'])]) if (doPrograma(papel)) (formas.get(papel) ?? formas.set(papel, new Set()).get(papel)!).add(forma);
      const trocam = [...formas.values()].filter((s) => s.size > 1).length;
      const custo = cada.reduce((n, [, x]) => n + x.custo, vezes + trocam * N * 0.1);
      return custo < junta.custo ? { custo, planos: new Map(cada.map(([c, x]) => [c, x.plano])), junta } : { custo: junta.custo, planos: new Map<string, Plano>(), junta };
    };
    const ks = dividir(cortes, (a, b) => melhorDe(a, b).custo, preco);
    // as chamadas de uma recursão que se divide só entram quando a letra do resto continua boa ou quase não muda
    const pedacos = ks.slice(1).map((b, j) => ({ de: cortes[ks[j]], ate: cortes[b], ...melhorDe(ks[j], b) }));
    const finais = new Map<Plano, Plano>();
    if (recursao) {
      const com = (x: Plano, { w, h }: { w: number; h: number }) => {
        const vs = unir([x.vs]);
        juntar(vs, [formasDasChamadas({ w, h, letra: 0.8, por() {} })]);
        return { vs, pesos: new Map([...vs].map(([papel, v]) => [papel, v.ids.size ? 1 : (PESOS[papel] ?? 0.6)])) };
      };
      const usam = pedacos.flatMap((x) => (x.planos.size ? [...x.planos.values()] : [x.junta.plano]));
      /** Os planos em que só a função que se chama de novo aparece, cada função com o dela. */
      const quemSeDivide = new Set(pedacos.flatMap((x) => [...x.planos].flatMap(([c, y]) => (passos.slice(x.de, x.ate).some((p) => p.quadros[p.quadros.length - 1]?.funcao === recursao.funcao && classeDe(p) === c) ? [y] : []))));
      // a árvore inteira ou, se ela não couber com letra de ler, só o caminho aberto
      for (const como of ['todas', 'largo', 'caminho'] as const) {
        if (chamadasEm || (como === 'todas' && !recursao.inteira)) continue;
        const novas = usam.map((x) => ({ x, ...com(x, como === 'todas' ? recursao : { w: recursao.larguraDoCaminho(recursao.caminho.colunas[como]), h: recursao.caminho.h }) }));
        const cabe = ({ x, vs, pesos }: (typeof novas)[number]) => {
          const { menor } = planejar(vs, pesos, vista, folgas, false, lugarDoPapel).planta;
          // a coluna a mais só vale quando não tira lugar das estruturas
          if (como === 'largo') {
            const justo = com(x, { w: recursao.larguraDoCaminho(recursao.caminho.colunas.caminho), h: recursao.caminho.h });
            const [la, daqui] = [planejar(justo.vs, justo.pesos, vista, folgas, true, lugarDoPapel), planejar(vs, pesos, vista, folgas, true, lugarDoPapel)];
            const cede = [...la.lugares].some(([papel, l]) => papel !== 'chamadas' && (daqui.lugares.get(papel)?.id !== l.id || daqui.lugares.get(papel)!.escala < l.escala * 0.97));
            if (cede) return false;
          }
          return menor >= (como === 'todas' ? (estreita ? 0.33 : 0.5) : estreita ? 0.3 : 0.43) || menor >= Math.max(x.planta.menor * 0.85, 0.36) || (!estreita && menor >= x.planta.menor * 0.91);
        };
        const cabem = novas.filter(cabe);
        // no telefone, a função que junta os pedaços enche a tela, mas a que se divide não: a árvore fica na cena dela
        if (cabem.length < novas.length && !(estreita && como === 'todas' && quemSeDivide.size && cabem.some(({ x }) => quemSeDivide.has(x)) && [...quemSeDivide].every((x) => cabem.some((y) => y.x === x)))) continue;
        chamadasEm = como;
        for (const { x } of novas) if (!cabem.some((y) => y.x === x)) x.fora = new Set([...x.fora, 'chamadas']);
        // a cena sem ela, que é a mais cheia, diz de que lado cada uma fica
        const cheio = novas.find(({ x }) => x.fora.has('chamadas'));
        const la = cheio && planejar(cheio.x.vs, cheio.pesos, vista, folgas, true, lugarDoPapel);
        for (const { x, vs, pesos } of cabem) finais.set(x, { ...planejar(vs, pesos, vista, folgas, true, lugarDoPapel, la && { formas: new Map(), ordem: 'melhor', antes: la }), fora: x.fora });
      }
      // sem lugar para nenhuma das duas, ela fica para o fim, quando as estruturas de dentro já saíram
      if (!chamadasEm && recursao.inteira) chamadasEm = 'no fim';
    }
    const pesosDe = (de: number, ate: number, vs: Vagas) => {
      const usos = new Map<string, number>();
      for (let i = de; i < ate; i++) for (const x of usadosEm[i]) usos.set(x, (usos.get(x) ?? 0) + 1);
      const mais = Math.max(1, ...usos.values());
      return new Map([...vs].map(([papel, v]) => [papel, pesoDoPapel(papel, v.ids, usos, mais)]));
    };
    // a saída que é o resultado fica à vista enquanto cresce, quando a letra das estruturas não perde com isso
    const comSaida = viva ? pedacos.filter((x) => passos[x.ate - 1].passo >= viva.desde) : [];
    if (viva && comSaida.length) viva.desde = Math.max(comSaida[0].de ? passos[comSaida[0].de].passo : 0, 0);
    // inteira, ou só as últimas linhas dela
    for (const n of viva ? [...new Set([viva.linhas, Math.min(viva.linhas, 5), Math.min(viva.linhas, 3)])] : []) {
      const tenta: SaidaViva = { ...viva!, linhas: n, inteira: viva!.inteira && n === viva!.linhas };
      const lugar: Montavel = { papel: 'saida', formas: [{ ...lugarDaSaida(tenta), letra: 0.87, por() {} }] };
      const novas = comSaida.flatMap((x) => (x.planos.size ? [...x.planos.values()] : [x.junta.plano]).map((y) => {
        const base = finais.get(y)?.vs ?? y.vs;
        const vs = unir([base]);
        juntar(vs, [lugar]);
        const com = (q: Vagas, folga = folgas) => planejar(q, pesosDe(x.de, x.ate, q), vista, folga, true, lugarDoPapel);
        if (!base.size) return { y, vs, cabe: true, depois: null };
        const [antes, depois] = [base, vs].map((q) => com(q, { ...folgas, soltas: true }));
        const perde = (z: Plano, papel: string) => z.vs.get(papel)?.formas.get(z.lugares.get(papel)?.id ?? '')?.perde ?? 0;
        const quebra = [...base.keys()].some((papel) => perde(depois, papel) > perde(antes, papel) + 0.08);
        const cabe = !quebra && (depois.planta.menor >= BOM * 0.88 || depois.planta.menor >= antes.planta.menor * 0.97);
        return { y, vs, cabe, depois: cabe ? com(vs) : null };
      }));
      if (!novas.every((x) => x.cabe)) continue;
      saidaViva = tenta;
      for (const { y, vs, depois } of novas) {
        if (finais.has(y) && depois) finais.set(y, { ...depois, fora: y.fora });
        else y.vs = vs;
      }
      break;
    }
    const doPasso = (x: (typeof pedacos)[number], i: number) => x.planos.get(classeDe(passos[i])) ?? x.junta.plano;
    // a mesma estrutura fica na mesma forma do começo ao fim: a da maior parte dos passos, onde a letra não perde com isso
    const formasDe = new Map<string, Map<string, number>>();
    const ordens = new Map<Ordem, number>();
    for (const x of pedacos)
      for (let i = x.de; i < x.ate; i++) {
        const y = doPasso(x, i);
        if (!finais.has(y)) finais.set(y, { ...planejar(y.vs, pesosDe(x.de, x.ate, y.vs), vista, folgas, true, lugarDoPapel), fora: y.fora });
        ordens.set(finais.get(y)!.planta.ordem, (ordens.get(finais.get(y)!.planta.ordem) ?? 0) + 1);
        for (const [papel, l] of finais.get(y)!.lugares) {
          const deles = formasDe.get(papel) ?? formasDe.set(papel, new Map()).get(papel)!;
          deles.set(l.id, (deles.get(l.id) ?? 0) + (papeisEm[i].has(papel) ? 1 : 0.1));
        }
      }
    // uma árvore não vira lista recuada no meio do programa: ou é uma do começo ao fim, ou é a outra, a que deixa a cena melhor no conjunto
    const recuam = [...formasDe].filter(([, deles]) => deles.has('recuada')).map(([papel]) => papel);
    for (const papel of recuam) {
      const usam = pedacos.flatMap((x) => [...new Set(x.planos.size ? [...x.planos.values()] : [x.junta.plano])].flatMap((y) => { const f = finais.get(y); return f?.vs.has(papel) ? [{ x, f, y }] : []; }));
      const jeitos = [true, false].map((lista) => usam.map(({ x, f, y }) => {
        const v = f.vs.get(papel)!;
        const formas = new Map([...v.formas].filter(([id]) => (id === 'recuada') === lista));
        if (!formas.size) return { y, z: f, nota: (f.planta.nota - 0.6) * (x.ate - x.de) };
        const vs: Vagas = new Map(f.vs).set(papel, { ...v, formas, maior: { ...v.maior, formas: new Set(formas.keys()) } });
        const z = { ...planejar(vs, pesosDe(x.de, x.ate, vs), vista, folgas, true, lugarDoPapel), fora: f.fora };
        return { y, z, nota: z.planta.nota * (x.ate - x.de) };
      }));
      const [lista, arvore] = jeitos.map((xs) => xs.reduce((n, x) => n + x.nota, 0));
      for (const { y, z } of jeitos[lista > arvore ? 0 : 1]) finais.set(y, z);
      const deles = formasDe.get(papel)!;
      if (lista > arvore) deles.set('recuada', Infinity); else deles.delete('recuada');
    }
    const fixas: Fixas = { formas: new Map([...formasDe].map(([papel, deles]) => [papel, [...deles].reduce((a, b) => (b[1] > a[1] ? b : a))[0]])), ordem: [...ordens].reduce((a, b) => (b[1] > a[1] ? b : a))[0] };
    const usados = pedacos.flatMap((x) => [...new Set(x.planos.size ? [...x.planos.values()] : [x.junta.plano])].flatMap((y) => (finais.has(y) ? [{ y, antes: finais.get(y)!, pesos: pesosDe(x.de, x.ate, finais.get(y)!.vs) }] : [])));
    const emPe = (forma?: string) => /^p/.test(forma ?? '');
    /** O plano com essas formas, se a letra não perde demais com elas. */
    const comFormas = ({ y, antes, pesos }: (typeof usados)[number], quais: Fixas) => {
      const depois = { ...planejar(antes.vs, pesos, vista, folgas, true, lugarDoPapel, quais), fora: y.fora };
      // deitado ou em pé é o que mais muda a cara de um vetor ou de uma tabela: para isso a letra cede mais
      const virou = [...depois.lugares].some(([papel, l]) => emPe(l.id) !== emPe(antes.lugares.get(papel)?.id));
      const quebrou = [...depois.lugares].some(([papel, l]) => (y.vs.get(papel)?.formas.get(l.id)?.perde ?? 0) > (y.vs.get(papel)?.formas.get(antes.lugares.get(papel)?.id ?? '')?.perde ?? 9) + (virou ? 0.4 : 0.2));
      return !quebrou && depois.planta.nota > antes.planta.nota - (virou ? 0.8 : PERDA_PELA_FORMA) ? depois : null;
    };
    for (const u of usados) {
      const { y, antes } = u;
      if (antes.planta.ordem === fixas.ordem && ![...antes.lugares].some(([papel, l]) => fixas.formas.get(papel) !== l.id)) continue;
      let depois = comFormas(u, fixas);
      // quando não dá para todas de uma vez, uma por uma: as que viram, primeiro
      if (!depois) {
        const vira = (papel: string) => Number(emPe(antes.lugares.get(papel)?.id) !== emPe(fixas.formas.get(papel)));
        let formas = new Map<string, string>();
        for (const papel of [...antes.lugares].filter(([papel, l]) => /^[vm]:/.test(papel) && fixas.formas.has(papel) && fixas.formas.get(papel) !== l.id).map(([papel]) => papel).sort((a, b) => vira(b) - vira(a))) {
          const com = new Map(formas).set(papel, fixas.formas.get(papel)!);
          const z = comFormas(u, { formas: com, ordem: 'melhor' });
          if (z) [depois, formas] = [z, com];
        }
      }
      if (depois) finais.set(y, depois);
    }
    // a que ainda está deitada numa cena e em pé em outra fica do jeito que serve para todas, se houver um
    for (const papel of formasDe.keys()) {
      const onde = usados.filter(({ y }) => finais.get(y)!.lugares.has(papel));
      const agora = new Set(onde.map(({ y }) => finais.get(y)!.lugares.get(papel)!.id));
      if (!/^[vm]:/.test(papel) || new Set([...agora].map(emPe)).size < 2) continue;
      for (const forma of agora) {
        const novos = onde.map((u) => {
          const z = finais.get(u.y)!;
          if (emPe(z.lugares.get(papel)!.id) === emPe(forma)) return z;
          // as outras como estão ou, se assim não couber, do jeito que der sem virar nenhuma
          const livre = () => { const x = comFormas({ ...u, antes: z }, { formas: new Map([[papel, forma]]), ordem: 'melhor' }); return x && [...x.lugares].every(([q, l]) => q === papel || emPe(l.id) === emPe(z.lugares.get(q)?.id)) ? x : null; };
          return comFormas({ ...u, antes: z }, { formas: new Map([...z.lugares].map(([x, l]) => [x, x === papel ? forma : l.id])), ordem: 'melhor' }) ?? livre();
        });
        if (novos.some((z) => !z || emPe(z.lugares.get(papel)!.id) !== emPe(forma))) continue;
        onde.forEach(({ y }, i) => finais.set(y, novos[i]!));
        break;
      }
    }
    // de uma cena para a seguinte, cada estrutura fica onde estava sempre que a letra quase não perde com isso
    const arrumados = new Set<Plano>();
    let anterior: Plano | undefined;
    for (const x of pedacos)
      for (let i = x.de; i < x.ate; i++) {
        const y = doPasso(x, i);
        const agora = finais.get(y)!;
        if (anterior && !arrumados.has(y) && quantasMexem(anterior, agora)) {
          const formas = new Map([...agora.lugares].map(([papel, l]) => [papel, l.id]));
          const [antes, pesos] = [anterior, pesosDe(x.de, x.ate, agora.vs)];
          // entre duas funções que se alternam, ela sairia do lugar a cada chamada
          const preso = x.planos.size > 1 ? 2.5 : 1;
          const vale = (z: Plano) => z.planta.nota - 0.1 * preso * quantasMexem(antes, z);
          let melhor = agora;
          // com as formas dela ou, quando só entrou uma estrutura nova, com as que as outras tinham na cena de antes
          const comoAntes = new Map([...formas].map(([papel, id]) => { const era = antes.lugares.get(papel)?.id; return [papel, era !== undefined && agora.vs.get(papel)?.formas.has(era) ? era : id]; }));
          const cresceu = [...antes.lugares.keys()].every((papel) => agora.lugares.has(papel) || !doPrograma(papel));
          for (const fs of cresceu && [...comoAntes].some(([papel, id]) => formas.get(papel) !== id) ? [formas, comoAntes] : [formas])
            for (const ordem of new Set<Ordem>([agora.planta.ordem, 'dada', 'altas', 'largas', 'principal'])) {
              const z = { ...planejar(agora.vs, pesos, vista, folgas, true, lugarDoPapel, { formas: fs, ordem, antes }), fora: agora.fora };
              if (vale(z) > vale(melhor) + 1e-6 && z.planta.menor > agora.planta.menor * 0.9 && z.planta.nota > agora.planta.nota - 0.15 * preso) melhor = z;
            }
          finais.set(y, melhor);
        }
        arrumados.add(y);
        anterior = finais.get(y)!;
      }
    // num pedaço curto, quem cresceu para encher a sobra encolheria logo depois: ela já começa perto do tamanho em que vai ficar
    const zoomDe = (z: Plano) => Math.min(vista.w / z.planta.w, vista.h / z.planta.h);
    for (const [k, x] of pedacos.entries())
      for (const outro of x.planos.size ? [] : [pedacos[k + 1], pedacos[k - 1]]) {
        if (!outro || outro.planos.size || outro.ate - outro.de < x.ate - x.de) continue;
        const [aqui, la] = [finais.get(x.junta.plano)!, finais.get(outro.junta.plano)!];
        for (const [papel, l] of aqui.lugares) {
          const q = la.lugares.get(papel);
          const vezes = q && q.id === l.id ? (l.escala * zoomDe(aqui)) / (q.escala * zoomDe(la)) : 1;
          if (vezes > 1.2 && l.escala > 1) aqui.lugares.set(papel, { ...l, escala: Math.max(1, (l.escala * 1.18) / vezes) });
        }
      }
    // a que passa da metade no meio de um pedaço: se as formas de antes não cabem bem na vaga, ela já começa na que vai ter
    for (const [id, m] of t.metade) {
      const i = passos.findIndex((p) => p.passo >= m.ate) - 1;
      const x = pedacos.find((q) => q.de <= i && i < q.ate);
      if (!x) continue;
      const plano = finais.get(doPasso(x, i))!;
      const peca = pecasDe({ passo: passos[i], pecas: {} }, plano.fora, true).ms.find((q) => q.ids?.includes(id));
      const vaga = peca && plano.lugares.get(peca.papel);
      if (vaga && !peca.formas.some((b) => b.id === vaga.id) && naVaga(peca, vaga).k < 0.85) t.metade.delete(id);
    }
    for (const x of pedacos) {
      const deCada = (classe: string) => {
        const y = x.planos.get(classe) ?? x.junta.plano;
        // a função que não apareceu neste pedaço vê a cena de todas, que ninguém tinha pedido ainda
        if (!finais.has(y)) finais.set(y, { ...planejar(y.vs, pesosDe(x.de, x.ate, y.vs), vista, folgas, true, lugarDoPapel), fora: y.fora });
        return finais.get(y)!;
      };
      for (let i = x.de; i < x.ate; i++) {
        planosDe.set(passos[i], finais.get(doPasso(x, i))!);
        noPedaco.set(passos[i], deCada);
      }
      // o lugar guardado para quem só aparece bem antes ou bem depois não precisa estar na tela: a câmera enquadra o que está em cena
      const papeis = new Map<string, string[]>();
      const deles = passos.slice(x.de, x.ate).map((p) => {
        const plano = planosDe.get(p)!;
        const chave = `${pedacoDe(plano)}/${oQueMostra(p)}`;
        let r = papeis.get(chave);
        if (!r) papeis.set(chave, (r = pecasDe({ passo: p, pecas: {} }, plano.fora, true).ms.map((m) => m.papel).filter((q) => plano.lugares.has(q))));
        return r;
      });
      enquadrar(passos.slice(x.de, x.ate).map((p) => planosDe.get(p)!), deles, Math.max(20, Math.round(N * 0.1)), folgas, vista).forEach((q, i) => q && quadros.set(passos[x.de + i], q));
    }
    // a estrutura que o laço percorre fica aberta enquanto uma variável anda nela, e no lugar dela recolhe quem o laço não usa
    const fechadas = new Set([...new Set(planosDe.values())].flatMap((y) => [...y.fora].filter((x) => comForma.has(x))));
    for (const x of fechadas) {
      const usada = (i: number) => usadosEm[i].has(x) && planosDe.get(passos[i])!.fora.has(x);
      for (let i = 0; i < N; i++) {
        if (!usada(i)) continue;
        const plano = planosDe.get(passos[i])!;
        const de = i;
        let ate = i + 1;
        for (let k = ate; k < N && k - ate < 3 && planosDe.get(passos[k]) === plano; k++) if (usada(k)) ate = k + 1;
        i = ate;
        // andar é apontar para um nó depois do outro
        const onde = new Set(passos.slice(de, ate).flatMap((p) => p.desenhos.flatMap((d) => (d.cena && papelDe(d.id) === x ? (d.apontam ?? []).filter(([n]) => p.daLinha?.includes(n)).map(([n, em]) => `${n} ${em}`) : []))));
        const nomes = [...onde].map((k) => k.split(' ')[0]);
        if (ate - de < 4 || !nomes.some((n) => nomes.filter((o) => o === n).length > 2)) continue;
        // já se vê como grafo ou árvore: abrir também as listas só faria a cena trocar de lugar
        if (passos.slice(de, ate).every((p) => p.desenhos.some((d) => d.id > 1e9 && d.id < 2e9 && d.forma !== 'vetor' && papelDe(d.id - 1e9) === x && !plano.fora.has(papelDe(d.id))))) continue;
        // o que vem depois do laço e já é o fim fica como ele
        if (N - ate < Math.max(4, N * 0.03) && passos.slice(ate).every((p) => planosDe.get(p) === plano)) ate = N;
        const emUso = new Set(usadosEm.slice(de, ate).flatMap((s) => [...s]));
        const parados = [...plano.lugares.keys()].filter((papel) => (plano.vs.get(papel)?.ids.size ?? 0) && !emUso.has(papel) && papel !== 'objetos');
        for (const saem of [[], parados.filter((papel) => !comForma.has(papel)), parados]) {
          const fora = new Set([...[...plano.fora].filter((y) => y !== x), ...saem]);
          const vs: Vagas = new Map();
          const vistos = new Set<string>();
          for (const p of passos.slice(de, ate)) { const chave = oQueMostra(p); if (!vistos.has(chave) && vistos.add(chave)) juntar(vs, pecasDe({ passo: p, pecas: {} }, fora, true).ms); }
          const formas = new Map([...plano.lugares].flatMap(([papel, l]) => (vs.has(papel) ? [[papel, l.id] as const] : [])));
          const novo = { ...planejar(vs, pesosDe(de, ate, vs), vista, folgas, true, lugarDoPapel, { formas, ordem: 'melhor', antes: plano }), fora };
          if (!novo.lugares.has(x) || novo.planta.menor < Math.max(estreita ? 0.27 : 0.36, plano.planta.menor * 0.92)) continue;
          for (const p of passos.slice(de, ate)) { planosDe.set(p, novo); quadros.delete(p); }
          break;
        }
      }
    }
  }

  // a última cena é o resultado: o que ficou nela com lugar para ser desenhado não vira uma linha de texto
  {
    const plano = planosDe.get(ultimo);
    const daTabela = new Set([...repetem].map(papelDe));
    const recolhidas = plano ? aVista(ultimo).map((d) => papelDe(d.id)).filter((x) => plano.fora.has(x) && !daTabela.has(x)) : [];
    // todas ou, se a letra ficar miúda, as que perdem mais como texto
    const perdem = recolhidas.filter((x) => comForma.has(x));
    // a que acabou sem nada dentro já disse tudo: numa linha, ela dá lugar para o resultado
    const semNada = (d: Desenho) => { const o = ultimo.montao[String(d.id)]; const xs = o?.itens ?? o?.entradas?.map((q) => q[1]); return !d.cena && !!xs && xs.every((v) => ehRef(v) && (ultimo.montao[String(v.ref)]?.itens ?? [0]).length === 0); };
    const vazias = plano ? aVista(ultimo).filter((d) => !plano.fora.has(papelDe(d.id)) && semNada(d)).map((d) => papelDe(d.id)) : [];
    const tentar = [recolhidas, perdem, ...perdem.map((x) => [x])].map((voltam) => ({ voltam, saem: [] as string[] }));
    if (vazias.length) tentar.push(...[recolhidas, ...recolhidas.map((x) => [x])].map((voltam) => ({ voltam, saem: vazias })));
    for (const { voltam, saem } of plano && recolhidas.length ? tentar : []) {
      if (!voltam.length) continue;
      const fora = new Set([...[...plano!.fora].filter((x) => !voltam.includes(x)), ...saem]);
      const vs: Vagas = new Map();
      juntar(vs, pecasDe({ passo: ultimo, pecas: {} }, fora, true).ms);
      const pesos = new Map([...vs].map(([papel, v]) => [papel, v.ids.size ? 1 : (PESOS[papel.replace(/[:+].*$/, '')] ?? 0.6)]));
      const formas = new Map([...plano!.lugares].flatMap(([papel, l]) => (vs.has(papel) ? [[papel, l.id] as const] : [])));
      const inteiro = { ...planejar(vs, pesos, vista, folgas, true, lugarDoPapel, { formas, ordem: 'melhor', antes: plano! }), fora };
      // as que já estavam ficam como estavam: a cena do fim não pode parecer outra
      if ([...formas].some(([papel, id]) => /^[vmd]:/.test(papel) && inteiro.lugares.get(papel)?.id !== id)) continue;
      // um mapa de uma letra por casa é uma figura: mesmo menor, ele mostra o caminho que uma linha de texto não mostra
      const figuras = voltam.every((x) => [...t.tabela.keys()].some((id) => papelDe(id) === x && (t.letras.get(id) ?? 9) < 2));
      if (inteiro.planta.menor < Math.max(estreita ? (figuras ? 0.2 : 0.26) : 0.44, plano!.planta.menor * (figuras && estreita ? 0.62 : 0.8))) continue;
      if (quantasMexem(plano!, inteiro) > 1) continue;
      // um vetor curto partido em linhas não diz mais do que a linha de texto
      if (voltam.some((x) => (inteiro.vs.get(x)?.formas.get(inteiro.lugares.get(x)?.id ?? '')?.perde ?? 0) > 0.15)) continue;
      planosDe.set(ultimo, inteiro);
      quadros.delete(ultimo);
      break;
    }
    // o desenho de que o programa mais falou, recolhido só no último pedaço: vale a planta da última cena em que ele estava aberto
    const usos = new Map<string, number>();
    for (const s of daLinhaDe) for (const x of new Set([...s].map(papelDe))) usos.set(x, (usos.get(x) ?? 0) + 1);
    const principal = perdem.find((x) => usos.get(x) === Math.max(...usos.values()));
    if (plano && principal && planosDe.get(ultimo) === plano) {
      const doFim = [...new Set(aVista(ultimo).map((d) => papelDe(d.id)))].filter((x) => !daTabela.has(x));
      const i = passos.findLastIndex((p) => planosDe.get(p)?.lugares.has(principal));
      const la = planosDe.get(passos[i]);
      if (la && doFim.every((x) => la.lugares.has(x) || (x !== principal && la.fora.has(x)))) {
        planosDe.set(ultimo, la);
        quadros.delete(ultimo);
      }
    }
  }

  const abertos = new Map<Plano, Map<string, Plano>>();
  /** A peça já tem uma vaga, e as caixas cabem na delas: um índice que saiu do vetor volta a ser uma caixa. */
  const cabeNaVaga = (plano: Plano, x: Montavel) => {
    const l = plano.lugares.get(x.papel);
    const b = l && x.papel === 'caixas' ? x.formas[Number(l.id)] : undefined;
    // por pouco, elas ficam um pouco menores no mesmo lugar, e a cena não anda
    return !!l && (!b || Math.min(l.w / b.w, l.h / b.h) > 0.7);
  };
  const comMais = (plano: Plano, ms: Montavel[]): Plano => {
    const chave = ms.filter((x) => !cabeNaVaga(plano, x)).map((x) => x.papel).join();
    const deles = abertos.get(plano) ?? abertos.set(plano, new Map()).get(plano)!;
    let r = deles.get(chave);
    if (!r) {
      const vs = unir([plano.vs]);
      // a árvore inteira, no fim, toma o lugar do caminho aberto
      if (ms.some((x) => x.papel === 'chamadas:todas')) vs.delete('chamadas');
      juntar(vs, ms);
      const pesos = new Map([...vs].map(([papel, v]) => [papel, v.ids.size ? Math.max(...[...v.ids].map(pesoDe)) : (PESOS[papel.replace(/[:+].*$/, '')] ?? 0.6)]));
      const abre = (formas: Map<string, string>) => ({ ...planejar(vs, pesos, vista, folgas, true, lugarDoPapel, { formas, ordem: 'melhor', antes: plano }), fora: plano.fora });
      // as que já estavam ficam do jeito que estavam, se a letra não perde com isso
      const [mesmas, livre] = [abre(new Map([...plano.lugares].flatMap(([papel, l]) => (/^[vmd]:/.test(papel) ? [[papel, l.id] as const] : [])))), abre(new Map())];
      deles.set(chave, (r = mesmas.planta.menor >= livre.planta.menor * 0.85 ? mesmas : livre));
    }
    return r;
  };
  const planosPorNumero = new Map(passos.map((p) => [p.passo, planosDe.get(p)!]));
  const quadrosPorNumero = new Map(passos.map((p) => [p.passo, quadros.get(p)]));
  const prontos = new WeakMap<Estado, { m: Atores; w: number; h: number; x: number; y: number; alto: number }>();
  /** O lugar que a peça ocupa: um texto encostado num lado vai só para o outro. */
  const naLargura = (a: Ator) => {
    if (a.forma !== 'texto') return { x: a.x, y: a.y, w: Math.max(a.w, a.texto.length * a.tam * 0.5), h: Math.max(a.h, a.tam) };
    const [e, r] = espacoDe(a);
    return { x: a.x + (r - e) / 2, y: a.y, w: e + r, h: a.tam };
  };
  /** As setas das casas de `d` até os cartões dos objetos, e se todas chegam livres, sem passar por dentro de outra peça nem cruzar outra. */
  const setasDe = (m: Atores, d: Desenho, { passo: p, pecas }: Montagem) => {
    const pares = (p.montao[String(d.id)]?.itens ?? p.montao[String(d.id)]?.entradas?.map((x) => x[1]) ?? []).slice(0, 300).flatMap((v, k) => {
      const chave = chaveDaCasa(d, p, pecas, 0, k);
      const [a, b] = [m.get(chave), ehRef(v) ? m.get(`no:${v.ref}`) : undefined];
      return a && b ? [{ chave, a, b, k, para: v.ref! }] : [];
    });
    const outras = [...m].flatMap(([k, a]) => (a.forma === 'aresta' || a.forma === 'moldura' || /^(num|indice|nome|classe|valor|campo|rotulo):/.test(k) ? [] : [naLargura(a)]));
    // por dentro de uma árvore ou de um grafo a seta pareceria mais uma ligação dele: ela passa por fora, se houver por onde
    const desenhos = new Map<string, { e: number; d: number; c: number; b: number }>();
    for (const [k, a] of m) {
      const de = a.forma === 'aresta' || a.forma === 'moldura' ? undefined : /^cena:(\d+):/.exec(k)?.[1];
      if (!de) continue;
      const [q, r] = [naLargura(a), desenhos.get(de) ?? { e: Infinity, d: -Infinity, c: Infinity, b: -Infinity }];
      desenhos.set(de, { e: Math.min(r.e, q.x - q.w / 2), d: Math.max(r.d, q.x + q.w / 2), c: Math.min(r.c, q.y - q.h / 2), b: Math.max(r.b, q.y + q.h / 2) });
    }
    const regioes = [...desenhos.values()].map(({ e, d, c, b }) => ({ x: (e + d) / 2, y: (c + b) / 2, w: d - e, h: b - c, vale: 0.4 }));
    // um nome que já tem o lugar certo, ao lado do cartão dele, também não se risca
    for (const [k, x] of m) if (k.startsWith('nome:') && !x.lugares && x.anc === 'd') outras.push({ x: x.x - (x.texto.length * x.tam * 0.3), y: x.y, w: x.texto.length * x.tam * 0.6, h: x.tam });
    // os números das posições e os nomes dos índices, em volta das casas: a seta sai depois deles
    const escritos = [...m].flatMap(([k, a]) => {
      if (!/^(num|indice):/.test(k) || !k.startsWith(`num:${d.id}:0:`) && !k.startsWith('indice:') || a.alfa < 0.1) return [];
      const [e, r, t, b] = espacoDe(a);
      return [{ x: a.x + (r - e) / 2, y: a.y + (b - t) / 2, w: e + r, h: t + b, nome: k.startsWith('indice:') }];
    });
    // o nome em cima da caixa de uma variável também é para ler
    for (const [k, a] of m) if (k.startsWith('nome:') && !a.lugares && a.texto && m.has(`var:${k.slice(5)}`)) {
      const [e, r, t, b] = espacoDe(a);
      escritos.push({ x: a.x + (r - e) / 2, y: a.y + (b - t) / 2, w: e + r, h: t + b, nome: true });
    }
    // as ligações entre os cartões já estão desenhadas: esta não passa por cima delas quando há outro caminho
    const feitos: [number, number][][] = [...m].flatMap(([k, a]) => (a.forma === 'aresta' && a.pontos && k.startsWith('liga:') && !k.startsWith('liga:peca:') && !k.startsWith('liga:casa:') ? [a.pontos] : []));
    const setas = pares.map(({ chave, a, b, k, para }) => {
      // a casa com o que está escrito embaixo dela, ou do lado
      const embaixo = escritos.filter((x) => Math.abs(x.x - a.x) < a.w / 2 + 4 && x.y > a.y && x.y - a.y < a.h / 2 + 100);
      const doLadoDela = escritos.filter((x) => Math.abs(x.y - a.y) < a.h / 2 && x.x < a.x && a.x - x.x < a.w / 2 + 130);
      const dela = [...embaixo, ...doLadoDela];
      const [x0, y1] = [Math.min(a.x - a.w / 2, ...doLadoDela.map((x) => x.x - x.w / 2)), Math.max(a.y + a.h / 2, ...embaixo.map((x) => x.y + x.h / 2))];
      const casa = { ...a, x: (x0 + a.x + a.w / 2) / 2, w: a.x + a.w / 2 - x0, y: (a.y - a.h / 2 + y1) / 2, h: y1 - a.y + a.h / 2, no: true };
      const nela = [...outras.filter((c) => (c.x !== b.x || c.y !== b.y) && (c.x !== a.x || c.y !== a.y)), ...regioes, ...escritos.filter((x) => !dela.includes(x)).map((x) => ({ ...x, vale: x.nome ? 1 : 0.25 }))];
      const desce = b.y - b.h / 2 >= casa.y + casa.h / 2 + 12;
      const reta = desce ? daCasa(casa, { ...b, no: true }, a.x) : curva(casa, { ...b, no: true }, 0);
      const duras = nela.filter((c) => !('nome' in c) && !('vale' in c));
      const tapada = atras(reta.slice(1, -1), nela, 4) > 6;
      const cruzes = (ps: [number, number][]) => feitos.filter((f) => cruzam(ps, f)).length;
      const quantas = cruzes(reta);
      let pontos = tapada || quantas ? pelosVaos(casa, b, nela, feitos, undefined, pares.length < 9 ? [18, 28, 40] : undefined) : reta;
      if (!tapada && quantas && cruzes(pontos) >= quantas) pontos = reta;
      feitos.push(pontos);
      return { chave, a, b, k, para, pontos, presa: atras(pontos.slice(1, -1), duras, 0) > 8, corta: atras(pontos, duras, 0) > 8 };
    });
    // muitas setas que se cruzam não dizem mais de quem é cada uma
    const cruzadas = setas.length > 7 ? setas.filter(({ a, b }, i) => setas.slice(0, i).some((o) => (Math.abs(a.y - o.a.y) < 4 ? (o.a.x - a.x) * (o.b.x - b.x) : (o.a.y - a.y) * (o.b.y - b.y)) < 0)).length : 0;
    const presas = setas.some((x) => x.presa) || cruzadas > 2;
    return { setas, livres: !presas };
  };
  let decididas: Map<number, boolean> | null = null;
  /** As setas de uma coleção estão lá do começo ao fim, ou não estão: quem decide é uma amostra do trecho. */
  /**
   * Quando a casa já traz escrito o que só um cartão tem e alguma seta teria de
   * dar a volta ou passar por dentro de outra peça, as que repetem o que está
   * escrito saem, do começo ao fim.
   */
  const semAsDitas = (m: Atores, d: Desenho, setas: ReturnType<typeof setasDe>['setas']) => {
    const rodeia = (ps: [number, number][]) => {
      const andou = ps.slice(1).reduce((n, q, i) => n + Math.hypot(q[0] - ps[i][0], q[1] - ps[i][1]), 0);
      return andou > 1.18 * Math.hypot(ps[ps.length - 1][0] - ps[0][0], ps[ps.length - 1][1] - ps[0][1]);
    };
    const donos = new Map<string, Set<string>>();
    for (const [q, x] of m) if (q.startsWith('valor:')) (donos.get(x.texto) ?? donos.set(x.texto, new Set()).get(x.texto)!).add(q.split(':')[1]);
    const usadas = new Set([...(d.marcas?.lidas ?? []), ...(d.marcas?.escritas ?? [])].map((x) => x[x.length - 1]));
    // só na lista de um laço a seta anda com o item da vez: na que tem nome, ela apareceria e sumiria a cada linha
    const dita = ({ a, k, para, corta }: (typeof setas)[number]) => (corta || !listas.has(d.id) || !usadas.has(k)) && donos.get(a.texto)?.size === 1 && donos.get(a.texto)!.has(String(para));
    return { sobra: setas.some((x) => dita(x) && (x.corta || rodeia(x.pontos))), sem: setas.filter((x) => !dita(x)) };
  };
  /** As coleções em que as setas repetidas sobram em boa parte dos passos, e as que só um laço segura: nelas não há seta para o que a casa já diz. */
  const soEmUso = new Set<number>();
  const temSetas = (id: number): boolean => {
    if (!decididas) {
      const conta = new Map<number, [number, number, number]>();
      const pulo = Math.max(1, Math.floor(passos.length / 16));
      for (let i = 0; i < passos.length; i += pulo) {
        const e = { passo: passos[i], pecas: {}, andares: [] as Estado['andares'], saida: passos[i].saida } as Estado;
        const { m, ds, tem } = porPecas(e);
        if (!tem) continue;
        for (const d of ds) {
          if (d.cena || fichas.has(d.id)) continue;
          const { setas, livres } = setasDe(m, d, e);
          const [n, total, k] = conta.get(d.id) ?? [0, 0, 0];
          if (setas.length) conta.set(d.id, [n + (livres ? 1 : 0), total + 1, k + (semAsDitas(m, d, setas).sobra ? 1 : 0)]);
        }
      }
      for (const [id, [, total, k]] of conta) if (listas.has(id) || k >= total * 0.2) soEmUso.add(id);
      decididas = new Map([...conta].map(([k, [n, total]]) => [k, n >= total * 0.8]));
    }
    return decididas.get(id) ?? false;
  };
  /** As peças do passo no lugar delas, sem as setas das casas e sem a saída do fim. */
  /** Quem volta de uma chamada usa o plano da função dela no pedaço de agora, e não o de quando ela parou. */
  const planoDoMomento = (p: Passo): Plano => {
    const [m, agora] = [moldeDe(p), momentoDe(t, p)];
    if (agora !== m && noPedaco.get(agora) !== noPedaco.get(m)) return noPedaco.get(agora)!(classeDe(m));
    return planosDe.get(m) ?? planosPorNumero.get(p.passo) ?? planosDe.get(ultimo)!;
  };
  /** A parte da planta que o passo põe na tela. */
  const quadroDoMomento = (p: Passo) => (momentoDe(t, p) !== moldeDe(p) && planoDoMomento(p) !== planosDe.get(moldeDe(p)) ? undefined : quadros.get(moldeDe(p)) ?? quadrosPorNumero.get(p.passo));
  const porPecas = (e: Estado) => {
    const p = e.passo;
    const doPedaco = planoDoMomento(p);
    const { ms, ds, tem, repetidas, cs, escondidas } = pecasDe(e, doPedaco.fora);
    // uma peça que nenhum passo da amostra mostrou: a cena abre lugar para ela
    const plano = ms.every((x) => cabeNaVaga(doPedaco, x)) ? doPedaco : comMais(doPedaco, ms);
    const melhor = { W: plano.planta.w, H: plano.planta.h, doPedaco: plano === doPedaco };
    const m: Atores = new Map();
    for (const x of ms) {
      const l = plano.lugares.get(x.papel);
      if (!l) continue;
      // as caixas se arrumam na vaga inteira, para ficarem no mesmo lugar em todas as funções
      if (x.papel === 'caixas') {
        const b = x.formas[Number(l.id)];
        const k = Math.min(1, l.w / b.w, l.h / b.h);
        emEscala(blocoDeVariaveis(cs, LARGS[Number(l.id)], { w: l.w / k, h: l.h / k }, escondidas, vagasDasCaixas.get(classeDe(p))), l.escala * k).por(m, l.x, l.y);
        continue;
      }
      const { b, k } = naVaga(x, l);
      emEscala(b, l.escala * k).por(m, l.x - (/^v:/.test(x.papel) ? ((l.w - b.w * k) * l.escala) / 2 : 0), l.y);
    }
    if (repetidas.size)
      apelidos.set(m, new Map([...repetidas].flatMap(([id, { tabela, l }]) => {
        const x = p.desenhos.find((d) => d.id === id)!;
        return [[`bloco:${id}`, `num:${tabela.id}:0:${l}`] as [string, string], ...(p.montao[String(id)]?.itens ?? []).slice(0, 300).flatMap((_, c): [string, string][] => [[chaveDaCasa(x, p, e.pecas, 0, c), `casa:${tabela.id}:${l}:${c}`], [`num:${id}:0:${c}`, `num:${tabela.id}:1:${c}`]])];
      })));
    return { m, ds, tem, melhor, ms, plano };
  };
  /** No telefone, o campo escrito do lado de um nó (as coordenadas que o programa compara) tem a cor de um valor e, se couber, uma letra que se lê: a de todos os da estrutura ou a de nenhum. */
  const notasLegiveis = (m: Atores, w: number, h: number) => {
    if (!estreita) return;
    const minima = 8.8 / zoomDe(w, h);
    const deCada = new Map<string, Ator[]>();
    for (const [k, a] of m) {
      const de = a.forma === 'texto' ? /^cena:(\d+):o\d+\.r\d*(~\d+)?$/.exec(k)?.[1] : undefined;
      if (de) deCada.set(de, [...(deCada.get(de) ?? []), a]);
    }
    if (!deCada.size) return;
    const caixa = (a: Ator, k = 1) => { const [e, d, t, b] = espacoDe(k === 1 ? a : { ...a, tam: a.tam * k }); return [a.x - e, a.x + d, a.y - t, a.y + b]; };
    const fixos = [...m.values()].filter((a) => a.alfa > 0.1 && !a.lugares && !/^(aresta|chao|moldura)$/.test(a.forma));
    for (const notas of deCada.values()) {
      for (const a of notas) if (a.apagado < 0.2) a.apagado = 0;
      const vezes = Math.min(1.25, minima / Math.min(...notas.map((a) => a.tam)));
      if (vezes < 1.02) continue;
      const bate = notas.some((a, i) => {
        const [x0, x1, y0, y1] = caixa(a, vezes);
        return fixos.some((o) => {
          const n = notas.indexOf(o);
          if (o === a || (n >= 0 && n < i)) return false;
          const q = caixa(o, n < 0 ? 1 : vezes);
          return x0 < q[1] + 3 && x1 > q[0] - 3 && y0 < q[3] && y1 > q[2];
        });
      });
      if (!bate) for (const a of notas) a.tam *= vezes;
    }
  };
  const montar = (e: Estado) => {
    let g = prontos.get(e);
    if (g) return g;
    const { m, ds, tem, melhor, ms, plano } = porPecas(e);
    // a casa que guarda um objeto aponta para o cartão dele
    if (tem)
      for (const d of ds)
        // o dicionário que tem o grafo dele na cena já disse ali quem leva a quem
        if (!d.cena && !fichas.has(d.id) && !(d.forma === 'dicionário' && ds.some((x) => x.id === d.id + 1e9)) && temSetas(d.id))
          for (const { chave, a, pontos } of ((setas) => (soEmUso.has(d.id) ? semAsDitas(m, d, setas).sem : setas))(setasDe(m, d, e).setas)) m.set(`liga:${chave}`, novo({ forma: 'aresta', pontos, x: a.x, y: a.y, w: 3, seta: 1, apagado: 0.45, camada: -1 }));
    indicesNosNos(m, ds, e);
    // sem variável nem estrutura, o que aparece é a saída
    if (!m.size) {
      const s = saidaNoEspaco(e.saida, estreita ? 370 : 900, estreita ? 480 : 365, estreita ? 28 : 34);
      if (s.linhas.length) {
        s.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: -s.larg / 2, y: (i - (s.linhas.length - 1) / 2) * s.salto, anc: 'e', texto: l, tam: s.tam, peso: 500 })));
        nota(m, 'saida', s.titulo, 0, (-(s.linhas.length - 1) / 2) * s.salto - 58);
      } else nota(m, 'saida', variaveisDe(e.passo).length ? 'nenhuma saída ainda' : 'nenhuma variável ainda', 0, 0);
    } else if (e.fim && !m.has('saida') && !saidaViva?.inteira) {
      // no fim, o que o programa escreveu
      const f = cenaDoFim(e, plano, melhor.doPedaco ? ms.map((x) => x.papel) : null, m);
      const n = f.linhas.length;
      f.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: f.x0, y: f.y0 + i * f.salto, anc: 'e', texto: l, tam: f.tam, peso: 500 })));
      if (n) {
        m.set('saida', novo({ forma: 'texto', x: f.doLado ? f.x0 : f.x0 + f.larg / 2, y: f.y0 - f.salto - 4, anc: f.doLado ? 'e' : 'c', texto: f.titulo, tam: Math.max(20, f.tam * 0.72), mono: false, apagado: 0.45 }));
        notasLegiveis(m, f.w, f.h + f.alto);
        acomodarNomes(m);
        prontos.set(e, (g = { m, w: f.w, h: f.h, x: f.x, y: f.y, alto: f.alto }));
        return g;
      }
    }
    const q = e.fim ? (saidaViva?.inteira ? cercoDe(plano, ms.map((x) => x.papel)) : undefined) : quadroDoMomento(e.passo);
    g = q && melhor.doPedaco ? { m, w: q.w, h: q.h, x: q.x, y: q.y, alto: e.fim ? MESA : daFaixa(e) } : { m, w: melhor.W, h: melhor.H, x: 0, y: 0, alto: e.fim ? MESA : daFaixa(e) };
    notasLegiveis(m, g.w, g.h + (e.fim ? MESA : daFaixa({ ...e, placa: undefined })));
    acomodarNomes(m);
    prontos.set(e, g);
    return g;
  };
  /** A cena do fim: a parte das estruturas, a saída em cima ou do lado dela e o alto que a saída toma. */
  interface CenaDoFim extends Enquadre, ReturnType<typeof saidaNoEspaco> { doLado: boolean; alto: number; x0: number; y0: number; riscada?: boolean }
  const zoomDe = (w: number, h: number) => Math.min(vista.w / Math.max(w + (estreita ? 36 : 110), estreita ? 400 : 700), vista.h / Math.max(h + 16, estreita ? 520 : 430));
  /** Com a saída do lado ou num vão, a cena não encolhe para ela caber em cima. Vale a que deixa a letra maior sem tirar as estruturas de onde elas estavam. `papeis`: os que ficaram na cena. */
  const cenaDoFim = (e: Estado, plano: Plano, papeis: string[] | null, m: Atores): CenaDoFim => {
    const setas = [...m.values()].flatMap((a) => (a.forma === 'aresta' && a.pontos && a.alfa > 0.1 ? [a.pontos] : []));
    const toda: Enquadre = { x: 0, y: 0, w: plano.planta.w, h: plano.planta.h };
    const antes = quadroDoMomento(e.passo) ?? toda;
    const zoomAntes = zoomDe(antes.w, antes.h + MESA);
    // numa cena grande, vista de longe, a letra da saída cresce para continuar legível
    const letra = (zoom: number) => Math.max(1, Math.min(1.7, 0.46 / zoom));
    // uma saída de poucas linhas (um desenho, uma tabela) aparece inteira
    const escritas = e.saida.trimEnd().split('\n').length;
    const inteira = escritas <= 14 ? escritas * 33 : 0;
    let [melhor, nota]: [CenaDoFim | null, number] = [null, -1];
    // só com o que ficou, ou também com o lugar guardado para quem já saiu
    for (const c of papeis ? [cercoDe(plano, papeis), toda] : [toda]) {
      const larg = Math.max(c.w + (estreita ? 36 : 110), estreita ? 400 : 700);
      const k = letra(Math.min(vista.w / larg, vista.h / (c.h + 260)));
      const s = saidaNoEspaco(e.saida, larg - 30, Math.max((estreita ? 200 : 162) * k, Math.min((estreita ? 560 : 400) * k, Math.max((vista.h * larg) / vista.w - c.h - 150, inteira))), 28 * k);
      const n = s.linhas.length;
      const opcoes: CenaDoFim[] = [{ ...s, ...c, doLado: false, alto: Math.max(MESA, (estreita ? 90 : 74) + (n + 1) * s.salto), x0: c.x - s.larg / 2, y0: c.y - c.h / 2 - 34 - n * s.salto }];
      // do lado, ou num vão entre as estruturas em que ela caiba sem encostar em nenhuma
      const cheias = (papeis ?? []).flatMap((x) => { const l = plano.lugares.get(x); return l ? [{ x: l.x, y: l.y, w: l.w * l.escala, h: l.h * l.escala }] : []; });
      const kLado = letra(estreita ? zoomAntes : zoomDe(c.w + 500, c.h + MESA));
      for (const [maximo, cabem] of estreita ? [[c.w * 0.6, 330], [c.w * 0.95, 330], [c.w * 0.95, 200]] : [[640 * kLado, 330], [420 * kLado, 330], [420 * kLado, 200]]) {
        const s = saidaNoEspaco(e.saida, Math.max(300, Math.min(maximo, c.w * 0.95)), cabem < 330 ? cabem : Math.max(c.h - 40, 330), 28 * kLado);
        const n = s.linhas.length;
        const [w, h, vao] = [Math.max(s.larg, s.titulo.length * Math.max(20, s.tam * 0.72) * 0.54), (n + 1) * s.salto + 24, estreita ? 50 : 80];
        const onde = [c, ...cheias].flatMap((q) => [...[1, -1].flatMap((d) => [q.y, q.y - q.h / 2 + h / 2, q.y + q.h / 2 - h / 2].map((y) => [q.x + d * (q.w / 2 + vao + w / 2), y])), ...[1, -1].flatMap((d) => [q.x, q.x - q.w / 2 + w / 2, q.x + q.w / 2 - w / 2].map((x) => [x, q.y + d * (q.h / 2 + vao * 0.6 + h / 2)]))]);
        for (const [x, y] of onde) {
          if (!n || cheias.some((q) => Math.abs(q.x - x) < (q.w + w) / 2 + vao * 0.7 && Math.abs(q.y - y) < (q.h + h) / 2 + vao * 0.4)) continue;
          const [x0, x1, y0, y1] = [Math.min(c.x - c.w / 2, x - w / 2), Math.max(c.x + c.w / 2, x + w / 2), Math.min(c.y - c.h / 2, y - h / 2), Math.max(c.y + c.h / 2, y + h / 2)];
          opcoes.push({ ...s, riscada: setas.some((ps) => atras(ps, [{ x, y, w, h }], 0) > 4), x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0, doLado: true, alto: MESA, x0: x - w / 2, y0: y - h / 2 + s.salto * 1.5 + 12 });
        }
      }
      // sem vão livre de seta, menos linhas em cima encolhem menos a cena
      if (opcoes.some((f) => f.riscada)) {
        const s = saidaNoEspaco(e.saida, larg - 30, 130 * k, 28 * k);
        const n = s.linhas.length;
        opcoes.push({ ...s, ...c, doLado: false, alto: Math.max(MESA, (estreita ? 90 : 74) + (n + 1) * s.salto), x0: c.x - s.larg / 2, y0: c.y - c.h / 2 - 34 - n * s.salto });
      }
      for (const f of opcoes) {
        const zoom = zoomDe(f.w, f.h + f.alto);
        const anda = Math.max(0, ...(papeis ?? []).flatMap((x) => {
          const l = plano.lugares.get(x);
          return l ? [Math.abs((l.x - f.x) * zoom - (l.x - antes.x) * zoomAntes) / vista.w, Math.abs((l.y - f.y + f.alto / 2) * zoom - (l.y - antes.y + MESA / 2) * zoomAntes) / vista.h] : [];
        }));
        const vale = Math.min(zoom, zoomAntes * 1.15) * (anda > 0.24 ? 0.8 : 1) * (f.doLado ? 0.94 : 1) * (f.doLado && f.x0 < antes.x - antes.w / 4 ? 0.95 : 1) * (/^as? últimas?/.test(f.titulo) ? 0.92 : 1) * (f.riscada ? 0.7 : 1);
        if (vale > nota + 1e-6) [melhor, nota] = [f, vale];
      }
    }
    return melhor!;
  };
  const daFaixa = (e: Estado) => MESA + aMaisNaFaixa(e, estreita);
  const focoDe = (e: Estado) => {
    const { m } = montar(e);
    for (const q of e.foco) {
      // o campo de um cartão: a bolinha fica no cartão, sem tapar o valor
      const k = q.replace(/^valor:(\d+):.*$/, 'no:$1');
      // a variável que virou índice ou está num vértice não tem caixa: vale o nome dela
      const nome = k.startsWith('var:') ? k.slice(4) : '';
      const a = m.get(k) ?? m.get(apelidos.get(m)?.get(k) ?? '') ?? (k.startsWith('no:') ? [...m].find(([c]) => c.endsWith(`:o${k.slice(3)}`))?.[1] : nome ? [...m].find(([c]) => /^(indice|vertice|cena:\d+:nome):/.test(c) && c.endsWith(`:${nome}`))?.[1] : undefined)
        // numa estrutura que virou uma linha de texto, a bolinha fica na linha dela
        ?? m.get(`recolhida:${/^(?:casa|cena|bloco|num|peca|par):(\d+)/.exec(k)?.[1]}:nome`);
      if (a) return a;
    }
    // o que a linha usou não tem peça própria aqui: a bolinha fica no nome da estrutura dele, no do desenho que ela virou ou nas variáveis de quem está rodando
    for (const q of e.foco) {
      const id = Number(/^(?:chave:)?(?:casa|cena|bloco|num|peca|par|no|valor):(\d+)/.exec(q)?.[1] ?? -1);
      const dela = [id, id % 1e9, (id % 1e9) + 1e9, (id % 1e9) + 2e9].map((x) => m.get(`bloco:${x}`)).find((x) => x && x.alfa > 0.1);
      if (dela) return dela;
      const quem = id < 0 ? undefined : variaveisDe(e.passo).find((v) => v.valor.ref === id)?.nome;
      const nome = quem && [...m].find(([c]) => c.startsWith('nome:') || c.startsWith('var:') ? c.endsWith(`:${quem}`) : false)?.[1];
      if (nome) return nome;
    }
    if (!e.foco.length) return null;
    const nomes = [...(e.passo.daLinha ?? []), ...(e.passo.quadros[e.passo.quadros.length - 1]?.variaveis ?? []).map((v) => v.nome)];
    for (const n of nomes) {
      const v = variaveisDe(e.passo).find((x) => x.nome === n)?.valor;
      const bloco = ehRef(v) ? (m.get(`bloco:${v.ref}`) ?? m.get(`bloco:${v.ref + 1e9}`)) : undefined;
      const a = m.get(`var:${n}`) ?? bloco ?? [...m].find(([c]) => /^(indice|vertice|nome):/.test(c) && c.endsWith(`:${n}`))?.[1];
      if (a) return a;
    }
    return null;
  };
  const pontos = new WeakMap<Estado, { x: number; y: number; z: number }>();
  // a amostra das setas é tirada ao abrir, e não no meio do primeiro gesto
  if (passos.some(temObjetos)) temSetas(-1);
  return {
    cenario: 'geral',
    vies: 0.3,
    trilha: true,
    atores: (e) => montar(e).m,
    camera(e): Camera {
      const g = montar(e);
      const [w, h] = [Math.max(g.w + (estreita ? 36 : 110), estreita ? 400 : 700), Math.max(g.h + g.alto + 16, estreita ? 520 : 430)];
      const y = g.y - g.alto / 2;
      const zoom = Math.min(vista.w / w, vista.h / h);
      // um pouco abaixo disso, a cena inteira ainda vale mais do que uma parte dela
      const legivel = estreita ? 0.23 : 0.27;
      // sem nada em uso numa cena grande, a câmera mostra o começo dela
      const a = focoDe(e) ?? [...g.m.values()].find((x) => x.forma !== 'aresta' && x.forma !== 'moldura');
      // o que conta é a letra: uma cena em que todas as estruturas cresceram é maior sem ficar menos legível
      const cresceu = Math.max(1, Math.min(...[...planoDoMomento(e.passo).lugares.values()].map((l) => l.escala)));
      if (zoom * cresceu >= legivel || !a || e.fim) return { x: g.x, y, z: 0, w, h };
      // não cabe com letra legível: a câmera chega no que está em uso
      const [vw, vh] = [vista.w / legivel, vista.h / legivel];
      const meio = (alvo: number, tudo: number, ve: number) => (ve >= tudo ? 0 : Math.max(-(tudo - ve) / 2, Math.min((tudo - ve) / 2, alvo)));
      return { x: g.x + meio(a.x - g.x, w, vw), y: y + meio(a.y - 40 - y, h, vh), z: 0, w: vw, h: vh, passeia: true };
    },
    ponto(e) {
      let p = pontos.get(e);
      if (p) return p;
      const g = montar(e);
      const a = focoDe(e);
      // só com a saída na tela, a bolinha fica do lado da última linha
      const escrita = !g.w && [...g.m].filter(([k]) => k.startsWith('saida:')).pop()?.[1];
      // em cima de um objeto ficam os nomes de quem aponta para ele
      const onde = a ? cantoLivre(g.m, a, (e.foco[0] ?? '').startsWith('no:') && a.forma === 'bloco') : escrita ? [escrita.x - 24, escrita.y] : [g.x - g.w / 2, g.y - g.h / 2 - 20];
      pontos.set(e, (p = { x: onde[0], y: onde[1], z: a ? -30 : -20 }));
      return p;
    },
    mesa(e) {
      const c = this.camera(e);
      return { x: c.x, y: c.y - c.h / 2 + 74, z: 0 };
    },
  };
}
