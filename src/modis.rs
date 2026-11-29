//! Produtos do MODIS (Terra e Aqua, NASA) do Planetary Computer da Microsoft, a 500 m: a área
//! queimada de cada mês (MCD64A1; no plugin, desde 2001) e a evapotranspiração do ano (MOD16A3GF,
//! desde 2001).
//!
//! - **De onde:** as coleções `modis-64A1-061` e `modis-16A3GF-061` do STAC do Planetary Computer, um
//!   COG por tile da grade senoidal do MODIS (Minas Gerais pede h13 e h14, em v10 e v11) e por data,
//!   2400 × 2400 células de 463 m, três visões reduzidas, sem preditor; os arquivos ficam no
//!   contêiner `modis-061-cogs`, lido com o token anônimo dele (o da coleção não serve: 403).
//!   Sem login; com CORS (`*`). O `layer.addUrl` lê a janela pelo retângulo em graus, na projeção
//!   do arquivo (conferido em 28/11/2026).
//! - **Os valores:** na área queimada, o dia do ano da queima (1 a 366), 0 sem queima e −1 e −2 sem
//!   dado ou água: o plugin junta os meses do período e dá o mês da última queima. Na
//!   evapotranspiração, `uint16` × 0,1 kg/m² por ano (mm por ano); de 65.529 a 65.535 são marcas
//!   (cidade, água, sem dado).
//! - **Licença:** dados da NASA, livres (EOSDIS), com a citação.

use crate::PREFIXO;
use serde_json::Value;

const BUSCA: &str = "https://planetarycomputer.microsoft.com/api/stac/v1/search";
pub const URL_DO_TOKEN: &str = "https://planetarycomputer.microsoft.com/api/sas/v1/token/modiseuwest/modis-061-cogs";

/// O lado da célula, em metros, e quantas visões reduzidas os arquivos têm.
pub const CELULA_M: f64 = 463.312_716_527_916_9;
pub const PIRAMIDES: i32 = 3;

/// Quantos arquivos (tiles × datas) um clique lê, no máximo.
pub const MAX_ARQUIVOS: usize = 48;

pub const LICENCA: &str = "dados da NASA (EOSDIS): uso livre, com a citação";

/// O ano padrão: o último completo nos dois produtos.
pub const ANO_PADRAO: i64 = 2025;

/// O produto do MODIS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Produto {
    AreaQueimada,
    Evapotranspiracao,
}

impl Produto {
    fn colecao(self) -> &'static str {
        match self {
            Produto::AreaQueimada => "modis-64A1-061",
            Produto::Evapotranspiracao => "modis-16A3GF-061",
        }
    }

    fn asset(self) -> &'static str {
        match self {
            Produto::AreaQueimada => "Burn_Date",
            Produto::Evapotranspiracao => "ET_500m",
        }
    }

    /// O começo do id dos itens (a ET do Aqua, MYD, fica de fora: a do Terra vem desde 2001).
    fn prefixo(self) -> &'static str {
        match self {
            Produto::AreaQueimada => "MCD64A1.",
            Produto::Evapotranspiracao => "MOD16A3GF.",
        }
    }

    /// O primeiro ano completo.
    pub fn primeiro_ano(self) -> i64 {
        2001
    }

    /// As faixas do `remap` que levam a 0 as marcas, antes da conta que apaga o 0.
    pub fn marcas(self) -> Value {
        match self {
            Produto::AreaQueimada => serde_json::json!([[-32768, 1, 0]]),
            Produto::Evapotranspiracao => serde_json::json!([[65501, 65536, 0]]),
        }
    }

    /// A conta que apaga o 0 e passa o valor à unidade.
    pub fn expressao(self) -> &'static str {
        match self {
            Produto::AreaQueimada => "b1 / (b1 / b1)",
            Produto::Evapotranspiracao => "b1 * 0.1 / (b1 / b1)",
        }
    }

    /// A estatística que junta as datas do período.
    pub fn estatistica(self) -> &'static str {
        match self {
            Produto::AreaQueimada => "max",
            Produto::Evapotranspiracao => "mean",
        }
    }

    /// A reamostragem para a grade (a área queimada, como classe).
    pub fn classes(self) -> bool {
        self == Produto::AreaQueimada
    }
}

