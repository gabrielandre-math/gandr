// Pinça do trackpad no Safari e no WKWebView do app no macOS.
//
// O Chrome e o Firefox mandam a pinça como roda com ctrlKey, e cada lousa já trata esse caso.
// O WebKit do macOS manda gesturestart, gesturechange e gestureend, com a escala acumulada desde o
// começo do gesto em `scale`. Sem ouvir esses eventos a pinça não faz nada dentro do app.

type EventoGesto = Event & { scale?: number; clientX?: number; clientY?: number };

export interface Pinca {
  /** Diz se a pinça vale agora (por exemplo, só quando há desenho). */
  pode?: () => boolean;
  /** Chamada no começo do gesto, para guardar a vista de partida. */
  comecar: () => void;
  /** Escala total desde o começo do gesto e o ponto, relativo à caixa, que fica parado. */
  ampliar: (escala: number, x: number, y: number) => void;
}

/** Liga a pinça do WebKit no elemento. Devolve quem desliga e quem diz se há gesto em curso. */
export function ouvirPinca(el: HTMLElement, p: Pinca): { desligar: () => void; ativa: () => boolean } {
  let ativa = false;
  let ponto = { x: 0, y: 0 };

  const pontoDo = (e: EventoGesto) => {
    const r = el.getBoundingClientRect();
    if (typeof e.clientX !== 'number' || typeof e.clientY !== 'number') return { x: r.width / 2, y: r.height / 2 };
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };

  const inicio = (ev: Event) => {
    if (p.pode && !p.pode()) return;
    ev.preventDefault();
    ativa = true;
    ponto = pontoDo(ev as EventoGesto);
    p.comecar();
  };
  const muda = (ev: Event) => {
    if (!ativa) return;
    ev.preventDefault();
    const e = ev as EventoGesto;
    const escala = e.scale && Number.isFinite(e.scale) && e.scale > 0 ? e.scale : 1;
    // O dedo pode andar durante a pinça: o ponto parado acompanha o cursor.
    if (typeof e.clientX === 'number') ponto = pontoDo(e);
    p.ampliar(escala, ponto.x, ponto.y);
  };
  const fim = (ev: Event) => {
    if (!ativa) return;
    ev.preventDefault();
    ativa = false;
  };

  const opcoes: AddEventListenerOptions = { passive: false };
  el.addEventListener('gesturestart', inicio, opcoes);
  el.addEventListener('gesturechange', muda, opcoes);
  el.addEventListener('gestureend', fim, opcoes);
  return {
    desligar: () => {
      el.removeEventListener('gesturestart', inicio);
      el.removeEventListener('gesturechange', muda);
      el.removeEventListener('gestureend', fim);
    },
    ativa: () => ativa,
  };
}
