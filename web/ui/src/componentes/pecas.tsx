// Peças de formulário e de retorno usadas no editor, nas turmas e no painel do
// professor: campo, área de texto, seleção, caixa de marcar, chave, segmento,
// abas, janela, avisos com desfazer, barra de progresso, número que conta,
// pessoa (foto ou iniciais), estado vazio, carregando e erro. Exportadas por
// componentes/ui.tsx. Movimento com motion, desligado em "reduzir movimento".
import {
  createContext,
  forwardRef,
  useCallback,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type InputHTMLAttributes,
  type ReactNode,
  type TextareaHTMLAttributes,
} from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import * as Switch from '@radix-ui/react-switch';
import * as Select from '@radix-ui/react-select';
import * as Tooltip from '@radix-ui/react-tooltip';
import { animate, AnimatePresence, motion, MotionConfig, useReducedMotion } from 'motion/react';
import { AlertTriangle, Check, ChevronDown, Minus, RotateCcw, X } from 'lucide-react';
import './pecas.css';

const MOLA = [0.22, 1, 0.36, 1] as const;

// ----- raiz --------------------------------------------------------------------------------

/** Põe em volta da página: dicas, avisos e movimento que respeita o sistema. */
export function RaizDasPecas({ children }: { children: ReactNode }) {
  return (
    <MotionConfig reducedMotion="user">
      <Tooltip.Provider delayDuration={400} skipDelayDuration={250}>
        <ProvedorDeAvisos>{children}</ProvedorDeAvisos>
      </Tooltip.Provider>
    </MotionConfig>
  );
}

// ----- campo -------------------------------------------------------------------------------

interface Moldura {
  rotulo?: ReactNode;
  ajuda?: ReactNode;
  erro?: string | null;
  certo?: boolean;
  antes?: ReactNode;
  depois?: ReactNode;
  contador?: boolean;
  larga?: boolean;
}

function MolduraDoCampo({ id, rotulo, ajuda, erro, contagem, maximo, children, larga }: { id: string; rotulo?: ReactNode; ajuda?: ReactNode; erro?: string | null; contagem?: number; maximo?: number; children: ReactNode; larga?: boolean }) {
  return (
    <div className={`pc-campo ${larga ? 'larga' : ''}`}>
      {(rotulo || maximo !== undefined) && (
        <div className="pc-campo-topo">
          {rotulo && (
            <label className="pc-rotulo" htmlFor={id}>
              {rotulo}
            </label>
          )}
          {maximo !== undefined && contagem !== undefined && (
            <span className={`pc-contagem ${contagem > maximo * 0.9 ? 'perto' : ''}`} aria-live="polite">
              {contagem} de {maximo}
            </span>
          )}
        </div>
      )}
      {children}
      <AnimatePresence initial={false} mode="wait">
        {erro ? (
          <motion.p key="erro" id={`${id}-erro`} className="pc-ajuda pc-ajuda-erro" role="alert" initial={{ opacity: 0, y: -3 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.16 }}>
            {erro}
          </motion.p>
        ) : ajuda ? (
          <motion.p key="ajuda" id={`${id}-ajuda`} className="pc-ajuda" initial={false} animate={{ opacity: 1 }}>
            {ajuda}
          </motion.p>
        ) : null}
      </AnimatePresence>
    </div>
  );
}

