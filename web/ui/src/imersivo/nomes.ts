// Os nomes das variáveis em cima dos nós de um desenho do núcleo: qual é o da
// chamada de agora, e para onde cada um volta quando uma chamada acaba.
import { posicoesDosNos } from './acesos';
import { ehRef, variavel, type Caixa, type Desenho, type Passo, type Peca, type Valor } from './rastro';

/** De cada nome que aponta para um nó: o nome, o nó e a chave do texto dele. O segundo `p` da cena é `nome:p~1`. */
export function nomesDosNos(d: Pick<Desenho, 'apontam'>): { nome: string; no: string; texto: string; linha: string }[] {
  const vezes = new Map<string, number>();
  return (d.apontam ?? []).map(([nome, no]) => {
    const n = vezes.get(nome) ?? 0;
    vezes.set(nome, n + 1);
    const mais = n ? `~${n}` : '';
    return { nome, no, texto: `nome:${nome}${mais}`, linha: `nome:${nome}.l${mais}` };
  });
}

/**
 * De que nó é cada texto do desenho: o nome é de quem ele aponta, e a nota, do nó em que ela foi escrita.
 * Quem muda os nós de lugar leva o texto junto por aqui: o nó mais perto pode ser o do lado.
 */
export type Donos = { get(q: Peca): string | undefined };
export function donosDosTextos(d: Pick<Desenho, 'apontam'>): Donos {
  const nomes = new Map(nomesDosNos(d).flatMap((x) => [[x.texto, x.no], [x.linha, x.no]]));
  return { get: (q) => nomes.get(q.chave ?? '') ?? (q.tipo === 'texto' ? /^(.+)\.r\d*$/.exec(q.chave ?? '')?.[1] : undefined) };
}

/** De onde a onde vai um texto do desenho. */
const larguraDoNome = (q: Peca): [number, number] => {
  const w = (q.texto ?? '').length * 7.4;
  const x = q.ancora === 'middle' ? q.x! - w / 2 : q.ancora === 'end' ? q.x! - w : q.x!;
  return [x, x + w];
};
/**
 * Um nome que cairia em cima do nome de outro nó, no vão entre duas fileiras. Empilhado, ele ficaria mais
 * perto do outro nó que do dele: vai um pouco para o lado ou para o outro lado do nó. Nada quando os que já
 * estão ali são todos do mesmo nó, ou quando não há outro lugar.
 */
export function semBaterEmOutro(novo: Peca, pecas: Peca[], no: string, donos: Donos, [cx, cy]: [number, number]): Peca | null {
  const nomes = pecas.filter((q) => q.tipo === 'texto' && q.chave?.startsWith('nome:') && q.chave !== novo.chave);
  const bate = (a: Peca) => nomes.filter((q) => Math.abs(q.y! - a.y!) < 13 && larguraDoNome(q)[0] < larguraDoNome(a)[1] + 3 && larguraDoNome(a)[0] < larguraDoNome(q)[1] + 3);
  if (!bate(novo).some((q) => donos.get(q) !== no)) return null;
  const naPeca = (a: Peca) => pecas.some((q) => (q.tipo === 'caixa' || q.tipo === 'circulo') && Math.abs(meio(q)[1] - a.y! + 4) < (q.altura ?? q.r! * 2) / 2 + 7 && meio(q)[0] - (q.largura ?? q.r! * 2) / 2 < larguraDoNome(a)[1] && larguraDoNome(a)[0] < meio(q)[0] + (q.largura ?? q.r! * 2) / 2);
  const outroLado: Peca = novo.ancora === 'middle' ? { ...novo, y: 2 * cy - novo.y! + 8 } : { ...novo, x: 2 * cx - novo.x!, ancora: novo.ancora === 'end' ? 'start' : 'end' };
  return [...[5, -5, 10, -10].map((dx) => ({ ...novo, x: novo.x! + dx })), outroLado].find((q) => !bate(q).length && !naPeca(q)) ?? null;
}

/** Com dois nomes iguais à vista, os que são de outra chamada: só o da chamada de agora fica forte. */
export function nomesDeFora(d: Desenho, p: Passo): string[] {
  const ns = nomesDosNos(d);
  const iguais = ns.filter((x) => ns.some((o) => o !== x && o.nome === x.nome && o.no !== x.no));
  if (!iguais.length) return [];
  return iguais.flatMap((x) => {
    const v = variavel(p, x.nome);
    return ehRef(v) && x.no !== `o${v.ref}` && iguais.some((o) => o.nome === x.nome && o.no === `o${v.ref}`) ? [x.texto, x.linha] : [];
  });
}

