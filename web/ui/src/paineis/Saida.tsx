import { MascoteAqui } from '../explicar/mascotes/Aqui';
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { ChevronDown, ChevronUp, Download, Eraser, Search, Send, Terminal, X } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { baixar, teclaCtrl } from '../util';
import { semTeclado } from '../telefone';
import { NATIVO, salvarPartes } from '../nativo';
import { geometria, LINHAS_DA_FIGURA, type BufferSaida } from '../terminal';
import { Botao, BotaoIcone } from '../componentes/ui';
import { CaixaErro, ComCodigo, Figura, LinkLinha, Vazio } from './comum';

function PerguntaLeia() {
  const [valor, setValor] = useState('');
  const campo = useRef<HTMLInputElement>(null);
  useEffect(() => {
    campo.current?.focus();
    campo.current?.scrollIntoView({ block: 'nearest' });
  }, []);
  const enviar = () => {
    const v = valor;
    setValor('');
    c.responderAoPrograma(v);
  };
  return (
    <motion.form
      id="formLeia"
      className="form-leia"
      initial={{ opacity: 0, y: 10, height: 0 }}
      animate={{ opacity: 1, y: 0, height: 'auto' }}
      exit={{ opacity: 0, y: 6, height: 0 }}
      transition={{ type: 'spring', stiffness: 420, damping: 34 }}
      onSubmit={(e) => {
        e.preventDefault();
        enviar();
      }}
    >
      <label htmlFor="campoLeia">
        <span className="pulso" aria-hidden />
        O programa está esperando uma linha:
      </label>
      <div className="linha-leia">
        <span className="prompt-leia" aria-hidden>›</span>
        <input
          id="campoLeia"
          ref={campo}
          autoComplete="off"
          autoCapitalize="off"
          enterKeyHint="send"
          spellCheck={false}
          value={valor}
          onChange={(e) => setValor(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'd' && e.ctrlKey) {
              e.preventDefault();
              c.responderAoPrograma(null);
            }
          }}
        />
        <Botao type="submit" variante="primario" tamanho="p" icone={<Send size={13} />}>Enviar</Botao>
        <Botao tamanho="p" variante="fantasma" id="btFimEntrada" onClick={() => c.responderAoPrograma(null)} title="Ctrl+D">Encerrar entrada</Botao>
      </div>
    </motion.form>
  );
}

// ----- terminal virtualizado -----------------------------------------------------------------
//
// A saída fica inteira em c.saidaDoPrograma (texto em blocos e um índice de
// linhas); aqui só as linhas que cabem na tela viram elementos. Uma janela
// "grudada" no topo da rolagem mostra essas linhas, e um espaço vazio do
// tamanho da saída inteira dá a barra de rolagem. Acima de alguns milhões de
// pixels (o limite do navegador) a barra fica proporcional e a roda do mouse
// e o teclado andam linha a linha.

const MARGEM_TOPO = 10;
const MARGEM_BAIXO = 18;
const MARGEM_LADO = 16;
/** Linha maior que isso é desenhada só no trecho visível. */
const LINHA_LONGA = 4000;
const LARGURA_MAXIMA = 4_000_000;

interface Medidas {
  linha: number;
  caractere: number;
}

function useMedidas(sonda: React.RefObject<HTMLSpanElement | null>): Medidas {
  const [m, setM] = useState<Medidas>({ linha: 22, caractere: 8.4 });
  useLayoutEffect(() => {
    const el = sonda.current;
    if (!el) return;
    const medir = () => {
      const r = el.getBoundingClientRect();
      if (r.height > 0) setM((v) => (Math.abs(v.linha - r.height) > 0.01 || Math.abs(v.caractere - r.width / 10) > 0.01 ? { linha: r.height, caractere: r.width / 10 } : v));
    };
    medir();
    const ro = typeof ResizeObserver === 'function' ? new ResizeObserver(medir) : null;
    ro?.observe(el);
    return () => ro?.disconnect();
  }, [sonda]);
  return m;
}

