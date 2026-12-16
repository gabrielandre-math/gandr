"""Gera a Onest em WOFF2 só com os caracteres latinos (português incluído).

A Onest (licença OFL) fica inteira em src/assets/fontes/Onest-wght.ttf, como
fonte; a página carrega só o WOFF2 que este script gera ao lado.

Uso: python3 scripts/subconjunto-fonte.py   (precisa de: pip install fonttools brotli)
"""

from pathlib import Path

from fontTools import subset

pasta = Path(__file__).resolve().parent.parent / "src" / "assets" / "fontes"
origem = pasta / "Onest-wght.ttf"
destino = pasta / "Onest-wght-latin.woff2"

# A mesma faixa "latin" das fontes do Google: ASCII, Latin-1 (acentos do
# português, ², º, ª), aspas e travessões tipográficos, setas e o euro.
FAIXAS = (
    "U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,"
    "U+0304,U+0308,U+0329,U+2000-206F,U+2074,U+20AC,U+2122,U+2190-2199,"
    "U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD"
)

subset.main(
    [
        str(origem),
        f"--unicodes={FAIXAS}",
        "--layout-features=*",
        "--flavor=woff2",
        f"--output-file={destino}",
    ]
)
print(f"{destino.name}: {origem.stat().st_size} -> {destino.stat().st_size} bytes")
