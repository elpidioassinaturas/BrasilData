//! Os comandos "Chuva agora (PARDIG)" e "Chuva agora (Hidroestimador, INPE)": a ligação de
//! [`crate::pardig`] e de [`crate::hidroestimador`] com o RustGIS, num arquivo à parte do
//! `comandos.rs` (usa as funções dele pelo `super`).

use rustgis_plugin::{Request, Value, host, json};

use super::{
    Pintura, area_exigida, avisar, buscar, extensao, formatar_decimal, grade_para, media_na_area, parametros_do_comando, pintar, remover,
    retangulo_cabe, tirar_janela,
};
use crate::era5;
use crate::grade::{self, GRADE};
use crate::hidroestimador::{self as hidro, Horario};
use crate::pardig::{self, Quadro};
use crate::tempo;
use crate::{AREA, falha_passageira};

/// Se o RustGIS lê só uma janela de um store Zarr (o `bbox` do `layer.addZarr`).
fn le_janela_zarr() -> Result<bool, String> {
    let lista = host::run("info.commands", json!({}))?;
    let comandos = lista.get("commands").unwrap_or(&lista);
    Ok(comandos
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["id"].as_str() == Some("layer.addZarr"))
        .and_then(|c| c["params"].as_str())
        .is_some_and(|p| p.contains("\"bbox\"")))
}

/// Por que a busca do último quadro parou: um erro ou um pedido pendente (app web).
enum Parada {
    Erro(String),
    Pendente(Value),
}

/// Os quadros do último dia com quadros, pela listagem do bucket.
fn ultimos_quadros() -> Result<Result<Vec<Quadro>, Value>, String> {
    let r = pardig::ultimos(|inicio, max| match buscar(&[pardig::url_lista(inicio, max)]) {
        Ok(Ok(r)) => {
            let r = r.into_iter().next().unwrap_or_default();
            let j = match r.get("json") {
                Some(j) => j.clone(),
                None => serde_json::from_str(r["text"].as_str().unwrap_or("{}"))
                    .map_err(|e| Parada::Erro(format!("a listagem do PARDIG não veio em JSON: {e}")))?,
            };
            Ok(pardig::quadros_da_lista(&j))
        }
        Ok(Err(p)) => Err(Parada::Pendente(p)),
        Err(e) => Err(Parada::Erro(e)),
    });
    match r {
        Ok(v) => Ok(Ok(v)),
        Err(Parada::Pendente(p)) => Ok(Err(p)),
        Err(Parada::Erro(e)) => Err(format!("não consegui listar os quadros do PARDIG no Google Cloud Storage: {e}")),
    }
}

