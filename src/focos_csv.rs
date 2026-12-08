//! Os focos de calor do INPE dos arquivos diários do servidor de dados do Programa Queimadas: um
//! CSV por dia com os focos do Brasil, de todos os satélites, atualizado a cada hora no dia
//! corrente. Servem ao mês corrente (`inpe-focos` com `periodo` "mes") e a um período
//! (`inpe-focos-periodo`).
//!
//! - **De onde:** `dataserver-coids.inpe.br/queimadas/queimadas/focos/csv/diario/Brasil/`, com um
//!   arquivo `focos_diario_br_AAAAMMDD.csv` por dia e os dos últimos 30 dias, mais ou menos, na
//!   lista. Sem login; com CORS (`*`).
//! - **Por que daqui:** o serviço do Sisfogo no PAMGIA do IBAMA, usado antes, saiu do ar em
//!   dezembro de 2026. No lugar dele ficaram só os totais por dia de cada município, UF ou bioma,
//!   e o `focos_calor` responde com erro 500.
//! - **Como:** a lista diz os dias que há; o RustGIS lê o arquivo de cada dia pedido
//!   (`layer.addUrl`, pelos campos `lon` e `lat`, fora do plugin: o `host.fetch` não passa de 2 MB,
//!   e ler o texto no plugin gastava o orçamento da chamada), recorta cada um pelo retângulo da
//!   área e junta os pedaços; o caminho de sempre recorta pela área.
//! - **Conferido em 08/12/2026:** o arquivo de 07/12 tem 9.132 focos e 1,4 MB; o de 01/12, 3,3 MB;
//!   16 campos, sem aspas, `lat` e `lon` com espaços à esquerda.

use crate::datas::Data;

/// A pasta dos arquivos diários (e a lista deles).
pub const PASTA: &str = "https://dataserver-coids.inpe.br/queimadas/queimadas/focos/csv/diario/Brasil/";

/// A fonte, para a citação.
pub const FONTE: &str = "INPE, Programa Queimadas, focos de calor de todos os satélites (arquivos diários do servidor de dados do INPE)";

/// O endereço do arquivo do dia `d`.
pub fn url_do_dia(d: Data) -> String {
    format!("{PASTA}focos_diario_br_{}{:02}{:02}.csv", d.ano, d.mes, d.dia)
}

