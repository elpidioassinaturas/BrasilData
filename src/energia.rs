//! As linhas de transmissão e as subestações do OpenStreetMap, pelo Overture Maps: a opção
//! `fonte=osm` dos comandos `linhas-energia` e `subestacoes`, que por padrão trazem as do IBGE
//! (BC250 2025).
//!
//! - **De onde:** o tema de infraestrutura (`base/infrastructure`) do Overture, só o de energia
//!   (`subtype = 'power'`), lido como as ruas ([`crate::rodovias`]): só a área, recortada, ou no
//!   lugar, numa grande demais.
//! - **Quanto a mais (medido em 01/01/2027, na versão 2026-12-16.0):** em Minas Gerais, 973
//!   subestações (o IBGE tem 38) e 41 mil km de linhas (16 mil no IBGE); em Sergipe, 81 (nenhuma no
//!   IBGE) e 2,7 mil km (700 km).
//! - **A tensão, o operador e o tipo da subestação** só existem nas etiquetas do OSM, um mapa
//!   (`source_tags`) que o RustGIS lê como um texto JSON quando o `columns` o pede. As classes saem
//!   dele com `LIKE`: a linguagem de expressões não tira um valor de um JSON (opengeos/RustGIS#6587).

use serde_json::{Value, json};

use crate::rodovias::Classe;

/// A coleção do tema no catálogo do Overture.
pub const COLECAO: &str = "base/infrastructure";

/// Mais arquivos que isto numa área: grande demais.
pub const MAX_ARQUIVOS: usize = 6;

/// O campo das etiquetas do OSM, um mapa.
pub const ETIQUETAS: &str = "source_tags";

/// Os campos de dentro de uma estrutura, com o nome para mostrar.
pub const COLUNAS: &[(&str, &str)] = &[("names.primary", "Nome"), (ETIQUETAS, "Etiquetas do OpenStreetMap")];

/// Lidas no lugar, mais longe que esta escala (1:N) as camadas somem: o RustGIS amostra as feições
/// da vista, e as linhas viriam em pedaços.
pub const NO_LUGAR_MAIS_LONGE: f64 = 250_000.0;

pub const CITACAO: &str = "© colaboradores do OpenStreetMap; tema de infraestrutura do Overture Maps Foundation (GeoParquet)";

pub const LICENCA: &str = crate::rodovias::LICENCA_OSM;

/// Uma das duas camadas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camada {
    Linhas,
    Subestacoes,
}

/// As classes de tensão das linhas: o nome e as tensões (em volts) da etiqueta `voltage`. São as que
/// as 16 mil linhas do OSM no Brasil têm (22/12/2026), e as dos países vizinhos, para uma vista
/// na fronteira.
const TENSOES: [(&str, &[u32]); 5] = [
    ("500 kV ou mais", &[500_000, 525_000, 600_000, 750_000, 765_000, 800_000]),
    ("330 a 440 kV", &[330_000, 345_000, 380_000, 400_000, 440_000]),
    ("220 e 230 kV", &[220_000, 230_000]),
    ("110 a 161 kV", &[110_000, 115_000, 132_000, 138_000, 145_000, 150_000, 161_000]),
    ("60 a 100 kV", &[60_000, 63_000, 66_000, 69_000, 72_000, 72_500, 88_000, 90_000, 100_000]),
];

/// A cor e a largura (pt) de cada classe de [`TENSOES`].
const TRACOS: [(&str, f64); 5] = [("#7a0177", 2.0), ("#c8102e", 1.7), ("#e8590c", 1.4), ("#2b6cb0", 1.1), ("#2f8f5b", 0.9)];

/// A condição (no SQL do RustGIS) das linhas com uma das `tensoes`. A etiqueta traz a tensão em
/// volts, e as de uma linha com mais de um circuito separadas por ponto e vírgula ("138000;69000").
fn com_tensao(tensoes: &[u32]) -> String {
    let uma = |v: &u32| format!("{ETIQUETAS} LIKE '%\"voltage\":\"{v}%' OR {ETIQUETAS} LIKE '%\"voltage\":\"%;{v}%'");
    tensoes.iter().map(uma).collect::<Vec<_>>().join(" OR ")
}

