# Evapotranspiração do ano (MODIS, 500 m)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A evapotranspiração real de um ano (a água que o solo e as plantas devolvem ao ar), do MODIS (NASA, MOD16A3GF, com as falhas preenchidas).

*O mapa exemplo, de Zona da Mata (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py modis-evapotranspiracao`.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Clima |
| **Fonte** | NASA (Universidade de Montana, sensor MODIS do Terra), pelo Planetary Computer da Microsoft. |
| **Período** | um ano, de 2001 a 2025 (coleção 6.1) |
| **Resolução ou escala** | 463 m (a grade senoidal do MODIS); numa grade mais fina, interpolada. |
| **Unidades** | mm por ano (kg/m² por ano) |
| **Legenda** | Escala contínua do amarelo-claro (pouca, 0 mm) ao azul-escuro (muita, 2.000 mm por ano). |
| **Cuidados de uso** | Modelo (Penman-Monteith) com o clima de uma reanálise e a vegetação do MODIS: cidades, água e solo exposto ficam sem dado, e a resolução não separa talhões pequenos. |
| **Licença** | dados da NASA (EOSDIS): uso livre, com a citação. |
| **Citação** | Running, S., Mu, Q., Zhao, M. e Moreno, A. (2021), MODIS/Terra Net Evapotranspiration Gap-Filled Yearly L4 Global 500m SIN Grid V061, NASA EOSDIS Land Processes DAAC, doi:10.5067/MODIS/MOD16A3GF.061. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o Planetary Computer libera a leitura pelo navegador (CORS), com o token anônimo; precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
