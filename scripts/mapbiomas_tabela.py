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
        ("subgrupo-textural", "soil_textural_subgroup", "Subgrupo textural", ""),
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
        ("acumulada", "desmatamento-copia-12xxov_annual-c5i7xj_accumulated-xir7yf", "Perda de vegetação nativa acumulada", ""),
        ("ultimo", "desmatamento-copia-12xxov_annual-c5i7xj_last_year", "Ano da última perda de vegetação nativa", ""),
        ("frequencia", "desmatamento-copia-12xxov_annual-c5i7xj_frequency-oab84y", "Frequência da perda de vegetação nativa", "vezes"),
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
    "mapbiomas-atmosfera": [
        ("chuva", "atmosphere_annual_precipitation", "Precipitação anual", "mm"),
        ("chuva-mes", "atmosphere_monthly_precipitation", "Precipitação mensal", "mm"),
        ("chuva-anomalia", "atmosphere_monthly-precipitation-anomaly-0mq6ai", "Anomalia mensal de precipitação", "mm"),
        ("dias-sem-chuva", "atmosphere_annual_number_of_days_without_rain", "Dias sem chuva no ano", "dias"),
        ("dias-sem-chuva-mes", "atmosphere_monthly_number_of_days_without_rain", "Dias sem chuva no mês", "dias"),
        ("chuva-persistente", "atmosphere_annual_number_of_days_with_persistent_rain", "Dias com chuva persistente no ano", "dias"),
        ("chuva-persistente-mes", "atmosphere_monthly_number_of_days_with_persistent_rain", "Dias com chuva persistente no mês", "dias"),
        ("temperatura", "atmosphere_annual_mean_air_temperature", "Temperatura média anual do ar", "°C"),
        ("temperatura-mes", "atmosphere_monthly_mean_air_temperature", "Temperatura média mensal do ar", "°C"),
        ("minima", "atmosphere_annual_minimum_air_temperature", "Temperatura mínima anual do ar", "°C"),
        ("minima-mes", "atmosphere_monthly_minimum_air_temperature", "Temperatura mínima mensal do ar", "°C"),
        ("maxima", "atmosphere_annual_maximum_air_temperature", "Temperatura máxima anual do ar", "°C"),
        ("maxima-mes", "atmosphere_monthly_maximum_air_temperature", "Temperatura máxima mensal do ar", "°C"),
        ("superficie", "atmosphere_annual_mean_surface_temperature", "Temperatura média anual da superfície", "°C"),
        ("superficie-mes", "atmosphere_monthly_mean_land_surface_temperature", "Temperatura média mensal da superfície", "°C"),
        ("anomalia-mes", "atmosphere_monthly_temperature_anomaly", "Anomalia mensal de temperatura", "°C"),
        ("tendencia-media", "atmosphere_mean_temperature_rate_of_change", "Taxa de variação da temperatura média", "°C/década"),
        ("tendencia-minima", "atmosphere_minimum_temperature_rate_of_change", "Taxa de variação da temperatura mínima", "°C/década"),
        ("tendencia-maxima", "atmosphere_maximum_temperature_rate_of_change", "Taxa de variação da temperatura máxima", "°C/década"),
        ("vpd", "atmosphere_annual_vapor_pressure_deficit", "Déficit de pressão de vapor anual", "kPa"),
        ("vpd-mes", "atmosphere_monthly_vapor_pressure_deficit", "Déficit de pressão de vapor mensal", "kPa"),
        ("mp10", "atmosphere_annual-inhalable-particulate-matter-pm10-wqxeyo", "Material particulado inalável anual (MP10)", "µg/m³"),
        ("mp10-mes", "atmosphere_monthly_inhalable_particulate_matter_pm10", "Material particulado inalável mensal (MP10)", "µg/m³"),
        ("mp25", "atmosphere_annual-fine-particulate-matter-pm2-5-3vti6d", "Material particulado fino anual (MP2,5)", "µg/m³"),
        ("mp25-mes", "atmosphere_monthly_fine_particulate_matter_pm2_5", "Material particulado fino mensal (MP2,5)", "µg/m³"),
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
