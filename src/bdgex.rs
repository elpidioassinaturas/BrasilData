//! As cartas do Sistema Cartográfico Nacional pelo BDGEx, o banco de dados geográficos do
//! Exército: o WMS do MapCache da Diretoria de Serviço Geográfico (DSG), só para ver.
//!
//! O MapCache não diz onde cada carta existe: fora da cobertura, devolve um tile vazio (um PNG de
//! 145 bytes, que o plugin não lê, porque o `host.fetch` só aceita texto). Em 28/11/2026, em oito
//! lugares (Viçosa, Brasília, Rio de Janeiro, Manaus, Sorriso, Petrolina, Porto Alegre e
//! Cascavel), a 1:250.000 e o RapidEye vieram em todos, e as escalas maiores só em parte:
//! Brasília sem a 1:50.000, Viçosa sem a 1:25.000 e a 1:100.000. A camada `ctmmultiescalas` junta
//! as cartas e mostra em cada lugar a mais detalhada que houver, por isso é o padrão. As camadas
//! `Multiescala_*` (hidrografia, rodovias, relevo e localidades) e a `landsat7` respondem com o
//! erro do MapServer de trás (o mapa não abre, ou a camada não existe) e ficam de fora; o MDS é o
//! do SRTM de 250 m, que a Elevação já traz melhor.

use crate::PREFIXO;

/// O WMS do MapCache do BDGEx: as camadas estão em EPSG:4326, e o RustGIS as desenha na
/// projeção do mapa (#769). O GetCapabilities responde com `Access-Control-Allow-Origin: *`.
pub const WMS: &str = "https://bdgex.eb.mil.br/mapcache";

/// A citação, na tabela Fontes e na folha do layout.
pub const CITACAO: &str = "Exército Brasileiro, Diretoria de Serviço Geográfico (DSG), Banco de Dados Geográficos do Exército (BDGEx)";

/// A licença: o acesso é público, mas o serviço não declara uma licença.
pub const LICENCA: &str = "acesso público pelo BDGEx; licença não declarada no serviço; cite a DSG";

/// O fim do nome das camadas daqui.
const FIM: &str = " (BDGEx, Exército)";

/// O que mostrar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Produto {
    /// As cartas topográficas matriciais (as folhas escaneadas e as digitais).
    Carta,
    /// As curvas de nível.
    Curvas,
    /// As cartas-imagem (a imagem de satélite com a toponímia e a grade da folha).
    CartaImagem,
    /// O mosaico RapidEye de 2013, de 5 m.
    RapidEye,
}

/// A escala pedida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escala {
    /// A mais detalhada que houver (a carta) ou a que cabe no tamanho da área (os outros).
    Automatica,
    E25,
    E50,
    E100,
    E250,
}

impl Produto {
    pub fn ler(t: Option<&str>) -> Result<Produto, String> {
        match t.map(|t| t.trim().to_lowercase()).as_deref() {
            None | Some("") | Some("carta") | Some("cartas") => Ok(Produto::Carta),
            Some("curvas") | Some("curvas-de-nivel") => Ok(Produto::Curvas),
            Some("carta-imagem") | Some("cartaimagem") => Ok(Produto::CartaImagem),
            Some("rapideye") => Ok(Produto::RapidEye),
            Some(o) => Err(format!("produto '{o}': use carta, curvas, carta-imagem ou rapideye")),
        }
    }

    /// O começo da camada do WMS, antes da escala (`ctm50`).
    fn camada_wms(self) -> &'static str {
        match self {
            Produto::Carta => "ctm",
            Produto::Curvas => "curva_nivel",
            Produto::CartaImagem => "cartaimagem",
            Produto::RapidEye => "rapideye",
        }
    }

    /// O nome, no singular, para a camada do projeto.
    fn rotulo(self) -> &'static str {
        match self {
            Produto::Carta => "Carta topográfica",
            Produto::Curvas => "Curvas de nível",
            Produto::CartaImagem => "Carta-imagem",
            Produto::RapidEye => "Imagem RapidEye de 2013",
        }
    }
}

impl Escala {
    pub fn ler(t: Option<&str>) -> Result<Escala, String> {
        match t.map(|t| t.trim().to_lowercase().replace(['.', ' '], "")).as_deref() {
            None | Some("") | Some("auto") | Some("automatica") => Ok(Escala::Automatica),
            Some("25") | Some("25000") | Some("1:25000") => Ok(Escala::E25),
            Some("50") | Some("50000") | Some("1:50000") => Ok(Escala::E50),
            Some("100") | Some("100000") | Some("1:100000") => Ok(Escala::E100),
            Some("250") | Some("250000") | Some("1:250000") => Ok(Escala::E250),
            Some(o) => Err(format!("escala '{o}': use auto, 25, 50, 100 ou 250 (mil)")),
        }
    }

