// Desenho de um diagrama UML em SVG, igual ao do núcleo
// (crates/gandr_diagramas/src/uml/svg.rs). Cada peça leva uma classe uml-*
// e a cor vem do CSS: na tela, das cores do tema; no arquivo baixado, de um
// <style> com as cores resolvidas na hora de baixar.
import type { Diagrama, Ligacao, No } from './modelo';
import { limites } from './modelo';
import { larguraTexto, membroCurto, alturaCabeca, ALTURA_LINHA, CABECA_VIDA } from './medida';

type P = [number, number];
type Ret = [number, number, number, number];

export const ESTILO =
  '.uml{font-family:Onest,system-ui,sans-serif;font-size:13px}' +
  '.uml-fundo{fill:var(--uml-fundo,#f7f6f3)}' +
  '.uml-caixa{fill:var(--uml-caixa,#ffffff);stroke:var(--uml-borda,#45443f);stroke-width:1.2}' +
  '.uml-cabeca{fill:var(--uml-cabeca,#f1efea)}' +
  '.uml-traco{fill:none;stroke:var(--uml-borda,#45443f);stroke-width:1.2}' +
  '.uml-ligacao{fill:none;stroke:var(--uml-linha,#5c5b55);stroke-width:1.3}' +
  '.uml-tracejado{stroke-dasharray:6 4}' +
  '.uml-pontilhado{stroke-dasharray:2 3}' +
  '.uml-cheio{fill:var(--uml-tinta,#1d1d1b);stroke:none}' +
  '.uml-vazado{fill:var(--uml-fundo,#f7f6f3);stroke:var(--uml-linha,#5c5b55);stroke-width:1.2}' +
  '.uml-texto{fill:var(--uml-tinta,#1d1d1b)}' +
  '.uml-nome{fill:var(--uml-tinta,#1d1d1b);font-weight:600}' +
  '.uml-suave{fill:var(--uml-suave,#6b6a64);font-size:11px}' +
  '.uml-rotulo{fill:var(--uml-tinta,#1d1d1b);font-size:12px;paint-order:stroke;stroke:var(--uml-fundo,#f7f6f3);stroke-width:5px;stroke-linejoin:round}' +
  '.uml-italico{font-style:italic}' +
  '.uml-sublinhado{text-decoration:underline}' +
  '.uml-destaque{fill:var(--uml-verde,#1f9e66)}' +
  '.uml-toque{fill:none;stroke:transparent;stroke-width:12}' +
  '.uml-area{fill:transparent;stroke:none}';

// Números como o núcleo os escreve: empate exato vai para o par, igual ao format! do Rust,
// para o mesmo diagrama dar o mesmo arquivo nos dois lados.
// Só há empate exato quando a fração é ,5 (zero casas) ou ,25 e ,75 (uma casa); a conta
// v * 4 é exata, e v * 10 nesses casos também.
function fixo(v: number, casas: 0 | 1): string {
  const empate = casas === 0 ? Number.isInteger(v * 2) && !Number.isInteger(v) : Number.isInteger(v * 4) && !Number.isInteger(v * 2);
  if (!empate) return v.toFixed(casas);
  const m = casas === 0 ? 1 : 10;
  let n = Math.floor(v * m);
  if (n % 2 !== 0) n += 1;
  return (n / m).toFixed(casas);
}
const f = (v: number) => fixo(v, 1);

export function xml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

export function marcadores(): string {
  const m = (id: string, w: number, h: number, rx: number, d: string, classe: string) =>
    `<marker id="${id}" viewBox="0 0 ${w} ${h}" refX="${rx}" refY="${h / 2}" markerWidth="${w}" markerHeight="${h}" markerUnits="userSpaceOnUse" orient="auto"><path d="${d}" class="${classe}"/></marker>`;
  return (
    '<defs>' +
    m('uml-seta-cheia', 12, 10, 12, 'M0,0 L12,5 L0,10 Z', 'uml-cheio') +
    m('uml-seta-aberta', 12, 12, 12, 'M0,0 L12,6 L0,12', 'uml-traco') +
    m('uml-triangulo', 16, 16, 16, 'M1,1 L16,8 L1,15 Z', 'uml-vazado') +
    m('uml-triangulo-cheio', 16, 16, 16, 'M1,1 L16,8 L1,15 Z', 'uml-cheio') +
    m('uml-losango', 20, 12, 0, 'M1,6 L10,1 L19,6 L10,11 Z', 'uml-vazado') +
    m('uml-losango-cheio', 20, 12, 0, 'M1,6 L10,1 L19,6 L10,11 Z', 'uml-cheio') +
    m('uml-contencao', 14, 14, 0, 'M1,7 A6,6 0 1,1 13,7 A6,6 0 1,1 1,7 Z M7,1 L7,13 M1,7 L13,7', 'uml-vazado') +
    '</defs>'
  );
}

