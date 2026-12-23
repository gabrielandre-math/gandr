"""Junta os quadros do gravar.mjs numa animação em laço (WebP ou GIF, pela extensão).

    python3 assets/telas/montar.py /tmp/quadros-claro assets/telas/editor-claro.webp

Precisa do Pillow. Os cantos ficam arredondados, com o fundo transparente.
"""

import json
import os
import sys

from PIL import Image, ImageDraw

pasta, destino = sys.argv[1:3]
lista = json.load(open(os.path.join(pasta, "quadros.json")))
lista = [q for q in lista if q["ms"] > 0]
gif = destino.endswith(".gif")

primeiro = Image.open(os.path.join(pasta, lista[0]["arquivo"]))
grande = Image.new("L", (primeiro.width * 4, primeiro.height * 4), 0)
ImageDraw.Draw(grande).rounded_rectangle(
    (0, 0, grande.width - 1, grande.height - 1), 64, fill=255
)
mascara = grande.resize(primeiro.size, Image.LANCZOS)


def quadro(q):
    im = Image.open(os.path.join(pasta, q["arquivo"]))
    if gif:
        return im.convert("RGB").quantize(255, dither=0)
    # tons arredondados de 4 em 4: não se nota, e o arquivo perde um quarto do tamanho
    im = im.convert("RGB").point([min(255, (v + 2) // 4 * 4) for v in range(256)] * 3).convert("RGBA")
    im.putalpha(mascara)
    return im


extra = {} if gif else {"lossless": True, "quality": 80, "method": 4, "minimize_size": True}
quadro(lista[0]).save(
    destino,
    save_all=True,
    append_images=(quadro(q) for q in lista[1:]),
    duration=[q["ms"] for q in lista],
    loop=0,
    **extra,
)
segundos = sum(q["ms"] for q in lista) / 1000
print(f"{destino}: {len(lista)} quadros, {segundos:.1f} s, {os.path.getsize(destino) / 1e6:.2f} MB")
