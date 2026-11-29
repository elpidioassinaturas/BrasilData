//! A hidrografia em alta resolução da FBDS (Fundação Brasileira para o Desenvolvimento
//! Sustentável), do Mapeamento em Alta Resolução dos Biomas Brasileiros, por município.
//!
//! - **De onde:** o repositório público `geo.fbds.org.br` (um h5ai), sem login, com os shapefiles
//!   soltos de cada município em `{UF}/{PASTA}/HIDROGRAFIA/{UF}_{código}_RIOS_SIMPLES.shp` (e
//!   `_RIOS_DUPLOS`, `_MASSAS_DAGUA`, `_NASCENTES`) e as APPs ripárias em `{UF}/{PASTA}/APP/`
//!   (`_APP`, e `_APP_USO`, a APP cortada pelo uso do solo). A pasta tem o nome do município, não o
//!   código ([`pasta`]); os arquivos, o código. Cada arquivo está no UTM SIRGAS 2000 do fuso do
//!   município, e o RustGIS 0.8.0 lê um `.shp` pelo endereço, com o `.dbf`, o `.shx` e o `.prj` ao
//!   lado (conferido em 29/11/2026: 932 trechos de rio em Viçosa).
//! - **O dado:** a escala é 1:25.000, das imagens RapidEye (5 m) de 2013 em diante, vetorizadas;
//!   rios de margem simples (linhas, com `COMP_KM`), de margem dupla (polígonos dos rios com mais de
//!   10 m), massas d'água (naturais e artificiais), nascentes (pontos) e a APP de cada um (faixa de
//!   30, 50 ou 100 m, `APP_M`). Os `.dbf` dizem UTF-8 no `.cpg`, mas estão em Latin-1; o RustGIS
//!   lê os acentos certo.
//! - **Cobertura:** os 26 estados e o DF, menos 101 municípios sem mapeamento (94 do Pampa, no
//!   RS, 6 do Pantanal, em MS e MT, e Fernando de Noronha): o `fbds.csv`, de
//!   `scripts/baixar_fbds.py`.
//! - **App web:** o servidor não manda o cabeçalho CORS, e o navegador recusa os arquivos: só no app
//!   desktop.
//! - **Licença:** os metadados da FBDS dizem "Restrições legais: irrestrito"; cite a FBDS.

use std::sync::OnceLock;

use crate::PREFIXO;

/// O endereço do repositório.
pub const BASE: &str = "https://geo.fbds.org.br";

pub const CITACAO: &str = "FBDS, Fundação Brasileira para o Desenvolvimento Sustentável: Mapeamento em Alta Resolução dos Biomas Brasileiros, hidrografia e APPs ripárias, escala 1:25.000 (geo.fbds.org.br, 2013 a 2023)";

pub const LICENCA: &str = "uso irrestrito (metadados da FBDS), com a citação da fonte";

/// O máximo de municípios num pedido: cada camada de cada município é um download (de quatro a
/// cinco arquivos), e uma área grande passaria do tempo de uma chamada. Muitos pedidos seguidos
/// também fazem o servidor da FBDS recusar o endereço por um tempo (de 29/11/2026, depois de uns
/// 120 pedidos em 10 minutos).
pub const MAX_MUNICIPIOS: usize = 20;

/// Uma camada do mapeamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camada {
    RiosSimples,
    RiosDuplos,
    Massas,
    Nascentes,
    App,
    AppUso,
}

impl Camada {
    pub const TODAS: [Camada; 6] =
        [Camada::RiosSimples, Camada::RiosDuplos, Camada::Massas, Camada::Nascentes, Camada::App, Camada::AppUso];

    /// A pasta e o fim do nome do arquivo.
    fn arquivo(self) -> (&'static str, &'static str) {
        match self {
            Camada::RiosSimples => ("HIDROGRAFIA", "RIOS_SIMPLES"),
            Camada::RiosDuplos => ("HIDROGRAFIA", "RIOS_DUPLOS"),
            Camada::Massas => ("HIDROGRAFIA", "MASSAS_DAGUA"),
            Camada::Nascentes => ("HIDROGRAFIA", "NASCENTES"),
            Camada::App => ("APP", "APP"),
            Camada::AppUso => ("APP", "APP_USO"),
        }
    }

