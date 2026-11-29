//! O clima futuro do CHELSA v2.1 (Karger e outros, WSL): as variáveis bioclimáticas a 30″ (cerca de
//! 1 km), na referência 1981–2010 e em três períodos futuros (2011–2040, 2041–2070, 2071–2100), em
//! três cenários do CMIP6 (SSP1-2.6, SSP3-7.0 e SSP5-8.5) e cinco modelos (a seleção do ISIMIP3b).
//!
//! - **De onde:** os COGs do bucket `chelsa02` da Switch (`os.unil.cloud.switch.ch`), com CORS, um
//!   por variável, período, modelo e cenário, lidos só na janela da área ([`crate::cog_global`]).
//! - **Unidades:** o arquivo guarda inteiros (UInt16, sem dado = 65535) com a escala e o
//!   deslocamento no cabeçalho, que o RustGIS não aplica: as temperaturas são valor × 0,1 − 273,15
//!   (°C); a chuva anual vem em mm; a do mês mais seco e a sazonalidade, valor × 0,1.
//! - **A média dos modelos:** cada modelo lido, posto na grade e recortado; a média é a do
//!   `cube.reduce` célula a célula. A mudança é o futuro menos a referência 1981–2010 do próprio
//!   CHELSA, na mesma grade.

use crate::PREFIXO;
use crate::cog_global::Arquivo;

/// O começo dos endereços.
pub const BASE: &str = "https://os.unil.cloud.switch.ch/chelsa02/chelsa/global/bioclim";

/// A célula do arquivo inteiro, em graus (30″).
pub const CELULA_GRAUS: f64 = 1.0 / 120.0;

/// As visões reduzidas do arquivo (de 43.200 colunas até 337).
pub const VISOES: i32 = 7;

/// A citação.
pub const CITACAO: &str = "Karger, D. N. e outros (2017), Climatologies at high resolution for the earth's land surface areas, Scientific Data 4, 170122, doi:10.1038/sdata.2017.122; CHELSA v2.1 (Karger e outros, 2023, EnviDat, doi:10.16904/envidat.228), com os modelos do CMIP6 da seleção do ISIMIP3b";

/// A licença.
pub const LICENCA: &str = "CC0 1.0 (domínio público), segundo o CHELSA; cite os autores";

/// O fim do nome das camadas.
const FIM: &str = " (CHELSA)";

/// Uma variável bioclimática.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variavel {
    Temperatura,
    TempMaxima,
    TempMinima,
    Chuva,
    ChuvaMesSeco,
    Sazonalidade,
}

impl Variavel {
    pub const TODAS: [Variavel; 6] =
        [Variavel::Temperatura, Variavel::TempMaxima, Variavel::TempMinima, Variavel::Chuva, Variavel::ChuvaMesSeco, Variavel::Sazonalidade];

    /// O valor do parâmetro (padrão: a temperatura).
    pub fn ler(t: Option<&str>) -> Result<Variavel, String> {
        let Some(t) = t.map(str::trim).filter(|t| !t.is_empty()) else { return Ok(Variavel::Temperatura) };
        let t = t.to_lowercase();
        Variavel::TODAS.into_iter().find(|v| v.valor() == t || v.codigo() == t || v.nome().to_lowercase() == t).ok_or(format!(
            "a variável '{t}' não existe: use {}",
            Variavel::TODAS.iter().map(|v| v.valor()).collect::<Vec<_>>().join(", ")
        ))
    }

