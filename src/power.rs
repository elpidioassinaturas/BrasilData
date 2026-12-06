//! A umidade do solo na zona das raízes, a evapotranspiração, os dias de geada, a temperatura do solo
//! e os graus-dia do NASA POWER, da reanálise MERRA-2 (NASA GMAO): a média de 2001 a 2025, um mês ou
//! um ano desde 1981 e a anomalia dele.
//!
//! - **De onde:** a API regional do POWER, sem login e com CORS, como a radiação solar e o vento
//!   ([`crate::sol`], [`crate::vento`]): a climatologia e, para um ano, a mensal, que traz os 12 meses
//!   e o ano de uma vez. Os pontos vêm na grade do MERRA-2, de 0,625° por 0,5°, só em terra.
//! - **O valor de um mês ou ano, pelo Zarr:** o POWER publica as mesmas grades em stores Zarr 2
//!   públicos no S3 (`nasa-power.s3.amazonaws.com/merra2/spatial/`, com CORS), um pedaço com o globo
//!   por mês ou ano, com o filtro `fixedscaleoffset` do numcodecs, que o RustGIS lê desde a 0.10.0. O
//!   plugin lê a janela da área (`layer.addZarr` com `bbox`, uma leitura só, de qualquer tamanho) nos
//!   stores em hora local (`_lst`, como a API); num RustGIS mais antigo, o valor vem da API. A média
//!   e a anomalia continuam pela API: a climatologia do Zarr é de 2001 a 2020, e a da API, de 2001 a
//!   2025.
//! - **Até quando:** a API mensal só traz os meses em que o MERRA-2 já saiu, com alguns meses de
//!   atraso (em 24/11/2026, até setembro de 2026); o ano, só completo. Os dias mais recentes vêm do
//!   GEOS-IT, outro modelo, que o POWER troca pelo MERRA-2 depois, e só entram na API diária: em
//!   outubro de 2026 ela tinha valor, e a mensal, sem dado. Um mês que ainda não saiu é dito por
//!   [`sem_dado`].
//! - **Como:** cada ponto vira a célula em volta dele, as células viram um raster, que vai para a
//!   grade do projeto por interpolação bilinear e é recortado pela área. A anomalia é a diferença, em
//!   cada ponto, entre o mês (ou o ano) e a média dele em 2001 a 2025.

use crate::risco_fogo::NOMES_DOS_MESES;
use crate::sol;
use crate::vento::LADO;

/// As camadas de passagem.
pub const CELULAS: &str = "BrasilData: NASA POWER em células do MERRA-2";
pub const RASTER: &str = "BrasilData: NASA POWER na grade do MERRA-2";
pub const NA_GRADE: &str = "BrasilData: NASA POWER na grade";

/// O campo das células.
pub const CAMPO: &str = "valor";

/// O sem dado do raster (a anomalia tem valores negativos).
pub const SEM_DADO: f64 = -999.0;

/// O primeiro ano dos dados mensais, e o último que um pedido pode ter (o plugin não sabe o dia de hoje;
/// um mês que ainda não saiu vem sem dado).
pub const PRIMEIRO_ANO: i32 = 1981;
pub const ULTIMO_ANO: i32 = 2100;

/// O que cada comando traz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variavel {
    Umidade,
    Evapotranspiracao,
    Geada,
    TemperaturaSolo,
    GrausDia,
}

/// A média de 2001 a 2025, o valor de um mês ou ano, ou a diferença entre os dois.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    Media,
    Valor,
    Anomalia,
}

/// As variáveis do comando `power-agro` (o RustGIS aceita até 256 comandos num plugin: as três
/// vão num só), na janela e os valores delas ([`crate::dialogos`]).
pub const ESCOLHAS_AGRO: [(&str, &str); 3] =
    [("Dias de geada", "geada"), ("Temperatura do solo", "temperatura-solo"), ("Graus-dia acima de 10 °C", "graus-dia")];

/// A variável do `power-agro`: sem `variavel`, os dias de geada.
pub fn variavel_agro(t: Option<&str>) -> Result<Variavel, String> {
    let t = t.unwrap_or("geada");
    [Variavel::Geada, Variavel::TemperaturaSolo, Variavel::GrausDia]
        .into_iter()
        .find(|v| v.valor() == t)
        .ok_or_else(|| format!("a variável é geada, temperatura-solo ou graus-dia, não '{t}'"))
}

/// As escolhas da janela e os valores delas ([`crate::dialogos`]).
pub const ESCOLHAS_MEDIDAS: [(&str, &str); 3] =
    [("Média de 2001 a 2025", "media"), ("O valor de um mês ou ano", "valor"), ("Anomalia de um mês ou ano", "anomalia")];

