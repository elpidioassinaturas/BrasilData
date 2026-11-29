//! O radar do Sentinel-1 em 10 m, corrigido do relevo, do Planetary Computer da Microsoft: a
//! coleção `sentinel-1-rtc` (o GRD da ESA processado pela Catalyst, gama0 em potência linear, COG
//! em UTM com células de 10 m, licença CC-BY 4.0), uma passagem a cada 12 dias desde 2014.
//!
//! - **De onde:** a busca do STAC do Planetary Computer (GET, com `fields` para a resposta caber
//!   folgada no `host.fetch`) lista as cenas que cruzam o retângulo da área, as mais recentes
//!   primeiro. Valem as da órbita e do sentido (ascendente ou descendente) da mais recente: a
//!   mesma visada, para a mediana não misturar encostas iluminadas de lados diferentes.
//! - **Login:** nenhum. Os arquivos ficam no Azure Blob Storage e são lidos com um token anônimo
//!   do serviço de tokens do Planetary Computer, que vale por algumas horas e vai no fim do
//!   endereço ([`assinar`]).
//! - **Os valores:** só a janela da área de cada cena, lida por faixas (`layer.addUrl` com
//!   `bbox`), posta na grade do projeto; a mediana das passagens (`cube.reduce`) tira o granulado
//!   sem borrar as bordas, como no Sentinel-1 Global Backscatter Model da TU Wien, e chega em dB.
//! - **A posição:** o dado vem deslocado para oeste. Medido em 22/11/2026 contra o Sentinel-2 L2A
//!   (VH mediano x NDVI, em oito áreas planas, 17 medidas, S1A, S1C e S1D): de 13 a 33 m a oeste,
//!   mediana de 18 m, e de 7 m ao sul a 8 m ao norte; o controle, Sentinel-2 x Sentinel-2, dá até
//!   1,4 m. Não é desta leitura: o rasterio e o RustGIS leem o arquivo no mesmo lugar (1 m). Não
//!   inverte entre as órbitas na única área com as duas (Cascavel: 33 m na descendente, 25 m na
//!   ascendente), e em Viçosa, de relevo forte, muda ao longo da área. Sem um valor único, nada é
//!   corrigido: o comando e a ficha avisam ([`AVISO_POSICAO`]).

use serde_json::Value;

use crate::datas::Data;
use crate::radar::Pol;

/// A busca de cenas do STAC do Planetary Computer.
const BUSCA: &str = "https://planetarycomputer.microsoft.com/api/stac/v1/search";

/// A coleção.
pub const COLECAO: &str = "sentinel-1-rtc";

/// O pedido do token anônimo que lê os arquivos da coleção.
pub const URL_DO_TOKEN: &str = "https://planetarycomputer.microsoft.com/api/sas/v1/token/sentinel-1-rtc";

/// Quantas cenas a busca devolve (cerca de 1,3 kB cada com os `fields` pedidos).
pub const MAX_BUSCA: usize = 100;

/// Quantas passagens, por padrão, e no máximo.
pub const PASSAGENS: usize = 10;
pub const MAX_PASSAGENS: usize = 30;

/// O lado maior do retângulo da área, em graus, que o comando aceita (cerca de 220 km); a janela
/// de uma área grande vem de uma visão reduzida do arquivo ([`celula_de_leitura`]).
pub const MAX_GRAUS: f64 = 2.0;

/// A rampa, como no Sentinel-1 Global Backscatter Model.
pub const RAMPA: &str = "Viridis";

/// A citação.
pub const CITACAO: &str = "Sentinel-1 Radiometrically Terrain Corrected (RTC), Microsoft Planetary Computer (coleção sentinel-1-rtc), processado pela Catalyst a partir do GRD da ESA. Contém dados Copernicus Sentinel-1 modificados (ESA)";

/// A licença.
pub const LICENCA: &str = "CC-BY 4.0, com citação; dados Copernicus Sentinel de uso livre e gratuito";

/// A escala, em dB, da mediana: os percentis 2 e 98 de Viçosa com 10 passagens (03/08 a
/// 19/11/2026, grade de 10 m), arredondados (VV de −12,5 a −2,8; VH de −17,8 a −9,1).
pub fn escala(p: Pol) -> (f64, f64) {
    match p {
        Pol::Vv => (-13.0, -3.0),
        Pol::Vh => (-18.0, -9.0),
    }
}

/// O aviso da posição, dado depois da camada (o RustGIS corta um aviso em 500 caracteres, e o texto da
/// camada já ocupa quase tudo).
pub const AVISO_POSICAO: &str = "Radar 10 m: a posição deste dado não é exata. Em oito áreas planas do Brasil ele ficou de 13 a 33 m a oeste do Sentinel-2 (mediana de 18 m), e no relevo forte o desvio muda de um lugar para outro. Confira antes de sobrepor a outro dado de 10 m";

/// A chave do arquivo da polarização na cena.
fn chave(p: Pol) -> &'static str {
    match p {
        Pol::Vv => "vv",
        Pol::Vh => "vh",
    }
}

