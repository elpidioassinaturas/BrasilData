//! As janelas dos comandos (`commands[].form` do `plugin.json`, opengeos/RustGIS#1723): o
//! botão de um comando com janela a abre, e o **Executar** dela roda o comando com os valores
//! dos campos.
//!
//! - **O que a janela manda:** um campo de texto deixado vazio pode chegar como `""`, e uma
//!   escolha chega como o texto dela ("setembro", "Folha A4"). [`normalizar`] tira os vazios e
//!   troca cada escolha pelo valor que o comando já aceita de um script (`9`, `"a4"`), de modo
//!   que um script e a janela dão no mesmo. Um valor que não é uma escolha passa como veio.
//! - **O que a janela mostra:** o `report` da resposta. [`com_relato`] o acrescenta com os avisos
//!   que o comando deu, para que a janela não mostre o JSON da resposta.
//!
//! As escolhas daqui são as do `scripts/gerar.py`; o teste [`tests::conhece_todas_as_escolhas`]
//! confere, no `plugin.json`, que cada uma é conhecida.

use serde_json::{Value, json};

use crate::risco_fogo::NOMES_DOS_MESES;
use crate::tempo::{ESCOLHAS_DETERMINISTICOS, ESCOLHAS_ENSEMBLES, ESCOLHAS_MEDIDAS, ESCOLHAS_TEMPERATURAS};

/// A escolha da radiação solar que pede a média do ano (o comando sem `mes`).
pub const MEDIA_DO_ANO: &str = "média do ano";

/// As escolhas do sistema da grade e o `crs` de cada uma.
pub const SISTEMAS: [(&str, &str); 3] = [
    ("Automático: UTM do fuso, ou Albers se a área passa de um fuso", "automatico"),
    ("Albers do IBGE (EPSG:10857)", "albers"),
    ("Policônica do Brasil (EPSG:5880)", "policonica"),
];

/// As escolhas do formato do layout e o `perfil` de cada uma.
pub const PERFIS: [(&str, &str); 8] = [
    ("Folha A4", "a4"),
    ("Folha A3", "a3"),
    ("Folha A2", "a2"),
    ("Figura de 1 coluna (90 mm)", "figure-1col"),
    ("Figura de 1,5 coluna (140 mm)", "figure-1.5col"),
    ("Figura de 2 colunas (190 mm)", "figure-2col"),
    ("Tese: página inteira (160 × 225 mm)", "thesis-full"),
    ("Tese: meia página (160 × 110 mm)", "thesis-half"),
];

/// As escolhas da orientação da folha e a `orientacao` de cada uma.
pub const ORIENTACOES: [(&str, &str); 3] =
    [("Automática: a que der o mapa maior", "automatica"), ("Retrato (em pé)", "retrato"), ("Paisagem (deitada)", "paisagem")];

/// As escolhas do que trazer da CTrees e a `camada` de cada uma.
pub const CAMADAS_CTREES: [(&str, &str); 2] = [("Biomassa (Mg/ha)", "biomassa"), ("Incerteza: erro-padrão (Mg/ha)", "incerteza")];

/// As escolhas do indicador do GDO e o `indicador` de cada uma.
pub const INDICADORES_GDO: [(&str, &str); 6] = [
    ("Anomalia da umidade do solo", "umidade"),
    ("Anomalia da vegetação (fAPAR)", "vegetacao"),
    ("SPI de 1 mês (CHIRPS)", "spi1"),
    ("SPI de 3 meses (CHIRPS)", "spi3"),
    ("SPI de 6 meses (CHIRPS)", "spi6"),
    ("SPI de 12 meses (CHIRPS)", "spi12"),
];

/// As escolhas do que a previsão do BAM traz e a `variavel` de cada uma.
pub const VARIAVEIS_BAM: [(&str, &str); 2] = [("Chuva somada (mm)", "chuva"), ("Temperatura média (°C)", "temperatura")];

/// Os modelos da previsão em GRIB e o `modelo` de cada um.
pub const MODELOS_GRIB: [(&str, &str); 2] =
    [("BAM, do CPTEC/INPE (20 km, até 10 dias)", "bam"), ("GFS, da NOAA (28 km, até 16 dias)", "gfs")];

/// As escolhas do indicador de seca do GRACE e o `indicador` de cada uma.
pub const INDICADORES_GRACE: [(&str, &str); 3] =
    [("Umidade na zona das raízes (1 m)", "raizes"), ("Água subterrânea", "subterranea"), ("Umidade na superfície do solo", "superficie")];

/// As escolhas do estilo da folha e o `estilo` de cada uma.
pub const ESTILOS: [(&str, &str); 6] = [
    ("Clássico", "classic"),
    ("Faixa", "banner"),
    ("Painel", "panel"),
    ("Editorial", "editorial"),
    ("Modular", "modular"),
    ("Pôster", "poster"),
];

/// As escolhas das cores da situação do DIST-S1 e a `paleta` de cada uma.
pub const PALETAS: [(&str, &str); 2] = [("A do BrasilData: etapa e confiança", "brasildata"), ("A oficial da OPERA", "oficial")];

/// As polarizações do radar do Sentinel-1 da OPERA (o comando `radar`) e a `polarizacao` de cada uma.
pub const POLARIZACOES_OPERA: [(&str, &str); 3] =
    [("VV: rugosidade e umidade do solo", "VV"), ("VH: volume da vegetação", "VH"), ("Razão VH/VV: vegetação e solo exposto", "razao")];

/// As polarizações do NISAR (o comando `nisar`) e a `polarizacao` de cada uma.
pub const POLARIZACOES_NISAR: [(&str, &str); 3] =
    [("HH: troncos, solo e construções", "HH"), ("HV: volume da vegetação", "HV"), ("Razão HV/HH: vegetação, solo e cidade", "razao")];

/// As camadas do DIST-S1 (o comando `dist`) e a `camada` de cada uma.
pub const CAMADAS_DIST: [(&str, &str); 4] = [
    ("Situação: etapa e confiança do alerta", "situacao"),
    ("Data: dias desde a primeira detecção", "data"),
    ("Confiança do alerta", "confianca"),
    ("Intensidade da perturbação", "intensidade"),
];

/// As escolhas do comando `enderecos` e o `tipo` de cada uma.
pub const TIPOS_ENDERECOS: [(&str, &str); 2] =
    [("Endereços do Censo 2022 (IBGE, CNEFE)", "enderecos"), ("Lugares: comércio, serviços e pontos de interesse (Overture)", "lugares")];

/// As escolhas da fonte dos comandos `linhas-energia` e `subestacoes` e a `fonte` de cada uma.
pub const FONTES_ENERGIA: [(&str, &str); 2] = [("IBGE (BC250 2025)", "ibge"), ("OpenStreetMap, pelo Overture Maps (mais completa)", "osm")];

/// As escolhas da fonte do comando `prodes` e a `fonte` de cada uma.
pub const FONTES_DESMATAMENTO: [(&str, &str); 2] =
    [("PRODES, do INPE (polígonos por bioma)", "prodes"), ("Global Forest Watch (perda de árvores a 30 m)", "gfw")];

/// Os períodos dos focos de calor do INPE e o `periodo` de cada um.
pub const PERIODOS_FOCOS: [(&str, &str); 3] = [("Últimas 48 horas", "48h"), ("Últimos 7 dias", "7d"), ("Mês corrente", "mes")];

/// Os temas do comando `indicadores-data-commons` e o `tema` de cada um.
pub const TEMAS_DATA_COMMONS: [(&str, &str); 6] = [
    ("Autos de infração ambiental (IBAMA)", "ibama"),
    ("Conectividade (Anatel)", "anatel"),
    ("Prefeitos e vereadores eleitos em 2024 (TSE)", "eleitos"),
    ("Mortes violentas (SIM, Ipeadata)", "violencia"),
    ("Religião e alfabetização (Censo 2022)", "religiao"),
    ("Os cinco de uma vez", "todos"),
];

/// O "Colorir por" dos poços do SIAGAS (o comando `sgb-siagas`) e a `cor` de cada um.
pub const CORES_SIAGAS: [(&str, &str); 5] = [
    ("Situação do poço", "situacao"),
    ("pH", "ph"),
    ("Condutividade elétrica", "condutividade"),
    ("Vazão específica", "vazao"),
    ("Profundidade", "profundidade"),
];

