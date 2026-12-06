//! A cobertura da terra anual a 10 m da Esri (Impact Observatory, Microsoft e Esri), de 2017 a
//! 2023: nove classes, feitas com o Sentinel-2 por um modelo de aprendizado profundo, licença
//! CC BY 4.0.
//!
//! - **De onde:** a coleção `io-lulc-annual-v02` do Planetary Computer da Microsoft, a mesma fonte
//!   do Living Atlas da Esri. Um COG por zona da grade MGRS (6° × 8°, como "23K") e por ano, em
//!   UTM, com visões reduzidas de 20 a 320 m; lido com o token anônimo da coleção, como no
//!   [`crate::worldcover`]. Sem login; com CORS (`*`) e leitura por partes.
//! - **Como:** de cada zona que a área toca, só a janela da parte da área (`layer.addUrl` com
//!   `bbox` em graus: o RustGIS a lê na projeção do arquivo), da visão mais grossa que não passa da
//!   grade (`radar_pc::celula_de_leitura`). Vai para a grade do projeto com a classe mais frequente,
//!   as janelas se juntam e o mosaico é recortado pela área.
//! - **Conferido em 06/12/2026:** a zona 23K de 2023 tem 64.218 × 88.853 células de 10 m, `uint8`,
//!   0 é sem dado; Viçosa veio numa janela de 2632 × 2139 células em 3 s.

use serde_json::Value;

/// A busca do STAC do Planetary Computer.
const BUSCA: &str = "https://planetarycomputer.microsoft.com/api/stac/v1/search";

/// A coleção.
const COLECAO: &str = "io-lulc-annual-v02";

/// O pedido do token anônimo que lê os arquivos da coleção.
pub const URL_DO_TOKEN: &str = "https://planetarycomputer.microsoft.com/api/sas/v1/token/io-lulc";

/// O primeiro e o último ano.
pub const PRIMEIRO: i64 = 2017;
pub const ULTIMO: i64 = 2023;

/// A célula mais grossa das visões do arquivo, em metros.
pub const MAIS_GROSSA: f64 = 320.0;

/// Quantas zonas um clique lê, no máximo (Minas Gerais toca 6).
pub const MAX_ZONAS: usize = 8;

/// As classes: o valor, o nome em português e a cor da legenda da Esri.
pub const CLASSES: [(u8, &str, &str); 9] = [
    (1, "Água", "#419bdf"),
    (2, "Árvores", "#397d49"),
    (4, "Vegetação alagada", "#7a87c6"),
    (5, "Cultivos", "#e49635"),
    (7, "Área construída", "#c4281b"),
    (8, "Solo exposto", "#a59b8f"),
    (9, "Neve e gelo", "#a8ebff"),
    (10, "Nuvens", "#616161"),
    (11, "Campo e pastagem", "#e3e2c3"),
];

/// O que cada código quer dizer, para o aviso e a nota do layout (sem a neve).
pub const CHAVE: &str = "1 água (azul), 2 árvores (verde), 4 vegetação alagada (lilás), 5 cultivos (laranja), 7 área construída (vermelho), 8 solo exposto (cinza), 10 nuvens (cinza-escuro), 11 campo e pastagem (bege)";

pub const LICENCA: &str = "CC BY 4.0";

/// O ano pedido, se há mapa dele.
pub fn conferir_ano(ano: f64) -> Result<i64, String> {
    let a = ano as i64;
    if a as f64 == ano && (PRIMEIRO..=ULTIMO).contains(&a) {
        Ok(a)
    } else {
        Err(format!("a cobertura da Esri tem os anos de {PRIMEIRO} a {ULTIMO} (veio {ano})"))
    }
}

/// O nome da camada de `ano`.
pub fn camada(ano: i64) -> String {
    format!("BrasilData: Cobertura da terra {ano} (Esri, Impact Observatory, 10 m)")
}

