//! A imagem sem nuvens do cubo do INPE (Brazil Data Cube): o "melhor pixel" das datas de 16 dias
//! de um período, em cor verdadeira ou em falsa-cor.
//!
//! Os cubos de 16 dias já guardam, em cada data, a observação menos nublada da quinzena; onde
//! todas estavam nubladas, fica a nuvem. Por isso o comando lê a máscara de nuvem de cada data na
//! área, ordena as datas pela parte limpa dentro dela e dá a cada célula a primeira data limpa
//! nessa ordem.
//!
//! Este módulo tem as escolhas (bandas, máscaras, contraste, ordem), as expressões da Raster
//! Calculator do GeoLibre e os nomes das camadas; quem chama o RustGIS é o `comandos.rs`. A
//! escolha do caminho fica em [`caminho`] e em [`por_data_cabe_no_clique`]: com mais de uma data, o
//! `cube.reduce` com `mask` e `stat: "first"` (opengeos/RustGIS#2596), em até 4 leituras; com uma
//! data, ou num RustGIS sem o `firstDate`, uma leitura por data e banda e a Raster Calculator, com
//! a máscara dilatada (as bordas de nuvem escapam ao SCL do Sentinel-2).

use serde_json::{Value, json};

use crate::PREFIXO;
use crate::bdc::{FIM, STAC, Satelite};
use crate::datas::Data;

/// Os satélites do comando, na ordem da janela (o MODIS não tem as bandas de cor no cubo).
pub const SATELITES: [Satelite; 3] = [Satelite::Sentinel2, Satelite::Landsat, Satelite::Cbers4];

/// O período mais longo de um clique, em dias: um ano, cerca de 23 datas (cada uma é uma leitura
/// da máscara).
pub const MAX_DIAS: i64 = 366;

/// A parte nublada a partir da qual uma data fica de fora (não acrescenta nenhuma célula limpa).
pub const TODA_NUBLADA: f64 = 0.999;

/// As células de uma leitura, no máximo (cerca de 35 × 35 km a 10 m): cada data e banda é uma
/// camada de Float32 na memória, e os arquivos do cubo não têm pirâmides.
pub const MAX_CELULAS: f64 = 12.0e6;

/// O lado das células a ler na área `c` (oeste, sul, leste, norte, em graus): o do satélite, ou
/// maior, para não passar de [`MAX_CELULAS`]. Arredondado ao metro.
pub fn celula_de_leitura(s: Satelite, c: [f64; 4]) -> f64 {
    let minima = (metros_quadrados(c) / MAX_CELULAS).sqrt();
    s.celula().max(minima.ceil())
}

/// A área do retângulo `c` (em graus), em m², aproximada.
fn metros_quadrados(c: [f64; 4]) -> f64 {
    let lat = ((c[1] + c[3]) / 2.0).to_radians();
    (c[2] - c[0]).abs() * 111_320.0 * lat.cos() * (c[3] - c[1]).abs() * 110_574.0
}

/// O nome da camada temporária de uma leitura, de uma máscara ou de uma banda num dia:
/// "BrasilData: sem nuvens SCL 2025-07-12 (Sentinel-2)". O que um clique anterior leu serve.
pub fn temporaria(s: Satelite, banda: &str, d: Data) -> String {
    format!("{PREFIXO}sem nuvens {banda} {} ({})", d.iso(), s.nome())
}

/// O nome de uma camada temporária de um passo que não é leitura ("nuvem", "melhor B04"…).
pub fn passo(s: Satelite, o_que: &str, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}sem nuvens {o_que} {} a {} ({})", inicio.iso(), fim.iso(), s.nome())
}

/// A composição das cores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Composicao {
    /// Vermelho, verde e azul: a cor que o olho veria.
    Natural,
    /// Infravermelho próximo, vermelho e verde: a vegetação em vermelho.
    FalsaCor,
}

impl Composicao {
    /// A composição pelo parâmetro (`natural`, `falsa-cor`).
    pub fn ler(texto: &str) -> Option<Composicao> {
        match texto.trim().to_lowercase().as_str() {
            "natural" | "cor-verdadeira" | "verdadeira" | "rgb" => Some(Composicao::Natural),
            "falsa-cor" | "falsa" | "infravermelho" | "nir" => Some(Composicao::FalsaCor),
            _ => None,
        }
    }

    /// O valor do parâmetro.
    pub fn id(self) -> &'static str {
        match self {
            Composicao::Natural => "natural",
            Composicao::FalsaCor => "falsa-cor",
        }
    }

    /// Como o nome da camada diz a composição.
    pub fn nome(self) -> &'static str {
        match self {
            Composicao::Natural => "cor verdadeira",
            Composicao::FalsaCor => "falsa-cor",
        }
    }
}

/// As bandas do STAC que vão no vermelho, no verde e no azul.
pub fn bandas(s: Satelite, c: Composicao) -> Option<[&'static str; 3]> {
    Some(match (s, c) {
        (Satelite::Sentinel2, Composicao::Natural) => ["B04", "B03", "B02"],
        (Satelite::Sentinel2, Composicao::FalsaCor) => ["B08", "B04", "B03"],
        (Satelite::Landsat, Composicao::Natural) => ["red", "green", "blue"],
        (Satelite::Landsat, Composicao::FalsaCor) => ["nir08", "red", "green"],
        (Satelite::Cbers4, Composicao::Natural) => ["BAND15", "BAND14", "BAND13"],
        (Satelite::Cbers4, Composicao::FalsaCor) => ["BAND16", "BAND15", "BAND14"],
        (Satelite::Modis, _) => return None,
    })
}

/// O contraste fixo de cada canal (vermelho, verde, azul), em reflectância (0 a 1): o mesmo em
/// todas as áreas e datas, para que as imagens se comparem. O do Sentinel-2 vem do teste em
/// Viçosa-MG (inverno de 2025), e serve ao Landsat; o do CBERS-4 WFI, que tem o azul mais alto e
/// menos contraste, dá a mesma cor média nas mesmas datas. Na falsa-cor,
/// o infravermelho da vegetação vai de 0,05 a 0,45, e o vermelho e o verde ficam como na cor
/// verdadeira.
pub fn contraste(s: Satelite, c: Composicao) -> ([f64; 3], [f64; 3]) {
    let (min, max) = match s {
        Satelite::Cbers4 => ([0.012, 0.02, 0.018], [0.13, 0.11, 0.093]),
        _ => ([0.01, 0.02, 0.01], [0.16, 0.13, 0.10]),
    };
    match c {
        Composicao::Natural => (min, max),
        Composicao::FalsaCor => ([0.05, min[0], min[1]], [0.45, max[0], max[1]]),
    }
}

/// A máscara de nuvem de um satélite no cubo: a banda e o teste de "limpo".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mascara {
    /// A banda de qualidade no STAC.
    pub banda: &'static str,
    /// As classes limpas, quando a banda é de classes (o SCL e o CMASK); vazio no Landsat, que
    /// vale pela contagem de observações limpas (`CLEAROB` > 0).
    pub limpas: &'static [u8],
    /// Quantas células a nuvem cresce para os lados (a dilatação).
    pub dilatacao: u32,
}

/// As classes limpas do SCL do Sentinel-2: 2 (sombra escura do terreno), 4 (vegetação), 5 (solo
/// exposto), 6 (água) e 7 (não classificado, quase sempre limpo). Ficam de fora 0 (sem dado),
/// 1 (saturado), 3 (sombra de nuvem), 8 a 10 (nuvens e cirros) e 11 (neve).
pub const SCL_LIMPAS: [u8; 5] = [2, 4, 5, 6, 7];

