//! Os limites do IBGE (`malhas.bin`, de `scripts/baixar_malhas.py`), embutidos no plugin: a escolha
//! da área no painel não depende do site do IBGE, e o contorno é leve o bastante para o plugin ler.

use serde_json::{Value, json};

const DADOS: &[u8] = include_bytes!("../malhas.bin");

fn u32_em(pos: usize) -> u32 {
    u32::from_le_bytes([DADOS[pos], DADOS[pos + 1], DADOS[pos + 2], DADOS[pos + 3]])
}

/// Lê os inteiros de uma malha, a partir de `pos`.
struct Leitor {
    pos: usize,
}

impl Leitor {
    fn varint(&mut self) -> u64 {
        let (mut n, mut desloca) = (0, 0);
        loop {
            let b = DADOS[self.pos];
            self.pos += 1;
            n |= u64::from(b & 0x7F) << desloca;
            if b < 0x80 {
                return n;
            }
            desloca += 7;
        }
    }

    fn zigzag(&mut self) -> i64 {
        let n = self.varint();
        (n >> 1) as i64 ^ -((n & 1) as i64)
    }
}

/// Onde começa a malha do código do IBGE.
fn inicio(codigo: &str) -> Option<usize> {
    let alvo: u32 = codigo.parse().ok()?;
    let (mut baixo, mut alto) = (0, u32_em(0) as usize);
    while baixo < alto {
        let meio = (baixo + alto) / 2;
        if u32_em(4 + 8 * meio) < alvo {
            baixo = meio + 1;
        } else {
            alto = meio;
        }
    }
    if baixo == u32_em(0) as usize || u32_em(4 + 8 * baixo) != alvo {
        return None;
    }
    Some(u32_em(4 + 8 * baixo + 4) as usize)
}

/// A geometria GeoJSON (`Polygon` ou `MultiPolygon`) do código do IBGE: o de um estado (2 dígitos),
/// mesorregião (4), microrregião (5) ou município (7), ou o do Brasil (0).
pub fn geometria(codigo: &str) -> Option<Value> {
    let mut l = Leitor { pos: inicio(codigo)? };
    let (mut x, mut y) = (0, 0);
    let mut poligonos: Vec<Value> = Vec::new();
    for _ in 0..l.varint() {
        let mut aneis: Vec<Value> = Vec::new();
        for _ in 0..l.varint() {
            let mut anel: Vec<Value> = Vec::new();
            for _ in 0..l.varint() {
                x += l.zigzag();
                y += l.zigzag();
                anel.push(Value::Array(vec![(x as f64 / 10_000.0).into(), (y as f64 / 10_000.0).into()]));
            }
            aneis.push(Value::Array(anel));
        }
        poligonos.push(Value::Array(aneis));
    }
    // Sem passar as coordenadas pelo `json!`, que as copiaria.
    let (tipo, coordenadas) =
        if poligonos.len() == 1 { ("Polygon", poligonos.remove(0)) } else { ("MultiPolygon", Value::Array(poligonos)) };
    let mut g = json!({"type": tipo});
    g["coordinates"] = coordenadas;
    Some(g)
}

/// [`geometria`], em texto, no fim de `s`, e o retângulo dela. É o que a área usa: os contornos dos
/// estados do Norte ou do Nordeste, em `Value`, passavam da cota de instruções do plugin. Um código
/// sem malha deixa `s` como estava.
pub fn escrever_geometria(codigo: &str, s: &mut String) -> Option<[f64; 4]> {
    let mut l = Leitor { pos: inicio(codigo)? };
    let (mut x, mut y) = (0, 0);
    let mut caixa = [i64::MAX, i64::MAX, i64::MIN, i64::MIN];
    let n = l.varint();
    s.push_str(if n == 1 { "{\"type\":\"Polygon\",\"coordinates\":" } else { "{\"type\":\"MultiPolygon\",\"coordinates\":[" });
    for i in 0..n {
        if i > 0 {
            s.push(',');
        }
        s.push('[');
        for j in 0..l.varint() {
            if j > 0 {
                s.push(',');
            }
            s.push('[');
            for k in 0..l.varint() {
                if k > 0 {
                    s.push(',');
                }
                x += l.zigzag();
                y += l.zigzag();
                caixa = [caixa[0].min(x), caixa[1].min(y), caixa[2].max(x), caixa[3].max(y)];
                s.push('[');
                escrever_decimos(x, s);
                s.push(',');
                escrever_decimos(y, s);
                s.push(']');
            }
            s.push(']');
        }
        s.push(']');
    }
    s.push_str(if n == 1 { "}" } else { "]}" });
    Some(caixa.map(|v| v as f64 / 10_000.0))
}