/// O "Colorir por" dos poços outorgados (o comando `ana-outorgas-pocos`) e a `cor` de cada um.
pub const CORES_OUTORGAS: [(&str, &str); 4] =
    [("Finalidade do uso", "finalidade"), ("Situação da outorga", "situacao"), ("Vazão média", "vazao"), ("Nitrato", "nitrato")];

/// As escolhas do comando `deter` e o `bioma` de cada uma.
pub const BIOMAS_DETER: [(&str, &str); 2] = [("Amazônia Legal", "amazonia"), ("Cerrado", "cerrado")];

/// As escolhas do comando `anp-dutos` e o `tipo` de cada uma.
pub const TIPOS_DUTOS: [(&str, &str); 2] = [("Gasodutos", "gasodutos"), ("Oleodutos", "oleodutos")];

/// As escolhas do comando `mg-ucs` e o `gestao` de cada uma.
pub const GESTOES_UCS_MG: [(&str, &str); 2] = [("Estaduais", "estaduais"), ("Municipais", "municipais")];

/// As escolhas do comando `sgb-suscet-bacias` e o `processo` de cada uma.
pub const PROCESSOS_DAS_BACIAS: [(&str, &str); 2] = [("Enxurrada", "enxurrada"), ("Corrida de massa", "corrida")];

/// Os tipos de usina da ANEEL (o comando `aneel-usinas`) e o `tipo` de cada um.
pub const TIPOS_USINAS: [(&str, &str); 6] = [
    ("Hidrelétricas (UHE)", "uhe"),
    ("Pequenas centrais hidrelétricas (PCH)", "pch"),
    ("Centrais geradoras hidrelétricas (CGH)", "cgh"),
    ("Eólicas (EOL)", "eol"),
    ("Solares fotovoltaicas (UFV)", "ufv"),
    ("Termelétricas (UTE)", "ute"),
];

/// O que o comando `icesat2` traz e a `variavel` de cada escolha.
pub const VARIAVEIS_ICESAT2: [(&str, &str); 2] =
    [("Altura do dossel (h_canopy)", "dossel"), ("Altitude do terreno (h_te_best_fit)", "terreno")];

/// Os biomas do PRODES (o comando `prodes`) e o `bioma` de cada um.
pub const BIOMAS_PRODES: [(&str, &str); 6] = [
    ("Amazônia Legal", "amazonia"),
    ("Cerrado", "cerrado"),
    ("Caatinga", "caatinga"),
    ("Mata Atlântica", "mata-atlantica"),
    ("Pantanal", "pantanal"),
    ("Pampa", "pampa"),
];

/// As polarizações do radar de 10 m.
pub const POLARIZACOES: [(&str, &str); 2] = [("VV: solo, água e construções", "VV"), ("VH: volume da vegetação", "VH")];

/// As escolhas do que cada cor do radar em 3 meses mostra e a `polarizacao` de cada uma.
pub const MEDIDAS_DO_RADAR: [(&str, &str); 3] =
    [("VH: volume da vegetação", "VH"), ("VV: solo, água e construções", "VV"), ("RVI: índice de vegetação do radar", "RVI")];

/// As escolhas dos meses do radar em 3 meses e o `periodo` de cada uma.
pub const PERIODOS_DO_RADAR: [(&str, &str); 5] = [
    ("Safra de verão: out, dez e fev", "safra-verao"),
    ("Safra e safrinha: nov, jan e abr", "safra-safrinha"),
    ("Seca e chuva: ago, dez e abr", "seca-chuva"),
    ("Os 3 últimos meses completos", "ultimos-3"),
    ("Os meses do campo Meses", "meses"),
];

/// As escolhas do modelo do GEM-15 e o `modelo` de cada uma.
pub const MODELOS_GEM15: [(&str, &str); 3] = [
    ("Terreno nu (DTM)", "dtm"),
    ("Superfície, com vegetação e construções (DSM)", "dsm"),
    ("Altura acima do terreno (DSM menos DTM)", "altura"),
];

/// As escolhas do satélite do cubo do INPE e o `satelite` de cada uma.
pub const SATELITES_BDC: [(&str, &str); 4] = [
    ("Sentinel-2 (10 m, desde 2017)", "sentinel-2"),
    ("Landsat (30 m, desde 1990)", "landsat"),
    ("CBERS-4 WFI (64 m, desde 2016)", "cbers-4"),
    ("MODIS (250 m, desde 2000)", "modis"),
];

/// As escolhas do satélite da imagem sem nuvens e o `satelite` de cada uma (sem o MODIS, que não
/// tem as bandas de cor no cubo).
pub const SATELITES_SEM_NUVENS: [(&str, &str); 3] = [
    ("Sentinel-2 (10 m, desde 2017)", "sentinel-2"),
    ("Landsat (30 m, desde 1990)", "landsat"),
    ("CBERS-4 WFI (64 m, desde 2016)", "cbers-4"),
];

/// As escolhas do satélite da imagem sem nuvens das cenas e o `satelite` de cada uma.
pub const SATELITES_DAS_CENAS: [(&str, &str); 3] = [
    ("Sentinel-2 L2A (10 m, desde 2018)", "sentinel-2"),
    ("Landsat Coleção 2 (30 m, desde 1985)", "landsat"),
    ("HLS: Landsat e Sentinel-2 da NASA (30 m, login Earthdata)", "hls"),
];

/// As escolhas da composição da imagem sem nuvens e a `composicao` de cada uma.
pub const COMPOSICOES: [(&str, &str); 2] =
    [("Cor verdadeira (vermelho, verde e azul)", "natural"), ("Falsa-cor (infravermelho, vermelho e verde)", "falsa-cor")];

/// As escolhas do índice do cubo do INPE e o `indice` de cada uma.
pub const INDICES_BDC: [(&str, &str); 2] = [("NDVI", "ndvi"), ("EVI", "evi")];

/// As escolhas do resumo das datas do cubo do INPE e a `estatistica` de cada uma.
pub const ESTATISTICAS_BDC: [(&str, &str); 4] =
    [("Média das datas", "media"), ("Máxima", "maxima"), ("Mínima", "minima"), ("Desvio-padrão", "desvio")];

/// As escolhas do turno da temperatura do JAXA e o `turno` de cada uma.
pub const TURNOS_JAXA: [(&str, &str); 2] = [("De dia (por volta das 10h30)", "dia"), ("À noite (por volta das 22h30)", "noite")];

/// As escolhas da medida da evapotranspiração do WaPOR e a `medida` de cada uma.
pub const MEDIDAS_WAPOR_ET: [(&str, &str); 4] = [
    ("Evapotranspiração real (com a interceptação)", "aeti"),
    ("Transpiração das plantas", "transpiracao"),
    ("Evaporação do solo", "evaporacao"),
    ("Interceptação pelas folhas", "interceptacao"),
];

/// As escolhas da medida da biomassa do WaPOR e a `medida` de cada uma.
pub const MEDIDAS_WAPOR_BIOMASSA: [(&str, &str); 3] = [
    ("Produção de biomassa (kg/ha, por ano)", "biomassa"),
    ("Produção primária líquida (gC/m², por mês)", "npp"),
    ("Produtividade da água (kg/m³, por ano)", "produtividade-agua"),
];

/// As escolhas do passo do tempo do WaPOR e o `passo` de cada uma.
pub const PASSOS_WAPOR: [(&str, &str); 3] = [("Ano", "ano"), ("Mês", "mes"), ("Decêndio (10 dias)", "decendio")];

/// As escolhas do decêndio e o `decendio` de cada uma (o número vem do [`normalizar`]).
pub const DECENDIOS: [(&str, &str); 3] = [("1º (dias 1 a 10)", "1"), ("2º (dias 11 a 20)", "2"), ("3º (do dia 21 ao fim do mês)", "3")];

/// As escolhas da cultura do GAEZ: o nome e a `cultura` de cada uma.
pub const CULTURAS_GAEZ: [(&str, &str); 24] = [
    ("Soja", "soja"),
    ("Milho", "milho"),
    ("Cana-de-açúcar", "cana"),
    ("Café", "cafe"),
    ("Feijão", "feijao"),
    ("Feijão-caupi", "feijao-caupi"),
    ("Arroz de sequeiro", "arroz-sequeiro"),
    ("Arroz de várzea", "arroz-irrigado"),
    ("Mandioca", "mandioca"),
    ("Trigo", "trigo"),
    ("Algodão", "algodao"),
    ("Sorgo", "sorgo"),
    ("Amendoim", "amendoim"),
    ("Girassol", "girassol"),
    ("Citros", "citros"),
    ("Banana", "banana"),
    ("Cacau", "cacau"),
    ("Dendê", "dende"),
    ("Macaúba", "macauba"),
    ("Seringueira", "seringueira"),
    ("Batata", "batata"),
    ("Tomate", "tomate"),
    ("Braquiária", "braquiaria"),
    ("Pastagem", "pastagem"),
];

