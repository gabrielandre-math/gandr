// Menos movimento: o pedido do sistema ou a preferência Reduzir animações.
// O MotionConfig (App.tsx) já tira as animações de posição e escala; este
// gancho serve às animações de atributos do SVG (caminhos, larguras), que ele
// não alcança.
import { useReducedMotion } from 'motion/react';
import { useEstado } from './estado';

export function useMovimentoReduzido() {
  const sistema = useReducedMotion();
  const preferencia = useEstado((s) => s.preferencias.reduzirAnimacoes);
  return preferencia || !!sistema;
}
