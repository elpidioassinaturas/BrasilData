"""Recorta o Brasil dos dois mapas de classe dominante do GLWD v2, para a release dados-glwd-v2.

    uv run --with rasterio python scripts/glwd_areas_umidas.py saida/

Lê do ZIP do Figshare (925 MB) só os dois arquivos que usa, por pedidos parciais, confere o CRC deles
e grava `glwd_v2_brasil_mais_de_50.tif` e `glwd_v2_brasil_qualquer.tif`: COG, EPSG:4326, células de 15″
e os valores do original (0: sem área úmida; 1 a 33: a classe; 255: sem dado). As visões reduzidas são
pela célula mais próxima: a classe mais frequente apagaria os rios estreitos.
"""

import struct
import sys
import urllib.request
import zlib
from pathlib import Path

import numpy as np
import rasterio
from rasterio.shutil import copy as copiar
from rasterio.transform import from_origin
from rasterio.windows import Window

ZIP = "https://ndownloader.figshare.com/files/54001814"
ARQUIVOS = {
    "GLWD_v2_0_main_class_50pct.tif": ("glwd_v2_brasil_mais_de_50.tif", "células com mais de 50% de área úmida"),
    "GLWD_v2_0_main_class.tif": ("glwd_v2_brasil_qualquer.tif", "células com qualquer área úmida"),
}
# A caixa do Brasil, com as ilhas oceânicas, em graus (a mesma das luzes noturnas).
OESTE, SUL, LESTE, NORTE = -74.05, -34.0, -28.75, 5.35
CELULA = 1 / 240


def pedaco(a: int, b: int) -> tuple[bytes, int]:
    r = urllib.request.Request(ZIP, headers={"User-Agent": "curl/8", "Range": f"bytes={a}-{b}"})
    with urllib.request.urlopen(r, timeout=300) as x:
        assert x.status == 206, x.status
        return x.read(), int(x.headers["Content-Range"].split("/")[1])


def extrair(pasta: Path) -> None:
    _, n = pedaco(0, 0)
    fim, _ = pedaco(n - 65536, n - 1)
    i = fim.rfind(b"PK\5\6")
    tam, ini = struct.unpack("<II", fim[i + 12 : i + 20])
    c, _ = pedaco(ini, ini + tam - 1)
    p = 0
    while c[p : p + 4] == b"PK\1\2":
        crc, comp, _, nl, el, cl = struct.unpack("<IIIHHH", c[p + 16 : p + 34])
        onde = struct.unpack("<I", c[p + 42 : p + 46])[0]
        nome = c[p + 46 : p + 46 + nl].decode().split("/")[-1]
        p += 46 + nl + el + cl
        if nome not in ARQUIVOS or (pasta / nome).exists():
            continue
        h, _ = pedaco(onde, onde + 29)
        dados = onde + 30 + sum(struct.unpack("<HH", h[26:30]))
        d = zlib.decompress(pedaco(dados, dados + comp - 1)[0], -15)
        assert zlib.crc32(d) == crc, nome
        (pasta / nome).write_bytes(d)


def main() -> None:
    pasta = Path(sys.argv[1])
    pasta.mkdir(parents=True, exist_ok=True)
    extrair(pasta)
    for origem, (saida, o_que) in ARQUIVOS.items():
        with rasterio.open(pasta / origem) as d:
            g = d.transform.a
            assert (d.width, d.height, d.count, d.dtypes[0], d.nodata) == (86400, 33600, 1, "uint8", 255) and abs(g - CELULA) < 1e-9, d.profile
            c0, l0 = round((OESTE - d.transform.c) / g), round((d.transform.f - NORTE) / g)
            nc, nl = round((LESTE - OESTE) / g), round((NORTE - SUL) / g)
            a = d.read(1, window=Window(c0, l0, nc, nl))
            x0, y0 = round(d.transform.c) + c0 * CELULA, round(d.transform.f) - l0 * CELULA
        assert set(np.unique(a)) <= {*range(34), 255}
        perfil = {"driver": "GTiff", "width": nc, "height": nl, "count": 1, "dtype": "uint8", "nodata": 255, "crs": "EPSG:4326", "transform": from_origin(x0, y0, CELULA, CELULA)}
        with rasterio.MemoryFile() as m:
            with m.open(**perfil) as d:
                d.write(a, 1)
                d.update_tags(
                    TITULO=f"Classe dominante de área úmida, {o_que} (GLWD v2, recorte do Brasil)",
                    FONTE="Lehner, B. et al. (2025), GLWD v2, doi:10.6084/m9.figshare.28519994, CC BY 4.0",
                )
            with m.open() as d:
                copiar(d, pasta / saida, driver="COG", compress="DEFLATE", level=9, blocksize=512, overview_resampling="nearest", overview_count=5)
        with rasterio.open(pasta / saida) as d:
            assert (d.read(1) == a).all()
            print(saida, (pasta / saida).stat().st_size // 1024, "KB;", d.shape, "; visões", d.overviews(1), "; com classe %.2f%%" % (100 * ((a > 0) & (a < 255)).mean()))


if __name__ == "__main__":
    main()