class Saida {
  s = '';
  texto(x: number, y: number, t: string, classe: string, ancora: string) {
    this.s += `<text x="${f(x)}" y="${f(y)}" class="${classe}" text-anchor="${ancora}">${xml(t)}</text>`;
  }
  retangulo(x: number, y: number, l: number, a: number, r: number, classe: string) {
    this.s += `<rect x="${f(x)}" y="${f(y)}" width="${f(l)}" height="${f(a)}" rx="${r}" class="${classe}"/>`;
  }
  caminho(d: string, classe: string) {
    this.s += `<path d="${d}" class="${classe}"/>`;
  }
  circulo(cx: number, cy: number, r: number, classe: string) {
    this.s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(r)}" class="${classe}"/>`;
  }
}

function classesNome(n: No, base: string) {
  let c = base;
  if (n.italico) c += ' uml-italico';
  if (n.sublinhado) c += ' uml-sublinhado';
  return c;
}

function centrado(s: Saida, n: No, cx: number, cy: number, classe: string) {
  const linhas = n.nome.split('\n');
  const total = linhas.length * ALTURA_LINHA;
  let y = cy - total / 2 + 13;
  if (n.estereotipo) {
    s.texto(cx, y - 15 + 2, `«${n.estereotipo}»`, 'uml-suave', 'middle');
    y += 7;
  }
  for (const l of linhas) {
    s.texto(cx, y, l, classesNome(n, classe), 'middle');
    y += ALTURA_LINHA;
  }
}

function cabecaESecoes(s: Saida, n: No, yCabeca: number) {
  const cx = n.x + n.l / 2;
  let y = yCabeca;
  if (n.estereotipo) {
    s.texto(cx, y + 17, `«${n.estereotipo}»`, 'uml-suave', 'middle');
    y += 14;
  }
  s.texto(cx, y + 22, n.nome, classesNome(n, 'uml-nome'), 'middle');
  y = yCabeca + alturaCabeca(!!n.estereotipo);
  for (const sec of n.secoes) {
    s.s += `<path d="M${f(n.x)},${f(y)} H${f(n.x + n.l)}" class="uml-traco"/>`;
    let ly = y + 5;
    for (const l of sec) {
      let c = 'uml-texto';
      if (l.sublinhado) c += ' uml-sublinhado';
      if (l.italico) c += ' uml-italico';
      const curto = membroCurto(l.texto);
      if (curto !== l.texto) s.s += `<g><title>${xml(l.texto)}</title>`;
      s.texto(n.x + 12, ly + 13, curto, c, 'start');
      if (curto !== l.texto) s.s += '</g>';
      ly += ALTURA_LINHA;
    }
    y += sec.length ? 10 + sec.length * ALTURA_LINHA : 12;
  }
}

function etiqueta(s: Saida, x: number, y: number, t: string) {
  const w = larguraTexto(t, 12) + 22;
  s.caminho(`M${f(x)},${f(y)} H${f(x + w)} V${f(y + 13)} L${f(x + w - 7)},${f(y + 20)} H${f(x)} Z`, 'uml-caixa uml-cabeca');
  s.texto(x + 8, y + 14.5, t, 'uml-nome', 'start');
  return w;
}

function boneco(s: Saida, cx: number, topo: number) {
  s.s +=
    `<circle cx="${f(cx)}" cy="${f(topo + 8)}" r="8" class="uml-caixa"/>` +
    `<path d="M${f(cx)},${f(topo + 16)} V${f(topo + 36)} M${f(cx - 14)},${f(topo + 23)} H${f(cx + 14)} M${f(cx)},${f(topo + 36)} L${f(cx - 12)},${f(topo + 54)} M${f(cx)},${f(topo + 36)} L${f(cx + 12)},${f(topo + 54)}" class="uml-traco"/>`;
}

