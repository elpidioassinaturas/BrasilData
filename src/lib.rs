//! BrasilData, etapa 2 do `../PLANO.md`: o MVP vetorial.
//!
//! A área do usuário fica no mapa, numa camada de nome fixo ([`AREA`]), porque um plugin não
//! guarda nada entre chamadas. Cada tema vetorial do catálogo ([`TEMAS`], gerado do
//! `fontes.csv` por `scripts/gerar.py`) chega por `service.add` com o retângulo da área
//! (`bbox`): o RustGIS lê o WFS, pagina, e põe a longitude primeiro (opengeos/RustGIS#1053,
//! corrigido no #1071). Depois, `gp.run clip` recorta pelo polígono da área.
//!
//! A elevação (Copernicus GLO-30, módulo [`copdem`]) vem das janelas da área nos tiles de 1° que
//! ela toca, juntadas, postas na grade do projeto (`raster.project`, módulo [`grade`]: por padrão,
//! o UTM SIRGAS 2000 do fuso da área, com células de 30 m) e recortadas pela área.

pub mod agro;
pub mod amostragem;
pub mod ana;
pub mod anadem;
pub mod aptidao;
pub mod aqueduct;
pub mod bam;
pub mod bdc;
pub mod bdgex;
pub mod bdia;
pub mod car;
mod catalogo;
pub mod cemaden;
pub mod censo;
pub mod chelsa;
pub mod chm;
pub mod chm_amazonia;
pub mod clms;
pub mod cog_global;
pub mod consulta;
pub mod contagem;
pub mod copdem;
pub mod ctrees;
pub mod datacommons;
pub mod datas;
pub mod dialogos;
pub mod dist;
pub mod emit;
pub mod emit_l2b;
pub mod enderecos;
pub mod energia;
pub mod era5;
pub mod estilo;
pub mod extensoes;
pub mod fbds;
pub mod fichas;
pub mod focos_csv;
pub mod forty;
mod forty_grade;
pub mod gaez;
pub mod glw;
pub mod glwd;
pub mod grade;
pub mod imerg;
pub mod inde;
pub mod indicadores;
pub mod inmet;
pub mod irrigacao;
pub mod jaxa;
pub mod lugares;
pub mod pocos;
pub mod retangulo;
// O que fala com o RustGIS só compila no wasm: fora dele (nos testes), as importações do
// RustGIS ficariam sem resolver no linker do Windows.
pub mod blocos;
#[cfg(target_arch = "wasm32")]
mod comandos;
pub mod drenagem;
pub mod esri_lulc;
pub mod gba;
pub mod gdo;
pub mod gedi;
pub mod gedtm;
pub mod gem15;
pub mod gfs;
pub mod gfw;
pub mod ghsl;
pub mod glofas;
pub mod gpw;
pub mod grace;
pub mod gsw;
pub mod guia;
pub mod hidroestimador;
pub mod hybras;
pub mod icesat2;
pub mod layout;
pub mod localidades;
pub mod luzes;
pub mod malhas;
pub mod mapbiomas;
pub mod mbsolo;
pub mod metano;
pub mod modis;
pub mod municipios;
pub mod ndvi_cdse;
pub mod nisar;
pub mod olm;
pub mod pardig;
pub mod parquet_remoto;
pub mod power;
pub mod radar;
pub mod radar_pc;
pub mod recorte;
pub mod recorte_parquet;
pub mod risco_fogo;
pub mod rodovias;
pub mod saude;
pub mod sem_nuvens;
pub mod setores_tema;
pub mod sgb;
pub mod soildata;
pub mod soilgrids;
pub mod sol;
pub mod tempo;
pub mod transportes;
pub mod troca;
pub mod vazoes;
pub mod vento;
pub mod versao;
pub mod vista;
pub mod wapor;
pub mod worldcover;
pub mod zee;
pub mod zoom;

pub use catalogo::{AGRUPADOS, FICHAS, RESERVAS, SOBRE, SOBRE_AVISO, TEMAS};

/// Uma parte do texto [`SOBRE`]: `tudo`, `autoria` (a versão, o autor, a licença e o repositório),
/// `fontes` ou `contribuir`. As partes são os parágrafos que o `scripts/gerar.py` escreve.
/// As partes do Sobre, nas abas da janela do comando e do fim do painel: o valor e o rótulo (os
/// mesmos do `scripts/gerar.py`, PARTES_SOBRE).
pub const PARTES_SOBRE: [(&str, &str); 3] = [("autoria", "Autoria"), ("fontes", "Fontes dos dados"), ("contribuir", "Como contribuir")];

pub fn parte_do_sobre(parte: &str) -> Option<String> {
    let p: Vec<&str> = SOBRE.split("\n\n").collect();
    match parte {
        "tudo" => Some(SOBRE.to_string()),
        "autoria" => Some(format!("{}\n\n{}", p.first()?, p.get(1)?)),
        "fontes" => p.get(2).map(|t| t.to_string()),
        "contribuir" => p.get(3).map(|t| t.to_string()),
        _ => None,
    }
}

/// O nome da camada da área.
pub const AREA: &str = "BrasilData: área";

/// O começo do nome de toda camada do BrasilData.
pub const PREFIXO: &str = "BrasilData: ";

/// Um tema vetorial: um tipo de feição de um WFS.
pub struct Tema {
    pub id: &'static str,
    /// O grupo da aba.
    pub grupo: &'static str,
    /// O nome da camada no mapa, depois de [`PREFIXO`].
    pub nome: &'static str,
    /// O endereço do serviço.
    pub servico: &'static str,
    /// `wfs` ou `arcgis`, o `type` do `service.add`.
    pub tipo: &'static str,
    /// O tipo de feição do WFS, ou o número da camada do ArcGIS.
    pub camada: &'static str,
    /// `poligono`, `linha` ou `ponto`.
    pub geometria: &'static str,
    /// Se é recortado pela área. Os limites (municípios, estados) vêm inteiros: recortados, os
    /// vizinhos virariam retalhos.
    pub recorta: bool,
    /// A citação.
    pub fonte: &'static str,
    pub licenca: &'static str,
    /// O filtro, junto com o retângulo: o CQL de um WFS, o `where` de um ArcGIS.
    pub filtro: &'static str,
    /// Os atributos que vêm, separados por vírgula (vazio: todos).
    pub campos: &'static str,
    /// O atributo da geometria de um WFS, para o filtro e os campos.
    pub geom: &'static str,
    /// Feições por pedido; 0 é um pedido só.
    pub pagina: u32,
    /// O atributo que ordena as páginas.
    pub ordem: &'static str,
    /// Quantas feições o servidor manda por pedido, quando o tema não pagina e uma área com mais viria
    /// incompleta; 0, sem esse limite.
    pub maximo: u32,
    /// O campo que um ArcGIS conta por estatística, quando ele recusa contar as feições de um
    /// retângulo (`returnCountOnly`), como as camadas de pontos do geoportal do SGB; vazio, a conta normal.
    pub contar: &'static str,
    /// Se o servidor aceita pedidos do app web (CORS).
    pub web: bool,
}

/// Uma fonte reserva de um tema (do `fontes_reserva.csv`): outro endereço do mesmo dado, para quando
/// o servidor do tema não atende. O `portal1.snirh.gov.br` da ANA, por exemplo, responde 204, sem
/// conteúdo, a todo pedido de uma página de outro site, e o `www.snirh.gov.br/arcgis` aceita o app web.
pub struct Reserva {
    /// O tema na reserva, com o `id` do original. O nome só muda quando ela é outra edição do dado: aí a
    /// camada, a citação e a licença são as dela.
    pub tema: Tema,
    /// Os campos que têm outro nome na reserva: o dela e o do tema.
    pub renomear: &'static [(&'static str, &'static str)],
    /// O que muda para quem usa.
    pub aviso: &'static str,
}

/// As fontes reserva do tema `id`, na ordem em que são tentadas.
pub fn reservas(id: &str) -> impl Iterator<Item = &'static Reserva> {
    RESERVAS.iter().filter(move |r| r.tema.id == id)
}

