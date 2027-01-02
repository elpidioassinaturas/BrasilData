//! O uso e a cobertura da terra do MapBiomas (Coleção 11, 1985 a 2025, 30 m).
//!
//! - **De onde:** a API da plataforma MapBiomas (`prd.plataforma.mapbiomas.org/api/v1`) devolve,
//!   para um ano, o endereço dos mosaicos do mapa no Earth Engine, já com as cores da legenda
//!   oficial. É o caminho do plugin do MapBiomas para o QGIS.
//! - **O que entra:** um mapa de mosaicos (XYZ), para ver. Ele não é recortado pela área nem tem
//!   os valores das classes: o COG da coleção é nacional, e o RustGIS 0.5.0 não lê só a janela
//!   da área de um COG remoto como raster (opengeos/RustGIS#1204).
//! - **Validade:** o endereço do Earth Engine vale por algumas horas; um novo clique pede outro.
//! - **Desktop e web:** a API e os mosaicos mandam CORS.
//!
//! **Recortado pela área.** Com uma área e um RustGIS que lê a janela de um COG remoto como
//! raster (`layer.addUrl` com `bbox`, opengeos/RustGIS#1210, depois da 0.5.0), os anos do espelho
//! do Source Cooperative (Coleção 10, 2019 a 2024, um COG por ano em EPSG:4326, com a tabela de
//! cores e os nomes das classes) vêm como raster de classes: só a janela da área, recortada pelo
//! contorno e posta na grade do projeto com a classe mais frequente (`mode`). O bucket oficial
//! do MapBiomas recusa acesso anônimo desde outubro de 2026. Fora disso, o mapa de mosaicos.

use std::sync::OnceLock;

use serde_json::{Value, json};

/// A API da plataforma, com a organização pública (`tenantId`), que ela exige.
const API: &str = "https://prd.plataforma.mapbiomas.org/api/v1/brazil";
const ORGANIZACAO: &str = "tenantId=mapbiomas";

/// Os anos da coleção.
pub const PRIMEIRO_ANO: i64 = 1985;
pub const ULTIMO_ANO: i64 = 2025;

/// O controle do painel que escolhe o ano (de `PRIMEIRO_ANO` a `ULTIMO_ANO`).
pub const CONTROLE: &str = "mapbiomas-ano";

/// Os anos que o espelho do Source Cooperative tem (Coleção 10).
pub const ESPELHO_PRIMEIRO: i64 = 2019;
pub const ESPELHO_ULTIMO: i64 = 2024;

/// O COG de `ano` no espelho do Source Cooperative (cerca de 1,2 GB, lido por partes).
pub fn url_do_cog(ano: i64) -> String {
    format!("https://data.source.coop/tristangruppwri/mapbiomas/mapbiomas-brazil/mapbiomas_brazil_{ano}/mapbiomas_brazil_{ano}.tif")
}

/// Se o espelho tem `ano`.
pub fn no_espelho(ano: i64) -> bool {
    (ESPELHO_PRIMEIRO..=ESPELHO_ULTIMO).contains(&ano)
}

/// A célula do COG, em graus (30 m no equador).
const CELULA_GRAUS: f64 = 0.000_269_494_585_235_856_4;
/// A célula do COG, em metros, como o RustGIS a diz (no equador).
const CELULA_M: f64 = 30.000_137_228_455_536;
/// Quantos valores uma janela pode ter: o RustGIS lê até 64 milhões; abaixo disso, com folga.
const MAX_VALORES: f64 = 60_000_000.0;
/// A margem em volta do retângulo da área, em graus (cerca de 7 células): o recorte pelo
/// contorno e a projeção na grade não ficam sem dados na borda.
pub const MARGEM: f64 = 0.002;

/// A célula a pedir para a janela do retângulo `c` (com a margem), em metros: `None` quando a
/// janela de 30 m cabe; senão, a da primeira pirâmide do COG em que ela cabe (60 m, 120 m...),
/// arredondada para cima. O RustGIS lê o nível mais fino com célula até a pedida, e as pirâmides
/// do espelho tomam a classe mais frequente.
pub fn celula_da_janela(c: [f64; 4]) -> Option<f64> {
    let mut valores = ((c[2] - c[0] + 2.0 * MARGEM) / CELULA_GRAUS) * ((c[3] - c[1] + 2.0 * MARGEM) / CELULA_GRAUS);
    let mut celula = CELULA_M;
    while valores > MAX_VALORES {
        valores /= 4.0;
        celula *= 2.0;
    }
    (celula > CELULA_M).then(|| celula.ceil())
}

/// O retângulo da janela: o da área com a margem.
pub fn janela(c: [f64; 4]) -> [f64; 4] {
    [c[0] - MARGEM, c[1] - MARGEM, c[2] + MARGEM, c[3] + MARGEM]
}

/// A citação do recorte, como o MapBiomas pede.
pub const CITACAO_RECORTE: &str = "Projeto MapBiomas, Coleção 10 da Série Anual de Mapas de Cobertura e Uso da Terra do Brasil (30 m), pelo espelho do Source Cooperative (data.source.coop/tristangruppwri/mapbiomas). Recortado pela área e posto na grade do projeto com a classe mais frequente; os valores são os códigos da legenda do MapBiomas";

/// A licença do recorte.
pub const LICENCA_RECORTE: &str = "CC BY 4.0, pelos termos do MapBiomas (o espelho declara CC BY-SA 4.0)";

/// A citação, como o MapBiomas pede.
pub const CITACAO: &str = "Projeto MapBiomas, Coleção 11 da Série Anual de Mapas de Cobertura e Uso da Terra do Brasil (1985 a 2025, 30 m), pela API da plataforma MapBiomas (brasil.mapbiomas.org). Mapa para visualização, com as cores da legenda oficial; não recortado pela área";

/// A licença dos dados do MapBiomas.
pub const LICENCA: &str = "CC BY 4.0, pelos termos do MapBiomas";

