// O painel de explicar: de lado no computador, folha de baixo no telefone. A
// cena se ajeita no espaço que sobra. Ele mostra o que a gravação já diz (a
// frase, o que mudou, os marcos) e, quando o aluno pede, a explicação da IA
// que ele conectou.
import { createContext, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode, type RefObject } from 'react';
import { createPortal } from 'react-dom';
import { AnimatePresence, motion, MotionConfig } from 'motion/react';
import { ArrowUp, Check, ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Copy, MessageCircleQuestion, PanelRightClose, PanelRightOpen, Square, Volume2, VolumeX, X } from 'lucide-react';
import type { Acontecimento } from '../imersivo/acontecimentos';
import type { CenaAberta } from '../imersivo/porta';
import { linhasDe } from '../imersivo/rastro';
import { useEstado } from '../estado';
import * as c from '../controle';
import { MenuConteudo, MenuGatilho, MenuItem, MenuRaiz, MenuRotulo } from '../componentes/ui';
import { abrirPreferenciasDaIa, abrirUsoDoChatGpt, iaConectada, NIVEIS_IA, temContas } from '../ia';
import { TextoIa } from '../paineis/RespostaIa';
import { Conectar } from './Conectar';
import { porMarco } from './conferir';
import { DE_OUTRO_JEITO, desistir, perguntar, useEsperando, useFalas, type Fala, type Pedido } from './conversa';
import { AVISO_SEM_VOZ, Escolher } from './Escolher';
import { fatosDe, textoDoPasso, textoDosMarcos, valoresNoPedaco, type Fatos } from './fatos';
import { marcoDe, marcosDe, type Marco } from './marcos';
import type { Mascote } from './mascotes/motor';
import { escolhido, nomeDe, pessoaDe } from './mascotes/turma';
import { Firme } from './mascotes/frente';
import { MascoteVivo, Rosto } from './mascotes/Vivo';
import { perguntasDo } from './perguntas';
import { destravarVoz, lerEmVozAlta, pararLeitura, useLendo, vozEmPortugues } from './voz';

type Modo = 'fechado' | 'aberto' | 'recolhido';
type Aba = 'passo' | 'marcos';

const LADO_RECOLHIDO = 60;
const FOLHA_RECOLHIDA = 58;
/** Só cabe de lado quando sobra lugar para a cena e os controles dela. */
const cabeDeLado = () => innerWidth >= 1240 && innerHeight >= 520;

/** O que a cena mostra agora. Olha a cada quadro, e só avisa quando muda. */
function useCena(cena: CenaAberta) {
  const [v, setV] = useState({ evs: cena.acontecimentos(), i: cena.agora(), tocando: false, respostas: cena.respostas() });
  useEffect(() => {
    let vez = 0;
    let u = v;
    const olhar = () => {
      vez = requestAnimationFrame(olhar);
      const [evs, i, tocando, respostas] = [cena.acontecimentos(), cena.agora(), cena.tocando(), cena.respostas()];
      if (evs !== u.evs || i !== u.i || tocando !== u.tocando || respostas.total !== u.respostas.total) setV((u = { evs, i, tocando, respostas }));
    };
    olhar();
    return () => cancelAnimationFrame(vez);
  }, [cena]);
  return v;
}

