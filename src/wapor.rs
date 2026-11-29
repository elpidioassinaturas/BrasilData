//! O WaPOR v3 da FAO, nível 1 (300 m): a água que a terra devolve ao ar (a evapotranspiração real
//! e as partes dela), a biomassa que as plantas produzem e a umidade relativa do solo, de 2018 até
//! agora, por ano, mês ou decêndio.
//!
//! - **De onde:** os COGs mundiais da FAO no Google Cloud Storage (`fao-gismgr-wapor-3-data`), sem
//!   login, com CORS: só a janela da área é lida (`layer.addUrl` com `bbox`), da pirâmide quando a
//!   área é grande ([`crate::cog_global`]). A data mais recente vem da API do GISMGR.
//! - **Os valores:** inteiros com um fator de escala no arquivo (0,1 ou 0,001), que o RustGIS ainda
//!   não aplica: o plugin divide (`raster.function`).
//! - **O nível 2 (100 m)** declara −60° a 60°, mas não tem dado no Brasil (conferido em Petrolina,
//!   Brasília, Manaus e no RS): fica de fora.

use serde_json::Value;

use crate::PREFIXO;
use crate::cog_global::Arquivo;

/// O lado da célula do nível 1, em graus (1/341,33°, uns 326 m no equador).
pub const GRAUS: f64 = 0.002_929_687_5;

/// Quantas pirâmides os arquivos têm além do inteiro (de 2 em 2).
pub const PIRAMIDES: i32 = 9;

/// Onde ficam os arquivos.
const BUCKET: &str = "https://storage.googleapis.com/fao-gismgr-wapor-3-data/DATA/WAPOR-3/MAPSET";

/// A API do catálogo (a lista das datas de cada produto).
const API: &str = "https://data.apps.fao.org/gismgr/api/v2/catalog/workspaces/WAPOR-3/mapsets";

/// O primeiro ano do WaPOR v3.
pub const PRIMEIRO_ANO: i64 = 2018;

/// A citação, como a FAO pede.
pub const CITACAO: &str = "FAO (2024). WaPOR v3, nível 1 (300 m): FAO's portal to monitor Water Productivity through Open access of Remotely sensed derived data. Roma, FAO. https://data.apps.fao.org/wapor. Lido só na área, posto na grade do projeto e recortado pela área";

pub const LICENCA: &str = "CC BY-NC-SA 3.0 IGO (FAO): uso não comercial, com a mesma licença";

/// O passo do tempo de um produto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passo {
    Ano,
    Mes,
    Decendio,
}

impl Passo {
    /// O passo pedido (`ano`, `mes` ou `decendio`).
    pub fn ler(t: &str) -> Option<Passo> {
        match t.trim() {
            "ano" | "anual" => Some(Passo::Ano),
            "mes" | "mês" | "mensal" => Some(Passo::Mes),
            "decendio" | "decêndio" => Some(Passo::Decendio),
            _ => None,
        }
    }

    /// A letra do passo no nome do produto da FAO.
    fn letra(self) -> char {
        match self {
            Passo::Ano => 'A',
            Passo::Mes => 'M',
            Passo::Decendio => 'D',
        }
    }

    pub fn valor(self) -> &'static str {
        match self {
            Passo::Ano => "ano",
            Passo::Mes => "mes",
            Passo::Decendio => "decendio",
        }
    }
}

/// O que se mede.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    /// A evapotranspiração real com a interceptação (AETI).
    Aeti,
    Transpiracao,
    Evaporacao,
    Interceptacao,
    /// A produção de biomassa total (TBP), em kg de matéria seca por ha.
    Biomassa,
    /// A produção primária líquida (NPP), em gramas de carbono por m².
    Npp,
    /// A produtividade bruta da água da biomassa (GBWP): a biomassa por m³ de água evapotranspirada.
    ProdutividadeAgua,
    /// A umidade relativa do solo (RSM).
    Umidade,
}

impl Medida {
    pub const TODAS: [Medida; 8] = [
        Medida::Aeti,
        Medida::Transpiracao,
        Medida::Evaporacao,
        Medida::Interceptacao,
        Medida::Biomassa,
        Medida::Npp,
        Medida::ProdutividadeAgua,
        Medida::Umidade,
    ];