function no(s: Saida, d: Diagrama, n: No) {
  const { x, y, l, a } = n;
  const cx = x + l / 2;
  const cy = y + a / 2;
  switch (n.forma) {
    case 'pacote': {
      const temFilhos = d.nos.some((o) => o.pai === n.id);
      const rotulo = n.estereotipo ? `«${n.estereotipo}» ${n.nome}` : n.nome;
      const aba = temFilhos ? Math.min(larguraTexto(rotulo, 12) + 24, l - 10) : Math.min(l * 0.4, 90);
      s.caminho(`M${f(x)},${f(y + a)} V${f(y)} H${f(x + aba)} V${f(y + 20)} H${f(x + l)} V${f(y + a)} H${f(x)} Z`, 'uml-caixa');
      s.caminho(`M${f(x)},${f(y + 20)} H${f(x + aba)}`, 'uml-traco');
      if (temFilhos) s.texto(x + 10, y + 15, rotulo, 'uml-nome', 'start');
      else centrado(s, { ...n, y: n.y + 20, a: n.a - 20 }, cx, cy + 10, 'uml-nome');
      break;
    }
    case 'no_implantacao': {
      const p = 12;
      s.caminho(`M${f(x)},${f(y + p)} L${f(x + p)},${f(y)} H${f(x + l)} V${f(y + a - p)} L${f(x + l - p)},${f(y + a)} Z`, 'uml-caixa uml-cabeca');
      s.retangulo(x, y + p, l - p, a - p, 0, 'uml-caixa');
      s.caminho(`M${f(x + l - p)},${f(y + p)} L${f(x + l)},${f(y)}`, 'uml-traco');
      let ty = y + p + 18;
      if (n.estereotipo) {
        s.texto(x + 12, ty, `«${n.estereotipo}»`, 'uml-suave', 'start');
        ty += 16;
      }
      s.texto(x + 12, ty, n.nome, 'uml-nome', 'start');
      break;
    }
    case 'artefato': {
      s.retangulo(x, y, l, a, 0, 'uml-caixa');
      const ix = x + l - 22;
      const iy = y + 8;
      s.caminho(`M${f(ix)},${f(iy)} h8 l5,5 v12 h-13 Z M${f(ix + 8)},${f(iy)} v5 h5`, 'uml-traco');
      centrado(s, n, cx - 6, cy, 'uml-nome');
      break;
    }
    case 'ator':
      boneco(s, cx, y);
      s.texto(cx, y + 72, n.nome, 'uml-nome', 'middle');
      break;
    case 'caso_uso':
      s.s += `<ellipse cx="${f(cx)}" cy="${f(cy)}" rx="${f(l / 2)}" ry="${f(a / 2)}" class="uml-caixa"/>`;
      centrado(s, n, cx, cy, 'uml-texto');
      break;
    case 'colaboracao':
      s.s += `<ellipse cx="${f(cx)}" cy="${f(cy)}" rx="${f(l / 2)}" ry="${f(a / 2)}" class="uml-caixa uml-tracejado"/>`;
      centrado(s, n, cx, cy, 'uml-nome');
      break;
    case 'sistema':
    case 'particao':
      s.retangulo(x, y, l, a, 0, 'uml-caixa');
      if (n.forma === 'particao') {
        s.caminho(`M${f(x)},${f(y + 28)} H${f(x + l)}`, 'uml-traco');
        s.texto(cx, y + 19, n.nome, 'uml-nome', 'middle');
      } else {
        s.texto(x + 12, y + 22, n.nome, 'uml-nome', 'start');
      }
      break;
    case 'estado':
      s.retangulo(x, y, l, a, 12, 'uml-caixa');
      if (n.secoes.every((sec) => !sec.length)) centrado(s, n, cx, cy, 'uml-nome');
      else cabecaESecoes(s, n, y);
      break;
    case 'inicial':
      s.circulo(cx, cy, l / 2, 'uml-cheio');
      break;
    case 'final':
      s.circulo(cx, cy, l / 2, 'uml-caixa');
      s.circulo(cx, cy, l / 2 - 5, 'uml-cheio');
      break;
    case 'final_fluxo': {
      const r = l / 2;
      const k = r * 0.7;
      s.circulo(cx, cy, r, 'uml-caixa');
      s.caminho(`M${f(cx - k)},${f(cy - k)} L${f(cx + k)},${f(cy + k)} M${f(cx + k)},${f(cy - k)} L${f(cx - k)},${f(cy + k)}`, 'uml-traco');
      break;
    }
    case 'historico':
      s.circulo(cx, cy, l / 2, 'uml-caixa');
      s.texto(cx, cy + 4.5, n.nome || 'H', 'uml-nome', 'middle');
      break;
    case 'terminar':
      s.caminho(`M${f(x)},${f(y)} L${f(x + l)},${f(y + a)} M${f(x + l)},${f(y)} L${f(x)},${f(y + a)}`, 'uml-traco');
      break;
    case 'decisao':
    case 'escolha':
      s.caminho(`M${f(cx)},${f(y)} L${f(x + l)},${f(cy)} L${f(cx)},${f(y + a)} L${f(x)},${f(cy)} Z`, 'uml-caixa');
      if (n.nome) s.texto(x + l + 6, y - 2, n.nome, 'uml-rotulo', 'start');
      break;
    case 'barra':
      s.retangulo(x, y, l, a, 1.5, 'uml-cheio');
      break;
    case 'acao':
    case 'acao_chamada':
      s.retangulo(x, y, l, a, 10, 'uml-caixa');
      centrado(s, n, cx, cy, 'uml-texto');
      if (n.forma === 'acao_chamada') {
        const rx = x + l - 16;
        const ry = y + a - 14;
        s.caminho(`M${f(rx)},${f(ry)} v8 M${f(rx - 5)},${f(ry + 8)} v-4 h10 v4`, 'uml-traco');
      }
      break;
    case 'envio':
      s.caminho(`M${f(x)},${f(y)} H${f(x + l - 16)} L${f(x + l)},${f(cy)} L${f(x + l - 16)},${f(y + a)} H${f(x)} Z`, 'uml-caixa');
      centrado(s, n, cx - 6, cy, 'uml-texto');
      break;
    case 'recepcao':
      s.caminho(`M${f(x)},${f(y)} H${f(x + l)} V${f(y + a)} H${f(x)} L${f(x + 16)},${f(cy)} Z`, 'uml-caixa');
      centrado(s, n, cx + 6, cy, 'uml-texto');
      break;
    case 'linha_vida':
    case 'linha_vida_ator': {
      let topoLinha: number;
      if (n.forma === 'linha_vida') {
        s.retangulo(x, y, l, CABECA_VIDA, 2, 'uml-caixa');
        s.texto(cx, y + 25, n.nome, classesNome(n, 'uml-nome'), 'middle');
        topoLinha = y + CABECA_VIDA;
      } else {
        boneco(s, cx, y);
        s.texto(cx, y + 72, n.nome, 'uml-nome', 'middle');
        topoLinha = y + 80;
      }
      s.caminho(`M${f(cx)},${f(topoLinha)} V${f(y + a)}`, 'uml-traco uml-tracejado');
      break;
    }
    case 'ativacao':
      s.retangulo(x, y, l, a, 0, 'uml-caixa');
      break;
    case 'fragmento':
    case 'ref':
    case 'moldura': {
      s.retangulo(x, y, l, a, 0, 'uml-traco');
      const rotulo = n.forma === 'ref' ? 'ref' : n.forma === 'moldura' ? 'sd' : n.nome;
      etiqueta(s, x, y, rotulo);
      if (n.forma === 'fragmento') {
        const guardas = n.secoes[0] ?? [];
        const topos = [y + 20];
        for (const dv of n.divisoes ?? []) {
          s.caminho(`M${f(x)},${f(dv)} H${f(x + l)}`, 'uml-traco uml-tracejado');
          topos.push(dv);
        }
        guardas.forEach((g, i) => {
          if (i < topos.length) s.texto(x + 10, topos[i]! + 16, g.texto, 'uml-texto', 'start');
        });
      } else {
        centrado(s, n, cx, cy + 8, n.forma === 'ref' ? 'uml-nome' : 'uml-texto');
      }
      break;
    }
    case 'nota': {
      s.caminho(`M${f(x)},${f(y)} H${f(x + l - 12)} L${f(x + l)},${f(y + 12)} V${f(y + a)} H${f(x)} Z`, 'uml-caixa');
      s.caminho(`M${f(x + l - 12)},${f(y)} V${f(y + 12)} H${f(x + l)}`, 'uml-traco');
      let ty = y + 20;
      for (const linha of n.nome.split('\n')) {
        s.texto(x + 10, ty, linha, 'uml-texto', 'start');
        ty += ALTURA_LINHA;
      }
      break;
    }
    case 'bola':
      s.circulo(cx, cy, l / 2, 'uml-caixa');
      s.texto(cx, y + a + 16, n.nome, 'uml-texto', 'middle');
      break;
    case 'soquete': {
      const r = l / 2;
      s.caminho(`M${f(x)},${f(cy)} A${f(r)},${f(r)} 0 0 1 ${f(x + l)},${f(cy)}`, 'uml-traco');
      s.texto(x + l + 6, cy + 4, n.nome, 'uml-texto', 'start');
      break;
    }
    case 'porta':
      s.retangulo(x, y, l, a, 0, 'uml-caixa');
      break;
    case 'linha_tempo':
      linhaTempo(s, n);
      break;
    default: {
      const tracejado = n.forma === 'parte_ref';
      s.retangulo(x, y, l, a, n.forma === 'objeto' ? 2 : 0, tracejado ? 'uml-caixa uml-tracejado' : 'uml-caixa');
      if (n.forma === 'componente') {
        const ix = x + l - 24;
        const iy = y + 8;
        s.caminho(`M${f(ix + 4)},${f(iy)} h12 v16 h-12 Z M${f(ix)},${f(iy + 3)} h8 v4 h-8 Z M${f(ix)},${f(iy + 9)} h8 v4 h-8 Z`, 'uml-caixa');
      }
      if (n.forma === 'parte' || n.forma === 'parte_ref') centrado(s, n, cx, cy, 'uml-texto');
      else cabecaESecoes(s, n, y);
    }
  }
}

