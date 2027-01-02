"""Gera o plugin.json, o src/catalogo.rs e a tabela de fontes do README a partir do fontes.csv.

    python scripts/gerar.py           # escreve os três
    python scripts/gerar.py --check   # só confere que estão em dia (para o CI)

A aba vai de tópicos a subtópicos e camadas: o grupo é o tópico (Água, Meio físico, Saúde…), o
menu é o subtópico (Bacias, Relevo…) e os itens do menu são as camadas, com a fonte entre
parênteses ("Geologia (IBGE)"). Os tópicos seguem as categorias temáticas da ISO 19115 e do Perfil
MGB da INDE, juntadas para caber nos 8 grupos que o RustGIS aceita.

O fontes.csv tem uma linha por camada vetorial: id, grupo (o tópico), menu (o subtópico: o menu
do grupo em que o botão fica; vazio, um botão solto), rotulo (o botão; \\n quebra a linha), nome (o da camada no
mapa, depois de "BrasilData: "), servico (o endereço), tipo (wfs ou arcgis), camada (o tipo de
feição do WFS, ou o número da camada do ArcGIS), geometria (poligono, linha ou ponto: o ícone),
recorta (sim/nao: se é recortada pelo polígono da área), web (sim/nao: se o servidor permite
pedidos do app web, CORS; so-web: o servidor recusa o desktop, que usa a cópia do CAR em src/car.rs;
copia: o servidor recusa o app web, que usa a fonte reserva do fontes_reserva.csv), fonte (a citação) e licenca.

As cinco últimas colunas, quando preenchidas, fazem o plugin montar o pedido ele mesmo (em vez do
`service.add`): filtro (o CQL de um WFS ou o `where` de um ArcGIS, junto com o retângulo), campos
(os atributos que vêm, separados por vírgula: o `propertyName` ou o `outFields`; deixa de fora
nomes de pessoas e CPF/CNPJ), geom (o atributo da geometria de um WFS, que o filtro e os campos
pedem), pagina (feições por pedido: o plugin conta antes e pede as páginas) e ordem (o atributo
que ordena as páginas; num WFS pode ficar vazia, e o GeoServer usa a chave primária). Um `{uf}` na camada vira a sigla, em minúsculas, de cada UF que a área
cruza (o CAR tem uma camada por UF).

O fontes_reserva.csv tem as fontes reserva das camadas do fontes.csv: outro endereço do mesmo dado,
que o plugin usa quando o servidor da camada não atende. Uma linha por reserva: id (a camada), vez (1, 2…:
a ordem em que são tentadas), servico, tipo, camada, filtro, campos, geom, pagina e ordem (como no
fontes.csv; filtro, campos, geom, ordem, fonte e licenca vazios são os da camada), maximo (quantas
feições o servidor manda por pedido, quando a reserva não pagina: uma área com mais é recusada, em vez
de vir incompleta), contar (o campo que um ArcGIS conta por estatística, quando ele recusa contar as
feições de um retângulo), renomear (CAMPO=NOVO, separados por ponto e vírgula: os campos que têm outro nome
nela), equivalencia (igual: o mesmo dado; versao: outra edição dele, que leva o texto de versao no nome
da camada e tem citação própria), web (sim/nao), aviso (o que muda), conferido_em (AAAA-MM-DD) e
feicoes (quantas ela tinha nesse dia). Um dado só parecido não é uma reserva.

O fichas.csv tem a ficha de cada camada que um comando traz (as do fontes.csv e as outras): o que
é, o período, a resolução ou escala, as unidades, a legenda, os cuidados de uso, o campo das classes
do mapa exemplo e a área dele (vicosa, zona-da-mata, minas-gerais, brasil ou mun:<código do IBGE>). As camadas que não
estão no fontes.csv dizem também o órgão, a citação, a licença e se funcionam no app web. Delas saem
a ajuda de cada botão, as fichas do catálogo (o painel e a tabela Fontes) e as páginas
docs/camadas/<id>.md, com o mapa exemplo docs/camadas/<id>.png (scripts/mapas_exemplo.py).
"""

import csv
import datetime
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
VERSAO = "0.1.109"
AUTOR = "Elpídio Filho"
# Como o texto Sobre chama o autor (o manifesto e o README levam o nome completo).
AUTOR_SOBRE = "Professor Elpídio"
LABORATORIO = "Laboratório de Geoprocessamento e Pedometria (LABGEO)"
INSTITUICAO = "Universidade Federal de Viçosa (UFV)"
LICENCA = "MIT"
REPOSITORIO = "https://github.com/elpidioassinaturas/BrasilData"

# A autoria: os dois primeiros parágrafos do texto Sobre, e o que a janela do botão Sobre mostra
# ao abrir, sem Executar.
AUTORIA = (
    f"BrasilData {VERSAO}, plugin do RustGIS que traz dados públicos do Brasil para a área de trabalho.\n\n"
    f"Autor: {AUTOR_SOBRE}, do {LABORATORIO} da {INSTITUICAO}.\n"
    f"Licença: {LICENCA}, a do código. Os dados são dos órgãos que os publicam, cada um com a sua licença: "
    "o botão Fontes põe a citação e a licença de cada camada do mapa na tabela BrasilData: fontes.\n"
    f"Repositório: {REPOSITORIO}"
)

# As escolhas das janelas dos comandos: o texto que a janela manda é o da escolha, e o
# src/dialogos.rs o traduz no valor do parâmetro (um teste confere que ele conhece todas).
MESES = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"]
MEDIA_DO_ANO = "média do ano"
SISTEMAS = [
    "Automático: UTM do fuso, ou Albers se a área passa de um fuso",
    "Albers do IBGE (EPSG:10857)",
    "Policônica do Brasil (EPSG:5880)",
]
PERFIS = [
    "Folha A4",
    "Folha A3",
    "Folha A2",
    "Figura de 1 coluna (90 mm)",
    "Figura de 1,5 coluna (140 mm)",
    "Figura de 2 colunas (190 mm)",
    "Tese: página inteira (160 × 225 mm)",
    "Tese: meia página (160 × 110 mm)",
]
CAMADAS_CTREES = ["Biomassa (Mg/ha)", "Incerteza: erro-padrão (Mg/ha)"]
VARIAVEIS_BAM = ["Chuva somada (mm)", "Temperatura média (°C)"]
MODELOS_GRIB = ["BAM, do CPTEC/INPE (20 km, até 10 dias)", "GFS, da NOAA (28 km, até 16 dias)"]
INDICADORES_GRACE = ["Umidade na zona das raízes (1 m)", "Água subterrânea", "Umidade na superfície do solo"]
INDICADORES_GDO = ["Anomalia da umidade do solo", "Anomalia da vegetação (fAPAR)", "SPI de 1 mês (CHIRPS)", "SPI de 3 meses (CHIRPS)", "SPI de 6 meses (CHIRPS)", "SPI de 12 meses (CHIRPS)"]
ORIENTACOES = ["Automática: a que der o mapa maior", "Retrato (em pé)", "Paisagem (deitada)"]
ESTILOS = ["Clássico", "Faixa", "Painel", "Editorial", "Modular", "Pôster"]
# As escolhas do limite de nuvem das cenas do EMIT (as mesmas de src/dialogos.rs).
NUVENS_EMIT = ["até 10%", "até 30%", "até 50%", "todas as cenas"]
# As escolhas da cobertura fracionada e do metano do EMIT (as mesmas de src/dialogos.rs).
FRACOES_EMIT = ["Solo exposto", "Vegetação verde (fotossintética)", "Vegetação seca e palha (não fotossintética)", "As três em cores (solo, verde, seca)"]
CAMADAS_METANO_EMIT = ["Plumas confirmadas (contornos, todas as datas)", "Realce do metano de uma passagem (ppm·m)"]
# As escolhas da água superficial, do GloFAS, do GHSL, das pastagens e da agroindústria (as mesmas de
# src/dialogos.rs).
CAMADAS_AGUA = ["Ocorrência (% dos meses com água, 1984–2024)", "Recorrência (% dos anos em que a água voltou)", "Meses com água em 2024", "Mudança da ocorrência (1984–1999 a 2000–2024)", "Transições (permanente, sazonal, nova, perdida...)"]
VAZOES = ["Q95 (a vazão superada em 95% do tempo)", "Vazão média de longo termo"]
RETORNOS_GLOFAS = ["10 anos", "20 anos", "50 anos", "75 anos", "100 anos", "200 anos", "500 anos"]
TEMAS_SAUDE = ["Nascimentos, óbitos e leitos (DATASUS)", "Óbitos por causa (SIM)", "Cesáreas (%)", "Baixo peso ao nascer (%)", "Mães com menos de 20 anos (%)", "7 ou mais consultas de pré-natal (%)", "SRAG: todos os casos", "SRAG: covid-19", "SRAG: influenza", "SRAG: outro vírus respiratório", "SRAG: não especificado"]
CAUSAS_DE_OBITO = ["Todas as causas", "Homicídios (X85 a Y09, Y35)", "Acidentes de transporte (V01 a V99)", "Suicídios (X60 a X84)", "Quedas (W00 a W19)", "Infarto do miocárdio (I21 e I22)", "Doenças cerebrovasculares, AVC (I60 a I69)", "Câncer (C00 a C97)", "Câncer de mama (C50)", "Câncer de próstata (C61)", "Diabetes (E10 a E14)", "Pneumonia e gripe (J09 a J18)", "Covid-19 (B34)", "Doença de Chagas (B57)", "Causas mal definidas (R00 a R99)"]
IDADES_SIM = ["Todas", "Menos de 1 ano", "1 a 14 anos", "15 a 29 anos", "30 a 59 anos", "60 anos ou mais"]
GASES_SEEG = ["Todos, em 2025 (retrato)", "CO2 equivalente (GWP de 100 anos, AR5)", "CO2", "Metano (CH4)", "Óxido nitroso (N2O)"]
SETORES_SEEG = ["Todos", "Agropecuária", "Energia", "Mudança de uso da terra", "Resíduos", "Processos industriais"]
INDICADORES_2010 = ["População de 2022 e agropecuária de 2017", "2010: renda domiciliar por pessoa (R$)", "2010: pobreza: renda por pessoa até R$ 140 (%)", "2010: analfabetismo, 15 anos ou mais (%)", "2010: ensino médio completo ou mais, 25 anos ou mais (%)", "2010: ensino superior completo, 25 anos ou mais (%)", "2010: pessoas ocupadas, 15 anos ou mais (%)"]
TEMAS_SETORES = ["Pessoas e domicílios", "Água da rede geral (%)", "Esgoto na rede geral ou pluvial (%)", "Lixo coletado no domicílio (%)", "Alfabetização de 15 anos ou mais (%)", "Pretos e pardos (%)", "Crianças de 0 a 14 anos (%)", "Pessoas de 60 anos ou mais (%)", "Renda média do responsável (R$, só no desktop)"]
CAMADAS_GHSL = ["População (habitantes por km²)", "Área construída (% da célula)", "Altura das construções (2018)", "Grau de urbanização (classes da ONU)"]
CAMADAS_GPW = ["Classe dominante (cultivada, natural, arbustiva)", "Probabilidade de pastagem cultivada", "Probabilidade de pastagem natural ou seminatural"]
TIPOS_AGRO = ["Silos e armazéns de grãos (CONAB)", "Frigoríficos e laticínios federais (SIF)", "Frigoríficos e laticínios estaduais e municipais (SISBI)", "Usinas de açúcar e etanol (ANP)"]
CAMADAS_FBDS = ["Hidrografia: rios, massas d'água e nascentes", "Rios de margem simples (linhas)", "Rios de margem dupla (polígonos)", "Massas d'água", "Nascentes", "APP dos cursos d'água e nascentes", "Uso do solo na APP"]
# As escolhas do ano do WorldCover (as mesmas de src/dialogos.rs).
ANOS_WORLDCOVER = ["2021 (os dois)", "2020 (os dois)", "2023 (só Esri)", "2022 (só Esri)", "2019 (só Esri)", "2018 (só Esri)", "2017 (só Esri)"]
FONTES_COBERTURA_10M = ["ESA WorldCover (2020 e 2021)", "Esri, Impact Observatory (2017 a 2023)"]
PALETAS = ["A do BrasilData: etapa e confiança", "A oficial da OPERA"]
POLARIZACOES_OPERA = ["VV: rugosidade e umidade do solo", "VH: volume da vegetação", "Razão VH/VV: vegetação e solo exposto"]
POLARIZACOES_NISAR = ["HH: troncos, solo e construções", "HV: volume da vegetação", "Razão HV/HH: vegetação, solo e cidade"]
CAMADAS_DIST = ["Situação: etapa e confiança do alerta", "Data: dias desde a primeira detecção", "Confiança do alerta", "Intensidade da perturbação"]
# Os biomas do comando prodes, na ordem dos temas de PRODES (o valor de cada um é o fim do id).
FONTES_DESMATAMENTO = ["PRODES, do INPE (polígonos por bioma)", "Global Forest Watch (perda de árvores a 30 m)"]
TIPOS_ENDERECOS = ["Endereços do Censo 2022 (IBGE, CNEFE)", "Lugares: comércio, serviços e pontos de interesse (Overture)"]
# Os períodos dos focos de calor do INPE (os mesmos de src/dialogos.rs, PERIODOS_FOCOS).
PERIODOS_FOCOS = ["Últimas 48 horas", "Últimos 7 dias", "Mês corrente"]
BIOMAS_PRODES = ["Amazônia Legal", "Cerrado", "Caatinga", "Mata Atlântica", "Pantanal", "Pampa"]
# Os tipos de usina da ANEEL (os mesmos de src/dialogos.rs, TIPOS_USINAS).
# O "Colorir por" dos poços (os mesmos de src/dialogos.rs, CORES_SIAGAS e CORES_OUTORGAS).
CORES_SIAGAS = ["Situação do poço", "pH", "Condutividade elétrica", "Vazão específica", "Profundidade"]
CORES_OUTORGAS = ["Finalidade do uso", "Situação da outorga", "Vazão média", "Nitrato"]
# Os temas do comando indicadores-data-commons (os mesmos de src/dialogos.rs, TEMAS_DATA_COMMONS).
TEMAS_DATA_COMMONS = ["Autos de infração ambiental (IBAMA)", "Conectividade (Anatel)", "Prefeitos e vereadores eleitos em 2024 (TSE)", "Mortes violentas (SIM, Ipeadata)", "Religião e alfabetização (Censo 2022)", "Os cinco de uma vez"]
# A janela dos temas do fontes.csv que têm uma (os outros não têm parâmetros).
FONTES_ENERGIA = ["IBGE (BC250 2025)", "OpenStreetMap, pelo Overture Maps (mais completa)"]
# A mesma janela nas linhas e nas subestações (src/energia.rs).
JANELA_ENERGIA = {
    "params": "{\"fonte\"?: \"ibge\" (padrão) | \"osm\"}",
    "form": [
        {"name": "fonte", "label": "Fonte", "kind": "choice", "required": True, "choices": FONTES_ENERGIA, "default": FONTES_ENERGIA[0], "help": "O IBGE, na escala 1:250.000, traz só as maiores. O OpenStreetMap traz muito mais, com a tensão e o operador, mas é o que os colaboradores mapearam, não um cadastro oficial."},
    ],
}
JANELAS_DOS_TEMAS = {
    "linhas-energia": JANELA_ENERGIA,
    "subestacoes": JANELA_ENERGIA,
    "sgb-siagas": {
        "params": "{\"cor\"?: \"situacao\" (padrão) | \"ph\" | \"condutividade\" | \"vazao\" | \"profundidade\"}",
        "form": [
            {"name": "cor", "label": "Colorir por", "kind": "choice", "required": True, "choices": CORES_SIAGAS, "default": CORES_SIAGAS[0], "help": "As classes do pH seguem a faixa da água para consumo (6 a 9, Portaria GM/MS 888/2021). Na cor por um número, os poços sem o valor ficam em branco."},
        ],
    },
    "ana-outorgas-pocos": {
        "params": "{\"cor\"?: \"finalidade\" (padrão) | \"situacao\" | \"vazao\" | \"nitrato\"}",
        "form": [
            {"name": "cor", "label": "Colorir por", "kind": "choice", "required": True, "choices": CORES_OUTORGAS, "default": CORES_OUTORGAS[0], "help": "O nitrato acima de 10 mg/L passa do limite da água para consumo (Portaria GM/MS 888/2021). Na cor por um número, os poços sem o valor ficam em branco."},
        ],
    },
}
BIOMAS_DETER = ["Amazônia Legal", "Cerrado"]
TIPOS_DUTOS = ["Gasodutos", "Oleodutos"]
GESTOES_UCS_MG = ["Estaduais", "Municipais"]
PROCESSOS_DAS_BACIAS = ["Enxurrada", "Corrida de massa"]
TIPOS_USINAS = ["Hidrelétricas (UHE)", "Pequenas centrais hidrelétricas (PCH)", "Centrais geradoras hidrelétricas (CGH)", "Eólicas (EOL)", "Solares fotovoltaicas (UFV)", "Termelétricas (UTE)"]
# O que o comando icesat2 traz (o mesmo de src/dialogos.rs, VARIAVEIS_ICESAT2).
VARIAVEIS_ICESAT2 = ["Altura do dossel (h_canopy)", "Altitude do terreno (h_te_best_fit)"]
# As escolhas do tema Tempo e clima (iguais às de src/tempo.rs).
MODELOS_PREVISAO = ["ECMWF IFS (15 dias)", "ECMWF AIFS, de IA (15 dias)", "GFS da NOAA (16 dias)", "ICON do DWD (7 dias)", "O melhor do Open-Meteo para o lugar (16 dias)"]
MODELOS_ENSEMBLE = ["ECMWF ENS, 51 membros (15 dias)", "ECMWF AIFS-ENS, de IA, 51 membros (15 dias)", "GEFS da NOAA, 31 membros (16 dias)"]
MEDIDAS_ENSEMBLE = ["Chance de passar do limiar (%)", "Média dos membros (mm)", "Cenário seco: percentil 10 (mm)", "Cenário chuvoso: percentil 90 (mm)"]
TEMPERATURAS = ["Máxima do dia (média dos dias)", "Mínima do dia (média dos dias)", "Média do dia"]
# O resumo da chuva do ERA5 (o mesmo de src/era5.rs, ESCOLHAS_RESUMOS).
RESUMOS_ERA5 = ["Total do período (mm)", "Média por ano (mm por ano)"]
CAMPOS_ERA5 = [
    {"name": "inicio", "label": "Início (dd/mm/aaaa)", "kind": "text", "help": "O primeiro dia do período, desde 01/01/1940. Vazio: 1º de janeiro do ano passado."},
    {"name": "fim", "label": "Fim (dd/mm/aaaa)", "kind": "text", "help": "O último dia do período, até uns 5 dias atrás. Vazio: 31 de dezembro do ano passado. Até 30 anos."},
]
PARAMS_ERA5 = "\"inicio\"?, \"fim\"?: dd/mm/aaaa ou aaaa-mm-dd, desde 01/01/1940, até 30 anos (padrão: o ano passado inteiro), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)"
FIM_ERA5 = " Da reanálise ERA5 do ECMWF (Copernicus Climate Change Service), a 0,25° (cerca de 28 km), desde 1940, pela API histórica do Open-Meteo (sem login): os valores diários vêm nos nós da grade que cercam a área e viram um raster, interpolado (bilinear) para a grade do projeto e recortado pela área. O mapa mostra o clima regional, não o de cada encosta. Num período longo ou numa área grande, a grade de pontos fica mais aberta, até 1°: a API gratuita do Open-Meteo pesa cada ponto pelos dias pedidos (30 anos cabem num município; Minas Gerais inteira, uns 500 dias). Acima disso, o comando diz o período que cabe. O ERA5 sai com uns 5 dias de atraso. Sem período, o ano passado inteiro. A reanálise é um modelo ajustado às observações, não a medida de uma estação. Precisa de um RustGIS com o Polígonos para raster (raster.rasterize, desde a 0.6.0)."
# A umidade do solo nas raízes e a evapotranspiração do NASA POWER (as mesmas escolhas de src/power.rs).
MEDIDAS_POWER = ["Média de 2001 a 2025", "O valor de um mês ou ano", "Anomalia de um mês ou ano"]
# As fontes e as medidas da chuva do mês (as mesmas de src/imerg.rs).
FONTES_CHUVA = ["CHIRPS v3 (só terra, 0,05°, desde 1981)", "IMERG (terra e mar, 0,1°, desde 1998)"]
MEDIDAS_CHUVA = ["O total de um mês ou ano", "Média de 2001 a 2020 (IMERG)", "Anomalia de um mês ou ano (IMERG)"]
# As variáveis do power-agro (as mesmas de src/power.rs).
VARIAVEIS_AGRO = ["Dias de geada", "Temperatura do solo", "Graus-dia acima de 10 °C"]
CAMPOS_POWER = [
    {"name": "medida", "label": "O que mostrar", "kind": "choice", "required": True, "choices": MEDIDAS_POWER, "default": MEDIDAS_POWER[0], "help": "A média do período de referência, o valor de um mês ou ano, ou a diferença entre ele e a média do mesmo mês ou ano."},
    {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2025, "help": "De 1981 em diante, para o valor e a anomalia (na média de 2001 a 2025, não conta). Os meses saem com alguns meses de atraso; o ano, só completo."},
    {"name": "mes", "label": "Período", "kind": "choice", "required": True, "choices": [MEDIA_DO_ANO] + MESES, "default": MEDIA_DO_ANO, "help": "O ano inteiro ou um mês."},
]
PARAMS_POWER = "{\"medida\"?: \"media\" | \"valor\" | \"anomalia\" (padrão: media; com o ano, valor), \"ano\"?: de 1981 em diante (no valor e na anomalia), \"mes\"?: de 1 a 12 (padrão: o ano), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}"
# Curta de propósito: com três campos, uma ajuda (já com o resumo da ficha) de 1000 caracteres tira o
# último campo da caixa do RustGIS 0.8.0; com 850, os três cabem.
FIM_POWER = " Do NASA POWER (reanálise MERRA-2), só em terra: serve para o país, uma região ou um estado, e não para medir tendências. Sem login."
# As escolhas do OpenLandMap-soildb e do GEDTM30 (as mesmas de src/dialogos.rs).
PROPRIEDADES_OLM = ["Carbono orgânico (g/kg)", "Densidade de carbono (kg/m³)", "pH em água", "Densidade do solo (g/cm³)", "Argila (%)", "Areia (%)", "Silte (%)"]
PROFUNDIDADES_OLM = ["0 a 30 cm", "30 a 60 cm", "60 a 100 cm"]
# As escolhas do SoilGrids (as mesmas de src/dialogos.rs).
PROPRIEDADES_SOILGRIDS = ["Argila (%)", "Areia (%)", "Silte (%)", "Carbono orgânico (g/kg)", "Densidade de carbono (kg/m³)", "Estoque de carbono, 0 a 30 cm (t/ha)", "pH em água", "CTC a pH 7 (cmolc/kg)", "Nitrogênio total (g/kg)", "Densidade do solo (g/cm³)", "Fragmentos grossos (% do volume)", "Água retida a 10 kPa (% do volume)", "Água retida a 33 kPa, capacidade de campo (% do volume)", "Água retida a 1500 kPa, ponto de murcha (% do volume)"]
PROFUNDIDADES_SOILGRIDS = ["0 a 5 cm", "5 a 15 cm", "15 a 30 cm", "30 a 60 cm", "60 a 100 cm", "100 a 200 cm"]
ESTATISTICAS_SOILGRIDS = ["Média", "Mediana", "Quantil de 5% (o valor baixo provável)", "Quantil de 95% (o valor alto provável)", "Incerteza (intervalo de 90% pela mediana)"]
ATRIBUTOS_SOLO = ["Argila (g/kg)", "Areia (g/kg)", "Silte (g/kg)", "Carbono orgânico (g/kg)", "CTC (cmolc/kg)", "pH", "Densidade do solo (g/cm³)", "Classe do solo (ordem do SiBCS, um ponto por perfil)"]
PROFUNDIDADES_SOLO = ["5 cm", "10 cm", "30 cm", "50 cm", "100 cm"]
PROPRIEDADES_HYBRAS = ["Água disponível: retida a 33 kPa menos a 1.500 kPa (cm³/cm³)", "Capacidade de campo: retida a 33 kPa (cm³/cm³)", "Ponto de murcha: retida a 1.500 kPa (cm³/cm³)", "Condutividade hidráulica saturada (cm/dia)", "Densidade do solo (g/cm³)", "Porosidade (cm³/cm³)"]
DADOS_MBSOLO = ["Carbono orgânico: estoque de 0 a 30 cm (t/ha)", "Argila (g/kg)", "Areia (g/kg)", "Silte (g/kg)", "Fração grossa: cascalho e calhaus (g/kg)"]
PROFUNDIDADES_MBSOLO = ["5 cm", "10 cm", "30 cm", "50 cm", "90 cm"]
ESCALAS_SGB = ["1:1.000.000 (Brasil)", "Mapa do estado", "1:250.000", "1:100.000", "1:50.000", "1:25.000"]
VARIAVEIS_CHELSA = ['Temperatura média anual (°C)', 'Temperatura máxima do mês mais quente (°C)', 'Temperatura mínima do mês mais frio (°C)', 'Chuva anual (mm)', 'Chuva do mês mais seco (mm)', 'Sazonalidade da chuva (%)']
CENARIOS_CHELSA = ['SSP1-2.6: emissões baixas', 'SSP3-7.0: emissões altas', 'SSP5-8.5: emissões muito altas']
PERIODOS_CHELSA = ['2011–2040', '2041–2070', '2071–2100']
MODELOS_CHELSA = ['Média dos 5 modelos', 'GFDL-ESM4', 'IPSL-CM6A-LR', 'MPI-ESM1-2-HR', 'MRI-ESM2-0', 'UKESM1-0-LL']
MEDIDAS_CHELSA = ['Mudança em relação a 1981–2010', 'Valor no futuro', 'Valor em 1981–2010 (referência)']
VARIAVEIS_NORMAIS = ['Chuva (mm)', 'Temperatura média (°C)', 'Temperatura máxima (°C)', 'Temperatura mínima (°C)', 'Umidade relativa do ar (%)', 'Evapotranspiração potencial (mm)', 'Radiação solar (W/m²)', 'Velocidade do vento (m/s)']
MESES_NORMAIS = ['Ano: total da chuva, extremos das temperaturas, média das outras', 'Janeiro', 'Fevereiro', 'Março', 'Abril', 'Maio', 'Junho', 'Julho', 'Agosto', 'Setembro', 'Outubro', 'Novembro', 'Dezembro']
PRODUTOS_BDGEX = ["Carta topográfica", "Curvas de nível", "Carta-imagem", "Imagem RapidEye de 2013 (5 m, o Brasil todo)"]
# Os servidores de mapas da INDE (o inde.csv, lido também por src/inde.rs): "Todos os servidores"
# e um por órgão, com o rótulo de Servidor::rotulo.
with open(ROOT / "inde.csv", encoding="utf-8") as f:
    SERVIDORES_INDE = ["Todos os servidores"] + [f"{r['orgao']}: {r['nome']}" for r in csv.DictReader(f, delimiter=";")]
ESCALAS_BDGEX = ["Automática: na carta, a mais detalhada que houver", "1:25.000", "1:50.000", "1:100.000", "1:250.000 (quase o Brasil todo)"]
MAPAS_SGB = ["Ternário de gamaespectrometria (K, eTh, eU)", "Amplitude do sinal analítico magnético"]
PERIODOS_OLM = ["2020 a 2022", "2015 a 2020 (só carbono e pH)", "2010 a 2015 (só carbono e pH)", "2005 a 2010 (só carbono e pH)", "2000 a 2005 (só carbono e pH)"]
# As escolhas do WaPOR e do GAEZ (as mesmas de src/dialogos.rs).
MEDIDAS_WAPOR_ET = ["Evapotranspiração real (com a interceptação)", "Transpiração das plantas", "Evaporação do solo", "Interceptação pelas folhas"]
MEDIDAS_WAPOR_BIOMASSA = ["Produção de biomassa (kg/ha, por ano)", "Produção primária líquida (gC/m², por mês)", "Produtividade da água (kg/m³, por ano)"]
PASSOS_WAPOR = ["Ano", "Mês", "Decêndio (10 dias)"]
DECENDIOS = ["1º (dias 1 a 10)", "2º (dias 11 a 20)", "3º (do dia 21 ao fim do mês)"]
CULTURAS_GAEZ = ["Soja", "Milho", "Cana-de-açúcar", "Café", "Feijão", "Feijão-caupi", "Arroz de sequeiro", "Arroz de várzea", "Mandioca", "Trigo", "Algodão", "Sorgo", "Amendoim", "Girassol", "Citros", "Banana", "Cacau", "Dendê", "Macaúba", "Seringueira", "Batata", "Tomate", "Braquiária", "Pastagem"]
MEDIDAS_GAEZ = ["Classe de aptidão", "Índice de aptidão (0 a 100)", "Rendimento atingível (kg/ha)", "Rendimento atingível na lavoura atual (kg/ha)"]
MANEJOS_GAEZ = ["Sequeiro, insumo alto", "Sequeiro, insumo baixo", "Irrigado, insumo alto", "Irrigado, insumo baixo"]
PERIODOS_GAEZ = ["2001 a 2020 (1 km)", "1981 a 2000 (1 km)", "2021 a 2040 (futuro, 9 km)", "2041 a 2060 (futuro, 9 km)", "2061 a 2080 (futuro, 9 km)", "2081 a 2100 (futuro, 9 km)"]
CENARIOS_GAEZ = ["SSP3-7.0 (intermediário alto)", "SSP1-2.6 (emissões baixas)", "SSP5-8.5 (emissões muito altas)"]
INDICADORES_GAEZ = ["Clima de Köppen-Geiger", "Período de crescimento (dias)", "Chuva / evapotranspiração potencial (P/PET, %)", "Temperatura média anual (°C)", "Chuva anual (mm)", "Dias com mínima abaixo de 0 °C"]
CELULAS_GLWD = ["Mais de 50% de área úmida", "Qualquer área úmida"]
ESPECIES_GLW = ["Bovinos", "Búfalos", "Suínos", "Galinhas", "Caprinos", "Ovinos"]
PERIODOS_CLIMA_GAEZ = ["2001 a 2020", "1981 a 2000"]
QUALIDADES_GAEZ = ["A que mais limita", "Disponibilidade de nutrientes", "Retenção de nutrientes", "Condições de enraizamento", "Oxigênio para as raízes", "Sais e sódio", "Calcário e gesso", "Trabalhabilidade"]
INSUMOS_GAEZ = ["Insumo alto (adubação, calagem e máquinas)", "Insumo baixo (sem adubação)"]
# Os campos do período do WaPOR: sem ano, o último que a FAO tem.
ANO_WAPOR = {"name": "ano", "label": "Ano (vazio: o último)", "kind": "number", "help": "De 2018 em diante. Vazio: o período mais recente que a FAO publicou (o mês sai uns dias depois de acabar; o decêndio, uns 3 dias depois de acabar)."}
MES_WAPOR = {"name": "mes", "label": "Mês", "kind": "choice", "required": True, "choices": MESES, "default": MESES[0], "help": "O mês, no passo do mês e do decêndio, quando há ano."}
DECENDIO_WAPOR = {"name": "decendio", "label": "Decêndio", "kind": "choice", "required": True, "choices": DECENDIOS, "default": DECENDIOS[0], "help": "O decêndio do mês, no passo do decêndio, quando há ano."}
FIM_WAPOR = " Do WaPOR v3 da FAO (nível 1, 300 m; modelo ETLook sobre PROBA-V e Sentinel-3), desde 2018, sem login. Só a área, lida do arquivo mundial, na unidade (o plugin aplica o fator de escala do arquivo), posta na grade do projeto e recortada pelo contorno; numa área grande, lida da pirâmide do arquivo. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); só no app desktop e no rustgis-cli."
FIM_GAEZ = " Do GAEZ v5 (FAO e IIASA, 2025), sem login. Só a área, lida do arquivo mundial e recortada pelo contorno. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); só no app desktop e no rustgis-cli."
VARIAVEIS_GEDTM = [
    "Elevação do terreno (m)",
    "Declividade (graus)",
    "Índice topográfico de umidade (TWI)",
    "Diferença da elevação média em volta (m)",
    "Rugosidade do terreno (graus)",
    "Curvatura mínima",
    "Curvatura máxima",
    "Curvatura de perfil",
    "Curvatura tangencial",
    "Curvatura anelar (240 m ou mais)",
    "Índice de forma (480 m ou mais)",
    "Abertura positiva (graus, 480 m ou mais)",
    "Abertura negativa (graus, 480 m ou mais)",
    "Sombreamento",
    "Geomorfons (formas do relevo)",
    "Fator LS (erosão)",
]
ESCALAS_GEDTM = ["30 m", "60 m", "120 m", "240 m", "480 m", "960 m"]
MODELOS_GEM15 = ["Terreno nu (DTM)", "Superfície, com vegetação e construções (DSM)", "Altura acima do terreno (DSM menos DTM)"]
# As escolhas do cubo de dados do INPE (as mesmas de src/dialogos.rs).
SATELITES_BDC = ["Sentinel-2 (10 m, desde 2017)", "Landsat (30 m, desde 1990)", "CBERS-4 WFI (64 m, desde 2016)", "MODIS (250 m, desde 2000)"]
INDICES_BDC = ["NDVI", "EVI"]
ESTATISTICAS_BDC = ["Média das datas", "Máxima", "Mínima", "Desvio-padrão"]
# As escolhas da imagem sem nuvens (as mesmas de src/dialogos.rs): sem o MODIS, que não tem as bandas de cor.
SATELITES_SEM_NUVENS = SATELITES_BDC[:3]
COMPOSICOES = ["Cor verdadeira (vermelho, verde e azul)", "Falsa-cor (infravermelho, vermelho e verde)"]
PERIODOS_DO_RADAR = ["Safra de verão: out, dez e fev", "Safra e safrinha: nov, jan e abr", "Seca e chuva: ago, dez e abr", "Os 3 últimos meses completos", "Os meses do campo Meses"]
SATELITES_DAS_CENAS = ["Sentinel-2 L2A (10 m, desde 2018)", "Landsat Coleção 2 (30 m, desde 1985)", "HLS: Landsat e Sentinel-2 da NASA (30 m, login Earthdata)"]
# As partes do texto Sobre (as mesmas de src/dialogos.rs).
# As partes do Sobre, nas abas da janela do comando e do fim do painel: o valor e o rótulo (os
# mesmos de src/lib.rs, PARTES_SOBRE, e de src/dialogos.rs).
PARTES_SOBRE = [("autoria", "Autoria"), ("fontes", "Fontes dos dados"), ("contribuir", "Como contribuir")]
# As escolhas do turno da temperatura do JAXA (as mesmas de src/dialogos.rs).
TURNOS_JAXA = ["De dia (por volta das 10h30)", "À noite (por volta das 22h30)"]
CAMPOS_JAXA = [
    {"name": "inicio", "label": "Início (dd/mm/aaaa)", "kind": "text", "help": "O primeiro dia do período (vale o mês dele). Vazio: os 3 meses até o último com dados."},
    {"name": "fim", "label": "Fim (dd/mm/aaaa)", "kind": "text", "help": "O último dia do período. Vazio: o fim do último mês com dados. Até 5 anos."},
    {"name": "estatistica", "label": "Resumo dos meses", "kind": "choice", "required": True, "choices": ESTATISTICAS_BDC, "default": ESTATISTICAS_BDC[0], "help": "A média dos meses do período, a máxima, a mínima ou o desvio-padrão (o quanto variou)."},
]
PARAMS_JAXA = "\"inicio\"?, \"fim\"?: dd/mm/aaaa ou aaaa-mm-dd (padrão: os 3 meses até o último com dados), \"estatistica\"?: \"media\" (padrão) | \"maxima\" | \"minima\" | \"desvio\""
FIM_JAXA = " Do JAXA Earth (a agência espacial do Japão), por mês, lido só na área pelo RustGIS (sem login) e recortado pelo contorno, na resolução original do dado (células de 2,8 a 22 km, em graus), fora da grade do projeto: o mapa mostra o padrão regional. Sem período, os 3 meses até o último com dados. Uso livre com o crédito \"JAXA\"; uso comercial, avisando a JAXA antes. Precisa de um RustGIS com o resumo de um cubo STAC (cube.reduce, desde a 0.6.0); só no app desktop e no rustgis-cli."
CAMPOS_BDC = [
    {"name": "satelite", "label": "Satélite", "kind": "choice", "required": True, "choices": SATELITES_BDC, "default": SATELITES_BDC[0], "help": "O cubo de 16 dias do INPE: o Sentinel-2 tem o detalhe (10 m) e começa em 2017; o Landsat vai até 1990, a 30 m; o CBERS-4 WFI, satélite sino-brasileiro, a 64 m; o MODIS, a 250 m, desde 2000, para áreas grandes."},
    {"name": "indice", "label": "Índice", "kind": "choice", "required": True, "choices": INDICES_BDC, "default": INDICES_BDC[0], "help": "O NDVI mede o verde da vegetação; o EVI satura menos nas florestas densas."},
    {"name": "inicio", "label": "Início (dd/mm/aaaa)", "kind": "text", "help": "A primeira data. Vazio: 3 meses antes do fim."},
    {"name": "fim", "label": "Fim (dd/mm/aaaa)", "kind": "text", "help": "A última data. Vazio: a mais recente do cubo. O período vai de 16 dias a 3 anos."},
]

