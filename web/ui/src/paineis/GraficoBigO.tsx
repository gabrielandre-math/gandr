// Gráfico da aba Big O. Os eixos se desenham, as curvas de referência O(1),
// O(log n), O(n), O(n log n) e O(n²) saem do primeiro ponto medido, os pontos
// medidos aparecem um a um e a curva ajustada passa por cima deles. A escala
// troca entre logarítmica e linear com uma transição contínua (o mesmo ponto
// anda de um lugar para o outro), e os eixos acompanham quando chega um caso
// novo. Tudo em SVG, nas variáveis do tema.
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { motion } from 'motion/react';
import { RotateCcw } from 'lucide-react';
import type { MedidaBigO } from '../estado';
import { useMovimentoReduzido } from '../movimento';
import { BotaoIcone } from '../componentes/ui';
import { valorDaOrdem } from './contasBigO';

const milhar = (n: number) => Math.round(n).toLocaleString('pt-BR');

/** Rótulo curto de um valor do eixo. */
function rotuloEixo(v: number) {
  if (v >= 1e9) return `${(v / 1e9).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} bi`;
  if (v >= 1e6) return `${(v / 1e6).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} mi`;
  return milhar(v);
}

export { valorDaOrdem };

/** As curvas de referência, da mais lenta para a mais rápida. */
const GUIAS = [
  { k: 0, nome: 'O(1)' },
  { k: 1, nome: 'O(log n)' },
  { k: 2, nome: 'O(n)' },
  { k: 3, nome: 'O(n log n)' },
  { k: 4, nome: 'O(n²)' },
];

/** O maior número "redondo" (1, 2 ou 5 vezes uma potência de 10) que cobre v. */
function redondoAcima(v: number) {
  if (v <= 0) return 1;
  const p = 10 ** Math.floor(Math.log10(v));
  for (const m of [1, 2, 2.5, 5, 10]) if (m * p >= v) return m * p;
  return 10 * p;
}

function marcasLineares(max: number) {
  const passo = redondoAcima(max / 5);
  const lista: number[] = [];
  for (let v = 0; v <= max * 1.0001; v += passo) lista.push(v);
  return lista;
}

/** Suavização do ManimGL ("smooth"): começa e termina devagar. */
const suave = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);

/** Interpola uma lista de números até o alvo, quadro a quadro. */
function useTransicao(alvo: number[], ms: number, reduzido: boolean) {
  const [valor, setValor] = useState(alvo);
  const atual = useRef(alvo);
  const chave = alvo.map((x) => x.toFixed(6)).join(',');
  useEffect(() => {
    if (reduzido || atual.current.length !== alvo.length) {
      atual.current = alvo;
      setValor(alvo);
      return;
    }
    const de = atual.current.slice();
    const inicio = performance.now();
    let id = 0;
    const quadro = (agora: number) => {
      const k = Math.min(1, (agora - inicio) / ms);
      const e = suave(k);
      const novo = alvo.map((a, i) => de[i] + (a - de[i]) * e);
      atual.current = novo;
      setValor(novo);
      if (k < 1) id = requestAnimationFrame(quadro);
    };
    id = requestAnimationFrame(quadro);
    return () => cancelAnimationFrame(id);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [chave, reduzido]);
  return valor;
}

function useLargura<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [largura, setLargura] = useState(640);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const medir = () => setLargura(Math.max(320, el.clientWidth));
    medir();
    if (typeof ResizeObserver !== 'function') return;
    const ro = new ResizeObserver(medir);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return [ref, largura] as const;
}

/** Afasta rótulos na vertical para não se encostarem. */
function afastar<T extends { y: number }>(lista: T[], min: number, topo: number) {
  lista.sort((a, b) => a.y - b.y);
  for (let i = 0; i < lista.length; i++) {
    if (i === 0) lista[i].y = Math.max(topo, lista[i].y);
    else if (lista[i].y - lista[i - 1].y < min) lista[i].y = lista[i - 1].y + min;
  }
  return lista;
}

