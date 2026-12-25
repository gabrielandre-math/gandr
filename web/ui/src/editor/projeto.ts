// O projeto inteiro no editor, como num IDE profissional: hierarquia de tipos
// (Ctrl+H) e de chamadas (Ctrl+Alt+H) em árvore que abre aos poucos, e buscar
// e substituir em todos os arquivos (Ctrl+Shift+F e Ctrl+Shift+R). As
// hierarquias vêm do servidor de linguagem; a busca é só texto e roda aqui.
import { Prec, StateEffect, StateField, type Extension } from '@codemirror/state';
import { EditorView, keymap, showPanel, ViewPlugin, type Panel } from '@codemirror/view';
import { avisar, consultar, deLsp, fonteSemantica, paraLsp, type IntervaloLsp, type PosicaoLsp, type TrocaLsp } from './semantica';

// ----- partes comuns --------------------------------------------------------------------------

const SVG_FECHAR = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8"/></svg>';
const SVG_SETA = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 4l4 4-4 4"/></svg>';

function el<K extends keyof HTMLElementTagNameMap>(tag: K, classe = '', texto = ''): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (classe) e.className = classe;
  if (texto) e.textContent = texto;
  return e;
}

/** Abre um trecho do projeto: no arquivo aberto, seleciona; em outro, abre a aba. */
function abrir(view: EditorView, arquivo: string, trecho: IntervaloLsp) {
  const f = fonteSemantica();
  if (!f) return;
  if (arquivo === f.ativo()) {
    const de = deLsp(view.state.doc, trecho.start);
    const ate = deLsp(view.state.doc, trecho.end);
    view.dispatch({ selection: { anchor: de, head: ate }, effects: EditorView.scrollIntoView(de, { y: 'center' }) });
  } else f.abrirEm(arquivo, trecho);
}

function botaoFechar(rotulo: string, aoFechar: () => void) {
  const b = el('button', 'sem-usos-fechar');
  b.type = 'button';
  b.setAttribute('aria-label', rotulo);
  b.innerHTML = SVG_FECHAR;
  b.addEventListener('click', aoFechar);
  return b;
}

// ----- hierarquias ----------------------------------------------------------------------------

/** Item de hierarquia do protocolo (TypeHierarchyItem ou CallHierarchyItem). */
export interface ItemHierarquia {
  name: string;
  kind: number;
  detail?: string;
  uri: string;
  range: IntervaloLsp;
  selectionRange: IntervaloLsp;
  data?: unknown;
}

export type ModoHierarquia = 'tipos' | 'chamadas';
/** Tipos: acima são os supertipos, abaixo os subtipos. Chamadas: acima quem chama, abaixo o que é chamado. */
export type Sentido = 'acima' | 'abaixo';

const METODO: Record<ModoHierarquia, Record<Sentido, string>> = {
  tipos: { acima: 'typeHierarchy/supertypes', abaixo: 'typeHierarchy/subtypes' },
  chamadas: { acima: 'callHierarchy/incomingCalls', abaixo: 'callHierarchy/outgoingCalls' },
};

const ABAS: Record<ModoHierarquia, Record<Sentido, string>> = {
  tipos: { acima: 'Supertipos', abaixo: 'Subtipos' },
  chamadas: { acima: 'Quem chama', abaixo: 'O que chama' },
};

/** Um filho da árvore: o item e, nas chamadas, onde ficam as chamadas (para abrir nelas). */
export interface NoHierarquia {
  item: ItemHierarquia;
  /** Arquivo e trechos das chamadas (vazio: abre a declaração do item). */
  chamadas: { arquivo: string; trechos: IntervaloLsp[] };
}

