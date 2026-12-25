// O cenário para qualquer programa: cada estrutura do passo é um bloco, com o
// nome que tem no código, e as variáveis ficam em caixas embaixo. As que o
// núcleo já desenha (pilha, fila, lista, árvore, grafo, tabela...) chegam com
// as peças no lugar; vetor, tupla, conjunto e dicionário são casas; e os
// objetos que ninguém desenha viram cartões ligados por setas.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { aMaisNaFaixa, acomodarNomes, apelidos, cantoLivre, novo, saidaNoEspaco, type Arranjo, type Atores, type Camera, type Vista } from './arranjo';
import { andarNosGrafos } from './grafo';
import { acharPlanos, blocoDoPlano } from './plano';
import { ehRef, variaveisDe, type Desenho, type Passo } from './rastro';
import { nomeDaChamada, nomeDeObjeto } from './nome';
import { doLado, emCimaDe, emEscala, fazerPlanta, type Bloco, type Peca as Montavel, type Planta } from './planta';
import { blocoDaAnonima, blocoDeRecolhidas, blocoDeVariaveis, type CaixaDeVariavel, caixasDe, emLinhas, LARGURAS, MAXIMO_DE_CAIXAS, nomesDaAnonima, recolher, type Recolhida } from './caixas';
import { arrumarObjetos, atravessa, blocoDeObjetos, curva, type Objetos, reunirObjetos, soltosDe } from './cartoes';
import { acharGuardados } from './guardados';
import { acharFichas, blocoDeFicha, nasFichas } from './ficha';
import { acharParalelos, classesDeFuncao } from './juntos';
import { blocoDaRegua } from './regua';
import { acharRetas, blocoDaReta } from './reta';
import { arvoreDeChamadas, blocoDaPilha, blocoDasChamadas, pilhaDe } from './recursao';
import { anotarEspera, anotarEsquecidos, anotarParadas, daEspera, moldeDe, emLetras, linhasNaMao, medidaDaCasa, medir, nota, tabelaInteira } from './medidas';
import { anotarChamadas, blocosDaCena } from './nucleo';
import { blocosDePares, blocosDeTabela, ladosDe } from './tabela';
import { blocosDeCasas, blocosDeLetras } from './vetor';

const OBJETOS = -1;

