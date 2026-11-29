//! As propriedades hídricas dos horizontes de solo do HYBRAS (Hydrophysical Database for Brazilian
//! Soils), do Serviço Geológico do Brasil.
//!
//! - **De onde:** o zip do RIGEO (1,65 MB, sem login, com CORS), com quatro planilhas. A tabela
//!   plana é o `HYBRAS_excel_arquivoShape_modif18_7_2019.xlsx` (primeira aba, ALL): 1.075
//!   horizontes de 445 perfis, uma linha por horizonte, com `LongitudeOR` e `LatitudeOR` em graus
//!   (WGS 84). Os valores que faltam são −999.
//! - **O RustGIS lê o zip pelo endereço:** o `layer` escolhe a planilha e o `x`/`y` dão os pontos.
//!   Só um RustGIS depois da 0.8.0 faz isso (opengeos/RustGIS#3062, PR #3167): a 0.8.0 recusa
//!   planilha dentro de um zip. O plugin não redistribui nada: a licença não é declarada.
//! - **O que fica:** os horizontes que contêm a profundidade pedida e têm a propriedade, com as
//!   propriedades hídricas em campos de unidade no nome (sem o −999), os parâmetros de van
//!   Genuchten, a textura, a classe do solo, o ano e a referência do trabalho de origem. Os campos
//!   pessoais da planilha (`name`, `address`, `email`) saem.
//! - **Coordenadas:** o arquivo todo tem só 110 coordenadas distintas: muitos perfis de um estudo
//!   dividem a coordenada do estudo, e 262 dos 1.075 horizontes estão no baricentro do município ou
//!   do estado (campo `coord_origem`). O campo `lugar` junta os horizontes da mesma coordenada, e o
//!   aviso conta os lugares e os horizontes no baricentro.
//! - **A capacidade de campo:** 156 horizontes não têm a água retida a 33 kPa, mas têm a 30 kPa
//!   (70 de SP); ela vale no lugar, e o campo `cc_tensao_kpa` diz qual é.

use serde_json::{Value, json};

use crate::PREFIXO;
use crate::soildata::{Classe, estilo_graduado, expressao_faixas};
pub use crate::soildata::{PROFUNDIDADES, ler_profundidade};

/// O zip do HYBRAS no RIGEO (GeoSGB id 3377, "HYBRAS - Vol1").
pub const URL: &str = "https://rigeo.sgb.gov.br/bitstream/doc/19021/11/hybras_v1_2020.zip";

/// A camada do zip com a tabela plana, como o RustGIS a chama: o nome da planilha sem a extensão e a
/// aba lida (a primeira).
pub const MEMBRO: &str = "HYBRAS_excel_arquivoShape_modif18_7_2019 ALL";

/// A camada com a tabela inteira, que sai depois do recorte.
pub const BRUTO: &str = "BrasilData: HYBRAS do Brasil (sem recorte)";

/// O texto do `params` do `layer.addData` que só um RustGIS com a #3062 tem: as colunas `x` e `y`
/// valem para as planilhas de dentro de um zip.
pub const SINAL_DO_RUSTGIS: &str = "workbook member";

/// A recusa num RustGIS sem a #3062.
pub const SEM_RUSTGIS: &str = "o HYBRAS precisa de um RustGIS que leia as coordenadas de uma planilha dentro de um zip (depois da 0.8.0): a 0.8.0 recusa o zip do RIGEO";

/// O pedido do zip ao `layer.addUrl`: a planilha e as colunas das coordenadas.
pub fn pedido() -> Value {
    json!({"url": URL, "name": BRUTO, "layer": MEMBRO, "x": "LongitudeOR", "y": "LatitudeOR", "crs": "EPSG:4326", "zoom": false})
}

