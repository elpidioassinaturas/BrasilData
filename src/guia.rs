//! O guia de quem roda um comando que precisa da área de trabalho antes de escolhê-la.
//!
//! Toda camada vem de uma área escolhida. Um comando de dados sem área de trabalho põe o Brasil
//! inteiro como área e para sem baixar nada, com o aviso [`brasil_como_area`]: o clique seguinte
//! traz a camada para o Brasil (ou recusa, se ela não chega a tanto), e o painel já mostra o
//! Brasil marcado. Um projeto salvo com a área a traz de volta, e ela vale direto.
//!
//! O RustGIS não deixa um plugin abrir o painel nem uma janela: os comandos `ui.*` são da
//! interface, e um plugin que os pede ouve "unknown command". Os comandos de [`SEM_AREA`] que
//! ainda assim pedem a área (a amostragem) param com um erro que diz onde clicar ([`sem_area`]),
//! e o plugin guarda nos ajustes dele qual comando esperava a área ([`ESPERA`]). O painel Área de
//! trabalho, quando abre, lembra esse comando ([`no_painel`]), e a área escolhida avisa que ele já
//! pode rodar ([`area_pronta`]).

/// Os comandos que não trazem dados da área: os da área, do painel e da grade, os textos, o
/// layout e a amostragem (que pede a área ela mesma, com [`sem_area`]). Os outros, sem área,
/// põem o Brasil como área ([`brasil_como_area`]).
pub const SEM_AREA: &[&str] = &[
    "area-selecao",
    "area-desenho",
    "area-municipio",
    "grade",
    "painel",
    "escolher-area",
    "layout",
    "fontes",
    "atualizacao",
    "sobre",
    "amostra-aleatoria",
    "amostra-estratificada",
    "amostra-sistematica",
    "servidores-inde",
];

/// O aviso do primeiro clique sem área de trabalho: o Brasil virou a área, e o comando `nome`
/// não baixou nada. `ate`, quando a camada tem limite ([`crate::limites`]), é a maior área com
/// que ela vem, menor que a do Brasil.
pub fn brasil_como_area(nome: &str, ate: Option<&str>) -> String {
    let escolher = "no painel Área de trabalho (aba BrasilData, grupo Área): um estado ou um município na árvore \
                    Limites políticos, um retângulo no mapa, a seleção ou um desenho";
    match ate {
        Some(km2) => format!(
            "nenhuma área de trabalho estava escolhida, e o BrasilData pôs o Brasil inteiro como área. «{nome}» vem \
             até {km2} km², bem menos que o Brasil: escolha uma área menor {escolher}, e clique de novo"
        ),
        None => format!(
            "nenhuma área de trabalho estava escolhida, e o BrasilData pôs o Brasil inteiro como área. «{nome}» ainda \
             não baixou nada: clique de novo para trazê-la do Brasil inteiro, ou escolha uma área menor {escolher}"
        ),
    }
}

/// A chave, nos ajustes do plugin (`host.settings`), do comando que parou por falta de área.
pub const ESPERA: &str = "comando-esperando-area";

/// Onde clicar para escolher a área no app.
pub const PASSOS: &str = "na aba BrasilData, clique em Área de trabalho (grupo Área) e, no painel que abre à direita, \
     clique no estado ou no município na árvore Limites políticos (a caixa de busca acha pelo nome)";

/// Como escolher a área num script ou no `rustgis-cli`, antes do comando. Em palavras, sem JSON:
/// o RustGIS corta a mensagem de erro no primeiro `{` ("[structured content omitted]").
pub const POR_SCRIPT: &str = "rode antes plugin:brasildata/area-municipio (parâmetros nome e uf: Viçosa, MG) ou plugin:brasildata/escolher-area (parâmetro no: uf:MG)";

/// O erro de um comando que precisa da área de trabalho e não a encontrou: o que fazer no app,
/// passo a passo, e num script. O `motivo`, quando há, diz para que o comando quer a área.
pub fn sem_area(motivo: Option<&str>) -> String {
    let porque = motivo.map_or(String::new(), |m| format!(" ({m})"));
    format!(
        "escolha a área de trabalho primeiro{porque}: {PASSOS}; depois, rode este comando de novo. \
         Área: seleção e Área: desenho também servem. Num script, {POR_SCRIPT}"
    )
}

/// O texto do painel sem área quando o comando `nome` está esperando por ela, antes do `resto`
/// (o texto de sempre, que diz como escolher).
pub fn no_painel(nome: &str, resto: &str) -> String {
    format!("«{nome}» espera a área de trabalho: escolha a área aqui e rode «{nome}» de novo.\n\n{resto}")
}

/// O aviso de que a área ficou pronta para o comando `nome`, que esperava por ela.
pub fn area_pronta(nome: &str) -> String {
    format!("Área de trabalho pronta: agora rode de novo «{nome}»")
}

/// O nome do comando `id`, numa linha, como a aba o mostra; o próprio id se ele não tiver nome.
pub fn nome_do_comando(id: &str) -> &str {
    crate::catalogo::NOMES.iter().find(|(c, _)| *c == id).map_or(id, |(_, n)| n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_area_o_brasil_vira_a_area_e_o_aviso_diz_como_trocar() {
        let e = brasil_como_area("Municípios", None);
        assert!(e.contains("pôs o Brasil inteiro como área") && e.contains("clique de novo"), "{e}");
        assert!(e.contains("árvore Limites políticos"), "{e}");
        let e = brasil_como_area("Drenagem", Some("1.171.052"));
        assert!(e.contains("vem até 1.171.052 km²") && e.contains("escolha uma área menor"), "{e}");
    }

    #[test]
    fn o_erro_diz_onde_clicar_e_como_fazer_por_script() {
        let e = sem_area(None);
        assert!(e.starts_with("escolha a área de trabalho primeiro: na aba BrasilData, clique em Área de trabalho"));
        assert!(e.contains("árvore Limites políticos"));
        assert!(e.contains("rode este comando de novo"));
        assert!(e.contains("plugin:brasildata/area-municipio (parâmetros nome e uf"));
        let e = sem_area(Some("o layout enquadra a área"));
        assert!(e.starts_with("escolha a área de trabalho primeiro (o layout enquadra a área): na aba"));
    }

    #[test]
    fn a_mensagem_nao_tem_o_que_o_rustgis_corta() {
        // O RustGIS corta um erro no primeiro objeto, lista ou marcação que abre.
        for t in [
            sem_area(None),
            sem_area(Some("o layout enquadra a área")),
            crate::vista::vista_no_brasil(0.0, 0.0, 150_000_000.0).unwrap_err(),
        ] {
            assert!(!t.contains(['{', '<']), "{t}");
        }
    }

    #[test]
    fn os_nomes_vem_do_catalogo() {
        assert_eq!(nome_do_comando("area-municipio"), "Área: município");
        assert!(nome_do_comando("chirps-mes").starts_with("Chuva do mês"));
        assert_eq!(nome_do_comando("nao-existe"), "nao-existe");
        assert!(no_painel("Layout", "x").starts_with("«Layout» espera a área de trabalho"));
        assert_eq!(area_pronta("Layout"), "Área de trabalho pronta: agora rode de novo «Layout»");
    }
}
