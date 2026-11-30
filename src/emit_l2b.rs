//! Os produtos de nível 2B do EMIT (NASA/JPL, na Estação Espacial Internacional) que vêm em
//! GeoTIFF e o RustGIS lê: a cobertura fracionada da superfície (EMITL2BFRCOV) e o metano, o realce
//! de cada cena (EMITL2BCH4ENH) e as plumas confirmadas (EMITL2BCH4PLM).
//!
//! - **De onde:** a busca do CMR (`cmr.earthdata.nasa.gov`, aberta e com CORS), pelo retângulo da
//!   área, como no [`crate::emit`]: o CSV dá o nome, a nuvem e a pasta dos arquivos (uns 2 KB por
//!   cena), e o KML o contorno (uns 360 bytes). O JSON, com tudo, passa de 7 KB por cena: numa
//!   mesorregião seriam uns 10 MB lidos pelo plugin, acima da cota de instruções do comando. Os
//!   endereços dos GeoTIFFs saem do nome da cena ([`Cena::arquivo`]). Os arquivos ficam no LP DAAC e
//!   pedem o login Earthdata, que o RustGIS guarda e manda (`*.earthdatacloud`).
//! - **As versões:** a cobertura tem a V002 (2026) e a V001; o realce, a V003 e a V002. Uma cena que
//!   a versão nova tem (o mesmo instante inicial, qualquer que seja a nuvem dela) não entra pela
//!   velha: o KML da versão nova vem sem o limite de nuvem, para dizer o que ela tem. As versões
//!   discordam da nuvem, e uma cena que a nova dá por nublada não volta pela velha.
//! - **A passagem:** as cenas do mesmo dia (UTC), que a Estação faz em faixas de uns 75 km. Vale a
//!   que cobre a área ([`COBRE`]) com menos nuvem, e, na mesma nuvem, a mais recente; ou a do dia
//!   pedido. A nuvem é a da cena inteira, do catálogo; a máscara de qualidade tira a da área.
//! - **A máscara da cobertura** (`FRCOVQC`): 0 é célula válida; 1 nuvem, 2 área construída, 3 água,
//!   4 neve ou gelo, -9999 sem dado (o ATBD do `emit-sds-frcov`). O plugin deixa só o 0.
//! - **As plumas** vêm como contornos, do próprio catálogo (sem login), em JSON: são poucas (umas
//!   150 no Brasil), e várias têm o mesmo instante, que o KML não separa. O JSON de cada uma, com a
//!   taxa de emissão, e o GeoTIFF dela ficam nos campos.

use serde_json::{Value, json};

use crate::PREFIXO;
use crate::datas::Data;

/// A busca de cenas do CMR.
const BUSCA: &str = "https://cmr.earthdata.nasa.gov/search/granules.json";

/// Plumas por página no JSON: uns 8 KB cada uma (o contorno é detalhado), e o `host.fetch` aceita
/// até 2 MB.
pub const POR_PAGINA: usize = 100;

/// Cenas por página do CSV (uns 2 KB cada) e do KML (uns 360 bytes).
pub fn por_pagina(formato: &str) -> usize {
    if formato == "csv" { 400 } else { 2000 }
}

/// O máximo de páginas de cada lista: 3.200 cenas de uma versão no CSV, numa área de até uns
/// 400 km, onde o comando para antes (o limite do [`crate::radar::cabe`]).
pub const MAX_PAGINAS: usize = 8;

/// O limite de nuvem da busca sem dia pedido, em %: as passagens mais nubladas quase nunca cobrem a
/// área, e a lista fica menor. Sem nenhuma abaixo dele, o comando pede de novo sem o limite.
pub const NUVEM_DA_BUSCA: u32 = 60;

/// A fração da área que uma passagem tem de cobrir para ser escolhida sem ressalva.
pub const COBRE: f64 = 0.9;

/// A largura das faixas de nuvem em que as passagens empatam, em %.
pub const FAIXA_DE_NUVEM: f64 = 5.0;

/// Mais cenas que isto numa passagem é área grande demais para baixar de uma vez.
pub const MAX_CENAS: usize = 8;

/// Os pontos de cada lado da malha com que se mede a parte da área que uma passagem cobre.
const MALHA: usize = 15;

/// O primeiro dia com cenas (o EMIT começou em 09/08/2022).
pub const INICIO: Data = Data { ano: 2022, mes: 8, dia: 9 };

/// A citação da cobertura fracionada, com as duas versões.
pub const CITACAO_COBERTURA: &str = "EMIT L2B Fractional Cover and Uncertainty 60 m V002 (doi:10.5067/EMIT/EMITL2BFRCOV.002) e, nas cenas ainda sem ela, V001 (doi:10.5067/EMIT/EMITL2BFRCOV.001), NASA LP DAAC; método E(MC)² (Ochoa et al., 2025, Remote Sensing of Environment 324, 114746)";

/// A citação do realce do metano.
pub const CITACAO_REALCE: &str = "EMIT L2B Methane Enhancement Data 60 m V003 (doi:10.5067/EMIT/EMITL2BCH4ENH.003) e, nas cenas ainda sem ela, V002 (doi:10.5067/EMIT/EMITL2BCH4ENH.002), NASA LP DAAC";

/// A citação das plumas.
pub const CITACAO_PLUMAS: &str = "EMIT L2B Estimated Methane Plume Complexes 60 m V002 (doi:10.5067/EMIT/EMITL2BCH4PLM.002), NASA LP DAAC; contornos do catálogo CMR da NASA";

/// A licença dos dados da NASA.
pub const LICENCA: &str = "dados da NASA de uso livre e aberto, com citação";

/// O que o comando traz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Produto {
    /// A cobertura fracionada (EMITL2BFRCOV).
    Cobertura,
    /// O realce do metano de cada cena (EMITL2BCH4ENH).
    Realce,
    /// As plumas de metano confirmadas (EMITL2BCH4PLM).
    Plumas,
}

