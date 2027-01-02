//! A leitura de um GeoParquet remoto só no retângulo da área, para uma camada comum.
//!
//! Aberto por inteiro (`layer.addUrl` com o endereço), um GeoParquet do Overture ou o do CAR é lido
//! no lugar: a camada tem os milhões de feições do arquivo, só desenha as da vista, e o RustGIS
//! recusa exportá-la ou usá-la numa ferramenta (mais de 2 milhões). Com o `bbox`, o RustGIS (0.13)
//! busca por faixas só as feições que cruzam o retângulo, e a camada pode ser recortada pelo
//! contorno. Medido em 29/12/2026 no rustgis-cli: de 7 a 13 s em Viçosa; 27 s para 1,07 milhão de
//! endereços em Belo Horizonte; 56 s para 176 mil imóveis do CAR na Zona da Mata.
//!
//! Uma área grande demais passa do orçamento de leitura do RustGIS, ou de 2 milhões de feições por
//! arquivo (Minas Gerais inteira, no CAR e nos endereços):
//! a camada volta então a ser lida no lugar, como antes.

use serde_json::{Value, json};

/// Se a ajuda dos comandos (o texto do `info.commands`) diz que o `bbox` vale para um
/// GeoParquet. Antes, ele só valia para um COG.
pub fn le_a_janela(ajuda: &str) -> bool {
    ajuda.contains("FlatGeobuf or GeoParquet address")
}

/// Se ela diz que o `columns` (os campos de dentro de uma estrutura) vale com o `bbox`.
pub fn le_as_colunas(ajuda: &str) -> bool {
    ajuda.contains("with bbox on a GeoParquet")
}

/// O nome da camada do `i`-ésimo (de 0) de `n` arquivos de `nome`, lido no retângulo `c`. O
/// retângulo vai no nome: no app, o comando roda de novo quando os downloads chegam, e uma parte
/// de outra área, pedida antes, não pode entrar nesta.
pub fn parte(nome: &str, i: usize, n: usize, c: [f64; 4]) -> String {
    format!("{nome} (parte {} de {n}: {:.4},{:.4},{:.4},{:.4})", i + 1, c[0], c[1], c[2], c[3])
}

/// Se `n` é uma [`parte`] de `nome`, desta área ou de outra. A "(parte 1)" de uma camada lida no
/// lugar não é.
pub fn eh_parte(n: &str, nome: &str) -> bool {
    n.strip_prefix(nome).is_some_and(|r| r.starts_with(" (parte ") && r.ends_with(')') && r.contains(" de "))
}

/// Se `n` é uma camada que o plugin pôs no mapa para `nome`, que a nova substitui: ela, as partes, a
/// sem recorte, a provisória e a repetida ("(2)"). O que o RustGIS faz dela a pedido do usuário
/// ("..._Buffer", "..._Clip") começa igual e não é.
pub fn substituida(n: &str, nome: &str) -> bool {
    let Some(r) = n.strip_prefix(nome) else { return false };
    let repetida = |r: &str| r.strip_prefix(" (").and_then(|r| r.strip_suffix(')')).is_some_and(|d| d.parse::<u32>().is_ok());
    // O que vem depois da parte: "(parte 1)_Clip (2)" é do usuário.
    let r = r.strip_prefix(" (parte ").and_then(|r| r.split_once(')')).map_or(r, |(_, fim)| fim);
    r.is_empty() || r == " (sem recorte)" || r == " (nova)" || r == " (pontos)" || repetida(r)
}

/// O que identifica um recorte: o retângulo da área e, da camada, as feições e a extensão. Em
/// centésimos de milésimo de grau, para o arredondamento do JSON não separar dois iguais.
pub fn marca(area: [f64; 4], feicoes: u64, extensao: [f64; 4]) -> Value {
    let inteiros = |c: [f64; 4]| c.map(|v| (v * 1e5).round() as i64);
    json!({"area": inteiros(area), "features": feicoes, "extent": inteiros(extensao)})
}

/// O máximo de feições que o RustGIS lê de uma camada numa ferramenta e na exportação. Cada arquivo
/// pode ficar abaixo dele, e a soma, passar.
pub const MAX_FEICOES: u64 = 2_000_000;

/// O motivo de uma área que passa dos limites de leitura do RustGIS.
pub const GRANDE: &str = "a área é grande demais para o RustGIS ler só ela; com uma menor, a camada vem recortada e pode ser exportada";

/// Se `erro` é o de uma área que passa dos limites de leitura do RustGIS.
pub fn grande(erro: &str) -> bool {
    erro.contains("use a smaller box")
}

/// O que lembra que `area` é [`GRANDE`] demais para ler só ela dos `arquivos`. Com `pronta`, a camada
/// já foi lida no lugar; sem, o comando ainda espera os downloads.
pub fn marca_de_grande(area: [f64; 4], arquivos: &[String], pronta: bool) -> Value {
    json!({"area": area.map(|v| (v * 1e5).round() as i64), "files": arquivos, "done": pronta})
}

/// Se a marca `guardada` vale para `area` e `arquivos`. O limite do RustGIS muda com a memória livre
/// e com a versão dele: depois de pronta, ela só vale com a camada lida no lugar ainda no mapa
/// (`no_mapa`), e quem a remove faz o plugin tentar de novo.
pub fn vale_a_marca(guardada: &Value, area: [f64; 4], arquivos: &[String], no_mapa: bool) -> bool {
    *guardada == marca_de_grande(area, arquivos, false) || (no_mapa && *guardada == marca_de_grande(area, arquivos, true))
}

