//! A chuva de agora do Hidroestimador do INPE: a taxa de chuva instantânea estimada pelo
//! infravermelho do GOES-19, a cada 10 minutos, na América do Sul.
//!
//! - **De onde:** o repositório de imagens da DSA/CPTEC (`ftp.cptec.inpe.br/goes/goes19/hidroest/est_prec/`,
//!   HTTPS, sem login, com CORS), um binário GrADS por horário: `AAAA/MM/S11166352_AAAAMMDDhhmm.bin`
//!   (4,35 MB, inteiros de 2 bytes) com o descritor `.ctl` ao lado. O RustGIS lê o `.ctl` pelo
//!   endereço e baixa o `.bin` inteiro (`layer.addUrl`, da 0.11.0 em diante: opengeos/RustGIS#3888).
//! - **A grade:** 1349 × 1613 células de 0,0382513° × 0,0359477° (cerca de 4 km), de 82° O a
//!   30,4° O e de 45° S a 13° N, em longitude e latitude (WGS 84).
//! - **Os valores:** a chuva em mm/h vezes 10. O `UNDEF 0` do descritor faz toda célula seca virar
//!   sem dado: no mapa fica só a chuva, e a média e o máximo do aviso são dos lugares onde chove.
//! - **O último horário:** o plugin não tem relógio. O dia de hoje vem de um pedido mínimo à
//!   previsão do Open-Meteo, e a listagem da pasta do mês, filtrada pelo dia (`?P=*AAAAMMDD*.ctl`,
//!   uns 30 kB em vez dos 2,7 MB do mês inteiro), diz o último arquivo.
//! - **Conferido em 14/12/2026:** o arquivo das 15h40 UTC saiu às 15h54; abriu em 1,4 s no
//!   `rustgis-cli` 0.11.0, com a chuva de 0,1 a 57,1 mm/h em 57.377 células.

use crate::datas::Data;

/// A pasta das taxas de chuva instantâneas.
pub const BASE: &str = "https://ftp.cptec.inpe.br/goes/goes19/hidroest/est_prec/";

/// O começo do nome de cada arquivo (o código do produto no repositório da DSA).
pub const PRODUTO: &str = "S11166352_";

/// O começo do nome da camada.
pub const PREFIXO_CAMADA: &str = "BrasilData: Chuva agora (Hidroestimador, INPE), ";

/// As camadas de passagem: o arquivo lido, ele em mm/h e na grade do projeto.
pub const EM_MM: &str = "BrasilData: Hidroestimador em mm/h";
pub const NA_GRADE: &str = "BrasilData: Hidroestimador na grade";

/// A grade do Hidroestimador: o lado da célula em graus (o maior dos dois) e em metros no equador.
pub const LADO: f64 = 0.038_251_3;
pub const LADO_M: f64 = LADO * 111_320.0;

/// O retângulo da grade (oeste, sul, leste, norte), dos centros das células de borda.
pub const COBERTURA: [f64; 4] = [-82.0, -44.95, -30.45, 13.0];

/// A escala das cores, em mm/h: a cor mais escura de 20 mm/h para cima (chuva forte).
pub const ESCALA: f64 = 20.0;

/// O primeiro dia do arquivo no repositório.
pub const INICIO: Data = Data { ano: 2025, mes: 4, dia: 1 };

pub const CITACAO: &str = "INPE/CPTEC, Divisão de Satélites e Sistemas Ambientais (DSA): Hidroestimador, taxa de chuva instantânea estimada pela temperatura do topo das nuvens no infravermelho do GOES-19 (Vicente, G. A., Scofield, R. A. e Menzel, W. P. 1998. The operational GOES infrared rainfall estimation technique. Bulletin of the American Meteorological Society 79(9), 1883-1898), cerca de 4 km a cada 10 minutos, binário GrADS do repositório ftp.cptec.inpe.br/goes/goes19/hidroest; posta na grade do projeto e recortada pela área";

pub const LICENCA: &str = "dados públicos do INPE, com a citação da fonte (licença não declarada no repositório)";

/// Um horário do Hidroestimador, em UTC, de 10 em 10 minutos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Horario {
    pub data: Data,
    pub hora: u32,
    pub minuto: u32,
}

impl Horario {
    /// Os minutos desde 1970-01-01 00:00 UTC.
    pub fn minutos(self) -> i64 {
        self.data.dias() * 1440 + i64::from(self.hora) * 60 + i64::from(self.minuto)
    }