impl Produto {
    /// As coleções do CMR (nome curto e versão), da versão nova para a velha.
    pub fn colecoes(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Produto::Cobertura => &[("EMITL2BFRCOV", "002"), ("EMITL2BFRCOV", "001")],
            Produto::Realce => &[("EMITL2BCH4ENH", "003"), ("EMITL2BCH4ENH", "002")],
            Produto::Plumas => &[("EMITL2BCH4PLM", "002")],
        }
    }
}

/// A fração da cobertura que a janela escolhe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fracao {
    /// A vegetação fotossintética (PV): folhas verdes.
    Verde,
    /// A vegetação não fotossintética (NPV): palha, folhas secas, galhos, serapilheira.
    Seca,
    /// O solo exposto.
    Solo,
    /// As três, numa composição colorida: solo no vermelho, verde no verde, seca no azul.
    Cores,
}

impl Fracao {
    /// A fração pedida (o valor da janela, ou o do script).
    pub fn ler(texto: Option<&str>) -> Result<Fracao, String> {
        match texto.map(str::trim) {
            None | Some("solo") => Ok(Fracao::Solo),
            Some("verde") => Ok(Fracao::Verde),
            Some("seca") => Ok(Fracao::Seca),
            Some("cores") => Ok(Fracao::Cores),
            Some(t) => Err(format!("fração '{t}': use \"solo\", \"verde\", \"seca\" ou \"cores\"")),
        }
    }

    /// O meio do nome de cada arquivo (`EMIT_L2B_<isto>_002_…tif`), na ordem das bandas da composição.
    pub fn arquivos(self) -> &'static [&'static str] {
        match self {
            Fracao::Verde => &["FRCOVPV"],
            Fracao::Seca => &["FRCOVNPV"],
            Fracao::Solo => &["FRCOVBARE"],
            Fracao::Cores => &["FRCOVBARE", "FRCOVPV", "FRCOVNPV"],
        }
    }

    /// O nome da fração no meio de um texto.
    pub fn por_extenso(self) -> &'static str {
        match self {
            Fracao::Verde => "vegetação verde",
            Fracao::Seca => "vegetação seca e palha",
            Fracao::Solo => "solo exposto",
            Fracao::Cores => "solo exposto, vegetação verde e seca",
        }
    }
}

/// O nome do meio do arquivo da fração `arquivo` (`FRCOVBARE`…) por extenso, com maiúscula.
pub fn nome_da_fracao(arquivo: &str) -> &'static str {
    match arquivo {
        "FRCOVPV" => "Vegetação verde",
        "FRCOVNPV" => "Vegetação seca e palha",
        "FRCOVBARE" => "Solo exposto",
        _ => "Fração",
    }
}

/// O fim do nome de toda camada do EMIT daqui: a data da passagem.
fn fim(d: Data) -> String {
    format!(" (EMIT, {})", d.texto())
}

/// A camada da fração `arquivo` (`FRCOVBARE`…) da passagem do dia `d`, em %.
pub fn camada_da_fracao(arquivo: &str, d: Data) -> String {
    format!("{PREFIXO}{}, %{}", nome_da_fracao(arquivo), fim(d))
}

/// A camada da incerteza da fração `arquivo`.
pub fn camada_da_incerteza(arquivo: &str, d: Data) -> String {
    format!("{PREFIXO}Incerteza da fração de {}, %{}", nome_da_fracao(arquivo).to_lowercase(), fim(d))
}

/// A camada da composição colorida.
pub fn camada_das_cores(d: Data) -> String {
    format!("{PREFIXO}Cobertura da superfície: solo, verde e seca{}", fim(d))
}

/// A camada do realce do metano.
pub fn camada_do_realce(d: Data) -> String {
    format!("{PREFIXO}Realce do metano, ppm·m{}", fim(d))
}

/// A camada das plumas de metano.
pub const PLUMAS: &str = "BrasilData: Plumas de metano (EMIT)";

/// A camada de passagem das plumas, antes da seleção pela área.
pub const PLUMAS_NO_RETANGULO: &str = "BrasilData: plumas do EMIT no retângulo";

/// A tabela do acesso aos sensores hiperespectrais (o comando `hiper-acesso`).
pub const TABELA_ACESSO: &str = "BrasilData: Acesso aos hiperespectrais";

/// Se a camada `nome` é da cobertura fracionada (uma fração, a incerteza ou a composição).
pub fn eh_da_cobertura(nome: &str) -> bool {
    nome.starts_with(PREFIXO)
        && nome.ends_with(')')
        && nome.contains(" (EMIT, ")
        && ["Vegetação verde, %", "Vegetação seca e palha, %", "Solo exposto, %", "Incerteza da fração de ", "Cobertura da superfície: "]
            .iter()
            .any(|p| nome[PREFIXO.len()..].starts_with(p))
}

/// Se a camada `nome` é do realce do metano ou das plumas.
pub fn eh_do_metano(nome: &str) -> bool {
    nome == PLUMAS || nome.strip_prefix(PREFIXO).is_some_and(|n| n.starts_with("Realce do metano, ppm·m (EMIT, "))
}

/// A data (dd/mm/aaaa) no fim do nome de uma camada daqui.
pub fn data_da_camada(nome: &str) -> Option<&str> {
    let d = nome.rsplit(" (EMIT, ").next()?.strip_suffix(')')?;
    (d.len() == 10).then_some(d)
}

