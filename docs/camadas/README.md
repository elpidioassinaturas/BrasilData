# As camadas do BrasilData

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

A ficha de cada uma das 233 camadas que os botões da aba BrasilData trazem: o que é, a fonte, o período, a resolução, as unidades, a legenda, a licença, a citação, os cuidados de uso, se funciona no app web, e um mapa exemplo feito com o plugin (o botão Layout). Os mapas exemplo são de Viçosa (MG), ou da Zona da Mata mineira para os produtos de baixa resolução; os temas que não existem lá vêm de outro município, dito em cada ficha. Os mapas saem do `scripts/mapas_exemplo.py`.

## Território

| Camada | Onde na aba | O que é |
|---|---|---|
| [Brasil (IBGE 2025)](brasil.md) | Território › Limites | O contorno do território brasileiro. |
| [Grandes Regiões (IBGE 2025)](grandes-regioes.md) | Território › Limites | As cinco Grandes Regiões do IBGE (Norte, Nordeste, Sudeste, Sul e Centro-Oeste). |
| [Estados (IBGE 2025)](estados.md) | Território › Limites | As 27 unidades da federação. |
| [Regiões geográficas intermediárias (IBGE 2025)](regioes-intermediarias.md) | Território › Limites | As regiões geográficas intermediárias da divisão regional do IBGE de 2017, organizadas em torno de cidades que articulam as regiões imediatas. |
| [Regiões geográficas imediatas (IBGE 2025)](regioes-imediatas.md) | Território › Limites | As regiões geográficas imediatas da divisão regional do IBGE de 2017: municípios ligados a um centro urbano próximo para as necessidades do dia a dia (compras, saúde, trabalho). |
| [Mesorregiões geográficas (IBGE, divisão de 1989)](mesorregioes.md) | Território › Limites | As mesorregiões geográficas da divisão de 1989 do IBGE (Zona da Mata, Triângulo Mineiro...). |
| [Microrregiões geográficas (IBGE, divisão de 1989)](microrregioes.md) | Território › Limites | As microrregiões geográficas da divisão de 1989 do IBGE. |
| [Municípios (IBGE 2025)](municipios.md) | Território › Limites | Os limites municipais oficiais. |
| [Distritos (IBGE, Censo 2022)](distritos.md) | Território › Limites | Os distritos dos municípios, unidades administrativas internas (a sede e os distritos rurais). |
| [Subdistritos (IBGE, Censo 2022)](subdistritos.md) | Território › Limites | Os subdistritos, divisões de alguns distritos que só existem em parte dos municípios (sobretudo capitais). |
| [Bairros (IBGE, Censo 2022)](bairros.md) | Território › Limites | Os bairros com limites oficiais reconhecidos pelas prefeituras e usados pelo IBGE no Censo de 2022. |
| [Localidades (IBGE, BC250 2025)](localidades.md) | Território › Limites | O ponto de cada localidade da Base Cartográfica Contínua do IBGE: cidades (as sedes municipais), vilas (as sedes de distrito), núcleos urbanos e aglomerados rurais, com o nome e o tipo. |
| [Terras indígenas (FUNAI, via Infra S.A.)](terras-indigenas.md) | Território › Terras indígenas | As terras indígenas em todas as fases do processo de demarcação (em estudo, declarada, homologada, regularizada). |
| [Imóveis rurais (CAR)](car-imoveis.md) | Território › Cadastro fundiário | Os imóveis rurais declarados no Cadastro Ambiental Rural. |
| [Parcelas certificadas (SIGEF)](sigef-parcelas.md) | Território › Cadastro fundiário | As parcelas de imóveis rurais certificadas pelo INCRA no SIGEF. |
| [Parcelas particulares (SIGEF)](sigef-particulares.md) | Território › Cadastro fundiário | As parcelas certificadas de imóveis particulares no SIGEF. |
| [Assentamentos e lotes (SIGEF)](sigef-assentamentos.md) | Território › Cadastro fundiário | Os assentamentos da reforma agrária e os lotes certificados no SIGEF. |
| [Glebas públicas (SIGEF)](sigef-glebas.md) | Território › Cadastro fundiário | As glebas públicas federais certificadas no SIGEF. |
| [Amazônia Legal (IBGE 2024)](amazonia-legal.md) | Território › Recortes especiais | A Amazônia Legal, a região de atuação da SUDAM definida em lei (os estados do Norte, Mato Grosso e parte do Maranhão). |
| [Semiárido (IBGE 2025)](semiarido.md) | Território › Recortes especiais | O Semiárido brasileiro, na delimitação da SUDENE (chuva, índice de aridez e risco de seca). |
| [MATOPIBA (IBGE 2025)](matopiba.md) | Território › Recortes especiais | O MATOPIBA, a região de expansão agrícola no Cerrado do Maranhão, Tocantins, Piauí e Bahia, definida pela Embrapa. |
| [Área de atuação da SUDENE (IBGE 2025)](area-sudene.md) | Território › Recortes especiais | A área de atuação da SUDENE (o Nordeste e o norte de Minas Gerais e do Espírito Santo). |
| [Municípios costeiros (IBGE 2025)](municipios-costeiros.md) | Território › Recortes especiais | Os municípios da zona costeira, pelo Plano Nacional de Gerenciamento Costeiro. |
| [Recorte metropolitano (IBGE 2025)](recorte-metropolitano.md) | Território › Recortes especiais | As regiões metropolitanas, RIDEs e aglomerações urbanas instituídas por lei. |
| [Aglomerações urbanas (IBGE 2025)](aglomeracoes-urbanas.md) | Território › Recortes especiais | As aglomerações urbanas instituídas por lei estadual. |
| [Concentrações urbanas (IBGE 2025)](concentracoes-urbanas.md) | Território › Recortes especiais | As concentrações urbanas do IBGE: os arranjos populacionais e os municípios isolados com mais de 100 mil habitantes. |
| [Arranjos populacionais (IBGE 2025)](arranjos-populacionais.md) | Território › Recortes especiais | Os arranjos populacionais do IBGE: municípios integrados pelo deslocamento para trabalho e estudo e pela contiguidade urbana. |
| [Hierarquia urbana das cidades (IBGE 2025)](hierarquia-urbana.md) | Território › Recortes especiais | A hierarquia urbana das cidades do estudo REGIC (Regiões de Influência das Cidades) do IBGE: metrópole, capital regional, centro sub-regional, centro de zona e centro local. |
| [Zonas ecológico-econômicas (ZEE-MG)](mg-zee-zonas.md) | Território › Zoneamento ecológico-econômico | As zonas ecológico-econômicas de Minas Gerais: o cruzamento da potencialidade social com a vulnerabilidade natural, síntese do ZEE-MG. |
| [Zoneamento ecológico-econômico do DF (subzonas)](zee-df.md) | Território › Zoneamento ecológico-econômico | As subzonas do Zoneamento Ecológico-Econômico do Distrito Federal (ZEE-DF): as 7 subzonas da Zona de Diversificação Produtiva e Serviços Ecossistêmicos (SZSE) e as 7 da Zona de Dinamização Produtiva com Equidade (SZDPE). |
| [Zoneamento ecológico-econômico do Paraná](zee-pr.md) | Território › Zoneamento ecológico-econômico | As 12 zonas do Zoneamento Ecológico-Econômico do Paraná (ZEE-PR), na etapa de prognóstico, do Instituto Água e Terra (IAT). |
| [Zoneamento ecológico-econômico do Litoral do Paraná](zee-pr-litoral.md) | Território › Zoneamento ecológico-econômico | As zonas do Zoneamento Ecológico-Econômico do Litoral do Paraná (prognóstico): urbana, de desenvolvimento, de expansão de unidades de conservação e protegidas por lei. |
| [Zoneamento ecológico-econômico costeiro de Sergipe (marítimo)](zee-se-maritimo.md) | Território › Zoneamento ecológico-econômico | As zonas marítimas do Zoneamento Ecológico-Econômico Costeiro de Sergipe (ZEEC-SE): proteção dos recifes de corais, para pesca e de recursos marítimos, uso sustentável e especial. |
| [Zoneamento socioeconômico-ecológico de Rondônia](zee-ro.md) | Território › Zoneamento ecológico-econômico | As subzonas do Zoneamento Socioeconômico-Ecológico de Rondônia (ZSEE-RO), 2ª aproximação: zona 1 (uso e ocupação), zona 2 (uso especial) e zona 3 (áreas institucionais: unidades de conservação e terras indígenas). |
| [ZEE do estado da área](zee-estado.md) | Território › Zoneamento ecológico-econômico | As zonas do Zoneamento Ecológico-Econômico do estado (ou dos estados) da área, pela fonte aberta de cada um: DF, PR (estadual e litoral), SE (o costeiro, só as zonas marítimas), MG e RO. Nos outros estados, o aviso diz o que existe e por que não vem. |

