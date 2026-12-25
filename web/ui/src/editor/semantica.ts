// O editor ligado ao servidor de linguagem do Gandr (o mesmo do `gandr lsp`,
// rodando no gandr.wasm no navegador e no núcleo nativo no app de computador):
// sugestões pelo tipo depois do ponto, ajuda de assinatura ao abrir "(",
// explicação ao parar o mouse, ir para a definição (F12 ou Ctrl/Cmd+clique) e
// renomear em todo o projeto (F2). Nenhuma regra da linguagem mora aqui: este
// arquivo só leva o pedido e desenha a resposta.
import { ChangeSet, Prec, StateEffect, StateField, type EditorState, type Extension, type Text } from '@codemirror/state';
import { EditorView, hoverTooltip, keymap, showPanel, showTooltip, ViewPlugin, type Panel, type Tooltip, type ViewUpdate } from '@codemirror/view';
import { autocompletion, pickedCompletion, snippet, snippetCompletion, type Completion, type CompletionContext, type CompletionResult } from '@codemirror/autocomplete';
import { aplicarChamada, completarGandr, nomesDoPrograma, OPCOES_FIXAS, TRECHOS, TRECHO_CONSTRUTOR, TRECHO_SENAO } from './gandr';
import { abertosEm, situacaoEm, trechoAntes } from './lexico';
import { DE_FORA, ensinar, MEMBROS_DE_FORA } from './ensino';
import { pesador } from './ordem';

export interface PosicaoLsp {
  line: number;
  character: number;
}
export interface IntervaloLsp {
  start: PosicaoLsp;
  end: PosicaoLsp;
}
export interface TrocaLsp {
  range: IntervaloLsp;
  newText: string;
}

/** Quem leva os pedidos ao núcleo e mexe nos outros arquivos do projeto. */
export interface Semantica {
  /** Resultado do pedido (null: sem resposta ou o núcleo ainda carregando). */
  consultar(metodo: string, params: object, texto: string): Promise<any>;
  /** Nome do arquivo aberto no editor. */
  ativo(): string;
  /** Abre outro arquivo do projeto com o trecho selecionado. */
  abrirEm(nome: string, trecho: IntervaloLsp): void;
  /** Aplica as trocas num arquivo que não está aberto. */
  editarArquivo(nome: string, trocas: TrocaLsp[]): void;
  /** Texto de outro arquivo do projeto (para mostrar a linha de um uso). */
  textoDe(nome: string): string | null;
  /** Nomes de todos os arquivos do projeto (para buscar em arquivos). */
  arquivos?(): string[];
}

let fonte: Semantica | null = null;

export function ligarSemantica(s: Semantica | null) {
  fonte = s;
}

/** Quem atende os pedidos agora (null: editor sem o núcleo). */
export const fonteSemantica = () => fonte;

// ----- posições (linha e coluna do protocolo contam de 0, em UTF-16, como o CodeMirror) -----

export function paraLsp(doc: Text, pos: number): PosicaoLsp {
  const l = doc.lineAt(Math.max(0, Math.min(pos, doc.length)));
  return { line: l.number - 1, character: pos - l.from };
}

export function deLsp(doc: Text, p: PosicaoLsp): number {
  const l = doc.line(Math.max(1, Math.min(p.line + 1, doc.lines)));
  return Math.min(l.to, l.from + Math.max(0, p.character));
}

/** As trocas do protocolo como mudanças do CodeMirror, em ordem. */
export function mudancasDe(doc: Text, trocas: TrocaLsp[]) {
  return trocas
    .map((t) => ({ from: deLsp(doc, t.range.start), to: deLsp(doc, t.range.end), insert: t.newText }))
    .sort((a, b) => a.from - b.from || a.to - b.to);
}

const ESPERA_MAXIMA = 1500;

export async function consultar(texto: string, metodo: string, params: object): Promise<any> {
  if (!fonte) return null;
  try {
    return await Promise.race([fonte.consultar(metodo, params, texto), new Promise((ok) => setTimeout(() => ok(null), ESPERA_MAXIMA))]);
  } catch {
    return null;
  }
}

// ----- texto com marcação simples (a documentação vem em markdown) ------------------------------

