"""Faz a tabela dos subtemas do MapBiomas (mapbiomas.json) pela API da plataforma.

    py -3.12 scripts/mapbiomas_tabela.py

Para cada subtema escolhido abaixo, a API dá (sem login):

- `GET /themes/subthemes?subthemeKey=…`: o tipo (anual, constante, intervalo de anos, mensal), os
  anos (`asset.years`), a resolução (`asset.scale`) e os filtros (`properties`: a profundidade do
  solo, o mês, a estação...);
- `GET /legends?subthemeKey=…` e `GET /legends/{id}`: a legenda, com o valor do pixel, o nome e a
  cor de cada classe. O mapa só pinta as classes pedidas pelo valor do pixel, e pedir uma classe-mãe
  não pinta as filhas: a tabela guarda as folhas.

O plugin lê o mapbiomas.json (src/mapbiomas.rs) e o gerar.py faz dele as janelas dos comandos.
Rode de novo quando o MapBiomas lançar uma coleção: os anos e as legendas mudam.
"""

import json
import pathlib
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
API = "https://prd.plataforma.mapbiomas.org/api/v1/brazil"

# O comando de cada tema e os subtemas dele: (id curto, chave do subtema, nome no plugin ou None
# para o da plataforma, unidade). O id curto é o valor do parâmetro `subtema` num script; o nome
# vai na janela, no nome da camada e na legenda do layout. A unidade fica vazia quando as classes
# são categorias.
TEMAS = {
    "mapbiomas-cobertura": [
        ("cobertura", "coverage_coverage-30m-droufo", "Uso e cobertura", ""),
    ],
    "mapbiomas-irrigacao": [
        ("irrigacao", "agricultura-copia-r3u4y8_irrigation-systems-msxpu0", "Sistemas de irrigação", ""),
    ],
    "mapbiomas-solo": [
        ("carbono", "soil_soil_organic_carbon_stock", "Estoque de carbono orgânico do solo, 0 a 30 cm", "t/ha"),
        ("argila", "soil_clay_fraction", "Fração argila", "%"),
        ("areia", "soil_sand_fraction", "Fração areia", "%"),
        ("silte", "soil_silt_fraction", "Fração silte", "%"),
        ("classe-textural", "soil_textural_class", "Classe textural", ""),
        ("grupo-textural", "soil_textural_group", "Grupo textural", ""),
        ("subgrupo-textural", "soil_textural-subgroup-dv4fbh", "Subgrupo textural", ""),
        ("pedregosidade", "soil_stoniness", "Profundidade da pedregosidade", "cm"),
    ],
    "mapbiomas-fogo": [
        ("anual", "fogo-copia-1h7mac_annual-t5v51p", "Área queimada no ano", ""),
        ("mes", "fogo-copia-1h7mac_monthly-433exq", "Mês da queimada", ""),
        ("cicatriz", "fogo-copia-1h7mac_tamanho-da-cicatriz-hcf0gg", "Tamanho da cicatriz do fogo", "ha"),
        ("severidade", "fogo-copia-1h7mac_severidade-5nt5gg", "Severidade do fogo (beta)", ""),
        ("retorno", "fogo-copia-1h7mac_fire-return-interval-yyjkzl", "Anos desde o fogo anterior", "anos"),
        ("acumulado", "fogo-copia-1h7mac_cobertura-sem-fogo-c61lxt_accumulated-xuwcdm", "Área queimada acumulada", ""),
        ("frequencia", "fogo-copia-1h7mac_fogo-se-cobertura-metyb0_frequency-ooijjt", "Frequência do fogo", "vezes"),
        ("ultimo", "fogo-copia-1h7mac_last-year-mt7ox9", "Ano do último fogo", ""),
        ("intervalo", "fogo-copia-1h7mac_mean-7r2w4t", "Intervalo médio de retorno do fogo", "anos"),
    ],
    "mapbiomas-perda": [
        ("anual", "desmatamento-copia-12xxov_annual-c5i7xj", "Perda de vegetação nativa no ano", ""),
        ("por-tipo", "desmatamento-copia-12xxov_primary-vegetation-loss-by-vegetation-type-a0gzr3", "Perda de vegetação primária por tipo", ""),
        ("acumulada", "desmatamento-copia-12xxov_accumulated-61fe0o", "Perda de vegetação primária acumulada", ""),
        ("ultimo", "desmatamento-copia-12xxov_annual-c5i7xj_last_year", "Ano da última perda de vegetação nativa", ""),
        # A frequência da perda saiu da plataforma em 12/2026.
    ],
    "mapbiomas-secundaria": [
        ("consolidada", "secondary-vegetation-copy-t41ydh_consolidada-hy4k1a", "Vegetação secundária consolidada", ""),
        ("anual", "secondary-vegetation-copy-t41ydh_annual-5plvd6", "Recuperação anual para vegetação secundária", ""),
        ("por-tipo", "secondary-vegetation-copy-t41ydh_recuperacao-para-vegetacao-secundaria-por-tipo-de-vegetacao-gyklcs", "Recuperação para vegetação secundária por tipo", ""),
        ("idade", "secondary-vegetation-copy-t41ydh_annual-lfh76u_age", "Idade da vegetação secundária", "anos"),
    ],
    "mapbiomas-pastagem": [
        ("vigor", "pastagem-copia-0dzt61_condicao-de-vigor-loj9p9", "Vigor da pastagem", ""),
        ("idade", "pastagem-copia-0dzt61_idade-da-pastagem-drixus", "Idade da pastagem", "anos"),
        ("biomassa", "pastagem-copia-0dzt61_biomassa-fdbcei", "Biomassa da pastagem", "t/ha/ano"),
        ("transicoes", "pastagem-copia-0dzt61_condicao-de-vigor-loj9p9_transitions-wc5og1", "Transições do vigor da pastagem", ""),
    ],
    "mapbiomas-agricultura": [
        ("uso", "agricultura-copia-r3u4y8_agricultural-use-k5y1bj", "Uso agrícola", ""),
        ("segunda-safra", "agricultura-copia-r3u4y8_agricultural-use-second-crop-2hhwc0", "Segunda safra", ""),
        ("ciclos", "agricultura-copia-r3u4y8_annual-number-of-crop-cycles-tnqziq", "Ciclos de cultivo no ano", "ciclos"),
        ("ciclos-media", "agricultura-copia-r3u4y8_average-number-of-crop-cycles-209kuz", "Média de ciclos de cultivo por ano", "ciclos"),
    ],
    "mapbiomas-agua": [
        ("superficie", "water_water_surface", "Superfície de água", ""),
        ("corpos", "water_water_bodies", "Tipos de corpos d'água", ""),
        ("meses", "water_monthly", "Meses com superfície de água", ""),
        ("tendencia", "water_water_trend", "Tendência da superfície de água", ""),
        ("frequencia", "water_water_surface_frequency", "Frequência da superfície de água", "vezes"),
        ("permanencia", "water_water_surface_age", "Tempo de permanência da superfície de água", "anos"),
        ("desde", "water_water_surface_time_since_last_year", "Anos desde a última superfície de água", "anos"),
    ],
    "mapbiomas-degradacao": [
        ("fragmento", "degradacao-copia-4bspsc_patch-size-jxmwxp", "Tamanho do fragmento de vegetação nativa", "ha"),
        ("morfologia", "degradacao-copia-4bspsc_patch-morphology-7f97cp", "Morfologia dos fragmentos", ""),
        ("isolamento", "degradacao-copia-4bspsc_isolation-vrn1jh", "Isolamento dos fragmentos", ""),
        ("borda", "degradacao-copia-4bspsc_edge-are-7skmi1", "Área de borda", "m"),
        ("dossel", "degradacao-copia-4bspsc_canopy-disturbance-frequency-e6d5pb", "Frequência do distúrbio de dossel", "vezes"),
        ("fogo", "degradacao-copia-4bspsc_frequencia-do-fogo-j7cj63", "Frequência do fogo na vegetação nativa", "vezes"),
        ("desde-fogo", "degradacao-copia-4bspsc_tempo-desde-o-ultimo-fogo-yvatz1", "Tempo desde o último fogo", "anos"),
        ("corte", "degradacao-copia-4bspsc_selective-logging-9b9911", "Corte seletivo", ""),
        ("secundaria", "degradacao-copia-4bspsc_secondary-vegetation-mrr0x2", "Idade da vegetação secundária (degradação)", "anos"),
    ],
    "mapbiomas-urbano": [
        ("area", "urbano-copia-5a0coe_urbanizacao-anual-04uj0g", "Área urbanizada", ""),
        ("vegetacao", "urbano-copia-5a0coe_vegetacao-urbana-s2sl02", "Vegetação urbana", ""),
        ("periodos", "urbano-copia-5a0coe_periodos-de-urbanizacao-uizok1", "Períodos de urbanização", ""),
        ("declividade", "urbano-copia-5a0coe_declividade-urbana-99nfvk", "Declividade urbana", "%"),
        ("hand", "urbano-copia-5a0coe_altura-da-drenagem-mais-proxima-z80bdp", "Altura sobre a drenagem mais próxima (área urbana)", "m"),
        ("ilha-intensidade", "urbano-copia-5a0coe_heat-island-intensity-c6ebr6", "Intensidade da ilha de calor (beta)", "°C"),
        ("ilha-classe", "urbano-copia-5a0coe_heat-island-classification-v3msg1", "Classificação da ilha de calor (beta)", ""),
        ("luz", "urbano-copia-5a0coe_night-light-new-legend-65oqpd", "Luz noturna (beta)", ""),
    ],
    "mapbiomas-risco": [
        ("deslizamento", "climate_risk_urban-areas-susceptible-to-landslides-lclcxg", "Áreas urbanizadas suscetíveis a deslizamentos", ""),
        ("inundacao", "climate_risk_urban-areas-susceptible-to-flooding-inundation-or-flash-floods-j7pwxy", "Áreas urbanizadas suscetíveis a inundação, alagamento ou enxurrada", ""),
        ("seguranca-hidrica", "climate_risk_water_security_index", "Índice de Segurança Hídrica", ""),
    ],
    # A plataforma refez o tema em 12/2026 (atmosfera-copia-pv0jeu_…): sem o déficit de pressão de
    # vapor nem a temperatura da superfície (a chave "annual-mean-surface-temperature" é a média do
    # ar, pela descrição e pelo asset "air_temperature_annual_mean"); entraram a onda de calor e as
    # anomalias anuais.
    "mapbiomas-atmosfera": [
        ("chuva", "atmosfera-copia-pv0jeu_annual-precipitation-36tqw9", "Precipitação anual", "mm"),
        ("chuva-mes", "atmosfera-copia-pv0jeu_precipitacao-mensal-8ju3kx", "Precipitação mensal", "mm"),
        ("chuva-anomalia", "atmosfera-copia-pv0jeu_anomalia-mensal-de-precipitacao-bvwv1v", "Anomalia mensal de precipitação", "mm"),
        ("chuva-anomalia-ano", "atmosfera-copia-pv0jeu_monthly-precipitation-anomaly-9rbvl6", "Anomalia anual de precipitação", "mm"),
        ("dias-sem-chuva", "atmosfera-copia-pv0jeu_annual-number-of-days-without-rain-ti4pvs", "Dias sem chuva no ano", "dias"),
        ("dias-sem-chuva-mes", "atmosfera-copia-pv0jeu_numero-mensal-de-dias-sem-chuva-7pcbny", "Dias sem chuva no mês", "dias"),
        ("chuva-persistente", "atmosfera-copia-pv0jeu_annual-number-of-days-with-persistent-rain-g9ry12", "Dias com chuva persistente no ano", "dias"),
        ("chuva-persistente-mes", "atmosfera-copia-pv0jeu_numero-mensal-de-dias-com-chuva-persistente-j2a494", "Dias com chuva persistente no mês", "dias"),
        ("temperatura", "atmosfera-copia-pv0jeu_annual-mean-surface-temperature-7fvurb", "Temperatura média anual do ar", "°C"),
        ("temperatura-mes", "atmosfera-copia-pv0jeu_temperatura-media-mensal-9y243y", "Temperatura média mensal do ar", "°C"),
        ("minima", "atmosfera-copia-pv0jeu_temperatura-minima-anual-do-ar-22jn2v", "Temperatura mínima anual do ar", "°C"),
        ("minima-mes", "atmosfera-copia-pv0jeu_temperatura-minima-mensal-do-ar-h0b18w", "Temperatura mínima mensal do ar", "°C"),
        ("maxima", "atmosfera-copia-pv0jeu_temperatura-maxima-anual-do-ar-eqvo0d", "Temperatura máxima anual do ar", "°C"),
        ("maxima-mes", "atmosfera-copia-pv0jeu_temperatura-maxima-mensal-do-ar-w6bexv", "Temperatura máxima mensal do ar", "°C"),
        ("anomalia", "atmosfera-copia-pv0jeu_anomalia-anual-de-temperatura-do-ar-7q0ra5", "Anomalia anual de temperatura do ar", "°C"),
        ("anomalia-mes", "atmosfera-copia-pv0jeu_anomalia-mensal-de-temperatura-jxobnl", "Anomalia mensal de temperatura", "°C"),
        ("onda-de-calor", "atmosfera-copia-pv0jeu_dias-de-onda-de-calor-anual-rpt2ok", "Dias de onda de calor no ano", "dias"),
        ("onda-de-calor-mes", "atmosfera-copia-pv0jeu_dias-de-onda-de-calor-mensal-lzg3pj", "Dias de onda de calor no mês", "dias"),
        ("tendencia-media", "atmosfera-copia-pv0jeu_mean-temperature-rate-of-change-xyz7ax", "Taxa de variação da temperatura média", "°C/década"),
        ("tendencia-minima", "atmosfera-copia-pv0jeu_minimum-temperature-rate-of-change-apvc96", "Taxa de variação da temperatura mínima", "°C/década"),
        ("tendencia-maxima", "atmosfera-copia-pv0jeu_maximum-temperature-rate-of-change-kdcn2a", "Taxa de variação da temperatura máxima", "°C/década"),
        ("mp10", "atmosfera-copia-pv0jeu_annual-inhalable-particulate-matter-pm10-hg2tu7", "Material particulado inalável anual (MP10)", "µg/m³"),
        ("mp10-mes", "atmosfera-copia-pv0jeu_material-particulado-inalavel-mensal-mp10-7hokmh", "Material particulado inalável mensal (MP10)", "µg/m³"),
        ("mp25", "atmosfera-copia-pv0jeu_annual-fine-particulate-matter-pm2-5-59as8a", "Material particulado fino anual (MP2,5)", "µg/m³"),
        ("mp25-mes", "atmosfera-copia-pv0jeu_material-particulado-fino-mensal-mp2-5-zq20x2", "Material particulado fino mensal (MP2,5)", "µg/m³"),
    ],
    "mapbiomas-costeira": [
        ("ambientes", "coral_reef_coastal-environments-cover-womlvx", "Classes naturais costeiras", ""),
        ("recifes", "coral_reef_coastal_reefs", "Recifes costeiros", ""),
    ],
    "mapbiomas-fitofisionomia": [
        ("cobertura", "vegetacao_nativa_vegetation-type-by-phytophysiognomy-ibge-vtv3q8", "Cobertura e uso por fitofisionomia (IBGE)", ""),
        ("fitofisionomia", "vegetacao_nativa_phytophysiognomy-by-vegetation-type-kpefr7", "Fitofisionomia da vegetação nativa", ""),
    ],
    "mapbiomas-cobertura-10m": [
        ("cobertura", "coverage_coverage_10m", "Cobertura e uso da terra", ""),
    ],
}