    pub fn valor(self) -> &'static str {
        match self {
            Variavel::Temperatura => "temperatura",
            Variavel::TempMaxima => "temp-max",
            Variavel::TempMinima => "temp-min",
            Variavel::Chuva => "chuva",
            Variavel::ChuvaMesSeco => "chuva-mes-seco",
            Variavel::Sazonalidade => "sazonalidade-chuva",
        }
    }

    /// O código do CHELSA.
    pub fn codigo(self) -> &'static str {
        match self {
            Variavel::Temperatura => "bio01",
            Variavel::TempMaxima => "bio05",
            Variavel::TempMinima => "bio06",
            Variavel::Chuva => "bio12",
            Variavel::ChuvaMesSeco => "bio14",
            Variavel::Sazonalidade => "bio15",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Variavel::Temperatura => "Temperatura média anual",
            Variavel::TempMaxima => "Temperatura máxima do mês mais quente",
            Variavel::TempMinima => "Temperatura mínima do mês mais frio",
            Variavel::Chuva => "Chuva anual",
            Variavel::ChuvaMesSeco => "Chuva do mês mais seco",
            Variavel::Sazonalidade => "Sazonalidade da chuva",
        }
    }

    pub fn unidade(self) -> &'static str {
        match self {
            Variavel::Temperatura | Variavel::TempMaxima | Variavel::TempMinima => "°C",
            Variavel::Chuva => "mm/ano",
            Variavel::ChuvaMesSeco => "mm/mês",
            Variavel::Sazonalidade => "%",
        }
    }

    /// Se é uma temperatura.
    pub fn temperatura(self) -> bool {
        matches!(self, Variavel::Temperatura | Variavel::TempMaxima | Variavel::TempMinima)
    }

    /// O divisor e o deslocamento que levam o valor do arquivo à unidade (valor / divisor + soma).
    pub fn conversao(self) -> (f64, f64) {
        match self {
            Variavel::Temperatura | Variavel::TempMaxima | Variavel::TempMinima => (10.0, -273.15),
            Variavel::Chuva => (1.0, 0.0),
            Variavel::ChuvaMesSeco | Variavel::Sazonalidade => (10.0, 0.0),
        }
    }

    /// Os valores possíveis, na unidade (o resto é sem dado).
    pub fn faixa(self) -> (f64, f64) {
        match self {
            Variavel::Temperatura | Variavel::TempMaxima | Variavel::TempMinima => (-80.0, 70.0),
            Variavel::Chuva => (0.0, 20_000.0),
            Variavel::ChuvaMesSeco => (0.0, 3_000.0),
            Variavel::Sazonalidade => (0.0, 400.0),
        }
    }

    /// A rampa do valor (nome e texto no formato do GDAL) e a escala.
    pub fn rampa(self) -> ((&'static str, &'static str), (f64, f64)) {
        const TEMP: &str = "0 49 54 149\n10 69 117 180\n16 171 217 233\n21 255 255 191\n25 253 174 97\n29 244 109 67\n35 165 0 38";
        const CHUVA: &str = "0 140 81 10\n500 216 179 101\n1000 246 232 195\n1500 199 234 229\n2200 90 180 172\n3000 1 102 94";
        match self {
            Variavel::Temperatura | Variavel::TempMaxima | Variavel::TempMinima => (("BrasilData: temperatura (CHELSA)", TEMP), (0.0, 35.0)),
            Variavel::Chuva => (("BrasilData: chuva anual (CHELSA)", CHUVA), (300.0, 3000.0)),
            Variavel::ChuvaMesSeco => (
                ("BrasilData: chuva do mês mais seco (CHELSA)", "0 140 81 10\n10 216 179 101\n30 246 232 195\n60 199 234 229\n100 90 180 172\n150 1 102 94"),
                (0.0, 150.0),
            ),
            Variavel::Sazonalidade => (
                ("BrasilData: sazonalidade da chuva (CHELSA)", "0 255 255 204\n30 199 233 180\n60 127 205 187\n90 65 182 196\n120 44 127 184\n150 37 52 148"),
                (0.0, 150.0),
            ),
        }
    }

    /// A rampa da mudança (divergente, com o zero em branco) e a escala.
    pub fn rampa_mudanca(self) -> ((&'static str, &'static str), (f64, f64)) {
        match self {
            Variavel::Temperatura | Variavel::TempMaxima | Variavel::TempMinima => (
                ("BrasilData: mudança da temperatura (CHELSA)", "-6 33 102 172\n-2 146 197 222\n0 247 247 247\n2 244 165 130\n4 214 96 77\n6 103 0 31"),
                (-6.0, 6.0),
            ),
            Variavel::Chuva => (
                ("BrasilData: mudança da chuva anual (CHELSA)", "-600 140 81 10\n-200 223 194 125\n0 245 245 245\n200 128 205 193\n600 1 102 94"),
                (-600.0, 600.0),
            ),
            Variavel::ChuvaMesSeco => (
                ("BrasilData: mudança da chuva do mês mais seco (CHELSA)", "-40 140 81 10\n-10 223 194 125\n0 245 245 245\n10 128 205 193\n40 1 102 94"),
                (-40.0, 40.0),
            ),
            Variavel::Sazonalidade => (
                ("BrasilData: mudança da sazonalidade da chuva (CHELSA)", "-30 1 102 94\n-10 128 205 193\n0 245 245 245\n10 223 194 125\n30 140 81 10"),
                (-30.0, 30.0),
            ),
        }
    }
}