impl Variavel {
    pub const TODAS: [Variavel; 5] =
        [Variavel::Umidade, Variavel::Evapotranspiracao, Variavel::Geada, Variavel::TemperaturaSolo, Variavel::GrausDia];

    pub fn comando(self) -> &'static str {
        match self {
            Variavel::Umidade => "power-umidade",
            Variavel::Evapotranspiracao => "power-evapotranspiracao",
            Variavel::Geada | Variavel::TemperaturaSolo | Variavel::GrausDia => "power-agro",
        }
    }

    /// O valor da escolha da variável do comando `power-agro` ([`ESCOLHAS_AGRO`]).
    pub fn valor(self) -> &'static str {
        match self {
            Variavel::Umidade => "umidade",
            Variavel::Evapotranspiracao => "evapotranspiracao",
            Variavel::Geada => "geada",
            Variavel::TemperaturaSolo => "temperatura-solo",
            Variavel::GrausDia => "graus-dia",
        }
    }

    /// Se o valor do ano é a soma dos meses (os dias de geada e os graus-dia), e não a média.
    pub fn soma(self) -> bool {
        matches!(self, Variavel::Geada | Variavel::GrausDia)
    }

    /// O parâmetro do POWER.
    pub fn parametro(self) -> &'static str {
        match self {
            Variavel::Umidade => "GWETROOT",
            Variavel::Evapotranspiracao => "EVLAND",
            Variavel::Geada => "FROST_DAYS",
            Variavel::TemperaturaSolo => "TSOIL1",
            Variavel::GrausDia => "CDD10",
        }
    }

    /// O nome, como começa o da camada.
    pub fn nome(self, anomalia: bool) -> &'static str {
        match (self, anomalia) {
            (Variavel::Umidade, false) => "Umidade do solo nas raízes",
            (Variavel::Umidade, true) => "Anomalia da umidade do solo nas raízes",
            (Variavel::Evapotranspiracao, false) => "Evapotranspiração",
            (Variavel::Evapotranspiracao, true) => "Anomalia da evapotranspiração",
            (Variavel::Geada, false) => "Dias de geada",
            (Variavel::Geada, true) => "Anomalia dos dias de geada",
            (Variavel::TemperaturaSolo, false) => "Temperatura do solo",
            (Variavel::TemperaturaSolo, true) => "Anomalia da temperatura do solo",
            (Variavel::GrausDia, false) => "Graus-dia acima de 10 °C",
            (Variavel::GrausDia, true) => "Anomalia dos graus-dia acima de 10 °C",
        }
    }

    /// O nome por extenso, para os avisos.
    pub fn por_extenso(self) -> &'static str {
        match self {
            Variavel::Umidade => "a umidade do solo na zona das raízes (o primeiro metro)",
            Variavel::Evapotranspiracao => "a evapotranspiração da terra",
            Variavel::Geada => "os dias de geada (mínima a 2 m abaixo de 0 °C)",
            Variavel::TemperaturaSolo => "a temperatura da camada de cima do solo",
            Variavel::GrausDia => "os graus-dia acima de 10 °C",
        }
    }

    pub fn unidade(self) -> &'static str {
        match self {
            Variavel::Umidade => "da saturação",
            Variavel::Evapotranspiracao => "mm por dia",
            Variavel::Geada => "dias",
            Variavel::TemperaturaSolo => "°C",
            Variavel::GrausDia => "°C·dia",
        }
    }

    /// As casas dos números nos avisos.
    pub fn casas(self) -> usize {
        match self {
            Variavel::Umidade => 2,
            Variavel::Evapotranspiracao | Variavel::Geada | Variavel::TemperaturaSolo => 1,
            Variavel::GrausDia => 0,
        }
    }

    /// A escala das cores; `ano_todo`, a de um ano inteiro (nas somas, maior que a de um mês). Nos
    /// 2.264 pontos do Brasil, 96% das médias dos meses da umidade ficam entre 0,35 e 0,95 e as da
    /// evapotranspiração, entre 0,4 e 5,2; nas anomalias dos meses de sete anos (1998, 2012, 2015, 2016,
    /// 2023, 2024 e 2026), os percentis 1 e 99 de cada ano vão de −0,27 a 0,22 e de −2,9 a 1,7. Nas
    /// climatologias de 1.700 pontos do Brasil e do Uruguai (2001 a 2025), os percentis 1 e 99 dos
    /// meses vão de 12 a 32 °C na temperatura do solo e de 106 a 638 nos graus-dia (de 2.600 a 6.800
    /// no ano), e os dias de geada chegam a 4,5 num mês e 8,5 no ano; em 2021 e 2024, as anomalias
    /// (percentis 1 e 99) foram de −1,4 a 2,4 dias de geada num mês (−5,7 a 4,8 no ano), de −1,6 a
    /// 4,8 °C no solo e de −44 a 125 graus-dia num mês (−140 a 913 no ano).
    pub fn escala(self, anomalia: bool, ano_todo: bool) -> (f64, f64) {
        match (self, anomalia, ano_todo) {
            (Variavel::Umidade, false, _) => (0.2, 1.0),
            (Variavel::Umidade, true, _) => (-0.2, 0.2),
            (Variavel::Evapotranspiracao, false, _) => (0.0, 6.0),
            (Variavel::Evapotranspiracao, true, _) => (-2.0, 2.0),
            (Variavel::Geada, false, false) => (0.0, 5.0),
            (Variavel::Geada, false, true) => (0.0, 10.0),
            (Variavel::Geada, true, false) => (-3.0, 3.0),
            (Variavel::Geada, true, true) => (-6.0, 6.0),
            (Variavel::TemperaturaSolo, false, _) => (10.0, 32.0),
            (Variavel::TemperaturaSolo, true, _) => (-4.0, 4.0),
            (Variavel::GrausDia, false, false) => (100.0, 650.0),
            (Variavel::GrausDia, false, true) => (2500.0, 7000.0),
            (Variavel::GrausDia, true, false) => (-120.0, 120.0),
            (Variavel::GrausDia, true, true) => (-900.0, 900.0),
        }
    }

    /// Os valores aceitos, com folga.
    pub fn aceitos(self, anomalia: bool, ano_todo: bool) -> (f64, f64) {
        let (a, b) = match (self, anomalia) {
            (Variavel::Umidade, false) => (0.0, 1.0),
            (Variavel::Umidade, true) => (-1.0, 1.0),
            (Variavel::Evapotranspiracao, false) => (0.0, 30.0),
            (Variavel::Evapotranspiracao, true) => (-30.0, 30.0),
            (Variavel::Geada, false) => (0.0, 31.0),
            (Variavel::Geada, true) => (-31.0, 31.0),
            (Variavel::TemperaturaSolo, false) => (-30.0, 70.0),
            (Variavel::TemperaturaSolo, true) => (-30.0, 30.0),
            (Variavel::GrausDia, false) => (0.0, 1000.0),
            (Variavel::GrausDia, true) => (-1000.0, 1000.0),
        };
        if ano_todo && self.soma() { (a * 12.0, b * 12.0) } else { (a, b) }
    }

    /// A rampa (o nome e o texto do `ramp.add`, formato GDAL): do marrom (seco) ao verde-azulado
    /// (úmido), a da evapotranspiração do JAXA, ou, nas anomalias, as duas pontas com o branco no zero.
    pub fn rampa(self, anomalia: bool, ano_todo: bool) -> (&'static str, String) {
        let (nome, cores): (&str, [&str; 5]) = match (self, anomalia) {
            (Variavel::Umidade, false) => {
                ("BrasilData: umidade nas raízes", ["140 81 10", "216 179 101", "246 232 195", "90 180 172", "1 102 94"])
            }
            (Variavel::Umidade, true) => {
                ("BrasilData: anomalia da umidade", ["140 81 10", "216 179 101", "245 245 245", "90 180 172", "1 102 94"])
            }
            (Variavel::Evapotranspiracao, false) => {
                ("BrasilData: evapotranspiração", ["255 255 204", "194 230 153", "120 198 121", "49 163 84", "0 104 55"])
            }
            (Variavel::Evapotranspiracao, true) => {
                ("BrasilData: anomalia da evapotranspiração", ["140 81 10", "216 179 101", "245 245 245", "127 191 123", "27 120 55"])
            }
            // Os dias de geada, do branco ao azul; a anomalia, com mais geada em azul.
            (Variavel::Geada, false) => {
                ("BrasilData: dias de geada", ["247 251 255", "198 219 239", "107 174 214", "33 113 181", "8 48 107"])
            }
            (Variavel::Geada, true) => {
                ("BrasilData: anomalia dos dias de geada", ["178 24 43", "244 165 130", "247 247 247", "146 197 222", "33 102 172"])
            }
            // A temperatura e os graus-dia, do azul ao vermelho; as anomalias, com o calor em vermelho.
            (Variavel::TemperaturaSolo | Variavel::GrausDia, false) => {
                (self.nome_da_rampa(), ["49 54 149", "116 173 209", "255 255 191", "244 109 67", "165 0 38"])
            }
            (Variavel::TemperaturaSolo | Variavel::GrausDia, true) => {
                (self.nome_da_rampa(), ["33 102 172", "146 197 222", "247 247 247", "244 165 130", "178 24 43"])
            }
        };
        let (a, b) = self.escala(anomalia, ano_todo);
        let texto: Vec<String> =
            cores.iter().enumerate().map(|(i, c)| format!("{} {c}", sol::decimos(a + (b - a) * i as f64 / 4.0))).collect();
        (nome, texto.join("\n"))
    }

    /// O nome da rampa da temperatura do solo e dos graus-dia (uma por comando, que as escalas mudam).
    fn nome_da_rampa(self) -> &'static str {
        match self {
            Variavel::TemperaturaSolo => "BrasilData: temperatura do solo",
            _ => "BrasilData: graus-dia",
        }
    }

    /// O título da barra de cores do layout e quantos valores ela mostra.
    pub fn barra(self, anomalia: bool) -> (&'static str, usize) {
        match (self, anomalia) {
            (Variavel::Umidade, false) => ("Umidade do solo (0: seco; 1: saturado)", 5),
            (Variavel::Umidade, true) => ("Diferença da média (fração da saturação)", 5),
            (Variavel::Evapotranspiracao, false) => ("Evapotranspiração (mm por dia)", 7),
            (Variavel::Evapotranspiracao, true) => ("Diferença da média (mm por dia)", 5),
            (Variavel::Geada, false) => ("Dias de geada", 6),
            (Variavel::Geada, true) => ("Diferença da média (dias de geada)", 5),
            (Variavel::TemperaturaSolo, false) => ("Temperatura do solo (°C)", 5),
            (Variavel::TemperaturaSolo, true) => ("Diferença da média (°C)", 5),
            (Variavel::GrausDia, false) => ("Graus-dia acima de 10 °C", 5),
            (Variavel::GrausDia, true) => ("Diferença da média (graus-dia)", 5),
        }
    }

    /// A citação, como o POWER pede.
    pub fn citacao(self) -> &'static str {
        match self {
            Variavel::Umidade => {
                "The data was obtained from the NASA Langley Research Center (LaRC) POWER Project funded through the NASA Earth Science/Applied Science Program (APIs mensal e de climatologia e stores Zarr do MERRA-2). Umidade do solo na zona das raízes (GWETROOT), da reanálise MERRA-2 (NASA GMAO; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1), em células de 0,625° por 0,5°; a climatologia e a referência da anomalia são de 2001 a 2025; interpolada para a grade do projeto e recortada pela área"
            }
            Variavel::Evapotranspiracao => {
                "The data was obtained from the NASA Langley Research Center (LaRC) POWER Project funded through the NASA Earth Science/Applied Science Program (APIs mensal e de climatologia e stores Zarr do MERRA-2). Evapotranspiração da terra (EVLAND), da reanálise MERRA-2 (NASA GMAO; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1), em células de 0,625° por 0,5°; a climatologia e a referência da anomalia são de 2001 a 2025; interpolada para a grade do projeto e recortada pela área"
            }
            Variavel::Geada => {
                "The data was obtained from the NASA Langley Research Center (LaRC) POWER Project funded through the NASA Earth Science/Applied Science Program (APIs mensal e de climatologia e stores Zarr do MERRA-2). Dias de geada (FROST_DAYS: dias com a mínima a 2 m abaixo de 0 °C), da reanálise MERRA-2 (NASA GMAO; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1), em células de 0,625° por 0,5°; a climatologia e a referência da anomalia são de 2001 a 2025; interpolada para a grade do projeto e recortada pela área"
            }
            Variavel::TemperaturaSolo => {
                "The data was obtained from the NASA Langley Research Center (LaRC) POWER Project funded through the NASA Earth Science/Applied Science Program (APIs mensal e de climatologia e stores Zarr do MERRA-2). Temperatura da camada 1 do solo do modelo (TSOIL1), da reanálise MERRA-2 (NASA GMAO; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1), em células de 0,625° por 0,5°; a climatologia e a referência da anomalia são de 2001 a 2025; interpolada para a grade do projeto e recortada pela área"
            }
            Variavel::GrausDia => {
                "The data was obtained from the NASA Langley Research Center (LaRC) POWER Project funded through the NASA Earth Science/Applied Science Program (APIs mensal e de climatologia e stores Zarr do MERRA-2). Graus-dia acima de 10 °C (CDD10), do NASA POWER com a temperatura da reanálise MERRA-2 (NASA GMAO; Gelaro et al., 2017, doi:10.1175/JCLI-D-16-0758.1), em células de 0,625° por 0,5°; a climatologia e a referência da anomalia são de 2001 a 2025; interpolada para a grade do projeto e recortada pela área"
            }
        }
    }
}

