"""Gera a logo do Gandr em vetor, parada e animada, a partir da Onest.

Uso: python3 gerar-logo.py pasta-de-saida
Precisa de fonttools. O desenho é o de assets/fonte/gerar_logo.py (peso 620, entreletra -0,035); a única diferença é o
ponto, que aqui é um círculo exato. A animação é CSS dentro do SVG.
"""
import os
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

AQUI = os.path.dirname(os.path.abspath(__file__))
SAIDA = sys.argv[1] if len(sys.argv) > 1 else AQUI
f = instantiateVariableFont(TTFont(os.path.join(AQUI, '../src/assets/fontes/Onest-wght.ttf')), {'wght': 620})
glifos, mapa = f.getGlyphSet(), f.getBestCmap()

letras, x = [], 0.0
for ch in 'gandr':
    g = glifos[mapa[ord(ch)]]
    b = BoundsPen(glifos)
    g.draw(b)
    p = SVGPathPen(glifos, lambda v: str(round(v)))
    g.draw(TransformPen(p, (1, 0, 0, -1, x, 0)))
    letras.append({'ch': ch, 'd': p.getCommands(), 'meio': round(x + (b.bounds[0] + b.bounds[2]) / 2), 'fim': x + b.bounds[2]})
    x += g.width - 35
R = 79
PX, PY = round(letras[-1]['fim'] + 50 + R), -68          # onde o ponto mora
CAIXA = f'0 -940 {PX + R + 38} 1220'                      # espaço em cima para os saltos
CAIXA_JUSTA = f'38 -712 {PX + R - 38} 956'

# ---------------------------------------------------------------- animação
T = 1700
queda, salto = 190, 185
contatos = [queda + i * salto for i in range(5)]
pouso = contatos[-1] + 230
pct = lambda ms: f'{100 * ms / T:.2f}%'
SOBE, DESCE = 'cubic-bezier(.33,.67,.67,1)', 'cubic-bezier(.33,0,.67,.33)'

eixo_x = [(0, letras[0]['meio'])] + [(c, l['meio']) for c, l in zip(contatos, letras)] + [(pouso, PX), (T, PX)]
kx = ''.join(f'{pct(t)}{{transform:translateX({v - PX}px)}}' for t, v in eixo_x)

chao = 0
ky = [(0, -900, DESCE)]
for i, c in enumerate(contatos):
    ky.append((c, chao, SOBE))
    prox = contatos[i + 1] if i < 4 else pouso
    ky.append(((c + prox) / 2, -600 if i < 4 else -780, DESCE))
ky += [(pouso, chao, SOBE), (pouso + 95, -150, DESCE), (pouso + 190, chao, SOBE), (pouso + 235, -34, DESCE), (pouso + 280, chao, 'linear'), (T, chao, 'linear')]
kyt = ''.join(f'{pct(t)}{{transform:translateY({v}px);animation-timing-function:{e}}}' for t, v, e in ky)

ks = [(0, .9, 1.12)]
for t, forca in [(c, .3) for c in contatos] + [(pouso, .38), (pouso + 190, .16)]:
    ks += [(t - 26, .92, 1.09), (t + 6, 1 + forca, 1 / (1 + forca)), (t + 58, .95, 1.05)]
ks += [(pouso + 290, 1, 1), (T, 1, 1)]
kst = ''.join(f'{pct(t)}{{transform:scale({a:.3f},{b:.3f})}}' for t, a, b in ks)

LETRA = '0%{transform:scale(1.25,0)}34%{transform:scale(.93,1.13)}58%{transform:scale(1.03,.965)}80%{transform:scale(.992,1.01)}100%{transform:none}'

CSS = (
    f'.l{{transform-box:view-box;animation:gl 400ms cubic-bezier(.3,.6,.4,1) both}}'
    + ''.join(f'.l{i}{{transform-origin:{l["meio"]}px 0px;animation-delay:{contatos[i]}ms}}' for i, l in enumerate(letras))
    + f'.x{{animation:gx {T}ms linear both}}.y{{animation:gy {T}ms both}}.p{{transform-box:view-box;transform-origin:{PX}px {PY + R}px;animation:gp {T}ms linear both}}'
    + f'@keyframes gl{{{LETRA}}}@keyframes gx{{{kx}}}@keyframes gy{{{kyt}}}@keyframes gp{{{kst}}}'
    + '@media (prefers-reduced-motion:reduce){.l,.x,.y,.p{animation:none}}'
)


def miolo():
    c = ''.join(f'<path class="l l{i}" d="{l["d"]}"/>' for i, l in enumerate(letras))
    return c, f'<g class="x"><g class="y"><circle class="p" cx="{PX}" cy="{PY}" r="{R}"/></g></g>'


for nome, tinta, verde in (('claro', '#161614', '#1f9e66'), ('escuro', '#f4f2ee', '#34c27f')):
    c, p = miolo()
    for tipo, caixa, css in (('logo', CAIXA_JUSTA, ''), ('logo-animada', CAIXA, f'<style>{CSS}</style>')):
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{caixa}" role="img" aria-label="gandr"><title>gandr.</title>{css}'
               f'<g fill="{tinta}">{c}</g><g fill="{verde}">{p}</g></svg>\n')
        if not css:
            svg = svg.replace(' class="x"', '').replace(' class="y"', '').replace(' class="p"', '')
        with open(os.path.join(SAIDA, f'{tipo}-{nome}.svg'), 'w', encoding='utf-8') as a:
            a.write(svg)

c, p = miolo()
with open(os.path.join(AQUI, 'logo.js'), 'w', encoding='utf-8') as a:
    a.write('// Gerado por gerar-logo.py. A mesma logo dos SVGs, para pôr dentro da página.\n'
            f"window.LOGO = {{\n  caixa: '{CAIXA_JUSTA}',\n  letras: `{c}`,\n  ponto: `{p}`,\n  css: `{CSS}`,\n  duracao: {T},\n}};\n")
print('caixa', CAIXA_JUSTA, 'ponto', PX, PY, R)
