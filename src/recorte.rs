//! O recorte de um raster pela área com a extensão Imagens do RustGIS desligada ([`crate::extensoes`]).
//!
//! O `raster.process clip` é da Imagens. Sem ela, o `geolibre:clip_raster_to_polygon` não serve de
//! primeira escolha: pede o GeoLibre instalado, leva 95 s em Minas Gerais a 250 m (4800 × 4019
//! células; a Imagens, menos de 1 s), troca umas 900 células da borda de Viçosa a 30 m e põe 0, um
//! valor, fora do contorno de um raster de bytes sem sem-dado declarado.
//!
//! O caminho daqui usa três comandos do próprio RustGIS que ficam sempre ligados:
//!
//! 1. `raster.rasterize` do contorno, na grade do raster: 1 nas células com o centro dentro, sem
//!    dado nas outras (a regra do clip da Imagens);
//! 2. `cube.reduce` do raster e da máscara como duas datas, com a primeira que tem valor (`first`,
//!    a do raster, que vem antes) e `minValid` 1: a célula sem valor numa das duas fica vazia;
//! 3. `raster.function bandMath` `b1`, que declara o sem-dado do clip da Imagens (o `cube.reduce`
//!    deixa NaN sem declarar, e há ferramentas do GeoLibre que não o tomam por sem-dado).
//!
//! Nada é interpolado: os valores saem iguais, célula a célula, aos do clip da Imagens. Só a
//! extensão (a do raster, e não a justa do contorno), o tipo (Float32) e a tabela de cores mudam; o
//! plugin põe o estilo depois. Este módulo monta os pedidos; quem chama o RustGIS é o `comandos.rs`.

use crate::grade::{MAX_VALORES_OPERACAO, texto_da_celula};
use serde_json::{Value, json};

/// A data do raster no `cube.reduce`, que quer uma por camada: a primeira.
const DATA_DO_RASTER: &str = "2000-01-01";
/// A da máscara, depois da do raster.
const DATA_DA_MASCARA: &str = "2001-01-01";
/// As células a partir das quais o recorte do GeoLibre demora e o plugin avisa (uns 5 s por milhão
/// de células com o contorno de um estado).
pub const CELULAS_DEMORADAS: f64 = 2.0e6;

/// O `raster.rasterize` da máscara do contorno `poligono` na grade do raster `camada`.
pub fn mascara(poligono: &str, camada: &str, nome: &str) -> Value {
    json!({"layer": poligono, "grid": camada, "name": nome})
}

/// O `raster.rasterize` da máscara só no retângulo do contorno, com as células do raster.
///
/// Serve a um raster maior que o limite do `cube.reduce` (32 milhões de valores no desktop), como o
/// mosaico de quatro tiles do Copernicus em volta de um município.
///
/// Args:
///     poligono: a camada do contorno.
///     inteira: a resposta do `raster.rasterize` de [`mascara`], que diz o sistema, o canto e a
///         célula do raster.
///     nome: o nome da máscara nova.
///
/// Returns:
///     O pedido, ou `None` se o sistema do raster não tem código EPSG.
pub fn mascara_menor(poligono: &str, inteira: &Value, nome: &str) -> Option<Value> {
    let epsg: u32 = inteira["crs"].as_str()?.strip_prefix("EPSG:")?.parse().ok()?;
    let (canto, celula) = (&inteira["corner"], &inteira["cellSize"]);
    let par = |v: &Value| v.as_array().is_some_and(|a| a.len() == 2 && a.iter().all(Value::is_number));
    (par(canto) && par(celula)).then(|| json!({"layer": poligono, "crs": epsg, "cellSize": celula, "origin": canto, "name": nome}))
}

/// O `cube.reduce` que deixa os valores do raster só onde a máscara tem valor. A grade que sai é a
/// da primeira camada da lista.
///
/// Args:
///     camada: o raster, de uma banda.
///     mascara: a camada da máscara (o id).
///     menor: se a máscara é a de [`mascara_menor`], cuja grade é a que sai.
///     nome: o nome da camada nova.
pub fn combinar(camada: &str, mascara: &Value, menor: bool, nome: &str) -> Value {
    let (camadas, datas) = if menor {
        (json!([mascara, camada]), [DATA_DA_MASCARA, DATA_DO_RASTER])
    } else {
        (json!([camada, mascara]), [DATA_DO_RASTER, DATA_DA_MASCARA])
    };
    json!({"layers": camadas, "dates": datas, "stat": "first", "order": "date", "minValid": 1, "name": nome})
}