/// A busca das cenas que cruzam o retângulo `c`, as mais recentes primeiro.
pub fn url_busca(c: [f64; 4]) -> String {
    format!(
        "{BUSCA}?collections={COLECAO}&bbox={:.4},{:.4},{:.4},{:.4}&limit={MAX_BUSCA}&sortby=-datetime&fields=id,properties.datetime,properties.sat:relative_orbit,properties.sat:orbit_state,assets.vv.href,assets.vh.href",
        c[0], c[1], c[2], c[3]
    )
}

/// Uma passagem: o dia, a órbita, o sentido e os arquivos da polarização (um por cena; a área
/// pode cair em duas cenas seguidas da mesma passagem).
#[derive(Clone, Debug, PartialEq)]
pub struct Passagem {
    pub data: Data,
    pub orbita: u64,
    pub sentido: String,
    pub arquivos: Vec<String>,
}

/// As `n` passagens mais recentes da resposta da busca `r`, na polarização `p`, todas da órbita e
/// do sentido da cena mais recente; da mais nova para a mais velha.
pub fn passagens(r: &Value, p: Pol, n: usize) -> Vec<Passagem> {
    let cenas = cenas_da_resposta(r, p);
    let Some((_, orbita, sentido, _)) = cenas.first().cloned() else { return Vec::new() };
    agrupar(cenas, orbita, &sentido, n)
}

/// Todas as passagens da resposta `r` na órbita `orbita` e no sentido `sentido`, na polarização
/// `p`; da mais nova para a mais velha.
pub fn passagens_na_orbita(r: &Value, p: Pol, orbita: u64, sentido: &str) -> Vec<Passagem> {
    agrupar(cenas_da_resposta(r, p), orbita, sentido, usize::MAX)
}

/// Todas as passagens da resposta `r` na polarização `p`, de todas as órbitas e dos dois
/// sentidos, da mais nova para a mais velha; as cenas do mesmo dia numa passagem. Serve ao RVI:
/// uma razão entre o VH e o VV da mesma cena, que quase não sente a geometria da visada.
pub fn passagens_de_todas_as_orbitas(r: &Value, p: Pol) -> Vec<Passagem> {
    let mut saida: Vec<Passagem> = Vec::new();
    for (quando, o, s, href) in cenas_da_resposta(r, p) {
        let Some(data) = data_iso(&quando) else { continue };
        match saida.last_mut() {
            Some(u) if u.data == data => {
                if !u.arquivos.contains(&href) {
                    u.arquivos.push(href);
                }
            }
            _ => saida.push(Passagem { data, orbita: o, sentido: s, arquivos: vec![href] }),
        }
    }
    saida
}

/// O nome da mediana de `n` passagens de todas as órbitas (o RVI do radar em 3 meses).
pub fn nome_da_camada_de_todas(p: Pol, n: usize, de: Data, ate: Data) -> String {
    format!(
        "{}Radar {} 10 m, mediana de {n} passagens de todas as órbitas (Sentinel-1, {} a {})",
        crate::PREFIXO,
        p.sigla(),
        de.texto(),
        ate.texto()
    )
}

/// As cenas da resposta da busca `r` que têm o arquivo da polarização `p`: (quando, órbita,
/// sentido, arquivo), as mais recentes primeiro.
fn cenas_da_resposta(r: &Value, p: Pol) -> Vec<(String, u64, String, String)> {
    let mut cenas: Vec<(String, u64, String, String)> = r["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let quando = f["properties"]["datetime"].as_str()?.to_string();
            let orbita = f["properties"]["sat:relative_orbit"].as_u64()?;
            let sentido = f["properties"]["sat:orbit_state"].as_str()?.to_string();
            let href = f["assets"][chave(p)]["href"].as_str()?.to_string();
            Some((quando, orbita, sentido, href))
        })
        .collect();
    // As mais recentes primeiro (a busca já pede assim; aqui, por garantia).
    cenas.sort_by(|a, b| b.0.cmp(&a.0));
    cenas
}

/// As `n` passagens mais recentes das `cenas` da órbita `orbita` e do sentido `sentido`: as cenas
/// do mesmo dia juntas numa passagem.
fn agrupar(cenas: Vec<(String, u64, String, String)>, orbita: u64, sentido: &str, n: usize) -> Vec<Passagem> {
    let mut saida: Vec<Passagem> = Vec::new();
    for (quando, o, s, href) in cenas {
        if o != orbita || s != sentido {
            continue;
        }
        let Some(data) = data_iso(&quando) else { continue };
        match saida.last_mut() {
            Some(ultima) if ultima.data == data => {
                if !ultima.arquivos.contains(&href) {
                    ultima.arquivos.push(href);
                }
            }
            _ => {
                if saida.len() == n {
                    break;
                }
                saida.push(Passagem { data, orbita, sentido: sentido.to_string(), arquivos: vec![href] });
            }
        }
    }
    saida
}

/// A data de "aaaa-mm-ddT…".
fn data_iso(t: &str) -> Option<Data> {
    let d = t.get(..10)?;
    let mut p = d.split('-');
    let (ano, mes, dia) = (p.next()?, p.next()?, p.next()?);
    Data::ler(&format!("{dia}/{mes}/{ano}"))
}

