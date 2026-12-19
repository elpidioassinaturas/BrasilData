//! A vazão de referência de cada trecho de rio do país (a Q95 e a média de longo termo), estimada
//! por modelos de aprendizado de máquina do IPH/UFRGS (Barbedo et al., 2024).
//!
//! - **De onde:** a base publicada pelos autores no Hugging Face e no Zenodo, reordenada no espaço
//!   pelo BrasilData e publicada numa release de dados do repositório, em GeoParquet com a coluna
//!   `bbox`. Os valores e as geometrias são os originais; a vazão específica (L/s·km²) é a vazão
//!   dividida pela área de drenagem.
//! - **Numa área pequena** (até [`MAX_GRAUS`]: um município, uma bacia): a rede completa, 456 mil
//!   trechos, lida no lugar só na parte da vista e mascarada pelo contorno. O RustGIS lê no máximo
//!   60 mil feições por vista, e numa vista maior pula trechos: a rede sai falhada.
//! - **Numa área maior, ou sem área** (o país): os rios principais ([`AREA_DOS_PRINCIPAIS`] km² ou
//!   mais, 83 mil trechos, 56 MB), baixados inteiros e recortados, com filtros por escala.
//! - **Cores:** a vazão por km², em classes fixas (o mesmo valor tem a mesma cor em qualquer área).
//!   **Largura:** o logaritmo da área de drenagem.

use serde_json::{Value, json};

/// A release de dados com os arquivos.
pub const BASE: &str = "https://github.com/elpidioassinaturas/BrasilData/releases/download/dados-vazoes-ufrgs/";

/// A rede completa (456.327 trechos, 537 MB): só lida no lugar.
pub const COMPLETA: &str = "vazoes_referencia_br.parquet";

/// Os rios principais (83.544 trechos, 56 MB).
pub const PRINCIPAIS: &str = "vazoes_referencia_br_rios_principais.parquet";

/// O arquivo pequeno da release (o texto de ajuda), pedido para saber se ela é lida daqui: no app
/// web, não (o GitHub não manda o CORS nos downloads; veja [`crate::drenagem::SONDA`]).
pub const SONDA: &str = "LEIAME.md";

/// A área de drenagem (km²) a partir da qual um trecho está no arquivo dos rios principais.
pub const AREA_DOS_PRINCIPAIS: f64 = 500.0;

/// O maior lado (graus) da área em que a rede completa cabe numa vista. No Sudeste, o mais denso,
/// uma vista de 4° × 2,2° veio inteira e uma de 6° × 3,4° veio com falhas (18/12/2026).
pub const MAX_GRAUS: f64 = 2.0;

/// Se a rede completa cabe na área do retângulo `c` (graus).
pub fn cabe_a_rede_completa(c: [f64; 4]) -> bool {
    (c[2] - c[0]).max(c[3] - c[1]) <= MAX_GRAUS
}

/// A vazão mostrada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vazao {
    Q95,
    Media,
}

