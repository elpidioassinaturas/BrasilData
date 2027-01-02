//! O GAEZ v5 (Global Agro-Ecological Zones, FAO e IIASA, 2025): a aptidão e o rendimento atingível
//! de cada cultura, o clima agrícola (Köppen, período de crescimento, P/PET, geada) e as qualidades
//! do solo para a agricultura.
//!
//! - **De onde:** os COGs mundiais da FAO no Google Cloud Storage (`fao-gismgr-gaez-v5-data`), sem
//!   login, com CORS: só a janela da área é lida (`layer.addUrl` com `bbox`).
//! - **Resoluções:** a aptidão e o rendimento de 1981–2000 e 2001–2020 (clima AgERA5) e as
//!   qualidades do solo a 30″ (cerca de 1 km); os cenários futuros (CMIP6, a média dos 5 modelos) e
//!   o clima agrícola a 5′ (cerca de 9 km).
//! - **As classes** não trazem tabela de cores no arquivo: o plugin dá as cores e os nomes
//!   ([`qml`]), do catálogo da FAO.

use crate::PREFIXO;
use crate::cog_global::Arquivo;
use serde_json::{Value, json};

/// Onde ficam os arquivos.
const BUCKET: &str = "https://storage.googleapis.com/fao-gismgr-gaez-v5-data/DATA/GAEZ-V5/MAPSET";

/// O lado da célula de 30″ e de 5′, em graus.
pub const GRAUS_FINO: f64 = 1.0 / 120.0;
pub const GRAUS_GROSSO: f64 = 1.0 / 12.0;

/// O fim do nome de toda camada do GAEZ.
const FIM: &str = " (GAEZ v5)";

/// A citação, como a FAO pede.
pub const CITACAO: &str = "FAO e IIASA (2025). Global Agro-Ecological Zones version 5 (GAEZ v5). Roma, FAO; Laxenburg, IIASA. https://gaez.fao.org. Lido só na área, posto na grade do projeto (ou, a 9 km, na resolução do dado) e recortado pela área";

/// A licença do clima agrícola e das qualidades do solo (os temas "Agro-climatic Resources" e
/// "Land and Water Resources" do catálogo da FAO).
pub const LICENCA: &str = "CC BY 4.0 (FAO e IIASA)";

/// A licença da aptidão e do rendimento atingível (o tema "Suitability and Attainable Yield"),
/// que, no catálogo da FAO, não é a dos outros temas.
pub const LICENCA_APTIDAO: &str = "CC BY-NC-SA 4.0 (FAO e IIASA): uso não comercial, com a mesma licença";

/// A licença da camada que o comando `comando` traz.
pub fn licenca(comando: &str) -> &'static str {
    if comando == "gaez-aptidao" { LICENCA_APTIDAO } else { LICENCA }
}

/// Os níveis de pirâmide dos arquivos: a aptidão a 30″ tem 8, as qualidades do solo a 30″ têm 7 e
/// os de 5′, 5 (lidos no cabeçalho dos COGs).
const PIRAMIDES_APTIDAO: i32 = 8;
const PIRAMIDES_SOLO: i32 = 7;
const PIRAMIDES_GROSSO: i32 = 5;

/// As culturas oferecidas: o valor do parâmetro, o código da FAO e o nome. Uma escolha das 78 do
/// GAEZ v5: as que importam no Brasil.
pub const CULTURAS: [(&str, &str, &str); 24] = [
    ("soja", "SOY", "soja"),
    ("milho", "MZE", "milho"),
    ("cana", "SUC", "cana-de-açúcar"),
    ("cafe", "COF", "café"),
    ("feijao", "PHB", "feijão"),
    ("feijao-caupi", "COW", "feijão-caupi"),
    ("arroz-sequeiro", "RCD", "arroz de sequeiro"),
    ("arroz-irrigado", "RCW", "arroz de várzea"),
    ("mandioca", "CSV", "mandioca"),
    ("trigo", "WHE", "trigo"),
    ("algodao", "COT", "algodão"),
    ("sorgo", "SRG", "sorgo"),
    ("amendoim", "GRD", "amendoim"),
    ("girassol", "SFL", "girassol"),
    ("citros", "CIT", "citros"),
    ("banana", "BAN", "banana"),
    ("cacau", "COC", "cacau"),
    ("dende", "OLP", "dendê"),
    ("macauba", "MCA", "macaúba"),
    ("seringueira", "RUB", "seringueira"),
    ("batata", "WPO", "batata"),
    ("tomate", "TOM", "tomate"),
    ("braquiaria", "BCH", "braquiária"),
    ("pastagem", "PST", "pastagem"),
];

/// A cultura pedida (o valor ou o código da FAO), ou a lista das que há.
pub fn cultura(t: &str) -> Result<(&'static str, &'static str, &'static str), String> {
    let t = t.trim();
    CULTURAS
        .into_iter()
        .find(|(v, c, _)| *v == t || c.eq_ignore_ascii_case(t))
        .ok_or_else(|| format!("cultura '{t}': use {}", CULTURAS.iter().map(|(v, _, _)| *v).collect::<Vec<_>>().join(", ")))
}

/// O que se mostra da cultura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    /// A classe de aptidão (de muito alta a inapta).
    Classe,
    /// O índice de aptidão, de 0 a 100.
    Indice,
    /// O rendimento atingível, em kg de matéria seca por ha.
    Rendimento,
    /// O rendimento atingível só na lavoura de hoje.
    RendimentoLavoura,
}