# O nome do parâmetro de cada filtro da plataforma e o nome dele na janela.
FILTROS = {
    "depth": ("profundidade", "Profundidade"),
    "volume": ("volume", "Volume de fragmentos grossos"),
    "size": ("tamanho", "Tamanho da área fonte"),
    "season": ("estacao", "Estação"),
    "month": ("mes", "Mês"),
}

# Os rótulos das opções que a plataforma não dá em português (ou dá sem a unidade).
ROTULOS = {
    ("depth", "000_010"): "0 a 10 cm",
    ("depth", "010_020"): "10 a 20 cm",
    ("depth", "020_030"): "20 a 30 cm",
    ("depth", "030_040"): "30 a 40 cm",
    ("depth", "040_050"): "40 a 50 cm",
    ("depth", "050_060"): "50 a 60 cm",
    ("depth", "060_070"): "60 a 70 cm",
    ("depth", "070_080"): "70 a 80 cm",
    ("depth", "080_090"): "80 a 90 cm",
    ("depth", "090_100"): "90 a 100 cm",
    ("depth", "000_020"): "0 a 20 cm",
    ("depth", "000_030"): "0 a 30 cm",
    ("depth", "020_040"): "20 a 40 cm",
    ("depth", "030_060"): "30 a 60 cm",
    ("depth", "060_100"): "60 a 100 cm",
    ("volume", "50"): "50% do volume",
    ("volume", "90"): "90% do volume",
    ("size", "100"): "100 ha",
    ("size", "500"): "500 ha",
    ("size", "1000"): "1.000 ha",
    ("season", "summer"): "verão",
    ("season", "winter"): "inverno",
}

