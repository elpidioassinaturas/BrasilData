//! As consultas a microdados em Parquet remoto ([`crate::parquet_remoto`]), somadas por município.
//!
//! Um comando do plugin tem 500 milhões de instruções e usa a rede; uma ferramenta tem 30 bilhões e
//! não usa. Por isso a leitura vai em passos, cada um da ferramenta [`FERRAMENTA`] (`gp.run`):
//! 1. o comando baixa o fim do arquivo, e a ferramenta devolve as faixas de bytes que a consulta usa;
//! 2. o comando baixa as faixas e as passa em base64, sem abri-las, e a ferramenta as decodifica e
//!    devolve uma tabela pequena, uma linha por município.
//!
//! A consulta vai num texto JSON (`{"fonte", "municipios", …}`).
//!
//! - **srag**: o Sivep-Gripe, um arquivo por ano, com o filtro de caso do Ministério da Saúde.
//! - **inmet**: as leituras horárias das estações automáticas, somadas por estação e mês ([`crate::inmet`]).
//! - **soma**: óbitos, nascidos e emissões já somados por município ([`crate::contagem`]).
//! - **censo2010**: os microdados de pessoas da amostra do Censo 2010, em Parquet pelo censobr
//!   (Ipea), com o peso amostral e à escolha do recorte (sexo, cor ou raça, situação, idade).

use crate::indicadores::PorMunicipio;
use crate::parquet_remoto::{Arquivo, Faixas, Limites, Rodape, numero};
#[cfg(target_arch = "wasm32")]
use rustgis_plugin::{Request, ToolOutput, geojson, host};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A ferramenta que lê os microdados, e a camada provisória que ela devolve.
pub const FERRAMENTA: &str = "consulta-microdados";
pub const TABELA: &str = "BrasilData: consulta a microdados";

/// Os bytes de um texto em base64 (o alfabeto padrão, com ou sem o `=` do fim).
pub fn de_base64(t: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(t.len() / 4 * 3 + 3);
    let (mut acumulado, mut bits) = (0u32, 0);
    for b in t.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        acumulado = acumulado << 6 | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acumulado >> bits) as u8);
        }
    }
    Some(out)
}

/// O último pedido do fim do arquivo: o rodapé dos microdados do Censo 2010 tem 0,6 MB.
#[cfg(target_arch = "wasm32")]
const FIM: u64 = 700 * 1024;

/// O máximo a baixar numa consulta: o comando faz até 64 pedidos, e os bytes passam por ele.
#[cfg(target_arch = "wasm32")]
const MAXIMO: u64 = 24 * 1024 * 1024;

/// A ferramenta: sem `dados`, as faixas a baixar; com eles, uma linha por município.
// O que fala com o RustGIS só existe no wasm: os testes rodam sem ele.
#[cfg(target_arch = "wasm32")]
pub fn ferramenta(req: &Request) -> Result<Value, String> {
    let q: Value = serde_json::from_str(req.str("consulta").unwrap_or_default()).map_err(|_| "a consulta não é um JSON")?;
    let linhas = passo(&q, req.str("rodape").unwrap_or_default(), req.str("dados"))?;
    // Uma camada, e não uma tabela: o `host.features` só lê camadas. O ponto não quer dizer nada, e a
    // camada sai do mapa assim que é lida.
    let feicoes = linhas.into_iter().map(|p| geojson::feature(geojson::point(0.0, 0.0), p)).collect();
    Ok(ToolOutput::new().layer(TABELA, geojson::collection(feicoes)).into())
}

