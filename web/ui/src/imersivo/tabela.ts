// Dicionário e tabela: os pares e as linhas de casas.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { fileiras, novo, type Atores } from './arranjo';
import type { Desenho, Passo } from './rastro';
import { chaoDe, letraDoMapa } from './casas';
import { emCasa, naChave } from './nome';
import type { Bloco } from './planta';
import { CASA, type EmLetras, escritaDe, FORA, foraDoTrecho, janela, larguraDe, linhasComNome, naMetade, noBloco, nota, num, sozinho, tamanhoDaCasa, type Tamanhos, titulo, VAO } from './medidas';

/** Dicionário: a chave e o valor, um par ao lado do outro. */
export function blocosDePares(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean): Bloco[] {
  const p = e.passo;
  const escrita = escritaDe(p, t.pelaClasse.has(d.id));
  const xs = p.montao[String(d.id)]?.entradas || [];
  const maximo = naMetade(t, d.id, p)?.itens || t.itens.get(d.id) || xs.length;
  const [wc, wv] = [tamanhoDaCasa(t.chaves.get(d.id) || 1), tamanhoDaCasa(t.letras.get(d.id) || 1, CASA, 30, t.comColecao.has(d.id) ? 560 : undefined)];
  // a grossura da casa do valor cobriria o fim de uma chave de vários valores
  const vao = t.parDePares.has(d.id) ? 20 : t.chaveComposta.has(d.id) ? 14 : 5;
  const so = t.soChaves.has(d.id);
  const w = so ? wc.w : wc.w + vao + wv.w;
  const cabem = Math.min(Math.max(1, maximo), estreita ? 20 : 30);
  const [de, ate] = janela(d, 0, xs.length, cabem, t, p);
  return [1, 2, 3, 4].filter((c) => c === 1 || Math.ceil(cabem / c) > 1).map((colunas) => {
    const linhas = Math.ceil(cabem / colunas);
    const [passoX, passoY, h] = [w + 40, 70, 62];
    const W = colunas * passoX - 40;
    const H = 44 + linhas * passoY + (maximo > cabem ? 34 : 0);
    return {
      id: `${colunas}`,
      w: Math.max(W, larguraDe(t.titulo.get(d.id) ?? 0, 25), 180),
      h: H,
      letra: (Math.min(wc.tam - 1, so ? 99 : wv.tam) - 1) / 30,
      por(m, x, y) {
        titulo(m, d, x - W / 2, y - H / 2 + 12, 'e', W);
        for (let k = de; k < ate; k++) {
          const x0 = x - W / 2 + Math.floor((k - de) / linhas) * passoX;
          const cy = y - H / 2 + 44 + h / 2 + ((k - de) % linhas) * passoY;
          const chave = chaveDaCasa(d, p, e.pecas, 0, k);
          if (so) {
            m.set(chave, novo({ x: x0 + wc.w / 2, y: cy, w: wc.w, h, esp: 26, texto: cortar(naChave(xs[k][0], p), wc.cabe), tam: wc.tam - 1, entra: [-60, 0] }));
            continue;
          }
          // uma chave de vários valores é o que se procura na tabela: ela se lê tão bem quanto a resposta
          const composta = xs[k][0].ref !== undefined && xs[k][0].ref !== null;
          m.set(`chave:${chave}`, novo({ x: x0 + wc.w / 2, y: cy, w: wc.w, h, esp: 20, texto: cortar(naChave(xs[k][0], p), wc.cabe), tam: composta ? Math.max(wc.tam - 2, Math.min(wv.tam - 1, (wc.w - 12) / (0.6 * (t.chaves.get(d.id) || 1)))) : wc.tam - 2, apagado: d.daVez === undefined || k > d.daVez ? (composta ? 0.08 : 0.3) : 0, uso: k === d.daVez ? 1 : 0, usado: d.daVez !== undefined && k < d.daVez ? 1 : 0, entra: [-60, 0] }));
          m.set(chave, novo({ x: x0 + wc.w + vao + wv.w / 2, y: cy, w: wv.w, h, esp: 26, texto: cortar(escrita(xs[k][1]), wv.cabe), tam: wv.tam - 1, entra: [60, 0] }));
        }
        if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: x - W / 2 + w / 2, y: y - H / 2 + 44 + h / 2, w, h, oco: 1, apagado: 0.4 }));
        if (ate - de < xs.length) nota(m, `faixa:${d.id}`, `${num(de + 1)} a ${num(ate)} de ${num(xs.length)} chaves`, x, y + H / 2 - 12);
      },
    };
  });
}