/** Dá ao painel o lugar dele: a cena encolhe e desliza até o lugar novo. */
function ocupar(cena: CenaAberta, modo: Modo, deLado: boolean, parado: boolean): CSSProperties {
  const { raiz } = cena;
  const tela = raiz.querySelector<HTMLElement>('.palco-cena')!;
  const antes = raiz.getBoundingClientRect();
  const por = (lado: number, baixo: number) => {
    raiz.style.right = lado ? `${lado}px` : '';
    raiz.style.bottom = baixo ? `${baixo}px` : '';
    raiz.classList.toggle('com-painel', !!(lado || baixo));
    cena.medir();
  };
  let estilo: CSSProperties = {};
  if (modo === 'fechado') por(0, 0);
  else if (deLado) {
    const w = modo === 'aberto' ? Math.round(Math.max(372, Math.min(innerWidth * 0.28, 440))) : LADO_RECOLHIDO;
    por(w, 0);
    estilo = { left: '100%', top: 0, bottom: 0, width: w };
  } else if (modo === 'recolhido') {
    por(0, FOLHA_RECOLHIDA);
    estilo = { left: 0, right: 0, top: '100%', height: FOLHA_RECOLHIDA };
  } else {
    // aberta, a folha fica por cima dos controles, e a cena e a frase continuam à vista
    const folha = Math.round(Math.max(290, Math.min(innerHeight * 0.44, 440)));
    const cobre = () => parseFloat(getComputedStyle(raiz).getPropertyValue('--controles')) || 0;
    por(0, Math.max(0, folha - cobre()));
    const dentro = cobre();
    por(0, Math.max(0, folha - dentro));
    estilo = { left: 0, right: 0, bottom: -(folha - dentro), height: folha };
  }
  const depois = raiz.getBoundingClientRect();
  const [dx, dy] = [(antes.width - depois.width) / 2, (antes.height - depois.height) / 2];
  if (!parado && (dx || dy)) tela.animate?.([{ transform: `translate(${dx}px, ${dy}px)` }, { transform: 'none' }], { duration: 420, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' });
  return estilo;
}

export function Explicacao({ cena, entrada, exercicio }: { cena: CenaAberta; entrada: HTMLElement; exercicio: () => Record<string, unknown> }) {
  const { evs, i, tocando, respostas } = useCena(cena);
  const [modo, setModo] = useState<Modo>('fechado');
  const [aba, setAba] = useState<Aba>('passo');
  const [deLado, setDeLado] = useState(cabeDeLado);
  const [estilo, setEstilo] = useState<CSSProperties>({});
  const prova = useEstado((s) => s.iaProva || s.exercicio?.ia === 'nada');
  const reduzir = useEstado((s) => s.preferencias.reduzirAnimacoes);
  const parado = reduzir || matchMedia('(prefers-reduced-motion: reduce)').matches;
  const botao = useRef<HTMLButtonElement>(null);
  const painel = useRef<HTMLElement>(null);
  const focar = useRef('');
  // a prova pode começar com a cena aberta
  const agora: Modo = prova ? 'fechado' : modo;

  const trecho = cena.trecho();
  const marcos = useMemo(() => (evs.length && trecho ? marcosDe(evs, cena.passos(), trecho) : []), [evs]);
  const linhas = useMemo(() => (trecho ? linhasDe(trecho) : () => []), [evs]);
  const marco = marcoDe(marcos, i);

  const mudar = (m: Modo, foco = '') => {
    focar.current = foco;
    if (m === 'aberto') cena.pausar();
    setModo(m);
  };

  useLayoutEffect(() => {
    setEstilo(ocupar(cena, agora, deLado, parado));
  }, [agora, deLado]);
  useEffect(() => {
    const f = () => {
      const lado = cabeDeLado();
      setDeLado(lado);
      setEstilo(ocupar(cena, agora, lado, true));
    };
    window.addEventListener('resize', f);
    return () => window.removeEventListener('resize', f);
  }, [agora]);

  // depois de abrir, recolher ou fechar, o foco vai para onde a mão espera
  useEffect(() => {
    const q = focar.current;
    focar.current = '';
    if (q === 'botao') botao.current?.focus({ preventScroll: true });
    else if (q) painel.current?.querySelector<HTMLElement>(q)?.focus({ preventScroll: true });
  }, [agora, estilo]);

  useEffect(() => {
    if (prova) return;
    const tecla = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      const alvo = e.target as HTMLElement;
      const escreve = alvo.tagName === 'TEXTAREA' || (alvo.tagName === 'INPUT' && (alvo as HTMLInputElement).type === 'text');
      const lista = cena.raiz.querySelector('[role="menu"]:not([hidden]):not(.fechando), [role="listbox"]:not([hidden])');
      const parar = () => {
        e.preventDefault();
        e.stopImmediatePropagation();
      };
      if (e.key === 'Escape' && agora === 'aberto' && !lista) {
        parar();
        mudar('recolhido', painel.current?.contains(document.activeElement) ? '[data-abrir]' : '');
      } else if (e.key.toLowerCase() === 'e' && !escreve && !lista) {
        parar();
        if (agora === 'aberto') mudar('recolhido', painel.current?.contains(document.activeElement) ? '[data-abrir]' : '');
        else mudar('aberto', '[role="tab"][aria-selected="true"]');
      } else if (escreve && painel.current?.contains(alvo) && e.key !== 'Tab' && e.key !== 'Escape') {
        // quem escreve usa as teclas para escrever, e não para andar na cena
        e.stopPropagation();
        if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
          e.preventDefault();
          (alvo as HTMLInputElement | HTMLTextAreaElement).form?.requestSubmit?.();
        }
      }
    };
    cena.raiz.addEventListener('keydown', tecla, true);
    return () => cena.raiz.removeEventListener('keydown', tecla, true);
  }, [agora, prova]);

  if (prova) return null;
  const e = evs[i];
  return (
    <MotionConfig reducedMotion={reduzir ? 'always' : 'user'}>
      {createPortal(
        <button ref={botao} type="button" id="btExplicarCena" className="palco-texto" aria-expanded={agora === 'aberto'} aria-keyshortcuts="E" aria-label="Explicar" onClick={() => (agora === 'aberto' ? mudar('recolhido') : mudar('aberto'))}>
          <MessageCircleQuestion size={18} aria-hidden /><span>Explicar</span><kbd aria-hidden>E</kbd>
        </button>,
        entrada,
      )}
      {agora !== 'fechado' && e && (
        <aside ref={painel} className={`explicar ${deLado ? 'lado' : 'folha'} ${agora}`} style={estilo} aria-label="Explicação">
          <AnimatePresence mode="popLayout" initial>
            {agora === 'recolhido' ? (
              <Recolhido key="recolhido" deLado={deLado} marcos={marcos} marco={marco} abrir={() => mudar('aberto', '[data-recolher]')} ir={(n) => cena.irPara(marcos[n].em)} />
            ) : (
              <motion.div key="aberto" className="explicar-corpo" initial={deLado ? { opacity: 0, x: 40 } : { y: '100%' }} animate={{ opacity: 1, x: 0, y: 0 }} exit={{ opacity: 0, transition: { duration: 0.12 } }} transition={{ type: 'spring', stiffness: 420, damping: 42 }}>
                <Aberto {...{ cena, evs, i, tocando, respostas, marcos, marco, linhas, aba, setAba, deLado, exercicio }} recolher={() => mudar('recolhido', '[data-abrir]')} fechar={() => mudar('fechado', 'botao')} />
              </motion.div>
            )}
          </AnimatePresence>
        </aside>
      )}
    </MotionConfig>
  );
}