/// Um passo da consulta: as linhas da tabela que a ferramenta devolve. `rodape` é o fim do arquivo
/// em base64, e `dados` as faixas, separadas por espaço (`primeiro byte:base64`).
pub fn passo(q: &Value, rodape: &str, dados: Option<&str>) -> Result<Vec<Value>, String> {
    let municipios: Vec<u32> = q["municipios"].as_array().into_iter().flatten().filter_map(|m| m.as_str()?.parse().ok()).collect();
    let estacoes: Vec<&str> = q["estacoes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if municipios.is_empty() && estacoes.is_empty() {
        return Err("a consulta não diz os municípios nem as estações".into());
    }
    let mut faixas = Faixas::new();
    for l in dados.unwrap_or_default().split_ascii_whitespace() {
        let (inicio, bytes) = l.split_once(':').ok_or("uma faixa sem o começo")?;
        faixas.insert(inicio.parse().map_err(|_| "uma faixa sem o começo")?, de_base64(bytes).ok_or("uma faixa não é base64")?);
    }
    let fim = de_base64(rodape).ok_or("o rodapé não é base64")?;
    let arquivo = match Arquivo::abrir(&fim, faixas)? {
        Rodape::Lido(a) => a,
        Rodape::Falta(n) => return Ok(vec![json!({"falta": n})]),
    };
    let ind = indicador(q["indicador"].as_str().unwrap_or_default());
    let recorte = Recorte::de(q);
    let agente = q["agente"].as_i64();
    let soma = q["fonte"].as_str() == Some("soma");
    let srag_ = q["fonte"].as_str() == Some("srag");
    if dados.is_none() {
        let (grupos, colunas) = if !estacoes.is_empty() {
            let tem = |a: &[u8], b: &[u8]| estacoes.iter().any(|e| a <= e.as_bytes() && e.as_bytes() <= b);
            let grupos = arquivo.grupos_com("station_id", |l| !matches!(l, Limites::Texto(a, b) if !tem(a, b)))?;
            (grupos, vec!["record_id", "p", "temp_db"])
        } else if soma {
            let tem = |a: f64, b: f64| municipios.iter().any(|m| a <= f64::from(*m) && f64::from(*m) <= b);
            let grupos = arquivo.grupos_com("mun", |l| !matches!(l, Limites::Numero(a, b) if !tem(a, b)))?;
            (grupos, crate::contagem::colunas(q))
        } else if srag_ {
            ((0..arquivo.grupos()).collect(), colunas_srag(agente))
        } else {
            let ind = ind.ok_or("indicador desconhecido")?;
            (grupos_2010(&arquivo, &municipios)?, colunas_2010(ind, &recorte))
        };
        let mut out = Vec::new();
        for g in grupos {
            let faixas = arquivo.faixas(&[g], &colunas)?;
            out.extend(faixas.into_iter().map(|(a, b)| json!({"grupo": g, "primeiro": a, "ultimo": b})));
        }
        return Ok(out);
    }
    let g = q["grupo"].as_u64().ok_or("a consulta não diz o grupo de linhas")? as usize;
    if !estacoes.is_empty() {
        let mes = arquivo.valores(g, "record_id", crate::inmet::estacao_e_mes)?;
        let (chuva, temperatura) = (arquivo.valores(g, "p", numero)?, arquivo.valores(g, "temp_db", numero)?);
        return Ok(crate::inmet::somar_meses(&estacoes, &mes, &chuva, &temperatura));
    }
    let linhas = if soma {
        contagem_do_grupo(&arquivo, g, &municipios, q)?
    } else if srag_ {
        srag(&arquivo, g, &municipios, agente)?
    } else {
        censo2010(&arquivo, g, &municipios, ind.ok_or("indicador desconhecido")?, &recorte)?
    };
    Ok(linhas
        .into_iter()
        .map(|(cd, mut campos)| {
            campos["cd_mun"] = json!(cd.to_string());
            campos
        })
        .collect())
}

/// A soma e a base de uma consulta de [`crate::contagem`] num grupo de linhas.
fn contagem_do_grupo(a: &Arquivo, g: usize, municipios: &[u32], q: &Value) -> Result<Vec<(u32, Value)>, String> {
    let mut colunas = BTreeMap::new();
    for c in crate::contagem::colunas(q) {
        colunas.insert(c, a.valores(g, c, numero)?);
    }
    let ler = |c: &str| colunas.get(c).map(Vec::as_slice).unwrap_or_default();
    let (mun, valor) = (ler("mun"), ler(q["valor"].as_str().unwrap_or_default()));
    let entra = crate::contagem::passam(&q["filtros"], mun.len(), ler);
    let base = if q["base"].is_array() { crate::contagem::passam(&q["base"], mun.len(), ler) } else { vec![false; mun.len()] };
    let pesos: Vec<f64> = q["pesos"][1].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    let quem = ler(q["pesos"][0].as_str().unwrap_or_default());
    let mut soma: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
    for i in (0..mun.len()).filter(|i| (entra[*i] || base[*i]) && municipios.contains(&(mun[*i] as u32))) {
        let peso = if pesos.is_empty() { 1.0 } else { pesos.get(quem[i] as usize).copied().unwrap_or(0.0) };
        let s = soma.entry(mun[i] as u32).or_default();
        s.0 += if entra[i] { valor[i] * peso } else { 0.0 };
        s.1 += if base[i] { valor[i] } else { 0.0 };
    }
    Ok(soma.into_iter().map(|(cd, (total, base))| (cd, json!({"total": total, "base": base}))).collect())
}

// ---------------------------------------------------------------------------------------------
// SRAG

/// Os agentes da SRAG: o rótulo na janela, o nome nos parâmetros e o `CLASSI_FIN` (nenhum: todos).
pub const AGENTES: [(&str, &str, Option<i64>); 5] = [
    ("SRAG: todos os casos", "srag", None),
    ("SRAG: covid-19", "srag-covid", Some(5)),
    ("SRAG: influenza", "srag-influenza", Some(1)),
    ("SRAG: outro vírus respiratório", "srag-outro-virus", Some(2)),
    ("SRAG: não especificado", "srag-nao-especificado", Some(4)),
];

/// A página do portal, que tem o endereço da versão da semana (o nome do arquivo leva a data).
pub const PAGINA_SRAG: &str = "https://dadosabertos.saude.gov.br/dataset/srag-2019-a-2026";
const PASTA_SRAG: &str = "https://s3.sa-east-1.amazonaws.com/ckan.saude.gov.br/SRAG/";

/// O ano, o endereço do Parquet e a data da versão (dd/mm/aaaa) do ano pedido, ou do mais recente.
pub fn arquivo_srag(pagina: &str, ano: Option<i64>) -> Option<(i64, String, String)> {
    pagina
        .match_indices(PASTA_SRAG)
        .filter_map(|(i, _)| {
            let resto = &pagina[i + PASTA_SRAG.len()..];
            let caminho = &resto[..resto.find(".parquet")?];
            let (a, nome) = caminho.split_once('/')?;
            let data = nome.strip_prefix("INFLUD")?.get(3..)?;
            let certo = a.len() == 4 && data.len() == 10 && data.bytes().all(|b| b.is_ascii_digit() || b == b'-');
            let a = a.parse().ok().filter(|_| certo)?;
            Some((a, format!("{PASTA_SRAG}{caminho}.parquet"), data.replace('-', "/")))
        })
        .filter(|(a, _, _)| ano.is_none_or(|x| x == *a))
        .max_by_key(|(a, _, _)| *a)
}

fn colunas_srag(agente: Option<i64>) -> Vec<&'static str> {
    let mut c = vec!["CO_MUN_RES", "EVOLUCAO", "HOSPITAL", "TOSSE", "GARGANTA", "DISPNEIA", "SATURACAO", "DESC_RESP"];
    c.extend(agente.map(|_| "CLASSI_FIN"));
    c
}

/// Os casos e os óbitos por município de residência. O banco traz toda notificação; é caso de SRAG
/// o que o painel do Ministério conta: hospitalizado ou morto, com tosse ou dor de garganta, e com
/// falta de ar, saturação baixa ou desconforto respiratório. Sem isso, a conta de 2026 dava 46% a
/// mais que a do painel.
pub fn srag(a: &Arquivo, g: usize, municipios: &[u32], agente: Option<i64>) -> Result<Vec<(u32, Value)>, String> {
    // O código da SRAG tem 6 dígitos, sem o verificador.
    let mut soma: BTreeMap<u32, (u32, u32, u32)> = municipios.iter().map(|m| (m / 10, (*m, 0, 0))).collect();
    let ler = |c: &str| a.valores(g, c, numero);
    let mun = ler("CO_MUN_RES")?;
    let obito = ler("EVOLUCAO")?;
    let mut caso: Vec<bool> = ler("HOSPITAL")?.iter().zip(&obito).map(|(h, e)| *h == 1.0 || *e == 2.0).collect();
    for grupo in [&["TOSSE", "GARGANTA"][..], &["DISPNEIA", "SATURACAO", "DESC_RESP"][..]] {
        let mut algum = vec![false; caso.len()];
        for c in grupo {
            algum.iter_mut().zip(ler(c)?).for_each(|(s, v)| *s |= v == 1.0);
        }
        caso.iter_mut().zip(algum).for_each(|(c, s)| *c &= s);
    }
    if let Some(n) = agente {
        caso.iter_mut().zip(ler("CLASSI_FIN")?).for_each(|(c, v)| *c &= v == n as f64);
    }
    for i in (0..caso.len()).filter(|i| caso[*i] && mun[*i].is_finite()) {
        if let Some(s) = soma.get_mut(&(mun[i] as u32)) {
            s.1 += 1;
            s.2 += u32::from(obito[i] == 2.0);
        }
    }
    Ok(soma.into_values().map(|(cd, casos, obitos)| (cd, json!({"srag_casos": casos, "srag_obitos": obitos}))).collect())
}

// ---------------------------------------------------------------------------------------------
// Censo 2010

pub const URL_CENSO_2010: &str = "https://github.com/ipea/censobr/releases/download/v0.5.0/2010_population_v0.5.0.parquet";

/// Com menos pessoas do que isto na amostra, o município fica sem valor.
pub const MINIMO_DA_AMOSTRA: u32 = 30;

/// Um indicador do Censo 2010: a média da variável, ou a parte (%) das pessoas em que ela está no
/// intervalo. Só entram as pessoas de `idade` anos ou mais com a variável respondida.
pub struct Indicador {
    pub rotulo: &'static str,
    pub id: &'static str,
    variavel: &'static str,
    /// Os valores que contam (do primeiro ao último); nenhum: a média da variável.
    conta: Option<(f64, f64)>,
    /// O valor que quer dizer "não determinado", fora da conta.
    fora: Option<f64>,
    idade: u32,
}

pub const INDICADORES: [Indicador; 6] = [
    Indicador { rotulo: "2010: renda domiciliar por pessoa (R$)", id: "renda", variavel: "V6531", conta: None, fora: None, idade: 0 },
    Indicador {
        rotulo: "2010: pobreza: renda por pessoa até R$ 140 (%)",
        id: "pobreza",
        variavel: "V6531",
        conta: Some((0.0, 140.0)),
        fora: None,
        idade: 0,
    },
    Indicador {
        rotulo: "2010: analfabetismo, 15 anos ou mais (%)",
        id: "analfabetismo",
        variavel: "V0627",
        conta: Some((2.0, 2.0)),
        fora: None,
        idade: 15,
    },
    Indicador {
        rotulo: "2010: ensino médio completo ou mais, 25 anos ou mais (%)",
        id: "ensino-medio",
        variavel: "V6400",
        conta: Some((3.0, 4.0)),
        fora: Some(5.0),
        idade: 25,
    },
    Indicador {
        rotulo: "2010: ensino superior completo, 25 anos ou mais (%)",
        id: "ensino-superior",
        variavel: "V6400",
        conta: Some((4.0, 4.0)),
        fora: Some(5.0),
        idade: 25,
    },
    Indicador {
        rotulo: "2010: pessoas ocupadas, 15 anos ou mais (%)",
        id: "ocupadas",
        variavel: "V6920",
        conta: Some((1.0, 1.0)),
        fora: None,
        idade: 15,
    },
];

impl Indicador {
    /// O campo do indicador na camada.
    pub fn campo(&self) -> String {
        format!("censo2010_{}", self.id.replace('-', "_"))
    }
}

pub fn indicador(v: &str) -> Option<&'static Indicador> {
    INDICADORES.iter().find(|i| i.id == v || i.rotulo == v)
}

pub const SEXOS: [(&str, &str); 3] = [("Todos", "todos"), ("Homens", "homens"), ("Mulheres", "mulheres")];
pub const CORES: [(&str, &str); 6] = [
    ("Todas", "todas"),
    ("Branca", "branca"),
    ("Preta ou parda", "negra"),
    ("Preta", "preta"),
    ("Parda", "parda"),
    ("Indígena", "indigena"),
];
pub const SITUACOES: [(&str, &str); 3] = [("Urbana e rural", "todas"), ("Urbana", "urbana"), ("Rural", "rural")];

/// Quem entra na conta: por coluna, os códigos aceitos; e a faixa de idade.
#[derive(Default)]
pub struct Recorte {
    codigos: Vec<(&'static str, &'static [f64])>,
    idade_min: f64,
    idade_max: f64,
}

impl Recorte {
    /// A faixa de idade da conta, que também é a do indicador; nenhuma: todas as idades.
    fn idades(&self, ind: &Indicador) -> Option<(f64, f64)> {
        let de = self.idade_min.max(f64::from(ind.idade));
        (de > 0.0 || self.idade_max.is_finite()).then_some((de, self.idade_max))
    }

    pub fn de(q: &Value) -> Recorte {
        let mut codigos: Vec<(&'static str, &'static [f64])> = Vec::new();
        match q["sexo"].as_str() {
            Some("homens") => codigos.push(("V0601", &[1.0])),
            Some("mulheres") => codigos.push(("V0601", &[2.0])),
            _ => {}
        }
        match q["cor"].as_str() {
            Some("branca") => codigos.push(("V0606", &[1.0])),
            Some("negra") => codigos.push(("V0606", &[2.0, 4.0])),
            Some("preta") => codigos.push(("V0606", &[2.0])),
            Some("parda") => codigos.push(("V0606", &[4.0])),
            Some("indigena") => codigos.push(("V0606", &[5.0])),
            _ => {}
        }
        match q["situacao"].as_str() {
            Some("urbana") => codigos.push(("V1006", &[1.0])),
            Some("rural") => codigos.push(("V1006", &[2.0])),
            _ => {}
        }
        Recorte { codigos, idade_min: q["idade_min"].as_f64().unwrap_or(0.0), idade_max: q["idade_max"].as_f64().unwrap_or(f64::INFINITY) }
    }
}

/// Os grupos de linhas com algum dos municípios (o arquivo está em ordem de município).
fn grupos_2010(a: &Arquivo, municipios: &[u32]) -> Result<Vec<usize>, String> {
    let tem = |a: f64, b: f64| municipios.iter().any(|m| a <= f64::from(*m) && f64::from(*m) <= b);
    a.grupos_com("code_muni", |l| !matches!(l, Limites::Numero(a, b) if !tem(a, b)))
}

fn colunas_2010(ind: &Indicador, r: &Recorte) -> Vec<&'static str> {
    let mut c = vec!["code_muni", "V0010", ind.variavel];
    if r.idades(ind).is_some() {
        c.push("V6036");
    }
    c.extend(r.codigos.iter().map(|(coluna, _)| *coluna));
    c
}

/// O indicador em cada município, com o peso amostral, e as pessoas da amostra na conta.
pub fn censo2010(a: &Arquivo, g: usize, municipios: &[u32], ind: &Indicador, r: &Recorte) -> Result<Vec<(u32, Value)>, String> {
    let mut soma: BTreeMap<u32, (f64, f64, u32)> = municipios.iter().map(|m| (*m, (0.0, 0.0, 0))).collect();
    let ler = |c: &str| a.valores(g, c, numero);
    let mun = ler("code_muni")?;
    let mut entra: Vec<bool> = mun.iter().map(|m| soma.contains_key(&(*m as u32))).collect();
    if let Some((de, ate)) = r.idades(ind) {
        entra.iter_mut().zip(ler("V6036")?).for_each(|(e, v)| *e &= v >= de && v <= ate);
    }
    for (coluna, codigos) in &r.codigos {
        entra.iter_mut().zip(ler(coluna)?).for_each(|(e, v)| *e &= codigos.contains(&v));
    }
    let valor = ler(ind.variavel)?;
    let peso = ler("V0010")?;
    for i in 0..mun.len() {
        let v = valor[i];
        if !entra[i] || v.is_nan() || ind.fora == Some(v) {
            continue;
        }
        if let Some(s) = soma.get_mut(&(mun[i] as u32)) {
            s.0 += peso[i]
                * match ind.conta {
                    Some((de, ate)) => f64::from(u8::from(de <= v && v <= ate)) * 100.0,
                    None => v,
                };
            s.1 += peso[i];
            s.2 += 1;
        }
    }
    Ok(soma
        .into_iter()
        .filter(|(_, s)| s.2 > 0)
        .map(|(cd, (total, pesos, n))| (cd, json!({"total": total, "pesos": pesos, "amostra": n})))
        .collect())
}

/// Os números de cada município (ou estação e mês, no INMET), pelo nome do campo.
pub type Somas = BTreeMap<String, BTreeMap<String, f64>>;

/// Soma ao `total` de cada município os números da camada que a ferramenta devolveu para um grupo.
pub fn somar(total: &mut Somas, camada: &Value) {
    for f in camada["features"].as_array().into_iter().flatten() {
        let Some(p) = f["properties"].as_object() else { continue };
        // O RustGIS pode ler o código como número.
        let Some(cd) = p.get("cd_mun").map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string)) else { continue };
        let m = total.entry(cd).or_default();
        for (k, v) in p.iter().filter(|(k, _)| *k != "cd_mun") {
            if let Some(x) = v.as_f64() {
                *m.entry(k.clone()).or_default() += x;
            }
        }
    }
}

/// Os campos da camada a partir das somas: os casos e os óbitos da SRAG, ou o indicador `ind` e a
/// amostra dele. Todo município de `codigos` entra, com zero onde nada foi contado.
pub fn campos(codigos: &[String], total: &Somas, ind: Option<&Indicador>) -> PorMunicipio {
    codigos
        .iter()
        .map(|cd| {
            let v = |k: &str| total.get(cd).and_then(|m| m.get(k)).copied().unwrap_or(0.0);
            let mut c = serde_json::Map::new();
            if let Some(i) = ind {
                let n = v("amostra");
                c.insert("censo2010_amostra".into(), json!(n as u64));
                if n >= f64::from(MINIMO_DA_AMOSTRA) {
                    c.insert(i.campo(), json!((v("total") / v("pesos") * 100.0).round() / 100.0));
                }
            } else {
                for k in ["srag_casos", "srag_obitos"] {
                    c.insert(k.into(), json!(v(k) as u64));
                }
            }
            (cd.clone(), c)
        })
        .collect()
}

/// O pedido ao RustGIS sem passar os bytes pelo `serde_json`: abrir e reescrever 10 MB de base64
/// gasta as 500 milhões de instruções do comando. O base64 não tem o que escapar num texto JSON,
/// então ele é copiado como veio.
#[cfg(target_arch = "wasm32")]
fn pedir(pedido: &str) -> Result<Vec<u8>, String> {
    let resposta = crate::comandos::chamar_cru(pedido)?;
    if resposta.starts_with(b"{\"error\"") {
        let v: Value = serde_json::from_slice(&resposta).unwrap_or_default();
        return Err(v["error"].as_str().unwrap_or("o RustGIS recusou o pedido").to_string());
    }
    Ok(resposta)
}

