// Editor UML: a lousa onde o aluno desenha e edita os 14 diagramas da UML 2.5. O diagrama pode
// nascer do código (classes, pacotes, componentes...), de uma execução (objetos, sequência, estados,
// comunicação, tempo) ou da barra de peças, e fica guardado no projeto em diagramas/<tipo>.uml.json.
//
// A lousa tem a vista própria (roda anda, Ctrl ou Cmd com a roda dá o zoom no cursor, Espaço ou o
// botão do meio arrastam), a barra de peças à esquerda, o inspetor à direita e o desfazer.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { MousePointer2, Cable, Undo2, Redo2, Download, Minus, Plus, Maximize2, Play, Code2, PanelRight, FileJson, FolderOpen, Trash2, Image, Shapes } from 'lucide-react';
import * as c from '../controle';
import { useEstado, type Diagnostico } from '../estado';
import { Botao, BotaoIcone, Dica, MenuRaiz, MenuGatilho, MenuConteudo, MenuItem, MenuSeparador } from '../componentes/ui';
import { CaixaErro } from '../paineis/comum';
import { ouvirPinca } from '../paineis/pinca';
import { lembrar, recordar } from '../util';
import {
  type Diagrama,
  type No,
  type Ligacao,
  type Peca,
  PECAS,
  LIGACOES,
  TAMANHO_FIXO,
  tipoDe,
  vazio,
  copia,
  ler,
  gravar,
  novoNo,
  novaLigacao,
  novoId,
  descendentes,
  apagar,
  limites,
  juntar,
  juntarAuto,
  conteinerPara,
  tamanhoPedido,
} from './modelo';
import { corpo, marcadores, pontosDaLigacao, arquivo, ESTILO, type Cores } from './desenho';
import { CABECA_VIDA } from './medida';
import { Glifo } from './glifos';
import { Inspetor } from './Inspetor';

const ZOOM_MIN = 0.1;
const ZOOM_MAX = 4;
const GRADE = 18;
const PASSO = 6;
const MARGEM = 40;

interface Vista { x: number; y: number; z: number }
type Ferramenta = { tipo: 'selecionar' } | { tipo: 'ligar' } | { tipo: 'peca'; i: number };

type Gesto =
  | { tipo: 'vista'; cx: number; cy: number; vx: number; vy: number }
  | { tipo: 'mover'; antes: Diagrama; ids: string[]; topo: string[]; principal: string; px: number; py: number; soHorizontal: boolean; mexeu: boolean }
  | { tipo: 'redim'; antes: Diagrama; id: string; px: number; py: number }
  | { tipo: 'ligar'; de: string; x0: number; y0: number; x: number; y: number }
  | { tipo: 'area'; x0: number; y0: number; x: number; y: number; soma: boolean; antes: string[] }
  | { tipo: 'ponto'; antes: Diagrama; id: string; i: number }
  | { tipo: 'msg'; antes: Diagrama; id: string; py: number; y0: number }
  | { tipo: 'div'; antes: Diagrama; id: string; i: number };

/** Ligações que podem sair e chegar no mesmo elemento. */
const COM_LACO = new Set(['estados', 'sequencia', 'comunicacao', 'classes']);

const limitar = (z: number) => Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, z));
const grade = (v: number, livre: boolean) => (livre ? Math.round(v) : Math.round(v / PASSO) * PASSO);
const ehVida = (n: No | undefined) => !!n && (n.forma === 'linha_vida' || n.forma === 'linha_vida_ator');

/** O elemento mais justo sob o ponto (para soltar uma ligação). */
function noEm(d: Diagrama, x: number, y: number): No | null {
  let melhor: No | null = null;
  for (const n of d.nos) {
    let dentro: boolean;
    if (ehVida(n)) {
      const cx = n.x + n.l / 2;
      const cabeca = n.forma === 'linha_vida' ? CABECA_VIDA : 80;
      dentro = (y >= n.y && y <= n.y + cabeca && x >= n.x && x <= n.x + n.l) || (Math.abs(x - cx) <= Math.max(n.l / 2, 16) && y >= n.y && y <= n.y + n.a);
    } else {
      dentro = x >= n.x - 4 && x <= n.x + n.l + 4 && y >= n.y - 4 && y <= n.y + n.a + 4;
    }
    if (dentro && (!melhor || n.l * n.a < melhor.l * melhor.a)) melhor = n;
  }
  return melhor;
}

/** Na sequência, a mensagem liga linhas de vida: a ativação vale pela linha dela. */
function pontaDaMensagem(d: Diagrama, n: No | null): No | null {
  if (!n) return null;
  if (n.forma === 'ativacao' && n.pai) return d.nos.find((m) => m.id === n.pai) ?? null;
  return ehVida(n) ? n : null;
}

/** Faixa em que a mensagem pode ficar nas duas linhas de vida. */
function faixaDaMensagem(a: No, b: No): [number, number] {
  const topo = Math.max(a.y, b.y) + (a.forma === 'linha_vida' ? CABECA_VIDA : 80) + 12;
  const fundo = Math.min(a.y + a.a, b.y + b.a) - 8;
  return [topo, Math.max(topo, fundo)];
}

/** Move nós (e o que vai junto: filhos, divisões dos fragmentos, dobras das ligações). */
function deslocar(d: Diagrama, ids: Set<string>, dx: number, dy: number) {
  for (const n of d.nos) {
    if (!ids.has(n.id)) continue;
    n.x += dx;
    n.y += dy;
    if (n.divisoes) n.divisoes = n.divisoes.map((v) => v + dy);
  }
  for (const g of d.ligacoes) {
    if (!ids.has(g.de) || !ids.has(g.para)) continue;
    if (g.pontos) g.pontos = g.pontos.map(([x, y]) => [x + dx, y + dy]);
    if (g.y !== undefined) g.y += dy;
  }
}

/** Ao soltar: cada nó movido passa a morar no contêiner sob ele (ou sai de onde estava). */
function adotar(d: Diagrama, topo: string[]) {
  for (const id of topo) {
    const n = d.nos.find((m) => m.id === id);
    if (!n) continue;
    const c = conteinerPara(d, n);
    if (n.forma === 'ativacao') {
      if (c) n.pai = c.id;
      const vida = d.nos.find((m) => m.id === n.pai);
      if (vida) n.x = Math.round(vida.x + vida.l / 2 - n.l / 2);
      continue;
    }
    if (c) n.pai = c.id;
    else delete n.pai;
  }
}

/** As cores do tema atual, para o SVG baixado abrir igual fora do editor. */
function coresDaTela(el: Element | null): Cores | null {
  if (!el) return null;
  const cs = getComputedStyle(el);
  const v = (nome: string, padrao: string) => cs.getPropertyValue(nome).trim() || padrao;
  return {
    fundo: v('--uml-fundo', '#f7f6f3'),
    caixa: v('--uml-caixa', '#ffffff'),
    cabeca: v('--uml-cabeca', '#f1efea'),
    borda: v('--uml-borda', '#45443f'),
    linha: v('--uml-linha', '#5c5b55'),
    tinta: v('--uml-tinta', '#1d1d1b'),
    suave: v('--uml-suave', '#6b6a64'),
    verde: v('--uml-verde', '#1f9e66'),
  };
}

