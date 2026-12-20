#!/usr/bin/env python3
"""Mede a maior área que cada camada do BrasilData traz sem erro, no rustgis-cli.

    py -3.12 scripts/package.py               (antes: o plugin em dist/brasildata)
    python scripts/limites_area.py            (todas as camadas que ainda não têm medida)
    python scripts/limites_area.py --ids elevacao prodes      (só essas, de novo)
    python scripts/limites_area.py --todas    (mede tudo de novo)
    python scripts/limites_area.py --tabela   (só refaz docs/limites-area.md e .csv do cache)

Cada camada roda numa escada de quadrados em volta de um centro dentro da cobertura dela (o lado em
graus de ESCADA, e por fim o Brasil inteiro), cada degrau num rustgis-cli novo: escolher-area com o
retângulo e o comando com os parâmetros padrão. A busca é binária na escada (supõe que, se uma área
falha, uma maior também falha) e, entre o último degrau que passou e o primeiro que falhou, mais dois
lados no meio (média geométrica). Um degrau que passa de TEMPO segundos conta como falha ("lento").

O resultado de cada degrau vai para target/limites_area/degraus.jsonl (o cache: uma nova rodada só
mede o que falta) e a tabela, para docs/limites-area.csv e docs/limites-area.md. A área é a do
retângulo envolvente, em km², a mesma que src/limites.rs compara. Camadas novas entram sozinhas:
basta estarem no plugin.json.
"""

from __future__ import annotations

import argparse
import concurrent.futures as cf
import csv
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CACHE = ROOT / "target" / "limites_area" / "degraus.jsonl"
CSV = ROOT / "docs" / "limites-area.csv"
MD = ROOT / "docs" / "limites-area.md"

# Lado do quadrado, em graus; o último degrau é o Brasil inteiro ("br").
ESCADA: list[float | str] = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, "br"]
TEMPO = 300
BRASIL = [-73.9831, -33.7439, -32.4026, 5.2673]

# Comandos que não trazem dado da área (a própria área, a grade, utilidades).
FORA = {
    "area-selecao", "area-desenho", "area-municipio", "grade", "painel", "escolher-area",
    "layout", "fontes", "atualizacao", "sobre", "amostra-aleatoria", "amostra-estratificada",
    "amostra-sistematica", "servidores-inde",
}

# O centro (lon, lat) da escada, dentro da cobertura de cada camada; o padrão é o centro de MG.
PADRAO = (-44.5, -18.5)
CENTROS: dict[str, tuple[float, float]] = {
    "zee-df": (-47.8, -15.8),
    "zee-pr": (-51.5, -24.6),
    "zee-pr-litoral": (-48.6, -25.5),
    "zee-ro": (-63.0, -11.0),
    "zee-se-maritimo": (-37.0, -11.2),
    "deter-amazonia": (-52.0, -5.0),
    "chm-amazonia": (-60.0, -3.0),
    "amazonia-legal": (-52.0, -5.0),
    "prodes": (-52.0, -5.0),
    "semiarido": (-40.0, -9.0),
    "area-sudene": (-40.0, -9.0),
    "matopiba": (-46.0, -9.0),
    "municipios-costeiros": (-40.3, -20.3),
    "mapbiomas-costeira": (-40.3, -20.3),
    "anp-campos": (-40.5, -22.0),
    "anp-blocos": (-40.5, -22.0),
    "anp-pocos": (-40.5, -22.0),
    "anp-bacias": (-40.5, -22.0),
    "prodes-amazonia": (-52.0, -5.0),
    "prodes-cerrado": (-47.5, -15.5),
    "prodes-caatinga": (-40.0, -8.0),
    "prodes-mata-atlantica": (-43.5, -21.5),
    "prodes-pantanal": (-57.0, -18.5),
    "prodes-pampa": (-54.0, -30.5),
    # Em cima de uma feição de cada camada da ANA, para o primeiro degrau não vir vazio.
    "ana-gestao": (-46.843, -13.989),
    "ana-enquadramento": (-46.843, -13.989),
    "ana-alocacao": (-47.333, -15.402),
    "ana-snisb": (-47.158, -15.599),
    "ana-rimas": (-45.853, -14.59),
    "ana-rnqa": (-44.79, -18.85),
    "ana-iqa": (-44.955, -18.847),
    "ana-ete": (-44.435, -18.359),
}