/// Se o erro de um pedido é o navegador que o recusou: o servidor não manda o CORS.
pub fn navegador_recusou(erro: &str) -> bool {
    erro.contains("couldn't reach") || erro.contains("Failed to fetch")
}

/// Se o erro é do app web, onde só serve uma fonte que aceite pedidos do navegador.
pub fn erro_do_app_web(erro: &str) -> bool {
    navegador_recusou(erro) || erro.contains("in the web app")
}

/// Se o `erro` da fonte do tema `t` é o do navegador num servidor que nunca aceita pedidos dele. O
/// navegador diz o mesmo de um servidor que aceita e está fora do ar: é o catálogo que os separa.
pub fn recusa_o_app_web(t: &Tema, erro: &str) -> bool {
    !t.web && erro_do_app_web(erro)
}

/// Se o erro é o de um servidor que não atende (fora do ar, fora de alcance, com o endereço mudado ou
/// respondendo com um erro dele), que outra fonte pode resolver. Um pedido errado, uma área grande
/// demais e uma falha do próprio RustGIS não são: outra fonte daria no mesmo, ou esconderia o erro.
pub fn servidor_nao_atende(erro: &str) -> bool {
    let recusou = ["the service answered with an error", "o serviço recusou a contagem"];
    if recusou.iter().any(|s| erro.contains(s)) {
        // Um ArcGIS diz assim o pedido errado ("Invalid query parameters"), mas "Invalid URL" é um serviço
        // que não está mais naquele endereço.
        return !erro.contains("Invalid") || erro.contains("Invalid URL");
    }
    let outros = [
        "network-unreachable",
        "network-timeout",
        "HandshakeFailure",
        "handshake failure",
        "no layer '",
        "no download in",
        // Uma página de manutenção, ou nada, no lugar da descrição do serviço.
        "the service's XML",
        "the service's JSON",
        "capabilities document",
    ];
    sem_conexao(erro)
        || falha_passageira(erro)
        || limite_de_conexoes(erro)
        || erro_do_app_web(erro)
        || outros.iter().any(|s| erro.contains(s))
        || [401, 403, 404, 410, 429, 500, 520, 521, 522, 523, 524]
            .iter()
            .any(|n| erro.contains(&format!("http status: {n}")) || erro.contains(&format!("HTTP {n}")))
}

/// Se o erro é o de um servidor que limita os pedidos ou as conexões ao mesmo tempo: a recusa
/// declarada (429, 509) ou a conexão que ele corta no meio.
pub fn limite_de_conexoes(erro: &str) -> bool {
    let erro = erro.to_lowercase();
    let sinais = [
        "status: 429",
        "http 429",
        "status: 509",
        "http 509",
        "too many requests",
        "too many connections",
        "connection reset",
        "connection aborted",
        "forcibly closed",
        // A conexão fechada antes do fim da resposta, no RustGIS e no TLS.
        "peer disconnected",
        "the connection dropped",
        "close_notify",
        // O mesmo corte, no Windows (em qualquer língua) e no Linux.
        "os error 10053",
        "os error 10054",
        "os error 104)",
    ];
    sinais.iter().any(|s| erro.contains(s))
}

/// Os motivos da troca de fonte ([`motivo_da_troca`]).
pub const LIMITOU: &str = "limitou os pedidos ou cortou a conexão";
pub const NAO_ATENDEU: &str = "não atendeu";

/// O que houve com o servidor que deu o `erro`, para o aviso da troca de fonte.
pub fn motivo_da_troca(erro: &str) -> &'static str {
    if limite_de_conexoes(erro) { LIMITOU } else { NAO_ATENDEU }
}

/// Dos nomes `ha`, os das camadas `alvo` e dos pedaços delas ("(sem recorte)", "(parte 1 de 5)").
pub fn das_camadas(ha: &[String], alvo: &[String]) -> Vec<String> {
    let e_de = |n: &str, a: &str| n.strip_prefix(a).is_some_and(|r| r.is_empty() || r == " (sem recorte)" || r.starts_with(" (parte "));
    ha.iter().filter(|n| alvo.iter().any(|a| e_de(n, a))).cloned().collect()
}

/// O servidor de um endereço (`https://x.org/a` é `x.org`).
pub fn servidor(endereco: &str) -> &str {
    endereco.split("://").nth(1).unwrap_or(endereco).split('/').next().unwrap_or(endereco)
}

impl Tema {
    /// O nome da camada no mapa.
    pub fn camada_no_mapa(&self) -> String {
        format!("{PREFIXO}{}", self.nome)
    }

    /// Se o plugin monta o pedido ele mesmo, em vez do `service.add`, que não leva filtro nem
    /// campos e não sabe a camada de cada UF.
    pub fn pedido_proprio(&self) -> bool {
        !self.filtro.is_empty() || !self.campos.is_empty() || self.pagina > 0 || self.camada.contains("{uf}")
    }

    /// As camadas a pedir: a do catálogo, ou uma por UF de `ufs` quando ela leva `{uf}`.
    pub fn camadas(&self, ufs: &[String]) -> Vec<String> {
        if !self.camada.contains("{uf}") {
            return vec![self.camada.to_string()];
        }
        ufs.iter().map(|uf| self.camada.replace("{uf}", &uf.to_lowercase())).collect()
    }
}

/// A ficha de uma camada que um comando traz (do `fichas.csv`): o que ela é, o período, a
/// resolução, as unidades, a legenda, os cuidados e se funciona no app web. O `texto` é a ficha
/// inteira, que vai para o painel; a `pagina`, a da ficha com o mapa exemplo no GitHub.
#[derive(Debug)]
pub struct Ficha {
    /// O id do comando que traz a camada.
    pub id: &'static str,
    pub o_que_e: &'static str,
    pub periodo: &'static str,
    pub resolucao: &'static str,
    pub unidades: &'static str,
    pub legenda: &'static str,
    pub cuidados: &'static str,
    /// Se funciona no app web, e por quê quando não.
    pub web: &'static str,
    pub pagina: &'static str,
    pub texto: &'static str,
}

/// A ficha do comando `id`.
pub fn ficha(id: &str) -> Option<&'static Ficha> {
    FICHAS.iter().find(|f| f.id == id)
}

/// Um comando que traz um de dois temas: o id, o parâmetro da escolha, e o valor e o tema do catálogo
/// de cada uma (a primeira é a padrão).
pub type Par = (&'static str, &'static str, [(&'static str, &'static str); 2]);

/// Os pares de temas que viraram um comando só.
pub const PARES: [Par; 4] = [
    ("deter", "bioma", [("amazonia", "deter-amazonia"), ("cerrado", "deter-cerrado")]),
    ("anp-dutos", "tipo", [("gasodutos", "anp-gasodutos"), ("oleodutos", "anp-oleodutos")]),
    ("mg-ucs", "gestao", [("estaduais", "mg-ucs-estaduais"), ("municipais", "mg-ucs-municipais")]),
    ("sgb-suscet-bacias", "processo", [("enxurrada", "sgb-suscet-enxurrada"), ("corrida", "sgb-suscet-corrida")]),
];

/// O tema da escolha do `comando` de [`PARES`]; `valor` dá o que veio num parâmetro.
pub fn tema_do_par<'a>(comando: &str, valor: impl Fn(&str) -> Option<&'a str>) -> Result<&'static str, String> {
    let (_, parametro, opcoes) = PARES.iter().find(|p| p.0 == comando).ok_or_else(|| format!("{comando} não traz dois temas"))?;
    let t = valor(parametro).map(str::trim).unwrap_or_default().to_lowercase();
    if t.is_empty() {
        return Ok(opcoes[0].1);
    }
    opcoes
        .iter()
        .find(|(v, _)| *v == t)
        .map(|(_, tema)| *tema)
        .ok_or_else(|| format!("{parametro} '{t}': use {} ou {}", opcoes[0].0, opcoes[1].0))
}

