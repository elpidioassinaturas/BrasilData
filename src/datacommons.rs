//! As fontes de indicadores do Brasil Data Commons (UFMG, sobre a plataforma Data Commons):
//! estatísticas por município de órgãos públicos num esquema comum, pela API v2
//! (`brazildatacommons.com.br/core/api`), sem login e com CORS.
//!
//! - **Municípios:** cada um é um nó do grafo (`wikidataId/Q…`); o código do IBGE é a propriedade
//!   `brazilianMunicipalityCode`, e o `/v2/resolve` dá o nó de cada código.
//! - **Valores:** o `/v2/observation`, por variável e município, numa data (`2024`), na mais
//!   recente (`LATEST`) ou em todas (vazio). Vale a primeira faceta (a preferida do grafo).
//! - **Fontes:** os autos de infração do IBAMA, a conectividade da Anatel, os eleitos de 2024 (TSE),
//!   as mortes violentas do SIM (pelo Ipeadata) e a religião e a alfabetização do Censo 2022.

use crate::indicadores::PorMunicipio;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub const API: &str = "https://brazildatacommons.com.br/core/api";

/// Códigos por pedido ao `/v2/resolve`, e municípios por pedido ao `/v2/observation`: endereços
/// de poucos KB.
const POR_RESOLVE: usize = 100;
const POR_PEDIDO: usize = 50;

/// O texto de `s` num endereço (os ids têm `/` e parênteses).
fn cod(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Os pedidos dos nós dos municípios `codigos` (códigos do IBGE).
pub fn urls_ids(codigos: &[String]) -> Vec<String> {
    codigos
        .chunks(POR_RESOLVE)
        .map(|parte| {
            let nos: Vec<String> = parte.iter().map(|c| format!("nodes={}", cod(c))).collect();
            format!("{API}/v2/resolve?{}&property=%3C-brazilianMunicipalityCode-%3Edcid", nos.join("&"))
        })
        .collect()
}

/// O nó → código do IBGE, das respostas a [`urls_ids`].
pub fn ids(respostas: &[Value]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for r in respostas {
        for e in r["entities"].as_array().into_iter().flatten() {
            let (Some(codigo), Some(id)) = (e["node"].as_str(), e["candidates"][0]["dcid"].as_str()) else {
                continue;
            };
            out.insert(id.to_string(), codigo.to_string());
        }
    }
    out
}

/// Os pedidos das variáveis `vars` nos nós `nos`, na data `data` (`2024`, `LATEST` ou vazio
/// para todas).
pub fn urls_valores(vars: &[&str], nos: &[&String], data: &str) -> Vec<String> {
    let v: Vec<String> = vars.iter().map(|x| format!("variable.dcids={}", cod(x))).collect();
    nos.chunks(POR_PEDIDO)
        .map(|parte| {
            let e: Vec<String> = parte.iter().map(|x| format!("entity.dcids={}", cod(x))).collect();
            format!(
                "{API}/v2/observation?date={data}&select=variable&select=entity&select=date&select=value&{}&{}",
                v.join("&"),
                e.join("&")
            )
        })
        .collect()
}

/// Uma observação: a variável, o código do IBGE do município, a data e o valor.
pub struct Obs {
    pub var: String,
    pub codigo: String,
    pub data: String,
    pub valor: f64,
}

/// As observações das respostas a [`urls_valores`], com o código do IBGE de cada nó (`ids`). Só a
/// primeira faceta de cada variável e município.
pub fn observacoes(respostas: &[Value], ids: &HashMap<String, String>) -> Vec<Obs> {
    let mut out = Vec::new();
    for r in respostas {
        for (var, x) in r["byVariable"].as_object().into_iter().flatten() {
            for (no, y) in x["byEntity"].as_object().into_iter().flatten() {
                let Some(codigo) = ids.get(no) else {
                    continue;
                };
                for o in y["orderedFacets"][0]["observations"].as_array().into_iter().flatten() {
                    let (Some(data), Some(valor)) = (o["date"].as_str(), o["value"].as_f64()) else {
                        continue;
                    };
                    out.push(Obs { var: var.clone(), codigo: codigo.clone(), data: data.to_string(), valor });
                }
            }
        }
    }
    out
}

/// `x` com uma casa.
fn uma(x: f64) -> Value {
    json!((x * 10.0).round() / 10.0)
}

/// Os municípios `codigos`, cada um com os campos que `f` dá a partir das observações dele.
fn por_municipio(codigos: &[String], obs: &[Obs], f: impl Fn(&[&Obs]) -> Map<String, Value>) -> PorMunicipio {
    let mut grupos: HashMap<&str, Vec<&Obs>> = HashMap::new();
    for o in obs {
        grupos.entry(o.codigo.as_str()).or_default().push(o);
    }
    codigos
        .iter()
        .map(|c| (c.clone(), f(grupos.get(c.as_str()).map(Vec::as_slice).unwrap_or(&[]))))
        .filter(|(_, m)| !m.is_empty())
        .collect()
}

/// O valor de `var` entre `obs` (a primeira observação).
fn valor(obs: &[&Obs], var: &str) -> Option<f64> {
    obs.iter().find(|o| o.var == var).map(|o| o.valor)
}

// ---------------------------------------------------------------------------------------------
// IBAMA

/// Os autos de infração ambiental do IBAMA, por dia de lavratura: o total e os de flora, fauna,
/// pesca, gravidade alta e pessoa jurídica (`(variável, campo)`).
pub const IBAMA: [(&str, &str); 6] = [
    ("br/sv/6c5d3d4aad99", "ibama_autos"),
    ("br/sv/e9b61b61c153", "ibama_flora"),
    ("br/sv/139b86e4a133", "ibama_fauna"),
    ("br/sv/7d8eda8ee3ae", "ibama_pesca"),
    ("br/sv/08d70dbc41b5", "ibama_graves"),
    ("br/sv/e40fd62994ec", "ibama_pj"),
];

pub fn vars_ibama() -> Vec<&'static str> {
    IBAMA.iter().map(|(v, _)| *v).collect()
}

