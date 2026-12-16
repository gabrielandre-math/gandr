"""Gera o ícone da aba, o ícone da tela inicial e a imagem de compartilhamento.

Saídas em public/ (copiadas sem mudar o nome para a raiz do site):
  favicon.svg            a marca "g." com o ponto verde, clara ou escura
                         conforme o tema do navegador
  favicon-32.png         a mesma marca, para navegadores sem ícone SVG
  apple-touch-icon.png   180 x 180, para a tela inicial do celular
  og.png                 1200 x 630, a prévia do link no WhatsApp e no LinkedIn

Uso: python3 scripts/gerar-icones.py   (precisa de: pip install fonttools pillow)
A fonte é a Onest (OFL), em src/assets/fontes/Onest-wght.ttf.
"""

from pathlib import Path

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image, ImageDraw, ImageFont

SITE = Path(__file__).resolve().parent.parent
TTF = SITE / "src" / "assets" / "fontes" / "Onest-wght.ttf"
SAIDA = SITE / "public"
SAIDA.mkdir(exist_ok=True)

PESO = 620  # o mesmo peso da logo (assets/fonte/gerar_logo.py)
TINTA_CLARO, VERDE_CLARO = "#161614", "#1f9e66"
TINTA_ESCURO, VERDE_ESCURO = "#f4f2ee", "#34c27f"
FUNDO_ESCURO = "#0c0c0b"


# ---------------------------------------------------------------- favicon.svg

fonte = instantiateVariableFont(TTFont(TTF), {"wght": PESO})
glifos = fonte.getGlyphSet()
cmap = fonte.getBestCmap()
g = glifos[cmap[ord("g")]]
ponto = glifos[cmap[ord(".")]]

bg = BoundsPen(glifos)
g.draw(bg)
gx0, gy0, gx1, gy1 = bg.bounds
bp = BoundsPen(glifos)
ponto.draw(bp)
px0, py0, px1, py1 = bp.bounds

folga = 0.05 * 1000  # mesma distância curta entre a letra e o ponto da logo
desloc_ponto = gx1 + folga - px0
x0, x1 = gx0, desloc_ponto + px1
y0, y1 = gy0, gy1
lado = max(x1 - x0, y1 - y0) * 1.12
cx, cy = (x0 + x1) / 2, (y0 + y1) / 2


def caminho(glifo, dx):
    pen = SVGPathPen(glifos)
    # y da fonte cresce para cima; no SVG, para baixo
    glifo.draw(TransformPen(pen, (1, 0, 0, -1, dx - cx + lado / 2, cy + lado / 2)))
    import re

    return re.sub(r"-?\d+\.\d+", lambda n: f"{float(n.group()):.1f}".rstrip("0").rstrip("."), pen.getCommands())


svg = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {lado:.0f} {lado:.0f}">
<style>.t{{fill:{TINTA_CLARO}}}.p{{fill:{VERDE_CLARO}}}@media (prefers-color-scheme:dark){{.t{{fill:{TINTA_ESCURO}}}.p{{fill:{VERDE_ESCURO}}}}}</style>
<path class="t" d="{caminho(g, 0)}"/>
<path class="p" d="{caminho(ponto, desloc_ponto)}"/>
</svg>
"""
(SAIDA / "favicon.svg").write_text(svg, encoding="utf-8")


# ---------------------------------------------------------------- PNGs

def fonte_pil(tamanho, peso):
    f = ImageFont.truetype(str(TTF), tamanho)
    f.set_variation_by_axes([peso])
    return f


def marca(tamanho_px, tinta, verde):
    """A marca "g." centrada num quadrado transparente de tamanho_px."""
    S = 4
    f = fonte_pil(int(tamanho_px * 0.95 * S), PESO)
    img = Image.new("RGBA", (tamanho_px * S * 2, tamanho_px * S * 2), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.text((tamanho_px * S // 4, 0), "g", font=f, fill=tinta)
    caixa_g = img.getchannel("A").getbbox()
    camada = Image.new("RGBA", img.size, (0, 0, 0, 0))
    dp = ImageDraw.Draw(camada)
    esq = f.getbbox(".")[0]
    dp.text((caixa_g[2] + 0.05 * f.size - esq, 0), ".", font=f, fill=verde)
    img.alpha_composite(camada)
    img = img.crop(img.getchannel("A").getbbox())
    lado = int(max(img.size) * 1.12)
    out = Image.new("RGBA", (lado, lado), (0, 0, 0, 0))
    out.alpha_composite(img, ((lado - img.width) // 2, (lado - img.height) // 2))
    return out.resize((tamanho_px, tamanho_px), Image.LANCZOS)


marca(32, TINTA_CLARO, VERDE_CLARO).save(SAIDA / "favicon-32.png", optimize=True)

toque = Image.new("RGBA", (180, 180), FUNDO_ESCURO)
toque.alpha_composite(marca(124, TINTA_ESCURO, VERDE_ESCURO), (28, 28))
toque.convert("RGB").save(SAIDA / "apple-touch-icon.png", optimize=True)


# ---------------------------------------------------------------- og.png

L, A, S = 1200, 630, 2
og = Image.new("RGB", (L * S, A * S), FUNDO_ESCURO)
d = ImageDraw.Draw(og)
m = 88 * S

# logo "gandr." no alto, com o ponto perto do desenho do "r", como na logo
f_logo = fonte_pil(64 * S, PESO)
camada = Image.new("L", og.size, 0)
dl = ImageDraw.Draw(camada)
x = m
trilha = -0.035 * f_logo.size
for ch in "gandr":
    dl.text((x, m), ch, font=f_logo, fill=255)
    x += f_logo.getlength(ch) + trilha
fim_r = camada.getbbox()[2]
og.paste(TINTA_ESCURO, mask=camada)
d.text((fim_r + 0.05 * f_logo.size - f_logo.getbbox(".")[0], m), ".", font=f_logo, fill=VERDE_ESCURO)

# frase do topo do site
f_tit = fonte_pil(62 * S, 560)
y = 262 * S
for linha, cor in (
    ("Algoritmos e orientação a objetos", TINTA_ESCURO),
    ("em português,", TINTA_ESCURO),
    ("antes de C# e Java.", "#6b6861"),
):
    d.text((m, y), linha, font=f_tit, fill=cor)
    y += 74 * S

f_rod = fonte_pil(26 * S, 480)
d.text((m, 528 * S), "Linguagem de programação para estudantes, escrita em Rust", font=f_rod, fill="#a19e95")

og.resize((L, A), Image.LANCZOS).save(SAIDA / "og.png", optimize=True)

for nome in ("favicon.svg", "favicon-32.png", "apple-touch-icon.png", "og.png"):
    print(nome, (SAIDA / nome).stat().st_size, "bytes")
