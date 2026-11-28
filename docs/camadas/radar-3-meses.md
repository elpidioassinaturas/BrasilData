# Radar 10 m em 3 meses (Sentinel-1)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Uma composição colorida multitemporal do radar Sentinel-1 em 10 m: a mediana de cada um de 3 meses, o 1º no vermelho, o 2º no verde e o 3º no azul.

![Mapa exemplo: Radar 10 m em 3 meses (Sentinel-1) em Cascavel (PR)](radar-3-meses.png)

*Mapa exemplo: Cascavel (PR), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Uso e cobertura. |
| **Fonte** | Microsoft Planetary Computer (Catalyst; ESA Copernicus). |
| **Período** | 3 meses desde 10/2014, em até 2 anos; cada mês, 2 a 4 passagens da mesma órbita. |
| **Resolução ou escala** | 10 m |
| **Unidades** | dB em cada canal (VH ou VV), ou o RVI, de 0 a 1. |
| **Legenda** | A cor diz em qual mês houve mais retorno: vermelho só no 1º, verde só no 2º, azul só no 3º, amarelo no 1º e no 2º, ciano no 2º e no 3º, magenta no 1º e no 3º. Cinza não mudou (mata clara, pasto médio, solo nu escuro), água preta, cidade branca. Os 3 canais na mesma escala (VH de −20 a −12 dB; VV de −14 a −5 dB; RVI = 4·VH/(VV+VH) de 0,35 a 1,05, que sofre menos com a chuva). |
| **Cuidados de uso** | A cor é uma pista, não uma classificação: para dizer a cultura, compare com o MapBiomas ou com o calendário agrícola do lugar. Uma chuva na véspera de uma passagem sobe o VV do solo nu; a mediana do mês atenua. No relevo forte, as encostas viradas para o satélite brilham nos 3 meses. Um mês com uma passagem só fica mais granulado. O RVI lê as duas polarizações de todas as órbitas: num município inteiro, de 10 a 15 minutos; num recorte de 10 km, cerca de 1 minuto. No RVI, a cidade sai escura (o VV forte das construções baixa o índice). A posição não é exata: em oito áreas planas do Brasil, o dado ficou de 13 a 33 m a oeste do Sentinel-2. Precisa do RustGIS desktop ou de linha de comando (a janela remota) e da Composite Bands do GeoLibre; áreas de até cerca de 220 km. |
| **Licença** | CC-BY 4.0, com citação |
| **Citação** | Sentinel-1 Radiometrically Terrain Corrected (RTC), Microsoft Planetary Computer, coleção sentinel-1-rtc, processado pela Catalyst a partir do GRD da ESA; contém dados Copernicus Sentinel-1 modificados (ESA). |
| **App desktop** | sim |
| **App web** | No app web: a leitura da janela remota só existe no desktop e na linha de comando. |

[Todas as camadas](README.md)
