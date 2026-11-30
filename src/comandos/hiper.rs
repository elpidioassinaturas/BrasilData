//! Os comandos do menu Hiperespectral (tópico Imagens de satélite) que leem os GeoTIFFs do EMIT
//! ([`crate::emit_l2b`]): a cobertura fracionada da superfície e o metano, mais a conta das cenas
//! de cada sensor hiperespectral na área. Num arquivo à parte do `comandos.rs` (usa as funções dele
//! pelo `super`), como o [`super::agora`].

use rustgis_plugin::{Request, Value, host, json};

use super::{
    PedidoAsf, area_com_login, area_simplificada, avisar, baixar_inteiros, buscar_bytes, buscar_varios, ferramenta, grade_para, mosaicar,
    nomes, recortar, remover, retangulo, sob_as_linhas,
};
use crate::datas::Data;
use crate::emit_l2b::{self, Cena, Fracao, Passagem, Produto};
use crate::grade::{GRADE, Grade};
use crate::{AREA, PREFIXO, falha_passageira};

/// O erro de um pedido ao catálogo da NASA, com o que fazer.
fn erro_do_cmr(e: String) -> String {
    if falha_passageira(&e) || e.contains("timeout") {
        format!("o catálogo da NASA (CMR) não respondeu agora: tente de novo daqui a pouco ({e})")
    } else {
        e
    }
}

/// As plumas de metano no retângulo `c`, do JSON do CMR (poucas: o JSON serve), ou o pedido pendente.
fn plumas_no_cmr(c: [f64; 4]) -> Result<Result<Vec<Cena>, Value>, String> {
    let col = Produto::Plumas.colecoes()[0];
    let mut paginas: Vec<Value> = Vec::new();
    for pagina in 1..=emit_l2b::MAX_PAGINAS {
        let r = match buscar_varios(&[emit_l2b::url_busca(col, c, None, None, pagina)]).map_err(erro_do_cmr)? {
            Ok(mut r) => r.remove(0),
            Err(pendente) => return Ok(Err(pendente)),
        };
        if !r["feed"]["entry"].is_array() {
            return Err("o catálogo da NASA (CMR) não devolveu a lista das plumas: tente de novo daqui a pouco".into());
        }
        let cheia = emit_l2b::cheia(&r);
        paginas.push(r);
        if !cheia {
            break;
        }
        if pagina == emit_l2b::MAX_PAGINAS {
            return Err(format!(
                "há mais de {} plumas em volta da área: escolha uma área menor",
                emit_l2b::MAX_PAGINAS * emit_l2b::POR_PAGINA
            ));
        }
    }
    let refs: Vec<(u32, &Value)> = paginas.iter().map(|r| (2, r)).collect();
    Ok(Ok(emit_l2b::cenas(&refs)))
}

/// Uma lista do CMR em `formato` (csv ou kml) da coleção `col`, página a página até a que não vem
/// cheia: as respostas cruas, ou o pedido pendente (app web).
fn lista_do_l2b(
    col: (&'static str, &'static str),
    formato: &str,
    c: [f64; 4],
    nuvem: Option<u32>,
    dia: Option<Data>,
) -> Result<Result<Vec<String>, Value>, String> {
    let prefixo = emit_l2b::prefixo(col);
    let mut paginas = Vec::new();
    for pagina in 1..=emit_l2b::MAX_PAGINAS {
        let r = match buscar_bytes(&[emit_l2b::url_lista(col, formato, c, nuvem, dia, pagina)]).map_err(erro_do_cmr)? {
            Ok(mut r) => r.remove(0),
            Err(pendente) => return Ok(Err(pendente)),
        };
        let t = String::from_utf8(r).unwrap_or_default();
        if !crate::emit::eh_lista(formato, &t) {
            return Err("o catálogo da NASA (CMR) não devolveu a lista das cenas: tente de novo daqui a pouco".into());
        }
        let cheia = emit_l2b::quantas(formato, &t, &prefixo) >= emit_l2b::por_pagina(formato);
        paginas.push(t);
        if !cheia {
            return Ok(Ok(paginas));
        }
    }
    Err(format!(
        "há mais de {} cenas do EMIT em volta da área: escolha uma área menor",
        emit_l2b::MAX_PAGINAS * emit_l2b::por_pagina(formato)
    ))
}