/// A recusa quando o RIGEO falha, no lugar do erro do RustGIS (que, fora do ar, sugere baixar o
/// arquivo pelo Add Data From URL: não adianta).
/// - **Fora do ar ou com erro do servidor** (sem rede, tempo esgotado, HTTP 5xx): tente mais tarde.
/// - **Sem o arquivo** (HTTP 4xx, ou uma página no lugar do zip): o endereço pode ter mudado.
pub fn erro_do_rigeo(erro: &str) -> Option<String> {
    if !erro.contains("rigeo.sgb.gov.br") {
        return None;
    }
    let e = erro.to_ascii_lowercase();
    let tem = |lista: &[&str]| lista.iter().any(|r| e.contains(r));
    let status = status_http(&e);
    if status.is_some_and(|s| s >= 500) || tem(&["timeout", "timed out", "connect", "dns", "unreachable", "refused", "reset"]) {
        Some("o RIGEO do SGB, onde está o HYBRAS, não respondeu; tente mais tarde".into())
    } else if status.is_some_and(|s| (400..500).contains(&s)) || tem(&["not a zip", "html"]) {
        Some(format!("o RIGEO do SGB não entregou o zip do HYBRAS (o endereço pode ter mudado; veja {URL}): {erro}"))
    } else {
        None
    }
}

/// O status HTTP de um erro do RustGIS, nas duas formas dele: "http status: 500" e "HTTP 500" (em
/// minúsculas).
fn status_http(e: &str) -> Option<u16> {
    ["http status: ", "http "].iter().find_map(|marca| {
        let resto = &e[e.find(marca)? + marca.len()..];
        resto.get(..3).filter(|s| s.bytes().all(|b| b.is_ascii_digit())).and_then(|s| s.parse().ok())
    })
}

/// A citação, como o SGB pede (o artigo é de acesso aberto).
pub const CITACAO: &str = "Ottoni, M. V.; Ottoni Filho, T. B.; Schaap, M. G.; Lopes-Assad, M. L. R. C.; Rotunno Filho, O. C. Hydrophysical Database for Brazilian Soils (HYBRAS) and pedotransfer functions for water retention. Vadose Zone Journal 17:170095, 2018, doi:10.2136/vzj2017.05.0095. Dados: Serviço Geológico do Brasil, RIGEO, HYBRAS v1 (2020); cada horizonte vem de um trabalho de origem (campo referencia)";

/// A licença: a planilha não a declara.
pub const LICENCA: &str = "não declarada (o RIGEO: todos os direitos reservados, salvo indicação); use com a citação; o plugin lê o arquivo do RIGEO e não o redistribui";

/// O campo da classe, pelo qual os pontos são coloridos.
pub const CAMPO_CLASSE: &str = "classe";

/// O campo da origem da coordenada.
pub const CAMPO_COORDENADA: &str = "coord_origem";

/// A origem da coordenada dos horizontes postos no centro do município ou do estado.
pub const BARICENTRO: &str = "baricentro do município ou do estado";

/// Os campos da planilha que ficam na camada, além dos calculados.
const FICAM: [&str; 13] = [
    "code",
    "Descrip1",
    "Depth",
    "horizon",
    "top_depth",
    "bot_depth",
    "texture",
    "City",
    "State",
    "SoilType1",
    "SoilType2",
    "WRB/FAO",
    "year",
];

/// Os campos calculados: (nome, coluna da planilha), com o −999 trocado por nada. A água disponível
/// e a capacidade de campo são à parte ([`expressao_agua_disponivel`], [`expressao_cc`]).
const NUMEROS: [(&str, &str); 11] = [
    ("pm_cm3cm3", "TH1.5Mpa"),
    ("ksat_cm_dia", "ksat"),
    ("densidade_gcm3", "bulk_den"),
    ("porosidade_cm3cm3", "porosity"),
    ("argila_pct", "clay"),
    ("silte_pct", "silt"),
    ("areia_pct", "sand"),
    ("vg_theta_s", "dvg_sat"),
    ("vg_theta_r", "dg_res"),
    ("vg_alfa_1cm", "dg_alpha"),
    ("vg_n", "dg_n"),
];

/// O campo da água disponível.
pub const CAMPO_AGUA: &str = "agua_disp_cm3cm3";

/// O campo da capacidade de campo.
pub const CAMPO_CC: &str = "cc_cm3cm3";

/// O campo da tensão da capacidade de campo (33 ou 30 kPa).
pub const CAMPO_TENSAO: &str = "cc_tensao_kpa";

