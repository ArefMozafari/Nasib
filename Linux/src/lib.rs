//! Nasib for Linux: a GTK 4 app around the shared `nasib-engine`. The modules here hold everything that
//! isn't drawing, so it can be tested without a display.

/// The D-Bus name that makes a second launch activate the first.
pub const APPLICATION_ID: &str = "com.arefmozafari.nasib";
/// The icon installed under `share/icons/hicolor`.
pub const APP_ICON_NAME: &str = "nasib";

pub mod app_image;
pub mod appearance;
pub mod controller;
pub mod engine_catalog;
pub mod engine_config;
pub mod engine_process;
pub mod launch;
pub mod layout;
pub mod location_selection;
pub mod login_item;
pub mod notifier;
pub mod output_parser;
pub mod preferences;
pub mod reorder;
pub mod text;
pub mod update_checker;
