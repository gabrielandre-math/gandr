// Uma estrutura do passo a passo (vetor, pilha, fila, lista, árvore, grafo,
// tabela hash, matriz) desenhada com peças que têm identidade: cada peça vem
// do núcleo com uma chave que segue o mesmo valor de um passo para o outro.
// Numa troca, as duas caixas deslizam até o lugar novo; o que entra aparece e
// o que sai some. Com menos movimento, tudo vai direto para o lugar.
import { Fragment, useMemo } from 'react';
import { motion, AnimatePresence } from 'motion/react';
import { useMovimentoReduzido } from '../movimento';
import { mudancasDaCena, type CenaDoPasso } from './mudancasDaCena';

interface Peca {
  tipo: 'caixa' | 'circulo' | 'linha' | 'texto' | 'moldura';
  chave?: string;
  x?: number;
  y?: number;
  largura?: number;
  altura?: number;
  cx?: number;
  cy?: number;
  r?: number;
  pontos?: [number, number][];
  texto?: string;
  papel?: string;
  cor?: string;
  destaque?: string;
  /** O que o passo fez com a peça: lida, escrita ou passada. */
  uso?: string;
  seta?: boolean;
  setaInicio?: boolean;
  ancora?: string;
  pequeno?: boolean;
  ativo?: boolean;
  abertura?: string;
}