/// O campo que marca os parâmetros de van Genuchten no limite do ajuste.
pub const CAMPO_VG_LIMITE: &str = "vg_no_limite";

/// O campo do lugar: a coordenada, o mesmo texto para os horizontes que a dividem.
pub const CAMPO_LUGAR: &str = "lugar";

/// A água retida a 33 kPa; sem ela, a 30 kPa (156 horizontes só têm esta).
const CC_33: &str = "\"TH0.033Mpa\"";
const CC_30: &str = "\"TH0.03Mpa\"";

/// Os limites do ajuste de van Genuchten do HYBRAS: 89 horizontes têm α = 0,99999 1/cm e 7 têm
/// n = 15. A curva ainda passa pelos pontos medidos, mas o parâmetro não tem sentido físico.
const VG_ALFA_MAX: f64 = 0.99999;
const VG_N_MAX: f64 = 15.0;

/// A propriedade que colore os pontos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Propriedade {
    /// A água disponível: a retida a 33 kPa (ou 30 kPa) menos a retida a 1.500 kPa.
    AguaDisponivel,
    /// A água retida a 33 kPa (0,033 MPa); sem ela, a 30 kPa.
    CapacidadeDeCampo,
    /// A água retida a 1.500 kPa (1,5 MPa).
    PontoDeMurcha,
    /// A condutividade hidráulica saturada.
    Ksat,
    Densidade,
    Porosidade,
}

impl Propriedade {
    /// Todas, na ordem da janela.
    pub const TODAS: [Propriedade; 6] = [
        Propriedade::AguaDisponivel,
        Propriedade::CapacidadeDeCampo,
        Propriedade::PontoDeMurcha,
        Propriedade::Ksat,
        Propriedade::Densidade,
        Propriedade::Porosidade,
    ];