/// O token da resposta do serviço de tokens.
pub fn token(r: &Value) -> Option<String> {
    r["token"].as_str().map(str::trim).filter(|t| !t.is_empty() && !t.contains(char::is_whitespace)).map(String::from)
}

/// O endereço de um arquivo com o token no fim (um endereço que já traga um `?` fica como está).
pub fn assinar(href: &str, token: &str) -> String {
    if href.contains('?') { href.to_string() } else { format!("{href}?{token}") }
}

/// A célula da leitura das janelas, em metros: as visões do arquivo vão de 10 m em 10 m dobrando;
/// a mais fina que deixa a janela do retângulo `c` abaixo de 50 milhões de células (o RustGIS lê
/// até 64 milhões de valores) e não é bem mais fina que a grade de `celula` m.
pub fn celula_de_leitura(c: [f64; 4], celula: f64) -> f64 {
    let lat = (c[1] + c[3]) / 2.0;
    let largura = (c[2] - c[0]).abs() * 111_320.0 * lat.to_radians().cos();
    let altura = (c[3] - c[1]).abs() * 110_574.0;
    let minima = (largura * altura / 50.0e6).sqrt();
    let mut l = 10.0;
    while l < minima || l * 2.0 <= celula {
        l *= 2.0;
    }
    l
}

/// O nome da janela de uma cena: a polarização, o dia e qual das cenas da passagem.
pub fn nome_da_janela(p: Pol, d: Data, i: usize) -> String {
    format!("{}radar 10 m {} {} {}", crate::PREFIXO, p.sigla(), d.iso(), i + 1)
}

/// O nome da camada: a polarização, quantas passagens e o período.
pub fn nome_da_camada(p: Pol, n: usize, de: Data, ate: Data) -> String {
    format!("{}Radar {} 10 m, mediana de {n} passagens (Sentinel-1, {} a {})", crate::PREFIXO, p.sigla(), de.texto(), ate.texto())
}

/// O nome da composição colorida feita das camadas VV e VH de nome como o `vv` (o período e as
/// passagens vêm dele).
pub fn nome_da_composicao(vv: &str) -> Option<String> {
    let resto = vv.strip_prefix(crate::PREFIXO)?.strip_prefix("Radar VV 10 m, ")?;
    Some(format!("{}Composição VV, VH, RVI 10 m, {resto}", crate::PREFIXO))
}

/// As escalas do vermelho (VV, em dB), do verde (VH, em dB) e do azul (o RVI) da composição: o VV
/// e o VH entre os percentis 2 e 98 de Viçosa (VV de −12,5 a −2,8; VH de −17,8 a −9,1) e os de
/// uma área de pivôs de João Pinheiro (−16,1 a −5,9; −23,1 a −11,4), com 10 passagens de agosto a
/// novembro de 2026; o RVI, a média ± 2 desvios de Viçosa (0,89 ± 0,20) com 10 passagens de
/// agosto a novembro de 2026.
pub const ESCALAS_DA_COMPOSICAO: [(f64, f64); 3] = [(-15.0, -3.0), (-21.0, -10.0), (0.5, 1.3)];

/// Se uma camada do mapa é desta fonte (para a citação).
pub fn eh_daqui(nome: &str) -> bool {
    eh_dos_3_meses(nome)
        || nome
            .strip_prefix(crate::PREFIXO)
            .is_some_and(|n| (n.starts_with("Radar V") || n.starts_with("Composição VV, VH")) && n.contains(" 10 m, mediana de "))
}

// --- O radar em 3 meses: o comando "radar-3-meses" --------------------------------------------
//
// Uma composição colorida multitemporal: a mediana de cada mês de uma polarização, o 1º mês no
// vermelho, o 2º no verde e o 3º no azul, todos na mesma escala de dB. A cor de um talhão diz
// quando ele teve mais retorno (a lavoura crescida, o solo arado), e o cinza, que não mudou. Os 3
// meses vêm da mesma órbita e do mesmo sentido: órbitas diferentes iluminam as encostas de lados
// opostos, e o relevo viraria cor.

/// O mês mais antigo das cenas da coleção no Planetary Computer.
pub const PRIMEIRO_MES: Data = Data { ano: 2014, mes: 10, dia: 1 };

/// Os meses das predefinições, como (mês, anos antes do ano do último mês): a safra de verão
/// (outubro, dezembro e fevereiro), a safra e a safrinha (novembro, janeiro e abril) e a seca e a
/// chuva (agosto, dezembro e abril).
pub fn meses_da_predefinicao(id: &str) -> Option<[(u32, i64); 3]> {
    match id {
        "safra-verao" => Some([(10, 1), (12, 1), (2, 0)]),
        "safra-safrinha" => Some([(11, 1), (1, 0), (4, 0)]),
        "seca-chuva" => Some([(8, 1), (12, 1), (4, 0)]),
        _ => None,
    }
}