export function arranjoGeral(vista: Vista, passos: Passo[]): Arranjo {
  const { estreita } = vista;
  anotarEsquecidos(passos);
  anotarEspera(passos);
  anotarParadas(passos);
  anotarChamadas(passos);
  const t = medir(passos, estreita);
  let fichas = acharFichas(passos, estreita);
  let jaSoltos = new WeakMap<Passo, number[]>();
  /** Os objetos em cartões: os que nenhum desenho nem ficha mostra. */
  const soltos = (p: Passo) => {
    let ids = jaSoltos.get(p);
    if (!ids) {
      const f = nasFichas(p, fichas);
      jaSoltos.set(p, (ids = f.size ? soltosDe(p).filter((id) => !f.has(id)) : soltosDe(p)));
    }
    return ids;
  };
  let guardados = acharGuardados(passos, soltos, fichas);
  /** As arrumações dos cartões, da mais larga para a mais estreita. */
  let raros = new Set<number>();
  const arrumacoes = (): Objetos[] => {
    const elenco = reunirObjetos(passos, soltos, guardados);
    raros = new Set(elenco && elenco.usados.length > elenco.raros.size ? [...elenco.raros, ...[...elenco.lugarDe].flatMap(([a, b]) => (elenco.raros.has(b) ? [a] : []))] : []);
    const os: Objetos[] = [];
    if (!elenco) return os;
    // cada objeto do vetor na sua linha, do lado da casa que o guarda
    if (elenco.noVetor.size > 1 && elenco.noVetor.size < 8) os.push(arrumarObjetos(elenco, estreita ? 600 : 1000, false, false, true));
    const larguras: [number, boolean][] = estreita ? [[600, true], [900, true], [1100, false], [760, false], [480, false], ...(elenco.usados.length > 8 ? ([[1500, true]] as [number, boolean][]) : [])] : [[1500, false], [1050, false], [700, false], [420, false], ...(guardados.size ? ([[1500, true], [1000, true]] as [number, boolean][]) : [])];
    for (const curtos of elenco.usados.length > 6 && elenco.umaClasse && !guardados.size ? [false, true] : [false])
      for (const [larg, descendo] of larguras) {
        const o = arrumarObjetos(elenco, larg, descendo, curtos);
        if (!os.some((x) => Math.abs(x.w - o.w) < 4 && Math.abs(x.h - o.h) < 4)) os.push(o);
      }
    return os;
  };
  let objetos = arrumacoes();
  // cartões demais para a tela: os que estão num vetor viram uma tabela
  if (objetos.length && objetos[0].onde.size > 8 && Math.max(...objetos.map((o) => Math.min(vista.w / (o.w + 60), vista.h / (o.h + 160)))) < (estreita ? 0.42 : 0.5)) {
    const mais = acharFichas(passos, estreita, true);
    if (mais.size > fichas.size) {
      fichas = mais;
      jaSoltos = new WeakMap();
      guardados = acharGuardados(passos, soltos, fichas);
      objetos = arrumacoes();
    }
  }
  // casas bem mais largas do que as dos outros esticariam todas: esses ficam à parte
  const casaDe = (id: number) => medidaDaCasa(t, id, estreita).w;
  const separados = acharParalelos(passos, fichas).flatMap((g) => {
    const fina = Math.min(...g.map(casaDe));
    const largos = g.filter((id) => casaDe(id) > fina * 2.4 && (t.itens.get(id) ?? 0) > 5);
    return largos.length ? [g.filter((id) => !largos.includes(id)), largos] : [g];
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
  /** Uma função que passa um bom tempo sem nenhuma caixa não guarda o lugar delas: a estrutura fica no meio da tela. */
  const semCaixas = new Set<Passo>();
  const ordem = new Map<string, number>();
  /** As variáveis que já estão escritas num vértice à vista: não repetem o valor numa caixa. */
  // na lista e na árvore guardadas em vetores, e nas casas de um nó, o nome já está no lugar que ele diz
  const nosEmVetores = (p: Passo, quais?: Set<number>) => p.desenhos.flatMap((d) => (!d.pintura && d.cena && (!quais || quais.has(d.id)) ? (d.apontam ?? []).flatMap(([nome, em]) => (/^o\d+:/.test(em) || (d.id > 1e9 && d.id < 2e9) ? [nome] : [])) : []));
  const nosVertices = (p: Passo, quais?: Set<number>) => new Set([...[...(grafos.get(p.passo) ?? [])].flatMap(([id, g]) => (!quais || quais.has(id) ? g.agora.map((a) => a.nome) : [])), ...nosEmVetores(p, quais)]);
  {
    for (const p of passos) for (const v of daEspera.get(p)?.variaveis ?? []) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
    const feitas = new Set<string>();
    const vazios = new Map<string, { passos: Passo[]; vezes: number; vazio: boolean | null }>();
    for (const p of passos) {
      for (const v of variaveisDe(p)) if (!ordem.has(v.nome)) ordem.set(v.nome, ordem.size);
      const noVertice = nosVertices(p);
      const daAnonima = nomesDaAnonima(p);
      const naFicha = nasFichas(p, fichas);
      const cs = caixasDe(p, (id) => naFicha.has(id) || guardados.has(id) || !!comLugar?.has(id), estreita, ordem).filter((c) => !daAnonima.has(c.nome) && !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome)).slice(0, MAXIMO);
      const classe = classeDe(p);
      const v = vazios.get(classe) ?? { passos: [], vezes: 0, vazio: null };
      vazios.set(classe, v);
      if (v.vazio !== !cs.length) [v.vazio, v.vezes] = [!cs.length, v.vezes + 1];
      if (!cs.length) v.passos.push(p);
      const e = espacos.get(classe) ?? LARGS.map(() => ({ w: 0, h: 0 }));
      espacos.set(classe, e);
      const chave = `${classe}/${cs.map((c) => c.w).join()}`;
      if (feitas.has(chave)) continue;
      feitas.add(chave);
      LARGS.forEach((m, i) => {
        const { w, h } = emLinhas(cs, m);
        e[i] = { w: Math.max(e[i].w, w), h: Math.max(e[i].h, h) };
      });
    }
    // só quando as caixas não vão e voltam a toda hora
    for (const v of vazios.values()) if (v.vezes <= 5) for (const p of v.passos) semCaixas.add(p);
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
  // na tela em pé, o grafo de um dicionário com muitas chaves compridas não cabe ao lado dele: ficam os pares
  const naoCabem = new Set(estreita ? passos.flatMap((p) => p.desenhos.filter((d) => d.id > 1e9 && d.id < 2e9 && d.forma === 'grafo' && (d.cena?.pecas ?? []).filter((q) => q.tipo === 'caixa' && q.papel === 'valor').length > 10).map((d) => d.id)) : []);
  {
    const ultimos = new Map<number, Desenho>();
    for (const p of passos) {
      const valem = daEspera.get(p)?.desenhos;
      for (const d of p.desenhos) if (fichas.has(d.id)) ultimos.set(d.id, d);
      const faltam = [...ultimos.values()].filter((d) => p.montao[String(d.id)] && !p.desenhos.some((x) => x.id === d.id)).map((d) => ({ ...d, marcas: undefined, apontados: undefined, trecho: undefined }));
      // `_` diz que o valor não interessa
      desenhosDe.set(p, [...p.desenhos.filter((d) => !naoCabem.has(d.id) && !guardados.has(d.id) && !(d.nomes.length && d.nomes.every((n) => n === '_'))).filter((d) => !d.espera || valem?.has(d.id) || fichas.has(d.id)), ...faltam].map((d) => tabelaInteira(d, p)).sort((a, b) => t.ordem.get(a.id)! - t.ordem.get(b.id)!));
    }
  }
  /** De cada vetor que é linha de uma tabela grande na tela, a tabela e a linha: ele não aparece de novo à parte. */
  const naTabela = (p: Passo, quais?: Set<number>) => new Map(aVista(p).filter((d) => d.forma === 'matriz' && (!quais || quais.has(d.id))).flatMap((d) => linhasNaMao(d, p).map(({ linha, l }) => [linha.id, { tabela: d, l }] as const)));
  const aVista = (p: Passo) => {
    const ds = p.molde && desenhosDe.get(p.molde);
    // quem volta a falar pode ter acabado de receber a primeira estrutura dele
    if (!ds?.length) return desenhosDe.get(p) ?? p.desenhos.filter((d) => !d.espera && !guardados.has(d.id));
    // entre dois passos: as mesmas estruturas de quem está falando, com o conteúdo de agora
    return ds.map((d) => tabelaInteira(p.desenhos.find((x) => x.id === d.id && x.forma === d.forma) ?? d, p)).filter((d) => p.montao[String(d.id % 1e9)] || d.cena);
  };
  const temObjetos = (p: Passo) => !!comLugar && soltos(p).some((id) => comLugar.has(id));

  // ----- o quanto cada estrutura é usada, e quando -----
  const usadas = (p: Passo) => {
    const nomes = new Set(p.daLinha);
    const s = new Set<number>();
    // os objetos que as variáveis da linha seguram, como peças de um desenho
    const seguros = new Set(variaveisDe(p).filter((v) => nomes.has(v.nome) && ehRef(v.valor)).map((v) => `o${v.valor.ref}`));
    for (const d of aVista(p)) if ((seguros.size && d.cena?.pecas.some((q) => seguros.has(q.chave ?? ''))) || d.marcas?.lidas.length || d.marcas?.escritas.length || d.nomes.some((n) => nomes.has(n.split('.').pop()!)) || grafos.get(p.passo)?.get(d.id)?.agora.some((a) => nomes.has(a.nome))) s.add(d.id);
    for (const [id, f] of fichas) if (aVista(p).some((d) => d.id === id) && ([...(p.objetos?.escritas ?? []), ...(p.objetos?.lidas ?? [])].some((x) => f.membros.has(x)) || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && f.membros.has(v.valor.ref)))) s.add(id);
    if (temObjetos(p) && (p.desenhos.some((d) => guardados.has(d.id) && (d.marcas?.lidas.length || d.marcas?.escritas.length)) || p.objetos?.escritas.length || p.objetos?.lidas.length || variaveisDe(p).some((v) => nomes.has(v.nome) && ehRef(v.valor) && comLugar!.has(v.valor.ref)))) s.add(OBJETOS);
    return s;
  };
  const daLinhaDe = passos.map(usadas);
  // na tela, um passo mostra o que a linha anterior acabou de fazer e o que a de agora vai usar
  const usosEm = daLinhaDe.map((s, i) => (i ? new Set([...s, ...[...daLinhaDe[i - 1]].filter((id) => id === OBJETOS || passos[i].montao[String(id % 1e9)])]) : s));
  /** Em que passos cada estrutura entra na linha. */
  const quandoUsa = new Map<number, number[]>();
  daLinhaDe.forEach((s, i) => s.forEach((id) => (quandoUsa.get(id) ?? quandoUsa.set(id, []).get(id)!).push(i)));
  const maisUsada = Math.max(1, ...[...quandoUsa.values()].map((xs) => xs.length));
  const pesoDe = (id: number) => (quandoUsa.get(id)?.length ?? 0) / maisUsada;

  /** Os vetores que guardam os objetos dos cartões. */
  const guardam = new Set<number>();
  if (comLugar) for (const p of passos) for (const d of p.desenhos) if (d.forma === 'vetor' && !d.cena && !guardam.has(d.id) && !guardados.has(d.id) && p.montao[String(d.id)]?.itens?.some((v) => ehRef(v) && comLugar.has(v.ref))) guardam.add(d.id);

  /** Em que arrumações os objetos do vetor ficam cada um na sua linha. */
  const emColuna = objetos.map((o) => {
    const ys = [...o.doVetor].flatMap((id) => (o.onde.has(id) ? [Math.round(o.onde.get(id)!.y)] : []));
    return new Set(ys).size === ys.length;
  });

  const planos = acharPlanos(passos, paralelos);
  const retas = acharRetas(passos);

  // ----- as peças de um passo -----
  type Montagem = Pick<Estado, 'passo' | 'pecas'>;
  /** As estruturas do passo que ficam grandes, cada uma com as formas que pode ter. */
  const montagens = (e: Montagem, quais: Set<number> | undefined): Montavel[] => {
    const p = e.passo;
    const repetidas = naTabela(p, quais);
    const ds = aVista(p).filter((d) => (!quais || quais.has(d.id)) && !repetidas.has(d.id));
    const letras = emLetras(p);
    const usados = new Set<number>();
    const comTabela = new Set<string>();
    const ms: Montavel[] = [];
    const g = grafos.get(p.passo);
    for (const d of ds) {
      if (usados.has(d.id)) continue;
      const juntos = paralelos.has(d.id) ? ds.filter((x) => !usados.has(x.id) && paralelos.get(d.id) === paralelos.get(x.id)).slice(0, 6) : [d];
      for (const x of juntos) usados.add(x.id);
      const peso = Math.max(...juntos.map((x) => pesoDe(x.id)));
      let formas: Bloco[];
      if (fichas.has(d.id)) formas = (fichas.get(d.id)!.linhas > 8 ? [12, 8] : [12]).map((n) => ({ ...blocoDeFicha(d, e, fichas.get(d.id)!, t, n), perde: n < 12 ? 0.1 : 0 }));
      else if (d.cena) formas = blocosDaCena(d, p, t, estreita, g?.get(d.id));
      else if (d.forma === 'matriz' || (t.tabela.has(d.id) && !p.montao[String(d.id)]?.itens?.length)) {
        const lados = ladosDe(d, p, t, letras.filter((x) => !comTabela.has(x.nome)));
        for (const x of lados) if (x) comTabela.add(x.nome);
        formas = blocosDeTabela(d, e, t, estreita, lados);
      } else formas = p.montao[String(d.id)]?.entradas ? blocosDePares(d, e, t, estreita) : blocosDeCasas(juntos, e, t, estreita, guardam.has(d.id));
      ms.push({ formas, peso, ids: juntos.map((x) => x.id) });
    }
    for (const x of planos) {
      const b = blocoDoPlano(x, p);
      if (b) ms.push({ formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.75 });
    }
    const reta = p.reta && retas.get(p.reta);
    if (reta) {
      const b = blocoDaReta(reta, p, estreita);
      ms.push({ formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.8 });
    }
    const naReta = p.regua && blocoDaRegua(p.regua, estreita);
    if (naReta) ms.push({ formas: [naReta, ...[0.8, 0.64].map((k) => ({ ...emEscala(naReta, k), k }))], peso: 0.75 });
    for (const x of letras) if (!comTabela.has(x.nome)) ms.push({ formas: blocosDeLetras(x, t, estreita), peso: 0.6 });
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
      ms.push({ formas, peso: pesoDe(OBJETOS) });
      return;
    }
    const [emPe, ...deitados] = ms[k].formas;
    // a tabela de objetos também pode ficar em cima dos cartões que não são linha dela
    const ficha = ms[k].ids?.some((id) => fichas.has(id));
    const juntas = formas.flatMap((o, i) => (ficha ? [doLado(emPe, o), emCimaDe(emPe, o)] : emColuna[i] ? [doLado(emPe, o)] : deitados.slice(0, 3).map((v) => emCimaDe(v, o))));
    ms[k] = { formas: juntas, peso: Math.max(ms[k].peso ?? 0, pesoDe(OBJETOS)), ids: ms[k].ids };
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
  const formasDosObjetos = (e: Montagem) => objetos.map((o, i) => ({ ...noRecorte(blocoDeObjetos(e, o, ultimo, soltos), e.passo, i), perde: (i ? 0.03 : 0) + (o.curtos ? 0.12 : 0) }));
  /** As caixas e as estruturas recolhidas, cada uma em mais de uma largura. */
  const formasDasCaixas = (cs: CaixaDeVariavel[], p: Passo, escondidas: number): Bloco[] => {
    const e = espacoEm(p);
    return LARGS.flatMap((m, i) => {
      const { w, h } = emLinhas(cs, m);
      const lugar = { w: Math.max(e[i]?.w ?? 0, w), h: Math.max(e[i]?.h ?? 0, h) };
      return i && lugar.w >= Math.max(e[i - 1]?.w ?? 0, emLinhas(cs, LARGS[i - 1]).w) ? [] : [blocoDeVariaveis(cs, m, lugar, escondidas)];
    });
  };
  const formasDasRecolhidas = (rs: Recolhida[]) => (estreita ? [780, 520] : [1300, 800, 500]).map((m) => blocoDeRecolhidas(rs, m, estreita ? 30 : 25));
  /** A faixa da conta, em cima de tudo. */
  const MESA = estreita ? 132 : 146;
  const folgas = { lados: estreita ? 36 : 110, alto: MESA + 16, maximo: estreita ? 0.95 : 1 };
  const plantas = new Map<string, Planta>();
  /** O mesmo conjunto, do mesmo tamanho, tem sempre a mesma planta. */
  const plantaDe = (ms: Montavel[], ordem: 'melhor' | 'altas' | 'dada' = 'melhor', crescer = false): Planta => {
    const chave = ordem + (crescer ? '+' : '') + ms.map((m) => `${Math.round((m.peso ?? 0) * 20)}:${m.formas.map((f) => `${Math.round(f.w)}x${Math.round(f.h)}`).join()}`).join('|');
    let r = plantas.get(chave);
    if (!r) plantas.set(chave, (r = fazerPlanta(ms, vista, folgas, ordem, crescer)));
    return r;
  };

  let ordemDaCena: 'altas' | 'dada' = 'dada';
  /** Quem já tem um desenho por onde a recursão anda não precisa de outro. */
  const andaPorNos = passos.some((p) => temObjetos(p) || p.desenhos.some((d) => d.cobre || /^(árvore|grafo|lista|lista_dupla|nós ligados)$/.test(d.forma)));
  let recursao = andaPorNos ? undefined : arvoreDeChamadas(passos);
  let noFim: typeof recursao;
  const pilha = recursao || andaPorNos ? undefined : pilhaDe(passos);
  const formasDasChamadas = (b: Bloco): Montavel => ({ formas: [b, ...[0.8, 0.64].map((k) => ({ ...emEscala(b, k), k }))], peso: 0.55 });
  /** De cada passo, as estruturas que ficam grandes. As outras viram uma linha com o nome e os valores. */
  const grandes = new Map<number, Set<number>>();
  /** As que já se leem inteiras no grafo ou na árvore delas: recolhidas, nem a linha de texto aparece. */
  const noDesenho = new Set<number>();
  {
    const contas = new Map<string, number>();
    const idsDe = (p: Passo) => [...aVista(p).map((d) => d.id), ...(temObjetos(p) ? [OBJETOS] : [])];
    const chaveCom = (p: Passo, ids: number[], quais: Set<number>) => `${t.faseDe.get(p)}/${classeDe(p)}${semCaixas.has(p) ? '-' : ''}/${faseDe(p)}/${ids.map((id) => `${quais.has(id) ? '+' : ''}${id}`)}/${emLetras(p).map((x) => x.nome)}`;
    const montadas = (p: Passo, quais: Set<number>) => {
      const e = { passo: p, pecas: {} };
      const ms = montagens(e, quais);
      if (quais.has(OBJETOS) && temObjetos(p)) comObjetos(ms, formasDosObjetos(e));
      const repetidas = naTabela(p, quais);
      const rs = aVista(p).filter((d) => !quais.has(d.id) && !repetidas.has(d.id) && !(noDesenho.has(d.id) && quais.has(d.id + 1e9))).map((d) => recolher(d, e, t, estreita));
      if (rs.length) ms.push({ formas: formasDasRecolhidas(rs), peso: 0.4 });
      const cs = formasDasCaixas([], p, 0).filter((f) => f.w);
      if (cs.length) ms.push({ formas: cs, peso: 0.6 });
      return ms;
    };
    const letraCom = (p: Passo, ids: number[], quais: Set<number>) => {
      const chave = chaveCom(p, ids, quais);
      let r = contas.get(chave);
      if (r === undefined) contas.set(chave, (r = plantaDe(montadas(p, quais)).menor));
      return r;
    };
    const proximo = new Map<number, number>();
    /** Quando a linha usa a estrutura de novo, a partir do passo `i`. */
    const proximoUso = (id: number, i: number) => {
      const xs = quandoUsa.get(id) ?? [];
      let k = proximo.get(id) ?? 0;
      while (k < xs.length && xs[k] < i) k++;
      proximo.set(id, k);
      return xs[k] ?? Infinity;
    };
    /** O que fica grande em cada passo. Para juntar o que o programa usa, a letra desce até `minimo`; para mostrar o resto, até `bom`. */
    const escolher = (bom: number, minimo: number, fora: Set<number> = new Set()) => {
      let quais = new Set<number>();
      let antes = '';
      const conhecidas = new Set<number>();
      proximo.clear();
      const doPasso: { ids: number[]; quais: Set<number> }[] = [];
      passos.forEach((p, i) => {
        const ids = idsDe(p);
        const agora = usosEm[i];
        const chave = `${t.faseDe.get(p)}/${ids}`;
        const faltam = ids.filter((id) => !quais.has(id) && !fora.has(id) && (agora.has(id) || !conhecidas.has(id)));
        if (chave !== antes || faltam.length) {
          antes = chave;
          for (const id of faltam) conhecidas.add(id);
          let novas = new Set([...quais, ...faltam]);
          // quando não cabe, sai primeiro a que o programa vai demorar mais para usar de novo
          for (;;) {
            const letra = letraCom(p, ids, novas);
            if (letra >= bom) break;
            // uma estrutura sozinha nunca vira uma linha de texto
            if (ids.filter((id) => novas.has(id)).length < 2) break;
            const saem = ids.filter((id) => novas.has(id) && !agora.has(id)).map((id) => [id, proximoUso(id, i)]).sort((a, b) => b[1] - a[1] || pesoDe(a[0]) - pesoDe(b[0]));
            if (!saem.length) break;
            // a que ainda vai ser usada só sai quando a letra fica pequena demais
            if (saem[0][1] < Infinity && letra >= minimo) break;
            const sem = new Set(novas);
            sem.delete(saem[0][0]);
            // tirar uma que não faz diferença só esconde
            if (saem[0][1] === Infinity && letra >= minimo && letraCom(p, ids, sem) < letra * 1.12) break;
            novas = sem;
          }
          quais = novas;
        }
        doPasso.push({ ids, quais });
      });
      // o que ficou de fora volta quando cabe no trecho inteiro em que estaria escondido
      const todas = new Set(doPasso.flatMap((x) => x.ids));
      for (const id of [...todas].filter((id) => !noDesenho.has(id)).sort((a, b) => pesoDe(b) - pesoDe(a))) {
        for (let i = 0; i < doPasso.length; ) {
          const fora = (k: number) => k < doPasso.length && doPasso[k].ids.includes(id) && !doPasso[k].quais.has(id);
          if (!fora(i)) {
            i++;
            continue;
          }
          let ate = i;
          let cabe = true;
          let ja = '';
          while (fora(ate)) {
            const { ids, quais } = doPasso[ate];
            const chave = `${t.faseDe.get(passos[ate])}/${ids}/${[...quais]}`;
            if (cabe && chave !== ja) cabe = letraCom(passos[ate], ids, new Set([...quais, id])) >= bom;
            ja = chave;
            ate++;
          }
          if (cabe) {
            const mais = new Map<Set<number>, Set<number>>();
            for (let k = i; k < ate; k++) {
              const x = doPasso[k];
              if (!mais.has(x.quais)) mais.set(x.quais, new Set([...x.quais, id]));
              x.quais = mais.get(x.quais)!;
            }
          }
          i = ate;
        }
      }
      let trocas = 0;
      doPasso.forEach((x, i) => {
        const antes = doPasso[i - 1];
        if (antes && antes.quais !== x.quais && x.ids.some((id) => antes.ids.includes(id) && antes.quais.has(id) !== x.quais.has(id))) trocas++;
      });
      return { doPasso, trocas };
    };
    // uma letra um pouco menor o tempo todo incomoda menos do que estruturas que entram e saem
    let melhor: ReturnType<typeof escolher> | null = null;
    for (const [bom, minimo] of estreita ? [[0.38, 0.33], [0.34, 0.31], [0.32, 0.29]] : [[0.38, 0.3], [0.32, 0.27]]) {
      const e = escolher(bom, minimo);
      if (!melhor || e.trocas < melhor.trocas * 0.6) melhor = e;
      if (melhor.trocas < 3) break;
    }
    // ainda entram e saem demais, ou a letra fica miúda no telefone: as menos usadas ficam numa linha de texto do começo ao fim, com os valores
    /** O quanto a letra fica abaixo da de ler, somando os passos. */
    const miudos = (e: ReturnType<typeof escolher>) => e.doPasso.reduce((s, x, i) => s + Math.min(1, 3 * Math.max(0, 1 - letraCom(passos[i], x.ids, x.quais) / (estreita ? 0.36 : 0.4))), 0) / passos.length;
    const defeito = (e: ReturnType<typeof escolher>) => e.trocas * 1.5 + miudos(e) * 40;
    const fora = new Set<number>();
    // o grafo do dicionário, a árvore do vetor: a mesma informação duas vezes só cabe numa cena folgada, e quem recolhe é a tabela, não o desenho
    const media = (e: ReturnType<typeof escolher>) => e.doPasso.reduce((s, x, i) => s + letraCom(passos[i], x.ids, x.quais), 0) / passos.length;
    const comDesenho = new Map<number, [number, number]>();
    for (const p of passos) {
      const ids = new Set(p.desenhos.map((d) => d.id));
      for (const d of p.desenhos) {
        if (d.id >= 1e9 || d.forma === 'matriz') continue;
        const [n, k] = comDesenho.get(d.id) ?? [0, 0];
        comDesenho.set(d.id, [n + 1, k + (ids.has(d.id + 1e9) ? 1 : 0)]);
      }
    }
    const repetem = [...comDesenho].filter(([, [n, k]]) => k > n * 0.8).map(([id]) => id);
    const comTudo = repetem.length ? media(melhor!) : 1;
    if (comTudo < (estreita ? 0.42 : 0.5)) {
      for (const id of repetem) noDesenho.add(id);
      contas.clear();
      const e = escolher(estreita ? 0.38 : 0.42, 0.32, noDesenho);
      // um vetor curto ainda ensina onde cada nó mora: ele só sai quando a cena ganha com isso
      const curto = passos.some((p) => p.desenhos.some((d) => d.forma === 'vetor' && repetem.includes(d.id) && (p.montao[String(d.id)]?.itens?.length ?? 0) <= 12));
      if (media(e) > comTudo * (curto ? 1.1 : 1.04)) {
        melhor = e;
        for (const id of repetem) fora.add(id);
      } else {
        noDesenho.clear();
        contas.clear();
      }
    }
    // uma que passa pela tela e some não é a que ocupa o lugar, e uma tabela, uma fila ou uma árvore em texto não diz nada
    const presente = new Map<number, number>();
    for (const x of melhor!.doPasso) for (const id of x.ids) presente.set(id, (presente.get(id) ?? 0) + 1);
    const pouco = [...presente.keys()].filter((id) => id !== OBJETOS && !fora.has(id) && !t.tabela.has(id) && !t.desenhadas.has(id) && pesoDe(id) < 0.85 && presente.get(id)! > passos.length * 0.2).sort((a, b) => pesoDe(a) - pesoDe(b));
    let atual = defeito(melhor!);
    while (atual > 4 && pouco.length && fora.size < 6) {
      fora.add(pouco.shift()!);
      const e = escolher(estreita ? 0.32 : 0.34, estreita ? 0.29 : 0.3, fora);
      const d = defeito(e);
      if (d < atual * 0.9 && e.trocas <= Math.max(3, melhor!.trocas)) [melhor, atual] = [e, d];
    }
    melhor!.doPasso.forEach((x, i) => grandes.set(passos[i].passo, x.quais));
    // a ordem das estruturas é uma só, do começo ao fim: a que soma mais nos conjuntos que aparecem
    const quantos = new Map<string, [number, number]>();
    melhor!.doPasso.forEach((x, i) => {
      const chave = chaveCom(passos[i], x.ids, x.quais);
      const [n, k] = quantos.get(chave) ?? [0, i];
      quantos.set(chave, [n + 1, k]);
    });
    let sobra = 0;
    for (const [n, i] of [...quantos.values()].sort((a, b) => b[0] - a[0]).slice(0, 12)) {
      const ms = montadas(passos[i], melhor!.doPasso[i].quais);
      if (ms.length > 2) sobra += n * (plantaDe(ms, 'altas').nota - plantaDe(ms, 'dada').nota);
    }
    ordemDaCena = sobra > 0 ? 'altas' : 'dada';
    // as chamadas de uma recursão que se divide só entram quando a letra do resto continua boa ou quase não muda
    if (recursao) {
      const lugar = formasDasChamadas({ w: recursao.w, h: recursao.h, letra: 0.8, por() {} });
      const dentro = passos.flatMap((p, i) => (p.quadros.length > 1 ? [i] : []));
      const xs = dentro.filter((_, k) => k % Math.ceil(dentro.length / 10) === 0);
      const cabe = xs.filter((i) => {
        const ms = montadas(passos[i], melhor!.doPasso[i].quais);
        const com = plantaDe([...ms, lugar], ordemDaCena).menor;
        return com >= (estreita ? 0.33 : 0.5) || com >= Math.max(plantaDe(ms, ordemDaCena).menor * 0.85, 0.36);
      });
      if (!xs.length || cabe.length < xs.length) {
        // numa tela em pé que não a comporta, ela fica para o fim, quando as estruturas de dentro já saíram
        if (estreita) noFim = recursao;
        recursao = undefined;
      }
    }
  }

  const prontos = new WeakMap<Estado, { m: Atores; w: number; h: number }>();
  /** As setas das casas de `d` até os cartões dos objetos, e se todas chegam livres, sem passar por dentro de outra peça nem cruzar outra. */
  const setasDe = (m: Atores, d: Desenho, { passo: p, pecas }: Montagem) => {
    const pares = (p.montao[String(d.id)]?.itens ?? p.montao[String(d.id)]?.entradas?.map((x) => x[1]) ?? []).slice(0, 300).flatMap((v, k) => {
      const chave = chaveDaCasa(d, p, pecas, 0, k);
      const [a, b] = [m.get(chave), ehRef(v) ? m.get(`no:${v.ref}`) : undefined];
      return a && b ? [{ chave, a, b }] : [];
    });
    const setas = pares.map(({ chave, a, b }) => ({ chave, a, b, pontos: curva({ ...a, y: a.y + (b.y >= a.y + 100 && Math.abs(b.x - a.x) < (b.y - a.y) * 2 ? 24 : 0), no: true }, { ...b, no: true }, 0) }));
    const outras = [...m].flatMap(([k, a]) => (a.forma === 'aresta' || a.forma === 'moldura' || /^(num|indice|nome|classe|valor|campo|rotulo):/.test(k) ? [] : [{ ...a, w: Math.max(a.w, a.texto.length * a.tam * 0.5), h: Math.max(a.h, a.tam), no: true }]));
    const desce = setas.every(({ a, b }) => b.y >= a.y + 100);
    const presas = setas.some(({ a, b, pontos }, i) => (!desce && b.x - b.w / 2 < a.x + a.w / 2 + 30) || atravessa(pontos.slice(1, -1), outras.filter((c) => (c.x !== b.x || c.y !== b.y) && (c.x !== a.x || c.y !== a.y))) || setas.slice(0, i).some((o) => (desce ? (o.a.x - a.x) * (o.b.x - b.x) : (o.a.y - a.y) * (o.b.y - b.y)) < 0));
    return { setas, livres: !presas };
  };
  let decididas: Map<number, boolean> | null = null;
  /** As setas de uma coleção estão lá do começo ao fim, ou não estão: quem decide é uma amostra do trecho. */
  const temSetas = (id: number): boolean => {
    if (!decididas) {
      const conta = new Map<number, [number, number]>();
      const pulo = Math.max(1, Math.floor(passos.length / 24));
      for (let i = 0; i < passos.length; i += pulo) {
        const e = { passo: passos[i], pecas: {} } as Estado;
        const { m, ds, tem } = porPecas(e);
        if (!tem) continue;
        for (const d of ds) {
          if (d.cena || fichas.has(d.id)) continue;
          const { setas, livres } = setasDe(m, d, e);
          const [n, total] = conta.get(d.id) ?? [0, 0];
          if (setas.length) conta.set(d.id, [n + (livres ? 1 : 0), total + 1]);
        }
      }
      decididas = new Map([...conta].map(([k, [n, total]]) => [k, n >= total * 0.8]));
    }
    return decididas.get(id) ?? false;
  };
  /** As peças do passo no lugar delas, sem as setas das casas e sem a saída do fim. */
  const porPecas = (e: Estado) => {
    const p = e.passo;
    const quais = grandes.get(moldeDe(p).passo);
    const repetidas = naTabela(p, quais);
    const ds = aVista(p).filter((d) => (!quais || quais.has(d.id)) && !repetidas.has(d.id));
    const recolhidas = aVista(p).filter((d) => !ds.includes(d) && !repetidas.has(d.id) && !(noDesenho.has(d.id) && ds.some((x) => x.id === d.id + 1e9))).map((d) => recolher(d, e, t, estreita));
    const ms = montagens(e, quais);
    const tem = temObjetos(p) && (!quais || quais.has(OBJETOS));
    if (tem) comObjetos(ms, formasDosObjetos(e));
    else if (temObjetos(p)) recolhidas.push({ id: 'objetos', nome: 'objetos', texto: cortar([...new Set(soltos(p).map((id) => nomeDeObjeto(p, id)))].join(', '), estreita ? 30 : 38) });
    const daAnonima = nomesDaAnonima(p);
    const noVertice = nosVertices(p, quais);
    // o que já tem o nome escrito em algum bloco à vista não ganha caixa
    const comNome = new Set([...ms.flatMap((m) => [...(m.formas[0].nomes ?? [])].filter((n) => m.formas.every((f) => !f.nomes || f.nomes.has(n)))), ...ds.flatMap((d) => (d.cena ? (d.apontados ?? []).filter((a) => !a.campo).map((a) => a.nome) : []))]);
    const seguros = new Set(variaveisDe(p).flatMap((v) => (ehRef(v.valor) && comNome.has(v.nome) ? [v.valor.ref] : [])));
    const caixas = caixasDe(p, (id) => seguros.has(id) || (tem && guardados.has(id)) || (tem && !!comLugar?.has(id)), estreita, ordem, comNome).filter((c) => !noVertice.has(c.nome) && !vista.semCaixa?.includes(c.nome));
    const soltas = caixas.filter((c) => !daAnonima.has(c.nome));
    const cs = asQueCabem(soltas, p);
    if (soltas.length < caixas.length) ms.push({ formas: [blocoDaAnonima([...daAnonima].flatMap((n) => caixas.filter((c) => c.nome === n)), maximo, cortar(p.pronta?.nome ?? nomeDaChamada(p, p.quadros.length - 1), 24))] });
    if (recolhidas.length) ms.push({ formas: formasDasRecolhidas(recolhidas), peso: 0.4 });
    const dasCaixas = formasDasCaixas(cs, p, soltas.length - cs.length).filter((f) => f.w);
    if (dasCaixas.length) ms.push({ formas: dasCaixas, peso: 0.6 });
    const chamadas = recursao ? blocoDasChamadas(recursao, e) : noFim && e.fim ? blocoDasChamadas(noFim, e) : null;
    if (chamadas) {
      const lugar = formasDasChamadas(chamadas);
      if (recursao || plantaDe([...ms, lugar], ordemDaCena, true).menor >= 0.36) ms.push(lugar);
    }
    if (pilha && !e.fim) ms.push(formasDasChamadas(blocoDaPilha(pilha, e)));
    const planta = plantaDe(ms, ordemDaCena, true);
    const melhor = { W: planta.w, H: planta.h };
    const m: Atores = new Map();
    for (const l of planta.lugares) emEscala(ms[l.i].formas[l.forma], l.escala).por(m, l.x, l.y);
    if (repetidas.size)
      apelidos.set(m, new Map([...repetidas].flatMap(([id, { tabela, l }]) => {
        const x = p.desenhos.find((d) => d.id === id)!;
        return [[`bloco:${id}`, `num:${tabela.id}:0:${l}`] as [string, string], ...(p.montao[String(id)]?.itens ?? []).slice(0, 300).flatMap((_, c): [string, string][] => [[chaveDaCasa(x, p, e.pecas, 0, c), `casa:${tabela.id}:${l}:${c}`], [`num:${id}:0:${c}`, `num:${tabela.id}:1:${c}`]])];
      })));
    return { m, ds, tem, melhor };
  };
  const montar = (e: Estado) => {
    let g = prontos.get(e);
    if (g) return g;
    const { m, ds, tem, melhor } = porPecas(e);
    // a casa que guarda um objeto aponta para o cartão dele
    if (tem)
      for (const d of ds)
        if (!d.cena && !fichas.has(d.id) && temSetas(d.id))
          for (const { chave, a, pontos } of setasDe(m, d, e).setas) m.set(`liga:${chave}`, novo({ forma: 'aresta', pontos, x: a.x, y: a.y, w: 3, seta: 1, apagado: 0.45, camada: -1 }));
    // sem variável nem estrutura, o que aparece é a saída
    if (!m.size) {
      const s = saidaNoEspaco(e.saida, estreita ? 370 : 900, estreita ? 480 : 340, estreita ? 28 : 34);
      if (s.linhas.length) {
        s.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: -s.larg / 2, y: (i - (s.linhas.length - 1) / 2) * s.salto, anc: 'e', texto: l, tam: s.tam, peso: 500 })));
        nota(m, 'saida', s.titulo, 0, (-(s.linhas.length - 1) / 2) * s.salto - 58);
      } else nota(m, 'saida', variaveisDe(e.passo).length ? 'nenhuma saída ainda' : 'nenhuma variável ainda', 0, 0);
    } else if (e.fim) {
      // no fim, o que o programa escreveu
      const s = saidaDoFim(e, melhor.W, melhor.H);
      const n = s.linhas.length;
      s.linhas.forEach((l, i) => m.set(`saida:${i}`, novo({ forma: 'texto', x: -s.larg / 2, y: -melhor.H / 2 - 34 - (n - i) * s.salto, anc: 'e', texto: l, tam: s.tam, peso: 500 })));
      if (n) m.set('saida', novo({ forma: 'texto', x: 0, y: -melhor.H / 2 - 38 - (n + 1) * s.salto, texto: s.titulo, tam: Math.max(20, s.tam * 0.72), mono: false, apagado: 0.45 }));
    }
    acomodarNomes(m);
    prontos.set(e, (g = { m, w: melhor.W, h: melhor.H }));
    return g;
  };
  /** A saída no fim: o alto que sobra na tela depois de a cena ocupar a largura, com lugar para pelo menos quatro linhas. */
  const saidaDoFim = (e: Estado, w: number, h: number) => {
    const larg = Math.max(w + (estreita ? 36 : 110), estreita ? 400 : 700);
    // numa cena grande, vista de longe, a letra da saída cresce para continuar legível
    const k = Math.max(1, Math.min(1.7, 0.46 / Math.min(vista.w / larg, vista.h / (h + 260))));
    const sobra = (vista.h * larg) / vista.w - h - 150;
    return saidaNoEspaco(e.saida, larg - 30, Math.max((estreita ? 200 : 162) * k, Math.min((estreita ? 560 : 400) * k, sobra)), 28 * k);
  };
  const daFaixa = (e: Estado) => MESA + aMaisNaFaixa(e, estreita);
  /** O alto que fica livre: para a conta e, no fim, para as linhas da saída. */
  const alto = (e: Estado, w: number, h: number) => {
    if (!e.fim) return daFaixa(e);
    const s = saidaDoFim(e, w, h);
    return Math.max(MESA, 90 + (s.linhas.length + 1) * s.salto);
  };
  const focoDe = (e: Estado) => {
    const { m } = montar(e);
    for (const q of e.foco) {
      // o campo de um cartão: a bolinha fica no cartão, sem tapar o valor
      const k = q.replace(/^valor:(\d+):.*$/, 'no:$1');
      // a variável que virou índice ou está num vértice não tem caixa: vale o nome dela
      const nome = k.startsWith('var:') ? k.slice(4) : '';
      const a = m.get(k) ?? m.get(apelidos.get(m)?.get(k) ?? '') ?? (k.startsWith('no:') ? [...m].find(([c]) => c.endsWith(`:o${k.slice(3)}`))?.[1] : nome ? [...m].find(([c]) => /^(indice|vertice):/.test(c) && c.endsWith(`:${nome}`))?.[1] : undefined)
        // numa estrutura que virou uma linha de texto, a bolinha fica na linha dela
        ?? m.get(`recolhida:${/^(?:casa|cena|bloco|num|peca|par):(\d+)/.exec(k)?.[1]}:nome`);
      if (a) return a;
    }
    return null;
  };
  const pontos = new WeakMap<Estado, { x: number; y: number; z: number }>();
  return {
    cenario: 'geral',
    vies: 0.3,
    trilha: true,
    atores: (e) => montar(e).m,
    camera(e): Camera {
      const g = montar(e);
      const [w, h] = [Math.max(g.w + (estreita ? 36 : 110), estreita ? 400 : 700), Math.max(g.h + alto(e, g.w, g.h) + 16, estreita ? 520 : 430)];
      const y = -alto(e, g.w, g.h) / 2;
      const zoom = Math.min(vista.w / w, vista.h / h);
      const legivel = estreita ? 0.25 : 0.27;
      // sem nada em uso numa cena grande, a câmera mostra o começo dela
      const a = focoDe(e) ?? [...g.m.values()].find((x) => x.forma !== 'aresta' && x.forma !== 'moldura');
      if (zoom >= legivel || !a || e.fim) return { x: 0, y, z: 0, w, h };
      // não cabe com letra legível: a câmera chega no que está em uso
      const [vw, vh] = [vista.w / legivel, vista.h / legivel];
      const meio = (alvo: number, tudo: number, ve: number) => (ve >= tudo ? 0 : Math.max(-(tudo - ve) / 2, Math.min((tudo - ve) / 2, alvo)));
      return { x: meio(a.x, w, vw), y: y + meio(a.y - 40 - y, h, vh), z: 0, w: vw, h: vh, passeia: true };
    },
    ponto(e) {
      let p = pontos.get(e);
      if (p) return p;
      const g = montar(e);
      const a = focoDe(e);
      // em cima de um objeto ficam os nomes de quem aponta para ele
      const onde = a ? cantoLivre(g.m, a, (e.foco[0] ?? '').startsWith('no:') && a.forma === 'bloco') : [-g.w / 2, -g.h / 2 - 20];
      pontos.set(e, (p = { x: onde[0], y: onde[1], z: a ? -30 : -20 }));
      return p;
    },
    mesa(e) {
      const c = this.camera(e);
      return { x: c.x, y: c.y - c.h / 2 + 74, z: 0 };
    },
  };
}