    /// O valor do parâmetro `propriedade`.
    pub fn valor(self) -> &'static str {
        match self {
            Propriedade::AguaDisponivel => "agua-disponivel",
            Propriedade::CapacidadeDeCampo => "capacidade-de-campo",
            Propriedade::PontoDeMurcha => "ponto-de-murcha",
            Propriedade::Ksat => "ksat",
            Propriedade::Densidade => "densidade",
            Propriedade::Porosidade => "porosidade",
        }
    }

    /// A propriedade do parâmetro `propriedade` (sem ele, a água disponível).
    pub fn ler(t: Option<&str>) -> Result<Propriedade, String> {
        let t = t.map(str::trim).unwrap_or("");
        if t.is_empty() {
            return Ok(Propriedade::AguaDisponivel);
        }
        Propriedade::TODAS.into_iter().find(|p| p.valor() == t).ok_or_else(|| {
            let todas: Vec<&str> = Propriedade::TODAS.iter().map(|p| p.valor()).collect();
            format!("propriedade '{t}': use {}", todas.join(", "))
        })
    }

    /// As condições da planilha para o horizonte ter a propriedade: o −999 falta, e a Ksat zero (6
    /// horizontes do PA) não é medida.
    pub fn condicoes(self) -> Vec<String> {
        let cc = format!("({CC_33} >= 0 OR {CC_30} >= 0)");
        match self {
            Propriedade::AguaDisponivel => vec![cc, "\"TH1.5Mpa\" >= 0".into()],
            Propriedade::CapacidadeDeCampo => vec![cc],
            Propriedade::PontoDeMurcha => vec!["\"TH1.5Mpa\" >= 0".into()],
            Propriedade::Ksat => vec!["\"ksat\" > 0".into()],
            Propriedade::Densidade => vec!["\"bulk_den\" >= 0".into()],
            Propriedade::Porosidade => vec!["\"porosity\" >= 0".into()],
        }
    }

    /// O campo calculado da propriedade, com a unidade no nome.
    pub fn campo(self) -> &'static str {
        match self {
            Propriedade::AguaDisponivel => CAMPO_AGUA,
            Propriedade::CapacidadeDeCampo => CAMPO_CC,
            Propriedade::PontoDeMurcha => "pm_cm3cm3",
            Propriedade::Ksat => "ksat_cm_dia",
            Propriedade::Densidade => "densidade_gcm3",
            Propriedade::Porosidade => "porosidade_cm3cm3",
        }
    }

    /// O nome, para a camada e o aviso.
    pub fn nome(self) -> &'static str {
        match self {
            Propriedade::AguaDisponivel => "Água disponível",
            Propriedade::CapacidadeDeCampo => "Capacidade de campo",
            Propriedade::PontoDeMurcha => "Ponto de murcha",
            Propriedade::Ksat => "Condutividade hidráulica saturada",
            Propriedade::Densidade => "Densidade do solo",
            Propriedade::Porosidade => "Porosidade",
        }
    }

    /// As classes de valores, do menor ao maior. A última vai até o fim.
    pub fn classes(self) -> &'static [Classe] {
        const INF: f64 = f64::INFINITY;
        match self {
            // No HYBRAS, a mediana é perto de 0,06 cm³/cm³ e quase todas ficam abaixo de 0,16.
            // Uns poucos horizontes têm a retida a 1.500 kPa maior que a 33 kPa (valor negativo):
            // ficam na primeira faixa.
            Propriedade::AguaDisponivel => &[
                (0.04, "menos de 0,04 cm³/cm³", "#DEEBF7"),
                (0.08, "0,04 a 0,08 cm³/cm³", "#9ECAE1"),
                (0.12, "0,08 a 0,12 cm³/cm³", "#4292C6"),
                (0.16, "0,12 a 0,16 cm³/cm³", "#2171B5"),
                (INF, "0,16 cm³/cm³ ou mais", "#08306B"),
            ],
            Propriedade::CapacidadeDeCampo => &[
                (0.2, "menos de 0,20 cm³/cm³", "#DEEBF7"),
                (0.3, "0,20 a 0,30 cm³/cm³", "#9ECAE1"),
                (0.4, "0,30 a 0,40 cm³/cm³", "#4292C6"),
                (0.5, "0,40 a 0,50 cm³/cm³", "#2171B5"),
                (INF, "0,50 cm³/cm³ ou mais", "#08306B"),
            ],
            Propriedade::PontoDeMurcha => &[
                (0.1, "menos de 0,10 cm³/cm³", "#FDD0A2"),
                (0.2, "0,10 a 0,20 cm³/cm³", "#FDAE6B"),
                (0.3, "0,20 a 0,30 cm³/cm³", "#F16913"),
                (0.4, "0,30 a 0,40 cm³/cm³", "#D94801"),
                (INF, "0,40 cm³/cm³ ou mais", "#7F2704"),
            ],
            Propriedade::Ksat => &[
                (10.0, "menos de 10 cm/dia", "#D9F0A3"),
                (50.0, "10 a 50 cm/dia", "#ADDD8E"),
                (150.0, "50 a 150 cm/dia", "#41AB5D"),
                (500.0, "150 a 500 cm/dia", "#238443"),
                (INF, "500 cm/dia ou mais", "#004529"),
            ],
            Propriedade::Densidade => &[
                (1.0, "menos de 1,0 g/cm³", "#E7D4E8"),
                (1.2, "1,0 a 1,2 g/cm³", "#D7B5D8"),
                (1.4, "1,2 a 1,4 g/cm³", "#DF65B0"),
                (1.6, "1,4 a 1,6 g/cm³", "#DD1C77"),
                (INF, "1,6 g/cm³ ou mais", "#980043"),
            ],
            Propriedade::Porosidade => &[
                (0.4, "menos de 0,40 cm³/cm³", "#FDD49E"),
                (0.5, "0,40 a 0,50 cm³/cm³", "#FC8D59"),
                (0.6, "0,50 a 0,60 cm³/cm³", "#E34A33"),
                (INF, "0,60 cm³/cm³ ou mais", "#B30000"),
            ],
        }
    }
}

/// O nome da camada.
pub fn camada(p: Propriedade, d: u32) -> String {
    format!("{PREFIXO}{} a {d} cm (HYBRAS)", p.nome())
}

/// Se `nome` é uma camada deste comando (para a tabela de fontes).
pub fn eh_daqui(nome: &str) -> bool {
    nome.starts_with(PREFIXO) && nome.ends_with(" (HYBRAS)")
}