# Os nomes das classes que a plataforma dá só em inglês.
CLASSES_PT = {
    "Primary Vegetation Suppression": "Supressão de vegetação primária",
    "Secondary Vegetation Suppression": "Supressão de vegetação secundária",
    "Annual Recovery to Secondary Vegetation": "Recuperação anual para vegetação secundária",
}

# O tipo de dado da plataforma e o do plugin.
TIPOS = {"annual": "anual", "constant": "constante", "year_interval": "intervalo", "monthly": "mensal"}


def pedir(caminho: str, **q) -> dict:
    """Uma resposta da API, com a organização pública que ela exige."""
    q["tenantId"] = "mapbiomas"
    url = f"{API}/{caminho}?{urllib.parse.urlencode(q, doseq=True)}"
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "BrasilData"}), timeout=120) as r:
        return json.load(r)


def nome_pt(d: dict) -> str:
    """O nome em português, ou o em inglês quando a plataforma não dá."""
    n = (d.get("pt-BR") or d.get("en-US") or "").strip()
    return CLASSES_PT.get(n, n)


def folhas(itens: list) -> list:
    """As classes da legenda que o mapa pinta: as folhas, na ordem da legenda."""
    saida = []
    for i in itens:
        if i.get("children"):
            saida += folhas(i["children"])
        else:
            saida.append([int(i["pixelValue"]), nome_pt(i["name"]), i["color"].lower()])
    return saida