/// Os autos do ano `ano` (somados os dias) e os do total nos 5 anos até ele. Um município sem
/// auto fica com zero.
pub fn campos_ibama(codigos: &[String], obs: &[Obs], ano: u32) -> PorMunicipio {
    let (no_ano, desde) = (ano.to_string(), ano - 4);
    let ano_de = |o: &&Obs| o.data.get(..4).and_then(|a| a.parse::<u32>().ok());
    por_municipio(codigos, obs, |os| {
        let mut m = Map::new();
        m.insert("ibama_ano".into(), json!(ano));
        for (var, campo) in IBAMA {
            let n: f64 = os.iter().filter(|o| o.var == var && o.data.starts_with(&no_ano)).map(|o| o.valor).sum();
            m.insert(campo.into(), json!(n as u64));
        }
        let cinco: f64 =
            os.iter().filter(|o| o.var == IBAMA[0].0 && ano_de(o).is_some_and(|a| a >= desde && a <= ano)).map(|o| o.valor).sum();
        m.insert("ibama_autos_5a".into(), json!(cinco as u64));
        m
    })
}

// ---------------------------------------------------------------------------------------------
// Anatel

/// O Índice Brasileiro de Conectividade e a cobertura, o último ano de cada um.
pub const ANATEL: [(&str, &str); 5] = [
    ("br/ConnectivityIndex_Person", "anatel_ibc"),
    ("br/Count_Person_Mobile4GOrHigher_AsAFractionOf_Count_Person", "anatel_4g_moradores"),
    (
        "br/Area_LandCover_AgriculturallySuitableLand_Mobile4GOrHigher_AsAFractionOf_Area_LandCover_AgriculturallySuitableLand",
        "anatel_4g_agro",
    ),
    ("br/Count_FixedBroadbandAccess_Speed100MbpsOrMore_AsAFractionOf_Count_Person", "anatel_banda_100"),
    ("br/Count_RadioBaseStation_AsAFractionOf_Count_Person", "anatel_erb"),
];

