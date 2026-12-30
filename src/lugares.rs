//! Os lugares do Overture Maps: comércio, serviços, saúde, escolas, igrejas e outros pontos de
//! interesse, um ponto por lugar, colorido pelo grupo da categoria.
//!
//! - **De onde:** o tema de lugares (`places/place`) do Overture, que junta os lugares da Meta, da
//!   Microsoft, da Foursquare (Open Source Places) e de outros. O Brasil toca 2 arquivos GeoParquet
//!   (cerca de 5 milhões de lugares cada um, 2,1 milhões no Brasil só no do norte), lidos
//!   como os [`crate::enderecos`]: só os da área, recortados, ou no lugar, sem área ou numa grande.
//! - **O que vem:** a categoria (`basic_category`, cerca de 280 em inglês, como `restaurant`), a
//!   confiança (`confidence`, de 0 a 1) e a situação (`operating_status`). O nome vem
//!   com a leitura só da área ([`NOME`]). O endereço e o telefone estão em listas, que ficam de fora.
//! - **Os grupos:** os do primeiro nível da taxonomia do Overture (conferido em 06/12/2026 nos
//!   lugares do Brasil), num quadro (`CATEGORIAS`): a coluna da taxonomia também é uma estrutura.
//! - **A confiança:** os de confiança abaixo de 0,5 (muitos lugares fechados ou duvidosos) ficam
//!   sem símbolo.

use serde_json::{Value, json};

/// A coleção do tema no catálogo do Overture.
pub const COLECAO: &str = "places/place";

/// O nome da camada (com vários arquivos, uma por arquivo, " (parte N)").
pub const CAMADA: &str = "BrasilData: Lugares (Overture Maps)";

/// O campo do nome, dentro da estrutura `names` do Overture.
pub const NOME: &str = "names.primary";

/// O nome do estilo no projeto.
pub const ESTILO: &str = "BrasilData: lugares por grupo";

/// Mais arquivos que isto numa área: grande demais (o Brasil toca 2).
pub const MAX_ARQUIVOS: usize = 4;

/// Mais longe que esta escala (1:N) a camada some.
pub const MAIS_LONGE: f64 = 100_000.0;

/// A confiança mínima de um lugar com símbolo.
pub const CONFIANCA_MINIMA: f64 = 0.5;

/// Os grupos: o valor da expressão, o rótulo da legenda e a cor.
pub const GRUPOS: [(&str, &str, [u8; 3]); 11] = [
    ("1", "Alimentação", [230, 85, 13]),
    ("2", "Comércio", [49, 130, 189]),
    ("3", "Serviços", [117, 107, 177]),
    ("4", "Saúde", [222, 45, 38]),
    ("5", "Educação", [242, 183, 1]),
    ("6", "Governo e comunidade", [82, 82, 82]),
    ("7", "Religião, cultura e diversão", [197, 27, 138]),
    ("8", "Esporte e parques", [49, 163, 84]),
    ("9", "Hospedagem e transporte", [23, 190, 207]),
    ("10", "Natureza e acidentes geográficos", [166, 118, 29]),
    ("11", "Outros", [189, 189, 189]),
];