## Sociedade e economia

| Camada | Onde na aba | O que é |
|---|---|---|
| [Áreas de ponderação (IBGE, Censo 2022)](areas-ponderacao.md) | Sociedade e economia › População | As áreas de ponderação do Censo 2022: agrupamentos de setores usados para expandir a amostra do questionário ampliado. |
| [Área urbana para fins censitários (IBGE, Censo 2022)](area-urbana.md) | Sociedade e economia › População | A área urbana de cada município para fins censitários (a soma dos setores urbanos). |
| [Área rural para fins censitários (IBGE, Censo 2022)](area-rural.md) | Sociedade e economia › População | A área rural de cada município para fins censitários (a soma dos setores rurais). |
| [Favelas e comunidades urbanas (IBGE, Censo 2022)](favelas.md) | Sociedade e economia › População | As favelas e comunidades urbanas do Censo 2022 (antes chamadas aglomerados subnormais). |
| [Setores censitários (IBGE)](censo-setores.md) | Sociedade e economia › População | Os setores censitários de 2022 com pessoas e domicílios: a menor unidade do Censo Demográfico. |
| [Censos por município (IBGE)](censo-municipios.md) | Sociedade e economia › População | População, área e densidade de 2022 (Censo Demográfico) e estabelecimentos agropecuários e agricultura familiar de 2017 (Censo Agropecuário), por município. |
| [Assentamentos humanos 1975–2030 (GHSL, JRC)](ghsl.md) | Sociedade e economia › População | Os assentamentos humanos do GHSL (Comissão Europeia, JRC): a população, a área construída e o grau de urbanização de 5 em 5 anos de 1975 a 2030, e a altura das construções em 2018. |
| [Silos, frigoríficos e usinas (WRI)](agroindustria.md) | Sociedade e economia › Agricultura | Onde a produção agropecuária é armazenada, abatida e processada: os silos e armazéns de grãos da CONAB, os frigoríficos e laticínios de inspeção federal (SIF) ou estadual e municipal (SISBI) e as usinas de açúcar e etanol, do levantamento Soft Commodity Infrastructure do WRI. |
| [Censo Agropecuário 2017 (IBGE)](censo-agro.md) | Sociedade e economia › Agricultura | O Censo Agropecuário 2017 por município: estabelecimentos, agricultura familiar, utilização das terras, rebanho, pessoal, máquinas, irrigação, agrotóxicos, energia, assistência técnica e valor da produção. |
| [Agroecologia (Censo Agropecuário 2017)](censo-agroecologia.md) | Sociedade e economia › Agricultura | Práticas agroecológicas do Censo Agropecuário 2017 por município: produção orgânica, associativismo, práticas de conservação, plantio direto, adubação, uso de agrotóxicos e sistemas agroflorestais. |
| [Pix (Banco Central)](indicadores-pix.md) | Sociedade e economia › Economia | O Pix do último mês completo por município: valor pago e recebido, transações e pessoas físicas pagadoras. |
| [Crédito rural de custeio (Banco Central)](indicadores-credito.md) | Sociedade e economia › Agricultura | O crédito rural de custeio do último ano completo por município, do SICOR: total, Pronaf, agrícola, pecuário e área financiada. |
| [Eleitorado e comparecimento (TSE)](indicadores-tse.md) | Sociedade e economia › Eleições | O eleitorado, o comparecimento e a abstenção no 1º turno de 2026 e de 2024 por município. |
| [Emprego formal (Novo CAGED)](indicadores-caged.md) | Sociedade e economia › Economia | O emprego formal do Novo CAGED por município: admissões, desligamentos e saldo nos últimos 12 meses e o saldo do último mês. |
| [Indicadores de saúde (DATASUS)](indicadores-saude.md) | Sociedade e economia › Saúde | Indicadores de saúde por município, do DATASUS: nascidos vivos e as condições do nascimento (SINASC), óbitos e as causas (SIM), mortalidade infantil e leitos (CNES), por local de residência. |
| [Todos os indicadores](indicadores-todos.md) | Sociedade e economia | Todos os indicadores por município de uma vez: censos, Censo Agropecuário, agroecologia, Pix, crédito rural, eleições e emprego formal. |
| [Estabelecimentos de saúde (CNES, DATASUS)](saude-estabelecimentos.md) | Sociedade e economia › Saúde | Os estabelecimentos de saúde ativos do CNES: hospitais, unidades básicas, clínicas, laboratórios... |
| [Luzes noturnas (1992–2024)](luzes-noturnas.md) | Sociedade e economia › Economia | As luzes da Terra à noite vistas por satélite, num ano, com os sensores DMSP e VIIRS na mesma escala (série PCNL). |
| [Mudança das luzes noturnas](luzes-mudanca.md) | Sociedade e economia › Economia | A diferença das luzes noturnas entre dois anos (o último menos o primeiro), da série PCNL. |
| [Pastagem (MapBiomas)](mapbiomas-pastagem.md) | Sociedade e economia › Agricultura | As pastagens do MapBiomas: o vigor, a idade, a biomassa e as transições do vigor num período. |
| [Agricultura (MapBiomas)](mapbiomas-agricultura.md) | Sociedade e economia › Agricultura | A agricultura do MapBiomas: as lavouras do uso agrícola, a segunda safra e os ciclos de cultivo no ano. |

## Meio físico

