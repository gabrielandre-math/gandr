// A leitura em voz alta, com a voz em português que o navegador ou o sistema
// já tem. Nada sai pela rede por nossa conta. Enquanto lê, marca a palavra na
// tela e diz ao mascote quanto abrir os olhos.
import { useSyncExternalStore } from 'react';
import type { Mascote } from './mascotes/motor';
import type { Jeito } from './mascotes/turma';

interface Palavra { onde: Range; fala: string; pos: number; de: number; ate: number; letras: [number, number, string][] }
interface Frase { ws: Palavra[]; total: number; fala: string }

const ABRE: Record<string, number> = { a: 0.27, e: 0.17, i: 0.08, o: 0.2, u: 0.11, m: 0, b: 0, p: 0 };
const DURA: Record<string, number> = { a: 88, e: 80, i: 74, o: 84, u: 76, h: 6 };
/** Ritmo e tom de cada jeito de explicar. */
const TOM: Record<Jeito, [number, number]> = { direto: [1.04, 1.05], calmo: [0.93, 0.95], pergunta: [1, 1.18], detalhe: [1, 0.88], teste: [1.1, 1.22] };

const SINAIS: [RegExp, string][] = [
  [/\s*>=\s*/g, ' maior ou igual a '], [/\s*<=\s*/g, ' menor ou igual a '], [/\s*==\s*/g, ' igual a '], [/\s*!=\s*/g, ' diferente de '], [/\s*\+=\s*/g, ' soma '],
  [/\s*\.\.\s*/g, ' até '], [/\s*>\s*/g, ' maior que '], [/\s*<\s*/g, ' menor que '], [/\s*=\s*/g, ' recebe '], [/\s*\+\s*/g, ' mais '], [/\s*\*\s*/g, ' vezes '], [/(\S)\s*\/\s*/g, '$1 dividido por '], [/\s*%\s*/g, ' resto da divisão por '], [/(\S)\s+-\s+/g, '$1 menos '], [/^-(\d)/, 'menos $1'],
];
const decimal = (t: string) => t.replace(/(\d+)\.0\b/g, '$1').replace(/(\d+)\.(\d+)/g, '$1,$2');
/** Um pedaço de código, do jeito que se fala: `notas[3]` vira "notas na posição 3". */
export function falarCodigo(t: string): string {
  let s = t.trim().replace(/;$/, '').replace(/^\[(.*)\]$/, (_, x: string) => x.replace(/, ([^,]*)$/, ' e $1'));
  s = s.replace(/([\p{L}\d_]+)\[([^\]]+)\]\[([^\]]+)\]/gu, '$1, linha $2, posição $3').replace(/([\p{L}\d_]+)\[([^\]]+)\]/gu, '$1 na posição $2');
  s = s.replace(/([\p{L}\d_]+)\.([\p{L}\d_]+)\(\)/gu, '$2 de $1').replace(/([\p{L}\d_]+)\(([^()]*)\)/gu, (_, f: string, a: string) => (a ? `${f} de ${a}` : f)).replace(/(\p{L})\.(\p{L})/gu, '$1 ponto $2');
  for (const [r, x] of SINAIS) s = s.replace(r, x);
  return decimal(s).replace(/["{}()]/g, ' ').replace(/_/g, ' ').replace(/\s+/g, ' ').trim() || t;
}

/** O texto que está na tela, em frases e palavras, cada uma com o lugar dela. */
function lerDaTela(el: HTMLElement): Frase[] {
  const frases: Frase[] = [];
  for (const bloco of el.querySelectorAll<HTMLElement>('p, li, pre')) {
    const ws: Palavra[] = [];
    const por = (onde: Range, fala: string) => ws.push({ onde, fala, pos: 0, de: 0, ate: 0, letras: [] });
    if (bloco.tagName === 'PRE') {
      const r = document.createRange();
      r.selectNodeContents(bloco);
      por(r, 'O código está na tela.');
    } else {
      const andar = document.createTreeWalker(bloco, NodeFilter.SHOW_TEXT);
      const vistos = new Set<Element>();
      for (let n = andar.nextNode(); n; n = andar.nextNode()) {
        const codigo = n.parentElement?.closest('code');
        if (codigo) {
          if (vistos.has(codigo)) continue;
          vistos.add(codigo);
          const r = document.createRange();
          r.selectNodeContents(codigo);
          por(r, falarCodigo(codigo.textContent ?? ''));
          continue;
        }
        for (const m of (n.nodeValue ?? '').matchAll(/\S+/g)) {
          // a pontuação logo depois do código fica com ele
          if (/^[.,;:?!)]+$/.test(m[0]) && ws.length) { ws[ws.length - 1].fala += m[0]; continue; }
          const r = document.createRange();
          r.setStart(n, m.index);
          r.setEnd(n, m.index + m[0].length);
          por(r, decimal(m[0]));
        }
      }
    }
    if (!ws.length) continue;
    let t = 0, pos = 0;
    for (const w of ws) { // horário estimado pelas letras; a voz acerta depois
      w.de = t; w.pos = pos;
      for (const ch of w.fala) {
        const c = ch.normalize('NFD')[0].toLowerCase();
        const d = /\d/.test(c) ? 260 : DURA[c] ?? (/[a-z]/.test(c) ? 58 : /[.?!]/.test(c) ? 330 : /[,:;]/.test(c) ? 190 : 30);
        w.letras.push([t, d, c]); t += d;
      }
      w.ate = t; t += 26; pos += w.fala.length + 1;
    }
    frases.push({ ws, total: t, fala: ws.map((w) => w.fala).join(' ') });
  }
  return frases;
}

