//! A vazão e o nível medidos agora nas estações telemétricas da ANA (Agência Nacional de Águas e
//! Saneamento Básico), comparados com as estatísticas de vazão de cada estação no SNIRH.
//!
//! - **Leituras:** o serviço antigo do HidroWeb (`telemetriaws1.ana.gov.br/ServiceANA.asmx`),
//!   operação `DadosHidrometeorologicos`, por GET, sem login, com CORS: as leituras de 15 em 15
//!   minutos de ontem e de hoje de uma estação (vazão, nível e chuva), no horário de Brasília. A
//!   vazão só vem nas estações que têm curva-chave; nas outras, só o nível.
//! - **Onde ficam as estações:** a lista das telemétricas (`ListaEstacoesTelemetricas`, uns 4 MB)
//!   passa do limite de 2 MB do `host.fetch` e não filtra por retângulo; as coordenadas vêm do
//!   `ana_telemetricas.csv`, embutido no plugin (`scripts/baixar_ana_telemetricas.py`).
//! - **Referência:** as estatísticas das séries de cada estação fluviométrica
//!   (`SPR/estas_hidromet_piloto/MapServer/3` do SNIRH: média de longo termo, permanências Q95,
//!   Q50 e Q10 e a cheia de 10 anos pela GEV), pelo código, para dizer se a vazão de agora está
//!   baixa ou alta para aquele rio.

use std::collections::HashMap;
use std::fmt::Write;

use serde_json::{Value, json};

use crate::datas::Data;

/// A camada.
pub const VAZAO: &str = "BrasilData: Vazão nas estações (ANA)";

/// O nome do estilo da camada.
pub const ESTILO: &str = "BrasilData: vazão nas estações";

/// O serviço das leituras.
pub const SERVICO: &str = "https://telemetriaws1.ana.gov.br/ServiceANA.asmx";

/// A camada das estatísticas de vazão por estação no SNIRH.
pub const ESTATISTICAS: &str = "https://www.snirh.gov.br/arcgis/rest/services/SPR/estas_hidromet_piloto/MapServer/3/query";

/// A citação.
pub const CITACAO: &str = "ANA, rede hidrometeorológica telemétrica (HidroWeb, serviço ServiceANA, DadosHidrometeorologicos), e estatísticas de vazão das estações fluviométricas do SNIRH (estas_hidromet_piloto)";

/// A licença: a ANA não declara uma no serviço.
pub const LICENCA: &str = "dados abertos da ANA; licença não declarada no serviço; cite a ANA";

/// O campo da situação, que dá a cor.
pub const CAMPO_SITUACAO: &str = "situacao";

/// As situações com vazão e referência, da mais alta à mais baixa, com a cor.
pub const SITUACOES: [(&str, &str); 5] = [
    ("Cheia: acima da de 10 anos", "#08306B"),
    ("Alta: acima da Q10", "#2171B5"),
    ("Acima da mediana", "#6BAED6"),
    ("Abaixo da mediana", "#FEC44F"),
    ("Muito baixa: abaixo da Q95", "#CC4C02"),
];

/// Com vazão, mas a estação não tem estatística no SNIRH.
pub const SEM_REFERENCIA: &str = "Vazão sem estatística da estação";

/// Sem vazão (a estação não tem curva-chave), só o nível.
pub const SO_NIVEL: &str = "Só o nível, sem vazão";

/// Nenhuma leitura ontem nem hoje.
pub const SEM_LEITURA: &str = "Sem leitura desde ontem";

const CSV: &str = include_str!("../ana_telemetricas.csv");

/// Um registro de 16 bytes por estação, na ordem do código: o código, a longitude e a latitude
/// em milionésimos de grau e o começo da linha dela no [`CSV`] (`scripts/baixar_ana_telemetricas.py`).
const BIN: &[u8] = include_bytes!("../ana_telemetricas.bin");

/// Uma estação do `ana_telemetricas.csv`.
#[derive(Debug, Clone)]
pub struct Estacao {
    /// O código, com 8 algarismos.
    pub codigo: &'static str,
    pub nome: &'static str,
    pub rio: &'static str,
    pub origem: &'static str,
    pub operadora: &'static str,
    /// O "MUNICÍPIO-UF" da ANA.
    pub municipio: &'static str,
    pub lon_txt: &'static str,
    pub lat_txt: &'static str,
}