function trechoComCodigo(texto: string, pai: HTMLElement) {
  for (const parte of texto.split(/(`[^`]+`|\*\*[^*]+\*\*)/)) {
    if (!parte) continue;
    if (parte.length > 2 && parte.startsWith('`') && parte.endsWith('`')) {
      const c = document.createElement('code');
      c.textContent = parte.slice(1, -1);
      pai.append(c);
    } else if (parte.length > 4 && parte.startsWith('**') && parte.endsWith('**')) {
      const b = document.createElement('strong');
      b.textContent = parte.slice(2, -2);
      pai.append(b);
    } else pai.append(parte);
  }
}

export function markdown(md: string): HTMLElement {
  const raiz = document.createElement('div');
  raiz.className = 'sem-doc';
  const partes = md.split(/```[\w-]*\n?([\s\S]*?)```/);
  partes.forEach((parte, i) => {
    if (i % 2 === 1) {
      const pre = document.createElement('pre');
      pre.textContent = parte.replace(/\n$/, '');
      raiz.append(pre);
      return;
    }
    for (const par of parte.split(/\n\s*\n/)) {
      const t = par.trim();
      if (!t || /^-{3,}$/.test(t)) continue;
      const p = document.createElement('p');
      trechoComCodigo(t.replace(/\n/g, ' '), p);
      raiz.append(p);
    }
  });
  return raiz;
}

function textoDoHover(c: any): string {
  if (!c) return '';
  if (typeof c === 'string') return c;
  if (Array.isArray(c)) return c.map(textoDoHover).filter(Boolean).join('\n\n');
  if (typeof c.value === 'string') return c.language ? '```' + c.language + '\n' + c.value + '\n```' : c.value;
  return '';
}

// ----- autocompletar ---------------------------------------------------------------------------

// tipo do item no protocolo -> tipo do CodeMirror (a classe do ícone e a cor)
const TIPOS: Record<number, string> = {
  1: 'text', 2: 'method', 3: 'function', 4: 'function', 5: 'property', 6: 'variable', 7: 'class', 8: 'interface',
  9: 'namespace', 10: 'property', 13: 'enum', 14: 'keyword', 17: 'text', 20: 'enum', 21: 'constant', 22: 'class', 25: 'type',
};
const ROTULO_TIPO: Record<number, string> = {
  2: 'método', 3: 'função', 4: 'construtor', 5: 'campo', 6: 'variável', 7: 'classe', 8: 'interface', 9: 'módulo',
  13: 'enumeração', 14: 'palavra-chave', 17: 'arquivo', 20: 'variante', 21: 'constante', 22: 'registro', 25: 'tipo',
};

function encurtar(s: string, n = 40) {
  return s.length > n ? s.slice(0, n - 1) + '…' : s;
}

/** Um trecho escrito pelo usuário nas Preferências: o gatilho vira item do autocompletar. */
export interface TrechoUsuario {
  gatilho: string;
  corpo: string;
  descricao?: string;
}

let trechosUsuario: Completion[] = [];

/** Troca os trechos do usuário (vêm das Preferências). */
export function definirTrechos(lista: TrechoUsuario[]) {
  trechosUsuario = lista
    .filter((t) => t && t.gatilho?.trim() && t.corpo)
    .map((t) => snippetCompletion(modeloDeLsp(t.corpo), { label: t.gatilho.trim(), detail: t.descricao?.trim() || 'seu trecho', type: 'keyword' }));
}

/**
 * Converte um trecho no formato do protocolo (`${1:nome}`, `$0`, `\$`) para o do CodeMirror,
 * que usa a mesma forma para os campos e escapa só as chaves.
 */
export function modeloDeLsp(s: string): string {
  let r = '';
  for (let k = 0; k < s.length; k++) {
    const ch = s[k];
    if (ch === '\\' && k + 1 < s.length) {
      const n = s[++k];
      if (n === '}' || n === '{') r += '\\' + n;
      else {
        r += n;
        if (n === '$' && s[k + 1] === '{') {
          r += '\\{';
          k++;
        }
      }
    } else if (ch === '$' && /\d/.test(s[k + 1] || '')) {
      let d = '';
      while (/\d/.test(s[k + 1] || '')) d += s[++k];
      r += '${' + d + '}';
    } else if (ch === '#' && s[k + 1] === '{') {
      r += '#\\{';
      k++;
    } else r += ch;
  }
  return r;
}

/** Aplica o item como o servidor pediu: troca de um trecho maior, campos e edições extras (o importar). */
function aplicarItem(i: any, novo: boolean): Completion['apply'] {
  const comCampos = i.insertTextFormat === 2;
  const edicao = i.textEdit;
  const texto: string = edicao ? String(edicao.newText) : typeof i.insertText === 'string' ? i.insertText : i.label;
  const extras: TrocaLsp[] = Array.isArray(i.additionalTextEdits) ? i.additionalTextEdits : [];
  if (!comCampos && !edicao && !extras.length && texto === i.label) {
    // função e método entram com os parênteses, menos quando a própria função é o valor pedido
    if ((i.kind === 2 || i.kind === 3) && !i.gandr?.semChamada && String(i.detail || '').includes('(')) return aplicarChamada(i.label, String(i.detail));
    if (i.kind === 7 && novo) return aplicarChamada(i.label, '(...)');
    return undefined;
  }
  return (view: EditorView, c: Completion, from: number, to: number) => {
    const doc = view.state.doc;
    const faixa = edicao?.range || edicao?.replace;
    const ini = faixa ? Math.min(from, deLsp(doc, faixa.start)) : from;
    const adicionais = mudancasDe(doc, extras);
    if (comCampos) {
      // o servidor manda o recuo inteiro; o CodeMirror soma o recuo da linha, então tiramos o dela
      const recuo = /^\s*/.exec(doc.lineAt(ini).text)![0];
      const modelo = modeloDeLsp(texto)
        .split('\n')
        .map((l, k) => (k > 0 && recuo && l.startsWith(recuo) ? l.slice(recuo.length) : l))
        .join('\n');
      const antes = doc.length;
      snippet(modelo)(view, c, ini, to);
      const delta = view.state.doc.length - antes;
      if (adicionais.length)
        view.dispatch({
          changes: adicionais.map((m) => (m.from >= to ? { from: m.from + delta, to: m.to + delta, insert: m.insert } : m)),
          userEvent: 'input.complete',
        });
      return;
    }
    const mudancas = ChangeSet.of([{ from: ini, to, insert: texto }, ...adicionais].sort((a, b) => a.from - b.from || a.to - b.to), doc.length);
    view.dispatch({
      changes: mudancas,
      selection: { anchor: mudancas.mapPos(to, 1) },
      scrollIntoView: true,
      userEvent: 'input.complete',
      annotations: pickedCompletion.of(c),
    });
  };
}

/** A ajuda ao lado da lista: a assinatura, o que faz, quando usar e um exemplo. */
function ajudaDe(assinatura: string, doc: string, ensino: string): Completion['info'] {
  const partes = [assinatura ? '`' + assinatura + '`' : '', doc, ensino].filter(Boolean);
  return doc || ensino || assinatura.length > 40 ? () => markdown(partes.join('\n\n')) : undefined;
}

// as opções prontas (trechos, palavras e funções) ganham a mesma ajuda das que vêm do núcleo
for (const c of [...TRECHOS, TRECHO_SENAO, TRECHO_CONSTRUTOR, ...OPCOES_FIXAS])
  c.info = ajudaDe(c.type === 'function' ? c.label + (c.detail || '') : '', typeof c.info === 'string' ? c.info : '', ensinar(c.label, false));

function opcaoDe(i: any, novo: boolean, membro: boolean): Completion {
  const doc = typeof i.documentation === 'string' ? i.documentation : i.documentation?.value;
  const nivel: string | undefined = i.gandr?.nivel;
  const detalhe = nivel ? `entra em ${nivel}` : i.detail || ROTULO_TIPO[i.kind];
  // o que é da linguagem ou da biblioteca ganha o quando usar; o que é do programa, não
  const daLinguagem = i.kind === 14 || i.kind === 25 || (!!doc && !i.textEdit);
  return {
    label: i.label,
    type: TIPOS[i.kind] || 'text',
    // o nome já está ao lado: `escreva` e, em cinza, só `(valores: ...)`
    detail: detalhe ? encurtar(String(detalhe).startsWith(i.label + '(') ? String(detalhe).slice(i.label.length) : String(detalhe)) : undefined,
    info: ajudaDe(String(i.detail || ''), doc || '', daLinguagem ? ensinar(i.label, membro) : ''),
    apply: aplicarItem(i, novo),
  };
}

// ----- busca: sem acento, por iniciais (oN acha obterNome) e difusa -------------------------

function semAcento(c: string) {
  if (c.length === 1 && c.charCodeAt(0) < 128) return c.toLowerCase();
  return c.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

function comecoDePalavra(r: string, i: number) {
  if (i === 0) return true;
  const a = r[i - 1];
  const c = r[i];
  if (/[_\s.:]/.test(a)) return /[\p{L}\p{N}]/u.test(c);
  if (c !== c.toLowerCase() && a === a.toLowerCase() && a !== a.toUpperCase()) return true;
  return /\p{N}/u.test(c) && !/\p{N}/u.test(a);
}

/** Classe do casamento (0 começo, 1 iniciais, 2 no meio, 3 difuso) e as letras casadas. */
export interface Casamento {
  classe: number;
  letras: number[];
}

export function casar(consulta: string, rotulo: string): Casamento | null {
  const q = [...Array.from(consulta, semAcento).join('')];
  if (!q.length) return { classe: 0, letras: [] };
  const n: string[] = [];
  for (let i = 0; i < rotulo.length; i++) n.push(semAcento(rotulo[i]));
  if (q.length > n.length) return null;
  if (q.every((c, k) => n[k] === c)) return { classe: 0, letras: q.map((_, k) => k) };
  const inicios = n.map((_, i) => comecoDePalavra(rotulo, i));
  const memo = new Map<number, number[] | null>();
  const iniciais = (j: number, i: number, seguido: boolean): number[] | null => {
    if (j === q.length) return [];
    const chave = (j * 4096 + i) * 2 + (seguido ? 1 : 0);
    if (memo.has(chave)) return memo.get(chave)!;
    let res: number[] | null = null;
    if (seguido && i < n.length && n[i] === q[j]) {
      const r = iniciais(j + 1, i + 1, true);
      if (r) res = [i, ...r];
    }
    for (let t = i; !res && t < n.length; t++)
      if (inicios[t] && n[t] === q[j]) {
        const r = iniciais(j + 1, t + 1, true);
        if (r) res = [t, ...r];
      }
    memo.set(chave, res);
    return res;
  };
  const porIniciais = iniciais(0, 0, false);
  if (porIniciais) return { classe: 1, letras: porIniciais };
  for (let i = 1; i + q.length <= n.length; i++)
    if (q.every((c, k) => n[i + k] === c)) return { classe: 2, letras: q.map((_, k) => i + k) };
  if (q.length < 2) return null;
  const letras: number[] = [];
  for (let i = 0, j = 0; i < n.length && j < q.length; i++)
    if (n[i] === q[j] && (j > 0 || inicios[i])) {
      letras.push(i);
      j++;
    }
  return letras.length === q.length ? { classe: 3, letras } : null;
}

function faixas(letras: number[]): number[] {
  const r: number[] = [];
  for (const l of letras) {
    if (r.length && r[r.length - 1] === l) r[r.length - 1] = l + 1;
    else r.push(l, l + 1);
  }
  return r;
}

// ----- uso recente: o que você escolheu antes sobe dentro do mesmo grupo ----------------------

const CHAVE_RECENTES = 'gandr.completados';
let recentes: Record<string, [number, number]> | null = null;

function lerRecentes() {
  if (!recentes) {
    try {
      const r = JSON.parse(globalThis.localStorage?.getItem(CHAVE_RECENTES) || '{}');
      recentes = r && typeof r === 'object' ? r : {};
    } catch {
      recentes = {};
    }
  }
  return recentes!;
}

export function registrarUso(rotulo: string, agora = Date.now()) {
  const r = lerRecentes();
  const [vezes] = r[rotulo] || [0, 0];
  r[rotulo] = [Math.min(20, vezes + 1), agora];
  const nomes = Object.keys(r);
  if (nomes.length > 400) for (const k of nomes.sort((a, b) => r[a][1] - r[b][1]).slice(0, nomes.length - 400)) delete r[k];
  try {
    globalThis.localStorage?.setItem(CHAVE_RECENTES, JSON.stringify(r));
  } catch {
    // sem armazenamento: vale só nesta sessão
  }
}

function pesoRecente(rotulo: string, agora: number) {
  const u = lerRecentes()[rotulo];
  if (!u) return 0;
  const horas = (agora - u[1]) / 3_600_000;
  return u[0] + (horas < 1 ? 10 : horas < 24 ? 4 : 0);
}

const lembrarEscolhas = EditorView.updateListener.of((u) => {
  for (const tr of u.transactions) {
    const c = tr.annotation(pickedCompletion);
    if (c) registrarUso(c.label);
  }
});

// ----- montar a lista ------------------------------------------------------------------------

interface Opcao {
  c: Completion;
  /** Grupo do servidor: 0 tipo esperado, 2 local, 3 do arquivo, 4 biblioteca, 6 palavra... */
  grupo: number;
  ordem: number;
  filtro: string;
  /** Palavra de outra linguagem (`print`) que leva à forma do Gandr. */
  deFora?: boolean;
  /** Tipo com tamanho do C# num programa que não usa nenhum: `int` completa para `inteiro`. */
  raro?: boolean;
  /** Quanto a opção é provável neste lugar (ordem.ts); sem ele, vale a ordem do servidor. */
  peso?: number;
}

/** O que precisa de importar, os trechos depois do ponto e o que o nível ainda não permite. */
const IMPORTAR = 7;
const FORA_DO_NIVEL = 9;

function grupoDe(i: any): number {
  if (i.preselect) return -1;
  return typeof i.sortText === 'string' && /^\d/.test(i.sortText) ? Number(i.sortText[0]) : 3;
}

/** Como cada opção mostrada casou com o que foi digitado (4: palpite para um erro de digitação). */
const classes = new WeakMap<Completion, number>();
export const classeDaOpcao = (c: Completion) => classes.get(c) ?? 0;

/** A palavra digitada inteira vem primeiro; depois, o trecho que começa por ela (`para` acha `para cada`). */
function precisao(o: Opcao, consulta: string, m: Casamento) {
  const rotulo = o.filtro;
  if (m.classe !== 0 || !consulta) return m.classe;
  // `print` inteiro disputa com o que começa assim no Gandr; `pri` vem depois
  if (o.deFora) return rotulo.length === consulta.length ? 0 : 0.5;
  if (o.raro) return 0;
  if (rotulo.length === consulta.length) return -1;
  return rotulo[consulta.length] === ' ' ? -0.5 : 0;
}

/** Aceitar esta opção muda o que está escrito? (`faca` já digitado inteiro: não.) */
export function mudaOTexto(st: EditorState, c: Completion) {
  const pos = st.selection.main.head;
  const l = st.doc.lineAt(pos);
  const palavra = /[\p{L}_][\p{L}\p{N}_]*$/u.exec(l.text.slice(0, pos - l.from))?.[0] ?? '';
  const igual = c.type === 'keyword' ? Array.from(palavra, semAcento).join('') === c.label : palavra === c.label;
  if (!igual) return true;
  if (typeof c.apply !== 'function') return false;
  return !((c.type === 'function' || c.type === 'method') && l.text[pos - l.from] === '(');
}

/** Uma letra trocada, a mais, a menos ou duas invertidas, no começo do rótulo. */
export function quaseIgual(consulta: string, rotulo: string) {
  const a = Array.from(consulta, semAcento);
  const b = Array.from(rotulo, semAcento);
  let i = 0;
  while (i < a.length && a[i] === b[i]) i++;
  if (i === a.length) return true;
  const resto = (x: number, y: number) => a.slice(i + x).every((c, k) => c === b[i + y + k]);
  return resto(1, 1) || resto(1, 0) || resto(0, 1) || (a[i] === b[i + 1] && a[i + 1] === b[i] && resto(2, 2));
}

/** Filtra e ordena: como casou, o grupo do servidor, o uso recente e a ordem do servidor. */
function resultado(from: number, lista: Opcao[], consulta: string, reserva: Opcao[] = [], soComeco = false): CompletionResult | null {
  const agora = Date.now();
  let achados: { o: Opcao; m: Casamento; nota: number; peso: number }[] = [];
  for (const o of lista) {
    const m = casar(consulta, o.filtro);
    // no corpo da classe a palavra quase sempre é um nome novo: só vale o que começa por ela
    if (m && soComeco && m.classe > 0) continue;
    if (m && o.deFora && (m.classe > 0 || consulta.length < Math.min(3, o.filtro.length))) continue;
    // o que ainda precisa ser importado só entra quando casa de verdade com o digitado
    // e uma letra só não procura no meio dos nomes (`x` não traz `texto`) nem nos outros arquivos
    if (m && !((o.grupo === IMPORTAR || consulta.length === 1) && m.classe > 1) && !(o.grupo === IMPORTAR && consulta.length === 1))
      achados.push({ o, m, nota: precisao(o, consulta, m) + (o.grupo === FORA_DO_NIVEL ? 10 : 0), peso: o.peso ?? pesoRecente(o.c.label, agora) });
  }
  if (achados.some((a) => a.m.classe === 0)) achados = achados.filter((a) => a.m.classe < 3);
  if (!achados.length && consulta.length >= 4)
    for (const o of reserva) if (quaseIgual(consulta, o.filtro)) achados.push({ o, m: { classe: 4, letras: [] }, nota: 4 + Math.abs(o.filtro.length - consulta.length), peso: 0 });
  if (!achados.length) return null;
  const noFim = (o: Opcao) => (o.grupo === IMPORTAR ? 1 : 0);
  achados.sort((a, b) =>
    a.nota - b.nota || (a.o.peso !== undefined && b.o.peso !== undefined
      ? noFim(a.o) - noFim(b.o) || b.peso - a.peso || a.o.ordem - b.o.ordem
      : a.o.grupo - b.o.grupo || b.peso - a.peso || a.o.ordem - b.o.ordem));
  // a forma do Gandr aparece uma vez só, e nenhuma quando a palavra é um nome do programa
  if (achados.some((a) => a.o.deFora)) {
    const doPrograma = achados.some((a) => a.nota === -1);
    const vistos = new Set<string>();
    achados = achados.filter((a) => {
      if (doPrograma && a.o.deFora) return false;
      const nova = !vistos.has(a.o.c.label);
      vistos.add(a.o.c.label);
      return nova || !a.o.deFora;
    });
  }
  // só resta a palavra que já está escrita: a lista não tem mais o que oferecer
  if (achados.length === 1 && achados[0].nota === -1 && typeof achados[0].o.c.apply !== 'function') return null;
  // `int` já é uma palavra inteira: o Tab leva a `inteiro`, mas o Enter não troca
  const escrita = achados[0].nota === 0 && consulta.length > 1 && achados.some((a) => a.o.raro && a.o.filtro === consulta);
  const marcas = new Map<Completion, readonly number[]>();
  for (const a of achados) {
    classes.set(a.o.c, escrita && !a.o.raro ? Math.max(4, a.m.classe) : a.m.classe);
    const m = a.m.classe === 4 ? null : a.o.filtro === a.o.c.label ? a.m : casar(consulta, a.o.c.label);
    marcas.set(a.o.c, m ? faixas(m.letras) : []);
  }
  return {
    from,
    options: achados.map((a) => a.o.c),
    filter: false,
    getMatch: (c) => marcas.get(c) || [],
    update: (_atual, de, ate, cx) => {
      if (de !== from) return null;
      const q = cx.state.sliceDoc(de, ate);
      return q.startsWith(consulta) && /^[\p{L}\p{N}_]*$/u.test(q) ? resultado(from, lista, q, reserva, soComeco) : null;
    },
  };
}

// as funções que um iniciante usa todo dia passam à frente das outras da biblioteca
const COMUNS = ['escreva', 'leia', 'inteiro', 'real', 'texto', 'tamanho', 'aleatorio', 'raiz', 'arredondar', 'maximo', 'minimo', 'absoluto', 'potencia', 'somar'];
const ordemComum = (rotulo: string, ordem: number) => {
  const k = COMUNS.indexOf(rotulo);
  return k < 0 ? ordem : k - COMUNS.length;
};

// as palavras que começam uma instrução
const COMECAM = new Set(['var', 'const', 'se', 'senao', 'enquanto', 'para', 'repita', 'faca', 'escolha', 'caso', 'padrao', 'funcao', 'retorna', 'classe', 'tente', 'importar', 'sustar', 'continua', 'falhar', 'fimse', 'fimpara', 'fimenquanto', 'fimescolha', 'outrocaso', 'ate']);

/** Itens do servidor e trechos já com grupo e ordem (exportado para os testes). */
export function opcoesDoServidor(itens: any[], comTrechos: boolean, lugar: Lugar = { tipo: comTrechos ? 'instrucao' : 'expressao' }): Opcao[] {
  // o servidor já traz o construtor com os campos da classe
  const comConstrutor = itens.some((i) => /^construtor\(/.test(i.label));
  const trechos = trechosDoLugar(comTrechos, lugar).filter((t) => t.c !== TRECHO_CONSTRUTOR || !comConstrutor);
  const rotulosTrecho = palavrasDosTrechos(trechos);
  const instrucao = lugar.tipo === 'instrucao';
  const lista: Opcao[] = itens
    .filter((i) => cabe(lugar, TIPOS[i.kind] || 'text', i.label, !!i.insertText && !i.additionalTextEdits) && !(comConstrutor && i.label === 'construtor') && !(i.kind === 14 && rotulosTrecho.has(i.label)))
    .map((i, ordem) => ({
      c: opcaoDe(i, !!lugar.novo, !!lugar.ponto),
      grupo: instrucao && i.kind === 14 && COMECAM.has(i.label) ? 3.5 : grupoDe(i),
      ordem: ordemComum(i.label, ordem),
      filtro: String(i.filterText || i.label),
    }));
  return lista.concat(trechos);
}

let lido: { texto: string; abertos: ReturnType<typeof abertosEm> } | null = null;

/** O que está aberto no fim do texto. O lugar e a ordem perguntam a mesma coisa na mesma tecla. */
function abertosNoFim(texto: string) {
  if (lido?.texto !== texto) lido = { texto, abertos: abertosEm(texto, texto.length) };
  return lido.abertos;
}

/** Quanto do texto antes do cursor conta para a ordem. */
const PERTO = 5000;

/** O texto perto do cursor, com o cabeçalho de cada chave que ficou aberta antes dele. */
function antesDoCursor(st: EditorState, de: number): string {
  const perto = trechoAntes(st, de, PERTO);
  const longe = trechoAntes(st, de, 20000);
  if (longe.length <= perto.length) return perto;
  const cabecas = abertosNoFim(longe)
    .filter((a) => a.c === '{' && a.em < longe.length - perto.length)
    .map((a) => longe.slice(longe.lastIndexOf('\n', a.em) + 1, a.em + 1));
  return [...cabecas, perto].join('\n');
}

/**
 * Pesa as opções pelo que cabe e pelo que é provável no lugar; as que não cabem saem.
 * O `lugar` sai corrigido: depois de uma linha pela metade, a de baixo ainda começa uma
 * instrução, com os trechos dela.
 */
function balanca(st: EditorState, de: number, ate: number, lugar: Lugar): { lugar: Lugar; pesar: (v: Opcao[]) => Opcao[] } {
  if (lugar.tipo === 'para' || lugar.tipo === 'abstrata') return { lugar, pesar: (v) => v };
  const agora = Date.now();
  const { cx, peso } = pesador(antesDoCursor(st, de), st.sliceDoc(ate, Math.min(st.doc.length, ate + 2000)), lugar.tipo);
  const certo: Lugar = cx.lugar === 'inicio' && lugar.tipo === 'expressao' ? { ...lugar, tipo: 'instrucao' } : lugar;
  const pesar = (lista: Opcao[]) => {
    const v: Opcao[] = [];
    for (const o of lista) {
      // o trecho escrito pela própria pessoa cabe onde ela quiser
      const p = trechosUsuario.includes(o.c) ? 4 : peso({ rotulo: o.c.label, tipo: o.c.type || '', grupo: o.grupo, recente: pesoRecente(o.c.label, agora) });
      if (p > 0) v.push({ ...o, peso: p });
    }
    return v;
  };
  return { lugar: certo, pesar };
}

/** Tipos com tamanho do C#: só passam à frente quando o programa já usa algum. */
const COM_TAMANHO = new Set(['int', 'long', 'short', 'byte', 'sbyte', 'ushort', 'uint', 'float', 'double']);

/** Marca o que é raro neste programa e o que o nível dele ainda não permite. */
function marcar(st: EditorState, lista: Opcao[], fora?: string[]): Opcao[] {
  const texto = trechoAntes(st, st.doc.length, 20000);
  const usaTamanho = /(?::\s*|\W)(?:int|long|short|s?byte|u(?:short|int)|float|double)(?:\[\]|\?)?\s*[=;,)]/.test(texto);
  const proibidas = new Set(fora);
  for (const o of lista) {
    if (!usaTamanho && COM_TAMANHO.has(o.c.label)) o.raro = true;
    const chave = o.c.label.split(' ')[0];
    if (proibidas.has(chave) && o.grupo !== FORA_DO_NIVEL && (o.c.type === 'keyword' || o.grupo >= 4)) o.grupo = FORA_DO_NIVEL;
  }
  return lista;
}

/** `print`, `else`, `append`: a forma do Gandr, se ela cabe aqui e nada do programa tem esse nome. */
function deFora(lista: Opcao[], fontes: Opcao[], membro: boolean): Opcao[] {
  const nomes = new Set(lista.map((o) => o.filtro));
  const porRotulo = new Map(fontes.map((o) => [o.c.label, o]));
  const v: Opcao[] = [];
  for (const [palavra, linguagem, forma] of membro ? MEMBROS_DE_FORA : DE_FORA) {
    const o = porRotulo.get(forma);
    if (o && !nomes.has(palavra)) v.push({ ...o, c: { ...o.c, detail: `${palavra} em ${linguagem}` }, filtro: palavra, deFora: true });
  }
  return v;
}

/** As palavras que um trecho já cobre: `para de ate` dispensa a palavra `para` sozinha. */
const palavrasDosTrechos = (trechos: Opcao[]) => new Set(trechos.flatMap((t) => (t.grupo === 3.4 ? [t.c.label, t.c.label.split(' ')[0]] : [t.c.label])));

function trechosDoLugar(comTrechos: boolean, lugar: Lugar): Opcao[] {
  const doUsuario = comTrechos ? trechosUsuario.map((c) => ({ c, grupo: 2 })) : [];
  const prontos = lugar.tipo === 'instrucao' ? [...(lugar.depoisDeBloco ? [TRECHO_SENAO] : []), ...(lugar.depoisDeBloco ? [] : TRECHOS)] : lugar.tipo === 'membro' ? [TRECHO_CONSTRUTOR] : [];
  return [...doUsuario, ...prontos.map((c) => ({ c, grupo: 3.4 }))].map((t, k) => ({ ...t, ordem: 100000 + k, filtro: t.c.label }));
}

/** As opções tiradas só do texto: na hora, sem esperar o núcleo. */
function opcoesDoTexto(st: EditorState, lugar: Lugar): Opcao[] {
  const nomes = nomesDoPrograma(st.doc.toString()).map((c, ordem) => ({ c: c.type === 'function' ? { ...c, apply: aplicarChamada(c.label, '(...)') } : c, grupo: 3, ordem, filtro: c.label }));
  return [...nomes.filter((o) => cabe(lugar, o.c.type || '', o.c.label, false)), ...opcoesProntas(lugar)];
}

/** As palavras, os tipos, as funções da biblioteca e os trechos que cabem no lugar. */
function opcoesProntas(lugar: Lugar): Opcao[] {
  const instrucao = lugar.tipo === 'instrucao';
  const trechos = trechosDoLugar(true, lugar);
  const rotulos = palavrasDosTrechos(trechos);
  const fixas = OPCOES_FIXAS.filter((c) => !rotulos.has(c.label)).map((c, k) => ({
    c,
    grupo: c.type === 'keyword' ? (instrucao && COMECAM.has(c.label) ? 3.5 : 6) : 4,
    ordem: ordemComum(c.label, 1000 + k),
    filtro: c.label,
  }));
  return fixas.filter((o) => cabe(lugar, o.c.type || '', o.c.label, false)).concat(trechos);
}

export function filtrarOpcoes(from: number, lista: Opcao[], consulta: string) {
  return resultado(from, lista, consulta);
}

/**
 * Tab com a lista ainda a caminho: aceita na hora a melhor opção que o texto dá,
 * para quem digita `escr` e Tab num fôlego só.
 */
export function melhorPeloTexto(view: EditorView, de: number, ate: number): boolean {
  const daLinha = lugarDe(view.state, de);
  if (daLinha.tipo === 'nada' || daLinha.tipo === 'para') return false;
  const { lugar, pesar } = balanca(view.state, de, ate, daLinha);
  const opcoes = pesar(marcar(view.state, opcoesDoTexto(view.state, lugar)));
  const c = resultado(de, opcoes.concat(deFora(opcoes, opcoes, false)), view.state.sliceDoc(de, ate), [], lugar.tipo === 'membro')?.options[0];
  if (!c || classeDaOpcao(c) > 1 || !mudaOTexto(view.state, c)) return false;
  if (typeof c.apply === 'function') c.apply(view, c, de, ate);
  else view.dispatch({ changes: { from: de, to: ate, insert: c.label }, selection: { anchor: de + c.label.length }, userEvent: 'input.complete', annotations: pickedCompletion.of(c) });
  return true;
}

// ----- o que cabe onde o cursor está ----------------------------------------------------------

/**
 * O lugar da palavra: `nada` quando ela é um nome novo (depois de `var`, `funcao`,
 * um parâmetro), um número, um texto ou um comentário; `tipo` depois de `:`;
 * `membro` no corpo de uma classe; `instrucao` no começo de uma linha de código.
 */
export interface Lugar {
  tipo: 'nada' | 'tipo' | 'membro' | 'instrucao' | 'para' | 'abstrata' | 'expressao';
  /** Depois de `novo`: a classe entra com os parênteses. */
  novo?: boolean;
  /** Depois do `}` que fecha um bloco, na mesma linha. */
  depoisDeBloco?: boolean;
  /** Depois do ponto: os membros de um valor. */
  ponto?: boolean;
}

const NAO_LETRA = '(?:^|[^\\p{L}\\p{N}_.])';
const NOME = '[\\p{L}_][\\p{L}\\p{N}_]*';
const MODIFICADORES = '(?:(?:publico|privado|protegido|estatico|estatica|abstrato|abstrata|final|fixo|tarefa|operador)\\s+)*';
const RE_NOME_NOVO = new RegExp(`${NAO_LETRA}(?:(?:var|variavel|const|constante|fixo)(?:\\s+[^=:;(]*,)?|funcao|classe(?:\\s+(?:abstrata|abstrato|final))?|interface|enumeracao|registro|modulo|como|para\\s+cada)\\s+(?:\\((?:[^()]*,)?\\s*)?$|${NAO_LETRA}(?:peg(?:ue|ar)|para)\\s*\\((?:[^();]*,)?\\s*$`, 'u');
const RE_TIPO_DE_NOME = new RegExp(`${NAO_LETRA}(?:var|variavel|const|constante|fixo)\\s+${NOME}\\s*:\\s*$|${NAO_LETRA}(?:herda|mescla|extensao)\\s+$|${NAO_LETRA}implementa\\s+(?:${NOME}\\s*,\\s*)*$`, 'u');
const RE_RETORNO = new RegExp(`(?:${NAO_LETRA}funcao|^\\s*${MODIFICADORES}${NOME}\\s*\\().*\\)\\s*:\\s*$`, 'u');
/** `Pilha<`, `dicionario<texto, `: dentro do `<` vem um tipo. */
const RE_GENERICO = /(?:(?:^|[^\p{L}\p{N}_])(?:dicion[aá]rio|conjunto)|\p{Lu}[\p{L}\p{N}_]*)<(?:[^<>();]*,)?\s*$/u;
const RE_ABRE_PARAMETROS = new RegExp(`${NAO_LETRA}(?:funcao(?:\\s+${NOME})?|construtor|registro\\s+${NOME})\\s*(?:<[^>()]*>)?\\s*$`, 'u');
const RE_METODO = new RegExp(`^\\s*${MODIFICADORES}(?:(?:obter|definir)\\s+)?(?:${NOME}|operador\\s*[^\\p{L}\\s(]+|[^\\p{L}\\s(]+)\\s*(?:<[^>()]*>)?\\s*$`, 'u');
const RE_CORPO = new RegExp(`^\\s*(?:(?:exportar|abstrata|final|estatica|publico|privado)\\s+)*(classe|interface|registro|extensao|enumeracao)(?![\\p{L}\\p{N}_])`, 'u');
const RE_CAMPO = new RegExp(`^\\s*${MODIFICADORES}${NOME}\\s*:\\s*$`, 'u');
const MEMBROS = new Set(['construtor', 'publico', 'privado', 'protegido', 'estatico', 'abstrata', 'abstrato', 'operador', 'obter', 'definir', 'final', 'const', 'classe', 'enumeracao', 'var', 'funcao']);

const semAcentoTexto = (t: string) => t.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

export function lugarDe(st: EditorState, de: number, explicito = false): Lugar {
  const l = st.doc.lineAt(de);
  const s = situacaoEm(st, de);
  if (s.em !== 'codigo') return { tipo: 'nada' };
  let antes = l.text.slice(0, de - l.from);
  if (s.interpolado) return { tipo: 'expressao', novo: /(?:^|\W)novo\s+$/.test(antes) };
  if (/\d$/.test(antes) || (!explicito && /(?:^|[^\p{L}\p{N}_])\d[\d_]*\.$/u.test(antes))) return { tipo: 'nada' };
  antes = semAcentoTexto(antes);
  // `classe a`: um nome de classe começa por maiúscula, então a minúscula é o `abstrata`
  if (/(?:^|[^\p{L}\p{N}_.])classe\s+$/u.test(antes) && /^\p{Ll}/u.test(st.sliceDoc(de, de + 1))) return { tipo: 'abstrata' };
  if (RE_NOME_NOVO.test(antes)) return { tipo: 'nada' };
  if (new RegExp(`${NAO_LETRA}para\\s+$`, 'u').test(antes)) return { tipo: 'para' };
  if (RE_TIPO_DE_NOME.test(antes) || RE_RETORNO.test(antes) || RE_GENERICO.test(l.text.slice(0, de - l.from))) return { tipo: 'tipo' };
  const texto = trechoAntes(st, de, 20000);
  const abertos = abertosNoFim(texto);
  const topo = abertos[abertos.length - 1];
  const linhaDe = (i: number) => semAcentoTexto(texto.slice(texto.lastIndexOf('\n', i - 1) + 1, i));
  const corpo = (a: typeof topo | undefined) => (a?.c === '{' ? RE_CORPO.exec(linhaDe(a.em))?.[1] : undefined);
  if (topo?.c === '(') {
    const cabeca = linhaDe(topo.em).replace(/^.*[{;}]/, '');
    if (RE_ABRE_PARAMETROS.test(cabeca) || (RE_METODO.test(cabeca) && corpo(abertos[abertos.length - 2]))) {
      const parametro = texto.slice(topo.em + 1).split(',').pop()!;
      if (!parametro.trim() || /^\s*\.\.\.\s*$/.test(parametro)) return { tipo: 'nada' };
      if (/:\s*$/.test(parametro)) return { tipo: 'tipo' };
    }
  }
  const dono = corpo(topo);
  if (dono) {
    if (RE_CAMPO.test(antes)) return { tipo: 'tipo' };
    if (new RegExp(`^\\s*${MODIFICADORES}$`, 'u').test(antes)) return { tipo: dono === 'enumeracao' ? 'nada' : 'membro' };
  }
  if (/\}\s*$/.test(antes)) return { tipo: 'instrucao', depoisDeBloco: true };
  if (/(?:^|[{;]|(?:^|[^\p{L}\p{N}_])(?:senao|faca|entao|repita)|^\s*(?:caso\s.*|padrao\s*):)\s*$/u.test(antes) && (!topo || topo.c === '{')) return { tipo: 'instrucao' };
  return { tipo: 'expressao', novo: /(?:^|\W)novo\s+$/.test(antes) };
}

/** A opção faz sentido neste lugar? */
function cabe(lugar: Lugar, tipo: string, rotulo: string, gerada: boolean) {
  if (lugar.tipo === 'tipo') return ['class', 'interface', 'enum', 'type'].includes(tipo) || rotulo === 'funcao';
  if (lugar.tipo === 'membro') return gerada || (tipo === 'keyword' && MEMBROS.has(rotulo));
  if (lugar.tipo === 'para') return rotulo === 'cada';
  if (lugar.tipo === 'abstrata') return rotulo === 'abstrata';
  return true;
}

const RE_PALAVRA = /[\p{L}_][\p{L}\p{N}_]*/u;

/** Sugestões do núcleo, com as do texto como reserva enquanto ele não responde. */
export async function completarSemantico(cx: CompletionContext): Promise<CompletionResult | null> {
  const palavra = cx.matchBefore(RE_PALAVRA);
  const de = palavra ? palavra.from : cx.pos;
  const depoisDoPonto = de > 0 && cx.state.sliceDoc(de - 1, de) === '.' && cx.state.sliceDoc(de - 2, de) !== '..';
  if (!palavra && !depoisDoPonto && !cx.explicit) return null;
  const linha = cx.state.doc.lineAt(cx.pos);
  const ehImport = /^\s*importar\b/.test(linha.text);
  // o nome do arquivo em `importar x de "..."` é um texto, e tem sugestões
  const daLinha: Lugar = ehImport ? { tipo: 'expressao' } : lugarDe(cx.state, de, cx.explicit);
  if (daLinha.tipo === 'nada') return null;
  const { lugar, pesar } = balanca(cx.state, de, cx.pos, daLinha);
  lugar.ponto = depoisDoPonto;
  const consulta = cx.state.sliceDoc(de, cx.pos);
  const comeco = lugar.tipo === 'membro';
  let reserva: Opcao[] = [];
  const doTexto = () => {
    if (ehImport) return /importar\s+[\p{L}_]*$/u.test(linha.text.slice(0, cx.pos - linha.from)) ? completarGandr(cx) : null;
    if (depoisDoPonto) return null;
    reserva = pesar(marcar(cx.state, opcoesDoTexto(cx.state, lugar)));
    return resultado(de, reserva.concat(deFora(reserva, reserva, false)), consulta, reserva, comeco);
  };
  if (!fonte || lugar.tipo === 'para' || lugar.tipo === 'abstrata') return doTexto();
  const r = await consultar(cx.state.doc.toString(), 'textDocument/completion', { position: paraLsp(cx.state.doc, cx.pos) });
  if (cx.aborted) return null;
  const itens: any[] = Array.isArray(r) ? r : r?.items || [];
  if (!r || !itens.length) return doTexto();
  const fora: string[] | undefined = r.gandr?.foraDoNivel;
  const lista = pesar(marcar(cx.state, opcoesDoServidor(itens, !depoisDoPonto && !ehImport, lugar), fora));
  if (!ehImport) lista.push(...deFora(lista, depoisDoPonto ? lista : pesar(marcar(cx.state, opcoesProntas(lugar), fora)), depoisDoPonto));
  const certas = resultado(de, lista, consulta, [], comeco);
  if (certas || depoisDoPonto || ehImport || consulta.length < 4) return certas;
  // nada casa: um erro de digitação ainda acha a palavra certa
  return resultado(de, [], consulta, pesar(marcar(cx.state, opcoesDoTexto(cx.state, lugar), fora)));
}

// ----- avisos curtos perto do cursor ("não achei a definição") --------------------------------

const avisoEfeito = StateEffect.define<{ pos: number; texto: string } | null>();
const campoAviso = StateField.define<Tooltip | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(avisoEfeito)) return e.value ? criarAviso(e.value.pos, e.value.texto) : null;
    if (v && (tr.docChanged || tr.selection)) return null;
    return v;
  },
  provide: (f) => showTooltip.from(f),
});

function criarAviso(pos: number, texto: string): Tooltip {
  return {
    pos,
    above: true,
    create: () => {
      const dom = document.createElement('div');
      dom.className = 'sem-aviso';
      dom.textContent = texto;
      return { dom };
    },
  };
}

let temporizadorAviso: ReturnType<typeof setTimeout> | undefined;
export function avisar(view: EditorView, texto: string) {
  view.dispatch({ effects: avisoEfeito.of({ pos: view.state.selection.main.head, texto }) });
  clearTimeout(temporizadorAviso);
  temporizadorAviso = setTimeout(() => {
    if (view.state.field(campoAviso, false)) view.dispatch({ effects: avisoEfeito.of(null) });
  }, 2200);
}

// ----- ajuda de assinatura ---------------------------------------------------------------------

const assinaturaEfeito = StateEffect.define<Tooltip | null>();
const campoAssinatura = StateField.define<Tooltip | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(assinaturaEfeito)) return e.value;
    if (v && tr.docChanged) return { ...v, pos: tr.changes.mapPos(v.pos) };
    return v;
  },
  provide: (f) => showTooltip.from(f),
});

// última resposta e a versão mostrada; Alt+seta para cima e para baixo passa pelas versões
// de um método sobrecarregado, como no Rider e no VS Code
let ultimaAssinatura: { r: any; pos: number; versao: number | null } | null = null;

function corpoAssinatura(r: any, versao: number | null = null): HTMLElement | null {
  const sigs: any[] = r?.signatures || [];
  if (!sigs.length) return null;
  const mostrada = Math.min(versao ?? r.activeSignature ?? 0, sigs.length - 1);
  const s = sigs[mostrada] || sigs[0];
  const ativo = s.activeParameter ?? r.activeParameter ?? 0;
  const dom = document.createElement('div');
  dom.className = 'sem-assinatura';
  const linha = document.createElement('code');
  linha.className = 'sem-assinatura-linha';
  const rotulo: string = s.label || '';
  const params: any[] = s.parameters || [];
  const p = params[ativo];
  let ini = -1;
  let fim = -1;
  if (p) {
    if (Array.isArray(p.label)) [ini, fim] = p.label;
    else if (typeof p.label === 'string') {
      // o parâmetro dentro dos parênteses (não um trecho igual no nome)
      let busca = rotulo.indexOf('(') + 1;
      for (let k = 0; k <= ativo; k++) {
        const achou = rotulo.indexOf(params[k]?.label ?? '', busca);
        if (achou < 0) break;
        if (k === ativo) {
          ini = achou;
          fim = achou + p.label.length;
        }
        busca = achou + String(params[k]?.label ?? '').length;
      }
    }
  }
  if (ini >= 0 && fim > ini) {
    const forte = document.createElement('strong');
    forte.textContent = rotulo.slice(ini, fim);
    linha.append(rotulo.slice(0, ini), forte, rotulo.slice(fim));
  } else linha.textContent = rotulo;
  dom.append(linha);
  if (sigs.length > 1) {
    const n = document.createElement('span');
    n.className = 'sem-assinatura-n';
    n.textContent = `${mostrada + 1} de ${sigs.length}`;
    n.title = 'Alt+seta para cima e para baixo mostram as outras versões';
    dom.append(n);
  }
  const doc = textoDoHover(p?.documentation) || textoDoHover(s.documentation);
  if (doc) dom.append(markdown(doc));
  return dom;
}

const pedirAssinatura = ViewPlugin.fromClass(
  class {
    temporizador: ReturnType<typeof setTimeout> | undefined;
    pedido = 0;
    constructor(readonly view: EditorView) {}
    update(u: ViewUpdate) {
      const aberto = !!u.state.field(campoAssinatura, false);
      let abriu = false;
      for (const tr of u.transactions) {
        if (!tr.isUserEvent('input')) continue;
        tr.changes.iterChanges((_a, _b, _c, _d, ins) => {
          if (/[(,]/.test(ins.toString())) abriu = true;
        });
      }
      if (abriu || (aberto && (u.docChanged || u.selectionSet))) this.agendar(abriu ? 0 : 90);
    }
    agendar(ms: number) {
      clearTimeout(this.temporizador);
      this.temporizador = setTimeout(() => this.pedir(), ms);
    }
    async pedir() {
      const v = this.view;
      const n = ++this.pedido;
      const pos = v.state.selection.main.head;
      const r = await consultar(v.state.doc.toString(), 'textDocument/signatureHelp', { position: paraLsp(v.state.doc, pos) });
      if (n !== this.pedido || v.state.selection.main.head !== pos) return;
      // a versão escolhida à mão continua enquanto a ajuda está aberta
      const aberta = !!v.state.field(campoAssinatura, false);
      const versao = aberta && ultimaAssinatura ? ultimaAssinatura.versao : null;
      ultimaAssinatura = r?.signatures?.length ? { r, pos, versao } : null;
      const dom = corpoAssinatura(r, versao);
      v.dispatch({ effects: assinaturaEfeito.of(dom ? { pos, above: true, create: () => ({ dom }) } : null) });
    }
    destroy() {
      clearTimeout(this.temporizador);
    }
  },
);

function fecharAssinatura(v: EditorView) {
  if (!v.state.field(campoAssinatura, false)) return false;
  ultimaAssinatura = null;
  v.dispatch({ effects: assinaturaEfeito.of(null) });
  return true;
}

function trocarVersao(v: EditorView, passo: number) {
  const aberta = v.state.field(campoAssinatura, false);
  const u = ultimaAssinatura;
  const total = u?.r?.signatures?.length ?? 0;
  if (!aberta || !u || total < 2) return false;
  const atual = u.versao ?? Math.min(u.r.activeSignature ?? 0, total - 1);
  u.versao = (atual + passo + total) % total;
  const dom = corpoAssinatura(u.r, u.versao);
  if (dom) v.dispatch({ effects: assinaturaEfeito.of({ pos: aberta.pos, above: true, create: () => ({ dom }) }) });
  return true;
}

// ----- explicação ao parar o mouse ------------------------------------------------------------

/**
 * Quem dá o valor de uma expressão no passo a passo (nulo: nenhuma execução
 * gravada). O valor aparece em cima da explicação ao parar o mouse num nome,
 * num campo (`conta.saldo`) ou num trecho selecionado.
 */
let avaliador: ((expressao: string) => Promise<string | null>) | null = null;
export function definirAvaliador(f: typeof avaliador) {
  avaliador = f;
}

/** A expressão sob o mouse: a seleção que o contém, ou o nome com os campos antes dele. */
function expressaoEm(view: EditorView, pos: number): { de: number; ate: number; texto: string } | null {
  const sel = view.state.selection.main;
  if (!sel.empty && sel.from <= pos && pos <= sel.to && sel.to - sel.from <= 120) {
    const texto = view.state.sliceDoc(sel.from, sel.to).trim();
    if (texto && !texto.includes('\n')) return { de: sel.from, ate: sel.to, texto };
  }
  const linha = view.state.doc.lineAt(pos);
  const t = linha.text;
  const ehNome = (c: string) => /[\p{L}\p{N}_]/u.test(c);
  let i = pos - linha.from;
  let f = i;
  while (i > 0 && ehNome(t[i - 1])) i--;
  while (f < t.length && ehNome(t[f])) f++;
  if (i === f || /\d/.test(t[i])) return null;
  // campos antes do nome: a.b.c
  while (i > 1 && t[i - 1] === '.' && ehNome(t[i - 2])) {
    i--;
    while (i > 0 && ehNome(t[i - 1])) i--;
  }
  return { de: linha.from + i, ate: linha.from + f, texto: t.slice(i, f) };
}

function escaparMd(s: string) {
  return s.replace(/`/g, "'");
}

const explicacao = hoverTooltip(
  async (view, pos) => {
    if (!fonte && !avaliador) return null;
    const expr = avaliador ? expressaoEm(view, pos) : null;
    const [r, valor] = await Promise.all([
      fonte ? consultar(view.state.doc.toString(), 'textDocument/hover', { position: paraLsp(view.state.doc, pos) }) : null,
      expr && avaliador ? avaliador(expr.texto).catch(() => null) : null,
    ]);
    let md = textoDoHover(r?.contents);
    if (valor !== null && valor !== undefined && expr) {
      const curto = valor.length > 400 ? `${valor.slice(0, 400)}…` : valor;
      md = `\`${escaparMd(expr.texto)} = ${escaparMd(curto)}\`` + (md.trim() ? `\n\n${md}` : '');
    }
    if (!md.trim()) return null;
    const de = r?.range ? deLsp(view.state.doc, r.range.start) : (expr?.de ?? pos);
    const ate = r?.range ? deLsp(view.state.doc, r.range.end) : (expr?.ate ?? pos);
    return {
      pos: de,
      end: ate,
      above: true,
      create: () => {
        const dom = markdown(md);
        dom.classList.add('sem-hover');
        return { dom };
      },
    };
  },
  { hoverTime: 380 },
);

// ----- ir para a definição -------------------------------------------------------------------

async function irParaDefinicao(view: EditorView, pos = view.state.selection.main.head) {
  if (!fonte) return false;
  const r = await consultar(view.state.doc.toString(), 'textDocument/definition', { position: paraLsp(view.state.doc, pos) });
  const loc = Array.isArray(r) ? r[0] : r;
  const nome: string | undefined = loc?.uri ?? loc?.targetUri;
  const trecho: IntervaloLsp | undefined = loc?.targetSelectionRange ?? loc?.range ?? loc?.targetRange;
  if (!nome || !trecho) {
    avisar(view, 'A declaração deste nome não foi encontrada.');
    return true;
  }
  if (nome === fonte.ativo()) {
    const de = deLsp(view.state.doc, trecho.start);
    const ate = deLsp(view.state.doc, trecho.end);
    view.dispatch({ selection: { anchor: de, head: ate }, effects: EditorView.scrollIntoView(de, { y: 'center' }), userEvent: 'select.definicao' });
    view.focus();
  } else fonte.abrirEm(nome, trecho);
  return true;
}

const cliqueDefinicao = EditorView.domEventHandlers({
  mousedown(e, view) {
    if (!(e.ctrlKey || e.metaKey) || e.button !== 0 || e.altKey || e.shiftKey || !fonte) return false;
    const pos = view.posAtCoords({ x: e.clientX, y: e.clientY });
    if (pos === null) return false;
    e.preventDefault();
    view.dispatch({ selection: { anchor: pos } });
    void irParaDefinicao(view, pos);
    return true;
  },
});

// ----- renomear ----------------------------------------------------------------------------------

interface Renomeacao {
  pos: number;
  nome: string;
  erro?: string;
}

const renomearEfeito = StateEffect.define<Renomeacao | null>();
const campoRenomear = StateField.define<Renomeacao | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(renomearEfeito)) return e.value;
    if (v && tr.docChanged) return null;
    return v;
  },
  provide: (f) => showPanel.from(f, (r) => (r ? (view) => painelRenomear(view, r) : null)),
});

function painelRenomear(view: EditorView, r: Renomeacao): Panel {
  const dom = document.createElement('form');
  dom.className = 'sem-renomear';
  const rotulo = document.createElement('label');
  rotulo.textContent = `Renomear ${r.nome} para`;
  const campo = document.createElement('input');
  campo.value = r.nome;
  campo.spellcheck = false;
  campo.setAttribute('autocapitalize', 'off');
  campo.setAttribute('aria-label', 'Novo nome');
  rotulo.append(campo);
  const dica = document.createElement('span');
  dica.className = r.erro ? 'sem-renomear-erro' : 'sem-renomear-dica';
  dica.textContent = r.erro || 'Enter renomeia em todo o projeto, Esc cancela';
  dom.append(rotulo, dica);
  const fechar = () => {
    view.dispatch({ effects: renomearEfeito.of(null) });
    view.focus();
  };
  campo.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      fechar();
    }
  });
  dom.addEventListener('submit', (e) => {
    e.preventDefault();
    const novo = campo.value.trim();
    if (!novo || novo === r.nome) return fechar();
    void aplicarRenomear(view, r, novo, dica);
  });
  return {
    dom,
    top: true,
    mount: () => {
      campo.focus();
      campo.select();
    },
  };
}