/// O `cube.reduce` que tira a banda `banda` (a primeira é 0) de um raster de `bandas` bandas, como
/// estava: as bandas fazem de datas, e só a dela entra. O `bandMath` deixaria vazia a célula que
/// outra banda não tem.
pub fn so_a_banda(camada: &str, banda: usize, bandas: usize, nome: &str) -> Value {
    let data = |i: usize| format!("{}-01-01", 2000 + i);
    let datas: Vec<String> = (0..bandas).map(data).collect();
    json!({"layer": camada, "dates": datas, "start": data(banda), "end": data(banda), "stat": "first", "order": "date", "name": nome})
}

/// O `raster.function` que copia a banda única da camada `camada` com o sem-dado declarado.
pub fn declarar_sem_dado(camada: &str, nome: &str) -> Value {
    json!({"layer": camada, "function": "bandMath", "expression": "b1", "name": nome})
}

/// O `cube.reduce` que junta rasters da mesma grade, com o primeiro que tem valor em cada célula, como
/// o `raster.mosaic` da Imagens: a média inventaria classes na emenda (no WorldCover de Minas Gerais,
/// 655 células com 15, 25, 23,3…).
///
/// Args:
///     entradas: os rasters, na ordem em que valem.
///     estatistica: a do `cube.reduce` onde eles se sobrepõem.
///     nome: o nome da camada nova.
pub fn juntar(entradas: &[String], estatistica: &str, nome: &str) -> Value {
    // O cube.reduce quer uma data por camada: datas quaisquer, na ordem das entradas.
    let datas: Vec<String> = (0..entradas.len()).map(|i| format!("{}-01-01", 2000 + i)).collect();
    let mut p = json!({"layers": entradas, "dates": datas, "stat": estatistica, "name": nome});
    if estatistica == "first" {
        p["order"] = json!("date");
    }
    p
}

/// O `cube.reduce` que soma dois rasters da mesma grade (duas datas); a célula sem valor num deles
/// fica vazia.
pub fn somar(a: &str, b: &str, nome: &str) -> Value {
    json!({"layers": [a, b], "dates": [DATA_DO_RASTER, DATA_DA_MASCARA], "stat": "sum", "minValid": 1, "name": nome})
}

/// Os `raster.project` que põem tiles em longitude e latitude (os do Copernicus, baixados inteiros)
/// na janela do contorno, todos na mesma rede de células, sem reamostrar: a célula do vizinho mais
/// próximo cai no centro da do tile. Com eles na mesma grade, o [`juntar`] serve.
///
/// O `geolibre:mosaic`, que une tiles de extensões diferentes, não toma o `PixelIsPoint` do Copernicus
/// e os põe meia célula (15 m) para leste e para baixo.
///
/// Args:
///     tiles: o nome e a resposta do `raster.info` de cada tile.
///     poligono: a camada do contorno.
///     nome: o nome da camada nova de cada um (a do índice).
///
/// Returns:
///     Os pedidos, ou `None` se os tiles não estão no EPSG:4326 ou não têm a mesma rede de células.
pub fn tiles_na_janela(tiles: &[(String, Value)], poligono: &str, nome: impl Fn(usize) -> String) -> Option<Vec<Value>> {
    let rede = |i: &Value| -> Option<[f64; 4]> {
        if i["crs"] != "EPSG:4326" || !i["overviewOf"].is_null() {
            return None;
        }
        let cel = |k: usize| i["cellSize"][k].as_f64().filter(|c| *c > 0.0);
        Some([i["extent"]["west"].as_f64()?, i["extent"]["north"].as_f64()?, cel(0)?, cel(1)?])
    };
    let [oeste, norte, cx, cy] = rede(&tiles.first()?.1)?;
    let inteiro = |d: f64, c: f64| ((d / c) - (d / c).round()).abs() < 1e-3;
    let mesma_rede = |i: &Value| {
        rede(i).is_some_and(|[o, n, x, y]| {
            (x / cx - 1.0).abs() < 1e-6 && (y / cy - 1.0).abs() < 1e-6 && inteiro(o - oeste, cx) && inteiro(n - norte, cy)
        })
    };
    if !tiles.iter().all(|(_, i)| mesma_rede(i)) {
        return None;
    }
    let pedido = |(k, (tile, _)): (usize, &(String, Value))| json!({"layer": tile, "cellSize": [cx, cy], "origin": [oeste, norte], "extent": poligono, "resampling": "nearest", "name": nome(k)});
    Some(tiles.iter().enumerate().map(pedido).collect())
}

