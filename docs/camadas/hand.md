# Altura acima da drenagem (HAND, ASF)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A altura acima da drenagem mais próxima (HAND): o desnível de cada célula até o fundo do canal para onde ela drena, calculado pela ASF sobre o Copernicus GLO-30.

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py hand`.*

| | |
|---|---|
| **Onde na aba** | Meio físico › Relevo |
| **Fonte** | Alaska Satellite Facility (ASF), sobre o Copernicus DEM GLO-30 (DLR e Airbus), no Registro de Dados Abertos da AWS. |
| **Período** | o Copernicus GLO-30 de 2021 (dados do TanDEM-X de 2011 a 2015); calculado em 2022. |
| **Resolução ou escala** | 1″ (cerca de 30 m); numa grade mais grossa, a visão reduzida do arquivo (60, 120 ou 240 m). |
| **Unidades** | metros acima da drenagem |
| **Legenda** | Escala contínua do azul (perto da drenagem, 0 a 5 m) ao verde-claro e ao marrom (topo dos morros, 150 m ou mais). |
| **Cuidados de uso** | Feito sobre um modelo de superfície: na mata, a altura das copas entra no cálculo, e a rede de drenagem vem só do relevo (um limiar de área de contribuição), sem conferir com os rios mapeados. Em planícies muito planas e em reservatórios o fundo do canal pode sair deslocado. |
| **Licença** | a do Copernicus DEM: uso livre e gratuito, com esta citação. |
| **Citação** | Alaska Satellite Facility (2022), GLO-30 Height Above Nearest Drainage (HAND), feito com o HydroSAR sobre o Copernicus DEM GLO-30 de 2021; Copernicus DEM, © DLR e.V. 2010-2014 e © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o balde da AWS libera a leitura pelo navegador (CORS), mas o app web ainda não lê só a janela da área; até 4 tiles, baixados inteiros (de 15 a 75 MB cada). |

[Todas as camadas](README.md)
