//! As médias e a série mensal das estações automáticas do INMET, de 2000 a 2024.
//!
//! As leituras horárias (68,8 milhões) vêm de uma cópia do BDMEP em Parquet, em ordem de estação:
//! a ferramenta de microdados ([`crate::consulta`]) lê só os grupos das estações da área e soma
//! cada mês. As posições vêm da lista de estações do INMET.
//!
//! Um mês só tem valor com 90% das horas lidas; a média do ano pede [`ANOS`] anos de cada um dos
//! 12 meses. As horas são UTC: o mês começa às 21 h do dia anterior no horário de Brasília.

use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const URL_ESTACOES: &str = "https://apitempo.inmet.gov.br/estacoes/T";
pub const URL_LEITURAS: &str =
    "https://huggingface.co/datasets/Zenodo-ML/Brazil-Hydrometeorological-Time-Series-14920239/resolve/main/inmet_autoh_db.parquet";

pub const CAMADA: &str = "BrasilData: Médias das estações (INMET, 2000 a 2024)";
pub const SERIE: &str = "BrasilData: Série mensal das estações (INMET)";
pub const CITACAO: &str = "INMET, Banco de Dados Meteorológicos para Ensino e Pesquisa (BDMEP), leituras horárias das estações automáticas de 2000 a 2024, na cópia de doi:10.5281/zenodo.14920239 (CC BY 4.0) no Hugging Face; posições da lista de estações do INMET";
pub const LICENCA: &str = "dados públicos do INMET, com citação da fonte; a cópia é CC BY 4.0";

/// O último ano inteiro da cópia.
const ULTIMO_ANO: u32 = 2024;

/// A parte das horas do mês que precisa ter leitura.
const COBERTURA: f64 = 0.9;
/// Os anos de cada mês do calendário que a média do ano pede.
pub const ANOS: usize = 5;

#[derive(Debug, PartialEq)]
pub struct Estacao {
    pub codigo: String,
    pub nome: String,
    pub uf: String,
    pub altitude: Option<f64>,
    pub ponto: [f64; 2],
}

/// As estações da lista do INMET dentro do retângulo `[oeste, sul, leste, norte]`.
pub fn estacoes(lista: &Value, c: [f64; 4]) -> Vec<Estacao> {
    let n = |v: &Value| v.as_str().and_then(|t| t.trim().parse::<f64>().ok());
    lista
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let ponto = [n(&e["VL_LONGITUDE"])?, n(&e["VL_LATITUDE"])?];
            let dentro = c[0] <= ponto[0] && ponto[0] <= c[2] && c[1] <= ponto[1] && ponto[1] <= c[3];
            let codigo = e["CD_ESTACAO"].as_str().filter(|x| dentro && codigo(x.as_bytes()).is_some())?.to_string();
            Some(Estacao {
                codigo,
                nome: e["DC_NOME"].as_str().unwrap_or_default().trim().to_string(),
                uf: e["SG_ESTADO"].as_str().unwrap_or_default().to_string(),
                altitude: n(&e["VL_ALTITUDE"]),
                ponto,
            })
        })
        .collect()
}

/// O código de uma estação (4 letras ou algarismos) como número.
fn codigo(b: &[u8]) -> Option<u32> {
    (b.len() == 4).then_some(())?;
    b.iter().try_fold(0, |n, x| Some(n * 36 + (*x as char).to_digit(36)?))
}

/// A estação e o mês de uma leitura, do `record_id` ("A001DT20000507120000"), num número só: o
/// código vezes um milhão, mais o mês (200005).
pub fn estacao_e_mes(t: &[u8]) -> f64 {
    let mes = |b: &[u8]| b.iter().try_fold(0u32, |n, x| x.is_ascii_digit().then(|| n * 10 + u32::from(x - b'0')));
    match (t.get(..4).and_then(codigo), t.get(6..12).and_then(mes)) {
        (Some(e), Some(m)) if &t[4..6] == b"DT" => f64::from(e) * 1e6 + f64::from(m),
        _ => f64::NAN,
    }
}

