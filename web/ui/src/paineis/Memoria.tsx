// Memória passo a passo: pilha com as variáveis, montão com as caixas e
// setas das referências até elas. O que mudou desde o passo anterior pisca,
// caixas novas entram crescendo e as setas deslizam para o lugar novo.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { motion, AnimatePresence, LayoutGroup } from 'motion/react';
import * as Slider from '@radix-ui/react-slider';
import { SkipBack, StepBack, StepForward, SkipForward, Play, Pause, Footprints, TriangleAlert } from 'lucide-react';
import { useEstado } from '../estado';
import * as c from '../controle';
import { GD } from '../legado';
import { BotaoIcone, Botao } from '../componentes/ui';
import { Vazio } from './comum';

type Valor = any;
const ehRef = (v: Valor) => v && typeof v === 'object' && v.ref !== undefined && v.ref !== null;
const chave = (v: Valor) => (ehRef(v) ? `#${v.ref}` : v ? `${v.tipo}:${v.texto}` : 'nada');
const CLASSE_TIPO: Record<string, string> = { inteiro: 'numero', real: 'numero', texto: 'texto', caractere: 'texto', 'lógico': 'logico', nulo: 'nulo' };
const piscar = { initial: { backgroundColor: 'var(--mudou-forte)' }, animate: { backgroundColor: 'rgba(0,0,0,0)' }, transition: { duration: 1.1, ease: 'easeOut' as const } };

function ValorV({ v, montao }: { v: Valor; montao: Record<string, any> }) {
  if (ehRef(v)) {
    const id = String(v.ref);
    const tipo = montao[id]?.tipo || 'objeto';
    return (
      <span className="valor referencia" data-alvo={id} title={`referência para ${tipo} #${id}`} aria-label={`referência para ${tipo} número ${id}`}>
        <span className="ponteiro" />
      </span>
    );
  }
  if (!v || typeof v !== 'object') return <span className="valor nulo">nulo</span>;
  return (
    <motion.span key={chave(v)} className={`valor ${CLASSE_TIPO[v.tipo] || 'outro'}`} title={v.tipo} initial={{ y: -6, opacity: 0 }} animate={{ y: 0, opacity: 1 }} transition={{ type: 'spring', stiffness: 600, damping: 30 }}>
      {v.texto ?? ''}
    </motion.span>
  );
}

function mapaDoPasso(p: any) {
  const m = new Map<string, string>();
  if (!p) return m;
  for (const v of p.globais || []) m.set(`g:${v.nome}`, chave(v.valor));
  (p.quadros || []).forEach((q: any, i: number) => {
    for (const v of q.variaveis || []) m.set(`${i}:${q.funcao}:${v.nome}`, chave(v.valor));
  });
  return m;
}

function Quadro({ titulo, linha, variaveis, montao, classe, prefixo, antes, passo }: { titulo: string; linha?: number; variaveis: any[]; montao: any; classe: string; prefixo: string; antes: Map<string, string> | null; passo: number }) {
  return (
    <motion.section
      layout
      className={`quadro ${classe}`}
      initial={{ opacity: 0, x: -14, scale: 0.97 }}
      animate={{ opacity: 1, x: 0, scale: 1 }}
      exit={{ opacity: 0, x: -10, scale: 0.97, transition: { duration: 0.16 } }}
      transition={{ type: 'spring', stiffness: 420, damping: 34 }}
    >
      <header className="cabecalho">
        <span className="nome-funcao">{titulo}</span>
        {linha ? <span className="linha-quadro">linha {linha}</span> : null}
      </header>
      {!variaveis.length ? (
        <div className="sem-variaveis">sem variáveis</div>
      ) : (
        <table className="variaveis">
          <tbody>
            {variaveis.map((v) => {
              const k = `${prefixo}:${v.nome}`;
              const nova = antes && !antes.has(k);
              const mudou = antes && antes.has(k) && antes.get(k) !== chave(v.valor);
              return (
                <motion.tr
                  key={nova || mudou ? `${k}@${passo}` : k}
                  className={nova ? 'nova' : mudou ? 'mudou' : ''}
                  {...(nova || mudou ? piscar : {})}
                  layout="position"
                >
                  <th className="nome">{v.nome}</th>
                  <td className="conteudo-valor">
                    <ValorV v={v.valor} montao={montao} />
                  </td>
                </motion.tr>
              );
            })}
          </tbody>
        </table>
      )}
    </motion.section>
  );
}

