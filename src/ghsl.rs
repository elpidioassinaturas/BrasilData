//! Os assentamentos humanos de 1975 a 2030 do GHSL (Global Human Settlement Layer, Comissão Europeia,
//! JRC, versão R2023A): a população, a área construída e o grau de urbanização de 5 em 5 anos (2025
//! e 2030 são projeções), e a altura das construções em 2018.
//!
//! - **De onde:** o balde aberto `jrc-ghsl` da AWS, um COG do mundo por camada e ano, em WGS 84, sem
//!   login, com CORS (`*`) e leitura por partes (conferido em 28/11/2026): a população e a área
//!   construída a 3″ (cerca de 90 m), a urbanização a 30″ (cerca de 1 km) e a altura a 3″.
//! - **Os valores:** a população vem em pessoas por célula e a área construída em m² por célula; o
//!   plugin as passa a habitantes por km² e a % da célula, com a área da célula na latitude do meio
//!   da área. A altura média das construções vem em metros (0 onde não há construção, que sai). A
//!   urbanização é uma classe do grau de urbanização da ONU (de 10, água, a 30, centro urbano).
//! - **Licença:** CC BY 4.0.

use crate::PREFIXO;
use crate::cog_global::Arquivo;

const BASE: &str = "https://jrc-ghsl.s3.eu-central-1.amazonaws.com";

/// Os anos (épocas) das séries de 5 em 5 anos.
pub const PRIMEIRO_ANO: i64 = 1975;
pub const ULTIMO_ANO: i64 = 2030;
pub const ANO_PADRAO: i64 = 2020;

/// O ano da altura das construções.
pub const ANO_DA_ALTURA: i64 = 2018;

/// A área de uma célula de 3″ no equador, em km² (1/1200° de 111,32 km, ao quadrado).
const KM2_3SS: f64 = 0.092_766_666_7 * 0.092_766_666_7;

pub const LICENCA: &str = "CC BY 4.0";

/// Uma camada do GHSL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camada {
    Populacao,
    Construido,
    Altura,
    Urbanizacao,
}

impl Camada {
    pub const TODAS: [Camada; 4] = [Camada::Populacao, Camada::Construido, Camada::Altura, Camada::Urbanizacao];

    /// A camada do parâmetro `camada` (padrão: a população).
    pub fn ler(v: Option<&str>) -> Result<Camada, String> {
        match v.map(str::trim).unwrap_or("populacao") {
            "" | "populacao" => Ok(Camada::Populacao),
            "construido" => Ok(Camada::Construido),
            "altura" => Ok(Camada::Altura),
            "urbanizacao" => Ok(Camada::Urbanizacao),
            o => Err(format!("a camada do GHSL é populacao, construido, altura ou urbanizacao, não '{o}'")),
        }
    }