/// A chuva agora do PARDIG ([`pardig`]): a janela da área no quadro mais recente (ou no da hora
/// pedida), em mm/h, posta na grade do projeto e recortada pela área.
pub(super) fn chuva_agora(req: &Request) -> Result<Value, String> {
    let celula = req.f64("celula");
    if let Some(m) = celula {
        grade::conferir_celula(m)?;
    }
    let c = area_exigida(None)?;
    if !le_janela_zarr()? {
        return Err("a chuva do PARDIG precisa de um RustGIS que leia só a janela da área de um store Zarr (layer.addZarr com bbox, da 0.7.0 em diante): cada quadro cobre o mundo a 10 km".into());
    }
    let janela = pardig::janela(c)
        .ok_or("a área cruza o meridiano de Greenwich, e o PARDIG guarda a longitude de 0 a 360°: divida a área em duas")?;
    // Os quadros a tentar, do mais novo para trás: o pedido, ou os dois últimos do bucket (um
    // lote recém-publicado pode estar incompleto).
    let candidatos: Vec<Quadro> = match req.str("quando").map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => vec![
            Quadro::de_brasilia(t)
                .ok_or_else(|| format!("a hora é dd/mm/aaaa hh:mm, no horário de Brasília (por exemplo 16/11/2026 07:30), não '{t}'"))?,
        ],
        None => match ultimos_quadros()? {
            Ok(v) if v.is_empty() => return Err("não achei nenhum quadro do PARDIG de 2026 em diante no bucket".into()),
            Ok(v) => v.into_iter().rev().take(2).collect(),
            Err(p) => return Ok(p),
        },
    };
    let mut erro = String::new();
    let mut lido = None;
    for q in candidatos {
        let o = pardig::origem(q).ok_or("o PARDIG começa em 01/01/1999")?;
        let nome_da_janela = pardig::janela_lida(q);
        if extensao(&nome_da_janela)?.is_some_and(|e| retangulo_cabe(c, e)) {
            lido = Some((q, o, nome_da_janela));
            break;
        }
        tirar_janela(&nome_da_janela)?;
        let mut pedido = json!({"url": o.url, "variable": pardig::VARIAVEL, "bbox": janela, "name": nome_da_janela});
        if let Some(p) = o.passo {
            pedido["index"] = json!({"time": p});
        }
        match host::run("layer.addZarr", pedido) {
            Ok(r) if r.get("pending").and_then(Value::as_bool) == Some(true) => {
                avisar(&format!("Chuva agora (PARDIG, {}): lendo a área no quadro; a camada vem quando chegar", q.brasilia()));
                return Ok(json!({"pending": 1}));
            }
            Ok(_) => {
                lido = Some((q, o, nome_da_janela));
                break;
            }
            Err(e) => {
                tirar_janela(&nome_da_janela)?;
                erro = if e.contains("404") || e.contains("not found") || e.contains("No such") {
                    format!("o PARDIG não tem o quadro de {} (horário de Brasília)", q.brasilia())
                } else if falha_passageira(&e) || e.contains("timeout") {
                    format!("o Google Cloud Storage não respondeu agora: tente de novo daqui a pouco ({e})")
                } else {
                    e
                };
            }
        }
    }
    let Some((q, o, nome_da_janela)) = lido else {
        return Err(erro);
    };
    let g = grade_para(c, celula)?;
    let saida = pardig::camada(q);
    let temporarias = [nome_da_janela.as_str(), pardig::EM_MM, pardig::NA_GRADE];
    remover(&[&saida])?;
    let (rn, rt) = tempo::rampa_chuva(pardig::ESCALA);
    let pintura = Pintura { rampa: (&rn, &rt), reserva: "YlGnBu", escala: (0.0, pardig::ESCALA), aceitos: (0.0, 1000.0) };
    let feito = (|| -> Result<(), String> {
        // De m/h para mm/h; o sem dado (NaN) fica de fora.
        host::run(
            "raster.function",
            json!({"layer": nome_da_janela, "function": "bandMath", "expression": "b1*1000", "name": pardig::EM_MM}),
        )?;
        host::run("raster.mask", json!({"layer": pardig::EM_MM, "min": 0.0, "max": 1000.0}))?;
        host::run(
            "raster.project",
            json!({"layer": pardig::EM_MM, "crs": g.epsg, "cellSize": g.celula, "extent": GRADE, "resampling": pardig::reamostragem(g.celula), "name": pardig::NA_GRADE}),
        )?;
        super::recortar(pardig::NA_GRADE, AREA, &saida)?;
        host::run("raster.mask", json!({"layer": saida, "min": 0.0, "max": 1000.0}))?;
        pintar(&saida, &pintura);
        Ok(())
    })();
    remover(&temporarias)?;
    feito?;
    let maxima = host::run("raster.info", json!({"layer": saida}))
        .ok()
        .and_then(|i| i["bands"][0]["max"].as_f64())
        .map(|m| format!("; máxima: {} mm/h", formatar_decimal(m)))
        .unwrap_or_default();
    avisar(&format!(
        "{saida}: a taxa de chuva estimada às {} (horário de Brasília), por IA a partir de satélites (PARDIG-{}, 0,1°), na grade do projeto, {}{}{maxima}. Dado experimental, não é alerta oficial",
        q.brasilia(),
        o.versao,
        g.texto(),
        media_na_area(&saida, "mm/h")
    ));
    Ok(
        json!({"layer": saida, "time": q.brasilia(), "utc": q.nome(), "version": o.versao, "crs": format!("EPSG:{}", g.epsg), "cellSize": g.celula}),
    )
}

/// Se o RustGIS lê um descritor GrADS (`.ctl`) pelo endereço (da 0.11.0 em diante).
fn le_grads() -> Result<bool, String> {
    Ok(parametros_do_comando("layer.addUrl")?.is_some_and(|p| p.contains(".ctl")))
}

/// O último horário do Hidroestimador no repositório do INPE: o dia de hoje vem do Open-Meteo, e
/// as listagens dos dias (UTC) em volta dele dizem o último descritor.
fn ultimo_horario() -> Result<Result<Horario, Value>, String> {
    let hoje = match buscar(&[era5::HOJE.to_string()])? {
        Ok(r) => r
            .first()
            .and_then(|r| r.get("json"))
            .and_then(era5::hoje)
            .ok_or("o Open-Meteo não disse o dia de hoje: diga a hora (dd/mm/aaaa hh:mm)")?,
        Err(p) => return Ok(Err(p)),
    };
    for d in hidro::dias_a_listar(hoje) {
        let r = match buscar(&[hidro::url_lista(d)]) {
            Ok(Ok(r)) => r.into_iter().next().unwrap_or_default(),
            Ok(Err(p)) => return Ok(Err(p)),
            // A pasta do mês seguinte ainda não existe (404): vai o dia anterior.
            Err(e) if e.contains("404") || e.contains("Not Found") || e.contains("not found") => continue,
            Err(e) => return Err(format!("não consegui listar os arquivos do Hidroestimador no repositório do INPE: {e}")),
        };
        if let Some(h) = hidro::ultimo_da_lista(r["text"].as_str().unwrap_or("")) {
            return Ok(Ok(h));
        }
    }
    Err("o repositório do INPE não tem nenhum arquivo do Hidroestimador de hoje nem de ontem: diga a hora (dd/mm/aaaa hh:mm)".into())
}

/// A chuva agora do Hidroestimador do INPE ([`hidro`]): a taxa de chuva do horário mais recente
/// (ou do pedido), em mm/h, posta na grade do projeto e recortada pela área. As células secas
/// ficam sem dado.
pub(super) fn chuva_do_hidroestimador(req: &Request) -> Result<Value, String> {
    let celula = req.f64("celula");
    if let Some(m) = celula {
        grade::conferir_celula(m)?;
    }
    let c = area_exigida(None)?;
    if !le_grads()? {
        return Err("a chuva do Hidroestimador precisa do RustGIS 0.11.0 ou mais novo, que lê o binário GrADS do INPE pelo endereço".into());
    }
    if !hidro::cobre(c) {
        return Err("o Hidroestimador cobre a América do Sul, de 82° O a 30,4° O e de 45° S a 13° N: a área sai disso".into());
    }
    let h = match req.str("quando").map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => {
            let h = Horario::de_brasilia(t)
                .ok_or_else(|| format!("a hora é dd/mm/aaaa hh:mm, no horário de Brasília (por exemplo 14/12/2026 12:40), não '{t}'"))?;
            if h.data < hidro::INICIO {
                return Err("o repositório do INPE guarda o Hidroestimador a partir de abril de 2025".into());
            }
            h
        }
        None => match ultimo_horario()? {
            Ok(h) => h,
            Err(p) => return Ok(p),
        },
    };
    let lido = hidro::arquivo_lido(h);
    if extensao(&lido)?.is_none() {
        tirar_janela(&lido)?;
        match host::run("layer.addUrl", json!({"url": h.url(), "name": lido, "zoom": false})) {
            Ok(r) if r.get("pending").and_then(Value::as_bool) == Some(true) => {
                avisar(&format!("Chuva agora (Hidroestimador, {}): baixando o arquivo do INPE; a camada vem quando chegar", h.brasilia()));
                return Ok(json!({"pending": 1}));
            }
            Ok(_) => {}
            Err(e) => {
                tirar_janela(&lido)?;
                return Err(if e.contains("404") || e.contains("Not Found") || e.contains("not found") {
                    format!(
                        "o INPE não tem o Hidroestimador de {} (horário de Brasília): os arquivos saem de 10 em 10 minutos, uns 15 minutos depois",
                        h.brasilia()
                    )
                } else if falha_passageira(&e) || e.contains("timeout") {
                    format!("o repositório do INPE não respondeu agora: tente de novo daqui a pouco ({e})")
                } else {
                    e
                });
            }
        }
    }
    let g = grade_para(c, celula)?;
    let saida = hidro::camada(h);
    let temporarias = [lido.as_str(), hidro::EM_MM, hidro::NA_GRADE];
    remover(&[&saida])?;
    let (rn, rt) = tempo::rampa_taxa_de_chuva(hidro::ESCALA);
    let pintura = Pintura { rampa: (&rn, &rt), reserva: "YlGnBu", escala: (0.0, hidro::ESCALA), aceitos: (0.0, 1000.0) };
    let feito = (|| -> Result<(), String> {
        // O arquivo guarda a chuva em décimos de mm/h; as células secas (0) já vêm sem dado.
        host::run("raster.function", json!({"layer": lido, "function": "bandMath", "expression": "b1 / 10", "name": hidro::EM_MM}))?;
        host::run(
            "raster.project",
            json!({"layer": hidro::EM_MM, "crs": g.epsg, "cellSize": g.celula, "extent": GRADE, "resampling": hidro::reamostragem(g.celula), "name": hidro::NA_GRADE}),
        )?;
        super::recortar(hidro::NA_GRADE, AREA, &saida)?;
        host::run("raster.mask", json!({"layer": saida, "min": 0.0, "max": 1000.0}))?;
        pintar(&saida, &pintura);
        Ok(())
    })();
    remover(&temporarias)?;
    feito?;
    let info = host::run("raster.info", json!({"layer": saida})).unwrap_or_default();
    let com_chuva = info["bands"][0]["validPixels"].as_u64().unwrap_or(0);
    let resumo = if com_chuva == 0 {
        "; sem chuva na área nesse horário".to_string()
    } else {
        let maxima = info["bands"][0]["max"].as_f64().map(|m| format!("; máxima: {} mm/h", formatar_decimal(m))).unwrap_or_default();
        format!("{}{maxima} (média e máxima só onde chove)", media_na_area(&saida, "mm/h"))
    };
    avisar(&format!(
        "{saida}: a taxa de chuva estimada pelo infravermelho do GOES-19 (Hidroestimador, INPE, cerca de 4 km), na grade do projeto, {}; as células sem chuva ficam sem cor{resumo}. É uma estimativa por satélite: erra mais nas chuvas fracas e nas nuvens frias que não chovem",
        g.texto()
    ));
    Ok(
        json!({"layer": saida, "time": h.brasilia(), "utc": h.carimbo(), "rainCells": com_chuva, "crs": format!("EPSG:{}", g.epsg), "cellSize": g.celula}),
    )
}
