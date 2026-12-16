// Uma estrutura do passo a passo (vetor, pilha, fila, lista, árvore, grafo,
// tabela hash, matriz) desenhada com peças que têm identidade: cada peça vem
// do núcleo com uma chave que segue o mesmo valor de um passo para o outro.
// Numa troca, as duas caixas deslizam até o lugar novo; o que entra aparece e
// o que sai some. Com menos movimento, tudo vai direto para o lugar.
import { useMemo } from 'react';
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
type Marca = '' | ' d-nova' | ' d-mudou';

function corpo(p: Peca, marca: Marca) {
  const destaque = cor(p.destaque);
  const w = arred(p.largura);
  const h = arred(p.altura);
  if (p.tipo === 'moldura') return <path d={caminhoMoldura(w, h, p.abertura)} className="d-moldura" strokeLinecap="round" />;
  if (p.tipo === 'caixa') {
    if (p.papel === 'etiqueta') {
      return (
        <>
          <rect width={w} height={h} rx={4} className="d-etiqueta" />
          <text x={w / 2} y={h / 2 + 4} textAnchor="middle" className="d-texto d-pequeno">{p.texto}</text>
        </>
      );
    }
    if (p.papel === 'ponteiro') {
      return (
        <>
          <rect width={w} height={h} rx={7} className="d-caixa" />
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
    const base = p.cor === 'vermelho' ? 'd-no-vermelho' : p.cor === 'preto' ? 'd-no-preto' : 'd-caixa';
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

export function CenaAnimada({ cena, titulo, antes }: { cena: { largura?: number; altura?: number; pecas?: Peca[] }; titulo: string; antes?: CenaDoPasso | null }) {
  const reduzido = useMovimentoReduzido();
  const { novas, mudaram } = useMemo(() => mudancasDaCena(cena, antes), [cena, antes]);
  const w = arred(cena.largura);
  const h = arred(cena.altura);
  const mola = reduzido ? { duration: 0 } : { type: 'spring' as const, stiffness: 260, damping: 30 };
  const suave = reduzido ? { duration: 0 } : { duration: 0.22 };
  const pecas = cena.pecas || [];
  return (
    <svg xmlns="http://www.w3.org/2000/svg" className="desenho-svg" width={w} height={h} viewBox={`0 0 ${w} ${h}`} role="img" aria-label={titulo}>
      <defs>
        <marker id="dPonta" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" orient="auto-start-reverse">
          <path d="M0,0 L10,5 L0,10 Z" className="d-ponta" />
        </marker>
      </defs>
      {/* as linhas embaixo, para as setas não cobrirem os valores */}
      <AnimatePresence initial={false}>
        {pecas.map((p, i) => {
          const chave = p.chave || `p${i}`;
          if (p.tipo === 'linha') {
            const destaque = cor(p.destaque);
            const d = caminho(p.pontos);
            return (
              <motion.path
                key={chave}
                data-chave={chave}
                className="d-linha"
                strokeLinecap="round"
                strokeLinejoin="round"
                style={destaque ? { stroke: destaque, strokeWidth: 3 } : undefined}
                markerEnd={p.seta ? 'url(#dPonta)' : undefined}
                markerStart={p.setaInicio ? 'url(#dPonta)' : undefined}
                initial={{ opacity: 0, d }}
                animate={{ opacity: 1, d }}
                exit={{ opacity: 0, transition: suave }}
                transition={{ d: mola, opacity: suave }}
              />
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
              {corpo(p, novas.has(chave) ? ' d-nova' : mudaram.has(chave) ? ' d-mudou' : '')}
            </motion.g>
          );
        })}
      </AnimatePresence>
    </svg>
  );
}
