# Focos de calor (INPE)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os focos de calor detectados por satélite (Programa Queimadas do INPE) no período escolhido na janela do comando: as últimas 48 horas, os últimos 7 dias ou o mês corrente.

![Mapa exemplo: Focos de calor (INPE) em Zona da Mata (MG)](inpe-focos.png)

*Mapa exemplo: Zona da Mata (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Vegetação e meio ambiente › Queimadas |
| **Fonte** | INPE |
| **Período** | as últimas 48 horas ou os 7 dias até o último foco que o INPE guarda, mesmo na virada do mês (nos primeiros dias do ano, só os de janeiro); ou do dia 1º do mês até agora. |
| **Resolução ou escala** | pontos (o centro do pixel do satélite: 375 m a 4 km, conforme o sensor). |
| **Unidades** | sem unidade (cada ponto é um foco); data e hora em UTC. |
| **Legenda** | Pontos com a data e a hora em UTC, o satélite, o bioma e o município; também os dias sem chuva, o risco de fogo e a potência radiativa (frp). |
| **Cuidados de uso** | Um foco é um pixel quente, não um incêndio: um fogo grande dá vários focos, e um pequeno ou sob nuvem pode não aparecer. A posição tem erro de até centenas de metros. Antes eram os comandos inpe-focos-48h, inpe-focos-7d e inpe-focos-mes. |
| **Licença** | dados abertos do INPE, com citação da fonte. |
| **Citação** | INPE, Programa Queimadas, focos de calor de todos os satélites (BDQueimadas e TerraBrasilis; o mês corrente pelos arquivos diários do servidor de dados do INPE). |
| **App desktop** | sim |
| **App web** | sim |

[Todas as camadas](README.md)
