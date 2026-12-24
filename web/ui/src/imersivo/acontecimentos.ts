// Do rastro para os acontecimentos: o que cada linha fez, em gestos. Um passo
// que não muda nada não vira cena; um passo em que várias chamadas voltam vira
// um acontecimento por volta. Só entra o que foi lido, escrito ou calculado:
// quando três atribuições formam uma troca, é porque os valores gravados
// mostram isso, e não por causa do nome do programa.
import { dividir, ehRef, mesmo, passosComFim, pedaco, variaveisDe, variavel, type Conta, type Passo, type Rastro, type Valor } from './rastro';

export type Tipo = 'cria' | 'nasce' | 'indice' | 'compara' | 'conta' | 'guarda' | 'troca' | 'anda' | 'chama' | 'devolve' | 'volta' | 'escreve' | 'fim';

/** De onde sai um valor que voa para a conta. */
export type Origem = { indice: string } | { casa: [number, number, number] } | { objeto: number } | { variavel: string } | null;
export interface Operando {
  valor: string;
  /** Como está escrito no código: `v[j + 1]`. */
  nome: string;
  de: Origem;
}

/** Uma chamada aberta, do jeito que o andar dela aparece. */
export interface Andar {
  funcao: string;
  /** `fatorial(4)` */
  titulo: string;
  /** O que está escrito no andar. `VAO` é o lugar do valor que ainda não chegou. */
  texto: string;
}
export const VAO = '\u25a2';

/** A troca em andamento: o valor de `p` está guardado fora, em `nome`. */
export interface Troca {
  id: number;
  p: number;
  q: number;
  nome: string;
  /** 1: tirou `p`; 2: `q` foi para o lugar de `p`. */
  fase: 1 | 2;
}

export interface Estado {
  passo: Passo;
  andares: Andar[];
  troca: Troca | null;
  /** Para cada vetor, qual peça está em cada posição: a peça segue o valor numa troca. */
  pecas: Record<string, number[]>;
  /** As casas cujo valor já entrou numa conta: `vetor:linha:coluna`. */
  juntadas: Set<string>;
  saida: string;
  /** O que cada chamada devolveu, em ordem: `fatorial(1) = 1`. */
  devolvidos: string[];
  /** Os objetos por onde a última função andou, até a próxima chamada. */
  caminho: number[];
  /** O programa terminou. */
  fim?: boolean;
}

export interface Pergunta {
  texto: string;
  opcoes: string[];
  certa: number;
}

export interface Acontecimento {
  tipo: Tipo;
  /** O passo do rastro que rodou. */
  k: number;
  linha: number;
  /** O pedaço da linha que rodou, em colunas a partir de 0. */
  trecho: [number, number];
  de: Estado;
  para: Estado;
  conta?: { esq: Operando; op: string; dir: Operando; valor: string };
  alvo?: { variavel?: string; casa?: [number, number]; objeto?: number };
  /** Em português: a parte que vem antes do resultado e a que vem com ele. */
  frase: [string, string];
  pergunta?: Pergunta;
  /** Milissegundos na velocidade normal. */
  dura: number;
  /** A volta do laço de dentro, a troca, a chamada: para pular até a próxima. */
  marco: string | null;
  /** A comparação leva direto a uma troca: as duas peças continuam em destaque. */
  segue?: boolean;
}

const EM_PALAVRAS: Record<string, string> = {
  '==': 'é igual a',
  '!=': 'é diferente de',
  '<': 'é menor que',
  '>': 'é maior que',
  '<=': 'é menor ou igual a',
  '>=': 'é maior ou igual a',
};
const VEZES: Record<string, string> = { '*': 'vezes', '+': 'mais', '-': 'menos', '/': 'dividido por' };

const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
const literal = (v: Valor | undefined, p: Passo): string => {
  if (!v) return '';
  if (!ehRef(v)) return v.tipo === 'texto' ? v.texto! : (v.texto ?? 'nulo');
  const c = p.montao[String(v.ref)];
  const campo = c?.campos && Object.values(c.campos).find((x) => !ehRef(x) && x.tipo !== 'nulo');
  return campo ? campo.texto! : (c?.classe ?? 'objeto');
};