/// As escolhas da medida da aptidão do GAEZ e a `medida` de cada uma.
pub const MEDIDAS_GAEZ: [(&str, &str); 4] = [
    ("Classe de aptidão", "classe"),
    ("Índice de aptidão (0 a 100)", "indice"),
    ("Rendimento atingível (kg/ha)", "rendimento"),
    ("Rendimento atingível na lavoura atual (kg/ha)", "rendimento-lavoura-atual"),
];

/// As escolhas do manejo do GAEZ e o `manejo` de cada uma.
pub const MANEJOS_GAEZ: [(&str, &str); 4] = [
    ("Sequeiro, insumo alto", "sequeiro-alto"),
    ("Sequeiro, insumo baixo", "sequeiro-baixo"),
    ("Irrigado, insumo alto", "irrigado-alto"),
    ("Irrigado, insumo baixo", "irrigado-baixo"),
];

/// As escolhas do período do GAEZ e o `periodo` de cada uma.
pub const PERIODOS_GAEZ: [(&str, &str); 6] = [
    ("2001 a 2020 (1 km)", "2001-2020"),
    ("1981 a 2000 (1 km)", "1981-2000"),
    ("2021 a 2040 (futuro, 9 km)", "2021-2040"),
    ("2041 a 2060 (futuro, 9 km)", "2041-2060"),
    ("2061 a 2080 (futuro, 9 km)", "2061-2080"),
    ("2081 a 2100 (futuro, 9 km)", "2081-2100"),
];

/// As escolhas do cenário do GAEZ e o `cenario` de cada uma.
pub const CENARIOS_GAEZ: [(&str, &str); 3] =
    [("SSP3-7.0 (intermediário alto)", "ssp370"), ("SSP1-2.6 (emissões baixas)", "ssp126"), ("SSP5-8.5 (emissões muito altas)", "ssp585")];

/// As escolhas do indicador do clima agrícola do GAEZ e o `indicador` de cada uma.
pub const INDICADORES_GAEZ: [(&str, &str); 6] = [
    ("Clima de Köppen-Geiger", "koppen"),
    ("Período de crescimento (dias)", "periodo-crescimento"),
    ("Chuva / evapotranspiração potencial (P/PET, %)", "p-pet"),
    ("Temperatura média anual (°C)", "temperatura"),
    ("Chuva anual (mm)", "chuva"),
    ("Dias com mínima abaixo de 0 °C", "dias-geada"),
];

/// As escolhas da espécie do GLW4 e a `especie` de cada uma.
pub const ESPECIES_GLW: [(&str, &str); 6] = [
    ("Bovinos", "bovinos"),
    ("Búfalos", "bufalos"),
    ("Suínos", "suinos"),
    ("Galinhas", "galinhas"),
    ("Caprinos", "caprinos"),
    ("Ovinos", "ovinos"),
];

/// As escolhas das células do GLWD v2 e as `celulas` de cada uma.
pub const CELULAS_GLWD: [(&str, &str); 2] = [("Mais de 50% de área úmida", "mais-de-50"), ("Qualquer área úmida", "qualquer")];

/// As escolhas do período do clima agrícola do GAEZ e o `periodo` de cada uma.
pub const PERIODOS_CLIMA_GAEZ: [(&str, &str); 2] = [("2001 a 2020", "2001-2020"), ("1981 a 2000", "1981-2000")];

/// As escolhas da qualidade do solo do GAEZ e a `qualidade` de cada uma.
pub const QUALIDADES_GAEZ: [(&str, &str); 8] = [
    ("A que mais limita", "limitante"),
    ("Disponibilidade de nutrientes", "nutrientes"),
    ("Retenção de nutrientes", "retencao"),
    ("Condições de enraizamento", "enraizamento"),
    ("Oxigênio para as raízes", "oxigenio"),
    ("Sais e sódio", "sais"),
    ("Calcário e gesso", "cal-gesso"),
    ("Trabalhabilidade", "trabalhabilidade"),
];

/// As escolhas do insumo da qualidade do solo do GAEZ e o `insumo` de cada uma.
pub const INSUMOS_GAEZ: [(&str, &str); 2] =
    [("Insumo alto (adubação, calagem e máquinas)", "alto"), ("Insumo baixo (sem adubação)", "baixo")];

/// As escolhas da propriedade do solo do OpenLandMap e a `propriedade` de cada uma.
pub const PROPRIEDADES_OLM: [(&str, &str); 7] = [
    ("Carbono orgânico (g/kg)", "carbono"),
    ("Densidade de carbono (kg/m³)", "densidade-carbono"),
    ("pH em água", "ph"),
    ("Densidade do solo (g/cm³)", "densidade"),
    ("Argila (%)", "argila"),
    ("Areia (%)", "areia"),
    ("Silte (%)", "silte"),
];

/// As escolhas da propriedade do solo do SoilGrids e a `propriedade` de cada uma.
pub const PROPRIEDADES_SOILGRIDS: [(&str, &str); 14] = [
    ("Argila (%)", "argila"),
    ("Areia (%)", "areia"),
    ("Silte (%)", "silte"),
    ("Carbono orgânico (g/kg)", "carbono"),
    ("Densidade de carbono (kg/m³)", "densidade-carbono"),
    ("Estoque de carbono, 0 a 30 cm (t/ha)", "estoque-carbono"),
    ("pH em água", "ph"),
    ("CTC a pH 7 (cmolc/kg)", "ctc"),
    ("Nitrogênio total (g/kg)", "nitrogenio"),
    ("Densidade do solo (g/cm³)", "densidade"),
    ("Fragmentos grossos (% do volume)", "cascalho"),
    ("Água retida a 10 kPa (% do volume)", "agua-10kpa"),
    ("Água retida a 33 kPa, capacidade de campo (% do volume)", "agua-33kpa"),
    ("Água retida a 1500 kPa, ponto de murcha (% do volume)", "agua-1500kpa"),
];

/// As escolhas da profundidade do SoilGrids e a `profundidade` de cada uma.
pub const PROFUNDIDADES_SOILGRIDS: [(&str, &str); 6] = [
    ("0 a 5 cm", "0-5"),
    ("5 a 15 cm", "5-15"),
    ("15 a 30 cm", "15-30"),
    ("30 a 60 cm", "30-60"),
    ("60 a 100 cm", "60-100"),
    ("100 a 200 cm", "100-200"),
];

/// As escolhas da estatística do SoilGrids e a `estatistica` de cada uma.
pub const ESTATISTICAS_SOILGRIDS: [(&str, &str); 5] = [
    ("Média", "media"),
    ("Mediana", "mediana"),
    ("Quantil de 5% (o valor baixo provável)", "q05"),
    ("Quantil de 95% (o valor alto provável)", "q95"),
    ("Incerteza (intervalo de 90% pela mediana)", "incerteza"),
];

/// As escolhas da profundidade e a `profundidade` de cada uma.
pub const PROFUNDIDADES_OLM: [(&str, &str); 3] = [("0 a 30 cm", "0-30"), ("30 a 60 cm", "30-60"), ("60 a 100 cm", "60-100")];

/// As escolhas do período e o `periodo` de cada um.
pub const PERIODOS_OLM: [(&str, &str); 5] = [
    ("2020 a 2022", "2020-2022"),
    ("2015 a 2020 (só carbono e pH)", "2015-2020"),
    ("2010 a 2015 (só carbono e pH)", "2010-2015"),
    ("2005 a 2010 (só carbono e pH)", "2005-2010"),
    ("2000 a 2005 (só carbono e pH)", "2000-2005"),
];