/// Um arquivo da busca: o endereço sem o token, o tile ("h13v11") e a data ("2024-09").
#[derive(Clone, Debug, PartialEq)]
pub struct Arquivo {
    pub href: String,
    pub tile: String,
    pub data: String,
}

/// A busca dos arquivos do produto `p` que o retângulo `c` toca, de `inicio` a `fim` (aaaa-mm-dd).
pub fn url_busca(p: Produto, c: [f64; 4], inicio: &str, fim: &str) -> String {
    format!(
        "{BUSCA}?collections={}&bbox={:.4},{:.4},{:.4},{:.4}&datetime={inicio}T00:00:00Z/{fim}T23:59:59Z&limit=200",
        p.colecao(),
        c[0],
        c[1],
        c[2],
        c[3]
    )
}

/// Os arquivos do produto `p` na resposta `r`, em ordem de data e de tile, sem repetir.
pub fn arquivos(r: &Value, p: Produto) -> Vec<Arquivo> {
    let mut v: Vec<Arquivo> = r["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let id = f["id"].as_str()?;
            if !id.starts_with(p.prefixo()) {
                return None;
            }
            // "MCD64A1.A2024245.h13v11.061.2024317164324": o tile é a terceira parte.
            let tile = id.split('.').nth(2)?.to_string();
            let quando = f["properties"]["start_datetime"].as_str().or(f["properties"]["datetime"].as_str())?;
            let href = f["assets"][p.asset()]["href"].as_str()?.to_string();
            Some(Arquivo { href, tile, data: quando.get(..7)?.to_string() })
        })
        .collect();
    v.sort_by(|a, b| (&a.data, &a.tile).cmp(&(&b.data, &b.tile)));
    v.dedup_by(|a, b| a.data == b.data && a.tile == b.tile);
    v
}

/// Dos `arquivos`, só os do ano `ano` (e do mês `mes`): a busca do STAC também devolve o item que
/// termina às 00:00 do primeiro dia do período (o de dezembro do ano anterior).
pub fn do_periodo(arquivos: Vec<Arquivo>, ano: i64, mes: Option<u32>) -> Vec<Arquivo> {
    let prefixo = match mes {
        Some(m) => format!("{ano}-{m:02}"),
        None => format!("{ano}-"),
    };
    arquivos.into_iter().filter(|a| a.data.starts_with(&prefixo)).collect()
}

