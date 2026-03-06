
use std::mem::replace;

use dioxus::prelude::*;

use log::{debug, error, info, trace, warn};

mod util;


fn main() {
    let config = util::load_config();
    util::setup_logger(&config.bootstrap);

    info!("Starting osu!Track {}", env!("CARGO_PKG_VERSION"));
}