/// Um pedido conferido: a medida, o ano (na média, nenhum) e o mês (nenhum: o ano).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Escolha {
    pub medida: Medida,
    pub ano: Option<i32>,
    pub mes: Option<u8>,
}

/// O pedido do comando: sem `medida`, um ano pede o valor dele e, sem ano, a média. Na média, o ano
/// (que a janela sempre manda) não conta.
pub fn conferir(medida: Option<&str>, ano: Option<f64>, mes: Option<f64>) -> Result<Escolha, String> {
    let mes = sol::conferir_mes(mes)?;
    let medida = match medida {
        None if ano.is_some() => Medida::Valor,
        None | Some("media") => Medida::Media,
        Some("valor") => Medida::Valor,
        Some("anomalia") => Medida::Anomalia,
        Some(m) => return Err(format!("a medida é media, valor ou anomalia, não '{m}'")),
    };
    if medida == Medida::Media {
        return Ok(Escolha { medida, ano: None, mes });
    }
    let ano = ano.ok_or("diga o ano (e o mês, se for de um mês)")?;
    if ano.fract() != 0.0 || ano < f64::from(PRIMEIRO_ANO) || ano > f64::from(ULTIMO_ANO) {
        return Err(format!("o ano vai de {PRIMEIRO_ANO} em diante, não {ano}"));
    }
    Ok(Escolha { medida, ano: Some(ano as i32), mes })
}

