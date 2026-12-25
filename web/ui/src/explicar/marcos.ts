// Os marcos de uma execução: de 3 a 9 momentos com nome simples, tirados dos
// acontecimentos que a cena já mostra. A execução vira uma árvore (chamadas,
// laços, voltas), e a parte maior se divide primeiro, até ter momentos
// bastantes. Nada aqui sabe o nome do algoritmo: o que dá nome a um marco é o
// que mudou ali.
import type { Acontecimento } from '../imersivo/acontecimentos';
import { resumo } from '../paineis/usosDaGrade';
import { ehRef, linhasDe, mesmo, variaveisDe, type Passo, type Rastro, type Valor } from '../imersivo/rastro';

export interface Marco {
  /** O primeiro e o último acontecimento do marco. */
  de: number;
  ate: number;
  /** O acontecimento que dá nome a ele: é para lá que a cena vai. */
  em: number;
  nome: string;
  linha: number;
  arquivo?: string;
}

const MAXIMO = 9;
/** Com esta quantidade já dá para contar a história: só uma parte bem maior que as outras ainda se divide. */
const BASTAM = 5;

// ===== o código em blocos ========================================================================

interface Bloco {
  tipo: 'laco' | 'funcao' | 'outro';
  /** Onde começa o cabeçalho, onde o corpo abre e onde acaba: linha × 10⁴ + coluna. */
  ini: number;
  abre: number;
  fecha: number;
  fim: number;
  pai: Bloco | null;
  cabeca: string;
}
const lugar = (linha: number, coluna: number) => linha * 1e4 + Math.min(coluna, 9999);