/// A condição das subestações de um dos `tipos` (a etiqueta `substation`).
fn do_tipo(tipos: &[&str]) -> String {
    tipos.iter().map(|t| format!("{ETIQUETAS} LIKE '%\"substation\":\"{t}\"%'")).collect::<Vec<_>>().join(" OR ")
}

impl Camada {
    /// A camada do OSM que o comando traz com a `fonte`, ou `None` para a do IBGE (o padrão) e para
    /// os outros comandos.
    pub fn da_fonte(comando: &str, fonte: Option<&str>) -> Result<Option<Self>, String> {
        let camada = match comando {
            "linhas-energia" => Self::Linhas,
            "subestacoes" => Self::Subestacoes,
            _ => return Ok(None),
        };
        match fonte.map(str::trim).unwrap_or_default() {
            "" | "ibge" => Ok(None),
            "osm" => Ok(Some(camada)),
            f => Err(format!("fonte '{f}': use ibge ou osm")),
        }
    }

    /// O nome da camada (com vários arquivos, uma por arquivo, " (parte N)").
    pub fn nome(self) -> &'static str {
        match self {
            Self::Linhas => "BrasilData: Linhas de energia (OpenStreetMap, Overture)",
            Self::Subestacoes => "BrasilData: Subestações de energia (OpenStreetMap, Overture)",
        }
    }

    /// O nome do estilo no projeto.
    pub fn estilo(self) -> &'static str {
        match self {
            Self::Linhas => "BrasilData: linhas de energia por tensão (OpenStreetMap)",
            Self::Subestacoes => "BrasilData: subestações por tipo (OpenStreetMap)",
        }
    }

    /// As feições do tema que são dela. Das linhas, saem os raros polígonos (em Minas e em volta, 9 de
    /// 8 mil, quase todos eletrodos de terra das linhas de corrente contínua): o `merge` e o `clip` os
    /// recusam, e lidos no lugar sairiam preenchidos.
    pub fn onde(self) -> &'static str {
        match self {
            Self::Linhas => "subtype = 'power' AND class IN ('power_line', 'cable', 'minor_line') AND $length IS NOT NULL",
            Self::Subestacoes => "subtype = 'power' AND class = 'substation'",
        }
    }

    /// O que ela traz, para os avisos.
    pub fn o_que(self) -> &'static str {
        match self {
            Self::Linhas => "linhas de energia",
            Self::Subestacoes => "subestações",
        }
    }

    /// As classes, da mais importante para a menos.
    pub fn classes(self) -> Vec<Classe> {
        let classe = |nome, condicao: String, cor, largura, tracejado| Classe {
            nome,
            // O catálogo é estático: as condições vivem até o fim do plugin (um por clique).
            condicao: Box::leak(condicao.into_boxed_str()),
            cor,
            largura,
            tracejado,
        };
        match self {
            Self::Linhas => {
                let mut v: Vec<Classe> = TENSOES
                    .iter()
                    .zip(TRACOS)
                    .map(|((nome, tensoes), (cor, largura))| classe(nome, com_tensao(tensoes), cor, largura, None))
                    .collect();
                v.push(classe("Rede de distribuição (menos de 60 kV)", rede(), "#8a6d3b", 0.7, None));
                v.push(classe("Sem tensão informada, ou outra", "TRUE".into(), "#8c8c8c", 0.7, Some([3.0, 1.5])));
                v
            }
            Self::Subestacoes => vec![
                classe("Transmissão", do_tipo(&["transmission", "converter"]), "#c8102e", 5.0, None),
                classe("Distribuição", do_tipo(&["distribution", "minor_distribution"]), "#2b6cb0", 4.0, None),
                classe("Industrial", do_tipo(&["industrial"]), "#e0a100", 4.0, None),
                classe("Usina", do_tipo(&["generation"]), "#2f8f5b", 4.0, None),
                classe("Transição (linha aérea e cabo)", do_tipo(&["transition"]), "#7a5195", 3.0, None),
                classe("Outra, ou sem tipo informado", "TRUE".into(), "#8c8c8c", 3.0, None),
            ],
        }
    }
}