# Os temas que só vêm por um comando que os agrupa (AGRUPADOS, em src/catalogo.rs) são medidos
# pelo comando, com o parâmetro que escolhe o tema: o valor é o id do tema sem o prefixo.
PARAM_DO_GRUPO = {
    "ana-gestao": ("camada", "ana-"),
    "aneel-usinas": ("tipo", "aneel-"),
    "prodes": ("bioma", "prodes-"),
    "inpe-focos": ("periodo", "inpe-focos-"),
}


def agrupados() -> dict[str, tuple[str, dict]]:
    """O comando e os parâmetros de cada tema agrupado que dá para medir."""
    txt = (ROOT / "src" / "catalogo.rs").read_text(encoding="utf-8")
    bloco = txt.split("pub const AGRUPADOS", 1)[1].split("];", 1)[0]
    out = {}
    for tema, cmd in re.findall(r'\("([^"]+)", "([^"]+)"\)', bloco):
        if cmd in PARAM_DO_GRUPO:
            p, prefixo = PARAM_DO_GRUPO[cmd]
            out[tema] = (cmd, {p: tema.removeprefix(prefixo)})
    return out


AGRUPADOS = agrupados()


def centro(cid: str) -> tuple[float, float]:
    """O centro da escada da camada `cid` (num tema agrupado sem centro, o do comando que o agrupa)."""
    if cid in CENTROS:
        return CENTROS[cid]
    return CENTROS.get(AGRUPADOS.get(cid, (cid, {}))[0], PADRAO)


def retangulo(cid: str, lado: float | str) -> list[float]:
    """O retângulo [oeste, sul, leste, norte] do degrau `lado` da camada `cid`."""
    if lado == "br":
        return BRASIL
    x, y = centro(cid)
    h = float(lado) / 2
    return [round(x - h, 4), round(y - h, 4), round(x + h, 4), round(y + h, 4)]


def km2(r: list[float]) -> float:
    """A área do retângulo `r` (graus), em km², numa esfera de raio 6.371 km."""
    raio = 6371.0088
    return (
        raio * raio * math.radians(r[2] - r[0])
        * abs(math.sin(math.radians(r[3])) - math.sin(math.radians(r[1])))
    )


def texto(b: bytes) -> str:
    """A saída do rustgis-cli: UTF-8, ou a página de código do Windows (cp1252) no console."""
    try:
        return b.decode("utf-8")
    except UnicodeDecodeError:
        return b.decode("cp1252", errors="replace")


def classe(rc: int, err: str, cid: str) -> tuple[str, str]:
    """O resultado de um degrau ("ok", "limite", "vazio", "erro") e a mensagem do comando."""
    linhas = [ln for ln in err.splitlines() if f"plugin:brasildata/{cid}:" in ln]
    msg = linhas[-1].split(f"plugin:brasildata/{cid}:", 1)[1].strip() if linhas else ""
    if rc == 0:
        return "ok", ""
    if not msg:
        msg = (err.strip().splitlines() or ["sem mensagem"])[-1][:400]
    baixa = msg.lower()
    if re.search(r"menor|grande demais|limite|demais para|passa de|mais (de|que) \d", baixa):
        return "limite", msg
    if re.search(r"nenhum|nenhuma|não há|nao ha|fora d|sem dado|não cobre|não toca|vazi", baixa):
        return "vazio", msg
    return "erro", msg


def roda(cli: str, folder: Path, cid: str, lado: float | str, threads: int) -> dict:
    """Roda a camada `cid` no degrau `lado` e devolve o registro do degrau."""
    r = retangulo(cid, lado)
    area = {"no": "br"} if lado == "br" else {"retangulo": r}
    with tempfile.TemporaryDirectory() as plugins:
        cmd, params = AGRUPADOS.get(cid, (cid, {}))
        args = [
            cli, "run", "--no-plugins", "--plugin", str(folder), "--sample", "--use-saved-secrets",
            "--threads", str(threads),
            "--cmd", "plugin:brasildata/escolher-area=" + json.dumps(area),
            "--cmd", f"plugin:brasildata/{cmd}=" + json.dumps(params, ensure_ascii=False),
        ]
        env = dict(os.environ, RUSTGIS_PLUGINS_DIR=plugins)
        t0 = time.monotonic()
        try:
            p = subprocess.run(args, capture_output=True, timeout=TEMPO, env=env)
            seg = time.monotonic() - t0
            res, msg = classe(p.returncode, texto(p.stderr), cmd)
        except subprocess.TimeoutExpired:
            seg, res, msg = float(TEMPO), "lento", f"passou de {TEMPO} s sem terminar"
    return {"id": cid, "lado": lado, "km2": round(km2(r)), "res": res, "msg": msg,
            "seg": round(seg, 1), "quando": time.strftime("%Y-%m-%d %H:%M")}