/// O comando que traz o tema `id`: o dele, ou o que o agrupa com outros ([`AGRUPADOS`]: o
/// PRODES de cada bioma vem do comando `prodes`).
pub fn comando_do_tema(id: &str) -> &str {
    AGRUPADOS.iter().find(|(t, _)| *t == id).map_or(id, |(_, c)| c)
}

/// Um nome que a camada de um tema já teve: um projeto salvo guarda o do dia em que ela foi
/// baixada, com os dados e a citação de então.
pub struct NomeAntigo {
    /// O tema (o id).
    pub id: &'static str,
    /// O nome da camada no mapa.
    pub camada: &'static str,
    /// A citação do dado que ela traz.
    pub fonte: &'static str,
}

/// Os nomes antigos das camadas dos temas.
const NOMES_ANTIGOS: &[NomeAntigo] = &[
    NomeAntigo {
        id: "mapbiomas-mineracao",
        camada: "BrasilData: Área minerada por ano (MapBiomas, 1985–2024)",
        fonte: "MapBiomas, Monitor da Mineração, área minerada, 1985 a 2024 (campos: ano, substância, se está num processo do SIGMINE, se está em área restrita e área)",
    },
    // Até a 0.1.105, a cópia da Infra S.A., com as zonas de amortecimento.
    NomeAntigo {
        id: "ucs",
        camada: "BrasilData: Unidades de conservação (CNUC)",
        fonte: "MMA, Cadastro Nacional de Unidades de Conservação (CNUC), na cópia mais antiga publicada pela Infra S.A. (geo.infrasa.gov.br)",
    },
    NomeAntigo {
        id: "ucs-federais",
        camada: "BrasilData: Unidades de conservação federais (CNUC)",
        fonte: "MMA, Cadastro Nacional de Unidades de Conservação (CNUC), as de esfera federal, na cópia mais antiga publicada pela Infra S.A. (geo.infrasa.gov.br)",
    },
];

/// A citação da camada `nome` do tema `t`: a do dia em que foi baixada, se o nome é antigo.
pub fn fonte_da_camada(t: &Tema, nome: &str) -> &'static str {
    nome_antigo(nome).map_or(t.fonte, |a| a.fonte)
}

/// O nome antigo que a camada `nome` do mapa leva, se é um deles.
pub fn nome_antigo(nome: &str) -> Option<&'static NomeAntigo> {
    NOMES_ANTIGOS.iter().find(|a| a.camada == nome)
}

/// O tema de uma camada do mapa, pelo nome (o de hoje ou um dos [`NOMES_ANTIGOS`]).
pub fn tema_da_camada(nome: &str) -> Option<&'static Tema> {
    // As camadas de um tema em níveis (a drenagem do país inteiro) levam o nome dele e o do nível.
    TEMAS
        .iter()
        .find(|t| {
            let c = t.camada_no_mapa();
            nome == c
                || nome.strip_prefix(c.as_str()).is_some_and(|r| r.starts_with(": "))
                || nome_antigo(nome).is_some_and(|a| a.id == t.id)
        })
        // Uma reserva que é outra edição do dado tem nome, citação e licença próprios.
        .or_else(|| RESERVAS.iter().map(|r| &r.tema).find(|t| nome == t.camada_no_mapa()))
}

/// O erro de um pedido a `servico` que não teve resposta (`timeout`, ou a conexão recusada), dito
/// em português com o nome do servidor: o texto do RustGIS (`…[query omitted]: timeout: global`)
/// não diz o que houve. Um servidor pode ficar fora do alcance de uma rede e responder a outras
/// (o do SGB, em 29/11/2026, por trás de uma VPN). Os outros erros passam como vieram.
pub fn sem_resposta(servico: &str, erro: &str) -> String {
    if !sem_conexao(erro) {
        return erro.to_string();
    }
    format!(
        "o servidor {} não respondeu. Ele pode estar fora do ar, ou fora do alcance da sua rede (com VPN, ponha o servidor nas exceções dela); senão, tente de novo mais tarde ({erro})",
        servidor(servico)
    )
}

/// A porta de entrada do Source Cooperative.
pub const SOURCE_COOP: &str = "https://data.source.coop/";

/// O bucket por trás dela, com os mesmos arquivos (mesmo tamanho e mesmo ETag, conferidos em
/// 30/12/2026), aberto e com CORS. Só ajuda quando a porta de entrada falha, e não o bucket.
pub const SOURCE_COOP_S3: &str = "https://s3.us-west-2.amazonaws.com/us-west-2.opendata.source.coop/";

/// Os arquivos do Overture Maps na AWS, o endereço de sempre.
pub const OVERTURE_AWS: &str = "https://overturemaps-us-west-2.s3.us-west-2.amazonaws.com/release/";

/// Os mesmos arquivos na Azure, publicados pelo próprio Overture (nos 24 que cobrem o Brasil, o mesmo
/// tamanho e os mesmos trechos do começo, do meio e do fim, conferidos em 31/12/2026). Sem CORS: não
/// serve ao app web. Nem ao RustGIS até o 0.14.0 ([`RUSTGIS_DA_AZURE`]).
pub const OVERTURE_AZURE: &str = "https://overturemapswestus2.blob.core.windows.net/release/";

/// A última versão do RustGIS que não lê os arquivos grandes na Azure: pede o fim do arquivo, a Azure
/// responde com ele inteiro, e o comando espera uns três minutos para falhar (corrigido em
/// opengeos/RustGIS#6563, que saiu depois dela).
const RUSTGIS_DA_AZURE: (u64, u64, u64) = (0, 14, 0);

/// Se vale ir a `outro`, o outro endereço de um arquivo, depois do `erro` do primeiro: a Azure, só fora
/// do app web e num `rustgis` (a versão dele) que a leia. Os demais servem a todos.
pub fn vale_a_troca(outro: &str, erro: &str, rustgis: &str) -> bool {
    // O app web diz o status assim; o desktop, "http status: 503".
    let do_web = erro_do_app_web(erro) || erro.contains(": HTTP ");
    !outro.starts_with(OVERTURE_AZURE) || (!do_web && versao::numeros(rustgis).is_some_and(|v| v > RUSTGIS_DA_AZURE))
}

/// Se uma camada da `fonte` é a do arquivo de `url`, que pode ter vindo do outro endereço dele.
pub fn mesmo_arquivo(fonte: &str, url: &str) -> bool {
    fonte == url || outro_endereco(url).is_some_and(|o| o == fonte)
}

/// O outro endereço do mesmo arquivo, para quando o servidor de `url` não atende.
pub fn outro_endereco(url: &str) -> Option<String> {
    url.strip_prefix(SOURCE_COOP)
        .map(|arquivo| format!("{SOURCE_COOP_S3}{arquivo}"))
        .or_else(|| url.strip_prefix(OVERTURE_AWS).map(|arquivo| format!("{OVERTURE_AZURE}{arquivo}")))
        .or_else(|| worldcover::endereco_na_esa(url))
        .or_else(|| glw::endereco_na_cgiar(url))
}

/// Se o erro é o de um pedido que não teve resposta nenhuma.
pub fn sem_conexao(erro: &str) -> bool {
    let sem = ["timeout", "timed out", "connection refused", "connect error", "error sending request", "dns error", "não é conhecido"];
    let erro = erro.to_lowercase();
    sem.iter().any(|x| erro.contains(x))
}

/// Se um erro do RustGIS é o de um servidor que falhou de passagem (um 502 ou 503 do gateway,
/// como o do TerraBrasilis), que vale tentar de novo.
pub fn falha_passageira(erro: &str) -> bool {
    [
        "http status: 502",
        "http status: 503",
        "http status: 504",
        // `host.fetch` (o caminho do app web) diz o status assim.
        "HTTP 502",
        "HTTP 503",
        "HTTP 504",
        "timed out",
    ]
    .iter()
    .any(|s| erro.contains(s))
}

