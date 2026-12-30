//! Os censos do IBGE: os endereços que o plugin pede e a leitura das respostas.
//!
//! - **Municípios da área:** o WFS do IBGE com só os códigos (`propertyName`, sem geometria).
//! - **Valores por município:** a API de agregados (SIDRA), `servicodados.ibge.gov.br/api/v3`:
//!   Censo Demográfico 2022 (tabela 4714) e Censo Agropecuário 2017 (tabela 6753); e, para a
//!   fonte do Censo Agropecuário, as tabelas dele em [`AGRO`].
//! - **Contornos:** a Malha Municipal 2025 (o WFS do IBGE) pelo retângulo da área, que o RustGIS
//!   baixa sem passar pelo plugin.
//! - **Setores censitários de 2022:** um GeoPackage por estado, com os agregados básicos.

use serde_json::Value;
use std::collections::HashMap;

/// Os municípios que cruzam `c`: só código, nome e UF, sem geometria (poucos KB).
pub fn url_municipios(c: [f64; 4]) -> String {
    format!(
        "https://geoservicos.ibge.gov.br/geoserver/wfs?service=WFS&version=2.0.0&request=GetFeature&typeNames=CGMAT:qg_2022_030_munic&outputFormat=application/json&propertyName=cd_mun,nm_mun,sigla_uf&bbox={:.6},{:.6},{:.6},{:.6},EPSG:4674",
        c[0], c[1], c[2], c[3]
    )
}

/// Os municípios de uma resposta de [`url_municipios`]: `(código, nome, UF)`, sem repetição.
pub fn municipios(resposta: &Value) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    // Num conjunto: procurar cada um na lista custava, num estado, parte da cota do comando.
    let mut vistos = std::collections::BTreeSet::new();
    for f in resposta["features"].as_array().into_iter().flatten() {
        let p = &f["properties"];
        let (Some(cd), Some(nm), Some(uf)) = (p["cd_mun"].as_str(), p["nm_mun"].as_str(), p["sigla_uf"].as_str()) else {
            continue;
        };
        if vistos.insert(cd) {
            out.push((cd.to_string(), nm.to_string(), uf.to_string()));
        }
    }
    out
}

/// As siglas das UFs de uma resposta de [`url_municipios`], em ordem, procuradas no texto dela: em
/// Minas Gerais são 390 KB, e lê-los como JSON a cada rodada do comando passava da cota de
/// instruções na janela do RustGIS. `None` se a resposta não é uma coleção de feições.
pub fn ufs_no_texto(resposta: &[u8]) -> Option<Vec<String>> {
    let texto = String::from_utf8_lossy(resposta);
    // O `"json":` sem barras é o do RustGIS, que não vem quando o documento chega cortado.
    if !texto.contains("FeatureCollection") || !texto.contains("\"json\":") {
        return None;
    }
    // Depois do nome do campo vêm só aspas (com barra, no texto dentro da resposta) e dois-pontos.
    let sigla = |r: &str| {
        let r = r.trim_start_matches(['\\', '"', ':', ' ']);
        r.get(..2).filter(|s| s.bytes().all(|b| b.is_ascii_uppercase())).map(str::to_string)
    };
    let ufs: std::collections::BTreeSet<String> = texto.split("sigla_uf").skip(1).filter_map(sigla).collect();
    Some(ufs.into_iter().collect())
}

/// Os contornos dos municípios que cruzam `c`, da Malha Municipal 2025 do IBGE (o WFS da camada
/// Municípios, o mesmo do limite oficial da área), para o RustGIS baixar: 671 KB no retângulo de
/// Viçosa. A API de malhas generaliza mesmo na qualidade máxima (em Viçosa, 455 vértices contra
/// 3.786 na Malha), e as divisas saíam grosseiras e fora do contorno da área.
pub fn url_contornos(c: [f64; 4]) -> String {
    format!(
        "https://geoservicos.ibge.gov.br/geoserver/wfs?service=WFS&version=2.0.0&request=GetFeature&typeNames=CGMAT:qg_2025_030_munic&outputFormat=application/json&bbox={:.6},{:.6},{:.6},{:.6},EPSG:4674",
        c[0], c[1], c[2], c[3]
    )
}

/// O campo `malha` da camada de indicadores feita de [`url_contornos`]: uma camada de antes, com os
/// contornos da API de malhas, é refeita, e não reaproveitada.
pub const MALHA: &str = "IBGE, Malha Municipal 2025";

