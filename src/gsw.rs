//! A água superficial de 1984 a 2024 do JRC (Global Surface Water, Pekel e outros, Nature 540, 418–422,
//! 2016; versão 1.5): onde houve água em 41 anos de imagens do Landsat, a 30 m.
//!
//! - **De onde:** o servidor de download do JRC (CloudFerro), sem login nem token, mas sem CORS: só no
//!   desktop. Os arquivos são blocos de 10° × 10° em WGS 84 (o canto noroeste no nome, `50W_20S`),
//!   40.000 × 40.000 células de 0,00025°, `uint8`, em GeoTIFF de ladrilhos com ao menos seis visões
//!   reduzidas (conferido em 01/01/2027 nos 25 blocos de 80°O a 30°O e de 10°N a 40°S, nas cinco
//!   camadas). A listagem da pasta diz quais blocos existem. Nas visões reduzidas, a ocorrência é a
//!   média (com os zeros); as outras camadas, um valor que existe nas células.
//! - **Reserva:** a versão 1.3, de 1984 a 2020, na coleção `jrc-gsw` do Planetary Computer da
//!   Microsoft, em COG no Azure, lido com o token anônimo, como no [`crate::radar_pc`], e com CORS
//!   (`*`): é a que serve ao app web. Os códigos são os mesmos; o período não, e por isso o nome da
//!   camada, a citação e a nota dizem o de cada versão, e os blocos das duas não se misturam.
//! - **As camadas:** a ocorrência (% dos meses com água, entre os meses com imagem), a recorrência
//!   (% dos anos em que a água voltou), a sazonalidade (meses com água no último ano), a mudança
//!   da ocorrência de 1984–1999 para 2000 em diante (−100 a 100 pontos) e as transições entre os dois
//!   períodos (dez classes). O 0 é "nunca teve água" e o 255, sem dado; na mudança, o 100 é "sem
//!   mudança" e 253 a 255 são as marcas. O remap leva as marcas a 0 e a conta `b1 / (b1 / b1)` as
//!   apaga antes da grade ([`Camada::marcas`]).
//! - **Licença:** do programa Copernicus, livre e sem restrição de uso, com a citação.

use crate::PREFIXO;
use crate::blocos::{self, Bloco};
use crate::cog_global::Arquivo;
use serde_json::Value;

/// A pasta da versão 1.5 no servidor do JRC: a raiz, que lista, e o caminho dos arquivos nela.
const NO_JRC: &str = "https://s3.waw4-1.cloudferro.com/swift/v1/global-surface-water/";
const PASTA: &str = "download2024/Aggregated/VER1-5/";
const FIM_DO_NOME: &str = "_v1_5_2024.tif";

/// A busca do STAC e o pedido do token anônimo, da reserva.
const BUSCA: &str = "https://planetarycomputer.microsoft.com/api/stac/v1/search";
const COLECAO: &str = "jrc-gsw";
pub const URL_DO_TOKEN: &str = "https://planetarycomputer.microsoft.com/api/sas/v1/token/jrc-gsw";

/// O lado do bloco, em graus.
const BLOCO: f64 = 10.0;

/// O lado da célula do arquivo inteiro, em graus.
const LADO: f64 = 0.00025;

/// Quantos blocos um clique lê, no máximo: Minas Gerais toca seis.
pub const MAX_BLOCOS: usize = 12;

pub const LICENCA: &str = "programa Copernicus: uso livre e sem restrição, com a citação";

/// A versão do dado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Versao {
    /// A 1.5, até 2024, do servidor do JRC.
    Atual,
    /// A 1.3, até 2020, do Planetary Computer.
    Reserva,
}

impl Versao {
    pub const TODAS: [Versao; 2] = [Versao::Atual, Versao::Reserva];

    pub fn numero(self) -> &'static str {
        match self {
            Versao::Atual => "1.5",
            Versao::Reserva => "1.3",
        }
    }

    /// O último ano.
    pub fn ate(self) -> i64 {
        match self {
            Versao::Atual => 2024,
            Versao::Reserva => 2020,
        }
    }

    /// O servidor, nas mensagens.
    pub fn servidor(self) -> &'static str {
        match self {
            Versao::Atual => "o servidor do JRC",
            Versao::Reserva => "o Planetary Computer",
        }
    }

    /// As contas da pirâmide de um bloco. Na 1.5, a ocorrência tem seis visões reduzidas.
    pub fn arquivo(self) -> Arquivo {
        let piramides = match self {
            Versao::Atual => 6,
            Versao::Reserva => 7,
        };
        Arquivo { url: String::new(), graus: LADO, piramides }
    }
}