/// O comando do uso e cobertura de 30 m, que tem o recorte pela área e as funções dele aqui.
pub const COBERTURA: &str = "mapbiomas-cobertura";

/// O que o pedido de um subtema leva de ano.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    /// Um ano.
    Anual,
    /// Nenhum: um mapa só.
    Constante,
    /// Dois anos, o início e o fim de um período (a frequência, o acumulado, o último ano...).
    Intervalo,
    /// Um ano e o mês, que vai no filtro.
    Mensal,
}

/// Um filtro da plataforma (a profundidade do solo, o mês, a estação...): a chave na API, o
/// parâmetro do comando, o nome na janela, as opções (valor e rótulo) e a padrão.
#[derive(Debug)]
pub struct Filtro {
    pub chave: String,
    pub param: String,
    pub rotulo: String,
    pub opcoes: Vec<(String, String)>,
    pub padrao: String,
}

/// Um subtema da plataforma MapBiomas, como o `mapbiomas.json` (feito pelo
/// `scripts/mapbiomas_tabela.py`) o descreve.
#[derive(Debug)]
pub struct Subtema {
    /// O comando do plugin que o traz.
    pub comando: String,
    /// O valor do parâmetro `subtema` num script.
    pub id: String,
    /// O nome na janela, na camada e no layout.
    pub nome: String,
    /// A chave do subtema e a da legenda na API.
    pub chave: String,
    pub legenda: String,
    pub tipo: Tipo,
    /// O primeiro e o último ano (sem anos num mapa constante).
    pub anos: Option<(i64, i64)>,
    /// A resolução do dado ("30 m", "10 m", "11 km").
    pub resolucao: String,
    /// A unidade das classes, quando elas são faixas de um número.
    pub unidade: String,
    pub filtro: Option<Filtro>,
    /// As classes que o mapa pinta (as folhas da legenda): o valor do pixel, o nome e a cor.
    pub classes: Vec<(u32, String, String)>,
    /// A citação, como o MapBiomas pede.
    pub citacao: String,
    /// A nota do layout: as cores da legenda oficial e que o mapa não é recortado.
    pub nota: String,
}

/// A tabela dos subtemas que o plugin traz.
pub fn tabela() -> &'static [Subtema] {
    static TABELA: OnceLock<Vec<Subtema>> = OnceLock::new();
    TABELA.get_or_init(|| ler_tabela(include_str!("../mapbiomas.json")))
}

/// Os subtemas do texto do `mapbiomas.json`.
fn ler_tabela(texto: &str) -> Vec<Subtema> {
    let v: Value = serde_json::from_str(texto).unwrap_or(Value::Null);
    let t = |s: &Value, k: &str| s[k].as_str().unwrap_or("").to_string();
    let txt = |s: &Value| s.as_str().unwrap_or("").to_string();
    v.as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            let tipo = match s["tipo"].as_str() {
                Some("constante") => Tipo::Constante,
                Some("intervalo") => Tipo::Intervalo,
                Some("mensal") => Tipo::Mensal,
                _ => Tipo::Anual,
            };
            let anos = s["anos"].as_array().and_then(|a| Some((a.first()?.as_i64()?, a.get(1)?.as_i64()?)));
            let filtro = s["filtro"].as_object().map(|f| Filtro {
                chave: txt(&f["chave"]),
                param: txt(&f["param"]),
                rotulo: txt(&f["rotulo"]),
                opcoes: f["opcoes"].as_array().into_iter().flatten().map(|o| (txt(&o[0]), txt(&o[1]))).collect(),
                padrao: txt(&f["padrao"]),
            });
            let classes: Vec<(u32, String, String)> = s["classes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|c| Some((u32::try_from(c[0].as_u64()?).ok()?, c[1].as_str()?.to_string(), c[2].as_str()?.to_string())))
                .collect();
            let (nome, resolucao) = (t(s, "nome"), t(s, "resolucao"));
            let periodo = anos.map(|(a, b)| format!("{a} a {b}, ")).unwrap_or_default();
            let citacao = format!(
                "Projeto MapBiomas, {nome} ({periodo}{resolucao}), pela API da plataforma MapBiomas (brasil.mapbiomas.org). Mapa para visualização, com as cores da legenda oficial; não recortado pela área"
            );
            let nota = nota_das_cores(&classes);
            Subtema {
                comando: t(s, "comando"),
                id: t(s, "id"),
                nome,
                chave: t(s, "chave"),
                legenda: t(s, "legenda"),
                tipo,
                anos,
                resolucao,
                unidade: t(s, "unidade"),
                filtro,
                classes,
                citacao,
                nota,
            }
        })
        .collect()
}

/// O nome em português da cor `hex` ("#1f8d49": "verde-escuro"), para dizer na nota do layout a
/// cor de cada classe (o RustGIS não põe na legenda as classes de um mapa de mosaicos).
pub fn nome_da_cor(hex: &str) -> String {
    let c = |i: usize| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).map_or(0.0, |v| f64::from(v) / 255.0);
    let (r, g, b) = (c(1), c(3), c(5));
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let d = max - min;
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    if s < 0.15 || d < 0.08 {
        let cinza = if l > 0.93 {
            "branco"
        } else if l < 0.12 {
            "preto"
        } else if l > 0.65 {
            "cinza-claro"
        } else if l < 0.35 {
            "cinza-escuro"
        } else {
            "cinza"
        };
        return cinza.into();
    }
    let h = if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let base = match h {
        h if !(12.0..345.0).contains(&h) => "vermelho",
        h if h < 45.0 && l < 0.42 => "marrom",
        h if h < 42.0 => "laranja",
        h if h < 50.0 && l < 0.5 => "marrom",
        h if h < 68.0 => "amarelo",
        h if h < 160.0 => "verde",
        h if h < 195.0 => "azul-esverdeado",
        h if h < 255.0 => "azul",
        h if h < 290.0 => "roxo",
        _ => "rosa",
    };
    if base == "marrom" || base == "azul-esverdeado" {
        base.into()
    } else if l > 0.78 {
        format!("{base}-claro")
    } else if l < 0.3 {
        format!("{base}-escuro")
    } else {
        base.into()
    }
}

