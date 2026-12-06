//! A previsão do tempo do GFS, o modelo global da NOAA (Global Forecast System, 0,25°: cerca de
//! 28 km), lida dos arquivos GRIB2 da rodada no balde aberto da NOAA na AWS.
//!
//! - **De onde:** `noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.AAAAMMDD/00/atmos/gfs.t00z.pgrb2.0p25.fHHH`, um
//!   GRIB2 do globo por prazo (cerca de 500 MB), de hora em hora até 120 h e de 3 em 3 até 384 h (16
//!   dias), com o inventário dele (`.idx`, texto: o byte em que começa cada registro). O RustGIS
//!   baixa só o registro pedido (`layer.addUrl` com `bytes`); com o empacotamento complexo (modelo
//!   5.3), o registro vem inteiro (cerca de 0,7 a 0,9 MB) e é cortado na caixa (`bbox`).
//! - **Os registros:** a chuva é o `APCP` acumulado desde o início da rodada ("0-3 day acc"), em
//!   kg/m², que é mm: os dias pedidos são um registro só, o do último prazo. A temperatura é o
//!   `TMP` a 2 m no instante do prazo, em kelvin: a média de 6 em 6 horas, como no BAM.
//! - **Conferido em 06/12/2026:** a rodada das 00 UTC chega por volta das 05 UTC; o registro da
//!   chuva de 3 dias em Minas Gerais deu de 0 a 137 mm, e o da temperatura, de 288,7 a 303,1 K.

use crate::datas::Data;

/// O balde da NOAA.
pub const BASE: &str = "https://noaa-gfs-bdp-pds.s3.amazonaws.com/";

/// O começo do nome das camadas.
pub const PREFIXO_CAMADA: &str = "BrasilData: Previsão do GFS (NOAA): ";

/// O começo do nome das camadas de passagem.
pub const PASSAGEM: &str = "BrasilData: GFS, registro ";

/// O mais de dias (a rodada vai a 384 h) e o padrão.
pub const MAX_DIAS: u32 = 16;
pub const DIAS_PADRAO: u32 = 3;

/// A célula da grade, em graus, e o canto noroeste dela já em −180 a 180 (os centros ficam em
/// 0°, 0,25°…; as bordas, meia célula antes).
pub const CELULA: f64 = 0.25;
pub const ORIGEM: [f64; 2] = [-180.125, 90.125];

/// A margem (graus) do recorte em volta da área: duas células.
pub const MARGEM: f64 = 0.5;

pub const CITACAO: &str = "NOAA/NCEP, Global Forecast System (GFS), grade de 0,25° (cerca de 28 km), rodada das 00 UTC, pelo NOAA Open Data Dissemination (NODD) na AWS (noaa-gfs-bdp-pds)";

pub const LICENCA: &str = "domínio público (dados do governo dos EUA, NOAA), com a citação da fonte";

/// O que a previsão traz (as mesmas do BAM).
pub use crate::bam::Variavel;

/// A pasta da rodada das 00 UTC do dia `d`.
pub fn pasta(d: Data) -> String {
    format!("{BASE}gfs.{}{:02}{:02}/00/atmos/", d.ano, d.mes, d.dia)
}

/// O nome do arquivo do prazo `horas`.
pub fn arquivo(horas: u32) -> String {
    format!("gfs.t00z.pgrb2.0p25.f{horas:03}")
}

/// A listagem do balde que diz se o inventário do prazo `horas` da rodada `d` já chegou.
pub fn lista(d: Data, horas: u32) -> String {
    format!("{BASE}?list-type=2&prefix=gfs.{}{:02}{:02}/00/atmos/{}.idx", d.ano, d.mes, d.dia, arquivo(horas))
}

/// Se a listagem achou o arquivo.
pub fn chegou(lista: &str) -> bool {
    lista.contains("<Key>")
}

/// Os prazos de `dias` dias: na chuva, só o último (o acumulado); na temperatura, de 6 em 6 horas.
pub fn prazos(v: Variavel, dias: u32) -> Vec<u32> {
    match v {
        Variavel::Chuva => vec![24 * dias],
        Variavel::Temperatura => (1..=dias * 4).map(|k| k * 6).collect(),
    }
}

/// O primeiro e o último byte do registro no inventário (`n:byte:d=…:nome:nível:…`): na chuva, o
/// último `APCP` acumulado desde o início ("0-…"); na temperatura, o `TMP` a 2 m.
pub fn trecho(idx: &str, v: Variavel) -> Option<[u64; 2]> {
    let linhas: Vec<&str> = idx.lines().collect();
    let achou = |l: &str| match v {
        Variavel::Chuva => l.contains(":APCP:surface:0-"),
        Variavel::Temperatura => l.contains(":TMP:2 m above ground:"),
    };
    let i = linhas.iter().rposition(|l| achou(l))?;
    let inicio: u64 = linhas[i].split(':').nth(1)?.parse().ok()?;
    let fim: u64 = linhas.get(i + 1)?.split(':').nth(1)?.parse().ok()?;
    (fim > inicio).then_some([inicio, fim - 1])
}

