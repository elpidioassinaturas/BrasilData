//! Os óbitos (SIM), os nascidos vivos (SINASC) e as emissões (SEEG) por município, à escolha.
//!
//! São tabelas já somadas (`scripts/dados_parquet.py`), numa release de dados do repositório, que a
//! ferramenta de microdados ([`crate::consulta`]) lê por faixas. Uma consulta soma uma coluna nas
//! linhas que passam nos filtros; a parte (%) compara essa soma com a de outros filtros, a base.

use serde_json::{Value, json};

const RAIZ: &str = "https://github.com/elpidioassinaturas/BrasilData/releases/download/dados-saude-seeg/";
pub const ANOS_SAUDE: (i64, i64) = (2022, 2024);
pub const ANOS_SEEG: (i64, i64) = (1990, 2025);

/// As faixas de categorias da CID-10 de uma causa, com as pontas.
type Faixas = &'static [(u32, u32)];

/// As causas de óbito: o rótulo, o nome nos parâmetros e as faixas da CID-10 (ver o script).
pub const CAUSAS: [(&str, &str, Faixas); 15] = [
    ("Todas as causas", "todas", &[(0, 2699)]),
    ("Homicídios (X85 a Y09, Y35)", "homicidios", &[(2485, 2509), (2535, 2535)]),
    ("Acidentes de transporte (V01 a V99)", "transito", &[(2201, 2299)]),
    ("Suicídios (X60 a X84)", "suicidios", &[(2460, 2484)]),
    ("Quedas (W00 a W19)", "quedas", &[(2300, 2319)]),
    ("Infarto do miocárdio (I21 e I22)", "infarto", &[(921, 922)]),
    ("Doenças cerebrovasculares, AVC (I60 a I69)", "avc", &[(960, 969)]),
    ("Câncer (C00 a C97)", "cancer", &[(300, 397)]),
    ("Câncer de mama (C50)", "cancer-mama", &[(350, 350)]),
    ("Câncer de próstata (C61)", "cancer-prostata", &[(361, 361)]),
    ("Diabetes (E10 a E14)", "diabetes", &[(510, 514)]),
    ("Pneumonia e gripe (J09 a J18)", "pneumonia", &[(1009, 1018)]),
    ("Covid-19 (B34)", "covid", &[(234, 234)]),
    ("Doença de Chagas (B57)", "chagas", &[(257, 257)]),
    ("Causas mal definidas (R00 a R99)", "mal-definidas", &[(1800, 1899)]),
];

pub const SEXOS: [(&str, &str); 3] = crate::consulta::SEXOS;
pub const IDADES: [(&str, &str); 6] = [
    ("Todas", "todas"),
    ("Menos de 1 ano", "0"),
    ("1 a 14 anos", "1-14"),
    ("15 a 29 anos", "15-29"),
    ("30 a 59 anos", "30-59"),
    ("60 anos ou mais", "60"),
];

/// Os temas do SINASC: o nome, a coluna e o valor que conta (9 é ignorado e fica fora da base).
pub const NASCIMENTOS: [(&str, &str, &str, u32); 4] = [
    ("Cesáreas (%)", "cesareas", "parto", 2),
    ("Baixo peso ao nascer (%)", "baixo-peso", "peso", 1),
    ("Mães com menos de 20 anos (%)", "maes-adolescentes", "mae", 0),
    ("7 ou mais consultas de pré-natal (%)", "pre-natal", "consultas", 4),
];

pub const GASES: [(&str, &str); 4] =
    [("CO2 equivalente (GWP de 100 anos, AR5)", "co2e"), ("CO2", "co2"), ("Metano (CH4)", "ch4"), ("Óxido nitroso (N2O)", "n2o")];
pub const SETORES: [(&str, &str); 6] = [
    ("Todos", "todos"),
    ("Agropecuária", "agropecuaria"),
    ("Energia", "energia"),
    ("Mudança de uso da terra", "uso-da-terra"),
    ("Resíduos", "residuos"),
    ("Processos industriais", "industria"),
];