/// As escolhas da variável do relevo do GEDTM30 e a `variavel` de cada uma.
pub const VARIAVEIS_GEDTM: [(&str, &str); 16] = [
    ("Elevação do terreno (m)", "elevacao"),
    ("Declividade (graus)", "declividade"),
    ("Índice topográfico de umidade (TWI)", "twi"),
    ("Diferença da elevação média em volta (m)", "dfme"),
    ("Rugosidade do terreno (graus)", "rugosidade"),
    ("Curvatura mínima", "curvatura-minima"),
    ("Curvatura máxima", "curvatura-maxima"),
    ("Curvatura de perfil", "curvatura-perfil"),
    ("Curvatura tangencial", "curvatura-tangencial"),
    ("Curvatura anelar (240 m ou mais)", "curvatura-anelar"),
    ("Índice de forma (480 m ou mais)", "indice-forma"),
    ("Abertura positiva (graus, 480 m ou mais)", "abertura-positiva"),
    ("Abertura negativa (graus, 480 m ou mais)", "abertura-negativa"),
    ("Sombreamento", "sombreamento"),
    ("Geomorfons (formas do relevo)", "geomorfons"),
    ("Fator LS (erosão)", "fator-ls"),
];

/// As escolhas da escala do GEDTM30 e a `escala` de cada uma (em metros).
pub const ESCALAS_GEDTM: [(&str, &str); 6] =
    [("30 m", "30"), ("60 m", "60"), ("120 m", "120"), ("240 m", "240"), ("480 m", "480"), ("960 m", "960")];

/// As escolhas do período do metano (a janela) e o valor de cada uma ("2023" ou "2023-03").
pub const PERIODOS_METANO: [(&str, &str); 13] = [
    ("média de 2023", "2023"),
    ("janeiro de 2023", "2023-01"),
    ("fevereiro de 2023", "2023-02"),
    ("março de 2023", "2023-03"),
    ("abril de 2023", "2023-04"),
    ("maio de 2023", "2023-05"),
    ("junho de 2023", "2023-06"),
    ("julho de 2023", "2023-07"),
    ("agosto de 2023", "2023-08"),
    ("setembro de 2023", "2023-09"),
    ("outubro de 2023", "2023-10"),
    ("novembro de 2023", "2023-11"),
    ("dezembro de 2023", "2023-12"),
];

/// As escolhas do limite de nuvem das cenas do EMIT, em %.
pub const NUVENS_EMIT: [(&str, &str); 4] = [("até 10%", "10"), ("até 30%", "30"), ("até 50%", "50"), ("todas as cenas", "100")];

/// As frações da cobertura do EMIT (o comando `emit-cobertura`) e a `fracao` de cada uma.
pub const FRACOES_EMIT: [(&str, &str); 4] = [
    ("Solo exposto", "solo"),
    ("Vegetação verde (fotossintética)", "verde"),
    ("Vegetação seca e palha (não fotossintética)", "seca"),
    ("As três em cores (solo, verde, seca)", "cores"),
];

/// As camadas do metano do EMIT (o comando `emit-metano`) e a `camada` de cada uma.
pub const CAMADAS_METANO_EMIT: [(&str, &str); 2] =
    [("Plumas confirmadas (contornos, todas as datas)", "plumas"), ("Realce do metano de uma passagem (ppm·m)", "realce")];

/// As escolhas da camada da água superficial do JRC e o `camada` de cada uma.
pub const CAMADAS_AGUA: [(&str, &str); 5] = [
    ("Ocorrência (% dos meses com água, 1984–2024)", "ocorrencia"),
    ("Recorrência (% dos anos em que a água voltou)", "recorrencia"),
    ("Meses com água em 2024", "sazonalidade"),
    ("Mudança da ocorrência (1984–1999 a 2000–2024)", "mudanca"),
    ("Transições (permanente, sazonal, nova, perdida...)", "transicoes"),
];

/// As escolhas da vazão de referência dos rios e a `vazao` de cada uma.
pub const VAZOES: [(&str, &str); 2] = [("Q95 (a vazão superada em 95% do tempo)", "q95"), ("Vazão média de longo termo", "media")];

/// As escolhas do tempo de retorno da inundação do GloFAS e o `retorno` de cada uma.
pub const RETORNOS_GLOFAS: [(&str, &str); 7] = [
    ("10 anos", "10"),
    ("20 anos", "20"),
    ("50 anos", "50"),
    ("75 anos", "75"),
    ("100 anos", "100"),
    ("200 anos", "200"),
    ("500 anos", "500"),
];

/// As escolhas do tema dos setores censitários e o `tema` de cada uma.
pub const FONTES_ESTACOES: [(&str, &str); 2] =
    [("Chuva agora (CEMADEN)", "cemaden"), ("Médias e série mensal, 2000 a 2024 (INMET)", "inmet")];
pub const TEMAS_SAUDE: [(&str, &str); 11] = {
    let (a, n) = (&crate::consulta::AGENTES, &crate::contagem::NASCIMENTOS);
    [
        ("Nascimentos, óbitos e leitos (DATASUS)", "retrato"),
        ("Óbitos por causa (SIM)", "obitos"),
        (n[0].0, n[0].1),
        (n[1].0, n[1].1),
        (n[2].0, n[2].1),
        (n[3].0, n[3].1),
        (a[0].0, a[0].1),
        (a[1].0, a[1].1),
        (a[2].0, a[2].1),
        (a[3].0, a[3].1),
        (a[4].0, a[4].1),
    ]
};
/// As causas do SIM, sem as faixas da CID-10.
pub const CAUSAS_DE_OBITO: [(&str, &str); 15] = {
    let mut out = [("", ""); 15];
    let mut i = 0;
    while i < 15 {
        out[i] = (crate::contagem::CAUSAS[i].0, crate::contagem::CAUSAS[i].1);
        i += 1;
    }
    out
};
/// Os gases do SEEG: o retrato de sempre, com todos, ou um só.
pub const GASES_SEEG: [(&str, &str); 5] = {
    let g = &crate::contagem::GASES;
    [("Todos, em 2025 (retrato)", "retrato"), g[0], g[1], g[2], g[3]]
};
/// Os indicadores do censo-municipios: os de sempre (2022 e 2017) e os da amostra de 2010.
pub const INDICADORES_2010: [(&str, &str); 7] = {
    let i = &crate::consulta::INDICADORES;
    [
        ("População de 2022 e agropecuária de 2017", "atual"),
        (i[0].rotulo, i[0].id),
        (i[1].rotulo, i[1].id),
        (i[2].rotulo, i[2].id),
        (i[3].rotulo, i[3].id),
        (i[4].rotulo, i[4].id),
        (i[5].rotulo, i[5].id),
    ]
};
pub const TEMAS_SETORES: [(&str, &str); 9] = [
    ("Pessoas e domicílios", "basico"),
    ("Água da rede geral (%)", "agua"),
    ("Esgoto na rede geral ou pluvial (%)", "esgoto"),
    ("Lixo coletado no domicílio (%)", "lixo"),
    ("Alfabetização de 15 anos ou mais (%)", "alfabetizacao"),
    ("Pretos e pardos (%)", "negros"),
    ("Crianças de 0 a 14 anos (%)", "criancas"),
    ("Pessoas de 60 anos ou mais (%)", "idosos"),
    ("Renda média do responsável (R$, só no desktop)", "renda"),
];

/// As escolhas da camada do GHSL e o `camada` de cada uma.
pub const CAMADAS_GHSL: [(&str, &str); 4] = [
    ("População (habitantes por km²)", "populacao"),
    ("Área construída (% da célula)", "construido"),
    ("Altura das construções (2018)", "altura"),
    ("Grau de urbanização (classes da ONU)", "urbanizacao"),
];

/// As escolhas da camada das pastagens do Global Pasture Watch e o `camada` de cada uma.
pub const CAMADAS_GPW: [(&str, &str); 3] = [
    ("Classe dominante (cultivada, natural, arbustiva)", "classe"),
    ("Probabilidade de pastagem cultivada", "cultivada"),
    ("Probabilidade de pastagem natural ou seminatural", "natural"),
];

/// As escolhas do tipo de estabelecimento da agroindústria e o `tipo` de cada um.
pub const TIPOS_AGRO: [(&str, &str); 4] = [
    ("Silos e armazéns de grãos (CONAB)", "silos"),
    ("Frigoríficos e laticínios federais (SIF)", "frigorificos-sif"),
    ("Frigoríficos e laticínios estaduais e municipais (SISBI)", "frigorificos-sisbi"),
    ("Usinas de açúcar e etanol (ANP)", "usinas"),
];