    /// A medida pedida (`valor`).
    pub fn ler(t: &str) -> Option<Medida> {
        Medida::TODAS.into_iter().find(|m| m.valor() == t.trim())
    }

    pub fn valor(self) -> &'static str {
        match self {
            Medida::Aeti => "aeti",
            Medida::Transpiracao => "transpiracao",
            Medida::Evaporacao => "evaporacao",
            Medida::Interceptacao => "interceptacao",
            Medida::Biomassa => "biomassa",
            Medida::Npp => "npp",
            Medida::ProdutividadeAgua => "produtividade-agua",
            Medida::Umidade => "umidade",
        }
    }

    /// O código do produto da FAO.
    fn codigo(self) -> &'static str {
        match self {
            Medida::Aeti => "AETI",
            Medida::Transpiracao => "T",
            Medida::Evaporacao => "E",
            Medida::Interceptacao => "I",
            Medida::Biomassa => "TBP",
            Medida::Npp => "NPP",
            Medida::ProdutividadeAgua => "GBWP",
            Medida::Umidade => "RSM",
        }
    }

    /// O nome, no começo do nome da camada.
    pub fn nome(self) -> &'static str {
        match self {
            Medida::Aeti => "Evapotranspiração real",
            Medida::Transpiracao => "Transpiração",
            Medida::Evaporacao => "Evaporação do solo",
            Medida::Interceptacao => "Interceptação",
            Medida::Biomassa => "Produção de biomassa",
            Medida::Npp => "Produção primária líquida",
            Medida::ProdutividadeAgua => "Produtividade da água",
            Medida::Umidade => "Umidade relativa do solo",
        }
    }

    /// O comando que a traz.
    pub fn comando(self) -> &'static str {
        match self {
            Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao => "wapor-evapotranspiracao",
            Medida::Biomassa | Medida::Npp | Medida::ProdutividadeAgua => "wapor-biomassa",
            Medida::Umidade => "wapor-umidade",
        }
    }

    /// Os passos que a FAO publica.
    pub fn passos(self) -> &'static [Passo] {
        match self {
            Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao => &[Passo::Ano, Passo::Mes, Passo::Decendio],
            Medida::Biomassa | Medida::ProdutividadeAgua => &[Passo::Ano],
            Medida::Npp => &[Passo::Mes, Passo::Decendio],
            Medida::Umidade => &[Passo::Decendio],
        }
    }

    /// O passo de quando não se pede um.
    pub fn passo_padrao(self) -> Passo {
        self.passos()[0]
    }

    /// Por quanto dividir o valor do arquivo: o inverso do fator de escala, e a umidade, que vem
    /// em fração × 1000, em %.
    pub fn divisor(self) -> f64 {
        match self {
            Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao => 10.0,
            Medida::Biomassa => 1.0,
            Medida::Npp | Medida::ProdutividadeAgua => 1000.0,
            Medida::Umidade => 10.0,
        }
    }

    /// A unidade, já dividida. A evapotranspiração do decêndio é a média por dia.
    pub fn unidade(self, p: Passo) -> &'static str {
        match (self, p) {
            (Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao, Passo::Ano) => "mm/ano",
            (Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao, Passo::Mes) => "mm/mês",
            (Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao, Passo::Decendio) => "mm/dia",
            (Medida::Biomassa, _) => "kg/ha",
            (Medida::Npp, Passo::Decendio) => "gC/m² por dia",
            (Medida::Npp, _) => "gC/m² por mês",
            (Medida::ProdutividadeAgua, _) => "kg/m³",
            (Medida::Umidade, _) => "%",
        }
    }

    /// Os valores que ficam, depois da divisão (o −9999 e o que não pode ser somem).
    pub fn faixa(self) -> (f64, f64) {
        match self {
            Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao => (0.0, 5000.0),
            Medida::Biomassa => (0.0, 200_000.0),
            Medida::Npp => (0.0, 2000.0),
            Medida::ProdutividadeAgua => (0.0, 50.0),
            Medida::Umidade => (0.0, 100.0),
        }
    }

    /// A escala das cores: fixa, para áreas e datas diferentes se compararem.
    pub fn escala(self, p: Passo) -> (f64, f64) {
        let fator = match p {
            Passo::Ano => 1.0,
            Passo::Mes => 1.0 / 10.0,
            Passo::Decendio => 1.0 / 300.0,
        };
        match self {
            Medida::Aeti | Medida::Transpiracao => (0.0, 1500.0 * fator),
            Medida::Evaporacao => (0.0, 600.0 * fator),
            Medida::Interceptacao => (0.0, 300.0 * fator),
            Medida::Biomassa => (0.0, 40_000.0),
            Medida::Npp if p == Passo::Decendio => (0.0, 8.0),
            Medida::Npp => (0.0, 250.0),
            Medida::ProdutividadeAgua => (0.0, 5.0),
            Medida::Umidade => (0.0, 100.0),
        }
    }

    /// A rampa de cores (formato do GDAL, de 0 a 1 da escala).
    pub fn rampa(self) -> (&'static str, &'static str) {
        match self {
            Medida::Aeti | Medida::Transpiracao | Medida::Evaporacao | Medida::Interceptacao => (
                "BrasilData: água devolvida ao ar",
                "0 247 237 214\n0.2 222 214 158\n0.4 158 196 120\n0.6 82 166 110\n0.8 33 120 132\n1 22 66 120",
            ),
            Medida::Biomassa | Medida::Npp | Medida::ProdutividadeAgua => {
                ("BrasilData: biomassa", "0 250 245 220\n0.2 236 226 145\n0.4 182 205 92\n0.6 106 170 64\n0.8 46 125 50\n1 15 75 35")
            }
            Medida::Umidade => (
                "BrasilData: umidade do solo",
                "0 140 81 10\n0.2 196 140 64\n0.4 236 211 150\n0.6 186 226 222\n0.8 90 170 200\n1 20 90 160",
            ),
        }
    }
}