export const Campo = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement> & Moldura>(function Campo(
  { rotulo, ajuda, erro, certo, antes, depois, contador, larga, id, className = '', maxLength, value, ...resto },
  ref,
) {
  const automatico = useId();
  const i = id ?? automatico;
  const [tremer, setTremer] = useState(0);
  const erroAntes = useRef(erro);
  useEffect(() => {
    if (erro && erro !== erroAntes.current) setTremer((t) => t + 1);
    erroAntes.current = erro;
  }, [erro]);
  return (
    <MolduraDoCampo id={i} rotulo={rotulo} ajuda={ajuda} erro={erro} larga={larga} contagem={contador ? String(value ?? '').length : undefined} maximo={contador ? maxLength : undefined}>
      <motion.div
        key={tremer}
        className={`pc-entrada ${erro ? 'com-erro' : ''} ${certo ? 'certo' : ''} ${resto.disabled ? 'desligada' : ''} ${className}`}
        animate={tremer ? { x: [0, -5, 4, -2, 0] } : undefined}
        transition={{ duration: 0.3 }}
      >
        {antes && <span className="pc-entrada-antes">{antes}</span>}
        <input ref={ref} id={i} value={value} maxLength={maxLength} aria-invalid={erro ? true : undefined} aria-describedby={erro ? `${i}-erro` : ajuda ? `${i}-ajuda` : undefined} {...resto} />
        {certo && (
          <motion.span className="pc-entrada-certo" initial={{ scale: 0.4, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} transition={{ type: 'spring', stiffness: 500, damping: 22 }} aria-hidden>
            <Check size={14} strokeWidth={2.6} />
          </motion.span>
        )}
        {depois && <span className="pc-entrada-depois">{depois}</span>}
      </motion.div>
    </MolduraDoCampo>
  );
});

export const AreaDeTexto = forwardRef<HTMLTextAreaElement, TextareaHTMLAttributes<HTMLTextAreaElement> & Moldura & { linhas?: number; /** Até quantas linhas ela cresce com o texto. */ maximo?: number }>(function AreaDeTexto(
  { rotulo, ajuda, erro, contador, larga, id, className = '', maxLength, value, linhas = 3, maximo = 14, ...resto },
  ref,
) {
  const automatico = useId();
  const i = id ?? automatico;
  const interno = useRef<HTMLTextAreaElement | null>(null);
  // cresce com o texto
  useLayoutEffect(() => {
    const el = interno.current;
    if (!el) return;
    el.style.height = 'auto';
    el.style.height = `${Math.min(el.scrollHeight + 2, maximo * 21)}px`;
  }, [value, maximo]);
  return (
    <MolduraDoCampo id={i} rotulo={rotulo} ajuda={ajuda} erro={erro} larga={larga} contagem={contador ? String(value ?? '').length : undefined} maximo={contador ? maxLength : undefined}>
      <div className={`pc-entrada pc-entrada-area ${erro ? 'com-erro' : ''} ${resto.disabled ? 'desligada' : ''} ${className}`}>
        <textarea
          ref={(el) => {
            interno.current = el;
            if (typeof ref === 'function') ref(el);
            else if (ref) ref.current = el;
          }}
          id={i}
          rows={linhas}
          value={value}
          maxLength={maxLength}
          aria-invalid={erro ? true : undefined}
          {...resto}
        />
      </div>
    </MolduraDoCampo>
  );
});

// ----- seleção -----------------------------------------------------------------------------

export interface OpcaoDaSelecao {
  valor: string;
  rotulo: string;
  nota?: string;
  desligada?: boolean;
}

/** Lista de escolha com rótulo, no lugar do select do navegador. */
export function Selecao({ rotulo, valor, opcoes, aoMudar, vazio, desligada, tamanho = 'm', id, larga }: { rotulo: string; valor: string; opcoes: OpcaoDaSelecao[]; aoMudar: (v: string) => void; vazio?: string; desligada?: boolean; tamanho?: 'p' | 'm'; id?: string; larga?: boolean }) {
  const automatico = useId();
  const i = id ?? automatico;
  return (
    <Select.Root value={valor || undefined} onValueChange={aoMudar} disabled={desligada}>
      <Select.Trigger className={`pc-selecao pc-selecao-${tamanho} ${larga ? 'larga' : ''}`} id={i} aria-label={rotulo}>
        <span className="pc-selecao-valor">
          <Select.Value placeholder={vazio ?? 'Escolher'} />
        </span>
        <Select.Icon className="pc-selecao-seta">
          <ChevronDown size={14} />
        </Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Content className="menu menu-select pc-selecao-menu" position="popper" sideOffset={6} collisionPadding={10}>
          <Select.Viewport>
            {opcoes.map((o) => (
              <Select.Item key={o.valor} value={o.valor} className="menu-item" disabled={o.desligada}>
                <span className="menu-icone">
                  <Select.ItemIndicator>
                    <Check size={14} />
                  </Select.ItemIndicator>
                </span>
                <Select.ItemText>{o.rotulo}</Select.ItemText>
                {o.nota && <span className="menu-nota">{o.nota}</span>}
              </Select.Item>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  );
}

/** Seleção com o nome escrito em cima, para formulários. */
export function CampoDeSelecao(p: Parameters<typeof Selecao>[0] & { ajuda?: ReactNode }) {
  const automatico = useId();
  const i = p.id ?? automatico;
  return (
    <div className={`pc-campo ${p.larga ? 'larga' : ''}`}>
      <div className="pc-campo-topo">
        <label className="pc-rotulo" htmlFor={i}>
          {p.rotulo}
        </label>
      </div>
      <Selecao {...p} id={i} larga />
      {p.ajuda && <p className="pc-ajuda">{p.ajuda}</p>}
    </div>
  );
}

// ----- caixa de marcar e chave -------------------------------------------------------------

export function Marcar({ marcado, aoMudar, children, desligado, indeterminado, nota, id }: { marcado: boolean; aoMudar: (v: boolean) => void; children?: ReactNode; desligado?: boolean; indeterminado?: boolean; nota?: ReactNode; id?: string }) {
  const automatico = useId();
  const i = id ?? automatico;
  const estado = indeterminado ? 'mixed' : marcado;
  return (
    <span className={`pc-marcar ${desligado ? 'desligado' : ''}`}>
      <button
        type="button"
        role="checkbox"
        id={i}
        aria-checked={estado}
        disabled={desligado}
        className={`pc-caixa ${marcado || indeterminado ? 'ligada' : ''}`}
        onClick={() => aoMudar(indeterminado ? true : !marcado)}
      >
        <AnimatePresence initial={false}>
          {indeterminado ? (
            <motion.span key="meio" className="pc-caixa-sinal" initial={{ scale: 0.3, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} exit={{ scale: 0.3, opacity: 0 }} transition={{ duration: 0.14 }}>
              <Minus size={12} strokeWidth={3} />
            </motion.span>
          ) : marcado ? (
            <motion.svg key="sim" className="pc-caixa-sinal" viewBox="0 0 16 16" width="12" height="12" aria-hidden exit={{ opacity: 0, scale: 0.6, transition: { duration: 0.1 } }}>
              <motion.path d="M3.2 8.4 6.6 11.6 12.8 4.6" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" initial={{ pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: 0.22, ease: MOLA }} />
            </motion.svg>
          ) : null}
        </AnimatePresence>
      </button>
      {children !== undefined && (
        <label htmlFor={i} className="pc-marcar-texto">
          {children}
          {nota && <span className="pc-marcar-nota">{nota}</span>}
        </label>
      )}
    </span>
  );
}

/** Só o interruptor; quem usa põe o texto ao lado e liga pelo `id`. */
export function Interruptor({ id, ligado, aoMudar, desligado }: { id?: string; ligado: boolean; aoMudar: (v: boolean) => void; desligado?: boolean }) {
  return (
    <Switch.Root id={id} className="pc-chave" checked={ligado} onCheckedChange={aoMudar} disabled={desligado}>
      <Switch.Thumb asChild>
        <motion.span className="pc-chave-bola" layout transition={{ type: 'spring', stiffness: 700, damping: 34 }} />
      </Switch.Thumb>
    </Switch.Root>
  );
}

export function Chave({ ligada, aoMudar, children, desligada, nota, id }: { ligada: boolean; aoMudar: (v: boolean) => void; children?: ReactNode; desligada?: boolean; nota?: ReactNode; id?: string }) {
  const automatico = useId();
  const i = id ?? automatico;
  return (
    <span className={`pc-chave-linha ${desligada ? 'desligado' : ''}`}>
      <Interruptor id={i} ligado={ligada} aoMudar={aoMudar} desligado={desligada} />
      {children !== undefined && (
        <label htmlFor={i} className="pc-marcar-texto">
          {children}
          {nota && <span className="pc-marcar-nota">{nota}</span>}
        </label>
      )}
    </span>
  );
}

// ----- segmento e abas ---------------------------------------------------------------------

export interface OpcaoDeSegmento<T extends string> {
  valor: T;
  rotulo: ReactNode;
  conta?: number;
}

/** Botões lado a lado em que um está escolhido; o fundo desliza até ele. */
export function Segmento<T extends string>({ rotulo, valor, opcoes, aoMudar, tamanho = 'm' }: { rotulo: string; valor: T; opcoes: OpcaoDeSegmento<T>[]; aoMudar: (v: T) => void; tamanho?: 'p' | 'm' }) {
  const grupo = useId();
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  const tecla = (e: React.KeyboardEvent, k: number) => {
    const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const n = (k + d + opcoes.length) % opcoes.length;
    aoMudar(opcoes[n].valor);
    refs.current[n]?.focus();
  };
  return (
    <div className={`pc-segmento pc-segmento-${tamanho}`} role="radiogroup" aria-label={rotulo}>
      {opcoes.map((o, k) => {
        const ativo = o.valor === valor;
        return (
          <button
            key={o.valor}
            ref={(el) => {
              refs.current[k] = el;
            }}
            type="button"
            role="radio"
            aria-checked={ativo}
            tabIndex={ativo ? 0 : -1}
            className={ativo ? 'ativo' : ''}
            onClick={() => aoMudar(o.valor)}
            onKeyDown={(e) => tecla(e, k)}
          >
            {ativo && <motion.span layoutId={`seg-${grupo}`} className="pc-segmento-fundo" transition={{ type: 'spring', stiffness: 520, damping: 40 }} />}
            <span className="pc-segmento-texto">
              {o.rotulo}
              {o.conta !== undefined && <span className="pc-segmento-conta">{o.conta}</span>}
            </span>
          </button>
        );
      })}
    </div>
  );
}

/** Abas com a linha que desliza para a aba escolhida. */
export function Abas<T extends string>({ rotulo, valor, abas, aoMudar }: { rotulo: string; valor: T; abas: OpcaoDeSegmento<T>[]; aoMudar: (v: T) => void }) {
  const grupo = useId();
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  return (
    <div className="pc-abas" role="tablist" aria-label={rotulo}>
      {abas.map((a, k) => {
        const ativa = a.valor === valor;
        return (
          <button
            key={a.valor}
            ref={(el) => {
              refs.current[k] = el;
            }}
            type="button"
            role="tab"
            aria-selected={ativa}
            tabIndex={ativa ? 0 : -1}
            className={ativa ? 'ativa' : ''}
            onClick={() => aoMudar(a.valor)}
            onKeyDown={(e) => {
              const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
              if (!d) return;
              e.preventDefault();
              const n = (k + d + abas.length) % abas.length;
              aoMudar(abas[n].valor);
              refs.current[n]?.focus();
            }}
          >
            {a.rotulo}
            {a.conta !== undefined && <span className="pc-segmento-conta">{a.conta}</span>}
            {ativa && <motion.span layoutId={`aba-${grupo}`} className="pc-abas-linha" transition={{ type: 'spring', stiffness: 520, damping: 42 }} />}
          </button>
        );
      })}
    </div>
  );
}

// ----- janela ------------------------------------------------------------------------------

// onde foi o último clique: a janela cresce a partir dali
let ultimoClique = { x: 0, y: 0 };
if (typeof window !== 'undefined') {
  window.addEventListener('pointerdown', (e) => (ultimoClique = { x: e.clientX, y: e.clientY }), { capture: true, passive: true });
}

export function Janela({ aberta, aoFechar, titulo, descricao, children, acoes, larga }: { aberta: boolean; aoFechar: () => void; titulo: ReactNode; descricao?: ReactNode; children?: ReactNode; acoes?: ReactNode; larga?: boolean }) {
  const reduzido = useReducedMotion();
  const [origem, setOrigem] = useState('50% 50%');
  const conteudo = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (!aberta) return;
    const w = window.innerWidth;
    const h = window.innerHeight;
    const largura = larga ? Math.min(640, w - 32) : Math.min(460, w - 32);
    const esquerda = (w - largura) / 2;
    const topo = h * 0.16;
    setOrigem(`${ultimoClique.x - esquerda}px ${Math.max(0, ultimoClique.y - topo)}px`);
  }, [aberta, larga]);
  return (
    <Dialog.Root open={aberta} onOpenChange={(v) => !v && aoFechar()}>
      <AnimatePresence>
        {aberta && (
          <Dialog.Portal forceMount>
            <Dialog.Overlay asChild forceMount>
              <motion.div className="pc-janela-fundo" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: 0.18 }} />
            </Dialog.Overlay>
            <Dialog.Content asChild forceMount>
              <motion.div
                ref={conteudo}
                className={`pc-janela ${larga ? 'larga' : ''}`}
                style={{ transformOrigin: origem }}
                initial={reduzido ? { opacity: 0 } : { opacity: 0, scale: 0.86, y: 6 }}
                animate={{ opacity: 1, scale: 1, y: 0 }}
                exit={reduzido ? { opacity: 0 } : { opacity: 0, scale: 0.96, transition: { duration: 0.12 } }}
                transition={{ type: 'spring', stiffness: 460, damping: 34 }}
              >
                <div className="pc-janela-topo">
                  <Dialog.Title className="pc-janela-titulo">{titulo}</Dialog.Title>
                  <Dialog.Close className="pc-janela-x" aria-label="Fechar">
                    <X size={16} />
                  </Dialog.Close>
                </div>
                {descricao ? <Dialog.Description className="pc-janela-desc">{descricao}</Dialog.Description> : <Dialog.Description className="so-leitor">{typeof titulo === 'string' ? titulo : ''}</Dialog.Description>}
                {children && <div className="pc-janela-corpo">{children}</div>}
                {acoes && <div className="pc-janela-acoes">{acoes}</div>}
              </motion.div>
            </Dialog.Content>
          </Dialog.Portal>
        )}
      </AnimatePresence>
    </Dialog.Root>
  );
}

// ----- avisos ------------------------------------------------------------------------------

export interface Aviso {
  texto: ReactNode;
  tipo?: 'certo' | 'erro' | 'neutro' | 'andamento';
  /** Mostra "Desfazer"; chamado se a pessoa clicar antes do aviso sumir. */
  desfazer?: () => void;
  /** Segundos na tela. */
  tempo?: number;
}
interface AvisoNaTela extends Aviso {
  id: number;
}

const ContextoDosAvisos = createContext<{ avisar: (a: Aviso) => number; trocar: (id: number, a: Aviso) => void; tirar: (id: number) => void } | null>(null);

function ProvedorDeAvisos({ children }: { children: ReactNode }) {
  const [lista, setLista] = useState<AvisoNaTela[]>([]);
  const proximo = useRef(1);
  const tirar = useCallback((id: number) => setLista((l) => l.filter((a) => a.id !== id)), []);
  const avisar = useCallback((a: Aviso) => {
    const id = proximo.current++;
    setLista((l) => [...l.slice(-2), { ...a, id }]);
    return id;
  }, []);
  const trocar = useCallback((id: number, a: Aviso) => setLista((l) => l.map((x) => (x.id === id ? { ...a, id } : x))), []);
  const valor = useMemo(() => ({ avisar, trocar, tirar }), [avisar, trocar, tirar]);
  return (
    <ContextoDosAvisos.Provider value={valor}>
      {children}
      <div className="pc-avisos" aria-live="polite">
        <AnimatePresence initial={false}>
          {lista.map((a) => (
            <AvisoUm key={a.id} a={a} tirar={() => tirar(a.id)} />
          ))}
        </AnimatePresence>
      </div>
    </ContextoDosAvisos.Provider>
  );
}

function AvisoUm({ a, tirar }: { a: AvisoNaTela; tirar: () => void }) {
  const tempo = a.tempo ?? (a.desfazer ? 6 : a.tipo === 'erro' ? 7 : 3.2);
  const [parado, setParado] = useState(false);
  useEffect(() => {
    if (a.tipo === 'andamento' || parado) return;
    const t = setTimeout(tirar, tempo * 1000);
    return () => clearTimeout(t);
  }, [a, tempo, parado, tirar]);
  return (
    <motion.div
      layout
      className={`pc-aviso pc-aviso-${a.tipo ?? 'neutro'}`}
      initial={{ opacity: 0, y: 16, scale: 0.96 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, y: 8, scale: 0.97, transition: { duration: 0.14 } }}
      transition={{ type: 'spring', stiffness: 520, damping: 36 }}
      onMouseEnter={() => setParado(true)}
      onMouseLeave={() => setParado(false)}
      role={a.tipo === 'erro' ? 'alert' : 'status'}
    >
      <span className="pc-aviso-sinal" aria-hidden>
        {a.tipo === 'andamento' ? <span className="giro giro-p" /> : a.tipo === 'certo' ? <SinalDeCerto /> : a.tipo === 'erro' ? <AlertTriangle size={14} /> : null}
      </span>
      <span className="pc-aviso-texto">{a.texto}</span>
      {a.desfazer && (
        <button
          type="button"
          className="pc-aviso-acao"
          onClick={() => {
            a.desfazer!();
            tirar();
          }}
        >
          <RotateCcw size={13} />
          Desfazer
        </button>
      )}
      {a.tipo !== 'andamento' && (
        <button type="button" className="pc-aviso-x" onClick={tirar} aria-label="Fechar aviso">
          <X size={13} />
        </button>
      )}
      {a.tipo !== 'andamento' && !parado && <motion.span className="pc-aviso-tempo" initial={{ scaleX: 1 }} animate={{ scaleX: 0 }} transition={{ duration: tempo, ease: 'linear' }} />}
    </motion.div>
  );
}

/** Mostra avisos: `const avisar = useAvisos(); avisar({ texto: 'Nota salva', tipo: 'certo' })`. */
export function useAvisos() {
  const c = useContext(ContextoDosAvisos);
  return useMemo(() => {
    if (!c) {
      const sem = () => 0;
      return Object.assign(sem, { trocar: () => {}, tirar: () => {} });
    }
    return Object.assign((a: Aviso) => c.avisar(a), { trocar: c.trocar, tirar: c.tirar });
  }, [c]);
}

export function SinalDeCerto({ tamanho = 14 }: { tamanho?: number }) {
  return (
    <svg viewBox="0 0 16 16" width={tamanho} height={tamanho} aria-hidden>
      <motion.path d="M3.2 8.4 6.6 11.6 12.8 4.6" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" initial={{ pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: 0.3, ease: MOLA, delay: 0.05 }} />
    </svg>
  );
}

// ----- botão que mostra o resultado ---------------------------------------------------------

/**
 * Estado de uma ação assíncrona para um botão: 'parado', 'andando', 'certo'
 * (por 1,4 s) ou 'erro'. `rodar(f)` cuida das trocas.
 */
export function useAcao() {
  const [estado, setEstado] = useState<'parado' | 'andando' | 'certo' | 'erro'>('parado');
  const [erro, setErro] = useState<string | null>(null);
  const t = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(t.current), []);
  const rodar = useCallback(async <R,>(f: () => Promise<R>): Promise<R | undefined> => {
    clearTimeout(t.current);
    setEstado('andando');
    setErro(null);
    try {
      const r = await f();
      setEstado('certo');
      t.current = setTimeout(() => setEstado('parado'), 1400);
      return r;
    } catch (e) {
      setEstado('erro');
      setErro((e as Error).message);
      t.current = setTimeout(() => setEstado('parado'), 2600);
      return undefined;
    }
  }, []);
  return { estado, erro, rodar, andando: estado === 'andando' };
}

