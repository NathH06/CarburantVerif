use crate::config::URL_DATA;
use crate::error::DataError;
use std::io::{BufReader, Write};
use std::fs::{File, rename};
use reqwest::blocking;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Geom {
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Station {
    pub id: u64,
    pub cp: Option<String>,
    pub pop: Option<String>,
    pub adresse: Option<String>,
    pub ville: Option<String>,

    #[serde(default)]
    pub geom: Option<Geom>,
    pub latitude: Option<String>,
    pub longitude: Option<String>,

    pub horaires: Option<Value>,
    pub services: Option<Value>,
    pub prix: Option<Value>,
    pub rupture: Option<Value>,

    pub gazole_maj: Option<String>,
    pub gazole_prix: Option<f64>,
    pub sp95_maj: Option<String>,
    pub sp95_prix: Option<f64>,
    pub e85_maj: Option<String>,
    pub e85_prix: Option<f64>,
    pub gplc_maj: Option<String>,
    pub gplc_prix: Option<f64>,
    pub e10_maj: Option<String>,
    pub e10_prix: Option<f64>,
    pub sp98_maj: Option<String>,
    pub sp98_prix: Option<f64>,

    pub e10_rupture_debut: Option<String>,
    pub e10_rupture_type: Option<String>,
    pub sp98_rupture_debut: Option<String>,
    pub sp98_rupture_type: Option<String>,
    pub sp95_rupture_debut: Option<String>,
    pub sp95_rupture_type: Option<String>,
    pub e85_rupture_debut: Option<String>,
    pub e85_rupture_type: Option<String>,
    pub gplc_rupture_debut: Option<String>,
    pub gplc_rupture_type: Option<String>,
    pub gazole_rupture_debut: Option<String>,
    pub gazole_rupture_type: Option<String>,

    pub carburants_disponibles: Option<Vec<String>>,
    pub carburants_indisponibles: Option<Vec<String>>,
    pub carburants_rupture_temporaire: Option<String>,
    pub carburants_rupture_definitive: Option<String>,
    pub horaires_automate_24_24: Option<String>,
    pub services_service: Option<Vec<String>>,
    pub departement: Option<String>,
    pub code_departement: Option<String>,
    pub region: Option<String>,
    pub code_region: Option<String>,
    pub horaires_jour: Option<String>,
}

const DATA_FILE: &str = "data_carburant.json";
const DATA_FILE_TMP: &str = "data_carburant.tmp";

pub fn update_data() -> Result<(), DataError> {
    let client: blocking::Client = blocking::Client::builder().timeout(std::time::Duration::from_secs(30)).build()?;
    let bytes = client.get(URL_DATA).send()?.error_for_status()?.bytes()?;
    
    if bytes.is_empty() {
        return Err(DataError::EmptyResponse);
    }

    let mut out: File = File::create(DATA_FILE_TMP)?;
    if let Err(e) = out.write_all(&bytes) {
        let _ = std::fs::remove_file(DATA_FILE_TMP);
        return Err(e.into());
    }

    out.flush()?;
    drop(out);

    if let Err(e) = rename(DATA_FILE_TMP, DATA_FILE) {
        let _ = std::fs::remove_file(DATA_FILE_TMP);
        return Err(e.into());
    }
    Ok(())
}

pub fn get_json_data() -> Result<Vec<Station>, DataError> {
    let file: File = File::open(DATA_FILE)?;
    let reader: BufReader<File> = BufReader::new(file);
    Ok(serde_json::from_reader(reader)?)
}