def subtema(comando: str, ident: str, chave: str, nome: str | None, unidade: str) -> dict:
    s = pedir("themes/subthemes", subthemeKey=chave)["subthemes"][0]
    legendas = pedir("legends", subthemeKey=chave)["legends"]
    if not legendas:
        raise SystemExit(f"{chave}: sem legenda")
    # A primeira legenda é a que a plataforma abre.
    legenda = pedir(f"legends/{legendas[0]['id']}")["legend"]
    tipo = TIPOS[s["dataType"]]
    anos = (s.get("asset") or {}).get("years") or []
    filtro = None
    for p in s.get("properties") or []:
        if p["key"] not in FILTROS:
            raise SystemExit(f"{chave}: filtro {p['key']} desconhecido")
        param, rotulo = FILTROS[p["key"]]
        opcoes = [[o["value"], ROTULOS.get((p["key"], o["value"]), nome_pt(o["name"]))] for o in sorted(p["options"], key=lambda o: o["order"] or 0)]
        filtro = {"chave": p["key"], "param": param, "rotulo": rotulo, "opcoes": opcoes, "padrao": p.get("default") or opcoes[0][0]}
    # A água mensal é anual na API (o ano; as classes são os meses).
    if tipo == "mensal" and filtro is None:
        tipo = "anual"
    if tipo != "constante" and not anos:
        raise SystemExit(f"{chave}: sem anos")
    escala = (s.get("asset") or {}).get("scale")
    resolucao = f"{round(escala)} m" if escala and escala < 1000 else f"{round(escala / 1000)} km" if escala else ""
    return {
        "comando": comando,
        "id": ident,
        "nome": nome or nome_pt(s["name"]),
        "chave": chave,
        "legenda": legenda["key"],
        "tipo": tipo,
        "anos": [min(anos), max(anos)] if anos and tipo != "constante" else None,
        "resolucao": resolucao,
        "unidade": unidade,
        "filtro": filtro,
        "classes": folhas(legenda["items"]),
    }


def main() -> None:
    tabela = [subtema(c, *s) for c, lista in TEMAS.items() for s in lista]
    for s in tabela:
        if len(s["anos"] or []) == 2 and s["anos"][1] - s["anos"][0] + 1 < 1:
            raise SystemExit(f"{s['chave']}: anos {s['anos']}")
    texto = json.dumps(tabela, ensure_ascii=False, indent=1) + "\n"
    (ROOT / "mapbiomas.json").write_text(texto, encoding="utf-8")
    print(f"mapbiomas.json: {len(tabela)} subtemas em {len(TEMAS)} comandos")


if __name__ == "__main__":
    main()
