//! A perda de cobertura arbórea do Global Forest Watch: o ano em que as árvores (mais de 5 m de
//! altura) foram derrubadas ou morreram, de 2001 a 2025, a 30 m, no mundo todo (Hansen et al.,
//! Universidade de Maryland, versão 1.13).
//!
//! - **De onde:** os GeoTIFF do Global Forest Change no Google Cloud Storage
//!   (`earthenginepartners-hansen/GFC-2025-v1.13`), um por bloco de 10° × 10° nomeado pelo canto
//!   noroeste (`20S_050W`: de 20° S a 30° S e de 50° W a 40° W). Sem login; com CORS (`*`).
//! - **Os arquivos:** 40.000 × 40.000 células de 0,00025° (cerca de 28 m), `uint8`, em faixas de
//!   uma linha, sem visões reduzidas: o RustGIS lê por partes só as linhas da área e, numa grade
//!   mais grossa, uma linha e uma coluna em cada tantas (`cellSize`). O valor é o ano da perda
//!   menos 2000 (1 a 25); 0 é sem perda.
//! - **Conferido em 06/12/2026:** a janela de Viçosa (1000 × 761 células) veio em 5 s; uma faixa de
//!   10° × 3°, uma linha em 10, em 8 s.

/// O endereço da versão.
pub const BASE: &str = "https://storage.googleapis.com/earthenginepartners-hansen/GFC-2025-v1.13/";

/// O primeiro e o último ano.
pub const PRIMEIRO: i64 = 2001;
pub const ULTIMO: i64 = 2025;

/// A célula do arquivo, em graus, e o lado de um bloco.
pub const CELULA: f64 = 0.00025;
const BLOCO: f64 = 10.0;

/// A célula do arquivo em metros, como o `cellSize` do `layer.addUrl` a conta (um grau, 111,32 km).
pub const METROS: f64 = CELULA * 111_320.0;

/// Mais valores que isto numa janela: o RustGIS lê até 64 milhões.
const MAX_VALORES: f64 = 50e6;

/// Quantos blocos um clique lê, no máximo (Minas Gerais toca 6).
pub const MAX_BLOCOS: usize = 8;

/// O começo do nome da camada.
pub const PREFIXO_CAMADA: &str = "BrasilData: Perda de cobertura arbórea ";

pub const LICENCA: &str = "CC BY 4.0";

/// A rampa do ano da perda, do mais antigo (amarelo) ao mais recente (vermelho-escuro), no formato
/// de tabela de cores do GDAL (posição de 0 a 1).
pub const RAMPA: (&str, &str) = ("BrasilData: ano da perda", "0 255 237 160\n0.35 254 178 76\n0.7 240 59 32\n1 128 0 38");

/// O período pedido: os anos de `inicio` a `fim`, dentro da série.
pub fn periodo(inicio: Option<f64>, fim: Option<f64>) -> Result<(i64, i64), String> {
    let ano = |v: Option<f64>, padrao: i64| -> Result<i64, String> {
        let Some(a) = v else { return Ok(padrao) };
        if a.fract() == 0.0 && (PRIMEIRO as f64..=ULTIMO as f64).contains(&a) {
            Ok(a as i64)
        } else {
            Err(format!("a perda do Global Forest Watch vai de {PRIMEIRO} a {ULTIMO} (veio {a})"))
        }
    };
    let (i, f) = (ano(inicio, PRIMEIRO)?, ano(fim, ULTIMO)?);
    if i > f {
        return Err(format!("o ano inicial ({i}) vem depois do final ({f})"));
    }
    Ok((i, f))
}

/// O nome da camada do período.
pub fn camada(inicio: i64, fim: i64) -> String {
    format!("{PREFIXO_CAMADA}de {inicio} a {fim} (Global Forest Watch, UMD)")
}

/// Se a camada `nome` é daqui.
pub fn eh_daqui(nome: &str) -> bool {
    nome.strip_prefix(PREFIXO_CAMADA).is_some_and(|r| r.ends_with("(Global Forest Watch, UMD)"))
}