/// Um cenário do CMIP6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cenario {
    Ssp126,
    Ssp370,
    Ssp585,
}

impl Cenario {
    pub const TODOS: [Cenario; 3] = [Cenario::Ssp126, Cenario::Ssp370, Cenario::Ssp585];

    /// O valor do parâmetro (padrão: o SSP3-7.0).
    pub fn ler(t: Option<&str>) -> Result<Cenario, String> {
        let Some(t) = t.map(str::trim).filter(|t| !t.is_empty()) else { return Ok(Cenario::Ssp370) };
        let limpo: String = t.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
        Cenario::TODOS
            .into_iter()
            .find(|c| c.codigo() == limpo || limpo.starts_with(c.codigo()))
            .ok_or(format!("o cenário '{t}' não existe: use ssp126, ssp370 ou ssp585"))
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Cenario::Ssp126 => "ssp126",
            Cenario::Ssp370 => "ssp370",
            Cenario::Ssp585 => "ssp585",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Cenario::Ssp126 => "SSP1-2.6",
            Cenario::Ssp370 => "SSP3-7.0",
            Cenario::Ssp585 => "SSP5-8.5",
        }
    }
}

/// Um período de 30 anos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Periodo {
    P2011,
    P2041,
    P2071,
}

impl Periodo {
    pub const TODOS: [Periodo; 3] = [Periodo::P2011, Periodo::P2041, Periodo::P2071];

    /// O valor do parâmetro (padrão: 2041–2070).
    pub fn ler(t: Option<&str>) -> Result<Periodo, String> {
        let Some(t) = t.map(str::trim).filter(|t| !t.is_empty()) else { return Ok(Periodo::P2041) };
        Periodo::TODOS
            .into_iter()
            .find(|p| t.starts_with(&p.codigo()[..4]))
            .ok_or(format!("o período '{t}' não existe: use 2011-2040, 2041-2070 ou 2071-2100"))
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Periodo::P2011 => "2011-2040",
            Periodo::P2041 => "2041-2070",
            Periodo::P2071 => "2071-2100",
        }
    }

    /// "2041–2070".
    pub fn texto(self) -> String {
        self.codigo().replace('-', "–")
    }
}

/// Os modelos (a pasta e o nome no arquivo).
pub const MODELOS: [(&str, &str); 5] = [
    ("GFDL-ESM4", "gfdl-esm4"),
    ("IPSL-CM6A-LR", "ipsl-cm6a-lr"),
    ("MPI-ESM1-2-HR", "mpi-esm1-2-hr"),
    ("MRI-ESM2-0", "mri-esm2-0"),
    ("UKESM1-0-LL", "ukesm1-0-ll"),
];

/// Os modelos pedidos: um (o índice em [`MODELOS`]) ou a média dos cinco (`None`).
pub fn ler_modelo(t: Option<&str>) -> Result<Option<usize>, String> {
    let Some(t) = t.map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
    let l = t.to_lowercase();
    if l.starts_with("media") || l.starts_with("média") {
        return Ok(None);
    }
    MODELOS.iter().position(|(_, m)| *m == l || l.starts_with(m)).map(Some).ok_or(format!(
        "o modelo '{t}' não existe: use media ou um de {}",
        MODELOS.iter().map(|m| m.1).collect::<Vec<_>>().join(", ")
    ))
}