/// Uma página da busca da coleção `colecao` (nome curto, versão) no retângulo `c`, das cenas mais
/// novas para as mais velhas: só as de até `nuvem`% de nuvem, se dado, e só as do dia `dia`, se
/// dado.
pub fn url_busca(colecao: (&str, &str), c: [f64; 4], nuvem: Option<u32>, dia: Option<Data>, pagina: usize) -> String {
    let mut u = format!(
        "{BUSCA}?short_name={}&version={}&bounding_box={:.4},{:.4},{:.4},{:.4}&sort_key=-start_date&page_size={POR_PAGINA}&page_num={pagina}",
        colecao.0, colecao.1, c[0], c[1], c[2], c[3]
    );
    if let Some(n) = nuvem {
        u.push_str(&format!("&cloud_cover=0,{n}"));
    }
    if let Some(d) = dia {
        u.push_str(&format!("&temporal={}T00:00:00Z,{}T23:59:59Z", d.iso(), d.iso()));
    }
    u
}

/// Se a página `r` da busca em JSON veio cheia (pode haver outra).
pub fn cheia(r: &Value) -> bool {
    r["feed"]["entry"].as_array().is_some_and(|e| e.len() >= POR_PAGINA)
}

/// Uma página da lista da coleção `colecao` em `formato` (`csv` ou `kml`) no retângulo `c`: só as
/// cenas de até `nuvem`% de nuvem, se dado, e só as do dia `dia`, se dado.
pub fn url_lista(colecao: (&str, &str), formato: &str, c: [f64; 4], nuvem: Option<u32>, dia: Option<Data>, pagina: usize) -> String {
    let base = url_busca(colecao, c, nuvem, dia, pagina).replacen("granules.json", &format!("granules.{formato}"), 1);
    base.replacen(&format!("page_size={POR_PAGINA}"), &format!("page_size={}", por_pagina(formato)), 1)
}

/// O começo do nome das cenas da coleção, até o instante: `EMIT_L2B_FRCOV_002_`.
pub fn prefixo(colecao: (&str, &str)) -> String {
    format!("EMIT_L2B_{}_{}_", colecao.0.trim_start_matches("EMITL2B"), colecao.1)
}

/// Quantas cenas uma página da lista tem: as linhas do CSV com o `prefixo`, ou os lugares do KML.
pub fn quantas(formato: &str, texto: &str, prefixo: &str) -> usize {
    match formato {
        "csv" => crate::emit::linhas(texto).filter(|l| l.starts_with(prefixo)).count(),
        _ => texto.matches("<Placemark>").count(),
    }
}

/// As listas de uma versão: as páginas do CSV (com o limite de nuvem) e as do KML (na versão mais
/// nova, sem ele).
pub struct Listas<'a> {
    pub colecao: (&'static str, &'static str),
    pub csv: Vec<&'a str>,
    pub kml: Vec<&'a str>,
}

/// A data e a hora de um instante `aaaammddhhmmss`.
fn do_instante(q: u64) -> (Data, String) {
    let d = |div: u64, m: u64| (q / div) % m;
    let data = Data { ano: (q / 10_000_000_000) as i64, mes: d(100_000_000, 100) as u32, dia: d(1_000_000, 100) as u32 };
    (data, format!("{:02}:{:02}", d(10_000, 100), d(100, 100)))
}

/// O contorno do KML (`lon,lat lon,lat …`) como um anel.
fn anel_do_kml(contorno: &str) -> Vec<(f64, f64)> {
    contorno
        .split_ascii_whitespace()
        .filter_map(|p| {
            let mut q = p.split(',');
            Some((q.next()?.parse().ok()?, q.next()?.parse().ok()?))
        })
        .collect()
}

/// A pasta dos arquivos da cena numa linha do CSV: `lp-prod-protected/EMITL2BFRCOV.002` (a V001
/// da cobertura fica em `lp-prod-public`).
fn pasta(linha: &str) -> Option<&str> {
    let k = linha.find("/lp-prod-")? + 1;
    let fim = linha[k..].find("/EMIT_L2B_")?;
    Some(&linha[k..k + fim])
}

/// As cenas das listas de cada versão (`versoes`, da nova para a velha): uma cena cujo instante uma
/// versão mais nova tem (no KML dela, sem limite de nuvem) não entra.
pub fn cenas_das_listas(versoes: &[Listas]) -> Vec<Cena> {
    let mut lista: Vec<Cena> = Vec::new();
    let mut novas: Vec<Vec<(u64, &str)>> = Vec::new();
    for v in versoes {
        let pre = prefixo(v.colecao);
        let placas = crate::emit::placas_em(&v.kml, pre.len());
        let versao = v.colecao.1.parse::<u32>().unwrap_or(0);
        let mut vistos = vec![false; placas.len()];
        for t in &v.csv {
            for linha in crate::emit::linhas(t).filter(|l| l.starts_with(&pre)) {
                let Some((nome, nuvem)) = crate::emit::da_linha(linha) else { continue };
                let Some(quando) = crate::emit::instante_em(nome, pre.len()) else { continue };
                let Some(i) = crate::emit::lugar(&placas, quando) else { continue };
                if std::mem::replace(&mut vistos[i], true) || novas.iter().any(|p| crate::emit::lugar(p, quando).is_some()) {
                    continue;
                }
                let Some(pasta) = pasta(linha) else { continue };
                let (data, hora) = do_instante(quando);
                lista.push(Cena {
                    titulo: nome.to_string(),
                    versao,
                    instante: quando,
                    data,
                    hora,
                    nuvem: f64::from(nuvem),
                    aneis: vec![anel_do_kml(placas[i].1)],
                    arquivos: Vec::new(),
                    pasta: pasta.to_string(),
                });
            }
        }
        novas.push(placas);
    }
    lista
}