_trava = threading.Lock()


def grava(reg: dict) -> None:
    """Acrescenta o degrau ao cache."""
    with _trava:
        CACHE.parent.mkdir(parents=True, exist_ok=True)
        with CACHE.open("a", encoding="utf-8") as f:
            f.write(json.dumps(reg, ensure_ascii=False) + "\n")


def mede(cli: str, folder: Path, cid: str, threads: int) -> list[dict]:
    """A busca binária na escada da camada `cid`, e dois lados no meio da passagem."""
    regs: dict[float | str, dict] = {}

    def degrau(lado: float | str) -> dict:
        if lado not in regs:
            regs[lado] = roda(cli, folder, cid, lado, threads)
            grava(regs[lado])
            print(f"  {cid:28} {str(lado):>5}  {regs[lado]['res']:6} {regs[lado]['seg']:6.1f} s"
                  f"  {regs[lado]['msg'][:90]}", flush=True)
        return regs[lado]

    lo, hi = -1, len(ESCADA)  # ESCADA[lo] passou (ou nenhum); ESCADA[hi] falhou (ou nenhum)
    # Primeiro o menor: se nem ele passa, a camada falha por outro motivo.
    if degrau(ESCADA[0])["res"] != "ok":
        return list(regs.values())
    lo = 0
    while hi - lo > 1:
        meio = (lo + hi) // 2
        if degrau(ESCADA[meio])["res"] == "ok":
            lo = meio
        else:
            hi = meio
    if hi < len(ESCADA):
        a = float(ESCADA[lo])
        b = 40.0 if ESCADA[hi] == "br" else float(ESCADA[hi])
        for _ in range(2):
            m = round(math.sqrt(a * b), 3)
            if degrau(m)["res"] == "ok":
                a = m
            else:
                b = m
    return list(regs.values())


def esquecer(ids: list[str]) -> None:
    """Tira do cache os degraus das camadas `ids`, que vão ser medidas de novo (uma medida antiga
    num degrau que a nova busca não visita mudaria o resumo). A cópia anterior fica em .bak."""
    if not CACHE.is_file() or not ids:
        return
    linhas = CACHE.read_text(encoding="utf-8").splitlines()
    shutil.copyfile(CACHE, CACHE.with_suffix(".jsonl.bak"))
    ficam = [ln for ln in linhas if ln.strip() and json.loads(ln)["id"] not in set(ids)]
    CACHE.write_text("".join(ln + "\n" for ln in ficam), encoding="utf-8")


def le_cache() -> dict[str, list[dict]]:
    """Os degraus já medidos, por camada (a última medida de cada degrau vale)."""
    por: dict[str, dict] = {}
    if CACHE.is_file():
        for ln in CACHE.read_text(encoding="utf-8").splitlines():
            if ln.strip():
                r = json.loads(ln)
                por.setdefault(r["id"], {})[str(r["lado"])] = r
    return {k: list(v.values()) for k, v in por.items()}


def resumo(regs: list[dict]) -> dict:
    """A maior área que passou, a menor que falhou e o porquê, dos degraus de uma camada."""
    ok = [r for r in regs if r["res"] == "ok"]
    ruim = [r for r in regs if r["res"] != "ok"]
    maior = max(ok, key=lambda r: r["km2"]) if ok else None
    acima = [r for r in ruim if not maior or r["km2"] > maior["km2"]]
    falha = min(acima, key=lambda r: r["km2"]) if acima else None
    return {
        "maior_ok_km2": maior["km2"] if maior else 0,
        "maior_ok_lado": maior["lado"] if maior else "",
        "seg_maior_ok": maior["seg"] if maior else "",
        "falha_km2": falha["km2"] if falha else "",
        "falha_tipo": falha["res"] if falha else "",
        "falha_msg": falha["msg"] if falha else "",
        "brasil": "sim" if any(r["lado"] == "br" and r["res"] == "ok" for r in regs) else "não",
    }