/** Lê a resposta do servidor como filhos da árvore, na ordem do arquivo e da linha. */
export function filhosDaResposta(modo: ModoHierarquia, sentido: Sentido, pai: ItemHierarquia, r: any): NoHierarquia[] {
  if (!Array.isArray(r)) return [];
  const nos: NoHierarquia[] = [];
  for (const x of r) {
    if (modo === 'tipos') {
      if (x?.name && x.uri) nos.push({ item: x, chamadas: { arquivo: x.uri, trechos: [] } });
      continue;
    }
    const item = sentido === 'acima' ? x?.from : x?.to;
    if (!item?.name || !item.uri) continue;
    const trechos: IntervaloLsp[] = Array.isArray(x.fromRanges) ? x.fromRanges : [];
    // quem chama: as chamadas estão no arquivo dele; o que chama: no arquivo do pai
    const arquivo = sentido === 'acima' ? item.uri : pai.uri;
    nos.push({ item, chamadas: { arquivo, trechos } });
  }
  const linha = (n: NoHierarquia) => n.item.selectionRange?.start?.line ?? 0;
  return nos.sort((a, b) => a.item.uri.localeCompare(b.item.uri) || linha(a) - linha(b) || a.item.name.localeCompare(b.item.name));
}

const chaveDoItem = (i: ItemHierarquia) => `${i.uri}:${i.selectionRange?.start?.line}:${i.selectionRange?.start?.character}:${i.name}`;

interface Hierarquia {
  modo: ModoHierarquia;
  sentido: Sentido;
  raiz: ItemHierarquia;
}

let hierarquiaAberta: Hierarquia | null = null;
let hierarquiaFocada = false;
const hierarquiaEfeito = StateEffect.define<Hierarquia | null>();
const campoHierarquia = StateField.define<Hierarquia | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(hierarquiaEfeito)) return e.value;
    return v;
  },
  provide: (f) => showPanel.from(f, (h) => (h ? (view) => painelHierarquia(view, h) : null)),
});

function mostrarHierarquia(view: EditorView, h: Hierarquia | null, focar = true) {
  hierarquiaAberta = h;
  hierarquiaFocada = focar && !!h;
  view.dispatch({ effects: hierarquiaEfeito.of(h) });
  if (!h) view.focus();
}