/// As escolhas da camada da hidrografia da FBDS e o `camada` de cada uma.
pub const CAMADAS_FBDS: [(&str, &str); 7] = [
    ("Hidrografia: rios, massas d'água e nascentes", "hidrografia"),
    ("Rios de margem simples (linhas)", "rios-simples"),
    ("Rios de margem dupla (polígonos)", "rios-duplos"),
    ("Massas d'água", "massas"),
    ("Nascentes", "nascentes"),
    ("APP dos cursos d'água e nascentes", "app"),
    ("Uso do solo na APP", "app-uso"),
];

/// As escolhas do ano do WorldCover e o `ano` de cada uma.
pub const ANOS_WORLDCOVER: [(&str, &str); 7] = [
    ("2021 (os dois)", "2021"),
    ("2020 (os dois)", "2020"),
    ("2023 (só Esri)", "2023"),
    ("2022 (só Esri)", "2022"),
    ("2019 (só Esri)", "2019"),
    ("2018 (só Esri)", "2018"),
    ("2017 (só Esri)", "2017"),
];

/// As escolhas do mapa de cobertura a 10 m e a `fonte` de cada uma.
pub const FONTES_COBERTURA_10M: [(&str, &str); 2] =
    [("ESA WorldCover (2020 e 2021)", "esa"), ("Esri, Impact Observatory (2017 a 2023)", "esri")];

/// As escolhas do atributo dos pontos de solo e o `atributo` de cada uma.
pub const ATRIBUTOS_SOLO: [(&str, &str); 8] = [
    ("Argila (g/kg)", "argila"),
    ("Areia (g/kg)", "areia"),
    ("Silte (g/kg)", "silte"),
    ("Carbono orgânico (g/kg)", "carbono"),
    ("CTC (cmolc/kg)", "ctc"),
    ("pH", "ph"),
    ("Densidade do solo (g/cm³)", "densidade"),
    ("Classe do solo (ordem do SiBCS, um ponto por perfil)", "classe"),
];

/// As escolhas da profundidade dos pontos de solo, em cm.
pub const PROFUNDIDADES_SOLO: [(&str, &str); 5] = [("5 cm", "5"), ("10 cm", "10"), ("30 cm", "30"), ("50 cm", "50"), ("100 cm", "100")];

/// As escolhas da propriedade do HYBRAS e a `propriedade` de cada uma.
pub const PROPRIEDADES_HYBRAS: [(&str, &str); 6] = [
    ("Água disponível: retida a 33 kPa menos a 1.500 kPa (cm³/cm³)", "agua-disponivel"),
    ("Capacidade de campo: retida a 33 kPa (cm³/cm³)", "capacidade-de-campo"),
    ("Ponto de murcha: retida a 1.500 kPa (cm³/cm³)", "ponto-de-murcha"),
    ("Condutividade hidráulica saturada (cm/dia)", "ksat"),
    ("Densidade do solo (g/cm³)", "densidade"),
    ("Porosidade (cm³/cm³)", "porosidade"),
];

/// As escolhas do dado dos pontos de treino do MapBiomas Solo e o `dado` de cada uma.
pub const DADOS_MBSOLO: [(&str, &str); 5] = [
    ("Carbono orgânico: estoque de 0 a 30 cm (t/ha)", "carbono"),
    ("Argila (g/kg)", "argila"),
    ("Areia (g/kg)", "areia"),
    ("Silte (g/kg)", "silte"),
    ("Fração grossa: cascalho e calhaus (g/kg)", "fracao-grossa"),
];

/// As escolhas da profundidade da textura dos pontos de treino, em cm.
pub const PROFUNDIDADES_MBSOLO: [(&str, &str); 5] = [("5 cm", "5"), ("10 cm", "10"), ("30 cm", "30"), ("50 cm", "50"), ("90 cm", "90")];

/// As escolhas da escala da geologia do SGB e a `escala` de cada uma.
pub const ESCALAS_SGB: [(&str, &str); 6] = [
    ("1:1.000.000 (Brasil)", "1m"),
    ("Mapa do estado", "estado"),
    ("1:250.000", "250k"),
    ("1:100.000", "100k"),
    ("1:50.000", "50k"),
    ("1:25.000", "25k"),
];

/// Os produtos das cartas do Exército (BDGEx) e o valor de cada um.
pub const PRODUTOS_BDGEX: [(&str, &str); 4] = [
    ("Carta topográfica", "carta"),
    ("Curvas de nível", "curvas"),
    ("Carta-imagem", "carta-imagem"),
    ("Imagem RapidEye de 2013 (5 m, o Brasil todo)", "rapideye"),
];

/// As escalas das cartas do Exército e o valor de cada uma.
pub const ESCALAS_BDGEX: [(&str, &str); 5] = [
    ("Automática: na carta, a mais detalhada que houver", "auto"),
    ("1:25.000", "25"),
    ("1:50.000", "50"),
    ("1:100.000", "100"),
    ("1:250.000 (quase o Brasil todo)", "250"),
];

/// As variáveis do clima futuro (CHELSA) e o valor de cada uma.
pub const VARIAVEIS_CHELSA: [(&str, &str); 6] = [
    ("Temperatura média anual (°C)", "temperatura"),
    ("Temperatura máxima do mês mais quente (°C)", "temp-max"),
    ("Temperatura mínima do mês mais frio (°C)", "temp-min"),
    ("Chuva anual (mm)", "chuva"),
    ("Chuva do mês mais seco (mm)", "chuva-mes-seco"),
    ("Sazonalidade da chuva (%)", "sazonalidade-chuva"),
];

/// Os cenários do clima futuro e o valor de cada um.
pub const CENARIOS_CHELSA: [(&str, &str); 3] =
    [("SSP1-2.6: emissões baixas", "ssp126"), ("SSP3-7.0: emissões altas", "ssp370"), ("SSP5-8.5: emissões muito altas", "ssp585")];

/// Os períodos do clima futuro e o valor de cada um.
pub const PERIODOS_CHELSA: [(&str, &str); 3] = [("2011–2040", "2011-2040"), ("2041–2070", "2041-2070"), ("2071–2100", "2071-2100")];

/// Os modelos do clima futuro (ou a média deles) e o valor de cada um.
pub const MODELOS_CHELSA: [(&str, &str); 6] = [
    ("Média dos 5 modelos", "media"),
    ("GFDL-ESM4", "gfdl-esm4"),
    ("IPSL-CM6A-LR", "ipsl-cm6a-lr"),
    ("MPI-ESM1-2-HR", "mpi-esm1-2-hr"),
    ("MRI-ESM2-0", "mri-esm2-0"),
    ("UKESM1-0-LL", "ukesm1-0-ll"),
];

/// O que o mapa do clima futuro mostra e o valor de cada um.
pub const MEDIDAS_CHELSA: [(&str, &str); 3] =
    [("Mudança em relação a 1981–2010", "mudanca"), ("Valor no futuro", "futuro"), ("Valor em 1981–2010 (referência)", "referencia")];

/// As variáveis das normais em mapa (CHELSA) e o valor de cada uma.
pub const VARIAVEIS_NORMAIS: [(&str, &str); 8] = [
    ("Chuva (mm)", "chuva"),
    ("Temperatura média (°C)", "temperatura"),
    ("Temperatura máxima (°C)", "temp-max"),
    ("Temperatura mínima (°C)", "temp-min"),
    ("Umidade relativa do ar (%)", "umidade"),
    ("Evapotranspiração potencial (mm)", "evapotranspiracao"),
    ("Radiação solar (W/m²)", "radiacao"),
    ("Velocidade do vento (m/s)", "vento"),
];

/// O ano ou o mês das normais em mapa e o valor de cada um.
pub const MESES_NORMAIS: [(&str, &str); 13] = [
    ("Ano: total da chuva, extremos das temperaturas, média das outras", "ano"),
    ("Janeiro", "1"),
    ("Fevereiro", "2"),
    ("Março", "3"),
    ("Abril", "4"),
    ("Maio", "5"),
    ("Junho", "6"),
    ("Julho", "7"),
    ("Agosto", "8"),
    ("Setembro", "9"),
    ("Outubro", "10"),
    ("Novembro", "11"),
    ("Dezembro", "12"),
];

/// As escolhas do mapa de geofísica do Brasil do SGB e o `mapa` de cada uma.
pub const MAPAS_SGB: [(&str, &str); 2] =
    [("Ternário de gamaespectrometria (K, eTh, eU)", "ternario"), ("Amplitude do sinal analítico magnético", "magnetico")];