/// O aviso de que o mosaico dos tiles foi do `geolibre:mosaic`.
pub const AVISO_DO_MOSAICO: &str = "Os tiles foram juntados pelo GeoLibre, que pode deixá-los meia célula (cerca de 15 m no Copernicus) fora do lugar. Com a extensão Imagens ligada (Plugins › Extensões), ou numa área menor, isso não acontece";

/// A mensagem de um mosaico que não saiu.
///
/// Args:
///     erro: o erro do `cube.reduce`.
///     na_grade: se os blocos estão na grade do projeto, em que uma célula maior também resolve (os
///         tiles do Copernicus ficam na célula deles).
pub fn mosaico_nao_saiu(erro: &str, na_grade: bool) -> String {
    format!(
        "os blocos da área não se juntaram com a extensão Imagens do RustGIS desligada ({}). Ligue a Imagens em Plugins › Extensões e clique de novo, ou use uma área menor{}",
        motivo(erro),
        if na_grade { " ou uma célula maior" } else { "" }
    )
}

/// Quantos valores o `cube.reduce` aceita no app web; no desktop são [`MAX_VALORES_OPERACAO`].
const MAX_VALORES_NO_WEB: f64 = 8e6;
/// Quantas células um raster pode ter no app web, com ou sem a extensão Imagens.
const MAX_CELULAS_NO_WEB: f64 = 32e6;
/// Quanto o retângulo da área pode passar do do contorno, que é o que a máscara menor recorta. Sem a
/// folga, áreas que cabem seriam recusadas; com ela, uma área retangular nessa faixa (de 8 a 9,2
/// milhões de células no app web) ainda falha depois de baixar.
const FOLGA_DO_CONTORNO: f64 = 1.15;

/// O tamanho de uma leitura em blocos, em células, mais ou menos.
#[derive(Clone, Copy)]
pub struct Tamanho {
    /// Da grade do projeto, que pode ser maior que a área: cada bloco é posto nela inteira.
    pub grade: f64,
    /// Do retângulo da área.
    pub area: f64,
    /// A célula da grade, em metros.
    pub celula: f64,
    /// Quantos blocos a área toca.
    pub blocos: usize,
}

/// Por que a leitura em blocos não cabe no RustGIS, perguntado antes de baixar os blocos: o RustGIS
/// desfaz a volta que dá erro, e os blocos já baixados ficariam no mapa.
///
/// Sem a extensão Imagens, vários blocos se juntam na grade inteira; um só é recortado no retângulo
/// do contorno e, no desktop, pode ir pelo GeoLibre (no app web, o GeoLibre
/// não aceita uma camada feita no mesmo comando).
///
/// Args:
///     t: o tamanho da leitura.
///     imagens: se a extensão Imagens está ligada.
///     geolibre: o que o `gp.geolibre` respondeu (`web` e `tools`), ou nulo se ele falhou.
///
/// Returns:
///     A mensagem, ou `None` se cabe.
pub fn nao_cabe(t: Tamanho, imagens: bool, geolibre: &Value) -> Option<String> {
    let web = geolibre["web"] == true;
    let milhoes = |n: f64| format!("{:.1} milhões", n / 1e6).replace('.', ",");
    let celula = texto_da_celula(t.celula);
    if web && t.grade > MAX_CELULAS_NO_WEB {
        return Some(format!(
            "use uma célula maior, ou uma área menor e refaça a grade (Grade do projeto): o app web aceita até {:.0} milhões de células, e a grade tem cerca de {}, com células de {celula}",
            MAX_CELULAS_NO_WEB / 1e6,
            milhoes(t.grade)
        ));
    }
    let limite = if web { MAX_VALORES_NO_WEB } else { MAX_VALORES_OPERACAO };
    let um_so = t.blocos == 1;
    let (celulas, maximo) = if um_so { (t.area, limite * FOLGA_DO_CONTORNO) } else { (t.grade, limite) };
    let pelo_geolibre = um_so && !web && geolibre["tools"].as_u64().is_some_and(|n| n > 0);
    (!imagens && celulas > maximo && !pelo_geolibre).then(|| {
        format!(
            "ligue a extensão Imagens do RustGIS (Plugins › Extensões) e clique de novo, ou use uma célula maior, ou uma área menor e refaça a grade (Grade do projeto). Sem a Imagens, o limite é de {:.0} milhões de células, e {} tem cerca de {}, com células de {celula}",
            limite / 1e6,
            if um_so { "esta área" } else { "a grade" },
            milhoes(celulas)
        )
    })
}