impl Medida {
    pub const TODAS: [Medida; 4] = [Medida::Classe, Medida::Indice, Medida::Rendimento, Medida::RendimentoLavoura];

    pub fn ler(t: &str) -> Option<Medida> {
        Medida::TODAS.into_iter().find(|m| m.valor() == t.trim())
    }

    pub fn valor(self) -> &'static str {
        match self {
            Medida::Classe => "classe",
            Medida::Indice => "indice",
            Medida::Rendimento => "rendimento",
            Medida::RendimentoLavoura => "rendimento-lavoura-atual",
        }
    }

    /// O começo do nome da camada.
    pub fn nome(self) -> &'static str {
        match self {
            Medida::Classe => "Aptidão",
            Medida::Indice => "Índice de aptidão",
            Medida::Rendimento => "Rendimento atingível",
            Medida::RendimentoLavoura => "Rendimento atingível na lavoura atual",
        }
    }

    /// O produto da FAO, a 30″ (`fino`) ou a 5′. A 5′, o rendimento é o médio da melhor classe da
    /// célula.
    fn produto(self, fino: bool) -> &'static str {
        match (self, fino) {
            (Medida::Classe, true) => "RES05-SIX30AS",
            (Medida::Classe, false) => "RES05-SIX",
            (Medida::Indice, true) => "RES05-SXX30AS",
            (Medida::Indice, false) => "RES05-SXX",
            (Medida::Rendimento, true) => "RES05-YLX30AS",
            (Medida::Rendimento, false) => "RES05-YXX",
            (Medida::RendimentoLavoura, true) => "RES05-YCX30AS",
            (Medida::RendimentoLavoura, false) => "RES05-YCX",
        }
    }

    pub fn classes(self) -> bool {
        self == Medida::Classe
    }

    /// Por quanto dividir o valor do arquivo (o índice vem de 0 a 10.000).
    pub fn divisor(self) -> f64 {
        if self == Medida::Indice { 100.0 } else { 1.0 }
    }

    pub fn unidade(self) -> &'static str {
        match self {
            Medida::Classe => "",
            Medida::Indice => "de 0 a 100",
            Medida::Rendimento | Medida::RendimentoLavoura => "kg de matéria seca por ha",
        }
    }

    /// Os valores que ficam (o −9 e o 0 de sem dado somem).
    pub fn faixa(self) -> (f64, f64) {
        match self {
            Medida::Classe => (1.0, 10.0),
            Medida::Indice => (0.0, 100.0),
            Medida::Rendimento | Medida::RendimentoLavoura => (0.0, 1e6),
        }
    }
}

/// O manejo: sequeiro ou irrigado, com insumo alto ou baixo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manejo {
    SequeiroAlto,
    SequeiroBaixo,
    IrrigadoAlto,
    IrrigadoBaixo,
}

impl Manejo {
    pub const TODOS: [Manejo; 4] = [Manejo::SequeiroAlto, Manejo::SequeiroBaixo, Manejo::IrrigadoAlto, Manejo::IrrigadoBaixo];

    pub fn ler(t: &str) -> Option<Manejo> {
        Manejo::TODOS.into_iter().find(|m| m.valor() == t.trim())
    }

    pub fn valor(self) -> &'static str {
        match self {
            Manejo::SequeiroAlto => "sequeiro-alto",
            Manejo::SequeiroBaixo => "sequeiro-baixo",
            Manejo::IrrigadoAlto => "irrigado-alto",
            Manejo::IrrigadoBaixo => "irrigado-baixo",
        }
    }

    fn codigo(self) -> &'static str {
        match self {
            Manejo::SequeiroAlto => "HRLM",
            Manejo::SequeiroBaixo => "LRLM",
            Manejo::IrrigadoAlto => "HILM",
            Manejo::IrrigadoBaixo => "LILM",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Manejo::SequeiroAlto => "sequeiro, insumo alto",
            Manejo::SequeiroBaixo => "sequeiro, insumo baixo",
            Manejo::IrrigadoAlto => "irrigado, insumo alto",
            Manejo::IrrigadoBaixo => "irrigado, insumo baixo",
        }
    }
}

/// O período do clima: os dois do passado (AgERA5) e os quatro do futuro (CMIP6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Periodo {
    P1981,
    P2001,
    F2021,
    F2041,
    F2061,
    F2081,
}

impl Periodo {
    pub const TODOS: [Periodo; 6] = [Periodo::P2001, Periodo::P1981, Periodo::F2021, Periodo::F2041, Periodo::F2061, Periodo::F2081];

    pub fn ler(t: &str) -> Option<Periodo> {
        Periodo::TODOS.into_iter().find(|p| p.valor() == t.trim())
    }

    pub fn valor(self) -> &'static str {
        match self {
            Periodo::P1981 => "1981-2000",
            Periodo::P2001 => "2001-2020",
            Periodo::F2021 => "2021-2040",
            Periodo::F2041 => "2041-2060",
            Periodo::F2061 => "2061-2080",
            Periodo::F2081 => "2081-2100",
        }
    }

    fn codigo(self) -> &'static str {
        match self {
            Periodo::P1981 => "HP8100",
            Periodo::P2001 => "HP0120",
            Periodo::F2021 => "FP2140",
            Periodo::F2041 => "FP4160",
            Periodo::F2061 => "FP6180",
            Periodo::F2081 => "FP8100",
        }
    }

    /// Se é do passado (clima observado, AgERA5).
    pub fn passado(self) -> bool {
        matches!(self, Periodo::P1981 | Periodo::P2001)
    }

    pub fn texto(self) -> String {
        self.valor().replace('-', "–")
    }
}