/** Os blocos de um arquivo, de chaves ou de palavras (`faca ... fimpara`), com o que está escrito antes de cada um. */
export function blocosDe(linhas: string[]): Bloco[] {
  const todos: Bloco[] = [];
  let atual: Bloco | null = null;
  let texto = '';
  let comeco = 0;
  let comentario = false;
  linhas.forEach((l, n) => {
    let aspas = '';
    if (!comentario && /^\s*(para|enquanto|repita|faca|se|senao|funcao|procedimento|classe|escolha|tente)(?![\p{L}\d_])/u.test(l)) texto = '';
    for (let i = 0; i < l.length; i++) {
      const c = l[i];
      if (comentario) {
        if (c === '*' && l[i + 1] === '/') [comentario, i] = [false, i + 1];
        continue;
      }
      if (aspas) {
        if (c === '\\') i++;
        else if (c === aspas) aspas = '';
        continue;
      }
      if (c === '"') {
        aspas = c;
        texto += '"';
        continue;
      }
      if (c === '/' && l[i + 1] === '/') break;
      if (c === '/' && l[i + 1] === '*') {
        comentario = true;
        continue;
      }
      if (!texto.trim() && c.trim()) comeco = lugar(n + 1, i + 1);
      const palavra = /[\p{L}]/u.test(c) && !/[\p{L}\d_.]/u.test(l[i - 1] ?? '') ? /^[\p{L}]+/u.exec(l.slice(i))![0] : '';
      const emChaves = /^\s*\{/.test(l.slice(i + palavra.length));
      if (!emChaves && ((/^(faca|faça)$/.test(palavra) && /^(para|enquanto)\b/.test(texto.trim())) || (palavra === 'repita' && !texto.trim()))) {
        atual = { tipo: 'laco', ini: comeco, abre: lugar(n + 1, i + palavra.length), fecha: Infinity, fim: Infinity, pai: atual, cabeca: texto.trim() || 'repita' };
        todos.push(atual);
        [texto, i] = ['', i + palavra.length - 1];
        continue;
      }
      if (atual && atual.tipo === 'laco' && (/^(fimpara|fimenquanto)$/.test(palavra) || (/^(ate|até)$/.test(palavra) && !texto.trim() && atual.cabeca === 'repita' && l[(atual.abre % 1e4) - 1] !== '{'))) {
        [atual.fecha, atual.fim] = [lugar(n + 1, i + 1), palavra.startsWith('fim') ? lugar(n + 1, i + 1) : lugar(n + 1, 9999)];
        [atual, texto, i] = [atual.pai, '', i + palavra.length - 1];
        continue;
      }
      if (c === '{') {
        const cabeca = texto.trim();
        const tipo = /^(para|enquanto|repita|faca|faz)\b/.test(cabeca) ? 'laco' : /=>$|^(?:[\p{L}]+\s+)*?(funcao|construtor|metodo)\b/u.test(cabeca) || (atual && /^classe\b|\bclasse\b/.test(atual.cabeca)) ? 'funcao' : 'outro';
        const b: Bloco = { tipo, ini: cabeca ? comeco : lugar(n + 1, i + 1), abre: lugar(n + 1, i + 1), fecha: Infinity, fim: Infinity, pai: atual, cabeca };
        todos.push(b);
        atual = b;
        texto = '';
      } else if (c === '}') {
        if (atual) {
          atual.fecha = lugar(n + 1, i + 1);
          // `} enquanto (x);` e `} ate x;`: a pergunta do fim também é do laço
          atual.fim = atual.tipo === 'laco' && /^(repita|faca|faz)\b/.test(atual.cabeca) ? lugar(n + 1, 9999) : atual.fecha;
          atual = atual.pai;
        }
        texto = '';
      } else if (c === ';' && !/^para\s*\(/.test(texto.trim())) texto = '';
      else texto += c;
    }
    texto += ' ';
  });
  return todos;
}

// ===== a execução em árvore =====================================================================

interface No {
  tipo: 'raiz' | 'chamada' | 'laco' | 'volta' | 'trecho' | 'desce' | 'base' | 'sobe';
  /** Acontecimentos e partes, na ordem em que vieram. */
  itens: (number | No)[];
  /** A primeira volta e a última que ficaram juntas aqui. */
  volta?: [number, number];
  laco?: No;
  /** Num laço: já saiu dele. */
  fechado?: boolean;
  funcao?: string;
  titulo?: string;
  cabeca?: string;
  /** Numa volta: o corpo do laço rodou, e não só a pergunta. */
  temCorpo?: boolean;
  /** A volta de fora de onde este pedaço saiu: `Primeira volta`. */
  dentroDe?: string;
  peso: number;
}
const no = (tipo: No['tipo'], mais: Partial<No> = {}): No => ({ tipo, itens: [], peso: 0, ...mais });

interface Quadro {
  no: No;
  abertos: { bloco: Bloco; laco: No; volta: No; noCorpo: boolean; antes: Set<string> }[];
}

function arvoreDe(evs: Acontecimento[], passos: Passo[], linhas: (arquivo?: string) => string[]): No {
  const blocos = new Map<string | undefined, Bloco[]>();
  const cadeias = new Map<string, Bloco[]>();
  /** Os laços em volta de um lugar do código, do de fora para o de dentro, sem sair da função. */
  const lacosEm = (p: Passo): Bloco[] => {
    const chave = `${p.arquivo}:${p.linha}:${p.coluna}`;
    let r = cadeias.get(chave);
    if (r) return r;
    if (!blocos.has(p.arquivo)) blocos.set(p.arquivo, blocosDe(linhas(p.arquivo)));
    const x = lugar(p.linha, p.coluna);
    r = [];
    let dentro: Bloco | null = null;
    for (const b of blocos.get(p.arquivo)!) if (b.ini <= x && x <= b.fim && (!dentro || b.ini >= dentro.ini)) dentro = b;
    for (let b = dentro; b && b.tipo !== 'funcao'; b = b.pai) if (b.tipo === 'laco') r.unshift(b);
    cadeias.set(chave, r);
    return r;
  };
  const raiz = no('raiz', { fechado: true });
  let pilha: Quadro[] = [{ no: raiz, abertos: [] }];
  const topo = () => pilha[pilha.length - 1];
  const onde = (q: Quadro) => (q.abertos.length ? q.abertos[q.abertos.length - 1].volta : q.no);

  const andar = (p: Passo) => {
    const q = topo();
    if (p.quadros[p.quadros.length - 1]?.funcao === 'anônima' && q.no.tipo === 'chamada') return;
    const x = lugar(p.linha, p.coluna);
    const quais = lacosEm(p);
    let i = 0;
    while (i < q.abertos.length && i < quais.length && q.abertos[i].bloco === quais[i]) i++;
    // o laço que ficou para trás acabou
    while (q.abertos.length > i) q.abertos.pop()!.laco.fechado = true;
    for (; i < quais.length; i++) {
      const bloco = quais[i];
      const laco = no('laco', { cabeca: bloco.cabeca });
      onde(q).itens.push(laco);
      const volta = no('volta', { volta: [1, 1], laco });
      laco.itens.push(volta);
      q.abertos.push({ bloco, laco, volta, noCorpo: false, antes: new Set(variaveisDe(p).map((v) => v.nome)) });
      nomesDeFora.set(laco, q.abertos[q.abertos.length - 1].antes);
    }
    const u = q.abertos[q.abertos.length - 1];
    if (!u) return;
    // quem está num laço de dentro está no corpo dos de fora
    for (const a of q.abertos.slice(0, -1)) a.noCorpo = true;
    const noCorpo = x > u.bloco.abre && x < u.bloco.fecha;
    const fim = x > u.bloco.fecha;
    // volta nova: do corpo para o cabeçalho ou, quando a pergunta é no fim, dela para o corpo
    if (/^(repita|faca|faz)\b/.test(u.bloco.cabeca) ? noCorpo && u.noCorpo === false && u.volta.itens.length > 0 : !noCorpo && !fim && u.noCorpo) {
      const n = u.volta.volta![1] + 1;
      u.volta = no('volta', { volta: [n, n], laco: u.laco });
      u.laco.itens.push(u.volta);
    }
    u.noCorpo = noCorpo;
    u.volta.temCorpo ||= noCorpo;
    for (const a of q.abertos.slice(0, -1)) a.volta.temCorpo = true;
  };

  const descer = (quantos: number) => {
    while (pilha.length > Math.max(1, quantos)) {
      for (const a of topo().abertos) a.laco.fechado = true;
      pilha = pilha.slice(0, -1);
    }
  };
  let e = 0;
  for (let k = 0; k < passos.length && e < evs.length; k++) {
    if (passos[k].quadros.length === pilha.length) andar(passos[k]);
    for (; e < evs.length && evs[e].k <= k; e++) {
      const ev = evs[e];
      if (ev.tipo === 'chama') {
        const andares = ev.para.andares;
        const a = andares[andares.length - 1];
        const novo = no('chamada', { funcao: a.funcao, titulo: a.titulo, fechado: false });
        descer(andares.length - 1);
        onde(topo()).itens.push(novo);
        novo.itens.push(e);
        pilha = [...pilha, { no: novo, abertos: [] }];
      } else {
        onde(topo()).itens.push(e);
        if (ev.tipo === 'volta') descer(ev.para.andares.length);
      }
    }
    const prox = passos[k + 1];
    if (prox) descer(prox.quadros.length);
  }
  const pesar = (n: No): number => {
    n.itens = n.itens.filter((x) => typeof x === 'number' || pesar(x) > 0);
    // a última olhada no cabeçalho, sem corpo, é da volta de antes
    if (n.tipo === 'laco' && n.itens.length > 1) {
      const [p, u] = n.itens.slice(-2) as [No, No];
      if (!u.temCorpo) {
        p.itens.push(...u.itens);
        p.peso += u.peso;
        n.itens.pop();
      }
    }
    return (n.peso = n.itens.reduce<number>((t, x) => t + (typeof x === 'number' ? 1 : x.peso), 0));
  };
  pesar(raiz);
  return raiz;
}
/** Os nomes que já existiam quando o laço começou. */
const nomesDeFora = new WeakMap<No, Set<string>>();

const primeiro = (n: No): number => (typeof n.itens[0] === 'number' ? n.itens[0] : primeiro(n.itens[0]));
const ultimo = (n: No): number => {
  const x = n.itens[n.itens.length - 1];
  return typeof x === 'number' ? x : ultimo(x);
};

// ===== o que importa num pedaço ==================================================================

const valorCurto = (v: Valor | undefined, p: Passo): string => {
  if (!v) return '';
  if (!ehRef(v)) return v.texto ?? 'nulo';
  const c = p.montao[String(v.ref)];
  if (c?.itens) return resumo(v, p.montao);
  const campo = Object.values(c?.campos ?? {}).find((x) => !ehRef(x) && x.tipo !== 'nulo');
  return campo?.texto ?? c?.classe ?? 'objeto';
};
const cortar = (s: string, n: number) => (s.length > n ? `${s.slice(0, n - 1).trimEnd()}…` : s);
/** Um nome do código fica como está escrito: só as palavras começam com maiúscula. */
const maiuscula = (s: string) => (/^(trocou|achou|foi|criou|escreveu|chamou|guardou|somou|acrescentou|adicionou|removeu|nada|todos|o|a|os|as|em|saiu|entrou|pulou) (?!(foi|ficou|era|é|agora|passou|começou|continuou|devolveu) )/.test(s) ? s[0].toUpperCase() + s.slice(1) : s);
const lista = (xs: string[]) => (xs.length < 2 ? xs.join('') : `${xs.slice(0, -1).join(', ')} e ${xs[xs.length - 1]}`);
/** Um vetor inteiro, quando ele cabe num nome. */
const porInteiro = (v: Valor, montao: Passo['montao']): string => {
  const o = montao[String(v.ref)];
  if (o?.classe) return '';
  const t = o?.tipo === 'vetor' && o.itens!.length <= 12 && o.itens!.every((x) => !ehRef(x)) ? `[${o.itens!.map((x) => x.texto).join(', ')}]` : resumo(v, montao);
  return t.length <= 46 && !t.includes('…') ? t : '';
};
/** A frase até o primeiro ponto que fecha uma oração. */
const oracao = (s: string) => /^(.*?[.!?])(?:\s|$)/.exec(s.trim())?.[1]?.replace(/\.$/, '') ?? s.trim();

const donoDaFrase = (e: Acontecimento) => (e.alvo?.variavel ? '' : (/^([\p{L}_][\p{L}\d_]*)(?=[[.]|$)/u.exec(e.alvo?.onde ?? '')?.[1] ?? ''));

/** As frases da cena que começam com o verbo, ditas no passado: `Adiciona 3 em v` vira `adicionou 3 em v`. */
const NO_PASSADO: Record<string, string> = { Cria: 'criou', Adiciona: 'adicionou', Remove: 'removeu', Acrescenta: 'acrescentou', Soma: 'somou', Guarda: 'guardou', Troca: 'trocou', Escreve: 'escreveu', Em: 'em' };
const passado = (s: string) => s.replace(/^\p{Lu}\p{L}*(?= )/u, (p) => NO_PASSADO[p] ?? p).replace(/^Os valores de (\S+) mudam/, 'os valores de $1 mudaram').replace(/^([^\s"]+) (passa a|recebe o|começa com) /, (_, x: string, v: string) => `${x} ${v === 'passa a' ? 'passou a' : v === 'recebe o' ? 'recebeu o' : 'começou com'} `);

/** O que cada acontecimento conta de novo para a história, de 0 a 10. */
class Peso {
  private nomes: Set<string>;
  /** `i = i + 1` num laço que pergunta por `i`: só faz o laço andar. */
  private soAnda = new Set<number>();
  constructor(private evs: Acontecimento[], linhas: (arquivo?: string) => string[]) {
    // o que o programa escreve ou devolve é o resultado dele
    const saidas = new Set<string>();
    for (const e of evs) if (e.tipo === 'escreve' || e.tipo === 'devolve') saidas.add(`${e.arquivo ?? ''}\n${e.linha}`);
    this.nomes = new Set([...saidas].flatMap((x) => {
      const [arquivo, linha] = x.split('\n');
      return (linhas(arquivo || undefined)[Number(linha) - 1] ?? '').replace(/"(?:[^"$]|\$(?!\{))*"/g, '').match(/[\p{L}_][\p{L}\d_]*/gu) ?? [];
    }));
  }

  /** Marca o que só faz andar o laço de cada volta. */
  marcarPassos(i: number, cabeca: string) {
    const e = this.evs[i];
    const v = e.alvo?.variavel;
    if (!v || !/^(conta|guarda)$/.test(e.tipo) || e.alvo!.era === undefined) return;
    if (!new RegExp(`(^|[^\\p{L}\\d_])${v}([^\\p{L}\\d_]|$)`, 'u').test(cabeca)) return;
    const novo = variaveisDe(e.para.passo).find((x) => x.nome === v)?.valor.texto;
    // `inicio = meio + 1` escolhe um lugar novo: só conta como andar quem soma nele mesmo
    if (e.conta && e.conta.esq.nome !== v) return;
    if (Math.abs(Number(novo) - Number(e.alvo!.era)) === 1 || (e.conta && /^[+-]$/.test(e.conta.op) && /^\d/.test(e.conta.dir.nome))) this.soAnda.add(i);
  }

  /** `raras`: de quantas voltas em quantas o nome muda; `fora`: os nomes de antes do laço. */
  de(i: number, frequencia?: Map<string, number>, fora?: Set<string>): number {
    const e = this.evs[i];
    const nome = this.nomeDe(i);
    const freq = nome ? (frequencia?.get(nome) ?? 0) : 0;
    const raro = frequencia ? 2.5 * (1 - freq) : 0;
    switch (e.tipo) {
      case 'fim': case 'erro': case 'pede': return 12;
      case 'troca': return e.marco === 'troca' ? 9 : 0.4;
      case 'permuta': return 9;
      case 'escreve': return 5.5;
      case 'nasce': return 4;
      case 'muda': return 7 + raro / 2 + (this.nomes.has(this.dono(i)) ? 1 : 0);
      case 'conta': case 'guarda': case 'anda': case 'volta': {
        if (e.tipo === 'volta' || (e.tipo === 'conta' && !e.alvo)) return e.tipo === 'volta' && e.valor && !/^(falso|nulo)$/.test(e.valor) ? 4.5 : 2;
        if (e.alvo?.era !== undefined && / continua[ ,]/.test(e.frase[0])) return 0.5;
        // uma casa ou um campo de objeto
        if (!e.alvo?.variavel) return 7 + raro / 2 + (this.nomes.has(this.dono(i)) ? 1 : 0);
        const v = e.alvo.variavel;
        const nova = e.alvo.era === undefined && e.tipo !== 'anda';
        const resultado = this.nomes.has(v) ? 1.5 : 0;
        // `i = i + 1` só faz o laço andar
        if (this.soAnda.has(i)) return 1;
        // um contador que sobe toda vez conta pouco
        if (e.conta && /^[+-]$/.test(e.conta.op) && e.conta.dir.nome === '1' && e.conta.esq.nome === v && (!frequencia || freq > 0.9)) return 2.6;
        if (fora && !fora.has(v)) return 1.5 + (nova ? 0 : 1);
        if ((nova && !fora) || (e.tipo === 'anda' && !variaveisDe(e.de.passo).some((x) => x.nome === v))) return 1 + resultado;
        // uma posição que anda diz menos do que um valor guardado
        const posicao = e.para.passo.desenhos.some((d) => d.apontados?.some((a) => a.nome === v));
        return (e.tipo === 'anda' || posicao ? 4 : 5.5) + raro + resultado;
      }
      case 'cria': return 2;
      case 'devolve': return e.valor && !/^(falso|nulo)$/.test(e.valor) ? 5 : 3;
      case 'chama': return 2;
      case 'compara': case 'decide': return e.vale || e.conta?.valor === 'verdadeiro' ? 1.6 : 1;
      default: return 0.5;
    }
  }

  /** O nome da estrutura que mudou: `dist` em `dist[3] era 9...`. */
  dono(i: number): string {
    return donoDaFrase(this.evs[i]);
  }

  nomeDe(i: number): string | undefined {
    const a = this.evs[i].alvo;
    return a?.variavel ?? (a?.pecas?.length ? `#${a.pecas[0].split(':').slice(0, 2).join(':')}` : undefined);
  }
}

// ===== os nomes ==================================================================================

const ORDINAIS = ['', 'Primeira', 'Segunda', 'Terceira', 'Quarta', 'Quinta', 'Sexta', 'Sétima', 'Oitava', 'Nona', 'Décima'];

/** O que um acontecimento fez, dito como passado e em poucas palavras. */
export function dizerAcontecimento(evs: Acontecimento[], i: number): string {
  const e = evs[i];
  const frase = e.frase.join('').trim();
  const v = e.alvo?.variavel;
  switch (e.tipo) {
    case 'troca': {
      const t = e.para.troca ?? e.de.troca;
      const itens = t && e.de.passo.montao[String(t.id)]?.itens;
      return itens ? `trocou o ${cortar(valorCurto(itens[t!.p], e.de.passo), 16)} com o ${cortar(valorCurto(itens[t!.q], e.de.passo), 16)}` : oracao(frase);
    }
    case 'permuta': {
      const m = /^(.+) e (.+) trocam de lugar/.exec(frase);
      return m ? `trocou ${m[1][0].toLowerCase()}${m[1].slice(1)} com ${m[2]}` : oracao(frase);
    }
    case 'conta': case 'guarda': {
      if (!e.alvo) return cortar(oracao(e.frase[1] || frase), 60);
      const nome = v ?? e.alvo.onde;
      const novo = v ? variaveisDe(e.para.passo).find((x) => x.nome === v)?.valor.texto : (e.conta?.valor ?? /(?:agora é|começa com o valor|continua(?: com o valor)?) (.+)\.$/.exec(frase)?.[1]);
      if (!nome || novo === undefined) return cortar(passado(oracao(frase)), 60);
      // `se v[i] > maior { maior = v[i]; }`: quem veio passou no teste contra o que estava guardado
      const c = evs[i - 1]?.conta;
      if (v && c && evs[i - 1].tipo === 'compara' && c.valor === 'verdadeiro' && /^[<>]=?$/.test(c.op)) {
        const [guardado, veio] = c.dir.nome === v ? [c.dir, c.esq] : c.esq.nome === v ? [c.esq, c.dir] : [];
        if (guardado && veio!.valor === novo && guardado.valor !== novo && /^-?\d/.test(novo)) return `achou um valor ${(c.op[0] === '>') === (guardado === c.dir) ? 'maior' : 'menor'}: ${cortar(novo, 20)}`;
      }
      const era = e.alvo.era;
      // um texto que cresce: só o que entrou
      const [dentro, fora] = [novo, era ?? ''].map((x) => /^"(.*)"$/.exec(x)?.[1]);
      if (fora && dentro && dentro.length > fora.length && dentro.startsWith(fora)) return `acrescentou "${cortar(dentro.slice(fora.length), 24)}" no fim de ${cortar(nome, 32)}`;
      const tinha = !!v && variaveisDe(e.de.passo).some((x) => x.nome === v);
      return era === undefined ? `${cortar(nome, 32)} ${tinha || !v ? 'ficou com o valor' : 'começou com o valor'} ${cortar(novo, 28)}` : era === novo ? `${cortar(nome, 32)} continuou com o valor ${cortar(novo, 28)}` : `${cortar(nome, 32)} foi de ${cortar(era, 18)} para ${cortar(novo, 18)}`;
    }
    case 'escreve': return `escreveu ${cortar(frase.replace(/^O programa (escreve:?|pula) /, ''), 40)}`;
    case 'volta': case 'devolve': {
      const t = e.de.andares[e.de.andares.length - 1]?.titulo;
      return e.valor !== undefined && t ? `${cortar(t, 30)} devolveu ${cortar(e.valor, 20)}` : cortar(oracao(frase), 60);
    }
    case 'chama': return `chamou ${cortar(e.para.andares[e.para.andares.length - 1]?.titulo ?? '', 40)}`;
    case 'compara': case 'decide': return cortar(`${e.pergunta?.texto ?? oracao(frase)} ${e.vale || e.conta?.valor === 'verdadeiro' ? 'Sim' : 'Não'}`, 60);
    // `p apontava para o 3 e agora aponta para o 4`: o fim já diz
    case 'anda': return cortar(oracao(frase).replace(/^(\S+) apontava para .+ e agora aponta para /, '$1 passou a apontar para ').replace(/^(\S+) vai para a (esquerda|direita) e agora aponta para /, '$1 foi para a $2, até ').replace(/^(\S+) (?:agora )?aponta para /, '$1 passou a apontar para ').replace(/^(Pelo campo \S+ )?(\S+) agora aponta para /, '$2 passou a apontar para '), 60);
    // `Em isto, topo foi de 2 para 1: "(" saiu da pilha, mas...`: a primeira parte já diz
    case 'muda': return cortar(passado(oracao(frase)).replace(/^em isto, |^isto\./, '').replace(/, (mas|e continua) .*$/, ''), 60);
    default: return cortar(passado(oracao(frase)), 60);
  }
}

/**
 * O que chegou ao lugar em que fica até o fim do programa, em cada volta. Só
 * quando o laço muda valores de lugar e deixa o vetor como ele termina: nos
 * outros, "já está no lugar" seria mentira.
 */
function noLugar(laco: No, voltas: No[], evs: Acontecimento[]): { id: string; voltas: string[][] } | null {
  if (voltas.length < 2) return null;
  const fimDeTudo = evs[evs.length - 1].para.passo.montao;
  const fins = voltas.map((v) => evs[ultimo(v)].para.passo.montao);
  const antes = evs[primeiro(laco)].de.passo.montao;
  const final = fins[fins.length - 1];
  const texto = (v: Valor) => (ehRef(v) ? `#${v.ref}` : (v.texto ?? 'nulo'));
  for (const id in final) {
    const [a, z] = [antes[id]?.itens, final[id].itens];
    if (!a || !z || a === z || z.length < 3 || z.length > 400 || a.length !== z.length) continue;
    if (!fimDeTudo[id]?.itens || fimDeTudo[id].itens!.length !== z.length || fimDeTudo[id].itens!.some((x, i) => texto(x) !== texto(z[i]))) continue;
    if (a.every((x, i) => texto(x) === texto(z[i])) || a.map(texto).sort().join('\n') !== z.map(texto).sort().join('\n')) continue;
    const parados = z.map(() => 0);
    fins.forEach((m, n) => m[id]?.itens?.forEach((x, i) => {
      if (texto(x) !== texto(z[i])) parados[i] = n + 1;
    }));
    const chegou = voltas.map((_, n) => z.flatMap((x, i) => (parados[i] === n && (n > 0 || texto(a[i]) !== texto(x)) ? [valorCurto(x, evs[ultimo(voltas[n])].para.passo)] : [])));
    return { id, voltas: chegou };
  }
  return null;
}

// ===== a divisão =================================================================================

/** Junta vizinhos, os menores primeiro, até sobrarem `n`. */
function juntarVizinhos(partes: No[], n: number, piso: number): No[] {
  const xs = partes.slice();
  while (xs.length > 1) {
    let melhor = 0;
    for (let i = 1; i + 1 < xs.length; i++) if (xs[i].peso + xs[i + 1].peso < xs[melhor].peso + xs[melhor + 1].peso) melhor = i;
    const [a, b] = [xs[melhor], xs[melhor + 1]];
    if (xs.length <= n && Math.min(a.peso, b.peso) >= piso) break;
    xs.splice(melhor, 2, no('trecho', { itens: [...(a.tipo === 'trecho' ? a.itens : [a]), ...(b.tipo === 'trecho' ? b.itens : [b])], peso: a.peso + b.peso }));
  }
  return xs;
}

export function marcosDe(evs: Acontecimento[], passos: Passo[], r: Pick<Rastro, 'codigo' | 'arquivos'>): Marco[] {
  if (evs.length < 2) return [];
  const linhas = linhasDe(r);
  const raiz = arvoreDe(evs, passos, linhas);
  const peso = new Peso(evs, linhas);
  const inteira = evs[evs.length - 1].tipo === 'fim' && !!evs[evs.length - 1].para.fim;
  const nomesProntos = new Map<No, string>();
  const marcarPassos = (n: No, cabeca: string) => n.itens.forEach((x) => (typeof x === 'number' ? cabeca && peso.marcarPassos(x, cabeca) : marcarPassos(x, x.tipo === 'laco' ? x.cabeca! : x.tipo === 'chamada' ? '' : cabeca)));
  marcarPassos(raiz, '');

  const folhas = (n: No, f: (i: number) => void) => n.itens.forEach((x) => (typeof x === 'number' ? f(x) : folhas(x, f)));
  const frequencias = new Map<No, Map<string, number>>();
  /** Em que parte das voltas cada nome muda. */
  const frequencia = (laco: No) => {
    let m = frequencias.get(laco);
    if (m) return m;
    m = new Map();
    const voltas = laco.itens as No[];
    for (const v of voltas) {
      const daqui = new Set<string>();
      folhas(v, (i) => {
        const n = /^(conta|guarda|muda|anda)$/.test(evs[i].tipo) ? peso.nomeDe(i) : undefined;
        if (n) daqui.add(n);
      });
      for (const n of daqui) m.set(n, (m.get(n) ?? 0) + 1 / voltas.length);
    }
    frequencias.set(laco, m);
    return m;
  };
  /** O acontecimento que mais conta num pedaço: no empate, o último. */
  const destaque = (n: No): [number, number] => {
    let melhor: [number, number] = [ultimo(n), -1];
    const laco = n.laco;
    const [f, fora] = laco ? [frequencia(laco), nomesDeFora.get(laco)] : [];
    const olhar = (x: No, desce: number) => x.itens.forEach((i) => {
      if (typeof i !== 'number') return olhar(i, desce + (i.tipo === 'chamada' ? 1.5 : i.tipo === 'laco' ? 0.3 : 0));
      const p = peso.de(i, f, fora) - desce;
      if (p >= melhor[1]) melhor = [i, p];
    });
    olhar(n, 0);
    return melhor;
  };

  /** Quase tudo ali é uma chamada só. */
  const chamadaForte = (n: No): No | undefined => (n.tipo === 'chamada' ? n : n.tipo === 'trecho' ? n.itens.find((x): x is No => typeof x !== 'number' && x.tipo === 'chamada' && x.peso > n.peso * 0.6) : undefined);
  /** Uma função que se chama uma vez só, uma dentro da outra: desce, chega ao fim, volta. */
  const corrente = (n: No): No[] | null => {
    const elos = [n];
    for (;;) {
      const u = elos[elos.length - 1];
      const dentro: No[] = [];
      const ver = (x: No) => x.itens.forEach((i) => typeof i !== 'number' && (i.tipo === 'chamada' ? i.funcao === n.funcao && dentro.push(i) : ver(i)));
      ver(u);
      if (dentro.length !== 1) return dentro.length ? null : elos.length >= 4 ? elos : null;
      elos.push(dentro[0]);
    }
  };

  const partes = (n: No, vagas: number, piso: number): No[] => {
    if (n.tipo === 'chamada') {
      const elos = vagas >= 3 ? corrente(n) : null;
      if (elos) {
        const [desce, sobe] = [no('desce'), no('sobe')];
        const ultimoElo = elos[elos.length - 1];
        const separar = (x: No, alvo: No): void => {
          let passou = false;
          const ir = (y: No) => y.itens.forEach((i) => {
            if (i === alvo) passou = true;
            else if (typeof i === 'number') (passou ? depois : desce.itens).push(i);
            else if (i.tipo === 'chamada') (passou ? depois : desce.itens).push(i);
            else ir(i);
          });
          const depois: (number | No)[] = [];
          ir(x);
          sobe.itens.unshift(...depois);
        };
        elos.slice(0, -1).forEach((x, i) => separar(x, elos[i + 1]));
        const pesar = (x: No) => (x.peso = x.itens.reduce<number>((t, i) => t + (typeof i === 'number' ? 1 : i.peso), 0));
        pesar(desce);
        pesar(sobe);
        const base = no('base', { itens: ultimoElo.itens, peso: ultimoElo.peso, titulo: ultimoElo.titulo });
        [desce.titulo, sobe.titulo] = [ultimoElo.titulo, n.titulo];
        return [desce, base, sobe].filter((x) => x.peso);
      }
    }
    if (n.tipo === 'laco') return voltasDe(n, vagas);
    // a descida e a volta da recursão já são um momento só
    if (/^(desce|base|sobe)$/.test(n.tipo)) return [n];
    if (n.tipo === 'volta' && n.itens.length === 1 && typeof n.itens[0] !== 'number') return partes(n.itens[0], vagas, piso);
    const xs: No[] = [];
    let solto: No | null = null;
    for (const i of n.itens) {
      if (typeof i === 'number') {
        if (!solto || evs[i].tipo === 'fim') xs.push((solto = no('trecho')));
        solto.itens.push(i);
        solto.peso++;
      } else {
        solto = null;
        xs.push(i);
      }
    }
    // só linhas em sequência: cada linha é uma parte, e as vizinhas se juntam
    if (xs.length === 1 && xs[0].tipo === 'trecho' && n.tipo !== 'volta' && xs[0].itens.every((x) => typeof x === 'number')) {
      const so = xs[0].itens as number[];
      if (so.length < 6) return xs;
      xs.pop();
      for (const i of so) {
        const u = xs[xs.length - 1];
        const antes = u && evs[u.itens[u.itens.length - 1] as number];
        if (u && antes.linha === evs[i].linha) [u.itens, u.peso] = [[...u.itens, i], u.peso + 1];
        else xs.push(no('trecho', { itens: [i], peso: 1 }));
      }
    }
    // uma pergunta sozinha é o começo do que vem depois; uma linha pulada ou uma volta sem valor, o fim do que veio antes
    for (let i = xs.length - 1; i >= 0 && xs.length > 1; i--) {
      const so = xs[i].tipo === 'trecho' && xs[i].itens.every((x) => typeof x === 'number') ? (xs[i].itens as number[]) : [];
      if (!so.length) continue;
      const antes = so.every((x) => (evs[x].tipo === 'escreve' && !evs[x].para.saida.slice(evs[x].de.saida.length).trim()) || (evs[x].tipo === 'volta' && evs[x].valor === undefined));
      const depois = so.every((x) => /^(compara|decide|indice)$/.test(evs[x].tipo));
      const alvo = antes && i > 0 ? i - 1 : depois && i + 1 < xs.length ? i + 1 : -1;
      if (alvo < 0) continue;
      const [a, b] = alvo < i ? [xs[alvo], xs[i]] : [xs[i], xs[alvo]];
      const outro = xs[alvo];
      xs.splice(Math.min(alvo, i), 2, alvo < i ? emVolta([], [outro], [b])[0] : emVolta([a], [outro], [])[0]);
    }
    // um laço ou uma chamada com quase tudo dentro: o que sobra em volta fica com o vizinho
    const juntos = juntarVizinhos(xs, vagas, piso);
    if (juntos.length > 1) return juntos;
    const g = xs.reduce((a, b) => (b.peso > a.peso ? b : a));
    if (g.tipo === 'trecho') return juntos;
    const dentro = partes(g, vagas, piso);
    if (dentro.length < 2) return juntos;
    return emVolta(xs.slice(0, xs.indexOf(g)), dentro, xs.slice(xs.indexOf(g) + 1));
  };
  /** O que sobra antes e depois fica com a primeira parte e com a última. */
  const emVolta = (antes: No[], ps: No[], depois: No[]): No[] => {
    const com = (x: No, a: No[], z: No[]): No => {
      if (!a.length && !z.length) return x;
      // um laço só guarda voltas
      if (x.tipo === 'laco') x = no('trecho', { itens: [x], peso: x.peso });
      const y = { ...x, itens: [...a.flatMap((q) => (q.tipo === 'trecho' ? q.itens : [q])), ...x.itens, ...z.flatMap((q) => (q.tipo === 'trecho' ? q.itens : [q]))], peso: x.peso + [...a, ...z].reduce((t, q) => t + q.peso, 0) };
      const nome = nomesProntos.get(x);
      if (nome) nomesProntos.set(y, nome);
      return y;
    };
    return ps.map((x, i) => com(x, i ? [] : antes, i === ps.length - 1 ? depois : []));
  };

  /** As voltas de um laço: as que não mudaram nada ficam com a seguinte, e as que sobram se juntam. */
  const voltasDe = (laco: No, vagas: number): No[] => {
    const voltas = laco.itens as No[];
    const chegaram = inteira ? noLugar(laco, voltas, evs) : null;
    const juntar = (vs: No[]): No => {
      if (vs.length === 1) return vs[0];
      return no('volta', { laco, volta: [vs[0].volta![0], vs[vs.length - 1].volta![1]], itens: vs.flatMap((v) => v.itens), peso: vs.reduce((t, v) => t + v.peso, 0) });
    };
    let grupos: No[][] = [];
    let quietas: No[] = [];
    voltas.forEach((v, n) => {
      const mexeu = chegaram ? true : destaque(v)[1] >= 4;
      if (mexeu) {
        // antes da primeira mudança, o que ficou quieto é caminho até ela
        grupos.push([...quietas, v]);
        quietas = [];
      } else quietas.push(v);
      if (n === voltas.length - 1 && quietas.length) grupos.push(quietas);
    });
    if (grupos.length > vagas) {
      // as primeiras voltas ensinam mais; o meio se junta, e a última fecha
      const inicio = vagas >= 6 ? 2 : 1;
      const fim = vagas >= 3 ? 1 : 0;
      const meio = grupos.slice(inicio, grupos.length - fim);
      const n = Math.max(1, vagas - inicio - fim);
      const novos = Array.from({ length: n }, (_, i) => meio.slice(Math.round((i * meio.length) / n), Math.round(((i + 1) * meio.length) / n)).flat()).filter((x) => x.length);
      grupos = [...grupos.slice(0, inicio), ...novos, ...grupos.slice(grupos.length - fim)];
    }
    return grupos.map((g) => {
      const x = juntar(g);
      if (chegaram) {
        const [a, z] = [voltas.indexOf(g[0]), voltas.indexOf(g[g.length - 1])];
        const novos = chegaram.voltas.slice(a, z + 1).flat();
        const [antes, depois] = [evs[primeiro(x)].de.passo.montao[chegaram.id]?.itens, evs[ultimo(x)].para.passo.montao[chegaram.id]?.itens];
        const mudou = !antes || !depois || antes.some((v, i) => !mesmo(v, depois[i]));
        const quais = novos.slice(0, 4).map((t) => cortar(t, 14));
        const diz = !mudou ? 'nenhum valor mudou de posição' : z === voltas.length - 1 ? 'todos estão na posição final' : !novos.length ? '' : novos.length === 1 ? `o ${quais[0]} já está na posição final` : novos.length <= 4 ? `${lista(quais)} já estão na posição final` : `${novos.length} valores já estão na posição final`;
        if (diz) nomesProntos.set(x, diz);
      }
      return x;
    });
  };

  const qualVolta = (n: No) => {
    const [a, z] = n.volta!;
    return a === z ? (ORDINAIS[a] ? `${ORDINAIS[a]} volta` : `Volta ${a}`) : z === a + 1 ? `Voltas ${a} e ${z}` : `Voltas ${a} a ${z}`;
  };

  // a parte maior se divide primeiro
  let xs: No[] = partes(raiz, MAXIMO, 1);
  const total = raiz.peso;
  const inteiros = new Set<No>();
  for (;;) {
    const vagas = MAXIMO - xs.length + 1;
    if (vagas < 2) break;
    // um pedaço que só escreve na tela já está contado
    const g = xs.filter((x) => !inteiros.has(x) && x.peso >= 3 && (xs.length < 3 || x.peso > total / 2 || evs[destaque(x)[0]].tipo !== 'escreve')).sort((a, b) => b.peso - a.peso)[0];
    if (!g || (xs.length >= BASTAM && (g.peso < total * 0.34 || g.peso < (chamadaForte(g) ? 18 : 10)))) break;
    const ps = partes(g, Math.min(vagas, xs.length >= BASTAM ? 4 : 7), Math.max(2, total * 0.04));
    if (ps.length < 2) {
      inteiros.add(g);
      continue;
    }
    const volta = g.dentroDe ?? (g.tipo === 'volta' && (g.laco!.itens as No[]).length > 1 ? qualVolta(g) : undefined);
    const prontas = volta ? ps.map((x) => {
      const y = { ...x, dentroDe: volta };
      const nome = nomesProntos.get(x);
      if (nome) nomesProntos.set(y, nome);
      return y;
    }) : ps;
    xs = xs.flatMap((x) => (x === g ? prontas : [x]));
  }

  const nomear = (n: No): [string, number] => {
    const [cru, em] = nomearSo(n);
    const nome = cru.replace(/`([^`])`/g, '"$1"').replace(/(^|\s)isto\./g, '$1');
    return [n.dentroDe && !/^(Fim|Parou|O programa)/.test(nome) ? `${n.dentroDe}: ${nome[0].toLowerCase() === nome[0] ? nome : nome[0].toLowerCase() + nome.slice(1)}` : nome, em];
  };
  /** O que um pedaço escreveu na tela, junto. */
  const escrito = (n: No) => {
    const veio = evs[ultimo(n)].para.saida.slice(evs[primeiro(n)].de.saida.length).trim().replace(/\s*\n\s*/g, ' / ').replace(/\s+/g, ' ');
    return veio ? `escreveu ${cortar(veio, 40)}` : 'pulou uma linha na tela';
  };
  const dizer = (n: No, i: number): string => {
    if (evs[i].tipo === 'escreve') return escrito(n);
    const e = evs[i];
    const v = e.alvo?.variavel;
    // mudou mais de uma vez ali: de quanto era no começo até quanto ficou
    if (v && /^(conta|guarda)$/.test(e.tipo)) {
      let vezes = 0;
      folhas(n, (x) => {
        if (evs[x].alvo?.variavel === v && evs[x].alvo!.era !== undefined) vezes++;
      });
      const [a, z] = [evs[primeiro(n)].de.passo, evs[ultimo(n)].para.passo].map((p) => variaveisDe(p).find((x) => x.nome === v)?.valor);
      if (vezes > 1 && a && z && !ehRef(a) && !ehRef(z) && a.texto !== z.texto) return `${cortar(v, 32)} foi de ${cortar(a.texto!, 18)} para ${cortar(z.texto!, 18)}`;
    }
    // a mesma estrutura mudou mais de uma vez: como ela ficou
    const dono = donoDaFrase(e);
    if (dono && dono !== 'isto' && /^(muda|conta|guarda)$/.test(e.tipo)) {
      let [vezes, quando] = [0, i];
      folhas(n, (x) => {
        if (/^(muda|conta|guarda)$/.test(evs[x].tipo) && donoDaFrase(evs[x]) === dono) [vezes, quando] = [vezes + 1, x];
      });
      const quem = variaveisDe(evs[quando].para.passo).find((x) => x.nome === dono)?.valor;
      // a função pode já ter acabado, mas o vetor continua no montão
      const montao = [evs[ultimo(n)], evs[quando]].map((x) => x.para.passo.montao).find((m) => quem && ehRef(quem) && m[String(quem.ref)]);
      const inteiro = vezes > 1 && montao ? porInteiro(quem!, montao) : '';
      if (inteiro) return `${dono} ficou ${inteiro}`;
    }
    return dizerAcontecimento(evs, i);
  };
  /** O que a própria chamada devolveu, e não as de dentro. */
  const devolvido = (n: No): number | undefined => {
    let r: number | undefined;
    const ver = (x: No) => x.itens.forEach((i) => (typeof i !== 'number' ? i.tipo !== 'chamada' && ver(i) : /^(devolve|volta)$/.test(evs[i].tipo) && (r = i)));
    ver(n);
    return r;
  };
  const nomearSo = (n: No): [string, number] => {
    // quase tudo é uma chamada só: quem dá nome é ela
    const forte = n.tipo === 'trecho' ? chamadaForte(n) : undefined;
    if (forte && !/^(fim|erro|pede)$/.test(evs[destaque(n)[0]].tipo)) return nomearSo(forte);
    const [em, nota] = destaque(n);
    const e = evs[em];
    if (e.tipo === 'fim' || e.tipo === 'erro' || e.tipo === 'pede') return [e.tipo === 'fim' ? (/não termina/.test(e.frase[0]) ? 'O programa não termina' : /gravação/.test(e.frase[0]) ? 'A gravação termina aqui' : evs[ultimo(n)].para.saida.length > evs[primeiro(n)].de.saida.length + 1 ? `Fim: ${escrito(n)}` : 'Fim do programa') : e.tipo === 'erro' ? `Parou com um erro na linha ${e.linha}` : 'O programa espera uma resposta', em];
    if (n.tipo === 'desce') return [`Chamadas até chegar em ${cortar(n.titulo!, 30)}`, ultimo(n)];
    if (n.tipo === 'base') {
      const d = devolvido(n);
      return [`Caso base: ${cortar(n.titulo!, 30)} ${d !== undefined && evs[d].valor ? `devolveu ${cortar(evs[d].valor!, 16)}` : 'terminou'}`, d ?? em];
    }
    if (n.tipo === 'sobe') return [`Retornos até ${cortar(n.titulo!, 30)}`, em];
    if (n.tipo === 'chamada') {
      if (e.tipo === 'nasce') return [maiuscula(dizer(n, em)), em];
      const d = devolvido(n);
      if (d !== undefined && evs[d].valor) return [`${cortar(n.titulo!, 34)} devolveu ${cortar(evs[d].valor!, 20)}`, d];
      return [nota >= 3.5 && e.tipo !== 'chama' ? `${cortar(n.titulo!, 30)}: ${dizer(n, em)}` : `Chamou ${cortar(n.titulo!, 40)}`, em];
    }
    if (n.tipo === 'volta') {
      const quantas = (n.laco!.itens as No[]).length;
      const diz = nomesProntos.get(n) ?? (nota >= 2.5 || quantas === 1 ? dizer(n, em) : 'nenhum valor mudou');
      return [quantas === 1 || n.dentroDe ? maiuscula(diz) : `${qualVolta(n)}: ${diz}`, em];
    }
    // um pedaço solto: chamadas repetidas da mesma função, ou os dados do começo
    const chamadas = n.itens.filter((x): x is No => typeof x !== 'number' && x.tipo === 'chamada');
    const vezes = new Map<string, number>();
    for (const x of chamadas) vezes.set(x.funcao!, (vezes.get(x.funcao!) ?? 0) + 1);
    const [f, quantas] = [...vezes].sort((a, b) => b[1] - a[1])[0] ?? ['', 0];
    if (quantas > 1 && quantas >= chamadas.length * 0.6) return [f === 'anônima' ? `Chamou a função anônima ${quantas} vezes` : `Chamou ${cortar(f, 28)} ${quantas} vezes`, em];
    if (e.tipo === 'nasce') {
      const classes = n.itens.flatMap((x) => (typeof x === 'number' && evs[x].tipo === 'nasce' ? [/objeto ([^\s.]+)/.exec(evs[x].frase[0])?.[1] ?? ''] : []));
      if (classes.length > 1) return [`Criou ${classes.length} objetos${classes.every((x) => x === classes[0]) ? ` ${classes[0]}` : ''}`, em];
    }
    // só abriu o caminho para outra função
    const abriu = n.itens.filter((x): x is number => typeof x === 'number' && evs[x].tipo === 'chama').pop();
    if (nota < 3.5 && abriu !== undefined) return [maiuscula(dizerAcontecimento(evs, abriu)), abriu];
    // um laço que só andou: de onde até onde
    if (nota < 2.6) {
      const andou = new Map<string, number>();
      folhas(n, (x) => {
        const v = evs[x].alvo?.variavel;
        if (v && peso.de(x) === 1) andou.set(v, (andou.get(v) ?? 0) + 1);
      });
      const v = [...andou].sort((a, b) => b[1] - a[1])[0]?.[0];
      const [a, z] = v ? [evs[primeiro(n)].de.passo, evs[ultimo(n)].para.passo].map((p) => variaveisDe(p).find((x) => x.nome === v)?.valor.texto) : [];
      if (v && a && z && a !== z) return [`${v} foi de ${a} para ${z}`, em];
    }
    if (n.tipo === 'trecho' && nota < 3 && n.itens.every((x) => typeof x === 'number')) {
      const nomes = [...new Set(n.itens.map((x) => peso.nomeDe(x as number) ?? '').map((x) => (x.startsWith('#') ? '' : x)))].filter(Boolean);
      const feitas = [...new Set(n.itens.flatMap((x) => (evs[x as number].tipo === 'cria' ? [/^\S+/.exec(evs[x as number].frase[0])?.[0] ?? ''] : [])))].filter(Boolean);
      const todos = [...new Set([...feitas, ...nomes])].map((x) => cortar(x, 28));
      if (todos.length) return [todos.length === 1 && n.itens.length === 1 ? maiuscula(dizer(n, em)) : `Definiu ${lista(todos.length > 3 ? [...todos.slice(0, 2), `mais ${todos.length - 2} variáveis`] : todos)}`, em];
    }
    return [maiuscula(dizer(n, em)), em];
  };
  return xs.map((n) => {
    let [nome, em] = nomear(n);
    // uma troca tem três gestos: o marco mostra o último, com os dois já trocados
    while (evs[em].tipo === 'troca' && em < ultimo(n) && evs[em + 1].tipo === 'troca' && evs[em + 1].marco === null) em++;
    return { de: primeiro(n), ate: ultimo(n), em, nome, linha: evs[em].linha, arquivo: evs[em].arquivo };
  });
}

/** Em qual marco a cena está. */
export function marcoDe(marcos: Marco[], i: number): number {
  let r = -1;
  marcos.forEach((m, n) => {
    if (m.de <= i) r = n;
  });
  return r;
}
