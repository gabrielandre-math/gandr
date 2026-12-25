// O mascote dentro do React: um canvas que nasce, muda e some junto com a tela.
import { useEffect, useRef, type RefObject } from 'react';
import { useEstado } from '../../estado';
import { Mascote, reduzirMascotes, rostoDe, type Opcoes } from './motor';
import type { Expressao } from './jeitos';
import type { Quem } from './formas';

const SOBRA: [number, number] = [0.22, 0.4];
const LUGAR = { left: `${-SOBRA[0] * 100}%`, width: `${100 + 200 * SOBRA[0]}%`, height: `${100 + 100 * SOBRA[1]}%` };

export function MascoteVivo({ quem, alca, className, ...op }: Omit<Opcoes, 'quem'> & { quem: Quem; alca?: RefObject<Mascote | null>; className?: string }) {
  const tela = useRef<HTMLCanvasElement>(null);
  const meu = useRef<Mascote | null>(null);
  const reduzir = useEstado((s) => s.preferencias.reduzirAnimacoes);
  useEffect(() => reduzirMascotes(reduzir), [reduzir]);
  useEffect(() => {
    const m = (meu.current = new Mascote(tela.current!, { quem, sobra: SOBRA, ...op }));
    if (alca) alca.current = m;
    return () => {
      m.destruir();
      if (alca?.current === m) alca.current = null;
    };
  }, []);
  useEffect(() => void meu.current?.trocar(quem), [quem]);
  return <span className={`mascote ${className ?? ''}`} aria-hidden><canvas ref={tela} style={LUGAR} /></span>;
}

export const Rosto = ({ quem, expressao = 'parado', lado = 34 }: { quem: Quem; expressao?: Expressao; lado?: number }) => <img className="mascote-rosto" src={rostoDe(quem, expressao)} alt="" width={lado} height={lado} />;
