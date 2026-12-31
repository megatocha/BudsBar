#![cfg(windows)]

// Whatever a program at the taskbar needs is shared with QuickBar.
pub use barkit::headphones::{self as icons, looks, models};
pub use barkit::{anim, bluetooth, gfx, neighbors, radio, raster, shell, startup, theme, turn, update};

/// Where updates come from. `build.ps1` marks the official builds.
pub const PROGRAM: update::Program = update::Program {
    repository: "megatocha/BudsBar",
    file: "BudsBar.exe",
    version: env!("CARGO_PKG_VERSION"),
    official: option_env!("BUDSBAR_OFFICIAL").is_some(),
};

pub mod app;
pub mod catalog;
pub mod forecast;
pub mod history;
pub mod lang;
pub mod link;
pub mod refill;
pub mod report;
pub mod settings;
pub mod sound;
pub mod sources;
pub mod status;
pub mod ui;
pub mod view;
pub mod wear;