pub fn vars_anatel() -> Vec<&'static str> {
    ANATEL.iter().map(|(v, _)| *v).collect()
}

pub fn campos_anatel(codigos: &[String], obs: &[Obs]) -> PorMunicipio {
    por_municipio(codigos, obs, |os| {
        let mut m = Map::new();
        if let Some(o) = os.iter().find(|o| o.var == ANATEL[0].0) {
            m.insert("anatel_ano".into(), json!(o.data.get(..4).and_then(|a| a.parse::<u32>().ok())));
        }
        for (var, campo) in ANATEL {
            if let Some(x) = valor(os, var) {
                m.insert(campo.into(), uma(x));
            }
        }
        m
    })
}

// ---------------------------------------------------------------------------------------------
// Eleitos (TSE)

/// O ano da eleição municipal.
pub const ANO_ELEITOS: &str = "2024";
const PREFEITOS: &str = "br/sv/332eb0f09c2d";
const VEREADORES: &str = "br/sv/b23a023f03e1";
const VEREADORAS: &str = "br/sv/1c0c8df83dcb";

/// Os eleitos para prefeito e para vereador de cada partido de 2024: `(partido, prefeito, vereador)`.
pub const PARTIDOS: [(&str, &str, &str); 28] = [
    ("AGIR", "br/sv/9d162af21257", "br/sv/6bf12b70cbd2"),
    ("AVANTE", "br/sv/1509971a81af", "br/sv/3e256bdbe2fd"),
    ("CIDADANIA", "br/sv/ec3203f264dc", "br/sv/d7a5448b9748"),
    ("DC", "br/sv/4040ae416c8f", "br/sv/912c573f5602"),
    ("MDB", "br/sv/48d898fb9ea8", "br/sv/2ccee7296cce"),
    ("MOBILIZA", "br/sv/cfd827c59f0f", "br/sv/bc646cbbfe47"),
    ("NOVO", "br/sv/87f2565892e8", "br/sv/95a4647a6e4c"),
    ("PC do B", "br/sv/2df5d48b2764", "br/sv/a2674fdb3bd5"),
    ("PCB", "", "br/sv/3daad369c1d2"),
    ("PCO", "", "br/sv/cf0d175c2009"),
    ("PDT", "br/sv/b704d599dea1", "br/sv/2f0acf5b3d67"),
    ("PL", "br/sv/6cd3be164514", "br/sv/bf9a30549c92"),
    ("PMB", "br/sv/18646605fd65", "br/sv/b97af41ba1d8"),
    ("PODE", "br/sv/cde5aeb872d4", "br/sv/9e1f25db256e"),
    ("PP", "br/sv/57b8a2f5f2dd", "br/sv/d8741d7d52d0"),
    ("PRD", "br/sv/5cb36dafca6a", "br/sv/4257028e7260"),
    ("PRTB", "br/sv/20c380f9c9b2", "br/sv/7eb5231bbbc3"),
    ("PSB", "br/sv/1285f6812895", "br/sv/c6efd4f1c803"),
    ("PSD", "br/sv/1910fbffb697", "br/sv/47e4318093f3"),
    ("PSDB", "br/sv/7c67e06c3eb5", "br/sv/0605245a58ef"),
    ("PSOL", "br/sv/8bb32e705dd7", "br/sv/2dab3ff69474"),
    ("PSTU", "", "br/sv/9f450394dde3"),
    ("PT", "br/sv/4948264fdab4", "br/sv/97e28c695bee"),
    ("PV", "br/sv/7f30513d7f80", "br/sv/e00022843e8a"),
    ("REDE", "br/sv/25f58df6f568", "br/sv/d1418a485cec"),
    ("REPUBLICANOS", "br/sv/4a1c1e8b6ac1", "br/sv/33bb7653a55a"),
    ("SOLIDARIEDADE", "br/sv/b423b9757e47", "br/sv/f9eed8f0beca"),
    ("UNIÃO", "br/sv/3802753e07c6", "br/sv/87cc33674eb4"),
];