/// O erro de um pedido sem nenhum ponto com dado: um mês ou ano que ainda não saiu, ou uma área no mar.
pub fn sem_dado(v: Variavel, e: Escolha) -> String {
    match e.ano {
        Some(_) => format!(
            "o NASA POWER não tem {} em {} nesta área: os meses saem com alguns meses de atraso (o ano, só completo), e o mar não tem dado",
            v.por_extenso(),
            e.periodo()
        ),
        None => format!("o NASA POWER não tem {} nesta área: o mar não tem dado", v.por_extenso()),
    }
}

/// "março".
fn nome_do_mes(mes: u8) -> &'static str {
    NOMES_DOS_MESES.get(usize::from(mes).wrapping_sub(1)).copied().unwrap_or_default()
}

impl Escolha {
    pub fn anomalia(self) -> bool {
        self.medida == Medida::Anomalia
    }

    /// Se é o ano inteiro (sem mês): nos dias de geada e nos graus-dia, a soma dos meses.
    pub fn ano_todo(self) -> bool {
        self.mes.is_none()
    }

    /// O período: "média do ano", "média de março", "2024" ou "março de 2024".
    pub fn periodo(self) -> String {
        match (self.ano, self.mes) {
            (None, None) => "média do ano".into(),
            (None, Some(m)) => format!("média de {}", nome_do_mes(m)),
            (Some(a), None) => a.to_string(),
            (Some(a), Some(m)) => format!("{} de {a}", nome_do_mes(m)),
        }
    }

