//! What changes when Nasib runs from an AppImage: its files sit in a temporary mount that nothing outside
//! the app knows about.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Where the AppImage runtime puts the AppImage file's own path.
const FILE_VARIABLE: &str = "APPIMAGE";
/// Where the AppImage runtime puts the folder it mounted the bundle on.
const DIRECTORY_VARIABLE: &str = "APPDIR";
/// What `packaging/AppRun` sets for the bundled libraries. Programs Nasib opens must not inherit it.
pub const BUNDLE_VARIABLES: [&str; 2] = ["GDK_PIXBUF_MODULE_FILE", "GSETTINGS_SCHEMA_DIR"];
const ICONS_FOLDER: &str = "usr/share/icons";
const APP_ICON_FOLDER: &str = "hicolor/scalable/apps";

pub struct AppImage {
    /// The AppImage file itself, which stays where the user put it.
    pub file: PathBuf,
    /// The folder the bundle is mounted on while the app runs.
    directory: PathBuf,
}

impl AppImage {
    /// The bundle the given executable runs from. An installed Nasib started by another AppImage, such as
    /// a terminal, inherits that one's variables, so the executable has to be inside the bundle.
    pub fn from_variables(
        variable: impl Fn(&str) -> Option<OsString>,
        executable: &Path,
    ) -> Option<AppImage> {
        let file = PathBuf::from(variable(FILE_VARIABLE)?);
        let directory = PathBuf::from(variable(DIRECTORY_VARIABLE)?)
            .canonicalize()
            .ok()?;
        executable
            .starts_with(&directory)
            .then_some(AppImage { file, directory })
    }

    /// The bundle the app runs from, or `None` for an installed app.
    pub fn current() -> Option<AppImage> {
        AppImage::from_variables(
            |name| std::env::var_os(name),
            &std::env::current_exe().ok()?,
        )
    }

    /// The bundled icon themes, for looking icons up by name.
    pub fn icon_theme_path(&self) -> PathBuf {
        self.directory.join(ICONS_FOLDER)
    }

    /// The app icon, for desktop services that only take a file.
    pub fn app_icon_file(&self) -> PathBuf {
        self.icon_theme_path()
            .join(APP_ICON_FOLDER)
            .join(format!("{}.svg", crate::APP_ICON_NAME))
    }
}
