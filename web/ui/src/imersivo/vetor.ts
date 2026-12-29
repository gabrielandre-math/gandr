// Vetor, tupla, conjunto e o texto lido letra por letra: casas em linha.
import { chaveDaCasa, cortar, type Estado } from './acontecimentos';
import { novo } from './arranjo';
import type { Apontado, Desenho, Valor } from './rastro';
import type { Bloco } from './planta';
import { cabeNoVetor, CASA, casasAVista, CURTO, divisoes, type EmLetras, emLinhasEColunas, emQueCasa, escritaDe, fileirasEm, FORA, foraDoTrecho, janela, larguraDe, LETRA, linhaEColuna, medidaDaCasa, naMetade, noBloco, nota, num, tamanhoDaCasa, type Tamanhos, textoDoTitulo, titulo, VAO, SOBRA, sozinho } from './medidas';

/** Do fim de uma fila ao começo dela, por cima: o programa dá a volta ali. */
const voltaDaFila = (x0: number, x1: number, yDe: number, yAte: number, topo: number) =>
  novo({ forma: 'aresta', pontos: [[x1, yDe], [x1 + 16, yDe], [x1 + 16, topo], [x0 - 18, topo], [x0 - 18, yAte], [x0 - 3, yAte]], x: x1, y: yDe, w: 2.6, seta: 1, apagado: 0.5, camada: -1 });

/**
 * Um vetor curto quebrado em duas linhas parece uma matriz: ele fica numa linha
 * só enquanto a letra continuar de um tamanho que se lê.
 */
const cabeNumaLinha = (n: number, w: number, estreita: boolean) => (n <= 8 && w <= (estreita ? 1180 : 3000)) || (n <= CURTO[estreita ? 'telefone' : 'pc'] && w <= (estreita ? 860 : 1700));
/** Vetores paralelos com mais posições do que isto não ficam em pé. */
export const EM_COLUNAS = 12;
/** A altura de uma casa quando falta lugar. */
const BAIXA = 50;

/** A letra com que os nomes de índices vizinhos cabem um do lado do outro, até `tam`. 0 quando ela não se leria. */
function ladoALado(indices: Apontado[], passo: number, tam: number): number {
  const xs = [...indices].sort((a, b) => a.valor - b.valor);
  const cabe = Math.min(tam, ...xs.slice(1).map((b, i) => ((b.valor - xs[i].valor) * passo - 17) / ((b.nome.length + xs[i].nome.length) * 0.3)));
  return cabe < 17 ? 0 : cabe;
}

/**
 * Vetor, tupla e conjunto: casas em linha, com a posição embaixo. Vetores
 * paralelos, lidos com o mesmo índice, ficam um embaixo do outro com as mesmas
 * colunas, e a posição aparece uma vez só.
 */