/// Um período de um produto: o ano, o mês (0 no ano) e o decêndio (0 fora dele).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Periodo {
    pub ano: i64,
    pub mes: u32,
    pub dec: u32,
}

impl Periodo {
    /// O período no nome do arquivo (`2025`, `2025-08`, `2025-08-D1`).
    pub fn codigo(&self) -> String {
        match (self.mes, self.dec) {
            (0, _) => format!("{}", self.ano),
            (m, 0) => format!("{}-{m:02}", self.ano),
            (m, d) => format!("{}-{m:02}-D{d}", self.ano),
        }
    }

    /// O período por extenso, no nome da camada.
    pub fn texto(&self) -> String {
        match (self.mes, self.dec) {
            (0, _) => format!("{}", self.ano),
            (m, 0) => format!("{m:02}/{}", self.ano),
            (m, d) => format!("{d}º decêndio de {m:02}/{}", self.ano),
        }
    }

    /// O período com a preposição: "de 2025", "do 2º decêndio de 11/2026".
    pub fn com_de(&self) -> String {
        if self.dec == 0 { format!("de {}", self.texto()) } else { format!("do {}", self.texto()) }
    }

    /// O período de um código de arquivo (`WAPOR-3.L1-AETI-D.2026-11-D1`), no passo `p`.
    fn do_codigo(codigo: &str, p: Passo) -> Option<Periodo> {
        let data = codigo.rsplit('.').next()?;
        let mut partes = data.split('-');
        let ano = partes.next()?.parse().ok()?;
        let periodo = match p {
            Passo::Ano => Periodo { ano, mes: 0, dec: 0 },
            Passo::Mes => Periodo { ano, mes: partes.next()?.parse().ok()?, dec: 0 },
            Passo::Decendio => {
                let mes = partes.next()?.parse().ok()?;
                let dec = partes.next()?.strip_prefix('D')?.parse().ok()?;
                Periodo { ano, mes, dec }
            }
        };
        (partes.next().is_none() && periodo.valido(p)).then_some(periodo)
    }

    fn valido(&self, p: Passo) -> bool {
        let mes_ok = |m: u32| (1..=12).contains(&m);
        self.ano >= PRIMEIRO_ANO
            && match p {
                Passo::Ano => self.mes == 0 && self.dec == 0,
                Passo::Mes => mes_ok(self.mes) && self.dec == 0,
                Passo::Decendio => mes_ok(self.mes) && (1..=3).contains(&self.dec),
            }
    }
}