/** Ordenada de cada estado numa linha do tempo (para o desenho e para o editor). */
export function niveisDaLinhaTempo(n: No): { coluna: number; topo: number; passo: number } {
  const estados = n.secoes[0] ?? [];
  const topo = n.y + 34;
  const passo = Math.min((n.a - 46) / Math.max(estados.length, 1), 28);
  return { coluna: 120, topo, passo };
}

function linhaTempo(s: Saida, n: No) {
  const { x, y, l, a } = n;
  s.retangulo(x, y, l, a, 0, 'uml-traco');
  const { coluna, topo, passo } = niveisDaLinhaTempo(n);
  s.caminho(`M${f(x + coluna)},${f(y)} V${f(y + a)}`, 'uml-traco');
  s.texto(x + 10, y + 20, n.nome, 'uml-nome', 'start');
  const estados = n.secoes[0] ?? [];
  const eventos = n.secoes[1] ?? [];
  const nivel = (i: number) => topo + 6 + i * passo;
  estados.forEach((e, i) => s.texto(x + coluna - 8, nivel(i) + 4, e.texto, 'uml-suave', 'end'));
  const serie = n.serie ?? [];
  if (!serie.length) return;
  const x0 = x + coluna + 12;
  let d = '';
  serie.forEach(([sx, e], k) => {
    const px = x0 + sx;
    const py = nivel(Math.min(e, Math.max(estados.length - 1, 0)));
    d += k === 0 ? `M${f(px)},${f(py)}` : ` H${f(px)} V${f(py)}`;
    const ev = eventos[k];
    if (ev && ev.texto && k > 0) {
      s.texto(px + 4, y + a - 6, ev.texto, 'uml-suave', 'start');
      s.caminho(`M${f(px)},${f(y + a - 18)} V${f(y + a)}`, 'uml-traco uml-pontilhado');
    }
  });
  d += ` H${f(x + l - 8)}`;
  s.s += `<path d="${d}" class="uml-ligacao" style="stroke-width:2"/>`;
}