/// O ano de uma camada desta fonte, pelo nome.
pub fn ano_da_camada(nome: &str) -> Option<i64> {
    (PRIMEIRO..=ULTIMO).find(|&a| nome == camada(a))
}

/// A citação de `ano`, como a Esri pede.
pub fn citacao(ano: i64) -> String {
    format!(
        "Esri Land Cover {ano}: this dataset was produced by Impact Observatory for Esri, © 2024 Esri, CC BY 4.0 (Karra, K. et al. 2021, Global land use/land cover with Sentinel-2 and deep learning, IGARSS 2021, doi:10.1109/IGARSS47720.2021.9553499). Lido do Microsoft Planetary Computer (io-lulc-annual-v02), posto na grade do projeto com a classe mais frequente e recortado pela área"
    )
}

/// O estilo do raster (paleta com os nomes das classes), no formato do QGIS que o `style.importQgis`
/// lê, como no [`crate::worldcover::qml`].
pub fn qml() -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (v, nome, cor) in CLASSES {
        q.push_str(&format!(r#"<paletteEntry value="{v}" color="{cor}" alpha="255" label="{nome}"/>"#));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// A busca das zonas de `ano` que o retângulo `c` toca.
pub fn url_busca(c: [f64; 4], ano: i64) -> String {
    format!(
        "{BUSCA}?collections={COLECAO}&bbox={:.4},{:.4},{:.4},{:.4}&datetime={ano}-01-01T00:00:00Z/{ano}-12-31T23:59:59Z&limit=100&fields=id,bbox,assets.data.href",
        c[0], c[1], c[2], c[3]
    )
}

/// Uma zona que a área toca, com a parte da área que ela serve.
#[derive(Clone, Debug, PartialEq)]
pub struct Zona {
    /// A zona MGRS ("23K").
    pub nome: String,
    /// O endereço do arquivo, sem o token.
    pub href: String,
    /// A parte da área dentro da zona, em graus.
    pub parte: [f64; 4],
}

impl Zona {
    /// O nome da camada de passagem com a janela da zona.
    pub fn nome_da_janela(&self, ano: i64) -> String {
        format!("{}Esri {ano} {} (janela)", crate::PREFIXO, self.nome)
    }
}

/// As zonas de `ano` na resposta da busca `r` que a área `c` toca com alguma largura, em ordem de
/// nome. Os retângulos das zonas passam um pouco das bordas: as partes se sobrepõem, e o mosaico
/// toma a primeira.
pub fn zonas(r: &Value, ano: i64, c: [f64; 4]) -> Vec<Zona> {
    let fim = format!("-{ano}");
    let mut v: Vec<Zona> = r["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let nome = f["id"].as_str()?.strip_suffix(&fim)?;
            let href = f["assets"]["data"]["href"].as_str()?;
            let b: Vec<f64> = f["bbox"].as_array()?.iter().filter_map(Value::as_f64).collect();
            let [x0, y0, x1, y1] = <[f64; 4]>::try_from(b.as_slice()).ok()?;
            // Uma zona tem 6° de largura (um pouco mais na borda); a do antimeridiano vem com o
            // retângulo do mundo inteiro e não serve.
            if x1 - x0 > 10.0 {
                return None;
            }
            let parte = [c[0].max(x0), c[1].max(y0), c[2].min(x1), c[3].min(y1)];
            (parte[0] < parte[2] && parte[1] < parte[3]).then(|| Zona { nome: nome.into(), href: href.into(), parte })
        })
        .collect();
    v.sort_by(|a, b| a.nome.cmp(&b.nome));
    v.dedup_by(|a, b| a.nome == b.nome);
    v
}

/// A célula (m) em que se lê a parte de cada zona: a de [`crate::radar_pc::celula_de_leitura`] da
/// maior parte, se não passa da visão mais grossa.
pub fn leitura(zs: &[Zona], celula: f64) -> Option<f64> {
    let l = zs.iter().map(|z| crate::radar_pc::celula_de_leitura(z.parte, celula)).fold(10.0, f64::max);
    (l <= MAIS_GROSSA).then_some(l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const VICOSA: [f64; 4] = [-43.0049, -20.839, -42.7536, -20.6547];

    fn item(zona: &str, ano: i64, b: [f64; 4]) -> Value {
        json!({"id": format!("{zona}-{ano}"), "bbox": b,
            "assets": {"data": {"href": format!("https://ai4edataeuwest.blob.core.windows.net/io-lulc/io-annual-lulc-v02/{zona}_{ano}0101-{}0101.tif", ano + 1)}}})
    }

    #[test]
    fn as_zonas_que_a_area_toca() {
        let r = json!({"features": [
            item("23K", 2023, [-48.156, -24.029, -41.844, -15.979]),
            item("24K", 2023, [-42.15, -24.02, -35.85, -15.98]),
            item("23L", 2023, [-48.1, -16.02, -41.9, -7.98]),
            item("23K", 2022, [-48.156, -24.029, -41.844, -15.979]),
            item("01K", 2023, [-180.0, -24.03, 180.0, -15.98]),
        ]});
        let z = zonas(&r, 2023, VICOSA);
        assert_eq!(z.len(), 1);
        assert_eq!(z[0].nome, "23K");
        assert_eq!(z[0].parte, VICOSA);
        assert!(z[0].href.ends_with("23K_20230101-20240101.tif"));
        // Na divisa das zonas 23 e 24 (−42°), as duas servem, com partes que se sobrepõem.
        let c = [-42.3, -20.0, -41.7, -19.5];
        let z = zonas(&r, 2023, c);
        assert_eq!(z.iter().map(|z| z.nome.as_str()).collect::<Vec<_>>(), ["23K", "24K"]);
        assert_eq!(z[0].parte, [-42.3, -20.0, -41.844, -19.5]);
        assert_eq!(z[1].parte, [-42.15, -20.0, -41.7, -19.5]);
        assert!(zonas(&json!({}), 2023, VICOSA).is_empty());
    }

    #[test]
    fn a_leitura_segue_a_grade_e_o_limite() {
        let z = |parte| Zona { nome: String::new(), href: String::new(), parte };
        assert_eq!(leitura(&[z(VICOSA)], 10.0), Some(10.0));
        assert_eq!(leitura(&[z(VICOSA)], 30.0), Some(20.0));
        // Uma zona inteira a 10 m não cabe: vem de uma visão mais grossa.
        let inteira = z([-48.0, -24.0, -42.0, -16.0]);
        assert_eq!(leitura(std::slice::from_ref(&inteira), 10.0), Some(160.0));
        assert_eq!(leitura(&[inteira, z(VICOSA)], 10.0), Some(160.0));
        assert_eq!(leitura(&[z([-60.0, -30.0, -30.0, 5.0])], 10.0), None);
    }

    #[test]
    fn anos_camadas_e_textos() {
        for a in PRIMEIRO..=ULTIMO {
            assert_eq!(ano_da_camada(&camada(a)), Some(a));
            assert_eq!(conferir_ano(a as f64), Ok(a));
            assert!(citacao(a).starts_with(&format!("Esri Land Cover {a}: ")));
        }
        assert!(conferir_ano(2016.0).is_err() && conferir_ano(2024.0).is_err() && conferir_ano(2020.5).is_err());
        assert_eq!(ano_da_camada(&crate::worldcover::camada(2021)), None);
        assert_eq!(crate::worldcover::ano_da_camada(&camada(2021)), None);
        assert_eq!(qml().matches("<paletteEntry").count(), CLASSES.len());
        let u = url_busca(VICOSA, 2023);
        assert!(u.contains("collections=io-lulc-annual-v02") && u.contains("datetime=2023-01-01T00:00:00Z/2023-12-31T23:59:59Z"));
    }
}