/// A posição de `v` na lista, ou o erro com os nomes aceitos.
fn posicao(campo: &str, v: &str, nomes: &[&str]) -> Result<usize, String> {
    nomes.iter().position(|n| *n == v).ok_or_else(|| format!("{campo}: '{v}' não existe; use {}", nomes.join(", ")))
}

fn ano(pedido: Option<i64>, (de, ate): (i64, i64)) -> Result<i64, String> {
    match pedido {
        None => Ok(ate),
        Some(a) if (de..=ate).contains(&a) => Ok(a),
        Some(a) => Err(format!("não há dados de {a}: use de {de} a {ate}")),
    }
}

/// Os óbitos por uma causa, com o recorte; a taxa só sai sem ele (a população é a total).
pub fn obitos(causa: &str, sexo: &str, idade: &str, a: Option<i64>) -> Result<Value, String> {
    let a = ano(a, ANOS_SAUDE)?;
    let c = &CAUSAS[posicao("causa", causa, &CAUSAS.map(|c| c.1))?];
    let s = posicao("sexo", sexo, &SEXOS.map(|s| s.1))?;
    let i = posicao("idade", idade, &IDADES.map(|i| i.1))?;
    let mut filtros = vec![json!(["ano", [[a, a]]]), json!(["causa", c.2])];
    let mut recorte = format!("{}, {a}", c.0);
    if s > 0 {
        filtros.push(json!(["sexo", [[s, s]]]));
        recorte.push_str(&format!(", {}", SEXOS[s].0.to_lowercase()));
    }
    if i > 0 {
        filtros.push(json!(["idade", [[i - 1, i - 1]]]));
        recorte.push_str(&format!(", {}", IDADES[i].0.to_lowercase()));
    }
    let taxa = s == 0 && i == 0;
    Ok(json!({"fonte": "soma", "url": format!("{RAIZ}sim.parquet"), "valor": "obitos", "filtros": filtros, "recorte": recorte,
        "saida": "obitos", "taxa": taxa, "campo": if taxa { "obitos_100mil" } else { "obitos_n" }}))
}

pub fn nascimentos(tema: &str, a: Option<i64>) -> Result<Value, String> {
    let a = ano(a, ANOS_SAUDE)?;
    let t = &NASCIMENTOS[posicao("tema", tema, &NASCIMENTOS.map(|n| n.1))?];
    let doano = json!(["ano", [[a, a]]]);
    Ok(json!({"fonte": "soma", "url": format!("{RAIZ}sinasc.parquet"), "valor": "nascidos",
        "filtros": [doano, [t.2, [[t.3, t.3]]]], "base": [doano, [t.2, [[0, 8]]]],
        "recorte": format!("{}, {a}", t.0), "saida": "nasc", "campo": "nasc_pct"}))
}

/// As toneladas líquidas (emissões menos remoções) de um gás; no CO2 equivalente, o metano pesa 28
/// e o óxido nitroso, 265.
pub fn emissoes(gas: &str, setor: &str, a: Option<i64>) -> Result<Value, String> {
    let a = ano(a, ANOS_SEEG)?;
    let g = posicao("gas", gas, &GASES.map(|g| g.1))?;
    let s = posicao("setor", setor, &SETORES.map(|s| s.1))?;
    let mut filtros = vec![json!(["ano", [[a, a]]])];
    let mut recorte = format!("{}, {a}", GASES[g].0);
    if g > 0 {
        filtros.push(json!(["gas", [[g, g]]]));
    }
    if s > 0 {
        filtros.push(json!(["setor", [[s, s]]]));
        recorte.push_str(&format!(", {}", SETORES[s].0.to_lowercase()));
    }
    let mut q = json!({"fonte": "soma", "url": format!("{RAIZ}seeg.parquet"), "valor": "t", "filtros": filtros, "recorte": recorte,
        "saida": "emissoes", "campo": "emissoes_t"});
    if g == 0 {
        q["pesos"] = json!(["gas", [0.0, 1.0, 28.0, 265.0]]);
    }
    Ok(q)
}