/** O valor que um objeto mostra: o primeiro campo que não é outro objeto. */
export const valorDoObjeto = (p: Passo, id: number) => literal({ ref: id }, p);

/** Os campos de um objeto que levam a outros da mesma classe, na ordem da classe. */
export function filhosDe(p: Passo, id: number): (number | null)[] {
  const c = p.montao[String(id)];
  if (!c?.campos) return [];
  return Object.entries(c.campos)
    .filter(([, v]) => v.tipo === 'nulo' || (ehRef(v) && p.montao[String(v.ref)]?.classe === c.classe))
    .map(([, v]) => (ehRef(v) ? v.ref : null));
}

/** Os objetos a que se chega partindo de `id`. */
export function alcance(p: Passo, id: number | undefined): Set<number> {
  const vistos = new Set<number>();
  const fila = id === undefined ? [] : [id];
  while (fila.length) {
    const x = fila.pop()!;
    if (vistos.has(x)) continue;
    vistos.add(x);
    for (const f of filhosDe(p, x)) if (f !== null) fila.push(f);
  }
  return vistos;
}

/** De onde vem o operando `texto` da conta: índice, casa, campo de objeto ou variável. */
function origem(texto: string, p: Passo, partes: Conta['partes']): Origem {
  if (/^\w+$/.test(texto)) {
    const v = variavel(p, texto);
    if (!v) return null;
    return p.desenhos.some((d) => d.apontados?.some((a) => a.nome === texto)) ? { indice: texto } : { variavel: texto };
  }
  const campo = /^(\w+)\.\w+$/.exec(texto);
  if (campo) {
    const v = variavel(p, campo[1]);
    return ehRef(v) ? { objeto: v.ref } : null;
  }
  const casa = /^(\w+)\[/.exec(texto);
  if (casa) {
    const v = variavel(p, casa[1]);
    const com = partes.find((x) => x.texto === texto)?.com ?? texto;
    const is = [...com.matchAll(/\[(\d+)\]/g)].map((m) => Number(m[1]));
    if (ehRef(v) && is.length === 1) return { casa: [v.ref, 0, is[0]] };
    if (ehRef(v) && is.length === 2) return { casa: [v.ref, is[0], is[1]] };
  }
  return null;
}

function contaDe(partes: Conta['partes'], p: Passo) {
  const fora = partes[partes.length - 1];
  if (!fora) return null;
  const a = dividir(fora.texto);
  const b = dividir(fora.com || fora.texto);
  if (!a || !b) return null;
  return {
    compara: a.compara,
    conta: { esq: { valor: b.esq, nome: a.esq, de: origem(a.esq, p, partes) }, op: a.op, dir: { valor: b.dir, nome: a.dir, de: origem(a.dir, p, partes) }, valor: fora.valor },
  };
}

/** Os valores de um vetor do montão. */
const itens = (p: Passo, id: number) => p.montao[String(id)]?.itens;

/**
 * Três passos seguidos que formam uma troca: `x = v[p]`, `v[p] = v[q]`,
 * `v[q] = x`. Quem diz são as leituras e escritas gravadas e os valores.
 */
function trocaEm(ps: Passo[], k: number): Troca | null {
  const [a, b, c, d] = [ps[k], ps[k + 1], ps[k + 2], ps[k + 3]];
  if (!d || [b, c, d].some((x) => x.quadros.length !== a.quadros.length)) return null;
  const uma = (xs?: number[][]) => (xs && xs.length === 1 && xs[0].length === 2 && xs[0][0] === xs[0][1] ? xs[0][0] : null);
  for (const g of b.desenhos) {
    if (g.forma !== 'vetor') continue;
    const p = uma(g.marcas?.lidas);
    const m2 = c.desenhos.find((x) => x.id === g.id)?.marcas;
    const m3 = d.desenhos.find((x) => x.id === g.id)?.marcas;
    const q = uma(m2?.lidas);
    if (p === null || q === null || p === q || uma(m2?.escritas) !== p || uma(m3?.escritas) !== q) continue;
    const [v0, v3] = [itens(a, g.id)!, itens(d, g.id)!];
    if (!mesmo(v0[p], v3[q]) || !mesmo(v0[q], v3[p])) continue;
    const novo = variaveisDe(b).find((x) => mesmo(x.valor, v0[p]) && !mesmo(variavel(a, x.nome), x.valor));
    if (novo) return { id: g.id, p, q, nome: novo.nome, fase: 1 };
  }
  return null;
}

const textoDaLinha = (linhas: string[], n: number) => linhas[n - 1] || '';

/** A expressão da linha que chamou, com os valores no lugar dos nomes e um vão no lugar da chamada. */
function espera(linhas: string[], linha: number, coluna: number, p: Passo, chamada: string): { antes: string; vao: string } {
  const l = textoDaLinha(linhas, linha);
  const [de, ate] = pedaco(l, coluna);
  let t = l.slice(de, ate).replace(/;$/, '').replace(/^retorna\s+/, '');
  const m = new RegExp(`\\b${chamada}\\(`).exec(t);
  if (!m) return { antes: t, vao: t };
  let i = m.index + m[0].length;
  for (let fundo = 1; i < t.length && fundo; i++) fundo += t[i] === '(' ? 1 : t[i] === ')' ? -1 : 0;
  const trocar = (s: string) =>
    s.replace(/"[^"]*"|\b[a-z_]\w*\b(?!\()/gi, (n) => {
      const v = n[0] === '"' ? undefined : variavel(p, n);
      return v && !ehRef(v) ? v.texto! : n;
    });
  const [a, z] = [trocar(t.slice(0, m.index)), trocar(t.slice(i))];
  return { antes: `${a}\u0000${z}`, vao: `${a}${VAO}${z}` };
}