function painelHierarquia(view: EditorView, h: Hierarquia): Panel {
  const dom = el('section', 'sem-usos sem-hier');
  const titulo = h.modo === 'tipos' ? 'Hierarquia de tipos' : 'Hierarquia de chamadas';
  dom.setAttribute('aria-label', `${titulo} de ${h.raiz.name}`);
  const topo = el('header', 'sem-usos-topo');
  const h3 = el('h3');
  h3.append(`${titulo} de `);
  h3.append(el('code', '', h.raiz.name));
  const abas = el('div', 'sem-hier-abas');
  abas.setAttribute('role', 'tablist');
  for (const s of ['acima', 'abaixo'] as Sentido[]) {
    const b = el('button', 'sem-hier-aba', ABAS[h.modo][s]);
    b.type = 'button';
    b.setAttribute('role', 'tab');
    b.setAttribute('aria-selected', String(s === h.sentido));
    b.addEventListener('click', () => s !== h.sentido && mostrarHierarquia(view, { ...h, sentido: s }));
    abas.append(b);
  }
  const dica = el('span', 'sem-usos-dica', 'Use as setas para navegar, Enter para abrir e Esc para fechar');
  topo.append(h3, abas, dica, botaoFechar(`Fechar a ${titulo.toLowerCase()}`, () => mostrarHierarquia(view, null)));
  const arvore = el('div', 'sem-usos-lista sem-hier-arvore');
  arvore.tabIndex = 0;
  arvore.setAttribute('role', 'tree');
  arvore.setAttribute('aria-label', `${ABAS[h.modo][h.sentido]} de ${h.raiz.name}`);
  dom.append(topo, arvore);

  interface Linha {
    no: NoHierarquia;
    dom: HTMLElement;
    filhos: HTMLElement;
    nivel: number;
    caminho: Set<string>;
    aberto: boolean;
    carregado: boolean;
    folha: boolean;
  }
  const linhas: Linha[] = [];
  let escolhida: Linha | null = null;
  let seq = 0;

  const visiveis = () => linhas.filter((l) => l.dom.isConnected && !l.dom.closest('.sem-hier-filhos[hidden]'));
  const escolher = (l: Linha | null | undefined) => {
    if (!l) return;
    escolhida?.dom.removeAttribute('aria-selected');
    escolhida = l;
    l.dom.setAttribute('aria-selected', 'true');
    arvore.setAttribute('aria-activedescendant', l.dom.id);
    l.dom.scrollIntoView?.({ block: 'nearest' });
  };
  const abrirNo = (l: Linha) => {
    const { item, chamadas } = l.no;
    if (chamadas.trechos.length) abrir(view, chamadas.arquivo, chamadas.trechos[0]);
    else abrir(view, item.uri, item.selectionRange);
  };

  const novaLinha = (no: NoHierarquia, nivel: number, caminho: Set<string>, pai: HTMLElement) => {
    const chave = chaveDoItem(no.item);
    const repetido = caminho.has(chave);
    const proprio = new Set(caminho).add(chave);
    const li = el('div', 'sem-hier-no');
    const linha = el('div', 'sem-hier-linha');
    linha.id = `sem-hier-${++seq}`;
    linha.setAttribute('role', 'treeitem');
    linha.setAttribute('aria-level', String(nivel + 1));
    linha.style.paddingLeft = `${10 + nivel * 16}px`;
    const seta = el('span', 'sem-hier-seta');
    seta.innerHTML = SVG_SETA;
    const nome = el('code', 'sem-hier-nome', no.item.name);
    const onde = el('span', 'sem-hier-onde');
    const n = no.chamadas.trechos.length;
    const local = no.item.detail || no.item.uri;
    onde.textContent = n > 1 ? `${local}, ${n} chamadas` : local;
    linha.append(seta, nome, onde);
    if (repetido) linha.append(el('span', 'sem-hier-onde', 'chamada recursiva'));
    const filhos = el('div', 'sem-hier-filhos');
    filhos.setAttribute('role', 'group');
    filhos.hidden = true;
    li.append(linha, filhos);
    pai.append(li);
    const l: Linha = { no, dom: linha, filhos, nivel, caminho: proprio, aberto: false, carregado: false, folha: repetido };
    if (repetido) linha.classList.add('folha');
    else linha.setAttribute('aria-expanded', 'false');
    linhas.push(l);
    linha.addEventListener('mousedown', (e) => {
      e.preventDefault();
      escolher(l);
      if ((e.target as HTMLElement).closest('.sem-hier-seta')) void alternar(l);
      else abrirNo(l);
    });
    return l;
  };

  const alternar = async (l: Linha, abrirSo = false) => {
    if (l.folha) return;
    if (l.aberto) {
      if (abrirSo) return;
      l.aberto = false;
      l.filhos.hidden = true;
      l.dom.setAttribute('aria-expanded', 'false');
      return;
    }
    l.aberto = true;
    l.filhos.hidden = false;
    l.dom.setAttribute('aria-expanded', 'true');
    if (l.carregado) return;
    l.carregado = true;
    const espera = el('div', 'sem-hier-vazio', 'Procurando...');
    espera.style.paddingLeft = `${26 + (l.nivel + 1) * 16}px`;
    l.filhos.append(espera);
    const r = await consultar(view.state.doc.toString(), METODO[h.modo][h.sentido], { item: l.no.item });
    espera.remove();
    const nos = filhosDaResposta(h.modo, h.sentido, l.no.item, r);
    if (!nos.length) {
      l.folha = true;
      l.dom.classList.add('folha');
      l.dom.removeAttribute('aria-expanded');
      return;
    }
    for (const no of nos) novaLinha(no, l.nivel + 1, l.caminho, l.filhos);
  };

  const raiz = novaLinha({ item: h.raiz, chamadas: { arquivo: h.raiz.uri, trechos: [] } }, 0, new Set(), arvore);
  escolher(raiz);
  void alternar(raiz);

  arvore.addEventListener('keydown', (e) => {
    const vis = visiveis();
    const i = escolhida ? vis.indexOf(escolhida) : -1;
    if (e.key === 'ArrowDown') escolher(vis[Math.min(i + 1, vis.length - 1)]);
    else if (e.key === 'ArrowUp') escolher(vis[Math.max(i - 1, 0)]);
    else if (e.key === 'Home') escolher(vis[0]);
    else if (e.key === 'End') escolher(vis[vis.length - 1]);
    else if (e.key === 'ArrowRight' && escolhida) {
      if (escolhida.aberto && !escolhida.folha) escolher(vis[i + 1]);
      else void alternar(escolhida, true);
    } else if (e.key === 'ArrowLeft' && escolhida) {
      if (escolhida.aberto) void alternar(escolhida);
      else escolher(linhas.find((p) => p.filhos.contains(escolhida!.dom)));
    } else if (e.key === 'Enter' && escolhida) abrirNo(escolhida);
    else if (e.key === 'Escape') mostrarHierarquia(view, null);
    else return;
    e.preventDefault();
    e.stopPropagation();
  });

  return {
    dom,
    top: false,
    mount: () => {
      if (!hierarquiaFocada) return;
      hierarquiaFocada = false;
      arvore.focus();
    },
  };
}

