//! O ICESat-2 da NASA: a altura do dossel e a altitude do terreno nos segmentos de 100 m do
//! ATL08 (versão 7), pelo comando `icesat2`.
//!
//! - **De onde:** o serviço de feições do Earthdata GIS da NASA (NSIDC), um ArcGIS público, sem
//!   login e com CORS, que responde em GeoJSON. Os dois temas do catálogo (`fontes.csv`) são a
//!   mesma camada com outro filtro; a escolha da janela (`variavel`) diz qual vem.
//! - **Por quê este:** o ATL08 da NSIDC vem em HDF5, que o módulo não lê, e o `host.fetch` não
//!   manda o token Earthdata. O SlideRule pede login no GitHub, e a API do OpenAltimetry não tem
//!   CORS nem documentação. O serviço é beta e traz um ciclo de 91 dias da órbita, de 10/12/2025 a
//!   12/03/2026.
//! - **Cores:** a altura do dossel em classes fixas (as mesmas em qualquer área, para comparar); a
//!   altitude do terreno em quantis da área, porque ela muda de dezenas a mais de mil metros.

use crate::pocos::Cores;

/// O tema da altura do dossel.
pub const DOSSEL: &str = "icesat2-dossel";
/// O tema da altitude do terreno.
pub const TERRENO: &str = "icesat2-terreno";

/// A `variavel` do comando e o tema de cada uma; a primeira é a padrão.
pub const VARIAVEIS: [(&str, &str); 2] = [("dossel", DOSSEL), ("terreno", TERRENO)];

/// O tema da `variavel` escolhida (vazia: a altura do dossel).
pub fn tema(variavel: Option<&str>) -> Result<&'static str, String> {
    let v = variavel.map(str::trim).unwrap_or_default().to_lowercase();
    if v.is_empty() {
        return Ok(VARIAVEIS[0].1);
    }
    VARIAVEIS.iter().find(|(nome, _)| *nome == v).map(|(_, t)| *t).ok_or_else(|| format!("variavel '{v}': use dossel ou terreno"))
}

/// A altura do dossel (`h_canopy`): a altura em que ficam 98% dos fótons do dossel acima do
/// terreno, em metros. De bege (sem dossel) a verde-escuro, como a do GEDI.
const ALTURA_DO_DOSSEL: Cores = Cores::PorClasse {
    campo: "h_canopy",
    limites: &[5.0, 10.0, 15.0, 20.0, 30.0],
    classes: &[
        ("#E6DCB4", "até 5 m"),
        ("#C4D68E", "de 5 a 10 m"),
        ("#8DBE6E", "de 10 a 15 m"),
        ("#4E9A4E", "de 15 a 20 m"),
        ("#22703A", "de 20 a 30 m"),
        ("#0B4A2A", "mais de 30 m"),
    ],
};

/// Como pintar a camada da altitude do terreno: quantis da área, uma cor por classe, da mais
/// baixa à mais alta. A rampa do RustGIS só faz as classes: as rampas prontas de relevo terminam
/// quase brancas, e a classe mais alta sumia no papel.
#[derive(Debug, PartialEq)]
pub struct Quantis {
    pub campo: &'static str,
    pub rampa: &'static str,
    pub cores: &'static [&'static str],
}

/// A altitude do terreno (`h_te_best_fit`), em metros sobre o elipsoide WGS84: as cores
/// hipsométricas, do verde das baixadas ao marrom das serras.
pub const ALTITUDE_DO_TERRENO: Quantis =
    Quantis { campo: "h_te_best_fit", rampa: "Terrain", cores: &["#1A7F3C", "#7FBF5A", "#D9D26A", "#D9A35A", "#A0643A", "#6B3A1E"] };

/// As cores fixas do tema `t`, se ele as tem (a altura do dossel).
pub fn cores(t: &str) -> Option<Cores> {
    (t == DOSSEL).then_some(ALTURA_DO_DOSSEL)
}

/// Os quantis do tema `t`, se ele é pintado assim (a altitude do terreno).
pub fn quantis(t: &str) -> Option<Quantis> {
    (t == TERRENO).then_some(ALTITUDE_DO_TERRENO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_escolha_da_o_tema() {
        assert_eq!(tema(None), Ok(DOSSEL));
        assert_eq!(tema(Some(" ")), Ok(DOSSEL));
        assert_eq!(tema(Some("Terreno")), Ok(TERRENO));
        assert!(tema(Some("biomassa")).unwrap_err().contains("dossel ou terreno"));
    }

    #[test]
    fn cada_tema_tem_um_jeito_de_pintar() {
        let Some(Cores::PorClasse { campo, limites, classes }) = cores(DOSSEL) else { panic!("o dossel tem classes fixas") };
        assert_eq!(campo, "h_canopy");
        assert_eq!(classes.len(), limites.len() + 1);
        assert!(limites.windows(2).all(|w| w[0] < w[1]));
        assert!(quantis(DOSSEL).is_none());
        let q = quantis(TERRENO).expect("o terreno vai em quantis");
        assert_eq!((q.campo, q.cores.len()), ("h_te_best_fit", 6));
        assert!(cores(TERRENO).is_none());
        assert!(cores("aneel-uhe").is_none() && quantis("aneel-uhe").is_none());
    }
}
