// Diagramas: classes, fluxogramas e árvore de chamadas, numa lousa com zoom no cursor e arrastar.
// O desenho vem do núcleo com as cores do tema claro; o estilo.css troca essas cores pelas do tema
// atual, então o "Baixar SVG" continua exportando o arquivo claro, que abre igual fora do editor.
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import * as Select from '@radix-ui/react-select';
import { ChevronDown, Check, RefreshCw, Download, Minus, Plus, Maximize2, Shapes } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { Botao, BotaoIcone } from '../componentes/ui';
import { Vazio, CaixaErro } from './comum';

const ZOOM_MIN = 0.1;
const ZOOM_MAX = 4;
const GRADE = 18;
const MARGEM = 32;

interface Vista { x: number; y: number; z: number }

const limitar = (z: number) => Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, z));

/** Tamanho do desenho em pixels de mundo, pelo viewBox (ou pelos atributos width e height). */
function tamanhoDo(svg: SVGSVGElement | null) {
  if (!svg) return null;
  const vb = svg.viewBox?.baseVal;
  const w = vb && vb.width ? vb.width : Number.parseFloat(svg.getAttribute('width') || '0');
  const h = vb && vb.height ? vb.height : Number.parseFloat(svg.getAttribute('height') || '0');
  return w > 0 && h > 0 ? { w, h } : null;
}