const CLARO: Cores = { fundo: '#f7f6f3', caixa: '#ffffff', cabeca: '#f1efea', borda: '#45443f', linha: '#5c5b55', tinta: '#1d1d1b', suave: '#6b6a64', verde: '#1f9e66' };

/** Área de transferência do editor (Ctrl+C e Ctrl+V), só dentro da página. */
let copiados: { tipo: string; nos: No[]; ligacoes: Ligacao[]; vezes: number } | null = null;

function lerGuardado(tipo: string): { d: Diagrama; texto: string | null; erro: string } {
  const texto = c.textoUml(tipo);
  if (texto === null) return { d: vazio(tipo), texto, erro: '' };
  try {
    const d = ler(texto);
    return { d: d.tipo === tipo ? d : { ...d, tipo }, texto, erro: '' };
  } catch (e) {
    return { d: vazio(tipo), texto, erro: `O arquivo ${c.caminhoUml(tipo)} não pôde ser lido (${(e as Error).message}). Ele fica como está até você mudar o diagrama.` };
  }
}

/** O que o núcleo avisa sobre o diagrama ("nenhum objeto teve..."), como uma frase da tela. */
const emFrase = (a: string) => `${a.charAt(0).toUpperCase()}${a.slice(1)}${/[.!?]$/.test(a) ? '' : '.'}`;

const PLACEHOLDER: Record<string, string> = {
  objetos: 'função ou Classe.metodo',
  estrutura: 'Classe',
  atividade: 'função (vazio: o programa)',
  estados: 'Classe',
  sequencia: 'Classe.metodo (vazio: o programa)',
  comunicacao: 'Classe.metodo (vazio: o programa)',
  tempo: 'Classe',
};

