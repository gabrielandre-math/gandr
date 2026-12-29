// Como a cena chama um valor quando só cabe uma palavra ou duas. O mesmo
// objeto tem o mesmo nome numa casa, numa ficha, num cartão e numa frase.
import { ehRef, variaveisDe, type Passo, type Valor } from './rastro';
import { parCurto, resumo } from '../paineis/usosDaGrade';
import { nomesDosNos } from './nomes';

/** `Forma.Circulo` vira `Circulo`. */
export const semDono = (classe = 'objeto') => classe.split('.').pop() || classe;
type Olhar = Pick<Passo, 'montao'> & Partial<Pick<Passo, 'desenhos' | 'semNome' | 'comClasse' | 'comDois' | 'ninguem'>>;

/** Uma opção de enumeração sem dados é um valor, e não um objeto. */
export const ehOpcao = (p: Olhar, id: number) => {
  const o = p.montao[String(id)];
  return !!o?.classe?.includes('.') && !!o.campos && !Object.keys(o.campos).length;
};

/** Por que nome a função de um quadro foi chamada: a que foi guardada numa variável atende pelo nome da variável. */
export function nomeDaChamada(p: Passo, i: number): string {
  const q = p.quadros[i];
  if (q.funcao !== 'anônima') return q.funcao;
  const id = p.valores?.[i];
  if (id === null || id === undefined) return 'função';
  const fora = { ...p, quadros: p.quadros.slice(0, i) };
  const vs = variaveisDe(fora);
  const eEla = (v: Valor) => ehRef(v) && v.ref === id;
  const direto = vs.find((v) => eEla(v.valor))?.nome;
  if (direto) return direto;
  for (const v of vs) {
    const c = ehRef(v.valor) ? p.montao[String(v.valor.ref)] : undefined;
    const campo = Object.entries(c?.campos ?? {}).find(([, x]) => eEla(x))?.[0];
    if (campo) return `${v.nome}.${campo}`;
    const k = c?.itens?.findIndex(eEla) ?? -1;
    if (k >= 0) return `${v.nome}[${k}]`;
    const par = c?.entradas?.find(([, x]) => eEla(x));
    if (par) return `${v.nome}[${par[0].texto ?? ''}]`;
  }
  return 'função';
}

/** Um número com muitas casas mostra as quatro primeiras e avisa que tem mais. */
export function numeroCurto(t: string): string {
  const [, inteira, casas] = /^(-?\d+)\.(\d+)$/.exec(t) ?? [];
  if (!casas || casas.length <= 5) return t;
  const n = Number(t);
  if (n && Math.abs(n) < 0.001) return `${n.toExponential(2)}`;
  return `${inteira}.${casas.slice(0, 4)}…`;
}

/** O que o desenho do núcleo escreve em cada objeto: a letra de um nó de trie, que ele mesmo não guarda. */
const escritos = new WeakMap<object, Map<string, string>>();
function escritoNoNo(id: number, p: Olhar): string | undefined {
  let m = escritos.get(p);
  if (!m) escritos.set(p, (m = new Map((p.desenhos ?? []).flatMap((d) => d.cena?.pecas ?? []).flatMap((q) => (/^o\d+$/.test(q.chave ?? '') && q.texto ? [[q.chave!, q.texto] as [string, string]] : [])))));
  // um nó com várias casas, a folha de uma árvore B: as chaves dele, em ordem
  if (!m.has(`o${id}`)) {
    const casas = (p.desenhos ?? []).flatMap((d) => (d.cena?.pecas ?? []).filter((q) => q.tipo === 'caixa' && q.texto && q.chave?.startsWith(`o${id}:`))).map((q) => [q.x ?? 0, q.texto!] as const);
    m.set(`o${id}`, casas.length > 1 && casas.length < 6 ? `[${casas.sort((a, b) => a[0] - b[0]).map(([, t]) => t).join(', ')}]` : '');
  }
  return m.get(`o${id}`);
}