/// A nota do layout de um mapa de `classes`: a cor de cada uma (até 8), ou a da primeira e a da
/// última (uma escala), e que o mapa é do Brasil inteiro.
fn nota_das_cores(classes: &[(u32, String, String)]) -> String {
    let par = |(_, nome, cor): &(u32, String, String)| format!("{}, {nome}", nome_da_cor(cor));
    let cores = match classes {
        [] => String::new(),
        [c] => format!("Cor da legenda oficial do MapBiomas: {}. ", par(c)),
        cs if cs.len() <= 8 => format!("Cores da legenda oficial do MapBiomas: {}. ", cs.iter().map(par).collect::<Vec<_>>().join("; ")),
        [p, .., u] => format!("Cores da legenda oficial do MapBiomas, em {} classes: de {} a {}. ", classes.len(), par(p), par(u)),
    };
    format!("{cores}Mapa do Brasil inteiro, não recortado pela área.")
}

/// Os subtemas do comando `comando`, na ordem da janela.
pub fn do_comando(comando: &str) -> impl Iterator<Item = &'static Subtema> {
    tabela().iter().filter(move |s| s.comando == comando)
}

/// Se `comando` traz um subtema da tabela como mapa para ver (todos menos o uso e cobertura de 30
/// m, que tem o recorte pela área).
pub fn eh_tema(comando: &str) -> bool {
    // O prefixo antes da tabela: ler o mapbiomas.json custa caro, e a janela pergunta isto de todo
    // comando (o radar passava do limite de instruções de um comando do RustGIS).
    comando.starts_with("mapbiomas-") && comando != COBERTURA && tabela().iter().any(|s| s.comando == comando)
}

/// O subtema `texto` (o id ou o nome) do comando; sem ele, o primeiro.
pub fn subtema(comando: &str, texto: Option<&str>) -> Result<&'static Subtema, String> {
    let primeiro = do_comando(comando).next().ok_or_else(|| format!("{comando} não é um tema do MapBiomas"))?;
    let Some(t) = texto.map(str::trim).filter(|t| !t.is_empty()) else { return Ok(primeiro) };
    do_comando(comando).find(|s| s.id == t || s.nome.to_lowercase() == t.to_lowercase()).ok_or_else(|| {
        let ids: Vec<&str> = do_comando(comando).map(|s| s.id.as_str()).collect();
        format!("subtema '{t}': use {}", ids.join(", "))
    })
}

/// O texto de um parâmetro (um número vira texto: o mês 3, o tamanho 500).
fn texto(v: &Value) -> Option<String> {
    match v {
        Value::String(t) => Some(t.trim().to_string()).filter(|t| !t.is_empty()),
        Value::Number(n) => n.as_f64().map(|x| if x.fract() == 0.0 { format!("{}", x as i64) } else { x.to_string() }),
        _ => None,
    }
}

/// Um pedido de mapa: o subtema, os anos (nenhum, o ano, ou o início e o fim do período) e a
/// opção do filtro.
#[derive(Debug)]
pub struct Pedido {
    pub subtema: &'static Subtema,
    pub anos: Vec<i64>,
    /// O valor e o rótulo da opção do filtro.
    pub opcao: Option<&'static (String, String)>,
}

/// O pedido do comando `comando` com os parâmetros `params` (`subtema`, `ano`, `desde` e o do
/// filtro). Sem o ano, vale `ano_do_painel` quando o subtema o tem, senão o último ano; num mensal,
/// o último completo, porque a plataforma publica o ano corrente mês a mês.
pub fn pedido(comando: &str, params: &Value, ano_do_painel: Option<i64>) -> Result<Pedido, String> {
    let s = subtema(comando, params.get("subtema").and_then(Value::as_str))?;
    let ano =
        |k: &str| params.get(k).and_then(texto).map(|t| t.parse::<f64>().map(|a| a as i64).map_err(|_| format!("{k} '{t}' não é um ano")));
    let anos = match (s.tipo, s.anos) {
        (Tipo::Constante, _) | (_, None) => Vec::new(),
        (tipo, Some((a, b))) => {
            let dentro = |x: i64| (a..=b).contains(&x);
            let ultimo = if tipo == Tipo::Mensal { b.min(ULTIMO_ANO) } else { b };
            let ate = ano("ano").transpose()?.or(ano_do_painel.filter(|x| dentro(*x))).unwrap_or(ultimo);
            if !dentro(ate) {
                return Err(format!("{}: o ano vai de {a} a {b}", s.nome));
            }
            if tipo == Tipo::Intervalo {
                let desde = ano("desde").transpose()?.unwrap_or(a);
                if !dentro(desde) || desde > ate {
                    return Err(format!("{}: o período vai de {a} a {b}, e o início (desde) não passa do ano", s.nome));
                }
                vec![desde, ate]
            } else {
                vec![ate]
            }
        }
    };
    let opcao = match &s.filtro {
        None => None,
        Some(f) => {
            let pedida = params.get(&f.param).and_then(texto).unwrap_or_else(|| f.padrao.clone());
            // O mês 3 é o "03" da plataforma (desde 12/2026; antes, "3").
            let numero = |x: &str| x.trim().parse::<i64>().ok();
            let achada = f.opcoes.iter().find(|(v, r)| {
                *v == pedida || r.to_lowercase() == pedida.to_lowercase() || numero(v).is_some_and(|n| numero(&pedida) == Some(n))
            });
            Some(achada.ok_or_else(|| {
                let todas: Vec<&str> = f.opcoes.iter().map(|(_, r)| r.as_str()).collect();
                format!("{}: {} '{pedida}' não existe; use {}", s.nome, f.rotulo.to_lowercase(), todas.join(", "))
            })?)
        }
    };
    Ok(Pedido { subtema: s, anos, opcao })
}

impl Pedido {
    /// O endereço que pede o mapa à API: os anos, todas as classes da legenda e o filtro.
    pub fn url(&self) -> String {
        let s = self.subtema;
        let mut u = format!("{API}/maps/map?subthemeKey={}&legendKey={}", s.chave, s.legenda);
        for a in &self.anos {
            u.push_str(&format!("&year={a}"));
        }
        for (v, ..) in &s.classes {
            u.push_str(&format!("&pixelValue={v}"));
        }
        if let (Some(f), Some((v, _))) = (&s.filtro, self.opcao) {
            // {"chave":"valor"}, com as chaves e os valores da plataforma (letras, números e _).
            u.push_str(&format!("&filters=%7B%22{}%22%3A%22{v}%22%7D", f.chave));
        }
        format!("{u}&{ORGANIZACAO}")
    }

    /// O que dizer quando a API falha num mês do ano corrente, que ela pode ainda não ter (ela
    /// responde 500, sem explicar); vazio nos outros pedidos.
    pub fn dica_da_falha(&self) -> &'static str {
        if self.subtema.tipo == Tipo::Mensal && self.anos.iter().any(|a| *a > ULTIMO_ANO) {
            ". O MapBiomas publica o ano corrente mês a mês: este mês pode ainda não ter saído; escolha um mês ou um ano anterior"
        } else {
            ""
        }
    }

    /// O nome da camada: o subtema, a opção do filtro e o ano ou o período.
    pub fn camada(&self) -> String {
        let s = self.subtema;
        let mut n = format!("{}{}", crate::PREFIXO, s.nome);
        match (s.tipo, self.anos.as_slice(), self.opcao) {
            (Tipo::Mensal, [a], Some((_, mes))) => n.push_str(&format!(", {} de {a}", mes.to_lowercase())),
            (_, anos, opcao) => {
                if let Some((_, r)) = opcao {
                    n.push_str(&format!(", {r}"));
                }
                match anos {
                    [a] => n.push_str(&format!(" {a}")),
                    [a, b] => n.push_str(&format!(" {a}–{b}")),
                    _ => {}
                }
            }
        }
        n + " (MapBiomas)"
    }
}

/// O subtema da camada de mosaicos `nome` ([`Pedido::camada`]), menos o uso e cobertura de 30 m.
pub fn da_camada(nome: &str) -> Option<&'static Subtema> {
    let n = nome.strip_prefix(crate::PREFIXO)?.strip_suffix(" (MapBiomas)")?;
    tabela()
        .iter()
        .filter(|s| s.comando != COBERTURA)
        .filter(|s| n.strip_prefix(s.nome.as_str()).is_some_and(|r| r.is_empty() || r.starts_with([' ', ','])))
        .max_by_key(|s| s.nome.len())
}

/// O endereço que pede o mapa de uso e cobertura de `ano` à API.
pub fn url_do_mapa(ano: i64) -> String {
    let s = do_comando(COBERTURA).next().expect("o uso e cobertura está no mapbiomas.json");
    Pedido { subtema: s, anos: vec![ano], opcao: None }.url()
}

/// Os parâmetros da janela do comando `id` como um script os daria: o subtema pelo id, e cada
/// opção de filtro pelo valor dela ([`crate::dialogos::normalizar`]).
pub fn normalizar(id: &str, p: &mut serde_json::Map<String, Value>) {
    if !eh_tema(id) {
        return;
    }
    if let Some(s) = p.get("subtema").and_then(Value::as_str).and_then(|t| do_comando(id).find(|s| s.nome == t)) {
        p.insert("subtema".into(), json!(s.id));
    }
    for f in do_comando(id).filter_map(|s| s.filtro.as_ref()) {
        if let Some((v, _)) = p.get(&f.param).and_then(Value::as_str).and_then(|t| f.opcoes.iter().find(|(_, r)| r == t)) {
            p.insert(f.param.clone(), json!(v));
        }
    }
}

/// As classes da Coleção 10 no COG do espelho, na ordem da legenda oficial: o código, o nome em
/// português (Legenda-Colecao-10-Legend-Code.pdf, que o arquivo cita) e a cor da tabela de cores do
/// próprio arquivo (lida com o gdalinfo em 09/11/2026), a mesma que o raster usa no mapa.
pub const CLASSES_10: [(u8, &str, &str); 38] = [
    (1, "Floresta", "#1f8d49"),
    (3, "Formação Florestal", "#1f8d49"),
    (4, "Formação Savânica", "#7dc975"),
    (5, "Mangue", "#04381d"),
    (6, "Floresta Alagável", "#007785"),
    (49, "Restinga Arbórea", "#02d659"),
    (10, "Vegetação Herbácea e Arbustiva", "#d6bc74"),
    (11, "Campo Alagado e Área Pantanosa", "#519799"),
    (12, "Formação Campestre", "#d6bc74"),
    (32, "Apicum", "#fc8114"),
    (29, "Afloramento Rochoso", "#ffaa5f"),
    (50, "Restinga Herbácea", "#ad5100"),
    (14, "Agropecuária", "#ffefc3"),
    (15, "Pastagem", "#edde8e"),
    (18, "Agricultura", "#e974ed"),
    (19, "Lavoura Temporária", "#c27ba0"),
    (39, "Soja", "#f5b3c8"),
    (20, "Cana", "#db7093"),
    (40, "Arroz", "#c71585"),
    (62, "Algodão (beta)", "#ff69b4"),
    (41, "Outras Lavouras Temporárias", "#f54ca9"),
    (36, "Lavoura Perene", "#d082de"),
    (46, "Café", "#d68fe2"),
    (47, "Citrus", "#9932cc"),
    (35, "Dendê", "#9065d0"),
    (48, "Outras Lavouras Perenes", "#e6ccff"),
    (9, "Silvicultura", "#7a5900"),
    (21, "Mosaico de Usos", "#ffefc3"),
    (22, "Área não Vegetada", "#d4271e"),
    (23, "Praia, Duna e Areal", "#ffa07a"),
    (24, "Área Urbanizada", "#d4271e"),
    (30, "Mineração", "#9c0027"),
    (75, "Usina Fotovoltaica (beta)", "#c12100"),
    (25, "Outras Áreas não Vegetadas", "#db4d4f"),
    (26, "Corpo d’Água", "#2532e4"),
    (33, "Rio, Lago e Oceano", "#2532e4"),
    (31, "Aquicultura", "#091077"),
    (27, "Não Observado", "#ffffff"),
];

