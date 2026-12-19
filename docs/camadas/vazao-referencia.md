# Vazão de referência dos rios (UFRGS)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A vazão de referência de cada trecho de rio do Brasil, a Q95 (a superada em 95% do tempo) e a média de longo termo, estimadas por modelos de aprendizado de máquina do IPH/UFRGS a partir das estações fluviométricas e das características das bacias.

![Mapa exemplo: Vazão de referência dos rios (UFRGS) em Minas Gerais](vazao-referencia.png)

*Mapa exemplo: Minas Gerais, feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Água › Vazão e nível |
| **Fonte** | IPH/UFRGS |
| **Período** | longo termo (estatísticas das séries das estações; publicado em 2024). |
| **Resolução ou escala** | trechos de rio da base ottocodificada: 456.327 no país e nas bacias que drenam para ele; 83.544 com 500 km² ou mais de área de drenagem. |
| **Unidades** | m³/s (q95_m3s, qm_m3s); L/s·km² (q95_esp, qm_esp, a vazão dividida pela área de drenagem); área de drenagem em km² (area_km2). |
| **Legenda** | Linhas coloridas pela vazão por km², do marrom (rios que secam) ao azul-escuro (rios de muita água), em classes fixas, iguais em qualquer área; mais grossas quanto maior a área de drenagem. Num município ou numa bacia, a rede completa; num estado, numa região ou no país, os rios com 500 km² ou mais, e de longe só os maiores. |
| **Cuidados de uso** | Estimativa de modelo, não medida: não substitui a vazão de referência do órgão gestor para outorga. O intervalo de 90% está nos campos q95_min90, q95_max90, qm_min90 e qm_max90; estacao diz se o trecho tem estação. Erra mais no Semiárido: nas estações do Nordeste, o erro mediano da Q95 é de uns 73%. Em 1.209 trechos a Q95 passa da média, como no original. A rede completa é lida no lugar e aparece com falhas em vistas de mais de uns 4° de largura. |
| **Licença** | CC BY 4.0 |
| **Citação** | Barbedo, R.; Possantti, I.; Sorribas, M.; Paiva, R.; Collischonn, W. (2024), Reference Mean and Low Streamflow for all Brazilian Catchments Generated Using Machine Learning Models, Zenodo, doi:10.5281/zenodo.14217002; GeoParquet reordenado pelo BrasilData. |
| **App desktop** | sim |
| **App web** | não: só no app desktop (o GitHub, onde estão os arquivos, não aceita pedidos de páginas web). |

[Todas as camadas](README.md)
