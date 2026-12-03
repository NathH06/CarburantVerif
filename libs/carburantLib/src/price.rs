use crate::data::Station;

#[derive(Default)]
pub struct CarburantStruct {
    pub ville: String,
    pub lat: String,
    pub long: String,
    pub adresse: String,
    pub type_name: String,
    pub disponibility: bool,
    pub prix: f64
}

pub fn get_lower_price(stations: &[Station], carburant_type: &str) -> Option<CarburantStruct> {
    stations.iter().filter_map(|station| {
        let price: f64 = match carburant_type.to_lowercase().as_str() {
            "gazole" => station.gazole_prix,
            "sp95" => station.sp95_prix,
            "sp98" => station.sp98_prix,
            "e10" => station.e10_prix,
            "e85" => station.e85_prix,
            "gplc" => station.gplc_prix,
            _ => return None,
        }?;

        let is_dispo = station.carburants_disponibles
        .as_ref()?
        .iter()
        .any(|fuel| fuel.to_lowercase() == carburant_type.to_lowercase());

        is_dispo.then_some((price, station))
    }).min_by(|(price_a, _), (price_b, _)| price_a.total_cmp(price_b))
    .map(|(price, station)| CarburantStruct {
        adresse: station.adresse.clone().unwrap_or_default(),
        disponibility: true,
        type_name: carburant_type.to_string(),
        prix: price,
        ville: station.ville.clone().unwrap_or_default(),
        lat: station.latitude.clone().unwrap_or_default(),
        long: station.longitude.clone().unwrap_or_default(),
    })
}