/// Um erro do RustGIS com o porquê, quando é o de um servidor que o app desktop não alcança: o
/// do CAR (`geoserver.car.gov.br`) só aceita TLS 1.2 com troca de chaves RSA (AES-GCM sem ECDHE),
/// que o rustls do RustGIS não tem; o navegador ainda aceita.
pub fn explicar(erro: String) -> String {
    if erro.contains("HandshakeFailure") || erro.contains("handshake failure") {
        format!(
            "{erro}. O servidor só aceita cifras TLS antigas (troca de chaves RSA), que o RustGIS desktop não aceita; no app web, que usa as do navegador, a camada vem"
        )
    } else {
        erro
    }
}

/// As capacidades de um WFS com os endereços do próprio servidor em `https`, quando ele é pedido
/// em `https`. O GeoServer da ANP anuncia `http://geomaps.anp.gov.br/geoserver/wfs`, que
/// responde 522, e o RustGIS pede as feições ao endereço anunciado.
pub fn com_https(capacidades: &str, servico: &str) -> String {
    let Some(resto) = servico.strip_prefix("https://") else {
        return capacidades.to_string();
    };
    let host = resto.split('/').next().unwrap_or(resto);
    capacidades.replace(&format!("http://{host}"), &format!("https://{host}"))
}