/** Conteúdo de botão que troca para "girando" e depois para o certo. */
export function TextoDaAcao({ estado, children, certo = 'Salvo' }: { estado: ReturnType<typeof useAcao>['estado']; children: ReactNode; certo?: ReactNode }) {
  return (
    <span className="pc-acao">
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.span key={estado === 'parado' || estado === 'erro' ? 'p' : estado} className="pc-acao-dentro" initial={{ y: 10, opacity: 0 }} animate={{ y: 0, opacity: 1 }} exit={{ y: -10, opacity: 0 }} transition={{ duration: 0.18, ease: MOLA }}>
          {estado === 'andando' ? (
            <>
              <span className="giro giro-p" aria-hidden />
              {children}
            </>
          ) : estado === 'certo' ? (
            <>
              <SinalDeCerto />
              {certo}
            </>
          ) : (
            children
          )}
        </motion.span>
      </AnimatePresence>
    </span>
  );
}

// ----- números e barras --------------------------------------------------------------------

const formatar = (n: number, casas: number) => n.toLocaleString('pt-BR', { maximumFractionDigits: casas, minimumFractionDigits: 0 });

/** Um número que conta do valor anterior até o novo. */
export function Numero({ valor, casas = 0, sufixo = '' }: { valor: number; casas?: number; sufixo?: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const antes = useRef<number | null>(null);
  const reduzido = useReducedMotion();
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const de = antes.current ?? valor;
    antes.current = valor;
    if (reduzido || de === valor) {
      el.textContent = formatar(valor, casas) + sufixo;
      return;
    }
    const c = animate(de, valor, { duration: 0.6, ease: MOLA, onUpdate: (v) => (el.textContent = formatar(v, casas) + sufixo) });
    return () => c.stop();
  }, [valor, casas, sufixo, reduzido]);
  return (
    <span ref={ref} className="pc-numero">
      {formatar(valor, casas) + sufixo}
    </span>
  );
}

