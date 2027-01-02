//! A ficha de cada camada do mapa (do `fichas.csv`, pelo `scripts/gerar.py`): de que comando ela
//! veio, para o botão Fontes pôr na tabela o que ela é, o período, a resolução, as unidades, a
//! legenda, os cuidados e se funciona no app web.

use crate::{
    Ficha, PREFIXO, cemaden, chm, clms, dist, gedi, gem15, indicadores, irrigacao, mapbiomas, nisar, radar, risco_fogo, sol, tema_da_camada,
};

/// O comando que traz a camada `nome` do mapa. `fonte` é a citação dela na tabela Fontes: a
/// camada Indicadores por município tem uma por fonte, e a ficha é a da fonte.
pub fn comando_da_camada(nome: &str, fonte: &str) -> Option<&'static str> {
    if let Some(t) = tema_da_camada(nome) {
        return Some(crate::comando_do_tema(t.id));
    }
    let n = nome.strip_prefix(PREFIXO)?;
    let por_fonte = [
        (indicadores::Fonte::Censo, "censo-municipios"),
        (indicadores::Fonte::Agro, "censo-agro"),
        (indicadores::Fonte::Agroeco, "censo-agroecologia"),
        (indicadores::Fonte::Pix, "indicadores-pix"),
        (indicadores::Fonte::Credito, "indicadores-credito"),
        (indicadores::Fonte::Tse, "indicadores-tse"),
        (indicadores::Fonte::Caged, "indicadores-caged"),
        (indicadores::Fonte::Saude, "indicadores-saude"),
        (indicadores::Fonte::Seeg, "indicadores-seeg"),
        (indicadores::Fonte::Ibama, "indicadores-data-commons"),
        (indicadores::Fonte::Anatel, "indicadores-data-commons"),
        (indicadores::Fonte::Eleitos, "indicadores-data-commons"),
        (indicadores::Fonte::Violencia, "indicadores-data-commons"),
        (indicadores::Fonte::Religiao, "indicadores-data-commons"),
        (indicadores::Fonte::Srag, "indicadores-saude"),
        (indicadores::Fonte::Obitos, "indicadores-saude"),
        (indicadores::Fonte::Nascimentos, "indicadores-saude"),
        (indicadores::Fonte::Emissoes, "indicadores-seeg"),
        (indicadores::Fonte::Censo2010, "censo-municipios"),
    ];
    if n == "Indicadores por município" {
        return por_fonte.iter().find(|(f, _)| f.citacao() == fonte).map(|(_, id)| *id);
    }
    let id = if n.starts_with("Focos de calor d") && n.ends_with(" (INPE)") {
        "inpe-focos-periodo"
    } else if crate::bam::da_camada(nome).is_some() || crate::gfs::da_camada(nome).is_some() {
        "bam-previsao"
    } else if let Some(s) = mapbiomas::da_camada(nome) {
        s.comando.as_str()
    } else if (n.starts_with("Uso e cobertura ") && n.contains("(MapBiomas")) || mapbiomas::eh_das_classes(nome) {
        "mapbiomas-cobertura"
    } else if n.starts_with("Estabelecimentos de saúde") {
        "saude-estabelecimentos"
    } else if nome == crate::ana::VAZAO {
        "vazao-estacoes"
    } else if crate::vazoes::da_camada(nome).is_some() {
        "vazao-referencia"
    } else if nome == cemaden::CHUVA || nome == crate::inmet::CAMADA {
        "cemaden-chuva"
    } else if nome == cemaden::ALERTAS {
        "cemaden-alertas"
    } else if crate::radar_pc::eh_dos_3_meses(nome) {
        "radar-3-meses"
    } else if crate::radar_pc::eh_daqui(nome) {
        if n.starts_with("Composição") { "radar-10m-cor" } else { "radar-10m" }
    } else if nisar::eh_do_nisar(nome) {
        // HH, HV e a razão vêm do comando nisar (a polarização na janela).
        if n.starts_with("Composição temporal") {
            "nisar-tempo"
        } else if n.starts_with("Composição") {
            "nisar-cor"
        } else {
            "nisar"
        }
    } else if radar::eh_do_radar(nome) {
        "radar"
    } else if sol::eh_do_sol(nome) {
        "sol-radiacao"
    } else if crate::vento::eh_do_vento(nome) {
        "vento-50m"
    } else if crate::emit::eh_do_emit(nome) {
        "emit-cenas"
    } else if crate::emit_l2b::eh_da_cobertura(nome) {
        "emit-cobertura"
    } else if crate::emit_l2b::eh_do_metano(nome) {
        "emit-metano"
    } else if nome == crate::emit_l2b::TABELA_ACESSO {
        "hiper-acesso"
    } else if let Some((v, _, _)) = crate::power::ler_camada(nome) {
        v.comando()
    } else if risco_fogo::mes_da_camada(nome).is_some() {
        "risco-fogo"
    } else if nome == irrigacao::CAMADA {
        "irrigacao-gmia"
    } else if let Some(m) = crate::wapor::da_camada(nome) {
        m.comando()
    } else if let Some(id) = crate::gaez::comando_da_camada(nome) {
        id
    } else if crate::glw::da_camada(nome).is_some() {
        "glw-rebanhos"
    } else if crate::glwd::da_camada(nome).is_some() {
        "glwd-areas-umidas"
    } else if gedi::eh_do_gedi(nome) {
        gedi::Variavel::TODAS.into_iter().find(|v| v.camada() == nome)?.comando()
    } else if dist::eh_do_dist(nome) {
        "dist"
    } else if nome == chm::CAMADA {
        "chm-altura"
    } else if nome == crate::chm_amazonia::CAMADA {
        "chm-amazonia"
    } else if crate::gba::eh_do_gba(nome) {
        "gba-edificacoes"
    } else if crate::bdgex::eh_do_bdgex(nome) {
        "cartas-exercito"
    } else if crate::gdo::eh_do_gdo(nome) {
        "gdo-seca"
    } else if crate::grace::da_camada(nome).is_some() {
        "grace-seca"
    } else if nome == crate::forty::CAMADA {
        "forty-tipologia"
    } else if crate::ctrees::da_camada(nome).is_some() {
        "ctrees-biomassa"
    } else if crate::olm::da_camada(nome).is_some() {
        "olm-solo"
    } else if crate::soilgrids::da_camada(nome).is_some() {
        "soilgrids-solo"
    } else if crate::gedtm::da_camada(nome).is_some() {
        "gedtm-relevo"
    } else if nome == crate::anadem::CAMADA {
        "anadem"
    } else if crate::ndvi_cdse::da_camada(nome).is_some() {
        "ndvi-copernicus"
    } else if crate::metano::da_camada(nome) {
        "metano-tropomi"
    } else if crate::chelsa::eh_normal(nome) {
        "normais-mapa"
    } else if crate::chelsa::eh_do_chelsa(nome) {
        "clima-futuro"
    } else if let Some(l) = crate::luzes::da_camada(nome) {
        match l {
            crate::luzes::Camada::Ano(_) => "luzes-noturnas",
            crate::luzes::Camada::Mudanca(..) => "luzes-mudanca",
        }
    } else if crate::sem_nuvens::eh_das_cenas(nome) {
        "cenas-sem-nuvens"
    } else if crate::sem_nuvens::eh_sem_nuvens(nome) {
        "bdc-sem-nuvens"
    } else if crate::bdc::satelite_da_camada(nome).is_some() {
        "bdc-indice"
    } else if let Some(v) = crate::jaxa::variavel_da_camada(nome) {
        v.comando()
    } else if let Some(c) = crate::era5::comando_da_camada(nome) {
        c
    } else if gem15::eh_do_gem15(nome) {
        "gem15"
    } else if clms::ano_da_camada(nome).is_some() {
        "clms-cobertura"
    } else if crate::gfw::eh_daqui(nome) {
        "prodes"
    } else if crate::worldcover::ano_da_camada(nome).is_some() || crate::esri_lulc::ano_da_camada(nome).is_some() {
        "worldcover"
    } else if n.starts_with("Elevação (Copernicus") {
        "elevacao"
    } else if nome == crate::copdem::CAMADA_HAND {
        "hand"
    } else if crate::gsw::Camada::da_camada(nome).is_some() {
        "agua-superficial"
    } else if crate::glofas::da_camada(nome).is_some() {
        "inundacao-glofas"
    } else if crate::ghsl::da_camada(nome).is_some() {
        "ghsl"
    } else if crate::gpw::da_camada(nome).is_some() {
        "pastagens-gpw"
    } else if crate::fbds::da_camada(nome).is_some() {
        "fbds-hidrografia"
    } else if crate::agro::da_camada(nome).is_some() {
        "agroindustria"
    } else if let Some((p, _, _)) = crate::modis::da_camada(nome) {
        match p {
            crate::modis::Produto::AreaQueimada => "area-queimada",
            crate::modis::Produto::Evapotranspiracao => "modis-evapotranspiracao",
        }
    } else if n.starts_with("Setores censitários") {
        "censo-setores"
    } else {
        return None;
    };
    Some(id)
}

