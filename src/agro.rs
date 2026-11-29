//! A agroindústria do Brasil do WRI (Soft Commodity Infrastructure, Brazil): onde a produção é
//! armazenada, abatida e processada.
//!
//! - **De onde:** os GeoParquets do Source Cooperative (`tristangruppwri/soft-commodity-infrastructure`),
//!   em WGS 84, com a coluna `bbox`, sem login e com CORS (`*`): os silos de grãos da CONAB (18.802,
//!   com a capacidade estática em t), os frigoríficos e laticínios de inspeção federal (SIF, 1.514,
//!   geocodificados), os de inspeção estadual e municipal (SISBI, 11.582, pela Trase) e as usinas de
//!   açúcar e etanol da ANP (417, no centro do município). O RustGIS lê o arquivo no lugar e o
//!   plugin recorta pela área (conferido em 28/11/2026: 24 estabelecimentos em Viçosa).
//! - **Licença:** CC BY 4.0.

use crate::PREFIXO;

const BASE: &str = "https://data.source.coop/tristangruppwri/soft-commodity-infrastructure/facilities";

pub const LICENCA: &str = "CC BY 4.0";

/// O tipo de estabelecimento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Silos,
    FrigorificosSif,
    FrigorificosSisbi,
    Usinas,
}

impl Tipo {
    pub const TODOS: [Tipo; 4] = [Tipo::Silos, Tipo::FrigorificosSif, Tipo::FrigorificosSisbi, Tipo::Usinas];

    pub fn ler(v: Option<&str>) -> Result<Tipo, String> {
        match v.map(str::trim).unwrap_or("silos") {
            "" | "silos" => Ok(Tipo::Silos),
            "frigorificos-sif" => Ok(Tipo::FrigorificosSif),
            "frigorificos-sisbi" => Ok(Tipo::FrigorificosSisbi),
            "usinas" => Ok(Tipo::Usinas),
            o => Err(format!("o tipo é silos, frigorificos-sif, frigorificos-sisbi ou usinas, não '{o}'")),
        }
    }

    pub fn valor(self) -> &'static str {
        match self {
            Tipo::Silos => "silos",
            Tipo::FrigorificosSif => "frigorificos-sif",
            Tipo::FrigorificosSisbi => "frigorificos-sisbi",
            Tipo::Usinas => "usinas",
        }
    }

    pub fn url(self) -> String {
        let arquivo = match self {
            Tipo::Silos => "BR_intake_points",
            Tipo::FrigorificosSif => "BR_buyer_points",
            Tipo::FrigorificosSisbi => "BR_sisbi_points",
            Tipo::Usinas => "BR_mill_points",
        };
        format!("{BASE}/{arquivo}.parquet")
    }

    /// O nome da camada no mapa.
    pub fn camada(self) -> String {
        let o_que = match self {
            Tipo::Silos => "Silos e armazéns de grãos (CONAB)",
            Tipo::FrigorificosSif => "Frigoríficos e laticínios de inspeção federal (SIF)",
            Tipo::FrigorificosSisbi => "Frigoríficos e laticínios de inspeção estadual e municipal (SISBI)",
            Tipo::Usinas => "Usinas de açúcar e etanol (ANP)",
        };
        format!("{PREFIXO}{o_que}, WRI")
    }

    /// O que vem em cada ponto, para o aviso.
    pub fn campos(self) -> &'static str {
        match self {
            Tipo::Silos => "o operador, o tipo de armazém e a capacidade estática em t (campos operator, tipo e capacity_t)",
            Tipo::FrigorificosSif => "a empresa, o produto e a faixa de capacidade (campos razao_social, commodity e capacity_band)",
            Tipo::FrigorificosSisbi => "a empresa, o produto e o nível da inspeção (campos company, commodity e inspection_level)",
            Tipo::Usinas => "a usina e a capacidade em m³ por dia (razao_social e capacity_m3d); o ponto é o centro do município",
        }
    }
}

/// O tipo da camada `nome`, se é da agroindústria.
pub fn da_camada(nome: &str) -> Option<Tipo> {
    Tipo::TODOS.into_iter().find(|t| t.camada() == nome)
}

pub fn citacao(t: Tipo) -> String {
    let fonte = match t {
        Tipo::Silos => "silos e armazéns do Sistema de Cadastro Nacional de Unidades Armazenadoras da CONAB",
        Tipo::FrigorificosSif => "estabelecimentos de inspeção federal (SIF) do Ministério da Agricultura, geocodificados",
        Tipo::FrigorificosSisbi => "estabelecimentos do SISBI (inspeção estadual e municipal), pela Trase",
        Tipo::Usinas => "usinas de açúcar e etanol da ANP, no centro do município",
    };
    format!(
        "World Resources Institute (WRI), Soft Commodity Infrastructure (Brazil), Source Cooperative (tristangruppwri/soft-commodity-infrastructure, versão de 2026), CC BY 4.0: {fonte}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tipos_enderecos_e_nomes() {
        assert_eq!(Tipo::ler(None), Ok(Tipo::Silos));
        assert!(Tipo::ler(Some("cooperativas")).is_err());
        assert_eq!(
            Tipo::Silos.url(),
            "https://data.source.coop/tristangruppwri/soft-commodity-infrastructure/facilities/BR_intake_points.parquet"
        );
        for t in Tipo::TODOS {
            assert_eq!(Tipo::ler(Some(t.valor())), Ok(t));
            assert_eq!(da_camada(&t.camada()), Some(t));
        }
        assert_eq!(Tipo::Usinas.camada(), "BrasilData: Usinas de açúcar e etanol (ANP), WRI");
    }
}