async function abrirHierarquia(view: EditorView, modo: ModoHierarquia) {
  if (!fonteSemantica()) return false;
  const doc = view.state.doc;
  const pedido = modo === 'tipos' ? 'textDocument/prepareTypeHierarchy' : 'textDocument/prepareCallHierarchy';
  const r = await consultar(doc.toString(), pedido, { position: paraLsp(doc, view.state.selection.main.head) });
  const raiz = Array.isArray(r) ? r[0] : null;
  if (!raiz?.name) {
    avisar(view, modo === 'tipos' ? 'Coloque o cursor no nome de uma classe ou interface.' : 'Coloque o cursor no nome de uma função ou método.');
    return true;
  }
  mostrarHierarquia(view, { modo, sentido: modo === 'tipos' ? 'abaixo' : 'acima', raiz });
  return true;
}

// ----- buscar e substituir em arquivos ----------------------------------------------------------

export interface OpcoesBusca {
  maiusculas: boolean;
  palavra: boolean;
  regex: boolean;
}

export interface Achado {
  arquivo: string;
  de: number;
  ate: number;
  linha: number;
  coluna: number;
  trecho: IntervaloLsp;
  antes: string;
  achado: string;
  depois: string;
}

const escapar = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** A expressão da busca, ou a mensagem do erro quando a expressão regular não vale. */
export function padraoDaBusca(termo: string, op: OpcoesBusca): RegExp | string {
  let fonte = op.regex ? termo : escapar(termo);
  if (op.palavra) fonte = `(?<![\\p{L}\\p{N}_])(?:${fonte})(?![\\p{L}\\p{N}_])`;
  try {
    return new RegExp(fonte, `gu${op.maiusculas ? '' : 'i'}`);
  } catch (e) {
    return String((e as Error).message || e).replace(/^Invalid regular expression: /, '');
  }
}

function posicao(inicios: number[], off: number): PosicaoLsp {
  let lo = 0;
  let hi = inicios.length - 1;
  while (lo < hi) {
    const m = (lo + hi + 1) >> 1;
    if (inicios[m] <= off) lo = m;
    else hi = m - 1;
  }
  return { line: lo, character: off - inicios[lo] };
}

function iniciosDasLinhas(texto: string) {
  const v = [0];
  for (let i = texto.indexOf('\n'); i >= 0; i = texto.indexOf('\n', i + 1)) v.push(i + 1);
  return v;
}

