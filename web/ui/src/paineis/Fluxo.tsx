// Fluxograma vivo: o quadro com o fluxograma de cada função do programa, lado
// a lado, na ordem em que a execução entra nelas. No passo da linha do tempo,
// a caixa que vai rodar fica acesa no desenho da função que está rodando, as
// chamadas que ainda não voltaram ficam marcadas e uma seta liga cada uma ao
// desenho da função chamada. Cada caixa mostra quantas vezes rodou até ali e
// cada saída de uma escolha quantas vezes foi seguida (as mesmas contas da
// cobertura). A lousa acompanha a caixa acesa até a pessoa mexer na vista.
import { Fragment, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { ChevronRight, Crosshair, Footprints, Minus, Plus, Maximize2, TriangleAlert } from 'lucide-react';
import { useEstado, type CartaoFluxo, type FluxoVivo } from '../estado';
import * as c from '../controle';
import { Botao, BotaoIcone } from '../componentes/ui';
import { LinhaDoTempo } from '../componentes/LinhaDoTempo';
import { Vazio } from './comum';
import { useLousa } from './lousa';
import { useMovimentoReduzido } from '../movimento';

const fmt = (x: number) => x.toLocaleString('pt-BR');

/** Medidas do cartão de cada função no quadro, em pixels do mundo. */
const MARGEM = 14;
const CABECA = 46;
const LARGURA_MIN = 240;
const VAO = 88;
/** Abaixo deste zoom, o quadro inteiro fica pequeno demais para ler: a vista vai à caixa acesa. */
const ZOOM_LEGIVEL = 0.55;

interface Ret { x: number; y: number; w: number; h: number }
interface Lugar extends Ret {
  /** Onde o desenho começa dentro do cartão. */
  dx: number;
}
interface Seta { de: string; para: string; d: string }

function tamanhoDoSvg(svg: string) {
  const cabeca = /<svg\b[^>]*>/i.exec(svg)?.[0] || '';
  const vb = /viewBox="\s*[-\d.]+[\s,]+[-\d.]+[\s,]+([\d.]+)[\s,]+([\d.]+)/i.exec(cabeca);
  const w = Number(vb?.[1] || /\swidth="([\d.]+)/i.exec(cabeca)?.[1] || 0);
  const h = Number(vb?.[2] || /\sheight="([\d.]+)/i.exec(cabeca)?.[1] || 0);
  return { w: w > 0 ? w : 200, h: h > 0 ? h : 120 };
}

/**
 * Arruma os cartões em fileiras, na ordem em que a execução entra nas funções:
 * cada fileira vai até mais ou menos a largura de um quadro de proporção 3 por 2,
 * para o conjunto caber bem num painel largo.
 */
function arrumar(cartoes: CartaoFluxo[]) {
  const tamanhos = cartoes.map((k) => {
    const t = k.svg ? tamanhoDoSvg(k.svg) : { w: 280, h: 40 };
    const w = Math.max(t.w, LARGURA_MIN) + MARGEM * 2;
    return { w, h: CABECA + t.h + MARGEM, dx: MARGEM + (w - MARGEM * 2 - t.w) / 2 };
  });
  const area = tamanhos.reduce((s, t) => s + (t.w + VAO) * (t.h + VAO), 0);
  const maior = tamanhos.reduce((m, t) => Math.max(m, t.w), 0);
  const alvo = Math.max(maior, Math.sqrt(area * 1.5));
  const lugares = new Map<string, Lugar>();
  let x = 0;
  let y = 0;
  let alturaFileira = 0;
  let largura = 0;
  cartoes.forEach((k, i) => {
    const t = tamanhos[i]!;
    if (x > 0 && x + t.w > alvo) {
      x = 0;
      y += alturaFileira + VAO;
      alturaFileira = 0;
    }
    lugares.set(k.chave, { x, y, w: t.w, h: t.h, dx: t.dx });
    x += t.w + VAO;
    alturaFileira = Math.max(alturaFileira, t.h);
    largura = Math.max(largura, x - VAO);
  });
  return { lugares, w: Math.max(largura, 1), h: Math.max(y + alturaFileira, 1) };
}

/** `"<arquivo>:<função>"` em nome para ler (função vazia: o programa principal). */
function nomes(chave: string) {
  const i = chave.lastIndexOf(':');
  const funcao = i < 0 ? chave : chave.slice(i + 1);
  const arquivo = i < 0 ? '' : chave.slice(0, i);
  return { nome: funcao ? `${funcao}()` : 'Programa principal', arquivo };
}

/** Em que pé está a função no passo, para o cabeçalho do cartão. */
function situacao(f: FluxoVivo, k: CartaoFluxo) {
  if (k.chave === f.ativa) return 'rodando agora';
  const i = f.pilha.findIndex((d) => d.chave === k.chave);
  if (i < 0) return '';
  const abertas = f.pilha.filter((d) => d.chave === k.chave).reduce((s, d) => s + d.vezes, 0);
  const chamada = f.pilha[i + 1];
  const espera = chamada ? `esperando ${nomes(chamada.chave).nome}` : 'esperando';
  return abertas > 1 ? `${espera}, ${fmt(abertas)} chamadas abertas` : espera;
}

export function Fluxo() {
  const rastro = useEstado((s) => s.rastro);
  const passo = useEstado((s) => s.passo);
  const p = useEstado((s) => s.passoVisto);
  const f = useEstado((s) => s.fluxo);
  const aviso = useEstado((s) => s.avisoRastro);
  const rodando = useEstado((s) => s.rodando);
  const reduzido = useMovimentoReduzido();
  const cartoes = useMemo(() => (f && !f.erro ? f.cartoes : []), [f]);
  // o quadro só muda de forma quando muda o conjunto de desenhos
  const forma = cartoes.map((k) => `${k.chave}|${k.svg.length}`).join('\n');
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const quadro = useMemo(() => arrumar(cartoes), [forma]);
  const temDesenho = cartoes.length > 0;
  const medida = useCallback(() => ({ w: quadro.w, h: quadro.h }), [quadro]);
  const { caixa, refMundo, vista, suave, arrastando, fundo, eventos, zoomEm, caber, centro, mostrar, irPara, mexeu } = useLousa(
    temDesenho,
    f ? String(f.rastro) : '',
    medida,
  );
  // O quadro novo só entra depois que o velho sai (AnimatePresence), então
  // as contas esperam o elemento existir, não só a resposta chegar.
  const [raiz, definirRaiz] = useState<HTMLDivElement | null>(null);
  const [setas, definirSetas] = useState<Seta[]>([]);
  const vistaRef = useRef(vista);
  vistaRef.current = vista;
  const visto = useRef<{ rastro: number; ativa: string } | null>(null);

  const ligarMundo = useCallback((el: HTMLDivElement | null) => {
    refMundo(el);
    definirRaiz(el);
  }, [refMundo]);

  /** O retângulo de uma caixa do desenho de uma função, em pixels do quadro. */
  const retanguloDoNo = useCallback((chave: string, no: number): Ret | null => {
    if (!raiz) return null;
    const cartao = [...raiz.querySelectorAll<HTMLElement>('section[data-chave]')].find((s) => s.dataset.chave === chave);
    const g = cartao?.querySelector(`g[data-no="${no}"]`);
    if (!g) return null;
    const m = raiz.getBoundingClientRect();
    const escala = m.width / (raiz.offsetWidth || 1) || 1;
    const r = g.getBoundingClientRect();
    return { x: (r.left - m.left) / escala, y: (r.top - m.top) / escala, w: r.width / escala, h: r.height / escala };
  }, [raiz]);

  // as contagens e as caixas acesas vão direto em cada SVG (o desenho só muda com a gravação)
  useLayoutEffect(() => {
    if (!raiz || !f || f.erro) return;
    const porChave = new Map(f.cartoes.map((k) => [k.chave, k]));
    raiz.querySelectorAll<HTMLElement>('section[data-chave]').forEach((cartao) => {
      const k = porChave.get(cartao.dataset.chave || '');
      if (!k || !k.svg) return;
      const esperando = new Set(k.esperando);
      cartao.querySelectorAll<SVGTextElement>('[data-conta]').forEach((t) => {
        const v = k.nos[Number(t.dataset.conta)];
        t.textContent = v === null || v === undefined || v === 0 ? '' : `${fmt(v)}×`;
      });
      cartao.querySelectorAll<SVGTextElement>('[data-conta-aresta]').forEach((t) => {
        const v = k.arestas[Number(t.dataset.contaAresta)];
        // só as saídas com rótulo (sim, não, um caso) ganham número, logo
        // depois do rótulo: uma seta sem escolha repete a conta da caixa de onde sai
        const antes = t.previousElementSibling;
        const rotulada = !!antes && !antes.classList.contains('fx-conta-aresta') && antes.getAttribute('y') === t.getAttribute('y');
        t.textContent = !rotulada || v === null || v === undefined || v === 0 ? '' : `(${fmt(v)})`;
      });
      cartao.querySelectorAll<SVGGElement>('g[data-no]').forEach((g) => {
        const n = Number(g.dataset.no);
        const v = k.nos[n];
        g.classList.toggle('atual', k.atual === n);
        g.classList.toggle('esperando', esperando.has(n) && k.atual !== n);
        g.classList.toggle('nao-rodou', v === 0);
      });
      cartao.querySelectorAll<SVGPathElement>('path[data-aresta]').forEach((e) => {
        const v = k.arestas[Number(e.dataset.aresta)];
        e.classList.toggle('percorrida', !!v);
        e.classList.toggle('nao-percorrida', v === 0);
      });
    });
    // as setas das chamadas abertas: da caixa que chamou ao cabeçalho da função chamada
    const novas: Seta[] = [];
    for (let i = 0; i + 1 < f.pilha.length; i++) {
      const de = f.pilha[i]!;
      const para = f.pilha[i + 1]!;
      const destino = quadro.lugares.get(para.chave);
      if (de.no === null || de.chave === para.chave || !destino) continue;
      const r = retanguloDoNo(de.chave, de.no);
      if (!r) continue;
      const direita = destino.x + destino.w / 2 >= r.x + r.w / 2;
      const sx = direita ? r.x + r.w : r.x;
      const sy = r.y + r.h / 2;
      const ex = direita ? destino.x : destino.x + destino.w;
      const ey = destino.y + CABECA / 2;
      const curva = Math.max(48, Math.abs(ex - sx) / 2) * (direita ? 1 : -1);
      novas.push({ de: de.chave, para: para.chave, d: `M${sx},${sy} C${sx + curva},${sy} ${ex - curva},${ey} ${ex},${ey}` });
    }
    definirSetas((antes) => (antes.length === novas.length && antes.every((s, n) => s.d === novas[n]!.d) ? antes : novas));
  }, [f, raiz, quadro, retanguloDoNo]);

  /** A caixa acesa (ou, sem ela, o cartão da função que roda), em pixels do quadro. */
  const alvo = useCallback((): Ret | null => {
    if (!f || f.erro) return null;
    const k = f.cartoes.find((x) => x.chave === f.ativa);
    const lugar = quadro.lugares.get(f.ativa);
    return (k && k.atual !== null ? retanguloDoNo(k.chave, k.atual) : null) ?? lugar ?? null;
  }, [f, quadro, retanguloDoNo]);

  const visivel = (r: Ret) => {
    const el = caixa.current;
    const v = vistaRef.current;
    if (!el) return false;
    const x = v.x + r.x * v.z;
    const y = v.y + r.y * v.z;
    return x >= 24 && y >= 24 && x + r.w * v.z <= el.clientWidth - 24 && y + r.h * v.z <= el.clientHeight - 24;
  };

  // segue a caixa acesa, a não ser que a pessoa tenha mexido na vista
  useEffect(() => {
    if (!raiz || !f || f.erro) return;
    const r = alvo();
    if (!r) return;
    const antes = visto.current;
    visto.current = { rastro: f.rastro, ativa: f.ativa };
    const el = caixa.current;
    if (!antes || antes.rastro !== f.rastro) {
      // gravação nova: a lousa enquadrou o quadro todo; se ficou pequeno demais, vai à caixa acesa
      if (!el) return;
      const z = Math.min((el.clientWidth - 64) / quadro.w, (el.clientHeight - 64) / quadro.h, 1);
      if (z < ZOOM_LEGIVEL) irPara(r, false, 0.85);
      return;
    }
    if (mexeu.current || visivel(r)) return;
    if (antes.ativa !== f.ativa) irPara(r, !reduzido);
    else mostrar(r, !reduzido);
    // a vista entra só como medida; mudar a vista não deve mover de novo
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [f?.rastro, f?.passo, f?.ativa, raiz, quadro]);

  /** Enquadra o cartão de uma função; a vista para de seguir até a pessoa pedir. */
  const verCartao = (chave: string) => {
    const lugar = quadro.lugares.get(chave);
    const el = caixa.current;
    if (!lugar || !el) return;
    const z = Math.min((el.clientWidth - 64) / lugar.w, (el.clientHeight - 64) / lugar.h, 1.2);
    mexeu.current = true;
    irPara(lugar, !reduzido, z);
  };

  /** Volta a seguir a execução, indo até a caixa acesa. */
  const seguir = () => {
    const r = alvo();
    mexeu.current = false;
    if (!r) return;
    const z = Math.max(vistaRef.current.z, ZOOM_LEGIVEL + 0.1);
    irPara(r, !reduzido, Math.min(z, 1.2));
  };

  if (!rastro || !rastro.total) {
    return (
      <div className="painel-fluxo" id="fluxoVazio">
        <Vazio icone={<Footprints size={22} />} titulo="Veja os fluxogramas andarem">
          <p>O passo a passo grava a execução. Aqui o fluxograma de cada função fica lado a lado, a caixa da linha que vai rodar fica acesa e cada caixa e cada seta contam quantas vezes rodaram até o passo.</p>
          <Botao variante="primario" id="btPassoFluxo" icone={<Footprints size={15} />} onClick={c.passoAPasso} disabled={rodando}>
            Rodar passo a passo
          </Botao>
        </Vazio>
      </div>
    );
  }

  const i = Math.max(0, Math.min(passo, rastro.total - 1));
  const carregando = !p || (p.passo ?? i) !== i;
  // na lousa, as setas andam no tempo (como na Memória); o resto é da lousa
  const teclas = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key.startsWith('Arrow') && !e.shiftKey) return;
    if (e.key === '.' && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      seguir();
      return;
    }
    eventos.onKeyDown(e);
  };
  const pilha = f && !f.erro ? f.pilha : [];

  return (
    <div className="painel-fluxo" id="fluxoConteudo">
      <LinhaDoTempo prefixo="f" linha={!carregando ? c.lugarDoPasso(p).linha : undefined} />
      <div className="cabeca-painel">
        <nav className="titulo-fluxo" id="fTitulo" aria-label="Chamadas abertas no passo">
          {pilha.length ? (
            pilha.map((d, n) => (
              <Fragment key={`${d.chave}-${n}`}>
                {n > 0 && <ChevronRight size={13} className="separa-pilha" aria-hidden />}
                <button
                  type="button"
                  className={`degrau-pilha ${n === pilha.length - 1 ? 'ativo' : ''}`}
                  aria-current={n === pilha.length - 1 ? 'step' : undefined}
                  title={`Ver o fluxograma de ${nomes(d.chave).nome}`}
                  onClick={() => verCartao(d.chave)}
                >
                  {nomes(d.chave).nome}
                  {d.vezes > 1 && <span className="vezes-pilha">{` ×${fmt(d.vezes)}`}</span>}
                </button>
              </Fragment>
            ))
          ) : (
            ' '
          )}
        </nav>
        <span className="espaco" />
        {temDesenho && (
          <div className="zoom" role="group" aria-label="Zoom">
            <BotaoIcone rotulo="Ir até o passo e voltar a acompanhar" teclas={['.']} tamanho="p" id="fSeguir" icone={<Crosshair size={14} />} onClick={seguir} />
            <BotaoIcone rotulo="Diminuir" teclas={['-']} tamanho="p" icone={<Minus size={14} />} onClick={() => { const q = centro(); zoomEm(q.x, q.y, 1 / 1.2, true); }} />
            <button type="button" className="zoom-valor" onClick={() => { const q = centro(); zoomEm(q.x, q.y, 1 / vista.z, true); }} title="Tamanho original (0)">
              {Math.round(vista.z * 100)}%
            </button>
            <BotaoIcone rotulo="Aumentar" teclas={['+']} tamanho="p" icone={<Plus size={14} />} onClick={() => { const q = centro(); zoomEm(q.x, q.y, 1.2, true); }} />
            <BotaoIcone rotulo="Ver todos os fluxogramas" teclas={['1']} tamanho="p" id="fTodos" icone={<Maximize2 size={14} />} onClick={() => caber()} />
          </div>
        )}
      </div>
      {aviso && (
        <p className="aviso-memoria" id="fAviso">
          <TriangleAlert size={14} /> {aviso}
        </p>
      )}
      <div
        id="fluxoVivo"
        ref={caixa}
        className={`diagrama fluxo-vivo ${temDesenho ? 'lousa' : ''} ${arrastando ? 'arrastando' : ''}`}
        style={fundo}
        tabIndex={temDesenho ? 0 : -1}
        aria-label={temDesenho ? 'Fluxogramas das funções. Arraste para mover, Ctrl ou Cmd com a roda para o zoom, 1 para ver todos, ponto para ir até o passo' : undefined}
        {...eventos}
        onKeyDown={teclas}
      >
        <AnimatePresence mode="wait" initial={false}>
          {f && f.erro ? (
            <motion.p key="erro" className="nota erro-diagrama" id="fErro" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              Não deu para desenhar os fluxogramas: {f.erro}
            </motion.p>
          ) : temDesenho ? (
            <motion.div key={`quadro-${f!.rastro}`} className="diagrama-camada" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: reduzido ? 0 : 0.16 }}>
              <div
                ref={ligarMundo}
                className={`diagrama-mundo quadro-fluxos ${suave && !reduzido ? 'suave' : ''}`}
                style={{ width: quadro.w, height: quadro.h, transform: `translate(${vista.x}px, ${vista.y}px) scale(${vista.z})` }}
              >
                {cartoes.map((k) => {
                  const lugar = quadro.lugares.get(k.chave)!;
                  const { nome, arquivo } = nomes(k.chave);
                  const estado = situacao(f!, k);
                  const ativo = k.chave === f!.ativa;
                  const naPilha = !ativo && pilha.some((d) => d.chave === k.chave);
                  return (
                    <section
                      key={k.chave}
                      data-chave={k.chave}
                      className={`cartao-fluxo ${ativo ? 'ativo' : ''} ${naPilha ? 'na-pilha' : ''}`}
                      style={{ left: lugar.x, top: lugar.y, width: lugar.w, height: lugar.h }}
                      aria-label={`Fluxograma de ${nome}`}
                    >
                      <header className="cabeca-cartao" style={{ height: CABECA }}>
                        <button type="button" className="nome-cartao" title="Enquadrar este fluxograma" onClick={() => verCartao(k.chave)}>
                          {nome}
                        </button>
                        {arquivo && <span className="arquivo-cartao">{arquivo}</span>}
                        <span className="espaco" />
                        {estado && <span className="estado-cartao">{estado}</span>}
                      </header>
                      {k.svg ? (
                        <div className="diagrama-svg" style={{ left: lugar.dx, top: CABECA }} dangerouslySetInnerHTML={{ __html: k.svg }} />
                      ) : (
                        <p className="nota erro-cartao">Não deu para desenhar esta função{k.erro ? `: ${k.erro}` : ''}</p>
                      )}
                    </section>
                  );
                })}
                {setas.length > 0 && (
                  <svg className="setas-chamada" width={quadro.w} height={quadro.h} aria-hidden>
                    <defs>
                      <marker id="fxPontaChamada" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
                        <path d="M0,1 L9,5 L0,9 z" />
                      </marker>
                    </defs>
                    {setas.map((s) => (
                      <path key={`${s.de}>${s.para}`} d={s.d} markerEnd="url(#fxPontaChamada)" />
                    ))}
                  </svg>
                )}
              </div>
            </motion.div>
          ) : (
            <motion.div key="esqueleto" className="esqueleto-diagrama" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <i /><i /><i />
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
