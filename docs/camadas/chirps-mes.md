# Chuva do mês (CHIRPS v3 ou IMERG)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A chuva total de um mês, estimada por satélite: do CHIRPS v3.0 (infravermelho corrigido com estações, só em terra) ou do IMERG da NASA (micro-ondas e infravermelho calibrados com pluviômetros, na terra e no mar), que também dá o ano, a média de 2001 a 2020 e a anomalia.

![Mapa exemplo: Chuva do mês (CHIRPS v3 ou IMERG) em Zona da Mata (MG)](chirps-mes.png)

*Mapa exemplo: Zona da Mata (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Chuva observada |
| **Fonte** | Climate Hazards Center (Universidade da Califórnia em Santa Bárbara); NASA (GPM IMERG, pelo projeto POWER). |
| **Período** | CHIRPS: um mês, de janeiro de 1981 até o último mês fechado (o total sai na terceira semana do mês seguinte). IMERG: um mês ou ano desde 1998 (o mês sai no começo do mês seguinte, e os meses recentes podem ser regravados quando sai o IMERG Final, uns 3,5 meses depois), e a média de 2001 a 2020 de um mês ou do ano. |
| **Resolução ou escala** | CHIRPS: 0,05° (cerca de 5,5 km); IMERG: 0,1° (cerca de 11 km). |
| **Unidades** | mm no mês ou no ano |
| **Legenda** | A escala da Chuva prevista, de 0 a 400 mm no mês (no ano do IMERG, de 0 a 3.000 mm; a cor satura acima disso). A anomalia do IMERG vai do marrom (menos chuva que a média) ao verde-azulado (mais chuva), de -150 a 150 mm no mês e de -600 a 600 mm no ano. |
| **Cuidados de uso** | É uma estimativa: onde há poucas estações, segue o satélite e erra mais nas chuvas fortes e no relevo. As falhas do satélite são preenchidas com o ERA5 (0,25°). Quando o servidor do CHIRPS não atende ou limita os pedidos, o mês vem da reserva, o cubo do CGIAR Climate Data Hub no Hugging Face, que soma os dias do mesmo CHIRPS v3 (em cinco meses conferidos, diferença média de 0,1 a 0,15 mm e máxima de 1,2 mm); o nome da camada diz, e cada leitura baixa uns 12 MB ou mais, mesmo numa área pequena. Para o total de uma estação, use as séries da ANA ou do INMET. O IMERG do NASA POWER vem em mm por dia: o plugin multiplica pelos dias do período (na média de fevereiro, 28,25). Ele erra mais nas chuvas fortes e curtas e no relevo, e a média dele é de 2001 a 2020, não a normal climatológica de 1991 a 2020. |
| **Licença** | licença não declarada no README da v3; o Climate Hazards Center distribui o CHIRPS como domínio público (CC0), com a citação; IMERG: dados da NASA, de uso livre, com a citação. |
| **Citação** | Climate Hazards Center, CHIRPS v3.0 (Funk, C. et al. 2015. The climate hazards infrared precipitation with stations, a new environmental record for monitoring extremes. Scientific Data 2, 150066, doi:10.1038/sdata.2015.66); NASA GPM IMERG V07 (Huffman, G.J. et al. 2023. GPM IMERG Final Precipitation L3 Half Hourly 0.1 degree x 0.1 degree V07, NASA GES DISC, doi:10.5067/GPM/IMERG/3B-HH/07), pelos stores Zarr do NASA POWER (NASA Langley Research Center, POWER Project). |
| **App desktop** | sim |
| **App web** | CHIRPS: não, o servidor não aceita pedidos do app web; IMERG: sim (os stores do NASA POWER têm CORS), com o RustGIS 0.10.0. |

[Todas as camadas](README.md)