async function aplicarRenomear(view: EditorView, r: Renomeacao, novo: string, dica: HTMLElement) {
  if (!fonte) return;
  dica.className = 'sem-renomear-dica';
  dica.textContent = 'Renomeando...';
  const texto = view.state.doc.toString();
  const res = await consultarComErro(texto, 'textDocument/rename', { position: paraLsp(view.state.doc, r.pos), newName: novo });
  if (typeof res === 'string' || !res) {
    dica.className = 'sem-renomear-erro';
    dica.textContent = typeof res === 'string' ? res : 'Não foi possível renomear agora.';
    return;
  }
  if (view.state.doc.toString() !== texto) return; // o texto mudou no meio
  const porArquivo = new Map<string, TrocaLsp[]>();
  for (const [nome, trocas] of Object.entries(res.changes || {})) porArquivo.set(nome, trocas as TrocaLsp[]);
  for (const d of res.documentChanges || []) {
    if (d?.textDocument?.uri && Array.isArray(d.edits)) porArquivo.set(d.textDocument.uri, [...(porArquivo.get(d.textDocument.uri) || []), ...d.edits]);
  }
  let total = 0;
  const ativo = fonte.ativo();
  for (const [nome, trocas] of porArquivo) {
    total += trocas.length;
    if (nome === ativo) view.dispatch({ changes: mudancasDe(view.state.doc, trocas), effects: renomearEfeito.of(null), userEvent: 'input.renomear' });
    else fonte.editarArquivo(nome, trocas);
  }
  view.dispatch({ effects: renomearEfeito.of(null) });
  view.focus();
  const arquivos = porArquivo.size;
  avisar(view, `${total} ${total === 1 ? 'troca' : 'trocas'}${arquivos > 1 ? ` em ${arquivos} arquivos` : ''}.`);
}

