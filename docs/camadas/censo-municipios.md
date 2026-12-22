# Censos por município (IBGE)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

População, área e densidade de 2022 (Censo Demográfico) e estabelecimentos agropecuários e agricultura familiar de 2017 (Censo Agropecuário), por município. Ou, à escolha, um indicador da amostra do Censo 2010 (renda, pobreza, analfabetismo, ensino médio, ensino superior, ocupação), com recorte por sexo, cor ou raça, área urbana ou rural e idade.

![Mapa exemplo: Censos por município (IBGE) em Viçosa (MG)](censo-municipios.png)

*Mapa exemplo: Viçosa (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Sociedade e economia › População |
| **Fonte** | IBGE (SIDRA) |
| **Período** | 2022 (população) e 2017 (estabelecimentos); 2010 (indicadores da amostra). |
| **Resolução ou escala** | município |
| **Unidades** | habitantes; km²; habitantes por km²; número de estabelecimentos; ha. |
| **Legenda** | Na camada Indicadores por município, os municípios que cruzam a área (até 200, mostrados só dentro dela); o layout faz um mapa coroplético. Campos: pop_2022, area_km2, dens_2022, estab_2017, estab_fam, area_agro_ha, area_fam_ha. Do Censo 2010: censo2010_ e o nome do indicador, censo2010_amostra (pessoas na conta) e censo2010_recorte (quem entrou). |
| **Cuidados de uso** | Médias municipais escondem a diferença entre a cidade e o campo; para o detalhe, os setores censitários. Os de 2010 são estimativas da amostra, com o peso de cada pessoa: um recorte estreito num município pequeno tem erro alto, e com menos de 30 pessoas na conta o município fica sem valor. A renda é em reais de julho de 2010. |
| **Licença** | uso livre com citação da fonte |
| **Citação** | IBGE, Censo Demográfico 2022 (tabela 4714) e Censo Agropecuário 2017 (tabela 6753), API de agregados; contornos da Malha Municipal 2025 (WFS do IBGE); IBGE, Censo Demográfico 2010, microdados da amostra, pelo pacote censobr (Ipea, v0.5.0). |
| **App desktop** | sim |
| **App web** | sim; os indicadores de 2010, não |

[Todas as camadas](README.md)
