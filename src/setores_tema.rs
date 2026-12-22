//! Os temas dos setores censitários de 2022, além das pessoas e dos domicílios que a malha do IBGE
//! já traz: água, esgoto, lixo, alfabetização, cor ou raça, idade e renda.
//!
//! - **De onde:** as tabelas do universo do IBGE por setor, juntadas em Parquet por terceiros. O
//!   RustGIS (0.10.0 ou mais novo) lê o rodapé do arquivo e só as colunas pedidas
//!   (`layer.addUrl` com `fields`): para 3 das 1.356 colunas, cerca de 9 MB em vez de 302 MB
//!   (medido em 21/12/2026).
//!   - Os temas do questionário básico: Forcel (2026), doi:10.5281/zenodo.23599214, na cópia do
//!     Hugging Face, que aceita pedidos de páginas web (CORS).
//!   - A renda do responsável: o `censobr` do Ipea, no GitHub, que não aceita (só no desktop).
//! - **O sigilo:** o IBGE troca por `X` os valores pequenos de um setor. Um setor com `X` numa das
//!   colunas do tema fica sem valor: não é zero.

/// Um arquivo de tabelas por setor e o campo do código do setor nele.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arquivo {
    Universo,
    Renda,
}

impl Arquivo {
    pub fn url(self) -> &'static str {
        match self {
            Arquivo::Universo => {
                "https://huggingface.co/datasets/Zenodo-ML/Brazilian-Population-Census-2022-Census-Tract-Aggregates/resolve/main/UNIVERSO_2022_NACIONAL.parquet"
            }
            Arquivo::Renda => "https://github.com/ipea/censobr/releases/download/v0.5.0/2022_tracts_ResponsavelRenda_v0.5.0.parquet",
        }
    }

    pub fn chave(self) -> &'static str {
        match self {
            Arquivo::Universo => "CD_SETOR",
            Arquivo::Renda => "code_tract",
        }
    }

    fn citacao(self) -> &'static str {
        match self {
            Arquivo::Universo => "Tabelas reunidas por Forcel (2026), doi:10.5281/zenodo.23599214, CC BY 4.0",
            Arquivo::Renda => "Tabela do pacote censobr (Ipea)",
        }
    }
}

/// Um tema dos setores: o valor do parâmetro, o nome na camada, o campo que ganha, as colunas do
/// arquivo, a conta e o que ela é.
#[derive(Debug, PartialEq, Eq)]
pub struct Tema {
    pub id: &'static str,
    pub nome: &'static str,
    pub campo: &'static str,
    pub arquivo: Arquivo,
    pub colunas: &'static [&'static str],
    pub conta: &'static str,
    pub o_que: &'static str,
}

