# Previsão do BAM (CPTEC/INPE) ou do GFS (NOAA)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A chuva somada ou a temperatura média prevista nos próximos dias pelo BAM, o modelo global de previsão do tempo do CPTEC/INPE, ou pelo GFS, o da NOAA.

![Mapa exemplo: Previsão do BAM (CPTEC/INPE) ou do GFS (NOAA) em Brasil](bam-previsao.png)

*Mapa exemplo: Brasil, com o dado do plugin e a folha feita à parte no RustGIS.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Previsão |
| **Fonte** | CPTEC/INPE (Centro de Previsão de Tempo e Estudos Climáticos); NOAA/NCEP (GFS). |
| **Período** | BAM: de 1 a 10 dias; GFS: de 1 a 16 dias; a partir das 00 UTC (21h de Brasília) da rodada mais recente, ou de uma rodada passada (o servidor do CPTEC guarda desde 2025; o balde da NOAA, desde 2021). |
| **Resolução ou escala** | BAM: cerca de 20 km (0,18°, TQ0666); GFS: cerca de 28 km (0,25°); interpolada para a grade do projeto. |
| **Unidades** | mm (chuva somada) ou °C (temperatura média). |
| **Legenda** | A chuva, do branco ao azul, verde, amarelo, vermelho e roxo, nas mesmas cores e escalas da Chuva prevista; a temperatura, de 0 °C (azul-escuro) a 40 °C (vermelho-escuro). |
| **Cuidados de uso** | É uma rodada de um modelo só: compare o BAM com o GFS, com a Chuva prevista do ECMWF e com o ensemble. A grade de 20 km não vê a chuva de uma encosta nem de uma tempestade isolada. A temperatura é a média de quatro horários (03h, 09h, 15h e 21h), não a média das máximas e mínimas. Cada dia baixa quatro registros de cerca de 4 MB do servidor do CPTEC. Na janela do RustGIS 0.8.0, o comando só termina uns 10 minutos depois de os registros chegarem, com um aviso em inglês de que a espera acabou; a correção foi enviada ao RustGIS. No GFS, a chuva vem do acumulado desde o início da rodada (um registro de menos de 1 MB), e cada registro da temperatura tem menos de 1 MB. |
| **Licença** | dados públicos do INPE, com a citação da fonte; GFS: domínio público (NOAA). |
| **Citação** | CPTEC/INPE, Modelo Atmosférico Global Brasileiro (BAM), TQ0666L064; Figueroa, S. N. et al. (2016), Weather and Forecasting 31, 1547–1572, doi:10.1175/WAF-D-16-0062.1; NOAA/NCEP, Global Forecast System (GFS), 0,25°, pelo NOAA Open Data Dissemination na AWS. |
| **App desktop** | sim |
| **App web** | não (o app web ainda não baixa um trecho de arquivo de outro site). |

[Todas as camadas](README.md)
