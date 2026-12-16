// Uma estrutura do passo a passo (vetor, pilha, fila, lista, árvore, grafo,
// tabela hash, matriz) desenhada com peças que têm identidade: cada peça vem
// do núcleo com uma chave que segue o mesmo valor de um passo para o outro.
// Numa troca, as duas caixas deslizam até o lugar novo; o que entra aparece e
// o que sai some. Com menos movimento, tudo vai direto para o lugar.
import { motion, AnimatePresence } from 'motion/react';
import { useMovimentoReduzido } from '../movimento';

interface Peca {
  tipo: 'caixa' | 'circulo' | 'linha' | 'texto';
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
}

const arred = (x: unknown) => Math.round(Number(x) * 10) / 10 || 0;
const cor = (c: unknown) => (typeof c === 'string' && /^#[0-9a-fA-F]{3,8}$/.test(c) ? c : null);

/** O caminho de uma linha; o núcleo manda sempre o mesmo número de pontos para a mesma chave. */
const caminho = (pontos: [number, number][] = []) => pontos.map(([x, y], i) => `${i ? 'L' : 'M'}${arred(x)},${arred(y)}`).join(' ');

function corpo(p: Peca) {
  const destaque = cor(p.destaque);
  const w = arred(p.largura);
  const h = arred(p.altura);
  if (p.tipo === 'caixa') {
    if (p.papel === 'etiqueta') {
      return (
        <>
          <rect width={w} height={h} rx={3} className="d-etiqueta" />
          <text x={w / 2} y={h / 2 + 4} textAnchor="middle" className="d-texto d-pequeno">{p.texto}</text>
        </>
      );
    }
    if (p.papel === 'ponteiro') {
      return (
        <>
          <rect width={w} height={h} className="d-caixa" />
          <circle cx={w / 2} cy={h / 2} r={3} className="d-ponto" />
        </>
      );
    }
    return (
      <>
        <rect width={w} height={h} rx={2} className={`d-caixa${destaque ? ' d-destaque' : ''}`} style={destaque ? { fill: destaque } : undefined} />
        {p.texto ? (
          <text x={w / 2} y={h / 2 + 4.5} textAnchor="middle" className={`d-texto${destaque ? ' d-sobre-destaque' : ''}`}>{p.texto}</text>
        ) : null}
      </>
    );
  }
  if (p.tipo === 'circulo') {
    const classe = p.cor === 'vermelho' ? 'd-no-vermelho' : p.cor === 'preto' ? 'd-no-preto' : 'd-caixa';
    const estilo = destaque ? (p.cor ? { stroke: destaque, strokeWidth: 3.5 } : { fill: destaque }) : undefined;
    const tinta = p.cor ? ' d-claro' : destaque ? ' d-sobre-destaque' : '';
    return (
      <>
        <circle r={arred(p.r)} className={classe} style={estilo} />
        <text y={4.5} textAnchor="middle" className={`d-texto${tinta}`}>{p.texto}</text>
      </>
    );
  }
  const ancora = p.ancora === 'middle' || p.ancora === 'end' ? p.ancora : 'start';
  return <text textAnchor={ancora} className={`d-texto${p.pequeno ? ' d-pequeno' : ''}`}>{p.texto}</text>;
}

/** Onde a peça fica (o canto da caixa, o centro do círculo, a base do texto). */
function lugar(p: Peca) {
  if (p.tipo === 'circulo') return { x: arred(p.cx), y: arred(p.cy) };
  return { x: arred(p.x), y: arred(p.y) };
}

export function CenaAnimada({ cena, titulo }: { cena: { largura?: number; altura?: number; pecas?: Peca[] }; titulo: string }) {
  const reduzido = useMovimentoReduzido();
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
              {corpo(p)}
            </motion.g>
          );
        })}
      </AnimatePresence>
    </svg>
  );
}