/// Por estação e mês ("A001|200005"): a chuva somada, a temperatura somada e as horas de cada uma.
pub fn somar_meses(estacoes: &[&str], mes: &[f64], chuva: &[f64], temperatura: &[f64]) -> Vec<Value> {
    let nomes: BTreeMap<u32, &str> = estacoes.iter().filter_map(|e| Some((codigo(e.as_bytes())?, *e))).collect();
    let mut soma: BTreeMap<u64, [f64; 4]> = BTreeMap::new();
    // As leituras de um mês vêm seguidas: a estação só é procurada quando ele muda.
    let (mut atual, mut serve) = (f64::NAN, false);
    for i in 0..mes.len() {
        if mes[i] != atual {
            atual = mes[i];
            serve = atual.is_finite() && nomes.contains_key(&((atual / 1e6) as u32));
        }
        if !serve {
            continue;
        }
        let s = soma.entry(atual as u64).or_default();
        if chuva[i] >= 0.0 {
            s[0] += chuva[i];
            s[1] += 1.0;
        }
        if temperatura[i].is_finite() {
            s[2] += temperatura[i];
            s[3] += 1.0;
        }
    }
    soma.into_iter()
        .map(|(k, s)| {
            let chave = format!("{}|{}", nomes[&((k / 1_000_000) as u32)], k % 1_000_000);
            json!({"cd_mun": chave, "p": s[0], "pn": s[1], "t": s[2], "tn": s[3]})
        })
        .collect()
}

fn horas_do_mes(ano: u32, mes: u32) -> f64 {
    crate::imerg::dias_do_mes(i64::from(ano), mes) * 24.0
}

/// Um mês de uma estação, com valor só onde há leituras que cheguem.
#[derive(Debug, PartialEq)]
pub struct Mes {
    pub ano: u32,
    pub mes: u32,
    pub chuva: Option<f64>,
    pub temperatura: Option<f64>,
}

/// Os meses de cada estação, em ordem, das somas da ferramenta.
pub fn meses(somas: &BTreeMap<String, BTreeMap<String, f64>>) -> BTreeMap<String, Vec<Mes>> {
    let mut out: BTreeMap<String, Vec<Mes>> = BTreeMap::new();
    for (chave, s) in somas {
        let Some((e, am)) = chave.split_once('|') else { continue };
        let Ok(am) = am.parse::<u32>() else { continue };
        let (ano, mes) = (am / 100, am % 100);
        // A cópia tem as primeiras horas de 2025, que são as últimas de 2024 em Brasília.
        if ano > ULTIMO_ANO {
            continue;
        }
        let v = |k: &str| s.get(k).copied().unwrap_or(0.0);
        let minimo = horas_do_mes(ano, mes) * COBERTURA;
        out.entry(e.to_string()).or_default().push(Mes {
            ano,
            mes,
            chuva: (v("pn") >= minimo).then(|| arredondar(v("p"))),
            temperatura: (v("tn") >= minimo).then(|| arredondar(v("t") / v("tn"))),
        });
    }
    out
}

