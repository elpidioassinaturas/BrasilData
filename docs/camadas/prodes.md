# Desmatamento anual (PRODES) ou perda de árvores (GFW)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

O desmatamento anual mapeado pelo INPE (PRODES) no bioma escolhido na janela do comando: Amazônia Legal (o padrão), Cerrado, Caatinga, Mata Atlântica, Pantanal ou Pampa. Os polígonos de vegetação nativa suprimida a cada ano Ou, na fonte Global Forest Watch, a perda de cobertura arbórea da Universidade de Maryland (Hansen et al.): o ano em que as árvores com mais de 5 m foram derrubadas ou morreram, em qualquer lugar.

![Mapa exemplo: Desmatamento anual (PRODES) ou perda de árvores (GFW) em Novo Progresso (PA)](prodes.png)

*Mapa exemplo: Novo Progresso (PA), com o dado do plugin e a folha feita à parte no RustGIS.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Desmatamento |
| **Fonte** | INPE; ou Universidade de Maryland (GLAD) e Global Forest Watch. |
| **Período** | de 2000 (na Amazônia Legal, de 2008) até o último ano publicado (o ano PRODES vai de agosto a julho); no GFW, de 2001 a 2025. |
| **Resolução ou escala** | imagens Landsat e equivalentes, 30 m; área mínima de 1 a 6,25 ha; no GFW, 0,00025° (cerca de 28 m), posta na grade do projeto. |
| **Unidades** | área em km² (area_km) |
| **Legenda** | Polígonos pelo ano do desmatamento (year), com a classe (class_name), a data da imagem e o satélite. No GFW, o ano da perda, do amarelo (mais antigo) ao vermelho-escuro (mais recente). |
| **Cuidados de uso** | Mapeia o corte raso da vegetação nativa, não a degradação nem a regeneração. Polígonos menores que a área mínima (1 ha no Cerrado e na Mata Atlântica, 6,25 ha na Amazônia) ficam de fora; nuvens escondem parte de alguns anos. O GFW inclui o corte de eucalipto e pínus e as árvores mortas pelo fogo ou pela seca: não é só desmatamento nem o dado oficial. |
| **Licença** | CC BY-SA 4.0 (PRODES); CC BY 4.0 (GFW) |
| **Citação** | INPE, PRODES (TerraBrasilis): Amazônia Legal, Cerrado, Caatinga, Mata Atlântica, Pantanal e Pampa; ou Hansen, M. C. et al. 2013, Science 342: 850–53, doi:10.1126/science.1244693, Global Forest Change 2000–2025 v1.13. |
| **App desktop** | sim |
| **App web** | sim |

[Todas as camadas](README.md)
