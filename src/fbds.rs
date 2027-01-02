//! A hidrografia em alta resolução da FBDS (Fundação Brasileira para o Desenvolvimento
//! Sustentável), do Mapeamento em Alta Resolução dos Biomas Brasileiros, por município.
//!
//! - **De onde:** o repositório público `geo.fbds.org.br` (um h5ai), sem login, com os shapefiles
//!   soltos de cada município em `{UF}/{PASTA}/HIDROGRAFIA/{UF}_{código}_RIOS_SIMPLES.shp` (e
//!   `_RIOS_DUPLOS`, `_MASSAS_DAGUA`, `_NASCENTES`) e as APPs ripárias em `{UF}/{PASTA}/APP/`
//!   (`_APP`, e `_APP_USO`, a APP cortada pelo uso do solo). A pasta tem o nome do município, não o
//!   código ([`pasta`]); os arquivos, o código. Cada arquivo está no UTM SIRGAS 2000 do fuso do
//!   município, e o RustGIS 0.8.0 lê um `.shp` pelo endereço, com o `.dbf`, o `.shx` e o `.prj` ao
//!   lado (conferido em 29/11/2026: 932 trechos de rio em Viçosa).
//! - **O dado:** a escala é 1:25.000, das imagens RapidEye (5 m) de 2013 em diante, vetorizadas;
//!   rios de margem simples (linhas, com `COMP_KM`), de margem dupla (polígonos dos rios com mais de
//!   10 m), massas d'água (naturais e artificiais), nascentes (pontos) e a APP de cada um (faixa de
//!   30, 50 ou 100 m, `APP_M`). Os `.dbf` dizem UTF-8 no `.cpg`, mas estão em Latin-1; o RustGIS
//!   lê os acentos certo.
//! - **Cobertura:** os 26 estados e o DF, menos 101 municípios sem mapeamento (94 do Pampa, no
//!   RS, 6 do Pantanal, em MS e MT, e Fernando de Noronha): o `fbds.csv`, de
//!   `scripts/baixar_fbds.py`.
//! - **App web:** o servidor não manda o cabeçalho CORS, e o navegador recusa os arquivos: lá,
//!   só a reserva de MG.
//! - **Licença:** os metadados da FBDS dizem "Restrições legais: irrestrito"; cite a FBDS.
//! - **Reserva em MG:** a IDE-Sisema (Semad/MG) publica a mesma hidrografia da FBDS no WFS dela,
//!   só de Minas Gerais e sem as APPs: os rios de margem simples numa camada por circunscrição
//!   hidrográfica ([`CHS`]), e os de margem dupla, as massas d'água e as nascentes do estado inteiro,
//!   com os campos em minúsculas (`comp_km`, `area_ha`). Ela libera o navegador (CORS `*`). O
//!   comando a usa quando o geo.fbds.org.br não responde, e no app web (conferido em 29/11/2026:
//!   1.778 trechos, 216 rios duplos, 56 massas d'água e 715 nascentes no retângulo de Viçosa).

use std::sync::OnceLock;

use crate::PREFIXO;

/// O endereço do repositório.
pub const BASE: &str = "https://geo.fbds.org.br";

pub const CITACAO: &str = "FBDS, Fundação Brasileira para o Desenvolvimento Sustentável: Mapeamento em Alta Resolução dos Biomas Brasileiros, hidrografia e APPs ripárias, escala 1:25.000 (geo.fbds.org.br, 2013 a 2023)";

pub const LICENCA: &str = "uso irrestrito (metadados da FBDS), com a citação da fonte";

/// O WFS da IDE-Sisema, a reserva em MG.
pub const SISEMA: &str = "https://geoserver.meioambiente.mg.gov.br/wfs";

pub const CITACAO_SISEMA: &str = "FBDS, Fundação Brasileira para o Desenvolvimento Sustentável: Mapeamento em Alta Resolução dos Biomas Brasileiros, hidrografia, escala 1:25.000, pela IDE-Sisema (Semad/MG)";