const meio = (q: Peca): [number, number] => (q.tipo === 'circulo' ? [q.cx!, q.cy!] : [q.x! + (q.largura ?? 0) / 2, q.y! + (q.altura ?? 0) / 2]);
/** O nó `no` em que o nome está: no meio de uma troca o mesmo objeto está em duas casas (`o3` e `o3~1`), e vale a do nome. */
export const noDoNome = (pecas: Peca[], no: string, texto: Peca | undefined): Peca | undefined => {
  const nos = pecas.filter((q) => (q.tipo === 'caixa' || q.tipo === 'circulo') && q.chave?.replace(/~\d+$/, '') === no);
  const longe = (q: Peca) => Math.hypot(meio(q)[0] - texto!.x!, meio(q)[1] - texto!.y!);
  return nos.length < 2 || !texto ? nos[0] : nos.reduce((a, b) => (longe(b) < longe(a) ? b : a));
};
const levar = (q: Peca, dx: number, dy: number): Peca => ({ ...q, ...(q.cx === undefined ? {} : { cx: q.cx + dx, cy: q.cy! + dy }), ...(q.x === undefined ? {} : { x: q.x + dx, y: q.y! + dy }), pontos: q.pontos?.map(([x, y]): [number, number] => [x + dx, y + dy]) });

/**
 * O desenho `d`, da chamada que acabou, com os nomes de quem voltou a rodar:
 * cada um no nó em que a variável dele está agora. `dele` é o desenho da última
 * vez em que quem voltou estava falando.
 */
export function comNomesDeQuemVoltou(d: Desenho, dele: Desenho, p: Passo): Desenho {
  if (!d.cena || !dele.cena || d.cena === dele.cena || (!d.apontam && !dele.apontam)) return d;
  const nos = new Map(d.cena.pecas.filter((q) => q.chave && (q.tipo === 'circulo' || q.tipo === 'caixa')).map((q) => [q.chave!, q]));
  const antigos = new Map(dele.cena.pecas.filter((q) => q.chave).map((q) => [q.chave!, q]));
  // `inicio` e `isto.inicio` são o campo do objeto de quem voltou, ou do que está desenhado
  const isto = variavel(p, 'isto');
  const campos = [ehRef(isto) ? isto.ref : undefined, d.id].flatMap((id): Record<string, Valor>[] => (p.montao[String(id)]?.campos ? [p.montao[String(id)].campos!] : []));
  const eram = nomesDosNos(dele);
  const vao = eram.flatMap((x) => {
    const campo = x.nome.replace(/^isto\./, '');
    const v = variavel(p, x.nome) ?? campos.map((c) => c[campo]).find(Boolean);
    // a pilha ficou vazia durante a chamada: `topo` não aponta para mais ninguém
    if (/^o\d+$/.test(x.no) && v?.tipo === 'nulo') return [];
    // `g` era de um bloco que já fechou: na volta ela não existe mais
    if (/^o\d+$/.test(x.no) && !v && /^[\p{L}_][\p{L}\d_]*$/u.test(x.nome) && !p.quadros.some((q) => q.variaveis.some((o) => o.nome === x.nome)) && !Object.values(p.montao).some((o) => o.campos?.[x.nome])) return [];
    // num monte, a variável diz a posição, e o nome fica no item que está nela agora
    const naPosicao = v?.tipo === 'inteiro' ? p.montao[String(d.id % 1e9)]?.itens?.[Number(v.texto)] : undefined;
    if (ehRef(naPosicao) && nos.has(`o${naPosicao.ref}`)) return [{ ...x, no: `o${naPosicao.ref}`, era: x.no }];
    // na árvore de um vetor de números, é o nó da posição
    const naCasa = v?.tipo === 'inteiro' && !/^o\d+$/.test(x.no) ? posicoesDosNos(d, p).find((o) => o.k === Number(v.texto))?.no : undefined;
    if (naCasa) return [{ ...x, no: naCasa, era: x.no }];
    const no = /^o\d+$/.test(x.no) && ehRef(v) && !eram.some((o) => o !== x && o.nome === x.nome) ? `o${v.ref}` : x.no;
    return nos.has(no) ? [{ ...x, no, era: x.no }] : [];
  });
  // o campo que era nulo e que a chamada preencheu já tem o nome dele no desenho dela
  const daChamada = nomesDosNos(d).filter((x) => !eram.some((o) => o.nome === x.nome) && !variavel(p, x.nome) && p.montao[String(d.id)]?.campos?.[x.nome]?.ref === Number(x.no.slice(1)));
  const assim = (xs: { nome: string; no: string }[]) => xs.map((x) => `${x.nome}>${x.no}`).sort().join();
  if (assim([...vao, ...daChamada]) === assim(nomesDosNos(d))) return d;
  const deNomes = new Set(nomesDosNos(d).filter((x) => !daChamada.some((o) => o.texto === x.texto)).flatMap((x) => [x.texto, x.linha]));
  const pecas = d.cena.pecas.filter((q) => !deNomes.has(q.chave ?? ''));
  /** Quantos nomes cada nó já tem, para o próximo ficar em cima. */
  const postos = new Map<string, number>();
  const donos = donosDosTextos({ apontam: [...vao, ...daChamada].map((x): [string, string] => [x.nome, x.no]) });
  for (const x of vao) {
    const [texto, agora] = [antigos.get(x.texto), nos.get(x.no)!];
    const antes = noDoNome(dele.cena.pecas, x.era, texto);
    if (!texto || !antes) continue;
    const [[x0, y0], [x1, y1]] = [meio(antes), meio(agora)];
    const n = postos.get(x.no) ?? 0;
    postos.set(x.no, n + 1);
    const novo = levar(texto, x1 - x0, y1 - y0);
    // outro nome já está ali
    const ja = pecas.filter((q) => q.tipo === 'texto' && q.chave?.startsWith('nome:') && Math.abs(q.x! - novo.x!) < 40 && Math.abs(q.y! - novo.y!) < 13);
    const paraCima = novo.y! < y1;
    const aoLado = semBaterEmOutro(novo, pecas, x.no, donos, [x1, y1]);
    if (aoLado) {
      pecas.push(aoLado);
      continue;
    }
    pecas.push(ja.length ? { ...novo, y: paraCima ? Math.min(...ja.map((q) => q.y!)) - 14 : Math.max(...ja.map((q) => q.y!)) + 14 } : novo);
    const linha = antigos.get(x.linha);
    if (linha && !n) pecas.push(levar(linha, x1 - x0, y1 - y0));
  }
  return { ...d, apontam: [...vao, ...daChamada].map((x): [string, string] => [x.nome, x.no]), cena: { ...d.cena, pecas } };
}

