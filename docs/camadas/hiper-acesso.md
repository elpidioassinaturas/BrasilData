# Acesso aos hiperespectrais

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Quantas cenas de cada sensor hiperespectral há no retângulo da área e como pedir cada um: o EMIT e o PACE OCI (NASA), a amostra aberta da Tanager (Planet) e o caminho de pedido do EnMAP, do PRISMA, do DESIS, do AVIRIS, do NEON e do Wyvern.

*Sem mapa exemplo: a camada não chega pelo `rustgis-cli`, que faz os mapas (veja App web).*

| | |
|---|---|
| **Onde na aba** | Imagens de satélite › Hiperespectral |
| **Fonte** | NASA (CMR), Planet |
| **Período** | o que os catálogos têm no dia do clique |
| **Resolução ou escala** | sem resolução (uma tabela); a dos sensores vai de 1 m (aviões) a cerca de 1 km (PACE). |
| **Unidades** | número de cenas no retângulo da área |
| **Legenda** | Uma tabela, uma linha por sensor e produto: sensor, produto, cenas, como pedir e o comando do BrasilData que lê o dado. |
| **Cuidados de uso** | Conta as cenas que cruzam o retângulo da área, não o contorno, e com qualquer nuvem: muitas não servem. O EMIT tem duas versões da refletância, e parte das cenas da 001 repete a 002. Os catálogos dos sensores europeus (EnMAP, PRISMA, DESIS) pedem cadastro e não são consultados; o texto é o de 29/11/2026. |
| **Licença** | a tabela não tem licença própria; cada dado, a do seu sensor. |
| **Citação** | Catálogo CMR da NASA (EMIT e PACE OCI); Tanager STAC Data, www.planet.com/data/stac, Planet Labs PBC, CC BY 4.0. |
| **App desktop** | sim |
| **App web** | No app web: o CMR e o catálogo da Planet aceitam pedidos do app web; ainda não testado no web. |

[Todas as camadas](README.md)
