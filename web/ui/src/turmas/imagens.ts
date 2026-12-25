// Preparar imagens no navegador antes de enviar: ler o arquivo (PNG, JPEG,
// WebP ou SVG), recortar e redesenhar num canvas. Redesenhar já tira os dados
// escondidos (localização, câmera) e converte o SVG em PNG, então só PNG e
// JPEG vão para o servidor, que confere de novo.

export type UsoDaImagem = 'foto' | 'logo' | 'logo_escuro' | 'capa';

const TIPOS = ['image/png', 'image/jpeg', 'image/webp', 'image/svg+xml'];
export const ACEITA = '.png,.jpg,.jpeg,.webp,.svg,image/png,image/jpeg,image/webp,image/svg+xml';
const MAIOR_ARQUIVO = 12 * 1024 * 1024;

/** Lê o arquivo escolhido, arrastado ou colado como imagem. */
export async function lerImagem(arquivo: File | Blob): Promise<HTMLImageElement> {
  if (arquivo.size > MAIOR_ARQUIVO) throw new Error('A imagem tem mais de 12 MB. Escolha uma menor.');
  // confere pelo começo do arquivo, não pelo nome
  const cabeca = new Uint8Array(await arquivo.slice(0, 512).arrayBuffer());
  const texto = new TextDecoder().decode(cabeca).trimStart().toLowerCase();
  const png = cabeca[0] === 0x89 && cabeca[1] === 0x50;
  const jpeg = cabeca[0] === 0xff && cabeca[1] === 0xd8;
  const webp = texto.startsWith('riff') && texto.slice(8, 12) === 'webp';
  const svg = texto.startsWith('<svg') || texto.startsWith('<?xml');
  if (!png && !jpeg && !webp && !svg) throw new Error('Use uma imagem PNG, JPEG, WebP ou SVG.');
  if (arquivo.type && !TIPOS.includes(arquivo.type) && !svg) throw new Error('Use uma imagem PNG, JPEG, WebP ou SVG.');
  const blob = svg ? new Blob([await arquivo.arrayBuffer()], { type: 'image/svg+xml' }) : arquivo;
  const url = URL.createObjectURL(blob);
  try {
    const img = new Image();
    img.decoding = 'async';
    // numa tag <img>, o SVG não roda script nem busca nada de fora
    await new Promise<void>((ok, erro) => {
      img.onload = () => ok();
      img.onerror = () => erro(new Error('Não foi possível abrir esta imagem.'));
      img.src = url;
    });
    if (svg && (!img.naturalWidth || !img.naturalHeight)) {
      // SVG sem largura e altura: desenha num tamanho padrão
      img.width = 1200;
      img.height = 400;
    }
    return img;
  } finally {
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
}

export const larguraDe = (img: HTMLImageElement) => img.naturalWidth || img.width;
export const alturaDe = (img: HTMLImageElement) => img.naturalHeight || img.height;

export interface Enquadre {
  /** Deslocamento do centro, em fração do lado (-0,5 a 0,5). */
  x: number;
  y: number;
  /** 1 é a imagem cobrindo o quadro inteiro. */
  zoom: number;
}

/** Desenha a imagem enquadrada num canvas do tamanho de saída. */
export function enquadrar(img: HTMLImageElement, largura: number, altura: number, e: Enquadre, fundo?: string) {
  const c = document.createElement('canvas');
  c.width = largura;
  c.height = altura;
  const g = c.getContext('2d')!;
  if (fundo) {
    g.fillStyle = fundo;
    g.fillRect(0, 0, largura, altura);
  }
  const lw = larguraDe(img);
  const lh = alturaDe(img);
  const escala = Math.max(largura / lw, altura / lh) * e.zoom;
  const w = lw * escala;
  const h = lh * escala;
  const x = (largura - w) / 2 + e.x * w;
  const y = (altura - h) / 2 + e.y * h;
  g.imageSmoothingQuality = 'high';
  g.drawImage(img, x, y, w, h);
  return c;
}

/** A logo inteira, sem margem: corta o transparente e o branco em volta. */
export function aparar(img: HTMLImageElement, maiorLado = 900) {
  const lw = larguraDe(img);
  const lh = alturaDe(img);
  const escala = Math.min(1, maiorLado / Math.max(lw, lh), 2400 / Math.max(lw, lh));
  const w = Math.max(1, Math.round(lw * (lw < 300 ? Math.min(3, 600 / lw) : escala)));
  const h = Math.max(1, Math.round((lh * w) / lw));
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const g = c.getContext('2d', { willReadFrequently: true })!;
  g.drawImage(img, 0, 0, w, h);
  const d = g.getImageData(0, 0, w, h).data;
  const vazio = (i: number) => d[i + 3] < 12 || (d[i] > 246 && d[i + 1] > 246 && d[i + 2] > 246);
  let x0 = w,
    y0 = h,
    x1 = -1,
    y1 = -1;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++)
      if (!vazio((y * w + x) * 4)) {
        if (x < x0) x0 = x;
        if (x > x1) x1 = x;
        if (y < y0) y0 = y;
        if (y > y1) y1 = y;
      }
  if (x1 < 0) return c;
  const m = Math.round(Math.max(x1 - x0, y1 - y0) * 0.02);
  x0 = Math.max(0, x0 - m);
  y0 = Math.max(0, y0 - m);
  x1 = Math.min(w - 1, x1 + m);
  y1 = Math.min(h - 1, y1 + m);
  const saida = document.createElement('canvas');
  saida.width = x1 - x0 + 1;
  saida.height = y1 - y0 + 1;
  saida.getContext('2d')!.drawImage(c, x0, y0, saida.width, saida.height, 0, 0, saida.width, saida.height);
  // fundo branco liso vira transparente, para a logo ficar bem nos dois temas
  if (temFundoBranco(d, w, h)) tirarBranco(saida);
  return saida;
}