/// As camadas dos rios de margem simples da IDE-Sisema, uma por circunscrição hidrográfica de MG
/// (`IDE:ide_240901_{ch}_hidrografia_fbds_lin`), com o retângulo de cada uma em graus (o das
/// capacidades do WFS, com 0,01° de folga).
pub const CHS: &[(&str, [f64; 4])] = &[
    ("bu1", [-40.386, -16.688, -40.096, -16.422]),
    ("do1", [-43.837, -21.198, -42.095, -19.472]),
    ("do2", [-43.710, -20.258, -42.499, -19.332]),
    ("do3", [-43.702, -19.698, -42.364, -18.374]),
    ("do4", [-43.356, -19.526, -40.899, -17.743]),
    ("do5", [-42.515, -20.032, -41.292, -18.828]),
    ("do6", [-42.221, -20.524, -41.022, -19.228]),
    ("gd1", [-45.009, -22.389, -43.877, -21.132]),
    ("gd2", [-45.400, -21.650, -43.575, -20.575]),
    ("gd3", [-46.692, -22.118, -45.040, -20.320]),
    ("gd4", [-45.651, -22.483, -44.654, -21.328]),
    ("gd5", [-46.381, -22.888, -45.009, -21.487]),
    ("gd6", [-47.094, -22.712, -46.036, -21.102]),
    ("gd7", [-47.312, -21.225, -46.188, -20.040]),
    ("gd8", [-51.031, -20.402, -47.151, -19.393]),
    ("ib1", [-42.095, -20.809, -41.789, -20.389]),
    ("in1", [-40.911, -17.336, -40.427, -16.775]),
    ("ip1", [-41.598, -20.218, -41.406, -20.166]),
    ("iu1", [-40.490, -17.989, -40.213, -17.846]),
    ("jq1", [-43.822, -18.632, -42.246, -15.814]),
    ("jq2", [-43.464, -18.346, -41.723, -16.738]),
    ("jq3", [-42.533, -17.371, -39.844, -15.631]),
    ("ju1", [-40.721, -16.913, -40.235, -16.638]),
    ("mu1", [-42.077, -18.054, -40.177, -16.793]),
    ("pa1", [-42.829, -16.065, -41.315, -14.971]),
    ("pe1", [-40.284, -17.881, -40.165, -17.761]),
    ("pj1", [-46.492, -22.933, -45.837, -22.598]),
    ("pn1", [-49.142, -19.306, -46.121, -16.775]),
    ("pn2", [-48.663, -20.184, -46.046, -18.517]),
    ("pn3", [-51.072, -20.100, -47.881, -18.366]),
    ("ps1", [-44.686, -22.394, -42.740, -21.452]),
    ("ps2", [-43.777, -21.932, -41.910, -20.417]),
    ("sf1", [-46.686, -20.619, -45.119, -19.134]),
    ("sf10", [-44.294, -17.087, -42.502, -14.540]),
    ("sf2", [-45.402, -20.820, -44.210, -19.194]),
    ("sf3", [-44.910, -20.950, -43.623, -18.694]),
    ("sf4", [-46.325, -19.769, -44.720, -17.831]),
    ("sf5", [-44.896, -20.474, -43.447, -17.157]),
    ("sf6", [-45.466, -18.368, -43.700, -16.049]),
    ("sf7", [-47.370, -18.649, -45.058, -15.863]),
    ("sf8", [-46.958, -16.745, -45.022, -14.692]),
    ("sf9", [-46.084, -16.176, -43.671, -14.216]),
    ("sm1", [-41.729, -18.881, -40.756, -17.884]),
];

