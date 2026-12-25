// Um mascote por vez: quando dois estão na tela, fica o que chegou por último,
// que é o da janela ou do aviso na frente. O outro some e volta depois.
import { useEffect, useSyncExternalStore } from 'react';

interface Lugar { firme: boolean }
let cena: Lugar[] = [];
const avisos = new Set<() => void>();
const mudou = () => avisos.forEach((f) => f());
const ouvir = (f: () => void) => (avisos.add(f), () => void avisos.delete(f));

/** Os firmes (o do Explicar e a escolha nas Preferências) não cedem o lugar. */
export const novoLugar = (firme = false): Lugar => ({ firme });
const daFrente = () => cena.filter((l) => l.firme).concat(cena.slice(-1))[0];
export function entrar(l: Lugar) {
  if (cena.includes(l)) return;
  cena = [...cena, l];
  mudou();
}
export function sair(l: Lugar) {
  if (!cena.includes(l)) return;
  cena = cena.filter((x) => x !== l);
  mudou();
}
/** Há outro mascote na frente deste. */
export const useAtras = (l: Lugar) => useSyncExternalStore(ouvir, () => { const f = daFrente(); return !!f && f !== l; });
/** Posto na tela junto com um mascote que não cede o lugar. */
export function Firme() {
  useEffect(() => { const l = novoLugar(true); entrar(l); return () => sair(l); }, []);
  return null;
}
/** Já tem na tela um que não cede o lugar. */
export const temFirme = () => cena.some((l) => l.firme);
