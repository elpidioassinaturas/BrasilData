# Área queimada (MODIS, 500 m)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A área queimada mapeada pelo satélite MODIS (NASA, MCD64A1): num mês, onde queimou; no ano, o mês da última queima de cada célula.

*O mapa exemplo, de Zona da Mata (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py area-queimada`.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Queimadas |
| **Fonte** | NASA (Universidade de Maryland, sensores MODIS do Terra e do Aqua), pelo Planetary Computer da Microsoft. |
| **Período** | um mês, ou um ano inteiro, de novembro de 2000 até uns dois meses atrás (coleção 6.1). |
| **Resolução ou escala** | 463 m (a grade senoidal do MODIS), posta na grade do projeto pela célula mais próxima. |
| **Unidades** | mês da última queima (1 a 12); a área queimada em km² no aviso. |
| **Legenda** | Doze cores, do amarelo (queimou em janeiro) ao vermelho e ao roxo (dezembro); sem cor, sem queima mapeada. |
| **Cuidados de uso** | Células de 500 m: queimadas menores que uma célula (uns 20 ha), sob a copa das árvores ou escondidas por nuvens escapam, e a área em km² é a das células da grade. Para o Brasil, o MapBiomas Fogo mapeia a 30 m. |
| **Licença** | dados da NASA (EOSDIS): uso livre, com a citação. |
| **Citação** | Giglio, L., Justice, C., Boschetti, L. e Roy, D. (2021), MODIS/Terra+Aqua Burned Area Monthly L3 Global 500m SIN Grid V061, NASA EOSDIS Land Processes DAAC, doi:10.5067/MODIS/MCD64A1.061. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o Planetary Computer libera a leitura pelo navegador (CORS), com o token anônimo; precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