/// As abas da janela Sobre e a parte de cada uma (as de [`crate::PARTES_SOBRE`]).
pub const PARTES_SOBRE: [(&str, &str); 3] = [("Autoria", "autoria"), ("Fontes dos dados", "fontes"), ("Como contribuir", "contribuir")];

/// As escolhas de um parâmetro e o valor de cada uma.
type Escolhas = &'static [(&'static str, &'static str)];

/// As escolhas de texto de cada comando: (comando, parâmetro, escolhas e valores).
const TROCAS: &[(&str, &str, Escolhas)] = &[
    ("sobre", "parte", &PARTES_SOBRE),
    ("grade", "crs", &SISTEMAS),
    ("layout", "perfil", &PERFIS),
    ("layout", "orientacao", &ORIENTACOES),
    ("layout", "estilo", &ESTILOS),
    ("ctrees-biomassa", "camada", &CAMADAS_CTREES),
    ("gdo-seca", "indicador", &INDICADORES_GDO),
    ("grace-seca", "indicador", &INDICADORES_GRACE),
    ("bam-previsao", "modelo", &MODELOS_GRIB),
    ("bam-previsao", "variavel", &VARIAVEIS_BAM),
    ("radar", "polarizacao", &POLARIZACOES_OPERA),
    ("nisar", "polarizacao", &POLARIZACOES_NISAR),
    ("dist", "camada", &CAMADAS_DIST),
    ("dist", "paleta", &PALETAS),
    ("prodes", "fonte", &FONTES_DESMATAMENTO),
    ("enderecos", "tipo", &TIPOS_ENDERECOS),
    ("linhas-energia", "fonte", &FONTES_ENERGIA),
    ("subestacoes", "fonte", &FONTES_ENERGIA),
    ("prodes", "bioma", &BIOMAS_PRODES),
    ("inpe-focos", "periodo", &PERIODOS_FOCOS),
    ("aneel-usinas", "tipo", &TIPOS_USINAS),
    ("deter", "bioma", &BIOMAS_DETER),
    ("anp-dutos", "tipo", &TIPOS_DUTOS),
    ("mg-ucs", "gestao", &GESTOES_UCS_MG),
    ("sgb-suscet-bacias", "processo", &PROCESSOS_DAS_BACIAS),
    ("icesat2", "variavel", &VARIAVEIS_ICESAT2),
    ("indicadores-data-commons", "tema", &TEMAS_DATA_COMMONS),
    ("sgb-siagas", "cor", &CORES_SIAGAS),
    ("ana-outorgas-pocos", "cor", &CORES_OUTORGAS),
    ("radar-10m", "polarizacao", &POLARIZACOES),
    ("radar-3-meses", "polarizacao", &MEDIDAS_DO_RADAR),
    ("radar-3-meses", "periodo", &PERIODOS_DO_RADAR),
    ("gem15", "modelo", &MODELOS_GEM15),
    ("wapor-evapotranspiracao", "medida", &MEDIDAS_WAPOR_ET),
    ("wapor-evapotranspiracao", "passo", &PASSOS_WAPOR),
    ("wapor-evapotranspiracao", "decendio", &DECENDIOS),
    ("wapor-biomassa", "medida", &MEDIDAS_WAPOR_BIOMASSA),
    ("wapor-umidade", "decendio", &DECENDIOS),
    ("gaez-aptidao", "cultura", &CULTURAS_GAEZ),
    ("gaez-aptidao", "medida", &MEDIDAS_GAEZ),
    ("gaez-aptidao", "manejo", &MANEJOS_GAEZ),
    ("gaez-aptidao", "periodo", &PERIODOS_GAEZ),
    ("gaez-aptidao", "cenario", &CENARIOS_GAEZ),
    ("gaez-clima", "indicador", &INDICADORES_GAEZ),
    ("gaez-clima", "periodo", &PERIODOS_CLIMA_GAEZ),
    ("glw-rebanhos", "especie", &ESPECIES_GLW),
    ("glwd-areas-umidas", "celulas", &CELULAS_GLWD),
    ("gaez-qualidade-solo", "qualidade", &QUALIDADES_GAEZ),
    ("gaez-qualidade-solo", "insumo", &INSUMOS_GAEZ),
    ("olm-solo", "propriedade", &PROPRIEDADES_OLM),
    ("olm-solo", "profundidade", &PROFUNDIDADES_OLM),
    ("olm-solo", "periodo", &PERIODOS_OLM),
    ("soilgrids-solo", "propriedade", &PROPRIEDADES_SOILGRIDS),
    ("soilgrids-solo", "profundidade", &PROFUNDIDADES_SOILGRIDS),
    ("soilgrids-solo", "estatistica", &ESTATISTICAS_SOILGRIDS),
    ("gedtm-relevo", "variavel", &VARIAVEIS_GEDTM),
    ("gedtm-relevo", "escala", &ESCALAS_GEDTM),
    ("bdc-indice", "satelite", &SATELITES_BDC),
    ("bdc-indice", "indice", &INDICES_BDC),
    ("bdc-indice", "estatistica", &ESTATISTICAS_BDC),
    ("bdc-sem-nuvens", "satelite", &SATELITES_SEM_NUVENS),
    ("bdc-sem-nuvens", "composicao", &COMPOSICOES),
    ("cenas-sem-nuvens", "satelite", &SATELITES_DAS_CENAS),
    ("cenas-sem-nuvens", "composicao", &COMPOSICOES),
    ("jaxa-chuva", "estatistica", &ESTATISTICAS_BDC),
    ("jaxa-umidade", "estatistica", &ESTATISTICAS_BDC),
    ("jaxa-temperatura", "estatistica", &ESTATISTICAS_BDC),
    ("jaxa-temperatura", "turno", &TURNOS_JAXA),
    ("jaxa-evapotranspiracao", "estatistica", &ESTATISTICAS_BDC),
    ("jaxa-seca", "estatistica", &ESTATISTICAS_BDC),
    ("power-umidade", "medida", &crate::power::ESCOLHAS_MEDIDAS),
    ("power-evapotranspiracao", "medida", &crate::power::ESCOLHAS_MEDIDAS),
    ("power-agro", "variavel", &crate::power::ESCOLHAS_AGRO),
    ("power-agro", "medida", &crate::power::ESCOLHAS_MEDIDAS),
    ("chirps-mes", "fonte", &crate::imerg::ESCOLHAS_FONTES),
    ("chirps-mes", "medida", &crate::imerg::ESCOLHAS_MEDIDAS),
    ("era5-chuva", "resumo", &crate::era5::ESCOLHAS_RESUMOS),
    ("era5-temperatura", "tipo", &ESCOLHAS_TEMPERATURAS),
    ("chuva-prevista", "modelo", &ESCOLHAS_DETERMINISTICOS),
    ("temperatura-prevista", "modelo", &ESCOLHAS_DETERMINISTICOS),
    ("temperatura-prevista", "tipo", &ESCOLHAS_TEMPERATURAS),
    ("chuva-ensemble", "modelo", &ESCOLHAS_ENSEMBLES),
    ("chuva-ensemble", "medida", &ESCOLHAS_MEDIDAS),
    ("metano-tropomi", "periodo", &PERIODOS_METANO),
    ("emit-cenas", "nuvem", &NUVENS_EMIT),
    ("emit-cobertura", "fracao", &FRACOES_EMIT),
    ("emit-metano", "camada", &CAMADAS_METANO_EMIT),
    ("worldcover", "fonte", &FONTES_COBERTURA_10M),
    ("worldcover", "ano", &ANOS_WORLDCOVER),
    ("agua-superficial", "camada", &CAMADAS_AGUA),
    ("vazao-referencia", "vazao", &VAZOES),
    ("ghsl", "camada", &CAMADAS_GHSL),
    ("censo-setores", "tema", &TEMAS_SETORES),
    ("indicadores-saude", "tema", &TEMAS_SAUDE),
    ("indicadores-saude", "causa", &CAUSAS_DE_OBITO),
    ("indicadores-saude", "sexo", &crate::contagem::SEXOS),
    ("indicadores-saude", "idade", &crate::contagem::IDADES),
    ("indicadores-seeg", "gas", &GASES_SEEG),
    ("indicadores-seeg", "setor", &crate::contagem::SETORES),
    ("cemaden-chuva", "fonte", &FONTES_ESTACOES),
    ("censo-municipios", "indicador", &INDICADORES_2010),
    ("censo-municipios", "sexo", &crate::consulta::SEXOS),
    ("censo-municipios", "cor", &crate::consulta::CORES),
    ("censo-municipios", "situacao", &crate::consulta::SITUACOES),
    ("agroindustria", "tipo", &TIPOS_AGRO),
    ("fbds-hidrografia", "camada", &CAMADAS_FBDS),
    ("pastagens-gpw", "camada", &CAMADAS_GPW),
    ("inundacao-glofas", "retorno", &RETORNOS_GLOFAS),
    ("solo-pontos", "atributo", &ATRIBUTOS_SOLO),
    ("solo-pontos", "profundidade", &PROFUNDIDADES_SOLO),
    ("mapbiomas-solo-pontos", "dado", &DADOS_MBSOLO),
    ("mapbiomas-solo-pontos", "profundidade", &PROFUNDIDADES_MBSOLO),
    ("solo-hybras", "propriedade", &PROPRIEDADES_HYBRAS),
    ("solo-hybras", "profundidade", &PROFUNDIDADES_SOLO),
    ("geologia-sgb", "escala", &ESCALAS_SGB),
    ("sgb-gama-magneto", "mapa", &MAPAS_SGB),
    ("cartas-exercito", "produto", &PRODUTOS_BDGEX),
    ("cartas-exercito", "escala", &ESCALAS_BDGEX),
    ("clima-futuro", "variavel", &VARIAVEIS_CHELSA),
    ("clima-futuro", "cenario", &CENARIOS_CHELSA),
    ("clima-futuro", "periodo", &PERIODOS_CHELSA),
    ("clima-futuro", "modelo", &MODELOS_CHELSA),
    ("clima-futuro", "medida", &MEDIDAS_CHELSA),
    ("normais-mapa", "variavel", &VARIAVEIS_NORMAIS),
    ("normais-mapa", "mes", &MESES_NORMAIS),
];

