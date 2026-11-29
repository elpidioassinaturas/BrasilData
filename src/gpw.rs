//! As pastagens do mundo a 30 m, por ano de 2000 a 2024, do Global Pasture Watch (Land & Carbon Lab
//! e OpenGeoHub; Parente e outros, 2024; versão 2): a classe dominante (pastagem cultivada, natural ou
//! seminatural, ou vegetação arbustiva aberta) e a probabilidade de cada uma.
//!
//! - **De onde:** os COGs do mundo no S3 da OpenGeoHub (`s3.eu-central-1.wasabisys.com/arco`), um por
//!   camada e ano, listados no STAC do OpenLandMap, em WGS 84, 0,00025° (cerca de 30 m), `uint8`,
//!   blocos de 2048 e dez visões reduzidas; sem login, com CORS (`*`) e leitura por partes (conferido
//!   em 28/11/2026). O 255 é sem dado.
//! - **As classes:** 0 outro uso (sai), 1 pastagem cultivada (plantada ou manejada para o gado), 2
//!   pastagem natural ou seminatural, 3 vegetação arbustiva aberta (beta). As probabilidades vão de
//!   0 a 100.
//! - **Licença:** CC BY 4.0.

use crate::PREFIXO;
use crate::cog_global::Arquivo;

const BASE: &str = "https://s3.eu-central-1.wasabisys.com/arco";

pub const PRIMEIRO_ANO: i64 = 2000;
pub const ULTIMO_ANO: i64 = 2024;

/// O lado da célula, em graus, e quantas visões reduzidas os arquivos têm.
const LADO: f64 = 0.00025;
const PIRAMIDES: i32 = 10;

pub const LICENCA: &str = "CC BY 4.0";

/// Uma camada das pastagens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camada {
    Classe,
    Cultivada,
    Natural,
}

impl Camada {
    pub const TODAS: [Camada; 3] = [Camada::Classe, Camada::Cultivada, Camada::Natural];

    pub fn ler(v: Option<&str>) -> Result<Camada, String> {
        match v.map(str::trim).unwrap_or("classe") {
            "" | "classe" => Ok(Camada::Classe),
            "cultivada" => Ok(Camada::Cultivada),
            "natural" => Ok(Camada::Natural),
            o => Err(format!("a camada das pastagens é classe, cultivada ou natural, não '{o}'")),
        }
    }

    pub fn valor(self) -> &'static str {
        match self {
            Camada::Classe => "classe",
            Camada::Cultivada => "cultivada",
            Camada::Natural => "natural",
        }
    }

    /// O arquivo da camada no ano.
    pub fn arquivo(self, ano: i64) -> Arquivo {
        let nome = match self {
            Camada::Classe => "gpw_grassland_rf.med.filt.bthr_c_30m",
            Camada::Cultivada => "gpw_cultiv.grassland_rf.med.filt_p_30m",
            Camada::Natural => "gpw_nat.semi.grassland_rf.med.filt_p_30m",
        };
        Arquivo { url: format!("{BASE}/{nome}_{ano}0101_{ano}1231_go_epsg.4326_v2.tif"), graus: LADO, piramides: PIRAMIDES }
    }

    pub fn classes(self) -> bool {
        self == Camada::Classe
    }

    /// As faixas do `remap` da classe, que levam a 0 o que não é classe (o 255 e o resto), para a
    /// conta apagar junto com o 0 (outro uso). As probabilidades não passam por ela: o 255 vem
    /// declarado como sem dado no arquivo (conferido em 28/11/2026).
    pub fn marcas(self) -> serde_json::Value {
        serde_json::json!([[4, 256, 0]])
    }

    /// Se o 0 sai: na classe (outro uso) sim; nas probabilidades o 0 é dado, e o sem dado já vem
    /// declarado no arquivo.
    pub fn sem_o_zero(self) -> bool {
        self == Camada::Classe
    }

    pub fn faixa(self) -> (f64, f64) {
        match self {
            Camada::Classe => (1.0, 3.0),
            Camada::Cultivada | Camada::Natural => (0.0, 100.0),
        }
    }

    pub fn camada(self, ano: i64) -> String {
        match self {
            Camada::Classe => format!("{PREFIXO}Pastagens {ano} (Global Pasture Watch)"),
            Camada::Cultivada => format!("{PREFIXO}Probabilidade de pastagem cultivada {ano} (Global Pasture Watch)"),
            Camada::Natural => format!("{PREFIXO}Probabilidade de pastagem natural {ano} (Global Pasture Watch)"),
        }
    }

    pub fn janela_nome(self, ano: i64, k: i32) -> String {
        format!("{PREFIXO}GPW {} {ano} nível {k} (janela)", self.valor())
    }
}

