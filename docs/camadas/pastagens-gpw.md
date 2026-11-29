# Pastagens 2000–2024 (Global Pasture Watch)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

As pastagens a 30 m do Global Pasture Watch (Land & Carbon Lab e OpenGeoHub): a classe dominante (pastagem cultivada, natural ou seminatural, ou vegetação arbustiva aberta) ou a probabilidade de cada tipo de pastagem, por ano.

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py pastagens-gpw`.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Uso e cobertura. |
| **Fonte** | Global Pasture Watch (Land & Carbon Lab, WRI, e OpenGeoHub), pelo S3 da OpenGeoHub. |
| **Período** | um ano de 2000 a 2024 (versão 2) |
| **Resolução ou escala** | 0,00025° (cerca de 30 m); numa área grande, a pirâmide do arquivo (60 m, 120 m...). |
| **Unidades** | classes (classe dominante) ou probabilidade de 0 a 100 %. |
| **Legenda** | Classes: laranja (pastagem cultivada), verde (natural ou seminatural) e bege (arbustiva aberta); sem cor, outro uso. As probabilidades do branco ao verde-escuro. |
| **Cuidados de uso** | Mapa de um modelo de aprendizado de máquina sobre o Landsat: a pastagem é a área com pelo menos 30% de vegetação baixa de gramíneas e até 50% de copa de árvores. A vegetação arbustiva aberta é beta. Para o uso da terra do Brasil, o MapBiomas. |
| **Licença** | CC BY 4.0 |
| **Citação** | Parente, L. et al. (2024), Global Pasture Watch: annual 30-m grassland class and extent maps, versão 2, doi:10.5281/zenodo.15646181. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o servidor da OpenGeoHub libera a leitura pelo navegador (CORS); precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