/** O desenho sem uns nomes nos nós, ou com cada um no nó em que `onde` diz que ele ainda está. */
export function semNomesNosNos(d: Desenho, nomes: Set<string>, onde: (nome: string) => Valor | undefined): Desenho {
  const todos = nomesDosNos(d);
  const nos = new Map((d.cena?.pecas ?? []).filter((q) => q.chave && (q.tipo === 'circulo' || q.tipo === 'caixa')).map((q) => [q.chave!, q]));
  const vai = new Map(todos.flatMap((x): [string, { de: Peca; para?: Peca }][] => {
    const v = nomes.has(x.nome) ? onde(x.nome) : undefined;
    const de = nos.get(x.no);
    if (!nomes.has(x.nome) || !de || (ehRef(v) && x.no === `o${v.ref}`)) return [];
    const para = ehRef(v) ? nos.get(`o${v.ref}`) : undefined;
    return [[x.texto, { de, para }], [x.linha, { de, para }]];
  }));
  if (!d.cena || !vai.size) return d;
  const pecas = d.cena.pecas.flatMap((q) => {
    const x = vai.get(q.chave ?? '');
    if (!x) return [q];
    if (!x.para) return [];
    const [[x0, y0], [x1, y1]] = [meio(x.de), meio(x.para)];
    const novo = levar(q, x1 - x0, y1 - y0);
    if (q.tipo !== 'texto') return [novo];
    const ja = d.cena!.pecas.filter((o) => o !== q && o.tipo === 'texto' && o.chave?.startsWith('nome:') && Math.abs(o.x! - novo.x!) < 40 && Math.abs(o.y! - novo.y!) < 13);
    return [ja.length ? { ...novo, y: novo.y! < y1 ? Math.min(...ja.map((o) => o.y!)) - 14 : Math.max(...ja.map((o) => o.y!)) + 14 } : novo];
  });
  const apontam = todos.flatMap((x): [string, string][] => {
    const m = vai.get(x.texto);
    return !m ? [[x.nome, x.no]] : m.para ? [[x.nome, m.para.chave!]] : [];
  });
  return { ...d, apontam, cena: { ...d.cena, pecas } };
}