/// Se a camada `l` (uma do `info.project`) tem os contornos de [`url_contornos`] para o retângulo
/// `c`: o campo `malha`, `n` municípios (quando se sabe quantos o retângulo tem) e uma extensão que
/// cobre `c`.
pub fn contornos_da_area(l: &Value, c: [f64; 4], n: Option<usize>) -> bool {
    let tem_malha = l["fields"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|f| f.split(" (").next() == Some("malha"));
    let e: Vec<f64> = l["extent"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    let cobre = matches!(e[..], [x0, y0, x1, y1] if x0 <= c[0] && y0 <= c[1] && x1 >= c[2] && y1 >= c[3]);
    tem_malha && cobre && n.is_none_or(|n| l["features"].as_u64() == Some(n as u64))
}

/// Os campos que o WFS da Malha traz e a camada de indicadores não leva: a área dele (`area_km2`)
/// faria a camada parecer do Censo, que tem um campo com esse nome, e citá-lo.
pub const CAMPOS_DO_WFS: [&str; 4] = ["cd_recorte", "quadro", "cd_uf", "area_km2"];

/// Um ponto de dentro do município `codigo`, pelo contorno embutido ([`crate::malhas`]): a média dos
/// vértices do maior anel. Num município muito côncavo ele pode cair fora, o que só tira o rótulo.
pub fn ponto_do_municipio(codigo: &str) -> Option<[f64; 2]> {
    let g = crate::malhas::geometria(codigo)?;
    let poligonos: Vec<&Value> = match g["type"].as_str() {
        Some("Polygon") => vec![&g["coordinates"]],
        Some("MultiPolygon") => g["coordinates"].as_array()?.iter().collect(),
        _ => return None,
    };
    let anel = poligonos.iter().filter_map(|p| p[0].as_array()).max_by_key(|a| a.len())?;
    let pontos: Vec<[f64; 2]> = anel.iter().filter_map(|v| Some([v[0].as_f64()?, v[1].as_f64()?])).collect();
    let n = pontos.len() as f64;
    (n > 0.0).then(|| [pontos.iter().map(|p| p[0]).sum::<f64>() / n, pontos.iter().map(|p| p[1]).sum::<f64>() / n])
}

/// Se `p` está dentro da geometria GeoJSON `g` (`Polygon` ou `MultiPolygon`): o raio par-ímpar
/// sobre todos os anéis, os buracos incluídos.
pub fn dentro(p: [f64; 2], g: &Value) -> bool {
    let poligonos: Vec<&Value> = match g["type"].as_str() {
        Some("Polygon") => vec![&g["coordinates"]],
        Some("MultiPolygon") => g["coordinates"].as_array().map(|a| a.iter().collect()).unwrap_or_default(),
        _ => return false,
    };
    let mut cruzamentos = 0;
    for anel in poligonos.iter().filter_map(|p| p.as_array()).flatten().filter_map(Value::as_array) {
        let v: Vec<[f64; 2]> = anel.iter().filter_map(|v| Some([v[0].as_f64()?, v[1].as_f64()?])).collect();
        for i in 0..v.len().saturating_sub(1) {
            let ([x0, y0], [x1, y1]) = (v[i], v[i + 1]);
            if (y0 > p[1]) != (y1 > p[1]) && p[0] < x0 + (p[1] - y0) * (x1 - x0) / (y1 - y0) {
                cruzamentos += 1;
            }
        }
    }
    cruzamentos % 2 == 1
}

/// Se a camada `l` (uma do `info.project`) é a que [`url_contornos`] acabou de trazer para `c`: os
/// campos só do WFS (`cd_recorte`), ainda sem o `malha`, `n` municípios e uma extensão que cobre `c`.
/// Uma camada de antes (a API de malhas) não tem o `cd_recorte` e é refeita.
pub fn contornos_recem_baixados(l: &Value, c: [f64; 4], n: Option<usize>) -> bool {
    let campos: Vec<&str> =
        l["fields"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|f| f.split(" (").next()).collect();
    let e: Vec<f64> = l["extent"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    let cobre = matches!(e[..], [x0, y0, x1, y1] if x0 <= c[0] && y0 <= c[1] && x1 >= c[2] && y1 >= c[3]);
    campos.contains(&"cd_recorte") && !campos.contains(&"malha") && cobre && n.is_none_or(|n| l["features"].as_u64() == Some(n as u64))
}

/// Os campos de `campos` como o Calculate Field os grava: o nome, o tipo e um CASE pelo código do
/// município. Um campo só de inteiros é `long`; com algum número com casas, `double`; senão, `text`.
pub fn campos_por_case(campos: &HashMap<String, serde_json::Map<String, Value>>) -> Vec<(String, &'static str, String)> {
    let mut nomes: Vec<&String> = Vec::new();
    let mut codigos: Vec<&String> = campos.keys().collect();
    codigos.sort();
    for cd in &codigos {
        for k in campos[*cd].keys() {
            if !nomes.contains(&k) {
                nomes.push(k);
            }
        }
    }
    let mut out = Vec::new();
    for k in nomes {
        let valores: Vec<(&String, &Value)> = codigos.iter().filter_map(|cd| campos[*cd].get(k).map(|v| (*cd, v))).collect();
        let tipo = if valores.iter().all(|(_, v)| v.is_i64() || v.is_u64()) {
            "long"
        } else if valores.iter().all(|(_, v)| v.is_number()) {
            "double"
        } else {
            "text"
        };
        let mut e = String::from("CASE cd_mun");
        for (cd, v) in valores {
            let valor = match v {
                Value::Number(n) => n.to_string(),
                Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                Value::Bool(b) => b.to_string(),
                _ => "NULL".into(),
            };
            e.push_str(&format!(" WHEN '{cd}' THEN {valor}"));
        }
        e.push_str(" ELSE NULL END");
        out.push((k.clone(), tipo, e));
    }
    out
}

/// Uma variável de uma tabela do SIDRA que vira um campo da camada.
pub struct Variavel {
    pub tabela: u32,
    pub periodo: &'static str,
    pub variavel: u32,
    /// `classificação[categoria]`, quando não é o total.
    pub classificacao: Option<&'static str>,
    pub campo: &'static str,
    /// Para o painel: o que o campo é, com a unidade.
    pub descricao: &'static str,
}

/// Os campos da camada de censos por município.
pub const VARIAVEIS: &[Variavel] = &[
    Variavel {
        tabela: 4714,
        periodo: "2022",
        variavel: 93,
        classificacao: None,
        campo: "pop_2022",
        descricao: "população residente em 2022 (pessoas)",
    },
    Variavel {
        tabela: 4714,
        periodo: "2022",
        variavel: 6318,
        classificacao: None,
        campo: "area_km2",
        descricao: "área do município (km²)",
    },
    Variavel {
        tabela: 4714,
        periodo: "2022",
        variavel: 614,
        classificacao: None,
        campo: "dens_2022",
        descricao: "densidade demográfica em 2022 (hab/km²)",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 183,
        classificacao: None,
        campo: "estab_2017",
        descricao: "estabelecimentos agropecuários em 2017",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 184,
        classificacao: None,
        campo: "area_agro_ha",
        descricao: "área dos estabelecimentos agropecuários em 2017 (ha)",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("829[46304]"),
        campo: "estab_fam",
        descricao: "estabelecimentos da agricultura familiar em 2017",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("829[46304]"),
        campo: "area_fam_ha",
        descricao: "área da agricultura familiar em 2017 (ha)",
    },
];

/// Os campos da fonte do Censo Agropecuário de 2017: os da agricultura familiar (como nos
/// censos por município), a utilização das terras, o rebanho bovino, o pessoal ocupado, as
/// máquinas, a irrigação, os agrotóxicos, a energia elétrica, a orientação técnica e o valor da
/// produção. Uma tabela por tema; a classificação escolhe a categoria (as outras ficam no total).
pub const AGRO: &[Variavel] = &[
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 183,
        classificacao: None,
        campo: "estab_2017",
        descricao: "estabelecimentos agropecuários",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 184,
        classificacao: None,
        campo: "area_agro_ha",
        descricao: "área dos estabelecimentos (ha)",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("829[46304]"),
        campo: "estab_fam",
        descricao: "estabelecimentos da agricultura familiar",
    },
    Variavel {
        tabela: 6753,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("829[46304]"),
        campo: "area_fam_ha",
        descricao: "área da agricultura familiar (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[113471]"),
        campo: "lav_temp_ha",
        descricao: "lavouras temporárias (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[113470]"),
        campo: "lav_perm_ha",
        descricao: "lavouras permanentes (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[113472]"),
        campo: "past_nat_ha",
        descricao: "pastagens naturais (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[113469]"),
        campo: "past_boa_ha",
        descricao: "pastagens plantadas em boas condições (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[40678]"),
        campo: "past_ruim_ha",
        descricao: "pastagens plantadas em más condições (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[40679]"),
        campo: "mata_app_rl_ha",
        descricao: "matas naturais de preservação permanente ou reserva legal (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[40680]"),
        campo: "mata_nat_ha",
        descricao: "outras matas naturais (ha)",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[40681]"),
        campo: "flor_plant_ha",
        descricao: "florestas plantadas (ha)",
    },
    Variavel {
        tabela: 6907,
        periodo: "2017",
        variavel: 2209,
        classificacao: Some("12443[110056]"),
        campo: "bovinos",
        descricao: "bovinos (cabeças)",
    },
    Variavel {
        tabela: 6884,
        periodo: "2017",
        variavel: 185,
        classificacao: None,
        campo: "pessoal_ocup",
        descricao: "pessoal ocupado (pessoas)",
    },
    Variavel { tabela: 6870, periodo: "2017", variavel: 1862, classificacao: None, campo: "tratores", descricao: "tratores" },
    Variavel {
        tabela: 6858,
        periodo: "2017",
        variavel: 2372,
        classificacao: None,
        campo: "estab_irrig",
        descricao: "estabelecimentos com irrigação",
    },
    Variavel {
        tabela: 6858,
        periodo: "2017",
        variavel: 2373,
        classificacao: None,
        campo: "area_irrig_ha",
        descricao: "área irrigada (ha)",
    },
    Variavel {
        tabela: 6852,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12521[111611]"),
        campo: "estab_agrotox",
        descricao: "estabelecimentos que usaram agrotóxicos",
    },
    Variavel {
        tabela: 6778,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("309[3011]"),
        campo: "estab_energia",
        descricao: "estabelecimentos com energia elétrica",
    },
    Variavel {
        tabela: 6780,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12567[113111]"),
        campo: "estab_orient",
        descricao: "estabelecimentos que recebem orientação técnica",
    },
    Variavel {
        tabela: 6897,
        periodo: "2017",
        variavel: 1999,
        classificacao: None,
        campo: "vp_mil_rs",
        descricao: "valor da produção (mil R$)",
    },
    Variavel {
        tabela: 6897,
        periodo: "2017",
        variavel: 1999,
        classificacao: Some("12547[111999]"),
        campo: "vp_veg_mil_rs",
        descricao: "valor da produção vegetal (mil R$)",
    },
    Variavel {
        tabela: 6897,
        periodo: "2017",
        variavel: 1999,
        classificacao: Some("12547[111995]"),
        campo: "vp_ani_mil_rs",
        descricao: "valor da produção animal (mil R$)",
    },
];