/// Quantas estações há nas tabelas.
pub fn quantas() -> usize {
    BIN.len() / 16
}

/// O registro `i` do [`BIN`]: `(código, lon, lat, início da linha)`.
fn registro(i: usize) -> (u32, f64, f64, usize) {
    let r = &BIN[16 * i..16 * i + 16];
    let n = |k: usize| [r[k], r[k + 1], r[k + 2], r[k + 3]];
    (
        u32::from_le_bytes(n(0)),
        f64::from(i32::from_le_bytes(n(4))) / 1e6,
        f64::from(i32::from_le_bytes(n(8))) / 1e6,
        u32::from_le_bytes(n(12)) as usize,
    )
}

/// A estação do registro `i`, com os textos da linha dela no [`CSV`].
fn estacao(i: usize) -> Option<Estacao> {
    let (cod, _, _, inicio) = registro(i);
    let linha = CSV.get(inicio..)?.lines().next()?;
    let mut c = linha.split(',');
    let codigo = c.next()?;
    if codigo.parse::<u32>().ok()? != cod {
        return None;
    }
    Some(Estacao {
        codigo,
        nome: c.next()?,
        rio: c.next()?,
        origem: c.next()?,
        operadora: c.next()?,
        municipio: c.next()?,
        lon_txt: c.next()?,
        lat_txt: c.next()?,
    })
}

/// Todas as estações (para os testes: lê a tabela inteira).
#[cfg(test)]
fn estacoes() -> impl Iterator<Item = Estacao> {
    (0..quantas()).filter_map(estacao)
}

/// As estações no retângulo `c` (oeste, sul, leste, norte), na ordem do código.
pub fn no_retangulo(c: [f64; 4]) -> Vec<Estacao> {
    (0..quantas())
        .filter(|&i| {
            let (_, lon, lat, _) = registro(i);
            lon >= c[0] && lon <= c[2] && lat >= c[1] && lat <= c[3]
        })
        .filter_map(estacao)
        .collect()
}

/// O endereço das leituras de ontem e de hoje (`hoje` no horário de Brasília) de uma estação.
pub fn url_leituras(codigo: &str, hoje: Data) -> String {
    let ontem = Data::de_milissegundos((hoje.dias() - 1) * 86_400_000);
    format!("{SERVICO}/DadosHidrometeorologicos?codEstacao={codigo}&dataInicio={}&dataFim={}", ontem.texto(), hoje.texto())
}

/// O endereço das estatísticas das estações fluviométricas no retângulo `c`.
pub fn url_estatisticas(c: [f64; 4]) -> String {
    format!(
        "{ESTATISTICAS}?where=1%3D1&geometry={},{},{},{}&geometryType=esriGeometryEnvelope&inSR=4326&spatialRel=esriSpatialRelIntersects&outFields=CD,QMLT,Q95,Q50,Q10,QMXGEVTR10,ANOINI,ANOFIM&returnGeometry=false&f=json",
        c[0], c[1], c[2], c[3]
    )
}

/// As estatísticas de vazão de uma estação, em m³/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Referencia {
    pub media: f64,
    pub q95: f64,
    pub q50: f64,
    pub q10: f64,
    /// A cheia (vazão máxima anual) de 10 anos de tempo de retorno, pela GEV.
    pub cheia_10: Option<f64>,
    pub ano_inicio: Option<i64>,
    pub ano_fim: Option<i64>,
}