/// Uma cena do catálogo.
#[derive(Clone, Debug, PartialEq)]
pub struct Cena {
    /// O nome da cena (o `title` do CMR).
    pub titulo: String,
    /// A versão (2, 3…).
    pub versao: u32,
    /// O instante inicial, `aaaammddhhmmss`, o mesmo em todas as versões.
    pub instante: u64,
    pub data: Data,
    /// A hora UTC, `hh:mm`.
    pub hora: String,
    /// A nuvem da cena inteira, em % (0 sem o dado).
    pub nuvem: f64,
    /// Os anéis do contorno, em (longitude, latitude).
    pub aneis: Vec<Vec<(f64, f64)>>,
    /// Os endereços dos arquivos (https), quando vêm no JSON (as plumas).
    pub arquivos: Vec<String>,
    /// A pasta dos arquivos no LP DAAC, quando vem do CSV ([`cenas_das_listas`]).
    pub pasta: String,
}

impl Cena {
    /// O endereço do GeoTIFF de meio de nome `meio` (`FRCOVPV`, `CH4ENH`…). O `_` depois do meio
    /// separa o `FRCOVPV` do `FRCOVPVUNC`, e o `CH4ENH` do `CH4ENHD1`. Das listas, ele sai do nome da
    /// cena com o meio no lugar do produto (`EMIT_L2B_FRCOV_002_…` dá `EMIT_L2B_FRCOVPV_002_….tif`),
    /// na pasta dela.
    pub fn arquivo(&self, meio: &str) -> Option<String> {
        if self.arquivos.is_empty() && !self.pasta.is_empty() {
            let produto = self.titulo.split('_').nth(2)?;
            let nome = self.titulo.replacen(&format!("_{produto}_"), &format!("_{meio}_"), 1);
            return Some(format!("https://data.lpdaac.earthdatacloud.nasa.gov/{}/{}/{nome}.tif", self.pasta, self.titulo));
        }
        let marca = format!("/EMIT_L2B_{meio}_");
        self.arquivos.iter().find(|u| u.contains(&marca) && u.ends_with(".tif")).cloned()
    }

    /// O endereço do JSON de metadados da pluma (com a taxa de emissão).
    pub fn metadados(&self) -> Option<&str> {
        self.arquivos.iter().map(String::as_str).find(|u| u.contains("/EMIT_L2B_CH4PLMMETA_") && u.ends_with(".json"))
    }

    /// "dd/mm/aaaa hh:mm", para os textos.
    pub fn rotulo(&self) -> String {
        format!("{} {}", self.data.texto(), self.hora)
    }
}

/// O instante e a data de um `time_start` do CMR (`2024-07-04T12:27:14.000Z`).
fn instante(t: &str) -> Option<(u64, Data, String)> {
    let b = t.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| t.get(r)?.parse::<u64>().ok();
    let (ano, mes, dia, h, m, s) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    let data = Data { ano: ano as i64, mes: mes as u32, dia: dia as u32 };
    let v = ((((ano * 100 + mes) * 100 + dia) * 100 + h) * 100 + m) * 100 + s;
    Some((v, data, format!("{h:02}:{m:02}")))
}

/// Os anéis de um polígono do CMR: um texto `lat lon lat lon …` por anel.
fn aneis(p: &Value) -> Vec<Vec<(f64, f64)>> {
    p.as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let n: Vec<f64> = a.as_str()?.split_ascii_whitespace().map(str::parse).collect::<Result<_, _>>().ok()?;
            let anel: Vec<(f64, f64)> = n.as_chunks::<2>().0.iter().map(|q| (q[1], q[0])).collect();
            (anel.len() >= 4).then_some(anel)
        })
        .collect()
}

/// As cenas das páginas `respostas` (cada uma com a versão da coleção), as das versões novas antes:
/// uma cena que já veio numa versão nova (o mesmo instante) não entra de novo.
pub fn cenas(respostas: &[(u32, &Value)]) -> Vec<Cena> {
    let mut lista: Vec<Cena> = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for (versao, r) in respostas {
        for e in r["feed"]["entry"].as_array().into_iter().flatten() {
            let (Some(titulo), Some((quando, data, hora))) = (e["title"].as_str(), e["time_start"].as_str().and_then(instante)) else {
                continue;
            };
            // As plumas do mesmo instante são outras (o fim do nome diz qual): a chave é o nome.
            let chave = if titulo.contains("_CH4PLM_") { quando ^ hash(titulo) } else { quando };
            if !vistos.insert(chave) {
                continue;
            }
            let poligonos = e["polygons"].as_array().into_iter().flatten().flat_map(aneis).collect();
            let arquivos = e["links"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|l| l["href"].as_str())
                .filter(|h| h.starts_with("https://") && (h.ends_with(".tif") || h.ends_with(".json")) && !h.ends_with(".cmr.json"))
                .map(str::to_string)
                .collect();
            let nuvem = e["cloud_cover"].as_str().and_then(|t| t.parse::<f64>().ok()).or_else(|| e["cloud_cover"].as_f64()).unwrap_or(0.0);
            lista.push(Cena {
                titulo: titulo.to_string(),
                versao: *versao,
                instante: quando,
                data,
                hora,
                nuvem,
                aneis: poligonos,
                arquivos,
                pasta: String::new(),
            });
        }
    }
    lista
}

