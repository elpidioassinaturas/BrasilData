//! A chuva do IMERG (GPM, NASA) pelos stores Zarr do NASA POWER: o total de um mês ou ano desde
//! 1998, a média de 2001 a 2020 e a anomalia, em células de 0,1° (cerca de 11 km), na terra e no mar.
//!
//! O POWER guarda o IMERG em mm por dia (a média do período), em stores Zarr 2 com o filtro
//! `fixedscaleoffset` (só o RustGIS 0.10.0 em diante os lê) e cada passo do tempo num chunk com o
//! globo inteiro: o `layer.addZarr` com `bbox` lê só a janela da área. Os stores são só em UTC.
//! - **Mensal:** um passo por mês, o 0 em janeiro de 1998; vai até 2029, e os passos futuros não
//!   têm chunks ("none of the slice's chunks could be read").
//! - **Anual:** um passo por ano, o 0 em 1998.
//! - **Climatologia (2001 a 2020):** os passos 0 a 11 são os meses, e o 12, o ano.
//!
//! O comando é a fonte "imerg" do `chirps-mes` (o plugin está no limite de 256 comandos do RustGIS):
//! o total em mm é a taxa vezes os dias do período.

/// A pasta dos stores do IMERG no POWER (públicos, com CORS).
pub const PASTA: &str = "https://nasa-power.s3.amazonaws.com/imerg/spatial/";

/// A variável da chuva total nos stores.
pub const VARIAVEL: &str = "IMERG_PRECTOT";

/// O primeiro ano dos stores mensal e anual.
pub const PRIMEIRO_ANO: i64 = 1998;

/// O período da climatologia do POWER para o IMERG.
pub const CLIMATOLOGIA: &str = "2001 a 2020";

/// O lado da célula, em graus e em metros no equador.
pub const LADO: f64 = 0.1;
pub const LADO_M: f64 = LADO * 111_320.0;

/// A camada de passagem na grade do projeto.
pub const NA_GRADE: &str = "BrasilData: IMERG na grade";

const NOMES_DOS_MESES: [&str; 12] =
    ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];

/// As fontes do `chirps-mes` no formulário.
pub const ESCOLHAS_FONTES: [(&str, &str); 2] =
    [("CHIRPS v3 (só terra, 0,05°, desde 1981)", "chirps"), ("IMERG (terra e mar, 0,1°, desde 1998)", "imerg")];

/// As medidas no formulário (só o IMERG tem a média e a anomalia).
pub const ESCOLHAS_MEDIDAS: [(&str, &str); 3] =
    [("O total de um mês ou ano", "valor"), ("Média de 2001 a 2020 (IMERG)", "media"), ("Anomalia de um mês ou ano (IMERG)", "anomalia")];

/// O que o mapa mostra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    /// O total de um mês ou ano.
    Valor,
    /// A média de 2001 a 2020 de um mês do ano, ou do ano.
    Media,
    /// O total de um mês ou ano menos a média.
    Anomalia,
}

impl Medida {
    /// A medida pedida ("valor", o padrão, "media" ou "anomalia").
    pub fn ler(texto: Option<&str>) -> Result<Medida, String> {
        match texto.map(str::trim).unwrap_or("") {
            "" | "valor" => Ok(Medida::Valor),
            "media" | "média" => Ok(Medida::Media),
            "anomalia" => Ok(Medida::Anomalia),
            t => Err(format!("a medida do IMERG é valor, media ou anomalia, não '{t}'")),
        }
    }
}

/// O período pedido no campo do mês: "mm/aaaa" (um mês), "aaaa" (o ano todo) ou "mm" (um mês do
/// ano, para a média). Vazio: nada (o mês mais recente, ou, na média, o ano).
pub fn ler_periodo(texto: Option<&str>) -> Result<(Option<i64>, Option<u32>), String> {
    let t = texto.map(str::trim).unwrap_or("");
    let erro = || format!("o período do IMERG é mm/aaaa (um mês), aaaa (o ano) ou mm (na média, um mês), não '{t}'");
    if t.is_empty() {
        return Ok((None, None));
    }
    if let Some((m, a)) = t.split_once('/') {
        let m: u32 = m.trim().parse().map_err(|_| erro())?;
        let a = a.trim();
        if a.len() != 4 || !(1..=12).contains(&m) {
            return Err(erro());
        }
        return Ok((Some(a.parse().map_err(|_| erro())?), Some(m)));
    }
    let n: i64 = t.parse().map_err(|_| erro())?;
    match t.len() {
        4 => Ok((Some(n), None)),
        1 | 2 if (1..=12).contains(&n) => Ok((None, Some(n as u32))),
        _ => Err(erro()),
    }
}