/** O nó escreve o que está num campo que só é preenchido depois (o vencedor da partida): isso não é o nome dele. */
export const veioDepois = (p: Olhar, id: number, texto: string) => {
  const o = p.montao[String(id)];
  return !!p.semNome?.size && Object.entries(o?.campos ?? {}).some(([n, v]) => p.semNome!.has(`${o!.classe}.${n}`) && (ehRef(v) ? !!p.montao[String(v.ref)]?.campos && nomeDeObjeto(p, v.ref).startsWith(texto.replace(/…$/u, '')) : v.texto === texto));
};
/** Um nó que mostra o objeto de um campo escreve o nome dele: a classe só tomaria o lugar das letras. */
export function semClasseNosNos(passos: Passo[]) {
  for (const p of passos)
    for (const d of p.desenhos)
      for (const q of d.cena?.pecas ?? []) {
        const o = q.texto && /^o\d+$/.test(q.chave ?? '') ? p.montao[q.chave!.slice(1)] : undefined;
        if (!o?.campos || !/^\p{Lu}/u.test(q.texto!)) continue;
        const v = Object.values(o.campos).find((x) => ehRef(x) && p.montao[String(x.ref)]?.campos && p.montao[String(x.ref)].classe !== o.classe && q.texto!.startsWith(`${semDono(p.montao[String(x.ref)].classe)} `));
        if (!v || !ehRef(v)) continue;
        const dentro = p.montao[String(v.ref)];
        // o caso da enumeração é o que a ação faz: sem ele, `"feijao"` não diz se entrou ou se saiu
        const caso = dentro.classe?.includes('.');
        if (caso && !q.texto!.includes('…')) continue;
        const nome = caso ? `${semDono(dentro.classe)} ${(Object.values(dentro.campos!).find((x) => x.tipo === 'texto')?.texto ?? '').replace(/^"|"$/g, '')}` : nomeDeObjeto(p, v.ref);
        if (!caso && !nome.startsWith('"')) continue;
        // embaixo do nome continua o campo que o programa compara: `urgencia 5`
        const [era, ...embaixo] = q.texto!.split('\n');
        const curto = nome.length > 17 ? `${nome.slice(0, 16)}…` : nome;
        const letras = (xs: string[]) => Math.max(...xs.map((x) => x.length));
        const [antes, agora] = [letras([era, ...embaixo]), letras([curto, ...embaixo])];
        if (q.tipo === 'caixa' && q.largura && agora < antes) {
          const [sobra, x0] = [q.largura * (1 - agora / antes), q.x!];
          const colada = d.cena!.pecas.some((o) => o.chave === `${q.chave}.p` && o.x! > x0 && Math.abs(o.x! - x0 - q.largura!) < 6);
          // a caixa acompanha o texto: em volta do mesmo meio, ou encostada na casa da seta dela, com quem chega e o nome em cima indo junto
          [q.x, q.largura] = [x0 + (colada ? sobra : sobra / 2), q.largura - sobra];
          if (colada) {
            const nomes = new Set(nomesDosNos(d).flatMap((x) => (x.no === q.chave ? [x.texto, x.linha] : [])));
            for (const o of d.cena!.pecas) {
              if (o.tipo === 'linha' && o.chave?.endsWith(`>${q.chave}`) && o.pontos?.length && Math.abs(o.pontos[o.pontos.length - 1][0] - x0) < 8) o.pontos = [...o.pontos.slice(0, -1), [o.pontos[o.pontos.length - 1][0] + sobra, o.pontos[o.pontos.length - 1][1]]];
              else if (nomes.has(o.chave ?? '')) {
                if (o.x !== undefined) o.x += sobra / 2;
                o.pontos = o.pontos?.map(([a, b]): [number, number] => [a + sobra / 2, b]);
              }
            }
          }
        }
        q.texto = [curto, ...embaixo].join('\n');
      }
}

/** Um objeto que liga dois da mesma classe, que não é a dele (`Aresta` com `origem` e `destino`): quem são os dois. */
export function asPontas(p: Olhar, id: number): [number, number] | null {
  const o = p.montao[String(id)];
  const refs = Object.entries(o?.campos ?? {}).flatMap(([n, v]) => (p.semNome?.has(`${o!.classe}.${n}`) ? [] : [v])).filter(ehRef).filter((v) => p.montao[String(v.ref)]?.campos && !ehOpcao(p, v.ref));
  if (refs.length !== 2) return null;
  const [a, b] = refs.map((v) => p.montao[String(v.ref)].classe);
  return a && a === b && a !== o!.classe ? [refs[0].ref, refs[1].ref] : null;
}
/** Uma ligação mais comprida do que isso encurta os dois nomes. */
const COMPRIDOS = 15;
/** Mais letras do que isso os valores de um objeto não dizem quem ele é. */
const CURTO = 16;
/**
 * O que identifica um objeto: o texto que ele guarda; sem texto, os dois que ele
 * liga (`Sala - Lab: 4`) ou o do objeto que ele leva; senão, os valores simples
 * (`3, 4`, `1 Paus`). Sem nada disso, o que o desenho escreve nele, ou a classe.
 * Um campo que é preenchido depois não serve: o objeto mudaria de nome.
 */