pub fn vars_eleitos() -> Vec<&'static str> {
    let mut v = vec![PREFEITOS, VEREADORES, VEREADORAS];
    for (_, p, c) in PARTIDOS {
        v.extend([p, c].into_iter().filter(|x| !x.is_empty()));
    }
    v
}

/// O partido do prefeito eleito, os vereadores eleitos (e as mulheres entre eles) e o partido (ou
/// os empatados) com a maior bancada.
pub fn campos_eleitos(codigos: &[String], obs: &[Obs]) -> PorMunicipio {
    por_municipio(codigos, obs, |os| {
        let mut m = Map::new();
        if os.is_empty() {
            return m;
        }
        m.insert("eleitos_ano".into(), json!(ANO_ELEITOS.parse::<u32>().unwrap_or_default()));
        let prefeito: Vec<&str> =
            PARTIDOS.iter().filter(|(_, p, _)| !p.is_empty() && valor(os, p).unwrap_or(0.0) > 0.0).map(|(n, ..)| *n).collect();
        if !prefeito.is_empty() {
            m.insert("eleitos_prefeito".into(), json!(prefeito.join("/")));
        }
        for (var, campo) in [(VEREADORES, "eleitos_vereadores"), (VEREADORAS, "eleitos_vereadoras")] {
            m.insert(campo.into(), json!(valor(os, var).unwrap_or(0.0) as u64));
        }
        let bancadas: Vec<(&str, u64)> = PARTIDOS.iter().map(|(n, _, c)| (*n, valor(os, c).unwrap_or(0.0) as u64)).collect();
        let maior = bancadas.iter().map(|b| b.1).max().unwrap_or(0);
        if maior > 0 {
            let quais: Vec<&str> = bancadas.iter().filter(|b| b.1 == maior).map(|b| b.0).collect();
            m.insert("eleitos_bancada".into(), json!(quais.join("/")));
            m.insert("eleitos_bancada_n".into(), json!(maior));
        }
        m
    })
}

// ---------------------------------------------------------------------------------------------
// Mortes violentas (SIM, pelo Ipeadata)

pub const VIOLENCIA: [(&str, &str); 4] = [
    ("Count_MortalityEvent_Assault(Homicide)", "violencia_homicidios"),
    ("Count_MortalityEvent_Assault(Homicide)_AsAFractionOf_Count_Person", "violencia_hom_100mil"),
    ("Count_MortalityEvent_IntentionalSelf-Harm(Suicide)", "violencia_suicidios"),
    ("Count_MortalityEvent_TransportAccidents", "violencia_transito"),
];

pub fn vars_violencia() -> Vec<&'static str> {
    VIOLENCIA.iter().map(|(v, _)| *v).collect()
}

/// Os óbitos do ano mais recente da série, o mesmo em todos os municípios. A série do Ipeadata não
/// grava os anos sem óbito: no ano mais recente, um município sem o valor teve zero (e a taxa de
/// homicídios é zero quando não houve homicídio).
pub fn campos_violencia(codigos: &[String], obs: &[Obs]) -> PorMunicipio {
    let Some(ano) = obs.iter().filter(|o| o.var == VIOLENCIA[0].0).map(|o| o.data.clone()).max() else {
        return PorMunicipio::new();
    };
    por_municipio(codigos, obs, |os| {
        let mut m = Map::new();
        m.insert("violencia_ano".into(), json!(ano.parse::<u32>().unwrap_or_default()));
        let no_ano = |var: &str| os.iter().find(|o| o.var == var && o.data == ano).map(|o| o.valor);
        for (var, campo) in VIOLENCIA {
            if campo.ends_with("100mil") {
                match no_ano(var) {
                    Some(x) => m.insert(campo.into(), uma(x)),
                    None if no_ano(VIOLENCIA[0].0).is_none() => m.insert(campo.into(), json!(0.0)),
                    None => None,
                };
            } else {
                m.insert(campo.into(), json!(no_ano(var).unwrap_or(0.0) as u64));
            }
        }
        m
    })
}