/// Quantas marcas a barra da legenda da camada `nome` leva para que todas caiam num ano inteiro
/// (de 2 a 6).
pub fn marcas_da_barra(nome: &str) -> usize {
    let anos: Vec<i64> = nome.split(' ').filter_map(|p| p.parse().ok()).collect();
    let n = match anos.as_slice() {
        [i, f, ..] => (f - i).max(0) as usize,
        _ => return 5,
    };
    (2..=6).rev().find(|k| n % (k - 1) == 0).unwrap_or(2)
}

/// A citação, como a Universidade de Maryland pede.
pub fn citacao(inicio: i64, fim: i64) -> String {
    format!(
        "Hansen, M. C. et al. 2013. High-Resolution Global Maps of 21st-Century Forest Cover Change. Science 342: 850–53, doi:10.1126/science.1244693. Global Forest Change 2000–2025 v1.13 (Universidade de Maryland, Google, USGS e NASA), via Global Forest Watch; a perda de {inicio} a {fim}, lida dos GeoTIFF do Google Cloud Storage, posta na grade do projeto e recortada pela área"
    )
}

/// O nome de um bloco pelo canto noroeste: "20S_050W".
fn nome_do_bloco(oeste: f64, norte: f64) -> String {
    let (n, ns) = (norte.abs() as i64, if norte >= 0.0 { 'N' } else { 'S' });
    let (o, ew) = (oeste.abs() as i64, if oeste >= 0.0 { 'E' } else { 'W' });
    format!("{n:02}{ns}_{o:03}{ew}")
}

/// Um bloco que a área toca, com a parte da área que ele serve.
#[derive(Clone, Debug, PartialEq)]
pub struct Bloco {
    pub nome: String,
    pub parte: [f64; 4],
}

impl Bloco {
    /// O endereço do arquivo do ano da perda.
    pub fn url(&self) -> String {
        format!("{BASE}Hansen_GFC-2025-v1.13_lossyear_{}.tif", self.nome)
    }

    /// O nome da camada de passagem com a janela.
    pub fn nome_da_janela(&self) -> String {
        format!("{}GFW {} (janela)", crate::PREFIXO, self.nome)
    }
}

/// A lista dos arquivos do ano da perda (um endereço por linha): os blocos só de mar não existem.
pub const LISTA: &str = "https://storage.googleapis.com/earthenginepartners-hansen/GFC-2025-v1.13/lossyear.txt";

/// Os blocos de `bs` que estão na `lista`.
pub fn existentes(bs: Vec<Bloco>, lista: &str) -> Vec<Bloco> {
    bs.into_iter().filter(|b| lista.lines().any(|l| l.trim() == b.url())).collect()
}

/// Os blocos de 10° que o retângulo `c` toca, de oeste para leste e de norte para sul.
pub fn blocos(c: [f64; 4]) -> Vec<Bloco> {
    let mut v = Vec::new();
    let mut norte = (c[3] / BLOCO).ceil() * BLOCO;
    while norte > c[1] {
        let mut oeste = (c[0] / BLOCO).floor() * BLOCO;
        while oeste < c[2] {
            let parte = [c[0].max(oeste), c[1].max(norte - BLOCO), c[2].min(oeste + BLOCO), c[3].min(norte)];
            if parte[0] < parte[2] && parte[1] < parte[3] {
                v.push(Bloco { nome: nome_do_bloco(oeste, norte), parte });
            }
            oeste += BLOCO;
        }
        norte -= BLOCO;
    }
    v
}

/// De quantas em quantas linhas e colunas se lê: o bastante para a maior janela caber no limite,
/// e não mais que a grade de `celula` metros pede.
pub fn passo(bs: &[Bloco], celula: f64, lat: f64) -> u32 {
    let maior = bs.iter().map(|b| ((b.parte[2] - b.parte[0]) / CELULA) * ((b.parte[3] - b.parte[1]) / CELULA)).fold(0.0, f64::max);
    let pelo_limite = (maior / MAX_VALORES).sqrt().ceil().max(1.0);
    // A célula do arquivo de leste a oeste encolhe com a latitude; a de norte a sul, não.
    let pela_grade = (celula / (METROS * lat.to_radians().cos().max(0.5))).floor().max(1.0);
    pelo_limite.max(pela_grade) as u32
}