/// O período pedido no passo `p`: o ano, e o mês e o decêndio quando o passo os tem.
pub fn periodo_pedido(p: Passo, ano: f64, mes: Option<f64>, dec: Option<f64>) -> Result<Periodo, String> {
    if ano.fract() != 0.0 || ano < PRIMEIRO_ANO as f64 || ano > 2100.0 {
        return Err(format!("ano {ano}: o WaPOR v3 começa em {PRIMEIRO_ANO}"));
    }
    let inteiro = |v: Option<f64>, nome: &str, max: u32| -> Result<u32, String> {
        let v = v.ok_or(format!("falta o {nome}"))?;
        if v.fract() != 0.0 || v < 1.0 || v > f64::from(max) {
            return Err(format!("{nome} {v}: use de 1 a {max}"));
        }
        Ok(v as u32)
    };
    let ano = ano as i64;
    Ok(match p {
        Passo::Ano => Periodo { ano, mes: 0, dec: 0 },
        Passo::Mes => Periodo { ano, mes: inteiro(mes, "mês", 12)?, dec: 0 },
        Passo::Decendio => Periodo { ano, mes: inteiro(mes, "mês", 12)?, dec: inteiro(dec, "decêndio", 3)? },
    })
}

/// O nome do produto da FAO (`L1-AETI-D`).
pub fn produto(m: Medida, p: Passo) -> String {
    format!("L1-{}-{}", m.codigo(), p.letra())
}

/// O endereço do arquivo de um período.
pub fn url(m: Medida, p: Passo, per: &Periodo) -> String {
    let prod = produto(m, p);
    format!("{BUCKET}/{prod}/WAPOR-3.{prod}.{}.tif", per.codigo())
}

/// O arquivo de um período, para a janela e o nível de pirâmide.
pub fn arquivo(m: Medida, p: Passo, per: &Periodo) -> Arquivo {
    Arquivo { url: url(m, p, per), graus: GRAUS, piramides: PIRAMIDES }
}

/// O começo da lista das datas de um produto, da mais recente para trás (o código do arquivo
/// ordena as datas). A lista inteira do decêndio tem mais de 300 datas, uns 600 kB, e ler isso
/// passava do limite de um comando do plugin.
pub fn url_do_ultimo(m: Medida, p: Passo) -> String {
    format!("{API}/{}/rasters?page=0&size=3&sort=code:desc", produto(m, p))
}

/// O período mais recente das respostas da lista.
pub fn ultimo(respostas: &[Value], p: Passo) -> Option<Periodo> {
    respostas
        .iter()
        .flat_map(|r| r["response"]["items"].as_array().cloned().unwrap_or_default())
        .filter_map(|i| i["code"].as_str().and_then(|c| Periodo::do_codigo(c, p)))
        .max()
}

/// O nome da camada.
pub fn camada(m: Medida, per: &Periodo) -> String {
    format!("{PREFIXO}{} {} (WaPOR, FAO)", m.nome(), per.com_de())
}

/// A camada de passagem com a janela lida no nível `k`.
pub fn janela_nome(m: Medida, p: Passo, per: &Periodo, k: i32) -> String {
    format!("{PREFIXO}WaPOR (janela) {} {} {k}", produto(m, p), per.codigo())
}

