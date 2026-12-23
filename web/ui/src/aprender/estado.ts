// Estado do Aprender, separado do estado do editor: se está aberto, a página e a seção.
import { create } from 'zustand';

const CHAVE = 'gandr.aprender.pagina';

function paginaGuardada() {
  try {
    return localStorage.getItem(CHAVE) || '';
  } catch {
    return '';
  }
}

export interface EstadoAprender {
  aberto: boolean;
  /** Id do tópico ("22-classes") ou do capítulo ("livro/14-classes-e-objetos"). */
  pagina: string;
  /** Seção para rolar até ela depois de abrir. */
  secao: string;
  /** Cada pedido de rolagem ganha um número, para o mesmo destino rolar de novo. */
  pedido: number;
}

export const useAprender = create<EstadoAprender>(() => ({ aberto: false, pagina: paginaGuardada(), secao: '', pedido: 0 }));

let bloqueado = false;

/** Na prova o Aprender fica fechado até a página recarregar. */
export function bloquearAprender(sim: boolean) {
  bloqueado = sim;
  if (sim) useAprender.setState({ aberto: false });
}

export function abrirAprender(pagina?: string, secao = '') {
  if (bloqueado) return;
  const atual = useAprender.getState();
  useAprender.setState({ aberto: true, pagina: pagina ?? atual.pagina, secao, pedido: atual.pedido + 1 });
  if (pagina) guardar(pagina);
}

export function irPara(pagina: string, secao = '') {
  useAprender.setState((s) => ({ pagina, secao, pedido: s.pedido + 1 }));
  guardar(pagina);
}

export function fecharAprender() {
  useAprender.setState({ aberto: false });
}

function guardar(pagina: string) {
  try {
    localStorage.setItem(CHAVE, pagina);
  } catch {
    /* sem armazenamento: só não lembra */
  }
}
