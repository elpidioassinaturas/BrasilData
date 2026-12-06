# Geada, temperatura do solo e graus-dia (NASA POWER)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os dias de geada (com a mínima a 2 m abaixo de 0 °C), a temperatura da camada de cima do solo do modelo (cerca dos primeiros 10 cm) ou os graus-dia acima de 10 °C (a soma, dia a dia, do quanto a temperatura média passou de 10 °C), da reanálise MERRA-2, e a anomalia deles.

![Mapa exemplo: Geada, temperatura do solo e graus-dia (NASA POWER) em Região Sul](power-agro.png)

*Mapa exemplo: Região Sul, feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Tempo e clima › Clima |
| **Fonte** | NASA Langley (POWER) e NASA GMAO (MERRA-2). |
| **Período** | média de 2001 a 2025, ou um mês ou ano desde 1981 (o valor ou a anomalia); o valor vem do Zarr do POWER (RustGIS 0.10.0 em diante) ou da API. |
| **Resolução ou escala** | 0,625° × 0,5° (cerca de 55 × 65 km), interpolada para a grade do projeto. |
| **Unidades** | dias de geada e °C·dia (somados no mês ou no ano); °C na temperatura do solo. |
| **Legenda** | Geada: do branco ao azul, de 0 a 5 dias no mês e de 0 a 10 no ano. Temperatura do solo: do azul ao vermelho, de 10 a 32 °C. Graus-dia: do azul ao vermelho, de 100 a 650 no mês e de 2.500 a 7.000 no ano. As anomalias com branco no zero. |
| **Cuidados de uso** | Numa célula de 50 km, a geada das baixadas frias e dos topos fica diluída: os números são bem menores que os das estações e mostram onde geia, não quantas vezes geia num lugar (na média de 2001 a 2025, poucos pontos passam de 8 dias por ano). A temperatura do solo é a do solo do modelo, sem a cobertura de cada lugar. A base de 10 °C dos graus-dia serve para muitas culturas e pragas, mas não para todas (de 6 a 13 °C, conforme a cultura e a fase). É um modelo de cerca de 50 km: mostra a variação regional, não o valor de um lugar. Não foi comparado com medidas em campo pelo BrasilData. Os meses saem com alguns meses de atraso, e o ano, só completo. Não serve para tendências: os satélites que alimentam o modelo mudaram desde 1981. O mar não tem dado. Numa área com menos de umas 10 células, use o valor como regional. |
| **Licença** | política de dados da NASA: uso livre e gratuito, com a citação. |
| **Citação** | NASA Langley Research Center (LaRC) POWER Project, APIs mensal e de climatologia e stores Zarr do MERRA-2, FROST_DAYS, TSOIL1 e CDD10 (MERRA-2; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1). |
| **App desktop** | sim |
| **App web** | No app web: a mesma API da radiação solar e o Zarr do POWER no S3, que libera a leitura pelo navegador; ainda não testado no web. |

[Todas as camadas](README.md)