/// O cenário de emissões de um período futuro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cenario {
    Ssp126,
    Ssp370,
    Ssp585,
}

impl Cenario {
    pub const TODOS: [Cenario; 3] = [Cenario::Ssp370, Cenario::Ssp126, Cenario::Ssp585];

    pub fn ler(t: &str) -> Option<Cenario> {
        Cenario::TODOS.into_iter().find(|c| c.valor() == t.trim())
    }

    pub fn valor(self) -> &'static str {
        match self {
            Cenario::Ssp126 => "ssp126",
            Cenario::Ssp370 => "ssp370",
            Cenario::Ssp585 => "ssp585",
        }
    }

    fn codigo(self) -> &'static str {
        match self {
            Cenario::Ssp126 => "SSP126",
            Cenario::Ssp370 => "SSP370",
            Cenario::Ssp585 => "SSP585",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Cenario::Ssp126 => "SSP1-2.6",
            Cenario::Ssp370 => "SSP3-7.0",
            Cenario::Ssp585 => "SSP5-8.5",
        }
    }
}

/// O clima do período: o observado (AgERA5) no passado, a média dos 5 modelos no futuro.
fn clima(p: Periodo, c: Cenario) -> String {
    if p.passado() { format!("{}.AGERA5.HIST", p.codigo()) } else { format!("{}.ENSEMBLE.{}", p.codigo(), c.codigo()) }
}

/// Um pedido de aptidão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aptidao {
    pub cultura: (&'static str, &'static str, &'static str),
    pub medida: Medida,
    pub manejo: Manejo,
    pub periodo: Periodo,
    pub cenario: Cenario,
}

impl Aptidao {
    /// Se é a 30″ (o passado); o futuro só sai a 5′.
    pub fn fino(&self) -> bool {
        self.periodo.passado()
    }

    pub fn url(&self) -> String {
        let prod = self.medida.produto(self.fino());
        format!("{BUCKET}/{prod}/GAEZ-V5.{prod}.{}.{}.{}.tif", clima(self.periodo, self.cenario), self.cultura.1, self.manejo.codigo())
    }

    pub fn arquivo(&self) -> Arquivo {
        arquivo(self.url(), self.fino())
    }

    /// Por que a FAO não tem este pedido, se não tem ([`INDISPONIVEIS`]): o arquivo não existe.
    pub fn indisponivel(&self) -> Option<String> {
        let baixo = matches!(self.manejo, Manejo::SequeiroBaixo | Manejo::IrrigadoBaixo);
        INDISPONIVEIS.iter().find(|(f, _)| f(self, baixo)).map(|(_, por_que)| por_que.replace("{cultura}", self.cultura.2))
    }

    /// O nome da camada.
    pub fn camada(&self) -> String {
        let cenario = if self.periodo.passado() { String::new() } else { format!(", {}", self.cenario.nome()) };
        format!("{PREFIXO}{} de {}, {}, {}{cenario}{FIM}", self.medida.nome(), self.cultura.2, self.manejo.nome(), self.periodo.texto())
    }

    pub fn janela_nome(&self, k: i32) -> String {
        format!("{PREFIXO}GAEZ (janela) {} {k}", self.url().rsplit('/').next().unwrap_or_default())
    }
}

/// Uma combinação que a FAO não tem (a cultura e se o manejo é de insumo baixo) e a mensagem.
type Indisponivel = (fn(&Aptidao, bool) -> bool, &'static str);

/// As combinações que a FAO não tem (conferidas com um HEAD em cada uma das 1.920 de cultura,
/// medida, manejo e período: só estas dão 404).
const INDISPONIVEIS: [Indisponivel; 3] = [
    (|a, _| a.cultura.1 == "PST" && !a.periodo.passado(), "o GAEZ v5 não tem cenários futuros para a pastagem: use 1981-2000 ou 2001-2020"),
    (
        |a, baixo| baixo && !a.periodo.passado(),
        "nos cenários futuros, o GAEZ v5 só tem o insumo alto: use o manejo sequeiro-alto ou irrigado-alto",
    ),
    (
        |a, baixo| baixo && matches!(a.cultura.1, "BCH" | "MCA"),
        "o GAEZ v5 não tem o insumo baixo para a {cultura}: use o manejo sequeiro-alto ou irrigado-alto",
    ),
];

/// O arquivo da aptidão a 30″ (`fino`) ou de um dado a 5′.
pub fn arquivo(url: String, fino: bool) -> Arquivo {
    if fino {
        Arquivo { url, graus: GRAUS_FINO, piramides: PIRAMIDES_APTIDAO }
    } else {
        Arquivo { url, graus: GRAUS_GROSSO, piramides: PIRAMIDES_GROSSO }
    }
}

/// As classes de aptidão: o valor, o nome e a cor.
pub const CLASSES_APTIDAO: [(u8, &str, &str); 10] = [
    (1, "Muito alta (índice acima de 85)", "#00612e"),
    (2, "Alta (70 a 85)", "#1a9850"),
    (3, "Boa (55 a 70)", "#66bd63"),
    (4, "Média (40 a 55)", "#a6d96a"),
    (5, "Moderada (25 a 40)", "#d9ef8b"),
    (6, "Marginal (10 a 25)", "#fee08b"),
    (7, "Muito marginal (0 a 10)", "#fdae61"),
    (8, "Inapta", "#d6c3b0"),
    (9, "Fora da lavoura atual", "#f0f0f0"),
    (10, "Água", "#6baed6"),
];

/// A rampa do índice e do rendimento (formato do GDAL, de 0 a 1 da escala).
pub const RAMPA: (&str, &str) =
    ("BrasilData: aptidão", "0 255 247 220\n0.2 237 231 150\n0.4 190 214 105\n0.6 120 184 80\n0.8 45 140 60\n1 0 90 45");

/// O indicador do clima agrícola, a 5′.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indicador {
    Koppen,
    PeriodoCrescimento,
    PPet,
    Temperatura,
    Chuva,
    DiasGeada,
}