    /// O horário de `m` minutos desde 1970, arredondado para baixo aos 10 minutos.
    pub fn de_minutos(m: i64) -> Horario {
        let m = m - m.rem_euclid(10);
        let data = Data::de_milissegundos(m.div_euclid(1440) * 86_400_000);
        let r = m.rem_euclid(1440);
        Horario { data, hora: (r / 60) as u32, minuto: (r % 60) as u32 }
    }

    /// "AAAAMMDDhhmm", como no nome do arquivo.
    pub fn carimbo(self) -> String {
        format!("{:04}{:02}{:02}{:02}{:02}", self.data.ano, self.data.mes, self.data.dia, self.hora, self.minuto)
    }

    /// O horário de um carimbo "AAAAMMDDhhmm".
    pub fn ler_carimbo(c: &str) -> Option<Horario> {
        if c.len() != 12 || !c.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let p = |a: usize, b: usize| c[a..b].parse::<u32>().ok();
        let data = Data { ano: i64::from(p(0, 4)?), mes: p(4, 6)?, dia: p(6, 8)? };
        let h = Horario { data, hora: p(8, 10)?, minuto: p(10, 12)? };
        let dia_ok = (1..=12).contains(&data.mes) && data.dia >= 1 && data.dia <= crate::datas::dias_no_mes(data.ano, data.mes);
        (dia_ok && h.hora < 24 && h.minuto < 60 && h.minuto.is_multiple_of(10)).then_some(h)
    }

    /// O horário de uma data e hora de Brasília ("14/12/2026 12:40"; sem a hora, meia-noite), em
    /// UTC, arredondado para baixo aos 10 minutos.
    pub fn de_brasilia(texto: &str) -> Option<Horario> {
        let mut partes = texto.split_whitespace();
        let data = Data::ler(partes.next()?)?;
        let (h, m) = match partes.next() {
            Some(t) => {
                let (h, m) = t.split_once(':').unwrap_or((t, "0"));
                (h.trim_end_matches('h').parse::<i64>().ok()?, if m.is_empty() { 0 } else { m.parse::<i64>().ok()? })
            }
            None => (0, 0),
        };
        if partes.next().is_some() || !(0..24).contains(&h) || !(0..60).contains(&m) {
            return None;
        }
        Some(Horario::de_minutos(data.dias() * 1440 + (h + 3) * 60 + m))
    }

    /// A data e a hora de Brasília (UTC−3), "14/12/2026 12:40".
    pub fn brasilia(self) -> String {
        let b = Horario::de_minutos(self.minutos() - 180);
        format!("{:02}/{:02}/{} {:02}:{:02}", b.data.dia, b.data.mes, b.data.ano, b.hora, b.minuto)
    }

    /// O endereço do descritor (`.ctl`) do horário.
    pub fn url(self) -> String {
        format!("{BASE}{:04}/{:02}/{PRODUTO}{}.ctl", self.data.ano, self.data.mes, self.carimbo())
    }
}

/// A listagem dos descritores do dia `d` (UTC) na pasta do mês, filtrada pelo Apache.
pub fn url_lista(d: Data) -> String {
    format!("{BASE}{:04}/{:02}/?P=*{:04}{:02}{:02}*.ctl", d.ano, d.mes, d.ano, d.mes, d.dia)
}

/// Os dias (UTC) a listar, do mais novo para trás, a partir de `hoje` em Brasília: o dia seguinte
/// (depois das 21h de Brasília já é amanhã em UTC), o de hoje e o de ontem (logo depois da
/// meia-noite UTC, o dia novo ainda não tem arquivo).
pub fn dias_a_listar(hoje: Data) -> [Data; 3] {
    let ontem = Data::de_milissegundos((hoje.dias() - 1) * 86_400_000);
    [hoje.seguinte(), hoje, ontem]
}

/// O último horário com descritor numa listagem da pasta (o HTML do Apache).
pub fn ultimo_da_lista(html: &str) -> Option<Horario> {
    html.match_indices(PRODUTO)
        .filter_map(|(i, _)| {
            let resto = &html[i + PRODUTO.len()..];
            resto.get(12..16).filter(|ext| *ext == ".ctl").and_then(|_| Horario::ler_carimbo(&resto[..12]))
        })
        .max()
}

/// O nome da camada do horário `h`.
pub fn camada(h: Horario) -> String {
    format!("{PREFIXO_CAMADA}{} (horário de Brasília)", h.brasilia())
}

/// Se a camada `nome` é do Hidroestimador.
pub fn eh_do_hidroestimador(nome: &str) -> bool {
    nome.starts_with(PREFIXO_CAMADA)
}