    /// O nome da camada no mapa.
    pub fn nome(self) -> String {
        let o_que = match self {
            Camada::RiosSimples => "Rios de margem simples",
            Camada::RiosDuplos => "Rios de margem dupla",
            Camada::Massas => "Massas d'água",
            Camada::Nascentes => "Nascentes",
            Camada::App => "APP dos cursos d'água e nascentes",
            Camada::AppUso => "Uso do solo na APP",
        };
        format!("{PREFIXO}{o_que} (FBDS)")
    }

    /// O que vem em cada feição, para o aviso.
    pub fn campos(self) -> &'static str {
        match self {
            Camada::RiosSimples => "o comprimento em km (COMP_KM)",
            Camada::RiosDuplos | Camada::Massas => "a área em ha (AREA_HA)",
            Camada::Nascentes => "o município (MUNICIPIO)",
            Camada::App => "o tipo de corpo d'água (HIDRO), a largura da faixa em m (APP_M) e a área em ha (AREA_HA)",
            Camada::AppUso => "a classe de uso do solo (CLASSE_USO) e a área em ha (AREA_HA)",
        }
    }

    /// Se a geometria é de linhas, de polígonos ou de pontos, para o estilo.
    pub fn geometria(self) -> Geometria {
        match self {
            Camada::RiosSimples => Geometria::Linha,
            Camada::Nascentes => Geometria::Ponto,
            _ => Geometria::Poligono,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Geometria {
    Linha,
    Poligono,
    Ponto,
}

/// O que o comando traz: a hidrografia inteira (as quatro camadas) ou uma camada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escolha {
    Hidrografia,
    Uma(Camada),
}

impl Escolha {
    pub fn ler(v: Option<&str>) -> Result<Escolha, String> {
        Ok(match v.map(str::trim).unwrap_or("hidrografia") {
            "" | "hidrografia" => Escolha::Hidrografia,
            "rios-simples" => Escolha::Uma(Camada::RiosSimples),
            "rios-duplos" => Escolha::Uma(Camada::RiosDuplos),
            "massas" => Escolha::Uma(Camada::Massas),
            "nascentes" => Escolha::Uma(Camada::Nascentes),
            "app" => Escolha::Uma(Camada::App),
            "app-uso" => Escolha::Uma(Camada::AppUso),
            o => {
                return Err(format!("a camada é hidrografia, rios-simples, rios-duplos, massas, nascentes, app ou app-uso, não '{o}'"));
            }
        })
    }

    /// As camadas, na ordem em que entram no mapa: as de baixo primeiro (polígonos, linhas, pontos).
    pub fn camadas(self) -> Vec<Camada> {
        match self {
            Escolha::Hidrografia => vec![Camada::Massas, Camada::RiosDuplos, Camada::RiosSimples, Camada::Nascentes],
            Escolha::Uma(c) => vec![c],
        }
    }
}

/// A cor dos rios e das bordas da água: um azul médio, que se vê no fundo claro dos mapas (e não
/// some num fundo azul, que o layout do plugin não usa).
pub const AZUL: &str = "#1f78b4";
/// O preenchimento das massas d'água e dos rios de margem dupla.
pub const AZUL_CLARO: &str = "#a6cee3";
/// O azul-escuro das nascentes.
pub const AZUL_ESCURO: &str = "#08306b";
/// O verde da APP, translúcido.
pub const VERDE_APP: &str = "#33a02c66";

/// As cores das classes de uso do solo na APP: `(classe, cor)`, com o nome do `.dbf`.
pub const CLASSES_USO: &[(&str, &str)] = &[
    ("formação florestal", "#1b7837"),
    ("formação não florestal", "#a6d96a"),
    ("silvicultura", "#b2abd2"),
    ("área antropizada", "#f6e8c3"),
    ("área edificada", "#d6604d"),
    ("água", "#4393c3"),
    ("outros", "#bababa"),
];

/// As exceções à regra do nome da pasta (`fbds.csv`): o código e a pasta, vazia num município sem
/// mapeamento.
const CSV: &str = include_str!("../fbds.csv");

fn excecoes() -> &'static [(&'static str, &'static str)] {
    static E: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    E.get_or_init(|| CSV.lines().skip(1).filter_map(|l| l.split_once(',')).collect())
}

