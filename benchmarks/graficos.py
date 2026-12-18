"""Gera os gráficos de desempenho do README em assets/graficos/.

Os números vêm da tabela "Ordenação, funções, dicionários, textos e objetos (18/12/2026)" de
RESULTADOS.md (menor tempo de 5 rodadas, em ms). Uso: python3 benchmarks/graficos.py
"""

from pathlib import Path

# programa, Python, Java, Gandr (ms), em ordem de Gandr / Python
MEDIDAS = [
    ("laco_enquanto", 702, 49, 18),
    ("laco_numerico", 578, 49, 19),
    ("fibonacci", 101, 42, 13),
    ("ordenacao", 442, 107, 90),
    ("poo_metodos", 145, 44, 31),
    ("poo_campos", 139, 48, 50),
    ("funcoes", 149, 120, 71),
    ("dicionarios", 362, 186, 182),
    ("textos", 115, 266, 77),
    ("coletor", 195, 77, 338),
    ("estruturas", 145, 118, 356),
]

TEMAS = {
    "claro": {"texto": "#161614", "texto2": "#5d5b55", "linha": "#e4e2dc", "py": "#cfcbc2", "java": "#8f8c84", "gandr": "#1f9e66"},
    "escuro": {"texto": "#f4f2ee", "texto2": "#a19e95", "linha": "#2a2a27", "py": "#4a4843", "java": "#8f8c84", "gandr": "#34c27f"},
}

FONTE = "-apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, 'SF Mono', Menlo, Consolas, monospace"


def svg(tema: dict) -> str:
    larg, esq, dir_, topo = 880, 132, 70, 54
    linha_alt, barra, folga = 46, 9, 3
    area = larg - esq - dir_
    maximo = max(max(m[1:]) for m in MEDIDAS)
    alt = topo + linha_alt * len(MEDIDAS) + 34
    p = []
    p.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{larg}" height="{alt}" viewBox="0 0 {larg} {alt}" font-family="{FONTE}">')
    # legenda
    x = esq
    for nome, cor in (("Python 3.13", tema["py"]), ("Java 21", tema["java"]), ("Gandr", tema["gandr"])):
        p.append(f'<rect x="{x}" y="18" width="14" height="8" rx="2" fill="{cor}"/>')
        p.append(f'<text x="{x + 20}" y="26" font-size="13" fill="{tema["texto2"]}">{nome}</text>')
        x += 120
    p.append(f'<text x="{larg - 8}" y="26" font-size="12" text-anchor="end" fill="{tema["texto2"]}">ms, menos é melhor</text>')
    # grade
    for v in range(0, maximo + 1, 200):
        gx = esq + area * v / maximo
        p.append(f'<line x1="{gx:.1f}" y1="{topo - 8}" x2="{gx:.1f}" y2="{alt - 30}" stroke="{tema["linha"]}" stroke-width="1"/>')
        p.append(f'<text x="{gx:.1f}" y="{alt - 12}" font-size="11" text-anchor="middle" fill="{tema["texto2"]}" font-family="{MONO}">{v}</text>')
    for i, (nome, py, jv, g) in enumerate(MEDIDAS):
        y0 = topo + i * linha_alt
        meio = y0 + (3 * barra + 2 * folga) / 2
        p.append(f'<text x="{esq - 14}" y="{meio + 4:.1f}" font-size="12.5" text-anchor="end" fill="{tema["texto"]}" font-family="{MONO}">{nome}</text>')
        for j, (v, cor) in enumerate(((py, tema["py"]), (jv, tema["java"]), (g, tema["gandr"]))):
            by = y0 + j * (barra + folga)
            w = max(area * v / maximo, 2)
            p.append(f'<rect x="{esq}" y="{by}" width="{w:.1f}" height="{barra}" rx="2" fill="{cor}"/>')
            peso = ' font-weight="600"' if j == 2 else ""
            corv = tema["texto"] if j == 2 else tema["texto2"]
            p.append(f'<text x="{esq + w + 6:.1f}" y="{by + barra - 0.5}" font-size="10.5" fill="{corv}" font-family="{MONO}"{peso}>{v}</text>')
    p.append("</svg>")
    return "\n".join(p) + "\n"


def main() -> None:
    pasta = Path(__file__).resolve().parent.parent / "assets" / "graficos"
    pasta.mkdir(parents=True, exist_ok=True)
    for nome, tema in TEMAS.items():
        (pasta / f"desempenho-{nome}.svg").write_text(svg(tema), encoding="utf-8")


if __name__ == "__main__":
    main()