/// O `cellSize` do `layer.addUrl` que lê uma linha e uma coluna em `passo` (com folga: o RustGIS
/// conta quantas cabem no tamanho pedido).
pub fn celula_pedida(passo: u32) -> f64 {
    METROS * passo as f64 * 1.001
}

#[cfg(test)]
mod tests {
    use super::*;

    const VICOSA: [f64; 4] = [-43.0049, -20.839, -42.7536, -20.6547];

    #[test]
    fn os_blocos() {
        let b = blocos(VICOSA);
        assert_eq!(b, [Bloco { nome: "20S_050W".into(), parte: VICOSA }]);
        assert_eq!(b[0].url(), format!("{BASE}Hansen_GFC-2025-v1.13_lossyear_20S_050W.tif"));
        // Minas Gerais: três colunas e duas linhas.
        let mg = blocos([-51.05, -22.92, -39.85, -14.23]);
        assert_eq!(
            mg.iter().map(|b| b.nome.as_str()).collect::<Vec<_>>(),
            ["10S_060W", "10S_050W", "10S_040W", "20S_060W", "20S_050W", "20S_040W"]
        );
        let area: f64 = mg.iter().map(|b| (b.parte[2] - b.parte[0]) * (b.parte[3] - b.parte[1])).sum();
        assert!((area - 11.2 * 8.69).abs() < 1e-9);
        // No hemisfério norte e no leste.
        assert_eq!(blocos([-60.5, 1.0, -59.5, 2.0])[0].nome, "10N_070W");
        assert_eq!(nome_do_bloco(0.0, 0.0), "00N_000E");
        // Uma borda exata não cria um bloco vazio.
        assert_eq!(blocos([-50.0, -30.0, -40.0, -20.0]).len(), 1);
    }

    #[test]
    fn so_os_blocos_que_existem() {
        let mg = blocos([-51.05, -22.92, -39.85, -14.23]);
        let lista: String = mg
            .iter()
            .filter(|b| b.nome != "20S_040W")
            .map(|b| {
                b.url()
                    + "
"
            })
            .collect();
        let v = existentes(mg, &lista);
        assert_eq!(v.len(), 5);
        assert!(v.iter().all(|b| b.nome != "20S_040W"));
        assert!(existentes(blocos(VICOSA), "").is_empty());
    }

    #[test]
    fn o_passo() {
        let v = blocos(VICOSA);
        assert_eq!(passo(&v, 10.0, -20.7), 1);
        assert_eq!(passo(&v, 30.0, -20.7), 1);
        assert_eq!(passo(&v, 100.0, -20.7), 3);
        // Um bloco inteiro: o limite manda.
        let inteiro = blocos([-50.0, -30.0, -40.0, -20.0]);
        assert_eq!(passo(&inteiro, 30.0, -25.0), 6);
        assert!(celula_pedida(3) > 3.0 * METROS && celula_pedida(3) < 3.01 * METROS);
    }

    #[test]
    fn periodo_nomes_e_citacao() {
        assert_eq!(periodo(None, None), Ok((2001, 2025)));
        assert_eq!(periodo(Some(2015.0), None), Ok((2015, 2025)));
        assert!(periodo(Some(2000.0), None).is_err() && periodo(None, Some(2026.0)).is_err());
        assert!(periodo(Some(2020.0), Some(2010.0)).is_err() && periodo(Some(2010.5), None).is_err());
        let n = camada(2015, 2025);
        assert_eq!(n, "BrasilData: Perda de cobertura arbórea de 2015 a 2025 (Global Forest Watch, UMD)");
        assert!(eh_daqui(&n) && !eh_daqui("BrasilData: Perda de cobertura arbórea"));
        assert!(citacao(2001, 2025).contains("doi:10.1126/science.1244693"));
        assert_eq!(marcas_da_barra(&camada(2001, 2025)), 5);
        assert_eq!(marcas_da_barra(&camada(2016, 2025)), 4);
        assert_eq!(marcas_da_barra(&camada(2020, 2025)), 6);
        assert_eq!(marcas_da_barra(&camada(2018, 2025)), 2);
        assert_eq!(marcas_da_barra(&camada(2020, 2020)), 6);
    }
}
