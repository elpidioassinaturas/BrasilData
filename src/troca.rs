//! O aviso de que um dado veio da fonte reserva, levado até a volta final do comando.
//!
//! No app, a volta que deixa um download pendente é desfeita com os avisos dela, e o RustGIS roda o
//! comando de novo quando o download chega. A camada já está no mapa, e a volta final não sabe de
//! onde ela veio. Os ajustes do plugin ficam fora do projeto e não são desfeitos: o aviso espera lá
//! ([`AJUSTE`]) e sai na volta que termina o comando.
//!
//! Vários comandos esperam ao mesmo tempo, e cada um só mexe na própria entrada. A de um clique
//! interrompido fica: o aviso dela cai quando a fonte volta a atender o mesmo comando na mesma área,
//! ou quando outras [`ENTRADAS`] vêm depois.

use serde_json::{Value, json};

/// O ajuste do plugin com os avisos à espera: uma lista de `{comando, avisos: [{fonte, texto}]}`, da
/// entrada mais antiga à mais nova.
pub const AJUSTE: &str = "avisos-da-reserva";

/// Quantos comandos o ajuste guarda: os que o RustGIS deixa à espera ao mesmo tempo.
pub const ENTRADAS: usize = 8;

/// O aviso de que o dado da `fonte` (um arquivo, um serviço) veio da reserva dela.
#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub fonte: String,
    pub texto: String,
}

/// Como uma volta do comando acabou.
#[derive(Clone, Copy, PartialEq)]
pub enum Volta {
    /// Espera um download: o comando roda de novo.
    Espera,
    Fim,
    /// Um erro. O que as voltas anteriores baixaram segue no mapa, e o próximo clique o usa.
    Erro,
}

/// A entrada de um comando: o `comando` (o id e o que foi pedido) e o retângulo da área, iguais em todas as voltas de
/// um clique.
pub fn chave(comando: &str, area: Option<[f64; 4]>) -> String {
    match area {
        Some(a) => format!("{comando} {a:.4?}"),
        None => comando.to_string(),
    }
}

/// Se dois avisos dizem o mesmo, seja qual for o motivo da troca.
pub fn mesmo(a: &str, b: &str) -> bool {
    let sem_motivo = |t: &str| t.replace(crate::LIMITOU, crate::NAO_ATENDEU);
    a == b || sem_motivo(a) == sem_motivo(b)
}

/// O que uma volta do comando da `chave` faz com os avisos: o novo valor do ajuste, se muda, e os
/// textos que a volta que termina diz. `novos` são os desta volta, e `esquecidas`, as fontes cujo
/// aviso guardado não vale mais.
pub fn na_volta(ajuste: &Value, chave: &str, novos: &[Aviso], esquecidas: &[String], volta: Volta) -> (Option<Value>, Vec<String>) {
    let mut entradas: Vec<Value> = ajuste.as_array().cloned().unwrap_or_default();
    let minha = entradas.iter().position(|e| e["comando"] == chave).map(|i| entradas.remove(i));
    let mut avisos: Vec<Aviso> = minha
        .iter()
        .flat_map(|e| e["avisos"].as_array().into_iter().flatten())
        .filter_map(|a| Some(Aviso { fonte: a["fonte"].as_str()?.to_string(), texto: a["texto"].as_str()?.to_string() }))
        .filter(|a| !esquecidas.contains(&a.fonte))
        .collect();
    if volta != Volta::Erro {
        for n in novos {
            if !avisos.iter().any(|a| a.fonte == n.fonte && mesmo(&a.texto, &n.texto)) {
                avisos.push(n.clone());
            }
        }
    }
    let mut dizer: Vec<String> = Vec::new();
    if volta == Volta::Fim {
        for a in &avisos {
            if !dizer.iter().any(|d| mesmo(d, &a.texto)) {
                dizer.push(a.texto.clone());
            }
        }
    } else if !avisos.is_empty() {
        let avisos: Vec<Value> = avisos.iter().map(|a| json!({"fonte": a.fonte, "texto": a.texto})).collect();
        entradas.push(json!({"comando": chave, "avisos": avisos}));
    }
    let sobram = entradas.len().saturating_sub(ENTRADAS);
    entradas.drain(..sobram);
    let novo = if entradas.is_empty() { Value::Null } else { Value::Array(entradas) };
    ((novo != *ajuste).then_some(novo), dizer)
}