/// Uma classe da vazão específica: o limite de cima (L/s·km²), o rótulo e a cor.
type Classe = (f64, &'static str, [u8; 3]);

/// As cores, do seco (marrom) ao úmido (azul-escuro), sem tons claros: são linhas finas sobre um
/// fundo claro.
const CORES: [[u8; 3]; 8] =
    [[127, 39, 4], [190, 85, 20], [226, 142, 40], [196, 170, 50], [112, 178, 100], [45, 160, 170], [30, 105, 180], [10, 40, 120]];

const CLASSES_Q95: [Classe; 8] = [
    (0.1, "até 0,1", CORES[0]),
    (0.5, "0,1 a 0,5", CORES[1]),
    (1.0, "0,5 a 1", CORES[2]),
    (2.0, "1 a 2", CORES[3]),
    (4.0, "2 a 4", CORES[4]),
    (6.0, "4 a 6", CORES[5]),
    (10.0, "6 a 10", CORES[6]),
    (1.0e6, "mais de 10", CORES[7]),
];

const CLASSES_MEDIA: [Classe; 8] = [
    (2.0, "até 2", CORES[0]),
    (5.0, "2 a 5", CORES[1]),
    (10.0, "5 a 10", CORES[2]),
    (15.0, "10 a 15", CORES[3]),
    (20.0, "15 a 20", CORES[4]),
    (30.0, "20 a 30", CORES[5]),
    (45.0, "30 a 45", CORES[6]),
    (1.0e6, "mais de 45", CORES[7]),
];

impl Vazao {
    pub const TODAS: [Vazao; 2] = [Vazao::Q95, Vazao::Media];

    pub fn ler(v: Option<&str>) -> Result<Vazao, String> {
        match v.map(str::trim).unwrap_or_default() {
            "" | "q95" => Ok(Vazao::Q95),
            "media" => Ok(Vazao::Media),
            o => Err(format!("a vazão é q95 ou media, não '{o}'")),
        }
    }

    /// O atributo da vazão específica (L/s·km²), o das cores.
    pub fn campo(self) -> &'static str {
        match self {
            Vazao::Q95 => "q95_esp",
            Vazao::Media => "qm_esp",
        }
    }

    /// O atributo da vazão (m³/s).
    pub fn campo_m3s(self) -> &'static str {
        match self {
            Vazao::Q95 => "q95_m3s",
            Vazao::Media => "qm_m3s",
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Vazao::Q95 => "Vazão Q95 dos rios",
            Vazao::Media => "Vazão média dos rios",
        }
    }

    pub fn classes(self) -> &'static [Classe] {
        match self {
            Vazao::Q95 => &CLASSES_Q95,
            Vazao::Media => &CLASSES_MEDIA,
        }
    }

    /// O nome da camada da rede completa, ou dos rios principais, com a unidade das classes (a
    /// legenda da folha não tem linha para um título com ela).
    pub fn camada(self, completa: bool) -> String {
        let rede = if completa { "UFRGS" } else { "UFRGS, principais" };
        format!("{}{}, L/s·km² ({rede})", crate::PREFIXO, self.titulo())
    }

    /// O nome do estilo no projeto.
    pub fn nome_do_estilo(self) -> String {
        format!("{}{} por km²", crate::PREFIXO, self.titulo())
    }

    /// O estilo, no formato do `style.add`: as classes da vazão específica.
    pub fn estilo(self) -> String {
        let classes = self.classes();
        let simbolo = |c: [u8; 3]| json!({"fill": [c[0], c[1], c[2], 255], "stroke": [c[0], c[1], c[2], 255], "stroke_width": 1.2, "size": 0.0, "marker": "Circle"});
        let rotulos: serde_json::Map<String, Value> = classes.iter().enumerate().map(|(i, (_, r, _))| (i.to_string(), json!(r))).collect();
        json!([{
            "name": self.nome_do_estilo(), "geometry": "Polyline",
            "renderer": {"Graduated": {
                "field": self.campo(),
                "breaks": classes.iter().map(|(b, _, _)| *b).collect::<Vec<_>>(),
                "symbols": classes.iter().map(|(_, _, c)| simbolo(*c)).collect::<Vec<_>>(),
                "ramp": "Ember", "method": "NaturalBreaks", "min": 0.0, "classes": classes.len(),
                "class_labels": rotulos,
            }},
            "labels": {"enabled": false, "field": self.campo_m3s(), "size": 7.5, "color": [10, 40, 120, 255], "halo": true, "bold": false,
                "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
            "transparency": 0.0,
        }])
        .to_string()
    }
}

/// A vazão da camada `nome` e se ela é a da rede completa, ou None.
pub fn da_camada(nome: &str) -> Option<(Vazao, bool)> {
    Vazao::TODAS.into_iter().flat_map(|v| [(v, true), (v, false)]).find(|(v, completa)| v.camada(*completa) == nome)
}

/// A largura de cada trecho (pontos) pelo logaritmo da área de drenagem, de 0,4 pt no menor trecho
/// do arquivo (10 km² na rede completa, 500 km² nos rios principais) a 3,5 pt no Amazonas.
pub fn largura(completa: bool) -> String {
    let menor = if completa { "1" } else { "2.7" };
    format!("scale_linear(log10(area_km2), {menor}, 6.8, 0.4, 3.5)")
}

