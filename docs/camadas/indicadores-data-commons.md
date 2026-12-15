# Indicadores do Brasil Data Commons

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Indicadores por município de órgãos públicos reunidos pelo Brasil Data Commons (UFMG): os autos de infração ambiental do IBAMA, a conectividade da Anatel, os eleitos de 2024 (TSE), as mortes violentas do SIM e a religião e o analfabetismo do Censo 2022.

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py indicadores-data-commons`.*

| | |
|---|---|
| **Onde na aba** | Sociedade e economia |
| **Fonte** | IBAMA, Anatel, TSE, Ministério da Saúde (SIM) e Ipea, IBGE, pelo Brasil Data Commons (UFMG). |
| **Período** | IBAMA: o último ano completo e os 5 anos até ele; Anatel: o último ano publicado (2025 no índice); TSE: a eleição de 2024; SIM: o ano mais recente no Ipeadata (2022 em dezembro de 2026); Censo: 2022. |
| **Resolução ou escala** | município |
| **Unidades** | número de autos; índice de 0 a 100, % dos moradores ou da área, acessos por 100 habitantes, estações por 10 mil habitantes; partido, número de vereadores; número de óbitos, homicídios por 100 mil habitantes; % das pessoas de 10 (religião) ou 15 anos ou mais (analfabetismo). |
| **Legenda** | Na camada Indicadores por município, os municípios que cruzam a área (até 200, mostrados só dentro dela); o layout faz um mapa coroplético do tema. Campos: ibama_ano, ibama_autos, ibama_flora, ibama_fauna, ibama_pesca, ibama_graves, ibama_pj, ibama_autos_5a; anatel_ano, anatel_ibc, anatel_4g_moradores, anatel_4g_agro, anatel_banda_100, anatel_erb; eleitos_ano, eleitos_prefeito, eleitos_vereadores, eleitos_vereadoras, eleitos_bancada, eleitos_bancada_n; violencia_ano, violencia_homicidios, violencia_hom_100mil, violencia_suicidios, violencia_transito; religiao_catolicos, religiao_evangelicos, religiao_sem, religiao_outras, analfabetismo_15. |
| **Cuidados de uso** | Conta os autos lavrados no município, não as infrações cometidas nem as multas pagas: muitos são cancelados ou contestados. Só os do IBAMA; os dos órgãos estaduais e municipais não entram. Os de flora, fauna e pesca são categorias do próprio IBAMA. A contagem é do Brasil Data Commons, um projeto acadêmico, a partir dos dados abertos do IBAMA. A cobertura é a declarada pelas operadoras e calculada pela Anatel sobre setores censitários: o sinal real dentro de casa e no campo pode ser pior. O índice mudou de metodologia em 2024 (antes, de 2021 a 2023): não compare os anos. Os eleitos na data da eleição: trocas de partido, cassações e eleições suplementares depois dela não aparecem. Empates na maior bancada vêm juntos, separados por /. Por local de residência da vítima, não do fato. Num município pequeno, um ou dois casos mudam muito a taxa: compare com a média de alguns anos ou da região. O Ipeadata não grava os anos sem óbito, e o plugin põe zero no município sem o valor no ano. Os óbitos de causa mal definida não entram, e parte do Norte e do Nordeste subnotifica. A série é a do Ipeadata, que fica alguns anos atrás do SIM. As partes das religiões são do total, com quem não declarou: por isso somam um pouco menos de 100. Outras religiões juntam espíritas, umbanda, candomblé e as demais. O Brasil Data Commons é um projeto acadêmico: quando um dos servidores com que ele se federa falha, a resposta pode vir incompleta. |
| **Licença** | dados abertos de cada órgão, com citação da fonte (o TSE, CC BY). |
| **Citação** | IBAMA, Anatel, TSE, Ministério da Saúde (SIM, pelo Ipeadata) e IBGE (Censo 2022), dados abertos, pelo Brasil Data Commons (UFMG). |
| **App desktop** | sim |
| **App web** | sim |

[Todas as camadas](README.md)