export interface PedacoDaBarra {
  valor: number;
  tom: 'verde' | 'erro' | 'aviso' | 'dica' | 'neutro' | 'vazio';
  rotulo?: string;
}

/** Barra de progresso, de uma cor ou em pedaços, que enche ao aparecer e ao mudar. */
export function Progresso({ valor, maximo = 1, pedacos, rotulo, tom = 'verde', fina }: { valor?: number; maximo?: number; pedacos?: PedacoDaBarra[]; rotulo: string; tom?: PedacoDaBarra['tom']; fina?: boolean }) {
  const lista = pedacos ?? [{ valor: valor ?? 0, tom }];
  const total = pedacos ? Math.max(maximo, lista.reduce((s, p) => s + p.valor, 0)) : maximo;
  let acumulado = 0;
  return (
    <span className={`pc-progresso ${fina ? 'fina' : ''}`} role="progressbar" aria-label={rotulo} aria-valuemin={0} aria-valuemax={total} aria-valuenow={pedacos ? undefined : valor} aria-valuetext={pedacos ? lista.map((p) => `${p.rotulo ?? p.tom}: ${p.valor}`).join(', ') : undefined}>
      {lista.map((p, k) => {
        const largura = total ? (p.valor / total) * 100 : 0;
        const esquerda = acumulado;
        acumulado += largura;
        return (
          <motion.i
            key={k}
            className={`pc-progresso-${p.tom}`}
            initial={{ width: 0, left: `${esquerda}%` }}
            animate={{ width: `${largura}%`, left: `${esquerda}%` }}
            transition={{ duration: 0.55, ease: MOLA, delay: k * 0.05 }}
            title={p.rotulo}
          />
        );
      })}
    </span>
  );
}

