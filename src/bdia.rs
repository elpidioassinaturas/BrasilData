//! As cores por classe dos mapas do BDiA do IBGE (1:250.000): os solos pela ordem do SiBCS, a
//! geologia pela idade, nas cores da tabela cronoestratigráfica internacional (ICS/CGMW). Também
//! os Macrocompartimentos de Relevo do IBGE (1:1.000.000), pelo compartimento. Sem elas, essas
//! camadas chegam numa cor só.

use serde_json::{Value, json};

/// O tema dos solos do BDiA e o campo da ordem (sempre preenchido, com os corpos d'água, dunas e
/// "outros").
pub const SOLOS: &str = "solos";
const CAMPO_SOLOS: &str = "leg_ordem";

/// O tema da geologia do BDiA; o período vem num campo calculado do tempo geológico (`nm_tempo_g`,
/// como "Fanerozoico Cenozoica Quaternário Holoceno").
pub const GEOLOGIA: &str = "geologia";
pub const CAMPO_PERIODO: &str = "periodo";

/// Os Macrocompartimentos de Relevo do IBGE e o campo do compartimento.
pub const MACROCOMPARTIMENTOS: &str = "macrocompartimentos";
const CAMPO_MACRO: &str = "compartime";
/// O rótulo dos macrocompartimentos: o nome da classe, vazio nos corpos d'água (muitos e
/// pequenos, encheriam o mapa com o mesmo nome).
const ROTULO_MACRO: &str = "rotulo";

/// Os macrocompartimentos, do mais baixo ao mais alto, nas cores hipsométricas de costume (verde
/// nas planícies, marrom nas montanhas). São todos os valores do serviço.
const COMPARTIMENTOS: &[(&str, [u8; 3])] = &[
    ("Planícies", [170, 210, 140]),
    ("Tabuleiros", [235, 225, 150]),
    ("Superfícies Rebaixadas", [245, 200, 120]),
    ("Planaltos", [210, 150, 90]),
    ("Montanhas", [140, 85, 55]),
    ("Corpo d'água continental", [166, 206, 227]),
];

/// As ordens de solo, na ordem da legenda, com as cores próximas das dos mapas de solos do IBGE e
/// da Embrapa.
const ORDENS: &[(&str, [u8; 3])] = &[
    ("ARGISSOLO", [240, 160, 110]),
    ("CAMBISSOLO", [205, 165, 100]),
    ("CHERNOSSOLO", [125, 80, 60]),
    ("ESPODOSSOLO", [160, 160, 205]),
    ("GLEISSOLO", [130, 175, 210]),
    ("LATOSSOLO", [205, 90, 65]),
    ("LUVISSOLO", [235, 175, 200]),
    ("NEOSSOLO", [245, 230, 160]),
    ("NITOSSOLO", [140, 50, 50]),
    ("ORGANOSSOLO", [70, 70, 70]),
    ("PLANOSSOLO", [165, 200, 160]),
    ("PLINTOSSOLO", [200, 150, 210]),
    ("VERTISSOLO", [115, 120, 80]),
    ("DUNAS", [240, 232, 200]),
    ("OUTROS", [180, 180, 180]),
    ("CORPO D'ÁGUA CONTINENTAL", [166, 206, 227]),
];