function Caixa({ id, obj, montao, antes, temAntes, passo, realce }: { id: string; obj: any; montao: any; antes: any; temAntes: boolean; passo: number; realce: boolean }) {
  const nova = temAntes && !antes;
  const mudou = antes && JSON.stringify(antes) !== JSON.stringify(obj);
  let corpo: React.ReactNode = null;
  if (Array.isArray(obj.itens)) {
    const rotular = obj.tipo === 'vetor' || obj.tipo === 'tupla';
    corpo = (
      <div className="fila">
        <AnimatePresence initial={false}>
          {obj.itens.map((item: Valor, i: number) => {
            const m = antes && (!antes.itens || i >= antes.itens.length || chave(antes.itens[i]) !== chave(item));
            return (
              <motion.div
                key={i}
                layout
                className={`celula ${m ? 'mudou' : ''}`}
                initial={{ opacity: 0, scale: 0.6, y: -6 }}
                animate={{ opacity: 1, scale: 1, y: 0 }}
                exit={{ opacity: 0, scale: 0.6 }}
                transition={{ type: 'spring', stiffness: 520, damping: 30 }}
              >
                <motion.div className="celula-valor" key={m ? `m${passo}` : 'f'} {...(m ? piscar : {})}>
                  <ValorV v={item} montao={montao} />
                </motion.div>
                {rotular && <div className="indice">{i}</div>}
              </motion.div>
            );
          })}
        </AnimatePresence>
        {!obj.itens.length && <span className="sem-variaveis">vazio</span>}
      </div>
    );
  } else if (Array.isArray(obj.entradas)) {
    const mapaAntes = new Map<string, string>((antes?.entradas || []).map(([k, v]: [Valor, Valor]) => [chave(k), chave(v)]));
    corpo = obj.entradas.length ? (
      <table className="entradas">
        <tbody>
          {obj.entradas.map(([k, v]: [Valor, Valor]) => {
            const m = antes && mapaAntes.get(chave(k)) !== chave(v);
            return (
              <motion.tr key={m ? `${chave(k)}@${passo}` : chave(k)} className={m ? 'mudou' : ''} {...(m ? piscar : {})}>
                <th><ValorV v={k} montao={montao} /></th>
                <td><ValorV v={v} montao={montao} /></td>
              </motion.tr>
            );
          })}
        </tbody>
      </table>
    ) : <span className="sem-variaveis">vazio</span>;
  } else if (obj.campos && typeof obj.campos === 'object') {
    const nomes = Object.keys(obj.campos);
    corpo = nomes.length ? (
      <table className="campos">
        <tbody>
          {nomes.map((n) => {
            const v = obj.campos[n];
            const m = antes && antes.campos && chave(antes.campos[n]) !== chave(v);
            return (
              <motion.tr key={m ? `${n}@${passo}` : n} className={m ? 'mudou' : ''} {...(m ? piscar : {})}>
                <th className="nome">{n}</th>
                <td><ValorV v={v} montao={montao} /></td>
              </motion.tr>
            );
          })}
        </tbody>
      </table>
    ) : <span className="sem-variaveis">sem campos</span>;
  } else if (obj.nome) {
    corpo = <span className="valor outro">{obj.nome}(...)</span>;
  }
  return (
    <motion.section
      layout
      className={`caixa ${mudou ? 'mudou' : ''} ${nova ? 'nova' : ''} ${realce ? 'realce' : ''}`}
      data-id={id}
      initial={{ opacity: 0, scale: 0.85, y: 10 }}
      animate={{ opacity: 1, scale: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.85, transition: { duration: 0.15 } }}
      transition={{ type: 'spring', stiffness: 380, damping: 30 }}
    >
      <header className="cabecalho">
        <span className="tipo-caixa">{obj.tipo || 'objeto'}</span>
        <span className="id-caixa">#{id}</span>
      </header>
      <div className="corpo">{corpo}</div>
    </motion.section>
  );
}