/// Uma camada da água superficial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camada {
    Ocorrencia,
    Recorrencia,
    Sazonalidade,
    Mudanca,
    Transicoes,
}

impl Camada {
    pub const TODAS: [Camada; 5] = [Camada::Ocorrencia, Camada::Recorrencia, Camada::Sazonalidade, Camada::Mudanca, Camada::Transicoes];

    /// A camada do parâmetro `camada` (padrão: a ocorrência).
    pub fn ler(v: Option<&str>) -> Result<Camada, String> {
        match v.map(str::trim).unwrap_or("ocorrencia") {
            "" | "ocorrencia" => Ok(Camada::Ocorrencia),
            "recorrencia" => Ok(Camada::Recorrencia),
            "sazonalidade" => Ok(Camada::Sazonalidade),
            "mudanca" => Ok(Camada::Mudanca),
            "transicoes" => Ok(Camada::Transicoes),
            o => Err(format!("a camada da água superficial é ocorrencia, recorrencia, sazonalidade, mudanca ou transicoes, não '{o}'")),
        }
    }

    /// O valor do parâmetro.
    pub fn valor(self) -> &'static str {
        match self {
            Camada::Ocorrencia => "ocorrencia",
            Camada::Recorrencia => "recorrencia",
            Camada::Sazonalidade => "sazonalidade",
            Camada::Mudanca => "mudanca",
            Camada::Transicoes => "transicoes",
        }
    }

    /// O nome do arquivo (e do asset do STAC).
    fn asset(self) -> &'static str {
        match self {
            Camada::Ocorrencia => "occurrence",
            Camada::Recorrencia => "recurrence",
            Camada::Sazonalidade => "seasonality",
            Camada::Mudanca => "change",
            Camada::Transicoes => "transitions",
        }
    }

    /// O que a camada é, no nome dela.
    pub fn titulo(self, v: Versao) -> String {
        let ate = v.ate();
        match self {
            Camada::Ocorrencia => format!("ocorrência da água 1984–{ate}"),
            Camada::Recorrencia => format!("recorrência da água 1984–{ate}"),
            Camada::Sazonalidade => format!("meses com água em {ate}"),
            Camada::Mudanca => format!("mudança da ocorrência da água, 1984–1999 a 2000–{ate}"),
            Camada::Transicoes => format!("transições da água, 1984 a {ate}"),
        }
    }

    /// A unidade, nas mensagens.
    pub fn unidade(self) -> &'static str {
        match self {
            Camada::Ocorrencia | Camada::Recorrencia => "%",
            Camada::Sazonalidade => "meses",
            Camada::Mudanca => "pontos percentuais",
            Camada::Transicoes => "",
        }
    }

    /// Se a camada é de classes (lida pela célula mais próxima ou pela classe mais frequente).
    pub fn classes(self) -> bool {
        self == Camada::Transicoes
    }

    /// As faixas do `remap` que levam a 0 as marcas e o sem dado (o 255 e o que passa da escala). Na
    /// mudança o 0 (−100: a água sumiu toda) é dado e vira 1 (−99), para não sumir com elas.
    pub fn marcas(self) -> serde_json::Value {
        match self {
            Camada::Ocorrencia | Camada::Recorrencia => serde_json::json!([[101, 256, 0]]),
            Camada::Sazonalidade => serde_json::json!([[13, 256, 0]]),
            Camada::Mudanca => serde_json::json!([[0, 1, 1], [201, 256, 0]]),
            Camada::Transicoes => serde_json::json!([[11, 256, 0]]),
        }
    }

    /// A conta que passa o valor à unidade e apaga o 0 (o "nunca teve água" e as marcas): o 0 / 0
    /// dá sem dado.
    pub fn expressao(self) -> &'static str {
        match self {
            Camada::Mudanca => "(b1 - 100) / (b1 / b1)",
            _ => "b1 / (b1 / b1)",
        }
    }

    /// Os valores que ficam na grade, na unidade.
    pub fn faixa(self) -> (f64, f64) {
        match self {
            Camada::Ocorrencia | Camada::Recorrencia => (1.0, 100.0),
            Camada::Sazonalidade => (1.0, 12.0),
            Camada::Mudanca => (-100.0, 100.0),
            Camada::Transicoes => (1.0, 10.0),
        }
    }

    /// A rampa (nome e cores no formato do GDAL) e a escala das cores.
    pub fn rampa(self) -> (&'static str, &'static str, (f64, f64)) {
        match self {
            Camada::Ocorrencia | Camada::Recorrencia => (
                "BrasilData: água superficial",
                "1 255 230 230\n10 255 170 170\n25 220 160 220\n50 120 150 230\n75 40 90 210\n100 8 30 140",
                (1.0, 100.0),
            ),
            Camada::Sazonalidade => {
                ("BrasilData: meses com água", "1 199 233 192\n3 120 198 180\n6 65 150 200\n9 30 90 180\n12 8 30 140", (1.0, 12.0))
            }
            Camada::Mudanca => (
                "BrasilData: mudança da água",
                "-100 178 24 43\n-50 239 138 98\n-10 253 219 199\n0 247 247 247\n10 209 229 240\n50 103 169 207\n100 33 102 172",
                (-100.0, 100.0),
            ),
            Camada::Transicoes => ("", "", (1.0, 10.0)),
        }
    }

    /// O nome da camada no mapa.
    pub fn camada(self, v: Versao) -> String {
        format!("{PREFIXO}Água superficial: {} (JRC)", self.titulo(v))
    }

    /// O começo do nome das janelas desta camada na versão `v`.
    pub fn janelas(self, v: Versao) -> String {
        format!("{PREFIXO}JRC {} {} ", v.numero(), self.valor())
    }

    /// O nome da janela do bloco `b` no nível `k`.
    pub fn janela_nome(self, v: Versao, b: &Bloco, k: i32) -> String {
        format!("{}{} nível {k} (janela)", self.janelas(v), b.chave)
    }

    /// O aviso da leitura no nível `k` da versão `v`, se ela muda o valor: nas visões reduzidas da 1.5, a
    /// ocorrência é a média com o terreno seco em volta.
    pub fn aviso_da_visao(self, v: Versao, k: i32) -> Option<&'static str> {
        (self == Camada::Ocorrencia && v == Versao::Atual && k > 0).then_some(
            "Nesta leitura reduzida, a ocorrência é a média da água com o terreno seco em volta: nas margens e nos rios estreitos ela sai menor do que a 30 m, e a mancha de água, maior. Para o valor original, use uma área menor e a grade de 30 m",
        )
    }

    /// Das camadas `no_mapa`, as que sobram quando esta vem na versão `v`: as janelas das duas versões e a
    /// camada da reserva, quando vem a atual. A da versão atual fica: a reserva tem um período menor.
    pub fn sobras(self, v: Versao, no_mapa: &[String]) -> Vec<String> {
        let da_reserva = |n: &str| v == Versao::Atual && self.camada(Versao::Reserva) == n;
        let janela = |n: &str| Versao::TODAS.into_iter().any(|o| n.starts_with(&self.janelas(o)));
        no_mapa.iter().filter(|n| da_reserva(n) || janela(n)).cloned().collect()
    }

    /// A camada `nome` e a versão dela, se é da água superficial.
    pub fn da_camada(nome: &str) -> Option<(Camada, Versao)> {
        Versao::TODAS.into_iter().flat_map(|v| Camada::TODAS.map(|c| (c, v))).find(|(c, v)| c.camada(*v) == nome)
    }
}