/// Um número do texto `t` (FNV-1a), para separar as plumas do mesmo instante.
fn hash(t: &str) -> u64 {
    t.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

/// Se o ponto `p` (longitude, latitude) está dentro dos anéis `aneis` (par-ímpar: um buraco tira).
pub fn dentro(p: (f64, f64), aneis: &[Vec<(f64, f64)>]) -> bool {
    let mut d = false;
    for anel in aneis {
        for s in anel.windows(2) {
            let ((xa, ya), (xb, yb)) = (s[0], s[1]);
            if (ya > p.1) != (yb > p.1) && p.0 < xa + (p.1 - ya) * (xb - xa) / (yb - ya) {
                d = !d;
            }
        }
    }
    d
}

/// Os anéis dos polígonos de um GeoJSON (a área simplificada), em (longitude, latitude).
pub fn aneis_da_area(fc: &Value) -> Vec<Vec<Vec<(f64, f64)>>> {
    let anel = |a: &Value| -> Vec<(f64, f64)> {
        a.as_array().into_iter().flatten().filter_map(|q| Some((q[0].as_f64()?, q[1].as_f64()?))).collect()
    };
    let mut poligonos = Vec::new();
    for g in fc["features"].as_array().into_iter().flatten().map(|f| &f["geometry"]) {
        let partes = g["coordinates"].as_array().into_iter().flatten();
        match g["type"].as_str() {
            Some("Polygon") => poligonos.push(partes.map(anel).collect()),
            Some("MultiPolygon") => poligonos.extend(partes.map(|p| p.as_array().into_iter().flatten().map(anel).collect())),
            _ => {}
        }
    }
    poligonos
}

/// Os pontos de uma malha de [`MALHA`] × [`MALHA`] no retângulo `c` que caem dentro da área
/// (`poligonos`); numa área que nenhum pega, o centro do retângulo.
pub fn pontos_da_area(poligonos: &[Vec<Vec<(f64, f64)>>], c: [f64; 4]) -> Vec<(f64, f64)> {
    let passo = |a: f64, b: f64, i: usize| a + (b - a) * (i as f64 + 0.5) / MALHA as f64;
    let mut v: Vec<(f64, f64)> = (0..MALHA)
        .flat_map(|i| (0..MALHA).map(move |j| (passo(c[0], c[2], i), passo(c[1], c[3], j))))
        .filter(|p| poligonos.is_empty() || poligonos.iter().any(|a| dentro(*p, a)))
        .collect();
    if v.is_empty() {
        v.push(((c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0));
    }
    v
}

/// As cenas de um dia.
#[derive(Clone, Debug, PartialEq)]
pub struct Passagem {
    pub data: Data,
    /// As cenas do dia que tocam a área (os índices na lista das cenas), da menos nublada para a mais.
    pub cenas: Vec<usize>,
    /// A média da nuvem dessas cenas, em %.
    pub nuvem: f64,
    /// A parte da área que elas cobrem, de 0 a 1.
    pub cobertura: f64,
    /// Se alguma das cenas é de uma versão anterior do produto (a V001 da cobertura, a V002 do realce).
    pub velha: bool,
}

/// As passagens das `cenas` sobre a área dos `pontos` ([`pontos_da_area`]): as cenas de cada dia que
/// cobrem ao menos um dos pontos; um dia sem nenhuma fica de fora.
pub fn passagens(cenas: &[Cena], pontos: &[(f64, f64)]) -> Vec<Passagem> {
    let mut dias: Vec<Data> = cenas.iter().map(|c| c.data).collect();
    dias.sort_unstable();
    dias.dedup();
    let nova = cenas.iter().map(|c| c.versao).max().unwrap_or(0);
    let mut v = Vec::new();
    for d in dias {
        let mut do_dia: Vec<usize> = (0..cenas.len()).filter(|&i| cenas[i].data == d).collect();
        let cobre = |i: usize, p: (f64, f64)| dentro(p, &cenas[i].aneis);
        do_dia.retain(|&i| pontos.iter().any(|p| cobre(i, *p)));
        if do_dia.is_empty() {
            continue;
        }
        do_dia.sort_by(|a, b| cenas[*a].nuvem.total_cmp(&cenas[*b].nuvem).then(cenas[*b].instante.cmp(&cenas[*a].instante)));
        let cobertos = pontos.iter().filter(|p| do_dia.iter().any(|&i| cobre(i, **p))).count();
        let nuvem = do_dia.iter().map(|&i| cenas[i].nuvem).sum::<f64>() / do_dia.len() as f64;
        let velha = do_dia.iter().any(|&i| cenas[i].versao < nova);
        v.push(Passagem { data: d, cenas: do_dia, nuvem, cobertura: cobertos as f64 / pontos.len() as f64, velha });
    }
    v
}

/// A passagem escolhida: a do dia `dia`, se dado; senão, das que cobrem [`COBRE`] da área, a menos
/// nublada, em faixas de [`FAIXA_DE_NUVEM`]%; na mesma faixa, a da versão nova do produto (a V002 da
/// cobertura refez a máscara e o modelo) e depois a mais recente. Se nenhuma cobre, a que cobre mais.
pub fn escolher(passagens: &[Passagem], dia: Option<Data>) -> Option<&Passagem> {
    if let Some(d) = dia {
        return passagens.iter().find(|p| p.data == d);
    }
    let chave = |p: &&Passagem| ((p.nuvem / FAIXA_DE_NUVEM).floor() as i64, p.velha, std::cmp::Reverse(p.data));
    let cobrem: Vec<&Passagem> = passagens.iter().filter(|p| p.cobertura >= COBRE).collect();
    if !cobrem.is_empty() {
        return cobrem.into_iter().min_by_key(chave);
    }
    passagens.iter().max_by(|a, b| a.cobertura.total_cmp(&b.cobertura).then(b.nuvem.total_cmp(&a.nuvem)))
}

/// O limite de nuvem das outras passagens que o aviso lista, em %.
pub const NUVEM_LIMPA: f64 = 20.0;

/// As outras passagens boas, para o aviso: até `n` das que cobrem a área com até [`NUVEM_LIMPA`]% de
/// nuvem, as menos nubladas.
pub fn outras(passagens: &[Passagem], escolhida: Data, n: usize) -> Vec<String> {
    let mut v: Vec<&Passagem> =
        passagens.iter().filter(|p| p.cobertura >= COBRE && p.nuvem <= NUVEM_LIMPA && p.data != escolhida).collect();
    v.sort_by(|a, b| a.nuvem.total_cmp(&b.nuvem).then(b.data.cmp(&a.data)));
    v.into_iter().take(n).map(|p| format!("{} ({:.0}% de nuvem)", p.data.texto(), p.nuvem)).collect()
}

/// As plumas como um GeoJSON: o contorno de cada uma, com a data, a hora, o nome e os endereços.
pub fn camada_das_plumas(cenas: &[Cena]) -> Value {
    let feicoes: Vec<Value> = cenas
        .iter()
        .filter(|c| !c.aneis.is_empty())
        .map(|c| {
            let aneis: Vec<Vec<[f64; 2]>> = c.aneis.iter().map(|a| a.iter().map(|p| [p.0, p.1]).collect()).collect();
            json!({
                "type": "Feature",
                "geometry": {"type": "Polygon", "coordinates": aneis},
                "properties": {
                    "pluma": c.titulo, "data": c.data.iso(), "hora_utc": c.hora, "ano": c.data.ano,
                    "arquivo": c.arquivo("CH4PLM").unwrap_or_default(), "metadados": c.metadados().unwrap_or_default(),
                },
            })
        })
        .collect();
    json!({"type": "FeatureCollection", "features": feicoes})
}

/// Quantas cenas da Tanager cruzam o retângulo `c`, pelas coleções do catálogo da Planet (`cols`):
/// cada uma diz o retângulo de cada cena no `extent.spatial.bbox`, depois do da coleção inteira. E os
/// nomes das coleções que têm alguma.
pub fn cenas_da_tanager(cols: &[Value], c: [f64; 4]) -> (u64, Vec<String>) {
    let mut n = 0;
    let mut nomes = Vec::new();
    for col in cols {
        let caixas = col["extent"]["spatial"]["bbox"].as_array().map(Vec::as_slice).unwrap_or_default();
        let k = caixas
            .iter()
            .skip(1)
            .filter_map(|b| Some([b[0].as_f64()?, b[1].as_f64()?, b[2].as_f64()?, b[3].as_f64()?]))
            .filter(|b| b[0] < c[2] && b[2] > c[0] && b[1] < c[3] && b[3] > c[1])
            .count() as u64;
        if k > 0 {
            n += k;
            nomes.push(col["title"].as_str().or_else(|| col["id"].as_str()).unwrap_or("?").to_string());
        }
    }
    (n, nomes)
}

/// A data de um texto da janela ou do script (dd/mm/aaaa), conferida contra o começo do EMIT.
pub fn conferir_dia(t: &str) -> Result<Data, String> {
    let d = Data::ler(t).ok_or(format!("data '{t}': use dia/mês/ano, como 04/07/2024"))?;
    if d < INICIO {
        return Err(format!("o EMIT começou em {}: escolha uma data depois dela", INICIO.texto()));
    }
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cena(titulo: &str, t: &str, nuvem: &str, poligono: &str, arquivos: &[&str]) -> Value {
        let links: Vec<Value> = arquivos.iter().map(|a| json!({"href": a, "rel": "http://esipfed.org/ns/fedsearch/1.1/data#"})).collect();
        json!({"title": titulo, "time_start": t, "cloud_cover": nuvem, "polygons": [[poligono]], "links": links})
    }

    /// Um quadrado de lado 1° com o canto em (lon, lat), no formato `lat lon` do CMR.
    fn quadrado(lon: f64, lat: f64) -> String {
        let p = [(lon, lat), (lon + 1.0, lat), (lon + 1.0, lat + 1.0), (lon, lat + 1.0), (lon, lat)];
        p.iter().map(|(x, y)| format!("{y} {x}")).collect::<Vec<_>>().join(" ")
    }

    /// Uma página de CSV como a resposta crua a traz (as quebras escapadas), com as cenas
    /// (nome, pasta, nuvem).
    fn csv(cenas: &[(&str, &str, u32)]) -> String {
        let mut t =
            String::from("Granule UR,Producer Granule ID,Start Time,End Time,Online Access URLs,Browse URLs,Cloud Cover,Day/Night,Size\\n");
        for (n, pasta, nuvem) in cenas {
            t.push_str(&format!(
                "{n},,2024-07-04T12:27:02.000Z,2024-07-04T12:27:14.000Z,\\\"https://data.lpdaac.earthdatacloud.nasa.gov/{pasta}/{n}/x.tif\\\",\\\"https://d/{n}.png\\\",{nuvem},DAY,120.6\\n"
            ));
        }
        t
    }

    /// Uma página de KML com o contorno (um quadrado de 1°) de cada nome.
    fn kml(nomes: &[&str]) -> String {
        let mut t = String::from("<?xml version=\\\"1.0\\\"?><kml><Document>");
        for n in nomes {
            t.push_str(&format!(
                "<Placemark><name>{n}</name><styleUrl>#geodetic_style</styleUrl><Polygon><tessellate>1</tessellate><outerBoundaryIs><LinearRing><coordinates>-43.0,-21.0 -42.0,-21.0 -42.0,-20.0 -43.0,-20.0 -43.0,-21.0</coordinates></LinearRing></outerBoundaryIs></Polygon></Placemark>"
            ));
        }
        t.push_str("</Document></kml>");
        t
    }

    #[test]
    fn as_listas_csv_e_kml_e_a_versao_nova_mesmo_nublada() {
        let (a2, b2) = ("EMIT_L2B_FRCOV_002_20240704T122714", "EMIT_L2B_FRCOV_002_20240912T181913");
        let (a1, c1) = ("EMIT_L2B_FRCOV_001_20240704T122714_2418608_052", "EMIT_L2B_FRCOV_001_20251120T143026_2532409_037");
        let p2 = "lp-prod-protected/EMITL2BFRCOV.002";
        let p1 = "lp-prod-public/EMITL2BFRCOV.001";
        // A V002 tem a cena A com 70% de nuvem: fora do CSV (limite de 60%), mas no KML sem limite.
        let (csv2, kml2) = (csv(&[(b2, p2, 10)]), kml(&[a2, b2]));
        // A V001 dá a mesma cena A com 50%: não entra, porque a V002 a tem.
        let (csv1, kml1) = (csv(&[(a1, p1, 50), (c1, p1, 5)]), kml(&[a1, c1]));
        let l = cenas_das_listas(&[
            Listas { colecao: ("EMITL2BFRCOV", "002"), csv: vec![&csv2], kml: vec![&kml2] },
            Listas { colecao: ("EMITL2BFRCOV", "001"), csv: vec![&csv1], kml: vec![&kml1] },
        ]);
        let nomes: Vec<&str> = l.iter().map(|c| c.titulo.as_str()).collect();
        assert_eq!(nomes, [b2, c1]);
        assert_eq!((l[0].versao, l[0].nuvem, l[0].hora.as_str()), (2, 10.0, "18:19"));
        assert_eq!(l[1].data, Data { ano: 2025, mes: 11, dia: 20 });
        assert_eq!(l[0].aneis[0][1], (-42.0, -21.0));
        assert_eq!(
            l[0].arquivo("FRCOVBARE").as_deref(),
            Some(
                "https://data.lpdaac.earthdatacloud.nasa.gov/lp-prod-protected/EMITL2BFRCOV.002/EMIT_L2B_FRCOV_002_20240912T181913/EMIT_L2B_FRCOVBARE_002_20240912T181913.tif"
            )
        );
        assert_eq!(
            l[1].arquivo("FRCOVQC").as_deref(),
            Some(
                "https://data.lpdaac.earthdatacloud.nasa.gov/lp-prod-public/EMITL2BFRCOV.001/EMIT_L2B_FRCOV_001_20251120T143026_2532409_037/EMIT_L2B_FRCOVQC_001_20251120T143026_2532409_037.tif"
            )
        );
        assert_eq!(quantas("csv", &csv1, &prefixo(("EMITL2BFRCOV", "001"))), 2);
        assert_eq!(quantas("kml", &kml2, ""), 2);
        // O realce: o meio é o próprio produto.
        let r = Cena {
            titulo: "EMIT_L2B_CH4ENH_003_20240201T110845".into(),
            pasta: "lp-prod-protected/EMITL2BCH4ENH.003".into(),
            ..l[0].clone()
        };
        assert!(
            r.arquivo("CH4ENH")
                .is_some_and(|u| u.ends_with("/EMIT_L2B_CH4ENH_003_20240201T110845/EMIT_L2B_CH4ENH_003_20240201T110845.tif"))
        );
        assert!(url_lista(("EMITL2BFRCOV", "002"), "csv", [-43.0, -21.0, -42.5, -20.5], Some(60), None, 1).contains("granules.csv?"));
        assert!(url_lista(("EMITL2BFRCOV", "002"), "kml", [0.0; 4], None, None, 1).contains("page_size=2000"));
    }

    #[test]
    fn a_busca_pede_o_retangulo_a_nuvem_e_o_dia() {
        let u = url_busca(("EMITL2BFRCOV", "002"), [-43.0, -21.0, -42.5, -20.5], Some(60), Some(Data { ano: 2024, mes: 7, dia: 4 }), 2);
        assert!(u.starts_with("https://cmr.earthdata.nasa.gov/search/granules.json?short_name=EMITL2BFRCOV&version=002&bounding_box=-43.0000,-21.0000,-42.5000,-20.5000"));
        assert!(u.contains("&page_num=2") && u.contains("&cloud_cover=0,60"));
        assert!(u.ends_with("&temporal=2024-07-04T00:00:00Z,2024-07-04T23:59:59Z"));
        assert!(!url_busca(("EMITL2BCH4PLM", "002"), [0.0; 4], None, None, 1).contains("cloud_cover"));
    }

    #[test]
    fn a_versao_nova_vale_e_os_arquivos_saem_pelo_meio_do_nome() {
        let base = "https://data.lpdaac.earthdatacloud.nasa.gov/lp-prod-protected/EMITL2BFRCOV.002/EMIT_L2B_FRCOV_002_20240704T122714";
        let v2 = json!({"feed": {"entry": [cena("EMIT_L2B_FRCOV_002_20240704T122714", "2024-07-04T12:27:14.000Z", "0", &quadrado(-43.0, -21.0), &[
            &format!("{base}/EMIT_L2B_FRCOVPVUNC_002_20240704T122714.tif"),
            &format!("{base}/EMIT_L2B_FRCOVPV_002_20240704T122714.tif"),
            &format!("{base}/EMIT_L2B_FRCOVQC_002_20240704T122714.tif"),
            &format!("{base}/EMIT_L2B_FRCOV_002_20240704T122714.cmr.json"),
        ])]}});
        let v1 = json!({"feed": {"entry": [
            cena("EMIT_L2B_FRCOV_001_20240704T122714_2418608_052", "2024-07-04T12:27:14.000Z", "0", &quadrado(-43.0, -21.0), &[]),
            cena("EMIT_L2B_FRCOV_001_20251120T143026_2532409_037", "2025-11-20T14:30:26.000Z", "12.5", &quadrado(-43.0, -21.0), &[]),
        ]}});
        let l = cenas(&[(2, &v2), (1, &v1)]);
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].versao, l[0].hora.as_str(), l[0].data), (2, "12:27", Data { ano: 2024, mes: 7, dia: 4 }));
        assert_eq!((l[1].versao, l[1].nuvem), (1, 12.5));
        assert!(l[0].arquivo("FRCOVPV").is_some_and(|u| u.ends_with("/EMIT_L2B_FRCOVPV_002_20240704T122714.tif")));
        assert!(l[0].arquivo("FRCOVQC").is_some() && l[0].arquivo("FRCOVBARE").is_none());
        // O contorno, em longitude e latitude.
        assert_eq!(l[0].aneis[0][1], (-42.0, -21.0));
    }

    #[test]
    fn os_pontos_e_a_cobertura_da_area() {
        let area = json!({"features": [{"geometry": {"type": "Polygon", "coordinates": [[[-43.0, -21.0], [-42.0, -21.0], [-42.0, -20.0], [-43.0, -20.0], [-43.0, -21.0]]]}}]});
        let p = pontos_da_area(&aneis_da_area(&area), [-43.0, -21.0, -41.0, -20.0]);
        // Só a metade oeste do retângulo é área.
        assert!(!p.is_empty() && p.iter().all(|q| q.0 < -42.0));
        // Uma cena cobre a área toda; no outro dia, duas cobrem metade dela cada uma.
        let r = json!({"feed": {"entry": [
            cena("A", "2024-07-04T12:27:14.000Z", "20", &quadrado(-43.0, -21.0), &[]),
            cena("B", "2025-01-02T10:00:00.000Z", "5", &quadrado(-43.5, -21.0), &[]),
            cena("C", "2025-01-02T10:00:12.000Z", "1", &quadrado(-42.5, -21.0), &[]),
            cena("D", "2025-03-03T10:00:00.000Z", "0", &quadrado(-43.9, -21.0), &[]),
        ]}});
        let l = cenas(&[(2, &r)]);
        let ps = passagens(&l, &p);
        assert_eq!(ps.len(), 3);
        assert_eq!(ps[1].cenas, vec![2, 1]);
        assert!(ps[1].cobertura > 0.99 && (ps[1].nuvem - 3.0).abs() < 1e-9);
        // A de 2025 cobre tudo com menos nuvem; a de março, limpa, cobre pouco.
        assert_eq!(escolher(&ps, None).map(|p| p.data), Some(Data { ano: 2025, mes: 1, dia: 2 }));
        assert_eq!(escolher(&ps, Some(Data { ano: 2024, mes: 7, dia: 4 })).map(|p| p.cenas.clone()), Some(vec![0]));
        assert_eq!(outras(&ps, Data { ano: 2025, mes: 1, dia: 2 }, 3), vec!["04/07/2024 (20% de nuvem)".to_string()]);
        // Na mesma faixa de nuvem, a versão nova vence a velha, mesmo mais antiga.
        let v1 = json!({"feed": {"entry": [cena("E", "2025-11-20T14:30:26.000Z", "0", &quadrado(-43.0, -21.0), &[])]}});
        let v2 = json!({"feed": {"entry": [cena("F", "2024-09-12T18:19:13.000Z", "3", &quadrado(-43.0, -21.0), &[])]}});
        let l = cenas(&[(2, &v2), (1, &v1)]);
        let ps = passagens(&l, &p);
        assert!(ps[1].velha && !ps[0].velha);
        assert_eq!(escolher(&ps, None).map(|p| p.data), Some(Data { ano: 2024, mes: 9, dia: 12 }));
    }

    #[test]
    fn os_nomes_das_camadas() {
        let d = Data { ano: 2024, mes: 7, dia: 4 };
        for n in [camada_da_fracao("FRCOVBARE", d), camada_da_incerteza("FRCOVPV", d), camada_das_cores(d)] {
            assert!(eh_da_cobertura(&n), "{n}");
            assert!(!eh_do_metano(&n));
            assert_eq!(data_da_camada(&n), Some("04/07/2024"));
        }
        assert_eq!(camada_da_fracao("FRCOVBARE", d), "BrasilData: Solo exposto, % (EMIT, 04/07/2024)");
        assert!(eh_do_metano(&camada_do_realce(d)) && eh_do_metano(PLUMAS));
        assert!(!eh_da_cobertura("BrasilData: Cenas do EMIT de 2024 com até 30% de nuvem (NASA)"));
        assert_eq!(Fracao::ler(Some("cores")), Ok(Fracao::Cores));
        assert!(Fracao::ler(Some("agua")).is_err());
    }

    #[test]
    fn as_cenas_da_tanager_pelos_retangulos_das_colecoes() {
        let col = |titulo: &str, caixas: Value| json!({"title": titulo, "extent": {"spatial": {"bbox": caixas}}});
        let cols = [
            col("Agriculture", json!([[-70.0, -30.0, 10.0, 50.0], [-55.1, -15.6, -54.9, -15.4], [10.0, 40.0, 10.2, 40.2]])),
            col("Fire", json!([[-55.2, -15.7, -54.8, -15.3]])),
        ];
        assert_eq!(cenas_da_tanager(&cols, [-56.0, -16.0, -54.0, -15.0]), (1, vec!["Agriculture".to_string()]));
        assert_eq!(cenas_da_tanager(&cols, [-43.0, -21.0, -42.0, -20.0]).0, 0);
    }

    #[test]
    fn as_plumas_do_mesmo_instante_ficam_todas() {
        let r = json!({"feed": {"entry": [
            cena("EMIT_L2B_CH4PLM_002_20220831T171742_002194", "2022-08-31T17:17:42.000Z", "", &quadrado(-46.8, -23.4), &["https://x/EMIT_L2B_CH4PLMMETA_002_20220831T171742_002194.json", "https://x/EMIT_L2B_CH4PLM_002_20220831T171742_002194.tif"]),
            cena("EMIT_L2B_CH4PLM_002_20220831T171742_002193", "2022-08-31T17:17:42.000Z", "", &quadrado(-46.8, -23.4), &[]),
        ]}});
        let l = cenas(&[(2, &r)]);
        assert_eq!(l.len(), 2);
        let g = camada_das_plumas(&l);
        assert_eq!(g["features"].as_array().map(Vec::len), Some(2));
        assert_eq!(g["features"][0]["properties"]["metadados"], "https://x/EMIT_L2B_CH4PLMMETA_002_20220831T171742_002194.json");
        assert_eq!(g["features"][0]["properties"]["arquivo"], "https://x/EMIT_L2B_CH4PLM_002_20220831T171742_002194.tif");
    }
}
