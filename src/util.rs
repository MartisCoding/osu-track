use std::{fs::File, io::BufReader, path::{Path, PathBuf, absolute}};
use dioxus::html::{link::r#as, mo};
use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize)]
pub struct GlobalConfig {
    pub bootstrap: BootstrapConfig,
}

/// Configuration of essential components. Such as logger settings, asset paths, dioxus settings, etc.
#[derive(Serialize, Deserialize)]
pub struct BootstrapConfig {
    // Just logger configuration for now
    pub log_level: String,
    pub targets: Vec<String>,
    pub settings_path: String,
}

pub fn from_file(path: &str) -> GlobalConfig {
    let file = File::open(path).expect("Failed to open config file");
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).expect("Failed to parse config file")
}

pub fn load_config() -> GlobalConfig {
    let config_path = std::env::var("CONFIG_PATH").unwrap_or_else(|_| "./settings/config.json".into());
    from_file(&config_path)
}

pub fn setup_logger(config: &BootstrapConfig) {
    let log_level = match config.log_level.to_lowercase().as_str() {
        "trace" => log::LevelFilter::Trace,
        "debug" => log::LevelFilter::Debug,
        "info" => log::LevelFilter::Info,
        "warn" => log::LevelFilter::Warn,
        "error" => log::LevelFilter::Error,
        _ => log::LevelFilter::Info, // Default to Info if unrecognized
    };
    let mut dispatch = fern::Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{} {} {}] {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.level(),
                record.target(),
                message
            ))
        })
        .level(log_level);

    for target in &config.targets {
        if target == "stdout" {
            dispatch = dispatch.chain(std::io::stdout());
        } else if let Some(path) = target.strip_prefix("file:") {
            let mut modified_path = path.to_owned();

            if path.contains("{timestamp}") {
                modified_path = modified_path.replace("{timestamp}", &chrono::Local::now().format("%Y-%m-%d %H-%M-%S").to_string());
            }

            let as_path = PathBuf::from(&modified_path);
            if !as_path.exists() {
                File::create(as_path).expect("Failed to create log file");
            }

            let file_appender = fern::log_file(modified_path).expect("Failed to open log file");
            dispatch = dispatch.chain(file_appender);
        }
    }

    dispatch.apply().expect("Failed to initialize logger");
}