/// A ficha da camada `nome` (com a citação `fonte`, como em [`comando_da_camada`]).
pub fn da_camada(nome: &str, fonte: &str) -> Option<&'static Ficha> {
    comando_da_camada(nome, fonte).and_then(crate::ficha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FICHAS;

    #[test]
    fn cada_ficha_tem_um_texto_que_cabe_no_painel() {
        for f in FICHAS {
            assert!(f.texto.chars().count() <= 4000, "{}", f.id);
            assert!(f.texto.contains(f.pagina), "{}", f.id);
        }
    }

    #[test]
    fn as_camadas_do_mapa_achadas_pelo_nome() {
        let casos = [
            ("BrasilData: Solos (BDiA 1:250.000)", "solos"),
            ("BrasilData: Vazão nas estações (ANA)", "vazao-estacoes"),
            ("BrasilData: Vazão Q95 dos rios, L/s·km² (UFRGS)", "vazao-referencia"),
            ("BrasilData: Vazão média dos rios, L/s·km² (UFRGS, principais)", "vazao-referencia"),
            ("BrasilData: Chuva nas estações (CEMADEN)", "cemaden-chuva"),
            ("BrasilData: Médias das estações (INMET, 2000 a 2024)", "cemaden-chuva"),
            ("BrasilData: Alertas vigentes (CEMADEN)", "cemaden-alertas"),
            ("BrasilData: Radar HV em dB (NISAR, 01/11/2026)", "nisar"),
            ("BrasilData: Razão HV/HH em dB (NISAR, 01/11/2026)", "nisar"),
            ("BrasilData: Composição HH, HV, HH − HV (NISAR, 01/11/2026)", "nisar-cor"),
            ("BrasilData: Composição temporal HH, HV, variação do HV (NISAR, 08/10/2026 a 13/11/2026)", "nisar-tempo"),
            ("BrasilData: Razão VH/VV em dB (Sentinel-1, 26/10/2026)", "radar"),
            ("BrasilData: Radar VV em dB (Sentinel-1, 26/10/2026)", "radar"),
            ("BrasilData: Vento a 50 m (NASA POWER)", "vento-50m"),
            ("BrasilData: Cenas do EMIT de 2024 com até 30% de nuvem (NASA)", "emit-cenas"),
            ("BrasilData: Solo exposto, % (EMIT, 04/07/2024)", "emit-cobertura"),
            ("BrasilData: Incerteza da fração de vegetação verde, % (EMIT, 04/07/2024)", "emit-cobertura"),
            ("BrasilData: Cobertura da superfície: solo, verde e seca (EMIT, 04/07/2024)", "emit-cobertura"),
            ("BrasilData: Realce do metano, ppm·m (EMIT, 04/07/2024)", "emit-metano"),
            (crate::emit_l2b::PLUMAS, "emit-metano"),
            (crate::emit_l2b::TABELA_ACESSO, "hiper-acesso"),
            ("BrasilData: Vento a 50 m em março (NASA POWER)", "vento-50m"),
            ("BrasilData: Anomalia da umidade do solo nas raízes, setembro de 2024 (NASA POWER)", "power-umidade"),
            ("BrasilData: Evapotranspiração, média do ano (NASA POWER)", "power-evapotranspiracao"),
            ("BrasilData: Radar VV 10 m, mediana de 10 passagens (Sentinel-1, 03/08/2026 a 19/11/2026)", "radar-10m"),
            ("BrasilData: Composição VV, VH, RVI 10 m, mediana de 10 passagens (Sentinel-1, 03/08/2026 a 19/11/2026)", "radar-10m-cor"),
            ("BrasilData: Perturbação, dias antes de 28/02/2026 (OPERA DIST-S1)", "dist"),
            ("BrasilData: Perturbação da vegetação (OPERA DIST-S1, até 28/02/2026)", "dist"),
            // O PRODES de cada bioma vem do comando prodes, e a ficha é a dele.
            ("BrasilData: Desmatamento anual (PRODES Cerrado)", "prodes"),
            ("BrasilData: Desmatamento anual (PRODES Amazônia Legal)", "prodes"),
            ("BrasilData: Biomassa acima do solo (GEDI L4D)", "gedi-biomassa"),
            ("BrasilData: Uso e cobertura 2024 (MapBiomas, recortado)", "mapbiomas-cobertura"),
            ("BrasilData: Elevação (Copernicus GLO-30)", "elevacao"),
            ("BrasilData: Altura acima da drenagem (HAND, ASF)", "hand"),
            ("BrasilData: Água superficial: meses com água em 2024 (JRC)", "agua-superficial"),
            ("BrasilData: Água superficial: meses com água em 2020 (JRC)", "agua-superficial"),
            ("BrasilData: Inundação de 500 anos: profundidade (GloFAS, JRC)", "inundacao-glofas"),
            ("BrasilData: Grau de urbanização 1990 (GHSL)", "ghsl"),
            ("BrasilData: Pastagens 2024 (Global Pasture Watch)", "pastagens-gpw"),
            ("BrasilData: Silos e armazéns de grãos (CONAB), WRI", "agroindustria"),
            ("BrasilData: Rios de margem simples (FBDS)", "fbds-hidrografia"),
            ("BrasilData: Uso do solo na APP (FBDS)", "fbds-hidrografia"),
            ("BrasilData: Área queimada em 2024: mês da última queima (MODIS)", "area-queimada"),
            ("BrasilData: Evapotranspiração de 2025 (MODIS, mm por ano)", "modis-evapotranspiracao"),
            (chm::CAMADA, "chm-altura"),
            (crate::chm_amazonia::CAMADA, "chm-amazonia"),
            ("BrasilData: Edificações e alturas (GlobalBuildingAtlas)", "gba-edificacoes"),
            ("BrasilData: Seca: Anomalia da umidade do solo (GDO, 01/10/2026)", "gdo-seca"),
            ("BrasilData: Seca (GRACE, NASA): água subterrânea, 23/11/2026", "grace-seca"),
            ("BrasilData: Previsão do BAM (CPTEC/INPE): chuva em 3 dias, 24/11 21h a 27/11/2026 21h", "bam-previsao"),
            (crate::forty::CAMADA, "forty-tipologia"),
            ("BrasilData: Biomassa acima do solo 2025 (CTrees, 100 m)", "ctrees-biomassa"),
            ("BrasilData: Incerteza da biomassa 2010 (CTrees, 100 m)", "ctrees-biomassa"),
            ("BrasilData: pH do solo em água 0–30 cm, 2010–2015 (OpenLandMap)", "olm-solo"),
            ("BrasilData: Argila 60–100 cm, 2020–2022 (OpenLandMap)", "olm-solo"),
            ("BrasilData: CTC do solo a pH 7 0–5 cm (SoilGrids)", "soilgrids-solo"),
            ("BrasilData: Água retida a 33 kPa 30–60 cm, incerteza (SoilGrids)", "soilgrids-solo"),
            ("BrasilData: Declividade 30 m, graus (GEDTM30)", "gedtm-relevo"),
            ("BrasilData: Geomorfons 240 m (GEDTM30)", "gedtm-relevo"),
            ("BrasilData: Elevação do terreno 30 m, m (GEDTM30)", "gedtm-relevo"),
            (crate::anadem::CAMADA, "anadem"),
            ("BrasilData: Metano no ar, XCH4 (Sentinel-5P, março de 2023)", "metano-tropomi"),
            ("BrasilData: Luzes noturnas 2024 (PCNL, DMSP e VIIRS)", "luzes-noturnas"),
            ("BrasilData: Mudança das luzes noturnas, 2000 a 2024 (PCNL, DMSP e VIIRS)", "luzes-mudanca"),
            ("BrasilData: NDVI de 11/10/2026 a 20/10/2026 (Copernicus 300 m)", "ndvi-copernicus"),
            (irrigacao::CAMADA, "irrigacao-gmia"),
            ("BrasilData: Bovinos por km² em 2020 (GLW4, FAO)", "glw-rebanhos"),
            ("BrasilData: Cobertura da terra 2021 (ESA WorldCover, 10 m)", "worldcover"),
            ("BrasilData: Áreas úmidas, mais de 50% da célula (GLWD v2)", "glwd-areas-umidas"),
        ];
        for (nome, id) in casos {
            assert_eq!(comando_da_camada(nome, ""), Some(id), "{nome}");
            assert!(da_camada(nome, "").is_some(), "{nome}");
        }
        let pix = indicadores::Fonte::Pix.citacao();
        assert_eq!(comando_da_camada("BrasilData: Indicadores por município", &pix), Some("indicadores-pix"));
        assert_eq!(comando_da_camada("Outra camada", ""), None);
    }
}