impl Indicador {
    pub const TODOS: [Indicador; 6] =
        [Indicador::Koppen, Indicador::PeriodoCrescimento, Indicador::PPet, Indicador::Temperatura, Indicador::Chuva, Indicador::DiasGeada];

    pub fn ler(t: &str) -> Option<Indicador> {
        Indicador::TODOS.into_iter().find(|i| i.valor() == t.trim())
    }

    pub fn valor(self) -> &'static str {
        match self {
            Indicador::Koppen => "koppen",
            Indicador::PeriodoCrescimento => "periodo-crescimento",
            Indicador::PPet => "p-pet",
            Indicador::Temperatura => "temperatura",
            Indicador::Chuva => "chuva",
            Indicador::DiasGeada => "dias-geada",
        }
    }

    fn codigo(self) -> &'static str {
        match self {
            Indicador::Koppen => "KG3",
            Indicador::PeriodoCrescimento => "LGD",
            Indicador::PPet => "RID",
            Indicador::Temperatura => "TMP",
            Indicador::Chuva => "PRC",
            Indicador::DiasGeada => "N00",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Indicador::Koppen => "Clima de Köppen-Geiger",
            Indicador::PeriodoCrescimento => "Período de crescimento",
            Indicador::PPet => "Razão entre a chuva e a evapotranspiração potencial",
            Indicador::Temperatura => "Temperatura média anual",
            Indicador::Chuva => "Chuva anual",
            Indicador::DiasGeada => "Dias com mínima abaixo de 0 °C",
        }
    }

    pub fn classes(self) -> bool {
        self == Indicador::Koppen
    }

    pub fn unidade(self) -> &'static str {
        match self {
            Indicador::Koppen => "",
            Indicador::PeriodoCrescimento | Indicador::DiasGeada => "dias por ano",
            Indicador::PPet => "%",
            Indicador::Temperatura => "°C",
            Indicador::Chuva => "mm por ano",
        }
    }

    pub fn faixa(self) -> (f64, f64) {
        match self {
            Indicador::Koppen => (1.0, 31.0),
            Indicador::PeriodoCrescimento | Indicador::DiasGeada => (0.0, 366.0),
            Indicador::PPet => (0.0, 10_000.0),
            Indicador::Temperatura => (-60.0, 50.0),
            Indicador::Chuva => (0.0, 20_000.0),
        }
    }

    /// A escala das cores: fixa, para áreas diferentes se compararem.
    pub fn escala(self) -> (f64, f64) {
        match self {
            Indicador::Koppen => (1.0, 31.0),
            Indicador::PeriodoCrescimento => (0.0, 365.0),
            Indicador::PPet => (0.0, 150.0),
            Indicador::Temperatura => (10.0, 28.0),
            Indicador::Chuva => (250.0, 3000.0),
            Indicador::DiasGeada => (0.0, 30.0),
        }
    }

    /// A rampa (formato do GDAL, de 0 a 1 da escala).
    pub fn rampa(self) -> (&'static str, &'static str) {
        match self {
            Indicador::Temperatura | Indicador::DiasGeada => (
                if self == Indicador::Temperatura { "BrasilData: temperatura" } else { "BrasilData: geada" },
                if self == Indicador::Temperatura {
                    "0 49 54 149\n0.25 116 173 209\n0.5 255 255 191\n0.75 244 109 67\n1 165 0 38"
                } else {
                    "0 255 255 229\n0.2 199 233 192\n0.4 127 205 187\n0.6 65 182 196\n0.8 34 94 168\n1 37 52 148"
                },
            ),
            _ => {
                ("BrasilData: água do clima", "0 140 81 10\n0.2 216 179 101\n0.4 246 232 195\n0.6 199 234 229\n0.8 90 180 172\n1 1 102 94")
            }
        }
    }

    /// O endereço, num período do passado.
    pub fn url(self, p: Periodo) -> String {
        let prod = format!("RES01-{}", self.codigo());
        format!("{BUCKET}/{prod}/GAEZ-V5.{prod}.{}.AGERA5.HIST.tif", p.codigo())
    }

    pub fn camada(self, p: Periodo) -> String {
        format!("{PREFIXO}{}, {}{FIM}", self.nome(), p.texto())
    }

    pub fn janela_nome(self, p: Periodo, k: i32) -> String {
        format!("{PREFIXO}GAEZ (janela) RES01-{} {} {k}", self.codigo(), p.codigo())
    }
}