/// As camadas da IDE-Sisema com a camada `c` que cruzam o retângulo `area`; vazio se a IDE-Sisema
/// não tem a camada (as APPs).
pub fn camadas_do_sisema(c: Camada, area: [f64; 4]) -> Vec<String> {
    let cruza = |r: &[f64; 4]| r[0] <= area[2] && r[2] >= area[0] && r[1] <= area[3] && r[3] >= area[1];
    match c {
        Camada::RiosSimples => {
            CHS.iter().filter(|(_, r)| cruza(r)).map(|(ch, _)| format!("IDE:ide_240901_{ch}_hidrografia_fbds_lin")).collect()
        }
        Camada::RiosDuplos => vec!["IDE:ide_240902_mg_rios_duplos_fbds_pol".into()],
        Camada::Massas => vec!["IDE:ide_240904_mg_massas_dagua_fbds_pol".into()],
        Camada::Nascentes => vec!["IDE:ide_240903_mg_nascentes_fbds_pto".into()],
        Camada::App | Camada::AppUso => Vec::new(),
    }
}

/// O GeoJSON das feições da camada `camada` da IDE-Sisema no retângulo `area` (em graus).
pub fn url_do_sisema(camada: &str, area: [f64; 4]) -> String {
    format!(
        "{SISEMA}?service=WFS&version=2.0.0&request=GetFeature&typeNames={camada}&outputFormat=application/json&srsName=EPSG:4326&bbox={:.5},{:.5},{:.5},{:.5},EPSG:4326",
        area[0], area[1], area[2], area[3]
    )
}

/// O pedido que conta as feições da camada `camada` da IDE-Sisema no retângulo `area`.
pub fn url_de_contagem_sisema(camada: &str, area: [f64; 4]) -> String {
    format!(
        "{SISEMA}?service=WFS&version=2.0.0&request=GetFeature&typeNames={camada}&resultType=hits&bbox={:.5},{:.5},{:.5},{:.5},EPSG:4326",
        area[0], area[1], area[2], area[3]
    )
}

/// O máximo de municípios num pedido: cada camada de cada município é um download (de quatro a
/// cinco arquivos), e uma área grande passaria do tempo de uma chamada. Muitos pedidos seguidos
/// também fazem o servidor da FBDS recusar o endereço por um tempo (de 29/11/2026, depois de uns
/// 120 pedidos em 10 minutos).
pub const MAX_MUNICIPIOS: usize = 20;

/// Uma camada do mapeamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camada {
    RiosSimples,
    RiosDuplos,
    Massas,
    Nascentes,
    App,
    AppUso,
}

impl Camada {
    pub const TODAS: [Camada; 6] =
        [Camada::RiosSimples, Camada::RiosDuplos, Camada::Massas, Camada::Nascentes, Camada::App, Camada::AppUso];

    /// A pasta e o fim do nome do arquivo.
    fn arquivo(self) -> (&'static str, &'static str) {
        match self {
            Camada::RiosSimples => ("HIDROGRAFIA", "RIOS_SIMPLES"),
            Camada::RiosDuplos => ("HIDROGRAFIA", "RIOS_DUPLOS"),
            Camada::Massas => ("HIDROGRAFIA", "MASSAS_DAGUA"),
            Camada::Nascentes => ("HIDROGRAFIA", "NASCENTES"),
            Camada::App => ("APP", "APP"),
            Camada::AppUso => ("APP", "APP_USO"),
        }
    }

    /// O nome da camada no mapa.
    pub fn nome(self) -> String {
        let o_que = match self {
            Camada::RiosSimples => "Rios de margem simples",
            Camada::RiosDuplos => "Rios de margem dupla",
            Camada::Massas => "Massas d'água",
            Camada::Nascentes => "Nascentes",
            Camada::App => "APP dos cursos d'água e nascentes",
            Camada::AppUso => "Uso do solo na APP",
        };
        format!("{PREFIXO}{o_que} (FBDS)")
    }

    /// O nome da camada no mapa quando ela vem da cópia da IDE-Sisema.
    pub fn nome_pela_reserva(self) -> String {
        format!("{} (FBDS, IDE-Sisema)", self.nome().trim_end_matches(" (FBDS)"))
    }