/// As estatísticas da resposta de [`url_estatisticas`], pelo código da estação (8 algarismos).
/// As estações sem média, Q95, Q50 ou Q10 ficam de fora.
pub fn referencias(resposta: &Value) -> HashMap<String, Referencia> {
    let mut out = HashMap::new();
    for f in resposta["features"].as_array().map_or(&[][..], Vec::as_slice) {
        let a = &f["attributes"];
        let n = |k: &str| a[k].as_f64().filter(|v| v.is_finite() && *v >= 0.0);
        let Some(cd) = a["CD"].as_str().map(str::trim).filter(|s| !s.is_empty()) else { continue };
        let (Some(media), Some(q95), Some(q50), Some(q10)) = (n("QMLT"), n("Q95"), n("Q50"), n("Q10")) else { continue };
        let ano = |k: &str| a[k].as_i64().or_else(|| a[k].as_f64().map(|v| v as i64));
        out.insert(
            format!("{cd:0>8}"),
            Referencia {
                media,
                q95,
                q50,
                q10,
                cheia_10: n("QMXGEVTR10").filter(|v| *v > 0.0),
                ano_inicio: ano("ANOINI"),
                ano_fim: ano("ANOFIM"),
            },
        );
    }
    out
}

/// A situação de uma vazão `v` diante da referência.
pub fn situacao(v: f64, r: &Referencia) -> &'static str {
    if r.cheia_10.is_some_and(|c| v >= c) {
        SITUACOES[0].0
    } else if v >= r.q10 {
        SITUACOES[1].0
    } else if v >= r.q50 {
        SITUACOES[2].0
    } else if v >= r.q95 {
        SITUACOES[3].0
    } else {
        SITUACOES[4].0
    }
}

/// A leitura mais recente de vazão e a de nível de uma estação.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Leitura {
    /// A vazão (m³/s) e a hora dela ("aaaa-mm-dd hh:mm", Brasília).
    pub vazao: Option<(f64, String)>,
    /// O nível (cm) e a hora dele.
    pub nivel: Option<(f64, String)>,
}

/// O texto entre `<tag>` e `</tag>` em `bloco`, sem espaços (vazio para `<tag/>`).
fn valor<'a>(bloco: &'a [u8], abre: &[u8], fecha: &[u8]) -> Option<&'a str> {
    let i = achar(bloco, abre)? + abre.len();
    let j = achar(&bloco[i..], fecha)? + i;
    std::str::from_utf8(&bloco[i..j]).ok().map(str::trim)
}

/// Onde `agulha` aparece em `palheiro`.
fn achar(palheiro: &[u8], agulha: &[u8]) -> Option<usize> {
    let primeiro = *agulha.first()?;
    let mut i = 0;
    while let Some(k) = palheiro[i..].iter().position(|&c| c == primeiro) {
        let p = i + k;
        if palheiro[p..].starts_with(agulha) {
            return Some(p);
        }
        i = p + 1;
    }
    None
}

/// A leitura mais recente de vazão e de nível na resposta de [`url_leituras`], lida direto dos
/// bytes (a resposta do `host.fetch`, com o XML dentro do JSON): cada registro é um
/// `<DadosHidrometereologicos …>` com `DataHora`, `Vazao`, `Nivel` e `Chuva`; um valor vazio é
/// `<Vazao />`. Um valor negativo (defeito do sensor) não conta.
pub fn leitura(resposta: &[u8]) -> Leitura {
    const REGISTRO: &[u8] = b"<DadosHidrometereologicos ";
    const FIM: &[u8] = b"</DadosHidrometereologicos>";
    let mut out = Leitura::default();
    let mut i = 0;
    while let Some(k) = achar(&resposta[i..], REGISTRO) {
        let inicio = i + k + REGISTRO.len();
        let Some(f) = achar(&resposta[inicio..], FIM) else { break };
        let bloco = &resposta[inicio..inicio + f];
        i = inicio + f + FIM.len();
        let Some(hora) = valor(bloco, b"<DataHora>", b"</DataHora>").and_then(|h| h.get(..16)).map(str::to_string) else { continue };
        let num = |abre: &[u8], fecha: &[u8]| {
            valor(bloco, abre, fecha).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.0)
        };
        let mais_nova = |atual: &Option<(f64, String)>| atual.as_ref().is_none_or(|(_, h)| hora > *h);
        if let Some(v) = num(b"<Vazao>", b"</Vazao>")
            && mais_nova(&out.vazao)
        {
            out.vazao = Some((v, hora.clone()));
        }
        if let Some(v) = num(b"<Nivel>", b"</Nivel>")
            && mais_nova(&out.nivel)
        {
            out.nivel = Some((v, hora));
        }
    }
    out
}

