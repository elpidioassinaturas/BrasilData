# Chuva nas estações (CEMADEN e INMET)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A chuva medida nas estações automáticas do CEMADEN: os acumulados das últimas horas em cada pluviômetro e nas estações hidrológicas, geotécnicas e agrometeorológicas. Ou, à escolha, as médias e a série mensal de chuva e temperatura das estações automáticas do INMET.

![Mapa exemplo: Chuva nas estações (CEMADEN e INMET) em Zona da Mata (MG)](cemaden-chuva.png)

*Mapa exemplo: Zona da Mata (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Chuva observada |
| **Fonte** | CEMADEN (MCTI); INMET |
| **Período** | agora: os acumulados de 1, 3, 6, 12, 24, 48, 72 e 96 horas até a última leitura, atualizados a cada 10 minutos; as do INMET, de 2000 a 2024. |
| **Resolução ou escala** | pontos (a posição de cada estação); leituras a cada 10 minutos com chuva e a cada hora sem. |
| **Unidades** | mm (chuva_10min, chuva_1h a chuva_96h); leitura_utc em UTC (aaaa-mm-dd hh:mm); do INMET, chuva_anual em mm e temp_media em °C. |
| **Legenda** | Círculos pela chuva em 24 horas (faixa_24h): 0 mm, 0,2 a 10 mm, 10 a 25, 25 a 50, 50 a 100 e mais de 100 mm; vazio e cinza, sem leitura nas últimas 24 horas. Campos: código, nome, tipo, município, UF, código do IBGE, hora da última leitura e os acumulados. Do INMET: círculos em 5 classes de chuva média do ano, e a tabela Série mensal das estações. |
| **Cuidados de uso** | Dado bruto, sem consistência: um pluviômetro entupido marca zero, e um defeito pode dar valores absurdos. Um campo vazio é intervalo sem leitura (estação fora do ar). As coordenadas vêm da lista das estações que vem no plugin: uma estação nova fica de fora até a versão seguinte. Para séries históricas, use a PED do CEMADEN (cadastro gratuito). No INMET, um mês só tem valor com 90% das horas lidas, e a média do ano pede 5 anos de cada mês; o que falta não é preenchido. São dados brutos, em horas UTC, e a maior parte das estações começou depois de 2006: não são as normais climatológicas. |
| **Licença** | licença não declarada para os dados; citar a fonte (o conteúdo do portal do CEMADEN é CC BY-ND 3.0); INMET: dados públicos, a cópia é CC BY 4.0. |
| **Citação** | CEMADEN/MCTI, rede observacional de estações (data from the CEMADEN/MCTI observational network), pelo mapa interativo (mapainterativo.cemaden.gov.br); INMET, BDMEP, leituras horárias de 2000 a 2024 (cópia de doi:10.5281/zenodo.14920239). |
| **App desktop** | sim |
| **App web** | não: o servidor não aceita pedidos do app web. |

[Todas as camadas](README.md)