/// As predefinições de meses do radar em 3 meses: as de [`meses_da_predefinicao`] e os 3 últimos
/// meses completos ("ultimos-3", como no script de RVI do Sentinel Hub).
pub const PREDEFINICOES: [&str; 4] = ["safra-verao", "safra-safrinha", "seca-chuva", "ultimos-3"];

/// O mês antes do de `d` (o dia 1).
fn mes_anterior(d: Data) -> Data {
    if d.mes == 1 { Data { ano: d.ano - 1, mes: 12, dia: 1 } } else { Data { ano: d.ano, mes: d.mes - 1, dia: 1 } }
}

/// Os 3 meses (o dia 1 de cada) da predefinição `id`, com o último mês completo antes do mês de
/// `referencia` (a cena mais recente da área).
pub fn meses_antes_de(id: &str, referencia: Data) -> Option<[Data; 3]> {
    if id == "ultimos-3" {
        let c = mes_anterior(referencia);
        let b = mes_anterior(c);
        return Some([mes_anterior(b), b, c]);
    }
    let m = meses_da_predefinicao(id)?;
    let ultimo = m[2].0;
    let ano = if ultimo < referencia.mes { referencia.ano } else { referencia.ano - 1 };
    Some(m.map(|(mes, antes)| Data { ano: ano - antes, mes, dia: 1 }))
}

/// Os 3 meses escritos "mm/aaaa", separados por vírgula, espaço ou "e" ("10/2025, 12/2025 e
/// 02/2026"), em ordem e sem repetir, desde [`PRIMEIRO_MES`] e em até 2 anos.
pub fn ler_meses(texto: &str) -> Result<[Data; 3], String> {
    let mut v = Vec::new();
    for parte in texto.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|p| !p.is_empty() && *p != "e") {
        let (m, a) = parte.split_once('/').ok_or(format!("o mês '{parte}' não é mm/aaaa"))?;
        let (Ok(mes), Ok(ano)) = (m.parse::<u32>(), a.parse::<i64>()) else {
            return Err(format!("o mês '{parte}' não é mm/aaaa"));
        };
        if !(1..=12).contains(&mes) || !(1000..=9999).contains(&ano) {
            return Err(format!("o mês '{parte}' não é mm/aaaa"));
        }
        v.push(Data { ano, mes, dia: 1 });
    }
    let [a, b, c]: [Data; 3] = v.try_into().map_err(|v: Vec<Data>| format!("são 3 meses, e vieram {}", v.len()))?;
    if !(a < b && b < c) {
        return Err("os 3 meses vão em ordem, do mais antigo ao mais recente, sem repetir".into());
    }
    if a < PRIMEIRO_MES {
        return Err(format!("o radar do Planetary Computer começa em {}", texto_do_mes(PRIMEIRO_MES)));
    }
    if (c.ano - a.ano) * 12 + i64::from(c.mes) - i64::from(a.mes) > 24 {
        return Err("os 3 meses cabem em até 2 anos".into());
    }
    Ok([a, b, c])
}

/// O mês como "mm/aaaa".
pub fn texto_do_mes(d: Data) -> String {
    format!("{:02}/{}", d.mes, d.ano)
}

/// O último dia do mês de `d`.
pub fn fim_do_mes(d: Data) -> Data {
    Data { dia: crate::datas::dias_no_mes(d.ano, d.mes), ..d }
}

/// A busca das cenas que cruzam o retângulo `c` no mês de `d`, as mais recentes primeiro, com o
/// contorno de cada cena (para a [`cobertura`]).
pub fn url_busca_do_mes(c: [f64; 4], d: Data) -> String {
    format!("{},geometry&datetime={}T00:00:00Z/{}T23:59:59Z", url_busca(c), d.iso(), fim_do_mes(d).iso())
}

/// Os pontos de amostra da cobertura: uma grade de 20 × 20 no retângulo da área.
const AMOSTRAS: usize = 20;

/// A parte do retângulo `c` (de 0 a 1) que as cenas da resposta `r` da órbita `orbita` e do
/// sentido `sentido` cobrem juntas, pelos contornos delas (`geometry`), numa grade de 20 × 20
/// pontos. A borda da faixa de uma órbita pode cortar a área: a outra órbita a cobre inteira.
pub fn cobertura(r: &Value, orbita: u64, sentido: &str, c: [f64; 4]) -> f64 {
    let aneis: Vec<Vec<[f64; 2]>> = r["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| {
            f["properties"]["sat:relative_orbit"].as_u64() == Some(orbita) && f["properties"]["sat:orbit_state"].as_str() == Some(sentido)
        })
        .flat_map(|f| aneis_do_contorno(&f["geometry"]))
        .collect();
    let mut dentro = 0;
    for i in 0..AMOSTRAS {
        for j in 0..AMOSTRAS {
            let x = c[0] + (c[2] - c[0]) * (i as f64 + 0.5) / AMOSTRAS as f64;
            let y = c[1] + (c[3] - c[1]) * (j as f64 + 0.5) / AMOSTRAS as f64;
            if aneis.iter().any(|a| no_anel(a, x, y)) {
                dentro += 1;
            }
        }
    }
    dentro as f64 / (AMOSTRAS * AMOSTRAS) as f64
}