// ----- pessoa ------------------------------------------------------------------------------

// tons para as iniciais: claros no tema claro, escuros no escuro (ver pecas.css),
// sempre com o texto no mesmo tom mais forte, contraste acima de 4,5
const TONS = 8;
function tomDe(chave: string) {
  let h = 2166136261;
  for (let i = 0; i < chave.length; i++) h = Math.imul(h ^ chave.charCodeAt(i), 16777619);
  return Math.abs(h) % TONS;
}
export function iniciais(nome: string) {
  const partes = nome
    .replace(/\(.*?\)/g, '')
    .trim()
    .split(/\s+/)
    .filter((p) => p.length > 2 || /^[A-ZÀ-Ú]/.test(p));
  if (!partes.length) return '?';
  const a = partes[0][0];
  const b = partes.length > 1 ? partes[partes.length - 1][0] : (partes[0][1] ?? '');
  return (a + b).toUpperCase();
}

/** Foto da pessoa, ou as iniciais numa cor fixa por pessoa quando não há foto. */
export function Pessoa({ nome, foto, chave, tamanho = 28, anel }: { nome: string; foto?: string | null; chave?: string | number; tamanho?: number; anel?: 'verde' | 'erro' | 'aviso' }) {
  const [quebrou, setQuebrou] = useState(false);
  const mostrarFoto = foto && !quebrou;
  return (
    <span
      className={`pc-pessoa ${mostrarFoto ? 'com-foto' : `pc-tom-${tomDe(String(chave ?? nome))}`} ${anel ? `anel-${anel}` : ''}`}
      style={{ width: tamanho, height: tamanho, fontSize: Math.max(9, Math.round(tamanho * 0.38)) }}
      aria-hidden
    >
      {mostrarFoto ? <img src={foto} alt="" loading="lazy" decoding="async" onError={() => setQuebrou(true)} draggable={false} /> : iniciais(nome)}
    </span>
  );
}