/// `n` décimos de milésimo, com as quatro casas: -434375 é "-43.4375". Por inteiros e algarismo por
/// algarismo, que custam menos que o texto de um `f64` e que o `format!`.
fn escrever_decimos(n: i64, s: &mut String) {
    let mut algarismos = [0u8; 20];
    let (mut resto, mut i) = (n.unsigned_abs(), 0);
    while resto > 0 || i < 5 {
        algarismos[i] = b'0' + (resto % 10) as u8;
        resto /= 10;
        i += 1;
    }
    if n < 0 {
        s.push('-');
    }
    while i > 0 {
        i -= 1;
        s.push(char::from(algarismos[i]));
        if i == 4 {
            s.push('.');
        }
    }
}

/// [`escrever_decimos`], num texto novo.
pub fn decimos(n: i64) -> String {
    let mut s = String::new();
    escrever_decimos(n, &mut s);
    s
}

/// Se o contorno de um polígono desenhado (`Polygon` em GeoJSON) cruza a si mesmo. Um polígono em
/// laço não dá erro no recorte do RustGIS: dá um recorte errado, sem aviso.
pub fn se_cruza(geometria: &Value) -> bool {
    let pontos: Vec<(f64, f64)> =
        geometria["coordinates"][0].as_array().into_iter().flatten().filter_map(|c| Some((c[0].as_f64()?, c[1].as_f64()?))).collect();
    // O lado de `c` em relação à reta `a`–`b`: −1, 0 ou 1. Não o `f64::signum`, que dá ±1 no zero:
    // com ele, o primeiro e o último segmento, que se tocam no ponto inicial, "se cruzavam" conforme
    // o sinal do zero, e um retângulo desenhado no mapa era recusado.
    let lado = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        let v = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        i8::from(v > 0.0) - i8::from(v < 0.0)
    };
    let cruzam = |a, b, c, d| lado(a, b, c) * lado(a, b, d) < 0 && lado(c, d, a) * lado(c, d, b) < 0;
    let segmentos = pontos.len().saturating_sub(1);
    (0..segmentos).any(|i| (i + 2..segmentos).any(|j| cruzam(pontos[i], pontos[i + 1], pontos[j], pontos[j + 1])))
}

/// Os municípios afinados de uma vez, no máximo: uma área do painel tem um; uma seleção do mapa já
/// vem com o contorno de quem a desenhou.
pub const MAX_AFINAR: usize = 10;

