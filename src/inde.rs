//! Os servidores de mapas da Infraestrutura Nacional de Dados Espaciais (INDE): os WMS dos órgãos
//! federais, estaduais e municipais e das universidades que a INDE cataloga.
//!
//! - **De onde:** a lista de instituições do visualizador da INDE
//!   (`visualizador.inde.gov.br/api/buscacamada`), com o endereço do WMS de cada uma. Ela fica no
//!   `inde.csv`, de onde saem também as escolhas da janela (`scripts/gerar.py`).
//! - **Como:** o comando salva os servidores nas fontes de dados do RustGIS (`sources.save`, os
//!   serviços salvos do painel Data Sources). De lá, o próprio RustGIS lista as camadas de cada um
//!   (`service.layers`) e as adiciona (`service.add`).
//! - **Conferido em 08/12/2026:** dos 71 servidores da lista, ficaram os 59 que mandaram as
//!   capacidades do WMS. Os outros 12 não responderam, recusaram o pedido (403) ou estavam fora do
//!   ar (503). O ANA, a Embrapa e a PRODEMGE levam de 17 a 60 s para mandar as capacidades.

use std::sync::OnceLock;

/// A lista dos servidores: `nivel;orgao;nome;url`.
const CSV: &str = include_str!("../inde.csv");

/// Os servidores que levam de 17 a 60 s para mandar as capacidades (conferido em 08/12/2026).
pub const LENTOS: [&str; 3] = ["ANA", "Embrapa", "PRODEMGE (MG)"];

/// O rótulo da escolha que salva todos.
pub const TODOS: &str = "Todos os servidores";

/// Um servidor da INDE.
#[derive(Clone, Debug, PartialEq)]
pub struct Servidor {
    /// Federal, Estadual, Municipal ou Academia.
    pub nivel: &'static str,
    /// A sigla ou o nome curto ("IBGE").
    pub orgao: &'static str,
    /// O nome por extenso.
    pub nome: &'static str,
    /// O endereço do WMS, sem o `GetCapabilities`.
    pub url: &'static str,
}

impl Servidor {
    /// O rótulo da escolha na janela: "IBGE: Instituto Brasileiro de Geografia e Estatística".
    pub fn rotulo(&self) -> String {
        format!("{}: {}", self.orgao, self.nome)
    }

    /// O nome com que fica salvo no painel Data Sources.
    pub fn nome_salvo(&self) -> String {
        format!("INDE: {} ({})", self.orgao, self.nome)
    }
}

/// Os servidores, na ordem do `inde.csv`.
pub fn servidores() -> &'static [Servidor] {
    static S: OnceLock<Vec<Servidor>> = OnceLock::new();
    S.get_or_init(|| {
        CSV.lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| {
                let mut p = l.splitn(4, ';');
                Some(Servidor { nivel: p.next()?, orgao: p.next()?, nome: p.next()?, url: p.next()?.trim() })
            })
            .collect()
    })
}

/// Os servidores pedidos: todos, sem `orgao` ou com [`TODOS`]; senão o do órgão (pela sigla ou
/// pelo rótulo da janela, sem diferença de maiúsculas).
pub fn escolher(orgao: Option<&str>) -> Result<Vec<&'static Servidor>, String> {
    let t = orgao.map(str::trim).filter(|t| !t.is_empty());
    let Some(t) = t else { return Ok(servidores().iter().collect()) };
    if t.eq_ignore_ascii_case(TODOS) || t.eq_ignore_ascii_case("todos") {
        return Ok(servidores().iter().collect());
    }
    let achou = |s: &&Servidor| s.orgao.eq_ignore_ascii_case(t) || s.rotulo().eq_ignore_ascii_case(t);
    match servidores().iter().find(achou) {
        Some(s) => Ok(vec![s]),
        None => Err(format!("'{t}' não é um dos servidores da INDE: use a sigla, como IBGE, ICMBio ou Embrapa, ou deixe vazio para todos")),
    }
}

/// Os parâmetros do `sources.save` que salvam `s`.
pub fn para_salvar(s: &Servidor) -> serde_json::Value {
    serde_json::json!({"kind": "service", "address": s.url, "name": s.nome_salvo(), "extra": {"type": "wms"}})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lista() {
        let s = servidores();
        assert_eq!(s.len(), 59);
        for x in s {
            assert!(["Federal", "Estadual", "Municipal", "Academia"].contains(&x.nivel), "{x:?}");
            assert!(x.url.starts_with("https://") || x.url == "http://geoserver.prodemge.gov.br/geoserver/ows", "{x:?}");
            assert!(!x.url.contains('?') && !x.orgao.is_empty() && !x.nome.is_empty(), "{x:?}");
        }
        // Sem órgão nem endereço repetido.
        let mut orgaos: Vec<_> = s.iter().map(|x| x.orgao.to_lowercase()).collect();
        let mut urls: Vec<_> = s.iter().map(|x| x.url).collect();
        orgaos.sort();
        orgaos.dedup();
        urls.sort();
        urls.dedup();
        assert_eq!((orgaos.len(), urls.len()), (59, 59));
        // O painel Data Sources guarda até 200 e recusa nomes e endereços longos.
        assert!(s.iter().all(|x| x.nome_salvo().len() < 200 && x.url.len() < 2048));
        assert!(LENTOS.iter().all(|l| s.iter().any(|x| x.orgao == *l)));
    }

    #[test]
    fn escolher_pela_sigla_ou_pelo_rotulo() {
        assert_eq!(escolher(None).unwrap().len(), 59);
        assert_eq!(escolher(Some(" ")).unwrap().len(), 59);
        assert_eq!(escolher(Some(TODOS)).unwrap().len(), 59);
        let ibge = escolher(Some("ibge")).unwrap();
        assert_eq!(ibge.len(), 1);
        assert_eq!(ibge[0].url, "https://geoservicos.ibge.gov.br/geoserver/ows");
        assert_eq!(escolher(Some(&ibge[0].rotulo())).unwrap(), ibge);
        assert_eq!(escolher(Some("ICMBio")).unwrap()[0].url, "https://geoservicos.inde.gov.br/geoserver/ICMBio/ows");
        assert!(escolher(Some("NASA")).unwrap_err().contains("NASA"));
    }

    #[test]
    fn o_que_vai_ao_rustgis() {
        let p = para_salvar(escolher(Some("Embrapa")).unwrap()[0]);
        assert_eq!(p["kind"], "service");
        assert_eq!(p["extra"]["type"], "wms");
        assert_eq!(p["name"], "INDE: Embrapa (Empresa Brasileira de Pesquisa Agropecuária)");
        assert_eq!(p["address"], "https://geoinfo.dados.embrapa.br/geoserver/ows");
    }
}
