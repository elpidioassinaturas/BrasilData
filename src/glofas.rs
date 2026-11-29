//! A profundidade da inundação dos rios por tempo de retorno, dos mapas globais de perigo de
//! inundação do JRC (CEMS-GloFAS, versão 2.1): a lâmina de água esperada numa cheia de 10, 20, 50,
//! 75, 100, 200 ou 500 anos, a 3″ (cerca de 90 m).
//!
//! - **O que é:** a vazão do modelo hidrológico LISFLOOD, levada à planície pelo modelo hidráulico
//!   LISFLOOD-FP, nos rios de bacia maior que uns 500 km²: os córregos não entram. Fora da mancha
//!   da cheia, sem dado.
//! - **De onde:** a cópia em COG do Source Cooperative (`nlebovits/jrc-glofas`), sem login, com CORS
//!   (`*`) e leitura por partes. São blocos de 10° (11.999 × 11.999 células de 1/1200°, `float32`,
//!   cinco visões reduzidas, sem dado = −9999; conferido em 28/11/2026), cujo nome tem um número que
//!   não sai das coordenadas ([`NUMEROS`]).
//! - **Licença:** CC BY 4.0 (JRC, Copernicus Emergency Management Service).

use crate::PREFIXO;
use crate::blocos::{self, Bloco};
use crate::cog_global::Arquivo;

/// Onde ficam os blocos.
const BASE: &str = "https://data.source.coop/nlebovits/jrc-glofas";

/// O lado do bloco, em graus.
const BLOCO: f64 = 10.0;

/// O lado da célula do arquivo inteiro, em graus, e quantas visões reduzidas ele tem.
const LADO: f64 = 1.0 / 1200.0;
const PIRAMIDES: i32 = 5;

/// Os tempos de retorno, em anos.
pub const RETORNOS: [i64; 7] = [10, 20, 50, 75, 100, 200, 500];
pub const RETORNO_PADRAO: i64 = 100;

/// O número de cada bloco da América do Sul no catálogo: o canto noroeste (lon, lat) e o número
/// (de `depth-rp100/collection.json`, o mesmo em todas as coleções; conferido em 28/11/2026). Onde não
/// há bloco (o mar), o mapa não tem rio.
const NUMEROS: [(i32, i32, u32); 23] = [
    (-80, 10, 58),
    (-80, 0, 59),
    (-80, -10, 60),
    (-80, -20, 61),
    (-80, -30, 62),
    (-80, -40, 63),
    (-70, 10, 71),
    (-70, 0, 72),
    (-70, -10, 73),
    (-70, -20, 74),
    (-70, -30, 75),
    (-70, -40, 76),
    (-60, 10, 82),
    (-60, 0, 83),
    (-60, -10, 84),
    (-60, -20, 85),
    (-60, -30, 86),
    (-50, 10, 90),
    (-50, 0, 91),
    (-50, -10, 92),
    (-50, -20, 93),
    (-40, 0, 96),
    (-40, -10, 97),
];

/// Quantos blocos um clique lê, no máximo.
pub const MAX_BLOCOS: usize = 12;

/// Os valores que ficam (a profundidade, em metros).
pub const FAIXA: (f64, f64) = (0.0, 100.0);

/// As cores: do azul-claro (lâmina rasa) ao azul-escuro e ao roxo (mais de 5 m).
pub const RAMPA: (&str, &str) = (
    "BrasilData: profundidade da inundação",
    "0 222 235 247\n0.5 158 202 225\n1 107 174 214\n2 49 130 189\n3 8 81 156\n5 8 48 107\n10 63 0 125",
);
pub const ESCALA: (f64, f64) = (0.0, 10.0);

pub const LICENCA: &str = "CC BY 4.0";

/// O tempo de retorno pedido, conferido.
pub fn conferir_retorno(v: Option<f64>) -> Result<i64, String> {
    let Some(a) = v else { return Ok(RETORNO_PADRAO) };
    let r = a as i64;
    if a.fract() != 0.0 || !RETORNOS.contains(&r) {
        return Err("o tempo de retorno da inundação é de 10, 20, 50, 75, 100, 200 ou 500 anos".into());
    }
    Ok(r)
}

