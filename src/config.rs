use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub places: Vec<PlaceInfo>,
    #[serde(skip)]
    pub path: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlaceInfo {
    pub cityname: String,
    pub lat: String,
    pub lon: String,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if !path.exists() {
            let default_config = Config {
                places: Vec::new(),
                path: path.to_path_buf(),
            };
            let content = toml::to_string(&default_config)?;
            fs::write(path, content)?;
        }

        let content = fs::read_to_string(path)?;
        let mut config: Config = toml::from_str(&content)?;
        config.path = path.to_path_buf();
        println!("Config was loaded from {}", path.display());
        Ok(config)
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let toml_string = toml::to_string_pretty(self)?;
        fs::write(self.path.clone(), toml_string)?;
        println!("Config was saved to {}", self.path.display());
        Ok(())
    }
}