/// Os campos da fonte de agroecologia, do Censo Agropecuário de 2017: a agricultura e a pecuária
/// orgânicas, a associação a cooperativas e entidades, as práticas de conservação (6846), o
/// preparo do solo e o plantio direto (6856), a adubação orgânica ou química (6848), quem não usou
/// agrotóxicos (6852) e a área de sistemas agroflorestais (6881).
pub const AGROECO: &[Variavel] = &[
    Variavel {
        tabela: 6854,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("838[47123]"),
        campo: "estab_organico",
        descricao: "estabelecimentos com agricultura ou pecuária orgânica",
    },
    Variavel {
        tabela: 6854,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12598[114543]"),
        campo: "estab_associado",
        descricao: "estabelecimentos cujo produtor é associado a cooperativa, sindicato ou associação",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[112654]"),
        campo: "estab_nivel",
        descricao: "estabelecimentos com plantio em nível",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[112677]"),
        campo: "estab_rotacao",
        descricao: "estabelecimentos com rotação de culturas",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[112764]"),
        campo: "estab_pousio",
        descricao: "estabelecimentos com pousio ou descanso de solos",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[112766]"),
        campo: "estab_encostas",
        descricao: "estabelecimentos com proteção ou conservação de encostas",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[40999]"),
        campo: "estab_mata_ciliar",
        descricao: "estabelecimentos com recuperação de mata ciliar",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[41000]"),
        campo: "estab_nascentes",
        descricao: "estabelecimentos com reflorestamento para proteção de nascentes",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[41002]"),
        campo: "estab_manejo_flor",
        descricao: "estabelecimentos com manejo florestal",
    },
    Variavel {
        tabela: 6846,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12568[112767]"),
        campo: "estab_sem_pratica",
        descricao: "estabelecimentos sem nenhuma dessas práticas",
    },
    Variavel {
        tabela: 6856,
        periodo: "2017",
        variavel: 2016,
        classificacao: None,
        campo: "estab_plant_direto",
        descricao: "estabelecimentos com plantio direto na palha",
    },
    Variavel {
        tabela: 6856,
        periodo: "2017",
        variavel: 2018,
        classificacao: None,
        campo: "area_plant_direto_ha",
        descricao: "área com plantio direto na palha (ha)",
    },
    Variavel {
        tabela: 6856,
        periodo: "2017",
        variavel: 9565,
        classificacao: None,
        campo: "estab_cult_minimo",
        descricao: "estabelecimentos com cultivo mínimo",
    },
    Variavel {
        tabela: 6856,
        periodo: "2017",
        variavel: 9564,
        classificacao: None,
        campo: "estab_convencional",
        descricao: "estabelecimentos com cultivo convencional",
    },
    Variavel {
        tabela: 6848,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12522[46548]"),
        campo: "estab_adub_org",
        descricao: "estabelecimentos com adubação só orgânica",
    },
    Variavel {
        tabela: 6848,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12522[46549]"),
        campo: "estab_adub_quim_org",
        descricao: "estabelecimentos com adubação química e orgânica",
    },
    Variavel {
        tabela: 6848,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12522[46547]"),
        campo: "estab_adub_quim",
        descricao: "estabelecimentos com adubação só química",
    },
    Variavel {
        tabela: 6848,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12522[46550]"),
        campo: "estab_sem_adub",
        descricao: "estabelecimentos que não fizeram adubação",
    },
    Variavel {
        tabela: 6852,
        periodo: "2017",
        variavel: 183,
        classificacao: Some("12521[111612]"),
        campo: "estab_sem_agrotox",
        descricao: "estabelecimentos que não usaram agrotóxicos",
    },
    Variavel {
        tabela: 6881,
        periodo: "2017",
        variavel: 184,
        classificacao: Some("222[113476]"),
        campo: "saf_ha",
        descricao: "sistemas agroflorestais (ha)",
    },
];