/// As cenas do produto `p` (a cobertura ou o realce) no retângulo `c`, das versões novas para as
/// velhas, com até `nuvem`% de nuvem (se dado) e só do dia `dia` (se dado); ou o pedido pendente.
/// O KML da versão mais nova vem sem o limite de nuvem: ele diz o que ela tem, e a velha só completa
/// ([`emit_l2b::cenas_das_listas`]).
fn cenas_do_l2b(p: Produto, c: [f64; 4], nuvem: Option<u32>, dia: Option<Data>) -> Result<Result<Vec<Cena>, Value>, String> {
    let mut textos: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    for (k, col) in p.colecoes().iter().enumerate() {
        let csv = match lista_do_l2b(*col, "csv", c, nuvem, dia)? {
            Ok(l) => l,
            Err(pendente) => return Ok(Err(pendente)),
        };
        let kml = match lista_do_l2b(*col, "kml", c, if k == 0 { None } else { nuvem }, dia)? {
            Ok(l) => l,
            Err(pendente) => return Ok(Err(pendente)),
        };
        textos.push((csv, kml));
    }
    let listas: Vec<emit_l2b::Listas> = p
        .colecoes()
        .iter()
        .zip(&textos)
        .map(|(col, (csv, kml))| emit_l2b::Listas {
            colecao: *col,
            csv: csv.iter().map(String::as_str).collect(),
            kml: kml.iter().map(String::as_str).collect(),
        })
        .collect();
    Ok(Ok(emit_l2b::cenas_das_listas(&listas)))
}

/// As cenas, a passagem escolhida e as outras boas (para o aviso).
type Escolha = (Vec<Cena>, Passagem, Vec<String>);

/// A passagem do produto `p` (a cobertura ou o realce) para a área de retângulo `c`: as cenas, a
/// passagem escolhida ([`emit_l2b::escolher`]) e as outras boas, para o aviso; ou o pedido pendente.
/// Sem dia, pede antes só as cenas de até [`emit_l2b::NUVEM_DA_BUSCA`]% de nuvem (a lista fica
/// menor); se nenhuma passagem delas cobre a área ([`emit_l2b::COBRE`]), como num município estreito
/// entre duas faixas, pede de novo sem o limite e fica com a melhor das duas buscas.
fn passagem_do_emit(p: Produto, c: [f64; 4], dia: Option<Data>) -> Result<Result<Escolha, Value>, String> {
    let quando = dia.map(|d| format!(" de {}", d.texto())).unwrap_or_default();
    let limites: &[Option<u32>] = if dia.is_some() { &[None] } else { &[Some(emit_l2b::NUVEM_DA_BUSCA), None] };
    let pontos = emit_l2b::pontos_da_area(&emit_l2b::aneis_da_area(&area_simplificada(c)?), c);
    let mut melhor: Option<(Vec<Cena>, Vec<Passagem>, Passagem)> = None;
    let mut em_volta = 0;
    for limite in limites {
        let cenas = match cenas_do_l2b(p, c, *limite, dia)? {
            Ok(l) => l,
            Err(pendente) => return Ok(Err(pendente)),
        };
        em_volta = em_volta.max(cenas.len());
        let ps = emit_l2b::passagens(&cenas, &pontos);
        let Some(escolhida) = emit_l2b::escolher(&ps, dia).cloned() else { continue };
        let cobre = escolhida.cobertura >= emit_l2b::COBRE;
        if melhor.as_ref().is_none_or(|m| escolhida.cobertura > m.2.cobertura) {
            melhor = Some((cenas, ps, escolhida));
        }
        if cobre {
            break;
        }
    }
    let Some((cenas, ps, escolhida)) = melhor else {
        return Err(if em_volta == 0 {
            format!("o EMIT não tem cena{quando} em volta da área")
        } else {
            format!("nenhuma cena do EMIT{quando} cobre a área ({em_volta} cenas em volta dela)")
        });
    };
    if escolhida.cenas.len() > emit_l2b::MAX_CENAS {
        return Err(format!(
            "a passagem de {} tem {} cenas na área; o limite é {}: escolha uma área menor",
            escolhida.data.texto(),
            escolhida.cenas.len(),
            emit_l2b::MAX_CENAS
        ));
    }
    let outras = emit_l2b::outras(&ps, escolhida.data, 3);
    host::log(&format!(
        "emit: {} cenas, {} passagens; a de {}: {} cenas, {:.0}% da área, {:.0}% de nuvem",
        cenas.len(),
        ps.len(),
        escolhida.data.texto(),
        escolhida.cenas.len(),
        escolhida.cobertura * 100.0,
        escolhida.nuvem
    ));
    Ok(Ok((cenas, escolhida, outras)))
}

/// Como um raster do EMIT vai para o mapa.
struct Saida<'a> {
    /// O meio do nome do arquivo (`FRCOVBARE`, `FRCOVPVUNC`, `CH4ENH`).
    meio: &'a str,
    /// A camada que sai.
    nome: String,
    /// O fator dos valores (100: a fração de 0 a 1 vira %).
    fator: f64,
}

