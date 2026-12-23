"""Gera as imagens do instalador do Windows: a lateral das telas de início e de
fim e o cabeçalho das telas do meio, com a logo do Gandr.

Uso:
    python3 desktop/instalador/gerar_imagens.py

Cada imagem sai em cinco tamanhos, para telas de 100% a 200%. O
instalador escolhe o tamanho na hora (ver ganchos.nsh), e assim a logo não fica
borrada. Usa a fonte Onest que o editor já traz (web/fontes, SIL Open Font
License) e precisa de Python 3 com Pillow.
"""
import os

from PIL import Image, ImageDraw, ImageFont

AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = os.path.join(AQUI, '..', '..', 'web', 'fontes', 'Onest-wght.ttf')
SAIDA = os.path.join(AQUI, 'imagens')

TINTA = (22, 22, 20)
BRANCO = (255, 255, 255)
CLARO = (244, 242, 238)
FUNDO_CLARO = (44, 44, 40)
VERDE = (31, 158, 102)
VERDE_NO_ESCURO = (52, 194, 127)
S = 4
PESO = 620
TRACK = -0.035

# Tamanho em pixels do espaço de cada imagem na janela, por escala da tela. Não
# cresce certinho com a escala, porque depende da largura da letra do Windows:
# estes números foram medidos com a "MS Shell Dlg" de 8 pontos.
LATERAL = {100: (164, 314), 125: (218, 386), 150: (245, 482), 175: (300, 579), 200: (327, 603)}
CABECALHO = {100: (150, 57), 125: (200, 70), 150: (225, 88), 175: (275, 105), 200: (300, 109)}


def logo(txt, cor, verde, altura_da_fonte):
    """O nome com o ponto verde, recortado na tinta, em S vezes o tamanho."""
    f = ImageFont.truetype(FONTE, round(altura_da_fonte * S))
    f.set_variation_by_axes([PESO])

    def caixa(ch):
        m = Image.new('L', (int(f.size * 1.6),) * 2)
        ImageDraw.Draw(m).text((0, 0), ch, font=f, fill=255)
        return m.getbbox()

    img = Image.new('RGBA', (int(f.size * (len(txt) + 1)), int(f.size * 1.8)), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    x = f.size * 0.2
    for ch in txt:
        d.text((x, 0), ch, font=f, fill=cor)
        ultimo, x = x, x + f.getlength(ch) + TRACK * f.size
    ponto = ultimo + caixa(txt[-1])[2] + 0.05 * f.size - caixa('.')[0]
    d.text((ponto, 0), '.', font=f, fill=verde)
    return img.crop(img.getchannel('A').getbbox())


def salvar(img, nome, escala):
    img.convert('RGB').save(os.path.join(SAIDA, f'{nome}-{escala}.bmp'))


def lateral(l, a):
    img = Image.new('RGBA', (l * S, a * S), TINTA + (255,))
    # a marca curta "g." enorme, cortada pela borda de baixo
    grande = logo('g', FUNDO_CLARO, VERDE_NO_ESCURO, l * 1.28)
    img.paste(grande, (round(l * -0.01 * S), round(a * S - grande.height * 0.80)), grande)
    marca = logo('gandr', CLARO, VERDE_NO_ESCURO, l * 0.235)
    img.alpha_composite(marca, (round(l * 0.12 * S), round(l * 0.14 * S)))
    return img.resize((l, a), Image.LANCZOS)


def cabecalho(l, a):
    img = Image.new('RGBA', (l * S, a * S), BRANCO + (255,))
    marca = logo('gandr', TINTA, VERDE, a * 0.46)
    x = l * S - marca.width - round(a * 0.28 * S)
    img.alpha_composite(marca, (x, (a * S - marca.height) // 2))
    return img.resize((l, a), Image.LANCZOS)


os.makedirs(SAIDA, exist_ok=True)
for escala, (l, a) in LATERAL.items():
    salvar(lateral(l, a), 'lateral', escala)
for escala, (l, a) in CABECALHO.items():
    salvar(cabecalho(l, a), 'cabecalho', escala)