    /// O denominador, em milhares (`50` em 1:50.000); nenhum na automática.
    fn milhares(self) -> Option<u32> {
        match self {
            Escala::Automatica => None,
            Escala::E25 => Some(25),
            Escala::E50 => Some(50),
            Escala::E100 => Some(100),
            Escala::E250 => Some(250),
        }
    }

    /// "1:50.000".
    pub fn texto(self) -> String {
        self.milhares().map_or_else(|| "a mais detalhada que houver".to_string(), |m| format!("1:{m}.000"))
    }

    /// A escala que cabe numa área de `km` de largura: a folha de 1:25.000 cobre cerca de 14 km,
    /// a de 1:50.000, 28 km, a de 1:100.000, 55 km, e a de 1:250.000, 165 km (no equador). Até 2
    /// folhas de largura, a escala dela; acima disso, a seguinte.
    pub fn pela_largura(km: f64) -> Escala {
        if km <= 28.0 {
            Escala::E25
        } else if km <= 55.0 {
            Escala::E50
        } else if km <= 110.0 {
            Escala::E100
        } else {
            Escala::E250
        }
    }
}

/// A largura, em km, do retângulo `c` (oeste, sul, leste, norte, em graus), no meio dele.
pub fn largura_km(c: [f64; 4]) -> f64 {
    let lat = ((c[1] + c[3]) / 2.0).to_radians();
    (c[2] - c[0]).abs() * 111.32 * lat.cos()
}

/// A camada do WMS e a escala que vale, para o `produto` na `escala` pedida numa área de
/// `largura` km. A carta automática é a `ctmmultiescalas`, e o RapidEye não tem escala (`None`
/// nos dois).
pub fn escolha(produto: Produto, escala: Escala, largura: f64) -> (String, Option<Escala>) {
    match (produto, escala) {
        (Produto::RapidEye, _) => ("rapideye".to_string(), None),
        (Produto::Carta, Escala::Automatica) => ("ctmmultiescalas".to_string(), None),
        (p, Escala::Automatica) => {
            let e = Escala::pela_largura(largura);
            (format!("{}{}", p.camada_wms(), e.milhares().unwrap_or(250)), Some(e))
        }
        (p, e) => (format!("{}{}", p.camada_wms(), e.milhares().unwrap_or(250)), Some(e)),
    }
}

/// O nome da camada no projeto.
pub fn nome_da_camada(produto: Produto, escala: Option<Escala>) -> String {
    match (produto, escala) {
        (Produto::Carta, None) => format!("{PREFIXO}Cartas topográficas, a mais detalhada em cada lugar{FIM}"),
        (p, Some(e)) => format!("{PREFIXO}{} {}{FIM}", p.rotulo(), e.texto()),
        (p, None) => format!("{PREFIXO}{}{FIM}", p.rotulo()),
    }
}

/// A camada `nome` é uma daqui.
pub fn eh_do_bdgex(nome: &str) -> bool {
    nome.starts_with(PREFIXO) && nome.ends_with(FIM)
}

/// O subtítulo do layout para a camada `nome`.
pub fn subtitulo(nome: &str) -> String {
    let n = nome.trim_start_matches(PREFIXO).trim_end_matches(FIM);
    if eh_imagem(nome) {
        format!("{n}, de 5 m (DSG, Exército Brasileiro, pelo BDGEx)")
    } else {
        format!("{n}, do Sistema Cartográfico Nacional (DSG, Exército Brasileiro, pelo BDGEx)")
    }
}

/// A camada `nome` é o mosaico RapidEye, uma imagem e não uma carta.
fn eh_imagem(nome: &str) -> bool {
    nome.contains("RapidEye")
}

/// A nota do layout para a camada `nome`.
pub fn nota(nome: &str) -> &'static str {
    if eh_imagem(nome) {
        "Mosaico de imagens RapidEye de 2013, de 5 m, pelo BDGEx, da Diretoria de Serviço Geográfico (DSG) do Exército Brasileiro: imagem para ver, sem recorte pela área."
    } else {
        "Cartas do Sistema Cartográfico Nacional, da Diretoria de Serviço Geográfico (DSG) do Exército Brasileiro, pelo BDGEx: imagens para ver, sem recorte pela área; as linhas retas entre as folhas são as juntas das cartas."
    }
}