// ===== a voz =====================================================================================
const sintese = () => (typeof speechSynthesis === 'undefined' ? null : speechSynthesis);
const nota = (v: SpeechSynthesisVoice) => (/^pt[-_]br/i.test(v.lang) ? 0 : 20) + (/natural|online|enhanced|premium|aprimorad/i.test(v.name) ? 0 : /luciana|google|francisca|maria/i.test(v.name) ? 1 : /eddy|flo|grand|reed|rocko|sandy|shelley/i.test(v.name) ? 9 : 3);
/** A melhor voz em português daqui. As vozes chegam um pouco depois da página, então espera por elas. */
export async function vozEmPortugues(): Promise<SpeechSynthesisVoice | null> {
  const s = sintese();
  if (!s) return null;
  const achar = () => s.getVoices().filter((v) => /^pt/i.test(v.lang)).sort((a, b) => nota(a) - nota(b))[0] ?? null;
  if (!s.getVoices().length) await new Promise<void>((ok) => { const t = setTimeout(ok, 1200); s.addEventListener?.('voiceschanged', () => { clearTimeout(t); ok(); }, { once: true }); });
  return achar();
}

interface Leitura { id: number | string; vez: number; fim: (inteira: boolean) => void }
let atual: Leitura | null = null;
const ouvintes = new Set<() => void>();
const avisar = () => ouvintes.forEach((f) => f());
/** Qual resposta está sendo lida agora. */
export const useLendo = () => useSyncExternalStore((f) => { ouvintes.add(f); return () => void ouvintes.delete(f); }, () => atual?.id ?? null);

type Marcas = { set(n: string, h: unknown): void; delete(n: string): void };
const marcas = () => (globalThis.CSS as unknown as { highlights?: Marcas } | undefined)?.highlights;
function marcar(r: Range | null) {
  const H = (globalThis as unknown as { Highlight?: new (r: Range) => unknown }).Highlight, m = marcas();
  if (!m || !H) return;
  if (r) m.set('gandr-lendo', new H(r)); else m.delete('gandr-lendo');
}

export function pararLeitura() {
  const a = atual;
  if (!a) return;
  atual = null;
  cancelAnimationFrame(a.vez);
  marcar(null);
  sintese()?.cancel();
  a.fim(false);
  avisar();
}

/** No iPhone a voz só sai depois de um toque: o toque em Enviar já a prepara para a resposta. */
export function destravarVoz() {
  const s = sintese();
  if (!s || atual || s.speaking) return;
  const u = new SpeechSynthesisUtterance(' ');
  u.volume = 0;
  s.speak(u);
}