/// O grupo (de 1 a 10) de cada categoria; as que faltam vão para "Outros".
pub const CATEGORIAS: [(&str, u8); 259] = [
    ("adult_entertainment_venue", 7),
    ("agricultural_service", 3),
    ("air_transport_facility_or_service", 9),
    ("airport", 9),
    ("alcoholic_beverage_venue", 1),
    ("amusement_attraction", 7),
    ("amusement_park", 7),
    ("animal_and_pet_store", 2),
    ("animal_attraction", 7),
    ("animal_or_pet_service", 3),
    ("apartment", 3),
    ("aquarium", 7),
    ("arcade", 7),
    ("art_gallery", 7),
    ("arts_and_crafts_space", 7),
    ("arts_and_entertainment", 7),
    ("arts_crafts_and_hobby_store", 2),
    ("astrological_advising", 7),
    ("atm", 3),
    ("attorney_or_law_firm", 3),
    ("auto_dealer", 2),
    ("automotive_service", 9),
    ("b2b_energy_and_utility_service", 3),
    ("b2b_industrial_and_machine_service", 3),
    ("b2b_office_and_professional_service", 3),
    ("b2b_science_and_technology_service", 3),
    ("b2b_service", 3),
    ("b2b_transportation_and_storage_service", 3),
    ("bank_or_credit_union", 3),
    ("bar", 1),
    ("beach", 10),
    ("bed_and_breakfast", 9),
    ("behavioral_or_mental_health_clinic", 4),
    ("books_music_and_video_store", 2),
    ("brewery", 1),
    ("bridge", 10),
    ("buddhist_place_of_worship", 7),
    ("building_or_construction_service", 3),
    ("built_feature", 10),
    ("cafe", 1),
    ("campground", 9),
    ("campus_building", 5),
    ("canal", 10),
    ("casino", 7),
    ("castle", 7),
    ("casual_eatery", 1),
    ("cemetery", 7),
    ("christian_place_of_worship", 7),
    ("civic_center", 6),
    ("civic_organization", 6),
    ("coffee_shop", 1),
    ("college_university", 5),
    ("comedy_club", 7),
    ("community_and_government", 6),
    ("community_center", 6),
    ("complementary_and_alternative_medicine", 4),
    ("condominium", 3),
    ("convenience_store", 2),
    ("corporate_or_business_office", 3),
    ("country_club", 7),
    ("courthouse", 6),
    ("cultural_center", 7),
    ("dance_club", 7),
    ("dental_clinic", 4),
    ("department_store", 2),
    ("design_service", 3),
    ("diagnostics_imaging_or_lab_service", 4),
    ("discount_store", 2),
    ("distillery", 1),
    ("dog_park", 8),
    ("education", 5),
    ("education_office", 5),
    ("educational_facility", 5),
    ("educational_service", 5),
    ("electric_utility_provider", 6),
    ("electronics_store", 2),
    ("elementary_school", 5),
    ("embassy", 6),
    ("emergency_department", 4),
    ("emergency_or_urgent_care_facility", 4),
    ("environmental_or_ecological_service", 3),
    ("ev_charging_station", 9),
    ("event_or_party_service", 3),
    ("event_venue", 7),
    ("fairgrounds", 7),
    ("family_service", 3),
    ("farm", 3),
    ("farmers_market", 2),
    ("fashion_and_apparel_store", 2),
    ("fast_food_restaurant", 1),
    ("festival_venue", 7),
    ("financial_service", 3),
    ("fire_station", 6),
    ("fitness_studio", 8),
    ("flowers_and_gifts_store", 2),
    ("food_and_beverage_store", 2),
    ("food_and_drink", 1),
    ("food_bank", 6),
    ("food_court", 1),
    ("food_service", 3),
    ("food_truck_stand", 1),
    ("forest", 10),
    ("fort", 7),
    ("fueling_station", 9),
    ("gaming_venue", 7),
    ("garden", 10),
    ("gas_station", 9),
    ("geographic_entities", 10),
    ("golf_course", 8),
    ("government_department", 6),
    ("government_office", 6),
    ("ground_transport_facility_or_service", 9),
    ("gym", 8),
    ("hardware_home_and_garden_store", 2),
    ("health_care", 4),
    ("high_school", 5),
    ("hindu_place_of_worship", 7),
    ("historic_site", 7),
    ("home_service", 3),
    ("hospital", 4),
    ("hot_springs", 10),
    ("hotel", 9),
    ("housing_or_property_service", 3),
    ("industrial_facility_or_service", 3),
    ("inn", 9),
    ("island", 10),
    ("jail_or_prison", 6),
    ("jewish_place_of_worship", 7),
    ("kiosk", 2),
    ("labor_union", 6),
    ("lake", 10),
    ("land_feature", 10),
    ("laundry_service", 3),
    ("legal_service", 3),
    ("library", 5),
    ("lighthouse", 7),
    ("lodging", 9),
    ("lounge", 1),
    ("manufacturer", 3),
    ("marina", 10),
    ("market", 2),
    ("media_service", 3),
    ("medical_service", 4),
    ("middle_school", 5),
    ("military_base", 6),
    ("military_site", 6),
    ("monument", 7),
    ("mountain", 10),
    ("movie_theater", 7),
    ("museum", 7),
    ("music_venue", 7),
    ("musical_instrument_and_pro_audio_store", 2),
    ("muslim_place_of_worship", 7),
    ("national_park", 8),
    ("natural_gas_utility_provider", 6),
    ("nature_reserve", 10),
    ("nightlife_venue", 1),
    ("non_alcoholic_beverage_venue", 1),
    ("office_supply_store", 2),
    ("outpatient_care_facility", 4),
    ("park", 8),
    ("parking", 9),
    ("pediatric_clinic", 4),
    ("performing_arts_venue", 7),
    ("personal_care_and_beauty_store", 2),
    ("personal_or_beauty_service", 3),
    ("pharmacy_and_drug_store", 2),
    ("physical_medicine_and_rehabilitation", 4),
    ("pier", 10),
    ("place_of_learning", 5),
    ("place_of_worship", 7),
    ("planetarium", 7),
    ("playground", 8),
    ("police_station", 6),
    ("political_organization", 6),
    ("preschool", 5),
    ("primary_care_or_general_clinic", 4),
    ("printing_service", 3),
    ("private_lodging", 9),
    ("professional_service", 3),
    ("psychic_advising", 7),
    ("public_fountain", 6),
    ("public_plaza", 6),
    ("public_restroom", 6),
    ("public_safety_service", 6),
    ("public_transit_facility_or_service", 9),
    ("public_utility", 6),
    ("radio_station", 3),
    ("rail_facility_or_service", 9),
    ("real_estate_service", 3),
    ("recreational_equipment_rental", 8),
    ("recreational_trail_or_path", 8),
    ("religious_landmark", 7),
    ("religious_organization", 7),
    ("rental_service", 3),
    ("reproductive_perinatal_and_womens_care", 4),
    ("research_institute", 5),
    ("resort", 9),
    ("restaurant", 1),
    ("river", 10),
    ("rodeo", 7),
    ("rv_park", 9),
    ("science_attraction", 7),
    ("sculpture_statue", 7),
    ("second_hand_store", 2),
    ("security_service", 3),
    ("senior_living_facility", 3),
    ("shipping_or_delivery_service", 3),
    ("shopping", 2),
    ("shopping_mall", 2),
    ("skate_park", 8),
    ("skating_rink", 8),
    ("smoothie_juice_bar", 1),
    ("social_club", 7),
    ("social_or_community_service", 6),
    ("specialized_health_care", 4),
    ("specialized_medical_facility", 4),
    ("specialty_school", 5),
    ("specialty_store", 2),
    ("sport_court", 8),
    ("sport_field", 8),
    ("sport_league", 8),
    ("sport_or_fitness_facility", 8),
    ("sport_or_recreation_club", 8),
    ("sport_team", 8),
    ("sporting_goods_store", 2),
    ("sports_and_recreation", 8),
    ("stadium_arena", 7),
    ("storage_facility", 3),
    ("street_art", 7),
    ("superstore", 2),
    ("supplier_or_distributor", 3),
    ("surgery", 4),
    ("swimming_pool", 8),
    ("taxi_or_ride_share_service", 9),
    ("technical_service", 3),
    ("telecommunications_service", 3),
    ("television_station", 3),
    ("theatre_venue", 7),
    ("toys_and_games_store", 2),
    ("train_station", 9),
    ("travel_and_transportation", 9),
    ("travel_service", 9),
    ("tutoring_service", 5),
    ("urgent_care_clinic", 4),
    ("utility_energy_infrastructure", 3),
    ("vehicle_dealer", 2),
    ("vehicle_parts_store", 2),
    ("vehicle_service", 9),
    ("vision_or_eye_care_clinic", 4),
    ("walk_in_clinic", 4),
    ("warehouse_club_store", 2),
    ("water_utility_provider", 6),
    ("waterfall", 10),
    ("wellness_service", 3),
    ("wholesaler", 3),
    ("winery", 1),
    ("youth_organization", 6),
    ("zoo", 7),
];