    pub fn valor(self) -> &'static str {
        match self {
            Camada::Populacao => "populacao",
            Camada::Construido => "construido",
            Camada::Altura => "altura",
            Camada::Urbanizacao => "urbanizacao",
        }
    }

    /// O ano conferido: o pedido (de 5 em 5, de 1975 a 2030) ou o padrão; a altura só tem 2018.
    pub fn conferir_ano(self, v: Option<f64>) -> Result<i64, String> {
        if self == Camada::Altura {
            return match v {
                None => Ok(ANO_DA_ALTURA),
                Some(a) if a == ANO_DA_ALTURA as f64 => Ok(ANO_DA_ALTURA),
                Some(_) => Err("a altura das construções do GHSL só tem 2018".into()),
            };
        }
        let Some(a) = v else { return Ok(ANO_PADRAO) };
        let ano = a as i64;
        if a.fract() != 0.0 || !(PRIMEIRO_ANO..=ULTIMO_ANO).contains(&ano) || ano % 5 != 0 {
            return Err(format!("o ano do GHSL vai de {PRIMEIRO_ANO} a {ULTIMO_ANO}, de 5 em 5 (2025 e 2030 são projeções)"));
        }
        Ok(ano)
    }

    /// O arquivo da camada no ano.
    pub fn arquivo(self, ano: i64) -> Arquivo {
        let (pasta, nome, graus, piramides) = match self {
            Camada::Populacao => {
                (format!("ghs-pop/r2023a/4326/3asec/{ano}"), format!("GHS_POP_E{ano}_GLOBE_R2023A_4326_3ss_V1_0.tif"), 1.0 / 1200.0, 5)
            }
            Camada::Construido => (
                format!("ghs-built-s/r2023a/4326/3asec/{ano}"),
                format!("GHS_BUILT_S_E{ano}_GLOBE_R2023A_4326_3ss_V1_0.tif"),
                1.0 / 1200.0,
                11,
            ),
            Camada::Altura => (
                "ghs-built-h-anbh/r2023a/4326/3asec/2018".into(),
                "GHS_BUILT_H_ANBH_E2018_GLOBE_R2023A_4326_3ss_V1_0.tif".into(),
                1.0 / 1200.0,
                11,
            ),
            Camada::Urbanizacao => {
                (format!("ghs-smod/r2023a/4326/30asec/{ano}"), format!("GHS_SMOD_E{ano}_GLOBE_R2023A_4326_30ss_V2_0.tif"), 1.0 / 120.0, 5)
            }
        };
        Arquivo { url: format!("{BASE}/{pasta}/{nome}"), graus, piramides }
    }

    /// Por quanto o valor do arquivo se divide na latitude `lat` (habitantes por km², % da célula).
    pub fn divisor(self, lat: f64) -> f64 {
        let km2 = KM2_3SS * lat.to_radians().cos();
        match self {
            Camada::Populacao => km2,
            Camada::Construido => km2 * 1e6 / 100.0,
            Camada::Altura | Camada::Urbanizacao => 1.0,
        }
    }

    /// Os valores que ficam, na unidade.
    pub fn faixa(self) -> (f64, f64) {
        match self {
            Camada::Populacao => (0.0, 1e6),
            Camada::Construido => (0.0, 100.0),
            Camada::Altura => (0.01, 500.0),
            Camada::Urbanizacao => (10.0, 30.0),
        }
    }

    /// Se o 0 sai (a altura: onde não há construção).
    pub fn sem_o_zero(self) -> bool {
        self == Camada::Altura
    }

    pub fn classes(self) -> bool {
        self == Camada::Urbanizacao
    }

    pub fn unidade(self) -> &'static str {
        match self {
            Camada::Populacao => "hab./km²",
            Camada::Construido => "% da célula",
            Camada::Altura => "m",
            Camada::Urbanizacao => "",
        }
    }

    /// A rampa (nome e cores no formato do GDAL) e a escala das cores.
    pub fn rampa(self) -> (&'static str, &'static str, (f64, f64)) {
        match self {
            Camada::Populacao => (
                "BrasilData: população (GHSL)",
                "0 255 255 229\n50 255 237 160\n250 254 178 76\n1000 253 141 60\n3000 240 59 32\n10000 189 0 38\n20000 100 0 40",
                (0.0, 20000.0),
            ),
            Camada::Construido => (
                "BrasilData: área construída (GHSL)",
                "0 255 255 255\n5 254 224 210\n20 252 146 114\n40 222 45 38\n70 165 15 21\n100 70 0 0",
                (0.0, 100.0),
            ),
            Camada::Altura => (
                "BrasilData: altura das construções (GHSL)",
                "0 255 255 204\n3 255 237 160\n6 254 178 76\n10 253 141 60\n20 227 26 28\n40 128 0 38",
                (0.0, 40.0),
            ),
            Camada::Urbanizacao => ("", "", (10.0, 30.0)),
        }
    }

    /// O nome da camada no mapa.
    pub fn camada(self, ano: i64) -> String {
        match self {
            Camada::Populacao => format!("{PREFIXO}População {ano} (GHSL, habitantes por km²)"),
            Camada::Construido => format!("{PREFIXO}Área construída {ano} (GHSL, % da célula)"),
            Camada::Altura => format!("{PREFIXO}Altura das construções {ano} (GHSL)"),
            Camada::Urbanizacao => format!("{PREFIXO}Grau de urbanização {ano} (GHSL)"),
        }
    }

    /// O nome da janela no nível `k`.
    pub fn janela_nome(self, ano: i64, k: i32) -> String {
        format!("{PREFIXO}GHSL {} {ano} nível {k} (janela)", self.valor())
    }
}