/// O ano pedido, conferido (padrão: o mais recente).
pub fn conferir_ano(v: Option<f64>) -> Result<i64, String> {
    let Some(a) = v else { return Ok(ULTIMO_ANO) };
    let ano = a as i64;
    if a.fract() != 0.0 || !(PRIMEIRO_ANO..=ULTIMO_ANO).contains(&ano) {
        return Err(format!("o ano das pastagens vai de {PRIMEIRO_ANO} a {ULTIMO_ANO}"));
    }
    Ok(ano)
}

/// A camada e o ano da camada `nome`, se é das pastagens.
pub fn da_camada(nome: &str) -> Option<(Camada, i64)> {
    Camada::TODAS.into_iter().find_map(|c| (PRIMEIRO_ANO..=ULTIMO_ANO).find(|&a| c.camada(a) == nome).map(|a| (c, a)))
}

/// As classes: o valor, o nome e a cor.
pub const CLASSES: [(u8, &str, &str); 3] =
    [(1, "pastagem cultivada", "#f0a830"), (2, "pastagem natural ou seminatural", "#8fbc4f"), (3, "vegetação arbustiva aberta", "#b5a27a")];

pub fn chave() -> String {
    CLASSES.iter().map(|(v, n, _)| format!("{v} {n}")).collect::<Vec<_>>().join(", ")
}

pub fn qml() -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (v, nome, cor) in CLASSES {
        q.push_str(&format!(r#"<paletteEntry value="{v}" color="{cor}" alpha="255" label="{nome}"/>"#));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// A rampa das probabilidades.
pub const RAMPA: (&str, &str) =
    ("BrasilData: probabilidade de pastagem", "0 255 255 229\n25 247 252 185\n50 173 221 142\n75 65 171 93\n100 0 90 50");

pub fn citacao(c: Camada, ano: i64) -> String {
    format!(
        "Parente, L. et al. (2024), Global Pasture Watch: annual 30-m grassland class and extent maps, versão 2, Land & Carbon Lab e OpenGeoHub, doi:10.5281/zenodo.15646181; {} de {ano}; lido do S3 da OpenGeoHub",
        match c {
            Camada::Classe => "classe dominante",
            Camada::Cultivada => "probabilidade de pastagem cultivada",
            Camada::Natural => "probabilidade de pastagem natural ou seminatural",
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arquivos_anos_e_nomes() {
        assert_eq!(
            Camada::Classe.arquivo(2024).url,
            "https://s3.eu-central-1.wasabisys.com/arco/gpw_grassland_rf.med.filt.bthr_c_30m_20240101_20241231_go_epsg.4326_v2.tif"
        );
        assert!(Camada::Natural.arquivo(2000).url.contains("gpw_nat.semi.grassland_rf.med.filt_p_30m_20000101_20001231_"));
        assert_eq!(conferir_ano(None), Ok(2024));
        assert!(conferir_ano(Some(1999.0)).is_err() && conferir_ano(Some(2025.0)).is_err());
        for c in Camada::TODAS {
            assert_eq!(da_camada(&c.camada(2010)), Some((c, 2010)));
            assert_eq!(Camada::ler(Some(c.valor())), Ok(c));
        }
        assert!(qml().contains(r##"value="2" color="#8fbc4f""##));
        assert!(chave().starts_with("1 pastagem cultivada"));
    }
}