/// O `report` da resposta `r` com os `avisos` que ele ainda não diz na frente. Uma resposta sem
/// `report` fica como está.
pub fn no_relato(r: &mut Value, avisos: &[String], prefixo: &str) {
    let Some(texto) = r.get("report").and_then(Value::as_str) else { return };
    let faltam: Vec<&str> = avisos.iter().map(|a| a.strip_prefix(prefixo).unwrap_or(a)).filter(|a| !texto.contains(a)).collect();
    if !faltam.is_empty() {
        let novo = format!("{}\n\n{texto}", faltam.join("\n\n"));
        r["report"] = json!(novo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aviso(fonte: &str, texto: &str) -> Aviso {
        Aviso { fonte: fonte.into(), texto: texto.into() }
    }

    /// Uma volta que troca o valor do ajuste, e o que ela diz.
    fn roda(ajuste: &mut Value, chave: &str, novos: &[Aviso], esquecidas: &[&str], volta: Volta) -> Vec<String> {
        let esquecidas: Vec<String> = esquecidas.iter().map(|v| v.to_string()).collect();
        let (novo, dizer) = na_volta(ajuste, chave, novos, &esquecidas, volta);
        if let Some(n) = novo {
            *ajuste = n;
        }
        dizer
    }

    #[test]
    fn o_aviso_sai_na_volta_final_e_uma_vez() {
        let mut a = Value::Null;
        assert!(roda(&mut a, "glw", &[aviso("f", "reserva")], &[], Volta::Espera).is_empty());
        // Uma volta que só espera, sem aviso novo, não o perde.
        assert!(roda(&mut a, "glw", &[], &[], Volta::Espera).is_empty());
        assert_eq!(roda(&mut a, "glw", &[], &[], Volta::Fim), ["reserva"]);
        assert_eq!(a, Value::Null);
        assert!(roda(&mut a, "glw", &[], &[], Volta::Fim).is_empty());
        // Na volta que avisa e já termina, nada fica guardado.
        assert_eq!(roda(&mut a, "glw", &[aviso("f", "reserva")], &[], Volta::Fim), ["reserva"]);
        assert_eq!(a, Value::Null);
    }

    #[test]
    fn dois_comandos_a_espera_nao_se_apagam() {
        let mut a = Value::Null;
        roda(&mut a, "car", &[aviso("f", "do car")], &[], Volta::Espera);
        roda(&mut a, "agro", &[aviso("g", "do agro")], &[], Volta::Espera);
        assert!(roda(&mut a, "sobre", &[], &[], Volta::Fim).is_empty());
        assert!(roda(&mut a, "sobre", &[], &[], Volta::Erro).is_empty());
        assert_eq!(roda(&mut a, "car", &[], &[], Volta::Fim), ["do car"]);
        assert_eq!(roda(&mut a, "agro", &[], &[], Volta::Fim), ["do agro"]);
    }

    #[test]
    fn a_fonte_que_volta_derruba_o_aviso_do_clique_interrompido() {
        let mut a = Value::Null;
        roda(&mut a, "wc", &[aviso("bloco 1", "reserva"), aviso("bloco 2", "reserva")], &[], Volta::Espera);
        let interrompido = a.clone();
        roda(&mut a, "wc", &[], &["bloco 1", "bloco 2"], Volta::Espera);
        assert_eq!(a, Value::Null);
        // Só um bloco voltou: o outro veio da reserva.
        a = interrompido;
        roda(&mut a, "wc", &[], &["bloco 1"], Volta::Espera);
        assert_eq!(roda(&mut a, "wc", &[], &[], Volta::Fim), ["reserva"]);
    }

    #[test]
    fn a_reserva_que_falha_depois_nao_deixa_aviso() {
        let mut a = Value::Null;
        roda(&mut a, "mapbiomas", &[aviso("cog", "reserva")], &[], Volta::Espera);
        // O comando segue sem o arquivo e termina bem.
        assert!(roda(&mut a, "mapbiomas", &[], &["cog"], Volta::Fim).is_empty());
        assert_eq!(a, Value::Null);
    }

    #[test]
    fn o_erro_nao_perde_o_aviso_nem_guarda_o_novo() {
        let mut a = Value::Null;
        roda(&mut a, "glw", &[aviso("g", "novo")], &[], Volta::Erro);
        assert_eq!(a, Value::Null);
        roda(&mut a, "glw", &[aviso("f", "reserva")], &[], Volta::Espera);
        assert!(roda(&mut a, "glw", &[], &[], Volta::Erro).is_empty());
        assert_eq!(roda(&mut a, "glw", &[], &[], Volta::Fim), ["reserva"]);
    }

    #[test]
    fn so_as_ultimas_entradas_ficam() {
        let mut a = Value::Null;
        for i in 0..=ENTRADAS {
            roda(&mut a, &format!("c{i}"), &[aviso("f", "reserva")], &[], Volta::Espera);
        }
        assert_eq!(a.as_array().unwrap().len(), ENTRADAS);
        assert!(roda(&mut a, "c0", &[], &[], Volta::Fim).is_empty());
        assert_eq!(roda(&mut a, "c1", &[], &[], Volta::Fim), ["reserva"]);
    }

    #[test]
    fn o_mesmo_par_de_servidores_da_um_aviso_so() {
        let t = |m: &str| format!("x.org {m}, e o mesmo arquivo vem de y.org");
        let avisos = [aviso("1", &t(crate::NAO_ATENDEU)), aviso("2", &t(crate::LIMITOU))];
        assert_eq!(roda(&mut Value::Null, "wc", &avisos, &[], Volta::Fim), [t(crate::NAO_ATENDEU)]);
        assert!(!mesmo(&t(crate::LIMITOU), "outro"));
    }

    #[test]
    fn a_chave_leva_a_area() {
        let a = [-43.0, -21.0, -42.0, -20.0];
        assert_eq!(chave("ucs {}", Some(a)), chave("ucs {}", Some(a)));
        assert_ne!(chave("ucs {}", Some(a)), chave("ucs {}", Some([-44.0, -21.0, -42.0, -20.0])));
        assert_eq!(chave("ucs {}", None), "ucs {}");
    }

    #[test]
    fn o_relato_diz_a_reserva_uma_vez() {
        let avisos = ["BrasilData: veio da reserva".to_string()];
        let mut r = json!({"layer": "x", "report": "pronta"});
        no_relato(&mut r, &avisos, "BrasilData: ");
        assert_eq!(r["report"], "veio da reserva\n\npronta");
        no_relato(&mut r, &avisos, "BrasilData: ");
        assert_eq!(r["report"], "veio da reserva\n\npronta");
        let mut sem = json!({"layer": "x"});
        no_relato(&mut sem, &avisos, "BrasilData: ");
        assert_eq!(sem, json!({"layer": "x"}));
    }
}