/// A medida de uma camada do WaPOR.
pub fn da_camada(nome: &str) -> Option<Medida> {
    let n = nome.strip_prefix(PREFIXO)?.strip_suffix(" (WaPOR, FAO)")?;
    Medida::TODAS.into_iter().find(|m| n.starts_with(&format!("{} de ", m.nome())) || n.starts_with(&format!("{} do ", m.nome())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn os_enderecos() {
        let per = Periodo { ano: 2026, mes: 11, dec: 1 };
        assert_eq!(
            url(Medida::Aeti, Passo::Decendio, &per),
            "https://storage.googleapis.com/fao-gismgr-wapor-3-data/DATA/WAPOR-3/MAPSET/L1-AETI-D/WAPOR-3.L1-AETI-D.2026-11-D1.tif"
        );
        assert_eq!(
            url(Medida::Biomassa, Passo::Ano, &Periodo { ano: 2024, mes: 0, dec: 0 }),
            "https://storage.googleapis.com/fao-gismgr-wapor-3-data/DATA/WAPOR-3/MAPSET/L1-TBP-A/WAPOR-3.L1-TBP-A.2024.tif"
        );
        assert_eq!(url(Medida::Umidade, Passo::Decendio, &per).rsplit('/').next(), Some("WAPOR-3.L1-RSM-D.2026-11-D1.tif"));
        assert_eq!(
            url_do_ultimo(Medida::Npp, Passo::Mes),
            "https://data.apps.fao.org/gismgr/api/v2/catalog/workspaces/WAPOR-3/mapsets/L1-NPP-M/rasters?page=0&size=3&sort=code:desc"
        );
    }

    #[test]
    fn o_ultimo_periodo_da_lista() {
        let paginas = [
            json!({"response": {"items": [{"code": "WAPOR-3.L1-AETI-D.2026-09-D3"}, {"code": "WAPOR-3.L1-AETI-D.2019-02-D1"}]}}),
            json!({"response": {"items": [{"code": "WAPOR-3.L1-AETI-D.2026-11-D2"}, {"code": "WAPOR-3.L1-AETI-D.2026-11-D1"}]}}),
            json!({"response": {"items": []}}),
        ];
        assert_eq!(ultimo(&paginas, Passo::Decendio), Some(Periodo { ano: 2026, mes: 11, dec: 2 }));
        let anos = [json!({"response": {"items": [{"code": "WAPOR-3.L1-TBP-A.2018"}, {"code": "WAPOR-3.L1-TBP-A.2025"}]}})];
        assert_eq!(ultimo(&anos, Passo::Ano), Some(Periodo { ano: 2025, mes: 0, dec: 0 }));
        // Um código de outro passo não entra.
        assert_eq!(ultimo(&anos, Passo::Mes), None);
    }

    #[test]
    fn o_periodo_pedido() {
        assert_eq!(periodo_pedido(Passo::Ano, 2025.0, None, None), Ok(Periodo { ano: 2025, mes: 0, dec: 0 }));
        assert_eq!(periodo_pedido(Passo::Decendio, 2026.0, Some(11.0), Some(1.0)).map(|p| p.codigo()), Ok("2026-11-D1".into()));
        assert!(periodo_pedido(Passo::Mes, 2017.0, Some(1.0), None).is_err());
        assert!(periodo_pedido(Passo::Mes, 2025.0, None, None).is_err());
        assert!(periodo_pedido(Passo::Decendio, 2025.0, Some(3.0), Some(4.0)).is_err());
        assert_eq!(Periodo { ano: 2026, mes: 8, dec: 0 }.texto(), "08/2026");
        assert_eq!(Periodo { ano: 2026, mes: 11, dec: 2 }.texto(), "2º decêndio de 11/2026");
        assert_eq!(da_camada(&camada(Medida::Umidade, &Periodo { ano: 2026, mes: 11, dec: 2 })), Some(Medida::Umidade));
        assert_eq!(
            camada(Medida::Aeti, &Periodo { ano: 2026, mes: 11, dec: 2 }),
            "BrasilData: Evapotranspiração real do 2º decêndio de 11/2026 (WaPOR, FAO)"
        );
    }

    #[test]
    fn a_camada_volta_a_medida() {
        let per = Periodo { ano: 2025, mes: 0, dec: 0 };
        for m in Medida::TODAS {
            assert_eq!(da_camada(&camada(m, &per)), Some(m), "{m:?}");
            assert!(m.passos().contains(&m.passo_padrao()));
            assert_eq!(Medida::ler(m.valor()), Some(m));
            let (a, b) = m.escala(m.passo_padrao());
            assert!(a < b && b <= m.faixa().1);
        }
        assert_eq!(camada(Medida::Aeti, &per), "BrasilData: Evapotranspiração real de 2025 (WaPOR, FAO)");
        assert_eq!(da_camada("BrasilData: Evapotranspiração (NASA POWER)"), None);
    }

    #[test]
    fn a_celula_e_as_piramides() {
        let a = arquivo(Medida::Aeti, Passo::Ano, &Periodo { ano: 2025, mes: 0, dec: 0 });
        // Uns 305 m de leste a oeste em Viçosa; Minas Gerais inteira cabe a 300 m, e o Brasil, da
        // pirâmide de uns 600 m.
        assert!((a.metros_do_nivel(0, -20.75) - 305.0).abs() < 1.0);
        assert_eq!(a.nivel_que_cabe([-51.05, -22.93, -39.85, -14.23], 0), Some(0));
        assert_eq!(a.nivel_que_cabe([-74.0, -34.0, -34.8, 5.3], 0), Some(1));
    }
}