    /// O nome da camada.
    pub fn camada(self, v: Variavel) -> String {
        format!("BrasilData: {}, {}{FIM}", v.nome(self.anomalia()), self.periodo())
    }

    /// Os dias do período, para o total da evapotranspiração (na média, com os 29 de fevereiro).
    pub fn dias(self) -> f64 {
        let bissexto = self.ano.is_some_and(|a| a % 4 == 0 && (a % 100 != 0 || a % 400 == 0));
        let extra = match self.ano {
            None => 0.25,
            Some(_) if bissexto => 1.0,
            Some(_) => 0.0,
        };
        match self.mes {
            None => 365.0 + extra,
            Some(2) => 28.0 + extra,
            Some(4 | 6 | 9 | 11) => 30.0,
            Some(_) => 31.0,
        }
    }
}

/// O fim do nome das camadas.
const FIM: &str = " (NASA POWER)";

/// A pasta dos stores Zarr do MERRA-2 no POWER (Zarr 2, públicos, com CORS).
pub const ZARR: &str = "https://nasa-power.s3.amazonaws.com/merra2/spatial/";

/// O store e o passo do tempo do valor de um mês ou ano no Zarr, nos stores em hora local (como a
/// API): o mensal tem um passo por mês desde janeiro de 1981, e o anual, um por ano. Na média e na
/// anomalia, nada: elas vêm da API, com a climatologia de 2001 a 2025.
pub fn no_zarr(e: Escolha) -> Option<(String, usize)> {
    if e.medida != Medida::Valor {
        return None;
    }
    let anos = usize::try_from(e.ano? - PRIMEIRO_ANO).ok()?;
    Some(match e.mes {
        Some(m) => (format!("{ZARR}power_merra2_monthly_spatial_lst.zarr"), anos * 12 + usize::from(m) - 1),
        None => (format!("{ZARR}power_merra2_annual_spatial_lst.zarr"), anos),
    })
}