/** O desenho com os nomes que apontam para os mesmos nós em `de`, cada um em cima dos que já estão ali. */
function comOsPonteirosDe(d: Desenho, de: Desenho): Desenho {
  const nos = new Map(d.cena!.pecas.filter((q) => q.chave && (q.tipo === 'circulo' || q.tipo === 'caixa')).map((q) => [q.chave!, q]));
  const la = new Map(de.cena!.pecas.filter((q) => q.chave).map((q) => [q.chave!, q]));
  const tem = new Set((d.apontam ?? []).map(([nome]) => nome));
  const novos = nomesDosNos(de).filter((x) => !tem.has(x.nome) && nos.has(x.no) && la.has(x.no) && la.has(x.texto));
  if (!novos.length) return d;
  const pecas = [...d.cena!.pecas];
  const donos = donosDosTextos({ apontam: [...(d.apontam ?? []), ...novos.map((x): [string, string] => [x.nome, x.no])] });
  for (const x of novos) {
    const [[x0, y0], [x1, y1]] = [meio(la.get(x.no)!), meio(nos.get(x.no)!)];
    const novo = levar(la.get(x.texto)!, x1 - x0, y1 - y0);
    const ja = pecas.filter((q) => q.tipo === 'texto' && q.chave?.startsWith('nome:') && Math.abs(q.x! - novo.x!) < 40 && Math.abs(q.y! - novo.y!) < 32);
    const aoLado = semBaterEmOutro(novo, pecas, x.no, donos, [x1, y1]);
    if (aoLado) {
      pecas.push(aoLado);
      continue;
    }
    pecas.push(ja.length ? { ...novo, y: Math.min(...ja.map((q) => q.y!)) - 14 } : novo);
    const linha = la.get(x.linha);
    if (linha && !ja.length) pecas.push(levar(linha, x1 - x0, y1 - y0));
  }
  return { ...d, apontam: [...(d.apontam ?? []), ...novos.map((x): [string, string] => [x.nome, x.no])], cena: { ...d.cena!, pecas } };
}

/**
 * `para cada x em lista`, com um iterador feito pelo aluno: ele não tem nome no
 * programa, mas é ele que anda pelos nós. A lista percorrida fica na tela a
 * volta inteira, com o ponteiro dele embaixo do nó, dentro e fora dos métodos.
 */
export function comIterador(passos: Passo[], linhas: (arquivo?: string) => string[]) {
  const ehVolta = (p: Passo, k: number) => /^\s*para\b.*\bem\b/.test(linhas((p.quadros[k] as { arquivo?: string })?.arquivo ?? p.arquivo)[p.quadros[k]?.linha - 1] ?? '');
  // por chamada: a última lista que ela mostrou, e o iterador da volta aberta nela
  type Lista = Desenho & { ordem?: string[]; leu?: unknown };
  type Uso = Peca & { marcas?: unknown[]; destaque?: unknown };
  const vistas: (Lista[] | undefined)[] = [];
  const voltas: ({ linha: number; lista: Lista; anda?: Desenho; acabou: boolean; iterador: number; caixa: Caixa } | undefined)[] = [];
  for (const p of passos) {
    const fundo = p.quadros.length;
    vistas.length = voltas.length = fundo;
    const de = fundo - 2;
    const metodo = p.quadros[fundo - 1]?.funcao;
    if (de >= 0 && /^(temProximo|proximo)$/.test(metodo ?? '') && ehVolta(p, de)) {
      const isto = variavel(p, 'isto');
      const d = ehRef(isto) ? p.desenhos.find((x): x is Lista => x.id === isto.ref) : undefined;
      const linha = p.quadros[de].linha;
      const v = voltas[de]?.linha === linha ? voltas[de] : undefined;
      const lista = v?.lista ?? (d?.cena && d.ordem?.length ? vistas[de]?.find((x) => x.forma === d.forma && d.ordem!.every((no) => x.ordem!.includes(no))) : undefined);
      if (!lista) continue;
      // fora do método, só os campos do iterador continuam existindo
      const campos = p.montao[String((isto as { ref: number }).ref)]?.campos ?? {};
      const locais = new Set((d?.apontam ?? []).flatMap(([n]) => (n.replace(/^isto\./, '') in campos ? [] : [n])));
      voltas[de] = { linha, lista, anda: d?.cena && semNomesNosNos(d, locais, () => undefined), acabou: metodo === 'temProximo', iterador: (isto as { ref: number }).ref, caixa: p.montao[String((isto as { ref: number }).ref)] };
      if (!d) continue;
      if (p.desenhos.some((x) => x.id === lista.id)) {
        // o iterador chegou ao fim: não aponta para ninguém
        if (!d.ordem?.length) p.desenhos = p.desenhos.filter((x) => x !== d);
        continue;
      }
      // quem está aceso é o que o método leu
      const usados = new Map((d.cena?.pecas ?? []).map((q): [string | undefined, Uso] => [q.chave, q]));
      const pecas = lista.cena!.pecas.map((q) => ({ ...q, uso: usados.get(q.chave)?.uso, marcas: usados.get(q.chave)?.marcas ?? [], destaque: usados.get(q.chave)?.destaque ?? null }));
      const limpa: Lista = { ...lista, nomes: [], deFora: lista.nomes[0] ?? lista.deFora, leu: d.leu, anda: d.id, iterador: d.id, cobre: [...new Set([...(lista.cobre ?? []), ...(d.cobre ?? []), d.id])], cena: { ...lista.cena!, pecas } };
      const inteira = d.cena ? comOsPonteirosDe(limpa, d) : limpa;
      p.desenhos = p.desenhos.map((x) => (x === d ? inteira : x));
      p.cobertas = [...new Set([...(p.cobertas ?? []), ...(lista.cobre ?? [])])];
      continue;
    }
    const v = voltas[fundo - 1];
    if (v && (v.acabou || p.linha < v.linha)) voltas[fundo - 1] = undefined;
    else if (v?.anda) {
      // o iterador existe enquanto a volta dura, mesmo sem nenhuma variável que o segure
      p.montao = { ...p.montao, [v.iterador]: v.caixa };
      p.cobertas = [...(p.cobertas ?? []), v.iterador];
      p.desenhos = p.desenhos.map((x) => (x.id === v.lista.id && x.cena ? { ...comOsPonteirosDe(x, v.anda!), iterador: v.iterador } : x));
    }
    vistas[fundo - 1] = p.desenhos.filter((x: Lista) => x.cena && x.ordem?.length);
  }
}