/// Os períodos (e, sem período, as eras e os éons), na ordem da legenda, do mais novo ao mais
/// velho: o padrão do `LIKE` sobre `nm_tempo_g` e a cor da ICS. O primeiro padrão que casa vale.
const PERIODOS: &[(&str, &str, [u8; 3])] = &[
    ("Quaternário", "%Cenozoica Quatern%", [249, 249, 127]),
    ("Neógeno", "%Cenozoica Ne%", [255, 230, 25]),
    ("Paleógeno", "%Cenozoica Pale%", [253, 154, 82]),
    ("Cenozoico", "%Cenozoica%", [242, 249, 29]),
    ("Cretáceo", "%Cret%", [127, 198, 78]),
    ("Jurássico", "%Jur%", [52, 178, 201]),
    ("Triássico", "%Tri%ssico%", [129, 43, 146]),
    ("Mesozoico", "%Mesozoica%", [103, 197, 202]),
    ("Permiano", "%Permiano%", [240, 64, 40]),
    ("Carbonífero", "%Carbon%", [103, 165, 153]),
    ("Devoniano", "%Devoniano%", [203, 140, 55]),
    ("Siluriano", "%Siluriano%", [179, 225, 182]),
    ("Ordoviciano", "%Ordoviciano%", [0, 146, 112]),
    ("Cambriano", "%Cambriano%", [127, 160, 86]),
    ("Paleozoico", "%Paleozoica%", [153, 192, 141]),
    ("Neoproterozoico", "%Neoproterozoica%", [254, 179, 66]),
    ("Mesoproterozoico", "%Mesoproterozoica%", [253, 180, 98]),
    ("Paleoproterozoico", "%Paleoproterozoica%", [247, 67, 112]),
    ("Proterozoico", "Proterozoico%", [247, 53, 99]),
    ("Neoarqueano", "%Neoarqueana%", [249, 155, 193]),
    ("Mesoarqueano", "%Mesoarqueana%", [247, 104, 169]),
    ("Paleoarqueano", "%Paleoarqueana%", [244, 68, 159]),
    ("Eoarqueano", "%Eoarqueana%", [218, 3, 127]),
    ("Arqueano", "Arqueano%", [240, 4, 127]),
    ("Corpo d'água", "Corpo d%", [166, 206, 227]),
];

/// O valor do período quando nenhum padrão casa.
const OUTRO: &str = "Outro";