/// O nome da janela lida no Zarr: um por variável e passo, para o comando, quando roda de novo
/// depois de a janela chegar (no app web), achar a que pediu.
pub fn janela_lida(v: Variavel, passo: usize) -> String {
    format!("BrasilData: NASA POWER {} {passo} lido no Zarr", v.parametro())
}

/// A janela a ler: o retângulo da área com uma célula do MERRA-2 de margem, para a interpolação.
pub fn janela(c: [f64; 4]) -> [f64; 4] {
    [c[0] - LADO.0, c[1] - LADO.1, c[2] + LADO.0, c[3] + LADO.1]
}

/// Se o erro do Zarr diz que o passo não tem dado: um mês ou ano que ainda não saiu (os stores vão
/// até 2029, com os passos futuros vazios).
pub fn zarr_sem_dado(erro: &str) -> bool {
    erro.contains("none of the slice's chunks")
}

/// A variável, se é a anomalia e o período da camada `nome`.
pub fn ler_camada(nome: &str) -> Option<(Variavel, bool, &str)> {
    let n = nome.strip_prefix("BrasilData: ")?.strip_suffix(FIM)?;
    Variavel::TODAS
        .into_iter()
        .flat_map(|v| [(v, false), (v, true)])
        .find_map(|(v, a)| n.strip_prefix(v.nome(a))?.strip_prefix(", ").map(|p| (v, a, p)))
}

/// Os pedidos que cobrem o retângulo `c`, em CSV: os do ano (no valor e na anomalia) e os da média (na
/// média e na anomalia).
pub fn pedidos(c: [f64; 4], v: Variavel, e: Escolha) -> (Vec<String>, Vec<String>) {
    let do_ano = e.ano.map(|a| sol::pedidos_do_ano(c, v.parametro(), a)).unwrap_or_default();
    let da_media = if e.medida == Medida::Valor { Vec::new() } else { sol::pedidos_de(c, v.parametro()) };
    (do_ano, da_media)
}