export type Falha = 'sem_voz' | 'falhou';
/** Lê o que está em `el`. Devolve se leu até o fim, ou por que não leu. */
export async function lerEmVozAlta(id: number | string, el: HTMLElement, { jeito, mascote, rolo }: { jeito: Jeito; mascote?: Mascote | null; rolo?: HTMLElement | null }): Promise<boolean | Falha> {
  pararLeitura();
  const frases = lerDaTela(el), s = sintese();
  if (!frases.length) return true;
  // guarda o lugar antes de esperar pelas vozes: quem clicar em outra coisa cancela esta
  let terminar!: (v: boolean | Falha) => void;
  const fim = new Promise<boolean | Falha>((ok) => (terminar = ok));
  const a: Leitura = (atual = { id, vez: 0, fim: terminar });
  avisar();
  const v = await vozEmPortugues();
  if (atual !== a) return fim;
  const acabar = (r: boolean | Falha) => {
    if (atual !== a) return;
    atual = null;
    cancelAnimationFrame(a.vez);
    marcar(null);
    mascote?.falar(0);
    terminar(r);
    avisar();
  };
  if (!s || !v) { acabar('sem_voz'); return fim; }
  const [ritmo, tom] = TOM[jeito];
  let n = -1, t = 0, tocando = false, ultima = -1, antes = performance.now();
  const bater = (agora: number) => {
    if (atual !== a) return;
    a.vez = requestAnimationFrame(bater);
    const dt = Math.min(80, agora - antes);
    antes = agora;
    if (!tocando || n < 0) { mascote?.falar(0); return; }
    t += dt * ritmo;
    const { ws, total } = frases[n];
    let k = ws.findIndex((w) => t < w.ate + 26);
    if (k < 0) k = ws.length - 1;
    if (k !== ultima) {
      ultima = k;
      marcar(ws[k].onde);
      const b = ws[k].onde.getBoundingClientRect();
      if (b.width) mascote?.olharPara(b);
      if (rolo && b.height) { const c = rolo.getBoundingClientRect(); if (b.bottom > c.bottom - 24 || b.top < c.top + 8) rolo.scrollBy({ top: b.top - c.top - c.height * 0.35, behavior: 'smooth' }); }
    }
    const l = ws[k].letras.find(([d, q]) => t >= d && t < d + q), c = l?.[2] ?? '';
    mascote?.falar(!l || t >= total ? 0 : /\d/.test(c) ? ABRE['aeoi'[Math.floor(t / 95) % 4]] : ABRE[c] ?? (/[a-z]/.test(c) ? 0.07 : 0), /[áéíóúâêô!?]/.test(ws[k].fala));
  };
  a.vez = requestAnimationFrame(bater);
  const falar = (i: number) => {
    if (atual !== a) return;
    const u = new SpeechSynthesisUtterance(frases[i].fala);
    u.voice = v; u.lang = v.lang; u.rate = ritmo;
    if (!/natural|online/i.test(v.name)) u.pitch = tom;
    u.onstart = () => { n = i; t = 0; ultima = -1; tocando = true; };
    u.onboundary = (e) => {
      const w = frases[i].ws.find((q) => e.charIndex < q.pos + q.fala.length + 1);
      if (w && e.name !== 'sentence' && Math.abs(t - w.de) > 90) t = w.de + Math.max(0, e.charIndex - w.pos) * 66;
    };
    u.onend = () => { tocando = false; if (i + 1 < frases.length) falar(i + 1); else acabar(true); };
    u.onerror = (e) => acabar(e.error === 'canceled' || e.error === 'interrupted' ? false : 'falhou');
    s.speak(u);
  };
  s.cancel();
  falar(0);
  return fim;
}

/** Fala uma frase curta, sem texto na tela: o nome do mascote, na escolha. */
export async function falarFrase(texto: string, jeito: Jeito, mascote?: Mascote | null): Promise<boolean | Falha> {
  const p = document.createElement('div');
  p.append(Object.assign(document.createElement('p'), { textContent: texto }));
  return lerEmVozAlta('nome', p, { jeito, mascote });
}
