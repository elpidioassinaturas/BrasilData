# Evapotranspiração real a 300 m (WaPOR, FAO)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A evapotranspiração real com a interceptação (a água que o solo e as plantas devolvem ao ar) e as partes dela, a transpiração, a evaporação do solo e a interceptação pelas folhas, do WaPOR v3 da FAO, pelo modelo ETLook sobre imagens dos satélites PROBA-V e Sentinel-3.

![Mapa exemplo: Evapotranspiração real a 300 m (WaPOR, FAO) em Viçosa (MG)](wapor-evapotranspiracao.png)

*Mapa exemplo: Viçosa (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Clima |
| **Fonte** | FAO (Organização das Nações Unidas para a Alimentação e a Agricultura). |
| **Período** | um ano, mês ou decêndio de 2018 até o mais recente publicado (o mês sai uns dias depois de acabar; o decêndio, uns 3 dias depois de acabar, cerca de 9 dias depois do começo dele). |
| **Resolução ou escala** | 300 m (1/341°); numa área grande, a pirâmide do arquivo (600 m ou mais); posto na grade do projeto. |
| **Unidades** | mm por ano, mm por mês ou mm por dia (a média do decêndio). |
| **Legenda** | Escala contínua fixa, do bege (pouca água) ao azul-esverdeado (muita): de 0 a 1.500 mm no ano (600 na evaporação e 300 na interceptação), de 0 a 150 mm no mês e de 0 a 5 mm por dia no decêndio. |
| **Cuidados de uso** | Estimativa de satélite, não medida de campo; nas nuvens persistentes, o modelo preenche com dados de outras datas. A célula de 300 m mistura usos nas bordas de talhões. A grade do projeto mais fina que 300 m não cria detalhe. |
| **Licença** | CC BY-NC-SA 3.0 IGO (FAO): uso não comercial, com a mesma licença. |
| **Citação** | FAO (2024), WaPOR v3: FAO's portal to monitor Water Productivity through Open access of Remotely sensed derived data, nível 1 (300 m), https://data.apps.fao.org/wapor. |
| **App desktop** | sim |
| **App web** | não: o RustGIS ainda não lê a janela de um arquivo remoto no app web (os arquivos da FAO liberam a leitura pelo navegador). |

[Todas as camadas](README.md)