function temFundoBranco(d: Uint8ClampedArray, w: number, h: number) {
  const cantos = [0, (w - 1) * 4, (h - 1) * w * 4, ((h - 1) * w + w - 1) * 4];
  return cantos.every((i) => d[i + 3] > 240 && d[i] > 246 && d[i + 1] > 246 && d[i + 2] > 246);
}

function tirarBranco(c: HTMLCanvasElement) {
  const g = c.getContext('2d', { willReadFrequently: true })!;
  const im = g.getImageData(0, 0, c.width, c.height);
  const d = im.data;
  for (let i = 0; i < d.length; i += 4) {
    const claro = Math.min(d[i], d[i + 1], d[i + 2]);
    // suaviza a borda: quanto mais perto do branco, mais transparente
    if (claro > 238) d[i + 3] = Math.round(d[i + 3] * Math.max(0, (255 - claro) / 17));
  }
  g.putImageData(im, 0, 0);
}

/** Base64 do canvas, sem o prefixo, e o tamanho em bytes. */
export async function paraEnviar(c: HTMLCanvasElement, tipo: 'image/png' | 'image/jpeg', qualidade = 0.86) {
  const blob: Blob = await new Promise((ok, erro) => c.toBlob((b) => (b ? ok(b) : erro(new Error('Não foi possível enviar a imagem.'))), tipo, qualidade));
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let bin = '';
  for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return { dados: btoa(bin), tamanho: bytes.length };
}

// ----- cor --------------------------------------------------------------------------------

const lin = (v: number) => {
  const c = v / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
};
export const luminancia = (r: number, g: number, b: number) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
export const contraste = (a: number, b: number) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
const hex = (r: number, g: number, b: number) => '#' + [r, g, b].map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');
export const deHex = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)) as [number, number, number];

/** Escurece a cor até ter contraste de 4,5 com o fundo claro do Gandr. */
export function legivel(h: string, fundo = '#fffefb') {
  let [r, g, b] = deHex(h);
  const lf = luminancia(...deHex(fundo));
  for (let i = 0; i < 40 && contraste(luminancia(r, g, b), lf) < 4.5; i++) {
    r *= 0.94;
    g *= 0.94;
    b *= 0.94;
  }
  return hex(r, g, b);
}

/** A cor mais marcante da logo (a mais vista entre as saturadas), já legível. */
export function corDaLogo(c: HTMLCanvasElement): string | null {
  const g = c.getContext('2d', { willReadFrequently: true })!;
  const passo = Math.max(1, Math.floor(Math.sqrt((c.width * c.height) / 40000)));
  const d = g.getImageData(0, 0, c.width, c.height).data;
  const caixas = new Map<number, { n: number; r: number; g: number; b: number }>();
  for (let y = 0; y < c.height; y += passo)
    for (let x = 0; x < c.width; x += passo) {
      const i = (y * c.width + x) * 4;
      if (d[i + 3] < 200) continue;
      const r = d[i],
        gg = d[i + 1],
        b = d[i + 2];
      const max = Math.max(r, gg, b),
        min = Math.min(r, gg, b);
      const sat = max ? (max - min) / max : 0;
      if (sat < 0.28 || max < 50) continue;
      const k = ((r >> 5) << 6) | ((gg >> 5) << 3) | (b >> 5);
      const cx = caixas.get(k) ?? { n: 0, r: 0, g: 0, b: 0 };
      cx.n++;
      cx.r += r;
      cx.g += gg;
      cx.b += b;
      caixas.set(k, cx);
    }
  const melhor = [...caixas.values()].sort((a, b) => b.n - a.n)[0];
  if (!melhor || melhor.n < 8) return null;
  return legivel(hex(melhor.r / melhor.n, melhor.g / melhor.n, melhor.b / melhor.n));
}

/** Se a logo quase some sobre o fundo escuro (escura e de fundo transparente). */
export function someNoEscuro(c: HTMLCanvasElement) {
  const g = c.getContext('2d', { willReadFrequently: true })!;
  const d = g.getImageData(0, 0, c.width, c.height).data;
  const fundo = luminancia(22, 22, 20);
  let visivel = 0,
    fraco = 0;
  for (let i = 0; i < d.length; i += 16) {
    if (d[i + 3] < 120) continue;
    visivel++;
    if (contraste(luminancia(d[i], d[i + 1], d[i + 2]), fundo) < 2.2) fraco++;
  }
  return visivel > 0 && fraco / visivel > 0.45;
}