/** Outra resposta possível, que não seja a certa: valores que estão na tela. */
function alternativas(certa: string, outras: string[]): { opcoes: string[]; certa: number } | null {
  const o = [...new Set(outras.filter((x) => x && x !== certa))].slice(0, 2);
  if (!o.length) return null;
  const todas = [certa, ...o].sort((a, b) => Number(a) - Number(b) || a.localeCompare(b));
  return { opcoes: todas, certa: todas.indexOf(certa) };
}

export function acontecimentos(r: Rastro): Acontecimento[] {
  const ps = passosComFim(r);
  const linhas = r.codigo.split('\n');
  const saida: Acontecimento[] = [];
  if (!ps.length) return saida;

  let andares: Andar[] = [{ funcao: ps[0].quadros[0]?.funcao || '', titulo: 'programa principal', texto: '' }];
  let pecas: Record<string, number[]> = {};
  let juntadas = new Set<string>();
  let estado: Estado = { passo: ps[0], andares, troca: null, pecas, juntadas, saida: '', devolvidos: [], caminho: [] };
  let caminho: number[] = [];
  let devolvidos: string[] = [];
  let troca = null as Troca | null;
  const repetiu = new Map<string, number>();
  const contagem = { compara: 0, troca: 0, chama: 0 };

  const por = (k: number, tipo: Tipo, para: Estado, base: number, frase: [string, string], extra: Partial<Acontecimento> = {}) => {
    const p = ps[k];
    const trecho = pedaco(textoDaLinha(linhas, p.linha), p.coluna);
    // a primeira vez é devagar; o que se repete igual anda mais depressa
    const chave = `${p.linha}:${p.coluna}:${tipo}:${extra.conta?.valor === 'verdadeiro' || extra.conta?.valor === 'falso' ? extra.conta.valor : ''}`;
    const n = repetiu.get(chave) || 0;
    repetiu.set(chave, n + 1);
    const ler = (frase[0].length + frase[1].length) * 34 + 500;
    saida.push({ k, tipo, linha: p.linha, trecho, de: estado, para, frase, dura: Math.max(Math.max(base, ler) * 0.8 ** n, base * 0.45), marco: null, ...extra });
    estado = para;
  };
  const em = (k: number, mais: Partial<Estado> = {}): Estado => {
    const vistos = ps[k].objetos?.passadas || [];
    if (vistos.length) caminho = vistos;
    return { passo: ps[k], andares, troca, pecas, juntadas, saida: ps[k].saida, devolvidos, caminho, ...mais };
  };

  for (let k = 0; k + 1 < ps.length; k++) {
    const a = ps[k];
    const b = ps[k + 1];
    const antesDaqui = saida.length;
    const l = textoDaLinha(linhas, a.linha);
    const [de, ate] = pedaco(l, a.coluna);
    const trecho = l.slice(de, ate);

    // vetores novos: cada posição ganha uma peça
    for (const d of b.desenhos) {
      const v = itens(b, d.id);
      if (v && !pecas[d.id]) pecas = { ...pecas, [d.id]: v.map((_, i) => i) };
    }

    const chamou = b.quadros.length > a.quadros.length;
    const voltou = b.quadros.length < a.quadros.length;
    const topo = b.quadros[b.quadros.length - 1];
    const isto = (p: Passo) => p.quadros[p.quadros.length - 1]?.variaveis.find((v) => v.nome === 'isto')?.valor.ref;
    const classe = (p: Passo, id?: number) => (id === undefined ? undefined : p.montao[String(id)]?.classe);

    // o construtor inteiro vira um acontecimento só: o objeto aparece pronto, já ligado aos outros
    const fazendo = a.quadros[a.quadros.length - 1]?.funcao === 'construtor' ? isto(a) : undefined;
    if (fazendo !== undefined) {
      if (topo?.funcao !== 'construtor' || isto(b) !== fazendo) {
        const quem = a.quadros[a.quadros.length - 2];
        // enquanto nenhuma variável o segura, o objeto só reaparece no rastro mais adiante
        const onde = [b, a, ps[ps.length - 1]].find((p) => p.montao[String(fazendo)] && p !== a) ?? a;
        const ligado = filhosDe(onde, fazendo).filter((x) => x !== null).map((x) => literal({ ref: x! }, onde));
        por(k, 'nasce', em(k + 1), 620, [`Nasce um ${classe(onde, fazendo)} com ${literal({ ref: fazendo }, onde)}${ligado.length ? `, ligado ao ${lista(ligado).replace(' e ', ' e ao ')}` : ''}.`, ''], { alvo: { objeto: fazendo }, marco: 'criação', linha: quem.linha, trecho: [0, 999] });
        estado = em(k + 1);
      }
      continue;
    }
    if (topo?.funcao === 'construtor' && chamou) {
      estado = em(k + 1);
      continue;
    }

    if (chamou) {
      const args = topo.variaveis.filter((v) => a.quadros.length >= 1 && v.nome !== 'isto');
      const titulo = `${topo.funcao}(${args.map((v) => (ehRef(v.valor) ? nomeDoAluno(a, v.valor) : v.valor.texto)).join(', ')})`;
      const e = espera(linhas, a.linha, a.coluna, a, topo.funcao);
      const comChamada = [...andares.slice(0, -1), { ...andares[andares.length - 1], texto: e.antes.replace('\u0000', titulo) }];
      const simples = args.filter((v) => !ehRef(v.valor));
      andares = [...comChamada.slice(0, -1), { ...comChamada[comChamada.length - 1], texto: e.vao }, { funcao: topo.funcao, titulo, texto: simples.map((v) => `${v.nome} = ${v.valor.texto}`).join('  ') }];
      const recursiva = a.quadros[a.quadros.length - 1]?.funcao === topo.funcao;
      const com = lista(simples.map((v) => `${v.nome} = ${v.valor.texto}`));
      contagem.chama++;
      caminho = [];
      por(k, 'chama', em(k + 1), 1500, [
        recursiva ? `${comChamada[comChamada.length - 1].titulo} precisa do valor de ${titulo}. ` : `O programa chama ${titulo}. `,
        recursiva ? 'Desce um andar, e a conta de cima fica esperando.' : com ? `Começa com ${com}.` : '',
      ], { marco: 'chamada' });
      continue;
    }

    if (voltou) {
      const devolve = trecho.replace(/;$/, '').replace(/^retorna\s*/, '');
      const voltas = b.voltas || [];
      const dentro = andares[andares.length - 1];
      // o valor que a chamada mais de dentro devolve, dito pela conta de quem chamou
      const chamadaEm = (c: Conta | undefined, t: string) => c?.partes.find((x) => x.texto.startsWith(`${t}(`));
      const primeiro = chamadaEm(voltas[0], dentro.funcao)?.valor;
      if (primeiro !== undefined) {
        andares = [...andares.slice(0, -1), { ...dentro, texto: primeiro }];
        const achou = primeiro === 'verdadeiro' ? 'Achou. ' : '';
        por(k, 'devolve', { ...estado, andares }, 900, [`${achou}${dentro.titulo} devolve ${primeiro}.`, devolve === primeiro || !dentro.titulo.includes('(') ? '' : ''], { marco: 'retorno' });
      }
      voltas.forEach((c, i) => {
        const deCima = andares[andares.length - 2];
        const saiu = andares[andares.length - 1];
        if (!deCima) return;
        const v = chamadaEm(c, saiu.funcao)?.valor ?? '';
        devolvidos = [...devolvidos, `${saiu.titulo} = ${v}`];
        const cheio = deCima.texto.replace(VAO, v);
        const conta = contaDe(c.partes, { ...a, quadros: a.quadros.slice(0, c.fundo) });
        const resolvida = conta && !conta.compara ? conta.conta : undefined;
        const ultima = i === voltas.length - 1;
        andares = [...andares.slice(0, -2), { ...deCima, texto: resolvida ? resolvida.valor : cheio }];
        const passo = { ...a, quadros: a.quadros.slice(0, andares.length) };
        const alt = resolvida && alternativas(resolvida.valor, [v, resolvida.esq.valor, String(Number(resolvida.esq.valor) + Number(v))]);
        por(k, 'volta', ultima ? em(k + 1, { saida: a.saida }) : { ...estado, passo, andares }, 1500, resolvida
          ? [`O ${v} sobe para ${deCima.titulo}, que estava esperando. `, `${resolvida.esq.valor} ${VEZES[resolvida.op] || resolvida.op} ${resolvida.dir.valor} dá ${resolvida.valor}.`]
          : [`${saiu.titulo} terminou, e ${v} volta para quem chamou.`, ''],
        { conta: resolvida, linha: c.linha, trecho: pedaco(textoDaLinha(linhas, c.linha), c.coluna), marco: 'retorno', pergunta: alt ? { texto: `Quanto dá ${resolvida!.esq.valor} ${VEZES[resolvida!.op] || resolvida!.op} ${resolvida!.dir.valor}?`, ...alt } : undefined });
      });
      if (!voltas.length) andares = andares.slice(0, b.quadros.length);
    }

    // a conta que a linha fez
    const c = !voltou ? b.contas.find((x) => x.linha === a.linha) : undefined;
    const feita = c && contaDe(c.partes, a);
    const deControle = /^(se|enquanto|senao se)\b/.test(trecho);
    if (feita && feita.compara && deControle) {
      const { esq, op, dir, valor } = feita.conta;
      const nulo = dir.valor === 'nulo' || esq.valor === 'nulo';
      const sim = valor === 'verdadeiro';
      // `enquanto atual != nulo` com objeto: só vale parar para olhar quando acaba
      if (nulo && sim) {
        estado = em(k + 1);
        continue;
      }
      if (!nulo) contagem.compara++;
      const texto = nulo ? 'Ainda tem para onde ir?' : `${esq.valor} ${EM_PALAVRAS[op]} ${dir.valor}?`;
      const depois = depoisDaComparacao(ps, k, sim, feita.conta, linhas);
      por(k, 'compara', em(k + 1), 1500, [`${texto} `, nulo ? 'Não. O caminho acabou.' : `${sim ? 'Sim' : 'Não'}.${depois}`], {
        conta: feita.conta,
        marco: 'comparação',
        segue: sim && !!trocaEm(ps, k + 1),
        pergunta: nulo ? undefined : { texto, opcoes: ['Sim', 'Não'], certa: sim ? 0 : 1 },
      });
      continue;
    }

    // uma troca: tira um, passa o outro, põe o que ficou fora
    if (!troca) {
      const t = trocaEm(ps, k);
      if (t) {
        troca = t;
        por(k, 'troca', em(k + 1), 800, [`Tira o ${literal(itens(a, t.id)![t.p], a)} do lugar e guarda em ${t.nome}.`, ''], { marco: 'troca' });
        contagem.troca++;
        continue;
      }
    } else {
      const v = itens(b, troca.id)!;
      if (troca.fase === 1) {
        troca = { ...troca, fase: 2 };
        por(k, 'troca', em(k + 1), 800, [`O ${literal(v[troca.p], b)} passa por baixo, para a posição ${troca.p}.`, '']);
      } else {
        const t = troca;
        const atual = pecas[t.id].slice();
        [atual[t.p], atual[t.q]] = [atual[t.q], atual[t.p]];
        pecas = { ...pecas, [t.id]: atual };
        troca = null;
        por(k, 'troca', em(k + 1), 900, [`O ${literal(v[t.q], b)} entra na posição ${t.q}. Trocados.`, '']);
      }
      continue;
    }

    // variáveis que mudaram
    const va = variaveisDe(a);
    for (const x of variaveisDe(b)) {
      if (voltou || !topo) break;
      const velha = va.find((v) => v.nome === x.nome);
      if (velha && mesmo(velha.valor, x.valor)) continue;
      const grade = ehRef(x.valor) ? b.desenhos.find((d) => d.id === x.valor.ref) : undefined;
      if (grade && !velha) {
        const matriz = grade.forma === 'matriz';
        const n = itens(b, grade.id)!.length;
        const col = matriz ? itens(b, grade.grade![0])!.length : 0;
        por(k, 'cria', em(k + 1), 1500, [matriz ? `${x.nome} é uma tabela de ${n} linhas e ${col} colunas.` : `${x.nome} guarda ${n} números, um em cada posição.`, ''], { marco: 'criação' });
      } else if (ehRef(x.valor) || (velha && ehRef(velha.valor))) {
        const indo = ehRef(x.valor) ? x.valor.ref : null;
        const deLa = velha && ehRef(velha.valor) ? velha.valor.ref : null;
        if (deLa === null) {
          por(k, 'anda', em(k + 1), 900, [indo === null ? `${x.nome} começa em nulo.` : `${x.nome} começa no ${literal(x.valor, b)}${Object.keys(b.montao).some((o) => filhosDe(b, Number(o)).includes(indo)) ? '' : ', no alto da árvore'}.`, ''], { alvo: { variavel: x.nome, objeto: indo ?? undefined } });
        } else {
          const lado = filhosDe(b, deLa).indexOf(indo);
          const campos = Object.entries(b.montao[String(deLa)]?.campos || {}).filter(([, v]) => v.tipo === 'nulo' || ehRef(v));
          const pelo = /\.(\w+)\s*;?$/.exec(trecho)?.[1] ?? campos[lado]?.[0] ?? '';
          const fora = alcance(b, deLa).size - 1 - alcance(b, indo ?? undefined).size;
          const direcao = pelo ? `Vai pela ${pelo}` : 'Anda';
          por(k, 'anda', em(k + 1), 1300, [
            indo === null ? `${direcao} do ${literal({ ref: deLa }, b)}, e lá não tem ninguém.` : `${direcao}, até o ${literal(x.valor, b)}. `,
            indo !== null && fora > 0 ? (fora === 1 ? 'Um nó não precisa mais ser olhado.' : `${fora} nós não precisam mais ser olhados.`) : '',
          ], { alvo: { variavel: x.nome, objeto: indo ?? undefined }, marco: 'descida' });
        }
      } else if (/^para\b/.test(trecho)) {
        const aponta = b.desenhos.some((d) => d.apontados?.some((z) => z.nome === x.nome));
        por(k, 'indice', em(k + 1), aponta ? 520 : 760, [`${x.nome} ${velha || x.valor.texto !== '0' ? 'vai para' : 'começa em'} ${x.valor.texto}.`, ''], { alvo: { variavel: x.nome }, marco: 'volta' });
      } else {
        const op = new RegExp(`^${x.nome}\\s*([+*/%-])=`).exec(trecho)?.[1];
        const parte = c?.partes[c.partes.length - 1];
        const fonte = /=\s*(.+?);?$/.exec(trecho)?.[1] ?? '';
        if (op && velha) {
          const dir: Operando = { valor: parte?.valor ?? fonte, nome: fonte, de: parte ? origem(parte.texto, a, c!.partes) : origem(fonte, a, []) };
          const conta = { esq: { valor: velha.valor.texto!, nome: x.nome, de: { variavel: x.nome } as Origem }, op, dir, valor: x.valor.texto! };
          if (dir.de && 'casa' in dir.de) juntadas = new Set([...juntadas, dir.de.casa.join(':')]);
          const alt = alternativas(conta.valor, [dir.valor, conta.esq.valor, String(Number(conta.valor) + 1)]);
          por(k, 'conta', em(k + 1), 1900, [`Pega o ${dir.valor} e junta em ${x.nome}. `, `${conta.esq.valor} ${VEZES[op] || op} ${dir.valor} dá ${conta.valor}.`], {
            conta,
            alvo: { variavel: x.nome },
            marco: 'mudança',
            pergunta: alt ? { texto: `Quanto ${x.nome} vai valer?`, ...alt } : undefined,
          });
        } else por(k, 'guarda', em(k + 1), 900, [velha ? `${x.nome} era ${velha.valor.texto} e agora é ${x.valor.texto}.` : `${x.nome} começa em ${x.valor.texto}.`, ''], { alvo: { variavel: x.nome }, marco: velha ? 'mudança' : null });
      }
    }

    if (b.saida.length > a.saida.length) {
      const t = b.saida.slice(a.saida.length).trim();
      const fora = voltou ? b.voltas?.[b.voltas.length - 1] : undefined;
      por(k, 'escreve', em(k + 1), 1300, [`O programa escreve: ${t}`, ''], { marco: 'escrita', ...(fora ? { linha: fora.linha, trecho: pedaco(textoDaLinha(linhas, fora.linha), fora.coluna) } : {}) });
    }
    if (saida.length === antesDaqui) estado = em(k + 1);
    else estado = { ...estado, passo: ps[k + 1], andares, troca, pecas, juntadas, saida: ps[k + 1].saida };
  }

  const u = ps.length - 1;
  const um = (n: number, s: string, p: string) => (n ? [`${n} ${n === 1 ? s : p}`] : []);
  const contas = [...um(contagem.compara, 'comparação', 'comparações'), ...um(contagem.troca, 'troca', 'trocas'), ...um(contagem.chama, 'chamada', 'chamadas')];
  por(u - 1, 'fim', em(u, { fim: true }), 1800, [`Fim do programa. `, contas.length ? `Foram ${lista(contas)}.` : ''], { marco: 'fim', linha: 0, trecho: [0, 0] });
  return saida;

  function nomeDoAluno(p: Passo, v: Valor) {
    return variaveisDe(p).find((x) => mesmo(x.valor, v))?.nome ?? 'objeto';
  }
}

