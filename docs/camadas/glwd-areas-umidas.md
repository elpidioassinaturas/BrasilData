# Áreas úmidas (GLWD v2)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os lagos, os rios e as áreas úmidas do Brasil em 33 tipos, do Global Lakes and Wetlands Database v2 (GLWD v2): o tipo que mais ocupa em cada célula de cerca de 500 m.

![Mapa exemplo: Áreas úmidas (GLWD v2) em Brasil](glwd-areas-umidas.png)

*Mapa exemplo: Brasil, feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Água › Recursos hídricos |
| **Fonte** | McGill University, com o projeto HydroSHEDS. |
| **Período** | por volta de 1984 a 2020 (um mapa só) |
| **Resolução ou escala** | 15″ (cerca de 500 m), na resolução do dado; posto na grade do projeto só quando as células dela têm uns 300 m ou mais; o Brasil inteiro, de uma visão de 30″ (cerca de 900 m), com uma célula em cada quatro. |
| **Unidades** | classe (de 1 a 33) |
| **Legenda** | As 33 classes em cores do BrasilData, com os nomes numa camada logo abaixo (que pede as ferramentas GeoLibre do RustGIS; sem elas, o aviso traz os códigos): azuis para a água, verdes e amarelos para as várzeas (beiras de rio) e as beiras de lago, marrons para os brejos, roxos para as turfeiras e rosas e vermelhos para o litoral. Sem cor: a célula não tem área úmida ou, na opção de mais de 50%, tem metade ou menos. |
| **Cuidados de uso** | Há duas opções, e a diferença é grande: as células com mais de 50% de área úmida são 9% do Brasil; as com qualquer área úmida, 26%. A segunda mostra onde há área úmida, e não quanta: um riacho já dá cor à célula inteira. Por isso, a soma das células não é a área úmida. Solo encharcado, na legenda, é o que satura só numa parte do ano, sem lâmina de água. O mapa junta fontes de várias épocas e não serve para ver mudança no tempo nem para uma propriedade ou uma APP. O arquivo só cobre o Brasil e os arredores dele (de 74,05° O a 28,75° O e de 34° S a 5,35° N). As classes não foram comparadas com o MapBiomas. |
| **Licença** | CC BY 4.0 |
| **Citação** | Lehner, B. e outros (2025), Mapping the world's inland surface waters: an upgrade to the Global Lakes and Wetlands Database (GLWD v2), Earth System Science Data 17, 2277–2329, doi:10.5194/essd-17-2277-2025; dados: doi:10.6084/m9.figshare.28519994. |
| **App desktop** | sim |
| **App web** | não: o RustGIS ainda não lê a janela de um arquivo remoto no app web. |

[Todas as camadas](README.md)
