//! A maior área de trabalho de cada camada, medida, e a recusa antes de pedir os dados.
//!
//! `scripts/limites_area.py` roda cada comando de dados no rustgis-cli numa escada de áreas e
//! grava em `docs/limites-area.csv` a maior que veio sem erro e a menor que falhou. Aqui ficam só
//! as camadas que, acima do limite, falhavam sem dizer o porquê (um erro do serviço, a memória, ou
//! horas de espera): para elas, o plugin recusa a área antes de pedir qualquer dado, com o tamanho
//! dela, o limite e, quando há, uma camada parecida que cobre áreas maiores. As que já recusam com
//! uma mensagem própria (tiles, células, feições demais) ficam com ela.
//!
//! A área comparada é a do retângulo envolvente da área de trabalho, em km² ([`km2`]): é o que
//! decide quantos tiles, células ou páginas o comando pede, e é o que a medição usou.
//!
//! Uma camada nova entra no `plugin.json` e o teste [`tests::toda_camada_tem_medida`] falha até ela
//! ser medida (`python scripts/limites_area.py`, que só mede o que falta).

/// O limite de uma camada: a maior área (km² do retângulo envolvente) e o que usar além dela.
pub struct Limite {
    pub id: &'static str,
    pub km2: f64,
    /// Uma camada parecida para áreas maiores, ou o que fazer, para o fim da mensagem.
    pub alternativa: &'static str,
}

/// As camadas com limite imposto pelo plugin. A área de cada uma é a maior medida sem erro,
/// em km² inteiros (`docs/limites-area.csv`, medição de 19/12/2026). Ficam de fora os
/// rasters, cujo custo depende do tamanho da célula da grade e não só da área.
pub const LIMITES: &[Limite] = &[
    // Passam das 500 milhões de instruções de uma chamada ao ler a resposta.
    Limite { id: "indicadores", km2: 23_443.0, alternativa: "use Censos por município (IBGE), que vai até cerca de 117 mil km²" },
    Limite { id: "indicadores-data-commons", km2: 23_443.0, alternativa: "" },
    Limite { id: "indicadores-todos", km2: 23_443.0, alternativa: "use Censos por município (IBGE), que vai até cerca de 117 mil km²" },
    Limite { id: "censo-setores", km2: 293_042.0, alternativa: "use Áreas de ponderação (IBGE, Censo 2022), que vêm do Brasil inteiro" },
    Limite { id: "car-imoveis", km2: 1_171_052.0, alternativa: "" },
    Limite { id: "drenagem", km2: 1_171_052.0, alternativa: "use Trechos de drenagem (BHO 2017, ANA), que vêm do Brasil inteiro" },
    Limite { id: "geologia-sgb", km2: 1_171_052.0, alternativa: "use Geologia (BDiA 1:250.000), que vem do Brasil inteiro" },
    Limite { id: "zee-estado", km2: 1_171_052.0, alternativa: "" },
    Limite { id: "emit-metano", km2: 9_285_188.0, alternativa: "" },
    Limite { id: "ana-outorgas-pocos", km2: 4_666_385.0, alternativa: "" },
    // O serviço não responde a tempo (o teto de 60 s por download do RustGIS).
    Limite { id: "censo-agro", km2: 33_171.0, alternativa: "" },
    Limite { id: "censo-agroecologia", km2: 33_171.0, alternativa: "" },
    Limite { id: "indicadores-pix", km2: 33_171.0, alternativa: "" },
    Limite { id: "wapor-biomassa", km2: 2_339_087.0, alternativa: "" },
    Limite { id: "wapor-evapotranspiracao", km2: 2_339_087.0, alternativa: "" },
    Limite { id: "wapor-umidade", km2: 2_339_087.0, alternativa: "" },
    // O serviço responde com erro (HTTP 500, ou 504 depois de 60 s) acima disto.
    Limite { id: "ana-alocacao", km2: 421_252.0, alternativa: "" },
    Limite { id: "ibama-embargos", km2: 4_666_385.0, alternativa: "" },
    Limite { id: "terras-indigenas", km2: 4_666_385.0, alternativa: "" },
    // Passam de 5 minutos sem terminar.
    Limite { id: "fbds-hidrografia", km2: 5_861.0, alternativa: "use Trechos de drenagem (BHO 2017, ANA), que vêm do Brasil inteiro" },
    Limite { id: "anm-processos", km2: 1_171_052.0, alternativa: "" },
    Limite { id: "icesat2", km2: 46_899.0, alternativa: "" },
    Limite { id: "mapbiomas-mineracao", km2: 74_160.0, alternativa: "" },
    Limite { id: "prodes", km2: 194_680.0, alternativa: "" },
    Limite { id: "sigef-parcelas", km2: 293_042.0, alternativa: "" },
    Limite { id: "sigef-particulares", km2: 293_042.0, alternativa: "" },
    Limite { id: "sgb-afloramentos", km2: 828_374.0, alternativa: "" },
    Limite { id: "aptidao-agricola", km2: 4_666_385.0, alternativa: "" },
    Limite { id: "solos", km2: 4_666_385.0, alternativa: "" },
    Limite { id: "geomorfologia", km2: 4_666_385.0, alternativa: "" },
    Limite { id: "vegetacao", km2: 9_285_188.0, alternativa: "" },
    // Temas do comando ana-gestao (medição de 20/12/2026): passam de 5 minutos sem terminar.
    Limite { id: "ana-ish", km2: 46_899.0, alternativa: "" },
    Limite { id: "ana-iqa", km2: 184_946.0, alternativa: "" },
    Limite { id: "ana-rimas", km2: 4_761_991.0, alternativa: "" },
];