/// Os códigos dos municípios da área `fc` (as feições da camada da área) cuja malha não é uma de
/// `prontas` (o campo `malha` da feição), para buscar uma mais detalhada. O plugin leva os municípios
/// na malha intermediária do IBGE (Viçosa: 70 vértices) para caber no pacote; o recorte por ela
/// deixava células faltando ou sobrando na divisa. Medido em Viçosa contra a Malha Municipal 2025
/// (3.786 vértices): a intermediária se afasta até 815 m (693 ha de diferença), a máxima da API até
/// 144 m (85 ha). Estados, meso e microrregiões vêm na máxima da API; uma seleção ou um desenho não
/// têm código.
pub fn a_afinar(fc: &Value, prontas: &[&str]) -> Vec<String> {
    let mut codigos: Vec<String> = fc["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| !f["properties"]["malha"].as_str().is_some_and(|m| prontas.contains(&m)))
        .filter_map(|f| f["properties"]["codigo"].as_str())
        .filter(|c| c.len() == 7 && c.bytes().all(|b| b.is_ascii_digit()))
        .map(str::to_string)
        .collect();
    codigos.dedup();
    codigos
}

/// O endereço do município `codigo` na Malha Municipal 2025 do IBGE (o WFS da camada Municípios,
/// em Limites; GeoJSON, com CORS): o limite oficial, o mesmo dos temas. 91 KB em Viçosa, 146 KB em
/// Altamira, 754 KB no Rio de Janeiro (o `host.fetch` aceita até 2 MB).
pub fn url_oficial(codigo: &str) -> String {
    format!(
        "https://geoservicos.ibge.gov.br/geoserver/wfs?service=WFS&version=2.0.0&request=GetFeature&typeNames=CGMAT:qg_2025_030_munic&outputFormat=application/json&CQL_FILTER=cd_mun%3D%27{codigo}%27"
    )
}

/// O endereço da malha máxima do município `codigo` na API do IBGE, a reserva quando o WFS falha
/// (GeoJSON, com CORS; 10 KB em Viçosa, 117 KB em Altamira).
pub fn url_maxima(codigo: &str) -> String {
    format!("https://servicodados.ibge.gov.br/api/v4/malhas/municipios/{codigo}?formato=application/vnd.geo+json&qualidade=maxima")
}

/// `fc` com a geometria de cada município de `respostas` (código, resposta do IBGE) trocada pela
/// da resposta, marcada com `"malha": malha`. Uma resposta sem geometria deixa a feição como estava.
pub fn com_malhas(fc: &Value, respostas: &[(String, Value)], malha: &str) -> Value {
    let mut novo = fc.clone();
    for f in novo["features"].as_array_mut().into_iter().flatten() {
        let Some(codigo) = f["properties"]["codigo"].as_str().map(str::to_string) else {
            continue;
        };
        let geometria = respostas.iter().find(|(c, _)| *c == codigo).map(|(_, r)| r["features"][0]["geometry"].clone());
        if let Some(g) = geometria.filter(|g| matches!(g["type"].as_str(), Some("Polygon" | "MultiPolygon"))) {
            f["geometry"] = g;
            f["properties"]["malha"] = json!(malha);
        }
    }
    novo
}

/// O tema de limites que não passa pelo filtro: as zonas ficam no mar, fora do contorno de
/// qualquer estado ou município, e vêm as do retângulo da área, como diz a ficha.
pub const LIMITES_NO_MAR: &str = "zee-se-maritimo";

/// Quantos quilômetros um limite precisa entrar na área para vir, se o centro dele não está nela.
/// Os vizinhos só encostam na divisa, ou passam dela onde a área e a camada vêm de malhas
/// diferentes. Um estado vem da malha embutida, simplificada: medido nas 27 UFs, com 1 km ainda
/// vinha algum estado vizinho em 14 delas, com 2 km em uma e com 3 km em nenhuma. Os outros
/// contornos com código (município, meso e microrregião) ficam a centenas de metros da malha dos
/// temas. Uma seleção ou um desenho tem o contorno que o usuário quis: a folga é 1% da diagonal
/// (`diagonal_km`), até 1 km, para não tirar o que cruza uma área pequena de verdade.
pub fn folga_do_miolo(com_codigo: bool, estado: bool, diagonal_km: f64) -> f64 {
    match (com_codigo, estado) {
        (_, true) => 3.0,
        (true, false) => 1.0,
        (false, false) => (diagonal_km * 0.01).clamp(0.01, 1.0),
    }
}

/// A diagonal, em quilômetros, do retângulo `c` em graus.
pub fn diagonal_km(c: [f64; 4]) -> f64 {
    let x = (c[2] - c[0]) * ((c[1] + c[3]) / 2.0).to_radians().cos();
    x.hypot(c[3] - c[1]) * 111.2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::municipios;

    #[test]
    fn so_o_municipio_sem_a_malha_oficial_e_afinado() {
        let f = |p: Value| json!({"type": "Feature", "properties": p, "geometry": {"type": "Polygon", "coordinates": [[[0, 0], [1, 0], [1, 1], [0, 0]]]}});
        let fc = json!({"features": [
            f(json!({"codigo": "3171303", "nome": "Viçosa"})),
            f(json!({"codigo": "3112", "nome": "Zona da Mata"})),
            f(json!({"codigo": "2211001", "malha": "maxima"})),
            f(json!({"codigo": "1500602", "malha": "oficial"})),
            f(json!({"nome": "Desenho livre"})),
        ]});
        assert_eq!(a_afinar(&fc, &["oficial"]), vec!["3171303".to_string(), "2211001".to_string()], "a máxima de antes também sobe");
        assert_eq!(a_afinar(&fc, &["oficial", "maxima"]), vec!["3171303".to_string()]);
        assert!(
            url_oficial("3171303").contains("typeNames=CGMAT:qg_2025_030_munic")
                && url_oficial("3171303").ends_with("cd_mun%3D%273171303%27")
        );
        assert!(url_maxima("3171303").contains("/v4/malhas/municipios/3171303?") && url_maxima("1").ends_with("qualidade=maxima"));
        let resposta = json!({"features": [{"geometry": {"type": "MultiPolygon", "coordinates": [[[[0, 0], [2, 0], [2, 2], [0, 0]]]]}}]});
        let novo = com_malhas(&fc, &[("3171303".into(), resposta), ("2211001".into(), json!({"features": []}))], "oficial");
        assert_eq!(novo["features"][0]["geometry"]["type"], "MultiPolygon");
        assert_eq!(novo["features"][0]["properties"]["malha"], "oficial");
        assert_eq!(novo["features"][0]["properties"]["nome"], "Viçosa", "as outras propriedades ficam");
        assert_eq!(novo["features"][2]["properties"]["malha"], "maxima", "resposta sem geometria: fica como estava");
        assert_eq!(a_afinar(&novo, &["oficial"]), vec!["2211001".to_string()]);
    }

    #[test]
    fn um_desenho_em_laco_se_cruza() {
        let g = |anel: Value| json!({"type": "Polygon", "coordinates": [anel]});
        assert!(!se_cruza(&g(json!([[0, 0], [1, 0], [1, 1], [0, 1], [0, 0]]))));
        assert!(se_cruza(&g(json!([[0, 0], [1, 1], [1, 0], [0, 1], [0, 0]]))));
        // Um polígono côncavo não se cruza.
        assert!(!se_cruza(&g(json!([[0, 0], [2, 0], [2, 2], [1, 0.5], [0, 2], [0, 0]]))));
        // Um retângulo desenhado no RustGIS (Zona da Mata), que o sinal do zero fazia cruzar.
        assert!(!se_cruza(&g(json!([
            [-42.94572345740798, -20.94253509968024],
            [-42.78027832766482, -20.936383515693983],
            [-42.774244999265534, -21.076693465627237],
            [-42.93977890916313, -21.082850702795508],
            [-42.94572345740798, -20.94253509968024]
        ]))));
    }

    #[test]
    fn a_geometria_em_texto_e_a_mesma() {
        // Estados de várias partes e de uma só, o Brasil e municípios.
        for c in ["0", "21", "26", "31", "3171303", "2605459"] {
            let mut s = String::from("antes");
            let r = escrever_geometria(c, &mut s).unwrap();
            let g: Value = serde_json::from_str(s.strip_prefix("antes").unwrap()).unwrap();
            assert_eq!(g, geometria(c).unwrap(), "{c}");
            assert_eq!(r, caixa(c), "{c}");
        }
        let mut s = String::from("antes");
        assert!(escrever_geometria("99", &mut s).is_none() && s == "antes");
        for (n, t) in [(0, "0.0000"), (5, "0.0005"), (-3125, "-0.3125"), (-434_375, "-43.4375"), (2500, "0.2500"), (10_000, "1.0000")] {
            assert_eq!(decimos(n), t);
        }
    }

    /// Os pontos dos anéis de uma geometria; e confere que os anéis fecham.
    fn pontos(g: &Value) -> Vec<(f64, f64)> {
        let poligonos: Vec<&Value> = match g["type"].as_str() {
            Some("Polygon") => vec![&g["coordinates"]],
            _ => g["coordinates"].as_array().unwrap().iter().collect(),
        };
        let mut todos = Vec::new();
        for p in poligonos {
            for anel in p.as_array().unwrap() {
                let a = anel.as_array().unwrap();
                assert!(a.len() >= 4 && a.first() == a.last(), "anel aberto: {}", a.len());
                todos.extend(a.iter().map(|c| (c[0].as_f64().unwrap(), c[1].as_f64().unwrap())));
            }
        }
        todos
    }

    fn caixa(codigo: &str) -> [f64; 4] {
        let p = pontos(&geometria(codigo).unwrap());
        let (xs, ys) = (p.iter().map(|c| c.0), p.iter().map(|c| c.1));
        [xs.clone().fold(f64::MAX, f64::min), ys.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max), ys.fold(f64::MIN, f64::max)]
    }

    #[test]
    fn cada_nivel_acha_a_sua_malha_no_lugar_certo() {
        // Piauí, o Sudeste Piauiense (2204) e Teresina.
        let dentro = |c: [f64; 4], de: [f64; 4]| c[0] >= de[0] && c[1] >= de[1] && c[2] <= de[2] && c[3] <= de[3];
        let pi = caixa("22");
        assert!(dentro(pi, [-46.1, -11.0, -40.3, -2.7]), "{pi:?}");
        assert!(dentro(caixa("2204"), pi) && dentro(caixa("2211001"), pi));
        // Os códigos que não existem.
        assert!(geometria("99").is_none() && geometria("9999999").is_none() && geometria("").is_none() && geometria("abc").is_none());
        // O primeiro e o último do índice.
        assert!(geometria("11").is_some() && geometria(municipios::todos().iter().map(|m| m.codigo).max().unwrap()).is_some());
    }

    #[test]
    fn todo_territorio_da_tabela_tem_malha_leve() {
        for m in municipios::todos() {
            for c in [m.codigo, &m.codigo[..2], m.micro, m.meso] {
                if !c.is_empty() {
                    let g = geometria(c).unwrap_or_else(|| panic!("sem malha: {c}"));
                    // A cota de instruções do plugin passava longe de 10 mil vértices e estourava em
                    // 37 mil (a Zona da Mata exata): uma malha nova mais pesada pede outro teste.
                    let n = pontos(&g).len();
                    assert!(n <= 11_000, "{c}: {n} vértices");
                }
            }
        }
    }
}

#[cfg(test)]
mod testes_dos_limites {
    use super::*;
    use crate::TEMAS;

    #[test]
    fn a_folga_segue_a_origem_da_area() {
        assert_eq!(folga_do_miolo(true, true, 800.0), 3.0);
        assert_eq!(folga_do_miolo(true, false, 30.0), 1.0);
        // Um desenho de 3 km de lado não perde um limite que entra 800 m nele.
        assert!(folga_do_miolo(false, false, 4.2) < 0.05);
        assert_eq!(folga_do_miolo(false, false, 900.0), 1.0);
    }

    #[test]
    fn a_diagonal_de_um_grau() {
        assert!((diagonal_km([-43.0, -0.5, -42.0, 0.5]) - 157.3).abs() < 0.5);
    }

    #[test]
    fn o_tema_do_mar_existe() {
        assert!(TEMAS.iter().any(|t| t.id == LIMITES_NO_MAR && !t.recorta));
    }
}
