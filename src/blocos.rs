//! Um raster global repartido em blocos de mesma grade (os de 10° da água superficial do JRC,
//! [`crate::gsw`], e os da inundação do GloFAS, [`crate::glofas`]): a parte da área em cada bloco e
//! o nível de pirâmide que se lê de todos.
//!
//! - **Como:** de cada bloco que a área toca, só a janela da parte da área (`layer.addUrl` com
//!   `bbox`), da visão mais grossa cujas células não passam das da grade; cada janela vai para a
//!   grade do projeto, as janelas se juntam e o mosaico é recortado pela área.

use crate::cog_global::Arquivo;

/// Um bloco que a área toca, com a parte da área que ele serve.
#[derive(Clone, Debug, PartialEq)]
pub struct Bloco {
    /// O que distingue o bloco nos nomes das janelas ("50W_20S").
    pub chave: String,
    /// O endereço do arquivo, sem o token.
    pub href: String,
    /// A parte da área dentro do bloco, em graus.
    pub parte: [f64; 4],
}

/// A parte do retângulo `c` no retângulo `b`, se tem largura e altura.
pub fn parte(c: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let p = [c[0].max(b[0]), c[1].max(b[1]), c[2].min(b[2]), c[3].min(b[3])];
    (p[2] - p[0] > 1e-9 && p[3] - p[1] > 1e-9).then_some(p)
}

/// Os cantos (oeste, norte) dos blocos de `lado` graus que o retângulo `c` toca, de norte a sul e de
/// oeste a leste, com o retângulo de cada um. Os blocos começam nos múltiplos de `lado`.
pub fn cantos(c: [f64; 4], lado: f64) -> Vec<(i32, i32, [f64; 4])> {
    let (o, l) = ((c[0] / lado).floor() as i32, ((c[2] / lado).ceil() as i32).max((c[0] / lado).floor() as i32 + 1));
    let (s, n) = ((c[1] / lado).floor() as i32, ((c[3] / lado).ceil() as i32).max((c[1] / lado).floor() as i32 + 1));
    let mut v = Vec::new();
    for j in (s..n).rev() {
        for i in o..l {
            let (x, y) = (f64::from(i) * lado, f64::from(j) * lado);
            v.push(((x as i32), ((y + lado) as i32), [x, y, x + lado, y + lado]));
        }
    }
    v
}

/// O nível de pirâmide que se lê: o mais grosso cujas células não passam de `celula` metros na
/// latitude `lat`, ou, se uma janela não cabe no limite do `layer.addUrl`, o mais fino em que todas
/// cabem.
pub fn nivel(bs: &[Bloco], a: &Arquivo, celula: f64, lat: f64) -> Option<i32> {
    let k = a.nivel(celula, lat);
    bs.iter().try_fold(k, |m, b| a.nivel_que_cabe(b.parte, m))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VICOSA: [f64; 4] = [-43.0049, -20.839, -42.7536, -20.6547];

    #[test]
    fn os_cantos_dos_blocos_que_a_area_toca() {
        let v = cantos(VICOSA, 10.0);
        assert_eq!(v.len(), 1);
        assert_eq!((v[0].0, v[0].1), (-50, -20));
        assert_eq!(v[0].2, [-50.0, -30.0, -40.0, -20.0]);
        // Minas Gerais toca quatro blocos de 10°: (-60, -10), (-50, -10), (-60, -20), (-50, -20).
        let mg = cantos([-51.05, -22.92, -39.85, -14.23], 10.0);
        let k: Vec<(i32, i32)> = mg.iter().map(|b| (b.0, b.1)).collect();
        assert_eq!(k, [(-60, -10), (-50, -10), (-40, -10), (-60, -20), (-50, -20), (-40, -20)]);
        assert_eq!(parte(VICOSA, v[0].2), Some(VICOSA));
        assert_eq!(parte(VICOSA, [0.0, 0.0, 1.0, 1.0]), None);
    }

    #[test]
    fn o_nivel_segue_a_grade_e_o_limite() {
        let a = Arquivo { url: String::new(), graus: 0.00025, piramides: 7 };
        let b = |parte| Bloco { chave: String::new(), href: String::new(), parte };
        // Viçosa a 30 m: o arquivo inteiro (26 m).
        assert_eq!(nivel(&[b(VICOSA)], &a, 30.0, -20.75), Some(0));
        // Um bloco inteiro de 10° a 30 m não cabe: sobe até caber.
        let k = nivel(&[b([-50.0, -30.0, -40.0, -20.0])], &a, 30.0, -25.0).unwrap();
        assert!(k >= 3, "{k}");
        // Uma pirâmide a menos do que precisa: não cabe.
        let pouca = Arquivo { url: String::new(), graus: 0.00025, piramides: 1 };
        assert_eq!(nivel(&[b([-50.0, -30.0, -40.0, -20.0])], &pouca, 30.0, -25.0), None);
    }
}