/// O erro de quando a camada não veio nem da 1.5 (`atual`) nem da 1.3 (`reserva`). No app web a 1.5
/// nunca vem, e só o da reserva diz o que fazer.
pub fn erro_das_duas(atual: &str, reserva: &str) -> String {
    if crate::erro_do_app_web(atual) {
        return reserva.to_string();
    }
    format!("{atual}. A reserva, a versão 1.3 no Planetary Computer, também não veio: {reserva}")
}

/// As classes das transições: o valor, o nome e a cor (as do JRC).
pub const TRANSICOES: [(u8, &str, &str); 10] = [
    (1, "permanente", "#0000ff"),
    (2, "nova permanente", "#22b14c"),
    (3, "permanente perdida", "#d1102d"),
    (4, "sazonal", "#99d9ea"),
    (5, "nova sazonal", "#b5e61d"),
    (6, "sazonal perdida", "#e6a1aa"),
    (7, "de sazonal a permanente", "#ff7f27"),
    (8, "de permanente a sazonal", "#ffc90e"),
    (9, "permanente efêmera", "#7f7f7f"),
    (10, "sazonal efêmera", "#c3c3c3"),
];

/// A chave das classes das transições, para o aviso e o layout.
pub fn chave_das_transicoes() -> String {
    TRANSICOES.iter().map(|(v, n, _)| format!("{v} {n}")).collect::<Vec<_>>().join(", ")
}

