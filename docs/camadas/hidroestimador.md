# Chuva agora (Hidroestimador, INPE)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A taxa de chuva de um instante, estimada pela temperatura do topo das nuvens no infravermelho do satélite geoestacionário GOES-19 (Hidroestimador, da Divisão de Satélites e Sistemas Ambientais do INPE).

![Mapa exemplo: Chuva agora (Hidroestimador, INPE) em Zona da Mata (MG)](hidroestimador.png)

*Mapa exemplo: Zona da Mata (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Chuva observada |
| **Fonte** | INPE (CPTEC, Divisão de Satélites e Sistemas Ambientais). |
| **Período** | um horário de 10 minutos: o mais recente (uns 15 minutos de atraso) ou o de uma hora pedida, de abril de 2025 em diante. |
| **Resolução ou escala** | cerca de 4 km (0,0383° × 0,0359°), a cada 10 minutos. |
| **Unidades** | mm/h (a taxa instantânea, não o acumulado). |
| **Legenda** | A escala de 0 a 20 mm/h, nas cores da Chuva prevista (a cor satura acima disso). As células sem chuva ficam sem cor. |
| **Cuidados de uso** | É uma estimativa por satélite, não é observação nem alerta oficial: siga a Defesa Civil e o INMET. Usa só o infravermelho: erra mais nas chuvas fracas e quentes (do litoral e do relevo) e pode marcar chuva sob nuvens altas e frias que não chovem. O arquivo marca as células secas como sem dado, então a média e a máxima do aviso são só dos lugares onde chove. É um instante: para o total do dia ou do mês, use as estações do CEMADEN ou o CHIRPS. |
| **Licença** | dados públicos do INPE, com a citação da fonte (licença não declarada no repositório). |
| **Citação** | INPE/CPTEC, Divisão de Satélites e Sistemas Ambientais: Hidroestimador (Vicente, G. A., Scofield, R. A. e Menzel, W. P. 1998. The operational GOES infrared rainfall estimation technique. Bulletin of the American Meteorological Society 79(9), 1883-1898), repositório ftp.cptec.inpe.br/goes/goes19/hidroest. |
| **App desktop** | sim |
| **App web** | não testado: o repositório do INPE aceita pedidos do app web (CORS), e o leitor de GrADS do RustGIS não usa o GDAL. |

[Todas as camadas](README.md)