export function blocosDeCasas(ds: Desenho[], e: Pick<Estado, 'passo' | 'pecas'>, t: Tamanhos, estreita: boolean, emPe = false, grupo = ds.map((d) => d.id)): Bloco[] {
  const p = e.passo;
  const vs = ds.map((d) => p.montao[String(d.id)]?.itens || []);
  const escritas = ds.map((d) => escritaDe(p, t.pelaClasse.has(d.id)));
  const tamanho = Math.max(...vs.map((xs) => xs.length));
  const maximo = Math.max(1, ...ds.map((d, i) => (ds.length < 2 && grupo.length < 2 && naMetade(t, d.id, p)?.itens) || t.itens.get(d.id) || vs[i].length));
  const { w: larga, cabe: cabeNaLarga, tam: tamDaLarga } = ds.map((d) => medidaDaCasa(t, d.id, estreita)).reduce((a, b) => (b.w > a.w ? b : a));
  /** A casa baixa: quase a mesma letra em pouco mais da metade da altura. */
  const baixa = ds.map((d) => tamanhoDaCasa(t.letras.get(d.id) || 1, 48, 18)).reduce((a, b) => (b.w > a.w ? b : a));
  const comPosicao = ds[0].forma !== 'conjunto';
  const cabem = Math.min(maximo, casasAVista(estreita, larga, maximo));
  const quem = ds.find((d) => d.marcas?.escritas.length || d.marcas?.lidas.length) ?? ds.find((d) => d.apontados?.length) ?? ds[0];
  const [de, ate] = janela(quem, 0, tamanho, cabem, t, p);
  const nomes = comPosicao ? Math.max(...ds.map((d) => t.nomes.get(d.id) || 0)) : 0;
  const indices: Apontado[] = [];
  if (comPosicao) for (const d of ds) for (const a of d.apontados || []) if (cabeNoVetor(a, tamanho) && (a.valor >= de || !de) && (a.valor < ate || ate === tamanho) && !indices.some((i) => i.nome === a.nome)) indices.push(a);
  const escritos = new Set(indices.filter((a) => !a.campo).map((a) => a.nome));
  // o lugar de um índice que passa do começo ou do fim
  const [antes, depois] = [t.antes, t.depois].map((q) => comPosicao && ds.some((d) => q.has(d.id)));
  const junto = ds.length > 1;
  const altoDaLarga = junto ? 64 : CASA;
  const letrasDoTitulo = Math.max(...ds.map((d) => t.titulo.get(d.id) ?? 0));
  const pequeno = maximo <= CURTO[estreita ? 'telefone' : 'pc'];
  /** O nome de cada vetor do lado dele, ou em cima. */
  const forma = (naLinha: number, linhas: number, doLado: boolean, fina = false): Bloco => {
    const { w, cabe } = fina ? baixa : { w: larga, cabe: cabeNaLarga };
    const tam = fina ? baixa.tam - 3 : tamDaLarga;
    const alto = fina ? BAIXA : altoDaLarga;
    // o número da posição e o nome do índice, embaixo da casa
    const [doNumero, doNome] = fina ? [17, 43] : [24, 54];
    const margem = doLado ? larguraDe(letrasDoTitulo, 25) + 34 : 0;
    const casas = Math.min(cabem, naLinha) * (w + VAO) - VAO;
    const circular = !cortada && maximo > 1 && ds.some((d) => d.circular);
    const [fa, fd] = [antes, depois].map((q) => (q ? Math.min(w + VAO, 60) : circular ? 22 : 0));
    // de uma casa até a do vetor de baixo, e de uma linha até a outra
    const passo = alto + (doLado ? VAO : fina ? 40 : 48);
    const passoY = (ds.length - 1) * passo + alto + (comPosicao ? (fina ? 32 : 46) : VAO) + nomes * (fina ? 29 : 32);
    const W = Math.max(casas + margem, doLado ? 0 : larguraDe(letrasDoTitulo, 25), 180) + fa + fd;
    const topoDoTitulo = doLado ? (fina ? 14 : 0) : fina ? 36 : 44;
    const H = topoDoTitulo + linhas * passoY + (linhas - 1) * (doLado ? 12 : junto ? 40 : 0) + (cortada ? 34 : 0);
    return {
      id: `${linhas}${doLado ? 'l' : ''}${fina ? 'f' : ''}`,
      w: W,
      h: H,
      letra: tam / 30,
      // nomes compridos: quebrar em duas linhas custa menos do que encolher a letra
      perde: (fina ? 0.03 : 0) + (linhas < 2 ? 0 : naLinha < 2 ? 0.2 : pequeno ? (w > 110 ? 0.42 : 0.5) + 0.08 * linhas : 0.04 * linhas),
      nomes: escritos,
      por(m, x, y) {
        const esq = x - W / 2 + margem + fa;
        const topo = y - H / 2 + topoDoTitulo + alto / 2;
        const escada = fileirasEm(indices.map((a) => ({ ...a, valor: a.valor - de })), naLinha, w + VAO, tamanho - de, [W, 0]);
        // com outra linha de casas logo embaixo, um nome que descesse para o vizinho passar cairia nela: eles ficam menores, na mesma linha
        const cede = linhas > 1 && nomes < 2 ? ladoALado(indices, w + VAO, fina ? 25 : 26) : 0;
        const f = cede ? escada.map(() => 0) : escada;
        const emX = (k: number) => esq + w / 2 + ((k - de) % naLinha) * (w + VAO);
        const emY = (k: number, i: number) => topo + Math.floor((k - de) / naLinha) * (passoY + (doLado ? 12 : junto ? 40 : 0)) + i * passo;
        ds.forEach((d, i) => {
          const xs = vs[i];
          if (doLado) m.set(`bloco:${d.id}`, novo({ forma: 'texto', x: esq - fa - 34, y: emY(de, i), anc: 'd', texto: textoDoTitulo(d), tam: 25, peso: 600, apagado: 0.2 }));
          else titulo(m, d, esq, emY(de, i) - alto / 2 - (junto || fina ? 22 : 32), 'e', W - fa - fd);
          const usadas = new Set((d.daVez !== undefined ? [[0, d.daVez]] : d.marcas?.passadas || []).flatMap(([a, b]) => Array.from({ length: Math.max(0, Math.min(b, ate) - Math.max(a, de) + 1) }, (_, j) => Math.max(a, de) + j)));
          for (let k = de; k < Math.min(ate, xs.length); k++) {
            const fora = foraDoTrecho(d.trecho, k, indices);
            const vaga = !!d.vagas?.includes(k);
            m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: emX(k), y: emY(k, i), w, h: alto, esp: vaga ? 0 : fina ? 18 : 28, oco: vaga ? 1 : 0, texto: cortar(escritas[i](xs[k]), cabe), tam, apagado: vaga ? 0.45 : fora ? FORA : xs[k].texto === 'falso' && xs[k].tipo === 'lógico' ? 0.5 : 0, usado: usadas.has(k) && !fora && !vaga && k !== d.daVez ? 1 : 0, uso: k === d.daVez ? 1 : 0, entra: [0, -70], sai: [0, -70] }));
          }
          if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: emX(de), y: emY(de, i), w, h: alto, oco: 1, apagado: 0.4, texto: '', tam: 20 }));
        });
        // a seta corre rente às casas, entre elas e o nome
        if (circular && tamanho > 1) m.set(`volta:${ds[0].id}`, voltaDaFila(esq, Math.max(emX(tamanho - 1), emX(Math.min(tamanho, naLinha) - 1)) + w / 2, emY(tamanho - 1, 0), emY(0, 0), topo - alto / 2 - (!doLado && (junto || fina) ? 6 : 13)));
        const numero = (k: number, cx: number, cy: number) => {
          const aqui = indices.filter((a) => a.valor === k);
          // a posição é uma só, mas quem procura a de cada vetor acha o lugar dela
          ds.forEach((d, i) => m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: cx, y: cy + doNumero, texto: num(k), tam: aqui.length ? (fina ? 22 : 25) : fina ? 18 : 20, apagado: aqui.length ? 0 : 0.6, alfa: i ? 0 : 1 })));
          aqui.forEach((a) => m.set(`indice:${ds[0].id}:${a.nome}`, novo({ forma: 'texto', x: noBloco(cx, a.nome, x, W + (sozinho(indices, f, a) ? 0 : 2 * SOBRA)), y: cy + doNome + f[indices.indexOf(a)] * (fina ? 29 : 32), texto: a.nome, tam: cede || (fina ? 25 : 26), peso: 700, apagado: a.longe ? 0.55 : 0, camada: 3 })));
        };
        if (comPosicao) {
          for (let k = de; k < ate; k++) numero(k, emX(k), emY(k, ds.length - 1) + alto / 2);
          // `topo` numa pilha cheia, `fim` depois da última casa, `j` antes da primeira: não tem casa ali, e o nome diz a posição
          for (const k of [-1, tamanho])
            if (indices.some((a) => a.valor === k)) {
              const [c, l] = emQueCasa(k < 0 ? k : k - de, naLinha, tamanho - de);
              const cx = c < 0 ? esq - fa / 2 : c >= Math.min(cabem, naLinha) ? esq + casas + fd / 2 : esq + w / 2 + c * (w + VAO);
              numero(k, cx, emY(de + l * naLinha, ds.length - 1) + alto / 2);
            }
        }
        if (cortada && ate - de < tamanho) nota(m, `faixa:${ds[0].id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(tamanho)}`, x, y + H / 2 - 12);
      },
    };
  };
  const cortada = maximo > cabem;
  // as casas de quem guarda objetos ficam uma embaixo da outra, cada uma do lado do cartão dela
  const figura = t.figuras.get(ds[0].id);
  const deCima = (): Bloco => {
    // num desenho feito de textos, as letras de uma linha caem embaixo das da outra
    const [w, cabe, tam, alto] = figura ? [figura * 26 * 0.6 + 28, figura, 26, 40] : [larga, cabeNaLarga, tamDaLarga, altoDaLarga];
    const escrita = figura ? (x: Valor) => (x.texto ?? '').replace(/^"([\s\S]*)"$/, '$1') : escritas[0];
    const [d, xs] = [ds[0], vs[0]];
    const [passo, margem] = [alto + (figura ? 2 : VAO), 44 + larguraDe(t.maisNome.get(d.id) ?? 0, 26) + 16];
    const [W, H] = [Math.max(w, larguraDe(letrasDoTitulo, 25)) + margem, 44 + (antes ? 44 : 0) + cabem * passo + (depois ? 44 : 0) + (cortada ? 34 : 0)];
    return {
      id: 'p',
      w: W,
      h: H,
      letra: tam / 30,
      nomes: escritos,
      por(m, x, y) {
        titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
        const cx = x - W / 2 + margem + w / 2;
        const usadas = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
        const topo = y - H / 2 + 44 + (antes ? 44 : 0) + alto / 2;
        for (let k = antes && !de ? -1 : de; k <= Math.min(ate, xs.length); k++) {
          const casa = k >= 0 && k < Math.min(ate, xs.length);
          const aqui = indices.filter((a) => a.valor === k);
          if (!casa && !aqui.length) continue;
          const cy = topo + (k < 0 ? -alto / 2 - 24 : casa ? (k - de) * passo : (k - de) * passo - alto / 2 + 18);
          const fora = foraDoTrecho(d.trecho, k, indices);
          if (casa) m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: cx, y: cy, w, h: alto, esp: figura ? 8 : 28, texto: cortar(escrita(xs[k]), cabe), tam, apagado: fora ? FORA : 0, usado: usadas(k) && !fora ? 1 : 0, entra: [0, 60], sai: [0, 60] }));
          m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: cx - w / 2 - 22, y: cy, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
          let ox = cx - w / 2 - 40;
          for (const a of aqui) {
            m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto: a.nome, tam: 26, peso: 700, apagado: a.longe ? 0.55 : 0, camada: 3 }));
            ox -= larguraDe(a.nome.length + 1, 26);
          }
        }
        if (!xs.length) m.set(`vazio:${d.id}`, novo({ x: cx, y: topo, w, h: alto, oco: 1, apagado: 0.4 }));
        if (cortada && ate - de < tamanho) nota(m, `faixa:${d.id}`, `posições ${num(de)} a ${num(ate - 1)} de ${num(tamanho)}`, x, y + H / 2 - 12);
      },
    };
  };
  const todas = grupo.length < 7 ? [...grupo].sort((a, b) => (t.ordem.get(a) ?? 0) - (t.ordem.get(b) ?? 0)) : ds.map((d) => d.id);
  /** Vetores paralelos em pé: cada um é uma coluna da largura dele, e a posição é a da linha. */
  const emColunas = (): Bloco => {
    // a coluna de um que ainda não nasceu já tem o lugar dela
    const cada = todas.map((id) => {
      const { w, cabe, tam } = tamanhoDaCasa(t.letras.get(id) || 1, 56, 24);
      return { id, w: Math.max(w, Math.min(190, larguraDe(t.titulo.get(id) ?? 0, 22) + 6)), cabe, tam };
    });
    const alto = 56;
    const passo = alto + VAO;
    const margem = 44 + larguraDe(Math.max(0, ...todas.map((id) => t.maisNome.get(id) ?? 0)), 26) + 16;
    const linhas = Math.max(...todas.map((id) => t.itens.get(id) ?? 0), maximo);
    const [cima, baixo] = [44 + (todas.some((id) => t.antes.has(id)) ? 40 : 0), todas.some((id) => t.depois.has(id)) ? 40 : 0];
    const W = margem + cada.reduce((n, c) => n + c.w + 14, -14);
    const H = cima + linhas * passo + baixo;
    return {
      id: 'c',
      w: W,
      h: H,
      letra: Math.min(...cada.map((c) => c.tam)) / 30,
      nomes: escritos,
      por(m, x, y) {
        const topo = y - H / 2 + cima + alto / 2;
        let esq = x - W / 2 + margem;
        const meio = new Map(cada.map((c) => [c.id, (esq += c.w + 14) - 14 - c.w / 2]));
        ds.forEach((d, i) => {
          const c = cada.find((c) => c.id === d.id)!;
          const cx = meio.get(d.id)!;
          m.set(`bloco:${d.id}`, novo({ forma: 'texto', x: cx, y: y - H / 2 + 12, texto: cortar(textoDoTitulo(d), Math.floor((c.w + 8) / 13.2)), tam: 22, peso: 600, apagado: 0.2 }));
          vs[i].forEach((v, k) => {
            const fora = foraDoTrecho(d.trecho, k, indices);
            const passada = !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
            m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: cx, y: topo + k * passo, w: c.w, h: alto, esp: 20, texto: cortar(escritas[i](v), c.cabe), tam: c.tam, apagado: fora ? FORA : v.texto === 'falso' && v.tipo === 'lógico' ? 0.5 : 0, usado: passada && !fora ? 1 : 0, entra: [0, 60], sai: [0, 60] }));
          });
          if (!vs[i].length) m.set(`vazio:${d.id}`, novo({ x: cx, y: topo, w: c.w, h: alto, oco: 1, apagado: 0.4 }));
        });
        const nx = x - W / 2 + margem - 22;
        for (let k = -1; k <= tamanho; k++) {
          const aqui = indices.filter((a) => a.valor === k);
          const casa = k >= 0 && k < tamanho;
          if (!casa && !aqui.length) continue;
          const cy = topo + k * passo;
          ds.forEach((d, i) => m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: nx, y: cy, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6, alfa: i ? 0 : 1 })));
          let ox = nx - 20;
          aqui.forEach((a, i) => {
            const texto = i ? `${a.nome},` : a.nome;
            // o que é conta e não cabe do lado do nome que já está ali entraria na estrutura vizinha
            if (i && /[^\p{L}\d_.]/u.test(a.nome) && ox - larguraDe(texto.length, 26) < x - W / 2) return;
            m.set(`indice:${ds[0].id}:${a.nome}`, novo({ forma: 'texto', x: ox, y: cy, anc: 'd', texto, tam: 26, peso: 700, apagado: a.longe ? 0.55 : 0, camada: 3 }));
            ox -= larguraDe(texto.length + 1, 26);
          });
        }
      },
    };
  };
  /** A tabela que mora num vetor (`v[l * largura + c]`): as linhas juntas, como uma grade, com a posição de cada casa embaixo dela. */
  const emGrade = (colunas: number): Bloco => {
    const d = ds[0];
    const linhas = Math.ceil(maximo / colunas);
    const [letras, pilha] = t.linhaEColuna.get(d.id) ?? [0, 0];
    const alto = 64;
    const [passoX, passoY] = [larga + VAO, alto + 32];
    const [ls, cs] = emLinhasEColunas(indices, colunas);
    const simples = indices.filter((a) => !linhaEColuna(a));
    // com a linha e a coluna escritas, cada uma tem também o número dela
    const comLados = letras > 0;
    const margem = comLados ? 40 + larguraDe(letras, 26) : 0;
    const cabeca = 44 + (comLados ? 34 + pilha * 30 : 0);
    const [W, H] = [Math.max(margem + colunas * passoX - VAO, larguraDe(letrasDoTitulo, 25)), cabeca + linhas * passoY + (depois ? 24 : 0)];
    return {
      id: 'g',
      w: W,
      h: H,
      letra: tamDaLarga / 30,
      nomes: new Set([...simples, ...ls, ...cs].map((a) => a.nome)),
      por(m, x, y) {
        const [x0, y0] = [x - W / 2 + margem + larga / 2, y - H / 2 + cabeca + alto / 2];
        titulo(m, d, x - W / 2 + margem, y - H / 2 + 12);
        const usadas = (k: number) => !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
        vs[0].forEach((v, k) => {
          const fora = foraDoTrecho(d.trecho, k, indices);
          m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: x0 + (k % colunas) * passoX, y: y0 + Math.floor(k / colunas) * passoY, w: larga, h: alto, esp: 24, texto: cortar(escritas[0](v), cabeNaLarga), tam: tamDaLarga, apagado: fora ? FORA : 0, usado: usadas(k) && !fora && k !== d.daVez ? 1 : 0, uso: k === d.daVez ? 1 : 0, entra: [0, -70], sai: [0, -70] }));
        });
        if (!vs[0].length) m.set(`vazio:${d.id}`, novo({ x: x0, y: y0, w: larga, h: alto, oco: 1, apagado: 0.4 }));
        // a posição e o nome de quem aponta para ela na mesma linha: `15 pa`
        const vizinhas: [number, number, number][] = [];
        for (const k of [...new Set([...vs[0].keys(), ...simples.map((a) => a.valor)])]) {
          const aqui = simples.filter((a) => a.valor === k);
          const [c, l] = emQueCasa(k, colunas, tamanho);
          const [cx, cy] = [x0 + c * passoX, y0 + l * passoY + alto / 2 + 17];
          const numero = larguraDe(num(k).length, aqui.length ? 23 : 18);
          const texto = aqui.map((a) => a.nome).join(', ');
          const w = numero + (texto ? 10 + larguraDe(texto.length, 24) : 0);
          if (texto) vizinhas.push([cx - w / 2 - 6, cx + w / 2 + 6, cy]);
          m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: cx - w / 2 + numero / 2, y: cy, texto: num(k), tam: aqui.length ? 23 : 18, apagado: aqui.length ? 0 : 0.6 }));
          let px = cx - w / 2 + numero + 10;
          aqui.forEach((a, i) => {
            const t1 = i < aqui.length - 1 ? `${a.nome},` : a.nome;
            m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: px, y: cy, anc: 'e', texto: t1, tam: 24, peso: 700, apagado: a.longe ? 0.55 : 0, camada: 3 }));
            px += larguraDe(t1.length + 1, 24);
          });
        }
        // um nome comprido toma o lugar do número da casa vizinha
        for (const k of vs[0].keys()) {
          const a = m.get(`num:${d.id}:0:${k}`)!;
          if (a.apagado && vizinhas.some(([e, r, cy]) => Math.abs(cy - a.y) < 4 && a.x + 12 > e && a.x - 12 < r)) a.alfa = 0;
        }
        if (!comLados) return;
        for (let l = 0; l < Math.ceil(tamanho / colunas); l++) {
          const deles = ls.filter((a) => a.valor === l);
          m.set(`num:${d.id}:l:${l}`, novo({ forma: 'texto', x: x0 - larga / 2 - 22, y: y0 + l * passoY, texto: String(l), tam: deles.length ? 25 : 20, apagado: deles.length ? 0 : 0.6 }));
          let px = x0 - larga / 2 - 42;
          deles.forEach((a, i) => {
            const t1 = i ? `${a.nome},` : a.nome;
            m.set(`indice:${d.id}:l:${a.nome}`, novo({ forma: 'texto', x: px, y: y0 + l * passoY, anc: 'd', texto: t1, tam: 26, peso: 700, camada: 3 }));
            px -= larguraDe(t1.length + 1, 26);
          });
        }
        for (let c = 0; c < colunas; c++) {
          const deles = cs.filter((a) => a.valor === c);
          m.set(`num:${d.id}:c:${c}`, novo({ forma: 'texto', x: x0 + c * passoX, y: y0 - alto / 2 - 24, texto: String(c), tam: deles.length ? 25 : 20, apagado: deles.length ? 0 : 0.6 }));
          deles.forEach((a, i) => m.set(`indice:${d.id}:c:${a.nome}`, novo({ forma: 'texto', x: x0 + c * passoX, y: y0 - alto / 2 - 54 - i * 30, texto: a.nome, tam: 26, peso: 700, camada: 3 })));
        }
      },
    };
  };
  /** Um vetor de alturas em que o programa mede retângulos: barras no mesmo chão, e os retângulos por cima. */
  const emBarras = (): Bloco => {
    const [d, xs] = [ds[0], vs[0]];
    const { w, cabe, tam } = tamanhoDaCasa(t.letras.get(d.id) || 1, estreita ? 66 : CASA, estreita ? 20 : 30);
    const maior = Math.max(1, ...xs.map((x) => Number(x.texto)));
    const [PE, SOBE] = [62, 180];
    const altura = (n: number) => PE + (n / maior) * SOBE;
    const [fa, fd] = [antes, depois].map((q) => (q ? 60 : 0));
    const passo = w + VAO;
    const W = Math.max(maximo * passo - VAO, larguraDe(letrasDoTitulo, 25), 180) + fa + fd;
    const H = 44 + 34 + PE + SOBE + 40 + nomes * 32;
    return {
      id: 'b',
      w: W,
      h: H,
      letra: tam / 30,
      nomes: escritos,
      por(m, x, y) {
        const esq = x - W / 2 + fa;
        const chao = y - H / 2 + 78 + PE + SOBE;
        const emX = (k: number) => esq + w / 2 + k * passo;
        titulo(m, d, esq, y - H / 2 + 12, 'e', W);
        xs.forEach((v, k) => {
          const h = altura(Number(v.texto));
          const fora = foraDoTrecho(d.trecho, k, indices);
          const usada = !!d.marcas?.passadas.some(([a, b]) => k >= a && k <= b);
          m.set(chaveDaCasa(d, p, e.pecas, 0, k), novo({ x: emX(k), y: chao - h / 2, w, h, esp: 26, alto: 1, texto: cortar(escritas[0](v), cabe), tam, apagado: fora ? FORA : 0, usado: usada && !fora ? 1 : 0, entra: [0, -70], sai: [0, -70] }));
        });
        (d.barras ?? []).forEach((r) => {
          const h = altura(r.altura);
          const cx = (emX(r.de) + emX(r.ate)) / 2;
          const qual = r.area ? 'maior' : 'agora';
          m.set(`retangulo:${d.id}:${qual}`, novo({ x: cx, y: chao - h / 2, w: (r.ate - r.de) * passo + (r.entre ? 0 : w + 8), h: h + 8, r: 6, esp: 0, oco: 1, camada: 2, uso: r.area ? 0 : 1 }));
          if (r.area) m.set(`area:${d.id}`, novo({ forma: 'texto', x: noBloco(cx, r.area, x, W), y: chao - PE - SOBE - 22, texto: r.area, tam: 24, peso: 600, camada: 3 }));
        });
        const f = fileirasEm(indices, maximo, passo, tamanho, [W, 0]);
        for (let k = -1; k <= xs.length; k++) {
          const aqui = indices.filter((a) => a.valor === k);
          if (!xs[k] && !aqui.length) continue;
          m.set(`num:${d.id}:0:${k}`, novo({ forma: 'texto', x: emX(k), y: chao + 24, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
          for (const a of aqui) m.set(`indice:${d.id}:${a.nome}`, novo({ forma: 'texto', x: noBloco(emX(k), a.nome, x, W + (sozinho(indices, f, a) ? 0 : 2 * SOBRA)), y: chao + 54 + f[indices.indexOf(a)] * 32, texto: a.nome, tam: 26, peso: 700, apagado: a.longe ? 0.55 : 0, camada: 3 }));
        }
      },
    };
  };
  if (!junto && ds[0].barras && maximo > 1 && maximo <= (estreita ? 10 : 18)) return [emBarras()];
  if (figura && !junto && !t.dePalavras.has(ds[0].id)) return [deCima()];
  // `v[l * 5 + c]`: cada linha da tabela é uma linha de casas
  const daTabela = junto ? undefined : t.dobra.get(ds[0].id);
  if (daTabela && maximo <= cabem) return [emGrade(daTabela)];
  if (emPe && !junto) return [deCima(), ...divisoes(cabem).map((n) => forma(n, Math.ceil(cabem / n), false))];
  const umaSo = (ds[0].lista && maximo <= CURTO[estreita ? 'telefone' : 'pc']) || cabeNumaLinha(maximo, (30 / baixa.tam) * maximo * (baixa.w + VAO) + (junto ? larguraDe(letrasDoTitulo, 25) + 34 : 0), estreita);
  // no telefone, casas largas numa linha só ficam miúdas: uma embaixo da outra, como numa lista, a letra cresce
  const lista = estreita && !junto && larga > 110 && maximo > 2 && maximo <= 10 ? [{ ...deCima(), perde: 0.12 }] : [];
  return (umaSo ? [cabem] : divisoes(cabem)).flatMap((n) => {
    const linhas = Math.ceil(cabem / n);
    const normais = junto ? [forma(n, linhas, true), forma(n, linhas, false)] : [forma(n, linhas, false)];
    return [...normais, forma(n, linhas, true, true), forma(n, linhas, false, true)];
  }).concat(lista, figura && !junto ? [{ ...deCima(), perde: 0.05 }] : [], estreita && todas.length > 1 && maximo > 2 && todas.every((id) => (t.itens.get(id) ?? 0) <= EM_COLUNAS) && todas.some((id) => medidaDaCasa(t, id, true).w > 96) ? [{ ...emColunas(), perde: 0.05 }] : []);
}

/** Um texto que o programa lê letra por letra: uma casa para cada letra. */
export function blocosDeLetras(x: EmLetras, t: Tamanhos, estreita: boolean): Bloco[] {
  const [maximo, nomes] = t.textos.get(x.nome)!;
  const w = LETRA;
  const passoY = 72 + 44 + nomes * 32;
  const cortado = x.letras.length < x.total;
  // os bits vão na ordem em que se escreve o número, com a casa 0 à direita, iguais aos da conta
  const deBits = x.bits !== undefined;
  const [antes, depois] = (deBits ? [t.depois, t.antes] : [t.antes, t.depois]).map((q) => (q.has(x.nome) ? 52 : x.circular && !cortado ? 24 : 0));
  return (cabeNumaLinha(maximo, maximo * (w + VAO), estreita) ? [maximo] : divisoes(maximo, 4)).map((naLinha) => {
    const linhas = Math.ceil(maximo / naLinha);
    const [W, H] = [naLinha * (w + VAO) - VAO, 44 + linhas * passoY + (cortado ? 30 : 0)];
    return {
      id: `${linhas}`,
      w: Math.max(W, 180) + antes + depois,
      h: H,
      perde: linhas < 2 ? 0 : maximo <= CURTO[estreita ? 'telefone' : 'pc'] ? 0.34 + 0.08 * linhas : 0.08 * (linhas - 1),
      nomes: new Set([x.nome, ...x.indices.filter((i) => !i.campo).map((i) => i.nome)]),
      por(m, cx, cy) {
        const [x0, y0] = [cx - W / 2 + (antes - depois) / 2, cy - H / 2 + 44];
        m.set(`nome:${x.nome}`, novo({ forma: 'texto', x: x0, y: cy - H / 2 + 12, anc: 'e', texto: x.bits === undefined ? x.nome : `${x.nome} = ${num(x.bits)}`, tam: 25, peso: 600, apagado: 0.2 }));
        const W1 = Math.max(W, 180) + antes + depois;
        const f = fileirasEm(x.indices.map((i) => ({ ...i, valor: i.valor - x.de })), naLinha, w + VAO, x.letras.length, [W1, (antes - depois) / 2]);
        const numero = (k: number, px: number, py: number) => {
          const aqui = x.indices.filter((i) => i.valor === k);
          m.set(`num:${x.nome}:${k}`, novo({ forma: 'texto', x: px, y: py + 58, texto: num(k), tam: aqui.length ? 25 : 20, apagado: aqui.length ? 0 : 0.6 }));
          aqui.forEach((a) => m.set(`indice:${x.nome}:${a.nome}`, novo({ forma: 'texto', x: noBloco(px, a.nome, cx, W1 + (sozinho(x.indices, f, a) ? 0 : 2 * SOBRA)), y: py + 88 + f[x.indices.indexOf(a)] * 32, texto: a.nome, tam: 26, peso: 700, apagado: a.longe ? 0.55 : 0, camada: 3 })));
        };
        x.letras.forEach((l, i) => {
          const k = x.de + i;
          const lugar = deBits ? x.letras.length - 1 - i : i;
          const [px, py] = [x0 + (lugar % naLinha) * (w + VAO) + w / 2, y0 + Math.floor(lugar / naLinha) * passoY + 36];
          const fora = foraDoTrecho(x.trecho, k, x.indices);
          m.set(`letra:${x.nome}:${k}`, novo({ x: px, y: py, w, h: 72, esp: 24, texto: l === ' ' ? '␣' : l, tam: 34, apagado: fora ? FORA : l === ' ' || (x.bits !== undefined && l === '0') ? 0.5 : 0, usado: !fora && x.passadas.some(([a, b]) => k >= a && k <= b) ? 1 : 0, entra: [0, -60] }));
          numero(k, px, py);
        });
        if (x.circular && !cortado && x.total > 1) m.set(`volta:${x.nome}`, voltaDaFila(x0, x0 + Math.min(naLinha, x.total) * (w + VAO) - VAO, y0 + Math.floor((x.total - 1) / naLinha) * passoY + 36, y0 + 36, y0 - 13));
        for (const k of [-1, x.total])
          if (x.indices.some((i) => i.valor === k)) {
            const [c, l] = emQueCasa(deBits ? (k < 0 ? x.letras.length : -1) : k < 0 ? k : k - x.de, naLinha, x.letras.length);
            numero(k, c < 0 ? x0 - antes / 2 : c >= naLinha ? x0 + W + depois / 2 : x0 + c * (w + VAO) + w / 2, y0 + l * passoY + 36);
          }
        if (cortado) nota(m, `faixa:${x.nome}`, `letras ${num(x.de)} a ${num(x.de + x.letras.length - 1)} de ${num(x.total)}`, x0 + W / 2, cy + H / 2 - 12);
      },
    };
  });
}