/// A área de drenagem mínima (km²) mostrada em cada faixa de escala, de longe para perto:
/// `(denominador, km²)` diz que, de 1:`denominador` para longe (até a faixa anterior), só aparecem
/// os trechos com pelo menos essa área. Mais perto que a última faixa, aparece tudo. Só para os
/// rios principais: a rede completa é mostrada inteira.
const FAIXAS: &[(f64, f64)] = &[(15_000_000.0, 20_000.0), (8_000_000.0, 5_000.0), (4_000_000.0, 2_000.0)];

/// Os filtros de exibição dos rios principais, por escala.
pub fn filtros() -> Value {
    let mut filtros = Vec::new();
    let mut longe: Option<f64> = None;
    for &(perto, area) in FAIXAS {
        let mut f = json!({
            "name": format!("Área de drenagem de {} ou mais", crate::zoom::km2(area)),
            "where": format!("area_km2 >= {area}"),
            "maxScale": perto,
        });
        if let Some(l) = longe {
            f["minScale"] = json!(l);
        }
        filtros.push(f);
        longe = Some(perto);
    }
    Value::Array(filtros)
}

pub const CITACAO: &str = "Barbedo, R.; Possantti, I.; Sorribas, M.; Paiva, R.; Collischonn, W. (2024), Reference Mean and Low Streamflow for all Brazilian Catchments Generated Using Machine Learning Models, Zenodo, doi:10.5281/zenodo.14217002; GeoParquet reordenado pelo BrasilData";

pub const LICENCA: &str = "CC BY 4.0";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_vazoes_e_as_camadas() {
        assert_eq!(Vazao::ler(None).unwrap(), Vazao::Q95);
        assert_eq!(Vazao::ler(Some("media")).unwrap(), Vazao::Media);
        assert!(Vazao::ler(Some("q7")).is_err());
        assert_eq!(Vazao::Q95.camada(true), "BrasilData: Vazão Q95 dos rios, L/s·km² (UFRGS)");
        for v in Vazao::TODAS {
            for completa in [true, false] {
                assert_eq!(da_camada(&v.camada(completa)), Some((v, completa)));
            }
        }
        assert_eq!(da_camada("BrasilData: Vazão nas estações (ANA)"), None);
        assert_eq!(da_camada("BrasilData: Vazão Q95 dos rios, L/s·km² (UFRGS, principais) (sem recorte)"), None);
    }

    #[test]
    fn a_rede_pelo_tamanho_da_area() {
        // Viçosa e a Zona da Mata têm a rede completa; Minas Gerais, os rios principais.
        assert!(cabe_a_rede_completa([-43.003, -20.838, -42.754, -20.655]));
        assert!(!cabe_a_rede_completa([-51.05, -22.93, -39.86, -14.23]));
        // Uma área comprida num lado só também não cabe.
        assert!(!cabe_a_rede_completa([-44.0, -20.0, -43.5, -17.5]));
    }

    #[test]
    fn o_estilo_tem_as_classes_em_ordem() {
        for v in Vazao::TODAS {
            let e: Value = serde_json::from_str(&v.estilo()).unwrap();
            let g = &e[0]["renderer"]["Graduated"];
            assert_eq!(g["field"], v.campo());
            assert_eq!(g["breaks"].as_array().unwrap().len(), v.classes().len());
            assert_eq!(g["class_labels"]["0"], v.classes()[0].1);
            assert!(v.classes().windows(2).all(|p| p[0].0 < p[1].0));
        }
    }

    #[test]
    fn os_filtros_se_encaixam() {
        let f = filtros();
        let f = f.as_array().unwrap();
        assert_eq!(f[0]["where"], "area_km2 >= 20000");
        assert!(f[0].get("minScale").is_none());
        for par in f.windows(2) {
            assert_eq!(par[1]["minScale"], par[0]["maxScale"]);
        }
        // Todos filtram mais do que o arquivo já garante.
        assert!(FAIXAS.iter().all(|(_, a)| *a > AREA_DOS_PRINCIPAIS));
    }
}