/** As palavras que dão nome às linhas e às colunas de uma tabela. */
export type Lados = [EmLetras | null, EmLetras | null];
/** `a[i - 1]` comparado com `b[j - 1]` para preencher `m[i][j]`: as letras de `a` são as linhas de `m`, e as de `b`, as colunas. */
export function ladosDe(d: Desenho, p: Passo, t: Tamanhos, letras: EmLetras[]): Lados {
  const eixos = t.eixos.get(d.id);
  if (!eixos || !d.grade) return [null, null];
  const tamanhos = [d.grade.length, Math.max(0, ...d.grade.map((l) => p.montao[String(l)]?.itens?.length ?? 0))];
  const [l, c] = [0, 1].map((eixo) => letras.find((x) => {
    const sobra = tamanhos[eixo] - x.total;
    return x.letras.length === x.total && tamanhos[eixo] > 1 && (sobra === 0 || sobra === 1) && p.usos?.[x.nome]?.some((i) => eixos[eixo].has(i) && !eixos[1 - eixo].has(i));
  }) ?? null);
  return l && c && l.nome === c.nome ? [null, null] : [l, c];
}

/**
 * Uma lista de listas com casas largas, na tela em pé: cada lista desce como uma coluna, com o nome
 * dela em cima. Deitada, a mais comprida delas deixaria a letra de todas miúda.
 */