/// A camada e o ano da camada `nome`, se é do GHSL.
pub fn da_camada(nome: &str) -> Option<(Camada, i64)> {
    for c in Camada::TODAS {
        for ano in (PRIMEIRO_ANO..=ULTIMO_ANO).step_by(5).chain([ANO_DA_ALTURA]) {
            if c.camada(ano) == nome {
                return Some((c, ano));
            }
        }
    }
    None
}

/// As classes do grau de urbanização: o valor, o nome e a cor (as do GHSL).
pub const CLASSES_SMOD: [(u8, &str, &str); 8] = [
    (30, "centro urbano", "#ff0000"),
    (23, "aglomerado urbano denso", "#732600"),
    (22, "aglomerado urbano semidenso", "#a87000"),
    (21, "suburbano ou periurbano", "#ffff00"),
    (13, "vila (aglomerado rural)", "#375623"),
    (12, "rural de baixa densidade", "#abcd66"),
    (11, "rural de muito baixa densidade", "#cdf57a"),
    (10, "água", "#7ab6f5"),
];

/// A chave das classes do grau de urbanização, para o aviso.
pub fn chave_smod() -> String {
    CLASSES_SMOD.iter().map(|(v, n, _)| format!("{v} {n}")).collect::<Vec<_>>().join(", ")
}

/// O estilo do grau de urbanização (paleta com os nomes), para o `style.importQgis`.
pub fn qml_smod() -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (v, nome, cor) in CLASSES_SMOD {
        q.push_str(&format!(r#"<paletteEntry value="{v}" color="{cor}" alpha="255" label="{nome}"/>"#));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

pub fn citacao(c: Camada, ano: i64) -> String {
    let produto = match c {
        Camada::Populacao => "GHS-POP R2023A, GHS population grid multitemporal (1975-2030)",
        Camada::Construido => "GHS-BUILT-S R2023A, GHS built-up surface grid (1975-2030)",
        Camada::Altura => "GHS-BUILT-H R2023A, GHS building height, 2018",
        Camada::Urbanizacao => {
            "GHS-SMOD R2023A, GHS settlement layers, application of the Degree of Urbanisation methodology (stage I) (1975-2030)"
        }
    };
    format!("European Commission, Joint Research Centre (JRC) (2023), {produto}; época de {ano}; lido do balde aberto jrc-ghsl da AWS")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anos_arquivos_e_nomes() {
        assert_eq!(Camada::Populacao.conferir_ano(None), Ok(2020));
        assert_eq!(Camada::Urbanizacao.conferir_ano(Some(1975.0)), Ok(1975));
        assert!(Camada::Populacao.conferir_ano(Some(2018.0)).is_err());
        assert!(Camada::Populacao.conferir_ano(Some(2035.0)).is_err());
        assert_eq!(Camada::Altura.conferir_ano(None), Ok(2018));
        assert!(Camada::Altura.conferir_ano(Some(2020.0)).is_err());
        assert_eq!(
            Camada::Urbanizacao.arquivo(2020).url,
            "https://jrc-ghsl.s3.eu-central-1.amazonaws.com/ghs-smod/r2023a/4326/30asec/2020/GHS_SMOD_E2020_GLOBE_R2023A_4326_30ss_V2_0.tif"
        );
        assert!(
            Camada::Populacao.arquivo(1990).url.ends_with("/ghs-pop/r2023a/4326/3asec/1990/GHS_POP_E1990_GLOBE_R2023A_4326_3ss_V1_0.tif")
        );
        for c in Camada::TODAS {
            let ano = c.conferir_ano(None).unwrap();
            assert_eq!(da_camada(&c.camada(ano)), Some((c, ano)));
            assert_eq!(Camada::ler(Some(c.valor())), Ok(c));
        }
        assert!(Camada::ler(Some("volume")).is_err());
        assert!(qml_smod().contains(r##"value="30" color="#ff0000""##));
    }

    #[test]
    fn a_densidade_vem_da_area_da_celula() {
        // Em Viçosa (20,75° S), a célula de 3″ tem cerca de 0,0080 km².
        let d = Camada::Populacao.divisor(-20.75);
        assert!((d - 0.008_046).abs() < 1e-5, "{d}");
        // 61 pessoas na célula do centro: uns 7.600 hab./km².
        assert!((61.0 / d - 7581.0).abs() < 20.0);
        assert!((Camada::Construido.divisor(0.0) - 86.06).abs() < 0.1);
        assert_eq!(Camada::Altura.divisor(-20.0), 1.0);
    }
}