    /// O que vem em cada feição, para o aviso.
    pub fn campos(self) -> &'static str {
        match self {
            Camada::RiosSimples => "o comprimento em km (COMP_KM)",
            Camada::RiosDuplos | Camada::Massas => "a área em ha (AREA_HA)",
            Camada::Nascentes => "o município (MUNICIPIO)",
            Camada::App => "o tipo de corpo d'água (HIDRO), a largura da faixa em m (APP_M) e a área em ha (AREA_HA)",
            Camada::AppUso => "a classe de uso do solo (CLASSE_USO) e a área em ha (AREA_HA)",
        }
    }

    /// Se a geometria é de linhas, de polígonos ou de pontos, para o estilo.
    pub fn geometria(self) -> Geometria {
        match self {
            Camada::RiosSimples => Geometria::Linha,
            Camada::Nascentes => Geometria::Ponto,
            _ => Geometria::Poligono,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geometria {
    Linha,
    Poligono,
    Ponto,
}

/// O que o comando traz: a hidrografia inteira (as quatro camadas) ou uma camada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escolha {
    Hidrografia,
    Uma(Camada),
}

impl Escolha {
    pub fn ler(v: Option<&str>) -> Result<Escolha, String> {
        Ok(match v.map(str::trim).unwrap_or("hidrografia") {
            "" | "hidrografia" => Escolha::Hidrografia,
            "rios-simples" => Escolha::Uma(Camada::RiosSimples),
            "rios-duplos" => Escolha::Uma(Camada::RiosDuplos),
            "massas" => Escolha::Uma(Camada::Massas),
            "nascentes" => Escolha::Uma(Camada::Nascentes),
            "app" => Escolha::Uma(Camada::App),
            "app-uso" => Escolha::Uma(Camada::AppUso),
            o => {
                return Err(format!("a camada é hidrografia, rios-simples, rios-duplos, massas, nascentes, app ou app-uso, não '{o}'"));
            }
        })
    }

    /// As camadas, na ordem em que entram no mapa: as de baixo primeiro (polígonos, linhas, pontos).
    pub fn camadas(self) -> Vec<Camada> {
        match self {
            Escolha::Hidrografia => vec![Camada::Massas, Camada::RiosDuplos, Camada::RiosSimples, Camada::Nascentes],
            Escolha::Uma(c) => vec![c],
        }
    }
}

/// A cor dos rios e das bordas da água: um azul médio, que se vê no fundo claro dos mapas (e não
/// some num fundo azul, que o layout do plugin não usa).
pub const AZUL: &str = "#1f78b4";
/// O preenchimento das massas d'água e dos rios de margem dupla.
pub const AZUL_CLARO: &str = "#a6cee3";
/// O azul-escuro das nascentes.
pub const AZUL_ESCURO: &str = "#08306b";
/// O verde da APP, translúcido.
pub const VERDE_APP: &str = "#33a02c66";

/// As cores das classes de uso do solo na APP: `(classe, cor)`, com o nome do `.dbf`.
pub const CLASSES_USO: &[(&str, &str)] = &[
    ("formação florestal", "#1b7837"),
    ("formação não florestal", "#a6d96a"),
    ("silvicultura", "#b2abd2"),
    ("área antropizada", "#f6e8c3"),
    ("área edificada", "#d6604d"),
    ("água", "#4393c3"),
    ("outros", "#bababa"),
];

/// As exceções à regra do nome da pasta (`fbds.csv`): o código e a pasta, vazia num município sem
/// mapeamento.
const CSV: &str = include_str!("../fbds.csv");

fn excecoes() -> &'static [(&'static str, &'static str)] {
    static E: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    E.get_or_init(|| CSV.lines().skip(1).filter_map(|l| l.split_once(',')).collect())
}

