use std::{fs::{self, File}, io::{BufReader, BufWriter, Read, Write}, path::PathBuf};
use log::{
    error,
    info,
    debug,
    trace
};
use serde::{Serialize, Deserialize};


#[derive(Serialize, Deserialize, Default)]
pub enum ApplicationMode {
    #[default]
    User,
    Developer,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Settings {
    root_path: String,
    mode: ApplicationMode,
}

impl Settings {
    pub fn init(settings_path: &str) -> Result<Self, std::io::Error> {
        debug!("Initalizing Settings at directory: {}", settings_path);

        let as_path = PathBuf::from(settings_path).join("settings.json");

        if as_path.exists() {
            debug!("File settings.json exists in the target directory. Opening...");
            let data = fs::read_to_string(as_path)?;
            Ok(
                serde_json::from_str(&data).map_err(|e | {
                    error!("Failed to deserialize data: {}", e);
                    std::io::Error::new(
                        std::io::ErrorKind::Other, 
                        format!("Failed to deserialize data: {}", e)
                    )
                })?
            )
        } else {
            debug!("File settings.json doesn't exist in the target directory. Creating new...");
            let settings = Settings::default();
            let json = serde_json::to_string_pretty(&settings).map_err(|e| {
                error!("Failed to serialize data: {}", e);
                std::io::Error::new(
                    std::io::ErrorKind::Other, 
                    format!("Failed to serialize data: {}", e)
                )
            })?;
            fs::write(as_path, json)?;
            Ok(settings)
        }

    }
}