/// A máscara do satélite `s`: Sentinel-2 `SCL` ∈ {2, 4, 5, 6, 7}, dilatada 2 células (20 m);
/// Landsat `CLEAROB` > 0, dilatada 1 (30 m); CBERS-4 WFI `CMASK` = 127, dilatada 1 (64 m).
pub fn mascara(s: Satelite) -> Option<Mascara> {
    match s {
        Satelite::Sentinel2 => Some(Mascara { banda: "SCL", limpas: &SCL_LIMPAS, dilatacao: 2 }),
        Satelite::Landsat => Some(Mascara { banda: "CLEAROB", limpas: &[], dilatacao: 1 }),
        Satelite::Cbers4 => Some(Mascara { banda: "CMASK", limpas: &[127], dilatacao: 1 }),
        Satelite::Modis => None,
    }
}

impl Mascara {
    /// O teste de "limpo" da camada `nome` na Raster Calculator. As células sem dado chegam como
    /// NaN, e toda comparação com NaN é falsa: elas contam como nuvem (o `CLEAROB` 0 e o `CMASK`
    /// 255 são o "sem dado" dos arquivos).
    pub fn limpo(&self, nome: &str) -> String {
        let n = format!("\"{nome}\"");
        if self.limpas.is_empty() {
            return format!("({n} > 0)");
        }
        // Classes seguidas viram um intervalo: 4, 5, 6, 7 é "≥ 4 e ≤ 7".
        let mut partes = Vec::new();
        let mut i = 0;
        while i < self.limpas.len() {
            let mut j = i;
            while j + 1 < self.limpas.len() && self.limpas[j + 1] == self.limpas[j] + 1 {
                j += 1;
            }
            if j > i {
                partes.push(format!("(({n} >= {}) && ({n} <= {}))", self.limpas[i], self.limpas[j]));
            } else {
                partes.push(format!("({n} == {})", self.limpas[i]));
            }
            i = j + 1;
        }
        if partes.len() == 1 { partes.remove(0) } else { format!("({})", partes.join(" || ")) }
    }

    /// A expressão da nuvem de uma data: 1 onde não é limpo, 0 onde é.
    pub fn nuvem(&self, nome: &str) -> String {
        format!("if({}, 0, 1)", self.limpo(nome))
    }

    /// O lado da janela do filtro de máximo que dilata a nuvem (1 célula para cada lado: 3).
    pub fn janela(&self) -> u32 {
        2 * self.dilatacao + 1
    }
}

/// Uma data do cubo na área, com a parte dela coberta de nuvem (de 0 a 1), já dilatada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataNaArea {
    pub data: Data,
    pub nuvem: f64,
}

/// As datas na ordem em que preenchem a imagem: a menos nublada na área primeiro; num empate, a
/// mais recente. As de toda nublada ficam de fora.
pub fn ordenar(datas: &[DataNaArea]) -> Vec<DataNaArea> {
    let mut v: Vec<DataNaArea> = datas.iter().copied().filter(|d| d.nuvem.is_finite() && d.nuvem < TODA_NUBLADA).collect();
    v.sort_by(|a, b| a.nuvem.total_cmp(&b.nuvem).then(b.data.cmp(&a.data)));
    v
}

/// As datas dos compostos do período, pela resposta da busca de itens do STAC
/// (`search`): o início de cada composto de 16 dias, de `inicio` a `fim`, sem
/// repetir (cada data tem um item por tile), da mais antiga à mais recente.
pub fn datas_dos_itens(resposta: &Value, inicio: Data, fim: Data) -> Vec<Data> {
    let mut v: Vec<Data> = resposta["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let p = &f["properties"];
            let t = p["start_datetime"].as_str().or(p["datetime"].as_str())?;
            crate::bdc::ler_data(t.get(0..10)?)
        })
        .filter(|d| *d >= inicio && *d <= fim)
        .collect();
    v.sort();
    v.dedup();
    v
}

/// O endereço da busca dos itens da coleção do satélite `s` no retângulo `c`, de `inicio` a `fim`
/// (até 1000 itens: um ano de datas em até 40 tiles). Vêm só o id e as propriedades: com os
/// endereços dos arquivos, cada item tem cerca de 15 KB, e 3 meses num município grande (Paracatu,
/// 42 itens, 633 KB) passavam das 500 milhões de instruções do comando. O `fields` é da busca
/// (`search`); a parte nublada não vem daqui, e sim da máscara de cada data na área.
pub fn url_dos_itens(s: Satelite, c: [f64; 4], inicio: Data, fim: Data) -> String {
    format!(
        "{STAC}search?collections={}&bbox={},{},{},{}&datetime={}T00:00:00Z/{}T23:59:59Z&limit=1000&fields=properties.start_datetime,-assets,-links,-geometry,-bbox,-stac_version,-stac_extensions",
        s.colecao(),
        c[0],
        c[1],
        c[2],
        c[3],
        inicio.iso(),
        fim.iso()
    )
}

/// O "melhor pixel": a expressão que dá, em cada célula, o valor da primeira entrada cuja nuvem é
/// 0, nesta ordem, ou 0 onde nenhuma é limpa. Cada entrada é (camada da nuvem, valor): o valor é
/// um nome de camada (a banda) ou um número (a data de origem).
pub fn melhor_pixel(entradas: &[(String, Valor)]) -> String {
    entradas.iter().rev().fold("0".to_string(), |resto, (nuvem, v)| {
        let v = match v {
            Valor::Camada(c) => format!("\"{c}\""),
            Valor::Numero(n) => n.to_string(),
        };
        format!("if((\"{nuvem}\" == 0), {v}, {resto})")
    })
}

/// O valor de uma entrada do [`melhor_pixel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Valor {
    Camada(String),
    Numero(u32),
}

/// As camadas de uma expressão da Raster Calculator, na ordem em que os nomes aparecem nela, sem
/// repetir. O RustGIS 0.7.0 liga as entradas à expressão pela posição, não pelo nome: elas têm
/// de ir nesta ordem (depois dele, opengeos/RustGIS#2591, pelo nome, e esta ordem continua certa).
pub fn entradas_da_expressao(expressao: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (k, pedaco) in expressao.split('"').enumerate() {
        if k % 2 == 1 && !v.iter().any(|n| n == pedaco) {
            v.push(pedaco.to_string());
        }
    }
    v
}

/// A camada da imagem: "BrasilData: Imagem sem nuvens em cor verdadeira de 01/06/2025 a
/// 31/08/2025 (Sentinel-2, cubo do INPE)".
pub fn camada(s: Satelite, c: Composicao, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}Imagem sem nuvens em {} de {} a {} ({}{FIM}", c.nome(), inicio.texto(), fim.texto(), s.nome())
}

/// A camada da data de origem de cada célula: "BrasilData: Data de origem da imagem sem nuvens de
/// 01/06/2025 a 31/08/2025 (Sentinel-2, cubo do INPE)".
pub fn camada_da_data(s: Satelite, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}Data de origem da imagem sem nuvens de {} a {} ({}{FIM}", inicio.texto(), fim.texto(), s.nome())
}

/// Se a camada `nome` é uma imagem sem nuvens ou a data de origem dela.
pub fn eh_sem_nuvens(nome: &str) -> bool {
    crate::bdc::satelite_da_camada(nome).is_some()
        && (nome.starts_with(&format!("{PREFIXO}Imagem sem nuvens "))
            || nome.starts_with(&format!("{PREFIXO}Data de origem da imagem sem nuvens ")))
}