/// As células, como o texto de um GeoJSON com o valor em [`CAMPO`], das respostas do ano e da média, e
/// quantos são os pontos com dado. Na anomalia, a diferença em cada ponto que está nas duas.
pub fn celulas(do_ano: &[&str], da_media: &[&str], v: Variavel, e: Escolha) -> (String, usize) {
    let ler = |r: &[&str]| sol::pontos_de(r, v.parametro(), LADO, e.mes);
    let pontos = match e.medida {
        Medida::Media => ler(da_media),
        Medida::Valor => ler(do_ano),
        Medida::Anomalia => {
            let media: std::collections::HashMap<_, _> =
                ler(da_media).into_iter().map(|(x, y, m)| (sol::chave_do_ponto(x, y, LADO), m)).collect();
            ler(do_ano).into_iter().filter_map(|(x, y, a)| Some((x, y, a - media.get(&sol::chave_do_ponto(x, y, LADO))?))).collect()
        }
    };
    (sol::celulas_dos_pontos(&pontos, LADO, CAMPO), pontos.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const MENSAL: &str = "-BEGIN HEADER-\r\nGWETROOT     MERRA-2 Root Zone Soil Wetness (1) \r\n-END HEADER-\r\nPARAMETER,YEAR,LAT,LON,JAN,FEB,MAR,APR,MAY,JUN,JUL,AUG,SEP,OCT,NOV,DEC,ANN\r\n";
    const MEDIA: &str = "-BEGIN HEADER-\r\nGWETROOT     MERRA-2 Root Zone Soil Wetness (1) \r\n-END HEADER-\r\nPARAMETER,LAT,LON,JAN,FEB,MAR,APR,MAY,JUN,JUL,AUG,SEP,OCT,NOV,DEC,ANN\r\n";

    fn resposta(t: String) -> String {
        json!({"ok": {"status": 200, "text": t}}).to_string()
    }

    fn e(medida: Medida, ano: Option<i32>, mes: Option<u8>) -> Escolha {
        Escolha { medida, ano, mes }
    }

    fn valores(texto: &str) -> Vec<(f64, f64, f64)> {
        let fc: Value = serde_json::from_str(texto).unwrap();
        fc["features"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let c = &f["geometry"]["coordinates"][0];
                let meio = |i: usize| (c[0][i].as_f64().unwrap() + c[2][i].as_f64().unwrap()) / 2.0;
                (meio(0), meio(1), f["properties"][CAMPO].as_f64().unwrap())
            })
            .collect()
    }

    #[test]
    fn o_pedido_confere_o_ano_e_o_mes() {
        assert_eq!(conferir(None, None, None), Ok(e(Medida::Media, None, None)));
        assert_eq!(conferir(None, Some(2024.0), Some(9.0)), Ok(e(Medida::Valor, Some(2024), Some(9))));
        assert_eq!(conferir(Some("media"), Some(2024.0), Some(9.0)), Ok(e(Medida::Media, None, Some(9))));
        assert_eq!(conferir(Some("anomalia"), Some(1981.0), None), Ok(e(Medida::Anomalia, Some(1981), None)));
        assert!(conferir(Some("anomalia"), None, Some(3.0)).is_err());
        assert!(conferir(Some("valor"), Some(1980.0), None).is_err());
        assert!(conferir(Some("valor"), Some(2101.0), None).is_err());
        assert!(conferir(Some("valor"), Some(2001.5), None).is_err());
        assert!(conferir(Some("outra"), None, None).is_err());
        assert!(conferir(Some("valor"), Some(2026.0), Some(9.0)).is_ok());
        // Um mês que ainda não saiu não é recusado antes: a API diz que não tem, e o aviso, por quê.
        let futuro = conferir(Some("valor"), Some(2027.0), Some(10.0)).unwrap();
        let t = sem_dado(Variavel::Umidade, futuro);
        assert!(t.contains("em outubro de 2027") && t.contains("atraso"), "{t}");
        assert!(!sem_dado(Variavel::Umidade, e(Medida::Media, None, None)).contains("atraso"));
    }

    #[test]
    fn os_nomes_vao_e_voltam() {
        for v in Variavel::TODAS {
            for (esc, periodo) in [
                (e(Medida::Media, None, None), "média do ano"),
                (e(Medida::Media, None, Some(3)), "média de março"),
                (e(Medida::Valor, Some(2024), Some(9)), "setembro de 2024"),
                (e(Medida::Anomalia, Some(2023), None), "2023"),
            ] {
                assert_eq!(ler_camada(&esc.camada(v)), Some((v, esc.anomalia(), periodo)));
            }
        }
        assert_eq!(
            e(Medida::Anomalia, Some(2024), Some(9)).camada(Variavel::Umidade),
            "BrasilData: Anomalia da umidade do solo nas raízes, setembro de 2024 (NASA POWER)"
        );
        for outra in [sol::CAMADA, crate::vento::CAMADA, "BrasilData: Evapotranspiração (GCOM-C, JAXA)"] {
            assert_eq!(ler_camada(outra), None);
        }
        assert!(!sol::eh_do_sol(&e(Medida::Media, None, None).camada(Variavel::Umidade)));
        assert!(!crate::vento::eh_do_vento(&e(Medida::Media, None, None).camada(Variavel::Umidade)));
    }

    #[test]
    fn os_pedidos_de_cada_medida() {
        let c = [-43.0, -20.85, -42.75, -20.62];
        let (a, m) = pedidos(c, Variavel::Umidade, e(Medida::Anomalia, Some(2024), Some(9)));
        assert!(
            a[0].contains("monthly/regional?start=2024&end=2024&") && a[0].ends_with("&parameters=GWETROOT&community=RE&format=CSV"),
            "{}",
            a[0]
        );
        assert!(m[0].contains("climatology/regional?latitude-min=-22&") && a.len() == 1 && m.len() == 1);
        let (a, m) = pedidos(c, Variavel::Evapotranspiracao, e(Medida::Valor, Some(2024), None));
        assert_eq!((a.len(), m.len()), (1, 0));
        assert_eq!(pedidos(c, Variavel::Evapotranspiracao, e(Medida::Media, None, None)).0.len(), 0);
    }

    #[test]
    fn a_anomalia_e_a_diferenca_em_cada_ponto_e_os_vazios_ficam_de_fora() {
        let mes = |x: f64, y: f64, set: &str, ann: &str| {
            format!("GWETROOT,2024,{y},{x},0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8,{set},0.1,0.2,0.3,{ann}\r\n")
        };
        let media =
            |x: f64, y: f64, set: f64, ann: f64| format!("GWETROOT,{y},{x},0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8,{set},0.1,0.2,0.3,{ann}\r\n");
        let ano = resposta(format!(
            "{MENSAL}{}{}{}",
            mes(-42.5, -20.5, "0.40", "0.50"),
            mes(-41.875, -20.5, "", ""),
            mes(-42.5, -20.0, "0.60", "0.55")
        ));
        let clim = resposta(format!("{MEDIA}{}{}", media(-42.5, -20.5, 0.55, 0.52), media(-42.5, -20.0, 0.5, 0.5)));
        let (t, n) = celulas(&[&ano], &[&clim], Variavel::Umidade, e(Medida::Anomalia, Some(2024), Some(9)));
        assert_eq!(n, 2);
        let vs = valores(&t);
        let no = |x: f64, y: f64| vs.iter().find(|v| (v.0 - x).abs() < 1e-6 && (v.1 - y).abs() < 1e-6).unwrap().2;
        assert!((no(-42.5, -20.5) + 0.15).abs() < 1e-9 && (no(-42.5, -20.0) - 0.1).abs() < 1e-9);
        assert_eq!(vs.len(), 2);
        let (t, n) = celulas(&[&ano], &[], Variavel::Umidade, e(Medida::Valor, Some(2024), None));
        assert_eq!((n, valores(&t)[0].2), (2, 0.5));
        let (_, n) = celulas(&[], &[&clim], Variavel::Umidade, e(Medida::Media, None, Some(9)));
        assert_eq!(n, 2);
        // Nada em comum, nenhuma célula.
        assert_eq!(celulas(&[&ano], &[], Variavel::Umidade, e(Medida::Anomalia, Some(2024), Some(9))).1, 0);
    }

    #[test]
    fn o_valor_de_um_mes_ou_ano_vem_do_zarr_e_a_media_e_a_anomalia_da_api() {
        let (u, p) = no_zarr(e(Medida::Valor, Some(2024), Some(1))).unwrap();
        assert_eq!((u.as_str(), p), ("https://nasa-power.s3.amazonaws.com/merra2/spatial/power_merra2_monthly_spatial_lst.zarr", 516));
        let (u, p) = no_zarr(e(Medida::Valor, Some(1981), None)).unwrap();
        assert!(u.ends_with("power_merra2_annual_spatial_lst.zarr") && p == 0, "{u} {p}");
        assert_eq!(no_zarr(e(Medida::Valor, Some(2024), None)).unwrap().1, 43);
        assert_eq!(no_zarr(e(Medida::Media, None, Some(1))), None);
        assert_eq!(no_zarr(e(Medida::Anomalia, Some(2024), Some(1))), None);
        let j = janela([-43.0, -21.0, -42.0, -20.0]);
        assert_eq!(j, [-43.625, -21.5, -41.375, -19.5]);
        assert!(zarr_sem_dado("layer.addZarr: …: PRECTOTCORR: none of the slice's chunks could be read"));
        assert!(janela_lida(Variavel::Geada, 486).contains("FROST_DAYS 486"));
    }

    #[test]
    fn as_somas_tem_a_escala_do_ano_maior_que_a_do_mes() {
        assert_eq!(Variavel::GrausDia.escala(false, true), (2500.0, 7000.0));
        assert_eq!(Variavel::GrausDia.aceitos(false, true), (0.0, 12000.0));
        assert_eq!(Variavel::TemperaturaSolo.aceitos(false, true), Variavel::TemperaturaSolo.aceitos(false, false));
        assert!(Variavel::Geada.soma() && !Variavel::Umidade.soma());
        let (n, r) = Variavel::TemperaturaSolo.rampa(true, false);
        assert!(
            n.contains("temperatura do solo")
                && r.contains(
                    "
0.0000 247 247 247
"
                ),
            "{r}"
        );
        assert_eq!(Variavel::TODAS.iter().map(|v| v.comando()).collect::<std::collections::HashSet<_>>().len(), 3);
        assert_eq!(variavel_agro(None), Ok(Variavel::Geada));
        assert_eq!(variavel_agro(Some("graus-dia")), Ok(Variavel::GrausDia));
        assert!(variavel_agro(Some("umidade")).is_err());
        for (_, v) in ESCOLHAS_AGRO {
            assert!(variavel_agro(Some(v)).is_ok());
        }
    }

    #[test]
    fn as_rampas_e_os_dias() {
        let (_, r) = Variavel::Umidade.rampa(true, false);
        assert!(
            r.starts_with("-0.2000 140 81 10\n-0.1000 ") && r.contains("\n0.0000 245 245 245\n") && r.ends_with("0.2000 1 102 94"),
            "{r}"
        );
        assert_eq!(e(Medida::Valor, Some(2024), Some(2)).dias(), 29.0);
        assert_eq!(e(Medida::Valor, Some(2023), None).dias(), 365.0);
        assert_eq!(e(Medida::Media, None, Some(9)).dias(), 30.0);
        assert_eq!(e(Medida::Media, None, None).dias(), 365.25);
    }
}
