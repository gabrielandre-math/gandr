"""Gera a logo do Gandr: o nome em minúsculas com o ponto verde, e a marca curta "g.".

Uso:
    python3 assets/fonte/gerar_logo.py caminho/para/Onest[wght].ttf

A fonte Onest é distribuída sob a SIL Open Font License e pode ser baixada do
repositório google/fonts (ofl/onest). Precisa de Python 3 com Pillow.
Grava assets/logo-claro.png (para fundo claro), assets/logo-escuro.png
(para fundo escuro) e assets/marca.png.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

ASSETS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONTE = sys.argv[1] if len(sys.argv) > 1 else 'Onest[wght].ttf'

TINTA_CLARO = (22, 22, 20)
TINTA_ESCURO = (244, 242, 238)
VERDE_CLARO = (31, 158, 102)
VERDE_ESCURO = (52, 194, 127)
S = 4           # supersampling
PESO = 620      # eixo de peso da fonte variável
TRACK = -0.035  # espaçamento entre letras, em fração do tamanho


def tinta(ch, f):
    """Caixa do desenho real de um caractere (sem as margens do avanço)."""
    lado = int(f.size * 1.6)
    m = Image.new('L', (lado, lado))
    ImageDraw.Draw(m).text((0, 0), ch, font=f, fill=255)
    return m.getbbox()


def palavra(txt, cor, verde, tam):
    f = ImageFont.truetype(FONTE, tam * S)
    f.set_variation_by_axes([PESO])
    xs, x = [], 0.0
    for ch in txt:
        xs.append(x)
        x += f.getlength(ch) + TRACK * tam * S
    asc, desc = f.getmetrics()
    pad = 0.2 * tam * S
    img = Image.new('RGBA', (int(x + f.getlength('.') + 2 * pad), int(asc + desc + pad)), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    for ch, xx in zip(txt, xs):
        d.text((pad + xx, pad / 2), ch, font=f, fill=cor)
    # o ponto fica a uma distância curta e fixa do desenho da última letra
    fim = pad + xs[-1] + tinta(txt[-1], f)[2]
    esq = tinta('.', f)[0]
    d.text((fim + 0.05 * tam * S - esq, pad / 2), '.', font=f, fill=verde)
    img = img.crop(img.getchannel('A').getbbox())
    m = int(0.12 * tam * S)
    out = Image.new('RGBA', (img.width + 2 * m, img.height + 2 * m), (0, 0, 0, 0))
    out.alpha_composite(img, (m, m))
    return out.resize((out.width // S, out.height // S), Image.LANCZOS)


def quadrado(img):
    lado = max(img.size)
    out = Image.new('RGBA', (lado, lado), (0, 0, 0, 0))
    out.alpha_composite(img, ((lado - img.width) // 2, (lado - img.height) // 2))
    return out


palavra('gandr', TINTA_CLARO, VERDE_CLARO, 320).save(os.path.join(ASSETS, 'logo-claro.png'), optimize=True)
palavra('gandr', TINTA_ESCURO, VERDE_ESCURO, 320).save(os.path.join(ASSETS, 'logo-escuro.png'), optimize=True)
quadrado(palavra('g', TINTA_CLARO, VERDE_CLARO, 480)).save(os.path.join(ASSETS, 'marca.png'), optimize=True)