/// `s` pronto para ir num endereço: tudo menos as letras, os dígitos e `-_.~` em `%XX` (UTF-8).
pub fn escapar(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// O começo do pedido das feições de `camada` (de `t`) que cruzam `c`, com o filtro: sem o
/// formato, os campos e as páginas. Um WFS recebe o retângulo na forma curta `EPSG:4674`
/// (longitude primeiro no GeoServer); com filtro, ele vai dentro do CQL, porque o GeoServer não
/// aceita `bbox` e `CQL_FILTER` juntos. Um ArcGIS recebe o retângulo como envelope em 4326.
fn consulta(t: &Tema, camada: &str, c: [f64; 4]) -> String {
    let caixa = format!("{:.6},{:.6},{:.6},{:.6}", c[0], c[1], c[2], c[3]);
    if t.tipo == "arcgis" {
        let onde = if t.filtro.is_empty() { "1=1" } else { t.filtro };
        format!(
            "{}/{camada}/query?where={}&geometry={caixa}&geometryType=esriGeometryEnvelope&inSR=4326&spatialRel=esriSpatialRelIntersects",
            t.servico,
            escapar(onde)
        )
    } else {
        let mut u = format!("{}?service=WFS&version=2.0.0&request=GetFeature&typeNames={camada}", t.servico);
        if t.filtro.is_empty() {
            u.push_str(&format!("&bbox={caixa},EPSG:4674"));
        } else {
            let cql = format!("BBOX({},{caixa},'EPSG:4674') AND ({})", t.geom, t.filtro);
            u.push_str(&format!("&CQL_FILTER={}", escapar(&cql)));
        }
        u
    }
}

/// O pedido das feições de `camada` (de `t`) que cruzam `c`, em GeoJSON, longitude primeiro, só
/// com os campos do catálogo: a página `(início, tamanho)`, ou tudo de uma vez.
pub fn pedido(t: &Tema, camada: &str, c: [f64; 4], pagina: Option<(u64, u64)>) -> String {
    let mut u = consulta(t, camada, c);
    if t.tipo == "arcgis" {
        let campos = if t.campos.is_empty() { "*" } else { t.campos };
        u.push_str(&format!("&outFields={}&outSR=4326", escapar(campos)));
        if let Some((inicio, n)) = pagina {
            u.push_str(&format!("&resultOffset={inicio}&resultRecordCount={n}&orderByFields={}", escapar(t.ordem)));
        }
        u.push_str("&f=geojson");
    } else {
        u.push_str("&outputFormat=application/json&srsName=EPSG:4674");
        if !t.campos.is_empty() {
            u.push_str(&format!("&propertyName={}", escapar(&format!("{},{}", t.campos, t.geom))));
        }
        match pagina {
            Some((inicio, n)) => {
                u.push_str(&format!("&count={n}&startIndex={inicio}"));
                // Sem ordem, o GeoServer pagina pela chave primária.
                if !t.ordem.is_empty() {
                    u.push_str(&format!("&sortBy={}", escapar(t.ordem)));
                }
            }
            None => u.push_str("&count=50000"),
        }
    }
    u
}

/// O pedido das feições de `t` que cruzam `c`, tudo de uma vez: o caminho do app web, onde o
/// `service.add` de um comando não baixa feições (o `layer.addUrl` baixa).
pub fn pedido_de_feicoes(t: &Tema, c: [f64; 4]) -> String {
    pedido(t, t.camada, c, None)
}

/// O pedido que conta as feições de `camada` (de `t`) que cruzam `c`, com o filtro.
pub fn pedido_de_contagem(t: &Tema, camada: &str, c: [f64; 4]) -> String {
    let u = consulta(t, camada, c);
    if !t.contar.is_empty() {
        let conta = format!(r#"[{{"statisticType":"count","onStatisticField":"{}","outStatisticFieldName":"n"}}]"#, t.contar);
        format!("{u}&outStatistics={}&f=json", escapar(&conta))
    } else if t.tipo == "arcgis" {
        format!("{u}&returnCountOnly=true&f=json")
    } else {
        format!("{u}&resultType=hits")
    }
}

/// A contagem de uma resposta a [`pedido_de_contagem`]: o `count` de um ArcGIS (que diz o erro
/// no corpo, com HTTP 200), a estatística `n` dele (ou `N`, conforme o banco), ou o `numberMatched` do XML de um WFS.
pub fn contagem(json: Option<&serde_json::Value>, texto: Option<&str>) -> Result<u64, String> {
    if let Some(j) = json {
        if let Some(n) = j["count"].as_u64() {
            return Ok(n);
        }
        let atributos = &j["features"][0]["attributes"];
        if let Some(n) = atributos["n"].as_u64().or_else(|| atributos["N"].as_u64()) {
            return Ok(n);
        }
        if let Some(e) = j.get("error") {
            return Err(format!("o serviço recusou a contagem: {}", e["message"].as_str().unwrap_or("erro sem mensagem")));
        }
    }
    let texto = texto.unwrap_or_default();
    if let Some(resto) = texto.split("numberMatched=\"").nth(1)
        && let Ok(n) = resto.split('"').next().unwrap_or("").parse::<u64>()
    {
        return Ok(n);
    }
    let erro = texto.split("ExceptionText>").nth(1).and_then(|e| e.split('<').next()).unwrap_or("a resposta não traz a contagem");
    Err(format!("o serviço recusou a contagem: {}", erro.trim()))
}

/// As páginas de `n` feições em pedidos de `tamanho`: `(início, tamanho)` de cada uma, ou um
/// pedido só (`None`) quando o tema não pagina.
pub fn paginas(n: u64, tamanho: u32) -> Vec<Option<(u64, u64)>> {
    if n == 0 {
        return Vec::new();
    }
    if tamanho == 0 {
        return vec![None];
    }
    let t = u64::from(tamanho);
    (0..n.div_ceil(t)).map(|i| Some((i * t, t))).collect()
}

/// O pedido que diz se ainda há feições de `camada` (de `t`, um ArcGIS que pagina) a partir de
/// `inicio`: uma feição só, sem o contorno. A contagem não basta para saber a última página: em
/// camadas como a das ottobacias da ANA, o `resultOffset` conta também as feições perto do
/// retângulo que o servidor descarta depois, e as páginas vêm com menos do que o pedido.
pub fn pedido_de_sobra(t: &Tema, camada: &str, c: [f64; 4], inicio: u64) -> String {
    let ordem = escapar(t.ordem);
    format!(
        "{}&outFields={ordem}&returnGeometry=false&resultOffset={inicio}&resultRecordCount=1&orderByFields={ordem}&f=json",
        consulta(t, camada, c)
    )
}

/// Se a resposta a [`pedido_de_sobra`] diz que há mais feições: a que veio, ou o
/// `exceededTransferLimit`, quando o servidor descartou a primeira e ainda há outras.
pub fn sobra(json: Option<&serde_json::Value>) -> Result<bool, String> {
    let j = json.ok_or("a resposta à consulta das páginas não é JSON")?;
    if let Some(e) = j.get("error") {
        return Err(format!("o serviço recusou a consulta das páginas: {}", e["message"].as_str().unwrap_or("erro sem mensagem")));
    }
    let feicoes = j["features"].as_array().ok_or("a resposta à consulta das páginas não traz feições")?;
    Ok(!feicoes.is_empty() || j["exceededTransferLimit"].as_bool() == Some(true))
}

/// O máximo de páginas além das previstas que [`inicios_a_mais`] procura: uma e mais 6 grupos de
/// 8, dentro dos 64 pedidos que o RustGIS aceita por chamada.
const MAX_PAGINAS_A_MAIS: usize = 49;

/// Os inícios das páginas de `tamanho` depois das `previstas`, enquanto `ha` (se há feições a
/// partir de cada início) disser que sim: pergunta por uma página e, se ela existe, por grupos de
/// 8, o limite de pedidos pendentes do RustGIS.
pub fn inicios_a_mais(previstas: u64, tamanho: u64, mut ha: impl FnMut(&[u64]) -> Result<Vec<bool>, String>) -> Result<Vec<u64>, String> {
    let mut mais = Vec::new();
    let mut grupo = 1;
    while mais.len() < MAX_PAGINAS_A_MAIS {
        let primeira = previstas + mais.len() as u64;
        let inicios: Vec<u64> = (primeira..primeira + grupo).map(|i| i * tamanho).collect();
        for (&inicio, ha) in inicios.iter().zip(ha(&inicios)?) {
            if !ha {
                return Ok(mais);
            }
            mais.push(inicio);
        }
        grupo = 8;
    }
    Err("o serviço tem páginas demais além da contagem: escolha uma área menor".into())
}

/// Quantos downloads os apps do RustGIS esperam de uma vez (`MAX_URL_REQUESTS`, 0.5.0): passando
/// disso, o `layer.addUrl` recusa o pedido.
pub const FILA_DO_APP: usize = 16;

/// Se o erro `e` de um `layer.addUrl` é a fila de downloads do app cheia, e não uma falha: o
/// pedido pode ser feito de novo quando os que esperam chegarem.
pub fn fila_cheia(e: &str) -> bool {
    e.contains("downloads are already waiting")
}

/// O código EPSG do UTM SIRGAS 2000 sul do fuso de `lon` (fusos 18 a 25, os do Brasil), ou o
/// Albers do IBGE (SIRGAS 2000, EPSG:10857) quando a área passa de um fuso. A Policônica
/// (EPSG:5880) seria a outra escolha do IBGE, mas o `raster.project` do RustGIS 0.5.0 não a tem
/// (ela chegou ao `main` depois).
pub fn sistema(c: [f64; 4]) -> u32 {
    let fuso = |lon: f64| (((lon + 180.0) / 6.0).floor() as i32 + 1).clamp(18, 25);
    if fuso(c[0]) == fuso(c[2]) { 31960 + fuso((c[0] + c[2]) / 2.0) as u32 } else { 10857 }
}

/// Se o erro de um tile do Copernicus diz que ele não existe (o mar, que o Copernicus não tem): o
/// 404, como o desktop ("http status: 404") e o app web ("HTTP 404") o dizem.
pub fn tile_inexistente(erro: &str) -> bool {
    erro.contains("http status: 404") || erro.contains("HTTP 404")
}

/// O erro da elevação quando há tiles que não vieram, por outro motivo que não o de não existirem.
///
/// Sem eles, a camada sairia com um buraco, como se ali fosse mar.
///
/// Args:
///     falhas: o rótulo ("S21 W043") e o erro de cada tile que não veio.
///     total: quantos tiles a área pede.
///
/// Returns:
///     A mensagem a mostrar.
pub fn tiles_que_nao_vieram(falhas: &[(String, String)], total: usize) -> String {
    tiles_que_nao_vieram_de(falhas, total, "do Copernicus", "Elevação")
}

/// O mesmo de [`tiles_que_nao_vieram`], com os tiles `do_dado` ("do HAND") e o `botao` que se clica.
pub fn tiles_que_nao_vieram_de(falhas: &[(String, String)], total: usize, do_dado: &str, botao: &str) -> String {
    // O RustGIS põe o endereço na frente, sem o token (".tif[query omitted]: io: …").
    let motivo = |e: &str| e.split_once(".tif").and_then(|(_, r)| r.split_once(": ")).map_or(e, |(_, m)| m).to_string();
    let quais: Vec<String> = falhas.iter().map(|(tile, e)| format!("{tile}: {}", motivo(e))).collect();
    format!(
        "tiles {do_dado} que não vieram: {} de {total} ({}). A camada sairia com um buraco: veja a conexão e clique em {botao} de novo",
        falhas.len(),
        quais.join("; ")
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn as_reservas_sao_de_temas_do_catalogo_e_em_outro_endereco() {
        for r in RESERVAS {
            let t = TEMAS.iter().find(|t| t.id == r.tema.id).unwrap_or_else(|| panic!("{} não é um tema", r.tema.id));
            assert!(r.tema.servico != t.servico || r.tema.camada != t.camada, "{}", t.id);
            // Os dois lados se recortam e se desenham do mesmo jeito.
            assert_eq!((r.tema.recorta, r.tema.geometria), (t.recorta, t.geometria));
            // A camada leva à citação da fonte de onde veio.
            let achado = tema_da_camada(&r.tema.camada_no_mapa()).unwrap();
            assert_eq!((achado.id, achado.fonte, achado.licenca), (t.id, r.tema.fonte, r.tema.licenca));
            // Com o mesmo nome, as páginas de uma fonte se juntariam às da outra.
            assert!(r.tema.nome != t.nome || r.tema.pagina == 0, "{}", t.id);
            // Sem paginar, a conta das feições é feita antes, para a camada não vir incompleta.
            assert!(r.tema.maximo == 0 || r.tema.pedido_proprio(), "{}", t.id);
        }
        let da_ana: Vec<&str> = ["ana-pivos", "ana-balanco", "ana-seca-2015", "ana-outorgas-pocos"].into();
        for id in da_ana {
            let r = reservas(id).next().unwrap_or_else(|| panic!("{id} sem reserva"));
            assert!(r.tema.web && servidor(r.tema.servico) == "www.snirh.gov.br");
        }
        assert_eq!(reservas("solos").count(), 0);
    }

    #[test]
    fn a_troca_de_fonte_tira_tambem_os_pedacos_da_outra() {
        let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let ha = v(&["Poços", "Poços (parte 1 de 5)", "Poços (sem recorte)", "Poços (cópia)", "Poços (cópia) (parte 1 de 4)", "Pivôs"]);
        assert_eq!(das_camadas(&ha, &v(&["Poços"])), v(&["Poços", "Poços (parte 1 de 5)", "Poços (sem recorte)"]));
        assert_eq!(das_camadas(&ha, &v(&["Poços (cópia)"])), v(&["Poços (cópia)", "Poços (cópia) (parte 1 de 4)"]));
        assert!(das_camadas(&ha, &[]).is_empty());
    }

    #[test]
    fn so_o_servidor_sem_cors_recusa_o_app_web() {
        let tema = |id: &str| TEMAS.iter().find(|t| t.id == id).unwrap();
        let erro = "the browser couldn't reach it";
        assert!(recusa_o_app_web(tema("ana-balanco"), erro));
        assert!(!recusa_o_app_web(tema("sgb-risco"), erro) && servidor_nao_atende(erro));
        assert!(!recusa_o_app_web(tema("ana-balanco"), "http status: 503"));
    }

    #[test]
    fn os_arquivos_do_source_cooperative_tem_outro_endereco() {
        let urls = [car::URL.to_string(), agro::Tipo::Silos.url(), mapbiomas::url_do_cog(2024), gba::url("w045_s20_w040_s25")];
        for u in urls {
            let outro = outro_endereco(&u).unwrap_or_else(|| panic!("{u} sem outro endereço"));
            assert_eq!(outro.strip_prefix(SOURCE_COOP_S3), u.strip_prefix(SOURCE_COOP));
        }
        for b in glofas::blocos([-43.0, -21.0, -42.5, -20.5], 100) {
            assert!(outro_endereco(&b.href).is_some(), "{}", b.href);
        }
        assert_eq!(outro_endereco(gba::LISTAGEM), None);
    }

    #[test]
    fn os_arquivos_do_overture_tem_outro_endereco_num_rustgis_que_o_leia() {
        let item = |href: &str| rodovias::arquivo_overture(&serde_json::json!({"assets": {"aws": {"href": href}}})).unwrap();
        let caminho = "2026-12-16.0/theme=places/type=place/part-00004.zstd.parquet";
        // O catálogo já deu os dois jeitos: `s3://` e `https://`.
        for href in [format!("s3://overturemaps-us-west-2/release/{caminho}"), format!("{OVERTURE_AWS}{caminho}")] {
            let outro = outro_endereco(&item(&href)).unwrap();
            assert_eq!(outro, format!("{OVERTURE_AZURE}{caminho}"));
            let erro = "https://x/a: http status: 503";
            assert!(vale_a_troca(&outro, erro, "0.14.1") && vale_a_troca(&outro, erro, "0.15.0"));
            // Uma versão que não diz o número fica sem a troca.
            for antiga in ["0.14.0", "0.9.0", "", "0.15.0-beta.1"] {
                assert!(!vale_a_troca(&outro, erro, antiga), "{antiga}");
            }
            for do_web in ["the browser couldn't reach it (...): Failed to fetch", "https://x/a: HTTP 503"] {
                assert!(!vale_a_troca(&outro, do_web, "0.15.0"), "{do_web}");
            }
            assert!(mesmo_arquivo(&outro, &item(&href)) && mesmo_arquivo(&item(&href), &item(&href)));
            assert!(!mesmo_arquivo(&outro.replace("2026-12", "2026-11"), &item(&href)));
            assert!(!mesmo_arquivo(&outro.replace("00004", "00005"), &item(&href)));
        }
        assert_eq!(outro_endereco(&format!("{OVERTURE_AZURE}{caminho}")), None);
        assert!(vale_a_troca(&outro_endereco(car::URL).unwrap(), "https://x/a: http status: 503", "0.10.0"));
    }

    #[test]
    fn o_limite_de_conexoes_pede_outra_fonte() {
        for e in [
            "https://x/a: http status: 429",
            "https://x/a: HTTP 509",
            "https://x/a: io: Connection reset by peer (os error 104)",
            "https://x/a: io: Foi forçado o cancelamento de uma conexão existente pelo host remoto. (os error 10054)",
            "https://x/a: Too Many Connections",
            // Os textos do rustgis-cli quando o servidor fecha a conexão antes do fim da resposta.
            "https://x/a.tif: io: Peer disconnected (the connection dropped, tries: 5)",
            "https://x/a.tif: Peer disconnected (the connection dropped, tries: 5)",
        ] {
            assert!(limite_de_conexoes(e) && servidor_nao_atende(e), "{e}");
            assert_eq!(motivo_da_troca(e), "limitou os pedidos ou cortou a conexão");
        }
        for e in ["https://x/a: HTTP 503", "https://x/a: http status: 404", "io: Este host não é conhecido. (os error 11001)"] {
            assert!(!limite_de_conexoes(e), "{e}");
            assert_eq!(motivo_da_troca(e), "não atendeu");
        }
        // A fila cheia é do RustGIS, e não do servidor.
        assert!(!servidor_nao_atende("https://x: 16 downloads are already waiting; try again when they have landed"));
    }

    #[test]
    fn a_reserva_do_sgb_conta_por_estatistica() {
        let r = reservas("sgb-fosseis").next().unwrap();
        let u = pedido_de_contagem(&r.tema, r.tema.camada, [-43.0, -21.0, -42.0, -20.0]);
        assert!(u.contains("&outStatistics=%5B%7B%22statisticType%22%3A%22count%22") && u.contains("OBJECTID"), "{u}");
        assert!(!u.contains("returnCountOnly"), "{u}");
        for corpo in [r#"{"features":[{"attributes":{"N":69}}]}"#, r#"{"features":[{"attributes":{"n":69}}]}"#] {
            let j: serde_json::Value = serde_json::from_str(corpo).unwrap();
            assert_eq!(contagem(Some(&j), None), Ok(69));
        }
    }

    #[test]
    fn so_o_servidor_que_nao_atende_pede_outra_fonte() {
        // Os textos do rustgis-cli 0.13.0 e do `host.fetch`, e os do plugin.
        for e in [
            "service.add: [error.network-unreachable] https://x/a: io: Este host não é conhecido. (os error 11001)",
            "service.add: [error.network-timeout] https://x/a: https://x/a: timeout: connect (a large file: ...)",
            "service.add: https://x/a: http status: 404: 404 - File or directory not found.",
            "service.add: https://x/a: the service answered with an error: Token Required (the service is secured...)",
            "service.add: https://x/FeatureServer: no layer '9' (service.layers lists them)",
            "https://x/a: HTTP 503",
            "https://x/a: http status: 429",
            "https://x/a: HTTP 500",
            "https://x/a: HTTP 410",
            // O Cloudflare, quando o servidor atrás dele falha.
            "https://x/a: HTTP 522",
            "ANA (0): o serviço recusou a contagem: a resposta não traz a contagem",
            "ANA (0): o serviço recusou a contagem: Invalid URL",
            "service.add: https://x/a: the service answered with an error: Invalid URL",
            "the browser couldn't reach it (...): Failed to fetch",
            "received fatal alert: HandshakeFailure",
            "service.add: https://x/a: the service's XML: unexpected end of stream",
            "service.add: https://x/a: not a WMS, WMTS, WFS or WCS capabilities document (root element html)",
        ] {
            assert!(servidor_nao_atende(e), "{e}");
        }
        for e in [
            "https://x/a: HTTP 400",
            "service.add: https://x/a: the service answered with an error: Invalid query parameters",
            "ANA (0): o serviço recusou a contagem: Invalid or missing input parameters.",
            "Pivôs: 120000 feições na área; o plugin traz até 100000: escolha uma área menor",
            "nenhuma UF do IBGE no retângulo",
            "https://x: 16 downloads are already waiting; try again when they have landed",
            "gp.run: clip: no polygons",
        ] {
            assert!(!servidor_nao_atende(e), "{e}");
        }
        assert!(erro_do_app_web("service.add can't download in the web app") && !erro_do_app_web("https://x/a: HTTP 503"));
        assert_eq!(servidor("https://www.snirh.gov.br/arcgis/rest"), "www.snirh.gov.br");
    }

    use super::*;

    #[test]
    fn so_o_404_e_mar() {
        let url = "https://x/Copernicus_DSM_COG_10_S21_00_W043_00_DEM.tif";
        assert!(tile_inexistente(&format!("{url}: http status: 404")) && tile_inexistente(&format!("{url}: HTTP 404")));
        let rede = format!("{url}: io: Este host não é conhecido.");
        assert!(!tile_inexistente(&rede) && !tile_inexistente(&format!("{url}: http status: 503")));
        let t = tiles_que_nao_vieram(&[("S21 W043".to_string(), rede)], 4);
        assert!(t.contains("não vieram: 1 de 4") && t.contains("(S21 W043: io: Este host não é conhecido.)"), "{t}");
        let e = sem_resposta("https://geoservicos.sgb.gov.br/geoserver/ows", &format!("{url}[query omitted]: timeout: global"));
        assert!(e.starts_with("o servidor geoservicos.sgb.gov.br não respondeu."), "{e}");
        assert_eq!(sem_resposta("https://x.org/a", "http status: 400"), "http status: 400");
        let t = tiles_que_nao_vieram(&[("S06 W067".to_string(), format!("{url}[query omitted]: timeout: global"))], 9);
        assert!(t.contains("(S06 W067: timeout: global)"), "{t}");
    }

    #[test]
    fn a_fila_cheia_do_app_nao_e_falha() {
        assert!(fila_cheia("https://x: 16 downloads are already waiting; try again when they have landed"));
        assert!(!fila_cheia("https://x: 404 Not Found"));
    }

    #[test]
    fn teresina_cai_no_fuso_23() {
        let teresina = [-42.9707, -5.5866, -42.599, -4.7863];
        assert_eq!(sistema(teresina), 31983);
        // Dois fusos: o Albers do IBGE.
        assert_eq!(sistema([-46.0, -10.0, -40.0, -3.0]), 10857);
    }

    #[test]
    fn o_catalogo_tem_ids_unicos_e_servicos_https() {
        let mut ids: Vec<&str> = TEMAS.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), TEMAS.len());
        assert!(TEMAS.iter().all(|t| t.servico.starts_with("https://")));
        assert!(TEMAS.iter().all(|t| match t.tipo {
            "wfs" => t.camada.contains(':'),
            "arcgis" => t.camada.parse::<u32>().is_ok(),
            // Arquivos que um comando próprio lê (`focos_csv`), fora do caminho dos serviços.
            "csv" => t.id == "inpe-focos-mes",
            _ => false,
        }));
        // Os limites vêm inteiros; os temas, recortados.
        let t = |id: &str| TEMAS.iter().find(|t| t.id == id).unwrap();
        assert!(!t("municipios").recorta && t("geologia").recorta);
        assert_eq!(tema_da_camada("BrasilData: Solos (BDiA 1:250.000)").map(|t| t.id), Some("solos"));
        assert!(tema_da_camada(AREA).is_none());
        // Uma camada salva com o nome antigo ainda é a do tema.
        for a in NOMES_ANTIGOS {
            assert_eq!(tema_da_camada(a.camada).map(|t| t.id), Some(a.id), "{}", a.camada);
            assert!(TEMAS.iter().all(|t| t.camada_no_mapa() != a.camada), "{} ainda é o nome de um tema", a.camada);
            // E o layout e a tabela Fontes dizem o período dela, não o de hoje.
            let t = tema_da_camada(a.camada).unwrap();
            assert_eq!(fonte_da_camada(t, a.camada), a.fonte);
            assert_ne!(a.fonte, t.fonte);
            assert_eq!(fonte_da_camada(t, &t.camada_no_mapa()), t.fonte);
            assert_eq!(crate::layout::receita(a.camada).unwrap().subtitulo, a.camada.strip_prefix(PREFIXO).unwrap());
        }
    }

    #[test]
    fn os_controles_da_amostragem_no_painel_batem_com_as_listas() {
        let m: serde_json::Value = serde_json::from_str(include_str!("../plugin.json")).unwrap();
        let item = |id: &str| m["panel"]["items"].as_array().unwrap().iter().find(|i| i["id"] == id).cloned().unwrap();
        let (p, e, s) = (item("amostra-pontos"), item("amostra-espacamento"), item("amostra-sorteio"));
        assert_eq!(p["max"], json_len(amostragem::PONTOS.len()));
        assert_eq!(amostragem::PONTOS[p["default"].as_u64().unwrap() as usize], amostragem::PONTOS_PADRAO);
        assert_eq!(e["max"], json_len(amostragem::ESPACAMENTOS.len()));
        assert_eq!(amostragem::ESPACAMENTOS[e["default"].as_u64().unwrap() as usize], amostragem::ESPACAMENTO_PADRAO);
        assert_eq!(s["max"].as_i64(), Some(amostragem::SORTEIOS));
        // Os botões do painel são os comandos do menu Amostragem.
        for c in ["amostra-aleatoria", "amostra-estratificada", "amostra-sistematica"] {
            assert!(m["commands"].as_array().unwrap().iter().any(|x| x["id"] == c), "{c}");
        }
    }

    /// A última posição de um controle com `n` posições.
    fn json_len(n: usize) -> serde_json::Value {
        serde_json::json!(n - 1)
    }

    #[test]
    fn o_sobre_tem_a_autoria_a_versao_e_cabe_no_rustgis() {
        for t in [SOBRE, SOBRE_AVISO] {
            assert!(
                t.contains("Professor Elpídio")
                    && t.contains("LABGEO")
                    && t.contains("UFV")
                    && t.contains("MIT")
                    && t.contains("github.com/elpidioassinaturas/BrasilData"),
                "{t}"
            );
            // A versão do texto é a do Cargo.toml (o gerar.py mantém as duas iguais).
            assert!(t.contains(&format!("BrasilData {}", versao::ESTA)), "{t}");
        }
        assert!(SOBRE.contains("Laboratório de Geoprocessamento e Pedometria") && SOBRE.contains("Universidade Federal de Viçosa"));
        assert!(SOBRE.contains("Como contribuir") && SOBRE.contains("IBGE") && SOBRE.contains("Copernicus"));
        // O texto declarado de um painel vai até 2.000 caracteres; um aviso é cortado em 500.
        assert!(SOBRE.chars().count() <= 2000 && SOBRE_AVISO.chars().count() + "BrasilData: ".len() <= 500);
        assert!(parte_do_sobre("autoria").is_some_and(|t| t.contains("Autor:") && t.contains("Licença:")));
        assert!(parte_do_sobre("fontes").is_some_and(|t| t.starts_with("Fontes dos dados:")));
        assert!(parte_do_sobre("contribuir").is_some_and(|t| t.starts_with("Como contribuir:")));
        assert_eq!(parte_do_sobre("tudo").as_deref(), Some(SOBRE));
        assert_eq!(parte_do_sobre("outra"), None);
        for (parte, _) in PARTES_SOBRE {
            assert!(parte_do_sobre(parte).is_some(), "{parte}");
        }
    }

    #[test]
    fn as_capacidades_da_anp_vao_para_https() {
        let caps = r#"<ows:Get xlink:href="http://geomaps.anp.gov.br/geoserver/wfs"/><a href="http://outro.br/x"/>"#;
        let novo = com_https(caps, "https://geomaps.anp.gov.br/geoserver/ows");
        assert!(novo.contains("https://geomaps.anp.gov.br/geoserver/wfs") && novo.contains("http://outro.br/x"));
        assert_eq!(com_https(caps, "http://geomaps.anp.gov.br/geoserver/ows"), caps);
    }

    #[test]
    fn o_pedido_do_app_web_vai_com_a_longitude_primeiro() {
        let t = |id: &str| TEMAS.iter().find(|t| t.id == id).unwrap();
        let c = [-42.97, -5.59, -42.6, -4.79];
        let wfs = pedido_de_feicoes(t("geologia"), c);
        assert!(
            wfs.contains("typeNames=BDIA:geol_area")
                && wfs.contains("&bbox=-42.970000,-5.590000,-42.600000,-4.790000,EPSG:4674&")
                && wfs.ends_with("&count=50000")
                && !wfs.contains("propertyName"),
            "{wfs}"
        );
        let arc = pedido_de_feicoes(t("aneel-ute"), c);
        assert!(
            arc.contains("/FeatureServer/18/query?") && arc.contains("geometry=-42.970000,-5.590000,") && arc.ends_with("f=geojson"),
            "{arc}"
        );
    }

    #[test]
    fn o_filtro_de_um_wfs_vai_no_cql_com_o_retangulo() {
        let t = |id: &str| TEMAS.iter().find(|t| t.id == id).unwrap();
        let c = [-42.97, -5.59, -42.6, -4.79];
        let car = t("car-imoveis");
        assert!(car.pedido_proprio() && !t("geologia").pedido_proprio());
        assert_eq!(car.camadas(&["PI".into(), "MA".into()]), ["sicar:sicar_imoveis_pi", "sicar:sicar_imoveis_ma"]);
        let u = pedido(car, "sicar:sicar_imoveis_pi", c, Some((10_000, 10_000)));
        // BBOX(geo_area_imovel,-42.970000,...,'EPSG:4674') AND (status_imovel<>'CA')
        assert!(
            u.contains("&CQL_FILTER=BBOX%28geo_area_imovel%2C-42.970000%2C-5.590000%2C-42.600000%2C-4.790000%2C%27EPSG%3A4674%27%29%20AND%20%28status_imovel%3C%3E%27CA%27%29")
                && !u.contains("&bbox=")
                && u.ends_with("&count=10000&startIndex=10000&sortBy=cod_imovel"),
            "{u}"
        );
        let snv = pedido(t("dnit-snv"), "vgeo:vw_snv_rod", c, None);
        assert!(
            snv.contains("dt_fim%20%3E%20now%28%29") && snv.contains("&propertyName=Codigo_BR%2C") && snv.contains("%2CVersao_SNV%2Cgeom&"),
            "{snv}"
        );
        // A drenagem da BC250 passa das 50 mil feições por pedido do RustGIS num estado: vem em
        // páginas, sem sortBy (o GeoServer usa a chave primária).
        let dren = t("drenagem");
        assert!(dren.pedido_proprio() && dren.pagina > 0);
        let d = pedido(dren, dren.camada, c, Some((20_000, 20_000)));
        assert!(
            d.contains("&bbox=-42.970000,-5.590000,-42.600000,-4.790000,EPSG:4674") && d.ends_with("&count=20000&startIndex=20000"),
            "{d}"
        );
        let n = pedido_de_contagem(car, "sicar:sicar_imoveis_pi", c);
        assert!(n.ends_with("&resultType=hits") && !n.contains("outputFormat"), "{n}");
        // Acentos vão em UTF-8.
        assert!(pedido(t("sigef-glebas"), "geonode:sigef_geo", c, None).contains("Gleba%20P%C3%BAblica"));
    }

    #[test]
    fn um_arcgis_leva_os_campos_e_as_paginas_ordenadas() {
        let t = |id: &str| TEMAS.iter().find(|t| t.id == id).unwrap();
        let c = [-42.97, -5.59, -42.6, -4.79];
        let anm = t("anm-processos");
        let u = pedido(anm, anm.camada, c, Some((2000, 2000)));
        assert!(
            u.contains("/MapServer/0/query?where=1%3D1&geometry=-42.970000,")
                && u.contains("&outFields=PROCESSO%2CNUMERO%2C")
                && !u.contains("NOME")
                && u.ends_with("&resultOffset=2000&resultRecordCount=2000&orderByFields=OBJECTID&f=geojson"),
            "{u}"
        );
        assert!(pedido_de_contagem(anm, anm.camada, c).ends_with("&returnCountOnly=true&f=json"));
        // Nenhuma camada do catálogo traz CPF, CNPJ ou o nome do titular.
        for t in TEMAS {
            let campos = t.campos.to_lowercase();
            assert!(!campos.contains("cpf") && !campos.contains("cnpj") && !campos.split(',').any(|c| c == "nome"), "{}", t.id);
        }
    }

    #[test]
    fn a_contagem_vem_do_arcgis_ou_do_wfs_e_os_erros_dizem_por_que() {
        use serde_json::json;
        assert_eq!(contagem(Some(&json!({"count": 481})), None), Ok(481));
        assert!(contagem(Some(&json!({"error": {"message": "Invalid query"}})), None).unwrap_err().contains("Invalid query"));
        let xml = r#"<wfs:FeatureCollection numberMatched="19119" numberReturned="0" next="x">"#;
        assert_eq!(contagem(None, Some(xml)), Ok(19119));
        let erro = "<ows:ExceptionText>Could not parse CQL filter list.</ows:ExceptionText>";
        assert!(contagem(None, Some(erro)).unwrap_err().contains("Could not parse"));
        assert_eq!(paginas(0, 10), vec![]);
        assert_eq!(paginas(25, 0), vec![None]);
        assert_eq!(paginas(25, 10), vec![Some((0, 10)), Some((10, 10)), Some((20, 10))]);
        assert_eq!(escapar("a b'Ç"), "a%20b%27%C3%87");
    }

    #[test]
    fn a_sobra_diz_se_ha_paginas_alem_da_contagem() {
        use serde_json::json;
        let t = TEMAS.iter().find(|t| t.id == "ana-ottobacias").unwrap();
        let u = pedido_de_sobra(t, t.camada, [-46.0, -21.5, -43.5, -19.0], 1000);
        assert!(
            u.contains("/FeatureServer/0/query?where=1%3D1&geometry=-46.000000,")
                && u.ends_with(
                    "&outFields=OBJECTID&returnGeometry=false&resultOffset=1000&resultRecordCount=1&orderByFields=OBJECTID&f=json"
                ),
            "{u}"
        );
        // As respostas do serviço da ANA para esse retângulo: 927 bacias, 882 na primeira página.
        assert_eq!(sobra(Some(&json!({"features": [{"attributes": {"OBJECTID": 1}}], "exceededTransferLimit": true}))), Ok(true));
        assert_eq!(sobra(Some(&json!({"features": []}))), Ok(false));
        assert_eq!(sobra(Some(&json!({"features": [], "exceededTransferLimit": false}))), Ok(false));
        // A primeira candidata foi descartada, mas há outras depois dela.
        assert_eq!(sobra(Some(&json!({"features": [], "exceededTransferLimit": true}))), Ok(true));
        assert!(sobra(Some(&json!({"error": {"message": "Invalid query"}}))).unwrap_err().contains("Invalid query"));
        assert!(sobra(None).is_err());
        // Todo tema ArcGIS que pagina tem a ordem que a consulta usa.
        assert!(TEMAS.iter().filter(|t| t.tipo == "arcgis" && t.pagina > 0).all(|t| !t.ordem.is_empty()));
    }

    #[test]
    fn as_paginas_a_mais_vao_ate_o_fim_e_tem_um_teto() {
        // Um serviço com feições até `fim`, e os grupos de inícios pedidos a ele.
        let rodar = |previstas, fim: u64| {
            let mut grupos = Vec::new();
            let r = inicios_a_mais(previstas, 1000, |i| {
                grupos.push(i.to_vec());
                Ok(i.iter().map(|&i| i < fim).collect())
            });
            (r, grupos)
        };
        assert_eq!(rodar(1, 1000), (Ok(vec![]), vec![vec![1000]]));
        let (r, grupos) = rodar(1, 1045);
        assert_eq!(r, Ok(vec![1000]));
        assert_eq!(grupos, vec![vec![1000], (2..10).map(|i| i * 1000).collect()]);
        let (r, grupos) = rodar(3, 13_500);
        assert_eq!(r, Ok((3..14).map(|i| i * 1000).collect()));
        assert_eq!(grupos.iter().map(Vec::len).collect::<Vec<_>>(), [1, 8, 8]);
        // Um servidor que ignora o início responderia sempre que há mais.
        let (r, grupos) = rodar(1, u64::MAX);
        assert!(r.unwrap_err().contains("área menor"));
        assert_eq!(grupos.concat().len(), MAX_PAGINAS_A_MAIS);
        assert_eq!(inicios_a_mais(1, 1000, |_| Err("fora do ar".into())), Err("fora do ar".into()));
    }

    #[test]
    fn um_502_vale_outra_tentativa_e_um_404_nao() {
        assert!(falha_passageira("service.add: https://terrabrasilis.dpi.inpe.br/geoserver/ows: http status: 502"));
        assert!(!falha_passageira("service.add: https://x/wfs: http status: 404"));
        // O CAR no app desktop: o erro diz por quê e aponta o app web.
        let e = explicar("https://geoserver.car.gov.br/...: io: received fatal alert: HandshakeFailure".into());
        assert!(e.contains("cifras TLS antigas") && e.contains("app web"));
        assert_eq!(explicar("HTTP 404".into()), "HTTP 404");
    }
}