/// As colunas que a consulta lê, sem repetir.
pub fn colunas(q: &Value) -> Vec<&str> {
    let mut c = vec!["mun"];
    c.extend(q["valor"].as_str());
    c.extend(q["pesos"][0].as_str());
    for lista in ["filtros", "base"] {
        c.extend(q[lista].as_array().into_iter().flatten().filter_map(|f| f[0].as_str()));
    }
    let mut out: Vec<&str> = Vec::new();
    for x in c {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// As linhas que passam em todos os filtros da lista (`[coluna, [[de, até], …]]`).
pub fn passam<'a>(filtros: &Value, linhas: usize, ler: impl Fn(&str) -> &'a [f64]) -> Vec<bool> {
    let mut out = vec![true; linhas];
    for f in filtros.as_array().into_iter().flatten() {
        let faixas: Vec<(f64, f64)> =
            f[1].as_array().into_iter().flatten().filter_map(|x| Some((x[0].as_f64()?, x[1].as_f64()?))).collect();
        let valores = ler(f[0].as_str().unwrap_or_default());
        out.iter_mut().zip(valores).for_each(|(o, v)| *o &= faixas.iter().any(|(a, b)| a <= v && v <= b));
    }
    out
}

/// Os campos da camada: o número e, conforme a consulta, a taxa por 100 mil ou a parte.
pub fn campos(q: &Value, total: f64, base: f64, populacao: Option<f64>) -> serde_json::Map<String, Value> {
    let arred = |v: f64| (v * 10.0).round() / 10.0;
    let mut c = serde_json::Map::new();
    match q["saida"].as_str() {
        Some("obitos") => {
            c.insert("obitos_n".into(), json!(total as u64));
            if let Some(p) = populacao.filter(|p| *p > 0.0 && q["taxa"].as_bool() == Some(true)) {
                c.insert("obitos_100mil".into(), json!(arred(total / p * 1e5)));
            }
        }
        Some("nasc") => {
            c.insert("nasc_base".into(), json!(base as u64));
            if base > 0.0 {
                c.insert("nasc_pct".into(), json!(arred(total / base * 100.0)));
            }
        }
        _ => {
            c.insert("emissoes_t".into(), json!(arred(total)));
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monta_as_consultas() {
        let q = obitos("infarto", "mulheres", "60", None).unwrap();
        assert_eq!(q["filtros"], json!([["ano", [[2024, 2024]]], ["causa", [[921, 922]]], ["sexo", [[2, 2]]], ["idade", [[4, 4]]]]));
        assert_eq!(q["recorte"], "Infarto do miocárdio (I21 e I22), 2024, mulheres, 60 anos ou mais");
        assert_eq!(q["campo"], "obitos_n", "com recorte não há taxa");
        assert_eq!(colunas(&q), ["mun", "obitos", "ano", "causa", "sexo", "idade"]);
        assert!(obitos("infarto", "todos", "todas", Some(2021)).is_err() && obitos("nada", "todos", "todas", None).is_err());
        assert_eq!(colunas(&emissoes("co2e", "energia", Some(1990)).unwrap()), ["mun", "t", "gas", "ano", "setor"]);
        assert_eq!(nascimentos("cesareas", None).unwrap()["base"][1], json!(["parto", [[0, 8]]]));
    }

    #[test]
    fn filtra_e_calcula() {
        let v = [2.0, 9.0, 1.0];
        assert_eq!(passam(&json!([["parto", [[0, 1], [9, 9]]]]), 3, |_| &v), [false, true, true]);
        let c = campos(&obitos("todas", "todos", "todas", None).unwrap(), 50.0, 0.0, Some(100_000.0));
        assert_eq!((&c["obitos_n"], &c["obitos_100mil"]), (&json!(50), &json!(50.0)));
        assert!(!campos(&nascimentos("cesareas", None).unwrap(), 0.0, 0.0, None).contains_key("nasc_pct"));
    }
}
