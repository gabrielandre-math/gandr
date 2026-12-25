// O painel de explicar: de lado no computador, folha de baixo no telefone. A
// cena se ajeita no espaço que sobra. Ele mostra o que a gravação já diz (a
// frase, o que mudou, os marcos) e, quando o aluno pede, a explicação da IA
// que ele conectou.
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { AnimatePresence, motion, MotionConfig } from 'motion/react';
import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp, MessageCircleQuestion, PanelRightClose, PanelRightOpen, X } from 'lucide-react';
import type { Acontecimento } from '../imersivo/acontecimentos';
import type { CenaAberta } from '../imersivo/porta';
import { linhasDe } from '../imersivo/rastro';
import { useEstado } from '../estado';
import { abrirPreferenciasDaIa, abrirUsoDoChatGpt, iaConectada, NIVEIS_IA } from '../ia';
import { NATIVO } from '../nativo';
import { TextoIa } from '../paineis/RespostaIa';
import { Conectar } from './Conectar';
import { porMarco } from './conferir';
import { DE_OUTRO_JEITO, desistir, perguntar, useEsperando, useFalas, type Fala, type Pedido } from './conversa';
import { fatosDe, textoDoPasso, textoDosMarcos, valoresNoPedaco, type Fatos } from './fatos';
import { marcoDe, marcosDe, type Marco } from './marcos';
import { perguntasDo } from './perguntas';

type Modo = 'fechado' | 'aberto' | 'recolhido';
type Aba = 'passo' | 'marcos';

const LADO_RECOLHIDO = 60;
const FOLHA_RECOLHIDA = 58;
/** Só cabe de lado quando sobra lugar para a cena e os controles dela. */
const cabeDeLado = () => innerWidth >= 1240 && innerHeight >= 520;

