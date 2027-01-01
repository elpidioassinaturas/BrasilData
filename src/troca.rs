//! O aviso de que um dado veio da fonte reserva, levado até a volta final do comando.
//!
//! No app, a volta que deixa um download pendente é desfeita com os avisos dela, e o RustGIS roda o
//! comando de novo quando o download chega. A camada já está no mapa, e a volta final não sabe de
//! onde ela veio. Os ajustes do plugin ficam fora do projeto e não são desfeitos: o aviso espera lá
//! ([`AJUSTE`]) e sai na volta que termina o comando.
//!
//! Vários comandos esperam ao mesmo tempo, cada um com a sua entrada. A de um clique interrompido fica:
//! o aviso dela cai quando a mesma janela (ou o mesmo tema) é pedida de novo à fonte, ou quando outras
//! [`ENTRADAS`] vêm depois. Um comando que usa a janela que outro deixou no mapa diz o aviso dela.

use serde_json::{Value, json};

/// O ajuste do plugin com os avisos à espera: uma lista de `{comando, avisos: [{fonte, texto}]}`, da
/// entrada mais antiga à mais nova.
pub const AJUSTE: &str = "avisos-da-reserva";

/// Quantos comandos o ajuste guarda: os que o RustGIS deixa à espera ao mesmo tempo.
pub const ENTRADAS: usize = 8;

/// O aviso de que o dado da `fonte` (o nome da janela no mapa, ou o id de um tema) veio da reserva.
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

/// O que um comando pediu: o id, os parâmetros e, no uso e cobertura do MapBiomas, o `ano`, que pode
/// vir do painel.
pub fn pedido(id: &str, params: &Value, ano: Option<i64>) -> String {
    match ano {
        Some(a) => format!("{id} {params} {a}"),
        None => format!("{id} {params}"),
    }
}

/// A entrada de um comando: o [`pedido`] e o retângulo da área. É a mesma em todas as voltas de um
/// clique, a não ser que a área (ou o ano do MapBiomas no painel) mude no meio: aí o dado é outro.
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
/// textos que a volta que termina diz. `novos` são os desta volta; `esquecidas`, as fontes cujo aviso
/// guardado não vale mais; e `reusadas`, as janelas que o comando achou no mapa, cujo aviso pode estar
/// na entrada de outro.
///
/// A volta que espera, ou que dá erro, é desfeita, e a janela de antes volta ao mapa: o que ela esquece
/// sai só da própria entrada. Se outra tem o aviso da mesma janela, a própria guarda um de texto vazio,
/// para quem usar a janela nova não achar o aviso da antiga. Na volta final, ele sai de todas.
pub fn na_volta(
    ajuste: &Value,
    chave: &str,
    novos: &[Aviso],
    esquecidas: &[String],
    reusadas: &[String],
    volta: Volta,
) -> (Option<Value>, Vec<String>) {
    let mut entradas: Vec<(String, Vec<Aviso>)> = ajuste.as_array().into_iter().flatten().filter_map(entrada).collect();
    let mut avisos = entradas.iter().position(|(c, _)| c == chave).map(|i| entradas.remove(i).1).unwrap_or_default();
    avisos.retain(|a| !esquecidas.contains(&a.fonte));
    match volta {
        Volta::Fim => {
            // A janela nova, que uma volta anterior marcou, já trocou a antiga no mapa.
            let trocada = |f: &String| esquecidas.contains(f) || avisos.iter().any(|a| a.fonte == *f && a.texto.is_empty());
            entradas.iter_mut().for_each(|(_, avisos)| avisos.retain(|a| !trocada(&a.fonte)));
            entradas.retain(|(_, avisos)| !avisos.is_empty());
        }
        Volta::Espera => {
            let de_outra = |f: &String| entradas.iter().any(|(_, avisos)| avisos.iter().any(|a| a.fonte == *f));
            avisos.extend(esquecidas.iter().filter(|f| de_outra(f)).map(|f| Aviso { fonte: f.clone(), texto: String::new() }));
        }
        Volta::Erro => {}
    }
    if volta != Volta::Erro {
        // Da entrada mais nova à mais antiga: a janela no mapa é a do último pedido.
        for a in entradas.iter().rev().flat_map(|(_, avisos)| avisos).filter(|a| reusadas.contains(&a.fonte)) {
            if !avisos.iter().any(|b| b.fonte == a.fonte) {
                avisos.push(a.clone());
            }
        }
        // Um aviso por fonte: o de um pedido novo troca o guardado, a não ser que só o motivo mude.
        for n in novos {
            match avisos.iter_mut().find(|a| a.fonte == n.fonte) {
                Some(a) if mesmo(&a.texto, &n.texto) => {}
                Some(a) => *a = n.clone(),
                None => avisos.push(n.clone()),
            }
        }
    }
    let mut dizer: Vec<String> = Vec::new();
    if volta == Volta::Fim {
        for a in avisos.iter().filter(|a| !a.texto.is_empty()) {
            if !dizer.iter().any(|d| mesmo(d, &a.texto)) {
                dizer.push(a.texto.clone());
            }
        }
    } else if !avisos.is_empty() {
        entradas.push((chave.to_string(), avisos));
    }
    let sobram = entradas.len().saturating_sub(ENTRADAS);
    entradas.drain(..sobram);
    let novo = if entradas.is_empty() { Value::Null } else { entradas.iter().map(|(c, avisos)| em_json(c, avisos)).collect() };
    ((novo != *ajuste).then_some(novo), dizer)
}