/// As cores das datas de origem, na ordem de preferência (uma paleta qualitativa de 12; depois
/// ela se repete).
const CORES_DAS_DATAS: [&str; 12] =
    ["#1f77b4", "#ff7f0e", "#2ca02c", "#d62728", "#9467bd", "#8c564b", "#e377c2", "#7f7f7f", "#bcbd22", "#17becf", "#aec7e8", "#ffbb78"];

/// O estilo da data de origem, como estilo do QGIS (`style.importQgis`, renderizador "paletted"):
/// o valor `k` é a k-ésima data de `ordem`, com a data como rótulo; o 0 (nenhuma data limpa),
/// transparente.
pub fn qml_da_data(ordem: &[Data]) -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    q.push_str(r##"<paletteEntry value="0" color="#000000" alpha="0" label="Nenhuma data limpa"/>"##);
    for (k, d) in ordem.iter().enumerate() {
        let cor = CORES_DAS_DATAS[k % CORES_DAS_DATAS.len()];
        q.push_str(&format!(r#"<paletteEntry value="{}" color="{cor}" alpha="255" label="{}"/>"#, k + 1, d.texto()));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// Confere o período pedido: o do índice ([`crate::bdc::conferir_periodo`]) e até um ano.
pub fn conferir_periodo(s: Satelite, inicio: Data, fim: Data) -> Result<(), String> {
    crate::bdc::conferir_periodo(s, inicio, fim)?;
    if fim.dias() - inicio.dias() > MAX_DIAS {
        return Err("o período passa de 1 ano: escolha um mais curto (o clique lê a máscara de cada data de 16 dias)".into());
    }
    Ok(())
}

/// Como o comando monta a imagem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caminho {
    /// Uma leitura do `cube.reduce` por data e banda (`start` = `end`), a nuvem crescida e o
    /// melhor pixel pela Raster Calculator e pelo Maximum Filter do GeoLibre, a junção pelo
    /// Composite Bands. Funciona do RustGIS 0.7.0 em diante e dá a data de origem.
    PorData,
    /// Uma leitura do `cube.reduce` por banda, com `mask` e `stat: "first"` na ordem da parte
    /// limpa (opengeos/RustGIS#2596, depois da 0.7.0), ou uma das três juntas; a data de origem
    /// com o `firstDate`. Sem a nuvem crescida.
    PeloCubeReduce,
}

/// O caminho, pelos parâmetros que o `cube.reduce` deste RustGIS diz aceitar (o `params` dele no
/// `info.commands`) e por haver a Raster Calculator do GeoLibre. O [`Caminho::PorData`] vem
/// primeiro, mesmo com o `cube.reduce` com máscara: só ele cresce a nuvem (as bordas que escapam
/// ao SCL); o comando o troca quando ele não cabe no clique ([`por_data_cabe_no_clique`]). O [`Caminho::PeloCubeReduce`] fica para um
/// RustGIS sem a Raster Calculator; sem nenhum dos dois, `None`.
pub fn caminho(parametros_do_cube_reduce: &str, calculadora: bool) -> Option<Caminho> {
    let tem = |p: &str| parametros_do_cube_reduce.contains(p);
    if calculadora {
        Some(Caminho::PorData)
    } else if tem("\"mask\"") && tem("\"first\"") && tem("\"order\"") {
        Some(Caminho::PeloCubeReduce)
    } else {
        None
    }
}

/// Se um erro diz que uma ferramenta não existe: um RustGIS sem as ferramentas do GeoLibre ("unknown
/// tool" no 0.7.0; o aviso do [`crate::extensoes::erro_da_ferramenta`] desde o 0.8.0).
pub fn ferramenta_ausente(erro: &str) -> bool {
    erro.contains("unknown tool") || crate::extensoes::falta_o_geolibre(erro)
}

/// O aviso de um RustGIS sem as ferramentas de que a imagem precisa.
pub const PRECISA_DO_GEOLIBRE: &str = "a imagem sem nuvens precisa das ferramentas Raster Calculator, Maximum Filter e Composite Bands do GeoLibre, que se instalam à parte (painel Geoprocessamento, Instalar as ferramentas Whitebox e GeoLibre, cerca de 20 MB), num RustGIS 0.7.0 ou mais novo";

/// Quantos `cube.reduce` o RustGIS guarda para um comando clicado (`MAX_SUMMARIES`), somando os que
/// lê e os que já chegaram: eles só saem da conta quando o comando termina. No `rustgis-cli` a
/// leitura é na hora, sem esse limite.
pub const LEITURAS_NO_CLIQUE: usize = 4;

/// Se o [`Caminho::PorData`] cabe num clique com `datas` datas: uma máscara por data e, no mínimo,
/// as três bandas da data mais limpa.
pub fn por_data_cabe_no_clique(datas: usize) -> bool {
    datas + 3 <= LEITURAS_NO_CLIQUE
}

/// Se este RustGIS dá a imagem e a data de origem pelo [`Caminho::PeloCubeReduce`]: no máximo
/// quatro leituras (três bandas e a data), com qualquer número de datas.
pub fn da_a_data_pelo_cube_reduce(parametros_do_cube_reduce: &str) -> bool {
    caminho(parametros_do_cube_reduce, false) == Some(Caminho::PeloCubeReduce) && tem_data_de_origem(parametros_do_cube_reduce)
}

/// As células que as três bandas juntas podem ter. O `cube.reduce` recusa mais de 32 milhões de
/// valores na saída (células × bandas); a folga cobre o retângulo da área, que gira
/// uns graus no Albers do cubo e cresce, mais ainda se for alongado.
pub const MAX_CELULAS_JUNTAS: f64 = 7.0e6;

/// Se as três bandas da área `c` cabem numa leitura só (`assets`). Conta as células do nível da
/// pirâmide que o `cube.reduce` lê, o mais próximo da [`celula_de_leitura`]: cada um dobra a célula.
pub fn bandas_cabem_juntas(s: Satelite, c: [f64; 4], parametros_do_cube_reduce: &str) -> bool {
    let nivel = (celula_de_leitura(s, c) / s.celula()).log2().round().max(0.0);
    let lida = s.celula() * 2f64.powf(nivel);
    parametros_do_cube_reduce.contains("\"assets\"") && metros_quadrados(c) / (lida * lida) <= MAX_CELULAS_JUNTAS
}

/// Os parâmetros do `cube.reduce` das três bandas de uma vez, com a máscara de
/// [`cube_reduce_com_mascara`]; `stat` é "first" (a imagem) ou "firstDate" (a data de cada célula).
pub fn cube_reduce_das_bandas(
    s: Satelite,
    comp: Composicao,
    c: [f64; 4],
    inicio: Data,
    fim: Data,
    stat: &str,
    nome: &str,
) -> Option<Value> {
    let bandas = bandas(s, comp)?;
    let mut p = cube_reduce_com_mascara(s, bandas[0], c, inicio, fim, nome)?;
    p.as_object_mut()?.remove("asset");
    p["assets"] = json!(bandas);
    p["stat"] = json!(stat);
    Some(p)
}

/// Os parâmetros do `cube.reduce` de uma banda no [`Caminho::PeloCubeReduce`]: a máscara da
/// data de cada célula e a primeira data limpa, na ordem da parte limpa na área.
pub fn cube_reduce_com_mascara(s: Satelite, banda: &str, c: [f64; 4], inicio: Data, fim: Data, nome: &str) -> Option<Value> {
    let celula = celula_de_leitura(s, c);
    let m = mascara(s)?;
    let teste = if m.limpas.is_empty() { json!({"asset": m.banda, "drop": [0]}) } else { json!({"asset": m.banda, "keep": m.limpas}) };
    Some(json!({
        "url": STAC, "collection": s.colecao(), "asset": banda, "bbox": c, "start": inicio.iso(), "end": fim.iso(),
        "cellSize": celula, "mask": teste, "stat": "first", "order": "clear", "name": nome,
    }))
}

// --- As cenas (resolução cheia): o comando "cenas-sem-nuvens" ---------------------------------
//
// As coleções de cenas do STAC do INPE (as "ARD": reflectância de superfície, cena a cena), em vez
// dos cubos de 16 dias: o Sentinel-2 L2A (`S2_L2A-1`, desde 2018, com a máscara SCL) e o Landsat
// Coleção 2 nível 2 (`landsat-2`, desde 1985, com o `qa_pixel`). O `cube.reduce` com `mask` e
// `stat: "first"` (opengeos/RustGIS#2596, RustGIS 0.8.0) dá a cada célula a primeira cena limpa,
// na ordem da parte limpa na área; a cena da véspera já entra, sem esperar o composto de 16 dias.
// Os arquivos abrem pelo navegador (CORS), mas a junção das bandas é a Composite Bands do GeoLibre.

/// O período mais longo de um clique nas cenas, em dias (cerca de 4 meses: umas 25 cenas do
/// Sentinel-2 e 10 do Landsat numa área; cada banda lê todas).
pub const MAX_DIAS_CENAS: i64 = 123;

/// O dia em que o Sentinel-2 L2A passou a vir com o deslocamento de −1000 (o processamento 04.00):
/// desde ele, a reflectância é o número × 0,0001 − 0,1. O STAC do INPE só declara a escala 0,0001,
/// que o RustGIS aplica; o −0,1 fica com o plugin.
pub const DESCONTO_DO_S2: Data = Data { ano: 2022, mes: 1, dia: 25 };

/// Os satélites das cenas.
pub const SATELITES_DAS_CENAS: [Satelite; 2] = [Satelite::Sentinel2, Satelite::Landsat];

/// A coleção de cenas do satélite `s` no STAC do INPE.
pub fn colecao_das_cenas(s: Satelite) -> Option<&'static str> {
    match s {
        Satelite::Sentinel2 => Some("S2_L2A-1"),
        Satelite::Landsat => Some("landsat-2"),
        _ => None,
    }
}

/// O primeiro dia das cenas do satélite `s` no STAC do INPE.
pub fn inicio_das_cenas(s: Satelite) -> Data {
    match s {
        Satelite::Landsat => Data { ano: 1985, mes: 1, dia: 7 },
        _ => Data { ano: 2018, mes: 1, dia: 2 },
    }
}

/// O lado das células das cenas, em metros.
pub fn celula_das_cenas(s: Satelite) -> f64 {
    match s {
        Satelite::Landsat => 30.0,
        _ => 10.0,
    }
}

/// A máscara das cenas, como o `mask` do `cube.reduce`: no Sentinel-2, o SCL nas classes limpas
/// (as mesmas do cubo); no Landsat, o `qa_pixel` sem os bits de sem dado (0), nuvem dilatada (1),
/// cirro (2), nuvem (3) e sombra de nuvem (4).
pub fn mascara_das_cenas(s: Satelite) -> Option<Value> {
    match s {
        Satelite::Sentinel2 => Some(json!({"asset": "SCL", "keep": SCL_LIMPAS})),
        Satelite::Landsat => Some(json!({"asset": "qa_pixel", "bits": {"unset": [0, 1, 2, 3, 4]}})),
        _ => None,
    }
}

/// A conta que passa o valor lido à reflectância (de 0 a 1), na `bandMath`: no Landsat, o número
/// cru × 0,0000275 − 0,2; no Sentinel-2 desde [`DESCONTO_DO_S2`], −0,1 (o RustGIS já multiplicou
/// por 0,0001); antes dele, nada. Um período que cruza aquele dia mistura as duas contas: recusado.
pub fn conta_das_cenas(s: Satelite, inicio: Data, fim: Data) -> Result<Option<&'static str>, String> {
    match s {
        Satelite::Landsat => Ok(Some("b1 * 0.0000275 - 0.2")),
        Satelite::Sentinel2 if inicio >= DESCONTO_DO_S2 => Ok(Some("b1 - 0.1")),
        Satelite::Sentinel2 if fim < DESCONTO_DO_S2 => Ok(None),
        Satelite::Sentinel2 => Err(format!(
            "o período cruza {}: o Sentinel-2 mudou o processamento nesse dia, e as cenas de antes e de depois têm escalas diferentes. Escolha um período antes ou depois dele",
            DESCONTO_DO_S2.texto()
        )),
        _ => Err("as cenas são só do Sentinel-2 e do Landsat".into()),
    }
}

/// Confere o período pedido às cenas do satélite `s`.
pub fn conferir_periodo_das_cenas(s: Satelite, inicio: Data, fim: Data) -> Result<(), String> {
    if fim < inicio {
        return Err(format!("o fim ({}) vem antes do início ({})", fim.texto(), inicio.texto()));
    }
    if inicio < inicio_das_cenas(s) {
        return Err(format!("as cenas do {} no INPE começam em {}", s.nome(), inicio_das_cenas(s).texto()));
    }
    if fim.dias() - inicio.dias() > MAX_DIAS_CENAS {
        return Err("o período passa de 4 meses: escolha um mais curto (cada banda lê todas as cenas do período)".into());
    }
    conta_das_cenas(s, inicio, fim).map(|_| ())
}

/// Os parâmetros do `cube.reduce` de uma banda das cenas: a máscara de cada cena e a primeira
/// cena limpa, na ordem da parte limpa na área.
pub fn cube_reduce_das_cenas(s: Satelite, banda: &str, c: [f64; 4], inicio: Data, fim: Data, nome: &str) -> Option<Value> {
    let celula = celula_das_cenas(s).max(celula_de_leitura(s, c));
    Some(json!({
        "url": STAC, "collection": colecao_das_cenas(s)?, "asset": banda, "bbox": c, "start": inicio.iso(), "end": fim.iso(),
        "cellSize": celula, "mask": mascara_das_cenas(s)?, "stat": "first", "order": "clear", "name": nome,
    }))
}

/// A camada da imagem das cenas: "BrasilData: Imagem sem nuvens das cenas em cor verdadeira de
/// 01/06/2025 a 31/08/2025 (Sentinel-2, cubo do INPE)" (o "cubo do INPE" é o Brazil Data Cube,
/// onde as cenas estão).
pub fn camada_das_cenas(s: Satelite, c: Composicao, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}Imagem sem nuvens das cenas em {} de {} a {} ({}{FIM}", c.nome(), inicio.texto(), fim.texto(), s.nome())
}

/// Se a camada é uma imagem das cenas ou a data de origem dela (e não do cubo).
pub fn eh_das_cenas(nome: &str) -> bool {
    nome.starts_with(&format!("{PREFIXO}Imagem sem nuvens das cenas "))
        || nome.starts_with(&format!("{PREFIXO}Data de origem da imagem sem nuvens das cenas "))
}

/// Se o `cube.reduce` deste RustGIS tem o `stat: "firstDate"` (opengeos/RustGIS#3182, depois da
/// 0.8.0): a data de onde veio cada célula do "first". Com ele, a imagem das cenas vem com a camada
/// da data de origem.
pub fn tem_data_de_origem(parametros_do_cube_reduce: &str) -> bool {
    parametros_do_cube_reduce.contains("\"firstDate\"")
}

/// Os parâmetros do `cube.reduce` da data de origem das cenas: os da banda `banda` em
/// [`cube_reduce_das_cenas`], com `stat: "firstDate"`. Cada célula recebe os dias desde
/// 01/01/1970 da cena que o "first" escolhe nela: a mesma máscara e a mesma ordem, portanto a
/// mesma cena da imagem.
pub fn cube_reduce_da_data_das_cenas(s: Satelite, banda: &str, c: [f64; 4], inicio: Data, fim: Data, nome: &str) -> Option<Value> {
    let mut p = cube_reduce_das_cenas(s, banda, c, inicio, fim, nome)?;
    p["stat"] = json!("firstDate");
    Some(p)
}

/// A camada da data de origem da imagem das cenas: "BrasilData: Data de origem da imagem sem
/// nuvens das cenas de 01/06/2025 a 31/08/2025 (Sentinel-2, cubo do INPE)".
pub fn camada_da_data_das_cenas(s: Satelite, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}Data de origem da imagem sem nuvens das cenas de {} a {} ({}{FIM}", inicio.texto(), fim.texto(), s.nome())
}

/// O estilo da data de origem das cenas, como estilo do QGIS (renderizador "paletted"). Cada data
/// de `datas`, da mais antiga à mais recente, tem como valor os dias desde 01/01/1970 (o
/// `firstDate`), a cor da vez e a data como rótulo.
pub fn qml_da_data_em_dias(datas: &[Data]) -> String {
    let mut q = String::from(r#"<qgis><pipe><rasterrenderer type="paletted" band="1" opacity="1"><colorPalette>"#);
    for (k, d) in datas.iter().enumerate() {
        let cor = CORES_DAS_DATAS[k % CORES_DAS_DATAS.len()];
        q.push_str(&format!(r#"<paletteEntry value="{}" color="{cor}" alpha="255" label="{}"/>"#, d.dias(), d.texto()));
    }
    q.push_str("</colorPalette></rasterrenderer></pipe></qgis>");
    q
}

/// A citação das cenas do satélite `s`.
pub fn citacao_das_cenas(s: Satelite) -> String {
    let origem = match s {
        Satelite::Landsat => "cenas Landsat Coleção 2 nível 2 (USGS)",
        _ => "cenas Sentinel-2/MSI nível 2A (Copernicus, ESA)",
    };
    format!(
        "Brazil Data Cube (INPE), coleção {} (https://data.inpe.br/bdc/), de {origem}; Ferreira, K. R. et al., Earth Observation Data Cubes for Brazil: Requirements, Methodology and Products, Remote Sensing 12(24), 4033, 2020, doi:10.3390/rs12244033",
        colecao_das_cenas(s).unwrap_or("")
    )
}

// ---------------------------------------------------------------- HLS
// O Harmonized Landsat Sentinel-2 v2.0 da NASA (LP DAAC): as cenas do Landsat 8/9 (HLSL30) e do
// Sentinel-2A/B/C (HLSS30) na mesma grade de 30 m dos tiles MGRS, com a reflectância corrigida
// entre os sensores e a máscara Fmask. O STAC do CMR é público, mas os arquivos pedem o login
// Earthdata (o RustGIS manda o token guardado). O do Planetary Computer, com endereços assinados que
// expiram, o `cube.reduce` recusa. Cada metade lê as três bandas num `cube.reduce` (`assets`), com
// a primeira cena limpa; a imagem é o Sentinel-2 onde ele tem uma cena limpa, e o Landsat no resto.

/// O STAC do LP DAAC no CMR.
pub const STAC_HLS: &str = "https://cmr.earthdata.nasa.gov/stac/LPCLOUD";

/// As duas metades do HLS, na ordem em que valem: a coleção e o satélite.
pub const COLECOES_HLS: [(&str, &str); 2] = [("HLSS30_2.0", "Sentinel-2"), ("HLSL30_2.0", "Landsat")];

/// O primeiro dia do HLS (o HLSL30; o HLSS30 começa em 28/11/2015).
pub const INICIO_HLS: Data = Data { ano: 2013, mes: 4, dia: 11 };

/// O valor de `satelite` do HLS.
pub const ID_HLS: &str = "hls";

/// O fim do nome das camadas do HLS.
pub const FIM_HLS: &str = " (HLS, NASA)";

/// As bandas de cada metade (vermelho, verde, azul): no Sentinel-2, o infravermelho é o B8A, o
/// estreito, que o HLS harmoniza com o B05 do Landsat.
pub fn bandas_hls(colecao: &str, c: Composicao) -> [&'static str; 3] {
    match (colecao.starts_with("HLSS30"), c) {
        (_, Composicao::Natural) => ["B04", "B03", "B02"],
        (true, Composicao::FalsaCor) => ["B8A", "B04", "B03"],
        (false, Composicao::FalsaCor) => ["B05", "B04", "B03"],
    }
}

/// A máscara do HLS: o Fmask sem os bits de nuvem (1), de vizinho de nuvem ou sombra (2) e de
/// sombra de nuvem (3). O 255 de sem dado tem todos os bits: fica de fora.
pub fn mascara_hls() -> Value {
    json!({"asset": "Fmask", "bits": {"unset": [1, 2, 3]}})
}

/// O `cube.reduce` de uma metade do HLS: as três bandas da primeira cena limpa de cada célula
/// (`stat: "first"`), ou a data dela (`"firstDate"`), na ordem da parte limpa na área.
pub fn cube_reduce_hls(colecao: &str, comp: Composicao, c: [f64; 4], inicio: Data, fim: Data, stat: &str, nome: &str) -> Value {
    json!({
        "url": STAC_HLS, "collection": colecao, "assets": bandas_hls(colecao, comp), "bbox": c, "start": inicio.iso(), "end": fim.iso(),
        "cellSize": celula_hls(c), "mask": mascara_hls(), "stat": stat, "order": "clear", "name": nome,
    })
}

/// O lado das células do HLS na área `c`: 30 m, ou mais, para não passar de [`MAX_CELULAS`].
pub fn celula_hls(c: [f64; 4]) -> f64 {
    celula_de_leitura(Satelite::Landsat, c)
}

/// A conta que passa o número lido à reflectância (o HLS guarda reflectância × 10 000).
pub const CONTA_HLS: &str = "b1 * 0.0001";

/// Confere o período pedido ao HLS.
pub fn conferir_periodo_hls(inicio: Data, fim: Data) -> Result<(), String> {
    if fim < inicio {
        return Err(format!("o fim ({}) vem antes do início ({})", fim.texto(), inicio.texto()));
    }
    if inicio < INICIO_HLS {
        return Err(format!("o HLS começa em {}", INICIO_HLS.texto()));
    }
    if fim.dias() - inicio.dias() > MAX_DIAS_CENAS {
        return Err("o período passa de 4 meses: escolha um mais curto (cada banda lê todas as cenas do período)".into());
    }
    Ok(())
}

/// A camada da imagem do HLS: "BrasilData: Imagem sem nuvens das cenas em cor verdadeira de
/// 01/09/2026 a 30/11/2026 (HLS, NASA)".
pub fn camada_hls(c: Composicao, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}Imagem sem nuvens das cenas em {} de {} a {}{FIM_HLS}", c.nome(), inicio.texto(), fim.texto())
}

/// A camada da data de origem da imagem do HLS.
pub fn camada_da_data_hls(inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}Data de origem da imagem sem nuvens das cenas de {} a {}{FIM_HLS}", inicio.texto(), fim.texto())
}

/// Se a camada é uma imagem do HLS ou a data de origem dela.
pub fn eh_hls(nome: &str) -> bool {
    eh_das_cenas(nome) && nome.ends_with(FIM_HLS)
}

/// O nome de uma camada de passagem do HLS.
pub fn passo_hls(o_que: &str, inicio: Data, fim: Data) -> String {
    format!("{PREFIXO}sem nuvens HLS {o_que} {} a {}", inicio.iso(), fim.iso())
}

pub const CITACAO_HLS: &str = "NASA, Harmonized Landsat Sentinel-2 (HLS) v2.0: HLSS30 (Sentinel-2A/B/C MSI) e HLSL30 (Landsat 8/9 OLI), reflectância de superfície a 30 m (Masek, J. et al. 2021, HLS Sentinel-2 MSI Surface Reflectance Daily Global 30m v2.0, doi:10.5067/HLS/HLSS30.002; HLS Operational Land Imager Surface Reflectance and TOA Brightness Daily Global 30m v2.0, doi:10.5067/HLS/HLSL30.002), do LP DAAC da NASA pelo STAC do CMR; a primeira cena limpa (Fmask) de cada célula";
pub const LICENCA_HLS: &str = "dados da NASA, sem restrições de uso, com a citação";

#[cfg(test)]
mod testes {
    use super::*;

    fn d(ano: i64, mes: u32, dia: u32) -> Data {
        Data { ano, mes, dia }
    }

    #[test]
    fn mascaras_por_satelite() {
        let s2 = mascara(Satelite::Sentinel2).unwrap();
        assert_eq!(s2.banda, "SCL");
        assert_eq!(s2.nuvem("S"), r#"if((("S" == 2) || (("S" >= 4) && ("S" <= 7))), 0, 1)"#);
        assert_eq!(s2.janela(), 5);
        let l = mascara(Satelite::Landsat).unwrap();
        assert_eq!((l.banda, l.limpo("C")), ("CLEAROB", r#"("C" > 0)"#.to_string()));
        assert_eq!(l.janela(), 3);
        let c = mascara(Satelite::Cbers4).unwrap();
        assert_eq!((c.banda, c.limpo("M")), ("CMASK", r#"("M" == 127)"#.to_string()));
        assert_eq!(c.nuvem("M"), r#"if(("M" == 127), 0, 1)"#);
        assert_eq!(mascara(Satelite::Modis), None);
        assert!(SATELITES.iter().all(|s| mascara(*s).is_some()));
    }

    #[test]
    fn o_scl_limpo_e_o_do_teste_de_vicosa() {
        // O mesmo teste do gerar_expressao_melhor_pixel.py: 2, ou de 4 a 7.
        let e = mascara(Satelite::Sentinel2).unwrap().limpo("SCL_0712");
        assert_eq!(e, r#"(("SCL_0712" == 2) || (("SCL_0712" >= 4) && ("SCL_0712" <= 7)))"#);
    }

    #[test]
    fn o_hls() {
        assert_eq!(bandas_hls("HLSS30_2.0", Composicao::FalsaCor), ["B8A", "B04", "B03"]);
        assert_eq!(bandas_hls("HLSL30_2.0", Composicao::FalsaCor), ["B05", "B04", "B03"]);
        assert_eq!(bandas_hls("HLSL30_2.0", Composicao::Natural), ["B04", "B03", "B02"]);
        let (i, f) = (d(2026, 9, 1), d(2026, 11, 30));
        let p = cube_reduce_hls("HLSS30_2.0", Composicao::Natural, [-43.0, -21.0, -42.9, -20.9], i, f, "first", "x");
        assert_eq!(p["mask"]["bits"]["unset"], json!([1, 2, 3]));
        assert_eq!(p["cellSize"], json!(30.0));
        assert_eq!(p["start"], json!("2026-09-01"));
        let n = camada_hls(Composicao::Natural, i, f);
        assert_eq!(n, "BrasilData: Imagem sem nuvens das cenas em cor verdadeira de 01/09/2026 a 30/11/2026 (HLS, NASA)");
        assert!(eh_hls(&n) && eh_das_cenas(&n));
        assert!(eh_hls(&camada_da_data_hls(i, f)));
        assert!(conferir_periodo_hls(d(2012, 1, 1), d(2012, 2, 1)).is_err());
        assert!(conferir_periodo_hls(d(2026, 1, 1), d(2026, 6, 1)).is_err());
        assert!(conferir_periodo_hls(i, f).is_ok());
    }

    #[test]
    fn bandas_e_contraste() {
        assert_eq!(bandas(Satelite::Sentinel2, Composicao::Natural), Some(["B04", "B03", "B02"]));
        assert_eq!(bandas(Satelite::Sentinel2, Composicao::FalsaCor), Some(["B08", "B04", "B03"]));
        assert_eq!(bandas(Satelite::Landsat, Composicao::FalsaCor), Some(["nir08", "red", "green"]));
        assert_eq!(bandas(Satelite::Cbers4, Composicao::Natural), Some(["BAND15", "BAND14", "BAND13"]));
        assert_eq!(bandas(Satelite::Modis, Composicao::Natural), None);
        assert_eq!(contraste(Satelite::Sentinel2, Composicao::Natural), ([0.01, 0.02, 0.01], [0.16, 0.13, 0.10]));
        assert_eq!(contraste(Satelite::Sentinel2, Composicao::FalsaCor), ([0.05, 0.01, 0.02], [0.45, 0.16, 0.13]));
        assert_eq!(contraste(Satelite::Cbers4, Composicao::FalsaCor).1, [0.45, 0.13, 0.11]);
        assert_eq!(Composicao::ler("Falsa-cor"), Some(Composicao::FalsaCor));
        assert_eq!(Composicao::ler("natural"), Some(Composicao::Natural));
        assert_eq!(Composicao::ler("pancromática"), None);
    }

    #[test]
    fn a_ordem_e_a_parte_limpa() {
        let datas = [
            DataNaArea { data: d(2025, 8, 13), nuvem: 0.008 },
            DataNaArea { data: d(2025, 8, 29), nuvem: 0.305 },
            DataNaArea { data: d(2025, 7, 12), nuvem: 0.0 },
            DataNaArea { data: d(2025, 6, 26), nuvem: 0.0 },
            DataNaArea { data: d(2025, 6, 10), nuvem: 1.0 },
            DataNaArea { data: d(2025, 7, 28), nuvem: f64::NAN },
        ];
        let o: Vec<Data> = ordenar(&datas).into_iter().map(|x| x.data).collect();
        // A menos nublada primeiro; no empate, a mais recente; as de toda nublada e sem medida, fora.
        assert_eq!(o, vec![d(2025, 7, 12), d(2025, 6, 26), d(2025, 8, 13), d(2025, 8, 29)]);
    }

    #[test]
    fn o_melhor_pixel_e_as_entradas() {
        let e = melhor_pixel(&[("N1".to_string(), Valor::Camada("B1".into())), ("N2".to_string(), Valor::Camada("B2".into()))]);
        assert_eq!(e, r#"if(("N1" == 0), "B1", if(("N2" == 0), "B2", 0))"#);
        assert_eq!(entradas_da_expressao(&e), vec!["N1", "B1", "N2", "B2"]);
        let datas = melhor_pixel(&[("N1".to_string(), Valor::Numero(1)), ("N2".to_string(), Valor::Numero(2))]);
        assert_eq!(datas, r#"if(("N1" == 0), 1, if(("N2" == 0), 2, 0))"#);
        assert_eq!(entradas_da_expressao(&datas), vec!["N1", "N2"]);
        assert_eq!(melhor_pixel(&[]), "0");
        // Nomes com espaços e dois-pontos, como os das camadas do plugin.
        let n = temporaria(Satelite::Sentinel2, "SCL", d(2025, 7, 12));
        assert_eq!(n, "BrasilData: sem nuvens SCL 2025-07-12 (Sentinel-2)");
        let e = mascara(Satelite::Sentinel2).unwrap().nuvem(&n);
        assert_eq!(entradas_da_expressao(&e), vec![n]);
    }

    #[test]
    fn datas_dos_itens_do_stac() {
        let r = json!({"features": [
            {"properties": {"datetime": "2025-05-25T00:00:00Z"}},
            {"properties": {"start_datetime": "2025-06-10T00:00:00Z", "datetime": "2025-06-10T00:00:00Z"}},
            {"properties": {"datetime": "2025-06-10T00:00:00Z"}},
            {"properties": {"datetime": "2025-08-29T00:00:00Z"}},
            {"properties": {"datetime": "2025-07-12T00:00:00Z"}},
            {"properties": {}},
        ]});
        let v = datas_dos_itens(&r, d(2025, 6, 1), d(2025, 8, 31));
        assert_eq!(v, vec![d(2025, 6, 10), d(2025, 7, 12), d(2025, 8, 29)]);
        let u = url_dos_itens(Satelite::Sentinel2, [-43.0, -20.8, -42.7, -20.6], d(2025, 6, 1), d(2025, 8, 31));
        assert!(u.starts_with("https://data.inpe.br/bdc/stac/v1/search?collections=S2-16D-2&bbox=-43,-20.8,-42.7,-20.6&"));
        assert!(u.contains("datetime=2025-06-01T00:00:00Z/2025-08-31T23:59:59Z"));
        // Sem os endereços dos arquivos, que não cabem nas instruções do comando.
        assert!(u.contains("&fields=properties.start_datetime,-assets,-links"));
    }

    #[test]
    fn os_nomes_das_camadas_dizem_o_satelite() {
        let (a, b) = (d(2025, 6, 1), d(2025, 8, 31));
        let n = camada(Satelite::Sentinel2, Composicao::Natural, a, b);
        assert_eq!(n, "BrasilData: Imagem sem nuvens em cor verdadeira de 01/06/2025 a 31/08/2025 (Sentinel-2, cubo do INPE)");
        // A citação da coleção vem pelo nome, como no índice.
        assert_eq!(crate::bdc::satelite_da_camada(&n), Some(Satelite::Sentinel2));
        assert!(!crate::bdc::eh_serie(&n));
        let dt = camada_da_data(Satelite::Cbers4, a, b);
        assert_eq!(dt, "BrasilData: Data de origem da imagem sem nuvens de 01/06/2025 a 31/08/2025 (CBERS-4 WFI, cubo do INPE)");
        assert_eq!(crate::bdc::satelite_da_camada(&dt), Some(Satelite::Cbers4));
        assert!(eh_sem_nuvens(&n) && eh_sem_nuvens(&dt));
        assert!(!eh_sem_nuvens(&crate::bdc::camada(Satelite::Sentinel2, crate::bdc::Indice::Ndvi, crate::bdc::Estatistica::Media, a, b)));
        let f = camada(Satelite::Landsat, Composicao::FalsaCor, a, b);
        assert!(f.contains("em falsa-cor de") && crate::bdc::satelite_da_camada(&f) == Some(Satelite::Landsat));
    }

    #[test]
    fn o_estilo_da_data_de_origem() {
        let q = qml_da_data(&[d(2025, 7, 12), d(2025, 8, 13)]);
        assert_eq!(q.matches("<paletteEntry").count(), 3);
        assert!(q.contains(r##"value="1" color="#1f77b4" alpha="255" label="12/07/2025""##));
        assert!(q.contains(r#"value="2""#) && q.contains(r#"label="13/08/2025""#));
        assert!(q.contains(r##"value="0" color="#000000" alpha="0""##));
    }

    #[test]
    fn a_celula_cresce_com_a_area() {
        // Viçosa-MG: cerca de 26 × 20 km, a 10 m (5,7 milhões de células).
        assert_eq!(celula_de_leitura(Satelite::Sentinel2, [-43.003, -20.838, -42.754, -20.655]), 10.0);
        assert_eq!(celula_de_leitura(Satelite::Cbers4, [-43.003, -20.838, -42.754, -20.655]), 64.0);
        // Um quadrado de 1° (cerca de 104 × 111 km): mais de 10 m.
        let c = celula_de_leitura(Satelite::Sentinel2, [-44.0, -21.0, -43.0, -20.0]);
        assert!((30.0..35.0).contains(&c), "{c}");
    }

    #[test]
    fn periodo() {
        assert!(conferir_periodo(Satelite::Sentinel2, d(2025, 6, 1), d(2025, 8, 31)).is_ok());
        assert!(conferir_periodo(Satelite::Sentinel2, d(2025, 6, 1), d(2025, 6, 10)).is_err());
        assert!(conferir_periodo(Satelite::Sentinel2, d(2024, 6, 1), d(2025, 8, 31)).is_err());
        assert!(conferir_periodo(Satelite::Cbers4, d(2015, 6, 1), d(2015, 8, 31)).is_err());
    }

    #[test]
    fn o_caminho_segue_o_cube_reduce() {
        let v070 = r#"{"cube"?: …, "stat": "mean"|"min"|"max", "start"?, "end"?, "name"?: text}"#;
        // O do RustGIS da main depois da 0.7.0 (opengeos/RustGIS#2596).
        let depois = r#"{"mask"?: {"asset": the items' quality band, and one of "keep": [classes]}, "stat": "mean"|"median"|"first" (the best pixel), "order"?: first's order of the dates: "clear"}"#;
        // Com a Raster Calculator, sempre o caminho por data (a nuvem crescida e a data de origem).
        assert_eq!(caminho(v070, true), Some(Caminho::PorData));
        assert_eq!(caminho(depois, true), Some(Caminho::PorData));
        // Sem ela, o cube.reduce com máscara, se houver.
        assert_eq!(caminho(depois, false), Some(Caminho::PeloCubeReduce));
        assert_eq!(caminho(v070, false), None);
        assert!(ferramenta_ausente("geolibre:raster_calculator: unknown tool"));
        assert!(ferramenta_ausente("unknown tool 'geolibre:maximum_filter'"));
        assert!(!ferramenta_ausente("no raster layer 'x'"));
        let e = "gp.run: no tool 'geolibre:maximum_filter' is published; locate or reload external tools from the native app first";
        assert!(ferramenta_ausente(&crate::extensoes::erro_da_ferramenta(e.into())));
        let p =
            cube_reduce_com_mascara(Satelite::Sentinel2, "B04", [-43.0, -20.8, -42.7, -20.6], d(2025, 6, 1), d(2025, 8, 31), "x").unwrap();
        assert_eq!(p["mask"], json!({"asset": "SCL", "keep": [2, 4, 5, 6, 7]}));
        assert_eq!((p["stat"].as_str(), p["order"].as_str(), p["cellSize"].as_f64()), (Some("first"), Some("clear"), Some(10.0)));
        let l = cube_reduce_com_mascara(Satelite::Landsat, "red", [0.0; 4], d(2025, 6, 1), d(2025, 8, 31), "x").unwrap();
        assert_eq!(l["mask"], json!({"asset": "CLEAROB", "drop": [0]}));
        assert!(cube_reduce_com_mascara(Satelite::Modis, "NDVI", [0.0; 4], d(2025, 6, 1), d(2025, 8, 31), "x").is_none());
    }

    #[test]
    fn o_clique_cabe_em_quatro_leituras() {
        assert!(por_data_cabe_no_clique(1));
        assert!(!por_data_cabe_no_clique(2));
        let novo = r#"{"asset"?, "assets"?: [2–16 bands], "mask"?: {}, "stat": "first"|"firstDate", "order"?: "clear"}"#;
        assert!(da_a_data_pelo_cube_reduce(novo));
        assert!(!da_a_data_pelo_cube_reduce(&novo.replace("\"firstDate\"", "")));
        // Um município pequeno cabe nas três bandas juntas; sem o "assets", nunca.
        let pequeno = [-46.95, -17.30, -46.80, -17.15];
        assert!(bandas_cabem_juntas(Satelite::Sentinel2, pequeno, novo));
        assert!(!bandas_cabem_juntas(Satelite::Sentinel2, pequeno, &novo.replace("\"assets\"", "")));
        // Nenhuma área que cabe passa dos 32 milhões de valores, nem com 50% a mais no sistema do cubo.
        for lado in 1..400 {
            let l = f64::from(lado) * 0.01;
            let c = [-47.0, -17.0 - l, -47.0 + l, -17.0];
            if bandas_cabem_juntas(Satelite::Sentinel2, c, novo) {
                let pedida = celula_de_leitura(Satelite::Sentinel2, c);
                let lida =
                    (0..9).map(|k| 10.0 * f64::from(1 << k)).min_by(|a, b| (a / pedida).ln().abs().total_cmp(&(b / pedida).ln().abs()));
                assert!(metros_quadrados(c) / lida.unwrap().powi(2) * 1.5 * 3.0 <= 32.0e6, "{l}");
            }
        }
        // 1.140 km² a 10 m: 11,4 milhões de células, que as três bandas juntas não comportam.
        assert!(!bandas_cabem_juntas(Satelite::Sentinel2, [-47.0, -17.315, -46.69, -17.0], novo));
        let p = cube_reduce_das_bandas(
            Satelite::Sentinel2,
            Composicao::Natural,
            [-43.0, -20.8, -42.7, -20.6],
            d(2025, 6, 1),
            d(2025, 8, 31),
            "firstDate",
            "x",
        )
        .unwrap();
        assert!(p.get("asset").is_none());
        assert_eq!(p["assets"], json!(["B04", "B03", "B02"]));
        assert_eq!((p["stat"].as_str(), p["order"].as_str(), p["mask"]["asset"].as_str()), (Some("firstDate"), Some("clear"), Some("SCL")));
    }

    #[test]
    fn cenas_data_de_origem() {
        assert!(tem_data_de_origem(r#"..."first" (the value...)|"firstDate" (the date of the value first takes...)|"mode"..."#));
        assert!(!tem_data_de_origem(r#"..."first" (the value at the cell's first date with one, in "order": the best pixel)|"mode"..."#));
        let p =
            cube_reduce_da_data_das_cenas(Satelite::Sentinel2, "B04", [-42.92, -20.8, -42.83, -20.72], d(2025, 6, 1), d(2025, 8, 31), "x")
                .unwrap();
        assert_eq!((p["stat"].as_str(), p["order"].as_str(), p["mask"]["asset"].as_str()), (Some("firstDate"), Some("clear"), Some("SCL")));
        let n = camada_da_data_das_cenas(Satelite::Sentinel2, d(2025, 6, 1), d(2025, 8, 31));
        assert_eq!(n, "BrasilData: Data de origem da imagem sem nuvens das cenas de 01/06/2025 a 31/08/2025 (Sentinel-2, cubo do INPE)");
        assert!(eh_das_cenas(&n) && eh_sem_nuvens(&n));
        // O valor é o do firstDate: os dias desde 01/01/1970 (14/07/2025 é o dia 20283).
        let q = qml_da_data_em_dias(&[d(2025, 7, 14), d(2025, 8, 2)]);
        assert!(q.contains(r##"value="20283" color="#1f77b4" alpha="255" label="14/07/2025""##), "{q}");
        assert!(q.contains(r#"label="02/08/2025""#));
    }

    #[test]
    fn cenas_colecoes_mascaras_e_contas() {
        assert_eq!(colecao_das_cenas(Satelite::Sentinel2), Some("S2_L2A-1"));
        assert_eq!(colecao_das_cenas(Satelite::Landsat), Some("landsat-2"));
        assert_eq!(colecao_das_cenas(Satelite::Cbers4), None);
        assert_eq!(mascara_das_cenas(Satelite::Sentinel2).unwrap()["asset"], "SCL");
        assert_eq!(mascara_das_cenas(Satelite::Landsat).unwrap()["bits"]["unset"], json!([0, 1, 2, 3, 4]));
        // O Sentinel-2 depois de 25/01/2022 desconta 0,1; antes, nada; cruzando o dia, recusado.
        assert_eq!(conta_das_cenas(Satelite::Sentinel2, d(2025, 6, 1), d(2025, 8, 31)), Ok(Some("b1 - 0.1")));
        assert_eq!(conta_das_cenas(Satelite::Sentinel2, d(2021, 6, 1), d(2021, 8, 31)), Ok(None));
        assert!(conta_das_cenas(Satelite::Sentinel2, d(2021, 12, 1), d(2022, 2, 28)).is_err());
        assert_eq!(conta_das_cenas(Satelite::Landsat, d(1990, 6, 1), d(1990, 8, 31)), Ok(Some("b1 * 0.0000275 - 0.2")));
    }

    #[test]
    fn cenas_periodo_pedido_e_nomes() {
        assert!(conferir_periodo_das_cenas(Satelite::Sentinel2, d(2025, 6, 1), d(2025, 9, 30)).is_ok());
        assert!(conferir_periodo_das_cenas(Satelite::Sentinel2, d(2025, 1, 1), d(2025, 12, 31)).unwrap_err().contains("4 meses"));
        assert!(conferir_periodo_das_cenas(Satelite::Sentinel2, d(2017, 6, 1), d(2017, 8, 31)).unwrap_err().contains("2018"));
        assert!(conferir_periodo_das_cenas(Satelite::Landsat, d(1986, 6, 1), d(1986, 8, 31)).is_ok());
        let n = camada_das_cenas(Satelite::Landsat, Composicao::FalsaCor, d(1986, 6, 1), d(1986, 8, 31));
        assert_eq!(n, "BrasilData: Imagem sem nuvens das cenas em falsa-cor de 01/06/1986 a 31/08/1986 (Landsat, cubo do INPE)");
        assert!(eh_das_cenas(&n) && eh_sem_nuvens(&n));
        assert_eq!(crate::bdc::satelite_da_camada(&n), Some(Satelite::Landsat));
        assert!(!eh_das_cenas(&camada(Satelite::Landsat, Composicao::FalsaCor, d(1986, 6, 1), d(1986, 8, 31))));
        let p =
            cube_reduce_das_cenas(Satelite::Sentinel2, "B04", [-42.92, -20.8, -42.83, -20.72], d(2025, 6, 1), d(2025, 8, 31), "x").unwrap();
        assert_eq!((p["collection"].as_str(), p["stat"].as_str(), p["cellSize"].as_f64()), (Some("S2_L2A-1"), Some("first"), Some(10.0)));
        assert!(citacao_das_cenas(Satelite::Landsat).contains("landsat-2"));
    }
}
