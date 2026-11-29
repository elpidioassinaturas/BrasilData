# Radar 10 m, composição colorida (Sentinel-1)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A composição colorida do radar Sentinel-1 em 10 m: a mediana do VV no vermelho, a do VH no verde e o índice de vegetação do radar (RVI = 4·VH/(VV+VH)) no azul.

![Mapa exemplo: Radar 10 m, composição colorida (Sentinel-1) em Viçosa (MG)](radar-10m-cor.png)

*Mapa exemplo: Viçosa (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Uso e cobertura. |
| **Fonte** | Microsoft Planetary Computer (Catalyst; ESA Copernicus). |
| **Período** | as passagens mais recentes da mesma órbita (de 2 a 30, uma a cada 12 dias). |
| **Resolução ou escala** | 10 m |
| **Unidades** | dB no vermelho e no verde; o RVI, de 0 a 4 (quase sempre de 0,5 a 1,3), no azul. |
| **Legenda** | Mata em verde e amarelo-claros, lavoura baixa e solo exposto em laranja e marrom, vegetação nova em azul e lilás, cidade e construções em amarelo vivo, água em azul forte (nela, o RVI é só ruído). |
| **Cuidados de uso** | A mediana mistura as estações do ano: um pivô com culturas diferentes no período sai em setores de cores diferentes. O relevo íngreme deixa sombras e encostas claras. A posição não é exata: em oito áreas planas do Brasil, o dado ficou de 13 a 33 m a oeste do Sentinel-2 (mediana de 18 m; medido em 22/11/2026), e no relevo forte o desvio muda de um lugar para outro; confira antes de sobrepor a outro dado de 10 m. A resolução real do GRD é de cerca de 20 × 22 m, em pixels de 10 m. Precisa do RustGIS desktop ou de linha de comando (a janela remota); áreas de até cerca de 220 km. |
| **Licença** | CC-BY 4.0, com citação |
| **Citação** | Sentinel-1 Radiometrically Terrain Corrected (RTC), Microsoft Planetary Computer, coleção sentinel-1-rtc, processado pela Catalyst a partir do GRD da ESA; contém dados Copernicus Sentinel-1 modificados (ESA). |
| **App desktop** | sim |
| **App web** | No app web: a leitura da janela remota só existe no desktop e na linha de comando. |

[Todas as camadas](README.md)
