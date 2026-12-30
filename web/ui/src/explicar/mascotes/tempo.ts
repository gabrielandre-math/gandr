// As curvas de tempo das atuações: poses com hora marcada e o caminho de uma até a outra.
export const PI = Math.PI, seno = Math.sin, cosseno = Math.cos;
export const entre = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
/** O caminho até a pose: macio, saindo rápido, chegando rápido, passando do ponto e voltando, reto ou de uma vez. */
export type Caminho = 's' | 'o' | 'i' | 'b' | 'l' | 'h';
const CAMINHOS: Record<Caminho, (u: number) => number> = {
  s: (u) => u * u * (3 - 2 * u),
  o: (u) => 1 - (1 - u) ** 3,
  i: (u) => u * u * u,
  b: (u) => 1 + 2.9 * (u - 1) ** 3 + 1.9 * (u - 1) ** 2,
  l: (u) => u,
  h: (u) => (u < 1 ? 0 : 1),
};
/** O valor em `t`: cada pose diz a hora em que chega, quanto vale e por qual caminho. */
export function k(t: number, ...ps: [number, number, Caminho?][]): number {
  if (t <= ps[0][0]) return ps[0][1];
  for (let i = 1; i < ps.length; i++) {
    const [b, v, c = 's'] = ps[i];
    if (t < b) { const [a, w] = ps[i - 1]; return w + (v - w) * CAMINHOS[c]((t - a) / (b - a)); }
  }
  return ps[ps.length - 1][1];
}
/** Um voo: sai do chão em `a`, cai em `a + d` e chega a 1 no alto. */
export const voo = (t: number, a: number, d: number) => { const u = (t - a) / d; return u > 0 && u < 1 ? 4 * u * (1 - u) : 0; };
/** De 0 a 1 entre `a` e `b`, devagar nas pontas. */
export const vai = (t: number, a: number, b: number) => { const u = entre((t - a) / (b - a), 0, 1); return u * u * (3 - 2 * u); };
/** Ligado entre `a` e `b`, com a entrada e a saída macias. */
export const dura = (t: number, a: number, b: number, e = 0.16) => vai(t, a, a + e) * (1 - vai(t, b - e, b));
/** Um balanço que perde força. */
export const treme = (t: number, hz: number, freio: number) => (t > 0 ? seno(t * hz * 2 * PI) * Math.exp(-t * freio) : 0);
/** Um número sempre igual para o mesmo `n`, de 0 a 1. */
export const sorteio = (n: number) => { const x = seno(n * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };
