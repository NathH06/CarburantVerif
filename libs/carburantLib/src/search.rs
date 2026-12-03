use crate::{data::{get_json_data, Station}, error::SearchError};

fn search_by(search_type: &str, search_data: &str) -> Result<Vec<Station>, SearchError> {
    let stations = get_json_data()?;

    Ok(stations.into_iter().filter(|station| {
        let value = match search_type {
            "ville" => station.ville.as_deref(),
            "adresse" => station.adresse.as_deref(),
            "cp" => station.cp.as_deref(),
            _ => None,
        };

        value.is_some_and(|value| search_data == "*" || value.to_lowercase() == search_data.to_lowercase())
    }).collect())
}

pub fn get_city_list() -> Result<Vec<String>, SearchError> {
    let mut res: Vec<String> = search_by("ville", "*")?
    .into_iter()
    .filter_map(|station| station.ville)
    .collect();

    res.sort_by_cached_key(|v| v.to_string());
    res.dedup();
    Ok(res)
}

pub fn search_by_city(city: &str) -> Result<Vec<Station>, SearchError> {
    search_by("ville", city)
}

pub fn search_by_adresse(adresse: &str) -> Result<Vec<Station>, SearchError> {
    search_by("adresse", adresse)
}

pub fn search_by_postal_code(cp: &str) -> Result<Vec<Station>, SearchError> {
    search_by("cp", cp)
}