/// O nome da camada do arquivo lido do horário `h` (fica no projeto enquanto o download do app
/// desktop termina; o comando roda de novo e a acha).
pub fn arquivo_lido(h: Horario) -> String {
    format!("BrasilData: Hidroestimador {} (arquivo)", h.carimbo())
}

/// Se o retângulo `c` (oeste, sul, leste, norte) cabe na grade do Hidroestimador.
pub fn cobre(c: [f64; 4]) -> bool {
    c[0] >= COBERTURA[0] && c[1] >= COBERTURA[1] && c[2] <= COBERTURA[2] && c[3] <= COBERTURA[3]
}

/// A reamostragem para a grade do projeto: o vizinho mais próximo. A média, numa grade mais
/// grossa que os 4 km, contaria só as células com chuva (as secas são sem dado) e aumentaria a
/// chuva.
pub fn reamostragem(_celula: f64) -> &'static str {
    "nearest"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_carimbo_vai_e_volta() {
        let h = Horario::ler_carimbo("202612141540").unwrap();
        assert_eq!(h, Horario { data: Data { ano: 2026, mes: 12, dia: 14 }, hora: 15, minuto: 40 });
        assert_eq!(h.carimbo(), "202612141540");
        assert_eq!(Horario::de_minutos(h.minutos()), h);
        assert!(Horario::ler_carimbo("202612141545").is_none(), "só de 10 em 10 minutos");
        assert!(Horario::ler_carimbo("202602301540").is_none());
        assert!(Horario::ler_carimbo("2026121415").is_none());
    }

    #[test]
    fn o_endereco_e_o_do_mes_do_horario() {
        let h = Horario::ler_carimbo("202612141540").unwrap();
        assert_eq!(h.url(), "https://ftp.cptec.inpe.br/goes/goes19/hidroest/est_prec/2026/12/S11166352_202612141540.ctl");
        assert_eq!(
            url_lista(Data { ano: 2026, mes: 12, dia: 4 }),
            "https://ftp.cptec.inpe.br/goes/goes19/hidroest/est_prec/2026/12/?P=*20261204*.ctl"
        );
    }

    #[test]
    fn brasilia_e_tres_horas_antes() {
        let h = Horario::ler_carimbo("202612150120").unwrap();
        assert_eq!(h.brasilia(), "14/12/2026 22:20");
        assert_eq!(Horario::de_brasilia("14/12/2026 22:20"), Some(h));
        assert_eq!(Horario::de_brasilia("14/12/2026 22:27"), Some(h), "arredonda para baixo");
        assert_eq!(Horario::de_brasilia("14/12/2026").unwrap().carimbo(), "202612140300");
        assert!(Horario::de_brasilia("14/12/2026 25:00").is_none());
        assert!(Horario::de_brasilia("2026-12-14 10:00").is_none());
    }

    #[test]
    fn os_dias_vao_de_amanha_a_ontem() {
        let d = dias_a_listar(Data { ano: 2027, mes: 1, dia: 1 });
        assert_eq!(d, [Data { ano: 2027, mes: 1, dia: 2 }, Data { ano: 2027, mes: 1, dia: 1 }, Data { ano: 2026, mes: 12, dia: 31 }]);
    }

    #[test]
    fn a_lista_da_o_ultimo_descritor() {
        let html = r#"<a href="S11166352_202612141530.bin">S11166352_202612141530.bin</a>
<a href="S11166352_202612141530.ctl">S11166352_202612141530.ctl</a>
<a href="S11166352_202612141550.bin">S11166352_202612141550.bin</a>
<a href="S11166352_202612141540.ctl">S11166352_202612141540.ctl</a>"#;
        assert_eq!(ultimo_da_lista(html).unwrap().carimbo(), "202612141540", "o .bin sem .ctl não conta");
        assert!(ultimo_da_lista("<html>nada</html>").is_none());
    }

    #[test]
    fn a_camada_e_reconhecida() {
        let h = Horario::ler_carimbo("202612141540").unwrap();
        assert_eq!(camada(h), "BrasilData: Chuva agora (Hidroestimador, INPE), 14/12/2026 12:40 (horário de Brasília)");
        assert!(eh_do_hidroestimador(&camada(h)));
        assert!(!eh_do_hidroestimador(&arquivo_lido(h)));
    }

    #[test]
    fn o_brasil_cabe_na_grade() {
        assert!(cobre([-74.0, -33.8, -34.8, 5.3]));
        assert!(!cobre([-90.0, -20.0, -80.0, -10.0]));
        assert!((LADO_M - 4258.1).abs() < 0.1);
    }
}