/// A área do retângulo `c` (oeste, sul, leste, norte, em graus), em km², na esfera de 6.371 km.
pub fn km2(c: [f64; 4]) -> f64 {
    const R: f64 = 6371.0088;
    R * R * (c[2] - c[0]).to_radians().abs() * (c[3].to_radians().sin() - c[1].to_radians().sin()).abs()
}

/// O limite da camada `id`, se ela tem um.
pub fn limite(id: &str) -> Option<&'static Limite> {
    LIMITES.iter().find(|l| l.id == id)
}

/// Um número com ponto de milhar, sem casas ("1.234.567").
pub fn milhar(v: f64) -> String {
    let s = format!("{:.0}", v.max(0.0));
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

/// O erro da camada `id` para a área de retângulo `c`, se ela passa do limite (quem chama põe o
/// nome da camada na frente).
pub fn recusa(id: &str, c: [f64; 4]) -> Option<String> {
    let l = limite(id)?;
    // A medição guarda a área em km² inteiros: a mesma área, medida de novo, passa.
    let a = km2(c);
    if a.round() <= l.km2 {
        return None;
    }
    let mut t = format!(
        "a área de trabalho é grande demais para esta camada: o retângulo que a envolve tem {} km², \
         e ela vem sem erro até {} km². Escolha uma área menor",
        milhar(a),
        milhar(l.km2)
    );
    if !l.alternativa.is_empty() {
        t.push_str(", ou ");
        t.push_str(l.alternativa);
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os comandos do plugin.json que trazem dados da área (os mesmos que o script mede).
    fn comandos_de_dados() -> Vec<String> {
        const FORA: &[&str] = crate::guia::SEM_AREA;
        let m: serde_json::Value = serde_json::from_str(include_str!("../plugin.json")).unwrap();
        m["commands"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["id"].as_str())
            .filter(|id| !FORA.contains(id))
            .map(str::to_string)
            .collect()
    }

    fn medidos() -> Vec<String> {
        include_str!("../docs/limites-area.csv")
            .lines()
            .skip(1)
            .filter_map(|l| l.split(',').next())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn toda_camada_tem_medida() {
        let m = medidos();
        let faltam: Vec<String> = comandos_de_dados().into_iter().filter(|c| !m.contains(c)).collect();
        assert!(faltam.is_empty(), "sem medida de área (rode python scripts/limites_area.py): {faltam:?}");
    }

    /// Um limite é de um comando de dados ou de um tema que só vem por um comando que o agrupa
    /// (o limite do tema escolhido vale além do limite do comando).
    #[test]
    fn todo_limite_e_de_um_comando() {
        let c = comandos_de_dados();
        for l in LIMITES {
            let agrupado = crate::catalogo::AGRUPADOS.iter().any(|(tema, _)| *tema == l.id);
            assert!(agrupado || c.iter().any(|id| id == l.id), "{} não é comando de dados", l.id);
            assert!(l.km2 > 0.0);
        }
    }

    /// Um limite nunca passa da maior área que a medição viu vir sem erro.
    #[test]
    fn limite_cabe_na_medida() {
        // Os campos de texto vêm entre aspas quando têm vírgula.
        fn campos(linha: &str) -> Vec<String> {
            let (mut v, mut atual, mut aspas) = (Vec::new(), String::new(), false);
            for ch in linha.chars() {
                match ch {
                    '"' => aspas = !aspas,
                    ',' if !aspas => v.push(std::mem::take(&mut atual)),
                    _ => atual.push(ch),
                }
            }
            v.push(atual);
            v
        }
        let csv = include_str!("../docs/limites-area.csv");
        let cab = campos(csv.lines().next().unwrap());
        let col = cab.iter().position(|c| c == "maior_ok_km2").unwrap();
        for l in LIMITES {
            let linha = csv.lines().find(|x| x.starts_with(&format!("{},", l.id))).unwrap();
            let ok: f64 = campos(linha)[col].parse().unwrap();
            assert!(l.km2 <= ok, "{}: {} > {ok}", l.id, l.km2);
        }
    }

    #[test]
    fn a_recusa_diz_a_area_o_limite_e_a_alternativa() {
        let e = recusa("drenagem", [-74.0, -34.0, -32.0, 5.0]).unwrap();
        assert!(e.starts_with("a área de trabalho é grande demais"), "{e}");
        assert!(e.contains("1.171.052 km²") && e.ends_with("que vêm do Brasil inteiro"), "{e}");
        assert!(recusa("drenagem", [-44.0, -20.0, -43.0, -19.0]).is_none());
        assert!(recusa("estados", [-74.0, -34.0, -32.0, 5.0]).is_none());
    }

    #[test]
    fn area_de_um_grau_no_equador() {
        let a = km2([0.0, 0.0, 1.0, 1.0]);
        assert!((a - 12_364.0).abs() < 5.0, "{a}");
        // Mais ao sul, o grau de longitude encolhe.
        assert!(km2([-45.0, -21.0, -44.0, -20.0]) < 11_700.0);
    }

    #[test]
    fn milhar_com_pontos() {
        assert_eq!(milhar(0.0), "0");
        assert_eq!(milhar(999.4), "999");
        assert_eq!(milhar(1_234_567.0), "1.234.567");
    }
}