/// O aviso de que o recorte do GeoLibre demorou, se o raster tem muitas células.
///
/// Args:
///     largura, altura: as do raster, em células.
///
/// Returns:
///     O aviso, ou `None` se o raster é pequeno.
pub fn aviso_de_demora(largura: f64, altura: f64) -> Option<String> {
    (largura * altura > CELULAS_DEMORADAS).then(|| {
        format!(
            "Este raster ({largura} × {altura} células) foi recortado pelo GeoLibre, que leva minutos numa área grande (o Windows pode marcar a janela como sem resposta). Com a extensão Imagens ligada (Plugins › Extensões), o recorte leva poucos segundos"
        )
    })
}

/// O motivo de o `cube.reduce` não ter recortado, em português quando é o limite de valores dele; os
/// outros ficam como vieram.
///
/// Args:
///     erro: a mensagem do RustGIS ("34229440 cells × 1 outputs is 34229440 values, more than
///         32000000: take a smaller area…").
///
/// Returns:
///     A mensagem a mostrar.
pub fn motivo(erro: &str) -> String {
    let numero = |t: &str| t.trim().chars().take_while(char::is_ascii_digit).collect::<String>().parse::<f64>().ok();
    let (Some((antes, _)), Some((_, limite))) = (erro.split_once(" cells × "), erro.split_once("more than ")) else {
        return erro.to_string();
    };
    let celulas = antes.rsplit(' ').next().and_then(numero);
    let (Some(n), Some(l)) = (celulas, numero(limite)) else { return erro.to_string() };
    format!("o raster tem {:.1} milhões de células e o limite é de {:.0} milhões", n / 1e6, l / 1e6).replace('.', ",")
}