/// Os rasters `saidas` das `cenas` da passagem, na grade `g`, recortados pela área: cada cena posta
/// na grade, as da cobertura sem as células que a máscara de qualidade tira (`qc`), juntas (a menos
/// nublada por cima) e recortadas pelo contorno. `Some(n)` quando `n` arquivos ficaram baixando.
fn emit_na_grade(cenas: &[&Cena], saidas: &[Saida], qc: bool, g: &Grade) -> Result<Option<usize>, String> {
    let ha = nomes()?;
    let bruto =
        |c: &Cena, meio: &str| format!("{PREFIXO}EMIT {meio} {}", c.titulo.rsplit('_').find(|p| p.contains('T')).unwrap_or(&c.titulo));
    let mut meios: Vec<&str> = saidas.iter().map(|s| s.meio).collect();
    if qc {
        meios.push("FRCOVQC");
    }
    let mut pedidos: Vec<(String, String)> = Vec::new();
    for c in cenas {
        for m in &meios {
            let url = c.arquivo(m).ok_or(format!("a cena {} do EMIT não tem o arquivo {m} no catálogo", c.titulo))?;
            pedidos.push((url.to_string(), bruto(c, m)));
        }
    }
    let pares: Vec<(&str, &str)> = pedidos.iter().map(|(u, n)| (u.as_str(), n.as_str())).collect();
    let baixando = baixar_inteiros(&pares, &ha).map_err(|e| {
        // O LP DAAC às vezes responde 502 ou 503 por alguns minutos.
        if e.contains("http status: 5") || falha_passageira(&e) {
            format!("o LP DAAC da NASA não entregou um arquivo agora ({e}): tente de novo daqui a pouco")
        } else {
            e
        }
    })?;
    if baixando > 0 {
        return Ok(Some(baixando));
    }
    // As frações e o realce são contínuos: o bilinear, ou a média em células maiores que as do EMIT
    // (60 m); a máscara, o vizinho mais próximo, ou a mais frequente.
    let (continuo, classes) = if g.celula > 90.0 { ("average", "mode") } else { ("bilinear", "nearest") };
    let na_grade = |n: &str, r: &str, saida: &str| {
        host::run(
            "raster.project",
            json!({"layer": n, "crs": g.epsg, "cellSize": g.celula, "extent": GRADE, "resampling": r, "name": saida}),
        )
        .map(|_| ())
    };
    let mut temporarias: Vec<String> = Vec::new();
    let feito = (|| -> Result<(), String> {
        // As camadas de cada saída, uma por cena.
        let mut por_saida: Vec<Vec<String>> = vec![Vec::new(); saidas.len()];
        for (k, c) in cenas.iter().enumerate() {
            let mascara = if qc {
                let q = format!("{PREFIXO}EMIT: qualidade {k} na grade");
                let m = format!("{PREFIXO}EMIT: máscara {k}");
                remover(&[&q, &m])?;
                na_grade(&bruto(c, "FRCOVQC"), classes, &q)?;
                temporarias.push(q.clone());
                // Só o 0 (sem marca) fica, valendo 0; nuvem, área construída, água, neve e o sem dado saem.
                host::run("raster.function", json!({"layer": q, "function": "remap", "ranges": [[-0.5, 0.5, 0.0]], "name": m}))?;
                temporarias.push(m.clone());
                Some(m)
            } else {
                None
            };
            for (j, s) in saidas.iter().enumerate() {
                let q = format!("{PREFIXO}EMIT: {} {k} na grade", s.meio);
                remover(&[&q])?;
                na_grade(&bruto(c, s.meio), continuo, &q)?;
                temporarias.push(q.clone());
                let valida = match &mascara {
                    Some(m) => {
                        let v = format!("{PREFIXO}EMIT: {} {k} válida", s.meio);
                        remover(&[&v])?;
                        host::run("cube.reduce", crate::recorte::somar(&q, m, &v))?;
                        temporarias.push(v.clone());
                        v
                    }
                    None => q,
                };
                por_saida[j].push(valida);
            }
        }
        for (s, partes) in saidas.iter().zip(&por_saida) {
            let junto = if partes.len() == 1 {
                partes[0].clone()
            } else {
                let j = format!("{PREFIXO}EMIT: {} mosaico", s.meio);
                remover(&[&j])?;
                mosaicar(partes, &j)?;
                temporarias.push(j.clone());
                j
            };
            let cortada = format!("{PREFIXO}EMIT: {} recorte", s.meio);
            remover(&[&cortada, &s.nome])?;
            recortar(&junto, AREA, &cortada)?;
            temporarias.push(cortada.clone());
            host::run(
                "raster.function",
                json!({"layer": cortada, "function": "bandMath", "expression": format!("b1 * {}", s.fator), "name": s.nome}),
            )?;
        }
        Ok(())
    })();
    let brutos: Vec<String> = pedidos.into_iter().map(|(_, n)| n).collect();
    let fora: Vec<&str> = temporarias.iter().chain(&brutos).map(String::as_str).collect();
    remover(&fora).or_else(|e| if feito.is_err() { Ok(()) } else { Err(e) })?;
    feito.map(|()| None)
}