/// O nome do estilo das classes no projeto.
pub const ESTILO_DAS_CLASSES: &str = "BrasilData: classes do MapBiomas";

/// Quantas células, no máximo, a camada das classes vetoriza: acima disso, uma cópia de células
/// maiores, com a classe mais frequente (o mesmo teto das manchas do DIST).
pub const MAX_CELULAS_CLASSES: f64 = 5.0e6;

/// A camada das classes de `ano`, polígonos logo abaixo do raster recortado. O nome dela é o
/// título das classes na legenda do layout, que mostra o nome da camada (opengeos/RustGIS#1654):
/// por isso vai sem o prefixo do plugin e diz o que o mapa mostra.
pub fn nome_das_classes(ano: i64) -> String {
    format!("Uso e cobertura da terra em {ano} (MapBiomas)")
}

/// Se `nome` é o de uma camada de classes ([`nome_das_classes`]).
pub fn eh_das_classes(nome: &str) -> bool {
    nome.strip_prefix("Uso e cobertura da terra em ")
        .and_then(|r| r.strip_suffix(" (MapBiomas)"))
        .is_some_and(|ano| ano.len() == 4 && ano.bytes().all(|b| b.is_ascii_digit()))
}

/// A célula, em metros, que a camada das classes vetoriza num retângulo `c` ([oeste, sul, leste,
/// norte], em graus) com células de `celula` metros: a própria, ou um múltiplo dela que deixe o
/// retângulo abaixo de [`MAX_CELULAS_CLASSES`].
pub fn celula_das_classes(c: [f64; 4], celula: f64) -> f64 {
    let lat = ((c[1] + c[3]) / 2.0).to_radians();
    let (largura, altura) = ((c[2] - c[0]) * 111_320.0 * lat.cos(), (c[3] - c[1]) * 110_570.0);
    let n = largura * altura / (celula * celula);
    if n <= MAX_CELULAS_CLASSES { celula } else { celula * (n / MAX_CELULAS_CLASSES).sqrt().ceil() }
}

/// O lado de uma célula de `metros` na unidade do sistema `epsg`: graus no WGS 84, metros nos outros.
pub fn celula_no_sistema(metros: f64, epsg: u32) -> f64 {
    if epsg == 4326 { metros / 111_320.0 } else { metros }
}

