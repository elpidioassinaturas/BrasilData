"""Converte o SIM, o SINASC e o SEEG em Parquet pequenos, para o plugin ler por faixas de bytes.

    uv run --python 3.12 --with pyarrow --with pandas python scripts/dados_parquet.py saude PASTA_DBF SAIDA
    uv run --python 3.12 --with pyarrow --with pandas python scripts/dados_parquet.py seeg PASTA_CSV SAIDA

PASTA_DBF tem os DOBR<ano>.dbf (óbitos) e DNBR<ano>.dbf (nascidos) que o baixar_saude.py deixa;
PASTA_CSV, os gases_<UF>.csv do baixar_seeg.py. As tabelas são contagens, sem registro de pessoa,
em ordem de município, com grupos de linhas pequenos: uma consulta baixa só os da área.

- sim.parquet: mun (IBGE, 7 dígitos), ano, causa (a categoria da CID-10 como número: a letra, de
  1 a 26, vezes 100, mais os dois algarismos: I21 = 921), sexo (1 homem, 2 mulher, 0 ignorado),
  idade (0: menos de 1 ano; 1: 1 a 14; 2: 15 a 29; 3: 30 a 59; 4: 60 ou mais; 9: ignorada), obitos.
- sinasc.parquet: mun, ano, mae (0: menos de 20 anos; 1: 20 a 34; 2: 35 ou mais; 9), parto (1
  vaginal, 2 cesárea, 9), peso (1: menos de 2.500 g; 2: o resto; 9), consultas (1 a 4 do SINASC,
  4 = 7 ou mais; 9), nascidos.
- seeg.parquet: mun, ano, gas (1 CO2, 2 CH4, 3 N2O), setor (1
  agropecuária, 2 energia, 3 mudança de uso da terra, 4 resíduos, 5 processos industriais), tipo
  (1 emissão; 2 remoção, e toda parcela negativa, como o metano recuperado nos aterros), t
  (toneladas). O bunker fica de fora. É a mesma regra do retrato (resumir_seeg.py).
"""

from __future__ import annotations

import csv
import pathlib
import re
import struct
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import pandas as pd
import pyarrow as pa
import pyarrow.parquet as pq

RAIZ = pathlib.Path(__file__).resolve().parent.parent
LINHAS_POR_GRUPO = 100_000


def gravar(d: pd.DataFrame, destino: pathlib.Path) -> None:
    d = d.sort_values(list(d.columns[:-1]))
    pq.write_table(pa.Table.from_pandas(d, preserve_index=False), destino, compression="zstd", row_group_size=LINHAS_POR_GRUPO)
    print(destino.name, len(d), "linhas", destino.stat().st_size, "bytes", flush=True)


