// Dois mascotes na mesma cena: um repara no outro, empurra, joga uma bolinha,
// bate na mão. Cada um continua no próprio canvas; aqui está só a combinação.
import type { Mascote } from './motor';

const meio = (m: Mascote) => { const r = m.canvas.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; };
const espera = (s: number) => new Promise<void>((f) => setTimeout(f, s * 1000));
/** Para que lado `a` tem de olhar para ver `b`. */
const rumo = (a: Mascote, b: Mascote) => (meio(b).x >= meio(a).x ? 1 : -1);

/** Os dois se olham. Devolve quem desfaz. */
export function seOlham(a: Mascote, b: Mascote) {
  a.olharPara(b.canvas.getBoundingClientRect()); b.olharPara(a.canvas.getBoundingClientRect());
  return () => { a.olhar(); b.olhar(); };
}
/** `a` cumprimenta, `b` repara um instante depois e responde. */
export async function seCumprimentam(a: Mascote, b: Mascote) {
  const solta = seOlham(a, b);
  a.gesto('cumprimenta'); await espera(0.7); b.gesto('surpreso'); await espera(0.75); b.gesto('cumprimenta'); await espera(2.2); solta();
}
/** `a` empurra `b`, que escorrega um pouco, resiste e volta para o lugar. */
export async function empurra(a: Mascote, b: Mascote, px = 26) {
  const l = rumo(a, b), solta = seOlham(a, b);
  const ra = a.canvas.getBoundingClientRect(), rb = b.canvas.getBoundingClientRect(), pa = a.apoios(), pb = b.apoios(), vao = l > 0 ? rb.left + pb.esquerda.x - ra.left - pa.direita.x : ra.left + pa.esquerda.x - rb.left - pb.direita.x;
  a.encosta(b);
  if (vao > 6) await a.ir(l * vao); // chega até encostar
  await a.fazer('empurrar', 0.5, { lado: l, forca: 0.5 });
  void b.fazer('levar', 0.8, { lado: -l }, { x: l * px, y: 0 });
  await a.fazer('empurrar', 1, { lado: l }, { x: l * px * 0.6, y: 0 });
  b.gesto('confuso'); a.gesto('orgulhoso'); await espera(1.4);
  await Promise.all([b.ir(-l * px), a.ir(-l * (px * 0.6 + Math.max(0, vao)))]); a.encosta(null); solta();
}
/** A bolinha sai de um, faz um arco e cai no outro, que a manda de volta. */
export async function jogaBolinha(a: Mascote, b: Mascote, vezes = 2) {
  const pai = a.canvas.offsetParent as HTMLElement | null, solta = seOlham(a, b);
  if (!pai) return solta();
  const d = Math.max(8, a.canvas.clientHeight * 0.09), bola = document.createElement('i');
  bola.style.cssText = `position:absolute;left:0;top:0;width:${d}px;height:${d}px;border-radius:50%;pointer-events:none`; pai.append(bola);
  const alto = (m: Mascote) => { const p = pai.getBoundingClientRect(), r = m.canvas.getBoundingClientRect(), t = m.apoios().topo; return { x: r.left - p.left + t.x - d / 2, y: r.top - p.top + t.y - d * 1.4 }; };
  for (let i = 0; i < vezes; i++) {
    const [de, para] = i % 2 ? [b, a] : [a, b]; bola.style.background = `rgb(${de.tintaAgora.join()})`;
    void de.fazer('largar', 0.75, { peso: 0.25 }); await espera(0.26);
    const p = alto(de), q = alto(para), h = Math.max(46, Math.abs(q.x - p.x) * 0.45);
    const quadros = Array.from({ length: 17 }, (_, k) => { const u = k / 16; return { transform: `translate(${p.x + (q.x - p.x) * u}px,${p.y + (q.y - p.y) * u - 4 * h * u * (1 - u)}px)` }; });
    if (typeof bola.animate === 'function') await bola.animate(quadros, { duration: 620, fill: 'forwards' }).finished; else await espera(0.62);
    await para.fazer('pegar', 0.5, { peso: 0.25 }); para.acao(null);
  }
  bola.remove(); a.gesto('comemora'); b.gesto('comemora'); await espera(1.6); solta();
}
/** Pulam juntos e se encostam lá em cima. */
export async function seBatem(a: Mascote, b: Mascote) {
  const l = rumo(a, b), vao = Math.max(0, Math.abs(meio(b).x - meio(a).x) - (a.canvas.clientWidth + b.canvas.clientWidth) * 0.28) / 2, solta = seOlham(a, b); a.encosta(b);
  await Promise.all([a.fazer('saltar', 0.8, { lado: l }, { x: l * vao, y: 0, alto: 34 }), b.fazer('saltar', 0.8, { lado: -l }, { x: -l * vao, y: 0, alto: 34 })]);
  a.gesto('comemora'); b.gesto('comemora'); await espera(2.4);
  await Promise.all([a.ir(-l * vao), b.ir(l * vao)]); a.encosta(null); solta();
}
