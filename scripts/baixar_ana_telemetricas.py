"""Baixa a lista das estações telemétricas da ANA para o ana_telemetricas.csv e o .bin, embutidos no plugin.

    python scripts/baixar_ana_telemetricas.py

O comando Vazão nas estações (ANA) lê a telemetria de cada estação da área
(`ServiceANA.asmx/DadosHidrometeorologicos`), que vem sem coordenadas; elas vêm destas tabelas, pelo
código da estação. A lista das estações telemétricas (`ListaEstacoesTelemetricas`, cerca de 4 MB)
passa do limite de 2 MB do `host.fetch`, e o serviço não filtra por retângulo.

- ana_telemetricas.csv: codigo (8 dígitos), nome, rio, origem (RHN, Setor Elétrico, CotaOnline,
  Açudes Semiárido, Setores Regulados; mais de uma quando a estação se repete na lista, separadas
  por " e "), operadora (a sigla), municipio (o "Município-UF" da ANA), lon e lat; em ordem de código.
  Ficam de fora os poços e as estações desativadas do Inpe/Sivam.
- ana_telemetricas.bin: um registro de 16 bytes por estação, na mesma ordem: o código, a longitude
  e a latitude (inteiros em milionésimos de grau) e onde começa a linha dela no CSV (u32 e i32,
  little-endian). O plugin percorre os registros e só lê a linha das estações da área.

As estações mudam pouco; rode de novo antes de cada versão e confira o diff.
"""

import io
import pathlib
import struct
import urllib.request
import xml.etree.ElementTree as ET

ROOT = pathlib.Path(__file__).resolve().parent.parent
URL = "https://telemetriaws1.ana.gov.br/ServiceANA.asmx/ListaEstacoesTelemetricas?statusEstacoes=0&origem=0"
FORA = ("Poços", "Inpe/Sivam(desativadas)")


def texto(t: str | None) -> str:
    """Sem espaços sobrando e sem a vírgula (o plugin separa as colunas por ela, sem aspas)."""
    return " ".join((t or "").split()).replace(",", ";")


def sigla(operadora: str) -> str:
    """A sigla de "00082 - SGB-CPRM - Serviço Geológico do Brasil"."""
    partes = [p.strip() for p in operadora.split(" - ")]
    return partes[1] if len(partes) > 1 else partes[0]


def main() -> None:
    req = urllib.request.Request(URL, headers={"User-Agent": "BrasilData (plugin do RustGIS)"})
    with urllib.request.urlopen(req, timeout=180) as r:
        raiz = ET.fromstring(r.read())
    estacoes: dict[int, dict] = {}
    for t in raiz.iter("Table"):
        e = {c.tag: c.text for c in t}
        if e.get("Origem") in FORA or not e.get("Latitude") or not e.get("Longitude"):
            continue
        cod = int(e["CodEstacao"])
        lat, lon = float(e["Latitude"]), float(e["Longitude"])
        if not (-34.5 < lat < 6 and -75 < lon < -28):
            continue
        origem = texto(e.get("Origem"))
        if cod in estacoes:
            if origem not in estacoes[cod]["origem"]:
                estacoes[cod]["origem"].append(origem)
            continue
        estacoes[cod] = {
            "nome": texto(e.get("NomeEstacao")),
            "rio": texto(e.get("NomeRio")),
            "origem": [origem],
            "operadora": texto(sigla(e.get("Operadora") or "")),
            "municipio": texto(e.get("Municipio-UF")),
            "lon": round(lon * 1e6),
            "lat": round(lat * 1e6),
        }
    saida = io.StringIO()
    saida.write("codigo,nome,rio,origem,operadora,municipio,lon,lat\n")
    registros = bytearray()
    for cod in sorted(estacoes):
        e = estacoes[cod]
        inicio = len(saida.getvalue().encode("utf-8"))
        registros += struct.pack("<Iiii", cod, e["lon"], e["lat"], inicio)
        coord = lambda v: f"{v / 1e6:.6f}".rstrip("0").rstrip(".")
        campos = [f"{cod:08d}", e["nome"], e["rio"], " e ".join(e["origem"]), e["operadora"], e["municipio"], coord(e["lon"]), coord(e["lat"])]
        saida.write(",".join(campos) + "\n")
    (ROOT / "ana_telemetricas.csv").write_bytes(saida.getvalue().encode("utf-8"))
    (ROOT / "ana_telemetricas.bin").write_bytes(bytes(registros))
    origens: dict[str, int] = {}
    for e in estacoes.values():
        for o in e["origem"]:
            origens[o] = origens.get(o, 0) + 1
    print(len(estacoes), "estações:", ", ".join(f"{n} {o}" for o, n in sorted(origens.items())))


if __name__ == "__main__":
    main()