/// Os horizontes que ficam: os que contêm a profundidade `d` e têm a propriedade.
pub fn filtro(p: Propriedade, d: u32) -> String {
    let mut e = format!("\"top_depth\" >= 0 AND \"top_depth\" <= {d} AND \"bot_depth\" > {d}");
    for c in p.condicoes() {
        e += &format!(" AND {c}");
    }
    e
}

/// O valor de uma coluna, sem o −999 (e sem o zero, na Ksat: não é medida).
fn sem_falta(coluna: &str) -> String {
    let falta = if coluna == "ksat" { "<= 0" } else { "< 0" };
    format!("CASE WHEN \"{coluna}\" {falta} THEN NULL ELSE \"{coluna}\" END")
}

/// A capacidade de campo: a água retida a 33 kPa ou, sem ela, a 30 kPa.
pub fn expressao_cc() -> String {
    format!("CASE WHEN {CC_33} >= 0 THEN {CC_33} WHEN {CC_30} >= 0 THEN {CC_30} ELSE NULL END")
}

/// A tensão da capacidade de campo, em kPa: 33, 30 ou nada.
pub fn expressao_tensao() -> String {
    format!("CASE WHEN {CC_33} >= 0 THEN 33 WHEN {CC_30} >= 0 THEN 30 ELSE NULL END")
}

/// A água disponível: a capacidade de campo menos a retida a 1.500 kPa, quando as duas existem.
pub fn expressao_agua_disponivel() -> String {
    format!(
        "CASE WHEN \"TH1.5Mpa\" < 0 THEN NULL WHEN {CC_33} >= 0 THEN {CC_33} - \"TH1.5Mpa\" WHEN {CC_30} >= 0 THEN {CC_30} - \"TH1.5Mpa\" ELSE NULL END"
    )
}

/// Se os parâmetros de van Genuchten estão no limite do ajuste ('sim' ou 'não'; nada sem ajuste).
pub fn expressao_vg_limite() -> String {
    format!(
        "CASE WHEN \"dg_alpha\" < 0 OR \"dg_n\" < 0 THEN NULL WHEN \"dg_alpha\" >= {VG_ALFA_MAX} OR \"dg_n\" >= {VG_N_MAX:.1} THEN 'sim' ELSE 'não' END"
    )
}

/// O lugar: a coordenada da planilha em texto, a mesma para os perfis que a dividem.
pub fn expressao_lugar() -> String {
    "concat(to_string(\"LongitudeOR\"), ' ', to_string(\"LatitudeOR\"))".into()
}

/// A origem da coordenada, do campo `Comments_coordinates`.
pub fn expressao_coordenada() -> String {
    format!(
        "CASE WHEN \"Comments_coordinates\" LIKE '%baric%' THEN '{BARICENTRO}' WHEN \"Comments_coordinates\" LIKE '%UTM%' THEN 'convertida de UTM' ELSE 'do trabalho de origem' END"
    )
}

/// Os campos novos: (nome, tipo, expressão), na ordem em que se calculam. A classe vem por último,
/// do campo da propriedade.
pub fn campos(p: Propriedade) -> Vec<(&'static str, &'static str, String)> {
    let mut v = vec![
        (CAMPO_AGUA, "double", expressao_agua_disponivel()),
        (CAMPO_CC, "double", expressao_cc()),
        (CAMPO_TENSAO, "double", expressao_tensao()),
    ];
    v.extend(NUMEROS.iter().map(|(campo, coluna)| (*campo, "double", sem_falta(coluna))));
    v.push((CAMPO_VG_LIMITE, "text", expressao_vg_limite()));
    v.push((CAMPO_COORDENADA, "text", expressao_coordenada()));
    v.push((CAMPO_LUGAR, "text", expressao_lugar()));
    v.push(("referencia", "text", "\"publicn1\"".into()));
    v.push((CAMPO_CLASSE, "text", expressao_faixas(p.campo(), p.classes())));
    v
}