pub const TEMAS: &[Tema] = &[
    Tema {
        id: "agua",
        nome: "água da rede geral",
        campo: "agua_rede_pct",
        arquivo: Arquivo::Universo,
        colunas: &["DOM1_V00001", "DOM2_V00111"],
        conta: "100 * DOM2_V00111 / DOM1_V00001",
        o_que: "% dos domicílios particulares permanentes ocupados que usam a rede geral de água (V00111 / V00001)",
    },
    Tema {
        id: "esgoto",
        nome: "esgoto na rede",
        campo: "esgoto_rede_pct",
        arquivo: Arquivo::Universo,
        colunas: &["DOM1_V00001", "DOM2_V00309"],
        conta: "100 * DOM2_V00309 / DOM1_V00001",
        o_que: "% dos domicílios particulares permanentes ocupados com esgoto na rede geral ou pluvial (V00309 / V00001); não conta a fossa ligada à rede",
    },
    Tema {
        id: "lixo",
        nome: "lixo coletado",
        campo: "lixo_coletado_pct",
        arquivo: Arquivo::Universo,
        colunas: &["DOM1_V00001", "DOM2_V00397"],
        conta: "100 * DOM2_V00397 / DOM1_V00001",
        o_que: "% dos domicílios particulares permanentes ocupados com lixo coletado no domicílio (V00397 / V00001); não conta a caçamba",
    },
    Tema {
        id: "alfabetizacao",
        nome: "alfabetização",
        campo: "alfabetizados_pct",
        arquivo: Arquivo::Universo,
        colunas: &["ALF_V00900", "ALF_V00901"],
        conta: "100 * ALF_V00900 / (to_real(ALF_V00900) + to_real(ALF_V00901))",
        o_que: "% das pessoas de 15 anos ou mais que sabem ler e escrever (V00900 / (V00900 + V00901))",
    },
    Tema {
        id: "negros",
        nome: "pretos e pardos",
        campo: "negros_pct",
        arquivo: Arquivo::Universo,
        colunas: &["DEM_V01006", "COR_V01318", "COR_V01320"],
        conta: "100 * (to_real(COR_V01318) + to_real(COR_V01320)) / DEM_V01006",
        o_que: "% dos moradores de cor ou raça preta ou parda ((V01318 + V01320) / V01006)",
    },
    Tema {
        id: "criancas",
        nome: "crianças de 0 a 14 anos",
        campo: "criancas_pct",
        arquivo: Arquivo::Universo,
        colunas: &["DEM_V01006", "DEM_V01031", "DEM_V01032", "DEM_V01033"],
        conta: "100 * (to_real(DEM_V01031) + to_real(DEM_V01032) + to_real(DEM_V01033)) / DEM_V01006",
        o_que: "% dos moradores de 0 a 14 anos ((V01031 + V01032 + V01033) / V01006)",
    },
    Tema {
        id: "idosos",
        nome: "pessoas de 60 anos ou mais",
        campo: "idosos_pct",
        arquivo: Arquivo::Universo,
        colunas: &["DEM_V01006", "DEM_V01040", "DEM_V01041"],
        conta: "100 * (to_real(DEM_V01040) + to_real(DEM_V01041)) / DEM_V01006",
        o_que: "% dos moradores de 60 anos ou mais ((V01040 + V01041) / V01006)",
    },
    Tema {
        id: "renda",
        nome: "renda do responsável",
        campo: "renda_resp",
        arquivo: Arquivo::Renda,
        colunas: &["V06004"],
        conta: "V06004",
        o_que: "rendimento nominal médio mensal, em R$, dos responsáveis com rendimento (V06004)",
    },
];

/// O tema do parâmetro `tema`: sem ele, ou `basico`, só as pessoas e os domicílios da malha.
pub fn ler(v: Option<&str>) -> Result<Option<&'static Tema>, String> {
    match v.map(str::trim).unwrap_or("basico") {
        "" | "basico" => Ok(None),
        o => {
            TEMAS.iter().find(|t| t.id == o).map(Some).ok_or_else(|| {
                format!("o tema '{o}' não existe: use basico, {}", TEMAS.iter().map(|t| t.id).collect::<Vec<_>>().join(", "))
            })
        }
    }
}

/// O tema da camada `nome` (já sem o prefixo do plugin), pelo nome que o comando dá a ela.
pub fn da_camada(nome: &str) -> Option<&'static Tema> {
    TEMAS.iter().find(|t| nome.contains(&format!(": {} (", t.nome)))
}

impl Tema {
    /// A tabela solta com as colunas do tema, enquanto o comando roda.
    pub fn tabela(&self) -> String {
        format!("{}Censo 2022, tabela de {}", crate::PREFIXO, self.nome)
    }

    pub fn citacao(&self) -> String {
        format!("{}; {}: {}", self.arquivo.citacao(), self.campo, self.o_que)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conta_usa_todas_as_colunas_do_tema() {
        for t in TEMAS {
            for c in t.colunas {
                assert!(t.conta.contains(c), "{}: {c}", t.id);
            }
            assert!(crate::layout::COROPLETICOS.iter().any(|c| c.0 == t.campo), "{} sem mapa no layout", t.campo);
        }
    }

    #[test]
    fn le_o_tema_e_acha_a_camada_dele() {
        assert_eq!(ler(None).unwrap(), None);
        assert_eq!(ler(Some("basico")).unwrap(), None);
        assert_eq!(ler(Some("esgoto")).unwrap().unwrap().campo, "esgoto_rede_pct");
        assert!(ler(Some("telhado")).unwrap_err().contains("basico, agua"));
        assert_eq!(da_camada("Setores censitários 2022: lixo coletado (MG)").unwrap().id, "lixo");
        assert_eq!(da_camada("Setores censitários 2022 (MG)"), None);
    }
}