// ----- vazio, carregando e erro -------------------------------------------------------------

export function Vazio({ titulo, children, acao, desenho }: { titulo: ReactNode; children?: ReactNode; acao?: ReactNode; desenho?: ReactNode }) {
  return (
    <motion.div className="pc-vazio" initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.3, ease: MOLA }}>
      {desenho && <div className="pc-vazio-desenho">{desenho}</div>}
      <strong>{titulo}</strong>
      {children && <p>{children}</p>}
      {acao && <div className="pc-vazio-acao">{acao}</div>}
    </motion.div>
  );
}

/** Linhas cinzas com brilho que passa, do tamanho do que vai chegar. */
export function Esqueleto({ linhas = 3, alto = 14, colunas }: { linhas?: number; alto?: number; colunas?: number }) {
  return (
    <div className="pc-esqueleto" aria-busy="true" aria-label="Carregando">
      {Array.from({ length: linhas }, (_, k) => (
        <div key={k} className="pc-esqueleto-linha" style={{ gridTemplateColumns: colunas ? `repeat(${colunas}, 1fr)` : undefined }}>
          {Array.from({ length: colunas ?? 1 }, (_, j) => (
            <i key={j} style={{ height: alto, width: colunas ? undefined : `${92 - ((k * 17) % 36)}%`, animationDelay: `${k * 0.08}s` }} />
          ))}
        </div>
      ))}
    </div>
  );
}