// ---------------------------------------------------------------------------------------------
// Religião e alfabetização (Censo 2022)

pub const ANO_CENSO: &str = "2022";
/// As religiões das pessoas de 10 anos ou mais: `(variável, campo)`; o "sem declaração" entra
/// só no total.
const RELIGIOES: [(&str, &str); 5] = [
    ("Count_Person_10OrMoreYears_RomanCatholicismApostolic", "religiao_catolicos"),
    ("Count_Person_10OrMoreYears_Evangelical", "religiao_evangelicos"),
    ("Count_Person_10OrMoreYears_Irreligion", "religiao_sem"),
    ("Count_Person_10OrMoreYears_BrazilOtherReligion", "religiao_outras"),
    ("Count_Person_10OrMoreYears_ReligionNotStated", ""),
];
const POP_15: &str = "Count_Person_15OrMoreYears";
const ANALFABETOS_15: &str = "Count_Person_15OrMoreYears_Illiterate";

pub fn vars_religiao() -> Vec<&'static str> {
    RELIGIOES.iter().map(|(v, _)| *v).chain([POP_15, ANALFABETOS_15]).collect()
}

/// A parte (%) de cada religião entre as pessoas de 10 anos ou mais e a taxa de analfabetismo
/// das de 15 anos ou mais.
pub fn campos_religiao(codigos: &[String], obs: &[Obs]) -> PorMunicipio {
    por_municipio(codigos, obs, |os| {
        let mut m = Map::new();
        let total: f64 = RELIGIOES.iter().filter_map(|(v, _)| valor(os, v)).sum();
        if total > 0.0 {
            for (var, campo) in RELIGIOES.iter().filter(|(_, c)| !c.is_empty()) {
                m.insert((*campo).into(), uma(100.0 * valor(os, var).unwrap_or(0.0) / total));
            }
        }
        if let (Some(p), Some(a)) = (valor(os, POP_15), valor(os, ANALFABETOS_15))
            && p > 0.0
        {
            m.insert("analfabetismo_15".into(), uma(100.0 * a / p));
        }
        m
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn o(var: &str, codigo: &str, data: &str, valor: f64) -> Obs {
        Obs { var: var.into(), codigo: codigo.into(), data: data.into(), valor }
    }

    #[test]
    fn os_enderecos_levam_os_ids_codificados_e_em_partes() {
        let codigos: Vec<String> = (0..120).map(|i| format!("31{i:05}")).collect();
        let u = urls_ids(&codigos);
        assert_eq!(u.len(), 2);
        assert!(u[0].contains("nodes=3100000&nodes=3100001"));
        let nos: Vec<String> = (0..60).map(|i| format!("wikidataId/Q{i}")).collect();
        let r: Vec<&String> = nos.iter().collect();
        let v = urls_valores(&["Count_MortalityEvent_Assault(Homicide)"], &r, "LATEST");
        assert_eq!(v.len(), 2);
        assert!(v[0].contains("variable.dcids=Count_MortalityEvent_Assault%28Homicide%29"));
        assert!(v[0].contains("entity.dcids=wikidataId%2FQ0"));
        assert!(v[0].contains("date=LATEST"));
    }

    #[test]
    fn as_respostas_viram_observacoes_pelo_codigo_do_ibge() {
        let ids = ids(&[json!({"entities": [{"node": "3171303", "candidates": [{"dcid": "wikidataId/Q1780182"}]}]})]);
        let r = json!({"byVariable": {"br/sv/6c5d3d4aad99": {"byEntity": {"wikidataId/Q1780182": {"orderedFacets": [
            {"observations": [{"date": "2025-06-30", "value": 1}, {"date": "2025-10-22", "value": 2}, {"date": "2021-01-02", "value": 4}]},
            {"observations": [{"date": "2025-01-01", "value": 99}]}
        ]}}}}});
        let obs = observacoes(&[r], &ids);
        assert_eq!(obs.len(), 3);
        let c = campos_ibama(&["3171303".into(), "3106200".into()], &obs, 2025);
        assert_eq!(c["3171303"]["ibama_autos"], json!(3));
        assert_eq!(c["3171303"]["ibama_autos_5a"], json!(7));
        assert_eq!(c["3171303"]["ibama_flora"], json!(0));
        // Sem auto, zero.
        assert_eq!(c["3106200"]["ibama_autos"], json!(0));
    }

    #[test]
    fn o_prefeito_e_a_maior_bancada_de_cada_municipio() {
        let obs = vec![
            o(PREFEITOS, "1", "2024", 1.0),
            o("br/sv/1910fbffb697", "1", "2024", 1.0),
            o(VEREADORES, "1", "2024", 15.0),
            o(VEREADORAS, "1", "2024", 2.0),
            o("br/sv/47e4318093f3", "1", "2024", 4.0),
            o("br/sv/97e28c695bee", "1", "2024", 4.0),
            o("br/sv/2ccee7296cce", "1", "2024", 1.0),
        ];
        let c = campos_eleitos(&["1".into(), "2".into()], &obs);
        assert_eq!(c["1"]["eleitos_prefeito"], json!("PSD"));
        assert_eq!(c["1"]["eleitos_bancada"], json!("PSD/PT"));
        assert_eq!(c["1"]["eleitos_bancada_n"], json!(4));
        assert_eq!(c["1"]["eleitos_vereadoras"], json!(2));
        assert!(!c.contains_key("2"));
    }

    #[test]
    fn as_mortes_sao_as_do_ano_mais_recente_da_serie_e_a_falta_e_zero() {
        let obs = vec![
            o(VIOLENCIA[0].0, "1", "2022", 25.0),
            o(VIOLENCIA[1].0, "1", "2022", 32.71),
            o(VIOLENCIA[0].0, "2", "2019", 3.0),
            o(VIOLENCIA[3].0, "2", "2022", 2.0),
        ];
        let c = campos_violencia(&["1".into(), "2".into()], &obs);
        assert_eq!(c["1"]["violencia_homicidios"], json!(25));
        assert_eq!(c["1"]["violencia_hom_100mil"], json!(32.7));
        assert_eq!(c["1"]["violencia_suicidios"], json!(0));
        assert_eq!(c["1"]["violencia_ano"], json!(2022));
        // O homicídio de 2019 não conta: em 2022, zero.
        assert_eq!(c["2"]["violencia_homicidios"], json!(0));
        assert_eq!(c["2"]["violencia_hom_100mil"], json!(0.0));
        assert_eq!(c["2"]["violencia_transito"], json!(2));
    }

    #[test]
    fn as_religioes_sao_partes_do_total_declarado_ou_nao() {
        let obs = vec![
            o(RELIGIOES[0].0, "1", "2022", 50.0),
            o(RELIGIOES[1].0, "1", "2022", 30.0),
            o(RELIGIOES[2].0, "1", "2022", 10.0),
            o(RELIGIOES[3].0, "1", "2022", 5.0),
            o(RELIGIOES[4].0, "1", "2022", 5.0),
            o(POP_15, "1", "2022", 200.0),
            o(ANALFABETOS_15, "1", "2022", 9.0),
        ];
        let c = campos_religiao(&["1".into()], &obs);
        assert_eq!(c["1"]["religiao_catolicos"], json!(50.0));
        assert_eq!(c["1"]["religiao_evangelicos"], json!(30.0));
        assert_eq!(c["1"]["analfabetismo_15"], json!(4.5));
    }
}