/** Todos os achados nos arquivos, na ordem dos arquivos e do texto. */
export function buscarNosArquivos(arquivos: { nome: string; texto: string }[], termo: string, op: OpcoesBusca): Achado[] | string {
  if (!termo) return [];
  const padrao = padraoDaBusca(termo, op);
  if (typeof padrao === 'string') return padrao;
  const achados: Achado[] = [];
  for (const { nome, texto } of arquivos) {
    const inicios = iniciosDasLinhas(texto);
    padrao.lastIndex = 0;
    for (let m = padrao.exec(texto); m; m = padrao.exec(texto)) {
      if (!m[0].length) {
        padrao.lastIndex++;
        continue;
      }
      const de = m.index;
      const ate = de + m[0].length;
      const start = posicao(inicios, de);
      const end = posicao(inicios, ate);
      const inicioLinha = inicios[start.line];
      const fimLinha = texto.indexOf('\n', de);
      const linhaToda = texto.slice(inicioLinha, fimLinha < 0 ? texto.length : fimLinha);
      let antes = linhaToda.slice(0, de - inicioLinha).replace(/^\s+/, '');
      if (antes.length > 60) antes = `…${antes.slice(-58)}`;
      const achado = end.line === start.line ? m[0] : linhaToda.slice(de - inicioLinha);
      let depois = end.line === start.line ? linhaToda.slice(ate - inicioLinha) : '';
      if (depois.length > 80) depois = `${depois.slice(0, 78)}…`;
      achados.push({ arquivo: nome, de, ate, linha: start.line + 1, coluna: start.character + 1, trecho: { start, end }, antes, achado, depois });
    }
  }
  return achados;
}

/** O texto que entra no lugar de um achado ($1, $2 e $& valem com expressão regular). */
export function textoDaTroca(texto: string, a: Achado, termo: string, troca: string, op: OpcoesBusca): string {
  if (!op.regex) return troca;
  const padrao = padraoDaBusca(termo, op);
  if (typeof padrao === 'string') return troca;
  padrao.lastIndex = a.de;
  const m = padrao.exec(texto);
  if (!m || m.index !== a.de) return troca;
  return troca.replace(/\$(\$|&|\d{1,2})/g, (_, g: string) => (g === '$' ? '$' : g === '&' ? m[0] : (m[Number(g)] ?? '')));
}

/** As trocas de um arquivo para os achados dele. */
export function trocasDosAchados(texto: string, achados: Achado[], termo: string, troca: string, op: OpcoesBusca): TrocaLsp[] {
  return achados.map((a) => ({ range: a.trecho, newText: textoDaTroca(texto, a, termo, troca, op) }));
}

interface BuscaEmArquivos extends OpcoesBusca {
  termo: string;
  troca: string;
  substituir: boolean;
}

const LOTE = 500;
let buscaAberta: BuscaEmArquivos | null = null;
let buscaFocada = false;
const buscaEfeito = StateEffect.define<BuscaEmArquivos | null>();
const campoBusca = StateField.define<BuscaEmArquivos | null>({
  create: () => null,
  update(v, tr) {
    for (const e of tr.effects) if (e.is(buscaEfeito)) return e.value;
    return v;
  },
  provide: (f) => showPanel.from(f, (b) => (b ? (view) => painelBusca(view, b) : null)),
});

/** Os arquivos do projeto com o texto de agora (o aberto vem do editor). */
function arquivosDoProjeto(view: EditorView) {
  const f = fonteSemantica();
  if (!f) return [];
  const ativo = f.ativo();
  const nomes = f.arquivos?.() ?? [ativo];
  const v: { nome: string; texto: string }[] = [];
  for (const nome of [ativo, ...nomes.filter((n) => n !== ativo)]) {
    const texto = nome === ativo ? view.state.doc.toString() : f.textoDe(nome);
    if (texto != null) v.push({ nome, texto });
  }
  return v;
}