| Camada | Onde na aba | O que é |
|---|---|---|
| [Geologia (BDiA 1:250.000)](geologia.md) | Meio físico › Geologia e recursos minerais | As unidades geológicas (litoestratigráficas): as rochas que afloram, com a idade e a província estrutural. |
| [Geomorfologia (BDiA 1:250.000)](geomorfologia.md) | Meio físico › Relevo | As unidades geomorfológicas: domínios, regiões e unidades do relevo, com a forma, a densidade de drenagem e o aprofundamento das incisões. |
| [Solos (BDiA 1:250.000)](solos.md) | Meio físico › Solos | O mapa de solos do Brasil: as unidades de mapeamento com a classe do Sistema Brasileiro de Classificação de Solos (SiBCS) até o 4º nível, a textura, o relevo e as inclusões. |
| [Mapa de solos de Minas Gerais (UFV, Cetec, UFLA e Feam, 2010)](mg-solos.md) | Meio físico › Solos | O mapa de solos de Minas Gerais: as unidades de mapeamento com a classe de solo dominante, do levantamento da UFV, do Cetec, da UFLA e da Feam. |
| [Aptidão agrícola das terras de MG (Embrapa, 1:500.000)](mg-aptidao.md) | Meio físico › Solos | A aptidão agrícola das terras de Minas Gerais: para que uso cada terra serve (lavoura, pastagem plantada, silvicultura, pastagem natural ou preservação), em três níveis de manejo. |
| [Capacidade de infiltração dos solos de MG (SGB/CPRM)](mg-infiltracao.md) | Meio físico › Solos | A capacidade de infiltração da água nos solos de Minas Gerais, do Mapa Hidrogeológico do Serviço Geológico do Brasil. |
| [Capacidade de água disponível nos solos de MG (ANA e UFPR)](mg-agua-disponivel.md) | Meio físico › Solos | A capacidade de água disponível (CAD ou AWC) dos solos de Minas Gerais: quanta água o solo guarda para as plantas. |
| [Vulnerabilidade do solo à erosão (ZEE-MG)](mg-zee-erosao.md) | Meio físico › Solos | A vulnerabilidade do solo à erosão do Zoneamento Ecológico-Econômico de Minas Gerais: o risco potencial de erosão combinado com a intensidade das chuvas e a exposição do solo. |
| [Risco à erosão (ZEE-MG)](mg-zee-risco-erosao.md) | Meio físico › Solos | O risco potencial de erosão do ZEE-MG: a erodibilidade dos solos combinada com a declividade, sem contar a cobertura do solo. |
| [Processos minerários ativos (ANM)](anm-processos.md) | Meio físico › Geologia e recursos minerais | Os processos minerários ativos do SIGMINE: as áreas requeridas ou tituladas para pesquisa, lavra e licenciamento. |
| [Áreas de bloqueio (ANM)](anm-bloqueios.md) | Meio físico › Geologia e recursos minerais | As áreas de bloqueio da ANM, onde novos requerimentos minerários são restringidos (reservatórios, unidades de conservação...). |
| [Reservas garimpeiras (ANM)](anm-reservas.md) | Meio físico › Geologia e recursos minerais | As reservas garimpeiras da ANM. |
| [Barragens de mineração (ANM, SIGBM)](anm-barragens.md) | Meio físico › Geologia e recursos minerais | As barragens de mineração cadastradas no SIGBM, com a categoria de risco e o dano potencial associado. |
| [Barragens de rejeitos e resíduos de MG (Feam, ano base 2024)](mg-barragens.md) | Meio físico › Geologia e recursos minerais | As barragens de rejeitos e resíduos industriais e de mineração enquadradas na Política Estadual de Segurança de Barragens de Minas Gerais. |
| [Área minerada por ano (MapBiomas, 1985–2024)](mapbiomas-mineracao.md) | Meio físico › Geologia e recursos minerais | A área minerada mapeada pelo MapBiomas em imagens Landsat, com o ano em que a mineração apareceu. |
| [Elevação (Copernicus GLO-30)](elevacao.md) | Meio físico › Relevo | O modelo digital de superfície Copernicus GLO-30: a altitude do terreno com a vegetação e as construções. |
| [Altura acima da drenagem (HAND, ASF)](hand.md) | Meio físico › Relevo | A altura acima da drenagem mais próxima (HAND): o desnível de cada célula até o fundo do canal para onde ela drena, calculado pela ASF sobre o Copernicus GLO-30. |
| [Elevação a 15 m (Google GEM-15)](gem15.md) | Meio físico › Relevo | Os modelos de elevação do Google a 15 m (GEM-15, experimental): o terreno nu (DTM), a superfície (DSM) ou a altura acima do terreno. |
| [Propriedades do solo a 30 m (OpenLandMap)](olm-solo.md) | Meio físico › Solos | Uma propriedade do solo a 30 m do OpenLandMap-soildb (OpenGeoHub): carbono orgânico, densidade de carbono, pH em água, densidade do solo, argila, areia ou silte, de 0 a 30, de 30 a 60 ou de 60 a 100 cm, prevista por aprendizado de máquina espaço-temporal sobre cerca de 400 mil amostras de solo do mundo inteiro. |
| [Propriedades do solo a 250 m (SoilGrids)](soilgrids-solo.md) | Meio físico › Solos | Uma propriedade do solo a 250 m do SoilGrids 2.0 (ISRIC – World Soil Information): argila, areia, silte, carbono orgânico, densidade e estoque de carbono, pH em água, CTC a pH 7, nitrogênio, densidade do solo, fragmentos grossos e água retida a 10, 33 e 1500 kPa, em seis camadas de 0 a 200 cm, prevista por florestas aleatórias de quantis sobre os perfis do WoSIS, com a média, a mediana, os quantis de 5 e 95% e a incerteza. |
| [Relevo e derivadas (GEDTM30)](gedtm-relevo.md) | Meio físico › Relevo | O terreno global a 30 m do GEDTM30 (OpenGeoHub), feito por aprendizado de máquina com os pontos de laser do ICESat-2 e do GEDI, e as variáveis derivadas dele: elevação, declividade, índice topográfico de umidade, diferença da elevação média, rugosidade, curvaturas, índice de forma, aberturas, sombreamento, geomorfons e fator LS, algumas também nas escalas de 480 e 960 m. |
| [Terreno da América do Sul a 30 m (ANADEM)](anadem.md) | Meio físico › Relevo | O modelo digital do terreno da América do Sul a 30 m (ANADEM), da ANA e do IPH/UFRGS: o Copernicus GLO-30 sem o viés da vegetação, removido por aprendizado de máquina calibrado para o continente. |
| [Pontos de solo: análises de laboratório (SoilData)](solo-pontos.md) | Meio físico › Solos | As camadas de solo descritas e analisadas nos levantamentos e pesquisas publicados no SoilData, o Repositório Brasileiro de Dados do Solo: argila, areia, silte, carbono orgânico, CTC, pH e densidade do solo de cada camada, e a classe do solo de cada perfil, juntados no Brazilian Soil Dataset 2024. |
| [Pontos de treino do MapBiomas Solo](mapbiomas-solo-pontos.md) | Meio físico › Solos | As amostras de solo com que o MapBiomas treinou os mapas da Coleção 3 (beta) do MapBiomas Solo, publicadas no SoilData: o estoque de carbono orgânico de 0 a 30 cm de cada coleta, de 1985 a 2024, e a argila, a areia, o silte e a fração grossa das camadas até 100 cm. |
| [Ocorrências e recursos minerais (SGB)](sgb-recursos-minerais.md) | Meio físico › Geologia e recursos minerais | As ocorrências, depósitos, garimpos e minas de recursos minerais cadastrados pelo Serviço Geológico do Brasil (base GEOSGB/Recursos Minerais). |
| [Afloramentos descritos em campo (SGB)](sgb-afloramentos.md) | Meio físico › Geologia e recursos minerais | Os afloramentos de rocha descritos pelos geólogos do SGB nos trabalhos de campo, com as rochas e a descrição. |
| [Análises geocronológicas (SGB)](sgb-geocronologia.md) | Meio físico › Geologia e recursos minerais | As amostras de rocha com idade medida em laboratório (U-Pb, Sm-Nd, Rb-Sr, Ar-Ar...), da base de geocronologia do SGB. |
| [Lâminas petrográficas (SGB)](sgb-petrografia.md) | Meio físico › Geologia e recursos minerais | As lâminas petrográficas descritas pelo SGB: a rocha, o protolito e os minerais identificados ao microscópio. |
| [Ocorrências fossilíferas (SGB)](sgb-fosseis.md) | Meio físico › Geologia e recursos minerais | As ocorrências fossilíferas cadastradas pelo SGB, com o táxon, a unidade litoestratigráfica e o ambiente de deposição. |
| [Bacias sedimentares (SGB)](sgb-bacias.md) | Meio físico › Geologia e recursos minerais | Os contornos das bacias sedimentares brasileiras, terrestres e marítimas, do SGB. |
| [Geodiversidade do Brasil, 1:1.000.000 (SGB)](sgb-geodiversidade.md) | Meio físico › Geologia e recursos minerais | As unidades geológico-ambientais do Mapa de Geodiversidade do Brasil: a geologia lida pelo comportamento do terreno (relevo, intemperismo, porosidade, aquífero). |
| [Setores de risco geológico (SGB)](sgb-risco.md) | Meio físico › Riscos geológicos | Os setores de risco geológico alto e muito alto (deslizamento, queda de blocos, inundação, erosão...) mapeados pelo SGB nos municípios, com o número de moradias e de pessoas expostas. |
| [Suscetibilidade a inundação (SGB)](sgb-suscet-inundacao.md) | Meio físico › Riscos geológicos | As áreas suscetíveis a inundação das Cartas de Suscetibilidade a Movimentos Gravitacionais de Massa e Inundações do SGB, por município. |
| [Suscetibilidade a movimento de massa (SGB)](sgb-suscet-movimento.md) | Meio físico › Riscos geológicos | As áreas suscetíveis a movimentos gravitacionais de massa (deslizamentos) das Cartas de Suscetibilidade do SGB, por município. |
| [Bacias suscetíveis a enxurrada (SGB)](sgb-suscet-enxurrada.md) | Meio físico › Riscos geológicos | As bacias de drenagem suscetíveis a enxurrada das Cartas de Suscetibilidade do SGB. |
| [Bacias suscetíveis a corrida de massa (SGB)](sgb-suscet-corrida.md) | Meio físico › Riscos geológicos | As bacias de drenagem suscetíveis a corridas de massa (fluxos de detritos) das Cartas de Suscetibilidade do SGB. |
| [Geologia do SGB](geologia-sgb.md) | Meio físico › Geologia e recursos minerais | As unidades geológicas (litoestratigráficas) do Serviço Geológico do Brasil: as rochas que afloram, agrupadas em unidades com sigla, nome, hierarquia (grupo, formação, suíte, complexo...), litotipos e idade. |
| [Estações gravimétricas (SGB)](sgb-gravimetria.md) | Meio físico › Geofísica | As estações de gravimetria terrestre dos levantamentos do SGB e de parceiros: a gravidade medida e as anomalias ar-livre e Bouguer em cada ponto. |
| [Estações magnetotelúricas (SGB)](sgb-magnetotelurico.md) | Meio físico › Geofísica | As estações de sondagem magnetotelúrica (MT) do SGB e de parceiros, que medem a resistividade elétrica da crosta em profundidade. |
| [Levantamentos hiperespectrais (SGB)](sgb-hiperespectral.md) | Meio físico › Geofísica | As áreas dos levantamentos hiperespectrais aerotransportados do SGB, feitos para mapear minerais pela assinatura espectral. |
| [Cartas de anomalias 1:100.000 (SGB)](sgb-cartas-anomalia.md) | Meio físico › Geofísica | O índice das Cartas de Anomalias aerogeofísicas 1:100.000 do SGB, com o link do mapa em PDF e dos dados de cada folha. |
| [Levantamentos aerogeofísicos (SGB)](sgb-aerolevantamentos.md) | Meio físico › Geofísica | As áreas dos levantamentos aerogeofísicos do Brasil cadastrados pelo SGB (magnetometria, gamaespectrometria, gravimetria, eletromagnetometria), com onde obter os dados de cada um. |
| [Sismos (SGB, 1720 a 2013)](sgb-sismos.md) | Meio físico › Riscos geológicos | Os sismos do catálogo do SGB: data, magnitude, profundidade, intensidade e localidade de cada evento sentido ou registrado no Brasil. |
| [Mapas de gama e magnetometria do Brasil (SGB)](sgb-gama-magneto.md) | Meio físico › Geofísica | Os mapas do Brasil 1:1.000.000 do SGB, só para ver: o ternário de gamaespectrometria (potássio, tório e urânio em vermelho, verde e azul) ou a amplitude do sinal analítico magnético. |
| [Solo (MapBiomas)](mapbiomas-solo.md) | Meio físico › Solos | Os mapas do MapBiomas Solo (Coleção 3, beta): o estoque de carbono orgânico de 0 a 30 cm, ano a ano, a argila, a areia e o silte até 1 m, as classes texturais e a pedregosidade. |

