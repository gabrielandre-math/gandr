// O mascote nas outras telas do editor: a tela vazia, o fim de um capítulo, o
// exercício resolvido. Isto só decide se ele aparece. O desenho baixa à parte,
// e a tela não espera por ele.
import { lazy, Suspense, type ReactNode } from 'react';
import { useEstado } from '../../estado';
import type { Expressao } from './jeitos';
import './aqui.css';

const EmCena = lazy(() => import('./EmCena'));

export interface PropsAqui {
  /** Altura e largura, em pixels. */
  lado?: number;
  /** O que ele faz ao aparecer. */
  gesto?: Expressao;
  /** Como ele fica depois. */
  humor?: Expressao;
  /** Muda quando o gesto deve tocar de novo. */
  vez?: unknown;
  /** Mostra embaixo o nome que o aluno deu. */
  comNome?: boolean;
  className?: string;
}
/** `reserva` é o que fica no lugar dele quando a pessoa desligou o mascote ou está numa prova. */
export function MascoteAqui({ reserva = null, depoisDaProva, ...cena }: PropsAqui & { reserva?: ReactNode; depoisDaProva?: boolean }) {
  const ligado = useEstado((s) => s.preferencias.mascoteNoEditor);
  // em prova, nada se mexe na tela
  const emProva = useEstado((s) => !!s.exercicio?.modo_prova || (!!s.prova && s.prova.situacao !== 'terminou'));
  if (!ligado || (emProva && !depoisDaProva)) return <>{reserva}</>;
  const { lado = 96 } = cena;
  return (
    <Suspense fallback={<span className="mascote-aqui" style={{ width: lado, height: lado }} aria-hidden />}>
      <EmCena {...cena} lado={lado} />
    </Suspense>
  );
}