// ===== recolhido =================================================================================

function Recolhido({ deLado, marcos, marco, abrir, ir }: { deLado: boolean; marcos: Marco[]; marco: number; abrir: () => void; ir: (n: number) => void }) {
  if (!deLado)
    return (
      <motion.button type="button" data-abrir className="explicar-alca" aria-label={`Abrir a explicação${marcos[marco] ? `. Agora: ${marcos[marco].nome}` : ''}`} onClick={abrir} {...arrastar(abrir, -1)} initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0, transition: { duration: 0.1 } }}>
        <i aria-hidden />
        <span className="explicar-alca-texto">
          {marcos[marco] ? <><b>{marco + 1} de {marcos.length}</b> <ComCodigo texto={marcos[marco].nome} /></> : 'Explicação'}
        </span>
        <ChevronUp size={18} aria-hidden />
      </motion.button>
    );
  return (
    <motion.div className="explicar-trilho" initial={{ opacity: 0, x: 16 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0, transition: { duration: 0.1 } }}>
      <button type="button" data-abrir className="explicar-acao" aria-label="Abrir a explicação" onClick={abrir}><PanelRightOpen size={20} aria-hidden /></button>
      <ol aria-label="Etapas do algoritmo">
        {marcos.map((m, n) => (
          <li key={n}>
            <button type="button" aria-current={n === marco ? 'step' : undefined} aria-label={`${n + 1}. ${m.nome}`} onClick={() => ir(n)}>
              {n === marco && <motion.i layoutId="bola-do-trilho" transition={MOLA} aria-hidden />}
              <span aria-hidden>{n + 1}</span>
              <em aria-hidden><ComCodigo texto={m.nome} /></em>
            </button>
          </li>
        ))}
      </ol>
    </motion.div>
  );
}

const MOLA = { type: 'spring', stiffness: 460, damping: 38 } as const;

/** Arrastar a alça da folha para cima abre, e para baixo recolhe. O toque simples continua sendo do botão. */
const arrastar = (fazer: () => void, sentido: 1 | -1) => {
  let de = 0;
  return {
    onPointerDown: (e: React.PointerEvent) => {
      de = e.clientY;
      e.currentTarget.setPointerCapture?.(e.pointerId);
    },
    onPointerUp: (e: React.PointerEvent) => {
      if ((e.clientY - de) * sentido > 28) fazer();
    },
  };
};

// ===== aberto ====================================================================================

interface PropsAberto {
  cena: CenaAberta;
  evs: Acontecimento[];
  i: number;
  tocando: boolean;
  respostas: { certas: number; total: number };
  marcos: Marco[];
  marco: number;
  linhas: (arquivo?: string) => string[];
  aba: Aba;
  setAba: (a: Aba) => void;
  deLado: boolean;
  exercicio: () => Record<string, unknown>;
  recolher: () => void;
  fechar: () => void;
}

function Aberto(p: PropsAberto) {
  const { cena, evs, i, marcos, marco, linhas, aba, setAba, deLado, exercicio, recolher, fechar } = p;
  const rolo = useRef<HTMLDivElement>(null);
  const corpo = useRef<HTMLDivElement>(null);
  const [pe, setPe] = useState<HTMLElement | null>(null);
  const conectada = useEstado((s) => iaConectada(s));
  const jaEscolheu = useEstado((s) => !!escolhido(s.preferencias));
  const [trocando, setTrocando] = useState(false);
  const m = useRef<Mascote | null>(null);
  const [digitando, setDigitando] = useState(false);
  const [aviso, setAviso] = useState('');
  const [titulo, setTitulo] = useState('');
  const palco = useMemo((): Palco => ({ m, digitar: setDigitando, avisar: setAviso }), []);
  const escolhendo = conectada && (trocando || !jaEscolheu);
  const abas: [Aba, string][] = [['passo', 'Este passo'], ['marcos', 'Etapas']];
  useEffect(() => {
    if (aba === 'passo') rolo.current?.scrollTo?.({ top: 0 });
  }, [aba, i]);
  useEffect(() => pararLeitura, [aba, aba === 'passo' ? i : marco]);
  const escolheu = () => {
    setTrocando(false);
    requestAnimationFrame(() => corpo.current?.querySelector<HTMLElement>('#btPedirExplicacao, #campoExplicar')?.focus({ preventScroll: true }));
  };
  const trocar = (e: React.KeyboardEvent) => {
    if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
    // as setas aqui trocam de aba, e não de passo
    e.stopPropagation();
    e.preventDefault();
    const outra = aba === 'passo' ? 'marcos' : 'passo';
    setAba(outra);
    (e.currentTarget.querySelector(`#aba-${outra}`) as HTMLElement | null)?.focus();
  };
  return (
    <>
      {!deLado && <button type="button" className="explicar-puxador" aria-label="Recolher a explicação" onClick={recolher} {...arrastar(recolher, 1)}><i aria-hidden /></button>}
      <header className="explicar-cabeca">
        {escolhendo ? <h2 className="explicar-titulo" id="explicar-titulo">{deLado ? 'Seu mascote' : titulo}</h2> : <div role="tablist" aria-label="O que explicar" className="explicar-abas" onKeyDown={trocar}>
          {abas.map(([id, nome]) => (
            <button key={id} type="button" role="tab" id={`aba-${id}`} aria-selected={aba === id} aria-controls="explicar-conteudo" tabIndex={aba === id ? 0 : -1} onClick={() => setAba(id)}>
              {nome}
              {aba === id && <motion.i layoutId="traco-da-aba" transition={MOLA} aria-hidden />}
            </button>
          ))}
        </div>}
        <button type="button" data-recolher className="explicar-acao" aria-label="Recolher (Esc)" onClick={recolher}>{deLado ? <PanelRightClose size={19} aria-hidden /> : <ChevronDown size={20} aria-hidden />}</button>
        <button type="button" className="explicar-acao" aria-label="Fechar a explicação" onClick={fechar}><X size={19} aria-hidden /></button>
      </header>
      {escolhendo ? <Escolher deLado={deLado} dizer={setTitulo} fim={escolheu} voltar={jaEscolheu ? escolheu : undefined} /> : (
        <NoPalco.Provider value={palco}>
        <div className="explicar-corpo-dentro" ref={corpo}>
          <div className="explicar-conteudo" id="explicar-conteudo" role="tabpanel" aria-labelledby={`aba-${aba}`} ref={rolo}>
            {aba === 'passo' ? (
              <Passo key="passo" {...{ evs, i, marcos, marco, linhas, exercicio, cena, deLado, rolo, pe }} />
            ) : (
              <Marcos key="marcos" {...{ evs, marcos, marco, linhas, exercicio, cena, deLado, rolo, pe }} />
            )}
          </div>
          {conectada && <Pe {...{ cena, evs, i, deLado, m, digitando, aviso, respostas: p.respostas }} avisar={setAviso} trocar={() => { pararLeitura(); setTrocando(true); }} lugar={setPe} />}
        </div>
        </NoPalco.Provider>
      )}
    </>
  );
}

