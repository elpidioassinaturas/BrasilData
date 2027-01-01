//! Os rebanhos do Gridded Livestock of the World (GLW4, FAO): quantos animais por km² em 2020, a 5′
//! (cerca de 10 km), de seis espécies. É um modelo que reparte os totais dos censos, e não uma
//! contagem.
//!
//! Há também arquivos de 1 km na FAO, que ficam de fora: o de densidade aparece no catálogo sem
//! licença, e por município os dois acompanham a Pesquisa da Pecuária Municipal (PPM) do IBGE do mesmo
//! jeito (em Minas Gerais, r de 0,992 nos bovinos com um e com outro; conferido em 01/01/2027).

use crate::cog_global::Arquivo;
use crate::{PREFIXO, gaez};

/// Onde ficam os arquivos.
const NA_FAO: &str = "https://storage.googleapis.com/fao-gismgr-glw4-2020-data/DATA/GLW4-2020/MAPSET/D-DA/GLW4-2020.D-DA.";

/// A cópia do CGIAR Climate Data Hub: as mesmas células e os mesmos valores nas seis espécies, na
/// janela do Brasil (conferido em 01/01/2027).
const NA_CGIAR: &str = "https://digital-atlas.s3.amazonaws.com/cdh/data/glw4-2020/cog/glw4-2020-";

/// Os níveis de pirâmide que os dois têm (o da FAO tem um a mais).
const PIRAMIDES: i32 = 4;

/// O fim do nome de toda camada do GLW4.
const FIM: &str = " por km² em 2020 (GLW4, FAO)";

/// O lado da célula de 5′, como a FAO o diz.
pub const LADO: &str = "10 km";

/// Os valores que ficam, em cabeças por km².
pub const FAIXA: (f64, f64) = (0.0, 1.0e7);

pub const UNIDADE: &str = "cabeças/km²";

pub const CITACAO: &str = "FAO. Gridded livestock density (Global, 2020, 10 km), GLW4. https://data.apps.fao.org/catalog/dataset/9d1e149b-d63f-4213-978b-317a8eb42d02. Método: Gilbert, M. et al. (2018), Scientific Data 5, 180227, doi:10.1038/sdata.2018.227. Lido da FAO ou da cópia do CGIAR Climate Data Hub (os mesmos valores), recortado pela área.";

pub const LICENCA: &str = "CC BY 4.0 (FAO)";

/// A rampa (formato do GDAL, de 0 a 1 da escala).
pub const RAMPA: (&str, &str) = (
    "BrasilData: rebanhos",
    "0 255 255 229\n0.1 255 247 188\n0.25 254 227 145\n0.45 254 196 79\n0.65 236 112 20\n0.85 153 52 4\n1 102 37 6",
);

/// O retângulo de Santa Catarina.
const SANTA_CATARINA: [f64; 4] = [-53.84, -29.36, -48.35, -25.95];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Especie {
    Bovinos,
    Bufalos,
    Suinos,
    Galinhas,
    Caprinos,
    Ovinos,
}

impl Especie {
    pub const TODAS: [Especie; 6] =
        [Especie::Bovinos, Especie::Bufalos, Especie::Suinos, Especie::Galinhas, Especie::Caprinos, Especie::Ovinos];

    pub fn ler(t: &str) -> Option<Especie> {
        let t = t.trim().to_lowercase();
        Self::TODAS.into_iter().find(|e| e.valor() == t)
    }