/// Se o campo `c` fica na camada.
pub fn fica_o_campo(c: &str) -> bool {
    FICAM.contains(&c)
        || NUMEROS.iter().any(|(campo, _)| *campo == c)
        || [CAMPO_AGUA, CAMPO_CC, CAMPO_TENSAO, CAMPO_VG_LIMITE, CAMPO_COORDENADA, CAMPO_LUGAR, CAMPO_CLASSE, "referencia"].contains(&c)
}

/// O nome do estilo da propriedade.
pub fn nome_do_estilo(p: Propriedade) -> String {
    format!("{PREFIXO}HYBRAS ({})", p.valor())
}

/// O estilo dos pontos: as faixas da propriedade pelo campo dela.
pub fn estilo(p: Propriedade) -> String {
    estilo_graduado(&nome_do_estilo(p), p.campo(), p.classes())
}

/// A seleção dos horizontes postos no baricentro do município ou do estado.
pub fn onde_baricentro() -> String {
    format!("\"{CAMPO_COORDENADA}\" = '{BARICENTRO}'")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_propriedade_e_a_profundidade() {
        assert_eq!(Propriedade::ler(None).unwrap(), Propriedade::AguaDisponivel);
        assert_eq!(Propriedade::ler(Some(" ksat ")).unwrap(), Propriedade::Ksat);
        assert!(Propriedade::ler(Some("argila")).unwrap_err().contains("agua-disponivel, capacidade-de-campo"));
        assert_eq!(ler_profundidade(None, None).unwrap(), 10);
        assert_eq!(ler_profundidade(Some("50 cm"), None).unwrap(), 50);
        assert_eq!(ler_profundidade(None, Some(100.0)).unwrap(), 100);
        assert!(ler_profundidade(Some("20"), None).unwrap_err().contains("5, 10, 30, 50, 100"));
    }

    #[test]
    fn o_filtro_pega_o_horizonte_com_a_propriedade() {
        assert_eq!(
            filtro(Propriedade::AguaDisponivel, 30),
            "\"top_depth\" >= 0 AND \"top_depth\" <= 30 AND \"bot_depth\" > 30 AND (\"TH0.033Mpa\" >= 0 OR \"TH0.03Mpa\" >= 0) AND \"TH1.5Mpa\" >= 0"
        );
        // A Ksat zero não é medida.
        assert!(filtro(Propriedade::Ksat, 10).ends_with("AND \"ksat\" > 0"));
        assert!(campos(Propriedade::Ksat).iter().any(|(n, _, e)| *n == "ksat_cm_dia" && e.contains("\"ksat\" <= 0 THEN NULL")));
    }

    #[test]
    fn os_campos_e_o_que_fica() {
        let c = campos(Propriedade::Ksat);
        assert_eq!(c[0].0, CAMPO_AGUA);
        assert_eq!(c.last().unwrap().0, CAMPO_CLASSE);
        assert!(c.last().unwrap().2.starts_with("CASE WHEN \"ksat_cm_dia\" < 10.0 THEN 'menos de 10 cm/dia'"));
        assert!(c.iter().any(|(n, _, e)| *n == "vg_alfa_1cm" && e == "CASE WHEN \"dg_alpha\" < 0 THEN NULL ELSE \"dg_alpha\" END"));
        // A 30 kPa vale sem a 33 kPa, na capacidade de campo e na água disponível.
        assert!(expressao_cc().contains("WHEN \"TH0.03Mpa\" >= 0 THEN \"TH0.03Mpa\""));
        assert!(expressao_agua_disponivel().contains("WHEN \"TH0.03Mpa\" >= 0 THEN \"TH0.03Mpa\" - \"TH1.5Mpa\""));
        assert!(expressao_vg_limite().contains("\"dg_alpha\" >= 0.99999 OR \"dg_n\" >= 15.0 THEN 'sim'"));
        for novo in [CAMPO_TENSAO, CAMPO_VG_LIMITE, CAMPO_LUGAR] {
            assert!(c.iter().any(|(n, _, _)| *n == novo) && fica_o_campo(novo), "{novo}");
        }
        for p in Propriedade::TODAS {
            assert!(c.iter().any(|(n, _, _)| *n == p.campo()), "{p:?}");
            assert!(fica_o_campo(p.campo()), "{p:?}");
        }
        assert!(fica_o_campo("SoilType1") && fica_o_campo("referencia") && fica_o_campo(CAMPO_COORDENADA));
        for pessoal in ["name", "address", "email"] {
            assert!(!fica_o_campo(pessoal));
        }
        assert!(!fica_o_campo("TH0.033Mpa") && !fica_o_campo("Comments_coordinates") && !fica_o_campo("publicn1"));
    }

    #[test]
    fn a_primeira_faixa_aparece_num_fundo_branco() {
        // Uma cor quase branca some no papel e no mapa base claro: a mais clara fica abaixo de 235.
        for p in Propriedade::TODAS {
            let h = p.classes()[0].2.trim_start_matches('#');
            let n = u32::from_str_radix(h, 16).unwrap();
            let (r, g, b) = ((n >> 16) & 255, (n >> 8) & 255, n & 255);
            assert!(r.min(g).min(b) < 235, "{p:?}: {h}");
        }
    }

    #[test]
    fn as_faixas_vao_do_menor_ao_maior() {
        for p in Propriedade::TODAS {
            let c = p.classes();
            assert!(c.len() >= 4, "{p:?}");
            assert!(c.windows(2).all(|w| w[0].0 < w[1].0), "{p:?}");
            assert!(c.last().unwrap().0.is_infinite(), "{p:?}");
        }
        let s: Value = serde_json::from_str(&estilo(Propriedade::AguaDisponivel)).unwrap();
        assert_eq!(s[0]["renderer"]["Graduated"]["field"], CAMPO_AGUA);
        assert_eq!(s[0]["renderer"]["Graduated"]["symbols"].as_array().unwrap().len(), 5);
    }

    #[test]
    fn o_rigeo_fora_do_ar() {
        // O erro do rustgis-cli do main com o RIGEO fora do ar, em 28/11/2026.
        let e = "https://rigeo.sgb.gov.br/bitstream/doc/19021/11/hybras_v1_2020.zip: timeout: connect (a large file: add it with Home › Add › Add Data › From URL, which downloads in the background)";
        assert!(erro_do_rigeo(e).unwrap().contains("não respondeu"));
        // O erro do rustgis-cli do main em 29/11/2026: o RIGEO dava 200 no HEAD e 500 no GET.
        let e = "https://rigeo.sgb.gov.br/bitstream/doc/19021/11/hybras_v1_2020.zip: http status: 500";
        assert!(erro_do_rigeo(e).unwrap().contains("não respondeu"));
        // O endereço e o status, como o RustGIS os junta (message_with_address).
        assert!(erro_do_rigeo(&format!("{URL}: HTTP 503")).unwrap().contains("não respondeu"));
        assert!(erro_do_rigeo(&format!("{URL}: http status: 404")).unwrap().contains("o endereço pode ter mudado"));
        assert!(erro_do_rigeo(&format!("{URL}: HTTP 404")).unwrap().contains("o endereço pode ter mudado"));
        assert!(erro_do_rigeo(&format!("{URL}: not a zip archive (or a damaged one)")).unwrap().contains("não entregou"));
        assert_eq!(erro_do_rigeo("no layer 'x'"), None);
        assert_eq!(erro_do_rigeo("https://example.org/a.zip: timeout: connect"), None);
    }

    #[test]
    fn o_pedido_e_os_nomes() {
        let q = pedido();
        assert_eq!(q["layer"], MEMBRO);
        assert_eq!((q["x"].as_str(), q["y"].as_str()), (Some("LongitudeOR"), Some("LatitudeOR")));
        assert_eq!(camada(Propriedade::Ksat, 30), "BrasilData: Condutividade hidráulica saturada a 30 cm (HYBRAS)");
        assert!(eh_daqui(&camada(Propriedade::Porosidade, 5)));
        assert!(!eh_daqui(BRUTO));
        assert!(expressao_coordenada().contains(BARICENTRO));
        assert_eq!(onde_baricentro(), format!("\"coord_origem\" = '{BARICENTRO}'"));
    }
}
