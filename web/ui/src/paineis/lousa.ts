// A lousa dos desenhos: zoom no cursor, arrastar com o mouse ou dois dedos,
// teclas e enquadrar. Usada pelos Diagramas e pelo fluxograma vivo.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type MutableRefObject } from 'react';
import { ouvirPinca } from './pinca';

const ZOOM_MIN = 0.1;
const ZOOM_MAX = 4;
const GRADE = 18;
const MARGEM = 32;

export interface Vista { x: number; y: number; z: number }

const limitar = (z: number) => Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, z));

/** Tamanho do desenho em pixels de mundo, pelo viewBox (ou pelos atributos width e height). */
function tamanhoDo(svg: SVGSVGElement | null) {
  if (!svg) return null;
  const vb = svg.viewBox?.baseVal;
  const w = vb && vb.width ? vb.width : Number.parseFloat(svg.getAttribute('width') || '0');
  const h = vb && vb.height ? vb.height : Number.parseFloat(svg.getAttribute('height') || '0');
  return w > 0 && h > 0 ? { w, h } : null;
}

/**
 * `temDesenho`: a lousa tem o que mostrar (sem isso, não pega a roda nem o
 * arrasto). `chave`: quando muda, o desenho novo é enquadrado; com a mesma
 * chave, a vista em que a pessoa estava fica. `medida`: o tamanho do mundo,
 * quando ele não é um desenho só (o quadro do Fluxo tem vários).
 */