    pub fn valor(self) -> &'static str {
        match self {
            Especie::Bovinos => "bovinos",
            Especie::Bufalos => "bufalos",
            Especie::Suinos => "suinos",
            Especie::Galinhas => "galinhas",
            Especie::Caprinos => "caprinos",
            Especie::Ovinos => "ovinos",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Especie::Bovinos => "Bovinos",
            Especie::Bufalos => "Búfalos",
            Especie::Suinos => "Suínos",
            Especie::Galinhas => "Galinhas",
            Especie::Caprinos => "Caprinos",
            Especie::Ovinos => "Ovinos",
        }
    }

    /// O código da espécie na FAO e o nome dela na cópia da CGIAR.
    fn codigos(self) -> (&'static str, &'static str) {
        match self {
            Especie::Bovinos => ("CTL", "cattle"),
            Especie::Bufalos => ("BFL", "buffalo"),
            Especie::Suinos => ("PGS", "pig"),
            Especie::Galinhas => ("CHK", "chicken"),
            Especie::Caprinos => ("GTS", "goat"),
            Especie::Ovinos => ("SHP", "sheep"),
        }
    }

    /// O máximo da escala de cores, arredondado, da ordem do percentil 98 das células com animais no
    /// Brasil.
    pub fn maximo(self) -> f64 {
        match self {
            Especie::Bovinos => 150.0,
            Especie::Bufalos => 2.0,
            Especie::Suinos => 50.0,
            Especie::Galinhas => 2000.0,
            Especie::Caprinos => 20.0,
            Especie::Ovinos => 50.0,
        }
    }

    /// Quantos números a barra de cores mostra, para eles saírem redondos.
    pub fn marcas(self) -> usize {
        match self {
            Especie::Bovinos | Especie::Suinos | Especie::Ovinos => 6,
            Especie::Bufalos | Especie::Galinhas | Especie::Caprinos => 5,
        }
    }

    pub fn arquivo(self) -> Arquivo {
        Arquivo { url: format!("{NA_FAO}{}.tif", self.codigos().0), graus: gaez::GRAUS_GROSSO, piramides: PIRAMIDES }
    }

    pub fn camada(self) -> String {
        format!("{PREFIXO}{}{FIM}", self.nome())
    }

    pub fn janela_nome(self, k: i32) -> String {
        format!("{PREFIXO}GLW4 (janela) {} {k}", self.codigos().0)
    }

    /// O que dizer de Santa Catarina quando a área `c` chega ao retângulo dela (que pega o norte do RS
    /// e o sul do PR): o GLW4 tem só uma parte dos animais
    /// que o IBGE conta no estado, menos nos bovinos e nos búfalos.
    pub fn aviso_de_santa_catarina(self, c: [f64; 4]) -> Option<String> {
        let s = SANTA_CATARINA;
        if c[0] >= s[2] || c[2] <= s[0] || c[1] >= s[3] || c[3] <= s[1] {
            return None;
        }
        let parte = match self {
            Especie::Bovinos | Especie::Bufalos => return None,
            Especie::Suinos => "5%",
            Especie::Galinhas => "8%",
            Especie::Caprinos => "25%",
            Especie::Ovinos => "15%",
        };
        Some(format!(
            "{}: se a área inclui Santa Catarina, não use a camada lá: o GLW4 tem só cerca de {parte} do rebanho que o IBGE contou no estado em 2020 (PPM)",
            self.nome()
        ))
    }
}

/// A espécie de uma camada do mapa.
pub fn da_camada(nome: &str) -> Option<Especie> {
    let meio = nome.strip_prefix(PREFIXO)?.strip_suffix(FIM)?;
    Especie::TODAS.into_iter().find(|e| e.nome() == meio)
}

/// O endereço, na cópia da CGIAR, do arquivo da FAO em `url`.
pub fn endereco_na_cgiar(url: &str) -> Option<String> {
    let codigo = url.strip_prefix(NA_FAO)?.strip_suffix(".tif")?;
    let e = Especie::TODAS.into_iter().find(|e| e.codigos().0 == codigo)?;
    Some(format!("{NA_CGIAR}{}.tif", e.codigos().1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_especie_tem_o_arquivo_a_copia_e_o_nome() {
        for e in Especie::TODAS {
            assert_eq!(Especie::ler(e.valor()), Some(e));
            assert_eq!(da_camada(&e.camada()), Some(e));
            assert!(endereco_na_cgiar(&e.arquivo().url).is_some(), "{e:?}");
        }
        assert_eq!(
            crate::outro_endereco(
                "https://storage.googleapis.com/fao-gismgr-glw4-2020-data/DATA/GLW4-2020/MAPSET/D-DA/GLW4-2020.D-DA.PGS.tif"
            )
            .as_deref(),
            Some("https://digital-atlas.s3.amazonaws.com/cdh/data/glw4-2020/cog/glw4-2020-pig.tif")
        );
        // Outro arquivo da FAO não tem a cópia.
        assert_eq!(crate::outro_endereco(&gaez::Indicador::Koppen.url(gaez::Periodo::P2001)), None);
        assert_eq!(da_camada("BrasilData: Bovinos"), None);
        assert_eq!(Especie::ler("cavalos"), None);
    }

    #[test]
    fn santa_catarina_tem_aviso_menos_nos_bovinos() {
        let chapeco = [-52.8, -27.3, -52.4, -26.9];
        let vicosa = [-43.0, -21.0, -42.7, -20.6];
        assert!(Especie::Suinos.aviso_de_santa_catarina(chapeco).unwrap().contains("5%"));
        // Erechim (RS), fora do estado mas no retângulo: o aviso é condicional.
        assert!(Especie::Suinos.aviso_de_santa_catarina([-52.4, -27.8, -52.1, -27.5]).unwrap().contains("se a área inclui"));
        assert_eq!(Especie::Bovinos.aviso_de_santa_catarina(chapeco), None);
        assert_eq!(Especie::Suinos.aviso_de_santa_catarina(vicosa), None);
    }
}
