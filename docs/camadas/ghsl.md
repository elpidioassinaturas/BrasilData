# Assentamentos humanos 1975–2030 (GHSL, JRC)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os assentamentos humanos do GHSL (Comissão Europeia, JRC): a população, a área construída e o grau de urbanização de 5 em 5 anos de 1975 a 2030, e a altura das construções em 2018.

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py ghsl`.*

| | |
|---|---|
| **Onde na aba** | Sociedade e economia › População |
| **Fonte** | Comissão Europeia, Centro Comum de Investigação (JRC), pelo Registro de Dados Abertos da AWS. |
| **Período** | de 5 em 5 anos, de 1975 a 2030 (2025 e 2030 são projeções); a altura, 2018. |
| **Resolução ou escala** | 3″ (cerca de 90 m) na população, na área construída e na altura; 30″ (cerca de 1 km) no grau de urbanização; numa área grande, a pirâmide do arquivo. |
| **Unidades** | habitantes por km² (população), % da célula (área construída), metros (altura) ou classes (grau de urbanização). |
| **Legenda** | Escala contínua do amarelo-claro ao vermelho-escuro; o grau de urbanização em oito classes, nas cores do GHSL (vermelho, centro urbano; verde-claro, rural de muito baixa densidade; azul, água). |
| **Cuidados de uso** | Modelo global: a população dos censos de cada país, ajustada às estimativas da ONU, é repartida pela área construída vista pelo satélite. Para o Brasil de 2022, os setores censitários do IBGE são melhores. 2025 e 2030 são projeções. |
| **Licença** | CC BY 4.0 |
| **Citação** | European Commission, Joint Research Centre (JRC) (2023), GHS-POP, GHS-BUILT-S, GHS-BUILT-H e GHS-SMOD R2023A. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o balde da AWS libera a leitura pelo navegador (CORS); precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
