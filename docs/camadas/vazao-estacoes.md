# Vazão nas estações (ANA)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A vazão e o nível dos rios medidos agora nas estações telemétricas da ANA, comparados com as estatísticas da série de cada estação.

![Mapa exemplo: Vazão nas estações (ANA) em Ponte Nova (MG)](vazao-estacoes.png)

*Mapa exemplo: Ponte Nova (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Água › Vazão e nível |
| **Fonte** | ANA |
| **Período** | agora: a leitura mais recente de ontem e de hoje, de 15 em 15 minutos; as estatísticas, das séries de cada estação até 2019 ou 2020. |
| **Resolução ou escala** | pontos (a posição de cada estação) |
| **Unidades** | m³/s (vazao_m3s, media_m3s, q95_m3s, q50_m3s, q10_m3s, cheia_10anos_m3s); cm (nivel_cm); % da média de longo termo (pct_da_media); horas no horário de Brasília (dd/mm/aaaa hh:mm). |
| **Legenda** | Círculos pela situação da vazão: muito baixa (abaixo da Q95, a vazão superada 95% do tempo), abaixo da mediana, acima da mediana, alta (acima da Q10) e cheia (acima da cheia de 10 anos de tempo de retorno, GEV); cinza, com vazão mas sem estatística da estação; vazado azul, só o nível (sem curva-chave); vazado cinza, sem leitura desde ontem. O rótulo é a vazão em m³/s, ou o nível em cm; acima de 50 m, em metros: é a cota da água de um reservatório (estação de barramento). |
| **Cuidados de uso** | Dado bruto da telemetria, sem consistência: um sensor com defeito dá valores absurdos ou parados, e a vazão vem da curva-chave, que muda com o leito. A situação compara uma leitura instantânea com estatísticas de vazões diárias. As coordenadas vêm da lista das estações que vem no plugin: uma estação nova fica de fora até a versão seguinte. Para séries consistidas, use o HidroWeb da ANA. |
| **Licença** | dados abertos da ANA; licença não declarada no serviço; cite a ANA. |
| **Citação** | ANA, rede hidrometeorológica telemétrica (HidroWeb, serviço ServiceANA, DadosHidrometeorologicos), e estatísticas de vazão das estações fluviométricas do SNIRH (estas_hidromet_piloto). |
| **App desktop** | sim |
| **App web** | ainda não testado no web: os servidores da ANA, do SNIRH e do Open-Meteo liberam a leitura pelo navegador. |

[Todas as camadas](README.md)