/// O nome da camada.
pub fn camada(v: Variavel, dias: u32, d: Data) -> String {
    let (de, ate) = crate::bam::periodo(d, dias);
    let o_que = match v {
        Variavel::Chuva => "chuva",
        Variavel::Temperatura => "temperatura média",
    };
    format!("{PREFIXO_CAMADA}{o_que} em {dias} dia{}, {de} a {ate}", if dias == 1 { "" } else { "s" })
}

/// Se a camada `nome` é daqui (e, se é, se é de chuva).
pub fn da_camada(nome: &str) -> Option<Variavel> {
    let n = nome.strip_prefix(PREFIXO_CAMADA)?;
    if n.starts_with("chuva em ") {
        Some(Variavel::Chuva)
    } else if n.starts_with("temperatura média em ") {
        Some(Variavel::Temperatura)
    } else {
        None
    }
}

/// O nome do registro baixado e o do recorte dele.
pub fn registro(v: Variavel, d: Data, horas: u32) -> (String, String) {
    let base = format!("{PASSAGEM}{} {}{:02}{:02} f{horas:03}", v.codigo(), d.ano, d.mes, d.dia);
    (base.clone(), format!("{base} (recorte)"))
}

/// O recorte de cada registro: o retângulo da área com a margem.
pub fn recorte(c: [f64; 4]) -> [f64; 4] {
    [(c[0] - MARGEM).max(-180.0), (c[1] - MARGEM).max(-90.0), (c[2] + MARGEM).min(180.0), (c[3] + MARGEM).min(90.0)]
}

#[cfg(test)]
mod testes {
    use super::*;

    const R: Data = Data { ano: 2026, mes: 12, dia: 6 };

    #[test]
    fn os_arquivos_e_os_prazos() {
        assert_eq!(pasta(R), format!("{BASE}gfs.20261206/00/atmos/"));
        assert_eq!(arquivo(72), "gfs.t00z.pgrb2.0p25.f072");
        assert_eq!(arquivo(384), "gfs.t00z.pgrb2.0p25.f384");
        assert!(lista(R, 72).ends_with("prefix=gfs.20261206/00/atmos/gfs.t00z.pgrb2.0p25.f072.idx"));
        assert_eq!(prazos(Variavel::Chuva, 3), [72]);
        assert_eq!(prazos(Variavel::Temperatura, 1), [6, 12, 18, 24]);
        assert_eq!(prazos(Variavel::Temperatura, 16).len(), 64);
        assert!(chegou("<ListBucketResult><KeyCount>1</KeyCount><Contents><Key>gfs.x</Key>"));
        assert!(!chegou("<ListBucketResult><KeyCount>0</KeyCount></ListBucketResult>"));
    }

    #[test]
    fn os_registros_no_inventario() {
        let idx = "580:401000000:d=2026120600:TMP:2 mb:72 hour fcst:\n\
                   581:401931270:d=2026120600:TMP:2 m above ground:72 hour fcst:\n\
                   582:402795333:d=2026120600:SPFH:2 m above ground:72 hour fcst:\n\
                   596:413274160:d=2026120600:APCP:surface:66-72 hour acc fcst:\n\
                   597:413635293:d=2026120600:APCP:surface:0-3 day acc fcst:\n\
                   598:414296203:d=2026120600:CSNOW:surface:72 hour fcst:\n";
        assert_eq!(trecho(idx, Variavel::Chuva), Some([413_635_293, 414_296_202]));
        assert_eq!(trecho(idx, Variavel::Temperatura), Some([401_931_270, 402_795_332]));
        // No prazo de 6 h, os dois APCP são "0-6 hour acc": vale o último.
        let idx6 =
            "596:10:d=2026120600:APCP:surface:0-6 hour acc fcst:\n597:20:d=2026120600:APCP:surface:0-6 hour acc fcst:\n598:30:d=x:CSNOW:\n";
        assert_eq!(trecho(idx6, Variavel::Chuva), Some([20, 29]));
    }

    #[test]
    fn os_nomes() {
        let n = camada(Variavel::Chuva, 3, R);
        assert_eq!(n, "BrasilData: Previsão do GFS (NOAA): chuva em 3 dias, 05/12 21h a 08/12/2026 21h");
        assert_eq!(da_camada(&n), Some(Variavel::Chuva));
        assert_eq!(da_camada(&camada(Variavel::Temperatura, 1, R)), Some(Variavel::Temperatura));
        assert_eq!(registro(Variavel::Chuva, R, 72).0, "BrasilData: GFS, registro chuva 20261206 f072");
    }
}
