"""Escreve os Parquet pequenos de testes/ que o teste de src/parquet_remoto.rs lê.

    uv run --python 3.12 --with pyarrow python scripts/parquet_de_teste.py
"""

import pathlib

import pyarrow as pa
import pyarrow.parquet as pq

PASTA = pathlib.Path(__file__).resolve().parent.parent / "testes"
N = 3000
tabela = pa.table(
    {
        "mun": pa.array([100 + i // 1000 for i in range(N)], pa.int32()),
        "peso": pa.array([i / 4 for i in range(N)], pa.float64()),
        "texto": pa.array([None if i % 5 == 0 else str(i % 7) for i in range(N)], pa.string()),
    }
)
PASTA.mkdir(exist_ok=True)
for compressao in ("snappy", "zstd"):
    for versao in ("1.0", "2.0"):
        pq.write_table(
            tabela,
            PASTA / f"{compressao}_v{versao[0]}.parquet",
            compression=compressao,
            data_page_version=versao,
            row_group_size=1000,
        )