/** Como consultar, mas devolve o texto do erro do núcleo (o nome inválido, por exemplo). */
async function consultarComErro(texto: string, metodo: string, params: object): Promise<any> {
  if (!fonte) return null;
  try {
    return await fonte.consultar(metodo, params, texto);
  } catch (e) {
    return String((e as Error)?.message || e);
  }
}

export async function comecarRenomear(view: EditorView) {
  if (!fonte) return false;
  const pos = view.state.selection.main.head;
  const res = await consultarComErro(view.state.doc.toString(), 'textDocument/prepareRename', { position: paraLsp(view.state.doc, pos) });
  if (!res || typeof res === 'string' || res.defaultBehavior) {
    avisar(view, typeof res === 'string' ? res : 'Não dá para renomear isto.');
    return true;
  }
  const trecho: IntervaloLsp | undefined = res.range ?? res;
  if (!trecho?.start) {
    avisar(view, 'Não dá para renomear isto.');
    return true;
  }
  const de = deLsp(view.state.doc, trecho.start);
  const ate = deLsp(view.state.doc, trecho.end);
  view.dispatch({ effects: renomearEfeito.of({ pos: de, nome: res.placeholder || view.state.sliceDoc(de, ate) }) });
  return true;
}

// ----- montagem ---------------------------------------------------------------------------------

