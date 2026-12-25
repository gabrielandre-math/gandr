"""Gera o ícone do Gandr: o Broto, a vírgula com olhos em que o ponto da logo se transforma.

Uso, na raiz do repositório (precisa de Python 3 com Pillow e do npm ci de web/ui):
    python3 desktop/gerar_icone.py

Saídas:
  desktop/icone.png          1024 x 1024, sem fundo
  desktop/src-tauri/icons/   os tamanhos do app; no Mac, sobre a cor do papel, porque o sistema pede um fundo
  assets/icone.svg, .png     a aba do navegador (editor) e a landing
  site/proposta/             favicon.svg e apple-touch-icon.png

Os de 16 a 32 pontos têm olhos maiores e encaixados na grade, porque reduzir o desenho grande borra.
"""
import os
import re
import shutil
import subprocess
import tempfile

from PIL import Image, ImageDraw

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
ICONES = os.path.join(AQUI, 'src-tauri', 'icons')
CORPO = 'M .08 -.92 C .62 -.92 .98 -.55 .98 -.03 C .98 .62 .5 1.02 -.38 1.06 C -.62 1.07 -.68 .82 -.48 .7 C -.36 .63 -.3 .56 -.28 .49 C -.66 .4 -.86 .16 -.86 -.12 C -.86 -.58 -.46 -.92 .08 -.92 Z'
VERDE, PAPEL = (31, 158, 102), (244, 242, 238)
nums = [float(n) for n in re.findall(r'-?\d*\.?\d+', CORPO)]
pts, a = [], nums[:2]
for i in range(2, len(nums), 6):
    b, c, d = nums[i:i + 2], nums[i + 2:i + 4], nums[i + 4:i + 6]
    for k in range(1, 61):
        t = k / 60
        pts.append([(1 - t) ** 3 * a[j] + 3 * (1 - t) ** 2 * t * b[j] + 3 * (1 - t) * t * t * c[j] + t ** 3 * d[j] for j in (0, 1)])
    a = d
# olhos: centro x, centro y, largura, altura, inclinação em graus
OLHOS = {'normal': [(0.2, -0.16, 0.27, 0.54, 4), (0.63, -0.18, 0.23, 0.5, 9)], 32: [(0.13, -0.16, 0.3, 0.62, 0), (0.63, -0.16, 0.3, 0.62, 0)]}


def desenhar(lado, margem, fundo=None, raio=0, olhos='normal', cor=VERDE):
    s = 8 if lado <= 512 else 4
    im = Image.new('RGBA', (lado * s, lado * s), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    if fundo:
        d.rounded_rectangle((0, 0, lado * s - 1, lado * s - 1), raio * lado * s, fill=fundo + (255,))
    e = lado * s * (1 - 2 * margem) / 1.98
    ox, oy = lado * s / 2 - 0.06 * e, lado * s / 2 - 0.07 * e
    d.polygon([(ox + x * e, oy + y * e) for x, y in pts], fill=cor + (255,))
    for x, y, w, h, g in OLHOS[olhos]:
        o = Image.new('L', im.size, 0)
        ImageDraw.Draw(o).rounded_rectangle((ox + (x - w / 2) * e, oy + (y - h / 2) * e, ox + (x + w / 2) * e, oy + (y + h / 2) * e), w / 2 * e, fill=255)
        o = o.rotate(-g, resample=Image.BICUBIC, center=(ox + x * e, oy + y * e))
        im.paste((255, 255, 255, 255), (0, 0), o)
    return im.resize((lado, lado), Image.LANCZOS)


def miudo():
    """O de 16: corpo reduzido e os olhos postos ponto a ponto, dois de largura por quatro de altura."""
    im = Image.new('RGBA', (128, 128), (0, 0, 0, 0))
    e = 128 / 1.98
    ImageDraw.Draw(im).polygon([(64 + (x - 0.06) * e, 64 + (y - 0.07) * e) for x, y in pts], fill=VERDE + (255,))
    im = im.resize((16, 16), Image.LANCZOS)
    for x in (7, 8, 11, 12):
        for y in (4, 5, 6, 7):
            im.putpixel((x, y), (255, 255, 255, 255))
    return im


def tauri(origem, saida):
    subprocess.run(['npx', '--prefix', 'web/ui', 'tauri', 'icon', origem, '-o', saida], cwd=RAIZ, check=True, stdout=subprocess.DEVNULL)


grande = os.path.join(AQUI, 'icone.png')
desenhar(1024, 0.04).save(grande, optimize=True)
with tempfile.TemporaryDirectory() as t:
    tauri(grande, f'{t}/todos')
    desenhar(1024, 0.2, PAPEL, 0.2237).save(f'{t}/mac.png')
    mac = Image.new('RGBA', (1024, 1024), (0, 0, 0, 0))  # a margem que o Mac deixa em volta do ícone
    mac.alpha_composite(Image.open(f'{t}/mac.png').resize((824, 824), Image.LANCZOS), (100, 100))
    mac.save(f'{t}/mac.png')
    tauri(f'{t}/mac.png', f'{t}/mac')
    for n in os.listdir(ICONES):
        shutil.copy(f'{t}/todos/{n}', f'{ICONES}/{n}')
    shutil.copy(f'{t}/mac/icon.icns', f'{ICONES}/icon.icns')
p32 = desenhar(32, 0.0, olhos=32)
p32.save(f'{ICONES}/32x32.png')
tamanhos = [miudo(), desenhar(24, 0.0, olhos=32), p32] + [desenhar(n, 0.02) for n in (48, 64, 256)]
tamanhos[-1].save(f'{ICONES}/icon.ico', sizes=[i.size for i in tamanhos], append_images=tamanhos[:-1])

olho = ''.join(f'<rect x="{x - w / 2:.3f}" y="{y - h / 2:.3f}" width="{w}" height="{h}" rx="{w / 2:.3f}" transform="rotate({g} {x} {y})"/>' for x, y, w, h, g in OLHOS['normal'])
svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1.015 -1.005 2.15 2.15"><path fill="#1f9e66" d="{CORPO}"/><g fill="#fff">{olho}</g></svg>\n'
for f in ('assets/icone.svg', 'site/proposta/favicon.svg'):
    with open(os.path.join(RAIZ, f), 'w') as a:
        a.write(svg)
desenhar(512, 0.04).save(os.path.join(RAIZ, 'assets', 'icone.png'), optimize=True)
desenhar(180, 0.17, PAPEL).convert('RGB').save(os.path.join(RAIZ, 'site', 'proposta', 'apple-touch-icon.png'), optimize=True)