# Os comandos que não vêm da tabela, com o grupo da aba em que ficam. Na aba, o grupo Área
# tem o painel (a escolha do território pelo nome), a área pela seleção e o desenho; o comando
# area-municipio fica para scripts e para a linha de comando.
AREA = [
    {
        "id": "area-selecao",
        "label": "Área:\nseleção",
        "help": "Torna a área do BrasilData os polígonos selecionados da camada ativa (por exemplo, um município trazido por Municípios).",
        "icon": "select_loc",
        "params": "{}",
    },
    {
        "id": "area-desenho",
        "label": "Área:\ndesenho",
        "help": "Desenhe a área no mapa: o primeiro clique neste botão liga a ferramenta (clique nos cantos do polígono e dê um duplo clique para fechá-lo); o segundo faz do desenho a área do BrasilData.",
        "icon": "polygon_tool",
        "params": "{}",
    },
    {
        "id": "area-municipio",
        "label": "Área:\nmunicípio",
        "help": "Torna um município a área do BrasilData, com o limite do IBGE que vem no plugin: o nome ou o código vêm da janela do comando (pela Busca de comandos). A árvore Limites políticos, no painel Área de trabalho, faz o mesmo.",
        "icon": "locate",
        "params": "{\"nome\": nome do município (\"Teresina\", \"Bom Jesus/PI\"), \"uf\"?: sigla, quando o nome se repete} | {\"codigo\": código do IBGE, 7 dígitos}",
        "form": [
            {"name": "nome", "label": "Município", "kind": "text", "required": True, "help": "O nome do município (Viçosa, Bom Jesus/PI) ou o código do IBGE, de 7 dígitos (3171303). Ele vira a área de trabalho, com o limite do IBGE que vem no plugin."},
            {"name": "uf", "label": "UF", "kind": "text", "help": "A sigla do estado (MG), quando o nome se repete em mais de um."},
        ],
    },
    {
        "id": "grade",
        "label": "Grade do\nprojeto",
        "help": "A grade em que os rasters do BrasilData chegam (a Elevação, e depois os temas rasterizados): o sistema de coordenadas e o tamanho das células, no retângulo da área, como a camada BrasilData: grade. A célula e o sistema vêm da janela do comando; num RustGIS sem janelas de plugin, do painel Área de trabalho. Rasters na mesma grade têm as mesmas linhas e colunas. Uma área nova refaz a grade: o sistema e a célula escolhidos ficam, e a célula padrão dá lugar à da área nova.",
        "icon": "resample",
        "params": "{\"celula\"?: tamanho da célula em metros, de 1 a 10.000 (padrão: com crs, o da área; sem ele, o do painel, ou 30), \"crs\"?: código EPSG em metros (31983, \"EPSG:5880\") ou \"automatico\" (UTM do fuso, ou o Albers se a área passa de um fuso), \"policonica\" (que o RustGIS 0.5.0 ainda não projeta) ou \"albers\" (EPSG:10857, o do IBGE)}",
        "form": [
            {"name": "celula", "label": "Célula (m; vazio: a padrão)", "kind": "number", "help": "O lado das células, em metros, de 1 a 10.000: 30 m é o do Copernicus e do Landsat; 1.000 m serve a um estado inteiro. Vazio: a padrão da área, de 30 m num município a 500 m no Brasil (ou maior, com a extensão Imagens do RustGIS desligada)."},
            {"name": "crs", "label": "Sistema", "kind": "choice", "required": True, "choices": SISTEMAS, "default": SISTEMAS[0], "help": "O sistema de coordenadas da grade. O automático escolhe o UTM SIRGAS 2000 do fuso da área, ou o Albers do IBGE quando ela passa de um fuso; o Albers preserva as áreas; a Policônica é a do mapa do Brasil (o RustGIS 0.5.0 ainda não a projeta)."},
            {"name": "epsg", "label": "Outro sistema (EPSG)", "kind": "text", "help": "Um código EPSG em metros (31983 é o UTM 23S SIRGAS 2000). Preenchido, vale no lugar do sistema acima."},
        ],
    },
]
NA_ABA_AREA = ["panel", "area-selecao", "area-desenho", "grade"]
# A verificação de atualização fica no fim do grupo Área, depois das fontes.
# Os comandos do painel, que não vão para a aba.
DO_PAINEL = [
    {
        "id": "painel",
        "label": "Atualizar painel",
        "help": "O estado do painel Área de trabalho: a árvore Limites políticos, a área e a grade.",
        "icon": "map",
        "params": "{}",
    },
    {
        "id": "escolher-area",
        "label": "Escolher área",
        "help": "O nó escolhido na árvore Limites políticos vira a área: o Brasil, uma grande região, um estado, uma mesorregião, uma microrregião ou um município, com o limite do IBGE que vem no plugin. Ou o retângulo arrastado no mapa pelo botão Área: retângulo no mapa.",
        "icon": "locate",
        "params": "{\"no\": \"br\" | \"reg:2\" | \"uf:PI\" | \"meso:2204\" | \"micro:22010\" | \"mun:2211001\"} | {\"retangulo\": [oeste, sul, leste, norte] em graus} (por script), ou o nó escolhido na árvore limites do painel, ou o retângulo do painel",
    },
]
ARVORE = "Clique no Brasil, numa grande região, estado, mesorregião, microrregião ou município (divisão do IBGE de 1989): ele vira a área de trabalho. O triângulo abre o ramo, e a caixa busca pelo nome. A busca acha qualquer um dos 5.570 municípios (num RustGIS 0.5.0 ou 0.6.0, que guarda só 5.000 nós por árvore, parte do Sul e o Centro-Oeste ficam de fora). Os limites vêm no plugin (IBGE), sem depender da rede; para o contorno exato, traga a camada de Limites e use Área: seleção."
PAINEL = {
    "title": "Área de trabalho",
    "icon": "map",
    "help": "Escolha a área de trabalho nos limites políticos (Brasil, grandes regiões, estados, meso e microrregiões, municípios), num retângulo no mapa, na seleção ou num desenho, a grade dos rasters e o ano do MapBiomas.",
    "state": "painel",
    "items": [
        {"kind": "text", "id": "area", "label": "Área de trabalho"},
        {
            "kind": "tree",
            "id": "limites",
            "label": "Limites políticos",
            "help": ARVORE,
            "search": True,
            "command": "escolher-area",
        },
        {
            "kind": "pick",
            "id": "retangulo",
            "label": "Área: retângulo no mapa",
            "shape": "box",
            "help": "Clique e arraste um retângulo no mapa: ele vira a área de trabalho. Esc desiste.",
            "command": "escolher-area",
        },
        {"kind": "button", "command": "area-selecao"},
        {"kind": "button", "command": "area-desenho"},
        {"kind": "text", "id": "grade-texto", "label": "Grade do projeto"},
        {
            "kind": "slider",
            "id": "grade-celula",
            "label": "Grade: célula",
            "help": "O tamanho das células da grade, de 10 m a 1 km. Vale quando você clicar em Grade do projeto num RustGIS sem janelas de plugin; com elas, a janela do comando tem a célula.",
            "min": 0,
            "max": 8,
            "default": 2,
            "steps": True,
        },
        {
            "kind": "slider",
            "id": "grade-sistema",
            "label": "Grade: sistema",
            "help": "O sistema de coordenadas da grade: o automático (UTM SIRGAS 2000 do fuso da área, ou o Albers do IBGE quando a área passa de um fuso), a Policônica do Brasil (EPSG:5880, que o RustGIS 0.5.0 ainda não projeta) ou o Albers do IBGE (EPSG:10857), que preserva as áreas. Vale quando você clicar em Grade do projeto num RustGIS sem janelas de plugin; com elas, a janela do comando tem o sistema.",
            "min": 0,
            "max": 2,
            "default": 0,
            "steps": True,
        },
        {"kind": "button", "command": "grade"},
        {
            "kind": "slider",
            "id": "mapbiomas-ano",
            "label": "MapBiomas: ano",
            "help": "O ano do mapa de uso e cobertura do MapBiomas (Coleção 11), de 1985 a 2025. Vale quando você clicar em Uso e cobertura (MapBiomas), aqui ou na aba, num RustGIS sem janelas de plugin; com elas, a janela do comando tem o ano.",
            "min": 1985,
            "max": 2025,
            "default": 2025,
            "steps": True,
        },
        {"kind": "button", "command": "mapbiomas-cobertura"},
        {
            "kind": "slider",
            "id": "risco-fogo-mes",
            "label": "Risco de fogo: mês",
            "help": "O mês da climatologia do Risco de Fogo do INPE (a média de 2001 a 2025 desse mês). Vale quando você clicar em Risco de fogo (INPE), aqui ou na aba Queimadas, num RustGIS sem janelas de plugin; com elas, a janela do comando tem o mês.",
            "min": 1,
            "max": 12,
            "default": 9,
            "steps": True,
        },
        {"kind": "button", "command": "risco-fogo"},
        {
            "kind": "text",
            "id": "amostra-texto",
            "label": "Amostragem de campo",
            "text": "Pontos para ir a campo, sorteados dentro da área: aleatória simples, estratificada (pelas classes de uma camada de polígonos, como Solos: clique nela no painel Camadas antes) ou sistemática (uma grade). O mesmo sorteio dá os mesmos pontos.",
        },
        {
            "kind": "slider",
            "id": "amostra-pontos",
            "label": "Amostragem: pontos",
            "help": "Quantos pontos sortear, de 5 a 500, na aleatória simples e na estratificada. Por script, até 2.000.",
            "min": 0,
            "max": 13,
            "default": 5,
            "steps": True,
        },
        {
            "kind": "slider",
            "id": "amostra-espacamento",
            "label": "Amostragem: espaçamento",
            "help": "A distância entre os pontos da amostragem sistemática, de 50 m a 10 km.",
            "min": 0,
            "max": 8,
            "default": 4,
            "steps": True,
        },
        {
            "kind": "slider",
            "id": "amostra-sorteio",
            "label": "Amostragem: sorteio",
            "help": "O número do sorteio. O mesmo número, na mesma área e com o mesmo método, dá os mesmos pontos; outro número dá outra amostra.",
            "min": 1,
            "max": 20,
            "default": 1,
            "steps": True,
        },
        {"kind": "button", "command": "amostra-aleatoria"},
        {"kind": "button", "command": "amostra-estratificada"},
        {"kind": "button", "command": "amostra-sistematica"},
    ],
}

# A amostragem de campo, num menu do grupo Área (e com os controles no painel).
AMOSTRAGEM = [
    {
        "id": "amostra-aleatoria",
        "label": "Aleatória simples",
        "help": "Amostragem aleatória simples: pontos para ir a campo, sorteados dentro da área de trabalho, todos com a mesma chance, na camada BrasilData: amostragem aleatória (rótulo, método, sorteio, longitude e latitude SIRGAS 2000). O número de pontos, o sorteio e o arquivo de pontos vêm da janela do comando; num RustGIS sem janelas de plugin, do painel Área de trabalho.",
        "icon": "hull",
        "params": "{\"pontos\"?: de 1 a 500 (padrão: o do painel, ou 30), \"sorteio\"?: número a partir de 1 (padrão: o do painel, ou 1), \"arquivo\"?: arquivo em que os pontos são gravados (.gpkg, .shp, .geojson, .csv, .kml, .gpx; só o nome vai para a pasta do projeto)}",
        "form": [
            {"name": "pontos", "label": "Número de pontos", "kind": "number", "required": True, "default": 30, "help": "De 1 a 500 pontos, sorteados dentro da área de trabalho."},
            {"name": "sorteio", "label": "Sorteio", "kind": "number", "default": 1, "help": "O número do sorteio, a partir de 1. O mesmo número, na mesma área e com o mesmo método, dá os mesmos pontos; outro número dá outra amostra."},
            {"name": "arquivo", "label": "Arquivo de pontos", "kind": "text", "default": "amostragem_aleatoria.gpkg", "help": "O arquivo em que os pontos são gravados: só o nome vai para a pasta do projeto; também aceita um caminho completo. Formatos: .gpkg (o padrão), .shp, .geojson, .csv, .kml ou .gpx (para o GPS). Vazio: os pontos ficam só no mapa."},
        ],
    },
    {
        "id": "amostra-estratificada",
        "label": "Estratificada",
        "help": "Amostragem aleatória estratificada: os estratos são as classes de uma camada de polígonos (clique antes nela no painel Camadas, por exemplo BrasilData: Solos). Cada estrato recebe pontos na proporção da sua área dentro da área de trabalho, com pelo menos um, e os pontos caem ao acaso dentro dele. Na janela do comando ficam a camada e o campo dos estratos, o número de pontos, o mínimo por estrato, o sorteio e o arquivo de pontos; sem janela, o campo é o que tem menos classes (de 2 a 30).",
        "icon": "dissolve",
        "params": "{\"pontos\"?: de 1 a 500, \"sorteio\"?: número a partir de 1, \"camada\"?: a camada dos estratos (padrão: a ativa), \"campo\"?: o campo das classes (padrão: o de menos classes, de 2 a 30), \"minimo\"?: pontos por estrato (padrão 1), \"arquivo\"?: arquivo em que os pontos são gravados (.gpkg, .shp, .geojson, .csv, .kml, .gpx; só o nome vai para a pasta do projeto)}",
        "form": [
            {"name": "camada", "label": "Camada dos estratos", "kind": "polygonLayer", "required": True, "help": "Os polígonos que dividem a área em estratos, como BrasilData: Solos ou a camada das classes do MapBiomas."},
            {"name": "campo", "label": "Campo das classes", "kind": "field", "help": "O campo que dá o estrato de cada polígono. Vazio: o que tem menos classes, de 2 a 30."},
            {"name": "pontos", "label": "Número de pontos", "kind": "number", "required": True, "default": 30, "help": "De 1 a 500 pontos no total, repartidos entre os estratos na proporção da área de cada um."},
            {"name": "minimo", "label": "Mínimo por estrato", "kind": "number", "default": 1, "help": "Quantos pontos cada estrato recebe pelo menos, mesmo os pequenos."},
            {"name": "sorteio", "label": "Sorteio", "kind": "number", "default": 1, "help": "O número do sorteio, a partir de 1. O mesmo número, na mesma área e com o mesmo método, dá os mesmos pontos; outro número dá outra amostra."},
            {"name": "arquivo", "label": "Arquivo de pontos", "kind": "text", "default": "amostragem_estratificada.gpkg", "help": "O arquivo em que os pontos são gravados: só o nome vai para a pasta do projeto; também aceita um caminho completo. Formatos: .gpkg (o padrão), .shp, .geojson, .csv, .kml ou .gpx (para o GPS). Vazio: os pontos ficam só no mapa."},
        ],
    },
    {
        "id": "amostra-sistematica",
        "label": "Sistemática (grade)",
        "help": "Amostragem sistemática: uma grade de pontos dentro da área de trabalho, com o espaçamento escolhido e a origem sorteada, numerada em zigue-zague de norte a sul, na camada BrasilData: amostragem sistemática. O espaçamento, o sorteio e o arquivo de pontos vêm da janela do comando; num RustGIS sem janelas de plugin, do painel.",
        "icon": "graticule",
        "params": "{\"espacamento\"?: metros, de 1 a 100.000 (padrão: o do painel, ou 500), \"sorteio\"?: número a partir de 1 (a origem da grade), \"arquivo\"?: arquivo em que os pontos são gravados (.gpkg, .shp, .geojson, .csv, .kml, .gpx; só o nome vai para a pasta do projeto)}",
        "form": [
            {"name": "espacamento", "label": "Espaçamento (m)", "kind": "number", "required": True, "default": 500, "help": "A distância entre os pontos da grade, em metros, de 1 a 100.000. A grade tem no máximo 2.000 pontos no retângulo da área."},
            {"name": "sorteio", "label": "Sorteio", "kind": "number", "default": 1, "help": "O número do sorteio, a partir de 1: ele sorteia a origem da grade. O mesmo número, na mesma área, dá a mesma grade."},
            {"name": "arquivo", "label": "Arquivo de pontos", "kind": "text", "default": "amostragem_sistematica.gpkg", "help": "O arquivo em que os pontos são gravados: só o nome vai para a pasta do projeto; também aceita um caminho completo. Formatos: .gpkg (o padrão), .shp, .geojson, .csv, .kml ou .gpx (para o GPS). Vazio: os pontos ficam só no mapa."},
        ],
    },
]
# Os comandos que vão no fim de um grupo da aba: as fontes, com a área.
FIM = [
    (
        "Área",
        {
            "id": "layout",
            "label": "Layout",
            "help": "Uma folha pronta para exportar, com o dado principal do BrasilData no mapa (a camada visível mais acima): o nome da área no título, o que é o dado no subtítulo, a barra de cores com a unidade ou a legenda das classes, as fontes, a projeção da grade do projeto, a grade em metros e a localização. O mapa passa para a projeção da grade, a área fica só com o contorno e a grade sai da vista. O formato (folha ou figura), a orientação e o estilo da folha vêm da janela do comando. Um novo clique refaz a folha.",
            "icon": "new_layout",
            "params": "{\"perfil\"?: a4 (padrão), a3, a2, a4-portrait, a4-landscape... ou figure-1col, figure-2col, thesis-full, \"orientacao\"?: automatica (padrão), retrato ou paisagem (só nas folhas), \"estilo\"?: classic (padrão), banner, panel, editorial, modular ou poster}",
            "form": [
                {"name": "perfil", "label": "Formato", "kind": "choice", "required": True, "choices": PERFIS, "default": PERFIS[0], "help": "Uma folha (A4, A3, A2) com título, fontes e localização; ou uma figura para artigo ou tese, só o mapa, com o título e a fonte para a legenda da figura."},
                {"name": "orientacao", "label": "Orientação da folha", "kind": "choice", "required": True, "choices": ORIENTACOES, "default": ORIENTACOES[0], "help": "A folha em pé (retrato) ou deitada (paisagem); na automática, a que der o mapa maior. As figuras de artigo e de tese têm o tamanho fixo e não usam."},
                {"name": "estilo", "label": "Estilo da folha", "kind": "choice", "required": True, "choices": ESTILOS, "default": ESTILOS[0], "help": "A arrumação da folha: o título sobre o mapa (clássico), numa faixa colorida, num painel ao lado, em letras grandes (editorial), em cartões (modular) ou numa página colorida (pôster). As figuras não usam."},
            ],
        },
    ),
    (
        "Área",
        {
            "id": "fontes",
            "label": "Fontes",
            "help": "A fonte e a licença de cada camada do BrasilData que está no mapa, para a citação, na tabela BrasilData: fontes (salva com o projeto).",
            "icon": "table",
            "params": "{}",
        },
    ),
    (
        "Área",
        {
            "id": "atualizacao",
            "label": "Verificar\natualização",
            "help": "Compara esta versão do BrasilData com a última publicada no GitHub e diz como atualizar: pelo Gerenciador de plugins, se ele veio do registro, ou pelo arquivo .rgplugin da release.",
            "icon": "redo",
            "params": "{}",
        },
    ),
    (
        "Área",
        {
            "id": "sobre",
            "label": "Sobre",
            "help": "A autoria, as fontes dos dados e como contribuir, cada uma numa aba da janela. As mesmas abas estão no fim do painel Área de trabalho.",
            "icon": "about",
            "params": "{\"parte\"?: \"tudo\" (padrão) | \"autoria\" | \"fontes\" | \"contribuir\"}",
            "form": [
                {"name": "parte", "label": "Parte", "kind": "choice", "tabs": True, "required": True, "choices": [r for _, r in PARTES_SOBRE], "default": PARTES_SOBRE[0][1], "help": "A parte do texto Sobre que a aba mostra."},
            ],
        },
    ),
]

# A seção Sobre: a autoria e o resto, no fim do painel (o RustGIS não tem janela de texto para um
# plugin, e um comando não abre o painel) e, resumida, no aviso do botão Sobre. O autor, a
# licença e o repositório são os do manifesto.
# As fontes fora do fontes.csv, depois dos órgãos das camadas vetoriais.
OUTRAS_FONTES = [
    "Copernicus DEM GLO-30 (DLR e Airbus, pelo Planetary Computer)",
    "Banco Central (Pix e crédito rural)",
    "TSE",
    "Novo CAGED (IPEA Data)",
    "Ministério da Saúde (CNES, pelo geobr do Ipea)",
    "Open-Meteo (previsão do ECMWF, da NOAA e do DWD)",
    "CHIRPS v3 (Climate Hazards Center, UCSB)",
    "Copernicus Land Monitoring Service (pelo Copernicus Data Space)",
]
# O RustGIS aceita até 2.000 caracteres num texto declarado do painel e corta um aviso em 500
# (com o "BrasilData: " na frente).
MAX_SOBRE = 2000
MAX_AVISO = 500 - len("BrasilData: ")


def sobre(linhas: list[dict]) -> tuple[str, str]:
    """O texto da seção Sobre e o aviso curto do botão."""
    # Os órgãos das camadas vetoriais, do que tem mais camadas ao que tem menos.
    conta: dict[str, int] = {}
    for l in linhas:
        o = l["fonte"].split(",")[0].strip()
        conta[o] = conta.get(o, 0) + 1
    orgaos = sorted(conta, key=lambda o: -conta[o])
    texto = "\n\n".join(
        [
            AUTORIA,
            f"Fontes dos dados: {', '.join(orgaos[:-1])} e {orgaos[-1]}, pelos serviços de cada órgão; "
            f"{'; '.join(OUTRAS_FONTES[:-1])} e {OUTRAS_FONTES[-1]}.",
            "Como contribuir: sentiu falta de algum dado? Abra uma issue em "
            f"{REPOSITORIO}/issues com o nome do dado, o órgão que o publica, o endereço do serviço "
            "(WFS, ArcGIS REST, API ou arquivo) e para que você o usaria. Para trazer a fonte você "
            "mesmo, acrescente uma linha ao fontes.csv, rode python scripts/gerar.py e abra um pull "
            "request. Correções, avisos de serviço fora do ar e relatos de uso também são bem-vindos.",
        ]
    )
    aviso = (
        f"BrasilData {VERSAO}, do {AUTOR_SOBRE} (LABGEO/UFV), sob a licença {LICENCA}: {REPOSITORIO}. A autoria, as fontes "
        "dos dados e como contribuir estão nas abas Sobre, no fim do painel Área de trabalho."
    )
    if len(texto) > MAX_SOBRE:
        sys.exit(f"o texto Sobre tem {len(texto)} caracteres; o RustGIS aceita até {MAX_SOBRE}")
    if len(aviso) > MAX_AVISO:
        sys.exit(f"o aviso Sobre tem {len(aviso)} caracteres; o RustGIS corta em {MAX_AVISO}")
    return texto, aviso


# Comandos que não vêm da tabela e ficam num grupo da aba: (tópico, subtópico ou None, comando).
# Os comandos cujos dados pedem o login Earthdata: o RustGIS (desde o #2378) desenha uma chave no
# botão, verde com o token guardado e vermelha sem ele; os anteriores ignoram o campo "login".
LOGIN_EARTHDATA = {
    "gedi-altura", "gedi-biomassa", "gedi-cobertura",
    "radar",
    "nisar", "nisar-cor", "nisar-tempo",
    "dist",
    # O metano pede o login só no realce (as plumas vêm do catálogo, sem ele): fica de fora.
    "emit-cobertura",
}

# Os que pedem o do Copernicus Data Space.
LOGIN_COPERNICUS = {"ndvi-copernicus"}

