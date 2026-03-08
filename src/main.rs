
use dioxus::{ prelude::*};
use log::{debug, error, info, trace, warn};

use crate::settings::Settings;

mod util;
//mod engine;
mod settings;
const TITLE: &str = "osu!Track";

fn main() {
    let config = util::load_config();
    util::setup_logger(&config.bootstrap);

    info!("Starting osu!Track {}", env!("CARGO_PKG_VERSION"));
    debug!("Git hash: {}, dirty: {}", env!("GIT_HASH"), env!("GIT_DIRTY"));
    trace!("Full git hash: {}", env!("GIT_HASH_LONG"));

    let settings = settings::Settings::init(&config.bootstrap.settings_path).unwrap_or({
        error!("Failed to initalize settings... using default settings");
        Settings::default()
    });


    info!("Initializing application...");
    dioxus::LaunchBuilder::new()
        .with_cfg(desktop!({
           use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
           Config::new().with_window(
               WindowBuilder::default()
                   .with_title(TITLE)
                   .with_inner_size(LogicalSize::new(800, 600))
           )
       })).launch(app);
}

fn app() -> Element {
    let mut show_settings = use_signal(|| false);

    rsx! {
        div {
            h1 { "Welcome to osu!Track" }
            p { "This is a desktop application built with Dioxus." }
            button {  onclick: move |_| show_settings.set(true), "Settings"}

            if show_settings() {
                div {
                    class: "overlay",
                    onclick: move |_| show_settings.set(false),

                    div {
                        class: "settings_panel",
                    } 
                }
            }
        }
    }
}