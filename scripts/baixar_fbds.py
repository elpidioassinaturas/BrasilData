"""Monta o fbds.csv: a pasta de cada município no repositório da FBDS que não segue a regra.

    py -3.12 scripts/baixar_fbds.py [--paginas PASTA]

O mapeamento em alta resolução da FBDS (geo.fbds.org.br) guarda os shapefiles de cada município em
`{UF}/{PASTA}/HIDROGRAFIA/{UF}_{código}_RIOS_SIMPLES.shp`, e a pasta tem o nome do município, não o
código: em maiúsculas, sem acentos nem apóstrofos, com `_` no lugar dos espaços e hífens (a regra de
`fbds::pasta_pela_regra`, no plugin). Este script lê a lista de pastas de cada UF (as páginas do
h5ai, 1,3 MB ao todo) e grava, só para os municípios em que a regra erra, o código e a pasta certa;
a pasta vazia diz que o município não foi mapeado (o Pampa no RS, o Pantanal em MS e MT). Rode de
novo quando a FBDS publicar estados novos e confira o diff. Com `--paginas`, lê as páginas já
salvas (`AC.html`, `AL.html`...) em vez de pedi-las ao servidor.
"""

import argparse
import csv
import pathlib
import re
import unicodedata
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://geo.fbds.org.br"

# Os municípios cuja pasta tem a grafia antiga do nome (ou outro nome), pelo código do IBGE.
GRAFIAS = {
    "2928505": "SANTA_TERESINHA",  # Santa Terezinha (BA)
    "2922250": "MUQUEM_DE_SAO_FRANCISCO",  # Muquém do São Francisco
    "2306306": "ITAPAGE",  # Itapajé
    "3165206": "SAO_THOME_DAS_LETRAS",  # São Tomé das Letras
    "3122900": "DONA_EUSEBIA",  # Dona Euzébia
    "3105509": "BARAO_DE_MONTE_ALTO",  # Barão do Monte Alto
    "5107008": "POXOREO",  # Poxoréu
    "2401206": "ARES",  # Arez
    "2400208": "ACU",  # Açu
    "2401305": "AUGUSTO_SEVERO",  # Campo Grande (RN), antes Augusto Severo
    "1400605": "SAO_LUIZ",  # São Luiz (RR), o Anauá do nome
    "2800100": "AMPARO_DE_SAO_FRANCISCO",  # Amparo do São Francisco
    "2802601": "GRACHO_CARDOSO",  # Graccho Cardoso
    "3516101": "FLORINIA",  # Florínea
    "3550001": "SAO_LUIS_DO_PARAITINGA",  # São Luiz do Paraitinga
    "1708254": "FORTALEZA_DO_TABOCAO",  # Tabocão, antes Fortaleza do Tabocão
}


def regra(nome: str) -> str:
    """A pasta pela regra: maiúsculas, sem acentos nem apóstrofos, `_` no lugar dos espaços e hífens."""
    t = unicodedata.normalize("NFKD", nome).encode("ascii", "ignore").decode().upper()
    return t.replace("'", "").replace(" ", "_").replace("-", "_")


def dobrar(t: str) -> str:
    """Só as letras e os números, em maiúsculas e sem acentos, para comparar nomes."""
    t = unicodedata.normalize("NFKD", t).encode("ascii", "ignore").decode().upper()
    return re.sub(r"[^A-Z0-9]", "", t)


def pastas_da_uf(uf: str, salvas: pathlib.Path | None) -> list[str]:
    """As pastas de municípios da UF, com o nome decodificado (`FEIRA NOVA`, `TEUTÔNIA`)."""
    if salvas:
        html = (salvas / f"{uf}.html").read_text(encoding="utf-8", errors="replace")
    else:
        # O servidor recusa (403) o agente padrão do urllib.
        pedido = urllib.request.Request(f"{BASE}/{uf}/", headers={"User-Agent": "Mozilla/5.0 (BrasilData)"})
        with urllib.request.urlopen(pedido, timeout=120) as r:
            html = r.read().decode("utf-8", errors="replace")
    return [urllib.parse.unquote(p) for p in re.findall(rf'href="/{uf}/([^"/]+)/"', html)]


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--paginas", type=pathlib.Path, help="pasta com as páginas das UFs já salvas")
    a = ap.parse_args()
    with open(ROOT / "municipios.csv", encoding="utf-8", newline="") as f:
        municipios = list(csv.DictReader(f))
    linhas = []
    for uf in sorted({m["uf"] for m in municipios}):
        pastas = pastas_da_uf(uf, a.paginas)
        por_nome = {}
        for p in pastas:
            por_nome.setdefault(dobrar(p), p)
        for m in (m for m in municipios if m["uf"] == uf):
            if regra(m["nome"]) in pastas:
                continue
            certa = GRAFIAS.get(m["codigo"])
            p = certa if certa in pastas else por_nome.get(dobrar(m["nome"]), "")
            linhas.append((m["codigo"], p))
    linhas.sort()
    with open(ROOT / "fbds.csv", "w", encoding="utf-8", newline="\n") as f:
        f.write("codigo,pasta\n")
        for c, p in linhas:
            f.write(f"{c},{p}\n")
    sem = sum(1 for _, p in linhas if not p)
    print(f"fbds.csv: {len(linhas)} exceções à regra, {sem} municípios sem mapeamento")


if __name__ == "__main__":
    main()