/// A mensagem de um recorte que não saiu por nenhum dos caminhos.
///
/// Args:
///     motivo: o erro do caminho sem a Imagens e sem o GeoLibre.
///     geolibre: o erro do GeoLibre, já em português se é o de ele não estar instalado.
pub fn nao_saiu(motivo: &str, geolibre: &str) -> String {
    format!(
        "o recorte pela área não saiu com a extensão Imagens do RustGIS desligada. Ligue a Imagens em Plugins › Extensões e clique de novo, ou use uma área menor ou uma célula maior. (Sem ela: {motivo}. Pelo GeoLibre: {geolibre})"
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_raster_vem_antes_da_mascara_nas_datas_e_a_grade_e_a_da_primeira_camada() {
        let p = combinar("raster", &json!(7), false, "saida");
        assert_eq!(p["layers"], json!(["raster", 7]));
        assert_eq!(p["dates"], json!(["2000-01-01", "2001-01-01"]));
        assert_eq!((p["stat"].as_str(), p["order"].as_str(), p["minValid"].as_i64()), (Some("first"), Some("date"), Some(1)));
        let p = combinar("raster", &json!(7), true, "saida");
        assert_eq!(p["layers"], json!([7, "raster"]));
        assert_eq!(p["dates"], json!(["2001-01-01", "2000-01-01"]));
    }

    #[test]
    fn a_mascara_menor_fica_nas_celulas_do_raster() {
        let r = json!({"crs": "EPSG:10857", "corner": [5303750.0, 9747750.0], "cellSize": [250.0, 250.0], "layer": 3});
        let p = mascara_menor("área", &r, "m").unwrap();
        assert_eq!(p["crs"], 10857);
        assert_eq!(p["origin"], json!([5303750.0, 9747750.0]));
        assert_eq!(p["cellSize"], json!([250.0, 250.0]));
        assert!(p.get("grid").is_none() && p.get("extent").is_none());
        // Um sistema sem EPSG, ou uma resposta sem a grade: não há máscara menor.
        assert!(mascara_menor("área", &json!({"crs": "Albers", "corner": [0.0, 0.0], "cellSize": [1.0, 1.0]}), "m").is_none());
        assert!(mascara_menor("área", &json!({"crs": "EPSG:4326"}), "m").is_none());
    }

    #[test]
    fn a_soma_pede_valor_nos_dois() {
        let p = somar("a", "b", "s");
        assert_eq!((p["layers"].clone(), p["stat"].as_str(), p["minValid"].as_i64()), (json!(["a", "b"]), Some("sum"), Some(1)));
        assert!(p.get("order").is_none());
    }

    #[test]
    fn a_banda_e_a_unica_data_do_periodo() {
        let p = so_a_banda("rgb", 1, 3, "b");
        assert_eq!(p["dates"], json!(["2000-01-01", "2001-01-01", "2002-01-01"]));
        assert_eq!((p["start"].as_str(), p["end"].as_str()), (Some("2001-01-01"), Some("2001-01-01")));
    }

    #[test]
    fn so_um_raster_grande_avisa_da_demora() {
        // Viçosa a 30 m e Minas Gerais a 250 m.
        assert!(aviso_de_demora(882.0, 692.0).is_none());
        assert!(aviso_de_demora(4800.0, 4019.0).unwrap().contains("4800 × 4019"));
    }

    #[test]
    fn o_limite_de_valores_e_dito_em_portugues() {
        let e = "cube.reduce: 34229440 cells × 1 outputs is 34229440 values, more than 32000000: take a smaller area, a coarser cell size or fewer outputs";
        assert_eq!(motivo(e), "o raster tem 34,2 milhões de células e o limite é de 32 milhões");
        assert_eq!(motivo("outro erro"), "outro erro");
    }

    #[test]
    fn o_mosaico_toma_o_primeiro_que_tem_valor() {
        let p = juntar(&["a".into(), "b".into()], "first", "m");
        assert_eq!(p["layers"], json!(["a", "b"]));
        assert_eq!(p["dates"], json!(["2000-01-01", "2001-01-01"]));
        assert_eq!(p["order"], "date");
        // `order` é só do `first`: noutra estatística o RustGIS o recusa.
        assert!(juntar(&["a".into()], "max", "m").get("order").is_none());
    }

    #[test]
    fn os_tiles_vao_para_a_mesma_rede_na_janela() {
        let c = 1.0 / 3600.0;
        let tile = |oeste: f64, norte: f64, c: f64| json!({"crs": "EPSG:4326", "cellSize": [c, c], "overviewOf": null, "extent": {"west": oeste, "north": norte}});
        // Dois tiles do Copernicus: o canto a meia célula do grau.
        let (a, b) = (tile(-44.0 - c / 2.0, -20.0 + c / 2.0, c), tile(-43.0 - c / 2.0, -20.0 + c / 2.0, c));
        let tiles = vec![("t0".to_string(), a.clone()), ("t1".to_string(), b)];
        let p = tiles_na_janela(&tiles, "área", |k| format!("j{k}")).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!((p[1]["layer"].as_str(), p[1]["name"].as_str(), p[1]["extent"].as_str()), (Some("t1"), Some("j1"), Some("área")));
        // A rede é a do primeiro, nos dois.
        assert_eq!(p[0]["origin"], p[1]["origin"]);
        assert_eq!(p[0]["origin"], json!([-44.0 - c / 2.0, -20.0 + c / 2.0]));
        // Outra célula, meia célula fora, outro sistema ou uma visão reduzida: não são da mesma rede.
        let mut outro = a.clone();
        outro["crs"] = json!("EPSG:31983");
        let mut visao = a.clone();
        visao["overviewOf"] = json!([3600, 3600]);
        for x in [tile(-43.0 - c / 2.0, -20.0 + c / 2.0, c * 1.5), tile(-43.0, -20.0 + c / 2.0, c), outro, visao] {
            assert!(tiles_na_janela(&[("t0".into(), a.clone()), ("t1".into(), x)], "área", |k| k.to_string()).is_none());
        }
        assert!(tiles_na_janela(&[], "área", |k| k.to_string()).is_none());
    }

    fn tamanho(grade: f64, area: f64, blocos: usize) -> Tamanho {
        Tamanho { grade: grade * 1e6, area: area * 1e6, celula: 30.0, blocos }
    }

    #[test]
    fn varios_blocos_contam_a_grade_inteira() {
        let (web, desktop) = (json!({"web": true, "tools": 1063}), json!({"web": false, "tools": 1063}));
        // Lagoa da Confusão (TO), 2 blocos e 18,7 milhões de células: só o app web recusa.
        let e = nao_cabe(tamanho(18.7, 18.7, 2), false, &web).unwrap();
        assert!(e.starts_with("ligue a extensão Imagens"), "{e}");
        assert!(e.ends_with("8 milhões de células, e a grade tem cerca de 18,7 milhões, com células de 30 m"), "{e}");
        assert_eq!(nao_cabe(tamanho(18.7, 18.7, 2), false, &desktop), None);
        assert_eq!(nao_cabe(tamanho(18.7, 18.7, 2), true, &web), None);
        assert_eq!(nao_cabe(tamanho(7.9, 7.9, 2), false, &web), None);
        // Uma área menor na grade da anterior: os blocos ainda vão para a grade inteira.
        assert!(nao_cabe(tamanho(18.7, 3.0, 2), false, &web).is_some());
        // No desktop, a junção não tem o GeoLibre.
        assert!(nao_cabe(tamanho(33.0, 33.0, 2), false, &desktop).is_some_and(|e| e.contains("32 milhões")));
        // Sem a resposta do `gp.geolibre`, vale o limite do desktop.
        assert_eq!(nao_cabe(tamanho(18.7, 18.7, 2), false, &Value::Null), None);
    }

    #[test]
    fn um_bloco_so_conta_a_area_e_no_desktop_pode_ir_pelo_geolibre() {
        let (web, desktop) = (json!({"web": true, "tools": 1063}), json!({"web": false, "tools": 1063}));
        assert!(nao_cabe(tamanho(26.7, 26.7, 1), false, &web).is_some_and(|e| e.contains("esta área tem cerca de 26,7")));
        assert_eq!(nao_cabe(tamanho(26.7, 3.0, 1), false, &web), None);
        // O contorno pode caber quando o retângulo passa por pouco.
        assert_eq!(nao_cabe(tamanho(8.5, 8.5, 1), false, &web), None);
        assert_eq!(nao_cabe(tamanho(50.0, 50.0, 1), false, &desktop), None);
        assert!(nao_cabe(tamanho(50.0, 50.0, 1), false, &json!({"web": false, "tools": 0})).is_some());
    }

    #[test]
    fn no_app_web_a_imagens_nao_resolve_uma_grade_grande_demais() {
        let web = json!({"web": true, "tools": 0});
        for imagens in [false, true] {
            let e = nao_cabe(tamanho(40.0, 3.0, 1), imagens, &web).unwrap();
            assert!(e.starts_with("use uma célula maior") && !e.contains("Imagens"), "{e}");
        }
        assert_eq!(nao_cabe(tamanho(40.0, 40.0, 2), true, &json!({"web": false, "tools": 0})), None);
    }

    #[test]
    fn a_mensagem_diz_o_que_ligar() {
        let t = nao_saiu("motivo", "outro");
        assert!(t.contains("Plugins › Extensões") && t.contains("motivo") && t.contains("outro"));
        assert!(mosaico_nao_saiu("motivo", true).ends_with("área menor ou uma célula maior"));
        assert!(mosaico_nao_saiu("motivo", false).ends_with("área menor"));
    }
}
