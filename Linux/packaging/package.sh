#!/bin/sh
# Builds both binaries for release and writes the .deb, .rpm, .tar.gz, .AppImage and the AppImage's .zsync
# file into Linux/build/. Run it
# from the repository root inside the build container; `Linux/build.sh release` does that.
set -eu

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Linux/Cargo.toml | head -1)
PACKAGE_NAME="Nasib-$VERSION-linux-x64"
OUTPUT=Linux/build
STAGE=$(mktemp -d)
TARGET="$CARGO_TARGET_DIR/release"

cargo build --release --locked --manifest-path Engine/Cargo.toml
cargo build --release --locked --manifest-path Linux/Cargo.toml

DESKTOP_FILE="com.arefmozafari.nasib.desktop"

# Tray glyphs: the shared black glyphs in a mid gray that reads on light and dark panels alike. They stay
# plain icons, since hosts recolor symbolic ones by filling their paths, which spoils stroke-only waves.
tray_glyphs() {
  destination="$1"
  mkdir -p "$destination"
  for state in Connected Down Searching; do
    name=$(echo "$state" | tr '[:upper:]' '[:lower:]')
    sed 's/#000000/#bebebe/g' "Design/MenuBar$state.svg" > "$destination/nasib-$name.svg"
  done
}

# The tree every package installs.
install -D -m 755 "$TARGET/nasib" "$STAGE/usr/lib/nasib/nasib"
install -D -m 755 "$TARGET/nasib-engine" "$STAGE/usr/lib/nasib/nasib-engine"
mkdir -p "$STAGE/usr/bin"
ln -s ../lib/nasib/nasib "$STAGE/usr/bin/nasib"
# Named after the application ID, so Wayland shells match the window to its launcher and icon.
install -D -m 644 "Linux/packaging/$DESKTOP_FILE" "$STAGE/usr/share/applications/$DESKTOP_FILE"
install -D -m 644 Design/AppIcon.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/nasib.svg"
tray_glyphs "$STAGE/usr/share/icons/hicolor/scalable/status"

rm -rf "$OUTPUT" && mkdir -p "$OUTPUT"

# .deb
DEB_ROOT=$(mktemp -d)
cp -a "$STAGE/." "$DEB_ROOT/"
# mktemp makes the folder private; the package's root entry must not carry that.
chmod 755 "$DEB_ROOT"
mkdir -p "$DEB_ROOT/DEBIAN"
sed "s/@VERSION@/$VERSION/" Linux/packaging/debian-control > "$DEB_ROOT/DEBIAN/control"
dpkg-deb --root-owner-group --build "$DEB_ROOT" "$OUTPUT/$PACKAGE_NAME.deb"

# .rpm
RPM_TOP=$(mktemp -d)
rpmbuild -bb --quiet \
  --define "_topdir $RPM_TOP" \
  --define "nasib_version $VERSION" \
  --define "nasib_stage $STAGE" \
  Linux/packaging/nasib.spec
cp "$RPM_TOP"/RPMS/x86_64/*.rpm "$OUTPUT/$PACKAGE_NAME.rpm"

# .tar.gz
TAR_ROOT=$(mktemp -d)/nasib
mkdir -p "$TAR_ROOT/icons/apps"
cp "$TARGET/nasib" "$TARGET/nasib-engine" "Linux/packaging/$DESKTOP_FILE" Linux/packaging/install.sh "$TAR_ROOT/"
cp Design/AppIcon.svg "$TAR_ROOT/icons/apps/nasib.svg"
tray_glyphs "$TAR_ROOT/icons/status"
tar -czf "$OUTPUT/$PACKAGE_NAME.tar.gz" -C "$(dirname "$TAR_ROOT")" nasib

# .AppImage: the app with GTK 4 and everything else a desktop may lack. linuxdeploy copies the libraries in
# and leaves out the ones that must come from the system, such as the graphics driver's.
APP_DIRECTORY=$(mktemp -d)
LIBRARY_DIRECTORY=/usr/lib/x86_64-linux-gnu
PIXBUF_DIRECTORY="$LIBRARY_DIRECTORY/gdk-pixbuf-2.0"
SCHEMA_DIRECTORY=usr/share/glib-2.0/schemas
# mktemp makes the folder private; the mounted bundle must not carry that.
chmod 755 "$APP_DIRECTORY"
tray_glyphs "$APP_DIRECTORY/usr/share/icons/hicolor/scalable/status"
# Icons are only found by name in a theme that has its index, which a minimal system may not have.
cp /usr/share/icons/hicolor/index.theme "$APP_DIRECTORY/usr/share/icons/hicolor/"
# GTK draws its icons through the SVG loader, which nothing links to, so it's named here.
SVG_LOADER="$PIXBUF_DIRECTORY/2.10.0/loaders/libpixbufloader-svg.so"
# AppImage managers identify the app and its version by these keys. They mean nothing outside an AppImage,
# so only the AppImage's copy of the desktop file carries them.
REPOSITORY_URL="https://github.com/ArefMozafari/Nasib"
APP_IMAGE_DESKTOP_FILE="$(mktemp -d)/$DESKTOP_FILE"
cp "Linux/packaging/$DESKTOP_FILE" "$APP_IMAGE_DESKTOP_FILE"
printf 'X-AppImage-Name=Nasib\nX-AppImage-Version=%s\nX-AppImage-Arch=x86_64\nX-AppImage-Homepage=%s\nX-AppImage-UpdateURL=%s\n' \
  "$VERSION" "$REPOSITORY_URL" "$REPOSITORY_URL" >> "$APP_IMAGE_DESKTOP_FILE"
/opt/linuxdeploy/AppRun --appdir "$APP_DIRECTORY" \
  --executable "$TARGET/nasib" \
  --executable "$TARGET/nasib-engine" \
  --library "$SVG_LOADER" \
  --desktop-file "$APP_IMAGE_DESKTOP_FILE" \
  --icon-file Design/AppIcon.svg --icon-filename nasib \
  --custom-apprun Linux/packaging/AppRun
# The loader is listed without its folder, so it's found beside the other bundled libraries.
"$PIXBUF_DIRECTORY/gdk-pixbuf-query-loaders" "$SVG_LOADER" \
  | sed "s|$(dirname "$SVG_LOADER")/||" > "$APP_DIRECTORY/usr/lib/loaders.cache"
mkdir -p "$APP_DIRECTORY/$SCHEMA_DIRECTORY"
cp /$SCHEMA_DIRECTORY/org.gtk.gtk4.*.xml "$APP_DIRECTORY/$SCHEMA_DIRECTORY/"
glib-compile-schemas "$APP_DIRECTORY/$SCHEMA_DIRECTORY"
# The update information lets AppImageUpdate and AppImage managers find the newest release's .zsync file and
# download only what changed.
ARCH=x86_64 /opt/appimagetool/AppRun --no-appstream --runtime-file /opt/appimage-runtime \
  --updateinformation "gh-releases-zsync|ArefMozafari|Nasib|latest|Nasib-*-linux-x64.AppImage.zsync" \
  "$APP_DIRECTORY" "$OUTPUT/$PACKAGE_NAME.AppImage"
# appimagetool writes the .zsync file into the current folder, not beside the AppImage.
mv "$PACKAGE_NAME.AppImage.zsync" "$OUTPUT/"

ls -l "$OUTPUT"