def nomes() -> dict[str, str]:
    """O rótulo de cada comando, do plugin.json (sem quebras de linha), e o de cada tema agrupado,
    do fontes.csv."""
    m = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))
    r = {c["id"]: " ".join(c.get("label", c["id"]).split()) for c in m["commands"]}
    with (ROOT / "fontes.csv").open(encoding="utf-8", newline="") as f:
        for l in csv.DictReader(f):
            if l["id"] in AGRUPADOS:
                r[l["id"]] = " ".join(l["rotulo"].replace("\\n", " ").split())
    return r


def fmt(v) -> str:
    """Um número de km² com ponto de milhar."""
    return f"{int(v):,}".replace(",", ".") if v != "" else "—"


def tabela() -> None:
    """Escreve docs/limites-area.csv e .md a partir do cache."""
    cache = le_cache()
    rot = nomes()
    linhas = []
    for cid in sorted(cache):
        s = resumo(cache[cid])
        linhas.append({"id": cid, "camada": rot.get(cid, cid), **s})
    CSV.parent.mkdir(parents=True, exist_ok=True)
    with CSV.open("w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=list(linhas[0].keys()) if linhas else ["id"])
        w.writeheader()
        w.writerows(linhas)
    out = [
        "# Área máxima de cada camada",
        "",
        "Medida por `scripts/limites_area.py`, no rustgis-cli: a maior área (o retângulo envolvente,",
        "em km²) com que a camada veio sem erro, e a menor com que falhou. O Brasil inteiro tem um",
        f"retângulo envolvente de {fmt(round(km2(BRASIL)))} km².",
        "",
        "| Camada | id | Maior área sem erro (km²) | Menor área com falha (km²) | Falha | Brasil |",
        "|---|---|--:|--:|---|---|",
    ]
    for l in sorted(linhas, key=lambda l: (l["maior_ok_km2"], l["id"])):
        msg = l["falha_msg"].replace("|", "/").replace("\n", " ")[:160]
        falha = f"{l['falha_tipo']}: {msg}" if l["falha_tipo"] else ""
        out.append(f"| {l['camada']} | `{l['id']}` | {fmt(l['maior_ok_km2'])} | {fmt(l['falha_km2'])}"
                   f" | {falha} | {l['brasil']} |")
    MD.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"{len(linhas)} camadas em {CSV.relative_to(ROOT)} e {MD.relative_to(ROOT)}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--cli", default=os.environ.get("RUSTGIS_CLI") or shutil.which("rustgis-cli") or "rustgis-cli")
    ap.add_argument("--ids", nargs="*", help="só estas camadas (medidas de novo)")
    ap.add_argument("--todas", action="store_true", help="mede de novo as já medidas")
    ap.add_argument("--tabela", action="store_true", help="só refaz a tabela do cache")
    ap.add_argument("--paralelo", type=int, default=6)
    ap.add_argument("--threads", type=int, default=3)
    args = ap.parse_args()
    if args.tabela:
        tabela()
        return 0
    folder = ROOT / "dist" / "brasildata"
    if not (folder / "plugin.json").is_file():
        print("erro: sem dist/brasildata: rode py -3.12 scripts/package.py antes", file=sys.stderr)
        return 1
    todos = [c for c in nomes() if c not in FORA]
    feitos = set(le_cache())
    if args.ids:
        alvo = [c for c in args.ids if c in todos]
    elif args.todas:
        alvo = todos
    else:
        alvo = [c for c in todos if c not in feitos]
    esquecer(alvo)
    print(f"{len(alvo)} camadas a medir, {args.paralelo} de cada vez", flush=True)
    with cf.ThreadPoolExecutor(args.paralelo) as ex:
        for f in cf.as_completed([ex.submit(mede, args.cli, folder, c, args.threads) for c in alvo]):
            f.result()
    tabela()
    return 0


if __name__ == "__main__":
    sys.exit(main())
