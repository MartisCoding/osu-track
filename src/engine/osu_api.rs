use std::path::Path;
use realm_db_reader::{
    Group, Realm, Table
};

use log::{
    error,
    info,
    warn,
    debug,
    trace
};


/// This structure abstract all complex interaction with osu!'s bot root directory and web api.
/// (only root for now)
/// Sometime in the future it may include interaction with the game itself
pub struct OsuApi<'a> {
    root: &'a Path,
    realm: Group,
    beatmap_class: Table,
    beatmap_set_class: Table,
    beatmap_metadata_class: Table,
}

impl<'a> OsuApi<'a> {
    pub fn new(root: &'a Path) -> Result<Self, std::io::Error> {
        //Validate root
        debug!("Validating root directory: {}", root.display());
        if !root.is_dir() && !root.exists() {
            error!("Invalid root directory");
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Invalid root directory",
            ));
        }

        let realm_path = root.join("client.realm");

        debug!("Validating Realm database path: {}", realm_path.display());
        if !realm_path.is_file() && !realm_path.exists() {
            error!("Realm database not found in the root directory");
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Realm database not found in the root directory",
            ));
        }

        debug!("Root directory and Realm database validated successfully");
        info!("Opening Realm database");
        //Open realm database
        let realm = realm_db_reader::Realm::open(&realm_path).map_err(|e| {
            error!("Failed to open Realm database");
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to open Realm database: {}", e),
            )
        })?;
        let group = realm.into_group().map_err(|e| {
            error!("Failed to convert Realm to Group");
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to convert Realm to Group: {}", e),
            )
        })?;

        debug!("Realm database opened and converted to Group successfully");
        info!("Retrieving tables from Realm database");

        let beatmap_class = group
            .get_table_by_name("class_Beatmap")
            .map_err(|e| {
                error!("Failed to get Beatmap class from Realm database");
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Failed to get Beatmap class from Realm database: {}", e),
                )
            })?;

        debug!("Beatmap class retrieved successfully");

        let beatmap_set_class = group
            .get_table_by_name("class_BeatmapSet")
            .map_err(|e| {
                error!("Failed to get BeatmapSet class from Realm database");
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Failed to get BeatmapSet class from Realm database: {}", e),
                )
            })?;

        debug!("BeatmapSet class retrieved successfully");

        let beatmap_metadata_class = group
            .get_table_by_name("class_BeatmapMetadata")
            .map_err(|e| {
                error!("Failed to get BeatmapMetadata class from Realm database");
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Failed to get BeatmapMetadata class from Realm database: {}", e),
                )
            })?;

        debug!("BeatmapMetadata class retrieved successfully");

        info!("Initialized Osu!Api");
        Ok(Self { root, realm: group, beatmap_class, beatmap_set_class, beatmap_metadata_class })
    }  
    
      
}