/// O que o mapa mostra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    /// O futuro menos 1981–2010.
    Mudanca,
    /// O valor no futuro.
    Futuro,
    /// O valor em 1981–2010.
    Referencia,
}

impl Medida {
    /// O valor do parâmetro (padrão: a mudança).
    pub fn ler(t: Option<&str>) -> Result<Medida, String> {
        match t.map(str::trim).map(str::to_lowercase).as_deref() {
            None | Some("") | Some("mudanca") | Some("mudança") => Ok(Medida::Mudanca),
            Some("futuro") => Ok(Medida::Futuro),
            Some("referencia") | Some("referência") | Some("1981-2010") => Ok(Medida::Referencia),
            Some(o) => Err(format!("a medida '{o}' não existe: use mudanca, futuro ou referencia")),
        }
    }
}

/// A escala das cores pelos valores da área, `min` a `max`, arredondada para fora no `passo` e nunca
/// de largura zero. A da mudança que cruza o zero fica simétrica em torno dele (o branco da rampa
/// divergente); a que fica de um lado só vai do menor ao maior, para as diferenças dentro da área
/// aparecerem (em Minas, tudo entre +1,8 e +2,6 °C saía do mesmo vermelho).
pub fn escala_da_area(min: f64, max: f64, mudanca: bool, passo: f64) -> (f64, f64) {
    let fora = |x: f64, cima: bool| if cima { (x / passo).ceil() * passo } else { (x / passo).floor() * passo };
    if mudanca && min < 0.0 && max > 0.0 {
        let l = fora(min.abs().max(max.abs()), true).max(passo);
        return (-l, l);
    }
    let (a, b) = (fora(min, false), fora(max, true));
    if b > a { (a, b) } else { (a, a + passo) }
}

/// A rampa da mudança pelos valores da área: a divergente de [`Variavel::rampa_mudanca`] quando
/// eles cruzam o zero; senão uma sequencial, do mais claro (a menor mudança) ao mais forte.
pub fn rampa_da_mudanca(v: Variavel, min: f64, max: f64) -> (&'static str, &'static str) {
    if min < 0.0 && max > 0.0 {
        return v.rampa_mudanca().0;
    }
    let sobe = min >= 0.0;
    match (v.temperatura(), sobe, v == Variavel::Sazonalidade) {
        (true, true, _) => ("BrasilData: aquecimento (CHELSA)", "0 255 255 204\n1 254 217 118\n2 253 141 60\n3 227 26 28\n4 128 0 38"),
        (true, false, _) => ("BrasilData: resfriamento (CHELSA)", "0 8 48 107\n1 33 113 181\n2 107 174 214\n3 198 219 239\n4 247 251 255"),
        (false, true, true) => ("BrasilData: mais sazonal (CHELSA)", "0 255 247 236\n1 253 212 158\n2 252 141 89\n3 215 48 31\n4 127 0 0"),
        (false, false, true) => ("BrasilData: menos sazonal (CHELSA)", "0 8 64 129\n1 43 140 190\n2 123 204 196\n3 186 228 188\n4 247 252 240"),
        (false, true, false) => ("BrasilData: mais chuva (CHELSA)", "0 247 252 240\n1 186 228 188\n2 123 204 196\n3 43 140 190\n4 8 64 129"),
        (false, false, false) => ("BrasilData: menos chuva (CHELSA)", "0 140 81 10\n1 191 129 45\n2 223 194 125\n3 246 232 195\n4 245 245 245"),
    }
}

/// O arquivo da referência 1981–2010.
pub fn arquivo_referencia(v: Variavel) -> Arquivo {
    let c = v.codigo();
    Arquivo { url: format!("{BASE}/{c}/1981-2010/CHELSA_{c}_1981-2010_V.2.1.tif"), graus: CELULA_GRAUS, piramides: VISOES }
}