function emColunas(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos): Bloco | null {
  const p = e.passo;
  const listas = (d.grade ?? []).map((l) => p.montao[String(l)]?.itens || []);
  const [maisListas, maisItens] = naMetade(t, d.id, p)?.tabela ?? t.tabela.get(d.id) ?? [listas.length, 1];
  const { w, cabe, tam } = tamanhoDaCasa(t.letras.get(d.id) || 1, 64, 30, d.fichas ? 384 : undefined);
  const deitada = maisItens * (w + VAO);
  // uma grade, mesmo enquanto as linhas dela são montadas, tem linha e coluna no lugar: só o que é de cada chave muda de lado
  if (!d.chavesDasLinhas || maisListas < 2 || maisListas > 5 || maisItens > 9 || maisItens <= maisListas || listas.length > maisListas || deitada < 900) return null;
  const alto = 60;
  const chaves = d.chavesDasLinhas ?? linhasComNome(d);
  const cabem = Math.max(3, Math.floor(w / 15));
  const [passoX, passoY] = [w + VAO + 8, alto + VAO];
  const is = (d.apontados ?? []).filter((a) => a.eixo === 0 && a.valor >= 0 && a.valor < listas.length);
  const js = (d.apontados ?? []).filter((a) => a.eixo === 1 && a.valor >= 0 && a.valor < maisItens);
  // o lugar dos nomes é o mesmo do começo ao fim: três em cima de cada lista e, à esquerda, o de quem anda dentro delas
  const margem = 40 + (t.nomes.get(d.id) ? 70 : 0);
  const cabeca = 44 + 34 + (t.linha.get(d.id) ? 90 : 0);
  const [W, H] = [Math.max(margem + maisListas * passoX - VAO - 8, larguraDe(t.titulo.get(d.id) ?? 0, 25)), cabeca + maisItens * passoY];
  return {
    id: 'colunas',
    w: W,
    h: H,
    letra: (tam - 2) / 30,
    perde: 0.1,
    nomes: new Set([...is, ...js].filter((a) => !a.campo).map((a) => a.nome)),
    por(m: Atores, x: number, y: number) {
      titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
      const [x0, y0] = [x - W / 2 + margem + w / 2, y - H / 2 + cabeca + alto / 2];
      const usada = (l: number, c: number) => !!d.marcas?.passadas.some((q) => q[0] === l && c >= q[1] && c <= q[2]);
      const f = fileiras(is.map((a) => ({ nome: a.nome, x: a.valor * passoX })), 26);
      listas.forEach((xs, l) => {
        const cx = x0 + l * passoX;
        const aqui = is.some((a) => a.valor === l);
        m.set(`num:${d.id}:0:${l}`, novo({ forma: 'texto', x: cx, y: y0 - alto / 2 - 22, texto: chaves ? cortar(chaves[l] ?? '', cabem) : String(l), tam: aqui || chaves ? 25 : 20, apagado: aqui ? 0 : chaves ? 0.25 : 0.6 }));
        xs.forEach((v, c) => m.set(`casa:${d.id}:${l}:${c}`, novo({ x: cx, y: y0 + c * passoY, w, h: alto, esp: 24, texto: cortar(emCasa(v, p), cabe), tam: tam - 2, usado: usada(l, c) ? 1 : 0 })));
        if (!xs.length) m.set(`vazia:${d.id}:${l}`, novo({ x: cx, y: y0, w, h: alto - 8, oco: 1, apagado: 0.45 }));
      });
      is.forEach((a, i) => m.set(`indice:${d.id}:0:${a.nome}`, novo({ forma: 'texto', x: noBloco(x0 + a.valor * passoX, a.nome, x, W), y: y0 - alto / 2 - 52 - f[i] * 30, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
      for (let c = 0; c < maisItens && listas.some((xs) => c < xs.length); c++) m.set(`num:${d.id}:1:${c}`, novo({ forma: 'texto', x: x0 - w / 2 - 18, y: y0 + c * passoY, texto: String(c), tam: 20, apagado: js.some((a) => a.valor === c) ? 0 : 0.6 }));
      js.forEach((a, i) => m.set(`indice:${d.id}:1:${a.nome}`, novo({ forma: 'texto', x: x0 - w / 2 - 36, y: y0 + a.valor * passoY + 26 * js.slice(0, i).filter((b) => b.valor === a.valor).length, anc: 'd', texto: a.nome, tam: 26, peso: 700, camada: 3 })));
    },
  };
}

/** O lado da casa de um mapa pequeno, no telefone. */
const CASA_DO_MAPA = 80;
/** Uma tabela dentro de uma cena com outras estruturas. */
export function blocosDeTabela(d: Desenho, e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean, [daLinha, daColuna]: Lados = [null, null]): Bloco[] {
  const p = e.passo;
  const linhasDela = (d.grade ?? []).map((l) => p.montao[String(l)]?.itens || []);
  const colunas = Math.max(1, ...linhasDela.map((l) => l.length));
  // o lugar é o da maior que ela fica: as outras estruturas não andam enquanto ela cresce
  const [maisLinhas, maisColunas] = naMetade(t, d.id, p)?.tabela ?? t.tabela.get(d.id) ?? [linhasDela.length, colunas];
  const LADO = 50;
  // uma lista de listas mais alta do que a tela segue ao lado, como as colunas de um jornal
  const emPe = estreita && t.desiguais.has(d.id) && !daLinha && !daColuna ? emColunas(d, e, t) : null;
  const quebras = t.desiguais.has(d.id) && !daLinha && !daColuna ? [2, 3, 4].filter((k) => maisLinhas / k >= 3 && maisLinhas > 6) : [];
  // no telefone, uma grade pequena de uma letra por casa é um mapa: o que se procura nela é a casa, e o que conta é o tamanho dela, não só o da letra
  const mapa = estreita && t.mapas.has(d.id) && !quebras.length && (t.letras.get(d.id) ?? 9) < 2 && maisLinhas > 2 && maisColunas > 2 && maisLinhas <= 8 && maisColunas <= 8;
  return [...[1, ...quebras].flatMap((partes) => (mapa ? ['larga', '', 'junta'] : ['', 'junta']).map((casas): Bloco => {
    const [junta, larga] = [casas === 'junta', casas === 'larga'];
    // muitas colunas ou linhas: casas menores, com a mesma letra
    const { w, cabe, tam } = larga ? { w: CASA_DO_MAPA, cabe: 1, tam: 44 } : tamanhoDaCasa(t.letras.get(d.id) || 1, junta ? 46 : 64, junta ? 14 : 30, d.fichas ? 384 : undefined);
    const alto = larga ? CASA_DO_MAPA : junta ? 48 : 64;
    // por poucas linhas ou colunas a mais, a tabela inteira um pouco menor vale mais do que uma parte dela
    const comFolga = (tudo: number, cabem: number, folga: number) => (tudo <= Math.ceil(cabem * folga) ? Math.max(tudo, cabem) : cabem);
    const cabemL = comFolga(maisLinhas, (estreita ? 16 : 14) * partes, 1.18);
    const cabemC = comFolga(maisColunas, Math.max(3, Math.floor((estreita ? 860 : 1500) / (w + VAO))), 1.36);
    const [l0, l1] = janela(d, 0, linhasDela.length, cabemL, t, p);
    const [c0, c1] = janela(d, 1, colunas, cabemC, t, p);
    const [passoX, passoY] = [w + VAO, alto + VAO];
    // a chave de cada linha, quando a tabela vem de um dicionário, e a de cada coluna
    const chaves = d.chavesDasLinhas ?? linhasComNome(d);
    const naColuna = Math.max(4, Math.floor(w / 12.4));
    // o nome da coluna só vale inteiro: cortado, o número dela diz mais
    const deColuna = d.chavesDasColunas ?? (d.nomesDasColunas?.every((n) => n.length <= naColuna) ? d.nomesDasColunas : undefined);
    const nomeDaLinha = (l: number) => (chaves ? cortar(chaves[l] ?? '', 16) : String(l));
    const nomeDaColuna = (c: number) => (deColuna ? cortar(deColuna[c] ?? '', naColuna) : String(c));
    const daChave = chaves ? Math.max(0, larguraDe(Math.max(2, Math.min(16, t.chaves.get(d.id) ?? 2)), 25) - 8) : 0;
    // o nome do índice da linha fica à esquerda do número dela
    const margem = daChave + 54 + larguraDe(Math.max(2, (larga ? t.linhaSo : t.linha).get(d.id) ?? 0), 26) + (daLinha ? LADO : 0);
    // dois nomes na mesma coluna ficam um em cima do outro
    const cabeca = 44 + 76 + Math.max(0, (t.nomes.get(d.id) ?? 1) - 1) * 30 + (daColuna ? LADO : 0);
    const porParte = Math.ceil(Math.min(cabemL, maisLinhas) / partes);
    const inteira = Math.min(cabemC, maisColunas) * passoX + margem;
    /** O canto da parte em que a linha `l` está, e a posição dela ali. */
    const lugarDa = (l: number): [number, number] => [Math.floor((l - l0) / porParte) * (inteira + 24), (l - l0) % porParte];
    const parte = l1 - l0 < linhasDela.length || c1 - c0 < colunas;
    const largura = inteira * partes + 24 * (partes - 1);
    // dois nomes compridos em cima de uma tabela estreita vêm um embaixo do outro
    const letras = t.titulo.get(d.id) ?? 0;
    const emDois = larguraDe(letras, 25) > largura - margem + 60;
    const [W, H] = [Math.max(largura, margem + larguraDe(emDois ? letras / 2 + 3 : letras, 25) - 60), cabeca + porParte * passoY + (cabemL < maisLinhas || cabemC < maisColunas ? 34 : 0) + (daLinha ? 30 : 0)];
    const [is, js] = [0, 1].map((eixo) => (d.apontados ?? []).filter((a) => a.eixo === eixo && a.valor >= (eixo ? c0 : l0) && a.valor < (eixo ? c1 : l1)));
    return {
      id: `${partes}${larga ? 'g' : junta ? 'j' : ''}`,
      w: W,
      h: H,
      letra: larga ? 0.93 : (tam - 2) / 30,
      ...(mapa ? { casa: (0.93 * w) / 72 } : {}),
      // com as casas juntas, os nomes das colunas não cabem
      perde: (junta ? 0.06 : 0) + (partes - 1) * 0.02 + (junta && !deColuna && d.nomesDasColunas?.every((n) => n.length < 6) ? 0.3 : 0),
      nomes: new Set([...[...is, ...js].filter((a) => !a.campo).map((a) => a.nome), ...[daLinha, daColuna].flatMap((x) => (x ? [x.nome] : []))]),
      por(m, x, y) {
        titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
        const nome = m.get(`bloco:${d.id}`)!;
        const corte = nome.texto.indexOf(' e ');
        if (emDois && corte > 0) {
          m.set(`titulo2:${d.id}`, novo({ ...nome, y: nome.y + 27, texto: nome.texto.slice(corte + 3) }));
          nome.texto = nome.texto.slice(0, corte + 2);
        }
        const primeira = x - W / 2 + margem + w / 2;
        const y0 = y - H / 2 + cabeca + alto / 2;
        const emCima = y0 - alto / 2 - 26 - (daColuna ? LADO : 0);
        const chao = chaoDe(d, p);
        const usada = (l: number, c: number) => !!d.marcas?.passadas.some((t) => t[0] === l && c >= t[1] && c <= t[2]);
        const ocupada = (l: number, c: number) => !!d.ocupadas?.some(([i, j]) => i === l && j === c);
        for (let l = l0; l < l1; l++) {
          const [anda, posicao] = lugarDa(l);
          const x0 = primeira + anda;
          const doLado = x0 - w / 2 - 26 - (daLinha ? LADO : 0);
          const cy = y0 + posicao * passoY;
          const deles = is.filter((a) => a.valor === l);
          const aqui = deles.length > 0;
          m.set(`num:${d.id}:0:${l}`, novo({ forma: 'texto', x: chaves ? doLado + 13 : doLado, y: cy, texto: nomeDaLinha(l), tam: aqui || chaves ? 25 : 20, apagado: aqui ? 0 : chaves ? 0.25 : 0.6, ...(chaves ? { anc: 'd' as const } : {}) }));
          let ox = doLado - 20 - daChave;
          // com um espaço só entre eles, `l + desce` e `desce` se leriam como uma conta
          deles.forEach((a, i) => {
            const texto = i && !larga ? `${a.nome},` : a.nome;
            m.set(`indice:${d.id}:0:${a.nome}`, novo({ forma: 'texto', x: ox, y: larga ? cy + (i - (deles.length - 1) / 2) * 27 : cy, anc: 'd', texto, tam: 26, peso: 700, camada: 3 }));
            if (!larga) ox -= larguraDe(texto.length + 1, 26);
          });
          for (let c = c0; c < Math.min(c1, linhasDela[l].length); c++) {
            const fora = foraDoTrecho(d.trecho, l, is) || foraDoTrecho(d.trechoColunas, c, js);
            const texto = chao ? letraDoMapa(linhasDela[l][c]).trim() : emCasa(linhasDela[l][c], p);
            m.set(`casa:${d.id}:${l}:${c}`, novo({ x: x0 + (c - c0) * passoX, y: cy, w, h: alto, ...(chao?.has(letraDoMapa(linhasDela[l][c])) && !ocupada(l, c) ? { esp: 0, raso: 1 } : { esp: 24 }), texto: texto === '␣' ? '' : cortar(texto, cabe), tam: tam - 2, apagado: fora ? FORA : texto === '␣' || (linhasDela[l][c].texto === 'falso' && linhasDela[l][c].tipo === 'lógico') ? 0.5 : 0, usado: (usada(l, c) || ocupada(l, c)) && !fora ? 1 : 0, ...(d.porCima?.some(([x, z]) => x === l && z === c) ? { oco: 1 } : {}), z: ocupada(l, c) || (aqui && js.some((a) => a.valor === c)) ? -12 : 0 }));
          }
          // uma linha sem nenhuma casa ainda é uma linha
          if (!linhasDela[l].length) m.set(`vazia:${d.id}:${l}`, novo({ x: x0, y: cy, w, h: alto - 8, oco: 1, apagado: 0.45 }));
        }
        const f = fileiras(js.map((a) => ({ nome: a.nome, x: a.valor * passoX })), 26);
        // o nome da coluna fica em cima da parte em que a linha dela está
        const [dela, emUso] = is.length ? [lugarDa(is[0].valor)[0], Math.floor((is[0].valor - l0) / porParte)] : [0, 0];
        const x0 = primeira + dela;
        for (let q = 0; q < Math.ceil((l1 - l0) / porParte); q++)
          for (let c = c0; c < c1; c++) if (q !== emUso) m.set(`num:${d.id}:1:${c}:${q}`, novo({ forma: 'texto', x: primeira + q * (inteira + 24) + (c - c0) * passoX, y: emCima, texto: nomeDaColuna(c), tam: 20, apagado: 0.6 }));
        for (let c = c0; c < c1 && linhasDela.length; c++) {
          const aqui = js.some((a) => a.valor === c);
          m.set(`num:${d.id}:1:${c}`, novo({ forma: 'texto', x: x0 + (c - c0) * passoX, y: emCima, texto: nomeDaColuna(c), tam: aqui ? 25 : 20, apagado: aqui ? 0 : deColuna ? 0.25 : 0.6 }));
          js.forEach((a, i) => a.valor === c && m.set(`indice:${d.id}:1:${a.nome}`, novo({ forma: 'texto', x: sozinho(js, f, a) ? noBloco(x0 + (c - c0) * passoX, a.nome, x, W) : x0 + (c - c0) * passoX, y: emCima - 32 - f[i] * 30, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
        }
        if (!linhasDela.length) m.set(`vazio:${d.id}`, novo({ x: primeira, y: y0, w, h: alto, oco: 1, apagado: 0.4 }));
        for (const [eixo, q] of [daLinha, daColuna].entries()) {
          if (!q) continue;
          const letras = q.letras;
          const folga = (eixo ? colunas : linhasDela.length) - letras.length;
          const dito = d.nomes.map((n) => p.casam?.[`${n.split('.').pop()}/${q.nome}/${eixo}`]).find((x) => x === 0 || x === 1);
          const sobra = folga === 1 ? (dito ?? 1) : folga;
          const [de, ate, aqui] = eixo ? [c0, c1, js] : [l0, l1, is];
          letras.forEach((l, k) => {
            const n = k + sobra;
            if (n < de || n >= ate) return;
            const [lx, ly] = eixo ? [x0 + (n - c0) * passoX, y0 - alto / 2 - 30] : [x0 - w / 2 - 30, y0 + (n - l0) * passoY];
            m.set(`letra:${q.nome}:${k}`, novo({ x: lx, y: ly, w: 42, h: 42, esp: 12, texto: l === ' ' ? '␣' : l, tam: 28, peso: 600, apagado: aqui.some((a) => a.valor === n) ? 0 : 0.25 }));
          });
          m.set(`nome:${q.nome}`, novo({ forma: 'texto', ...(eixo ? { x: x0 - w / 2 - 12, y: y0 - alto / 2 - 30, anc: 'd' as const } : { x: x0 - w / 2 - 8, y: y0 + (l1 - l0 - 0.5) * passoY + 10, anc: 'd' as const }), texto: q.nome, tam: 22, apagado: 0.3 }));
        }
        if (parte) nota(m, `faixa:${d.id}`, `linhas ${l0} a ${l1 - 1} de ${num(linhasDela.length)}, colunas ${c0} a ${c1 - 1} de ${num(colunas)}`, x, y + H / 2 - 12);
      },
    };
  })), ...(emPe ? [emPe] : [])];
}
