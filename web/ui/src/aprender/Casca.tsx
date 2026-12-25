// Ponto de entrada do Aprender no App: F1 abre, o leitor só é baixado na primeira vez que abre, e os
// atalhos do editor (rodar, salvar, F8) ficam quietos enquanto ele está na frente.
import { lazy, Suspense, useEffect } from 'react';
import { AnimatePresence } from 'motion/react';
import { useAprender, abrirAprender } from './estado';
import './aprender.css';

const Aprender = lazy(() => import('./Aprender'));

/** Baixa o leitor antes do clique (ao passar o mouse no botão). */
export const prepararAprender = () => void import('./Aprender');

export function CascaAprender() {
  const aberto = useAprender((s) => s.aberto);
  // as barras de rolagem do editor, que alguns sistemas desenham por cima de tudo, somem junto com ele
  useEffect(() => {
    document.documentElement.toggleAttribute('data-aprender', aberto);
  }, [aberto]);
  useEffect(() => {
    const caixa = document.body.appendChild(document.createElement('div'));
    caixa.style.cssText = 'position:absolute;visibility:hidden;width:50px;height:50px;overflow:scroll';
    document.documentElement.toggleAttribute('data-barra-por-cima', caixa.offsetWidth === caixa.clientWidth);
    caixa.remove();
  }, []);
  useEffect(() => {
    const aoTeclar = (e: KeyboardEvent) => {
      if (e.key === 'F1' && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault();
        e.stopPropagation();
        if (!useAprender.getState().aberto) abrirAprender();
        return;
      }
      if (!useAprender.getState().aberto) return;
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if ((mod && (e.key === 'Enter' || k === 's')) || e.key === 'F8' || (e.shiftKey && e.altKey && (k === 'f' || e.code === 'KeyF'))) {
        if (mod && k === 's') e.preventDefault();
        e.stopPropagation();
      }
    };
    window.addEventListener('keydown', aoTeclar, true);
    return () => window.removeEventListener('keydown', aoTeclar, true);
  }, []);
  return (
    <Suspense fallback={null}>
      <AnimatePresence>{aberto && <Aprender key="aprender" />}</AnimatePresence>
    </Suspense>
  );
}
