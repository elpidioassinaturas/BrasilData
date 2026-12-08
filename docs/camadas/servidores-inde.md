# Servidores de mapas da INDE

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os servidores de mapas (WMS) da Infraestrutura Nacional de Dados Espaciais (INDE), salvos nas fontes de dados do RustGIS: os de 59 órgãos federais, estaduais e municipais e universidades que a INDE cataloga. Cada servidor tem as suas camadas, que o RustGIS lista e adiciona ao mapa.

*Sem mapa exemplo: o comando não traz camada; ele salva os servidores no painel Data Sources do RustGIS.*

| | |
|---|---|
| **Onde na aba** | Território › Cartografia |
| **Fonte** | INDE (Comissão Nacional de Cartografia, CONCAR) e os órgãos que publicam cada servidor. |
| **Período** | o de cada camada, como o órgão a publica; lista de servidores conferida em 08/12/2026. |
| **Resolução ou escala** | a de cada camada (de 1:1.000.000 a cadastros municipais). |
| **Unidades** | sem unidade: imagens dos mapas |
| **Legenda** | A de cada camada, desenhada pelo servidor do órgão (o GetLegendGraphic do WMS). |
| **Cuidados de uso** | Só para ver: o WMS manda imagens, sem os valores, e não recorta pela área. Dos 71 servidores da lista da INDE, 12 não responderam em 08/12/2026 e ficaram de fora. A ANA, a Embrapa e a PRODEMGE levam de 17 a 60 s para listar as camadas; a PRODEMGE só tem http, que o app web não pede. |
| **Licença** | a de cada órgão; em geral dados abertos do governo, sem licença declarada no serviço. |
| **Citação** | Infraestrutura Nacional de Dados Espaciais (INDE), catálogo de geosserviços (visualizador.inde.gov.br); cite o órgão de cada camada. |
| **App desktop** | sim |
| **App web** | em parte: só os servidores que aceitam o app web (CORS), como os da FUNAI, do Censipam, da Marinha, do Sisema-MG e do DataGeo-SP; os da INDE e do IBGE não aceitam. |

[Todas as camadas](README.md)
