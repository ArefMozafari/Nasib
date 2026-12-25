//! Posts desktop notifications through the notification server, when there is one.

use std::thread;

use crate::app_image::AppImage;
use crate::controller::Notification;
use crate::text::APP_NAME;

/// The installed icon's name, or the bundled file when an AppImage has nothing installed.
fn icon() -> String {
    AppImage::current().map_or_else(
        || crate::APP_ICON_NAME.to_string(),
        |app_image| app_image.app_icon_file().to_string_lossy().into_owned(),
    )
}

/// Posts off the calling thread, since the server can be slow to answer; a missing server is ignored.
pub fn post(notification: Notification) {
    thread::spawn(move || {
        let _ = notify_rust::Notification::new()
            .appname(APP_NAME)
            .summary(&notification.title)
            .body(&notification.body)
            .icon(&icon())
            .show();
    });
}