/** Os nomes do código e os valores de uma frase na letra do código. */
function ComCodigo({ texto }: { texto: string }) {
  // um nome que começa com um nome do código começa com letra minúscula
  const partes = texto.split(/((?:[\p{L}_][\p{L}\d_]*\.)*[\p{L}_][\p{L}\d_]*(?:\([^()]*\)|\[[^\]]*\])+|\[[^\]]*\]|"[^"]*"|^[\p{Ll}_][\p{L}\d_.]*)/gu);
  return <>{partes.map((t, k) => (k % 2 ? <code key={k}>{t}</code> : t))}</>;
}

/** O que a conversa precisa do painel: onde rolar e onde pôr o campo. */
interface Lugares { rolo: RefObject<HTMLDivElement | null>; pe: HTMLElement | null }

function Passo({ evs, i, marcos, marco, linhas, exercicio, cena, deLado, rolo, pe }: Pick<PropsAberto, 'evs' | 'i' | 'marcos' | 'marco' | 'linhas' | 'exercicio' | 'cena' | 'deLado'> & Lugares) {
  const e = evs[i];
  const f = useMemo(() => fatosDe(e, linhas, Object.keys(cena.trecho()?.arquivos ?? {}).length > 1), [e, linhas]);
  // o texto dos fatos só é escrito com a cena parada nele
  const pedido = useMemo((): Pedido => {
    const fatos = textoDoPasso(evs, i, marcos, marco, linhas);
    return { tipo: 'passo', chave: `passo\n${fatos}`, fatos, codigo: linhas(e.arquivo).join('\n'), arquivo: e.arquivo ?? '', exercicio: {}, valores: valoresNoPedaco(evs, Math.max(0, i - 1), Math.min(evs.length - 1, i + 1)) };
  }, [evs, i, marcos, marco, linhas]);
  return (
    <>
      <div className="explicar-onde">
        <p>
          {f.linha ? <>Linha {f.linha}{f.arquivo ? ` de ${f.arquivo}` : ''}{f.dentroDe && <>, em <code>{f.dentroDe}</code></>}</> : 'Fim do programa'}
          <span>Passo {i + 1} de {evs.length}</span>
        </p>
        {!deLado && (
          <div className="explicar-passos">
            <button type="button" className="explicar-acao" aria-label="Passo anterior" disabled={i === 0} onClick={() => cena.andar(-1)}><ChevronLeft size={20} aria-hidden /></button>
            <button type="button" className="explicar-acao" aria-label="Próximo passo" disabled={i === evs.length - 1 && !!cena.trecho()?.acaba} onClick={() => cena.andar(1)}><ChevronRight size={20} aria-hidden /></button>
          </div>
        )}
      </div>
      {f.codigo && <pre className="explicar-linha"><code>{f.codigo}</code></pre>}
      <p className="explicar-frase">{f.frase}</p>
      <Mudou f={f} pergunta={e.tipo === 'compara' || e.tipo === 'decide'} />
      <Conversa {...{ rolo, pe }} pedido={pedido} exercicio={exercicio} chamada="Explicar este passo" sugestoes={perguntasDo(evs, i)} campo="Pergunte sobre este passo" vai="O código e os valores deste passo são enviados para a IA." />
    </>
  );
}