/// O número do mês de nome `nome` (janeiro é 1).
fn mes_pelo_nome(nome: &str) -> Option<u8> {
    let nome = nome.trim().to_lowercase();
    NOMES_DOS_MESES.iter().position(|m| *m == nome).and_then(|i| u8::try_from(i + 1).ok())
}

/// Os parâmetros do comando `id` como um script os daria: sem os textos vazios e com cada
/// escolha da janela trocada pelo seu valor.
pub fn normalizar(id: &str, params: &mut Value) {
    let Some(p) = params.as_object_mut() else { return };
    p.retain(|_, v| v.as_str().is_none_or(|t| !t.trim().is_empty()));
    for (comando, nome, escolhas) in TROCAS {
        if *comando != id {
            continue;
        }
        if let Some(v) = p.get(*nome).and_then(Value::as_str).and_then(|t| escolhas.iter().find(|(e, _)| *e == t)).map(|(_, v)| *v) {
            p.insert((*nome).to_string(), json!(v));
        }
    }
    // Os temas do MapBiomas: o subtema e as opções dos filtros, pelos nomes da tabela.
    crate::mapbiomas::normalizar(id, p);
    match id {
        // O mês pelo nome; a média do ano é a radiação sem mês.
        "risco-fogo" | "sol-radiacao" | "vento-50m" | "power-umidade" | "power-evapotranspiracao" | "power-agro" => {
            let mes = p.get("mes").and_then(Value::as_str).map(str::to_string);
            if let Some(m) = mes {
                if m == MEDIA_DO_ANO {
                    p.remove("mes");
                } else if let Some(n) = mes_pelo_nome(&m) {
                    p.insert("mes".into(), json!(n));
                }
            }
        }
        // A escala do GEDTM30, em metros, e as passagens da composição temporal do NISAR e do
        // radar de 10 m, como números.
        "gedtm-relevo" | "nisar-tempo" | "radar-10m" | "radar-10m-cor" => {
            let campo = if id == "gedtm-relevo" { "escala" } else { "passagens" };
            let e = p.get(campo).and_then(Value::as_str).and_then(|t| t.trim().parse::<f64>().ok());
            if let Some(e) = e {
                p.insert(campo.into(), json!(e));
            }
        }
        // O mês do WaPOR pelo nome e o decêndio como número.
        "wapor-evapotranspiracao" | "wapor-biomassa" | "wapor-umidade" => {
            if let Some(n) = p.get("mes").and_then(Value::as_str).and_then(mes_pelo_nome) {
                p.insert("mes".into(), json!(n));
            }
            if let Some(d) = p.get("decendio").and_then(Value::as_str).and_then(|t| t.trim().parse::<f64>().ok()) {
                p.insert("decendio".into(), json!(d));
            }
        }
        // A nuvem e o ano das cenas do EMIT, como números; um que não é número vira −1, que o comando
        // recusa dizendo por quê (como texto, seria ignorado).
        "emit-cenas" => {
            for campo in ["nuvem", "ano"] {
                let v = p.get(campo).and_then(Value::as_str).map(|t| t.trim().trim_end_matches('%').parse::<f64>().unwrap_or(-1.0));
                if let Some(v) = v {
                    p.insert(campo.into(), json!(v));
                }
            }
        }
        // O servidor da INDE pela sigla; todos, sem o parâmetro.
        "servidores-inde" => {
            let t = p.get("orgao").and_then(Value::as_str).map(str::to_string);
            if t.as_deref() == Some(crate::inde::TODOS) {
                p.remove("orgao");
            } else if let Some(s) = t.and_then(|t| crate::inde::servidores().iter().find(|s| s.rotulo() == t)) {
                p.insert("orgao".into(), json!(s.orgao));
            }
        }
        // Outro sistema, pelo código EPSG, vale no lugar da escolha.
        "grade" => {
            if let Some(e) = p.remove("epsg") {
                p.insert("crs".into(), e);
            }
        }
        // O código do IBGE no lugar do nome.
        "area-municipio" => {
            let codigo = p
                .get("nome")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|t| t.len() == 7 && t.bytes().all(|b| b.is_ascii_digit()))
                .map(str::to_string);
            if let Some(c) = codigo {
                p.remove("nome");
                p.insert("codigo".into(), json!(c));
            }
        }
        // O dia do mês escrito só com o número.
        "inpe-focos-periodo" => {
            for k in ["de", "ate"] {
                let dia = p.get(k).and_then(Value::as_str).and_then(|t| t.trim().parse::<u32>().ok());
                if let Some(d) = dia {
                    p.insert(k.into(), json!(d));
                }
            }
        }
        _ => {}
    }
}