const caminho = (pts: [number, number][]) => pts.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(1)},${y.toFixed(1)}`).join(' ');

export type Escala = 'log' | 'linear';

/** Um ponto marcado no gráfico, como o n em que duas curvas se cruzam. */
export interface MarcaBigO {
  n: number;
  operacoes: number;
  texto: string;
}

export function GraficoBigO({
  medidas,
  ordem,
  cores,
  chave,
  marcas = [],
  rotuloSerie,
}: {
  medidas: MedidaBigO[];
  ordem: string[];
  cores: Record<string, string>;
  chave: string;
  marcas?: MarcaBigO[];
  /** O nome de cada curva no gráfico (padrão: o rótulo do caso). */
  rotuloSerie?: (m: MedidaBigO) => string;
}) {
  const [ref, largura] = useLargura<HTMLDivElement>();
  const reduzido = useMovimentoReduzido();
  const [escala, setEscala] = useState<Escala>('log');
  const [rodada, setRodada] = useState(0);
  const [foco, setFoco] = useState<number | null>(null);
  const idClipe = `bigo-clipe-${useId().replace(/[^a-zA-Z0-9]/g, '')}`;

  // a hora em que a animação começou: um caso que chega depois (durante a
  // medida) entra logo, sem esperar a fila da primeira vez
  const inicio = useRef(performance.now());
  useEffect(() => {
    inicio.current = performance.now();
  }, [chave, rodada]);
  const atraso = (s: number) => (reduzido ? 0 : Math.max(0, s - (performance.now() - inicio.current) / 1000));

  const nomeDe = (x: MedidaBigO) => (rotuloSerie ? rotuloSerie(x) : x.caso.rotulo);
  const textoRotulo = (x: MedidaBigO) => `${nomeDe(x)}${x.ajuste ? `, ${x.ajuste.notacao}` : ''}`;
  // a margem da direita cabe o rótulo mais comprido (nomes de função podem ser longos)
  const maiorRotulo = Math.max(10, ...ordem.map((k) => medidas.find((x) => x.caso.chave === k)).filter((x): x is MedidaBigO => !!x).map((x) => textoRotulo(x).length));
  const altura = 300;
  const m = { esq: 62, dir: Math.round(Math.min(Math.max(132, maiorRotulo * 6.9 + 20), largura * 0.38)), cima: 26, baixo: 34 };
  const w = largura - m.esq - m.dir;
  const h = altura - m.cima - m.baixo;

  const ordenadas = useMemo(
    () => ordem.map((k) => medidas.find((x) => x.caso.chave === k)).filter((x): x is MedidaBigO => !!x && x.pontos.length > 0),
    [medidas, ordem],
  );
  const pontos = ordenadas.flatMap((x) => x.pontos);
  const nMin = pontos.length ? Math.min(...pontos.map((p) => p.n)) : 10;
  const nMax = pontos.length ? Math.max(...pontos.map((p) => p.n)) : 1000;
  const oMin = pontos.length ? Math.max(1, Math.min(...pontos.map((p) => p.operacoes))) : 1;
  const oMax = pontos.length ? Math.max(...pontos.map((p) => p.operacoes)) : 1000;
  const x0 = Math.floor(Math.log10(nMin));
  const x1 = Math.max(x0 + 1, Math.ceil(Math.log10(nMax)));
  const y0 = Math.floor(Math.log10(oMin));
  const y1 = Math.max(y0 + 1, Math.ceil(Math.log10(oMax)));
  const xL = redondoAcima(nMax);
  const yL = redondoAcima(oMax * 1.04);

  // domínio e escala animados: [x0, x1, y0, y1, xL, yL, t], t = 1 logarítmica
  const [dx0, dx1, dy0, dy1, dxL, dyL, t] = useTransicao([x0, x1, y0, y1, xL, yL, escala === 'log' ? 1 : 0], 900, reduzido);

  const ux = (n: number) => t * ((Math.log10(Math.max(1e-9, n)) - dx0) / (dx1 - dx0)) + (1 - t) * (n / dxL);
  const uy = (o: number) => t * ((Math.log10(Math.max(1, o)) - dy0) / (dy1 - dy0)) + (1 - t) * (o / dyL);
  const X = (n: number) => m.esq + ux(n) * w;
  const Y = (o: number) => m.cima + h - uy(o) * h;

  if (!pontos.length) return <div ref={ref} className="bigo-grafico" />;

  // curvas de referência: passam pelo primeiro ponto medido do primeiro caso
  const ancora = ordenadas[0].pontos[0];
  const nTopo = Math.max(10 ** dx1, dxL);
  const amostras = (n0: number, n1: number, k: number) =>
    Array.from({ length: k + 1 }, (_, i) => (t > 0.5 ? n0 * (n1 / n0) ** (i / k) : n0 + ((n1 - n0) * i) / k));
  const nInicio = Math.max(1, Math.min(ancora.n, 10 ** dx0));
  const guias = GUIAS.map((g, i) => {
    const f = (n: number) => (ancora.operacoes * valorDaOrdem(g.k, n)) / valorDaOrdem(g.k, ancora.n);
    // densa no começo e no fim: a escala linear e a logarítmica pedem lugares diferentes
    const ns = [...amostras(nInicio, nTopo, 90), ...amostras(nInicio, Math.min(nTopo, nInicio * 40), 30)].sort((a, b) => a - b);
    const pts = ns.map((n) => [X(n), Y(f(n))] as [number, number]);
    // onde o rótulo fica: na saída pela direita ou pelo topo
    let fim = pts[pts.length - 1];
    let saiPeloTopo = false;
    for (const p of pts) {
      if (p[1] < m.cima) {
        saiPeloTopo = true;
        fim = p;
        break;
      }
      fim = p;
    }
    return { ...g, i, d: caminho(pts), fim, saiPeloTopo };
  });

  // eixo x: potências de 10 (log) e números redondos (linear), cruzando a opacidade
  const marcasXLog = Array.from({ length: Math.floor(dx1) - Math.ceil(dx0) + 1 }, (_, i) => 10 ** (Math.ceil(dx0) + i));
  const marcasYLog = Array.from({ length: Math.floor(dy1) - Math.ceil(dy0) + 1 }, (_, i) => 10 ** (Math.ceil(dy0) + i));
  const passoYLog = Math.max(1, Math.ceil(marcasYLog.length / 6));
  const marcasX = [
    ...marcasXLog.map((v) => ({ v, op: t, tipo: 'log' })),
    ...marcasLineares(dxL).map((v) => ({ v, op: 1 - t, tipo: 'lin' })),
  ].filter((k) => k.op > 0.02 && X(k.v) >= m.esq - 0.5 && X(k.v) <= m.esq + w + 0.5);
  const marcasY = [
    ...marcasYLog.filter((_, i) => i % passoYLog === 0).map((v) => ({ v, op: t, tipo: 'log' })),
    ...marcasLineares(dyL).map((v) => ({ v, op: 1 - t, tipo: 'lin' })),
  ].filter((k) => k.op > 0.02 && Y(k.v) <= m.cima + h + 0.5 && Y(k.v) >= m.cima - 0.5);

  // rótulos da margem direita: os casos medidos (fortes) e as referências que saem pela direita
  const rotulos = afastar(
    [
      ...ordenadas.map((x) => {
        const u = x.pontos[x.pontos.length - 1];
        return { chave: `caso-${x.caso.chave}`, x: m.esq + w + 10, y: Y(u.operacoes) + 4, texto: textoRotulo(x), cor: cores[x.caso.chave] || 'var(--verde)', forte: true, ref: -1 };
      }),
      ...guias.filter((g) => !g.saiPeloTopo).map((g) => ({ chave: `guia-${g.k}`, x: m.esq + w + 10, y: g.fim[1] + 4, texto: g.nome, cor: '', forte: false, ref: g.i })),
    ],
    14,
    m.cima + 4,
  );

  // leitura sob o cursor: o n medido mais próximo
  const tamanhos = [...new Set(pontos.map((p) => p.n))].sort((a, b) => a - b);
  const aoMover = (e: React.PointerEvent<SVGSVGElement>) => {
    const caixa = e.currentTarget.getBoundingClientRect();
    const px = e.clientX - caixa.left;
    if (px < m.esq - 10 || px > m.esq + w + 10) return setFoco(null);
    let melhor = tamanhos[0];
    for (const n of tamanhos) if (Math.abs(X(n) - px) < Math.abs(X(melhor) - px)) melhor = n;
    setFoco(melhor);
  };

  const animar = !reduzido;
  const base = 1.25; // depois dos eixos e das referências
  return (
    <div ref={ref} className="bigo-grafico" data-escala={escala}>
      <div className="bigo-grafico-barra">
        <div className="bigo-escalas" role="radiogroup" aria-label="Escala dos eixos">
          {(['log', 'linear'] as Escala[]).map((e) => (
            <button key={e} type="button" role="radio" aria-checked={escala === e} className={escala === e ? 'ativo' : ''} id={`bigoEscala-${e}`} onClick={() => setEscala(e)}>
              {e === 'log' ? 'logarítmica' : 'linear'}
            </button>
          ))}
        </div>
        <p className="bigo-leitura" id="bigoLeitura" aria-live="polite">
          {foco === null ? (
            <span className="bigo-leitura-dica">Passe o cursor no gráfico para ler os valores.</span>
          ) : (
            <>
              <span className="bigo-leitura-n">n = {milhar(foco)}</span>
              {ordenadas.map((x) => {
                const p = x.pontos.find((q) => q.n === foco);
                return p ? (
                  <span key={x.caso.chave} style={{ color: cores[x.caso.chave] }}>
                    {nomeDe(x)} <strong>{milhar(p.operacoes)}</strong>
                  </span>
                ) : null;
              })}
            </>
          )}
        </p>
        <BotaoIcone rotulo="Ver a animação de novo" tamanho="p" icone={<RotateCcw size={14} />} onClick={() => setRodada((r) => r + 1)} id="bigoRever" />
      </div>
      <svg
        key={`${chave}:${rodada}`}
        width={largura}
        height={altura}
        role="img"
        aria-label={`Operações por tamanho da entrada, escala ${escala === 'log' ? 'logarítmica' : 'linear'}`}
        onPointerMove={aoMover}
        onPointerLeave={() => setFoco(null)}
      >
        <defs>
          <clipPath id={idClipe}>
            <rect x={m.esq} y={m.cima - 1} width={w + 1} height={h + 2} />
          </clipPath>
        </defs>

        {/* grade e marcas */}
        {marcasX.map((k) => (
          <g key={`x${k.tipo}${k.v}`} style={{ opacity: k.op }}>
            <motion.line className="bigo-grade" x1={X(k.v)} x2={X(k.v)} y1={m.cima} y2={m.cima + h} initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.5, delay: atraso(0.35) }} />
            <motion.text className="bigo-eixo" x={X(k.v)} y={altura - 12} textAnchor="middle" initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.4, delay: atraso(0.45) }}>
              {rotuloEixo(k.v)}
            </motion.text>
          </g>
        ))}
        {marcasY.map((k) => (
          <g key={`y${k.tipo}${k.v}`} style={{ opacity: k.op }}>
            <motion.line className="bigo-grade" x1={m.esq} x2={m.esq + w} y1={Y(k.v)} y2={Y(k.v)} initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.5, delay: atraso(0.35) }} />
            <motion.text className="bigo-eixo" x={m.esq - 10} y={Y(k.v) + 4} textAnchor="end" initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.4, delay: atraso(0.45) }}>
              {rotuloEixo(k.v)}
            </motion.text>
          </g>
        ))}

        {/* eixos, com a ponta da seta */}
        <motion.path className="bigo-eixo-linha" d={`M${m.esq},${m.cima + h} L${m.esq + w + 8},${m.cima + h}`} initial={animar ? { pathLength: 0 } : false} animate={{ pathLength: 1 }} transition={{ duration: 0.6, ease: [0.65, 0, 0.35, 1] }} />
        <motion.path className="bigo-eixo-linha" d={`M${m.esq},${m.cima + h} L${m.esq},${m.cima - 10}`} initial={animar ? { pathLength: 0 } : false} animate={{ pathLength: 1 }} transition={{ duration: 0.6, ease: [0.65, 0, 0.35, 1] }} />
        <motion.g initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.25, delay: atraso(0.55) }}>
          <path className="bigo-seta" d={`M${m.esq + w + 14},${m.cima + h} l-7,-3.5 v7 z`} />
          <path className="bigo-seta" d={`M${m.esq},${m.cima - 16} l-3.5,7 h7 z`} />
          <text className="bigo-eixo bigo-eixo-nome" x={m.esq + w + 20} y={m.cima + h + 4}>n</text>
          <text className="bigo-eixo bigo-eixo-nome" x={m.esq + 10} y={m.cima - 8}>operações</text>
        </motion.g>

        <g clipPath={`url(#${idClipe})`}>
          {/* referências */}
          {guias.map((g) => (
            <motion.path
              key={`g${g.k}`}
              className="bigo-guia"
              data-ordem={g.nome}
              d={g.d}
              initial={animar ? { pathLength: 0 } : false}
              animate={{ pathLength: 1 }}
              transition={{ duration: 0.9, delay: atraso(0.5 + g.i * 0.14), ease: [0.65, 0, 0.35, 1] }}
            />
          ))}

          {/* foco do cursor */}
          {foco !== null && <line className="bigo-foco" x1={X(foco)} x2={X(foco)} y1={m.cima} y2={m.cima + h} />}

          {/* casos medidos: pontos e a curva ajustada por cima */}
          {ordenadas.map((x, ci) => {
            const cor = cores[x.caso.chave] || 'var(--verde)';
            const a = x.ajuste;
            let d: string;
            if (a && a.indice < 6 && x.pontos.length > 1) {
              const n0 = x.pontos[0].n;
              const n1 = x.pontos[x.pontos.length - 1].n;
              d = caminho(amostras(n0, n1, 64).map((n) => [X(n), Y(a.a * valorDaOrdem(a.indice, n) + a.b)]));
            } else {
              d = caminho(x.pontos.map((p) => [X(p.n), Y(p.operacoes)]));
            }
            const comeco = base + ci * 0.45;
            return (
              <g key={x.caso.chave} style={{ color: cor }} data-caso={x.caso.chave}>
                {x.pontos.map((p, j) => (
                  <motion.circle
                    key={p.n}
                    className="bigo-ponto"
                    cx={X(p.n)}
                    cy={Y(p.operacoes)}
                    initial={animar ? { r: 0 } : false}
                    animate={{ r: foco === p.n ? 5 : 3.5 }}
                    transition={{ type: 'spring', stiffness: 420, damping: 22, delay: foco === null ? atraso(comeco + j * 0.05) : 0 }}
                  >
                    <title>{`n = ${milhar(p.n)}: ${milhar(p.operacoes)} operações`}</title>
                  </motion.circle>
                ))}
                <motion.path
                  className="bigo-linha"
                  d={d}
                  initial={animar ? { pathLength: 0 } : false}
                  animate={{ pathLength: 1 }}
                  transition={{ duration: 0.8, delay: atraso(comeco + x.pontos.length * 0.05 + 0.1), ease: [0.65, 0, 0.35, 1] }}
                />
              </g>
            );
          })}
        </g>

        {/* marcas: onde as curvas se cruzam */}
        {marcas
          .filter((k) => X(k.n) >= m.esq && X(k.n) <= m.esq + w && Y(k.operacoes) >= m.cima && Y(k.operacoes) <= m.cima + h)
          .map((k, i) => {
            const quando = atraso(base + ordenadas.length * 0.45 + 0.9 + i * 0.25);
            const cx = X(k.n);
            const cy = Y(k.operacoes);
            const direita = cx < m.esq + w - 150;
            return (
              <motion.g key={`m${i}`} className="bigo-marca" initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.45, delay: quando }}>
                <line className="bigo-marca-linha" x1={cx} x2={cx} y1={cy + 6} y2={m.cima + h} />
                <circle className="bigo-marca-anel" cx={cx} cy={cy} r={6} />
                <text className="bigo-marca-texto" x={direita ? cx + 10 : cx - 10} y={cy - 9} textAnchor={direita ? 'start' : 'end'}>
                  {k.texto}
                </text>
              </motion.g>
            );
          })}

        {/* rótulos das referências que saem pelo topo */}
        {guias
          .filter((g) => g.saiPeloTopo && g.fim[0] > m.esq + 84 && g.fim[0] < m.esq + w - 4)
          .reduce<typeof guias>((lista, g) => (lista.length && g.fim[0] - lista[lista.length - 1].fim[0] < 70 ? lista : [...lista, g]), [])
          .map((g) => (
            <motion.text key={`rt${g.k}`} className="bigo-guia-rotulo" x={g.fim[0] + 4} y={m.cima - 4} initial={animar ? { opacity: 0 } : false} animate={{ opacity: 1 }} transition={{ duration: 0.4, delay: atraso(1.2 + g.i * 0.14) }}>
              {g.nome}
            </motion.text>
          ))}
        {/* rótulos da direita */}
        {rotulos.map((r) => (
          <motion.text
            key={r.chave}
            className={r.forte ? 'bigo-rotulo' : 'bigo-guia-rotulo'}
            x={r.x}
            y={r.y}
            style={r.forte ? { fill: r.cor } : undefined}
            initial={animar ? { opacity: 0 } : false}
            animate={{ opacity: 1 }}
            transition={{ duration: 0.4, delay: atraso(r.forte ? base + 1.1 : 1.2 + r.ref * 0.14) }}
          >
            {r.texto}
          </motion.text>
        ))}
      </svg>
    </div>
  );
}
