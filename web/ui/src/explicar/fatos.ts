// O que a gravação diz de um passo e dos marcos, em texto, para a tela e para
// o pedido de explicação. Tudo sai da memória gravada: nada é calculado de novo.
import type { Acontecimento } from '../imersivo/acontecimentos';
import { ehRef, variaveisDe, type Passo, type Valor } from '../imersivo/rastro';
import { resumo } from '../paineis/usosDaGrade';
import type { Marco } from './marcos';

export interface Mudanca {
  nome: string;
  /** Sem valor antes: a variável nasceu aqui. Sem valor depois: ela acabou. */
  antes?: string;
  depois?: string;
}
export interface Fatos {
  linha: number;
  codigo: string;
  frase: string;
  /** O arquivo, quando o projeto tem mais de um. */
  arquivo?: string;
  /** A função em que a linha está; vazio no programa principal. */
  dentroDe: string;
  mudou: Mudanca[];
  /** O que o passo escreveu na tela. */
  escreveu: string;
}

const LONGO = 90;
const cortar = (s: string, n = LONGO) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);
const inteiro = (v: Valor): string => v.exato ?? v.texto ?? 'nulo';

/** O valor por extenso: o vetor com os itens, o objeto com os campos simples. */
export function porExtenso(v: Valor, p: Passo): string {
  if (!ehRef(v)) return inteiro(v);
  const o = p.montao[String(v.ref)];
  const um = (x: Valor) => (ehRef(x) ? resumo(x, p.montao, 1) : inteiro(x));
  if (o?.classe && o.campos) return cortar(`${o.classe}(${Object.entries(o.campos).map(([n, x]) => `${n}: ${ehRef(x) ? resumo(x, p.montao, 2) : inteiro(x)}`).join(', ')})`);
  if (o?.tipo === 'vetor' && o.itens!.length <= 30) return cortar(`[${o.itens!.map(um).join(', ')}]`, 160);
  return cortar(resumo(v, p.montao));
}

/** O que mudou da memória de antes para a de depois, casa por casa quando são poucas. */
export function mudancas(a: Passo, b: Passo): Mudanca[] {
  const xs: Mudanca[] = [];
  const antes = variaveisDe(a);
  const mesmoQuadro = a.quadros.length === b.quadros.length;
  for (const { nome, valor } of variaveisDe(b)) {
    if (nome === 'isto' && !b.montao[String(valor.ref)]) continue;
    const velho = antes.find((v) => v.nome === nome)?.valor;
    // noutra chamada, o mesmo nome é outra variável
    if (!mesmoQuadro && b.quadros[b.quadros.length - 1]?.variaveis.some((v) => v.nome === nome)) {
      if (b.quadros.length > a.quadros.length) xs.push({ nome, depois: porExtenso(valor, b) });
      continue;
    }
    const [de, para] = [velho && porExtenso(velho, a), porExtenso(valor, b)];
    if (!velho) {
      xs.push({ nome, depois: para });
      continue;
    }
    const [m, n] = [ehRef(velho) ? a.montao[String(velho.ref)] : undefined, ehRef(valor) ? b.montao[String(valor.ref)] : undefined];
    if (m && n && velho.ref === valor.ref && m !== n) {
      const casas: Mudanca[] = [];
      if (m.itens && n.itens && m.itens.length === n.itens.length)
        n.itens.forEach((x, i) => {
          const [t, u] = [porExtenso(m.itens![i], a), porExtenso(x, b)];
          if (t !== u) casas.push({ nome: `${nome}[${i}]`, antes: t, depois: u });
        });
      else if (m.campos && n.campos)
        for (const c in n.campos) {
          const [t, u] = [m.campos[c] && porExtenso(m.campos[c], a), porExtenso(n.campos[c], b)];
          if (t !== u) casas.push({ nome: `${nome}.${c}`, antes: t, depois: u });
        }
      if (casas.length && casas.length <= 3) {
        xs.push(...casas);
        continue;
      }
    }
    if (de !== para) xs.push({ nome, antes: de, depois: para });
  }
  return xs;
}

export function fatosDe(e: Acontecimento, linhas: (arquivo?: string) => string[], varios = false): Fatos {
  const andares = e.tipo === 'chama' ? e.de.andares : e.para.andares;
  const a = andares[andares.length - 1];
  const nova = e.para.saida.startsWith(e.de.saida) ? e.para.saida.slice(e.de.saida.length) : '';
  return {
    linha: e.linha,
    arquivo: varios ? e.arquivo : undefined,
    codigo: (linhas(e.arquivo)[e.linha - 1] ?? '').trim(),
    frase: e.frase.join('').trim(),
    dentroDe: andares.length > 1 ? a.titulo : '',
    mudou: /^(compara|decide|fim|erro|pede|devolve)$/.test(e.tipo) ? [] : mudancas(e.de.passo, e.para.passo),
    escreveu: cortar(nova.replace(/\n$/, ''), 400),
  };
}