pub const CITACAO: &str = "Overture Maps Foundation, tema de lugares (places), com dados da Meta, da Microsoft, da Foursquare (Open Source Places) e de outros; lido no lugar (GeoParquet), sem recorte";

pub const LICENCA: &str = "CDLA Permissive 2.0 (os da Foursquare, Apache 2.0)";

/// Se a camada `nome` é dos lugares.
pub fn eh_daqui(nome: &str) -> bool {
    nome.starts_with(CAMADA)
}

/// O nome da camada de cada um de `n` arquivos.
pub fn camadas(n: usize) -> Vec<String> {
    crate::rodovias::uma_por_arquivo(CAMADA, n)
}

/// A expressão (no SQL do RustGIS) que dá o grupo de cada lugar: "0" (sem símbolo) para os de pouca
/// confiança, o grupo da categoria, ou "11".
pub fn expressao() -> String {
    let mut e = format!("CASE WHEN confidence IS NULL OR confidence < {CONFIANCA_MINIMA} THEN '0'");
    for (g, _, _) in &GRUPOS[..10] {
        let lista: Vec<String> = CATEGORIAS.iter().filter(|(_, c)| c.to_string() == *g).map(|(k, _)| format!("'{k}'")).collect();
        e.push_str(&format!(" WHEN basic_category IN ({}) THEN '{g}'", lista.join(", ")));
    }
    e.push_str(" ELSE '11' END");
    e
}

