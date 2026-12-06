# Umidade do solo nas raízes (NASA POWER)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A umidade do solo na zona das raízes (o primeiro metro), da reanálise MERRA-2, e a anomalia dela.

![Mapa exemplo: Umidade do solo nas raízes (NASA POWER) em Minas Gerais](power-umidade.png)

*Mapa exemplo: Minas Gerais, feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Clima |
| **Fonte** | NASA Langley (POWER) e NASA GMAO (MERRA-2). |
| **Período** | média de 2001 a 2025, ou um mês ou ano desde 1981 (o valor ou a anomalia); o valor vem do Zarr do POWER (RustGIS 0.10.0 em diante) ou da API. |
| **Resolução ou escala** | 0,625° × 0,5° (cerca de 55 × 65 km), interpolada para a grade do projeto. |
| **Unidades** | fração da saturação, de 0 (seco) a 1 (saturado). |
| **Legenda** | Do marrom (seco) ao verde-azulado (úmido), de 0,2 a 1; a anomalia, de −0,2 a 0,2, com branco no zero. |
| **Cuidados de uso** | É um modelo de cerca de 50 km: mostra a variação regional, não o valor de um lugar. A umidade depende do solo do modelo: compare um lugar com a média dele (a anomalia), mais que dois lugares entre si. Não foi comparado com medidas em campo pelo BrasilData. Os meses saem com alguns meses de atraso, e o ano, só completo. Não serve para tendências: os satélites que alimentam o modelo mudaram desde 1981. O mar não tem dado: na faixa da costa, o valor vem só das células de terra. Numa área com menos de umas 10 células, use o valor como regional. |
| **Licença** | política de dados da NASA: uso livre e gratuito, com a citação. |
| **Citação** | NASA Langley Research Center (LaRC) POWER Project, APIs mensal e de climatologia e stores Zarr do MERRA-2, GWETROOT (MERRA-2; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1). |
| **App desktop** | sim |
| **App web** | No app web: a mesma API da radiação solar e o Zarr do POWER no S3, que libera a leitura pelo navegador; ainda não testado no web. |

[Todas as camadas](README.md)
