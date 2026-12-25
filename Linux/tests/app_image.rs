mod support;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use nasib_linux::app_image::AppImage;
use support::TemporaryDirectory;

const APP_IMAGE_FILE: &str = "/home/me/Downloads/Nasib.AppImage";

/// Reads the bundle the way the app does, with the runtime's two variables set to the given values.
fn app_image_with(
    file: Option<&str>,
    directory: Option<&Path>,
    executable: &Path,
) -> Option<AppImage> {
    AppImage::from_variables(
        |name| match name {
            "APPIMAGE" => file.map(OsString::from),
            "APPDIR" => directory.map(OsString::from),
            _ => None,
        },
        executable,
    )
}

mod from_variables {
    use super::*;

    #[test]
    fn should_find_the_bundle_the_app_runs_from() {
        let mount = TemporaryDirectory::new();
        let executable = mount.path().canonicalize().unwrap().join("usr/bin/nasib");

        let app_image =
            app_image_with(Some(APP_IMAGE_FILE), Some(mount.path()), &executable).unwrap();

        assert_eq!(app_image.file, PathBuf::from(APP_IMAGE_FILE));
    }

    #[test]
    fn should_find_nothing_without_the_variables() {
        let mount = TemporaryDirectory::new();
        let executable = mount.path().canonicalize().unwrap().join("usr/bin/nasib");

        assert!(app_image_with(None, None, &executable).is_none());
        assert!(app_image_with(None, Some(mount.path()), &executable).is_none());
        assert!(app_image_with(Some(APP_IMAGE_FILE), None, &executable).is_none());
    }

    // A terminal that is itself an AppImage passes its own variables on to an installed Nasib.
    #[test]
    fn should_ignore_another_apps_bundle() {
        let mount = TemporaryDirectory::new();

        let app_image = app_image_with(
            Some("/home/me/Terminal.AppImage"),
            Some(mount.path()),
            Path::new("/usr/lib/nasib/nasib"),
        );

        assert!(app_image.is_none());
    }

    // The running executable's path is resolved, so a link to the mount must still match it.
    #[test]
    fn should_match_a_mount_reached_through_a_link() {
        let folder = TemporaryDirectory::new();
        let mount = folder.path().canonicalize().unwrap().join("mount");
        fs::create_dir(&mount).unwrap();
        let link = folder.path().join("link");
        std::os::unix::fs::symlink(&mount, &link).unwrap();

        let app_image = app_image_with(
            Some(APP_IMAGE_FILE),
            Some(&link),
            &mount.join("usr/bin/nasib"),
        );

        assert!(app_image.is_some());
    }
}

mod icons {
    use super::*;

    #[test]
    fn should_point_at_the_bundled_icons() {
        let mount = TemporaryDirectory::new();
        let directory = mount.path().canonicalize().unwrap();

        let app_image = app_image_with(
            Some(APP_IMAGE_FILE),
            Some(mount.path()),
            &directory.join("usr/bin/nasib"),
        )
        .unwrap();

        assert_eq!(
            app_image.icon_theme_path(),
            directory.join("usr/share/icons")
        );
        assert_eq!(
            app_image.app_icon_file(),
            directory.join("usr/share/icons/hicolor/scalable/apps/nasib.svg")
        );
    }
}