// ===== ligações =======================================================================================

const centro = (n: No): P => [n.x + n.l / 2, n.y + n.a / 2];

function borda(n: No, para: P): P {
  const [cx, cy] = centro(n);
  const dx = para[0] - cx;
  const dy = para[1] - cy;
  if (Math.abs(dx) < 1e-6 && Math.abs(dy) < 1e-6) return [cx, cy];
  const rx = n.l / 2;
  const ry = n.a / 2;
  switch (n.forma) {
    case 'caso_uso':
    case 'inicial':
    case 'final':
    case 'final_fluxo':
    case 'historico':
    case 'bola':
    case 'colaboracao': {
      const k = 1 / Math.sqrt((dx / rx) ** 2 + (dy / ry) ** 2);
      return [cx + dx * k, cy + dy * k];
    }
    case 'decisao':
    case 'escolha': {
      const k = 1 / (Math.abs(dx) / rx + Math.abs(dy) / ry);
      return [cx + dx * k, cy + dy * k];
    }
    default: {
      const kx = Math.abs(dx) > 1e-9 ? rx / Math.abs(dx) : Infinity;
      const ky = Math.abs(dy) > 1e-9 ? ry / Math.abs(dy) : Infinity;
      const k = Math.min(kx, ky);
      return [cx + dx * k, cy + dy * k];
    }
  }
}