export function nomeDeObjeto(p: Olhar, id: number): string {
  const o = p.montao[String(id)];
  if (!o?.campos) return '';
  if (p.ninguem?.[id]) return p.ninguem[id];
  const classe = semDono(o.classe);
  // a função que produz e está parada: ela é a chamada, e não o que guarda
  if (/\(\)$/.test(classe)) return classe;
  const nome = nomeSemClasse(p, id, o, classe);
  return p.comClasse?.has(o.classe ?? '') && nome !== classe && !nome.startsWith(`${classe} `) ? `${classe} ${nome}` : nome;
}
/** Os dois primeiros textos de um objeto: a estrada de BH a SP é `BH - SP`. */
function osDois(campos: Valor[]): string | undefined {
  const ts = campos.filter((v) => v.tipo === 'texto' && v.texto !== '""').map((v) => v.texto!.replace(/^"|"$/g, ''));
  return ts.length > 1 ? `${ts[0]} - ${ts[1]}` : undefined;
}
function nomeSemClasse(p: Olhar, id: number, o: Passo['montao'][string], classe: string): string {
  const serve = (c: Passo['montao'][string]) => Object.entries(c.campos!).flatMap(([n, v]) => (p.semNome?.has(`${c.classe}.${n}`) ? [] : [v]));
  const campos = serve(o);
  const textoDe = (cs: Valor[]) => cs.find((v) => v.tipo === 'texto' && v.texto !== '""')?.texto;
  // `Gripado(2)`: o caso da enumeração vem antes dos dados, que sozinhos não dizem nada
  const dados = o.classe?.includes('.') ? campos.map((v) => (ehRef(v) ? '' : numeroCurto(v.texto ?? '').replace(/^["`](.*)["`]$/u, '$1'))) : [];
  if (dados.length && dados.every(Boolean) && `${classe} ${dados.join(', ')}`.length <= CURTO) return `${classe} ${dados.join(', ')}`;
  const seu = textoDe(campos);
  if (seu && p.comDois?.has(o.classe ?? '')) return osDois(campos) ?? seu;
  if (seu) return seu;
  const levados = campos.flatMap((v) => {
    const dentro = ehRef(v) ? p.montao[String(v.ref)] : undefined;
    const t = dentro?.campos && dentro.classe !== o.classe ? textoDe(serve(dentro)) : undefined;
    return t ? [{ t, classe: dentro!.classe, ref: v.ref }] : [];
  });
  const simples = campos.filter((v) => !ehRef(v) && ['inteiro', 'real', 'caractere'].includes(v.tipo ?? '')).map((v) => numeroCurto(v.texto ?? '').replace(/^`([^`])`$/u, '$1'));
  const liga = asPontas(p, id);
  if (liga) {
    const [a, b] = liga.map((x) => nomeDeObjeto(p, x).replace(/^["`]|["`]$/gu, ''));
    return `${a} - ${b}${simples.length === 1 ? `: ${simples[0]}` : ''}`;
  }
  if (levados.length) return levados[0].t;
  const opcoes = campos.flatMap((v) => (ehRef(v) && ehOpcao(p, v.ref) ? [semDono(p.montao[String(v.ref)].classe!)] : []));
  // um nó com dois números, `2: 3`: a frase diz o mesmo que está escrito nele
  const noNo = simples.length > 1 ? escritoNoNo(id, p) : undefined;
  if (noNo && /^-?[\d.]+: -?[\d.]+$/.test(noNo)) return noNo;
  const junto = [simples.join(', '), ...opcoes].filter(Boolean).join(' ');
  if (junto && junto.length <= CURTO) return junto;
  const escrito = escritoNoNo(id, p);
  return [simples[0], opcoes[0]].filter(Boolean).join(' ') || (escrito && escrito !== 'nulo' && !veioDepois(p, id, escrito) ? escrito : classe);
}

/**
 * Os campos que não dizem quem o objeto é, porque são preenchidos ou trocados
 * depois que ele nasceu (o cliente que está no caixa), e as classes que só com
 * o nome se reconhecem, porque uma lista mistura objetos sem nenhum texto. E
 * as classes em que o primeiro texto se repete: duas estradas que saem de BH só
 * se distinguem pela outra ponta.
 */
export function anotarNomes(passos: Passo[]) {
  const semNome = new Set<string>();
  const comClasse = new Set<string>();
  /** De cada classe, os números que mudam depois que o objeto nasceu. */
  const mudam = new Map<string, Set<string>>();
  /** As classes com um campo que começa nulo e depois leva a um objeto de outra classe: a lista, e não o nó. */
  const donas = new Set<string>();
  /** As classes que guardam os seus valores num vetor, num dicionário ou num conjunto. */
  const comColecao = new Set<string>();
  const antes = new Map<string, Passo['montao'][string]>();
  const vazio = (v: Valor) => !ehRef(v) && (v.tipo === 'nulo' || v.texto === '""');
  for (const p of passos) {
    if (Object.keys(p.montao).length > 400) break;
    const obra = new Set(p.quadros.flatMap((q) => (q.funcao === 'construtor' || /^novo /.test(q.funcao) ? q.variaveis.flatMap((v) => (v.nome === 'isto' && ehRef(v.valor) ? [String(v.valor.ref)] : [])) : [])));
    for (const [id, o] of Object.entries(p.montao)) {
      if (!o.campos || obra.has(id)) continue;
      if (!comColecao.has(o.classe ?? '') && Object.values(o.campos).some((v) => ehRef(v) && !!(p.montao[String(v.ref)]?.itens ?? p.montao[String(v.ref)]?.entradas))) comColecao.add(o.classe ?? '');
      const velha = antes.get(id);
      antes.set(id, o);
      if (!velha?.campos || velha === o) continue;
      for (const [n, v] of Object.entries(o.campos)) {
        const x = velha.campos[n];
        const outra = x?.tipo === 'nulo' && ehRef(v) ? p.montao[String(v.ref)]?.classe : undefined;
        if (outra && outra !== o.classe) donas.add(o.classe ?? '');
        if (!x || semNome.has(`${o.classe}.${n}`)) continue;
        if (!ehRef(v) && !ehRef(x) && v.texto !== x.texto && v.tipo !== 'texto') (mudam.get(o.classe ?? '') ?? mudam.set(o.classe ?? '', new Set()).get(o.classe ?? '')!).add(n);
        if (ehRef(v) || ehRef(x) ? v.ref !== x.ref && p.montao[String(v.ref ?? x.ref)]?.classe !== o.classe : v.tipo === 'texto' && vazio(x) && !vazio(v)) semNome.add(`${o.classe}.${n}`);
      }
    }
  }
  // o caixa 2 é o caixa 2 com qualquer saldo: quem tem um número que o identifica se chama só por ele
  for (const o of antes.values()) {
    const m = mudam.get(o.classe ?? '');
    // um contador não é o nome de quem conta: a lista com `total = 0` não é "o 0"
    const seus = Object.entries(o.campos!).filter(([, v]) => !ehRef(v) && v.tipo !== 'nulo');
    // nem o topo é o nome da pilha que guarda as casas num vetor
    if (m && (donas.has(o.classe ?? '') || comColecao.has(o.classe ?? '')) && seus.length === 1 && m.has(seus[0][0])) semNome.add(`${o.classe}.${seus[0][0]}`);
    if (m && Object.entries(o.campos!).some(([n, v]) => !m.has(n) && v.tipo === 'inteiro' && /^(numero|num|id|codigo|cod|chave|conta)_?$/i.test(n))) for (const n of m) semNome.add(`${o.classe}.${n}`);
  }
  if (semNome.size) for (const p of passos) p.semNome = semNome;
  const comDois = new Set<string>();
  const segundos = new Map<string, string>();
  for (const o of antes.values()) {
    const [um, dois] = Object.entries(o.campos!).flatMap(([n, v]) => (v.tipo === 'texto' && v.texto !== '""' && !semNome.has(`${o.classe}.${n}`) ? [v.texto!] : []));
    if (!um || !dois) continue;
    const k = `${o.classe}/${um}`;
    if ((segundos.get(k) ?? dois) !== dois) comDois.add(o.classe ?? '');
    segundos.set(k, dois);
  }
  if (comDois.size) for (const p of passos) p.comDois = comDois;
  const vistos = new Set<unknown>();
  for (const p of passos)
    for (const o of Object.values(p.montao)) {
      if (!o.itens || o.itens.length > 60 || vistos.has(o)) continue;
      vistos.add(o);
      const os = o.itens.flatMap((v) => (ehRef(v) && p.montao[String(v.ref)]?.campos && !ehOpcao(p, v.ref) ? [v.ref] : []));
      const classes = new Set(os.map((id) => p.montao[String(id)].classe ?? ''));
      if (classes.size > 1 && os.some((id) => nomeDeObjeto(p, id) === semDono(p.montao[String(id)].classe)) && os.some((id) => /^["`]/.test(nomeDeObjeto(p, id)))) for (const c of classes) comClasse.add(c);
    }
  if (comClasse.size) for (const p of passos) p.comClasse = comClasse;
}

/** O mesmo nome dentro de uma frase: dois números juntos vêm entre parênteses, para não parecerem dois valores soltos. */
export const nomeNaFrase = (p: Olhar, id: number) => nomeDeObjeto(p, id).replace(/^-?[\d.…]+(, -?[\d.…]+)+/, '($&)');

/** `inteiro.maximo` tem dezenove algarismos: numa casa ele se lê pelo nome. */
const LIMITES: Record<string, string> = { '9223372036854775807': 'máximo', '-9223372036854775808': 'mínimo' };
/** Um valor por extenso, com os objetos pelo nome: `[Ana, Beto]`, `(3, 4)`. */
export function emTexto(v: Valor | undefined, p: Olhar, nivel = 0): string {
  if (!v) return 'nulo';
  if (!ehRef(v)) return v.tipo === 'real' ? numeroCurto(v.texto ?? '') : v.tipo === 'inteiro' ? (LIMITES[v.texto ?? ''] ?? v.texto ?? 'nulo') : (v.texto ?? 'nulo');
  const o = p.montao[String(v.ref)] as (Passo['montao'][string] & { curto?: string }) | undefined;
  if (!o) return `#${v.ref}`;
  if (o.campos) return ehOpcao(p, v.ref) ? semDono(o.classe!) : nomeDeObjeto(p, v.ref);
  if (o.curto) return o.curto;
  if (nivel > 1) return parCurto(o, (x) => emTexto(x, p, nivel)) ?? '…';
  const itens = (xs: Valor[]) => xs.slice(0, 6).map((x) => emTexto(x, p, nivel + 1)).join(', ') + (xs.length > 6 ? ', …' : '');
  if (o.tipo === 'vetor') return `[${itens(o.itens ?? [])}]`;
  if (o.tipo === 'tupla') return `(${itens(o.itens ?? [])})`;
  if (o.tipo === 'conjunto') return `{${itens(o.itens ?? [])}}`;
  if (o.entradas) return `{${o.entradas.slice(0, 4).map(([k, x]) => `${emTexto(k, p, nivel + 1)}: ${emTexto(x, p, nivel + 1)}`).join(', ')}${o.entradas.length > 4 ? ', …' : ''}}`;
  return o.nome ? `função ${o.nome}` : (o.classe ? semDono(o.classe) : `#${v.ref}`);
}

/** O valor numa casa: verdadeiro e falso são V e F, e a letra vem sem as crases. */
export function emCasa(v: Valor, p: Olhar): string {
  if (v.tipo === 'lógico') return v.texto === 'verdadeiro' ? 'V' : 'F';
  if (v.tipo === 'caractere') return (v.texto ?? '').replace(/^`([^])`$/u, '$1').replace(' ', '␣');
  // numa casa a função cabe quando é curta; o corpo inteiro fica na caixa da variável
  const curto = ehRef(v) ? (p.montao[String(v.ref)] as { curto?: string } | undefined)?.curto : undefined;
  if (curto && curto.length > 34) return `${curto.slice(0, 33)}…`;
  const o = v.ref === undefined || v.ref === null ? undefined : p.montao[String(v.ref)];
  // três valores ou mais: a casa já os separa do resto, e sem os parênteses e as aspas a letra fica maior
  if (o?.tipo === 'tupla' && o.itens!.length > 2 && o.itens!.every((x) => !ehRef(x))) {
    const inteiro = emTexto(v, p);
    return inteiro.length > 8 ? o.itens!.map((x) => emCasa(x, p).replace(/^"(.+)"$/, '$1')).join(', ') : inteiro;
  }
  // numa tupla, `verdadeiro` por extenso empurra os outros valores para fora da casa
  if (o?.tipo === 'tupla' && o.itens?.some((x) => x.tipo === 'lógico')) return `(${o.itens.map((x) => emCasa(x, p)).join(', ')})`;
  const t = emTexto(v, p);
  // dois nomes compridos não cabem numa casa: cada um vira as primeiras letras, `Bibl. - Secr.: 3`
  const pontas = ehRef(v) && o?.campos ? asPontas(p, v.ref) : null;
  return pontas && t.length > COMPRIDOS ? t.replace(/[^\s:]{7,}/gu, (x) => `${x.slice(0, 4)}.`) : t;
}

/** A chave de um dicionário: a que é um objeto se escreve como nas casas, com o que a distingue das outras. */
export const naChave = (v: Valor, p: Olhar): string => (ehRef(v) && p.montao[String(v.ref)]?.campos ? emCasa(v, p) : resumo(v, p.montao));