/// Os dias que a lista da pasta (a página HTML) tem, em ordem.
pub fn dias_da_lista(html: &str) -> Vec<Data> {
    let mut v: Vec<Data> = html
        .split("focos_diario_br_")
        .skip(1)
        .filter_map(|p| {
            let n = p.get(..8)?;
            // Só ".csv" no fim do nome: "focos_diario_br_AAAAMMDD.csv.zip" é outro arquivo.
            let fim = p[8..].strip_prefix(".csv")?.bytes().next();
            if fim.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_') || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let (ano, mes, dia) = (n[..4].parse::<i64>().ok()?, n[4..6].parse::<u32>().ok()?, n[6..].parse::<u32>().ok()?);
            ((1..=12).contains(&mes) && dia >= 1 && dia <= crate::datas::dias_no_mes(ano, mes)).then_some(Data { ano, mes, dia })
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// O começo do nome das camadas de passagem dos dias ([`nome_da_parte`]).
pub fn nome_da_parte_prefixo() -> String {
    format!("{}Focos de ", crate::PREFIXO)
}

/// O nome da camada de passagem com os focos do dia `d`.
pub fn nome_da_parte(d: Data) -> String {
    format!("{}Focos de {} (janela)", crate::PREFIXO, d.iso())
}

/// O retângulo `c` (oeste, sul, leste, norte) como um polígono GeoJSON, para recortar os focos.
pub fn retangulo_geojson(c: [f64; 4]) -> String {
    let [o, s, l, n] = c;
    format!(
        r#"{{"type":"FeatureCollection","features":[{{"type":"Feature","properties":{{}},"geometry":{{"type":"Polygon","coordinates":[[[{o},{s}],[{l},{s}],[{l},{n}],[{o},{n}],[{o},{s}]]]}}}}]}}"#
    )
}

/// O nome e o tipo de um campo da lista de camadas: `{"name", "type"}` (o `host.layers`) ou
/// "nome (Tipo)" (o `info.project` e RustGIS mais antigos).
pub fn campo_e_tipo(f: &serde_json::Value) -> Option<(String, String)> {
    if let Some(s) = f.as_str() {
        let (n, t) = s.rsplit_once(" (")?;
        return Some((n.to_string(), t.trim_end_matches(')').to_string()));
    }
    Some((f["name"].as_str()?.to_string(), f["type"].as_str().unwrap_or_default().to_string()))
}

/// Os campos que o `merge` dividiu: o RustGIS dá o tipo de cada coluna por arquivo (num dia sem
/// chuva, `precipitacao` só tem "0" e vira Integer; nos outros, Double), e o `merge` só junta
/// campos do mesmo nome e do mesmo tipo, então ficam `precipitacao` e `precipitacao_2`. Cada grupo
/// `(campo, [nome, tipo])` dos campos da camada que tem um par vira um par (o que fica, os outros):
/// fica um Double, se houver, para nenhum valor perder as casas decimais.
pub fn campos_divididos(campos: &[(String, String)]) -> Vec<(String, Vec<String>)> {
    let mut grupos = Vec::new();
    for (base, _) in campos {
        let gemeos: Vec<&(String, String)> = campos
            .iter()
            .filter(|(n, _)| {
                n.strip_prefix(base.as_str())
                    .and_then(|r| r.strip_prefix('_'))
                    .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()))
            })
            .collect();
        if gemeos.is_empty() {
            continue;
        }
        let mut todos: Vec<&(String, String)> = campos.iter().filter(|(n, _)| n == base).collect();
        todos.extend(gemeos);
        let fica = todos.iter().find(|(_, t)| t == "Double").unwrap_or(&todos[0]).0.clone();
        let outros = todos.iter().map(|(n, _)| n.clone()).filter(|n| *n != fica).collect();
        grupos.push((fica, outros));
    }
    grupos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lista_e_os_enderecos() {
        let html = r#"<a href="focos_diario_br_20261208.csv">focos_diario_br_20261208.csv</a>
            <a href="focos_diario_br_20261107.csv">x</a><a href="focos_diario_br_20261399.csv">y</a>
            <a href="focos_diario_br_2026120.csv">z</a><a href="focos_diario_br_20261201.txt">w</a>
            <a href="focos_diario_br_20261202.csv.zip">v</a>"#;
        let d = dias_da_lista(html);
        assert_eq!(d, [Data { ano: 2026, mes: 11, dia: 7 }, Data { ano: 2026, mes: 12, dia: 8 }]);
        assert_eq!(url_do_dia(d[1]), format!("{PASTA}focos_diario_br_20261208.csv"));
        assert!(dias_da_lista("").is_empty());
    }

    #[test]
    fn partes_e_retangulo() {
        let d = Data { ano: 2026, mes: 12, dia: 7 };
        assert_eq!(nome_da_parte(d), format!("{}Focos de 2026-12-07 (janela)", crate::PREFIXO));
        let g: serde_json::Value = serde_json::from_str(&retangulo_geojson([-43.1, -20.9, -42.7, -20.6])).unwrap();
        let anel = &g["features"][0]["geometry"]["coordinates"][0];
        assert_eq!(anel.as_array().unwrap().len(), 5);
        assert_eq!(anel[2], serde_json::json!([-42.7, -20.6]));
    }

    #[test]
    fn o_campo_nas_duas_formas() {
        let par = |n: &str, t: &str| Some((n.to_string(), t.to_string()));
        assert_eq!(campo_e_tipo(&serde_json::json!({"name": "frp", "type": "Double"})), par("frp", "Double"));
        assert_eq!(campo_e_tipo(&serde_json::json!("frp (Double)")), par("frp", "Double"));
        assert_eq!(campo_e_tipo(&serde_json::json!(3)), None);
    }

    #[test]
    fn os_campos_que_o_merge_dividiu() {
        let c = |v: &[(&str, &str)]| v.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect::<Vec<_>>();
        // Fica o Double, mesmo que seja o par; os ids e os nomes com "_" de outra coisa ficam fora.
        let campos = c(&[
            ("estado", "Text"),
            ("estado_id", "Integer"),
            ("precipitacao", "Integer"),
            ("precipitacao_2", "Double"),
            ("frp", "Double"),
            ("frp_2", "Integer"),
            ("frp_3", "Integer"),
            ("risco_fogo", "Double"),
        ]);
        assert_eq!(
            campos_divididos(&campos),
            [
                ("precipitacao_2".to_string(), vec!["precipitacao".to_string()]),
                ("frp".to_string(), vec!["frp_2".to_string(), "frp_3".to_string()])
            ]
        );
        assert!(campos_divididos(&c(&[("a", "Integer"), ("a_b", "Integer")])).is_empty());
    }
}
