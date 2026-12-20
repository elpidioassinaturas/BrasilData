# Área máxima de cada camada

Medida por `scripts/limites_area.py`, no rustgis-cli: a maior área (o retângulo envolvente,
em km²) com que a camada veio sem erro, e a menor com que falhou. O Brasil inteiro tem um
retângulo envolvente de 19.066.824 km².

| Camada | id | Maior área sem erro (km²) | Menor área com falha (km²) | Falha | Brasil |
|---|---|--:|--:|---|---|
| Perturbação da vegetação (OPERA DIST-S1) | `dist` | 0 | 117 | erro: Perturbação da vegetação (OPERA DIST-S1): o DIST-S1 do ASF pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generate Token) e cole | não |
| Cobertura da superfície (EMIT) | `emit-cobertura` | 0 | 117 | erro: Cobertura da superfície (EMIT): a cobertura da superfície do EMIT do LP DAAC pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Gene | não |
| Umidade do solo do ERA5 (reanálise, desde 1940) | `era5-umidade` | 0 | 117 | limite: Umidade do solo do ERA5 (reanálise, desde 1940): o Open-Meteo recusou por excesso de pedidos: espere um minuto, ou use uma área menor | não |
| Altura do dossel (GEDI) | `gedi-altura` | 0 | 117 | erro: Altura do dossel (GEDI): Altura do dossel (GEDI, ORNL DAAC da NASA) pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generate Toke | não |
| Biomassa acima do solo (GEDI) | `gedi-biomassa` | 0 | 117 | erro: Biomassa acima do solo (GEDI): Biomassa acima do solo (GEDI, ORNL DAAC da NASA) pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (G | não |
| Cobertura do dossel (GEDI) | `gedi-cobertura` | 0 | 117 | erro: Cobertura do dossel (GEDI): Cobertura do dossel (GEDI, ORNL DAAC da NASA) pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generat | não |
| Crédito rural de custeio (Banco Central) | `indicadores-credito` | 0 | 117 | vazio: Crédito rural de custeio (Banco Central): credito: o SICOR do Banco Central (olinda.bcb.gov.br) respondeu com um erro interno a 4 tentativas: o crédito rural po | não |
| NDVI a 300 m, de 10 em 10 dias (Copernicus) | `ndvi-copernicus` | 0 | 117 | erro: NDVI a 300 m, de 10 em 10 dias (Copernicus): o Copernicus Data Space recusou o login: entre de novo em Início › Dados web › Copernicus Data Space (https://downl | não |
| Radar (NISAR, banda L) | `nisar` | 0 | 117 | erro: Radar (NISAR, banda L): o NISAR do ASF pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generate Token) e cole-o no RustGIS, em In | não |
| Composição colorida (NISAR, banda L) | `nisar-cor` | 0 | 117 | erro: Composição colorida (NISAR, banda L): o NISAR do ASF pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generate Token) e cole-o no  | não |
| Composição temporal (NISAR, banda L) | `nisar-tempo` | 0 | 117 | erro: Composição temporal (NISAR, banda L): o NISAR do ASF pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generate Token) e cole-o no  | não |
| Radar (Sentinel-1, OPERA) | `radar` | 0 | 117 | erro: Radar (Sentinel-1, OPERA): o radar do ASF pede o login Earthdata, que é grátis: crie um token em urs.earthdata.nasa.gov (Generate Token) e cole-o no RustGIS, em | não |
| Altura do dossel da Amazônia a 4,78 m (CTrees) | `chm-amazonia` | 3.087 | 4.371 | limite: Altura do dossel da Amazônia a 4,78 m (CTrees): a área toca 20 tiles da altura da Amazônia (cerca de 20 × 20 km cada); o limite de um clique é 16: escolha uma á | não |
| Imagem sem nuvens das cenas (Sentinel-2, Landsat ou HLS) | `cenas-sem-nuvens` | 4.151 | 5.861 | lento: passou de 300 s sem terminar | não |
| Imagem sem nuvens (cubo do INPE) | `bdc-sem-nuvens` | 5.861 | 8.293 | lento: passou de 300 s sem terminar | não |
| Hidrografia em alta resolução (FBDS) | `fbds-hidrografia` | 5.861 | 8.293 | lento: passou de 300 s sem terminar | não |
| Índice de vegetação (cubo do INPE) | `bdc-indice` | 8.293 | 11.725 | erro: Índice de vegetação (cubo do INPE): the area is 5420 × 5759 cells at 20-unit cells; a trend covers 25000000 at most: take a smaller area or a larger cellSize | não |
| Radar 10 m, composição colorida (Sentinel-1) | `radar-10m-cor` | 8.293 | 11.725 | lento: passou de 300 s sem terminar | não |
| Altura do dossel a 1 m (Meta CHMv2) | `chm-altura` | 11.725 | 16.576 | limite: Altura do dossel a 1 m (Meta CHMv2): a área toca 25 tiles do CHMv2 (cerca de 37 × 37 km cada); o limite de um clique é 16: escolha uma área menor | não |
| Tipologia florestal 2020 a 10 m (ForTy) | `forty-tipologia` | 11.725 | 16.576 | limite: Tipologia florestal 2020 a 10 m (ForTy): a área toca 20 blocos do ForTy (cerca de 33 × 45 km cada); o limite de um clique é 16: escolha uma área menor, como um  | não |
| Indicadores por município | `indicadores` | 23.443 | 33.171 | erro: Indicadores por município: it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, h | não |
| Indicadores do Brasil Data Commons | `indicadores-data-commons` | 23.443 | 33.171 | erro: Indicadores do Brasil Data Commons: it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDa | não |
| Todos os indicadores | `indicadores-todos` | 23.443 | 33.171 | erro: Todos os indicadores: it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, host.a | não |
| Radar 10 m, mediana no tempo (Sentinel-1) | `radar-10m` | 23.443 | 33.171 | limite: Radar 10 m, mediana no tempo (Sentinel-1): o radar de 10 m: com células de 30 m a grade desta área teria cerca de 37 milhões de células, e o RustGIS processa at | não |
| Radar 10 m em 3 meses (Sentinel-1) | `radar-3-meses` | 23.443 | 33.171 | limite: Radar 10 m em 3 meses (Sentinel-1): o radar de 10 m: com células de 30 m a grade desta área teria cerca de 37 milhões de células, e o RustGIS processa até 32 mi | não |
| Cobertura da terra a 10 m (ESA WorldCover ou Esri) | `worldcover` | 23.443 | 33.171 | limite: Cobertura da terra a 10 m (ESA WorldCover ou Esri): a cobertura da terra do WorldCover: com células de 30 m a grade desta área teria cerca de 37 milhões de célu | não |
| Censo Agropecuário 2017 (IBGE) | `censo-agro` | 33.171 | 46.899 | erro: Censo Agropecuário 2017 (IBGE): agro: https://servicodados.ibge.gov.br/api/v3/agregados/6852/periodos/2017/variaveis/183[query omitted]: timeout: global | não |
| Agroecologia (Censo Agropecuário 2017) | `censo-agroecologia` | 33.171 | 46.899 | erro: Agroecologia (Censo Agropecuário 2017): agroeco: https://servicodados.ibge.gov.br/api/v3/agregados/6848/periodos/2017/variaveis/183[query omitted]: timeout: glo | não |
| Pix (Banco Central) | `indicadores-pix` | 33.171 | 46.899 | erro: Pix (Banco Central): pix: https://olinda.bcb.gov.br/olinda/servico/Pix_DadosAbertos/versao/v1/odata/TransacoesPixPorMunicipio(DataBase=@DataBase)?@DataBase='202 | não |
| Segurança hídrica (ISH 2035, ANA) | `ana-ish` | 46.899 | 74.160 | lento: passou de 300 s sem terminar | não |
| Cobertura da terra 100 m (Copernicus) | `clms-cobertura` | 46.899 | 74.160 | erro: Cobertura da terra 100 m (Copernicus): o Zenodo limita os pedidos por minuto e pediu uma pausa: clique de novo daqui a uns 30 segundos | não |
| Altura do dossel e do terreno (ICESat-2, NASA) | `icesat2` | 46.899 | 74.160 | lento: passou de 300 s sem terminar | não |
| Suscetibilidade a movimento de massa (SGB) | `sgb-suscet-movimento` | 46.899 | 74.160 | limite: Suscetibilidade a movimento de massa (SGB): BrasilData: Suscetibilidade a movimento de massa (SGB): 34754 feições na área; o plugin traz até 20000: escolha uma  | não |
| Vazão nas estações (ANA) | `vazao-estacoes` | 46.899 | 74.160 | limite: Vazão nas estações (ANA): o retângulo da área tem 53 estações telemétricas da ANA; o limite é 40 por vez (um pedido por estação): escolha uma área menor | não |
| Elevação a 15 m (Google GEM-15) | `gem15` | 74.160 | 117.219 | limite: Elevação a 15 m (Google GEM-15): a área toca 25 células de 1° do GEM-15; o limite de um clique é 12: escolha uma área menor | não |
| Área minerada (MapBiomas) | `mapbiomas-mineracao` | 74.160 | 117.219 | lento: passou de 300 s sem terminar | não |
| Censos por município (IBGE) | `censo-municipios` | 117.219 | 185.325 | limite: Censos por município (IBGE): 247 municípios na área; o plugin traz até 200 de cada vez: escolha uma área menor | não |
| Emprego formal (Novo CAGED) | `indicadores-caged` | 117.219 | 185.325 | limite: Emprego formal (Novo CAGED): 247 municípios na área; o plugin traz até 200 de cada vez: escolha uma área menor | não |
| Indicadores de saúde (DATASUS) | `indicadores-saude` | 117.219 | 185.325 | limite: Indicadores de saúde (DATASUS): 247 municípios na área; o plugin traz até 200 de cada vez: escolha uma área menor | não |
| Emissões de gases por município (SEEG) | `indicadores-seeg` | 117.219 | 185.325 | limite: Emissões de gases por município (SEEG): 247 municípios na área; o plugin traz até 200 de cada vez: escolha uma área menor | não |
| Eleitorado e comparecimento (TSE) | `indicadores-tse` | 117.219 | 185.325 | limite: Eleitorado e comparecimento (TSE): 247 municípios na área; o plugin traz até 200 de cada vez: escolha uma área menor | não |
| Índice de qualidade da água (IQA, ANA) | `ana-iqa` | 184.946 | 292.443 | lento: passou de 300 s sem terminar | não |
| Vulnerabilidade do solo à erosão (ZEE-MG) | `mg-zee-erosao` | 185.325 | 293.042 | limite: Vulnerabilidade do solo à erosão (ZEE-MG): BrasilData: Vulnerabilidade do solo à erosão (ZEE-MG): 386032 feições na área; o plugin traz até 300000: escolha uma  | não |
| Suscetibilidade a inundação (SGB) | `sgb-suscet-inundacao` | 185.325 | 293.042 | limite: Suscetibilidade a inundação (SGB): BrasilData: Suscetibilidade a inundação (SGB): 20394 feições na área; o plugin traz até 20000: escolha uma área menor | não |
| Desmatamento anual (PRODES) ou perda de árvores (GFW) | `prodes` | 194.680 | 307.835 | lento: passou de 300 s sem terminar | não |
| Setores censitários (IBGE) | `censo-setores` | 293.042 | 414.365 | erro: Setores censitários (IBGE): it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText,  | não |
| Parcelas do SIGEF (todas, INCRA) | `sigef-parcelas` | 293.042 | 414.365 | lento: passou de 300 s sem terminar | não |
| Parcelas particulares (SIGEF, INCRA) | `sigef-particulares` | 293.042 | 414.365 | lento: passou de 300 s sem terminar | não |
| Chuva nas estações (CEMADEN) | `cemaden-chuva` | 414.365 | 585.887 | limite: Chuva nas estações (CEMADEN): a área cruza 7 estados (BA, DF, ES, GO, MG, RJ, SP); a chuva do CEMADEN vem por estado, e o limite é 6: escolha uma área menor | não |
| Edificações e alturas (GlobalBuildingAtlas) | `gba-edificacoes` | 414.365 | 585.887 | limite: Edificações e alturas (GlobalBuildingAtlas): a área toca 6 blocos de 5° do GlobalBuildingAtlas; o limite de um clique é 4: escolha uma área menor | não |
| Marcos regulatórios de alocação (ANA) | `ana-alocacao` | 421.252 | 595.625 | erro: Gestão e qualidade da água (ANA): BrasilData: Trechos com marco regulatório ou alocação de água (ANA) (parte 4 de 6): unsupported file type: | não |
| Estabelecimentos de saúde (CNES, DATASUS) | `saude-estabelecimentos` | 585.887 | 828.374 | limite: Estabelecimentos de saúde (CNES, DATASUS): a área tem 142039 estabelecimentos de saúde; o limite é 100000: escolha uma área menor | não |
| Afloramentos (SGB) | `sgb-afloramentos` | 828.374 | 1.171.052 | lento: passou de 300 s sem terminar | não |
| Ottobacias (BHO 2017, ANA) | `ana-ottobacias` | 1.171.052 | 2.339.087 | vazio: Ottobacias (BHO 2017, ANA): o servidor www.snirh.gov.br não respondeu. Ele pode estar fora do ar, ou fora do alcance da sua rede (com VPN, ponha o servidor nas  | não |
| Processos minerários ativos (ANM) | `anm-processos` | 1.171.052 | 2.339.087 | limite: Processos minerários ativos (ANM): a área de trabalho é grande demais para esta camada: o retângulo que a envolve tem 2.339.087 km², e ela vem sem erro até 1.17 | não |
| Imóveis rurais do CAR (SFB) | `car-imoveis` | 1.171.052 | 2.339.087 | erro: Imóveis rurais do CAR (SFB): it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, | não |
| Chuva do ensemble: chance e faixa provável (Open-Meteo) | `chuva-ensemble` | 1.171.052 | 2.339.087 | limite: Chuva do ensemble: chance e faixa provável (Open-Meteo): o Open-Meteo recusou por excesso de pedidos: espere um minuto, ou use uma área menor | não |
| Drenagem (IBGE) | `drenagem` | 1.171.052 | 2.339.087 | erro: Drenagem (IBGE): it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, host.addLay | não |
| Endereços (CNEFE 2022) e lugares (Overture) | `enderecos` | 1.171.052 | 2.339.087 | limite: Endereços (CNEFE 2022) e lugares (Overture): a área toca 10 arquivos do Overture Maps (até 8 de uma vez): escolha uma área menor, como um município ou uma micro | não |
| Chuva do ERA5 (reanálise, desde 1940) | `era5-chuva` | 1.171.052 | 2.339.087 | limite: Chuva do ERA5 (reanálise, desde 1940): 365 dias nesta área passam do limite gratuito do Open-Meteo (que pesa os pontos pelos dias): a grade de pontos ficaria ma | não |
| Temperatura do ERA5 (reanálise, desde 1940) | `era5-temperatura` | 1.171.052 | 2.339.087 | limite: Temperatura do ERA5 (reanálise, desde 1940): 365 dias nesta área passam do limite gratuito do Open-Meteo (que pesa os pontos pelos dias): a grade de pontos fica | não |
| Geologia do SGB | `geologia-sgb` | 1.171.052 | 2.339.087 | erro: Geologia do SGB: it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, host.addLay | não |
| ZEE do estado da área | `zee-estado` | 1.171.052 | 2.339.087 | erro: ZEE do estado da área: it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, host. | não |
| Área queimada (MODIS, 500 m) | `area-queimada` | 2.339.087 | 4.666.385 | limite: Área queimada (MODIS, 500 m): a área e o período pedem 71 arquivos do MODIS (tiles × meses); o limite de um clique é 48: escolha uma área menor ou um mês só | não |
| Elevação (Copernicus GLO-30) | `elevacao` | 2.339.087 | 4.666.385 | limite: Elevação (Copernicus GLO-30): a área toca 311 tiles de 1° do Copernicus; o limite de um clique é 250: escolha uma área menor, ou o Terreno da América do Sul (AN | não |
| Altura acima da drenagem (HAND, ASF) | `hand` | 2.339.087 | 4.666.385 | limite: Altura acima da drenagem (HAND, ASF): a área toca 311 tiles de 1° do HAND; o limite de um clique é 250: escolha uma área menor | não |
| Produção de biomassa e produtividade da água (WaPOR, FAO) | `wapor-biomassa` | 2.339.087 | 4.666.385 | erro: Produção de biomassa e produtividade da água (WaPOR, FAO): o servidor da FAO (storage.googleapis.com) não respondeu agora: tente de novo daqui a pouco (https:// | não |
| Evapotranspiração real a 300 m (WaPOR, FAO) | `wapor-evapotranspiracao` | 2.339.087 | 4.666.385 | erro: Evapotranspiração real a 300 m (WaPOR, FAO): https://storage.googleapis.com/fao-gismgr-wapor-3-data/DATA/WAPOR-3/MAPSET/L1-AETI-A/WAPOR-3.L1-AETI-A.2025.tif: ru | não |
| Umidade relativa do solo a 300 m (WaPOR, FAO) | `wapor-umidade` | 2.339.087 | 4.666.385 | erro: Umidade relativa do solo a 300 m (WaPOR, FAO): https://storage.googleapis.com/fao-gismgr-wapor-3-data/DATA/WAPOR-3/MAPSET/L1-RSM-D/WAPOR-3.L1-RSM-D.2026-12-D1.t | não |
| Poços outorgados nos estados (ANA) | `ana-outorgas-pocos` | 4.666.385 | 9.285.188 | erro: Poços outorgados nos estados (ANA): it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDa | não |
| Aptidão agrícola das terras (Embrapa) | `aptidao-agricola` | 4.666.385 | 9.285.188 | lento: passou de 300 s sem terminar | não |
| Geomorfologia (IBGE) | `geomorfologia` | 4.666.385 | 9.285.188 | lento: passou de 300 s sem terminar | não |
| Áreas embargadas (IBAMA) | `ibama-embargos` | 4.666.385 | 9.285.188 | limite: Áreas embargadas (IBAMA): a área de trabalho é grande demais para esta camada: o retângulo que a envolve tem 9.285.188 km², e ela vem sem erro até 4.666.385 km² | não |
| Ruas e estradas (OpenStreetMap) | `osm-vias` | 4.666.385 | 9.285.188 | limite: Ruas e estradas (OpenStreetMap): a área toca 7 arquivos do Overture Maps (até 6 de uma vez): escolha uma área menor, como um município ou uma microrregião, ou u | não |
| Poços tubulares (SIAGAS/SGB) | `sgb-siagas` | 4.666.385 | 9.285.188 | limite: Poços tubulares (SIAGAS/SGB): BrasilData: Poços do SIAGAS (SGB): 326592 feições na área; o plugin traz até 300000: escolha uma área menor | não |
| Assentamentos e lotes (SIGEF, INCRA) | `sigef-assentamentos` | 4.666.385 | 9.285.188 | limite: Assentamentos e lotes (SIGEF, INCRA): BrasilData: Assentamentos e lotes (SIGEF): 309265 feições na área; o plugin traz até 300000: escolha uma área menor | não |
| Solos (IBGE) | `solos` | 4.666.385 | 9.285.188 | lento: passou de 300 s sem terminar | não |
| Terras indígenas (FUNAI) | `terras-indigenas` | 4.666.385 | 9.285.188 | limite: Terras indígenas (FUNAI): a área de trabalho é grande demais para esta camada: o retângulo que a envolve tem 9.285.188 km², e ela vem sem erro até 4.666.385 km² | não |
| Poços de monitoramento (RIMAS, ANA) | `ana-rimas` | 4.761.991 | 9.475.425 | lento: passou de 300 s sem terminar | não |
| Água superficial 1984–2020 (JRC) | `agua-superficial` | 9.285.188 | 19.066.824 | limite: Água superficial 1984–2020 (JRC): a área toca 25 blocos de 10° da água superficial; o limite de um clique é 12: escolha uma área menor | não |
| Metano (EMIT) | `emit-metano` | 9.285.188 | 19.066.824 | erro: Metano (EMIT): it used its 500 million instructions and was stopped: parse large documents with RustGIS commands (layer.addUrl, layer.addDataText, host.addLayer | não |
| Inundação por tempo de retorno (GloFAS, JRC) | `inundacao-glofas` | 9.285.188 | 19.066.824 | limite: Inundação por tempo de retorno (GloFAS, JRC): a área toca 25 blocos de 10° do GloFAS; o limite de um clique é 12: escolha uma área menor | não |
| Vegetação (IBGE) | `vegetacao` | 9.285.188 | 19.066.824 | lento: passou de 300 s sem terminar | não |
| Aeroportos e aeródromos públicos (ANAC) | `aeroportos` | 19.066.824 | — |  | sim |
| Aglomerações urbanas (IBGE) | `aglomeracoes-urbanas` | 19.066.824 | — |  | sim |
| Silos, frigoríficos e usinas (WRI) | `agroindustria` | 19.066.824 | — |  | sim |
| Amazônia Legal (IBGE) | `amazonia-legal` | 19.066.824 | — |  | sim |
| Balanço hídrico (ANA) | `ana-balanco` | 19.066.824 | — |  | sim |
| Trechos de drenagem (BHO 2017, ANA) | `ana-bho` | 19.066.824 | — |  | sim |
| Captações superficiais (ANA) | `ana-captacoes` | 19.066.824 | — |  | sim |
| Comitês de bacia estaduais (ANA) | `ana-comites-estaduais` | 19.066.824 | — |  | sim |
| Comitês de bacia interestaduais (ANA) | `ana-comites-interestaduais` | 19.066.824 | — |  | sim |
| Disponibilidade hídrica (ANA) | `ana-disponibilidade` | 19.066.824 | — |  | sim |
| Enquadramento dos rios federais (ANA) | `ana-enquadramento` | 19.066.824 | — |  | sim |
| Estações hidrometeorológicas (ANA) | `ana-estacoes` | 19.066.824 | — |  | sim |
| Estações de tratamento de esgoto (ANA) | `ana-ete` | 19.066.824 | — |  | sim |
| Gestão e qualidade da água (ANA) | `ana-gestao` | 19.066.824 | — |  | sim |
| Pivôs centrais (ANA) | `ana-pivos` | 19.066.824 | — |  | sim |
| Rede de qualidade da água (RNQA, ANA) | `ana-rnqa` | 19.066.824 | — |  | sim |
| Municípios com seca (2015, ANA) | `ana-seca-2015` | 19.066.824 | — |  | sim |
| Barragens (SNISB, ANA) | `ana-snisb` | 19.066.824 | — |  | sim |
| Unidades de planejamento hídrico (UPH, ANA) | `ana-uph` | 19.066.824 | — |  | sim |
| Terreno da América do Sul a 30 m (ANADEM) | `anadem` | 19.066.824 | — |  | sim |
| Usinas de energia (ANEEL) | `aneel-usinas` | 19.066.824 | — |  | sim |
| Barragens de mineração (ANM) | `anm-barragens` | 19.066.824 | — |  | sim |
| Áreas de bloqueio (ANM) | `anm-bloqueios` | 19.066.824 | — |  | sim |
| Reservas garimpeiras (ANM) | `anm-reservas` | 19.066.824 | — |  | sim |
| Bacias sedimentares (ANP) | `anp-bacias` | 19.066.824 | — |  | sim |
| Blocos exploratórios (ANP) | `anp-blocos` | 19.066.824 | — |  | sim |
| Campos de produção (ANP) | `anp-campos` | 19.066.824 | — |  | sim |
| Gasodutos de transporte (ANP) | `anp-gasodutos` | 19.066.824 | — |  | sim |
| Oleodutos de transporte (ANP) | `anp-oleodutos` | 19.066.824 | — |  | sim |
| Poços de petróleo e gás (ANP) | `anp-pocos` | 19.066.824 | — |  | sim |
| Postos de combustível (ANP) | `anp-postos` | 19.066.824 | — |  | sim |
| Estresse hídrico (Aqueduct 4.0, WRI) | `aqueduct-estresse` | 19.066.824 | — |  | sim |
| Área rural por município (IBGE, 2022) | `area-rural` | 19.066.824 | — |  | sim |
| Área de atuação da SUDENE (IBGE) | `area-sudene` | 19.066.824 | — |  | sim |
| Área urbana por município (IBGE, 2022) | `area-urbana` | 19.066.824 | — |  | sim |
| Áreas de ponderação (IBGE, 2022) | `areas-ponderacao` | 19.066.824 | — |  | sim |
| Arranjos populacionais (IBGE) | `arranjos-populacionais` | 19.066.824 | — |  | sim |
| Bairros (IBGE, 2022) | `bairros` | 19.066.824 | — |  | sim |
| Previsão do BAM (CPTEC/INPE) ou do GFS (NOAA) | `bam-previsao` | 19.066.824 | — |  | sim |
| Brasil (IBGE) | `brasil` | 19.066.824 | — |  | sim |
| Cartas do Exército (BDGEx) | `cartas-exercito` | 19.066.824 | — |  | sim |
| Alertas vigentes (CEMADEN) | `cemaden-alertas` | 19.066.824 | — |  | sim |
| Chuva do mês (CHIRPS v3 ou IMERG) | `chirps-mes` | 19.066.824 | — |  | sim |
| Chuva prevista (Open-Meteo) | `chuva-prevista` | 19.066.824 | — |  | sim |
| Clima futuro (CHELSA, CMIP6) | `clima-futuro` | 19.066.824 | — |  | sim |
| Concentrações urbanas (IBGE) | `concentracoes-urbanas` | 19.066.824 | — |  | sim |
| Biomassa acima do solo por ano (CTrees, 100 m) | `ctrees-biomassa` | 19.066.824 | — |  | sim |
| DETER Amazônia (INPE) | `deter-amazonia` | 19.066.824 | — |  | sim |
| DETER Cerrado (INPE) | `deter-cerrado` | 19.066.824 | — |  | sim |
| Distritos (IBGE, 2022) | `distritos` | 19.066.824 | — |  | sim |
| Rodovias federais (SNV, DNIT) | `dnit-snv` | 19.066.824 | — |  | sim |
| Cenas hiperespectrais do EMIT (NASA) | `emit-cenas` | 19.066.824 | — |  | sim |
| Estados (IBGE) | `estados` | 19.066.824 | — |  | sim |
| Favelas e comunidades urbanas (IBGE, 2022) | `favelas` | 19.066.824 | — |  | sim |
| Ferrovias (IBGE BC250) | `ferrovias` | 19.066.824 | — |  | sim |
| Aptidão e rendimento atingível por cultura (GAEZ v5, FAO) | `gaez-aptidao` | 19.066.824 | — |  | sim |
| Clima agrícola (GAEZ v5, FAO) | `gaez-clima` | 19.066.824 | — |  | sim |
| Qualidades do solo para a agricultura (GAEZ v5, FAO) | `gaez-qualidade-solo` | 19.066.824 | — |  | sim |
| Seca: umidade do solo, vegetação e SPI (Copernicus GDO) | `gdo-seca` | 19.066.824 | — |  | sim |
| Relevo e derivadas (GEDTM30) | `gedtm-relevo` | 19.066.824 | — |  | sim |
| Geologia (IBGE) | `geologia` | 19.066.824 | — |  | sim |
| Assentamentos humanos 1975–2030 (GHSL, JRC) | `ghsl` | 19.066.824 | — |  | sim |
| Seca: umidade do solo e água subterrânea (GRACE, NASA) | `grace-seca` | 19.066.824 | — |  | sim |
| Grandes Regiões (IBGE) | `grandes-regioes` | 19.066.824 | — |  | sim |
| Chuva agora (Hidroestimador, INPE) | `hidroestimador` | 19.066.824 | — |  | sim |
| Hidrovias (Infra S.A.) | `hidrovias` | 19.066.824 | — |  | sim |
| Hierarquia urbana (IBGE) | `hierarquia-urbana` | 19.066.824 | — |  | sim |
| Acesso aos hiperespectrais | `hiper-acesso` | 19.066.824 | — |  | sim |
| Macrorregiões hidrográficas (2021, IBGE) | `ibge-dhn-macro` | 19.066.824 | — |  | sim |
| Mesorregiões hidrográficas (2021, IBGE) | `ibge-dhn-meso` | 19.066.824 | — |  | sim |
| Microrregiões hidrográficas (2021, IBGE) | `ibge-dhn-micro` | 19.066.824 | — |  | sim |
| Focos de calor (INPE) | `inpe-focos` | 19.066.824 | — |  | sim |
| Focos de calor: período (INPE) | `inpe-focos-periodo` | 19.066.824 | — |  | sim |
| Área equipada para irrigação (GMIA v5, FAO) | `irrigacao-gmia` | 19.066.824 | — |  | sim |
| Chuva por satélite (GSMaP, JAXA) | `jaxa-chuva` | 19.066.824 | — |  | sim |
| Evapotranspiração (GCOM-C, JAXA) | `jaxa-evapotranspiracao` | 19.066.824 | — |  | sim |
| Índice de seca SPI (GSMaP, JAXA) | `jaxa-seca` | 19.066.824 | — |  | sim |
| Temperatura da superfície (GCOM-C, JAXA) | `jaxa-temperatura` | 19.066.824 | — |  | sim |
| Umidade do solo (AMSR2, JAXA) | `jaxa-umidade` | 19.066.824 | — |  | sim |
| Linhas de transmissão (IBGE BC250) | `linhas-energia` | 19.066.824 | — |  | sim |
| Localidades (IBGE) | `localidades` | 19.066.824 | — |  | sim |
| Mudança das luzes noturnas | `luzes-mudanca` | 19.066.824 | — |  | sim |
| Luzes noturnas (1992–2024) | `luzes-noturnas` | 19.066.824 | — |  | sim |
| Macrocompartimentos do relevo (IBGE) | `macrocompartimentos` | 19.066.824 | — |  | sim |
| Agricultura (MapBiomas) | `mapbiomas-agricultura` | 19.066.824 | — |  | sim |
| Água (MapBiomas) | `mapbiomas-agua` | 19.066.824 | — |  | sim |
| Atmosfera (MapBiomas) | `mapbiomas-atmosfera` | 19.066.824 | — |  | sim |
| Uso e cobertura (MapBiomas) | `mapbiomas-cobertura` | 19.066.824 | — |  | sim |
| Uso e cobertura 10 m (MapBiomas) | `mapbiomas-cobertura-10m` | 19.066.824 | — |  | sim |
| Zona costeira (MapBiomas) | `mapbiomas-costeira` | 19.066.824 | — |  | sim |
| Degradação (MapBiomas) | `mapbiomas-degradacao` | 19.066.824 | — |  | sim |
| Fitofisionomia (MapBiomas) | `mapbiomas-fitofisionomia` | 19.066.824 | — |  | sim |
| Fogo (MapBiomas) | `mapbiomas-fogo` | 19.066.824 | — |  | sim |
| Sistemas de irrigação (MapBiomas) | `mapbiomas-irrigacao` | 19.066.824 | — |  | sim |
| Pastagem (MapBiomas) | `mapbiomas-pastagem` | 19.066.824 | — |  | sim |
| Perda de vegetação nativa (MapBiomas) | `mapbiomas-perda` | 19.066.824 | — |  | sim |
| Risco climático (MapBiomas) | `mapbiomas-risco` | 19.066.824 | — |  | sim |
| Vegetação secundária (MapBiomas) | `mapbiomas-secundaria` | 19.066.824 | — |  | sim |
| Solo (MapBiomas) | `mapbiomas-solo` | 19.066.824 | — |  | sim |
| Pontos de treino do MapBiomas Solo | `mapbiomas-solo-pontos` | 19.066.824 | — |  | sim |
| Urbano (MapBiomas) | `mapbiomas-urbano` | 19.066.824 | — |  | sim |
| Massas d'água (IBGE) | `massas-dagua` | 19.066.824 | — |  | sim |
| MATOPIBA (IBGE) | `matopiba` | 19.066.824 | — |  | sim |
| Mesorregiões (IBGE, 1989) | `mesorregioes` | 19.066.824 | — |  | sim |
| Metano no ar (Sentinel-5P) | `metano-tropomi` | 19.066.824 | — |  | sim |
| Água disponível nos solos de MG (Sisema) | `mg-agua-disponivel` | 19.066.824 | — |  | sim |
| Aptidão agrícola das terras de MG (Sisema) | `mg-aptidao` | 19.066.824 | — |  | sim |
| Barragens de rejeitos de MG (Feam) | `mg-barragens` | 19.066.824 | — |  | sim |
| Circunscrições hidrográficas de MG (IGAM) | `mg-chs` | 19.066.824 | — |  | sim |
| Infiltração dos solos de MG (Sisema) | `mg-infiltracao` | 19.066.824 | — |  | sim |
| Licenças ambientais de MG (Semad) | `mg-licencas` | 19.066.824 | — |  | sim |
| Outorgas de MG (IGAM) | `mg-outorgas` | 19.066.824 | — |  | sim |
| Solos de MG (Sisema) | `mg-solos` | 19.066.824 | — |  | sim |
| Supressões autorizadas em MG (IEF) | `mg-supressao` | 19.066.824 | — |  | sim |
| UCs estaduais de MG (IEF) | `mg-ucs-estaduais` | 19.066.824 | — |  | sim |
| UCs municipais de MG (IEF) | `mg-ucs-municipais` | 19.066.824 | — |  | sim |
| Usos insignificantes de MG (IGAM) | `mg-uso-insignificante` | 19.066.824 | — |  | sim |
| Risco à erosão (ZEE-MG) | `mg-zee-risco-erosao` | 19.066.824 | — |  | sim |
| Zonas ecológico-econômicas (ZEE-MG) | `mg-zee-zonas` | 19.066.824 | — |  | sim |
| Microrregiões (IBGE, 1989) | `microrregioes` | 19.066.824 | — |  | sim |
| Evapotranspiração do ano (MODIS, 500 m) | `modis-evapotranspiracao` | 19.066.824 | — |  | sim |
| Municípios (IBGE) | `municipios` | 19.066.824 | — |  | sim |
| Municípios costeiros (IBGE) | `municipios-costeiros` | 19.066.824 | — |  | sim |
| Normais climatológicas em mapa (CHELSA) | `normais-mapa` | 19.066.824 | — |  | sim |
| Propriedades do solo a 30 m (OpenLandMap) | `olm-solo` | 19.066.824 | — |  | sim |
| Chuva agora (PARDIG) | `pardig-agora` | 19.066.824 | — |  | sim |
| Pastagens 2000–2024 (Global Pasture Watch) | `pastagens-gpw` | 19.066.824 | — |  | sim |
| Portos e terminais (ANTAQ) | `portos` | 19.066.824 | — |  | sim |
| Geada, temperatura do solo e graus-dia (NASA POWER) | `power-agro` | 19.066.824 | — |  | sim |
| Evapotranspiração (NASA POWER) | `power-evapotranspiracao` | 19.066.824 | — |  | sim |
| Umidade do solo nas raízes (NASA POWER) | `power-umidade` | 19.066.824 | — |  | sim |
| Regiões metropolitanas e RIDEs (IBGE) | `recorte-metropolitano` | 19.066.824 | — |  | sim |
| Regiões geográficas imediatas (IBGE) | `regioes-imediatas` | 19.066.824 | — |  | sim |
| Regiões geográficas intermediárias (IBGE) | `regioes-intermediarias` | 19.066.824 | — |  | sim |
| Risco de fogo (INPE) | `risco-fogo` | 19.066.824 | — |  | sim |
| Rodovias e estradas (IBGE BC250) | `rodovias` | 19.066.824 | — |  | sim |
| Semiárido (IBGE) | `semiarido` | 19.066.824 | — |  | sim |
| Levantamentos aerogeofísicos (SGB) | `sgb-aerolevantamentos` | 19.066.824 | — |  | sim |
| Bacias sedimentares (SGB) | `sgb-bacias` | 19.066.824 | — |  | sim |
| Cartas de anomalias (SGB) | `sgb-cartas-anomalia` | 19.066.824 | — |  | sim |
| Ocorrências fossilíferas (SGB) | `sgb-fosseis` | 19.066.824 | — |  | sim |
| Mapas de gama e magnetometria do Brasil (SGB) | `sgb-gama-magneto` | 19.066.824 | — |  | sim |
| Geocronologia (SGB) | `sgb-geocronologia` | 19.066.824 | — |  | sim |
| Geodiversidade (SGB) | `sgb-geodiversidade` | 19.066.824 | — |  | sim |
| Estações gravimétricas (SGB) | `sgb-gravimetria` | 19.066.824 | — |  | sim |
| Levantamentos hiperespectrais (SGB) | `sgb-hiperespectral` | 19.066.824 | — |  | sim |
| Estações magnetotelúricas (SGB) | `sgb-magnetotelurico` | 19.066.824 | — |  | sim |
| Petrografia (SGB) | `sgb-petrografia` | 19.066.824 | — |  | sim |
| Ocorrências minerais (SGB) | `sgb-recursos-minerais` | 19.066.824 | — |  | sim |
| Áreas de risco geológico (SGB) | `sgb-risco` | 19.066.824 | — |  | sim |
| Sismos (SGB, 1720 a 2013) | `sgb-sismos` | 19.066.824 | — |  | sim |
| Bacias suscetíveis a corrida de massa (SGB) | `sgb-suscet-corrida` | 19.066.824 | — |  | sim |
| Bacias suscetíveis a enxurrada (SGB) | `sgb-suscet-enxurrada` | 19.066.824 | — |  | sim |
| Glebas públicas (SIGEF, INCRA) | `sigef-glebas` | 19.066.824 | — |  | sim |
| Propriedades do solo a 250 m (SoilGrids) | `soilgrids-solo` | 19.066.824 | — |  | sim |
| Radiação solar (NASA POWER) | `sol-radiacao` | 19.066.824 | — |  | sim |
| Propriedades hídricas do solo (HYBRAS) | `solo-hybras` | 19.066.824 | — |  | sim |
| Pontos de solo: análises de laboratório (SoilData) | `solo-pontos` | 19.066.824 | — |  | sim |
| Subdistritos (IBGE, 2022) | `subdistritos` | 19.066.824 | — |  | sim |
| Subestações de energia (IBGE BC250) | `subestacoes` | 19.066.824 | — |  | sim |
| Temperatura prevista (Open-Meteo) | `temperatura-prevista` | 19.066.824 | — |  | sim |
| Unidades de conservação (CNUC) | `ucs` | 19.066.824 | — |  | sim |
| UCs federais (CNUC) | `ucs-federais` | 19.066.824 | — |  | sim |
| Vazão de referência dos rios (UFRGS) | `vazao-referencia` | 19.066.824 | — |  | sim |
| Vento a 50 m (NASA POWER) | `vento-50m` | 19.066.824 | — |  | sim |
| ZEE do Distrito Federal (subzonas) | `zee-df` | 19.066.824 | — |  | sim |
| ZEE do Paraná (zonas) | `zee-pr` | 19.066.824 | — |  | sim |
| ZEE do Litoral do Paraná | `zee-pr-litoral` | 19.066.824 | — |  | sim |
| ZSEE de Rondônia (subzonas) | `zee-ro` | 19.066.824 | — |  | sim |
| ZEE Costeiro de Sergipe (marítimo) | `zee-se-maritimo` | 19.066.824 | — |  | sim |
