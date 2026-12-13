//! As cores dos poços: os do SIAGAS (`sgb-siagas`) e os outorgados nos estados, da ANA
//! (`ana-outorgas-pocos`), pela escolha "Colorir por" da janela do comando (`cor`).

/// O tema dos poços do SIAGAS (SGB).
pub const SIAGAS: &str = "sgb-siagas";
/// O tema dos poços outorgados ou cadastrados nos estados (ANA, CNARH).
pub const OUTORGAS: &str = "ana-outorgas-pocos";

/// Como pintar a camada.
#[derive(Debug, PartialEq)]
pub enum Cores {
    /// Uma cor por valor do campo: (valor, cor). Os valores fora da lista ficam com a rampa.
    PorValor { campo: &'static str, cores: &'static [(&'static str, &'static str)] },
    /// Classes de número: os limites de cima de cada classe, menos a última, e a (cor, rótulo)
    /// de cada uma (uma a mais que os limites).
    PorClasse { campo: &'static str, limites: &'static [f64], classes: &'static [(&'static str, &'static str)] },
}

const SITUACAO_SIAGAS: Cores = Cores::PorValor {
    campo: "situacao",
    cores: &[
        ("Equipado", "#1F78B4"),
        ("Bombeando", "#33A02C"),
        ("Parado", "#B2DF8A"),
        ("Não instalado", "#FDBF6F"),
        ("Seco", "#E31A1C"),
        ("Abandonado", "#6A3D9A"),
        ("Fechado", "#CAB2D6"),
    ],
};

/// O valor do RustGIS para os poços sem o campo, numa cor por valor, e a cor deles (cinza claro).
pub const VAZIO: (&str, &str) = ("<Null>", "#DDDDDD");

/// A faixa de pH da água para consumo humano (6,0 a 9,0) é a da Portaria GM/MS nº 888/2021.
const PH: Cores = Cores::PorClasse {
    campo: "ph",
    limites: &[6.0, 9.0],
    classes: &[("#D7301F", "pH abaixo de 6 (ácida)"), ("#41AB5D", "pH de 6 a 9"), ("#6A51A3", "pH acima de 9 (alcalina)")],
};

const CONDUTIVIDADE: Cores = Cores::PorClasse {
    campo: "condutividade_eletrica_ms",
    limites: &[100.0, 300.0, 1000.0],
    classes: &[
        ("#C6DBEF", "até 100 µS/cm"),
        ("#6BAED6", "de 100 a 300 µS/cm"),
        ("#FD8D3C", "de 300 a 1.000 µS/cm"),
        ("#BD0026", "acima de 1.000 µS/cm"),
    ],
};

const VAZAO_ESPECIFICA: Cores = Cores::PorClasse {
    campo: "vazao_especifica_m",
    limites: &[0.1, 0.5, 2.0],
    classes: &[
        ("#DEEBF7", "até 0,1 m³/h/m"),
        ("#9ECAE1", "de 0,1 a 0,5 m³/h/m"),
        ("#4292C6", "de 0,5 a 2 m³/h/m"),
        ("#08519C", "acima de 2 m³/h/m"),
    ],
};

const PROFUNDIDADE: Cores = Cores::PorClasse {
    campo: "profundidade_m",
    limites: &[50.0, 100.0, 200.0],
    classes: &[("#FEE391", "até 50 m"), ("#FE9929", "de 50 a 100 m"), ("#CC4C02", "de 100 a 200 m"), ("#662506", "mais de 200 m")],
};

const FINALIDADE: Cores = Cores::PorValor {
    campo: "tfn_ds",
    cores: &[
        ("Consumo Humano", "#1F78B4"),
        ("Abastecimento Público", "#A6CEE3"),
        ("Irrigação", "#33A02C"),
        ("Criação Animal", "#B15928"),
        ("Indústria", "#6A3D9A"),
        ("Aquicultura em Tanque Escavado", "#FB9A99"),
        ("Mineração - Outros Processos Extrativos", "#8C6D31"),
        ("Mineração - Extração de Areia/Cascalho em Leito de Rio", "#BD9E39"),
        ("Termoelétrica", "#E7298A"),
        ("Serviços", "#FFD92F"),
        ("Outras", "#999999"),
    ],
};

const SITUACAO_OUTORGA: Cores = Cores::PorValor {
    campo: "tsp_ds",
    cores: &[
        ("Outorgado", "#1A9850"),
        ("Uso Insignificante", "#74ADD1"),
        ("Autorizado", "#A6D96A"),
        ("Inválido", "#999999"),
        ("Indeferido", "#D73027"),
        ("Outra", "#FDAE61"),
    ],
};

const VAZAO_MEDIA: Cores = Cores::PorClasse {
    campo: "int_qt_vazaomedia",
    limites: &[2.0, 5.0, 20.0],
    classes: &[("#DEEBF7", "até 2 m³/h"), ("#9ECAE1", "de 2 a 5 m³/h"), ("#4292C6", "de 5 a 20 m³/h"), ("#08519C", "acima de 20 m³/h")],
};

/// O limite do nitrato na água para consumo humano é 10 mg/L (como N), na Portaria GM/MS nº 888/2021.
const NITRATO: Cores = Cores::PorClasse {
    campo: "ama_qt_nitratos",
    limites: &[5.0, 10.0],
    classes: &[("#A1D99B", "nitrato até 5 mg/L"), ("#FDAE61", "nitrato de 5 a 10 mg/L"), ("#D7301F", "nitrato acima de 10 mg/L")],
};

/// As cores do tema `tema` pela escolha `cor` (vazia: a padrão). `None` para um tema que não é
/// de poços; `Err` para uma escolha que o tema não tem.
pub fn cores(tema: &str, cor: Option<&str>) -> Result<Option<Cores>, String> {
    let cor = cor.map(str::trim).unwrap_or_default();
    let c = match (tema, cor) {
        (SIAGAS, "" | "situacao") => SITUACAO_SIAGAS,
        (SIAGAS, "ph") => PH,
        (SIAGAS, "condutividade") => CONDUTIVIDADE,
        (SIAGAS, "vazao") => VAZAO_ESPECIFICA,
        (SIAGAS, "profundidade") => PROFUNDIDADE,
        (SIAGAS, c) => return Err(format!("cor '{c}': use situacao, ph, condutividade, vazao ou profundidade")),
        (OUTORGAS, "" | "finalidade") => FINALIDADE,
        (OUTORGAS, "situacao") => SITUACAO_OUTORGA,
        (OUTORGAS, "vazao") => VAZAO_MEDIA,
        (OUTORGAS, "nitrato") => NITRATO,
        (OUTORGAS, c) => return Err(format!("cor '{c}': use finalidade, situacao, vazao ou nitrato")),
        _ => return Ok(None),
    };
    Ok(Some(c))
}

/// O que o `layer.symbology` manual pede: o limite de cima de cada classe, a última fechada num
/// número que nenhum valor passa (sem ele, a última classe acaba no último limite).
pub fn limites_de_cima(limites: &[f64]) -> Vec<f64> {
    let mut v = limites.to_vec();
    v.push(1e15);
    v
}

/// O campo com o fim da validade do ato em AAAA-MM-DD, que se ordena (o da ANA vem em DD/MM/AAAA).
pub const FIM_DA_VALIDADE: &str = "fim_validade";

/// A expressão do RustGIS que escreve [`FIM_DA_VALIDADE`].
pub fn expressao_do_fim() -> &'static str {
    "if(length(out_dt_outorgafinal) = 10, concat(substr(out_dt_outorgafinal, 7, 4), '-', substr(out_dt_outorgafinal, 4, 2), '-', substr(out_dt_outorgafinal, 1, 2)))"
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{TEMAS, dialogos};