/// O estilo das transições (paleta com os nomes), no formato do QGIS que o `style.importQgis` lê.
pub fn qml_das_transicoes() -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (v, nome, cor) in TRANSICOES {
        q.push_str(&format!(r#"<paletteEntry value="{v}" color="{cor}" alpha="255" label="{nome}"/>"#));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// A citação da camada.
pub fn citacao(c: Camada, v: Versao) -> String {
    let lido = match v {
        Versao::Atual => "servidor de download do JRC",
        Versao::Reserva => "Microsoft Planetary Computer",
    };
    format!(
        "Pekel, J.-F., Cottam, A., Gorelick, N. e Belward, A. S. (2016), High-resolution mapping of global surface water and its long-term changes, Nature 540, 418–422, doi:10.1038/nature20584; EC JRC/Google, Global Surface Water {} (1984–{}), {}; lido do {lido}",
        v.numero(),
        v.ate(),
        c.asset()
    )
}

/// Quantos blocos de 10° o retângulo `c` toca (no mar alguns não existem).
pub fn quantos_blocos(c: [f64; 4]) -> usize {
    blocos::cantos(c, BLOCO).len()
}

/// A listagem dos blocos da camada `c` da versão 1.5, um caminho por linha (504 no mundo; a resposta
/// traz até 10.000). O começo do nome deixa de fora os outros arquivos da pasta da ocorrência.
pub fn url_listagem(c: Camada) -> String {
    format!("{NO_JRC}?prefix={PASTA}{0}/{0}_", c.asset())
}

/// Os blocos da camada `c` na listagem do JRC que a área `area` toca, em ordem de nome. `None` se a
/// resposta não é a listagem (uma página de manutenção, por exemplo).
pub fn blocos_da_listagem(texto: &str, c: Camada, area: [f64; 4]) -> Option<Vec<Bloco>> {
    let comeco = format!("{PASTA}{0}/{0}_", c.asset());
    let cantos: Vec<&str> = texto.lines().filter_map(|l| l.trim().strip_prefix(&comeco)?.strip_suffix(FIM_DO_NOME)).collect();
    if cantos.is_empty() {
        return None;
    }
    let bloco = |canto: &str| bloco(canto, format!("{NO_JRC}{comeco}{canto}{FIM_DO_NOME}"), area);
    Some(em_ordem(cantos.into_iter().filter_map(bloco).collect()))
}

/// O bloco do canto noroeste `canto`, se a área `area` o toca.
fn bloco(canto: &str, href: String, area: [f64; 4]) -> Option<Bloco> {
    let (x, y) = canto_em_graus(canto)?;
    let parte = blocos::parte(area, [x, y - BLOCO, x + BLOCO, y])?;
    Some(Bloco { chave: canto.into(), href, parte })
}

/// Os blocos em ordem de nome, sem repetir.
fn em_ordem(mut v: Vec<Bloco>) -> Vec<Bloco> {
    v.sort_by(|a, b| a.chave.cmp(&b.chave));
    v.dedup_by(|a, b| a.chave == b.chave);
    v
}

/// A busca, na reserva, dos blocos que o retângulo `c` toca.
pub fn url_busca(c: [f64; 4]) -> String {
    format!("{BUSCA}?collections={COLECAO}&bbox={:.4},{:.4},{:.4},{:.4}&limit=50", c[0], c[1], c[2], c[3])
}

/// O canto noroeste, em graus (lon, lat), de um nome como "50W_20S".
fn canto_em_graus(canto: &str) -> Option<(f64, f64)> {
    let (x, y) = canto.split_once('_')?;
    let num = |t: &str, mais: char, menos: char| {
        let (n, l) = t.split_at(t.len().checked_sub(1)?);
        let v: f64 = n.parse().ok()?;
        match l.chars().next()? {
            c if c == mais => Some(v),
            c if c == menos => Some(-v),
            _ => None,
        }
    };
    Some((num(x, 'E', 'W')?, num(y, 'N', 'S')?))
}

/// Os blocos da reserva da camada `c` na resposta da busca `r` que a área `area` toca, em ordem de nome.
pub fn blocos(r: &Value, c: Camada, area: [f64; 4]) -> Vec<Bloco> {
    let v = r["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            // "50W_20Sv1_3_2020": o canto antes do "v".
            let id = f["id"].as_str()?;
            let canto = &id[..id.find('v')?];
            let href = f["assets"][c.asset()]["href"].as_str()?;
            bloco(canto, href.into(), area)
        })
        .collect();
    em_ordem(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const VICOSA: [f64; 4] = [-43.0049, -20.839, -42.7536, -20.6547];

    fn item(canto: &str) -> Value {
        let a = |n: &str| json!({"href": format!("https://ai4edataeuwest.blob.core.windows.net/jrcglobalwater/{n}/{n}_{canto}v1_3_2020cog.tif")});
        json!({"id": format!("{canto}v1_3_2020"), "assets": {"occurrence": a("occurrence"), "change": a("change"), "transitions": a("transitions")}})
    }

    #[test]
    fn no_app_web_o_erro_e_so_o_da_reserva() {
        let web = "https://s3.waw4-1.cloudferro.com/x: the browser couldn't reach it (offline): Failed to fetch";
        assert_eq!(erro_das_duas(web, "ligue a Imagens"), "ligue a Imagens");
        let e = erro_das_duas("HTTP 503", "sem token");
        assert!(e.starts_with("HTTP 503. A reserva") && e.ends_with("também não veio: sem token"), "{e}");
    }

    #[test]
    fn os_blocos_que_a_area_toca() {
        let r = json!({"features": [item("50W_20S"), item("50W_10S"), item("50W_20S")]});
        let b = blocos(&r, Camada::Ocorrencia, VICOSA);
        assert_eq!(b.len(), 1);
        assert_eq!((b[0].chave.as_str(), b[0].parte), ("50W_20S", VICOSA));
        assert!(b[0].href.ends_with("/occurrence/occurrence_50W_20Sv1_3_2020cog.tif"));
        assert!(blocos(&r, Camada::Transicoes, VICOSA)[0].href.contains("/transitions/"));
        // Uma camada que o item não tem não vira bloco.
        assert!(blocos(&r, Camada::Sazonalidade, VICOSA).is_empty());
        assert!(blocos(&json!({}), Camada::Ocorrencia, VICOSA).is_empty());
        assert_eq!(quantos_blocos(VICOSA), 1);
    }

    #[test]
    fn os_blocos_da_listagem_do_jrc() {
        let l = "download2024/Aggregated/VER1-5/occurrence/occurrence_50W_10S_v1_5_2024.tif\ndownload2024/Aggregated/VER1-5/occurrence/occurrence_50W_20S_v1_5_2024.tif\n";
        let b = blocos_da_listagem(l, Camada::Ocorrencia, VICOSA).unwrap();
        assert_eq!(b.len(), 1);
        assert_eq!((b[0].chave.as_str(), b[0].parte), ("50W_20S", VICOSA));
        assert_eq!(
            b[0].href,
            "https://s3.waw4-1.cloudferro.com/swift/v1/global-surface-water/download2024/Aggregated/VER1-5/occurrence/occurrence_50W_20S_v1_5_2024.tif"
        );
        assert!(url_listagem(Camada::Mudanca).ends_with("?prefix=download2024/Aggregated/VER1-5/change/change_"));
        // No mar não há bloco; sem nenhum caminho, não é a listagem.
        assert_eq!(blocos_da_listagem(l, Camada::Ocorrencia, [-20.0, -30.0, -19.0, -29.0]), Some(vec![]));
        assert_eq!(blocos_da_listagem(l, Camada::Transicoes, VICOSA), None);
        assert_eq!(blocos_da_listagem("<html>", Camada::Ocorrencia, VICOSA), None);
    }

    #[test]
    fn as_sobras_sao_as_janelas_e_a_camada_da_reserva() {
        let (c, outra) = (Camada::Ocorrencia, Camada::Recorrencia);
        let bloco = Bloco { chave: "50W_10S".into(), href: String::new(), parte: [0.0; 4] };
        let janelas = Versao::TODAS.map(|v| c.janela_nome(v, &bloco, 0));
        let ficam = [outra.janela_nome(Versao::Reserva, &bloco, 0), outra.camada(Versao::Reserva), format!("{PREFIXO}área")];
        let mut mapa: Vec<String> = Versao::TODAS.map(|v| c.camada(v)).into();
        mapa.extend(janelas.clone());
        mapa.extend(ficam);
        assert_eq!(c.sobras(Versao::Reserva, &mapa), janelas);
        let mut esperado = vec![c.camada(Versao::Reserva)];
        esperado.extend(janelas);
        assert_eq!(c.sobras(Versao::Atual, &mapa), esperado);
    }

    #[test]
    fn so_a_ocorrencia_reduzida_da_versao_atual_tem_aviso() {
        for c in Camada::TODAS {
            for v in Versao::TODAS {
                assert_eq!(c.aviso_da_visao(v, 0), None);
                assert_eq!(c.aviso_da_visao(v, 2).is_some(), c == Camada::Ocorrencia && v == Versao::Atual);
            }
        }
    }

    #[test]
    fn as_versoes_nao_se_confundem() {
        let b = Bloco { chave: "50W_20S".into(), href: String::new(), parte: VICOSA };
        for c in Camada::TODAS {
            let [a, r] = Versao::TODAS.map(|v| (c.camada(v), c.janela_nome(v, &b, 0), citacao(c, v)));
            assert!(a.0 != r.0 && a.1 != r.1 && a.2 != r.2);
            assert!(r.1.starts_with(&c.janelas(Versao::Reserva)) && !a.1.starts_with(&c.janelas(Versao::Reserva)));
        }
        assert!(
            citacao(Camada::Mudanca, Versao::Atual)
                .ends_with("Global Surface Water 1.5 (1984–2024), change; lido do servidor de download do JRC")
        );
        assert!(
            citacao(Camada::Mudanca, Versao::Reserva)
                .ends_with("Global Surface Water 1.3 (1984–2020), change; lido do Microsoft Planetary Computer")
        );
    }

    #[test]
    fn os_cantos_dos_nomes() {
        assert_eq!(canto_em_graus("50W_20S"), Some((-50.0, -20.0)));
        assert_eq!(canto_em_graus("0E_10N"), Some((0.0, 10.0)));
        assert_eq!(canto_em_graus("170E_0N"), Some((170.0, 0.0)));
        assert_eq!(canto_em_graus("50X_20S"), None);
        assert_eq!(canto_em_graus("50W"), None);
    }

    #[test]
    fn as_camadas_parametros_e_nomes() {
        assert_eq!(Camada::ler(None), Ok(Camada::Ocorrencia));
        assert_eq!(Camada::ler(Some("mudanca")), Ok(Camada::Mudanca));
        assert!(Camada::ler(Some("extensao")).is_err());
        for c in Camada::TODAS {
            assert_eq!(Camada::ler(Some(c.valor())), Ok(c));
            for v in Versao::TODAS {
                assert_eq!(Camada::da_camada(&c.camada(v)), Some((c, v)));
            }
        }
        assert_eq!(Camada::Sazonalidade.camada(Versao::Atual), "BrasilData: Água superficial: meses com água em 2024 (JRC)");
        // O nome da 1.3 é o das camadas dos projetos salvos antes da 1.5.
        assert_eq!(Camada::Ocorrencia.camada(Versao::Reserva), "BrasilData: Água superficial: ocorrência da água 1984–2020 (JRC)");
        assert_eq!(Camada::Mudanca.expressao(), "(b1 - 100) / (b1 / b1)");
        assert_eq!(Camada::Mudanca.marcas(), json!([[0, 1, 1], [201, 256, 0]]));
        assert_eq!(Camada::Mudanca.faixa(), (-100.0, 100.0));
        assert!(Camada::Transicoes.classes() && !Camada::Ocorrencia.classes());
        assert!(qml_das_transicoes().contains(r##"value="10" color="#c3c3c3""##));
        assert!(chave_das_transicoes().starts_with("1 permanente, 2 nova permanente"));
    }
}