export function Diagramas() {
  const opcoes = useEstado((s) => s.diagramaOpcoes);
  const escolha = useEstado((s) => s.diagramaEscolha);
  const svg = useEstado((s) => s.diagramaSvg);
  const nota = useEstado((s) => s.diagramaNota);
  const estado = useEstado((s) => s.diagramaEstado);
  const erro = useEstado((s) => s.diagramaErro);
  const erros = useEstado((s) => s.diagramaErros);
  const caixa = useRef<HTMLDivElement>(null);
  const mundo = useRef<HTMLDivElement>(null);
  const [vista, setVista] = useState<Vista>({ x: 0, y: 0, z: 1 });
  const [suave, setSuave] = useState(false);
  const [arrastando, setArrastando] = useState(false);
  const vistaRef = useRef(vista);
  vistaRef.current = vista;
  const toques = useRef(new Map<number, { x: number; y: number }>());
  const gesto = useRef<{ ultimo: { x: number; y: number }; distancia: number } | null>(null);
  const escolhaVista = useRef('');
  const pendente = useRef(false);

  const mudar = useCallback((v: Vista, animar = false) => {
    setSuave(animar);
    setVista(v);
  }, []);

  /** Aplica o zoom mantendo parado o ponto da tela indicado (como a lousa da Nullversity). */
  const zoomEm = useCallback((px: number, py: number, fator: number, animar = false) => {
    const v = vistaRef.current;
    const z = limitar(v.z * fator);
    const mx = (px - v.x) / v.z;
    const my = (py - v.y) / v.z;
    mudar({ x: px - mx * z, y: py - my * z, z }, animar);
  }, [mudar]);

  const centro = () => {
    const el = caixa.current;
    return { x: (el?.clientWidth || 0) / 2, y: (el?.clientHeight || 0) / 2 };
  };

  /** Enquadra o desenho no centro, sem ampliar além de 100%. */
  const caber = useCallback((animar = true) => {
    const el = caixa.current;
    const t = tamanhoDo(mundo.current?.querySelector('svg') ?? null);
    if (!el || !t || !el.clientWidth || !el.clientHeight) return;
    const z = limitar(Math.min((el.clientWidth - MARGEM * 2) / t.w, (el.clientHeight - MARGEM * 2) / t.h, 1));
    mudar({ x: (el.clientWidth - t.w * z) / 2, y: (el.clientHeight - t.h * z) / 2, z }, animar);
  }, [mudar]);

  // Desenho novo: enquadra. Ao só atualizar o mesmo diagrama, mantém a vista em que a pessoa estava.
  // Com AnimatePresence em modo "wait", a lousa pode montar depois deste efeito: aí quem enquadra é o ref.
  useLayoutEffect(() => {
    if (!svg || escolhaVista.current === escolha) return;
    escolhaVista.current = escolha;
    pendente.current = true;
    if (mundo.current?.querySelector('svg')) {
      pendente.current = false;
      caber(false);
    }
  }, [svg, escolha, caber]);

  const refMundo = useCallback((el: HTMLDivElement | null) => {
    mundo.current = el;
    if (el && pendente.current && el.querySelector('svg')) {
      pendente.current = false;
      caber(false);
    }
  }, [caber]);

  useEffect(() => {
    if (!svg) escolhaVista.current = '';
  }, [svg]);

  // A roda precisa de preventDefault, e o React registra onWheel como passivo.
  useEffect(() => {
    const el = caixa.current;
    if (!el) return;
    const roda = (e: WheelEvent) => {
      if (!mundo.current?.querySelector('svg')) return;
      e.preventDefault();
      const r = el.getBoundingClientRect();
      const fator = e.deltaMode === 1 ? 16 : 1;
      if (e.ctrlKey || e.metaKey) {
        zoomEm(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * fator * 0.01));
      } else {
        const v = vistaRef.current;
        const dx = e.shiftKey && !e.deltaX ? e.deltaY : e.deltaX;
        const dy = e.shiftKey && !e.deltaX ? 0 : e.deltaY;
        mudar({ ...v, x: v.x - dx * fator, y: v.y - dy * fator });
      }
    };
    el.addEventListener('wheel', roda, { passive: false });
    return () => el.removeEventListener('wheel', roda);
  }, [zoomEm, mudar]);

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
    if (!svg || (e.pointerType === 'mouse' && e.button !== 0 && e.button !== 1)) return;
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
    mudar(nova);
  };

  const aoSoltar = (e: React.PointerEvent<HTMLDivElement>) => {
    toques.current.delete(e.pointerId);
    recomecarGesto();
    if (!toques.current.size) setArrastando(false);
  };

  const aoTeclar = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (!svg || e.ctrlKey || e.metaKey || e.altKey) return;
    const { x, y } = centro();
    const v = vistaRef.current;
    const passo = e.shiftKey ? 160 : 48;
    const acoes: Record<string, () => void> = {
      '+': () => zoomEm(x, y, 1.2, true),
      '=': () => zoomEm(x, y, 1.2, true),
      '-': () => zoomEm(x, y, 1 / 1.2, true),
      '0': () => zoomEm(x, y, 1 / v.z, true),
      '1': () => caber(),
      ArrowLeft: () => mudar({ ...v, x: v.x + passo }, true),
      ArrowRight: () => mudar({ ...v, x: v.x - passo }, true),
      ArrowUp: () => mudar({ ...v, y: v.y + passo }, true),
      ArrowDown: () => mudar({ ...v, y: v.y - passo }, true),
    };
    const acao = acoes[e.key];
    if (!acao) return;
    e.preventDefault();
    acao();
  };

  const lista = opcoes.length ? opcoes : [{ valor: 'classes', rotulo: 'Diagrama de classes' }];
  const grade = GRADE * vista.z;
  const fundo = svg
    ? vista.z < 0.4
      ? { backgroundImage: 'none' }
      : { backgroundSize: `${grade}px ${grade}px`, backgroundPosition: `${vista.x}px ${vista.y}px` }
    : undefined;

  return (
    <div className="painel-diagramas">
      <div className="cabeca-painel">
        <Select.Root value={escolha} onValueChange={c.escolherDiagrama}>
          <Select.Trigger className="seletor" id="selDiagrama" aria-label="Diagrama">
            <Select.Value />
            <Select.Icon className="seletor-seta"><ChevronDown size={14} /></Select.Icon>
          </Select.Trigger>
          <Select.Portal>
            <Select.Content className="menu menu-select" position="popper" sideOffset={6} collisionPadding={10}>
              <Select.Viewport>
                {lista.map((o) => (
                  <Select.Item key={o.valor} value={o.valor} className="menu-item">
                    <span className="menu-icone"><Select.ItemIndicator><Check size={14} /></Select.ItemIndicator></span>
                    <Select.ItemText>{o.rotulo}</Select.ItemText>
                  </Select.Item>
                ))}
              </Select.Viewport>
            </Select.Content>
          </Select.Portal>
        </Select.Root>
        <Botao variante="fantasma" tamanho="p" id="btAtualizarDiagrama" icone={<RefreshCw size={14} className={estado === 'carregando' ? 'girando' : ''} />} onClick={c.desenharDiagrama}>
          Atualizar
        </Botao>
        <span className="espaco" />
        {svg && (
          <div className="zoom" role="group" aria-label="Zoom">
            <BotaoIcone rotulo="Diminuir" teclas={['-']} tamanho="p" icone={<Minus size={14} />} onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1 / 1.2, true); }} />
            <button type="button" className="zoom-valor" onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1 / vista.z, true); }} title="Tamanho original (0)">
              {Math.round(vista.z * 100)}%
            </button>
            <BotaoIcone rotulo="Aumentar" teclas={['+']} tamanho="p" icone={<Plus size={14} />} onClick={() => { const p = centro(); zoomEm(p.x, p.y, 1.2, true); }} />
            <BotaoIcone rotulo="Caber no painel" teclas={['1']} tamanho="p" icone={<Maximize2 size={14} />} onClick={() => caber()} />
          </div>
        )}
        <Botao variante="fantasma" tamanho="p" id="btBaixarSvg" icone={<Download size={14} />} onClick={c.baixarSvg} disabled={!svg}>
          Baixar SVG
        </Botao>
      </div>
      <AnimatePresence>
        {nota && (
          <motion.p id="notaDiagrama" className="nota" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }} exit={{ opacity: 0, height: 0 }}>
            {nota}
          </motion.p>
        )}
      </AnimatePresence>
      <div
        id="diagrama"
        ref={caixa}
        className={`diagrama ${svg ? 'lousa' : ''} ${arrastando ? 'arrastando' : ''} ${estado === 'carregando' ? 'carregando' : ''}`}
        style={fundo}
        tabIndex={svg ? 0 : -1}
        aria-label={svg ? 'Diagrama. Arraste para mover, Ctrl ou Cmd com a roda para o zoom, 1 para caber no painel, 0 para o tamanho original' : undefined}
        onPointerDown={aoApertar}
        onPointerMove={aoMover}
        onPointerUp={aoSoltar}
        onPointerCancel={aoSoltar}
        onDoubleClick={(e) => { if (svg && !(e.target as HTMLElement).closest('button')) caber(); }}
        onKeyDown={aoTeclar}
      >
        <AnimatePresence mode="wait">
          {estado === 'erro' ? (
            <motion.div key="erro" className="diagrama-aviso" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              {erros.length ? <CaixaErro caixa={{ tipo: 'compilacao', erros, titulo: erro }} /> : <p className="nota erro-diagrama">{erro}</p>}
            </motion.div>
          ) : svg ? (
            <motion.div key="mundo" className="diagrama-camada" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }}>
              <div
                ref={refMundo}
                className={`diagrama-mundo ${suave ? 'suave' : ''}`}
                style={{ transform: `translate(${vista.x}px, ${vista.y}px) scale(${vista.z})` }}
              >
                <motion.div
                  key={svg}
                  className="diagrama-svg"
                  initial={{ opacity: 0, filter: 'blur(4px)' }}
                  animate={{ opacity: 1, filter: 'blur(0px)' }}
                  transition={{ type: 'spring', stiffness: 260, damping: 28 }}
                  dangerouslySetInnerHTML={{ __html: svg }}
                />
              </div>
            </motion.div>
          ) : estado === 'carregando' ? (
            <motion.div key="esqueleto" className="esqueleto-diagrama" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <i /><i /><i />
            </motion.div>
          ) : (
            <Vazio key="vazio" icone={<Shapes size={22} />} titulo="Desenhe o seu código">
              <p>Classes e heranças, o fluxograma de cada função ou a árvore das chamadas de uma execução.</p>
            </Vazio>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