export function ErroDeCarga({ mensagem, tentar }: { mensagem: string; tentar?: () => void }) {
  return (
    <motion.div className="pc-erro-carga" role="alert" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }}>
      <AlertTriangle size={16} aria-hidden />
      <span>
        <strong>Não foi possível carregar.</strong> {mensagem}
      </span>
      {tentar && (
        <button type="button" className="bt bt-secundario bt-p" onClick={tentar}>
          <RotateCcw size={13} />
          Tentar de novo
        </button>
      )}
    </motion.div>
  );
}

/** Carregando, erro ou o conteúdo, com a troca suave entre eles. */
export function Estado({ carregando, erro, tentar, children, esqueleto }: { carregando?: boolean; erro?: string | null; tentar?: () => void; children: ReactNode; esqueleto?: ReactNode }) {
  if (erro) return <ErroDeCarga mensagem={erro} tentar={tentar} />;
  if (carregando) return <>{esqueleto ?? <Esqueleto />}</>;
  return (
    <motion.div className="pc-conteudo" initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.2 }}>
      {children}
    </motion.div>
  );
}

/** Atalho com a tecla certa do sistema: ⌘ no Mac, Ctrl nos outros. */
export const NO_MAC = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
export const TECLA_CMD = NO_MAC ? '⌘' : 'Ctrl';
