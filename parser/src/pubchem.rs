use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use err_derive::Error;

#[derive(Debug, Deserialize)]
pub struct BioAssay {
    assay_id: String,
    title: String,
    description: String,
    #[serde(rename = "assay_type")]
    assay_type: String,
    #[serde(rename = "organism")]
    organism: String,
    #[serde(rename = "bioassay_data")]
    bioassay_data: Option<Vec<BioAssayData>>, // Optional, as it may not always be included
}

#[derive(Debug, Deserialize)]
pub struct BioAssayData {
    value: String,
    units: String,
    // Add more fields as necessary
}

// Define custom error types
#[derive(Debug, Error)]
pub enum CompoundError {
    #[error(display = "Compound not found: {}", _0)]
    NotFound(String),
    #[error(display = "Request failed: {}", _0)]
    RequestFailed(String),
}

impl From<reqwest::Error> for CompoundError {
    fn from(error: reqwest::Error) -> Self {
        CompoundError::RequestFailed(error.to_string())
    }
}

#[derive(Debug, Deserialize)]
pub struct CompoundBioAssays {
    assays: Vec<BioAssay>,
}

#[derive(Debug, Deserialize)]
pub struct CompoundData {
    cid: u64,                // Compound ID
    title: String,           // Title of the compound
    synonyms: Option<Vec<String>>,  // Synonyms for the compound
    molecular_formula: String,
    molecular_weight: f64,
}

#[derive(Debug, Deserialize)]
pub struct Compound {
    cid: u64,  // Compound ID
    name: String,
    synonyms: Option<Vec<String>>,  // Synonyms for the compound
    molecular_formula: String,
    molecular_weight: f64,
    bioassays: Vec<BioAssay>,
}

impl Compound {
    pub async fn fetch_compound_data(name: &str) -> Result<Compound, CompoundError> {
        let client = Client::new();
        let url = format!("https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/name/{}/JSON", name.replace(" ", "%20"));

        let response = client.get(&url).send().await?;
        
        let text = response.text().await.unwrap();
        println!("{}", text);
        let json: HashMap<String, Vec<CompoundData>> = serde_json::from_str(&text).unwrap();
        
        // Extract compound data
        if let Some(compounds) = json.get("PC_Compounds") {
            if let Some(compound_data) = compounds.get(0) {
                return Ok(Compound {
                    cid: compound_data.cid,
                    name: name.to_string(),
                    synonyms: compound_data.synonyms.clone(),
                    molecular_formula: compound_data.molecular_formula.clone(),
                    molecular_weight: compound_data.molecular_weight,
                    bioassays: Vec::new(), // Initialize with an empty bioassays vector
                });
            }
        }

        Err(CompoundError::NotFound(name.to_string()))
    }
    pub async fn fetch_bioassays(&mut self) -> Result<(), reqwest::Error> {
        let client = Client::new();
        let url = format!("https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/name/{}/bioassays/JSON", self.name.replace(" ", "%20"));

        let response = client.get(&url).send().await?.json::<CompoundBioAssays>().await?;
        self.bioassays = response.assays;

        Ok(())
    }
}