const valoresDe = (p: Passo) => variaveisDe(p).slice(0, 16).map((v) => `${v.nome} = ${porExtenso(v.valor, p)}`).join('; ') || 'nenhuma variável ainda';
const dizMudanca = (m: Mudanca) => (m.antes === undefined ? `${m.nome} começou com o valor ${m.depois}` : `${m.nome} era ${m.antes} e agora é ${m.depois}`);

/** As contas do passo com os números, como a faixa do alto mostra. */
function contasDe(e: Acontecimento): string {
  const linhas = e.linhas?.map((l) => `${l.junta ?? ''} ${l.nega ? 'nao' : ''} ${l.texto ?? (l.chama ? `${l.chama.nome}(${l.chama.args.map((x) => x.valor).join(', ')})` : `${l.esq?.valor ?? ''} ${l.op ?? ''} ${l.dir?.valor ?? ''}`)} ${l.fecho}`.replace(/\s+/g, ' ').trim());
  if (linhas?.length) return linhas.join('; ');
  const c = e.conta;
  return c ? `${c.esq.nome} ${c.op} ${c.dir.nome}, com os valores: ${c.esq.valor} ${c.op} ${c.dir.valor}, deu ${c.valor}` : '';
}

/** Os fatos de um passo, do jeito que vão no pedido. */
export function textoDoPasso(evs: Acontecimento[], i: number, marcos: Marco[], marco: number, linhas: (arquivo?: string) => string[]): string {
  const e = evs[i];
  const f = fatosDe(e, linhas);
  const contas = contasDe(e);
  const xs = [
    `Passo ${i + 1} de ${evs.length} da cena.`,
    f.linha ? `Linha ${f.linha}${f.arquivo ? ` do arquivo ${f.arquivo}` : ''}: ${f.codigo}` : 'O programa acabou.',
    f.dentroDe && `Dentro da chamada ${f.dentroDe}${e.para.andares.length > 2 ? `, com ${e.para.andares.length - 2} ${e.para.andares.length === 3 ? 'chamada aberta' : 'chamadas abertas'} antes dela` : ''}.`,
    `O que a tela diz deste passo: ${f.frase}`,
    contas && `${/^(compara|decide)$/.test(e.tipo) ? 'Condição' : 'Conta'}: ${contas}`,
    /^(compara|decide)$/.test(e.tipo) ? 'Este passo testa uma condição. Nenhum valor mudou.' : f.mudou.length ? `O que mudou: ${f.mudou.slice(0, 8).map(dizMudanca).join('; ')}.` : 'Nenhum valor mudou neste passo.',
    f.escreveu.trim() && `Escreveu na tela: ${f.escreveu.trim()}`,
    `Valores antes: ${valoresDe(e.de.passo)}`,
    f.mudou.length && `Valores depois: ${valoresDe(e.para.passo)}`,
    i > 0 && `Logo antes, na linha ${evs[i - 1].linha}: ${evs[i - 1].frase.join('').trim()}`,
    i + 1 < evs.length && `Logo depois: ${evs[i + 1].frase.join('').trim()}`,
    marcos[marco] && `Etapa ${marco + 1} de ${marcos.length}: ${marcos[marco].nome}.`,
  ];
  return xs.filter(Boolean).join('\n');
}

/** Os fatos de todos os marcos, numerados como a resposta tem de vir. */
export function textoDosMarcos(evs: Acontecimento[], marcos: Marco[], linhas: (arquivo?: string) => string[]): string {
  return marcos.map((m, n) => {
    const e = evs[m.em];
    const f = fatosDe(e, linhas);
    // o que mais aparece ali, sem repetir e sem virar uma lista sem fim
    const frases: string[] = [];
    const salto = Math.max(1, Math.floor((m.ate - m.de + 1) / 6));
    for (let i = m.de; i <= m.ate && frases.length < 6; i += salto) frases.push(`linha ${evs[i].linha}: ${evs[i].frase.join('').trim()}`);
    return [
      `[${n + 1}] ${m.nome}. Passos ${m.de + 1} a ${m.ate + 1} da cena.`,
      f.linha ? `  Passo principal, linha ${f.linha} (${f.codigo}): ${f.frase}` : `  ${f.frase}`,
      `  Alguns passos da etapa: ${frases.join(' | ')}`,
      `  Valores no fim: ${valoresDe(evs[m.ate].para.passo)}`,
    ].join('\n');
  }).join('\n');
}

/** Os valores simples que cada nome tem num pedaço, para conferir o que a explicação diz. */
export function valoresNoPedaco(evs: Acontecimento[], de: number, ate: number): Map<string, Set<string>> {
  const m = new Map<string, Set<string>>();
  const por = (p: Passo) => {
    for (const { nome, valor } of variaveisDe(p)) {
      if (ehRef(valor)) continue;
      let s = m.get(nome);
      if (!s) m.set(nome, (s = new Set()));
      for (const t of [valor.texto, valor.exato]) if (t !== undefined) s.add(t);
    }
  };
  if (evs[de]) por(evs[de].de.passo);
  for (let i = de; i <= ate && i < evs.length; i++) por(evs[i].para.passo);
  return m;
}