function Mudou({ f, pergunta }: { f: Fatos; pergunta: boolean }) {
  if (!f.mudou.length) return pergunta ? <p className="explicar-nada">Nenhum valor mudou neste passo.</p> : null;
  return (
    <table className="explicar-mudou">
      <caption>O que mudou</caption>
      <thead><tr><th><span className="so-para-leitor">Nome</span></th><th>Antes</th><th>Depois</th></tr></thead>
      <tbody>
        {f.mudou.slice(0, 6).map((m) => (
          <tr key={m.nome}>
            <th scope="row">{m.nome}</th>
            <td>{m.antes ?? <span className="explicar-vazio">não existia</span>}</td>
            <td>{m.depois}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function Marcos({ evs, marcos, marco, linhas, exercicio, cena, rolo, pe }: Pick<PropsAberto, 'evs' | 'marcos' | 'marco' | 'linhas' | 'exercicio' | 'cena' | 'deLado'> & Lugares) {
  const lista = useRef<HTMLOListElement>(null);
  const comprido = !(cena.trecho()?.comeca && cena.trecho()?.acaba);
  const pedido = useMemo((): Pedido => {
    const fatos = textoDosMarcos(evs, marcos, linhas);
    const arquivo = evs[0]?.arquivo;
    return { tipo: 'marcos', chave: `marcos\n${fatos}`, fatos, codigo: linhas(arquivo).join('\n'), arquivo: arquivo ?? '', exercicio: {}, valores: valoresNoPedaco(evs, 0, evs.length - 1) };
  }, [evs, marcos, linhas]);
  const falas = useFalas(pedido.chave);
  const primeira = falas.find((f) => f.estado === 'pronto' && !f.pergunta);
  const ultima = [...falas].reverse().find((f) => f.estado === 'pronto' && (!f.pergunta || f.pergunta === DE_OUTRO_JEITO));
  const textos = useMemo(() => (ultima ? porMarco(ultima.texto, marcos.length) : []), [ultima, marcos]);
  // o marco de agora fica à vista enquanto a cena toca
  useEffect(() => {
    const [r, li] = [rolo.current, lista.current?.children[marco] as HTMLElement | undefined];
    if (!r || !li) return;
    const [a, b] = [r.getBoundingClientRect(), li.getBoundingClientRect()];
    if (b.top < a.top + 8 || b.bottom > a.bottom - 8) r.scrollBy?.({ top: b.top - a.top - a.height / 3, behavior: 'smooth' });
  }, [marco]);
  if (!marcos.length) return <p className="explicar-nada">O programa ainda não tem passos suficientes para ser dividido em etapas.</p>;
  return (
    <>
      {comprido && <p className="explicar-nada">O programa é longo. Estas são as etapas do trecho que está na tela.</p>}
      <ol className="explicar-marcos" ref={lista}>
        {marcos.map((m, n) => {
          const aqui = n === marco;
          return (
            <li key={n} className={aqui ? 'aqui' : n < marco ? 'foi' : ''}>
              <span className="explicar-ponto" aria-hidden>{aqui && <motion.i layoutId="bola-do-marco" transition={MOLA} />}</span>
              <button type="button" aria-current={aqui ? 'step' : undefined} onClick={() => cena.irPara(m.em)}>
                <ComCodigo texto={m.nome} />
              </button>
              <AnimatePresence initial={false}>
                {aqui && (
                  <motion.div className="explicar-do-marco" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.22, ease: [0.22, 1, 0.36, 1] }}>
                    {textos[n] ? <div className="explicar-texto"><TextoIa texto={textos[n]} duvidas={duvidasDe(ultima)} /></div> : <p>{evs[m.em].frase.join('').trim()}</p>}
                  </motion.div>
                )}
              </AnimatePresence>
            </li>
          );
        })}
      </ol>
      <Conversa {...{ rolo, pe }} pedido={pedido} exercicio={exercicio} chamada="Explicar as etapas" sugestoes={['O que este programa faz?', 'Qual é a etapa mais importante?']} campo="Pergunte sobre o programa" vai="O código e os valores das etapas são enviados para a IA." naLista={textos.length ? (ultima ?? primeira)?.id : undefined} />
    </>
  );
}

// ===== a conversa ================================================================================

const duvidasDe = (f?: Fala) => (f?.conferencia ? [...f.conferencia.estranhos, ...f.conferencia.trocados.map((t) => t.disse)] : []);
const NOME_NIVEL = Object.fromEntries(NIVEIS_IA.map((n) => [n.valor, n.rotulo]));
const errada = (f: Fala) => !!f.conferencia && (f.conferencia.trocados.length > 0 || f.conferencia.estranhos.length > 0);

/** O mascote do pé do painel, para quem conversa mandar nele. */
interface Palco { m: RefObject<Mascote | null>; digitar: (v: boolean) => void; avisar: (t: string) => void }
const NoPalco = createContext<Palco>({ m: { current: null }, digitar: () => {}, avisar: () => {} });

/** O que foi comparado com a execução. Fica recolhido, menos quando há algo errado para o aluno ver. */
function Conferido({ f, aberto, id }: { f: Fala; aberto: boolean; id: string }) {
  const k = f.conferencia!;
  const cod = (xs: string[]) => xs.map((x, n) => <span key={n}>{n ? (n === xs.length - 1 ? ' e ' : ', ') : ''}<code>{x}</code></span>);
  let diz: ReactNode;
  if (k.trocados.length) diz = <>A IA errou. A explicação diz que {k.trocados.slice(0, 2).map((t, n) => <span key={t.nome}>{n ? ' e que ' : ''}<code>{t.nome}</code> vale <code>{t.disse}</code> (na execução, vale {cod(t.vale)})</span>)}.</>;
  else if (k.estranhos.length) diz = <>A explicação cita {cod(k.estranhos.slice(0, 4))}, que não {k.estranhos.length > 1 ? 'aparecem' : 'aparece'} na execução. O texto foi escrito pela IA e pode ter erros.</>;
  else if (k.achados) diz = 'Os números e os nomes citados aparecem na execução. O resto foi escrito pela IA e pode ter erros.';
  else diz = 'Não foi possível comparar esta resposta com a execução. Ela foi escrita pela IA e pode ter erros.';
  return (
    <div className="explicar-dobra" data-aberta={aberto || undefined} id={id}>
      <p className={`explicar-conferido${errada(f) ? ' duvidoso' : ''}`}>
        {diz} <span className="explicar-origem">{f.origem}{f.nivel ? `, nível ${NOME_NIVEL[f.nivel]}` : ''}.</span>
      </p>
    </div>
  );
}

function Espera({ desde }: { desde: number }) {
  const [s, setS] = useState(0);
  useEffect(() => {
    const t = setInterval(() => setS(Math.floor((Date.now() - desde) / 1000)), 500);
    return () => clearInterval(t);
  }, [desde]);
  return (
    <div className="explicar-espera">
      <span className="explicar-pontos" aria-hidden><i /><i /><i /></span>
      <p>{s < 20 ? 'Esperando a resposta' : 'Esperando a resposta. Alguns modelos demoram mais'}<span aria-hidden>{s >= 3 ? `, ${s} s` : ''}</span></p>
      <button type="button" className="explicar-solto" onClick={desistir}>Cancelar</button>
    </div>
  );
}

function Erro({ f, deNovo }: { f: Fala; deNovo: () => void }) {
  const provedor = useEstado((s) => s.preferencias.iaProvedor);
  const titulo = f.codigo === 'limite' ? 'Limite de uso da conta atingido' : f.codigo === 'sem_internet' || f.codigo === 'desconectado' ? 'A pergunta não foi enviada' : f.codigo === 'demorou' ? 'A resposta demorou demais' : 'A IA não respondeu';
  const ajustes = /^(sem_chave|chave_recusada|entrar_de_novo|sem_plano|modelo_ausente|sem_modelo|sem_provedor|sem_endereco|endereco_invalido|cofre)$/.test(f.codigo ?? '');
  return (
    <div className="explicar-falha" role="alert">
      <h4>{titulo}</h4>
      <p>{f.texto}</p>
      <div className="explicar-fila">
        {ajustes ? <button type="button" className="explicar-botao forte" onClick={abrirPreferenciasDaIa}>Abrir Preferências</button> : <button type="button" className="explicar-botao" onClick={deNovo}>Tentar de novo</button>}
        {f.codigo === 'limite' && temContas() && provedor === 'chatgpt' && <button type="button" className="explicar-botao" onClick={abrirUsoDoChatGpt}>Ver o uso da conta</button>}
      </div>
    </div>
  );
}

/** O que dá para fazer com uma resposta: ouvir, copiar e ver o que foi conferido. */
function Acoes({ f, ouvir, aberto, abrir, dobra }: { f: Fala; ouvir: () => void; aberto: boolean; abrir: () => void; dobra: string }) {
  const lendo = useLendo() === f.id;
  const [copiado, setCopiado] = useState(false);
  useEffect(() => {
    if (!copiado) return;
    const t = setTimeout(() => setCopiado(false), 1800);
    return () => clearTimeout(t);
  }, [copiado]);
  const Nome = copiado ? Check : Copy;
  return (
    <div className="explicar-acoes">
      <button type="button" data-ouvir aria-pressed={lendo} onClick={() => (lendo ? pararLeitura() : ouvir())}>
        {lendo ? <><Square size={14} fill="currentColor" aria-hidden />Parar</> : <><Volume2 size={17} aria-hidden />Ouvir</>}
      </button>
      <button type="button" data-copiar aria-label="Copiar a explicação" onClick={() => void navigator.clipboard?.writeText(f.texto).then(() => setCopiado(true), () => {})}>
        <Nome size={16} aria-hidden /><span role="status">{copiado ? 'Copiado' : ''}</span>
      </button>
      <button type="button" data-conferido className={errada(f) ? 'duvidoso' : ''} aria-expanded={aberto} aria-controls={dobra} onClick={abrir}>
        {errada(f) ? 'Tem algo errado' : f.conferencia?.achados ? 'Valores conferidos' : 'Escrito pela IA'}<ChevronDown size={15} aria-hidden />
      </button>
    </div>
  );
}

function Resposta({ f, naLista, ler }: { f: Fala; naLista: boolean; ler: (f: Fala) => void }) {
  const [aberto, setAberto] = useState(() => errada(f));
  return (
    <motion.div className="explicar-resposta" initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.32, ease: [0.22, 1, 0.36, 1] }}>
      {naLista ? <p className="explicar-nada">A explicação de cada etapa está na lista acima. Escolha uma etapa para ler.</p> : <div className="explicar-texto"><TextoIa texto={f.texto} duvidas={duvidasDe(f)} /></div>}
      <Acoes f={f} ouvir={() => ler(f)} aberto={aberto} abrir={() => setAberto(!aberto)} dobra={`dobra-${f.id}`} />
      <Conferido f={f} aberto={aberto} id={`dobra-${f.id}`} />
    </motion.div>
  );
}

function Conversa({ pedido, exercicio, chamada, sugestoes, campo, vai, naLista, rolo, pe }: {
  pedido: Pedido; exercicio: () => Record<string, unknown>; chamada: string; sugestoes: string[]; campo: string; vai: string;
  /** A resposta que já aparece dividida pelos marcos. */
  naLista?: number;
  rolo: RefObject<HTMLDivElement | null>;
  /** Onde fica o campo da pergunta, no pé do painel. */
  pe: HTMLElement | null;
}) {
  const falas = useFalas(pedido.chave);
  const esperando = useEsperando();
  const conectada = useEstado((s) => iaConectada(s));
  const pref = useEstado((s) => s.preferencias);
  const [texto, setTexto] = useState('');
  const caixa = useRef<HTMLElement>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  const palco = useContext(NoPalco);
  const ultima = falas[falas.length - 1];
  const aqui = esperando === pedido.chave;
  const tem = falas.some((f) => f.estado === 'pronto');
  const quem = escolhido(pref) || 'broto';
  const pedir = (q = '') => {
    pararLeitura();
    if (pref.lerExplicacao) destravarVoz();
    palco.avisar('');
    void perguntar({ ...pedido, exercicio: exercicio() }, q, { quem, jeito: pessoaDe(quem).jeito });
  };
  const ler = async (f: Fala) => {
    const el = f.id === naLista ? rolo.current?.querySelector<HTMLElement>('.explicar-do-marco .explicar-texto') : caixa.current?.querySelector<HTMLElement>(`[data-fala="${f.id}"] .explicar-texto`);
    if (!el) return;
    palco.avisar('');
    const r = await lerEmVozAlta(f.id, el, { jeito: pessoaDe(f.quem).jeito, mascote: palco.m.current, rolo: rolo.current });
    if (r === 'sem_voz') palco.avisar(AVISO_SEM_VOZ);
    else if (r === 'falhou') palco.avisar('A voz deste aparelho não respondeu. Tente de novo.');
    else if (r) palco.m.current?.gesto('aceno');
  };
  // a resposta que chega entra na vista, sem tirar o foco de onde está
  const antes = useRef('');
  useEffect(() => {
    if (ultima) caixa.current?.querySelector('.explicar-fala:last-of-type')?.scrollIntoView?.({ block: ultima.estado === 'pronto' ? 'start' : 'nearest', behavior: 'smooth' });
    const chegou = !!ultima && antes.current === `${ultima.id} pensando` && ultima.estado !== 'pensando';
    antes.current = ultima ? `${ultima.id} ${ultima.estado}` : '';
    if (!chegou || !ultima) return;
    const m = palco.m.current;
    if (ultima.estado === 'erro') { m?.gesto('surpreso'); return; }
    m?.gesto(errada(ultima) ? 'confuso' : 'ideia');
    if (pref.lerExplicacao) void ler(ultima);
  }, [ultima?.id, ultima?.estado]);
  // a caixa cresce com a pergunta
  useLayoutEffect(() => {
    const a = area.current;
    if (!a) return;
    a.style.height = 'auto';
    a.style.height = `${Math.min(a.scrollHeight, 132)}px`;
  }, [texto, pe]);
  const escrever = (v: string) => {
    setTexto(v);
    palco.digitar(!!v.trim());
    palco.m.current?.toque();
    if (area.current) palco.m.current?.olharPara(area.current.getBoundingClientRect());
  };
  return (
    <section className="explicar-conversa" ref={caixa} aria-label="Explicação da IA">
      <div aria-live="polite" aria-busy={aqui}>
        {falas.map((f) => (
          <article key={f.id} className="explicar-fala" data-fala={f.id}>
            <h4 className="explicar-pergunta">{f.pergunta || chamada}</h4>
            <div className="explicar-dele">
              <Rosto quem={f.quem} expressao={f.estado === 'pensando' ? 'pensando' : f.estado === 'erro' ? 'preocupado' : errada(f) ? 'confuso' : 'parado'} />
              <div>
                <strong className="explicar-nome">{nomeDe(f.quem, pref)}</strong>
                {f.estado === 'pensando' ? <Espera desde={f.desde} /> : f.estado === 'erro' ? <Erro f={f} deNovo={() => pedir(f.pergunta)} /> : <Resposta f={f} naLista={f.id === naLista} ler={ler} />}
              </div>
            </div>
          </article>
        ))}
      </div>
      {!conectada ? (
        <Conectar />
      ) : (
        <>
          {!falas.length && (
            <div className="explicar-pedir">
              <button type="button" id="btPedirExplicacao" className="explicar-botao forte grande" disabled={!!esperando} onClick={() => pedir()}>{chamada}</button>
              <p className="explicar-miudo">{esperando ? <>Espere a resposta da pergunta anterior. <button type="button" className="explicar-solto" onClick={desistir}>Cancelar pergunta anterior</button></> : vai}</p>
            </div>
          )}
          {tem && !aqui && (
            <div className="explicar-sugestoes">
              {[DE_OUTRO_JEITO, ...sugestoes].map((q) => <button key={q} type="button" className="explicar-botao" disabled={!!esperando} onClick={() => pedir(q)}>{q}</button>)}
            </div>
          )}
          {pe && createPortal(
            <form className="explicar-campo" onSubmit={(ev) => { ev.preventDefault(); const q = texto.trim(); if (!q || esperando) return; setTexto(''); palco.digitar(false); pedir(q); }}>
              <textarea ref={area} id="campoExplicar" rows={1} aria-label={campo} placeholder="Faça uma pergunta" value={texto} maxLength={400} autoComplete="off" enterKeyHint="send" onChange={(ev) => escrever(ev.target.value)} onBlur={() => palco.m.current?.olhar()} />
              <button type="submit" className="explicar-enviar" aria-label="Enviar a pergunta" disabled={!texto.trim() || !!esperando}><ArrowUp size={19} aria-hidden /></button>
            </form>, pe)}
        </>
      )}
    </section>
  );
}

// ===== o pé do painel: o mascote, a voz, o nível e o campo =======================================

function Pe({ cena, evs, i, deLado, respostas, trocar, lugar, m, digitando, aviso, avisar }: Pick<PropsAberto, 'cena' | 'evs' | 'i' | 'deLado' | 'respostas'> & {
  trocar: () => void; lugar: (el: HTMLElement | null) => void; m: RefObject<Mascote | null>; digitando: boolean; aviso: string; avisar: (t: string) => void;
}) {
  const pref = useEstado((s) => s.preferencias);
  const quem = escolhido(pref) || 'broto';
  const nome = nomeDe(quem, pref);
  const esperando = !!useEsperando(), lendo = useLendo() !== null;
  const tipo = evs[i]?.tipo;
  const comErro = tipo === 'erro' || (tipo === 'fim' && evs.some((e) => e.tipo === 'erro'));
  useEffect(() => void m.current?.humor(lendo ? 'falando' : esperando ? 'pensando' : digitando ? 'ouvindo' : comErro ? 'preocupado' : 'parado'), [lendo, esperando, digitando, comErro, quem]);
  useEffect(() => void m.current?.gesto('cumprimenta'), []);
  // a cena andou: olha para ela um instante; no fim do programa, comemora
  const visto = useRef(i);
  useEffect(() => {
    if (visto.current === i) return;
    visto.current = i;
    const mm = m.current;
    if (!mm || lendo) return;
    if (comErro) mm.gesto('surpreso');
    else if (tipo === 'fim' && evs[i].frase[0].startsWith('Fim do programa')) mm.gesto('comemora');
    mm.olharPara(cena.raiz.querySelector('.palco-cena')!.getBoundingClientRect());
    const t = setTimeout(() => mm.olhar(), 1100);
    return () => clearTimeout(t);
  }, [i]);
  // a pergunta da cena: acertou ou errou
  const feitas = useRef(respostas);
  useEffect(() => {
    const a = feitas.current;
    feitas.current = respostas;
    if (respostas.total > a.total) m.current?.gesto(respostas.certas > a.certas ? 'orgulhoso' : 'confuso');
  }, [respostas.total, respostas.certas]);
  const Alto = pref.lerExplicacao ? Volume2 : VolumeX;
  const ligarVoz = async () => {
    const liga = !pref.lerExplicacao;
    avisar('');
    if (!liga) pararLeitura();
    c.mudarPreferencias({ lerExplicacao: liga });
    if (!liga) return;
    destravarVoz();
    m.current?.gesto('aceno');
    if (!(await vozEmPortugues())) { c.mudarPreferencias({ lerExplicacao: false }); avisar(AVISO_SEM_VOZ); }
  };
  return (
    <footer className="explicar-pe">
      <AnimatePresence initial={false}>
        {aviso && (
          <motion.div className="explicar-aviso" role="status" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.2 }}>
            <p>{aviso}</p>
            <button type="button" className="explicar-acao" aria-label="Fechar o aviso" onClick={() => avisar('')}><X size={17} aria-hidden /></button>
          </motion.div>
        )}
      </AnimatePresence>
      <div className="explicar-mascote">
        <button type="button" className="explicar-bicho" id="btTrocarMascote" aria-label={`Trocar o mascote ou o nome. Agora é ${nome}.`} onClick={trocar}
          onPointerEnter={(e) => { if (e.pointerType === 'mouse') m.current?.gesto('cumprimenta'); }}>
          <Firme />
          <MascoteVivo quem={quem} alca={m} seguir cochila sombra={deLado} folga={deLado ? 1.26 : 1.08} />
          {deLado && <span><b>{nome}</b><ChevronDown size={15} aria-hidden /></span>}
        </button>
        <div className="explicar-ajustes">
          {deLado && (
            <MenuRaiz>
              <MenuGatilho asChild><button type="button" className="explicar-ajuste do-nivel" aria-label={`Nível de ajuda: ${NOME_NIVEL[pref.iaNivel]}`}>{NOME_NIVEL[pref.iaNivel]}<ChevronDown size={14} aria-hidden /></button></MenuGatilho>
              <MenuConteudo alinhar="end" largo>
                <MenuRotulo>Nível de ajuda</MenuRotulo>
                {NIVEIS_IA.map((n) => <MenuItem key={n.valor} icone={n.valor === pref.iaNivel ? <Check size={14} /> : undefined} aoEscolher={() => c.mudarPreferencias({ iaNivel: n.valor })}>{n.rotulo}</MenuItem>)}
              </MenuConteudo>
            </MenuRaiz>
          )}
          <button type="button" id="btLerSempre" className="explicar-ajuste" aria-pressed={pref.lerExplicacao} aria-label="Ler as respostas em voz alta" onClick={() => void ligarVoz()}><Alto size={17} aria-hidden />{deLado && 'Ler em voz alta'}</button>
        </div>
      </div>
      <div className="explicar-lugar-do-campo" ref={lugar} />
    </footer>
  );
}