/// Por que a camada não veio recortada, para o aviso, sem o endereço do arquivo.
pub fn motivo(erro: &str) -> String {
    if grande(erro) {
        return GRANDE.into();
    }
    match erro.rsplit_once(".parquet: ").map_or(erro, |(_, e)| e) {
        "cancelled" => "a leitura só da área foi interrompida; clique de novo para tentar outra vez".into(),
        e => format!("a leitura só da área falhou: {e}"),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_um_rustgis_que_le_a_janela_de_um_geoparquet() {
        // Trechos da ajuda do `layer.addUrl` do RustGIS 0.13.0.
        let novo = "\"columns\"? (as layer.addData: a GeoParquet, read in place or whole; with bbox on a GeoParquet, read as fields of the features in the box), \"bbox\"?: \"[min x, min y, max x, max y] for a FlatGeobuf or GeoParquet address, in the file's coordinate system";
        assert!(le_a_janela(novo) && le_as_colunas(novo));
        let velho = "\"bbox\"?: \"[west, south, east, north] in degrees: a cloud-optimised GeoTIFF's window as a raster layer\"";
        assert!(!le_a_janela(velho) && !le_as_colunas(velho));
    }

    #[test]
    fn a_parte_diz_o_arquivo_e_o_retangulo() {
        let a = parte("BrasilData: Lugares", 0, 2, [-43.0, -20.84, -42.75, -20.65]);
        assert_eq!(a, "BrasilData: Lugares (parte 1 de 2: -43.0000,-20.8400,-42.7500,-20.6500)");
        assert_ne!(a, parte("BrasilData: Lugares", 0, 2, [-44.0, -20.84, -42.75, -20.65]));
    }

    #[test]
    fn a_limpeza_poupa_as_camadas_do_usuario() {
        let nome = "BrasilData: Lugares (Overture Maps)";
        let s = |fim: &str| substituida(&format!("{nome}{fim}"), nome);
        assert!(
            [
                "",
                " (2)",
                " (sem recorte)",
                " (nova)",
                " (parte 1)",
                " (parte 2) (nova)",
                " (parte 1 de 2: 1,2,3,4)",
                " (pontos)",
                " (parte 1 de 2: 1,2,3,4) (pontos)"
            ]
            .into_iter()
            .all(s)
        );
        assert!(
            !["_Buffer", "_Clip", " (parte 1)_Buffer", " (parte 1)_Clip (2)", " de Viçosa", " (cópia)", " (2)_Export"].into_iter().any(s)
        );
        assert!(eh_parte(&parte(nome, 1, 2, [-43.0, -20.0, -42.0, -19.0]), nome));
        assert!(!eh_parte(&format!("{nome} (parte 1)"), nome) && !eh_parte(nome, nome));
    }

    #[test]
    fn o_motivo_nao_leva_o_endereco_do_arquivo() {
        let e = |fim: &str| format!("https://x.com/release/part-00010.zstd.parquet: {fim}");
        assert_eq!(motivo(&e("network-timeout")), "a leitura só da área falhou: network-timeout");
        assert!(motivo(&e("cancelled")).contains("foi interrompida") && !grande(&e("cancelled")));
        assert!(grande(&e("GeoParquet: the requested area exceeds the read budget; use a smaller box")));
    }

    #[test]
    fn a_lembranca_de_area_grande_sai_com_a_camada() {
        let (mg, vicosa) = ([-51.0, -22.9, -40.0, -14.3], [-43.0, -20.8, -42.7, -20.6]);
        let (a, b) = (["a.parquet".to_string()], ["b.parquet".to_string()]);
        // No meio do comando, vale sem camada no mapa; depois, só com ela.
        assert!(vale_a_marca(&marca_de_grande(mg, &a, false), mg, &a, false));
        assert!(vale_a_marca(&marca_de_grande(mg, &a, true), mg, &a, true));
        assert!(!vale_a_marca(&marca_de_grande(mg, &a, true), mg, &a, false));
        // Outra área, ou os arquivos de outra versão.
        assert!(!vale_a_marca(&marca_de_grande(mg, &a, false), vicosa, &a, true));
        assert!(!vale_a_marca(&marca_de_grande(mg, &a, false), mg, &b, true));
    }

    #[test]
    fn a_marca_separa_as_areas_e_as_camadas() {
        let (a, b) = ([-43.0, -20.84, -42.75, -20.65], [-51.0, -22.9, -40.0, -14.3]);
        assert_eq!(marca(a, 10, a), marca([-43.0 + 1e-9, -20.84, -42.75, -20.65], 10, a));
        assert_ne!(marca(a, 10, a), marca(b, 10, a));
        // O desfazer traz de volta a camada de antes, com outras feições.
        assert_ne!(marca(b, 10, a), marca(b, 900, b));
    }

    #[test]
    fn o_motivo_diz_quando_a_area_e_grande() {
        let e = "layer.addUrl: https://x/a.parquet: GeoParquet: the requested area exceeds the read budget; use a smaller box";
        assert!(motivo(e).contains("grande demais") && !motivo(e).contains("layer.addUrl"));
        let e = "https://x/a.parquet: GeoParquet: the requested area exceeds the 2000000 feature read limit; use a smaller box";
        assert!(motivo(e).contains("grande demais"));
        assert!(motivo("http status: 503").contains("503"));
    }
}
