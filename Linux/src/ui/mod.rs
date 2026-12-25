//! The GTK side of the app. Everything here only draws and forwards clicks; the decisions live in the
//! library's tested modules.

pub mod app_model;
pub mod settings_tab;
pub mod status_tab;
pub mod tray;
pub mod window;

use gtk::prelude::*;
use gtk::{gdk, gio};
use nasib_linux::app_image::{AppImage, BUNDLE_VARIABLES};

const STYLE: &str = include_str!("style.css");

/// Opens the address in the user's default app, without the variables meant for the bundled libraries.
pub fn open_uri(uri: &str) {
    let context = gio::AppLaunchContext::new();
    for variable in BUNDLE_VARIABLES {
        context.unsetenv(variable);
    }
    let _ = gio::AppInfo::launch_default_for_uri(uri, Some(&context));
}

/// Lets GTK find the icons that an AppImage carries instead of installing.
pub fn add_bundled_icons() {
    let (Some(display), Some(app_image)) = (gdk::Display::default(), AppImage::current()) else { return };
    gtk::IconTheme::for_display(&display).add_search_path(app_image.icon_theme_path());
}

/// Loads the app's colors and classes for the whole display.
pub fn load_style() {
    let Some(display) = gdk::Display::default() else { return };
    let provider = gtk::CssProvider::new();
    provider.load_from_data(STYLE);
    gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}