/// A pasta pela regra da FBDS: o nome em maiúsculas, sem acentos nem apóstrofos, com `_` no lugar
/// dos espaços e hífens ("Pingo d'Água" → `PINGO_DAGUA`).
pub fn pasta_pela_regra(nome: &str) -> String {
    crate::municipios::dobrar(nome)
        .chars()
        .filter(|c| *c != '\'')
        .map(|c| if c == ' ' || c == '-' { '_' } else { c.to_ascii_uppercase() })
        .collect()
}

/// A pasta do município `codigo`, de nome `nome`; `None` se ele não foi mapeado.
pub fn pasta(codigo: &str, nome: &str) -> Option<String> {
    match excecoes().iter().find(|(c, _)| *c == codigo) {
        Some((_, "")) => None,
        Some((_, p)) => Some((*p).to_string()),
        None => Some(pasta_pela_regra(nome)),
    }
}

/// O endereço do `.shp` da camada `c` do município `codigo` da UF `uf`, na pasta `pasta`.
pub fn url(uf: &str, pasta: &str, codigo: &str, c: Camada) -> String {
    let (sub, fim) = c.arquivo();
    let uf = uf.to_ascii_uppercase();
    format!("{BASE}/{uf}/{}/{sub}/{uf}_{codigo}_{fim}.shp", codificar(pasta))
}

/// Se o erro de um pedido diz que o servidor não tem o arquivo: o município não tem a camada. Só o
/// status 404 conta: um "host not found" é falha de rede, e o erro traz o endereço, e o código de um município pode ter "404" (o de Blumenau é 4202404).
pub fn sem_o_arquivo(erro: &str) -> bool {
    ["status: 404", "HTTP 404"].iter().any(|s| erro.contains(s))
}

/// O nome, no mapa, do arquivo da camada `c` do município `codigo`.
pub fn parte(c: Camada, codigo: &str) -> String {
    format!("{} ({codigo}, sem recorte)", c.nome())
}

/// As partes sem recorte da camada `c`, de qualquer das duas fontes, que estão no mapa (`nomes`) e
/// não são das que o comando usa agora (`em_uso`).
pub fn sobras(c: Camada, nomes: &[String], em_uso: &[String]) -> Vec<String> {
    let inicios = [format!("{} (", c.nome()), format!("{} (", c.nome_pela_reserva())];
    let sobra = |n: &&String| n.ends_with("sem recorte)") && inicios.iter().any(|i| n.starts_with(i)) && !em_uso.contains(n);
    nomes.iter().filter(sobra).cloned().collect()
}