/// A escolha completa: a medida, o ano (no valor e na anomalia) e o mês (nenhum: o ano todo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Escolha {
    pub medida: Medida,
    pub ano: Option<i64>,
    pub mes: Option<u32>,
}

impl Escolha {
    /// Confere a escolha: o valor e a anomalia pedem o ano (de 1998 até o ano `ate`); a média
    /// ignora o ano.
    pub fn nova(medida: Medida, ano: Option<i64>, mes: Option<u32>, ate: i64) -> Result<Escolha, String> {
        match medida {
            Medida::Media => Ok(Escolha { medida, ano: None, mes }),
            _ => {
                let a = ano.ok_or("diga o mês (mm/aaaa) ou o ano (aaaa) do IMERG")?;
                if !(PRIMEIRO_ANO..=ate).contains(&a) {
                    return Err(format!("o IMERG do POWER vai de {PRIMEIRO_ANO} a {ate}, não {a}"));
                }
                Ok(Escolha { medida, ano: Some(a), mes })
            }
        }
    }

    pub fn ano_todo(self) -> bool {
        self.mes.is_none()
    }

    pub fn anomalia(self) -> bool {
        self.medida == Medida::Anomalia
    }

    /// O total do período: o valor (ou, na anomalia, a parte do valor).
    pub fn leitura_do_valor(self) -> Option<Leitura> {
        let a = self.ano?;
        let anos = usize::try_from(a - PRIMEIRO_ANO).ok()?;
        Some(match self.mes {
            Some(m) => Leitura {
                url: format!("{PASTA}power_imerg_monthly_spatial_utc.zarr"),
                passo: anos * 12 + m as usize - 1,
                dias: dias_do_mes(a, m),
                nome: format!("BrasilData: IMERG mensal {} lido no Zarr", anos * 12 + m as usize - 1),
            },
            None => Leitura {
                url: format!("{PASTA}power_imerg_annual_spatial_utc.zarr"),
                passo: anos,
                dias: if bissexto(a) { 366.0 } else { 365.0 },
                nome: format!("BrasilData: IMERG anual {anos} lido no Zarr"),
            },
        })
    }

    /// A média de 2001 a 2020 do mês do ano, ou do ano.
    pub fn leitura_da_media(self) -> Leitura {
        let (passo, dias) = match self.mes {
            Some(2) => (1, 28.25),
            Some(m) => (m as usize - 1, dias_do_mes(2001, m)),
            None => (12, 365.25),
        };
        Leitura {
            url: format!("{PASTA}power_imerg_climatology_spatial_utc.zarr"),
            passo,
            dias,
            nome: format!("BrasilData: IMERG climatologia {passo} lido no Zarr"),
        }
    }

    /// As leituras do Zarr: uma no valor e na média; o valor e a média na anomalia.
    pub fn leituras(self) -> Vec<Leitura> {
        match self.medida {
            Medida::Valor => self.leitura_do_valor().into_iter().collect(),
            Medida::Media => vec![self.leitura_da_media()],
            Medida::Anomalia => self.leitura_do_valor().into_iter().chain([self.leitura_da_media()]).collect(),
        }
    }

    /// O período por extenso ("julho de 2021", "2021", "julho", "o ano").
    pub fn periodo(self) -> String {
        match (self.mes, self.ano) {
            (Some(m), Some(a)) => format!("{} de {a}", NOMES_DOS_MESES[m as usize - 1]),
            (None, Some(a)) => a.to_string(),
            (Some(m), None) => NOMES_DOS_MESES[m as usize - 1].to_string(),
            (None, None) => "o ano".into(),
        }
    }

