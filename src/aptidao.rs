//! A aptidão agrícola das terras do Brasil, da Embrapa Solos (2024), pelo WFS do GeoInfo
//! (`geonode:aptidao_agr_bra`), no sistema de Ramalho Filho e Beek: grupos 1 a 3 para lavouras
//! (aptidão boa, regular ou restrita em ao menos um nível de manejo), 4 para pastagem plantada, 5
//! para silvicultura ou pastagem natural e 6 sem aptidão agrícola (preservação), além das áreas
//! não avaliadas (terras indígenas, unidades de conservação, área não desmatada, água e área
//! urbana).
//!
//! O tema vem do catálogo (`fontes.csv`), recortado pela área; o RustGIS calcula o campo
//! [`CAMPO`], o grupo de cada polígono, a partir da legenda (`legenda_ap`), e a camada é pintada
//! nas cores do estilo oficial da Embrapa (o QML do mapa, que pinta por grupo).

use serde_json::{Value, json};

/// O id do tema no catálogo.
pub const ID: &str = "aptidao-agricola";

/// O campo calculado com o grupo.
pub const CAMPO: &str = "grupo";

/// O nome do estilo.
pub const ESTILO: &str = "BrasilData: aptidão agrícola das terras (grupos)";

/// Os grupos, na ordem da legenda: o rótulo, o começo da `legenda_ap` (um padrão do `LIKE`) e a
/// cor do estilo oficial da Embrapa.
pub const GRUPOS: [(&str, &str, [u8; 3]); 11] = [
    ("1: lavouras, aptidão boa", "1%", [170, 255, 0]),
    ("2: lavouras, aptidão regular", "2%", [215, 176, 158]),
    ("3: lavouras, aptidão restrita", "3%", [255, 170, 0]),
    ("4: pastagem plantada", "4%", [255, 255, 190]),
    ("5: silvicultura ou pastagem natural", "5%", [255, 120, 230]),
    ("6: sem aptidão agrícola (preservação)", "6%", [204, 204, 204]),
    ("Terra indígena", "Terra ind%", [97, 32, 6]),
    ("Unidade de conservação", "Unidade de conserva%", [35, 77, 39]),
    ("Área não desmatada (não avaliada)", "%não desmatada%", [44, 148, 87]),
    ("Corpos d'água", "Corpos d%", [229, 250, 255]),
    ("Área urbana", "%urbana%", [255, 0, 0]),
];

/// O que fica sem grupo (uma legenda nova).
pub const OUTRO: &str = "Outra";

/// A expressão do `edit.calculateField` que dá o grupo pela legenda.
pub fn expressao() -> String {
    let mut e = String::from("CASE");
    for (rotulo, padrao, _) in GRUPOS {
        e.push_str(&format!(" WHEN legenda_ap LIKE '{}' THEN '{}'", padrao.replace('\'', "''"), rotulo.replace('\'', "''")));
    }
    e.push_str(&format!(" ELSE '{OUTRO}' END"));
    e
}

/// O estilo, no formato do `style.add`: cada grupo na cor oficial, com contorno cinza fino, e o
/// símbolo (`simb_apt`, como 1(b)C) no rótulo, que separa as classes dentro do grupo.
pub fn estilo() -> String {
    let borda = json!([122, 127, 127, 255]);
    let classes: Vec<Value> = GRUPOS
        .iter()
        .map(|(rotulo, _, c)| json!([rotulo, {"fill": [c[0], c[1], c[2], 255], "stroke": borda, "stroke_width": 0.3, "size": 0.0, "marker": "Circle"}]))
        .collect();
    json!([{"name": ESTILO, "geometry": "Polygon",
        "renderer": {"Unique": {"field": CAMPO, "classes": classes,
            "other": {"fill": [255, 255, 255, 255], "stroke": borda, "stroke_width": 0.3, "size": 0.0, "marker": "Circle"},
            "ramp": "Harbour"}},
        "labels": {"enabled": true, "field": "simb_apt", "size": 7.0, "color": [40, 40, 40, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
        "transparency": 0.0}])
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressao_e_estilo() {
        let e = expressao();
        assert!(e.starts_with("CASE WHEN legenda_ap LIKE '1%' THEN '1: lavouras, aptidão boa'"), "{e}");
        assert!(e.contains("THEN 'Corpos d''água'"), "{e}");
        assert!(e.ends_with("ELSE 'Outra' END"));
        let v: Value = serde_json::from_str(&estilo()).unwrap();
        let classes = v[0]["renderer"]["Unique"]["classes"].as_array().unwrap();
        assert_eq!(classes.len(), GRUPOS.len());
        assert_eq!(classes[0][1]["fill"], json!([170, 255, 0, 255]));
        assert_eq!(v[0]["renderer"]["Unique"]["field"], CAMPO);
        assert_eq!(v[0]["labels"]["enabled"], true);
        assert_eq!(v[0]["labels"]["field"], "simb_apt");
    }
}