/// "dd/mm/aaaa hh:mm" de "aaaa-mm-dd hh:mm".
pub fn hora_br(h: &str) -> String {
    match (h.get(..4), h.get(5..7), h.get(8..10), h.get(11..16)) {
        (Some(a), Some(m), Some(d), Some(t)) => format!("{d}/{m}/{a} {t}"),
        _ => h.to_string(),
    }
}

/// Um número com vírgula decimal: 3 algarismos significativos abaixo de 100, inteiro acima.
pub fn numero_br(v: f64) -> String {
    let t = if v >= 100.0 {
        format!("{v:.0}")
    } else if v >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    };
    t.replace('.', ",")
}

/// Um número para o GeoJSON (até 3 casas, sem zeros sobrando).
fn num_json(v: f64) -> String {
    let t = format!("{v:.3}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() || t == "-" { "0".into() } else { t.to_string() }
}

fn opcional(v: Option<f64>) -> String {
    v.map_or("null".into(), num_json)
}

/// O ponto da estação `e`, em texto GeoJSON, com a leitura `l` (None: o serviço não respondeu) e
/// a referência `r`; devolve também a situação.
pub fn ponto(e: &Estacao, l: Option<&Leitura>, r: Option<&Referencia>) -> (String, &'static str) {
    let vazao = l.and_then(|l| l.vazao.as_ref());
    let nivel = l.and_then(|l| l.nivel.as_ref());
    let sit = match (vazao, r) {
        (Some((v, _)), Some(r)) => situacao(*v, r),
        (Some(_), None) => SEM_REFERENCIA,
        (None, _) if nivel.is_some() => SO_NIVEL,
        _ => SEM_LEITURA,
    };
    let rotulo = match (vazao, nivel) {
        (Some((v, _)), _) => format!("{} m³/s", numero_br(*v)),
        // Acima de 50 m, o "nível" é a cota da água (a estação de barramento de um reservatório).
        (None, Some((n, _))) if *n >= 5000.0 => format!("{} m", format!("{:.2}", n / 100.0).replace('.', ",")),
        (None, Some((n, _))) => format!("{n:.0} cm"),
        _ => String::new(),
    };
    let pct = match (vazao, r) {
        (Some((v, _)), Some(r)) if r.media > 0.0 => Some((v / r.media * 100.0).round()),
        _ => None,
    };
    let s = |t: &str| json!(t).to_string();
    let hora = |x: Option<&(f64, String)>| x.map_or("null".into(), |(_, h)| s(&hora_br(h)));
    let mut f = String::with_capacity(700);
    let _ = write!(
        f,
        r#"{{"type":"Feature","geometry":{{"type":"Point","coordinates":[{},{}]}},"properties":{{"codigo":{},"nome":{},"rio":{},"municipio":{},"operadora":{},"origem":{},"vazao_m3s":{},"hora_vazao":{},"nivel_cm":{},"hora_nivel":{},"pct_da_media":{},"media_m3s":{},"q95_m3s":{},"q50_m3s":{},"q10_m3s":{},"cheia_10anos_m3s":{},"serie_estatistica":{},"rotulo":{},"{CAMPO_SITUACAO}":{}}}}}"#,
        e.lon_txt,
        e.lat_txt,
        s(e.codigo),
        s(e.nome),
        s(e.rio),
        s(e.municipio),
        s(e.operadora),
        s(e.origem),
        opcional(vazao.map(|x| x.0)),
        hora(vazao),
        opcional(nivel.map(|x| x.0)),
        hora(nivel),
        opcional(pct),
        opcional(r.map(|r| r.media)),
        opcional(r.map(|r| r.q95)),
        opcional(r.map(|r| r.q50)),
        opcional(r.map(|r| r.q10)),
        opcional(r.and_then(|r| r.cheia_10)),
        r.and_then(|r| Some(s(&format!("{} a {}", r.ano_inicio?, r.ano_fim?)))).unwrap_or("null".into()),
        s(&rotulo),
        s(sit),
    );
    (f, sit)
}

fn rgba(h: &str, a: u8) -> Value {
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
    json!([c(1), c(3), c(5), a])
}

/// O estilo, no formato do `style.add`: um círculo por estação, na cor da situação, com a vazão
/// (ou o nível) no rótulo.
pub fn estilo() -> String {
    let borda = json!([50, 50, 50, 255]);
    let mut classes: Vec<Value> = SITUACOES
        .iter()
        .map(|(nome, cor)| json!([nome, {"fill": rgba(cor, 255), "stroke": borda, "stroke_width": 0.6, "size": 8.0, "marker": "Circle"}]))
        .collect();
    classes.push(
        json!([SEM_REFERENCIA, {"fill": [150, 150, 150, 255], "stroke": borda, "stroke_width": 0.6, "size": 7.0, "marker": "Circle"}]),
    );
    classes.push(
        json!([SO_NIVEL, {"fill": [0, 0, 0, 0], "stroke": [33, 113, 181, 255], "stroke_width": 1.4, "size": 7.0, "marker": "Circle"}]),
    );
    classes.push(
        json!([SEM_LEITURA, {"fill": [0, 0, 0, 0], "stroke": [140, 140, 140, 255], "stroke_width": 0.8, "size": 6.0, "marker": "Circle"}]),
    );
    let outro = json!({"fill": [0, 0, 0, 0], "stroke": [140, 140, 140, 255], "stroke_width": 0.8, "size": 6.0, "marker": "Circle"});
    json!([{"name": ESTILO, "geometry": "Point",
        "renderer": {"Unique": {"field": CAMPO_SITUACAO, "classes": classes, "other": outro, "ramp": "Harbour"}},
        "labels": {"enabled": true, "field": "rotulo", "size": 7.5, "color": [40, 40, 40, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Auto"},
        "transparency": 0.0}])
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tabela_embutida_tem_as_estacoes() {
        assert!(quantas() > 4000, "{}", quantas());
        assert_eq!(estacoes().count(), quantas());
        let pn = estacoes().find(|e| e.codigo == "56110005").expect("Ponte Nova Jusante");
        assert_eq!(pn.nome, "PONTE NOVA JUSANTE");
        assert_eq!(pn.rio, "RIO PIRANGA");
        let vicosa: Vec<_> = no_retangulo([-43.0, -20.9, -42.7, -20.6]).into_iter().map(|e| e.codigo).collect();
        assert!(vicosa.contains(&"56083000"), "{vicosa:?}");
        // Os códigos em ordem, para o registro bater com a linha.
        let mut anterior = 0;
        for i in 0..quantas() {
            let (c, lon, lat, _) = registro(i);
            assert!(c > anterior);
            assert!((-75.0..-28.0).contains(&lon) && (-34.5..6.0).contains(&lat), "{c}");
            anterior = c;
        }
    }

    #[test]
    fn enderecos() {
        let hoje = Data { ano: 2026, mes: 3, dia: 1 };
        assert_eq!(
            url_leituras("56110005", hoje),
            "https://telemetriaws1.ana.gov.br/ServiceANA.asmx/DadosHidrometeorologicos?codEstacao=56110005&dataInicio=28/02/2026&dataFim=01/03/2026"
        );
        assert!(url_estatisticas([-43.0, -20.9, -42.7, -20.6]).contains("geometry=-43,-20.9,-42.7,-20.6&"));
    }

    #[test]
    fn le_a_leitura_mais_recente() {
        // Como vem do host.fetch: o XML dentro do JSON, com as quebras de linha escapadas.
        let r = br#"{"ok":{"status":200,"text":"<DataSet>\n<DadosHidrometereologicos diffgr:id=\"D1\" msdata:rowOrder=\"0\">\n<CodEstacao>56110005</CodEstacao>\n<DataHora>2026-11-28 18:00:00 </DataHora>\n<Vazao />\n<Nivel>142.00</Nivel>\n<Chuva>0.00</Chuva>\n</DadosHidrometereologicos>\n<DadosHidrometereologicos diffgr:id=\"D2\" msdata:rowOrder=\"1\">\n<CodEstacao>56110005</CodEstacao>\n<DataHora>2026-11-28 17:45:00 </DataHora>\n<Vazao>87.11</Vazao>\n<Nivel>141.00</Nivel>\n<Chuva>0.00</Chuva>\n</DadosHidrometereologicos>\n<DadosHidrometereologicos diffgr:id=\"D3\" msdata:rowOrder=\"2\">\n<DataHora>2026-11-28 17:30:00 </DataHora>\n<Vazao>-1.00</Vazao>\n<Nivel>140.00</Nivel>\n</DadosHidrometereologicos>\n</DataSet>"}}"#;
        let l = leitura(r);
        assert_eq!(l.vazao, Some((87.11, "2026-11-28 17:45".into())));
        assert_eq!(l.nivel, Some((142.0, "2026-11-28 18:00".into())));
        assert_eq!(leitura(br#"{"ok":{"text":"<ErrorTable><Error>Sem dados</Error></ErrorTable>"}}"#), Leitura::default());
    }

    #[test]
    fn situacoes_e_pontos() {
        let r = Referencia {
            media: 94.9,
            q95: 28.9,
            q50: 70.0,
            q10: 180.0,
            cheia_10: Some(867.3),
            ano_inicio: Some(1974),
            ano_fim: Some(2019),
        };
        assert_eq!(situacao(900.0, &r), SITUACOES[0].0);
        assert_eq!(situacao(200.0, &r), SITUACOES[1].0);
        assert_eq!(situacao(87.1, &r), SITUACOES[2].0);
        assert_eq!(situacao(30.0, &r), SITUACOES[3].0);
        assert_eq!(situacao(10.0, &r), SITUACOES[4].0);
        let e = estacoes().find(|e| e.codigo == "56110005").unwrap();
        let l = Leitura { vazao: Some((87.11, "2026-11-28 17:45".into())), nivel: Some((142.0, "2026-11-28 18:00".into())) };
        let (f, sit) = ponto(&e, Some(&l), Some(&r));
        assert_eq!(sit, "Acima da mediana");
        let v: Value = serde_json::from_str(&f).unwrap();
        let p = &v["properties"];
        assert_eq!(p["vazao_m3s"], json!(87.11));
        assert_eq!(p["hora_vazao"], "28/11/2026 17:45");
        assert_eq!(p["pct_da_media"], json!(92));
        assert_eq!(p["rotulo"], "87,1 m³/s");
        assert_eq!(p["serie_estatistica"], "1974 a 2019");
        let (f, sit) = ponto(&e, Some(&Leitura { vazao: None, nivel: Some((44.0, "2026-11-28 18:00".into())) }), None);
        assert_eq!(sit, SO_NIVEL);
        assert_eq!(serde_json::from_str::<Value>(&f).unwrap()["properties"]["rotulo"], "44 cm");
        let (f, _) = ponto(&e, Some(&Leitura { vazao: None, nivel: Some((32713.0, "2026-11-28 18:00".into())) }), None);
        assert_eq!(serde_json::from_str::<Value>(&f).unwrap()["properties"]["rotulo"], "327,13 m");
        assert_eq!(ponto(&e, None, Some(&r)).1, SEM_LEITURA);
        assert_eq!(ponto(&e, Some(&Leitura { vazao: Some((5.0, "x".into())), nivel: None }), None).1, SEM_REFERENCIA);
    }

    #[test]
    fn referencias_pelo_codigo() {
        let r = json!({"features": [
            {"attributes": {"CD": "56110005", "QMLT": 94.88, "Q95": 28.88, "Q50": 70.1, "Q10": 181.0, "QMXGEVTR10": 867.3, "ANOINI": 1974, "ANOFIM": 2019}},
            {"attributes": {"CD": "56085000", "QMLT": null, "Q95": 1.3, "Q50": 3.0, "Q10": 8.0}}
        ]});
        let m = referencias(&r);
        assert_eq!(m.len(), 1);
        assert_eq!(m["56110005"].cheia_10, Some(867.3));
        assert_eq!(numero_br(1234.4), "1234");
        assert_eq!(numero_br(5.0), "5,00");
        assert!(estilo().contains(SO_NIVEL));
    }
}