/// O estilo por classe de um tema do IBGE (`solos`, `geologia`, `macrocompartimentos`): o nome e
/// o texto do `style.add`. Os macrocompartimentos levam o nome da classe no rótulo, menos nos corpos d'água.
pub fn estilo_do_tema(id: &str) -> Option<(String, String)> {
    let (campo, rotulo, classes): (&str, &str, Vec<(&str, [u8; 3])>) = match id {
        SOLOS => (CAMPO_SOLOS, "cod_simbol", ORDENS.to_vec()),
        GEOLOGIA => (CAMPO_PERIODO, "letra_simb", PERIODOS.iter().map(|(n, _, c)| (*n, *c)).collect()),
        MACROCOMPARTIMENTOS => (CAMPO_MACRO, ROTULO_MACRO, COMPARTIMENTOS.to_vec()),
        _ => return None,
    };
    let nome = format!("BrasilData: {id} (cores por classe)");
    let borda = json!([110, 110, 110, 200]);
    let simbolo =
        |c: [u8; 3]| json!({"fill": [c[0], c[1], c[2], 255], "stroke": borda, "stroke_width": 0.3, "size": 0.0, "marker": "Circle"});
    let classes: Vec<Value> = classes.iter().map(|(v, c)| json!([v, simbolo(*c)])).collect();
    let texto = json!([{"name": nome, "geometry": "Polygon",
        "renderer": {"Unique": {"field": campo, "classes": classes, "other": simbolo([255, 255, 255]), "ramp": "Harbour"}},
        // A sigla da unidade no rótulo, que separa as unidades dentro da mesma cor.
        "labels": {"enabled": true, "field": rotulo, "size": 7.0, "color": [40, 40, 40, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
        "transparency": 0.0}])
    .to_string();
    Some((nome, texto))
}

/// O campo que o tema `id` precisa calcular antes do estilo: o nome e a expressão do
/// `edit.calculateField`.
pub fn campo_calculado(id: &str) -> Option<(&'static str, String)> {
    if id == MACROCOMPARTIMENTOS {
        return Some((ROTULO_MACRO, format!("CASE WHEN {CAMPO_MACRO} LIKE 'Corpo d%' THEN '' ELSE {CAMPO_MACRO} END")));
    }
    (id == GEOLOGIA).then(|| {
        let mut e = String::from("CASE");
        for (nome, padrao, _) in PERIODOS {
            e.push_str(&format!(" WHEN nm_tempo_g LIKE '{}' THEN '{}'", padrao.replace('\'', "''"), nome.replace('\'', "''")));
        }
        e.push_str(&format!(" ELSE '{OUTRO}' END"));
        (CAMPO_PERIODO, e)
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O `LIKE` do SQL: `%` é qualquer sequência; os padrões daqui não usam `_`.
    fn casa(padrao: &str, texto: &str) -> bool {
        let partes: Vec<&str> = padrao.split('%').collect();
        let (primeira, ultima) = (partes[0], partes[partes.len() - 1]);
        if !texto.starts_with(primeira) || !texto.ends_with(ultima) || texto.len() < primeira.len() + ultima.len() {
            return false;
        }
        let mut resto = &texto[primeira.len()..texto.len() - ultima.len()];
        for p in &partes[1..partes.len() - 1] {
            match resto.find(p) {
                Some(i) => resto = &resto[i + p.len()..],
                None => return false,
            }
        }
        true
    }

    fn periodo(tempo: &str) -> &'static str {
        PERIODOS.iter().find(|(_, p, _)| casa(p, tempo)).map_or(OUTRO, |(n, _, _)| n)
    }

    #[test]
    fn o_periodo_sai_do_tempo_geologico() {
        assert_eq!(periodo("Fanerozoico Cenozoica Quaternário Holoceno"), "Quaternário");
        assert_eq!(periodo("Fanerozoico Cenozoica Neógeno Mioceno"), "Neógeno");
        assert_eq!(periodo("Fanerozoico Cenozoica Paleógeno Oligoceno"), "Paleógeno");
        assert_eq!(periodo("Fanerozoico Mesozoica Cretáceo Inferior Valanginiano"), "Cretáceo");
        assert_eq!(periodo("Fanerozoico Mesozoica Triássico Superior Noriano"), "Triássico");
        assert_eq!(periodo("Fanerozoico Paleozoica Permiano Cisuraliano"), "Permiano");
        assert_eq!(periodo("Fanerozoico Paleozoica"), "Paleozoico");
        assert_eq!(periodo("Proterozoico Neoproterozoica Ediacarano"), "Neoproterozoico");
        assert_eq!(periodo("Proterozoico Paleoproterozoica Riaciano"), "Paleoproterozoico");
        assert_eq!(periodo("Proterozoico"), "Proterozoico");
        assert_eq!(periodo("Arqueano Mesoarqueana"), "Mesoarqueano");
        assert_eq!(periodo("Corpo d'água continental"), "Corpo d'água");
        assert_eq!(periodo("Fanerozoico"), OUTRO);
    }

    #[test]
    fn a_expressao_tem_os_padroes_em_ordem() {
        let (campo, e) = campo_calculado(GEOLOGIA).unwrap();
        assert_eq!(campo, CAMPO_PERIODO);
        assert!(e.starts_with("CASE WHEN nm_tempo_g LIKE '%Cenozoica Quatern%' THEN 'Quaternário'"), "{e}");
        assert!(e.contains("LIKE 'Corpo d%' THEN 'Corpo d''água'"), "{e}");
        assert!(e.ends_with("ELSE 'Outro' END"));
        assert!(campo_calculado(SOLOS).is_none());
    }

    #[test]
    fn os_estilos_tem_uma_classe_por_valor() {
        for (id, campo, rotulo, n) in
            [(SOLOS, CAMPO_SOLOS, "cod_simbol", ORDENS.len()), (GEOLOGIA, CAMPO_PERIODO, "letra_simb", PERIODOS.len())]
        {
            let (nome, texto) = estilo_do_tema(id).unwrap();
            let v: Value = serde_json::from_str(&texto).unwrap();
            assert_eq!(v[0]["name"], nome);
            assert_eq!(v[0]["renderer"]["Unique"]["field"], campo);
            assert_eq!(v[0]["renderer"]["Unique"]["classes"].as_array().unwrap().len(), n);
            assert_eq!(v[0]["labels"]["field"], rotulo);
        }
        let (_, texto) = estilo_do_tema(SOLOS).unwrap();
        assert!(texto.contains("CORPO D'ÁGUA CONTINENTAL"));
        let (_, texto) = estilo_do_tema(MACROCOMPARTIMENTOS).unwrap();
        let v: Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(v[0]["renderer"]["Unique"]["field"], CAMPO_MACRO);
        assert_eq!(v[0]["renderer"]["Unique"]["classes"].as_array().unwrap().len(), 6);
        assert_eq!(v[0]["labels"]["field"], ROTULO_MACRO);
        assert!(texto.contains("Superfícies Rebaixadas"));
        let (campo, e) = campo_calculado(MACROCOMPARTIMENTOS).unwrap();
        assert_eq!(campo, ROTULO_MACRO);
        assert_eq!(e, "CASE WHEN compartime LIKE 'Corpo d%' THEN '' ELSE compartime END");
        assert!(estilo_do_tema("geomorfologia").is_none());
    }
}