def municipios() -> dict[int, int]:
    """O código de 7 dígitos pelo de 6."""
    with open(RAIZ / "municipios.csv", encoding="utf8", newline="") as f:
        codigos = [int(m.group()) for linha in csv.reader(f) for c in linha[:3] if (m := re.fullmatch(r"\d{7}", c))]
    return {c // 10: c for c in codigos}


def dbf(caminho: pathlib.Path, campos: list[str]) -> pd.DataFrame:
    """Os campos pedidos de um DBF, lidos de uma vez (a largura dos registros é fixa)."""
    with open(caminho, "rb") as f:
        n, cabecalho, registro = struct.unpack("<IHH", f.read(32)[4:12])
        descr = f.read(cabecalho - 32)
    onde, pos = {}, 1
    for i in range(0, len(descr) - 31, 32):
        if descr[i] == 13:
            break
        onde[descr[i : i + 11].split(b"\0")[0].decode()] = (pos, descr[i + 16])
        pos += descr[i + 16]
    tipo = np.dtype({"names": campos, "formats": [f"S{onde[c][1]}" for c in campos], "offsets": [onde[c][0] for c in campos], "itemsize": registro})
    dados = np.memmap(caminho, dtype=tipo, mode="r", offset=cabecalho, shape=(n,))
    return pd.DataFrame({c: np.char.strip(np.asarray(dados[c])) for c in campos})


def numero(s: pd.Series) -> pd.Series:
    return pd.to_numeric(s.str.decode("ascii", "ignore"), errors="coerce")


def residencia(s: pd.Series, cod: dict[int, int]) -> pd.Series:
    return pd.to_numeric(s.str.decode("ascii", "ignore").str[:6], errors="coerce").map(cod)


def contar(d: pd.DataFrame, nome: str) -> pd.DataFrame:
    d = d.dropna(subset=["mun"]).astype({"mun": "int32"})
    return d.groupby(list(d.columns)).size().rename(nome).astype("int32").reset_index()


def sim(caminho: pathlib.Path, cod: dict[int, int]) -> pd.DataFrame:
    b = dbf(caminho, ["CODMUNRES", "IDADE", "SEXO", "CAUSABAS"])
    causa = b.CAUSABAS.str.decode("ascii", "ignore").str.upper()
    letra = causa.str[:1].map({chr(64 + i): i for i in range(1, 27)})
    causa = (letra * 100 + pd.to_numeric(causa.str[1:3], errors="coerce")).fillna(0)
    # A idade: a unidade (0 a 3: menos de 1 ano; 4: anos; 5: mais de 100 anos) e o número.
    bruta = b.IDADE.str.decode("ascii", "ignore")
    unidade, valor = pd.to_numeric(bruta.str[:1], errors="coerce"), pd.to_numeric(bruta.str[1:], errors="coerce")
    idade = np.select(
        [unidade <= 3, unidade == 5, (unidade == 4) & (valor < 1), (unidade == 4) & (valor < 15), (unidade == 4) & (valor < 30), (unidade == 4) & (valor < 60), unidade == 4],
        [0, 4, 0, 1, 2, 3, 4],
        9,
    )
    sexo = numero(b.SEXO)
    d = pd.DataFrame({"mun": residencia(b.CODMUNRES, cod), "ano": int(caminho.stem[-4:]), "causa": causa.astype("int16"), "sexo": sexo.where(sexo.isin([1, 2]), 0).astype("int8"), "idade": idade.astype("int8")})
    return contar(d.astype({"ano": "int16"}), "obitos")


def sinasc(caminho: pathlib.Path, cod: dict[int, int]) -> pd.DataFrame:
    b = dbf(caminho, ["CODMUNRES", "IDADEMAE", "PARTO", "PESO", "CONSULTAS"])
    mae, parto, peso, consultas = (numero(b[c]) for c in ["IDADEMAE", "PARTO", "PESO", "CONSULTAS"])
    d = pd.DataFrame(
        {
            "mun": residencia(b.CODMUNRES, cod),
            "ano": int(caminho.stem[-4:]),
            "mae": np.select([mae.isna() | (mae == 0) | (mae == 99), mae < 20, mae < 35], [9, 0, 1], 2),
            "parto": parto.where(parto.isin([1, 2]), 9),
            "peso": np.select([peso.isna() | (peso == 0) | (peso == 9999), peso < 2500], [9, 1], 2),
            "consultas": consultas.where(consultas.isin([1, 2, 3, 4]), 9),
        }
    )
    return contar(d.astype({"ano": "int16", "mae": "int8", "parto": "int8", "peso": "int8", "consultas": "int8"}), "nascidos")


def saude(entrada: pathlib.Path, saida: pathlib.Path) -> None:
    cod = municipios()
    for prefixo, ler, nome in [("DOBR", sim, "sim"), ("DNBR", sinasc, "sinasc")]:
        with ThreadPoolExecutor(3) as e:
            partes = list(e.map(lambda p: ler(p, cod), sorted(entrada.glob(f"{prefixo}????.dbf"))))
        gravar(pd.concat(partes), saida / f"{nome}.parquet")


SETORES = {"Agropecuária": 1, "Energia": 2, "Mudança de Uso da Terra e Floresta": 3, "Resíduos": 4, "Processos Industriais": 5}
GASES = {"CO2 (t)": 1, "CH4 (t)": 2, "N2O (t)": 3}


def seeg_uf(caminho: pathlib.Path) -> pd.DataFrame:
    cab = pd.read_csv(caminho, nrows=0, encoding="utf-8-sig").columns
    anos = [c for c in cab if c.isdigit() and int(c) >= 1990]
    fixas = ["Setor de emissão", "Emissão/Remoção/Bunker", "Gás", "IBGE"]
    d = pd.read_csv(caminho, usecols=fixas + anos, encoding="utf-8-sig", dtype={c: "category" for c in fixas[:3]})
    d["mun"] = pd.to_numeric(d["IBGE"], errors="coerce")
    d["gas"] = d["Gás"].astype(str).map(GASES)
    d["setor"] = d["Setor de emissão"].astype(str).map(SETORES)
    tipo = d["Emissão/Remoção/Bunker"].astype(str)
    chaves = ["mun", "gas", "setor", "tipo"]
    v, remocao = d[anos].fillna(0), (tipo == "Remoção").to_numpy()[:, None]
    partes = [(1, v.where((v >= 0) & ~remocao, 0)), (2, v.where((v < 0) | remocao, 0))]
    d = pd.concat([d[["mun", "gas", "setor"]].assign(tipo=n).join(x)[tipo != "Bunker"] for n, x in partes])
    d = d.dropna(subset=chaves).groupby(chaves)[anos].sum().reset_index()
    d = d.melt(chaves, var_name="ano", value_name="t")
    d = d[d.t != 0].astype({"mun": "int32", "ano": "int16", "gas": "int8", "setor": "int8", "tipo": "int8", "t": "float32"})
    return d[["mun", "ano", "gas", "setor", "tipo", "t"]]


def seeg(entrada: pathlib.Path, saida: pathlib.Path) -> None:
    with ThreadPoolExecutor(4) as e:
        partes = list(e.map(seeg_uf, sorted(entrada.glob("gases_*.csv"))))
    gravar(pd.concat(partes), saida / "seeg.parquet")


if __name__ == "__main__":
    entrada, saida = pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
    saida.mkdir(parents=True, exist_ok=True)
    {"saude": saude, "seeg": seeg}[sys.argv[1]](entrada, saida)