/// O aviso depois de pôr a camada: o que veio, a escala e o que não vem.
pub fn aviso(nome: &str, produto: Produto, escala: Escala, valeu: Option<Escala>) -> String {
    let n = nome.trim_start_matches(PREFIXO);
    let qual = match (produto, escala, valeu) {
        (Produto::RapidEye, _, _) => "o mosaico RapidEye de 2013, de 5 m, que cobre o Brasil".to_string(),
        (Produto::Carta, Escala::Automatica, _) => {
            "em cada lugar, a carta mais detalhada que o Exército tem (de 1:25.000 a 1:250.000), conforme o zoom".to_string()
        }
        (_, Escala::Automatica, Some(e)) => format!("na escala {}, escolhida pelo tamanho da área", e.texto()),
        (_, _, Some(e)) => format!("na escala {}", e.texto()),
        _ => String::new(),
    };
    let falta = match (produto, valeu) {
        (Produto::RapidEye, _) | (Produto::Carta, None) => "",
        (_, Some(Escala::E250)) => "; se vier vazio, o Exército não tem essa carta aqui",
        _ => {
            "; as escalas maiores que 1:250.000 só cobrem parte do país: se vier vazio, escolha outra escala (a carta na escala automática mostra a que houver)"
        }
    };
    let fim = if produto == Produto::RapidEye {
        "Não é recortado pela área e não traz os valores das bandas"
    } else {
        "Não é recortado pela área e não traz valores (as cotas e os arquivos das cartas ficam no BDGEx, com cadastro). As linhas retas entre as folhas são as juntas das cartas"
    };
    format!("{n}: mapa para ver, {qual}{falta}. {fim}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produtos_e_escalas() {
        assert_eq!(Produto::ler(None), Ok(Produto::Carta));
        assert_eq!(Produto::ler(Some("Curvas")), Ok(Produto::Curvas));
        assert!(Produto::ler(Some("mds")).is_err());
        assert_eq!(Escala::ler(Some("1:50.000")), Ok(Escala::E50));
        assert_eq!(Escala::ler(Some("250")), Ok(Escala::E250));
        assert_eq!(Escala::ler(Some("")), Ok(Escala::Automatica));
        assert!(Escala::ler(Some("10")).is_err());
        assert_eq!(Escala::E100.texto(), "1:100.000");
    }

    #[test]
    fn escolha_pela_area() {
        // Viçosa (cerca de 10 km): a carta automática é a multiescala; as curvas, a 1:25.000.
        let v = [-42.92, -20.80, -42.82, -20.72];
        let km = largura_km(v);
        assert!((km - 10.4).abs() < 0.2, "{km}");
        assert_eq!(escolha(Produto::Carta, Escala::Automatica, km), ("ctmmultiescalas".to_string(), None));
        assert_eq!(escolha(Produto::Curvas, Escala::Automatica, km), ("curva_nivel25".to_string(), Some(Escala::E25)));
        assert_eq!(escolha(Produto::CartaImagem, Escala::Automatica, 80.0), ("cartaimagem100".to_string(), Some(Escala::E100)));
        assert_eq!(escolha(Produto::Carta, Escala::E50, km), ("ctm50".to_string(), Some(Escala::E50)));
        assert_eq!(escolha(Produto::RapidEye, Escala::E25, km), ("rapideye".to_string(), None));
        assert_eq!(Escala::pela_largura(400.0), Escala::E250);
    }

    #[test]
    fn nomes_e_textos() {
        let n = nome_da_camada(Produto::Carta, Some(Escala::E50));
        assert_eq!(n, "BrasilData: Carta topográfica 1:50.000 (BDGEx, Exército)");
        assert!(eh_do_bdgex(&n) && eh_do_bdgex(&nome_da_camada(Produto::Carta, None)));
        assert!(eh_do_bdgex(&nome_da_camada(Produto::RapidEye, None)));
        assert!(!eh_do_bdgex("BrasilData: Elevação"));
        assert_eq!(subtitulo(&n), "Carta topográfica 1:50.000, do Sistema Cartográfico Nacional (DSG, Exército Brasileiro, pelo BDGEx)");
        let a = aviso(&n, Produto::Carta, Escala::E50, Some(Escala::E50));
        assert!(a.contains("na escala 1:50.000") && a.contains("escolha outra escala"), "{a}");
        let r = nome_da_camada(Produto::RapidEye, None);
        let a = aviso(&r, Produto::RapidEye, Escala::Automatica, None);
        assert!(!a.contains("juntas") && !a.contains("cotas"), "{a}");
        assert!(subtitulo(&r).starts_with("Imagem RapidEye de 2013, de 5 m") && nota(&r).starts_with("Mosaico"));
        let a = aviso(&nome_da_camada(Produto::Carta, None), Produto::Carta, Escala::Automatica, None);
        assert!(a.contains("a carta mais detalhada") && !a.contains("se vier vazio"), "{a}");
    }
}