function botaoOpcao(texto: string, rotulo: string, ligado: boolean, aoMudar: (v: boolean) => void) {
  const b = el('button', 'sem-busca-opcao', texto);
  b.type = 'button';
  b.title = rotulo;
  b.setAttribute('aria-label', rotulo);
  b.setAttribute('aria-pressed', String(ligado));
  b.addEventListener('mousedown', (e) => e.preventDefault());
  b.addEventListener('click', () => {
    const v = b.getAttribute('aria-pressed') !== 'true';
    b.setAttribute('aria-pressed', String(v));
    aoMudar(v);
  });
  return b;
}

function painelBusca(view: EditorView, b: BuscaEmArquivos): Panel {
  const dom = el('section', 'sem-usos sem-busca');
  dom.setAttribute('aria-label', b.substituir ? 'Substituir em arquivos' : 'Buscar em arquivos');
  const topo = el('header', 'sem-busca-topo');
  const campos = el('div', 'sem-busca-campos');
  const linhaBusca = el('div', 'sem-busca-linha');
  const termo = el('input', 'sem-busca-campo');
  termo.type = 'text';
  termo.value = b.termo;
  termo.placeholder = 'Buscar em todos os arquivos';
  termo.setAttribute('aria-label', 'Buscar');
  termo.spellcheck = false;
  const opcoes = el('div', 'sem-busca-opcoes');
  opcoes.append(
    botaoOpcao('Aa', 'Diferenciar maiúsculas', b.maiusculas, (v) => ((b.maiusculas = v), refazer())),
    botaoOpcao('Palavra', 'Só a palavra inteira', b.palavra, (v) => ((b.palavra = v), refazer())),
    botaoOpcao('.*', 'Expressão regular', b.regex, (v) => ((b.regex = v), refazer())),
  );
  linhaBusca.append(termo, opcoes);
  campos.append(linhaBusca);
  const linhaTroca = el('div', 'sem-busca-linha');
  const troca = el('input', 'sem-busca-campo');
  troca.type = 'text';
  troca.value = b.troca;
  troca.placeholder = 'Substituir por';
  troca.setAttribute('aria-label', 'Substituir por');
  troca.spellcheck = false;
  const um = el('button', 'sem-busca-acao', 'Substituir');
  um.type = 'button';
  const todos = el('button', 'sem-busca-acao forte', 'Substituir tudo');
  todos.type = 'button';
  linhaTroca.append(troca, um, todos);
  linhaTroca.hidden = !b.substituir;
  campos.append(linhaTroca);
  topo.append(campos, botaoFechar('Fechar a busca em arquivos', () => fecharBusca(view)));
  const resumo = el('div', 'sem-busca-resumo');
  resumo.setAttribute('role', 'status');
  const lista = el('div', 'sem-usos-lista');
  lista.tabIndex = 0;
  lista.setAttribute('role', 'listbox');
  lista.setAttribute('aria-label', 'Resultados da busca');
  dom.append(topo, resumo, lista);

  let achados: Achado[] = [];
  let linhas: HTMLElement[] = [];
  let escolhido = 0;
  let relogio: ReturnType<typeof setTimeout> | undefined;

  const escolher = (i: number) => {
    linhas[escolhido]?.removeAttribute('aria-selected');
    escolhido = Math.max(0, Math.min(i, achados.length - 1));
    if (escolhido >= linhas.length && linhas.length < achados.length) desenharMais(escolhido + 1);
    const e = linhas[escolhido];
    if (!e) return;
    e.setAttribute('aria-selected', 'true');
    lista.setAttribute('aria-activedescendant', e.id);
    e.scrollIntoView?.({ block: 'nearest' });
  };

  let mais: HTMLButtonElement | null = null;
  let grupo = '';
  const desenharMais = (ate: number) => {
    mais?.remove();
    mais = null;
    const fim = Math.min(achados.length, Math.max(ate, linhas.length + LOTE));
    for (let i = linhas.length; i < fim; i++) {
      const a = achados[i];
      if (a.arquivo !== grupo) {
        grupo = a.arquivo;
        const g = el('div', 'sem-usos-arquivo', grupo);
        g.append(el('span', '', String(achados.filter((x) => x.arquivo === grupo).length)));
        lista.append(g);
      }
      const item = el('div', 'sem-usos-item');
      item.id = `sem-busca-${i}`;
      item.setAttribute('role', 'option');
      const cod = el('code');
      cod.append(a.antes, el('mark', '', a.achado), a.depois);
      item.append(el('span', 'sem-usos-pos', `${a.linha}:${a.coluna}`), cod);
      item.addEventListener('mousedown', (e) => {
        e.preventDefault();
        escolher(i);
        abrir(view, a.arquivo, a.trecho);
      });
      linhas.push(item);
      lista.append(item);
    }
    if (linhas.length < achados.length) {
      mais = el('button', 'sem-busca-mais', `Mostrar mais ${Math.min(LOTE, achados.length - linhas.length)} de ${achados.length - linhas.length}`);
      mais.type = 'button';
      mais.addEventListener('click', () => desenharMais(linhas.length + LOTE));
      lista.append(mais);
    }
  };

  const refazer = () => {
    b.termo = termo.value;
    b.troca = troca.value;
    const r = buscarNosArquivos(arquivosDoProjeto(view), b.termo, b);
    lista.textContent = '';
    linhas = [];
    grupo = '';
    mais = null;
    achados = typeof r === 'string' ? [] : r;
    if (typeof r === 'string') resumo.textContent = `Expressão regular inválida: ${r}`;
    else if (!b.termo) resumo.textContent = 'Digite o que você quer procurar.';
    else if (!r.length) resumo.textContent = 'Nada encontrado nos arquivos do projeto.';
    else {
      const arquivos = new Set(r.map((a) => a.arquivo)).size;
      resumo.textContent = `${r.length} ${r.length === 1 ? 'resultado' : 'resultados'} em ${arquivos} ${arquivos === 1 ? 'arquivo' : 'arquivos'}`;
    }
    resumo.classList.toggle('erro', typeof r === 'string');
    um.disabled = todos.disabled = !achados.length;
    escolhido = 0;
    desenharMais(LOTE);
    escolher(0);
  };
  const agendar = () => {
    clearTimeout(relogio);
    relogio = setTimeout(refazer, 120);
  };

  /** Troca os achados dados, arquivo por arquivo; o aberto pelo editor, para o desfazer valer. */
  const substituir = (quais: Achado[]) => {
    const f = fonteSemantica();
    if (!f || !quais.length) return;
    const porArquivo = new Map<string, Achado[]>();
    for (const a of quais) porArquivo.set(a.arquivo, [...(porArquivo.get(a.arquivo) ?? []), a]);
    for (const [nome, lista2] of porArquivo) {
      if (nome === f.ativo()) {
        const texto = view.state.doc.toString();
        const changes = lista2.map((a) => ({ from: a.de, to: a.ate, insert: textoDaTroca(texto, a, b.termo, b.troca, b) }));
        view.dispatch({ changes, userEvent: 'input.substituir' });
      } else {
        const texto = f.textoDe(nome);
        if (texto != null) f.editarArquivo(nome, trocasDosAchados(texto, lista2, b.termo, b.troca, b));
      }
    }
    const antes = escolhido;
    refazer();
    escolher(antes);
  };

  termo.addEventListener('input', agendar);
  troca.addEventListener('input', () => (b.troca = troca.value));
  um.addEventListener('click', () => substituir(achados[escolhido] ? [achados[escolhido]] : []));
  todos.addEventListener('click', () => substituir(achados));
  const teclas = (e: KeyboardEvent) => {
    if (e.key === 'Escape') fecharBusca(view);
    else if (e.key === 'Enter' && e.target === termo) {
      clearTimeout(relogio);
      refazer();
      lista.focus();
    } else if (e.key === 'Enter' && e.target === troca) substituir(achados[escolhido] ? [achados[escolhido]] : []);
    else if (e.target === lista && e.key === 'ArrowDown') escolher(escolhido + 1);
    else if (e.target === lista && e.key === 'ArrowUp') escolher(escolhido - 1);
    else if (e.target === lista && e.key === 'Home') escolher(0);
    else if (e.target === lista && e.key === 'End') escolher(achados.length - 1);
    else if (e.target === lista && e.key === 'Enter' && achados[escolhido]) abrir(view, achados[escolhido].arquivo, achados[escolhido].trecho);
    else return;
    e.preventDefault();
    e.stopPropagation();
  };
  dom.addEventListener('keydown', teclas);
  refazer();

  return {
    dom,
    top: false,
    mount: () => {
      if (!buscaFocada) return;
      buscaFocada = false;
      const campo = b.substituir && b.termo ? troca : termo;
      campo.focus();
      campo.select();
    },
  };
}