/**
 * Na tabela de listas, o nome do índice fica do lado do número da casa: no fim
 * da corrente ele parece apontar para o último nó. O lugar dele à esquerda é o
 * mesmo em todos os passos, para nada andar.
 */
export function indicesNosBaldes(passos: Passo[]): void {
  const daCasa = (d: Desenho) => d.cena!.pecas.filter((q) => q.tipo === 'texto' && /^bi\d+$/.test(q.chave ?? ''));
  const nomes = (d: Desenho) => nomesDosNos(d).filter((x) => /^b\d+$/.test(x.no));
  const largura = (x: { nome: string }) => x.nome.length * 7.4 + 8;
  const lugar = new Map<number, number>();
  const vistos = new Set<unknown>();
  for (const p of passos)
    for (const d of p.desenhos) {
      if (d.forma !== 'tabela_hash' || !d.cena || vistos.has(d.cena)) continue;
      vistos.add(d.cena);
      // com mais de uma coluna de casas, o lado do número é da coluna vizinha
      if (new Set(daCasa(d).map((q) => q.x)).size !== 1) continue;
      const porCasa = new Map<string, number>();
      for (const x of nomes(d)) porCasa.set(x.no, (porCasa.get(x.no) ?? 0) + largura(x));
      lugar.set(d.id, Math.max(lugar.get(d.id) ?? 0, ...porCasa.values()));
    }
  const prontas = new Map<unknown, NonNullable<Desenho['cena']>>();
  const mudar = (d: Desenho): Desenho => {
    const dx = d.cena && d.forma === 'tabela_hash' ? lugar.get(d.id) : 0;
    if (!dx) return d;
    let cena = prontas.get(d.cena);
    if (!cena) {
      const pecas = d.cena!.pecas.map((q) => levar(q, dx, 0));
      const usado = new Map<string, number>();
      for (const x of nomes(d)) {
        const k = pecas.findIndex((q) => q.chave === x.texto);
        const numero = pecas.find((q) => q.chave === `bi${x.no.slice(1)}`);
        if (k < 0 || !numero) continue;
        const fim = usado.get(x.no) ?? numero.x! - (numero.texto ?? '').length * 6.8 - 8;
        usado.set(x.no, fim - largura(x));
        pecas[k] = { ...pecas[k], x: fim, y: numero.y, texto: x.nome, ancora: 'end' };
      }
      prontas.set(d.cena, (cena = { ...d.cena!, largura: d.cena!.largura + dx, pecas }));
    }
    return { ...d, cena };
  };
  for (const p of passos) if (p.desenhos.some((d) => lugar.get(d.id))) p.desenhos = p.desenhos.map(mudar);
}