## Tempo e clima

| Camada | Onde na aba | O que é |
|---|---|---|
| [Seca: umidade do solo e água subterrânea (GRACE, NASA)](grace-seca.md) | Tempo e clima › Clima | Os indicadores semanais de seca do GRACE (NASA): o percentil da umidade do primeiro metro do solo, da água subterrânea ou da umidade da superfície, de um modelo que assimila as medidas de gravidade dos satélites GRACE e GRACE-FO. |
| [Seca: umidade do solo, vegetação e SPI (Copernicus GDO)](gdo-seca.md) | Tempo e clima › Clima | Mapas de seca do Global Drought Observatory do Copernicus: a anomalia da umidade do solo (modelo LISFLOOD), a anomalia da vegetação (fAPAR do VIIRS) e o SPI de 1, 3, 6 e 12 meses do CHIRPS. |
| [Chuva do ERA5 (reanálise, desde 1940)](era5-chuva.md) | Tempo e clima › Clima passado (ERA5) | A chuva de um período passado na reanálise ERA5 do ECMWF: o total do período ou a média por ano. |
| [Temperatura do ERA5 (reanálise, desde 1940)](era5-temperatura.md) | Tempo e clima › Clima passado (ERA5) | A temperatura do ar a 2 m num período passado na reanálise ERA5 do ECMWF: a média da máxima do dia, da mínima ou da média, ajustada à altitude de cada ponto. |
| [Umidade do solo do ERA5 (reanálise, desde 1940)](era5-umidade.md) | Tempo e clima › Clima passado (ERA5) | A umidade da camada de cima do solo (0 a 7 cm) num período passado na reanálise ERA5 do ECMWF: a média dos dias. |
| [Chuva por satélite (GSMaP, JAXA)](jaxa-chuva.md) | Tempo e clima › Satélites do JAXA | A chuva estimada por satélite do GSMaP, ajustada com pluviômetros, em mm por dia, resumida nos meses do período. |
| [Umidade do solo (AMSR2, JAXA)](jaxa-umidade.md) | Tempo e clima › Satélites do JAXA | A umidade da camada de cima do solo, do radiômetro de micro-ondas AMSR2 (GCOM-W), resumida nos meses do período. |
| [Temperatura da superfície (GCOM-C, JAXA)](jaxa-temperatura.md) | Tempo e clima › Satélites do JAXA | A temperatura da superfície da terra, do sensor SGLI (GCOM-C), de dia ou à noite, resumida nos meses do período. |
| [Evapotranspiração (GCOM-C, JAXA)](jaxa-evapotranspiracao.md) | Tempo e clima › Satélites do JAXA | A evapotranspiração (a água que o solo e as plantas devolvem ao ar), do JASMES com o sensor SGLI (GCOM-C), resumida nos meses do período. |
| [Índice de seca SPI (GSMaP, JAXA)](jaxa-seca.md) | Tempo e clima › Satélites do JAXA | O índice de precipitação padronizado (SPI) do GSMaP: quanto a chuva do mês fugiu da normal, em desvios-padrão, resumido nos meses do período. |
| [Previsão do BAM (CPTEC/INPE)](bam-previsao.md) | Tempo e clima › Previsão | A chuva somada ou a temperatura média prevista nos próximos dias pelo BAM, o modelo global de previsão do tempo do CPTEC/INPE. |
| [Chuva prevista (Open-Meteo)](chuva-prevista.md) | Tempo e clima › Previsão | A chuva prevista somada nos próximos dias por um modelo global de previsão do tempo (ECMWF IFS, ECMWF AIFS, GFS, ICON ou o melhor do Open-Meteo para o lugar). |
| [Chuva do ensemble: chance e faixa provável (Open-Meteo)](chuva-ensemble.md) | Tempo e clima › Previsão | A chuva dos próximos dias nos membros de um ensemble de previsão (ECMWF ENS, ECMWF AIFS-ENS ou GEFS): a chance de passar de um limiar, a média dos membros ou os cenários seco (P10) e chuvoso (P90). |
| [Temperatura prevista (Open-Meteo)](temperatura-prevista.md) | Tempo e clima › Previsão | A temperatura do ar a 2 m prevista para os próximos dias por um modelo global: a média da máxima do dia, da mínima ou da média, nos dias pedidos. |
| [Chuva do mês (CHIRPS v3)](chirps-mes.md) | Tempo e clima › Chuva observada | A chuva total de um mês, estimada por satélite (infravermelho) e corrigida com estações, do CHIRPS v3.0. |
| [Radiação solar (NASA POWER)](sol-radiacao.md) | Tempo e clima › Clima | A irradiação solar global horizontal na superfície, com todos os céus (nuvens incluídas). |
| [Vento a 50 m (NASA POWER)](vento-50m.md) | Tempo e clima › Clima | A velocidade média do vento a 50 m de altura, da reanálise MERRA-2. |
| [Umidade do solo nas raízes (NASA POWER)](power-umidade.md) | Tempo e clima › Clima | A umidade do solo na zona das raízes (o primeiro metro), da reanálise MERRA-2, e a anomalia dela. |
| [Evapotranspiração (NASA POWER)](power-evapotranspiracao.md) | Tempo e clima › Clima | A evapotranspiração da terra (a água que o solo e as plantas devolvem ao ar), da reanálise MERRA-2, e a anomalia dela. |
| [Evapotranspiração do ano (MODIS, 500 m)](modis-evapotranspiracao.md) | Tempo e clima › Clima | A evapotranspiração real de um ano (a água que o solo e as plantas devolvem ao ar), do MODIS (NASA, MOD16A3GF, com as falhas preenchidas). |
| [Chuva nas estações (CEMADEN)](cemaden-chuva.md) | Tempo e clima › Chuva observada | A chuva medida nas estações automáticas do CEMADEN: os acumulados das últimas horas em cada pluviômetro e nas estações hidrológicas, geotécnicas e agrometeorológicas. |
| [Chuva agora (PARDIG)](pardig-agora.md) | Tempo e clima › Chuva observada | A taxa de chuva de um instante, estimada por inteligência artificial a partir de satélites geoestacionários e de micro-ondas, treinada nas medidas do radar do satélite GPM (PARDIG, do Google DeepMind e do Google Research). |
| [Alertas vigentes (CEMADEN)](cemaden-alertas.md) | Tempo e clima › Desastres | Os alertas de risco geo-hidrológico vigentes que o CEMADEN emite para a Defesa Civil: risco hidrológico (enxurradas, inundações) e movimentos de massa (deslizamentos), por município. |
| [Metano no ar (Sentinel-5P)](metano-tropomi.md) | Tempo e clima › Atmosfera | A coluna média de metano no ar (XCH4) medida pelo Sentinel-5P/TROPOMI, em média do ano ou do mês, numa grade de 0,1° calculada pelo BrasilData das órbitas do satélite. |
| [Emissões de gases por município (SEEG)](indicadores-seeg.md) | Tempo e clima › Atmosfera | As emissões de gases de efeito estufa por município, do SEEG (Observatório do Clima): metano total e por setor, CO2 emitido e líquido, N2O e CO2 equivalente líquido. |
| [Risco climático (MapBiomas)](mapbiomas-risco.md) | Tempo e clima › Desastres | O risco climático do MapBiomas: as áreas urbanizadas suscetíveis a deslizamentos e a inundações, e o Índice de Segurança Hídrica. |
| [Atmosfera (MapBiomas)](mapbiomas-atmosfera.md) | Tempo e clima › Atmosfera | O clima do MapBiomas Atmosfera: chuva, dias sem chuva, temperaturas, anomalias, tendências, déficit de pressão de vapor e material particulado, no ano ou num mês. |