/// As classes de Köppen-Geiger do GAEZ (`RES01-KG3`): o valor, o código e o nome, e a cor (a de
/// Beck e outros, 2018).
///
/// A legenda do catálogo da FAO (e o SLD dela) troca três pares: o arquivo tem 5 BWh, 6 BWk, 7
/// BSh, 8 BSk, 12 a 14 Cw e 15 a 17 Cs. Conferido em 2026-11-28 contra o `RES01-KG2` da própria
/// FAO (Viçosa sai Cw e Roma, Cs) e em lugares de clima conhecido: Viçosa, Roma, Lisboa e São
/// Francisco nos C; o Saara, o deserto de Gobi e Petrolina nos B. Os D batem com a legenda.
pub const CLASSES_KOPPEN: [(u8, &str, &str); 31] = [
    (1, "Af: tropical úmido", "#0000ff"),
    (2, "Am: tropical de monção", "#0078ff"),
    (3, "As: tropical com verão seco", "#7fc4ff"),
    (4, "Aw: tropical com inverno seco", "#46aafa"),
    (5, "BWh: desértico quente", "#ff0000"),
    (6, "BWk: desértico frio", "#ff9696"),
    (7, "BSh: semiárido quente", "#f5a500"),
    (8, "BSk: semiárido frio", "#ffdc64"),
    (9, "Cfa: úmido, verão quente", "#c8ff50"),
    (10, "Cfb: úmido, verão ameno", "#64ff50"),
    (11, "Cfc: úmido, verão frio", "#32c800"),
    (12, "Cwa: inverno seco, verão quente", "#96ff96"),
    (13, "Cwb: inverno seco, verão ameno", "#64c864"),
    (14, "Cwc: inverno seco, verão frio", "#329632"),
    (15, "Csa: verão seco e quente", "#ffff00"),
    (16, "Csb: verão seco e ameno", "#c8c800"),
    (17, "Csc: verão seco e frio", "#969600"),
    (18, "Dfa: continental úmido, verão quente", "#00ffff"),
    (19, "Dfb: continental úmido, verão ameno", "#37c8ff"),
    (20, "Dfc: continental úmido, verão frio", "#007d7d"),
    (21, "Dfd: continental úmido, inverno muito frio", "#00465f"),
    (22, "Dsa: continental, verão seco e quente", "#ff00ff"),
    (23, "Dsb: continental, verão seco e ameno", "#c800c8"),
    (24, "Dsc: continental, verão seco e frio", "#963296"),
    (25, "Dsd: continental, verão seco, inverno muito frio", "#966496"),
    (26, "Dwa: continental, inverno seco, verão quente", "#abb1ff"),
    (27, "Dwb: continental, inverno seco, verão ameno", "#5a77db"),
    (28, "Dwc: continental, inverno seco, verão frio", "#4c51b5"),
    (29, "Dwd: continental, inverno seco e muito frio", "#320087"),
    (30, "ET: tundra", "#b2b2b2"),
    (31, "EF: gelo permanente", "#666666"),
];

/// A qualidade do solo para a agricultura, a 30″.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualidade {
    /// A qualidade que mais limita (a classe).
    Limitante,
    /// Uma das sete qualidades (SQ1 a SQ7), de 0 a 1.
    Sq(u8),
}

/// As sete qualidades: o valor do parâmetro e o nome.
pub const QUALIDADES: [(&str, &str); 7] = [
    ("nutrientes", "Disponibilidade de nutrientes"),
    ("retencao", "Retenção de nutrientes"),
    ("enraizamento", "Condições de enraizamento"),
    ("oxigenio", "Oxigênio para as raízes"),
    ("sais", "Sais e sódio"),
    ("cal-gesso", "Calcário e gesso"),
    ("trabalhabilidade", "Trabalhabilidade"),
];

impl Qualidade {
    pub fn ler(t: &str) -> Option<Qualidade> {
        let t = t.trim();
        if t == "limitante" {
            return Some(Qualidade::Limitante);
        }
        QUALIDADES.iter().position(|(v, _)| *v == t).map(|i| Qualidade::Sq(i as u8 + 1))
    }

