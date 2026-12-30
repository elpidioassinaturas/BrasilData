//! O CAR pela cópia nacional em GeoParquet do Source Cooperative, para o app desktop.
//!
//! O servidor do SICAR (`geoserver.car.gov.br`) só aceita TLS 1.2 com troca de chaves RSA, que o
//! RustGIS desktop recusa ("HandshakeFailure"; conferido em 29/11/2026: nem TLS 1.3 nem ECDHE).
//! No desktop, o tema `car-imoveis` cai então nesta cópia: o perímetro de 8.453.552 imóveis, base
//! de 16/07/2026, num GeoParquet com a coluna `bbox` e 212 blocos, que o RustGIS lê no lugar, por
//! faixas. Com uma área, vêm só os imóveis dela, recortados ([`crate::recorte_parquet`]); sem área,
//! ou com uma grande demais, a camada é lida no lugar e desenha o que está na vista.

use serde_json::{Value, json};

/// O id do tema do catálogo que cai nesta cópia.
pub const TEMA: &str = "car-imoveis";

/// O arquivo.
pub const URL: &str = "https://data.source.coop/tristangruppwri/cadastral/brazil-car-area-imovel/brazil_car_area_imovel.parquet";

/// Se a fonte `s` de uma camada é a cópia nacional, num dos endereços dela.
pub fn fonte_da_copia(s: &str) -> bool {
    s.starts_with(URL) || crate::outro_endereco(URL).is_some_and(|o| s.starts_with(&o))
}

/// O nome da camada.
pub const CAMADA: &str = "BrasilData: Imóveis rurais (CAR, cópia de 16/07/2026)";

/// Os imóveis cancelados ficam de fora, como no tema do SICAR (`status_imovel<>'CA'`).
pub const FILTRO: &str = "des_condic NOT LIKE 'Cancelado%'";

/// O nome do estilo.
pub const ESTILO: &str = "BrasilData: CAR (cópia) por tipo";

/// A citação.
pub const CITACAO: &str = "Serviço Florestal Brasileiro, Cadastro Ambiental Rural (SICAR), área do imóvel, base de 16/07/2026; cópia em GeoParquet de T. Grupp (WRI) no Source Cooperative (source.coop/tristangruppwri/cadastral); dados autodeclarados, sem os cancelados";

/// A licença.
pub const LICENCA: &str = "licença não declarada pelo SICAR nem pela cópia";

/// O aviso de quando o desktop cai na cópia.
pub const AVISO: &str = "Imóveis rurais (CAR): o servidor do SICAR só aceita cifras TLS antigas, que o RustGIS desktop recusa; a camada vem da cópia nacional do Source Cooperative (base de 16/07/2026, sem os cancelados). Ela é lida aos pedaços, só o que está na vista, e não sai recortada pela área. Para o CAR de hoje, recortado, use o app web";

/// O aviso da cópia recortada pela área, com as `n` feições que ficaram.
pub fn aviso_recortado(n: u64) -> String {
    format!(
        "Imóveis rurais (CAR): {n} na área, recortados pelo contorno dela. O servidor do SICAR só aceita cifras TLS antigas, que o RustGIS desktop recusa; a camada vem da cópia nacional do Source Cooperative (base de 16/07/2026, sem os cancelados). Para o CAR de hoje, use o app web"
    )
}

/// Se `nome` é a camada da cópia.
pub fn eh_a_copia(nome: &str) -> bool {
    nome == CAMADA
}

/// Se `erro` é a recusa de TLS do servidor do SICAR.
pub fn tls_antigo(erro: &str) -> bool {
    erro.contains("HandshakeFailure") || erro.contains("handshake failure")
}

/// O estilo: imóvel rural, assentamento e território tradicional (`ind_tipo`), com contorno escuro
/// e preenchimento leve, para ver a área por baixo.
pub fn estilo() -> String {
    let classe = |v: &str, rgb: [u8; 3]| json!([v, {"fill": [rgb[0], rgb[1], rgb[2], 70], "stroke": [rgb[0] / 2, rgb[1] / 2, rgb[2] / 2, 230], "stroke_width": 0.5, "size": 0.0, "marker": "Circle"}]);
    let outro = json!({"fill": [190, 190, 190, 60], "stroke": [90, 90, 90, 200], "stroke_width": 0.4, "size": 0.0, "marker": "Circle"});
    let rotulos: Value = json!({"IRU": "Imóvel rural", "AST": "Assentamento", "PCT": "Território tradicional"});
    json!([{"name": ESTILO, "geometry": "Polygon",
        "renderer": {"Unique": {"field": "ind_tipo",
            "classes": [classe("IRU", [214, 140, 60]), classe("AST", [120, 160, 70]), classe("PCT", [150, 110, 180])],
            "class_labels": rotulos, "other": outro, "ramp": "Harbour"}},
        // O RustGIS recusa um estilo sem `labels` ("missing field `labels`").
        "labels": {"enabled": false, "field": "cod_imovel", "size": 8.0, "color": [40, 40, 40, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
        "transparency": 0.0}])
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconhece_a_recusa_de_tls() {
        assert!(tls_antigo("https://geoserver.car.gov.br/...: io: received fatal alert: HandshakeFailure"));
        assert!(!tls_antigo("timeout: global"));
    }

    #[test]
    fn o_estilo_le_como_json_com_tres_tipos() {
        let v: Value = serde_json::from_str(&estilo()).unwrap();
        let u = &v[0]["renderer"]["Unique"];
        assert_eq!(u["field"], "ind_tipo");
        assert_eq!(u["classes"].as_array().unwrap().len(), 3);
        assert_eq!(u["class_labels"]["AST"], "Assentamento");
        assert!(aviso_recortado(1851).contains("1851 na área"));
        assert!(eh_a_copia(CAMADA) && CAMADA.starts_with("BrasilData: "));
    }
}
