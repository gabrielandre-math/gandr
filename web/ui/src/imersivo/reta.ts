// A busca pela metade que não é num vetor: a raiz entre `a` e `b`, o número
// entre `menor` e `maior`. Os limites e o meio ficam numa reta, e o pedaço que
// ainda conta fica mais forte. Quando ele encolhe demais, a reta chega perto.
import { novo, type Ator, type Atores } from './arranjo';
import type { Bloco } from './planta';
import type { Intervalo, Passo, Valor } from './rastro';

const LARGO = { pc: 640, telefone: 440 };
/** A parte da reta que o intervalo ocupa, no mínimo: menos do que isso, a reta chega perto. */
const PERTO = 0.24;
const ALTO = 330;

/** O intervalo de um passo, visto na reta `de` a `ate`; `todo` é o do começo da busca. */
interface NaReta {
  a: number;
  b: number;
  meio: number | null;
  nomes: [string, string, string];
  textos: [string, string, string];
  de: number;
  ate: number;
  todo: [number, number];
  espera?: boolean;
}

const numero = (v: Valor | null | undefined) => (v && (v.tipo === 'inteiro' || v.tipo === 'real') ? Number(v.exato ?? v.texto) : NaN);
const curto = (n: number) => (Number.isInteger(n) ? String(n) : String(Number(n.toFixed(Math.abs(n) < 0.01 ? 6 : 4))));

export function acharRetas(passos: Passo[]): Map<Intervalo, NaReta> {
  const m = new Map<Intervalo, NaReta>();
  const vistas: NaReta[] = [];
  for (const p of passos) {
    if (!p.reta) continue;
    const [a, b, meio] = p.reta.valores.map(numero);
    if (!Number.isFinite(a) || !Number.isFinite(b)) continue;
    const nomes = p.reta.nomes;
    // o intervalo só encolhe: um maior, ou de outros nomes, é outra busca
    const antes = vistas[vistas.length - 1];
    const mesma = antes?.nomes.join() === nomes.join() && a >= antes.a && b <= antes.b ? antes : undefined;
    let [de, ate]: [number, number] = mesma ? [mesma.de, mesma.ate] : [a, b];
    const todo: [number, number] = mesma ? mesma.todo : [a, b];
    if (b > a && b - a < (ate - de) * PERTO) [de, ate] = [a, b];
    const r: NaReta = { a, b, meio: Number.isFinite(meio) && meio >= Math.min(a, b) - (ate - de) && meio <= Math.max(a, b) + (ate - de) ? meio : null, nomes, textos: [a, b, meio].map(curto) as NaReta['textos'], de, ate, todo, espera: p.reta.espera };
    vistas.push(r);
    if (ate > de) m.set(p.reta, r);
  }
  return m;
}

export function blocoDaReta(r: NaReta, p: Passo, estreita: boolean): Bloco {
  const largo = LARGO[estreita ? 'telefone' : 'pc'];
  const [W, H] = [largo + 230, ALTO];
  const daqui = new Set(r.espera ? p.quadros[p.quadros.length - 1]?.variaveis.map((v) => v.nome) : []);
  return {
    w: W,
    h: H,
    nomes: new Set(r.nomes),
    por(m: Atores, x, y) {
      const cy = y - 6;
      const margem = 0.06;
      const em = (n: number) => x + (Math.max(-margem, Math.min(1 + margem, (n - r.de) / (r.ate - r.de))) - 0.5) * largo;
      const risco = (chave: string, de: number, ate: number, alt: number, mais: Partial<Ator>) => m.set(chave, novo({ forma: 'aresta', pontos: [[de, alt], [(de + ate) / 2, alt], [ate, alt]], x: de, y: alt, camada: -2, ...mais }));
      const nota = (chave: string, texto: string, nx: number, ny: number, anc: Ator['anc'] = 'c') => m.set(chave, novo({ forma: 'texto', x: nx, y: ny, anc, texto, tam: 19, apagado: 0.55 }));
      risco('reta:toda', x - largo / 2 - 24, x + largo / 2 + 24, cy, { w: 2.4, apagado: 0.6 });
      const [pa, pb] = [em(r.a), em(r.b)];
      if (r.b > r.a) risco('reta:resta', pa, pb, cy, { w: 9, verde: 0.8, camada: -1 });
      // os limites de antes, quando já ficaram para trás
      if (r.de < r.a) nota('reta:de', curto(r.de), em(r.de), cy - 24);
      if (r.ate > r.b) nota('reta:ate', curto(r.ate), em(r.ate), cy - 24);
      // os dois limites no mesmo número: uma caixa só, com os dois nomes
      const juntos = r.a === r.b;
      const marca = (k: 0 | 1 | 2, px: number, lado: -1 | 0 | 1) => {
        const [nome, texto] = [r.nomes[k], r.textos[k]];
        const escrito = juntos && k === 0 ? `${r.nomes[0]}, ${r.nomes[1]}` : nome;
        const w = Math.max(92, texto.length * 34 * 0.6 + 34, escrito.length * 25 * 0.6 + 10);
        const [bx, by] = [px + (lado * (w - 26)) / 2, k === 2 ? cy - 78 : cy + 100];
        const chave = daqui.has(nome) ? 'reta' : 'var';
        m.set(`reta:ponto:${k}`, novo({ forma: 'disco', x: px, y: cy, w: k === 2 ? 26 : 22, h: k === 2 ? 26 : 22, esp: 10, usado: k === 2 ? 1 : 0, camada: 1 }));
        m.set(`${chave}:${nome}`, novo({ x: bx, y: by, w, h: 66, esp: 26, texto, tam: 34 }));
        m.set(`${chave === 'var' ? 'nome' : 'reta:nome'}:${nome}`, novo({ forma: 'texto', x: bx, y: k === 2 ? by - 54 : by - 56, texto: escrito, tam: 25, peso: 700, apagado: 0.1, camada: 3 }));
      };
      const trocados = r.a > r.b;
      marca(0, pa, juntos ? 0 : trocados ? 1 : -1);
      if (!juntos) marca(1, pb, trocados ? -1 : 1);
      if (r.meio !== null) marca(2, em(r.meio), 0);
      // chegou perto: em baixo, a reta inteira e o pedacinho que resta dela
      if (r.de > r.todo[0] || r.ate < r.todo[1]) {
        const em0 = (n: number) => x + ((n - r.todo[0]) / (r.todo[1] - r.todo[0]) - 0.5) * largo * 0.6;
        const alt = y + H / 2 - 14;
        nota('reta:inteira:nome', 'o intervalo do começo', x, alt - 18);
        risco('reta:inteira', em0(r.todo[0]), em0(r.todo[1]), alt, { w: 2, apagado: 0.6 });
        risco('reta:pedaco', em0(r.a) - 2, em0(r.b) + 2, alt, { w: 7, verde: 0.8, camada: -1 });
        nota('reta:inteira:de', curto(r.todo[0]), em0(r.todo[0]) - 12, alt, 'd');
        nota('reta:inteira:ate', curto(r.todo[1]), em0(r.todo[1]) + 12, alt, 'e');
      }
    },
  };
}