function Estrutura({ d, estado }: { d: any; estado: '' | 'mudou' | 'nova' }) {
  const [texto, setTexto] = useState(false);
  const svg = useMemo(() => GD().cenaParaSvg(d.cena || {}, `${d.titulo}: ${d.texto || ''}`), [d]);
  return (
    <motion.figure layout className={`estrutura ${estado}`} title="Clique para ver em texto" onClick={() => setTexto(!texto)} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }}>
      <figcaption className="cabecalho">{d.titulo || d.forma || 'estrutura'}</figcaption>
      {texto ? <pre className="estrutura-texto">{d.texto || ''}</pre> : <div className="estrutura-imagem" dangerouslySetInnerHTML={{ __html: svg }} />}
    </motion.figure>
  );
}

interface Seta {
  n: number;
  alvo: string;
  d: string;
  mudou: boolean;
}

function useSetas(area: React.RefObject<HTMLDivElement | null>, passo: number) {
  const [setas, setSetas] = useState<Seta[]>([]);
  const [tam, setTam] = useState({ w: 0, h: 0 });
  const ultimo = useRef('');

  const medir = useCallback(() => {
    const el = area.current;
    if (!el) return;
    const base = el.getBoundingClientRect();
    const caixas = new Map<string, Element>();
    for (const cx of el.querySelectorAll('.caixa[data-id]')) caixas.set((cx as HTMLElement).dataset.id!, cx);
    const novas: Seta[] = [];
    let n = 0;
    for (const ref of el.querySelectorAll('.referencia')) {
      const alvo = (ref as HTMLElement).dataset.alvo!;
      const destino = caixas.get(alvo);
      const ponteiro = ref.querySelector('.ponteiro');
      if (!destino || !ponteiro) continue;
      (ref as HTMLElement).dataset.n = String(n);
      const p = ponteiro.getBoundingClientRect();
      const d = destino.getBoundingClientRect();
      const sx = p.left + p.width / 2 - base.left + el.scrollLeft;
      const sy = p.top + p.height / 2 - base.top + el.scrollTop;
      const dl = d.left - base.left + el.scrollLeft;
      const dr = d.right - base.left + el.scrollLeft;
      const ey = d.top - base.top + el.scrollTop + 15;
      const dentro = destino.contains(ref);
      let ex = dl;
      if (dentro || sx > dr) ex = dr;
      const ida = ex >= sx ? 1 : -1;
      const curva = Math.max(28, Math.abs(ex - sx) / 2);
      const caminho = dentro || (ex === dr && sx > ex)
        ? `M ${sx.toFixed(1)} ${sy.toFixed(1)} C ${(Math.max(sx, ex) + 36).toFixed(1)} ${sy.toFixed(1)}, ${(Math.max(sx, ex) + 36).toFixed(1)} ${ey.toFixed(1)}, ${ex.toFixed(1)} ${ey.toFixed(1)}`
        : `M ${sx.toFixed(1)} ${sy.toFixed(1)} C ${(sx + ida * curva).toFixed(1)} ${sy.toFixed(1)}, ${(ex - ida * curva).toFixed(1)} ${ey.toFixed(1)}, ${ex.toFixed(1)} ${ey.toFixed(1)}`;
      novas.push({ n, alvo, d: caminho, mudou: !!ref.closest('.mudou') });
      n++;
    }
    const assinatura = JSON.stringify(novas) + el.scrollWidth + 'x' + el.scrollHeight;
    if (assinatura !== ultimo.current) {
      ultimo.current = assinatura;
      setSetas(novas);
      setTam({ w: el.scrollWidth, h: el.scrollHeight });
    }
  }, [area]);

  // mede de novo durante as animações de layout (uns 600 ms) para as setas acompanharem
  useLayoutEffect(() => {
    let vivo = true;
    const inicio = performance.now();
    const quadro = () => {
      if (!vivo) return;
      medir();
      if (performance.now() - inicio < 650) requestAnimationFrame(quadro);
    };
    quadro();
    return () => {
      vivo = false;
    };
  }, [passo, medir]);

  useEffect(() => {
    const el = area.current;
    if (!el) return;
    const ro = new ResizeObserver(() => medir());
    ro.observe(el);
    window.addEventListener('resize', medir);
    return () => {
      ro.disconnect();
      window.removeEventListener('resize', medir);
    };
  }, [area, medir]);

  return { setas, tam };
}

export function Memoria() {
  const rastro = useEstado((s) => s.rastro);
  const passo = useEstado((s) => s.passo);
  const p = useEstado((s) => s.passoVisto);
  const ant = useEstado((s) => s.passoAntes);
  const aviso = useEstado((s) => s.avisoRastro);
  const tocando = useEstado((s) => s.tocando);
  const rodando = useEstado((s) => s.rodando);
  const area = useRef<HTMLDivElement>(null);
  const [realce, setRealce] = useState<{ n: string; alvo: string } | null>(null);
  const { setas, tam } = useSetas(area, rastro && p ? (p.passo ?? passo) : -1);

  if (!rastro || !rastro.total || !p) {
    return (
      <div className="painel-memoria" id="memoriaVazia">
        <Vazio icone={<Footprints size={22} />} titulo="Veja a memória mudar a cada linha">
          <p>O passo a passo grava a execução. Depois você anda no tempo e vê as variáveis, a pilha de chamadas e os objetos com setas.</p>
          <Botao variante="primario" id="btPassoVazio" icone={<Footprints size={15} />} onClick={c.passoAPasso} disabled={rodando}>
            Rodar passo a passo
          </Botao>
        </Vazio>
      </div>
    );
  }

  const n = rastro.total;
  const i = Math.max(0, Math.min(passo, n - 1));
  const antes = ant ? mapaDoPasso(ant) : null;
  const montao = p.montao || {};
  const ids = Object.keys(montao).sort((a, b) => Number(a) - Number(b));
  const fmt = (x: number) => x.toLocaleString('pt-BR');
  const total = rastro.truncado ? `${fmt(n - 1)}+` : fmt(n);
  // o painel mostra o último passo carregado até o pedido chegar
  const carregando = (p.passo ?? i) !== i;
  const rotulo = i === n - 1 ? `Fim (passo ${fmt(i + 1)} de ${total})` : `Passo ${fmt(i + 1)} de ${total}${!carregando && p.linha ? `, linha ${p.linha}` : ''}`;
  const desenhos = Array.isArray(p.desenhos) ? p.desenhos : [];
  const desenhosAntes = new Map<string, string>((ant && Array.isArray(ant.desenhos) ? ant.desenhos : []).map((d: any) => [d.id, d.texto]));

  const sobre = (e: React.MouseEvent, ligado: boolean) => {
    const ref = (e.target as Element).closest?.('.referencia') as HTMLElement | null;
    if (!ref) return;
    setRealce(ligado ? { n: ref.dataset.n || '', alvo: ref.dataset.alvo || '' } : null);
  };

  return (
    <div className="painel-memoria" id="memoriaConteudo">
      <div className="linha-tempo">
        <div className="controles-tempo">
          <BotaoIcone rotulo="Primeiro passo" teclas={['Home']} icone={<SkipBack size={15} />} onClick={() => c.irParaPasso(0)} disabled={i === 0} id="mInicio" />
          <BotaoIcone rotulo="Passo anterior" teclas={['←']} icone={<StepBack size={15} />} onClick={() => c.andarPasso(-1)} disabled={i === 0} id="mVoltar" />
          <BotaoIcone rotulo={tocando ? 'Pausar' : 'Tocar os passos'} variante="secundario" className="bt-tocar" icone={tocando ? <Pause size={15} fill="currentColor" /> : <Play size={15} fill="currentColor" />} onClick={c.alternarReproducao} />
          <BotaoIcone rotulo="Próximo passo" teclas={['→']} icone={<StepForward size={15} />} onClick={() => c.andarPasso(1)} disabled={i === n - 1} id="mAvancar" />
          <BotaoIcone rotulo="Último passo" teclas={['End']} icone={<SkipForward size={15} />} onClick={() => c.irParaPasso(n - 1)} disabled={i === n - 1} id="mFim" />
        </div>
        <Slider.Root className="trilha-tempo" min={0} max={n - 1} step={1} value={[i]} onValueChange={([v]) => { c.pararReproducao(); c.irParaPasso(v); }} aria-label="Linha do tempo">
          <Slider.Track className="trilha-fundo">
            <Slider.Range className="trilha-feita" />
          </Slider.Track>
          <Slider.Thumb className="trilha-pegador" id="mBarra" aria-valuetext={rotulo} />
        </Slider.Root>
        <span className="rotulo-passo" id="mRotulo" aria-live="polite">{rotulo}</span>
      </div>

      <AnimatePresence mode="wait" initial={false}>
        <motion.p key={p.passo ?? i} className={`explicacao-passo ${carregando ? 'carregando' : ''}`} id="mExplicacao" initial={{ opacity: 0, y: 4 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -4 }} transition={{ duration: 0.14 }}>
          {p.explicacao || ' '}
        </motion.p>
      </AnimatePresence>
      {aviso && (
        <motion.p className="aviso-memoria" id="mAviso" initial={{ opacity: 0, height: 0 }} animate={{ opacity: 1, height: 'auto' }}>
          <TriangleAlert size={14} /> {aviso}
        </motion.p>
      )}

      <div className="desenho-memoria" id="mDesenho" ref={area} onMouseOver={(e) => sobre(e, true)} onMouseOut={(e) => sobre(e, false)}>
        <LayoutGroup id="memoria">
          <div className="coluna-pilha" id="mPilha">
            <h3>Pilha</h3>
            <AnimatePresence initial={false}>
              {(p.globais || []).length > 0 && (
                <Quadro key="globais" titulo="globais" variaveis={p.globais} montao={montao} classe="global" prefixo="g" antes={antes} passo={p.passo ?? i} />
              )}
              {(p.quadros || []).map((q: any, k: number, todos: any[]) => (
                <Quadro
                  key={`${k}:${q.funcao}`}
                  titulo={k === 0 ? q.funcao : `${q.funcao}()`}
                  linha={q.linha}
                  variaveis={q.variaveis || []}
                  montao={montao}
                  classe={k === todos.length - 1 ? 'atual' : ''}
                  prefixo={`${k}:${q.funcao}`}
                  antes={antes}
                  passo={p.passo ?? i}
                />
              ))}
            </AnimatePresence>
          </div>
          <div className="coluna-montao" id="mMontao">
            {desenhos.length > 0 && (
              <>
                <h3>Estruturas</h3>
                {desenhos.map((d: any) => (
                  <Estrutura key={d.id} d={d} estado={ant && desenhosAntes.get(d.id) !== d.texto ? (desenhosAntes.has(d.id) ? 'mudou' : 'nova') : ''} />
                ))}
              </>
            )}
            <h3>Montão</h3>
            {!ids.length && <div className="sem-variaveis">nenhum objeto ainda</div>}
            <AnimatePresence initial={false}>
              {ids.map((id) => (
                <Caixa key={id} id={id} obj={montao[id]} montao={montao} antes={ant ? (ant.montao || {})[id] : undefined} temAntes={!!ant} passo={p.passo ?? i} realce={realce?.alvo === id} />
              ))}
            </AnimatePresence>
          </div>
        </LayoutGroup>
        <svg className="setas" id="mSetas" width={tam.w} height={tam.h} viewBox={`0 0 ${tam.w || 1} ${tam.h || 1}`} aria-hidden>
          <defs>
            <marker id="pontaSeta" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path d="M 0 0 L 10 5 L 0 10 z" className="ponta" />
            </marker>
          </defs>
          <AnimatePresence>
            {setas.map((s) => (
              <motion.path
                key={`${s.n}`}
                className={`seta ${s.mudou ? 'mudou' : ''} ${realce?.n === String(s.n) ? 'realce' : ''}`}
                markerEnd="url(#pontaSeta)"
                initial={{ pathLength: 0, opacity: 0, d: s.d }}
                animate={{ pathLength: 1, opacity: 1, d: s.d }}
                exit={{ opacity: 0 }}
                transition={{ pathLength: { duration: 0.45, ease: 'easeOut' }, d: { duration: 0 }, opacity: { duration: 0.2 } }}
              />
            ))}
          </AnimatePresence>
        </svg>
      </div>

      {p.saida ? (
        <div className="saida-ate-aqui">
          <span className="rotulo-saida">saída até aqui</span>
          <pre id="mSaida">{p.saida}</pre>
        </div>
      ) : null}
    </div>
  );
}