function comDestaque(texto: string, busca: string): ReactNode {
  if (!busca) return texto;
  const k = texto.toLowerCase().indexOf(busca.toLowerCase());
  if (k < 0) return texto;
  return (
    <>
      {texto.slice(0, k)}
      <mark>{texto.slice(k, k + busca.length)}</mark>
      {texto.slice(k + busca.length)}
    </>
  );
}

function TerminalVirtual({ buffer, rodando, irPara, busca }: { buffer: BufferSaida; rodando: boolean; irPara: { linha: number; vez: number } | null; busca: string }) {
  useEstado((s) => s.saidaVersao);
  const caixa = useRef<HTMLDivElement>(null);
  const sonda = useRef<HTMLSpanElement>(null);
  const medidas = useMedidas(sonda);
  const [visivel, setVisivel] = useState({ altura: 300, largura: 600 });
  const [rolagem, setRolagem] = useState({ topo: 0, lado: 0 });
  // linha (fracionária) no topo quando a barra é proporcional: guarda a
  // posição exata entre um movimento da roda e outro
  const linhaExata = useRef<number | null>(null);
  const seguindo = useRef(true);

  const H = medidas.linha;
  const linhas = buffer.linhas;
  const util = Math.max(H, visivel.altura - MARGEM_TOPO - MARGEM_BAIXO);
  const geo = geometria(linhas, H, util);
  const alturaTotal = geo.altura + MARGEM_TOPO + MARGEM_BAIXO;
  const larguraTotal = Math.min(LARGURA_MAXIMA, buffer.maiorLinha * medidas.caractere + MARGEM_LADO * 2);
  const maximo = Math.max(0, alturaTotal - visivel.altura);

  useLayoutEffect(() => {
    const el = caixa.current;
    if (!el) return;
    const medir = () => setVisivel({ altura: el.clientHeight, largura: el.clientWidth });
    medir();
    const ro = typeof ResizeObserver === 'function' ? new ResizeObserver(medir) : null;
    ro?.observe(el);
    return () => ro?.disconnect();
  }, []);

  const irParaLinha = useCallback(
    (linha: number) => {
      const el = caixa.current;
      if (!el) return;
      const alvo = Math.max(0, Math.min(linha, linhas - util / H));
      linhaExata.current = geo.escala > 1 ? alvo : null;
      el.scrollTop = geo.rolagemDaLinha(alvo);
      setRolagem((r) => ({ ...r, topo: el.scrollTop }));
    },
    [geo, linhas, util, H],
  );

  // segue o fim enquanto o programa escreve, se o aluno não subiu
  useLayoutEffect(() => {
    const el = caixa.current;
    if (!el || !seguindo.current) return;
    if (el.scrollTop < maximo) {
      linhaExata.current = null;
      el.scrollTop = maximo;
      setRolagem((r) => (r.topo === el.scrollTop ? r : { ...r, topo: el.scrollTop }));
    }
  }, [linhas, maximo]);

  useEffect(() => {
    if (!irPara) return;
    seguindo.current = false;
    irParaLinha(Math.max(0, irPara.linha - Math.floor(util / H / 3)));
  }, [irPara]); // eslint-disable-line react-hooks/exhaustive-deps

  // roda do mouse e teclado linha a linha quando a barra é proporcional
  useEffect(() => {
    const el = caixa.current;
    if (!el) return;
    const roda = (e: WheelEvent) => {
      if (geo.escala <= 1 || Math.abs(e.deltaY) < Math.abs(e.deltaX)) return;
      e.preventDefault();
      const passo = e.deltaMode === 1 ? e.deltaY : e.deltaMode === 2 ? e.deltaY * (util / H) : e.deltaY / H;
      const atual = linhaExata.current ?? geo.linhaDoTopo(el.scrollTop);
      seguindo.current = passo > 0 && atual + passo >= linhas - util / H;
      irParaLinha(atual + passo);
    };
    el.addEventListener('wheel', roda, { passive: false });
    return () => el.removeEventListener('wheel', roda);
  }, [geo, util, H, linhas, irParaLinha]);

  const teclado = (e: React.KeyboardEvent) => {
    const el = caixa.current;
    if (!el) return;
    const pagina = Math.max(1, Math.floor(util / H) - 1);
    const atual = linhaExata.current ?? geo.linhaDoTopo(el.scrollTop);
    let alvo: number | null = null;
    if (e.key === 'Home' && e.ctrlKey) alvo = 0;
    else if (e.key === 'End' && e.ctrlKey) alvo = linhas;
    else if (geo.escala > 1) {
      if (e.key === 'PageDown') alvo = atual + pagina;
      else if (e.key === 'PageUp') alvo = atual - pagina;
      else if (e.key === 'ArrowDown') alvo = atual + 1;
      else if (e.key === 'ArrowUp') alvo = atual - 1;
      else if (e.key === 'Home') alvo = 0;
      else if (e.key === 'End') alvo = linhas;
    }
    if (alvo === null) return;
    e.preventDefault();
    seguindo.current = alvo >= linhas - util / H;
    irParaLinha(alvo);
  };

  const aoRolar = () => {
    const el = caixa.current;
    if (!el) return;
    if (linhaExata.current !== null && Math.abs(geo.rolagemDaLinha(linhaExata.current) - el.scrollTop) > 1) linhaExata.current = null;
    seguindo.current = el.scrollTop >= maximo - 2;
    setRolagem({ topo: el.scrollTop, lado: el.scrollLeft });
  };

  const topoFracionario = linhaExata.current ?? geo.linhaDoTopo(rolagem.topo);
  const primeira = Math.max(0, Math.floor(topoFracionario));
  const deslocamento = geo.escala > 1 && linhaExata.current === null ? 0 : (topoFracionario - primeira) * H;
  const quantas = Math.ceil(visivel.altura / H) + 2;
  const colunasVisiveis = Math.ceil(visivel.largura / medidas.caractere) + 400;
  const primeiraColuna = Math.max(0, Math.floor((rolagem.lado - MARGEM_LADO) / medidas.caractere) - 200);

  const elementos: ReactNode[] = [];
  // uma figura que começou acima da tela ainda aparece
  for (let i = Math.max(0, primeira - LINHAS_DA_FIGURA + 1); i < Math.min(linhas, primeira + quantas); i++) {
    const topo = MARGEM_TOPO + (i - primeira) * H - deslocamento;
    const figura = buffer.figuraEm(i);
    if (figura) {
      elementos.push(
        <div key={`f${i}`} className="terminal-figura" style={{ top: topo, height: LINHAS_DA_FIGURA * H }}>
          <Figura trecho={figura} />
        </div>,
      );
      continue;
    }
    if (i < primeira || buffer.dentroDeFigura(i)) continue;
    let texto = buffer.linha(i);
    let esquerda = 0;
    if (texto.length > LINHA_LONGA) {
      esquerda = primeiraColuna * medidas.caractere;
      texto = texto.slice(primeiraColuna, primeiraColuna + colunasVisiveis);
    }
    const achada = irPara && irPara.linha === i;
    elementos.push(
      <div key={i} className={`terminal-linha${buffer.ehEco(i) ? ' eco-entrada' : ''}${achada ? ' achada' : ''}`} style={{ top: topo, left: esquerda }}>
        {achada ? comDestaque(texto, busca) : texto || '\u200b'}
      </div>,
    );
  }

  return (
    <div className={`terminal-rolagem${rodando ? ' rodando' : ''}`} ref={caixa} onScroll={aoRolar} onKeyDown={teclado} tabIndex={0} aria-label="Saída do programa">
      <div className="terminal-janela" style={{ width: visivel.largura, height: visivel.altura, marginBottom: -visivel.altura }}>
        <span className="terminal-sonda" ref={sonda} aria-hidden>
          MMMMMMMMMM
        </span>
        <div className="saida terminal-linhas" id="saida" aria-live={rodando ? 'off' : 'polite'} style={{ transform: `translateX(${MARGEM_LADO - rolagem.lado}px)` }}>
          {elementos}
        </div>
      </div>
      <div style={{ height: alturaTotal, width: larguraTotal }} aria-hidden />
    </div>
  );
}