/// A resposta `r` com o `report` que a janela do comando mostra: os avisos do comando, sem o
/// nome do plugin na frente, quando ele não deu um. Uma resposta que espera a rede, ou que não
/// é um objeto, fica como está.
pub fn com_relato(mut r: Value, avisos: &[String], prefixo: &str) -> Value {
    if avisos.is_empty() || r.get("pending").is_some() {
        return r;
    }
    if let Some(o) = r.as_object_mut()
        && !o.contains_key("report")
    {
        let texto: Vec<&str> = avisos.iter().map(|a| a.strip_prefix(prefixo).unwrap_or(a)).collect();
        o.insert("report".into(), json!(texto.join("\n\n")));
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn norm(id: &str, p: Value) -> Value {
        let mut p = p;
        normalizar(id, &mut p);
        p
    }

    #[test]
    fn troca_as_escolhas_pelos_valores() {
        assert_eq!(norm("risco-fogo", json!({"mes": "setembro"})), json!({"mes": 9}));
        assert_eq!(norm("risco-fogo", json!({"mes": 3})), json!({"mes": 3}));
        assert_eq!(
            norm("gedtm-relevo", json!({"variavel": "Índice topográfico de umidade (TWI)", "escala": "240 m"})),
            json!({"variavel": "twi", "escala": 240.0})
        );
        assert_eq!(
            norm(
                "olm-solo",
                json!({"propriedade": "pH em água", "profundidade": "30 a 60 cm", "periodo": "2010 a 2015 (só carbono e pH)"})
            ),
            json!({"propriedade": "ph", "profundidade": "30-60", "periodo": "2010-2015"})
        );
        assert_eq!(norm("sol-radiacao", json!({"mes": MEDIA_DO_ANO})), json!({}));
        assert_eq!(norm("sol-radiacao", json!({"mes": "março"})), json!({"mes": 3}));
        assert_eq!(norm("vento-50m", json!({"mes": MEDIA_DO_ANO})), json!({}));
        assert_eq!(norm("vento-50m", json!({"mes": "setembro"})), json!({"mes": 9}));
        assert_eq!(norm("emit-cenas", json!({"nuvem": "até 30%", "ano": "2024"})), json!({"nuvem": 30.0, "ano": 2024.0}));
        assert_eq!(norm("emit-cenas", json!({"nuvem": "todas as cenas", "ano": " "})), json!({"nuvem": 100.0}));
        assert_eq!(norm("emit-cenas", json!({"nuvem": 40, "ano": "dois mil"})), json!({"nuvem": 40, "ano": -1.0}));
        assert_eq!(
            norm("power-umidade", json!({"medida": "Anomalia de um mês ou ano", "ano": 2024, "mes": "setembro"})),
            json!({"medida": "anomalia", "ano": 2024, "mes": 9})
        );
        assert_eq!(
            norm("power-evapotranspiracao", json!({"medida": "Média de 2001 a 2025", "ano": 2025, "mes": MEDIA_DO_ANO})),
            json!({"medida": "media", "ano": 2025})
        );
        assert_eq!(
            norm(
                "wapor-evapotranspiracao",
                json!({"medida": "Transpiração das plantas", "passo": "Decêndio (10 dias)", "mes": "novembro", "decendio": "2º (dias 11 a 20)", "ano": ""})
            ),
            json!({"medida": "transpiracao", "passo": "decendio", "mes": 11, "decendio": 2.0})
        );
        assert_eq!(
            norm(
                "gaez-aptidao",
                json!({"cultura": "Café", "periodo": "2041 a 2060 (futuro, 9 km)", "cenario": "SSP5-8.5 (emissões muito altas)"})
            ),
            json!({"cultura": "cafe", "periodo": "2041-2060", "cenario": "ssp585"})
        );
        assert_eq!(norm("layout", json!({"perfil": "Folha A3", "estilo": "Pôster"})), json!({"perfil": "a3", "estilo": "poster"}));
        assert_eq!(norm("glw-rebanhos", json!({"especie": "Suínos"})), json!({"especie": "suinos"}));
        assert_eq!(norm("glwd-areas-umidas", json!({"celulas": "Qualquer área úmida"})), json!({"celulas": "qualquer"}));
        assert_eq!(norm("layout", json!({"perfil": "a2"})), json!({"perfil": "a2"}));
        assert_eq!(norm("layout", json!({"orientacao": "Paisagem (deitada)"})), json!({"orientacao": "paisagem"}));
        assert_eq!(norm("dist", json!({"paleta": "A oficial da OPERA", "data": ""})), json!({"paleta": "oficial"}));
        assert_eq!(
            norm("dist", json!({"camada": "Data: dias desde a primeira detecção", "paleta": PALETAS[0].0})),
            json!({"camada": "data", "paleta": "brasildata"})
        );
        assert_eq!(norm("radar", json!({"polarizacao": "Razão VH/VV: vegetação e solo exposto"})), json!({"polarizacao": "razao"}));
        assert_eq!(norm("nisar", json!({"polarizacao": "HV: volume da vegetação"})), json!({"polarizacao": "HV"}));
        assert_eq!(norm("prodes", json!({"bioma": "Mata Atlântica"})), json!({"bioma": "mata-atlantica"}));
        assert_eq!(norm("grade", json!({"celula": 30, "crs": SISTEMAS[1].0})), json!({"celula": 30, "crs": "albers"}));
        assert_eq!(norm("grade", json!({"crs": SISTEMAS[0].0, "epsg": "31983"})), json!({"crs": "31983"}));
        assert_eq!(norm("grade", json!({"crs": SISTEMAS[0].0, "epsg": " "})), json!({"crs": "automatico"}));
        assert_eq!(norm("area-municipio", json!({"nome": "3171303", "uf": ""})), json!({"codigo": "3171303"}));
        assert_eq!(norm("area-municipio", json!({"nome": "Viçosa", "uf": "MG"})), json!({"nome": "Viçosa", "uf": "MG"}));
        assert_eq!(
            norm("bdc-sem-nuvens", json!({"satelite": SATELITES_SEM_NUVENS[2].0, "composicao": COMPOSICOES[1].0, "inicio": ""})),
            json!({"satelite": "cbers-4", "composicao": "falsa-cor"})
        );
        assert_eq!(norm("inpe-focos-periodo", json!({"de": "5", "ate": "10/11/2026"})), json!({"de": 5, "ate": "10/11/2026"}));
        // A escolha de outro comando fica como veio.
        assert_eq!(norm("gem15", json!({"modelo": MODELOS_GEM15[2].0})), json!({"modelo": "altura"}));
        assert_eq!(norm("radar", json!({"paleta": "A oficial da OPERA"})), json!({"paleta": "A oficial da OPERA"}));
    }

    #[test]
    fn o_relato_junta_os_avisos_sem_o_prefixo() {
        let avisos = vec!["BrasilData: Grade do projeto: X".to_string(), "outro".to_string()];
        assert_eq!(com_relato(json!({"layer": "g"}), &avisos, "BrasilData: ")["report"], "Grade do projeto: X\n\noutro");
        assert_eq!(com_relato(json!({"report": "meu"}), &avisos, "BrasilData: ")["report"], "meu");
        assert!(com_relato(json!({"pending": 1}), &avisos, "BrasilData: ").get("report").is_none());
        assert!(com_relato(json!({"layer": "g"}), &[], "BrasilData: ").get("report").is_none());
    }

    /// Cada escolha da janela dos comandos de dois temas dá um tema do catálogo que só vem por ele, e
    /// a janela e o [`crate::PARES`] têm as mesmas, na mesma ordem.
    #[test]
    fn os_pares_sao_temas_agrupados() {
        for (comando, parametro, opcoes) in crate::PARES {
            let (_, _, janela) = TROCAS.iter().find(|(c, p, _)| *c == comando && *p == parametro).unwrap();
            assert_eq!(janela.len(), opcoes.len(), "{comando}");
            for ((rotulo, _), (valor, tema)) in janela.iter().zip(opcoes) {
                let p = norm(comando, json!({parametro: rotulo}));
                assert_eq!(p[parametro], valor, "{comando}");
                assert_eq!(crate::tema_do_par(comando, |x| p[x].as_str()), Ok(tema));
                assert!(crate::TEMAS.iter().any(|t| t.id == tema), "{tema}");
                assert_eq!(crate::comando_do_tema(tema), comando, "{tema}");
            }
            assert_eq!(crate::tema_do_par(comando, |_| None), Ok(opcoes[0].1));
        }
        assert_eq!(crate::tema_do_par("deter", |_| Some("pampa")), Err("bioma 'pampa': use amazonia ou cerrado".into()));
    }

    /// Cada escolha da janela do `icesat2` dá um tema do catálogo que só vem por esse comando.
    #[test]
    fn as_variaveis_do_icesat2_sao_temas_agrupados() {
        for (rotulo, valor) in VARIAVEIS_ICESAT2 {
            let p = norm("icesat2", json!({"variavel": rotulo}));
            assert_eq!(p["variavel"], valor);
            let tema = crate::icesat2::tema(Some(valor)).unwrap();
            assert_eq!(crate::comando_do_tema(tema), "icesat2", "{tema}");
        }
        assert_eq!(VARIAVEIS_ICESAT2.len(), crate::icesat2::VARIAVEIS.len());
    }

    /// Cada escolha de cada janela do `plugin.json` vira um valor que o comando aceita: um número
    /// (o mês), nada (a média do ano) ou o valor de [`TROCAS`].
    #[test]
    fn conhece_todas_as_escolhas() {
        let m: Value = serde_json::from_str(include_str!("../plugin.json")).unwrap();
        let mut vistas = 0;
        for c in m["commands"].as_array().unwrap() {
            let id = c["id"].as_str().unwrap();
            for f in c["form"].as_array().into_iter().flatten().filter(|f| f["kind"] == "choice") {
                let nome = f["name"].as_str().unwrap();
                for e in f["choices"].as_array().unwrap() {
                    let p = norm(id, json!({nome: e}));
                    assert_ne!(p.get(nome), Some(e), "{id}: a escolha {e} de {nome} não é conhecida");
                    vistas += 1;
                }
            }
        }
        assert!(vistas >= 12 + 13 + 3 + 8 + 3 + 6 + 2 + 3 + 2 + 6 + 5, "{vistas} escolhas");
    }
}