/// O estilo das subestações, no formato do `style.add`, para uma camada do `tipo` (o do RustGIS).
/// Recortadas pela área, são pontos. Lidas no lugar, são polígonos de uns 100 m, numa camada que o
/// RustGIS pode dizer ser de linhas (o arquivo mistura os tipos): o contorno grosso faz deles um ponto.
pub fn estilo_das_subestacoes(tipo: &str) -> String {
    let c = Camada::Subestacoes;
    let classes = c.classes();
    let mut estilo: Value =
        serde_json::from_str(&crate::rodovias::estilo(c.estilo(), &classes, "class")).expect("o estilo das vias é um JSON");
    estilo[0]["geometry"] = json!(tipo);
    if tipo == "Point" {
        let ponto = |s: &mut Value, largura: f64| {
            s["size"] = json!(largura * 1.6);
            s["stroke"] = json!([255, 255, 255, 255]);
            s["stroke_width"] = json!(0.5);
        };
        let u = &mut estilo[0]["renderer"]["Unique"];
        for (i, classe) in classes.iter().enumerate() {
            ponto(&mut u["classes"][i][1], classe.largura);
        }
        ponto(&mut u["other"], 3.0);
    }
    estilo.to_string()
}

/// A condição da rede de distribuição: as linhas `minor_line` do OSM e as de tensão menor que 60 kV.
fn rede() -> String {
    format!("class = 'minor_line' OR {}", com_tensao(&[34_500, 33_000, 23_100, 23_000, 22_000, 13_800, 13_200, 11_900, 7_200]))
}

