# Inundação por tempo de retorno (GloFAS, JRC)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A profundidade da água numa cheia de 10, 20, 50, 75, 100, 200 ou 500 anos de tempo de retorno, dos mapas globais de perigo de inundação dos rios do JRC (CEMS-GloFAS).

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py inundacao-glofas`.*

| | |
|---|---|
| **Onde na aba** | Água › Recursos hídricos |
| **Fonte** | Comissão Europeia, Centro Comum de Investigação (JRC), Serviço de Gestão de Emergências do Copernicus, pela cópia do Source Cooperative. |
| **Período** | versão 2.1 (2024), com as vazões de referência do modelo LISFLOOD. |
| **Resolução ou escala** | 1/1200° (cerca de 90 m); numa área grande, a pirâmide do arquivo (180 m, 360 m...). |
| **Unidades** | metros de água |
| **Legenda** | Escala contínua do azul-claro (lâmina rasa) ao azul-escuro e ao roxo (10 m ou mais). |
| **Cuidados de uso** | Modelo global: só os rios de bacia maior que uns 500 km², sem os córregos nem as obras de proteção (diques, barragens); fora da mancha da cheia, sem dado. Para o detalhe de um município, as cartas de suscetibilidade do SGB, onde existem. |
| **Licença** | CC BY 4.0 |
| **Citação** | European Commission, Joint Research Centre (JRC), Global river flood hazard maps, versão 2.1, Copernicus Emergency Management Service (CEMS-GloFAS). |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o Source Cooperative libera a leitura pelo navegador (CORS); precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