/// O aviso de download, comum à cobertura e ao realce.
fn aviso_de_download(o_que: &str, n: usize, base: &str) -> Value {
    let arquivos = if n == 1 { "1 arquivo".to_string() } else { format!("{n} arquivos") };
    avisar(&format!(
        "{o_que}: baixando {arquivos} do LP DAAC da NASA (de 5 a 30 MB cada). Quando aparecerem no mapa como \"{base}\", clique de novo"
    ));
    json!({"pending": n})
}

/// A média do raster `nome`, para o aviso.
fn media(nome: &str) -> Option<f64> {
    host::run("raster.info", json!({"layer": nome})).ok()?["bands"][0]["mean"].as_f64()
}

/// Um número com vírgula decimal e `casas` casas.
fn dec(v: f64, casas: usize) -> String {
    format!("{v:.casas$}").replace('.', ",")
}

/// A rampa de uma saída: o nome do RustGIS (a reserva) e as cores, de 0 ao máximo.
fn rampa(meio: &str) -> (&'static str, &'static str, [&'static str; 5]) {
    match meio {
        "FRCOVPV" => ("BrasilData: vegetação verde", "YlGn", ["255 255 229", "217 240 163", "120 198 121", "35 132 67", "0 69 41"]),
        "FRCOVNPV" => ("BrasilData: vegetação seca", "YlOrBr", ["255 255 240", "240 228 190", "212 186 128", "166 132 74", "102 77 37"]),
        "FRCOVBARE" => ("BrasilData: solo exposto", "YlOrBr", ["255 255 229", "254 227 145", "254 153 41", "204 76 2", "102 37 6"]),
        "CH4ENH" => ("BrasilData: realce do metano", "YlOrRd", ["255 255 204", "254 217 118", "253 141 60", "227 26 28", "128 0 38"]),
        _ => ("BrasilData: incerteza", "YlGnBu", ["255 255 255", "208 209 230", "150 150 200", "99 84 160", "50 0 100"]),
    }
}

/// Pinta o raster `nome` com a [`rampa`] do `meio`, de 0 a `max`.
fn pintar_emit(nome: &str, meio: &str, max: f64) {
    let (rampa, reserva, cores) = rampa(meio);
    let texto: Vec<String> = cores.iter().enumerate().map(|(i, c)| format!("{} {c}", max * i as f64 / 4.0)).collect();
    let _ = host::run("ramp.add", json!({"text": texto.join("\n"), "format": "gdal", "name": rampa}));
    if host::run("raster.symbology", json!({"layer": nome, "type": "stretch", "ramp": rampa})).is_err() {
        let _ = host::run("raster.symbology", json!({"layer": nome, "type": "stretch", "ramp": reserva}));
    }
    let _ = host::run("raster.stretch", json!({"layer": nome, "type": "custom", "min": 0, "max": max}));
}

/// O dia pedido na janela ou no script, conferido contra o começo do EMIT.
fn dia_pedido(d: Option<Data>) -> Result<Option<Data>, String> {
    d.map(|d| emit_l2b::conferir_dia(&d.texto())).transpose()
}

/// A cobertura fracionada do EMIT na área (o comando `emit-cobertura`): a fração escolhida na janela,
/// ou as três em cores, da passagem que cobre a área com menos nuvem (ou a do dia pedido), sem as
/// células que a máscara de qualidade tira, na grade do projeto, recortada pela área, em %.
pub fn cobertura_do_emit(req: &Request) -> Result<Value, String> {
    let fracao = Fracao::ler(req.str("fracao"))?;
    let incerteza = req.bool("incerteza") == Some(true);
    if incerteza && fracao == Fracao::Cores {
        return Err("a incerteza vale para uma fração só, não para as três em cores".into());
    }
    let PedidoAsf { c, celula, dia } = area_com_login(req, "a cobertura da superfície do EMIT", "do LP DAAC")?;
    let dia = dia_pedido(dia)?;
    let g = grade_para(c, celula)?;
    let (cenas, passagem, outras) = match passagem_do_emit(Produto::Cobertura, c, dia)? {
        Ok(t) => t,
        Err(pendente) => return Ok(pendente),
    };
    let escolhidas: Vec<&Cena> = passagem.cenas.iter().map(|&i| &cenas[i]).collect();
    let d = passagem.data;
    let mut saidas: Vec<Saida> =
        fracao.arquivos().iter().map(|m| Saida { meio: m, nome: emit_l2b::camada_da_fracao(m, d), fator: 100.0 }).collect();
    let incertezas: Vec<String> = fracao.arquivos().iter().map(|m| format!("{m}UNC")).collect();
    if incerteza {
        for (m, u) in fracao.arquivos().iter().zip(&incertezas) {
            saidas.push(Saida { meio: u, nome: emit_l2b::camada_da_incerteza(m, d), fator: 100.0 });
        }
    }
    if let Some(n) = emit_na_grade(&escolhidas, &saidas, true, &g)? {
        return Ok(aviso_de_download("Cobertura da superfície do EMIT", n, &format!("{PREFIXO}EMIT FRCOV")));
    }
    // As três em cores; se a composição não sai (sem o GeoLibre), as três frações ficam no mapa, cada
    // uma com a sua rampa, e o aviso diz por quê.
    let mut sem_cores = String::new();
    let composicao = if fracao == Fracao::Cores {
        let nome = emit_l2b::camada_das_cores(d);
        let partes: Vec<String> = saidas.iter().map(|s| s.nome.clone()).collect();
        remover(&[&nome])?;
        match ferramenta("geolibre:composite_bands", json!({"inputs": partes}), &nome) {
            Ok(()) => {
                remover(&partes.iter().map(String::as_str).collect::<Vec<_>>())?;
                host::run("raster.symbology", json!({"layer": nome, "type": "rgb", "red": 1, "green": 2, "blue": 3}))?;
                host::run("raster.stretch", json!({"layer": nome, "type": "custom", "min": [0, 0, 0], "max": [100, 100, 100]}))?;
                Some(nome)
            }
            Err(e) => {
                host::log(&format!("emit-cobertura: composição: {e}"));
                sem_cores = if crate::sem_nuvens::ferramenta_ausente(&e) {
                    ". A composição em cores precisa do GeoLibre (a Composite Bands; instale-o no painel Ferramentas): ficaram as três frações, cada uma numa camada".to_string()
                } else {
                    format!(". A composição em cores não saiu ({e}): ficaram as três frações, cada uma numa camada")
                };
                None
            }
        }
    } else {
        None
    };
    let principal = if let Some(nome) = composicao {
        nome
    } else {
        for s in &saidas {
            pintar_emit(&s.nome, s.meio, if s.meio.ends_with("UNC") { 30.0 } else { 100.0 });
        }
        // A fração por cima da incerteza.
        if incerteza {
            let _ = host::run("layer.visibility", json!({"layer": saidas[1].nome, "visible": false}));
        }
        saidas[0].nome.clone()
    };
    sob_as_linhas(&principal)?;
    let na_media = if fracao == Fracao::Cores {
        sem_cores
    } else {
        media(&principal).map(|m| format!("; média: {} %", dec(m, 0))).unwrap_or_default()
    };
    let versoes = if passagem.velha { " (da versão 001 do produto)" } else { "" };
    let mais = if outras.is_empty() {
        String::new()
    } else {
        format!(". Outras passagens com até {:.0}% de nuvem: {}", emit_l2b::NUVEM_LIMPA, outras.join(", "))
    };
    let ressalva = if passagem.cobertura < emit_l2b::COBRE {
        format!(". A passagem cobre só {:.0}% da área; nenhuma a cobre inteira", passagem.cobertura * 100.0)
    } else {
        String::new()
    };
    let texto = format!(
        "{}: a passagem de {d}, {} cena(s) com {:.0}% de nuvem{versoes}, sem as células de nuvem, área construída e água (máscara do EMIT), na grade do projeto, {}{na_media}{ressalva}{mais}",
        principal.trim_start_matches(PREFIXO),
        escolhidas.len(),
        passagem.nuvem,
        g.texto(),
        d = d.texto(),
    );
    avisar(&texto);
    Ok(json!({"layer": principal, "date": d.texto(), "scenes": escolhidas.iter().map(|c| c.titulo.clone()).collect::<Vec<_>>(),
        "crs": format!("EPSG:{}", g.epsg), "cellSize": g.celula, "report": texto}))
}

/// O metano do EMIT na área (o comando `emit-metano`): as plumas confirmadas (contornos, de todas as
/// datas), ou o realce do metano de uma passagem.
pub fn metano_do_emit(req: &Request) -> Result<Value, String> {
    match req.str("camada").map(str::trim) {
        None | Some("plumas") => plumas_do_emit(),
        Some("realce") => realce_do_emit(req),
        Some(t) => Err(format!("camada '{t}': use \"plumas\" ou \"realce\"")),
    }
}

/// As plumas de metano confirmadas que cruzam a área (sem área, a vista), do catálogo da NASA, sem
/// login.
fn plumas_do_emit() -> Result<Value, String> {
    let (c, area) = retangulo()?;
    let cenas = match plumas_no_cmr(c)? {
        Ok(l) => l,
        Err(pendente) => return Ok(pendente),
    };
    let onde = if area { "na área" } else { "na vista" };
    remover(&[emit_l2b::PLUMAS, emit_l2b::PLUMAS_NO_RETANGULO])?;
    let nenhuma = |em_volta: usize| -> Result<Value, String> {
        let volta = if em_volta > 0 { format!(" ({em_volta} em volta dela)") } else { String::new() };
        let t = format!(
            "Plumas de metano (EMIT): nenhuma pluma confirmada {onde}{volta}. O EMIT só confirma as plumas fortes, de fontes como aterros, minas, poços e gasodutos"
        );
        avisar(&t);
        Ok(json!({"layer": null, "features": 0, "report": t}))
    };
    if cenas.is_empty() {
        return nenhuma(0);
    }
    let fc = emit_l2b::camada_das_plumas(&cenas);
    let n = if area {
        host::add_layer(emit_l2b::PLUMAS_NO_RETANGULO, fc)?;
        let n = (|| -> Result<u64, String> {
            host::run("gp.run", json!({"tool": "selectByLocation", "params": {"input": emit_l2b::PLUMAS_NO_RETANGULO, "select": AREA}}))?;
            let n = super::camada_no_projeto(emit_l2b::PLUMAS_NO_RETANGULO)?.and_then(|l| l["selected"].as_u64()).unwrap_or(0);
            if n > 0 {
                let r = host::run("select.layerFromSelection", json!({"layer": emit_l2b::PLUMAS_NO_RETANGULO}))?;
                host::run(
                    "layer.rename",
                    json!({"layer": r.get("layer").cloned().ok_or("a seleção não virou camada")?, "name": emit_l2b::PLUMAS}),
                )?;
            }
            Ok(n)
        })();
        remover(&[emit_l2b::PLUMAS_NO_RETANGULO])?;
        n?
    } else {
        host::add_layer(emit_l2b::PLUMAS, fc)?;
        cenas.len() as u64
    };
    if n == 0 {
        return nenhuma(cenas.len());
    }
    // Semitransparentes: onde as plumas de várias passagens se sobrepõem, a cor fica mais forte.
    host::run("layer.color", json!({"layer": emit_l2b::PLUMAS, "color": "#E31A1C59"}))?;
    host::run("layer.outline", json!({"layer": emit_l2b::PLUMAS, "color": "#99000D", "width": 0.8}))?;
    // As datas das plumas que ficaram (o campo data, aaaa-mm-dd).
    let mut datas: Vec<String> = host::features(emit_l2b::PLUMAS, false)?["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f["properties"]["data"].as_str().map(str::to_string))
        .collect();
    datas.sort_unstable();
    // aaaa-mm-dd vira dd/mm/aaaa.
    let texto_da = |iso: Option<&String>| match iso.map(|d| d.split('-').collect::<Vec<_>>()).as_deref() {
        Some([a, m, d]) => format!("{d}/{m}/{a}"),
        _ => String::new(),
    };
    let (primeira, ultima) = (texto_da(datas.first()), texto_da(datas.last()));
    let t = format!(
        "Plumas de metano (EMIT): {n} pluma(s) confirmada(s) {onde}, entre {primeira} e {ultima}. Os campos levam ao GeoTIFF da pluma (ppm·m) e ao JSON com a taxa de emissão, com o login Earthdata"
    );
    avisar(&t);
    Ok(json!({"layer": emit_l2b::PLUMAS, "features": n, "report": t}))
}

/// O realce do metano de uma passagem, em ppm·m, na grade do projeto e recortado pela área.
fn realce_do_emit(req: &Request) -> Result<Value, String> {
    let PedidoAsf { c, celula, dia } = area_com_login(req, "o realce do metano do EMIT", "do LP DAAC")?;
    let dia = dia_pedido(dia)?;
    let g = grade_para(c, celula)?;
    let (cenas, passagem, outras) = match passagem_do_emit(Produto::Realce, c, dia)? {
        Ok(t) => t,
        Err(pendente) => return Ok(pendente),
    };
    let escolhidas: Vec<&Cena> = passagem.cenas.iter().map(|&i| &cenas[i]).collect();
    let d = passagem.data;
    let nome = emit_l2b::camada_do_realce(d);
    let saidas = [Saida { meio: "CH4ENH", nome: nome.clone(), fator: 1.0 }];
    if let Some(n) = emit_na_grade(&escolhidas, &saidas, false, &g)? {
        return Ok(aviso_de_download("Realce do metano do EMIT", n, &format!("{PREFIXO}EMIT CH4ENH")));
    }
    // O realce abaixo de 0 é ruído do filtro: transparente.
    host::run("raster.mask", json!({"layer": nome, "min": 0, "max": 1.0e6}))?;
    pintar_emit(&nome, "CH4ENH", 1500.0);
    sob_as_linhas(&nome)?;
    let maximo = host::run("raster.info", json!({"layer": nome})).ok().and_then(|i| i["bands"][0]["max"].as_f64());
    let pico = maximo.map(|m| format!("; o maior valor: {} ppm·m", dec(m, 0))).unwrap_or_default();
    let mais = if outras.is_empty() {
        String::new()
    } else {
        format!(". Outras passagens com até {:.0}% de nuvem: {}", emit_l2b::NUVEM_LIMPA, outras.join(", "))
    };
    let texto = format!(
        "{}: a passagem de {}, {} cena(s) com {:.0}% de nuvem, na grade do projeto, {}{pico}. Acima de uns 500 ppm·m pode ser uma pluma; abaixo, quase sempre ruído do filtro, de superfícies claras ou escuras{mais}",
        nome.trim_start_matches(PREFIXO),
        d.texto(),
        escolhidas.len(),
        passagem.nuvem,
        g.texto(),
    );
    avisar(&texto);
    Ok(json!({"layer": nome, "date": d.texto(), "scenes": escolhidas.iter().map(|c| c.titulo.clone()).collect::<Vec<_>>(),
        "crs": format!("EPSG:{}", g.epsg), "cellSize": g.celula, "report": texto}))
}

/// O catálogo estático da Tanager (Planet), aberto e com CORS.
const TANAGER: &str = "https://www.planet.com/data/stac/tanager-core-imagery/catalog.json";

/// As contagens do CMR: (sensor, produto, nome curto, versão, como pedir, no BrasilData).
const NO_CMR: [(&str, &str, &str, &str, &str, &str); 5] = [
    (
        "EMIT (NASA/JPL)",
        "Refletância da superfície L2A, 285 bandas, 60 m (versão 002)",
        "EMITL2ARFL",
        "002",
        "login Earthdata (grátis); netCDF de quase 2 GB por cena, que o RustGIS lê só pelo GDAL",
        "Cenas hiperespectrais do EMIT (os contornos)",
    ),
    (
        "EMIT (NASA/JPL)",
        "Refletância da superfície L2A (versão 001, parte repete a 002)",
        "EMITL2ARFL",
        "001",
        "login Earthdata (grátis); netCDF",
        "Cenas hiperespectrais do EMIT (os contornos)",
    ),
    (
        "EMIT (NASA/JPL)",
        "Cobertura fracionada L2B: vegetação verde, seca e solo exposto, 60 m (versão 002)",
        "EMITL2BFRCOV",
        "002",
        "login Earthdata (grátis); GeoTIFF",
        "Cobertura da superfície (EMIT)",
    ),
    (
        "EMIT (NASA/JPL)",
        "Plumas de metano confirmadas L2B (versão 002)",
        "EMITL2BCH4PLM",
        "002",
        "contornos abertos no catálogo; GeoTIFF com o login Earthdata",
        "Metano (EMIT)",
    ),
    (
        "PACE OCI (NASA)",
        "Refletância da superfície L2, do ultravioleta ao infravermelho de ondas curtas, cerca de 1 km",
        "PACE_OCI_L2_SFREFL",
        "3.1",
        "login Earthdata (grátis); NetCDF, que o RustGIS ainda não lê por conta própria (opengeos/RustGIS#396)",
        "ainda não",
    ),
];

/// O nome curto de cada linha de [`NO_CMR`], para o aviso.
const CURTOS: [&str; 5] =
    ["EMIT refletância 002", "EMIT refletância 001", "EMIT cobertura fracionada", "EMIT plumas de metano", "PACE OCI"];

/// Os sensores sem catálogo aberto que o plugin consulte: (sensor, produto, como pedir).
const SEM_CATALOGO: [(&str, &str, &str); 6] = [
    (
        "EnMAP (DLR)",
        "Refletância L2A, 224 bandas, 30 m",
        "cadastro no EOWEB GeoPortal do DLR (eoweb.dlr.de) e pedido das cenas; GeoTIFF, que o RustGIS lê depois de baixado à mão",
    ),
    ("PRISMA (ASI)", "Refletância L2D, 240 bandas, 30 m", "cadastro com um projeto no portal da ASI (prisma.asi.it); HDF5"),
    (
        "DESIS (DLR e Teledyne, na Estação Espacial)",
        "Refletância L2A, 235 bandas, 30 m",
        "arquivo do DLR com cadastro; nenhuma cena do Brasil no catálogo FEDEO da ESA (29/11/2026)",
    ),
    (
        "AVIRIS (NASA/JPL, avião)",
        "Refletância, 224 bandas, de 1 a 20 m",
        "só voos de campanhas; nenhum no Brasil nos produtos do ORNL DAAC (29/11/2026)",
    ),
    ("NEON AOP (avião)", "Refletância, 426 bandas, 1 m", "só nos sítios do NEON nos Estados Unidos"),
    ("Wyvern Dragonette", "Refletância, 23 a 31 bandas, 5,3 m", "amostra aberta pequena, sem o Brasil (29/11/2026); o resto é pago"),
];

/// Quantas cenas de cada sensor hiperespectral há no retângulo da área (o comando `hiper-acesso`), e
/// como pedir cada um: o EMIT e o PACE pelo CMR, a Tanager pelo catálogo aberto da Planet; os outros,
/// o texto de como pedir. Tudo numa tabela, sem login.
pub fn acesso_hiperespectral() -> Result<Value, String> {
    let (c, area) = retangulo()?;
    let caixa = format!("{:.4},{:.4},{:.4},{:.4}", c[0], c[1], c[2], c[3]);
    let urls: Vec<String> = NO_CMR
        .iter()
        .map(|(_, _, s, v, _, _)| {
            format!("https://cmr.earthdata.nasa.gov/search/granules.umm_json?short_name={s}&version={v}&bounding_box={caixa}&page_size=0")
        })
        .collect();
    let r = match buscar_varios(&urls).map_err(erro_do_cmr)? {
        Ok(r) => r,
        Err(pendente) => return Ok(pendente),
    };
    // A Tanager à parte: se o catálogo da Planet falha, só a linha dela fica sem a conta. Cada coleção
    // diz o retângulo de cada cena (extent.spatial.bbox, depois do da coleção inteira).
    let tanager = match buscar_varios(&[TANAGER.to_string()]) {
        Ok(Ok(cat)) => {
            let colecoes: Vec<String> = cat[0]["links"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|l| l["rel"] == "child")
                .filter_map(|l| l["href"].as_str().map(str::to_string))
                .collect();
            if colecoes.is_empty() {
                None
            } else {
                match buscar_varios(&colecoes) {
                    Ok(Ok(cols)) => Some(emit_l2b::cenas_da_tanager(&cols, c)),
                    Ok(Err(pendente)) => return Ok(pendente),
                    Err(e) => {
                        host::log(&format!("tanager: {e}"));
                        None
                    }
                }
            }
        }
        Ok(Err(pendente)) => return Ok(pendente),
        Err(e) => {
            host::log(&format!("tanager: {e}"));
            None
        }
    };
    let mut linhas: Vec<Value> = Vec::new();
    let mut resumo: Vec<String> = Vec::new();
    for (((sensor, produto, _, _, como, plugin), curto), resposta) in NO_CMR.iter().zip(CURTOS).zip(&r) {
        let n = resposta["hits"].as_u64();
        linhas.push(json!({"sensor": sensor, "produto": produto, "cenas": n, "como_pedir": como, "no_brasildata": plugin}));
        resumo.push(match n {
            Some(n) => format!("{curto}: {n}"),
            None => format!("{curto}: o catálogo não disse"),
        });
    }
    let (n_tanager, cols_tanager) = match &tanager {
        Some((n, c)) => (Some(*n), c.clone()),
        None => (None, Vec::new()),
    };
    linhas.push(json!({
        "sensor": "Tanager-1 (Planet)",
        "produto": "Amostra aberta: radiância e refletância, 426 bandas, 30 m",
        "cenas": n_tanager,
        "como_pedir": format!("catálogo STAC aberto da Planet ({TANAGER}), licença CC BY 4.0{}; o resto é pago", if cols_tanager.is_empty() { String::new() } else { format!("; coleções: {}", cols_tanager.join(", ")) }),
        "no_brasildata": "ainda não",
    }));
    resumo.push(n_tanager.map_or("Tanager: o catálogo da Planet não respondeu".to_string(), |n| format!("Tanager: {n}")));
    for (sensor, produto, como) in SEM_CATALOGO {
        linhas.push(json!({"sensor": sensor, "produto": produto, "cenas": null, "como_pedir": como, "no_brasildata": "não"}));
    }
    let linhas: Vec<Value> = linhas.into_iter().map(|p| json!({"type": "Feature", "geometry": null, "properties": p})).collect();
    remover(&[emit_l2b::TABELA_ACESSO])?;
    host::add_layer(emit_l2b::TABELA_ACESSO, json!({"type": "FeatureCollection", "features": linhas}))?;
    // Sem geometria, ela não tem o que desenhar: fica escondida no mapa (e fora da legenda do layout), e a
    // tabela de atributos dela abre embaixo do mapa.
    let _ = host::run("layer.visibility", json!({"layer": emit_l2b::TABELA_ACESSO, "visible": false}));
    let _ = host::run("table.open", json!({"layer": emit_l2b::TABELA_ACESSO}));
    let onde = if area { "no retângulo da área" } else { "no retângulo da vista" };
    let t = format!(
        "Acesso aos hiperespectrais {onde}: {}. Os outros sensores (EnMAP, PRISMA, DESIS, AVIRIS, NEON, Wyvern) não têm catálogo aberto com o Brasil: a tabela {} diz como pedir cada um",
        resumo.join("; "),
        emit_l2b::TABELA_ACESSO.trim_start_matches(PREFIXO)
    );
    avisar(&t);
    Ok(json!({"layer": emit_l2b::TABELA_ACESSO, "report": t}))
}