/// O nome do canto no catálogo ("S20_W50").
fn rotulo(lon: i32, lat: i32) -> String {
    let ns = if lat < 0 { 'S' } else { 'N' };
    let ew = if lon < 0 { 'W' } else { 'E' };
    format!("{ns}{}_{ew}{}", lat.abs(), lon.abs())
}

/// O endereço da profundidade do bloco de canto noroeste (`lon`, `lat`) e número `id`, no tempo de
/// retorno `rp`.
fn url(lon: i32, lat: i32, id: u32, rp: i64) -> String {
    let nome = format!("ID{id}_{}", rotulo(lon, lat));
    format!("{BASE}/depth-rp{rp}/{nome}/{nome}_RP{rp}_depth.tif")
}

/// Quantos blocos de 10° o retângulo `c` toca.
pub fn quantos_blocos(c: [f64; 4]) -> usize {
    blocos::cantos(c, BLOCO).len()
}

/// Os blocos que existem e que a área `c` toca, no tempo de retorno `rp`.
pub fn blocos(c: [f64; 4], rp: i64) -> Vec<Bloco> {
    blocos::cantos(c, BLOCO)
        .into_iter()
        .filter_map(|(lon, lat, b)| {
            let (_, _, id) = NUMEROS.iter().find(|(x, y, _)| (*x, *y) == (lon, lat))?;
            Some(Bloco { chave: rotulo(lon, lat), href: url(lon, lat, *id, rp), parte: blocos::parte(c, b)? })
        })
        .collect()
}

/// As contas da pirâmide de um bloco.
pub fn arquivo() -> Arquivo {
    Arquivo { url: String::new(), graus: LADO, piramides: PIRAMIDES }
}

/// O nome da camada.
pub fn camada(rp: i64) -> String {
    format!("{PREFIXO}Inundação de {rp} anos: profundidade (GloFAS, JRC)")
}

/// O tempo de retorno da camada `nome`, se é da inundação.
pub fn da_camada(nome: &str) -> Option<i64> {
    let n = nome.strip_prefix(PREFIXO)?.strip_prefix("Inundação de ")?.strip_suffix(" anos: profundidade (GloFAS, JRC)")?;
    n.parse().ok().filter(|r| RETORNOS.contains(r))
}

/// O nome da janela do bloco `b` no nível `k`.
pub fn janela_nome(rp: i64, b: &Bloco, k: i32) -> String {
    format!("{PREFIXO}GloFAS {rp} anos {} nível {k} (janela)", b.chave)
}

pub fn citacao(rp: i64) -> String {
    format!(
        "European Commission, Joint Research Centre (JRC), Global river flood hazard maps, versão 2.1, Copernicus Emergency Management Service (CEMS-GloFAS); profundidade para o tempo de retorno de {rp} anos; lido da cópia em COG do Source Cooperative (nlebovits/jrc-glofas)"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const VICOSA: [f64; 4] = [-43.0049, -20.839, -42.7536, -20.6547];

    #[test]
    fn os_blocos_e_os_enderecos() {
        let b = blocos(VICOSA, 100);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].href, "https://data.source.coop/nlebovits/jrc-glofas/depth-rp100/ID93_S20_W50/ID93_S20_W50_RP100_depth.tif");
        assert_eq!(b[0].parte, VICOSA);
        // Governador Valadares, no bloco de cima.
        let gv = blocos([-42.1, -19.0, -41.8, -18.7], 10);
        assert!(gv[0].href.ends_with("/depth-rp10/ID92_S10_W50/ID92_S10_W50_RP10_depth.tif"), "{}", gv[0].href);
        // O mar a leste do Espírito Santo não tem bloco.
        assert!(blocos([-35.0, -25.0, -34.0, -24.0], 100).is_empty());
        assert_eq!(rotulo(-40, 0), "N0_W40");
    }

    #[test]
    fn retornos_e_nomes() {
        assert_eq!(conferir_retorno(None), Ok(100));
        assert_eq!(conferir_retorno(Some(500.0)), Ok(500));
        assert!(conferir_retorno(Some(25.0)).is_err() && conferir_retorno(Some(10.5)).is_err());
        assert_eq!(camada(100), "BrasilData: Inundação de 100 anos: profundidade (GloFAS, JRC)");
        for r in RETORNOS {
            assert_eq!(da_camada(&camada(r)), Some(r));
        }
        assert_eq!(da_camada("BrasilData: Inundação de 25 anos: profundidade (GloFAS, JRC)"), None);
    }
}