/// Uma entrada do ajuste: o comando e os avisos dele.
fn entrada(e: &Value) -> Option<(String, Vec<Aviso>)> {
    let aviso = |a: &Value| Some(Aviso { fonte: a["fonte"].as_str()?.to_string(), texto: a["texto"].as_str()?.to_string() });
    Some((e["comando"].as_str()?.to_string(), e["avisos"].as_array()?.iter().filter_map(aviso).collect()))
}

/// A [`entrada`] como vai para o ajuste.
fn em_json(comando: &str, avisos: &[Aviso]) -> Value {
    let avisos: Vec<Value> = avisos.iter().map(|a| json!({"fonte": a.fonte, "texto": a.texto})).collect();
    json!({"comando": comando, "avisos": avisos})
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
        com_reuso(ajuste, chave, novos, esquecidas, &[], volta)
    }

    /// [`roda`], com as janelas `reusadas` que o comando achou no mapa.
    fn com_reuso(ajuste: &mut Value, chave: &str, novos: &[Aviso], esquecidas: &[&str], reusadas: &[&str], volta: Volta) -> Vec<String> {
        let lista = |v: &[&str]| v.iter().map(|v| v.to_string()).collect::<Vec<_>>();
        let (novo, dizer) = na_volta(ajuste, chave, novos, &lista(esquecidas), &lista(reusadas), volta);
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
    fn a_janela_reusada_leva_o_aviso_a_outro_comando() {
        let mut a = Value::Null;
        // Dois blocos da reserva; a área muda para dentro do primeiro antes de o segundo chegar.
        roda(&mut a, "wc [1]", &[aviso("bloco 1", "reserva"), aviso("bloco 2", "reserva")], &[], Volta::Espera);
        assert_eq!(com_reuso(&mut a, "wc [2]", &[], &[], &["bloco 1"], Volta::Fim), ["reserva"]);
        // Quem não usa a janela não diz nada, e quem a pediu ainda avisa.
        assert!(com_reuso(&mut a, "glw", &[], &[], &["outra"], Volta::Fim).is_empty());
        assert_eq!(roda(&mut a, "wc [1]", &[], &[], Volta::Fim), ["reserva"]);
    }

    #[test]
    fn a_volta_desfeita_nao_apaga_o_aviso_de_outro_comando() {
        let mut a = Value::Null;
        roda(&mut a, "glw 1", &[aviso("janela", "reserva")], &[], Volta::Espera);
        let so_a_primeira = a.clone();
        // Outra área pede a janela à fonte, ou não a consegue de ninguém: a volta é desfeita.
        roda(&mut a, "glw 2", &[], &["janela"], Volta::Erro);
        assert_eq!(a, so_a_primeira);
        roda(&mut a, "glw 2", &[], &["janela"], Volta::Espera);
        // Com a janela da fonte no mapa, nem ela nem um terceiro comando dizem o aviso da antiga.
        assert!(com_reuso(&mut a.clone(), "glw 2", &[], &[], &["janela"], Volta::Fim).is_empty());
        assert!(com_reuso(&mut a.clone(), "glw 3", &[], &[], &["janela"], Volta::Fim).is_empty());
        // A camada da fonte que fica no mapa depois da volta final não ganha o aviso da antiga.
        let mut depois = a.clone();
        com_reuso(&mut depois, "glw 2", &[], &[], &["janela"], Volta::Fim);
        assert!(com_reuso(&mut depois, "glw 1", &[], &[], &["janela"], Volta::Fim).is_empty());
        // De volta à primeira área antes disso, com a janela dela no mapa.
        assert_eq!(com_reuso(&mut a, "glw 1", &[], &[], &["janela"], Volta::Fim), ["reserva"]);
    }

    #[test]
    fn a_volta_final_com_a_fonte_apaga_o_aviso_em_todos() {
        let mut a = Value::Null;
        roda(&mut a, "glw 1", &[aviso("janela", "reserva")], &[], Volta::Espera);
        assert!(roda(&mut a, "glw 2", &[], &["janela"], Volta::Fim).is_empty());
        assert_eq!(a, Value::Null);
    }

    #[test]
    fn o_motivo_que_muda_entre_as_voltas_nao_repete_o_aviso() {
        let t = |m: &str| format!("x.org {m}, e o mesmo arquivo vem de y.org");
        let mut a = Value::Null;
        roda(&mut a, "car", &[aviso("car", &t(crate::LIMITOU))], &[], Volta::Espera);
        assert_eq!(roda(&mut a, "car", &[aviso("car", &t(crate::NAO_ATENDEU))], &[], Volta::Fim), [t(crate::LIMITOU)]);
    }

    #[test]
    fn o_aviso_novo_da_fonte_troca_o_guardado() {
        let mut a = Value::Null;
        roda(&mut a, "wc", &[aviso("bloco", "a lista falhou")], &[], Volta::Espera);
        assert_eq!(roda(&mut a, "wc", &[aviso("bloco", "o arquivo falhou")], &[], Volta::Fim), ["o arquivo falhou"]);
    }

    #[test]
    fn so_o_mapbiomas_leva_o_ano_do_painel() {
        let p = json!({"celula": 30});
        assert_eq!(pedido("glw-rebanhos", &p, None), r#"glw-rebanhos {"celula":30}"#);
        assert_ne!(pedido("mapbiomas-cobertura", &p, Some(2020)), pedido("mapbiomas-cobertura", &p, Some(2024)));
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