function BarraBusca({ aoAchar, aoFechar }: { aoAchar: (linha: number, busca: string) => void; aoFechar: () => void }) {
  const [busca, setBusca] = useState('');
  const [resultado, setResultado] = useState('');
  const atual = useRef(-1);
  const campo = useRef<HTMLInputElement>(null);
  useEffect(() => campo.current?.focus(), []);
  const procurar = (paraTras: boolean) => {
    const b = c.saidaDoPrograma;
    const de = atual.current < 0 ? 0 : paraTras ? atual.current - 1 : atual.current + 1;
    const linha = b.procurar(busca, Math.max(0, de), paraTras);
    if (linha < 0) {
      setResultado(busca ? 'nada encontrado' : '');
      return;
    }
    atual.current = linha;
    setResultado(`linha ${(linha + 1).toLocaleString('pt-BR')}`);
    aoAchar(linha, busca);
  };
  return (
    <motion.form
      className="busca-saida"
      initial={{ opacity: 0, height: 0 }}
      animate={{ opacity: 1, height: 'auto' }}
      exit={{ opacity: 0, height: 0 }}
      transition={{ type: 'spring', stiffness: 460, damping: 36 }}
      onSubmit={(e) => {
        e.preventDefault();
        procurar(false);
      }}
    >
      <Search size={14} aria-hidden />
      <input
        ref={campo}
        id="buscaSaida"
        placeholder="Procurar na saída"
        autoComplete="off"
        spellCheck={false}
        value={busca}
        onChange={(e) => {
          setBusca(e.target.value);
          atual.current = -1;
          setResultado('');
        }}
        onKeyDown={(e) => {
          if (e.key === 'Escape') aoFechar();
          if (e.key === 'Enter' && e.shiftKey) {
            e.preventDefault();
            procurar(true);
          }
        }}
      />
      <span className="busca-resultado" aria-live="polite">{resultado}</span>
      <BotaoIcone rotulo="Anterior" teclas={['Shift', 'Enter']} icone={<ChevronUp size={15} />} onClick={() => procurar(true)} type="button" />
      <BotaoIcone rotulo="Próxima" teclas={['Enter']} icone={<ChevronDown size={15} />} type="submit" />
      <BotaoIcone rotulo="Fechar a busca" teclas={['Esc']} icone={<X size={15} />} onClick={aoFechar} type="button" />
    </motion.form>
  );
}