/// O estilo do raster recortado, no QML que o `style.importQgis` lê: cada código com a cor e o nome
/// da legenda oficial. O `raster.process` leva junto a tabela de cores do arquivo, mas o recorte do
/// GeoLibre (o caminho sem a extensão Imagens do RustGIS 0.7.0) a perde: com este estilo, os dois
/// saem iguais.
///
/// Com `presentes`, só essas classes (as da área): o painel Camadas lista uma linha por classe
/// do estilo. Os nomes vão no QML, mas o RustGIS 0.7.0 nomeia as classes de um raster só pelo
/// arquivo e mostra os códigos; os nomes ficam na camada das classes ([`nome_das_classes`]).
///
/// Args:
///     presentes: os códigos a pôr no estilo; `None` para todas as classes da Coleção 10.
///
/// Returns:
///     O texto do QML.
pub fn qml(presentes: Option<&[u8]>) -> String {
    let xml = |t: &str| t.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;");
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (v, nome, cor) in CLASSES_10.iter().filter(|(v, ..)| presentes.is_none_or(|p| p.contains(v))) {
        q.push_str(&format!(r#"<paletteEntry value="{v}" color="{cor}" alpha="255" label="{}"/>"#, xml(nome)));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// Os rasters recortados do MapBiomas que têm, no mapa, a camada das classes do mesmo ano: na
/// legenda do layout, a camada das classes (com os nomes) fica no lugar deles (que dariam os
/// códigos, desde que o RustGIS lista as classes de um raster, opengeos/RustGIS#1758).
///
/// Args:
///     nomes: os nomes das camadas do mapa.
///
/// Returns:
///     Os nomes desses rasters.
pub fn recortes_com_classes(nomes: &[String]) -> Vec<String> {
    nomes
        .iter()
        .filter(|n| eh_das_classes(n))
        .filter_map(|n| {
            let ano = n.strip_prefix("Uso e cobertura da terra em ")?.get(..4)?;
            let raster = format!("{}Uso e cobertura {ano} (MapBiomas, recortado)", crate::PREFIXO);
            nomes.contains(&raster).then_some(raster)
        })
        .collect()
}

/// A expressão do `edit.calculateField` que dá ao campo `classe` o nome da classe de `VALUE`.
pub fn expressao_das_classes() -> String {
    let casos: String = CLASSES_10.iter().map(|(v, nome, _)| format!(" WHEN VALUE = {v} THEN '{nome}'")).collect();
    format!("CASE{casos} ELSE '' END")
}

/// O estilo das classes (polígonos, campo `classe`), no formato do `style.add`: a cor da legenda
/// oficial, sem borda, na ordem da legenda. A legenda do layout lista só as classes que o mapa
/// desenha.
pub fn estilo_das_classes() -> String {
    let rgba = |h: &str| {
        let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        json!([c(1), c(3), c(5), 255])
    };
    let classes: Vec<Value> = CLASSES_10
        .iter()
        .map(|(_, nome, cor)| {
            json!([nome, {"fill": rgba(cor), "stroke": [0, 0, 0, 0], "stroke_width": 0.0, "size": 0.0, "marker": "Circle"}])
        })
        .collect();
    let nada = json!({"fill": [0, 0, 0, 0], "stroke": [0, 0, 0, 0], "stroke_width": 0.0, "size": 0.0, "marker": "Circle"});
    json!([{"name": ESTILO_DAS_CLASSES, "geometry": "Polygon",
        "renderer": {"Unique": {"field": "classe", "classes": classes, "other": nada, "ramp": "Harbour"}},
        "labels": {"enabled": false, "field": "classe", "size": 7.5, "color": [59, 50, 38, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
        "transparency": 0.0}])
    .to_string()
}

/// O endereço dos mosaicos na resposta da API (`{"url": "https://…/{z}/{x}/{y}"}`).
pub fn mosaicos(resposta: &Value) -> Option<String> {
    let url = resposta.get("url")?.as_str()?;
    (url.starts_with("https://") && url.contains("{z}") && url.contains("{x}") && url.contains("{y}")).then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_irrigacao_pede_as_tres_classes() {
        let p = pedido("mapbiomas-irrigacao", &json!({"ano": 2024}), None).unwrap();
        let u = p.url();
        assert!(u.contains("subthemeKey=agricultura-copia-r3u4y8_irrigation-systems-msxpu0&legendKey=irrigation-systems-s5s934&year=2024"));
        assert!(u.ends_with("&pixelValue=1&pixelValue=3&pixelValue=2&tenantId=mapbiomas"));
        // O nome de antes da tabela: as camadas dos projetos salvos continuam reconhecidas.
        assert_eq!(p.camada(), "BrasilData: Sistemas de irrigação 2024 (MapBiomas)");
        assert_eq!(da_camada(&p.camada()).map(|s| s.id.as_str()), Some("irrigacao"));
        assert!(da_camada("BrasilData: Uso e cobertura 2024 (MapBiomas)").is_none());
    }

    #[test]
    fn a_tabela_tem_os_temas_com_anos_classes_e_cores() {
        let t = tabela();
        assert!(t.len() >= 90, "{} subtemas", t.len());
        for s in t {
            assert!(!s.classes.is_empty(), "{}: sem classes", s.chave);
            assert!(s.classes.iter().all(|(_, n, c)| !n.is_empty() && c.len() == 7 && c.starts_with('#')), "{}", s.chave);
            assert_eq!(s.anos.is_none(), s.tipo == Tipo::Constante, "{}", s.chave);
            assert!(s.anos.is_none_or(|(a, b)| 1985 <= a && a <= b && b <= 2026), "{}", s.chave);
            assert_eq!(s.tipo == Tipo::Mensal, s.filtro.as_ref().is_some_and(|f| f.param == "mes"), "{}", s.chave);
            assert!(s.nota.ends_with("não recortado pela área.") && s.citacao.ends_with("não recortado pela área"));
            // Cada camada volta ao seu subtema.
            let p = pedido(&s.comando, &json!({"subtema": s.id}), None).unwrap();
            assert_eq!(da_camada(&p.camada()).map(|x| &x.chave), (s.comando != COBERTURA).then_some(&s.chave), "{}", p.camada());
        }
        for c in [
            "mapbiomas-solo",
            "mapbiomas-fogo",
            "mapbiomas-perda",
            "mapbiomas-secundaria",
            "mapbiomas-pastagem",
            "mapbiomas-agricultura",
            "mapbiomas-agua",
            "mapbiomas-degradacao",
            "mapbiomas-urbano",
            "mapbiomas-risco",
            "mapbiomas-atmosfera",
            "mapbiomas-costeira",
            "mapbiomas-fitofisionomia",
            "mapbiomas-cobertura-10m",
        ] {
            assert!(eh_tema(c), "{c}");
        }
        assert!(!eh_tema(COBERTURA) && !eh_tema("mapbiomas-mineracao"));
    }

    #[test]
    fn o_solo_pede_a_profundidade_no_filtro() {
        let p = pedido("mapbiomas-solo", &json!({"subtema": "argila", "profundidade": "090_100"}), Some(2020)).unwrap();
        assert!(p.anos.is_empty());
        let u = p.url();
        assert!(u.starts_with("https://prd.plataforma.mapbiomas.org/api/v1/brazil/maps/map?subthemeKey=soil_clay_fraction&legendKey="));
        assert!(u.ends_with("&filters=%7B%22depth%22%3A%22090_100%22%7D&tenantId=mapbiomas"), "{u}");
        assert_eq!(p.camada(), "BrasilData: Fração argila, 90 a 100 cm (MapBiomas)");
        // Pelo rótulo também; sem profundidade, a de 0 a 10 cm.
        let p = pedido("mapbiomas-solo", &json!({"subtema": "Classe textural", "profundidade": "0 a 30 cm"}), None).unwrap();
        assert_eq!(p.opcao.map(|o| o.0.as_str()), Some("000_030"));
        let p = pedido("mapbiomas-solo", &json!({"subtema": "areia"}), None).unwrap();
        assert_eq!(p.opcao.map(|o| o.0.as_str()), Some("000_010"));
        // A granulometria não tem a camada de 0 a 30 cm das classes texturais.
        let e = pedido("mapbiomas-solo", &json!({"subtema": "argila", "profundidade": "000_030"}), None).unwrap_err();
        assert!(e.contains("0 a 10 cm") && e.contains("profundidade"), "{e}");
        // O carbono é anual: o ano do painel, se a série o tem; senão, o último.
        let p = pedido("mapbiomas-solo", &json!({}), Some(2020)).unwrap();
        assert_eq!((p.subtema.id.as_str(), p.anos.as_slice()), ("carbono", &[2020][..]));
        let p = pedido("mapbiomas-solo", &json!({}), Some(2026)).unwrap();
        assert_eq!(p.anos, [2025]);
        assert!(pedido("mapbiomas-solo", &json!({"ano": 1980}), None).unwrap_err().contains("de 1985 a 2025"));
        assert!(pedido("mapbiomas-solo", &json!({"subtema": "fosforo"}), None).unwrap_err().contains("argila"));
    }

    #[test]
    fn um_periodo_pede_dois_anos_e_um_mes_vai_no_filtro() {
        let p = pedido("mapbiomas-fogo", &json!({"subtema": "frequencia", "desde": 2000, "ano": 2024}), None).unwrap();
        assert!(p.url().contains("&year=2000&year=2024&"));
        assert_eq!(p.camada(), "BrasilData: Frequência do fogo 2000–2024 (MapBiomas)");
        assert!(pedido("mapbiomas-fogo", &json!({"subtema": "frequencia", "desde": 2025, "ano": 2024}), None).is_err());
        let p = pedido("mapbiomas-atmosfera", &json!({"subtema": "chuva-mes", "ano": 2024, "mes": 3}), None).unwrap();
        assert!(p.url().contains("&year=2024&") && p.url().contains("&filters=%7B%22month%22%3A%2203%22%7D"));
        assert_eq!(p.camada(), "BrasilData: Precipitação mensal, março de 2024 (MapBiomas)");
        assert_eq!(da_camada(&p.camada()).map(|s| s.id.as_str()), Some("chuva-mes"));
        // Sem o ano, um mensal fica no último ano completo: dezembro do ano corrente ainda não saiu.
        let p = pedido("mapbiomas-atmosfera", &json!({"subtema": "chuva-mes", "mes": 12}), None).unwrap();
        assert_eq!((p.anos.as_slice(), p.dica_da_falha()), (&[ULTIMO_ANO][..], ""));
        let p = pedido("mapbiomas-atmosfera", &json!({"subtema": "chuva-mes", "ano": 2026, "mes": 12}), None).unwrap();
        assert!(p.dica_da_falha().contains("pode ainda não ter saído"));
        let p = pedido("mapbiomas-urbano", &json!({"subtema": "ilha-classe", "estacao": "inverno"}), None).unwrap();
        assert_eq!(p.camada(), "BrasilData: Classificação da ilha de calor (beta), inverno (MapBiomas)");
    }

    #[test]
    fn a_janela_manda_os_rotulos_e_o_script_os_valores() {
        let mut p = json!({"subtema": "Fração argila", "profundidade": "20 a 30 cm", "ano": 2024});
        normalizar("mapbiomas-solo", p.as_object_mut().unwrap());
        assert_eq!(p, json!({"subtema": "argila", "profundidade": "020_030", "ano": 2024}));
        let mut p = json!({"subtema": "Fração argila"});
        normalizar(COBERTURA, p.as_object_mut().unwrap());
        assert_eq!(p["subtema"], "Fração argila");
    }

    #[test]
    fn as_cores_tem_nome_em_portugues() {
        assert_eq!(nome_da_cor("#1f8d49"), "verde");
        assert_eq!(nome_da_cor("#04381d"), "verde-escuro");
        assert_eq!(nome_da_cor("#2532e4"), "azul");
        assert_eq!(nome_da_cor("#ffffff"), "branco");
        assert_eq!(nome_da_cor("#d4271e"), "vermelho");
        assert_eq!(nome_da_cor("#ffefc3"), "amarelo-claro");
        assert_eq!(nome_da_cor("#662506"), "marrom");
        let s = subtema("mapbiomas-irrigacao", None).unwrap();
        assert!(s.nota.starts_with("Cores da legenda oficial do MapBiomas: "), "{}", s.nota);
        assert!(s.nota.contains(", Pivô central de Irrigação"), "{}", s.nota);
        let s = subtema("mapbiomas-solo", Some("argila")).unwrap();
        assert!(s.nota.contains("em 10 classes: de ") && s.nota.contains(", entre 0 e 10%"), "{}", s.nota);
    }

    #[test]
    fn o_estilo_do_recorte_tem_as_cores_e_os_nomes_da_legenda() {
        let q = qml(None);
        assert!(q.contains(r##"<paletteEntry value="3" color="#1f8d49" alpha="255" label="Formação Florestal"/>"##));
        assert_eq!(q.matches("<paletteEntry ").count(), CLASSES_10.len());
        assert!(q.starts_with("<qgis>") && q.ends_with("</qgis>"));
        // Só as classes da área.
        let q = qml(Some(&[3, 15, 24]));
        assert_eq!(q.matches("<paletteEntry ").count(), 3);
        assert!(q.contains(r#"value="15""#) && !q.contains(r#"value="9""#));
    }

    #[test]
    fn o_raster_com_classes_sai_da_legenda() {
        let nomes: Vec<String> = [
            "BrasilData: Uso e cobertura 2024 (MapBiomas, recortado)",
            "Uso e cobertura da terra em 2024 (MapBiomas)",
            "BrasilData: Uso e cobertura 2019 (MapBiomas, recortado)",
            "BrasilData: área",
        ]
        .map(String::from)
        .into();
        // O de 2019 não tem a camada das classes: fica na legenda.
        assert_eq!(recortes_com_classes(&nomes), ["BrasilData: Uso e cobertura 2024 (MapBiomas, recortado)"]);
        assert!(recortes_com_classes(&nomes[..1]).is_empty());
    }

    #[test]
    fn o_mapa_de_um_ano_pede_as_classes_e_a_organizacao() {
        let u = url_do_mapa(2025);
        assert!(u.starts_with("https://prd.plataforma.mapbiomas.org/api/v1/brazil/maps/map?subthemeKey=coverage_coverage-30m-droufo&legendKey=coverage-bypu14&year=2025&pixelValue=3&"));
        // As folhas da legenda: pedir uma classe-mãe não pinta as filhas.
        assert_eq!(u.matches("&pixelValue=").count(), 33);
        assert!(!u.contains("&pixelValue=14&") && !u.contains("&pixelValue=1&"));
        assert!(u.ends_with("&tenantId=mapbiomas"));
    }

    #[test]
    fn a_janela_de_um_municipio_e_de_30_m_e_a_de_um_estado_vem_de_uma_piramide() {
        // Viçosa (MG): cerca de 0,25° por 0,23°, menos de 1 milhão de células.
        assert_eq!(celula_da_janela([-43.0, -20.85, -42.75, -20.62]), None);
        // Minas Gerais: cerca de 12,5° por 9,5°, muito acima de 60 milhões.
        // A Zona da Mata (MG): 10.450 × 8.939 células de 30 m, acima de 64 milhões; o RustGIS
        // pediu "cellSize": 61 ou mais, a pirâmide de 60 m.
        assert_eq!(celula_da_janela([-43.37, -22.92, -40.56, -20.52]), Some(61.0));
        // Minas Gerais: cerca de 11° por 9°: a pirâmide de 240 m (cerca de 21 milhões de células).
        assert_eq!(celula_da_janela([-51.05, -22.93, -39.85, -14.23]), Some(241.0));
        let j = janela([-43.0, -20.85, -42.75, -20.62]);
        for (v, e) in j.iter().zip([-43.002, -20.852, -42.748, -20.618]) {
            assert!((v - e).abs() < 1e-9, "{j:?}");
        }
    }

    #[test]
    fn o_espelho_tem_de_2019_a_2024() {
        assert!(!no_espelho(2018) && no_espelho(2019) && no_espelho(2024) && !no_espelho(2025));
        assert_eq!(
            url_do_cog(2024),
            "https://data.source.coop/tristangruppwri/mapbiomas/mapbiomas-brazil/mapbiomas_brazil_2024/mapbiomas_brazil_2024.tif"
        );
    }

    #[test]
    fn a_resposta_da_os_mosaicos_ou_nada() {
        let ok = json!({"url": "https://earthengine.googleapis.com/v1/projects/mapbiomas/maps/abc/tiles/{z}/{x}/{y}"});
        assert_eq!(mosaicos(&ok).as_deref(), Some("https://earthengine.googleapis.com/v1/projects/mapbiomas/maps/abc/tiles/{z}/{x}/{y}"));
        assert_eq!(mosaicos(&json!({"url": "http://x/{z}/{x}/{y}"})), None);
        assert_eq!(mosaicos(&json!({"erro": "x"})), None);
    }

    #[test]
    fn as_classes_tem_codigo_unico_e_a_cor_do_arquivo() {
        let mut codigos: Vec<u8> = CLASSES_10.iter().map(|c| c.0).collect();
        codigos.sort_unstable();
        codigos.dedup();
        assert_eq!(codigos.len(), CLASSES_10.len());
        // Algumas cores da tabela do COG de 2024.
        let cor = |v: u8| CLASSES_10.iter().find(|c| c.0 == v).map(|c| c.2);
        assert_eq!(cor(3), Some("#1f8d49"));
        assert_eq!(cor(15), Some("#edde8e"));
        assert_eq!(cor(24), Some("#d4271e"));
        assert_eq!(cor(33), Some("#2532e4"));
        assert!(CLASSES_10.iter().all(|c| c.2.len() == 7 && c.2.starts_with('#') && !c.1.contains('\'')));
    }

    #[test]
    fn a_expressao_e_o_estilo_dao_nome_e_cor_a_cada_classe() {
        let e = expressao_das_classes();
        assert!(e.starts_with("CASE WHEN VALUE = 1 THEN 'Floresta' WHEN VALUE = 3 THEN 'Formação Florestal'"));
        assert!(e.ends_with(" ELSE '' END"));
        let s: Value = serde_json::from_str(&estilo_das_classes()).unwrap();
        let u = &s[0]["renderer"]["Unique"];
        assert_eq!(u["field"], "classe");
        assert_eq!(u["classes"].as_array().unwrap().len(), CLASSES_10.len());
        assert_eq!(
            u["classes"][1],
            json!(["Formação Florestal", {"fill": [31, 141, 73, 255], "stroke": [0, 0, 0, 0],
            "stroke_width": 0.0, "size": 0.0, "marker": "Circle"}])
        );
        assert_eq!(s[0]["name"], ESTILO_DAS_CLASSES);
    }

    #[test]
    fn as_classes_de_uma_area_grande_vem_de_celulas_maiores() {
        // Viçosa (MG), 30 m: cerca de 700 mil células, a própria célula.
        assert_eq!(celula_das_classes([-43.0, -20.85, -42.75, -20.62], 30.0), 30.0);
        // A Zona da Mata (MG), 30 m: cerca de 90 milhões de células; 5 vezes a célula (150 m) fica
        // abaixo de 5 milhões.
        let z = celula_das_classes([-43.37, -22.92, -40.56, -20.52], 30.0);
        assert_eq!(z, 150.0);
        assert_eq!(nome_das_classes(2024), "Uso e cobertura da terra em 2024 (MapBiomas)");
        assert!(eh_das_classes(&nome_das_classes(2019)));
        // Minas Gerais nas células de 15″ do GLWD passa do limite: a célula maior vai em graus.
        let grossa = celula_das_classes([-51.05, -22.93, -39.85, -14.23], 440.0);
        assert!(grossa > 440.0);
        assert!((celula_no_sistema(grossa, 4326) * 111_320.0 - grossa).abs() < 1e-6 && celula_no_sistema(grossa, 4326) < 0.01);
        assert_eq!(celula_no_sistema(grossa, 10857), grossa);
        assert!(!eh_das_classes("Uso e cobertura da terra em 2024 (outra fonte)"));
        assert!(!eh_das_classes("BrasilData: Uso e cobertura 2024 (MapBiomas)"));
    }
}