function xNaVida(d: Diagrama, vida: No, y: number, paraDireita: boolean): number {
  let x = vida.x + vida.l / 2;
  let melhor: No | null = null;
  for (const a of d.nos) {
    if (a.forma !== 'ativacao' || a.pai !== vida.id) continue;
    if (y >= a.y - 0.5 && y <= a.y + a.a + 0.5 && (!melhor || a.x > melhor.x)) melhor = a;
  }
  if (melhor) x = paraDireita ? melhor.x + melhor.l : melhor.x;
  return x;
}

function estiloLigacao(tipo: string): [string, string, string] {
  switch (tipo) {
    case 'heranca':
    case 'generalizacao_uc':
      return ['uml-ligacao', '', 'uml-triangulo'];
    case 'realizacao':
      return ['uml-ligacao uml-tracejado', '', 'uml-triangulo'];
    case 'composicao':
      return ['uml-ligacao', 'uml-losango-cheio', ''];
    case 'agregacao':
      return ['uml-ligacao', 'uml-losango', ''];
    case 'aninhamento':
      return ['uml-ligacao', 'uml-contencao', ''];
    case 'associacao_dirigida':
    case 'transicao':
    case 'fluxo':
    case 'assincrona':
      return ['uml-ligacao', '', 'uml-seta-aberta'];
    case 'dependencia':
    case 'inclusao':
    case 'extensao':
    case 'resposta':
    case 'criacao':
      return ['uml-ligacao uml-tracejado', '', 'uml-seta-aberta'];
    case 'mensagem':
      return ['uml-ligacao', '', 'uml-seta-cheia'];
    case 'extensao_perfil':
      return ['uml-ligacao', '', 'uml-triangulo-cheio'];
    case 'ancora':
      return ['uml-ligacao uml-tracejado', '', ''];
    default:
      return ['uml-ligacao', '', ''];
  }
}

const caminhoDe = (pontos: P[]) => pontos.map(([x, y], i) => `${i === 0 ? 'M' : ' L'}${f(x)},${f(y)}`).join('');

function traco(s: Saida, pontos: P[], tipo: string, toque: boolean) {
  const [classe, inicio, fim] = estiloLigacao(tipo);
  const dd = caminhoDe(pontos);
  s.s += `<path d="${dd}" class="${classe}"`;
  if (inicio) s.s += ` marker-start="url(#${inicio})"`;
  if (fim) s.s += ` marker-end="url(#${fim})"`;
  s.s += '/>';
  if (toque) s.s += `<path d="${dd}" class="uml-toque"/>`;
}

/** Os pontos por onde a ligação passa, como o desenho a traça (o editor usa para a seleção). */
export function pontosDaLigacao(d: Diagrama, g: Ligacao): P[] {
  const a = d.nos.find((n) => n.id === g.de);
  const b = d.nos.find((n) => n.id === g.para);
  if (!a || !b) return [];
  if (g.y !== undefined) {
    const y = g.y;
    if (a.id === b.id) {
      const x = xNaVida(d, a, y, true);
      const x2 = xNaVida(d, a, y + 18, true);
      return [[x, y], [x + 34, y], [x + 34, y + 18], [x2, y + 18]];
    }
    const direita = b.x > a.x;
    const x1 = xNaVida(d, a, y, direita);
    const x2 = g.tipo === 'criacao' ? (direita ? b.x : b.x + b.l) : xNaVida(d, b, y, !direita);
    return [[x1, y], [x2, y]];
  }
  if (a.id === b.id) {
    const x1 = a.x + a.l * 0.7;
    const y1 = a.y;
    const x2 = a.x + a.l;
    const y2 = a.y + a.a * 0.35;
    return [[x1, y1], [x1, y1 - 26], [x2 + 28, y1 - 26], [x2 + 28, y2], [x2, y2]];
  }
  const pts = g.pontos ?? [];
  const primeiro = pts[0] ?? centro(b);
  const ultimo = pts[pts.length - 1] ?? centro(a);
  return [borda(a, primeiro), ...pts, borda(b, ultimo)];
}

