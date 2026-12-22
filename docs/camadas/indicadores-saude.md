# Indicadores de saúde (DATASUS)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Indicadores de saúde por município, do DATASUS: nascidos vivos e as condições do nascimento (SINASC), óbitos e as causas (SIM), mortalidade infantil e leitos (CNES), por local de residência. Ou, à escolha, os casos e os óbitos de SRAG (síndrome respiratória aguda grave) de um ano, todos ou por agente. Há também os óbitos por causa (15 grupos da CID-10, por sexo e idade) e quatro temas dos nascimentos, por ano.

![Mapa exemplo: Indicadores de saúde (DATASUS) em Viçosa (MG)](indicadores-saude.png)

*Mapa exemplo: Viçosa (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Sociedade e economia › Saúde |
| **Fonte** | Ministério da Saúde (DATASUS); IBGE |
| **Período** | o último ano fechado do SIM e do SINASC (a mortalidade infantil soma os 3 últimos anos); os leitos, o último mês do CNES; a SRAG, de 2019 ao ano corrente, atualizada toda semana; óbitos por causa e nascimentos, 2022 a 2024. |
| **Resolução ou escala** | município |
| **Unidades** | número de nascidos e de óbitos; % dos nascidos ou dos óbitos com a informação preenchida; óbitos por mil habitantes; óbitos de menores de 1 ano por mil nascidos vivos; leitos e leitos do SUS por mil habitantes. |
| **Legenda** | Na camada Indicadores por município, os municípios que cruzam a área (até 200, mostrados só dentro dela); o layout faz um mapa coroplético da mortalidade infantil. Os dados vêm num retrato guardado no plugin. Campos: saude_nascidos, saude_baixo_peso_pct, saude_cesarea_pct, saude_mae_adolescente_pct, saude_prenatal7_pct, saude_obitos, saude_mortalidade_mil, saude_mort_infantil, saude_externas_pct, saude_circulatorio_pct, saude_neoplasias_pct, saude_respiratorio_pct, saude_leitos, saude_leitos_sus, saude_leitos_sus_mil, saude_populacao. Da SRAG: srag_casos, srag_obitos e srag_recorte (o agente, o ano e a data do banco). Dos óbitos: obitos_n, obitos_100mil e obitos_recorte. Dos nascimentos: nasc_pct, nasc_base (nascidos com a informação) e nasc_recorte. |
| **Cuidados de uso** | Num município pequeno, poucos casos mudam muito as taxas: compare a mortalidade infantil com a da microrregião. O SIM e o SINASC subnotificam em parte do Norte e do Nordeste. Os leitos contam onde ficam, não onde mora quem os usa: uma cidade-polo tem mais leitos por habitante. As partes são das declarações com a informação preenchida. A SRAG conta os casos hospitalizados ou mortos com tosse ou dor de garganta e sinal de gravidade, a definição do Ministério da Saúde; são contagens, não taxas, e as últimas semanas do ano corrente ainda vão subir. A taxa de óbitos é bruta, sem padronizar pela idade, e usa a população de 2024 em todos os anos; em município pequeno ela oscila muito de um ano para outro. Com sexo ou idade, sai só o número. |
| **Licença** | dados abertos do Ministério da Saúde e do IBGE, com citação da fonte. |
| **Citação** | Ministério da Saúde, DATASUS: Sistema de Informações sobre Mortalidade (SIM), Sistema de Informações sobre Nascidos Vivos (SINASC) e Cadastro Nacional de Estabelecimentos de Saúde (CNES), pelo FTP de disseminação; IBGE, estimativas da população (tabela 6579); Ministério da Saúde, banco de dados da SRAG (Sivep-Gripe). |
| **App desktop** | sim |
| **App web** | sim; a SRAG, não |

[Todas as camadas](README.md)