export function EditorUml({ tipo, seletor }: { tipo: string; seletor: ReactNode }) {
  const t = tipoDe(tipo);
  const pecas = PECAS[tipo] ?? [];
  const tiposLigacao = LIGACOES[tipo] ?? [];
  const revisao = useEstado((s) => s.umlRevisao);
  const rodando = useEstado((s) => s.rodando);

  const inicial = useMemo(() => lerGuardado(tipo), [tipo]);
  const [d, setD] = useState<Diagrama>(inicial.d);
  const dRef = useRef(d);
  dRef.current = d;
  const gravado = useRef<string | null>(inicial.texto);
  const [aviso, setAviso] = useState(inicial.erro);
  const [falha, setFalha] = useState<{ erro: string; erros: Diagnostico[] } | null>(null);
  const [gerando, setGerando] = useState(false);
  const [sel, setSel] = useState<string[]>([]);
  const selRef = useRef(sel);
  selRef.current = sel;
  const [ferramenta, setFerramenta] = useState<Ferramenta>({ tipo: 'selecionar' });
  const [ligacaoEscolhida, setLigacaoEscolhida] = useState(0);
  const [vista, setVista] = useState<Vista>({ x: 0, y: 0, z: 1 });
  const vistaRef = useRef(vista);
  vistaRef.current = vista;
  const [gesto, setGesto] = useState<Gesto | null>(null);
  const gestoRef = useRef<Gesto | null>(null);
  const [foco, setFoco] = useState(() => recordar(`gandr.uml.foco.${tipo}`) ?? '');
  const [inspetorAberto, setInspetorAberto] = useState(() => {
    const escolha = recordar('gandr.uml.inspetor');
    // num painel estreito o inspetor tomaria o lugar do desenho: começa fechado e abre pelo botão ou pelo nome
    if (!escolha) return (document.querySelector('.abas-paineis')?.parentElement?.clientWidth ?? window.innerWidth) >= 720;
    return escolha !== 'fechado';
  });
  const [, setHistoria] = useState(0);
  const passado = useRef<Diagrama[]>([]);
  const futuro = useRef<Diagrama[]>([]);
  const ultimaChave = useRef<{ chave: string; t: number } | null>(null);
  const espaco = useRef(false);
  const caixa = useRef<HTMLDivElement>(null);
  const raiz = useRef<HTMLDivElement>(null);
  const refNome = useRef<HTMLTextAreaElement | HTMLInputElement | null>(null);
  const enquadrar = useRef(true);

  const mudarGesto = (g: Gesto | null) => {
    gestoRef.current = g;
    setGesto(g);
  };

  // ----- gravar no projeto ------------------------------------------------------------------
  const temporizador = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const gravarAgora = useCallback(() => {
    clearTimeout(temporizador.current);
    temporizador.current = undefined;
    const atual = dRef.current;
    const texto = atual.nos.length || atual.ligacoes.length ? gravar(atual) : null;
    if (texto === gravado.current) return;
    gravado.current = texto;
    c.guardarUml(tipo, texto);
  }, [tipo]);
  const gravarDepois = useCallback(() => {
    clearTimeout(temporizador.current);
    temporizador.current = setTimeout(gravarAgora, 350);
  }, [gravarAgora]);
  useEffect(() => () => { if (temporizador.current) gravarAgora(); }, [gravarAgora]);

  // o projeto mudou por fora (outro projeto, a pasta, importar): relê o arquivo
  useEffect(() => {
    if (temporizador.current) return;
    const texto = c.textoUml(tipo);
    if (texto === gravado.current) return;
    const r = lerGuardado(tipo);
    gravado.current = r.texto;
    passado.current = [];
    futuro.current = [];
    setD(r.d);
    setSel([]);
    setAviso(r.erro);
    enquadrar.current = true;
    setHistoria((h) => h + 1);
  }, [revisao, tipo]);

  // ----- mudar com desfazer -----------------------------------------------------------------
  const aplicar = useCallback((novo: Diagrama, antes: Diagrama | null, chave?: string) => {
    if (antes) {
      const agora = Date.now();
      const junta = !!chave && ultimaChave.current?.chave === chave && agora - ultimaChave.current.t < 1200;
      if (!junta) {
        passado.current.push(antes);
        if (passado.current.length > 300) passado.current.shift();
      }
      ultimaChave.current = chave ? { chave, t: agora } : null;
      futuro.current = [];
      setHistoria((h) => h + 1);
    }
    dRef.current = novo;
    setD(novo);
    gravarDepois();
  }, [gravarDepois]);

  const mudar = useCallback((fn: (d: Diagrama) => void, chave?: string) => {
    const antes = dRef.current;
    const novo = copia(antes);
    fn(novo);
    aplicar(novo, antes, chave);
    const ids = new Set([...novo.nos.map((n) => n.id), ...novo.ligacoes.map((g) => g.id)]);
    if (selRef.current.some((id) => !ids.has(id))) setSel(selRef.current.filter((id) => ids.has(id)));
  }, [aplicar]);

  const desfazer = useCallback(() => {
    const antes = passado.current.pop();
    if (!antes) return;
    futuro.current.push(dRef.current);
    ultimaChave.current = null;
    setHistoria((h) => h + 1);
    aplicar(antes, null);
  }, [aplicar]);
  const refazer = useCallback(() => {
    const depois = futuro.current.pop();
    if (!depois) return;
    passado.current.push(dRef.current);
    ultimaChave.current = null;
    setHistoria((h) => h + 1);
    aplicar(depois, null);
  }, [aplicar]);

  // ----- vista ------------------------------------------------------------------------------
  const zoomEm = useCallback((px: number, py: number, fator: number) => {
    const v = vistaRef.current;
    const z = limitar(v.z * fator);
    const mx = (px - v.x) / v.z;
    const my = (py - v.y) / v.z;
    const nova = { x: px - mx * z, y: py - my * z, z };
    // a roda e a pinça mandam eventos seguidos antes do próximo desenho
    vistaRef.current = nova;
    setVista(nova);
  }, []);
  const centro = () => ({ x: (caixa.current?.clientWidth || 0) / 2, y: (caixa.current?.clientHeight || 0) / 2 });
  const caber = useCallback(() => {
    const el = caixa.current;
    if (!el || !el.clientWidth || !el.clientHeight) return;
    const atual = dRef.current;
    if (!atual.nos.length) {
      setVista({ x: el.clientWidth / 2 - 300, y: 60, z: 1 });
      return;
    }
    const l = limites(atual);
    const w = l.x1 - l.x0 + 40;
    const h = l.y1 - l.y0 + 20;
    // a barra de peças fica por cima da lousa, à esquerda: o desenho cabe no que sobra
    const barra = el.querySelector<HTMLElement>('.uml-ferramentas');
    const esq = barra ? barra.offsetLeft + barra.offsetWidth : 0;
    const largura = el.clientWidth - esq;
    const z = limitar(Math.min((largura - MARGEM * 2) / w, (el.clientHeight - MARGEM * 2) / h, 1));
    setVista({ x: esq + (largura - w * z) / 2 - l.x0 * z, y: (el.clientHeight - h * z) / 2 - l.y0 * z, z });
  }, []);
  useLayoutEffect(() => {
    if (!enquadrar.current) return;
    enquadrar.current = false;
    caber();
  });

  // a roda: anda, e com Ctrl ou Cmd dá o zoom no cursor (precisa ser passiva: false para segurar a página);
  // a pinça do trackpad chega assim no Chrome e no Firefox, e como gesto no WebKit do macOS
  useEffect(() => {
    const el = caixa.current;
    if (!el) return;
    let partida = vistaRef.current.z;
    const pinca = ouvirPinca(el, {
      comecar: () => { partida = vistaRef.current.z; },
      ampliar: (escala, x, y) => zoomEm(x, y, limitar(partida * escala) / vistaRef.current.z),
    });
    const roda = (e: WheelEvent) => {
      e.preventDefault();
      if (pinca.ativa() && (e.ctrlKey || e.metaKey)) return;
      const r = el.getBoundingClientRect();
      if (e.ctrlKey || e.metaKey) {
        zoomEm(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * (e.deltaMode === 1 ? 0.05 : 0.0022)));
      } else {
        const k = e.deltaMode === 1 ? 18 : 1;
        const v = vistaRef.current;
        const dx = e.shiftKey && !e.deltaX ? e.deltaY : e.deltaX;
        const dy = e.shiftKey && !e.deltaX ? 0 : e.deltaY;
        setVista({ ...v, x: v.x - dx * k, y: v.y - dy * k });
      }
    };
    el.addEventListener('wheel', roda, { passive: false });
    return () => {
      el.removeEventListener('wheel', roda);
      pinca.desligar();
    };
  }, [zoomEm]);

  const mundo = (e: { clientX: number; clientY: number }) => {
    const r = caixa.current!.getBoundingClientRect();
    const v = vistaRef.current;
    return { x: (e.clientX - r.left - v.x) / v.z, y: (e.clientY - r.top - v.y) / v.z };
  };

  // ----- gerar ------------------------------------------------------------------------------
  const gerar = useCallback(async () => {
    if (gerando) return;
    setGerando(true);
    setFalha(null);
    lembrar(`gandr.uml.foco.${tipo}`, foco.trim() || null);
    const r = await c.gerarUml(tipo, foco.trim());
    setGerando(false);
    if (r.erro !== undefined) {
      setFalha({ erro: r.erro, erros: r.erros });
      return;
    }
    let novo: Diagrama;
    try {
      novo = ler(r.diagrama);
    } catch (e) {
      setFalha({ erro: `O diagrama gerado não pôde ser lido: ${(e as Error).message}`, erros: [] });
      return;
    }
    if (tipo === 'classes') c.marcarClassesGeradas(novo);
    const antes = dRef.current;
    const juntado = juntar(antes, novo);
    if (!antes.nos.length) enquadrar.current = true;
    setSel([]);
    // o que o aluno desenhou e não existe no programa sai; o aviso diz quantos
    const ficaram = new Set(juntado.nos.map((n) => `${n.forma}\u0000${n.nome}`));
    const sairam = antes.nos.filter((n) => n.forma !== 'ativacao' && !ficaram.has(`${n.forma}\u0000${n.nome}`)).length;
    const onde = t.execucao ? 'na execução' : 'no código';
    const deNovo = !antes.nos.length
      ? ''
      : sairam
        ? `Diagrama gerado de novo. ${sairam === 1 ? `1 elemento que não está ${onde} saiu` : `${sairam} elementos que não estão ${onde} saíram`}; Ctrl+Z traz de volta.`
        : 'Diagrama gerado de novo. As posições que você ajustou ficaram; Ctrl+Z volta ao anterior.';
    setAviso([deNovo, ...novo.avisos.map(emFrase)].filter(Boolean).join(' '));
    aplicar(juntado, antes);
  }, [gerando, tipo, foco, aplicar]);

  // ----- classes automáticas: ao executar, salvar e abrir a aba (controle.atualizarClasses) -----
  useEffect(() => {
    if (tipo !== 'classes') return;
    c.receberClasses((novo, gerados) => {
      if (temporizador.current) gravarAgora();
      const antes = dRef.current;
      const juntado = juntarAuto(antes, novo, gerados);
      if (gravar(juntado) === gravar(antes)) return;
      if (!antes.nos.length) enquadrar.current = true;
      setSel((s) => s.filter((id) => juntado.nos.some((n) => n.id === id) || juntado.ligacoes.some((g) => g.id === id)));
      setFalha(null);
      aplicar(juntado, antes);
    });
    void c.atualizarClasses();
    return () => c.receberClasses(null);
  }, [tipo, aplicar, gravarAgora]);

  // ----- arquivos ---------------------------------------------------------------------------
  const nomeArquivo = (ext: string) => `${tipo.replace(/_/g, '-')}.${ext}`;
  const baixarSvg = (tema: boolean) => {
    const cores = tema ? coresDaTela(raiz.current) : CLARO;
    c.baixarArquivoUml(nomeArquivo('svg'), arquivo(dRef.current, cores, true), true);
  };
  const baixarJson = () => c.baixarArquivoUml(nomeArquivo('uml.json'), gravar(dRef.current), false);
  const abrirJson = async () => {
    const texto = await c.abrirArquivoUml();
    if (texto === null) return;
    try {
      const novo = ler(texto);
      if (novo.tipo !== tipo) {
        c.escolherDiagrama(`uml:${novo.tipo}`);
        c.guardarUml(novo.tipo, gravar(novo));
        return;
      }
      enquadrar.current = true;
      setSel([]);
      aplicar(novo, dRef.current);
      setAviso('');
    } catch (e) {
      c.aviso(`Não foi possível abrir: ${(e as Error).message}`, 6000);
    }
  };
  const limpar = () => {
    setSel([]);
    aplicar(vazio(tipo), dRef.current);
    setAviso('Diagrama apagado. Ctrl+Z traz de volta.');
  };

  // ----- criar, copiar, colar ---------------------------------------------------------------
  const colocarPeca = (p: Peca, x: number, y: number, manter: boolean) => {
    const atual = dRef.current;
    const n = novoNo(atual, p, x, y);
    n.x = grade(n.x, false);
    n.y = grade(n.y, false);
    if (n.divisoes) n.divisoes = [n.y + Math.round(n.a / 2)];
    if (p.forma === 'linha_vida' || p.forma === 'linha_vida_ator') {
      // as linhas de vida ficam alinhadas pelo topo, com a altura da mais alta
      const vidas = atual.nos.filter(ehVida);
      if (vidas.length) {
        n.y = Math.min(...vidas.map((v) => v.y));
        n.a = Math.max(n.a, ...vidas.map((v) => v.y + v.a - n.y));
      }
    }
    const novo = copia(atual);
    novo.nos.push(n);
    const cont = conteinerPara(novo, n);
    if (n.forma === 'ativacao') {
      if (!cont) {
        c.aviso('Solte a ativação sobre uma linha de vida.');
        return;
      }
      n.pai = cont.id;
      n.x = Math.round(cont.x + cont.l / 2 - n.l / 2);
    } else if (cont) {
      n.pai = cont.id;
    }
    aplicar(novo, atual);
    setSel([n.id]);
    if (!manter) setFerramenta({ tipo: 'selecionar' });
  };

  const copiar = () => {
    const atual = dRef.current;
    const ids = new Set<string>();
    for (const id of selRef.current) {
      if (!atual.nos.some((n) => n.id === id)) continue;
      ids.add(id);
      for (const f of descendentes(atual, id)) ids.add(f);
    }
    if (!ids.size) return false;
    copiados = {
      tipo,
      nos: atual.nos.filter((n) => ids.has(n.id)).map((n) => structuredClone(n)),
      ligacoes: atual.ligacoes.filter((g) => ids.has(g.de) && ids.has(g.para)).map((g) => structuredClone(g)),
      vezes: 0,
    };
    return true;
  };
  const colar = () => {
    if (!copiados || !copiados.nos.length) return;
    copiados.vezes++;
    const passo = 24 * copiados.vezes;
    const lote = copiados;
    mudar((x) => {
      const mapa = new Map<string, string>();
      const novos: string[] = [];
      for (const n of lote.nos) {
        const m = structuredClone(n);
        m.id = novoId(x, 'e');
        mapa.set(n.id, m.id);
        m.x += passo;
        m.y += passo;
        if (m.divisoes) m.divisoes = m.divisoes.map((v) => v + passo);
        x.nos.push(m);
        novos.push(m.id);
      }
      const novosNos = new Set(mapa.values());
      for (const n of x.nos) {
        if (!novosNos.has(n.id) || !n.pai) continue;
        if (mapa.has(n.pai)) n.pai = mapa.get(n.pai);
        else if (!x.nos.some((o) => o.id === n.pai)) delete n.pai;
      }
      for (const g of lote.ligacoes) {
        const h = structuredClone(g);
        h.id = novoId(x, 'r');
        h.de = mapa.get(g.de)!;
        h.para = mapa.get(g.para)!;
        if (h.pontos) h.pontos = h.pontos.map(([px, py]) => [px + passo, py + passo]);
        if (h.y !== undefined) h.y += passo;
        x.ligacoes.push(h);
        novos.push(h.id);
      }
      queueMicrotask(() => setSel(novos));
    });
  };

  const moverSelecao = (dx: number, dy: number) => {
    const atual = dRef.current;
    const ids = new Set<string>();
    for (const id of selRef.current) {
      const n = atual.nos.find((m) => m.id === id);
      if (!n) continue;
      ids.add(id);
      for (const f of descendentes(atual, id)) ids.add(f);
    }
    if (!ids.size) {
      // mensagem selecionada: as setas a sobem ou descem
      const g = atual.ligacoes.find((x) => selRef.current.includes(x.id) && x.y !== undefined);
      if (g && dy) mudar((x) => { const h = x.ligacoes.find((m) => m.id === g.id); if (h) h.y = (h.y ?? 0) + dy; }, 'setas');
      return;
    }
    mudar((x) => deslocar(x, ids, dx, dy), 'setas');
  };

  // ----- teclado ----------------------------------------------------------------------------
  const aoTeclarRaiz = (e: React.KeyboardEvent) => {
    const ctrl = e.ctrlKey || e.metaKey;
    const k = e.key.toLowerCase();
    if (ctrl && k === 'z' && !e.shiftKey) {
      e.preventDefault();
      desfazer();
    } else if (ctrl && ((k === 'z' && e.shiftKey) || k === 'y')) {
      e.preventDefault();
      refazer();
    }
  };

  const aoTeclarLousa = (e: React.KeyboardEvent) => {
    const ctrl = e.ctrlKey || e.metaKey;
    const k = e.key;
    if (k === ' ') {
      espaco.current = true;
      e.preventDefault();
      return;
    }
    if ((k === 'Delete' || k === 'Backspace') && selRef.current.length) {
      e.preventDefault();
      const ids = selRef.current;
      setSel([]);
      mudar((x) => apagar(x, ids));
    } else if (ctrl && k.toLowerCase() === 'a') {
      e.preventDefault();
      setSel([...dRef.current.nos.map((n) => n.id), ...dRef.current.ligacoes.map((g) => g.id)]);
    } else if (ctrl && k.toLowerCase() === 'c') {
      if (copiar()) e.preventDefault();
    } else if (ctrl && k.toLowerCase() === 'x') {
      if (copiar()) {
        e.preventDefault();
        const ids = selRef.current;
        setSel([]);
        mudar((x) => apagar(x, ids));
      }
    } else if (ctrl && k.toLowerCase() === 'v') {
      e.preventDefault();
      colar();
    } else if (ctrl && k.toLowerCase() === 'd') {
      e.preventDefault();
      if (copiar()) colar();
    } else if (k.startsWith('Arrow') && selRef.current.length) {
      e.preventDefault();
      const p = e.shiftKey ? 10 : 1;
      moverSelecao(k === 'ArrowLeft' ? -p : k === 'ArrowRight' ? p : 0, k === 'ArrowUp' ? -p : k === 'ArrowDown' ? p : 0);
    } else if (k === 'Escape') {
      if (gestoRef.current) mudarGesto(null);
      else if (ferramenta.tipo !== 'selecionar') setFerramenta({ tipo: 'selecionar' });
      else setSel([]);
    } else if (!ctrl && !e.altKey && (k === 'v' || k === 'V')) {
      setFerramenta({ tipo: 'selecionar' });
    } else if (!ctrl && !e.altKey && (k === 'l' || k === 'L') && tiposLigacao.length) {
      setFerramenta({ tipo: 'ligar' });
    } else if (!ctrl && (k === '+' || k === '=')) {
      const p = centro();
      zoomEm(p.x, p.y, 1.2);
    } else if (!ctrl && k === '-') {
      const p = centro();
      zoomEm(p.x, p.y, 1 / 1.2);
    } else if (!ctrl && k === '0') {
      const p = centro();
      zoomEm(p.x, p.y, 1 / vistaRef.current.z);
    } else if (!ctrl && k === '1') {
      caber();
    } else if (k === 'Enter' && selRef.current.length === 1) {
      e.preventDefault();
      abrirNome();
    }
  };
  const aoSoltarTecla = (e: React.KeyboardEvent) => {
    if (e.key === ' ') espaco.current = false;
  };

  const abrirNome = () => {
    if (!inspetorAberto) {
      setInspetorAberto(true);
      lembrar('gandr.uml.inspetor', 'aberto');
    }
    requestAnimationFrame(() => {
      const el = refNome.current;
      if (!el) return;
      el.focus();
      el.select();
    });
  };

  // ----- ponteiro ---------------------------------------------------------------------------
  const aoApertar = (e: React.PointerEvent) => {
    const el = caixa.current;
    if (!el) return;
    el.focus({ preventScroll: true });
    const alvo = e.target as Element;
    const p = mundo(e);
    const atual = dRef.current;
    const prender = () => {
      try {
        el.setPointerCapture(e.pointerId);
      } catch {
        /* sem captura (jsdom) */
      }
    };
    if (e.button === 1 || (e.button === 0 && espaco.current)) {
      e.preventDefault();
      prender();
      mudarGesto({ tipo: 'vista', cx: e.clientX, cy: e.clientY, vx: vistaRef.current.x, vy: vistaRef.current.y });
      return;
    }
    if (e.button !== 0) return;

    // cabos da seleção
    const alca = alvo.closest('[data-alca]')?.getAttribute('data-alca');
    if (alca) {
      e.preventDefault();
      prender();
      const id = selRef.current[0]!;
      if (alca === 'redim') mudarGesto({ tipo: 'redim', antes: atual, id, px: p.x, py: p.y });
      else if (alca === 'porta') mudarGesto({ tipo: 'ligar', de: id, x0: p.x, y0: p.y, x: p.x, y: p.y });
      else if (alca === 'msg') mudarGesto({ tipo: 'msg', antes: atual, id, py: p.y, y0: atual.ligacoes.find((g) => g.id === id)?.y ?? p.y });
      else if (alca.startsWith('ponto:')) mudarGesto({ tipo: 'ponto', antes: atual, id, i: Number(alca.slice(6)) });
      else if (alca.startsWith('meio:')) {
        const i = Number(alca.slice(5));
        const novo = copia(atual);
        const g = novo.ligacoes.find((x) => x.id === id);
        if (!g) return;
        (g.pontos ??= []).splice(i, 0, [grade(p.x, e.altKey), grade(p.y, e.altKey)]);
        dRef.current = novo;
        setD(novo);
        mudarGesto({ tipo: 'ponto', antes: atual, id, i });
      } else if (alca.startsWith('div:')) mudarGesto({ tipo: 'div', antes: atual, id, i: Number(alca.slice(4)) });
      return;
    }

    if (ferramenta.tipo === 'peca') {
      const peca = pecas[ferramenta.i];
      if (peca) colocarPeca(peca, p.x, p.y, e.shiftKey);
      return;
    }

    const id = alvo.closest('[data-id]')?.getAttribute('data-id') ?? null;
    const no = id ? atual.nos.find((n) => n.id === id) : undefined;
    const lig = id ? atual.ligacoes.find((g) => g.id === id) : undefined;

    if (ferramenta.tipo === 'ligar') {
      const origem = no ?? noEm(atual, p.x, p.y);
      if (!origem) {
        prender();
        mudarGesto({ tipo: 'area', x0: p.x, y0: p.y, x: p.x, y: p.y, soma: false, antes: [] });
        return;
      }
      e.preventDefault();
      prender();
      mudarGesto({ tipo: 'ligar', de: origem.id, x0: p.x, y0: p.y, x: p.x, y: p.y });
      return;
    }

    if (no) {
      e.preventDefault();
      let selecao = selRef.current;
      if (e.shiftKey) {
        selecao = selecao.includes(no.id) ? selecao.filter((s) => s !== no.id) : [...selecao, no.id];
        setSel(selecao);
        if (!selecao.includes(no.id)) return;
      } else if (!selecao.includes(no.id)) {
        selecao = [no.id];
        setSel(selecao);
      }
      const escolhidos = selecao.filter((s) => atual.nos.some((n) => n.id === s));
      const todos = new Set<string>();
      for (const s of escolhidos) {
        todos.add(s);
        for (const f of descendentes(atual, s)) todos.add(f);
      }
      const topo = escolhidos.filter((s) => {
        let pai = atual.nos.find((n) => n.id === s)?.pai;
        while (pai) {
          if (escolhidos.includes(pai)) return false;
          pai = atual.nos.find((n) => n.id === pai)?.pai;
        }
        return true;
      });
      // linha de vida sozinha só anda na horizontal; as mensagens e as outras ficam no lugar
      const vidas = atual.nos.filter(ehVida);
      const algumaVida = vidas.some((v) => todos.has(v.id));
      const soHorizontal = algumaVida && !vidas.every((v) => todos.has(v.id));
      prender();
      mudarGesto({ tipo: 'mover', antes: atual, ids: [...todos], topo, principal: no.id, px: p.x, py: p.y, soHorizontal, mexeu: false });
      return;
    }
    if (lig) {
      e.preventDefault();
      if (e.shiftKey) setSel(selRef.current.includes(lig.id) ? selRef.current.filter((s) => s !== lig.id) : [...selRef.current, lig.id]);
      else setSel([lig.id]);
      if (lig.y !== undefined && !e.shiftKey) {
        prender();
        mudarGesto({ tipo: 'msg', antes: atual, id: lig.id, py: p.y, y0: lig.y });
      }
      return;
    }
    // fundo: seleção por área
    prender();
    if (!e.shiftKey) setSel([]);
    mudarGesto({ tipo: 'area', x0: p.x, y0: p.y, x: p.x, y: p.y, soma: e.shiftKey, antes: e.shiftKey ? selRef.current : [] });
  };

  const aoMover = (e: React.PointerEvent) => {
    const g = gestoRef.current;
    if (!g) return;
    const p = mundo(e);
    const livre = e.altKey;
    switch (g.tipo) {
      case 'vista':
        setVista({ ...vistaRef.current, x: g.vx + e.clientX - g.cx, y: g.vy + e.clientY - g.cy });
        break;
      case 'mover': {
        const principal = g.antes.nos.find((n) => n.id === g.principal)!;
        let nx = grade(principal.x + p.x - g.px, livre);
        let ny = grade(principal.y + p.y - g.py, livre);
        let dx = nx - principal.x;
        let dy = ny - principal.y;
        if (g.soHorizontal) dy = 0;
        // a ativação sozinha anda só na vertical, presa à linha de vida
        if (g.topo.length === 1 && principal.forma === 'ativacao') dx = 0;
        if (!g.mexeu && Math.hypot(p.x - g.px, p.y - g.py) * vistaRef.current.z < 3) return;
        nx = dx;
        ny = dy;
        const novo = copia(g.antes);
        deslocar(novo, new Set(g.ids), nx, ny);
        dRef.current = novo;
        setD(novo);
        if (!g.mexeu) mudarGesto({ ...g, mexeu: true });
        break;
      }
      case 'redim': {
        const n0 = g.antes.nos.find((n) => n.id === g.id)!;
        const novo = copia(g.antes);
        const n = novo.nos.find((m) => m.id === g.id)!;
        const pedido = tamanhoPedido(n0);
        const minL = ehVida(n0) ? n0.l : Math.max(pedido && !ehVida(n0) ? pedido.l : 24, 12);
        const minA = Math.max(pedido && !ehVida(n0) ? pedido.a : 20, n0.forma === 'barra' ? 4 : 12);
        if (!ehVida(n0)) n.l = Math.max(minL, grade(n0.l + p.x - g.px, livre));
        n.a = Math.max(ehVida(n0) ? 120 : minA, grade(n0.a + p.y - g.py, livre));
        if (n.divisoes) n.divisoes = n.divisoes.map((v) => Math.min(v, n.y + n.a - 12));
        dRef.current = novo;
        setD(novo);
        break;
      }
      case 'ligar':
        mudarGesto({ ...g, x: p.x, y: p.y });
        break;
      case 'area': {
        mudarGesto({ ...g, x: p.x, y: p.y });
        const x0 = Math.min(g.x0, p.x);
        const x1 = Math.max(g.x0, p.x);
        const y0 = Math.min(g.y0, p.y);
        const y1 = Math.max(g.y0, p.y);
        const atual = dRef.current;
        const dentro = new Set(atual.nos.filter((n) => n.x >= x0 && n.y >= y0 && n.x + n.l <= x1 && n.y + n.a <= y1).map((n) => n.id));
        const ligs = atual.ligacoes.filter((l) => dentro.has(l.de) && dentro.has(l.para)).map((l) => l.id);
        setSel([...new Set([...g.antes, ...dentro, ...ligs])]);
        break;
      }
      case 'ponto': {
        const novo = copia(dRef.current);
        const l = novo.ligacoes.find((x) => x.id === g.id);
        if (!l?.pontos?.[g.i]) return;
        l.pontos[g.i] = [grade(p.x, livre), grade(p.y, livre)];
        dRef.current = novo;
        setD(novo);
        break;
      }
      case 'msg': {
        const novo = copia(g.antes);
        const l = novo.ligacoes.find((x) => x.id === g.id);
        const a = novo.nos.find((n) => n.id === l?.de);
        const b = novo.nos.find((n) => n.id === l?.para);
        if (!l || !a || !b) return;
        const [topo, fundo] = faixaDaMensagem(a, b);
        l.y = Math.min(fundo, Math.max(topo, grade(g.y0 + p.y - g.py, livre)));
        dRef.current = novo;
        setD(novo);
        break;
      }
      case 'div': {
        const novo = copia(g.antes);
        const n = novo.nos.find((m) => m.id === g.id);
        if (!n?.divisoes) return;
        const cima = g.i > 0 ? n.divisoes[g.i - 1]! + 20 : n.y + 28;
        const baixo = g.i < n.divisoes.length - 1 ? n.divisoes[g.i + 1]! - 20 : n.y + n.a - 12;
        n.divisoes[g.i] = Math.min(baixo, Math.max(cima, grade(p.y, livre)));
        dRef.current = novo;
        setD(novo);
        break;
      }
    }
  };

  const aoSoltar = (e: React.PointerEvent) => {
    const g = gestoRef.current;
    if (!g) return;
    try {
      caixa.current?.releasePointerCapture(e.pointerId);
    } catch {
      /* sem captura */
    }
    mudarGesto(null);
    const p = mundo(e);
    switch (g.tipo) {
      case 'mover': {
        if (!g.mexeu) return;
        const novo = copia(dRef.current);
        adotar(novo, g.topo);
        aplicar(novo, g.antes);
        break;
      }
      case 'redim':
      case 'ponto':
      case 'msg':
      case 'div':
        if (dRef.current !== g.antes) aplicar(dRef.current, g.antes);
        break;
      case 'ligar': {
        const atual = dRef.current;
        let a: No | null = atual.nos.find((n) => n.id === g.de) ?? null;
        let b: No | null = noEm(atual, p.x, p.y);
        if (!a || !b) return;
        if (tipo === 'sequencia') {
          a = pontaDaMensagem(atual, a);
          b = pontaDaMensagem(atual, b);
          if (!a || !b) {
            c.aviso('Na sequência, a mensagem vai de uma linha de vida para outra.');
            return;
          }
        }
        if (a.id === b.id && (!COM_LACO.has(tipo) || Math.hypot(p.x - g.x0, p.y - g.y0) * vistaRef.current.z < 6)) return;
        const escolhido = tiposLigacao[ligacaoEscolhida] ?? tiposLigacao[0];
        if (!escolhido) return;
        if (tipo === 'comunicacao') {
          const ja = atual.ligacoes.find((l) => (l.de === a!.id && l.para === b!.id) || (l.de === b!.id && l.para === a!.id));
          if (ja) {
            setSel([ja.id]);
            return;
          }
        }
        const novo = copia(atual);
        const lig = novaLigacao(novo, escolhido, a.id, b.id);
        if (tipo === 'sequencia') {
          const [topo, fundo] = faixaDaMensagem(a, b);
          lig.y = Math.min(fundo, Math.max(topo, grade(g.y0, false)));
          if (!lig.rotulo) lig.rotulo = escolhido.id === 'resposta' ? '' : 'mensagem()';
          if (lig.rotulo === '') lig.rotulo = null;
        }
        if (tipo === 'estados' && !lig.rotulo) lig.rotulo = null;
        novo.ligacoes.push(lig);
        aplicar(novo, atual);
        setSel([lig.id]);
        break;
      }
      default:
        break;
    }
  };

  const aoDuploClique = (e: React.MouseEvent) => {
    const alvo = e.target as Element;
    const alca = alvo.closest('[data-alca]')?.getAttribute('data-alca');
    if (alca?.startsWith('ponto:')) {
      const i = Number(alca.slice(6));
      const id = selRef.current[0];
      mudar((x) => {
        const l = x.ligacoes.find((m) => m.id === id);
        if (!l?.pontos) return;
        l.pontos.splice(i, 1);
        if (!l.pontos.length) delete l.pontos;
      });
      return;
    }
    const id = alvo.closest('[data-id]')?.getAttribute('data-id');
    if (id) {
      setSel([id]);
      abrirNome();
    }
  };

  // ----- desenho ----------------------------------------------------------------------------
  const html = useMemo(() => corpo(d, true), [d]);
  const z = vista.z;
  const unico = sel.length === 1 ? sel[0]! : null;
  const noSel = unico ? d.nos.find((n) => n.id === unico) : undefined;
  const ligSel = unico ? d.ligacoes.find((g) => g.id === unico) : undefined;
  const r = 4 / z;
  const tam = 8 / z;

  const sobreposicao: ReactNode[] = [];
  for (const id of sel) {
    const n = d.nos.find((m) => m.id === id);
    if (n) {
      sobreposicao.push(<rect key={`s${id}`} className="uml-sel" x={n.x - 3} y={n.y - 3} width={n.l + 6} height={n.a + 6} vectorEffect="non-scaling-stroke" />);
      continue;
    }
    const g = d.ligacoes.find((m) => m.id === id);
    if (g) {
      const pts = pontosDaLigacao(d, g);
      if (pts.length) sobreposicao.push(<polyline key={`s${id}`} className="uml-sel-ligacao" points={pts.map((q) => q.join(',')).join(' ')} vectorEffect="non-scaling-stroke" />);
    }
  }
  if (noSel && !gesto) {
    if (!TAMANHO_FIXO.has(noSel.forma)) {
      const vida = ehVida(noSel);
      const hx = vida ? noSel.x + noSel.l / 2 : noSel.x + noSel.l + 3;
      const hy = noSel.y + noSel.a + 3;
      sobreposicao.push(<rect key="redim" data-alca="redim" className={`uml-cabo ${vida ? 'vertical' : ''}`} x={hx - tam / 2} y={hy - tam / 2} width={tam} height={tam} vectorEffect="non-scaling-stroke" />);
    }
    if (noSel.divisoes) {
      noSel.divisoes.forEach((dv, i) => {
        sobreposicao.push(<rect key={`div${i}`} data-alca={`div:${i}`} className="uml-cabo vertical" x={noSel.x + noSel.l / 2 - tam} y={dv - tam / 2} width={tam * 2} height={tam} vectorEffect="non-scaling-stroke" />);
      });
    }
    if (ferramenta.tipo === 'selecionar' && tiposLigacao.length && tipo !== 'sequencia' && noSel.forma !== 'ativacao') {
      const portas: [number, number][] = [
        [noSel.x + noSel.l / 2, noSel.y - 12 / z],
        [noSel.x + noSel.l + 12 / z, noSel.y + noSel.a / 2],
        [noSel.x + noSel.l / 2, noSel.y + noSel.a + 12 / z],
        [noSel.x - 12 / z, noSel.y + noSel.a / 2],
      ];
      portas.forEach(([px, py], i) => sobreposicao.push(
        <circle key={`p${i}`} data-alca="porta" className="uml-porta" cx={px} cy={py} r={r * 1.25} vectorEffect="non-scaling-stroke"><title>Arraste para ligar</title></circle>,
      ));
    }
  }
  if (ligSel && !gesto) {
    if (ligSel.y !== undefined) {
      const pts = pontosDaLigacao(d, ligSel);
      if (pts.length >= 2) {
        const mx = (pts[0]![0] + pts[pts.length - 1]![0]) / 2;
        sobreposicao.push(<rect key="msg" data-alca="msg" className="uml-cabo vertical" x={mx - tam} y={ligSel.y - tam / 2} width={tam * 2} height={tam} vectorEffect="non-scaling-stroke" />);
      }
    } else if (ligSel.de !== ligSel.para) {
      const pts = pontosDaLigacao(d, ligSel);
      for (let i = 1; i < pts.length - 1; i++) {
        sobreposicao.push(<rect key={`pt${i}`} data-alca={`ponto:${i - 1}`} className="uml-cabo" x={pts[i]![0] - tam / 2} y={pts[i]![1] - tam / 2} width={tam} height={tam} vectorEffect="non-scaling-stroke"><title>Arraste para dobrar; dois cliques tiram a dobra</title></rect>);
      }
      for (let i = 0; i < pts.length - 1; i++) {
        const mx = (pts[i]![0] + pts[i + 1]![0]) / 2;
        const my = (pts[i]![1] + pts[i + 1]![1]) / 2;
        sobreposicao.push(<circle key={`m${i}`} data-alca={`meio:${i}`} className="uml-meio" cx={mx} cy={my} r={r} vectorEffect="non-scaling-stroke"><title>Arraste para dobrar a ligação</title></circle>);
      }
    }
  }
  if (gesto?.tipo === 'ligar') {
    const alvo = noEm(d, gesto.x, gesto.y);
    if (alvo && alvo.id !== gesto.de) sobreposicao.push(<rect key="alvo" className="uml-alvo" x={alvo.x - 4} y={alvo.y - 4} width={alvo.l + 8} height={alvo.a + 8} vectorEffect="non-scaling-stroke" />);
    const y = tipo === 'sequencia' ? gesto.y0 : gesto.y;
    sobreposicao.push(<line key="previa" className="uml-previa" x1={gesto.x0} y1={gesto.y0} x2={gesto.x} y2={y} vectorEffect="non-scaling-stroke" />);
  }
  if (gesto?.tipo === 'area') {
    sobreposicao.push(
      <rect key="area" className="uml-marquee" x={Math.min(gesto.x0, gesto.x)} y={Math.min(gesto.y0, gesto.y)} width={Math.abs(gesto.x - gesto.x0)} height={Math.abs(gesto.y - gesto.y0)} vectorEffect="non-scaling-stroke" />,
    );
  }

  const cursor = gesto?.tipo === 'vista' ? 'agarrando' : ferramenta.tipo === 'peca' ? 'colocando' : ferramenta.tipo === 'ligar' ? 'ligando' : '';
  const g = GRADE * z;
  const fundo = z < 0.35 ? { backgroundImage: 'none' } : { backgroundSize: `${g}px ${g}px`, backgroundPosition: `${vista.x}px ${vista.y}px` };
  const vazioDeVerdade = !d.nos.length;

  return (
    <div className="painel-diagramas editor-uml" ref={raiz} onKeyDown={aoTeclarRaiz}>
      <div className="cabeca-painel">
        {seletor}
        {t.foco && (
          <Dica texto={`${t.foco}: o que o diagrama mostra. Vazio usa o programa inteiro.`}>
            <input
              id="umlFoco"
              className="uml-foco"
              value={foco}
              placeholder={PLACEHOLDER[tipo] ?? t.foco}
              aria-label={t.foco}
              spellCheck={false}
              onChange={(e) => setFoco(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && void gerar()}
            />
          </Dica>
        )}
        {/* com o quadro vazio, o mesmo botão está no meio dele */}
        {!vazioDeVerdade && <Botao
          variante="fantasma"
          tamanho="p"
          id="btGerarUml"
          aria-label={t.execucao ? 'Gerar da execução' : 'Gerar do código'}
          carregando={gerando}
          disabled={gerando || (t.execucao && rodando)}
          icone={t.execucao ? <Play size={14} /> : <Code2 size={14} />}
          onClick={() => void gerar()}
        >
          {t.execucao ? 'Gerar da execução' : 'Gerar do código'}
        </Botao>}
        <span className="espaco" />
        <BotaoIcone rotulo="Desfazer" teclas={['Ctrl', 'Z']} tamanho="p" disabled={!passado.current.length} icone={<Undo2 size={14} />} onClick={desfazer} />
        <BotaoIcone rotulo="Refazer" teclas={['Ctrl', 'Shift', 'Z']} tamanho="p" disabled={!futuro.current.length} icone={<Redo2 size={14} />} onClick={refazer} />
        <MenuRaiz>
          <MenuGatilho asChild>
            <Botao variante="fantasma" tamanho="p" id="btArquivoUml" aria-label="Arquivo" icone={<Download size={14} />}>Arquivo</Botao>
          </MenuGatilho>
          <MenuConteudo alinhar="end">
            <MenuItem icone={<Image size={14} />} aoEscolher={() => baixarSvg(true)} desligado={vazioDeVerdade}>Baixar SVG com as cores da tela</MenuItem>
            <MenuItem icone={<Image size={14} />} aoEscolher={() => baixarSvg(false)} desligado={vazioDeVerdade}>Baixar SVG claro</MenuItem>
            <MenuItem icone={<FileJson size={14} />} aoEscolher={baixarJson} desligado={vazioDeVerdade}>Baixar o diagrama (.uml.json)</MenuItem>
            <MenuItem icone={<FolderOpen size={14} />} aoEscolher={() => void abrirJson()}>Abrir um .uml.json</MenuItem>
            <MenuSeparador />
            <MenuItem icone={<Trash2 size={14} />} aoEscolher={limpar} perigo desligado={vazioDeVerdade}>Apagar o diagrama</MenuItem>
          </MenuConteudo>
        </MenuRaiz>
        <BotaoIcone
          rotulo={inspetorAberto ? 'Fechar o inspetor' : 'Abrir o inspetor'}
          tamanho="p"
          aria-pressed={inspetorAberto}
          icone={<PanelRight size={14} />}
          onClick={() => {
            lembrar('gandr.uml.inspetor', inspetorAberto ? 'fechado' : 'aberto');
            setInspetorAberto(!inspetorAberto);
          }}
        />
      </div>
      {(aviso || falha) && (
        <div className="uml-avisos">
          {falha ? (
            falha.erros.length ? <CaixaErro caixa={{ tipo: 'compilacao', erros: falha.erros, titulo: falha.erro }} /> : <p className="nota erro-diagrama">{falha.erro}</p>
          ) : (
            <p className="nota" id="notaUml">{aviso}</p>
          )}
        </div>
      )}
      <div className="uml-corpo">
        <div
          ref={caixa}
          id="lousaUml"
          className={`uml-lousa ${cursor}`}
          style={fundo}
          tabIndex={0}
          role="application"
          aria-label={`${t.nome}. Arraste para mover, Ctrl ou Cmd com a roda para o zoom, Delete apaga, Ctrl+Z desfaz.`}
          onPointerDown={aoApertar}
          onPointerMove={aoMover}
          onPointerUp={aoSoltar}
          onPointerCancel={() => mudarGesto(null)}
          onDoubleClick={aoDuploClique}
          onKeyDown={aoTeclarLousa}
          onKeyUp={aoSoltarTecla}
          onBlur={() => { espaco.current = false; }}
        >
          <svg className="uml uml-tela" width="100%" height="100%">
            <style>{ESTILO}</style>
            <g dangerouslySetInnerHTML={{ __html: marcadores() }} />
            <g transform={`translate(${vista.x} ${vista.y}) scale(${z})`}>
              <g className="uml-conteudo" dangerouslySetInnerHTML={{ __html: html }} />
              <g className="uml-sobre">{sobreposicao}</g>
            </g>
          </svg>
          {vazioDeVerdade && !gerando && (
            // o aperto não chega ao quadro: ele prenderia o ponteiro, e o clique no botão se perderia
            <div className="uml-vazio" onPointerDown={(e) => e.stopPropagation()}>
              <Shapes size={20} aria-hidden />
              <strong>{t.nome}</strong>
              <p>
                {t.execucao
                  ? 'Gere o diagrama rodando o programa ou desenhe com as peças à esquerda.'
                  : 'Gere o diagrama a partir do código ou desenhe com as peças à esquerda.'}
                {tipo === 'sequencia' ? ' Para uma mensagem, use Ligar e arraste de uma linha de vida para outra.' : ''}
              </p>
              <Botao variante="secundario" tamanho="p" id="btGerarUml" icone={t.execucao ? <Play size={14} /> : <Code2 size={14} />} onClick={() => void gerar()} disabled={t.execucao && rodando}>
                {t.execucao ? 'Gerar da execução' : 'Gerar do código'}
              </Botao>
            </div>
          )}
          <div className="uml-ferramentas" role="toolbar" aria-label="Peças" aria-orientation="vertical" onPointerDown={(e) => e.stopPropagation()}>
            <Dica texto="Selecionar e mover" teclas={['V']} lado="right">
              <button type="button" className="uml-ferramenta" aria-pressed={ferramenta.tipo === 'selecionar'} aria-label="Selecionar" onClick={() => setFerramenta({ tipo: 'selecionar' })}>
                <MousePointer2 size={16} />
              </button>
            </Dica>
            {tiposLigacao.length > 0 && (
              <Dica texto="Ligar dois elementos" teclas={['L']} lado="right">
                <button type="button" className="uml-ferramenta" aria-pressed={ferramenta.tipo === 'ligar'} aria-label="Ligar" onClick={() => setFerramenta({ tipo: 'ligar' })}>
                  <Cable size={16} />
                </button>
              </Dica>
            )}
            <span className="uml-divisor" />
            {pecas.map((p, i) => (
              <Dica key={`${p.forma}${i}`} texto={`${p.rotulo}: clique na área de desenho para colocar. Com Shift, você coloca vários.`} lado="right">
                <button
                  type="button"
                  className="uml-ferramenta"
                  data-peca={p.forma}
                  aria-pressed={ferramenta.tipo === 'peca' && ferramenta.i === i}
                  aria-label={p.rotulo}
                  onClick={() => setFerramenta(ferramenta.tipo === 'peca' && ferramenta.i === i ? { tipo: 'selecionar' } : { tipo: 'peca', i })}
                >
                  <Glifo forma={p.forma} />
                </button>
              </Dica>
            ))}
          </div>
          {ferramenta.tipo === 'ligar' && tiposLigacao.length > 1 && (
            <div className="uml-tipos-ligacao" role="radiogroup" aria-label="Tipo de ligação" onPointerDown={(e) => e.stopPropagation()}>
              {tiposLigacao.map((tl, i) => (
                <button key={`${tl.id}${i}`} type="button" role="radio" aria-checked={ligacaoEscolhida === i} className="uml-tipo-ligacao" onClick={() => setLigacaoEscolhida(i)}>
                  {tl.rotulo}
                </button>
              ))}
            </div>
          )}
          <div className="zoom uml-zoom" role="group" aria-label="Zoom" onPointerDown={(e) => e.stopPropagation()}>
            <BotaoIcone rotulo="Diminuir" teclas={['-']} tamanho="p" icone={<Minus size={14} />} onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1 / 1.2); }} />
            <button type="button" className="zoom-valor" onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1 / z); }} title="Tamanho original (0)">
              {Math.round(z * 100)}%
            </button>
            <BotaoIcone rotulo="Aumentar" teclas={['+']} tamanho="p" icone={<Plus size={14} />} onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1.2); }} />
            <BotaoIcone rotulo="Caber no painel" teclas={['1']} tamanho="p" icone={<Maximize2 size={14} />} onClick={caber} />
          </div>
        </div>
        {inspetorAberto && (
          <aside className="uml-inspetor" aria-label="Inspetor">
            <Inspetor d={d} sel={sel} mudar={mudar} refNome={refNome} />
          </aside>
        )}
      </div>
    </div>
  );
}
