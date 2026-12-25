import { APERTO, PESO_DA_FRASE } from './letras';

// O que a cena pede para desenhar, sem saber onde: a tela do navegador, um
// quadro de teste. As cores já vêm resolvidas.
export type Traco =
  | { o: 'ret'; x: number; y: number; w: number; h: number; r: number; c: string | null; a: number; b?: string; bw?: number; tr?: boolean }
  | { o: 'pol'; p: [number, number][]; c: string; a: number }
  | { o: 'cir'; x: number; y: number; r: number; c: string | null; a: number; b?: string; bw?: number; tr?: boolean }
  | { o: 'eli'; x: number; y: number; rx: number; ry: number; g: number; c: string; a: number }
  | { o: 'lin'; p: [number, number][]; c: string; a: number; l: number; tr?: boolean }
  | { o: 'txt'; s: string; x: number; y: number; t: number; f: 'm' | 'o'; w: number; c: string; a: number; al: 'e' | 'c' | 'd' };

// só a frase vem neste peso, e ela é um pouco mais apertada
const aperto = (ctx: CanvasRenderingContext2D, peso: number, tam: number) => {
  if ('letterSpacing' in ctx) ctx.letterSpacing = peso === PESO_DA_FRASE ? `${tam * APERTO}px` : '0px';
};

/** Na letra da frase, `* * *` perde asteriscos: ela junta os vizinhos numa ligadura. Cada um vai sozinho. */
const separados = (s: string) => s.split(/(\*)/).filter(Boolean);

export type Medir = (s: string, tam: number, peso: number) => number;

const FONTES = { m: "'JetBrains Mono Variable', 'JetBrains Mono', ui-monospace, Menlo, Consolas, monospace", o: "Onest, system-ui, -apple-system, 'Segoe UI', sans-serif" };
const ALINHA = { e: 'left', c: 'center', d: 'right' } as const;

/** Espera a letra da cena. Sem ela (outra página, sem internet), a cena usa a letra que houver. */
export const esperarLetras = (): Promise<unknown> => Promise.all(["520 20px Onest", "500 20px 'JetBrains Mono Variable'"].map((f) => document.fonts?.load(f))).catch(() => null);

export function medidor(ctx: CanvasRenderingContext2D): Medir {
  let guardadas = new Map<string, number>();
  // o que foi medido antes de a letra chegar não vale
  void esperarLetras().then(() => (guardadas = new Map()));
  return (s, tam, peso) => {
    // no tamanho em que vai ser escrito: em letra pequena, alguns navegadores arredondam a largura de cada uma
    const k = `${peso}|${tam.toFixed(1)}|${s}`;
    let v = guardadas.get(k);
    if (v === undefined) {
      ctx.font = `${peso} ${tam}px ${FONTES.o}`;
      aperto(ctx, peso, tam);
      v = s.includes('*') ? separados(s).reduce((n, x) => n + ctx.measureText(x).width, 0) : ctx.measureText(s).width;
      if (guardadas.size > 3000) guardadas = new Map();
      guardadas.set(k, v);
    }
    return v;
  };
}

/** Desenha os traços num canvas já na escala da tela. */
export function pintar(ctx: CanvasRenderingContext2D, tracos: Traco[]) {
  // trocar de letra custa mais do que escrever: só quando ela muda
  let letra = '';
  for (const t of tracos) {
    if (t.a <= 0.004) continue;
    ctx.globalAlpha = Math.min(1, t.a);
    if (t.o === 'txt') {
      const desta = `${t.w} ${t.t}px ${FONTES[t.f]}`;
      if (desta !== letra) {
        ctx.font = letra = desta;
        aperto(ctx, t.w, t.t);
      }
      ctx.textAlign = ALINHA[t.al];
      ctx.textBaseline = 'alphabetic';
      ctx.fillStyle = t.c;
      if (t.f === 'o' && t.s.includes('*')) {
        const ps = separados(t.s).map((x) => [x, ctx.measureText(x).width] as const);
        const w = ps.reduce((n, [, l]) => n + l, 0);
        let x = t.x - (t.al === 'c' ? w / 2 : t.al === 'd' ? w : 0);
        ctx.textAlign = 'left';
        for (const [y, l] of ps) (ctx.fillText(y, x, t.y), (x += l));
        continue;
      }
      ctx.fillText(t.s, t.x, t.y);
      continue;
    }
    ctx.beginPath();
    if (t.o === 'ret' && t.b && t.c && !t.tr && t.a >= 1 && t.w > 8 && t.h > 8) {
      // a borda e o miolo cheios, um dentro do outro: o mesmo desenho do traço em volta, por dois terços do tempo
      const m = (t.bw || 1) / 2;
      const r = Math.max(0, Math.min(t.r, t.w / 2, t.h / 2));
      ctx.roundRect(t.x - m, t.y - m, t.w + 2 * m, t.h + 2 * m, r + m);
      ctx.fillStyle = t.b;
      ctx.fill();
      ctx.beginPath();
      ctx.roundRect(t.x + m, t.y + m, t.w - 2 * m, t.h - 2 * m, Math.max(0, r - m));
      ctx.fillStyle = t.c;
      ctx.fill();
      continue;
    }
    if (t.o === 'ret') ctx.roundRect(t.x, t.y, Math.max(0, t.w), Math.max(0, t.h), Math.max(0, Math.min(t.r, t.w / 2, t.h / 2)));
    else if (t.o === 'cir') ctx.arc(t.x, t.y, Math.max(0, t.r), 0, 7);
    else if (t.o === 'eli') ctx.ellipse(t.x, t.y, Math.max(0, t.rx), Math.max(0, t.ry), t.g, 0, 7);
    else {
      t.p.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
      if (t.o === 'pol') ctx.closePath();
    }
    if (t.o === 'lin') {
      ctx.lineCap = ctx.lineJoin = 'round';
      ctx.lineWidth = t.l;
      ctx.strokeStyle = t.c;
      ctx.setLineDash(t.tr ? [t.l * 2.5, t.l * 3] : []);
      ctx.stroke();
      ctx.setLineDash([]);
      continue;
    }
    if (t.c) {
      ctx.fillStyle = t.c;
      ctx.fill();
    }
    if ((t.o === 'ret' || t.o === 'cir') && t.b) {
      ctx.lineWidth = t.bw || 1;
      ctx.strokeStyle = t.b;
      if (t.tr) ctx.setLineDash([5, 5]);
      ctx.stroke();
      if (t.tr) ctx.setLineDash([]);
    }
  }
  ctx.globalAlpha = 1;
}