/** O que a cena mostra agora. Olha a cada quadro, e só avisa quando muda. */
function useCena(cena: CenaAberta) {
  const [v, setV] = useState({ evs: cena.acontecimentos(), i: cena.agora(), tocando: false });
  useEffect(() => {
    let vez = 0;
    let u = v;
    const olhar = () => {
      vez = requestAnimationFrame(olhar);
      const [evs, i, tocando] = [cena.acontecimentos(), cena.agora(), cena.tocando()];
      if (evs !== u.evs || i !== u.i || tocando !== u.tocando) setV((u = { evs, i, tocando }));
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
  const { evs, i, tocando } = useCena(cena);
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
      const escreve = alvo.tagName === 'INPUT' && (alvo as HTMLInputElement).type === 'text';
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
        if (e.key === 'Enter' && !e.isComposing) {
          e.preventDefault();
          (alvo as HTMLInputElement).form?.requestSubmit?.();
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
                <Aberto {...{ cena, evs, i, tocando, marcos, marco, linhas, aba, setAba, deLado, exercicio }} recolher={() => mudar('recolhido', '[data-abrir]')} fechar={() => mudar('fechado', 'botao')} />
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
  const abas: [Aba, string][] = [['passo', 'Este passo'], ['marcos', 'Etapas']];
  useEffect(() => {
    if (aba === 'passo') rolo.current?.scrollTo?.({ top: 0 });
  }, [aba, i]);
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
        <div role="tablist" aria-label="O que explicar" className="explicar-abas" onKeyDown={trocar}>
          {abas.map(([id, nome]) => (
            <button key={id} type="button" role="tab" id={`aba-${id}`} aria-selected={aba === id} aria-controls="explicar-conteudo" tabIndex={aba === id ? 0 : -1} onClick={() => setAba(id)}>
              {nome}
              {aba === id && <motion.i layoutId="traco-da-aba" transition={MOLA} aria-hidden />}
            </button>
          ))}
        </div>
        <button type="button" data-recolher className="explicar-acao" aria-label="Recolher (Esc)" onClick={recolher}>{deLado ? <PanelRightClose size={19} aria-hidden /> : <ChevronDown size={20} aria-hidden />}</button>
        <button type="button" className="explicar-acao" aria-label="Fechar a explicação" onClick={fechar}><X size={19} aria-hidden /></button>
      </header>
      <div className="explicar-conteudo" id="explicar-conteudo" role="tabpanel" aria-labelledby={`aba-${aba}`} ref={rolo}>
        {aba === 'passo' ? (
          <Passo key="passo" {...{ evs, i, marcos, marco, linhas, exercicio, cena, deLado }} />
        ) : (
          <Marcos key="marcos" {...{ evs, marcos, marco, linhas, exercicio, cena, deLado }} rolo={rolo} />
        )}
      </div>
    </>
  );
}

/** Os nomes do código e os valores de uma frase na letra do código. */
function ComCodigo({ texto }: { texto: string }) {
  // um nome que começa com um nome do código começa com letra minúscula
  const partes = texto.split(/((?:[\p{L}_][\p{L}\d_]*\.)*[\p{L}_][\p{L}\d_]*(?:\([^()]*\)|\[[^\]]*\])+|\[[^\]]*\]|"[^"]*"|^[\p{Ll}_][\p{L}\d_.]*)/gu);
  return <>{partes.map((t, k) => (k % 2 ? <code key={k}>{t}</code> : t))}</>;
}

function Passo({ evs, i, marcos, marco, linhas, exercicio, cena, deLado }: Pick<PropsAberto, 'evs' | 'i' | 'marcos' | 'marco' | 'linhas' | 'exercicio' | 'cena' | 'deLado'>) {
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
      <Conversa pedido={pedido} exercicio={exercicio} chamada="Explicar este passo" sugestoes={perguntasDo(evs, i)} campo="Pergunte sobre este passo" vai="O código e os valores deste passo são enviados para a IA." />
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

function Marcos({ evs, marcos, marco, linhas, exercicio, cena, rolo }: Pick<PropsAberto, 'evs' | 'marcos' | 'marco' | 'linhas' | 'exercicio' | 'cena' | 'deLado'> & { rolo: React.RefObject<HTMLDivElement | null> }) {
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
      <Conversa pedido={pedido} exercicio={exercicio} chamada="Explicar as etapas" sugestoes={['O que este programa faz?', 'Qual é a etapa mais importante?']} campo="Pergunte sobre o programa" vai="O código e os valores das etapas são enviados para a IA." naLista={textos.length ? (ultima ?? primeira)?.id : undefined} />
    </>
  );
}

// ===== a conversa ================================================================================

const duvidasDe = (f?: Fala) => (f?.conferencia ? [...f.conferencia.estranhos, ...f.conferencia.trocados.map((t) => t.disse)] : []);
const NOME_NIVEL = Object.fromEntries(NIVEIS_IA.map((n) => [n.valor, n.rotulo]));

function Conferido({ f }: { f: Fala }) {
  const c = f.conferencia!;
  const cod = (xs: string[]) => xs.map((x, k) => <span key={k}>{k ? (k === xs.length - 1 ? ' e ' : ', ') : ''}<code>{x}</code></span>);
  let diz: ReactNode;
  if (c.trocados.length) diz = <>A IA errou. A explicação diz que {c.trocados.slice(0, 2).map((t, k) => <span key={t.nome}>{k ? ' e que ' : ''}<code>{t.nome}</code> vale <code>{t.disse}</code> (na execução, vale {cod(t.vale)})</span>)}.</>;
  else if (c.estranhos.length) diz = <>A explicação cita {cod(c.estranhos.slice(0, 4))}, que não {c.estranhos.length > 1 ? 'aparecem' : 'aparece'} na execução. O texto foi escrito pela IA e pode ter erros.</>;
  else if (c.achados) diz = 'Os números e os nomes citados aparecem na execução. O resto foi escrito pela IA e pode ter erros.';
  else diz = 'Não foi possível comparar esta resposta com a execução. Ela foi escrita pela IA e pode ter erros.';
  return (
    <p className={`explicar-conferido${c.trocados.length || c.estranhos.length ? ' duvidoso' : ''}`}>
      {diz} <span className="explicar-origem">{f.origem}{f.nivel ? `, nível ${NOME_NIVEL[f.nivel]}` : ''}.</span>
    </p>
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
        {f.codigo === 'limite' && NATIVO && provedor === 'chatgpt' && <button type="button" className="explicar-botao" onClick={abrirUsoDoChatGpt}>Ver o uso da conta</button>}
      </div>
    </div>
  );
}

function Conversa({ pedido, exercicio, chamada, sugestoes, campo, vai, naLista }: {
  pedido: Pedido; exercicio: () => Record<string, unknown>; chamada: string; sugestoes: string[]; campo: string; vai: string;
  /** A resposta que já aparece dividida pelos marcos. */
  naLista?: number;
}) {
  const falas = useFalas(pedido.chave);
  const esperando = useEsperando();
  const conectada = useEstado((s) => iaConectada(s));
  const [texto, setTexto] = useState('');
  const caixa = useRef<HTMLElement>(null);
  const ultima = falas[falas.length - 1];
  const aqui = esperando === pedido.chave;
  const tem = falas.some((f) => f.estado === 'pronto');
  const pedir = (q = '') => void perguntar({ ...pedido, exercicio: exercicio() }, q);
  // a resposta que chega entra na vista, sem tirar o foco de onde está
  useEffect(() => {
    if (ultima) caixa.current?.querySelector('.explicar-fala:last-of-type')?.scrollIntoView?.({ block: 'nearest', behavior: 'smooth' });
  }, [ultima?.id, ultima?.estado]);
  return (
    <section className="explicar-conversa" ref={caixa} aria-label="Explicação da IA">
      <div aria-live="polite" aria-busy={aqui}>
        {falas.map((f) => (
          <article key={f.id} className="explicar-fala">
            {f.pergunta && <h4>{f.pergunta}</h4>}
            {f.estado === 'pensando' ? <Espera desde={f.desde} /> : f.estado === 'erro' ? <Erro f={f} deNovo={() => pedir(f.pergunta)} /> : (
              <motion.div initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}>
                {f.id === naLista ? <p className="explicar-nada">A explicação de cada etapa está na lista acima. Escolha uma etapa para ler.</p> : <div className="explicar-texto"><TextoIa texto={f.texto} duvidas={duvidasDe(f)} /></div>}
                <Conferido f={f} />
              </motion.div>
            )}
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
          <form className="explicar-campo" onSubmit={(ev) => { ev.preventDefault(); const q = texto.trim(); if (!q || esperando) return; setTexto(''); pedir(q); }}>
            <input type="text" id="campoExplicar" aria-label={campo} placeholder="Digite sua pergunta" value={texto} maxLength={400} autoComplete="off" enterKeyHint="send" onChange={(ev) => setTexto(ev.target.value)} />
            <button type="submit" className="explicar-botao" disabled={!texto.trim() || !!esperando}>Perguntar</button>
          </form>
        </>
      )}
    </section>
  );
}