function ligacao(s: Saida, d: Diagrama, g: Ligacao, ocupados: Ret[], toque: boolean) {
  const a = d.nos.find((n) => n.id === g.de);
  const b = d.nos.find((n) => n.id === g.para);
  if (!a || !b) return;
  const pontos = pontosDaLigacao(d, g);
  if (g.y !== undefined) {
    mensagem(s, g, a, b, pontos, toque);
    return;
  }
  traco(s, pontos, g.tipo, toque);
  const k = Math.floor((pontos.length - 1) / 2);
  const p = pontos[k]!;
  const q = pontos[k + 1]!;
  const mx = (p[0] + q[0]) / 2;
  const my = (p[1] + q[1]) / 2;
  if (g.rotulo) s.texto(mx, my - 6, g.rotulo, 'uml-rotulo', 'middle');
  const ponta = (p: P, q: P, t: string) => {
    const dx = q[0] - p[0];
    const dy = q[1] - p[1];
    const len = Math.max(Math.hypot(dx, dy), 1);
    const ux = dx / len;
    const uy = dy / len;
    s.texto(p[0] + ux * 22 - uy * 12, p[1] + uy * 22 + ux * 12 + 4, t, 'uml-rotulo', 'middle');
  };
  if (g.multDe) ponta(pontos[0]!, pontos[1]!, g.multDe);
  if (g.multPara) ponta(pontos[pontos.length - 1]!, pontos[pontos.length - 2]!, g.multPara);
  if (!g.mensagens?.length) return;
  // mensagens do diagrama de comunicação: uma seta por sentido, com as mensagens empilhadas junto
  const dx = q[0] - p[0];
  const dy = q[1] - p[1];
  const len = Math.max(Math.hypot(dx, dy), 1);
  const ux = dx / len;
  const uy = dy / len;
  const [nx, ny] = a.id === b.id ? [uy, -ux] : [-uy, ux];
  for (const [lado, ida] of [[1, true], [-1, false]] as const) {
    const grupo = g.mensagens.filter((m) => m.ida === ida).map((m) => m.texto);
    if (!grupo.length) continue;
    const vx = nx * lado;
    const vy = ny * lado;
    const ancora = vx > 0.3 ? 'start' : vx < -0.3 ? 'end' : 'middle';
    const largura = Math.max(...grupo.map((t) => larguraTexto(t, 12)));
    const n = grupo.length;
    const lugar = (t: number) => {
      const cx = p[0] + dx * t;
      const cy = p[1] + dy * t;
      const bx = cx + vx * 14;
      const by = cy + vy * 14;
      const tx = bx + vx * 12;
      const ty = by + vy * 12;
      const y0 = vy >= 0 ? ty : ty - n * 15 + 4;
      const x0 = ancora === 'start' ? tx : ancora === 'end' ? tx - largura : tx - largura / 2;
      return { bx, by, tx, ty, r: [x0, y0, x0 + largura, y0 + n * 15 + 2] as Ret };
    };
    const cruza = (r: Ret, o: Ret) => r[0] < o[2] && o[0] < r[2] && r[1] < o[3] && o[1] < r[3];
    let escolhido = lugar(0.5);
    for (const t of [0.5, 0.38, 0.62, 0.28, 0.72, 0.2, 0.8]) {
      const l = lugar(t);
      if (!ocupados.some((o) => cruza(l.r, o))) {
        escolhido = l;
        break;
      }
    }
    const { bx, by, tx, ty, r } = escolhido;
    ocupados.push(r);
    const sinal = ida ? 1 : -1;
    s.s += `<path d="M${f(bx - ux * 14 * sinal)},${f(by - uy * 14 * sinal)} L${f(bx + ux * 14 * sinal)},${f(by + uy * 14 * sinal)}" class="uml-ligacao" marker-end="url(#uml-seta-cheia)"/>`;
    grupo.forEach((t, k) => {
      const y = vy >= 0 ? ty + 10 + k * 15 : ty - (n - 1 - k) * 15;
      s.texto(tx, y, t, 'uml-rotulo', ancora);
    });
  }
}

function mensagem(s: Saida, g: Ligacao, a: No, b: No, pontos: P[], toque: boolean) {
  traco(s, pontos, g.tipo, toque);
  if (!g.rotulo) return;
  const [x1, y] = pontos[0]!;
  if (a.id === b.id) {
    s.texto(x1 + 40, y + 4, g.rotulo, 'uml-rotulo', 'start');
    return;
  }
  const x2 = pontos[1]![0];
  const direita = b.x > a.x;
  const w = larguraTexto(g.rotulo, 12);
  if (w > Math.abs(x2 - x1) - 10) s.texto(x1 + (direita ? 6 : -6), y - 6, g.rotulo, 'uml-rotulo', direita ? 'start' : 'end');
  else s.texto((x1 + x2) / 2, y - 6, g.rotulo, 'uml-rotulo', 'middle');
}