/// A camada de nome `nome`, se é uma destas.
pub fn da_camada(nome: &str) -> Option<Camada> {
    [Camada::Linhas, Camada::Subestacoes].into_iter().find(|c| nome.starts_with(c.nome()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_fonte_padrao_e_o_ibge() {
        for f in [None, Some(""), Some("ibge")] {
            assert_eq!(Camada::da_fonte("linhas-energia", f), Ok(None));
        }
        assert_eq!(Camada::da_fonte("linhas-energia", Some("osm")), Ok(Some(Camada::Linhas)));
        assert_eq!(Camada::da_fonte("subestacoes", Some(" osm ")), Ok(Some(Camada::Subestacoes)));
        assert!(Camada::da_fonte("subestacoes", Some("epe")).unwrap_err().contains("use ibge ou osm"));
        // Outro comando pode ter uma `fonte` com outros valores.
        assert_eq!(Camada::da_fonte("prodes", Some("gfw")), Ok(None));
    }

    #[test]
    fn as_classes_de_tensao() {
        let e = crate::rodovias::expressao(&Camada::Linhas.classes());
        assert!(e.starts_with("CASE WHEN source_tags LIKE '%\"voltage\":\"500000%'"));
        assert!(e.ends_with(" ELSE '7' END"));
        // O RustGIS aceita expressões de até 10.000 caracteres e cadeias de até 256 termos.
        assert!(e.len() < 10_000, "{}", e.len());
        // Cada tensão numa classe só, da maior para a menor.
        let todas: Vec<u32> = TENSOES.iter().flat_map(|(_, t)| t.iter().copied()).collect();
        let mut unicas = todas.clone();
        unicas.sort_unstable();
        unicas.dedup();
        assert_eq!(unicas.len(), todas.len());
        for par in TENSOES.windows(2) {
            assert!(par[0].1.iter().min() > par[1].1.iter().max());
        }
    }

    /// Se `texto` casa com o `padrao` do LIKE (só com `%`).
    fn casa(texto: &str, padrao: &str) -> bool {
        match padrao.split_once('%') {
            None => texto == padrao,
            Some((antes, resto)) => {
                texto.strip_prefix(antes).is_some_and(|t| (0..=t.len()).any(|i| t.is_char_boundary(i) && casa(&t[i..], resto)))
            }
        }
    }

    /// A classe de uma feição da `camada`, pelas condições dela, na ordem.
    fn classe_de(camada: Camada, class: &str, etiquetas: &str) -> &'static str {
        let vale = |condicao: &str| {
            condicao.split(" OR ").any(|t| match t.split_once(" LIKE ") {
                Some((campo, padrao)) => {
                    assert_eq!(campo, ETIQUETAS);
                    casa(etiquetas, padrao.trim_matches('\''))
                }
                None => t == "TRUE" || t == format!("class = '{class}'"),
            })
        };
        camada.classes().into_iter().find(|c| vale(c.condicao)).unwrap().nome
    }

    #[test]
    fn a_classe_e_a_da_maior_tensao() {
        let de = |class: &str, v: &str| classe_de(Camada::Linhas, class, &format!(r#"{{"power":"line","voltage":"{v}","wires":"3"}}"#));
        for (v, classe) in [
            ("500000", "500 kV ou mais"),
            ("600000", "500 kV ou mais"),
            ("330000", "330 a 440 kV"),
            ("230000;138000", "220 e 230 kV"),
            ("138000;230000", "220 e 230 kV"),
            ("138000", "110 a 161 kV"),
            ("132000", "110 a 161 kV"),
            ("110000", "110 a 161 kV"),
            ("69000;138000", "110 a 161 kV"),
            ("69000", "60 a 100 kV"),
            ("72500", "60 a 100 kV"),
            ("13800", "Rede de distribuição (menos de 60 kV)"),
            ("33000", "Rede de distribuição (menos de 60 kV)"),
            ("13800;69000", "60 a 100 kV"),
            ("50", "Sem tensão informada, ou outra"),
        ] {
            assert_eq!(de("power_line", v), classe, "{v}");
        }
        // A tensão manda no tipo; sem ela, a `minor_line` é rede, e a linha fica sem tensão.
        assert_eq!(de("minor_line", "138000"), "110 a 161 kV");
        assert_eq!(classe_de(Camada::Linhas, "minor_line", r#"{"power":"minor_line"}"#), "Rede de distribuição (menos de 60 kV)");
        assert_eq!(classe_de(Camada::Linhas, "power_line", r#"{"cables":"3"}"#), "Sem tensão informada, ou outra");
    }

    #[test]
    fn a_classe_da_subestacao_e_a_do_tipo() {
        let de = |t: &str| classe_de(Camada::Subestacoes, "substation", &format!(r#"{{"power":"substation","substation":"{t}"}}"#));
        assert_eq!(de("transmission"), "Transmissão");
        assert_eq!(de("minor_distribution"), "Distribuição");
        assert_eq!(de("industrial"), "Industrial");
        assert_eq!(de("traction"), "Outra, ou sem tipo informado");
    }

    #[test]
    fn o_estilo_das_subestacoes_segue_o_tipo_da_camada() {
        for tipo in ["Point", "Polygon", "Polyline"] {
            let s: Value = serde_json::from_str(&estilo_das_subestacoes(tipo)).unwrap();
            assert_eq!(s[0]["geometry"], tipo);
            let u = &s[0]["renderer"]["Unique"];
            assert_eq!(u["classes"].as_array().unwrap().len(), 6);
            assert_eq!(u["class_labels"]["1"], "Transmissão");
            assert!(u["expression"].as_str().unwrap().contains("\"substation\":\"industrial\""));
            // Um ponto tem tamanho; uma linha ou um polígono, o contorno da cor da classe.
            assert_eq!(u["classes"][0][1]["size"] == 0.0, tipo != "Point");
            assert_eq!(u["classes"][0][1]["stroke"] == json!([200, 16, 46, 255]), tipo != "Point");
        }
    }

    #[test]
    fn as_camadas() {
        assert_eq!(da_camada(Camada::Linhas.nome()), Some(Camada::Linhas));
        assert_eq!(da_camada(&format!("{} (parte 2)", Camada::Subestacoes.nome())), Some(Camada::Subestacoes));
        assert_eq!(da_camada("BrasilData: Subestações de energia (BC250 2025)"), None);
        // Os polígonos entre as linhas, que o `merge` e o `clip` recusam.
        assert!(Camada::Linhas.onde().ends_with("AND $length IS NOT NULL"));
    }
}