fn simbolo([r, g, b]: [u8; 3]) -> Value {
    json!({"fill": [r, g, b, 255], "stroke": [255, 255, 255, 255], "stroke_width": 0.4, "size": 5.0, "marker": "Circle"})
}

/// O estilo, no formato do `style.add`: Valores Únicos pela expressão dos grupos.
pub fn estilo() -> String {
    let lista: Vec<Value> = GRUPOS.iter().map(|(v, _, cor)| json!([v, simbolo(*cor)])).collect();
    let rotulos: serde_json::Map<String, Value> = GRUPOS.iter().map(|(v, r, _)| (v.to_string(), json!(r))).collect();
    let nada = json!({"fill": [0, 0, 0, 0], "stroke": [0, 0, 0, 0], "stroke_width": 0.0, "size": 0.0, "marker": "Circle"});
    json!([{"name": ESTILO, "geometry": "Point",
        "renderer": {"Unique": {"field": "basic_category", "expression": expressao(), "classes": lista, "other": nada, "ramp": "Harbour",
            "class_labels": rotulos}},
        "labels": {"enabled": false, "field": "basic_category", "size": 7.0, "color": [40, 40, 40, 255], "halo": true, "bold": false,
            "min_scale": null, "max_scale": null, "closest": null, "farthest": null, "placement": "Center"},
        "transparency": 0.0}])
    .to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_grupos_e_o_estilo() {
        assert_eq!(camadas(2)[1], format!("{CAMADA} (parte 2)"));
        assert!(eh_daqui(CAMADA) && !eh_daqui(crate::enderecos::CAMADA));
        // Cada categoria uma vez, num grupo de 1 a 10, e todo grupo com alguma.
        let mut nomes: Vec<&str> = CATEGORIAS.iter().map(|(k, _)| *k).collect();
        nomes.dedup();
        assert_eq!(nomes.len(), CATEGORIAS.len());
        assert!(CATEGORIAS.iter().all(|(k, c)| (1..=10).contains(c) && !k.contains('\'')));
        for g in 1..=10u8 {
            assert!(CATEGORIAS.iter().any(|(_, c)| *c == g), "{g}");
        }
        let e = expressao();
        assert!(e.starts_with("CASE WHEN confidence IS NULL OR confidence < 0.5 THEN '0'") && e.ends_with("ELSE '11' END"));
        assert!(e.contains("'restaurant'") && e.contains("'hospital'"));
        let s: Value = serde_json::from_str(&estilo()).unwrap();
        let u = &s[0]["renderer"]["Unique"];
        assert_eq!(u["classes"].as_array().unwrap().len(), 11);
        assert_eq!(u["class_labels"]["4"], "Saúde");
        assert_eq!(u["other"]["size"], 0.0);
    }
}