    pub fn valor(self) -> &'static str {
        match self {
            Qualidade::Limitante => "limitante",
            Qualidade::Sq(n) => QUALIDADES[usize::from(n) - 1].0,
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Qualidade::Limitante => "Qualidade do solo que mais limita",
            Qualidade::Sq(n) => QUALIDADES[usize::from(n) - 1].1,
        }
    }

    /// O endereço, com o insumo alto ou baixo.
    pub fn url(self, alto: bool) -> String {
        let im = if alto { "HIM" } else { "LIM" };
        match self {
            Qualidade::Limitante => format!("{BUCKET}/SQ-IDX/GAEZ-V5.SQ-IDX.{im}.tif"),
            Qualidade::Sq(n) => format!("{BUCKET}/SQX/GAEZ-V5.SQX.SQ{n}.{im}.tif"),
        }
    }

    /// Os valores que ficam: as classes da qualidade que limita, e as notas de 0 a 1 (as classes 1
    /// a 10; pelo SLD e pelos dados, a 11 é o relevo íngreme, a 12 o permafrost, a 13 a terra sem
    /// informação e a 14 a água: a lista de classes do catálogo da FAO erra essas quatro).
    pub fn faixa(self) -> (f64, f64) {
        match self {
            Qualidade::Limitante => (1.0, 11.0),
            Qualidade::Sq(_) => (1.0, 10.0),
        }
    }

    pub fn camada(self, alto: bool) -> String {
        let insumo = if alto { "insumo alto" } else { "insumo baixo" };
        format!("{PREFIXO}{}, {insumo}{FIM}", self.nome())
    }

    pub fn arquivo(self, alto: bool) -> Arquivo {
        Arquivo { url: self.url(alto), graus: GRAUS_FINO, piramides: PIRAMIDES_SOLO }
    }

    pub fn janela_nome(self, alto: bool, k: i32) -> String {
        format!("{PREFIXO}GAEZ (janela) {} {k}", self.url(alto).rsplit('/').next().unwrap_or_default())
    }

    /// As classes, com os nomes e as cores.
    pub fn classes(self) -> &'static [(u8, &'static str, &'static str)] {
        match self {
            Qualidade::Limitante => &CLASSES_LIMITANTE,
            Qualidade::Sq(_) => &CLASSES_NOTA,
        }
    }
}

/// As classes da qualidade que mais limita. A FAO chama a 2 de retenção de nutrientes (SQ2), mas,
/// em janelas de 1° em MT, BA, RS, SP, RR, PE, AM e no Pantanal, ela sai em todos os pixels (70 mil
/// com insumo alto, 92 mil com baixo) em que a menor nota é a da disponibilidade (SQ1), e o SQ2
/// nunca é a menor sozinho: o nome aqui é o dos dados. As classes 3, 4, 5 e 7 batem com o SQ3, o
/// SQ4, o SQ5 e o SQ7.
pub const CLASSES_LIMITANTE: [(u8, &str, &str); 11] = [
    (1, "Sem limitação, ou leve", "#1a9850"),
    (2, "Disponibilidade de nutrientes", "#fdae61"),
    (3, "Condições de enraizamento", "#8c510a"),
    (4, "Oxigênio (drenagem)", "#4575b4"),
    (5, "Sais e sódio", "#f46d43"),
    (6, "Calcário e gesso", "#e7e1a1"),
    (7, "Trabalhabilidade", "#bf812d"),
    (8, "Relevo íngreme", "#8e8e8e"),
    (9, "Permafrost ou geleira", "#e0f3f8"),
    (10, "Unidade diversa, sem informação", "#d9d9d9"),
    (11, "Água", "#6baed6"),
];

/// As notas de uma qualidade, de 0 (a pior) a 1 (sem limitação), em classes de 0,1.
pub const CLASSES_NOTA: [(u8, &str, &str); 10] = [
    (1, "0,0 a 0,1", "#a50026"),
    (2, "0,1 a 0,2", "#d73027"),
    (3, "0,2 a 0,3", "#f46d43"),
    (4, "0,3 a 0,4", "#fdae61"),
    (5, "0,4 a 0,5", "#fee08b"),
    (6, "0,5 a 0,6", "#d9ef8b"),
    (7, "0,6 a 0,7", "#a6d96a"),
    (8, "0,7 a 0,8", "#66bd63"),
    (9, "0,8 a 0,9", "#1a9850"),
    (10, "0,9 a 1,0", "#006837"),
];

