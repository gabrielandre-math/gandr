// O editor no telefone: uma parte por vez na tela inteira (código, enunciado, saída, passos), uma barra embaixo
// para trocar e uma fileira de teclas de código em cima do teclado do aparelho, como nas IDEs de celular.
import { useEffect, useSyncExternalStore } from 'react';

/** Telefone em pé ou deitado. O tablet fica com o editor em cima dos painéis. */
export const TELEFONE = '(max-width: 640px), (max-height: 480px) and (pointer: coarse)';
const consulta = window.matchMedia(TELEFONE);
const toque = window.matchMedia('(pointer: coarse)');

export const ehTelefone = () => consulta.matches;
/** Tela de toque sem mouse, ou telefone: as teclas de código aparecem. */
export const semTeclado = () => consulta.matches || toque.matches;

function useConsulta(m: MediaQueryList) {
  return useSyncExternalStore(
    (avisar) => {
      m.addEventListener('change', avisar);
      return () => m.removeEventListener('change', avisar);
    },
    () => m.matches,
  );
}

export const useTelefone = () => useConsulta(consulta);
export const useToque = () => useConsulta(toque);

/**
 * O pedaço da tela que sobra com o teclado do aparelho aberto. O iPhone não encolhe a página: ele a empurra para
 * cima. Aqui a altura e o começo do que se vê viram variáveis do CSS, e o editor ocupa só essa parte.
 */
export function useAreaVisivel(ligado: boolean) {
  useEffect(() => {
    const v = window.visualViewport;
    const raiz = document.documentElement;
    if (!ligado || !v) return;
    const medir = () => {
      // com a pinça aberta quem manda é o zoom da pessoa
      if (v.scale > 1.01) return;
      raiz.style.setProperty('--tela-altura', `${Math.round(v.height)}px`);
      raiz.style.setProperty('--tela-topo', `${Math.round(v.offsetTop)}px`);
    };
    medir();
    v.addEventListener('resize', medir);
    v.addEventListener('scroll', medir);
    return () => {
      v.removeEventListener('resize', medir);
      v.removeEventListener('scroll', medir);
      raiz.style.removeProperty('--tela-altura');
      raiz.style.removeProperty('--tela-topo');
    };
  }, [ligado]);
}

/**
 * O iPhone aumenta a página quando o campo tocado tem letra menor que 16 px, e a tela fica torta. Só nele, a página
 * não aumenta sozinha; a pinça da pessoa continua valendo (o Safari ignora o limite para ela).
 */
export function semZoomSozinho() {
  const iphone = /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  const meta = document.querySelector('meta[name=viewport]');
  if (iphone && meta) meta.setAttribute('content', `${meta.getAttribute('content')}, maximum-scale=1`);
}