/// A classificação e a categoria de `"222[113471]"`.
fn categoria(c: &str) -> Option<(u32, u32)> {
    let (cls, resto) = c.split_once('[')?;
    Some((cls.parse().ok()?, resto.strip_suffix(']')?.parse().ok()?))
}

/// O que junta variáveis num só pedido ao SIDRA: a tabela, o período e o id da classificação
/// (as categorias dela vão juntas no pedido).
type Chave = (u32, &'static str, Option<u32>);

/// Os pedidos ao SIDRA de `lista` para os `codigos`: um por tabela e classificação, com as
/// variáveis e as categorias juntas. Devolve o endereço, os índices de `lista` que ele traz e a
/// classificação, para ler a resposta ([`valores`]).
pub fn pedidos_sidra(lista: &[Variavel], codigos: &[String]) -> Vec<(String, Vec<usize>, Option<u32>)> {
    let mut grupos: Vec<(Chave, Vec<usize>)> = Vec::new();
    for (i, v) in lista.iter().enumerate() {
        let chave = (v.tabela, v.periodo, v.classificacao.and_then(categoria).map(|c| c.0));
        match grupos.iter_mut().find(|g| g.0 == chave) {
            Some(g) => g.1.push(i),
            None => grupos.push((chave, vec![i])),
        }
    }
    let locais = codigos.join(",");
    grupos
        .into_iter()
        .map(|((tabela, periodo, cls), idx)| {
            let mut vars: Vec<u32> = idx.iter().map(|&i| lista[i].variavel).collect();
            vars.sort_unstable();
            vars.dedup();
            let vars: Vec<String> = vars.iter().map(u32::to_string).collect();
            let mut url = format!(
                "https://servicodados.ibge.gov.br/api/v3/agregados/{tabela}/periodos/{periodo}/variaveis/{}?localidades=N6[{locais}]",
                vars.join("|")
            );
            if let Some(cls) = cls {
                let mut cats: Vec<String> = Vec::new();
                for c in idx.iter().filter_map(|&i| lista[i].classificacao.and_then(categoria)).map(|c| c.1.to_string()) {
                    if !cats.contains(&c) {
                        cats.push(c);
                    }
                }
                url.push_str(&format!("&classificacao={cls}[{}]", cats.join(",")));
            }
            (url, idx, cls)
        })
        .collect()
}

/// A categoria de `v` na sua classificação, para achar o valor em [`valores`].
pub fn categoria_de(v: &Variavel) -> Option<u32> {
    v.classificacao.and_then(categoria).map(|c| c.1)
}

/// Os valores de uma resposta do SIDRA: por código de município, por id de variável e categoria
/// da classificação `cls` pedida (`None` sem classificação). `-` é zero (para o IBGE, "dado
/// numérico igual a zero não resultante de arredondamento"); os sinais de falta (`..` não se
/// aplica, `...` não disponível, `X` sigilo) ficam de fora.
pub fn valores(resposta: &Value, cls: Option<u32>) -> HashMap<String, HashMap<(u32, Option<u32>), f64>> {
    let mut out: HashMap<String, HashMap<(u32, Option<u32>), f64>> = HashMap::new();
    for v in resposta.as_array().into_iter().flatten() {
        let Some(id) = v["id"].as_str().and_then(|s| s.parse::<u32>().ok()).or_else(|| v["id"].as_u64().map(|n| n as u32)) else {
            continue;
        };
        for r in v["resultados"].as_array().into_iter().flatten() {
            // A categoria deste resultado na classificação pedida.
            let cat = cls.and_then(|cls| {
                r["classificacoes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|c| c["id"].as_u64() == Some(u64::from(cls)) || c["id"].as_str() == Some(cls.to_string().as_str()))
                    .and_then(|c| c["categoria"].as_object())
                    .and_then(|o| o.keys().next())
                    .and_then(|k| k.parse::<u32>().ok())
            });
            if cls.is_some() && cat.is_none() {
                continue;
            }
            for s in r["series"].as_array().into_iter().flatten() {
                let Some(cd) = s["localidade"]["id"].as_str() else {
                    continue;
                };
                let Some(valor) = s["serie"].as_object().and_then(|o| o.values().next()).and_then(Value::as_str) else {
                    continue;
                };
                let valor = valor.trim();
                if let Some(x) = if valor == "-" { Some(0.0) } else { valor.parse::<f64>().ok() } {
                    out.entry(cd.to_string()).or_default().insert((id, cat), x);
                }
            }
        }
    }
    out
}

/// O GeoPackage dos setores censitários de 2022 de uma UF, com os agregados básicos.
pub fn url_setores(uf: &str) -> String {
    format!(
        "https://ftp.ibge.gov.br/Censos/Censo_Demografico_2022/Agregados_por_Setores_Censitarios/malha_com_atributos/setores/gpkg/UF/{uf}/{uf}_setores_CD2022.gpkg"
    )
}

/// Os campos `v0001` a `v0007` dos setores e o nome que ganham no mapa: o código do IBGE, o nome
/// novo e o tipo (`edit.addField`). O significado é o do dicionário de dados da malha com atributos
/// (Dicionario_de_dados_malha_agregados.xlsx).
pub const CAMPOS_SETORES: &[(&str, &str, &str)] = &[
    ("v0001", "pessoas", "long"),
    ("v0002", "domicilios", "long"),
    ("v0003", "dom_particulares", "long"),
    ("v0004", "dom_coletivos", "long"),
    ("v0005", "media_moradores", "double"),
    ("v0006", "prop_imputados", "double"),
    ("v0007", "dom_part_ocupados", "long"),
];

/// O campo da densidade dos setores, em habitantes por km² (pessoas / AREA_KM2).
pub const CAMPO_DENSIDADE_SETOR: &str = "dens_hab_km2";

/// O que são os campos dos setores, com o código do IBGE de cada um (para cruzar com as tabelas
/// do IBGE). O v0006 o IBGE chama de percentual, mas o valor é a proporção, de 0 a 1.
pub const CAMPOS_DOS_SETORES: &str = "Campos (código do IBGE): pessoas (V0001), total de pessoas; domicilios (V0002), total de domicílios; dom_particulares (V0003), domicílios particulares; dom_coletivos (V0004), domicílios coletivos; media_moradores (V0005), média de moradores em domicílios particulares ocupados; prop_imputados (V0006), proporção (0 a 1) de domicílios particulares ocupados imputados; dom_part_ocupados (V0007), domicílios particulares ocupados; dens_hab_km2, pessoas por km² (calculada pelo plugin).";

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn as_ufs_saem_do_texto_como_da_lista_de_municipios() {
        let f = |cd: &str, uf: &str| json!({"type": "Feature", "properties": {"cd_mun": cd, "nm_mun": "São X", "sigla_uf": uf}});
        let doc = json!({"type": "FeatureCollection", "features": [f("3171303", "MG"), f("3304557", "RJ"), f("3170701", "MG")]});
        // Como o RustGIS responde: o texto do documento, com as aspas escapadas, e o JSON dele.
        let r = json!({"ok": {"text": doc.to_string(), "json": doc}}).to_string();
        assert_eq!(ufs_no_texto(r.as_bytes()).unwrap(), ["MG", "RJ"]);
        assert_eq!(municipios(&doc).len(), 3);
        let nada = json!({"type": "FeatureCollection", "features": []});
        let mar = json!({"ok": {"text": nada.to_string(), "json": nada}}).to_string();
        assert_eq!(ufs_no_texto(mar.as_bytes()), Some(vec![]));
        // Cortado no meio, o documento vem sem o `json`: com as UFs dele, faltariam as outras.
        let inicio = r#"{"type":"FeatureCollection","features":[{"properties":{"sigla_uf":"MG"}},{"prop"#;
        let cortado = json!({"ok": {"text": inicio}}).to_string();
        assert_eq!(ufs_no_texto(cortado.as_bytes()), None);
        assert_eq!(ufs_no_texto(b"{\"ok\": {\"text\": \"<html>manutencao</html>\"}}"), None);
    }

    #[test]
    fn os_pedidos_ao_sidra_juntam_as_variaveis_de_cada_tabela() {
        let p = pedidos_sidra(VARIAVEIS, &["2211001".into(), "2112209".into()]);
        assert_eq!(p.len(), 3);
        assert!(p[0].0.contains("/agregados/4714/periodos/2022/variaveis/93|614|6318?localidades=N6[2211001,2112209]"), "{}", p[0].0);
        assert!(p[1].0.contains("/agregados/6753/periodos/2017/variaveis/183|184?") && !p[1].0.contains("classificacao"));
        assert!(p[2].0.ends_with("&classificacao=829[46304]"));
        assert_eq!((p[2].1.clone(), p[2].2), (vec![5, 6], Some(829)));
    }

    #[test]
    fn as_categorias_de_uma_classificacao_vao_num_pedido_so() {
        let p = pedidos_sidra(AGRO, &["2211001".into()]);
        let terras = p.iter().find(|p| p.0.contains("/agregados/6881/")).unwrap();
        assert!(terras.0.ends_with("&classificacao=222[113471,113470,113472,113469,40678,40679,40680,40681]"), "{}", terras.0);
        assert_eq!(terras.1.len(), 8);
        let producao = p.iter().filter(|p| p.0.contains("/agregados/6897/")).count();
        assert_eq!(producao, 2, "o total e a classificação por tipo de produção");
        // Os campos não se repetem, nem entre o Censo Agropecuário e a agroecologia.
        let mut campos: Vec<&str> = AGRO.iter().chain(AGROECO).map(|v| v.campo).collect();
        campos.sort_unstable();
        campos.dedup();
        assert_eq!(campos.len(), AGRO.len() + AGROECO.len());
        // A agroecologia: um pedido por tabela e classificação (6854 tem duas).
        let p = pedidos_sidra(AGROECO, &["2211001".into()]);
        assert_eq!(p.len(), 7, "{p:?}");
        assert!(p.iter().any(|p| p.0.ends_with("&classificacao=12568[112654,112677,112764,112766,40999,41000,41002,112767]")));
        assert!(p.iter().any(|p| p.0.contains("/agregados/6856/periodos/2017/variaveis/2016|2018|9564|9565?")));
    }

    #[test]
    fn os_valores_de_varias_categorias_vem_cada_um_na_sua() {
        let r = json!([{"id": "184", "resultados": [
            {"classificacoes": [{"id": "829", "categoria": {"46302": "Total"}}, {"id": "222", "categoria": {"113471": "Lavouras - temporárias"}}],
             "series": [{"localidade": {"id": "2211001"}, "serie": {"2017": "1138"}}]},
            {"classificacoes": [{"id": "829", "categoria": {"46302": "Total"}}, {"id": "222", "categoria": {"113472": "Pastagens - naturais"}}],
             "series": [{"localidade": {"id": "2211001"}, "serie": {"2017": "4589"}}]}
        ]}]);
        let v = valores(&r, Some(222));
        assert_eq!((v["2211001"][&(184, Some(113471))], v["2211001"][&(184, Some(113472))]), (1138.0, 4589.0));
    }

    #[test]
    fn os_valores_vem_por_municipio_e_variavel_com_o_traco_como_zero() {
        let r = json!([
            {"id": "93", "resultados": [{"series": [
                {"localidade": {"id": "2211001"}, "serie": {"2022": "866300"}},
                {"localidade": {"id": "2112209"}, "serie": {"2022": "-"}},
                {"localidade": {"id": "2200400"}, "serie": {"2022": "X"}},
                {"localidade": {"id": "2200509"}, "serie": {"2022": "..."}}
            ]}]},
            {"id": "614", "resultados": [{"series": [{"localidade": {"id": "2211001"}, "serie": {"2022": "622.66"}}]}]}
        ]);
        let v = valores(&r, None);
        assert_eq!(v["2211001"][&(93, None)], 866300.0);
        assert_eq!(v["2211001"][&(614, None)], 622.66);
        // `-` é zero; o sigilo e o não disponível ficam de fora.
        assert_eq!(v["2112209"][&(93, None)], 0.0);
        assert!(!v.contains_key("2200400") && !v.contains_key("2200509"));
    }

    #[test]
    fn os_municipios_vem_sem_repeticao() {
        let r = json!({"features": [
            {"properties": {"cd_mun": "2211001", "nm_mun": "Teresina", "sigla_uf": "PI"}},
            {"properties": {"cd_mun": "2211001", "nm_mun": "Teresina", "sigla_uf": "PI"}},
            {"properties": {"cd_mun": "2112209", "nm_mun": "Timon", "sigla_uf": "MA"}}
        ]});
        assert_eq!(municipios(&r).len(), 2);
        assert!(url_setores("PI").ends_with("/gpkg/UF/PI/PI_setores_CD2022.gpkg"));
    }

    #[test]
    fn os_contornos_vem_da_malha_e_os_campos_por_case() {
        let c = [-43.003, -20.838, -42.754, -20.655];
        let u = url_contornos(c);
        assert!(
            u.contains("typeNames=CGMAT:qg_2025_030_munic") && u.contains("bbox=-43.003000,-20.838000,-42.754000,-20.655000,EPSG:4674")
        );
        // A camada desta área (campo malha, 9 municípios, extensão que cobre o retângulo), não a de outra.
        let l = serde_json::json!({"fields": ["cd_mun (Text)", "malha (Text)"], "features": 9, "extent": [-43.2, -21.0, -42.6, -20.5]});
        assert!(contornos_da_area(&l, c, Some(9)));
        assert!(!contornos_da_area(&l, c, Some(8)));
        assert!(!contornos_da_area(
            &serde_json::json!({"fields": ["cd_mun (Text)"], "features": 9, "extent": [-43.2, -21.0, -42.6, -20.5]}),
            c,
            Some(9)
        ));
        assert!(!contornos_da_area(&l, [-44.0, -21.0, -43.5, -20.0], Some(9)));
        // Numa área do painel, a lista vem da malha e não se sabe quantos o retângulo tem.
        assert!(contornos_da_area(&l, c, None) && !contornos_da_area(&l, [-44.0, -21.0, -43.5, -20.0], None));
        // A que o WFS acabou de trazer (campos dele, sem o malha), e não a de antes (API de malhas).
        let wfs = serde_json::json!({"fields": ["cd_mun (Text)", "cd_recorte (Text)", "area_km2 (Double)"], "features": 9, "extent": [-43.2, -21.0, -42.6, -20.5]});
        assert!(contornos_recem_baixados(&wfs, c, Some(9)) && !contornos_da_area(&wfs, c, Some(9)));
        let antiga =
            serde_json::json!({"fields": ["cd_mun (Text)", "nm_mun (Text)"], "features": 9, "extent": [-43.2, -21.0, -42.6, -20.5]});
        assert!(!contornos_recem_baixados(&antiga, c, Some(9)));
        assert!(!contornos_recem_baixados(&l, c, Some(9)));
        // Os campos: inteiros, com casas e texto, cada um num CASE pelo código.
        let mut campos: HashMap<String, serde_json::Map<String, Value>> = HashMap::new();
        campos.insert(
            "3171303".into(),
            serde_json::json!({"saude_nascidos": 786, "saude_mort_infantil": 8.2, "saude_leitos_mes": "2026-10"})
                .as_object()
                .unwrap()
                .clone(),
        );
        campos
            .insert("3110202".into(), serde_json::json!({"saude_nascidos": 42, "saude_mort_infantil": 29.4}).as_object().unwrap().clone());
        let por_nome: HashMap<String, (&str, String)> = campos_por_case(&campos).into_iter().map(|(k, t, e)| (k, (t, e))).collect();
        assert_eq!(por_nome["saude_nascidos"].0, "long");
        assert_eq!(por_nome["saude_mort_infantil"].0, "double");
        assert_eq!(por_nome["saude_mort_infantil"].1, "CASE cd_mun WHEN '3110202' THEN 29.4 WHEN '3171303' THEN 8.2 ELSE NULL END");
        assert_eq!(por_nome["saude_leitos_mes"], ("text", "CASE cd_mun WHEN '3171303' THEN '2026-10' ELSE NULL END".to_string()));
    }

    #[test]
    fn o_centro_de_vicosa_esta_em_vicosa_e_o_de_teixeiras_nao() {
        let vicosa = crate::malhas::geometria("3171303").unwrap();
        let p = ponto_do_municipio("3171303").unwrap();
        assert!(dentro(p, &vicosa), "{p:?}");
        let teixeiras = ponto_do_municipio("3168507").unwrap();
        assert!(!dentro(teixeiras, &vicosa), "{teixeiras:?}");
        assert!(ponto_do_municipio("9999999").is_none());
    }
}