/// O estilo de um raster de classes (paleta com os nomes), no formato do QGIS que o
/// `style.importQgis` lê.
pub fn qml(classes: &[(u8, &str, &str)]) -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (v, nome, cor) in classes {
        let nome = nome.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
        q.push_str(&format!(r#"<paletteEntry value="{v}" color="{cor}" alpha="255" label="{nome}"/>"#));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// A chave das classes, no aviso ("1 muito alta, 2 alta…"): a legenda do RustGIS pode mostrar só
/// os números.
pub fn chave(classes: &[(u8, &str, &str)]) -> String {
    classes.iter().map(|(v, n, _)| format!("{v} {}", n.split(" (").next().unwrap_or(n).to_lowercase())).collect::<Vec<_>>().join(", ")
}

/// A chave curta das classes de nome com sigla ("1 Af, 2 Am…"), no aviso.
pub fn siglas(classes: &[(u8, &str, &str)]) -> String {
    classes.iter().map(|(v, n, _)| format!("{v} {}", n.split(':').next().unwrap_or(n))).collect::<Vec<_>>().join(", ")
}

/// O nome da camada das classes de um raster do GAEZ (polígonos logo abaixo dele, com o nome de
/// cada classe): o do raster sem o prefixo, que é o título das classes na legenda do layout.
pub fn nome_das_classes(raster: &str) -> String {
    raster.trim_start_matches(PREFIXO).to_string()
}

/// Os rasters de classes do GAEZ e do GLWD ([`crate::glwd`]) que têm a camada das classes no mapa: a legenda do layout mostra
/// a camada das classes, com os nomes, e não os códigos do raster.
pub fn rasters_com_classes(nomes: &[String]) -> Vec<String> {
    nomes
        .iter()
        .filter(|n| !n.starts_with(PREFIXO) && (comando_da_camada(n).is_some() || crate::glwd::da_camada(n).is_some()))
        .map(|n| format!("{PREFIXO}{n}"))
        .filter(|r| nomes.contains(r))
        .collect()
}

/// A expressão do `edit.calculateField` que dá ao campo `classe` o nome da classe de `VALUE`.
pub fn expressao_das_classes(classes: &[(u8, &str, &str)]) -> String {
    let casos: String = classes.iter().map(|(v, nome, _)| format!(" WHEN VALUE = {v} THEN '{}'", nome.replace('\'', "''"))).collect();
    format!("CASE{casos} ELSE '' END")
}

/// O estilo da camada das classes (polígonos, campo `classe`), no formato do `style.add`: a cor de
/// cada classe, sem borda, na ordem da tabela.
pub fn estilo_das_classes(nome: &str, classes: &[(u8, &str, &str)]) -> String {
    let rgba = |h: &str| {
        let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        json!([c(1), c(3), c(5), 255])
    };
    let classes: Vec<Value> = classes
        .iter()
        .map(|(_, n, cor)| json!([n, {"fill": rgba(cor), "stroke": [0, 0, 0, 0], "stroke_width": 0.0, "size": 0.0, "marker": "Circle"}]))
        .collect();
    let nada = json!({"fill": [0, 0, 0, 0], "stroke": [0, 0, 0, 0], "stroke_width": 0.0, "size": 0.0, "marker": "Circle"});
    json!([{"name": nome, "geometry": "Polygon",
        "renderer": {"Unique": {"field": "classe", "classes": classes, "other": nada, "ramp": "Harbour"}},
        "labels": {"enabled": false, "field": "classe", "size": 7.5, "color": [59, 50, 38, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
        "transparency": 0.0}])
    .to_string()
}

/// O comando que traz uma camada do GAEZ (o raster, com o prefixo, ou a camada das classes).
pub fn comando_da_camada(nome: &str) -> Option<&'static str> {
    let n = nome.strip_prefix(PREFIXO).unwrap_or(nome).strip_suffix(FIM)?;
    if Medida::TODAS.iter().any(|m| n.starts_with(&format!("{} de ", m.nome()))) {
        Some("gaez-aptidao")
    } else if Indicador::TODOS.iter().any(|i| n.starts_with(&format!("{}, ", i.nome()))) {
        Some("gaez-clima")
    } else if n.ends_with(", insumo alto") || n.ends_with(", insumo baixo") {
        Some("gaez-qualidade-solo")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soja() -> Aptidao {
        Aptidao {
            cultura: cultura("soja").unwrap(),
            medida: Medida::Rendimento,
            manejo: Manejo::SequeiroAlto,
            periodo: Periodo::P2001,
            cenario: Cenario::Ssp370,
        }
    }

    #[test]
    fn os_enderecos_da_aptidao() {
        assert_eq!(
            soja().url(),
            "https://storage.googleapis.com/fao-gismgr-gaez-v5-data/DATA/GAEZ-V5/MAPSET/RES05-YLX30AS/GAEZ-V5.RES05-YLX30AS.HP0120.AGERA5.HIST.SOY.HRLM.tif"
        );
        let futuro = Aptidao { medida: Medida::Classe, periodo: Periodo::F2041, ..soja() };
        assert!(futuro.url().ends_with("/RES05-SIX/GAEZ-V5.RES05-SIX.FP4160.ENSEMBLE.SSP370.SOY.HRLM.tif"));
        assert!(!futuro.fino());
        assert_eq!(futuro.arquivo().graus, GRAUS_GROSSO);
        let cafe = Aptidao {
            cultura: cultura("COF").unwrap(),
            medida: Medida::Classe,
            manejo: Manejo::SequeiroBaixo,
            periodo: Periodo::P1981,
            ..soja()
        };
        assert!(cafe.url().ends_with("/RES05-SIX30AS/GAEZ-V5.RES05-SIX30AS.HP8100.AGERA5.HIST.COF.LRLM.tif"));
        assert!(cultura("eucalipto").unwrap_err().contains("soja, milho"));
    }

    #[test]
    fn os_nomes_e_os_comandos() {
        assert_eq!(soja().camada(), "BrasilData: Rendimento atingível de soja, sequeiro, insumo alto, 2001–2020 (GAEZ v5)");
        let f = Aptidao { periodo: Periodo::F2081, cenario: Cenario::Ssp585, ..soja() };
        assert_eq!(f.camada(), "BrasilData: Rendimento atingível de soja, sequeiro, insumo alto, 2081–2100, SSP5-8.5 (GAEZ v5)");
        for m in Medida::TODAS {
            assert_eq!(comando_da_camada(&Aptidao { medida: m, ..soja() }.camada()), Some("gaez-aptidao"));
            assert_eq!(Medida::ler(m.valor()), Some(m));
        }
        for i in Indicador::TODOS {
            assert_eq!(comando_da_camada(&i.camada(Periodo::P2001)), Some("gaez-clima"));
            assert_eq!(Indicador::ler(i.valor()), Some(i));
            let (a, b) = i.escala();
            assert!(a < b && i.faixa().0 <= a && b <= i.faixa().1);
        }
        for q in [Qualidade::Limitante, Qualidade::Sq(1), Qualidade::Sq(7)] {
            assert_eq!(comando_da_camada(&q.camada(true)), Some("gaez-qualidade-solo"));
            assert_eq!(Qualidade::ler(q.valor()), Some(q));
        }
        assert_eq!(comando_da_camada("BrasilData: Aptidão agrícola (Embrapa)"), None);
    }

    #[test]
    fn os_enderecos_do_clima_e_do_solo() {
        assert!(Indicador::Koppen.url(Periodo::P2001).ends_with("/RES01-KG3/GAEZ-V5.RES01-KG3.HP0120.AGERA5.HIST.tif"));
        assert!(Indicador::DiasGeada.url(Periodo::P1981).ends_with("/RES01-N00/GAEZ-V5.RES01-N00.HP8100.AGERA5.HIST.tif"));
        assert!(Qualidade::Limitante.url(true).ends_with("/SQ-IDX/GAEZ-V5.SQ-IDX.HIM.tif"));
        assert!(Qualidade::Sq(2).url(false).ends_with("/SQX/GAEZ-V5.SQX.SQ2.LIM.tif"));
    }

    #[test]
    fn as_classes() {
        for cs in [&CLASSES_APTIDAO[..], &CLASSES_KOPPEN[..], &CLASSES_LIMITANTE[..], &CLASSES_NOTA[..]] {
            assert!(cs.iter().enumerate().all(|(i, (v, _, cor))| usize::from(*v) == i + 1 && cor.len() == 7));
        }
        assert_eq!(f64::from(CLASSES_KOPPEN.len() as u8), Indicador::Koppen.faixa().1);
        let q = qml(&CLASSES_APTIDAO);
        assert!(q.contains(r##"<paletteEntry value="1" color="#00612e" alpha="255" label="Muito alta (índice acima de 85)"/>"##));
        assert!(chave(&CLASSES_APTIDAO).starts_with("1 muito alta, 2 alta, 3 boa"));
        assert!(siglas(&CLASSES_KOPPEN).starts_with("1 Af, 2 Am, 3 As, 4 Aw, 5 BWh"));
        assert!(siglas(&CLASSES_KOPPEN).contains("12 Cwa, 13 Cwb"));
    }

    #[test]
    fn o_que_a_fao_nao_tem() {
        let pedir = |c: &str, manejo: Manejo, periodo: Periodo| Aptidao { cultura: cultura(c).unwrap(), manejo, periodo, ..soja() };
        // O que existe.
        assert_eq!(pedir("soja", Manejo::SequeiroBaixo, Periodo::P2001).indisponivel(), None);
        assert_eq!(pedir("soja", Manejo::IrrigadoAlto, Periodo::F2081).indisponivel(), None);
        assert_eq!(pedir("pastagem", Manejo::SequeiroBaixo, Periodo::P1981).indisponivel(), None);
        assert_eq!(pedir("braquiaria", Manejo::SequeiroAlto, Periodo::F2041).indisponivel(), None);
        // O que não existe.
        assert!(pedir("soja", Manejo::SequeiroBaixo, Periodo::F2021).indisponivel().unwrap().contains("só tem o insumo alto"));
        assert!(pedir("cafe", Manejo::IrrigadoBaixo, Periodo::F2061).indisponivel().is_some());
        assert!(pedir("pastagem", Manejo::SequeiroAlto, Periodo::F2041).indisponivel().unwrap().contains("pastagem"));
        assert_eq!(
            pedir("macauba", Manejo::SequeiroBaixo, Periodo::P2001).indisponivel().unwrap(),
            "o GAEZ v5 não tem o insumo baixo para a macaúba: use o manejo sequeiro-alto ou irrigado-alto"
        );
        assert!(pedir("braquiaria", Manejo::IrrigadoBaixo, Periodo::P1981).indisponivel().is_some());
    }

    #[test]
    fn as_licencas_e_a_camada_das_classes() {
        assert!(licenca("gaez-aptidao").starts_with("CC BY-NC-SA 4.0"));
        assert_eq!(licenca("gaez-clima"), LICENCA);
        let raster = Indicador::Koppen.camada(Periodo::P2001);
        let classes = nome_das_classes(&raster);
        assert_eq!(classes, "Clima de Köppen-Geiger, 2001–2020 (GAEZ v5)");
        assert_eq!(comando_da_camada(&classes), Some("gaez-clima"));
        assert_eq!(rasters_com_classes(&[raster.clone(), classes.clone(), "Outra".into()]), vec![raster.clone()]);
        assert!(rasters_com_classes(&[classes]).is_empty());
        let umidas = crate::glwd::Celulas::Maioria.camada();
        assert_eq!(rasters_com_classes(&[umidas.clone(), nome_das_classes(&umidas)]), vec![umidas]);
        let e = expressao_das_classes(&CLASSES_KOPPEN);
        assert!(e.starts_with("CASE WHEN VALUE = 1 THEN 'Af: tropical úmido'") && e.ends_with(" ELSE '' END"));
        let s: Value = serde_json::from_str(&estilo_das_classes("x", &CLASSES_APTIDAO)).unwrap();
        assert_eq!(s[0]["renderer"]["Unique"]["classes"][0][0], "Muito alta (índice acima de 85)");
        assert_eq!(s[0]["renderer"]["Unique"]["classes"][0][1]["fill"], json!([0, 97, 46, 255]));
        assert_eq!(Qualidade::Limitante.arquivo(true).piramides, 7);
        assert_eq!(soja().arquivo().piramides, 8);
    }
}
