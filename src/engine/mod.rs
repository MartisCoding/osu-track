//! This module contains the core logic for osu!Track replay/performance analysis.
//! It is designed to be independent of the UI and can be used in both desktop and web (if it ever gets ported) versions of the application.
//! TODO: Implement everything. Also add unit tests. Also look into .osr file to understand its structure and how to parse it.

///The exact representation of .osr file according to https://osu.ppy.sh/wiki/en/Client/File_formats/osr_%28file_format%29

mod osr_descriptor;
mod osu_descriptor;
mod osu_api;

///Convenience function to initialize Realm database reader.
/// It is used to find beatmap, music, background and other files within files/ directory in the Osu!Lazer AppData directory.
pub fn open_realm_db(path: &str) -> Result<realm_db_reader::Group, std::io::Error> {
    let realm = realm_db_reader::Realm::open(path).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to open Realm database: {}", e),
        )
    })?;
    realm.into_group().map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to convert Realm to Group: {}", e),
        )
    })
}