/// O período pedido: o ano inteiro, ou só o mês `mes`.
pub fn periodo(ano: i64, mes: Option<u32>) -> (String, String) {
    match mes {
        Some(m) => {
            let fim = match m {
                2 if bissexto(ano) => 29,
                2 => 28,
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            (format!("{ano}-{m:02}-01"), format!("{ano}-{m:02}-{fim}"))
        }
        None => (format!("{ano}-01-01"), format!("{ano}-12-31")),
    }
}

fn bissexto(a: i64) -> bool {
    (a % 4 == 0 && a % 100 != 0) || a % 400 == 0
}

/// As faixas do `remap` que passam o dia do ano (1 a 366) ao mês, no ano `ano`.
pub fn dias_para_meses(ano: i64) -> Value {
    let dias = [31, if bissexto(ano) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut inicio = 1;
    let mut faixas = Vec::new();
    for (i, d) in dias.iter().enumerate() {
        faixas.push(serde_json::json!([inicio, inicio + d, i + 1]));
        inicio += d;
    }
    Value::Array(faixas)
}

/// Os meses do ano `ano` que faltam em algum dos tiles dos `arquivos` ("nov/2024").
pub fn meses_que_faltam(arquivos: &[Arquivo], ano: i64) -> Vec<String> {
    let mut tiles: Vec<&str> = arquivos.iter().map(|a| a.tile.as_str()).collect();
    tiles.sort_unstable();
    tiles.dedup();
    (1..=12)
        .filter(|m| {
            let data = format!("{ano}-{m:02}");
            tiles.iter().any(|t| !arquivos.iter().any(|a| a.tile == *t && a.data == data))
        })
        .map(|m| format!("{}/{ano}", MESES[m - 1]))
        .collect()
}

/// Os nomes dos meses, para a legenda.
pub const MESES: [&str; 12] = ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"];

/// As cores dos meses da última queima: do amarelo (começo do ano) ao vermelho e ao roxo (fim).
pub fn qml_dos_meses() -> String {
    const CORES: [&str; 12] = [
        "#ffffb2", "#fed976", "#feb24c", "#fd8d3c", "#fc4e2a", "#e31a1c", "#bd0026", "#a50f15", "#800026", "#67001f", "#49006a", "#2d004b",
    ];
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (i, (m, cor)) in MESES.iter().zip(CORES).enumerate() {
        q.push_str(&format!(r#"<paletteEntry value="{}" color="{cor}" alpha="255" label="{m}"/>"#, i + 1));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// As cores da evapotranspiração (mm por ano).
pub const RAMPA_ET: (&str, &str) = (
    "BrasilData: evapotranspiração (MODIS)",
    "0 255 255 204\n300 199 233 180\n600 127 205 187\n900 65 182 196\n1200 29 145 192\n1500 34 94 168\n2000 12 44 132",
);
pub const ESCALA_ET: (f64, f64) = (0.0, 2000.0);

/// O nome da camada.
pub fn camada(p: Produto, ano: i64, mes: Option<u32>) -> String {
    match (p, mes) {
        (Produto::AreaQueimada, Some(m)) => format!("{PREFIXO}Área queimada em {m:02}/{ano} (MODIS)"),
        (Produto::AreaQueimada, None) => format!("{PREFIXO}Área queimada em {ano}: mês da última queima (MODIS)"),
        (Produto::Evapotranspiracao, _) => format!("{PREFIXO}Evapotranspiração de {ano} (MODIS, mm por ano)"),
    }
}

/// O produto, o ano e o mês da camada `nome`, se é do MODIS.
pub fn da_camada(nome: &str) -> Option<(Produto, i64, Option<u32>)> {
    let n = nome.strip_prefix(PREFIXO)?;
    if let Some(r) = n.strip_prefix("Evapotranspiração de ").and_then(|r| r.strip_suffix(" (MODIS, mm por ano)")) {
        return Some((Produto::Evapotranspiracao, r.parse().ok()?, None));
    }
    if let Some(r) = n.strip_prefix("Área queimada em ").and_then(|r| r.strip_suffix(": mês da última queima (MODIS)")) {
        return Some((Produto::AreaQueimada, r.parse().ok()?, None));
    }
    let r = n.strip_prefix("Área queimada em ")?.strip_suffix(" (MODIS)")?;
    let (m, a) = r.split_once('/')?;
    Some((Produto::AreaQueimada, a.parse().ok()?, Some(m.parse().ok()?)))
}

/// O nome da janela de um arquivo no nível `k`, lida para o retângulo `c` (o tile corta a janela, e o
/// retângulo no nome diz para que área ela serve).
pub fn janela_nome(p: Produto, a: &Arquivo, k: i32, c: [f64; 4]) -> String {
    let o_que = match p {
        Produto::AreaQueimada => "queimada",
        Produto::Evapotranspiracao => "ET",
    };
    format!("{PREFIXO}MODIS {o_que} {} {} nível {k} {:.3} {:.3} {:.3} {:.3} (janela)", a.data, a.tile, c[0], c[1], c[2], c[3])
}

pub fn citacao(p: Produto, ano: i64, mes: Option<u32>) -> String {
    let quando = mes.map_or(format!("{ano}"), |m| format!("{m:02}/{ano}"));
    match p {
        Produto::AreaQueimada => format!(
            "Giglio, L., Justice, C., Boschetti, L. e Roy, D. (2021), MODIS/Terra+Aqua Burned Area Monthly L3 Global 500m SIN Grid V061, NASA EOSDIS Land Processes DAAC, doi:10.5067/MODIS/MCD64A1.061; {quando}; lido do Microsoft Planetary Computer"
        ),
        Produto::Evapotranspiracao => format!(
            "Running, S., Mu, Q., Zhao, M. e Moreno, A. (2021), MODIS/Terra Net Evapotranspiration Gap-Filled Yearly L4 Global 500m SIN Grid V061, NASA EOSDIS Land Processes DAAC, doi:10.5067/MODIS/MOD16A3GF.061; {quando}; lido do Microsoft Planetary Computer"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(id: &str, data: &str, asset: &str) -> Value {
        json!({"id": id, "properties": {"start_datetime": data}, "assets": {asset: {"href": format!("https://x/{id}_{asset}.tif")}}})
    }

    #[test]
    fn os_arquivos_da_busca() {
        let r = json!({"features": [
            item("MCD64A1.A2024245.h14v11.061.2024317164647", "2024-09-01T00:00:00Z", "Burn_Date"),
            item("MCD64A1.A2024245.h13v11.061.2024317164324", "2024-09-01T00:00:00Z", "Burn_Date"),
            item("MCD64A1.A2024214.h13v11.061.2024317164324", "2024-08-01T00:00:00Z", "Burn_Date"),
        ]});
        let a = arquivos(&r, Produto::AreaQueimada);
        assert_eq!(
            a.iter().map(|x| (x.data.as_str(), x.tile.as_str())).collect::<Vec<_>>(),
            [("2024-08", "h13v11"), ("2024-09", "h13v11"), ("2024-09", "h14v11")]
        );
        assert!(a[0].href.ends_with("_Burn_Date.tif"));
        // A ET do Aqua fica de fora.
        let e = json!({"features": [item("MYD16A3GF.A2025001.h14v11.061.1", "2025-01-01T00:00:00Z", "ET_500m"), item("MOD16A3GF.A2025001.h14v11.061.1", "2025-01-01T00:00:00Z", "ET_500m")]});
        assert_eq!(arquivos(&e, Produto::Evapotranspiracao).len(), 1);
        assert!(
            url_busca(Produto::AreaQueimada, [-43.0, -20.8, -42.7, -20.6], "2024-01-01", "2024-12-31")
                .contains("collections=modis-64A1-061&bbox=-43.0000,-20.8000,")
        );
    }

    #[test]
    fn periodos_meses_e_nomes() {
        let filtrados = do_periodo(
            vec![
                Arquivo { href: String::new(), tile: "h13v11".into(), data: "2023-12".into() },
                Arquivo { href: String::new(), tile: "h13v11".into(), data: "2024-01".into() },
                Arquivo { href: String::new(), tile: "h13v11".into(), data: "2024-09".into() },
            ],
            2024,
            None,
        );
        assert_eq!(filtrados.iter().map(|a| a.data.as_str()).collect::<Vec<_>>(), ["2024-01", "2024-09"]);
        assert_eq!(do_periodo(filtrados, 2024, Some(9)).len(), 1);
        assert_eq!(periodo(2024, Some(2)), ("2024-02-01".into(), "2024-02-29".into()));
        assert_eq!(periodo(2023, None), ("2023-01-01".into(), "2023-12-31".into()));
        let m = dias_para_meses(2024);
        assert_eq!(m[1], json!([32, 61, 2]));
        assert_eq!(m[11], json!([336, 367, 12]));
        assert_eq!(dias_para_meses(2023)[2], json!([60, 91, 3]));
        for (p, a, mes) in
            [(Produto::AreaQueimada, 2024, Some(9)), (Produto::AreaQueimada, 2024, None), (Produto::Evapotranspiracao, 2025, None)]
        {
            assert_eq!(da_camada(&camada(p, a, mes)), Some((p, a, mes)));
        }
        assert_eq!(camada(Produto::AreaQueimada, 2024, Some(9)), "BrasilData: Área queimada em 09/2024 (MODIS)");
        let a = |t: &str, d: &str| Arquivo { href: String::new(), tile: t.into(), data: d.into() };
        let v: Vec<Arquivo> =
            (1..=12).map(|m| a("h13v11", &format!("2024-{m:02}"))).chain((1..=10).map(|m| a("h14v11", &format!("2024-{m:02}")))).collect();
        assert_eq!(meses_que_faltam(&v, 2024), ["nov/2024", "dez/2024"]);
        assert!(meses_que_faltam(&v[..12], 2024).is_empty());
        assert!(qml_dos_meses().contains(r##"value="12" color="#2d004b" alpha="255" label="dez""##));
    }
}