    /// O nome da camada.
    pub fn camada(self) -> String {
        match self.medida {
            Medida::Valor => format!("BrasilData: Chuva de {} (IMERG)", self.periodo()),
            Medida::Media => match self.mes {
                Some(_) => format!("BrasilData: Chuva média de {}, {CLIMATOLOGIA} (IMERG)", self.periodo()),
                None => format!("BrasilData: Chuva média do ano, {CLIMATOLOGIA} (IMERG)"),
            },
            Medida::Anomalia => format!("BrasilData: Anomalia da chuva de {} (IMERG)", self.periodo()),
        }
    }

    /// A escala da pintura, em mm.
    pub fn escala(self) -> (f64, f64) {
        match (self.anomalia(), self.ano_todo()) {
            (false, false) => (0.0, ESCALA_MES),
            (false, true) => (0.0, ESCALA_ANO),
            (true, false) => (-ESCALA_ANOMALIA_MES, ESCALA_ANOMALIA_MES),
            (true, true) => (-ESCALA_ANOMALIA_ANO, ESCALA_ANOMALIA_ANO),
        }
    }

    /// Os valores aceitos, em mm (o resto vira sem dado).
    pub fn aceitos(self) -> (f64, f64) {
        if self.anomalia() { (-20_000.0, 20_000.0) } else { (0.0, 20_000.0) }
    }
}

/// Uma leitura do Zarr: o store, o passo do tempo, os dias do período (o total é a taxa em mm/dia
/// vezes eles) e o nome da janela lida.
#[derive(Clone, Debug, PartialEq)]
pub struct Leitura {
    pub url: String,
    pub passo: usize,
    pub dias: f64,
    pub nome: String,
}

pub const ESCALA_MES: f64 = 400.0;
pub const ESCALA_ANO: f64 = 3000.0;
pub const ESCALA_ANOMALIA_MES: f64 = 150.0;
pub const ESCALA_ANOMALIA_ANO: f64 = 600.0;

/// A rampa da anomalia, do marrom (menos chuva) ao verde-azulado (mais chuva), de -`max` a `max`.
pub fn rampa_anomalia(max: f64) -> (String, String) {
    let cores = ["140 81 10", "216 179 101", "245 245 245", "90 180 172", "1 102 94"];
    let texto: Vec<String> = cores.iter().enumerate().map(|(i, c)| format!("{} {c}", -max + 2.0 * max * i as f64 / 4.0)).collect();
    (format!("BrasilData: anomalia da chuva ±{max} mm"), texto.join("\n"))
}

pub fn bissexto(a: i64) -> bool {
    (a % 4 == 0 && a % 100 != 0) || a % 400 == 0
}

pub fn dias_do_mes(a: i64, m: u32) -> f64 {
    match m {
        2 if bissexto(a) => 29.0,
        2 => 28.0,
        4 | 6 | 9 | 11 => 30.0,
        _ => 31.0,
    }
}

/// A janela a ler: o retângulo da área com duas células de margem, para a interpolação.
pub fn janela(c: [f64; 4]) -> [f64; 4] {
    let m = 2.0 * LADO;
    [c[0] - m, c[1] - m, c[2] + m, c[3] + m]
}

/// A reamostragem para células de `celula` metros.
pub fn reamostragem(celula: f64) -> &'static str {
    if celula > LADO_M { "average" } else { "bilinear" }
}

/// Se a camada `nome` é do IMERG, e se é a anomalia.
pub fn ler_camada(nome: &str) -> Option<bool> {
    let n = nome.strip_prefix("BrasilData: ")?.strip_suffix(" (IMERG)")?;
    if n.starts_with("Anomalia da chuva de ") { Some(true) } else { n.starts_with("Chuva ").then_some(false) }
}

/// Se a camada `nome` é do ano todo (o nome não traz mês).
pub fn do_ano_todo(nome: &str) -> bool {
    !NOMES_DOS_MESES.iter().any(|m| nome.contains(m))
}