/// O arquivo do futuro de um modelo.
pub fn arquivo_futuro(v: Variavel, modelo: usize, s: Cenario, p: Periodo) -> Arquivo {
    let (pasta, nome) = MODELOS[modelo];
    let (c, ss, pp) = (v.codigo(), s.codigo(), p.codigo());
    Arquivo {
        url: format!("{BASE}/{c}/{pp}/{pasta}/{ss}/CHELSA_{nome}_{ss}_{c}_{pp}_V.2.1.tif"),
        graus: CELULA_GRAUS,
        piramides: VISOES,
    }
}

/// A camada de passagem com a janela de um arquivo (o endereço diz qual) no nível `k`.
pub fn janela_nome(url: &str, k: i32) -> String {
    let arquivo = url.rsplit('/').next().unwrap_or(url).trim_end_matches(".tif");
    format!("{PREFIXO}CHELSA {arquivo} nível {k} (janela)")
}

/// Quem fez o futuro: a média dos cinco ou um modelo.
pub fn texto_dos_modelos(modelo: Option<usize>) -> String {
    match modelo {
        None => "média de 5 modelos".into(),
        Some(i) => MODELOS[i].0.into(),
    }
}

/// A camada do mapa.
pub fn camada(v: Variavel, m: Medida, s: Cenario, p: Periodo, modelo: Option<usize>) -> String {
    let quem = texto_dos_modelos(modelo);
    match m {
        Medida::Referencia => format!("{PREFIXO}{} em 1981–2010{FIM}", v.nome()),
        Medida::Futuro => format!("{PREFIXO}{} em {}, {}, {quem}{FIM}", v.nome(), p.texto(), s.nome()),
        Medida::Mudanca => {
            format!("{PREFIXO}Mudança da {} de 1981–2010 a {}, {}, {quem}{FIM}", minuscula(v.nome()), p.texto(), s.nome())
        }
    }
}

/// Se a camada é deste comando.
pub fn eh_do_chelsa(nome: &str) -> bool {
    nome.starts_with(PREFIXO) && nome.ends_with(FIM)
}

fn minuscula(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|p| p.to_lowercase().chain(c).collect()).unwrap_or_default()
}

/// A nota do layout.
pub const NOTA: &str = "Clima simulado por modelos do CMIP6 e posto a 1 km pelo CHELSA: mostra a tendência da região, não a previsão de um lugar; os modelos discordam entre si, e a média esconde essa incerteza.";

