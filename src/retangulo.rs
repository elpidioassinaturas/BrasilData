//! A área de trabalho por um retângulo arrastado no mapa: o `pick` de caixa do painel Área de
//! trabalho (RustGIS 0.7.0 em diante), ou `retangulo` por script.

use serde_json::Value;

use crate::vista::BRASIL;

/// O id do pick no painel, e o parâmetro de quem chama por script.
pub const PICK: &str = "retangulo";

/// O nome da área feita de um retângulo.
pub const NOME: &str = "Retângulo desenhado";

/// O retângulo `[oeste, sul, leste, norte]` em graus de `v`: o valor do pick (`{"bbox": [...]}`)
/// ou os quatro números direto. Recusa um retângulo sem área, fora dos graus ou longe do Brasil.
pub fn caixa(v: &Value) -> Result<[f64; 4], String> {
    let b = v.get("bbox").unwrap_or(v);
    let n: Vec<f64> = b.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    let [o, s, l, no] = <[f64; 4]>::try_from(n).map_err(|_| "o retângulo vem como [oeste, sul, leste, norte], em graus".to_string())?;
    if !(-180.0..=180.0).contains(&o) || !(-180.0..=180.0).contains(&l) || !(-90.0..=90.0).contains(&s) || !(-90.0..=90.0).contains(&no) {
        return Err("o retângulo passa dos limites da Terra".into());
    }
    if o >= l || s >= no {
        return Err("o retângulo não tem área: arraste de um canto ao canto oposto".into());
    }
    if l < BRASIL[0] || o > BRASIL[2] || no < BRASIL[1] || s > BRASIL[3] {
        return Err("o retângulo está fora do Brasil: arraste-o sobre o território brasileiro".into());
    }
    Ok([o, s, l, no])
}

/// A área como GeoJSON: um polígono do retângulo `c`, com o [`NOME`].
pub fn geojson(c: [f64; 4]) -> String {
    let [o, s, l, n] = c;
    serde_json::json!({"type": "FeatureCollection", "features": [{
        "type": "Feature",
        "properties": {"nome": NOME},
        "geometry": {"type": "Polygon", "coordinates": [[[o, s], [l, s], [l, n], [o, n], [o, s]]]},
    }]})
    .to_string()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn le_o_pick_e_os_numeros() {
        let c = [-43.0, -21.0, -42.5, -20.5];
        assert_eq!(caixa(&json!({"bbox": c, "extent": [0, 0, 1, 1], "crs": "EPSG:3857"})).unwrap(), c);
        assert_eq!(caixa(&json!(c)).unwrap(), c);
    }

    #[test]
    fn recusa_o_que_nao_e_uma_area_no_brasil() {
        assert!(caixa(&json!({"bbox": [-43.0, -21.0, -42.5]})).is_err());
        assert!(caixa(&json!(null)).is_err());
        assert!(caixa(&json!([-42.5, -21.0, -43.0, -20.5])).unwrap_err().contains("não tem área"));
        assert!(caixa(&json!([2.0, 48.0, 3.0, 49.0])).unwrap_err().contains("fora do Brasil"));
        assert!(caixa(&json!([-43.0, -95.0, -42.0, -20.0])).unwrap_err().contains("limites da Terra"));
        // Um retângulo que só toca o Brasil (a costa, uma fronteira) vale.
        assert!(caixa(&json!([-80.0, -10.0, -73.0, -5.0])).is_ok());
    }

    #[test]
    fn o_poligono_fecha_no_primeiro_canto() {
        let g: Value = serde_json::from_str(&geojson([-43.0, -21.0, -42.5, -20.5])).unwrap();
        let anel = g["features"][0]["geometry"]["coordinates"][0].as_array().unwrap();
        assert_eq!(anel.len(), 5);
        assert_eq!(anel[0], anel[4]);
        assert_eq!(g["features"][0]["properties"]["nome"], NOME);
    }
}
