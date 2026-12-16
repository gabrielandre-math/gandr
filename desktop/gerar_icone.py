"""Gera o ícone do app de computador: a marca curta "g." clara, com o ponto
verde, sobre um quadrado liso da cor da tinta (o tema escuro do editor).

Uso:
    python3 desktop/gerar_icone.py
    npx --prefix web/ui tauri icon desktop/icone.png -o desktop/src-tauri/icons

Usa a fonte Onest que o editor já traz (web/fontes, SIL Open Font License) e
precisa de Python 3 com Pillow.
"""
import os

from PIL import Image, ImageDraw, ImageFont

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, '..', 'web', 'fontes', 'Onest-wght.ttf')
FUNDO = (22, 22, 20)
LETRA = (244, 242, 238)
VERDE = (52, 194, 127)
LADO = 1024
S = 4
PESO = 620

f = ImageFont.truetype(FONTE, 640 * S)
f.set_variation_by_axes([PESO])
camada = Image.new('RGBA', (LADO * S, LADO * S), (0, 0, 0, 0))
d = ImageDraw.Draw(camada)


def caixa(ch):
    m = Image.new('L', (int(f.size * 1.6),) * 2)
    ImageDraw.Draw(m).text((0, 0), ch, font=f, fill=255)
    return m.getbbox()


g, ponto = caixa('g'), caixa('.')
vao = int(0.05 * 640 * S)
largura = (g[2] - g[0]) + vao + (ponto[2] - ponto[0])
asc, _ = f.getmetrics()
# centra o conjunto pela caixa da tinta: do alto do "g" ao fim da perna
x = (LADO * S - largura) // 2 - g[0]
y = (LADO * S - (g[3] - g[1])) // 2 - g[1]
d.text((x, y), 'g', font=f, fill=LETRA)
d.text((x + g[2] + vao - ponto[0], y), '.', font=f, fill=VERDE)

icone = Image.new('RGBA', (LADO * S, LADO * S), FUNDO + (255,))
icone.alpha_composite(camada)
icone.resize((LADO, LADO), Image.LANCZOS).save(os.path.join(AQUI, 'icone.png'), optimize=True)