export function useLousa(temDesenho: boolean, chave: string, medida?: () => { w: number; h: number } | null) {
  // A caixa pode aparecer depois do primeiro desenho (o Fluxo começa com o convite e só mostra o
  // quadro depois de gravar a execução). A roda e a pinça são ligadas na caixa que estiver na tela,
  // então a referência avisa quando o elemento muda.
  const [elCaixa, setElCaixa] = useState<HTMLDivElement | null>(null);
  const caixa = useMemo(() => {
    let atual: HTMLDivElement | null = null;
    return {
      get current() { return atual; },
      set current(el: HTMLDivElement | null) {
        atual = el;
        setElCaixa(el);
      },
    } as MutableRefObject<HTMLDivElement | null>;
  }, []);
  const mundo = useRef<HTMLDivElement | null>(null);
  const [vista, setVista] = useState<Vista>({ x: 0, y: 0, z: 1 });
  const [suave, setSuave] = useState(false);
  const [arrastando, setArrastando] = useState(false);
  const vistaRef = useRef(vista);
  vistaRef.current = vista;
  const toques = useRef(new Map<number, { x: number; y: number }>());
  const gesto = useRef<{ ultimo: { x: number; y: number }; distancia: number } | null>(null);
  const chaveVista = useRef('');
  const pendente = useRef(false);
  /** A pessoa mexeu na vista desde o último enquadramento. */
  const mexeu = useRef(false);
  const medidaRef = useRef(medida);
  medidaRef.current = medida;

  const mudar = useCallback((v: Vista, animar = false) => {
    // Eventos seguidos (roda, pinça) chegam antes do próximo desenho: a vista nova vale já.
    vistaRef.current = v;
    setSuave(animar);
    setVista(v);
  }, []);

  /** Aplica o zoom mantendo parado o ponto da tela indicado (como a lousa da Nullversity). */
  const zoomEm = useCallback((px: number, py: number, fator: number, animar = false) => {
    const v = vistaRef.current;
    const z = limitar(v.z * fator);
    const mx = (px - v.x) / v.z;
    const my = (py - v.y) / v.z;
    mexeu.current = true;
    mudar({ x: px - mx * z, y: py - my * z, z }, animar);
  }, [mudar]);

  const centro = useCallback(() => {
    const el = caixa.current;
    return { x: (el?.clientWidth || 0) / 2, y: (el?.clientHeight || 0) / 2 };
  }, []);

  /** Enquadra o desenho no centro, sem ampliar além de 100%. */
  const caber = useCallback((animar = true) => {
    const el = caixa.current;
    const t = medidaRef.current?.() ?? tamanhoDo(mundo.current?.querySelector('svg') ?? null);
    if (!el || !t || !el.clientWidth || !el.clientHeight) return;
    const z = limitar(Math.min((el.clientWidth - MARGEM * 2) / t.w, (el.clientHeight - MARGEM * 2) / t.h, 1));
    mexeu.current = false;
    mudar({ x: (el.clientWidth - t.w * z) / 2, y: (el.clientHeight - t.h * z) / 2, z }, animar);
  }, [mudar]);

  /**
   * Traz para a vista o retângulo (em pixels do desenho), sem mudar o zoom:
   * só anda se ele estiver fora ou colado na borda.
   */
  const mostrar = useCallback((r: { x: number; y: number; w: number; h: number }, animar = true) => {
    const el = caixa.current;
    if (!el) return;
    const v = vistaRef.current;
    const folga = 40;
    const esq = v.x + r.x * v.z;
    const topo = v.y + r.y * v.z;
    const dir = esq + r.w * v.z;
    const baixo = topo + r.h * v.z;
    let dx = 0;
    let dy = 0;
    if (esq < folga) dx = folga - esq;
    else if (dir > el.clientWidth - folga) dx = el.clientWidth - folga - dir;
    if (topo < folga) dy = folga - topo;
    else if (baixo > el.clientHeight - folga) dy = el.clientHeight - folga - baixo;
    if (dx || dy) mudar({ ...v, x: v.x + dx, y: v.y + dy }, animar);
  }, [mudar]);

  /**
   * Põe o retângulo (em pixels do desenho) no meio do painel, no zoom `z`
   * (sem ele, o zoom de agora). Não conta como mexer da pessoa.
   */
  const irPara = useCallback((r: { x: number; y: number; w: number; h: number }, animar = true, z?: number) => {
    const el = caixa.current;
    if (!el || !el.clientWidth) return;
    const zz = limitar(z ?? vistaRef.current.z);
    mudar({ x: el.clientWidth / 2 - (r.x + r.w / 2) * zz, y: el.clientHeight / 2 - (r.y + r.h / 2) * zz, z: zz }, animar);
  }, [mudar]);

  // Desenho novo: enquadra. Se a lousa monta depois deste efeito, quem enquadra é o ref.
  useLayoutEffect(() => {
    if (!temDesenho || chaveVista.current === chave) return;
    chaveVista.current = chave;
    pendente.current = true;
    if (mundo.current?.querySelector('svg')) {
      pendente.current = false;
      caber(false);
    }
  }, [temDesenho, chave, caber]);

  const refMundo = useCallback((el: HTMLDivElement | null) => {
    mundo.current = el;
    if (el && pendente.current && el.querySelector('svg')) {
      pendente.current = false;
      caber(false);
    }
  }, [caber]);

  useEffect(() => {
    if (!temDesenho) chaveVista.current = '';
  }, [temDesenho]);

  // A roda precisa de preventDefault, e o React registra onWheel como passivo.
  // A pinça chega como roda com ctrlKey no Chrome e no Firefox, e como gesto no WebKit do macOS.
  useEffect(() => {
    const el = elCaixa;
    if (!el) return;
    const temSvg = () => !!mundo.current?.querySelector('svg');
    let partida = vistaRef.current;
    const pinca = ouvirPinca(el, {
      pode: temSvg,
      comecar: () => { partida = vistaRef.current; },
      ampliar: (escala, x, y) => {
        const z = limitar(partida.z * escala);
        const v = vistaRef.current;
        zoomEm(x, y, z / v.z);
      },
    });
    const roda = (e: WheelEvent) => {
      if (!temSvg()) return;
      e.preventDefault();
      // Durante o gesto do WebKit a pinça já está sendo aplicada; a roda junto ampliaria duas vezes.
      if (pinca.ativa() && (e.ctrlKey || e.metaKey)) return;
      const r = el.getBoundingClientRect();
      const fator = e.deltaMode === 1 ? 16 : 1;
      if (e.ctrlKey || e.metaKey) {
        zoomEm(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * fator * 0.01));
      } else {
        const v = vistaRef.current;
        const dx = e.shiftKey && !e.deltaX ? e.deltaY : e.deltaX;
        const dy = e.shiftKey && !e.deltaX ? 0 : e.deltaY;
        mexeu.current = true;
        mudar({ ...v, x: v.x - dx * fator, y: v.y - dy * fator });
      }
    };
    el.addEventListener('wheel', roda, { passive: false });
    return () => {
      el.removeEventListener('wheel', roda);
      pinca.desligar();
    };
  }, [elCaixa, zoomEm, mudar]);

  const local = (e: { clientX: number; clientY: number }) => {
    const r = caixa.current!.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };

  const recomecarGesto = () => {
    const pts = [...toques.current.values()];
    if (!pts.length) { gesto.current = null; return; }
    const meio = pts.length > 1 ? { x: (pts[0]!.x + pts[1]!.x) / 2, y: (pts[0]!.y + pts[1]!.y) / 2 } : pts[0]!;
    const distancia = pts.length > 1 ? Math.hypot(pts[0]!.x - pts[1]!.x, pts[0]!.y - pts[1]!.y) : 0;
    gesto.current = { ultimo: meio, distancia };
  };

  const aoApertar = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!temDesenho || (e.pointerType === 'mouse' && e.button !== 0 && e.button !== 1)) return;
    if ((e.target as HTMLElement).closest('button, a, input')) return;
    e.preventDefault();
    caixa.current?.focus({ preventScroll: true });
    caixa.current?.setPointerCapture(e.pointerId);
    toques.current.set(e.pointerId, local(e));
    recomecarGesto();
    setArrastando(true);
  };

  const aoMover = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!toques.current.has(e.pointerId) || !gesto.current) return;
    toques.current.set(e.pointerId, local(e));
    const pts = [...toques.current.values()];
    const g = gesto.current;
    const meio = pts.length > 1 ? { x: (pts[0]!.x + pts[1]!.x) / 2, y: (pts[0]!.y + pts[1]!.y) / 2 } : pts[0]!;
    const v = vistaRef.current;
    let nova: Vista = { ...v, x: v.x + meio.x - g.ultimo.x, y: v.y + meio.y - g.ultimo.y };
    if (pts.length > 1 && g.distancia > 0) {
      const d = Math.hypot(pts[0]!.x - pts[1]!.x, pts[0]!.y - pts[1]!.y);
      const z = limitar(nova.z * (d / g.distancia));
      const mx = (meio.x - nova.x) / nova.z;
      const my = (meio.y - nova.y) / nova.z;
      nova = { x: meio.x - mx * z, y: meio.y - my * z, z };
      g.distancia = d;
    }
    g.ultimo = meio;
    mexeu.current = true;
    mudar(nova);
  };

  const aoSoltar = (e: React.PointerEvent<HTMLDivElement>) => {
    toques.current.delete(e.pointerId);
    recomecarGesto();
    if (!toques.current.size) setArrastando(false);
  };

  const aoTeclar = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (!temDesenho || e.ctrlKey || e.metaKey || e.altKey) return;
    const { x, y } = centro();
    const v = vistaRef.current;
    const passo = e.shiftKey ? 160 : 48;
    const andar = (n: Vista) => { mexeu.current = true; mudar(n, true); };
    const acoes: Record<string, () => void> = {
      '+': () => zoomEm(x, y, 1.2, true),
      '=': () => zoomEm(x, y, 1.2, true),
      '-': () => zoomEm(x, y, 1 / 1.2, true),
      '0': () => zoomEm(x, y, 1 / v.z, true),
      '1': () => caber(),
      ArrowLeft: () => andar({ ...v, x: v.x + passo }),
      ArrowRight: () => andar({ ...v, x: v.x - passo }),
      ArrowUp: () => andar({ ...v, y: v.y + passo }),
      ArrowDown: () => andar({ ...v, y: v.y - passo }),
    };
    const acao = acoes[e.key];
    if (!acao) return;
    e.preventDefault();
    acao();
  };

  const grade = GRADE * vista.z;
  const fundo = temDesenho
    ? vista.z < 0.4
      ? { backgroundImage: 'none' }
      : { backgroundSize: `${grade}px ${grade}px`, backgroundPosition: `${vista.x}px ${vista.y}px` }
    : undefined;

  const eventos = {
    onPointerDown: aoApertar,
    onPointerMove: aoMover,
    onPointerUp: aoSoltar,
    onPointerCancel: aoSoltar,
    onDoubleClick: (e: React.MouseEvent) => { if (temDesenho && !(e.target as HTMLElement).closest('button')) caber(); },
    onKeyDown: aoTeclar,
  };

  return { caixa, refMundo, vista, suave, arrastando, fundo, eventos, zoomEm, caber, centro, mostrar, irPara, mexeu };
}