function fecharBusca(view: EditorView) {
  buscaAberta = null;
  view.dispatch({ effects: buscaEfeito.of(null) });
  view.focus();
}

function abrirBusca(view: EditorView, substituir: boolean) {
  if (!fonteSemantica()) return false;
  const sel = view.state.selection.main;
  const marcado = sel.empty ? '' : view.state.sliceDoc(sel.from, sel.to);
  const palavra = view.state.wordAt(sel.head);
  const inicial = marcado && !marcado.includes('\n') ? marcado : palavra && sel.empty ? view.state.sliceDoc(palavra.from, palavra.to) : '';
  const antes = buscaAberta;
  buscaAberta = {
    termo: inicial || antes?.termo || '',
    troca: antes?.troca ?? '',
    maiusculas: antes?.maiusculas ?? false,
    palavra: antes?.palavra ?? false,
    regex: antes?.regex ?? false,
    substituir,
  };
  buscaFocada = true;
  view.dispatch({ effects: buscaEfeito.of(buscaAberta) });
  return true;
}

// ----- montagem ---------------------------------------------------------------------------------

/** Os painéis são do projeto: seguem o aluno quando ele troca de arquivo. */
const seguir = ViewPlugin.define((view) => {
  setTimeout(() => {
    if (!view.dom.isConnected) return;
    const efeitos = [];
    if (view.state.field(campoHierarquia) !== hierarquiaAberta) efeitos.push(hierarquiaEfeito.of(hierarquiaAberta));
    if (view.state.field(campoBusca) !== buscaAberta) efeitos.push(buscaEfeito.of(buscaAberta));
    if (efeitos.length) view.dispatch({ effects: efeitos });
  }, 0);
  return {};
});

export function projeto(): Extension[] {
  return [
    campoHierarquia,
    campoBusca,
    seguir,
    Prec.high(
      keymap.of([
        { key: 'Ctrl-h', run: (v) => (fonteSemantica() ? (void abrirHierarquia(v, 'tipos'), true) : false) },
        { key: 'Ctrl-Alt-h', run: (v) => (fonteSemantica() ? (void abrirHierarquia(v, 'chamadas'), true) : false) },
        { key: 'Mod-Shift-f', run: (v) => abrirBusca(v, false) },
        { key: 'Mod-Shift-r', run: (v) => abrirBusca(v, true) },
      ]),
    ),
  ];
}

/** Para a paleta. */
export const acoesDoProjeto = {
  hierarquia: (v: EditorView, modo: ModoHierarquia) => void abrirHierarquia(v, modo),
  buscar: (v: EditorView, substituir: boolean) => void abrirBusca(v, substituir),
};