export async function salvarSaida() {
  const partes = c.saidaDoPrograma.partes();
  if (!partes.length) return;
  try {
    const onde = NATIVO ? await salvarPartes('saida.txt', partes) : await baixar('saida.txt', new Blob(partes, { type: 'text/plain;charset=utf-8' }));
    if (onde) c.aviso(NATIVO ? `Saída salva em ${onde}` : 'Saída salva em saida.txt');
  } catch (e) {
    c.aviso(`Não foi possível salvar a saída: ${(e as Error)?.message || e}`);
  }
}

/** Ele cumprimenta uma vez por visita. Depois, só está ali. */
let cumprimentou = 0;
const jaCumprimentou = () => !!cumprimentou && Date.now() - cumprimentou > 4000;

export function Saida() {
  useEstado((s) => s.saidaVersao);
  const caixa = useEstado((s) => s.caixaErro);
  const pedindo = useEstado((s) => s.pedindoEntrada);
  const id = useEstado((s) => s.execucaoId);
  const rodando = useEstado((s) => s.rodando);
  const antiga = useEstado((s) => s.saidaAntiga);
  const avisos = useEstado((s) => s.saidaAvisos);
  const [buscando, setBuscando] = useState(false);
  const [achado, setAchado] = useState<{ linha: number; vez: number; busca: string } | null>(null);
  const buffer = c.saidaDoPrograma;
  useEffect(() => { cumprimentou ||= Date.now(); }, []);

  useEffect(() => setAchado(null), [id]);

  const vazio = buffer.vazio && !caixa && !pedindo;
  const semTexto = buffer.vazio;
  return (
    <div
      className="painel-saida"
      onKeyDown={(e) => {
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && !semTexto) {
          e.preventDefault();
          setBuscando(true);
        }
      }}
    >
      <div className="barra-painel">
        <span className="barra-titulo">Saída do programa</span>
        {!semTexto && buffer.linhas > 1 && <span className="contagem-saida">{buffer.linhas.toLocaleString('pt-BR')} linhas</span>}
        {antiga && !semTexto && !rodando && (
          <span className="saida-antiga" role="status" title={`O código mudou depois desta execução. ${teclaCtrl}+Enter roda a versão atual.`}>
            anterior à última mudança no código
          </span>
        )}
        <span className="espaco" />
        <BotaoIcone rotulo="Procurar na saída" teclas={[teclaCtrl, 'F']} id="btBuscarSaida" icone={<Search size={15} />} onClick={() => setBuscando((v) => !v)} disabled={semTexto} />
        <BotaoIcone rotulo="Salvar a saída em arquivo" id="btSalvarSaida" icone={<Download size={15} />} onClick={salvarSaida} disabled={semTexto} />
        <BotaoIcone rotulo="Limpar a saída" id="btLimparSaida" icone={<Eraser size={15} />} onClick={c.limparSaida} disabled={vazio} />
      </div>
      <AnimatePresence>
        {buscando && !semTexto && (
          <BarraBusca
            key="busca"
            aoAchar={(linha, busca) => setAchado((a) => ({ linha, busca, vez: (a?.vez || 0) + 1 }))}
            aoFechar={() => {
              setBuscando(false);
              setAchado(null);
            }}
          />
        )}
      </AnimatePresence>
      <div className="area-saida">
        {semTexto ? (
          !caixa && !pedindo ? (
            rodando ? (
              <div className="esqueleto" aria-label="Executando">
                <span style={{ width: '62%' }} />
                <span style={{ width: '40%' }} />
                <span style={{ width: '74%' }} />
              </div>
            ) : (
              <div className="rolagem">
                <Vazio icone={<Terminal size={22} />} titulo="Nenhuma saída ainda" mascote={<MascoteAqui lado={92} gesto={jaCumprimentou() ? undefined : 'cumprimenta'} comNome />}>
                  <p>
                    {semTeclado() ? <>Toque em Executar para rodar o programa.</> : <>Rode o programa com <kbd>{teclaCtrl}</kbd> <kbd>Enter</kbd>.</>} O que ele escrever aparece aqui. As respostas do <code>leia()</code> também são digitadas aqui.
                  </p>
                </Vazio>
              </div>
            )
          ) : null
        ) : (
          <motion.div className={`terminal-saida${antiga && !rodando ? ' antiga' : ''}`} key={id} initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ duration: 0.18 }}>
            <TerminalVirtual buffer={buffer} rodando={rodando} irPara={achado} busca={achado?.busca || ''} />
          </motion.div>
        )}
      </div>
      <AnimatePresence>{pedindo && <PerguntaLeia key="leia" />}</AnimatePresence>
      {avisos.length > 0 && !rodando && !antiga && (
        <div className="sem-efeito" role="note">
          {avisos.map((d) => (
            <p key={`${d.arquivo}:${d.linha}`}>
              <LinkLinha linha={d.linha!} coluna={d.coluna} arquivo={d.arquivo}>{`Linha ${d.linha}`}</LinkLinha>
              <span>
                calcula um valor, mas não mostra. {d.sugestao && <ComCodigo texto={d.sugestao[0].toUpperCase() + d.sugestao.slice(1)} />}
              </span>
              <button type="button" className="bt bt-fantasma bt-p" onClick={() => c.corrigirNaLinha(d)}>
                <span className="bt-texto">Corrigir</span>
              </button>
            </p>
          ))}
        </div>
      )}
      <div id="erroExecucao" className={caixa ? 'erro-saida' : undefined}>
        {caixa && <CaixaErro caixa={caixa} />}
      </div>
    </div>
  );
}