EM_MENUS = [
    (
        "Território",
        "Zoneamento ecológico-econômico",
        {
            "id": "zee-estado",
            "label": "ZEE do estado da área",
            "help": "As zonas do Zoneamento Ecológico-Econômico (ZEE) do estado ou dos estados que a área cruza, pela fonte aberta de cada um: o Distrito Federal (SISDIA), o Paraná (o ZEE estadual e o do litoral, do IAT), Sergipe (o costeiro, do SIGERCO), Minas Gerais (IDE-Sisema) e Rondônia (SEDAM, só no desktop). Cada zona numa cor, com a sigla ou o código. Para os outros estados, o aviso diz o que existe (a lei, a escala) e por que não vem: servidor fora do ar, fechado com senha, só em PDF ou zoneamento não instituído.",
            "icon": "polygon_layer",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "População",
        {
            "id": "censo-setores",
            "label": "Setores censitários (IBGE)",
            "help": "Os setores censitários de 2022 da área, com pessoas e domicílios (IBGE, agregados por setores): o GeoPackage de cada UF, recortado pela área, com os campos v0001 a v0007 do IBGE renomeados (pessoas, domicilios, dom_particulares, dom_coletivos, media_moradores, prop_imputados, dom_part_ocupados; o código de cada um fica na tabela Fontes). Com um tema, a camada ganha o valor dele (água, esgoto, lixo, alfabetização, cor ou raça, idade ou renda) e é pintada por ele. No app web, um segundo clique recorta.",
            "icon": "polygon_layer",
            "params": "{\"tema\"?: \"basico\" (padrão) | \"agua\" | \"esgoto\" | \"lixo\" | \"alfabetizacao\" | \"negros\" | \"criancas\" | \"idosos\" | \"renda\" (só no desktop)}",
            "form": [
                {"name": "tema", "label": "Tema", "kind": "choice", "required": True, "choices": TEMAS_SETORES, "default": TEMAS_SETORES[0], "help": "O que mostrar em cada setor. Onde o IBGE omite o número por sigilo, o setor fica sem valor."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "População",
        {
            "id": "ghsl",
            "label": "Assentamentos humanos 1975–2030 (GHSL, JRC)",
            "help": "O Global Human Settlement Layer da Comissão Europeia (JRC, R2023A): a população (habitantes por km²) e a área construída (% da célula) a 90 m, ou o grau de urbanização da ONU a 1 km (do centro urbano à área rural de muito baixa densidade), de 5 em 5 anos de 1975 a 2030 (2025 e 2030 são projeções); ou a altura média das construções em 2018. Serve para ver o crescimento das cidades no tempo, comparável entre países. Só a área, lida do arquivo do mundo, posta na grade do projeto e recortada pelo contorno; sem login. Licença CC BY 4.0.",
            "icon": "raster_layer",
            "params": "{\"camada\"?: \"populacao\" (padrão) | \"construido\" | \"altura\" | \"urbanizacao\", \"ano\"?: 1975 a 2030, de 5 em 5 (padrão 2020; a altura só tem 2018), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "camada", "label": "Camada", "kind": "choice", "required": True, "choices": CAMADAS_GHSL, "default": CAMADAS_GHSL[0], "help": "A população e a área construída a 90 m; o grau de urbanização em classes, a 1 km; a altura das construções só em 2018."},
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2020, "help": "De 1975 a 2030, de 5 em 5 (2025 e 2030 são projeções). A altura das construções só tem 2018."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "População",
        {
            "id": "censo-municipios",
            "label": "Censos por município (IBGE)",
            "help": "População, área e densidade de 2022 (Censo Demográfico) e estabelecimentos agropecuários e agricultura familiar de 2017 (Censo Agropecuário), do IBGE. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem. Com um indicador de 2010, lê os microdados da amostra daquele Censo (renda, pobreza, analfabetismo, ensino, ocupação) e aceita o recorte por sexo, cor ou raça, área urbana ou rural e idade; só no computador, com o RustGIS 0.11.0 ou mais novo.",
            "icon": "field",
            "params": "{\"indicador\"?: \"atual\" (padrão: 2022 e 2017) | da amostra de 2010, só no computador: \"renda\" | \"pobreza\" | \"analfabetismo\" | \"ensino-medio\" | \"ensino-superior\" | \"ocupadas\", e o recorte dela: \"sexo\"?: \"homens\" | \"mulheres\", \"cor\"?: \"branca\" | \"negra\" | \"preta\" | \"parda\" | \"indigena\", \"situacao\"?: \"urbana\" | \"rural\", \"idade_min\"?, \"idade_max\"?: anos}",
            "form": [
                {"name": "indicador", "label": "Indicador", "kind": "choice", "required": True, "choices": INDICADORES_2010, "default": INDICADORES_2010[0], "help": "Os de 2010 saem dos microdados da amostra do Censo, só no RustGIS do computador, e aceitam o recorte abaixo."},
                {"name": "sexo", "label": "Sexo (2010)", "kind": "choice", "choices": ["Todos", "Homens", "Mulheres"], "default": "Todos"},
                {"name": "cor", "label": "Cor ou raça (2010)", "kind": "choice", "choices": ["Todas", "Branca", "Preta ou parda", "Preta", "Parda", "Indígena"], "default": "Todas"},
                {"name": "situacao", "label": "Situação (2010)", "kind": "choice", "choices": ["Urbana e rural", "Urbana", "Rural"], "default": "Urbana e rural"},
                {"name": "idade_min", "label": "Idade mínima (2010)", "kind": "number", "help": "Em anos. Vazio: sem limite."},
                {"name": "idade_max", "label": "Idade máxima (2010)", "kind": "number", "help": "Em anos. Vazio: sem limite."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "Economia",
        {
            "id": "indicadores-pix",
            "label": "Pix (Banco Central)",
            "help": "O Pix do último mês completo: valor pago e recebido (R$), transações pagas e pessoas físicas pagadoras. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem.",
            "icon": "field",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Agricultura",
        {
            "id": "indicadores-credito",
            "label": "Crédito rural de custeio (Banco Central)",
            "help": "O custeio do último ano completo, do SICOR: total, Pronaf, agrícola e pecuário (R$) e área (ha). O SICOR é lento: cerca de 10 s para cada 6 municípios. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem.",
            "icon": "field",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Agricultura",
        {
            "id": "agroindustria",
            "label": "Silos, frigoríficos e usinas (WRI)",
            "help": "Onde a produção agropecuária da área é armazenada, abatida e processada, do levantamento Soft Commodity Infrastructure do WRI: os silos e armazéns de grãos da CONAB (com a capacidade estática em t), os frigoríficos e laticínios de inspeção federal (SIF) ou estadual e municipal (SISBI) e as usinas de açúcar e etanol da ANP. Pontos recortados pela área, lidos no lugar do Source Cooperative; sem login. Licença CC BY 4.0.",
            "icon": "point_layer",
            "params": "{\"tipo\"?: \"silos\" (padrão) | \"frigorificos-sif\" | \"frigorificos-sisbi\" | \"usinas\"}",
            "form": [
                {"name": "tipo", "label": "Estabelecimentos", "kind": "choice", "required": True, "choices": TIPOS_AGRO, "default": TIPOS_AGRO[0], "help": "As usinas ficam no centro do município, sem a coordenada da usina."},
            ],
        },
    ),
    (
        "Água",
        "Hidrografia",
        {
            "id": "fbds-hidrografia",
            "label": "Hidrografia em alta resolução (FBDS)",
            "help": "A hidrografia do Mapeamento em Alta Resolução dos Biomas Brasileiros da FBDS (Fundação Brasileira para o Desenvolvimento Sustentável), na escala 1:25.000, vetorizada de imagens de satélite de alta resolução: os rios de margem simples (linhas) e de margem dupla (polígonos dos rios com mais de 10 m), as massas d'água naturais e artificiais, as nascentes e, à escolha, a APP ripária (faixas de 30, 50 ou 100 m) e o uso do solo dentro dela. Os shapefiles de cada município da área (até 20), lidos do repositório geo.fbds.org.br, juntados e recortados pelo contorno. Todo o país, menos o Pampa (RS) e parte do Pantanal. Em Minas Gerais, com o servidor da FBDS fora do ar ou no app web (que ele recusa), as camadas de água vêm da cópia da IDE-Sisema (sem as APPs); fora de MG, só no app desktop. Uso irrestrito, com a citação da FBDS.",
            "icon": "line_layer",
            "params": "{\"camada\"?: \"hidrografia\" (padrão: rios, massas d'água e nascentes) | \"rios-simples\" | \"rios-duplos\" | \"massas\" | \"nascentes\" | \"app\" | \"app-uso\"}",
            "form": [
                {"name": "camada", "label": "Camada", "kind": "choice", "required": True, "choices": CAMADAS_FBDS, "default": CAMADAS_FBDS[0], "help": "A hidrografia traz as quatro camadas de água; a APP e o uso do solo na APP vêm à parte."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "Agricultura",
        {
            "id": "censo-agro",
            "label": "Censo Agropecuário 2017 (IBGE)",
            "help": "Do Censo Agropecuário de 2017 (IBGE): estabelecimentos e agricultura familiar, utilização das terras (lavouras, pastagens e matas, ha), bovinos, pessoal ocupado, tratores, irrigação, uso de agrotóxicos, energia elétrica, orientação técnica e valor da produção (mil R$). Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem; o painel Fontes diz o que é cada campo.",
            "icon": "field",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Agricultura",
        {
            "id": "censo-agroecologia",
            "label": "Agroecologia (Censo Agropecuário 2017)",
            "help": "Práticas agroecológicas do Censo Agropecuário de 2017 (IBGE), em número de estabelecimentos: agricultura ou pecuária orgânica, associação a cooperativa ou entidade, práticas de conservação (plantio em nível, rotação de culturas, pousio, proteção de encostas, recuperação de mata ciliar, reflorestamento de nascentes, manejo florestal), plantio direto (e sua área), cultivo mínimo, adubação orgânica ou química, quem não usou agrotóxicos e a área de sistemas agroflorestais (ha). Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem; o painel Fontes diz o que é cada campo.",
            "icon": "field",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Agricultura",
        {
            "id": "glw-rebanhos",
            "label": "Rebanhos por km² (GLW4, FAO)",
            "help": "Quantos animais por km² em 2020, a 5′ (cerca de 10 km): bovinos, búfalos, suínos, galinhas, caprinos ou ovinos, do Gridded Livestock of the World (GLW4) da FAO, sem login. É um modelo que reparte os totais dos censos pelo clima, pela vegetação e pela população: mostra onde os animais se concentram, e não serve para contar os de um município. Em Santa Catarina, os suínos, as galinhas, os caprinos e os ovinos saem muito abaixo do real. Fora do estado, os bovinos de cada estado vão de 0,7 a 1,3 vez o do IBGE, e as outras espécies, de metade a quase cinco vezes (os búfalos, mais ainda). Só a área, lida do arquivo mundial e recortada pelo contorno; numa grade mais fina que 10 km, fica na resolução do dado. Só no app desktop e no rustgis-cli.",
            "icon": "graduated",
            "params": "{\"especie\"?: \"bovinos\" (padrão) | \"bufalos\" | \"suinos\" | \"galinhas\" | \"caprinos\" | \"ovinos\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "especie", "label": "Espécie", "kind": "choice", "required": True, "choices": ESPECIES_GLW, "default": ESPECIES_GLW[0], "help": "Cabeças por km². Cada espécie tem a escala de cores dela. As galinhas incluem os frangos de corte (os galináceos do IBGE)."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "Eleições",
        {
            "id": "indicadores-tse",
            "label": "Eleitorado e comparecimento (TSE)",
            "help": "Eleitorado, comparecimento e abstenção (%) no 1º turno de 2026 e de 2024, da divulgação oficial do TSE. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem.",
            "icon": "field",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Economia",
        {
            "id": "indicadores-caged",
            "label": "Emprego formal (Novo CAGED)",
            "help": "Admissões, desligamentos e saldo nos últimos 12 meses e o saldo do último mês, do Novo CAGED (IPEA Data), num retrato que vem com o plugin. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem.",
            "icon": "field",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        None,
        {
            "id": "indicadores-todos",
            "label": "Todos os indicadores",
            "help": "Censos, Censo Agropecuário, agroecologia, Pix, crédito rural, eleições, emprego formal, saúde, emissões, autos do IBAMA, conectividade, eleitos de 2024, mortes violentas e religião, de uma vez. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem. No desktop, se o tempo de uma chamada acabar, o aviso pede um novo clique, que continua de onde parou.",
            "icon": "stats",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Saúde",
        {
            "id": "saude-estabelecimentos",
            "label": "Estabelecimentos de saúde (CNES, DATASUS)",
            "help": "Os estabelecimentos de saúde ativos na área, do CNES do Ministério da Saúde (competência 04/2026, pelo geobr do Ipea), com nome, tipo, natureza jurídica, gestão e bairro. Os de pessoa física e de empresário individual, cujo nome é o de uma pessoa, ficam de fora. Só no desktop: o primeiro clique abre o arquivo do Brasil (98 MB, lido aos pedaços), o segundo recorta pela área.",
            "icon": "point_layer",
            "params": "{}",
        },
    ),
    (
        "Sociedade e economia",
        "Saúde",
        {
            "id": "indicadores-saude",
            "label": "Indicadores de saúde (DATASUS)",
            "help": "Saúde por município de residência. O retrato do DATASUS vem com o plugin: nascidos vivos, óbitos, mortalidade infantil e leitos. Os outros temas são baixados na hora, só no computador, com o RustGIS 0.11.0 ou mais novo: óbitos por causa (15 grupos da CID-10), nascimentos e SRAG. Os campos se somam aos da camada Indicadores por município (até 200 municípios).",
            "icon": "field",
            "params": "{\"tema\"?: \"retrato\" (padrão) | \"obitos\" | \"cesareas\" | \"baixo-peso\" | \"maes-adolescentes\" | \"pre-natal\" | \"srag\" | \"srag-covid\" | \"srag-influenza\" | \"srag-outro-virus\" | \"srag-nao-especificado\", \"ano\"?: óbitos e nascimentos, 2022 a 2024 (padrão 2024); SRAG, de 2019 em diante (padrão: o mais recente); nos óbitos, \"causa\"?: \"todas\" | \"homicidios\" | \"transito\" | \"suicidios\" | \"quedas\" | \"infarto\" | \"avc\" | \"cancer\" | \"cancer-mama\" | \"cancer-prostata\" | \"diabetes\" | \"pneumonia\" | \"covid\" | \"chagas\" | \"mal-definidas\", \"sexo\"?: \"homens\" | \"mulheres\", \"idade\"?: \"0\" | \"1-14\" | \"15-29\" | \"30-59\" | \"60\"}",
            "form": [
                {"name": "tema", "label": "Tema", "kind": "choice", "required": True, "choices": TEMAS_SAUDE, "default": TEMAS_SAUDE[0], "help": "Fora o primeiro, os temas são baixados na hora, só no RustGIS do computador. A SRAG (síndrome respiratória aguda grave) sai do banco que o Ministério da Saúde atualiza toda semana."},
                {"name": "ano", "label": "Ano (vazio: o último)", "kind": "number", "help": "Óbitos e nascimentos, de 2022 a 2024; SRAG, de 2019 em diante (o ano corrente ainda está incompleto)."},
                {"name": "causa", "label": "Causa (óbitos)", "kind": "choice", "choices": CAUSAS_DE_OBITO, "default": CAUSAS_DE_OBITO[0]},
                {"name": "sexo", "label": "Sexo (óbitos)", "kind": "choice", "choices": ["Todos", "Homens", "Mulheres"], "default": "Todos"},
                {"name": "idade", "label": "Idade (óbitos)", "kind": "choice", "choices": IDADES_SIM, "default": IDADES_SIM[0], "help": "Com sexo ou idade, o mapa mostra o número de óbitos, e não a taxa por 100 mil habitantes."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        None,
        {
            "id": "indicadores-data-commons",
            "label": "Indicadores do Brasil Data Commons",
            "help": "Indicadores por município do Brasil Data Commons (UFMG), sem login, um tema por clique: os autos de infração ambiental do IBAMA no último ano completo (total, flora, fauna, pesca, gravidade alta, pessoa jurídica e os 5 últimos anos); a conectividade da Anatel (o Índice Brasileiro de Conectividade, o 4G nos moradores e na área agrícola, a banda larga de 100 Mbps e as estações rádio base); os eleitos de 2024 (o partido do prefeito, os vereadores e as vereadoras e a maior bancada, do TSE); as mortes violentas do SIM (homicídios, suicídios e acidentes de transporte, e a taxa de homicídios, pelo Ipeadata); e a religião e o analfabetismo do Censo 2022. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem.",
            "icon": "field",
            "params": "{\"tema\"?: \"ibama\" (padrão) | \"anatel\" | \"eleitos\" | \"violencia\" | \"religiao\" | \"todos\"}",
            "form": [
                {"name": "tema", "label": "Tema", "kind": "choice", "required": True, "choices": TEMAS_DATA_COMMONS, "default": TEMAS_DATA_COMMONS[0], "help": "Cada clique traz um tema, e os campos se somam aos da camada; os cinco de uma vez demoram mais."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Uso e cobertura",
        {
            "id": "mapbiomas-cobertura",
            "label": "Uso e cobertura (MapBiomas)",
            "help": "O uso e a cobertura da terra do MapBiomas, com as cores da legenda oficial. O ano, de 1985 a 2025, vem da janela do comando; num RustGIS sem janelas de plugin, do controle MapBiomas: ano, no painel Área de trabalho (2025 até você mudar). Com uma área, de 2019 a 2024 e num RustGIS depois da 0.5.0, vem o raster das classes (Coleção 10, 30 m): só a área, recortada pelo contorno e posta na grade do projeto. Nos outros casos, um mapa para ver, do Brasil inteiro (Coleção 11), que vale por algumas horas. Cada ano vira uma camada.",
            "icon": "unique",
            "params": "{\"ano\"?: de 1985 a 2025 (padrão: o do painel, ou 2025), \"recorte\"?: false para o mapa do Brasil inteiro mesmo com área}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2025, "help": "O ano do mapa, de 1985 a 2025."},
                {"name": "recorte", "label": "Só a área (raster das classes)", "kind": "bool", "default": True, "help": "Marcado, com uma área e um ano de 2019 a 2024 num RustGIS depois da 0.5.0: o raster das classes, só a área, posto na grade do projeto. Desmarcado: o mapa do Brasil inteiro, para ver."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Uso e cobertura",
        {
            "id": "clms-cobertura",
            "label": "Cobertura da terra 100 m (Copernicus)",
            "help": "A cobertura da terra global do serviço de terra do Copernicus (CLMS Land Cover 100 m, coleção 3, feita com o satélite PROBA-V), de 2015 a 2019, com as cores e os nomes da legenda oficial: florestas fechadas e abertas, arbustos, vegetação herbácea, cultivos, área urbana, água e outras, 23 classes. Só a área: a janela lida da cópia oficial no Zenodo (sem login, licença CC BY 4.0), recortada pelo contorno e posta na grade do projeto com a classe mais frequente. As células do arquivo têm cerca de 100 m: numa grade mais fina, cada uma se repete. Áreas até uns 7° × 7° (um estado médio). Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área). Funciona no desktop e no app web.",
            "icon": "unique",
            "params": "{\"ano\"?: de 2015 a 2019 (padrão 2019)}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2019, "help": "O ano do mapa, de 2015 a 2019 (2015 é a base; 2016 a 2018, consolidados; 2019, quase em tempo real)."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Uso e cobertura",
        {
            "id": "pastagens-gpw",
            "label": "Pastagens 2000–2024 (Global Pasture Watch)",
            "help": "As pastagens a 30 m, por ano de 2000 a 2024, do Global Pasture Watch (Land & Carbon Lab e OpenGeoHub): a classe dominante (pastagem cultivada, pastagem natural ou seminatural, vegetação arbustiva aberta) ou a probabilidade de cada tipo de pastagem, de um modelo de aprendizado de máquina sobre o Landsat. Completa o MapBiomas com a separação entre o pasto plantado e o nativo. Só a área, lida do arquivo do mundo, posta na grade do projeto e recortada pelo contorno; sem login. Licença CC BY 4.0.",
            "icon": "raster_layer",
            "params": "{\"camada\"?: \"classe\" (padrão) | \"cultivada\" | \"natural\", \"ano\"?: 2000 a 2024 (padrão 2024), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "camada", "label": "Camada", "kind": "choice", "required": True, "choices": CAMADAS_GPW, "default": CAMADAS_GPW[0], "help": "A classe mais provável em cada célula, ou a probabilidade (0 a 100) de um tipo de pastagem."},
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2024, "help": "De 2000 a 2024."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Uso e cobertura",
        {
            "id": "worldcover",
            "label": "Cobertura da terra a 10 m (ESA WorldCover ou Esri)",
            "help": "A cobertura da terra a 10 m de um de dois mapas mundiais, lidos no Planetary Computer da Microsoft, sem login (licença CC BY 4.0). O ESA WorldCover, de 2020 ou 2021, feito com o Sentinel-1 e o Sentinel-2 por um consórcio liderado pela VITO, em onze classes com as cores oficiais; os dois anos usam versões diferentes do algoritmo e não se subtraem (para a mudança, o MapBiomas). A Esri (Impact Observatory), de 2017 a 2023, feita com o Sentinel-2 por aprendizado profundo, em nove classes (água, árvores, vegetação alagada, cultivos, área construída, solo exposto, nuvens, campo e pastagem); a mesma série todo ano, mas parte da mudança é erro do modelo. Nos dois, pastagem e campo nativo são a mesma classe. Só a área, posta na grade do projeto com a classe mais frequente e recortada pelo contorno; sem grade no mapa, cria uma de 10 m; numa grade mais grossa, lida da visão reduzida do arquivo. Até um estado médio por clique. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); só no app desktop e no rustgis-cli.",
            "icon": "unique",
            "params": "{\"fonte\"?: \"esa\" (padrão) | \"esri\", \"ano\"?: 2020 ou 2021 no ESA (padrão 2021), de 2017 a 2023 na Esri (padrão 2023), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 10)}",
            "form": [
                {"name": "fonte", "label": "Mapa", "kind": "choice", "required": True, "choices": FONTES_COBERTURA_10M, "default": FONTES_COBERTURA_10M[0], "help": "O ESA WorldCover tem onze classes e dois anos feitos com algoritmos diferentes; a Esri tem nove classes e um ano de 2017 a 2023, na mesma série."},
                {"name": "ano", "label": "Ano", "kind": "choice", "required": True, "choices": ANOS_WORLDCOVER, "default": ANOS_WORLDCOVER[0], "help": "O ano do mapa: o ESA tem 2020 e 2021 (versões diferentes do algoritmo: não subtraia um do outro); a Esri, de 2017 a 2023."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Cubo de dados do INPE",
        {
            "id": "bdc-indice",
            "label": "Índice de vegetação (cubo do INPE)",
            "help": "O NDVI ou o EVI do cubo de dados do INPE (Brazil Data Cube), dos compostos de 16 dias do Sentinel-2, do Landsat, do CBERS-4 WFI ou do MODIS, resumido num período: a média das datas, a máxima, a mínima ou o desvio-padrão. Os compostos já tiram as nuvens (o pixel mais limpo de cada 16 dias). Só a área, lida pelo RustGIS da coleção no STAC do INPE (sem login), posta na grade do projeto e recortada pelo contorno. Sem período, os 3 meses até a data mais recente do cubo. Precisa de um RustGIS com o resumo de um cubo STAC (cube.reduce, desde a 0.6.0); só no app desktop e no rustgis-cli.",
            "icon": "dra",
            "params": "{\"satelite\"?: \"sentinel-2\" (padrão) | \"landsat\" | \"cbers-4\" | \"modis\", \"indice\"?: \"NDVI\" (padrão) | \"EVI\", \"inicio\"?, \"fim\"?: dd/mm/aaaa ou aaaa-mm-dd (padrão: os 3 meses até a data mais recente), \"estatistica\"?: \"media\" (padrão) | \"maxima\" | \"minima\" | \"desvio\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": CAMPOS_BDC + [
                {"name": "estatistica", "label": "Resumo das datas", "kind": "choice", "required": True, "choices": ESTATISTICAS_BDC, "default": ESTATISTICAS_BDC[0], "help": "A média mostra a vegetação típica do período; a máxima, o auge do verde; a mínima, a seca; o desvio-padrão, o quanto ela variou (a lavoura muda muito; a mata, pouco)."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Cubo de dados do INPE",
        {
            "id": "bdc-sem-nuvens",
            "label": "Imagem sem nuvens (cubo do INPE)",
            "help": "Uma imagem de satélite sem nuvens da área, em cor verdadeira ou em falsa-cor (a vegetação em vermelho), dos compostos de 16 dias do Sentinel-2, do Landsat ou do CBERS-4 WFI do cubo de dados do INPE (Brazil Data Cube). Os compostos ainda têm nuvem onde a quinzena toda foi nublada: o plugin lê a máscara de nuvem de cada data na área (o SCL do Sentinel-2, as observações limpas do Landsat, o CMASK do CBERS), ordena as datas da menos nublada para a mais nublada e dá a cada célula a primeira data limpa. Vêm a imagem, recortada pelo contorno, com um contraste fixo, e a data de origem de cada célula. Lida pelo RustGIS da coleção no STAC do INPE (sem login), na resolução do satélite, no sistema da grade do projeto. Sem período, os 3 meses até a data mais recente do cubo; até 1 ano. Precisa de um RustGIS com o resumo de um cubo STAC (cube.reduce, desde a 0.6.0) e das ferramentas Raster Calculator, Maximum Filter e Composite Bands do GeoLibre; só no app desktop e no rustgis-cli.",
            "icon": "rgb",
            "params": "{\"satelite\"?: \"sentinel-2\" (padrão) | \"landsat\" | \"cbers-4\", \"composicao\"?: \"natural\" (padrão: cor verdadeira) | \"falsa-cor\", \"inicio\"?, \"fim\"?: dd/mm/aaaa ou aaaa-mm-dd (padrão: os 3 meses até a data mais recente; de 16 dias a 1 ano)}",
            "form": [
                {"name": "satelite", "label": "Satélite", "kind": "choice", "required": True, "choices": SATELITES_SEM_NUVENS, "default": SATELITES_SEM_NUVENS[0], "help": "O cubo de 16 dias do INPE: o Sentinel-2 tem o detalhe (10 m) e começa em 2017; o Landsat vai até 1990, a 30 m; o CBERS-4 WFI, satélite sino-brasileiro, a 64 m, passa mais vezes."},
                {"name": "composicao", "label": "Composição", "kind": "choice", "required": True, "choices": COMPOSICOES, "default": COMPOSICOES[0], "help": "A cor verdadeira mostra a área como o olho a veria; a falsa-cor põe o infravermelho no vermelho: a vegetação viva sai vermelha, a água escura, a cidade e o solo exposto em azul e cinza."},
                {"name": "inicio", "label": "Início (dd/mm/aaaa)", "kind": "text", "help": "A primeira data. Vazio: 3 meses antes do fim."},
                {"name": "fim", "label": "Fim (dd/mm/aaaa)", "kind": "text", "help": "A última data. Vazio: a mais recente do cubo. O período vai de 16 dias a 1 ano; mais datas dão mais chance de céu limpo, mas misturam estações."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Cubo de dados do INPE",
        {
            "id": "cenas-sem-nuvens",
            "label": "Imagem sem nuvens das cenas (Sentinel-2, Landsat ou HLS)",
            "help": "Imagem sem nuvens em resolução cheia, das cenas do Sentinel-2 L2A ou do Landsat do INPE, ou do HLS da NASA (Landsat e Sentinel-2 harmonizados, 30 m, com o login Earthdata e o RustGIS 0.10.0): cada célula vem da primeira cena limpa, pela máscara de cada cena, recortada pela área. Até 4 meses; uns 5 minutos num município. Precisa do RustGIS 0.8.0 e do GeoLibre",
            "icon": "rgb",
            "params": "{\"satelite\"?: \"sentinel-2\" (padrão) | \"landsat\" | \"hls\", \"composicao\"?: \"natural\" (padrão: cor verdadeira) | \"falsa-cor\", \"inicio\"?, \"fim\"?: dd/mm/aaaa ou aaaa-mm-dd (padrão: os 3 meses até a cena mais recente; no HLS, até hoje; até 4 meses)}",
            "form": [
                {"name": "satelite", "label": "Satélite", "kind": "choice", "required": True, "choices": SATELITES_DAS_CENAS, "default": SATELITES_DAS_CENAS[0], "help": "O Sentinel-2 tem o detalhe (10 m) e passa a cada 5 dias; o Landsat volta até 1985, a 30 m. O HLS junta os dois a 30 m, com a reflectância harmonizada (uma cena a cada 2 ou 3 dias), e pede o login Earthdata."},
                {"name": "composicao", "label": "Composição", "kind": "choice", "required": True, "choices": COMPOSICOES, "default": COMPOSICOES[0], "help": "A cor verdadeira mostra a área como o olho a veria; a falsa-cor põe a vegetação viva em vermelho."},
                {"name": "inicio", "label": "Início (dd/mm/aaaa)", "kind": "text", "help": "A primeira data. Vazio: 3 meses antes do fim."},
                {"name": "fim", "label": "Fim (dd/mm/aaaa)", "kind": "text", "help": "A última data. Vazio: a cena mais recente. Até 4 meses; no Sentinel-2, sem cruzar 25/01/2022, quando mudou o processamento."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "ndvi-copernicus",
            "label": "NDVI a 300 m, de 10 em 10 dias (Copernicus)",
            "help": "O índice de vegetação NDVI do serviço de terra do Copernicus (CLMS, versão 3), um mapa a cada 10 dias desde janeiro de 2014, em células de cerca de 300 m: o verde da vegetação de um estado ou de uma região numa data, para acompanhar a seca, a safra e as estações. Só a área, lida do Copernicus Data Space e posta na grade do projeto. Pede o login do Copernicus Data Space, que é grátis (Início › Dados web › Copernicus Data Space): o RustGIS o guarda, e o plugin não vê a senha. O servidor às vezes derruba a conexão: o plugin tenta de novo sozinho.",
            "icon": "dra",
            "params": "{\"data\"?: dd/mm/aaaa ou aaaa-mm-dd (o produto de 10 dias que contém o dia; padrão: o mais recente), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "data", "label": "Data (dd/mm/aaaa)", "kind": "text", "help": "Um dia de janeiro de 2014 em diante: vem o mapa dos 10 dias que o contêm (1 a 10, 11 a 20 ou 21 ao fim do mês). Vazio: o mais recente."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "chm-altura",
            "label": "Altura do dossel a 1 m (Meta CHMv2)",
            "help": "A altura das árvores em metros, a cerca de 1 m, da Meta e do World Resources Institute (Canopy Height Maps v2, licença CC BY 4.0): estimada por um modelo de IA (DINOv3) sobre imagens de satélite de alta resolução, de datas diferentes conforme o lugar. Só a área, lida de cada tile que ela toca, posta na grade do projeto e recortada pelo contorno; numa grade mais grossa, lida da pirâmide do arquivo, que tira a média. Para ver as copas, use uma grade de 1 a 5 m (Grade do projeto) numa área pequena. O 0 é sem árvore, e também sem dado. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "proportional",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "normais-mapa",
            "label": "Normais climatológicas em mapa (CHELSA)",
            "help": 'As normais climatológicas de 1981–2010 em mapa, a 1 km, do CHELSA v2.1 (WSL, licença CC0), o substituto do WorldClim: chuva, temperaturas média, máxima e mínima, umidade relativa, evapotranspiração potencial, radiação solar e vento, num mês ou no ano (a chuva e a evapotranspiração somadas; a máxima do mês mais quente e a mínima do mês mais frio; as outras, a média). É a reanálise do clima corrigida pelas estações e posta a 1 km pelo relevo: perto de uma estação, pode diferir da normal do INMET. Só a área, lida dos arquivos mundiais, posta na grade do projeto e recortada pelo contorno, com as cores do menor ao maior valor da área. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).',
            "icon": "brightness",
            "params": "{\"variavel\"?: \"chuva\" (padrão) | \"temperatura\" | \"temp-max\" | \"temp-min\" | \"umidade\" | \"evapotranspiracao\" | \"radiacao\" | \"vento\", \"mes\"?: \"ano\" (padrão) | de 1 a 12, \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "variavel", "label": "Variável", "kind": "choice", "required": True, "choices": VARIAVEIS_NORMAIS, "default": VARIAVEIS_NORMAIS[0], "help": "A variável da normal de 1981–2010."},
                {"name": "mes", "label": "Período", "kind": "choice", "required": True, "choices": MESES_NORMAIS, "default": MESES_NORMAIS[0], "help": "O ano ou um mês."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "gdo-seca",
            "label": "Seca: umidade do solo, vegetação e SPI (Copernicus GDO)",
            "help": "Um mapa de seca do Global Drought Observatory do Copernicus (CEMS, Comissão Europeia; CC BY 4.0): a anomalia da umidade do solo (modelo LISFLOOD), a anomalia da vegetação (fAPAR do VIIRS) ou o SPI de 1, 3, 6 ou 12 meses do CHIRPS, de 10 em 10 dias (o SPI de 6 e 12 meses, por mês), numa data ou na mais recente. É o mapa do serviço do GDO, com a legenda dele: para ver, não para medir, e não é recortado pela área. O Low-Flow Index (vazão baixa nos rios) do GDO só cobre a Europa.",
            "icon": "dra",
            "params": "{\"indicador\"?: \"umidade\" (padrão) | \"vegetacao\" | \"spi1\" | \"spi3\" | \"spi6\" | \"spi12\", \"data\"?: dd/mm/aaaa ou aaaa-mm-dd (padrão: a mais recente)}",
            "form": [
                {"name": "indicador", "label": "Indicador", "kind": "choice", "required": True, "choices": INDICADORES_GDO, "default": INDICADORES_GDO[0], "help": "A umidade do solo e a vegetação mostram o efeito da seca; o SPI, a falta de chuva no período (1 mês: a seca que começa; 12 meses: a longa)."},
                {"name": "data", "label": "Data (dd/mm/aaaa)", "kind": "text", "help": "Vazio: a mais recente. Vale o decêndio (dias 1, 11 e 21) ou o mês que contém a data."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Previsão",
        {
            "id": "bam-previsao",
            "label": "Previsão do BAM (CPTEC/INPE) ou do GFS (NOAA)",
            "help": "A chuva somada ou a temperatura média prevista pelo BAM, o modelo global do CPTEC/INPE (de 1 a 10 dias), ou pelo GFS, o da NOAA (de 1 a 16 dias, do balde aberto da NOAA na AWS), da rodada mais recente das 00 UTC (21h de Brasília) ou de uma data passada. Cada registro vem sozinho do arquivo GRIB da rodada (no BAM, um de 6 em 6 horas, de cerca de 4 MB; no GFS, menos de 1 MB, e a chuva é um registro só) e é cortado em volta da área, posto na grade do projeto e recortado. A temperatura é a média das 03h, 09h, 15h e 21h. Precisa do RustGIS 0.8.0, no desktop. No 0.8.0, a janela só volta ao comando uns 10 minutos depois que os registros chegam: quando eles aparecerem no mapa, rode o comando de novo",
            "icon": "time_next",
            "params": "{\"modelo\"?: \"bam\" (padrão) | \"gfs\", \"variavel\"?: \"chuva\" (padrão) | \"temperatura\", \"dias\"?: de 1 a 10 no BAM e a 16 no GFS (padrão 3), \"rodada\"?: dd/mm/aaaa, a rodada das 00 UTC desse dia (padrão: a mais recente), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "modelo", "label": "Modelo", "kind": "choice", "required": True, "choices": MODELOS_GRIB, "default": MODELOS_GRIB[0], "help": "O BAM, do INPE, tem células de 20 km; o GFS, da NOAA, de 28 km, e vai a 16 dias. Compare os dois."},
                {"name": "variavel", "label": "O que", "kind": "choice", "required": True, "choices": VARIAVEIS_BAM, "default": VARIAVEIS_BAM[0], "help": "A chuva somada nos dias, em mm, ou a temperatura média do ar a 2 m, em °C."},
                {"name": "dias", "label": "Dias", "kind": "number", "required": True, "default": 3, "help": "De 1 a 10 no BAM (cada dia baixa 4 registros de cerca de 4 MB) e de 1 a 16 no GFS."},
                {"name": "rodada", "label": "Rodada (dd/mm/aaaa)", "kind": "text", "help": "Vazio: a mais recente completa. Numa data, a rodada das 00 UTC dela, para comparar a previsão com o que aconteceu."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "grace-seca",
            "label": "Seca: umidade do solo e água subterrânea (GRACE, NASA)",
            "help": "Os indicadores semanais de seca do GRACE, da NASA: quão seca ou úmida está a zona das raízes (o primeiro metro do solo), a água subterrânea ou a superfície do solo, em percentil da distribuição de 1948 a 2012 do mesmo lugar e da mesma época (5 é mais seco que em 95% do tempo). Um modelo assimila as medidas de gravidade dos satélites GRACE e GRACE-FO. Toda segunda-feira desde 03/02/2003, em células de 0,25° (cerca de 28 km), nas cores do mapa da NASA: para o país, o estado ou a bacia, não para um município. A janela da área, lida do arquivo do mundo e mascarada pelo contorno; sem área, o mundo inteiro. Sem login; só no desktop.",
            "icon": "classify",
            "params": "{\"indicador\"?: \"raizes\" (padrão) | \"subterranea\" | \"superficie\", \"data\"?: dd/mm/aaaa ou aaaa-mm-dd (padrão: a semana mais recente)}",
            "form": [
                {"name": "indicador", "label": "Indicador", "kind": "choice", "required": True, "choices": INDICADORES_GRACE, "default": INDICADORES_GRACE[0], "help": "A zona das raízes fala da seca agrícola; a água subterrânea, da seca longa, nas reservas; a superfície muda em dias, com a chuva."},
                {"name": "data", "label": "Data (dd/mm/aaaa)", "kind": "text", "help": "Vazio: a semana mais recente. Numa data, vale a última segunda-feira até ela."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Desmatamento",
        {
            "id": "deter",
            "label": "Alertas de desmatamento (DETER, INPE)",
            "help": "Os avisos diários do DETER (INPE) no bioma escolhido na janela do comando: com a classe, a data e a área. Na Amazônia Legal, desde 2016 (a partir de 3 ha), o desmatamento com solo exposto ou com vegetação, a mineração, a degradação, o corte seletivo e as cicatrizes de queimada; no Cerrado, desde 2018 (a partir de 1 ha), só o desmatamento com solo exposto. É alerta para a fiscalização, e não a área oficial, que é a do PRODES. Só o que cruza a área, recortado pela área; sem área, o que está na vista. Antes eram os comandos deter-amazonia e deter-cerrado.",
            "icon": "polygon_layer",
            "params": "{\"bioma\"?: \"amazonia\" (padrão) | \"cerrado\"}",
            "form": [
                {"name": "bioma", "label": "Bioma", "kind": "choice", "required": True, "choices": BIOMAS_DETER, "default": BIOMAS_DETER[0], "help": "Cada bioma é uma camada do INPE. Uma área fora dele não traz nada."},
            ],
        },
    ),
    (
        "Território",
        "Petróleo e gás",
        {
            "id": "anp-dutos",
            "label": "Gasodutos e oleodutos (ANP)",
            "help": "Os dutos de transporte do tipo escolhido na janela do comando, do GeoMaps da ANP: os gasodutos, de gás natural, ou os oleodutos, de petróleo e derivados, com o nome, o operador, o diâmetro e a extensão, quando há. O traçado é aproximado e não serve para localizar o duto no terreno. Só o que cruza a área, recortado pela área; sem área, o que está na vista. Antes eram os comandos anp-gasodutos e anp-oleodutos.",
            "icon": "line_layer",
            "params": "{\"tipo\"?: \"gasodutos\" (padrão) | \"oleodutos\"}",
            "form": [
                {"name": "tipo", "label": "Tipo de duto", "kind": "choice", "required": True, "choices": TIPOS_DUTOS, "default": TIPOS_DUTOS[0], "help": "Cada tipo é uma camada da ANP."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Áreas protegidas",
        {
            "id": "mg-ucs",
            "label": "UCs estaduais e municipais de MG (IEF)",
            "help": "As unidades de conservação de Minas Gerais da gestão escolhida na janela do comando, do Instituto Estadual de Florestas (IEF), pela IDE-Sisema: as estaduais ou as municipais registradas no IEF, com a categoria, o grupo (proteção integral ou uso sustentável), o ato legal e a área. Só o que cruza a área, recortado pela área; sem área, o que está na vista. Antes eram os comandos mg-ucs-estaduais e mg-ucs-municipais.",
            "icon": "polygon_layer",
            "params": "{\"gestao\"?: \"estaduais\" (padrão) | \"municipais\"}",
            "form": [
                {"name": "gestao", "label": "Gestão", "kind": "choice", "required": True, "choices": GESTOES_UCS_MG, "default": GESTOES_UCS_MG[0], "help": "Cada gestão é uma camada do IEF. As federais vêm do botão UCs federais."},
            ],
        },
    ),
    (
        "Meio físico",
        "Riscos geológicos",
        {
            "id": "sgb-suscet-bacias",
            "label": "Bacias suscetíveis a enxurrada ou corrida de massa (SGB)",
            "help": "As bacias de drenagem suscetíveis ao processo escolhido na janela do comando, das Cartas de Suscetibilidade do Serviço Geológico do Brasil (1:25.000): enxurrada, ou corrida de massa (fluxo de detritos), com a classe, a amplitude e o índice de Melton. Só nos municípios com carta; mostra só as bacias suscetíveis. Só o que cruza a área, recortado pela área; sem área, o que está na vista. Antes eram os comandos sgb-suscet-enxurrada e sgb-suscet-corrida.",
            "icon": "polygon_layer",
            "params": "{\"processo\"?: \"enxurrada\" (padrão) | \"corrida\"}",
            "form": [
                {"name": "processo", "label": "Processo", "kind": "choice", "required": True, "choices": PROCESSOS_DAS_BACIAS, "default": PROCESSOS_DAS_BACIAS[0], "help": "Cada processo é uma camada do SGB."},
            ],
        },
    ),
    (
        "Território",
        "Energia",
        {
            "id": "aneel-usinas",
            "label": "Usinas de energia (ANEEL)",
            "help": "As usinas do tipo escolhido na janela do comando, do Sistema de Informações Georreferenciadas do Setor Elétrico (SIGEL, ANEEL): hidrelétricas (UHE, acima de 50 MW), pequenas centrais hidrelétricas (PCH), centrais geradoras hidrelétricas (CGH), eólicas (EOL), solares fotovoltaicas (UFV) ou termelétricas (UTE), com o nome, a potência e a fase (operação, construção, outorga). Só o que cruza a área, recortado pela área; sem área, o que está na vista. Antes eram os comandos aneel-uhe, aneel-pch, aneel-cgh, aneel-eol, aneel-ufv e aneel-ute.",
            "icon": "point_layer",
            "params": "{\"tipo\"?: \"uhe\" (padrão) | \"pch\" | \"cgh\" | \"eol\" | \"ufv\" | \"ute\"}",
            "form": [
                {"name": "tipo", "label": "Tipo de usina", "kind": "choice", "required": True, "choices": TIPOS_USINAS, "default": TIPOS_USINAS[0], "help": "Cada tipo é uma camada do SIGEL. As hidrelétricas se dividem pelo porte: UHE acima de 50 MW, PCH de 5 a 50 MW e CGH até 5 MW."},
            ],
        },
    ),
    (
        "Território",
        "Edificações",
        {
            "id": "gba-edificacoes",
            "label": "Edificações e alturas (GlobalBuildingAtlas)",
            "help": "O polígono de cada edificação com a altura estimada, do GlobalBuildingAtlas (Universidade Técnica de Munique; licença CC BY-NC 4.0, sem uso comercial): polígonos do Google, da Microsoft e do OpenStreetMap, e alturas de um modelo de IA sobre imagens PlanetScope de 2019. O RustGIS lê o arquivo do bloco de 5° no lugar, da cópia em GeoParquet do Source Cooperative, e busca só o que a vista mostra: a camada não é recortada pela área. Cores por classe de altura (campo height). A altura é menos precisa na América do Sul. Precisa de um RustGIS que leia GeoParquet no lugar (0.7.0).",
            "icon": "unique",
            "params": "{}",
        },
    ),
    (
        "Território",
        "Edificações",
        {
            "id": "enderecos",
            "label": "Endereços (CNEFE 2022) e lugares (Overture)",
            "help": "Um ponto por endereço do Censo 2022, do Cadastro Nacional de Endereços para Fins Estatísticos (CNEFE, IBGE), com a rua, o número e o CEP, pelo tema de endereços do Overture Maps. Duas cores: com número e sem número. Com uma área, vêm só os endereços dela, recortados pelo contorno, num RustGIS que leia a janela de um GeoParquet (0.13); sem área, ou numa grande demais, a camada é lida no lugar, só o que a vista mostra, e não pode ser exportada. Aparece só de 1:50.000 para perto, e os números, de 1:3.000. Precisa de um RustGIS que leia GeoParquet no lugar (0.7.0). Na opção Lugares: os pontos de interesse do tema de lugares do Overture Maps (dados da Meta, da Microsoft, da Foursquare e outros; CDLA Permissive 2.0), coloridos por grupo da categoria: alimentação, comércio, serviços, saúde, educação, governo, religião e cultura, esporte, hospedagem e transporte, natureza. Sem símbolo, os de confiança abaixo de 0,5. Recortados pela área, trazem o nome no campo names.primary; o endereço não vem. Aparecem de 1:100.000 para perto.",
            "icon": "point_layer",
            "params": "{\"tipo\"?: \"enderecos\" (padrão) | \"lugares\"}",
            "form": [
                {"name": "tipo", "label": "O que trazer", "kind": "choice", "required": True, "choices": TIPOS_ENDERECOS, "default": TIPOS_ENDERECOS[0], "help": "Os endereços do Censo, com a rua, o número e o CEP; ou os lugares do Overture, pela categoria."},
            ],
        },
    ),
    (
        "Território",
        "Transportes",
        {
            "id": "osm-vias",
            "label": "Ruas e estradas (OpenStreetMap)",
            "help": "As ruas e estradas do OpenStreetMap (© colaboradores do OSM, licença ODbL), do tema de transportes do Overture Maps, pela classe da via: vias expressas, principais, secundárias, terciárias e vicinais, ruas, estradas de terra e trilhas. Com uma área, vêm só as vias dela, recortadas pelo contorno, num RustGIS que leia a janela de um GeoParquet (0.13); sem área, ou numa grande demais, a camada é lida no lugar, só o que a vista mostra, e não pode ser exportada. Aparece só de 1:150.000 para perto (de longe, as Rodovias e estradas do IBGE). Precisa de um RustGIS que leia GeoParquet no lugar (0.7.0).",
            "icon": "line_layer",
            "params": "{}",
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "chm-amazonia",
            "label": "Altura do dossel da Amazônia a 4,78 m (CTrees)",
            "help": "A altura das árvores em metros, a 4,78 m, só na floresta amazônica: a média de 2020 a 2024 da CTrees, estimada por um modelo de IA (U-Net) sobre as imagens Planet do programa NICFI e calibrada com lidar aéreo da Amazônia. Só a área, lida de cada tile que ela toca (cerca de 20 × 20 km, até 16 por clique), posta na grade do projeto e recortada pelo contorno; numa grade mais grossa, lida da pirâmide do arquivo, que tira a média. Licença: CC BY 4.0 nos metadados do bucket; a página do AWS Open Data diz que segue o contrato do Planet NICFI. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "proportional",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "forty-tipologia",
            "label": "Tipologia florestal 2020 a 10 m (ForTy)",
            "help": "O tipo de floresta em 2020, a 10 m, do Forest Typology (ForTy) da Nature Trace (Google DeepMind e Google Research, com o WRI e o IIASA; licença CC BY 4.0): floresta primária, em regeneração natural, plantada, plantio florestal comercial, culturas arbóreas e agrofloresta, e outros usos. As classes seguem a FAO e o regulamento europeu contra o desmatamento (EUDR), cuja data de corte é 31/12/2020. Só a área, lida de cada bloco que ela toca (cerca de 33 × 45 km), posta na grade do projeto com a classe mais frequente e recortada pelo contorno; numa grade mais grossa, lida da pirâmide do arquivo. Até 16 blocos por clique: um município ou uma microrregião. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); só no app desktop e no rustgis-cli.",
            "icon": "unique",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "ctrees-biomassa",
            "label": "Biomassa acima do solo por ano (CTrees, 100 m)",
            "help": "A biomassa acima do solo em Mg/ha (toneladas por hectare), a 100 m, num ano de 2000 a 2025, da CTrees (licença CC BY 4.0): estimada por um modelo de IA calibrado com biomassa de lidar aéreo e de parcelas de campo, a partir de séries do Landsat, do radar ALOS PALSAR-2 e das alturas do GEDI e do ICESat-2; ou a incerteza do mapa (o erro-padrão, em Mg/ha). Só a área, lida do arquivo global do ano no bucket público da AWS, posta na grade do projeto e recortada pelo contorno; numa área grande, lida da pirâmide do arquivo, com células maiores. Compare dois anos para ver a perda ou o ganho de biomassa. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "proportional",
            "params": "{\"ano\"?: de 2000 a 2025 (padrão 2025), \"camada\"?: \"biomassa\" (padrão) | \"incerteza\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2025, "help": "O ano do mapa, de 2000 a 2025."},
                {"name": "camada", "label": "O que trazer", "kind": "choice", "required": True, "choices": CAMADAS_CTREES, "default": CAMADAS_CTREES[0], "help": "A biomassa estimada, ou a incerteza dela (o erro-padrão): onde a incerteza é alta, a diferença entre dois anos pode ser só ruído."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "wapor-biomassa",
            "label": "Produção de biomassa e produtividade da água (WaPOR, FAO)",
            "help": "O quanto as plantas produzem, medido por satélite a 300 m: a produção de biomassa do ano (kg de matéria seca por ha), a produção primária líquida do mês (gramas de carbono por m²) ou a produtividade da água (kg de biomassa por m³ de água evapotranspirada). É a produção do ano, não o estoque: para a biomassa da floresta, há a da CTrees e a do GEDI." + FIM_WAPOR,
            "icon": "proportional",
            "params": "{\"medida\"?: \"biomassa\" (padrão) | \"npp\" | \"produtividade-agua\", \"ano\"?: de 2018 em diante (padrão: o último publicado), \"mes\"?: de 1 a 12 (na npp), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "medida", "label": "Medida", "kind": "choice", "required": True, "choices": MEDIDAS_WAPOR_BIOMASSA, "default": MEDIDAS_WAPOR_BIOMASSA[0], "help": "A biomassa e a produtividade da água saem por ano; a produção primária líquida, por mês."},
                ANO_WAPOR,
                MES_WAPOR,
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "gedi-altura",
            "label": "Altura do dossel (GEDI)",
            "help": "A altura do dossel em metros: a altura relativa em que volta 98% da energia da onda do laser (rh98), perto do topo das copas. Do GEDI L4D (ORNL DAAC da NASA): os disparos do laser do GEDI de 2019 a 2023 imputados a cada pixel de 30 m com séries do Landsat. Só a área, lida dos arquivos dos fusos UTM que ela cruza, posta na grade do projeto e recortada pelo contorno. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); áreas grandes vêm de uma pirâmide do arquivo, com células maiores.",
            "icon": "dra",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "gedi-biomassa",
            "label": "Biomassa acima do solo (GEDI)",
            "help": "A densidade de biomassa acima do solo em Mg/ha (toneladas por hectare), do modelo do GEDI L4A. Do GEDI L4D (ORNL DAAC da NASA): os disparos do laser do GEDI de 2019 a 2023 imputados a cada pixel de 30 m com séries do Landsat. Só a área, lida dos arquivos dos fusos UTM que ela cruza, posta na grade do projeto e recortada pelo contorno. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); áreas grandes vêm de uma pirâmide do arquivo, com células maiores.",
            "icon": "proportional",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "gedi-cobertura",
            "label": "Cobertura do dossel (GEDI)",
            "help": "A cobertura do dossel em %, a fração do chão coberta pelas copas, do GEDI L2B. Do GEDI L4D (ORNL DAAC da NASA): os disparos do laser do GEDI de 2019 a 2023 imputados a cada pixel de 30 m com séries do Landsat. Só a área, lida dos arquivos dos fusos UTM que ela cruza, posta na grade do projeto e recortada pelo contorno. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área); áreas grandes vêm de uma pirâmide do arquivo, com células maiores.",
            "icon": "transparency",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Vegetação",
        {
            "id": "icesat2",
            "label": "Altura do dossel e do terreno (ICESat-2, NASA)",
            "help": "Os segmentos de 100 m do laser do ICESat-2 (ATL08 versão 7, NASA/NSIDC) que caem na área, cada um um ponto com a altura do dossel (h_canopy, a altura em que ficam 98% dos fótons das copas acima do terreno) ou a altitude do terreno (h_te_best_fit, sobre o elipsoide WGS84), escolhida na janela do comando. O laser mede só faixas estreitas ao longo das órbitas, não a área inteira: os pontos vêm em linhas, a cada 100 m. Vem do serviço de feições do Earthdata GIS da NASA, beta, com um ciclo de 91 dias da órbita (10/12/2025 a 12/03/2026). A altura do dossel em classes fixas, de até 5 m a mais de 30 m; a altitude em 6 quantis da área. Sem login.",
            "icon": "point_layer",
            "params": "{\"variavel\"?: \"dossel\" (padrão) | \"terreno\"}",
            "form": [
                {"name": "variavel", "label": "O que", "kind": "choice", "required": True, "choices": VARIAVEIS_ICESAT2, "default": VARIAVEIS_ICESAT2[0], "help": "A altura do dossel vem só onde o laser achou copas; a altitude do terreno, em todo segmento com chão. Os pontos trazem também o feixe (forte ou fraco), a data e a marca de nuvem."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "radar",
            "label": "Radar (Sentinel-1, OPERA)",
            "help": "O radar do Sentinel-1 na polarização escolhida na janela do comando: VV responde mais à rugosidade e à umidade do solo; VH, ao volume da vegetação; a razão VH/VV separa vegetação de solo exposto (as camadas VV e VH da mesma passagem também ficam no mapa). O radar corrigido do relevo (OPERA RTC-S1, JPL, pelo ASF DAAC da NASA), 30 m, em dB e com o filtro de Lee contra o granulado: os recortes da passagem mais recente (ou a do dia escolhido na janela do comando) que cruzam o polígono da área, juntados, recortados pela área e postos na grade do projeto. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Áreas de até cerca de 400 km. Antes eram os comandos radar-vv, radar-vh e radar-razao.",
            "icon": "stretch",
            "params": "{\"polarizacao\"?: \"VV\" (padrão) | \"VH\" | \"razao\" (a razão VH/VV, com as camadas VV e VH), \"data\"?: \"dd/mm/aaaa\", a passagem desse dia (padrão: a mais recente que cobre a área), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "polarizacao", "label": "Polarização", "kind": "choice", "required": True, "choices": POLARIZACOES_OPERA, "default": POLARIZACOES_OPERA[0], "help": "VV responde mais à rugosidade e à umidade do solo; VH, ao volume da vegetação; a razão VH/VV separa vegetação de solo exposto e traz também as camadas VV e VH."},
                {"name": "data", "label": "Data da passagem", "kind": "text", "help": "A passagem do satélite desse dia, dd/mm/aaaa. Vazio: a mais recente que cobre a área."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Hiperespectral",
        {
            "id": "emit-cenas",
            "label": "Cenas hiperespectrais do EMIT (NASA)",
            "help": "Onde há cena do EMIT, o espectrômetro de imagem da NASA na Estação Espacial Internacional (refletância da superfície em 285 bandas, de 381 a 2.493 nm, 60 m, desde agosto de 2022): o contorno de cada cena que cruza a área (sem área, a vista), na cor da nuvem dela, a menos nublada por cima. Os campos dizem a data, a hora, a nuvem, a versão, o endereço da prévia (aberta) e o do arquivo netCDF (quase 2 GB por cena, com o login Earthdata), que o plugin não baixa. A janela do comando escolhe o limite de nuvem e o ano. A nuvem é da cena inteira, não da área. A versão 002 vale no lugar da 001 na mesma cena. Sem login para a lista.",
            "icon": "polygon_layer",
            "params": "{\"nuvem\"?: de 0 a 100, o limite de nuvem da cena, em % (padrão 30; 100: todas), \"ano\"?: de 2022 em diante (padrão: todos)}",
            "form": [
                {"name": "nuvem", "label": "Nuvem na cena", "kind": "choice", "required": True, "choices": NUVENS_EMIT, "default": NUVENS_EMIT[1], "help": "Só as cenas com até essa fração de nuvem, na cena inteira."},
                {"name": "ano", "label": "Ano", "kind": "text", "help": "Só as cenas desse ano, de 2022 em diante. Vazio: todos os anos."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Hiperespectral",
        {
            "id": "emit-cobertura",
            "label": "Cobertura da superfície (EMIT)",
            "help": "A cobertura fracionada do EMIT (NASA), 60 m: a parte de cada célula, em %, de solo exposto, de vegetação verde ou de vegetação seca e palha, ou as três em cores. Da passagem que cobre a área com menos nuvem (ou a do dia escolhido), sem nuvem, área construída e água, recortada pela área. Pede o login Earthdata (Início › Dados web › NASA Earthaccess); as três em cores, o GeoLibre",
            "icon": "dra",
            "params": "{\"fracao\"?: \"solo\" (padrão) | \"verde\" | \"seca\" | \"cores\", \"incerteza\"?: true para trazer também a incerteza da fração, \"data\"?: \"dd/mm/aaaa\", a passagem desse dia (padrão: a que cobre a área com menos nuvem), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "fracao", "label": "Fração", "kind": "choice", "required": True, "choices": FRACOES_EMIT, "default": FRACOES_EMIT[0], "help": "O solo exposto, a vegetação verde, a vegetação seca e a palha (resteva, pasto seco, serapilheira), ou as três numa composição colorida."},
                {"name": "incerteza", "label": "Trazer também a incerteza", "kind": "bool", "default": False, "help": "A incerteza da fração (desvio-padrão do modelo, em pontos de %), numa camada à parte. Não vale para as três em cores."},
                {"name": "data", "label": "Data da passagem", "kind": "text", "help": "A passagem desse dia, dd/mm/aaaa, de 09/08/2022 em diante. Vazio: a que cobre a área com menos nuvem."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Hiperespectral",
        {
            "id": "emit-metano",
            "label": "Metano (EMIT)",
            "help": "O metano visto pelo EMIT (NASA), 60 m. Plumas confirmadas: os contornos das plumas revisadas pela equipe do EMIT, de todas as datas, sem login. Realce: a coluna de metano acima do normal, em ppm·m, de uma passagem, recortada pela área; pede o login Earthdata (Início › Dados web › NASA Earthaccess). No realce, só acima de uns 500 ppm·m pode ser pluma",
            "icon": "locate",
            "params": "{\"camada\"?: \"plumas\" (padrão) | \"realce\", \"data\"?: \"dd/mm/aaaa\", no realce, a passagem desse dia (padrão: a que cobre a área com menos nuvem), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "camada", "label": "Camada", "kind": "choice", "required": True, "choices": CAMADAS_METANO_EMIT, "default": CAMADAS_METANO_EMIT[0], "help": "As plumas confirmadas (aterros, minas, poços, gasodutos), de todas as datas, sem login; ou o realce do metano de uma passagem, com o login Earthdata."},
                {"name": "data", "label": "Data da passagem (só no realce)", "kind": "text", "help": "No realce: a passagem desse dia, dd/mm/aaaa, de 09/08/2022 em diante. Vazio: a que cobre a área com menos nuvem."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Hiperespectral",
        {
            "id": "hiper-acesso",
            "label": "Acesso aos hiperespectrais",
            "help": "Quantas cenas de cada sensor hiperespectral há no retângulo da área (sem área, a vista) e como pedir cada um, numa tabela: o EMIT (refletância, cobertura fracionada e plumas de metano) e o PACE OCI pelo catálogo da NASA (CMR), e a amostra aberta da Tanager (Planet) pelo catálogo STAC dela; para o EnMAP, o PRISMA, o DESIS, o AVIRIS, o NEON e o Wyvern, que não têm catálogo aberto com o Brasil, o caminho do pedido. Sem login; só conta, não baixa nada",
            "icon": "table",
            "params": "{}",
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "nisar",
            "label": "Radar (NISAR, banda L)",
            "help": "O radar de banda L do NISAR (NASA e ISRO) na polarização escolhida na janela do comando: HH responde mais aos troncos, ao solo e às construções; HV, ao volume da vegetação (galhos e copas); a razão HV/HH separa vegetação de solo exposto e de cidade (as camadas HH e HV da mesma passagem também ficam no mapa). O GCOV corrigido do relevo, 20 m, em dB e com o filtro sigma de Lee contra o granulado: as cenas da passagem mais recente (ou a do dia escolhido na janela do comando) que cruzam o polígono da área, tiradas do HDF5 e recortadas pelo retângulo da área pelo Harmony da NASA, juntadas, recortadas pela área e postas na grade do projeto. A banda L (24 cm) atravessa mais as copas que a banda C do Sentinel-1. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Áreas de até cerca de 110 km; cerca de 40 s por cena. Antes eram os comandos nisar-hh, nisar-hv e nisar-razao.",
            "icon": "stretch",
            "params": "{\"polarizacao\"?: \"HH\" (padrão) | \"HV\" | \"razao\" (a razão HV/HH, com as camadas HH e HV), \"data\"?: \"dd/mm/aaaa\", a passagem desse dia (padrão: a mais recente que cobre a área), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "polarizacao", "label": "Polarização", "kind": "choice", "required": True, "choices": POLARIZACOES_NISAR, "default": POLARIZACOES_NISAR[0], "help": "HH responde mais aos troncos, ao solo e às construções; HV, ao volume da vegetação; a razão HV/HH separa vegetação de solo exposto e de cidade e traz também as camadas HH e HV."},
                {"name": "data", "label": "Data da passagem", "kind": "text", "help": "A passagem do satélite desse dia, dd/mm/aaaa. Vazio: a mais recente que cobre a área."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "nisar-tempo",
            "label": "Composição temporal (NISAR, banda L)",
            "help": "A composição temporal do radar NISAR, como a da NASA: a mediana do HH no vermelho (solo exposto, superfícies ásperas, construções), a mediana do HV no verde (vegetação) e o desvio-padrão do HV entre as passagens no azul (vegetação que muda: lavoura que cresce ou é colhida, pasto que seca). A mediana de várias passagens tira o granulado que uma passagem só deixa. Usa as passagens mais recentes da mesma trilha (a mesma visada), uma a cada 12 dias, que cruzam o polígono da área; cada uma é tirada do HDF5 e recortada pelo Harmony da NASA, filtrada (sigma de Lee) e posta na grade do projeto. Só a composição fica no mapa. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Áreas de até cerca de 110 km; cerca de 40 s por cena e polarização (4 passagens de 1 cena: uns 6 min).",
            "icon": "rgb",
            "params": "{\"passagens\"?: de 2 a 8, quantas passagens (padrão 4), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "passagens", "label": "Passagens", "kind": "choice", "choices": ["2", "3", "4", "6", "8"], "default": "4", "help": "Quantas passagens da mesma trilha, das mais recentes (uma a cada 12 dias): mais passagens, menos granulado e mais tempo."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "radar-10m",
            "label": "Radar 10 m, mediana no tempo (Sentinel-1)",
            "help": "O retroespalhamento do radar Sentinel-1 (banda C) em 10 m, corrigido do relevo, como no Sentinel-1 Global Backscatter Model: a mediana das passagens mais recentes da mesma órbita (uma a cada 12 dias), que tira o granulado sem borrar as bordas, em dB e em Viridis (água e sombra do relevo escuras, cidade e encostas viradas para o satélite em amarelo). Do Planetary Computer da Microsoft (coleção sentinel-1-rtc, processada pela Catalyst, CC-BY 4.0): só a janela da área de cada cena, lida por faixas, sem login. Sem grade no mapa, cria uma de 10 m; numa grade mais grossa, a janela vem de uma visão reduzida do arquivo. Áreas de até cerca de 220 km; cerca de 20 s por passagem num município (10 passagens: uns 3 min). A posição do dado não é exata: de 13 a 33 m a oeste do Sentinel-2 em oito áreas planas do Brasil, e variável no relevo forte.",
            "icon": "raster_layer",
            "params": "{\"polarizacao\"?: \"VV\" (padrão) ou \"VH\", \"passagens\"?: de 2 a 30, quantas passagens (padrão 10), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 10)}",
            "form": [
                {"name": "polarizacao", "label": "Polarização", "kind": "choice", "choices": ["VV: solo, água e construções", "VH: volume da vegetação"], "default": "VV: solo, água e construções", "help": "VV responde mais ao solo, à água e às construções; VH, ao volume da vegetação."},
                {"name": "passagens", "label": "Passagens", "kind": "choice", "choices": ["4", "6", "10", "15", "20", "30"], "default": "10", "help": "Quantas passagens da mesma órbita, das mais recentes (uma a cada 12 dias): mais passagens, menos granulado e mais tempo, mas misturam estações do ano."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "radar-10m-cor",
            "label": "Radar 10 m, composição colorida (Sentinel-1)",
            "help": "A composição colorida do radar Sentinel-1 em 10 m: a mediana do VV no vermelho, a do VH no verde e o índice de vegetação do radar (RVI = 4·VH/(VV+VH)) no azul. Mata em verde e amarelo-claros, lavoura baixa e solo exposto em laranja e marrom, vegetação nova em azul e lilás, cidade e construções em amarelo vivo, água em azul forte (nela, o RVI é só ruído): separa bem talhões, matas ciliares e açudes. As camadas VV e VH da mediana (as do Radar 10 m, mediana no tempo) também ficam no mapa. Do Planetary Computer da Microsoft (coleção sentinel-1-rtc, CC-BY 4.0), sem login; só a janela da área de cada cena. Áreas de até cerca de 220 km; o dobro do tempo do Radar 10 m (uma leitura por polarização). A posição do dado não é exata: de 13 a 33 m a oeste do Sentinel-2 em oito áreas planas do Brasil, e variável no relevo forte.",
            "icon": "rgb",
            "params": "{\"passagens\"?: de 2 a 30, quantas passagens (padrão 10), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 10)}",
            "form": [
                {"name": "passagens", "label": "Passagens", "kind": "choice", "choices": ["4", "6", "10", "15", "20", "30"], "default": "10", "help": "Quantas passagens da mesma órbita, das mais recentes (uma a cada 12 dias): mais passagens, menos granulado e mais tempo, mas misturam estações do ano."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "radar-3-meses",
            "label": "Radar 10 m em 3 meses (Sentinel-1)",
            "help": "O radar Sentinel-1 em 10 m em 3 meses, numa cor cada: a mediana do 1º mês no vermelho, a do 2º no verde e a do 3º no azul, na mesma escala. A cor de um talhão diz quando ele teve mais retorno (a lavoura crescida, o solo arado); cinza não mudou, água preta, cidade branca. Mesma órbita nos 3 meses. Do Planetary Computer, sem login; uns 3 min num município.",
            "icon": "rgb",
            "params": "{\"polarizacao\"?: \"VH\" (padrão), \"VV\" ou \"RVI\" (o índice de vegetação do radar, das duas), \"periodo\"?: \"safra-verao\" (padrão: out, dez e fev) | \"safra-safrinha\" (nov, jan e abr) | \"seca-chuva\" (ago, dez e abr) | \"ultimos-3\" (os 3 últimos meses completos) | \"meses\", \"meses\"?: \"mm/aaaa, mm/aaaa, mm/aaaa\" (com periodo meses), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 10)}",
            "form": [
                {"name": "polarizacao", "label": "Medida", "kind": "choice", "choices": ["VH: volume da vegetação", "VV: solo, água e construções", "RVI: índice de vegetação do radar"], "default": "VH: volume da vegetação", "help": "VH acompanha o crescimento da lavoura; VV, o solo arado, o arroz alagado e a água; o RVI (das duas), a lavoura, com menos efeito da chuva."},
                {"name": "periodo", "label": "Meses", "kind": "choice", "choices": PERIODOS_DO_RADAR, "default": PERIODOS_DO_RADAR[0], "help": "As predefinições usam a última safra completa."},
                {"name": "meses", "label": "Meses (mm/aaaa)", "kind": "text", "help": "Com Os meses do campo Meses: três meses em ordem, como 10/2025, 12/2025, 02/2026."},
            ],
        },
    ),
    (
        "Imagens de satélite",
        "Radar",
        {
            "id": "nisar-cor",
            "label": "Composição colorida (NISAR, banda L)",
            "help": "A composição colorida: HH no vermelho, HV no verde e HH − HV no azul. No estilo das imagens do NISAR da NASA: mata em verde forte, cidade em rosa e magenta, pasto e solo exposto em azul e roxo escuros, água escura; as camadas HH, HV e a razão da mesma passagem também ficam no mapa. O radar de banda L do NISAR (NASA e ISRO), o GCOV corrigido do relevo, 20 m, em dB e com o filtro sigma de Lee contra o granulado: as cenas da passagem mais recente (ou a do dia escolhido na janela do comando) que cruzam o polígono da área, tiradas do HDF5 e recortadas pelo retângulo da área pelo Harmony da NASA, juntadas, recortadas pela área e postas na grade do projeto. A banda L (24 cm) atravessa mais as copas que a banda C do Sentinel-1. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Áreas de até cerca de 110 km; cerca de 40 s por cena.",
            "icon": "rgb",
            "params": "{\"data\"?: \"dd/mm/aaaa\", a passagem desse dia (padrão: a mais recente que cobre a área), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "data", "label": "Data da passagem", "kind": "text", "help": "A passagem do satélite desse dia, dd/mm/aaaa. Vazio: a mais recente que cobre a área."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Desmatamento",
        {
            "id": "dist",
            "label": "Perturbação da vegetação (OPERA DIST-S1)",
            "help": "O alerta de perturbação da vegetação do radar do Sentinel-1 (OPERA DIST-S1, JPL, pelo ASF DAAC da NASA), 30 m, na camada escolhida na janela do comando. A situação: a cor diz a etapa (amarelo, primeira detecção; laranja, provisória; vermelho, confirmada; roxo, encerrada, quando a vegetação voltou ao normal) e, mais escura, a confiança alta; sem perturbação fica transparente; as manchas vêm também como polígonos, e as cores podem ser as da paleta oficial da OPERA. A data: quantos dias antes do produto mais recente a perturbação foi vista pela primeira vez. A confiança, que cresce a cada passagem que a confirma. A intensidade: o maior desvio do sinal em relação ao histórico do lugar. O produto mais recente de cada tile (ou o de até o dia escolhido) que cruza o polígono da área, que acumula os alertas desde o começo do monitoramento (04/01/2026), juntado, recortado pela área e posto na grade do projeto. Pede o login Earthdata, que é grátis: o token vai no RustGIS (Início › Dados web › NASA Earthaccess › Earthdata Login), nunca no plugin. Áreas de até cerca de 400 km. Antes eram os comandos dist-situacao, dist-data, dist-confianca e dist-intensidade.",
            "icon": "unique",
            "params": "{\"camada\"?: \"situacao\" (padrão) | \"data\" | \"confianca\" | \"intensidade\", \"data\"?: \"dd/mm/aaaa\", os produtos até esse dia (padrão: os mais recentes), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30), \"paleta\"?: só na situação, \"brasildata\" (padrão: a cor diz a etapa e, mais escura, a confiança alta) | \"oficial\" (a da OPERA)}",
            "form": [
                {"name": "camada", "label": "Camada", "kind": "choice", "required": True, "choices": CAMADAS_DIST, "default": CAMADAS_DIST[0], "help": "A situação do alerta (a etapa e a confiança), a data da primeira detecção, a confiança ou a intensidade da perturbação."},
                {"name": "data", "label": "Até a data", "kind": "text", "help": "Os produtos até esse dia, dd/mm/aaaa: o alerta como estava então. Vazio: os mais recentes."},
                {"name": "paleta", "label": "Cores (só na situação)", "kind": "choice", "required": True, "choices": PALETAS, "default": PALETAS[0], "help": "Só na camada Situação. A do BrasilData: a cor diz a etapa do alerta e, mais escura, a confiança alta. A oficial: a paleta da OPERA."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Desmatamento",
        {
            "id": "prodes",
            "label": "Desmatamento anual (PRODES) ou perda de árvores (GFW)",
            "help": "O desmatamento anual do bioma escolhido na janela do comando mapeado pelo INPE (PRODES, TerraBrasilis): os polígonos de vegetação nativa suprimida a cada ano, pelo ano do desmatamento (de 2000, na Amazônia Legal de 2008, até o último ano publicado). Os biomas: Amazônia Legal, Cerrado, Caatinga, Mata Atlântica, Pantanal e Pampa; cada um é uma camada do INPE, e uma área fora do bioma escolhido não traz nada. Só o que cruza a área, recortado pela área; sem área, o que está na vista. Cuidados: mapeia o corte raso da vegetação nativa, não a degradação nem a regeneração; polígonos menores que a área mínima (1 ha no Cerrado e na Mata Atlântica, 6,25 ha na Amazônia) ficam de fora. Antes eram os comandos prodes-amazonia, prodes-cerrado, prodes-caatinga, prodes-mata-atlantica, prodes-pantanal e prodes-pampa. Na fonte Global Forest Watch: a perda de cobertura arbórea da Universidade de Maryland (Hansen et al., versão 1.13, CC BY 4.0), o ano em que as árvores com mais de 5 m foram derrubadas ou morreram, de 2001 a 2025, a 30 m, no Brasil inteiro e fora dele, sem login; só a área, lida de cada bloco de 10° que ela toca, posta na grade do projeto e recortada pelo contorno (sem grade no mapa, cria uma de 30 m). Inclui o corte de eucalipto e pínus e as árvores mortas pelo fogo: não é só desmatamento nem o dado oficial.",
            "icon": "polygon_layer",
            "params": "{\"fonte\"?: \"prodes\" (padrão) | \"gfw\", \"inicio\"?, \"fim\"?: os anos da perda no GFW (de 2001 a 2025; padrão, todos), \"celula\"?: no GFW, sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30), \"bioma\"?: \"amazonia\" (padrão: a Amazônia Legal) | \"cerrado\" | \"caatinga\" | \"mata-atlantica\" | \"pantanal\" | \"pampa\"}",
            "form": [
                {"name": "fonte", "label": "Fonte", "kind": "choice", "required": True, "choices": FONTES_DESMATAMENTO, "default": FONTES_DESMATAMENTO[0], "help": "O PRODES é o dado oficial do desmatamento da vegetação nativa, em polígonos, por bioma. O Global Forest Watch é a perda de árvores de qualquer tipo (também de eucalipto e pínus), a 30 m, em todo lugar."},
                {"name": "bioma", "label": "Bioma", "kind": "choice", "required": True, "choices": BIOMAS_PRODES, "default": BIOMAS_PRODES[0], "help": "O bioma do PRODES: cada um é uma camada do INPE. Uma área fora do bioma não traz nada. O Global Forest Watch não usa."},
                {"name": "inicio", "label": "Desde o ano (GFW)", "kind": "number", "default": 2001, "help": "Só no Global Forest Watch: o primeiro ano da perda mostrado (de 2001 a 2025)."},
                {"name": "fim", "label": "Até o ano (GFW)", "kind": "number", "default": 2025, "help": "Só no Global Forest Watch: o último ano da perda mostrado (de 2001 a 2025)."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Queimadas",
        {
            "id": "inpe-focos",
            "label": "Focos de calor (INPE)",
            "help": "Os focos de calor do INPE (Programa Queimadas) no período escolhido na janela do comando: as últimas 48 horas e os últimos 7 dias (BDQueimadas, TerraBrasilis, mesmo na virada do mês, mas nos primeiros dias do ano só os de janeiro) ou o mês corrente (os arquivos diários do servidor de dados do INPE). Só o que cruza a área, recortado pela área; sem área, o que está na vista. Para outras datas dos últimos 30 dias, mais ou menos, o comando Focos de calor: período. Antes eram os comandos inpe-focos-48h, inpe-focos-7d e inpe-focos-mes.",
            "icon": "point_layer",
            "params": "{\"periodo\"?: \"48h\" (padrão) | \"7d\" | \"mes\"}",
            "form": [
                {"name": "periodo", "label": "Período", "kind": "choice", "required": True, "choices": PERIODOS_FOCOS, "default": PERIODOS_FOCOS[0], "help": "As últimas 48 horas, os últimos 7 dias ou o mês corrente."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Queimadas",
        {
            "id": "inpe-focos-periodo",
            "label": "Focos de calor: período (INPE)",
            "help": "Os focos de calor do INPE de uma data a outra (dia/mês/ano, UTC) dos últimos 30 dias, mais ou menos: INPE, Programa Queimadas, pelos arquivos diários do servidor de dados do INPE; um dia sozinho é o dia do mês corrente. Só o que cruza a área, recortado pela área; sem área, o que está na vista. Os dias vêm da janela do comando; num RustGIS sem janelas de plugin, o mês corrente inteiro.",
            "icon": "time_slider",
            "params": "{\"de\"?: \"dd/mm/aaaa\" ou o dia do mês (1 a 31), \"ate\"?: \"dd/mm/aaaa\" ou o dia do mês (padrão: o mês corrente inteiro)}",
            "form": [
                {"name": "de", "label": "De", "kind": "text", "help": "O primeiro dia, dd/mm/aaaa, dos últimos 30 dias, mais ou menos (o INPE só guarda esses), ou só o dia do mês corrente. Vazio: o dia 1º do mês do fim."},
                {"name": "ate", "label": "Até", "kind": "text", "help": "O último dia, dd/mm/aaaa, ou só o dia do mês corrente. Vazio: o último arquivo do INPE, o de hoje (UTC), que ainda vai crescer."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Queimadas",
        {
            "id": "area-queimada",
            "label": "Área queimada (MODIS, 500 m)",
            "help": "A área queimada mapeada pelo satélite MODIS (NASA, MCD64A1, coleção 6.1), a 500 m, desde 2001: num mês, onde queimou; no ano, o mês da última queima de cada célula, e a área queimada em km². Completa os focos de calor do INPE com a cicatriz. Só a área, lida dos tiles do Planetary Computer, posta na grade do projeto e recortada pelo contorno; sem login.",
            "icon": "raster_layer",
            "params": "{\"ano\"?: 2001 a 2026 (padrão 2025), \"mes\"?: 1 a 12 (vazio: o ano todo), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2025, "help": "De 2001 a 2026 (o mês mais recente sai uns dois meses depois)."},
                {"name": "mes", "label": "Mês (1 a 12; vazio: o ano todo)", "kind": "number", "help": "Vazio: o ano inteiro, com o mês da última queima de cada célula."},
            ],
        },
    ),
    (
        "Vegetação e meio ambiente",
        "Queimadas",
        {
            "id": "risco-fogo",
            "label": "Risco de fogo (INPE)",
            "help": "O perigo meteorológico de fogo, de 0 a 1, do modelo de Risco de Fogo do INPE (Programa Queimadas, versão 11: dias de secura pela chuva, umidade, temperatura, vegetação, relevo e latitude): a média de 2001 a 2025 de um mês, a 1 km. Só a área, lida do arquivo do mês, posta na grade do projeto e recortada pelo contorno, nas cores das cinco classes do INPE: mínimo (abaixo de 0,15), baixo (até 0,40), médio (até 0,70), alto (até 0,95) e crítico. O mês vem da janela do comando, ou do controle Risco de fogo: mês no painel Área de trabalho (setembro até você mudar). Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "classify",
            "params": "{\"mes\"?: de 1 a 12 (padrão: o do painel, ou 9, setembro), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "mes", "label": "Mês", "kind": "choice", "required": True, "choices": MESES, "default": "setembro", "help": "O mês da climatologia: a média de 2001 a 2025 do perigo de fogo nesse mês. Setembro é o auge da estação de fogo no Brasil central; ao norte do equador, como em Roraima, a seca vai de dezembro a março."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima passado (ERA5)",
        {
            "id": "era5-chuva",
            "label": "Chuva do ERA5 (reanálise, desde 1940)",
            "help": "A chuva de um período passado, em mm: o total do período ou a média por ano, que num período de 30 anos é a normal do lugar." + FIM_ERA5,
            "icon": "graduated",
            "params": "{\"resumo\"?: \"total\" (padrão) | \"anual\", " + PARAMS_ERA5 + "}",
            "form": [{"name": "resumo", "label": "Resumo", "kind": "choice", "required": True, "choices": RESUMOS_ERA5, "default": RESUMOS_ERA5[0], "help": "A chuva somada no período, ou a média por ano (num período de vários anos)."}] + CAMPOS_ERA5,
        },
    ),
    (
        "Tempo e clima",
        "Clima passado (ERA5)",
        {
            "id": "era5-temperatura",
            "label": "Temperatura do ERA5 (reanálise, desde 1940)",
            "help": "A temperatura do ar a 2 m num período passado, em °C: a média da máxima do dia, da mínima ou da média, ajustada à altitude de cada ponto." + FIM_ERA5,
            "icon": "stretch",
            "params": "{\"tipo\"?: \"maxima\" (padrão) | \"minima\" | \"media\", " + PARAMS_ERA5 + "}",
            "form": [{"name": "tipo", "label": "Temperatura", "kind": "choice", "required": True, "choices": TEMPERATURAS, "default": TEMPERATURAS[2], "help": "A máxima ou a mínima de cada dia, em média no período, ou a média do dia."}] + CAMPOS_ERA5,
        },
    ),
    (
        "Tempo e clima",
        "Clima passado (ERA5)",
        {
            "id": "era5-umidade",
            "label": "Umidade do solo do ERA5 (reanálise, desde 1940)",
            "help": "A umidade da camada de cima do solo (0 a 7 cm) num período passado, em % do volume: a média dos dias." + FIM_ERA5,
            "icon": "dissolve",
            "params": "{" + PARAMS_ERA5 + "}",
            "form": CAMPOS_ERA5,
        },
    ),
    (
        "Tempo e clima",
        "Clima futuro",
        {
            "id": "clima-futuro",
            "label": "Clima futuro (CHELSA, CMIP6)",
            "help": 'O clima simulado pelos modelos do CMIP6 e posto a 1 km pelo CHELSA v2.1: uma variável bioclimática num período e num cenário futuros, ou a mudança em relação a 1981–2010. O aviso dá a faixa dos 5 modelos na área.',
            "icon": "time_next",
            "params": "{\"variavel\"?: \"temperatura\" (padrão) | \"temp-max\" | \"temp-min\" | \"chuva\" | \"chuva-mes-seco\" | \"sazonalidade-chuva\", \"cenario\"?: \"ssp126\" | \"ssp370\" (padrão) | \"ssp585\", \"periodo\"?: \"2011-2040\" | \"2041-2070\" (padrão) | \"2071-2100\", \"modelo\"?: \"media\" (padrão) | \"gfdl-esm4\" | \"ipsl-cm6a-lr\" | \"mpi-esm1-2-hr\" | \"mri-esm2-0\" | \"ukesm1-0-ll\", \"medida\"?: \"mudanca\" (padrão) | \"futuro\" | \"referencia\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "variavel", "label": "Variável", "kind": "choice", "required": True, "choices": VARIAVEIS_CHELSA, "default": VARIAVEIS_CHELSA[0], "help": "A temperatura ou a chuva: a média anual, os extremos do ano ou a sazonalidade da chuva (o coeficiente de variação dos meses)."},
                {"name": "cenario", "label": "Cenário", "kind": "choice", "required": True, "choices": CENARIOS_CHELSA, "default": CENARIOS_CHELSA[1], "help": "O caminho das emissões de gases de efeito estufa no século XXI, do CMIP6."},
                {"name": "periodo", "label": "Período", "kind": "choice", "required": True, "choices": PERIODOS_CHELSA, "default": PERIODOS_CHELSA[1], "help": "A média de 30 anos do clima futuro."},
                {"name": "modelo", "label": "Modelo", "kind": "choice", "required": True, "choices": MODELOS_CHELSA, "default": MODELOS_CHELSA[0], "help": "A média dos cinco modelos do ISIMIP3b, ou um deles."},
                {"name": "medida", "label": "Mostrar", "kind": "choice", "required": True, "choices": MEDIDAS_CHELSA, "default": MEDIDAS_CHELSA[0], "help": "A mudança (o futuro menos 1981–2010), o valor no futuro ou o valor em 1981–2010."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Atmosfera",
        {
            "id": "indicadores-seeg",
            "label": "Emissões de gases por município (SEEG)",
            "help": "As emissões de gases de efeito estufa por município, do SEEG (Observatório do Clima), num retrato de 2025 que vem com o plugin, em toneladas de cada gás no ano: o metano (CH4) total e o da agropecuária (sobretudo a fermentação no estômago do gado), dos resíduos (aterros e esgoto), da mudança de uso da terra (queimadas) e da energia; o CO2 emitido e o líquido (com as remoções pela floresta em pé e pela regeneração, que podem deixá-lo negativo); o óxido nitroso (N2O); e o CO2 equivalente líquido (AR5 do IPCC: CH4 × 28, N2O × 265). São estimativas a partir de dados de atividade (rebanhos, combustíveis, lixo, desmatamento), não medições. Na camada Indicadores por município (os municípios que cruzam a área, até 200, mostrados só dentro dela): os campos se somam aos que ela já tem; o layout faz o mapa do metano. Com um gás escolhido, a emissão líquida (menos as remoções) do ano, de 1990 a 2025, no total ou num setor; só no computador, com o RustGIS 0.11.0 ou mais novo.",
            "icon": "field",
            "params": "{\"gas\"?: \"retrato\" (padrão: todos, em 2025) | \"co2e\" | \"co2\" | \"ch4\" | \"n2o\" (só no computador), com \"setor\"?: \"agropecuaria\" | \"energia\" | \"uso-da-terra\" | \"residuos\" | \"industria\", \"ano\"?: 1990 a 2025}",
            "form": [
                {"name": "gas", "label": "Gás", "kind": "choice", "required": True, "choices": GASES_SEEG, "default": GASES_SEEG[0], "help": "Um gás só é baixado na hora, no RustGIS do computador, e aceita o setor e o ano."},
                {"name": "setor", "label": "Setor", "kind": "choice", "choices": SETORES_SEEG, "default": SETORES_SEEG[0]},
                {"name": "ano", "label": "Ano (vazio: 2025)", "kind": "number", "help": "De 1990 a 2025."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "Economia",
        {
            "id": "luzes-noturnas",
            "label": "Luzes noturnas (1992–2024)",
            "help": "As luzes da Terra à noite vistas por satélite, num ano de 1992 a 2024, em células de 30 segundos (cerca de 900 m): a série PCNL, que corrige um pelo outro os sensores DMSP (até 2013) e VIIRS (depois). Mostram cidades, estradas e eletrificação, e servem para acompanhar o crescimento urbano e a economia de municípios e regiões. O valor é relativo, sem unidade (0: sem luz). De Li, Cao e outros (2023), CC BY 4.0: a janela da área no recorte do Brasil, posta na grade do projeto e recortada. Sem login.",
            "icon": "raster_layer",
            "params": "{\"ano\"?: de 1992 a 2024 (padrão: 2024), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2024, "help": "De 1992 a 2024."},
            ],
        },
    ),
    (
        "Sociedade e economia",
        "Economia",
        {
            "id": "luzes-mudanca",
            "label": "Mudança das luzes noturnas",
            "help": "Quanto a luz à noite mudou entre dois anos, de 1992 a 2024: o último menos o primeiro, célula a célula, das mesmas Luzes noturnas (PCNL, 30 segundos, cerca de 900 m). Laranja: mais luz (a cidade que cresce, a eletrificação rural); roxo: menos. Entre 2013 e 2014 o sensor muda, e parte da diferença pode vir da troca (um aviso diz isso): para o mesmo sensor, fique até 2013 ou a partir de 2014.",
            "icon": "raster_layer",
            "params": "{\"inicio\"?: o primeiro ano, de 1992 a 2023 (padrão: 2014), \"fim\"?: o último, até 2024 (padrão: 2024), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "inicio", "label": "Primeiro ano", "kind": "number", "required": True, "default": 2014, "help": "De 1992 a 2023. De 2014 em diante é o mesmo sensor."},
                {"name": "fim", "label": "Último ano", "kind": "number", "required": True, "default": 2024, "help": "Depois do primeiro, até 2024."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Atmosfera",
        {
            "id": "metano-tropomi",
            "label": "Metano no ar (Sentinel-5P)",
            "help": "A coluna média de metano no ar (XCH4, em ppb) medida pelo satélite Sentinel-5P (instrumento TROPOMI, do Copernicus): a média do ano ou de um mês, numa grade de 0,1° (cerca de 11 km) que o BrasilData calcula das órbitas do satélite, só com os pixels de boa qualidade (qa > 0,5): quase toda a Amazônia fica sem dado. Mostra onde há mais metano no ar, não quanto cada lugar emite: o valor cai com a altitude (há menos ar acima) e varia com a estação; manchas altas que se repetem nos meses apontam fontes, como áreas alagadas, pecuária e aterros. Numa área, a janela dela, lida do arquivo do Brasil e mascarada pelo contorno (as células da divisa aparecem cortadas por ele); sem área, o Brasil inteiro, lido pela vista. A camada fica abaixo dos rios, das estradas e das localidades. Contém dados modificados do Copernicus Sentinel (ESA). Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "graduated",
            "params": "{\"periodo\"?: \"média de 2023\" (padrão) | \"março de 2023\" | \"2023-03\"}",
            "form": [
                {
                    "name": "periodo",
                    "label": "Período",
                    "kind": "choice",
                    "required": True,
                    "choices": ["média de 2023"] + [f"{m} de 2023" for m in ("janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro")],
                    "default": "média de 2023",
                    "help": "A média do ano, ou de um mês: na estação chuvosa as áreas alagadas emitem mais, e um mês tem menos observações (as nuvens tiram dias)."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Satélites do JAXA",
        {
            "id": "jaxa-chuva",
            "label": "Chuva por satélite (GSMaP, JAXA)",
            "help": "A chuva estimada por satélite do GSMaP (Global Satellite Mapping of Precipitation, a partir dos satélites GPM e de outros, ajustada com pluviômetros), em mm por dia: a média dos meses do período, desde março de 2000, a 0,1° (cerca de 11 km)." + FIM_JAXA,
            "icon": "graduated",
            "params": "{" + PARAMS_JAXA + "}",
            "form": CAMPOS_JAXA,
        },
    ),
    (
        "Tempo e clima",
        "Satélites do JAXA",
        {
            "id": "jaxa-umidade",
            "label": "Umidade do solo (AMSR2, JAXA)",
            "help": "A umidade da camada de cima do solo, em %, do radiômetro de micro-ondas AMSR2 (satélite GCOM-W, passagem do dia), desde julho de 2012, a 0,1° (cerca de 11 km). Os valores são baixos e escuros sob a floresta e altos perto de rios e do mar: use como padrão relativo, para comparar lugares e meses." + FIM_JAXA,
            "icon": "dissolve",
            "params": "{" + PARAMS_JAXA + "}",
            "form": CAMPOS_JAXA,
        },
    ),
    (
        "Tempo e clima",
        "Satélites do JAXA",
        {
            "id": "jaxa-temperatura",
            "label": "Temperatura da superfície (GCOM-C, JAXA)",
            "help": "A temperatura da superfície da terra, em °C, do sensor SGLI (satélite GCOM-C), de dia (por volta das 10h30) ou à noite (por volta das 22h30), desde 2018, a 1/24° (cerca de 4,6 km). Com nuvem, o mês fica com menos observações." + FIM_JAXA,
            "icon": "brightness",
            "params": "{\"turno\"?: \"dia\" (padrão) | \"noite\", " + PARAMS_JAXA + "}",
            "form": [{"name": "turno", "label": "Hora da passagem", "kind": "choice", "required": True, "choices": TURNOS_JAXA, "default": TURNOS_JAXA[0], "help": "De dia, a superfície aquecida pelo sol (o asfalto e o solo exposto ficam quentes); à noite, o calor que ela guarda."}] + CAMPOS_JAXA,
        },
    ),
    (
        "Tempo e clima",
        "Satélites do JAXA",
        {
            "id": "jaxa-evapotranspiracao",
            "label": "Evapotranspiração (GCOM-C, JAXA)",
            "help": "A água que o solo e as plantas devolvem ao ar, em mm por dia: a evapotranspiração do JASMES, do sensor SGLI (satélite GCOM-C), a 0,05° (cerca de 5,5 km), desde abril de 2025 (os meses anteriores não estão no STAC do JAXA Earth)." + FIM_JAXA,
            "icon": "dra",
            "params": "{" + PARAMS_JAXA + "}",
            "form": CAMPOS_JAXA,
        },
    ),
    (
        "Tempo e clima",
        "Satélites do JAXA",
        {
            "id": "jaxa-seca",
            "label": "Índice de seca SPI (GSMaP, JAXA)",
            "help": "O índice de precipitação padronizado (SPI) do GSMaP: quanto a chuva do mês fugiu da normal, em desvios-padrão (abaixo de -1, seca; abaixo de -2, seca extrema; acima de 1, chuva acima do normal), desde junho de 2019, a cerca de 22 km." + FIM_JAXA,
            "icon": "classify",
            "params": "{" + PARAMS_JAXA + "}",
            "form": CAMPOS_JAXA,
        },
    ),
    (
        "Tempo e clima",
        "Previsão",
        {
            "id": "chuva-prevista",
            "label": "Chuva prevista (Open-Meteo)",
            "help": "A chuva prevista somada nos próximos dias, a partir de hoje (horário de Brasília), de um modelo global de previsão do tempo pelo Open-Meteo: o ECMWF IFS (o padrão), o AIFS do ECMWF (de inteligência artificial), o GFS da NOAA, o ICON do DWD ou o melhor do Open-Meteo para o lugar. Os valores diários vêm nos nós de uma grade de 0,25° (cerca de 28 km) que cercam a área e viram um raster, interpolado (bilinear) para a grade do projeto e recortado pela área. Numa área grande, a grade de pontos fica mais aberta (até 400 pontos). Uma rodada só oscila muito na segunda semana: para a faixa provável, use a Chuva do ensemble. O modelo e os dias vêm da janela do comando; num RustGIS sem janelas de plugin, o ECMWF IFS em 15 dias. Precisa de um RustGIS com o Polígonos para raster (raster.rasterize, desde a 0.6.0).",
            "icon": "time_next",
            "params": "{\"modelo\"?: \"ecmwf\", \"aifs\", \"gfs\", \"icon\" ou \"melhor\" (padrão: ecmwf), \"dias\"?: de 1 a 16, cortado nos dias do modelo (padrão 15), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {
                    "name": "modelo",
                    "label": "Modelo",
                    "kind": "choice",
                    "required": True,
                    "choices": MODELOS_PREVISAO,
                    "default": MODELOS_PREVISAO[0],
                    "help": "O modelo de previsão. O ECMWF IFS costuma acertar mais; o AIFS é o modelo de IA do ECMWF, mais suave; o GFS é o da NOAA; o ICON, do serviço alemão, vai até 7 dias."
                },
                {
                    "name": "dias",
                    "label": "Dias",
                    "kind": "number",
                    "required": True,
                    "default": 15,
                    "help": "Quantos dias somar, de 1 a 16, contando hoje. Acima dos dias do modelo, vale o máximo dele."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Previsão",
        {
            "id": "chuva-ensemble",
            "label": "Chuva do ensemble: chance e faixa provável (Open-Meteo)",
            "help": "A chuva dos próximos dias nos membros de um ensemble (o mesmo modelo rodado várias vezes com pequenas diferenças), pelo Open-Meteo: o ECMWF ENS (51 membros, o padrão), o AIFS-ENS do ECMWF (51) ou o GEFS da NOAA (31, a 0,5°). Mostra a chance (%) de a chuva somada passar de um limiar, a média dos membros, o cenário seco (percentil 10) ou o chuvoso (percentil 90): mais confiável que uma rodada só, que oscila muito de uma para a outra na segunda semana. Os valores vêm nos nós de uma grade de 0,25° que cercam a área (até 58 pontos no ECMWF e 96 no GEFS; numa área grande, mais abertos) e viram um raster, interpolado para a grade do projeto e recortado pela área. Precisa de um RustGIS com o Polígonos para raster (raster.rasterize, desde a 0.6.0).",
            "icon": "graduated",
            "params": "{\"modelo\"?: \"ecmwf\", \"aifs\" ou \"gfs\" (padrão: ecmwf), \"medida\"?: \"chance\", \"media\", \"p10\" ou \"p90\" (padrão: chance), \"limiar\"?: mm, para a chance (padrão 100), \"dias\"?: de 1 a 16 (padrão 15), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {
                    "name": "modelo",
                    "label": "Ensemble",
                    "kind": "choice",
                    "required": True,
                    "choices": MODELOS_ENSEMBLE,
                    "default": MODELOS_ENSEMBLE[0],
                    "help": "O ensemble. O ECMWF ENS é o de referência; o AIFS-ENS é o de IA do ECMWF; o GEFS é o da NOAA, mais grosso (0,5°)."
                },
                {
                    "name": "medida",
                    "label": "O que mostrar",
                    "kind": "choice",
                    "required": True,
                    "choices": MEDIDAS_ENSEMBLE,
                    "default": MEDIDAS_ENSEMBLE[0],
                    "help": "A chance de passar do limiar, em %; ou a chuva, em mm: a média dos membros, o cenário seco (9 em 10 membros dão mais que isso) ou o chuvoso (só 1 em 10 dá mais)."
                },
                {
                    "name": "limiar",
                    "label": "Limiar (mm)",
                    "kind": "number",
                    "required": True,
                    "default": 100,
                    "help": "Para a chance: a chuva somada, em mm, que se quer saber se passa. Por exemplo, 50 mm em 7 dias, ou 150 mm em 15."
                },
                {
                    "name": "dias",
                    "label": "Dias",
                    "kind": "number",
                    "required": True,
                    "default": 15,
                    "help": "Quantos dias somar, de 1 a 16, contando hoje."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Previsão",
        {
            "id": "temperatura-prevista",
            "label": "Temperatura prevista (Open-Meteo)",
            "help": "A temperatura do ar a 2 m prevista para os próximos dias, a partir de hoje (horário de Brasília): a média, nos dias pedidos, da máxima do dia, da mínima ou da média, de um modelo global pelo Open-Meteo (o ECMWF IFS por padrão), ajustada à altitude de cada ponto. Os valores vêm nos nós de uma grade de 0,25° em volta da área e viram um raster, interpolado para a grade do projeto e recortado pela área: o mapa mostra a variação regional, não o frio dos vales nem o calor das cidades. O tipo, o modelo e os dias vêm da janela do comando; sem janelas de plugin, a máxima do ECMWF IFS em 7 dias. Precisa de um RustGIS com o Polígonos para raster (raster.rasterize, desde a 0.6.0).",
            "icon": "stretch",
            "params": "{\"tipo\"?: \"maxima\", \"minima\" ou \"media\" (padrão: maxima), \"modelo\"?: \"ecmwf\", \"aifs\", \"gfs\", \"icon\" ou \"melhor\" (padrão: ecmwf), \"dias\"?: de 1 a 16 (padrão 7), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {
                    "name": "tipo",
                    "label": "Temperatura",
                    "kind": "choice",
                    "required": True,
                    "choices": TEMPERATURAS,
                    "default": TEMPERATURAS[0],
                    "help": "A máxima ou a mínima de cada dia, em média nos dias pedidos, ou a média do dia."
                },
                {
                    "name": "modelo",
                    "label": "Modelo",
                    "kind": "choice",
                    "required": True,
                    "choices": MODELOS_PREVISAO,
                    "default": MODELOS_PREVISAO[0],
                    "help": "O modelo de previsão."
                },
                {
                    "name": "dias",
                    "label": "Dias",
                    "kind": "number",
                    "required": True,
                    "default": 7,
                    "help": "Quantos dias, de 1 a 16, contando hoje."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Chuva observada",
        {
            "id": "chirps-mes",
            "label": "Chuva do mês (CHIRPS v3 ou IMERG)",
            "help": "A chuva total de um mês, de uma de duas fontes. CHIRPS v3.0 (Climate Hazards Center, Universidade da Califórnia em Santa Bárbara): satélite e estações, a 0,05° (cerca de 5,5 km), só em terra, de 1981 até o último mês fechado (sai na terceira semana do mês seguinte); só no app desktop. IMERG (GPM, NASA), pelos stores Zarr do NASA POWER: satélites de micro-ondas e infravermelho calibrados com pluviômetros, a 0,1° (cerca de 11 km), na terra e no mar, desde 1998 (o mês sai no começo do mês seguinte; os meses recentes podem ser regravados quando sai o IMERG Final, uns 3,5 meses depois), com o ano inteiro, a média de 2001 a 2020 e a anomalia; precisa do RustGIS 0.10.0. Período: mm/aaaa (um mês) ou, no IMERG, aaaa (o ano); na média, mm (um mês) ou vazio (o ano). Vazio no total: o mês mais recente. Só a área, posta na grade do projeto e recortada pelo contorno.",
            "icon": "history",
            "params": "{\"fonte\"?: \"chirps\" (padrão) | \"imerg\", \"medida\"?: \"valor\" (padrão) | \"media\" | \"anomalia\" (só no IMERG), \"mes\"?: \"mm/aaaa\", ou no IMERG \"aaaa\" (o ano) e, na média, \"mm\" (padrão: o mês mais recente; na média, o ano), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "fonte", "label": "Fonte", "kind": "choice", "required": True, "choices": FONTES_CHUVA, "default": FONTES_CHUVA[0], "help": "O CHIRPS tem mais detalhe em terra; o IMERG cobre o mar e tem a média e a anomalia."},
                {"name": "medida", "label": "O que mostrar", "kind": "choice", "required": True, "choices": MEDIDAS_CHUVA, "default": MEDIDAS_CHUVA[0], "help": "O total do período; a média de 2001 a 2020 e a anomalia (o total menos a média) só no IMERG."},
                {
                    "name": "mes",
                    "label": "Período",
                    "kind": "text",
                    "help": "mm/aaaa (por exemplo 10/2026) para um mês; no IMERG, aaaa para o ano todo e, na média, mm para um mês ou vazio para o ano. Vazio no total: o mês mais recente."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Chuva observada",
        {
            "id": "cemaden-chuva",
            "label": "Chuva nas estações (CEMADEN e INMET)",
            "help": "A chuva medida agora nas estações da rede do CEMADEN (pluviômetros automáticos, do semiárido e das estações hidrológicas, geotécnicas e agrometeorológicas): os acumulados de 1, 3, 6, 12, 24, 48, 72 e 96 horas e a hora da última leitura (UTC), atualizados a cada 10 minutos, com as cores da chuva em 24 horas. Só as estações dentro da área, recortadas por ela; sem área, as da vista. Os valores vêm do serviço do mapa interativo do CEMADEN, por estado (até 6 estados por vez), e as coordenadas, da lista das estações que vem no plugin: uma estação instalada depois desta versão fica de fora, e o aviso diz quantas. Só no app desktop: o servidor não aceita pedidos do app web. Com o INMET, a chuva média do ano e a temperatura das estações automáticas, de 2000 a 2024, e a tabela com os meses; só no computador, com o RustGIS 0.11.0 ou mais novo.",
            "icon": "point_layer",
            "params": "{\"fonte\"?: \"cemaden\" (padrão: a chuva agora) | \"inmet\" (médias e série mensal de chuva e temperatura, 2000 a 2024; só no computador)}",
            "form": [
                {"name": "fonte", "label": "Dados", "kind": "choice", "required": True, "choices": ["Chuva agora (CEMADEN)", "Médias e série mensal, 2000 a 2024 (INMET)"], "default": "Chuva agora (CEMADEN)", "help": "As do INMET trazem a chuva média do ano e a temperatura de cada estação automática da área, e uma tabela com os meses. Alguns MB por estação."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Chuva observada",
        {
            "id": "pardig-agora",
            "label": "Chuva agora (PARDIG)",
            "help": "A taxa de chuva de agora, em mm/h, estimada por IA a partir de satélites (PARDIG, do Google DeepMind e do Google Research, treinado no radar do satélite GPM da NASA e da JAXA), a 0,1° (cerca de 10 km), a cada 15 minutos. O quadro mais recente sai com umas 5 horas de atraso (de 2 a 8 horas: os quadros chegam em lotes de 6 horas); com a hora na janela do comando, o daquele momento, de 1999 em diante. Só a área, lida do quadro mundial no Google Cloud Storage, posta na grade do projeto e recortada pelo contorno. Dado experimental, não é alerta oficial. Só no app desktop: o servidor não aceita pedidos do app web. Precisa de um RustGIS que leia a janela de um store Zarr (layer.addZarr com bbox).",
            "icon": "history",
            "params": "{\"quando\"?: \"dd/mm/aaaa hh:mm\", no horário de Brasília (padrão: o quadro mais recente), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {
                    "name": "quando",
                    "label": "Data e hora",
                    "kind": "text",
                    "help": "dd/mm/aaaa hh:mm, no horário de Brasília (por exemplo 16/11/2026 07:30), de 01/01/1999 em diante; arredonda para baixo aos 15 minutos. Vazio: o quadro mais recente."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Chuva observada",
        {
            "id": "hidroestimador",
            "label": "Chuva agora (Hidroestimador, INPE)",
            "help": "A taxa de chuva de agora, em mm/h, estimada pela temperatura do topo das nuvens no infravermelho do satélite GOES-19 (Hidroestimador, da Divisão de Satélites e Sistemas Ambientais do INPE), a cerca de 4 km, a cada 10 minutos, na América do Sul. O horário mais recente sai uns 15 minutos depois; com a hora na janela do comando, o daquele momento, de abril de 2025 em diante. O arquivo do horário (4 MB) vem do repositório do INPE, é posto na grade do projeto e recortado pelo contorno; as células sem chuva ficam sem cor. É uma estimativa por satélite, não é alerta oficial. Precisa do RustGIS 0.11.0 ou mais novo, que lê o binário GrADS do INPE.",
            "icon": "history",
            "params": "{\"quando\"?: \"dd/mm/aaaa hh:mm\", no horário de Brasília (padrão: o horário mais recente), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {
                    "name": "quando",
                    "label": "Data e hora",
                    "kind": "text",
                    "help": "dd/mm/aaaa hh:mm, no horário de Brasília (por exemplo 14/12/2026 12:40), de abril de 2025 em diante; arredonda para baixo aos 10 minutos. Vazio: o horário mais recente."
                }
            ]
        },
    ),
    (
        "Tempo e clima",
        "Desastres",
        {
            "id": "cemaden-alertas",
            "label": "Alertas vigentes (CEMADEN)",
            "help": "Os alertas de risco geo-hidrológico vigentes do CEMADEN (risco hidrológico, como enxurradas e inundações, e movimentos de massa, como deslizamentos), nos níveis moderado, alto e muito alto, emitidos para a Defesa Civil: o município inteiro com alerta, nas cores do nível, com o evento, o nível e a hora da emissão e da última atualização (horário de Brasília). Vêm inteiros, sem recorte, os municípios com alerta que têm ao menos 3% dentro da área, porque o alerta vale para o município todo (uma lasca da divisa de um vizinho não conta); sem área, os do retângulo da vista. Sem alerta na área, o aviso diz quantos há no Brasil. Só no app desktop: o servidor não aceita pedidos do app web.",
            "icon": "polygon_layer",
            "params": "{}",
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "sol-radiacao",
            "label": "Radiação solar (NASA POWER)",
            "help": "A irradiação global horizontal na superfície, com todos os céus (nuvens incluídas), em kWh/m² por dia: a média diária de 2001 a 2025, do NASA POWER (CERES SYN1deg, NASA Langley), em células de 1° (cerca de 110 km). As células em volta da área, com uma de margem, viram um raster de 1°, que é interpolado (bilinear) para a grade do projeto e recortado pela área: o mapa mostra como a radiação varia de uma célula para a outra, não detalhes menores que 1°. O período, o ano ou um mês, vem da janela do comando; num RustGIS sem janelas de plugin, a média do ano. Precisa de um RustGIS com o Polígonos para raster (raster.rasterize, desde a 0.6.0).",
            "icon": "brightness",
            "params": "{\"mes\"?: de 1 a 12, a média diária desse mês (padrão: a do ano), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "mes", "label": "Período", "kind": "choice", "required": True, "choices": [MEDIA_DO_ANO] + MESES, "default": MEDIA_DO_ANO, "help": "A média diária do ano, ou a de um mês, de 2001 a 2025."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "vento-50m",
            "label": "Vento a 50 m (NASA POWER)",
            "help": "A velocidade média do vento a 50 m de altura, em m/s: a média de 2001 a 2025, do ano ou de um mês, do NASA POWER (reanálise MERRA-2, NASA), em células de 0,625° × 0,5° (cerca de 55 × 65 km). As células em volta da área, com margem, viram um raster, interpolado (bilinear) para a grade do projeto e recortado pela área. Serve para o país, uma região ou um estado: é um modelo de cerca de 50 km, que não mostra o efeito do relevo nem serve para localizar turbinas; numa área com menos de umas 10 células, um aviso diz isso. Sem login. Precisa de um RustGIS com o Polígonos para raster (raster.rasterize, desde a 0.6.0).",
            "icon": "raster_layer",
            "params": "{\"mes\"?: de 1 a 12, a média desse mês (padrão: a do ano), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "mes", "label": "Período", "kind": "choice", "required": True, "choices": [MEDIA_DO_ANO] + MESES, "default": MEDIA_DO_ANO, "help": "A média do ano, ou a de um mês, de 2001 a 2025."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "power-umidade",
            "label": "Umidade do solo nas raízes (NASA POWER)",
            "help": "A umidade do primeiro metro do solo: a média, o valor de um mês ou ano, ou a anomalia (o quanto ele fugiu da média do mesmo mês ou ano)." + FIM_POWER,
            "icon": "classify",
            "params": PARAMS_POWER,
            "form": CAMPOS_POWER,
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "modis-evapotranspiracao",
            "label": "Evapotranspiração do ano (MODIS, 500 m)",
            "help": "A evapotranspiração real de um ano (a água que o solo e as plantas devolvem ao ar), em mm, do MODIS (NASA, MOD16A3GF, coleção 6.1, com as falhas preenchidas), a 500 m, de 2001 a 2025. Mais fina que a do NASA POWER (cerca de 55 km) e com série mais longa que a do JAXA. Só a área, lida dos tiles do Planetary Computer, posta na grade do projeto e recortada pelo contorno; sem login. Cidades e água ficam sem dado.",
            "icon": "raster_layer",
            "params": "{\"ano\"?: 2001 a 2025 (padrão 2025), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2025, "help": "De 2001 a 2025."},
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "power-evapotranspiracao",
            "label": "Evapotranspiração (NASA POWER)",
            "help": "A evapotranspiração (a água que o solo e as plantas devolvem ao ar): a média, o valor de um mês ou ano, ou a anomalia (o quanto ele fugiu da média do mesmo mês ou ano). O aviso traz o total em mm. A do JAXA é mais fina (5,5 km), mas só desde 2025." + FIM_POWER,
            "icon": "dra",
            "params": PARAMS_POWER,
            "form": CAMPOS_POWER,
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "power-agro",
            "label": "Geada, temperatura do solo e graus-dia (NASA POWER)",
            "help": "Os dias de geada (mínima a 2 m abaixo de 0 °C), a temperatura da camada de cima do solo ou os graus-dia acima de 10 °C (o calor útil às plantas, somado no mês ou no ano): a média, o valor de um mês ou ano, ou a anomalia (o quanto ele fugiu da média). Numa célula de 50 km, a geada das baixadas e dos topos fica diluída." + FIM_POWER,
            "icon": "classify",
            "params": "{\"variavel\"?: \"geada\" (padrão) | \"temperatura-solo\" | \"graus-dia\", " + PARAMS_POWER[1:],
            "form": [
                {"name": "variavel", "label": "Variável", "kind": "choice", "required": True, "choices": VARIAVEIS_AGRO, "default": VARIAVEIS_AGRO[0], "help": "Os dias de geada e os graus-dia somam os dias do mês ou do ano; a temperatura do solo é a média."},
            ] + CAMPOS_POWER,
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "wapor-evapotranspiracao",
            "label": "Evapotranspiração real a 300 m (WaPOR, FAO)",
            "help": "A água que a terra devolve ao ar, medida por satélite a 300 m: a evapotranspiração real com a interceptação, ou uma das partes dela (a transpiração das plantas, a evaporação do solo, a interceptação pelas folhas), num ano (mm/ano), mês (mm/mês) ou decêndio (mm/dia, a média dos 10 dias). Serve para o consumo de água de lavouras, pastagens e irrigação. O NASA POWER é de 50 km, e o JAXA, de 5,5 km e só desde 2025." + FIM_WAPOR,
            "icon": "dra",
            "params": "{\"medida\"?: \"aeti\" (padrão) | \"transpiracao\" | \"evaporacao\" | \"interceptacao\", \"passo\"?: \"ano\" (padrão) | \"mes\" | \"decendio\", \"ano\"?: de 2018 em diante (padrão: o último período publicado), \"mes\"?: de 1 a 12, \"decendio\"?: de 1 a 3, \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "medida", "label": "Medida", "kind": "choice", "required": True, "choices": MEDIDAS_WAPOR_ET, "default": MEDIDAS_WAPOR_ET[0], "help": "A evapotranspiração real é a soma da transpiração, da evaporação do solo e da interceptação."},
                {"name": "passo", "label": "Passo", "kind": "choice", "required": True, "choices": PASSOS_WAPOR, "default": PASSOS_WAPOR[0], "help": "O total do ano ou do mês, ou a média por dia do decêndio."},
                ANO_WAPOR,
                MES_WAPOR,
                DECENDIO_WAPOR,
            ],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "wapor-umidade",
            "label": "Umidade relativa do solo a 300 m (WaPOR, FAO)",
            "help": "A umidade relativa da zona das raízes, de 0% (no ponto de murcha) a 100% (na capacidade de campo), num decêndio, estimada a 300 m pelo balanço de energia do WaPOR: onde a planta transpira menos do que poderia, o solo está mais seco." + FIM_WAPOR,
            "icon": "classify",
            "params": "{\"ano\"?: de 2018 em diante (padrão: o último decêndio publicado), \"mes\"?: de 1 a 12, \"decendio\"?: de 1 a 3, \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [ANO_WAPOR, MES_WAPOR, DECENDIO_WAPOR],
        },
    ),
    (
        "Tempo e clima",
        "Clima",
        {
            "id": "gaez-clima",
            "label": "Clima agrícola (GAEZ v5, FAO)",
            "help": "Um indicador do clima para a agricultura, a 5′ (cerca de 9 km), na média de 1981–2000 ou de 2001–2020 (clima AgERA5): a classe de Köppen-Geiger, o período de crescimento (os dias do ano com água e temperatura para as plantas crescerem), a razão entre a chuva e a evapotranspiração potencial, a temperatura média, a chuva do ano ou os dias de geada. Numa grade mais fina que 9 km, fica na resolução do dado, fora da grade do projeto." + FIM_GAEZ,
            "icon": "brightness",
            "params": "{\"indicador\"?: \"koppen\" (padrão) | \"periodo-crescimento\" | \"p-pet\" | \"temperatura\" | \"chuva\" | \"dias-geada\", \"periodo\"?: \"2001-2020\" (padrão) | \"1981-2000\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "indicador", "label": "Indicador", "kind": "choice", "required": True, "choices": INDICADORES_GAEZ, "default": INDICADORES_GAEZ[0], "help": "O Köppen vem em classes, com o nome de cada uma; os outros, em valores."},
                {"name": "periodo", "label": "Período", "kind": "choice", "required": True, "choices": PERIODOS_CLIMA_GAEZ, "default": PERIODOS_CLIMA_GAEZ[0], "help": "A média de 20 anos do clima observado (AgERA5)."},
            ],
        },
    ),
    (
        "Água",
        "Recursos hídricos",
        {
            "id": "agua-superficial",
            "label": "Água superficial 1984–2024 (JRC)",
            "help": "Onde houve água em 41 anos de imagens do Landsat, a 30 m, do Global Surface Water do JRC (Comissão Europeia e Google): a ocorrência (% dos meses com água), a recorrência (% dos anos em que ela voltou), os meses com água em 2024, a mudança da ocorrência de 1984–1999 para 2000–2024 ou as transições (água permanente, sazonal, nova, perdida...). Mostra as várzeas, as lagoas temporárias e os reservatórios que encolheram. Só a área, lida dos blocos de 10° do servidor do JRC, posta na grade do projeto e recortada pelo contorno; sem login. Se ele não atende, e no app web, vem a versão anterior, até 2020, do Planetary Computer.",
            "icon": "raster_layer",
            "params": "{\"camada\"?: \"ocorrencia\" (padrão) | \"recorrencia\" | \"sazonalidade\" | \"mudanca\" | \"transicoes\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "camada", "label": "Camada", "kind": "choice", "required": True, "choices": CAMADAS_AGUA, "default": CAMADAS_AGUA[0], "help": "A ocorrência diz quanto tempo houve água; a recorrência, se ela volta todo ano; a mudança e as transições, o que ganhou ou perdeu água entre os dois períodos."},
            ],
        },
    ),
    (
        "Água",
        "Recursos hídricos",
        {
            "id": "inundacao-glofas",
            "label": "Inundação por tempo de retorno (GloFAS, JRC)",
            "help": "A profundidade da água numa cheia de 10, 20, 50, 75, 100, 200 ou 500 anos de tempo de retorno, nos mapas globais de perigo de inundação do JRC (CEMS-GloFAS 2.1, modelos LISFLOOD e LISFLOOD-FP), a 90 m. Só nos rios de bacia maior que uns 500 km²: os córregos não entram, e fora da mancha da cheia fica sem dado. Só a área, lida dos blocos de 10° da cópia do Source Cooperative, posta na grade do projeto e recortada pelo contorno; sem login. Licença CC BY 4.0.",
            "icon": "raster_layer",
            "params": "{\"retorno\"?: 10 | 20 | 50 | 75 | 100 (padrão) | 200 | 500, \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "retorno", "label": "Tempo de retorno", "kind": "choice", "required": True, "choices": RETORNOS_GLOFAS, "default": RETORNOS_GLOFAS[4], "help": "A cheia de 100 anos tem 1% de chance de ser igualada ou passada em cada ano; a de 10 anos, 10%."},
            ],
        },
    ),
    (
        "Água",
        "Vazão e nível",
        {
            "id": "vazao-estacoes",
            "label": "Vazão nas estações (ANA)",
            "help": "A vazão (m³/s) e o nível (cm) medidos agora nas estações telemétricas da ANA (rede hidrometeorológica nacional, do setor elétrico, de açudes e de setores regulados), de 15 em 15 minutos: a leitura mais recente de ontem e de hoje, com a hora (Brasília). A cor diz se a vazão de agora está baixa ou alta para aquele rio, pelas estatísticas da série da estação no SNIRH: muito baixa (abaixo da Q95), abaixo ou acima da mediana, alta (acima da Q10) ou cheia (acima da cheia de 10 anos); a estação sem curva-chave traz só o nível. Só as estações dentro da área, recortadas por ela (até 40 no retângulo; o serviço responde uma estação por vez, e o RustGIS dá 60 s a cada clique: se alguma não responder a tempo, fica de fora, e um novo clique completa); sem área, as da vista. As coordenadas vêm da lista das estações que vem no plugin: uma estação instalada depois desta versão fica de fora. Dado bruto da telemetria, sem consistência.",
            "icon": "point_layer",
            "params": "{}",
        },
    ),
    (
        "Água",
        "Vazão e nível",
        {
            "id": "vazao-referencia",
            "label": "Vazão de referência dos rios (UFRGS)",
            "help": "A vazão Q95 (a superada em 95% do tempo) e a média de longo termo de cada trecho de rio, estimadas por aprendizado de máquina pelo IPH/UFRGS para 456 mil bacias, com o intervalo de 90%. A cor é a vazão por km² (L/s·km²), que mostra onde os rios secam e onde rendem água; a largura, a área de drenagem. Num município ou numa bacia (até 2° de lado), a rede completa, lida no lugar; numa área maior ou sem área, os rios com 500 km² ou mais, baixados (56 MB) e recortados. Estimativa, não medida: não vale como vazão de outorga. Só no app desktop. CC BY 4.0.",
            "icon": "graduated",
            "params": "{\"vazao\"?: \"q95\" (padrão) | \"media\"}",
            "form": [
                {"name": "vazao", "label": "Vazão", "kind": "choice", "required": True, "choices": VAZOES, "default": VAZOES[0], "help": "A Q95 é a vazão de estiagem, a que o rio passa em 95% do tempo; a média é a de muitos anos."},
            ],
        },
    ),
    (
        "Água",
        "Recursos hídricos",
        {
            "id": "mapbiomas-irrigacao",
            "label": "Sistemas de irrigação (MapBiomas)",
            "help": "Os sistemas de irrigação mapeados pelo MapBiomas a 30 m com imagens Landsat: pivô central (roxo), outros sistemas, sobretudo no Semiárido (azul-claro), e inundação, o arroz irrigado (rosa). O ano, de 1985 a 2025, vem da janela do comando; num RustGIS sem janelas de plugin, do controle MapBiomas: ano, no painel Área de trabalho (2025 até você mudar). Um mapa para ver, do Brasil inteiro, que vale por algumas horas: o MapBiomas não publica um arquivo dele que se leia pela área. Para a área equipada em números, há a do GMIA v5 (FAO); para os pivôs como polígonos, os da ANA.",
            "icon": "web_map",
            "params": "{\"ano\"?: de 1985 a 2025 (padrão: o do painel, ou 2025)}",
            "form": [
                {"name": "ano", "label": "Ano", "kind": "number", "required": True, "default": 2025, "help": "O ano do mapa, de 1985 a 2025."},
            ],
        },
    ),
    (
        "Água",
        "Recursos hídricos",
        {
            "id": "glwd-areas-umidas",
            "label": "Áreas úmidas (GLWD v2)",
            "help": "Onde há área úmida e de que tipo, em células de 15″ (cerca de 500 m), do Global Lakes and Wetlands Database v2 (GLWD v2): lagos, reservatórios, grandes rios, várzeas, brejos, turfeiras, manguezais, deltas e arrozais, em 33 tipos, por volta de 1984 a 2020 (um mapa só, sem série por ano). Cada célula leva o tipo que mais ocupa nela. Serve para bacias, regiões e estados, e não para uma propriedade. Só a área, lida do recorte do Brasil feito pelo BrasilData e recortada pelo contorno; numa grade mais fina que 500 m, fica na resolução do dado, fora da grade do projeto. Sem login. Só no app desktop e no rustgis-cli.",
            "icon": "raster_layer",
            "params": "{\"celulas\"?: \"mais-de-50\" (padrão) | \"qualquer\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "celulas", "label": "Células com cor", "kind": "choice", "required": True, "choices": CELULAS_GLWD, "default": CELULAS_GLWD[0], "help": "Mais de 50%: onde a área úmida predomina. Qualquer: também as células com só um pedaço pequeno dela, como as dos riachos; mostra onde há área úmida, e não quanta."},
            ],
        },
    ),
    (
        "Água",
        "Recursos hídricos",
        {
            "id": "irrigacao-gmia",
            "label": "Área equipada para irrigação (GMIA v5, FAO)",
            "help": "A porcentagem de cada célula de 5′ (cerca de 9 km) equipada para irrigação, por volta de 2005, do Global Map of Irrigation Areas versão 5 (FAO e Universidade de Bonn). Só a área, lida do arquivo mundial da FAO e recortada pelo contorno, na resolução do dado (fora da grade do projeto); numa grade de células de uns 6 km ou mais, posta nela; a escala de cores vai de 0 ao máximo na área. Para a área irrigada por município, há o Censo Agropecuário 2017 (Agricultura). Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "graduated",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Meio físico",
        "Relevo",
        {
            "id": "elevacao",
            "label": "Elevação (Copernicus GLO-30)",
            "help": "Copernicus GLO-30 recortado pela área e posto na grade do projeto (Grade do projeto, no grupo Área). Só a área, lida de cada tile de 1° que ela toca (até 250 por clique: um estado), sem login. Sem grade, o primeiro clique cria a padrão da área. No app web, que ainda não lê só a área, tiles inteiros (até 4).",
            "icon": "relief",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30); com grade, só o da grade é aceito}",
        },
    ),
    (
        "Meio físico",
        "Relevo",
        {
            "id": "hand",
            "label": "Altura acima da drenagem (HAND, ASF)",
            "help": "A altura acima da drenagem mais próxima (HAND) da ASF a 30 m: o desnível de cada célula até o fundo do canal para onde ela drena, calculado sobre o Copernicus GLO-30 de 2021. Valores baixos marcam as várzeas, as baixadas e os solos sujeitos a encharcar; serve ao mapeamento de solos, às áreas úmidas e às APPs de margem. Só a área, lida de cada tile de 1° que ela toca (até 250 por clique), posta na grade do projeto e recortada pelo contorno; sem login. No app web, que ainda não lê só a área, tiles inteiros (até 4).",
            "icon": "relief",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30); com grade, só o da grade é aceito}",
        },
    ),
    (
        "Meio físico",
        "Relevo",
        {
            "id": "gem15",
            "label": "Elevação a 15 m (Google GEM-15)",
            "help": "Os modelos de elevação do Google a 15 m (GEM-15, experimental, de imagens estéreo de satélite até 2024, licença CC-BY 4.0): o terreno nu (DTM), a superfície com a vegetação e as construções (DSM) ou a altura acima do terreno (DSM menos DTM). Só a área, lida de cada célula de 1° que ela toca, posta na grade do projeto e recortada pelo contorno; numa grade mais grossa, lida da pirâmide do arquivo. Alturas no geoide EGM96; água e superfícies sem textura ficam sem dado, e o DTM é pior sob mata densa. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "raster_layer",
            "params": "{\"modelo\"?: \"dtm\" (padrão) | \"dsm\" | \"altura\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "modelo", "label": "Modelo", "kind": "choice", "required": True, "choices": MODELOS_GEM15, "default": MODELOS_GEM15[0], "help": "O terreno nu serve ao relevo, às curvas de nível e à hidrologia; a superfície inclui o dossel e os prédios; a altura acima do terreno é a diferença das duas (o dossel e as construções, até uns 50 m)."},
            ],
        },
    ),
    (
        "Meio físico",
        "Relevo",
        {
            "id": "anadem",
            "label": "Terreno da América do Sul a 30 m (ANADEM)",
            "help": "O ANADEM, o modelo digital do terreno da América do Sul a 30 m da ANA e do IPH/UFRGS: o Copernicus GLO-30 sem o viés da vegetação, removido por aprendizado de máquina calibrado para o continente (índices do Landsat 8 e do Sentinel-2, alturas do GEDI e do ICESat-2). Altitudes em metros, no SIRGAS 2000. Só a área, lida do arquivo da América do Sul no S3 público da OpenTopography, posta na grade do projeto e recortada pelo contorno; numa área grande, lida da pirâmide do arquivo. Bom para a hidrologia e o relevo sob a mata, onde o Copernicus mede o dossel. Livre e aberto, com a citação. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "relief",
            "params": "{\"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
        },
    ),
    (
        "Meio físico",
        "Relevo",
        {
            "id": "gedtm-relevo",
            "label": "Relevo e derivadas (GEDTM30)",
            "help": "As variáveis do relevo do GEDTM30 da OpenGeoHub (o terreno global a 30 m feito por aprendizado de máquina com os pontos de laser do ICESat-2 e do GEDI; licença CC BY 4.0), as covariáveis de relevo do mapeamento de solos: a elevação do terreno nu (da cópia da OpenTopography), a declividade, o índice topográfico de umidade, a diferença da elevação média em volta, a rugosidade, as curvaturas (mínima, máxima, de perfil, tangencial e anelar), o índice de forma, as aberturas positiva e negativa, o sombreamento, os geomorfons (dez formas do relevo, de pico a depressão) e o fator LS da equação de perda de solo. Algumas também calculadas sobre o terreno de 480 e 960 m (os geomorfons em todas as escalas, de 30 a 960 m): a escala maior mostra a encosta inteira, não os detalhes de 30 m. As aberturas, o índice de forma e a curvatura anelar só vêm nas escalas maiores: o RustGIS não lê por partes os outros arquivos da OpenGeoHub. Só a área, lida do arquivo global da variável, posta na grade do projeto e recortada pelo contorno; numa grade mais grossa, lida da pirâmide (menos os geomorfons). Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "relief",
            "params": "{\"variavel\"?: \"elevacao\" (padrão) | \"declividade\" | \"twi\" | \"dfme\" | \"rugosidade\" | \"curvatura-minima\" | \"curvatura-maxima\" | \"curvatura-perfil\" | \"curvatura-tangencial\" | \"curvatura-anelar\" | \"indice-forma\" | \"abertura-positiva\" | \"abertura-negativa\" | \"sombreamento\" | \"geomorfons\" | \"fator-ls\", \"escala\"?: 30 (padrão), 60, 120, 240, 480 ou 960 m (a que a variável não tem dá a mais próxima que ela tem, com aviso), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "variavel", "label": "Variável", "kind": "choice", "required": True, "choices": VARIAVEIS_GEDTM, "default": VARIAVEIS_GEDTM[0], "help": "A elevação do terreno nu ou uma variável derivada dela. Para mapear solos, as mais usadas são a declividade, o índice topográfico de umidade, a diferença da elevação média, as curvaturas e os geomorfons."},
                {"name": "escala", "label": "Escala do cálculo", "kind": "choice", "required": True, "choices": ESCALAS_GEDTM, "default": ESCALAS_GEDTM[0], "help": "A célula do terreno de que a variável foi calculada. Hoje o RustGIS lê: 30 m na elevação, na declividade, nas curvaturas de perfil e tangencial, no sombreamento e no fator LS; 30, 480 e 960 m no TWI, na diferença da elevação média, na rugosidade e nas curvaturas mínima e máxima; 240, 480 e 960 m na curvatura anelar; 480 e 960 m nas aberturas e no índice de forma; todas nos geomorfons. Outra escala dá a mais próxima, com aviso."},
            ],
        },
    ),
    (
        "Meio físico",
        "Solos",
        {
            "id": "olm-solo",
            "label": "Propriedades do solo a 30 m (OpenLandMap)",
            "help": "Uma propriedade do solo prevista a 30 m pelo OpenLandMap-soildb (OpenGeoHub; Hengl e outros, Earth System Science Data, 2026; licença CC BY 4.0), por aprendizado de máquina espaço-temporal sobre cerca de 400 mil amostras de solo e covariáveis de relevo, clima e vegetação: o carbono orgânico (g/kg), a densidade de carbono (kg/m³), o pH em água, a densidade do solo (g/cm³) e a argila, a areia e o silte (%), de 0 a 30, de 30 a 60 ou de 60 a 100 cm. O carbono e o pH vêm de 5 em 5 anos, de 2000–2005 a 2020–2022; os outros, de 2020–2022. Só a área, lida do arquivo global, posta na grade do projeto e recortada pelo contorno; numa área grande, lida da pirâmide do arquivo. Previsões de um modelo, não análises de laboratório. Precisa de um RustGIS depois da 0.5.0 (leitura da janela da área).",
            "icon": "stretch",
            "params": "{\"propriedade\"?: \"carbono\" (padrão) | \"densidade-carbono\" | \"ph\" | \"densidade\" | \"argila\" | \"areia\" | \"silte\", \"profundidade\"?: \"0-30\" (padrão) | \"30-60\" | \"60-100\", \"periodo\"?: \"2020-2022\" (padrão) | \"2015-2020\" | \"2010-2015\" | \"2005-2010\" | \"2000-2005\" (os anteriores a 2020 só no carbono e no pH), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "propriedade", "label": "Propriedade", "kind": "choice", "required": True, "choices": PROPRIEDADES_OLM, "default": PROPRIEDADES_OLM[0], "help": "A propriedade do solo, na unidade dela."},
                {"name": "profundidade", "label": "Profundidade", "kind": "choice", "required": True, "choices": PROFUNDIDADES_OLM, "default": PROFUNDIDADES_OLM[0], "help": "A camada do solo, em cm a partir da superfície."},
                {"name": "periodo", "label": "Período", "kind": "choice", "required": True, "choices": PERIODOS_OLM, "default": PERIODOS_OLM[0], "help": "O carbono e o pH vêm de 5 em 5 anos: compare dois períodos para ver a perda ou o ganho de carbono. A densidade do solo e a textura só têm 2020–2022."},
            ],
        },
    ),
    (
        "Meio físico",
        "Solos",
        {
            "id": "soilgrids-solo",
            "label": "Propriedades do solo a 250 m (SoilGrids)",
            "help": "Uma propriedade do solo do SoilGrids 2.0 (ISRIC; licença CC BY 4.0), prevista a 250 m sobre os perfis do WoSIS: a textura, o carbono, o pH, a CTC, o nitrogênio, a densidade, os fragmentos grossos e a água retida a 10, 33 e 1500 kPa, em seis camadas até 2 m, com a média, a mediana, os quantis de 5 e 95% ou a incerteza. Completa o OpenLandMap (30 m) com a CTC, o nitrogênio, a água, o fundo do perfil e a incerteza. Só a área, pedida ao serviço do ISRIC, posta na grade e recortada pelo contorno; numa área grande, mais grossa. Previsões de um modelo, não análises.",
            "icon": "stretch",
            "params": "{\"propriedade\"?: \"argila\" (padrão) | \"areia\" | \"silte\" | \"carbono\" | \"densidade-carbono\" | \"estoque-carbono\" (só 0-30 cm) | \"ph\" | \"ctc\" | \"nitrogenio\" | \"densidade\" | \"cascalho\" | \"agua-10kpa\" | \"agua-33kpa\" | \"agua-1500kpa\", \"profundidade\"?: \"0-5\" (padrão) | \"5-15\" | \"15-30\" | \"30-60\" | \"60-100\" | \"100-200\", \"estatistica\"?: \"media\" (padrão) | \"mediana\" | \"q05\" | \"q95\" | \"incerteza\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "propriedade", "label": "Propriedade", "kind": "choice", "required": True, "choices": PROPRIEDADES_SOILGRIDS, "default": PROPRIEDADES_SOILGRIDS[0], "help": "A propriedade do solo, na unidade dela. A água retida a 33 e a 1500 kPa dá a capacidade de campo e o ponto de murcha."},
                {"name": "profundidade", "label": "Profundidade", "kind": "choice", "required": True, "choices": PROFUNDIDADES_SOILGRIDS, "default": PROFUNDIDADES_SOILGRIDS[0], "help": "A camada do solo, em cm a partir da superfície. O estoque de carbono só vem de 0 a 30 cm."},
                {"name": "estatistica", "label": "Estatística", "kind": "choice", "required": True, "choices": ESTATISTICAS_SOILGRIDS, "default": ESTATISTICAS_SOILGRIDS[0], "help": "A média da previsão, ou a mediana e os quantis de 5 e 95% (o intervalo de 90%), ou a incerteza: a largura desse intervalo dividida pela mediana (acima de 1, a previsão vale pouco)."},
            ],
        },
    ),
    (
        "Meio físico",
        "Aptidão agrícola",
        {
            "id": "gaez-aptidao",
            "label": "Aptidão e rendimento atingível por cultura (GAEZ v5, FAO)",
            "help": "A aptidão da terra para uma cultura, do zoneamento agroecológico global da FAO e do IIASA: a classe (de muito alta a inapta), o índice de 0 a 100 ou o rendimento atingível (kg de matéria seca por ha), em toda a terra ou só na lavoura de hoje, com sequeiro ou irrigação e insumo alto ou baixo. Combina o clima, o solo e o relevo. A 30″ (cerca de 1 km) em 1981–2000 e 2001–2020; nos cenários futuros (média de 5 modelos CMIP6), a 5′ (cerca de 9 km). Um modelo global: para o zoneamento de risco, há o ZARC do MAPA." + FIM_GAEZ,
            "icon": "graduated",
            "params": "{\"cultura\"?: \"soja\" (padrão) | \"milho\" | \"cana\" | \"cafe\" | \"feijao\" | \"feijao-caupi\" | \"arroz-sequeiro\" | \"arroz-irrigado\" | \"mandioca\" | \"trigo\" | \"algodao\" | \"sorgo\" | \"amendoim\" | \"girassol\" | \"citros\" | \"banana\" | \"cacau\" | \"dende\" | \"macauba\" | \"seringueira\" | \"batata\" | \"tomate\" | \"braquiaria\" | \"pastagem\", \"medida\"?: \"classe\" (padrão) | \"indice\" | \"rendimento\" | \"rendimento-lavoura-atual\", \"manejo\"?: \"sequeiro-alto\" (padrão) | \"sequeiro-baixo\" | \"irrigado-alto\" | \"irrigado-baixo\", \"periodo\"?: \"2001-2020\" (padrão) | \"1981-2000\" | \"2021-2040\" | \"2041-2060\" | \"2061-2080\" | \"2081-2100\", \"cenario\"?: \"ssp370\" (padrão) | \"ssp126\" | \"ssp585\" (só no futuro), \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "cultura", "label": "Cultura", "kind": "choice", "required": True, "choices": CULTURAS_GAEZ, "default": CULTURAS_GAEZ[0], "help": "24 das 78 culturas do GAEZ v5: as que importam no Brasil."},
                {"name": "medida", "label": "O que mostrar", "kind": "choice", "required": True, "choices": MEDIDAS_GAEZ, "default": MEDIDAS_GAEZ[0], "help": "A classe vem com o nome de cada uma; o rendimento é em kg de matéria seca por ha."},
                {"name": "manejo", "label": "Manejo", "kind": "choice", "required": True, "choices": MANEJOS_GAEZ, "default": MANEJOS_GAEZ[0], "help": "Insumo alto: cultivares melhoradas, adubação, controle de pragas e máquinas. Insumo baixo: sem adubação, com trabalho manual. A FAO não tem o insumo baixo nos cenários futuros nem para a braquiária e a macaúba, e não tem cenários futuros para a pastagem: o plugin recusa esses pedidos."},
                {"name": "periodo", "label": "Período do clima", "kind": "choice", "required": True, "choices": PERIODOS_GAEZ, "default": PERIODOS_GAEZ[0], "help": "O passado a cerca de 1 km; o futuro só sai a cerca de 9 km."},
                {"name": "cenario", "label": "Cenário (no futuro)", "kind": "choice", "required": True, "choices": CENARIOS_GAEZ, "default": CENARIOS_GAEZ[0], "help": "O cenário de emissões dos períodos futuros; no passado, não conta."},
            ],
        },
    ),
    (
        "Meio físico",
        "Solos",
        {
            "id": "gaez-qualidade-solo",
            "label": "Qualidades do solo para a agricultura (GAEZ v5, FAO)",
            "help": "As qualidades do solo para a agricultura do GAEZ v5, a 30″ (cerca de 1 km), do HWSD v2: a que mais limita a terra (em classes), ou a nota de 0 (a pior) a 1 (sem limitação) de uma das sete: disponibilidade e retenção de nutrientes, enraizamento, oxigênio para as raízes, sais e sódio, calcário e gesso e trabalhabilidade, com insumo alto ou baixo. A unidade de mapa de solo de 1 km mistura solos: serve para regiões, não para a fazenda." + FIM_GAEZ,
            "icon": "classify",
            "params": "{\"qualidade\"?: \"limitante\" (padrão) | \"nutrientes\" | \"retencao\" | \"enraizamento\" | \"oxigenio\" | \"sais\" | \"cal-gesso\" | \"trabalhabilidade\", \"insumo\"?: \"alto\" (padrão) | \"baixo\", \"celula\"?: sem grade, o tamanho das células da grade que ela cria, em metros (padrão 30)}",
            "form": [
                {"name": "qualidade", "label": "Qualidade", "kind": "choice", "required": True, "choices": QUALIDADES_GAEZ, "default": QUALIDADES_GAEZ[0], "help": "A que mais limita vem em classes; as outras, com a nota de 0 a 1."},
                {"name": "insumo", "label": "Insumo", "kind": "choice", "required": True, "choices": INSUMOS_GAEZ, "default": INSUMOS_GAEZ[0], "help": "Com insumo alto, a adubação e a calagem tiram parte das limitações de nutrientes."},
            ],
        },
    ),
    (
        "Meio físico",
        "Solos",
        {
            "id": "solo-pontos",
            "label": "Pontos de solo: análises de laboratório (SoilData)",
            "help": "As camadas de solo descritas e analisadas nos levantamentos e pesquisas publicados no SoilData, o Repositório Brasileiro de Dados do Solo (UTFPR e MapBiomas), pelo Brazilian Soil Dataset 2024 (Samuel-Rosa e Horst; 47 mil camadas de 14 mil perfis com coordenada, de 1958 a 2024): a argila, a areia, o silte, o carbono orgânico, a CTC, o pH ou a densidade do solo da camada que contém a profundidade escolhida, ou a classe do solo (a ordem do SiBCS) de cada perfil. Medidas de laboratório, não previsões, mas espalhadas de modo desigual: muitas em Rondônia e no Rio Grande do Sul, poucas em outros lugares. Cada ponto tem a licença do conjunto de origem: 40% das camadas são CC BY-NC 4.0 (sem uso comercial). Na janela, o RustGIS baixa o arquivo do Brasil (19,8 MB, uns segundos) e o comando continua sozinho quando ele chega.",
            "icon": "point_layer",
            "params": "{\"atributo\"?: \"argila\" (padrão) | \"areia\" | \"silte\" | \"carbono\" | \"ctc\" | \"ph\" | \"densidade\" | \"classe\", \"profundidade\"?: 5, 10 (padrão), 30, 50 ou 100 cm (a camada que contém essa profundidade; a classe não usa)}",
            "form": [
                {"name": "atributo", "label": "Atributo", "kind": "choice", "required": True, "choices": ATRIBUTOS_SOLO, "default": ATRIBUTOS_SOLO[0], "help": "O que colore os pontos. A argila em classes de textura do SiBCS; o pH nas classes de reação da Embrapa; a classe do solo pela ordem do SiBCS, com os nomes antigos (Podzólico, Terra Roxa...) postos na ordem atual mais próxima."},
                {"name": "profundidade", "label": "Profundidade", "kind": "choice", "required": True, "choices": PROFUNDIDADES_SOLO, "default": PROFUNDIDADES_SOLO[1], "help": "A camada do perfil que contém essa profundidade, a partir da superfície. A classe do solo não usa."},
            ],
        },
    ),
    (
        "Meio físico",
        "Solos",
        {
            "id": "mapbiomas-solo-pontos",
            "label": "Pontos de treino do MapBiomas Solo",
            "help": "As amostras de solo com que o MapBiomas treinou os mapas da Coleção 3 (beta) do MapBiomas Solo, publicadas no SoilData: o estoque de carbono orgânico de 0 a 30 cm de cada coleta, em t/ha, com o ano (cerca de 11 mil pontos de 1985 a 2024; as amostras do Inventário Florestal Nacional com a correção por quantis do MapBiomas), ou a argila, a areia, o silte ou a fração grossa da camada que contém a profundidade escolhida (até 100 cm), com a licença do conjunto de origem. Ficam de fora as pseudoamostras de rocha e de areia do modelo. São os dados de treino, não os mapas. Na janela, o RustGIS baixa o arquivo do Brasil (2,2 MB no carbono, 10,4 MB na textura) e o comando continua sozinho quando ele chega.",
            "icon": "point_layer",
            "params": "{\"dado\"?: \"carbono\" (padrão: estoque de 0 a 30 cm) | \"argila\" | \"areia\" | \"silte\" | \"fracao-grossa\", \"profundidade\"?: 5, 10 (padrão), 30, 50 ou 90 cm (na textura: a camada que contém essa profundidade)}",
            "form": [
                {"name": "dado", "label": "Dado", "kind": "choice", "required": True, "choices": DADOS_MBSOLO, "default": DADOS_MBSOLO[0], "help": "O estoque de carbono de 0 a 30 cm de cada coleta (um ponto por coleta, com o ano), ou um dado da textura de uma camada."},
                {"name": "profundidade", "label": "Profundidade", "kind": "choice", "required": True, "choices": PROFUNDIDADES_MBSOLO, "default": PROFUNDIDADES_MBSOLO[1], "help": "Só na textura: a camada do perfil que contém essa profundidade, a partir da superfície."},
            ],
        },
    ),
    (
        "Meio físico",
        "Solos",
        {
            "id": "solo-hybras",
            "label": "Propriedades hídricas do solo (HYBRAS)",
            "help": "Os horizontes de solo do HYBRAS, a base hidrofísica dos solos do Brasil (Ottoni et al., 2018; SGB): 1.075 horizontes de 445 perfis, com a água retida a 33 e a 1.500 kPa, a água disponível, a condutividade saturada, a densidade, a porosidade e os parâmetros de van Genuchten. Fica o horizonte que contém a profundidade escolhida. Medidas de laboratório, poucas e desiguais: a maioria no RS, em SP e no RJ. Os pontos se empilham: muitos perfis de um estudo dividem a coordenada do estudo (campo lugar), e 262 horizontes estão no centro do município ou do estado (campo coord_origem). A licença não é declarada: use com a citação. Precisa de um RustGIS depois da 0.8.0, que lê a planilha dentro do zip do RIGEO.",
            "icon": "point_layer",
            "params": "{\"propriedade\"?: \"agua-disponivel\" (padrão) | \"capacidade-de-campo\" | \"ponto-de-murcha\" | \"ksat\" | \"densidade\" | \"porosidade\", \"profundidade\"?: 5, 10 (padrão), 30, 50 ou 100 cm (o horizonte que contém essa profundidade)}",
            "form": [
                {"name": "propriedade", "label": "Propriedade", "kind": "choice", "required": True, "choices": PROPRIEDADES_HYBRAS, "default": PROPRIEDADES_HYBRAS[0], "help": "O que colore os pontos. Todas as propriedades e os parâmetros de van Genuchten ficam nos campos de cada ponto."},
                {"name": "profundidade", "label": "Profundidade", "kind": "choice", "required": True, "choices": PROFUNDIDADES_SOLO, "default": PROFUNDIDADES_SOLO[1], "help": "O horizonte do perfil que contém essa profundidade, a partir da superfície."},
            ],
        },
    ),
    (
        "Meio físico",
        "Geologia e recursos minerais",
        {
            "id": "geologia-sgb",
            "label": "Geologia do SGB",
            "help": "As unidades geológicas (litoestratigráficas) do Serviço Geológico do Brasil na área, nas cores oficiais do SGB, com a sigla, o nome, a hierarquia, os litotipos, a legenda e a idade: o mapa 1:1.000.000 do Brasil, o mapa geológico do estado ou as cartas 1:250.000, 1:100.000, 1:50.000 e 1:25.000, que só existem onde houve mapeamento. Quando a escala escolhida não tem mapa na área, o aviso diz as que têm. A legenda mostra só as unidades da área.",
            "icon": "unique",
            "params": "{\"escala\"?: \"1m\" (padrão: 1:1.000.000) | \"estado\" | \"250k\" | \"100k\" | \"50k\" | \"25k\"}",
            "form": [
                {"name": "escala", "label": "Escala", "kind": "choice", "required": True, "choices": ESCALAS_SGB, "default": ESCALAS_SGB[0], "help": "A escala do mapeamento: a 1:1.000.000 cobre o Brasil; as outras, só onde houve mapeamento (o aviso diz as que têm mapa na área)."},
            ],
        },
    ),
    (
        "Meio físico",
        "Geofísica",
        {
            "id": "sgb-aerolevantamentos",
            "label": "Levantamentos aerogeofísicos (SGB)",
            "help": "As áreas dos levantamentos aerogeofísicos do Brasil cadastrados pelo SGB (magnetometria, gamaespectrometria, gravimetria, eletromagnetometria) que cruzam a área, com o ano, a altura de voo, o espaçamento das linhas e onde obter os dados (o link da página do levantamento na GeoSGB, onde o download pede login, ou a instrução de pedir à CBPM, à CNEN, à ANP ou à CODE). O SGB não aceita o recorte no pedido: o RustGIS baixa os 395 do Brasil (3 MB) e o comando continua sozinho quando chegam.",
            "icon": "unique",
            "params": "{}",
        },
    ),
    (
        "Meio físico",
        "Geofísica",
        {
            "id": "sgb-gama-magneto",
            "label": "Mapas de gama e magnetometria do Brasil (SGB)",
            "help": "Os mapas do Brasil 1:1.000.000 do SGB, só para ver, por cima do mapa: o ternário de gamaespectrometria (vermelho, potássio; verde, tório; azul, urânio) ou a amplitude do sinal analítico magnético. Não trazem os valores nem são recortados pela área: os valores estão nos grids de cada levantamento, na GeoSGB, com login.",
            "icon": "rgb",
            "params": "{\"mapa\"?: \"ternario\" (padrão) | \"magnetico\"}",
            "form": [
                {"name": "mapa", "label": "Mapa", "kind": "choice", "required": True, "choices": MAPAS_SGB, "default": MAPAS_SGB[0], "help": "O ternário de gamaespectrometria (K, eTh, eU) ou a amplitude do sinal analítico magnético."},
            ],
        },
    ),
    (
        "Território",
        "Cartografia",
        {
            "id": "cartas-exercito",
            "label": "Cartas do Exército (BDGEx)",
            "help": "As cartas do Sistema Cartográfico Nacional, da Diretoria de Serviço Geográfico do Exército, pelo BDGEx, só para ver, por cima do mapa: a carta topográfica, as curvas de nível, a carta-imagem ou o mosaico RapidEye de 2013 (5 m). Na escala automática, a carta mostra em cada lugar a mais detalhada que houver (de 1:25.000 a 1:250.000); os outros produtos vêm na escala que cabe no tamanho da área. As escalas maiores que 1:250.000 só cobrem parte do país: se vier vazio, escolha outra. Não é recortado pela área nem traz os valores; os arquivos das cartas ficam no BDGEx, com cadastro.",
            "icon": "map",
            "params": "{\"produto\"?: \"carta\" (padrão) | \"curvas\" | \"carta-imagem\" | \"rapideye\", \"escala\"?: \"auto\" (padrão) | \"25\" | \"50\" | \"100\" | \"250\"}",
            "form": [
                {"name": "produto", "label": "Produto", "kind": "choice", "required": True, "choices": PRODUTOS_BDGEX, "default": PRODUTOS_BDGEX[0], "help": "A carta topográfica, as curvas de nível, a carta-imagem ou a imagem RapidEye de 2013."},
                {"name": "escala", "label": "Escala", "kind": "choice", "required": True, "choices": ESCALAS_BDGEX, "default": ESCALAS_BDGEX[0], "help": "Na automática, a carta mostra a mais detalhada que houver em cada lugar, e os outros produtos vêm na escala que cabe na área. O RapidEye não tem escala."},
            ],
        },
    ),
    (
        "Território",
        "Cartografia",
        {
            "id": "servidores-inde",
            "label": "Servidores de mapas da INDE",
            "help": f"Salva os servidores de mapas (WMS) da Infraestrutura Nacional de Dados Espaciais nas fontes de dados do RustGIS (painel Data Sources, em Saved): os de {len(SERVIDORES_INDE) - 1} órgãos federais, estaduais e municipais e universidades, do IBGE, do ICMBio, da Embrapa, da ANA, do SGB, da FUNAI, da Marinha e outros. Abra um servidor no painel para ver as camadas dele e adicioná-las ao mapa. Não traz camada por si; as camadas vêm como imagens, só para ver, e alguns servidores demoram para responder.",
            "icon": "map",
            "params": "{\"orgao\"?: a sigla do órgão (IBGE, ICMBio, Embrapa...) ou vazio para todos}",
            "form": [
                {"name": "orgao", "label": "Servidor", "kind": "choice", "required": True, "choices": SERVIDORES_INDE, "default": SERVIDORES_INDE[0], "help": "Todos os servidores da INDE, ou só o de um órgão."},
            ],
        },
    ),
    (
        "Meio físico",
        "Riscos geológicos",
        {
            "id": "sgb-sismos",
            "label": "Sismos (SGB, 1720 a 2013)",
            "help": "Os sismos do catálogo do SGB na área, de 1720 a 2013: a data, a magnitude, a profundidade, a intensidade e a localidade, coloridos pela magnitude, sem os de fora do Brasil sentidos aqui (a categoria E do catálogo, que os põe na cidade onde foram sentidos com a magnitude da origem). O SGB não aceita o recorte no pedido e corta as respostas em 1.000: o RustGIS baixa o catálogo do Brasil em partes, e o comando continua sozinho quando elas chegam. O boletim atual é o da Rede Sismográfica Brasileira (USP).",
            "icon": "graduated",
            "params": "{}",
        },
    ),
]

# Os temas do MapBiomas pela API da plataforma (src/mapbiomas.rs): um comando por tema, com o
# subtema escolhido na janela, o ano quando há série, o início do período nos subtemas de período e
# os filtros (a profundidade do solo, o mês, a estação...). A tabela dos subtemas (mapbiomas.json) é
# feita pelo scripts/mapbiomas_tabela.py. (tópico, subtópico, id, rótulo, o que é)
TEMAS_MAPBIOMAS = [
    ("Meio físico", "Solos", "mapbiomas-solo", "Solo (MapBiomas)", "Os mapas do MapBiomas Solo (Coleção 3, beta), feitos com as amostras do SoilData e imagens de satélite: o estoque de carbono orgânico de 0 a 30 cm, ano a ano; a argila, a areia e o silte, de 10 em 10 cm até 1 m; as classes, os grupos e os subgrupos texturais; e a profundidade em que os fragmentos grossos passam de 50% ou 90% do volume (pedregosidade). A profundidade vale para a granulometria (0 a 10 cm até 90 a 100 cm) e para as texturas (0 a 10, 0 a 20, 0 a 30, 20 a 40, 30 a 60 e 60 a 100 cm)."),
    ("Vegetação e meio ambiente", "Queimadas", "mapbiomas-fogo", "Fogo (MapBiomas)", "As cicatrizes de fogo do MapBiomas Fogo, mapeadas em imagens Landsat: a área queimada no ano, o mês da queimada, o tamanho da cicatriz, a severidade (beta) e os anos desde o fogo anterior; e, num período, a área queimada acumulada, a frequência, o ano do último fogo e o intervalo médio de retorno."),
    ("Vegetação e meio ambiente", "Desmatamento", "mapbiomas-perda", "Perda de vegetação nativa (MapBiomas)", "A supressão da vegetação nativa mapeada pelo MapBiomas a partir da série de uso e cobertura: a perda no ano (primária ou secundária), a perda de vegetação primária por tipo de vegetação e, num período, a perda acumulada de vegetação primária e o ano da última perda."),
    ("Vegetação e meio ambiente", "Vegetação", "mapbiomas-secundaria", "Vegetação secundária (MapBiomas)", "A vegetação que voltou onde houve uso antrópico, pelo MapBiomas: a vegetação secundária consolidada, a recuperação no ano, a recuperação por tipo de vegetação e, num período, a idade da vegetação secundária."),
    ("Sociedade e economia", "Agricultura", "mapbiomas-pastagem", "Pastagem (MapBiomas)", "As pastagens do MapBiomas: o vigor (baixo, médio e alto), a idade, a biomassa e, num período, as transições do vigor."),
    ("Sociedade e economia", "Agricultura", "mapbiomas-agricultura", "Agricultura (MapBiomas)", "A agricultura do MapBiomas: as lavouras do uso agrícola (soja, cana, arroz, algodão, café, citros...), a segunda safra (milho, algodão e outras), os ciclos de cultivo no ano e a média de ciclos por ano (a 10 m, com o Sentinel-2). Os sistemas de irrigação têm o comando deles."),
    ("Água", "Recursos hídricos", "mapbiomas-agua", "Água (MapBiomas)", "A superfície de água do MapBiomas Água, mapeada em imagens Landsat: a água no ano, os tipos de corpos d'água (naturais, hidrelétricas, reservatórios, aquicultura), os meses com água, a tendência e, num período, a frequência, o tempo de permanência e os anos desde a última ocorrência."),
    ("Vegetação e meio ambiente", "Desmatamento", "mapbiomas-degradacao", "Degradação (MapBiomas)", "Os vetores de degradação da vegetação nativa do MapBiomas: o tamanho, a morfologia e o isolamento dos fragmentos, a área de borda, a frequência do distúrbio de dossel, a frequência do fogo e o tempo desde o último, o corte seletivo e a idade da vegetação secundária."),
    ("Território", "Edificações", "mapbiomas-urbano", "Urbano (MapBiomas)", "As áreas urbanizadas do MapBiomas: a área urbanizada no ano, a vegetação urbana, os períodos de urbanização, a declividade e a altura sobre a drenagem mais próxima na área urbana, a ilha de calor (intensidade e classes, no verão ou no inverno, beta) e a luz noturna (beta)."),
    ("Tempo e clima", "Desastres", "mapbiomas-risco", "Risco climático (MapBiomas)", "O risco climático do MapBiomas: as áreas urbanizadas suscetíveis a deslizamentos e a inundação, alagamento ou enxurrada (médio, alto e muito alto) e o Índice de Segurança Hídrica."),
    ("Tempo e clima", "Atmosfera", "mapbiomas-atmosfera", "Atmosfera (MapBiomas)", "O clima do MapBiomas Atmosfera, em células de cerca de 11 km: a precipitação, os dias sem chuva e com chuva persistente, as temperaturas do ar (mínima, média e máxima), os dias de onda de calor, as anomalias, as taxas de variação da temperatura por década e o material particulado (MP10 e MP2,5), no ano ou num mês."),
    ("Vegetação e meio ambiente", "Vegetação", "mapbiomas-costeira", "Zona costeira (MapBiomas)", "A zona costeira do MapBiomas: as classes naturais costeiras (mangue, apicum, marisma, restinga, praia e duna...) e os recifes costeiros."),
    ("Vegetação e meio ambiente", "Vegetação", "mapbiomas-fitofisionomia", "Fitofisionomia (MapBiomas)", "O módulo de fitofisionomia do MapBiomas: o uso e a cobertura dentro de cada fitofisionomia do mapa de vegetação do IBGE e a fitofisionomia da vegetação nativa de cada classe."),
    ("Vegetação e meio ambiente", "Uso e cobertura", "mapbiomas-cobertura-10m", "Uso e cobertura 10 m (MapBiomas)", "O uso e a cobertura da terra do MapBiomas a 10 m (Coleção 4 beta, 2017 em diante), feito com o Sentinel-2 e o Satellite Embedding (AlphaEarth Foundations, Google): mostra o que a de 30 m não vê, como as matas ciliares nas APPs dos rios."),
]
FIM_MAPBIOMAS = " Um mapa para ver, do Brasil inteiro, com as cores da legenda oficial, pela API da plataforma MapBiomas; não é recortado pela área e vale por algumas horas (um novo clique pede outro). Sem login; funciona no desktop e no app web."


def tabela_mapbiomas() -> list[dict]:
    """Os subtemas do MapBiomas (mapbiomas.json)."""
    return json.loads((ROOT / "mapbiomas.json").read_text(encoding="utf-8"))


def periodo_do_subtema(s: dict) -> str:
    """Os anos de um subtema, para a janela ("1985 a 2024", "mapa único")."""
    if not s["anos"]:
        return "mapa único"
    a, b = s["anos"]
    return f"período de {a} a {b}" if s["tipo"] == "intervalo" else f"{a} a {b}"


def comando_mapbiomas(cid: str, rotulo: str, o_que_e: str) -> dict:
    """O comando de um tema do MapBiomas, com a janela feita da tabela."""
    subs = [s for s in tabela_mapbiomas() if s["comando"] == cid]
    if not subs:
        sys.exit(f"mapbiomas.json: {cid} não tem subtemas")
    lista = "; ".join(f"{s['nome']} ({periodo_do_subtema(s)})" for s in subs)
    form = [{"name": "subtema", "label": "Subtema", "kind": "choice", "required": True, "choices": [s["nome"] for s in subs], "default": subs[0]["nome"], "help": f"O mapa: {lista}."}]
    params = ["\"subtema\"?: " + " | ".join(f"\"{s['id']}\"" + (" (padrão)" if i == 0 else "") for i, s in enumerate(subs))]
    datados = [s for s in subs if s["anos"]]
    if datados:
        anos = [y for s in datados for y in s["anos"]]
        form.append({"name": "ano", "label": "Ano (vazio: o último)", "kind": "number", "help": f"O ano do mapa, ou o fim do período, de {min(anos)} a {max(anos)} conforme o subtema (a lista acima diz os de cada um). Vazio: o ano do painel, se o subtema o tem; senão, o último ano completo dele."})
        params.append(f"\"ano\"?: de {min(anos)} a {max(anos)}, conforme o subtema (padrão: o último dele)")
    if any(s["tipo"] == "intervalo" for s in subs):
        form.append({"name": "desde", "label": "Desde (períodos; vazio: o primeiro ano)", "kind": "number", "help": "O início do período, nos subtemas de período (a frequência, o acumulado, o último ano...). Vazio: o primeiro ano da série."})
        params.append("\"desde\"?: o início do período, nos subtemas de período (padrão: o primeiro ano)")
    filtros: dict[str, dict] = {}
    for s in subs:
        f = s["filtro"]
        if not f:
            continue
        g = filtros.setdefault(f["param"], {"rotulo": f["rotulo"], "opcoes": [], "padrao": next(r for v, r in f["opcoes"] if v == f["padrao"]), "de": []})
        g["de"].append(s["nome"])
        for v, r in f["opcoes"]:
            if (v, r) not in g["opcoes"]:
                g["opcoes"].append((v, r))
    for param, g in filtros.items():
        rotulos = [r for _, r in g["opcoes"]]
        form.append({"name": param, "label": g["rotulo"], "kind": "choice", "required": True, "choices": rotulos, "default": g["padrao"], "help": f"Vale para {', '.join(g['de'])}; nos outros subtemas, não conta."})
        params.append(f"\"{param}\"?: " + " | ".join(f"\"{v}\"" for v, _ in g["opcoes"]) + f" (padrão \"{next(v for v, r in g['opcoes'] if r == g['padrao'])}\")")
    return {"id": cid, "label": rotulo, "help": o_que_e + FIM_MAPBIOMAS, "icon": "web_map", "params": "{" + ", ".join(params) + "}", "form": form}


EM_MENUS += [(topico, menu, comando_mapbiomas(cid, rotulo, texto)) for topico, menu, cid, rotulo, texto in TEMAS_MAPBIOMAS]
# Os comandos das abas Sobre, só nos botões do fim do painel (fora da aba do RustGIS).
# Comandos só para scripts e a linha de comando, fora da aba.
SO_SCRIPTS = [
    {
        "id": "indicadores",
        "label": "Indicadores por município",
        "help": "Os indicadores das fontes escolhidas na camada Indicadores por município.",
        "icon": "field",
        "params": "{\"fontes\"?: lista entre censo, agro, agroeco, pix, credito, tse, caged e saude (padrão: todas)}",
    },
]

# Os temas do fontes.csv que não viram um comando cada: chegam só pelo comando que os agrupa, com a
# escolha na janela dele (o RustGIS recusa um plugin com mais de 256 comandos). O tema fica no
# catálogo (o serviço, a camada, a fonte e a licença), e a ficha é a do comando. Tema -> comando.
TEMAS_AGRUPADOS = {
    "prodes-amazonia": "prodes",
    "prodes-cerrado": "prodes",
    "prodes-caatinga": "prodes",
    "prodes-mata-atlantica": "prodes",
    "prodes-pantanal": "prodes",
    "prodes-pampa": "prodes",
    "inpe-focos-48h": "inpe-focos",
    "inpe-focos-7d": "inpe-focos",
    "inpe-focos-mes": "inpe-focos",
    "aneel-uhe": "aneel-usinas",
    "aneel-pch": "aneel-usinas",
    "aneel-cgh": "aneel-usinas",
    "aneel-eol": "aneel-usinas",
    "aneel-ufv": "aneel-usinas",
    "aneel-ute": "aneel-usinas",
    "deter-amazonia": "deter",
    "deter-cerrado": "deter",
    "anp-gasodutos": "anp-dutos",
    "anp-oleodutos": "anp-dutos",
    "mg-ucs-estaduais": "mg-ucs",
    "mg-ucs-municipais": "mg-ucs",
    "sgb-suscet-enxurrada": "sgb-suscet-bacias",
    "sgb-suscet-corrida": "sgb-suscet-bacias",
    "icesat2-dossel": "icesat2",
    "icesat2-terreno": "icesat2",
}
# O RustGIS (crates/plugins/src/manifest.rs, MAX_COMMANDS) recusa um plugin com mais comandos.
MAX_COMANDOS = 256


def de_comando(linhas: list[dict]) -> list[dict]:
    """Os temas do fontes.csv que viram um comando (os de TEMAS_AGRUPADOS, não)."""
    return [l for l in linhas if l["id"] not in TEMAS_AGRUPADOS]


def ler() -> list[dict]:
    with open(ROOT / "fontes.csv", encoding="utf-8", newline="") as f:
        linhas = list(csv.DictReader(f))
    ids = set()
    for n, l in enumerate(linhas, start=2):
        onde = f"fontes.csv, linha {n}"
        if l["id"] in ids or any(l["id"] == c["id"] for c in AREA + DO_PAINEL + SO_SCRIPTS + AMOSTRAGEM + [c for _, c in FIM] + [c for _, _, c in EM_MENUS]):
            sys.exit(f"{onde}: o id '{l['id']}' se repete")
        ids.add(l["id"])
        for campo, valores in (
            ("recorta", ("sim", "nao")),
            ("web", ("sim", "nao", "so-web", "copia")),
            ("tipo", ("wfs", "arcgis", "csv")),
            ("geometria", tuple(ICONES)),
        ):
            if l[campo] not in valores:
                sys.exit(f"{onde}: {campo} é {' ou '.join(valores)}, não '{l[campo]}'")
        if not l["servico"].startswith("https://"):
            sys.exit(f"{onde}: o serviço precisa de https://")
        if l["tipo"] == "arcgis" and not l["camada"].isdigit():
            sys.exit(f"{onde}: a camada de um ArcGIS é o número dela no serviço")
        for campo in ("grupo", "rotulo", "nome", "camada", "fonte", "licenca"):
            if not l[campo].strip():
                sys.exit(f"{onde}: {campo} está vazio")
        if l["pagina"] and not (l["pagina"].isdigit() and int(l["pagina"]) > 0):
            sys.exit(f"{onde}: pagina é o número de feições por pedido, ou vazio")
        # Um WFS (GeoServer) pagina na ordem da chave primária quando não há sortBy.
        if l["pagina"] and not l["ordem"] and l["tipo"] != "wfs":
            sys.exit(f"{onde}: as páginas de um ArcGIS pedem a ordem (o atributo que as ordena)")
        if l["tipo"] == "wfs" and (l["filtro"] or l["campos"]) and not l["geom"]:
            sys.exit(f"{onde}: o filtro e os campos de um WFS pedem geom, o atributo da geometria")
        if "{uf}" in l["camada"] and l["tipo"] != "wfs":
            sys.exit(f"{onde}: só a camada de um WFS leva {{uf}}")
        if any(c.strip() != c or not c for c in l["campos"].split(",")) and l["campos"]:
            sys.exit(f"{onde}: campos são nomes separados por vírgula, sem espaços")
    fora = set(TEMAS_AGRUPADOS) - ids
    if fora:
        sys.exit(f"TEMAS_AGRUPADOS nomeia temas que não estão no fontes.csv: {', '.join(sorted(fora))}")
    sem_comando = set(TEMAS_AGRUPADOS.values()) - {c["id"] for _, _, c in EM_MENUS}
    if sem_comando:
        sys.exit(f"TEMAS_AGRUPADOS nomeia comandos que não estão no EM_MENUS: {', '.join(sorted(sem_comando))}")
    return linhas



def ler_reservas(linhas: list[dict]) -> list[dict]:
    """As fontes reserva (fontes_reserva.csv), com o que cada uma herda da camada, na ordem do arquivo."""
    por_id = {l["id"]: l for l in linhas}
    with open(ROOT / "fontes_reserva.csv", encoding="utf-8", newline="") as f:
        reservas = list(csv.DictReader(f))
    vezes: dict[str, int] = {}
    enderecos = {(l["id"], l["servico"], l["camada"]) for l in linhas}
    for n, r in enumerate(reservas, start=2):
        onde = f"fontes_reserva.csv, linha {n}"
        l = por_id.get(r["id"])
        if not l:
            sys.exit(f"{onde}: '{r['id']}' não está no fontes.csv")
        vezes[r["id"]] = vezes.get(r["id"], 0) + 1
        if r["vez"] != str(vezes[r["id"]]):
            sys.exit(f"{onde}: a vez de {r['id']} é {vezes[r['id']]}, não '{r['vez']}' (1, 2…, na ordem do arquivo)")
        for campo, valores in (("tipo", ("wfs", "arcgis")), ("equivalencia", ("igual", "versao")), ("web", ("sim", "nao"))):
            if r[campo] not in valores:
                sys.exit(f"{onde}: {campo} é {' ou '.join(valores)}, não '{r[campo]}'")
        if not r["servico"].startswith("https://"):
            sys.exit(f"{onde}: o serviço precisa de https://")
        if (r["id"], r["servico"], r["camada"]) in enderecos:
            sys.exit(f"{onde}: o endereço é o da própria camada, ou o de outra reserva dela")
        enderecos.add((r["id"], r["servico"], r["camada"]))
        if r["tipo"] == "arcgis" and not r["camada"].isdigit():
            sys.exit(f"{onde}: a camada de um ArcGIS é o número dela no serviço")
        for campo in ("camada", "aviso", "feicoes"):
            if not r[campo].strip():
                sys.exit(f"{onde}: {campo} está vazio")
        try:
            datetime.date.fromisoformat(r["conferido_em"])
        except ValueError:
            sys.exit(f"{onde}: conferido_em é uma data AAAA-MM-DD, não '{r['conferido_em']}'")
        for campo in ("pagina", "maximo"):
            if r[campo] and not (r[campo].isdigit() and int(r[campo]) > 0):
                sys.exit(f"{onde}: {campo} é um número de feições, ou vazio")
        if r["pagina"] and r["maximo"]:
            sys.exit(f"{onde}: maximo é de uma reserva que não pagina")
        # Outra edição do dado se distingue no mapa e na citação; o mesmo dado, não.
        nova = r["equivalencia"] == "versao"
        for campo in ("versao", "fonte", "licenca"):
            if bool(r[campo].strip()) != nova:
                sys.exit(f"{onde}: {campo} é só, e sempre, de uma reserva 'versao'")
        # As partes têm o nome da camada: as de duas fontes com o mesmo nome se misturariam.
        if not nova and r["pagina"] and l["pagina"]:
            sys.exit(f"{onde}: uma reserva 'igual' não pagina quando a camada pagina")
        for campo in ("filtro", "campos", "geom", "ordem", "fonte", "licenca"):
            r[campo] = r[campo] or l[campo]
        if r["pagina"] and not r["ordem"] and r["tipo"] != "wfs":
            sys.exit(f"{onde}: as páginas de um ArcGIS pedem a ordem (o atributo que as ordena)")
        if r["tipo"] == "wfs" and (r["filtro"] or r["campos"]) and not r["geom"]:
            sys.exit(f"{onde}: o filtro e os campos de um WFS pedem geom, o atributo da geometria")
        # Só o pedido do plugin conta as feições antes, e o maximo vale por essa conta.
        if r["maximo"] and not (r["filtro"] or r["campos"]):
            sys.exit(f"{onde}: maximo pede campos (ou filtro)")
        if r["contar"] and (r["tipo"] != "arcgis" or not (r["filtro"] or r["campos"])):
            sys.exit(f"{onde}: contar é de um ArcGIS com campos (ou filtro)")
        r["trocas"] = [tuple(p.split("=")) for p in r["renomear"].split(";") if p]
        for p in r["trocas"]:
            if len(p) != 2 or not all(p) or p[0] not in r["campos"].split(","):
                sys.exit(f"{onde}: renomear é CAMPO=NOVO, com um CAMPO que está em campos")
        r.update({k: l[k] for k in ("grupo", "geometria", "recorta")}, nome=l["nome"] + (f" ({r['versao']})" if nova else ""))
    com_web = {r["id"] for r in reservas if r["web"] == "sim"}
    for l in linhas:
        if l["web"] == "copia" and l["id"] not in com_web:
            sys.exit(f"fontes.csv: {l['id']} tem web=copia, sem uma reserva com web=sim no fontes_reserva.csv")
        if l["web"] == "nao" and l["id"] in com_web:
            sys.exit(f"fontes.csv: {l['id']} tem uma reserva com web=sim: a web dele é copia")
    return reservas


def servidor(endereco: str) -> str:
    return endereco.split("/")[2]


def texto_das_reservas(l: dict, reservas: list[dict]) -> str:
    """O que a ficha diz das fontes reserva da camada `l` (vazio: não tem)."""
    dela = [r for r in reservas if r["id"] == l["id"]]
    if not dela:
        return ""
    return f"se {servidor(l['servico'])} não atende, " + "; depois, ".join(f"{servidor(r['servico'])}: {r['aviso']}" for r in dela)


# As colunas do fichas.csv; as quatro últimas só nas camadas que não estão no fontes.csv.
COLUNAS_FICHA = ["id", "o_que_e", "periodo", "resolucao", "unidades", "legenda", "cuidados", "classes", "exemplo", "orgao", "citacao", "licenca", "web"]
DO_FONTES = ["orgao", "citacao", "licenca", "web"]
# As áreas dos mapas exemplo com nome: o município de Viçosa e a mesorregião Zona da Mata (MG),
# para os produtos grossos e os temas que Viçosa não tem; Minas Gerais e o Brasil para os limites
# maiores que elas (uma camada que cobre a área toda não mostra nada).
AREAS_EXEMPLO = {
    "vicosa": ("mun:3171303", "Viçosa (MG)"),
    "zona-da-mata": ("meso:3112", "Zona da Mata (MG)"),
    "minas-gerais": ("uf:MG", "Minas Gerais"),
    "ceara": ("uf:CE", "Ceará"),
    "nordeste": ("reg:2", "Região Nordeste"),
    "barreiras": ("micro:29001", "microrregião de Barreiras (BA)"),
    "sul": ("reg:4", "Região Sul"),
    # retângulos, que não são nós do painel (só nas folhas feitas à parte)
    "mantiqueira": ("", "Serra da Mantiqueira (MG, RJ e SP)"),
    "pocos-de-caldas": ("", "maciço de Poços de Caldas (MG e SP)"),
    "vale-do-aco": ("", "Vale do Aço (MG)"),
    "brasil": ("br", "Brasil"),
    "distrito-federal": ("uf:DF", "Distrito Federal"),
    "parana": ("uf:PR", "Paraná"),
    "rondonia": ("uf:RO", "Rondônia"),
    "sergipe": ("uf:SE", "Sergipe"),
    "quadrilatero-ferrifero": ("", "Quadrilátero Ferrífero (MG)"),
}
# Os mapas exemplo com a folha feita à parte no RustGIS (o dado é o do plugin; a folha não é a do botão
# Layout, e o scripts/mapas_exemplo.py não os refaz).
FOLHAS_PROPRIAS = {
    "luzes-noturnas",
    "nisar-cor",
    "elevacao",
    "ana-pivos",
    "mapbiomas-cobertura",
    "vento-50m",
    "metano-tropomi",
    "grace-seca",
    "bam-previsao",
    "gem15",
    "gedtm-relevo",
    "mg-solos",
    "olm-solo",
    "forty-tipologia",
    "worldcover",
    "chm-altura",
    "ctrees-biomassa",
    "drenagem",
    "ana-balanco",
    "censo-setores",
    "gba-edificacoes",
    "osm-vias",
    "enderecos",
    "prodes",
    "luzes-mudanca",
    "geologia-sgb",
    "sgb-suscet-movimento",
    "sgb-aerolevantamentos",
    "sgb-sismos",
    "sgb-gama-magneto",
    "sgb-suscet-inundacao",
    "sgb-risco",
    "sgb-gravimetria",
    "sgb-recursos-minerais",
    "sgb-geodiversidade",
    "sgb-siagas",
    "sgb-magnetotelurico",
    "sgb-hiperespectral",
    "sgb-cartas-anomalia",
    "solo-pontos",
    "mapbiomas-solo-pontos",
    "solo-hybras",
    "sgb-afloramentos",
    "sgb-geocronologia",
    "sgb-petrografia",
    "sgb-fosseis",
    "sgb-bacias",
}
# Os comandos que não trazem camada de dados: sem ficha.
SEM_FICHA = {"area-selecao", "area-desenho", "area-municipio", "grade", "painel", "escolher-area", "layout", "fontes", "atualizacao", "sobre", "indicadores", "amostra-aleatoria", "amostra-estratificada", "amostra-sistematica"}
# Os comandos sem mapa exemplo por outro motivo, e o motivo.
SEM_MAPA = {"servidores-inde": "o comando não traz camada; ele salva os servidores no painel Data Sources do RustGIS"}
# Onde ficam as fichas no repositório.
PAGINAS = "docs/camadas"
# O texto da ficha no painel antes de a primeira camada chegar.
FICHA_VAZIA = "O que é a última camada que chegou ao mapa: a fonte, o período, a resolução, as unidades, a legenda, a licença, a citação e os cuidados de uso. Traga uma camada para ver a ficha dela aqui; a tabela do botão Fontes tem as fichas de todas as camadas do mapa."


def endereco_da_ficha(cid: str) -> str:
    return f"{REPOSITORIO}/blob/main/{PAGINAS}/{cid}.md"


def municipios_do_plugin() -> dict[str, str]:
    with open(ROOT / "municipios.csv", encoding="utf-8", newline="") as f:
        return {l["codigo"]: f"{l['nome']} ({l['uf']})" for l in csv.DictReader(f)}


def como_foi_feito(cid: str) -> str:
    """Como o mapa exemplo da camada foi feito, para a legenda dele."""
    return "com o dado do plugin e a folha feita à parte no RustGIS" if cid in FOLHAS_PROPRIAS else "feito com o plugin"


def area_do_exemplo(ex: str) -> tuple[str, str] | None:
    """O nó da árvore do painel e o nome da área do mapa exemplo (None: sem mapa)."""
    if not ex:
        return None
    if ex in AREAS_EXEMPLO:
        return AREAS_EXEMPLO[ex]
    return ex, municipios_do_plugin()[ex.removeprefix("mun:")]


def ler_fichas(linhas: list[dict], reservas: list[dict], ids: list[str]) -> dict[str, dict]:
    """As fichas por id, conferidas: uma para cada comando de dados, nem mais nem menos."""
    with open(ROOT / "fichas.csv", encoding="utf-8", newline="") as f:
        leitor = csv.DictReader(f)
        if leitor.fieldnames != COLUNAS_FICHA:
            sys.exit(f"fichas.csv: as colunas são {', '.join(COLUNAS_FICHA)}")
        fichas = list(leitor)
    vetoriais = {l["id"]: l for l in linhas}
    mun = municipios_do_plugin()
    por_id: dict[str, dict] = {}
    for n, fi in enumerate(fichas, start=2):
        onde = f"fichas.csv, linha {n}"
        if None in fi or None in fi.values():
            sys.exit(f"{onde}: a linha não tem {len(COLUNAS_FICHA)} colunas (um texto com vírgula precisa de aspas)")
        if fi["id"] in por_id:
            sys.exit(f"{onde}: o id '{fi['id']}' se repete")
        if fi["id"] not in ids or fi["id"] in SEM_FICHA:
            sys.exit(f"{onde}: '{fi['id']}' não é um comando que traz dados")
        for campo in ("o_que_e", "periodo", "resolucao", "unidades", "legenda", "cuidados"):
            if not fi[campo].strip():
                sys.exit(f"{onde}: {campo} está vazio")
        l = vetoriais.get(fi["id"])
        for campo in DO_FONTES:
            if l and fi[campo]:
                sys.exit(f"{onde}: {campo} de uma camada do fontes.csv vem de lá; deixe vazio")
            if not l and not fi[campo].strip():
                sys.exit(f"{onde}: {campo} está vazio (a camada não está no fontes.csv)")
        ex = fi["exemplo"]
        if ex and ex not in AREAS_EXEMPLO and not (ex.startswith("mun:") and ex[4:] in mun):
            sys.exit(f"{onde}: exemplo é vicosa, zona-da-mata, minas-gerais, brasil, mun:<código do IBGE> ou vazio, não '{ex}'")
        if l:
            web = {"sim": "sim", "nao": "não: só no app desktop (o servidor não aceita pedidos do navegador)", "so-web": "sim; no app desktop, que o servidor recusa (só aceita cifras TLS antigas), vem uma cópia nacional de 16/07/2026 do Source Cooperative, recortada pela área", "copia": "sim, de uma cópia da ANA em www.snirh.gov.br, que aceita pedidos do navegador (o portal1 do SNIRH, o do app desktop, não aceita); o que muda está na fonte reserva"}[l["web"]]
            fi = dict(fi, orgao=l["fonte"].split(",")[0].strip(), citacao=l["fonte"], licenca=l["licenca"], web=web)
        fi["reserva"] = texto_das_reservas(l, reservas) if l else ""
        por_id[fi["id"]] = fi
    faltam = [i for i in ids if i not in SEM_FICHA and i not in por_id]
    if faltam:
        sys.exit(f"fichas.csv: faltam as fichas de {', '.join(faltam)}")
    return por_id


def frase(t: str) -> str:
    """O texto com ponto final."""
    t = t.strip()
    return t if t.endswith((".", "!", "?")) else t + "."


def minuscula(t: str) -> str:
    """O texto com a primeira letra minúscula (depois de dois-pontos), menos numa sigla (SiBCS, CNES)."""
    return t if len(t) < 2 or t[1].isupper() else t[0].lower() + t[1:]


def resumo_da_ficha(fi: dict) -> str:
    """O pedaço da ficha que vai na ajuda do botão (o balão e a Busca de comandos)."""
    return (
        f"Período: {fi['periodo']}. Resolução ou escala: {fi['resolucao']}. Unidades: {fi['unidades']}. "
        f"Licença: {fi['licenca']}. Ficha completa e mapa exemplo: {endereco_da_ficha(fi['id'])}"
    )


def texto_da_ficha(nome: str, fi: dict) -> str:
    """A ficha inteira, em texto (o painel do RustGIS aceita até 4.000 caracteres)."""
    t = "\n".join(
        [
            nome,
            frase(fi["o_que_e"]),
            f"Fonte: {fi['orgao']}.",
            f"Período: {frase(fi['periodo'])}",
            f"Resolução ou escala: {frase(fi['resolucao'])}",
            f"Unidades: {frase(fi['unidades'])}",
            f"Legenda: {frase(fi['legenda'])}",
            f"Cuidados: {frase(fi['cuidados'])}",
            f"Licença: {frase(fi['licenca'])}",
            f"Citação: {frase(fi['citacao'])}",
            f"App web: {frase(fi['web'])}",
            *([f"Fonte reserva: {frase(fi['reserva'])}"] if fi["reserva"] else []),
            f"Ficha e mapa exemplo: {endereco_da_ficha(fi['id'])}",
        ]
    )
    if len(t) > 4000:
        sys.exit(f"a ficha de {fi['id']} tem {len(t)} caracteres; o painel do RustGIS aceita até 4.000")
    return t


# Os tópicos da aba e os subtópicos de cada um, na ordem em que aparecem (o RustGIS aceita até 8
# grupos e 16 itens por grupo). A aba é conferida contra esta lista: um subtópico que não está
# aqui, ou que ficou vazio, para o gerar.py.
TOPICOS = {
    "Área": ["Amostragem"],
    "Território": ["Limites", "Cartografia", "Recortes especiais", "Zoneamento ecológico-econômico", "Cadastro fundiário", "Terras indígenas", "Energia", "Petróleo e gás", "Transportes", "Edificações"],
    "Sociedade e economia": ["População", "Economia", "Agricultura", "Eleições", "Saúde"],
    "Meio físico": ["Geologia e recursos minerais", "Geofísica", "Riscos geológicos", "Relevo", "Solos", "Aptidão agrícola"],
    "Tempo e clima": ["Previsão", "Chuva observada", "Desastres", "Clima", "Clima passado (ERA5)", "Clima futuro", "Satélites do JAXA", "Atmosfera"],
    "Água": ["Hidrografia", "Vazão e nível", "Bacias", "Recursos hídricos"],
    "Vegetação e meio ambiente": ["Vegetação", "Uso e cobertura", "Desmatamento", "Queimadas", "Áreas protegidas", "Fiscalização"],
    "Imagens de satélite": ["Cubo de dados do INPE", "Radar", "Hiperespectral"],
}
GRUPOS = list(TOPICOS)
# Comandos que também aparecem num segundo subtópico: (tópico, subtópico, id). A Agricultura
# tem o Censo Agropecuário próprio (censo-agro); os censos por município ficam na População. A
# irrigação do GMIA fica na Água e também na Agricultura, ao lado do Censo Agropecuário. Os mapas de
# seca do GDO ficam no Clima e também nos Solos (a umidade do solo), e as cenas do EMIT também. Os do GRACE
# ficam no Clima e também na Água (a água subterrânea).
TAMBEM = [("Sociedade e economia", "Agricultura", "mapbiomas-irrigacao"), ("Sociedade e economia", "Agricultura", "irrigacao-gmia"), ("Tempo e clima", "Clima", "risco-fogo"), ("Meio físico", "Solos", "gdo-seca"), ("Meio físico", "Solos", "emit-cenas"), ("Meio físico", "Solos", "emit-cobertura"), ("Água", "Recursos hídricos", "grace-seca"), ("Meio físico", "Solos", "wapor-umidade"), ("Meio físico", "Aptidão agrícola", "gaez-qualidade-solo"), ("Meio físico", "Aptidão agrícola", "mg-aptidao"), ("Sociedade e economia", "Agricultura", "gaez-aptidao")]

# O ícone de um subtópico, quando um dos ícones do RustGIS diz mais que a geometria da primeira
# camada (o plugin só pode usar os ícones do RustGIS, pelo nome).
MENU_ICONES = {
    "Amostragem": "point_tool",
    "Limites": "map",
    "Recortes especiais": "clip",
    "Zoneamento ecológico-econômico": "polygon_layer",
    "Cadastro fundiário": "measure_area",
    "População": "proportional",
    "Economia": "chart",
    "Agricultura": "unique",
    "Eleições": "count",
    "Geologia e recursos minerais": "bands",
    "Relevo": "relief",
    "Solos": "classify",
    "Aptidão agrícola": "graduated",
    "Saúde": "point_layer",
    "Previsão": "time_next",
    "Chuva observada": "history",
    "Clima": "brightness",
    "Clima passado (ERA5)": "time_slider",
    "Clima futuro": "time_next",
    "Satélites do JAXA": "globe_view",
    "Vazão e nível": "chart",
    "Bacias": "dissolve",
    "Recursos hídricos": "graduated",
    "Vegetação": "dra",
    "Cubo de dados do INPE": "bands",
    "Uso e cobertura": "catalog",
    "Desmatamento": "time_slider",
    "Queimadas": "locate",
    "Áreas protegidas": "buffer",
    "Fiscalização": "clear_sel",
    "Transportes": "directions",
    "Radar": "stretch",
    "Hiperespectral": "bands",
}

# Os ícones do RustGIS que um plugin pode usar: a lista `icons::ALL` do RustGIS 0.5.0 e da 0.6.0
# (crates/ui-egui/src/icons.rs). Um nome fora dela vira o ícone genérico de plugin na aba.
ICONES_DO_RUSTGIS = {
    "about", "add_data", "add_folder", "back", "bands", "basemap", "bookmark", "bookmark_export",
    "bookmark_import", "bookmark_new", "bookmark_update", "brightness", "buffer", "calc_geom",
    "calculate", "catalog", "centroid", "chart", "chevron_down", "chevron_left", "chevron_right",
    "classify", "clear_sel", "clip", "close", "colorbar", "command", "contents", "contrast",
    "count", "create", "dark", "def_query", "delete", "directions", "dissolve", "down", "dra",
    "dropdown", "edit", "environments", "erase", "explore", "export", "export_layer", "export_map",
    "eye", "field", "filter", "gamma", "geoprocessing", "globe_lang", "globe_view", "goto_xy",
    "graduated", "graticule", "help", "history", "hull", "identify", "identity", "intersect",
    "label", "label_off", "label_properties", "line_layer", "line_tool", "locate", "logo",
    "maneuver_arrive", "maneuver_depart", "maneuver_left", "maneuver_merge", "maneuver_right",
    "maneuver_roundabout", "maneuver_sharp_left", "maneuver_sharp_right", "maneuver_slight_left",
    "maneuver_slight_right", "maneuver_straight", "maneuver_uturn", "map", "measure",
    "measure_area", "modelbuilder", "near", "new", "new_layout", "new_map", "next_extent", "open",
    "package", "pane", "pane_right", "planet", "plugin", "plugin_add", "point_layer", "point_tool",
    "polygon_layer", "polygon_tool", "prev_extent", "print", "proportional", "python",
    "raster_layer", "redo", "relief", "resample", "rgb", "run", "save", "save_as", "scale_range",
    "search", "select", "select_attr", "select_loc", "settings", "share", "simplify", "single",
    "split", "stats", "stretch", "symbology", "table", "time_first", "time_last", "time_next",
    "time_off", "time_pause", "time_prev", "time_slider", "toolbox", "tools", "transparency",
    "undo", "union", "unique", "up", "vertices", "web_data", "web_map", "zoom_box", "zoom_full",
    "zoom_in", "zoom_out", "zoom_sel", "zoom_world",
}

# O ícone do RustGIS de cada geometria.
ICONES = {"poligono": "polygon_layer", "linha": "line_layer", "ponto": "point_layer"}


def nomes_dos_comandos(linhas: list[dict]) -> dict[str, str]:
    """O nome de cada comando de dados: o da camada (fontes.csv) ou o do botão, numa linha."""
    nomes = {l["id"]: l["nome"] for l in de_comando(linhas)}
    for c in AREA + DO_PAINEL + SO_SCRIPTS + AMOSTRAGEM + [c for _, c in FIM] + [c for _, _, c in EM_MENUS]:
        nomes.setdefault(c["id"], c["label"].replace("\n", " "))
    return nomes


def manifesto(linhas: list[dict], fichas: dict[str, dict]) -> str:
    comandos = AREA + DO_PAINEL + SO_SCRIPTS
    grupos: dict[str, list] = {"Área": list(NA_ABA_AREA)}
    for l in de_comando(linhas):
        onde = "recortado pela área" if l["recorta"] == "sim" else "inteiro, no retângulo da área"
        so_desktop = {
            "sim": "",
            "nao": " Só no app desktop: o servidor não aceita pedidos do app web.",
            "so-web": " No app desktop, que o servidor recusa (só aceita cifras TLS antigas), vem uma cópia nacional de 16/07/2026 do Source Cooperative, recortada pela área (sem área, ou numa grande demais, lida só na vista).",
            "copia": " No app web, vem de uma cópia da ANA em www.snirh.gov.br: o servidor do app desktop não aceita pedidos do app web.",
        }[l["web"]]
        comandos.append(
            {
                "id": l["id"],
                "label": l["rotulo"].replace("\\n", "\n"),
                "help": f"{l['nome']}: {minuscula(frase(fichas[l['id']]['o_que_e']))} Fonte: {l['fonte']}. Só o que cruza a área, {onde}; sem área, o que está na vista.{so_desktop} Cuidados: {frase(fichas[l['id']]['cuidados'])} {resumo_da_ficha(fichas[l['id']])}",
                "icon": ICONES[l["geometria"]],
                "params": "{}",
                **JANELAS_DOS_TEMAS.get(l["id"], {}),
            }
        )
        itens = grupos.setdefault(l["grupo"], [])
        # A camada vai para o menu da fonte, onde quer que ele esteja no grupo.
        m = next((i for i in itens if isinstance(i, dict) and i["menu"] == l["menu"]), None)
        if not l["menu"]:
            itens.append(l["id"])
        elif m is None:
            itens.append({"menu": l["menu"], "icon": MENU_ICONES.get(l["menu"], ICONES[l["geometria"]]), "items": [l["id"]]})
        else:
            m["items"].append(l["id"])
    for grupo, menu, c in EM_MENUS:
        # A ajuda escrita à mão (o que é e como pedir), com o resumo da ficha no fim.
        c = dict(c, help=f"{frase(c['help'])} {resumo_da_ficha(fichas[c['id']])}")
        comandos.append(c)
        itens = grupos.setdefault(grupo, [])
        if menu is None:
            itens.append(c["id"])
            continue
        m = next((i for i in itens if isinstance(i, dict) and i["menu"] == menu), None)
        if m is None:
            itens.append({"menu": menu, "icon": MENU_ICONES.get(menu, c["icon"]), "items": [c["id"]]})
        else:
            m["items"].append(c["id"])
    comandos.extend(AMOSTRAGEM)
    grupos["Área"].append({"menu": "Amostragem", "icon": MENU_ICONES["Amostragem"], "items": [c["id"] for c in AMOSTRAGEM]})
    for grupo, c in FIM:
        comandos.append(c)
        grupos.setdefault(grupo, []).append(c["id"])
    for grupo, menu, cid in TAMBEM:
        m = next((i for i in grupos.get(grupo, []) if isinstance(i, dict) and i["menu"] == menu), None)
        if m is None:
            sys.exit(f"TAMBEM: o subtópico {grupo} › {menu} não existe")
        m["items"].append(cid)
    fora = [g for g in grupos if g not in GRUPOS]
    if fora:
        sys.exit(f"grupos fora de TOPICOS: {', '.join(fora)}")
    grupos = {g: grupos[g] for g in GRUPOS if g in grupos}
    # Os subtópicos na ordem de TOPICOS, e os botões soltos depois deles.
    for g, itens in grupos.items():
        menus = [i["menu"] for i in itens if isinstance(i, dict)]
        if sorted(menus) != sorted(TOPICOS[g]):
            sys.exit(f"{g}: a aba tem os subtópicos {menus}, e TOPICOS diz {TOPICOS[g]}")
        # No grupo Área, o painel, a seleção, o desenho e a grade vêm antes dos menus.
        itens.sort(key=lambda i: TOPICOS[g].index(i["menu"]) if isinstance(i, dict) else (-1 if i in NA_ABA_AREA else len(TOPICOS[g])))
    for login, quais in (("earthdata", LOGIN_EARTHDATA), ("copernicus", LOGIN_COPERNICUS)):
        faltam = quais - {c["id"] for c in comandos}
        if faltam:
            sys.exit(f"o login {login} nomeia comandos que não existem: {', '.join(sorted(faltam))}")
        for c in comandos:
            if c["id"] in quais:
                c["login"] = login
    usados = [(c["id"], c["icon"]) for c in comandos] + [("painel", PAINEL["icon"])]
    usados += [(i["menu"], i["icon"]) for itens in grupos.values() for i in itens if isinstance(i, dict)]
    fora = [f"{quem} ({icone})" for quem, icone in usados if icone not in ICONES_DO_RUSTGIS]
    if fora:
        sys.exit(f"ícones que o RustGIS não desenha para um plugin: {', '.join(fora)}")
    if len(grupos) > 8:
        sys.exit(f"a aba tem {len(grupos)} grupos; o RustGIS aceita até 8")
    if len(comandos) > MAX_COMANDOS:
        sys.exit(f"o plugin tem {len(comandos)} comandos; o RustGIS aceita até {MAX_COMANDOS}")
    ficha = {"kind": "text", "id": "ficha", "label": "Ficha da camada", "text": FICHA_VAZIA}
    # Sobre: as abas e, embaixo, o texto da aba escolhida; abre na Autoria.
    abas = {
        "kind": "tabs",
        "id": "sobre-parte",
        "label": "Sobre o BrasilData",
        "options": [{"id": v, "label": r} for v, r in PARTES_SOBRE],
        "default": PARTES_SOBRE[0][0],
        "command": "sobre",
    }
    texto_sobre = {"kind": "text", "id": "sobre", "label": f"Sobre o BrasilData: {PARTES_SOBRE[0][1]}", "text": AUTORIA}
    painel = dict(PAINEL, items=PAINEL["items"] + [ficha, abas, texto_sobre])
    m = {
        "id": "brasildata",
        "name": "BrasilData",
        "version": VERSAO,
        "description": "Dados públicos do Brasil para a área do usuário (IBGE, MMA, ICMBio, INPE, CEMADEN, ANA, ANEEL, ANP, SFB/CAR, INCRA, FUNAI, IBAMA, ANM, DNIT, Ministério da Saúde, Copernicus, NASA/ASF, FAO, WRI, Open-Meteo, CHIRPS, Google DeepMind): só o que cruza a área, recortado por ela, com a fonte e a licença de cada camada.",
        "author": AUTOR,
        "homepage": REPOSITORIO,
        "license": LICENCA,
        "entry": "plugin.wasm",
        "abi": 1,
        "minRustgisVersion": "0.10.0",
        "permissions": ["edit", "files", "network"],
        "commands": comandos,
        "tools": [
            {
                "id": "consulta-microdados",
                "name": "Consulta a microdados",
                "summary": "Usada pelos comandos Censo por município e Indicadores de saúde: lê os microdados do Censo 2010 ou da SRAG e soma por município.",
                "toolbox": "BrasilData",
                "params": [
                    {"name": "consulta", "label": "Consulta (JSON)", "kind": "text", "required": True},
                    {"name": "rodape", "label": "Fim do arquivo (base64)", "kind": "text", "required": True},
                    {"name": "dados", "label": "Faixas do arquivo (base64)", "kind": "text"},
                ],
            }
        ],
        "panel": painel,
        "tab": {"label": "BrasilData", "groups": [{"label": g, "items": i} for g, i in grupos.items()]},
    }
    return json.dumps(m, ensure_ascii=False, indent=2) + "\n"


def catalogo(linhas: list[dict], reservas: list[dict], fichas: dict[str, dict], nomes: dict[str, str]) -> str:
    s = lambda t: json.dumps(t, ensure_ascii=False)  # um literal de texto do Rust
    out = [
        "//! Gerado por `scripts/gerar.py` a partir do `fontes.csv` e do `fontes_reserva.csv`: não edite à mão.",
        "",
        "use crate::{Ficha, Reserva, Tema};",
        "",
        "pub const TEMAS: &[Tema] = &[",
    ]
    # Os campos de um Tema, com o recuo `r`; `web`: se o servidor aceita o app web.
    def tema(l: dict, r: str, web: bool) -> list[str]:
        return [
            f"{r}id: {s(l['id'])},",
            f"{r}grupo: {s(l['grupo'])},",
            f"{r}nome: {s(l['nome'])},",
            f"{r}servico: {s(l['servico'])},",
            f"{r}tipo: {s(l['tipo'])},",
            f"{r}camada: {s(l['camada'])},",
            f"{r}geometria: {s(l['geometria'])},",
            f"{r}recorta: {'true' if l['recorta'] == 'sim' else 'false'},",
            f"{r}fonte: {s(l['fonte'])},",
            f"{r}licenca: {s(l['licenca'])},",
            f"{r}filtro: {s(l['filtro'])},",
            f"{r}campos: {s(l['campos'])},",
            f"{r}geom: {s(l['geom'])},",
            f"{r}pagina: {int(l['pagina'] or 0)},",
            f"{r}ordem: {s(l['ordem'])},",
            f"{r}maximo: {int(l.get('maximo') or 0)},",
            f"{r}contar: {s(l.get('contar') or '')},",
            f"{r}web: {'true' if web else 'false'},",
        ]

    for l in linhas:
        out += ["    Tema {", *tema(l, " " * 8, l["web"] in ("sim", "so-web")), "    },"]
    out += ["];", "", "/// As fontes reserva, na ordem em que cada camada as tenta.", "pub const RESERVAS: &[Reserva] = &["]
    for r in reservas:
        trocas = ", ".join(f"({s(de)}, {s(para)})" for de, para in r["trocas"])
        out += [
            "    Reserva {",
            "        tema: Tema {",
            *tema(r, " " * 12, r["web"] == "sim"),
            "        },",
            f"        renomear: &[{trocas}],",
            f"        aviso: {s(r['aviso'])},",
            "    },",
        ]
    out.append("];")
    out += [
        "",
        "/// Os temas que não têm um comando próprio e o comando que os traz, com a escolha na janela dele.",
        "pub const AGRUPADOS: &[(&str, &str)] = &[",
        *[f"    ({s(tema)}, {s(comando)})," for tema, comando in TEMAS_AGRUPADOS.items()],
        "];",
    ]
    out += ["", "pub const FICHAS: &[Ficha] = &["]
    for cid, fi in fichas.items():
        out += [
            "    Ficha {",
            f"        id: {s(cid)},",
            f"        o_que_e: {s(frase(fi['o_que_e']))},",
            f"        periodo: {s(fi['periodo'])},",
            f"        resolucao: {s(fi['resolucao'])},",
            f"        unidades: {s(fi['unidades'])},",
            f"        legenda: {s(fi['legenda'])},",
            f"        cuidados: {s(fi['cuidados'])},",
            f"        web: {s(fi['web'])},",
            f"        pagina: {s(endereco_da_ficha(cid))},",
            f"        texto: {s(texto_da_ficha(nomes[cid], fi))},",
            "    },",
        ]
    out.append("];")
    texto, aviso = sobre(linhas)
    out += [
        "",
        "/// O texto da seção Sobre (o do painel Área de trabalho): autoria, versão, licença, repositório,",
        "/// fontes e como contribuir.",
        f"pub const SOBRE: &str = {s(texto)};",
        "",
        "/// O aviso do botão Sobre: o resumo do [`SOBRE`].",
        f"pub const SOBRE_AVISO: &str = {s(aviso)};",
        "",
        "/// O nome de cada comando, numa linha: o que o guia da área de trabalho (`guia`) cita.",
        "pub const NOMES: &[(&str, &str)] = &[",
        *[f"    ({s(cid)}, {s(nome)})," for cid, nome in nomes.items()],
        "];",
    ]
    return "\n".join(out) + "\n"


# Os marcadores da tabela de fontes no README: o que fica entre eles é refeito a cada vez.
README_INICIO = "<!-- fontes: início (gerado por scripts/gerar.py a partir do fontes.csv; não edite à mão) -->"
README_FIM = "<!-- fontes: fim -->"


def readme(linhas: list[dict]) -> str:
    """O README com a tabela do fontes.csv entre os marcadores."""
    atual = (ROOT / "README.md").read_text(encoding="utf-8")
    if atual.count(README_INICIO) != 1 or atual.count(README_FIM) != 1:
        sys.exit(f"README.md: falta o par de marcadores {README_INICIO} ... {README_FIM}")
    cel = lambda s: s.replace("|", "\\|").replace("\\n", " ").strip()
    web = {"sim": "sim", "nao": "não (sem CORS)", "so-web": "sim (no desktop, cópia de 16/07/2026)", "copia": "sim (de uma cópia da ANA)"}
    tipo = {"wfs": "WFS", "arcgis": "ArcGIS REST", "csv": "arquivos CSV"}
    orgaos = {l["fonte"].split(",")[0].strip() for l in linhas}
    tabela = [
        README_INICIO,
        f"{len(linhas)} camadas de {len(orgaos)} fontes, na ordem do `fontes.csv`. *App web*: se o servidor "
        "permite pedidos do navegador (CORS); *Recorte*: se a camada é recortada pela área. A ficha de cada camada "
        f"(o que é, período, escala, unidades, legenda, cuidados de uso) e um mapa exemplo estão em [{PAGINAS}]({PAGINAS}/README.md).",
        "",
        "| Grupo | Camada | Fonte | Serviço | Licença | App web | Recorte |",
        "|---|---|---|---|---|---|---|",
    ]
    for l in linhas:
        grupo = cel(l["grupo"]) + (f" › {cel(l['menu'])}" if l["menu"] else "")
        servico = f"[{tipo.get(l['tipo'], l['tipo'])}]({l['servico']}) `{cel(l['camada'])}`"
        tabela.append(
            f"| {grupo} | {cel(l['nome'])} | {cel(l['fonte'])} | {servico} | {cel(l['licenca'])} "
            f"| {web.get(l['web'], l['web'])} | {'sim' if l['recorta'] == 'sim' else 'não'} |"
        )
    tabela.append(README_FIM)
    antes, resto = atual.split(README_INICIO)
    depois = resto.split(README_FIM, 1)[1]
    return antes + "\n".join(tabela) + depois


def onde_na_aba(linhas: list[dict]) -> dict[str, str]:
    """O caminho de cada comando de dados na aba BrasilData (tópico › subtópico)."""
    onde = {l["id"]: l["grupo"] + (f" › {l['menu']}" if l["menu"] else "") for l in de_comando(linhas)}
    for grupo, menu, c in EM_MENUS:
        onde[c["id"]] = grupo + (f" › {menu}" if menu else "")
    return onde


def paginas(linhas: list[dict], fichas: dict[str, dict], nomes: dict[str, str]) -> dict[pathlib.Path, str]:
    """As páginas docs/camadas/<id>.md, com a ficha e o mapa exemplo, e o índice delas."""
    pasta = ROOT / PAGINAS
    aba = onde_na_aba(linhas)
    cel = lambda t: frase(t).replace("|", "\\|")
    out: dict[pathlib.Path, str] = {}
    indice = [
        "# As camadas do BrasilData",
        "",
        "<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->",
        "",
        f"A ficha de cada uma das {len(fichas)} camadas que os botões da aba BrasilData trazem: o que é, "
        "a fonte, o período, a resolução, as unidades, a legenda, a licença, a citação, os cuidados de "
        "uso, se funciona no app web, e um mapa exemplo feito com o plugin (o botão Layout). Os mapas "
        "exemplo são de Viçosa (MG), ou da Zona da Mata mineira para os produtos de baixa resolução; os "
        "temas que não existem lá vêm de outro município, dito em cada ficha. Os mapas saem do "
        "`scripts/mapas_exemplo.py`.",
        "",
    ]
    for topico in GRUPOS:
        ids = [i for i in fichas if aba.get(i, "").split(" › ")[0] == topico]
        if not ids:
            continue
        indice += [f"## {topico}", "", "| Camada | Onde na aba | O que é |", "|---|---|---|"]
        for cid in ids:
            indice.append(f"| [{nomes[cid]}]({cid}.md) | {aba[cid]} | {cel(fichas[cid]['o_que_e'])} |")
        indice.append("")
    out[pasta / "README.md"] = "\n".join(indice)
    for cid, fi in fichas.items():
        area = area_do_exemplo(fi["exemplo"])
        imagem = pasta / f"{cid}.png"
        if area and imagem.exists():
            mapa = [f"![Mapa exemplo: {nomes[cid]} em {area[1]}]({cid}.png)", "", f"*Mapa exemplo: {area[1]}, {como_foi_feito(cid)}.*"]
        elif area:
            mapa = [f"*O mapa exemplo, de {area[1]}, ainda não foi gerado: rode `scripts/mapas_exemplo.py {cid}`.*"]
        elif cid in SEM_MAPA:
            mapa = [f"*Sem mapa exemplo: {SEM_MAPA[cid]}.*"]
        else:
            mapa = ["*Sem mapa exemplo: a camada não chega pelo `rustgis-cli`, que faz os mapas (veja App web).*"]
        linhas_ficha = [
            ("Onde na aba", aba.get(cid, "")),
            ("Fonte", fi["orgao"]),
            ("Período", fi["periodo"]),
            ("Resolução ou escala", fi["resolucao"]),
            ("Unidades", fi["unidades"]),
            ("Legenda", fi["legenda"]),
            ("Cuidados de uso", fi["cuidados"]),
            ("Licença", fi["licenca"]),
            ("Citação", fi["citacao"]),
            ("App desktop", "sim" if not fi["web"].startswith("só no app web") else "não"),
            ("App web", fi["web"]),
            *([("Fonte reserva", fi["reserva"])] if fi["reserva"] else []),
        ]
        out[pasta / f"{cid}.md"] = "\n".join(
            [
                f"# {nomes[cid]}",
                "",
                "<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->",
                "",
                frase(fi["o_que_e"]),
                "",
                *mapa,
                "",
                "| | |",
                "|---|---|",
                *[f"| **{k}** | {cel(v) if len(v) > 40 else v.replace('|', chr(92) + '|')} |" for k, v in linhas_ficha],
                "",
                "[Todas as camadas](README.md)",
                "",
            ]
        )
    return out


def main() -> None:
    linhas = ler()
    nomes = nomes_dos_comandos(linhas)
    reservas = ler_reservas(linhas)
    fichas = ler_fichas(linhas, reservas, list(nomes))
    arquivos = {
        ROOT / "plugin.json": manifesto(linhas, fichas),
        ROOT / "src" / "catalogo.rs": catalogo(linhas, reservas, fichas, nomes),
        ROOT / "README.md": readme(linhas),
        **paginas(linhas, fichas, nomes),
    }
    if "--check" in sys.argv:
        velhos = [str(p.relative_to(ROOT)) for p, t in arquivos.items() if not p.exists() or p.read_text(encoding="utf-8") != t]
        # Uma página de uma camada que saiu do fichas.csv também é velha.
        sobra = [str(p.relative_to(ROOT)) for p in (ROOT / PAGINAS).glob("*.md") if p not in arquivos]
        if velhos or sobra:
            sys.exit(f"desatualizados: {', '.join(velhos + sobra)}; rode python scripts/gerar.py")
        print(f"plugin.json, catalogo.rs, README.md e as {len(fichas)} fichas em dia")
        return
    (ROOT / PAGINAS).mkdir(parents=True, exist_ok=True)
    for p in (ROOT / PAGINAS).glob("*.md"):
        if p not in arquivos:
            p.unlink()
    for p, t in arquivos.items():
        p.write_text(t, encoding="utf-8", newline="\n")
        print("escrito", p.relative_to(ROOT))


if __name__ == "__main__":
    main()
