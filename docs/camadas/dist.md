# Perturbação da vegetação (OPERA DIST-S1)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

O alerta de perturbação da vegetação do Sentinel-1 (OPERA DIST-S1), na camada escolhida na janela do comando: a situação (o padrão: a etapa e a confiança), a data (quantos dias antes do produto mais recente a perturbação foi vista pela primeira vez), a confiança (que cresce a cada passagem que a confirma) ou a intensidade (o maior desvio do sinal do radar em relação ao histórico do lugar).

![Mapa exemplo: Perturbação da vegetação (OPERA DIST-S1) em Viçosa (MG)](dist.png)

*Mapa exemplo: Viçosa (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Desmatamento |
| **Fonte** | NASA/JPL OPERA (ASF DAAC); Sentinel-1 da ESA. |
| **Período** | alertas acumulados desde 04/01/2026 até o produto mais recente (ou o dia escolhido). |
| **Resolução ou escala** | 30 m |
| **Unidades** | na situação, classes (sem unidade); na data, dias; na confiança, um índice (sem unidade); na intensidade, o desvio do sinal (sem unidade). |
| **Legenda** | Na situação: amarelo, primeira detecção; laranja, provisória; vermelho, confirmada; roxo, encerrada (a vegetação voltou); mais escura, confiança alta; também em polígonos. Na data, escala contínua com as mais novas em vermelho-escuro; na confiança e na intensidade, escala contínua. |
| **Cuidados de uso** | Alerta automático de mudança no sinal do radar: desmatamento, queimada, colheita de eucalipto e até inundação aparecem como perturbação. Confirme nas imagens. Pede o login Earthdata. |
| **Licença** | dados da NASA sem restrição de uso, com citação; dados Copernicus Sentinel de uso livre e gratuito. |
| **Citação** | OPERA DIST-ALERT-S1 V1, JPL OPERA Project, ASF DAAC, doi:10.5067/SNWG/OPL3DISTALS1-V1; contém dados Copernicus Sentinel-1 modificados. |
| **App desktop** | sim |
| **App web** | No app web: depende do login Earthdata, que o RustGIS guarda no desktop; ainda não testado no web. |

[Todas as camadas](README.md)