/// Roda um passo da ferramenta e lê a camada que ela devolve.
#[cfg(target_arch = "wasm32")]
fn rodar(consulta: &str, rodape: &str, dados: Option<&str>) -> Result<Value, String> {
    let inicio = format!(r#"{{"op":"gp.run","params":{{"tool":"plugin:brasildata/{FERRAMENTA}","params":{{"consulta":{}"#, json!(consulta));
    let mut pedido = String::with_capacity(inicio.len() + rodape.len() + dados.map_or(0, str::len) + 100);
    for parte in [inicio.as_str(), r#","rodape":""#, rodape, "\""] {
        pedido.push_str(parte);
    }
    if let Some(d) = dados {
        for parte in [r#","dados":""#, d, "\""] {
            pedido.push_str(parte);
        }
    }
    pedido.push_str("}}}");
    pedir(&pedido)?;
    let r = host::features(TABELA, false);
    let _ = host::run("layer.remove", json!({"layer": TABELA}));
    r
}

/// O texto do campo `bytes` da resposta do `host.fetch`.
pub fn campo_bytes(resposta: &[u8]) -> Option<&str> {
    const CAMPO: &[u8] = b"\"bytes\":\"";
    let inicio = resposta.windows(CAMPO.len()).position(|j| j == CAMPO)? + CAMPO.len();
    // O fim fica perto do fim da resposta: depois dele só pode vir o endereço.
    let resto = &resposta[inicio..];
    let fim = match resto.iter().rposition(|b| *b == b'"')? {
        f if resto[f..] == *b"\"}}" && !resto[f.saturating_sub(4096)..f].contains(&b'"') => f,
        _ => inicio_do_endereco(resto)?,
    };
    std::str::from_utf8(&resto[..fim]).ok()
}

/// Onde acaba o base64 quando o campo `url` vem depois dele.
fn inicio_do_endereco(resto: &[u8]) -> Option<usize> {
    const URL: &[u8] = b"\",\"url\"";
    let de = resto.len().saturating_sub(8192);
    resto[de..].windows(URL.len()).position(|j| j == URL).map(|i| de + i)
}

/// Um pedido de bytes, em base64. O `Err` de dentro é o pedido pendente.
#[cfg(target_arch = "wasm32")]
fn baixar(url: &str, mut p: Value) -> Result<Result<String, Value>, String> {
    p["url"] = json!(url);
    p["encoding"] = json!("base64");
    let r = pedir(&json!({"op": "host.fetch", "params": p}).to_string()).map_err(|e| {
        // Antes do 0.11.0 o RustGIS ignora a faixa e tenta o arquivo inteiro.
        if e.contains("2 MiB") || e.contains("2097152") { format!("os microdados pedem o RustGIS 0.11.0 ou mais novo ({e})") } else { e }
    })?;
    if let Some(b) = campo_bytes(&r) {
        return Ok(Ok(b.to_string()));
    }
    let v: Value = if r.len() < 65_536 { serde_json::from_slice(&r).unwrap_or_default() } else { Value::Null };
    if v["ok"]["pending"].as_bool() == Some(true) {
        return Ok(Err(v["ok"].clone()));
    }
    Err("os microdados pedem o RustGIS 0.11.0 ou mais novo".into())
}

/// Os campos da consulta `q` nos municípios. O `Err` de dentro é o pedido pendente.
#[cfg(target_arch = "wasm32")]
pub fn consultar(mut q: Value, codigos: &[String]) -> Result<Result<PorMunicipio, Value>, String> {
    q["municipios"] = json!(codigos);
    if q["fonte"].as_str() == Some("soma") {
        let pop = crate::indicadores::populacao(codigos);
        let pedido = q.clone();
        return Ok(somas(q)?.map(|s| {
            let v = |cd: &str, k: &str| s.get(cd).and_then(|m| m.get(k)).copied().unwrap_or(0.0);
            codigos
                .iter()
                .map(|cd| (cd.clone(), crate::contagem::campos(&pedido, v(cd, "total"), v(cd, "base"), pop.get(cd).copied())))
                .collect()
        }));
    }
    let ind = indicador(q["indicador"].as_str().unwrap_or_default());
    Ok(somas(q)?.map(|s| campos(codigos, &s, ind)))
}

/// Baixa o que a consulta `q` pede e soma, um grupo de linhas por vez. O `Err` de dentro é o pedido
/// pendente.
#[cfg(target_arch = "wasm32")]
pub fn somas(mut q: Value) -> Result<Result<Somas, Value>, String> {
    let url = q["url"].as_str().ok_or("a consulta não diz o endereço")?.to_string();
    macro_rules! baixar {
        ($p:expr) => {
            match baixar(&url, $p)? {
                Ok(b) => b,
                Err(pendente) => return Ok(Err(pendente)),
            }
        };
    }
    let consulta = q.to_string();
    let mut rodape = baixar!(json!({"tail": FIM}));
    let mut plano = rodar(&consulta, &rodape, None)?;
    if let Some(n) = plano["features"][0]["properties"]["falta"].as_f64() {
        rodape = baixar!(json!({"tail": n as u64}));
        plano = rodar(&consulta, &rodape, None)?;
    }
    let mut faixas: BTreeMap<u64, Vec<(u64, u64)>> = BTreeMap::new();
    for f in plano["features"].as_array().into_iter().flatten() {
        let n = |k: &str| f["properties"][k].as_f64().map(|x| x as u64).ok_or("a ferramenta não disse as faixas");
        faixas.entry(n("grupo")?).or_default().push((n("primeiro")?, n("ultimo")?));
    }
    let total: u64 = faixas.values().flatten().map(|(a, b)| b - a + 1).sum();
    if total > MAXIMO || faixas.values().map(Vec::len).sum::<usize>() > 60 {
        return Err(format!("a área pede {} MB de microdados: use uma área menor", total / 1_000_000));
    }
    // Um grupo de linhas por vez: cada chamada da ferramenta tem a sua cota de instruções.
    let mut somas = Somas::new();
    for (grupo, faixas) in faixas {
        let mut dados = String::new();
        for (a, b) in faixas {
            let bytes = baixar!(json!({"range": [a, b]}));
            dados.push_str(&format!("{a}:"));
            dados.push_str(&bytes);
            dados.push(' ');
        }
        q["grupo"] = json!(grupo);
        somar(&mut somas, &rodar(&q.to_string(), &rodape, Some(&dados))?);
    }
    Ok(Ok(somas))
}

/// O que o mapa mostra, para o campo `srag_recorte`.
pub fn recorte_srag(agente: &str, ano: i64, versao: &str) -> String {
    let rotulo = AGENTES.iter().find(|a| a.1 == agente).map_or(agente, |a| a.0);
    format!("{rotulo}, {ano} (banco de {versao})")
}

/// Quem entrou na conta do Censo 2010, para o campo `censo2010_recorte`.
pub fn recorte_censo(q: &Value) -> String {
    let rotulo = |lista: &[(&'static str, &'static str)], campo: &str| {
        lista.iter().skip(1).find(|(_, v)| q[campo].as_str() == Some(v)).map(|(r, _)| r.to_lowercase())
    };
    let mut partes: Vec<String> = [
        rotulo(&SEXOS, "sexo"),
        rotulo(&CORES, "cor").map(|c| format!("cor {c}")),
        rotulo(&SITUACOES, "situacao").map(|s| format!("área {s}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    match (q["idade_min"].as_f64(), q["idade_max"].as_f64()) {
        (Some(a), Some(b)) => partes.push(format!("de {a} a {b} anos")),
        (Some(a), None) => partes.push(format!("{a} anos ou mais")),
        (None, Some(b)) => partes.push(format!("até {b} anos")),
        _ => {}
    }
    if partes.is_empty() { "todas as pessoas".into() } else { partes.join(", ") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodifica_base64() {
        assert_eq!(de_base64("UEFSMQ==").unwrap(), b"PAR1");
        assert_eq!(de_base64("AP+A").unwrap(), [0, 255, 128]);
        assert!(de_base64("a b").is_none());
    }

    #[test]
    fn recorta_os_bytes_da_resposta() {
        assert_eq!(campo_bytes(br#"{"ok":{"bytes":"UEFSMQ==","url":"https://x.br/a"}}"#), Some("UEFSMQ=="));
        assert_eq!(campo_bytes(br#"{"ok":{"url":"https://x.br/a","bytes":"UEFSMQ=="}}"#), Some("UEFSMQ=="));
        assert_eq!(campo_bytes(br#"{"ok":{"pending":true,"url":"https://x.br/a"}}"#), None);
    }

    #[test]
    fn acha_a_versao_mais_nova_da_srag() {
        let p = format!(
            "\"{PASTA_SRAG}2025/INFLUD25-07-12-2026.csv\" \"{PASTA_SRAG}2025/INFLUD25-07-12-2026.parquet\" {PASTA_SRAG}2026/INFLUD26-14-12-2026.parquet"
        );
        let (ano, url, versao) = arquivo_srag(&p, None).unwrap();
        assert_eq!((ano, versao.as_str()), (2026, "14/12/2026"));
        assert!(url.ends_with("/2026/INFLUD26-14-12-2026.parquet"));
        assert_eq!(arquivo_srag(&p, Some(2025)).unwrap().2, "07/12/2026");
        assert!(arquivo_srag(&p, Some(2018)).is_none());
    }

    #[test]
    fn soma_os_grupos_e_esconde_a_amostra_pequena() {
        let camada = |cd: Value, total: f64, n: u32| json!({"features": [{"properties": {"cd_mun": cd, "total": total, "pesos": 100.0, "amostra": n}}]});
        let mut s = BTreeMap::new();
        somar(&mut s, &camada(json!("3171303"), 1000.0, 20));
        somar(&mut s, &camada(json!(3171303), 3000.0, 15));
        somar(&mut s, &camada(json!("3100104"), 3000.0, 29));
        let codigos: Vec<String> = ["3171303", "3100104", "3100203"].map(String::from).to_vec();
        let c = campos(&codigos, &s, indicador("renda"));
        assert_eq!((&c["3171303"]["censo2010_renda"], &c["3171303"]["censo2010_amostra"]), (&json!(20.0), &json!(35)));
        assert!(!c["3100104"].contains_key("censo2010_renda") && c["3100203"]["censo2010_amostra"] == json!(0));
        assert_eq!(campos(&codigos, &BTreeMap::new(), None)["3100203"]["srag_casos"], json!(0));
    }

    #[test]
    fn o_recorte_vira_codigos() {
        let r = Recorte::de(&json!({"sexo": "mulheres", "cor": "negra", "situacao": "todas", "idade_max": 40}));
        assert_eq!(r.codigos, [("V0601", &[2.0][..]), ("V0606", &[2.0, 4.0][..])]);
        assert_eq!((r.idade_min, r.idade_max), (0.0, 40.0));
        let q = json!({"sexo": "mulheres", "cor": "negra", "situacao": "todas", "idade_min": 25, "idade_max": 40});
        assert_eq!(recorte_censo(&q), "mulheres, cor preta ou parda, de 25 a 40 anos");
        assert_eq!(recorte_censo(&json!({})), "todas as pessoas");
        assert_eq!(INDICADORES[3].campo(), "censo2010_ensino_medio");
        assert!(indicador("renda").is_some() && indicador("2010: ensino superior completo, 25 anos ou mais (%)").is_some());
    }
}