/// Os anéis externos de um Polygon ou MultiPolygon do GeoJSON.
fn aneis_do_contorno(g: &Value) -> Vec<Vec<[f64; 2]>> {
    let anel = |a: &Value| -> Vec<[f64; 2]> {
        a.as_array().into_iter().flatten().filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?])).collect()
    };
    match g["type"].as_str() {
        Some("Polygon") => g["coordinates"].get(0).map(anel).into_iter().collect(),
        Some("MultiPolygon") => g["coordinates"].as_array().into_iter().flatten().filter_map(|p| p.get(0).map(anel)).collect(),
        _ => Vec::new(),
    }
}

/// Se o ponto (`x`, `y`) cai dentro do anel `a` (o raio par-ímpar).
fn no_anel(a: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut dentro = false;
    let n = a.len();
    for i in 0..n {
        let (p, q) = (a[i], a[(i + n - 1) % n]);
        if (p[1] > y) != (q[1] > y) && x < (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]) + p[0] {
            dentro = !dentro;
        }
    }
    dentro
}

/// A órbita e o sentido dos 3 meses, pelas respostas das buscas de cada mês, e a parte do
/// retângulo `c` que ela cobre no mês de menor cobertura: entre as que têm passagem nos 3, a que
/// mais cobre a área (em pontos percentuais), depois a de mais passagens no mês mais pobre, a de
/// mais passagens no todo e a da cena mais recente. `None` quando nenhuma passa nos 3 meses.
pub fn orbita_dos_meses(respostas: &[Value], p: Pol, c: [f64; 4]) -> Option<(u64, String, f64)> {
    let mut candidatas: Vec<(u64, String, String)> = Vec::new();
    for r in respostas {
        for (quando, o, s, _) in cenas_da_resposta(r, p) {
            match candidatas.iter_mut().find(|(co, cs, _)| *co == o && *cs == s) {
                Some(c) if quando > c.2 => c.2 = quando,
                Some(_) => {}
                None => candidatas.push((o, s, quando)),
            }
        }
    }
    candidatas
        .into_iter()
        .filter_map(|(o, s, ultima)| {
            let por_mes: Vec<usize> = respostas.iter().map(|r| passagens_na_orbita(r, p, o, &s).len()).collect();
            let menor = *por_mes.iter().min()?;
            let cobre = respostas.iter().map(|r| cobertura(r, o, &s, c)).fold(1.0_f64, f64::min);
            let pontos = (cobre * 100.0).round() as u32;
            (menor > 0).then(|| ((pontos, menor, por_mes.iter().sum::<usize>(), ultima), o, s, cobre))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, o, s, cobre)| (o, s, cobre))
}

/// O que cada cor do radar em 3 meses mostra: o retroespalhamento de uma polarização, em dB, ou
/// o índice de vegetação do radar (RVI = 4·VH / (VV + VH), na potência linear), que, por ser uma
/// razão, sofre bem menos com a chuva e a umidade do solo (elas sobem o VV e o VH juntos).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    Pol(Pol),
    Rvi,
}

impl Medida {
    /// "VV", "VH" ou "RVI".
    pub fn sigla(self) -> &'static str {
        match self {
            Medida::Pol(p) => p.sigla(),
            Medida::Rvi => "RVI",
        }
    }

    /// As polarizações que ela lê.
    pub fn polarizacoes(self) -> Vec<Pol> {
        match self {
            Medida::Pol(p) => vec![p],
            Medida::Rvi => vec![Pol::Vv, Pol::Vh],
        }
    }
}

/// A expressão da Raster Calculator do RVI de um mês, das medianas em dB do VV (`vv`) e do VH
/// (`vh`): 4·VH / (VV + VH) na potência linear é 4 / (1 + 10^((VV − VH) / 10)).
pub fn expressao_do_rvi(vv: &str, vh: &str) -> String {
    format!("4 / (1 + 10 ^ ((\"{vv}\" - \"{vh}\") / 10))")
}

/// O nome da composição: "BrasilData: Composição do radar VH em 3 meses (Sentinel-1, 10/2025,
/// 12/2025 e 02/2026)".
pub fn nome_dos_3_meses(p: Medida, m: [Data; 3]) -> String {
    format!(
        "{}Composição do radar {} em 3 meses (Sentinel-1, {}, {} e {})",
        crate::PREFIXO,
        p.sigla(),
        texto_do_mes(m[0]),
        texto_do_mes(m[1]),
        texto_do_mes(m[2])
    )
}

/// Se a camada é uma composição do radar em 3 meses.
pub fn eh_dos_3_meses(nome: &str) -> bool {
    nome.strip_prefix(crate::PREFIXO).is_some_and(|n| n.starts_with("Composição do radar ") && n.contains(" em 3 meses (Sentinel-1, "))
}