pub const CITACAO: &str = "NASA GPM IMERG V07 (o Final; os meses mais recentes podem ser de uma rodada preliminar) (Huffman, G.J. et al. 2023. GPM IMERG Final Precipitation L3 Half Hourly 0.1 degree x 0.1 degree V07, NASA GES DISC, doi:10.5067/GPM/IMERG/3B-HH/07), em totais mensais e anuais e na climatologia de 2001 a 2020 dos stores Zarr do NASA POWER (The data was obtained from the NASA Langley Research Center (LaRC) POWER Project funded through the NASA Earth Science/Applied Science Program); 0,1°, interpolado para a grade do projeto e recortado pela área";
pub const LICENCA: &str = "dados da NASA, de uso livre (sem restrições), com a citação";
pub const NOTA: &str = "Estimativa por satélites de micro-ondas e infravermelho, calibrada com pluviômetros (IMERG, 0,1°, cerca de 11 km); cobre a terra e o mar, e erra mais nas chuvas fortes e curtas e no relevo.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_o_periodo() {
        assert_eq!(ler_periodo(Some("07/2021")), Ok((Some(2021), Some(7))));
        assert_eq!(ler_periodo(Some(" 2024 ")), Ok((Some(2024), None)));
        assert_eq!(ler_periodo(Some("7")), Ok((None, Some(7))));
        assert_eq!(ler_periodo(None), Ok((None, None)));
        assert!(ler_periodo(Some("13/2021")).is_err());
        assert!(ler_periodo(Some("13")).is_err());
        assert!(ler_periodo(Some("julho")).is_err());
    }

    #[test]
    fn os_passos_e_os_dias() {
        let e = Escolha::nova(Medida::Valor, Some(2024), Some(1), 2026).unwrap();
        let l = e.leitura_do_valor().unwrap();
        assert_eq!((l.passo, l.dias), (312, 31.0));
        assert!(l.url.ends_with("power_imerg_monthly_spatial_utc.zarr"));
        let e = Escolha::nova(Medida::Valor, Some(2024), Some(2), 2026).unwrap();
        assert_eq!(e.leitura_do_valor().unwrap().dias, 29.0);
        let e = Escolha::nova(Medida::Valor, Some(2024), None, 2026).unwrap();
        let l = e.leitura_do_valor().unwrap();
        assert_eq!((l.passo, l.dias), (26, 366.0));
        let e = Escolha::nova(Medida::Media, Some(2024), None, 2026).unwrap();
        assert_eq!(e.ano, None);
        assert_eq!(e.leituras().len(), 1);
        assert_eq!(e.leituras()[0].passo, 12);
        let e = Escolha::nova(Medida::Anomalia, Some(2021), Some(7), 2026).unwrap();
        let l = e.leituras();
        assert_eq!((l[0].passo, l[1].passo), (282, 6));
        assert!(Escolha::nova(Medida::Valor, Some(1997), Some(7), 2026).is_err());
        assert!(Escolha::nova(Medida::Anomalia, None, Some(7), 2026).is_err());
    }

    #[test]
    fn nomes_das_camadas() {
        let e = Escolha::nova(Medida::Valor, Some(2021), Some(7), 2026).unwrap();
        assert_eq!(e.camada(), "BrasilData: Chuva de julho de 2021 (IMERG)");
        assert_eq!(ler_camada(&e.camada()), Some(false));
        assert!(!do_ano_todo(&e.camada()));
        let e = Escolha::nova(Medida::Anomalia, Some(2024), None, 2026).unwrap();
        assert_eq!(e.camada(), "BrasilData: Anomalia da chuva de 2024 (IMERG)");
        assert_eq!(ler_camada(&e.camada()), Some(true));
        assert!(do_ano_todo(&e.camada()));
        assert_eq!(e.escala(), (-600.0, 600.0));
        let e = Escolha::nova(Medida::Media, None, None, 2026).unwrap();
        assert_eq!(e.camada(), "BrasilData: Chuva média do ano, 2001 a 2020 (IMERG)");
        assert_eq!(ler_camada("BrasilData: Chuva de julho de 2021 (CHIRPS v3)"), None);
    }

    #[test]
    fn rampa_da_anomalia() {
        let (_, t) = rampa_anomalia(150.0);
        assert!(t.starts_with("-150 140 81 10\n"));
        assert!(t.ends_with("150 1 102 94"));
    }
}