/** Área invisível que pega o clique no elemento (só na tela do editor). */
function area(s: Saida, n: No) {
  const { x, y, l, a } = n;
  switch (n.forma) {
    case 'fragmento':
    case 'ref':
    case 'moldura':
    case 'sistema':
    case 'particao':
      // só a borda e a etiqueta: o miolo deixa passar o clique para o que está dentro
      s.s += `<rect x="${f(x)}" y="${f(y)}" width="${f(l)}" height="${f(a)}" class="uml-toque"/>`;
      s.s += `<rect x="${f(x)}" y="${f(y)}" width="${f(Math.min(l, 160))}" height="28" class="uml-area"/>`;
      break;
    case 'linha_vida':
    case 'linha_vida_ator': {
      const cx = x + l / 2;
      s.s += `<rect x="${f(x)}" y="${f(y)}" width="${f(l)}" height="${n.forma === 'linha_vida' ? CABECA_VIDA : 80}" class="uml-area"/>`;
      s.s += `<rect x="${f(cx - 9)}" y="${f(y)}" width="18" height="${f(a)}" class="uml-area"/>`;
      break;
    }
    default:
      s.s += `<rect x="${f(x - 2)}" y="${f(y - 2)}" width="${f(l + 4)}" height="${f(a + 4)}" class="uml-area"/>`;
  }
}

function profundidade(d: Diagrama, n: No): number {
  let p = 0;
  let atual = n.pai;
  while (atual) {
    p++;
    if (p > 16) break;
    atual = d.nos.find((x) => x.id === atual)?.pai;
  }
  return p;
}

/**
 * O desenho sem o <svg> de fora: nós (pais antes dos filhos) e ligações, cada
 * um num <g data-id>. `toque` põe um traço largo e invisível em cada ligação,
 * para o editor pegar o clique.
 */
export function corpo(d: Diagrama, toque = false): string {
  const s = new Saida();
  const ordem = d.nos.map((n, i) => ({ n, i, p: profundidade(d, n) }));
  ordem.sort((x, y) => x.p - y.p || Number(x.n.forma === 'ativacao') - Number(y.n.forma === 'ativacao') || x.i - y.i);
  for (const { n } of ordem) {
    s.s += `<g data-id="${xml(n.id)}">`;
    if (toque) area(s, n);
    no(s, d, n);
    s.s += '</g>';
  }
  const ocupados: Ret[] = d.nos.map((n) => [n.x - 4, n.y - 4, n.x + n.l + 4, n.y + n.a + 4]);
  for (const g of d.ligacoes) {
    s.s += `<g data-id="${xml(g.id)}">`;
    ligacao(s, d, g, ocupados, toque);
    s.s += '</g>';
  }
  return s.s;
}

export interface Cores {
  fundo: string;
  caixa: string;
  cabeca: string;
  borda: string;
  linha: string;
  tinta: string;
  suave: string;
  verde: string;
}

/** Arquivo SVG completo, com as cores dadas (as do tema da tela, na hora de baixar). */
export function arquivo(d: Diagrama, cores: Cores | null, fundo = true): string {
  const lim = limites(d);
  const margem = 32;
  let x0 = lim.x0 - margem;
  let y0 = lim.y0 - margem;
  let x1 = lim.x1 + margem;
  let y1 = lim.y1 + margem;
  if (!d.nos.length) {
    x0 = 0;
    y0 = 0;
    x1 = 320;
    y1 = 120;
  }
  // folga para rótulos fora das caixas
  x1 += 40;
  y1 += 8;
  const w = x1 - x0;
  const h = y1 - y0;
  const vars = cores
    ? `.uml{--uml-fundo:${cores.fundo};--uml-caixa:${cores.caixa};--uml-cabeca:${cores.cabeca};--uml-borda:${cores.borda};--uml-linha:${cores.linha};--uml-tinta:${cores.tinta};--uml-suave:${cores.suave};--uml-verde:${cores.verde}}`
    : '';
  const r = (v: number) => fixo(v, 0);
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" class="uml" width="${r(w)}" height="${r(h)}" viewBox="${r(x0)} ${r(y0)} ${r(w)} ${r(h)}">` +
    `<title>${xml(d.titulo)}</title><style>${vars}${ESTILO.replace(/\.uml-(toque|area)\{[^}]*\}/g, '')}</style>${marcadores()}` +
    (fundo ? `<rect class="uml-fundo" x="${r(x0)}" y="${r(y0)}" width="${r(w)}" height="${r(h)}"/>` : '') +
    corpo(d) +
    '</svg>\n'
  );
}
