# Metano (EMIT)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

O metano visto pelo EMIT, o espectrômetro de imagem da NASA na Estação Espacial Internacional: as plumas confirmadas (o contorno de cada pluma que a equipe do EMIT revisou) ou o realce do metano de uma passagem, a coluna acima do normal estimada por um filtro casado no infravermelho de ondas curtas.

![Mapa exemplo: Metano (EMIT) em Mauá (SP)](emit-metano.png)

*Mapa exemplo: Mauá (SP), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Imagens de satélite › Hiperespectral |
| **Fonte** | NASA/JPL e LP DAAC |
| **Período** | plumas de agosto de 2022 em diante, todas as datas; o realce, de uma passagem (a que cobre a área com menos nuvem, ou a do dia escolhido). |
| **Resolução ou escala** | 60 m; as plumas, como polígonos |
| **Unidades** | realce em ppm·m (partes por milhão vezes metro); as plumas, sem unidade (polígonos). |
| **Legenda** | Plumas em vermelho, com os campos pluma, data, hora (UTC), ano, arquivo (o GeoTIFF da pluma) e metadados (o JSON com a taxa de emissão). No realce, do amarelo-claro (0) ao vinho (1.500 ppm·m ou mais); abaixo de 0, transparente. |
| **Cuidados de uso** | O EMIT só vê plumas fortes (aterros, minas de carvão, poços e gasodutos com vazamento) e só nos dias em que passou sem nuvem: não há pluma não quer dizer que não há emissão. O realce de uma passagem tem ruído, e superfícies muito claras ou escuras imitam metano: só acima de uns 500 ppm·m, numa forma de pluma, vale olhar. Para o metano regional, use o do Sentinel-5P. O realce pede o login Earthdata; as plumas, não. |
| **Licença** | dados da NASA de uso livre e aberto, com citação. |
| **Citação** | EMIT L2B Estimated Methane Plume Complexes 60 m V002, doi:10.5067/EMIT/EMITL2BCH4PLM.002, e EMIT L2B Methane Enhancement Data 60 m V003, doi:10.5067/EMIT/EMITL2BCH4ENH.003, NASA LP DAAC. |
| **App desktop** | sim |
| **App web** | No app web: as plumas vêm do catálogo da NASA, que aceita pedidos do app web; o realce depende do login Earthdata. Ainda não testado no web. |

[Todas as camadas](README.md)