fn arredondar(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// A média de cada mês do calendário, se todos têm [`ANOS`] anos ou mais.
fn normais(meses: &[Mes], valor: impl Fn(&Mes) -> Option<f64>) -> Option<Vec<f64>> {
    (1..=12)
        .map(|m| {
            let v: Vec<f64> = meses.iter().filter(|x| x.mes == m).filter_map(&valor).collect();
            (v.len() >= ANOS).then(|| v.iter().sum::<f64>() / v.len() as f64)
        })
        .collect()
}

/// A feição de uma estação: a chuva média do ano (a soma das médias dos meses), a temperatura
/// média, o primeiro e o último mês com leitura e os meses válidos.
pub fn feicao(e: &Estacao, meses: &[Mes]) -> Value {
    let chuva = normais(meses, |m| m.chuva).map(|v| arredondar(v.iter().sum()));
    let temperatura = normais(meses, |m| m.temperatura).map(|v| arredondar(v.iter().sum::<f64>() / 12.0));
    let quando = |m: Option<&Mes>| m.map(|m| format!("{:02}/{}", m.mes, m.ano));
    json!({"type": "Feature", "geometry": {"type": "Point", "coordinates": e.ponto}, "properties": {
        "codigo": e.codigo, "nome": e.nome, "uf": e.uf, "altitude_m": e.altitude,
        "chuva_anual": chuva, "temp_media": temperatura,
        "primeiro_mes": quando(meses.first()), "ultimo_mes": quando(meses.last()),
        "meses_chuva": meses.iter().filter(|m| m.chuva.is_some()).count(),
        "meses_temp": meses.iter().filter(|m| m.temperatura.is_some()).count(),
    }})
}

/// A série mensal em CSV, uma linha por estação e mês; vazio onde faltam leituras.
pub fn csv(estacoes: &[Estacao], meses: &BTreeMap<String, Vec<Mes>>) -> String {
    let n = |v: Option<f64>| v.map(|x| x.to_string()).unwrap_or_default();
    let mut out = String::from("codigo,nome,data,ano,mes,chuva_mm,temp_media\n");
    for e in estacoes {
        for m in meses.get(&e.codigo).into_iter().flatten() {
            let nome = e.nome.replace(['"', ','], " ");
            out.push_str(&format!(
                "{},{nome},{}-{:02}-01,{},{},{},{}\n",
                e.codigo,
                m.ano,
                m.mes,
                m.ano,
                m.mes,
                n(m.chuva),
                n(m.temperatura)
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estacao() -> Estacao {
        Estacao { codigo: "A510".into(), nome: "VICOSA".into(), uf: "MG".into(), altitude: Some(697.6), ponto: [-42.86, -20.76] }
    }

    #[test]
    fn le_a_lista_do_inmet_no_retangulo() {
        let l = json!([
            {"CD_ESTACAO": "A510", "DC_NOME": "VICOSA", "SG_ESTADO": "MG", "VL_ALTITUDE": "697.6", "VL_LATITUDE": "-20.76", "VL_LONGITUDE": "-42.86"},
            {"CD_ESTACAO": "A001", "DC_NOME": "BRASILIA", "SG_ESTADO": "DF", "VL_ALTITUDE": null, "VL_LATITUDE": "-15.79", "VL_LONGITUDE": "-47.93"},
        ]);
        assert_eq!(estacoes(&l, [-43.0, -21.0, -42.0, -20.0]), [estacao()]);
    }

    #[test]
    fn soma_so_as_estacoes_pedidas() {
        let ids = ["A510DT20240131230000", "A510DT20240201000000", "A511DT20240201000000", "lixo"];
        let m: Vec<f64> = ids.iter().map(|t| estacao_e_mes(t.as_bytes())).collect();
        assert!(m[3].is_nan());
        let r = somar_meses(&["A510"], &m, &[1.0, 2.0, 4.0, 8.0], &[20.0, f64::NAN, 1.0, 1.0]);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0], json!({"cd_mun": "A510|202401", "p": 1.0, "pn": 1.0, "t": 20.0, "tn": 1.0}));
        assert_eq!(r[1]["tn"], json!(0.0));
    }

    #[test]
    fn a_media_do_ano_pede_cinco_anos_de_cada_mes() {
        let somas = |anos: std::ops::Range<u32>| -> BTreeMap<String, BTreeMap<String, f64>> {
            anos.flat_map(|a| (1..=12).map(move |m| (a, m)))
                .map(|(a, m)| {
                    let h = horas_do_mes(a, m);
                    let c = [("p", 100.0), ("pn", h), ("t", 20.0 * h), ("tn", h * 0.5)];
                    (format!("A510|{a}{m:02}"), c.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
                })
                .collect()
        };
        let m = meses(&somas(2010..2015));
        let f = feicao(&estacao(), &m["A510"]);
        assert_eq!(f["properties"]["chuva_anual"], json!(1200.0));
        assert_eq!(f["properties"]["temp_media"], Value::Null, "metade das horas não basta");
        assert_eq!(f["properties"]["ultimo_mes"], json!("12/2014"));
        assert_eq!(feicao(&estacao(), &meses(&somas(2010..2014))["A510"])["properties"]["chuva_anual"], Value::Null);
        assert!(csv(&[estacao()], &m).lines().nth(1).unwrap().ends_with("2010-01-01,2010,1,100,"));
    }
}