/** Menos do que isto ao lado da lista, e a ajuda vai para baixo dela. */
const LARGURA_MINIMA = 210;

/**
 * Onde fica a ajuda da opção: ao lado da lista, dentro do editor (o painel dele corta o que
 * passa); sem espaço, embaixo da lista; sem espaço nenhum, não aparece. Nunca cobre as opções.
 */
function lugarDaAjuda(view: EditorView, lista: Retangulo, opcao: Retangulo, ajuda: Retangulo, espaco: Retangulo) {
  const editor = view.dom.getBoundingClientRect();
  const area = { left: Math.max(espaco.left, editor.left), right: Math.min(espaco.right, editor.right), bottom: Math.min(espaco.bottom, editor.bottom) };
  const altura = ajuda.bottom - ajuda.top;
  const direita = area.right - lista.right - 18;
  const esquerda = lista.left - area.left - 18;
  if (Math.max(direita, esquerda) >= LARGURA_MINIMA) {
    const lado = direita >= LARGURA_MINIMA ? 'right' : 'left';
    const topo = Math.max(0, Math.min(opcao.top, area.bottom - altura - 6) - lista.top);
    return { style: `top: ${topo}px; max-width: ${Math.min(320, lado === 'right' ? direita : esquerda)}px`, class: `cm-completionInfo-${lado}` };
  }
  if (area.bottom - lista.bottom < altura + 12) return { style: 'display: none', class: '' };
  return { style: `top: ${lista.bottom - lista.top + 6}px; left: 0; max-width: ${Math.min(420, area.right - lista.left - 12)}px`, class: '' };
}

interface Retangulo {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

export function semantica(): Extension[] {
  return [
    autocompletion({ positionInfo: lugarDaAjuda }),
    campoAviso,
    campoAssinatura,
    campoRenomear,
    pedirAssinatura,
    explicacao,
    cliqueDefinicao,
    lembrarEscolhas,
    Prec.high(
      keymap.of([
        { key: 'Escape', run: fecharAssinatura },
        { key: 'Alt-ArrowUp', run: (v) => trocarVersao(v, -1) },
        { key: 'Alt-ArrowDown', run: (v) => trocarVersao(v, 1) },
        { key: 'F12', run: (v) => (fonte ? (void irParaDefinicao(v), true) : false) },
        { key: 'F2', run: (v) => (fonte ? (void comecarRenomear(v), true) : false) },
        { key: 'Mod-Shift-Space', run: (v) => (fonte ? (void pedirAssinaturaAgora(v), true) : false) },
      ]),
    ),
  ];
}

function pedirAssinaturaAgora(v: EditorView) {
  const p = v.plugin(pedirAssinatura);
  p?.agendar(0);
}