/// O subtítulo e o título da barra de cores do layout de uma camada deste comando.
pub fn receita(nome: &str) -> Option<(String, String)> {
    if !eh_do_chelsa(nome) {
        return None;
    }
    let curto = nome.trim_start_matches(PREFIXO).trim_end_matches(FIM);
    let l = curto.to_lowercase();
    let v = Variavel::TODAS.into_iter().find(|v| l.contains(&v.nome().to_lowercase()))?;
    let titulo = if curto.starts_with("Mudança") { format!("Mudança ({})", v.unidade()) } else { format!("{} ({})", v.nome(), v.unidade()) };
    Some((format!("{curto} (CHELSA v2.1, 1 km)"), titulo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parametros() {
        assert_eq!(Variavel::ler(None).unwrap(), Variavel::Temperatura);
        assert_eq!(Variavel::ler(Some("chuva")).unwrap(), Variavel::Chuva);
        assert_eq!(Variavel::ler(Some("bio06")).unwrap(), Variavel::TempMinima);
        assert!(Variavel::ler(Some("vento")).is_err());
        assert_eq!(Cenario::ler(None).unwrap(), Cenario::Ssp370);
        assert_eq!(Cenario::ler(Some("SSP5-8.5")).unwrap(), Cenario::Ssp585);
        assert_eq!(Cenario::ler(Some("ssp126")).unwrap(), Cenario::Ssp126);
        assert_eq!(Periodo::ler(Some("2071-2100")).unwrap(), Periodo::P2071);
        assert_eq!(Periodo::ler(None).unwrap(), Periodo::P2041);
        assert_eq!(ler_modelo(None).unwrap(), None);
        assert_eq!(ler_modelo(Some("Média dos 5 modelos")).unwrap(), None);
        assert_eq!(ler_modelo(Some("mpi-esm1-2-hr")).unwrap(), Some(2));
        assert_eq!(Medida::ler(Some("futuro")).unwrap(), Medida::Futuro);
        assert_eq!(Medida::ler(None).unwrap(), Medida::Mudanca);
    }

    #[test]
    fn escala() {
        // Toda positiva: do menor ao maior, não simétrica.
        let (a, b) = escala_da_area(1.83, 2.61, true, 0.1);
        assert!((a - 1.8).abs() < 1e-9 && (b - 2.7).abs() < 1e-9, "{a} {b}");
        assert_eq!(rampa_da_mudanca(Variavel::Temperatura, 1.83, 2.61).0, "BrasilData: aquecimento (CHELSA)");
        assert_eq!(rampa_da_mudanca(Variavel::Chuva, -120.0, 35.0).0, "BrasilData: mudança da chuva anual (CHELSA)");
        assert_eq!(rampa_da_mudanca(Variavel::Chuva, -120.0, -5.0).0, "BrasilData: menos chuva (CHELSA)");
        let (a, b) = escala_da_area(-120.0, 35.0, true, 10.0);
        assert_eq!((a, b), (-120.0, 120.0));
        let (a, b) = escala_da_area(1183.0, 1642.0, false, 10.0);
        assert_eq!((a, b), (1180.0, 1650.0));
        assert_eq!(escala_da_area(5.0, 5.0, false, 1.0), (5.0, 6.0));
        assert_eq!(escala_da_area(0.0, 0.0, true, 1.0), (0.0, 1.0));
    }

    #[test]
    fn enderecos() {
        assert_eq!(
            arquivo_referencia(Variavel::Temperatura).url,
            "https://os.unil.cloud.switch.ch/chelsa02/chelsa/global/bioclim/bio01/1981-2010/CHELSA_bio01_1981-2010_V.2.1.tif"
        );
        assert_eq!(
            arquivo_futuro(Variavel::Temperatura, 2, Cenario::Ssp370, Periodo::P2041).url,
            "https://os.unil.cloud.switch.ch/chelsa02/chelsa/global/bioclim/bio01/2041-2070/MPI-ESM1-2-HR/ssp370/CHELSA_mpi-esm1-2-hr_ssp370_bio01_2041-2070_V.2.1.tif"
        );
        assert_eq!(
            janela_nome(&arquivo_referencia(Variavel::Chuva).url, 2),
            "BrasilData: CHELSA CHELSA_bio12_1981-2010_V.2.1 nível 2 (janela)"
        );
    }

    #[test]
    fn nomes_e_conversao() {
        assert_eq!(
            camada(Variavel::Temperatura, Medida::Mudanca, Cenario::Ssp370, Periodo::P2041, None),
            "BrasilData: Mudança da temperatura média anual de 1981–2010 a 2041–2070, SSP3-7.0, média de 5 modelos (CHELSA)"
        );
        assert_eq!(camada(Variavel::Chuva, Medida::Referencia, Cenario::Ssp126, Periodo::P2011, Some(0)), "BrasilData: Chuva anual em 1981–2010 (CHELSA)");
        assert!(eh_do_chelsa(&camada(Variavel::Chuva, Medida::Futuro, Cenario::Ssp585, Periodo::P2071, Some(4))));
        assert_eq!(Variavel::Temperatura.conversao(), (10.0, -273.15));
        let (sub, barra) = receita(&camada(Variavel::Chuva, Medida::Mudanca, Cenario::Ssp585, Periodo::P2071, None)).unwrap();
        assert_eq!(sub, "Mudança da chuva anual de 1981–2010 a 2071–2100, SSP5-8.5, média de 5 modelos (CHELSA v2.1, 1 km)");
        assert_eq!(barra, "Mudança (mm/ano)");
        assert_eq!(receita(&camada(Variavel::TempMinima, Medida::Futuro, Cenario::Ssp126, Periodo::P2011, Some(1))).unwrap().1, "Temperatura mínima do mês mais frio (°C)");
        assert!(receita("BrasilData: Chuva nas estações (CEMADEN)").is_none());
    }
}