## Água

| Camada | Onde na aba | O que é |
|---|---|---|
| [Drenagem (BC250 2025)](drenagem.md) | Água › Hidrografia | Os rios e córregos da Base Cartográfica Contínua do IBGE, com a ordem de Strahler e a drenagem a montante de cada trecho, calculadas pelo BrasilData na rede do país inteiro. |
| [Massas d'água (BC250 2025)](massas-dagua.md) | Água › Hidrografia | Lagos, lagoas, represas e trechos largos de rio da Base Cartográfica Contínua do IBGE. |
| [Ottobacias (BHO 2017 1:50.000, ANA)](ana-ottobacias.md) | Água › Bacias | As ottobacias da Base Hidrográfica Ottocodificada: cada bacia de contribuição de um trecho de rio, com o código de Otto Pfafstetter, que diz quem drena para quem. |
| [Trechos de drenagem (BHO 2017, ANA)](ana-bho.md) | Água › Hidrografia | Os trechos de drenagem da Base Hidrográfica Ottocodificada da ANA, com a área a montante e a ordem de Strahler. |
| [Unidades de planejamento hídrico (UPH, ANA)](ana-uph.md) | Água › Bacias | As Unidades de Planejamento Hídrico da ANA, recortes de bacias usados nos planos e balanços hídricos. |
| [Circunscrições hidrográficas de MG (IGAM)](mg-chs.md) | Água › Bacias | As circunscrições hidrográficas (CHs) de Minas Gerais: as unidades de planejamento e gestão dos recursos hídricos do estado, cada uma com o seu comitê de bacia. |
| [Macrorregiões hidrográficas (DHN 2021, IBGE)](ibge-dhn-macro.md) | Água › Bacias | As macrorregiões hidrográficas da Divisão Hidrográfica Nacional do IBGE (o primeiro nível, como Atlântico Sudeste). |
| [Mesorregiões hidrográficas (DHN 2021, IBGE)](ibge-dhn-meso.md) | Água › Bacias | As mesorregiões hidrográficas da Divisão Hidrográfica Nacional do IBGE (o segundo nível). |
| [Microrregiões hidrográficas (DHN 2021, IBGE)](ibge-dhn-micro.md) | Água › Bacias | As microrregiões hidrográficas da Divisão Hidrográfica Nacional do IBGE (o terceiro nível, próximo às bacias de rios principais). |
| [Disponibilidade hídrica superficial (ANA)](ana-disponibilidade.md) | Água › Recursos hídricos | A disponibilidade hídrica superficial por trecho de rio: a vazão de referência que a ANA considera disponível. |
| [Balanço hídrico quantitativo por curso d'água (ANA)](ana-balanco.md) | Água › Recursos hídricos | O balanço hídrico quantitativo por curso d'água: a demanda de água em relação à disponibilidade, que indica onde há criticidade. |
| [Estações da Rede Hidrometeorológica Nacional (ANA)](ana-estacoes.md) | Água › Recursos hídricos | As estações da Rede Hidrometeorológica Nacional: pluviométricas, fluviométricas, de qualidade da água e de sedimentos. |
| [Captações superficiais (ANA)](ana-captacoes.md) | Água › Recursos hídricos | As captações de água superficial para abastecimento público cadastradas pela ANA. |
| [Outorgas de uso de recursos hídricos de MG (IGAM)](mg-outorgas.md) | Água › Recursos hídricos | As outorgas de direito de uso de recursos hídricos concedidas pelo IGAM em Minas Gerais: captações, poços, barramentos e outros usos. |
| [Usos insignificantes de recursos hídricos de MG (IGAM)](mg-uso-insignificante.md) | Água › Recursos hídricos | Os cadastros de uso insignificante de recursos hídricos de Minas Gerais: os usos pequenos que dispensam outorga, mas precisam ser cadastrados no IGAM. |
| [Pivôs centrais mapeados (ANA)](ana-pivos.md) | Água › Recursos hídricos | Os pivôs centrais de irrigação mapeados pela ANA e pela Embrapa em imagens de satélite. |
| [Municípios atingidos por seca em 2015 (ANA)](ana-seca-2015.md) | Água › Recursos hídricos | Os municípios em que a ANA registrou eventos de seca em 2015 (decretos e reconhecimentos). |
| [Estresse hídrico de referência (Aqueduct 4.0, WRI)](aqueduct-estresse.md) | Água › Recursos hídricos | O estresse hídrico de referência do Aqueduct 4.0 (WRI): a retirada de água sobre a oferta renovável, por sub-bacia. |
| [Hidrografia em alta resolução (FBDS)](fbds-hidrografia.md) | Água › Hidrografia | A hidrografia em alta resolução do Mapeamento em Alta Resolução dos Biomas Brasileiros da FBDS: os rios de margem simples e de margem dupla, as massas d'água, as nascentes e as áreas de preservação permanente (APP) ripárias, com o uso do solo dentro delas, por município. |
| [Água superficial 1984–2020 (JRC)](agua-superficial.md) | Água › Recursos hídricos | Onde houve água em 37 anos de imagens do Landsat, a 30 m (Global Surface Water do JRC): a ocorrência, a recorrência, os meses com água em 2020, a mudança da ocorrência entre 1984–1999 e 2000–2020 ou as transições entre água permanente, sazonal, nova e perdida. |
| [Inundação por tempo de retorno (GloFAS, JRC)](inundacao-glofas.md) | Água › Recursos hídricos | A profundidade da água numa cheia de 10, 20, 50, 75, 100, 200 ou 500 anos de tempo de retorno, dos mapas globais de perigo de inundação dos rios do JRC (CEMS-GloFAS). |
| [Sistemas de irrigação (MapBiomas)](mapbiomas-irrigacao.md) | Água › Recursos hídricos | Os sistemas de irrigação mapeados pelo MapBiomas: pivô central, inundação (arroz) e outros sistemas. |
| [Área equipada para irrigação (GMIA v5, FAO)](irrigacao-gmia.md) | Água › Recursos hídricos | A porcentagem de cada célula equipada para irrigação, do Global Map of Irrigation Areas versão 5 (FAO e Universidade de Bonn). |
| [Poços do SIAGAS (SGB)](sgb-siagas.md) | Água › Recursos hídricos | Os poços tubulares, cacimbas e fontes do SIAGAS, o Sistema de Informações de Águas Subterrâneas do SGB, com a profundidade, os níveis, a vazão e a qualidade da água. |
| [Água (MapBiomas)](mapbiomas-agua.md) | Água › Recursos hídricos | A superfície de água do MapBiomas Água: a água no ano, os tipos de corpos d'água, os meses com água, a tendência e, num período, a frequência, a permanência e os anos desde a última água. |

## Vegetação e meio ambiente

| Camada | Onde na aba | O que é |
|---|---|---|
| [Vegetação (BDiA 1:250.000)](vegetacao.md) | Vegetação e meio ambiente › Vegetação | A vegetação: as regiões fitoecológicas (Floresta Estacional Semidecidual, Savana...) e as áreas de uso antrópico. |
| [Unidades de conservação (CNUC)](ucs.md) | Vegetação e meio ambiente › Áreas protegidas | As unidades de conservação federais, estaduais e municipais do Cadastro Nacional de Unidades de Conservação (CNUC), do MMA. |
| [Unidades de conservação estaduais de MG (IEF)](mg-ucs-estaduais.md) | Vegetação e meio ambiente › Áreas protegidas | As unidades de conservação estaduais de Minas Gerais, sob a gestão do Instituto Estadual de Florestas (IEF). |
| [Unidades de conservação municipais de MG (IEF)](mg-ucs-municipais.md) | Vegetação e meio ambiente › Áreas protegidas | As unidades de conservação municipais de Minas Gerais registradas pelo IEF. |
| [Unidades de conservação federais (CNUC)](ucs-federais.md) | Vegetação e meio ambiente › Áreas protegidas | As unidades de conservação federais, geridas pelo ICMBio, do Cadastro Nacional de Unidades de Conservação (CNUC). |
| [Desmatamento anual (PRODES Cerrado)](prodes-cerrado.md) | Vegetação e meio ambiente › Desmatamento | O desmatamento anual do bioma Cerrado mapeado pelo INPE (PRODES): os polígonos de vegetação nativa suprimida a cada ano. |
| [Desmatamento anual (PRODES Caatinga)](prodes-caatinga.md) | Vegetação e meio ambiente › Desmatamento | O desmatamento anual do bioma Caatinga mapeado pelo INPE (PRODES): os polígonos de vegetação nativa suprimida a cada ano. |
| [Desmatamento anual (PRODES Amazônia Legal)](prodes-amazonia.md) | Vegetação e meio ambiente › Desmatamento | O desmatamento anual do bioma Amazônia (na Amazônia Legal) mapeado pelo INPE (PRODES): os polígonos de vegetação nativa suprimida a cada ano. |
| [Desmatamento anual (PRODES Mata Atlântica)](prodes-mata-atlantica.md) | Vegetação e meio ambiente › Desmatamento | O desmatamento anual do bioma Mata Atlântica mapeado pelo INPE (PRODES): os polígonos de vegetação nativa suprimida a cada ano. |
| [Desmatamento anual (PRODES Pantanal)](prodes-pantanal.md) | Vegetação e meio ambiente › Desmatamento | O desmatamento anual do bioma Pantanal mapeado pelo INPE (PRODES): os polígonos de vegetação nativa suprimida a cada ano. |
| [Desmatamento anual (PRODES Pampa)](prodes-pampa.md) | Vegetação e meio ambiente › Desmatamento | O desmatamento anual do bioma Pampa mapeado pelo INPE (PRODES): os polígonos de vegetação nativa suprimida a cada ano. |
| [Alertas de desmatamento (DETER Cerrado)](deter-cerrado.md) | Vegetação e meio ambiente › Desmatamento | Os alertas de desmatamento do DETER no Cerrado: avisos diários do INPE de vegetação suprimida. |
| [Alertas de desmatamento (DETER Amazônia)](deter-amazonia.md) | Vegetação e meio ambiente › Desmatamento | Os alertas de desmatamento e degradação do DETER na Amazônia Legal. |
| [Áreas embargadas (IBAMA)](ibama-embargos.md) | Vegetação e meio ambiente › Fiscalização | As áreas embargadas pelo IBAMA por infração ambiental (desmatamento ilegal, queimada...). |
| [Áreas autorizadas para supressão de vegetação em MG (IEF, desde 07/2022)](mg-supressao.md) | Vegetação e meio ambiente › Desmatamento | As áreas autorizadas para intervenção ambiental com supressão de vegetação nativa em Minas Gerais, pelo IEF, pela Feam e pelos municípios conveniados. |
| [Licenças ambientais emitidas em MG (Semad, SLA)](mg-licencas.md) | Vegetação e meio ambiente › Fiscalização | Os empreendimentos com licença ambiental emitida pela Semad no Sistema de Licenciamento Ambiental (SLA) de Minas Gerais. |
| [Focos de calor das últimas 48 horas (INPE)](inpe-focos-48h.md) | Vegetação e meio ambiente › Queimadas | Os focos de calor detectados por satélite nas últimas 48 horas (Programa Queimadas do INPE). |
| [Focos de calor dos últimos 7 dias do mês (INPE)](inpe-focos-7d.md) | Vegetação e meio ambiente › Queimadas | Os focos de calor dos últimos 7 dias (Programa Queimadas do INPE). |
| [Focos de calor do mês corrente (INPE)](inpe-focos-mes.md) | Vegetação e meio ambiente › Queimadas | Os focos de calor do mês corrente (Programa Queimadas do INPE). |
| [Uso e cobertura (MapBiomas)](mapbiomas-cobertura.md) | Vegetação e meio ambiente › Uso e cobertura | O uso e a cobertura da terra do MapBiomas: floresta, savana, campo, pastagem, agricultura, silvicultura, área urbana, água... |
| [Altura do dossel a 1 m (Meta CHMv2)](chm-altura.md) | Vegetação e meio ambiente › Vegetação | A altura das árvores a cerca de 1 m, estimada por um modelo de IA (DINOv3) sobre imagens de satélite de alta resolução (Meta e WRI). |
| [Altura do dossel da Amazônia a 4,78 m (CTrees)](chm-amazonia.md) | Vegetação e meio ambiente › Vegetação | A altura das árvores a 4,78 m na floresta amazônica, média de 2020 a 2024, estimada pela CTrees com um modelo de IA (U-Net) sobre as imagens Planet NICFI, calibrado com lidar aéreo da Amazônia. |
| [Tipologia florestal 2020 a 10 m (ForTy)](forty-tipologia.md) | Vegetação e meio ambiente › Vegetação | O tipo de floresta em 2020 a 10 m, do Forest Typology (ForTy): floresta primária, em regeneração natural, plantada, plantio florestal comercial, culturas arbóreas e agrofloresta, e outros usos, por um modelo de IA sobre imagens de satélite (Google DeepMind, WRI e IIASA). |
| [Biomassa acima do solo por ano (CTrees, 100 m)](ctrees-biomassa.md) | Vegetação e meio ambiente › Vegetação | A biomassa acima do solo a 100 m, num ano de 2000 a 2025, estimada pela CTrees com um modelo de IA (DenseNet) calibrado com biomassa de lidar aéreo e de parcelas de campo, a partir de séries do Landsat, do radar ALOS PALSAR-2 e das alturas do GEDI e do ICESat-2; ou a incerteza do mapa (o erro-padrão). |
| [Índice de vegetação (cubo do INPE)](bdc-indice.md) | Vegetação e meio ambiente › Cubo de dados do INPE | O NDVI ou o EVI do cubo de dados do INPE (Brazil Data Cube), resumido num período: a média, a máxima, a mínima ou o desvio das datas de 16 dias. |
| [Imagem sem nuvens (cubo do INPE)](bdc-sem-nuvens.md) | Vegetação e meio ambiente › Cubo de dados do INPE | Uma imagem de satélite sem nuvens da área, em cor verdadeira ou em falsa-cor: o melhor pixel das datas de 16 dias de um período, com a data de origem de cada célula. |
| [Imagem sem nuvens das cenas (Sentinel-2 e Landsat)](cenas-sem-nuvens.md) | Vegetação e meio ambiente › Cubo de dados do INPE | Uma imagem de satélite sem nuvens da área, em cor verdadeira ou em falsa-cor, montada das cenas do Sentinel-2 L2A ou do Landsat Coleção 2 nível 2 do INPE: cada célula vem da primeira cena limpa do período. |
| [Altura do dossel (GEDI)](gedi-altura.md) | Vegetação e meio ambiente › Vegetação | A altura do dossel (rh98): a altura em que volta 98% da energia do laser do GEDI, perto do topo das copas. |
| [Biomassa acima do solo (GEDI)](gedi-biomassa.md) | Vegetação e meio ambiente › Vegetação | A densidade de biomassa acima do solo, do modelo do GEDI L4A. |
| [Cobertura do dossel (GEDI)](gedi-cobertura.md) | Vegetação e meio ambiente › Vegetação | A cobertura do dossel: a fração do chão coberta pelas copas, do GEDI L2B. |
| [Radar VV (Sentinel-1, OPERA)](radar-vv.md) | Vegetação e meio ambiente › Uso e cobertura | O retroespalhamento do radar Sentinel-1 na polarização VV, que responde mais à rugosidade e à umidade do solo. |
| [Radar VH (Sentinel-1, OPERA)](radar-vh.md) | Vegetação e meio ambiente › Uso e cobertura | O retroespalhamento do radar Sentinel-1 na polarização VH, que responde mais ao volume da vegetação. |
| [Razão VH/VV (Sentinel-1, OPERA)](radar-razao.md) | Vegetação e meio ambiente › Uso e cobertura | A razão VH/VV do Sentinel-1, que separa vegetação de solo exposto. |
| [Cenas hiperespectrais do EMIT (NASA)](emit-cenas.md) | Vegetação e meio ambiente › Uso e cobertura | Onde há cena do EMIT, o espectrômetro de imagem da NASA na Estação Espacial Internacional: o contorno, a data, a nuvem e os endereços de cada cena da refletância hiperespectral da superfície. |
| [Radar HH (NISAR, banda L)](nisar-hh.md) | Vegetação e meio ambiente › Uso e cobertura | O retroespalhamento do radar de banda L do NISAR na polarização HH, que responde mais aos troncos, ao solo e às construções. |
| [Radar HV (NISAR, banda L)](nisar-hv.md) | Vegetação e meio ambiente › Uso e cobertura | O retroespalhamento do NISAR na polarização HV, que responde mais ao volume da vegetação (galhos e copas). |
| [Razão HV/HH (NISAR, banda L)](nisar-razao.md) | Vegetação e meio ambiente › Uso e cobertura | A razão HV/HH do NISAR, que separa vegetação de solo exposto e de cidade. |
| [Composição colorida (NISAR, banda L)](nisar-cor.md) | Vegetação e meio ambiente › Uso e cobertura | A composição colorida do NISAR: HH no vermelho, HV no verde e HH − HV no azul. |
| [Perturbação da vegetação: situação (OPERA DIST-S1)](dist-situacao.md) | Vegetação e meio ambiente › Desmatamento | A situação do alerta de perturbação da vegetação do Sentinel-1 (OPERA DIST-S1): a etapa e a confiança. |
| [Perturbação da vegetação: data (OPERA DIST-S1)](dist-data.md) | Vegetação e meio ambiente › Desmatamento | Quantos dias antes do produto mais recente a perturbação foi vista pela primeira vez. |
| [Perturbação da vegetação: confiança (OPERA DIST-S1)](dist-confianca.md) | Vegetação e meio ambiente › Desmatamento | A confiança do alerta de perturbação, que cresce a cada passagem que a confirma. |
| [Perturbação da vegetação: intensidade (OPERA DIST-S1)](dist-intensidade.md) | Vegetação e meio ambiente › Desmatamento | A intensidade da perturbação: o maior desvio do sinal do radar em relação ao histórico do lugar. |
| [Focos de calor: período (INPE)](inpe-focos-periodo.md) | Vegetação e meio ambiente › Queimadas | Os focos de calor do INPE de uma data a outra do mês corrente. |
| [Área queimada (MODIS, 500 m)](area-queimada.md) | Vegetação e meio ambiente › Queimadas | A área queimada mapeada pelo satélite MODIS (NASA, MCD64A1): num mês, onde queimou; no ano, o mês da última queima de cada célula. |
| [Risco de fogo (INPE)](risco-fogo.md) | Vegetação e meio ambiente › Queimadas | O perigo meteorológico de fogo do modelo de Risco de Fogo do INPE: dias de secura, umidade, temperatura, vegetação, relevo e latitude. |
| [Cobertura da terra 100 m (Copernicus)](clms-cobertura.md) | Vegetação e meio ambiente › Uso e cobertura | A cobertura da terra global do serviço de terra do Copernicus (CLMS Land Cover 100 m, coleção 3), feita com imagens do satélite PROBA-V. |
| [Cobertura da terra a 10 m (ESA WorldCover)](worldcover.md) | Vegetação e meio ambiente › Uso e cobertura | A cobertura da terra do ESA WorldCover a 10 m: onze classes num mapa mundial, feito com imagens do Sentinel-1 e do Sentinel-2 por um consórcio liderado pela VITO. |
| [Pastagens 2000–2024 (Global Pasture Watch)](pastagens-gpw.md) | Vegetação e meio ambiente › Uso e cobertura | As pastagens a 30 m do Global Pasture Watch (Land & Carbon Lab e OpenGeoHub): a classe dominante (pastagem cultivada, natural ou seminatural, ou vegetação arbustiva aberta) ou a probabilidade de cada tipo de pastagem, por ano. |
| [Composição temporal (NISAR, banda L)](nisar-tempo.md) | Vegetação e meio ambiente › Uso e cobertura | A composição temporal do NISAR: a mediana do HH no vermelho, a mediana do HV no verde e o desvio-padrão do HV entre as passagens no azul. |
| [Radar 10 m, mediana no tempo (Sentinel-1)](radar-10m.md) | Vegetação e meio ambiente › Uso e cobertura | O retroespalhamento do radar Sentinel-1 (banda C) em 10 m, corrigido do relevo: a mediana das passagens mais recentes da mesma órbita, como no Sentinel-1 Global Backscatter Model. |
| [Radar 10 m, composição colorida (Sentinel-1)](radar-10m-cor.md) | Vegetação e meio ambiente › Uso e cobertura | A composição colorida do radar Sentinel-1 em 10 m: a mediana do VV no vermelho, a do VH no verde e VV − VH (a razão VV/VH) no azul. |
| [NDVI a 300 m, de 10 em 10 dias (Copernicus)](ndvi-copernicus.md) | Vegetação e meio ambiente › Vegetação | O índice de vegetação NDVI do serviço de terra do Copernicus (CLMS, versão 3), um mapa global a cada 10 dias, do Sentinel-3 (e do PROBA-V até dezembro de 2018). |
| [Fogo (MapBiomas)](mapbiomas-fogo.md) | Vegetação e meio ambiente › Queimadas | As cicatrizes de fogo do MapBiomas Fogo: a área queimada, o mês, o tamanho da cicatriz, a severidade e, num período, a frequência, o acumulado e o último ano de fogo. |
| [Perda de vegetação nativa (MapBiomas)](mapbiomas-perda.md) | Vegetação e meio ambiente › Desmatamento | A perda de vegetação nativa mapeada pelo MapBiomas: a supressão no ano, a perda de vegetação primária por tipo e, num período, o acumulado, o último ano e a frequência. |
| [Vegetação secundária (MapBiomas)](mapbiomas-secundaria.md) | Vegetação e meio ambiente › Vegetação | A vegetação secundária do MapBiomas: a consolidada, a recuperação no ano e por tipo de vegetação, e a idade num período. |
| [Degradação (MapBiomas)](mapbiomas-degradacao.md) | Vegetação e meio ambiente › Desmatamento | Os vetores de degradação da vegetação nativa do MapBiomas: fragmentos, borda, isolamento, distúrbio de dossel, fogo, corte seletivo e idade da vegetação secundária. |
| [Zona costeira (MapBiomas)](mapbiomas-costeira.md) | Vegetação e meio ambiente › Vegetação | A zona costeira do MapBiomas: as classes naturais costeiras e os recifes costeiros. |
| [Fitofisionomia (MapBiomas)](mapbiomas-fitofisionomia.md) | Vegetação e meio ambiente › Vegetação | O módulo de fitofisionomia do MapBiomas: o uso e a cobertura dentro de cada fitofisionomia do IBGE e a fitofisionomia da vegetação nativa. |
| [Uso e cobertura 10 m (MapBiomas)](mapbiomas-cobertura-10m.md) | Vegetação e meio ambiente › Uso e cobertura | O uso e a cobertura da terra do MapBiomas a 10 m (Coleção 4, beta), feito com o Sentinel-2 e o Satellite Embedding do Google. |

## Infraestrutura

| Camada | Onde na aba | O que é |
|---|---|---|
| [Usinas hidrelétricas (ANEEL)](aneel-uhe.md) | Infraestrutura › Energia | As usinas hidrelétricas (UHE, acima de 50 MW) do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL). |
| [Pequenas centrais hidrelétricas (ANEEL)](aneel-pch.md) | Infraestrutura › Energia | As pequenas centrais hidrelétricas (PCH, de 5 a 50 MW) do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL). |
| [Centrais geradoras hidrelétricas (ANEEL)](aneel-cgh.md) | Infraestrutura › Energia | As centrais geradoras hidrelétricas (CGH, até 5 MW) do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL). |
| [Centrais geradoras eólicas (ANEEL)](aneel-eol.md) | Infraestrutura › Energia | As usinas eólicas (EOL) do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL). |
| [Centrais solares fotovoltaicas (ANEEL)](aneel-ufv.md) | Infraestrutura › Energia | As usinas solares fotovoltaicas (UFV) de geração centralizada do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL). |
| [Usinas termelétricas (ANEEL)](aneel-ute.md) | Infraestrutura › Energia | As usinas termelétricas (UTE) do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL). |
| [Bacias sedimentares (ANP)](anp-bacias.md) | Infraestrutura › Petróleo e gás | As bacias sedimentares brasileiras com interesse para petróleo e gás. |
| [Blocos exploratórios (ANP)](anp-blocos.md) | Infraestrutura › Petróleo e gás | Os blocos exploratórios concedidos ou em oferta pela ANP. |
| [Campos de produção (ANP)](anp-campos.md) | Infraestrutura › Petróleo e gás | Os campos de produção de petróleo e gás. |
| [Poços de petróleo e gás (ANP)](anp-pocos.md) | Infraestrutura › Petróleo e gás | Os poços de petróleo e gás perfurados (exploratórios e de produção). |
| [Gasodutos de transporte (ANP)](anp-gasodutos.md) | Infraestrutura › Petróleo e gás | Os gasodutos de transporte de gás natural. |
| [Oleodutos de transporte (ANP)](anp-oleodutos.md) | Infraestrutura › Petróleo e gás | Os oleodutos de transporte de petróleo e derivados. |
| [Postos de combustível (ANP)](anp-postos.md) | Infraestrutura › Petróleo e gás | Os postos revendedores de combustível autorizados pela ANP. |
| [Rodovias e estradas (BC250 2025)](rodovias.md) | Infraestrutura › Transportes | Os trechos rodoviários da Base Cartográfica Contínua do IBGE: rodovias federais, estaduais e municipais e as estradas de terra, com a jurisdição, o revestimento e a sigla (BR-120, MG-280). |
| [Rodovias federais (SNV vigente, DNIT)](dnit-snv.md) | Infraestrutura › Transportes | As rodovias federais do Sistema Nacional de Viação. |
| [Endereços (IBGE, CNEFE 2022)](enderecos.md) | Infraestrutura › Edificações | Um ponto por endereço do Censo 2022 (o Cadastro Nacional de Endereços para Fins Estatísticos do IBGE), com a rua, o número e o CEP: 89,9 milhões no país. |
| [Ruas e estradas (OpenStreetMap)](osm-vias.md) | Infraestrutura › Transportes | As ruas e estradas do OpenStreetMap, pela classe da via (o highway do OSM): autoestradas, vias principais, secundárias e terciárias, ruas, estradas de terra e trilhas. |
| [Edificações e alturas (GlobalBuildingAtlas)](gba-edificacoes.md) | Infraestrutura › Edificações | O polígono de cada edificação com a altura estimada, do GlobalBuildingAtlas (Universidade Técnica de Munique): polígonos do Google, da Microsoft e do OpenStreetMap, alturas de um modelo de IA sobre imagens PlanetScope. |
| [Aeroportos e aeródromos públicos (ANAC)](aeroportos.md) | Infraestrutura › Transportes | Os aeroportos e aeródromos públicos do Brasil, do Cadastro de Aeródromos da ANAC: os com voos internacionais, os com voos regulares, os concedidos e os demais aeródromos públicos (505 no país). |
| [Portos e terminais (ANTAQ)](portos.md) | Infraestrutura › Transportes | As instalações portuárias do Brasil cadastradas na ANTAQ: os portos organizados (públicos), os terminais de uso privado (TUP), as estações de transbordo de carga (ETC) e as instalações portuárias de pequeno porte (IP4) dos rios. |
| [Urbano (MapBiomas)](mapbiomas-urbano.md) | Infraestrutura › Edificações | As áreas urbanizadas do MapBiomas: a área no ano, a vegetação urbana, os períodos de urbanização, a declividade, a altura sobre a drenagem, a ilha de calor e a luz noturna. |
