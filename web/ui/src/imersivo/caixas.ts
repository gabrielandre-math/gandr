// As variáveis em caixas e as estruturas que não cabem grandes.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { indicesNaCena, novo } from './arranjo';
import { ehRef, variaveisDe, type Desenho, type Passo, type Valor, type Variavel } from './rastro';
import { asPontas, emCasa, emTexto } from './nome';
import type { Bloco } from './planta';
import { casasDoDesenho, comPares, emLetras, escritaDe, janela, larguraDe, moldeDe, nota, tamanhoDaCasa, type Tamanhos, variaveisEmEspera } from './medidas';

/** Quantas variáveis soltas cabem com letra legível. */
export const MAXIMO_DE_CAIXAS = { pc: 24, telefone: 18 };

export interface CaixaDeVariavel {
  nome: string;
  /** O que se lê em cima da caixa, quando não é o nome: `numeros.quantos` no lugar de `isto.quantos`. */
  rotulo?: string;
  texto: string;
  nulo: boolean;
  w: number;
  tam: number;
  /** Uma função guardada: o corpo dela em até três linhas. */
  linhas?: string[];
  /** De quem chamou a função de agora, e ainda vai ser usada na linha que espera. */
  espera?: boolean;
}
/** `Folha`: o valor que o programa usa no lugar de um nó, e que não guarda nada. */
const vazioDe = (p: Passo, v: Valor) => ehRef(v) && !!p.ninguem?.[v.ref] && !Object.keys(p.montao[String(v.ref)]?.campos ?? { x: 0 }).length;
/** As variáveis da função que está rodando que não aparecem em nenhum bloco. */
export function caixasDe(p: Passo, mostrado: (id: number) => boolean, estreita: boolean, ordem?: Map<string, number>, nomesNaCena?: Set<string>, nasLinhas?: Set<number>): CaixaDeVariavel[] {
  const indices = nomesNaCena ?? new Set([...indicesNaCena(p), ...emLetras(p).flatMap((x) => [x.nome, ...x.indices.filter((i) => !i.campo).map((i) => i.nome)])]);
  const esperam = new Set<Variavel>(variaveisEmEspera(p));
  const daAnonima = nomesDaAnonima(p);
  const isto = variaveisDe(p).find((v) => v.nome === 'isto')?.valor;
  const seus = ehRef(isto) ? p.montao[String(isto.ref)]?.campos : undefined;
  const semLugar = (moldeDe(p).semLugar ?? []).flatMap((c) => (seus?.[c] ? [{ nome: `isto.${c}`, valor: seus[c] }] : []));
  return [...variaveisDe(p), ...semLugar, ...esperam]
    // `_` diz que o valor não interessa
    .filter((v) => v.nome !== '_')
    .sort((a, b) => (ordem?.get(a.nome) ?? 0) - (ordem?.get(b.nome) ?? 0))
    .filter((v) => {
      if (indices.has(v.nome)) return false;
      if (!ehRef(v.valor)) return true;
      // o caso vazio não tem nó: quem está nele fica numa caixa, como quem é nulo
      if (vazioDe(p, v.valor)) return !v.nome.startsWith('isto');
      // o que já aparece num bloco não precisa de caixa
      const temDesenho = (id: number) => p.desenhos.some((d) => !d.espera && d.id === id);
      const o = p.montao[String(v.valor.ref)];
      if (!o || temDesenho(v.valor.ref) || mostrado(v.valor.ref)) return false;
      // no meio de `para cada (letra, pagina) em d`, o vetor novo já está à vista com este nome
      if (p.desenhos.some((d) => !d.espera && d.nomes.includes(v.nome))) return false;
      // um vetor de tabelas, cada uma no desenho dela
      if (o.itens?.length && o.itens.every((x) => ehRef(x) && temDesenho(x.ref))) return false;
      // a ligação de um grafo é um traço, sem lugar para o nome de quem a segura
      const temPeca = p.desenhos.some((d) => d.cena?.pecas.some((q) => q.chave === `o${v.valor.ref}`));
      return !(p.cobertas || []).includes(v.valor.ref) || !!p.internos?.has(v.valor.ref) || (!!o.campos && !temPeca && !!asPontas(p, v.valor.ref));
    })
    .map((v): CaixaDeVariavel => {
      const rotulo = v.nome.startsWith('isto.') ? doDono(p, v.nome) : undefined;
      const c = umaCaixa(v);
      return rotulo ? { ...c, rotulo, w: Math.max(c.w, larguraDe(Math.min(rotulo.length, estreita ? 26 : 40), 23) + 10) } : c;
    });
  function umaCaixa(v: Variavel): CaixaDeVariavel {
    // no quadro de uma função anônima, que é pequeno, a que ela recebeu se conhece pelo que guarda: `(coluna = 0)`
    const guardada = estreita && daAnonima.has(v.nome) && ehRef(v.valor) ? p.montao[String(v.valor.ref)]?.curto : undefined;
    const guarda = guardada && guardada.length > 27 ? / \([^()]* = [^()]*\)$/.exec(guardada)?.[0] : undefined;
    if (guarda && guarda.length < 22) return { nome: v.nome, texto: `função${guarda}`, tam: 25, nulo: false, espera: esperam.has(v), w: larguraDe(guarda.length + 6, 25) + 34 };
    // uma lista de funções: cada uma na linha dela
    const os = ehRef(v.valor) ? p.montao[String(v.valor.ref)]?.itens : undefined;
    const corpos = (os ?? []).map((x) => (ehRef(x) ? p.montao[String(x.ref)]?.curto : undefined));
    if (corpos.length > 1 && corpos.length < 4 && corpos.every(Boolean)) {
      const linhas = corpos.map((c) => corpoCurto(c!, estreita ? 32 : 44));
      const tam = linhas.length > 2 ? 21 : 23;
      return { nome: v.nome, texto: '', linhas, tam, nulo: false, espera: esperam.has(v), w: Math.max(92, larguraDe(Math.max(...linhas.map((l) => l.length)), tam) + (estreita ? 64 : 34), larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
    }
    const curto = ehRef(v.valor) ? p.montao[String(v.valor.ref)]?.curto : undefined;
    if (curto && curto.length > 20) {
      // no telefone, a linha mais curta deixa a letra maior; o corpo comprido usa a linha toda
      const curtas = emAteTres(curto, 27);
      const linhas = estreita && !curtas.some((l) => l.endsWith('…')) ? curtas : emAteTres(curto, estreita ? 34 : 38);
      const tam = linhas === curtas ? 25 : linhas.length > 2 ? 21 : 23;
      return { nome: v.nome, texto: '', linhas, tam, nulo: false, espera: esperam.has(v), w: Math.max(92, larguraDe(Math.max(...linhas.map((l) => l.length)), tam) + (estreita && linhas.length > 2 ? 64 : 30), larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
    }
    // uma frase quebra em linhas antes de a letra diminuir ou de o meio sumir; com espaços que alinham colunas, ela não é uma frase
    const frase = v.valor.tipo === 'texto' ? emTexto(v.valor, p) : '';
    if (frase.length > (estreita ? 46 : 54) && !/ {2}/.test(frase)) {
      const linhas = emAteTres(frase, estreita ? 30 : 36);
      const tam = linhas.length > 2 ? 21 : 23;
      if (!linhas.some((l) => l.endsWith('…'))) return { nome: v.nome, texto: '', linhas, tam, nulo: false, espera: esperam.has(v), w: Math.max(92, larguraDe(Math.max(...linhas.map((l) => l.length)), tam) + 30, larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
    }
    const dentro = oQueOProgramaUsa(p, v.valor, nasLinhas);
    // no telefone, campos de nome comprido tomariam o lugar das estruturas
    if (dentro && !(estreita && dentro.length > 16)) {
      const linhas = [cortar(emTexto(v.valor, p), estreita ? 24 : 30), dentro];
      return { nome: v.nome, texto: '', linhas, tam: 23, nulo: false, espera: esperam.has(v), w: Math.max(92, larguraDe(Math.max(...linhas.map((l) => l.length)), 23) + 30, larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
    }
    const texto = pelasPontas(emTexto(v.valor, p), estreita ? 46 : 70);
    // um texto comprido vem em letra menor, para caber inteiro
    const tam = texto.length > (estreita ? 32 : 46) ? 20 : texto.length > 20 ? 25 : 34;
    return { nome: v.nome, texto, tam, nulo: v.valor.tipo === 'nulo' || vazioDe(p, v.valor), espera: esperam.has(v), w: Math.max(92, larguraDe(texto.length, tam) + 34, larguraDe(Math.min(v.nome.length, estreita ? 26 : 40), 23) + 10) };
  }
}
/**
 * O objeto que nenhum cartão mostra (a tarefa que saiu da fila) não é só o nome
 * dele: os números que o programa lê ou muda vão embaixo, `prio 5, falta 3`.
 */
function oQueOProgramaUsa(p: Passo, v: Valor, nasLinhas?: Set<number>): string | null {
  const o = ehRef(v) ? p.montao[String(v.ref)] : undefined;
  if (!o?.campos || o.classe?.includes('.') || !/^"/.test(emTexto(v, p))) return null;
  // numa tabela à vista, a linha dele já tem todos os campos
  if (nasLinhas?.has(v.ref!)) return null;
  const cs = Object.entries(o.campos).filter(([n, x]) => /^(inteiro|real)$/.test(x.tipo ?? '') && p.camposUsados?.has(n));
  return cs.length && cs.length < 4 ? cs.map(([n, x]) => `${n.replace(/_$/, '')} ${emTexto(x, p)}`).join(', ') : null;
}
/** Com dois objetos da mesma classe à vista, `isto.quantos` não diz de qual: vale o nome que quem chamou dá a ele. */
function doDono(p: Passo, nome: string): string | undefined {
  const isto = variaveisDe(p).find((v) => v.nome === 'isto')?.valor;
  const classe = ehRef(isto) ? p.montao[String(isto.ref)]?.classe : undefined;
  if (!classe || Object.values(p.montao).filter((o) => o.classe === classe).length < 2) return undefined;
  const dono = [...p.quadros.slice(0, -1).reverse().flatMap((q) => q.variaveis), ...p.globais].find((v) => v.nome !== 'isto' && v.valor.ref === isto!.ref)?.nome;
  return dono && `${dono}.${nome.slice(5)}`;
}
/** Uma função que não cabe perde o meio do corpo: o que ela guarda, ` (coluna = 0)`, diz qual delas é. */
export function corpoCurto(s: string, n: number): string {
  const guarda = / \([\p{L}_][\p{L}\d_]* = [^()]*\)$/u.exec(s)?.[0] ?? '';
  return s.length <= n || !guarda || guarda.length > n * 0.6 ? cortar(s, n) : `${s.slice(0, n - guarda.length - 1).trimEnd()}…${guarda}`;
}
/** Um pedaço de código em até três linhas de `n` letras, quebrado entre as palavras: só o que passa disso é cortado. */
export function emAteTres(s: string, n: number): string[] {
  const quebrar = (n: number) => {
    const linhas = [''];
    for (const x of s.split(' ')) {
      const u = linhas[linhas.length - 1];
      if (!u) linhas[linhas.length - 1] = x;
      else if (u.length + 1 + x.length <= n) linhas[linhas.length - 1] = `${u} ${x}`;
      else linhas.push(x);
    }
    return linhas;
  };
  let linhas = quebrar(n);
  if (linhas.length > 3) {
    const ficam = linhas.slice(0, 3).map((l) => cortar(l, n));
    ficam[2] = `${ficam[2].replace(/…$/, '').slice(0, n - 1)}…`;
    return ficam;
  }
  // a chave que fecha não fica sozinha embaixo: a linha de cima desce uma parte para junto dela
  for (let k = Math.max(...linhas.map((l) => l.length)) - 1; k > 0 && /^[\])};]+$/u.test(linhas[linhas.length - 1]); k--) {
    const outra = quebrar(k);
    if (outra.length > linhas.length || outra.some((l) => l.length > k)) break;
    linhas = outra;
  }
  return linhas.map((l) => cortar(l, n));
}
/** Um texto que não cabe perde o meio: o começo diz qual ele é, e o fim é onde ele cresce. */
export const pelasPontas = (s: string, n: number) => {
  const fim = Math.floor(n * 0.45);
  return s.length > n ? `${s.slice(0, n - fim - 1)}…${s.slice(-fim)}` : s;
};
/** As vagas das variáveis de uma função, na ordem, e a largura da caixa de cada variável. */
export interface VagasDasCaixas {
  vagas: { nomes: string[]; w: number }[];
  largura: Map<string, number>;
}
export const PASSO_DA_CAIXA = 122;
/** As caixas em linhas de até `maximo` de largura. */
export function emLinhas(cs: CaixaDeVariavel[], maximo: number): { linhas: CaixaDeVariavel[][]; w: number; h: number } {
  const linhas: CaixaDeVariavel[][] = [];
  let w = 0;
  let larga = 0;
  for (const c of cs) {
    if (!linhas.length || w + c.w > maximo) {
      linhas.push([]);
      w = 0;
    }
    linhas[linhas.length - 1].push(c);
    w += c.w + 26;
    larga = Math.max(larga, w - 26);
  }
  return { linhas, w: larga, h: linhas.length * PASSO_DA_CAIXA };
}
/** As larguras em que as caixas podem ser arrumadas: numa linha só ou em várias, ao lado de uma estrutura. */
export const LARGURAS = { pc: [1300, 900, 620, 340, 150], telefone: [1000, 700, 520, 340, 150] };
/** As caixas com o nome em cima, no espaço que as variáveis ocupam no trecho. */
export function blocoDeVariaveis(vs: CaixaDeVariavel[], maximo: number, lugar: { w: number; h: number }, escondidas = 0, fixas?: VagasDasCaixas): Bloco {
  const vaga = (c: CaixaDeVariavel) => fixas?.vagas.findIndex((v) => v.nomes.includes(c.nome) && v.w >= c.w - 1) ?? -1;
  // a que só ganhou caixa porque a estrutura dela saiu da cena pode ter a vaga de outra: aí elas ficam em fila
  const emVagas = !!fixas && vs.every((c) => vaga(c) >= 0) && new Set(vs.map(vaga)).size === vs.length;
  // com vagas, uma variável que nasce ou some não empurra as outras
  const { linhas, h } = emLinhas(emVagas ? fixas.vagas.map((v, i): CaixaDeVariavel => {
    const c = vs.find((x) => vaga(x) === i);
    return c ? { ...c, w: v.w } : { nome: '', texto: '', nulo: false, tam: 0, w: v.w };
  }) : vs, maximo);
  return {
    ...lugar,
    // a letra da caixa já é maior do que a de uma casa
    letra: Math.min(34, ...vs.flatMap((c) => (c.nulo || !c.tam ? [] : [c.tam]))) / 30,
    por(m, x, y) {
      linhas.forEach((l, i) => {
        let cx = x - l.reduce((s, c) => s + c.w + 26, -26) / 2;
        const cy = y - (emVagas ? lugar.h : h) / 2 + i * PASSO_DA_CAIXA + 42 + 36;
        for (const v of l) {
          if (!v.nome) {
            cx += v.w + 26;
            continue;
          }
          const c = { ...v, w: emVagas ? Math.max(fixas.largura.get(v.nome) || 0, vs.find((o) => o.nome === v.nome)!.w) : v.w };
          cx += (v.w - c.w) / 2;
          // três linhas pedem uma caixa mais alta, que cresce para baixo e deixa o nome livre
          const mais = (c.linhas?.length ?? 0) > 2 ? 12 : 0;
          m.set(`var:${c.nome}`, novo({ x: cx + c.w / 2, y: cy + mais / 2, w: c.w, h: 72 + mais, esp: c.nulo ? 0 : 26, oco: c.nulo ? 1 : 0, apagado: c.nulo ? 0.35 : c.espera ? 0.55 : 0, texto: c.texto, tam: c.nulo ? 24 : c.tam }));
          c.linhas?.forEach((l, n, ls) => m.set(`valor:corpo.${c.nome}:${n}`, novo({ forma: 'texto', x: cx + c.w / 2, y: cy + mais / 2 + (n - (ls.length - 1) / 2) * c.tam * 1.08, texto: l, tam: c.tam, apagado: c.espera ? 0.4 : 0, camada: 3 })));
          m.set(`nome:${c.nome}`, novo({ forma: 'texto', x: cx + c.w / 2, y: cy - 58, texto: cortar(c.rotulo ?? c.nome, Math.floor((c.w - 6) / 13.8)), tam: 23, apagado: c.espera ? 0.6 : 0.3 }));
          cx += c.w + (v.w - c.w) / 2 + 26;
        }
      });
      if (escondidas) nota(m, 'maisVariaveis', `mais ${escondidas} ${escondidas === 1 ? 'variável' : 'variáveis'}`, x, y + h / 2 + 8);
    },
  };
}

/** Os parâmetros de uma função anônima só existem na chamada dela: ficam num quadro à parte. */
export const nomesDaAnonima = (p: Passo) => {
  const q = p.quadros[p.quadros.length - 1];
  return new Set(q?.funcao === 'anônima' ? q.variaveis.slice(0, q.proprias).map((v) => v.nome) : []);
};
export function blocoDaAnonima(cs: CaixaDeVariavel[], maximo: number, nome: string): Bloco {
  const { w, h } = emLinhas(cs, maximo);
  const b = blocoDeVariaveis(cs, maximo, { w, h });
  const [W, H] = [Math.max(w + 56, larguraDe(nome.length, 20) + 40), h + 50];
  return {
    w: W,
    h: H,
    letra: Math.min(1, b.letra ?? 1),
    por(m, x, y) {
      m.set('quadro:anonima', novo({ forma: 'moldura', x, y: y + 12, w: W, h: H - 24, apagado: 0.45, camada: -2 }));
      m.set('quadro:nome', novo({ forma: 'texto', x, y: y - H / 2 + 12, texto: nome, tam: 20, mono: false, apagado: 0.35, tapa: 1, camada: -1 }));
      b.por(m, x, y + 16);
    },
  };
}

/** Uma lista que não cabe em `n` letras mostra o primeiro e os últimos: é no fim que o programa costuma pôr. */
export function semOMeio(itens: Valor[], p: Passo, n: number, conjunto: boolean): string {
  const [abre, fecha] = conjunto ? ['{', '}'] : ['[', ']'];
  const ts = itens.slice(0, 1).concat(itens.slice(1).slice(-12)).map((v) => (v.tipo === 'lógico' ? emCasa(v, p) : emTexto(v, p, 1)));
  const inteiro = `${abre}${ts.join(', ')}${fecha}`;
  if (ts.length === itens.length && inteiro.length <= n) return inteiro;
  for (let k = 1; k < ts.length; k++) {
    const t = `${abre}${ts[0]}, …, ${ts.slice(k + (k === 1 && ts.length === itens.length ? 1 : 0)).join(', ')}${fecha}`;
    if (t.length <= n && !t.includes('…, }') && !t.includes('…, ]')) return t;
  }
  return cortar(inteiro, n);
}
/** Uma coleção que não cabe grande vira uma tira de casas; o resto, o nome e os valores numa linha só. */
export interface Recolhida {
  id: number | string;
  nome: string;
  texto: string;
  /** As casas da tira, com o mesmo lugar do começo ao fim. `emPe`: uma embaixo da outra. `primeiro`: a primeira é a do começo, e o corte vem depois dela. */
  tira?: { casas: { chave: string; texto: string; par?: string; usado: number; apagado: number }[]; de: number; total: number; w: number; par: number; n: number; vazia: string; emPe?: boolean; primeiro?: boolean };
}
/** O alto de uma casa da tira, e o vão entre duas. */
const TIRA = 46;
const VAO_DA_TIRA = 5;
/** De uma casa até a de baixo, quando elas vão uma embaixo da outra. */
const PASSO_EM_PE = 33;
/** O que pode virar tira: vetor, tupla, conjunto e dicionário. */
export const viraTira = (d: Desenho, p: Passo) => !d.cena && d.forma !== 'matriz' && !!(p.montao[String(d.id)]?.itens || p.montao[String(d.id)]?.entradas);
/** Os itens que cabem inteiros, e a conta dos outros: um nome cortado no meio não diz qual é. */
export function osQueCabem(xs: string[], letras: number): string {
  const conta = (n: number) => (n < xs.length ? (n ? `, +${xs.length - n}` : `${xs.length} itens`) : '');
  let n = xs.length;
  while (n > 0 && xs.slice(0, n).join(', ').length + conta(n).length > letras) n--;
  return n || xs.length !== 1 ? xs.slice(0, n).join(', ') + conta(n) : cortar(xs[0], letras);
}
export function recolher(desenho: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean): Recolhida {
  const p = e.passo;
  const d = comPares(desenho, p, estreita);
  const o = p.montao[String(d.id)];
  const letras = estreita ? 30 : 38;
  const nome = d.rotulo ?? (d.deFora ? cortar(d.deFora, 18) : d.nomes[0] ? cortar(d.nomes[0], 18) : (d.titulo || d.forma).replace(/\s*#\d+$/, ''));
  if (viraTira(d, p)) {
    const xs = o.itens ?? o.entradas!.map((x) => x[1]);
    const so = !!o.entradas && t.soChaves.has(d.id);
    const escrita = escritaDe(p, t.pelaClasse.has(d.id));
    // poucos itens compridos, como os caminhos de uma fila, usam a largura que sobra
    const maisLetras = (quantos: number) => Math.max(16, Math.min(44, Math.floor(((estreita ? 780 : 1100) - larguraDe(nome.length + 1, 25)) / Math.max(1, quantos) / 13.2) - 3));
    const maior = Math.max(t.letras.get(d.id) || 1, ...(xs.length < 13 ? xs.map((v) => escrita(v).length) : []));
    // no telefone, dois itens inteiros dizem mais do que três cortados
    const emDois = estreita && !o.entradas && maior > maisLetras(3) && maior <= Math.max(22, maisLetras(2));
    const { w, cabe } = so ? tamanhoDaCasa(t.chaves.get(d.id) || 1, TIRA, 18, 640) : tamanhoDaCasa(emDois ? maior : Math.min(o.entradas ? 16 : maisLetras(Math.min(3, t.itens.get(d.id) ?? 9)), maior), TIRA, 18, 640);
    const par = o.entradas && !so ? Math.min(150, Math.max(TIRA, larguraDe(t.chaves.get(d.id) || 1, 22) + 16)) : 0;
    const maximo = Math.max(1, t.itens.get(d.id) ?? xs.length);
    const n = Math.min(maximo, Math.max(2, Math.floor(((estreita ? 780 : 1100) - larguraDe(nome.length + 1, 25)) / (w + par + VAO_DA_TIRA))));
    // sem nada que se saiba dela, o fim: é ali que o programa costuma pôr
    const [de, ate] = janela(t.alvos.has(d.id) ? d : { apontados: [{ nome: '', eixo: 0, valor: xs.length - 1 }] }, 0, xs.length, n, t, p);
    const usada = (k: number) => (d.daVez !== undefined ? k <= d.daVez : !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b));
    const primeiro = de > 0 && n > 1 && t.filas.has(d.id);
    const casas = xs.slice(de, ate).map((_, i) => (primeiro && !i ? 0 : de + i)).map((k) => ({ chave: chaveDaCasa(d, p, e.pecas, 0, k), texto: cortar(so ? emCasa(o.entradas![k][0], p) : escrita(xs[k]), cabe), par: o.entradas && !so ? cortar(emCasa(o.entradas[k][0], p), Math.floor((par - 12) / 13.2)) : undefined, usado: usada(k) ? 1 : 0, apagado: xs[k].texto === 'falso' && xs[k].tipo === 'lógico' ? 0.5 : 0 }));
    return { id: d.id, nome, texto: '', tira: { casas, de, total: xs.length, w, par, n, vazia: `vazio:${d.id}`, primeiro } };
  }
  // de uma tabela, cada linha dela vira uma casa: ainda se vê quantas são e o que há em cada uma
  if (d.forma === 'matriz' && !d.cena) {
    const linhas = d.grade!.map((l) => p.montao[String(l)]?.itens ?? []);
    const [maximo, colunas] = t.tabela.get(d.id) ?? [linhas.length, 1];
    const letrasDaLinha = Math.min(maximo < 4 ? 30 : estreita ? 24 : 30, colunas * (Math.min(12, t.letras.get(d.id) || 1) + 2));
    const w = Math.max(TIRA, larguraDe(letrasDaLinha, 24) + 12);
    const deitadas = Math.min(Math.max(1, maximo), Math.max(1, Math.floor(((estreita ? 780 : 1100) - larguraDe(nome.length + 1, 25)) / (w + VAO_DA_TIRA))));
    // de uma fila em que só cabe uma por linha, elas vão uma embaixo da outra: com uma só à vista não se vê quem sai agora e quem vem depois
    const emPe = deitadas < 2 && maximo > 1 && t.filas.has(d.id);
    const n = emPe ? Math.min(3, maximo) : deitadas;
    const [de, ate] = janela(d, 0, linhas.length, n, t, p);
    const primeiro = de > 0 && n > 1 && t.filas.has(d.id);
    const casas = linhas.map((xs, l) => ({ xs, l })).slice(de, ate).map((x, i) => (primeiro && !i ? { xs: linhas[0], l: 0 } : x)).map(({ xs, l }) => ({ chave: `linha:${d.id}:${l}`, texto: semOMeio(xs, p, letrasDaLinha, false), usado: d.marcas?.passadas.some(([k]) => k === l) ? 1 : 0, apagado: 0 }));
    return { id: d.id, nome, texto: '', tira: { casas, de, total: linhas.length, w, par: 0, n, vazia: `vazio:${d.id}`, emPe, primeiro } };
  }
  // a fila, a pilha e o heap também continuam com as casas
  const dela = casasDoDesenho(d);
  if (dela) {
    const [maximo, maior] = t.fileiras.get(d.id) ?? [dela.length, 1];
    const { w, cabe } = tamanhoDaCasa(Math.min(24, maior || 1), TIRA, 18, 640);
    const n = Math.max(1, Math.min(Math.max(1, maximo), Math.floor(((estreita ? 780 : 1100) - larguraDe(nome.length + 1, 25)) / (w + VAO_DA_TIRA))));
    const casas = dela.slice(0, n).map((q) => ({ chave: `cena:${d.id}:${q.chave}`, texto: cortar(q.texto ?? '', cabe), usado: 0, apagado: 0 }));
    return { id: d.id, nome, texto: '', tira: { casas, de: 0, total: dela.length, w, par: 0, n, vazia: `vazio:${d.id}` } };
  }
  const pecas = d.cena?.pecas.filter((q) => (q.tipo === 'circulo' || (q.tipo === 'caixa' && (!q.papel || q.papel === 'valor'))) && q.texto).map((q) => q.texto!) ?? [];
  const texto = d.cena && !o?.itens ? osQueCabem([...new Set(pecas)], letras) || 'sem itens' : o?.itens && o.tipo !== 'tupla' ? semOMeio(o.itens, p, letras, o.tipo === 'conjunto') : o ? emTexto({ ref: d.id }, p) : '';
  return { id: d.id, nome, texto: cortar(texto, letras) };
}
/** Quantas ficam à vista recolhidas; das outras fica a conta. */
const RECOLHIDAS = 10;
export function blocoDeRecolhidas(rs: Recolhida[], maximo: number, tam: number): Bloco {
  const linhas: { rs: { r: Recolhida; x: number }[]; h: number }[] = [];
  let x = 0;
  let larga = 0;
  const larguraDaTira = (t: NonNullable<Recolhida['tira']>) => (t.emPe ? 1 : t.n) * (t.w + t.par + VAO_DA_TIRA) - VAO_DA_TIRA + (t.n < t.total ? 82 : 0);
  // o lugar de cada uma é sempre o mesmo, com muitos ou poucos itens
  for (const r of rs.slice(0, RECOLHIDAS)) {
    const w = larguraDe(r.nome.length + (r.tira ? 2 : 1), tam) + (r.tira ? larguraDaTira(r.tira) : larguraDe(r.texto.length, tam));
    if (!linhas.length || x + w > maximo) {
      linhas.push({ rs: [], h: 42 });
      x = 0;
    }
    const l = linhas[linhas.length - 1];
    l.rs.push({ r, x });
    if (r.tira) l.h = Math.max(l.h, r.tira.emPe ? r.tira.n * PASSO_EM_PE + 9 : TIRA + 14);
    x += w + 48;
    larga = Math.max(larga, x - 48);
  }
  const H = linhas.reduce((s, l) => s + l.h, 0) + (rs.length > RECOLHIDAS ? 34 : 0) + 12;
  return {
    w: larga,
    h: H,
    letra: tam < 28 ? tam / 30 : 0.8,
    por(m, cx, cy) {
      let topo = cy - H / 2;
      for (const l of linhas) {
        const y = topo + l.h / 2;
        topo += l.h;
        for (const { r, x } of l.rs) {
          const x0 = cx - larga / 2 + x;
          m.set(`recolhida:${r.id}:nome`, novo({ forma: 'texto', x: x0, y: r.tira?.emPe ? y - ((r.tira.n - 1) * PASSO_EM_PE) / 2 : y, anc: 'e', texto: r.nome, tam: r.tira ? Math.min(tam, 26) : tam, peso: 600, apagado: 0.2 }));
          let x1 = x0 + larguraDe(r.nome.length + (r.tira ? 2 : 1), tam);
          if (!r.tira) {
            m.set(`recolhida:${r.id}`, novo({ forma: 'texto', x: x1, y, anc: 'e', texto: r.texto, tam, apagado: 0.45 }));
            continue;
          }
          const t = r.tira;
          const conta = (qual: string, quantas: number, x: number, y: number, anc: 'e' | 'd') => quantas > 0 && m.set(`recolhida:${r.id}:${qual}`, novo({ forma: 'texto', x, y, anc, texto: `+${quantas}`, tam: 21, apagado: 0.4 }));
          if (t.emPe) {
            const alto = PASSO_EM_PE;
            const y0 = y - ((t.n - 1) * alto) / 2;
            t.casas.forEach((c, i) => m.set(c.chave, novo({ x: x1 + t.w / 2, y: y0 + i * alto, w: t.w, h: alto - 4, esp: 12, texto: c.texto, tam: 24, usado: c.usado, apagado: c.apagado, entra: [0, 30], sai: [0, -30] })));
            if (!t.casas.length) m.set(t.vazia, novo({ x: x1 + t.w / 2, y: y0, w: t.w, h: alto - 4, oco: 1, apagado: 0.4 }));
            // quantas ficaram de fora, do lado de onde elas faltam
            conta('antes', t.de, x1 + t.w + 10, y0 + (t.primeiro ? alto / 2 : 0), 'e');
            conta('depois', t.total - t.de - t.casas.length, x1 + t.w + 10, y0 + (t.n - 1) * alto, 'e');
            continue;
          }
          // quantas ficaram de fora de cada lado
          if (!t.primeiro) conta('antes', t.de, x1 + 24, y, 'd');
          if (t.n < t.total && !t.primeiro) x1 += 30;
          for (const [i, c] of t.casas.entries()) {
            if (t.primeiro && i === 1) {
              conta('antes', t.de, x1 + 15, y, 'e');
              x1 += 46;
            }
            if (c.par !== undefined) m.set(`chave:${c.chave}`, novo({ x: x1 + t.par / 2, y, w: t.par - 3, h: TIRA, esp: 12, texto: c.par, tam: 22, apagado: 0.3 }));
            m.set(c.chave, novo({ x: x1 + t.par + t.w / 2, y, w: t.w, h: TIRA, esp: 16, texto: c.texto, tam: 24, usado: c.usado, apagado: c.apagado, entra: [30, 0], sai: [-30, 0] }));
            x1 += t.w + t.par + VAO_DA_TIRA;
          }
          if (!t.casas.length) m.set(t.vazia, novo({ x: x1 + t.w / 2, y, w: t.w, h: TIRA, oco: 1, apagado: 0.4 }));
          conta('depois', t.total - t.de - t.casas.length, x1 + 4, y, 'e');
        }
      }
      if (rs.length > RECOLHIDAS) nota(m, 'maisRecolhidas', `mais ${rs.length - RECOLHIDAS} estruturas`, cx, cy + H / 2 - 20);
    },
  };
}