    /// Cada escolha da janela tem cores, e as classes têm uma cor a mais que os limites, que sobem.
    #[test]
    fn cada_escolha_tem_cores() {
        for (tema, escolhas) in [(SIAGAS, &dialogos::CORES_SIAGAS[..]), (OUTORGAS, &dialogos::CORES_OUTORGAS[..])] {
            assert!(TEMAS.iter().any(|t| t.id == tema), "{tema}");
            for (_, v) in escolhas {
                match cores(tema, Some(v)).unwrap().unwrap() {
                    Cores::PorClasse { limites, classes, .. } => {
                        assert_eq!(classes.len(), limites.len() + 1, "{tema} {v}");
                        assert!(limites.windows(2).all(|w| w[0] < w[1]), "{tema} {v}");
                    }
                    Cores::PorValor { cores, .. } => assert!(!cores.is_empty()),
                }
            }
            assert!(cores(tema, Some("azul")).is_err());
        }
        assert_eq!(limites_de_cima(&[6.0, 9.0]), vec![6.0, 9.0, 1e15]);
        assert_eq!(cores(SIAGAS, None).unwrap(), Some(SITUACAO_SIAGAS));
        assert_eq!(cores(OUTORGAS, Some(" ")).unwrap(), Some(FINALIDADE));
        assert_eq!(cores("solos", None).unwrap(), None);
    }

    /// O campo que pinta é um dos campos que o tema traz.
    #[test]
    fn os_campos_vem_no_pedido() {
        for (tema, escolhas) in [(SIAGAS, &dialogos::CORES_SIAGAS[..]), (OUTORGAS, &dialogos::CORES_OUTORGAS[..])] {
            let t = TEMAS.iter().find(|t| t.id == tema).unwrap();
            for (_, v) in escolhas {
                let campo = match cores(tema, Some(v)).unwrap().unwrap() {
                    Cores::PorClasse { campo, .. } | Cores::PorValor { campo, .. } => campo,
                };
                assert!(t.campos.split(',').any(|c| c == campo), "{tema}: {campo}");
            }
        }
        // A data final vem no pedido, para o fim da validade.
        let t = TEMAS.iter().find(|t| t.id == OUTORGAS).unwrap();
        assert!(t.campos.split(',').any(|c| c == "out_dt_outorgafinal"));
        assert!(expressao_do_fim().contains("out_dt_outorgafinal"));
    }
}