/** O que a resposta quer dizer, quando os passos seguintes mostram. */
function depoisDaComparacao(ps: Passo[], k: number, sim: boolean, conta: { esq: Operando; dir: Operando }, linhas: string[]): string {
  // a linha seguinte já anda para um dos lados
  const [antes, depois] = [ps[k + 1], ps[k + 2]];
  const pelo = depois && antes.quadros.length === depois.quadros.length ? /^\s*(\w+)\s*=\s*\1\.(\w+)\s*;/.exec((linhas[antes.linha - 1] || '').slice(antes.coluna - 1)) : null;
  if (pelo) return ` Então vai pela ${pelo[2]}.`;
  if (!sim) return '';
  if (trocaEm(ps, k + 1)) return ' Então eles trocam de lugar.';
  const [a, b, c] = [ps[k], ps[k + 1], ps[k + 2]];
  const { esq, dir } = conta;
  // os dois lados são a linha e a coluna da mesma tabela
  if (esq.de && 'indice' in esq.de && dir.de && 'indice' in dir.de) {
    const [i, j] = [esq.de.indice, dir.de.indice];
    const eixo = (n: string) => a.desenhos.find((d) => d.forma === 'matriz')?.apontados?.find((x) => x.nome === n)?.eixo;
    if (esq.valor === dir.valor && eixo(i) !== undefined && eixo(j) !== undefined && eixo(i) !== eixo(j)) return ' A linha e a coluna têm o mesmo número.';
  }
  // numa função que se chama, esta chamada termina sem chamar de novo
  const n = a.quadros.length;
  const nome = a.quadros[n - 1]?.funcao;
  if (n > 2 && a.quadros[n - 2].funcao === nome && b.quadros.length === n && c && c.quadros.length < n) return ' Aqui não precisa chamar de novo.';
  return '';
}