/// Os meses da composição de nome `nome`, como "mm/aaaa", e a polarização.
pub fn meses_do_nome(nome: &str) -> Option<(&str, [&str; 3])> {
    let n = nome.strip_prefix(crate::PREFIXO)?.strip_prefix("Composição do radar ")?;
    let (pol, resto) = n.split_once(" em 3 meses (Sentinel-1, ")?;
    let resto = resto.strip_suffix(')')?;
    let (a, resto) = resto.split_once(", ")?;
    let (b, c) = resto.split_once(" e ")?;
    Some((pol, [a, b, c]))
}

/// O filtro sigma de Lee da mediana de cada mês, no dB, antes de juntar as cores: a janela (em
/// células) e o sigma, em dB. Com 2 a 4 passagens, a mediana ainda tem granulado; no dB, o filtro
/// só mistura vizinhos parecidos e guarda as bordas dos talhões (como no NISAR).
pub const LEE_DOS_3_MESES: (u32, f64) = (7, 3.5);

/// O filtro sigma de Lee do RVI de cada mês: a razão das duas medianas soma o granulado delas
/// (o desvio dentro de um talhão de Cascavel passava de 0,1).
pub const LEE_DO_RVI: (u32, f64) = (7, 0.2);

/// A escala, em dB, dos 3 canais da composição (a mesma nos 3, para o cinza ser "não mudou"):
/// a média ± 2 desvios dos 3 meses num pedaço agrícola de Cascavel (VH de 10/2025, 12/2025 e
/// 02/2026: −14,2 ± 1,2, −13,7 ± 0,9 e −16,4 ± 2,0 dB), arredondada; o VV, uns 6 dB acima. O
/// RVI do mesmo pedaço: 0,77 ± 0,18, 0,66 ± 0,13 e 0,64 ± 0,19. É mais alto que o 0,25 a 0,75 do
/// script de RVI do Sentinel Hub, que lê outro produto (o sigma0 do GRD) e soma 0,2 à média de
/// cada mês.
pub fn escala_dos_3_meses(p: Medida) -> (f64, f64) {
    match p {
        Medida::Pol(Pol::Vv) => (-14.0, -5.0),
        Medida::Pol(Pol::Vh) => (-20.0, -12.0),
        Medida::Rvi => (0.35, 1.05),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tres_meses_predefinicoes_e_leitura() {
        use super::*;
        let d = |ano, mes, dia| Data { ano, mes, dia };
        // A safra de verão antes de 28/11/2026: out/2025, dez/2025 e fev/2026.
        assert_eq!(meses_antes_de("safra-verao", d(2026, 11, 28)), Some([d(2025, 10, 1), d(2025, 12, 1), d(2026, 2, 1)]));
        // Em fevereiro, o fevereiro ainda não acabou: a safra anterior.
        assert_eq!(meses_antes_de("safra-verao", d(2026, 2, 20)), Some([d(2024, 10, 1), d(2024, 12, 1), d(2025, 2, 1)]));
        assert_eq!(meses_antes_de("safra-safrinha", d(2026, 5, 3)), Some([d(2025, 11, 1), d(2026, 1, 1), d(2026, 4, 1)]));
        assert_eq!(meses_antes_de("seca-chuva", d(2026, 11, 28)), Some([d(2025, 8, 1), d(2025, 12, 1), d(2026, 4, 1)]));
        assert_eq!(meses_antes_de("meses", d(2026, 11, 28)), None);
        assert_eq!(meses_antes_de("ultimos-3", d(2026, 11, 28)), Some([d(2026, 8, 1), d(2026, 9, 1), d(2026, 10, 1)]));
        assert_eq!(meses_antes_de("ultimos-3", d(2026, 2, 15)), Some([d(2025, 11, 1), d(2025, 12, 1), d(2026, 1, 1)]));
        assert!(PREDEFINICOES.iter().all(|p| meses_antes_de(p, d(2026, 11, 28)).is_some()));
        assert_eq!(ler_meses("10/2025, 12/2025 e 02/2026"), Ok([d(2025, 10, 1), d(2025, 12, 1), d(2026, 2, 1)]));
        assert_eq!(ler_meses("1/2026 3/2026 5/2026"), Ok([d(2026, 1, 1), d(2026, 3, 1), d(2026, 5, 1)]));
        assert!(ler_meses("10/2025, 12/2025").unwrap_err().contains("3 meses"));
        assert!(ler_meses("12/2025, 10/2025, 02/2026").unwrap_err().contains("ordem"));
        assert!(ler_meses("13/2025, 12/2025, 02/2026").unwrap_err().contains("mm/aaaa"));
        assert!(ler_meses("01/2014, 12/2014, 02/2015").unwrap_err().contains("10/2014"));
        assert!(ler_meses("01/2020, 12/2021, 02/2022").unwrap_err().contains("2 anos"));
        assert_eq!(fim_do_mes(d(2024, 2, 1)), d(2024, 2, 29));
        assert!(
            url_busca_do_mes([-53.5, -25.0, -53.4, -24.9], d(2025, 12, 1)).ends_with("&datetime=2025-12-01T00:00:00Z/2025-12-31T23:59:59Z")
        );
    }

    #[test]
    fn tres_meses_orbita_e_nomes() {
        use super::*;
        // Cada cena cobre o quadrado de -54 a -53 e de -25 a -24 (a área de teste, inteira).
        let cena = |quando: &str, o: u64, s: &str| {
            serde_json::json!({"properties": {"datetime": quando, "sat:relative_orbit": o, "sat:orbit_state": s}, "assets": {"vh": {"href": format!("https://x/{quando}-{o}.tif")}},
                "geometry": {"type": "Polygon", "coordinates": [[[-54.0, -25.0], [-53.0, -25.0], [-53.0, -24.0], [-54.0, -24.0], [-54.0, -25.0]]]}})
        };
        let area = [-53.6, -24.6, -53.4, -24.4];
        let mes = |cenas: Vec<Value>| serde_json::json!({"features": cenas});
        // A órbita 97 tem passagem nos 3 meses; a 163, mais passagens, mas nenhuma no 2º.
        let r = [
            mes(vec![
                cena("2025-10-04T09:00:00Z", 97, "descending"),
                cena("2025-10-10T21:00:00Z", 163, "ascending"),
                cena("2025-10-22T21:00:00Z", 163, "ascending"),
            ]),
            mes(vec![cena("2025-12-03T09:00:00Z", 97, "descending")]),
            mes(vec![
                cena("2026-02-01T09:00:00Z", 97, "descending"),
                cena("2026-02-13T09:00:00Z", 97, "descending"),
                cena("2026-02-20T21:00:00Z", 163, "ascending"),
            ]),
        ];
        assert_eq!(orbita_dos_meses(&r, Pol::Vh, area), Some((97, "descending".to_string(), 1.0)));
        assert_eq!(passagens_na_orbita(&r[2], Pol::Vh, 97, "descending").len(), 2);
        assert_eq!(orbita_dos_meses(&r[1..2], Pol::Vv, area), None);
        // Uma órbita que cobre só a metade oeste da área perde para a que cobre a área inteira,
        // mesmo com mais passagens.
        let metade = |quando: &str| {
            serde_json::json!({"properties": {"datetime": quando, "sat:relative_orbit": 170, "sat:orbit_state": "descending"}, "assets": {"vh": {"href": format!("https://x/{quando}-170.tif")}},
                "geometry": {"type": "MultiPolygon", "coordinates": [[[[-54.0, -25.0], [-53.5, -25.0], [-53.5, -24.0], [-54.0, -24.0], [-54.0, -25.0]]]]}})
        };
        let r2 = [
            mes(vec![metade("2025-10-01T09:00:00Z"), metade("2025-10-13T09:00:00Z"), cena("2025-10-04T21:00:00Z", 163, "ascending")]),
            mes(vec![metade("2025-12-01T09:00:00Z"), metade("2025-12-13T09:00:00Z"), cena("2025-12-04T21:00:00Z", 163, "ascending")]),
            mes(vec![metade("2026-02-01T09:00:00Z"), metade("2026-02-13T09:00:00Z"), cena("2026-02-04T21:00:00Z", 163, "ascending")]),
        ];
        assert_eq!(cobertura(&r2[0], 170, "descending", area), 0.5);
        assert_eq!(orbita_dos_meses(&r2, Pol::Vh, area), Some((163, "ascending".to_string(), 1.0)));
        // Todas as órbitas: as 3 cenas de outubro, em 3 dias.
        let todas = passagens_de_todas_as_orbitas(&r2[0], Pol::Vh);
        assert_eq!(todas.iter().map(|p| p.data.texto()).collect::<Vec<_>>(), ["13/10/2025", "04/10/2025", "01/10/2025"]);
        let out = Data { ano: 2025, mes: 10, dia: 1 };
        let n = nome_da_camada_de_todas(Pol::Vv, 7, out, out);
        assert!(eh_daqui(&n) && n.contains("de todas as órbitas"));
        let d = |ano, mes| Data { ano, mes, dia: 1 };
        let n = nome_dos_3_meses(Medida::Pol(Pol::Vh), [d(2025, 10), d(2025, 12), d(2026, 2)]);
        let rvi = nome_dos_3_meses(Medida::Rvi, [d(2025, 10), d(2025, 12), d(2026, 2)]);
        assert_eq!(rvi, "BrasilData: Composição do radar RVI em 3 meses (Sentinel-1, 10/2025, 12/2025 e 02/2026)");
        assert!(eh_dos_3_meses(&rvi) && eh_daqui(&rvi));
        assert_eq!(meses_do_nome(&rvi).map(|m| m.0), Some("RVI"));
        assert_eq!(Medida::Rvi.polarizacoes(), vec![Pol::Vv, Pol::Vh]);
        assert_eq!(expressao_do_rvi("a", "b"), "4 / (1 + 10 ^ ((\"a\" - \"b\") / 10))");
        assert_eq!(n, "BrasilData: Composição do radar VH em 3 meses (Sentinel-1, 10/2025, 12/2025 e 02/2026)");
        assert!(eh_dos_3_meses(&n) && eh_daqui(&n));
        assert_eq!(meses_do_nome(&n), Some(("VH", ["10/2025", "12/2025", "02/2026"])));
        assert!(!eh_dos_3_meses("BrasilData: Radar VH 10 m, mediana de 3 passagens (Sentinel-1, 04/10/2025 a 28/10/2025)"));
    }

    use super::*;
    use serde_json::json;

    fn cena(quando: &str, orbita: u64, sentido: &str, nome: &str) -> Value {
        json!({"properties": {"datetime": quando, "sat:relative_orbit": orbita, "sat:orbit_state": sentido},
            "assets": {"vv": {"href": format!("https://x.blob.core.windows.net/c/{nome}/iw-vv.rtc.tiff")},
                       "vh": {"href": format!("https://x.blob.core.windows.net/c/{nome}/iw-vh.rtc.tiff")}}})
    }

    #[test]
    fn as_passagens_da_mesma_orbita_juntando_as_cenas_do_dia() {
        let r = json!({"features": [
            cena("2026-11-19T08:21:26Z", 155, "descending", "a"),
            cena("2026-11-19T08:21:01Z", 155, "descending", "b"),
            cena("2026-11-14T21:40:00Z", 148, "ascending", "c"),
            cena("2026-11-07T08:21:26Z", 155, "descending", "d"),
            cena("2026-10-26T08:21:26Z", 155, "descending", "e"),
        ]});
        let p = passagens(&r, Pol::Vv, 2);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].data, Data { ano: 2026, mes: 11, dia: 19 });
        assert_eq!(p[0].arquivos.len(), 2, "as duas cenas do dia");
        assert!(p[0].arquivos[0].ends_with("/a/iw-vv.rtc.tiff"));
        assert_eq!(p[1].data, Data { ano: 2026, mes: 11, dia: 7 }, "a de outra órbita fica de fora");
        assert!(passagens(&r, Pol::Vh, 10)[2].arquivos[0].ends_with("/e/iw-vh.rtc.tiff"));
        assert!(passagens(&json!({"features": []}), Pol::Vv, 3).is_empty());
    }

    #[test]
    fn o_token_e_o_endereco_assinado() {
        assert_eq!(
            token(&json!({"msft:expiry": "2026-11-23T00:38:17Z", "token": "st=1&se=2&sig=a%2B"})).as_deref(),
            Some("st=1&se=2&sig=a%2B")
        );
        assert_eq!(token(&json!({"token": ""})), None);
        assert_eq!(assinar("https://x/a.tiff", "st=1&sig=b"), "https://x/a.tiff?st=1&sig=b");
        assert_eq!(assinar("https://x/a.tiff?st=1", "st=2"), "https://x/a.tiff?st=1");
    }

    #[test]
    fn o_aviso_da_posicao_cabe_num_aviso_do_rustgis() {
        assert!(AVISO_POSICAO.chars().count() <= 480, "{}", AVISO_POSICAO.chars().count());
    }

    #[test]
    fn a_celula_de_leitura() {
        let vicosa = [-43.005, -20.839, -42.754, -20.655];
        assert_eq!(celula_de_leitura(vicosa, 10.0), 10.0);
        assert_eq!(celula_de_leitura(vicosa, 30.0), 20.0, "não bem mais fina que a grade");
        // Um retângulo de 2° × 2° só cabe numa visão reduzida.
        assert_eq!(celula_de_leitura([-44.0, -21.0, -42.0, -19.0], 10.0), 40.0);
    }

    #[test]
    fn a_busca_e_os_nomes() {
        let u = url_busca([-43.0, -20.8, -42.7, -20.6]);
        assert!(
            u.starts_with("https://planetarycomputer.microsoft.com/api/stac/v1/search?collections=sentinel-1-rtc&bbox=-43.0000,-20.8000,")
        );
        assert!(u.contains("sortby=-datetime") && u.contains("assets.vv.href"));
        let d = Data { ano: 2026, mes: 11, dia: 19 };
        let n = nome_da_camada(Pol::Vv, 10, Data { ano: 2026, mes: 8, dia: 3 }, d);
        assert_eq!(n, "BrasilData: Radar VV 10 m, mediana de 10 passagens (Sentinel-1, 03/08/2026 a 19/11/2026)");
        assert!(eh_daqui(&n) && !eh_daqui("BrasilData: Radar VV em dB (Sentinel-1, 19/11/2026)"));
        let cor = nome_da_composicao(&n).unwrap();
        assert_eq!(cor, "BrasilData: Composição VV, VH, RVI 10 m, mediana de 10 passagens (Sentinel-1, 03/08/2026 a 19/11/2026)");
        assert!(eh_daqui(&cor));
        assert_eq!(nome_da_composicao("BrasilData: Radar VH 10 m, mediana de 10 passagens"), None);
        assert_eq!(nome_da_janela(Pol::Vh, d, 0), "BrasilData: radar 10 m VH 2026-11-19 1");
        assert_eq!(data_iso("2026-08-03T08:21:25.206356Z"), Some(Data { ano: 2026, mes: 8, dia: 3 }));
    }
}
