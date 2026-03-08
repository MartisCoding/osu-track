use std::path::Path;
use realm_db_reader::{
    Realm,
    Group,
};


/// This structure abstract all complex interaction with osu!'s bot root directory and web api.
/// (only root for now)
pub struct OsuApi {
    root: Path,
    realm: Group,
}

impl OsuApi {
    pub fn new(root: Path) -> Result<Self, std::io::Error> {
        //Validate root
        if !root.is_dir() && !root.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Invalid root directory",
            ));
        }

        let realm_path = root.join("client.realm");

        if !realm_path.is_file() && !realm_path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Realm database not found in the root directory",
            ));
        }

        //Open realm database
        let realm = realm_db_reader::Realm::open(&realm_path).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to open Realm database: {}", e),
            )
        })?;
        let group = realm.into_group().map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to convert Realm to Group: {}", e),
            )
        })?;

        Ok(Self { root, realm: group })
    }

    /// Get osu replays in the 'exports' subdirectory of the root directory.
    pub fn get_exported_replays(&self) -> Result<Vec<PathBuf>, std::io::Error> {
        let replays = self.root.join("exports");
        if !replays.is_dir() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Exports directory not found in the root directory",
            ));
        }

        Ok(replays.read_dir().filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension()? == "osr" {
                Some(path)
            } else {
                None
            }
        }).collect())
    }

    fn 
}