/// A pasta pela regra da FBDS: o nome em maiúsculas, sem acentos nem apóstrofos, com `_` no lugar
/// dos espaços e hífens ("Pingo d'Água" → `PINGO_DAGUA`).
pub fn pasta_pela_regra(nome: &str) -> String {
    crate::municipios::dobrar(nome)
        .chars()
        .filter(|c| *c != '\'')
        .map(|c| if c == ' ' || c == '-' { '_' } else { c.to_ascii_uppercase() })
        .collect()
}

/// A pasta do município `codigo`, de nome `nome`; `None` se ele não foi mapeado.
pub fn pasta(codigo: &str, nome: &str) -> Option<String> {
    match excecoes().iter().find(|(c, _)| *c == codigo) {
        Some((_, "")) => None,
        Some((_, p)) => Some((*p).to_string()),
        None => Some(pasta_pela_regra(nome)),
    }
}

/// O endereço do `.shp` da camada `c` do município `codigo` da UF `uf`, na pasta `pasta`.
pub fn url(uf: &str, pasta: &str, codigo: &str, c: Camada) -> String {
    let (sub, fim) = c.arquivo();
    let uf = uf.to_ascii_uppercase();
    format!("{BASE}/{uf}/{}/{sub}/{uf}_{codigo}_{fim}.shp", codificar(pasta))
}

/// `t` pronto para um caminho de URL: o que não é letra, número, `_` ou `-` vai em `%XX`.
fn codificar(t: &str) -> String {
    let mut s = String::new();
    for b in t.bytes() {
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

/// A camada `nome`, se é da FBDS.
pub fn da_camada(nome: &str) -> Option<Camada> {
    Camada::TODAS.into_iter().find(|c| c.nome() == nome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolhas_e_camadas() {
        assert_eq!(Escolha::ler(None), Ok(Escolha::Hidrografia));
        assert_eq!(Escolha::ler(Some("app-uso")), Ok(Escolha::Uma(Camada::AppUso)));
        assert!(Escolha::ler(Some("solos")).is_err());
        assert_eq!(Escolha::Hidrografia.camadas().len(), 4);
        for c in Camada::TODAS {
            assert_eq!(da_camada(&c.nome()), Some(c));
        }
        assert_eq!(Camada::Massas.nome(), "BrasilData: Massas d'água (FBDS)");
    }

    #[test]
    fn pastas_e_enderecos() {
        assert_eq!(pasta_pela_regra("Viçosa"), "VICOSA");
        assert_eq!(pasta_pela_regra("Pingo d'Água"), "PINGO_DAGUA");
        assert_eq!(pasta_pela_regra("Olhos-d'Água"), "OLHOS_DAGUA");
        assert_eq!(pasta_pela_regra("São João del Rei"), "SAO_JOAO_DEL_REI");
        assert_eq!(pasta("3171303", "Viçosa").as_deref(), Some("VICOSA"));
        // A grafia antiga, e um município do Pampa sem mapeamento.
        assert_eq!(pasta("3165206", "São Tomé das Letras").as_deref(), Some("SAO_THOME_DAS_LETRAS"));
        assert_eq!(pasta("4300034", "Aceguá"), None);
        assert_eq!(
            url("mg", "VICOSA", "3171303", Camada::RiosSimples),
            "https://geo.fbds.org.br/MG/VICOSA/HIDROGRAFIA/MG_3171303_RIOS_SIMPLES.shp"
        );
        assert_eq!(url("SE", "FEIRA NOVA", "2802205", Camada::App), "https://geo.fbds.org.br/SE/FEIRA%20NOVA/APP/SE_2802205_APP.shp");
    }
}