/// `t` pronto para um caminho de URL: o que não é letra, número, `_` ou `-` vai em `%XX`.
fn codificar(t: &str) -> String {
    let mut s = String::new();
    for b in t.bytes() {
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

/// A camada `nome`, se é da FBDS (do servidor dela ou da cópia da IDE-Sisema).
pub fn da_camada(nome: &str) -> Option<Camada> {
    Camada::TODAS.into_iter().find(|c| c.nome() == nome || c.nome_pela_reserva() == nome)
}

/// Se a camada `nome` veio da cópia da IDE-Sisema.
pub fn pela_reserva(nome: &str) -> bool {
    nome.ends_with(" (FBDS, IDE-Sisema)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolhas_e_camadas() {
        assert_eq!(Escolha::ler(None), Ok(Escolha::Hidrografia));
        assert_eq!(Escolha::ler(Some("app-uso")), Ok(Escolha::Uma(Camada::AppUso)));
        assert!(Escolha::ler(Some("solos")).is_err());
        assert_eq!(Escolha::Hidrografia.camadas().len(), 4);
        for c in Camada::TODAS {
            assert_eq!(da_camada(&c.nome()), Some(c));
        }
        assert_eq!(Camada::Massas.nome(), "BrasilData: Massas d'água (FBDS)");
        assert_eq!(Camada::Massas.nome_pela_reserva(), "BrasilData: Massas d'água (FBDS, IDE-Sisema)");
        assert_eq!(da_camada("BrasilData: Nascentes (FBDS, IDE-Sisema)"), Some(Camada::Nascentes));
        assert!(pela_reserva("BrasilData: Nascentes (FBDS, IDE-Sisema)") && !pela_reserva("BrasilData: Nascentes (FBDS)"));
    }

    #[test]
    fn reserva_da_ide_sisema() {
        // Viçosa fica na circunscrição do rio Piranga (DO1).
        let vicosa = [-43.0, -20.84, -42.76, -20.64];
        let rios = camadas_do_sisema(Camada::RiosSimples, vicosa);
        assert!(rios.contains(&"IDE:ide_240901_do1_hidrografia_fbds_lin".to_string()), "{rios:?}");
        assert!(rios.len() < 5, "{rios:?}");
        assert!(camadas_do_sisema(Camada::App, vicosa).is_empty());
        assert_eq!(camadas_do_sisema(Camada::Nascentes, vicosa), ["IDE:ide_240903_mg_nascentes_fbds_pto"]);
        assert!(url_do_sisema("IDE:x", vicosa).ends_with("&bbox=-43.00000,-20.84000,-42.76000,-20.64000,EPSG:4326"));
    }

    #[test]
    fn so_o_status_diz_que_falta_o_arquivo() {
        let u = url("MG", "VICOSA", "3171303", Camada::Nascentes);
        assert!(sem_o_arquivo(&format!("{u}: http status: 404")));
        assert!(sem_o_arquivo(&format!("{u}: HTTP 404")));
        let com_404 = url("SC", "BLUMENAU", "4202404", Camada::Nascentes);
        assert!(com_404.contains("404"));
        assert!(!sem_o_arquivo(&format!("{com_404}: http status: 503")));
        assert!(!sem_o_arquivo(&format!("{com_404}: timeout")));
        assert!(!sem_o_arquivo(&format!("{u}: host not found")));
    }

    #[test]
    fn sobras_sao_as_partes_que_o_comando_nao_usa() {
        let c = Camada::Massas;
        let (usada, outra) = (parte(c, "3171303"), parte(c, "4202404"));
        let da_reserva = format!("{} (ide_240904, -43 -21 -42 -20, sem recorte)", c.nome_pela_reserva());
        let nomes =
            [usada.clone(), outra.clone(), da_reserva.clone(), c.nome(), c.nome_pela_reserva(), parte(Camada::Nascentes, "4202404")];
        assert_eq!(sobras(c, &nomes, &[usada]), [outra, da_reserva]);
    }

    #[test]
    fn pastas_e_enderecos() {
        assert_eq!(pasta_pela_regra("Viçosa"), "VICOSA");
        assert_eq!(pasta_pela_regra("Pingo d'Água"), "PINGO_DAGUA");
        assert_eq!(pasta_pela_regra("Olhos-d'Água"), "OLHOS_DAGUA");
        assert_eq!(pasta_pela_regra("São João del Rei"), "SAO_JOAO_DEL_REI");
        assert_eq!(pasta("3171303", "Viçosa").as_deref(), Some("VICOSA"));
        // A grafia antiga, e um município do Pampa sem mapeamento.
        assert_eq!(pasta("3165206", "São Tomé das Letras").as_deref(), Some("SAO_THOME_DAS_LETRAS"));
        assert_eq!(pasta("4300034", "Aceguá"), None);
        assert_eq!(
            url("mg", "VICOSA", "3171303", Camada::RiosSimples),
            "https://geo.fbds.org.br/MG/VICOSA/HIDROGRAFIA/MG_3171303_RIOS_SIMPLES.shp"
        );
        assert_eq!(url("SE", "FEIRA NOVA", "2802205", Camada::App), "https://geo.fbds.org.br/SE/FEIRA%20NOVA/APP/SE_2802205_APP.shp");
    }
}