const arred = (x: unknown) => Math.round(Number(x) * 10) / 10 || 0;
const cor = (c: unknown) => (typeof c === 'string' && /^#[0-9a-fA-F]{3,8}$/.test(c) ? c : null);

/** O caminho de uma linha; o núcleo manda sempre o mesmo número de pontos para a mesma chave. */
const caminho = (pontos: [number, number][] = []) => pontos.map(([x, y], i) => `${i ? 'L' : 'M'}${arred(x)},${arred(y)}`).join(' ');

/**
 * A ponta de uma seta, no fim da linha. É um desenho à parte, e não um
 * `marker`: no Safari o marcador some quando a linha muda de lugar.
 */
function ponta(pontos: [number, number][] = []) {
  if (pontos.length < 2) return '';
  const [x, y] = pontos[pontos.length - 1];
  let k = pontos.length - 2;
  while (k > 0 && pontos[k][0] === x && pontos[k][1] === y) k--;
  const a = Math.atan2(y - pontos[k][1], x - pontos[k][0]);
  const [c, s] = [Math.cos(a), Math.sin(a)];
  const lado = (t: number) => `${arred(x - 8 * c - t * s)},${arred(y - 8 * s + t * c)}`;
  return `M${arred(x)},${arred(y)} L${lado(3.6)} L${lado(-3.6)} Z`;
}

/** A moldura da estrutura: o copo da pilha ("cima"), o tubo da fila ("lados") ou um retângulo. */
function caminhoMoldura(l: number, a: number, abertura?: string) {
  const r = Math.min(12, l / 2, a / 2);
  if (abertura === 'cima') return `M0,0 L0,${a - r} A${r},${r} 0 0 0 ${r},${a} L${l - r},${a} A${r},${r} 0 0 0 ${l},${a - r} L${l},0`;
  if (abertura === 'lados') return `M0,0 L${l},0 M0,${a} L${l},${a}`;
  return `M${r},0 L${l - r},0 A${r},${r} 0 0 1 ${l},${r} L${l},${a - r} A${r},${r} 0 0 1 ${l - r},${a} L${r},${a} A${r},${r} 0 0 1 0,${a - r} L0,${r} A${r},${r} 0 0 1 ${r},0 Z`;
}

/** A classe da caixa de um valor pelo papel (valor, ativo, livre) e o destaque. */
function classeDaCaixa(papel: string | undefined, destaque: string | null) {
  if (destaque) return papel === 'livre' ? 'd-destaque d-livre' : 'd-destaque';
  if (papel === 'ativo') return 'd-ativo';
  if (papel === 'livre') return 'd-livre';
  return 'd-caixa';
}

/** A marca do passo: o valor que entrou (verde) ou o que mudou de valor ou de lugar. */
type Marca = string;

function corpo(p: Peca, marca: Marca) {
  const destaque = cor(p.destaque);
  const w = arred(p.largura);
  const h = arred(p.altura);
  if (p.tipo === 'moldura') return <path d={caminhoMoldura(w, h, p.abertura)} className={`d-moldura${marca}`} strokeLinecap="round" />;
  if (p.tipo === 'caixa') {
    if (p.papel === 'etiqueta') {
      return (
        <>
          <rect width={w} height={h} rx={4} className="d-etiqueta" />
          <text x={w / 2} y={h / 2 + 4} textAnchor="middle" className={`d-texto d-pequeno d-peso${marca}`}>{p.texto}</text>
        </>
      );
    }
    if (p.papel === 'ponteiro') {
      return (
        <>
          <rect width={w} height={h} rx={7} className={`d-caixa${marca}`} />
          <circle cx={w / 2} cy={h / 2} r={3} className="d-ponto" />
        </>
      );
    }
    return (
      <>
        <rect width={w} height={h} rx={7} className={classeDaCaixa(p.papel, destaque) + marca} style={destaque ? { fill: destaque } : undefined} />
        {p.texto ? (
          <text x={w / 2} y={h / 2 + 4.5} textAnchor="middle" className={`d-texto d-valor${destaque ? ' d-sobre-destaque' : ''}`}>{p.texto}</text>
        ) : null}
      </>
    );
  }
  if (p.tipo === 'circulo') {
    const base = p.cor === 'vermelho' ? 'd-no-vermelho' : p.cor === 'preto' ? 'd-no-preto' : p.papel === 'livre' ? 'd-livre' : 'd-caixa';
    const classe = destaque ? (p.cor ? `${base} d-com-destaque` : 'd-destaque') : base;
    const estilo = destaque ? (p.cor ? { stroke: destaque, strokeWidth: 3.5 } : { fill: destaque }) : undefined;
    const tinta = p.cor ? ' d-claro' : destaque ? ' d-sobre-destaque' : '';
    return (
      <>
        <circle r={arred(p.r)} className={classe + marca} style={estilo} />
        <text y={4.5} textAnchor="middle" className={`d-texto d-valor${tinta}`}>{p.texto}</text>
      </>
    );
  }
  const ancora = p.ancora === 'middle' || p.ancora === 'end' ? p.ancora : 'start';
  return <text textAnchor={ancora} className={`d-texto${p.ativo ? ' d-rotulo' : p.pequeno ? ' d-pequeno' : ''}`}>{p.texto}</text>;
}

/** Onde a peça fica (o canto da caixa, o centro do círculo, a base do texto). */
function lugar(p: Peca) {
  if (p.tipo === 'circulo') return { x: arred(p.cx), y: arred(p.cy) };
  return { x: arred(p.x), y: arred(p.y) };
}

export function CenaAnimada({ cena, titulo, antes, deNos = false, ligasNovas = false, entrou }: { cena: { largura?: number; altura?: number; pecas?: Peca[] }; titulo: string; antes?: CenaDoPasso | null; deNos?: boolean; ligasNovas?: boolean; entrou?: string }) {
  const reduzido = useMovimentoReduzido();
  const { novas, mudaram } = useMemo(() => mudancasDaCena(cena, antes, deNos), [cena, antes, deNos]);
  // num grafo, a ligação que não havia no passo anterior também é uma novidade
  const ligasDeAntes = useMemo(() => (ligasNovas && antes ? new Set((antes.pecas || []).filter((p) => p.tipo === 'linha').map((p) => p.chave)) : null), [antes, ligasNovas]);
  const w = arred(cena.largura);
  const h = arred(cena.altura);
  const mola = reduzido ? { duration: 0 } : { type: 'spring' as const, stiffness: 260, damping: 30 };
  const suave = reduzido ? { duration: 0 } : { duration: 0.22 };
  const pecas = cena.pecas || [];
  return (
    <svg xmlns="http://www.w3.org/2000/svg" className="desenho-svg" width={w} height={h} viewBox={`0 0 ${w} ${h}`} role="img" aria-label={titulo}>
      {/* as linhas embaixo, para as setas não cobrirem os valores */}
      <AnimatePresence initial={false}>
        {pecas.map((p, i) => {
          const chave = p.chave || `p${i}`;
          if (p.tipo === 'linha') {
            const destaque = cor(p.destaque);
            const d = caminho(p.pontos);
            const uso = ligasDeAntes && !ligasDeAntes.has(chave) ? ' d-escrita' : p.uso ? ` d-${p.uso}` : '';
            const movimento = { exit: { opacity: 0, transition: suave }, transition: { d: mola, opacity: suave } };
            const pontas = [p.seta && ponta(p.pontos), p.setaInicio && ponta([...(p.pontos || [])].reverse())];
            return (
              <Fragment key={chave}>
                <motion.path
                  data-chave={chave}
                  className={`d-linha${uso}`}
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  style={destaque ? { stroke: destaque, strokeWidth: 3 } : undefined}
                  initial={{ opacity: 0, d }}
                  animate={{ opacity: 1, d }}
                  {...movimento}
                />
                {pontas.map((t, k) => t && <motion.path key={k} className={`d-ponta${uso}`} style={destaque ? { fill: destaque } : undefined} initial={{ opacity: 0, d: t }} animate={{ opacity: 1, d: t }} {...movimento} />)}
              </Fragment>
            );
          }
          return null;
        })}
        {pecas.map((p, i) => {
          if (p.tipo === 'linha') return null;
          const chave = p.chave || `p${i}`;
          const { x, y } = lugar(p);
          return (
            <motion.g
              key={chave}
              data-chave={chave}
              data-x={x}
              data-y={y}
              initial={{ opacity: 0, x, y }}
              animate={{ opacity: 1, x, y }}
              exit={{ opacity: 0, transition: suave }}
              transition={{ x: mola, y: mola, opacity: suave }}
            >
              {corpo(p, novas.has(chave) || chave === entrou ? ' d-nova' : mudaram.has(chave) ? ' d-mudou' : p.uso ? ` d-${p.uso}` : '')}
            </motion.g>
          );
        })}
      </AnimatePresence>
    </svg>
  );
}
