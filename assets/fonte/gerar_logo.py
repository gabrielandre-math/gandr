"""Gera a logo do Gandr: a marca 3D e as versões com o nome.

A forma é desenhada do zero por traçado de raios sobre funções de distância
(um arco em forma de G e uma esfera), sem imagens de terceiros.

Uso:
    python3 assets/fonte/gerar_logo.py [caminho da fonte Inter Display SemiBold]

Precisa de Python 3 com numpy e Pillow. Grava assets/marca.png,
assets/logo-claro.png (para fundo claro) e assets/logo-escuro.png (para fundo escuro).
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ASSETS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONTE = sys.argv[1] if len(sys.argv) > 1 else '/usr/share/fonts/opentype/inter/InterDisplay-SemiBold.otf'


N = 1024
SS = 2
W = H = N * SS

def norm(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)

def rot(ax, ay, az):
    cx, sx = np.cos(ax), np.sin(ax)
    cy, sy = np.cos(ay), np.sin(ay)
    cz, sz = np.cos(az), np.sin(az)
    Rx = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rz = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return Rx @ Ry @ Rz

# objeto: arco grosso (G) + esfera
R_OBJ = rot(-0.30, 0.34, 0.0)
GAP = np.radians(42.0)       # meia abertura do arco
GAP_DIR = np.radians(30.0)   # abertura voltada para a direita e para cima
RA, RB = 1.0, 0.36
SPH_C = np.array([0.50, -0.02, 0.10])
SPH_R = 0.27

def sd_capped_torus(p):
    # abertura centrada no eixo +y; giramos para apontar para a direita
    a = -np.pi / 2 - GAP_DIR
    ca, sa = np.cos(a), np.sin(a)
    x = p[..., 0] * ca - p[..., 1] * sa
    y = p[..., 0] * sa + p[..., 1] * ca
    z = p[..., 2]
    x = np.abs(x)
    sc = (np.sin(np.pi - GAP), np.cos(np.pi - GAP))
    k = np.where(sc[1] * x > sc[0] * y, x * sc[0] + y * sc[1], np.sqrt(x * x + y * y))
    return np.sqrt(np.maximum(x * x + y * y + z * z + RA * RA - 2 * RA * k, 0)) - RB

def scene(p):
    q = p @ R_OBJ  # p em coordenadas do objeto (R ortogonal: p @ R == R^T p)
    d1 = sd_capped_torus(q)
    d2 = np.linalg.norm(q - SPH_C, axis=-1) - SPH_R
    return d1, d2

def sdf(p):
    d1, d2 = scene(p)
    return np.minimum(d1, d2)

# câmera
cam = np.array([0.0, 0.0, 6.2])
fov = 0.36
ys, xs = np.mgrid[0:H, 0:W]
u = (xs + 0.5) / W * 2 - 1
v = 1 - (ys + 0.5) / H * 2
dirs = norm(np.stack([u * fov, v * fov, -np.ones_like(u)], -1)).reshape(-1, 3)
orig = np.broadcast_to(cam, dirs.shape).copy()

t = np.zeros(len(dirs))
hit = np.zeros(len(dirs), bool)
alive = np.ones(len(dirs), bool)
for i in range(160):
    idx = np.nonzero(alive)[0]
    if len(idx) == 0:
        break
    p = orig[idx] + dirs[idx] * t[idx, None]
    d = sdf(p)
    t[idx] += d
    h = d < 1e-4
    hit[idx[h]] = True
    far = t[idx] > 12
    alive[idx[h | far]] = False

hi = np.nonzero(hit)[0]
P = orig[hi] + dirs[hi] * t[hi, None]
e = 1e-3
nx = sdf(P + [e, 0, 0]) - sdf(P - [e, 0, 0])
ny = sdf(P + [0, e, 0]) - sdf(P - [0, e, 0])
nz = sdf(P + [0, 0, e]) - sdf(P - [0, 0, e])
Nn = norm(np.stack([nx, ny, nz], -1))
V = -dirs[hi]

d1, d2 = scene(P)
is_sph = d2 < d1

def hexrgb(h):
    h = h.lstrip('#')
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)]) / 255.0

def lin(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)

COR_ARCO = lin(hexrgb('#1f5a43'))
COR_ESF = lin(hexrgb('#f0a33a'))
alb = np.where(is_sph[:, None], COR_ESF, COR_ARCO)

def soft_shadow(P, L, k=10.0):
    res = np.ones(len(P))
    tt = np.full(len(P), 0.02)
    for i in range(48):
        d = sdf(P + L * tt[:, None])
        res = np.minimum(res, np.clip(k * d / tt, 0, 1))
        tt += np.clip(d, 0.01, 0.25)
    return np.clip(res, 0, 1) ** 1.5

def ao(P, Nn):
    occ = np.zeros(len(P))
    sca = 1.0
    for i in range(6):
        hh = 0.02 + 0.09 * i
        d = sdf(P + Nn * hh)
        occ += (hh - d) * sca
        sca *= 0.75
    return np.clip(1 - 1.6 * occ, 0, 1)

Lk = norm(np.array([-0.55, 0.75, 0.55]))
Lf = norm(np.array([0.8, 0.1, 0.5]))
Lr = norm(np.array([0.2, -0.3, -1.0]))
sh = soft_shadow(P, Lk)
A = ao(P, Nn)
dk = np.clip((Nn * Lk).sum(-1), 0, 1) * sh
df = np.clip((Nn * Lf).sum(-1), 0, 1)
hemi = 0.5 + 0.5 * Nn[:, 1]
Hk = norm(Lk + V)
spec = np.clip((Nn * Hk).sum(-1), 0, 1) ** 48 * sh
fres = (1 - np.clip((Nn * V).sum(-1), 0, 1)) ** 4
rim = np.clip((Nn * Lr).sum(-1), 0, 1)

col = alb * (2.3 * dk[:, None] + 0.35 * df[:, None] + (0.28 + 0.22 * hemi[:, None]) * A[:, None])
col += (0.30 * spec)[:, None]
col += (0.18 * fres * A)[:, None] * (alb * 0.6 + 0.4)
col += (0.12 * rim * A)[:, None] * alb
# tonemap suave
col = col / (1 + 0.15 * col)
col = np.where(col <= 0.0031308, col * 12.92, 1.055 * np.clip(col, 0, None) ** (1 / 2.4) - 0.055)

img = np.zeros((len(dirs), 4))
img[hi, :3] = np.clip(col, 0, 1)
img[hi, 3] = 1
img = img.reshape(H, W, 4)
# reduz (supersampling) com alfa pré-multiplicado
pm = img.copy()
pm[..., :3] *= pm[..., 3:4]
pm = pm.reshape(N, SS, N, SS, 4).mean((1, 3))
a = pm[..., 3:4]
rgb = np.where(a > 0, pm[..., :3] / np.maximum(a, 1e-6), 0)
out = np.concatenate([rgb, a], -1)
forma = Image.fromarray((out * 255 + 0.5).astype(np.uint8), 'RGBA')

# composição
src = forma
bb = src.getchannel('A').point(lambda v: 255 if v > 4 else 0).getbbox()
mark = src.crop(bb)
# marca quadrada com margem
s = max(mark.size); pad = int(s * 0.08); S = s + 2 * pad
sq = Image.new('RGBA', (S, S), (0, 0, 0, 0))
sq.alpha_composite(mark, ((S - mark.width) // 2, (S - mark.height) // 2))
sq.resize((512, 512), Image.LANCZOS).save(os.path.join(ASSETS, 'marca.png'), optimize=True)

def logo(ink, out):
    H = 360
    m = mark.resize((round(mark.width * H / mark.height), H), Image.LANCZOS)
    font = ImageFont.truetype(FONTE, 250)
    txt = 'Gandr'
    tmp = ImageDraw.Draw(Image.new('L', (10, 10)))
    l, t, r, b = tmp.textbbox((0, 0), txt, font=font)
    gap = 70
    pad = 40
    W = pad + m.width + gap + (r - l) + pad
    Hc = H + 2 * pad
    img = Image.new('RGBA', (W, Hc), (0, 0, 0, 0))
    img.alpha_composite(m, (pad, pad))
    d = ImageDraw.Draw(img)
    # alinha a altura das maiúsculas ao centro da marca
    cap_top = d.textbbox((0, 0), 'G', font=font)[1]
    cap_bot = d.textbbox((0, 0), 'G', font=font)[3]
    y = pad + H / 2 - (cap_top + cap_bot) / 2
    d.text((pad + m.width + gap - l, y), txt, font=font, fill=ink)
    pass
    img.save(out, optimize=True)
    print(out, img.size)

logo((24, 36, 31, 255), os.path.join(ASSETS, 'logo-claro.png'))
logo((236, 240, 237, 255), os.path.join(ASSETS, 'logo-escuro.png'))
